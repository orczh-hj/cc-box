//! Codex OAuth 的 token 端点调用、身份解析与失效判定。
//!
//! 协议常量与官方 Codex 客户端一致（参考 cc-switch v4.0.58 `codex_oauth_auth.rs` 的链路说明）。
//! 端点地址可注入（测试用本地 mock），走真实 HTTP。

use std::time::Duration;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::Deserialize;
use serde_json::Value;

use super::{codes, OAuthError};

pub const CODEX_CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
/// 注册在 OpenAI 侧的固定回调地址，端口不能改
pub const REDIRECT_URI: &str = "http://localhost:1455/auth/callback";
pub const SCOPE: &str = "openid profile email offline_access api.connectors.read api.connectors.invoke";
/// 刷新时上游只接受这三个基础 scope
const REFRESH_SCOPE: &str = "openid profile email";
const USER_AGENT: &str = "cc-box-codex-oauth";
pub const HTTP_TIMEOUT: Duration = Duration::from_secs(30);

/// OAuth 端点（authorize 给浏览器打开，token 由本进程调用）
#[derive(Debug, Clone)]
pub struct OAuthEndpoints {
    pub authorize_url: String,
    pub token_url: String,
}

impl OAuthEndpoints {
    pub fn production() -> Self {
        Self {
            authorize_url: "https://auth.openai.com/oauth/authorize".to_string(),
            token_url: "https://auth.openai.com/oauth/token".to_string(),
        }
    }
}

/// token 端点的成功响应
#[derive(Clone, Default, Deserialize)]
pub struct OAuthTokenResponse {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub id_token: Option<String>,
    /// 秒；缺省按 3600
    #[serde(default)]
    pub expires_in: Option<i64>,
}

impl std::fmt::Debug for OAuthTokenResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OAuthTokenResponse")
            .field("access_token", &"***(redacted)")
            .field("has_refresh_token", &self.refresh_token.is_some())
            .field("has_id_token", &self.id_token.is_some())
            .field("expires_in", &self.expires_in)
            .finish()
    }
}

/// 从 token 里解出的账号身份
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountIdentity {
    /// ChatGPT 工作区 ID（上游 `chatgpt-account-id`）
    pub workspace_id: String,
    pub email: Option<String>,
    /// id_token 的 `sub`：稳定用户身份，缺失说明 id_token 不可信
    pub subject: Option<String>,
}

/// 两套 HTTP 客户端：直连优先，传输层失败再走系统代理兜底
/// （OpenAI 端点在部分网络必须走代理；loopback / mock 不该被代理拦）
pub struct HttpClients {
    direct: reqwest::Client,
    via_system_proxy: reqwest::Client,
}

impl Default for HttpClients {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClients {
    pub fn new() -> Self {
        let build = |proxy: bool| {
            let mut builder = reqwest::Client::builder().timeout(HTTP_TIMEOUT);
            if !proxy {
                builder = builder.no_proxy();
            }
            builder.build().unwrap_or_else(|_| reqwest::Client::new())
        };
        Self {
            direct: build(false),
            via_system_proxy: build(true),
        }
    }

    async fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<reqwest::Response, HttpFailure> {
        let send = |client: &reqwest::Client| {
            client
                .post(url)
                .header("User-Agent", USER_AGENT)
                .form(form)
                .send()
        };
        match send(&self.direct).await {
            Ok(response) => Ok(response),
            Err(direct_err) => match send(&self.via_system_proxy).await {
                Ok(response) => Ok(response),
                Err(_) => Err(HttpFailure::Transport(if direct_err.is_timeout() { "timed out" } else { "connection failed" })),
            },
        }
    }
}

enum HttpFailure {
    Transport(&'static str),
    Status(reqwest::StatusCode, Option<String>),
}

async fn token_request(
    http: &HttpClients,
    endpoints: &OAuthEndpoints,
    form: &[(&str, &str)],
) -> Result<OAuthTokenResponse, HttpFailure> {
    let response = http.post_form(&endpoints.token_url, form).await?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        // 响应体只用来取错误码，不外传（里面可能带敏感串）
        return Err(HttpFailure::Status(status, extract_refresh_error_code(&body)));
    }
    response
        .json::<OAuthTokenResponse>()
        .await
        .map_err(|_| HttpFailure::Transport("invalid token response"))
}

/// 授权码 + PKCE verifier 换 token
pub async fn exchange_code(
    http: &HttpClients,
    endpoints: &OAuthEndpoints,
    code: &str,
    verifier: &str,
) -> Result<OAuthTokenResponse, OAuthError> {
    token_request(
        http,
        endpoints,
        &[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", REDIRECT_URI),
            ("client_id", CODEX_CLIENT_ID),
            ("code_verifier", verifier),
        ],
    )
    .await
    .map_err(|failure| match failure {
        HttpFailure::Transport(reason) => OAuthError::new(codes::NETWORK_ERROR, format!("token endpoint unreachable ({reason})")),
        HttpFailure::Status(status, _) => {
            OAuthError::new(codes::TOKEN_EXCHANGE_FAILED, format!("token endpoint returned HTTP {status}"))
        }
    })
}

/// 用 refresh token 换新的 access token。只有上游明确表示刷新令牌已死才返回
/// `refresh_token_rejected`；限流、5xx、网络错误都是瞬时的，登录必须保留
pub async fn refresh(
    http: &HttpClients,
    endpoints: &OAuthEndpoints,
    refresh_token: &str,
) -> Result<OAuthTokenResponse, OAuthError> {
    token_request(
        http,
        endpoints,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", CODEX_CLIENT_ID),
            ("scope", REFRESH_SCOPE),
        ],
    )
    .await
    .map_err(|failure| match failure {
        HttpFailure::Transport(reason) => OAuthError::new(codes::NETWORK_ERROR, format!("token endpoint unreachable ({reason})")),
        HttpFailure::Status(status, code) => {
            if refresh_rejection_is_permanent(status.as_u16(), code.as_deref()) {
                log::warn!("[codex-oauth] refresh token rejected: HTTP {status}, code={}", code.as_deref().unwrap_or("none"));
                OAuthError::new(codes::REFRESH_TOKEN_REJECTED, "the saved sign-in was rejected; sign in again")
            } else {
                OAuthError::new(codes::NETWORK_ERROR, format!("token endpoint returned HTTP {status}"))
            }
        }
    })
}

/// 刷新失败是否代表刷新令牌本身已死：HTTP 401、标准 OAuth `invalid_grant`，
/// 或 OpenAI 明确的刷新令牌错误码。403（CDN/WAF）、429、5xx 都不算
pub fn refresh_rejection_is_permanent(status: u16, error_code: Option<&str>) -> bool {
    status == 401
        || matches!(
            error_code,
            Some("invalid_grant" | "refresh_token_expired" | "refresh_token_reused" | "refresh_token_invalidated")
        )
}

fn extract_refresh_error_code(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    value
        .get("error")
        .and_then(|error| match error {
            Value::Object(object) => object.get("code").and_then(Value::as_str),
            Value::String(code) => Some(code.as_str()),
            _ => None,
        })
        .or_else(|| value.get("code").and_then(Value::as_str))
        .map(|code| code.to_ascii_lowercase())
}

/// 只解析 JWT 的 payload（不校验签名——token 刚从 OpenAI 的 TLS 连接上拿到）
pub fn parse_jwt_claims(token: &str) -> Option<Value> {
    let mut parts = token.split('.');
    let header = parts.next()?;
    let payload = parts.next()?;
    parts.next()?;
    if parts.next().is_some() || payload.is_empty() {
        return None;
    }
    let decode = |segment: &str| URL_SAFE_NO_PAD.decode(segment.trim_end_matches('=')).ok();
    // 头部必须是个 JSON 对象：排除「看起来像 JWT」的随机串
    let header: Value = serde_json::from_slice(&decode(header)?).ok()?;
    header.as_object()?;
    serde_json::from_slice(&decode(payload)?).ok()
}

fn workspace_of(claims: &Value) -> Option<String> {
    let claim = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    // 注意：这个 claim 的键名自带斜杠，不能写成 JSON Pointer（`/https://…` 会被拆成多级）
    let nested = claims.get("https://api.openai.com/auth").and_then(|auth| auth.get("chatgpt_account_id"));
    claim(claims.get("chatgpt_account_id")).or_else(|| claim(nested))
}

/// 从 token 响应里解出工作区 / 邮箱 / 用户身份。工作区优先取 id_token，缺失再看 access_token；
/// 用户身份只认 id_token 的 `sub`。没有工作区返回 None
pub fn extract_identity(tokens: &OAuthTokenResponse) -> Option<AccountIdentity> {
    let id_claims = tokens.id_token.as_deref().and_then(parse_jwt_claims);
    let access_claims = parse_jwt_claims(&tokens.access_token);

    let workspace_id = id_claims.as_ref().and_then(workspace_of).or_else(|| access_claims.as_ref().and_then(workspace_of))?;
    let email = |claims: Option<&Value>| {
        claims
            .and_then(|c| c.get("email"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    Some(AccountIdentity {
        workspace_id,
        email: email(id_claims.as_ref()).or_else(|| email(access_claims.as_ref())),
        subject: id_claims
            .as_ref()
            .and_then(|c| c.get("sub"))
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}
