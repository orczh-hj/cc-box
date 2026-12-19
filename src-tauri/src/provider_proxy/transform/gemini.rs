//! Anthropic Messages ↔ Gemini Native generateContent。
//!
//! 精简移植自 cc-switch v4.0.58 的 `proxy/providers/transform_gemini.rs`、
//! `gemini_schema.rs`、`streaming_gemini.rs`（MIT，Copyright (c) 2025 Jason Young，
//! 见 `third_party/cc-switch/`）。
//!
//! 未移植上游的会话级 shadow store（在内存里保存 Gemini 原始部件与 thought 签名）。
//! 本代理无状态，三条稳定规则替代它：
//! - **thinking**：thought 部件的文本与 `thoughtSignature` 装进本代理的 reasoning 信封
//!   （文本 → `summary`，签名 → `encrypted_content`），客户端回放 thinking 块时还原成 thought 部件；
//!   没拿到签名的 thought 只展示、不回放。
//! - **functionCall 的 thought 签名**：Gemini 3 及以后校验当前轮每个步骤第一个调用的签名，
//!   无状态拿不到原值，用官方的 `skip_thought_signature_validator` 占位。
//! - **tool id**：Gemini 不给 `functionCall.id` 时按本次响应内的顺序合成 `ccbox_gemini_N`；
//!   回放时合成 id 不回传（Gemini 按调用顺序对应），真 id 原样转发。

use serde_json::{json, Map, Value};
use std::collections::HashMap;

use super::reasoning_bridge::{decode_openai_reasoning_item, encode_openai_reasoning_item, reasoning_summary_text};
use super::{
    anthropic_error_event, anthropic_event, anthropic_text_document_as_text, canonical_json_string,
    strip_leading_anthropic_billing_header, BridgeError, BridgeOutput, SseEvent, SseSplitter, StreamBridge,
};

/// 本代理合成的 tool id 前缀（Gemini 没给 id 时）
pub const SYNTHESIZED_ID_PREFIX: &str = "ccbox_gemini_";
/// Gemini 文档给出的占位签名：让 Gemini 3 接受拿不到原签名的重建历史
const SKIP_THOUGHT_SIGNATURE: &str = "skip_thought_signature_validator";
const URL_IMAGE_PLACEHOLDER: &str = "[ccbox: image not forwarded: gemini_native only supports base64 images]";
const URL_DOCUMENT_PLACEHOLDER: &str =
    "[ccbox: document not forwarded: gemini_native only supports base64 documents]";
/// 错误说明里最多保留的上游 message 长度
const ERROR_MESSAGE_MAX_CHARS: usize = 300;

// ============================================================
// 请求方向
// ============================================================

/// Anthropic Messages 请求体 → Gemini generateContent 请求体（纯结构转换，模型名原样；
/// 模型在 URL 路径里，由 `provider_protocol::generation_url` 负责）
pub fn gemini_request(body: Value) -> Value {
    let mut result = json!({});
    let messages = body.get("messages").and_then(Value::as_array);
    let model = body.get("model").and_then(Value::as_str).unwrap_or("");

    if let Some(system) = build_system_instruction(body.get("system"), messages) {
        result["systemInstruction"] = system;
    }
    if let Some(messages) = messages {
        result["contents"] = Value::Array(messages_to_contents(messages, model));
    }
    if let Some(config) = build_generation_config(&body) {
        result["generationConfig"] = config;
    }

    if let Some(tools) = body.get("tools").and_then(Value::as_array) {
        let mut declared_names: Vec<&str> = Vec::new();
        let declarations: Vec<Value> = tools
            .iter()
            .filter(|tool| !is_filtered_tool(tool))
            .filter_map(|tool| {
                let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
                declared_names.push(name);
                (!name.is_empty()).then(|| {
                    build_gemini_function_declaration(
                        name,
                        tool.get("description").and_then(Value::as_str),
                        tool.get("input_schema").cloned().unwrap_or_else(|| json!({})),
                    )
                })
            })
            .collect();
        if !declarations.is_empty() {
            result["tools"] = json!([{ "functionDeclarations": declarations }]);
        }
        if let Some(tool_config) = map_tool_choice(body.get("tool_choice"), &declared_names) {
            result["toolConfig"] = tool_config;
        }
    }

    result
}
/// Anthropic 托管的服务端工具（`web_search_20250305` 等）与 BatchTool：Gemini 没有对应物，不转发。
/// 与 responses.rs 同源
fn is_filtered_tool(tool: &Value) -> bool {
    let tool_type = tool.get("type").and_then(Value::as_str);
    tool_type.is_some_and(|t| t != "custom" && t.contains('_')) || tool_type == Some("BatchTool")
}

fn is_system_message(message: &Value) -> bool {
    message.get("role").and_then(Value::as_str) == Some("system")
}

/// system 文本：字符串或文本块数组；每段都剥开头的 Claude Code 计费头，空段丢弃
fn collect_system_texts(value: &Value) -> Vec<String> {
    if let Some(text) = value.as_str() {
        let stripped = strip_leading_anthropic_billing_header(text);
        return if stripped.is_empty() { Vec::new() } else { vec![stripped.to_string()] };
    }
    value
        .as_array()
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|block| block.get("text").and_then(Value::as_str))
                .map(strip_leading_anthropic_billing_header)
                .filter(|text| !text.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// system → `systemInstruction`。只有开头的 `role:system` 消息会被提升进来；
/// 对话中间的 system 消息（Claude Code 的 `<total_tokens>` 预算、提醒）留在原位，
/// 否则每轮都改写整段历史之前的指令、打掉上游前缀缓存
fn build_system_instruction(system: Option<&Value>, messages: Option<&Vec<Value>>) -> Option<Value> {
    let mut texts = Vec::new();
    if let Some(system) = system {
        texts.extend(collect_system_texts(system));
    }
    if let Some(messages) = messages {
        for message in messages.iter().take_while(|m| is_system_message(m)) {
            if let Some(content) = message.get("content") {
                texts.extend(collect_system_texts(content));
            }
        }
    }
    (!texts.is_empty()).then(|| json!({ "parts": [{ "text": texts.join("\n\n") }] }))
}

fn build_generation_config(body: &Value) -> Option<Value> {
    let mut config = Map::new();
    for (anthropic, gemini) in [
        ("max_tokens", "maxOutputTokens"),
        ("temperature", "temperature"),
        ("top_p", "topP"),
        ("stop_sequences", "stopSequences"),
    ] {
        if let Some(value) = body.get(anthropic) {
            config.insert(gemini.to_string(), value.clone());
        }
    }
    if let Some(thinking) = build_thinking_config(body) {
        config.insert("thinkingConfig".to_string(), thinking);
    }
    (!config.is_empty()).then(|| Value::Object(config))
}

/// 客户端要的思考强度
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestedThinking {
    Off,
    /// low / medium / high / xhigh 之一
    Effort(&'static str),
}

/// 目标模型用哪种参数控制思考
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThinkingControl {
    /// Gemini 2.5：`thinkingBudget`。`off` 是关思考时发的值
    Budget { off: u64 },
    /// Gemini 3 及以后：`thinkingLevel`。`minimal` / `medium` 表示是否收这一档
    Level { minimal: bool, medium: bool },
}

/// Claude 的 thinking / output_config.effort → Gemini `thinkingConfig`。
///
/// 档位 → 预算按 Gemini OpenAI 兼容层的官方换算：low 1024、medium 8192、high 及以上 24576。
/// Gemini 2.5 只认 `thinkingBudget`（2.5 Pro 关不掉、下限 128；2.5 Flash 关思考发 0）；
/// 3 系用 `thinkingLevel`（3 Pro 不收 medium；`minimal` 只有部分 Flash 收），两个字段同时发会 400。
/// 认不出的模型（非 `gemini-<版本>-` 开头、2.5 以前、生图 / 语音等、名字末尾带档位的中转别名）：
/// 开思考时只写 `includeThoughts`，关思考时不写。客户端没给任何思考字段时不写。
fn build_thinking_config(body: &Value) -> Option<Value> {
    let control = gemini_thinking_control(body.get("model").and_then(Value::as_str).unwrap_or(""));
    let requested = requested_thinking(body)?;
    let Some(control) = control else {
        // 认不出模型：不知道该用哪个参数，只把 thought 摘要打开（关思考时无从下手，不写）
        return matches!(requested, RequestedThinking::Effort(_)).then(|| json!({ "includeThoughts": true }));
    };
    Some(match (control, requested) {
        (ThinkingControl::Budget { off }, RequestedThinking::Off) => json!({ "thinkingBudget": off }),
        (ThinkingControl::Budget { .. }, RequestedThinking::Effort("low")) => {
            json!({ "thinkingBudget": 1024, "includeThoughts": true })
        }
        (ThinkingControl::Budget { .. }, RequestedThinking::Effort("medium")) => {
            json!({ "thinkingBudget": 8192, "includeThoughts": true })
        }
        (ThinkingControl::Budget { .. }, RequestedThinking::Effort(_)) => {
            json!({ "thinkingBudget": 24_576, "includeThoughts": true })
        }
        (ThinkingControl::Level { minimal, .. }, RequestedThinking::Off) => json!({
            "thinkingLevel": if minimal { "minimal" } else { "low" }
        }),
        (ThinkingControl::Level { .. }, RequestedThinking::Effort("low")) => {
            json!({ "thinkingLevel": "low", "includeThoughts": true })
        }
        (ThinkingControl::Level { medium: true, .. }, RequestedThinking::Effort("medium")) => {
            json!({ "thinkingLevel": "medium", "includeThoughts": true })
        }
        (ThinkingControl::Level { .. }, RequestedThinking::Effort(_)) => {
            json!({ "thinkingLevel": "high", "includeThoughts": true })
        }
    })
}

/// 读客户端要的思考强度：显式 `output_config.effort` 优先（thinking 缺省或 disabled 时算关），
/// 否则看 `thinking`：adaptive → xhigh；enabled 按预算分档；disabled → 关；都没有 → 不写
fn requested_thinking(body: &Value) -> Option<RequestedThinking> {
    let thinking_type = body.pointer("/thinking/type").and_then(Value::as_str);
    if let Some(effort) = body.pointer("/output_config/effort").and_then(Value::as_str) {
        let effort = match effort {
            "low" => "low",
            "medium" => "medium",
            "high" => "high",
            "xhigh" | "max" => "xhigh",
            _ => return None,
        };
        return Some(match thinking_type {
            None | Some("disabled") => RequestedThinking::Off,
            Some(_) => RequestedThinking::Effort(effort),
        });
    }
    match thinking_type? {
        "disabled" => Some(RequestedThinking::Off),
        "adaptive" => Some(RequestedThinking::Effort("xhigh")),
        "enabled" => {
            let budget = body.pointer("/thinking/budget_tokens").and_then(Value::as_u64);
            Some(RequestedThinking::Effort(match budget {
                Some(b) if b < 4_000 => "low",
                Some(b) if b < 16_000 => "medium",
                _ => "high",
            }))
        }
        _ => None,
    }
}

/// 按模型名判断思考参数。带厂商前缀的名字（`models/gemini-2.5-pro`）按最后一段判断
fn gemini_thinking_control(model: &str) -> Option<ThinkingControl> {
    const NON_CHAT: [&str; 7] = ["image", "tts", "live", "audio", "transcribe", "translate", "embedding"];
    let name = model.rsplit('/').next().unwrap_or(model).trim().to_ascii_lowercase();
    if name.split('-').any(|segment| NON_CHAT.contains(&segment))
        || matches!(name.rsplit('-').next(), Some("minimal" | "low" | "medium" | "high"))
    {
        return None;
    }
    let (version, family) = name.strip_prefix("gemini-")?.split_once('-')?;
    let (major, minor) = match version.split_once('.') {
        Some((major, minor)) => (major.parse::<u32>().ok()?, minor.parse::<u32>().ok()?),
        None => (version.parse::<u32>().ok()?, 0),
    };
    if major >= 3 {
        let minimal = family.starts_with("flash-lite")
            || (family.starts_with("flash") && matches!((major, minor), (3, 0) | (3, 6)));
        let medium = !((major, minor) == (3, 0) && family.starts_with("pro"));
        return Some(ThinkingControl::Level { minimal, medium });
    }
    if (major, minor) == (2, 5) {
        if family.starts_with("pro") {
            return Some(ThinkingControl::Budget { off: 128 });
        }
        if family.starts_with("flash") {
            return Some(ThinkingControl::Budget { off: 0 });
        }
    }
    None
}

fn map_tool_choice(tool_choice: Option<&Value>, declared_names: &[&str]) -> Option<Value> {
    let mode = match tool_choice? {
        Value::String(choice) => match choice.as_str() {
            "auto" => json!({ "mode": "AUTO" }),
            "none" => json!({ "mode": "NONE" }),
            _ => return None,
        },
        Value::Object(object) => match object.get("type").and_then(Value::as_str)? {
            "auto" => json!({ "mode": "AUTO" }),
            "none" => json!({ "mode": "NONE" }),
            "any" => json!({ "mode": "ANY" }),
            "tool" => {
                let name = object.get("name").and_then(Value::as_str).unwrap_or("");
                // 强制一个已被过滤掉的工具（如托管搜索）会让上游 400，退回 AUTO。与 responses.rs 同源
                if declared_names.contains(&name) {
                    json!({ "mode": "ANY", "allowedFunctionNames": [name] })
                } else {
                    json!({ "mode": "AUTO" })
                }
            }
            _ => return None,
        },
        _ => return None,
    };
    Some(json!({ "functionCallingConfig": mode }))
}

fn is_user_message(message: &Value) -> bool {
    matches!(message.get("role").and_then(Value::as_str), None | Some("user"))
}

fn has_tool_result(message: &Value) -> bool {
    message
        .get("content")
        .and_then(Value::as_array)
        .is_some_and(|blocks| blocks.iter().any(|b| b.get("type").and_then(Value::as_str) == Some("tool_result")))
}

/// 连续多条带 tool_result 的 user 消息合成一条。Anthropic 把连续同角色消息当一轮，
/// 并行调用的结果可能分散在几条里；Gemini 要求 functionResponse 数量等于 functionCall 数量，
/// 会以「the number of function response parts is equal to the number of function call parts」拒绝
fn coalesce_split_tool_result_messages(messages: &[Value]) -> Vec<Value> {
    let mergeable_content = |message: &Value| -> Option<Vec<Value>> {
        match message.get("content") {
            None => Some(Vec::new()),
            Some(Value::String(text)) => Some(vec![json!({ "type": "text", "text": text })]),
            Some(Value::Array(blocks)) => Some(blocks.clone()),
            Some(_) => None,
        }
    };
    let mut result: Option<Vec<Value>> = None;
    let mut index = 0;
    while index < messages.len() {
        let mut end = index;
        while end < messages.len() && is_user_message(&messages[end]) {
            end += 1;
        }
        if end == index {
            if let Some(result) = result.as_mut() {
                result.push(messages[index].clone());
            }
            index += 1;
            continue;
        }
        let run = &messages[index..end];
        let merged = (run.iter().filter(|m| has_tool_result(m)).count() > 1)
            .then(|| run.iter().map(mergeable_content).collect::<Option<Vec<_>>>())
            .flatten()
            .map(|blocks| json!({ "role": "user", "content": blocks.concat() }));
        match merged {
            Some(merged) => {
                result.get_or_insert_with(|| messages[..index].to_vec()).push(merged);
            }
            None => {
                if let Some(result) = result.as_mut() {
                    result.extend_from_slice(run);
                }
            }
        }
        index = end;
    }
    result.unwrap_or_else(|| messages.to_vec())
}

fn has_function_call(content: &Value) -> bool {
    content
        .get("parts")
        .and_then(Value::as_array)
        .is_some_and(|parts| parts.iter().any(|part| part.get("functionCall").is_some()))
}

fn has_function_response(content: &Value) -> bool {
    content
        .get("parts")
        .and_then(Value::as_array)
        .is_some_and(|parts| parts.iter().any(|part| part.get("functionResponse").is_some()))
}

/// Gemini 3 系：functionResponse 支持 `parts` 多媒体
fn is_gemini_3_series(model: &str) -> bool {
    gemini_major_version(model).is_some_and(|major| major >= 3)
}

/// Gemini 3 及以后校验 functionCall 的 thought 签名
fn requires_thought_signature(model: &str) -> bool {
    is_gemini_3_series(model)
}

fn gemini_major_version(model: &str) -> Option<u32> {
    let name = model.rsplit('/').next().unwrap_or(model).to_ascii_lowercase();
    let version = name.strip_prefix("gemini-")?;
    version
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .and_then(|major| major.parse::<u32>().ok())
}

fn messages_to_contents(messages: &[Value], model: &str) -> Vec<Value> {
    let messages = coalesce_split_tool_result_messages(messages);
    // tool_result 只带 tool_use_id；Gemini 的 functionResponse 必须给 name，先扫一遍历史建 id → name
    let mut tool_name_by_id: HashMap<String, String> = HashMap::new();
    for block in messages.iter().filter_map(|m| m.get("content").and_then(Value::as_array)).flatten() {
        if block.get("type").and_then(Value::as_str) == Some("tool_use") {
            if let (Some(id), Some(name)) = (
                block.get("id").and_then(Value::as_str).filter(|id| !id.is_empty()),
                block.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()),
            ) {
                tool_name_by_id.entry(id.to_string()).or_insert_with(|| name.to_string());
            }
        }
    }
    let supports_multimodal_response = is_gemini_3_series(model);
    // 开头的 system 消息已提升进 systemInstruction
    let leading_system_count = messages.iter().take_while(|m| is_system_message(m)).count();

    let mut contents: Vec<Value> = Vec::new();
    let mut deferred_system: Vec<Value> = Vec::new();

    for message in &messages[leading_system_count..] {
        // functionCall 之后必须紧跟它的 functionResponse：夹在中间的 system 消息等结果发完再出
        if !deferred_system.is_empty() && !contents.last().is_some_and(has_function_call) {
            contents.append(&mut deferred_system);
        }
        let role = message.get("role").and_then(Value::as_str).unwrap_or("user");
        if role == "system" {
            // Gemini 的 contents 没有 system 角色：留在原位、当作一轮 user 文本，历史保持只追加
            let null = Value::Null;
            let texts = collect_system_texts(message.get("content").unwrap_or(&null));
            if !texts.is_empty() {
                deferred_system.push(json!({ "role": "user", "parts": texts.into_iter().map(|t| json!({ "text": t })).collect::<Vec<_>>() }));
            }
            continue;
        }
        let gemini_role = if role == "assistant" { "model" } else { "user" };
        let parts = convert_content_to_parts(
            message.get("content"),
            role,
            &mut tool_name_by_id,
            supports_multimodal_response,
        );
        if parts.is_empty() {
            continue;
        }
        if role != "assistant" {
            // Gemini（尤其 Vertex）拒绝 functionResponse 后面还跟文本 / 媒体的 user 轮；
            // Claude Code 常在 tool_result 后面追加文本块（system reminder），拆成两个 content
            let is_function_response = |part: &Value| part.get("functionResponse").is_some();
            if parts.iter().any(is_function_response) && !parts.iter().all(is_function_response) {
                let (responses, rest): (Vec<Value>, Vec<Value>) =
                    parts.into_iter().partition(|part| part.get("functionResponse").is_some());
                contents.push(json!({ "role": gemini_role, "parts": responses }));
                contents.push(json!({ "role": gemini_role, "parts": rest }));
                continue;
            }
        }
        contents.push(json!({ "role": gemini_role, "parts": parts }));
    }
    if !deferred_system.is_empty() {
        contents.append(&mut deferred_system);
    }
    if requires_thought_signature(model) {
        fill_skip_thought_signatures(&mut contents);
    }
    contents
}

/// 给当前轮（最后一条不含 functionResponse 的 user content 之后）每个 model 步骤里
/// 第一个还没有签名的 functionCall 补官方的 skip 占位签名；并行的后续调用不动
fn fill_skip_thought_signatures(contents: &mut [Value]) {
    let turn_start = contents
        .iter()
        .rposition(|c| c.get("role").and_then(Value::as_str) == Some("user") && !has_function_response(c))
        .map_or(0, |index| index + 1);
    for content in &mut contents[turn_start..] {
        if content.get("role").and_then(Value::as_str) != Some("model") {
            continue;
        }
        let Some(first_call) = content
            .get_mut("parts")
            .and_then(Value::as_array_mut)
            .and_then(|parts| parts.iter_mut().find(|part| part.get("functionCall").is_some()))
            .and_then(Value::as_object_mut)
        else {
            continue;
        };
        let has_signature = ["thoughtSignature", "thought_signature"]
            .iter()
            .any(|field| first_call.get(*field).and_then(Value::as_str).is_some_and(|s| !s.is_empty()));
        if !has_signature {
            first_call.remove("thought_signature");
            first_call.insert("thoughtSignature".to_string(), json!(SKIP_THOUGHT_SIGNATURE));
        }
    }
}

fn inline_data(block: &Value, default_media_type: &str) -> Option<Value> {
    let source = block.get("source")?;
    let data = source.get("data").and_then(Value::as_str).filter(|d| !d.is_empty())?;
    Some(json!({
        "inlineData": {
            "mimeType": source.get("media_type").and_then(Value::as_str).unwrap_or(default_media_type),
            "data": data
        }
    }))
}

fn is_synthesized_tool_id(id: &str) -> bool {
    id.starts_with(SYNTHESIZED_ID_PREFIX)
}

fn convert_content_to_parts(
    content: Option<&Value>,
    role: &str,
    tool_name_by_id: &mut HashMap<String, String>,
    supports_multimodal_response: bool,
) -> Vec<Value> {
    let Some(content) = content else {
        return Vec::new();
    };
    if let Some(text) = content.as_str() {
        return vec![json!({ "text": text })];
    }
    let Some(blocks) = content.as_array() else {
        return Vec::new();
    };

    let mut parts: Vec<Value> = Vec::new();
    for block in blocks {
        match block.get("type").and_then(Value::as_str).unwrap_or("") {
            "text" => {
                if let Some(text) = block.get("text").and_then(Value::as_str) {
                    parts.push(json!({ "text": text }));
                }
            }
            "image" => {
                // Gemini Native 只收 base64 内联数据：URL 图片无法保真，降级成固定说明文本
                parts.push(inline_data(block, "image/png").unwrap_or_else(|| json!({ "text": URL_IMAGE_PLACEHOLDER })));
            }
            "document" => {
                if let Some(text) = anthropic_text_document_as_text(block) {
                    parts.push(json!({ "text": text }));
                } else {
                    parts.push(inline_data(block, "application/pdf").unwrap_or_else(|| json!({ "text": URL_DOCUMENT_PLACEHOLDER })));
                }
            }
            "tool_use" if role == "assistant" => {
                let id = block.get("id").and_then(Value::as_str).unwrap_or("");
                let name = block.get("name").and_then(Value::as_str).unwrap_or("");
                if !id.is_empty() && !name.is_empty() {
                    tool_name_by_id.insert(id.to_string(), name.to_string());
                }
                let mut function_call = json!({ "name": name, "args": block.get("input").cloned().unwrap_or_else(|| json!({})) });
                // 合成 id 是本代理的内部标识，不回传：Gemini 按调用顺序对应
                if !id.is_empty() && !is_synthesized_tool_id(id) {
                    function_call["id"] = json!(id);
                }
                parts.push(json!({ "functionCall": function_call }));
            }
            "tool_result" => {
                let tool_use_id = block.get("tool_use_id").and_then(Value::as_str).unwrap_or("");
                let name = tool_name_by_id
                    .get(tool_use_id)
                    .cloned()
                    .or_else(|| {
                        blocks.iter().find_map(|b| {
                            match (b.get("type").and_then(Value::as_str), b.get("id").and_then(Value::as_str)) {
                                (Some("tool_use"), Some(id)) if id == tool_use_id => b.get("name").and_then(Value::as_str).map(str::to_string),
                                _ => None,
                            }
                        })
                    })
                    .unwrap_or_else(|| "unknown_tool".to_string());

                let mut response = normalize_tool_result_response(block.get("content"));
                if block.get("is_error").and_then(Value::as_bool) == Some(true) {
                    response["error"] = json!(true);
                }
                let media: Vec<Value> = block
                    .get("content")
                    .and_then(Value::as_array)
                    .map(|blocks| blocks.iter().filter_map(|b| inline_data(b, "image/png")).collect())
                    .unwrap_or_default();
                let mut function_response = json!({ "name": name, "response": response });
                if !tool_use_id.is_empty() && !is_synthesized_tool_id(tool_use_id) {
                    function_response["id"] = json!(tool_use_id);
                }
                if supports_multimodal_response && !media.is_empty() {
                    function_response["parts"] = Value::Array(media);
                    parts.push(json!({ "functionResponse": function_response }));
                } else {
                    parts.push(json!({ "functionResponse": function_response }));
                    if !media.is_empty() {
                        parts.push(json!({ "text": format!("[ccbox: media output of tool call {tool_use_id}]") }));
                        parts.extend(media);
                    }
                }
            }
            "thinking" | "redacted_thinking" => {
                // 本信封的 thinking 还原成 thought 部件；别的来源的签名解不出，丢弃
                if let Some(item) = decode_openai_reasoning_item(
                    block.get("signature").or_else(|| block.get("data")).and_then(Value::as_str).unwrap_or(""),
                ) {
                    let mut thought = json!({ "thought": true, "text": reasoning_summary_text(&item) });
                    if let Some(signature) = item.get("encrypted_content").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                        thought["thoughtSignature"] = json!(signature);
                    }
                    parts.push(thought);
                }
            }
            _ => {}
        }
    }
    parts
}

/// tool_result 内容 → `functionResponse.response`：字符串直接给；块数组取文本用 \n 拼；
/// 没有文本块时把块数组原样给；空内容给空串
fn normalize_tool_result_response(content: Option<&Value>) -> Value {
    let inner = match content {
        Some(Value::String(text)) => json!(text),
        Some(Value::Array(blocks)) => {
            let texts: Vec<&str> = blocks
                .iter()
                .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|b| b.get("text").and_then(Value::as_str))
                .collect();
            if texts.is_empty() { Value::Array(blocks.clone()) } else { json!(texts.join("\n")) }
        }
        Some(value) => value.clone(),
        None => json!(""),
    };
    json!({ "content": inner })
}

// ---------- 工具 schema ----------

/// Anthropic 工具 schema → Gemini `FunctionDeclaration`：`parameters` 是受限的 Schema 子集，
/// 遇到它不认的关键字时改走原样的 JSON Schema（`parametersJsonSchema`）
fn build_gemini_function_declaration(name: &str, description: Option<&str>, input_schema: Value) -> Value {
    let schema = ensure_object_schema(normalize_json_schema(input_schema));
    let mut declaration = Map::new();
    declaration.insert("name".to_string(), json!(name));
    declaration.insert("description".to_string(), json!(description.unwrap_or("")));
    if requires_parameters_json_schema(&schema) {
        declaration.insert("parametersJsonSchema".to_string(), schema);
    } else {
        declaration.insert("parameters".to_string(), to_gemini_schema(schema));
    }
    Value::Object(declaration)
}

/// 去掉 JSON Schema 专有的 `$schema` / `$id`
fn normalize_json_schema(schema: Value) -> Value {
    match schema {
        Value::Object(mut obj) => {
            obj.remove("$schema");
            obj.remove("$id");
            for key in ["properties"] {
                if let Some(properties) = obj.get_mut(key).and_then(Value::as_object_mut) {
                    for value in properties.values_mut() {
                        *value = normalize_json_schema(value.take());
                    }
                }
            }
            if let Some(items) = obj.get_mut("items") {
                *items = normalize_json_schema(items.take());
            }
            for key in ["anyOf", "oneOf", "allOf", "prefixItems"] {
                if let Some(values) = obj.get_mut(key).and_then(Value::as_array_mut) {
                    for value in values.iter_mut() {
                        *value = normalize_json_schema(value.take());
                    }
                }
            }
            for key in ["not", "if", "then", "else", "additionalProperties"] {
                if let Some(value) = obj.get_mut(key) {
                    *value = normalize_json_schema(value.take());
                }
            }
            Value::Object(obj)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(normalize_json_schema).collect()),
        other => other,
    }
}

/// Vertex 拒绝没有显式 `type: "object"` 的 parameters；无参工具常缺 type，补成 `{type:object, properties:{}}`
fn ensure_object_schema(schema: Value) -> Value {
    match schema {
        Value::Object(mut obj) => {
            obj.entry("type".to_string()).or_insert_with(|| json!("object"));
            if obj.get("type").and_then(Value::as_str) == Some("object") {
                obj.entry("properties".to_string()).or_insert_with(|| json!({}));
            }
            Value::Object(obj)
        }
        other => other,
    }
}

fn requires_parameters_json_schema(schema: &Value) -> bool {
    match schema {
        Value::Object(obj) => object_requires_parameters_json_schema(obj),
        Value::Array(values) => values.iter().any(requires_parameters_json_schema),
        _ => false,
    }
}

fn object_requires_parameters_json_schema(obj: &Map<String, Value>) -> bool {
    for (key, value) in obj {
        match key.as_str() {
            "type" => {
                if value.is_array() {
                    return true;
                }
            }
            // Gemini `Schema.enum` 只收字符串；整数 / 布尔枚举会让整个请求失败
            "enum" => {
                if !value.as_array().is_some_and(|values| values.iter().all(Value::is_string)) {
                    return true;
                }
            }
            "format" | "title" | "description" | "nullable" | "maxItems" | "minItems" | "required"
            | "minProperties" | "maxProperties" | "minLength" | "maxLength" | "pattern" | "example"
            | "propertyOrdering" | "default" | "minimum" | "maximum" => {}
            "properties" => {
                let Some(properties) = value.as_object() else {
                    return true;
                };
                if properties.values().any(requires_parameters_json_schema) {
                    return true;
                }
            }
            "items" => {
                if !value.is_object() || requires_parameters_json_schema(value) {
                    return true;
                }
            }
            "anyOf" => {
                let Some(values) = value.as_array() else {
                    return true;
                };
                if values.iter().any(requires_parameters_json_schema) {
                    return true;
                }
            }
            // 其余都是 Gemini `parameters` 不接受的 JSON Schema 关键字；不认识的也保守处理
            _ => return true,
        }
    }
    false
}

fn to_gemini_schema(schema: Value) -> Value {
    match schema {
        Value::Object(obj) => {
            let mut result = Map::new();
            for (key, value) in obj {
                match key.as_str() {
                    "type" | "format" | "title" | "description" | "nullable" | "enum" | "maxItems"
                    | "minItems" | "required" | "minProperties" | "maxProperties" | "minLength"
                    | "maxLength" | "pattern" | "example" | "propertyOrdering" | "default"
                    | "minimum" | "maximum" => {
                        result.insert(key, value);
                    }
                    "properties" => {
                        if let Some(properties) = value.as_object() {
                            let converted = properties.iter().map(|(name, property)| (name.clone(), to_gemini_schema(property.clone()))).collect();
                            result.insert("properties".to_string(), Value::Object(converted));
                        }
                    }
                    "items" if value.is_object() => {
                        result.insert("items".to_string(), to_gemini_schema(value));
                    }
                    "anyOf" => {
                        if let Some(values) = value.as_array() {
                            result.insert("anyOf".to_string(), Value::Array(values.iter().cloned().map(to_gemini_schema).collect()));
                        }
                    }
                    _ => {}
                }
            }
            Value::Object(result)
        }
        other => other,
    }
}

// ============================================================
// 响应方向
// ============================================================

/// 一次 functionCall 的累计快照。`id` 是 Gemini 给的真 id；缺省时输出阶段按顺序合成
#[derive(Debug, Clone)]
struct ToolCall {
    id: Option<String>,
    name: String,
    args: Value,
}

/// 一个开着的内容块：index 与已发出的累计文本（上游可能按累计快照发，只发新增部分）
#[derive(Debug, Default)]
struct OpenBlock {
    index: Option<u64>,
    accumulated: String,
}

/// 两类可开的内容块
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Text,
    Thinking,
}

/// Gemini `streamGenerateContent?alt=sse` → Anthropic Messages SSE 的推送式桥接。
///
/// Gemini 每帧是 `GenerateContentResponse` 的一块：文本按增量或累计快照到 `parts[].text`，
/// thought 在 `thought:true` 的部件上，工具调用是完整的 `functionCall` 部件（会在后续帧重复出现）。
/// 事件顺序：`message_start` → thinking 块 → text 块 → tool_use 块 → `message_delta` → `message_stop`。
#[derive(Debug)]
pub struct GeminiStreamBridge {
    requested_model: String,
    splitter: SseSplitter,
    /// 已终结（正常收尾或出错）：之后不再产出
    done: bool,
    message_id: Option<String>,
    has_sent_message_start: bool,
    /// 收到过任何有效帧：EOF 时据此区分「空响应」与「被截断」
    saw_payload: bool,
    next_index: u64,
    text: OpenBlock,
    thinking: OpenBlock,
    /// thought 部件带的 thoughtSignature（取最近一次）
    thinking_signature: Option<String>,
    tool_calls: Vec<ToolCall>,
    latest_usage: Option<Value>,
    finish_reason: Option<String>,
    blocked: Option<String>,
}

impl GeminiStreamBridge {
    pub fn new(requested_model: &str) -> Self {
        Self {
            requested_model: requested_model.to_string(),
            splitter: SseSplitter::default(),
            done: false,
            message_id: None,
            has_sent_message_start: false,
            saw_payload: false,
            next_index: 0,
            text: OpenBlock::default(),
            thinking: OpenBlock::default(),
            thinking_signature: None,
            tool_calls: Vec::new(),
            latest_usage: None,
            finish_reason: None,
            blocked: None,
        }
    }

    /// 上游给了完整非流式 JSON：当作一帧处理，再走正常收尾
    fn complete_json(&mut self, body: &Value) -> BridgeOutput {
        if self.done {
            return BridgeOutput::ok(String::new());
        }
        self.done = true;
        let mut out = String::new();
        if let Err(error) = self.process_chunk(body, &mut out) {
            return Self::fail(out, error);
        }
        match self.complete(&mut out) {
            Ok(()) => BridgeOutput::ok(out),
            Err(error) => Self::fail(out, error),
        }
    }

    fn fail(mut out: String, error: BridgeError) -> BridgeOutput {
        out.push_str(&anthropic_error_event(&error));
        BridgeOutput { text: out, error: Some(error) }
    }

    fn handle_event(&mut self, event: &SseEvent, out: &mut String) -> Result<(), BridgeError> {
        let data = event.data.trim();
        if data.is_empty() || data == "[DONE]" {
            return Ok(());
        }
        // 坏 JSON 的帧跳过，不让一次坏帧打断整条流
        let Ok(value) = serde_json::from_str::<Value>(data) else {
            return Ok(());
        };
        self.process_chunk(&value, out)
    }

    fn process_chunk(&mut self, value: &Value, out: &mut String) -> Result<(), BridgeError> {
        if let Some(error) = value.get("error").filter(|e| e.is_object() || e.is_string()) {
            return Err(BridgeError::new("upstream.error_event", upstream_error_message(error)));
        }
        self.saw_payload = true;
        if self.message_id.is_none() {
            self.message_id = value
                .get("responseId")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .map(str::to_string);
        }
        // usageMetadata 每帧是整次请求的快照；结尾可能单独来一帧只带 usage（缓存命中数常只在这帧给）
        if let Some(usage) = value.get("usageMetadata").filter(|u| u.is_object()) {
            self.latest_usage = Some(usage.clone());
        }
        if !self.has_sent_message_start {
            out.push_str(&anthropic_event(
                "message_start",
                &json!({
                    "type": "message_start",
                    "message": {
                        "id": self.message_id.clone().unwrap_or_default(),
                        "type": "message",
                        "role": "assistant",
                        "model": self.requested_model,
                        "content": [],
                        "stop_reason": null,
                        "stop_sequence": null,
                        "usage": build_anthropic_usage(self.latest_usage.as_ref())
                    }
                }),
            ));
            self.has_sent_message_start = true;
        }
        if let Some(reason) = value.pointer("/promptFeedback/blockReason").and_then(Value::as_str) {
            self.blocked = Some(reason.to_string());
        }
        if let Some(candidate) = value.get("candidates").and_then(Value::as_array).and_then(|c| c.first()) {
            if let Some(reason) = candidate.get("finishReason").and_then(Value::as_str).filter(|r| !r.is_empty()) {
                self.finish_reason = Some(reason.to_string());
            }
            if let Some(parts) = candidate.pointer("/content/parts").and_then(Value::as_array) {
                self.handle_parts(parts, out);
            }
        }
        Ok(())
    }

    fn handle_parts(&mut self, parts: &[Value], out: &mut String) {
        let mut thought_text = String::new();
        let mut thought_signature: Option<String> = None;
        let mut visible_text = String::new();
        let mut incoming_calls: Vec<ToolCall> = Vec::new();

        for part in parts {
            let is_thought = part.get("thought").and_then(Value::as_bool) == Some(true);
            if let Some(call) = part.get("functionCall") {
                incoming_calls.push(ToolCall {
                    // 有的中转把缺失的 id 序列化成空串：按缺失处理
                    id: call.get("id").and_then(Value::as_str).filter(|id| !id.is_empty()).map(str::to_string),
                    name: call.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                    args: call.get("args").cloned().unwrap_or_else(|| json!({})),
                });
                continue;
            }
            let signature = part
                .get("thoughtSignature")
                .or_else(|| part.get("thought_signature"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty());
            if let (true, Some(signature)) = (is_thought, signature) {
                thought_signature = Some(signature.to_string());
            }
            if let Some(text) = part.get("text").and_then(Value::as_str) {
                if is_thought {
                    thought_text.push_str(text);
                } else {
                    visible_text.push_str(text);
                }
            }
        }

        if !thought_text.is_empty() {
            // Anthropic 的块不能交错：thought 又来了，先把开着的文本块收掉
            self.close(Slot::Text, out);
            let delta = take_delta(&mut self.thinking.accumulated, &thought_text);
            if !delta.is_empty() {
                let index = self.ensure_open(Slot::Thinking, out);
                out.push_str(&anthropic_event(
                    "content_block_delta",
                    &json!({ "type": "content_block_delta", "index": index, "delta": { "type": "thinking_delta", "thinking": delta } }),
                ));
            }
        }
        if thought_signature.is_some() {
            self.thinking_signature = thought_signature;
        }
        // 正文 / 工具调用到了，thinking 块到此结束（签名在其 stop 之前发出）
        if !visible_text.is_empty() || !incoming_calls.is_empty() {
            self.close_thinking(out);
        }
        if !visible_text.is_empty() {
            let delta = take_delta(&mut self.text.accumulated, &visible_text);
            if !delta.is_empty() {
                let index = self.ensure_open(Slot::Text, out);
                out.push_str(&anthropic_event(
                    "content_block_delta",
                    &json!({ "type": "content_block_delta", "index": index, "delta": { "type": "text_delta", "text": delta } }),
                ));
            }
        }
        self.merge_tool_calls(incoming_calls);
    }

    fn block(&mut self, slot: Slot) -> &mut OpenBlock {
        match slot {
            Slot::Text => &mut self.text,
            Slot::Thinking => &mut self.thinking,
        }
    }

    /// 保证该种块是开着的：第一次用时分配 index 并发 `content_block_start`
    fn ensure_open(&mut self, slot: Slot, out: &mut String) -> u64 {
        if let Some(index) = self.block(slot).index {
            return index;
        }
        let index = self.next_index;
        self.next_index += 1;
        self.block(slot).index = Some(index);
        let content_block = match slot {
            Slot::Thinking => json!({ "type": "thinking", "thinking": "" }),
            Slot::Text => json!({ "type": "text", "text": "" }),
        };
        out.push_str(&anthropic_event(
            "content_block_start",
            &json!({ "type": "content_block_start", "index": index, "content_block": content_block }),
        ));
        index
    }

    /// 收掉文本块
    fn close(&mut self, slot: Slot, out: &mut String) {
        let block = self.block(slot);
        if let Some(index) = block.index.take() {
            out.push_str(&anthropic_event("content_block_stop", &json!({ "type": "content_block_stop", "index": index })));
        }
        block.accumulated.clear();
    }

    /// 收掉 thinking 块：有签名先发 `signature_delta`（本信封），再发 stop。
    /// 没有签名的 thought 只展示、不回放（客户端回放时解不出信封会丢弃）
    fn close_thinking(&mut self, out: &mut String) {
        if let Some(index) = self.thinking.index {
            if let Some(signature) = self.thinking_signature.take() {
                let item = json!({
                    "type": "reasoning",
                    "summary": [ { "type": "summary_text", "text": self.thinking.accumulated } ],
                    "encrypted_content": signature
                });
                if let Some(envelope) = encode_openai_reasoning_item(&item) {
                    out.push_str(&anthropic_event(
                        "content_block_delta",
                        &json!({ "type": "content_block_delta", "index": index, "delta": { "type": "signature_delta", "signature": envelope } }),
                    ));
                }
            }
        }
        self.close(Slot::Thinking, out);
    }

    /// 合并工具调用快照。Gemini 的流会把同一个 functionCall 在后续帧里重复给出（可能是累计快照）：
    /// 两边都有真 id 时按 id 对应；否则按在 parts 里的位置对应（并行的无 id 调用靠位置区分，
    /// 不能按 name，否则两次同名调用会被并成一次）。先无 id、后补上真 id 时升级成真 id
    fn merge_tool_calls(&mut self, incoming: Vec<ToolCall>) {
        for (position, mut call) in incoming.into_iter().enumerate() {
            let existing_index = match call.id.as_deref() {
                Some(id) => self
                    .tool_calls
                    .iter()
                    .position(|existing| existing.id.as_deref() == Some(id))
                    .or_else(|| self.tool_calls.get(position).filter(|e| e.id.is_none()).map(|_| position)),
                None => self.tool_calls.get(position).filter(|e| e.id.is_none()).map(|_| position),
            };
            match existing_index {
                Some(index) => {
                    if call.id.is_none() {
                        call.id = self.tool_calls[index].id.clone();
                    }
                    self.tool_calls[index] = call;
                }
                None => self.tool_calls.push(call),
            }
        }
    }

    /// EOF：收尾。没有 finishReason 却有工具调用或 thinking 还开着 → 截断；
    /// 一个有效帧都没有 → 空响应；否则按顺序收块、发工具块与终结事件
    fn complete(&mut self, out: &mut String) -> Result<(), BridgeError> {
        let has_tools = !self.tool_calls.is_empty();
        if !self.saw_payload {
            return Err(BridgeError::new("upstream.empty_response", "upstream returned an empty response"));
        }
        if self.finish_reason.is_none() && (has_tools || self.thinking.index.is_some()) {
            // 已经发出的正文是有效的，先把它收干净；不完整的工具调用 / thinking 不当成结果发
            self.close(Slot::Text, out);
            return Err(BridgeError::new(
                "upstream.stream_truncated",
                "upstream stream ended before the response was complete",
            ));
        }
        self.close_thinking(out);
        self.close(Slot::Text, out);

        // 被安全过滤器整体拦下（没有任何 candidates）：给一段说明文本
        if let Some(reason) = self.blocked.clone() {
            if self.next_index == 0 {
                let index = self.ensure_open(Slot::Text, out);
                out.push_str(&anthropic_event(
                    "content_block_delta",
                    &json!({ "type": "content_block_delta", "index": index, "delta": { "type": "text_delta", "text": format!("Request blocked by Gemini safety filters: {reason}") } }),
                ));
                self.close(Slot::Text, out);
            }
        }

        // 工具调用统一放在文本之后（上游同理）：流式阶段 tool_use 块不必与文本交错
        for (position, call) in self.tool_calls.iter().enumerate() {
            let index = self.next_index;
            self.next_index += 1;
            let id = call.id.clone().unwrap_or_else(|| format!("{SYNTHESIZED_ID_PREFIX}{}", position + 1));
            out.push_str(&anthropic_event(
                "content_block_start",
                &json!({ "type": "content_block_start", "index": index, "content_block": { "type": "tool_use", "id": id, "name": call.name } }),
            ));
            out.push_str(&anthropic_event(
                "content_block_delta",
                &json!({ "type": "content_block_delta", "index": index, "delta": { "type": "input_json_delta", "partial_json": canonical_json_string(&call.args) } }),
            ));
            out.push_str(&anthropic_event("content_block_stop", &json!({ "type": "content_block_stop", "index": index })));
        }

        let stop_reason = map_finish_reason(self.finish_reason.as_deref(), has_tools, self.blocked.is_some());
        out.push_str(&anthropic_event(
            "message_delta",
            &json!({
                "type": "message_delta",
                "delta": { "stop_reason": stop_reason, "stop_sequence": null },
                "usage": build_anthropic_usage(self.latest_usage.as_ref())
            }),
        ));
        out.push_str(&anthropic_event("message_stop", &json!({ "type": "message_stop" })));
        Ok(())
    }
}

/// 上游帧里的增量 / 累计文本 → 只把新增部分发出去。
/// 入参以已发出的文本开头说明上游在发累计快照，否则是增量
fn take_delta(accumulated: &mut String, incoming: &str) -> String {
    if incoming.starts_with(accumulated.as_str()) {
        let delta = incoming[accumulated.len()..].to_string();
        *accumulated = incoming.to_string();
        delta
    } else {
        accumulated.push_str(incoming);
        incoming.to_string()
    }
}

fn upstream_error_message(error: &Value) -> String {
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| error.as_str())
        .unwrap_or("unknown upstream error");
    let mut detail = format!("Gemini error: {message}");
    if detail.chars().count() > ERROR_MESSAGE_MAX_CHARS {
        detail = detail.chars().take(ERROR_MESSAGE_MAX_CHARS).collect::<String>() + "…";
    }
    detail
}

/// Gemini `usageMetadata` → Anthropic usage。Gemini 的 promptTokenCount 含缓存命中，
/// Anthropic 的 input_tokens 不含：先扣出来单列 cache_read_input_tokens
fn build_anthropic_usage(usage: Option<&Value>) -> Value {
    let (prompt, cached, output) = match usage {
        None => (0u64, 0u64, 0u64),
        Some(usage) => {
            let count = |key: &str| usage.get(key).and_then(Value::as_u64);
            let prompt = count("promptTokenCount").unwrap_or(0);
            let cached = count("cachedContentTokenCount").unwrap_or(0);
            let output = match (count("candidatesTokenCount"), count("thoughtsTokenCount")) {
                (None, None) => count("totalTokenCount").unwrap_or(0).saturating_sub(prompt),
                (candidates, thoughts) => candidates.unwrap_or(0) + thoughts.unwrap_or(0),
            };
            (prompt, cached, output)
        }
    };
    let mut result = json!({ "input_tokens": prompt.saturating_sub(cached), "output_tokens": output });
    if cached > 0 {
        result["cache_read_input_tokens"] = json!(cached);
    }
    result
}

fn map_finish_reason(reason: Option<&str>, has_tools: bool, blocked: bool) -> &'static str {
    if blocked {
        return "refusal";
    }
    match reason {
        Some("MAX_TOKENS") => "max_tokens",
        Some("SAFETY") | Some("RECITATION") | Some("SPII") | Some("BLOCKLIST") | Some("PROHIBITED_CONTENT") => "refusal",
        _ if has_tools => "tool_use",
        _ => "end_turn",
    }
}

impl StreamBridge for GeminiStreamBridge {
    fn push(&mut self, chunk: &[u8]) -> BridgeOutput {
        if self.done {
            return BridgeOutput::ok(String::new());
        }
        let mut out = String::new();
        for event in self.splitter.push(chunk) {
            if let Err(error) = self.handle_event(&event, &mut out) {
                self.done = true;
                return Self::fail(out, error);
            }
        }
        BridgeOutput::ok(out)
    }

    fn finish(&mut self) -> BridgeOutput {
        if self.done {
            return BridgeOutput::ok(String::new());
        }
        self.done = true;
        let mut out = String::new();
        for event in self.splitter.finish() {
            if let Err(error) = self.handle_event(&event, &mut out) {
                return Self::fail(out, error);
            }
        }
        match self.complete(&mut out) {
            Ok(()) => BridgeOutput::ok(out),
            Err(error) => Self::fail(out, error),
        }
    }

    fn json_body(&mut self, body: &Value) -> BridgeOutput {
        self.complete_json(body)
    }
}
