//! Provider 本地代理服务端到端测试：loopback 服务 + 转发层 + 路由隔离 + 重启恢复。
//!
//! 期望值来源：
//! - 本地代理对 Claude Code 的契约：`ANTHROPIC_BASE_URL = http://127.0.0.1:<port>/p/<route_id>`、
//!   `ANTHROPIC_AUTH_TOKEN = <local_token>`；错误按 Anthropic 的 `{"type":"error","error":{…}}` 返回
//! - 各上游协议的公开请求格式（Chat / Responses / Gemini 的路径、鉴权头、请求体顶层字段）
//! - 产品规则：旧终端绑定激活时的快照、配置变了旧路由明确失败、只绑 127.0.0.1、不跟随重定向、
//!   错误信息不回显上游 Key 与地址

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{
    body::Bytes,
    http::{HeaderMap, Method, StatusCode, Uri},
    Router,
};
use serde_json::{json, Value};

use crate::provider_protocol::{AuthStyle, ProviderProtocol, ResolvedProvider};
use crate::provider_proxy::routes::ActivationSnapshot;
use crate::provider_proxy::ProviderProxy;

// ---------- 测试辅助 ----------

#[derive(Debug, Clone)]
struct RecordedRequest {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: Value,
}

type Responder = Box<dyn FnMut(&RecordedRequest) -> (u16, &'static str, String) + Send>;

#[derive(Clone, Default)]
struct UpstreamState {
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
}

/// 起一个什么路径都接的 mock 上游，按 method + path + 头 + 体记录请求，由 responder 决定响应
async fn spawn_upstream(responder: Responder) -> (String, Arc<Mutex<Vec<RecordedRequest>>>) {
    let state = UpstreamState::default();
    let responder = Arc::new(Mutex::new(responder));
    let router = Router::new()
        .fallback(|state: axum::extract::State<UpstreamState>, method: Method, uri: Uri, headers: HeaderMap, body: Bytes| async move {
            let record = RecordedRequest {
                method: method.to_string(),
                path: uri.path().to_string(),
                headers: headers
                    .iter()
                    .map(|(k, v)| (k.as_str().to_ascii_lowercase(), v.to_str().unwrap_or("").to_string()))
                    .collect(),
                body: serde_json::from_slice(&body).unwrap_or(Value::Null),
            };
            state.requests.lock().unwrap().push(record.clone());
            let (status, content_type, body) = (responder.lock().unwrap())(&record);
            (
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                [("content-type", content_type)],
                body,
            )
        })
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (format!("http://127.0.0.1:{port}"), state.requests)
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

fn hits(requests: &Arc<Mutex<Vec<RecordedRequest>>>) -> usize {
    requests.lock().unwrap().len()
}

fn last(requests: &Arc<Mutex<Vec<RecordedRequest>>>) -> RecordedRequest {
    requests.lock().unwrap().last().unwrap().clone()
}

/// 解析客户端收到的 Anthropic SSE 文本
fn events(text: &str) -> Vec<(String, Value)> {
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

fn names(text: &str) -> Vec<String> {
    events(text).into_iter().map(|(name, _)| name).collect()
}

const LIFECYCLE: [&str; 6] = ["message_start", "content_block_start", "content_block_delta", "content_block_stop", "message_delta", "message_stop"];

fn snapshot(provider_id: &str, protocol: ProviderProtocol, base_url: &str, api_key: &str, digest: &str) -> ActivationSnapshot {
    ActivationSnapshot {
        provider_id: provider_id.to_string(),
        resolved: ResolvedProvider {
            protocol,
            base_url: base_url.to_string(),
            api_key: api_key.to_string(),
            auth: match protocol {
                ProviderProtocol::GeminiNative => AuthStyle::GoogleApiKey,
                _ => AuthStyle::Bearer,
            },
            is_full_url: false,
            codex_fast_mode: false,
            model: model_of(protocol),
        },
        config_digest: digest.to_string(),
    }
}

fn model_of(protocol: ProviderProtocol) -> String {
    match protocol {
        ProviderProtocol::GeminiNative => "gemini-2.5-pro".to_string(),
        ProviderProtocol::OpenAiResponses => "gpt-5.6-sol".to_string(),
        _ => "gpt-4o".to_string(),
    }
}

/// 客户端发一条最小的 Anthropic Messages 流式请求；`token` 为 None 时不带鉴权头
async fn post_messages(route_base: &str, token: Option<&str>, body: Value) -> (u16, String, String) {
    let mut request = http_client().post(format!("{route_base}/v1/messages")).json(&body);
    if let Some(token) = token {
        request = request.header("x-api-key", token).header("anthropic-version", "2023-06-01");
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    (status, content_type, response.text().await.unwrap())
}

fn client_request(model: &str) -> Value {
    json!({
        "model": model,
        "max_tokens": 1024,
        "stream": true,
        "system": "You are Claude Code.",
        "messages": [ { "role": "user", "content": "Hello" } ]
    })
}

const CHAT_SSE: &str = "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hi\"},\"finish_reason\":null}]}\n\ndata: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":1,\"total_tokens\":6}}\n\ndata: [DONE]\n\n";

async fn chat_upstream() -> (String, Arc<Mutex<Vec<RecordedRequest>>>) {
    spawn_upstream(Box::new(|_| (200, "text/event-stream", CHAT_SSE.to_string()))).await
}

fn rebuild_with(table: HashMap<String, ActivationSnapshot>) -> Arc<dyn Fn(&str, &str) -> Option<ActivationSnapshot> + Send + Sync> {
    Arc::new(move |provider_id, _digest| table.get(provider_id).cloned())
}

fn no_rebuild() -> Arc<dyn Fn(&str, &str) -> Option<ActivationSnapshot> + Send + Sync> {
    Arc::new(|_, _| None)
}

/// 测试用启动：随机端口、极短的重绑等待、可选请求体上限
async fn start(dir: &std::path::Path, max_body: usize, rebuild: Arc<dyn Fn(&str, &str) -> Option<ActivationSnapshot> + Send + Sync>) -> ProviderProxy {
    ProviderProxy::start_with(dir, None, rebuild, test_options(max_body, None))
        .await
        .expect("proxy starts")
}

fn test_options(max_body: usize, codex_backend: Option<String>) -> crate::provider_proxy::ProxyOptions {
    crate::provider_proxy::ProxyOptions {
        bind_retry: Duration::from_millis(200),
        max_body,
        codex_backend,
    }
}

// ---------- 端到端 ----------

// Chat 上游：客户端用能力令牌发 Anthropic Messages，代理转成 Chat Completions（Bearer 为上游真实 Key、
// 带 stream_options.include_usage），响应转回完整合法的 Anthropic 事件流，模型名保持客户端请求的
#[tokio::test]
async fn ProxyServer_HappyPath_001() {
    let dir = tempfile::tempdir().unwrap();
    let (upstream, requests) = chat_upstream().await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy.activate(snapshot("p1", ProviderProtocol::OpenAiChat, &upstream, "sk-upstream-A", "d1")).await.unwrap();
    assert!(route.base_url.starts_with("http://127.0.0.1:"), "{}", route.base_url);

    let (status, content_type, text) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 200);
    assert!(content_type.starts_with("text/event-stream"), "{content_type}");
    let list = events(&text);
    assert_eq!(names(&text), LIFECYCLE.to_vec(), "{text}");
    assert_eq!(list[0].1["message"]["model"], json!("gpt-4o"), "the client-requested model name is echoed back");
    assert_eq!(list[2].1["delta"], json!({ "type": "text_delta", "text": "Hi" }));
    assert_eq!(list[4].1["delta"]["stop_reason"], json!("end_turn"));

    let sent = last(&requests);
    assert_eq!(sent.method, "POST");
    assert_eq!(sent.path, "/v1/chat/completions");
    assert_eq!(sent.headers["authorization"], "Bearer sk-upstream-A", "the real upstream key, not the local token");
    assert!(sent.headers.get("x-api-key").is_none(), "the local capability token never leaves the machine");
    assert_eq!(sent.body["model"], json!("gpt-4o"));
    assert_eq!(sent.body["messages"][0], json!({ "role": "system", "content": "You are Claude Code." }));
    assert_eq!(sent.body["messages"][1], json!({ "role": "user", "content": "Hello" }));
    assert_eq!(sent.body["stream"], json!(true));
    assert_eq!(sent.body["stream_options"], json!({ "include_usage": true }));
    assert_eq!(sent.body["max_tokens"], json!(1024));
    proxy.shutdown().await;
}

// 鉴权与边界：route 或令牌不对 → 401；非流式 / 非 JSON / 超限 → 4xx；未实现的路径 → 404；
// 这些都不会打到上游
#[tokio::test]
async fn ProxyServer_AuthAndLimits_002() {
    let dir = tempfile::tempdir().unwrap();
    let (upstream, requests) = chat_upstream().await;
    let proxy = start(dir.path(), 256, no_rebuild()).await;
    let route = proxy.activate(snapshot("p1", ProviderProtocol::OpenAiChat, &upstream, "sk-upstream-A", "d1")).await.unwrap();
    let unknown_route = format!("http://127.0.0.1:{}/p/{}", proxy.port(), "0".repeat(64));

    let (status, _, text) = post_messages(&route.base_url, Some("wrong-token"), client_request("gpt-4o")).await;
    assert_eq!(status, 401);
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["error"]["type"], json!("authentication_error"));

    let (status, _, _) = post_messages(&route.base_url, None, client_request("gpt-4o")).await;
    assert_eq!(status, 401);
    let (status, _, _) = post_messages(&unknown_route, Some(&route.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 401);

    // （非流式请求不再被拒绝：Claude Code 的模型验证需要它，见 ProxyServer_NonStreamRequest_013）

    let raw = http_client()
        .post(format!("{}/v1/messages", route.base_url))
        .header("x-api-key", &route.local_token)
        .body("not json")
        .send()
        .await
        .unwrap();
    assert_eq!(raw.status().as_u16(), 400);

    let oversized = http_client()
        .post(format!("{}/v1/messages", route.base_url))
        .header("x-api-key", &route.local_token)
        .json(&json!({ "model": "gpt-4o", "stream": true, "messages": [ { "role": "user", "content": "x".repeat(600) } ] }))
        .send()
        .await
        .unwrap();
    assert_eq!(oversized.status().as_u16(), 413, "request bodies are capped");

    let count_tokens = http_client()
        .post(format!("{}/v1/messages/count_tokens", route.base_url))
        .header("x-api-key", &route.local_token)
        .json(&json!({ "model": "gpt-4o", "messages": [] }))
        .send()
        .await
        .unwrap();
    assert_eq!(count_tokens.status().as_u16(), 404);

    let get = http_client().get(format!("{}/v1/messages", route.base_url)).send().await.unwrap();
    assert_eq!(get.status().as_u16(), 405);
    assert!(proxy.port() > 0);
    assert_eq!(hits(&requests), 0, "rejected requests never reach the upstream");
    proxy.shutdown().await;
}

// 路由隔离：激活 B 之后，A 的旧路由仍打到 A；A 重新激活（换了 Key）后旧路由仍用旧 Key
#[tokio::test]
async fn ProxyServer_RouteIsolation_003() {
    let dir = tempfile::tempdir().unwrap();
    let (upstream_a, requests_a) = chat_upstream().await;
    let (upstream_b, requests_b) = chat_upstream().await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let a_old = proxy.activate(snapshot("a", ProviderProtocol::OpenAiChat, &upstream_a, "sk-A-old", "d1")).await.unwrap();
    let b = proxy.activate(snapshot("b", ProviderProtocol::OpenAiChat, &upstream_b, "sk-B", "d2")).await.unwrap();
    let a_new = proxy.activate(snapshot("a", ProviderProtocol::OpenAiChat, &upstream_a, "sk-A-new", "d3")).await.unwrap();

    for route in [&a_old, &b, &a_new] {
        let (status, _, _) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-4o")).await;
        assert_eq!(status, 200);
    }
    assert_eq!(last(&requests_a).headers["authorization"], "Bearer sk-A-new");
    assert_eq!(hits(&requests_a), 2);
    assert_eq!(hits(&requests_b), 1);
    assert_eq!(last(&requests_b).headers["authorization"], "Bearer sk-B");

    // 旧路由再发一次：仍用旧 Key，且没有串到别的上游
    let (status, _, _) = post_messages(&a_old.base_url, Some(&a_old.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 200);
    assert_eq!(last(&requests_a).headers["authorization"], "Bearer sk-A-old", "the old terminal keeps its activation snapshot");
    assert_eq!(hits(&requests_b), 1, "provider A's traffic never leaks to provider B");
    proxy.shutdown().await;
}

// Broker 重启恢复：配置没变的路由原令牌照常可用；配置变了的旧路由明确失败（要求重新激活），不打上游
#[tokio::test]
async fn ProxyServer_Restore_004() {
    let dir = tempfile::tempdir().unwrap();
    let (upstream, requests) = chat_upstream().await;
    let before = snapshot("same", ProviderProtocol::OpenAiChat, &upstream, "sk-same", "dg-same");
    let edited = snapshot("edited", ProviderProtocol::OpenAiChat, &upstream, "sk-before", "dg-before");
    let (route_same, route_edited, persisted_port);
    {
        let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
        route_same = proxy.activate(before.clone()).await.unwrap();
        route_edited = proxy.activate(edited.clone()).await.unwrap();
        persisted_port = proxy.port();
        proxy.shutdown().await;
    }
    // 重启前落盘的运行文件：端口 + 两条路由（route、Provider、令牌哈希、摘要）
    let state: Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join("provider_proxy_state.json")).unwrap()).unwrap();
    assert_eq!(state["port"], json!(persisted_port));
    let mut digests: Vec<String> = state["routes"].as_array().unwrap().iter().map(|r| r["configDigest"].as_str().unwrap().to_string()).collect();
    digests.sort();
    assert_eq!(digests, vec!["dg-before".to_string(), "dg-same".to_string()], "{state}");

    // 重启：providers.json 里 "same" 没动、"edited" 在 Broker 没运行时改了 Key
    let mut current = HashMap::new();
    current.insert("same".to_string(), before.clone());
    current.insert("edited".to_string(), snapshot("edited", ProviderProtocol::OpenAiChat, &upstream, "sk-after", "dg-after"));
    let proxy = ProviderProxy::start_with(dir.path(), None, rebuild_with(current), test_options(1 << 20, None))
        .await
        .expect("restored");
    assert_eq!(proxy.port(), persisted_port, "the persisted loopback port is rebound");

    // 旧终端（Claude settings 里还是重启前的地址与令牌）：没改过的 Provider 照常可用
    let (status, _, text) = post_messages(&route_same.base_url, Some(&route_same.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 200, "{text}");
    assert_eq!(names(&text), LIFECYCLE.to_vec());
    assert_eq!(last(&requests).headers["authorization"], "Bearer sk-same");
    // 改过的 Provider：旧路由明确失败并提示重新激活，不会把请求发给新 Key
    let (status, _, text) = post_messages(&route_edited.base_url, Some(&route_edited.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 400, "{text}");
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["error"]["type"], json!("invalid_request_error"));
    assert!(
        parsed["error"]["message"].as_str().unwrap().to_ascii_lowercase().contains("activate it again"),
        "{}",
        text
    );
    assert_eq!(hits(&requests), 1, "the stale route never reaches the upstream");
    proxy.shutdown().await;
}

// 上游报错：状态码原样返回并映射成 Anthropic 错误类型；错误信息里不回显上游 Key
#[tokio::test]
async fn ProxyServer_UpstreamError_005() {
    let dir = tempfile::tempdir().unwrap();
    let (upstream, _) = spawn_upstream(Box::new(|_| {
        (401, "application/json", "{\"error\":{\"message\":\"Incorrect API key provided: sk-upstream-A\",\"type\":\"invalid_request_error\"}}".to_string())
    }))
    .await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy.activate(snapshot("p1", ProviderProtocol::OpenAiChat, &upstream, "sk-upstream-A", "d1")).await.unwrap();
    let (status, _, text) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 401);
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["type"], json!("error"));
    assert_eq!(parsed["error"]["type"], json!("authentication_error"));
    let message = parsed["error"]["message"].as_str().unwrap();
    assert!(message.contains("Incorrect API key provided"), "{message}");
    assert!(!message.contains("sk-upstream-A"), "the upstream key is redacted from error messages");
    proxy.shutdown().await;

    for (upstream_status, expected_type) in [(429, "rate_limit_error"), (500, "api_error"), (404, "not_found_error"), (400, "invalid_request_error")] {
        let dir = tempfile::tempdir().unwrap();
        let (upstream, _) = spawn_upstream(Box::new(move |_| (upstream_status, "application/json", "{\"error\":{\"message\":\"boom\"}}".to_string()))).await;
        let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
        let route = proxy.activate(snapshot("p1", ProviderProtocol::OpenAiChat, &upstream, "sk-upstream-A", "d1")).await.unwrap();
        let (status, _, text) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-4o")).await;
        assert_eq!(status, upstream_status, "status passes through");
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["error"]["type"], json!(expected_type));
        proxy.shutdown().await;
    }
}

// 上游无视 stream 返回完整 JSON：代理聚合成一次性的 Anthropic 事件流
#[tokio::test]
async fn ProxyServer_NonStreamJson_006() {
    let dir = tempfile::tempdir().unwrap();
    let (upstream, _) = spawn_upstream(Box::new(|_| {
        (
            200,
            "application/json",
            "{\"id\":\"c1\",\"object\":\"chat.completion\",\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"message\":{\"role\":\"assistant\",\"content\":\"Hello there\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":2,\"total_tokens\":5}}"
                .to_string(),
        )
    }))
    .await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy.activate(snapshot("p1", ProviderProtocol::OpenAiChat, &upstream, "sk-upstream-A", "d1")).await.unwrap();
    let (status, content_type, text) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 200);
    assert!(content_type.starts_with("text/event-stream"), "{content_type}");
    assert_eq!(names(&text), LIFECYCLE.to_vec(), "{text}");
    assert!(events(&text).iter().any(|(_, data)| data["delta"]["text"] == json!("Hello there")));
    proxy.shutdown().await;
}

// 上游连不上：502 api_error，信息里不带上游地址
#[tokio::test]
async fn ProxyServer_UpstreamUnreachable_007() {
    let dir = tempfile::tempdir().unwrap();
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy
        .activate(snapshot("p1", ProviderProtocol::OpenAiChat, &format!("http://127.0.0.1:{port}"), "sk-upstream-A", "d1"))
        .await
        .unwrap();
    let (status, _, text) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 502);
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["error"]["type"], json!("api_error"));
    assert!(!text.contains(&format!("127.0.0.1:{port}")), "the upstream address is not echoed: {text}");
    proxy.shutdown().await;
}

// 不跟随重定向：3xx 当作上游错误返回，凭证不会被带到重定向目标
#[tokio::test]
async fn ProxyServer_NoRedirect_008() {
    let dir = tempfile::tempdir().unwrap();
    let (target, target_hits) = spawn_upstream(Box::new(|_| (200, "text/event-stream", CHAT_SSE.to_string()))).await;
    let (upstream, _) = spawn_upstream_with_redirect(&target).await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy.activate(snapshot("p1", ProviderProtocol::OpenAiChat, &upstream, "sk-upstream-A", "d1")).await.unwrap();
    let (status, _, _) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-4o")).await;
    assert_eq!(status, 502);
    assert_eq!(hits(&target_hits), 0, "the redirect target is never contacted");
    proxy.shutdown().await;
}

/// 任何路径都回 302 → target 的 mock 上游
async fn spawn_upstream_with_redirect(target: &str) -> (String, Arc<Mutex<Vec<RecordedRequest>>>) {
    let router = Router::new()
        .fallback(|axum::extract::State(location): axum::extract::State<String>| async move {
            (StatusCode::FOUND, [("location", location)], "")
        })
        .with_state(target.to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (format!("http://127.0.0.1:{port}"), Arc::new(Mutex::new(Vec::new())))
}

// 只绑 127.0.0.1；端口被别的程序占用时不换端口，明确报错，释放后能原端口恢复
#[tokio::test]
async fn ProxyServer_PortLifecycle_009() {
    let dir = tempfile::tempdir().unwrap();
    let (upstream, _) = chat_upstream().await;
    let persisted_port;
    {
        let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
        assert_eq!(proxy.listener_addr().ip(), std::net::Ipv4Addr::LOCALHOST);
        proxy.activate(snapshot("p1", ProviderProtocol::OpenAiChat, &upstream, "k", "d1")).await.unwrap();
        persisted_port = proxy.port();
        proxy.shutdown().await;
    }
    // 被别的程序占住：不换端口、明确失败
    let squatter = tokio::net::TcpListener::bind(("127.0.0.1", persisted_port)).await.unwrap();
    let err = ProviderProxy::start_with(dir.path(), None, no_rebuild(), test_options(1 << 20, None))
        .await
        .expect_err("must refuse to start");
    assert_eq!(err.code, "provider.proxy_port_unavailable");
    drop(squatter);
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    assert_eq!(proxy.port(), persisted_port, "the same loopback port is reused after restart");
    proxy.shutdown().await;
}

// 三种协议各转发到自己的上游地址、带对各自的鉴权头与请求体形状
#[tokio::test]
async fn ProxyServer_ProtocolTargets_011() {
    let dir = tempfile::tempdir().unwrap();
    let (chat, chat_reqs) = chat_upstream().await;
    let responses_sse = "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-5.6-sol\"}}\n\nevent: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[]}}\n\nevent: response.content_part.added\ndata: {\"type\":\"response.content_part.added\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"\"}}\n\nevent: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"delta\":\"Hi\"}\n\nevent: response.output_text.done\ndata: {\"type\":\"response.output_text.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"text\":\"Hi\"}\n\nevent: response.content_part.done\ndata: {\"type\":\"response.content_part.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"Hi\"}}\n\nevent: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Hi\"}]}}\n\nevent: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":5,\"output_tokens\":1}}}\n\n";
    let (responses, responses_reqs) = spawn_upstream(Box::new(move |_| (200, "text/event-stream", responses_sse.to_string()))).await;
    let gemini_sse = "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Hi\"}]}}]}\n\ndata: {\"candidates\":[{\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":5,\"candidatesTokenCount\":1,\"totalTokenCount\":6}}\n\n";
    let (gemini, gemini_reqs) = spawn_upstream(Box::new(move |_| (200, "text/event-stream", gemini_sse.to_string()))).await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;

    let chat_route = proxy.activate(snapshot("chat", ProviderProtocol::OpenAiChat, &chat, "sk-chat", "d1")).await.unwrap();
    let responses_route = proxy.activate(snapshot("resp", ProviderProtocol::OpenAiResponses, &responses, "sk-resp", "d2")).await.unwrap();
    let gemini_route = proxy.activate(snapshot("gem", ProviderProtocol::GeminiNative, &gemini, "gk-gem", "d3")).await.unwrap();

    for (route, model) in [(&chat_route, "gpt-4o"), (&responses_route, "gpt-5.6-sol"), (&gemini_route, "gemini-2.5-pro")] {
        let (status, _, text) = post_messages(&route.base_url, Some(&route.local_token), client_request(model)).await;
        assert_eq!(status, 200, "{model}");
        assert_eq!(names(&text), LIFECYCLE.to_vec(), "{model}: {text}");
    }
    assert_eq!(last(&chat_reqs).path, "/v1/chat/completions");
    assert_eq!(last(&chat_reqs).headers["authorization"], "Bearer sk-chat");
    assert_eq!(last(&responses_reqs).path, "/v1/responses");
    assert_eq!(last(&responses_reqs).headers["authorization"], "Bearer sk-resp");
    assert_eq!(last(&responses_reqs).body["instructions"], json!("You are Claude Code."));
    assert_eq!(last(&responses_reqs).body["input"][0]["content"][0]["text"], json!("Hello"));
    assert_eq!(last(&gemini_reqs).path, "/v1beta/models/gemini-2.5-pro:streamGenerateContent");
    assert_eq!(last(&gemini_reqs).headers["x-goog-api-key"], "gk-gem");
    assert_eq!(last(&gemini_reqs).body["contents"][0]["parts"][0]["text"], json!("Hello"));
    proxy.shutdown().await;
}

// 上游回了事件流但没标 Content-Type（ChatGPT Codex 后端真机如此：200、无类型、正文 `event: response.created`）：
// 仍按事件流桥接。历史 bug：只看 Content-Type 判流式，这种响应被当成 JSON 整体读，等流结束才报
// 502 `upstream.invalid_response`
#[tokio::test]
async fn ProxyServer_SseWithoutContentType_012() {
    let dir = tempfile::tempdir().unwrap();
    let responses_sse = "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-5.6-sol\"}}\n\nevent: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[]}}\n\nevent: response.content_part.added\ndata: {\"type\":\"response.content_part.added\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"\"}}\n\nevent: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"delta\":\"Hi\"}\n\nevent: response.output_text.done\ndata: {\"type\":\"response.output_text.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"text\":\"Hi\"}\n\nevent: response.content_part.done\ndata: {\"type\":\"response.content_part.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"Hi\"}}\n\nevent: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Hi\"}]}}\n\nevent: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":5,\"output_tokens\":1}}}\n\n";
    let (responses, _) = spawn_upstream(Box::new(move |_| (200, "", responses_sse.to_string()))).await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy.activate(snapshot("resp", ProviderProtocol::OpenAiResponses, &responses, "sk-resp", "d2")).await.unwrap();

    let (status, content_type, text) = post_messages(&route.base_url, Some(&route.local_token), client_request("gpt-5.6-sol")).await;
    assert_eq!(status, 200, "{text}");
    assert!(content_type.starts_with("text/event-stream"), "{content_type}");
    assert_eq!(names(&text), LIFECYCLE.to_vec(), "{text}");
    assert!(events(&text).iter().any(|(_, data)| data["delta"]["text"] == json!("Hi")), "{text}");
    proxy.shutdown().await;
}

const RESPONSES_SSE_HI: &str = "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-5.6-sol\"}}\n\nevent: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[]}}\n\nevent: response.content_part.added\ndata: {\"type\":\"response.content_part.added\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"\"}}\n\nevent: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"delta\":\"Hi\"}\n\nevent: response.output_text.done\ndata: {\"type\":\"response.output_text.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"text\":\"Hi\"}\n\nevent: response.content_part.done\ndata: {\"type\":\"response.content_part.done\",\"item_id\":\"msg_1\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"output_text\",\"text\":\"Hi\"}}\n\nevent: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Hi\"}]}}\n\nevent: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":5,\"output_tokens\":1}}}\n\n";

// 客户端要非流式 JSON（Claude Code 的模型验证就是这种请求：`max_tokens: 1`、`stream: false`，
// 并直接读 `usage.input_tokens`）：上游仍按流式请求，代理把事件流聚合成一条 Anthropic Messages 响应。
// 历史 bug：非流式请求一律 400，CLI 报 `Unable to validate model: undefined is not an object
// (evaluating 'uo.usage.input_tokens')`，`/model <名字>` 切不过去
#[tokio::test]
async fn ProxyServer_NonStreamRequest_013() {
    let dir = tempfile::tempdir().unwrap();
    let (responses, _) = spawn_upstream(Box::new(move |_| (200, "", RESPONSES_SSE_HI.to_string()))).await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy.activate(snapshot("resp", ProviderProtocol::OpenAiResponses, &responses, "sk-resp", "d2")).await.unwrap();

    let mut request = client_request("gpt-5.6-sol");
    request["stream"] = json!(false);
    request["max_tokens"] = json!(1);
    let (status, content_type, text) = post_messages(&route.base_url, Some(&route.local_token), request).await;
    assert_eq!(status, 200, "{text}");
    assert!(content_type.starts_with("application/json"), "{content_type}");
    let body: Value = serde_json::from_str(&text).expect("a single JSON object");
    assert_eq!(body["type"], json!("message"));
    assert_eq!(body["role"], json!("assistant"));
    assert_eq!(body["model"], json!("gpt-5.6-sol"));
    assert_eq!(body["content"], json!([{ "type": "text", "text": "Hi" }]));
    assert_eq!(body["stop_reason"], json!("end_turn"));
    assert_eq!(body["stop_sequence"], Value::Null);
    assert_eq!(body["usage"]["input_tokens"], json!(5), "{text}");
    assert_eq!(body["usage"]["output_tokens"], json!(1), "{text}");
    proxy.shutdown().await;
}

// ---------- 上游选路：公网地址不能一律走系统代理 ----------
// 背景：开着系统代理的国内机器，代理把智谱这类国内端点路由到坏节点（握手被掐），直连才通；
// OpenAI / ChatGPT 又必须走代理。规则：先走上次走得通的路，连不上再换另一条，走得通的记下来

use crate::provider_proxy::forward::{plan_routes, route_order, ProxyClientPool, Route, RouteMemory, UpstreamClients};

// 没记过的先直连；记过就先走记住的那条，另一条留作回退
#[test]
fn UpstreamRoute_Order_001() {
    assert_eq!(route_order(None), [Route::Direct, Route::Proxy]);
    assert_eq!(route_order(Some(Route::Direct)), [Route::Direct, Route::Proxy]);
    assert_eq!(route_order(Some(Route::Proxy)), [Route::Proxy, Route::Direct]);
    assert_eq!(plan_routes(None, "open.bigmodel.cn"), vec![Route::Direct, Route::Proxy]);
    assert_eq!(plan_routes(Some(Route::Proxy), "open.bigmodel.cn"), vec![Route::Proxy, Route::Direct]);
}

// 记下来的路要跨重启保留：落盘后重新加载能读回；没给落盘位置时只在内存里
#[test]
fn UpstreamRoute_Persist_002() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    let mut memory = RouteMemory::load(Some(path.clone()));
    assert_eq!(memory.get("open.bigmodel.cn"), None);
    memory.remember("open.bigmodel.cn", Route::Direct);
    memory.remember("chatgpt.com", Route::Proxy);

    let reloaded = RouteMemory::load(Some(path));
    assert_eq!(reloaded.get("open.bigmodel.cn"), Some(Route::Direct));
    assert_eq!(reloaded.get("chatgpt.com"), Some(Route::Proxy));
    assert_eq!(reloaded.get("api.openai.com"), None);

    let mut volatile = RouteMemory::load(None);
    volatile.remember("api.deepseek.com", Route::Direct);
    assert_eq!(volatile.get("api.deepseek.com"), Some(Route::Direct));
}

// 落盘文件坏了不能让代理起不来：当成没有记录
#[test]
fn UpstreamRoute_CorruptFile_003() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    std::fs::write(&path, "{ not json").unwrap();
    assert_eq!(RouteMemory::load(Some(path)).get("chatgpt.com"), None);
    assert_eq!(plan_routes(None, "open.bigmodel.cn"), vec![Route::Direct, Route::Proxy]);
}

// 必须走代理的主机（ChatGPT 后端、OpenAI 登录 / 刷新令牌）没记过时只走代理：
// 不用先等直连超时；记过则仍以记录为准；其他主机没记过仍先直连
#[test]
fn UpstreamRoute_AlwaysProxy_005() {
    assert_eq!(plan_routes(None, "chatgpt.com"), vec![Route::Proxy]);
    assert_eq!(plan_routes(None, "CHATGPT.COM"), vec![Route::Proxy]);
    assert_eq!(plan_routes(None, "auth.openai.com"), vec![Route::Proxy]);
    assert_eq!(plan_routes(Some(Route::Direct), "chatgpt.com"), vec![Route::Direct, Route::Proxy]);
    assert_eq!(plan_routes(Some(Route::Proxy), "chatgpt.com"), vec![Route::Proxy, Route::Direct]);
    assert_eq!(plan_routes(None, "api.openai.com"), vec![Route::Direct, Route::Proxy]);
    assert_eq!(plan_routes(None, "open.bigmodel.cn"), vec![Route::Direct, Route::Proxy]);
}

// 系统代理客户端只在构建时读一次设置：重建会重新调用构建办法；节流窗口内不重复重建
#[test]
fn UpstreamRoute_ProxyPoolRebuild_006() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let builds = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&builds);
    let mut pool = ProxyClientPool::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
        reqwest::Client::new()
    });
    assert_eq!(builds.load(Ordering::SeqCst), 1, "constructing the pool builds the client once");
    assert!(pool.rebuild(), "the first rebuild goes through");
    assert_eq!(builds.load(Ordering::SeqCst), 2);
    assert!(!pool.rebuild(), "a second rebuild inside the throttle window is skipped");
    assert_eq!(builds.load(Ordering::SeqCst), 2);
}

// 经系统代理那条路连不上（开关系统代理、代理换端口后旧客户端指向旧端口）：
// 重建一次系统代理客户端再试，成功了就走得通，不用重启 CC-Box。
// 历史 bug：系统代理关掉后 CC-Box 仍连旧代理端口，国内接口拉模型一律 connection failed，重启才好
#[tokio::test]
async fn UpstreamRoute_RebuildProxyClientAndRetry_007() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    // 一个已经关掉的本地端口：往它发的连接立刻被拒，相当于「代理软件换了端口」
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = closed.local_addr().unwrap().port();
    drop(closed);
    // 真正的上游；重建后的「代理」客户端把主机名解析到它
    let (upstream, requests) = spawn_upstream(Box::new(|_| (200, "text/event-stream", CHAT_SSE.to_string()))).await;
    let live_port = upstream.rsplit(':').next().unwrap().to_string();

    let dir = tempfile::tempdir().unwrap();
    let routes_path = dir.path().join("routes.json");
    // 这台主机之前一直经代理可用：先走代理
    std::fs::write(&routes_path, br#"{"upstream.example":"proxy"}"#).unwrap();

    let builds = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&builds);
    let resolved_port = live_port.clone();
    let clients = UpstreamClients::with_proxy_factory(
        None,
        Some(routes_path),
        move || {
            let first = counter.fetch_add(1, Ordering::SeqCst) == 0;
            if first {
                reqwest::Client::builder()
                    .proxy(reqwest::Proxy::all(format!("http://127.0.0.1:{dead_port}")).unwrap())
                    .build()
                    .unwrap()
            } else {
                reqwest::Client::builder()
                    .no_proxy()
                    .resolve("upstream.example", format!("127.0.0.1:{resolved_port}").parse().unwrap())
                    .build()
                    .unwrap()
            }
        },
    );

    // 主机名不是私网地址，所以会进选路
    let url = format!("http://upstream.example:{live_port}/v1/chat/completions");
    let response = clients.send(&url, |client| client.get(&url)).await.expect("the rebuilt proxy client reaches the upstream");
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(hits(&requests), 1, "the request is delivered exactly once");
    assert_eq!(builds.load(Ordering::SeqCst), 2, "the proxy client was rebuilt exactly once");
}

// 私网 / loopback 地址永远直连，不进选路记录
#[tokio::test]
async fn UpstreamRoute_PrivateAlwaysDirect_004() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    let (upstream, _) = chat_upstream().await;
    let clients = UpstreamClients::with_options(None, Some(path.clone()));
    let response = clients
        .send(&format!("{upstream}/v1/chat/completions"), |client| client.get(&upstream))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert!(!path.exists(), "a loopback upstream is never written to the route file");
}

// Anthropic SDK 发非流式请求时请求体里没有 `stream` 字段：缺省不能当流式。
// 规则与 cc-switch 一致——`stream` 写了听它的，没写看 `Accept`（要事件流才算流式），再没有就按非流式。
// 历史 bug：缺省当流式，Claude Code 的模型验证拿到一段事件流文本，SDK 当成消息对象读 usage 报
// `undefined is not an object (evaluating 'uo.usage.input_tokens')`
#[tokio::test]
async fn ProxyServer_StreamOmittedFollowsAccept_014() {
    let dir = tempfile::tempdir().unwrap();
    let (responses, _) = spawn_upstream(Box::new(move |_| (200, "", RESPONSES_SSE_HI.to_string()))).await;
    let proxy = start(dir.path(), 1 << 20, no_rebuild()).await;
    let route = proxy.activate(snapshot("resp", ProviderProtocol::OpenAiResponses, &responses, "sk-resp", "d2")).await.unwrap();

    let mut request = client_request("gpt-5.6-sol");
    request.as_object_mut().unwrap().remove("stream");
    request["max_tokens"] = json!(1);
    let send = |accept: Option<&str>| {
        let mut http = http_client()
            .post(format!("{}/v1/messages", route.base_url))
            .header("x-api-key", &route.local_token)
            .header("anthropic-version", "2023-06-01")
            .json(&request);
        if let Some(accept) = accept {
            http = http.header("accept", accept);
        }
        http
    };

    for accept in [Some("application/json"), None] {
        let response = send(accept).send().await.unwrap();
        let status = response.status().as_u16();
        let content_type = response.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let text = response.text().await.unwrap();
        assert_eq!(status, 200, "accept={accept:?}: {text}");
        assert!(content_type.starts_with("application/json"), "accept={accept:?}: {content_type}");
        let body: Value = serde_json::from_str(&text).expect("a single JSON object");
        assert_eq!(body["type"], json!("message"));
        assert_eq!(body["content"], json!([{ "type": "text", "text": "Hi" }]));
        assert_eq!(body["usage"]["input_tokens"], json!(5), "accept={accept:?}: {text}");
    }

    let response = send(Some("text/event-stream")).send().await.unwrap();
    let content_type = response.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let text = response.text().await.unwrap();
    assert!(content_type.starts_with("text/event-stream"), "{content_type}");
    assert_eq!(names(&text), LIFECYCLE.to_vec(), "{text}");
    proxy.shutdown().await;
}
