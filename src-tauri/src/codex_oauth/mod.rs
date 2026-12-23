//! 单账号 Codex（ChatGPT 订阅）OAuth 管理器。
//!
//! Claude Code 要用 ChatGPT 订阅的模型，需要拿 OpenAI 的 access token 调 Codex 后端。
//! 登录走浏览器授权码 + PKCE + `localhost:1455` 回调（与官方 Codex 客户端同一流程，
//! 不依赖 Codex CLI）。只有 Broker 进程持有一个管理器实例；GUI 经 IPC 触发。
//!
//! - `browser`：授权地址、回调校验、回调服务
//! - `token`：换 token / 刷新、身份解析、永久失效判定
//! - `store`：落盘（`~/.cc-box/codex_oauth_auth.json`）
//!
//! 安全约束：access token 只在内存；refresh / id token 只落 CC-Box 私有文件；
//! 任何令牌、授权码、PKCE verifier 都不进公开状态、错误详情与日志。

pub mod browser;
pub mod store;
pub mod token;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex as SyncMutex;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex as AsyncMutex;

// 这两个 re-export 只有测试经 `crate::codex_oauth::…` 路径引用
#[cfg_attr(not(test), allow(unused_imports))]
pub use browser::{authorize_url, parse_callback};
pub use store::StoredAccount;
pub use token::OAuthEndpoints;

/// 风险提示版本：面板不再要求勾选确认，但仍回传它——提示有实质变化时递增，旧前端即被拒绝启动。
/// 启动登录必须带上与当前版本一致的 `risk_version`
pub const CODEX_OAUTH_RISK_VERSION: u32 = 1;
/// 回调固定端口：`redirect_uri` 是注册在 OpenAI 那边的常量，不能改
pub const CODEX_OAUTH_CALLBACK_PORT: u16 = 1455;
/// 登录流程有效期
pub const CODEX_OAUTH_FLOW_LIFETIME: Duration = Duration::from_secs(900);
/// access token 距过期不足这个时间就提前刷新
const REFRESH_BUFFER_MS: i64 = 60_000;

/// 稳定错误码（前端按 locale 渲染）
pub mod codes {
    pub const RISK_NOT_CONFIRMED: &str = "codex_oauth.risk_not_confirmed";
    pub const CALLBACK_PORT_BUSY: &str = "codex_oauth.callback_port_busy";
    pub const FLOW_EXPIRED: &str = "codex_oauth.flow_expired";
    pub const FLOW_NOT_FOUND: &str = "codex_oauth.flow_not_found";
    pub const DENIED: &str = "codex_oauth.denied";
    pub const TOKEN_EXCHANGE_FAILED: &str = "codex_oauth.token_exchange_failed";
    pub const TOKEN_INVALID: &str = "codex_oauth.token_invalid";
    pub const NETWORK_ERROR: &str = "codex_oauth.network_error";
    pub const REFRESH_TOKEN_REJECTED: &str = "codex_oauth.refresh_token_rejected";
    pub const NOT_LOGGED_IN: &str = "codex_oauth.not_logged_in";
    pub const STORE_FAILED: &str = "codex_oauth.store_failed";
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthError {
    pub code: &'static str,
    pub detail: String,
}

impl OAuthError {
    pub(crate) fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl std::fmt::Display for OAuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for OAuthError {}

/// 登录流程走到哪一步。前端据此换提示：「等你在浏览器里授权」还是「授权已收到，正在连接 OpenAI」
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowPhase {
    /// 等浏览器回调
    Authorizing,
    /// 授权码已收到，正在换 token（网络不通时会在这里重试）
    Exchanging,
}

/// 进行中的登录流程（公开信息）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowInfo {
    pub id: String,
    pub expires_at_ms: i64,
    /// 缺省（旧 Broker）按「等授权」理解
    #[serde(default = "FlowPhase::default")]
    pub phase: FlowPhase,
}

impl Default for FlowPhase {
    fn default() -> Self {
        FlowPhase::Authorizing
    }
}

/// 换 token 遇到网络不通时的重试间隔。用户多半是「刚打开代理」，不用太密；
/// 授权码在上游的有效期通常 10 分钟，流程寿命内一直重试到它结束
const EXCHANGE_RETRY_INTERVAL: Duration = Duration::from_secs(3);

/// 公开状态：可下发到远程 Web UI，不含任何令牌
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodexOAuthPublicStatus {
    pub logged_in: bool,
    /// 刷新令牌被明确拒绝，需要重新登录（账号仍保留）
    pub needs_relogin: bool,
    /// 本地稳定账号 UUID（与 `meta.authBinding.accountId` 对应）
    pub account_id: Option<String>,
    /// ChatGPT 工作区 ID（上游 `chatgpt-account-id`）
    pub workspace_id: Option<String>,
    pub email: Option<String>,
    pub authenticated_at_ms: Option<i64>,
    pub flow: Option<FlowInfo>,
}

/// 启动登录流程的结果：`authorization_url` 由前端在浏览器打开
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserFlowStarted {
    pub flow_id: String,
    pub authorization_url: String,
    pub expires_at_ms: i64,
}

/// 一次请求要用的 Codex 身份（仅 Broker 内部传递，Debug 脱敏）
#[derive(Clone, PartialEq, Eq)]
pub struct CodexAccessContext {
    pub access_token: String,
    /// 上游 `chatgpt-account-id`
    pub account_id: String,
}

impl std::fmt::Debug for CodexAccessContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CodexAccessContext")
            .field("access_token", &"***(redacted)")
            .field("account_id", &self.account_id)
            .finish()
    }
}

struct CachedAccess {
    token: String,
    expires_at_ms: i64,
}

struct FlowHandle {
    id: String,
    expires_at_ms: i64,
    abort: tokio::task::AbortHandle,
    stop: tokio::sync::watch::Sender<bool>,
}

#[derive(Default)]
struct State {
    account: Option<StoredAccount>,
    access: Option<CachedAccess>,
    needs_relogin: bool,
    flow: Option<FlowHandle>,
    /// 进行中流程的阶段（换 token 时网络不通会停留一阵，前端据此换提示）
    flow_phase: FlowPhase,
    /// 已结束流程的结果，供轮询方取一次：(flow_id, 错误)
    finished_flow: Option<(String, Option<OAuthError>)>,
}

struct Inner {
    store_path: PathBuf,
    endpoints: OAuthEndpoints,
    http: token::HttpClients,
    state: AsyncMutex<State>,
    /// 串行化网络刷新（单飞）；状态锁不跨网络，见 `access_context_at`
    refresh_lock: AsyncMutex<()>,
    public: SyncMutex<CodexOAuthPublicStatus>,
}

/// 单账号 Codex OAuth 管理器。所有方法 `&self`，可放 `Arc` 里跨任务共享
#[derive(Clone)]
pub struct CodexOAuthManager(Arc<Inner>);

impl std::fmt::Debug for CodexOAuthManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CodexOAuthManager")
            .field("store_path", &self.0.store_path)
            .finish()
    }
}

impl CodexOAuthManager {
    /// 从配置目录加载已保存的登录。文件缺失视为未登录；文件损坏时告警并视为未登录，不删文件
    pub fn load(config_dir: impl AsRef<Path>, endpoints: OAuthEndpoints) -> Self {
        let store_path = config_dir.as_ref().join(store::STORE_FILE);
        let account = match store::load(&store_path) {
            Ok(account) => account,
            Err(e) => {
                log::warn!("[codex-oauth] stored login unreadable: {e}");
                None
            }
        };
        let state = State {
            account,
            ..Default::default()
        };
        let public = public_status_of(&state);
        Self(Arc::new(Inner {
            store_path,
            endpoints,
            http: token::HttpClients::new(),
            state: AsyncMutex::new(state),
            refresh_lock: AsyncMutex::new(()),
            public: SyncMutex::new(public),
        }))
    }

    /// 登录文件路径（测试断言落盘内容用）
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn store_path(&self) -> &Path {
        &self.0.store_path
    }

    /// 公开状态（同步读，不等待正在进行的网络刷新）
    pub fn public_status(&self) -> CodexOAuthPublicStatus {
        self.0.public.lock().clone()
    }

    fn publish(&self, state: &State) {
        *self.0.public.lock() = public_status_of(state);
    }

    fn now_ms(&self) -> i64 {
        chrono::Utc::now().timestamp_millis()
    }

    /// 启动浏览器登录（固定回调端口 1455、15 分钟有效）
    pub async fn start_browser_flow(&self, risk_version: u32) -> Result<BrowserFlowStarted, OAuthError> {
        self.start_browser_flow_at(risk_version, CODEX_OAUTH_CALLBACK_PORT, CODEX_OAUTH_FLOW_LIFETIME)
            .await
    }

    /// 启动浏览器登录（可指定端口与有效期，测试用）。同一时间只有一个流程，新的顶掉旧的
    pub async fn start_browser_flow_at(
        &self,
        risk_version: u32,
        port: u16,
        lifetime: Duration,
    ) -> Result<BrowserFlowStarted, OAuthError> {
        if risk_version != CODEX_OAUTH_RISK_VERSION {
            return Err(OAuthError::new(
                codes::RISK_NOT_CONFIRMED,
                "the risk notice was not acknowledged for the current version",
            ));
        }
        let mut state = self.0.state.lock().await;
        if let Some(previous) = state.flow.take() {
            stop_flow(&previous);
        }
        state.finished_flow = None;
        state.flow_phase = FlowPhase::Authorizing;
        // 先绑定端口再改状态：被别的程序占用就明确失败，不换端口、不打扰占用者
        let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|_| {
                OAuthError::new(
                    codes::CALLBACK_PORT_BUSY,
                    format!("cannot listen on 127.0.0.1:{port} for the login callback"),
                )
            })?;
        crate::remote_server::clear_socket_inherit(&listener);

        let flow_id = uuid::Uuid::new_v4().simple().to_string();
        let verifier = random_secret();
        let state_param = random_secret();
        let authorization_url = authorize_url(&verifier, &state_param, &self.0.endpoints);
        let expires_at_ms = self.now_ms() + lifetime.as_millis() as i64;

        let (callback_tx, mut callback_rx) = tokio::sync::mpsc::unbounded_channel();
        let router = browser::callback_router(state_param, callback_tx);
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);
        let (stop_tx, mut stop_rx) = tokio::sync::watch::channel(false);

        let inner = self.0.clone();
        let task_flow_id = flow_id.clone();
        let task = tokio::spawn(async move {
            // 流程的截止时刻：等回调的超时与换 token 的重试上限共用同一个
            let deadline = Instant::now() + lifetime;
            let server = tokio::spawn(async move {
                let _ = axum::serve(listener, router)
                    .with_graceful_shutdown(async move {
                        let _ = shutdown_rx.changed().await;
                    })
                    .await;
            });
            let outcome: Option<OAuthError> = tokio::select! {
                callback = callback_rx.recv() => match callback {
                    // 回调一到就不再接新连接：授权码只能用一次
                    Some(Ok(code)) => {
                        let _ = shutdown_tx.send(true);
                        inner.finish_login(&task_flow_id, &code, &verifier, deadline).await
                    }
                    // 用户在授权页点了拒绝
                    Some(Err(_)) => {
                        let _ = shutdown_tx.send(true);
                        Some(OAuthError::new(codes::DENIED, "authorization was denied in the browser"))
                    }
                    None => None,
                },
                _ = tokio::time::sleep(lifetime) => {
                    let _ = shutdown_tx.send(true);
                    Some(OAuthError::new(codes::FLOW_EXPIRED, "the login flow timed out"))
                },
                // 被新的登录顶掉或用户取消：流程静默作废
                _ = stop_rx.changed() => {
                    let _ = shutdown_tx.send(true);
                    None
                }
            };
            server.abort();
            if let Some(error) = outcome {
                inner.finish_flow_with_error(&task_flow_id, error).await;
            }
        });

        state.flow = Some(FlowHandle {
            id: flow_id.clone(),
            expires_at_ms,
            abort: task.abort_handle(),
            stop: stop_tx,
        });
        self.publish(&state);
        Ok(BrowserFlowStarted {
            flow_id,
            authorization_url,
            expires_at_ms,
        })
    }

    /// 轮询登录流程：仍在进行返回当前状态；成功返回已登录状态；失败返回一次错误码
    pub async fn poll_flow(&self, flow_id: &str) -> Result<CodexOAuthPublicStatus, OAuthError> {
        let mut state = self.0.state.lock().await;
        if state.flow.as_ref().is_some_and(|f| f.id == flow_id) {
            return Ok(public_status_of(&state));
        }
        if let Some((id, error)) = state.finished_flow.take() {
            if id == flow_id {
                return match error {
                    Some(error) => Err(error),
                    None => Ok(public_status_of(&state)),
                };
            }
            state.finished_flow = Some((id, error));
        }
        Err(OAuthError::new(codes::FLOW_NOT_FOUND, "no such login flow"))
    }

    /// 取消登录流程并释放回调端口。返回是否确有该流程
    pub async fn cancel_flow(&self, flow_id: &str) -> bool {
        let mut state = self.0.state.lock().await;
        if !state.flow.as_ref().is_some_and(|f| f.id == flow_id) {
            return false;
        }
        if let Some(flow) = state.flow.take() {
            stop_flow(&flow);
        }
        self.publish(&state);
        true
    }

    /// 退出登录：清掉本机保存的令牌，保留本地账号 UUID（重新登录不换 ID）
    pub async fn logout(&self) -> Result<(), OAuthError> {
        let mut state = self.0.state.lock().await;
        if let Some(flow) = state.flow.take() {
            stop_flow(&flow);
        }
        let cleared = StoredAccount::logged_out(state.account.as_ref());
        store::save(&self.0.store_path, &cleared)?;
        state.account = Some(cleared);
        state.access = None;
        state.needs_relogin = false;
        state.finished_flow = None;
        self.publish(&state);
        Ok(())
    }

    /// 取有效的 access token（必要时刷新）。仅 Broker 内部使用
    pub async fn access_context(&self) -> Result<CodexAccessContext, OAuthError> {
        self.access_context_at(self.now_ms()).await
    }

    /// 同上，按给定的当前时间判断（测试与边界用）
    ///
    /// 状态锁只在读写状态的瞬间持有，**不跨网络刷新**：刷新要等上游，代理不通时一轮十几秒，
    /// 这期间取消登录 / 退出登录不能被挡住。单飞靠「刷新锁」：并发的调用方在它上面排队，
    /// 轮到自己时二次检查缓存，token 已是新的就不再发请求
    pub async fn access_context_at(&self, now_ms: i64) -> Result<CodexAccessContext, OAuthError> {
        fn context_of(account: &StoredAccount, token: String) -> Result<CodexAccessContext, OAuthError> {
            account
                .workspace_id
                .clone()
                .map(|account_id| CodexAccessContext { access_token: token, account_id })
                .ok_or_else(|| OAuthError::new(codes::TOKEN_INVALID, "stored login has no workspace id"))
        }

        {
            let state = self.0.state.lock().await;
            if let Some(cached) = &state.access {
                if cached.expires_at_ms - now_ms >= REFRESH_BUFFER_MS {
                    let account = state
                        .account
                        .as_ref()
                        .filter(|a| a.refresh_token.is_some())
                        .ok_or_else(|| OAuthError::new(codes::NOT_LOGGED_IN, "no ChatGPT account is linked"))?;
                    return context_of(account, cached.token.clone());
                }
            }
        }

        let _refresh = self.0.refresh_lock.lock().await;
        // 二次检查：排队期间别人已经刷新过（或用户已经退出）
        let refresh_token = {
            let state = self.0.state.lock().await;
            if let Some(cached) = &state.access {
                if cached.expires_at_ms - now_ms >= REFRESH_BUFFER_MS {
                    let account = state
                        .account
                        .as_ref()
                        .filter(|a| a.refresh_token.is_some())
                        .ok_or_else(|| OAuthError::new(codes::NOT_LOGGED_IN, "no ChatGPT account is linked"))?;
                    return context_of(account, cached.token.clone());
                }
            }
            state
                .account
                .as_ref()
                .and_then(|a| a.refresh_token.clone())
                .filter(|t| !t.is_empty())
                .ok_or_else(|| OAuthError::new(codes::NOT_LOGGED_IN, "no ChatGPT account is linked"))?
        };

        let tokens = match token::refresh(&self.0.http, &self.0.endpoints, &refresh_token).await {
            Ok(tokens) => tokens,
            Err(e) => {
                // 只有发出去的那个刷新令牌仍是当前登录的，结果才作数
                if e.code == codes::REFRESH_TOKEN_REJECTED {
                    let mut state = self.0.state.lock().await;
                    if state.account.as_ref().is_some_and(|a| a.refresh_token.as_deref() == Some(refresh_token.as_str())) {
                        state.needs_relogin = true;
                        self.publish(&state);
                    }
                }
                return Err(e);
            }
        };

        // 从这里起回到状态锁里写：刷新期间用户可能已退出或换了账号，对不上就丢弃这轮结果，
        // 不把令牌写回去
        let mut state = self.0.state.lock().await;
        let Some(mut account) = state
            .account
            .clone()
            .filter(|a| a.refresh_token.as_deref() == Some(refresh_token.as_str()))
        else {
            return Err(OAuthError::new(codes::NOT_LOGGED_IN, "no ChatGPT account is linked"));
        };
        // 刷新令牌轮转：上游给了新的就必须立刻替换并落盘
        if tokens.refresh_token.as_deref().is_some_and(|t| !t.is_empty()) {
            account.refresh_token = tokens.refresh_token.clone();
        }
        if let Some(identity) = token::extract_identity(&tokens) {
            account.workspace_id = Some(identity.workspace_id);
            if identity.email.is_some() {
                account.email = identity.email;
            }
        }
        if tokens.id_token.as_deref().is_some_and(|t| !t.trim().is_empty()) {
            account.id_token = tokens.id_token.clone();
        }
        account.token_updated_at = Some(self.now_ms());
        if let Err(e) = store::save(&self.0.store_path, &account) {
            // 落盘失败不拦本次请求；但下次重启可能拿到已轮转的旧令牌
            log::error!("[codex-oauth] failed to persist refreshed login: {e}");
        }
        let context = context_of(&account, tokens.access_token)?;
        state.access = Some(CachedAccess {
            token: context.access_token.clone(),
            expires_at_ms: self.now_ms() + tokens.expires_in.unwrap_or(3600) * 1000,
        });
        state.needs_relogin = false;
        state.account = Some(account);
        self.publish(&state);
        Ok(context)
    }
}

impl Inner {
    /// 回调拿到授权码后的收尾（在流程任务里执行）：换 token → 校验 → 落盘。
    ///
    /// 换 token **网络不通时不作废流程**：授权码只能用一次，用户已经在浏览器确认过了，
    /// 一失败就作废等于让人白确认一遍还得重来。流程到期前一直退避重试（用户多半是刚打开代理），
    /// 阶段标成 `Exchanging` 让界面显示「正在连接 OpenAI」。上游明确拒绝（4xx）不是网络问题，立刻收尾
    async fn finish_login(&self, flow_id: &str, code: &str, verifier: &str, deadline: Instant) -> Option<OAuthError> {
        {
            let mut state = self.state.lock().await;
            if !state.flow.as_ref().is_some_and(|f| f.id == flow_id) {
                return None;
            }
            state.flow_phase = FlowPhase::Exchanging;
            *self.public.lock() = public_status_of(&state);
        }
        let tokens = loop {
            match token::exchange_code(&self.http, &self.endpoints, code, verifier).await {
                Ok(tokens) => break tokens,
                Err(e) if e.code == codes::NETWORK_ERROR && Instant::now() + EXCHANGE_RETRY_INTERVAL < deadline => {
                    log::info!("[codex-oauth] token exchange unreachable, retrying in a moment");
                    tokio::time::sleep(EXCHANGE_RETRY_INTERVAL).await;
                }
                Err(e) => return Some(e),
            }
        };
        let committed = {
            let state = self.state.lock().await;
            commit_login(&tokens, state.account.as_ref(), chrono::Utc::now().timestamp_millis())
        };
        let (account, access) = match committed {
            Ok(committed) => committed,
            Err(e) => return Some(e),
        };
        if let Err(e) = store::save(&self.store_path, &account) {
            return Some(e);
        }
        let mut state = self.state.lock().await;
        if state.flow.as_ref().is_some_and(|f| f.id == flow_id) {
            state.flow = None;
        }
        state.needs_relogin = false;
        state.account = Some(account);
        state.access = Some(access);
        state.finished_flow = Some((flow_id.to_string(), None));
        *self.public.lock() = public_status_of(&state);
        None
    }

    async fn finish_flow_with_error(&self, flow_id: &str, error: OAuthError) {
        let mut state = self.state.lock().await;
        if state.flow.as_ref().is_some_and(|f| f.id == flow_id) {
            state.flow = None;
        }
        state.finished_flow = Some((flow_id.to_string(), Some(error)));
        *self.public.lock() = public_status_of(&state);
    }
}

/// 校验 token 响应并组装要保存的账号：缺 refresh_token / id_token / 工作区 / 稳定用户身份一律拒绝，
/// 不留半截登录。`previous_account_id` 让重新登录沿用本地账号 UUID
fn commit_login(
    tokens: &token::OAuthTokenResponse,
    previous: Option<&StoredAccount>,
    now_ms: i64,
) -> Result<(StoredAccount, CachedAccess), OAuthError> {
    let invalid = |reason: &str| OAuthError::new(codes::TOKEN_INVALID, reason);
    let refresh_token = tokens
        .refresh_token
        .clone()
        .filter(|t| !t.is_empty())
        .ok_or_else(|| invalid("token response has no refresh_token"))?;
    let id_token = tokens
        .id_token
        .clone()
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| invalid("token response has no id_token"))?;
    let identity = token::extract_identity(tokens).ok_or_else(|| invalid("token response has no workspace id"))?;
    if identity.subject.as_deref().is_none_or(str::is_empty) {
        return Err(invalid("id_token has no subject"));
    }
    if tokens.access_token.trim().is_empty() {
        return Err(invalid("token response has no access_token"));
    }
    let account = StoredAccount {
        version: store::STORE_VERSION,
        protection: store::PROTECTION_PLAIN.to_string(),
        account_id: previous
            .map(|a| a.account_id.clone())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string()),
        workspace_id: Some(identity.workspace_id),
        email: identity.email,
        refresh_token: Some(refresh_token),
        id_token: Some(id_token),
        authenticated_at: Some(now_ms),
        token_updated_at: Some(now_ms),
    };
    let access = CachedAccess {
        token: tokens.access_token.clone(),
        expires_at_ms: now_ms + tokens.expires_in.unwrap_or(3600) * 1000,
    };
    Ok((account, access))
}

fn stop_flow(flow: &FlowHandle) {
    let _ = flow.stop.send(true);
    flow.abort.abort();
}

/// verifier / state：两个 UUIDv4 simple 拼接（约 244 位随机）
fn random_secret() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

fn public_status_of(state: &State) -> CodexOAuthPublicStatus {
    let account = state.account.as_ref();
    let logged_in = account.is_some_and(|a| a.refresh_token.is_some());
    CodexOAuthPublicStatus {
        logged_in,
        needs_relogin: logged_in && state.needs_relogin,
        account_id: account.filter(|_| logged_in).map(|a| a.account_id.clone()),
        workspace_id: account.filter(|_| logged_in).and_then(|a| a.workspace_id.clone()),
        email: account.filter(|_| logged_in).and_then(|a| a.email.clone()),
        authenticated_at_ms: account.filter(|_| logged_in).and_then(|a| a.authenticated_at),
        flow: state.flow.as_ref().map(|f| FlowInfo {
            id: f.id.clone(),
            expires_at_ms: f.expires_at_ms,
            phase: state.flow_phase,
        }),
    }
}
