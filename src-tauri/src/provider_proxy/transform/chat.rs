//! Anthropic Messages ↔ OpenAI Chat Completions。
//!
//! 精简移植自 cc-switch v4.0.58 的 `proxy/providers/transform.rs`（请求）与
//! `proxy/providers/streaming.rs`（流式响应）（MIT，Copyright (c) 2025 Jason Young，
//! 见 `third_party/cc-switch/`）。
//!
//! 未移植：tool 结果里的图片挪到 user 消息（tool_media）、正文内联 `<think>` 拆分、
//! Mistral 分段 content 的 thinking 部件、Copilot 无限空白参数中止、旧版 `function_call`。
//! 与上游的差异：thinking 块带本信封签名，回放成 assistant 消息的 `reasoning_content`。

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::reasoning_bridge::{decode_openai_reasoning_item, encode_openai_reasoning_item, reasoning_summary_text};
use super::{
    anthropic_event, anthropic_text_document_as_text, canonical_json_string, clean_schema, resolve_reasoning_effort,
    strip_leading_anthropic_billing_header, supports_reasoning_effort, BridgeError, BridgeOutput, SseEvent,
    SseSplitter, StreamBridge,
};

/// tool_result 出错时放在工具输出最前面的标记（Chat 的 tool 消息没有 is_error 字段）
pub const TOOL_RESULT_ERROR_MARKER: &str = "[ccbox:tool-result-error]";

// ==================== 请求方向 ====================

fn system_text(system: &Value) -> Option<String> {
    if let Some(text) = system.as_str() {
        let text = strip_leading_anthropic_billing_header(text);
        return (!text.is_empty()).then(|| text.to_string());
    }
    let parts: Vec<&str> = system
        .as_array()?
        .iter()
        .filter_map(|msg| msg.get("text").and_then(Value::as_str))
        .map(strip_leading_anthropic_billing_header)
        .filter(|text| !text.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

fn has_http_url_scheme(value: &str) -> bool {
    value.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://"))
        || value.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://"))
}

/// Anthropic 图片块 → Chat 的 `image_url` 部件（与 responses.rs 的图片转换同源，输出形状不同）
fn image_part(block: &Value) -> Option<Value> {
    let source = block.get("source")?;
    let url = match source.get("type").and_then(Value::as_str) {
        Some("url") => source.get("url").and_then(Value::as_str).filter(|u| has_http_url_scheme(u))?.to_string(),
        Some("base64") | None => {
            let data = source.get("data").and_then(Value::as_str)?;
            if data.is_empty() {
                return None;
            }
            let media_type = source.get("media_type").and_then(Value::as_str).unwrap_or("image/png");
            format!("data:{media_type};base64,{data}")
        }
        _ => return None,
    };
    Some(json!({ "type": "image_url", "image_url": { "url": url } }))
}

/// tool_result 内容 → tool 消息的字符串（多段文本用换行拼接；出错时前置标记）
fn tool_result_text(block: &Value) -> String {
    let content = block.get("content");
    let body = match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    };
    if block.get("is_error").and_then(Value::as_bool) == Some(true) {
        format!("{TOOL_RESULT_ERROR_MARKER}\n{body}")
    } else {
        body
    }
}

/// Anthropic thinking 块里由本桥接写入的推理文本；别的来源的签名解不出，返回 None
fn replayed_reasoning(block: &Value) -> Option<String> {
    if block.get("type").and_then(Value::as_str) != Some("thinking") {
        return None;
    }
    let item = decode_openai_reasoning_item(block.get("signature")?.as_str()?)?;
    let text = reasoning_summary_text(&item);
    (!text.is_empty()).then(|| text)
}

/// 转换一条消息（可能产生多条：tool_result 各成一条 tool 消息）
fn convert_message(role: &str, content: Option<&Value>) -> Vec<Value> {
    let Some(content) = content else {
        return vec![json!({ "role": role, "content": null })];
    };
    if let Some(text) = content.as_str() {
        return vec![json!({ "role": role, "content": text })];
    }
    let Some(blocks) = content.as_array() else {
        return vec![json!({ "role": role, "content": content })];
    };

    let mut result = Vec::new();
    let mut content_parts: Vec<Value> = Vec::new();
    let mut tool_calls: Vec<Value> = Vec::new();
    let mut reasoning_parts: Vec<String> = Vec::new();

    for block in blocks {
        match block.get("type").and_then(Value::as_str).unwrap_or("") {
            "text" => {
                if let Some(text) = block.get("text").and_then(Value::as_str) {
                    content_parts.push(json!({ "type": "text", "text": text }));
                }
            }
            "image" => {
                if let Some(image) = image_part(block) {
                    content_parts.push(image);
                }
            }
            "document" => {
                if let Some(text) = anthropic_text_document_as_text(block) {
                    content_parts.push(json!({ "type": "text", "text": text }));
                }
            }
            "tool_use" => {
                let input = block.get("input").cloned().unwrap_or(json!({}));
                tool_calls.push(json!({
                    "id": block.get("id").and_then(Value::as_str).unwrap_or(""),
                    "type": "function",
                    "function": {
                        "name": block.get("name").and_then(Value::as_str).unwrap_or(""),
                        "arguments": canonical_json_string(&input)
                    }
                }));
            }
            "tool_result" => result.push(json!({
                "role": "tool",
                "tool_call_id": block.get("tool_use_id").and_then(Value::as_str).unwrap_or(""),
                "content": tool_result_text(block)
            })),
            "thinking" => {
                if let Some(text) = replayed_reasoning(block) {
                    reasoning_parts.push(text);
                }
            }
            _ => {}
        }
    }

    if !content_parts.is_empty() || !tool_calls.is_empty() {
        let mut msg = json!({ "role": role });
        if content_parts.is_empty() {
            msg["content"] = Value::Null;
        } else if let [single] = content_parts.as_slice() {
            // 单 text 部件简化成纯字符串
            msg["content"] = single.get("text").cloned().unwrap_or_else(|| json!(content_parts));
        } else {
            msg["content"] = json!(content_parts);
        }
        if !tool_calls.is_empty() {
            msg["tool_calls"] = json!(tool_calls);
        }
        // 只有 reasoning、后面没有同轮内容 / 工具调用的消息不回放（上面已经不产出这条消息）
        if role == "assistant" && !reasoning_parts.is_empty() {
            msg["reasoning_content"] = json!(reasoning_parts.join("\n"));
        }
        result.push(msg);
    }
    result
}

/// 是否是 Anthropic 托管的服务端工具（web_search_20250305 / web_fetch_… / code_execution_…）。与 responses.rs 同源
fn is_anthropic_server_tool(tool: &Value) -> bool {
    tool.get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t != "custom" && t.contains('_'))
}

fn map_tool_choice(tool_choice: &Value, function_tool_names: &[&str]) -> Value {
    match tool_choice {
        Value::String(s) => match s.as_str() {
            "any" => json!("required"),
            _ => json!(s),
        },
        Value::Object(obj) => match obj.get("type").and_then(Value::as_str) {
            Some("any") => json!("required"),
            Some("auto") => json!("auto"),
            Some("none") => json!("none"),
            Some("tool") => {
                let name = obj.get("name").and_then(Value::as_str).unwrap_or("");
                // 强制一个已被过滤掉的工具会让上游 400，退回 auto
                if function_tool_names.contains(&name) {
                    json!({ "type": "function", "function": { "name": name } })
                } else {
                    json!("auto")
                }
            }
            _ => tool_choice.clone(),
        },
        _ => tool_choice.clone(),
    }
}

/// 会话中途的 `role: system` 消息原位降级成 user：上游会把所有 system 挪到最前面，
/// 每轮追加的 system 会改写请求开头、让前缀缓存整段失效。开头的连续 system 保持不动；
/// 夹在 assistant tool_calls 与 tool 结果之间的 system 挪到结果之后（两者必须相邻）
fn demote_mid_conversation_system_messages(result: &mut Value) {
    let Some(messages) = result.get_mut("messages").and_then(Value::as_array_mut) else {
        return;
    };
    let is_system = |m: &Value| m.get("role").and_then(Value::as_str) == Some("system");
    let leading = messages.iter().take_while(|m| is_system(m)).count();
    if !messages[leading..].iter().any(is_system) {
        return;
    }

    let tail = messages.split_off(leading);
    let mut deferred = Vec::new();
    for mut message in tail {
        if is_system(&message) {
            let empty = match message.get("content") {
                None | Some(Value::Null) => true,
                Some(Value::String(text)) => text.is_empty(),
                Some(Value::Array(parts)) => parts.is_empty(),
                Some(_) => false,
            };
            if !empty {
                message["role"] = json!("user");
                deferred.push(message);
            }
            continue;
        }
        if message.get("role").and_then(Value::as_str) != Some("tool") {
            messages.append(&mut deferred);
        }
        messages.push(message);
    }
    messages.append(&mut deferred);
}

/// Anthropic Messages 请求体 → Chat Completions 请求体（纯结构转换，模型名原样）
pub fn chat_request(body: Value) -> Value {
    let mut result = json!({});
    let model = body.get("model").and_then(Value::as_str).unwrap_or("");
    if let Some(model) = body.get("model").and_then(Value::as_str) {
        result["model"] = json!(model);
    }

    let mut messages: Vec<Value> = Vec::new();
    if let Some(text) = body.get("system").and_then(system_text) {
        messages.push(json!({ "role": "system", "content": text }));
    }
    if let Some(msgs) = body.get("messages").and_then(Value::as_array) {
        for msg in msgs {
            let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
            messages.extend(convert_message(role, msg.get("content")));
        }
    }
    result["messages"] = json!(messages);
    demote_mid_conversation_system_messages(&mut result);

    // o 系列推理模型只认 max_completion_tokens
    let is_o_series = model.len() > 1 && model.starts_with('o') && model.as_bytes()[1].is_ascii_digit();
    if let Some(v) = body.get("max_tokens") {
        result[if is_o_series { "max_completion_tokens" } else { "max_tokens" }] = v.clone();
    }
    for (from, to) in [("temperature", "temperature"), ("top_p", "top_p"), ("stop_sequences", "stop"), ("stream", "stream")] {
        if let Some(v) = body.get(from) {
            result[to] = v.clone();
        }
    }
    // 流式请求必须显式要 usage，否则 OpenAI 兼容上游不在流里给 token 数
    if result.get("stream").and_then(Value::as_bool) == Some(true) {
        result["stream_options"] = json!({ "include_usage": true });
    }

    if supports_reasoning_effort(model) {
        if let Some(effort) = resolve_reasoning_effort(&body) {
            result["reasoning_effort"] = json!(effort);
        }
    }

    let mut function_tool_names: Vec<&str> = Vec::new();
    if let Some(tools) = body.get("tools").and_then(Value::as_array) {
        let openai_tools: Vec<Value> = tools
            .iter()
            .filter(|t| !is_anthropic_server_tool(t) && t.get("type").and_then(Value::as_str) != Some("BatchTool"))
            .map(|t| {
                let name = t.get("name").and_then(Value::as_str).unwrap_or("");
                function_tool_names.push(name);
                let mut function = json!({ "name": name });
                // 缺 description 省略而不是输出 null：严格上游收到 null 会拒绝整个请求
                if let Some(description) = t.get("description").filter(|d| !d.is_null()) {
                    function["description"] = description.clone();
                }
                function["parameters"] = clean_schema(t.get("input_schema").cloned().unwrap_or(json!({})));
                json!({ "type": "function", "function": function })
            })
            .collect();
        if !openai_tools.is_empty() {
            result["tools"] = json!(openai_tools);
        }
    }
    if let Some(v) = body.get("tool_choice") {
        result["tool_choice"] = map_tool_choice(v, &function_tool_names);
    }

    result
}

// ==================== 响应方向 ====================

fn tokens(value: Option<&Value>) -> Option<u64> {
    match value {
        Some(Value::String(s)) => s.trim().parse::<u64>().ok(),
        Some(v) => v.as_u64(),
        None => None,
    }
}

/// 缓存读取数：Anthropic 风格直传字段 → OpenAI 标准嵌套字段 → DeepSeek 文档化字段；
/// 显式 0 按未上报处理继续向后找（部分中转把靠前字段硬编码成 0）
fn cache_read_tokens(usage: &Value) -> u64 {
    tokens(usage.get("cache_read_input_tokens"))
        .filter(|t| *t > 0)
        .or_else(|| tokens(usage.pointer("/prompt_tokens_details/cached_tokens")).filter(|t| *t > 0))
        .or_else(|| tokens(usage.get("prompt_cache_hit_tokens")).filter(|t| *t > 0))
        .unwrap_or(0)
}

fn cache_creation_tokens(usage: &Value) -> u64 {
    tokens(usage.get("cache_creation_input_tokens"))
        .or_else(|| tokens(usage.pointer("/prompt_tokens_details/cache_write_tokens")).filter(|t| *t > 0))
        .unwrap_or(0)
}

/// OpenAI 的 prompt_tokens 含缓存，Anthropic 的 input_tokens 不含：三桶互斥
fn usage_json(usage: &Value) -> Value {
    let cached = cache_read_tokens(usage);
    let creation = cache_creation_tokens(usage);
    let input = tokens(usage.get("prompt_tokens")).unwrap_or(0).saturating_sub(cached).saturating_sub(creation);
    let mut out = json!({ "input_tokens": input, "output_tokens": tokens(usage.get("completion_tokens")).unwrap_or(0) });
    if cached > 0 {
        out["cache_read_input_tokens"] = json!(cached);
    }
    if creation > 0 {
        out["cache_creation_input_tokens"] = json!(creation);
    }
    out
}

fn default_usage() -> Value {
    json!({ "input_tokens": 0, "output_tokens": 0 })
}

fn has_any_tokens(usage: &Value) -> bool {
    tokens(usage.get("prompt_tokens")).unwrap_or(0) > 0
        || tokens(usage.get("completion_tokens")).unwrap_or(0) > 0
        || cache_read_tokens(usage) > 0
        || cache_creation_tokens(usage) > 0
}

fn map_stop_reason(finish_reason: &str) -> &'static str {
    match finish_reason {
        "tool_calls" | "function_call" => "tool_use",
        "length" => "max_tokens",
        _ => "end_turn",
    }
}

/// 上游 error 对象 → 稳定错误（说明带上游 message，截断；不含地址 / 密钥）
fn upstream_error(body: &Value) -> Option<BridgeError> {
    let error = body.get("error")?.as_object()?;
    if error.is_empty() {
        return None;
    }
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| error.get("type").and_then(Value::as_str))
        .unwrap_or("upstream returned an error");
    let detail: String = message.chars().take(300).collect();
    Some(BridgeError::new("upstream.error_event", format!("upstream error: {detail}")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    Text,
    Thinking,
}

/// 当前开着的 thinking / text 块
struct OpenBlock {
    index: u32,
    kind: BlockKind,
    /// thinking 块累计的文本：关块时写进签名信封
    thinking: String,
}

/// 按 OpenAI 的 `tool_calls[].index` 聚合的工具调用
struct ToolBlock {
    anthropic_index: u32,
    id: String,
    name: String,
    started: bool,
    /// id / name 到齐之前收到的参数分片
    pending_args: String,
}

/// Chat Completions SSE → Anthropic Messages SSE 的推送式桥接
pub struct ChatStreamBridge {
    splitter: SseSplitter,
    requested_model: String,
    out: String,
    /// 最近一条 content_block_stop：攒到下一帧再发
    held_stop: Option<String>,
    done: bool,
    message_started: bool,
    message_id: String,
    next_index: u32,
    block: Option<OpenBlock>,
    tools: BTreeMap<usize, ToolBlock>,
    /// 仍开着的工具块（anthropic index，升序）
    open_tool_indices: Vec<u32>,
    /// 首个 finish_reason 映射出的 stop_reason；后续重复的 finish_reason 不再改它
    pending_finish: Option<&'static str>,
    latest_usage: Option<Value>,
}

impl ChatStreamBridge {
    pub fn new(requested_model: &str) -> Self {
        Self {
            splitter: SseSplitter::default(),
            requested_model: requested_model.to_string(),
            out: String::new(),
            held_stop: None,
            done: false,
            message_started: false,
            message_id: String::new(),
            next_index: 0,
            block: None,
            tools: BTreeMap::new(),
            open_tool_indices: Vec::new(),
            pending_finish: None,
            latest_usage: None,
        }
    }

    /// 发一帧：先放出攒着的 stop，保证 stop 总是紧贴下一帧
    fn emit(&mut self, event: &str, data: Value) {
        if let Some(held) = self.held_stop.take() {
            self.out.push_str(&held);
        }
        self.out.push_str(&anthropic_event(event, &data));
    }

    fn emit_stop(&mut self, index: u32) {
        let stop = anthropic_event("content_block_stop", &json!({ "type": "content_block_stop", "index": index }));
        if let Some(held) = self.held_stop.replace(stop) {
            self.out.push_str(&held);
        }
    }

    /// 关掉当前 thinking / text 块；thinking 块关之前补签名（信封里带累计的推理文本）
    fn close_block(&mut self) {
        if let Some(block) = self.block.take() {
            if block.kind == BlockKind::Thinking {
                let item = json!({
                    "type": "reasoning",
                    "summary": [],
                    "content": [ { "type": "reasoning_text", "text": block.thinking } ]
                });
                let signature = encode_openai_reasoning_item(&item).unwrap_or_default();
                self.emit(
                    "content_block_delta",
                    json!({ "type": "content_block_delta", "index": block.index, "delta": { "type": "signature_delta", "signature": signature } }),
                );
            }
            self.emit_stop(block.index);
        }
    }

    /// 文本 / 推理增量：类型切换时先关旧块再开新块
    fn non_tool_delta(&mut self, kind: BlockKind, delta: &str) {
        if self.block.as_ref().map(|b| b.kind) != Some(kind) {
            self.close_block();
            let index = self.next_index;
            self.next_index += 1;
            let content_block = match kind {
                BlockKind::Thinking => json!({ "type": "thinking", "thinking": "" }),
                BlockKind::Text => json!({ "type": "text", "text": "" }),
            };
            self.emit(
                "content_block_start",
                json!({ "type": "content_block_start", "index": index, "content_block": content_block }),
            );
            self.block = Some(OpenBlock { index, kind, thinking: String::new() });
        }
        let block = self.block.as_mut().expect("block just opened");
        let block_index = block.index;
        let delta_json = match kind {
            BlockKind::Thinking => {
                block.thinking.push_str(delta);
                json!({ "type": "thinking_delta", "thinking": delta })
            }
            BlockKind::Text => json!({ "type": "text_delta", "text": delta }),
        };
        self.emit("content_block_delta", json!({ "type": "content_block_delta", "index": block_index, "delta": delta_json }));
    }

    /// 关掉所有仍开着的工具块（按 index 升序）
    fn close_open_tools(&mut self) {
        for index in std::mem::take(&mut self.open_tool_indices) {
            self.emit_stop(index);
        }
    }

    /// 首个带 choice 的 chunk 到达时发 message_start（id 取上游的，model 用客户端请求的）
    fn ensure_message_start(&mut self, chunk: &Value) {
        if self.message_started {
            return;
        }
        if self.message_id.is_empty() {
            self.message_id = chunk.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        }
        let mut start_usage = default_usage();
        if let Some(usage) = chunk.get("usage").filter(|u| u.is_object()) {
            start_usage = usage_json(usage);
            start_usage["output_tokens"] = json!(0);
        }
        self.emit(
            "message_start",
            json!({
                "type": "message_start",
                "message": {
                    "id": self.message_id,
                    "type": "message",
                    "role": "assistant",
                    "model": self.requested_model,
                    "content": [],
                    "usage": start_usage
                }
            }),
        );
        self.message_started = true;
    }

    fn handle_tool_call(&mut self, tool_call: &Value, position: usize) {
        let index = tool_call.get("index").and_then(Value::as_u64).unwrap_or(position as u64) as usize;
        let function = tool_call.get("function");
        let id = tool_call.get("id").and_then(Value::as_str).unwrap_or("");
        let name = function.and_then(|f| f.get("name")).and_then(Value::as_str).unwrap_or("");
        let arguments = match function.and_then(|f| f.get("arguments")) {
            Some(Value::String(s)) => Some(s.clone()),
            Some(Value::Null) | None => None,
            Some(other) => Some(canonical_json_string(other)),
        };

        let ( anthropic_index, call_id, call_name, start, pending_after_start, immediate_delta ) = {
            let state = self
                .tools
                .entry(index)
                .or_insert_with(|| ToolBlock {
                    anthropic_index: {
                        let index = self.next_index;
                        self.next_index += 1;
                        index
                    },
                    id: String::new(),
                    name: String::new(),
                    started: false,
                    pending_args: String::new(),
                });
            if !id.is_empty() {
                state.id = id.to_string();
            }
            if !name.is_empty() {
                state.name = name.to_string();
            }
            // id 与 name 到齐才开块：tool_use 的 content_block_start 必须带完整的 id 和 name
            let start = !state.started && !state.id.is_empty() && !state.name.is_empty();
            if start {
                state.started = true;
            }
            let pending_after_start = if start && !state.pending_args.is_empty() {
                Some(std::mem::take(&mut state.pending_args))
            } else {
                None
            };
            let immediate_delta = arguments.filter(|a| !a.is_empty()).and_then(|args| {
                if state.started {
                    Some(args)
                } else {
                    state.pending_args.push_str(&args);
                    None
                }
            });
            (state.anthropic_index, state.id.clone(), state.name.clone(), start, pending_after_start, immediate_delta)
        };

        if start {
            self.open_tool_indices.push(anthropic_index);
            self.open_tool_indices.sort_unstable();
            self.emit(
                "content_block_start",
                json!({
                    "type": "content_block_start",
                    "index": anthropic_index,
                    "content_block": { "type": "tool_use", "id": call_id, "name": call_name }
                }),
            );
        }
        for args in [pending_after_start, immediate_delta].into_iter().flatten() {
            self.emit(
                "content_block_delta",
                json!({ "type": "content_block_delta", "index": anthropic_index, "delta": { "type": "input_json_delta", "partial_json": args } }),
            );
        }
    }

    /// 首个非空 finish_reason：关块、补开迟到的工具块、缓存 stop_reason。
    /// 有的上游会连发多个带 finish_reason 的 chunk，只认第一个（重复的 message_delta 会让 Claude Code 断连）
    fn handle_finish(&mut self, finish_reason: &str) {
        self.close_block();

        // 参数 / id 到达顺序颠倒、到 finish 还没开块的工具：用占位 id / name 补开
        let mut late_starts: Vec<(u32, String, String, String)> = Vec::new();
        for (tool_index, state) in self.tools.iter_mut() {
            if state.started || (state.pending_args.is_empty() && state.id.is_empty() && state.name.is_empty()) {
                continue;
            }
            state.started = true;
            late_starts.push((
                state.anthropic_index,
                if state.id.is_empty() { format!("tool_call_{tool_index}") } else { state.id.clone() },
                if state.name.is_empty() { "unknown_tool".to_string() } else { state.name.clone() },
                std::mem::take(&mut state.pending_args),
            ));
        }
        late_starts.sort_unstable_by_key(|(index, _, _, _)| *index);
        for (index, id, name, pending) in late_starts {
            self.open_tool_indices.push(index);
            self.emit(
                "content_block_start",
                json!({ "type": "content_block_start", "index": index, "content_block": { "type": "tool_use", "id": id, "name": name } }),
            );
            if !pending.is_empty() {
                self.emit(
                    "content_block_delta",
                    json!({ "type": "content_block_delta", "index": index, "delta": { "type": "input_json_delta", "partial_json": pending } }),
                );
            }
        }
        self.open_tool_indices.sort_unstable();
        self.close_open_tools();

        if self.pending_finish.is_none() {
            self.pending_finish = Some(map_stop_reason(finish_reason));
        }
    }

    fn handle_chunk(&mut self, chunk: &Value) -> Result<(), BridgeError> {
        if let Some(error) = upstream_error(chunk) {
            return Err(error);
        }
        if let Some(usage) = chunk.get("usage").filter(|u| u.is_object()) {
            // 全 0 的 usage 不覆盖已经拿到的真实值
            if has_any_tokens(usage) || self.latest_usage.is_none() {
                self.latest_usage = Some(usage_json(usage));
            }
        }
        let Some(choice) = chunk.get("choices").and_then(Value::as_array).and_then(|c| c.first()) else {
            return Ok(());
        };
        self.ensure_message_start(chunk);

        let delta = choice.get("delta");
        let string_field = |key: &str| delta.and_then(|d| d.get(key)).and_then(Value::as_str).filter(|s| !s.is_empty());

        // 上游在输出正文时常带空的 reasoning_content：空值不开块，否则 text / thinking 被反复关闭重开
        if let Some(reasoning) = string_field("reasoning_content").or_else(|| string_field("reasoning")) {
            self.non_tool_delta(BlockKind::Thinking, reasoning);
        }
        match delta.and_then(|d| d.get("content")) {
            Some(Value::String(text)) if !text.is_empty() => self.non_tool_delta(BlockKind::Text, text),
            Some(Value::Array(parts)) => {
                for part in parts {
                    let text = part.get("text").and_then(Value::as_str).unwrap_or("");
                    if text.is_empty() {
                        continue;
                    }
                    match part.get("type").and_then(Value::as_str) {
                        Some("thinking") => self.non_tool_delta(BlockKind::Thinking, text),
                        _ => self.non_tool_delta(BlockKind::Text, text),
                    }
                }
            }
            _ => {}
        }

        if let Some(tool_calls) = delta.and_then(|d| d.get("tool_calls")).and_then(Value::as_array) {
            if !tool_calls.is_empty() {
                // 工具块不能与 thinking / text 块交叠
                self.close_block();
                for (position, tool_call) in tool_calls.iter().enumerate() {
                    self.handle_tool_call(tool_call, position);
                }
            }
        }

        if let Some(finish_reason) = choice.get("finish_reason").and_then(Value::as_str).filter(|r| !r.is_empty()) {
            self.handle_finish(finish_reason);
        }
        Ok(())
    }

    /// 终止：补关仍开着的块，发 message_delta（带完整 usage）与 message_stop
    fn terminate(&mut self) -> Result<(), BridgeError> {
        if !self.message_started {
            // 一个带 choice 的 chunk 都没有：没有 message 可发
            return Err(BridgeError::new("upstream.empty_response", "upstream returned no message"));
        }
        self.close_block();
        self.close_open_tools();
        let stop_reason = self.pending_finish.unwrap_or("end_turn");
        let usage = self.latest_usage.clone().unwrap_or_else(default_usage);
        self.emit(
            "message_delta",
            json!({ "type": "message_delta", "delta": { "stop_reason": stop_reason, "stop_sequence": null }, "usage": usage }),
        );
        self.emit("message_stop", json!({ "type": "message_stop" }));
        self.done = true;
        Ok(())
    }

    fn process_events(&mut self, events: Vec<SseEvent>) -> Option<BridgeError> {
        for event in events {
            let data = event.data.trim();
            if data == "[DONE]" {
                // [DONE] 是终止标记：其后的内容不再读
                return self.terminate().err();
            }
            let Ok(chunk) = serde_json::from_str::<Value>(data) else {
                continue;
            };
            if let Err(error) = self.handle_chunk(&chunk) {
                return Some(error);
            }
        }
        None
    }

    /// 取走本次产出。正常情况下攒着的 stop 继续攒（等下一帧）；
    /// 出错时先放出它——已经完成的块要先关掉，再发 error 事件
    fn take_output(&mut self, failed: Option<BridgeError>) -> BridgeOutput {
        let mut text = std::mem::take(&mut self.out);
        match failed {
            Some(error) => {
                self.done = true;
                if let Some(held) = self.held_stop.take() {
                    text.push_str(&held);
                }
                let failed = BridgeOutput::failed(error);
                text.push_str(&failed.text);
                BridgeOutput { text, error: failed.error }
            }
            None => BridgeOutput::ok(text),
        }
    }
}

impl StreamBridge for ChatStreamBridge {
    fn push(&mut self, chunk: &[u8]) -> BridgeOutput {
        if self.done {
            return BridgeOutput::default();
        }
        let events = self.splitter.push(chunk);
        let failed = self.process_events(events);
        self.take_output(failed)
    }

    fn finish(&mut self) -> BridgeOutput {
        if self.done {
            return BridgeOutput::default();
        }
        let events = self.splitter.finish();
        let failed = match self.process_events(events) {
            Some(error) => Some(error),
            None if self.done => None,
            // 上游没发 [DONE] 就断了
            None if !self.message_started => Some(BridgeError::new("upstream.empty_response", "upstream returned no message")),
            None if self.pending_finish.is_none() && (!self.open_tool_indices.is_empty() || self.block.as_ref().is_some_and(|b| b.kind == BlockKind::Thinking)) => {
                // 没有 finish_reason 时工具 / thinking 块悬空：不伪成功
                Some(BridgeError::new("upstream.stream_truncated", "upstream stream ended inside a tool or thinking block"))
            }
            None => self.terminate().err(),
        };
        self.take_output(failed)
    }

    /// 上游忽略 stream、返回完整 JSON：拆成等价的 delta chunk 走同一条流式路径
    fn json_body(&mut self, body: &Value) -> BridgeOutput {
        if self.done {
            return BridgeOutput::default();
        }
        let failed = (|| -> Result<(), BridgeError> {
            if let Some(error) = upstream_error(body) {
                return Err(error);
            }
            let choice = body
                .pointer("/choices/0")
                .ok_or_else(|| BridgeError::new("upstream.invalid_response", "upstream response has no choices"))?;
            let message = choice.get("message").unwrap_or(&Value::Null);
            let mut delta = json!({});
            if let Some(reasoning) = message.get("reasoning_content").and_then(Value::as_str).filter(|r| !r.is_empty()) {
                delta["reasoning_content"] = json!(reasoning);
            }
            if let Some(content) = message.get("content") {
                delta["content"] = content.clone();
            }
            if let Some(tool_calls) = message.get("tool_calls").and_then(Value::as_array) {
                let calls: Vec<Value> = tool_calls
                    .iter()
                    .enumerate()
                    .map(|(position, call)| {
                        let mut call = call.clone();
                        if call.get("index").is_none() {
                            call["index"] = json!(position);
                        }
                        call
                    })
                    .collect();
                delta["tool_calls"] = json!(calls);
            }
            let mut first = json!({ "id": body.get("id").cloned().unwrap_or(Value::Null), "choices": [ { "index": 0, "delta": delta, "finish_reason": null } ] });
            if let Some(usage) = body.get("usage") {
                first["usage"] = usage.clone();
            }
            self.handle_chunk(&first)?;
            let finish_reason = choice.get("finish_reason").and_then(Value::as_str).filter(|r| !r.is_empty());
            let stop_reason = match finish_reason {
                Some(reason) => reason.to_string(),
                // 没给 finish_reason 但有工具调用：按工具调用结束
                None if message.get("tool_calls").and_then(Value::as_array).is_some_and(|c| !c.is_empty()) => "tool_calls".to_string(),
                None => "stop".to_string(),
            };
            self.handle_chunk(&json!({ "choices": [ { "index": 0, "delta": {}, "finish_reason": stop_reason } ] }))?;
            let mut last = json!({ "choices": [] });
            if let Some(usage) = body.get("usage") {
                last["usage"] = usage.clone();
            }
            self.handle_chunk(&last)?;
            self.terminate()
        })()
        .err();
        self.take_output(failed)
    }
}
