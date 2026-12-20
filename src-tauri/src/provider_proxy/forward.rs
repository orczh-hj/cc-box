//! 上游请求与流桥接：按协议把 Anthropic Messages 请求转成上游请求，再把上游响应转回 Anthropic SSE。
//!
//! 一个函数 `forward` 走完全程；所有错误都以 Anthropic 的 `{"type":"error",…}` 形状返回给客户端，
//! 信息里不回显上游 Key、access token 与上游地址。

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;
use serde_json::{json, Value};

use super::routes::ActivationSnapshot;
use super::transform::{
    aggregate_message_events, anthropic_to_responses, chat_request, gemini_request, bridge_to_stream, ChatStreamBridge,
    GeminiStreamBridge, ResponsesOptions, ResponsesStreamBridge, StreamBridge,
};
use crate::codex_oauth::CodexOAuthManager;
use crate::provider_protocol::{auth_headers, generation_url, AuthStyle, ProviderError, ProviderProtocol, ResolvedProvider};

/// 经系统代理那条路的建连上限。被墙的地址在系统代理没生效时（客户端是启动时按当时设置建的）
/// 会卡到这个上限才触发「重建客户端再试」，所以不宜太长；代理本机建连很快，10 秒足够
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(1800);
/// 直连的建连上限：公网地址先试直连，被墙的地址在这个时间内连不上就改走系统代理
const DIRECT_CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
/// 上游错误体最多读这么多（只取错误信息）
const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;
/// 上游无视 stream 返回完整 JSON 时的体积上限
const MAX_JSON_BODY_BYTES: usize = 64 * 1024 * 1024;
/// 错误信息里最多保留的上游文字
const MAX_MESSAGE_CHARS: usize = 500;

pub mod codes {
    pub const UPSTREAM_HTTP_ERROR: &str = "upstream.http_error";
    pub const UPSTREAM_UNREACHABLE: &str = "upstream.unreachable";
    pub const UPSTREAM_BODY_TOO_LARGE: &str = "upstream.body_too_large";
}

/// 一个上游主机走哪条路出去
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Route {
    /// 不经任何代理直连
    Direct,
    /// 经系统代理（系统设置或 `HTTPS_PROXY` 一类环境变量）
    Proxy,
}

/// 每个上游主机上次走得通的那条路，落在配置目录里跨重启保留。
/// 背景：开了系统代理的国内机器上，代理常把国内端点（智谱、DeepSeek 等）路由到坏节点，
/// 直连才通；OpenAI / ChatGPT 则必须走代理。公网地址不能一律走代理，也不能一律直连
#[derive(Debug, Default)]
pub(crate) struct RouteMemory {
    known: std::collections::HashMap<String, Route>,
    path: Option<std::path::PathBuf>,
}

impl RouteMemory {
    pub(crate) fn load(path: Option<std::path::PathBuf>) -> Self {
        let known = path
            .as_ref()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<std::collections::HashMap<String, Route>>(&bytes).ok())
            .unwrap_or_default();
        Self { known, path }
    }

    pub(crate) fn get(&self, host: &str) -> Option<Route> {
        self.known.get(host).copied()
    }

    /// 记住一条走得通的路；与已记的不同才落盘（best effort，写不了也只用内存）
    pub(crate) fn remember(&mut self, host: &str, route: Route) {
        if self.known.get(host) == Some(&route) {
            return;
        }
        self.known.insert(host.to_string(), route);
        let Some(path) = &self.path else { return };
        let body = match serde_json::to_vec_pretty(&self.known) {
            Ok(body) => body,
            Err(_) => return,
        };
        if let Err(e) = std::fs::write(path, body) {
            log::warn!("[provider-proxy] could not save upstream routes to {}: {e}", path.display());
        }
    }
}

/// 尝试顺序：没记过的先直连（国内端点直连才通），记过就先走记住的那条，另一条留作回退
pub(crate) fn route_order(known: Option<Route>) -> [Route; 2] {
    match known {
        Some(Route::Proxy) => [Route::Proxy, Route::Direct],
        Some(Route::Direct) | None => [Route::Direct, Route::Proxy],
    }
}

/// 这些主机国内直连不通、必须走代理：没记过时只走代理——不用先等直连超时，
/// 代理连不上时回退直连也只会白等（系统代理没配时这条「代理」路本身就是直连，照样能通）
const ALWAYS_PROXY_HOSTS: [&str; 2] = ["chatgpt.com", "auth.openai.com"];

fn is_always_proxy(host: &str) -> bool {
    ALWAYS_PROXY_HOSTS.iter().any(|known| host.eq_ignore_ascii_case(known))
}

/// 一个公网主机的尝试顺序：先走上次走得通的那条、另一条留作回退；没记过的先直连
/// （国内端点直连才通），必须走代理的主机没记过时只走代理
pub(crate) fn plan_routes(known: Option<Route>, host: &str) -> Vec<Route> {
    match known {
        Some(route) => route_order(Some(route)).to_vec(),
        None if is_always_proxy(host) => vec![Route::Proxy],
        None => route_order(None).to_vec(),
    }
}

/// 两次重建之间至少隔这么久：同时失败的一批请求只触发一次重建
const REBUILD_INTERVAL: Duration = Duration::from_secs(2);

/// 经系统代理的客户端。系统代理设置只在构建时读一次（reqwest 的行为），所以设置变了
/// （开关系统代理、代理换了端口）之后旧客户端还会往旧端口连；连不上时重建一个，让它重读当前设置
pub(crate) struct ProxyClientPool {
    client: reqwest::Client,
    rebuilt_at: Option<std::time::Instant>,
    rebuild: Box<dyn Fn() -> reqwest::Client + Send>,
}

impl ProxyClientPool {
    pub(crate) fn new(rebuild: impl Fn() -> reqwest::Client + Send + 'static) -> Self {
        Self {
            client: rebuild(),
            rebuilt_at: None,
            rebuild: Box::new(rebuild),
        }
    }

    fn get(&self) -> reqwest::Client {
        self.client.clone()
    }

    /// 重建客户端；刚重建过（节流窗口内）不重复。返回是否真的重建了
    pub(crate) fn rebuild(&mut self) -> bool {
        if self.rebuilt_at.is_some_and(|at| at.elapsed() < REBUILD_INTERVAL) {
            return false;
        }
        self.client = (self.rebuild)();
        self.rebuilt_at = Some(std::time::Instant::now());
        true
    }
}

/// 上游 HTTP 客户端：不跟随重定向；私网 / loopback 地址直连，公网地址按「上次走得通的路」选，
/// 发送统一经 [`UpstreamClients::send`]（与 mcp.rs、store.rs 同一取舍：直连优先，系统代理兜底）
pub struct UpstreamClients {
    direct: reqwest::Client,
    proxy: std::sync::Mutex<ProxyClientPool>,
    /// 测试用：把 Codex 的固定后端整体改指向 mock；生产为 None
    codex_backend: Option<String>,
    routes: std::sync::Mutex<RouteMemory>,
}

impl Default for UpstreamClients {
    fn default() -> Self {
        Self::new()
    }
}

impl UpstreamClients {
    pub fn new() -> Self {
        Self::with_options(None, None)
    }

    /// `codex_backend`：测试用，把 Codex 的固定后端整体改指向 mock；
    /// `routes_path`：上游选路记录的落盘位置（测试传 `None`，只留内存）
    pub(crate) fn with_options(codex_backend: Option<String>, routes_path: Option<std::path::PathBuf>) -> Self {
        Self::with_proxy_factory(codex_backend, routes_path, || build_client(true, CONNECT_TIMEOUT))
    }

    /// `proxy_factory`：构建「经系统代理」客户端的办法；每次重建都重新调用，让它重读当前系统代理设置
    pub(crate) fn with_proxy_factory(
        codex_backend: Option<String>,
        routes_path: Option<std::path::PathBuf>,
        proxy_factory: impl Fn() -> reqwest::Client + Send + 'static,
    ) -> Self {
        Self {
            direct: build_client(false, DIRECT_CONNECT_TIMEOUT),
            proxy: std::sync::Mutex::new(ProxyClientPool::new(proxy_factory)),
            codex_backend,
            routes: std::sync::Mutex::new(RouteMemory::load(routes_path)),
        }
    }

    /// Codex 后端地址是固定常量；设了覆盖地址就整体替换前缀
    pub(crate) fn codex_target<'a>(&self, url: &'a str) -> std::borrow::Cow<'a, str> {
        match &self.codex_backend {
            Some(base) if url.starts_with(crate::provider_protocol::CODEX_BACKEND_BASE_URL) => {
                std::borrow::Cow::Owned(url.replacen(crate::provider_protocol::CODEX_BACKEND_BASE_URL, base, 1))
            }
            _ => std::borrow::Cow::Borrowed(url),
        }
    }

    fn host_of(url: &str) -> String {
        reqwest::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_default()
    }

    /// 那条路对应的客户端（克隆的是句柄，不占锁去发请求）；代理池的锁坏了就退成直连
    fn client_for(&self, route: Route) -> reqwest::Client {
        match route {
            Route::Direct => self.direct.clone(),
            Route::Proxy => self.proxy.lock().map(|pool| pool.get()).unwrap_or_else(|_| self.direct.clone()),
        }
    }

    fn remember(&self, host: &str, route: Route) {
        if let Ok(mut routes) = self.routes.lock() {
            routes.remember(host, route);
        }
    }

    /// 按地址选路并发送一个请求。私网地址直连；公网地址先走上次走得通的路，
    /// 连不上（建连被拒 / 超时）再试另一条，走得通的那条记下来。
    /// 只在「连不上」时换路：请求已经发出去才失败的错误原样返回，不重发。
    /// 经代理那条路连不上时，最后重建一次系统代理客户端再试——开关系统代理、代理换端口后不用重启
    pub(crate) async fn send(
        &self,
        url: &str,
        build: impl Fn(&reqwest::Client) -> reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, reqwest::Error> {
        let host = Self::host_of(url);
        if is_private_host(&host) {
            return build(&self.direct).send().await;
        }
        let known = self.routes.lock().ok().and_then(|routes| routes.get(&host));
        let order = plan_routes(known, &host);
        let mut last_error = None;
        let mut proxy_failed = false;
        for (attempt, route) in order.iter().enumerate() {
            let failed = match build(&self.client_for(*route)).send().await {
                Ok(response) => {
                    self.remember(&host, *route);
                    return Ok(response);
                }
                Err(e) => e,
            };
            if !(failed.is_connect() || failed.is_timeout()) {
                return Err(failed);
            }
            log::warn!("[provider-proxy] {host} unreachable via {:?} ({failed}), trying the other way", route);
            if *route == Route::Proxy {
                proxy_failed = true;
            }
            last_error = Some(failed);
            if attempt == order.len() - 1 {
                break;
            }
        }
        // 系统代理设置可能变了：重读一次、重建客户端，只用它再试（直连的结果不会因此改变）
        if proxy_failed {
            let rebuilt = self.proxy.lock().map(|mut pool| pool.rebuild()).unwrap_or(false);
            let retry = self.client_for(Route::Proxy);
            log::warn!("[provider-proxy] {host}: retrying via a rebuilt system-proxy client (rebuilt={rebuilt})");
            match build(&retry).send().await {
                Ok(response) => {
                    self.remember(&host, Route::Proxy);
                    return Ok(response);
                }
                Err(e) => last_error = Some(e),
            }
        }
        Err(last_error.expect("every failed attempt records its error"))
    }
}

fn build_client(proxy: bool, connect_timeout: Duration) -> reqwest::Client {
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(connect_timeout);
    if !proxy {
        builder = builder.no_proxy();
    }
    builder.build().unwrap_or_else(|_| reqwest::Client::new())
}

fn is_private_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") || host.ends_with(".localhost") || host.ends_with(".local") {
        return true;
    }
    host.parse::<std::net::IpAddr>().is_ok_and(|ip| match ip {
        std::net::IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified(),
        std::net::IpAddr::V6(v6) => {
            v6.is_loopback() || v6.is_unspecified() || v6.is_unicast_link_local() || (v6.segments()[0] & 0xfe00) == 0xfc00
        }
    })
}

/// Anthropic 风格的错误响应（Claude Code 按 HTTP 状态 + `error.type` 展示）
pub fn anthropic_error_response(status: StatusCode, message: &str) -> Response {
    let error_type = match status.as_u16() {
        400 | 409 | 422 => "invalid_request_error",
        401 => "authentication_error",
        403 => "permission_error",
        404 => "not_found_error",
        413 => "request_too_large",
        429 => "rate_limit_error",
        529 => "overloaded_error",
        _ if status.is_server_error() => "api_error",
        _ => "api_error",
    };
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "type": "error", "error": { "type": error_type, "message": message } }).to_string(),
        ))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn sse_response(text: String) -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .body(Body::from(text))
        .expect("static response parts")
}

/// 把文本里的秘密（上游 Key、access token）替换掉
fn redact(text: &str, secrets: &[&str]) -> String {
    let mut out = text.to_string();
    for secret in secrets.iter().filter(|s| !s.is_empty()) {
        if out.contains(secret) {
            out = out.replace(secret, "[redacted]");
        }
    }
    out
}

fn truncate(text: &str) -> String {
    text.chars().take(MAX_MESSAGE_CHARS).collect()
}

/// 上游错误体里给人看的那句话（各家协议字段名不同）
fn upstream_message(body: &str) -> String {
    let value: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let from = |pointer: &str| value.pointer(pointer).and_then(Value::as_str).map(str::to_string);
    from("/error/message")
        .or_else(|| from("/message"))
        .or_else(|| from("/error"))
        .or_else(|| from("/error/msg"))
        .or_else(|| from("/detail"))
        .unwrap_or_else(|| body.trim().to_string())
}

/// 客户端要流式还是一次性 JSON。Anthropic SDK 发非流式请求时请求体里没有 `stream` 字段，
/// 所以缺省不能当流式（历史 bug：Claude Code 的模型验证因此拿到事件流，SDK 读 usage 报
/// `undefined is not an object`）。规则与 cc-switch 一致：`stream` 写了听它的，没写看 `Accept`
fn wants_stream(body: &Value, accept: Option<&str>) -> bool {
    match body.get("stream").and_then(Value::as_bool) {
        Some(stream) => stream,
        None => accept.is_some_and(|accept| accept.to_ascii_lowercase().contains("text/event-stream")),
    }
}

fn make_bridge(protocol: ProviderProtocol, model: &str) -> Box<dyn StreamBridge + Send> {
    match protocol {
        ProviderProtocol::OpenAiChat => Box::new(ChatStreamBridge::new(model)),
        ProviderProtocol::OpenAiResponses => Box::new(ResponsesStreamBridge::new(model)),
        ProviderProtocol::GeminiNative => Box::new(GeminiStreamBridge::new(model)),
        ProviderProtocol::Anthropic => unreachable!("anthropic providers are never proxied"),
    }
}

/// 一次请求的完整转发。`accept` 是客户端的 `Accept` 头：请求体没写 `stream` 时据此判断要不要流式
pub async fn forward(
    clients: &UpstreamClients,
    snapshot: &ActivationSnapshot,
    codex: Option<&CodexOAuthManager>,
    body: Value,
    accept: Option<&str>,
) -> Response {
    let resolved: &ResolvedProvider = &snapshot.resolved;
    // 请求没带模型（探测）时用 Provider 配置的默认模型
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .filter(|m| !m.is_empty())
        .unwrap_or(&resolved.model)
        .to_string();

    // 客户端要流式还是一次性 JSON。非流式不能拒绝：Claude Code 的模型验证（`/model <名字>`）发
    // `max_tokens: 1` 的非流式请求，并直接读 `usage.input_tokens`
    let streaming = wants_stream(&body, accept);

    // Codex 订阅：每个请求现取有效 access token
    let mut codex_access: Option<(String, String)> = None;
    if resolved.auth == AuthStyle::CodexOAuth {
        let Some(codex) = codex else {
            return anthropic_error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ChatGPT sign-in is not available in this process.",
            );
        };
        match codex.access_context().await {
            Ok(context) => codex_access = Some((context.access_token, context.account_id)),
            Err(e) => {
                let status = if e.code == "codex_oauth.not_logged_in" || e.code == "codex_oauth.refresh_token_rejected" {
                    StatusCode::UNAUTHORIZED
                } else {
                    StatusCode::BAD_GATEWAY
                };
                return anthropic_error_response(status, &format!("ChatGPT sign-in unavailable. [{}]", e.code));
            }
        }
    }

    let upstream = build_upstream_request(resolved, codex_access.as_ref(), body, &model);
    let (url, payload, headers) = match upstream {
        Ok(upstream) => upstream,
        Err(e) => return anthropic_error_response(StatusCode::BAD_REQUEST, &format!("Provider configuration error ({}).", e.code)),
    };

    let url = clients.codex_target(&url).into_owned();
    let response = clients
        .send(&url, |client| {
            let mut request = client.post(&url).timeout(TOTAL_TIMEOUT);
            for (name, value) in &headers {
                request = request.header(*name, value);
            }
            request.json(&payload)
        })
        .await;
    let response = match response {
        Ok(response) => response,
        Err(e) => {
            let reason = if e.is_timeout() { "timed out" } else { "connection failed" };
            log::warn!("[provider-proxy] upstream unreachable ({}): {reason}", resolved.protocol.as_str());
            return anthropic_error_response(
                StatusCode::BAD_GATEWAY,
                &format!("Upstream unreachable ({reason}). [{}]", codes::UPSTREAM_UNREACHABLE),
            );
        }
    };

    let status = response.status();
    // reqwest（http 0.2）与 axum（http 1.x）的头类型不通用：这里按名字取
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();

    if !status.is_success() {
        let upstream_status = status.as_u16();
        let body = read_capped(response, MAX_ERROR_BODY_BYTES).await.ok().flatten().unwrap_or_default();
        let mut secrets: Vec<&str> = vec![resolved.api_key.as_str()];
        if let Some((access, _)) = codex_access.as_ref() {
            secrets.push(access.as_str());
        }
        let message = redact(&upstream_message(&String::from_utf8_lossy(&body)), &secrets);
        let outgoing = StatusCode::from_u16(upstream_status).unwrap_or(StatusCode::BAD_GATEWAY);
        // 3xx 不跟随：当成上游错误告诉客户端
        let outgoing = if outgoing.is_redirection() { StatusCode::BAD_GATEWAY } else { outgoing };
        log::warn!("[provider-proxy] upstream returned HTTP {upstream_status} ({})", resolved.protocol.as_str());
        return anthropic_error_response(
            outgoing,
            &format!("Upstream returned HTTP {upstream_status}: {} [{}]", truncate(&message), codes::UPSTREAM_HTTP_ERROR),
        );
    }

    let mut bridge = make_bridge(resolved.protocol, &model);
    // 是否按事件流处理不能只看 Content-Type：ChatGPT Codex 后端的流式响应不标类型（真机：200、
    // content-type 空、正文 `event: response.created`），当成 JSON 整体读会等到流结束才报错。
    // 与 cc-switch 同一规则：上游没有明确标 JSON 就按事件流桥接
    let explicit_json = content_type.contains("application/json") || content_type.ends_with("+json");
    if !explicit_json {
        if streaming {
            let stream = bridge_to_stream(response.bytes_stream(), bridge);
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
                .header(header::CACHE_CONTROL, "no-cache")
                .body(Body::from_stream(stream))
                .expect("static response parts");
        }
        // 非流式客户端：读完上游事件流，聚合成一条 Messages JSON
        let mut text = String::new();
        let mut upstream = response.bytes_stream();
        while let Some(chunk) = upstream.next().await {
            let chunk = match chunk {
                Ok(chunk) => chunk,
                Err(e) => {
                    log::warn!("[provider-proxy] upstream stream read failed: {e}");
                    return anthropic_error_response(StatusCode::BAD_GATEWAY, "Upstream stream could not be read.");
                }
            };
            let out = bridge.push(&chunk);
            text.push_str(&out.text);
            if out.error.is_some() {
                break;
            }
        }
        let out = bridge.finish();
        text.push_str(&out.text);
        return aggregated_response(&text);
    }

    // 上游没按 SSE 返回：读完整个 JSON 再聚合
    let bytes = match read_capped(response, MAX_JSON_BODY_BYTES).await {
        Ok(Some(bytes)) => bytes,
        Ok(None) => {
            return anthropic_error_response(
                StatusCode::BAD_GATEWAY,
                &format!("Upstream response body is too large. [{}]", codes::UPSTREAM_BODY_TOO_LARGE),
            )
        }
        Err(e) => {
            log::warn!("[provider-proxy] failed to read upstream body: {e}");
            return anthropic_error_response(StatusCode::BAD_GATEWAY, "Upstream response could not be read.");
        }
    };
    let mut secrets: Vec<&str> = vec![resolved.api_key.as_str()];
    if let Some((access, _)) = codex_access.as_ref() {
        secrets.push(access.as_str());
    }
    let parsed: Value = match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(_) => {
            // 2xx 但不是 SSE 也不是 JSON：多半是网关 / CDN 的 HTML 页，把状态、类型和开头记下来才能定位
            let preview: String = redact(&String::from_utf8_lossy(&bytes), &secrets).chars().take(200).collect();
            log::warn!(
                "[provider-proxy] upstream {status} returned a non-JSON body (content-type: {content_type}, {} bytes): {preview}",
                bytes.len()
            );
            return anthropic_error_response(
                StatusCode::BAD_GATEWAY,
                "Upstream returned a response that is neither an event stream nor JSON. [upstream.invalid_response]",
            )
        }
    };
    let out = bridge.json_body(&parsed);
    if let Some(error) = &out.error {
        log::warn!("[provider-proxy] upstream response rejected by the bridge: {}", error.code);
    }
    if streaming {
        sse_response(out.text)
    } else {
        aggregated_response(&out.text)
    }
}

/// 非流式客户端：一整段 Anthropic 事件流 → 一条 Messages JSON；流里带 `error` 事件则原样作为错误体（502）
fn aggregated_response(text: &str) -> Response {
    match aggregate_message_events(text) {
        Ok(message) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(message.to_string()))
            .expect("static response parts"),
        Err(error) => {
            let message = error
                .pointer("/error/message")
                .and_then(Value::as_str)
                .unwrap_or("Upstream stream failed.");
            log::warn!("[provider-proxy] non-streaming request hit a stream error: {message}");
            anthropic_error_response(StatusCode::BAD_GATEWAY, message)
        }
    }
}

/// `Ok(None)` = 超过上限
pub(crate) async fn read_capped(response: reqwest::Response, cap: usize) -> Result<Option<Vec<u8>>, reqwest::Error> {
    let mut stream = response.bytes_stream();
    let mut out: Vec<u8> = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        if out.len() + chunk.len() > cap {
            return Ok(None);
        }
        out.extend_from_slice(&chunk);
    }
    Ok(Some(out))
}

type HeaderList = Vec<(&'static str, String)>;

fn build_upstream_request(
    resolved: &ResolvedProvider,
    codex_access: Option<&(String, String)>,
    body: Value,
    model: &str,
) -> Result<(String, Value, HeaderList), ProviderError> {
    let (url, payload) = match resolved.protocol {
        ProviderProtocol::OpenAiChat => (generation_url(resolved, model, true)?, chat_request(body)),
        ProviderProtocol::OpenAiResponses => {
            let options = ResponsesOptions {
                is_codex_oauth: resolved.auth == AuthStyle::CodexOAuth,
                codex_fast_mode: resolved.codex_fast_mode,
            };
            (generation_url(resolved, model, true)?, anthropic_to_responses(body, options))
        }
        ProviderProtocol::GeminiNative => (generation_url(resolved, model, true)?, gemini_request(body)),
        ProviderProtocol::Anthropic => {
            return Err(ProviderError::new("provider.not_supported", "anthropic providers are not proxied"));
        }
    };
    let mut headers = auth_headers(
        resolved,
        codex_access.map(|(access, account)| (access.as_str(), account.as_str())),
    )?;
    headers.push(("content-type", "application/json".to_string()));
    headers.push(("accept", "text/event-stream".to_string()));
    Ok((url, payload, headers))
}
