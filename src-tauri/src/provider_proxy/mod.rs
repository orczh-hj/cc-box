//! Provider 本地代理：把 Claude Code 发出的 Anthropic Messages 请求转换成上游协议。
//!
//! 只做协议转换与转发，不保存 Provider 业务状态；真实上游地址 / Key 来自激活快照。
//! 只绑定 `127.0.0.1`，由设备级 Broker 进程持有（一台电脑只有一个，端口跨重启稳定）。
//!
//! - `routes`：激活快照、能力令牌、版本淘汰、重启恢复
//! - `forward`：上游请求与流桥接
//! - `server`：loopback HTTP 服务
//! - `transform`：Messages ↔ Chat / Responses / Gemini 的纯转换

pub mod forward;
pub mod probe;
pub mod routes;
pub mod runtime;
pub mod server;
pub mod transform;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::codex_oauth::CodexOAuthManager;
use crate::provider_protocol::{resolve_provider, ProviderError, ResolvedProvider};
use crate::providers::{resolve_effective, ProvidersConfig};

pub use routes::{ActivationSnapshot, ProxyRoute};
pub use server::ProxyCore;

pub const STATE_FILE: &str = "provider_proxy_state.json";
/// 每个上游主机走得通的路（直连 / 系统代理），跨重启保留
pub const ROUTES_FILE: &str = "provider_proxy_routes.json";
/// 请求体上限（带图片 / 大工具 schema 的 Claude Code 请求可以很大）
pub const MAX_REQUEST_BYTES: usize = 32 * 1024 * 1024;
/// 首次启动由系统分配端口；之后每次重启都重绑上次写入 Claude settings 的那个端口
pub const BIND_RETRY: Duration = Duration::from_secs(3);

pub mod codes {
    pub const PORT_UNAVAILABLE: &str = "provider.proxy_port_unavailable";
    pub const PROVIDER_NOT_FOUND: &str = "provider.not_found";
}

/// 启动选项（生产用 `ProxyOptions::production()`，测试可收紧）
#[derive(Debug, Clone)]
pub struct ProxyOptions {
    /// 重绑上次端口时的等待上限
    pub bind_retry: Duration,
    pub max_body: usize,
    /// 测试用：Codex 后端地址覆盖
    pub codex_backend: Option<String>,
}

impl ProxyOptions {
    pub fn production() -> Self {
        Self {
            bind_retry: BIND_RETRY,
            max_body: MAX_REQUEST_BYTES,
            codex_backend: None,
        }
    }
}

/// Broker 重启后，用 providers.json 里的当前配置重建某 Provider 的快照
pub type SnapshotRebuild = Arc<dyn Fn(&str, &str) -> Option<ActivationSnapshot> + Send + Sync>;

/// 由 Provider 配置算出一次激活的快照（Broker 里激活与重启恢复共用）
pub fn build_activation_snapshot(config: &ProvidersConfig, provider_id: &str) -> Result<ActivationSnapshot, ProviderError> {
    let provider = config
        .providers
        .iter()
        .find(|p| p.id == provider_id)
        .ok_or_else(|| ProviderError::new(codes::PROVIDER_NOT_FOUND, "provider not found"))?;
    let meta = provider.meta.clone();
    let effective = resolve_effective(&config.common_config, provider);
    let resolved: ResolvedProvider = resolve_provider(meta.as_ref(), &effective)?;
    let config_digest = routes::config_digest(meta.as_ref(), &effective);
    Ok(ActivationSnapshot {
        provider_id: provider_id.to_string(),
        resolved,
        config_digest,
    })
}

/// 运行中的本地代理
pub struct ProviderProxy {
    core: Arc<ProxyCore>,
    addr: SocketAddr,
    state_path: PathBuf,
    server: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl std::fmt::Debug for ProviderProxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderProxy")
            .field("addr", &self.addr)
            .field("state_path", &self.state_path)
            .finish()
    }
}

impl ProviderProxy {
    /// 生产入口：读配置目录里的运行文件，恢复上次的端口与路由
    pub async fn start(
        config_dir: impl AsRef<Path>,
        codex: Option<Arc<CodexOAuthManager>>,
    ) -> Result<Self, ProviderError> {
        let rebuild: SnapshotRebuild = Arc::new(|provider_id, _digest| {
            let config = crate::providers::get_providers_config().ok()?;
            build_activation_snapshot(&config, provider_id).ok()
        });
        Self::start_with(config_dir, codex, rebuild, ProxyOptions::production()).await
    }

    /// 可注入重建逻辑与启动选项（测试用）
    pub async fn start_with(
        config_dir: impl AsRef<Path>,
        codex: Option<Arc<CodexOAuthManager>>,
        rebuild: SnapshotRebuild,
        options: ProxyOptions,
    ) -> Result<Self, ProviderError> {
        let state_path = config_dir.as_ref().join(STATE_FILE);
        let persisted = load_state(&state_path);
        let preferred = persisted.as_ref().map_or(0, |state| state.port);
        // 端口被占就明确失败：换端口会让 Claude settings 里的地址全部失效
        let (listener, port) = bind_listener(preferred, options.bind_retry).await?;
        crate::remote_server::clear_socket_inherit(&listener);
        let addr = listener.local_addr().map_err(|e| ProviderError::new(codes::PORT_UNAVAILABLE, e.to_string()))?;

        let mut routes = routes::RouteTable::new(port);
        let (persisted_count, live, stale) = match persisted.filter(|state| state.port == port) {
            Some(state) => {
                let before = state.routes.len();
                routes = routes::RouteTable::restore(state, |provider_id, digest| rebuild(provider_id, digest));
                let (live, stale) = routes.counts();
                (before, live, stale)
            }
            None => (0, 0, 0),
        };

        let core = Arc::new(ProxyCore {
            routes: parking_lot::Mutex::new(routes),
            clients: forward::UpstreamClients::with_options(
                options.codex_backend.clone(),
                Some(config_dir.as_ref().join(ROUTES_FILE)),
            ),
            codex,
        });
        let app = server::router(Arc::clone(&core), options.max_body);
        let server = tokio::spawn(async move {
            if let Err(e) = axum::serve(listener, app).await {
                log::error!("[provider-proxy] server stopped: {e}");
            }
        });
        log::info!(
            "[provider-proxy] listening on {addr} (restored {persisted_count} route(s): {live} usable, {stale} stale)"
        );
        Ok(Self {
            core,
            addr,
            state_path,
            server: tokio::sync::Mutex::new(Some(server)),
        })
    }

    /// 端口（日志 / 诊断用；非测试构建里暂无调用方）
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn listener_addr(&self) -> SocketAddr {
        self.addr
    }

    /// 新激活一个 Provider 的快照，返回写进 Claude settings 的运行时投影
    pub async fn activate(&self, snapshot: ActivationSnapshot) -> Result<ProxyRoute, ProviderError> {
        let route = self.core.routes.lock().activate(snapshot);
        self.persist()?;
        Ok(route)
    }

    /// 撤销 Provider 的全部路由（删除 Provider 时调用）
    pub fn revoke_provider(&self, provider_id: &str) -> usize {
        let count = self.core.routes.lock().revoke_provider(provider_id);
        if count > 0 {
            if let Err(e) = self.persist() {
                log::error!("[provider-proxy] failed to persist runtime state: {e}");
            }
        }
        count
    }

    /// 代理持有的 ChatGPT 登录管理器（Codex 模型列表 / 连接测试共用）
    pub fn codex(&self) -> Option<Arc<CodexOAuthManager>> {
        self.core.codex.clone()
    }

    /// 上游客户端（拉模型列表 / 测连接与转发共用同一套）
    pub(crate) fn clients(&self) -> &forward::UpstreamClients {
        &self.core.clients
    }

    fn persist(&self) -> Result<(), ProviderError> {
        let state = self.core.routes.lock().to_persisted();
        let content = serde_json::to_string_pretty(&state)
            .map_err(|e| ProviderError::new("provider.proxy_state_failed", e.to_string()))?;
        if let Some(parent) = self.state_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        crate::providers::write_file_atomic(&self.state_path, &content)
            .map_err(|e| ProviderError::new("provider.proxy_state_failed", e.to_string()))
    }

    /// 停止服务并释放端口（Broker 随进程退出释放；测试显式调用）
    #[cfg_attr(not(test), allow(dead_code))]
    pub async fn shutdown(&self) {
        if let Some(server) = self.server.lock().await.take() {
            server.abort();
            // abort 只是请求取消；等 serve 的 future 真正 drop，listener 才关闭
            let _ = tokio::time::timeout(Duration::from_secs(2), server).await;
        }
    }
}

/// 绑定 loopback 端口。`preferred == 0` 让系统分配；否则在 `retry` 内反复尝试原端口，
/// 仍被占用就返回稳定错误码——不换端口
async fn bind_listener(preferred: u16, retry: Duration) -> Result<(tokio::net::TcpListener, u16), ProviderError> {
    let addr = SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, preferred));
    let unavailable = || {
        ProviderError::new(
            codes::PORT_UNAVAILABLE,
            format!("127.0.0.1:{preferred} is taken; free it or restart CC-Box"),
        )
    };
    if preferred == 0 {
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|e| ProviderError::new(codes::PORT_UNAVAILABLE, e.to_string()))?;
        let port = listener
            .local_addr()
            .map_err(|e| ProviderError::new(codes::PORT_UNAVAILABLE, e.to_string()))?
            .port();
        return Ok((listener, port));
    }
    let deadline = tokio::time::Instant::now() + retry;
    loop {
        match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => return Ok((listener, preferred)),
            Err(_) if tokio::time::Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            Err(_) => return Err(unavailable()),
        }
    }
}

fn load_state(path: &Path) -> Option<routes::PersistedState> {
    let raw = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&raw) {
        Ok(state) => Some(state),
        Err(e) => {
            log::warn!("[provider-proxy] runtime state unreadable, starting fresh: {e}");
            None
        }
    }
}
