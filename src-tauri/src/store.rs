//! Store 模块
//! Claude Code 原生数据读取

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

/// 项目信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub path: String,
    pub name: String,
    pub last_session_id: Option<String>,
    pub last_cost: Option<f64>,
    #[serde(rename = "lastDuration")]
    pub last_duration: Option<u64>,
}

/// 会话信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub name: String,
    #[serde(rename = "projectPath")]
    pub project_path: String,
    #[serde(rename = "lastActiveAt")]
    pub last_active_at: u64,
}

/// 会话详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionDetails {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub name: String,
    #[serde(rename = "messageCount")]
    pub message_count: usize,
    #[serde(rename = "totalTokens")]
    pub total_tokens: Option<u64>,
    #[serde(rename = "totalCost")]
    pub total_cost: Option<f64>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<u64>,
    #[serde(rename = "lastActiveAt")]
    pub last_active_at: u64,
}

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    #[serde(rename = "defaultContinue")]
    pub default_continue: Option<bool>,
    #[serde(rename = "defaultSkipPermissions")]
    pub default_skip_permissions: Option<bool>,
    #[serde(rename = "defaultCustomArgs")]
    pub default_custom_args: Option<String>,
    pub theme: Option<String>,
    #[serde(rename = "fontSize")]
    pub font_size: Option<u16>,
    #[serde(rename = "autoConnectIde")]
    pub auto_connect_ide: Option<bool>,
    #[serde(rename = "hiddenProjects")]
    pub hidden_projects: Option<Vec<String>>,
    /// 远程会话白名单的显式授权项目（打开项目 = 授权；新项目 Claude 未
    /// 运行过、不在 ~/.claude/projects 时，远程 session.create 的放行依据）
    #[serde(rename = "authorizedProjects", default)]
    pub authorized_projects: Option<Vec<String>>,
    #[serde(rename = "lastOpenedProject")]
    pub last_opened_project: Option<String>,
    #[serde(rename = "windowSize")]
    pub window_size: Option<WindowSize>,
    #[serde(rename = "claudePath")]
    pub claude_path: Option<String>,
    #[serde(rename = "gitBashPath")]
    pub git_bash_path: Option<String>,
    #[serde(rename = "claudeEnvVars")]
    pub claude_env_vars: Option<std::collections::HashMap<String, String>>,
    pub language: Option<String>,
    #[serde(rename = "remote")]
    pub remote: Option<RemoteConfig>,
    /// 用户添加的市场（仅入 CC-Box 列表可浏览；安装插件时才懒注册到 Claude）
    #[serde(rename = "customMarkets", default)]
    pub custom_markets: Option<Vec<CustomMarket>>,
    /// 自动更新：有新版本时自动下载，零窗口时自动安装（缺省视为 true）
    #[serde(rename = "autoUpdate", default)]
    pub auto_update: Option<bool>,
    /// 打赏引导（首页咖啡图标）：记录上次打开关于页的时间，7 天内图标保持
    /// 静态，之后恢复动态摇晃
    #[serde(rename = "donateNudge", default)]
    pub donate_nudge: Option<DonateNudge>,
}

/// 打赏引导状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DonateNudge {
    pub last_opened_at: Option<u64>,
}

/// 用户添加的市场记录（CC-Box 自己的列表，非 Claude 注册表）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomMarket {
    pub name: String,
    /// GitHub owner/repo / git URL / marketplace.json URL / 本地目录
    pub source: String,
}

/// 远程连接配置（局域网直连 + 中继）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RemoteConfig {
    pub enabled: Option<bool>,
    pub token: Option<String>,
    pub port: Option<u16>,
    /// 中继服务器地址（如 https://cc.orczh.top；空 = 未启用）
    pub relay_url: Option<String>,
    /// 设备身份（首次生成后持久化）
    pub device_id: Option<String>,
    /// 设备密钥（64 hex，注册中继用）
    pub device_key: Option<String>,
    /// 设备码（32 hex）：持久不变的身份标识，刷新密钥不换。手机据它识别「同一台电脑」
    pub device_code: Option<String>,
    /// 已作废的历史 device_id（每次刷新密钥追加）。注册中继时上报，手机拿旧身份
    /// 来连时中继直接告知「身份已作废」，不再空转重连
    #[serde(default)]
    pub retired_device_ids: Option<Vec<String>>,
    /// 文件传输大小上限（字节）：直连默认 200MB（局域网零流量成本）；0 = 禁用传输
    pub file_transfer_max_direct: Option<u64>,
    /// 文件传输大小上限（字节）：经中继默认 20MB（中继流量按量计费，实际消耗 ≈2.7×
    /// 文件大小：双程 + base64 膨胀 1.33×；局域网自建 relay 可调高）；0 = 禁用
    pub file_transfer_max_relay: Option<u64>,
    /// 中继已配对设备 secret 列表（token v2 `<device_id>.<secret>` 的桌面校验依据；
    /// 首次连接时固化，LRU 上限 16；rotate 设备身份时清空）。
    /// 与 `paired_devices` 同步写入（secret 投影），供旧版桌面读取
    pub paired_secrets: Option<Vec<String>>,
    /// 已配对设备明细（`paired_secrets` 的正本：secret + 配对时间 + 最近连接时间）；
    /// 旧配置只有 `paired_secrets` 时读取处合并迁移
    #[serde(default)]
    pub paired_devices: Option<Vec<PairedDevice>>,
}

/// 已配对的远程设备（经中继连接的手机/电脑浏览器）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedDevice {
    /// 配对凭证（32 hex），token v2 的校验依据
    pub secret: String,
    /// 配对时间（Unix 毫秒）；旧配置迁移来的条目为 None
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<u64>,
    /// 最近一次连接时间（Unix 毫秒）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_at: Option<u64>,
    /// 自动标签（浏览器端 hello 上报，如 `iPhone · Safari`）：该设备尚无标签时记录
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_label: Option<String>,
    /// 用户手动设置的名字；非空时优先于 `auto_label` 显示
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 手机端稳定身份（浏览器生成一次、永不变，hello.clientId 上报）：同一手机重新
    /// 配对（新 secret）时据此合并条目，不依赖手机保留旧凭证。辨认用，不参与鉴权
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

/// 默认 Claude 选项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DefaultClaudeOptions {
    #[serde(rename = "continue")]
    pub continue_opt: Option<bool>,
    pub resume: Option<String>,
    #[serde(rename = "skipPermissions")]
    pub skip_permissions: Option<bool>,
    #[serde(rename = "customArgs")]
    pub custom_args: Option<String>,
}

/// 配置来源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSource {
    #[serde(rename = "type")]
    pub source_type: String,
    pub label: String,
    pub path: Option<String>,
}

/// 基本配置项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicConfigItem {
    pub model: Option<String>,
    pub theme: Option<String>,
    #[serde(rename = "editorMode")]
    pub editor_mode: Option<String>,
    #[serde(rename = "autoConnectIde")]
    pub auto_connect_ide: Option<bool>,
    pub permissions: Option<PermissionsConfig>,
    pub env: Option<serde_json::Value>,
    pub source: ConfigSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionsConfig {
    pub allow: Option<Vec<String>>,
    pub deny: Option<Vec<String>>,
}

/// MCP 服务器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerItem {
    pub name: String,
    #[serde(rename = "type")]
    pub server_type: Option<String>,
    pub command: Option<String>,
    pub args: Option<Vec<String>>,
    pub env: Option<serde_json::Value>,
    pub url: Option<String>,
    pub source: ConfigSource,
}

/// Skill 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillItem {
    pub name: String,
    pub description: Option<String>,
    pub path: String,
    pub source: ConfigSource,
}

/// Agent 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentItem {
    pub name: String,
    pub description: Option<String>,
    pub path: String,
    pub source: ConfigSource,
}

/// Hook 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookItem {
    pub event: String,
    pub matcher: Option<String>,
    /// 展示摘要：command 类型 = 命令；http = url；prompt/agent = prompt（CSS 截断）
    pub command: Option<String>,
    #[serde(rename = "hookType")]
    pub hook_type: Option<String>,
    /// matcher 条目内 hook 命令数（>1 时前端禁止表单编辑，防止整条替换丢命令）
    #[serde(default)]
    pub hook_count: usize,
    /// 首个 hook 的超时（秒；编辑器回显用）
    #[serde(default)]
    pub timeout: Option<u64>,
    pub source: ConfigSource,
    /// 原始 matcher 层条目（编辑器回显未知字段用）
    #[serde(default)]
    pub raw: Option<serde_json::Value>,
}

/// matcher 条目首个 hook 对象（hook_type/command/timeout/raw 的公共取值）
pub(crate) fn hook_first(hook_entry: &serde_json::Value) -> Option<&serde_json::Value> {
    hook_entry
        .get("hooks")
        .and_then(|h| h.as_array())
        .and_then(|a| a.first())
}

/// 展示摘要：command → url → prompt（多类型 hook 的面板摘要）
pub(crate) fn hook_summary(first: Option<&serde_json::Value>) -> Option<String> {
    let first = first?;
    for key in ["command", "url", "prompt"] {
        if let Some(s) = first.get(key).and_then(|v| v.as_str()) {
            if !s.trim().is_empty() {
                return Some(s.to_string());
            }
        }
    }
    None
}

/// 项目配置结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectConfig {
    pub basic: Vec<BasicConfigItem>,
    pub mcp: Vec<McpServerItem>,
    pub skills: Vec<SkillItem>,
    pub agents: Vec<AgentItem>,
    pub hooks: Vec<HookItem>,
}

/// 项目目录 → 真实路径 → 映射的缓存（见 `MappingCache`、`current_project_mapping`）
static PROJECT_PATH_MAPPING: Mutex<Option<MappingCache>> = Mutex::new(None);

/// 映射刷新的最小间隔：重查上次没取到 cwd 的目录、重算 worktree 并入的节流窗口
/// （新出现的目录不受它限制，立即纳入）。提取 cwd 要读会话文件内容，不能每次
/// 调用都做
pub(crate) const PROJECT_MAPPING_REBUILD_GAP: std::time::Duration = std::time::Duration::from_secs(2);

/// 测试用：`extract_project_path_from_jsonl` 的调用次数（断言「没有全量重扫」）
#[cfg(test)]
pub(crate) static PROJECT_DIR_EXTRACT_COUNT: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

// ==================== 辅助函数 ====================

/// 获取 Claude 配置目录
fn get_claude_dir() -> Result<PathBuf> {
    claude_config_dir()
}

/// Claude 配置目录：尊重 `CLAUDE_CONFIG_DIR`（CLI 支持自定义配置目录），
/// 未设置时回退 `~/.claude`。硬编码 home 会让自定义配置目录的用户
/// 在 GUI 里改到另一份数据（操作对 CLI 完全无效）。
/// 展示用：Claude CLI **实际**使用的配置目录，优先级与 PTY 注入顺序一致：
/// 1. `~/.cc-box/config.json::claudeEnvVars.CLAUDE_CONFIG_DIR`（启动 CLI 时最后注入，
///    覆盖进程环境）
/// 2. 本进程环境变量 `CLAUDE_CONFIG_DIR`
/// 3. 回退 `~/.claude`
pub(crate) fn effective_claude_config_dir() -> Result<PathBuf> {
    if let Ok(cfg) = get_app_config() {
        if let Some(dir) = cfg
            .claude_env_vars
            .and_then(|vars| vars.get("CLAUDE_CONFIG_DIR").cloned())
            .filter(|v| !v.trim().is_empty())
        {
            return Ok(PathBuf::from(dir));
        }
    }
    claude_config_dir()
}

pub(crate) fn claude_config_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR") {
        let dir = PathBuf::from(dir);
        if !dir.as_os_str().is_empty() {
            return Ok(dir);
        }
    }
    dirs::home_dir()
        .map(|h| h.join(".claude"))
        .context("Home directory not found")
}

/// serde 默认值=true（用于 enabled 字段向后兼容）
fn default_true() -> bool {
    true
}

/// Claude 全局状态文件 `.claude.json`（mcpServers / projects 等）：
/// 设置了 `CLAUDE_CONFIG_DIR` 时在其内（测试注入也走这里），否则在
/// **家目录根** `~/.claude.json`（不在 `~/.claude/` 里——写错位置 =
/// 保存对 Claude 与面板完全无效，曾因此把远程保存写进幽灵文件）。
pub(crate) fn claude_state_json_path() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR") {
        let dir = PathBuf::from(dir);
        if !dir.as_os_str().is_empty() {
            return Ok(dir.join(".claude.json"));
        }
    }
    dirs::home_dir()
        .map(|h| h.join(".claude.json"))
        .context("Home directory not found")
}

/// 测试注入：覆盖 GUI 配置目录（隔离真实 ~/.cc-box）。remote_state 的 rpc
/// 全链路测试经真实 update_app_config 落盘，曾把各开发者的 theme 污染成 dark
#[cfg(test)]
pub(crate) static GUI_CONFIG_DIR_OVERRIDE: std::sync::LazyLock<
    parking_lot::Mutex<Option<PathBuf>>,
> = std::sync::LazyLock::new(|| parking_lot::Mutex::new(None));

/// 获取 GUI 配置目录
pub(crate) fn get_gui_config_dir() -> Result<PathBuf> {
    #[cfg(test)]
    if let Some(dir) = GUI_CONFIG_DIR_OVERRIDE.lock().clone() {
        return Ok(dir);
    }
    // CI/E2E 隔离：生产 Broker 与 GUI 共享同一目录
    if let Some(dir) = std::env::var_os("CC_BOX_CONFIG_DIR") {
        return Ok(PathBuf::from(dir));
    }
    dirs::home_dir()
        .map(|h| h.join(".cc-box"))
        .context("Home directory not found")
}

/// 获取 GUI 配置文件路径
fn get_gui_config_path() -> Result<PathBuf> {
    get_gui_config_dir().map(|d| d.join("config.json"))
}

/// 真实项目路径下的 Claude 项目目录：`own` 是该路径自己的目录，`worktrees`
/// 是并入进来的同仓库 worktree 目录（CLI /resume 同样把同仓库各 worktree 的
/// 会话合并展示——getStatOnlyLogsForWorktrees）。查找时 own 在前
#[derive(Default, Clone)]
pub(crate) struct ProjectDirs {
    pub(crate) own: Vec<PathBuf>,
    pub(crate) worktrees: Vec<PathBuf>,
}

impl ProjectDirs {
    /// own 在前、worktree 在后（`find_session_file` 等按顺序取第一个命中）
    pub(crate) fn all(&self) -> Vec<PathBuf> {
        self.own.iter().chain(self.worktrees.iter()).cloned().collect()
    }
}

/// 路径是不是 git 的 linked worktree；是则返回主仓库路径。
///
/// 读 worktree 根目录的 `.git` 文件（`gitdir: <主仓库>/.git/worktrees/<名>`），
/// 不起 git 子进程——映射每次会话启动都会重建。子模块的 gitdir 在
/// `.git/modules/` 下，不算 worktree。worktree 删除后 `.git` 文件随之消失，
/// 其残留目录不再并入（CLI 的 `git worktree list` 同样不再列出）
pub(crate) fn worktree_main_repo(real_path: &Path) -> Option<PathBuf> {
    let git = real_path.join(".git");
    if !git.is_file() {
        return None;
    }
    let content = fs::read_to_string(git).ok()?;
    let gitdir = content
        .lines()
        .find_map(|l| l.trim().strip_prefix("gitdir:"))?
        .trim()
        .replace('\\', "/");
    let is_absolute = gitdir.starts_with('/') || gitdir.as_bytes().get(1) == Some(&b':');
    let mut full = if is_absolute {
        gitdir
    } else {
        // 相对 gitdir：相对 worktree 根目录，逐段消解 `..`
        let real = real_path.to_string_lossy().replace('\\', "/");
        let mut parts: Vec<&str> = real.split('/').filter(|s| !s.is_empty()).collect();
        for seg in gitdir.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                s => parts.push(s),
            }
        }
        parts.join("/")
    };
    let marker = "/.git/worktrees/";
    let idx = full.find(marker)?;
    if idx == 0 {
        return None;
    }
    full.truncate(idx);
    Some(PathBuf::from(full))
}

/// 整张映射：项目路径 → 目录列表，外加「已并入主仓库的 worktree 路径」
/// （归一化键）。只有并入成功的 worktree 才不作为独立项目——主仓库自己在
/// 映射里都没有键时（从没在主目录跑过会话），worktree 仍按独立项目展示，
/// 否则它的会话无处可进
#[derive(Default, Clone)]
pub(crate) struct ProjectMapping {
    pub(crate) dirs: HashMap<String, ProjectDirs>,
    pub(crate) merged_worktrees: std::collections::HashSet<String>,
}

/// `build_project_path_mapping` 的主体：由「项目目录 → 真实路径」对建表，并把
/// worktree 目录并入主仓库（独立出来供测试直接喂临时目录）
pub(crate) fn build_project_mapping_in(pairs: Vec<(PathBuf, String)>) -> ProjectMapping {
    let mut mapping = ProjectMapping::default();
    for (dir, real) in &pairs {
        mapping.dirs.entry(real.clone()).or_default().own.push(dir.clone());
    }
    // 归一化键只算一次：缓存每个节流窗口都会重推一遍映射
    let keys: Vec<(String, String)> = mapping
        .dirs
        .keys()
        .map(|k| (normalize_project_key(k), k.clone()))
        .collect();
    for (dir, real) in pairs {
        let Some(main) = worktree_main_repo(Path::new(&real)) else {
            continue;
        };
        let main = main.to_string_lossy().into_owned();
        // 归一到主仓库自己的键（cwd 里的盘符大小写、分隔符可能与 gitdir 不同）
        let main_key = normalize_project_key(&main);
        let Some((_, main_key)) = keys.iter().find(|(norm, _)| *norm == main_key) else {
            continue;
        };
        if *main_key != real {
            mapping.dirs.get_mut(main_key).unwrap().worktrees.push(dir);
            mapping.merged_worktrees.insert(normalize_project_key(&real));
        }
    }
    mapping
}

/// 一个项目目录的提取结果。`real` 为 None（没取到 cwd）时记下当时的目录修改
/// 时间：之后只在目录内容变了（有新会话文件落盘）时才重读，不按节流窗口反复读
struct DirEntry {
    real: Option<String>,
    none_mtime: Option<std::time::SystemTime>,
}

/// 映射缓存：每个项目目录的真实路径（None = 查过但没取到 cwd），以及由它推出
/// 的映射。首页、项目列表、历史会话、按 id 找文件都只读 `current_project_mapping`，
/// 不各自扫描——同一条数据在所有入口同时可见
struct MappingCache {
    pairs: Vec<(PathBuf, DirEntry)>,
    mapping: ProjectMapping,
    refreshed_at: std::time::Instant,
}

/// 当前映射（所有读取入口的唯一来源）。每次调用只做一次 `read_dir` 对账：
/// - 新出现的项目目录立即纳入，且只读新目录，不全量重扫；
/// - 消失的目录移除；
/// - 距上次刷新超过节流窗口时，重查上次没取到 cwd 的目录（新项目的首个会话
///   稍后才落盘）、重算 worktree 并入（worktree 是缓存建好之后才建的）——
///   这两步只读 `.git` 文件和少量小目录，不做全量扫描。
///
/// 不依赖调用方手动失效：hook SessionStart 的失效只发生在跑终端的窗口进程，
/// 手机的读请求却在 Broker 进程执行，靠失效的话 Broker 看到的永远是它启动
/// 那一刻的项目集合
/// 提取一个项目目录的真实路径，没取到时记下目录修改时间（供之后判断要不要重读）
fn extract_dir_entry(dir: &Path) -> DirEntry {
    let real = extract_project_path_from_jsonl(dir);
    let none_mtime = real.is_none().then(|| fs::metadata(dir).and_then(|m| m.modified()).ok()).flatten();
    DirEntry { real, none_mtime }
}

fn current_project_mapping() -> ProjectMapping {
    let projects_dir = get_claude_dir().ok().map(|d| d.join("projects"));
    let names: Vec<PathBuf> = projects_dir
        .and_then(|d| fs::read_dir(d).ok())
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
        .unwrap_or_default();
    let name_set: std::collections::HashSet<&Path> = names.iter().map(PathBuf::as_path).collect();

    let mut cache = PROJECT_PATH_MAPPING
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    let now = std::time::Instant::now();
    let fresh = cache.is_none();
    let c = cache.get_or_insert_with(|| MappingCache {
        pairs: names.iter().map(|d| (d.clone(), extract_dir_entry(d))).collect(),
        mapping: ProjectMapping::default(),
        refreshed_at: now,
    });

    // 首次建表时映射还是空的，必须推导一次
    let mut dirty = fresh;
    for dir in &names {
        if !c.pairs.iter().any(|(d, _)| d == dir) {
            c.pairs.push((dir.clone(), extract_dir_entry(dir)));
            dirty = true;
        }
    }
    let before = c.pairs.len();
    c.pairs.retain(|(d, _)| name_set.contains(d.as_path()));
    dirty |= c.pairs.len() != before;

    if c.refreshed_at.elapsed() >= PROJECT_MAPPING_REBUILD_GAP {
        c.refreshed_at = now;
        // worktree 并入重算（.git 文件可能是缓存建好之后才出现的）
        dirty = true;
        for (dir, entry) in c.pairs.iter_mut() {
            if entry.real.is_some() {
                continue;
            }
            // 上次没取到 cwd：目录内容变了才重读（新项目的首个会话稍后才落盘）
            let mtime = fs::metadata(&*dir).and_then(|m| m.modified()).ok();
            if mtime != entry.none_mtime {
                *entry = extract_dir_entry(dir);
            }
        }
    }

    if dirty {
        let pairs = c.pairs.iter().filter_map(|(d, e)| e.real.clone().map(|r| (d.clone(), r))).collect();
        c.mapping = build_project_mapping_in(pairs);
    }
    c.mapping.clone()
}

/// 根据真实项目路径查找对应的 Claude 项目目录列表（own 在前、并入的 worktree 在后）
fn get_project_dirs(project_path: &str) -> Vec<PathBuf> {
    current_project_mapping()
        .dirs
        .get(project_path)
        .map(ProjectDirs::all)
        .unwrap_or_default()
}

/// 清除项目路径映射缓存（供外部调用以强制刷新）
pub fn invalidate_project_path_mapping() {
    *PROJECT_PATH_MAPPING
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
}

/// 从 JSONL 文件提取真实项目路径
///
/// 日志分级：目录里存在带对话内容（user / assistant 行）的会话文件却提取不出
/// cwd 才 warn（CLI 格式变化信号）；空目录、只有元数据伴生文件的目录（UUID
/// 文件名但只有 agent-name 等行，worktree 目录常见）、文件读取失败是正常状态，
/// debug 即可——否则 error.log 被无害信息刷屏（Mac 实例曾每次首页刷新刷 3 条 warn）
fn extract_project_path_from_jsonl(project_dir: &Path) -> Option<String> {
    #[cfg(test)]
    PROJECT_DIR_EXTRACT_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if !project_dir.exists() {
        return None;
    }

    // 从 JSONL/TXT 内容提取 cwd（单个目录项读取失败跳过该项，不放弃整个目录）
    let mut saw_conversation_file = false;
    for entry in fs::read_dir(project_dir).ok()?.flatten() {
        let path = entry.path();

        // 只读会话文件（`is_session_file_name`）
        let is_session_file = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(is_session_file_name);
        if is_session_file {
            match fs::read_to_string(&path) {
                Ok(content) => {
                    saw_conversation_file |=
                        content.contains(r#""type":"user""#) || content.contains(r#""type":"assistant""#);
                    // 读取所有行直到找到 cwd（通常在前几行，但不确定具体位置）
                    for line in content.lines() {
                        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                            if let Some(cwd) = json.get("cwd").and_then(|v| v.as_str()) {
                                return Some(cwd.to_string());
                            }
                        }
                    }
                }
                Err(e) => {
                    log::debug!("Could not read session file {:?}: {}", path, e);
                }
            }
        }
    }

    if saw_conversation_file {
        log::warn!(
            "Session files exist but no cwd found in {:?}",
            project_dir
        );
    } else {
        log::debug!(
            "No readable session files in {:?} (empty or non-session files only)",
            project_dir
        );
    }

    None
}

/// 获取项目目录最后修改时间
fn get_project_last_modified(project_dir: &Path) -> u64 {
    if !project_dir.exists() {
        return 0;
    }

    let mut max_time = 0u64;

    if let Ok(entries) = fs::read_dir(project_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_session_file = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(is_session_file_name);
            if is_session_file {
                if let Ok(meta) = fs::metadata(&path) {
                    if let Ok(modified) = meta.modified() {
                        let millis = modified
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis() as u64)
                            .unwrap_or(0);
                        max_time = max_time.max(millis);
                    }
                }
            }
        }
    }

    if max_time == 0 {
        if let Ok(meta) = fs::metadata(project_dir) {
            if let Ok(modified) = meta.modified() {
                max_time = modified
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
            }
        }
    }

    max_time
}

// ==================== 公开函数 ====================

/// 首页数据（一次遍历同时返回项目和近期会话）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeData {
    pub projects: Vec<Project>,
    pub recent_sessions: Vec<SessionInfo>,
    pub has_more: bool,
}

/// 项目列表 + 各项目的目录（含并入的 worktree 目录），按最后修改时间降序。
/// 数据来源与历史会话、按 id 找文件相同（`current_project_mapping`）
fn list_projects() -> Result<Vec<(Project, ProjectDirs)>> {
    let mapping = current_project_mapping();

    // 隐藏项目不展示（get_all_recent_sessions 等也经此过滤）
    let hidden = hidden_project_keys();

    let mut projects = Vec::new();

    for (real_path, dirs) in &mapping.dirs {
        // 跳过原始路径已不存在的项目
        if !Path::new(real_path).exists() {
            continue;
        }

        // worktree 不作为独立项目：其会话已并入主仓库
        if mapping.merged_worktrees.contains(&normalize_project_key(real_path)) {
            continue;
        }

        // 隐藏项目跳过（会话收集在同一循环内，连带跳过）
        if is_hidden_project(&hidden, real_path) {
            continue;
        }

        // 主仓库自己的目录与并入的 worktree 目录里最新的一份
        let last_modified = dirs.all().iter().map(|d| get_project_last_modified(d)).max().unwrap_or(0);

        projects.push((
            Project {
                path: real_path.clone(),
                name: Path::new(real_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(real_path)
                    .to_string(),
                last_session_id: None,
                last_cost: None,
                last_duration: Some(last_modified),
            },
            dirs.clone(),
        ));
    }

    // 按最后修改时间排序
    projects.sort_by(|a, b| {
        b.0.last_duration
            .unwrap_or(0)
            .cmp(&a.0.last_duration.unwrap_or(0))
    });

    Ok(projects)
}

/// 一次遍历获取首页所需全部数据，避免重复 IO
pub fn get_home_data(project_limit: usize, session_limit: usize) -> Result<HomeData> {
    let mut all_sessions = Vec::new();

    let mut listed = list_projects()?;

    // 同一次遍历中收集每个项目的前 3 条会话（并入的 worktree 会话在内）
    for (project, dirs) in &listed {
        all_sessions.extend(sessions_in_dirs(&dirs.all(), &project.path, 3, 0));
    }

    let has_more = listed.len() > project_limit;
    let paginated_projects: Vec<Project> = listed.into_iter().map(|(p, _)| p).take(project_limit).collect();

    all_sessions.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));
    all_sessions.truncate(session_limit);

    Ok(HomeData {
        projects: paginated_projects,
        recent_sessions: all_sessions,
        has_more,
    })
}

/// 获取项目列表（支持分页）
pub fn get_projects(limit: Option<usize>, offset: Option<usize>) -> Result<Vec<Project>> {
    let mut projects: Vec<Project> = list_projects()?.into_iter().map(|(p, _)| p).collect();

    // 分页
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(projects.len());
    let start = offset.min(projects.len());
    let end = (offset + limit).min(projects.len());

    Ok(projects.drain(start..end).collect())
}

/// 获取项目信息
pub fn get_project_info(path: &str) -> Result<Option<Project>> {
    let projects = get_projects(None, None)?;
    Ok(projects.iter().find(|p| p.path == path).cloned())
}

// ==================== 隐藏项目 ====================

/// 项目路径归一化（比对键）：统一分隔符、去尾斜杠、小写。
/// 隐藏记录与列表路径来自不同来源（用户隐藏时的列表路径 / 重新添加时的
/// 选择器路径），Windows 大小写与分隔符差异必须归一后比对
pub(crate) fn normalize_project_key(path: &str) -> String {
    path.replace('\\', "/").trim_end_matches('/').to_lowercase()
}

/// 隐藏项目键集合（config.hiddenProjects → 归一化）
pub(crate) fn hidden_project_keys() -> std::collections::HashSet<String> {
    get_app_config()
        .ok()
        .and_then(|c| c.hidden_projects)
        .unwrap_or_default()
        .iter()
        .map(|p| normalize_project_key(p))
        .collect()
}

/// 项目是否隐藏（路径归一化后比对）
pub(crate) fn is_hidden_project(keys: &std::collections::HashSet<String>, path: &str) -> bool {
    keys.contains(&normalize_project_key(path))
}

/// 隐藏项目：记录路径，首页项目列表/近期会话不再主动展示
/// （用户重新添加该项目时经 unhide_project 解除）
pub fn hide_project(path: &str) -> Result<()> {
    let hidden = get_app_config()?.hidden_projects.unwrap_or_default();
    let key = normalize_project_key(path);
    if hidden.iter().any(|p| normalize_project_key(p) == key) {
        return Ok(());
    }
    let mut next = hidden;
    next.push(path.to_string());
    update_app_config(serde_json::json!({ "hiddenProjects": next }))
}

/// 取消隐藏项目（新增项目再次打开时调用）
pub fn unhide_project(path: &str) -> Result<()> {
    let hidden = get_app_config()?.hidden_projects.unwrap_or_default();
    let key = normalize_project_key(path);
    let next: Vec<String> = hidden
        .into_iter()
        .filter(|p| normalize_project_key(p) != key)
        .collect();
    update_app_config(serde_json::json!({ "hiddenProjects": next }))
}

/// 授权项目（打开项目 = 显式授权，桌面/远程同一入口）：新项目 Claude
/// 未运行过、不在 ~/.claude/projects 时，远程 session.create 白名单的
/// 放行依据。幂等（归一化去重），隐藏语义由列表侧过滤（hide 优先于展示）
pub fn authorize_project(path: &str) -> Result<()> {
    let authorized = get_app_config()?.authorized_projects.unwrap_or_default();
    let key = normalize_project_key(path);
    if authorized.iter().any(|p| normalize_project_key(p) == key) {
        return Ok(());
    }
    let mut next = authorized;
    next.push(path.to_string());
    update_app_config(serde_json::json!({ "authorizedProjects": next }))
}

/// 授权项目列表（config.authorizedProjects 原始值；判定走 paths_equivalent）
pub(crate) fn authorized_project_paths() -> Vec<String> {
    get_app_config()
        .ok()
        .and_then(|c| c.authorized_projects)
        .unwrap_or_default()
}

/// 会话名提取 —— 复现 Claude Code CLI 的正本路径（名称唯一源 = transcript
/// JSONL，解析与 CLI 一致保证稳定）：
/// utils/listSessionsImpl.ts::parseSessionInfoFromLite +
/// utils/sessionStoragePortable.ts::extractFirstPromptFromHead
///
/// 优先级：customTitle(tail→head) > aiTitle(tail→head) > lastPrompt(tail)
///         > summary(tail) > firstPrompt(head)；全部缺失 → "Unnamed session"
/// 读取 head/tail 各 64KB（LITE_READ_BUF_SIZE 同值），不全文件扫描
pub(crate) fn extract_session_name(jsonl_path: &Path) -> String {
    let (head, tail) = read_head_tail(jsonl_path);
    session_name_from_windows(&head, &tail)
}

/// CLI 同路径：首行含 "isSidechain":true 的会话不出现在列表
/// （listSessionsImpl.ts 首行检查——子代理/sidechain 会话不进历史列表）
pub(crate) fn head_first_line_is_sidechain(head: &str) -> bool {
    first_line_is_sidechain(head.as_bytes())
}

/// head_first_line_is_sidechain 的字节版（搜索路径持有整文件字节时复用，免转 String）
pub(crate) fn first_line_is_sidechain(data: &[u8]) -> bool {
    let first_line = data.split(|&b| b == b'\n').next().unwrap_or(&[]);
    bytes_contains(first_line, br#""isSidechain":true"#)
        || bytes_contains(first_line, br#""isSidechain": true"#)
}

/// 字节子串查找（等长切片比较编译为 memcmp；不为此引入 memchr）
pub(crate) fn bytes_contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// 从 head/tail 窗口提取会话名（extract_session_name 的主体；调用方已持有
/// 窗口时复用，避免二次读文件——sidechain 检查与名称提取共用一次 IO）
pub(crate) fn session_name_from_windows(head: &str, tail: &str) -> String {
    if head.is_empty() && tail.is_empty() {
        return "Unnamed session".to_string();
    }

    let custom_title = extract_last_json_string_field(&tail, "customTitle")
        .or_else(|| extract_last_json_string_field(&head, "customTitle"))
        .or_else(|| extract_last_json_string_field(&tail, "aiTitle"))
        .or_else(|| extract_last_json_string_field(&head, "aiTitle"));
    if let Some(t) = custom_title.filter(|t| !t.is_empty()) {
        return t;
    }
    if let Some(lp) = extract_last_json_string_field(&tail, "lastPrompt").filter(|t| !t.is_empty()) {
        return lp;
    }
    if let Some(sum) = extract_last_json_string_field(&tail, "summary").filter(|t| !t.is_empty()) {
        return sum;
    }
    let first = extract_first_prompt_from_head(&head);
    if !first.is_empty() {
        return first;
    }
    "Unnamed session".to_string()
}

/// CLI 同值：head/tail lite 读缓冲（utils/sessionStoragePortable.ts LITE_READ_BUF_SIZE）
const LITE_READ_BUF_SIZE: usize = 65536;

/// 读文件首尾各 LITE_READ_BUF_SIZE 字节（小文件 tail=head）。任何错误返回
/// 空串对（上层回退 Unnamed）
fn read_head_tail(path: &Path) -> (String, String) {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else {
        return (String::new(), String::new());
    };
    let Ok(meta) = f.metadata() else {
        return (String::new(), String::new());
    };
    let size = meta.len() as usize;

    let mut head = vec![0u8; LITE_READ_BUF_SIZE.min(size)];
    if f.read_exact(&mut head).is_err() {
        return (String::new(), String::new());
    }

    let tail_offset = size.saturating_sub(LITE_READ_BUF_SIZE);
    let tail = if tail_offset > 0 {
        if f.seek(SeekFrom::Start(tail_offset as u64)).is_err() {
            return (String::from_utf8_lossy(&head).into_owned(), String::new());
        }
        let mut buf = vec![0u8; LITE_READ_BUF_SIZE];
        match f.read_exact(&mut buf) {
            Ok(_) => buf,
            Err(_) => return (String::from_utf8_lossy(&head).into_owned(), String::new()),
        }
    } else {
        Vec::new()
    };
    drop(f);
    head_tail_windows(&head, &tail)
}

/// 由 head/tail 字节窗口切出字符串（tail 为空 → tail=head，即小文件）。
/// 搜索路径已持有整文件字节，取首尾两段后同样经此进入名称提取，不再二次读盘
pub(crate) fn head_tail_windows(head: &[u8], tail: &[u8]) -> (String, String) {
    let head = String::from_utf8_lossy(head).into_owned();
    let tail = if tail.is_empty() {
        head.clone()
    } else {
        String::from_utf8_lossy(tail).into_owned()
    };
    (head, tail)
}
/// CLI 同路径：找文本中 `"key":"value"` / `"key": "value"` 的**最后一次**出现
/// （escape 感知扫描；值经标准 JSON unescape）
fn extract_last_json_string_field(text: &str, key: &str) -> Option<String> {
    let mut last: Option<String> = None;
    for pat in [format!("{q}{k}{q}:{q}", q = '"', k = key), format!("{q}{k}{q}: {q}", q = '"', k = key)] {
        let mut search_from = 0usize;
        while let Some(rel) = text[search_from..].find(&pat) {
            let idx = search_from + rel;
            let value_start = idx + pat.len();
            let bytes = text.as_bytes();
            let mut i = value_start;
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    // 用 serde 做标准 JSON unescape（含 \uXXXX）
                    let raw = &text[value_start..i];
                    if let Ok(v) = serde_json::from_str::<String>(&format!("{q}{r}{q}", q = '"', r = raw)) {
                        last = Some(v);
                    }
                    closed = true;
                    break;
                }
                i += 1;
            }
            // 值未闭合（head/tail 64KB 窗口截断行、CLI 并发写的残缺末行）：
            // CLI 的 indexOf 越界返回 -1 结束搜索；此处等价——不更新 last、
            // 停止该 pattern 的后续扫描（search_from 若置 i+1 会越界 panic）
            if !closed {
                break;
            }
            search_from = i + 1;
        }
    }
    last
}

/// CLI 同路径 SKIP_FIRST_PROMPT_PATTERN：
/// /^(?:\s*<[a-z][\w-]*[\s>]|\[Request interrupted by user[^\]]*\])/
/// —— 小写 XML 类标签开头（IDE 上下文/hook 输出/任务通知等）或中断标记
fn skip_first_prompt_pattern(s: &str) -> bool {
    let t = s.trim_start();
    if let Some(rest) = t.strip_prefix('<') {
        // [a-z] 起头的小写标签视为系统注入（大写如 <system-reminder> 由 CLI
        // 的 pattern 同样覆盖：<s 为小写。注意 CLI 正则只匹配小写起始字母）
        return rest.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    }
    t.starts_with("[Request interrupted by user")
}

/// 从文本中取 `<tag>...</tag>` 内文（command-name / bash-input 用）
fn find_delimited(s: &str, tag: &str) -> Option<String> {
    let open = format!("<{t}>", t = tag);
    let close = format!("</{t}>", t = tag);
    let start = s.find(&open)? + open.len();
    let end = s.find(&close)?;
    (end > start).then(|| s[start..end].to_string())
}

/// CLI 同路径 extractFirstPromptFromHead：head 逐行找第一条有效用户消息。
/// 跳过 tool_result / isMeta / isCompactSummary；slash 命令跳过但记首条作
/// fallback；`<bash-input>` 格式化为 `! <输入>`；系统注入类标签跳过；
/// 截断 200 字符 + '…'（CLI 为 200，非 CC-Box 旧值 50）
fn extract_first_prompt_from_head(head: &str) -> String {
    let (first, fallback) = first_prompt_and_fallback(head);
    // CLI 同值：没取到有效 prompt 时名字取 slash 命令兜底
    if first.is_empty() {
        fallback
    } else {
        first
    }
}

/// extract_first_prompt_from_head 的主体：返回 (首条有效 prompt, slash 命令兜底)。
/// 空壳判定（`is_slash_only_shell`）需要区分「没取到」和「只取到命令兜底」
fn first_prompt_and_fallback(head: &str) -> (String, String) {
    let mut command_fallback = String::new();
    for line in head.lines() {
        if !line.contains(r#""type":"user""#) && !line.contains(r#""type": "user""#) {
            continue;
        }
        if line.contains(r#""tool_result""#) {
            continue;
        }
        if line.contains(r#""isMeta":true"#) || line.contains(r#""isMeta": true"#) {
            continue;
        }
        if line.contains(r#""isCompactSummary":true"#) || line.contains(r#""isCompactSummary": true"#) {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if entry.get("type").and_then(|v| v.as_str()) != Some("user") {
            continue;
        }
        let Some(message) = entry.get("message") else { continue };
        let mut texts: Vec<String> = Vec::new();
        match message.get("content") {
            Some(serde_json::Value::String(s)) => texts.push(s.clone()),
            Some(serde_json::Value::Array(blocks)) => {
                for b in blocks {
                    if b.get("type").and_then(|v| v.as_str()) == Some("text") {
                        if let Some(t) = b.get("text").and_then(|v| v.as_str()) {
                            texts.push(t.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
        for raw in texts {
            let mut result = raw.replace('\n', " ").trim().to_string();
            if result.is_empty() {
                continue;
            }
            // slash 命令消息：跳过但记首条为 fallback
            if let Some(cmd) = find_delimited(&result, "command-name") {
                if !cmd.is_empty() {
                    if command_fallback.is_empty() {
                        command_fallback = cmd;
                    }
                    continue;
                }
            }
            // bash 输入格式化优先于通用 XML 跳过
            if let Some(bash) = find_delimited(&result, "bash-input") {
                return (format!("! {}", bash.trim()), command_fallback);
            }
            if skip_first_prompt_pattern(&result) {
                continue;
            }
            let chars: Vec<char> = result.chars().collect();
            if chars.len() > 200 {
                result = chars[..200].iter().collect::<String>().trim().to_string() + "\u{2026}";
            }
            return (result, command_fallback);
        }
    }
    (String::new(), command_fallback)
}

/// 会话文件名判定（CLI getSessionFilesWithMtime 同规则：文件名 = `<UUID>.jsonl`）。
/// 非 UUID 的 .jsonl 是 CLI 的元数据伴生文件（mode / worktree-state /
/// agent-name 等，worktree 隔离的后台代理会留下），不是会话；`agent-*` 子代理
/// transcript 同理。`.txt` 仅旧版 transcript 兼容保留
pub(crate) fn is_session_file_name(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    if ext == "txt" {
        return true;
    }
    ext == "jsonl" && is_uuid(stem)
}

/// 8-4-4-4-12 十六进制（CLI validateUuid 的文件名形态）
fn is_uuid(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, &c)| match i {
            8 | 13 | 18 | 23 => c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}

/// 轻量会话条目（仅文件元数据，不读内容）
#[derive(Clone)]
pub(crate) struct SessionEntry {
    pub(crate) session_id: String,
    pub(crate) path: PathBuf,
    pub(crate) last_active_at: u64,
}

/// 获取会话列表
/// 扫描单个 project 目录下的会话文件（仅 stat，不读内容；get_sessions 的
/// 第一遍，独立出来供测试直接喂临时目录）
pub(crate) fn collect_session_entries_in_dir(project_dir: &Path) -> Vec<SessionEntry> {
    let mut entries: Vec<SessionEntry> = Vec::new();
    if !project_dir.exists() {
        return entries;
    }
    let Ok(read_dir) = fs::read_dir(project_dir) else {
        return entries;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !is_session_file_name(name) {
            continue;
        }
        let session_id = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let last_active_at = fs::metadata(&path)
            .and_then(|m| m.modified())
            .map(|t| {
                t.duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        entries.push(SessionEntry {
            session_id,
            path,
            last_active_at,
        });
    }
    entries
}

/// 空壳会话：没有任何标题、lastPrompt、summary，名字只能取到 slash 命令兜底
/// （如只跑过 `/clear`）。worktree 隔离的后台代理每个留下一个这样的文件，
/// 曾以同名 "clear" 进列表且无对话可恢复。CLI 的 /resume 仍列出它们（名字同
/// 为命令名）；这里是 CC-Box 有意的偏离
fn is_slash_only_shell(head: &str, tail: &str) -> bool {
    let title = extract_last_json_string_field(tail, "customTitle")
        .or_else(|| extract_last_json_string_field(head, "customTitle"))
        .or_else(|| extract_last_json_string_field(tail, "aiTitle"))
        .or_else(|| extract_last_json_string_field(head, "aiTitle"));
    if title.is_some() {
        return false;
    }
    if extract_last_json_string_field(tail, "lastPrompt").is_some()
        || extract_last_json_string_field(tail, "summary").is_some()
    {
        return false;
    }
    let (first_prompt, command_fallback) = first_prompt_and_fallback(head);
    // 有任何回复就不是空壳：命令之后还有对话（哪怕提问和回复都被挤出了 head 窗口）
    // 的会话不能隐藏——CLI 的 /resume 也列出它们
    let has_reply =
        head.contains(r#""type":"assistant""#) || tail.contains(r#""type":"assistant""#);
    first_prompt.is_empty() && !command_fallback.is_empty() && !has_reply
}

/// 名称提取（CLI 同路径：sidechain 会话——首行 isSidechain——不出现在列表；
/// sidechain 检查与名称提取共用一次 head/tail 读）
pub(crate) fn entries_into_sessions(entries: Vec<SessionEntry>, project_path: &str) -> Vec<SessionInfo> {
    entries
        .into_iter()
        .filter_map(|e| {
            let (head, tail) = read_head_tail(&e.path);
            if head_first_line_is_sidechain(&head) {
                return None;
            }
            if is_slash_only_shell(&head, &tail) {
                return None;
            }
            Some(SessionInfo {
                session_id: e.session_id,
                name: session_name_from_windows(&head, &tail),
                project_path: project_path.to_string(),
                last_active_at: e.last_active_at,
            })
        })
        .collect()
}

pub fn get_sessions(project_path: &str, limit: usize, offset: usize) -> Result<Vec<SessionInfo>> {
    let project_dirs = get_project_dirs(project_path);

    if project_dirs.is_empty() {
        return Ok(Vec::new());
    }

    Ok(sessions_in_dirs(&project_dirs, project_path, limit, offset))
}

/// 项目目录列表 → 一页会话（历史列表与首页近期会话共用的唯一路径）：
/// 第一遍只扫文件名和元数据（不读内容），去重排序后分页，第二遍只读分页后的
/// 少量文件提取名称（sidechain / 空壳过滤在提取时）
pub(crate) fn sessions_in_dirs(dirs: &[PathBuf], project_path: &str, limit: usize, offset: usize) -> Vec<SessionInfo> {
    let mut entries: Vec<SessionEntry> = dirs
        .iter()
        .flat_map(|dir| collect_session_entries_in_dir(dir))
        .collect();
    entries = dedup_sessions_newest(entries);

    paginate_sessions(&entries, project_path, limit, offset)
}

/// 按 mtime 降序后同一会话 id 只留最新的一份（主仓库与 worktree 目录各有一份
/// 时；CLI deduplicateLogsBySessionId 同规则）
pub(crate) fn dedup_sessions_newest(mut entries: Vec<SessionEntry>) -> Vec<SessionEntry> {
    entries.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));
    entries.dedup_by(|a, b| a.session_id == b.session_id);
    entries
}

/// 分页（过滤之后）：sidechain / 空壳在名称提取时才被滤掉，所以按批读内容、
/// 滤完后数 offset 与 limit——排在前面的被滤掉时一页仍返回满 limit 条。
/// 每批只多读 `limit` 个文件的首尾，正常情况一轮即够
pub(crate) fn paginate_sessions(
    entries: &[SessionEntry],
    project_path: &str,
    limit: usize,
    offset: usize,
) -> Vec<SessionInfo> {
    let mut sessions: Vec<SessionInfo> = Vec::new();
    let mut skipped = 0usize;
    let batch = limit.max(1);
    let mut i = 0usize;
    while i < entries.len() && sessions.len() < limit {
        let end = (i + batch).min(entries.len());
        for s in entries_into_sessions(entries[i..end].to_vec(), project_path) {
            if skipped < offset {
                skipped += 1;
            } else {
                sessions.push(s);
            }
        }
        i = end;
    }
    sessions
}

/// 获取所有项目的近期会话（跨项目，按 lastActiveAt 降序排列）
pub fn get_all_recent_sessions(limit: usize) -> Result<Vec<SessionInfo>> {
    let mut all_sessions = Vec::new();

    // 每个项目只取前 3 条，减少 IO 开销。列表里已带各项目的目录：不再逐个项目
    // 重取映射（每次重取都要对账一遍）
    let per_project = 3.min(limit);
    for (project, dirs) in list_projects()? {
        all_sessions.extend(sessions_in_dirs(&dirs.all(), &project.path, per_project, 0));
    }

    // 按 lastActiveAt 降序排列
    all_sessions.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));

    // 截断到 limit 条
    all_sessions.truncate(limit);

    Ok(all_sessions)
}

/// 定位会话 transcript 文件：项目目录（`get_project_dirs`）下的 `{session_id}.jsonl`
/// 或 `.txt`；不存在返回 None
pub(crate) fn find_session_file(project_path: &str, session_id: &str) -> Option<PathBuf> {
    let jsonl = format!("{}.jsonl", session_id);
    let txt = format!("{}.txt", session_id);
    get_project_dirs(project_path)
        .iter()
        .flat_map(|dir| [dir.join(&jsonl), dir.join(&txt)])
        .find(|f| f.exists())
}

/// 按会话 id 从 transcript 解析显示名（名称唯一源；与历史/近期列表同一提取
/// 路径 extract_session_name）。文件不存在或尚无标题（"Unnamed session"：
/// 新会话首条 prompt 之前）返回 None——调用方保持无名，由前端回退
pub(crate) fn resolve_session_name(project_path: &str, session_id: &str) -> Option<String> {
    let file = find_session_file(project_path, session_id)?;
    let name = extract_session_name(&file);
    (name != "Unnamed session").then_some(name)
}

/// 获取会话总数
pub fn get_session_count(project_path: &str) -> Result<usize> {
    let project_dirs = get_project_dirs(project_path);

    if project_dirs.is_empty() {
        return Ok(0);
    }

    let mut count = 0;
    for project_dir in &project_dirs {
        if !project_dir.exists() {
            continue;
        }

        count += fs::read_dir(project_dir)?
            .filter(|e| {
                e.as_ref()
                    .ok()
                    .map(|entry| {
                        let path = entry.path();
                        path.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(is_session_file_name)
                    })
                    .unwrap_or(false)
            })
            .count();
    }

    Ok(count)
}

/// 获取会话详情
pub fn get_session_details(project_path: &str, session_id: &str) -> Result<Option<SessionDetails>> {
    let session_file = match find_session_file(project_path, session_id) {
        Some(f) => f,
        None => return Ok(None),
    };

    let content = fs::read_to_string(&session_file)?;
    let mut message_count = 0;
    let mut total_tokens = 0u64;
    let mut total_cost = 0.0;
    let mut created_at: Option<u64> = None;
    let mut name = "Unnamed session".to_string();

    for line in content.lines() {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
            // 创建时间
            if created_at.is_none() {
                if let Some(ts) = json.get("timestamp").and_then(|v| v.as_str()) {
                    created_at = Some(parse_timestamp(ts));
                }
            }

            // 消息计数
            let msg_type = json.get("type").and_then(|v| v.as_str());
            if msg_type == Some("user") || msg_type == Some("assistant") {
                message_count += 1;
            }

            // Token 统计
            if let Some(usage) = json.get("usage") {
                if let Some(input) = usage.get("input_tokens").and_then(|v| v.as_u64()) {
                    total_tokens += input;
                }
                if let Some(output) = usage.get("output_tokens").and_then(|v| v.as_u64()) {
                    total_tokens += output;
                }
            }

            // 成本
            if let Some(cost) = json.get("costUSD").and_then(|v| v.as_f64()) {
                total_cost += cost;
            }

            // 名称
            if msg_type == Some("custom-title") {
                if let Some(title) = json.get("customTitle").and_then(|v| v.as_str()) {
                    name = title.to_string();
                }
            }
        }
    }

    if name == "Unnamed session" {
        name = extract_session_name(&session_file);
    }

    let last_active_at = fs::metadata(&session_file)
        .and_then(|m| m.modified())
        .map(|t| {
            t.duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0)
        })
        .unwrap_or(0);

    Ok(Some(SessionDetails {
        session_id: session_id.to_string(),
        name,
        message_count,
        total_tokens: if total_tokens > 0 {
            Some(total_tokens)
        } else {
            None
        },
        total_cost: if total_cost > 0.0 {
            Some(total_cost)
        } else {
            None
        },
        created_at,
        last_active_at,
    }))
}

// ==================== 历史会话回收站 ====================

/// 回收站保留期（秒）：默认一个月后自动删除
const TRASH_RETENTION_SECS: u64 = 30 * 24 * 3600;

/// 回收站目录：~/.cc-box/trash/sessions/
fn trash_sessions_dir() -> Result<PathBuf> {
    Ok(get_gui_config_dir()?.join("trash").join("sessions"))
}

/// 删除历史会话：transcript 文件移入 ~/.cc-box 回收站（不直接删除，
/// 30 天后由 sweep_trash 清理）。运行中会话的 transcript 被写打开时
/// Windows 上 rename 失败，直接报错（前端列表本就不给运行中条目删除按钮）
pub fn delete_history_session(project_path: &str, session_id: &str) -> Result<()> {
    // session_id 是 uuid 文件名：拒绝路径分隔符等危险形态（防路径穿越）
    if session_id.is_empty()
        || session_id.starts_with('.')
        || session_id.contains(['/', '\\', ':'])
    {
        bail!("Invalid session id");
    }
    let file = get_project_dirs(project_path)
        .iter()
        .flat_map(|dir| {
            [
                dir.join(format!("{}.jsonl", session_id)),
                dir.join(format!("{}.txt", session_id)),
            ]
        })
        .find(|f| f.exists())
        .with_context(|| format!("Session transcript not found: {}", session_id))?;

    let trash = trash_sessions_dir()?;
    fs::create_dir_all(&trash)?;
    trash_move(&file, session_id, &trash)?;
    sweep_trash();
    Ok(())
}

/// 移入回收站（pub(crate) 供测试直接驱动任意目录）。
/// 文件名编码删除时刻（毫秒前缀）：rename 保留原 mtime（= 会话最后写入），
/// 不能作为回收期限依据
pub(crate) fn trash_move(file: &Path, session_id: &str, trash: &Path) -> Result<()> {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .context("System time before epoch")?
        .as_millis();
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e))
        .unwrap_or_default();
    let dest = trash.join(format!("{}_{}{}", now_ms, session_id, ext));
    fs::rename(file, &dest)
        .with_context(|| format!("Failed to move {}: {}", file.display(), "file may be in use"))?;
    log::info!(
        "[store] history session '{}' moved to trash: {}",
        session_id,
        dest.display()
    );
    Ok(())
}

/// 清理回收站中超过保留期的文件（启动时 + 每次删除后惰性触发）。
/// 删除时刻编码在文件名 `<millis>_<session_id>.<ext>` 前缀里
pub fn sweep_trash() {
    if let Ok(dir) = trash_sessions_dir() {
        sweep_trash_in(&dir);
    }
}

/// sweep_trash 的目录参数版（pub(crate) 供测试直接驱动任意目录）
pub(crate) fn sweep_trash_in(dir: &Path) {
    let Ok(now_ms) = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
    else {
        return;
    };
    let cutoff = now_ms - (TRASH_RETENTION_SECS as u128) * 1000;
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some((ts, _)) = name.split_once('_') else { continue };
        let Ok(ts) = ts.parse::<u128>() else { continue };
        if ts < cutoff {
            if let Err(e) = fs::remove_file(entry.path()) {
                log::warn!("[store] trash sweep failed for {}: {}", name, e);
            }
        }
    }
}

/// 会话搜索结果（含消息片段）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSearchResult {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub name: String,
    #[serde(rename = "projectPath")]
    pub project_path: String,
    #[serde(rename = "lastActiveAt")]
    pub last_active_at: u64,
    pub snippet: String,
}

/// 搜索会话消息内容（is_regex=true 时 query 按正则解释，不区分大小写；非法正则返回空）
pub fn search_session_messages(
    project_path: &str,
    query: &str,
    limit: usize,
    is_regex: bool,
) -> Result<Vec<SessionSearchResult>> {
    let project_dirs = get_project_dirs(project_path);
    if project_dirs.is_empty() {
        return Ok(Vec::new());
    }

    Ok(search_session_messages_in_dirs_mode(
        &project_dirs,
        project_path,
        query,
        limit,
        is_regex,
    ))
}

/// 字面量搜索（见 `search_session_messages_in_dirs_mode`）
pub(crate) fn search_session_messages_in_dirs(
    project_dirs: &[PathBuf],
    project_path: &str,
    query: &str,
    limit: usize,
) -> Vec<SessionSearchResult> {
    search_session_messages_in_dirs_mode(project_dirs, project_path, query, limit, false)
}

/// 在指定项目目录下搜索会话消息内容（核心逻辑，可测试）
/// 从每个文件最新行往回扫描，命中第一个匹配即停止，snippet 取最新匹配。
///
/// 只搜 user / assistant 消息的纯文本（content 为字符串，或块数组里的 text 块）；
/// tool_use / tool_result 不参与，否则搜 Edit 会命中所有会话。
///
/// 性能：字面量模式不做全量 JSON 解析（预筛见 `SearchQuery`）；正则模式无法预筛，
/// 逐条解析消息行（regex crate 保证线性时间，不会回溯卡死）
pub(crate) fn search_session_messages_in_dirs_mode(
    project_dirs: &[PathBuf],
    project_path: &str,
    query: &str,
    limit: usize,
    is_regex: bool,
) -> Vec<SessionSearchResult> {
    let Some(query) = SearchQuery::parse(query, is_regex) else {
        return Vec::new();
    };
    let mut results = Vec::new();

    for project_dir in project_dirs {
        if !project_dir.exists() {
            continue;
        }

        let entries = match fs::read_dir(project_dir) {
            Ok(e) => e,
            Err(_) => continue,
        };

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            let path = entry.path();

            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let is_agent = path
                .file_name()
                .map(|n| n.to_str().unwrap_or("").starts_with("agent-"))
                .unwrap_or(false);
            if ext != "jsonl" || is_agent {
                continue;
            }

            // 子代理（sidechain）会话不进历史列表，搜索结果同样不列
            let data = match fs::read(&path) {
                Ok(d) => d,
                Err(_) => continue,
            };
            if first_line_is_sidechain(&data) {
                continue;
            }

            // 整文件预筛：字面量关键词不在原始字节的小写副本里，无需解析
            if !query.may_match(&data) {
                continue;
            }

            let snippet = search_transcript_bytes(&data, &query);
            if let Some(snippet) = snippet {
                let size = data.len();
                let tail_offset = size.saturating_sub(LITE_READ_BUF_SIZE);
                let (head, tail) = if tail_offset > 0 {
                    (&data[..LITE_READ_BUF_SIZE], &data[tail_offset..])
                } else {
                    (&data[..], &data[0..0])
                };
                let (head, tail) = head_tail_windows(head, tail);
                let name = session_name_from_windows(&head, &tail);

                let last_active_at = fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .map(|t| {
                        t.duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis() as u64)
                            .unwrap_or(0)
                    })
                    .unwrap_or(0);

                results.push(SessionSearchResult {
                    session_id: path
                        .file_stem()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string(),
                    name,
                    project_path: project_path.to_string(),
                    last_active_at,
                    snippet,
                });
            }
        }
    }

    results.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));
    results.truncate(limit);
    results
}

/// 搜索条件：字面量子串，或不区分大小写的正则。两种模式都不区分大小写
pub(crate) enum SearchQuery {
    Literal {
        /// Unicode 小写后的关键词（最终比较用）
        lower: String,
        /// ASCII 小写后的字节（预筛用）
        needle: Vec<u8>,
        /// 预筛是否可靠，见 `query_prefilter_safe`
        prefilter: bool,
    },
    Regex(regex::Regex),
}

impl SearchQuery {
    /// 非法正则返回 None
    pub(crate) fn parse(query: &str, is_regex: bool) -> Option<SearchQuery> {
        if is_regex {
            return regex::RegexBuilder::new(query)
                .case_insensitive(true)
                .build()
                .ok()
                .map(SearchQuery::Regex);
        }
        Some(SearchQuery::Literal {
            lower: query.to_lowercase(),
            needle: query.to_ascii_lowercase().into_bytes(),
            prefilter: query_prefilter_safe(query),
        })
    }

    /// 预筛：返回 false 表示这段字节里不可能命中（整文件与单行两级共用）。
    /// 只有「预筛可靠」的字面量能下结论，正则与不可靠字面量一律返回 true（交给逐条解析）
    fn may_match(&self, data: &[u8]) -> bool {
        match self {
            SearchQuery::Literal { needle, prefilter: true, .. } => {
                bytes_contains(&data.to_ascii_lowercase(), needle)
            }
            _ => true,
        }
    }

    /// 文本里的首个命中，返回 (起始字符位置, 命中字符数)；未命中返回 None
    fn find_char_range(&self, text: &str) -> Option<(usize, usize)> {
        match self {
            SearchQuery::Literal { lower, .. } => {
                let text_lower = text.to_lowercase();
                let byte_pos = text_lower.find(lower.as_str())?;
                let len = text.chars().count();
                // to_lowercase 可能改变字符数（如 İ → i̇），位置钳在范围内防切片越界
                let start = text_lower[..byte_pos].chars().count().min(len);
                Some((start, lower.chars().count()))
            }
            SearchQuery::Regex(re) => {
                let m = re.find(text)?;
                Some((text[..m.start()].chars().count(), m.as_str().chars().count()))
            }
        }
    }
}

/// 字面量关键词能否按「ASCII 小写后的原始字节」预筛。
/// 不可靠的情形：JSON 原文里会被转义（引号、反斜杠、控制字符），或含有大小写的
/// 非 ASCII 字母（to_ascii_lowercase 不处理它们，正文的大小写变体与关键词对不上）。
/// 中文等无大小写的文字不受影响
pub(crate) fn query_prefilter_safe(query: &str) -> bool {
    !query.chars().any(|c| {
        matches!(c, '"' | '\\')
            || c.is_control()
            || (c as u32) > 0xFFFF
            || (!c.is_ascii() && (c.is_uppercase() || c.is_lowercase()))
    })
}

/// 行首 ROLE_HEAD 字节内出现 role 标记即消息行。
/// role 一定排在 message 内容之前；工具参数/思考里若带字面量 "role":"user"，
/// 该行本身也多半是消息行，多解析一行不出错（文本不含关键词就不会命中）
const ROLE_HEAD: usize = 800;
const ROLE_MARKERS: [&[u8]; 4] = [
    br#""role":"user""#,
    br#""role": "user""#,
    br#""role":"assistant""#,
    br#""role": "assistant""#,
];

pub(crate) fn is_message_line(line: &[u8]) -> bool {
    let head = &line[..line.len().min(ROLE_HEAD)];
    ROLE_MARKERS.iter().any(|m| bytes_contains(head, m))
}

/// 提取 user/assistant 消息的纯文本：content 为字符串取字符串，为数组则拼接 text 块
pub(crate) fn message_texts(json: &serde_json::Value) -> Vec<String> {
    let Some(content) = json.get("message").and_then(|m| m.get("content")) else {
        return Vec::new();
    };
    match content {
        serde_json::Value::String(s) => vec![s.clone()],
        serde_json::Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
            .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

/// 从尾往头在 transcript 字节里找最新一条命中的消息，返回 snippet
fn search_transcript_bytes(data: &[u8], query: &SearchQuery) -> Option<String> {
    for line in data.rsplit(|&b| b == b'\n') {
        if !is_message_line(line) {
            continue;
        }
        // 第二级筛：消息行不含关键词就不解析
        if !query.may_match(line) {
            continue;
        }
        let json: serde_json::Value = match serde_json::from_slice(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for text in message_texts(&json) {
            if let Some(snippet) = make_search_snippet(&text, query) {
                return Some(snippet);
            }
        }
    }
    None
}

/// 文本命中时截取命中位置附近的片段。
/// 窗口取命中前 60、后 200 字符（前端按 3 行截断显示），空白折叠为单空格
/// （保留换行会让空行占满 3 行）
fn make_search_snippet(text: &str, query: &SearchQuery) -> Option<String> {
    let (char_pos, hit_len) = query.find_char_range(text)?;
    let chars: Vec<char> = text.chars().collect();
    let start = char_pos.saturating_sub(60);
    let end = (char_pos + hit_len + 200).min(chars.len());
    let raw: String = chars[start..end].iter().collect();
    let mut collapsed = String::with_capacity(raw.len());
    let mut in_ws = false;
    for ch in raw.chars() {
        if ch.is_whitespace() {
            if !in_ws {
                collapsed.push(' ');
                in_ws = true;
            }
        } else {
            in_ws = false;
            collapsed.push(ch);
        }
    }
    let collapsed = collapsed.trim();
    Some(if start > 0 || end < chars.len() {
        format!("...{}...", collapsed)
    } else {
        collapsed.to_string()
    })
}

/// 解析 ISO 时间戳
pub(crate) fn parse_timestamp(ts: &str) -> u64 {
    // 简单解析 ISO 格式时间戳
    // 2024-01-01T00:00:00Z -> milliseconds
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts) {
        dt.timestamp_millis() as u64
    } else {
        0
    }
}

/// 获取应用配置
pub fn get_app_config() -> Result<AppConfig> {
    let config_path = get_gui_config_path()?;

    if !config_path.exists() {
        return Ok(AppConfig {
            default_continue: Some(true),
            default_skip_permissions: Some(false),
            default_custom_args: Some("".to_string()),
            theme: Some("light".to_string()),
            font_size: Some(12),
            hidden_projects: Some(Vec::new()),
            ..Default::default()
        });
    }

    let content = fs::read_to_string(&config_path)?;
    // 容忍 UTF-8 BOM：部分编辑器/PowerShell 写回会带 BOM，serde_json 直接报错
    // 会让整个配置读不出来（安装器写路径、前端更新配置全部失败）
    let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
    let config: AppConfig =
        serde_json::from_str(content).context("Failed to parse config.json")?;

    Ok(config)
}

/// config.json 写入互斥：多线程（多实例共享文件）读-合并-写竞争防护
static CONFIG_WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 跨进程配置锁：Broker 与多个 GUI 共享 config.json，进程内互斥不够。
/// OS advisory lock 在进程崩溃时自动释放；最多等待 500ms，超时继续写
/// （宁可极小概率丢一个字段，也不能让 UI 命令卡死）。
struct ConfigFileLock(#[allow(dead_code)] crate::file_lock::FileLock);

fn acquire_config_file_lock(dir: &std::path::Path) -> Option<ConfigFileLock> {
    let path = dir.join("config.lock");
    for _ in 0..20 {
        if let Ok(lock) = crate::file_lock::FileLock::try_exclusive(&path) {
            return Some(ConfigFileLock(lock));
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    log::warn!("[config] cross-process lock timeout; proceeding");
    None
}

/// 更新应用配置（读-合并-写全程持锁；临时文件 + rename 原子落盘——
/// 直接 fs::write 截断写会让并发读者拿到半截 JSON，进而触发身份重建
/// 等灾难性默认值）
pub fn update_app_config(updates: serde_json::Value) -> Result<()> {
    update_app_config_with(|_| Ok(updates))
}

/// 读-改-写更新：回调拿到锁内读到的当前配置，返回要合并的 updates。
/// 「先 get_app_config 再 update_app_config」两步之间的读不在锁内，并发写会互相
/// 覆盖（丢失更新）；需要依据现有值修改的写入一律走这里
pub fn update_app_config_with<F>(f: F) -> Result<()>
where
    F: FnOnce(&AppConfig) -> Result<serde_json::Value>,
{
    let _guard = CONFIG_WRITE_LOCK.lock();

    let config_path = get_gui_config_path()?;
    let config_dir = config_path
        .parent()
        .context("Could not get parent directory of config path")?;

    if !config_dir.exists() {
        fs::create_dir_all(config_dir)?;
    }
    // 跨进程互斥必须覆盖 read-merge-write 全过程（Broker 与 GUI 并发写）
    let _file_lock = acquire_config_file_lock(config_dir);

    let existing = get_app_config()?;
    let updates = f(&existing)?;
    let existing_json = serde_json::to_value(existing)?;

    let merged = merge_json_values(existing_json, updates);

    let content = serde_json::to_string_pretty(&merged)?;
    let tmp_path = config_path.with_extension("json.tmp");
    fs::write(&tmp_path, &content)?;
    // Windows: rename 到已存在目标偶发失败（目标被读方短暂打开等）；先重试
    // 一次，仍失败才走 remove+rename。remove 与 rename 之间被杀会丢整个文件
    // （曾因前端写风暴高频触发此窗口，remote 配置整体丢失），remove 前先把
    // 现文件挪到 .bak 保底可恢复
    if fs::rename(&tmp_path, &config_path).is_err() {
        std::thread::sleep(std::time::Duration::from_millis(20));
        if fs::rename(&tmp_path, &config_path).is_err() {
            let _ = fs::rename(&config_path, config_path.with_extension("json.bak"));
            let _ = fs::remove_file(&config_path);
            fs::rename(&tmp_path, &config_path)?;
        }
    }

    Ok(())
}

/// 合并 JSON 值
pub(crate) fn merge_json_values(base: serde_json::Value, updates: serde_json::Value) -> serde_json::Value {
    match (base, updates) {
        (serde_json::Value::Object(mut base_map), serde_json::Value::Object(updates_map)) => {
            for (key, value) in updates_map {
                if value.is_null() {
                    base_map.remove(&key);
                } else {
                    base_map.insert(key, value);
                }
            }
            serde_json::Value::Object(base_map)
        }
        (_, updates) => updates,
    }
}

/// 获取默认 Claude 选项
pub fn get_default_claude_options() -> Result<DefaultClaudeOptions> {
    let config = get_app_config()?;
    Ok(DefaultClaudeOptions {
        continue_opt: config.default_continue,
        resume: None,
        skip_permissions: config.default_skip_permissions,
        custom_args: config.default_custom_args,
    })
}

/// 保存默认 Claude 选项
pub fn save_default_claude_options(options: DefaultClaudeOptions) -> Result<()> {
    let updates = serde_json::json!({
        "defaultContinue": options.continue_opt,
        "defaultSkipPermissions": options.skip_permissions,
        "defaultCustomArgs": options.custom_args,
    });
    update_app_config(updates)?;
    Ok(())
}

/// 保存最近打开项目
pub fn save_last_project(path: &str) -> Result<()> {
    let updates = serde_json::json!({
        "lastOpenedProject": path,
    });
    update_app_config(updates)?;
    Ok(())
}

/// 获取项目配置
pub fn get_project_config(project_path: &str) -> Result<ProjectConfig> {
    let mut config = ProjectConfig::default();

    // 读取基本配置
    config.basic = read_basic_config(project_path)?;

    // 读取 MCP 配置
    config.mcp = read_mcp_config(project_path)?;

    // 读取 Skills 配置
    config.skills = read_skills_config(project_path)?;

    // 读取 Agents 配置
    config.agents = read_agents_config(project_path)?;

    // 读取 Hooks 配置
    config.hooks = read_hooks_config(project_path)?;

    Ok(config)
}

// ==================== 配置读取辅助函数 ====================

/// 会话默认使用的模型与 effort（阅读器欢迎卡片用）。合并设置里的 `model` / `effortLevel`，
/// 优先级同 Claude Code：项目 `.claude/settings.local.json` > 项目 `.claude/settings.json` >
/// 用户 settings.json。会话里用 /model、/effort 临时切换的不落盘，这里读不到
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelEffort {
    pub model: Option<String>,
    pub effort: Option<String>,
}

/// 从按优先级从低到高排列的设置层里取 `model` / `effortLevel`（后面的层覆盖前面的；空串忽略）
pub(crate) fn merge_model_effort(layers: &[serde_json::Value]) -> ModelEffort {
    let pick = |key: &str| {
        // 空串不当成值：后面的层写空串时继续往前找（find_map 之后才过滤的话，
        // 空串会先被选中、再被滤成 None，把上一层的值清掉）
        layers
            .iter()
            .rev()
            .find_map(|v| v.get(key).and_then(|x| x.as_str()).filter(|s| !s.is_empty()))
            .map(str::to_owned)
    };
    ModelEffort {
        model: pick("model"),
        effort: pick("effortLevel"),
    }
}

pub fn get_model_effort(project_path: &str) -> Result<ModelEffort> {
    let read = |path: PathBuf| {
        fs::read_to_string(path)
            .ok()
            .and_then(|c| serde_json::from_str::<serde_json::Value>(&c).ok())
            .unwrap_or(serde_json::Value::Null)
    };
    let layers = [
        read(claude_config_dir()?.join("settings.json")),
        read(PathBuf::from(project_path).join(".claude").join("settings.json")),
        read(PathBuf::from(project_path).join(".claude").join("settings.local.json")),
    ];
    Ok(merge_model_effort(&layers))
}

fn read_basic_config(project_path: &str) -> Result<Vec<BasicConfigItem>> {
    let mut result = Vec::new();

    // 用户级 <claude config>/settings.json（尊重 CLAUDE_CONFIG_DIR）
    let user_settings = claude_config_dir()?.join("settings.json");
    if user_settings.exists() {
        if let Ok(content) = fs::read_to_string(&user_settings) {
            if let Ok(settings) = serde_json::from_str::<serde_json::Value>(&content) {
                result.push(BasicConfigItem {
                    model: settings
                        .get("model")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    theme: settings
                        .get("theme")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    editor_mode: settings
                        .get("editorMode")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    auto_connect_ide: settings.get("autoConnectIde").and_then(|v| v.as_bool()),
                    permissions: parse_permissions(&settings),
                    env: settings.get("env").cloned(),
                    source: ConfigSource {
                        source_type: "user".to_string(),
                        label: "User".to_string(),
                        path: Some(user_settings.to_string_lossy().to_string()),
                    },
                });
            }
        }
    }

    // 项目级 .claude/settings.json
    let project_settings = PathBuf::from(project_path)
        .join(".claude")
        .join("settings.json");
    if project_settings.exists() {
        if let Ok(content) = fs::read_to_string(&project_settings) {
            if let Ok(settings) = serde_json::from_str::<serde_json::Value>(&content) {
                result.push(BasicConfigItem {
                    model: settings
                        .get("model")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    theme: settings
                        .get("theme")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    editor_mode: settings
                        .get("editorMode")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    auto_connect_ide: settings.get("autoConnectIde").and_then(|v| v.as_bool()),
                    permissions: parse_permissions(&settings),
                    env: settings.get("env").cloned(),
                    source: ConfigSource {
                        source_type: "project".to_string(),
                        label: "Project".to_string(),
                        path: Some(project_settings.to_string_lossy().to_string()),
                    },
                });
            }
        }
    }

    // 本地级 .claude/settings.local.json
    let local_settings = PathBuf::from(project_path)
        .join(".claude")
        .join("settings.local.json");
    if local_settings.exists() {
        if let Ok(content) = fs::read_to_string(&local_settings) {
            if let Ok(settings) = serde_json::from_str::<serde_json::Value>(&content) {
                result.push(BasicConfigItem {
                    model: None,
                    theme: None,
                    editor_mode: None,
                    auto_connect_ide: None,
                    permissions: parse_permissions(&settings),
                    env: settings.get("env").cloned(),
                    source: ConfigSource {
                        source_type: "local".to_string(),
                        label: "Local".to_string(),
                        path: Some(local_settings.to_string_lossy().to_string()),
                    },
                });
            }
        }
    }

    Ok(result)
}

fn parse_permissions(settings: &serde_json::Value) -> Option<PermissionsConfig> {
    settings.get("permissions").map(|p| PermissionsConfig {
        allow: p.get("allow").and_then(|v| v.as_array()).map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.to_string())
                .collect()
        }),
        deny: p.get("deny").and_then(|v| v.as_array()).map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.to_string())
                .collect()
        }),
    })
}

fn read_mcp_config(project_path: &str) -> Result<Vec<McpServerItem>> {
    let mut result = Vec::new();

    // 项目级 .mcp.json
    let project_mcp = PathBuf::from(project_path).join(".mcp.json");
    if project_mcp.exists() {
        if let Ok(content) = fs::read_to_string(&project_mcp) {
            if let Ok(mcp) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(servers) = mcp.get("mcpServers").and_then(|v| v.as_object()) {
                    for (name, config) in servers {
                        result.push(parse_mcp_server(name, config, "project", &project_mcp));
                    }
                }
            }
        }
    }

    // 用户级 ~/.claude.json 的 mcpServers
    let home = dirs::home_dir().context("Home directory not found")?;
    let user_config_path = home.join(".claude.json");
    if user_config_path.exists() {
        if let Ok(content) = fs::read_to_string(&user_config_path) {
            if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(servers) = config.get("mcpServers").and_then(|v| v.as_object()) {
                    for (name, server_config) in servers {
                        result.push(parse_mcp_server(
                            name,
                            server_config,
                            "user",
                            &user_config_path,
                        ));
                    }
                }
            }
        }
    }

    Ok(result)
}

fn parse_mcp_server(
    name: &str,
    config: &serde_json::Value,
    source_type: &str,
    path: &Path,
) -> McpServerItem {
    McpServerItem {
        name: name.to_string(),
        server_type: config
            .get("type")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        command: config
            .get("command")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        args: config.get("args").and_then(|v| v.as_array()).map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.to_string())
                .collect()
        }),
        env: config.get("env").cloned(),
        url: config
            .get("url")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        source: ConfigSource {
            source_type: source_type.to_string(),
            label: source_type.to_string(),
            path: Some(path.to_string_lossy().to_string()),
        },
    }
}

fn read_skills_config(project_path: &str) -> Result<Vec<SkillItem>> {
    let mut result = Vec::new();

    // 项目级
    let project_skills_dir = PathBuf::from(project_path).join(".claude").join("skills");
    if project_skills_dir.exists() {
        for entry in fs::read_dir(&project_skills_dir)? {
            let entry = entry?;
            if entry.path().is_dir() {
                let skill_file = entry.path().join("SKILL.md");
                if skill_file.exists() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let description = extract_md_description(&skill_file);
                    result.push(SkillItem {
                        name,
                        description,
                        path: skill_file.to_string_lossy().to_string(),
                        source: ConfigSource {
                            source_type: "project".to_string(),
                            label: "Project".to_string(),
                            path: Some(skill_file.to_string_lossy().to_string()),
                        },
                    });
                }
            }
        }
    }

    // 用户级 <claude config>/skills/<name>/SKILL.md（尊重 CLAUDE_CONFIG_DIR）
    let user_skills_dir = claude_config_dir()?.join("skills");
    if user_skills_dir.exists() {
        for entry in fs::read_dir(&user_skills_dir)? {
            let entry = entry?;
            if entry.path().is_dir() {
                let skill_file = entry.path().join("SKILL.md");
                if skill_file.exists() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let description = extract_md_description(&skill_file);
                    result.push(SkillItem {
                        name,
                        description,
                        path: skill_file.to_string_lossy().to_string(),
                        source: ConfigSource {
                            source_type: "user".to_string(),
                            label: "User".to_string(),
                            path: Some(skill_file.to_string_lossy().to_string()),
                        },
                    });
                }
            }
        }
    }

    Ok(result)
}

fn read_agents_config(project_path: &str) -> Result<Vec<AgentItem>> {
    let mut result = Vec::new();

    // 项目级
    let project_agents_dir = PathBuf::from(project_path).join(".claude").join("agents");
    if project_agents_dir.exists() {
        for entry in fs::read_dir(&project_agents_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|e| e == "md").unwrap_or(false) {
                let (name, description, _) = parse_agent_frontmatter(&path)
                    .unwrap_or_else(|| {
                        let fallback = path.file_stem()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        (fallback, extract_md_description(&path), None)
                    });
                result.push(AgentItem {
                    name,
                    description,
                    path: path.to_string_lossy().to_string(),
                    source: ConfigSource {
                        source_type: "project".to_string(),
                        label: "Project".to_string(),
                        path: Some(path.to_string_lossy().to_string()),
                    },
                });
            }
        }
    }

    // 用户级 <claude config>/agents/*.md（尊重 CLAUDE_CONFIG_DIR）
    let user_agents_dir = claude_config_dir()?.join("agents");
    if user_agents_dir.exists() {
        for entry in fs::read_dir(&user_agents_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|e| e == "md").unwrap_or(false) {
                let (name, description, _) = parse_agent_frontmatter(&path)
                    .unwrap_or_else(|| {
                        let fallback = path.file_stem()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        (fallback, extract_md_description(&path), None)
                    });
                result.push(AgentItem {
                    name,
                    description,
                    path: path.to_string_lossy().to_string(),
                    source: ConfigSource {
                        source_type: "user".to_string(),
                        label: "User".to_string(),
                        path: Some(path.to_string_lossy().to_string()),
                    },
                });
            }
        }
    }

    Ok(result)
}

/// 从文件系统读取 user/project agents，返回 AgentInfo（与 CLI 源码 loadMarkdownFilesForSubdir 一致）
fn read_agents_from_filesystem(project_path: &str) -> Result<Vec<AgentInfo>> {
    let mut agents = Vec::new();

    // 项目级
    let project_agents_dir = PathBuf::from(project_path).join(".claude").join("agents");
    if project_agents_dir.exists() {
        if let Ok(entries) = fs::read_dir(&project_agents_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false) {
                    let (name, description, model) = parse_agent_frontmatter(&path)
                        .unwrap_or_else(|| {
                            let fallback = path.file_stem()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            (fallback, extract_md_description(&path), None)
                        });
                    agents.push(AgentInfo {
                        name: name.clone(),
                        display_name: name.clone(),
                        description,
                        source_type: "project".to_string(),
                        source_label: "Project".to_string(),
                        model,
                        invoke_format: format!("@\"{} (agent)\"", name),
                        enabled: true,
                    });
                }
            }
        }
    }

    // 用户级 <claude config>/agents/*.md（尊重 CLAUDE_CONFIG_DIR）
    let user_agents_dir = claude_config_dir()?.join("agents");
    if user_agents_dir.exists() {
        if let Ok(entries) = fs::read_dir(&user_agents_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false) {
                    let (name, description, model) = parse_agent_frontmatter(&path)
                        .unwrap_or_else(|| {
                            let fallback = path.file_stem()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            (fallback, extract_md_description(&path), None)
                        });
                    agents.push(AgentInfo {
                        name: name.clone(),
                        display_name: name.clone(),
                        description,
                        source_type: "user".to_string(),
                        source_label: "User".to_string(),
                        model,
                        invoke_format: format!("@\"{} (agent)\"", name),
                        enabled: true,
                    });
                }
            }
        }
    }

    // 3. 从 disabled 备份目录读取用户级 agents（原位灰显）
    if let Ok(disabled_agents_dir) = get_disabled_subdir("agents") {
        if disabled_agents_dir.exists() {
            if let Ok(entries) = fs::read_dir(&disabled_agents_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map(|e| e == "md").unwrap_or(false) {
                        let name = path
                            .file_stem()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let (parsed_name, description, model) = parse_agent_frontmatter(&path)
                            .unwrap_or_else(|| {
                                (name.clone(), extract_md_description(&path), None)
                            });
                        agents.push(AgentInfo {
                            name: parsed_name.clone(),
                            display_name: parsed_name.clone(),
                            description,
                            source_type: "user".to_string(),
                            source_label: "User (Disabled)".to_string(),
                            model,
                            invoke_format: format!("@\"{} (agent)\"", parsed_name),
                            enabled: false,
                        });
                    }
                }
            }
        }
    }

    Ok(agents)
}

pub(crate) fn read_hooks_config(project_path: &str) -> Result<Vec<HookItem>> {
    let mut result = Vec::new();

    let settings_paths: Vec<(PathBuf, &str)> = vec![
        (claude_config_dir()?.join("settings.json"), "user"),
        (
            PathBuf::from(project_path)
                .join(".claude")
                .join("settings.json"),
            "project",
        ),
        (
            PathBuf::from(project_path)
                .join(".claude")
                .join("settings.local.json"),
            "local",
        ),
    ];

    for (path, source_type) in settings_paths {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(settings) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(hooks) = settings.get("hooks").and_then(|v| v.as_object()) {
                        for (event, hook_list) in hooks {
                            if let Some(list) = hook_list.as_array() {
                                for hook in list {
                                    let hook_list = hook.get("hooks").and_then(|h| h.as_array());
                                    let first = crate::store::hook_first(hook);
                                    result.push(HookItem {
                                        event: event.to_string(),
                                        matcher: hook
                                            .get("matcher")
                                            .and_then(|v| v.as_str())
                                            .map(|s| s.to_string()),
                                        command: hook_summary(first),
                                        // hook 类型在首个 hook 对象上（type: command/http/…）
                                        hook_type: first
                                            .and_then(|h| h.get("type"))
                                            .and_then(|v| v.as_str())
                                            .map(|s| s.to_string()),
                                        hook_count: hook_list.map(|a| a.len()).unwrap_or(1),
                                        timeout: hook_list
                                            .and_then(|a| a.first())
                                            .and_then(|h| h.get("timeout"))
                                            .and_then(|v| v.as_u64()),
                                        source: ConfigSource {
                                            source_type: source_type.to_string(),
                                            label: source_type.to_string(),
                                            path: Some(path.to_string_lossy().to_string()),
                                        },
                                        raw: Some(hook.clone()),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(result)
}

/// 从 Markdown 提取描述
/// 优先从 YAML frontmatter 的 description 字段读取，其次从正文提取第一行非空非标题内容
pub(crate) fn extract_md_description(path: &Path) -> Option<String> {
    if let Ok(content) = fs::read_to_string(path) {
        let lines = content.lines().collect::<Vec<_>>();

        // 检查是否有 YAML frontmatter
        if lines.first().map(|l| l.trim() == "---") == Some(true) {
            // 在 frontmatter 中查找 description 字段（支持 `>-` / `|` 块标量）
            let mut i = 1;
            while i < lines.len() {
                if lines[i].trim() == "---" {
                    break;
                }
                if let Some(desc) = lines[i].strip_prefix("description:") {
                    let desc = desc.trim();
                    if is_block_scalar_indicator(desc) {
                        let (block, next) = parse_block_scalar(&lines, i + 1, desc);
                        if !block.is_empty() {
                            return Some(block);
                        }
                        i = next;
                        continue;
                    }
                    if !desc.is_empty() {
                        return Some(unquote_yaml(desc));
                    }
                }
                i += 1;
            }
        }

        // 后备：跳过 frontmatter，从正文提取第一行非空非标题
        let mut start = 0;
        if lines.first().map(|l| l.trim() == "---") == Some(true) {
            for (i, line) in lines.iter().skip(1).enumerate() {
                if line.trim() == "---" {
                    start = i + 2;
                    break;
                }
            }
        }

        for line in lines.iter().skip(start) {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with("---") {
                return Some(trimmed.to_string());
            }
        }
    }

    Some("No description".to_string())
}

// ==================== Agent 和 MCP 动态获取 ====================

/// Skill 信息（用于面板显示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInfo {
    /// Skill 名称（如 "deploy" 或 "paper-tool:paper-search"）
    pub name: String,
    /// 显示名称（去除前缀）
    #[serde(rename = "displayName")]
    pub display_name: String,
    /// 描述
    pub description: Option<String>,
    /// 来源类型：project、user、plugin
    #[serde(rename = "sourceType")]
    pub source_type: String,
    /// 来源标签
    #[serde(rename = "sourceLabel")]
    pub source_label: String,
    /// 调用格式（如 "/deploy" 或 "/paper-tool:paper-search"）
    #[serde(rename = "invokeFormat")]
    pub invoke_format: String,
    /// 是否启用（仅 user 源可能为 false；project/plugin 始终 true）
    #[serde(rename = "enabled", default = "default_true")]
    pub enabled: bool,
}

/// Plugin 内部 Skill 信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSkill {
    /// Skill 名称（不含 plugin 前缀）
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 调用格式
    #[serde(rename = "invokeFormat")]
    pub invoke_format: String,
}

/// Plugin 内部 Agent 信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginAgent {
    /// Agent 名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 模型（如 haiku、sonnet、inherit）
    pub model: Option<String>,
    /// 调用格式
    #[serde(rename = "invokeFormat")]
    pub invoke_format: String,
}

/// YAML 块标量指示符（`>` 折叠 / `|` 字面量，可带 `-`/`+` chomping）
pub(crate) fn is_block_scalar_indicator(v: &str) -> bool {
    matches!(v, ">" | ">-" | ">+" | "|" | "|-" | "|+")
}

/// 去掉 YAML 标量两侧的配对引号（不做转义解码，仅去掉字面引号）
pub(crate) fn unquote_yaml(v: &str) -> String {
    let t = v.trim();
    if t.len() >= 2 {
        let b = t.as_bytes();
        if (b[0] == b'"' && b[t.len() - 1] == b'"') || (b[0] == b'\'' && b[t.len() - 1] == b'\'') {
            return t[1..t.len() - 1].to_string();
        }
    }
    t.to_string()
}

/// 读取块标量体：从 start 行起收集所有缩进行（空行属于体内），到首个同级/更高层键止。
/// 折叠（`>`）相邻非空行以空格连接；字面量（`|`）保留换行。返回（值, 下一行索引）。
pub(crate) fn parse_block_scalar(lines: &[&str], start: usize, indicator: &str) -> (String, usize) {
    let mut body: Vec<&str> = Vec::new();
    let mut i = start;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            body.push("");
            i += 1;
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            body.push(line);
            i += 1;
        } else {
            break;
        }
    }
    let indent = body
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    if indicator.starts_with('>') {
        let mut prev_blank = false;
        for l in &body {
            let t = l.get(indent..).unwrap_or("").trim_end();
            if t.is_empty() {
                prev_blank = true;
                continue;
            }
            if !out.is_empty() && !prev_blank {
                out.push(' ');
            }
            out.push_str(t);
            prev_blank = false;
        }
    } else {
        for l in &body {
            out.push_str(l.get(indent..).unwrap_or("").trim_end());
            out.push('\n');
        }
    }
    (out.trim().to_string(), i)
}

/// 从 agent .md 文件解析 frontmatter（与 CLI 源码 frontmatterParser.ts + loadAgentsDir.ts 一致）
/// 提取 name、description、model 三个字段
fn parse_agent_frontmatter(path: &Path) -> Option<(String, Option<String>, Option<String>)> {
    let content = fs::read_to_string(path).ok()?;
    let lines: Vec<&str> = content.lines().collect();

    if lines.first().map(|l| l.trim()) != Some("---") {
        return None;
    }

    let mut end_idx = None;
    for (i, line) in lines.iter().enumerate().skip(1) {
        if line.trim() == "---" {
            end_idx = Some(i);
            break;
        }
    }
    let end_idx = end_idx?;

    let mut name: Option<String> = None;
    let mut description: Option<String> = None;
    let mut model: Option<String> = None;

    let mut i = 1;
    while i < end_idx {
        let trimmed = lines[i].trim();
        if let Some(val) = trimmed.strip_prefix("description:") {
            let val = val.trim();
            if is_block_scalar_indicator(val) {
                let (block, next) = parse_block_scalar(&lines, i + 1, val);
                if !block.is_empty() {
                    description = Some(block);
                }
                i = next;
                continue;
            }
            if !val.is_empty() {
                description = Some(unquote_yaml(val));
            }
        } else if let Some(val) = trimmed.strip_prefix("name:") {
            let val = val.trim();
            if !val.is_empty() {
                name = Some(unquote_yaml(val));
            }
        } else if let Some(val) = trimmed.strip_prefix("model:") {
            let val = val.trim();
            if !val.is_empty() {
                model = Some(unquote_yaml(val));
            }
        }
        i += 1;
    }

    // name 是必需字段（与源码 parseAgentFromMarkdown 一致）
    name.map(|n| (n, description, model))
}

/// 从 SKILL.md 文件解析 frontmatter 中的 description（与 CLI 源码 loadSkillsDir.ts 一致）
/// 优先取 frontmatter description，后备取正文第一行非空非标题
pub(crate) fn parse_skill_description(path: &Path) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    let lines: Vec<&str> = content.lines().collect();

    if lines.first().map(|l| l.trim()) == Some("---") {
        let mut end_idx = None;
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.trim() == "---" {
                end_idx = Some(i);
                break;
            }
        }

        if let Some(end) = end_idx {
            // 从 frontmatter 提取 description（支持 `>-` / `|` 块标量多行写法）
            let mut i = 1;
            while i < end {
                let trimmed = lines[i].trim();
                if let Some(val) = trimmed.strip_prefix("description:") {
                    let val = val.trim();
                    if is_block_scalar_indicator(val) {
                        let (block, _) = parse_block_scalar(&lines, i + 1, val);
                        if !block.is_empty() {
                            return Some(block);
                        }
                    } else if !val.is_empty() {
                        return Some(unquote_yaml(val));
                    }
                }
                i += 1;
            }

            // 后备：跳过 frontmatter，从正文提取第一行非空非标题
            let start = end + 1;
            for line in lines.iter().skip(start) {
                let trimmed = line.trim();
                if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with("---") {
                    return Some(trimmed.to_string());
                }
            }
        }
    } else {
        // 无 frontmatter，从正文提取
        for line in lines.iter() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with("---") {
                return Some(trimmed.to_string());
            }
        }
    }

    Some("No description".to_string())
}

/// Agent 信息（用于面板显示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInfo {
    /// Agent 名称（如 "code-reviewer" 或 "paper-tool:paper-search"）
    pub name: String,
    /// 显示名称（去除前缀）
    #[serde(rename = "displayName")]
    pub display_name: String,
    /// 描述
    pub description: Option<String>,
    /// 来源类型：builtin、plugin、user、project
    #[serde(rename = "sourceType")]
    pub source_type: String,
    /// 来源标签
    #[serde(rename = "sourceLabel")]
    pub source_label: String,
    /// 模型（如 haiku、sonnet、inherit）
    pub model: Option<String>,
    /// 调用格式（如 "@agent-code-reviewer" 或 "@agent-paper-tool:paper-search"）
    #[serde(rename = "invokeFormat")]
    pub invoke_format: String,
    /// 是否启用（仅 user 源可能为 false；其他始终 true）
    #[serde(rename = "enabled", default = "default_true")]
    pub enabled: bool,
}

/// MCP Server 信息（用于面板显示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerInfo {
    /// Server 名称
    pub name: String,
    /// 显示名称（去除 plugin: 前缀）
    #[serde(rename = "displayName")]
    pub display_name: String,
    /// 描述
    pub description: Option<String>,
    /// 来源类型：builtin、plugin、user、project、local
    #[serde(rename = "sourceType")]
    pub source_type: String,
    /// 来源标签
    #[serde(rename = "sourceLabel")]
    pub source_label: String,
    /// 类型：stdio、http、sse
    #[serde(rename = "serverType")]
    pub server_type: Option<String>,
    /// 连接状态
    pub status: Option<String>,
    /// URL（HTTP/SSE server）
    pub url: Option<String>,
    /// 命令（stdio server 可执行文件名）
    pub command: Option<String>,
    /// 命令参数（stdio server）
    pub args: Option<Vec<String>>,
    /// 环境变量（stdio server）
    pub env: Option<HashMap<String, String>>,
    /// HTTP Headers（用于认证）
    pub headers: Option<HashMap<String, String>>,
    /// 可用的 prompts 列表
    pub prompts: Vec<McpPromptInfo>,
    /// 是否启用（仅 user 源可能为 false；其他始终 true）
    #[serde(rename = "enabled", default = "default_true")]
    pub enabled: bool,
}

/// MCP Prompt 信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpPromptInfo {
    /// Prompt 名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 调用格式（如 "/mcp__github__list_prs"）
    #[serde(rename = "invokeFormat")]
    pub invoke_format: String,
}

/// 获取所有 Agents（包括 plugin、user、project）
/// 与 CLI 源码 loadAgentsDir.ts 一致：从 .md 文件 frontmatter 解析 name/description/model
pub fn get_all_agents(project_path: &str) -> Result<Vec<AgentInfo>> {
    let mut agents = Vec::new();

    // 1. 从 plugins 获取 plugin agents（被禁用的 plugin 跳过：其子项不在侧边栏展示）。
    //    plugins 信息获取失败只少 plugin 提供的条目，不能拖垮本地 user/project
    //    agent 的展示（与 get_all_mcp_servers 的容错一致）
    let plugins = get_all_plugins(project_path).unwrap_or_default();
    for plugin in &plugins {
        if !plugin.enabled {
            continue;
        }
        if let Some(plugin_agents) = &plugin.agents {
            for agent in plugin_agents {
                agents.push(AgentInfo {
                    name: format!("{}:{}", plugin.name, agent.name),
                    display_name: agent.name.clone(),
                    description: agent.description.clone(),
                    source_type: "plugin".to_string(),
                    source_label: format!("Plugin · {}", plugin.name),
                    model: agent.model.clone(),
                    invoke_format: agent.invoke_format.clone(),
                    enabled: true,
                });
            }
        }
    }

    // 2. 从文件系统读取 user 和 project agents（与 CLI 源码 loadMarkdownFilesForSubdir 一致）
    let user_project_agents = read_agents_from_filesystem(project_path)?;
    for agent in user_project_agents {
        agents.push(agent);
    }

    // 顺序与 enabled 解耦：开关不改变条目在面板中的位置
    sort_by_name(&mut agents, |a| a.name.as_str());
    Ok(agents)
}

/// 获取所有 Skills（包括 project、user、plugin）
/// 扫描一个 skills 目录中的可用 skill：真实目录或可解析的符号链接 + 可读 SKILL.md。
/// 返回 (目录名, description)。
pub(crate) fn scan_active_skills(dir: &Path) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    if !dir.exists() {
        return out;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !is_dir_or_link(&path) {
            continue;
        }
        let skill_file = path.join("SKILL.md");
        // 断链/无 SKILL.md：CLI 同样加载不到，跳过
        if !skill_file.exists() {
            continue;
        }
        out.push((
            entry.file_name().to_string_lossy().to_string(),
            parse_skill_description(&skill_file),
        ));
    }
    out
}

/// 扫描 disabled 备份目录：目录与符号链接（**含断链**）都列出。
/// 断链是历史 bug 的产物（相对链接被搬断），必须列出才能从 GUI 恢复；
/// 其 SKILL.md 读不到，description 为 None。
pub(crate) fn scan_disabled_skills(dir: &Path) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    if !dir.exists() {
        return out;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !is_dir_or_link(&path) {
            continue;
        }
        let skill_file = path.join("SKILL.md");
        let description = if skill_file.exists() {
            parse_skill_description(&skill_file)
        } else {
            None
        };
        out.push((
            entry.file_name().to_string_lossy().to_string(),
            description,
        ));
    }
    out
}

/// 稳定按名称排序：列表顺序与 `enabled` 解耦——条目在 active/disabled 之间
/// 移动后仍停在原位，配合前端"本端写回环抑制"实现开关不重排列表。
pub(crate) fn sort_by_name<T, F>(items: &mut [T], name: F)
where
    F: for<'a> Fn(&'a T) -> &'a str,
{
    items.sort_by(|a, b| name(a).cmp(name(b)));
}

/// 与 CLI 源码 loadSkillsDir.ts 一致：从 skills/name/SKILL.md frontmatter 解析 description
pub fn get_all_skills(project_path: &str) -> Result<Vec<SkillInfo>> {
    let mut skills = Vec::new();

    // 1. 从项目目录读取 skills（与源码 loadSkillsFromSkillsDir 一致：只支持 dir/SKILL.md 格式）
    let project_skills_dir = PathBuf::from(project_path).join(".claude").join("skills");
    for (name, description) in scan_active_skills(&project_skills_dir) {
        skills.push(SkillInfo {
            invoke_format: format!("/{}", name),
            display_name: name.clone(),
            name,
            description,
            source_type: "project".to_string(),
            source_label: "Project".to_string(),
            enabled: true,
        });
    }

    // 2. 从用户目录读取 skills（尊重 CLAUDE_CONFIG_DIR）
    let user_skills_dir = claude_config_dir()?.join("skills");
    let user_skills = scan_active_skills(&user_skills_dir);
    let active_names: std::collections::HashSet<String> =
        user_skills.iter().map(|(name, _)| name.clone()).collect();
    for (name, description) in user_skills {
        skills.push(SkillInfo {
            invoke_format: format!("/{}", name),
            display_name: name.clone(),
            name,
            description,
            source_type: "user".to_string(),
            source_label: "User".to_string(),
            enabled: true,
        });
    }

    // 2b. 从 disabled 备份目录读取用户级 skills（原位灰显；断链也列出以便恢复）
    if let Ok(disabled_skills_dir) = get_disabled_subdir("skills") {
        for (name, description) in scan_disabled_skills(&disabled_skills_dir) {
            // active 已有同名项：残留备份不作为独立条目展示（避免同组重复 key）
            if active_names.contains(&name) {
                continue;
            }
            skills.push(SkillInfo {
                invoke_format: format!("/{}", name),
                display_name: name.clone(),
                name,
                description,
                source_type: "user".to_string(),
                source_label: "User (Disabled)".to_string(),
                enabled: false,
            });
        }
    }

    // 3. 从 plugins 获取 skills（被禁用的 plugin 跳过：其子项不在侧边栏展示）。
    //    plugins 信息获取失败只少 plugin 提供的条目，不能拖垮本地 user/project
    //    skill 的展示（与 get_all_mcp_servers 的容错一致）
    let plugins = get_all_plugins(project_path).unwrap_or_default();
    for plugin in plugins {
        if !plugin.enabled {
            continue;
        }
        if let Some(plugin_skills) = plugin.skills {
            for skill in plugin_skills {
                let full_name = skill
                    .invoke_format
                    .strip_prefix('/')
                    .unwrap_or(&skill.invoke_format);
                skills.push(SkillInfo {
                    name: full_name.to_string(),
                    display_name: skill.name.clone(),
                    description: skill.description,
                    source_type: "plugin".to_string(),
                    source_label: format!("Plugin · {}", full_name.split(':').next().unwrap_or(&skill.name)),
                    invoke_format: skill.invoke_format,
                    enabled: true,
                });
            }
        }
    }

    // 顺序与 enabled 解耦：禁用项混在用户组里按名称定位，开关不会让条目"跳位"
    sort_by_name(&mut skills, |s| s.name.as_str());
    Ok(skills)
}

/// 获取所有 MCP Servers（直接读配置文件 + plugin，不依赖 claude mcp list）
pub fn get_all_mcp_servers(project_path: &str) -> Result<Vec<McpServerInfo>> {
    let mut servers: Vec<McpServerInfo> = Vec::new();
    let mut seen_names = std::collections::HashSet::new();

    // 收集所有源（按优先级从低到高：plugin → user → project → local）
    // 1. Plugin scope: 从 plugin 列表加载 MCP servers（被禁用的 plugin 跳过：其子项不在侧边栏展示）
    if let Ok(plugins) = get_all_plugins(project_path) {
        for plugin in &plugins {
            if !plugin.enabled {
                continue;
            }
            if let Some(mcp_value) = &plugin.mcp_servers {
                // plugin .mcp.json 格式：直接是 server 映射（不需要 mcpServers 包装）
                // 也可能是带 mcpServers 包装的对象
                let mcp_obj = if let Some(wrapped) = mcp_value.get("mcpServers").and_then(|v| v.as_object()) {
                    wrapped
                } else if let Some(direct) = mcp_value.as_object() {
                    // 直接映射格式（plugin .mcp.json 常见格式）
                    // 排除看起来像配置包装的字段
                    direct
                } else {
                    continue;
                };

                for (server_name, config) in mcp_obj {
                    // plugin server 名称为 "plugin:{plugin_name}:{server_name}"
                    let full_name = format!("plugin:{}:{}", plugin.name, server_name);
                    let display_name = server_name.clone();

                    // 注入 CLAUDE_PLUGIN_ROOT 环境变量
                    let mut plugin_env = HashMap::new();
                    plugin_env.insert("CLAUDE_PLUGIN_ROOT".to_string(), plugin.install_path.clone());

                    if let Some(mut info) = parse_mcp_server_entry(&full_name, config, "plugin", Some(&plugin_env)) {
                        info.display_name = display_name;
                        if seen_names.insert(full_name.clone()) {
                            servers.push(info);
                        } else if let Some(existing) = servers.iter_mut().find(|s| s.name == full_name) {
                            *existing = info;
                        }
                    }
                }
            }
        }
    }

    // 2-4. 配置文件来源
    let sources = collect_mcp_config_sources(project_path);

    for (path, scope) in &sources {
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                let mcp_obj = json.get("mcpServers").and_then(|v| v.as_object());
                if let Some(mcp_obj) = mcp_obj {
                    for (name, config) in mcp_obj {
                        if let Some(info) = parse_mcp_server_entry(name, config, scope, None) {
                            if seen_names.insert(name.clone()) {
                                servers.push(info);
                            } else {
                                // 同名 server：高优先级覆盖低优先级
                                if let Some(existing) = servers.iter_mut().find(|s| s.name == *name) {
                                    *existing = info;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 5. 从 disabled 备份目录读取用户级 MCP servers（原位灰显）
    if let Ok(disabled_mcp_dir) = get_disabled_subdir("mcp") {
        if disabled_mcp_dir.exists() {
            if let Ok(entries) = fs::read_dir(&disabled_mcp_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map(|e| e == "json").unwrap_or(false) {
                        let name = path
                            .file_stem()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        if let Ok(content) = fs::read_to_string(&path) {
                            if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content)
                            {
                                if let Some(mut info) =
                                    parse_mcp_server_entry(&name, &config, "user", None)
                                {
                                    info.enabled = false;
                                    info.source_label = "User (Disabled)".to_string();
                                    if seen_names.insert(name.clone()) {
                                        servers.push(info);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 顺序与 enabled 解耦：开关不改变条目在面板中的位置
    sort_by_name(&mut servers, |s| s.name.as_str());
    Ok(servers)
}

/// 收集 MCP 配置文件路径和对应 scope
fn collect_mcp_config_sources(project_path: &str) -> Vec<(PathBuf, String)> {
    let mut sources = Vec::new();

    // 1. User scope: ~/.claude.json
    if let Some(home) = dirs::home_dir() {
        sources.push((home.join(".claude.json"), "user".to_string()));
    }

    // 2. Project scope: 从项目目录向上查找所有 .mcp.json（子目录覆盖父目录）
    let project_mcp_files = walk_up_find_mcp_jsons(project_path);
    for path in project_mcp_files {
        sources.push((path, "project".to_string()));
    }

    // 3. Local scope: {project_path}/.claude/settings.json
    let local_settings = PathBuf::from(project_path)
        .join(".claude")
        .join("settings.json");
    sources.push((local_settings, "local".to_string()));

    sources
}

/// 从项目目录向上遍历查找所有 .mcp.json（父目录先、子目录后，后者覆盖前者）
fn walk_up_find_mcp_jsons(start_dir: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let start = PathBuf::from(start_dir);

    let mut current = start.as_path();
    loop {
        let mcp_json = current.join(".mcp.json");
        if mcp_json.exists() {
            paths.push(mcp_json);
        }
        match current.parent() {
            Some(parent) if parent != current => current = parent,
            _ => break,
        }
    }

    // 反转：父目录在前，子目录在后（子目录覆盖父目录）
    paths.reverse();
    paths
}

/// 展开字符串中的 ${VAR} 和 ${VAR:-default} 环境变量
pub(crate) fn expand_env_vars(s: &str, extra_env: Option<&HashMap<String, String>>) -> String {
    let mut result = s.to_string();
    // 反复匹配 ${...} 模式
    loop {
        if let Some(start) = result.find("${") {
            if let Some(end) = result[start + 2..].find('}') {
                let expr = &result[start + 2..start + 2 + end];
                let (var_name, default) = if let Some(colon_pos) = expr.find(":-") {
                    (&expr[..colon_pos], Some(&expr[colon_pos + 2..]))
                } else {
                    (expr, None)
                };

                let value = extra_env
                    .and_then(|e| e.get(var_name))
                    .cloned()
                    .or_else(|| std::env::var(var_name).ok())
                    .or_else(|| default.map(|d| d.to_string()));

                match value {
                    Some(v) => {
                        result.replace_range(start..start + 2 + end + 1, &v);
                    }
                    None => {
                        // 变量未找到，保留原样
                        break;
                    }
                }
            } else {
                break;
            }
        } else {
            break;
        }
    }
    result
}

/// 解析单个 MCP server 配置条目
pub(crate) fn parse_mcp_server_entry(
    name: &str,
    config: &serde_json::Value,
    scope: &str,
    extra_env: Option<&HashMap<String, String>>,
) -> Option<McpServerInfo> {
    let obj = config.as_object()?;

    // 解析 command（可执行文件名），展开环境变量
    let command = obj
        .get("command")
        .and_then(|v| v.as_str())
        .map(|s| expand_env_vars(s, extra_env));

    // 解析 args（数组），展开环境变量
    let args = obj
        .get("args")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| expand_env_vars(s, extra_env)))
                .collect()
        });

    // 解析 env（对象），展开环境变量值
    let env = obj
        .get("env")
        .and_then(|v| v.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| {
                    v.as_str().map(|s| (k.clone(), expand_env_vars(s, extra_env)))
                })
                .collect()
        });

    // 解析 url，展开环境变量
    let url = obj
        .get("url")
        .and_then(|v| v.as_str())
        .map(|s| expand_env_vars(s, extra_env));

    // 解析 headers，展开环境变量值
    let headers = obj
        .get("headers")
        .and_then(|v| v.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| {
                    v.as_str().map(|s| (k.clone(), expand_env_vars(s, extra_env)))
                })
                .collect()
        });

    // 推断 server type
    let server_type = infer_server_type(config);

    let display_name = if scope == "plugin" {
        name.split(':').last().unwrap_or(name).to_string()
    } else {
        name.to_string()
    };

    Some(McpServerInfo {
        name: name.to_string(),
        display_name,
        description: None,
        source_type: scope.to_string(),
        source_label: capitalize_scope(scope),
        server_type: Some(server_type),
        status: None,
        url,
        command,
        args,
        env,
        headers,
        prompts: Vec::new(),
        enabled: true,
    })
}

/// 推断 MCP server 类型（与 Claude Code CLI 一致）
pub(crate) fn infer_server_type(config: &serde_json::Value) -> String {
    let obj = match config.as_object() {
        Some(o) => o,
        None => return "stdio".to_string(),
    };

    // 显式 type 字段
    if let Some(type_val) = obj.get("type").and_then(|v| v.as_str()) {
        return match type_val {
            "sse" => "sse".to_string(),
            "http" => "http".to_string(),
            "ws" => "ws".to_string(),
            _ => type_val.to_string(),
        };
    }

    // 有 command 字段 → stdio
    if obj.contains_key("command") {
        return "stdio".to_string();
    }

    // 有 url 字段 → 默认 http
    if obj.contains_key("url") {
        return "http".to_string();
    }

    "stdio".to_string()
}

/// 转换 scope 为显示标签
fn capitalize_scope(scope: &str) -> String {
    match scope {
        "plugin" => "Plugin".to_string(),
        "managed" => "Managed".to_string(),
        "local" => "Local".to_string(),
        "user" => "User".to_string(),
        "project" => "Project".to_string(),
        _ => scope.to_string(),
    }
}

/// Windows：把显式 CLI 路径转成 CreateProcess 可直接执行的形态。
/// npm 安装的 `…\npm\claude` 是无扩展名 sh shim（文本脚本），CreateProcess
/// 无法执行（BAD_EXE_FORMAT）——`is_runnable_cli` 对无扩展名放行的语义是
/// 「交给 shell 判定」（PTY 经 Git Bash 执行成立），但本模块直接 spawn，
/// 必须优先取同目录 `.cmd`（npm shim 必有，CreateProcess 经 cmd 可执行）；
/// 无 `.cmd` 时维持原路径（spawn 失败经错误链上报）。
#[cfg(target_os = "windows")]
pub(crate) fn spawnable_claude_command(path: &str) -> std::process::Command {
    if Path::new(path).extension().is_some() {
        return crate::platform::new_command(path);
    }
    let cmd_path = format!("{}.cmd", path);
    if Path::new(&cmd_path).is_file() {
        return crate::platform::new_command(&cmd_path);
    }
    crate::platform::new_command(path)
}

/// 构造 claude 子进程：目标解析与 PTY 启动共用 `platform::cli_target`
/// （CLAUDE.md 约定：CLI 启动目标只在单点决定，不能在别处直接写 `claude`——
/// 用户配置了非 PATH 内的 CLI 时，子进程会找不到可执行文件）。
pub(crate) fn claude_command() -> std::process::Command {
    let configured = get_app_config().ok().and_then(|c| c.claude_path);
    claude_command_with_target(configured.as_deref())
}

/// 可注入目标解析的版本（测试传 None 强制走 PathLookup 分支，
/// 不依赖本机 `~/.cc-box/config.json` 是否配置了 claude_path）
pub(crate) fn claude_command_with_target(configured: Option<&str>) -> std::process::Command {
    let mut cmd = match crate::platform::cli_target(configured) {
        crate::platform::CliTarget::Explicit(path) => {
            #[cfg(target_os = "windows")]
            {
                spawnable_claude_command(&path)
            }
            #[cfg(not(target_os = "windows"))]
            {
                crate::platform::new_command(&path)
            }
        }
        crate::platform::CliTarget::PathLookup => {
            #[cfg(unix)]
            {
                // Unix：解析成可运行路径再 exec，避免依赖 GUI 继承的 PATH
                match crate::platform::find_executable("claude") {
                    Some(path) => crate::platform::new_command(&path),
                    None => crate::platform::new_command("claude"),
                }
            }
            #[cfg(not(unix))]
            {
                // Windows：CreateProcess 不能直接执行 npm 的无扩展名 sh shim，
                // 也不认 `.cmd`（Rust std 只补 .exe）。与终端语义对齐：先按
                // PATH 解析出真实文件（find_executable 接受 .cmd/.bat/.exe），
                // 再经 spawnable_claude_command 补 `.cmd`。
                // 真实事故：PATH 只有 claude.cmd 的环境下裸名 spawn 报
                // program not found，插件市场安装/注册全部失败。
                match crate::platform::find_executable("claude") {
                    Some(path) => spawnable_claude_command(&path),
                    None => crate::platform::new_command("claude"),
                }
            }
        }
    };

    // Windows 上需要设置 git-bash 环境
    if cfg!(target_os = "windows") {
        if let Ok(git_bash_path) = std::env::var("CLAUDE_CODE_GIT_BASH_PATH") {
            if Path::new(&git_bash_path).exists() {
                cmd.env("CLAUDE_CODE_GIT_BASH_PATH", git_bash_path);
            }
        } else if let Some(git_bash_path) = detect_git_bash_path() {
            cmd.env("CLAUDE_CODE_GIT_BASH_PATH", git_bash_path);
        }
    }

    // Windows 上禁止子进程创建控制台窗口
    crate::platform::configure_command(&mut cmd);
    cmd
}

/// 执行 claude 命令并获取输出（设置 git-bash 环境）
/// （已并入 argv 版执行器：字符串 split 无法携带含空格参数且无超时，已删）


/// plugins list --json 短 TTL 缓存：一次 plugin 开关会级联刷新
/// plugins/skills/agents/mcp 四个 section，每个 section 都会 spawn 一个 claude
/// 子进程（`get_all_skills` 等内部都要读 plugin 列表）。2s 内复用同一份输出，
/// 把「一次点击 4 个子进程」收敛为 1 个；plugin 自身变更后主动失效。
static PLUGINS_LIST_CACHE: Mutex<Option<(std::time::Instant, String, String)>> = Mutex::new(None);
/// single-flight：并发刷新时只有一个线程真正 spawn CLI，其余等待后命中缓存
static PLUGINS_LIST_FETCH_LOCK: Mutex<()> = Mutex::new(());
/// 失效代次：防止"失效前开始、失效后才完成"的旧读取回填缓存
static PLUGINS_LIST_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const PLUGINS_LIST_TTL: std::time::Duration = std::time::Duration::from_secs(2);

fn plugins_list_json() -> Result<String> {
    plugins_list_json_in(None)
}

/// 带项目视角的 plugins list：CLI 对 project/local 条目的 `enabled` 字段
/// **按执行时 cwd 计算**（项目内查=该项目启用态；项目外查恒 false——实测
/// CLI 2.1.179）。GUI 进程不在项目目录，必须在当前项目 cwd 下执行才能拿到
/// 真实启停态（否则徽标恒「已停用」、点启用报 already enabled）。
/// 缓存键入 cwd（不同项目视角互不串数据）。
fn plugins_list_json_in(project_cwd: Option<&str>) -> Result<String> {
    // 锁中毒时降级为不串行（仍可读缓存），不 panic
    let _flight = PLUGINS_LIST_FETCH_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let gen = PLUGINS_LIST_GEN.load(std::sync::atomic::Ordering::SeqCst);
    let cwd_key = project_cwd.unwrap_or("").to_string();

    if let Ok(guard) = PLUGINS_LIST_CACHE.lock() {
        if let Some((at, key, raw)) = guard.as_ref() {
            if at.elapsed() < PLUGINS_LIST_TTL && *key == cwd_key {
                return Ok(raw.clone());
            }
        }
    }
    // 宽松语义（失败也返回 stdout，旧 CLI 提示可读）+ 带超时树杀
    // （此前裸 cmd.output() 无超时，CLI 挂死会永久占住 blocking 线程）
    let mut cmd = claude_command();
    cmd.args(["plugins", "list", "--json"]);
    if let Some(dir) = project_cwd.filter(|s| !s.is_empty()) {
        cmd.current_dir(dir);
    }
    let (_, stdout, _) = run_command_parts_with_timeout(&mut cmd, CLI_MARKET_TIMEOUT)
        .context("claude plugins list failed")?;
    let raw = stdout;
    // 代次校验与回填必须在同一把 CACHE 锁内完成：否则 invalidate 可能恰好
    // 卡在两者之间（清空后旧 raw 又带着新时间戳写回，最多 2s 读到旧状态）
    if let Ok(mut guard) = PLUGINS_LIST_CACHE.lock() {
        if PLUGINS_LIST_GEN.load(std::sync::atomic::Ordering::SeqCst) == gen {
            *guard = Some((std::time::Instant::now(), cwd_key, raw.clone()));
        }
    }
    Ok(raw)
}

/// 失效 plugins 列表缓存（plugin 安装/开关后必须调用，避免读到旧状态）
pub(crate) fn invalidate_plugins_list_cache() {
    // 持锁自增代次 + 清空：与 plugins_list_json 的"校验后回填"互斥
    if let Ok(mut guard) = PLUGINS_LIST_CACHE.lock() {
        PLUGINS_LIST_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        *guard = None;
    }
    // 市场条目里的 installed/enabled 徽标来自 plugins list，一并失效
    invalidate_plugin_market_cache();
}

/// 检测 Git Bash 路径（Windows）
pub(crate) fn detect_git_bash_path() -> Option<String> {
    if !cfg!(target_os = "windows") {
        return None;
    }

    // 与 pty.rs 终端侧 detect_git_bash 同源（config → env → 安装器默认位置
    // → where git）：漏查任何一步都会让市场 PTY 命令误回退 PowerShell——
    // 便携版 Git 用户无 PATH git 时尤其如此
    if let Ok(config) = get_app_config() {
        if let Some(ref path) = config.git_bash_path {
            if Path::new(path).exists() {
                return Some(path.clone());
            }
        }
    }
    if let Ok(path) = std::env::var("CLAUDE_CODE_GIT_BASH_PATH") {
        if Path::new(&path).exists() {
            return Some(path);
        }
    }
    #[cfg(target_os = "windows")]
    if let Some(bash_path) = crate::checks::detect_portable_git_default() {
        return Some(bash_path);
    }

    let git_path = crate::platform::find_executable("git")?;
    let parent = Path::new(&git_path).parent()?;
    let bash_path = parent.join("bash.exe");

    if bash_path.exists() {
        Some(bash_path.to_string_lossy().to_string())
    } else {
        None
    }
}

/// 解析 claude agents list 输出
pub(crate) fn parse_agents_list_output(output: &str, agents: &mut Vec<AgentInfo>) {
    // 输出格式示例：
    // Plugin agents:
    //   paper-tool:paper-search · inherit
    // Built-in agents:
    //   claude-code-guide · haiku
    //   Explore · haiku
    //   general-purpose · inherit
    //   Plan · inherit
    //   statusline-setup · sonnet

    let mut current_section = "";

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("Plugin agents:") {
            current_section = "plugin";
            continue;
        }
        if trimmed.starts_with("Built-in agents:") {
            current_section = "builtin";
            continue;
        }
        if trimmed.starts_with("User agents:") {
            current_section = "user";
            continue;
        }
        if trimmed.starts_with("Project agents:") {
            current_section = "project";
            continue;
        }

        // 解析 agent 行：name · model
        if trimmed.starts_with("·") || trimmed.is_empty() || !trimmed.contains("·") {
            continue;
        }

        let parts: Vec<&str> = trimmed.splitn(2, '·').collect();
        if parts.len() == 2 {
            let name = parts[0].trim();
            let model = parts[1].trim();

            // 调用格式：@"name (agent)" 或 @"plugin:agent (agent)"
            let invoke_format = format!("@\"{} (agent)\"", name);

            // 显示名称：去除前缀
            let display_name = if name.contains(':') {
                name.split(':').last().unwrap_or(name)
            } else {
                name
            };

            let source_label = if current_section == "plugin" {
                "Plugin"
            } else if current_section == "builtin" {
                "Built-in"
            } else {
                current_section
            };

            agents.push(AgentInfo {
                name: name.to_string(),
                display_name: display_name.to_string(),
                description: None,
                source_type: current_section.to_string(),
                source_label: source_label.to_string(),
                model: Some(model.to_string()),
                invoke_format,
                enabled: true,
            });
        }
    }
}

// ==================== Plugin 信息获取 ====================

/// 插件提供的单条 hook（只读展示：事件 + matcher + 类型 + 摘要 + 超时）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginHookEntry {
    pub event: String,
    #[serde(rename = "matcher", skip_serializing_if = "Option::is_none")]
    pub matcher: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub hook_type: Option<String>,
    /// 摘要：command → url → prompt 回退链
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<serde_json::Value>,
}

/// Plugin 信息（用于面板显示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    /// Plugin ID（如 "paper-tool@orczh"）
    pub id: String,
    /// 显示名称（去除 @publisher 后缀）
    pub name: String,
    /// 版本
    pub version: String,
    /// 作用域：user、project
    pub scope: String,
    /// 是否启用
    pub enabled: bool,
    /// 安装路径（修正后的有效路径）
    #[serde(rename = "installPath")]
    pub install_path: String,
    /// 安装时间
    #[serde(rename = "installedAt")]
    pub installed_at: Option<String>,
    /// 最后更新时间
    #[serde(rename = "lastUpdated")]
    pub last_updated: Option<String>,
    /// 项目路径（仅 project scope）
    #[serde(rename = "projectPath")]
    pub project_path: Option<String>,
    /// Plugin 提供的 skills（详细列表）
    pub skills: Option<Vec<PluginSkill>>,
    /// Plugin 提供的 agents（详细列表）
    pub agents: Option<Vec<PluginAgent>>,
    /// Plugin 提供的 MCP servers
    #[serde(rename = "mcpServers")]
    pub mcp_servers: Option<serde_json::Value>,
    /// Plugin 提供的 commands（commands/ 目录或 plugin.json 声明路径的 .md 文件名）
    pub commands: Vec<String>,
    /// Plugin 提供的 hook 明细（事件 + matcher + 摘要，只读展示）
    pub hooks: Vec<PluginHookEntry>,
    /// Plugin 提供的 LSP 服务器名（.lsp.json / plugin.json lspServers）
    pub lsp: Vec<String>,
    /// Plugin 提供的 monitor 名（monitors/monitors.json / plugin.json monitors）
    pub monitors: Vec<String>,
    /// Plugin 提供的主题名（themes/ 目录 / plugin.json themes）
    pub themes: Vec<String>,
}

/// CLI 返回的 Plugin JSON 结构。
/// installPath 可缺：CLI 2.1.318 起，部分账号（内置插件特性开启）会在
/// `plugins list --json` 里列出 `cc-plugin-*@builtin` 伪插件条目（AGENTS.md、
/// 隐私开关等 CLI 内置功能），没有 installPath/installedAt 等字段。曾因
/// installPath 必填导致整个列表反序列化失败 → skills/agents/plugins 三面板
/// 全空（2026-12 用户报障根因）。
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct CliPluginInfo {
    pub(crate) id: String,
    version: String,
    scope: String,
    enabled: bool,
    #[serde(rename = "installPath")]
    pub(crate) install_path: Option<String>,
    #[serde(rename = "installedAt")]
    installed_at: Option<String>,
    #[serde(rename = "lastUpdated")]
    last_updated: Option<String>,
    #[serde(rename = "projectPath")]
    project_path: Option<String>,
    #[serde(rename = "mcpServers")]
    mcp_servers: Option<serde_json::Value>,
}

/// 获取所有 Plugins（使用 CLI 命令），包含内部 skills/agents
/// 解析 `claude plugins list --json` 输出。
/// 单独成函数：真实 CLI 输出样例（含无 installPath 的 @builtin 条目）作测试
/// 夹具，防止新版 CLI 输出变化再次静默弄坏 skills/agents/plugins 三面板。
pub(crate) fn parse_cli_plugins_json(raw: &str) -> Result<Vec<CliPluginInfo>> {
    serde_json::from_str(raw).context("Failed to parse plugins list JSON")
}

pub fn get_all_plugins(project_path: &str) -> Result<Vec<PluginInfo>> {
    // 使用 CLI 命令获取 plugin 信息（短 TTL 缓存，见 plugins_list_json_in）；
    // 在项目 cwd 下执行——project/local 条目的 enabled 按执行目录计算
    let output = plugins_list_json_in(Some(project_path))?;
    let cli_plugins = parse_cli_plugins_json(&output)?;

    let mut plugins = Vec::new();

    for cli_plugin in cli_plugins {
        // 无 installPath = @builtin 伪插件条目（AGENTS.md 等内置功能，无磁盘
        // 目录可解析），跳过
        let Some(original_path) = cli_plugin.install_path else {
            log::debug!(
                "Plugin {} has no installPath (builtin pseudo entry), skipped",
                cli_plugin.id
            );
            continue;
        };

        // 过滤当前项目相关的 plugins（与插件市场的 installed 判定共用同一函数）
        let is_relevant = plugin_matches_project_view(
            &cli_plugin.scope,
            cli_plugin.project_path.as_deref(),
            project_path,
        );

        if !is_relevant {
            continue;
        }

        // Plugin 名称（去除 @publisher）
        let plugin_name = cli_plugin.id.split('@').next().unwrap_or(&cli_plugin.id);

        // 验证/修正 install_path
        let valid_path = find_valid_plugin_path(&original_path, &cli_plugin.id);

        if valid_path.is_none() {
            log::warn!(
                "Plugin {} install path not valid: {}",
                cli_plugin.id,
                original_path
            );
            continue;
        }

        let install_path = valid_path.unwrap();

        // 解析内部 skills 和 agents
        let plugin_skills = parse_plugin_skills(&install_path, plugin_name);
        let plugin_agents = parse_plugin_agents(&install_path, plugin_name);

        // commands/hooks/lsp/monitors/themes（默认位置 + plugin.json 声明/内联，覆盖官方插件形态）
        let (plugin_commands, _) = parse_plugin_commands_hooks(Path::new(&install_path));
        let plugin_hooks = parse_plugin_hooks_detail(Path::new(&install_path));
        let (plugin_lsp, plugin_monitors, plugin_themes) =
            parse_plugin_extra_components(Path::new(&install_path));

        // 读取 mcpServers（优先从 CLI 输出，后备从文件读取）
        let mcp_servers = cli_plugin
            .mcp_servers
            .clone()
            .or_else(|| read_plugin_mcp_servers(&install_path));

        plugins.push(PluginInfo {
            id: cli_plugin.id.clone(),
            name: plugin_name.to_string(),
            version: cli_plugin.version.clone(),
            scope: cli_plugin.scope.clone(),
            enabled: cli_plugin.enabled,
            install_path: install_path.clone(),
            installed_at: cli_plugin.installed_at.clone(),
            last_updated: cli_plugin.last_updated.clone(),
            project_path: cli_plugin.project_path.clone(),
            skills: plugin_skills,
            agents: plugin_agents,
            mcp_servers,
            commands: plugin_commands,
            hooks: plugin_hooks,
            lsp: plugin_lsp,
            monitors: plugin_monitors,
            themes: plugin_themes,
        });
    }

    Ok(plugins)
}

/// 项目视角的插件相关性（Plugins 面板与插件市场**共用同一逻辑**，勿在两处
/// 各写一份）：user 作用域与项目无关恒相关；project/local 作用域都绑定
/// projectPath（local = 仅该目录生效，与 project 同为项目级）——须等于当前
/// 项目才相关；其余（未知）不相关。current_project 为空（首页/未打开项目）
/// 时仅 user 相关。
pub(crate) fn plugin_matches_project_view(
    scope: &str,
    project_path: Option<&str>,
    current_project: &str,
) -> bool {
    if scope == "user" {
        return true;
    }
    if scope != "project" && scope != "local" {
        return false;
    }
    // 路径等价比较（canonicalize + 大小写/分隔符/尾斜杠归一）——CLI 回报的
    // projectPath 与当前项目路径的形态可能不一致，裸 == 会静默匹配失败
    !current_project.is_empty()
        && project_path
            .map(|p| !p.is_empty() && crate::remote_state::paths_equivalent(p, current_project))
            .unwrap_or(false)
}

/// 查找有效的 plugin 安装路径
/// 查找链路（与 Claude CLI 源码 pluginLoader.ts 一致）：
/// 1. cache 路径（installPath）存在 → 直接使用（cache-only 模式）
/// 2. 不存在 → 回退到 marketplace source 路径（full loader 模式）
///
/// Claude CLI 源码中，source 为相对路径字符串的插件（本地 directory marketplace），
/// 即使在 cache-only 模式下也是直接从 marketplaceInstallLocation + source 解析，
/// 不依赖 installPath。只有 source 为对象（npm/github/url）的插件才依赖 installPath。
pub(crate) fn find_valid_plugin_path(original_path: &str, plugin_id: &str) -> Option<String> {
    let home = dirs::home_dir()?;
    find_valid_plugin_path_in(original_path, plugin_id, &home.join(".claude"))
}

/// find_valid_plugin_path 的可注入版本：base_dir 为 .claude 目录（测试用临时目录替换）
pub(crate) fn find_valid_plugin_path_in(
    original_path: &str,
    plugin_id: &str,
    base_dir: &Path,
) -> Option<String> {
    // Step 1: cache 路径存在
    let original = PathBuf::from(original_path);
    if original.exists() {
        return Some(original_path.to_string());
    }

    // Step 2: 回退到 marketplace source 路径
    resolve_marketplace_plugin_path_in(base_dir, plugin_id)
}

/// 从 known_marketplaces.json + marketplace.json 解析 plugin 的实际路径
/// plugin_id 格式: "paper-tool@orczh" → 找 orczh marketplace → 找 paper-tool 的 source
pub(crate) fn resolve_marketplace_plugin_path(plugin_id: &str) -> Option<String> {
    let home = dirs::home_dir()?;
    resolve_marketplace_plugin_path_in(&home.join(".claude"), plugin_id)
}

/// resolve_marketplace_plugin_path 的可注入版本：base_dir 为 .claude 目录（测试用临时目录替换）
pub(crate) fn resolve_marketplace_plugin_path_in(
    base_dir: &Path,
    plugin_id: &str,
) -> Option<String> {
    let marketplaces_file = base_dir.join("plugins").join("known_marketplaces.json");

    if !marketplaces_file.exists() {
        return None;
    }

    // 解析 plugin_id: "paper-tool@orczh" → ("paper-tool", "orczh")
    let parts: Vec<&str> = plugin_id.split('@').collect();
    if parts.len() != 2 {
        return None;
    }
    let plugin_name = parts[0];
    let marketplace_name = parts[1];

    // 读取 known_marketplaces.json
    let content = fs::read_to_string(&marketplaces_file).ok()?;
    let marketplaces: serde_json::Value = serde_json::from_str(&content).ok()?;

    let marketplace = marketplaces.get(marketplace_name)?;
    let install_location = marketplace.get("installLocation")?.as_str()?;

    // 读取 marketplace.json
    let marketplace_json = PathBuf::from(install_location)
        .join(".claude-plugin")
        .join("marketplace.json");

    if !marketplace_json.exists() {
        return None;
    }

    let mp_content = fs::read_to_string(&marketplace_json).ok()?;
    let mp_data: serde_json::Value = serde_json::from_str(&mp_content).ok()?;

    // 在 plugins 数组中找匹配的 plugin
    let plugins = mp_data.get("plugins")?.as_array()?;
    for plugin in plugins {
        if plugin.get("name").and_then(|n| n.as_str()) == Some(plugin_name) {
            // source 可以是字符串 "./paper-tool" 或对象 {"source": "url", "url": "..."}
            if let Some(source_str) = plugin.get("source").and_then(|s| s.as_str()) {
                let resolved = PathBuf::from(install_location).join(source_str);
                if resolved.exists() {
                    return Some(resolved.to_string_lossy().to_string());
                }
            } else if let Some(source_obj) = plugin.get("source").and_then(|s| s.as_object()) {
                // 对象格式: {"source": "./plugins/frontend-design"} 或 {"source": "url", "url": "..."}
                if let Some(path) = source_obj.get("source").and_then(|s| s.as_str()) {
                    let resolved = PathBuf::from(install_location).join(path);
                    if resolved.exists() {
                        return Some(resolved.to_string_lossy().to_string());
                    }
                }
            }
        }
    }

    None
}

/// 读取 plugin 的 MCP servers 配置（从 .mcp.json）
fn read_plugin_mcp_servers(install_path: &str) -> Option<serde_json::Value> {
    // 先尝试读取 .mcp.json（plugin 标准位置）
    let mcp_file = PathBuf::from(install_path).join(".mcp.json");
    if mcp_file.exists() {
        if let Ok(content) = fs::read_to_string(&mcp_file) {
            if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content) {
                // .mcp.json 直接是 servers 的映射，不需要 mcpServers 包装
                return Some(config);
            }
        }
    }

    // 后备：读取 .claude-plugin/plugin.json
    let plugin_config = PathBuf::from(install_path)
        .join(".claude-plugin")
        .join("plugin.json");
    if plugin_config.exists() {
        if let Ok(content) = fs::read_to_string(&plugin_config) {
            if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content) {
                return config.get("mcpServers").cloned();
            }
        }
    }
    None
}

/// 解析 plugin 目录中的 skills
/// 解析 plugin 目录中的 skills（从 SKILL.md frontmatter 提取 description，与 CLI 源码一致）
fn parse_plugin_skills(install_path: &str, plugin_name: &str) -> Option<Vec<PluginSkill>> {
    let skills_dir = PathBuf::from(install_path).join("skills");
    if !skills_dir.exists() {
        return None;
    }

    let mut skills = Vec::new();
    if let Ok(entries) = fs::read_dir(&skills_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let skill_file = entry.path().join("SKILL.md");
                if skill_file.exists() {
                    let skill_name = entry.file_name().to_string_lossy().to_string();
                    let description = parse_skill_description(&skill_file);
                    skills.push(PluginSkill {
                        name: skill_name.clone(),
                        description,
                        invoke_format: format!("/{}:{}", plugin_name, skill_name),
                    });
                }
            }
        }
    }

    if skills.is_empty() {
        None
    } else {
        Some(skills)
    }
}

/// 解析 plugin 目录中的 agents（从 .md 文件 frontmatter 提取，与 CLI 源码一致）
fn parse_plugin_agents(install_path: &str, plugin_name: &str) -> Option<Vec<PluginAgent>> {
    let agents_dir = PathBuf::from(install_path).join("agents");
    if !agents_dir.exists() {
        return None;
    }

    let mut agents = Vec::new();
    if let Ok(entries) = fs::read_dir(&agents_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "md").unwrap_or(false) {
                if let Some((name, description, model)) = parse_agent_frontmatter(&path) {
                    agents.push(PluginAgent {
                        name: name.clone(),
                        description,
                        model,
                        invoke_format: format!("@\"{}:{} (agent)\"", plugin_name, name),
                    });
                }
            }
        }
    }

    if agents.is_empty() {
        None
    } else {
        Some(agents)
    }
}

// ==================== 用户级资源开关 ====================

/// 获取（必要时创建）disabled 备份目录：~/.cc-box/disabled/<category>
pub fn get_disabled_subdir(category: &str) -> Result<PathBuf> {
    let dir = get_gui_config_dir()?.join("disabled").join(category);
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    Ok(dir)
}

/// 校验名称不含路径穿越字符
pub(crate) fn validate_simple_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.contains('\0')
    {
        bail!("Invalid name: {:?}", name);
    }
    Ok(())
}

// ---------- 路径项与符号链接工具 ----------
//
// 背景：用户级 skill/agent 常以**符号链接**安装（macOS/Linux 常见，尤其
// `~/.claude/skills/x -> ../../.agents/skills/x` 这类相对链接）。开关实现必须
// 区分"链接本身"与"链接目标"，且存在性判定不能跟随链接——否则相对链接被 move
// 到 disabled 目录后目标失效，备份既扫不到也恢复不了（历史事故）。

/// 判断目录项是否"存在"——**不跟随**符号链接。
/// `Path::exists()` 对断链符号链接返回 false，会让备份从 UI 消失且无法恢复。
pub(crate) fn path_entry_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// 是否为断链符号链接（链接本身存在，但目标解析不到）
pub(crate) fn is_broken_symlink(path: &Path) -> bool {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => fs::metadata(path).is_err(),
        _ => false,
    }
}

/// 目录项是否可视为用户级资源：真实目录或符号链接（含断链）
fn is_dir_or_link(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta| meta.is_dir() || meta.file_type().is_symlink())
        .unwrap_or(false)
}

/// 词法归一化路径（不触碰文件系统，可用于断链目标）：折叠 "." 与 ".."。
/// 前导 ".." 单独保留——不能把已压入的 ".." 当成普通组件再弹掉
/// （否则相对路径 `a/../../..` 会被错误折成空）。
pub(crate) fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out: Vec<Component> = Vec::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => match out.last() {
                Some(Component::Normal(_)) => {
                    out.pop();
                }
                // 相对路径的 ".." 无法再回退：累积保留
                Some(Component::ParentDir) | None if !path.is_absolute() => out.push(comp),
                // 绝对路径回到根后忽略多余 ".."
                _ => {}
            },
            other => out.push(other),
        }
    }
    let mut result = PathBuf::new();
    for comp in out {
        result.push(comp.as_os_str());
    }
    result
}

/// 目录的真实路径（穿透祖先符号链接）。相对链接里的 ".." 由内核按**真实目录**
/// 解析，词法拼接会得到错误结果（如 `~/.claude` 本身是 dotfiles 符号链接）。
/// 目录不存在/不可解析时退回原路径。
fn canonical_dir(dir: &Path) -> PathBuf {
    fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf())
}

/// 计算 from_dir → to 的相对路径（两者需为绝对路径）；无有效结果为 None
fn relative_path(from_dir: &Path, to: &Path) -> Option<PathBuf> {
    let from = normalize_lexical(from_dir);
    let to = normalize_lexical(to);
    if !from.is_absolute() || !to.is_absolute() {
        return None;
    }
    let from_comps: Vec<_> = from.components().collect();
    let to_comps: Vec<_> = to.components().collect();
    let common = from_comps
        .iter()
        .zip(to_comps.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = PathBuf::new();
    for _ in common..from_comps.len() {
        out.push("..");
    }
    for comp in to_comps.iter().skip(common) {
        out.push(comp.as_os_str());
    }
    if out.as_os_str().is_empty() {
        None
    } else {
        Some(out)
    }
}

/// 删除一个目录项（不跟随符号链接：链接本身被删除）。
/// 目录符号链接在 Windows 上必须用 remove_dir，这里做双路兜底。
fn remove_entry(path: &Path) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        fs::remove_file(path).or_else(|_| fs::remove_dir(path))
    } else if !meta.is_dir() {
        fs::remove_file(path)
    } else {
        fs::remove_dir_all(path)
    }
}

#[cfg(unix)]
fn create_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn create_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    // 目标可能是相对路径：按链接所在目录解析后判断目录/文件类型
    let resolved = match link.parent() {
        Some(dir) if !target.is_absolute() => dir.join(target),
        _ => target.to_path_buf(),
    };
    if resolved.is_dir() {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
}

/// 在 dst 处重建符号链接，保持"解析后目标不变"。
/// 相对链接按 dst 所在目录**重算**相对路径（否则搬进 disabled 目录即断链）；
/// 绝对链接原样保留。返回写入的新目标文本。
fn relocate_symlink(src: &Path, dst: &Path) -> std::io::Result<PathBuf> {
    let target = fs::read_link(src)?;
    let new_target = if target.is_absolute() {
        target
    } else {
        // 内核按"链接所在目录的真实路径"解析相对目标（祖先若为符号链接——
        // 如 `~/.claude -> ~/dotfiles/claude`——词法拼接会得到不存在的路径）。
        let src_dir = canonical_dir(src.parent().unwrap_or_else(|| Path::new(".")));
        let dst_dir = canonical_dir(dst.parent().unwrap_or_else(|| Path::new(".")));
        let resolved = if fs::metadata(src).is_err() {
            // 源链接已断链：可能是历史 bug 留下的备份（相对文本原本相对恢复目标
            // 目录生成）。优先按目标目录重新解析——命中则顺手修复该备份。
            let via_dst = normalize_lexical(&dst_dir.join(&target));
            if fs::metadata(&via_dst).is_ok() {
                via_dst
            } else {
                normalize_lexical(&src_dir.join(&target))
            }
        } else {
            normalize_lexical(&src_dir.join(&target))
        };
        relative_path(&dst_dir, &resolved).unwrap_or(resolved)
    };
    // 目标位残留（历史断链备份）先清掉，避免 create 报 EEXIST
    if path_entry_exists(dst) {
        remove_entry(dst)?;
    }
    create_symlink(&new_target, dst)?;
    Ok(new_target)
}

/// 移动目录项：符号链接按"目标不变"重建，其余走 rename（跨卷回退 copy+remove）。
/// 调用方负责冲突判定；这里只清理目标位的断链残留。
pub(crate) fn move_entry(src: &Path, dst: &Path) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        match relocate_symlink(src, dst) {
            Ok(_) => {
                // 链接已在新位置建好，删除原链接；失败则回滚，避免出现双份
                if let Err(e) = fs::remove_file(src).or_else(|_| fs::remove_dir(src)) {
                    let _ = remove_entry(dst);
                    return Err(e);
                }
                return Ok(());
            }
            Err(e) => {
                // 无法重建（如 Windows 无权限）：退回 rename 旧行为。
                // 绝对链接仍可用；相对链接会断，但至少不阻断用户操作。
                log::warn!(
                    "[Store] Rebuild symlink failed ({}), falling back to rename: {} -> {}",
                    e,
                    src.display(),
                    dst.display()
                );
            }
        }
    }

    if path_entry_exists(dst) {
        remove_entry(dst)?;
    }

    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(e) if e.raw_os_error() == Some(17) || e.raw_os_error() == Some(18) => {
            // 跨卷（EXDEV/EEXIST 兼容旧逻辑）：copy + remove。
            // 复制失败时清掉半成品，避免留下"半个备份"阻塞后续开关。
            if let Err(copy_err) = copy_dir_recursive(src, dst) {
                let _ = remove_entry(dst);
                return Err(std::io::Error::other(copy_err.to_string()));
            }
            if src.is_dir() {
                fs::remove_dir_all(src)
            } else {
                fs::remove_file(src)
            }
        }
        Err(e) => Err(e),
    }
}

// ---------- Skill（目录移动）----------

/// 切换用户级 skill 启用状态（公开 API）
pub fn set_skill_enabled(name: &str, enabled: bool) -> Result<()> {
    let claude_skills = claude_config_dir()?.join("skills");
    let disabled_skills = get_disabled_subdir("skills")?;
    set_skill_enabled_in(&claude_skills, &disabled_skills, name, enabled)
}

/// 内部实现（注入 base 路径，便于单元测试）
pub(crate) fn set_skill_enabled_in(
    claude_base: &Path,
    disabled_base: &Path,
    name: &str,
    enabled: bool,
) -> Result<()> {
    validate_simple_name(name)?;
    let src = claude_base.join(name);
    let dst = disabled_base.join(name);

    let (from, to, op) = if enabled {
        // 存在性一律用 symlink_metadata：断链备份也算"存在"，否则永远恢复不了
        if !path_entry_exists(&dst) {
            bail!("Skill '{}' is not disabled (no backup found)", name);
        }
        // active 侧的断链残留对列表不可见，直接覆盖——否则会永久阻塞恢复
        if path_entry_exists(&src) && !is_broken_symlink(&src) {
            bail!("Skill '{}' already exists in active directory (conflict)", name);
        }
        (dst, src, "enable")
    } else {
        if !path_entry_exists(&src) {
            bail!("Skill '{}' not found in active directory", name);
        }
        // 只有"有效备份"才算冲突；断链是历史 bug 的产物，直接覆盖以恢复可用
        if path_entry_exists(&dst) && !is_broken_symlink(&dst) {
            bail!("Skill '{}' already disabled (backup exists)", name);
        }
        (src, dst, "disable")
    };

    if let Err(e) = move_entry(&from, &to) {
        // Windows：skill 目录被运行中的进程占用（典型：Claude Code 会话已加载
        // 该 skill，目录句柄未共享删除）→ 给出可行动的提示而非裸 os error
        if is_dir_busy_error(&e) {
            bail!(
                "Skill '{}' is in use (directory locked, likely by a running Claude \
                 Code session); close the session and retry",
                name
            );
        }
        // 消息带上底层原因：错误经 anyhow to_string 只显最外层 context，
        // 不带 (e) 时 os error（如拒绝访问的具体码）在链路中丢失
        let cause = e.to_string();
        return Err(e)
            .with_context(move || format!("Failed to {} skill '{}' ({})", op, name, cause));
    }
    Ok(())
}

/// 目录被占用判定（Windows：ERROR_ACCESS_DENIED=5 / ERROR_SHARING_VIOLATION=32）
pub(crate) fn is_dir_busy_error(e: &std::io::Error) -> bool {
    matches!(e.raw_os_error(), Some(5) | Some(32))
}

/// 递归复制目录（用于跨卷 fallback）
fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    if src.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let from = entry.path();
            let to = dst.join(entry.file_name());
            copy_dir_recursive(&from, &to)?;
        }
    } else {
        fs::copy(src, dst)?;
    }
    Ok(())
}

// ---------- Agent（文件移动）----------

/// 切换用户级 agent 启用状态（公开 API）
pub fn set_agent_enabled(name: &str, enabled: bool) -> Result<()> {
    let claude_agents = claude_config_dir()?.join("agents");
    let disabled_agents = get_disabled_subdir("agents")?;
    set_agent_enabled_in(&claude_agents, &disabled_agents, name, enabled)
}

/// 在目录中按"frontmatter name 或文件名 stem"定位 agent 文件。
/// 列表展示的是 frontmatter 名，直接拼 `<name>.md` 会在两者不一致时误报 not found；
/// 返回真实文件路径，移动时沿用其文件名（保证 enable/disable 往返不改名）。
fn find_agent_file(dir: &Path, name: &str) -> Result<Option<PathBuf>> {
    if !dir.exists() {
        return Ok(None);
    }
    // 不能先直查 `<name>.md`：列表展示的是 frontmatter name，若 `bar.md` 的
    // frontmatter 是 `baz`、`foo.md` 的 frontmatter 是 `bar`，直查会把 "bar"
    // 错定位到 `bar.md`（该 agent 实际叫 baz）。因此统一扫描，并让
    // frontmatter 命中优先于文件名命中。
    let mut fm_matches = Vec::new();
    let mut stem_matches = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.extension().map(|e| e == "md").unwrap_or(false) {
                continue;
            }
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            match parse_agent_frontmatter(&path).map(|(n, _, _)| n) {
                Some(fm) if fm == name => fm_matches.push(path),
                // 有 frontmatter 名却不是用户点的那个 agent：它代表别的条目，
                // 文件名不构成身份依据（否则会移动错文件）
                Some(_) => {}
                // 无 frontmatter：只能退回文件名匹配（与列表的 fallback 一致）
                None if stem == name => stem_matches.push(path),
                None => {}
            }
        }
    }
    let mut matches = if fm_matches.is_empty() {
        stem_matches
    } else {
        fm_matches
    };
    match matches.len() {
        0 => Ok(None),
        1 => Ok(matches.pop()),
        _ => bail!("Agent '{}' is ambiguous (multiple matching files)", name),
    }
}

pub(crate) fn set_agent_enabled_in(
    claude_base: &Path,
    disabled_base: &Path,
    name: &str,
    enabled: bool,
) -> Result<()> {
    validate_simple_name(name)?;

    let (from_dir, to_dir, op) = if enabled {
        (disabled_base, claude_base, "enable")
    } else {
        (claude_base, disabled_base, "disable")
    };

    let from = find_agent_file(from_dir, name)?
        .with_context(|| format!("Agent '{}' not found", name))?;
    let filename = from
        .file_name()
        .with_context(|| format!("Invalid agent path for '{}'", name))?
        .to_owned();
    let to = to_dir.join(&filename);

    // 存在性用 symlink_metadata：断链链接也算存在（否则永远恢复不了）。
    // 目标位是断链残留时直接覆盖（active 侧残留对列表不可见，不放行会永久阻塞恢复）
    if path_entry_exists(&to) && !is_broken_symlink(&to) {
        if enabled {
            bail!("Agent '{}' already exists (conflict)", name);
        }
        bail!("Agent '{}' already disabled", name);
    }

    if let Err(e) = move_entry(&from, &to) {
        // 与 skill 一致：带上底层 os 原因（anyhow 只显最外层 context）
        let cause = e.to_string();
        return Err(e)
            .with_context(move || format!("Failed to {} agent '{}' ({})", op, name, cause));
    }
    Ok(())
}

// ---------- MCP（JSON 剪切/粘贴）----------

/// 切换用户级 MCP server 启用状态（公开 API）
pub fn set_mcp_server_enabled(name: &str, enabled: bool) -> Result<()> {
    let home = dirs::home_dir().context("Home directory not found")?;
    let claude_json = home.join(".claude.json");
    let disabled_dir = get_disabled_subdir("mcp")?;
    set_mcp_server_enabled_in(&claude_json, &disabled_dir, name, enabled)
}

pub(crate) fn set_mcp_server_enabled_in(
    claude_json: &Path,
    disabled_dir: &Path,
    name: &str,
    enabled: bool,
) -> Result<()> {
    validate_simple_name(name)?;
    let backup_file = disabled_dir.join(format!("{}.json", name));

    if enabled {
        // backup → mcpServers.<name>
        if !backup_file.exists() {
            bail!("MCP server '{}' is not disabled", name);
        }
        let entry_content = fs::read_to_string(&backup_file)
            .with_context(|| format!("Failed to read backup for '{}'", name))?;
        let entry: serde_json::Value = serde_json::from_str(&entry_content)
            .with_context(|| format!("Invalid JSON in backup for '{}'", name))?;

        let mut root: serde_json::Value = if claude_json.exists() {
            let raw = fs::read_to_string(claude_json)
                .with_context(|| "Failed to read .claude.json")?;
            serde_json::from_str(&raw).with_context(|| "Failed to parse .claude.json")?
        } else {
            serde_json::json!({})
        };

        let root_obj = root
            .as_object_mut()
            .context(".claude.json root is not an object")?;
        let mcp_field = root_obj
            .entry("mcpServers".to_string())
            .or_insert_with(|| serde_json::json!({}));
        let mcp_obj = mcp_field
            .as_object_mut()
            .context("mcpServers is not an object")?;

        if mcp_obj.contains_key(name) {
            bail!("MCP server '{}' already exists in active config (conflict)", name);
        }
        mcp_obj.insert(name.to_string(), entry);

        write_json_atomic(claude_json, &root)?;
        fs::remove_file(&backup_file)
            .with_context(|| format!("Failed to remove backup for '{}'", name))?;
    } else {
        // mcpServers.<name> → backup
        if !claude_json.exists() {
            bail!(".claude.json not found, cannot disable '{}'", name);
        }
        if backup_file.exists() {
            bail!("MCP server '{}' already disabled", name);
        }
        let raw = fs::read_to_string(claude_json)
            .with_context(|| "Failed to read .claude.json")?;
        let mut root: serde_json::Value = serde_json::from_str(&raw)
            .with_context(|| "Failed to parse .claude.json")?;

        let mcp_obj = root
            .get_mut("mcpServers")
            .and_then(|v| v.as_object_mut())
            .context("mcpServers not found or not an object")?;

        let entry = mcp_obj
            .remove(name)
            .with_context(|| format!("MCP server '{}' not found in active config", name))?;

        fs::create_dir_all(disabled_dir)?;
        let pretty = serde_json::to_string_pretty(&entry)?;
        fs::write(&backup_file, pretty)
            .with_context(|| format!("Failed to write backup for '{}'", name))?;

        write_json_atomic(claude_json, &root)?;
    }
    Ok(())
}

/// 原子写 JSON：先写 .tmp 再 rename
pub(crate) fn write_json_atomic(path: &Path, value: &serde_json::Value) -> Result<()> {
    let tmp = path.with_extension("json.tmp");
    let content = serde_json::to_string_pretty(value)?;
    fs::write(&tmp, &content).with_context(|| "Failed to write .tmp file")?;
    fs::rename(&tmp, path).with_context(|| "Failed to rename .tmp to target")?;
    Ok(())
}

// ---------- Plugin（CLI 调用）----------

/// CLI 幂等宽容（plugin enable/disable 单份实现）：状态已是目标态时 CLI 报
/// "already enabled/disabled" 且非零退出（实测 2.1.179）——目标态即成功
fn tolerate_toggle_idempotent(result: Result<String>, enabled: bool) -> Result<String> {
    result.or_else(|e| {
        let msg = format!("{:?}", e);
        let already = if enabled {
            msg.contains("already enabled")
        } else {
            msg.contains("already disabled")
        };
        if already { Ok(String::new()) } else { Err(e) }
    })
}

/// plugin enable/disable 单一执行点（此前三处各写一份 argv 组装 + 幂等宽容 +
/// 双缓存失效，改一处漏两处）：校验 → CLI 调用 → 幂等宽容 → 缓存失效。
/// scope 恒显式传 `-s`（与安装路径同构；user 即 CLI 默认值，语义等价）
fn run_plugin_toggle(
    plugin_id: &str,
    enabled: bool,
    scope: &str,
    project_path: Option<&str>,
    ctx: Option<&CliStreamCtx>,
) -> Result<()> {
    validate_simple_name(plugin_id).context("Invalid plugin id")?;
    // plugin_id 可能含 @（如 paper-tool@orczh），允许这个字符
    if plugin_id.contains('/') || plugin_id.contains('\\') || plugin_id.contains("..") {
        bail!("Invalid plugin id: {:?}", plugin_id);
    }
    let action = if enabled { "enable" } else { "disable" };
    // project/local 需要项目 cwd；user 不需要
    let cwd = install_scope_cwd(scope, project_path)?;
    let result = tolerate_toggle_idempotent(
        run_claude_command_ctx(
            &["plugin", action, plugin_id, "-s", scope],
            cwd.as_deref(),
            ctx,
        ),
        enabled,
    );
    // 无论成败都失效缓存：CLI 可能已部分写入，且失败后下次读取必须反映真实状态
    // （市场列表缓存含 installed/enabled 徽标，一并失效）
    invalidate_plugins_list_cache();
    invalidate_plugin_market_cache();
    result.with_context(|| format!("Failed to {} plugin '{}'", action, plugin_id))?;
    Ok(())
}

/// 切换 plugin 启用状态（调用 claude plugin enable/disable）
pub fn set_plugin_enabled(
    plugin_id: &str,
    enabled: bool,
    action_id: Option<String>,
) -> Result<()> {
    run_plugin_toggle(
        plugin_id,
        enabled,
        "user",
        None,
        action_id.map(|id| CliStreamCtx { action_id: id, step: "toggle".into(), quiet: false }).as_ref(),
    )
}

/// 切换 plugin 启用状态（带作用域）：project/local 安装绑定项目目录——CLI 的
/// enable/disable 必须在该项目 cwd 下执行且显式 `-s`，auto-detect 会找不到
/// 或改错份；user/未指定走 CLI 默认（同显式 user）
pub fn set_plugin_enabled_scoped(
    plugin_id: &str,
    enabled: bool,
    scope: Option<&str>,
    project_path: Option<&str>,
    action_id: Option<String>,
) -> Result<()> {
    run_plugin_toggle(
        plugin_id,
        enabled,
        scope.unwrap_or("user"),
        project_path,
        action_id.map(|id| CliStreamCtx { action_id: id, step: "toggle".into(), quiet: false }).as_ref(),
    )
}

// ---------- Plugin 市场（浏览 + 安装管理，全部包装 claude plugin CLI）----------
//
// 市场注册事实源是 Claude 自己的 known_marketplaces.json，CC-Box 只读；
// 添加/移除/刷新/安装/卸载/更新全部转发 CLI（marketplace add 解析 URL/GitHub/
// 本地路径的能力在 CLI 侧），CC-Box 不建第二份注册表。

/// 市场操作（clone/网络下载）的超时上限
const CLI_MARKET_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

/// 带超时执行已配置好的命令（argv 语义，供长耗时 CLI 调用使用）。
/// 成功 → stdout；失败（非零退出/超时/spawn 失败）→ Err（优先 stderr）。
/// 管道读取放独立线程：避免子进程写满管道阻塞而我们仍在轮询的死锁；
/// 超时分支不 join 读线程（kill 后孙进程可能持有管道），直接 bail。
/// **单点应用平台配置**（Windows CREATE_NO_WINDOW）：所有经此的 claude/git
/// 等控制台子进程一律不弹 cmd 黑窗，调用方无需各自记得加 flag。
pub(crate) fn run_command_with_timeout(
    cmd: &mut std::process::Command,
    timeout: std::time::Duration,
) -> Result<String> {
    let (status, stdout, stderr) = run_command_parts_with_timeout(cmd, timeout)?;
    if status.success() {
        Ok(stdout)
    } else {
        bail!(
            "command failed (exit {:?}): {}",
            status.code(),
            if stderr.trim().is_empty() { stdout.trim() } else { stderr.trim() }
        );
    }
}

/// 宽松形态：进程正常退出（无论 exit code）即返回 (status, stdout, stderr)，
/// 仅 spawn 失败/超时返回 Err。plugins list 等「失败也要读 stdout」的调用用
/// （旧 CLI 的错误提示常在 stdout，不能因非零退出丢弃）。
pub(crate) fn run_command_parts_with_timeout(
    cmd: &mut std::process::Command,
    timeout: std::time::Duration,
) -> Result<(std::process::ExitStatus, String, String)> {
    use std::process::Stdio;

    crate::platform::configure_command(cmd);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().context("Failed to spawn command")?;

    let stdout_pipe = child.stdout.take().context("missing stdout pipe")?;
    let stderr_pipe = child.stderr.take().context("missing stderr pipe")?;
    let stdout_join = std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = std::io::Read::read_to_string(&mut { stdout_pipe }, &mut buf);
        buf
    });
    let stderr_join = std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = std::io::Read::read_to_string(&mut { stderr_pipe }, &mut buf);
        buf
    });

    let start = std::time::Instant::now();
    let poll = std::time::Duration::from_millis(50);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    kill_process_tree(child.id());
                    let _ = child.wait();
                    bail!("command timed out after {}s", timeout.as_secs());
                }
                std::thread::sleep(poll);
            }
            Err(e) => bail!("wait failed: {}", e),
        }
    };

    let stdout = stdout_join.join().unwrap_or_default();
    let stderr = stderr_join.join().unwrap_or_default();
    Ok((status, stdout, stderr))
}

/// 终止进程树：Windows 上 cmd/npm 等 wrapper 会派生孙进程（claude → node），
/// 只 kill 外层会留下持有管道的孤儿——用 taskkill /T 连树杀；Unix 直接 SIGKILL。
pub(crate) fn kill_process_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut kill = crate::platform::new_command("taskkill");
        let _ = kill
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .output();
    }
    #[cfg(not(windows))]
    {
        let _ = crate::platform::new_command("kill")
            .args(["-9", &pid.to_string()])
            .output();
    }
}

/// argv 版 claude CLI 调用（现有 run_claude_command 用 split_whitespace，
/// 无法携带含空格的参数，也没有 cwd 与超时）
fn run_claude_command_argv(args: &[&str], cwd: Option<&Path>) -> Result<String> {
    let mut cmd = claude_command();
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    run_command_with_timeout(&mut cmd, CLI_MARKET_TIMEOUT)
        .with_context(|| format!("claude {} failed", args.join(" ")))
}

// ---------- 市场命令流式执行（PTY + plugin-cli-output 事件） ----------
//
// 市场操作可达 120s 且唯一实时信息源是 CLI 的 TTY 渲染（管道下 Node stdout
// 块缓冲，输出进程退出才到——实测）。经 run_claude_pty_command 执行并把清洗
// 后的行实时 emit 给前端；action_id 由前端生成传入，None 时静默退回管道执行
// （旧远程桌面/无 UI 场景不 emit）。

/// 一次市场动作的流式上下文：actionId 定位前端输出区，step 标注当前 CLI 段；
/// quiet = 内部步骤不流式展示（如安装后 auto-enable——CLI 对「已启用」恒报
/// ✘ Failed to enable ... already enabled 误报，展示出来用户必误读为失败）
#[derive(Clone, Debug)]
pub(crate) struct CliStreamCtx {
    pub(crate) action_id: String,
    pub(crate) step: String,
    pub(crate) quiet: bool,
}

/// emit 一条输出事件（无全局句柄——如测试环境——静默跳过）
fn emit_cli_out(ctx: &CliStreamCtx, out: crate::pty::PtyOut) {
    use serde_json::json;
    if let Some(app) = crate::gui_app_handle() {
        let payload = match out {
            crate::pty::PtyOut::Line(text) => json!({
                "actionId": ctx.action_id,
                "step": ctx.step,
                "text": text,
                "replace": false,
            }),
            // 整屏重置帧：前端清空输出区重建（TUI 每帧绝对定位重绘，
            // 线性行替换无法表达）
            crate::pty::PtyOut::Screen(text) => json!({
                "actionId": ctx.action_id,
                "step": ctx.step,
                "text": text,
                "replace": true,
                "reset": true,
            }),
        };
        crate::events::emit_all(app, crate::events::names::PLUGIN_CLI_OUTPUT, payload);
    }
}

/// 带流式上下文的 claude CLI 调用：有 ctx 走 PTY 流式（实时 emit），否则
/// 退回管道一次性执行。成败判定与错误形态与 run_claude_command_argv 一致。
fn run_claude_command_ctx(
    args: &[&str],
    cwd: Option<&Path>,
    ctx: Option<&CliStreamCtx>,
) -> Result<String> {
    let Some(ctx) = ctx else {
        return run_claude_command_argv(args, cwd);
    };
    let ctx = ctx.clone();
    let quiet = ctx.quiet;
    let (success, output) = crate::pty::run_claude_pty_command(
        args,
        cwd,
        CLI_MARKET_TIMEOUT,
        |out| {
            if !quiet {
                emit_cli_out(&ctx, out);
            }
        },
    )
    .with_context(|| format!("claude {} failed", args.join(" ")))?;
    if success {
        Ok(output)
    } else {
        // PTY 下 stdout/stderr 合流，全部在 output 里
        bail!(
            "claude {} failed (exit non-zero): {}",
            args.join(" "),
            output.trim()
        )
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketplacePluginEntry {
    pub name: String,
    pub description: Option<String>,
    pub version: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    /// 市场清单声明的组件清单（安装确认的信任提示依据）
    pub components: Option<MarketplaceComponents>,
    /// 安装量（Claude 的 plugin-catalog-cache.json::unique_installs，按热度排序依据）
    pub installs: Option<u64>,
    /// 精选置顶（marketplace.json 条目的 `ccbox.pinned`，自有市场用）
    #[serde(default)]
    pub pinned: bool,
    /// 精选排序（`ccbox.order`，升序；与 pinned 一起决定顺序）
    #[serde(default)]
    pub order: Option<i64>,
    /// 插件图标（`ccbox.icon`：emoji / 短文本 / http(s) 图片 URL）
    #[serde(default)]
    pub icon: Option<String>,
    /// 该插件是否已安装（按 `name@市场名` 匹配已安装列表）
    pub installed: bool,
    /// 已安装时的启用状态
    pub enabled: Option<bool>,
    /// 已安装版本（plugins list --json 的 version；未安装/CLI 未回报为 None）
    #[serde(default)]
    pub installed_version: Option<String>,
    /// 市场清单版本是否比已装版本新（None = 任一侧缺版本，无法判定）。
    /// 判定只做版本串比较——真正的更新以 CLI `plugin update` 拉取结果为准
    #[serde(default)]
    pub update_available: Option<bool>,
    /// 各 scope 的安装明细（同插件可同时装在 user 与某项目）
    #[serde(default)]
    pub installations: Vec<PluginInstallationEntry>,
    /// 面板同视角匹配的安装位置（卸载/更新命令对准它，防按 UI 作用域误发；
    /// 未安装为 None）
    #[serde(default)]
    pub matched_scope: Option<String>,
    #[serde(default)]
    pub matched_project_path: Option<String>,
}

/// 单个安装位置（scope + 启用态 + 项目路径）
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallationEntry {
    pub scope: String,
    pub enabled: bool,
    /// project/local scope 的项目路径
    pub project_path: Option<String>,
}

/// plugins list --json 的已安装轻量信息（市场条目徽标数据源）
#[derive(Debug, Clone)]
pub(crate) struct InstalledLite {
    pub(crate) enabled: bool,
    pub(crate) version: Option<String>,
    pub(crate) scope: String,
    pub(crate) project_path: Option<String>,
}

/// 宽松版本比较：市场版本是否比已装版本新。
/// 按 `.`/`-` 分段：数字段按数值比较（"10" > "9"），非数字段按字符串比较；
/// 首个不同段决定结果，全相同（含相等）为不新。
/// **已知偏差**：非数字段排在所有数字段之后，故 "1.0.0-beta" > "1.0.0"
/// （semver 语义应为更旧）——预发布版本会误亮「有更新」徽标；仅影响展示，
/// 真实更新以 CLI plugin update 拉取结果为准。
pub(crate) fn market_version_newer(market: &str, installed: &str) -> bool {
    let split = |s: &str| -> Vec<(u64, String)> {
        s.trim()
            .trim_start_matches(['v', 'V'])
            .split(['.', '-'])
            .filter(|seg| !seg.is_empty())
            .map(|seg| match seg.parse::<u64>() {
                Ok(n) => (n, String::new()),
                // 非数字段排在所有数字段之后（(u64::MAX, 小写字符串)）
                Err(_) => (u64::MAX, seg.to_lowercase()),
            })
            .collect()
    };
    let a = split(market);
    let b = split(installed);
    let len = a.len().max(b.len());
    for i in 0..len {
        // 缺失段视为最小值 (0, "")
        let sa = a.get(i).cloned().unwrap_or((0, String::new()));
        let sb = b.get(i).cloned().unwrap_or((0, String::new()));
        if sa != sb {
            return sa > sb;
        }
    }
    false
}

/// 插件组件清单（marketplace.json 的 commands/agents/hooks/mcpServers/skills，
/// 每项可为相对路径字符串或 {name, description} 对象，统一取名称）
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketplaceComponents {
    pub commands: Vec<String>,
    pub agents: Vec<String>,
    pub hooks: Vec<String>,
    pub mcp_servers: Vec<String>,
    pub skills: Vec<String>,
    pub lsp_servers: Vec<String>,
}

impl MarketplaceComponents {
    fn is_empty(&self) -> bool {
        self.commands.is_empty()
            && self.agents.is_empty()
            && self.hooks.is_empty()
            && self.mcp_servers.is_empty()
            && self.skills.is_empty()
            && self.lsp_servers.is_empty()
    }
}

/// 组件名展示归一化：路径 → 末段，去 .md/.json 扩展名
/// （市场清单常写 "./skills/xlsx"、"./hooks/hooks.json"）
fn normalize_component_name(raw: &str) -> Option<String> {
    let s = raw.trim().trim_end_matches(['/', '\\']);
    if s.is_empty() {
        return None;
    }
    let seg = s.rsplit(['/', '\\']).next().unwrap_or(s);
    let name = seg
        .strip_suffix(".md")
        .or_else(|| seg.strip_suffix(".json"))
        .unwrap_or(seg)
        .trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// 单类组件展示上限（防止超大型插件把详情撑爆）
const MAX_COMPONENT_NAMES: usize = 40;

fn push_unique(out: &mut Vec<String>, item: String) {
    if out.len() < MAX_COMPONENT_NAMES && !out.iter().any(|x| x == &item) {
        out.push(item);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CompKind {
    /// commands / agents：*.md 文件名
    Md,
    /// skills：含 SKILL.md 的子目录
    Skills,
    /// hooks：hooks.json 的事件名
    Hooks,
    /// mcpServers：.mcp.json 的服务器名
    Mcp,
}

/// 扫描命令/agent 目录：*.md 文件名（去扩展名）
fn scan_md_dir(dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.strip_suffix(".md").map(|s| s.to_string())
        })
        .collect();
    names.sort();
    for n in names {
        push_unique(out, n);
    }
}

/// 扫描 skills 目录：含 SKILL.md 的子目录名
fn scan_skills_dir(dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("SKILL.md").is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    for n in names {
        push_unique(out, n);
    }
}

/// hooks 文件 → 事件名（兼容 { hooks: { Event: [...] } } 与 { Event: [...] }）
fn scan_hooks_file(file: &Path, out: &mut Vec<String>) {
    let Ok(content) = fs::read_to_string(file) else { return };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) else { return };
    let Some(map) = v
        .get("hooks")
        .and_then(|h| h.as_object())
        .or_else(|| v.as_object())
    else {
        return;
    };
    let mut names: Vec<String> = map
        .iter()
        .filter(|(_, val)| val.is_array())
        .map(|(k, _)| k.clone())
        .collect();
    names.sort();
    for n in names {
        push_unique(out, n);
    }
}

/// mcp 配置 → 服务器名（兼容 { mcpServers: {...} } 与直接 {...}）
fn scan_mcp_file(file: &Path, out: &mut Vec<String>) {
    let Ok(content) = fs::read_to_string(file) else { return };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) else { return };
    let Some(map) = v
        .get("mcpServers")
        .and_then(|m| m.as_object())
        .or_else(|| v.as_object())
    else {
        return;
    };
    let mut names: Vec<String> = map.keys().cloned().collect();
    names.sort();
    for n in names {
        push_unique(out, n);
    }
}

/// monitors 配置 → 监视器名（条目 name 字段；兼容 { monitors: [...] } 包装）
fn scan_monitors_file(file: &Path, out: &mut Vec<String>) {
    let Ok(content) = fs::read_to_string(file) else { return };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) else { return };
    let Some(items) = v.as_array().or_else(|| v.get("monitors").and_then(|m| m.as_array())) else {
        return;
    };
    for item in items {
        if let Some(n) = item.get("name").and_then(|n| n.as_str()) {
            push_unique(out, n.to_string());
        }
    }
}

/// 目录 → *.json 文件名（去扩展名，如 themes/）
fn scan_json_names(dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.strip_suffix(".json").map(|s| s.to_string())
        })
        .collect();
    names.sort();
    for n in names {
        push_unique(out, n);
    }
}

/// 按类型扫描一个路径（目录或文件）
fn scan_path(kind: CompKind, path: &Path, out: &mut Vec<String>) {
    match kind {
        CompKind::Md => scan_md_dir(path, out),
        CompKind::Skills => scan_skills_dir(path, out),
        CompKind::Hooks => {
            if path.is_dir() {
                scan_hooks_file(&path.join("hooks.json"), out);
            } else {
                scan_hooks_file(path, out);
            }
        }
        CompKind::Mcp => {
            if path.is_dir() {
                scan_mcp_file(&path.join(".mcp.json"), out);
            } else {
                scan_mcp_file(path, out);
            }
        }
    }
}

/// 清单声明的组件项：字符串 / 数组（字符串或 {name} 对象）/ 对象键
fn declared_raw(entry: &serde_json::Value, key: &str) -> Vec<String> {
    match entry.get(key) {
        Some(serde_json::Value::String(s)) => vec![s.clone()],
        Some(serde_json::Value::Array(a)) => a
            .iter()
            .filter_map(|item| {
                item.as_str()
                    .map(|s| s.to_string())
                    .or_else(|| item.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
            })
            .collect(),
        Some(serde_json::Value::Object(o)) => o.keys().cloned().collect(),
        _ => Vec::new(),
    }
}

/// 展开清单声明：能落到插件目录里的路径按类型扫描（目录→扫，hooks/mcp 文件→读），
/// 否则按归一化名展示
fn expand_declared(
    entry: &serde_json::Value,
    key: &str,
    plugin_dir: Option<&Path>,
    kind: CompKind,
    out: &mut Vec<String>,
) {
    for raw in declared_raw(entry, key) {
        if let Some(dir) = plugin_dir {
            let p = Path::new(&raw);
            let path = if p.is_absolute() {
                p.to_path_buf()
            } else {
                dir.join(&raw)
            };
            let file_like = matches!(kind, CompKind::Hooks | CompKind::Mcp);
            if path.is_dir() || (file_like && path.is_file()) {
                scan_path(kind, &path, out);
                continue;
            }
        }
        if let Some(n) = normalize_component_name(&raw) {
            push_unique(out, n);
        }
    }
}

fn read_plugin_json(dir: &Path) -> Option<serde_json::Value> {
    // 规范位置 .claude-plugin/plugin.json；agent-plugins 新 schema 也允许根目录 plugin.json
    let content = fs::read_to_string(dir.join(".claude-plugin").join("plugin.json"))
        .or_else(|_| fs::read_to_string(dir.join("plugin.json")))
        .ok()?;
    serde_json::from_str(&content).ok()
}

/// hooks 配置文件 → (事件名, matcher 条目对象) 列表
/// （兼容 { hooks: { Event: [...] } } 与 { Event: [...] }）
fn hooks_file_entries(file: &Path, out: &mut Vec<(String, serde_json::Value)>) {
    let Ok(content) = fs::read_to_string(file) else { return };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) else { return };
    let Some(map) = v
        .get("hooks")
        .and_then(|h| h.as_object())
        .or_else(|| v.as_object())
    else {
        return;
    };
    for (event, val) in map {
        if let Some(arr) = val.as_array() {
            for e in arr {
                out.push((event.clone(), e.clone()));
            }
        }
    }
}

/// 插件 hooks 的单一收集来源：hooks/hooks.json、根 hooks.json、
/// plugin.json 声明路径（字符串/数组）与内联 object（键=事件名）
fn collect_plugin_hook_entries(install_path: &Path) -> Vec<(String, serde_json::Value)> {
    let mut out = Vec::new();
    hooks_file_entries(&install_path.join("hooks").join("hooks.json"), &mut out);
    hooks_file_entries(&install_path.join("hooks.json"), &mut out);
    if let Some(pj) = read_plugin_json(install_path) {
        for raw in declared_raw(&pj, "hooks") {
            let file = install_path.join(&raw);
            if file.is_file() {
                hooks_file_entries(&file, &mut out);
            } else if let Some(arr) = pj
                .get("hooks")
                .and_then(|h| h.as_object())
                .and_then(|m| m.get(&raw))
                .and_then(|v| v.as_array())
            {
                // 内联 object：raw 为事件名，值为 matcher 条目数组
                for e in arr {
                    out.push((raw.clone(), e.clone()));
                }
            }
        }
    }
    out
}

/// 插件提供的 commands 与 hook 事件（供面板明细与 Hooks 面板插件组）。
/// 覆盖官方形态：commands/ 目录、hooks/hooks.json、根 hooks.json、
/// plugin.json 声明的 commands 路径与内联（object 键=事件名）/路径式（含数组）hooks。
pub(crate) fn parse_plugin_commands_hooks(install_path: &Path) -> (Vec<String>, Vec<String>) {
    let mut commands = Vec::new();
    scan_md_dir(&install_path.join("commands"), &mut commands);
    let mut hooks = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (event, _) in collect_plugin_hook_entries(install_path) {
        if !seen.contains(&event) {
            seen.push(event);
        }
    }
    seen.sort();
    for event in seen {
        push_unique(&mut hooks, event);
    }
    if let Some(pj) = read_plugin_json(install_path) {
        if commands.is_empty() {
            expand_declared(&pj, "commands", Some(install_path), CompKind::Md, &mut commands);
        }
    }
    (commands, hooks)
}

/// hook 对象摘要：command → url → prompt 回退链（与 HookItem 一致）
fn plugin_hook_summary(h: &serde_json::Value) -> Option<String> {
    for key in ["command", "url", "prompt"] {
        if let Some(s) = h.get(key).and_then(|v| v.as_str()) {
            return Some(s.to_string());
        }
    }
    None
}

/// 插件 hooks 只读明细（Hooks 面板「插件」组）：展开为逐条 hook，
/// 按事件名稳定排序
pub(crate) fn parse_plugin_hooks_detail(install_path: &Path) -> Vec<PluginHookEntry> {
    let mut entries = collect_plugin_hook_entries(install_path);
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = Vec::new();
    for (event, entry) in entries {
        let matcher = entry.get("matcher").and_then(|m| m.as_str()).map(String::from);
        if let Some(hooks) = entry.get("hooks").and_then(|h| h.as_array()) {
            for h in hooks {
                out.push(PluginHookEntry {
                    event: event.clone(),
                    matcher: matcher.clone(),
                    hook_type: h.get("type").and_then(|t| t.as_str()).map(String::from),
                    summary: plugin_hook_summary(h),
                    timeout: h.get("timeout").cloned().filter(|v| !v.is_null()),
                });
            }
        } else {
            out.push(PluginHookEntry {
                event,
                matcher,
                hook_type: None,
                summary: None,
                timeout: None,
            });
        }
    }
    out
}

/// 插件提供的 lsp / monitors / themes 组件名（默认位置 + plugin.json 声明/内联）。
/// lsp：根 .lsp.json 或 plugin.json lspServers（内联 object 键=服务器名 / 路径）；
/// monitors：monitors/monitors.json 或 plugin.json monitors（内联条目 name / 路径）；
/// themes：themes/ 目录 *.json 或 plugin.json themes 路径（目录→扫，文件→名）。
pub(crate) fn parse_plugin_extra_components(install_path: &Path) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut lsp = Vec::new();
    scan_mcp_file(&install_path.join(".lsp.json"), &mut lsp);
    let mut monitors = Vec::new();
    scan_monitors_file(&install_path.join("monitors").join("monitors.json"), &mut monitors);
    let mut themes = Vec::new();
    scan_json_names(&install_path.join("themes"), &mut themes);
    if let Some(pj) = read_plugin_json(install_path) {
        for raw in declared_raw(&pj, "lspServers") {
            let file = install_path.join(&raw);
            if file.is_file() {
                scan_mcp_file(&file, &mut lsp);
            } else {
                push_unique(&mut lsp, raw);
            }
        }
        for raw in declared_raw(&pj, "monitors") {
            let file = install_path.join(&raw);
            if file.is_file() {
                scan_monitors_file(&file, &mut monitors);
            } else {
                push_unique(&mut monitors, raw);
            }
        }
        for raw in declared_raw(&pj, "themes") {
            let p = install_path.join(&raw);
            if p.is_dir() {
                scan_json_names(&p, &mut themes);
            } else if let Some(n) = normalize_component_name(&raw) {
                push_unique(&mut themes, n);
            }
        }
    }
    (lsp, monitors, themes)
}

/// 组件清单：清单/plugin.json 声明优先，缺失时扫描插件目录
/// （Claude 原生插件按 commands/ agents/ skills/ hooks/hooks.json .mcp.json 自动发现）
pub(crate) fn parse_components(entry: &serde_json::Value, plugin_dir: Option<&Path>) -> Option<MarketplaceComponents> {
    let pj = plugin_dir.and_then(read_plugin_json);
    let mut c = MarketplaceComponents {
        commands: Vec::new(),
        agents: Vec::new(),
        hooks: Vec::new(),
        mcp_servers: Vec::new(),
        skills: Vec::new(),
        lsp_servers: Vec::new(),
    };

    let mut decl = |key: &str, kind: CompKind, out: &mut Vec<String>| {
        expand_declared(entry, key, plugin_dir, kind, out);
        if let Some(pj) = &pj {
            expand_declared(pj, key, plugin_dir, kind, out);
        }
    };
    decl("commands", CompKind::Md, &mut c.commands);
    decl("agents", CompKind::Md, &mut c.agents);
    decl("hooks", CompKind::Hooks, &mut c.hooks);
    decl("mcpServers", CompKind::Mcp, &mut c.mcp_servers);
    decl("skills", CompKind::Skills, &mut c.skills);
    // LSP：条目/plugin.json 内联声明（object 键=服务器名）或 .lsp.json 路径
    decl("lspServers", CompKind::Mcp, &mut c.lsp_servers);

    if let Some(dir) = plugin_dir {
        if c.commands.is_empty() {
            scan_md_dir(&dir.join("commands"), &mut c.commands);
        }
        if c.agents.is_empty() {
            scan_md_dir(&dir.join("agents"), &mut c.agents);
        }
        if c.skills.is_empty() {
            scan_skills_dir(&dir.join("skills"), &mut c.skills);
        }
        if c.hooks.is_empty() {
            scan_hooks_file(&dir.join("hooks").join("hooks.json"), &mut c.hooks);
            scan_hooks_file(&dir.join("hooks.json"), &mut c.hooks);
        }
        if c.mcp_servers.is_empty() {
            scan_mcp_file(&dir.join(".mcp.json"), &mut c.mcp_servers);
            // agent-plugins 新 schema：mcp.json 与 .mcp.json 同义
            scan_mcp_file(&dir.join("mcp.json"), &mut c.mcp_servers);
        }
        if c.lsp_servers.is_empty() {
            scan_mcp_file(&dir.join(".lsp.json"), &mut c.lsp_servers);
        }
    }

    if c.is_empty() {
        None
    } else {
        Some(c)
    }
}

/// 读取 Claude 维护的插件热度（`plugins/plugin-catalog-cache.json` 的
/// `catalog.plugins[*].unique_installs`，键为 `name@marketplace`）。
/// 文件缺失/损坏 → 空表（列表退化为按名称排序）。
fn load_plugin_installs(config_dir: &Path) -> HashMap<String, u64> {
    let path = config_dir
        .join("plugins")
        .join("plugin-catalog-cache.json");
    let Ok(content) = fs::read_to_string(&path) else {
        return HashMap::new();
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) else {
        return HashMap::new();
    };
    let Some(map) = v
        .pointer("/catalog/plugins")
        .and_then(|p| p.as_object())
    else {
        return HashMap::new();
    };
    map.iter()
        .filter_map(|(id, entry)| {
            entry
                .get("unique_installs")
                .and_then(|n| n.as_u64())
                .map(|n| (id.clone(), n))
        })
        .collect()
}

/// 解析插件源码目录：市场条目相对 source 指向仓库内路径；
/// 远程源未安装时没有本地源码，退到已安装缓存
/// `<config>/plugins/cache/<市场>/<插件>/<版本>/`。
/// market_dir = None（json 文件形态的浏览缓存）时无仓库目录，直接走缓存回退
/// ——不能传空 Path，否则相对 source 会按进程 CWD 探测出无关目录。
fn resolve_plugin_dir(
    market_dir: Option<&Path>,
    market_name: &str,
    entry: &serde_json::Value,
    plugin_name: &str,
    config_dir: &Path,
) -> Option<PathBuf> {
    if let Some(dir) = market_dir {
        // installLocation 直接指向 .json（file 源市场）时没有仓库目录可扫描
        let has_repo_dir = dir.extension().map(|e| e != "json").unwrap_or(true);
        if let Some(serde_json::Value::String(src)) = entry.get("source") {
            // 只接受市场仓库内的相对路径（防止远程清单指向本地任意目录）
            if has_repo_dir && !src.contains("..") {
                let p = Path::new(src);
                if !p.is_absolute() {
                    let plugin = dir.join(src);
                    if plugin.is_dir() {
                        return Some(plugin);
                    }
                }
            }
        }
    }
    let root = config_dir
        .join("plugins")
        .join("cache")
        .join(market_name)
        .join(plugin_name);
    let mut dirs: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(&root)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let mtime = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (mtime, e.path())
        })
        .collect();
    dirs.sort_by(|a, b| a.0.cmp(&b.0));
    dirs.pop().map(|(_, p)| p)
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketplaceInfo {
    pub name: String,
    pub install_location: String,
    /// 上次拉取时间（注册市场 = Claude 的 known_marketplaces.json::lastUpdated；
    /// 未注册市场 = CC-Box 浏览缓存的拉取时间）
    pub last_updated: Option<String>,
    pub plugins: Vec<MarketplacePluginEntry>,
    /// marketplace.json 读取/解析失败原因（市场仍列出，便于用户排查）
    pub load_error: Option<String>,
    /// 来源：preset（OSS 推荐，未添加）/ user（用户添加）/ registered（仅 Claude 注册）
    pub origin: String,
    /// 是否已注册到 Claude（known_marketplaces.json）
    pub registered: bool,
    /// 市场来源（owner/repo、git URL、marketplace.json URL、本地路径；仅 preset/user）
    pub source: Option<String>,
    /// preset 展示字段
    pub description: Option<String>,
    pub pinned: bool,
    pub order: Option<i64>,
    pub icon: Option<String>,
}

/// 市场列表内存缓存（组件目录扫描 + plugins list 的代价随插件数量增长）；
/// 元组第二项为代际（见 MARKET_CACHE_GEN），防止慢加载把失效后的旧数据写回缓存
static MARKET_LIST_CACHE: Mutex<Option<(std::time::Instant, u64, String, Vec<MarketplaceInfo>)>> =
    Mutex::new(None);
const MARKET_LIST_TTL: std::time::Duration = std::time::Duration::from_secs(60);
/// 缓存代际：每次失效 +1；加载完成时若代际已变（期间有人失效，如后台刷新完成），
/// 放弃写回——否则旧数据带新时间戳驻留缓存，自动更新在 TTL 内不生效
static MARKET_CACHE_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 失效市场列表缓存（市场增删/刷新、插件安装或启停后调用）
pub(crate) fn invalidate_plugin_market_cache() {
    MARKET_CACHE_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if let Ok(mut guard) = MARKET_LIST_CACHE.lock() {
        *guard = None;
    }
}

/// 读取 Claude 已注册市场与各市场插件条目（含 installed/enabled 徽标，
/// 按 project_view 项目视角判定——与 Plugins 面板同一口径）。
/// 未注册任何市场（文件不存在）时返回空列表而非报错（首次使用场景）。
/// 结果按 60s 内存缓存：打开市场浏览器与刷新后立即重读都不再重复扫描插件目录。
pub fn get_plugin_marketplaces(project_view: &str) -> Result<Vec<MarketplaceInfo>> {
    // 锁中毒降级继续用（与 PLUGINS_LIST_CACHE 同策略）：持锁 panic 后若跳过缓存，
    // 市场列表会静默退化为每次全量扫描（含 CLI 子进程）且无日志
    let mut guard = MARKET_LIST_CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((at, _gen, view, data)) = guard.as_ref() {
        if at.elapsed() < MARKET_LIST_TTL && view == project_view {
            return Ok(data.clone());
        }
    }
    let gen = MARKET_CACHE_GEN.load(std::sync::atomic::Ordering::SeqCst);
    let data = load_plugin_marketplaces(project_view)?;
    // 拿锁后在锁内复核代际（失效方先 gen+1 再拿同一把锁）：锁外复核存在
    // 「复核后、拿锁前」被失效插入的窗口，旧数据会带新时间戳多活一个 TTL
    if MARKET_CACHE_GEN.load(std::sync::atomic::Ordering::SeqCst) == gen {
        *guard = Some((
            std::time::Instant::now(),
            gen,
            project_view.to_string(),
            data.clone(),
        ));
    }
    Ok(data)
}

fn load_plugin_marketplaces(project_view: &str) -> Result<Vec<MarketplaceInfo>> {
    // 两路并行：plugins list 是 CLI 子进程（秒级）、presets 含网络（冷启动 5s 超时），
    // 串行会让首次打开等待两者之和——并行后总耗时 ≈ 最慢一路。
    // installed 徽标与已装版本来自 plugins list --json（短 TTL 缓存，在项目
    // 视角 cwd 下执行——project/local 条目的 enabled 按执行目录计算）；
    // 同一插件可装在多个 scope（user + 项目），按 id 聚合为列表
    let (installed, (custom_markets, presets)) = std::thread::scope(|s| {
        let installed_handle = s.spawn(|| {
            let mut installed: std::collections::HashMap<String, Vec<InstalledLite>> =
                Default::default();
            if let Ok(raw) = plugins_list_json_in(Some(project_view)) {
                if let Ok(list) = serde_json::from_str::<Vec<CliPluginLite>>(&raw) {
                    for p in list {
                        installed.entry(p.id).or_default().push(InstalledLite {
                            enabled: p.enabled,
                            version: p.version,
                            scope: p.scope,
                            project_path: p.project_path,
                        });
                    }
                }
            }
            installed
        });
        // 推荐清单获取失败不阻塞市场列表（只影响 preset 分组）
        let presets = get_market_presets().unwrap_or_default();
        // config 读取失败传出主线程 `?`（保持原错误语义）
        let custom = get_app_config().map(|c| c.custom_markets.unwrap_or_default());
        (
            installed_handle.join().unwrap_or_default(),
            (custom, presets),
        )
    });
    let custom_markets = custom_markets?;
    // ccbox-market 内置为默认个人市场（全新环境也能直接浏览官方精选，不依赖用户手动添加）
    let custom = with_builtin_market(&custom_markets, &presets);
    let mut list =
        get_plugin_marketplaces_in(&claude_config_dir()?, &installed, &custom, &presets, project_view)?;
    // 内置条目沿用推荐清单的描述/图标（走 custom 路径本身不带这些展示字段）
    if let (Some(p), Some(m)) = (
        presets
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(CCBOX_MARKET_NAME)),
        list.iter_mut().find(|m| {
            m.name.eq_ignore_ascii_case(CCBOX_MARKET_NAME) && m.origin == "user"
        }),
    ) {
        if m.description.is_none() {
            m.description = p.description.clone();
        }
        if m.icon.is_none() {
            m.icon = p.icon.clone();
        }
    }
    Ok(list)
}

/// 市场来源分类（未注册市场的浏览方式）
pub(crate) enum MarketSource {
    /// 本地目录（直读，不缓存）
    Dir(PathBuf),
    /// marketplace.json URL（HTTP GET → 缓存文件）
    JsonUrl(String),
    /// git 仓库（owner/repo 简写或 git URL → clone --depth 1 到缓存目录）
    Git(String),
}

/// 分类市场来源：URL(.json) / URL(git) / 本地目录 / GitHub owner-repo 简写
pub(crate) fn classify_market_source(source: &str) -> Result<MarketSource> {
    let s = source.trim();
    let lower = s.to_lowercase();
    // file:// 交 git clone（本地仓库源，测试与内网场景用）
    if lower.starts_with("file://") {
        return Ok(MarketSource::Git(s.to_string()));
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        if lower.split('?').next().unwrap_or("").ends_with(".json") {
            return Ok(MarketSource::JsonUrl(s.to_string()));
        }
        return Ok(MarketSource::Git(s.to_string()));
    }
    let p = Path::new(s);
    if p.exists() {
        return Ok(MarketSource::Dir(p.to_path_buf()));
    }
    // GitHub owner/repo 简写（无 scheme、一段斜杠、无路径分隔之外的字符）
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() == 2
        && !s.contains('\\')
        && parts.iter().all(|seg| !seg.is_empty() && !seg.contains(':') && !seg.contains(' '))
    {
        return Ok(MarketSource::Git(format!("https://github.com/{}.git", s)));
    }
    bail!("无法识别的市场来源：{:?}（支持 GitHub owner/repo、git URL、marketplace.json URL、本地目录）", source);
}

/// CC-Box 市场浏览缓存根目录（~/.cc-box/cache/markets/）
pub(crate) fn market_browse_cache_dir() -> Result<PathBuf> {
    let dir = get_gui_config_dir()?.join("cache").join("markets");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// 市场浏览缓存路径单点。双缓存形态（raw json 文件 = 主形态 / clone 目录 =
/// 旧形态回退）加 tmp/old 中间态此前散落 ~12 处 `format!("src-{}…")` 拼接，
/// 「json tmp 不带 pid」「clone 换入忘清 json」一类一致性遗漏的直接温床——
/// 所有读写/清理/检查只经此处取名。
struct MarketCachePaths {
    /// raw 直拉的清单缓存（json 文件，主形态）
    json: PathBuf,
    /// 完整 clone 目录（旧形态/回退）
    dir: PathBuf,
}

impl MarketCachePaths {
    fn for_url(url: &str) -> Result<Self> {
        let root = market_browse_cache_dir()?;
        let h = short_hash(url);
        Ok(Self {
            json: root.join(format!("src-{}.json", h)),
            dir: root.join(format!("src-{}", h)),
        })
    }

    /// 进程间唯一的 tmp（clone 换入路径的 tmp 带 pid 是既有约定，json 同样需要：
    /// 多实例并发写同一 tmp 在 Windows 下 rename 会因句柄占用失败或串内容）
    fn tmp_json(&self) -> PathBuf {
        self.json.with_extension(format!("{}.tmp", std::process::id()))
    }

    fn tmp_dir(&self) -> PathBuf {
        self.dir.with_extension(format!("{}.tmp", std::process::id()))
    }

    fn old_dir(&self) -> PathBuf {
        self.dir.with_extension(format!("{}.old", std::process::id()))
    }

    /// json 形态原子写（pid 唯一 tmp；失败顺手清理残留）。
    /// 写入前校验是合法 JSON：直连被运营商劫持/captive portal 返回 200+HTML
    /// 时若入缓存，市场会长期 loadError 且更新检查把同一份 HTML 反复判为
    /// 「有更新」循环刷新
    fn write_json(&self, text: &str) -> Result<()> {
        serde_json::from_str::<serde_json::Value>(text)
            .with_context(|| format!("清单不是合法 JSON（可能被劫持页污染）：{}", text.chars().take(80).collect::<String>()))?;
        let tmp = self.tmp_json();
        let res = (|| {
            fs::write(&tmp, text).with_context(|| format!("Failed to write {}", tmp.display()))?;
            fs::rename(&tmp, &self.json).with_context(|| "Failed to rename tmp to json cache")?;
            Ok(())
        })();
        if res.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        res
    }

    /// 清理全部形态（含 tmp/old 残留）
    fn clean_all(&self) {
        for p in [&self.json, &self.tmp_json(), &self.dir, &self.tmp_dir(), &self.old_dir()] {
            let _ = fs::remove_file(p);
            let _ = fs::remove_dir_all(p);
        }
    }
}

/// git URL 的 raw marketplace.json 直拉：逐候选 URL 取第一个命中。
/// None = 全部失败（调用方回退 clone）。浏览只需要清单（安装由 Claude CLI
/// 克隆仓库），几百 ms 的 raw 直拉替代数秒的 `git clone --depth 1`
fn fetch_raw_marketplace_json(url: &str) -> Option<String> {
    marketplace_raw_urls(url)
        .into_iter()
        .find_map(|u| http_get_market_json(&u).ok())
}

/// 未注册市场的浏览本地副本路径（目录 = git 克隆；文件 = 下载的 marketplace.json）
pub(crate) fn market_browse_local_copy(source: &str) -> Result<MarketSource> {
    market_browse_local_copy_with(source, &fetch_raw_marketplace_json)
}

/// 可注入 raw 拉取函数的版本（测试传 fake，不依赖真网络）
pub(crate) fn market_browse_local_copy_with(
    source: &str,
    raw_fetch: &dyn Fn(&str) -> Option<String>,
) -> Result<MarketSource> {
    match classify_market_source(source)? {
        MarketSource::Dir(p) => Ok(MarketSource::Dir(p)),
        MarketSource::JsonUrl(url) => {
            let paths = MarketCachePaths::for_url(&url)?;
            if paths.json.is_file() {
                return Ok(MarketSource::Dir(paths.json));
            }
            let text = http_get_market_json(&url)?;
            paths.write_json(&text)?;
            Ok(MarketSource::Dir(paths.json))
        }
        MarketSource::Git(url) => {
            let paths = MarketCachePaths::for_url(&url)?;
            // raw json 缓存（主形态）命中优先
            if paths.json.is_file() {
                return Ok(MarketSource::Dir(paths.json));
            }
            // 旧形态目录缓存（完整 clone）命中仍可用，自然过渡
            if paths.dir.join(".claude-plugin").join("marketplace.json").is_file() {
                return Ok(MarketSource::Dir(paths.dir));
            }
            // raw 直拉清单（KB 级）：无缓存时的主路径
            if let Some(text) = raw_fetch(&url) {
                paths.write_json(&text)?;
                return Ok(MarketSource::Dir(paths.json));
            }
            // raw 全失败（私有仓库/非标准主机）→ 回退 clone。
            // 跨进程锁：多窗口/后台预检查并发冷拉同一市场会互删半成品 clone
            // （冷路径此前完全无锁）。拿不到锁时先复核缓存（对方可能刚写完），
            // 仍无才降级直拉（与刷新锁超时的宽容语义一致）
            let _xproc = acquire_market_refresh_lock(&url);
            if _xproc.is_none() {
                if paths.json.is_file()
                    || paths.dir.join(".claude-plugin").join("marketplace.json").is_file()
                {
                    if paths.json.is_file() {
                        return Ok(MarketSource::Dir(paths.json));
                    }
                    return Ok(MarketSource::Dir(paths.dir));
                }
                log::warn!("[PluginMarket] cold browse lock timeout, cloning anyway: {}", url);
            }
            // 半途失败（网络中断等）会留下无 marketplace.json 的非空残留目录，
            // git 拒绝克隆到非空目录且每次重试都撞同一目录（添加市场被锁死）。
            // 到这里缓存必不完整，直接清掉重克隆
            let _ = fs::remove_dir_all(&paths.dir);
            clone_market_repo(&url, &paths.dir)?;
            Ok(MarketSource::Dir(paths.dir))
        }
    }
}

/// 市场缓存刷新串行化（进程内）：手动刷新与后台自动检查可能同时重拉同一市场，
/// 不互斥会争抢同一 tmp/目标目录（clone 到非空目录报错 / rename 竞争）
static MARKET_REFRESH_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 市场缓存刷新跨进程互斥（进程间）：多 GUI 实例共享 ~/.cc-box 浏览缓存，
/// 启动预检查可能同时触发。锁文件集中 ~/.cc-box/locks/（不污染缓存目录），
/// OS advisory 锁进程崩溃自动释放。最多等 3s（另一实例的刷新通常秒级完成，
/// 手动刷新用户等一等比直接报错体验好），仍拿不到才让调用方报错。
fn acquire_market_refresh_lock(url: &str) -> Option<crate::file_lock::FileLock> {
    let dir = get_gui_config_dir().ok()?.join("locks");
    let _ = fs::create_dir_all(&dir);
    let path = dir.join(format!("market-refresh-{}.lock", short_hash(url)));
    for _ in 0..40 {
        if let Ok(lock) = crate::file_lock::FileLock::try_exclusive(&path) {
            return Some(lock);
        }
        std::thread::sleep(std::time::Duration::from_millis(75));
    }
    log::warn!("[PluginMarket] cross-process refresh lock timeout: {}", url);
    None
}

/// 强制刷新浏览缓存。锁统一在入口持有（进程内 MARKET_REFRESH_LOCK + 跨进程
/// 文件锁）：raw 写 json、clone 换入目录、JsonUrl 直拉写缓存都在互斥下进行，
/// 多实例共享 ~/.cc-box 缓存时不互斥会争抢同一 tmp/目标（Windows 下 rename
/// 因句柄占用失败或串内容）。git 源优先 raw 直拉（KB 级），失败再 clone 换入
/// （避免 remove 与 clone 完成之间的窗口期读到半成品/缺失清单）。
fn refresh_market_browse_copy(source: &str) -> Result<MarketSource> {
    let kind = classify_market_source(source)?;
    if matches!(kind, MarketSource::Dir(_)) {
        return Ok(kind);
    }
    let url = match &kind {
        MarketSource::JsonUrl(u) | MarketSource::Git(u) => u.clone(),
        MarketSource::Dir(_) => unreachable!(),
    };
    let _guard = MARKET_REFRESH_LOCK.lock();
    // 跨进程互斥：另一实例正在刷新同一市场时等它完成（结果等价），
    // 3s 仍拿不到锁才报错（锁文件不可用或对方刷新异常缓慢）
    let _xproc = acquire_market_refresh_lock(&url)
        .context("获取市场刷新锁失败（另一实例可能正在刷新，请稍后重试）")?;
    let paths = MarketCachePaths::for_url(&url)?;
    match kind {
        MarketSource::Dir(_) => unreachable!(),
        MarketSource::JsonUrl(_) => {
            let text = http_get_market_json(&url)?;
            paths.write_json(&text)?;
            Ok(MarketSource::Dir(paths.json))
        }
        MarketSource::Git(_) => {
            // 优先 raw 直拉（KB 级）更新 json 缓存
            if let Some(text) = fetch_raw_marketplace_json(&url) {
                paths.write_json(&text)?;
                // 清掉可能并存的旧目录缓存，浏览统一走 json 形态
                // （跨进程锁内执行，不会误删他实例正在换入的 clone）
                let _ = fs::remove_dir_all(&paths.dir);
                return Ok(MarketSource::Dir(paths.json));
            }
            // raw 全失败 → clone 换入。旧 raw json 缓存一并清掉
            // （local_copy 读它优先于目录，残留会让刷新结果不可见）
            let _ = fs::remove_file(&paths.json);
            let tmp = paths.tmp_dir();
            let old = paths.old_dir();
            let _ = fs::remove_dir_all(&tmp);
            let _ = fs::remove_dir_all(&old);
            // 换入三步：旧目录 rename 到 .old（比直接 remove 可回滚）→
            // tmp rename 入位 → 删 .old；第二步失败则把 .old rename 回去，
            // 保证任意时刻磁盘上都有一份完整缓存（宁可中止也不毁旧缓存）
            let refresh = (|| -> Result<()> {
                clone_market_repo(&url, &tmp)
                    .with_context(|| format!("刷新市场缓存失败: {}", url))?;
                let swap = (|| -> Result<()> {
                    if paths.dir.exists() {
                        fs::rename(&paths.dir, &old).context("旧缓存目录暂存失败")?;
                    }
                    match fs::rename(&tmp, &paths.dir) {
                        Ok(()) => {
                            let _ = fs::remove_dir_all(&old);
                            Ok(())
                        }
                        Err(e) => {
                            // 回滚：旧目录归位后再报错，缓存保持可用
                            if old.exists() {
                                let _ = fs::rename(&old, &paths.dir);
                            }
                            Err(anyhow::Error::new(e).context("市场缓存目录换入失败"))
                        }
                    }
                })();
                if swap.is_err() {
                    let _ = fs::remove_dir_all(&tmp);
                }
                swap
            })();
            refresh?;
            Ok(MarketSource::Dir(paths.dir))
        }
    }
}

// ==================== 市场清单轻量版本检查（应用启动时预检查，异步） ====================

const MARKET_MANIFEST_REL_PATH: &str = ".claude-plugin/marketplace.json";

/// git URL → raw marketplace.json 候选 URL 列表（按主机推导专用路径，
/// 未知主机尝试通用 /raw/ 路径；获取不到版本文件即退化——不自动检查，靠手动刷新）。
/// 仅支持 `https://host/owner/repo` 形态（classify 已把 GitHub 简写展开为 https）。
pub(crate) fn marketplace_raw_urls(url: &str) -> Vec<String> {
    // 归一化：去查询串（?…）、尾斜杠、.git 后缀
    let u = url
        .trim()
        .split('?')
        .next()
        .unwrap_or("")
        .trim_end_matches('/')
        .trim_end_matches(".git");
    let Some(rest) = u.strip_prefix("https://") else {
        return Vec::new();
    };
    let Some((host, rest)) = rest.split_once('/') else {
        return Vec::new();
    };
    let Some((owner, repo)) = rest.split_once('/') else {
        return Vec::new();
    };
    // repo 段之后不允许再有路径（子目录部署的仓库无法推导 raw 路径，退化）
    if repo.is_empty() || owner.is_empty() || repo.contains('/') || host.is_empty() {
        return Vec::new();
    }
    let (host, owner, repo) = (host.to_string(), owner.to_string(), repo.to_string());
    match host.as_str() {
        "github.com" => vec![format!(
            "https://raw.githubusercontent.com/{}/{}/HEAD/{}",
            owner, repo, MARKET_MANIFEST_REL_PATH
        )],
        "gitee.com" => vec![
            format!("https://gitee.com/{}/{}/raw/master/{}", owner, repo, MARKET_MANIFEST_REL_PATH),
            format!("https://gitee.com/{}/{}/raw/main/{}", owner, repo, MARKET_MANIFEST_REL_PATH),
        ],
        "gitlab.com" => vec![format!(
            "https://gitlab.com/{}/{}/-/raw/HEAD/{}",
            owner, repo, MARKET_MANIFEST_REL_PATH
        )],
        // 自建托管（gitea/gitlab 等）多数提供 /raw/<branch>/；
        // 不存在则 GET 失败，静默退化
        _ => vec![
            format!("https://{}/{}/{}/raw/master/{}", host, owner, repo, MARKET_MANIFEST_REL_PATH),
            format!("https://{}/{}/{}/raw/main/{}", host, owner, repo, MARKET_MANIFEST_REL_PATH),
        ],
    }
}

/// 两份 marketplace.json 是否语义不同（JSON 解析成功按值比较，容空白/键序差异；
/// 解析失败退化为原文 trim 比较）
pub(crate) fn market_manifest_changed(local: &str, remote: &str) -> bool {
    match (
        serde_json::from_str::<serde_json::Value>(local),
        serde_json::from_str::<serde_json::Value>(remote),
    ) {
        (Ok(a), Ok(b)) => a != b,
        _ => local.trim() != remote.trim(),
    }
}

/// 检查某未注册市场的浏览副本是否过期：只拉 raw marketplace.json（KB 级），
/// 与本地缓存语义比较；无缓存/来源不可推导/版本文件拉取失败均返回 false（退化）。
fn check_market_browse_update(source: &str) -> bool {
    check_market_browse_update_with(source, &|u| http_get_market_json(u).ok())
}

/// 可注入拉取函数的版本（测试传 fake，不依赖真网络）
pub(crate) fn check_market_browse_update_with(
    source: &str,
    fetch: &dyn Fn(&str) -> Option<String>,
) -> bool {
    let (candidates, cache_path) = match classify_market_source(source) {
        Ok(MarketSource::Dir(_)) => return false, // 本地目录实时读，无需检查
        Ok(MarketSource::JsonUrl(url)) => {
            let cache = MarketCachePaths::for_url(&url).ok().map(|p| p.json);
            (vec![url], cache)
        }
        Ok(MarketSource::Git(url)) => {
            // 本地缓存主形态是 raw 直拉的 json 文件；旧 clone 目录形态回退兼容
            // （读错形态会让 is_file() 不命中、更新检查永远静默返回 false）
            let cache = MarketCachePaths::for_url(&url).ok().and_then(|p| {
                if p.json.is_file() {
                    Some(p.json)
                } else {
                    let manifest = p.dir.join(MARKET_MANIFEST_REL_PATH);
                    manifest.is_file().then_some(manifest)
                }
            });
            (marketplace_raw_urls(&url), cache)
        }
        Err(_) => return false,
    };
    // 本地无缓存说明尚未成功添加，交给首次浏览/手动刷新路径
    let Some(cache_path) = cache_path.filter(|p| p.is_file()) else {
        return false;
    };
    let Ok(local) = fs::read_to_string(&cache_path) else {
        return false;
    };
    for url in &candidates {
        if let Some(remote) = fetch(url) {
            return market_manifest_changed(&local, &remote);
        }
    }
    false
}

/// 收集需要版本检查的市场（name, source）：CC-Box 列表中的未注册市场
/// （含内置 ccbox-market；已注册的归 Claude 管理更新，不检查）。
/// 不走插件目录扫描（重），只读 config + known_marketplaces.json + 推荐清单。
fn collect_unregistered_markets() -> Vec<(String, String)> {
    let custom = get_app_config()
        .map(|c| c.custom_markets.unwrap_or_default())
        .unwrap_or_default();
    let presets = get_market_presets().unwrap_or_default();
    with_builtin_market(&custom, &presets)
        .into_iter()
        .filter(|m| !market_registered(&m.name).unwrap_or(false))
        .map(|m| (m.name, m.source))
        .collect()
}

/// 应用启动时的市场清单预检查（lib.rs 异步初始化阶段调用）：
/// 后台线程逐个未注册市场只拉 raw marketplace.json（KB 级）与本地缓存做
/// 语义比较，检测到更新才重拉浏览缓存、失效列表缓存，并广播
/// `market-updated {id: 市场名}`（前端市场面板可见时自动重拉列表）。
/// 用户打开面板即可见最新条目，面板本身读缓存零阻塞。
/// 市场收集也放线程内（get_market_presets 冷启动含 5s 网络，不能占
/// async worker 或推迟同任务后续启动步骤）；单线程顺序执行（进程内无
/// 并发触发点）；多实例刷新冲突由 refresh 内跨进程文件锁让位兜底。
/// 注：刷新完成只广播 market-updated、不做跨实例 state-changed——其他
/// 实例的 60s 列表缓存靠 TTL 自然收敛（影响有界，刻意取舍）。
pub fn startup_market_version_check() {
    std::thread::spawn(|| {
        for (name, source) in collect_unregistered_markets() {
            if !check_market_browse_update(&source) {
                continue;
            }
            log::info!("[PluginMarket] marketplace manifest updated, refreshing: {}", name);
            match refresh_market_browse_copy(&source) {
                Ok(_) => {
                    invalidate_plugin_market_cache();
                    crate::remote_state::emit_event(
                        crate::events::names::MARKET_UPDATED,
                        &name,
                        "",
                    );
                }
                Err(e) => log::warn!("[PluginMarket] refresh after update failed: {}", e),
            }
        }
    });
}



/// 清理某来源的浏览缓存
fn clean_market_browse_copy(source: &str) {
    let Ok(kind) = classify_market_source(source) else { return };
    let url = match kind {
        MarketSource::Dir(_) => return,
        MarketSource::JsonUrl(url) | MarketSource::Git(url) => url,
    };
    if let Ok(paths) = MarketCachePaths::for_url(&url) {
        // JsonUrl 与 Git 的缓存名同构（按来源 URL hash），json+dir 全形态清理
        paths.clean_all();
    }
}

/// 稳定短 hash（缓存目录名，非安全用途）
pub(crate) fn short_hash(s: &str) -> String {
    // FNV-1a 64bit
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", h)
}

/// HTTP 拉取 marketplace.json（选路见 `crate::net`，与 MCP 详情同一套）
fn http_get_market_json(url: &str) -> Result<String> {
    let resp = crate::net::global()
        .send_blocking(url, |client| client.get(url).timeout(std::time::Duration::from_secs(20)))
        .with_context(|| format!("请求失败: {}", url))?;
    let status = resp.status();
    let text = resp.text().with_context(|| "读取响应失败")?;
    if !status.is_success() {
        bail!("HTTP {} for {}", status, url);
    }
    Ok(text)
}

/// git clone --depth 1（120s 超时树杀，与 plugin CLI 同一超时策略）。
/// 构造统一走 platform::new_command（Windows CREATE_NO_WINDOW——裸 Command
/// spawn 控制台程序会弹 cmd 黑窗）
fn clone_market_repo(url: &str, dir: &Path) -> Result<()> {
    let mut cmd = crate::platform::new_command("git");
    cmd.arg("clone").arg("--depth").arg("1").arg(url).arg(dir);
    run_command_with_timeout(&mut cmd, std::time::Duration::from_secs(120))
        .with_context(|| format!("git clone 失败: {}（GitHub 源可能需要代理）", url))?;
    Ok(())
}

/// get_plugin_marketplaces 的可注入版本（测试：base_dir + installed 表 + 自定义市场 + 推荐清单）。
/// project_view：当前项目路径（installed 徽标按 Plugins 面板同视角判定）
pub(crate) fn get_plugin_marketplaces_in(
    base_dir: &Path,
    installed: &std::collections::HashMap<String, Vec<InstalledLite>>,
    custom_markets: &[CustomMarket],
    presets: &[MarketPreset],
    project_view: &str,
) -> Result<Vec<MarketplaceInfo>> {
    // 热度：Claude 自己维护的插件目录缓存（unique_installs，键为 name@marketplace）
    let installs = load_plugin_installs(base_dir);

    let mut result: Vec<MarketplaceInfo> = Vec::new();

    // 1. Claude 已注册市场
    let file = base_dir.join("plugins").join("known_marketplaces.json");
    if let Ok(content) = fs::read_to_string(&file) {
        let data: serde_json::Value =
            serde_json::from_str(&content).context("Failed to parse known_marketplaces.json")?;
        if let Some(map) = data.as_object() {
            let mut names: Vec<&String> = map.keys().collect();
            names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
            for name in names {
                let entry = &map[name.as_str()];
                let install_location = entry
                    .get("installLocation")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let mut info = MarketplaceInfo {
                    name: name.clone(),
                    install_location: install_location.clone(),
                    last_updated: entry
                        .get("lastUpdated")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    plugins: Vec::new(),
                    load_error: None,
                    origin: "registered".to_string(),
                    registered: true,
                    source: None,
                    description: None,
                    pinned: false,
                    order: None,
                    icon: None,
                };

                match read_marketplace_json(Path::new(&install_location)) {
                    Ok(mp) => {
                        info.plugins = parse_marketplace_plugins(
                            &mp,
                            name,
                            Some(Path::new(&install_location)),
                            base_dir,
                            installed,
                            &installs,
                            project_view,
                        );
                    }
                    Err(e) => {
                        info.load_error = Some(e.to_string());
                    }
                }
                result.push(info);
            }
        }
    }

    // 2. 用户添加市场：已注册的合并（origin=user + source），未注册的走浏览缓存
    let mut customs: Vec<&CustomMarket> = custom_markets.iter().collect();
    customs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    for custom in customs {
        if let Some(existing) = result
            .iter_mut()
            .find(|m| m.name.to_lowercase() == custom.name.to_lowercase())
        {
            existing.origin = "user".to_string();
            existing.source = Some(custom.source.clone());
            continue;
        }
        let mut info = MarketplaceInfo {
            name: custom.name.clone(),
            install_location: custom.source.clone(),
            last_updated: None,
            plugins: Vec::new(),
            load_error: None,
            origin: "user".to_string(),
            registered: false,
            source: Some(custom.source.clone()),
            description: None,
            pinned: false,
            order: None,
            icon: None,
        };
        match market_browse_local_copy(&custom.source) {
            Ok(MarketSource::Dir(root)) => {
                let mtime = fs::metadata(&root)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .and_then(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0))
                    .map(|dt| dt.to_rfc3339());
                info.last_updated = mtime.filter(|s| !s.is_empty());
                match read_marketplace_json(&root) {
                    Ok(mp) => {
                        // json 文件缓存没有插件源码目录（相对 source 不探测，防按 CWD 误扫）
                        let has_repo = root.is_dir()
                            && root
                                .extension()
                                .map(|e| e != "json")
                                .unwrap_or(true);
                        info.plugins = parse_marketplace_plugins(
                            &mp,
                            &custom.name,
                            if has_repo { Some(&root) } else { None },
                            base_dir,
                            installed,
                            &installs,
                            project_view,
                        );
                    }
                    Err(e) => info.load_error = Some(e.to_string()),
                }
            }
            Ok(_) => unreachable!("market_browse_local_copy 只返回 Dir"),
            Err(e) => info.load_error = Some(e.to_string()),
        }
        result.push(info);
    }

    // 3. 推荐市场（OSS 清单）：过滤已添加/已注册的，只列元数据（添加前不拉取）
    for preset in presets {
        let exists = result
            .iter()
            .any(|m| m.name.to_lowercase() == preset.name.to_lowercase());
        if exists {
            continue;
        }
        result.push(MarketplaceInfo {
            name: preset.name.clone(),
            install_location: String::new(),
            last_updated: None,
            plugins: Vec::new(),
            load_error: None,
            origin: "preset".to_string(),
            registered: false,
            source: Some(preset.source.clone()),
            description: preset.description.clone(),
            pinned: preset.pinned,
            order: preset.order,
            icon: preset.icon.clone(),
        });
    }

    // 排序：精选置顶 → order 升序 → 名称
    result.sort_by(|a, b| {
        b.pinned
            .cmp(&a.pinned)
            .then_with(|| a.order.unwrap_or(i64::MAX).cmp(&b.order.unwrap_or(i64::MAX)))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(result)
}

/// 解析市场插件条目列表（注册市场与浏览缓存共用）。
/// project_view：当前项目路径——installed/enabled 徽标与 Plugins 面板共用
/// plugin_matches_project_view 判定（同一视角，来源一致）
#[allow(clippy::too_many_arguments)]
fn parse_marketplace_plugins(
    mp: &serde_json::Value,
    market_name: &str,
    market_dir: Option<&Path>,
    base_dir: &Path,
    installed: &std::collections::HashMap<String, Vec<InstalledLite>>,
    installs: &HashMap<String, u64>,
    project_view: &str,
) -> Vec<MarketplacePluginEntry> {
    let mut plugins = Vec::new();
    if let Some(list) = mp.get("plugins").and_then(|v| v.as_array()) {
        for p in list {
            let Some(pname) = p.get("name").and_then(|n| n.as_str()) else {
                continue;
            };
            let full_id = format!("{}@{}", pname, market_name);
            let installed_list = installed.get(&full_id);
            let installations: Vec<PluginInstallationEntry> = installed_list
                .map(|list| {
                    list.iter()
                        .map(|i| PluginInstallationEntry {
                            scope: i.scope.clone(),
                            enabled: i.enabled,
                            project_path: i.project_path.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            // 与 Plugins 面板同一视角的匹配安装（徽标/版本/更新判定/卸载命令依据）。
            // 多份同时命中时显式优先项目份（project > local > user）——CLI 输出
            // 顺序不受控，不能依赖 find 顺序；项目份对准「当前项目视角」最精确
            let matched = installed_list.and_then(|list| {
                list.iter()
                    .find(|i| {
                        i.scope == "project"
                            && plugin_matches_project_view(
                                i.scope.as_str(),
                                i.project_path.as_deref(),
                                project_view,
                            )
                    })
                    .or_else(|| {
                        list.iter().find(|i| {
                            i.scope == "local"
                                && plugin_matches_project_view(
                                    i.scope.as_str(),
                                    i.project_path.as_deref(),
                                    project_view,
                                )
                        })
                    })
                    .or_else(|| {
                        list.iter().find(|i| {
                            plugin_matches_project_view(
                                i.scope.as_str(),
                                i.project_path.as_deref(),
                                project_view,
                            )
                        })
                    })
            });
            let enabled = matched.map(|i| i.enabled);
            let matched_scope = matched.map(|i| i.scope.clone());
            let matched_project_path = matched.and_then(|i| i.project_path.clone());
            // 市场版本：清单条目与插件源码 plugin.json 双源取新——作者发版常只改
            // 插件自身 plugin.json、清单 version 漏同步，市场会一直显示旧版
            // （用户实测 paper-tool 已装 2.8.0 而市场显示 2.7.0）。正规市场两侧
            // 一致不受影响；任一缺失回落另一侧
            let plugin_dir =
                resolve_plugin_dir(market_dir, market_name, p, pname, base_dir);
            let entry_version = p
                .get("version")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let plugin_json_version = plugin_dir
                .as_deref()
                .and_then(read_plugin_json)
                .and_then(|j| {
                    j.get("version").and_then(|v| v.as_str()).map(str::to_string)
                });
            let market_version = match (entry_version, plugin_json_version) {
                (Some(e), Some(pj)) if !e.is_empty() && !pj.is_empty() => {
                    Some(if market_version_newer(&pj, &e) { pj } else { e })
                }
                (e, pj) => e.or(pj).filter(|s| !s.is_empty()),
            };
            let installed_version = matched.and_then(|i| i.version.clone());
            // 更新判定：两侧版本都已知才比较（缺失任一侧 = 无法判定，不下结论）
            let update_available = match (market_version.as_deref(), installed_version.as_deref()) {
                (Some(m), Some(i)) if !m.is_empty() && !i.is_empty() => {
                    Some(market_version_newer(m, i))
                }
                _ => None,
            };
            plugins.push(MarketplacePluginEntry {
                name: pname.to_string(),
                description: p
                    .get("description")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                version: market_version,
                // 分类：官方字段 category 优先，缺失时用精选扩展 ccbox.category
                category: p
                    .get("category")
                    .and_then(|v| v.as_str())
                    .or_else(|| {
                        p.get("ccbox")
                            .and_then(|c| c.get("category"))
                            .and_then(|v| v.as_str())
                    })
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
                tags: p
                    .get("tags")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|t| t.as_str())
                            .map(|t| t.to_string())
                            .collect()
                    })
                    .unwrap_or_default(),
                components: parse_components(p, plugin_dir.as_deref()),
                installs: installs.get(&full_id).copied(),
                pinned: p
                    .get("ccbox")
                    .and_then(|c| c.get("pinned"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                order: p
                    .get("ccbox")
                    .and_then(|c| c.get("order"))
                    .and_then(|v| v.as_i64()),
                icon: p
                    .get("ccbox")
                    .and_then(|c| c.get("icon"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
                installed: enabled.is_some(),
                enabled,
                installed_version,
                update_available,
                matched_scope,
                matched_project_path,
                installations,
            });
        }
    }
    // 顺序：已安装置顶（无论精选/热度）→ 精选置顶 → 精选 order 升序 → 安装量降序 → 名称；
    // 与 enabled 解耦（开关不改变顺序）
    plugins.sort_by(|a, b| {
        b.installed
            .cmp(&a.installed)
            .then_with(|| b.pinned.cmp(&a.pinned))
            .then_with(|| a.order.unwrap_or(i64::MAX).cmp(&b.order.unwrap_or(i64::MAX)))
            .then_with(|| b.installs.unwrap_or(0).cmp(&a.installs.unwrap_or(0)))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    plugins
}

/// 读取市场清单：installLocation 为目录 → `<dir>/.claude-plugin/marketplace.json`；
/// 直接指向 .json 文件（file 源市场）→ 本身。
fn read_marketplace_json(install_location: &Path) -> Result<serde_json::Value> {
    if install_location.extension().map(|e| e == "json").unwrap_or(false) {
        let content = fs::read_to_string(install_location)
            .with_context(|| format!("Failed to read {}", install_location.display()))?;
        return serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse {}", install_location.display()));
    }
    let path = install_location
        .join(".claude-plugin")
        .join("marketplace.json");
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse {}", path.display()))
}

/// plugins list --json 的轻量解析（id/enabled/version/scope，容忍字段缺失）
#[derive(serde::Deserialize)]
struct CliPluginLite {
    id: String,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    scope: String,
    #[serde(rename = "projectPath", default)]
    project_path: Option<String>,
}

// ---------- 推荐市场（OSS data/plugin-markets.json，与客户端版本解耦、可热更新） ----------
//
// 不把推荐源写死在代码里：启动/打开市场面板时从 OSS 拉取，磁盘缓存供离线兜底。
// OSS 直连（no_proxy，与 installer 一致），data/ 目录独立于官网与更新通道。

/// 推荐市场数据地址（OSS 默认域名；公网自定义域名同路径亦可）
const MARKET_PRESETS_URL: &str = "https://cc-box.oss-cn-beijing.aliyuncs.com/data/plugin-markets.json";
const PRESET_FETCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
const PRESET_TTL: std::time::Duration = std::time::Duration::from_secs(6 * 60 * 60);

static PRESET_MEM_CACHE: Mutex<Option<(std::time::Instant, Vec<MarketPreset>)>> = Mutex::new(None);

/// 推荐市场条目（下发给前端「推荐市场」分组）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketPreset {
    pub name: String,
    /// marketplace add 的来源：GitHub owner/repo、marketplace.json URL 或本地目录
    pub source: String,
    #[serde(default)]
    pub description: Option<String>,
    /// 置顶推荐（排在推荐列表最前）
    #[serde(default)]
    pub pinned: bool,
    /// 推荐排序（升序；与 pinned 一起决定顺序）
    #[serde(default)]
    pub order: Option<i64>,
    /// 市场图标（emoji / 短文本 / http(s) 图片 URL）
    #[serde(default)]
    pub icon: Option<String>,
    /// 市场分类（如「官方」「精选」），前端展示用
    #[serde(default)]
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MarketPresetFile {
    #[serde(default)]
    markets: Vec<MarketPreset>,
}

/// 解析推荐市场文件：丢弃空名/空来源，按名称（不区分大小写）去重
pub(crate) fn parse_market_presets(json: &str) -> Result<Vec<MarketPreset>> {
    let file: MarketPresetFile = serde_json::from_str(json).context("Failed to parse plugin markets")?;
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for m in file.markets {
        let name = m.name.trim().to_string();
        let source = m.source.trim().to_string();
        if name.is_empty() || source.is_empty() {
            continue;
        }
        if !seen.insert(name.to_lowercase()) {
            continue;
        }
        out.push(MarketPreset {
            name,
            source,
            description: m
                .description
                .map(|d| d.trim().to_string())
                .filter(|d| !d.is_empty()),
            pinned: m.pinned,
            order: m.order,
            icon: m.icon.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
            category: m
                .category
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
        });
    }
    Ok(out)
}

fn preset_cache_file() -> Option<PathBuf> {
    get_gui_config_dir()
        .ok()
        .map(|d| d.join("cache").join("plugin-markets.json"))
}

fn fetch_and_cache_presets() -> Result<Vec<MarketPreset>> {
    let resp = crate::net::global()
        .send_blocking(MARKET_PRESETS_URL, |client| client.get(MARKET_PRESETS_URL).timeout(PRESET_FETCH_TIMEOUT))
        .context("Failed to fetch plugin markets")?;
    if !resp.status().is_success() {
        bail!("plugin markets returned HTTP {}", resp.status());
    }
    let text = resp.text().context("Failed to read plugin markets body")?;
    let presets = parse_market_presets(&text)?;
    if let Some(path) = preset_cache_file() {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        // 缓存失败不影响本次结果
        let _ = fs::write(&path, &text);
    }
    Ok(presets)
}

/// 推荐市场：内存缓存 → OSS 拉取 → 磁盘缓存（离线兜底）→ 空列表。
/// 返回空列表表示「当前拿不到推荐源」，前端只是不显示推荐分组，不报错。
pub fn get_market_presets() -> Result<Vec<MarketPreset>> {
    if let Ok(guard) = PRESET_MEM_CACHE.lock() {
        if let Some((at, data)) = guard.as_ref() {
            if at.elapsed() < PRESET_TTL {
                return Ok(data.clone());
            }
        }
    }

    match fetch_and_cache_presets() {
        Ok(list) => {
            if let Ok(mut guard) = PRESET_MEM_CACHE.lock() {
                *guard = Some((std::time::Instant::now(), list.clone()));
            }
            Ok(list)
        }
        Err(e) => {
            // {:#} 才打印 anyhow 的完整错误链（reqwest 的真实原因在最内层）
            log::warn!("[Market] fetch presets failed: {:#}", e);
            // **失败结果不进内存缓存**：启动瞬间一次网络抖动会让市场列表
            // 空 6 小时。回退磁盘缓存只为本次展示，下次调用重新尝试网络。
            Ok(preset_cache_file()
                .and_then(|p| fs::read_to_string(p).ok())
                .and_then(|s| parse_market_presets(&s).ok())
                .unwrap_or_default())
        }
    }
}

pub(crate) fn validate_marketplace_source(source: &str) -> Result<String> {
    let s = source.trim();
    // 单引号一并拒绝：市场 PTY 命令经 bash/PowerShell 单引号包装执行，
    // 让带引号的来源在这里报可读错误，而不是漏到 shell 层
    if s.is_empty()
        || s.len() > 512
        || s.contains('\n')
        || s.contains('\r')
        || s.contains('\0')
        || s.contains('\'')
    {
        bail!("Invalid marketplace source");
    }
    Ok(s.to_string())
}

pub(crate) fn validate_plugin_ref(plugin_ref: &str) -> Result<()> {
    validate_simple_name(plugin_ref)?;
    if !plugin_ref.contains('@') {
        bail!("Plugin reference must be name@marketplace: {:?}", plugin_ref);
    }
    Ok(())
}

pub(crate) fn validate_install_scope(scope: &str) -> Result<()> {
    if !matches!(scope, "user" | "project" | "local") {
        bail!("Invalid install scope: {:?}", scope);
    }
    Ok(())
}

/// project/local 作用域必须提供项目路径作为 CLI cwd：CLI 的 local 安装
/// 记录 projectPath = 执行时 CWD，不传 cwd 会挂到 GUI 进程目录（装完在
/// 面板/市场都找不到——项目视角匹配不上）；user 作用域不需要
pub(crate) fn install_scope_cwd(scope: &str, project_path: Option<&str>) -> Result<Option<PathBuf>> {
    if matches!(scope, "project" | "local") {
        let p = project_path
            .filter(|s| !s.trim().is_empty())
            .context("project/local scope requires project_path")?;
        Ok(Some(PathBuf::from(p)))
    } else {
        Ok(None)
    }
}

/// 市场是否已注册到 Claude（known_marketplaces.json 键，大小写不敏感）
fn market_registered(name: &str) -> Result<bool> {
    let file = claude_config_dir()?.join("plugins").join("known_marketplaces.json");
    let Ok(content) = fs::read_to_string(&file) else {
        return Ok(false);
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) else {
        return Ok(false);
    };
    Ok(v
        .as_object()
        .map(|m| m.keys().any(|k| k.eq_ignore_ascii_case(name)))
        .unwrap_or(false))
}

/// 用户市场列表中按名找来源；ccbox-market 为内置条目（不在 customMarkets 时回退官方源）
fn custom_market_source(name: &str) -> Option<String> {
    if let Some(src) = get_app_config()
        .ok()
        .and_then(|c| c.custom_markets)
        .unwrap_or_default()
        .into_iter()
        .find(|m| m.name.eq_ignore_ascii_case(name))
        .map(|m| m.source)
    {
        return Some(src);
    }
    if name.eq_ignore_ascii_case(CCBOX_MARKET_NAME) {
        return Some(builtin_ccbox_market_source());
    }
    None
}

/// 内置官方市场来源：优先取 OSS 推荐清单里的当前源（可热更新），离线回退硬编码 Gitee 直连
fn builtin_ccbox_market_source() -> String {
    get_market_presets()
        .unwrap_or_default()
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(CCBOX_MARKET_NAME))
        .map(|p| p.source)
        .unwrap_or_else(|| CCBOX_MARKET_SOURCE.to_string())
}

/// 个人市场有效列表：ccbox-market 为内置精选市场，即使用户从未添加也默认在列
/// （不写回 config；来源优先用推荐清单当前值，离线回退内置源）
pub(crate) fn with_builtin_market(custom: &[CustomMarket], presets: &[MarketPreset]) -> Vec<CustomMarket> {
    if custom
        .iter()
        .any(|m| m.name.eq_ignore_ascii_case(CCBOX_MARKET_NAME))
    {
        return custom.to_vec();
    }
    let mut list = custom.to_vec();
    let source = presets
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(CCBOX_MARKET_NAME))
        .map(|p| p.source.clone())
        .unwrap_or_else(|| CCBOX_MARKET_SOURCE.to_string());
    list.push(CustomMarket {
        name: CCBOX_MARKET_NAME.to_string(),
        source,
    });
    list
}

fn set_custom_markets(list: &[CustomMarket]) -> Result<()> {
    update_app_config(serde_json::json!({ "customMarkets": list }))
}

/// 添加市场：**只入 CC-Box 列表**（可浏览），不注册 Claude。
/// 先拉取浏览副本并校验 marketplace.json，返回清单里的市场名（与 Claude 注册键一致）。
pub fn add_plugin_marketplace(source: &str) -> Result<String> {
    let src = validate_marketplace_source(source)?;
    let root = match market_browse_local_copy(&src)? {
        MarketSource::Dir(p) => p,
        _ => bail!("内部错误：浏览副本应为本地路径"),
    };
    let mp = read_marketplace_json(&root)?;
    let name = mp
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .context("marketplace.json 缺少 name 字段")?;
    // 官方精选市场名不可被外部来源抢占（同名会与置顶/不可移除守卫冲突，
    // 且懒注册会用抢占者的 source 执行 marketplace add）
    if name.eq_ignore_ascii_case(CCBOX_MARKET_NAME) {
        bail!("ccbox-market 是 CC-Box 官方精选市场名，不可被其他来源占用");
    }
    let mut list = get_app_config()?.custom_markets.unwrap_or_default();
    if list.iter().any(|m| m.name.eq_ignore_ascii_case(&name)) {
        bail!("市场 {} 已在列表中", name);
    }
    list.push(CustomMarket {
        name: name.clone(),
        source: src,
    });
    set_custom_markets(&list)?;
    invalidate_plugin_market_cache();
    log::info!("[PluginMarket] added to browse list: {} ({})", name, source);
    Ok(name)
}

/// 移除/取消注册（两个独立动作，前端两个按钮）：
/// - also_unregister=false：**移除该市场** = 仅从 CC-Box 列表删除（+清理浏览缓存），
///   不动 Claude 注册（registered-only 市场不在列表，报错）。
/// - also_unregister=true：**取消注册** = 仅 `claude plugin marketplace remove`
///   （列表条目保留，仍可浏览；未注册报错）。
/// CC-Box 官方精选市场名：不可移除/卸载
pub(crate) const CCBOX_MARKET_NAME: &str = "ccbox-market";
/// 内置官方市场兜底来源（首选 OSS 推荐清单中的当前值）
pub(crate) const CCBOX_MARKET_SOURCE: &str = "https://gitee.com/orczh/ccbox-market.git";

pub fn remove_plugin_marketplace(
    name: &str,
    also_unregister: bool,
    action_id: Option<String>,
) -> Result<()> {
    validate_simple_name(name)?;
    // ccbox-market 是 CC-Box 官方精选来源：不可移除也不可卸载
    if name.eq_ignore_ascii_case(CCBOX_MARKET_NAME) {
        bail!("ccbox-market 是 CC-Box 官方精选市场，不可移除");
    }
    if also_unregister {
        if !market_registered(name)? {
            bail!("市场 {} 未注册", name);
        }
        let ctx_opt = action_id
            .map(|id| CliStreamCtx { action_id: id, step: "market-remove".into(), quiet: false });
        let res =
            run_claude_command_ctx(&["plugin", "marketplace", "remove", name], None, ctx_opt.as_ref())
                .map(|_| ());
        // 注销影响 plugins list 视角（该市场插件随之不可用）——级联失效两份缓存
        invalidate_plugins_list_cache();
        return res;
    }
    let mut list = get_app_config()?.custom_markets.unwrap_or_default();
    let removed: Vec<CustomMarket> = list
        .iter()
        .filter(|m| m.name.eq_ignore_ascii_case(name))
        .cloned()
        .collect();
    if removed.is_empty() {
        bail!("市场 {} 不在列表中", name);
    }
    list.retain(|m| !m.name.eq_ignore_ascii_case(name));
    set_custom_markets(&list)?;
    for m in &removed {
        clean_market_browse_copy(&m.source);
    }
    invalidate_plugin_market_cache();
    Ok(())
}

/// 注册该市场（「卸载市场」的逆操作）：显式 `claude plugin marketplace add <source>`。
/// 市场须在 CC-Box 列表中（来源可查），已注册时幂等成功。
pub fn register_plugin_marketplace(name: &str, action_id: Option<String>) -> Result<()> {
    validate_simple_name(name)?;
    if market_registered(name)? {
        return Ok(());
    }
    let source = custom_market_source(name)
        .context(format!("市场 {} 不在列表中，无法获取来源", name))?;
    let ctx_opt = action_id
        .map(|id| CliStreamCtx { action_id: id, step: "register-market".into(), quiet: false });
    // 失败详情落日志：注册失败的根因（CLI spawn/git clone 报错原文）只返回前端
    // toast，日志侧此前无痕迹
    let add_res = run_claude_command_ctx(&["plugin", "marketplace", "add", &source], None, ctx_opt.as_ref());
    if let Err(e) = &add_res {
        log::warn!("[PluginMarket] register marketplace {} failed: {:?}", source, e);
    }
    add_res.with_context(|| format!("注册市场 {} 失败", name))?;
    // 注册成功后浏览切到 Claude 克隆，CC-Box 浏览缓存即刻清理
    // （失败保留缓存——下次浏览不用重新 clone）
    clean_market_browse_copy(&source);
    // 注册影响 plugins list 视角（Claude 侧新增可安装源）——级联失效两份缓存
    invalidate_plugins_list_cache();
    Ok(())
}

/// 刷新市场：已注册 → Claude `marketplace update`（git pull）；
/// 未注册（仅列表）→ 强制重拉 CC-Box 浏览缓存。
pub fn refresh_plugin_marketplace(name: &str, action_id: Option<String>) -> Result<()> {
    validate_simple_name(name)?;
    let ctx_opt = action_id
        .map(|id| CliStreamCtx { action_id: id, step: "market-update".into(), quiet: false });
    let res = if market_registered(name)? {
        run_claude_command_ctx(&["plugin", "marketplace", "update", name], None, ctx_opt.as_ref())
            .map(|_| ())
    } else if let Some(source) = custom_market_source(name) {
        refresh_market_browse_copy(&source).map(|_| ())
    } else {
        bail!("市场 {} 不存在", name);
    };
    invalidate_plugin_market_cache();
    res?;
    Ok(())
}

fn install_plugin_lifecycle(
    action: &str,
    plugin_ref: &str,
    scope: &str,
    project_path: Option<&str>,
    market_source: Option<&str>,
    ctx: Option<&CliStreamCtx>,
) -> Result<()> {
    validate_plugin_ref(plugin_ref)?;
    validate_install_scope(scope)?;
    let cwd = install_scope_cwd(scope, project_path)?;
    // 安装懒注册：市场未注册时先 add（来源 = 前端传参或用户市场列表）
    if action == "install" {
        if let Some(market) = plugin_ref.rsplit('@').next() {
            if !market_registered(market)? {
                let source = match market_source {
                    // 前端传参过校验（含单引号拒绝——PTY 命令经单引号包装执行）
                    Some(s) => Some(validate_marketplace_source(s)?),
                    None => custom_market_source(market),
                }
                .context(format!(
                    "市场 {} 未注册且无来源可自动添加；请先将该市场加入列表",
                    market
                ))?;
                // 失败详情落日志：此路径 `?` 早退不经过主命令的失败日志点
                // （曾致用户环境 add 持续失败而日志无任何痕迹）
                let add_res = run_claude_command_ctx(
                    &["plugin", "marketplace", "add", &source],
                    None,
                    ctx.map(|c| CliStreamCtx { step: "register-market".into(), quiet: false, ..c.clone() }).as_ref(),
                );
                if let Err(e) = &add_res {
                    log::warn!(
                        "[PluginMarket] auto-register marketplace {} failed: {:?}",
                        source,
                        e
                    );
                }
                add_res?;
            }
        }
    }
    let res = run_claude_command_ctx(
        &["plugin", action, plugin_ref, "-s", scope],
        cwd.as_deref(),
        ctx,
    );
    // 无论成败都失效缓存：CLI 可能已部分写入
    invalidate_plugins_list_cache();
    invalidate_plugin_market_cache();
    if let Err(e) = &res {
        // 失败详情落日志：错误字符串只返回前端 toast，排查需完整错误链（含 CLI stderr）
        log::warn!("[PluginMarket] {} {} failed: {:?}", action, plugin_ref, e);
    }
    res.with_context(|| format!("Failed to {} '{}'", action, plugin_ref))?;
    // 安装后自动启用：CLI 对 project/local 安装默认停用（enabled=false，实测
    // 「装完显示已停用」），安装意图显然是启用——追加 enable，失败仅告警
    // （已启用时幂等；旧 CLI 不支持时安装本身不受影响）
    if action == "install" {
        // CLI 已启用时报 already enabled（幂等当失败）——目标态即成功（共用宽容函数）
        let enable_res = tolerate_toggle_idempotent(
            run_claude_command_ctx(
                &["plugin", "enable", plugin_ref, "-s", scope],
                cwd.as_deref(),
                ctx.map(|c| CliStreamCtx { step: "enable".into(), quiet: true, ..c.clone() }).as_ref(),
            ),
            true,
        );
        invalidate_plugins_list_cache();
        invalidate_plugin_market_cache();
        if let Err(e) = &enable_res {
            log::warn!(
                "[PluginMarket] auto-enable {} after install failed: {:?}",
                plugin_ref,
                e
            );
        }
    }
    Ok(())
}

pub fn install_plugin(
    plugin_ref: &str,
    scope: &str,
    project_path: Option<&str>,
    market_source: Option<&str>,
    action_id: Option<String>,
) -> Result<()> {
    let ctx = action_id
        .map(|id| CliStreamCtx { action_id: id, step: "install".to_string(), quiet: false });
    install_plugin_lifecycle("install", plugin_ref, scope, project_path, market_source, ctx.as_ref())
}

pub fn uninstall_plugin(
    plugin_ref: &str,
    scope: &str,
    project_path: Option<&str>,
    action_id: Option<String>,
) -> Result<()> {
    let ctx = action_id
        .map(|id| CliStreamCtx { action_id: id, step: "uninstall".into(), quiet: false });
    install_plugin_lifecycle("uninstall", plugin_ref, scope, project_path, None, ctx.as_ref())
}

pub fn update_plugin(
    plugin_ref: &str,
    scope: &str,
    project_path: Option<&str>,
    action_id: Option<String>,
) -> Result<()> {
    let ctx = action_id
        .map(|id| CliStreamCtx { action_id: id, step: "update".into(), quiet: false });
    install_plugin_lifecycle("update", plugin_ref, scope, project_path, None, ctx.as_ref())
}

