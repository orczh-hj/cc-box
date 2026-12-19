//! OpenAI Responses SSE → Anthropic Messages SSE。
//!
//! Responses 是命名事件的生命周期模型：
//! `response.created → output_item.added → content_part.added → output_text.delta
//! → content_part.done → output_item.done → response.completed`，
//! 这里用一台推送式状态机把它翻成 Anthropic 的事件序列。
//!
//! 精简移植自 cc-switch v4.0.58 `proxy/providers/streaming_responses.rs`
//! （MIT，Copyright (c) 2025 Jason Young，见 `third_party/cc-switch/`）。
//! 未移植：托管 WebSearch 桥接与引用标注缓冲、`Read` 工具参数改写、ping。

use std::collections::HashMap;

use serde_json::{json, Value};

use super::reasoning_bridge::{
    anthropic_block_from_openai_reasoning_item, encode_openai_reasoning_item,
    reasoning_summary_text,
};
use super::{
    anthropic_error_event, anthropic_event, canonical_json_string, BridgeError, BridgeOutput,
    SseEvent, SseSplitter, StreamBridge,
};

/// 上游把完整 JSON 文档当流体推过来时的体积上限（防御失控网关）
const MAX_RAW_JSON_BYTES: usize = 64 * 1024 * 1024;
/// 回传给客户端的上游错误说明最长字符数
const MAX_ERROR_MESSAGE_CHARS: usize = 500;

/// 终结事件是 `incomplete + max_output_tokens` 且 usage 全 0：上游在处理前就拒绝了请求
/// （常见于它不接受某个工具 schema），不是真的撞了输出上限
const UNPROCESSED_REJECTION_MESSAGE: &str = "upstream rejected the request before processing it \
(terminal response.incomplete reported max_output_tokens with zero input/output usage)";

/// 当前开着的内容块种类；EOF 时用来判断能不能安全收尾
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    Text,
    Tool,
    Reasoning,
}

/// 一次响应的桥接：上游 model 名会被改回客户端请求的 `requested_model`
#[derive(Debug)]
pub struct ResponsesStreamBridge {
    requested_model: String,
    splitter: SseSplitter,
    message_id: Option<String>,
    has_sent_message_start: bool,
    /// 收到过任何 delta 或工具项：EOF 时据此区分「有产出被截断」和「什么都没有」
    has_substantive_output: bool,
    next_content_index: u32,
    /// 文本部件 / 工具项 / reasoning 项的稳定键 → 内容块 index
    index_by_key: HashMap<String, u32>,
    open: HashMap<u32, BlockKind>,
    /// 没有 item_id / content_index 的文本事件（部分网关）复用当前文本块
    fallback_open_index: Option<u32>,
    current_text_index: Option<u32>,
    /// 是否已经流出过文本（网关省略 delta、只在 item.done 给全文时据此补发）
    text_streamed: bool,
    tool_args_by_index: HashMap<u32, String>,
    tool_had_delta: HashMap<u32, bool>,
    last_tool_index: Option<u32>,
    reasoning_text_by_index: HashMap<u32, String>,
    /// 没有 item_id 也没有 output_index 的 reasoning 事件（旧网关）复用的块
    legacy_reasoning_index: Option<u32>,
    has_tool_use: bool,
    /// 已发出终结事件（message_stop 或 error），之后的事件一律忽略
    terminated: bool,
    /// 已调过 finish：桥接不再产出
    finished: bool,
    /// 是否收到过任何 SSE 事件（用于区分「空响应」与「被截断」）
    saw_event: bool,
    /// 是否已经读到流的开头（非空白字节）；JSON 文档探测只在这之前做
    stream_started: bool,
    /// 上游没发 SSE、直接推 JSON 文档时攒住原始字节，EOF 时整体解析
    raw_json: Option<Vec<u8>>,
    out: String,
    /// 攒住的 `content_block_stop`：等下一帧到了再先发出去
    held: Vec<String>,
    error: Option<BridgeError>,
}

impl ResponsesStreamBridge {
    pub fn new(requested_model: &str) -> Self {
        Self {
            requested_model: requested_model.to_string(),
            splitter: SseSplitter::default(),
            message_id: None,
            has_sent_message_start: false,
            has_substantive_output: false,
            next_content_index: 0,
            index_by_key: HashMap::new(),
            open: HashMap::new(),
            fallback_open_index: None,
            current_text_index: None,
            text_streamed: false,
            tool_args_by_index: HashMap::new(),
            tool_had_delta: HashMap::new(),
            last_tool_index: None,
            reasoning_text_by_index: HashMap::new(),
            legacy_reasoning_index: None,
            has_tool_use: false,
            terminated: false,
            finished: false,
            saw_event: false,
            stream_started: false,
            raw_json: None,
            out: String::new(),
            held: Vec::new(),
            error: None,
        }
    }

    // ---------- 输出 ----------

    fn take_output(&mut self) -> BridgeOutput {
        BridgeOutput {
            text: std::mem::take(&mut self.out),
            error: self.error.take(),
        }
    }

    /// 发一帧：`content_block_stop` 攒到下一帧；其余帧先放出攒着的 stop 再发自己
    fn emit(&mut self, frame: String) {
        if frame.starts_with("event: content_block_stop\n") {
            self.held.push(frame);
            return;
        }
        self.flush_held();
        self.out.push_str(&frame);
    }

    fn flush_held(&mut self) {
        for frame in self.held.drain(..) {
            self.out.push_str(&frame);
        }
    }

    /// 出错：先放出攒着的 stop，再发 Anthropic `error` 事件并终止
    fn fail(&mut self, error: BridgeError) {
        self.flush_held();
        self.out.push_str(&anthropic_error_event(&error));
        self.error = Some(error);
        self.terminated = true;
    }

    fn ensure_message_start(&mut self) {
        if self.has_sent_message_start {
            return;
        }
        let frame = anthropic_event(
            "message_start",
            &json!({
                "type": "message_start",
                "message": {
                    "id": self.message_id.clone().unwrap_or_default(),
                    "type": "message",
                    "role": "assistant",
                    "model": self.requested_model,
                    "usage": { "input_tokens": 0, "output_tokens": 0 }
                }
            }),
        );
        self.has_sent_message_start = true;
        self.emit(frame);
    }

    fn block_start(&mut self, index: u32, block: Value) {
        self.emit(anthropic_event(
            "content_block_start",
            &json!({ "type": "content_block_start", "index": index, "content_block": block }),
        ));
    }

    fn block_delta(&mut self, index: u32, delta: Value) {
        self.emit(anthropic_event(
            "content_block_delta",
            &json!({ "type": "content_block_delta", "index": index, "delta": delta }),
        ));
    }

    fn block_stop(&mut self, index: u32) {
        self.emit(anthropic_event(
            "content_block_stop",
            &json!({ "type": "content_block_stop", "index": index }),
        ));
    }

    fn message_end(&mut self, stop_reason: Option<&str>, usage: Value) {
        self.emit(anthropic_event(
            "message_delta",
            &json!({
                "type": "message_delta",
                "delta": { "stop_reason": stop_reason, "stop_sequence": null },
                "usage": usage
            }),
        ));
        self.emit(anthropic_event("message_stop", &json!({ "type": "message_stop" })));
        self.terminated = true;
    }

    /// 按升序关掉所有还开着的内容块
    fn close_open_blocks(&mut self) {
        let mut remaining: Vec<u32> = self.open.keys().copied().collect();
        remaining.sort_unstable();
        for index in remaining {
            self.open.remove(&index);
            self.block_stop(index);
        }
    }

    // ---------- index 解析 ----------

    fn assign_index(&mut self, key: Option<String>) -> u32 {
        if let Some(existing) = key.as_ref().and_then(|k| self.index_by_key.get(k).copied()) {
            return existing;
        }
        let assigned = self.next_content_index;
        self.next_content_index += 1;
        if let Some(key) = key {
            self.index_by_key.insert(key, assigned);
        }
        assigned
    }

    /// 文本部件事件对应的内容块：优先当前文本块，其次按 (item_id, content_index) 键，
    /// 没有键的事件复用一个兜底块
    fn resolve_text_index(&mut self, data: &Value) -> u32 {
        if let Some(index) = self.current_text_index {
            return index;
        }
        let key = match (
            data.get("item_id").and_then(Value::as_str),
            data.get("content_index").and_then(Value::as_u64),
        ) {
            (Some(item_id), Some(content_index)) => Some(format!("text:{item_id}:{content_index}")),
            _ => None,
        };
        let index = match key {
            Some(key) => self.assign_index(Some(key)),
            None => match self.fallback_open_index {
                Some(existing) => existing,
                None => {
                    let assigned = self.assign_index(None);
                    self.fallback_open_index = Some(assigned);
                    assigned
                }
            },
        };
        self.current_text_index = Some(index);
        index
    }

    fn close_text_block(&mut self) {
        if let Some(index) = self.current_text_index.take() {
            if self.open.remove(&index) == Some(BlockKind::Text) {
                self.block_stop(index);
            }
            if self.fallback_open_index == Some(index) {
                self.fallback_open_index = None;
            }
        }
    }

    /// 工具事件对应的块：按 item_id 键 → output_index 键 → 最近一个工具块 → 新块
    fn resolve_tool_index(&mut self, data: &Value) -> u32 {
        let key = item_key("tool", data, None);
        let index = key
            .as_ref()
            .and_then(|k| self.index_by_key.get(k).copied())
            .or(self.last_tool_index)
            .unwrap_or_else(|| self.assign_index(key));
        self.last_tool_index = Some(index);
        index
    }

    /// reasoning 事件对应的块：按 item_id 键 → output_index 键 → 无键旧网关的兜底块 → 新块
    fn resolve_reasoning_index(&mut self, data: &Value) -> u32 {
        let key = item_key("reasoning", data, None);
        let keyless = key.is_none();
        let index = key
            .as_ref()
            .and_then(|k| self.index_by_key.get(k).copied())
            .or_else(|| keyless.then_some(self.legacy_reasoning_index).flatten())
            .unwrap_or_else(|| self.assign_index(key));
        if keyless && self.legacy_reasoning_index.is_none() {
            self.legacy_reasoning_index = Some(index);
        }
        self.reasoning_text_by_index.entry(index).or_default();
        index
    }

    /// 给 output_item.added 登记一个块：item 自带的 id 与事件自带的 item_id / output_index
    /// 两种键都指向同一个 index，后续只带其中一种键的事件也能找到这块
    fn bind_item(&mut self, prefix: &str, data: &Value, item: &Value) -> u32 {
        let key_from_item = item_key(prefix, data, Some(item));
        let key_from_event = item_key(prefix, data, None);
        let index = key_from_item
            .as_ref()
            .and_then(|k| self.index_by_key.get(k).copied())
            .or_else(|| key_from_event.as_ref().and_then(|k| self.index_by_key.get(k).copied()))
            .unwrap_or_else(|| self.assign_index(key_from_item.clone().or_else(|| key_from_event.clone())));
        for key in [key_from_item, key_from_event].into_iter().flatten() {
            self.index_by_key.insert(key, index);
        }
        index
    }

    // ---------- 上游字节 ----------

    fn handle_bytes(&mut self, chunk: &[u8]) {
        // 部分兼容网关忽略 stream:true，直接返回一个 JSON 文档。只看流的最开头：
        // 首个非空白（非 BOM）字节是 `{` / `[` 就整个攒住，EOF 时按非流式响应聚合
        if !self.stream_started {
            let first = chunk
                .iter()
                .position(|b| !b.is_ascii_whitespace() && !matches!(b, 0xEF | 0xBB | 0xBF));
            match first {
                Some(position) => {
                    self.stream_started = true;
                    if matches!(chunk[position], b'{' | b'[') {
                        self.raw_json = Some(Vec::new());
                    }
                }
                // 整段都是空白：还没到流的开头
                None => return,
            }
        }
        if let Some(buf) = self.raw_json.as_mut() {
            buf.extend_from_slice(chunk);
            if buf.len() > MAX_RAW_JSON_BYTES {
                self.fail(BridgeError::new(
                    "upstream.invalid_response",
                    "non-stream response body too large",
                ));
            }
            return;
        }

        for event in self.splitter.push(chunk) {
            if self.terminated {
                break;
            }
            self.handle_event(event);
        }
    }

    fn handle_event(&mut self, event: SseEvent) {
        self.saw_event = true;
        // data 不是 JSON 对象的块忽略
        let data: Value = match serde_json::from_str::<Value>(&event.data) {
            Ok(v) if v.is_object() => v,
            _ => return,
        };
        // 官方流同时带命名事件与 payload 的 type；兼容网关有时省略 event: 行，回退读 type
        let event_name = event
            .event
            .as_deref()
            .filter(|name| !name.is_empty())
            .or_else(|| data.get("type").and_then(Value::as_str))
            .unwrap_or("");

        // 任何增量事件都说明已有产出：首帧不是 response.created 时先补占位 message_start
        if event_name.ends_with(".delta") {
            self.has_substantive_output = true;
            self.ensure_message_start();
        }

        match event_name {
            "response.created" => self.on_response_created(&data),

            "response.content_part.added" => self.on_content_part_added(&data),
            "response.output_text.delta" | "response.refusal.delta" => self.on_text_delta(&data),
            "response.output_text.done" | "response.refusal.done" => self.close_text_block(),

            "response.output_item.added" => self.on_output_item_added(&data),
            "response.function_call_arguments.delta" => self.on_tool_arguments_delta(&data),
            "response.function_call_arguments.done" => self.on_tool_arguments_done(&data),

            "response.reasoning_summary_text.delta"
            | "response.reasoning_text.delta"
            | "response.reasoning.delta" => self.on_reasoning_delta(&data),
            "response.reasoning_summary_text.done" | "response.reasoning_text.done" => {
                self.on_reasoning_text_done(&data)
            }
            // 旧网关不发 output_item.done，用它自己的非标准 done 事件关块
            "response.reasoning.done" => self.on_legacy_reasoning_done(&data),

            "response.completed" | "response.incomplete" => self.on_terminal(event_name, &data),

            // 语义错误可以藏在 HTTP 2xx 的 SSE 里：保留上游说明，不静默结束
            "response.failed" | "error" => {
                let detail = responses_error_message(
                    &data,
                    if event_name == "response.failed" {
                        "Responses upstream reported response.failed"
                    } else {
                        "Responses upstream emitted an error event"
                    },
                );
                self.fail(BridgeError::new("upstream.error_event", detail));
            }

            "response.output_item.done" => self.on_output_item_done(&data),

            // 其余生命周期事件没有 Anthropic 对应物；未知 / 未来事件跳过
            _ => {}
        }
    }

    // ---------- 事件处理 ----------

    fn on_response_created(&mut self, data: &Value) {
        let response = data.get("response").unwrap_or(data);
        if let Some(id) = response.get("id").and_then(Value::as_str) {
            self.message_id = Some(id.to_string());
        }
        // 上游 model 不外露：message_start 用客户端请求的模型名
        self.ensure_message_start();
    }

    fn on_content_part_added(&mut self, data: &Value) {
        let Some(part_type) = data.pointer("/part/type").and_then(Value::as_str) else {
            return;
        };
        if !matches!(part_type, "output_text" | "refusal") {
            return;
        }
        self.ensure_message_start();
        let index = self.resolve_text_index(data);
        if self.open.contains_key(&index) {
            return;
        }
        self.block_start(index, json!({ "type": "text", "text": "" }));
        self.open.insert(index, BlockKind::Text);
    }

    fn on_text_delta(&mut self, data: &Value) {
        let Some(delta) = data.get("delta").and_then(Value::as_str) else {
            return;
        };
        self.text_streamed = true;
        let index = self.resolve_text_index(data);
        if !self.open.contains_key(&index) {
            self.block_start(index, json!({ "type": "text", "text": "" }));
            self.open.insert(index, BlockKind::Text);
        }
        self.block_delta(index, json!({ "type": "text_delta", "text": delta }));
    }

    fn on_output_item_added(&mut self, data: &Value) {
        let Some(item) = data.get("item") else {
            return;
        };
        match item.get("type").and_then(Value::as_str) {
            Some("function_call") => self.on_tool_item_added(data, item),
            // reasoning 块等到有 delta 或 item.done 才开
            Some("reasoning") => {
                self.bind_item("reasoning", data, item);
                self.resolve_reasoning_index(data);
            }
            // message 类型的 added 由 content_part.added 处理
            _ => {}
        }
    }

    fn on_tool_item_added(&mut self, data: &Value, item: &Value) {
        self.has_tool_use = true;
        self.has_substantive_output = true;
        self.close_text_block();
        self.ensure_message_start();

        let index = self.bind_item("tool", data, item);
        self.last_tool_index = Some(index);
        if self.open.contains_key(&index) {
            return;
        }
        self.tool_args_by_index.entry(index).or_default();
        self.tool_had_delta.entry(index).or_insert(false);
        let start = json!({
            "type": "tool_use",
            "id": item.get("call_id").and_then(Value::as_str).unwrap_or(""),
            "name": item.get("name").and_then(Value::as_str).unwrap_or(""),
        });
        self.block_start(index, start);
        self.open.insert(index, BlockKind::Tool);
    }

    fn on_tool_arguments_delta(&mut self, data: &Value) {
        let Some(delta) = data.get("delta").and_then(Value::as_str) else {
            return;
        };
        self.has_tool_use = true;
        let index = self.resolve_tool_index(data);
        if !self.open.contains_key(&index) {
            // 网关省略了 output_item.added：用 delta 事件自带的信息开块
            let start = json!({
                "type": "tool_use",
                "id": data
                    .get("call_id")
                    .and_then(Value::as_str)
                    .or_else(|| data.get("item_id").and_then(Value::as_str))
                    .unwrap_or(""),
                "name": data.get("name").and_then(Value::as_str).unwrap_or(""),
            });
            self.block_start(index, start);
            self.open.insert(index, BlockKind::Tool);
            self.tool_args_by_index.entry(index).or_default();
            self.tool_had_delta.entry(index).or_insert(false);
        }
        self.tool_args_by_index.entry(index).or_default().push_str(delta);
        self.tool_had_delta.insert(index, true);
        self.block_delta(index, json!({ "type": "input_json_delta", "partial_json": delta }));
    }

    /// 参数结束：关块。网关跳过 delta 只在 done 给完整参数时补一条完整的 input_json_delta
    fn finish_tool_block(&mut self, index: u32, complete_arguments: Option<&str>) {
        if self.open.remove(&index) != Some(BlockKind::Tool) {
            return;
        }
        if self.tool_had_delta.get(&index) != Some(&true) {
            if let Some(arguments) = complete_arguments.filter(|a| !a.is_empty()) {
                self.block_delta(index, json!({ "type": "input_json_delta", "partial_json": arguments }));
            }
        }
        self.block_stop(index);
        self.tool_args_by_index.remove(&index);
        self.tool_had_delta.remove(&index);
    }

    fn on_tool_arguments_done(&mut self, data: &Value) {
        self.has_tool_use = true;
        let index = self.resolve_tool_index(data);
        // 有的网关 done 里给空串 arguments、完整参数只在分片里：空串当作没给
        let complete = data
            .get("arguments")
            .or_else(|| data.pointer("/item/arguments"))
            .and_then(Value::as_str);
        self.finish_tool_block(index, complete);
    }

    fn on_reasoning_delta(&mut self, data: &Value) {
        let Some(delta) = data
            .get("delta")
            .or_else(|| data.get("text"))
            .and_then(Value::as_str)
        else {
            return;
        };
        self.close_text_block();
        let index = self.resolve_reasoning_index(data);
        if !self.open.contains_key(&index) {
            self.block_start(index, json!({ "type": "thinking", "thinking": "" }));
            self.open.insert(index, BlockKind::Reasoning);
        }
        self.reasoning_text_by_index.entry(index).or_default().push_str(delta);
        self.block_delta(index, json!({ "type": "thinking_delta", "thinking": delta }));
    }

    /// 官方 done 事件带完整可见文本：网关省略了 delta 时在这里补发。
    /// 块保持打开，等 output_item.done 给 encrypted_content
    fn on_reasoning_text_done(&mut self, data: &Value) {
        let index = self.resolve_reasoning_index(data);
        let already_emitted = self
            .reasoning_text_by_index
            .get(&index)
            .is_some_and(|text| !text.is_empty());
        if already_emitted {
            return;
        }
        let Some(text) = data.get("text").and_then(Value::as_str).filter(|t| !t.is_empty()) else {
            return;
        };
        self.ensure_message_start();
        if !self.open.contains_key(&index) {
            self.block_start(index, json!({ "type": "thinking", "thinking": "" }));
            self.open.insert(index, BlockKind::Reasoning);
        }
        self.reasoning_text_by_index.entry(index).or_default().push_str(text);
        self.block_delta(index, json!({ "type": "thinking_delta", "thinking": text }));
    }

    fn on_legacy_reasoning_done(&mut self, data: &Value) {
        let index = self.resolve_reasoning_index(data);
        if self.open.remove(&index) == Some(BlockKind::Reasoning) {
            self.block_stop(index);
        }
        if self.legacy_reasoning_index == Some(index) {
            self.legacy_reasoning_index = None;
        }
    }

    fn on_output_item_done(&mut self, data: &Value) {
        let Some(item) = data.get("item") else {
            return;
        };
        match item.get("type").and_then(Value::as_str) {
            Some("function_call") => {
                self.has_tool_use = true;
                let index = self.resolve_tool_index(data);
                self.finish_tool_block(index, item.get("arguments").and_then(Value::as_str));
            }
            Some("reasoning") => self.on_reasoning_item_done(data, item),
            Some("message") => self.on_message_item_done(item),
            _ => {}
        }
    }

    /// 网关一个文本 delta 都没发、只在 item.done 给全文：在这里补出文本块
    fn on_message_item_done(&mut self, item: &Value) {
        if self.text_streamed {
            return;
        }
        let Some(parts) = item.get("content").and_then(Value::as_array) else {
            return;
        };
        let texts: Vec<&str> = parts
            .iter()
            .filter_map(|part| match part.get("type").and_then(Value::as_str) {
                Some("output_text") => part.get("text").and_then(Value::as_str),
                Some("refusal") => part.get("refusal").and_then(Value::as_str),
                _ => None,
            })
            .filter(|text| !text.is_empty())
            .collect();
        if texts.is_empty() {
            return;
        }
        self.ensure_message_start();
        self.close_text_block();
        for text in texts {
            let index = self.assign_index(None);
            self.text_streamed = true;
            self.block_start(index, json!({ "type": "text", "text": "" }));
            self.block_delta(index, json!({ "type": "text_delta", "text": text }));
            self.block_stop(index);
        }
    }

    /// reasoning 项完成：补齐漏发的摘要尾部，写入签名信封（依赖 encrypted_content），然后关块
    fn on_reasoning_item_done(&mut self, data: &Value, item: &Value) {
        self.ensure_message_start();
        let index = self.resolve_reasoning_index(data);

        let full_text = reasoning_summary_text(item);
        let emitted = self
            .reasoning_text_by_index
            .get(&index)
            .cloned()
            .unwrap_or_default();
        if emitted.is_empty() && !full_text.is_empty() {
            if !self.open.contains_key(&index) {
                self.block_start(index, json!({ "type": "thinking", "thinking": "" }));
                self.open.insert(index, BlockKind::Reasoning);
            }
            self.reasoning_text_by_index.insert(index, full_text.clone());
            self.block_delta(index, json!({ "type": "thinking_delta", "thinking": full_text }));
        } else if self.open.contains_key(&index) {
            // delta 可能只覆盖摘要的开头（后一段摘要没发 delta）：补发缺的尾部
            if let Some(suffix) = full_text.strip_prefix(emitted.as_str()).filter(|s| !s.is_empty()) {
                self.reasoning_text_by_index.entry(index).or_default().push_str(suffix);
                self.block_delta(index, json!({ "type": "thinking_delta", "thinking": suffix }));
            }
        }

        let encrypted = item
            .get("encrypted_content")
            .and_then(Value::as_str)
            .is_some_and(|value| !value.is_empty());
        let has_plaintext_content = item
            .get("content")
            .and_then(Value::as_array)
            .is_some_and(|c| !c.is_empty());
        if encrypted || has_plaintext_content {
            if let Some(envelope) = encode_openai_reasoning_item(item) {
                if self.open.contains_key(&index) {
                    self.block_delta(index, json!({ "type": "signature_delta", "signature": envelope }));
                } else if encrypted {
                    // 只有加密内容：用空 thinking 块承载信封
                    self.block_start(index, json!({ "type": "thinking", "thinking": "" }));
                    self.open.insert(index, BlockKind::Reasoning);
                    self.block_delta(index, json!({ "type": "signature_delta", "signature": envelope }));
                }
            }
        }

        if self.open.remove(&index) == Some(BlockKind::Reasoning) {
            self.block_stop(index);
        }
        self.reasoning_text_by_index.remove(&index);
        if self.legacy_reasoning_index == Some(index) {
            self.legacy_reasoning_index = None;
        }
    }

    // ---------- 终结 ----------

    fn on_terminal(&mut self, event_name: &str, data: &Value) {
        let response = data.get("response").unwrap_or(data);
        let status = response.get("status").and_then(Value::as_str);
        if is_failed_terminal(response) {
            self.fail(BridgeError::new(
                "upstream.error_event",
                responses_error_message(data, "Responses upstream returned a failed terminal response"),
            ));
            return;
        }

        // 一个增量都没有、终结事件自带完整 output（网关只发 created + completed）：按非流式聚合
        if self.next_content_index == 0 && !self.has_substantive_output &&
            response.get("output").and_then(Value::as_array).is_some()
        {
            let mut terminal = response.clone();
            if terminal.get("status").and_then(Value::as_str).is_none() {
                terminal["status"] = json!(if event_name == "response.incomplete" { "incomplete" } else { "completed" });
            }
            self.render_json_body(&terminal, self.has_sent_message_start);
            return;
        }

        if let Some(id) = response.get("id").and_then(Value::as_str) {
            self.message_id = Some(id.to_string());
        }
        self.ensure_message_start();

        let stop_reason = map_responses_stop_reason(
            status,
            self.has_tool_use,
            response.pointer("/incomplete_details/reason").and_then(Value::as_str),
        );
        // 零 usage 的 max_tokens 是上游处理前就拒绝了请求，不是真截断：报错而不是伪造撞上限
        if stop_reason == Some("max_tokens") && !self.has_substantive_output &&
            is_unprocessed_rejection(response, status)
        {
            self.fail(BridgeError::new("upstream.error_event", UNPROCESSED_REJECTION_MESSAGE));
            return;
        }

        // 尽力关掉悬空的块，再发终结事件
        self.close_open_blocks();
        let usage = build_anthropic_usage(response.get("usage"));
        self.message_end(stop_reason, usage);
    }

    /// 上游流结束却没有终结事件
    fn finish_unterminated(&mut self) {
        let has_unsafe_open = self
            .open
            .values()
            .any(|kind| matches!(kind, BlockKind::Tool | BlockKind::Reasoning));
        if !self.saw_event {
            self.fail(BridgeError::new(
                "upstream.empty_response",
                "upstream stream ended without any event",
            ));
        } else if self.has_substantive_output && !has_unsafe_open {
            // 只有文本的部分产出可以当作按 max_tokens 截断的一轮暴露给客户端
            self.close_open_blocks();
            self.ensure_message_start();
            self.message_end(
                Some("max_tokens"),
                json!({ "input_tokens": 0, "output_tokens": 0 }),
            );
        } else {
            // 悬空的工具块参数可能是半截 JSON，thinking 块可能缺签名：都不能安全收尾
            self.fail(BridgeError::new(
                "upstream.stream_truncated",
                "Responses upstream stream ended before a terminal event",
            ));
        }
    }

    /// 完整的 Responses 响应对象 → 一次性 Anthropic 事件序列。`skip_message_start`
    /// 为真时不再发 message_start（流式路径里已经发过）
    fn render_json_body(&mut self, body: &Value, skip_message_start: bool) {
        if is_failed_terminal(body) {
            self.fail(BridgeError::new(
                "upstream.error_event",
                responses_error_message(body, "Responses upstream returned a failed response"),
            ));
            return;
        }
        let Some(output) = body.get("output").and_then(Value::as_array) else {
            self.fail(BridgeError::new(
                "upstream.invalid_response",
                "Responses upstream returned no output array",
            ));
            return;
        };
        let completed = body.get("status").and_then(Value::as_str) == Some("completed");
        // 零 usage 的 max_tokens 且没有任何内容：上游在处理前就拒绝了请求，报错而不是伪造撞上限
        if output.is_empty() && is_unprocessed_rejection(body, body.get("status").and_then(Value::as_str)) {
            self.fail(BridgeError::new("upstream.error_event", UNPROCESSED_REJECTION_MESSAGE));
            return;
        }

        // 先把 output 翻译成内容块，再统一编号发出
        enum Block {
            Thinking(Value),
            Text(String),
            ToolUse(Value),
        }
        let mut blocks: Vec<Block> = Vec::new();
        let mut has_tool_use = false;
        for (position, item) in output.iter().enumerate() {
            match item.get("type").and_then(Value::as_str) {
                Some("reasoning") => {
                    // 孤立的 reasoning 项（后面没有同轮的消息 / 工具项）回放时会被上游拒绝，不产出
                    let has_follower = output[position + 1..].iter().any(|later| {
                        matches!(
                            later.get("type").and_then(Value::as_str),
                            Some("message") | Some("function_call")
                        )
                    });
                    if !has_follower {
                        continue;
                    }
                    if let Some(block) = anthropic_block_from_openai_reasoning_item(item) {
                        blocks.push(Block::Thinking(block));
                    }
                }
                Some("message") => {
                    if let Some(parts) = item.get("content").and_then(Value::as_array) {
                        for part in parts {
                            let text = match part.get("type").and_then(Value::as_str) {
                                Some("output_text") => part.get("text").and_then(Value::as_str),
                                Some("refusal") => part.get("refusal").and_then(Value::as_str),
                                _ => None,
                            };
                            if let Some(text) = text.filter(|t| !t.is_empty()) {
                                blocks.push(Block::Text(text.to_string()));
                            }
                        }
                    }
                }
                Some("function_call") => {
                    let name = item.get("name").and_then(Value::as_str).unwrap_or("");
                    let arguments = item.get("arguments").and_then(Value::as_str).unwrap_or("");
                    let input: Value = if arguments.trim().is_empty() {
                        json!({})
                    } else {
                        match serde_json::from_str::<Value>(arguments) {
                            Ok(value) if value.is_object() => value,
                            // 未完成的响应里参数被截断是正常的，换成空对象；已完成却是坏 JSON 说明上游有问题
                            Ok(_) | Err(_) if !completed => json!({}),
                            Ok(_) => {
                                self.fail(BridgeError::new(
                                    "upstream.invalid_response",
                                    format!("Function call arguments for '{name}' must be a JSON object"),
                                ));
                                return;
                            }
                            Err(error) => {
                                self.fail(BridgeError::new(
                                    "upstream.invalid_response",
                                    format!("Invalid function_call arguments for '{name}': {error}"),
                                ));
                                return;
                            }
                        }
                    };
                    has_tool_use = true;
                    blocks.push(Block::ToolUse(json!({
                        "type": "tool_use",
                        "id": item.get("call_id").and_then(Value::as_str).unwrap_or(""),
                        "name": name,
                        "input": input
                    })));
                }
                _ => {}
            }
        }

        if let Some(id) = body.get("id").and_then(Value::as_str) {
            self.message_id = Some(id.to_string());
        }
        if !skip_message_start {
            self.ensure_message_start();
        }
        for (index, block) in blocks.into_iter().enumerate() {
            let index = index as u32;
            match block {
                Block::Thinking(block) => {
                    self.block_start(index, json!({ "type": "thinking", "thinking": "" }));
                    if let Some(text) = block.get("thinking").and_then(Value::as_str).filter(|t| !t.is_empty()) {
                        self.block_delta(index, json!({ "type": "thinking_delta", "thinking": text }));
                    }
                    if let Some(signature) = block.get("signature").and_then(Value::as_str) {
                        self.block_delta(index, json!({ "type": "signature_delta", "signature": signature }));
                    }
                    self.block_stop(index);
                }
                Block::Text(text) => {
                    self.block_start(index, json!({ "type": "text", "text": "" }));
                    self.block_delta(index, json!({ "type": "text_delta", "text": text }));
                    self.block_stop(index);
                }
                Block::ToolUse(block) => {
                    let input = canonical_json_string(block.get("input").unwrap_or(&json!({})));
                    let start = json!({
                        "type": "tool_use",
                        "id": block.get("id").cloned().unwrap_or(Value::Null),
                        "name": block.get("name").cloned().unwrap_or(Value::Null)
                    });
                    self.block_start(index, start);
                    self.block_delta(index, json!({ "type": "input_json_delta", "partial_json": input }));
                    self.block_stop(index);
                }
            }
        }

        let stop_reason = map_responses_stop_reason(
            body.get("status").and_then(Value::as_str),
            has_tool_use,
            body.pointer("/incomplete_details/reason").and_then(Value::as_str),
        );
        let usage = build_anthropic_usage(body.get("usage"));
        self.message_end(stop_reason, usage);
    }
}

impl StreamBridge for ResponsesStreamBridge {
    fn push(&mut self, chunk: &[u8]) -> BridgeOutput {
        if self.finished || self.terminated {
            return BridgeOutput::default();
        }
        self.handle_bytes(chunk);
        self.take_output()
    }

    fn finish(&mut self) -> BridgeOutput {
        if self.finished {
            return BridgeOutput::default();
        }
        self.finished = true;
        if !self.terminated {
            if let Some(buf) = self.raw_json.take() {
                match serde_json::from_slice::<Value>(&buf) {
                    Ok(body) => self.render_json_body(&body, false),
                    Err(error) => self.fail(BridgeError::new(
                        "upstream.invalid_response",
                        format!("Invalid JSON response from Responses upstream: {error}"),
                    )),
                }
            } else {
                for event in self.splitter.finish() {
                    if self.terminated {
                        break;
                    }
                    self.handle_event(event);
                }
                if !self.terminated {
                    self.finish_unterminated();
                }
            }
        }
        self.flush_held();
        self.take_output()
    }

    fn json_body(&mut self, body: &Value) -> BridgeOutput {
        if self.finished || self.terminated {
            return BridgeOutput::default();
        }
        self.finished = true;
        self.render_json_body(body, false);
        self.take_output()
    }
}

// ---------- 纯函数 ----------

/// output item 的稳定键：`{prefix}:{item id}`，没有 id 时退回 `{prefix}:out:{output_index}`。
/// `item` 是 added / done 事件里的完整对象；只传事件时用事件自带的 item_id
fn item_key(prefix: &str, data: &Value, item: Option<&Value>) -> Option<String> {
    if let Some(item_id) = item
        .and_then(|item| item.get("id"))
        .and_then(Value::as_str)
        .or_else(|| data.get("item_id").and_then(Value::as_str))
    {
        return Some(format!("{prefix}:{item_id}"));
    }
    data.get("output_index")
        .and_then(Value::as_u64)
        .map(|index| format!("{prefix}:out:{index}"))
}

/// 终结响应对象自身是否表示失败（status failed / cancelled，或带非空 error）
fn is_failed_terminal(response: &Value) -> bool {
    matches!(
        response.get("status").and_then(Value::as_str),
        Some("failed") | Some("cancelled")
    ) || response.get("error").is_some_and(|error| !error.is_null())
}

/// 上游错误说明：`response.error.message` → `error.message` → `error` 字符串 → 兜底文案
fn responses_error_message(data: &Value, fallback: &str) -> String {
    let response = data.get("response").unwrap_or(data);
    let error = response.get("error").unwrap_or(response);
    error
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| error.as_str())
        .filter(|message| !message.trim().is_empty())
        .unwrap_or(fallback)
        .chars()
        .take(MAX_ERROR_MESSAGE_CHARS)
        .collect()
}

/// status → stop_reason：completed + 有工具调用 → tool_use；incomplete 且原因是输出上限 → max_tokens；
/// 其余 end_turn
fn map_responses_stop_reason(
    status: Option<&str>,
    has_tool_use: bool,
    incomplete_reason: Option<&str>,
) -> Option<&'static str> {
    status.map(|status| match status {
        "completed" if has_tool_use => "tool_use",
        "incomplete"
            if matches!(incomplete_reason, Some("max_output_tokens") | Some("max_tokens") | None) =>
        {
            "max_tokens"
        }
        _ => "end_turn",
    })
}

/// `incomplete` + 输出上限原因 + usage 全 0：请求根本没被处理
fn is_unprocessed_rejection(response: &Value, status: Option<&str>) -> bool {
    if status != Some("incomplete") {
        return false;
    }
    if !matches!(
        response.pointer("/incomplete_details/reason").and_then(Value::as_str),
        Some("max_output_tokens") | Some("max_tokens") | None
    ) {
        return false;
    }
    let usage = response.get("usage");
    let tokens = |pointer: &str| {
        usage
            .and_then(|u| u.pointer(pointer))
            .and_then(Value::as_u64)
            .unwrap_or(0)
    };
    tokens("/input_tokens") == 0 && tokens("/output_tokens") == 0
}

/// Responses usage → Anthropic usage。OpenAI 的 input_tokens 含缓存命中，Anthropic 的不含：
/// 减去 cached_tokens 作为新输入，缓存部分单列到 cache_read_input_tokens
fn build_anthropic_usage(usage: Option<&Value>) -> Value {
    let Some(usage) = usage.filter(|u| u.is_object()) else {
        return json!({ "input_tokens": 0, "output_tokens": 0 });
    };
    let input = usage
        .get("input_tokens")
        .and_then(Value::as_u64)
        .or_else(|| usage.get("prompt_tokens").and_then(Value::as_u64))
        .unwrap_or(0);
    let output = usage
        .get("output_tokens")
        .and_then(Value::as_u64)
        .or_else(|| usage.get("completion_tokens").and_then(Value::as_u64))
        .unwrap_or(0);
    let cached = usage
        .pointer("/input_tokens_details/cached_tokens")
        .or_else(|| usage.pointer("/prompt_tokens_details/cached_tokens"))
        .and_then(Value::as_u64);

    let mut result = json!({
        "input_tokens": input.saturating_sub(cached.unwrap_or(0)),
        "output_tokens": output
    });
    if let Some(cached) = cached {
        result["cache_read_input_tokens"] = json!(cached);
    }
    result
}
