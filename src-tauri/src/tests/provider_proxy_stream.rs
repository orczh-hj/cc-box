//! OpenAI Responses SSE → Anthropic Messages SSE 单元测试。
//!
//! 期望值按 Anthropic Messages 流式响应的公开格式手写（事件名 + data JSON），不从实现反抄：
//! `message_start` → 每个块 `content_block_start` / `content_block_delta` / `content_block_stop`
//! → `message_delta`（stop_reason + usage）→ `message_stop`；流内出错发 `event: error`。
//! 上游事件形状取自 OpenAI Responses API 流式事件文档。

use serde_json::{json, Value};

use crate::provider_proxy::transform::responses_stream::ResponsesStreamBridge;
use crate::provider_proxy::transform::{decode_openai_reasoning_item, BridgeOutput, StreamBridge};

const MODEL: &str = "claude-sonnet-4-5-requested";

/// 把一段流按给定分片喂完并结束，返回 (全部 Anthropic SSE 文本, 首个错误)
fn run(chunks: &[&str]) -> (String, Option<String>) {
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let mut text = String::new();
    let mut error = None;
    for chunk in chunks {
        let out = bridge.push(chunk.as_bytes());
        text.push_str(&out.text);
        if error.is_none() {
            error = out.error.map(|e| e.code.to_string());
        }
    }
    let out = bridge.finish();
    text.push_str(&out.text);
    if error.is_none() {
        error = out.error.map(|e| e.code.to_string());
    }
    (text, error)
}

/// 把 Anthropic SSE 文本解析成 (event, data) 列表，便于按值比较
fn events(text: &str) -> Vec<(String, Value)> {
    text.split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            let event = block
                .lines()
                .find_map(|line| line.strip_prefix("event: "))
                .expect("event line")
                .to_string();
            let data = block
                .lines()
                .filter_map(|line| line.strip_prefix("data: "))
                .collect::<Vec<_>>()
                .join("\n");
            (event, serde_json::from_str(&data).expect("data is JSON"))
        })
        .collect()
}

fn created() -> String {
    "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-5.6-sol\",\"usage\":null}}\n\n".to_string()
}

const COMPLETED: &str = "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-5.6-sol\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":10,\"output_tokens\":5,\"input_tokens_details\":{\"cached_tokens\":3}}}}\n\n";

const TEXT_STREAM: &str = "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[]}}\n\nevent: response.content_part.added\ndata: {\"type\":\"response.content_part.added\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"\"}}\n\nevent: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"delta\":\"Hello\"}\n\nevent: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"delta\":\" world\"}\n\nevent: response.output_text.done\ndata: {\"type\":\"response.output_text.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"text\":\"Hello world\"}\n\nevent: response.content_part.done\ndata: {\"type\":\"response.content_part.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"Hello world\"}}\n\nevent: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Hello world\"}]}}\n\n";

// 纯文本：完整生命周期；usage 的缓存部分从 input_tokens 里扣出来；
// 上游 model 改回客户端请求的模型名
#[test]
fn ResponsesStream_Text_001() {
    let created = created();
    let (text, error) = run(&[&format!("{created}{TEXT_STREAM}{COMPLETED}")]);
    assert_eq!(error, None);
    assert_eq!(
        events(&text),
        vec![
            ("message_start".to_string(), json!({
                "type": "message_start",
                "message": {
                    "id": "resp_1",
                    "type": "message",
                    "role": "assistant",
                    "model": MODEL,
                    "usage": { "input_tokens": 0, "output_tokens": 0 }
                }
            })),
            ("content_block_start".to_string(), json!({
                "type": "content_block_start", "index": 0,
                "content_block": { "type": "text", "text": "" }
            })),
            ("content_block_delta".to_string(), json!({
                "type": "content_block_delta", "index": 0,
                "delta": { "type": "text_delta", "text": "Hello" }
            })),
            ("content_block_delta".to_string(), json!({
                "type": "content_block_delta", "index": 0,
                "delta": { "type": "text_delta", "text": " world" }
            })),
            ("content_block_stop".to_string(), json!({ "type": "content_block_stop", "index": 0 })),
            ("message_delta".to_string(), json!({
                "type": "message_delta",
                "delta": { "stop_reason": "end_turn", "stop_sequence": null },
                "usage": { "input_tokens": 7, "cache_read_input_tokens": 3, "output_tokens": 5 }
            })),
            ("message_stop".to_string(), json!({ "type": "message_stop" })),
        ]
    );
    // 线格式：event 行 + 紧凑 data 行 + 空行（data 的键按 serde_json 惯例排序，不断言键序）
    assert!(text.starts_with("event: message_start\ndata: {\"message\":"), "{text}");
    assert!(text.ends_with("event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"));
}

// 首个事件不是 response.created（网关省略了）：也要先补占位 message_start，
// 且缺少 content_part.added 时文本块在首个 delta 处自动开启
#[test]
fn ResponsesStream_NoCreatedFirst_002() {
    let (text, error) = run(&[
        "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"delta\":\"Hi\"}\n\n",
        COMPLETED,
    ]);
    assert_eq!(error, None);
    let list = events(&text);
    assert_eq!(list[0].0, "message_start");
    assert_eq!(
        list[0].1["message"]["model"],
        json!(MODEL),
        "placeholder message_start still carries the requested model"
    );
    assert_eq!(list[1].0, "content_block_start");
    assert_eq!(list[2], ("content_block_delta".to_string(), json!({
        "type": "content_block_delta", "index": 0,
        "delta": { "type": "text_delta", "text": "Hi" }
    })));
    assert_eq!(list[3].0, "content_block_stop", "dangling text block closed before the terminal events");
    assert_eq!(list[4].0, "message_delta");
    assert_eq!(list[5].0, "message_stop");
}

// 网关不发 event: 行：回退读 data JSON 的 type；data 不是 JSON 的块忽略
#[test]
fn ResponsesStream_NoEventName_003() {
    let (text, error) = run(&[
        "data: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"delta\":\"Hi\"}\n\n",
        "data: [DONE]\n\n",
        "data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}\n\n",
    ]);
    assert_eq!(error, None);
    let list = events(&text);
    let names: Vec<&str> = list.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        vec!["message_start", "content_block_start", "content_block_delta", "content_block_stop", "message_delta", "message_stop"]
    );
}

// 有摘要的 reasoning：thinking_delta 边到边发，但 content_block_stop 必须等到
// output_item.done（encrypted_content 在那里才齐，签名信封依赖它）
#[test]
fn ResponsesStream_Thinking_001() {
    let created = created();
    let head = format!(
        "{created}{}{}{}",
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"rs_1\",\"type\":\"reasoning\",\"summary\":[]}}\n\n",
        "event: response.reasoning_summary_text.delta\ndata: {\"type\":\"response.reasoning_summary_text.delta\",\"item_id\":\"rs_1\",\"output_index\":0,\"summary_index\":0,\"delta\":\"Need\"}\n\n",
        "event: response.reasoning_summary_text.delta\ndata: {\"type\":\"response.reasoning_summary_text.delta\",\"item_id\":\"rs_1\",\"output_index\":0,\"summary_index\":0,\"delta\":\" a tool.\"}\n\n",
    );
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let before_done = bridge.push(head.as_bytes()).text;
    let before_events = events(&before_done);
    let before: Vec<&str> = before_events.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        before,
        vec!["message_start", "content_block_start", "content_block_delta", "content_block_delta"],
        "thinking block stays open until output_item.done"
    );

    let tail = format!(
        "{}{TEXT_STREAM}{COMPLETED}",
        "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"rs_1\",\"type\":\"reasoning\",\"summary\":[{\"type\":\"summary_text\",\"text\":\"Need a tool.\"}],\"encrypted_content\":\"enc-1\",\"status\":\"completed\"}}\n\n"
    );
    let out = bridge.push(tail.as_bytes());
    assert!(out.error.is_none(), "{:?}", out.error);
    let list = events(&format!("{before_done}{}", out.text));
    assert_eq!(list[4].0, "content_block_delta");
    assert_eq!(list[4].1["index"], json!(0));
    assert_eq!(list[4].1["delta"]["type"], json!("signature_delta"));
    let signature = list[4].1["delta"]["signature"].as_str().unwrap();
    assert!(signature.starts_with("ccbox-openai-reasoning-v1:"), "signature {signature}");
    let decoded = decode_openai_reasoning_item(signature).expect("decodes");
    assert_eq!(decoded["encrypted_content"], json!("enc-1"));
    assert_eq!(decoded["id"], json!("rs_1"));
    assert_eq!(decoded.get("status"), None, "backend-only fields are not replayed");
    assert_eq!(list[5], ("content_block_stop".to_string(), json!({ "type": "content_block_stop", "index": 0 })));
    // 思考块之后文本块从 index 1 开始
    assert_eq!(list[6].1["index"], json!(1));
    assert_eq!(list.last().unwrap().0, "message_stop");
}

// 只有 encrypted_content、没有摘要文本的 reasoning：产出空 thinking 块承载签名信封，
// 不发 thinking_delta
#[test]
fn ResponsesStream_Thinking_EncryptedOnly_002() {
    let (text, error) = run(&[
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"rs_2\",\"type\":\"reasoning\",\"summary\":[]}}\n\n",
        "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"rs_2\",\"type\":\"reasoning\",\"summary\":[],\"encrypted_content\":\"enc-2\"}}\n\n",
        COMPLETED,
    ]);
    assert_eq!(error, None);
    let list = events(&text);
    assert_eq!(list[0].0, "message_start");
    assert_eq!(
        list[1],
        ("content_block_start".to_string(), json!({
            "type": "content_block_start", "index": 0,
            "content_block": { "type": "thinking", "thinking": "" }
        }))
    );
    assert_eq!(list[2].1["delta"]["type"], json!("signature_delta"));
    assert!(decode_openai_reasoning_item(list[2].1["delta"]["signature"].as_str().unwrap()).is_some());
    assert_eq!(list[3].0, "content_block_stop");
    assert!(!list.iter().any(|(_, d)| d["delta"]["type"] == "thinking_delta"));
    assert_eq!(list.last().unwrap().0, "message_stop");
}

// 工具调用：tool_use.id 原样用 call_id，参数分片逐个转成 input_json_delta；
// 一次响应里两个工具各自成块、index 递增；stop_reason 为 tool_use
#[test]
fn ResponsesStream_Tool_001() {
    let (text, error) = run(&[
        "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-5.6-sol\"}}\n\n",
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"fc_1\",\"type\":\"function_call\",\"call_id\":\"call_abc\",\"name\":\"Bash\",\"arguments\":\"\"}}\n\n",
        "event: response.function_call_arguments.delta\ndata: {\"type\":\"response.function_call_arguments.delta\",\"item_id\":\"fc_1\",\"output_index\":0,\"delta\":\"{\\\"command\\\":\"}\n\n",
        "event: response.function_call_arguments.delta\ndata: {\"type\":\"response.function_call_arguments.delta\",\"item_id\":\"fc_1\",\"output_index\":0,\"delta\":\"\\\"ls\\\"}\"}\n\n",
        "event: response.function_call_arguments.done\ndata: {\"type\":\"response.function_call_arguments.done\",\"item_id\":\"fc_1\",\"output_index\":0,\"arguments\":\"{\\\"command\\\":\\\"ls\\\"}\"}\n\n",
        "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"fc_1\",\"type\":\"function_call\",\"call_id\":\"call_abc\",\"name\":\"Bash\",\"arguments\":\"{\\\"command\\\":\\\"ls\\\"}\"}}\n\n",
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":1,\"item\":{\"id\":\"fc_2\",\"type\":\"function_call\",\"call_id\":\"call_def\",\"name\":\"Read\",\"arguments\":\"\"}}\n\n",
        "event: response.function_call_arguments.delta\ndata: {\"type\":\"response.function_call_arguments.delta\",\"item_id\":\"fc_2\",\"output_index\":1,\"delta\":\"{}\"}\n\n",
        "event: response.function_call_arguments.done\ndata: {\"type\":\"response.function_call_arguments.done\",\"item_id\":\"fc_2\",\"output_index\":1,\"arguments\":\"{}\"}\n\n",
        "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":1,\"item\":{\"id\":\"fc_2\",\"type\":\"function_call\",\"call_id\":\"call_def\",\"name\":\"Read\",\"arguments\":\"{}\"}}\n\n",
        "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":4,\"output_tokens\":9}}}\n\n",
    ]);
    assert_eq!(error, None);
    assert_eq!(
        events(&text),
        vec![
            ("message_start".to_string(), json!({
                "type": "message_start",
                "message": { "id": "resp_1", "type": "message", "role": "assistant", "model": MODEL,
                             "usage": { "input_tokens": 0, "output_tokens": 0 } }
            })),
            ("content_block_start".to_string(), json!({
                "type": "content_block_start", "index": 0,
                "content_block": { "type": "tool_use", "id": "call_abc", "name": "Bash" }
            })),
            ("content_block_delta".to_string(), json!({
                "type": "content_block_delta", "index": 0,
                "delta": { "type": "input_json_delta", "partial_json": "{\"command\":" }
            })),
            ("content_block_delta".to_string(), json!({
                "type": "content_block_delta", "index": 0,
                "delta": { "type": "input_json_delta", "partial_json": "\"ls\"}" }
            })),
            ("content_block_stop".to_string(), json!({ "type": "content_block_stop", "index": 0 })),
            ("content_block_start".to_string(), json!({
                "type": "content_block_start", "index": 1,
                "content_block": { "type": "tool_use", "id": "call_def", "name": "Read" }
            })),
            ("content_block_delta".to_string(), json!({
                "type": "content_block_delta", "index": 1,
                "delta": { "type": "input_json_delta", "partial_json": "{}" }
            })),
            ("content_block_stop".to_string(), json!({ "type": "content_block_stop", "index": 1 })),
            ("message_delta".to_string(), json!({
                "type": "message_delta",
                "delta": { "stop_reason": "tool_use", "stop_sequence": null },
                "usage": { "input_tokens": 4, "output_tokens": 9 }
            })),
            ("message_stop".to_string(), json!({ "type": "message_stop" })),
        ]
    );
}

// 网关跳过参数分片、只在 done 事件给完整参数：补一条完整的 input_json_delta；
// done 里 arguments 是空串时不补（分片已经发过）
#[test]
fn ResponsesStream_Tool_NoDeltas_003() {
    let (text, error) = run(&[
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"fc_1\",\"type\":\"function_call\",\"call_id\":\"call_abc\",\"name\":\"Bash\",\"arguments\":\"\"}}\n\n",
        "event: response.function_call_arguments.done\ndata: {\"type\":\"response.function_call_arguments.done\",\"item_id\":\"fc_1\",\"output_index\":0,\"arguments\":\"{\\\"path\\\":\\\"a\\\"}\"}\n\n",
        "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"fc_1\",\"type\":\"function_call\",\"call_id\":\"call_abc\",\"name\":\"Bash\",\"arguments\":\"{\\\"path\\\":\\\"a\\\"}\"}}\n\n",
        COMPLETED,
    ]);
    assert_eq!(error, None);
    let list = events(&text);
    let deltas: Vec<&Value> = list
        .iter()
        .filter(|(n, _)| n == "content_block_delta")
        .map(|(_, d)| d)
        .collect();
    assert_eq!(deltas.len(), 1, "full arguments emitted exactly once");
    assert_eq!(deltas[0]["delta"], json!({ "type": "input_json_delta", "partial_json": "{\"path\":\"a\"}" }));
    assert_eq!(list.iter().filter(|(n, _)| n == "content_block_stop").count(), 1);
}

// 流内错误（HTTP 200 里的 event: error / response.failed）：发 Anthropic error 事件并终止，
// 之后的任何事件都不再产出（包括不再补 message_start）
#[test]
fn ResponsesStream_StreamError_001() {
    for failed_event in [
        "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"server_error\",\"message\":\"boom\"}}\n\n",
        "event: response.failed\ndata: {\"type\":\"response.failed\",\"response\":{\"id\":\"resp_1\",\"status\":\"failed\",\"error\":{\"code\":\"rate_limit_exceeded\",\"message\":\"slow down\"}}}\n\n",
    ] {
        let created = created();
        let stream = format!(
            "{created}{failed_event}event: response.output_text.delta\ndata: {{\"type\":\"response.output_text.delta\",\"item_id\":\"m\",\"delta\":\"late\"}}\n\n{COMPLETED}"
        );
        let (text, error) = run(&[&stream]);
        assert_eq!(error.as_deref(), Some("upstream.error_event"), "{failed_event}");
        let list = events(&text);
        assert_eq!(list.len(), 2, "message_start + error only");
        assert_eq!(list[1].0, "error");
        assert_eq!(list[1].1["type"], json!("error"));
        assert!(list[1].1["error"]["message"].as_str().unwrap().contains("upstream.error_event"));
    }

    // 终结事件自身带失败状态 / error 字段，同样按错误处理
    let (_, error) = run(&[
        "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"r\",\"status\":\"cancelled\",\"error\":{\"message\":\"cancelled\"}}}\n\n",
    ]);
    assert_eq!(error.as_deref(), Some("upstream.error_event"));
}

// 上游返回完整非流式 JSON：聚合成同样顺序的一次性事件（thinking → text → tool_use），
// thinking 块带签名信封，model 改回请求名
#[test]
fn ResponsesStream_JsonBody_001() {
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let out = bridge.json_body(&json!({
        "id": "resp_9",
        "model": "gpt-5.6-sol",
        "status": "completed",
        "output": [
            { "type": "reasoning", "id": "rs_1", "summary": [{ "type": "summary_text", "text": "Think." }], "encrypted_content": "enc" },
            { "type": "message", "id": "msg_1", "role": "assistant",
              "content": [{ "type": "output_text", "text": "Answer." }] },
            { "type": "function_call", "id": "fc_1", "call_id": "call_1", "name": "Bash", "arguments": "{\"command\":\"ls\"}" }
        ],
        "usage": { "input_tokens": 20, "output_tokens": 6 }
    }));
    assert!(out.error.is_none(), "{:?}", out.error);
    let list = events(&out.text);
    let names: Vec<&str> = list.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "message_start",
            "content_block_start", "content_block_delta", "content_block_delta", "content_block_stop",
            "content_block_start", "content_block_delta", "content_block_stop",
            "content_block_start", "content_block_delta", "content_block_stop",
            "message_delta", "message_stop"
        ]
    );
    assert_eq!(list[0].1["message"]["model"], json!(MODEL));
    assert_eq!(list[1].1["content_block"], json!({ "type": "thinking", "thinking": "" }));
    assert_eq!(list[2].1["delta"], json!({ "type": "thinking_delta", "thinking": "Think." }));
    assert!(list[3].1["delta"]["signature"].as_str().unwrap().starts_with("ccbox-openai-reasoning-v1:"));
    assert_eq!(list[6].1["delta"], json!({ "type": "text_delta", "text": "Answer." }));
    assert_eq!(list[8].1["content_block"], json!({ "type": "tool_use", "id": "call_1", "name": "Bash" }));
    assert_eq!(list[9].1["delta"]["type"], json!("input_json_delta"));
    assert_eq!(list[9].1["delta"]["partial_json"], json!("{\"command\":\"ls\"}"));
    assert_eq!(list[11].1, json!({
        "type": "message_delta",
        "delta": { "stop_reason": "tool_use", "stop_sequence": null },
        "usage": { "input_tokens": 20, "output_tokens": 6 }
    }));
    assert_eq!(list[12].1, json!({ "type": "message_stop" }));

    // 终结后不再产出
    assert!(bridge.push(b"event: response.output_text.delta\ndata: {\"delta\":\"x\"}\n\n").text.is_empty());
    assert!(bridge.finish().text.is_empty());
}

// 非流式 JSON 里孤立的 reasoning 项（后面没有同轮的消息 / 工具项）不产出 thinking 块：
// 回放时上游会拒绝「没有后继项的 reasoning」
#[test]
fn ResponsesStream_JsonBody_OrphanReasoning_002() {
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let out = bridge.json_body(&json!({
        "id": "resp_9", "status": "incomplete",
        "incomplete_details": { "reason": "max_output_tokens" },
        "output": [ { "type": "reasoning", "id": "rs_1", "summary": [], "encrypted_content": "enc" } ],
        "usage": { "input_tokens": 3, "output_tokens": 12 }
    }));
    assert!(out.error.is_none());
    let list = events(&out.text);
    let names: Vec<&str> = list.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["message_start", "message_delta", "message_stop"]);
    assert_eq!(list[1].1["delta"]["stop_reason"], json!("max_tokens"));
}

// 非流式 JSON 是失败响应：不能变成一个成功的空 end_turn
#[test]
fn ResponsesStream_JsonBody_Failed_003() {
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let out = bridge.json_body(&json!({
        "id": "resp_9", "status": "failed",
        "error": { "code": "server_error", "message": "upstream exploded" },
        "output": []
    }));
    assert_eq!(out.error.map(|e| e.code), Some("upstream.error_event"));
    assert!(out.text.contains("upstream exploded"));

    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let out = bridge.json_body(&json!({ "id": "resp_9", "status": "completed" }));
    assert_eq!(out.error.map(|e| e.code), Some("upstream.invalid_response"), "no output array");
}

// 上游没发 SSE 头、直接把 JSON 文档当流体推过来（忽略了 stream:true）：
// 桥接自己识别并按非流式聚合
#[test]
fn ResponsesStream_RawJsonStream_004() {
    let doc = "{\"id\":\"resp_9\",\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"id\":\"m\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Hi\"}]}],\"usage\":{\"input_tokens\":2,\"output_tokens\":1}}";
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let mut text = bridge.push(&doc.as_bytes()[..40]).text;
    text.push_str(&bridge.push(&doc.as_bytes()[40..]).text);
    let out = bridge.finish();
    text.push_str(&out.text);
    assert!(out.error.is_none(), "{:?}", out.error);
    let list = events(&text);
    let names: Vec<&str> = list.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["message_start", "content_block_start", "content_block_delta", "content_block_stop", "message_delta", "message_stop"]);
}

// EOF 没有终结事件、只输出了文本：按 max_tokens 正常收尾，不报错
#[test]
fn ResponsesStream_Eof_TextOnly_001() {
    let created = created();
    let (text, error) = run(&[&format!("{created}{TEXT_STREAM}")]);
    assert_eq!(error, None);
    let list = events(&text);
    let names: Vec<&str> = list.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["message_start", "content_block_start", "content_block_delta", "content_block_delta", "content_block_stop", "message_delta", "message_stop"]);
    assert_eq!(list[5].1, json!({
        "type": "message_delta",
        "delta": { "stop_reason": "max_tokens", "stop_sequence": null },
        "usage": { "input_tokens": 0, "output_tokens": 0 }
    }));
    // 文本块还开着时 EOF：也要先关块
    let (text, error) = run(&[
        "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"m\",\"delta\":\"partial\"}\n\n",
    ]);
    assert_eq!(error, None);
    assert_eq!(events(&text).iter().filter(|(n, _)| n == "content_block_stop").count(), 1);
}

// EOF 时有悬空的工具 / thinking 块：参数可能是半截 JSON、thinking 没有签名，不能伪成功
#[test]
fn ResponsesStream_Eof_Dangling_002() {
    let (text, error) = run(&[
        "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\"}}\n\n",
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"fc_1\",\"type\":\"function_call\",\"call_id\":\"call_abc\",\"name\":\"Bash\",\"arguments\":\"\"}}\n\n",
        "event: response.function_call_arguments.delta\ndata: {\"type\":\"response.function_call_arguments.delta\",\"item_id\":\"fc_1\",\"delta\":\"{\\\"command\\\":\\\"l\"}\n\n",
    ]);
    assert_eq!(error.as_deref(), Some("upstream.stream_truncated"));
    let list = events(&text);
    assert_eq!(list.last().unwrap().0, "error");
    assert!(!text.contains("message_stop"), "no fake success: {text}");
    assert!(!text.contains("content_block_stop"));

    let (text, error) = run(&[
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"rs_1\",\"type\":\"reasoning\",\"summary\":[]}}\n\n",
        "event: response.reasoning_summary_text.delta\ndata: {\"type\":\"response.reasoning_summary_text.delta\",\"item_id\":\"rs_1\",\"delta\":\"half a thought\"}\n\n",
    ]);
    assert_eq!(error.as_deref(), Some("upstream.stream_truncated"));
    assert!(!text.contains("message_stop"));
}

// EOF 时一个事件都没有：空响应；只收到 response.created 也算截断（没有任何产出）
#[test]
fn ResponsesStream_Eof_Empty_003() {
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let out = bridge.finish();
    assert_eq!(out.error.map(|e| e.code), Some("upstream.empty_response"));
    assert_eq!(events(&out.text).len(), 1, "exactly one error event");
    assert!(bridge.finish().text.is_empty(), "finish is idempotent");

    let (_, error) = run(&[&created(), ": keepalive\n\n"]);
    assert_eq!(error.as_deref(), Some("upstream.stream_truncated"));

    let (_, error) = run(&["event: response.in_progress\ndata: {\"type\":\"response.in_progress\"}\n\n"]);
    assert_eq!(error.as_deref(), Some("upstream.stream_truncated"));
}

// 任意字节切分：整段流逐字节喂与整段一次喂，产出完全一致
#[test]
fn ResponsesStream_Chunking_001() {
    let created = created();
    let full = format!(
        "{created}{}{}{TEXT_STREAM}{COMPLETED}",
        "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"rs_1\",\"type\":\"reasoning\",\"summary\":[]}}\n\n",
        "event: response.reasoning_summary_text.delta\ndata: {\"type\":\"response.reasoning_summary_text.delta\",\"item_id\":\"rs_1\",\"delta\":\"Think\"}\n\n",
    );
    let (whole, whole_error) = run(&[&full]);
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let mut bytewise = String::new();
    let mut bytewise_error = None;
    for b in full.as_bytes() {
        let out = bridge.push(&[*b]);
        bytewise.push_str(&out.text);
        if bytewise_error.is_none() {
            bytewise_error = out.error.map(|e| e.code.to_string());
        }
    }
    let out = bridge.finish();
    bytewise.push_str(&out.text);
    assert_eq!(whole_error, bytewise_error);
    assert_eq!(whole, bytewise);
    assert_eq!(whole_error, None);
    assert!(whole.contains("event: message_stop\n"));
}

// content_block_stop 攒到下一帧再发：当前分片以 output_text.done 结尾时客户端还看不到 stop，
// 下一帧到达时 stop 先于它发出；EOF 收尾时 stop 在 message_delta 之前
#[test]
fn ResponsesStream_HeldStop_001() {
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let text = bridge.push(TEXT_STREAM.as_bytes()).text;
    assert!(!text.contains("event: content_block_stop"), "{text}");
    let text2 = bridge.push(COMPLETED.as_bytes()).text;
    assert!(text2.starts_with("event: content_block_stop\n"), "{text2}");
    assert!(text2.contains("event: message_delta\n"));

    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let text = bridge.push(TEXT_STREAM.as_bytes()).text;
    let tail = bridge.finish().text;
    assert!(tail.starts_with("event: content_block_stop\n"));
    assert!(tail.contains("event: message_stop\n"));
    assert!(text.len() > 0);
}

// 终结事件是 incomplete + max_output_tokens 且 usage 全 0、没有任何产出：
// 这是上游在处理前拒绝了请求，不是撞了输出上限，不能报成 max_tokens
#[test]
fn ResponsesStream_ZeroUsageRejection_001() {
    let (_, error) = run(&[
        "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\"}}\n\n",
        "event: response.incomplete\ndata: {\"type\":\"response.incomplete\",\"response\":{\"id\":\"resp_1\",\"status\":\"incomplete\",\"incomplete_details\":{\"reason\":\"max_output_tokens\"},\"output\":[],\"usage\":{\"input_tokens\":0,\"output_tokens\":0}}}\n\n",
    ]);
    assert_eq!(error.as_deref(), Some("upstream.error_event"));

    // 真撞了上限（有 usage）→ max_tokens
    let (text, error) = run(&[
        "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"m\",\"delta\":\"cut\"}\n\n",
        "event: response.incomplete\ndata: {\"type\":\"response.incomplete\",\"response\":{\"id\":\"resp_1\",\"status\":\"incomplete\",\"incomplete_details\":{\"reason\":\"max_output_tokens\"},\"output\":[],\"usage\":{\"input_tokens\":3,\"output_tokens\":16}}}\n\n",
    ]);
    assert_eq!(error, None);
    assert!(text.contains("\"stop_reason\":\"max_tokens\""));
    assert!(text.contains("event: message_stop\n"));
}

// 终结事件之前没有任何增量、但终结事件自带完整 output（网关只发 created + completed）：
// 用终结事件里的 output 聚合出完整消息
#[test]
fn ResponsesStream_TerminalOnly_001() {
    let (text, error) = run(&[
        "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-5.6-sol\"}}\n\n",
        "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"id\":\"m\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Whole answer.\"}]}],\"usage\":{\"input_tokens\":8,\"output_tokens\":2}}}\n\n",
    ]);
    assert_eq!(error, None);
    let list = events(&text);
    let names: Vec<&str> = list.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["message_start", "content_block_start", "content_block_delta", "content_block_stop", "message_delta", "message_stop"]);
    assert_eq!(names.iter().filter(|n| **n == "message_start").count(), 1, "message_start not duplicated");
    assert_eq!(list[2].1["delta"]["text"], json!("Whole answer."));
    assert_eq!(list[0].1["message"]["model"], json!(MODEL));
    assert_eq!(list[4].1["usage"], json!({ "input_tokens": 8, "output_tokens": 2 }));
}

// 出错之后桥接停止工作：后续 push / finish 不再产出任何文本
#[test]
fn ResponsesStream_StopsAfterError_001() {
    let mut bridge = ResponsesStreamBridge::new(MODEL);
    let out = bridge.push(b"event: error\ndata: {\"type\":\"error\",\"error\":{\"message\":\"x\"}}\n\n");
    assert!(out.error.is_some());
    assert_eq!(events(&out.text).last().unwrap().0, "error");
    assert!(bridge.push(COMPLETED.as_bytes()).text.is_empty());
    assert!(bridge.finish().text.is_empty());
    let BridgeOutput { text, error } = bridge.json_body(&json!({ "status": "completed", "output": [] }));
    assert!(text.is_empty());
    assert!(error.is_none());
}

// ---------- 非流式聚合：Anthropic 事件流 → 一条 Messages JSON ----------

use crate::provider_proxy::transform::aggregate_message_events;

fn event(name: &str, data: Value) -> String {
    format!("event: {name}\ndata: {data}\n\n")
}

// 文本 + 思考 + 工具调用：参数分片拼成一个对象；usage 以收尾事件为准；
// 形状按 Anthropic Messages 响应（type / role / content / stop_reason / stop_sequence / usage）
#[test]
fn Aggregate_TextThinkingTool_001() {
    let text = [
        event("message_start", json!({ "type": "message_start", "message": { "id": "msg_9", "type": "message", "role": "assistant", "model": "m", "usage": { "input_tokens": 0, "output_tokens": 0 } } })),
        event("content_block_start", json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "thinking", "thinking": "" } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "thinking_delta", "thinking": "let me " } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "thinking_delta", "thinking": "think" } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "signature_delta", "signature": "sig" } })),
        event("content_block_stop", json!({ "type": "content_block_stop", "index": 0 })),
        event("content_block_start", json!({ "type": "content_block_start", "index": 1, "content_block": { "type": "text", "text": "" } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "text_delta", "text": "Hello " } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "text_delta", "text": "world" } })),
        event("content_block_stop", json!({ "type": "content_block_stop", "index": 1 })),
        event("content_block_start", json!({ "type": "content_block_start", "index": 2, "content_block": { "type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {} } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 2, "delta": { "type": "input_json_delta", "partial_json": "{\"command\":" } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 2, "delta": { "type": "input_json_delta", "partial_json": "\"ls\"}" } })),
        event("content_block_stop", json!({ "type": "content_block_stop", "index": 2 })),
        event("message_delta", json!({ "type": "message_delta", "delta": { "stop_reason": "tool_use", "stop_sequence": null }, "usage": { "input_tokens": 12, "output_tokens": 7, "cache_read_input_tokens": 4 } })),
        event("message_stop", json!({ "type": "message_stop" })),
    ]
    .concat();

    let message = aggregate_message_events(&text).expect("clean stream");
    assert_eq!(
        message,
        json!({
            "id": "msg_9",
            "type": "message",
            "role": "assistant",
            "model": "m",
            "content": [
                { "type": "thinking", "thinking": "let me think", "signature": "sig" },
                { "type": "text", "text": "Hello world" },
                { "type": "tool_use", "id": "toolu_1", "name": "Bash", "input": { "command": "ls" } }
            ],
            "stop_reason": "tool_use",
            "stop_sequence": null,
            "usage": { "input_tokens": 12, "output_tokens": 7, "cache_read_input_tokens": 4 }
        })
    );
}

// 模型验证那种请求：max_tokens 被截断、没有任何内容块 → 仍是一条合法 Message（一个空文本块），usage 在
#[test]
fn Aggregate_NoContent_002() {
    let text = [
        event("message_start", json!({ "type": "message_start", "message": { "id": "msg_1", "type": "message", "role": "assistant", "model": "m", "usage": { "input_tokens": 0, "output_tokens": 0 } } })),
        event("message_delta", json!({ "type": "message_delta", "delta": { "stop_reason": "max_tokens", "stop_sequence": null }, "usage": { "input_tokens": 9, "output_tokens": 1 } })),
        event("message_stop", json!({ "type": "message_stop" })),
    ]
    .concat();
    let message = aggregate_message_events(&text).expect("clean stream");
    assert_eq!(message["content"], json!([{ "type": "text", "text": "" }]));
    assert_eq!(message["stop_reason"], json!("max_tokens"));
    assert_eq!(message["usage"], json!({ "input_tokens": 9, "output_tokens": 1 }));
}

// 工具参数分片拼起来不是合法 JSON（上游截断）：input 退成空对象，不把整条消息弄丢
#[test]
fn Aggregate_BrokenToolInput_003() {
    let text = [
        event("content_block_start", json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {} } })),
        event("content_block_delta", json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "input_json_delta", "partial_json": "{\"command\":" } })),
        event("content_block_stop", json!({ "type": "content_block_stop", "index": 0 })),
    ]
    .concat();
    let message = aggregate_message_events(&text).expect("no error event");
    assert_eq!(message["content"][0]["input"], json!({}));
}

// 流里有 error 事件：返回该错误体，调用方据此回错误响应而不是一条像成功的 Message
#[test]
fn Aggregate_ErrorEvent_004() {
    let error = json!({ "type": "error", "error": { "type": "api_error", "message": "upstream.invalid_response: boom" } });
    let text = [event("message_start", json!({ "type": "message_start", "message": { "id": "msg_1" } })), event("error", error.clone())].concat();
    assert_eq!(aggregate_message_events(&text), Err(error));
}
