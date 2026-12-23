//! 单账号 Codex（ChatGPT 订阅）OAuth 管理器测试。
//!
//! 期望值来源：OAuth 2.0 授权码 + PKCE（RFC 7636）、OpenAI Codex 客户端的固定参数
//! （client_id、redirect_uri `http://localhost:1455/auth/callback`、scope）与
//! ChatGPT Codex 后端的请求契约。token 端点用本地 axum mock，走真实 HTTP 路径。

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::codex_oauth::{self as oauth, CodexOAuthManager, OAuthEndpoints, CODEX_OAUTH_RISK_VERSION};

// ---------- 测试辅助 ----------

type Form = HashMap<String, String>;
type Responder = Box<dyn FnMut(usize, &Form) -> (u16, Value) + Send>;

struct TokenServer {
    url: String,
    requests: Arc<Mutex<Vec<Form>>>,
}

#[derive(Clone)]
struct TokenState {
    requests: Arc<Mutex<Vec<Form>>>,
    responder: Arc<Mutex<Responder>>,
}

async fn spawn_token_server(responder: Responder) -> TokenServer {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let state = TokenState {
        requests: requests.clone(),
        responder: Arc::new(Mutex::new(responder)),
    };
    let router = Router::new()
        .route("/oauth/token", post(token_handler))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    TokenServer {
        url: format!("http://127.0.0.1:{port}/oauth/token"),
        requests,
    }
}

async fn token_handler(State(state): State<TokenState>, axum::Form(form): axum::Form<Form>) -> (StatusCode, Json<Value>) {
    let n = state.requests.lock().unwrap().len();
    state.requests.lock().unwrap().push(form.clone());
    let (status, body) = (state.responder.lock().unwrap())(n, &form);
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(body),
    )
}

fn b64(value: &Value) -> String {
    URL_SAFE_NO_PAD.encode(serde_json::to_vec(value).unwrap())
}

/// 手工拼一个 JWT（只看 payload，不签名）：`header.payload.signature`
fn jwt(payload: Value) -> String {
    format!("{}.{}.c2ln", b64(&json!({ "alg": "RS256", "typ": "JWT" })), b64(&payload))
}

fn id_token(sub: &str, workspace: &str, email: &str) -> String {
    jwt(json!({
        "sub": sub,
        "email": email,
        "https://api.openai.com/auth": { "chatgpt_account_id": workspace }
    }))
}

/// 一次成功的登录响应：带刷新令牌轮转，`expires_in` 可控
fn token_ok(refresh: &str, expires_in: i64) -> Value {
    json!({
        "access_token": jwt(json!({ "sub": "user-1", "scope": "openid profile email" })),
        "refresh_token": refresh,
        "id_token": id_token("auth0|user-1", "ws-111", "me@example.com"),
        "expires_in": expires_in,
        "token_type": "Bearer"
    })
}

fn fresh_port() -> u16 {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let listener = std::net::TcpListener::bind(addr).unwrap();
    listener.local_addr().unwrap().port()
}

fn endpoints(token_url: &str) -> OAuthEndpoints {
    OAuthEndpoints {
        authorize_url: "https://auth.openai.com/oauth/authorize".to_string(),
        token_url: token_url.to_string(),
    }
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

async fn wait_logged_in(manager: &CodexOAuthManager, flow_id: &str) -> oauth::CodexOAuthPublicStatus {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match manager.poll_flow(flow_id).await {
            Ok(status) if status.logged_in => return status,
            Ok(_) => {}
            Err(e) => panic!("login flow failed: {}", e.code),
        }
        assert!(Instant::now() < deadline, "login did not complete in time");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn port_is_free(port: u16) -> bool {
    tokio::net::TcpListener::bind(("127.0.0.1", port)).await.is_ok()
}

async fn free_port_eventually(port: u16) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !port_is_free(port).await {
        assert!(Instant::now() < deadline, "callback port {port} was not released");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn status_hits(requests: &Arc<Mutex<Vec<Form>>>) -> usize {
    requests.lock().unwrap().len()
}

fn last_form(requests: &Arc<Mutex<Vec<Form>>>) -> Form {
    requests.lock().unwrap().last().unwrap().clone()
}

// ---------- 纯函数 ----------

// 授权地址：授权码 + PKCE S256 + 固定 client_id / redirect / scope；verifier 只以挑战值出现
#[test]
fn CodexOauth_AuthorizeUrl_001() {
    let url = oauth::authorize_url("verifier-123", "state-xyz", &endpoints("http://unused"));
    let parsed = reqwest::Url::parse(&url).unwrap();
    let query: HashMap<String, String> = parsed.query_pairs().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    assert_eq!(parsed.path(), "/oauth/authorize");
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["client_id"], "app_EMoamEEZ73f0CkXaXp7hrann");
    assert_eq!(query["redirect_uri"], "http://localhost:1455/auth/callback");
    assert_eq!(query["scope"], "openid profile email offline_access api.connectors.read api.connectors.invoke");
    assert_eq!(query["code_challenge_method"], "S256");
    assert_eq!(query["state"], "state-xyz");
    assert_eq!(query["id_token_add_organizations"], "true");
    assert_eq!(query["codex_cli_simplified_flow"], "true");
    assert_eq!(query["originator"], "codex_cli_rs");
    // S256：BASE64URL(SHA256(verifier))，无填充
    assert_eq!(query["code_challenge"], URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-123")));
    assert!(!query.contains_key("code_verifier"), "the verifier never leaves the device");
}

// 回调校验：state 缺失 / 不符 / 重复、code 与 error 同时出现、code 为空都拒绝；
// 拒绝授权返回 denied；百分号编码正确解码
#[test]
fn CodexOauth_ParseCallback_002() {
    for bad in [
        "code=c",
        "state=wrong&code=c",
        "state=s&state=s&code=c",
        "state=s&code=c&error=denied",
        "state=s&code=",
        "state=s",
        "",
    ] {
        assert!(oauth::parse_callback(bad, "s").is_err(), "must reject {bad:?}");
    }
    assert_eq!(oauth::parse_callback("state=s&code=a%2Bb", "s"), Ok(Ok("a+b".to_string())));
    assert!(matches!(oauth::parse_callback("state=s&error=access_denied", "s"), Ok(Err(_))));
}

// ---------- 登录流程 ----------

// 未确认当前版本的风险提示：不得启动登录流程
#[tokio::test]
async fn CodexOauth_RiskNotConfirmed_003() {
    let dir = tempfile::tempdir().unwrap();
    let manager = CodexOAuthManager::load(dir.path(), endpoints("http://127.0.0.1:9/oauth/token"));
    let err = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION + 1, fresh_port(), Duration::from_secs(5))
        .await
        .expect_err("must refuse");
    assert_eq!(err.code, "codex_oauth.risk_not_confirmed");
    assert!(manager.public_status().flow.is_none());
}

// 1455 被别的程序占用：明确报错，不换端口、不打扰占用者
#[tokio::test]
async fn CodexOauth_PortBusy_004() {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_token_server(Box::new(|_, _| (200, token_ok("r", 3600)))).await;
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let unrelated = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = unrelated.local_addr().unwrap().port();
    let err = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(5))
        .await
        .expect_err("must fail");
    assert_eq!(err.code, "codex_oauth.callback_port_busy");
    assert!(manager.public_status().flow.is_none());
    assert!(unrelated.local_addr().is_ok(), "the foreign listener is left alone");
}

// 完整登录：换 token 的表单字段正确（verifier 与授权地址里的挑战值对得上）；
// 落盘不含 access token；公开状态不含任何令牌；回调端口在登录后释放
#[tokio::test]
async fn CodexOauth_LoginHappyPath_005() {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_token_server(Box::new(|_, _| (200, token_ok("refresh-1", 3600)))).await;
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
        .await
        .unwrap();

    // 授权地址里的挑战值必须能由换 token 时提交的 verifier 推出（否则 PKCE 校验失败）
    let authorize = reqwest::Url::parse(&started.authorization_url).unwrap();
    let challenge = authorize.query_pairs().find(|(k, _)| k == "code_challenge").unwrap().1.to_string();
    let state = authorize.query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
    assert!(!started.flow_id.is_empty());
    assert_eq!(manager.public_status().flow.as_ref().map(|f| f.id.clone()), Some(started.flow_id.clone()));

    assert!(!state.is_empty() && state.len() >= 32, "state is high-entropy");
    let callback = format!("http://127.0.0.1:{port}/auth/callback");
    let resp = http_client()
        .get(&callback)
        .query(&[("state", state.as_str()), ("code", "the-auth-code")])
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    assert_eq!(resp.headers()["cache-control"], "no-store");
    assert_eq!(resp.headers()["referrer-policy"], "no-referrer");

    let status = wait_logged_in(&manager, &started.flow_id).await;
    assert!(status.logged_in);
    assert!(!status.needs_relogin);
    assert_eq!(status.email.as_deref(), Some("me@example.com"));
    assert_eq!(status.workspace_id.as_deref(), Some("ws-111"));
    assert!(status.flow.is_none(), "flow is cleared after login");

    let form = last_form(&server.requests);
    assert_eq!(form["grant_type"], "authorization_code");
    assert_eq!(form["code"], "the-auth-code");
    assert_eq!(form["redirect_uri"], "http://localhost:1455/auth/callback");
    assert_eq!(form["client_id"], "app_EMoamEEZ73f0CkXaXp7hrann");
    assert_eq!(
        URL_SAFE_NO_PAD.encode(Sha256::digest(form["code_verifier"].as_bytes())),
        challenge,
        "code_verifier matches the S256 challenge in the authorize URL"
    );
    assert_eq!(status_hits(&server.requests), 1);

    // 落盘：版本化、只有约定的字段；access token 只在内存
    let raw = std::fs::read_to_string(manager.store_path()).unwrap();
    let stored: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(stored["version"], json!(1));
    assert_eq!(stored["protection"], json!("plain"));
    assert_eq!(stored["refreshToken"], json!("refresh-1"));
    assert_eq!(stored["workspaceId"], json!("ws-111"));
    assert_eq!(stored["email"], json!("me@example.com"));
    assert!(stored["authenticatedAt"].as_i64().is_some());
    assert!(stored["tokenUpdatedAt"].as_i64().is_some());
    let mut keys: Vec<&str> = stored.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["accountId", "authenticatedAt", "email", "idToken", "protection", "refreshToken", "tokenUpdatedAt", "version", "workspaceId"],
        "access token never persisted"
    );
    let access_token_payload = b64(&json!({ "sub": "user-1", "scope": "openid profile email" }));
    assert!(!raw.contains(&access_token_payload), "access token must not reach disk");
    // 公开状态里没有任何令牌
    let public = serde_json::to_string(&manager.public_status()).unwrap();
    assert!(!public.contains("refresh-1") && !public.contains("the-auth-code"));

    free_port_eventually(port).await;
}

// 同一个登录流程重复回调：第二次 409，不覆盖第一次的结果
#[tokio::test]
async fn CodexOauth_DuplicateCallback_006() {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_token_server(Box::new(|_, _| (200, token_ok("refresh-1", 3600)))).await;
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
        .await
        .unwrap();
    let authorize = reqwest::Url::parse(&started.authorization_url).unwrap();
    let state = authorize.query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
    let callback = format!("http://127.0.0.1:{port}/auth/callback");
    let client = http_client();
    let first = client.get(&callback).query(&[("state", state.as_str()), ("code", "code-1")]).send().await.unwrap();
    assert_eq!(first.status().as_u16(), 200);
    first.bytes().await.unwrap();
    let second = client.get(&callback).query(&[("state", state.as_str()), ("code", "code-2")]).send().await;
    // 回调服务在拿到第一次结果后即关闭；要么连不上，要么 409——两种都不许成功
    match second {
        Ok(resp) => assert_eq!(resp.status().as_u16(), 409),
        Err(_) => {}
    }
    let _ = wait_logged_in(&manager, &started.flow_id).await;
    assert_eq!(last_form(&server.requests)["code"], "code-1");
    assert_eq!(status_hits(&server.requests), 1, "the one-use code is exchanged exactly once");
}

// 用户在浏览器里拒绝授权：流程以 denied 结束、不登录、不请求 token 端点
#[tokio::test]
async fn CodexOauth_Denied_007() {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_token_server(Box::new(|_, _| (200, token_ok("refresh-1", 3600)))).await;
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
        .await
        .unwrap();
    let authorize = reqwest::Url::parse(&started.authorization_url).unwrap();
    let state = authorize.query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
    let resp = http_client()
        .get(format!("http://127.0.0.1:{port}/auth/callback"))
        .query(&[("state", state.as_str()), ("error", "access_denied")])
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    resp.bytes().await.unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    let code = loop {
        match manager.poll_flow(&started.flow_id).await {
            Err(e) => break e.code.to_string(),
            Ok(_) => {
                assert!(Instant::now() < deadline, "denied flow did not finish");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    };
    assert_eq!(code, "codex_oauth.denied");
    assert!(!manager.public_status().logged_in);
    assert!(manager.public_status().flow.is_none());
    assert_eq!(status_hits(&server.requests), 0);
    free_port_eventually(port).await;
}

// 取消：回调端口立即释放，迟到的回调连不上；轮询得到 flow_not_found
#[tokio::test]
async fn CodexOauth_Cancel_008() {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_token_server(Box::new(|_, _| (200, token_ok("refresh-1", 3600)))).await;
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
        .await
        .unwrap();
    assert!(manager.cancel_flow(&started.flow_id).await);
    assert!(!manager.cancel_flow(&started.flow_id).await, "second cancel is a no-op");
    free_port_eventually(port).await;
    let late = http_client().get(format!("http://127.0.0.1:{port}/auth/callback")).send().await;
    assert!(late.is_err(), "late callback must not reach anything");
    assert_eq!(
        manager.poll_flow(&started.flow_id).await.expect_err("gone").code,
        "codex_oauth.flow_not_found"
    );
    assert!(!manager.public_status().logged_in);
}

// token 响应缺 refresh_token / id_token / 账号标识 / 稳定用户身份：不保存、报 token_invalid
#[tokio::test]
async fn CodexOauth_InvalidTokens_009() {
    let base = token_ok("refresh-1", 3600);
    let mut no_refresh = base.clone();
    no_refresh.as_object_mut().unwrap().remove("refresh_token");
    let mut no_id = base.clone();
    no_id.as_object_mut().unwrap().remove("id_token");
    let mut no_workspace = base.clone();
    no_workspace["id_token"] = json!(jwt(json!({ "sub": "user-1", "email": "me@example.com" })));
    let mut no_sub = base.clone();
    no_sub["id_token"] = json!(jwt(json!({ "email": "me@example.com", "https://api.openai.com/auth": { "chatgpt_account_id": "ws-1" } })));

    for (name, body) in [
        ("missing refresh_token", no_refresh),
        ("missing id_token", no_id),
        ("missing workspace id", no_workspace),
        ("missing subject", no_sub),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let server = spawn_token_server(Box::new(move |_, _| (200, body.clone()))).await;
        let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
        let port = fresh_port();
        let started = manager
            .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
            .await
            .unwrap();
        let authorize = reqwest::Url::parse(&started.authorization_url).unwrap();
        let state = authorize.query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
        let resp = http_client()
            .get(format!("http://127.0.0.1:{port}/auth/callback"))
            .query(&[("state", state.as_str()), ("code", "c")])
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        resp.bytes().await.unwrap();

        let deadline = Instant::now() + Duration::from_secs(5);
        let code = loop {
            match manager.poll_flow(&started.flow_id).await {
                Err(e) => break e.code.to_string(),
                Ok(_) => {
                    assert!(Instant::now() < deadline, "{name}: flow did not finish");
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            }
        };
        assert_eq!(code, "codex_oauth.token_invalid", "{name}");
        assert!(!manager.public_status().logged_in, "{name}");
        assert!(!manager.store_path().exists(), "{name}: nothing is persisted");
        free_port_eventually(port).await;
    }
}

// 超时：到期后没人轮询也要收尾——流程失效、端口释放
#[tokio::test]
async fn CodexOauth_Expired_010() {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_token_server(Box::new(|_, _| (200, token_ok("refresh-1", 3600)))).await;
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_millis(200))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(
        manager.poll_flow(&started.flow_id).await.expect_err("expired").code,
        "codex_oauth.flow_expired"
    );
    assert!(manager.public_status().flow.is_none());
    free_port_eventually(port).await;
}

// ---------- access token 刷新 ----------

/// 先登录一次（登录响应的 `expires_in` 可控），返回 (临时目录, manager, token 请求记录, token 端点地址)。
/// 第 0 个请求（登录）固定成功；之后的请求交给 `responder`
async fn logged_in(expires_in: i64, mut responder: Responder) -> (tempfile::TempDir, CodexOAuthManager, Arc<Mutex<Vec<Form>>>, String) {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_token_server(Box::new(move |n, form| {
        if n == 0 {
            (200, token_ok("refresh-rot-0", expires_in))
        } else {
            responder(n, form)
        }
    }))
    .await;
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
        .await
        .unwrap();
    let authorize = reqwest::Url::parse(&started.authorization_url).unwrap();
    let state = authorize.query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
    let resp = http_client()
        .get(format!("http://127.0.0.1:{port}/auth/callback"))
        .query(&[("state", state.as_str()), ("code", "c")])
        .send()
        .await
        .unwrap();
    resp.bytes().await.unwrap();
    wait_logged_in(&manager, &started.flow_id).await;
    free_port_eventually(port).await;
    let url = server.url.clone();
    (dir, manager, server.requests, url)
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

// 距过期不足 60 秒才刷新；刷新表单字段正确；刷新令牌轮转后落盘；仍有效的 token 不重复请求
#[tokio::test]
async fn CodexOauth_Refresh_011() {
    let (dir, manager, requests, _token_url) = logged_in(120, Box::new(|n, _| (200, token_ok(&format!("refresh-rot-{n}"), 3600)))).await;
    let logged_at = now_ms();

    // 还有 ~59 秒过期（< 60 秒缓冲）→ 刷新
    let ctx = manager.access_context_at(logged_at + 61_000).await.unwrap();
    assert_eq!(ctx.account_id, "ws-111", "the ChatGPT workspace id travels with the token");
    assert_eq!(status_hits(&requests), 2);
    let form = last_form(&requests);
    assert_eq!(form["grant_type"], "refresh_token");
    assert_eq!(form["refresh_token"], "refresh-rot-0", "the latest rotated refresh token is used");
    assert_eq!(form["client_id"], "app_EMoamEEZ73f0CkXaXp7hrann");
    assert_eq!(form["scope"], "openid profile email");

    // 轮转后的刷新令牌已落盘
    let raw = std::fs::read_to_string(manager.store_path()).unwrap();
    let stored: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(stored["refreshToken"], json!("refresh-rot-1"));

    // 新 token 刚拿到（3600 秒有效）：之后同一时刻与 100 秒后都不再请求
    let again = manager.access_context_at(logged_at + 61_000).await.unwrap();
    assert_eq!(again.access_token, ctx.access_token);
    let _ = manager.access_context_at(logged_at + 161_000).await.unwrap();
    assert_eq!(status_hits(&requests), 2, "a still-valid token is reused without a request");
    drop(dir);
}

// 并发取 token 只触发一次刷新（单飞）
#[tokio::test]
async fn CodexOauth_RefreshSingleflight_012() {
    let (dir, manager, requests, _token_url) = logged_in(120, Box::new(|n, form| {
        if form["grant_type"] == "refresh_token" {
            std::thread::sleep(Duration::from_millis(200));
        }
        (200, token_ok(&format!("refresh-rot-{n}"), 3600))
    }))
    .await;
    let logged_at = now_ms();
    let (a, b) = tokio::join!(
        manager.access_context_at(logged_at + 61_000),
        manager.access_context_at(logged_at + 61_000)
    );
    assert_eq!(a.unwrap().access_token, b.unwrap().access_token);
    assert_eq!(status_hits(&requests), 2, "login + exactly one refresh");
    drop(dir);
}

// 历史 bug（2026-12，用户「退出登录 / 取消登录无反应」）：刷新 token 时持状态锁跨网络
// （单飞，防 refresh token 轮转被判重用）。代理不通时一轮刷新要卡十几秒，这期间取消登录、
// 退出登录全部排队——Provider 页同时还在自动查额度（也会触发刷新），看起来就是点了没反应。
// 现在：网络刷新只在「刷新锁」里，状态锁只在读写时短暂持有；刷新卡住时取消立刻返回。
// 必须多线程运行时：单线程下桩里的同步 sleep 会把测试任务自己冻住，刷新结束时才轮到取消，
// 测试就永远量不到排队（首版正是这样假绿）
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn CodexOauth_CancelNotBlockedBySlowRefresh_020() {
    let (dir, manager, _requests, _token_url) = logged_in(120, Box::new(move |_, form| {
        if form["grant_type"] == "refresh_token" {
            std::thread::sleep(Duration::from_millis(1500));
        }
        (200, token_ok("refresh-slow", 3600))
    }))
    .await;
    let port = fresh_port();
    let started = manager.start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60)).await.unwrap();

    // 一个调用方触发刷新（时间拨过缓冲 → 必刷），它会卡 1.5 秒
    let logged_at = now_ms();
    let refresher = {
        let manager = manager.clone();
        tokio::spawn(async move { manager.access_context_at(logged_at + 61_000).await })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;

    // 刷新卡住期间取消登录：不该等刷新结束
    let cancel_at = Instant::now();
    let cancelled = manager.cancel_flow(&started.flow_id).await;
    assert!(cancelled, "the flow is still there to cancel");
    assert!(cancel_at.elapsed() < Duration::from_millis(500), "cancel must not queue behind a slow refresh (took {:?})", cancel_at.elapsed());
    assert!(manager.public_status().flow.is_none());

    refresher.await.unwrap().unwrap();
    // 回调服务器随流程任务一起被 abort；给运行时一点时间把监听关掉
    let deadline = Instant::now() + Duration::from_secs(3);
    while !port_is_free(port).await {
        assert!(Instant::now() < deadline, "the callback port is not released after cancel");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    drop(dir);
}

// 拆锁后的契约：刷新在途时退出登录要立刻生效，且在途刷新回来后**不能把令牌写回去**
// （否则退出登录「看似成功、过几秒又复活」，上游还多轮转了一次刷新令牌）。
// 期望来自用户意图：退出登录是终态，晚到的网络结果不得覆盖
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn CodexOauth_LogoutDuringRefreshStaysLoggedOut_021() {
    let (dir, manager, requests, _token_url) = logged_in(120, Box::new(|_, form| {
        if form["grant_type"] == "refresh_token" {
            std::thread::sleep(Duration::from_millis(1500));
        }
        (200, token_ok("refresh-late", 3600))
    }))
    .await;
    let account_id = manager.public_status().account_id.clone().expect("local account id");

    let logged_at = now_ms();
    let refresher = {
        let manager = manager.clone();
        tokio::spawn(async move { manager.access_context_at(logged_at + 61_000).await })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(requests.lock().unwrap().len(), 2, "the slow refresh is in flight");

    let logout_at = Instant::now();
    manager.logout().await.expect("logout");
    assert!(logout_at.elapsed() < Duration::from_millis(500), "logout must not queue behind a slow refresh (took {:?})", logout_at.elapsed());
    assert!(!manager.public_status().logged_in);

    // 等在途刷新返回：它拿到了新令牌，但登录不得复活
    let late = refresher.await.unwrap().expect_err("the caller must not get a token for an account that signed out");
    assert_eq!(late.code, "codex_oauth.not_logged_in");
    let status = manager.public_status();
    assert!(!status.logged_in, "a late refresh result must not bring the account back");
    assert!(status.email.is_none());
    let raw = std::fs::read_to_string(manager.store_path()).unwrap();
    let stored: Value = serde_json::from_str(&raw).unwrap();
    assert!(stored.get("refreshToken").is_none(), "the rotated refresh token must not be written back");
    assert_eq!(stored["accountId"], json!(account_id), "the local account id survives logout");
    drop(dir);
}
// 保留登录，稍后能恢复
#[tokio::test]
async fn CodexOauth_RefreshPermanent_013() {
    let permanent: Vec<(u16, Value)> = vec![
        (401, json!({ "error": "invalid_token" })),
        (400, json!({ "error": "invalid_grant" })),
        (400, json!({ "error": { "code": "refresh_token_reused" } })),
        (400, json!({ "code": "refresh_token_invalidated" })),
    ];
    for (status, body) in permanent {
        let expected_body = body.clone();
        let (dir, manager, requests, _token_url) = logged_in(120, Box::new(move |_, _| (status, body.clone()))).await;
        let logged_at = now_ms();
        let err = manager.access_context_at(logged_at + 61_000).await.expect_err("permanent");
        assert_eq!(err.code, "codex_oauth.refresh_token_rejected", "HTTP {status}");
        let public = manager.public_status();
        assert!(public.needs_relogin, "HTTP {status} {expected_body}");
        assert!(public.logged_in, "the account stays listed until the user re-logs in");
        assert_eq!(status_hits(&requests), 2);
        drop(dir);
    }

    for (status, body) in [(429, json!({ "error": "slow_down" })), (503, json!({ "error": "unavailable" }))] {
        let (dir, manager, requests, _token_url) = logged_in(120, Box::new(move |n, form| {
            if form["grant_type"] == "refresh_token" && n == 1 {
                (status, body.clone())
            } else {
                (200, token_ok(&format!("refresh-rot-{n}"), 3600))
            }
        }))
        .await;
        let logged_at = now_ms();
        let err = manager.access_context_at(logged_at + 61_000).await.expect_err("transient");
        assert_eq!(err.code, "codex_oauth.network_error", "HTTP {status}");
        assert!(!manager.public_status().needs_relogin, "HTTP {status} is transient");
        assert!(manager.public_status().logged_in);
        assert!(
            std::fs::read_to_string(manager.store_path()).unwrap().contains("refresh-rot-0"),
            "the refresh token is kept through a transient failure"
        );
        // 端点恢复后同一个刷新令牌能继续用
        let ctx = manager.access_context_at(logged_at + 61_000).await.unwrap();
        assert!(!ctx.access_token.is_empty());
        assert_eq!(last_form(&requests)["refresh_token"], "refresh-rot-0");
        drop(dir);
    }

    // token 端点连不上：同样是瞬时错误
    let dir = tempfile::tempdir().unwrap();
    let dead = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = dead.local_addr().unwrap().port();
    drop(dead);
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&format!("http://127.0.0.1:{dead_port}/oauth/token")));
    let err = manager.access_context_at(now_ms()).await.expect_err("not logged in");
    assert_eq!(err.code, "codex_oauth.not_logged_in");
}

// 退出登录：清掉令牌但保留本地账号 UUID（重新登录不换 ID）；未登录时取 token 报 not_logged_in
#[tokio::test]
async fn CodexOauth_Logout_014() {
    let (dir, manager, requests, _token_url) = logged_in(3600, Box::new(|n, _| (200, token_ok(&format!("refresh-{n}"), 3600)))).await;
    let first = manager.public_status();
    let account_id = first.account_id.clone().expect("local account id");
    let _ = manager.access_context_at(now_ms()).await.unwrap();

    manager.logout().await.unwrap();
    let status = manager.public_status();
    assert!(!status.logged_in);
    assert!(status.email.is_none());
    assert_eq!(
        manager.access_context_at(now_ms()).await.expect_err("logged out").code,
        "codex_oauth.not_logged_in"
    );
    let raw = std::fs::read_to_string(manager.store_path()).unwrap();
    let stored: Value = serde_json::from_str(&raw).unwrap();
    assert!(stored.get("refreshToken").is_none(), "tokens are removed");
    assert_eq!(stored["accountId"], json!(account_id), "the local account id survives logout");

    // 重新登录：同一个本地账号 ID
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
        .await
        .unwrap();
    let authorize = reqwest::Url::parse(&started.authorization_url).unwrap();
    let state = authorize.query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
    let resp = http_client()
        .get(format!("http://127.0.0.1:{port}/auth/callback"))
        .query(&[("state", state.as_str()), ("code", "c2")])
        .send()
        .await
        .unwrap();
    resp.bytes().await.unwrap();
    let status = wait_logged_in(&manager, &started.flow_id).await;
    assert_eq!(status.account_id.as_deref(), Some(account_id.as_str()));
    assert_eq!(status_hits(&requests), 2, "first login + re-login (the valid token before logout needed no refresh)");
    drop(dir);
}

// Broker 重启：从磁盘恢复登录；access token 只在内存，重启后第一次使用要重新刷新
#[tokio::test]
async fn CodexOauth_Reload_015() {
    let (dir, manager, requests, token_url) = logged_in(3600, Box::new(|n, _| (200, token_ok(&format!("refresh-{n}"), 3600)))).await;
    let before = manager.public_status();
    drop(manager);
    // 新实例、同一个配置目录：模拟 Broker 重启
    let reopened = CodexOAuthManager::load(dir.path(), endpoints(&token_url));
    let after = reopened.public_status();
    assert!(after.logged_in);
    assert_eq!(after.email, before.email);
    assert_eq!(after.account_id, before.account_id);
    let ctx = reopened.access_context_at(now_ms()).await.unwrap();
    assert!(!ctx.access_token.is_empty());
    assert_eq!(status_hits(&requests), 2, "the in-memory access token is refetched after a restart");
    drop(dir);
}

// 令牌与授权码不进公开状态，也不进错误详情（换 token 失败时上游响应体可能带敏感串）
#[tokio::test]
async fn CodexOauth_SecretsNeverLeak_016() {
    let (dir, manager, requests, _token_url) = logged_in(3600, Box::new(|n, _| {
        if n == 0 {
            (200, token_ok("refresh-0", 3600))
        } else {
            (400, json!({ "error": "invalid_grant", "debug": "LEAK-ME-refresh-0" }))
        }
    }))
    .await;
    let logged_at = now_ms();
    let err = manager.access_context_at(logged_at + 3661_000).await.expect_err("rejected");
    assert!(!err.detail.contains("LEAK-ME"), "error detail must not echo upstream bodies: {}", err.detail);
    let public = serde_json::to_string(&manager.public_status()).unwrap();
    assert!(!public.contains("LEAK-ME") && !public.contains("refresh-0"));
    assert_eq!(status_hits(&requests), 2);
    drop(dir);
}

// ---------- 授权码换 token：网络不通时不作废流程 ----------

/// 在 token 服务器前面放一个「时好时坏」的转发桩：前 `drop_connections` 个连接一建连就断开
/// （= 代理没通 / 网络不通，建连类失败），之后的连接原样转发到真 token 服务器
async fn spawn_flaky_token_proxy(target_port: u16, drop_connections: usize) -> (String, Arc<AtomicUsize>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let accepted = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&accepted);
    tokio::spawn(async move {
        loop {
            let Ok((mut client, _)) = listener.accept().await else { break };
            let n = counter.fetch_add(1, Ordering::SeqCst);
            if n < drop_connections {
                drop(client);
                continue;
            }
            tokio::spawn(async move {
                let Ok(mut upstream) = tokio::net::TcpStream::connect(("127.0.0.1", target_port)).await else { return };
                let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
            });
        }
    });
    (format!("http://127.0.0.1:{port}/oauth/token"), accepted)
}

// 历史 bug（2026-12，用户在浏览器确认授权后 CC-Box「没反应」）：浏览器回调成功拿到了授权码，
// 但换 token 那一步网络不通（Broker 启动时代理关着，见 Net_ProxyClient_FollowsSystemProxyAfterItTurnsOn_013）。
// 原实现一失败就作废流程——授权码只能用一次，用户白确认一遍，还得重来。
// 现在：网络不通时保留流程并自动重试，网络恢复后登录直接完成；重试期间公开状态的阶段是 `exchanging`
#[tokio::test]
async fn CodexOauth_ExchangeRetriesWhileNetworkIsDown_018() {
    let server = spawn_token_server(Box::new(|_, _| (200, token_ok("refresh-1", 3600)))).await;
    let target_port: u16 = server.url.split(':').nth(2).unwrap().split('/').next().unwrap().parse().unwrap();
    // 前两次连接断开，第三次通
    let (token_url, accepted) = spawn_flaky_token_proxy(target_port, 2).await;
    let dir = tempfile::tempdir().unwrap();
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&token_url));
    let port = fresh_port();
    let started = manager
        .start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60))
        .await
        .unwrap();
    let state = reqwest::Url::parse(&started.authorization_url).unwrap().query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
    let resp = http_client().get(format!("http://127.0.0.1:{port}/auth/callback")).query(&[("state", state.as_str()), ("code", "the-auth-code")]).send().await.unwrap();
    assert_eq!(resp.status().as_u16(), 200);

    // 回调之后流程还在：阶段是「换 token」，不是「等授权」——前端据此显示「正在连接 OpenAI」
    let mut saw_exchanging = false;
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        match manager.poll_flow(&started.flow_id).await {
            Ok(status) if status.logged_in => break status,
            Ok(status) => {
                if status.flow.as_ref().is_some_and(|f| f.phase == oauth::FlowPhase::Exchanging) {
                    saw_exchanging = true;
                }
            }
            Err(e) => panic!("the flow must not be abandoned on a network error: {}", e.code),
        }
        assert!(Instant::now() < deadline, "login did not complete after the network recovered");
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert!(saw_exchanging, "the public status exposes the exchanging phase while retrying");
    assert!(status.email.as_deref().is_some(), "the authorization code from the first callback is reused, no second browser trip");
    assert_eq!(status_hits(&server.requests), 1, "exactly one request reaches the token endpoint");
    assert!(accepted.load(Ordering::SeqCst) >= 3, "the dropped connections were retried");
    free_port_eventually(port).await;
}

// 上游明确拒绝（HTTP 4xx，如授权码无效）不是网络问题：重试没有意义，流程立刻按失败收尾
#[tokio::test]
async fn CodexOauth_ExchangeRejectedDoesNotRetry_019() {
    let server = spawn_token_server(Box::new(|_, _| (400, json!({ "error": "invalid_grant" })))).await;
    let dir = tempfile::tempdir().unwrap();
    let manager = CodexOAuthManager::load(dir.path(), endpoints(&server.url));
    let port = fresh_port();
    let started = manager.start_browser_flow_at(CODEX_OAUTH_RISK_VERSION, port, Duration::from_secs(60)).await.unwrap();
    let state = reqwest::Url::parse(&started.authorization_url).unwrap().query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
    http_client().get(format!("http://127.0.0.1:{port}/auth/callback")).query(&[("state", state.as_str()), ("code", "bad-code")]).send().await.unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    let error = loop {
        if let Err(e) = manager.poll_flow(&started.flow_id).await {
            break e;
        }
        assert!(Instant::now() < deadline, "a rejected code must finish the flow promptly");
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(error.code, oauth::codes::TOKEN_EXCHANGE_FAILED);
    assert_eq!(status_hits(&server.requests), 1, "a rejected exchange is not retried");
    assert!(!manager.public_status().logged_in);
    free_port_eventually(port).await;
}

// Unix：令牌文件 0600
#[cfg(unix)]
#[tokio::test]
async fn CodexOauth_StorePermissions_017() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, manager, _, _token_url) = logged_in(3600, Box::new(|n, _| (200, token_ok(&format!("refresh-{n}"), 3600)))).await;
    let mode = std::fs::metadata(manager.store_path()).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    drop(dir);
}
