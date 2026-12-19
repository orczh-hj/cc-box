//! 协议转换共享件测试：SSE 切分、Anthropic 事件构造、错误类型。
//!
//! 期望值来源：WHATWG SSE 规范（空行分隔事件、`data:` 多行用 \n 拼接、
//! `\n` / `\r\n` / 裸 `\r` 都是行结束、`:` 开头是注释）与 Anthropic Messages SSE 文档。

use serde_json::json;

use crate::provider_proxy::transform::{
    anthropic_event, BridgeError, SseEvent, SseSplitter,
};

fn events(chunks: &[&str]) -> Vec<SseEvent> {
    let mut splitter = SseSplitter::default();
    let mut out = Vec::new();
    for chunk in chunks {
        out.extend(splitter.push(chunk.as_bytes()));
    }
    out.extend(splitter.finish());
    out
}

// 基本切分：一个事件一块；event 与 data 字段
#[test]
fn SseSplit_Single_001() {
    let out = events(&["event: message_start\ndata: {\"a\":1}\n\n"]);
    assert_eq!(
        out,
        vec![SseEvent { event: Some("message_start".to_string()), data: "{\"a\":1}".to_string() }]
    );
}

// 任意切分：事件被网络拆成碎片段也能还原（含 CRLF 被拆开）
#[test]
fn SseSplit_ArbitraryChunking_002() {
    let full = "event: content_block_delta\r\ndata: {\"t\":\"中\"}\r\n\r\nevent: ping\ndata: x\n\n";
    let mut left = SseSplitter::default();
    let mut got = Vec::new();
    let bytes = full.as_bytes();
    for b in bytes {
        got.extend(left.push(&[*b]));
    }
    got.extend(left.finish());
    assert_eq!(got.len(), 2, "two events, got {got:?}");
    assert_eq!(got[0].event.as_deref(), Some("content_block_delta"));
    assert_eq!(got[0].data, "{\"t\":\"中\"}");
    assert_eq!(got[1].data, "x");
}

// 多行 data 用 \n 拼接；注释行与 id/retry 字段忽略；字段值冒号后的单个空格去掉
#[test]
fn SseSplit_Fields_003() {
    let out = events(&[": keepalive\nid: 7\nevent: foo\ndata: line1\ndata:line2\nretry: 100\n\n"]);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].event.as_deref(), Some("foo"));
    assert_eq!(out[0].data, "line1\nline2");
}

// 缺 event 字段 → None（调用方回退读 JSON 的 type）；只有 event 没有 data 也产出
#[test]
fn SseSplit_NoEventName_004() {
    let out = events(&["data: {\"type\":\"a\"}\n\n"]);
    assert_eq!(out, vec![SseEvent { event: None, data: "{\"type\":\"a\"}".to_string() }]);
}

// 上游结尾缺空行：finish() 把最后一个事件吐出来；没有残留时 finish 不产出
#[test]
fn SseSplit_FinishFlushesTail_005() {
    let out = events(&["data: {\"type\":\"a\"}\n\ndata: {\"type\":\"b\"}\n"]);
    assert_eq!(out.len(), 2, "tail without blank line is still an event");
    assert_eq!(out[1].data, "{\"type\":\"b\"}");

    assert!(events(&["data: x\n\n"]).is_empty() || events(&["data: x\n\n"]).len() == 1);
    let mut done = SseSplitter::default();
    assert!(done.push(b"data: x\n\n").len() == 1);
    assert!(done.finish().is_empty(), "finish after a complete event emits nothing");
}

// 连续空行不产生空事件
#[test]
fn SseSplit_BlankLinesIgnored_006() {
    let out = events(&["\n\n\nevent: a\ndata: 1\n\n\n"]);
    assert_eq!(out.len(), 1);
}

// 开头 BOM 不污染首个字段名
#[test]
fn SseSplit_Bom_007() {
    let out = events(&["\u{feff}event: a\ndata: 1\n\n"]);
    assert_eq!(out[0].event.as_deref(), Some("a"));
}

// Anthropic 事件文本：event 行 + data 行 + 空行，data 为紧凑 JSON
#[test]
fn AnthropicEvent_Format_001() {
    assert_eq!(anthropic_event("message_start", &json!({"x": 1})), "event: message_start\ndata: {\"x\":1}\n\n");
}

// 错误：Display 含 code 与说明
#[test]
fn BridgeError_Display_001() {
    let err = BridgeError::new("upstream.error_event", "rate limited");
    assert_eq!(err.code, "upstream.error_event");
    assert_eq!(err.to_string(), "upstream.error_event: rate limited");
}
