//! Provider 探测：拉上游模型列表、测连接。
//!
//! 需要代理的协议，测连接走与真实请求完全相同的 `forward`（同一个转换、同一套错误处理）；
//! anthropic 协议直连。ChatGPT 订阅（Codex）的身份只在 Broker 里，探测由 Broker 代为执行。

use std::time::{Duration, Instant};

use axum::body::to_bytes;
use axum::http::StatusCode;
use serde_json::{json, Value};

use super::forward::{read_capped, UpstreamClients};
use super::routes::ActivationSnapshot;
use crate::codex_oauth::CodexOAuthManager;
use crate::provider_protocol::{
    auth_headers, generation_url, models_url, parse_model_list, AuthStyle, ProviderError,
    ResolvedProvider,
};

const PROBE_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_MODELS_BODY_BYTES: usize = 4 * 1024 * 1024;
/// 测连接只需要读到首个事件：整体封顶，防止把一个长回答读回来
const MAX_PROBE_STREAM_BYTES: usize = 256 * 1024;

pub mod codes {
    pub const OK: &str = "ok";
    pub const API_KEY_MISSING: &str = "provider.api_key_missing";
    pub const UPSTREAM_HTTP_ERROR: &str = "upstream.http_error";
    pub const UPSTREAM_UNREACHABLE: &str = "upstream.unreachable";
    pub const UPSTREAM_EMPTY_RESPONSE: &str = "upstream.empty_response";
    pub const UPSTREAM_ERROR_EVENT: &str = "upstream.error_event";
    pub const NOT_LOGGED_IN: &str = "codex_oauth.not_logged_in";
}

/// 测连接结果：`code` 是稳定错误码（前端按 locale 渲染），`detail` 给人看的补充
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeOutcome {
    pub success: bool,
    pub code: String,
    pub detail: Option<String>,
    pub latency_ms: Option<u64>,
}

/// ChatGPT 订阅的 access token + 工作区（未登录 → `codex_oauth.not_logged_in`）
async fn codex_access(codex: Option<&CodexOAuthManager>) -> Result<(String, String), ProviderError> {
    match codex {
        Some(codex) => codex
            .access_context()
            .await
            .map(|context| (context.access_token, context.account_id))
            .map_err(|e| ProviderError::new(e.code, e.detail)),
        None => Err(ProviderError::new(codes::NOT_LOGGED_IN, "no ChatGPT account is linked")),
    }
}

fn transport_error(e: &reqwest::Error) -> ProviderError {
    ProviderError::new(
        codes::UPSTREAM_UNREACHABLE,
        if e.is_timeout() { "timed out" } else { "connection failed" },
    )
}

/// 拉上游模型列表（按协议请求各自的端点；Codex 打 ChatGPT Codex 后端）
pub async fn fetch_models(
    clients: &UpstreamClients,
    resolved: &ResolvedProvider,
    codex: Option<&CodexOAuthManager>,
) -> Result<Vec<String>, ProviderError> {
    let mut url = models_url(resolved)?;
    let access = if resolved.auth == AuthStyle::CodexOAuth {
        Some(codex_access(codex).await?)
    } else {
        if resolved.api_key.trim().is_empty() {
            return Err(ProviderError::new(codes::API_KEY_MISSING, "no API key configured"));
        }
        None
    };
    let headers = auth_headers(resolved, access.as_ref().map(|(t, a)| (t.as_str(), a.as_str())))?;
    url = clients.codex_target(&url).into_owned();

    let response = clients
        .send(&url, |client| {
            let mut request = client.get(&url).timeout(PROBE_TIMEOUT);
            for (name, value) in &headers {
                request = request.header(*name, value);
            }
            request
        })
        .await
        .map_err(|e| transport_error(&e))?;
    let status = response.status();
    if !status.is_success() {
        return Err(ProviderError::new(codes::UPSTREAM_HTTP_ERROR, format!("HTTP {status}")));
    }
    let body = read_capped(response, MAX_MODELS_BODY_BYTES)
        .await
        .map_err(|e| transport_error(&e))?
        .ok_or_else(|| ProviderError::new(codes::UPSTREAM_HTTP_ERROR, "model list too large"))?;
    let value: Value = serde_json::from_slice(&body)
        .map_err(|_| ProviderError::new(codes::UPSTREAM_EMPTY_RESPONSE, "model list is not JSON"))?;
    let models = parse_model_list(&value);
    if models.is_empty() {
        return Err(ProviderError::new(codes::UPSTREAM_EMPTY_RESPONSE, "the model list is empty"));
    }
    Ok(models)
}

/// 从代理返回的错误信息里取回稳定错误码：转发层的提示以 `[code]` 结尾，
/// 流内 error 事件的 message 是 `code: detail`
fn split_code(message: &str) -> (String, Option<String>) {
    if let Some(open) = message.rfind('[') {
        if message.ends_with(']') {
            let code = message[open + 1..message.len() - 1].trim().to_string();
            if code.contains('.') && !code.contains(' ') {
                return (code, Some(message[..open].trim().to_string()));
            }
        }
    }
    match message.split_once(": ") {
        Some((code, rest)) if code.contains('.') && !code.contains(' ') => (code.to_string(), Some(rest.to_string())),
        _ => (String::new(), Some(message.to_string())),
    }
}

/// 测连接：代理协议走真实转发路径，anthropic 直连；发一条最小的流式请求，收到 `message_start` 即成功
pub async fn test_connection(
    clients: &UpstreamClients,
    snapshot: &ActivationSnapshot,
    codex: Option<&CodexOAuthManager>,
) -> ProbeOutcome {
    let start = Instant::now();
    let latency = || Some(start.elapsed().as_millis() as u64);
    let resolved = &snapshot.resolved;
    if resolved.model.is_empty() {
        return ProbeOutcome {
            success: false,
            code: "provider.model_missing".to_string(),
            detail: Some("no default model configured".to_string()),
            latency_ms: None,
        };
    }

    if !resolved.protocol.needs_proxy() {
        return anthropic_direct(clients, resolved, latency).await;
    }

    let body = json!({
        "model": resolved.model,
        "max_tokens": 16,
        "stream": true,
        "messages": [ { "role": "user", "content": "Hi" } ]
    });
    let response = super::forward::forward(clients, snapshot, codex, body, Some("text/event-stream")).await;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), MAX_PROBE_STREAM_BYTES).await.unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);

    let failed = |code: String, detail: Option<String>| ProbeOutcome {
        success: false,
        code,
        detail,
        latency_ms: latency(),
    };

    if status != StatusCode::OK {
        // HTTP 错误体是 Anthropic 形状的 JSON
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            let message = value.pointer("/error/message").and_then(Value::as_str).unwrap_or("").to_string();
            let (code, detail) = split_code(&message);
            return failed(if code.is_empty() { codes::UPSTREAM_HTTP_ERROR.to_string() } else { code }, detail);
        }
        return failed(codes::UPSTREAM_HTTP_ERROR.to_string(), Some(format!("HTTP {status}")));
    }
    if let Some(error) = error_event_message(&text) {
        let (code, detail) = split_code(&error);
        return failed(if code.is_empty() { codes::UPSTREAM_ERROR_EVENT.to_string() } else { code }, detail);
    }
    if text.contains("event: message_start") {
        return ProbeOutcome {
            success: true,
            code: codes::OK.to_string(),
            detail: None,
            latency_ms: latency(),
        };
    }
    failed(codes::UPSTREAM_EMPTY_RESPONSE.to_string(), None)
}

/// Anthropic SSE 文本里第一条 error 事件的 message
fn error_event_message(text: &str) -> Option<String> {
    text.split("\n\n").find(|block| block.contains("event: error")).and_then(|block| {
        block
            .lines()
            .find_map(|line| line.strip_prefix("data: "))
            .and_then(|data| serde_json::from_str::<Value>(data).ok())
            .and_then(|value| value.pointer("/error/message").and_then(Value::as_str).map(str::to_string))
    })
}

/// anthropic 协议直连：`POST {base}/v1/messages`，鉴权头按 Key 字段
async fn anthropic_direct(
    clients: &UpstreamClients,
    resolved: &ResolvedProvider,
    latency: impl Fn() -> Option<u64>,
) -> ProbeOutcome {
    if resolved.api_key.trim().is_empty() {
        return ProbeOutcome {
            success: false,
            code: codes::API_KEY_MISSING.to_string(),
            detail: None,
            latency_ms: None,
        };
    }
    let outcome = |success: bool, code: &str, detail: Option<String>, latency_ms: Option<u64>| ProbeOutcome {
        success,
        code: code.to_string(),
        detail,
        latency_ms,
    };
    let url = match generation_url(resolved, "", true) {
        Ok(url) => url,
        Err(e) => return outcome(false, e.code, Some(e.detail), None),
    };
    let headers = match auth_headers(resolved, None::<(&str, &str)>) {
        Ok(headers) => headers,
        Err(e) => return outcome(false, e.code, Some(e.detail), None),
    };
    let body = json!({
        "model": resolved.model,
        "max_tokens": 1,
        "stream": true,
        "messages": [ { "role": "user", "content": "Hi" } ]
    });
    let response = match clients
        .send(&url, |client| {
            let mut request = client
                .post(&url)
                .timeout(PROBE_TIMEOUT)
                .header("anthropic-version", "2023-06-01")
                .header("content-type", "application/json");
            for (name, value) in &headers {
                request = request.header(*name, value);
            }
            request.json(&body)
        })
        .await
    {
        Ok(response) => response,
        Err(e) => return outcome(false, codes::UPSTREAM_UNREACHABLE, Some(transport_error(&e).detail), latency()),
    };
    let status = response.status();
    let bytes = match read_capped(response, MAX_PROBE_STREAM_BYTES).await {
        Ok(Some(bytes)) => bytes,
        Ok(None) => Vec::new(),
        Err(e) => return outcome(false, codes::UPSTREAM_UNREACHABLE, Some(transport_error(&e).detail), latency()),
    };
    let text = String::from_utf8_lossy(&bytes);
    if !status.is_success() {
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|value| value.pointer("/error/message").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default();
        return outcome(
            false,
            codes::UPSTREAM_HTTP_ERROR,
            Some(format!("HTTP {status}: {}", message.chars().take(200).collect::<String>())),
            latency(),
        );
    }
    if text.contains("event:") || text.contains("data:") {
        outcome(true, codes::OK, None, latency())
    } else {
        outcome(false, codes::UPSTREAM_EMPTY_RESPONSE, None, latency())
    }
}
