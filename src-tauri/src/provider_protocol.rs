//! Provider 协议解析：把 Provider 的生效配置解析为协议、上游地址、鉴权方式与请求描述。
//!
//! 纯函数，不做网络 IO。Claude Code 只会发 Anthropic Messages，因此 `needs_proxy()`
//! 为真的协议都要经本地代理（provider_proxy）转换；anthropic 直连。
//! 地址/鉴权规则与 cc-switch 的 Claude 适配器一致：`meta.apiFormat` 是唯一开关，
//! `ANTHROPIC_AUTH_TOKEN` → Bearer、`ANTHROPIC_API_KEY` → x-api-key。

use serde_json::Value;

use crate::providers::ProviderMeta;

/// anthropic 协议未配置地址时的官方端点
pub const ANTHROPIC_DEFAULT_BASE_URL: &str = "https://api.anthropic.com";
/// ChatGPT Codex 后端（生成与模型列表的固定地址，不可被 Provider 配置改写）
pub const CODEX_BACKEND_BASE_URL: &str = "https://chatgpt.com/backend-api/codex";
/// Codex 上游要求的客户端身份头，成对出现
pub const CODEX_OAUTH_ORIGINATOR: &str = "codex_cli_rs";
pub const CODEX_OAUTH_CLIENT_VERSION: &str = "0.177.3";
/// `meta.providerType` 取值：ChatGPT 订阅（OAuth）托管的 Responses 上游
pub const PROVIDER_TYPE_CODEX_OAUTH: &str = "codex_oauth";

/// 上游接口协议
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderProtocol {
    Anthropic,
    OpenAiChat,
    OpenAiResponses,
    GeminiNative,
}

impl ProviderProtocol {
    /// 解析协议名；未知值回退 anthropic（大小写与首尾空白宽松）
    pub fn parse(value: Option<&str>) -> Self {
        let normalized = value.unwrap_or("").trim().to_ascii_lowercase();
        match normalized.as_str() {
            "openai_chat" => Self::OpenAiChat,
            "openai_responses" => Self::OpenAiResponses,
            "gemini_native" => Self::GeminiNative,
            _ => Self::Anthropic,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAiChat => "openai_chat",
            Self::OpenAiResponses => "openai_responses",
            Self::GeminiNative => "gemini_native",
        }
    }

    /// 是否必须经本地代理做协议转换（anthropic 直连）
    pub fn needs_proxy(self) -> bool {
        !matches!(self, Self::Anthropic)
    }
}

/// 上游鉴权方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthStyle {
    /// `x-api-key: <key>`（Anthropic 官方协议）
    XApiKey,
    /// `Authorization: Bearer <key>`
    Bearer,
    /// `x-goog-api-key: <key>`（Gemini Native）
    GoogleApiKey,
    /// ChatGPT 订阅 access token，由 Broker 的 OAuth 管理器按请求注入
    CodexOAuth,
}

/// 解析后的上游描述；真实上游值只存在于 Broker 内存快照
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedProvider {
    pub protocol: ProviderProtocol,
    /// 已校验的 http(s) 地址：无 userinfo / fragment，无尾部斜杠
    pub base_url: String,
    /// 上游 Key；Codex OAuth 为空串（access token 不落这里）
    pub api_key: String,
    pub auth: AuthStyle,
    /// 地址按完整端点原样使用：显式设置（旧数据 / cc-switch 导入）或地址带 query
    pub is_full_url: bool,
    pub codex_fast_mode: bool,
    /// Provider 配置里的默认模型（`ANTHROPIC_MODEL`）：测连接时发它；anthropic 协议缺省用一个官方模型名
    pub model: String,
}

/// 面向用户的稳定错误：`code` 由前端按 locale 渲染，`detail` 不得含 Key / 原始地址
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderError {
    pub code: &'static str,
    pub detail: String,
}

impl ProviderError {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for ProviderError {}

pub type HeaderList = Vec<(&'static str, String)>;

/// 解析 Provider 的协议：`providerType=codex_oauth` 强制 Responses；
/// 其后 `meta.apiFormat` > `settingsConfig.api_format`（旧数据）> anthropic
pub fn protocol_of(meta: Option<&ProviderMeta>, settings: &Value) -> ProviderProtocol {
    if let Some(meta) = meta {
        if is_codex_oauth(Some(meta)) {
            return ProviderProtocol::OpenAiResponses;
        }
        if let Some(raw) = meta.api_format.as_deref() {
            let parsed = ProviderProtocol::parse(Some(raw));
            // 未知值视为未设置，继续看旧字段
            if parsed != ProviderProtocol::Anthropic
                || raw.trim().eq_ignore_ascii_case("anthropic")
            {
                return parsed;
            }
        }
    }
    ProviderProtocol::parse(settings.get("api_format").and_then(Value::as_str))
}

pub fn is_codex_oauth(meta: Option<&ProviderMeta>) -> bool {
    meta.and_then(|m| m.provider_type.as_deref()) == Some(PROVIDER_TYPE_CODEX_OAUTH)
}

/// 校验上游地址并归一化（去首尾空白与尾部 `/`）。
/// 只收 http(s)；userinfo 与 fragment 一律拒绝，非完整 URL 模式还拒绝 query
/// （地址的 query 可能带 key，且拼接路径会把它挪到路径中间）。
pub fn validate_base_url(raw: &str) -> Result<String, ProviderError> {
    validate_url(raw, false)
}

/// 完整 URL 模式的地址校验：允许 query（如中转的 `?key=`），仍拒绝 userinfo / fragment
pub fn validate_full_url(raw: &str) -> Result<String, ProviderError> {
    validate_url(raw, true)
}

fn validate_url(raw: &str, allow_query: bool) -> Result<String, ProviderError> {
    let trimmed = raw.trim().trim_end_matches('/');
    let url = reqwest::Url::parse(trimmed)
        .map_err(|_| ProviderError::new("provider.base_url_invalid", "not a valid URL"))?;
    let invalid = |reason: &str| ProviderError::new("provider.base_url_invalid", reason);
    if !matches!(url.scheme(), "http" | "https") {
        return Err(invalid("scheme must be http or https"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(invalid("userinfo is not allowed"));
    }
    if url.fragment().is_some() {
        return Err(invalid("fragment is not allowed"));
    }
    if !allow_query && url.query().is_some() {
        return Err(invalid("query is not allowed"));
    }
    // Url 会给裸主机补 `/`：还原成无尾斜杠形式
    Ok(url.as_str().trim_end_matches('/').to_string())
}

fn env_str(settings: &Value, key: &str) -> Option<String> {
    settings
        .get("env")
        .and_then(|env| env.get(key))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// 上游 Key：与 Claude Code 读取顺序一致，之后是 Gemini / OpenAI 常见变量名与 cc-switch 旧数据顶层字段
fn extract_api_key(settings: &Value) -> Option<String> {
    for key in [
        "ANTHROPIC_AUTH_TOKEN",
        "ANTHROPIC_API_KEY",
        "GEMINI_API_KEY",
        "OPENAI_API_KEY",
        "OPENROUTER_API_KEY",
    ] {
        if let Some(value) = env_str(settings, key) {
            return Some(value);
        }
    }
    ["apiKey", "api_key"].iter().find_map(|key| {
        settings
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    })
}

/// 从生效配置解析上游描述
pub fn resolve_provider(
    meta: Option<&ProviderMeta>,
    settings: &Value,
) -> Result<ResolvedProvider, ProviderError> {
    let protocol = protocol_of(meta, settings);
    let codex_fast_mode = meta.and_then(|m| m.codex_fast_mode).unwrap_or(false);

    if is_codex_oauth(meta) {
        return Ok(ResolvedProvider {
            protocol,
            base_url: CODEX_BACKEND_BASE_URL.to_string(),
            api_key: String::new(),
            auth: AuthStyle::CodexOAuth,
            is_full_url: false,
            codex_fast_mode,
            model: default_model(settings, ""),
        });
    }

    let raw_base = env_str(settings, "ANTHROPIC_BASE_URL")
        .or_else(|| {
            ["base_url", "baseURL", "apiEndpoint"].iter().find_map(|key| {
                settings.get(key).and_then(Value::as_str).map(str::to_string)
            })
        })
        .unwrap_or_else(|| {
            if protocol == ProviderProtocol::Anthropic {
                ANTHROPIC_DEFAULT_BASE_URL.to_string()
            } else {
                String::new()
            }
        });
    if raw_base.trim().is_empty() {
        return Err(ProviderError::new(
            "provider.base_url_missing",
            "ANTHROPIC_BASE_URL is not set",
        ));
    }
    // 完整 URL：旧数据 / cc-switch 导入显式设置的沿用；带 query 的地址一律按完整端点原样使用
    // （拼接路径会把 query 挪到路径中间）。面板不再提供开关，其余地址都按根地址拼接
    let has_query = reqwest::Url::parse(raw_base.trim())
        .map(|url| url.query().is_some())
        .unwrap_or(false);
    let is_full_url = meta.and_then(|m| m.is_full_url).unwrap_or(false) || has_query;
    let base_url = if is_full_url {
        validate_full_url(&raw_base)?
    } else {
        validate_base_url(&raw_base)?
    };

    let api_key = extract_api_key(settings).ok_or_else(|| {
        ProviderError::new(
            "provider.api_key_missing",
            "ANTHROPIC_AUTH_TOKEN / ANTHROPIC_API_KEY is not set",
        )
    })?;

    let auth = match protocol {
        ProviderProtocol::OpenAiChat | ProviderProtocol::OpenAiResponses => AuthStyle::Bearer,
        ProviderProtocol::GeminiNative => AuthStyle::GoogleApiKey,
        // OpenAI 协议只认 Bearer；anthropic 按 env 变量名对齐 Anthropic SDK 语义
        ProviderProtocol::Anthropic => {
            if env_str(settings, "ANTHROPIC_AUTH_TOKEN").is_some() {
                AuthStyle::Bearer
            } else {
                AuthStyle::XApiKey
            }
        }
    };

    Ok(ResolvedProvider {
        protocol,
        base_url,
        api_key,
        auth,
        is_full_url,
        codex_fast_mode,
        model: default_model(settings, ANTHROPIC_DEFAULT_MODEL),
    })
}

/// Anthropic 官方协议未配置模型时的探测模型
const ANTHROPIC_DEFAULT_MODEL: &str = "claude-sonnet-4-6";

fn default_model(settings: &Value, fallback: &str) -> String {
    env_str(settings, "ANTHROPIC_MODEL").unwrap_or_else(|| fallback.to_string())
}

/// `base/endpoint` 拼接；base 与 endpoint 都带版本时去重（`/v1/v1` → `/v1`）
pub fn join_endpoint(base: &str, endpoint: &str) -> String {
    let joined = format!(
        "{}/{}",
        base.trim_end_matches('/'),
        endpoint.trim_start_matches('/')
    );
    joined.replace("/v1/v1", "/v1")
}

/// 完整端点后缀：base 以其中之一结尾说明用户粘了完整地址（即使没开「完整 URL」）
const FULL_ENDPOINT_SUFFIXES: [&str; 6] = [
    "/v1/chat/completions",
    "/chat/completions",
    "/v1/responses",
    "/responses",
    "/v1/messages",
    "/claude/v1/messages",
];

fn path_of(base: &str) -> &str {
    base.split_once(['?', '#'])
        .map_or(base, |(head, _)| head)
}

/// 剥离 base 尾部的完整端点后缀，得到可拼接的根地址
fn strip_full_endpoint_suffix(base: &str) -> &str {
    let trimmed = path_of(base).trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    for suffix in FULL_ENDPOINT_SUFFIXES {
        if lower.ends_with(suffix) {
            return &trimmed[..trimmed.len() - suffix.len()];
        }
    }
    base
}

fn is_structured_gemini_url(base: &str) -> bool {
    let path = path_of(base);
    path.contains(":generateContent") || path.contains(":streamGenerateContent")
}

fn is_google_gemini_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == "generativelanguage.googleapis.com"
        || host == "aiplatform.googleapis.com"
        || host.ends_with("-aiplatform.googleapis.com")
}

/// Gemini 模型标识归一化：`models/gemini-x` → `gemini-x`（只剥一层）
pub fn normalize_gemini_model_id(model: &str) -> &str {
    let trimmed = model.trim().trim_start_matches('/');
    trimmed.strip_prefix("models/").unwrap_or(trimmed)
}

/// Gemini 地址前缀：剥掉版本根、`models/*:generateContent`、OpenAI 兼容后缀，保留中转自定义前缀
fn gemini_base_prefix(base: &str) -> String {
    let url = match reqwest::Url::parse(path_of(base).trim_end_matches('/')) {
        Ok(url) => url,
        Err(_) => return String::new(),
    };
    let origin = match url.host_str() {
        Some(host) => {
            let port = url
                .port()
                .map(|p| format!(":{p}"))
                .unwrap_or_default();
            format!("{}://{host}{port}", url.scheme())
        }
        None => return String::new(),
    };
    let path = url.path().trim_end_matches('/');
    if path.is_empty() {
        return origin;
    }
    for marker in ["/v1beta/models/", "/v1/models/", "/models/"] {
        if let Some(index) = path.find(marker) {
            return format!("{origin}{}", normalize_prefix(&path[..index]));
        }
    }
    for suffix in [
        "/v1beta/openai/chat/completions",
        "/v1/openai/chat/completions",
        "/openai/chat/completions",
        "/v1beta/openai/responses",
        "/v1/openai/responses",
        "/openai/responses",
        "/v1beta/openai",
        "/v1/openai",
        "/openai",
        "/v1beta/models",
        "/v1/models",
        "/models",
        "/v1beta",
        "/v1",
    ] {
        if path == suffix {
            return origin;
        }
        if let Some(prefix) = path.strip_suffix(suffix) {
            return format!("{origin}{}", normalize_prefix(prefix));
        }
    }
    format!("{origin}{path}")
}

fn normalize_prefix(prefix: &str) -> String {
    let prefix = prefix.trim_end_matches('/');
    prefix.to_string()
}

/// 生成请求的上游地址。`model` 仅 Gemini Native 用到（在路径里）
pub fn generation_url(
    resolved: &ResolvedProvider,
    model: &str,
    stream: bool,
) -> Result<String, ProviderError> {
    match resolved.auth {
        AuthStyle::CodexOAuth => return Ok(format!("{CODEX_BACKEND_BASE_URL}/responses")),
        _ => {}
    }
    match resolved.protocol {
        ProviderProtocol::Anthropic => Ok(joined_endpoint(resolved, "/v1/messages")),
        ProviderProtocol::OpenAiChat => Ok(joined_endpoint(resolved, "/v1/chat/completions")),
        ProviderProtocol::OpenAiResponses => Ok(joined_endpoint(resolved, "/v1/responses")),
        ProviderProtocol::GeminiNative => {
            let model = normalize_gemini_model_id(model);
            if model.is_empty() {
                return Err(ProviderError::new(
                    "provider.model_missing",
                    "model is required for gemini_native URLs",
                ));
            }
            if resolved.is_full_url {
                let is_google = reqwest::Url::parse(&resolved.base_url)
                    .ok()
                    .and_then(|u| u.host_str().map(is_google_gemini_host))
                    .unwrap_or(false);
                if !is_structured_gemini_url(&resolved.base_url) && !is_google {
                    // 不透明地址原样使用，只保证 SSE
                    let separator = if resolved.base_url.contains('?') { '&' } else { '?' };
                    return Ok(format!("{}{separator}alt=sse", resolved.base_url));
                }
            }
            let method = if stream { "streamGenerateContent" } else { "generateContent" };
            let url = format!("{}/v1beta/models/{model}:{method}", gemini_base_prefix(&resolved.base_url));
            Ok(if stream { format!("{url}?alt=sse") } else { url })
        }
    }
}

/// Messages / Chat / Responses 的生成地址：完整 URL 原样使用；否则剥掉误粘的端点后缀再拼接
fn joined_endpoint(resolved: &ResolvedProvider, endpoint: &str) -> String {
    if resolved.is_full_url {
        return resolved.base_url.clone();
    }
    join_endpoint(strip_full_endpoint_suffix(&resolved.base_url), endpoint)
}

/// 鉴权头。Codex OAuth 需要调用方提供 `(access_token, account_id)`，
/// 未登录返回 `provider.codex_not_logged_in`
pub fn auth_headers(
    resolved: &ResolvedProvider,
    codex_access: Option<(&str, &str)>,
) -> Result<HeaderList, ProviderError> {
    Ok(match resolved.auth {
        AuthStyle::XApiKey => vec![("x-api-key", resolved.api_key.clone())],
        AuthStyle::Bearer => vec![("authorization", format!("Bearer {}", resolved.api_key))],
        AuthStyle::GoogleApiKey => vec![("x-goog-api-key", resolved.api_key.clone())],
        AuthStyle::CodexOAuth => {
            let (access_token, account_id) = codex_access.ok_or_else(|| {
                ProviderError::new("provider.codex_not_logged_in", "no ChatGPT account linked")
            })?;
            codex_oauth_headers(access_token, account_id)
        }
    })
}

/// Codex 上游身份头：Bearer access token + 账号 + 客户端身份（originator / version 成对）
pub fn codex_oauth_headers(access_token: &str, account_id: &str) -> HeaderList {
    vec![
        ("authorization", format!("Bearer {access_token}")),
        ("chatgpt-account-id", account_id.to_string()),
        ("originator", CODEX_OAUTH_ORIGINATOR.to_string()),
        ("version", CODEX_OAUTH_CLIENT_VERSION.to_string()),
    ]
}

/// 模型列表地址
pub fn models_url(resolved: &ResolvedProvider) -> Result<String, ProviderError> {
    if resolved.auth == AuthStyle::CodexOAuth {
        return Ok(format!(
            "{CODEX_BACKEND_BASE_URL}/models?client_version={CODEX_OAUTH_CLIENT_VERSION}"
        ));
    }
    match resolved.protocol {
        ProviderProtocol::Anthropic
        | ProviderProtocol::OpenAiChat
        | ProviderProtocol::OpenAiResponses => {
            if resolved.is_full_url {
                return replace_last_segment(&resolved.base_url, "models");
            }
            Ok(join_endpoint(
                strip_full_endpoint_suffix(&resolved.base_url),
                "/v1/models",
            ))
        }
        ProviderProtocol::GeminiNative => {
            if resolved.is_full_url {
                let is_google = reqwest::Url::parse(&resolved.base_url)
                    .ok()
                    .and_then(|u| u.host_str().map(is_google_gemini_host))
                    .unwrap_or(false);
                if !is_structured_gemini_url(&resolved.base_url) && !is_google {
                    return Err(ProviderError::new(
                        "provider.models_url_unavailable",
                        "cannot derive a models URL from an opaque full URL",
                    ));
                }
            }
            Ok(format!("{}/v1beta/models", gemini_base_prefix(&resolved.base_url)))
        }
    }
}

/// 完整 URL 模式下把末段端点换成 `models`；不是已知端点结尾时拒绝而不是乱拼
fn replace_last_segment(full_url: &str, segment: &str) -> Result<String, ProviderError> {
    let (path, suffix) = match full_url.split_once('?') {
        Some((path, query)) => (path, Some(format!("?{query}"))),
        None => (full_url, None),
    };
    let trimmed = path.trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    for endpoint in ["/chat/completions", "/responses", "/messages"] {
        if lower.ends_with(endpoint) {
            let prefix = &trimmed[..trimmed.len() - endpoint.len()];
            let mut url = format!("{}/{segment}", prefix.trim_end_matches('/'));
            if let Some(suffix) = suffix {
                url.push_str(&suffix);
            }
            return Ok(url);
        }
    }
    Err(ProviderError::new(
        "provider.models_url_unavailable",
        "cannot derive a models URL from an opaque full URL",
    ))
}

/// 解析模型列表响应。兼容 OpenAI `data[].id`、Gemini `models[].name`、
/// Codex `models[].slug`、`items[]` 与根数组；去重后排序
pub fn parse_model_list(body: &Value) -> Vec<String> {
    let items: &Vec<Value> = if let Some(list) = body.as_array() {
        list
    } else if let Some(list) = body.get("data").and_then(Value::as_array) {
        list
    } else if let Some(list) = body.get("models").and_then(Value::as_array) {
        list
    } else if let Some(list) = body.get("items").and_then(Value::as_array) {
        list
    } else {
        return Vec::new();
    };

    let mut out: Vec<String> = Vec::new();
    for item in items {
        let field = ["slug", "id", "model", "name"]
            .iter()
            .find_map(|key| item.get(key).and_then(Value::as_str));
        let Some(value) = field else { continue };
        let value = normalize_gemini_model_id(value);
        if value.is_empty() {
            continue;
        }
        if !out.iter().any(|existing| existing == value) {
            out.push(value.to_string());
        }
    }
    out.sort();
    out
}
