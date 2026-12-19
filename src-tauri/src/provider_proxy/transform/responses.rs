//! Anthropic Messages → OpenAI Responses 请求转换。
//!
//! Responses API 是扁平的 input / output 结构：tool_use / tool_result 从消息内容提升为顶层
//! input 项，system 进 `instructions`。
//!
//! 精简移植自 cc-switch v4.0.58 `proxy/providers/transform_responses.rs`
//! （MIT，Copyright (c) 2025 Jason Young，见 `third_party/cc-switch/`）。
//! 未移植：托管 WebSearch 桥接、引用标注、`prompt_cache_key` 派生。

use serde_json::{json, Value};

use super::reasoning_bridge::openai_reasoning_item_from_anthropic_block;
use super::{
    anthropic_text_document_as_text, canonical_json_string, clean_schema, resolve_reasoning_effort,
    strip_leading_anthropic_billing_header, supports_reasoning_effort,
};

/// tool_result 出错时放在输出最前面的标记：Responses 没有 is_error 字段
pub const TOOL_RESULT_ERROR_MARKER: &str = "[ccbox:tool-result-error]";

/// Responses 拒绝 `max_output_tokens` 小于 16；Anthropic 侧的小预算探测请求（`max_tokens=1`）抬到下限
pub const RESPONSES_MIN_MAX_OUTPUT_TOKENS: u64 = 16;

/// 只缓存 input 前缀、不缓存顶层 instructions 的模型：系统提示要放进 `input[0]` 的 developer 消息
fn uses_leading_developer_instructions(model: Option<&str>) -> bool {
    matches!(model, Some("gpt-6.2-sol" | "gpt-6.2-astra" | "gpt-6.3-astra"))
}

fn has_http_url_scheme(value: &str) -> bool {
    value.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://"))
        || value.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://"))
}

fn anthropic_image_to_responses_part(block: &Value) -> Option<Value> {
    let source = block.get("source")?;
    match source.get("type").and_then(Value::as_str) {
        Some("url") => source
            .get("url")
            .and_then(Value::as_str)
            .filter(|url| has_http_url_scheme(url))
            .map(|url| json!({ "type": "input_image", "image_url": url })),
        Some("base64") | None => {
            let data = source.get("data").and_then(Value::as_str)?;
            if data.is_empty() {
                return None;
            }
            let media_type = source.get("media_type").and_then(Value::as_str).unwrap_or("image/png");
            Some(json!({ "type": "input_image", "image_url": format!("data:{media_type};base64,{data}") }))
        }
        _ => None,
    }
}

fn anthropic_document_to_responses_part(block: &Value) -> Option<Value> {
    let source = block.get("source")?;
    let filename = block
        .get("title")
        .or_else(|| block.get("filename"))
        .and_then(Value::as_str)
        .unwrap_or("document.pdf");
    match source.get("type").and_then(Value::as_str) {
        Some("text") => anthropic_text_document_as_text(block).map(|text| json!({ "type": "input_text", "text": text })),
        Some("url") => source
            .get("url")
            .and_then(Value::as_str)
            .filter(|url| has_http_url_scheme(url))
            .map(|url| json!({ "type": "input_file", "file_url": url, "filename": filename })),
        Some("base64") => {
            let data = source.get("data").and_then(Value::as_str)?;
            if data.is_empty() {
                return None;
            }
            let media_type = source.get("media_type").and_then(Value::as_str).unwrap_or("application/pdf");
            Some(json!({
                "type": "input_file",
                "file_data": format!("data:{media_type};base64,{data}"),
                "filename": filename
            }))
        }
        _ => None,
    }
}

/// tool_result → `function_call_output.output`：
/// 非错误的字符串结果原样；出错时最前面加错误标记；块内容转成 input_text / input_image / input_file
fn anthropic_tool_result_to_responses_output(block: &Value) -> Value {
    let is_error = block.get("is_error").and_then(Value::as_bool) == Some(true);
    let content = block.get("content");

    if !is_error {
        if let Some(text @ Value::String(_)) = content {
            return text.clone();
        }
    }

    let mut output = Vec::new();
    if is_error {
        output.push(json!({ "type": "input_text", "text": TOOL_RESULT_ERROR_MARKER }));
    }
    match content {
        Some(Value::String(text)) => output.push(json!({ "type": "input_text", "text": text })),
        Some(Value::Array(blocks)) => {
            for part in blocks {
                let converted = match part.get("type").and_then(Value::as_str) {
                    Some("text") => part.get("text").and_then(Value::as_str).map(|text| json!({ "type": "input_text", "text": text })),
                    Some("image") => anthropic_image_to_responses_part(part),
                    Some("document") => anthropic_document_to_responses_part(part),
                    _ => None,
                };
                output.push(converted.unwrap_or_else(|| json!({ "type": "input_text", "text": part.to_string() })));
            }
        }
        Some(value) => output.push(json!({ "type": "input_text", "text": value.to_string() })),
        None => {}
    }
    Value::Array(output)
}

/// 是否是 Anthropic 托管的服务端工具（web_search_20250305 / web_fetch_… / code_execution_…）。
/// 第一版不桥接托管工具：这类工具不进 Responses 的 function 列表
fn is_anthropic_server_tool(tool: &Value) -> bool {
    tool.get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t != "custom" && t.contains('_'))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponsesOptions {
    /// 上游是 ChatGPT 订阅（Codex）后端：请求体有额外的必填 / 禁用字段
    pub is_codex_oauth: bool,
    /// Codex FAST 模式：写 `service_tier: "priority"`
    pub codex_fast_mode: bool,
}

/// Anthropic Messages 请求体 → OpenAI Responses 请求体（纯结构转换，模型名原样）
pub fn anthropic_to_responses(body: Value, options: ResponsesOptions) -> Value {
    let mut result = json!({});

    if let Some(model) = body.get("model").and_then(Value::as_str) {
        result["model"] = json!(model);
    }

    // system → instructions
    if let Some(system) = body.get("system") {
        let instructions = if let Some(text) = system.as_str() {
            strip_leading_anthropic_billing_header(text).to_string()
        } else if let Some(arr) = system.as_array() {
            arr.iter()
                .filter_map(|msg| msg.get("text").and_then(Value::as_str))
                .map(strip_leading_anthropic_billing_header)
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join("\n\n")
        } else {
            String::new()
        };
        if !instructions.is_empty() {
            result["instructions"] = json!(instructions);
        }
    }

    // messages → input
    if let Some(msgs) = body.get("messages").and_then(Value::as_array) {
        result["input"] = json!(convert_messages_to_input(msgs));
    }

    // max_tokens → max_output_tokens，低于下限的抬到 16（0 与非整数原样）
    if let Some(v) = body.get("max_tokens") {
        result["max_output_tokens"] = match v.as_u64() {
            Some(n) if (1..RESPONSES_MIN_MAX_OUTPUT_TOKENS).contains(&n) => json!(RESPONSES_MIN_MAX_OUTPUT_TOKENS),
            _ => v.clone(),
        };
    }

    for key in ["temperature", "top_p", "stream"] {
        if let Some(v) = body.get(key) {
            result[key] = v.clone();
        }
    }

    // stop_sequences：Responses 不支持，丢弃

    // Anthropic thinking → reasoning.effort（只对支持的模型）
    if let Some(model_name) = body.get("model").and_then(Value::as_str) {
        if supports_reasoning_effort(model_name) {
            if let Some(effort) = resolve_reasoning_effort(&body) {
                result["reasoning"] = json!({ "effort": effort });
            }
        }
    }

    // tools：过滤托管工具；function 工具显式 strict:false（Responses 默认把省略的 strict 当 true，
    // 会把可选参数强制进 required）
    let mut function_tool_names: Vec<&str> = Vec::new();
    if let Some(tools) = body.get("tools").and_then(Value::as_array) {
        let mut response_tools = Vec::new();
        for tool in tools {
            let tool_type = tool.get("type").and_then(Value::as_str);
            if is_anthropic_server_tool(tool) || tool_type == Some("BatchTool") {
                continue;
            }
            let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
            function_tool_names.push(name);
            let mut response_tool = json!({ "type": "function", "strict": false, "name": name });
            if let Some(description) = tool.get("description").filter(|d| !d.is_null()) {
                response_tool["description"] = description.clone();
            }
            response_tool["parameters"] = clean_schema(tool.get("input_schema").cloned().unwrap_or(json!({})));
            response_tools.push(response_tool);
        }
        if !response_tools.is_empty() {
            result["tools"] = json!(response_tools);
        }
    }

    // tool_choice：any → required，指定工具 → function 选择器
    if let Some(v) = body.get("tool_choice") {
        let mapped = match v {
            Value::String(_) => Some(v.clone()),
            Value::Object(obj) => match obj.get("type").and_then(Value::as_str) {
                Some("any") => Some(json!("required")),
                Some("auto") => Some(json!("auto")),
                Some("none") => Some(json!("none")),
                Some("tool") => {
                    let name = obj.get("name").and_then(Value::as_str).unwrap_or("");
                    // 强制一个已被过滤掉的工具（如托管搜索）会让上游 400，退回 auto
                    if function_tool_names.contains(&name) {
                        Some(json!({ "type": "function", "name": name }))
                    } else {
                        Some(json!("auto"))
                    }
                }
                _ => Some(v.clone()),
            },
            _ => Some(v.clone()),
        };
        if let Some(mapped) = mapped {
            result["tool_choice"] = mapped;
        }
        if options.is_codex_oauth {
            if let Some(disable_parallel) = v.get("disable_parallel_tool_use").and_then(Value::as_bool) {
                result["parallel_tool_calls"] = json!(!disable_parallel);
            }
        }
    }

    // 不缓存顶层 instructions 的模型：挪到 input[0] 的 developer 消息
    promote_instructions_to_developer(&mut result, options.is_codex_oauth);

    if options.is_codex_oauth {
        apply_codex_contract(&mut result, options.codex_fast_mode);
    }

    result
}

/// ChatGPT 订阅（Codex）后端的请求契约（依据 OpenAI codex-rs 的 `ResponsesApiRequest`）：
/// 不在契约里的字段会被 400「Unsupported parameter」拒绝，契约里的必填字段缺失也会被拒。
fn apply_codex_contract(result: &mut Value, codex_fast_mode: bool) {
    result["store"] = json!(false);
    if codex_fast_mode {
        result["service_tier"] = json!("priority");
    }
    const REASONING_MARKER: &str = "reasoning.encrypted_content";
    result["include"] = json!([REASONING_MARKER]);

    if let Some(obj) = result.as_object_mut() {
        obj.remove("max_output_tokens");
        obj.remove("temperature");
        obj.remove("top_p");
        obj.entry("instructions".to_string()).or_insert(json!(""));
        obj.entry("tools".to_string()).or_insert(json!([]));
        obj.entry("parallel_tool_calls".to_string()).or_insert(json!(true));
        obj.insert("stream".to_string(), json!(true));
    }
}

/// 把非空的顶层 `instructions` 挪到 `input[0]` 的 developer 消息。
/// 只对不缓存顶层 instructions 的模型生效；Codex 下 content 用字符串，随后由契约补回 `instructions: ""`。
fn promote_instructions_to_developer(result: &mut Value, is_codex_oauth: bool) -> bool {
    if !uses_leading_developer_instructions(result.get("model").and_then(Value::as_str)) {
        return false;
    }
    let Some(instructions) = result
        .get("instructions")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
    else {
        return false;
    };
    let developer_message = if is_codex_oauth {
        json!({ "type": "message", "role": "developer", "content": instructions })
    } else {
        json!({ "type": "message", "role": "developer", "content": [{ "type": "input_text", "text": instructions }] })
    };
    if let Some(input) = result.get_mut("input").and_then(Value::as_array_mut) {
        input.insert(0, developer_message);
    } else {
        result["input"] = json!([developer_message]);
    }
    if let Some(obj) = result.as_object_mut() {
        obj.remove("instructions");
    }
    true
}

/// messages → Responses input：文本 / 图片 / 文档留在消息里，tool_use / tool_result / reasoning 提升为顶层项
fn convert_messages_to_input(messages: &[Value]) -> Vec<Value> {
    let mut input = Vec::new();

    for msg in messages {
        let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
        let content = msg.get("content");
        let message_input_start = input.len();

        match content {
            Some(Value::String(text)) => {
                let content_type = if role == "assistant" { "output_text" } else { "input_text" };
                input.push(json!({ "role": role, "content": [{ "type": content_type, "text": text }] }));
            }
            Some(Value::Array(blocks)) => {
                let mut message_content: Vec<Value> = Vec::new();
                let flush = |message_content: &mut Vec<Value>, input: &mut Vec<Value>| {
                    if !message_content.is_empty() {
                        input.push(json!({ "role": role, "content": message_content.clone() }));
                        message_content.clear();
                    }
                };

                for block in blocks {
                    match block.get("type").and_then(Value::as_str).unwrap_or("") {
                        "text" => {
                            if let Some(text) = block.get("text").and_then(Value::as_str) {
                                let content_type = if role == "assistant" { "output_text" } else { "input_text" };
                                message_content.push(json!({ "type": content_type, "text": text }));
                            }
                        }
                        "image" => {
                            if let Some(image) = anthropic_image_to_responses_part(block) {
                                message_content.push(image);
                            }
                        }
                        "document" => {
                            if let Some(file) = anthropic_document_to_responses_part(block) {
                                message_content.push(file);
                            }
                        }
                        "tool_use" => {
                            flush(&mut message_content, &mut input);
                            let arguments = block.get("input").cloned().unwrap_or(json!({}));
                            input.push(json!({
                                "type": "function_call",
                                "call_id": block.get("id").and_then(Value::as_str).unwrap_or(""),
                                "name": block.get("name").and_then(Value::as_str).unwrap_or(""),
                                "arguments": canonical_json_string(&arguments)
                            }));
                        }
                        "tool_result" => {
                            flush(&mut message_content, &mut input);
                            input.push(json!({
                                "type": "function_call_output",
                                "call_id": block.get("tool_use_id").and_then(Value::as_str).unwrap_or(""),
                                "output": anthropic_tool_result_to_responses_output(block)
                            }));
                        }
                        "thinking" | "redacted_thinking" => {
                            if let Some(reasoning_item) = openai_reasoning_item_from_anthropic_block(block) {
                                flush(&mut message_content, &mut input);
                                input.push(reasoning_item);
                            }
                        }
                        _ => {}
                    }
                }

                if !message_content.is_empty() {
                    input.push(json!({ "role": role, "content": message_content }));
                }
            }
            _ => {
                input.push(json!({ "role": role }));
            }
        }

        // reasoning 项只在同一轮 assistant 产出后面还跟着消息 / function_call 时才合法；
        // 只有 reasoning 的一轮会让下一次请求被拒（"reasoning item without its required following item"）
        if role == "assistant" {
            let mut has_generated_follower = false;
            for index in (message_input_start..input.len()).rev() {
                let item_type = input[index].get("type").and_then(Value::as_str);
                let is_assistant_message = input[index].get("role").and_then(Value::as_str) == Some("assistant");
                if item_type == Some("reasoning") {
                    if !has_generated_follower {
                        input.remove(index);
                    }
                } else if matches!(item_type, Some("function_call")) || is_assistant_message {
                    has_generated_follower = true;
                }
            }
        }
    }

    input
}
