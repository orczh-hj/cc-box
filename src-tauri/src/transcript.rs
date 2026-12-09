//! 会话 transcript 的消息块提取（手机端复制阅读器的「原文」数据源）。
//!
//! 终端 buffer 存的是屏幕帧（折行/对齐/填充空格），直接反渲染得不到准确文本；
//! transcript JSONL 里的 `message.content` 是 Claude 的原始文本，这里按消息分组
//! 返回最近的若干条。diff 不在正文里（CLI 由 Edit/Write 的入参现场渲染），
//! 所以由 `old_string` / `new_string` 合成 diff 行。

use anyhow::Result;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

/// 只读文件尾部：长会话 JSONL 可达几十 MB，最近若干条消息一定在尾部
const TAIL_BYTES: usize = 4 * 1024 * 1024;
/// 行级 LCS 的格子数上限（超出退化为整段 -/+），防超大 old/new 拖垮
const DIFF_CELL_LIMIT: usize = 4_000_000;
/// 工具块标题长度上限
const TITLE_MAX: usize = 160;
/// 形态不认识的块保留的原始 JSON 长度上限
const OTHER_MAX: usize = 2000;

/// 消息内的一个块
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptBlock {
    /// text | thinking | tools | system（CLI 写进 user 消息的内部内容）| other（形态不认识的新块）| result（仅孤儿输出）
    /// | error（API 错误文本）| interrupt（用户中断）| boundary（压缩边界）| duration（轮次耗时，text = 毫秒）| api_error
    pub kind: &'static str,
    /// 展示标题（正文块为空；tools 块为调用个数）
    pub title: String,
    /// 正文：text 为 markdown 源码
    pub text: String,
    pub lang: Option<String>,
    /// tools 块：连续的工具调用，每个带自己的输出
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<TranscriptTool>>,
    /// 解析期配对用（tool_use ↔ tool_result），不下发
    #[serde(skip)]
    pub tool_use_id: Option<String>,
    /// 调用块的工具名（解析期分组合并用，不下发）
    #[serde(skip)]
    pub name: Option<String>,
    /// 调用块的入参（解析期带到 TranscriptTool，不下发）
    #[serde(skip)]
    pub input: Option<Value>,
}

/// 一次工具调用及其输出
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptTool {
    /// 展示标题（工具名 + 目标）
    pub title: String,
    /// 工具名（原样）：前端据此生成原版的调用行与结果行文案
    pub name: String,
    /// tool（入参 JSON）| diff | code | result（孤儿输出）
    pub kind: &'static str,
    pub text: String,
    pub lang: Option<String>,
    /// 入参（Write 的 content 不重复下发，已在 text 里）
    #[serde(skip_serializing_if = "Value::is_null")]
    pub input: Value,
    /// 输出所在的 user 行带的 `toolUseResult`：只留摘要用得上的短字段
    /// （正文、补丁这类大字段不透传）；Edit / Write 更新带 `structuredPatch`
    /// 时追加 `additions` / `removals` 行数
    #[serde(skip_serializing_if = "Value::is_null")]
    pub tool_use_result: Value,
    /// 对应的工具输出
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// 输出是错误（`is_error`）
    #[serde(skip_serializing_if = "is_false")]
    pub is_error: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// 一条消息（同一 `message.id` 的块归为一组）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptMessage {
    pub id: String,
    /// user | assistant | system（不显示角色头：CLI 系统内容 / 中断 / 压缩边界 / 轮次耗时 / API 错误）| tool_result（仅孤儿工具输出，不显示角色头）
    pub role: String,
    pub blocks: Vec<TranscriptBlock>,
    /// 行上的 `timestamp`（ISO 8601，旧文件可能没有）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// 一页消息 + 更早的是否还有
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMessages {
    pub messages: Vec<TranscriptMessage>,
    /// 更早的消息是否还有（true 才会在滚到顶部时请求）
    pub has_more: bool,
}

/// 会话文件的「版本戳」：阅读器自动跟随时轮询比对，变了才重新取消息
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionFileStamp {
    pub size: u64,
    /// 修改时间（Unix 毫秒）
    pub mtime: i64,
}

/// 会话文件当前的大小与修改时间。文件不存在（或会话 id 非法）返回 None
pub fn session_file_stamp(project_path: &str, session_id: &str) -> Result<Option<SessionFileStamp>> {
    let Some(file) = find_session_file_checked(project_path, session_id) else {
        return Ok(None);
    };
    let meta = fs::metadata(file)?;
    Ok(Some(SessionFileStamp {
        size: meta.len(),
        mtime: meta
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64),
    }))
}

/// session_id 会拼进文件路径：只放行文件名安全字符（会话 id 是 UUID 或 agent-xxx）；
/// 合法时定位会话文件
fn find_session_file_checked(project_path: &str, session_id: &str) -> Option<PathBuf> {
    if session_id.is_empty() || !session_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    crate::store::find_session_file(project_path, session_id)
}

/// 读取会话最近的消息。文件不存在返回 None（调用方回退到终端快照）。
/// `before` = 某条消息的 id：返回它之前的 `limit` 条（向上翻页）。首次读取只看
/// 文件尾部（快）；翻页改读整个文件——尾部窗口起点的消息可能被截掉前半段，
/// 整文件解析才完整，且以消息 id 为锚点，期间新增的消息不会造成重复或遗漏
pub fn read_session_messages(
    project_path: &str,
    session_id: &str,
    limit: usize,
    before: Option<&str>,
) -> Result<Option<SessionMessages>> {
    let limit = clamp_limit(limit);
    let Some(file) = find_session_file_checked(project_path, session_id) else {
        return Ok(None);
    };
    let mut f = fs::File::open(&file)?;
    let size = f.metadata()?.len() as usize;
    let start = if before.is_some() { 0 } else { size.saturating_sub(TAIL_BYTES) };
    f.seek(SeekFrom::Start(start as u64))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    // 从中间切入时首行不完整，丢弃
    let text = String::from_utf8_lossy(&buf);
    let text = if start > 0 {
        text.split_once('\n').map(|(_, rest)| rest).unwrap_or("")
    } else {
        &text
    };
    // 窗口内一个换行都没有（单行超过窗口）：什么都读不到，按「不可用」处理让前端回退快照
    if text.trim().is_empty() {
        return Ok(None);
    }
    match before {
        // 首次读取：更早处还有内容 = 尾部窗口被截断，或窗口内消息多于一页
        None => {
            // 首次读取只取尾部
            let (msgs, more) = parse_messages_limited(text, limit);
            Ok(Some(SessionMessages { messages: msgs, has_more: start > 0 || more }))
        }
        Some(before) => {
            let (page, has_more) = page_before_text(text, limit, before);
            // 空页 = 锚点（前端已加载的第一条）不在文件里：前端据此判定「已到开头」
            // 并停止翻页，阅读器顶部直接显示欢迎卡片。正常翻到开头时最后一页非空，
            // 走到这里属于异常——记下锚点与文件规模供排查
            if page.is_empty() {
                log::warn!(
                    "[reader] page before anchor is empty: session={} anchor={} size={} start={}",
                    session_id,
                    before,
                    size,
                    start
                );
            }
            Ok(Some(SessionMessages { messages: page, has_more }))
        }
    }
}

/// 整个文件里，锚点 `before` 之前的 `limit` 条，以及这页之前是否还有消息。
/// 锚点按合并前的列表找：一页是从合并后的列表里切出来的，页首可能是一条工具输出
/// （调用在上一页）——单独一页时它自成一项，放回整个文件里却被并进调用所在的那条
/// 消息、不再单独存在；只在合并后的列表里找会找不到，被当成「已到开头」
/// （历史 bug：翻到页首是工具输出时加载中断并显示占位） */
pub(crate) fn page_before_text(text: &str, limit: usize, before: &str) -> (Vec<TranscriptMessage>, bool) {
    let raw = parse_messages_raw(text);
    let ids: Vec<String> = raw.iter().map(|m| m.id.clone()).collect();
    let (all, map) = merge_tools_mapped(raw);
    let end = ids
        .iter()
        .position(|id| id == before)
        .map_or(0, |r| {
            let at = map[r];
            // 锚点的内容并进了别的消息（调用在上一条）：连那条一起给出，调用不落空
            at + usize::from(at < all.len() && all[at].id != before)
        });
    let start = end.saturating_sub(limit);
    (all[start..end].to_vec(), start > 0)
}

/// 单次返回条数上限：远程端可传任意值，不设上限时配合翻页可一次取走整个文件
const LIMIT_MAX: usize = 200;

pub(crate) fn clamp_limit(limit: usize) -> usize {
    if limit == 0 {
        40
    } else {
        limit.min(LIMIT_MAX)
    }
}

/// 锚点 `before` 之前的 `limit` 条（锚点不在列表里 = 已到最前，返回空），
/// 以及这页之前是否还有消息
pub(crate) fn page_before(
    msgs: &[TranscriptMessage],
    limit: usize,
    before: &str,
) -> (Vec<TranscriptMessage>, bool) {
    let end = msgs.iter().position(|m| m.id == before).unwrap_or(0);
    let start = end.saturating_sub(limit);
    (msgs[start..end].to_vec(), start > 0)
}

pub(crate) fn messages_before(msgs: &[TranscriptMessage], limit: usize, before: &str) -> Vec<TranscriptMessage> {
    page_before(msgs, limit, before).0
}

/// 解析 transcript 文本，返回最近 `limit` 条消息（保持时间顺序）。
/// 跳过 sidechain / meta 行；user/assistant 以外只取对话流里会显示的 system 行
/// （压缩边界 / 轮次耗时 / API 错误）。块按**字段形态**识别而不是按 type 名
/// （`id`+`name` → 调用、`tool_use_id` → 输出、`text` → 正文），
/// CLI 新增的调用/输出类型只要字段不变就自动兼容
pub(crate) fn parse_messages(text: &str, limit: usize) -> Vec<TranscriptMessage> {
    parse_messages_limited(text, limit).0
}

/// 同 `parse_messages`，另外返回「窗口内是否还有更早的消息被条数上限丢掉」
/// （历史 bug：首次读取的 hasMore 只看尾部窗口有没有被截断，窗口内消息多于一页时
/// 判成没有更多，滚到顶部加载不出更早的消息）
pub(crate) fn parse_messages_limited(text: &str, limit: usize) -> (Vec<TranscriptMessage>, bool) {
    let mut msgs = parse_messages_raw(text);
    // 更早处还有消息：本次按条数丢掉的（窗口内消息多于 limit）。默认只留最近 limit 条；
    // 但其中没有用户发言时往前扩到最近一条用户发言——阅读器初始加载至少要带上一条用户
    // 发言（左侧灰点、上下文都靠它），一页里已经有了就还是一页
    let skip = if msgs.len() <= limit {
        0
    } else {
        let last_user = msgs
            .iter()
            .rposition(|m| m.role == "user" && m.blocks.iter().any(|b| b.kind == "text"));
        match last_user {
            Some(u) => u.min(msgs.len() - limit),
            None => msgs.len() - limit,
        }
    };
    (merge_tools(msgs.split_off(skip)), skip > 0)
}

/// 解析 transcript 文本，不合并工具、不限条数（翻页定位锚点要用合并前的列表）
pub(crate) fn parse_messages_raw(text: &str) -> Vec<TranscriptMessage> {
    let mut msgs: Vec<TranscriptMessage> = Vec::new();
    // 续接链：最近一条「实质内容」消息的下标。同一 message.id 的后续行（流式拆行）
    // 并入它；纯工具输出行、CLI 系统内容行不打断续接；真实用户消息打断
    let mut chain: Option<usize> = None;

    for (line_no, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if truthy(&v["isSidechain"]) || truthy(&v["isMeta"]) {
            continue;
        }
        let role = v["type"].as_str().unwrap_or("");
        // 消息 id：assistant 有 message.id；user / system 行没有，退到该行自己的 uuid。
        // 不能用行号兜底——首次只读文件尾部、翻页读整个文件，行号两边对不上，
        // 翻页锚点会错位（行号也没有 uuid 时才退到行号，这种行反正当不了锚点）
        let id = v["message"]["id"]
            .as_str()
            .or_else(|| v["uuid"].as_str())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("line-{line_no}"));

        if role == "system" {
            // 独立的对话流行（压缩边界 / 轮次耗时 / API 错误）：自成一条，打断续接
            if let Some(b) = system_block(v["subtype"].as_str().unwrap_or(""), &v) {
                chain = None;
                msgs.push(TranscriptMessage {
                    id,
                    role: "system".to_owned(),
                    blocks: vec![b],
                    timestamp: v["timestamp"].as_str().map(str::to_owned),
                });
            }
            continue;
        }
        if role != "user" && role != "assistant" {
            continue;
        }
        let blocks = if role == "user" {
            mark_system(
                extract_blocks(&v["message"]["content"], &v["toolUseResult"]),
                truthy(&v["isCompactSummary"]),
            )
        } else {
            let mut blocks = extract_blocks(&v["message"]["content"], &Value::Null);
            // API 错误落盘成一条以「API Error」开头的 assistant 正文
            for b in &mut blocks {
                if b.kind == "text" && b.text.trim_start().starts_with("API Error") {
                    b.kind = "error";
                }
            }
            blocks
        };
        if blocks.is_empty() {
            continue;
        }
        let only = |k: &str| blocks.iter().all(|b| b.kind == k);
        let substantive = !(only("result") || only("system") || only("interrupt"));

        let slot = match chain {
            Some(i) if msgs[i].id == id => i,
            _ => {
                msgs.push(TranscriptMessage {
                    id: id.clone(),
                    role: if only("result") {
                        "tool_result".to_owned()
                    } else if only("system") || only("interrupt") {
                        "system".to_owned()
                    } else {
                        role.to_owned()
                    },
                    blocks: Vec::new(),
                    timestamp: v["timestamp"].as_str().map(str::to_owned),
                });
                msgs.len() - 1
            }
        };
        let msg = &mut msgs[slot];
        for b in blocks {
            // 同一消息内相邻的正文块合并（流式写入会拆成多条记录）
            if let (Some(prev), "text") = (msg.blocks.last(), b.kind) {
                if prev.kind == "text" {
                    msg.blocks.last_mut().unwrap().text.push_str("\n\n");
                    msg.blocks.last_mut().unwrap().text.push_str(&b.text);
                    continue;
                }
            }
            msg.blocks.push(b);
        }
        if substantive {
            chain = Some(slot);
        }
    }

    msgs
}

/// CLI 写进 user 消息的内部内容，以这些标签开头的折叠为「系统」块，按需展开。
/// 只列已知的：用户贴 HTML / Vue 模板提问时正文同样以 `<` 开头，不能一并折叠；
/// CLI 今后新增的标签会照常显示成一条用户消息（不折叠，但内容不丢）
const CLI_TAGS: &[&str] = &[
    "task-notification",
    "command-name",
    "command-message",
    "command-args",
    "local-command-stdout",
    "local-command-caveat",
    "bash-input",
    "bash-stdout",
];

/// 文本开头的 `<tag …>` 的标签名（不是标签开头则 None）
fn leading_tag(s: &str) -> Option<&str> {
    let rest = s.trim_start().strip_prefix('<')?;
    let name = rest.split_once('>')?.0;
    let name = name.split_whitespace().next().unwrap_or(name);
    (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then_some(name)
}

/// 去掉 ANSI 转义序列（`ESC[ … m`、OSC）：命令回显里带的颜色码在阅读器里是乱码
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.peek() {
            Some('[') => {
                chars.next();
                while let Some(&n) = chars.peek() {
                    chars.next();
                    if ('@'..='~').contains(&n) {
                        break;
                    }
                }
            }
            Some(']') => {
                chars.next();
                while let Some(n) = chars.next() {
                    if n == '\u{7}' || (n == '\u{1b}' && chars.peek() == Some(&'\\')) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn mark_system(blocks: Vec<TranscriptBlock>, compact: bool) -> Vec<TranscriptBlock> {
    let mut out: Vec<TranscriptBlock> = Vec::new();
    for mut b in blocks {
        let is_cli_tag = b.kind == "text"
            && b.text.trim_start().starts_with('<')
            && leading_tag(&b.text).is_some_and(|t| CLI_TAGS.contains(&t));
        // 用户中断（Esc）：落盘成一条文本为 `[Request interrupted by user…]` 的 user
        // 消息。原版显示成一行灰色提示，不当作用户发言
        if b.kind == "text" && b.text.trim_start().starts_with("[Request interrupted by user") {
            b.kind = "interrupt";
            b.text = String::new();
            out.push(b);
            continue;
        }
        if compact || is_cli_tag {
            b.kind = "system";
            b.title = if compact { "compact" } else { "system" }.to_owned();
            b.text = strip_ansi(&b.text);
        }
        // 相邻的系统块合成一个
        if b.kind == "system" {
            if let Some(prev) = out.last_mut().filter(|p| p.kind == "system" && p.title == b.title) {
                prev.text.push_str("\n\n");
                prev.text.push_str(&b.text);
                continue;
            }
        }
        out.push(b);
    }
    out
}

/// 不带配对信息的简单块（系统行 / 思考 / 正文）
fn plain_block(kind: &'static str, title: &str, text: String) -> TranscriptBlock {
    TranscriptBlock {
        kind,
        title: title.to_owned(),
        text,
        lang: None,
        children: None,
        tool_use_id: None,
        name: None,
        input: None,
    }
}

/// `system` 行里会出现在对话流上的三种：压缩边界、轮次耗时（取 `durationMs`）、
/// API 错误。其余（stop hook 汇总、离开摘要等）原版不在对话流里显示，返回 None
fn system_block(subtype: &str, v: &Value) -> Option<TranscriptBlock> {
    match subtype {
        "compact_boundary" => Some(plain_block("boundary", "compact", String::new())),
        "turn_duration" => v["durationMs"]
            .as_u64()
            .map(|ms| plain_block("duration", "", ms.to_string())),
        "api_error" => {
            // 错误文本的位置随版本有过变化：依次看 content / message / error.message / error
            let text = ["content", "message"]
                .iter()
                .filter_map(|k| v[*k].as_str())
                .chain(v["error"].as_str())
                .chain(v["error"]["message"].as_str())
                .map(str::trim)
                .find(|s| !s.is_empty())?;
            Some(plain_block("api_error", "", text.to_owned()))
        }
        _ => None,
    }
}

/// 读 / 搜索类调用：原版把相邻的这类调用折叠成一行汇总（「Read 2 files, Searched for 3 patterns」），
/// 其他工具逐条显示
fn is_search_read(name: &str) -> bool {
    matches!(name, "Read" | "Grep" | "Glob")
}

/// `toolUseResult` 只保留摘要用得上的部分：正文 / 补丁 / 结果列表这类大字段整段丢弃
/// （输出已在 result 里），其余字符串与数组截短，嵌套过深的丢弃
fn prune_tool_use_result(v: &Value, depth: usize) -> Value {
    /// 保留下来的字符串上限
    const TEXT_MAX: usize = 400;
    /// 数组保留的元素个数上限
    const ARRAY_MAX: usize = 200;
    /// 嵌套层数上限
    const DEPTH_MAX: usize = 4;
    /// 各工具输出里的大字段
    const DROP: &[&str] = &[
        "content",
        "stdout",
        "stderr",
        "originalFile",
        "structuredPatch",
        "oldString",
        "newString",
        "edits",
        "newSource",
        "prompt",
        "results",
    ];
    match v {
        Value::String(s) => Value::String(truncate_chars(s, TEXT_MAX)),
        Value::Array(a) if a.len() > ARRAY_MAX => {
            Value::Array(a.iter().take(ARRAY_MAX).map(|x| prune_tool_use_result(x, depth + 1)).collect())
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| prune_tool_use_result(x, depth + 1)).collect()),
        Value::Object(m) if depth < DEPTH_MAX => Value::Object(
            m.iter()
                .filter(|(k, _)| !DROP.contains(&k.as_str()))
                .map(|(k, x)| (k.clone(), prune_tool_use_result(x, depth + 1)))
                .collect(),
        ),
        Value::Object(_) => Value::Null,
        other => other.clone(),
    }
}

/// `structuredPatch` 的增删行数（与原版一致：按行首 `+` / `-` 计数）与起始行号
/// （阅读器给 diff 标行号用：旧块号 / 新块号）
fn patch_stats(tur: &Value) -> Option<(usize, usize, usize, usize)> {
    let hunks = tur["structuredPatch"].as_array()?;
    let (mut additions, mut removals) = (0, 0);
    for hunk in hunks {
        for line in hunk["lines"].as_array()? {
            let Some(text) = line.as_str() else { continue };
            if text.starts_with('+') {
                additions += 1;
            } else if text.starts_with('-') {
                removals += 1;
            }
        }
    }
    let first = hunks.first()?;
    Some((
        additions,
        removals,
        first["oldStart"].as_u64().unwrap_or(1) as usize,
        first["newStart"].as_u64().unwrap_or(1) as usize,
    ))
}

/// 输出行的 `toolUseResult` → 下发用的摘要数据；没有或是 `null` 时返回 `Null`（不下发）
fn tool_use_summary(tur: &Value) -> Value {
    if !tur.is_object() {
        return Value::Null;
    }
    let mut out = prune_tool_use_result(tur, 0);
    if let Some((additions, removals, old_start, new_start)) = patch_stats(tur) {
        if let Some(m) = out.as_object_mut() {
            m.insert("additions".into(), additions.into());
            m.insert("removals".into(), removals.into());
            m.insert("oldStart".into(), old_start.into());
            m.insert("newStart".into(), new_start.into());
        }
    }
    // 裁剪后仍过大（结果列表的键名随工具而异，没列进丢弃名单）：宁可不给摘要
    if out.to_string().len() > 8192 {
        return Value::Null;
    }
    out
}

/// Write 新建文件的行数（与原版 countLines 一致：末尾换行算终止符，不算一行）
fn count_lines(s: &str) -> usize {
    if s.is_empty() {
        return 0;
    }
    let n = s.split('\n').count();
    if s.ends_with('\n') {
        n - 1
    } else {
        n
    }
}

/// 取工具组（消息 mi 的第 bi 块）的子项列表：组可能在已入列的早先消息里，
/// 也可能在当前消息尚未入列的 blocks 里
fn child_list<'a>(
    out: &'a mut [TranscriptMessage],
    blocks: &'a mut [TranscriptBlock],
    mi: usize,
    bi: usize,
) -> &'a mut Vec<TranscriptTool> {
    if mi < out.len() {
        out[mi].blocks[bi].children.as_mut().unwrap()
    } else {
        blocks[bi].children.as_mut().unwrap()
    }
}

/// 工具调用与输出按 `tool_use_id` 配对。相邻的读 / 搜索类调用（Read / Grep / Glob）
/// 合成一个 `tools` 块（原版折叠成一行汇总），其他工具各自成块、逐条显示；
/// 中间隔着正文 / 思考即断开。被吸收掉输出的空消息丢弃
fn merge_tools(msgs: Vec<TranscriptMessage>) -> Vec<TranscriptMessage> {
    merge_tools_mapped(msgs).0
}

/// 同 `merge_tools`，另返回去向表 `map`：第 i 条输入消息的内容落在输出列表的第 `map[i]`
/// 条（并进了前面的工具组就是那条组的下标；自己没留下内容的，指向它后面那条）。
/// 翻页锚点在合并前的列表里找，再经这张表换算到合并后的位置 */
fn merge_tools_mapped(msgs: Vec<TranscriptMessage>) -> (Vec<TranscriptMessage>, Vec<usize>) {
    let mut out: Vec<TranscriptMessage> = Vec::new();
    let mut map: Vec<usize> = Vec::with_capacity(msgs.len());
    // 未闭合的工具组位置（消息下标, 块下标）；是否是读 / 搜索组（只有这类组
    // 能继续吸收后面的读 / 搜索调用）
    let mut open: Option<(usize, usize)> = None;
    let mut open_search_read = false;
    let mut calls: std::collections::HashMap<String, (usize, usize, usize)> = Default::default();

    for msg in msgs {
        let mi = out.len();
        // 这条消息的内容落到输出列表的哪条：默认是自己
        let mut sink = mi;
        let mut blocks: Vec<TranscriptBlock> = Vec::new();
        for mut b in msg.blocks {
            match b.kind {
                "tool" | "diff" | "code" => {
                    let search_read = b.name.as_deref().is_some_and(is_search_read);
                    if !(search_read && open_search_read) {
                        blocks.push(TranscriptBlock {
                            kind: "tools",
                            title: String::new(),
                            text: String::new(),
                            lang: None,
                            children: Some(Vec::new()),
                            tool_use_id: None,
                            name: None,
                            input: None,
                        });
                        open = Some((mi, blocks.len() - 1));
                        open_search_read = search_read;
                    }
                    let (omi, obi) = open.unwrap_or((mi, 0));
                    // 接到了前面未闭合的读 / 搜索组里
                    if omi != mi {
                        sink = sink.min(omi);
                    }
                    let ci = child_list(&mut out, &mut blocks, omi, obi).len();
                    if let Some(id) = &b.tool_use_id {
                        calls.insert(id.clone(), (omi, obi, ci));
                    }
                    child_list(&mut out, &mut blocks, omi, obi).push(TranscriptTool {
                        title: b.title,
                        name: b.name.take().unwrap_or_default(),
                        kind: b.kind,
                        text: b.text,
                        lang: b.lang,
                        input: b.input.take().unwrap_or(Value::Null),
                        tool_use_result: Value::Null,
                        result: None,
                        is_error: false,
                    });
                }
                "result" => {
                    let target = b.tool_use_id.as_ref().and_then(|id| calls.get(id)).copied();
                    match target {
                        Some((omi, obi, ci)) => {
                            // 输出并进了调用所在的消息
                            if omi != mi {
                                sink = sink.min(omi);
                            }
                            let child = &mut child_list(&mut out, &mut blocks, omi, obi)[ci];
                            child.result = Some(match &child.result {
                                Some(prev) => format!("{prev}\n\n{}", b.text),
                                None => b.text,
                            });
                            // result 块解析期借用 lang 携带的 is_error、title 携带的摘要数据在这里落到调用上
                            child.is_error = b.lang.as_deref() == Some("error");
                            child.tool_use_result = with_write_lines(
                                child.name.as_str(),
                                &child.text,
                                serde_json::from_str(&b.title).unwrap_or(Value::Null),
                            );
                        }
                        None => {
                            // 找不到对应调用（读取窗口截掉了调用行）：单独成项，只显示输出
                            open = None;
                            open_search_read = false;
                            blocks.push(TranscriptBlock {
                                kind: "tools",
                                title: String::new(),
                                text: String::new(),
                                lang: None,
                                children: Some(vec![TranscriptTool {
                                    title: String::new(),
                                    name: String::new(),
                                    kind: "result",
                                    text: String::new(),
                                    lang: None,
                                    input: Value::Null,
                                    tool_use_result: Value::Null,
                                    result: Some(b.text),
                                    is_error: b.lang.as_deref() == Some("error"),
                                }]),
                                tool_use_id: None,
                                name: None,
                                input: None,
                            });
                            // 孤儿自成一块，不作为后续调用的续接组（后面的调用是完整的，各有自己的输出）
                        }
                    }
                }
                _ => {
                    open = None;
                    open_search_read = false;
                    blocks.push(b);
                }
            }
        }
        if !blocks.is_empty() {
            out.push(TranscriptMessage { id: msg.id, role: msg.role, blocks, timestamp: msg.timestamp });
        }
        map.push(sink);
    }
    for b in out.iter_mut().flat_map(|m| m.blocks.iter_mut()) {
        if b.kind == "tools" {
            b.title = b.children.as_ref().map_or(0, Vec::len).to_string();
        }
    }
    (out, map)
}

/// Write 新建文件的摘要数据补上行数（原版结果行「Wrote N lines to …」要用；
/// `toolUseResult` 里不带，由调用正文数出来）
fn with_write_lines(name: &str, body: &str, mut tur: Value) -> Value {
    if name == "Write" && tur["type"] == "create" && tur["numLines"].is_null() {
        if let Some(m) = tur.as_object_mut() {
            m.insert("numLines".into(), count_lines(body).into());
        }
    }
    tur
}

fn truthy(v: &Value) -> bool {
    v.as_bool() == Some(true)
}

fn extract_blocks(content: &Value, tur: &Value) -> Vec<TranscriptBlock> {
    match content {
        Value::String(s) => vec![text_block(s)].into_iter().filter(|b| !b.text.is_empty()).collect(),
        Value::Array(items) => items
            .iter()
            .filter_map(|item| block_from_item(item, tur))
            .filter(|b| !(b.kind == "text" && b.text.is_empty()))
            .collect(),
        _ => Vec::new(),
    }
}

/// 识别一个内容块。按字段形态判断，不看 `type` 名：
/// 1. 带 `tool_use_id` → 工具输出（`tool_result` / `mcp_tool_result` / 今后新类型）
/// 2. 带 `id` + `name` → 工具调用（`tool_use` / `server_tool_use` / `mcp_tool_use` / 今后新类型）
/// 3. 带 `thinking` → 思考；带 `text` → 正文
/// 4. 其余（形态不认识的新块）保留原始 JSON，折叠成「其他内容」不静默丢弃
///
/// `tur` = 输出所在行的 `toolUseResult`：摘要数据先放进输出块的 title（解析期借用，
/// merge 时转给调用；`tur` 为 null 时 title 为空 = 没有摘要数据）
fn block_from_item(item: &Value, tur: &Value) -> Option<TranscriptBlock> {
    let t = item["type"].as_str().unwrap_or("");
    // 纯二进制附件，没有可读文本
    if matches!(t, "image" | "document" | "audio" | "redacted_thinking") {
        return None;
    }

    if let Some(id) = item["tool_use_id"].as_str() {
        let body = match &item["content"] {
            Value::String(s) => s.clone(),
            Value::Array(parts) => parts
                .iter()
                .filter(|p| p["type"] == "text")
                .filter_map(|p| p["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        if body.trim().is_empty() {
            return None;
        }
        let summary = tool_use_summary(tur);
        return Some(TranscriptBlock {
            kind: "result",
            title: if summary.is_null() { String::new() } else { summary.to_string() },
            text: body,
            // result 块解析期借用 lang 携带 is_error（不下发，merge 时转给调用）
            lang: truthy(&item["is_error"]).then(|| "error".to_owned()),
            children: None,
            tool_use_id: Some(id.to_owned()),
            name: None,
            input: None,
        });
    }

    if let Some(s) = item["thinking"].as_str() {
        return Some(plain_block("thinking", "", s.strip_prefix('\n').unwrap_or(s).to_owned()));
    }

    // 调用：有 name 即可（id 缺失时照样成项，只是配不上输出）
    if item["name"].as_str().is_some() {
        return tool_block(item, t);
    }

    if let Some(s) = item["text"].as_str() {
        return Some(text_block(s));
    }

    let json = serde_json::to_string_pretty(item).unwrap_or_default();
    if json.trim().is_empty() {
        return None;
    }
    Some(plain_block("other", t, truncate_chars(&json, OTHER_MAX)))
}

/// 正文块：剥离注入的 system-reminder
fn text_block(raw: &str) -> TranscriptBlock {
    plain_block("text", "", strip_system_reminders(raw))
}

fn strip_system_reminders(s: &str) -> String {
    // 只有闭合的才剥离：用户正文里引用了这个标签而没写闭合，不能把后面的内容一起吞掉
    if s.contains("<system-reminder>") && !s.contains("</system-reminder>") {
        return s.trim().to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find("<system-reminder>") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</system-reminder>") {
            Some(end) => rest = &rest[start + end + "</system-reminder>".len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out.trim().to_owned()
}

/// 工具调用块（`t` = 原始 type 名：只有内置 `tool_use` 的 Edit/Write 才合成 diff/代码，
/// 避免同名的外部工具被误判）
fn tool_block(item: &Value, t: &str) -> Option<TranscriptBlock> {
    let name = item["name"].as_str()?;
    let input = &item["input"];
    let file = || {
        input["file_path"]
            .as_str()
            .map(|p| PathBuf::from(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_owned()))
    };

    let block = match name {
        "Edit" | "MultiEdit" if t == "tool_use" => {
            let path = file();
            let diff = match name {
                "Edit" => edit_diff(
                    input["old_string"].as_str().unwrap_or(""),
                    input["new_string"].as_str().unwrap_or(""),
                ),
                _ => multi_edit_diff(&input["edits"]),
            };
            if diff.is_empty() {
                return None;
            }
            TranscriptBlock {
                kind: "diff",
                title: path.unwrap_or_default(),
                text: diff,
                lang: Some("diff".into()),
                children: None,
                tool_use_id: tool_call_id(item),
                name: None,
                input: None,
            }
        }
        "Write" if t == "tool_use" => {
            let body = input["content"].as_str().unwrap_or("");
            if body.trim().is_empty() {
                return None;
            }
            TranscriptBlock {
                kind: "code",
                title: file().unwrap_or_default(),
                text: body.to_owned(),
                lang: None,
                children: None,
                tool_use_id: tool_call_id(item),
                name: None,
                input: None,
            }
        }
        _ => {
            let detail = ["description", "file_path", "pattern", "command", "query", "url", "skill", "prompt"]
                .iter()
                .find_map(|k| input[*k].as_str().map(|s| (k, s)))
                .map(|(k, s)| {
                    // 文件路径只留文件名（窄屏折叠标题放不下全路径）
                    if *k == "file_path" {
                        PathBuf::from(s).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| s.to_owned())
                    } else {
                        s.lines().next().unwrap_or("").to_owned()
                    }
                })
                .unwrap_or_default();
            // MCP 调用带 server_name：标题写全「服务器.工具」，多个服务器的同名工具才分得清
            let title = match item["server_name"].as_str() {
                Some(server) if t != "tool_use" => format!("{server}.{name}  {detail}"),
                _ if detail.is_empty() => name.to_owned(),
                _ => format!("{name}  {detail}"),
            };
            let text = if input.is_object() && !input.as_object().unwrap_or(&Default::default()).is_empty() {
                serde_json::to_string_pretty(input).unwrap_or_default()
            } else {
                String::new()
            };
            TranscriptBlock {
                kind: "tool",
                title,
                text,
                lang: None,
                children: None,
                tool_use_id: tool_call_id(item),
                name: None,
                input: None,
            }
        }
    };
    let mut block = TranscriptBlock { title: truncate(&block.title), ..block };
    // 带到 TranscriptTool 的调用信息：工具名 + 入参（Write 的正文已在 text 里，不重复下发）
    block.name = Some(name.to_owned());
    block.input = Some(if name == "Write" {
        match input.as_object() {
            Some(m) => Value::Object(m.iter().filter(|(k, _)| k.as_str() != "content").map(|(k, v)| (k.clone(), v.clone())).collect()),
            None => input.clone(),
        }
    } else {
        input.clone()
    });
    Some(block)
}

/// 工具调用的配对键：调用块的 `id`（输出块的 `tool_use_id` 在 block_from_item 里先被识别为输出）
fn tool_call_id(item: &Value) -> Option<String> {
    item["id"].as_str().map(str::to_owned)
}

fn truncate(s: &str) -> String {
    truncate_chars(s, TITLE_MAX)
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_owned();
    }
    let head: String = s.chars().take(max).collect();
    format!("{head}…")
}

fn edit_diff(old: &str, new: &str) -> String {
    if old == new {
        return String::new();
    }
    let old_lines: Vec<&str> = if old.is_empty() { Vec::new() } else { old.lines().collect() };
    let new_lines: Vec<&str> = if new.is_empty() { Vec::new() } else { new.lines().collect() };
    line_diff(&old_lines, &new_lines)
}

fn multi_edit_diff(edits: &Value) -> String {
    let Some(list) = edits.as_array() else {
        return String::new();
    };
    list.iter()
        .map(|e| edit_diff(e["old_string"].as_str().unwrap_or(""), e["new_string"].as_str().unwrap_or("")))
        .filter(|d| !d.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// 行级 diff：输出以 ' ' / '-' / '+' 为前缀的行（保持顺序）。
/// 相同行用原样内容（不补空格前缀），方便按 diff 语法高亮
pub(crate) fn line_diff(a: &[&str], b: &[&str]) -> String {
    // 先剥掉公共前后缀，中间段做 LCS
    let mut start = 0;
    while start < a.len() && start < b.len() && a[start] == b[start] {
        start += 1;
    }
    let mut end_a = a.len();
    let mut end_b = b.len();
    while end_a > start && end_b > start && a[end_a - 1] == b[end_b - 1] {
        end_a -= 1;
        end_b -= 1;
    }
    let mid_a = &a[start..end_a];
    let mid_b = &b[start..end_b];
    if mid_a.is_empty() && mid_b.is_empty() {
        return String::new();
    }

    let mut out: Vec<String> = Vec::new();
    for line in &a[..start] {
        out.push(format!(" {line}"));
    }
    let cells = mid_a.len().saturating_mul(mid_b.len());
    if mid_a.is_empty() || mid_b.is_empty() || cells > DIFF_CELL_LIMIT {
        for line in mid_a {
            out.push(format!("-{line}"));
        }
        for line in mid_b {
            out.push(format!("+{line}"));
        }
    } else {
        // LCS 长度表（倒序 DP）：same[i][j] = mid_a[i..] 与 mid_b[j..] 的 LCS 长度
        let (n, m) = (mid_a.len(), mid_b.len());
        let mut same = vec![vec![0usize; m + 1]; n + 1];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                same[i][j] = if mid_a[i] == mid_b[j] {
                    same[i + 1][j + 1] + 1
                } else {
                    same[i + 1][j].max(same[i][j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if mid_a[i] == mid_b[j] {
                out.push(format!(" {}", mid_a[i]));
                i += 1;
                j += 1;
            } else if same[i + 1][j] >= same[i][j + 1] {
                out.push(format!("-{}", mid_a[i]));
                i += 1;
            } else {
                out.push(format!("+{}", mid_b[j]));
                j += 1;
            }
        }
        while i < n {
            out.push(format!("-{}", mid_a[i]));
            i += 1;
        }
        while j < m {
            out.push(format!("+{}", mid_b[j]));
            j += 1;
        }
    }
    for line in &a[end_a..] {
        out.push(format!(" {line}"));
    }
    out.join("\n")
}
