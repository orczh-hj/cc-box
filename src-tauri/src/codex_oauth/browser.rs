//! 浏览器授权码登录的授权地址、回调校验与回调服务。
//!
//! 回调只认 `state` 严格匹配、且只消费一次；`code` 与 `error` 同时出现、参数重复都拒绝。
//! 流程参考 cc-switch v4.0.58 `codex_oauth_auth/browser.rs` 的校验规则，实现重写。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use axum::{
    extract::{RawQuery, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::get,
    Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use sha2::{Digest, Sha256};

use super::token::{OAuthEndpoints, CODEX_CLIENT_ID, REDIRECT_URI, SCOPE};

/// 回调结果：授权码，或「用户在授权页拒绝」
pub type ParsedCallback = Result<String, String>;

/// PKCE 的授权地址：verifier 只以 `BASE64URL(SHA256(verifier))` 出现
pub fn authorize_url(verifier: &str, state: &str, endpoints: &OAuthEndpoints) -> String {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = reqwest::Url::parse(&endpoints.authorize_url).expect("authorize url is a valid constant");
    url.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", CODEX_CLIENT_ID),
        ("redirect_uri", REDIRECT_URI),
        ("scope", SCOPE),
        ("code_challenge", challenge.as_str()),
        ("code_challenge_method", "S256"),
        ("state", state),
        ("id_token_add_organizations", "true"),
        ("codex_cli_simplified_flow", "true"),
        ("originator", "codex_cli_rs"),
    ]);
    url.into()
}

/// 校验回调 query。外层 Err 表示回调本身无效（state 缺失 / 不符 / 参数重复 /
/// code 与 error 并存 / code 为空），不消费正在进行的登录
pub fn parse_callback(query: &str, expected_state: &str) -> Result<ParsedCallback, ()> {
    let parsed = reqwest::Url::parse(&format!("http://localhost/?{query}")).map_err(|_| ())?;
    let mut values = HashMap::new();
    for (key, value) in parsed.query_pairs() {
        if values.insert(key.into_owned(), value.into_owned()).is_some() {
            return Err(());
        }
    }
    if values.get("state").map(String::as_str) != Some(expected_state) {
        return Err(());
    }
    match (values.get("code"), values.get("error")) {
        (Some(code), None) if !code.is_empty() => Ok(Ok(code.clone())),
        (None, Some(_)) => Ok(Err("authorization was denied in the browser".to_string())),
        _ => Err(()),
    }
}

#[derive(Clone)]
struct CallbackState {
    expected_state: String,
    result: tokio::sync::mpsc::UnboundedSender<ParsedCallback>,
    /// 只消费第一个有效回调
    consumed: Arc<AtomicBool>,
}

const NO_STORE: [(header::HeaderName, header::HeaderValue); 2] = [
    (header::CACHE_CONTROL, header::HeaderValue::from_static("no-store")),
    (header::REFERRER_POLICY, header::HeaderValue::from_static("no-referrer")),
];

// 回调页给用户看的文字：浏览器语言未知，中英各一行（`&str` 响应体默认 text/plain; charset=utf-8）
const MSG_INVALID: &str = "登录回调无效，请返回 CC-Box 重试。\nInvalid login callback. Return to CC-Box and try again.";
const MSG_CONSUMED: &str =
    "这次登录的回调已经接收过了。\nThis login callback has already been received.";
const MSG_RECEIVED: &str =
    "已收到授权，请返回 CC-Box 完成登录。\nAuthorization received. Return to CC-Box to finish signing in.";
const MSG_DENIED: &str =
    "授权已被拒绝，请返回 CC-Box 重试。\nAuthorization was denied. Return to CC-Box to try again.";

async fn callback(State(state): State<CallbackState>, RawQuery(query): RawQuery) -> impl IntoResponse {
    let parsed = match parse_callback(query.as_deref().unwrap_or_default(), &state.expected_state) {
        Ok(parsed) => parsed,
        Err(()) => return (StatusCode::BAD_REQUEST, NO_STORE, MSG_INVALID),
    };
    if state.consumed.swap(true, Ordering::SeqCst) {
        return (StatusCode::CONFLICT, NO_STORE, MSG_CONSUMED);
    }
    let success = parsed.is_ok();
    let _ = state.result.send(parsed);
    let body = if success { MSG_RECEIVED } else { MSG_DENIED };
    (StatusCode::OK, NO_STORE, body)
}

/// 回调服务：`GET /auth/callback`
pub fn callback_router(expected_state: String, result: tokio::sync::mpsc::UnboundedSender<ParsedCallback>) -> Router {
    Router::new()
        .route("/auth/callback", get(callback))
        .with_state(CallbackState {
            expected_state,
            result,
            consumed: Arc::new(AtomicBool::new(false)),
        })
}
