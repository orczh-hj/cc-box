//! Anthropic Messages ↔ 其他协议的纯转换函数（无网络 IO）。
//!
//! 三条转换线各自是「请求体纯函数 + 推送式流状态机」：
//! - `responses` / `responses_stream`：OpenAI Responses API
//! - `chat`：OpenAI Chat Completions
//! - `gemini`：Gemini Native generateContent
//!
//! Responses 部分精简移植自 cc-switch v4.0.58（MIT，Copyright (c) 2025 Jason Young），
//! 许可与来源见 `third_party/cc-switch/`。Chat / Gemini 转换参考其实现重写。

pub mod chat;
pub mod gemini;
pub mod reasoning_bridge;
pub mod responses;
pub mod responses_stream;

pub use chat::{chat_request, ChatStreamBridge};
pub use gemini::{gemini_request, GeminiStreamBridge};
// 下面两组 re-export 只有测试经 `crate::provider_proxy::transform::…` 路径引用
#[cfg_attr(not(test), allow(unused_imports))]
pub use reasoning_bridge::{
    anthropic_block_from_openai_reasoning_item, decode_openai_reasoning_item,
    openai_reasoning_item_from_anthropic_block, REASONING_ITEM_PREFIX,
};
#[cfg_attr(not(test), allow(unused_imports))]
pub use responses::{anthropic_to_responses, ResponsesOptions, TOOL_RESULT_ERROR_MARKER};
pub use responses_stream::ResponsesStreamBridge;

use std::fmt;

/// 转换层错误：`code` 是稳定错误码（前端按 locale 渲染），`detail` 是给客户端看的说明，
/// 不得含上游密钥 / 地址
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeError {
    pub code: &'static str,
    pub detail: String,
}

impl BridgeError {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for BridgeError {}

/// 一轮桥接的产出：`text` 是要发给客户端的 Anthropic SSE 文本（出错时已含 `event: error`），
/// `error` 非空表示流已终止，调用方停止转发并按 code 记日志
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BridgeOutput {
    pub text: String,
    pub error: Option<BridgeError>,
}

impl BridgeOutput {
    pub(crate) fn ok(text: String) -> Self {
        Self { text, error: None }
    }

    /// 出错：文本里带一条 Anthropic `error` 事件，流终止
    pub(crate) fn failed(error: BridgeError) -> Self {
        Self {
            text: anthropic_error_event(&error),
            error: Some(error),
        }
    }
}

/// 推送式流桥接：喂上游字节，吐 Anthropic SSE 文本。三条转换线各实现一份
pub trait StreamBridge {
    /// 喂一段上游 SSE 字节（任意切分）
    fn push(&mut self, chunk: &[u8]) -> BridgeOutput;
    /// 上游流正常结束：补齐收尾事件；有悬空的 tool / thinking 块时报告截断而不是伪成功
    fn finish(&mut self) -> BridgeOutput;
    /// 上游没按 SSE 返回，而是给了完整的非流式 JSON 响应体：聚合成一次性事件
    fn json_body(&mut self, body: &serde_json::Value) -> BridgeOutput;
}

/// 转发层按协议拿到的桥接是 `Box<dyn StreamBridge + Send>`
impl StreamBridge for Box<dyn StreamBridge + Send> {
    fn push(&mut self, chunk: &[u8]) -> BridgeOutput {
        (**self).push(chunk)
    }

    fn finish(&mut self) -> BridgeOutput {
        (**self).finish()
    }

    fn json_body(&mut self, body: &serde_json::Value) -> BridgeOutput {
        (**self).json_body(body)
    }
}

/// Anthropic `error` 事件：流内出错时发给客户端，CLI 据此显示错误而不是挂住
pub fn anthropic_error_event(error: &BridgeError) -> String {
    anthropic_event(
        "error",
        &serde_json::json!({
            "type": "error",
            "error": { "type": "api_error", "message": error.to_string() }
        }),
    )
}

/// 把推送式桥接包成异步流：上游读错误转成稳定错误码（不带上游原始报错文本，里面可能含地址）
pub(crate) fn bridge_to_stream<S, I, E, B>(
    stream: S,
    bridge: B,
) -> impl futures_util::Stream<Item = Result<Vec<u8>, BridgeError>> + Send
where
    S: futures_util::Stream<Item = Result<I, E>> + Send + Unpin,
    I: AsRef<[u8]>,
    E: fmt::Display,
    B: StreamBridge + Send + 'static,
{
    use futures_util::StreamExt;

    struct State<S, B> {
        stream: S,
        bridge: B,
        done: bool,
    }
    futures_util::stream::unfold(
        State { stream, bridge, done: false },
        |mut state: State<S, B>| async move {
            if state.done {
                return None;
            }
            let (item, done) = match state.stream.next().await {
                Some(Ok(chunk)) => {
                    let out = state.bridge.push(chunk.as_ref());
                    let done = out.error.is_some();
                    (Ok(out.text.into_bytes()), done)
                }
                Some(Err(e)) => {
                    log::warn!("[provider-proxy] upstream stream read failed: {e}");
                    (
                        Err(BridgeError::new("upstream.stream_error", "upstream stream read failed")),
                        true,
                    )
                }
                None => {
                    let out = state.bridge.finish();
                    (Ok(out.text.into_bytes()), true)
                }
            };
            state.done = done;
            Some((item, state))
        },
    )
}

/// 一条上游 SSE 事件；`event` 缺失时调用方回退读 data JSON 的 `type`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
}

/// 上游 SSE 字节流 → 事件。任意切分、`\n` / `\r\n` / 裸 `\r` 行结束、多行 `data` 用 `\n` 拼接、
/// `:` 开头注释与 `id` / `retry` 忽略。流结束时调 `finish` 取出缺空行的最后一个事件。
#[derive(Debug)]
pub struct SseSplitter {
    buf: Vec<u8>,
    event: Option<String>,
    data: Vec<String>,
    first_line: bool,
}

impl Default for SseSplitter {
    fn default() -> Self {
        Self {
            buf: Vec::new(),
            event: None,
            data: Vec::new(),
            first_line: true,
        }
    }
}

impl SseSplitter {
    /// 喂一段字节，返回其中已完整的事件
    pub fn push(&mut self, bytes: &[u8]) -> Vec<SseEvent> {
        self.buf.extend_from_slice(bytes);
        let mut out = Vec::new();
        while let Some((line_end, next_start)) = find_line_end(&self.buf) {
            let line = String::from_utf8_lossy(&self.buf[..line_end]).into_owned();
            self.buf.drain(..next_start);
            self.consume_line(line, &mut out);
        }
        out
    }

    /// 流结束：把残留的半行当最后一行，再吐出未以空行结尾的事件
    pub fn finish(&mut self) -> Vec<SseEvent> {
        let mut out = Vec::new();
        if !self.buf.is_empty() {
            let line = String::from_utf8_lossy(&self.buf).into_owned();
            self.buf.clear();
            self.consume_line(line, &mut out);
        }
        self.flush(&mut out);
        out
    }

    fn consume_line(&mut self, mut line: String, out: &mut Vec<SseEvent>) {
        if self.first_line {
            if let Some(stripped) = line.strip_prefix('\u{feff}') {
                line = stripped.to_string();
            }
        }
        self.first_line = false;
        if line.is_empty() {
            self.flush(out);
            return;
        }
        if line.starts_with(':') {
            return;
        }
        let (field, value) = line.split_once(':').unwrap_or((line.as_str(), ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "event" => self.event = Some(value.to_string()),
            "data" => self.data.push(value.to_string()),
            _ => {}
        }
    }

    fn flush(&mut self, out: &mut Vec<SseEvent>) {
        if self.event.is_some() || !self.data.is_empty() {
            out.push(SseEvent {
                event: self.event.take(),
                data: self.data.join("\n"),
            });
        }
        self.data.clear();
    }
}

/// 找到 buffer 里第一行的 `(行尾下标, 下一行起点)`。
/// 行尾的 `\r` 若正好在 buffer 末尾，等下一个字节到了再判断是不是 CRLF
/// （否则会把 `\r\n\r\n` 的第二行误判成空行）。
fn find_line_end(buf: &[u8]) -> Option<(usize, usize)> {
    let pos = buf.iter().position(|b| *b == b'\n' || *b == b'\r')?;
    if buf[pos] == b'\n' {
        return Some((pos, pos + 1));
    }
    match buf.get(pos + 1) {
        Some(b'\n') => Some((pos, pos + 2)),
        Some(_) => Some((pos, pos + 1)),
        None => None,
    }
}

/// 一条 Anthropic SSE 事件文本（event 行 + 紧凑 JSON data 行 + 空行）
pub(crate) fn anthropic_event(event: &str, data: &serde_json::Value) -> String {
    format!("event: {event}\ndata: {data}\n\n")
}

/// 非流式客户端用：把桥接出的一整段 Anthropic 事件流聚合成一条 Messages 响应
/// （`id` / `model` / `role` / `content` / `stop_reason` / `stop_sequence` / `usage`）。
/// 流里有 `error` 事件时返回 `Err(该事件的 data)`，调用方按错误响应返回。
/// 用途：Claude Code 的模型验证发 `stream: false`、`max_tokens: 1`，并直接读 `usage.input_tokens`
pub fn aggregate_message_events(text: &str) -> Result<serde_json::Value, serde_json::Value> {
    use serde_json::{json, Value};
    use std::collections::BTreeMap;

    let mut splitter = SseSplitter::default();
    let mut events = splitter.push(text.as_bytes());
    events.extend(splitter.finish());

    let mut message = json!({
        "id": Value::Null,
        "type": "message",
        "role": "assistant",
        "model": Value::Null,
        "content": [],
        "stop_reason": Value::Null,
        "stop_sequence": Value::Null,
        "usage": { "input_tokens": 0, "output_tokens": 0 },
    });
    // 块按 `index` 归位；`tool_use` 的参数分片按 `index` 累积，关块时再解析
    let mut blocks: BTreeMap<u64, Value> = BTreeMap::new();
    let mut partial_json: BTreeMap<u64, String> = BTreeMap::new();
    let merge_usage = |usage: &mut Value, patch: &Value| {
        if let (Some(target), Some(source)) = (usage.as_object_mut(), patch.as_object()) {
            for (key, value) in source {
                target.insert(key.clone(), value.clone());
            }
        }
    };

    for event in events {
        let data: Value = match serde_json::from_str(&event.data) {
            Ok(data) => data,
            Err(_) => continue,
        };
        let kind = event
            .event
            .clone()
            .or_else(|| data.get("type").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default();
        let index = data.get("index").and_then(Value::as_u64).unwrap_or(0);
        match kind.as_str() {
            "error" => return Err(data),
            "message_start" => {
                if let Some(start) = data.get("message") {
                    for key in ["id", "model", "role"] {
                        if let Some(value) = start.get(key) {
                            message[key] = value.clone();
                        }
                    }
                    if let Some(usage) = start.get("usage") {
                        merge_usage(&mut message["usage"], usage);
                    }
                }
            }
            "content_block_start" => {
                if let Some(block) = data.get("content_block") {
                    blocks.insert(index, block.clone());
                }
            }
            "content_block_delta" => {
                let Some(delta) = data.get("delta") else { continue };
                let Some(block) = blocks.get_mut(&index) else { continue };
                match delta.get("type").and_then(Value::as_str).unwrap_or_default() {
                    "text_delta" => append(block, "text", delta.get("text")),
                    "thinking_delta" => append(block, "thinking", delta.get("thinking")),
                    "signature_delta" => block["signature"] = delta.get("signature").cloned().unwrap_or(Value::Null),
                    "input_json_delta" => {
                        if let Some(part) = delta.get("partial_json").and_then(Value::as_str) {
                            partial_json.entry(index).or_default().push_str(part);
                        }
                    }
                    _ => {}
                }
            }
            "content_block_stop" => {
                let is_tool = blocks.get(&index).and_then(|b| b.get("type")).and_then(Value::as_str) == Some("tool_use");
                if is_tool {
                    let parsed = partial_json
                        .remove(&index)
                        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
                        .filter(Value::is_object)
                        .unwrap_or_else(|| json!({}));
                    if let Some(block) = blocks.get_mut(&index) {
                        block["input"] = parsed;
                    }
                }
            }
            "message_delta" => {
                if let Some(delta) = data.get("delta") {
                    for key in ["stop_reason", "stop_sequence"] {
                        if let Some(value) = delta.get(key) {
                            message[key] = value.clone();
                        }
                    }
                }
                if let Some(usage) = data.get("usage") {
                    merge_usage(&mut message["usage"], usage);
                }
            }
            _ => {}
        }
    }

    let mut content: Vec<Value> = blocks.into_values().collect();
    // Anthropic 的响应至少有一个内容块；上游什么都没输出（验证请求的 max_tokens 被截断）时给空文本块
    if content.is_empty() {
        content.push(json!({ "type": "text", "text": "" }));
    }
    message["content"] = Value::Array(content);
    Ok(message)
}

/// 把一段增量追加到块里的字符串字段（字段不存在时从空串开始）
fn append(block: &mut serde_json::Value, field: &str, part: Option<&serde_json::Value>) {
    let part = part.and_then(serde_json::Value::as_str).unwrap_or_default();
    let current = block.get(field).and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
    block[field] = serde_json::Value::String(format!("{current}{part}"));
}

/// 剥掉 system 文本开头的 Claude Code 计费头：`cch=` 值每次请求都变，
/// 带进上游会让前缀缓存失效。只剥开头一行，正文里再出现的不动。
pub(crate) fn strip_leading_anthropic_billing_header(text: &str) -> &str {
    const PREFIX: &str = "x-anthropic-billing-header:";
    if !text.starts_with(PREFIX) {
        return text;
    }
    let Some(line_end) = text.bytes().position(|byte| byte == b'\n' || byte == b'\r') else {
        return "";
    };
    let bytes = text.as_bytes();
    let mut rest_start = line_end + 1;
    if bytes[line_end] == b'\r' && bytes.get(line_end + 1) == Some(&b'\n') {
        rest_start += 1;
    }
    let rest = &text[rest_start..];
    if let Some(stripped) = rest.strip_prefix("\r\n") {
        stripped
    } else if let Some(stripped) = rest.strip_prefix('\n') {
        stripped
    } else if let Some(stripped) = rest.strip_prefix('\r') {
        stripped
    } else {
        rest
    }
}

/// 把 Anthropic 纯文本文档块渲染成提示词文本（上游没有文本文档部件时用）
pub(crate) fn anthropic_text_document_as_text(block: &serde_json::Value) -> Option<String> {
    use serde_json::Value;
    let source = block.get("source")?;
    if source.get("type").and_then(Value::as_str) != Some("text") {
        return None;
    }
    let data = source.get("data").and_then(Value::as_str)?;
    let title = block
        .get("title")
        .or_else(|| block.get("filename"))
        .and_then(Value::as_str)
        .filter(|title| !title.is_empty());
    let open = match title {
        Some(title) => format!("<document title=\"{title}\">\n"),
        None => "<document>\n".to_string(),
    };
    let separator = if data.ends_with('\n') || data.is_empty() { "" } else { "\n" };
    Some(format!("{open}{data}{separator}</document>"))
}

/// 检测 OpenAI o 系列推理模型（o1、o3、o4-mini…）
fn is_openai_o_series(model: &str) -> bool {
    model.len() > 1
        && model.starts_with('o')
        && model.as_bytes().get(1).is_some_and(|b| b.is_ascii_digit())
}

/// 模型是否支持 `reasoning.effort` / `reasoning_effort`：o 系列、gpt-5 及以后
pub(crate) fn supports_reasoning_effort(model: &str) -> bool {
    let normalized = model.to_ascii_lowercase();
    is_openai_o_series(&normalized)
        || normalized
            .strip_prefix("gpt-")
            .and_then(|rest| rest.chars().next())
            .is_some_and(|c| c.is_ascii_digit() && c >= '5')
}

/// gpt-5.6 及以后（含 sol / terra / luna / astra 变体）支持独立的 `max` 档位
fn supports_max_reasoning_effort(model: &str) -> bool {
    let normalized = model.to_ascii_lowercase();
    let Some(rest) = normalized.strip_prefix("gpt-") else {
        return false;
    };
    let (version, variant) = rest.split_once('-').unwrap_or((rest, ""));
    if !matches!(variant, "" | "sol" | "terra" | "luna" | "astra") {
        return false;
    }
    let (major, minor) = version.split_once('.').unwrap_or((version, "0"));
    match (major.parse::<u32>(), minor.parse::<u32>()) {
        (Ok(major), Ok(minor)) => major > 5 || (major == 5 && minor >= 6),
        _ => false,
    }
}

/// 由 Anthropic 请求推出 reasoning effort：
/// 1. 显式 `output_config.effort`（thinking 关闭时降到 `low`）；
/// 2. 否则按 `thinking`：adaptive → xhigh，enabled 按预算分档，disabled / 缺省 → 不写。
/// 最后按模型钳制（`gpt-5-pro` 只接受 high）。
pub(crate) fn resolve_reasoning_effort(body: &serde_json::Value) -> Option<&'static str> {
    use serde_json::Value;
    let model = body.get("model").and_then(Value::as_str).unwrap_or_default();

    let requested = 'effort: {
        if let Some(effort) = body.pointer("/output_config/effort").and_then(Value::as_str) {
            let mapped = match effort {
                "low" => Some("low"),
                "medium" => Some("medium"),
                "high" => Some("high"),
                "xhigh" => Some("xhigh"),
                "max" if supports_max_reasoning_effort(model) => Some("max"),
                "max" => Some("xhigh"),
                _ => None,
            };
            let thinking_off = matches!(
                body.pointer("/thinking/type").and_then(Value::as_str),
                None | Some("disabled")
            );
            break 'effort if thinking_off { mapped.map(|_| "low") } else { mapped };
        }
        effort_from_thinking(body)
    }?;

    let normalized = model.to_ascii_lowercase();
    if normalized == "gpt-5-pro" || normalized.starts_with("gpt-5-pro-") {
        return Some("high");
    }
    let is_gpt_pro = normalized.starts_with("gpt-") && (normalized.ends_with("-pro") || normalized.contains("-pro-"));
    if is_gpt_pro && requested == "low" {
        return Some("medium");
    }
    Some(requested)
}

/// `thinking` 单独隐含的 effort：adaptive → xhigh，enabled 按预算分档，其余 → 不写
pub(crate) fn effort_from_thinking(body: &serde_json::Value) -> Option<&'static str> {
    use serde_json::Value;
    let thinking = body.get("thinking")?;
    match thinking.get("type").and_then(Value::as_str) {
        Some("adaptive") => Some("xhigh"),
        Some("enabled") => match thinking.get("budget_tokens").and_then(Value::as_u64) {
            Some(b) if b < 4_000 => Some("low"),
            Some(b) if b < 16_000 => Some("medium"),
            Some(_) => Some("high"),
            None => Some("high"),
        },
        _ => None,
    }
}

/// 清理工具参数 schema：根节点补 `type: object`，去掉上游不认的 `format: uri`
pub(crate) fn clean_schema(schema: serde_json::Value) -> serde_json::Value {
    use serde_json::{json, Value};
    fn inner(mut schema: Value, is_root: bool) -> Value {
        if let Some(obj) = schema.as_object_mut() {
            let missing_type = is_root && !obj.contains_key("type");
            if missing_type {
                obj.insert("type".to_string(), json!("object"));
            }
            if missing_type && !obj.contains_key("properties") {
                obj.insert("properties".to_string(), json!({}));
            }
            if obj.get("format").and_then(Value::as_str) == Some("uri") {
                obj.remove("format");
            }
            if let Some(properties) = obj.get_mut("properties").and_then(Value::as_object_mut) {
                for value in properties.values_mut() {
                    *value = inner(value.take(), false);
                }
            }
            if let Some(items) = obj.get_mut("items") {
                *items = inner(items.take(), false);
            }
        }
        schema
    }
    inner(schema, true)
}

/// 键排序后的紧凑 JSON 串：让同一工具入参每次序列化结果一致，利于上游前缀缓存
pub(crate) fn canonical_json_string(value: &serde_json::Value) -> String {
    let mut sorted = value.clone();
    sorted.sort_all_objects();
    sorted.to_string()
}
