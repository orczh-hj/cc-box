//! reasoning 项在 Messages ↔ Responses 之间的不透明传输。
//!
//! Anthropic Messages 协议没有字段放 OpenAI Responses 的 `reasoning` 项。为了让无状态的工具
//! 循环不丢推理中间态，把它装进带版本的 thinking 签名（或 redacted_thinking 的 data），
//! 客户端回放 assistant 消息时再还原成 `reasoning` 输入项。
//!
//! 精简移植自 cc-switch v4.0.58 `proxy/providers/reasoning_bridge.rs`
//! （MIT，Copyright (c) 2025 Jason Young，见 `third_party/cc-switch/`）。
//! 回放只保留 `reasoning` 输入项白名单内的字段：后端会不定期给输出加字段
//! （如 `status`），原样回放会被当成未知参数拒绝。

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde_json::{json, Value};

pub const REASONING_ITEM_PREFIX: &str = "ccbox-openai-reasoning-v1:";

/// 可以安全回放的字段：`encrypted_content` 是无状态回放载荷（OpenAI），
/// `id` / `summary` 是被接受的上下文，`content` 是没有加密内容时必需的明文载荷（如 DeepSeek）
const REPLAYABLE_REASONING_FIELDS: &[&str] = &["type", "id", "summary", "content", "encrypted_content"];

fn sanitize_reasoning_item(item: &Value) -> Value {
    let mut sanitized = serde_json::Map::new();
    let has_encrypted = item
        .get("encrypted_content")
        .and_then(Value::as_str)
        .is_some_and(|v| !v.is_empty());
    for field in REPLAYABLE_REASONING_FIELDS {
        // 有 encrypted_content 时明文 content 只是输出侧字段，必须丢掉，否则后端按未知参数拒绝
        if *field == "content" && has_encrypted {
            continue;
        }
        if let Some(value) = item.get(*field) {
            sanitized.insert((*field).to_string(), value.clone());
        }
    }
    Value::Object(sanitized)
}

/// reasoning 项里给用户看的推理文本：`summary` 优先，其次明文 `content`
pub(crate) fn reasoning_summary_text(item: &Value) -> String {
    let from = |key: &str, types: &[&str]| -> String {
        item.get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|part| {
                matches!(part.get("type").and_then(Value::as_str), Some(t) if types.contains(&t))
                    .then(|| part.get("text").and_then(Value::as_str))
                    .flatten()
            })
            .collect::<Vec<_>>()
            .join("")
    };
    let summary = from("summary", &["summary_text", "reasoning_text"]);
    if !summary.is_empty() {
        return summary;
    }
    from("content", &["reasoning_text", "summary_text", "text"])
}

/// 把 reasoning 项编码进 thinking 签名；非 reasoning 项返回 None
pub(crate) fn encode_openai_reasoning_item(item: &Value) -> Option<String> {
    if item.get("type").and_then(Value::as_str) != Some("reasoning") {
        return None;
    }
    let bytes = serde_json::to_vec(&sanitize_reasoning_item(item)).ok()?;
    Some(format!("{REASONING_ITEM_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes)))
}

/// 解码 thinking 签名里的 reasoning 项；不是本信封或已损坏返回 None
pub fn decode_openai_reasoning_item(encoded: &str) -> Option<Value> {
    let payload = encoded.strip_prefix(REASONING_ITEM_PREFIX)?;
    let bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
    let item: Value = serde_json::from_slice(&bytes).ok()?;
    (item.get("type").and_then(Value::as_str) == Some("reasoning"))
        .then(|| sanitize_reasoning_item(&item))
}

/// Responses 的 reasoning 输出项 → Anthropic thinking 块（签名带信封）
pub fn anthropic_block_from_openai_reasoning_item(item: &Value) -> Option<Value> {
    if item.get("type").and_then(Value::as_str) != Some("reasoning") {
        return None;
    }
    let text = reasoning_summary_text(item);
    let has_encrypted_content = item
        .get("encrypted_content")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.is_empty());
    if has_encrypted_content {
        // 只有加密内容、没有公开摘要时用空 thinking 块承载（与 Anthropic 省略 thinking 时的形状一致）
        let envelope = encode_openai_reasoning_item(item)?;
        return Some(json!({ "type": "thinking", "thinking": text, "signature": envelope }));
    }
    if !text.is_empty() {
        if let Some(envelope) = encode_openai_reasoning_item(item) {
            return Some(json!({ "type": "thinking", "thinking": text, "signature": envelope }));
        }
        return Some(json!({ "type": "thinking", "thinking": text }));
    }
    None
}

/// Anthropic thinking / redacted_thinking 块 → Responses reasoning 输入项；
/// 别的来源的签名（Anthropic 原生）解不出，返回 None
pub fn openai_reasoning_item_from_anthropic_block(block: &Value) -> Option<Value> {
    match block.get("type").and_then(Value::as_str) {
        Some("thinking") => block
            .get("signature")
            .and_then(Value::as_str)
            .and_then(decode_openai_reasoning_item),
        Some("redacted_thinking") => block
            .get("data")
            .and_then(Value::as_str)
            .and_then(decode_openai_reasoning_item),
        _ => None,
    }
}
