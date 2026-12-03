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
}

/// 一次工具调用及其输出
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptTool {
    /// 展示标题（工具名 + 目标）
    pub title: String,
    /// tool（入参 JSON）| diff | code | result（孤儿输出）
    pub kind: &'static str,
    pub text: String,
    pub lang: Option<String>,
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
    /// user | assistant | system（不显示角色头）| tool_result（仅孤儿工具输出，不显示角色头）
    pub role: String,
    pub blocks: Vec<TranscriptBlock>,
}

/// 一页消息 + 更早的是否还有
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMessages {
    pub messages: Vec<TranscriptMessage>,
    /// 更早的消息是否还有（true 才会在滚到顶部时请求）
    pub has_more: bool,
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
    // session_id 会拼进文件路径：只放行文件名安全字符（会话 id 是 UUID 或 agent-xxx）
    if session_id.is_empty() || !session_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Ok(None);
    }
    let limit = clamp_limit(limit);
    let Some(file) = crate::store::find_session_file(project_path, session_id) else {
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
    // 翻页要整个文件，不受条数限制；首次读取只取尾部
    let msgs = parse_messages(text, if before.is_some() { usize::MAX } else { limit });
    match before {
        // 首次读取：窗口被截断 = 文件更早处还有内容（是否成消息由翻页时判定）
        None => Ok(Some(SessionMessages { messages: msgs, has_more: start > 0 })),
        Some(before) => {
            let (page, has_more) = page_before(&msgs, limit, before);
            Ok(Some(SessionMessages { messages: page, has_more }))
        }
    }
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
/// 跳过 sidechain / meta 行与 user/assistant 以外的记录；块按**字段形态**识别
/// 而不是按 type 名（`id`+`name` → 调用、`tool_use_id` → 输出、`text` → 正文），
/// CLI 新增的调用/输出类型只要字段不变就自动兼容
pub(crate) fn parse_messages(text: &str, limit: usize) -> Vec<TranscriptMessage> {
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
        if role != "user" && role != "assistant" {
            continue;
        }
        let blocks = if role == "user" {
            mark_system(extract_blocks(&v["message"]["content"]), truthy(&v["isCompactSummary"]))
        } else {
            extract_blocks(&v["message"]["content"])
        };
        if blocks.is_empty() {
            continue;
        }
        let only = |k: &str| blocks.iter().all(|b| b.kind == k);
        let substantive = !(only("result") || only("system"));
        // 消息 id：assistant 有 message.id；user 行没有，退到该行自己的 uuid。
        // 不能用行号兜底——首次只读文件尾部、翻页读整个文件，行号两边对不上，
        // 翻页锚点会错位（行号也没有 uuid 时才退到行号，这种行反正当不了锚点）
        let id = v["message"]["id"]
            .as_str()
            .or_else(|| v["uuid"].as_str())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("line-{line_no}"));

        let slot = match chain {
            Some(i) if msgs[i].id == id => i,
            _ => {
                msgs.push(TranscriptMessage {
                    id: id.clone(),
                    role: if only("result") {
                        "tool_result".to_owned()
                    } else if only("system") {
                        "system".to_owned()
                    } else {
                        role.to_owned()
                    },
                    blocks: Vec::new(),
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

    let skip = msgs.len().saturating_sub(limit);
    merge_tools(msgs.split_off(skip))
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

/// 工具调用与输出按 `tool_use_id` 配对；连续的调用合成一个 `tools` 块
/// （title = 调用个数），中间隔着正文/思考即断开。被吸收掉输出的空消息丢弃
fn merge_tools(msgs: Vec<TranscriptMessage>) -> Vec<TranscriptMessage> {
    let mut out: Vec<TranscriptMessage> = Vec::new();
    // 未闭合的工具组位置（消息下标, 块下标）
    let mut open: Option<(usize, usize)> = None;
    let mut calls: std::collections::HashMap<String, (usize, usize, usize)> = Default::default();

    for msg in msgs {
        let mi = out.len();
        let mut blocks: Vec<TranscriptBlock> = Vec::new();
        for b in msg.blocks {
            match b.kind {
                "tool" | "diff" | "code" => {
                    if open.is_none() {
                        blocks.push(TranscriptBlock {
                            kind: "tools",
                            title: String::new(),
                            text: String::new(),
                            lang: None,
                            children: Some(Vec::new()),
                            tool_use_id: None,
                        });
                        open = Some((mi, blocks.len() - 1));
                    }
                    let (omi, obi) = open.unwrap_or((mi, 0));
                    let ci = child_list(&mut out, &mut blocks, omi, obi).len();
                    if let Some(id) = &b.tool_use_id {
                        calls.insert(id.clone(), (omi, obi, ci));
                    }
                    child_list(&mut out, &mut blocks, omi, obi).push(TranscriptTool {
                        title: b.title,
                        kind: b.kind,
                        text: b.text,
                        lang: b.lang,
                        result: None,
                        is_error: false,
                    });
                }
                "result" => {
                    let target = b.tool_use_id.as_ref().and_then(|id| calls.get(id)).copied();
                    match target {
                        Some((omi, obi, ci)) => {
                            let child = &mut child_list(&mut out, &mut blocks, omi, obi)[ci];
                            child.result = Some(match &child.result {
                                Some(prev) => format!("{prev}\n\n{}", b.text),
                                None => b.text,
                            });
                            // result 块用 lang 携带的 is_error 在这里落到调用上
                            child.is_error = b.lang.as_deref() == Some("error");
                        }
                        None => {
                            // 找不到对应调用（读取窗口截掉了调用行）：单独成项，只显示输出
                            open = None;
                            blocks.push(TranscriptBlock {
                                kind: "tools",
                                title: String::new(),
                                text: String::new(),
                                lang: None,
                                children: Some(vec![TranscriptTool {
                                    title: String::new(),
                                    kind: "result",
                                    text: String::new(),
                                    lang: None,
                                    result: Some(b.text),
                                    is_error: b.lang.as_deref() == Some("error"),
                                }]),
                                tool_use_id: None,
                            });
                            // 孤儿自成一块，不作为后续调用的续接组（后面的调用是完整的，各有自己的输出）
                        }
                    }
                }
                _ => {
                    open = None;
                    blocks.push(b);
                }
            }
        }
        if !blocks.is_empty() {
            out.push(TranscriptMessage { id: msg.id, role: msg.role, blocks });
        }
    }
    for b in out.iter_mut().flat_map(|m| m.blocks.iter_mut()) {
        if b.kind == "tools" {
            b.title = b.children.as_ref().map_or(0, Vec::len).to_string();
        }
    }
    out
}

fn truthy(v: &Value) -> bool {
    v.as_bool() == Some(true)
}

fn extract_blocks(content: &Value) -> Vec<TranscriptBlock> {
    match content {
        Value::String(s) => vec![text_block(s)].into_iter().filter(|b| !b.text.is_empty()).collect(),
        Value::Array(items) => items
            .iter()
            .filter_map(block_from_item)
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
fn block_from_item(item: &Value) -> Option<TranscriptBlock> {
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
        return Some(TranscriptBlock {
            kind: "result",
            title: String::new(),
            text: body,
            // result 块解析期借用 lang 携带 is_error（不下发，merge 时转给调用）
            lang: truthy(&item["is_error"]).then(|| "error".to_owned()),
            children: None,
            tool_use_id: Some(id.to_owned()),
        });
    }

    if let Some(s) = item["thinking"].as_str() {
        return Some(TranscriptBlock {
            kind: "thinking",
            title: String::new(),
            text: s.strip_prefix('\n').unwrap_or(s).to_owned(),
            lang: None,
            children: None,
            tool_use_id: None,
        });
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
    Some(TranscriptBlock {
        kind: "other",
        title: t.to_owned(),
        text: truncate_chars(&json, OTHER_MAX),
        lang: None,
        children: None,
        tool_use_id: None,
    })
}

/// 正文块：剥离注入的 system-reminder
fn text_block(raw: &str) -> TranscriptBlock {
    TranscriptBlock {
        kind: "text",
        title: String::new(),
        text: strip_system_reminders(raw),
        lang: None,
        children: None,
        tool_use_id: None,
    }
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
            }
        }
    };
    Some(TranscriptBlock {
        title: truncate(&block.title),
        ..block
    })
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
