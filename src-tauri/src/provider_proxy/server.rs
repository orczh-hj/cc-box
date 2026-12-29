//! loopback 代理服务端：只暴露 `POST /p/<route_id>/v1/messages`（含 `/v1/messages` 下的子路径）。
//!
//! 请求必须同时带对 route 与能力令牌（`x-api-key` 或 `Authorization: Bearer`），
//! 命中后按该路由绑定的激活快照转发；不提供任何别的地址 / 方法 / 任意 URL 转发。

use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{header, HeaderMap, Uri},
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
        // Claude Code 2.1.352 起在自定义证书/TLS 下把部分模型请求发到 `/v1/messages/` 下的子路径，
        // 2027-01-05 起扩大到所有经代理/自定义 CA 的付费订阅；官方反代指引是按 `/v1/messages` 前缀
        // 匹配。子路径请求一律仍按 messages 端点处理（鉴权、body 校验、转发逻辑完全相同）。
        // axum 0.7 的通配段不匹配空尾段，尾斜杠形态需单列一条。
        .route("/p/:route_id/v1/messages/", post(messages))
        .route("/p/:route_id/v1/messages/*rest", post(messages))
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

async fn messages(State(core): State<Arc<ProxyCore>>, uri: Uri, headers: HeaderMap, body: Bytes) -> Response {
    // 路径形如 /p/<route_id>/v1/messages[/<subpath>]。不用 Path 提取：通配路由下有两个捕获段，
    // Path<String> 会因参数个数不符直接 500；手动取 `/p/` 后的第一段
    let Some(route_id) = uri
        .path()
        .strip_prefix("/p/")
        .and_then(|rest| rest.split('/').next())
        .filter(|id| !id.is_empty())
        .map(str::to_string)
    else {
        return anthropic_error_response(axum::http::StatusCode::NOT_FOUND, "CC-Box provider proxy only implements POST /p/<route>/v1/messages[/<subpath>].");
    };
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
        "CC-Box provider proxy only implements POST /p/<route>/v1/messages[/<subpath>].",
    )
}
