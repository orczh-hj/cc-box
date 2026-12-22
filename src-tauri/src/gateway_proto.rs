//! 设备级 Broker 实例间 IPC 协议（Broker ↔ GUI 实例）
//!
//! 一台电脑只有一个 Broker（设备身份/LAN/relay/实例注册），
//! 所有 GUI 实例都是成员：通过本协议注册、上报会话、接收路由后的手机消息。
//! 旧版 GUI 仍可经 `/internal/gw-ws` 以 v1 协议接入；新版经 Named Pipe /
//! Unix Domain Socket 以 v2 协议接入。手机协议消息
//! （ClientMessage/ServerMessage）作为 payload 原样内嵌透传。

use cc_box_remote_protocol::{ClientMessage, RemoteSession, ServerMessage};

/// 本进程实例身份（uuid v4 simple；内存持有，进程生命周期内稳定）
pub fn instance_id() -> &'static str {
    static ID: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| uuid::Uuid::new_v4().simple().to_string());
    &ID
}

/// 新版 IPC 协议版本（Named Pipe / UDS）
pub const GW_PROTO_VER: u32 = 2;
/// 旧版 loopback WebSocket 成员协议版本（仅兼容旧 GUI）
pub const LEGACY_PROTO_VER: u32 = 1;

/// Broker → 成员（JSON 帧）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum GwDown {
    /// 注册成功（Broker 分配的展示名）
    #[serde(rename = "register.ok")]
    RegisterOk {
        instance_name: String,
        /// Broker 的实例 id（旧字段名保留；断连后成员可据此立即回收过期锁）
        #[serde(default)]
        gateway_id: String,
    },
    /// 注册被拒（密钥错/协议版本不匹配/重复 instanceId）
    #[serde(rename = "reject")]
    Reject { reason: String },
    /// 手机消息原样转发（conn_id 透传；via_relay 保证文件限额档位正确）
    #[serde(rename = "client.msg")]
    ClientMsg {
        conn_id: u64,
        via_relay: bool,
        msg: ClientMessage,
    },
    /// 手机断开：成员侧 remove_conn（归还 active + resize 恢复桌面尺寸）
    #[serde(rename = "conn.drop")]
    ConnDrop { conn_id: u64 },
    /// Broker 退出/停止（v1 兼容；v2 用 BrokerExit）
    #[serde(rename = "shutdown")]
    Shutdown,
    /// 设备级中继状态镜像（旧字段形态；v2 用 BrokerStatus）
    #[serde(rename = "relay.status")]
    RelayStatus {
        enabled: bool,
        connected: bool,
        url: String,
        pair_code: String,
    },
    /// v2：Broker 运行状态全量镜像（远程面板/命令用）
    #[serde(rename = "broker.status")]
    BrokerStatus { status: BrokerStatus },
    /// v2：Broker 自身桌面事件扇出（state-changed 等）
    #[serde(rename = "desktop.event")]
    DesktopEvent {
        name: String,
        payload: serde_json::Value,
    },
    /// v2：Broker 生命周期退出（quit/update/idle）
    #[serde(rename = "broker.exit")]
    BrokerExit { reason: BrokerExitReason },
    /// v2：心跳应答
    #[serde(rename = "heartbeat.ack")]
    HeartbeatAck { ts: u64 },
    /// v2：Broker 要求窗口执行动作（目前仅关闭；重启由 Broker 关闭后重新拉起）
    #[serde(rename = "window.command")]
    WindowCommand { action: WindowAction },
}

/// 窗口动作（Broker → GUI）
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowAction {
    /// 结束本窗口全部 PTY 并退出进程
    Close,
    /// 还原/置顶并聚焦窗口
    Show,
    /// 显示窗口并打开远程连接面板
    OpenRemote,
    /// 显示窗口并跳转到设置 → 更新（托盘「更新到新版本」）
    OpenUpdate,
}

/// 成员 → Broker（JSON 帧）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum GwUp {
    /// 注册首条消息（密钥 + 本实例当前会话快照）
    #[serde(rename = "member.hello")]
    MemberHello {
        ver: u32,
        instance_id: String,
        secret: String,
        /// v2：实例展示名提示（GUI 用首个会话 cwd basename / hostname）；
        /// Broker 保证唯一，旧成员缺省
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        /// v2：本 GUI 进程 PID（托盘关闭/重启窗口的强杀兜底）；v1 缺省 0
        #[serde(default)]
        pid: u32,
        /// v2：GUI 窗口当前标题（托盘窗口列表展示）；缺省回退 label
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window_title: Option<String>,
        sessions: Vec<RemoteSession>,
    },
    /// 会话增量：新建/sessionId 建立/工作状态变化
    #[serde(rename = "session.upsert")]
    SessionUpsert { session: RemoteSession },
    /// 会话移除
    #[serde(rename = "session.remove")]
    SessionRemove { id: String },
    /// 定向上行：发给指定手机连接的协议消息
    #[serde(rename = "to.conn")]
    ToConn { conn_id: u64, msg: ServerMessage },
    /// 成员主动退出（进程退出前的礼貌通知；断连同样触发清理）
    #[serde(rename = "done")]
    Done,
    /// v2：窗口标题变化（项目切换等）；Broker 更新托盘展示与手机分组名
    #[serde(rename = "window.title")]
    WindowTitle { title: String },
    /// v2：成员本地写命令后的 state-changed；由 Broker 重新分配设备级
    /// revision 并扇出给所有成员/手机，解决跨窗口状态不同步。
    #[serde(rename = "state.changed")]
    StateChanged { section: String },
    /// v2：心跳
    #[serde(rename = "heartbeat")]
    Heartbeat { ts: u64 },
    /// v2：成员优雅退出（等价 Done，语义更明确）
    #[serde(rename = "bye")]
    Bye,
}

/// Broker 生命周期退出原因
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BrokerExitReason {
    /// 用户从托盘显式退出：持久抑制 GUI 自动拉起
    Quit,
    /// 安装更新前退出：版本变化后解除抑制
    Update,
    /// 旧版空闲回收（新版 Broker 常驻，不再发送；仅兼容旧 Broker）
    Idle,
    /// Broker 主动关闭远程服务（不应导致退出；保留给协议完整性）
    Shutdown,
}

/// Broker 运行状态快照（v2）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokerStatus {
    pub enabled: bool,
    pub lan_running: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lan_error: Option<String>,
    pub legacy_owned: bool,
    pub instance_count: u32,
    pub port: u16,
    pub relay_enabled: bool,
    pub relay_connected: bool,
    pub relay_url: String,
    pub relay_pair_code: String,
    pub revision: u64,
    pub app_version: String,
    pub broker_pid: u32,
    /// 开机自启动是否已启用
    #[serde(default)]
    pub autostart: bool,
    /// 当前有连接在线的已配对设备 secret（桌面「设置-远程」设备列表用；
    /// 仅进程间 IPC 传递，不进远程下发的 RemoteStatus）
    #[serde(default)]
    pub online_secrets: Vec<String>,
}

/// 管理操作（与成员上行帧共用连接，首帧 type = "admin"）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum BrokerAdminRequest {
    #[serde(rename = "admin")]
    Admin {
        id: u64,
        secret: String,
        op: BrokerOp,
    },
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum BrokerOp {
    GetStatus,
    SetEnabled { enabled: bool },
    RestartRemote,
    RefreshPairCode,
    RotateSecret,
    SetRelayUrl {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
    },
    Quit,
    /// 安装更新前退出；`keep_instance_id` 为发起更新的窗口，其余窗口先关闭
    PrepareForUpdate {
        #[serde(default)]
        keep_instance_id: Option<String>,
    },
    /// 开/关开机自启动
    SetAutostart { enabled: bool },
    /// 移除一台已配对设备（删凭证 + 断开其连接）
    RemovePairedDevice { secret: String },
    /// 激活一个需要本地代理的 Provider：Broker 建立激活快照与路由，返回写进 Claude settings 的投影
    ProviderProxyActivate { provider_id: String },
    /// Provider 被删除：立即撤销它的全部本地代理路由
    ProviderProxyRevoke { provider_id: String },
    /// 需要 Broker 执行的探测（拉模型列表 / 测连接；ChatGPT 登录只在 Broker 里）
    ProviderProbe { provider_id: String, kind: ProbeKind },
    CodexOauthStatus,
    CodexOauthStart { risk_version: u32 },
    CodexOauthPoll { flow_id: String },
    CodexOauthCancel { flow_id: String },
    CodexOauthLogout,
    /// 查 ChatGPT 订阅额度：access token 只在 Broker 的登录管理器里，查询必须在 Broker 里做
    CodexOauthUsage,
}

/// Broker 代为执行的 Provider 探测
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProbeKind {
    Models,
    TestConnection,
}

/// 管理操作除状态镜像外要带回的数据（按操作而定；不含任何上游密钥，
/// `providerProxyRoute` 里的令牌是本机回环代理的一次性能力令牌）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase", rename_all = "camelCase")]
pub enum BrokerPayload {
    ProviderProxyRoute {
        base_url: String,
        local_token: String,
    },
    Models { models: Vec<String> },
    TestConnection {
        success: bool,
        code: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        latency_ms: Option<u64>,
    },
    CodexOauth {
        status: crate::codex_oauth::CodexOAuthPublicStatus,
        /// 仅 `codexOauthStart` 返回：授权链接与流程 ID
        #[serde(default, skip_serializing_if = "Option::is_none")]
        started: Option<CodexOauthStarted>,
    },
    /// 额度查询结果（与命令 `query_provider_usage` 同一个结构，不含任何令牌）
    Usage {
        result: crate::provider_usage::UsageResult,
    },
}

/// ChatGPT 登录流程启动结果（授权链接只在这里出现一次）
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodexOauthStarted {
    pub flow_id: String,
    pub authorization_url: String,
    pub expires_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum BrokerAdminResponse {
    #[serde(rename = "admin.result")]
    Result {
        id: u64,
        ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        status: Option<BrokerStatus>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<String>,
        /// 新版 Broker：带操作结果；旧 GUI 忽略该字段
        #[serde(default, skip_serializing_if = "Option::is_none")]
        payload: Option<BrokerPayload>,
    },
}

impl GwDown {
    /// v2-only 消息：不得发给旧版成员
    pub fn requires_v2(&self) -> bool {
        matches!(
            self,
            GwDown::BrokerStatus { .. }
                | GwDown::DesktopEvent { .. }
                | GwDown::BrokerExit { .. }
                | GwDown::HeartbeatAck { .. }
                | GwDown::WindowCommand { .. }
        )
    }
}
