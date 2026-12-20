//! provider_protocol 单元测试：协议解析、上游地址、鉴权头、模型列表。
//!
//! 期望值来源（独立于实现）：
//! - Anthropic Messages：`POST {base}/v1/messages`、`GET {base}/v1/models`；
//!   `ANTHROPIC_AUTH_TOKEN` 由 Claude Code 作为 `Authorization: Bearer` 发送，
//!   `ANTHROPIC_API_KEY` 作为 `x-api-key` 发送
//! - OpenAI：`POST {base}/v1/chat/completions`、`POST {base}/v1/responses`、
//!   `GET {base}/v1/models`，`Authorization: Bearer`
//! - Gemini Native：`POST {base}/v1beta/models/{model}:streamGenerateContent?alt=sse`、
//!   `GET {base}/v1beta/models`，`x-goog-api-key`
//! - Codex OAuth：固定 `https://chatgpt.com/backend-api/codex/responses`，与
//!   `GET https://chatgpt.com/backend-api/codex/models?client_version=0.177.3`

use serde_json::json;
use serde_json::Value;
use std::collections::BTreeSet;

use crate::provider_protocol::{
    auth_headers, codex_oauth_headers, generation_url, is_codex_oauth, models_url, parse_model_list,
    protocol_of, resolve_provider, validate_base_url, AuthStyle, ProviderError, ProviderProtocol,
    ResolvedProvider,
};
use crate::providers::ProviderMeta;

fn env_config(env: Value) -> Value {
    json!({ "env": env })
}

fn meta_with(api_format: Option<&str>, provider_type: Option<&str>) -> ProviderMeta {
    ProviderMeta {
        api_format: api_format.map(str::to_string),
        provider_type: provider_type.map(str::to_string),
        ..Default::default()
    }
}

// ---------- 协议解析 ----------

// 四种协议名各解析到对应枚举；缺省为 anthropic
#[test]
fn Protocol_Parse_Four_001() {
    assert_eq!(
        protocol_of(Some(&meta_with(Some("anthropic"), None)), &Value::Null),
        ProviderProtocol::Anthropic
    );
    assert_eq!(
        protocol_of(Some(&meta_with(Some("openai_chat"), None)), &Value::Null),
        ProviderProtocol::OpenAiChat
    );
    assert_eq!(
        protocol_of(Some(&meta_with(Some("openai_responses"), None)), &Value::Null),
        ProviderProtocol::OpenAiResponses
    );
    assert_eq!(
        protocol_of(Some(&meta_with(Some("gemini_native"), None)), &Value::Null),
        ProviderProtocol::GeminiNative
    );
    assert_eq!(
        protocol_of(None, &Value::Null),
        ProviderProtocol::Anthropic,
        "no meta → anthropic"
    );
}

// 未知协议名回退 anthropic，不报错（cc-switch 导入的数据里可能有新值）
#[test]
fn Protocol_Parse_UnknownFallback_002() {
    assert_eq!(
        protocol_of(Some(&meta_with(Some("grpc_future"), None)), &Value::Null),
        ProviderProtocol::Anthropic
    );
    // 大小写与首尾空白宽松处理
    assert_eq!(
        protocol_of(Some(&meta_with(Some(" OpenAI_Chat "), None)), &Value::Null),
        ProviderProtocol::OpenAiChat
    );
}

// 只有 anthropic 直连；其余三种必须经本地代理转换
#[test]
fn Protocol_NeedsProxy_003() {
    assert!(!ProviderProtocol::Anthropic.needs_proxy());
    assert!(ProviderProtocol::OpenAiChat.needs_proxy());
    assert!(ProviderProtocol::OpenAiResponses.needs_proxy());
    assert!(ProviderProtocol::GeminiNative.needs_proxy());
}

// providerType=codex_oauth 强制 openai_responses：可编辑的 apiFormat 不能把
// Anthropic Messages 请求体发给只认 Responses 的上游
#[test]
fn Protocol_CodexOauthForcesResponses_004() {
    let meta = meta_with(Some("anthropic"), Some("codex_oauth"));
    assert_eq!(
        protocol_of(Some(&meta), &Value::Null),
        ProviderProtocol::OpenAiResponses
    );
    assert!(is_codex_oauth(Some(&meta)));
    assert!(!is_codex_oauth(None));
    assert!(!is_codex_oauth(Some(&meta_with(None, Some("other")))));
}

// 旧数据把协议写在 settingsConfig.api_format；meta.apiFormat 优先
#[test]
fn Protocol_LegacySettingsFormat_005() {
    let settings = json!({ "api_format": "openai_chat", "env": {} });
    assert_eq!(
        protocol_of(None, &settings),
        ProviderProtocol::OpenAiChat
    );
    let meta = meta_with(Some("gemini_native"), None);
    assert_eq!(
        protocol_of(Some(&meta), &settings),
        ProviderProtocol::GeminiNative,
        "meta wins over legacy settings field"
    );
}

// ---------- resolve_provider ----------

// anthropic：缺省 base 为官方地址；AUTH_TOKEN 存在时按 Bearer 鉴权
#[test]
fn Resolve_AnthropicDefaults_001() {
    let resolved = resolve_provider(None, &env_config(json!({ "ANTHROPIC_AUTH_TOKEN": "tok-1" })))
        .expect("resolve");
    assert_eq!(resolved.protocol, ProviderProtocol::Anthropic);
    assert_eq!(resolved.base_url, "https://api.anthropic.com");
    assert_eq!(resolved.api_key, "tok-1");
    assert_eq!(resolved.auth, AuthStyle::Bearer);
    assert!(!resolved.is_full_url);
    assert!(!resolved.codex_fast_mode);
}

// anthropic：只有 ANTHROPIC_API_KEY 时走 x-api-key；两个都有时 AUTH_TOKEN 优先
#[test]
fn Resolve_AnthropicApiKeyField_002() {
    let resolved = resolve_provider(None, &env_config(json!({ "ANTHROPIC_API_KEY": "sk-ant" })))
        .expect("resolve");
    assert_eq!(resolved.auth, AuthStyle::XApiKey);
    assert_eq!(resolved.api_key, "sk-ant");

    let both = resolve_provider(
        None,
        &env_config(json!({ "ANTHROPIC_AUTH_TOKEN": "tok", "ANTHROPIC_API_KEY": "sk-ant" })),
    )
    .expect("resolve");
    assert_eq!(both.api_key, "tok", "ANTHROPIC_AUTH_TOKEN wins");
    assert_eq!(both.auth, AuthStyle::Bearer);
}

// OpenAI 协议只认 Authorization: Bearer：即使 key 填在 ANTHROPIC_API_KEY 也不发 x-api-key
#[test]
fn Resolve_OpenAiUsesBearer_003() {
    let resolved = resolve_provider(
        Some(&meta_with(Some("openai_chat"), None)),
        &env_config(json!({
            "ANTHROPIC_BASE_URL": "https://api.openai.com/v1",
            "ANTHROPIC_API_KEY": "sk-oai"
        })),
    )
    .expect("resolve");
    assert_eq!(resolved.auth, AuthStyle::Bearer);
    assert_eq!(resolved.api_key, "sk-oai");
    assert_eq!(resolved.base_url, "https://api.openai.com/v1");
}

// Gemini Native 用 x-goog-api-key；Key 可填在 GEMINI_API_KEY
#[test]
fn Resolve_GeminiUsesGoogleHeader_004() {
    let resolved = resolve_provider(
        Some(&meta_with(Some("gemini_native"), None)),
        &env_config(json!({
            "ANTHROPIC_BASE_URL": "https://generativelanguage.googleapis.com/v1beta",
            "GEMINI_API_KEY": "gk-1"
        })),
    )
    .expect("resolve");
    assert_eq!(resolved.auth, AuthStyle::GoogleApiKey);
    assert_eq!(resolved.api_key, "gk-1");
}

// Codex OAuth：地址固定为 ChatGPT Codex 后端，忽略配置的 base/key；fast 模式取 meta
#[test]
fn Resolve_CodexOauthIgnoresBaseUrlAndKey_005() {
    let mut meta = meta_with(None, Some("codex_oauth"));
    meta.codex_fast_mode = Some(true);
    let resolved = resolve_provider(
        Some(&meta),
        &env_config(json!({
            "ANTHROPIC_BASE_URL": "https://example.invalid/ignored",
            "ANTHROPIC_AUTH_TOKEN": "not-a-key"
        })),
    )
    .expect("resolve");
    assert_eq!(resolved.protocol, ProviderProtocol::OpenAiResponses);
    assert_eq!(resolved.auth, AuthStyle::CodexOAuth);
    assert_eq!(
        resolved.base_url,
        "https://chatgpt.com/backend-api/codex"
    );
    assert_eq!(resolved.api_key, "", "codex oauth never carries a static key");
    assert!(resolved.codex_fast_mode);
}

// 非 anthropic 协议缺 base URL → 稳定错误码
#[test]
fn Resolve_MissingBaseUrl_006() {
    let err = resolve_provider(
        Some(&meta_with(Some("openai_chat"), None)),
        &env_config(json!({ "ANTHROPIC_AUTH_TOKEN": "k" })),
    )
    .expect_err("must fail");
    assert_eq!(err.code, "provider.base_url_missing");
}

// 非 OAuth 协议缺 Key → 稳定错误码；空白字符串等同未填
#[test]
fn Resolve_MissingApiKey_007() {
    let settings = env_config(json!({ "ANTHROPIC_BASE_URL": "https://api.openai.com/v1" }));
    let err = resolve_provider(Some(&meta_with(Some("openai_responses"), None)), &settings)
        .expect_err("must fail");
    assert_eq!(err.code, "provider.api_key_missing");

    let blank = env_config(json!({
        "ANTHROPIC_BASE_URL": "https://api.openai.com/v1",
        "ANTHROPIC_AUTH_TOKEN": "   "
    }));
    let err = resolve_provider(Some(&meta_with(Some("openai_responses"), None)), &blank)
        .expect_err("must fail");
    assert_eq!(err.code, "provider.api_key_missing");
}

// 非法地址：非 http(s)、带 userinfo、带 fragment、不是 URL
#[test]
fn Resolve_InvalidUrl_008() {
    for bad in [
        "ftp://api.example.com/v1",
        "https://user:secret@api.example.com/v1",
        "https://api.example.com/v1#frag",
        "not a url",
        "file:///etc/passwd",
    ] {
        let err = validate_base_url(bad).expect_err(bad);
        assert_eq!(err.code, "provider.base_url_invalid", "input: {bad}");
    }
    assert_eq!(
        validate_base_url("https://api.example.com/v1/").unwrap(),
        "https://api.example.com/v1",
        "trailing slash trimmed"
    );
    assert_eq!(
        validate_base_url("http://127.0.0.1:11434/v1").unwrap(),
        "http://127.0.0.1:11434/v1",
        "loopback http allowed (Ollama / LM Studio)"
    );
}

// 错误详情不得回显原始地址（地址的 query 里可能带 key）
#[test]
fn Resolve_ErrorDetailHasNoUrl_009() {
    let err = validate_base_url("https://host.example/v1?api_key=TOP-SECRET#x").unwrap_err();
    assert!(!err.detail.contains("TOP-SECRET"));
    let err = validate_base_url("https://user:TOP-SECRET@host.example").unwrap_err();
    assert!(!err.detail.contains("TOP-SECRET"));
}

// cc-switch 导入的旧数据：地址/Key 在顶层而非 env
#[test]
fn Resolve_TopLevelFallback_010() {
    let settings = json!({
        "base_url": "https://relay.example.com/v1/",
        "apiKey": "sk-top"
    });
    let resolved = resolve_provider(None, &settings).expect("resolve");
    assert_eq!(resolved.base_url, "https://relay.example.com/v1");
    assert_eq!(resolved.api_key, "sk-top");
    assert_eq!(resolved.auth, AuthStyle::XApiKey, "no env name → x-api-key");
}

// 探测用的默认模型：取 ANTHROPIC_MODEL；anthropic 协议缺省用官方模型名，其余协议缺省为空
#[test]
fn Resolve_DefaultModel_011() {
    let anthropic = resolve_provider(None, &env_config(json!({ "ANTHROPIC_AUTH_TOKEN": "k" }))).unwrap();
    assert_eq!(anthropic.model, "claude-sonnet-4-6");
    let custom = resolve_provider(
        None,
        &env_config(json!({ "ANTHROPIC_AUTH_TOKEN": "k", "ANTHROPIC_MODEL": "claude-opus-4-7" })),
    )
    .unwrap();
    assert_eq!(custom.model, "claude-opus-4-7");
    let codex = resolve_provider(Some(&meta_with(None, Some("codex_oauth"))), &Value::Null).unwrap();
    assert_eq!(codex.model, "");
}

// 面板没有「完整 URL」开关：没设 isFullUrl 时，带 query 的地址按完整端点原样使用
// （拼接路径会把 query 挪到路径中间）；普通根地址照旧拼接
#[test]
fn Resolve_QueryUrlIsFullUrl_012() {
    let settings = env_config(json!({
        "ANTHROPIC_BASE_URL": "https://relay.example/v1/responses?api-version=2",
        "ANTHROPIC_AUTH_TOKEN": "k",
        "ANTHROPIC_MODEL": "m"
    }));
    let resolved = resolve_provider(Some(&meta_with(Some("openai_responses"), None)), &settings)
        .expect("query URL must resolve");
    assert_eq!(resolved.base_url, "https://relay.example/v1/responses?api-version=2");
    assert_eq!(
        generation_url(&resolved, "m", true).unwrap(),
        "https://relay.example/v1/responses?api-version=2"
    );
    assert_eq!(
        models_url(&resolved).unwrap(),
        "https://relay.example/v1/models?api-version=2"
    );

    let plain = resolve_provider(
        Some(&meta_with(Some("openai_responses"), None)),
        &env_config(json!({ "ANTHROPIC_BASE_URL": "https://api.openai.com", "ANTHROPIC_AUTH_TOKEN": "k" })),
    )
    .unwrap();
    assert!(!plain.is_full_url);
}

// ---------- generation_url ----------

fn resolved(protocol: ProviderProtocol, base_url: &str, full: bool) -> ResolvedProvider {
    ResolvedProvider {
        protocol,
        base_url: base_url.to_string(),
        api_key: "k".to_string(),
        auth: AuthStyle::Bearer,
        is_full_url: full,
        codex_fast_mode: false,
        model: "m".to_string(),
    }
}

// anthropic：{base}/v1/messages；base 已带 /v1 时不重复成 /v1/v1
#[test]
fn Generation_Anthropic_001() {
    assert_eq!(
        generation_url(
            &resolved(ProviderProtocol::Anthropic, "https://api.example.com", false),
            "claude-x",
            true
        )
        .unwrap(),
        "https://api.example.com/v1/messages"
    );
    assert_eq!(
        generation_url(
            &resolved(ProviderProtocol::Anthropic, "https://api.example.com/v1", false),
            "claude-x",
            true
        )
        .unwrap(),
        "https://api.example.com/v1/messages",
        "/v1/v1 collapses"
    );
}

// OpenAI Chat / Responses：{base}/v1/chat/completions、{base}/v1/responses
#[test]
fn Generation_OpenAi_002() {
    assert_eq!(
        generation_url(
            &resolved(ProviderProtocol::OpenAiChat, "https://api.openai.com", false),
            "gpt-x",
            true
        )
        .unwrap(),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        generation_url(
            &resolved(ProviderProtocol::OpenAiChat, "https://api.openai.com/v1", false),
            "gpt-x",
            true
        )
        .unwrap(),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        generation_url(
            &resolved(ProviderProtocol::OpenAiResponses, "https://api.openai.com/v1", false),
            "gpt-x",
            true
        )
        .unwrap(),
        "https://api.openai.com/v1/responses"
    );
}

// 用户把完整端点粘进 base 且没开「完整 URL」：不二次拼接
#[test]
fn Generation_BaseEndsWithEndpoint_003() {
    assert_eq!(
        generation_url(
            &resolved(
                ProviderProtocol::OpenAiChat,
                "https://relay.example.com/v1/chat/completions",
                false
            ),
            "gpt-x",
            true
        )
        .unwrap(),
        "https://relay.example.com/v1/chat/completions"
    );
    assert_eq!(
        generation_url(
            &resolved(
                ProviderProtocol::OpenAiResponses,
                "https://relay.example.com/v1/responses/",
                false
            ),
            "gpt-x",
            true
        )
        .unwrap(),
        "https://relay.example.com/v1/responses"
    );
}

// 「完整 URL」：地址原样使用
#[test]
fn Generation_FullUrl_004() {
    assert_eq!(
        generation_url(
            &resolved(
                ProviderProtocol::OpenAiResponses,
                "https://relay.example.com/custom/responses",
                true
            ),
            "gpt-x",
            true
        )
        .unwrap(),
        "https://relay.example.com/custom/responses"
    );
}

// Gemini Native：模型在路径里，流式用 :streamGenerateContent?alt=sse，非流式 :generateContent
#[test]
fn Generation_Gemini_005() {
    let r = resolved(
        ProviderProtocol::GeminiNative,
        "https://generativelanguage.googleapis.com/v1beta",
        false,
    );
    assert_eq!(
        generation_url(&r, "gemini-2.5-pro", true).unwrap(),
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse"
    );
    assert_eq!(
        generation_url(&r, "gemini-2.5-pro", false).unwrap(),
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:generateContent"
    );
    // 中转前缀 + 粘贴的 OpenAI 兼容后缀：剥后缀、保留前缀
    let relay = resolved(
        ProviderProtocol::GeminiNative,
        "https://proxy.example.com/google/v1beta/openai/chat/completions",
        false,
    );
    assert_eq!(
        generation_url(&relay, "gemini-2.5-flash", true).unwrap(),
        "https://proxy.example.com/google/v1beta/models/gemini-2.5-flash:streamGenerateContent?alt=sse"
    );
    // 资源名形式 models/xxx 只剥一层前缀
    let bare = resolved(ProviderProtocol::GeminiNative, "https://relay.example.com", false);
    assert_eq!(
        generation_url(&bare, "models/gemini-2.5-flash", true).unwrap(),
        "https://relay.example.com/v1beta/models/gemini-2.5-flash:streamGenerateContent?alt=sse"
    );
    // 缺模型 → 稳定错误码
    assert_eq!(
        generation_url(&r, "", true).unwrap_err().code,
        "provider.model_missing"
    );
}

// Gemini「完整 URL」：已是 models/*:generateContent 结构的按模型重写；不透明地址原样使用
#[test]
fn Generation_GeminiFullUrl_006() {
    let structured = resolved(
        ProviderProtocol::GeminiNative,
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:generateContent",
        true,
    );
    assert_eq!(
        generation_url(&structured, "gemini-2.5-flash", true).unwrap(),
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:streamGenerateContent?alt=sse"
    );
    let opaque = resolved(
        ProviderProtocol::GeminiNative,
        "https://relay.example.com/custom/generate-content",
        true,
    );
    assert_eq!(
        generation_url(&opaque, "gemini-2.5-pro", true).unwrap(),
        "https://relay.example.com/custom/generate-content?alt=sse"
    );
}

// Codex OAuth：固定后端地址
#[test]
fn Generation_CodexOauth_007() {
    let r = ResolvedProvider {
        protocol: ProviderProtocol::OpenAiResponses,
        base_url: "https://chatgpt.com/backend-api/codex".to_string(),
        api_key: String::new(),
        auth: AuthStyle::CodexOAuth,
        is_full_url: false,
        codex_fast_mode: false,
        model: "m".to_string(),
    };
    assert_eq!(
        generation_url(&r, "gpt-x", true).unwrap(),
        "https://chatgpt.com/backend-api/codex/responses"
    );
}

// ---------- 鉴权头 ----------

// 三种静态鉴权头
#[test]
fn Headers_StaticAuth_001() {
    let xapikey = ResolvedProvider {
        auth: AuthStyle::XApiKey,
        api_key: "sk-1".into(),
        ..resolved(ProviderProtocol::Anthropic, "https://a.example", false)
    };
    assert_eq!(auth_headers(&xapikey, None).unwrap(), vec![("x-api-key", "sk-1".to_string())]);

    let bearer = ResolvedProvider {
        auth: AuthStyle::Bearer,
        api_key: "sk-2".into(),
        ..resolved(ProviderProtocol::OpenAiChat, "https://a.example", false)
    };
    assert_eq!(
        auth_headers(&bearer, None).unwrap(),
        vec![("authorization", "Bearer sk-2".to_string())]
    );

    let google = ResolvedProvider {
        auth: AuthStyle::GoogleApiKey,
        api_key: "gk-3".into(),
        ..resolved(ProviderProtocol::GeminiNative, "https://a.example", false)
    };
    assert_eq!(auth_headers(&google, None).unwrap(), vec![("x-goog-api-key", "gk-3".to_string())]);
}

// Codex OAuth：Bearer access token + account id + originator/version；未登录时给稳定错误码
#[test]
fn Headers_CodexOauth_002() {
    let r = ResolvedProvider {
        auth: AuthStyle::CodexOAuth,
        api_key: String::new(),
        ..resolved(ProviderProtocol::OpenAiResponses, "https://chatgpt.com/backend-api/codex", false)
    };
    assert_eq!(
        auth_headers(&r, None).unwrap_err().code,
        "provider.codex_not_logged_in"
    );
    let headers = auth_headers(&r, Some(("ACCESS-TOKEN", "acct-123"))).unwrap();
    let map: BTreeSet<&( &str, String)> = headers.iter().collect();
    assert!(map.contains(&("authorization", "Bearer ACCESS-TOKEN".to_string())));
    assert!(map.contains(&("chatgpt-account-id", "acct-123".to_string())));
    assert!(map.contains(&("originator", "codex_cli_rs".to_string())));
    assert!(map.contains(&("version", "0.177.3".to_string())));
    assert_eq!(headers.len(), 4, "no stray headers");

    let direct = codex_oauth_headers("AT", "acct");
    assert_eq!(direct.len(), 4);
}

// ---------- 模型列表 ----------

// 模型列表地址：anthropic/openai 为 {base}/v1/models；Gemini 为 {base}/v1beta/models
#[test]
fn ModelsUrl_ByProtocol_001() {
    assert_eq!(
        models_url(&resolved(ProviderProtocol::Anthropic, "https://api.example.com", false)).unwrap(),
        "https://api.example.com/v1/models"
    );
    assert_eq!(
        models_url(&resolved(ProviderProtocol::OpenAiChat, "https://api.openai.com/v1", false)).unwrap(),
        "https://api.openai.com/v1/models"
    );
    assert_eq!(
        models_url(&resolved(
            ProviderProtocol::OpenAiResponses,
            "https://api.openai.com",
            false
        ))
        .unwrap(),
        "https://api.openai.com/v1/models"
    );
    assert_eq!(
        models_url(&resolved(
            ProviderProtocol::GeminiNative,
            "https://generativelanguage.googleapis.com/v1beta",
            false
        ))
        .unwrap(),
        "https://generativelanguage.googleapis.com/v1beta/models"
    );
}

// 完整 URL 模式：从端点地址推导模型地址；推不出时给稳定错误码而不是乱拼
#[test]
fn ModelsUrl_FullUrl_002() {
    assert_eq!(
        models_url(&resolved(
            ProviderProtocol::OpenAiResponses,
            "https://relay.example.com/custom/responses",
            true
        ))
        .unwrap(),
        "https://relay.example.com/custom/models"
    );
    assert_eq!(
        models_url(&resolved(
            ProviderProtocol::OpenAiChat,
            "https://relay.example.com/custom/chat/completions",
            true
        ))
        .unwrap(),
        "https://relay.example.com/custom/models"
    );
    let err = models_url(&resolved(
        ProviderProtocol::OpenAiResponses,
        "https://relay.example.com/custom/generate",
        true,
    ))
    .unwrap_err();
    assert_eq!(err.code, "provider.models_url_unavailable");
}

// Codex OAuth：固定模型列表地址（带 client_version）
#[test]
fn ModelsUrl_CodexOauth_003() {
    let r = ResolvedProvider {
        auth: AuthStyle::CodexOAuth,
        api_key: String::new(),
        ..resolved(ProviderProtocol::OpenAiResponses, "https://chatgpt.com/backend-api/codex", false)
    };
    assert_eq!(
        models_url(&r).unwrap(),
        "https://chatgpt.com/backend-api/codex/models?client_version=0.177.3"
    );
}

// 模型响应解析：OpenAI data[].id / Gemini models[].name / 根数组 / Codex models[].slug / items[].model
#[test]
fn ParseModels_Shapes_001() {
    assert_eq!(
        parse_model_list(&json!({ "data": [ {"id": "gpt-4"}, {"id": "gpt-4"}, {"id": "gpt-3.5"} ] })),
        vec!["gpt-3.5", "gpt-4"],
        "data[].id deduped and sorted"
    );
    assert_eq!(
        parse_model_list(&json!({ "models": [ {"name": "models/gemini-2.5-pro"}, {"name": "models/gemini-2.5-flash"} ] })),
        vec!["gemini-2.5-flash", "gemini-2.5-pro"],
        "Gemini resource names lose models/ prefix"
    );
    assert_eq!(parse_model_list(&json!([ {"id": "m-a"} ])), vec!["m-a"]);
    assert_eq!(
        parse_model_list(&json!({ "models": [ {"slug": "gpt-5.6-sol"}, {"slug": "gpt-5.6-luna"} ] })),
        vec!["gpt-5.6-luna", "gpt-5.6-sol"]
    );
    assert_eq!(parse_model_list(&json!({ "items": [ {"model": "m-1"} ] })), vec!["m-1"]);
    assert_eq!(
        parse_model_list(&json!({ "models": [ {"id": "by-id"}, {"name": "by-name"} ] })),
        vec!["by-id", "by-name"],
        "slug → id → name precedence per entry"
    );
}

// 模型响应解析：非字符串、空串、非对象输入都不得产生条目
#[test]
fn ParseModels_Junk_002() {
    assert!(parse_model_list(&json!({ "data": [ {"id": 42}, {"id": ""}, "str", null ] })).is_empty());
    assert!(parse_model_list(&json!("oops")).is_empty());
    assert!(parse_model_list(&Value::Null).is_empty());
    assert!(parse_model_list(&json!({})).is_empty());
}

// ---------- 错误类型 ----------

// 稳定错误码可转 anyhow（命令层统一错误通道），Display 只含 code
#[test]
fn ProviderError_Display_001() {
    let err = ProviderError::new("provider.base_url_invalid", "scheme must be http or https");
    assert!(err.to_string().contains("provider.base_url_invalid"));
}
