//! Provider 探测测试：拉上游模型列表、测连接（含 ChatGPT 订阅 / Codex 后端的请求契约）。
//!
//! 期望值来源：
//! - 各协议公开的模型列表端点：OpenAI `GET {base}/v1/models` → `data[].id`；
//!   Gemini `GET {base}/v1beta/models` → `models[].name`；Anthropic `GET {base}/v1/models`
//! - Anthropic Messages：`POST {base}/v1/messages`，`ANTHROPIC_API_KEY` → `x-api-key`、
//!   `ANTHROPIC_AUTH_TOKEN` → `Authorization: Bearer`，头 `anthropic-version: 2023-06-01`
//! - ChatGPT Codex 后端契约（OpenAI codex-rs `ResponsesApiRequest`）：固定路径 `/responses`、
//!   `store:false`、`include` 含 `reasoning.encrypted_content`、`instructions` / `tools` /
//!   `parallel_tool_calls` 必填、不带 `max_output_tokens` / `temperature` / `top_p`；
//!   模型列表 `GET /models?client_version=0.177.3`；身份头 Bearer + `chatgpt-account-id` +
//!   `originator: codex_cli_rs` + `version: 0.177.3`

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri},
    Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde_json::{json, Value};

use crate::codex_oauth::{CodexOAuthManager, OAuthEndpoints};
use crate::provider_protocol::{AuthStyle, ProviderProtocol, ResolvedProvider};
use crate::provider_proxy::forward::UpstreamClients;
use crate::provider_proxy::probe::{fetch_models, test_connection};
use crate::provider_proxy::routes::ActivationSnapshot;

// ---------- 测试辅助 ----------

#[derive(Debug, Clone)]
struct Recorded {
    method: String,
    path: String,
    query: String,
    headers: HashMap<String, String>,
    body: Value,
}

type Responder = Box<dyn FnMut(&Recorded) -> (u16, &'static str, String) + Send>;

#[derive(Clone, Default)]
struct UpstreamState {
    requests: Arc<Mutex<Vec<Recorded>>>,
}

async fn spawn_upstream(responder: Responder) -> (String, Arc<Mutex<Vec<Recorded>>>) {
    let state = UpstreamState::default();
    let responder = Arc::new(Mutex::new(responder));
    let router = Router::new()
        .fallback(
            |State(state): State<UpstreamState>, method: Method, uri: Uri, headers: HeaderMap, body: Bytes| async move {
                let record = Recorded {
                    method: method.to_string(),
                    path: uri.path().to_string(),
                    query: uri.query().unwrap_or("").to_string(),
                    headers: headers
                        .iter()
                        .map(|(k, v)| (k.as_str().to_ascii_lowercase(), v.to_str().unwrap_or("").to_string()))
                        .collect(),
                    body: serde_json::from_slice(&body).unwrap_or(Value::Null),
                };
                state.requests.lock().unwrap().push(record.clone());
                let (status, content_type, body) = (*responder.lock().unwrap())(&record);
                (
                    StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                    [("content-type", content_type)],
                    body,
                )
            },
        )
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (format!("http://127.0.0.1:{port}"), state.requests)
}

fn last(requests: &Arc<Mutex<Vec<Recorded>>>) -> Recorded {
    requests.lock().unwrap().last().unwrap().clone()
}

fn resolved(protocol: ProviderProtocol, base_url: &str, api_key: &str, model: &str) -> ResolvedProvider {
    ResolvedProvider {
        protocol,
        base_url: base_url.to_string(),
        api_key: api_key.to_string(),
        auth: match protocol {
            ProviderProtocol::GeminiNative => AuthStyle::GoogleApiKey,
            _ => AuthStyle::Bearer,
        },
        is_full_url: false,
        codex_fast_mode: false,
        model: model.to_string(),
    }
}

fn snapshot_of(resolved: ResolvedProvider) -> ActivationSnapshot {
    ActivationSnapshot {
        provider_id: "p1".to_string(),
        resolved,
        config_digest: "d".to_string(),
    }
}

const CHAT_SSE: &str = "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hi\"},\"finish_reason\":null}]}\n\ndata: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":1,\"total_tokens\":6}}\n\ndata: [DONE]\n\n";

fn jwt(payload: Value) -> String {
    format!("{}.{}.c2ln", URL_SAFE_NO_PAD.encode(serde_json::to_vec(&json!({ "alg": "RS256", "typ": "JWT" })).unwrap()), URL_SAFE_NO_PAD.encode(serde_json::to_vec(&payload).unwrap()))
}

/// 已登录的 ChatGPT 账号 + mock token 端点（刷新时换出 access token；token 请求是表单编码）
async fn logged_in_codex() -> (tempfile::TempDir, Arc<CodexOAuthManager>) {
    let dir = tempfile::tempdir().unwrap();
    let token_server = Router::new().route(
        "/oauth/token",
        axum::routing::post(|axum::Form(form): axum::Form<HashMap<String, String>>| async move {
            assert_eq!(form["grant_type"], "refresh_token", "the in-memory access token is refetched");
            (
                StatusCode::OK,
                [("content-type", "application/json")],
                json!({ "access_token": jwt(json!({ "sub": "user-1" })) }).to_string(),
            )
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, token_server).await;
    });
    let token_url = format!("http://127.0.0.1:{port}/oauth/token");
    let stored = json!({
        "version": 1,
        "protection": "plain",
        "accountId": "local-1",
        "workspaceId": "ws-111",
        "email": "me@example.com",
        "refreshToken": "refresh-1",
        "idToken": jwt(json!({ "sub": "user-1", "email": "me@example.com", "https://api.openai.com/auth": { "chatgpt_account_id": "ws-111" } })),
        "authenticatedAt": 1,
        "tokenUpdatedAt": 1
    });
    std::fs::write(dir.path().join("codex_oauth_auth.json"), stored.to_string()).unwrap();
    let manager = Arc::new(CodexOAuthManager::load(dir.path(), OAuthEndpoints {
        authorize_url: "https://auth.openai.com/oauth/authorize".to_string(),
        token_url,
    }));
    (dir, manager)
}

fn codex_resolved(fast: bool) -> ResolvedProvider {
    ResolvedProvider {
        protocol: ProviderProtocol::OpenAiResponses,
        base_url: "https://chatgpt.com/backend-api/codex".to_string(),
        api_key: String::new(),
        auth: AuthStyle::CodexOAuth,
        is_full_url: false,
        codex_fast_mode: fast,
        model: "gpt-5.6-sol".to_string(),
    }
}

// ---------- 模型列表 ----------

// 四种协议各请求自己的模型列表端点，带对各自的鉴权头；结果去重排序
#[tokio::test]
async fn Probe_Models_ByProtocol_001() {
    let (upstream, requests) = spawn_upstream(Box::new(|req| match req.path.as_str() {
        "/v1/models" => (200, "application/json", json!({ "data": [ { "id": "gpt-4o" }, { "id": "gpt-4o-mini" } ] }).to_string()),
        "/v1beta/models" => (200, "application/json", json!({ "models": [ { "name": "models/gemini-2.5-pro" }, { "name": "models/gemini-2.5-flash" } ] }).to_string()),
        _ => (404, "application/json", "{}".to_string()),
    }))
    .await;
    let clients = UpstreamClients::new();

    for (protocol, model) in [(ProviderProtocol::OpenAiChat, "m"), (ProviderProtocol::OpenAiResponses, "m"), (ProviderProtocol::Anthropic, "m")] {
        let models = fetch_models(&clients, &resolved(protocol, &upstream, "sk-x", model), None).await.unwrap();
        assert_eq!(models, vec!["gpt-4o", "gpt-4o-mini"], "{protocol:?}");
        let sent = last(&requests);
        assert_eq!(sent.method, "GET");
        assert_eq!(sent.path, "/v1/models");
        assert_eq!(sent.headers["authorization"], "Bearer sk-x");
    }
    let models = fetch_models(&clients, &resolved(ProviderProtocol::GeminiNative, &upstream, "gk", "m"), None).await.unwrap();
    assert_eq!(models, vec!["gemini-2.5-flash", "gemini-2.5-pro"]);
    let sent = last(&requests);
    assert_eq!(sent.path, "/v1beta/models");
    assert_eq!(sent.headers["x-goog-api-key"], "gk");
    assert!(sent.headers.get("authorization").is_none());
}

// 模型列表失败：上游 401 / 连不上 / 空列表 / 缺 Key，各给稳定错误码
#[tokio::test]
async fn Probe_Models_Errors_002() {
    let clients = UpstreamClients::new();
    let (denied, _) = spawn_upstream(Box::new(|_| (401, "application/json", "{}".to_string()))).await;
    let err = fetch_models(&clients, &resolved(ProviderProtocol::OpenAiChat, &denied, "sk", "m"), None).await.expect_err("401");
    assert_eq!(err.code, "upstream.http_error");
    assert!(err.detail.contains("401"), "the upstream status is kept for display: {}", err.detail);

    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    let err = fetch_models(&clients, &resolved(ProviderProtocol::OpenAiChat, &format!("http://127.0.0.1:{port}"), "sk", "m"), None).await.expect_err("unreachable");
    assert_eq!(err.code, "upstream.unreachable");

    let (empty, _) = spawn_upstream(Box::new(|_| (200, "application/json", json!({ "data": [] }).to_string()))).await;
    let err = fetch_models(&clients, &resolved(ProviderProtocol::OpenAiChat, &empty, "sk", "m"), None).await.expect_err("empty");
    assert_eq!(err.code, "upstream.empty_response");

    let mut no_key = resolved(ProviderProtocol::OpenAiChat, &empty, "", "m");
    no_key.api_key = String::new();
    let err = fetch_models(&clients, &no_key, None).await.expect_err("no key");
    assert_eq!(err.code, "provider.api_key_missing");
}

// ---------- 测连接 ----------

// 需要代理的协议：测连接走与真实请求同一条转发路径；成功 / 连不上 / 上游报错 / 流内错误各有稳定码
#[tokio::test]
async fn Probe_Connection_Proxied_003() {
    let clients = UpstreamClients::new();
    let (ok, requests) = spawn_upstream(Box::new(|_| (200, "text/event-stream", CHAT_SSE.to_string()))).await;
    let outcome = test_connection(&clients, &snapshot_of(resolved(ProviderProtocol::OpenAiChat, &ok, "sk", "gpt-4o")), None).await;
    assert!(outcome.success, "{outcome:?}");
    assert_eq!(outcome.code, "ok");
    assert!(outcome.latency_ms.is_some());
    let sent = last(&requests);
    assert_eq!(sent.body["stream"], json!(true), "a probe is a real streaming request");
    assert_eq!(sent.body["model"], json!("gpt-4o"), "the provider's default model is used");
    assert_eq!(sent.body["messages"][0]["content"], json!("Hi"));

    let (broken, _) = spawn_upstream(Box::new(|_| (500, "application/json", json!({ "error": { "message": "boom" } }).to_string()))).await;
    let outcome = test_connection(&clients, &snapshot_of(resolved(ProviderProtocol::OpenAiChat, &broken, "sk", "gpt-4o")), None).await;
    assert!(!outcome.success);
    assert_eq!(outcome.code, "upstream.http_error");
    assert!(
        outcome.detail.as_deref().unwrap().contains("HTTP 500"),
        "the upstream status is kept for display: {outcome:?}"
    );

    let (errored, _) = spawn_upstream(Box::new(|_| {
        (200, "text/event-stream", "data: {\"error\":{\"message\":\"quota exceeded\",\"type\":\"insufficient_quota\"}}\n\n".to_string())
    }))
    .await;
    let outcome = test_connection(&clients, &snapshot_of(resolved(ProviderProtocol::OpenAiChat, &errored, "sk", "gpt-4o")), None).await;
    assert!(!outcome.success);
    assert_eq!(outcome.code, "upstream.error_event");
    assert!(outcome.detail.as_deref().unwrap().contains("quota exceeded"), "{outcome:?}");

    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    let outcome = test_connection(&clients, &snapshot_of(resolved(ProviderProtocol::OpenAiChat, &format!("http://127.0.0.1:{port}"), "sk", "gpt-4o")), None).await;
    assert!(!outcome.success);
    assert_eq!(outcome.code, "upstream.unreachable");
}

// anthropic 协议直连：地址、鉴权头按 Key 字段、anthropic-version、流式小请求；缺 Key 报 api_key_missing
#[tokio::test]
async fn Probe_Connection_Anthropic_004() {
    let clients = UpstreamClients::new();
    let (upstream, requests) = spawn_upstream(Box::new(|_| {
        (200, "text/event-stream", "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_1\"}}\n\n".to_string())
    }))
    .await;

    let via_token = ResolvedProvider { auth: AuthStyle::Bearer, ..resolved(ProviderProtocol::Anthropic, &upstream, "tok-1", "claude-x") };
    let outcome = test_connection(&clients, &snapshot_of(via_token), None).await;
    assert!(outcome.success, "{outcome:?}");
    let sent = last(&requests);
    assert_eq!(sent.method, "POST");
    assert_eq!(sent.path, "/v1/messages");
    assert_eq!(sent.headers["authorization"], "Bearer tok-1");
    assert_eq!(sent.headers["anthropic-version"], "2023-06-01");
    assert_eq!(sent.body["model"], json!("claude-x"));
    assert_eq!(sent.body["stream"], json!(true));
    assert!(sent.body["max_tokens"].as_u64().unwrap() <= 16, "keep the probe cheap");

    let via_key = ResolvedProvider { auth: AuthStyle::XApiKey, ..resolved(ProviderProtocol::Anthropic, &upstream, "sk-ant", "claude-x") };
    assert!(test_connection(&clients, &snapshot_of(via_key), None).await.success);
    assert_eq!(last(&requests).headers["x-api-key"], "sk-ant");
}

// ChatGPT 订阅：模型列表打 Codex 后端固定地址并带全套身份头；未登录给明确错误码
#[tokio::test]
async fn Probe_Codex_Models_005() {
    let (_dir, codex) = logged_in_codex().await;
    let (backend, requests) = spawn_upstream(Box::new(|_| {
        (200, "application/json", json!({ "models": [ { "slug": "gpt-5.6-sol" }, { "slug": "gpt-5.6-luna" } ] }).to_string())
    }))
    .await;
    let clients = UpstreamClients::with_codex_backend(Some(backend.clone()));
    let models = fetch_models(&clients, &codex_resolved(false), Some(&codex)).await.unwrap();
    assert_eq!(models, vec!["gpt-5.6-luna", "gpt-5.6-sol"]);

    let sent = last(&requests);
    assert_eq!(sent.method, "GET");
    assert_eq!(sent.path, "/models");
    assert_eq!(sent.query, "client_version=0.177.3");
    assert!(sent.headers["authorization"].starts_with("Bearer "), "the live access token");
    assert_eq!(sent.headers["chatgpt-account-id"], "ws-111");
    assert_eq!(sent.headers["originator"], "codex_cli_rs");
    assert_eq!(sent.headers["version"], "0.177.3");

    // 未登录
    let empty = tempfile::tempdir().unwrap();
    let signed_out = CodexOAuthManager::load(empty.path(), OAuthEndpoints::production());
    let err = fetch_models(&clients, &codex_resolved(false), Some(&signed_out)).await.expect_err("not logged in");
    assert_eq!(err.code, "codex_oauth.not_logged_in");
    let outcome = test_connection(&clients, &snapshot_of(codex_resolved(false)), Some(&signed_out)).await;
    assert!(!outcome.success);
    assert_eq!(outcome.code, "codex_oauth.not_logged_in");
}

// ChatGPT 订阅：生成请求满足 Codex 后端契约（见文件头）；FAST 才带 service_tier
#[tokio::test]
async fn Probe_Codex_RequestContract_006() {
    let (_dir, codex) = logged_in_codex().await;
    let (backend, requests) = spawn_upstream(Box::new(|_| {
        (
            200,
            "text/event-stream",
            "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":3,\"output_tokens\":1}}}\n\n".to_string(),
        )
    }))
    .await;
    let clients = UpstreamClients::with_codex_backend(Some(backend));

    let outcome = test_connection(&clients, &snapshot_of(codex_resolved(false)), Some(&codex)).await;
    assert!(outcome.success, "{outcome:?}");
    let sent = last(&requests);
    assert_eq!(sent.method, "POST");
    assert_eq!(sent.path, "/responses", "the fixed Codex backend path");
    assert_eq!(sent.headers["authorization"].starts_with("Bearer "), true);
    assert_eq!(sent.headers["chatgpt-account-id"], "ws-111");
    assert_eq!(sent.headers["originator"], "codex_cli_rs");
    assert_eq!(sent.headers["version"], "0.177.3");
    assert_eq!(sent.body["model"], json!("gpt-5.6-sol"));
    assert_eq!(sent.body["store"], json!(false));
    assert_eq!(sent.body["include"], json!(["reasoning.encrypted_content"]));
    assert_eq!(sent.body["instructions"], json!(""), "required field: the probe sends no system prompt, so it defaults to empty");
    assert_eq!(sent.body["tools"], json!([]), "required field, defaulted when the probe sends no tools");
    assert_eq!(sent.body["parallel_tool_calls"], json!(true));
    assert_eq!(sent.body["stream"], json!(true));
    for absent in ["max_output_tokens", "temperature", "top_p", "service_tier"] {
        assert!(sent.body.get(absent).is_none(), "{absent} must not be sent");
    }

    let outcome = test_connection(&clients, &snapshot_of(codex_resolved(true)), Some(&codex)).await;
    assert!(outcome.success, "{outcome:?}");
    assert_eq!(last(&requests).body["service_tier"], json!("priority"), "FAST mode opts into the priority tier");
}
