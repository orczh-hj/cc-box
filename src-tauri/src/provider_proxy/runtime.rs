//! 代理运行时：Broker 进程里的单例（本地代理 + ChatGPT 登录管理器），
//! 以及 GUI ↔ Broker 之间与 Provider 代理相关的操作入口。
//!
//! 单点执行：路由的建立 / 撤销、探测（拉模型列表 / 测连接）、ChatGPT 登录都只在 Broker 里做；
//! GUI（桌面窗口 / 远程 Web UI 的触发器）经 `broker_client` 的管理 IPC 调用。
//! 旧版 Broker 不认识这些操作：收到后直接断开管理连接，GUI 据此给出「需要重启 CC-Box」的明确提示，
//! 绝不回退成直连非 Anthropic 上游。

use std::sync::Arc;

use tokio::sync::OnceCell;

use super::forward::UpstreamClients;
use super::probe::{fetch_models, test_connection};
use super::{build_activation_snapshot, ActivationSnapshot, ProviderProxy, ProxyRoute};
use crate::codex_oauth::{CodexOAuthManager, OAuthEndpoints};
use crate::gateway_proto::{BrokerOp, BrokerPayload, ProbeKind};
use crate::provider_protocol::ProviderError;

static RUNTIME: OnceCell<Arc<ProviderProxy>> = OnceCell::const_new();

pub mod codes {
    pub const BROKER_UNSUPPORTED: &str = "provider.proxy_broker_unsupported";
    pub const BROKER_UNAVAILABLE: &str = "provider.proxy_broker_unavailable";
    pub const BROKER_ERROR: &str = "provider.proxy_broker_error";
    pub const CONFIG_UNREADABLE: &str = "provider.config_unreadable";
}

/// Broker：启动或取回已启动的代理（幂等）。端口被占时返回稳定错误码，下次调用会重试
pub async fn ensure_started() -> Result<Arc<ProviderProxy>, ProviderError> {
    if let Some(proxy) = RUNTIME.get() {
        return Ok(Arc::clone(proxy));
    }
    let config_dir = crate::store::get_gui_config_dir()
        .map_err(|e| ProviderError::new(codes::CONFIG_UNREADABLE, e.to_string()))?;
    let codex = Arc::new(CodexOAuthManager::load(config_dir.clone(), OAuthEndpoints::production()));
    RUNTIME
        .get_or_try_init(|| async {
            ProviderProxy::start(config_dir, Some(codex))
                .await
                .map(Arc::new)
        })
        .await
        .map(Arc::clone)
}

/// 该管理操作是否属于代理 / ChatGPT 登录（由本模块在 Broker 里执行）
pub fn handles(op: &BrokerOp) -> bool {
    matches!(
        op,
        BrokerOp::ProviderProxyActivate { .. }
            | BrokerOp::ProviderProxyRevoke { .. }
            | BrokerOp::ProviderProbe { .. }
            | BrokerOp::CodexOauthStatus
            | BrokerOp::CodexOauthStart { .. }
            | BrokerOp::CodexOauthPoll { .. }
            | BrokerOp::CodexOauthCancel { .. }
            | BrokerOp::CodexOauthLogout
            | BrokerOp::CodexOauthUsage
    )
}

fn load_config() -> Result<crate::providers::ProvidersConfig, ProviderError> {
    crate::providers::get_providers_config().map_err(|e| ProviderError::new(codes::CONFIG_UNREADABLE, e.to_string()))
}

fn snapshot_of(provider_id: &str) -> Result<ActivationSnapshot, ProviderError> {
    build_activation_snapshot(&load_config()?, provider_id)
}

/// Broker：执行代理 / ChatGPT 登录类管理操作（单一实现）
pub async fn control(op: BrokerOp) -> Result<Option<BrokerPayload>, ProviderError> {
    match op {
        BrokerOp::ProviderProxyActivate { provider_id } => {
            let snapshot = snapshot_of(&provider_id)?;
            if !snapshot.resolved.protocol.needs_proxy() {
                return Err(ProviderError::new(
                    "provider.not_supported",
                    "this provider talks to Anthropic directly and needs no proxy",
                ));
            }
            let route = ensure_started().await?.activate(snapshot).await?;
            Ok(Some(BrokerPayload::ProviderProxyRoute {
                base_url: route.base_url,
                local_token: route.local_token,
            }))
        }
        BrokerOp::ProviderProxyRevoke { provider_id } => {
            if let Some(proxy) = RUNTIME.get() {
                proxy.revoke_provider(&provider_id);
            }
            Ok(None)
        }
        BrokerOp::ProviderProbe { provider_id, kind } => {
            let snapshot = snapshot_of(&provider_id)?;
            let proxy = ensure_started().await?;
            let clients: &UpstreamClients = proxy.clients();
            let codex = proxy.codex();
            Ok(Some(match kind {
                ProbeKind::Models => BrokerPayload::Models {
                    models: fetch_models(clients, &snapshot.resolved, codex.as_deref()).await?,
                },
                ProbeKind::TestConnection => {
                    let outcome = test_connection(clients, &snapshot, codex.as_deref()).await;
                    BrokerPayload::TestConnection {
                        success: outcome.success,
                        code: outcome.code,
                        detail: outcome.detail,
                        latency_ms: outcome.latency_ms,
                    }
                }
            }))
        }
        BrokerOp::CodexOauthStatus => codex_status(None),
        BrokerOp::CodexOauthStart { risk_version } => {
            let codex = require_codex().await?;
            let started = codex
                .start_browser_flow(risk_version)
                .await
                .map_err(|e| ProviderError::new(e.code, e.detail))?;
            Ok(Some(BrokerPayload::CodexOauth {
                status: codex.public_status(),
                started: Some(crate::gateway_proto::CodexOauthStarted {
                    flow_id: started.flow_id,
                    authorization_url: started.authorization_url,
                    expires_at_ms: started.expires_at_ms,
                }),
            }))
        }
        BrokerOp::CodexOauthPoll { flow_id } => {
            let codex = require_codex().await?;
            let status = codex
                .poll_flow(&flow_id)
                .await
                .map_err(|e| ProviderError::new(e.code, e.detail))?;
            Ok(Some(BrokerPayload::CodexOauth { status, started: None }))
        }
        BrokerOp::CodexOauthCancel { flow_id } => {
            if let Some(codex) = RUNTIME.get().and_then(|proxy| proxy.codex()) {
                codex.cancel_flow(&flow_id).await;
            }
            codex_status(None)
        }
        BrokerOp::CodexOauthLogout => {
            let codex = require_codex().await?;
            codex.logout().await.map_err(|e| ProviderError::new(e.code, e.detail))?;
            codex_status(Some(&codex))
        }
        // ChatGPT 订阅额度：在这里取 access token（必要时刷新），拿去查上游。
        // 未登录不是错误：卡片本来就显示「未登录」，额度按「不支持」处理、不出行
        BrokerOp::CodexOauthUsage => {
            let codex = require_codex().await?;
            let result = match codex.access_context().await {
                Ok(access) => {
                    crate::provider_usage::query_codex_quota(&access.access_token, &access.account_id)
                        .await
                        // 瞬时失败在 Broker IPC 里也只能变成一个结果：带瞬时标记码，
                        // GUI 侧据此让命令 reject（前端保留上次成功值）
                        .unwrap_or_else(|_| crate::provider_usage::transient_result())
                }
                Err(e) if e.code == "codex_oauth.not_logged_in" => {
                    crate::provider_usage::UsageResult::unsupported()
                }
                Err(e) => crate::provider_usage::UsageResult::failed("codex_oauth.token_invalid", e.detail),
            };
            Ok(Some(BrokerPayload::Usage { result }))
        }
        _ => Err(ProviderError::new(codes::BROKER_ERROR, "not a provider-proxy operation")),
    }
}

async fn require_codex() -> Result<Arc<CodexOAuthManager>, ProviderError> {
    ensure_started()
        .await?
        .codex()
        .ok_or_else(|| ProviderError::new(codes::BROKER_ERROR, "ChatGPT sign-in is not available"))
}

fn codex_status(codex: Option<&CodexOAuthManager>) -> Result<Option<BrokerPayload>, ProviderError> {
    let status = match codex {
        Some(codex) => codex.public_status(),
        None => RUNTIME
            .get()
            .and_then(|proxy| proxy.codex())
            .map(|codex| codex.public_status())
            .unwrap_or(crate::codex_oauth::CodexOAuthPublicStatus {
                logged_in: false,
                needs_relogin: false,
                account_id: None,
                workspace_id: None,
                email: None,
                authenticated_at_ms: None,
                flow: None,
            }),
    };
    Ok(Some(BrokerPayload::CodexOauth { status, started: None }))
}

// ---------- GUI 侧 ----------

/// Broker 管理操作的错误文本 → 稳定错误码。Broker 侧的错误形如 `code: detail`；
/// 连接被直接断开说明对面是不认识该操作的旧版 Broker
fn classify_broker_error(message: String) -> ProviderError {
    const KNOWN: &[&str] = &[
        super::codes::PORT_UNAVAILABLE,
        super::codes::PROVIDER_NOT_FOUND,
        "provider.not_supported",
        "provider.base_url_missing",
        "provider.base_url_invalid",
        "provider.api_key_missing",
        "provider.codex_not_logged_in",
        codes::CONFIG_UNREADABLE,
        "provider.proxy_state_failed",
        "codex_oauth.risk_not_confirmed",
        "codex_oauth.callback_port_busy",
        "codex_oauth.flow_expired",
        "codex_oauth.flow_not_found",
        "codex_oauth.denied",
        "codex_oauth.token_exchange_failed",
        "codex_oauth.token_invalid",
        "codex_oauth.network_error",
        "codex_oauth.refresh_token_rejected",
        "codex_oauth.not_logged_in",
        "codex_oauth.store_failed",
    ];
    if message.contains("closed admin connection") {
        return ProviderError::new(codes::BROKER_UNSUPPORTED, "the running CC-Box background service predates provider proxying; restart CC-Box");
    }
    if message.contains("broker unavailable") || message.contains("background broker is stopped") || message.contains("broker admin timeout") {
        return ProviderError::new(codes::BROKER_UNAVAILABLE, "the CC-Box background service is not running");
    }
    if let Some((code, detail)) = message.split_once(": ") {
        if KNOWN.contains(&code) {
            return ProviderError::new(
                KNOWN.iter().copied().find(|k| *k == code).unwrap_or(codes::BROKER_ERROR),
                detail,
            );
        }
    }
    ProviderError::new(codes::BROKER_ERROR, message)
}

async fn admin_payload(op: BrokerOp) -> Result<BrokerPayload, ProviderError> {
    crate::broker_client::control_payload(op)
        .await
        .map_err(classify_broker_error)?
        .ok_or_else(|| ProviderError::new(codes::BROKER_UNSUPPORTED, "the running CC-Box background service predates provider proxying; restart CC-Box"))
}

/// GUI：为一个需要本地代理的 Provider 申请路由（Broker 建立激活快照后返回运行时投影）
pub async fn request_route(provider_id: &str) -> Result<ProxyRoute, ProviderError> {
    match admin_payload(BrokerOp::ProviderProxyActivate {
        provider_id: provider_id.to_string(),
    })
    .await?
    {
        BrokerPayload::ProviderProxyRoute { base_url, local_token } => Ok(ProxyRoute { base_url, local_token }),
        _ => Err(ProviderError::new(codes::BROKER_ERROR, "unexpected broker response")),
    }
}

/// GUI：请 Broker 代为探测（拉模型列表 / 测连接）
pub async fn request_probe(provider_id: &str, kind: ProbeKind) -> Result<BrokerPayload, ProviderError> {
    admin_payload(BrokerOp::ProviderProbe {
        provider_id: provider_id.to_string(),
        kind,
    })
    .await
}

/// GUI：ChatGPT 登录操作
pub async fn request_codex(op: BrokerOp) -> Result<BrokerPayload, ProviderError> {
    admin_payload(op).await
}

/// Provider 被删除：通知 Broker 撤销它的全部路由（尽力而为，Broker 不在线时由重启恢复兜底）
pub async fn revoke_route(provider_id: &str) {
    let _ = crate::broker_client::control_payload(BrokerOp::ProviderProxyRevoke {
        provider_id: provider_id.to_string(),
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    // 旧版 Broker 不认识新操作时直接断开管理连接；Broker 不可用 / 被用户停掉各有稳定错误码；
    // Broker 侧的错误文本（`code: detail`）还原成同样的错误码，其余归为 broker_error
    #[test]
    fn ProviderProxy_BrokerErrors_001() {
        assert_eq!(classify_broker_error("broker closed admin connection".into()).code, codes::BROKER_UNSUPPORTED);
        assert_eq!(classify_broker_error("broker unavailable".into()).code, codes::BROKER_UNAVAILABLE);
        assert_eq!(classify_broker_error("background broker is stopped".into()).code, codes::BROKER_UNAVAILABLE);

        let port = classify_broker_error("provider.proxy_port_unavailable: 127.0.0.1:43123 is taken".into());
        assert_eq!(port.code, super::super::codes::PORT_UNAVAILABLE);
        assert!(port.detail.contains("43123"));
        let oauth = classify_broker_error("codex_oauth.callback_port_busy: cannot listen on 127.0.0.1:1455".into());
        assert_eq!(oauth.code, "codex_oauth.callback_port_busy");

        let other = classify_broker_error("something else went wrong".into());
        assert_eq!(other.code, codes::BROKER_ERROR);
        assert_eq!(other.detail, "something else went wrong");
    }
}
