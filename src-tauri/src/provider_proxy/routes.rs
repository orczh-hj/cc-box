//! 激活路由：把一次 Provider 激活变成「不可猜测的本地地址 + 能力令牌」，并绑定当时的上游快照。
//!
//! Claude Code 的 settings.json 里只写 `http://127.0.0.1:<port>/p/<route_id>` 与能力令牌；
//! 真实上游地址 / Key 只在 Broker 内存里的快照中。请求按 route + 令牌找到快照，不看「当前激活的是谁」——
//! 所以切换 Provider、编辑但没重新激活，都不影响已经在跑的终端。
//!
//! 能力令牌明文只在激活时返回一次（由 GUI 写进 settings.json）；本表只留 SHA-256，
//! Broker 重启后据此继续校验。运行文件不含任何明文秘密。

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::provider_protocol::ResolvedProvider;
use crate::providers::ProviderMeta;

/// 每个 Provider 保留的最近激活版本数（旧终端可能还在用旧版本）
pub const MAX_ROUTES_PER_PROVIDER: usize = 3;

const RUNTIME_FILE_VERSION: u32 = 1;

/// 一次激活对应的不可变上游快照
#[derive(Clone)]
pub struct ActivationSnapshot {
    pub provider_id: String,
    pub resolved: ResolvedProvider,
    /// 生效配置的摘要（`config_digest`）：Broker 重启后据此判断旧路由还能不能重建
    pub config_digest: String,
}

impl std::fmt::Debug for ActivationSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActivationSnapshot")
            .field("provider_id", &self.provider_id)
            .field("protocol", &self.resolved.protocol)
            .field("config_digest", &self.config_digest)
            .finish()
    }
}

/// 写进 Claude settings 的运行时投影。能力令牌是本地回环上的一次性凭证，
/// 不是上游 Key；Debug 脱敏，序列化保持 camelCase 供 IPC 传递
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyRoute {
    /// `http://127.0.0.1:<port>/p/<route_id>`
    pub base_url: String,
    pub local_token: String,
}

impl std::fmt::Debug for ProxyRoute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyRoute")
            .field("base_url", &self.base_url)
            .field("local_token", &"***(redacted)")
            .finish()
    }
}

/// 生效配置的摘要：上游请求会用到的 meta 字段 + effective 配置整体。
/// 与上游无关的 meta（笔记、端点自动选择等）不参与，免得改个开关就让旧路由失效
pub fn config_digest(meta: Option<&ProviderMeta>, effective: &Value) -> String {
    let relevant_meta = meta
        .map(|m| {
            serde_json::json!({
                "apiFormat": m.api_format,
                "apiKeyField": m.api_key_field,
                "isFullUrl": m.is_full_url,
                "providerType": m.provider_type,
                "codexFastMode": m.codex_fast_mode,
                "commonConfigEnabled": m.common_config_enabled,
                "commonConfigRemoved": m.common_config_removed,
            })
        })
        .unwrap_or(Value::Null);
    let canonical = crate::provider_proxy::transform::canonical_json_string(&serde_json::json!({
        "meta": relevant_meta,
        "effective": effective,
    }));
    hex(&Sha256::digest(canonical.as_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(text: &str) -> [u8; 32] {
    Sha256::digest(text.as_bytes()).into()
}

/// 32 字节定长比较，耗时与内容无关
fn hash_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// 256 位十六进制随机串（两个 UUIDv4 simple 拼接，约 244 位随机）
fn random_hex() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

struct RouteRecord {
    provider_id: String,
    token_hash: [u8; 32],
    /// `None`：重启后 Provider 配置已变，路由明确失效
    snapshot: Option<Arc<ActivationSnapshot>>,
    /// 失效路由保留的旧摘要（只为了下次重启还能原样保留）
    stale_digest: Option<String>,
}

/// 请求命中的路由
#[derive(Debug)]
pub enum RouteLookup {
    Live(Arc<ActivationSnapshot>),
    /// 令牌正确，但这个路由对应的 Provider 配置在 Broker 重启前被改过：要求重新激活
    Stale,
    Unknown,
}

impl RouteLookup {
    #[cfg(test)]
    pub fn is_unknown(&self) -> bool {
        matches!(self, RouteLookup::Unknown)
    }

    #[cfg(test)]
    pub fn is_stale(&self) -> bool {
        matches!(self, RouteLookup::Stale)
    }
}

/// 运行文件内容（不含明文秘密）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersistedState {
    pub version: u32,
    /// 上次绑定的 loopback 端口；重启优先重绑
    pub port: u16,
    pub routes: Vec<PersistedRoute>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedRoute {
    pub route_id: String,
    pub provider_id: String,
    /// SHA-256(能力令牌) 的十六进制
    pub token_hash: String,
    pub config_digest: String,
}

/// 内存路由表；外层由 `parking_lot::Mutex` 保护（含能力令牌哈希，不实现 Debug）
pub struct RouteTable {
    port: u16,
    routes: HashMap<String, Arc<RouteRecord>>,
    /// 每个 Provider 的路由按激活先后排队，用于淘汰最旧版本
    history: HashMap<String, VecDeque<String>>,
}

impl RouteTable {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            routes: HashMap::new(),
            history: HashMap::new(),
        }
    }

    /// (可用路由数, 失效路由数)
    pub fn counts(&self) -> (usize, usize) {
        self.routes.values().fold((0, 0), |(live, stale), record| {
            if record.snapshot.is_some() {
                (live + 1, stale)
            } else {
                (live, stale + 1)
            }
        })
    }

    /// 新激活：生成 route 与能力令牌，返回运行时投影（令牌明文只在这一刻存在）
    pub fn activate(&mut self, snapshot: ActivationSnapshot) -> ProxyRoute {
        let route_id = random_hex();
        let local_token = random_hex();
        let provider_id = snapshot.provider_id.clone();
        self.insert(
            route_id.clone(),
            RouteRecord {
                provider_id,
                token_hash: sha256(&local_token),
                snapshot: Some(Arc::new(snapshot)),
                stale_digest: None,
            },
        );
        ProxyRoute {
            base_url: format!("http://127.0.0.1:{}/p/{route_id}", self.port),
            local_token,
        }
    }

    fn insert(&mut self, route_id: String, record: RouteRecord) {
        let provider_id = record.provider_id.clone();
        self.routes.insert(route_id.clone(), Arc::new(record));
        let queue = self.history.entry(provider_id).or_default();
        queue.push_back(route_id);
        while queue.len() > MAX_ROUTES_PER_PROVIDER {
            if let Some(oldest) = queue.pop_front() {
                self.routes.remove(&oldest);
            }
        }
    }

    /// 校验请求：route 与令牌都要对（令牌比的是哈希，常量时间）
    pub fn resolve(&self, route_id: &str, token: &str) -> RouteLookup {
        let Some(record) = self.routes.get(route_id) else {
            return RouteLookup::Unknown;
        };
        if !hash_eq(&record.token_hash, &sha256(token)) {
            return RouteLookup::Unknown;
        }
        match &record.snapshot {
            Some(snapshot) => RouteLookup::Live(Arc::clone(snapshot)),
            None => RouteLookup::Stale,
        }
    }

    /// 撤销 Provider 的全部路由（删除 Provider 时调用），返回撤销数量
    pub fn revoke_provider(&mut self, provider_id: &str) -> usize {
        let Some(queue) = self.history.remove(provider_id) else {
            return 0;
        };
        let count = queue.len();
        for route_id in queue {
            self.routes.remove(&route_id);
        }
        count
    }

    /// 导出运行文件内容
    pub fn to_persisted(&self) -> PersistedState {
        let mut routes: Vec<PersistedRoute> = self
            .routes
            .iter()
            .map(|(route_id, record)| PersistedRoute {
                route_id: route_id.clone(),
                provider_id: record.provider_id.clone(),
                token_hash: hex(&record.token_hash),
                config_digest: record
                    .snapshot
                    .as_ref()
                    .map(|s| s.config_digest.clone())
                    .or_else(|| record.stale_digest.clone())
                    .unwrap_or_default(),
            })
            .collect();
        routes.sort_by(|a, b| a.route_id.cmp(&b.route_id));
        PersistedState {
            version: RUNTIME_FILE_VERSION,
            port: self.port,
            routes,
        }
    }

    /// 重启恢复。`rebuild` 用 providers.json 里的当前配置重建某 Provider 的快照：
    /// 摘要一致 → 路由可用；摘要不一致 → 路由保留但失效（Stale）；返回 None（Provider 已不存在 / 不合法）→ 丢弃
    pub fn restore(
        persisted: PersistedState,
        rebuild: impl Fn(&str, &str) -> Option<ActivationSnapshot>,
    ) -> Self {
        let mut table = Self::new(persisted.port);
        for route in persisted.routes {
            let Ok(token_hash) = decode_hex32(&route.token_hash) else {
                continue;
            };
            // Provider 已不存在（或现在不合法）：没有可失效的对象，路由直接丢弃
            let Some(snapshot) = rebuild(&route.provider_id, &route.config_digest) else {
                continue;
            };
            let (snapshot, stale_digest) = if snapshot.config_digest == route.config_digest {
                (Some(Arc::new(snapshot)), None)
            } else {
                // 配置已变：保留路由与旧摘要，明确失效
                (None, Some(route.config_digest))
            };
            table.insert(
                route.route_id,
                RouteRecord {
                    provider_id: route.provider_id,
                    token_hash,
                    snapshot,
                    stale_digest,
                },
            );
        }
        table
    }
}

fn decode_hex32(text: &str) -> Result<[u8; 32], ()> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(());
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).map_err(|_| ())?;
    }
    Ok(out)
}
