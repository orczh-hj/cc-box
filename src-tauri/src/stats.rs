//! 使用统计（设置 - 统计）：聚合 Claude Code transcript 的 Token 用量。
//!
//! - 数据源只有 `~/.claude/projects/**/*.jsonl` 里 assistant 行的 `message.usage`；
//!   `~/.claude/stats-cache.json` 是 CLI 自己的缓存，新版已不再更新，不能当数据源
//! - Token = 输入 + 输出 + 缓存读取 + 缓存写入
//! - 流式回复在 transcript 里落多行相同 `message.id` 的快照，按 id 去重取最大值
//! - 按 mtime + size 做文件级增量缓存（本机可达 GB 级），摘要只留「日期 → 24 小时桶」

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use crate::store::{claude_config_dir, get_gui_config_dir};

const CACHE_VERSION: u32 = 1;
/// 两次增量重扫的最小间隔（打开统计页轮询时不反复读活跃会话文件）
const RESCAN_GAP: Duration = Duration::from_secs(5);

static SCANNING: AtomicBool = AtomicBool::new(false);
static LAST_SCAN: LazyLock<parking_lot::Mutex<Option<Instant>>> =
    LazyLock::new(|| parking_lot::Mutex::new(None));

// ==================== 缓存结构 ====================

/// 单个 transcript 文件的摘要
#[derive(Serialize, Deserialize, Clone)]
struct FileEntry {
    mtime_ms: u128,
    size: u64,
    /// 首个带 cwd 的行（项目名展示用）
    cwd: Option<String>,
    /// 本地日期 → 24 个小时桶的 Token
    days: BTreeMap<String, [u64; 24]>,
}

#[derive(Serialize, Deserialize, Default)]
struct Cache {
    version: u32,
    files: BTreeMap<PathBuf, FileEntry>,
}

fn cache_path() -> Option<PathBuf> {
    get_gui_config_dir().ok().map(|d| d.join("cache").join("stats.json"))
}

fn load_cache() -> Cache {
    let cache: Option<Cache> = cache_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok());
    match cache {
        Some(c) if c.version == CACHE_VERSION => c,
        _ => Cache::default(),
    }
}

fn save_cache(cache: &Cache) {
    let Some(path) = cache_path() else { return };
    let res = (|| -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec(cache).map_err(std::io::Error::other)?)?;
        fs::rename(&tmp, &path)
    })();
    if let Err(e) = res {
        log::warn!("[Stats] 保存统计缓存失败: {}", e);
    }
}

// ==================== transcript 解析 ====================

#[derive(Deserialize, Default)]
struct Usage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
    #[serde(default)]
    cache_creation_input_tokens: u64,
}

impl Usage {
    fn total(&self) -> u64 {
        self.input_tokens
            + self.output_tokens
            + self.cache_read_input_tokens
            + self.cache_creation_input_tokens
    }
}

#[derive(Deserialize, Default)]
struct StatsLine {
    #[serde(default, rename = "type")]
    kind: String,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(default)]
    uuid: Option<String>,
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    message: Option<StatsMessage>,
}

#[derive(Deserialize, Default)]
struct StatsMessage {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    usage: Option<Usage>,
}

/// 一条回复（去重后的单元）
pub(crate) struct Turn {
    pub(crate) total: u64,
    ts_ms: i64,
    offset_secs: i32,
}

/// 解析一个 transcript 的全部行，返回去重后的回复列表与首个 cwd。
///
/// 去重键是 `message.id`（流式快照共用同一个 id，output_tokens 递增），同键取
/// 最大值；没有 id 的行退回行自身的 uuid。
pub(crate) fn parse_lines(
    lines: impl Iterator<Item = String>,
    offset_of: impl Fn(i64) -> i32,
) -> (Vec<Turn>, Option<String>) {
    let mut turns: HashMap<String, Turn> = HashMap::new();
    let mut cwd: Option<String> = None;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Ok(obj) = serde_json::from_str::<StatsLine>(&line) else {
            continue;
        };
        if cwd.is_none() {
            cwd = obj.cwd.filter(|c| !c.is_empty());
        }
        if obj.kind != "assistant" {
            continue;
        }
        let Some(message) = obj.message else { continue };
        let StatsMessage { id, usage } = message;
        let Some(usage) = usage else { continue };
        let Some(ts_ms) = obj
            .timestamp
            .as_deref()
            .and_then(|ts| chrono::DateTime::parse_from_rfc3339(ts).ok())
            .map(|dt| dt.timestamp_millis())
        else {
            continue;
        };
        let key = id.or(obj.uuid).unwrap_or_default();
        let total = usage.total();
        let turn = Turn { total, ts_ms, offset_secs: offset_of(ts_ms) };
        match turns.get_mut(&key) {
            // 同 id 多次快照：保留首次时间（回复开始时刻），用量取最大
            Some(t) => t.total = t.total.max(total),
            None => {
                turns.insert(key, turn);
            }
        }
    }
    (turns.into_values().collect(), cwd)
}

/// 时间戳落在哪个本地日期、小时、星期几（星期一 = 0）
fn bucket_local(ts_ms: i64, offset_secs: i32) -> Option<(String, usize, usize)> {
    use chrono::{Datelike, FixedOffset, TimeZone, Timelike};
    let offset = FixedOffset::east_opt(offset_secs)?;
    let dt = offset.timestamp_millis_opt(ts_ms).single()?;
    Some((
        dt.format("%Y-%m-%d").to_string(),
        dt.hour() as usize,
        dt.weekday().num_days_from_monday() as usize,
    ))
}

fn local_offset_secs(ts_ms: i64) -> i32 {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_millis_opt(ts_ms)
        .single()
        .map(|dt| dt.offset().local_minus_utc())
        .unwrap_or(0)
}

/// 把去重后的回复汇总成「日期 → 24 小时桶」
pub(crate) fn bucket_turns(turns: &[Turn]) -> BTreeMap<String, [u64; 24]> {
    let mut days: BTreeMap<String, [u64; 24]> = BTreeMap::new();
    for t in turns {
        if let Some((date, hour, _)) = bucket_local(t.ts_ms, t.offset_secs) {
            days.entry(date).or_default()[hour] += t.total;
        }
    }
    days
}

fn modified_ms(t: std::time::SystemTime) -> u128 {
    t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or_default()
}

fn summarize_file(path: &Path) -> Option<FileEntry> {
    let meta = fs::metadata(path).ok()?;
    let file = fs::File::open(path).ok()?;
    // 坏行跳过继续读：map_while 会在第一条读错的行处截断整个文件
    let lines = std::io::BufReader::new(file).lines().filter_map(Result::ok);
    let (turns, cwd) = parse_lines(lines, local_offset_secs);
    Some(FileEntry {
        mtime_ms: modified_ms(meta.modified().ok()?),
        size: meta.len(),
        cwd,
        days: bucket_turns(&turns),
    })
}

// ==================== 扫描 ====================

/// `projects/` 下全部 transcript（含 `<会话>/subagents/*.jsonl`，子代理用量计入所属项目）
fn collect_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth < 4 {
                collect_files(&path, depth + 1, out);
            }
        } else if path.extension().is_some_and(|e| e == "jsonl") {
            out.push(path);
        }
    }
}

/// 全量校验 + 增量重扫（只读内容发生过变化的文件），结果落盘
fn scan_all() {
    let mut cache = load_cache();
    let mut files = Vec::new();
    if let Ok(projects) = claude_config_dir().map(|d| d.join("projects")) {
        collect_files(&projects, 0, &mut files);
    }
    let mut seen = HashSet::new();
    for path in files {
        let Ok(meta) = fs::metadata(&path) else { continue };
        let Ok(mtime) = meta.modified() else { continue };
        let size = meta.len();
        seen.insert(path.clone());
        let mtime_ms = modified_ms(mtime);
        let fresh = cache
            .files
            .get(&path)
            .is_some_and(|e| e.size == size && e.mtime_ms == mtime_ms);
        if !fresh {
            match summarize_file(&path) {
                Some(entry) => cache.files.insert(path, entry),
                None => cache.files.remove(&path),
            };
        }
    }
    cache.version = CACHE_VERSION;
    cache.files.retain(|p, _| seen.contains(p));
    save_cache(&cache);
}

fn trigger_scan() -> bool {
    let due = LAST_SCAN.lock().map_or(true, |t| t.elapsed() >= RESCAN_GAP);
    if !due {
        return SCANNING.load(Ordering::SeqCst);
    }
    *LAST_SCAN.lock() = Some(Instant::now());
    if SCANNING.swap(true, Ordering::SeqCst) {
        return true;
    }
    std::thread::spawn(|| {
        let started = Instant::now();
        scan_all();
        SCANNING.store(false, Ordering::SeqCst);
        log::debug!("[Stats] 统计扫描完成，耗时 {}ms", started.elapsed().as_millis());
    });
    true
}

// ==================== 聚合 ====================

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RangeStats {
    pub total: u64,
    /// 总量 ÷ 范围内的日历天数（没使用的日子也算）
    pub daily_avg: u64,
    /// 范围内的日历天数（「全部」= 从首个有用量的日期到今天）
    pub days: u32,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectStat {
    pub path: String,
    pub total: u64,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UsageStats {
    pub today: RangeStats,
    pub week: RangeStats,
    pub month: RangeStats,
    /// 全部历史：从首个有用量的日期到今天
    pub all: RangeStats,
    /// 0–23 点，每小时的日均用量（全部尺度；÷ 范围内的天数）
    pub hours: Vec<u64>,
    /// 周一–周日，各星期几的日均用量（全部尺度；÷ 该星期几内的天数）
    pub weekdays: Vec<u64>,
    /// 各尺度的小时日均（0–23 点），小时图随尺度切换；`hours`/`weekdays` 保留为
    /// 「全部」尺度，旧前端仍可读
    pub hours_today: Vec<u64>,
    pub hours_week: Vec<u64>,
    pub hours_month: Vec<u64>,
    /// 各尺度的星期几日均（周一–周日），星期图随尺度切换
    pub weekdays_today: Vec<u64>,
    pub weekdays_week: Vec<u64>,
    pub weekdays_month: Vec<u64>,
    /// 各尺度下的项目用量（降序），项目图随尺度切换
    pub projects_today: Vec<ProjectStat>,
    pub projects_week: Vec<ProjectStat>,
    pub projects_month: Vec<ProjectStat>,
    pub projects_all: Vec<ProjectStat>,
    /// 后台仍在扫描（首次打开约 GB 级数据时为 true）
    pub scanning: bool,
}

pub(crate) type DayBuckets = BTreeMap<String, [u64; 24]>;

/// `start`（含）到今天的总量与日均；`days` 是范围内的日历天数
pub(crate) fn range_stats(days: &DayBuckets, start: chrono::NaiveDate, today: chrono::NaiveDate) -> RangeStats {
    let total = sum_from(days, start);
    let n = (today - start).num_days() as u64 + 1;
    RangeStats { total, daily_avg: total / n, days: n as u32 }
}

/// `start`（含）之后的总量；日期键是零填充的 YYYY-MM-DD，可直接按字符串比较
fn sum_from(days: &DayBuckets, start: chrono::NaiveDate) -> u64 {
    days.range(start.format("%Y-%m-%d").to_string()..)
        .map(|(_, v)| v.iter().sum::<u64>())
        .sum()
}

fn first_day(days: &DayBuckets) -> Option<chrono::NaiveDate> {
    days.keys().next()?.parse::<chrono::NaiveDate>().ok()
}

/// 日期键 → 星期几（周一 = 0）
fn weekday_of(date: &str) -> Option<usize> {
    use chrono::Datelike;
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .ok()
        .map(|d| d.weekday().num_days_from_monday() as usize)
}

/// `start`（含）之后各项目的用量，降序，0 的不列
fn projects_from(project_days: &BTreeMap<String, DayBuckets>, start: chrono::NaiveDate) -> Vec<ProjectStat> {
    let mut projects: Vec<ProjectStat> = project_days
        .iter()
        .map(|(path, days)| ProjectStat { path: path.clone(), total: sum_from(days, start) })
        .filter(|p| p.total > 0)
        .collect();
    projects.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.path.cmp(&b.path)));
    projects
}

/// `start`（含）之后的小时与星期几日均：小时 ÷ 范围内的天数，星期几 ÷ 该星期几
/// 内的天数（分母都是范围内有记录的日期数）
fn hours_weekdays_from(days: &DayBuckets, start: chrono::NaiveDate) -> (Vec<u64>, Vec<u64>) {
    let start_key = start.format("%Y-%m-%d").to_string();
    let mut hours = vec![0u64; 24];
    let mut range_days = 0u64;
    let mut weekday_sum = [0u64; 7];
    let mut weekday_days = [0u64; 7];
    for (date, buckets) in days.range(start_key..) {
        let Some(w) = weekday_of(date) else { continue };
        for (h, v) in buckets.iter().enumerate() {
            hours[h] += v;
        }
        range_days += 1;
        weekday_sum[w] += buckets.iter().sum::<u64>();
        weekday_days[w] += 1;
    }
    for h in hours.iter_mut() {
        *h /= range_days.max(1);
    }
    let weekdays = (0..7)
        .map(|w| weekday_sum[w] / weekday_days[w].max(1))
        .collect();
    (hours, weekdays)
}

/// 汇总成前端结构。`day_totals` 是全部文件之和，`project_days` 是各项目自己的
/// 「日期 → 24 小时桶」
pub(crate) fn build_stats(
    day_totals: &DayBuckets,
    project_days: &BTreeMap<String, DayBuckets>,
    today: chrono::NaiveDate,
    scanning: bool,
) -> UsageStats {
    let all_start = first_day(day_totals).unwrap_or(today);
    let r = |d: i64| range_stats(day_totals, today - chrono::Duration::days(d), today);
    let hw = |d: i64| hours_weekdays_from(day_totals, today - chrono::Duration::days(d));
    let (hours_today, weekdays_today) = hw(0);
    let (hours_week, weekdays_week) = hw(6);
    let (hours_month, weekdays_month) = hw(29);
    let (hours, weekdays) = hours_weekdays_from(day_totals, all_start);

    UsageStats {
        today: r(0),
        week: r(6),
        month: r(29),
        all: range_stats(day_totals, all_start, today),
        hours,
        weekdays,
        hours_today,
        hours_week,
        hours_month,
        weekdays_today,
        weekdays_week,
        weekdays_month,
        projects_today: projects_from(project_days, today),
        projects_week: projects_from(project_days, today - chrono::Duration::days(6)),
        projects_month: projects_from(project_days, today - chrono::Duration::days(29)),
        projects_all: projects_from(project_days, all_start),
        scanning,
    }
}

/// 缓存汇总：全局「日期 → 小时桶」+ 各项目「日期 → 小时桶」
fn aggregate(cache: &Cache) -> (DayBuckets, BTreeMap<String, DayBuckets>) {
    let mut day_totals: DayBuckets = BTreeMap::new();
    let mut project_days: BTreeMap<String, DayBuckets> = BTreeMap::new();
    for (path, entry) in &cache.files {
        // 项目键：cwd（展示用，缺省退回 `projects/` 下的目录名）
        let project = entry.cwd.clone().unwrap_or_else(|| {
            path.ancestors()
                .nth(2)
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_default()
        });
        let target = project_days.entry(project).or_default();
        for (date, buckets) in &entry.days {
            for h in 0..24 {
                day_totals.entry(date.clone()).or_default()[h] += buckets[h];
                target.entry(date.clone()).or_default()[h] += buckets[h];
            }
        }
    }
    (day_totals, project_days)
}

/// 设置 - 统计：Token 用量统计（只读；command 出口在 commands.rs）。首次调用触发
/// 后台扫描并立即返回已有缓存，`scanning = true` 时前端轮询到扫描结束
pub async fn get_usage_stats() -> Result<UsageStats, String> {
    let scanning = trigger_scan();
    let cache = load_cache();
    let (day_totals, project_days) = aggregate(&cache);
    let today = chrono::Local::now().date_naive();
    Ok(build_stats(&day_totals, &project_days, today, scanning))
}
