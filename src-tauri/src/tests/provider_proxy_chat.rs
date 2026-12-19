//! Anthropic Messages ↔ OpenAI Chat Completions 单元测试。
//!
//! 期望值按 Chat Completions 与 Anthropic Messages 的公开格式手写，不从实现反抄：
//! - 请求：system / user / assistant / tool 角色；`tool_calls[].id` 与 `tool_call_id` 对应；
//!   工具定义是 `{"type":"function","function":{name,description,parameters}}`
//! - 流式：`choices[0].delta` 的 `content` / `reasoning_content` / `tool_calls[]`（按 `index` 分片），
//!   `finish_reason`，末尾 `usage` chunk 与 `data: [DONE]`
//! - Anthropic SSE：`message_start → content_block_start/delta/stop → message_delta → message_stop`

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde_json::{json, Value};

use crate::provider_proxy::transform::chat::{chat_request, ChatStreamBridge};
use crate::provider_proxy::transform::{BridgeError, StreamBridge};

// ---------- 测试辅助 ----------

/// 跑完整个流：同一个桥接实例逐块喂入 + finish，返回 Anthropic 事件列表
fn run(chunks: &[&str]) -> Vec<(String, Value)> {
    let mut bridge = ChatStreamBridge::new("gpt-4o");
    let mut out = String::new();
    for chunk in chunks {
        out.push_str(&bridge.push(chunk.as_bytes()).text);
    }
    out.push_str(&bridge.finish().text);
    parse_events(&out)
}

/// 跑完整个流并返回最终错误（没有收尾错误时为 None）
fn run_err(chunks: &[&str]) -> (String, Option<BridgeError>) {
    let mut bridge = ChatStreamBridge::new("gpt-4o");
    let mut text = String::new();
    let mut error = None;
    for chunk in chunks {
        let out = bridge.push(chunk.as_bytes());
        text.push_str(&out.text);
        if out.error.is_some() {
            error = out.error;
        }
    }
    let out = bridge.finish();
    text.push_str(&out.text);
    if out.error.is_some() {
        error = out.error;
    }
    (text, error)
}

/// 解析桥接输出的 Anthropic SSE 文本
fn parse_events(text: &str) -> Vec<(String, Value)> {
    text.split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            let mut event = String::new();
            let mut data = String::new();
            for line in block.lines() {
                if let Some(v) = line.strip_prefix("event: ") {
                    event = v.to_string();
                } else if let Some(v) = line.strip_prefix("data: ") {
                    data = v.to_string();
                }
            }
            (event, serde_json::from_str(&data).expect("data line is JSON"))
        })
        .collect()
}

fn sse(data: &Value) -> String {
    format!("data: {data}\n\n")
}

fn ev(event: &str, data: Value) -> (String, Value) {
    (event.to_string(), data)
}

/// 手工构造一个 reasoning 信封（与 reasoning_bridge 的载荷格式一致）
fn envelope(content_text: &str) -> String {
    let item = json!({
        "type": "reasoning",
        "summary": [],
        "content": [ { "type": "reasoning_text", "text": content_text } ]
    });
    format!(
        "ccbox-openai-reasoning-v1:{}",
        URL_SAFE_NO_PAD.encode(serde_json::to_vec(&item).unwrap())
    )
}

// ---------- 请求方向 ----------

// system：字符串形式进 system 消息并剥开头的计费头；数组块用空行拼接、空块丢弃
#[test]
fn Chat_System_001() {
    let out = chat_request(json!({
        "model": "gpt-4o",
        "system": "x-anthropic-billing-header: cch=abc\nYou are Claude Code."
    }));
    assert_eq!(
        out["messages"],
        json!([ { "role": "system", "content": "You are Claude Code." } ])
    );

    let arr = chat_request(json!({
        "model": "gpt-4o",
        "system": [
            { "type": "text", "text": "A" },
            { "type": "text", "text": "" },
            { "type": "text", "text": "x-anthropic-billing-header: cch=1\nB" }
        ]
    }));
    assert_eq!(arr["messages"][0], json!({ "role": "system", "content": "A\n\nB" }));
}

// 会话中途的 system 消息降级成 user 文本并留在原位；夹在 tool_calls 与 tool 结果之间的
// system 挪到结果之后（工具调用与结果必须相邻）
#[test]
fn Chat_MidConversationSystem_002() {
    let out = chat_request(json!({
        "model": "gpt-4o",
        "system": "S",
        "messages": [
            { "role": "user", "content": "u1" },
            { "role": "system", "content": "S2" },
            { "role": "user", "content": "u2" },
            { "role": "assistant", "content": [ { "type": "tool_use", "id": "c1", "name": "Bash", "input": {} } ] },
            { "role": "system", "content": "S3" },
            { "role": "user", "content": [ { "type": "tool_result", "tool_use_id": "c1", "content": "ok" } ] }
        ]
    }));
    assert_eq!(
        out["messages"],
        json!([
            { "role": "system", "content": "S" },
            { "role": "user", "content": "u1" },
            { "role": "user", "content": "S2" },
            { "role": "user", "content": "u2" },
            { "role": "assistant", "content": null, "tool_calls": [
                { "id": "c1", "type": "function", "function": { "name": "Bash", "arguments": "{}" } }
            ] },
            { "role": "tool", "tool_call_id": "c1", "content": "ok" },
            { "role": "user", "content": "S3" }
        ])
    );
}

// 文本与多模态：单个 text 块简化成字符串；图片 base64 → data URL、URL 原样；文本文档 → 文本部件
#[test]
fn Chat_TextAndMedia_003() {
    let out = chat_request(json!({
        "model": "gpt-4o",
        "messages": [
            { "role": "user", "content": "plain" },
            { "role": "user", "content": [
                { "type": "text", "text": "look" },
                { "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": "AAA=" } },
                { "type": "image", "source": { "type": "url", "url": "https://img.example/y.png" } },
                { "type": "document", "title": "a.txt", "source": { "type": "text", "data": "body" } }
            ] },
            { "role": "user", "content": [ { "type": "text", "text": "only" } ] }
        ]
    }));
    assert_eq!(out["messages"][0], json!({ "role": "user", "content": "plain" }));
    assert_eq!(
        out["messages"][1]["content"],
        json!([
            { "type": "text", "text": "look" },
            { "type": "image_url", "image_url": { "url": "data:image/png;base64,AAA=" } },
            { "type": "image_url", "image_url": { "url": "https://img.example/y.png" } },
            { "type": "text", "text": "<document title=\"a.txt\">\nbody\n</document>" }
        ])
    );
    assert_eq!(out["messages"][2], json!({ "role": "user", "content": "only" }));
}

// 工具历史：tool_use → assistant.tool_calls（arguments 是规范 JSON 串、id 原样）；
// tool_result → role=tool 消息（tool_call_id 原样），出错的在最前面加错误标记
#[test]
fn Chat_ToolHistory_004() {
    let out = chat_request(json!({
        "model": "gpt-4o",
        "messages": [
            { "role": "assistant", "content": [
                { "type": "text", "text": "Let me run it." },
                { "type": "tool_use", "id": "call_01", "name": "Bash", "input": { "command": "ls", "b": 1, "a": 2 } }
            ] },
            { "role": "user", "content": [
                { "type": "tool_result", "tool_use_id": "call_01", "content": "a.txt" },
                { "type": "tool_result", "tool_use_id": "call_02", "is_error": true, "content": [ { "type": "text", "text": "boom" }, { "type": "text", "text": "line2" } ] }
            ] }
        ]
    }));
    assert_eq!(
        out["messages"],
        json!([
            { "role": "assistant", "content": "Let me run it.", "tool_calls": [
                { "id": "call_01", "type": "function", "function": { "name": "Bash", "arguments": "{\"a\":2,\"b\":1,\"command\":\"ls\"}" } }
            ] },
            { "role": "tool", "tool_call_id": "call_01", "content": "a.txt" },
            { "role": "tool", "tool_call_id": "call_02", "content": "[ccbox:tool-result-error]\nboom\nline2" }
        ])
    );
}

// tools 定义与 tool_choice：过滤托管工具与 BatchTool；any → required；指定已过滤的工具退回 auto
#[test]
fn Chat_Tools_005() {
    let tools = json!([
        { "name": "Bash", "description": "Run", "input_schema": { "type": "object", "properties": { "cmd": { "type": "string" } } } },
        { "name": "NoDesc", "input_schema": { "properties": { "x": { "type": "string", "format": "uri" } } } },
        { "type": "web_search_20250305", "name": "web_search" },
        { "type": "BatchTool", "name": "Batch" }
    ]);
    let mut body = json!({ "model": "gpt-4o", "tools": tools });
    let out = chat_request(body.clone());
    assert_eq!(
        out["tools"],
        json!([
            { "type": "function", "function": { "name": "Bash", "description": "Run", "parameters": {
                "type": "object", "properties": { "cmd": { "type": "string" } } } } },
            { "type": "function", "function": { "name": "NoDesc", "parameters": {
                "type": "object", "properties": { "x": { "type": "string" } } } } }
        ])
    );
    assert!(out.get("tool_choice").is_none());

    for (input, expected) in [
        (json!({ "type": "any" }), json!("required")),
        (json!("any"), json!("required")),
        (json!({ "type": "none" }), json!("none")),
        (json!({ "type": "tool", "name": "Bash" }), json!({ "type": "function", "function": { "name": "Bash" } })),
        (json!({ "type": "tool", "name": "web_search" }), json!("auto")),
    ] {
        body["tool_choice"] = input.clone();
        assert_eq!(chat_request(body.clone())["tool_choice"], expected, "tool_choice {input}");
    }
}

// 参数：max_tokens（o 系列用 max_completion_tokens）、temperature / top_p / stop 透传、
// stream 时加 stream_options.include_usage、thinking → reasoning_effort（只对支持的模型）
#[test]
fn Chat_Params_006() {
    let out = chat_request(json!({
        "model": "gpt-4o",
        "max_tokens": 512,
        "temperature": 0.2,
        "top_p": 0.95,
        "stop_sequences": [ "END" ],
        "stream": true,
        "thinking": { "type": "enabled", "budget_tokens": 8000 }
    }));
    assert_eq!(out["max_tokens"], json!(512));
    assert!(out.get("max_completion_tokens").is_none());
    assert_eq!(out["temperature"], json!(0.2));
    assert_eq!(out["top_p"], json!(0.95));
    assert_eq!(out["stop"], json!([ "END" ]));
    assert_eq!(out["stream"], json!(true));
    assert_eq!(out["stream_options"], json!({ "include_usage": true }));
    assert!(out.get("reasoning_effort").is_none(), "gpt-4o has no reasoning_effort");

    let o_series = chat_request(json!({ "model": "o3-mini", "max_tokens": 100 }));
    assert_eq!(o_series["max_completion_tokens"], json!(100));
    assert!(o_series.get("max_tokens").is_none());

    let reasoning = chat_request(json!({
        "model": "gpt-5.6-sol",
        "thinking": { "type": "enabled", "budget_tokens": 8000 }
    }));
    assert_eq!(reasoning["reasoning_effort"], json!("medium"));
    assert!(reasoning.get("stream_options").is_none(), "non-stream request has no stream_options");
}

// thinking 回放：本信封的 thinking 还原成 assistant 消息的 reasoning_content；
// 别的来源的签名丢弃；只有 thinking、后面没有同轮内容 / 工具调用的 assistant 消息整个不回放
#[test]
fn Chat_ThinkingReplay_007() {
    let out = chat_request(json!({
        "model": "gpt-4o",
        "messages": [
            { "role": "assistant", "content": [
                { "type": "thinking", "thinking": "Need a tool.", "signature": envelope("Need a tool.") },
                { "type": "tool_use", "id": "c1", "name": "Bash", "input": {} }
            ] },
            { "role": "assistant", "content": [
                { "type": "thinking", "thinking": "orphan", "signature": envelope("orphan") }
            ] },
            { "role": "assistant", "content": [
                { "type": "thinking", "thinking": "native", "signature": "anthropic-native-sig" },
                { "type": "text", "text": "answer" }
            ] }
        ]
    }));
    assert_eq!(
        out["messages"],
        json!([
            { "role": "assistant", "content": null, "reasoning_content": "Need a tool.", "tool_calls": [
                { "id": "c1", "type": "function", "function": { "name": "Bash", "arguments": "{}" } }
            ] },
            { "role": "assistant", "content": "answer" }
        ])
    );
}

// content 缺失 / null → content:null 的消息；模型名原样
#[test]
fn Chat_NoContent_008() {
    let out = chat_request(json!({
        "model": "some-relay-model",
        "messages": [ { "role": "user", "content": null }, { "role": "assistant" } ]
    }));
    assert_eq!(out["model"], json!("some-relay-model"));
    assert_eq!(
        out["messages"],
        json!([
            { "role": "user", "content": null },
            { "role": "assistant", "content": null }
        ])
    );
}

// ---------- 响应方向 ----------

// 纯文本流：事件顺序合法；message_start 的 model 用客户端请求的模型名而不是上游返回的；
// finish_reason=stop → end_turn；usage chunk 的 token 数进 message_delta
#[test]
fn ChatStream_Text_001() {
    let chunks = [
        sse(&json!({ "id": "chatcmpl-1", "model": "gpt-4o-2024-11-20", "choices": [ { "index": 0, "delta": { "role": "assistant", "content": "" }, "finish_reason": null } ] })),
        sse(&json!({ "id": "chatcmpl-1", "model": "gpt-4o-2024-11-20", "choices": [ { "index": 0, "delta": { "content": "Hel" }, "finish_reason": null } ] })),
        sse(&json!({ "id": "chatcmpl-1", "choices": [ { "index": 0, "delta": { "content": "lo" }, "finish_reason": "stop" } ] })),
        sse(&json!({ "id": "chatcmpl-1", "choices": [], "usage": { "prompt_tokens": 12, "completion_tokens": 2, "total_tokens": 14 } })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    assert_eq!(
        run(&refs),
        vec![
            ev("message_start", json!({
                "type": "message_start",
                "message": { "id": "chatcmpl-1", "type": "message", "role": "assistant", "model": "gpt-4o", "content": [], "usage": { "input_tokens": 0, "output_tokens": 0 } }
            })),
            ev("content_block_start", json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "text", "text": "" } })),
            ev("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "text_delta", "text": "Hel" } })),
            ev("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "text_delta", "text": "lo" } })),
            ev("content_block_stop", json!({ "type": "content_block_stop", "index": 0 })),
            ev("message_delta", json!({ "type": "message_delta", "delta": { "stop_reason": "end_turn", "stop_sequence": null }, "usage": { "input_tokens": 12, "output_tokens": 2 } })),
            ev("message_stop", json!({ "type": "message_stop" })),
        ]
    );
}

// reasoning_content → thinking 块；块关闭时给本信封签名（可解码回推理文本）；正文块紧随其后
#[test]
fn ChatStream_Reasoning_002() {
    let chunks = [
        sse(&json!({ "choices": [ { "index": 0, "delta": { "role": "assistant", "reasoning_content": "Need " }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "reasoning_content": "a tool." }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "Hi" }, "finish_reason": "stop" } ] })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    let events = run(&refs);
    let types: Vec<&str> = events.iter().map(|(e, _)| e.as_str()).collect();
    assert_eq!(
        types,
        vec![
            "message_start",
            "content_block_start",
            "content_block_delta",
            "content_block_delta",
            "content_block_delta",
            "content_block_stop",
            "content_block_start",
            "content_block_delta",
            "content_block_stop",
            "message_delta",
            "message_stop"
        ]
    );
    assert_eq!(events[1].1, json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "thinking", "thinking": "" } }));
    assert_eq!(events[2].1["delta"], json!({ "type": "thinking_delta", "thinking": "Need " }));
    assert_eq!(events[3].1["delta"], json!({ "type": "thinking_delta", "thinking": "a tool." }));
    let signature = events[4].1["delta"]["signature"].as_str().expect("signature_delta");
    assert!(signature.starts_with("ccbox-openai-reasoning-v1:"));
    assert_eq!(events[4].1["delta"]["type"], json!("signature_delta"));
    assert_eq!(events[5].1, json!({ "type": "content_block_stop", "index": 0 }));
    assert_eq!(events[6].1["content_block"], json!({ "type": "text", "text": "" }));
    assert_eq!(events[7].1, json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "text_delta", "text": "Hi" } }));
}

// 签名能解码回推理文本（回放时还原成 reasoning_content）
#[test]
fn ChatStream_ReasoningSignatureDecodes_003() {
    let chunks = [
        sse(&json!({ "choices": [ { "index": 0, "delta": { "reasoning_content": "abc" }, "finish_reason": "stop" } ] })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    let events = run(&refs);
    let signature = events.iter().find_map(|(_, d)| d["delta"]["signature"].as_str()).expect("signature");
    let decoded = crate::provider_proxy::transform::reasoning_bridge::decode_openai_reasoning_item(signature)
        .expect("decodes");
    let text = crate::provider_proxy::transform::reasoning_bridge::reasoning_summary_text(&decoded);
    assert_eq!(text, "abc");

    // 回放：带这个签名的 thinking 块 → reasoning_content
    let replay = chat_request(json!({
        "model": "gpt-4o",
        "messages": [ { "role": "assistant", "content": [
            { "type": "thinking", "thinking": "abc", "signature": signature },
            { "type": "text", "text": "ans" }
        ] } ]
    }));
    assert_eq!(replay["messages"][0]["reasoning_content"], json!("abc"));
}

// 工具调用：按 index 聚合分片；id 原样做 tool_use.id；参数分片 → input_json_delta；
// 两个工具各自成块、按 index 顺序关闭；finish_reason=tool_calls → tool_use
#[test]
fn ChatStream_ToolCalls_004() {
    let chunks = [
        sse(&json!({ "id": "c1", "choices": [ { "index": 0, "delta": { "role": "assistant", "content": null }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [ { "index": 0, "id": "call_a", "type": "function", "function": { "name": "Bash", "arguments": "" } } ] }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [ { "index": 0, "function": { "arguments": "{\"com" } } ] }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [ { "index": 1, "id": "call_b", "type": "function", "function": { "name": "Read", "arguments": "{\"pa" } } ] }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [
            { "index": 0, "function": { "arguments": "mand\":\"ls\"}" } },
            { "index": 1, "function": { "arguments": "th\":\"x\"}" } }
        ] }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": {}, "finish_reason": "tool_calls" } ] })),
        sse(&json!({ "choices": [], "usage": { "prompt_tokens": 30, "completion_tokens": 9 } })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    assert_eq!(
        run(&refs),
        vec![
            ev("message_start", json!({ "type": "message_start", "message": { "id": "c1", "type": "message", "role": "assistant", "model": "gpt-4o", "content": [], "usage": { "input_tokens": 0, "output_tokens": 0 } } })),
            ev("content_block_start", json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "tool_use", "id": "call_a", "name": "Bash" } })),
            ev("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "input_json_delta", "partial_json": "{\"com" } })),
            ev("content_block_start", json!({ "type": "content_block_start", "index": 1, "content_block": { "type": "tool_use", "id": "call_b", "name": "Read" } })),
            ev("content_block_delta", json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "input_json_delta", "partial_json": "{\"pa" } })),
            ev("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "input_json_delta", "partial_json": "mand\":\"ls\"}" } })),
            ev("content_block_delta", json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "input_json_delta", "partial_json": "th\":\"x\"}" } })),
            ev("content_block_stop", json!({ "type": "content_block_stop", "index": 0 })),
            ev("content_block_stop", json!({ "type": "content_block_stop", "index": 1 })),
            ev("message_delta", json!({ "type": "message_delta", "delta": { "stop_reason": "tool_use", "stop_sequence": null }, "usage": { "input_tokens": 30, "output_tokens": 9 } })),
            ev("message_stop", json!({ "type": "message_stop" })),
        ]
    );
}

// 参数先于 id/name 到达：参数暂存，等 id 与 name 齐了再开块并补发暂存的参数
#[test]
fn ChatStream_ToolLateId_005() {
    let chunks = [
        sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [ { "index": 2, "function": { "arguments": "{\"z\":1" } } ] }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [ { "index": 2, "id": "call_c", "type": "function", "function": { "name": "Grep" } } ] }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [ { "index": 2, "function": { "arguments": "}" } } ] }, "finish_reason": "tool_calls" } ] })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    let events = run(&refs);
    let blocks: Vec<&Value> = events.iter().map(|(_, d)| d).collect();
    assert_eq!(blocks[1], &json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "tool_use", "id": "call_c", "name": "Grep" } }));
    assert_eq!(blocks[2]["delta"], json!({ "type": "input_json_delta", "partial_json": "{\"z\":1" }));
    assert_eq!(blocks[3]["delta"], json!({ "type": "input_json_delta", "partial_json": "}" }));
    assert_eq!(events.last().unwrap().0, "message_stop");
}

// usage：OpenAI 的 prompt_tokens 含缓存，Anthropic input_tokens 不含 → 扣掉缓存；
// 缓存数进 cache_read_input_tokens；多个带 finish_reason 的 chunk 只发一条 message_delta，
// 后到的更完整 usage 覆盖
#[test]
fn ChatStream_Usage_006() {
    let chunks = [
        sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "x" }, "finish_reason": null } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": {}, "finish_reason": "stop" } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": {}, "finish_reason": "stop" } ] })),
        sse(&json!({ "choices": [], "usage": { "prompt_tokens": 100, "completion_tokens": 5, "prompt_tokens_details": { "cached_tokens": 60 } } })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    let events = run(&refs);
    let deltas: Vec<&Value> = events.iter().filter(|(e, _)| e == "message_delta").map(|(_, d)| d).collect();
    assert_eq!(deltas.len(), 1, "exactly one message_delta (duplicates abort Claude Code)");
    assert_eq!(
        deltas[0]["usage"],
        json!({ "input_tokens": 40, "output_tokens": 5, "cache_read_input_tokens": 60 })
    );

    // 兼容字段：Anthropic 风格直传 / DeepSeek 的 prompt_cache_hit_tokens
    let message_delta_usage = |usage: Value| -> Value {
        let chunks = [
            sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "x" }, "finish_reason": "stop" } ] })),
            sse(&json!({ "choices": [], "usage": usage })),
            "data: [DONE]\n\n".to_string(),
        ];
        let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
        run(&refs).into_iter().find(|(e, _)| e == "message_delta").map(|(_, d)| d["usage"].clone()).unwrap()
    };
    assert_eq!(
        message_delta_usage(json!({ "prompt_tokens": 100, "completion_tokens": 5, "cache_read_input_tokens": 70 })),
        json!({ "input_tokens": 30, "output_tokens": 5, "cache_read_input_tokens": 70 })
    );
    assert_eq!(
        message_delta_usage(json!({ "prompt_tokens": 100, "completion_tokens": 5, "prompt_cache_hit_tokens": 80 })),
        json!({ "input_tokens": 20, "output_tokens": 5, "cache_read_input_tokens": 80 })
    );
}

// finish_reason → stop_reason：length → max_tokens、function_call → tool_use、content_filter → end_turn；
// 空串不是结束信号
#[test]
fn ChatStream_FinishReasons_007() {
    let stop_reason = |finish: &str| -> Value {
        let chunks = [
            sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "x" }, "finish_reason": finish } ] })),
            "data: [DONE]\n\n".to_string(),
        ];
        let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
        run(&refs).into_iter().find(|(e, _)| e == "message_delta").map(|(_, d)| d["delta"]["stop_reason"].clone()).unwrap_or(Value::Null)
    };
    assert_eq!(stop_reason("length"), json!("max_tokens"));
    assert_eq!(stop_reason("function_call"), json!("tool_use"));
    assert_eq!(stop_reason("content_filter"), json!("end_turn"));

    // finish_reason:"" 之后正文继续：块不提前关闭，最后按 end_turn 结束
    let chunks = [
        sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "a" }, "finish_reason": "" } ] })),
        sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "b" }, "finish_reason": "stop" } ] })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    let events = run(&refs);
    let text_deltas: Vec<String> = events.iter().filter_map(|(_, d)| d["delta"]["text"].as_str().map(str::to_string)).collect();
    assert_eq!(text_deltas, vec![ "a", "b" ]);
    assert_eq!(events.iter().filter(|(e, _)| e == "content_block_start").count(), 1);
}

// 上游忽略 stream、返回完整 JSON：聚合成一次性事件（thinking 带签名、正文、工具块、usage）
#[test]
fn ChatStream_JsonBody_001() {
    let mut bridge = ChatStreamBridge::new("my-gpt");
    let out = bridge.json_body(&json!({
        "id": "chatcmpl-9",
        "model": "gpt-4o-2024",
        "choices": [ { "index": 0, "message": {
            "role": "assistant",
            "reasoning_content": "think",
            "content": "Hi",
            "tool_calls": [ { "id": "call_1", "type": "function", "function": { "name": "Bash", "arguments": "{\"a\":1}" } } ]
        }, "finish_reason": "tool_calls" } ],
        "usage": { "prompt_tokens": 10, "completion_tokens": 4 }
    }));
    assert!(out.error.is_none());
    let events = parse_events(&out.text);
    let types: Vec<&str> = events.iter().map(|(e, _)| e.as_str()).collect();
    assert_eq!(
        types,
        vec![
            "message_start",
            "content_block_start", "content_block_delta", "content_block_delta", "content_block_stop",
            "content_block_start", "content_block_delta", "content_block_stop",
            "content_block_start", "content_block_delta", "content_block_stop",
            "message_delta", "message_stop"
        ]
    );
    assert_eq!(events[0].1["message"]["id"], json!("chatcmpl-9"));
    assert_eq!(events[0].1["message"]["model"], json!("my-gpt"));
    assert_eq!(events[0].1["message"]["usage"], json!({ "input_tokens": 10, "output_tokens": 0 }));
    assert_eq!(events[1].1["content_block"]["type"], json!("thinking"));
    assert_eq!(events[2].1["delta"], json!({ "type": "thinking_delta", "thinking": "think" }));
    assert!(events[3].1["delta"]["signature"].as_str().unwrap().starts_with("ccbox-openai-reasoning-v1:"));
    assert_eq!(events[5].1["content_block"], json!({ "type": "text", "text": "" }));
    assert_eq!(events[6].1["delta"], json!({ "type": "text_delta", "text": "Hi" }));
    assert_eq!(events[8].1["content_block"], json!({ "type": "tool_use", "id": "call_1", "name": "Bash" }));
    assert_eq!(events[9].1["delta"], json!({ "type": "input_json_delta", "partial_json": "{\"a\":1}" }));
    assert_eq!(events[11].1["delta"]["stop_reason"], json!("tool_use"));
    assert_eq!(events[11].1["usage"], json!({ "input_tokens": 10, "output_tokens": 4 }));
}

// 半截 EOF：工具块 / thinking 块还开着 → stream_truncated；什么都没收到 → empty_response；
// 只有正文 → 正常收尾；有 finish_reason 但没有 [DONE] → 正常收尾
#[test]
fn ChatStream_Truncated_001() {
    let (text, error) = run_err(&[sse(&json!({ "choices": [ { "index": 0, "delta": { "tool_calls": [ { "index": 0, "id": "c", "type": "function", "function": { "name": "Bash", "arguments": "{\"a" } } ] }, "finish_reason": null } ] })).as_str()]);
    assert_eq!(error.expect("truncated").code, "upstream.stream_truncated");
    assert!(text.contains("event: error"));

    let (_, error) = run_err(&[sse(&json!({ "choices": [ { "index": 0, "delta": { "reasoning_content": "half" }, "finish_reason": null } ] })).as_str()]);
    assert_eq!(error.expect("truncated").code, "upstream.stream_truncated");

    let (text, error) = run_err(&[]);
    assert_eq!(error.expect("empty").code, "upstream.empty_response");
    assert_eq!(parse_events(&text).len(), 1, "only the error event");

    let (text, error) = run_err(&[sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "partial text" }, "finish_reason": null } ] })).as_str()]);
    assert!(error.is_none());
    assert!(text.contains("event: message_stop"));

    let (text, error) = run_err(&[
        sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "x" }, "finish_reason": null } ] })).as_str(),
        sse(&json!({ "choices": [ { "index": 0, "delta": {}, "finish_reason": "stop" } ] })).as_str(),
    ]);
    assert!(error.is_none(), "finish_reason without [DONE] still completes");
    assert!(text.contains("event: message_stop"));
}

// 出错后流终止：后续 push 不再产出
#[test]
fn ChatStream_StopsAfterError_002() {
    let mut bridge = ChatStreamBridge::new("gpt-4o");
    let first = bridge.push(sse(&json!({ "error": { "message": "Rate limit reached", "type": "rate_limit_error" } })).as_bytes());
    assert_eq!(first.error.expect("error").code, "upstream.error_event");
    let more = bridge.push(sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "x" }, "finish_reason": null } ] })).as_bytes());
    assert!(more.text.is_empty());
    assert!(more.error.is_none());
    assert!(bridge.finish().text.is_empty());
}

// 流内 error：转成 Anthropic error 事件，错误码 upstream.error_event，说明里带上游的 message
#[test]
fn ChatStream_ErrorEvent_003() {
    let (text, error) = run_err(&[
        sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "x" }, "finish_reason": null } ] })).as_str(),
        sse(&json!({ "error": { "message": "Rate limit reached", "type": "rate_limit_error" } })).as_str(),
    ]);
    assert_eq!(error.expect("error").code, "upstream.error_event");
    let events = parse_events(&text);
    let last = events.last().expect("events");
    assert_eq!(last.0, "error");
    assert_eq!(last.1["type"], json!("error"));
    assert!(last.1["error"]["message"].as_str().unwrap().contains("Rate limit reached"));
    assert!(events.iter().all(|(e, _)| e != "message_stop"), "no fake success termination");
}

// 任意字节切分：整段喂与一字节一字节喂产出完全一致（含 CRLF 行结束、多字节 UTF-8 被拆开）
#[test]
fn ChatStream_Chunking_001() {
    let whole = concat!(
        "data: {\"id\":\"c\",\"choices\":[{\"index\":0,\"delta\":{\"reasoning_content\":\"想\",\"finish_reason\":null}}]}\n\n",
        "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"你好\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
        "data: [DONE]\n\n"
    );
    let once = {
        let mut bridge = ChatStreamBridge::new("gpt-4o");
        let mut text = bridge.push(whole.as_bytes()).text;
        text.push_str(&bridge.finish().text);
        text
    };
    let bytewise = {
        let mut bridge = ChatStreamBridge::new("gpt-4o");
        let mut text = String::new();
        for b in whole.as_bytes() {
            text.push_str(&bridge.push(&[*b]).text);
        }
        text.push_str(&bridge.finish().text);
        text
    };
    assert_eq!(once, bytewise);
    assert!(once.contains("\"model\":\"gpt-4o\""));
    let events = parse_events(&once);
    assert_eq!(events.iter().filter(|(e, _)| e == "content_block_start").count(), 2, "thinking + text blocks");
    assert!(once.contains("你好"));
}

// content_block_stop 攒到下一帧再发：Claude Code 在块 stop 时落 transcript，只拷贝尚未写入记录的 usage，
// stop 紧跟 message_delta 才能让最后一个块带上真实 usage
#[test]
fn ChatStream_StopHeldUntilNextFrame_004() {
    let mut bridge = ChatStreamBridge::new("gpt-4o");
    bridge.push(sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "x" }, "finish_reason": null } ] })).as_bytes());
    let out = bridge.push(sse(&json!({ "choices": [ { "index": 0, "delta": { "content": "" }, "finish_reason": "stop" } ] })).as_bytes());
    assert!(!out.text.contains("event: content_block_stop"), "stop is held, got: {}", out.text);
    let out = bridge.push("data: [DONE]\n\n".as_bytes());
    let events = parse_events(&out.text);
    assert_eq!(events[0].0, "content_block_stop");
    assert_eq!(events[1].0, "message_delta");
    assert_eq!(events[2].0, "message_stop");
}

// 上游在输出正文时同时带空的 reasoning_content：不能因此把 text / thinking 块反复关闭重开
#[test]
fn ChatStream_EmptyReasoningIgnored_005() {
    let chunks = [
        sse(&json!({ "choices": [ { "index": 0, "delta": { "reasoning_content": "", "content": "Hi" }, "finish_reason": "stop" } ] })),
        "data: [DONE]\n\n".to_string(),
    ];
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    let events = run(&refs);
    let starts: Vec<Value> = events.iter().filter(|(e, _)| e == "content_block_start").map(|(_, d)| d["content_block"]["type"].clone()).collect();
    assert_eq!(starts, vec![ json!("text") ]);
}

// 没有任何带 choices 的 chunk 就 [DONE]：没有 message 可发 → empty_response
#[test]
fn ChatStream_NoChoices_006() {
    let (text, error) = run_err(&[
        sse(&json!({ "choices": [], "usage": { "prompt_tokens": 3, "completion_tokens": 0 } })).as_str(),
        "data: [DONE]\n\n",
    ]);
    assert_eq!(error.expect("empty").code, "upstream.empty_response");
    assert!(!text.contains("message_stop"));
}

// JSON 响应体缺 choices → invalid_response；带 error → error_event
#[test]
fn ChatStream_JsonBodyErrors_002() {
    let mut bridge = ChatStreamBridge::new("gpt-4o");
    let out = bridge.json_body(&json!({ "object": "list" }));
    assert_eq!(out.error.expect("invalid").code, "upstream.invalid_response");

    let mut bridge = ChatStreamBridge::new("gpt-4o");
    let out = bridge.json_body(&json!({ "error": { "message": "bad request" } }));
    assert_eq!(out.error.expect("error").code, "upstream.error_event");
}
