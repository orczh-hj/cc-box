//! Anthropic Messages ↔ Gemini Native generateContent 单元测试。
//!
//! 期望值按 Gemini generateContent 与 Anthropic Messages 的公开格式手写，不从实现反抄：
//! - 请求：`systemInstruction.parts[]`、`contents[]`（user / model）、`parts[].text`、
//!   `inlineData{mimeType,data}`、`functionCall{name,args}`、`functionResponse{name,response}`、
//!   `tools[].functionDeclarations[]`、`toolConfig.functionCallingConfig.mode`、`generationConfig`
//! - 响应：`candidates[0].content.parts[]`、`thought:true`、`usageMetadata`、`finishReason`
//! - Anthropic SSE：`message_start → content_block_start/delta/stop → message_delta → message_stop`

use serde_json::{json, Value};

use crate::provider_proxy::transform::gemini::{gemini_request, GeminiStreamBridge};
use crate::provider_proxy::transform::{decode_openai_reasoning_item, BridgeError, StreamBridge};
use crate::provider_proxy::transform::reasoning_bridge::encode_openai_reasoning_item;

/// Anthropic SSE 事件文本（规范格式：event 行 + 紧凑 JSON data 行 + 空行）
fn ev(event: &str, data: Value) -> String {
    format!("event: {event}\ndata: {data}\n\n")
}

fn message_start(id: &str, usage: Value) -> String {
    ev(
        "message_start",
        json!({
            "type": "message_start",
            "message": {
                "id": id,
                "type": "message",
                "role": "assistant",
                "model": "gemini-2.5-flash",
                "content": [],
                "stop_reason": null,
                "stop_sequence": null,
                "usage": usage
            }
        }),
    )
}

fn block_start(index: u64, block: Value) -> String {
    ev("content_block_start", json!({ "type": "content_block_start", "index": index, "content_block": block }))
}

fn block_delta(index: u64, delta: Value) -> String {
    ev("content_block_delta", json!({ "type": "content_block_delta", "index": index, "delta": delta }))
}

fn block_stop(index: u64) -> String {
    ev("content_block_stop", json!({ "type": "content_block_stop", "index": index }))
}

fn message_delta(stop_reason: &str, usage: Value) -> String {
    ev(
        "message_delta",
        json!({
            "type": "message_delta",
            "delta": { "stop_reason": stop_reason, "stop_sequence": null },
            "usage": usage
        }),
    )
}

const MESSAGE_STOP: &str = "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n";

/// 把一段段上游字节喂给桥接并收尾，返回（发给客户端的全部文本，终止错误）
fn run(chunks: &[&str]) -> (String, Option<BridgeError>) {
    let mut bridge = GeminiStreamBridge::new("gemini-2.5-flash");
    let mut text = String::new();
    let mut error = None;
    for chunk in chunks {
        let out = bridge.push(chunk.as_bytes());
        text.push_str(&out.text);
        if out.error.is_some() {
            error = out.error;
            break;
        }
    }
    if error.is_none() {
        let out = bridge.finish();
        text.push_str(&out.text);
        error = out.error;
    }
    (text, error)
}

fn sse(data: &str) -> String {
    format!("data: {data}\n\n")
}

fn text_chunk(text: &str) -> String {
    sse(&json!({
        "candidates": [ { "content": { "role": "model", "parts": [ { "text": text } ] } } ]
    }).to_string())
}

fn final_chunk(reason: &str, usage: Value) -> String {
    sse(&json!({ "candidates": [ { "finishReason": reason } ], "usageMetadata": usage }).to_string())
}

const NO_USAGE: Value = Value::Null;

// ---------- 请求方向 ----------

// system → systemInstruction（剥计费头、去空块）；字符串内容与块内容都进 parts；
// user → role:"user"，assistant → role:"model"
#[test]
fn Gemini_SystemAndText_001() {
    let out = gemini_request(json!({
        "model": "gemini-2.5-flash",
        "system": [
            { "type": "text", "text": "You are Claude Code." },
            { "type": "text", "text": "x-anthropic-billing-header: cch=1\nAfter billing" },
            { "type": "text", "text": "" }
        ],
        "messages": [
            { "role": "user", "content": "Hi" },
            { "role": "assistant", "content": [ { "type": "text", "text": "Hello" } ] },
            { "role": "user", "content": [ { "type": "text", "text": "A" }, { "type": "text", "text": "B" } ] }
        ]
    }));
    assert_eq!(
        out,
        json!({
            "systemInstruction": { "parts": [ { "text": "You are Claude Code.\n\nAfter billing" } ] },
            "contents": [
                { "role": "user", "parts": [ { "text": "Hi" } ] },
                { "role": "model", "parts": [ { "text": "Hello" } ] },
                { "role": "user", "parts": [ { "text": "A" }, { "text": "B" } ] }
            ]
        })
    );
    // system 是字符串、没有 messages 时只产出 systemInstruction
    assert_eq!(
        gemini_request(json!({ "system": "Only system" })),
        json!({ "systemInstruction": { "parts": [ { "text": "Only system" } ] } })
    );
}

// 开头的 role:system 消息并入 systemInstruction；对话中间的 system 消息留在原位、变成 user 文本
#[test]
fn Gemini_SystemMidConversation_002() {
    let out = gemini_request(json!({
        "system": "Base",
        "messages": [
            { "role": "system", "content": "Reminder A" },
            { "role": "user", "content": "Hi" },
            { "role": "system", "content": [ { "type": "text", "text": "<total_tokens>5</total_tokens>" } ] },
            { "role": "user", "content": "Go on" }
        ]
    }));
    assert_eq!(out["systemInstruction"], json!({ "parts": [ { "text": "Base\n\nReminder A" } ] }));
    assert_eq!(
        out["contents"],
        json!([
            { "role": "user", "parts": [ { "text": "Hi" } ] },
            { "role": "user", "parts": [ { "text": "<total_tokens>5</total_tokens>" } ] },
            { "role": "user", "parts": [ { "text": "Go on" } ] }
        ])
    );
}

// 媒体：base64 图片 → inlineData；URL 图片无法保真 → 固定的降级说明文本；
// 文本文档 → <document> 文本；base64 PDF → inlineData
#[test]
fn Gemini_Media_002() {
    let out = gemini_request(json!({
        "messages": [ { "role": "user", "content": [
            { "type": "image", "source": { "type": "base64", "media_type": "image/webp", "data": "AAA=" } },
            { "type": "image", "source": { "type": "url", "url": "https://img.example/y.png" } },
            { "type": "document", "title": "a.txt", "source": { "type": "text", "data": "body" } },
            { "type": "document", "title": "b.pdf", "source": { "type": "base64", "media_type": "application/pdf", "data": "PDF=" } }
        ] } ]
    }));
    assert_eq!(
        out["contents"],
        json!([ { "role": "user", "parts": [
            { "inlineData": { "mimeType": "image/webp", "data": "AAA=" } },
            { "text": "[ccbox: image not forwarded: gemini_native only supports base64 images]" },
            { "text": "<document title=\"a.txt\">\nbody\n</document>" },
            { "inlineData": { "mimeType": "application/pdf", "data": "PDF=" } }
        ] } ])
    );
}

// 工具历史：tool_use → functionCall（id / name / args 原样）；
// tool_result → functionResponse（name 由历史 tool_use 的 id 反查，内容进 response.content）；
// 出错的 tool_result 在 response 里标 error:true 且内容保留；
// 两条带 tool_result 的连续 user 消息合成一个 content（Gemini 要求 functionResponse 数量等于 functionCall 数量）；
// tool_result 之后的文本拆到下一个 user content（Vertex 拒绝 functionResponse 后面跟文本）
#[test]
fn Gemini_ToolHistory_001() {
    let out = gemini_request(json!({
        "messages": [
            { "role": "assistant", "content": [
                { "type": "text", "text": "Let me check." },
                { "type": "tool_use", "id": "call_1", "name": "Read", "input": { "path": "a.txt" } },
                { "type": "tool_use", "id": "call_2", "name": "Bash", "input": { "cmd": "ls" } }
            ] },
            { "role": "user", "content": [
                { "type": "tool_result", "tool_use_id": "call_1", "content": [ { "type": "text", "text": "line1" }, { "type": "text", "text": "line2" } ] }
            ] },
            { "role": "user", "content": [
                { "type": "tool_result", "tool_use_id": "call_2", "is_error": true, "content": "boom" },
                { "type": "text", "text": "<system-reminder>x</system-reminder>" }
            ] }
        ]
    }));
    assert_eq!(
        out["contents"],
        json!([
            { "role": "model", "parts": [
                { "text": "Let me check." },
                { "functionCall": { "id": "call_1", "name": "Read", "args": { "path": "a.txt" } } },
                { "functionCall": { "id": "call_2", "name": "Bash", "args": { "cmd": "ls" } } }
            ] },
            { "role": "user", "parts": [
                { "functionResponse": { "id": "call_1", "name": "Read", "response": { "content": "line1\nline2" } } },
                { "functionResponse": { "id": "call_2", "name": "Bash", "response": { "content": "boom", "error": true } } }
            ] },
            { "role": "user", "parts": [ { "text": "<system-reminder>x</system-reminder>" } ] }
        ])
    );
}

// tools → functionDeclarations：根 schema 补 type:object、去 $schema；
// 带 Gemini Schema 不认的关键字（additionalProperties 对象 / oneOf）时改走 parametersJsonSchema；
// 过滤 Anthropic 托管工具与 BatchTool；缺 description 写空串
#[test]
fn Gemini_Tools_001() {
    let out = gemini_request(json!({
        "tools": [
            { "name": "Bash", "description": "Run", "input_schema": {
                "$schema": "http://json-schema.org/draft-07/schema#",
                "properties": { "cmd": { "type": "string" } }, "required": ["cmd"] } },
            { "name": "Edit", "input_schema": {
                "type": "object", "properties": { "diff": { "oneOf": [ { "type": "string" }, { "type": "null" } ] } } } },
            { "name": "Loose", "input_schema": { "type": "object", "properties": {}, "additionalProperties": true } },
            { "type": "web_search_20250305", "name": "web_search" },
            { "type": "BatchTool", "name": "Batch" }
        ]
    }));
    assert_eq!(
        out["tools"],
        json!([ { "functionDeclarations": [
            { "name": "Bash", "description": "Run", "parameters": {
                "type": "object", "properties": { "cmd": { "type": "string" } }, "required": ["cmd"] } },
            { "name": "Edit", "description": "", "parametersJsonSchema": {
                "type": "object", "properties": { "diff": { "oneOf": [ { "type": "string" }, { "type": "null" } ] } } } },
            { "name": "Loose", "description": "", "parametersJsonSchema": {
                "type": "object", "properties": {}, "additionalProperties": true } }
        ] } ])
    );
    let no_tools = gemini_request(json!({ "tools": [ { "type": "BatchTool", "name": "Batch" } ] }));
    assert!(no_tools.get("tools").is_none(), "all tools filtered → no tools key");
}

// tool_choice：any → ANY；指定工具 → ANY + allowedFunctionNames；none → NONE；auto → AUTO；
// 强制一个已被过滤的工具时退回 AUTO（否则上游 400）
#[test]
fn Gemini_ToolChoice_001() {
    let tools = json!([ { "name": "Bash", "input_schema": { "type": "object" } } ]);
    for (choice, expected) in [
        (json!({ "type": "any" }), json!({ "mode": "ANY" })),
        (json!({ "type": "auto" }), json!({ "mode": "AUTO" })),
        (json!({ "type": "none" }), json!({ "mode": "NONE" })),
        (json!("auto"), json!({ "mode": "AUTO" })),
        (json!("none"), json!({ "mode": "NONE" })),
        (json!({ "type": "tool", "name": "Bash" }), json!({ "mode": "ANY", "allowedFunctionNames": [ "Bash" ] })),
        (json!({ "type": "tool", "name": "web_search" }), json!({ "mode": "AUTO" })),
    ] {
        let out = gemini_request(json!({ "tools": tools, "tool_choice": choice }));
        assert_eq!(out["toolConfig"], json!({ "functionCallingConfig": expected }), "tool_choice {choice}");
    }
    assert!(gemini_request(json!({ "tools": tools })).get("toolConfig").is_none());
}

// generationConfig：max_tokens → maxOutputTokens、top_p → topP、stop_sequences → stopSequences；都没给就不写
#[test]
fn Gemini_GenerationConfig_001() {
    let out = gemini_request(json!({
        "max_tokens": 1024, "temperature": 0.4, "top_p": 0.9, "stop_sequences": [ "END" ]
    }));
    assert_eq!(
        out["generationConfig"],
        json!({ "maxOutputTokens": 1024, "temperature": 0.4, "topP": 0.9, "stopSequences": [ "END" ] })
    );
    assert!(gemini_request(json!({ "messages": [] })).get("generationConfig").is_none());
}

// thinking：2.5 系按预算（enabled 8192 → 档位 medium → thinkingBudget 8192；disabled → 0）；
// 2.5 Pro 关不掉 → 128；3 系用 thinkingLevel；adaptive / 显式 effort 也换算；缺省不写；
// 开思考时带 includeThoughts，认不出的模型只写 includeThoughts
#[test]
fn Gemini_Thinking_001() {
    let thinking = |model: &str, extra: Value| -> Value {
        let mut body = json!({ "model": model });
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        gemini_request(body)["generationConfig"]["thinkingConfig"].clone()
    };
    assert_eq!(
        thinking("gemini-2.5-flash", json!({ "thinking": { "type": "enabled", "budget_tokens": 8000 } })),
        json!({ "thinkingBudget": 8192, "includeThoughts": true })
    );
    assert_eq!(
        thinking("gemini-2.5-flash", json!({ "thinking": { "type": "disabled" } })),
        json!({ "thinkingBudget": 0 })
    );
    assert_eq!(
        thinking("gemini-2.5-flash", json!({ "thinking": { "type": "enabled", "budget_tokens": 2000 } })),
        json!({ "thinkingBudget": 1024, "includeThoughts": true })
    );
    assert_eq!(
        thinking("gemini-2.5-flash", json!({ "thinking": { "type": "enabled", "budget_tokens": 20000 } })),
        json!({ "thinkingBudget": 24576, "includeThoughts": true })
    );
    assert_eq!(
        thinking("gemini-2.5-pro", json!({ "thinking": { "type": "disabled" } })),
        json!({ "thinkingBudget": 128 }),
        "2.5 Pro cannot turn thinking off; 128 is the documented floor"
    );
    assert_eq!(
        thinking("gemini-3-pro-preview", json!({ "thinking": { "type": "enabled", "budget_tokens": 8000 } })),
        json!({ "thinkingLevel": "high", "includeThoughts": true }),
        "Gemini 3 Pro does not accept medium → high"
    );
    assert_eq!(
        thinking("models/gemini-3-flash", json!({ "thinking": { "type": "adaptive" } })),
        json!({ "thinkingLevel": "high", "includeThoughts": true })
    );
    assert_eq!(
        thinking("gemini-3-flash", json!({ "output_config": { "effort": "low" }, "thinking": { "type": "enabled", "budget_tokens": 9000 } })),
        json!({ "thinkingLevel": "low", "includeThoughts": true }),
        "explicit output_config.effort wins over budget"
    );
    assert_eq!(
        thinking("gemini-2.5-flash", json!({ "output_config": { "effort": "high" }, "thinking": { "type": "disabled" } })),
        json!({ "thinkingBudget": 0 }),
        "effort sent while thinking is off means off"
    );
    assert_eq!(thinking("gemini-2.5-flash", json!({})), Value::Null, "no thinking fields → not written");
    assert_eq!(thinking("some-relay-model", json!({ "thinking": { "type": "enabled", "budget_tokens": 8000 } })), json!({ "includeThoughts": true }));
    assert_eq!(thinking("some-relay-model", json!({ "thinking": { "type": "disabled" } })), Value::Null);
}

// thinking 回放：本信封（summary 文本 + encrypted_content 签名）还原成 model 角色的 thought 部件；
// redacted_thinking 载体同样可解；别的来源的签名丢弃
#[test]
fn Gemini_ThinkingReplay_001() {
    let envelope = encode_openai_reasoning_item(&json!({
        "id": "ignored",
        "type": "reasoning",
        "summary": [ { "type": "summary_text", "text": "I should read the file." } ],
        "encrypted_content": "GEMINI-SIG"
    }))
    .unwrap();
    let out = gemini_request(json!({
        "messages": [
            { "role": "assistant", "content": [
                { "type": "thinking", "thinking": "I should read the file.", "signature": envelope },
                { "type": "redacted_thinking", "data": envelope },
                { "type": "thinking", "thinking": "native", "signature": "anthropic-native-sig" },
                { "type": "text", "text": "answer" }
            ] }
        ]
    }));
    assert_eq!(
        out["contents"],
        json!([ { "role": "model", "parts": [
            { "thought": true, "text": "I should read the file.", "thoughtSignature": "GEMINI-SIG" },
            { "thought": true, "text": "I should read the file.", "thoughtSignature": "GEMINI-SIG" },
            { "text": "answer" }
        ] } ])
    );
    assert!(
        decode_openai_reasoning_item(&envelope).unwrap()["encrypted_content"] == json!("GEMINI-SIG"),
        "envelope keeps the signature as opaque encrypted_content"
    );
}

// Gemini 3 校验当前轮每个步骤第一个 functionCall 的 thoughtSignature；无状态代理拿不到原签名，
// 用官方的 skip 占位值补上；2.5 系不补；本代理合成的工作流 id（ccbox_gemini_）不回传
#[test]
fn Gemini_ThoughtSignatureFill_001() {
    let body = |model: &str| {
        json!({
            "model": model,
            "messages": [
                { "role": "assistant", "content": [
                    { "type": "tool_use", "id": "real_call_1", "name": "Read", "input": {} },
                    { "type": "tool_use", "id": "ccbox_gemini_2", "name": "Bash", "input": {} }
                ] },
                { "role": "user", "content": [
                    { "type": "tool_result", "tool_use_id": "real_call_1", "content": "a" },
                    { "type": "tool_result", "tool_use_id": "ccbox_gemini_2", "content": "b" }
                ] },
                { "role": "assistant", "content": [
                    { "type": "tool_use", "id": "ccbox_gemini_1", "name": "Grep", "input": {} }
                ] },
                { "role": "user", "content": [
                    { "type": "tool_result", "tool_use_id": "ccbox_gemini_1", "content": "c" }
                ] }
            ]
        })
    };
    let out = gemini_request(body("gemini-3-pro-preview"));
    let parts0 = &out["contents"][0]["parts"];
    let parts1 = &out["contents"][1]["parts"];
    let parts2 = &out["contents"][2]["parts"];
    let parts3 = &out["contents"][3]["parts"];
    assert_eq!(parts0[0]["thoughtSignature"], json!("skip_thought_signature_validator"), "first call of step 1");
    assert!(parts0[1].get("thoughtSignature").is_none(), "later parallel calls stay unsigned");
    assert_eq!(parts0[0]["functionCall"]["id"], json!("real_call_1"), "genuine id is forwarded");
    assert!(parts0[1]["functionCall"].get("id").is_none(), "synthesized id is stripped");
    assert!(parts1[1]["functionResponse"].get("id").is_none(), "synthesized id stripped from response");
    assert_eq!(parts1[0]["functionResponse"]["id"], json!("real_call_1"));
    assert!(parts1[1]["functionResponse"].get("id").is_none());
    assert!(parts2[0]["functionCall"].get("id").is_none());
    assert_eq!(parts2[0]["thoughtSignature"], json!("skip_thought_signature_validator"), "first call of step 2");
    assert!(parts3[0]["functionResponse"].get("id").is_none(), "step 2 response: synthesized id stripped");

    let flash = gemini_request(body("gemini-2.5-flash"));
    assert!(flash["contents"][0]["parts"][0].get("thoughtSignature").is_none(), "2.5 does not validate signatures");
}

// 合成 id 每次响应从 1 重新计数，所以跨轮会重复（两轮都叫 ccbox_gemini_1）。
// 回放时 tool_result 靠 id 反查工具名：必须查到同一轮的那个工具，不能串到上一轮的同名 id；
// 且两轮的 functionCall / functionResponse 都不带 id（Gemini 按调用顺序对应）
#[test]
fn Gemini_SynthesizedIdRepeatsAcrossTurns_001() {
    let out = gemini_request(json!({
        "model": "gemini-2.5-flash",
        "messages": [
            { "role": "assistant", "content": [
                { "type": "tool_use", "id": "ccbox_gemini_1", "name": "Read", "input": { "path": "a" } } ] },
            { "role": "user", "content": [
                { "type": "tool_result", "tool_use_id": "ccbox_gemini_1", "content": "first" } ] },
            { "role": "assistant", "content": [
                { "type": "tool_use", "id": "ccbox_gemini_1", "name": "Bash", "input": { "cmd": "ls" } } ] },
            { "role": "user", "content": [
                { "type": "tool_result", "tool_use_id": "ccbox_gemini_1", "content": "second" } ] }
        ]
    }));
    let name_of = |content_index: usize| -> String {
        out["contents"][content_index]["parts"][0]["functionResponse"]["name"].as_str().unwrap().to_string()
    };
    assert_eq!(name_of(1), "Read", "first turn's result resolves to the first turn's tool");
    assert_eq!(name_of(3), "Bash", "second turn's result must not resolve to the earlier tool with the same synthesized id");
    for content_index in [0, 1, 2, 3] {
        let part = &out["contents"][content_index]["parts"][0];
        let call = if content_index % 2 == 0 { &part["functionCall"] } else { &part["functionResponse"] };
        assert!(call.get("id").is_none(), "synthesized id is never forwarded (content {content_index})");
    }
    assert_eq!(out["contents"][1]["parts"][0]["functionResponse"]["response"], json!({ "content": "first" }));
    assert_eq!(out["contents"][3]["parts"][0]["functionResponse"]["response"], json!({ "content": "second" }));

    // 流向：每次响应各自从 1 计数（两个独立响应的第一个无 id 调用都叫 ccbox_gemini_1）
    let call = sse(&json!({ "candidates": [ { "content": { "parts": [ { "functionCall": { "name": "Read", "args": {} } } ] } } ] }).to_string());
    let first_id = |text: &str| -> String {
        text.lines()
            .find(|l| l.contains("\"tool_use\"") && l.contains("content_block_start"))
            .map(|l| serde_json::from_str::<Value>(l.trim_start_matches("data: ")).unwrap()["content_block"]["id"].as_str().unwrap().to_string())
            .unwrap()
    };
    let end = final_chunk("STOP", NO_USAGE);
    assert_eq!(first_id(&run(&[&call, &end]).0), "ccbox_gemini_1");
    assert_eq!(first_id(&run(&[&call, &end]).0), "ccbox_gemini_1", "a separate response restarts the counter");
}

// ---------- 响应方向 ----------

// 纯文本流：message_start（model 用客户端请求的名字）→ 文本块 → message_delta（stop_reason + usage）→ message_stop
#[test]
fn GeminiStream_Text_001() {
    let (text, error) = run(&[
        &sse(&json!({
            "responseId": "resp-1",
            "usageMetadata": { "promptTokenCount": 10, "totalTokenCount": 10, "candidatesTokenCount": 0 },
            "candidates": [ { "content": { "role": "model", "parts": [ { "text": "Hel" } ] } } ]
        }).to_string()),
        &text_chunk("lo"),
        &final_chunk("STOP", json!({ "promptTokenCount": 10, "candidatesTokenCount": 2, "totalTokenCount": 12 })),
    ]);
    assert_eq!(error, None);
    assert_eq!(
        text,
        String::new()
            + &message_start("resp-1", json!({ "input_tokens": 10, "output_tokens": 0 }))
            + &block_start(0, json!({ "type": "text", "text": "" }))
            + &block_delta(0, json!({ "type": "text_delta", "text": "Hel" }))
            + &block_delta(0, json!({ "type": "text_delta", "text": "lo" }))
            + &block_stop(0)
            + &message_delta("end_turn", json!({ "input_tokens": 10, "output_tokens": 2 }))
            + MESSAGE_STOP
    );
}

// 上游按累计快照发文本时只把新增部分当 delta
#[test]
fn GeminiStream_CumulativeText_002() {
    let (text, error) = run(&[
        &text_chunk("Hel"),
        &text_chunk("Hello"),
        &text_chunk("Hello, world"),
        &final_chunk("STOP", json!({ "promptTokenCount": 3, "candidatesTokenCount": 3, "totalTokenCount": 6 })),
    ]);
    assert_eq!(error, None);
    let deltas: Vec<&str> = text.lines().filter(|l| l.starts_with("data:") && l.contains("text_delta")).collect::<Vec<_>>()
        .iter().map(|l| l.trim_start_matches("data: ")).collect();
    assert_eq!(deltas.len(), 3);
    for (line, expected) in deltas.iter().zip(["Hel", "lo", ", world"]) {
        assert_eq!(serde_json::from_str::<Value>(line).unwrap()["delta"]["text"], json!(expected));
    }
}

// thought 部件 → thinking 块：thinking_delta 之后、块结束前发 signature_delta（本信封）；
// 签名晚一帧到也来得及；随后正文另起 text 块
#[test]
fn GeminiStream_Thought_001() {
    let thought = |t: &str| sse(&json!({ "candidates": [ { "content": { "parts": [
        { "text": t, "thought": true } ] } } ] }).to_string());
    let signed = sse(&json!({ "candidates": [ { "content": { "parts": [
        { "text": "", "thought": true, "thoughtSignature": "SIG-1" } ] } } ] }).to_string());
    let (text, error) = run(&[
        &thought("Need to"),
        &thought(" read."),
        &signed,
        &text_chunk("Done"),
        &final_chunk("STOP", json!({ "promptTokenCount": 5, "candidatesTokenCount": 2, "thoughtsTokenCount": 4, "totalTokenCount": 11 })),
    ]);
    assert_eq!(error, None);
    let signature = encode_openai_reasoning_item(&json!({
        "type": "reasoning",
        "summary": [ { "type": "summary_text", "text": "Need to read." } ],
        "encrypted_content": "SIG-1"
    }))
    .unwrap();
    assert_eq!(
        text,
        String::new()
            + &message_start("", json!({ "input_tokens": 0, "output_tokens": 0 }))
            + &block_start(0, json!({ "type": "thinking", "thinking": "" }))
            + &block_delta(0, json!({ "type": "thinking_delta", "thinking": "Need to" }))
            + &block_delta(0, json!({ "type": "thinking_delta", "thinking": " read." }))
            + &block_delta(0, json!({ "type": "signature_delta", "signature": signature }))
            + &block_stop(0)
            + &block_start(1, json!({ "type": "text", "text": "" }))
            + &block_delta(1, json!({ "type": "text_delta", "text": "Done" }))
            + &block_stop(1)
            + &message_delta("end_turn", json!({ "input_tokens": 5, "output_tokens": 6 }))
            + MESSAGE_STOP
    );
    let decoded = decode_openai_reasoning_item(&signature).unwrap();
    assert_eq!(decoded["summary"][0]["text"], json!("Need to read."));
    assert_eq!(decoded["encrypted_content"], json!("SIG-1"));
}

// 没有签名的 thought 只展示不回放：发 thinking_delta、不发 signature_delta（稳定降级规则）
#[test]
fn GeminiStream_ThoughtNoSignature_002() {
    let (text, error) = run(&[
        &sse(&json!({ "candidates": [ { "content": { "parts": [ { "text": "hmm", "thought": true } ] } } ] }).to_string()),
        &text_chunk("ok"),
        &final_chunk("STOP", json!({ "promptTokenCount": 1, "candidatesTokenCount": 1, "totalTokenCount": 2 })),
    ]);
    assert_eq!(error, None);
    assert!(text.contains("\"thinking_delta\""), "thought text is shown");
    assert!(!text.contains("signature_delta"), "no signature → nothing to replay");
}

// functionCall → tool_use 块：Gemini 不给 id 时按本次响应内的顺序生成 ccbox_gemini_N；
// args 作为一段 input_json_delta 发出；stop_reason 为 tool_use；文本块在前、工具块在后
#[test]
fn GeminiStream_ToolCall_001() {
    let calls = sse(&json!({ "candidates": [ { "content": { "parts": [
        { "text": "Running." },
        { "functionCall": { "name": "Read", "args": { "path": "a.txt", "b": 1, "a": 2 } } },
        { "functionCall": { "name": "Bash", "args": {} } }
    ] } } ] }).to_string());
    let (text, error) = run(&[&calls, &final_chunk("STOP", json!({ "promptTokenCount": 7, "candidatesTokenCount": 5, "totalTokenCount": 12 }))]);
    assert_eq!(error, None);
    assert_eq!(
        text,
        String::new()
            + &message_start("", json!({ "input_tokens": 0, "output_tokens": 0 }))
            + &block_start(0, json!({ "type": "text", "text": "" }))
            + &block_delta(0, json!({ "type": "text_delta", "text": "Running." }))
            + &block_stop(0)
            + &block_start(1, json!({ "type": "tool_use", "id": "ccbox_gemini_1", "name": "Read" }))
            + &block_delta(1, json!({ "type": "input_json_delta", "partial_json": "{\"a\":2,\"b\":1,\"path\":\"a.txt\"}" }))
            + &block_stop(1)
            + &block_start(2, json!({ "type": "tool_use", "id": "ccbox_gemini_2", "name": "Bash" }))
            + &block_delta(2, json!({ "type": "input_json_delta", "partial_json": "{}" }))
            + &block_stop(2)
            + &message_delta("tool_use", json!({ "input_tokens": 7, "output_tokens": 5 }))
            + MESSAGE_STOP
    );
}

// 工具调用快照合并：同一调用重复出现只算一次；并行同名的无 id 调用按位置区分不合并；
// 先无 id、后补上真 id 时升级成真 id；真 id 原样使用
#[test]
fn GeminiStream_ToolCallSnapshots_002() {
    let part = |calls: Value| sse(&json!({ "candidates": [ { "content": { "parts": calls } } ] }).to_string());
    let ids = |chunks: &[String]| -> Vec<Value> {
        let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
        let (text, error) = run(&refs);
        assert_eq!(error, None);
        text.lines()
            .filter(|l| l.starts_with("data:") && l.contains("\"tool_use\"") && l.contains("content_block_start"))
            .map(|l| serde_json::from_str::<Value>(l.trim_start_matches("data: ")).unwrap()["content_block"]["id"].clone())
            .collect()
    };
    let read = || json!({ "functionCall": { "name": "Read", "args": { "path": "a" } } });
    let same_name = || json!({ "functionCall": { "name": "Read", "args": { "path": "b" } } });
    let real = || json!({ "functionCall": { "id": "gc_1", "name": "Read", "args": { "path": "a" } } });
    let end = || final_chunk("STOP", json!({ "promptTokenCount": 1, "candidatesTokenCount": 1, "totalTokenCount": 2 }));

    assert_eq!(ids(&[part(json!([read()])), part(json!([read()])), end()]), vec![json!("ccbox_gemini_1")], "repeated snapshot is one call");
    assert_eq!(ids(&[part(json!([read(), same_name()])), end()]), vec![json!("ccbox_gemini_1"), json!("ccbox_gemini_2")], "parallel same-name calls stay distinct");
    assert_eq!(ids(&[part(json!([read()])), part(json!([real()])), end()]), vec![json!("gc_1")], "synth id upgrades to the genuine id");
    assert_eq!(ids(&[part(json!([real()])), end()]), vec![json!("gc_1")], "genuine id is used as is");
    assert_eq!(ids(&[part(json!([json!({ "functionCall": { "id": "", "name": "Read", "args": {} } })])), end()]), vec![json!("ccbox_gemini_1")], "empty id counts as missing");
}

// usage：promptTokenCount 减 cachedContentTokenCount 是非缓存输入，缓存进 cache_read_input_tokens；
// candidatesTokenCount + thoughtsTokenCount 是输出；结尾单独一帧只带 usage 也要更新
#[test]
fn GeminiStream_Usage_001() {
    let (text, error) = run(&[
        &sse(&json!({
            "usageMetadata": { "promptTokenCount": 100, "cachedContentTokenCount": 40, "totalTokenCount": 100, "candidatesTokenCount": 0 },
            "candidates": [ { "content": { "parts": [ { "text": "Hi" } ] } } ]
        }).to_string()),
        &sse(&json!({ "usageMetadata": {
            "promptTokenCount": 100, "cachedContentTokenCount": 40,
            "candidatesTokenCount": 12, "thoughtsTokenCount": 3, "totalTokenCount": 115
        } }).to_string()),
        &final_chunk("STOP", NO_USAGE),
    ]);
    assert_eq!(error, None);
    assert!(text.contains(&format!("\"usage\":{}", json!({ "input_tokens": 60, "output_tokens": 0, "cache_read_input_tokens": 40 }))), "message_start usage: {text}");
    assert!(text.contains(&format!("\"usage\":{}", json!({ "input_tokens": 60, "output_tokens": 15, "cache_read_input_tokens": 40 }))), "message_delta usage: {text}");
    // 没有 candidatesTokenCount 的帧退回 total - prompt
    let (text, _) = run(&[&text_chunk("Hi"), &final_chunk("STOP", json!({ "promptTokenCount": 4, "totalTokenCount": 9 }))]);
    assert!(text.contains(&format!("\"usage\":{}", json!({ "input_tokens": 4, "output_tokens": 5 }))));
}

// finishReason → stop_reason：STOP → end_turn、MAX_TOKENS → max_tokens、安全类 → refusal；
// STOP 且有工具调用 → tool_use；认不出的按 end_turn
#[test]
fn GeminiStream_FinishReason_001() {
    let stop_reason = |reason: &str| -> String {
        let (text, error) = run(&[&text_chunk("x"), &final_chunk(reason, NO_USAGE)]);
        assert_eq!(error, None);
        text.lines()
            .find(|l| l.contains("\"message_delta\""))
            .map(|l| serde_json::from_str::<Value>(l.trim_start_matches("data: ")).unwrap()["delta"]["stop_reason"].as_str().unwrap().to_string())
            .unwrap()
    };
    assert_eq!(stop_reason("STOP"), "end_turn");
    assert_eq!(stop_reason("MAX_TOKENS"), "max_tokens");
    assert_eq!(stop_reason("SAFETY"), "refusal");
    assert_eq!(stop_reason("RECITATION"), "refusal");
    assert_eq!(stop_reason("PROHIBITED_CONTENT"), "refusal");
    assert_eq!(stop_reason("SOMETHING_NEW"), "end_turn");

    let call = sse(&json!({ "candidates": [ { "content": { "parts": [ { "functionCall": { "name": "Read", "args": {} } } ] } } ] }).to_string());
    let (text, error) = run(&[&call, &final_chunk("STOP", NO_USAGE)]);
    assert_eq!(error, None);
    assert!(text.contains("\"stop_reason\":\"tool_use\""));
}

// 被安全过滤器整体拦下（没有 candidates）：给一段说明文本，stop_reason 为 refusal
#[test]
fn GeminiStream_Blocked_001() {
    let (text, error) = run(&[&sse(&json!({ "promptFeedback": { "blockReason": "SAFETY" } }).to_string())]);
    assert_eq!(error, None);
    assert!(text.contains(&json!({ "type": "text_delta", "text": "Request blocked by Gemini safety filters: SAFETY" }).to_string()), "{text}");
    assert!(text.contains("\"stop_reason\":\"refusal\""), "{text}");
    assert!(text.contains("message_stop"));
}

// 上游给完整非流式 JSON：展开成与流式相同的一串事件
#[test]
fn GeminiStream_JsonBody_001() {
    let mut bridge = GeminiStreamBridge::new("gemini-2.5-flash");
    let out = bridge.json_body(&json!({
        "responseId": "resp-json",
        "usageMetadata": { "promptTokenCount": 8, "candidatesTokenCount": 3, "totalTokenCount": 11 },
        "candidates": [ {
            "content": { "role": "model", "parts": [ { "text": "Hello" }, { "functionCall": { "name": "Bash", "args": { "cmd": "ls" } } } ] },
            "finishReason": "STOP"
        } ]
    }));
    assert_eq!(out.error, None);
    assert_eq!(
        out.text,
        String::new()
            + &message_start("resp-json", json!({ "input_tokens": 8, "output_tokens": 3 }))
            + &block_start(0, json!({ "type": "text", "text": "" }))
            + &block_delta(0, json!({ "type": "text_delta", "text": "Hello" }))
            + &block_stop(0)
            + &block_start(1, json!({ "type": "tool_use", "id": "ccbox_gemini_1", "name": "Bash" }))
            + &block_delta(1, json!({ "type": "input_json_delta", "partial_json": "{\"cmd\":\"ls\"}" }))
            + &block_stop(1)
            + &message_delta("tool_use", json!({ "input_tokens": 8, "output_tokens": 3 }))
            + MESSAGE_STOP
    );
    // 之后 finish 不再产出
    let tail = bridge.finish();
    assert_eq!(tail.text, "");
    assert_eq!(tail.error, None);
    // 错误体也走 error
    let mut bridge = GeminiStreamBridge::new("gemini-2.5-flash");
    let out = bridge.json_body(&json!({ "error": { "code": 400, "message": "bad" } }));
    assert_eq!(out.error.map(|e| e.code), Some("upstream.error_event"));
}

// 半截 EOF：有工具调用但没有 finishReason → stream_truncated，且不把可能不完整的调用当 tool_use 发出；
// 完全没有输出 → empty_response；只有文本、没有 finishReason → 正常收尾
#[test]
fn GeminiStream_Truncated_001() {
    let call = sse(&json!({ "candidates": [ { "content": { "parts": [ { "functionCall": { "name": "Read", "args": { "path": "a" } } } ] } } ] }).to_string());
    let (text, error) = run(&[&call]);
    assert_eq!(error.map(|e| e.code), Some("upstream.stream_truncated"));
    assert!(!text.contains("tool_use"), "truncated call must not be emitted as a tool_use block: {text}");
    assert!(text.contains("event: error"), "{text}");
    assert!(!text.contains("message_stop"));

    // thinking 还开着就断流 → 截断
    let thought = sse(&json!({ "candidates": [ { "content": { "parts": [ { "text": "hmm", "thought": true } ] } } ] }).to_string());
    let (_, error) = run(&[&thought]);
    assert_eq!(error.map(|e| e.code), Some("upstream.stream_truncated"));

    let (text, error) = run(&[&text_chunk("partial answer")]);
    assert_eq!(error, None, "text-only stream without finishReason still closes normally");
    assert!(text.contains("message_stop"));

    let (text, error) = run(&[]);
    assert_eq!(error.map(|e| e.code), Some("upstream.empty_response"));
    assert!(!text.contains("message_start"), "{text}");
    assert!(text.contains("event: error"));
}

// Gemini 错误体：{"error":{...}} → upstream.error_event，说明里带上游 message
#[test]
fn GeminiStream_ErrorBody_001() {
    let (text, error) = run(&[&sse(&json!({ "error": { "code": 400, "message": "API key not valid. Please pass a valid API key.", "status": "INVALID_ARGUMENT" } }).to_string())]);
    let error = error.expect("must fail");
    assert_eq!(error.code, "upstream.error_event");
    assert!(error.detail.contains("API key not valid"), "{}", error.detail);
    assert!(text.contains("event: error"));
    assert!(!text.contains("message_stop"));
    // 出错之后再喂字节、再 finish 都不再产出
    let mut bridge = GeminiStreamBridge::new("gemini-2.5-flash");
    bridge.push(sse(&json!({ "error": { "message": "x" } }).to_string()).as_bytes());
    assert_eq!(bridge.push(b"garbage").text, "");
    assert_eq!(bridge.finish().text, "");
}

// 任意字节切分：逐字节喂与整段喂，输出完全一致（含多字节 UTF-8 与 CRLF 行尾）
#[test]
fn GeminiStream_Chunking_001() {
    let thought = sse(&json!({ "candidates": [ { "content": { "parts": [
        { "text": "思考中", "thought": true, "thoughtSignature": "SIG" } ] } } ] }).to_string())
    .replace("\n", "\r\n");
    let whole = format!("{thought}{}", final_chunk("STOP", json!({ "promptTokenCount": 2, "candidatesTokenCount": 1, "totalTokenCount": 3 })));
    let (expected, error) = run(&[&whole]);
    assert_eq!(error, None);
    assert!(expected.contains("thinking_delta"));

    let mut bridge = GeminiStreamBridge::new("gemini-2.5-flash");
    let mut actual = String::new();
    for byte in whole.as_bytes() {
        let out = bridge.push(&[*byte]);
        assert_eq!(out.error, None);
        actual.push_str(&out.text);
    }
    let out = bridge.finish();
    actual.push_str(&out.text);
    assert_eq!(actual, expected);
}

// 流里夹着的 [DONE] 与坏 JSON 行不中断转换
#[test]
fn GeminiStream_Noise_001() {
    let (text, error) = run(&[&format!("data: [DONE]\n\n"), ": keepalive\n\n", "data: {not json\n\n", &text_chunk("ok"), &final_chunk("STOP", NO_USAGE)]);
    assert_eq!(error, None);
    assert!(text.contains("\"text\":\"ok\""));
    assert!(text.contains("message_stop"));
}

// 错误类型构造（共享件在 mod.rs，这里只确认 Gemini 路径产出的 code / detail 形状）
#[test]
fn GeminiStream_ErrorShape_001() {
    let err = BridgeError::new("upstream.invalid_response", "unexpected payload");
    assert_eq!(err.to_string(), "upstream.invalid_response: unexpected payload");
}
