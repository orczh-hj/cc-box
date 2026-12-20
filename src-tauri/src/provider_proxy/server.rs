//! loopback 代理服务端：只暴露 `POST /p/<route_id>/v1/messages`。
//!
//! 请求必须同时带对 route 与能力令牌（`x-api-key` 或 `Authorization: Bearer`），
//! 命中后按该路由绑定的激活快照转发；不提供任何别的地址 / 方法 / 任意 URL 转发。

use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{header, HeaderMap},
    response::Response,
    routing::post,
    Router,
};
use parking_lot::Mutex as SyncMutex;
use serde_json::Value;

use super::forward::{anthropic_error_response, forward, UpstreamClients};
use super::routes::{RouteLookup, RouteTable};
use crate::codex_oauth::CodexOAuthManager;

/// 服务端任务与控制接口共享的状态
pub struct ProxyCore {
    pub(crate) routes: SyncMutex<RouteTable>,
    pub(crate) clients: UpstreamClients,
    pub(crate) codex: Option<Arc<CodexOAuthManager>>,
}

pub fn router(core: Arc<ProxyCore>, max_body: usize) -> Router {
    Router::new()
        .route("/p/:route_id/v1/messages", post(messages))
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(max_body))
        .with_state(core)
}

/// 能力令牌：Claude Code 按 `ANTHROPIC_AUTH_TOKEN` 发 `Authorization: Bearer`，也兼容 `x-api-key`
fn bearer_or_api_key(headers: &HeaderMap) -> Option<String> {
    if let Some(value) = headers.get("x-api-key").and_then(|v| v.to_str().ok()) {
        if !value.trim().is_empty() {
            return Some(value.trim().to_string());
        }
    }
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(str::to_string)
}

async fn messages(State(core): State<Arc<ProxyCore>>, Path(route_id): Path<String>, headers: HeaderMap, body: Bytes) -> Response {
    // 锁只在查表时持有，返回的快照是 Arc，转发阶段不占锁
    let lookup = bearer_or_api_key(&headers)
        .map(|token| core.routes.lock().resolve(&route_id, &token))
        .unwrap_or(RouteLookup::Unknown);
    let snapshot = match lookup {
        RouteLookup::Live(snapshot) => snapshot,
        RouteLookup::Stale => {
            return anthropic_error_response(
                axum::http::StatusCode::BAD_REQUEST,
                "This provider's configuration changed while CC-Box was not running. Activate it again in CC-Box. [provider.route_stale]",
            );
        }
        RouteLookup::Unknown => {
            return anthropic_error_response(
                axum::http::StatusCode::UNAUTHORIZED,
                "Invalid CC-Box proxy route or token. [provider.proxy_auth_failed]",
            );
        }
    };
    let body: Value = match serde_json::from_slice::<Value>(&body) {
        Ok(value) if value.is_object() => value,
        _ => {
            return anthropic_error_response(
                axum::http::StatusCode::BAD_REQUEST,
                "Request body must be a JSON object. [provider.proxy_invalid_body]",
            );
        }
    };
    let accept = headers.get(header::ACCEPT).and_then(|value| value.to_str().ok());
    forward(&core.clients, &snapshot, core.codex.as_deref(), body, accept).await
}

async fn not_found() -> Response {
    anthropic_error_response(
        axum::http::StatusCode::NOT_FOUND,
        "CC-Box provider proxy only implements POST /p/<route>/v1/messages.",
    )
}
