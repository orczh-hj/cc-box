//! Anthropic Messages → OpenAI Responses 请求转换单元测试。
//!
//! 期望值按 OpenAI Responses API 公开请求结构手写，不从实现反抄：
//! - system → 顶层 `instructions`；messages → `input`
//! - user 文本是 `input_text`，assistant 文本是 `output_text`，图片是 `input_image`
//! - `tool_use` / `tool_result` 提升为顶层 `function_call` / `function_call_output`，
//!   `call_id` 原样等于 Anthropic 的 `tool_use.id` / `tool_result.tool_use_id`
//! - `max_tokens` → `max_output_tokens`（下限 16）
//! - Anthropic thinking → `reasoning.effort`（只对支持的模型）
//! - Codex（ChatGPT 订阅）后端额外契约见 `Responses_Codex*`

use serde_json::{json, Value};

use crate::provider_proxy::transform::{
    anthropic_block_from_openai_reasoning_item, anthropic_to_responses, decode_openai_reasoning_item,
    openai_reasoning_item_from_anthropic_block, ResponsesOptions, REASONING_ITEM_PREFIX,
    TOOL_RESULT_ERROR_MARKER,
};

const PLAIN: ResponsesOptions = ResponsesOptions {
    is_codex_oauth: false,
    codex_fast_mode: false,
};
const CODEX: ResponsesOptions = ResponsesOptions {
    is_codex_oauth: true,
    codex_fast_mode: false,
};

// system（含 Claude Code 的计费头、空块）与纯文本 / 图片 / 文本文档
#[test]
fn Responses_SystemAndText_001() {
    let body = json!({
        "model": "gpt-5.6-sol",
        "max_tokens": 1024,
        "stream": true,
        "system": [
            { "type": "text", "text": "You are Claude Code." },
            { "type": "text", "text": "x-anthropic-billing-header: cc_version=2.1.0.cch=12345; cfw=0\nAfter billing" },
            { "type": "text", "text": "" }
        ],
        "messages": [
            { "role": "user", "content": "Hi" },
            { "role": "assistant", "content": [ { "type": "text", "text": "Hello" } ] },
            { "role": "user", "content": [
                { "type": "text", "text": "A" },
                { "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": "AAA=" } },
                { "type": "image", "source": { "type": "url", "url": "https://img.example/y.png" } },
                { "type": "document", "title": "a.txt", "source": { "type": "text", "data": "body" } }
            ] }
        ]
    });
    assert_eq!(
        anthropic_to_responses(body, PLAIN),
        json!({
            "model": "gpt-5.6-sol",
            "instructions": "You are Claude Code.\n\nAfter billing",
            "input": [
                { "role": "user", "content": [ { "type": "input_text", "text": "Hi" } ] },
                { "role": "assistant", "content": [ { "type": "output_text", "text": "Hello" } ] },
                { "role": "user", "content": [
                    { "type": "input_text", "text": "A" },
                    { "type": "input_image", "image_url": "data:image/png;base64,AAA=" },
                    { "type": "input_image", "image_url": "https://img.example/y.png" },
                    { "type": "input_text", "text": "<document title=\"a.txt\">\nbody\n</document>" }
                ] }
            ],
            "max_output_tokens": 1024,
            "stream": true
        })
    );
}

// system 是字符串时同样进 instructions；只剥开头一行计费头，正文里再出现的不动
#[test]
fn Responses_SystemString_002() {
    let body = json!({
        "model": "gpt-4o",
        "system": "x-anthropic-billing-header: cch=abc\r\nKeep x-anthropic-billing-header: inline",
        "messages": [ { "role": "user", "content": "Hi" } ]
    });
    let out = anthropic_to_responses(body, PLAIN);
    assert_eq!(out["instructions"], json!("Keep x-anthropic-billing-header: inline"));
}

// tools：显式 strict:false（保留可选参数语义）、缺 description 省略、缺 type 补 object、
// 去掉 format:uri、BatchTool 过滤
#[test]
fn Responses_Tools_001() {
    let body = json!({
        "model": "gpt-4o",
        "tools": [
            { "name": "Bash", "description": "Run", "input_schema": {
                "type": "object", "properties": { "cmd": { "type": "string" } }, "required": ["cmd"] } },
            { "name": "NoDesc", "input_schema": { "properties": {
                "x": { "type": "string", "format": "uri" },
                "list": { "type": "array", "items": { "format": "uri", "type": "string" } } } } },
            { "type": "BatchTool", "name": "Batch" }
        ],
        "tool_choice": { "type": "auto" }
    });
    let out = anthropic_to_responses(body, PLAIN);
    assert_eq!(
        out["tools"],
        json!([
            { "type": "function", "strict": false, "name": "Bash", "description": "Run", "parameters": {
                "type": "object", "properties": { "cmd": { "type": "string" } }, "required": ["cmd"] } },
            { "type": "function", "strict": false, "name": "NoDesc", "parameters": {
                "type": "object", "properties": {
                    "x": { "type": "string" },
                    "list": { "type": "array", "items": { "type": "string" } } } } }
        ])
    );
    assert_eq!(out["tool_choice"], json!("auto"));
    let tool: Value = out["tools"][1].clone();
    assert!(tool.get("description").is_none(), "missing description is omitted, not null");
}

// tool_choice：any → required、指定工具 → function 选择器；字符串原样
#[test]
fn Responses_ToolChoice_001() {
    let tools = json!([{ "name": "Bash", "input_schema": { "type": "object" } }]);
    for (input, expected) in [
        (json!({ "type": "any" }), json!("required")),
        (json!({ "type": "none" }), json!("none")),
        (json!({ "type": "tool", "name": "Bash" }), json!({ "type": "function", "name": "Bash" })),
        (json!("auto"), json!("auto")),
    ] {
        let out = anthropic_to_responses(json!({ "model": "gpt-4o", "tools": tools, "tool_choice": input }), PLAIN);
        assert_eq!(out["tool_choice"], expected, "tool_choice {input}");
    }
    let none_given = anthropic_to_responses(json!({ "model": "gpt-4o", "tools": tools }), PLAIN);
    assert!(none_given.get("tools").is_some());
    assert!(none_given.get("tool_choice").is_none());
}

// 工具历史：tool_use → function_call（arguments 是规范 JSON 串），tool_result → function_call_output；
// 出错的 tool_result 在输出最前面加错误标记；非错误字符串结果原样
#[test]
fn Responses_ToolHistory_001() {
    let body = json!({
        "model": "gpt-4o",
        "messages": [
            { "role": "assistant", "content": [
                { "type": "text", "text": "Let me run it." },
                { "type": "tool_use", "id": "toolu_01", "name": "Bash", "input": { "command": "ls", "b": 1, "a": 2 } }
            ] },
            { "role": "user", "content": [
                { "type": "tool_result", "tool_use_id": "toolu_01", "content": "a.txt" },
                { "type": "tool_result", "tool_use_id": "toolu_02", "is_error": true, "content": [ { "type": "text", "text": "boom" } ] }
            ] }
        ]
    });
    let out = anthropic_to_responses(body, PLAIN);
    assert_eq!(
        out["input"],
        json!([
            { "role": "assistant", "content": [ { "type": "output_text", "text": "Let me run it." } ] },
            { "type": "function_call", "call_id": "toolu_01", "name": "Bash", "arguments": "{\"a\":2,\"b\":1,\"command\":\"ls\"}" },
            { "type": "function_call_output", "call_id": "toolu_01", "output": "a.txt" },
            { "type": "function_call_output", "call_id": "toolu_02", "output": [
                { "type": "input_text", "text": TOOL_RESULT_ERROR_MARKER },
                { "type": "input_text", "text": "boom" }
            ] }
        ])
    );
    assert_eq!(TOOL_RESULT_ERROR_MARKER, "[ccbox:tool-result-error]");
}

// max_tokens：1..15 抬到 Responses 下限 16；0 与 ≥16 原样；缺省不写
#[test]
fn Responses_MaxTokensFloor_001() {
    for (input, expected) in [(1, 16), (15, 16), (16, 16), (0, 0), (1000, 1000)] {
        let out = anthropic_to_responses(json!({ "model": "gpt-4o", "max_tokens": input }), PLAIN);
        assert_eq!(out["max_output_tokens"], json!(expected), "max_tokens {input}");
    }
    let none = anthropic_to_responses(json!({ "model": "gpt-4o" }), PLAIN);
    assert!(none.get("max_output_tokens").is_none());
}

// thinking → reasoning.effort：按预算分档；disabled / 缺省不写；不支持的模型不写；
// 显式 output_config.effort 优先；temperature / top_p 透传、stop_sequences 丢弃
#[test]
fn Responses_ReasoningEffort_001() {
    let effort = |extra: Value| -> Value {
        let mut body = json!({ "model": "gpt-5.6-sol" });
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        anthropic_to_responses(body, PLAIN)
            .get("reasoning")
            .and_then(|r| r.get("effort"))
            .cloned()
            .unwrap_or(Value::Null)
    };
    assert_eq!(effort(json!({ "thinking": { "type": "enabled", "budget_tokens": 2000 } })), json!("low"));
    assert_eq!(effort(json!({ "thinking": { "type": "enabled", "budget_tokens": 8000 } })), json!("medium"));
    assert_eq!(effort(json!({ "thinking": { "type": "enabled", "budget_tokens": 20000 } })), json!("high"));
    assert_eq!(effort(json!({ "thinking": { "type": "enabled" } })), json!("high"));
    assert_eq!(effort(json!({ "thinking": { "type": "adaptive" } })), json!("xhigh"));
    assert_eq!(effort(json!({ "thinking": { "type": "disabled" } })), Value::Null);
    assert_eq!(effort(json!({})), Value::Null);
    assert_eq!(
        effort(json!({ "output_config": { "effort": "high" }, "thinking": { "type": "disabled" } })),
        json!("low"),
        "explicit effort with thinking off drops to the floor"
    );

    let unsupported = anthropic_to_responses(
        json!({ "model": "gpt-4o", "thinking": { "type": "enabled", "budget_tokens": 8000 } }),
        PLAIN,
    );
    assert!(unsupported.get("reasoning").is_none(), "gpt-4o has no reasoning.effort");

    let passthrough = anthropic_to_responses(
        json!({ "model": "gpt-4o", "temperature": 0.3, "top_p": 0.9, "stop_sequences": ["END"] }),
        PLAIN,
    );
    assert_eq!(passthrough["temperature"], json!(0.3));
    assert_eq!(passthrough["top_p"], json!(0.9));
    assert!(passthrough.get("stop_sequences").is_none());
}

// Codex（ChatGPT 订阅）后端契约：store:false、include 加密 reasoning、必填字段兜底、
// 删 max_output_tokens / temperature / top_p、stream 强制 true、FAST 才写 service_tier
#[test]
fn Responses_CodexContract_001() {
    let body = json!({
        "model": "gpt-5.6-sol",
        "max_tokens": 4096,
        "temperature": 0.7,
        "top_p": 0.9,
        "stream": false,
        "system": "Be brief.",
        "messages": [ { "role": "user", "content": "Hi" } ]
    });
    let mut expected = json!({
        "model": "gpt-5.6-sol",
        "instructions": "Be brief.",
        "input": [ { "role": "user", "content": [ { "type": "input_text", "text": "Hi" } ] } ],
        "store": false,
        "include": [ "reasoning.encrypted_content" ],
        "tools": [],
        "parallel_tool_calls": true,
        "stream": true
    });
    assert_eq!(anthropic_to_responses(body.clone(), CODEX), expected);

    let mut fast = CODEX;
    fast.codex_fast_mode = true;
    expected["service_tier"] = json!("priority");
    assert_eq!(anthropic_to_responses(body, fast), expected);
}

// Codex：parallel_tool_calls 取 tool_choice.disable_parallel_tool_use 的反值
#[test]
fn Responses_CodexParallelTools_002() {
    let out = anthropic_to_responses(
        json!({
            "model": "gpt-5.6-sol",
            "tools": [ { "name": "Bash", "input_schema": { "type": "object" } } ],
            "tool_choice": { "type": "auto", "disable_parallel_tool_use": true }
        }),
        CODEX,
    );
    assert_eq!(out["parallel_tool_calls"], json!(false));
}

// gpt-6.2-sol / gpt-6.2-astra / gpt-6.3-astra 不缓存顶层 instructions：
// 移到 input[0] 的 developer 消息（Codex 下 content 为字符串并补回 instructions:""）
#[test]
fn Responses_DeveloperInstructions_001() {
    let body = json!({
        "model": "gpt-6.2-sol",
        "system": "Sys A",
        "messages": [ { "role": "user", "content": "Hi" } ]
    });
    let codex = anthropic_to_responses(body.clone(), CODEX);
    assert_eq!(codex["instructions"], json!(""));
    assert_eq!(
        codex["input"],
        json!([
            { "type": "message", "role": "developer", "content": "Sys A" },
            { "role": "user", "content": [ { "type": "input_text", "text": "Hi" } ] }
        ])
    );

    let plain = anthropic_to_responses(body, PLAIN);
    assert!(plain.get("instructions").is_none());
    assert_eq!(
        plain["input"][0],
        json!({ "type": "message", "role": "developer", "content": [ { "type": "input_text", "text": "Sys A" } ] })
    );

    // 其他模型保持顶层 instructions
    let other = anthropic_to_responses(
        json!({ "model": "gpt-5.6-sol", "system": "Sys A", "messages": [ { "role": "user", "content": "Hi" } ] }),
        PLAIN,
    );
    assert_eq!(other["instructions"], json!("Sys A"));
}

// reasoning 信封：Responses reasoning 项 ↔ thinking.signature 往返；前缀是 CC-Box 自己的；
// 回放白名单外的字段（status、明文 content）不保留
#[test]
fn Reasoning_RoundTrip_001() {
    let item = json!({
        "id": "rs_1",
        "type": "reasoning",
        "summary": [ { "type": "summary_text", "text": "Need a tool." } ],
        "encrypted_content": "opaque",
        "status": "completed",
        "content": [ { "type": "reasoning_text", "text": "output-only" } ]
    });
    let block = anthropic_block_from_openai_reasoning_item(&item).expect("thinking block");
    assert_eq!(block["type"], json!("thinking"));
    assert_eq!(block["thinking"], json!("Need a tool."));
    let signature = block["signature"].as_str().unwrap();
    assert!(signature.starts_with("ccbox-openai-reasoning-v1:"), "signature {signature}");
    assert_eq!(REASONING_ITEM_PREFIX, "ccbox-openai-reasoning-v1:");
    assert_eq!(
        openai_reasoning_item_from_anthropic_block(&block),
        Some(json!({
            "id": "rs_1",
            "type": "reasoning",
            "summary": [ { "type": "summary_text", "text": "Need a tool." } ],
            "encrypted_content": "opaque"
        }))
    );
    assert_eq!(decode_openai_reasoning_item(signature).unwrap()["status"], Value::Null);

    // redacted_thinking 载体同样可解
    assert_eq!(
        openai_reasoning_item_from_anthropic_block(&json!({ "type": "redacted_thinking", "data": signature })),
        openai_reasoning_item_from_anthropic_block(&block)
    );
    // 非 reasoning 项 / 非本信封的签名：不产出
    assert!(anthropic_block_from_openai_reasoning_item(&json!({ "type": "message" })).is_none());
    assert!(openai_reasoning_item_from_anthropic_block(&json!({ "type": "thinking", "signature": "anthropic-native-sig" })).is_none());
}

// 明文 reasoning（无 encrypted_content）也能往返
#[test]
fn Reasoning_RoundTrip_Plaintext_002() {
    let item = json!({
        "id": "rs_2",
        "type": "reasoning",
        "summary": [],
        "content": [ { "type": "reasoning_text", "text": "Need to call lookup." } ]
    });
    let block = anthropic_block_from_openai_reasoning_item(&item).unwrap();
    assert_eq!(block["thinking"], json!("Need to call lookup."));
    assert_eq!(openai_reasoning_item_from_anthropic_block(&block), Some(item));
}

// thinking 历史：本信封的 thinking 还原为 reasoning 项并排在后续 function_call 之前；
// 只有 reasoning、后面没有同轮产物的 assistant 消息删除该 reasoning 项；
// 别的来源的签名（Anthropic 原生）直接丢弃
#[test]
fn Responses_ThinkingHistory_001() {
    let envelope = anthropic_block_from_openai_reasoning_item(&json!({
        "id": "rs_9", "type": "reasoning", "summary": [], "encrypted_content": "enc"
    }))
    .unwrap()["signature"]
    .as_str()
    .unwrap()
    .to_string();

    let out = anthropic_to_responses(
        json!({
            "model": "gpt-5.6-sol",
            "messages": [
                { "role": "assistant", "content": [
                    { "type": "thinking", "thinking": "", "signature": envelope },
                    { "type": "tool_use", "id": "toolu_01", "name": "Bash", "input": {} }
                ] },
                { "role": "user", "content": [
                    { "type": "tool_result", "tool_use_id": "toolu_01", "content": "ok" }
                ] }
            ]
        }),
        PLAIN,
    );
    assert_eq!(
        out["input"],
        json!([
            { "type": "reasoning", "id": "rs_9", "summary": [], "encrypted_content": "enc" },
            { "type": "function_call", "call_id": "toolu_01", "name": "Bash", "arguments": "{}" },
            { "type": "function_call_output", "call_id": "toolu_01", "output": "ok" }
        ])
    );

    let orphan = anthropic_to_responses(
        json!({ "model": "gpt-5.6-sol", "messages": [
            { "role": "assistant", "content": [ { "type": "thinking", "thinking": "", "signature": envelope } ] },
            { "role": "user", "content": "continue" }
        ] }),
        PLAIN,
    );
    assert_eq!(
        orphan["input"],
        json!([ { "role": "user", "content": [ { "type": "input_text", "text": "continue" } ] }])
    );

    let foreign = anthropic_to_responses(
        json!({ "model": "gpt-5.6-sol", "messages": [
            { "role": "assistant", "content": [
                { "type": "thinking", "thinking": "native", "signature": "anthropic-native-sig" },
                { "type": "text", "text": "answer" }
            ] }
        ] }),
        PLAIN,
    );
    assert_eq!(
        foreign["input"],
        json!([ { "role": "assistant", "content": [ { "type": "output_text", "text": "answer" } ] }])
    );
}
