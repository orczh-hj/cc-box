//! 中继出站客户端：连接 cc-box-relay（公网 VPS），把手机经中继的消息交给
//! remote_state 的同一套 handler（局域网直连与中继是同一条应用层代码路径）。
//!
//! 桥接模型：每个手机中继连接（relay 分配的 conn_id）注册为 REMOTE_STATE 的
//! 一个连接，出站消息经桥任务封装为中继层 `data{to}` 帧原路回程。
//!
//! 生命周期：RELAY_GEN（watch 代际）控制 run_loop 存活——启停/换 URL 时代际
//! +1，旧 loop（含在途 WS 连接与全部桥接）立即退出，杜绝停用后残留连接。

use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use parking_lot::Mutex;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Message;

use cc_box_remote_protocol::{ClientMessage, ServerMessage};

use crate::remote_state::{next_conn_id, REMOTE_STATE};

/// 桥接的手机中继连接：relay conn_id → 本地 conn_id。
/// 本地 id 来自全局分配器（与局域网共用同一命名空间），避免两种模式
/// 同时启用时 add_conn 相互覆盖 / remove_conn 误回收对方持有的会话。
pub(crate) static BRIDGED_CONNS: LazyLock<Mutex<HashMap<u64, u64>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// run_loop 代际：每次启停/换 URL +1，旧 loop 感知变化后整体退出
static RELAY_GEN: LazyLock<(watch::Sender<u64>, watch::Receiver<u64>)> =
    LazyLock::new(|| watch::channel(0));

/// 中继层 keepalive 周期（须小于 nginx proxy_read_timeout 默认 60s）
const KEEPALIVE: Duration = Duration::from_secs(25);

/// 单次连接（DNS → TCP → TLS → WS 升级）整体限时：握手无响应时按普通断线进退避重连
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

/// 配对 secret 预生成有效期（与配对码 TTL 5 分钟对齐并留余量）
pub(crate) const PENDING_SECRET_TTL: Duration = Duration::from_secs(6 * 60);
/// 持久化已配对设备上限（LRU：超限淘汰最旧 = 最久未配对的设备掉线，重扫即可）
pub(crate) const MAX_PAIRED_SECRETS: usize = 16;

/// 配对流程预生成的 secret（随 pair.create 携带给 relay 组 v2 token；
/// 手机首次 hello 命中时固化为持久设备）。仅内存暂存：桌面每次重连 relay
/// 都会申请配对码，落盘推迟到真实配对（首连命中）以免持久列表被垃圾灌满
pub(crate) static PENDING_SECRETS: LazyLock<Mutex<Vec<(String, Instant)>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));


/// 内置默认中继（生产部署）：8800 由 nginx TLS 终止（手机浏览器对 http 强制
/// 升级 https，纯 HTTP 端口打不开）——中继即默认远程方式，无需用户配置；
/// 环境变量 CC_BOX_RELAY_URL 仅作本地调试覆盖
const DEFAULT_RELAY_URL: &str = "wss://orczh.top:8800";

/// 设备出站通道（run_once 注册成功后挂载，断开时摘除）：
/// 供按需重申配对码等设备侧主动请求使用
pub(crate) static DEVICE_TX: LazyLock<Mutex<Option<mpsc::Sender<String>>>> =
    LazyLock::new(|| Mutex::new(None));

/// 解析中继地址：环境变量 CC_BOX_RELAY_URL > 内置默认 wss://orczh.top:8800。
/// （config 的 relay_url 是历史字段，不再读取——避免旧残留覆盖内置默认）
pub(crate) fn resolve_relay_url() -> String {
    std::env::var("CC_BOX_RELAY_URL")
        .ok()
        .map(|u| normalize_relay_url(u.trim()))
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| normalize_relay_url(DEFAULT_RELAY_URL))
}

// ==================== 中继 token v2：secret 生成与校验 ====================

/// 生成新配对 secret：懒清理过期项后插入 pending 暂存并返回。
/// secret 随 pair.create 先于配对码消费而生，固化推迟到手机首次 hello 命中
pub(crate) fn new_pending_secret() -> String {
    let secret = uuid::Uuid::new_v4().simple().to_string();
    let mut pending = PENDING_SECRETS.lock();
    pending.retain(|(_, at)| at.elapsed() < PENDING_SECRET_TTL);
    pending.push((secret.clone(), Instant::now()));
    secret
}

fn is_32_hex(s: &str) -> bool {
    s.len() == 32 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// token 判定结果（纯逻辑，不碰配置与全局态）
pub(crate) enum TokenVerdict {
    Pass,
    /// 命中 pending：需移除 pending 项并固化为持久设备
    Persist(String),
    Fail,
}

/// 校验中继 v2 token 的纯逻辑：`<device_id>.<secret>`（各 32 hex）。
/// - 无 `.`：v1 token 放行（「新桌面 + 旧 relay」过渡窗口，旧 relay 内存表
///   已完成校验；新 relay 对无点 token 一律拒绝，此分支在新 relay 下不可达）
/// - 前缀须为本机 device_id；secret 须已配对（持久列表或 pending）
pub(crate) fn judge_relay_token(
    token: &str,
    device_id: &str,
    persisted: &[String],
    pending: &[String],
) -> TokenVerdict {
    let Some((prefix, secret)) = token.split_once('.') else {
        return TokenVerdict::Pass;
    };
    if secret.contains('.') || !is_32_hex(prefix) || !is_32_hex(secret) || prefix != device_id {
        return TokenVerdict::Fail;
    }
    if persisted.iter().any(|s| s == secret) {
        TokenVerdict::Pass
    } else if pending.iter().any(|s| s == secret) {
        TokenVerdict::Persist(secret.to_string())
    } else {
        TokenVerdict::Fail
    }
}

/// 固化已配对设备 secret（幂等；LRU 超限淘汰最旧）。两条路径共用：
/// hello 命中 pending、relay fallback 配对下发 pair.granted（旧桌面升级后
/// 手机不失效的保障）。写盘为每台手机仅一次的低频同步小文件 IO
pub fn persist_granted_secret(secret: &str) {
    if let Err(e) = crate::remote_server::mutate_paired_devices(|devices| {
        // 只追加新条目；保留仍在线条目的时间信息
        let now = crate::remote_server::now_ms();
        if devices.iter().any(|d| d.secret == secret) {
            return;
        }
        devices.push(crate::store::PairedDevice {
            secret: secret.to_string(),
            paired_at: Some(now),
            last_seen_at: None,
            auto_label: None,
            name: None,
            client_id: None,
        });
        if devices.len() > MAX_PAIRED_SECRETS {
            let drop_n = devices.len() - MAX_PAIRED_SECRETS;
            // 淘汰最久未连接的（从未上线视同最久），不按插入序：重扫留下的死条目
            // 排在后头，按插入序会先把最早配对、仍在用的设备挤掉。刚追加的最后一条不参与
            let mut order: Vec<usize> = (0..devices.len() - 1).collect();
            order.sort_by_key(|&i| (devices[i].last_seen_at, i));
            let mut victims: Vec<usize> = order.into_iter().take(drop_n).collect();
            victims.sort_unstable();
            for &i in victims.iter().rev() {
                devices.remove(i);
            }
        }
    }) {
        log::warn!("[remote] failed to persist paired secret: {}", e);
    }
}

/// 同一浏览器重新配对后声明替换旧凭证（hello 的 `replaces`）：旧条目移除，新条目
/// 沿用它的名字 / 标签 / 配对时间。每次扫码都是一次新配对（新 secret），桌面端
/// 没有别的信息认出「同一台设备」；能说出旧 secret 即证明是它本人在换凭证
/// （secret 不可猜）。旧条目不存在、形态不合法或就是新条目 → no-op
pub fn replace_paired_device(old: &str, new: &str) {
    if old == new || !is_32_hex(old) {
        return;
    }
    if let Err(e) = crate::remote_server::mutate_paired_devices(|devices| {
        let Some(new_i) = devices.iter().position(|d| d.secret == new) else {
            return;
        };
        let Some(old_i) = devices.iter().position(|d| d.secret == old) else {
            return;
        };
        let old = devices.remove(old_i);
        let entry = &mut devices[if old_i < new_i { new_i - 1 } else { new_i }];
        inherit_paired_entry(old, entry);
    }) {
        log::warn!("[remote] failed to replace paired device: {}", e);
    }
}

/// 旧条目并入新条目的**唯一字段清单**：新条目缺的字段从旧条目沿用（名字 / 标签 /
/// 稳定身份），配对时间取更早的。`replaces` 与 `clientId` 两条合并路径共用
fn inherit_paired_entry(old: crate::store::PairedDevice, entry: &mut crate::store::PairedDevice) {
    if entry.name.is_none() {
        entry.name = old.name;
    }
    if entry.auto_label.is_none() {
        entry.auto_label = old.auto_label;
    }
    // 配对时间是「这台设备最初配对」的时间：新条目固化时写的是刚才，有旧的就用旧的
    entry.paired_at = old.paired_at.or(entry.paired_at);
    if entry.last_seen_at.is_none() {
        entry.last_seen_at = old.last_seen_at;
    }
    if entry.client_id.is_none() {
        entry.client_id = old.client_id;
    }
}

/// 手机端稳定身份（hello 的 `clientId`）记到已配对条目上。与 `replaces` 互补：
/// `replaces` 要求手机还留着旧凭证，本路径不要求（手机侧删过条目、被 LRU 淘汰后
/// 重扫仍能合并）。
///
/// clientId 不做鉴权（公开随机数），所以**删别人的条目只在 `fresh` 时允许**——
/// `fresh` = 本次 hello 刚把这个 secret 固化为持久设备（扫码后的首次连接，持配对码
/// = 桌面用户授权）。否则任何一台已配对设备报别人的 clientId 就能把对方永久踢出
/// 配对名单（对方 secret 条目被删 → 之后 hello 直接 invalid token）。非 fresh 时：
/// - 已有条目占着这个 clientId → 什么都不做（也不回填：回填会埋下「下次重扫把
///   对方并掉」的坑）
/// - 没人占 → 仅当本条目还没有 clientId 时回填（已配对的旧手机首次带它上线即补齐）
///
/// 只在 `VerifiedHello::adopt_client_id` 为真时调用（`verify_relay_token_detail` 用
/// 已读出的配置快照判定，hello 热路径不多一次配置读）；合并与回填在同一次
/// `mutate_paired_devices` 闭包内完成，锁内重新判定
pub fn adopt_client_id(client_id: &str, secret: &str, fresh: bool) {
    if !is_32_hex(client_id) {
        return;
    }
    if let Err(e) = crate::remote_server::mutate_paired_devices(|devices| {
        let Some(new_i) = devices.iter().position(|d| d.secret == secret) else {
            return;
        };
        let other = devices
            .iter()
            .position(|d| d.secret != secret && d.client_id.as_deref() == Some(client_id));
        match other {
            Some(old_i) if fresh => {
                let old = devices.remove(old_i);
                let entry = &mut devices[if old_i < new_i { new_i - 1 } else { new_i }];
                inherit_paired_entry(old, entry);
                entry.client_id = Some(client_id.to_string());
            }
            Some(_) => {}
            None => {
                let entry = &mut devices[new_i];
                if entry.client_id.is_none() {
                    entry.client_id = Some(client_id.to_string());
                }
            }
        }
    }) {
        log::warn!("[remote] failed to record paired client id: {}", e);
    }
}

/// 自动标签长度上限（浏览器上报的 hello.name；超长截断）
const MAX_AUTO_LABEL_CHARS: usize = 64;

/// 清洗浏览器上报的设备标签：控制字符转空格、剔除 bidi 控制与零宽等格式字符
/// （U+202E 反向覆盖之类可让名字显示成欺骗样式）、折叠空白、截断；
/// 清洗后为空返回 None
pub(crate) fn sanitize_auto_label(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !is_format_char(*c))
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = cleaned;
    if out.chars().count() > MAX_AUTO_LABEL_CHARS {
        out = out.chars().take(MAX_AUTO_LABEL_CHARS).collect();
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// 不可见但影响显示的格式字符：零宽/软连字符、bidi 嵌入与覆盖、双向隔离
fn is_format_char(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

/// 记录已配对设备的自动标签（设备尚无标签时写入一次；不改用户手动设置的名字）。
/// 未配对条目/票据连接/标签为空 → no-op
pub fn record_paired_device_label(secret: &str, label: Option<&str>) {
    let Some(label) = label.and_then(sanitize_auto_label) else {
        return;
    };
    // 只读预检：已有标签/条目不存在时不进写锁（hello 是热路径）
    match crate::remote_server::load_paired_devices().into_iter().find(|d| d.secret == secret) {
        Some(entry) if entry.auto_label.is_none() => {}
        _ => return,
    }
    if let Err(e) = crate::remote_server::mutate_paired_devices(|devices| {
        // 只在该设备尚无标签时写一次：已有标签不随浏览器升级/文案变化而漂移
        if let Some(entry) = devices.iter_mut().find(|d| d.secret == secret) {
            if entry.auto_label.is_none() {
                entry.auto_label = Some(label.clone());
            }
        }
    }) {
        log::warn!("[remote] failed to record paired device label: {}", e);
    }
}

/// 设置已配对设备的显示名（空串 = 清除，回退到自动标签）；条目不存在 → no-op。
/// 返回最新列表
pub fn rename_paired_device(secret: &str, name: &str) -> Vec<crate::store::PairedDevice> {
    let name = sanitize_auto_label(name);
    crate::remote_server::mutate_paired_devices(|devices| {
        if let Some(entry) = devices.iter_mut().find(|d| d.secret == secret) {
            entry.name = name.clone();
        }
    })
    .unwrap_or_else(|e| {
        log::warn!("[remote] failed to rename paired device: {}", e);
        crate::remote_server::load_paired_devices()
    })
}

/// 最近连接时间的落盘节流：60 秒内重复连接不重复写盘
const SEEN_WRITE_INTERVAL_MS: u64 = 60_000;

/// 更新已配对设备的最近连接时间（未配对条目/票据连接 → no-op）
fn touch_paired_device_seen(secret: &str) {
    let now = crate::remote_server::now_ms();
    // 只读预检节流：60 秒内已写过/条目不存在时不进写锁（hello 是热路径）
    match crate::remote_server::load_paired_devices().into_iter().find(|d| d.secret == secret) {
        Some(entry) if entry.last_seen_at.map_or(true, |t| now.saturating_sub(t) >= SEEN_WRITE_INTERVAL_MS) => {}
        _ => return,
    }
    if let Err(e) = crate::remote_server::mutate_paired_devices(|devices| {
        if let Some(entry) = devices.iter_mut().find(|d| d.secret == secret) {
            entry.last_seen_at = Some(now);
        }
    }) {
        log::warn!("[remote] failed to update paired device lastSeen: {}", e);
    }
}

/// 移除一台已配对设备：删除凭证并断开其现有连接（之后须重新配对才能连接）
pub fn remove_paired_device(secret: &str) {
    if let Err(e) = crate::remote_server::mutate_paired_devices(|devices| {
        devices.retain(|d| d.secret != secret);
    }) {
        log::warn!("[remote] failed to remove paired device: {}", e);
    }
    PENDING_SECRETS.lock().retain(|(s, _)| s != secret);
    let state = &*crate::remote_state::REMOTE_STATE;
    for conn in state.conns_using_secret(secret) {
        kick_relay_client(conn, "device removed");
        state.remove_conn(conn);
    }
}

/// 读取持久化已配对 secret 列表
pub(crate) fn paired_secrets_from_config() -> Vec<String> {
    crate::remote_server::load_paired_devices()
        .into_iter()
        .map(|d| d.secret)
        .collect()
}

/// 一次读 config 取设备身份与已配对设备明细（verify 热路径合并 IO；
/// device_id 缺失 = 中继未注册，返回 None 由调用方从严拒绝）
fn relay_identity_and_devices() -> Option<(String, Vec<crate::store::PairedDevice>)> {
    let remote = crate::store::get_app_config().ok()?.remote?;
    let device_id = remote.device_id.clone().filter(|s| !s.is_empty())?;
    Some((device_id, crate::remote_server::paired_devices_of(&remote)))
}

/// 中继 hello 校验通过的结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedHello {
    /// 配对 secret（v1 token 无 secret 段 → 空串）
    pub secret: String,
    /// 本次 hello 刚把 secret 固化为持久设备（扫码后的首次连接）。只有这时才允许
    /// 按 clientId 合并（删除）旧条目，见 `adopt_client_id`
    pub fresh: bool,
    /// 需要调用 `adopt_client_id`（clientId 形态合法，且有待合并的旧条目或本条目
    /// 尚无 clientId）。用本次已读出的配置快照判定，不需要时不进写锁也不多读配置
    pub adopt_client_id: bool,
}

/// 校验中继手机 hello 的 token。命中 pending 时顺带固化（每台手机仅首次连接触发
/// 一次写盘）。`client_id` 为 hello 的 `clientId`（辨认用，不参与放行判定）
pub fn verify_relay_token_detail(token: &str, client_id: Option<&str>) -> Option<VerifiedHello> {
    // 一次读 config 同时取 device_id 与已配对列表（热路径避免双份文件 IO）
    let (device_id, devices) = relay_identity_and_devices()?;
    let pending: Vec<String> = PENDING_SECRETS
        .lock()
        .iter()
        .map(|(s, _)| s.clone())
        .collect();
    let valid_id = client_id.filter(|c| is_32_hex(c));
    let persisted: Vec<String> = devices.iter().map(|d| d.secret.clone()).collect();
    match judge_relay_token(token, &device_id, &persisted, &pending) {
        TokenVerdict::Pass => {
            let secret = token.split_once('.').map(|(_, s)| s).unwrap_or_default().to_string();
            if let Some((_, s)) = token.split_once('.') {
                touch_paired_device_seen(s);
            }
            let needs_adopt = valid_id.is_some()
                && devices
                    .iter()
                    .find(|d| d.secret == secret)
                    .is_some_and(|d| d.client_id.as_deref() != valid_id);
            Some(VerifiedHello { secret, fresh: false, adopt_client_id: needs_adopt })
        }
        TokenVerdict::Persist(secret) => {
            // 先固化再摘 pending：并发双连接同 token 首连时，后到者不会在
            // 窗口期误判 Fail（固化幂等，重复无害）
            persist_granted_secret(&secret);
            PENDING_SECRETS.lock().retain(|(s, _)| *s != secret);
            Some(VerifiedHello { secret, fresh: true, adopt_client_id: valid_id.is_some() })
        }
        TokenVerdict::Fail => None,
    }
}

/// 校验中继手机 hello 的 token，通过时返回其配对 secret（测试与旧调用方用；
/// 生产调用方取 `verify_relay_token_detail`）
pub fn verify_relay_token_secret(token: &str) -> Option<String> {
    verify_relay_token_detail(token, None).map(|v| v.secret)
}

/// 校验中继手机 hello 的 token（测试用；生产调用方取 `verify_relay_token_secret`）
#[cfg(test)]
pub fn verify_relay_token(token: &str) -> bool {
    verify_relay_token_secret(token).is_some()
}

/// 票据连接认证：token v2 格式 `<device_id>.<ticket>`。
/// relay 只按前缀路由、secret 校验在桌面——票据命中内存表即建立受限会话，
/// 只能拉取该文件的分块（见 remote_state 门闩）。
pub fn verify_download_ticket(
    token: &str,
) -> Option<cc_box_remote_protocol::DownloadScope> {
    let (prefix, ticket) = token.split_once('.')?;
    if ticket.contains('.') || !is_32_hex(prefix) || !is_32_hex(ticket) {
        return None;
    }
    if prefix != current_device_id()? {
        return None;
    }
    // 先续期（下载期间页面可能长时间在前台），再读快照
    if !crate::file_transfer::touch_ticket(ticket) {
        return None;
    }
    let access = crate::file_transfer::peek_ticket(ticket)?;
    Some(cc_box_remote_protocol::DownloadScope {
        file_name: access.file_name,
        size: access.size,
    })
}

/// pair.create 请求体（携带预生成 secret——token v2 的校验依据；可选设备码——
/// 配对应答回带给手机，用于识别「同一台电脑」并替换旧条目）
fn pair_create_msg() -> serde_json::Value {
    let mut msg = serde_json::json!({
        "type": "pair.create",
        "secret": new_pending_secret(),
    });
    if let Some(code) = device_code_and_retired().0 {
        msg["deviceCode"] = serde_json::json!(code);
    }
    msg
}

/// 发送 pair.create（携带预生成 secret——token v2 的校验依据）；
/// 中继未连接（DEVICE_TX 未挂载）或通道关闭时报错
fn send_pair_create() -> Result<(), String> {
    let Some(tx) = DEVICE_TX.lock().clone() else {
        return Err("relay not connected".into());
    };
    tx.try_send(pair_create_msg().to_string())
        .map_err(|_| "relay channel closed".to_string())
}

/// 按需重申配对码：当前码缺失/过期（面板显示中继视图但无码可扫）时，
/// 由 get_remote_status 触发；结果经 pair.created 异步写入状态，面板轮询拿到
pub fn request_pair_code() {
    let _ = send_pair_create();
}

/// 手动重申配对码并等待新码到达（面板「更新连接码」按钮）。
/// 配对码一次性消费：设备 A 配对成功后旧码即失效，且本地状态仍留着已
/// 消费的旧码（非空）导致按需重申不触发——靠此入口立即为设备 B 重申新码。
/// 返回新码；中继未连接或超时内未收到 pair.created 报错
pub async fn refresh_pair_code() -> Result<String, String> {
    let old_code = RELAY.lock().pair_code.clone();
    send_pair_create()?;
    // 等 run_once 接收循环把 pair.created 写入状态（50ms 轮询，3s 超时）
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let (code, at) = {
            let st = RELAY.lock();
            (st.pair_code.clone(), st.pair_code_at)
        };
        let fresh = at.is_some_and(|t| t.elapsed() < Duration::from_secs(5 * 60));
        if fresh && code != old_code {
            return Ok(code);
        }
        if Instant::now() >= deadline {
            return Err("relay did not return a new pair code".into());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 中继运行状态（设置页展示）
pub(crate) static RELAY: LazyLock<Mutex<RelayStatus>> = LazyLock::new(|| {
    Mutex::new(RelayStatus {
        enabled: false,
        connected: false,
        url: String::new(),
        pair_code: String::new(),
        pair_code_at: None,
    })
});

pub struct RelayStatus {
    pub enabled: bool,
    pub connected: bool,
    pub url: String,
    pub pair_code: String,
    pub pair_code_at: Option<Instant>,
}

/// 当前中继状态快照
pub fn status_snapshot() -> (bool, bool, String, String) {
    let st = RELAY.lock();
    // 配对码 5 分钟过期
    let code = match st.pair_code_at {
        Some(at) if at.elapsed() < Duration::from_secs(5 * 60) => st.pair_code.clone(),
        _ => String::new(),
    };
    (st.enabled, st.connected, st.url.clone(), code)
}

/// 取消当前所有 run_loop（代际 +1）。启停/换 URL 前调用。
fn bump_generation() {
    RELAY_GEN.0.send_modify(|g| *g += 1);
}

/// 仅断开运行时中继连接，不修改 config（"停止远程访问"联动：
/// 停止后手机不得再经中继控制；环境变量配置的中继在下次重启后恢复自动连接）
pub fn disconnect() {
    bump_generation();
    let mut st = RELAY.lock();
    st.enabled = false;
    st.connected = false;
    drop(st);
    crate::gateway::sync_relay_status();
    log::info!("[remote] relay disconnected (remote access stopped)");
}

/// 配置/启停中继（url 为空 = 停用）。返回错误仅当配置写入失败。
pub async fn set_relay(url: Option<String>) -> Result<(), String> {
    // 先取消旧 loop（含在途 WS 连接——停用后手机必须立即失去控制权）
    bump_generation();

    let Some(url) = url.filter(|u| !u.trim().is_empty()) else {
        // 停用
        {
            let mut st = RELAY.lock();
            st.enabled = false;
            st.connected = false;
            st.url.clear();
        }
        crate::gateway::sync_relay_status();
        crate::remote_server::save_relay_config(None, None).map_err(|e| e.to_string())?;
        log::info!("[remote] relay disabled");
        return Ok(());
    };

    let url = normalize_relay_url(url.trim());
    // 仅 Broker 调用本模块；GUI 进程不再持有 relay 身份
    let (device_id, device_key) = ensure_device_identity()?;

    crate::remote_server::save_relay_config(Some(&url), None).map_err(|e| e.to_string())?;

    {
        let mut st = RELAY.lock();
        st.enabled = true;
        st.url = url.clone();
    }

    log::info!("[remote] relay enabled: {}", url);
    tokio::spawn(run_loop(url, device_id, device_key));
    Ok(())
}

/// 连接中继（幂等：已连接则跳过）。远程开启（set_remote_enabled）与启动恢复调用
pub async fn connect() {
    if RELAY.lock().connected {
        return;
    }
    // 防重入：若上一轮 loop 尚在连接中，整体替换（并发双 loop 会同 device_id 互踢）
    bump_generation();
    let url = resolve_relay_url();
    let (device_id, device_key) = match ensure_device_identity() {
        Ok(id) => id,
        Err(e) => {
            log::error!("[remote] {}", e);
            return;
        }
    };
    {
        let mut st = RELAY.lock();
        st.enabled = true;
        st.url = url.clone();
    }
    log::info!("[remote] relay enabled: {}", url);
    tokio::spawn(run_loop(url, device_id, device_key));
}

/// 已作废历史 device_id 的保留上限（每次刷新密钥追加一条，超出丢弃最旧的）
const MAX_RETIRED_DEVICE_IDS: usize = 32;

/// 设备码 + 已作废的历史 device_id（注册中继时上报）
pub fn device_code_and_retired() -> (Option<String>, Vec<String>) {
    let Some(remote) = crate::store::get_app_config().ok().and_then(|c| c.remote) else {
        return (None, Vec::new());
    };
    // 缺失时不下发（不能回退 device_id：它会被刷新，起不到「同一台电脑」的识别作用）；
    // ensure_device_identity 在连接前已补生成
    let code = remote.device_code.filter(|c| is_32_hex(c));
    let retired = remote
        .retired_device_ids
        .unwrap_or_default()
        .into_iter()
        .filter(|id| is_32_hex(id))
        .collect();
    (code, retired)
}

/// 当前设备码（hello.ok 下发；中继未启用时缺省回退当前 device_id）
pub fn current_device_code() -> Option<String> {
    device_code_and_retired().0
}

/// 轮换设备身份（安全阻断语义）：旧 device_id 永不再上线——已配对手机的
/// token 前缀路由 miss，中继据作废名单直接告知手机「身份已作废」。
/// 配对凭证一并作废（清空持久 secret 列表与 pending）
pub fn rotate_identity() {
    let old_id = crate::store::get_app_config()
        .ok()
        .and_then(|c| c.remote)
        .and_then(|r| r.device_id)
        .filter(|s| is_32_hex(s));
    let mut retired = device_code_and_retired().1;
    if let Some(old) = old_id {
        if !retired.contains(&old) {
            retired.push(old);
        }
        if retired.len() > MAX_RETIRED_DEVICE_IDS {
            let drop_n = retired.len() - MAX_RETIRED_DEVICE_IDS;
            retired.drain(..drop_n);
        }
    }
    let _ = crate::remote_server::save_device_code(None, Some(&retired));
    let device_id = uuid::Uuid::new_v4().simple().to_string();
    let device_key = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let _ = crate::remote_server::save_relay_config(None, Some((&device_id, &device_key)));
    let _ = crate::remote_server::save_paired_secrets(&[]);
    PENDING_SECRETS.lock().clear();
    log::info!("[remote] device identity rotated (paired phones invalidated)");
}

/// 本机 device_id（下载票据拼中继 urlPath 用）。
/// 中继未启用/未注册时返回 None——调用方应报错，而不是签发必然 404 的链接
pub fn current_device_id() -> Option<String> {
    relay_identity_and_devices().map(|(id, _)| id)
}

/// 读取/生成设备身份（device_id + device_key 持久化于 config）。
/// config 读取失败时报错而非静默生成新身份——新身份会让已配对手机的
/// token 前缀路由永久 miss（静默失效）
fn ensure_device_identity() -> Result<(String, String), String> {
    let config = crate::store::get_app_config()
        .map_err(|e| format!("failed to read config for device identity: {:#}", e))?;
    let remote = config.remote.clone().unwrap_or_default();
    let device_id = remote
        .device_id
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string());
    let device_key = remote
        .device_key
        .filter(|s| s.len() == 64)
        .unwrap_or_else(|| {
            format!(
                "{}{}",
                uuid::Uuid::new_v4().simple(),
                uuid::Uuid::new_v4().simple()
            )
        });
    let _ = crate::remote_server::save_relay_config(None, Some((&device_id, &device_key)));
    // 设备码只生成一次、此后永不变（刷新密钥也不换）；旧配置缺失时补生成
    if config.remote.as_ref().and_then(|r| r.device_code.as_ref()).filter(|c| is_32_hex(c)).is_none() {
        let _ = crate::remote_server::save_device_code(Some(&uuid::Uuid::new_v4().simple().to_string()), None);
    }
    Ok((device_id, device_key))
}

/// 中继地址归一化：显式 scheme 优先（https→wss、http→ws）；
/// 裸地址（如 `orczh.top:8800`）默认 **ws://**——带端口的裸地址几乎总是
/// 直连 relay 进程（无 nginx/TLS），免证书部署
pub(crate) fn normalize_relay_url(url: &str) -> String {
    let url = url
        .trim_end_matches('/')
        .trim_end_matches("/ws/device")
        .to_string();
    if url.starts_with("ws://") || url.starts_with("wss://") {
        url
    } else if url.starts_with("https://") {
        format!("wss://{}", &url[8..])
    } else if url.starts_with("http://") {
        format!("ws://{}", &url[7..])
    } else {
        format!("ws://{}", url)
    }
}

/// 一轮连接的结束原因
enum RoundEnd {
    /// 被取消（启停/换 URL）：整个 loop 退出
    Cancelled,
    /// 被同 device_id 的新连接顶替：重连只会互相踢，整个 loop 退出
    Replaced,
    /// 普通断线：退避后重连
    Disconnected,
}

/// 连接循环：断线指数退避重连；代际变化或被顶替时整体退出
async fn run_loop(url: String, device_id: String, device_key: String) {
    let mut gen_rx = RELAY_GEN.1.clone();
    let my_gen = *gen_rx.borrow_and_update();
    let mut backoff = 1u64;

    loop {
        if *gen_rx.borrow_and_update() != my_gen {
            break;
        }
        let end = run_once(&url, &device_id, &device_key, &mut gen_rx).await;
        // 清桥：所有桥接的手机连接失效（手机会经 relay 自动重连）
        for (_, local_id) in BRIDGED_CONNS.lock().drain() {
            REMOTE_STATE.remove_conn(local_id);
        }
        RELAY.lock().connected = false;
        crate::gateway::sync_relay_status();

        match end {
            RoundEnd::Cancelled => {
                log::info!("[remote] relay loop cancelled (config changed)");
                break;
            }
            RoundEnd::Replaced => {
                log::warn!("[remote] relay loop stopped: replaced by another connection with same device_id");
                break;
            }
            RoundEnd::Disconnected => {
                log::info!("[remote] relay disconnected, retry in {}s", backoff);
            }
        }

        // 退避等待（可被取消打断）
        tokio::select! {
            _ = gen_rx.changed() => {
                if *gen_rx.borrow_and_update() != my_gen {
                    break;
                }
            }
            _ = tokio::time::sleep(Duration::from_secs(backoff)) => {}
        }
        backoff = (backoff * 2).min(30);
    }
}

/// 中继 WS 连接流
type RelayStream = tokio_tungstenite::WebSocketStream<
    tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
>;

/// 连接中继（DNS → TCP → TLS → WS 升级整体限时）。`connect_async` 自身无超时：
/// TCP 已建立但对端握手无响应时 future 永久挂起，重连循环会停在 run_once 里不再重试
pub(crate) async fn connect_relay(
    ws_url: &str,
    timeout: Duration,
) -> Result<RelayStream, tokio_tungstenite::tungstenite::Error> {
    let (ws, _) = tokio::time::timeout(timeout, tokio_tungstenite::connect_async(ws_url))
        .await
        .map_err(|_| {
            tokio_tungstenite::tungstenite::Error::Io(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "relay connect timed out",
            ))
        })??;
    Ok(ws)
}

/// 一轮连接：注册 → keepalive 收发循环
async fn run_once(
    url: &str,
    device_id: &str,
    device_key: &str,
    gen_rx: &mut watch::Receiver<u64>,
) -> RoundEnd {
    let ws_url = format!("{}/ws/device", url);
    let ws = match connect_relay(&ws_url, CONNECT_TIMEOUT).await {
        Ok(ws) => ws,
        Err(e) => {
            log::warn!("[remote] relay connect failed: {}", e);
            return RoundEnd::Disconnected;
        }
    };
    log::info!("[remote] relay connected: {}", ws_url);

    let (mut sink, mut stream) = ws.split();

    // 注册
    // 注册：附带设备码与已作废的历史 device_id（手机拿旧身份来连时中继直接告知）
    let (device_code, retired_ids) = device_code_and_retired();
    let mut register = serde_json::json!({
        "type": "register",
        "deviceId": device_id,
        "deviceKey": device_key,
        "retiredIds": retired_ids,
    });
    if let Some(code) = device_code {
        register["deviceCode"] = serde_json::json!(code);
    }
    if sink.send(Message::Text(register.to_string())).await.is_err() {
        return RoundEnd::Disconnected;
    }

    // 出站通道：桥任务把中继帧统一交给写任务
    let (out_tx, mut out_rx) = mpsc::channel::<String>(256);
    let write_task = tokio::spawn(async move {
        while let Some(text) = out_rx.recv().await {
            if sink.send(Message::Text(text)).await.is_err() {
                break;
            }
        }
    });

    // 收包：等 registered
    let first = tokio::time::timeout(Duration::from_secs(10), stream.next()).await;
    let registered_text = match first {
        Ok(Some(Ok(Message::Text(t)))) => t,
        _ => {
            write_task.abort();
            return RoundEnd::Disconnected;
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&registered_text) {
        Ok(v) => v,
        Err(_) => {
            write_task.abort();
            return RoundEnd::Disconnected;
        }
    };
    match v["type"].as_str() {
        Some("registered") => {}
        Some("register.failed") => {
            // device_key 冲突等致命配置错误：重连无意义
            log::error!("[remote] relay register rejected: {}", registered_text);
            write_task.abort();
            RELAY.lock().enabled = false;
            return RoundEnd::Cancelled;
        }
        _ => {
            write_task.abort();
            return RoundEnd::Disconnected;
        }
    }

    {
        let mut st = RELAY.lock();
        st.connected = true;
    }
    crate::gateway::sync_relay_status();
    // 申请配对码（带预生成 secret；DEVICE_TX 尚未挂载，经 out_tx 直发）
    let _ = out_tx.try_send(pair_create_msg().to_string());
    // 挂载设备出站通道（按需重申配对码等设备侧主动请求经此发送）
    *DEVICE_TX.lock() = Some(out_tx.clone());
    log::info!("[remote] relay registered, device_id={}", device_id);

    // 接收循环：keepalive 定时 ping（防反代掐断空闲连接），select 代际取消
    let mut ping = tokio::time::interval(KEEPALIVE);
    ping.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut end = RoundEnd::Disconnected;

    loop {
        tokio::select! {
            _ = ping.tick() => {
                if out_tx.send(r#"{"type":"ping"}"#.to_string()).await.is_err() {
                    break;
                }
            }
            _ = gen_rx.changed() => {
                end = RoundEnd::Cancelled;
                break;
            }
            msg = stream.next() => {
                let msg = match msg {
                    Some(Ok(m)) => m,
                    _ => break,
                };
                let Message::Text(text) = msg else {
                    if matches!(msg, Message::Close(_)) {
                        break;
                    }
                    continue;
                };
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
                    continue;
                };
                match v["type"].as_str() {
                    Some("pair.created") => {
                        let code = v["code"].as_str().unwrap_or("").to_string();
                        // 配对码敏感，日志只留前 3 位（完整码经 UI 展示/二维码给出）
                        log::info!("[remote] relay pair code: {}***", &code[..3.min(code.len())]);
                        let mut st = RELAY.lock();
                        st.pair_code = code;
                        st.pair_code_at = Some(Instant::now());
                        drop(st);
                        crate::gateway::sync_relay_status();
                    }
                    Some("pair.granted") => {
                        // relay fallback（配对时 pair.create 未带 secret，即旧版桌面）
                        // 签发的 secret 下发：固化进持久列表，本桌面升级后该手机不失效
                        if let Some(secret) = v["secret"].as_str().filter(|s| is_32_hex(s)) {
                            persist_granted_secret(secret);
                        }
                    }
                    Some("data") => {
                        let from = v["from"].as_u64().unwrap_or(0);
                        if from == 0 {
                            continue;
                        }
                        // 首见连接 → 分配本地 conn_id（全局命名空间，与局域网共用）
                        let (local_id, first_seen) = {
                            let mut bridged = BRIDGED_CONNS.lock();
                            match bridged.get(&from) {
                                Some(&id) => (id, false),
                                None => {
                                    let id = next_conn_id();
                                    bridged.insert(from, id);
                                    (id, true)
                                }
                            }
                        };
                        if first_seen {
                            // 建桥：REMOTE_STATE 出站消息封装为中继层 data{to} 帧回程
                            let out_tx = out_tx.clone();
                            let (tx, mut rx) = mpsc::channel::<ServerMessage>(
                                crate::remote_state::CONN_CHANNEL_CAPACITY,
                            );
                            REMOTE_STATE.add_conn(local_id, tx, true);
                            tokio::spawn(async move {
                                while let Some(msg) = rx.recv().await {
                                    let Ok(payload) = serde_json::to_value(&msg) else { continue };
                                    let frame = serde_json::json!({
                                        "type": "data",
                                        "to": from,
                                        "payload": payload,
                                    });
                                    if out_tx.send(frame.to_string()).await.is_err() {
                                        break;
                                    }
                                }
                            });
                            log::info!("[remote] relay client {} bridged (local {})", from, local_id);
                        }
                        // 应用层消息：与局域网直连同一条处理路径
                        //（经 gateway::dispatch——多实例时按路由表转发成员实例）
                        if let Ok(client_msg) =
                            serde_json::from_value::<ClientMessage>(v["payload"].clone())
                        {
                            crate::gateway::dispatch(local_id, &client_msg).await;
                        }
                    }
                    Some("client.disconnected") => {
                        let conn = v["conn"].as_u64().unwrap_or(0);
                        if conn != 0 {
                            if let Some(local_id) = BRIDGED_CONNS.lock().remove(&conn) {
                                REMOTE_STATE.remove_conn(local_id);
                                log::info!("[remote] relay client {} disconnected", conn);
                            }
                        }
                    }
                    Some("replaced") => {
                        end = RoundEnd::Replaced;
                        break;
                    }
                    _ => {} // registered / pong / 未知类型
                }
            }
        }
    }

    write_task.abort();
    *DEVICE_TX.lock() = None;
    end
}

/// 桌面校验中继手机 token 失败后踢其连接：relay 向该手机下发
/// hello.error(reason) 并断开（校验在桌面、连接在 relay，不踢则恶意
/// 客户端可无视错误长期占住 clients 表）。本地连接与桥接映射由 relay
/// 的 client.disconnected 回环清理。
pub fn kick_relay_client(local_conn_id: u64, reason: &str) {
    // BRIDGED_CONNS 为 relay→local，反查 local 对应的 relay conn_id
    let Some(relay_conn) = BRIDGED_CONNS
        .lock()
        .iter()
        .find(|(_, &local)| local == local_conn_id)
        .map(|(&relay, _)| relay)
    else {
        return;
    };
    let Some(tx) = DEVICE_TX.lock().clone() else {
        return;
    };
    let frame = serde_json::json!({
        "type": "client.kick",
        "conn": relay_conn,
        "reason": reason,
    });
    if tx.try_send(frame.to_string()).is_err() {
        log::debug!("[remote] kick frame dropped (relay channel closed)");
    }
}
