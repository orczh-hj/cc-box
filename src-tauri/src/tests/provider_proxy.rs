//! Provider 本地代理测试：路由表（激活快照 / 能力令牌 / 版本淘汰 / 重启恢复）与 loopback 服务端到端。
//!
//! 期望值来源：
//! - 本地代理对 Claude Code 的契约：`ANTHROPIC_BASE_URL = http://127.0.0.1:<port>/p/<route_id>`、
//!   `ANTHROPIC_AUTH_TOKEN = <local_token>`，请求必须同时带对 route 与令牌
//! - SHA-256（FIPS 180-4）：令牌与配置摘要的哈希算法，格式跨版本必须稳定
//! - 路由生命周期是 CC-Box 的产品规则：每个 Provider 最多保留 3 个版本、删除 Provider 立即撤销、
//!   配置变了旧路由明确失败而不是悄悄切到新配置

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::provider_protocol::{AuthStyle, ProviderProtocol, ResolvedProvider};
use crate::provider_proxy::routes::{
    config_digest, ActivationSnapshot, ProxyRoute, RouteLookup, RouteTable, MAX_ROUTES_PER_PROVIDER,
};
use crate::providers::ProviderMeta;

fn snapshot(provider_id: &str, api_key: &str, digest: &str) -> ActivationSnapshot {
    ActivationSnapshot {
        provider_id: provider_id.to_string(),
        resolved: ResolvedProvider {
            protocol: ProviderProtocol::OpenAiChat,
            base_url: "https://api.openai.com/v1".to_string(),
            api_key: api_key.to_string(),
            auth: AuthStyle::Bearer,
            is_full_url: false,
            codex_fast_mode: false,
            model: "gpt-4o".to_string(),
        },
        config_digest: digest.to_string(),
    }
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn live(table: &RouteTable, route: &ProxyRoute) -> ActivationSnapshot {
    let id = route.base_url.rsplit("/p/").next().unwrap();
    match table.resolve(id, &route.local_token) {
        RouteLookup::Live(snapshot) => (*snapshot).clone(),
        other => panic!("expected a live route, got {other:?}"),
    }
}

// 激活产出运行时投影：loopback 地址 + 不透明 route + 高熵能力令牌；route 与令牌必须同时正确
#[test]
fn ProxyRoutes_Activate_001() {
    let mut table = RouteTable::new(43123);
    let route = table.activate(snapshot("p1", "sk-real-upstream-key", "d1"));

    assert_eq!(route.base_url, format!("http://127.0.0.1:43123/p/{}", route_id(&route)));
    let id = route_id(&route);
    assert_eq!(id.len(), 64, "route id is 256-bit-ish hex");
    assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(route.local_token.len(), 64);
    assert!(route.local_token.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(id, route.local_token, "route id and token are independent secrets");

    match table.resolve(&id, &route.local_token) {
        RouteLookup::Live(found) => {
            assert_eq!(found.provider_id, "p1");
            assert_eq!(found.resolved.api_key, "sk-real-upstream-key");
        }
        other => panic!("expected live, got {other:?}"),
    }
    assert!(matches!(table.resolve(&id, "wrong-token"), RouteLookup::Unknown));
    assert!(matches!(table.resolve("deadbeef", &route.local_token), RouteLookup::Unknown));
    assert!(matches!(table.resolve("", &route.local_token), RouteLookup::Unknown));
}

fn route_id(route: &ProxyRoute) -> String {
    route.base_url.rsplit("/p/").next().unwrap().to_string()
}

// 同一 Provider 两次激活（中间改了 Key 但旧终端还在用旧路由）：两个路由各自绑定当时的快照
#[test]
fn ProxyRoutes_SnapshotPerActivation_002() {
    let mut table = RouteTable::new(43123);
    let before = table.activate(snapshot("p1", "sk-old", "digest-old"));
    let after = table.activate(snapshot("p1", "sk-new", "digest-new"));

    assert_ne!(route_id(&before), route_id(&after));
    assert_eq!(live(&table, &before).resolved.api_key, "sk-old", "the old terminal keeps its snapshot");
    assert_eq!(live(&table, &after).resolved.api_key, "sk-new");
}

// 每个 Provider 最多保留 3 个版本：第 4 次激活淘汰最旧的；别的 Provider 不受影响
#[test]
fn ProxyRoutes_EvictOldest_003() {
    let mut table = RouteTable::new(43123);
    assert_eq!(MAX_ROUTES_PER_PROVIDER, 3);
    let other = table.activate(snapshot("other", "k", "d"));
    let routes: Vec<ProxyRoute> = (0..4).map(|i| table.activate(snapshot("p1", "k", &format!("d{i}")))).collect();

    assert!(matches!(table.resolve(&route_id(&routes[0]), &routes[0].local_token), RouteLookup::Unknown), "oldest evicted");
    for route in &routes[1..] {
        assert!(matches!(table.resolve(&route_id(route), &route.local_token), RouteLookup::Live(_)));
    }
    assert!(matches!(table.resolve(&route_id(&other), &other.local_token), RouteLookup::Live(_)));
}

// 删除 Provider 立即撤销它的全部路由；返回撤销数量；其他 Provider 不受影响
#[test]
fn ProxyRoutes_RevokeProvider_004() {
    let mut table = RouteTable::new(43123);
    let a1 = table.activate(snapshot("a", "k", "d1"));
    let a2 = table.activate(snapshot("a", "k", "d2"));
    let b = table.activate(snapshot("b", "k", "d3"));

    assert_eq!(table.revoke_provider("a"), 2);
    assert!(matches!(table.resolve(&route_id(&a1), &a1.local_token), RouteLookup::Unknown));
    assert!(matches!(table.resolve(&route_id(&a2), &a2.local_token), RouteLookup::Unknown));
    assert!(matches!(table.resolve(&route_id(&b), &b.local_token), RouteLookup::Live(_)));
    assert_eq!(table.revoke_provider("a"), 0, "revoking twice is a no-op");
}

// 运行文件只存端口、令牌哈希、Provider ID、配置摘要：不含明文令牌、上游 Key；
// 令牌哈希就是 SHA-256(令牌) 的十六进制（跨版本稳定）
#[test]
fn ProxyRoutes_PersistedHasNoSecrets_005() {
    let mut table = RouteTable::new(43123);
    let route = table.activate(snapshot("p1", "sk-real-upstream-key", "digest-1"));
    let persisted: Value = serde_json::to_value(table.to_persisted()).unwrap();
    let raw = persisted.to_string();

    assert_eq!(persisted["version"], json!(1));
    assert_eq!(persisted["port"], json!(43123));
    assert_eq!(persisted["routes"].as_array().unwrap().len(), 1);
    let entry = &persisted["routes"][0];
    assert_eq!(entry["routeId"], json!(route_id(&route)));
    assert_eq!(entry["providerId"], json!("p1"));
    assert_eq!(entry["tokenHash"], json!(sha256_hex(&route.local_token)));
    // 配置摘要原样保存（生产中它本身就是 config_digest 算出的 SHA-256 十六进制）
    assert_eq!(entry["configDigest"], json!("digest-1"));

    assert!(!raw.contains(&route.local_token), "token plaintext never persisted");
    assert!(!raw.contains("sk-real-upstream-key"), "upstream key never persisted");
    assert!(!raw.contains("api.openai.com"), "upstream url stays in providers.json / memory");
}

// Broker 重启恢复：配置摘要没变的 Provider 从 providers.json 重建快照（原令牌仍可用）；
// 摘要变了的旧路由保留但明确失效（Stale），不悄悄切到新配置；Provider 已不存在则丢弃
#[test]
fn ProxyRoutes_Restore_006() {
    let mut table = RouteTable::new(43123);
    let same = table.activate(snapshot("same", "sk-same", "dg-same"));
    let changed = table.activate(snapshot("changed", "sk-before-edit", "dg-changed"));
    let gone = table.activate(snapshot("gone", "sk-gone", "dg-gone"));
    let persisted = table.to_persisted();

    // 重启后从 providers.json 重建出来的「当前配置」
    let rebuilt = RouteTable::restore(persisted, |provider_id, _digest| match provider_id {
        "same" => Some(snapshot("same", "sk-same", "dg-same")),
        // 用户在 Broker 没运行时改了 Key：摘要对不上
        "changed" => Some(snapshot("changed", "sk-after-edit", "dg-EDITED")),
        // Provider 已被删除（或现在不合法）
        _ => None,
    });

    assert!(matches!(
        rebuilt.resolve(&route_id(&same), &same.local_token),
        RouteLookup::Live(ref s) if s.resolved.api_key == "sk-same"
    ));
    assert!(
        rebuilt.resolve(&route_id(&same), "wrong").is_unknown(),
        "restored routes still verify the token against the stored hash"
    );
    assert!(
        rebuilt.resolve(&route_id(&changed), &changed.local_token).is_stale(),
        "a changed provider must fail loudly, not forward to the new config"
    );
    assert!(rebuilt.resolve(&route_id(&gone), &gone.local_token).is_unknown(), "deleted provider's route is dropped");

    // 失效路由再重启一次仍然是失效（不会被下次恢复洗成可用或丢失）
    let again = RouteTable::restore(rebuilt.to_persisted(), |provider_id, _| match provider_id {
        "same" => Some(snapshot("same", "sk-same", "dg-same")),
        "changed" => Some(snapshot("changed", "sk-after-edit", "dg-EDITED")),
        _ => None,
    });
    assert!(again.resolve(&route_id(&changed), &changed.local_token).is_stale());
}

// 配置摘要：同一份配置摘要不变（与 JSON 键序无关）；Key、协议、通用配置变了摘要就变
#[test]
fn ProxyRoutes_ConfigDigest_001() {
    let meta = ProviderMeta {
        api_format: Some("openai_chat".to_string()),
        common_config_enabled: Some(true),
        ..Default::default()
    };
    let a = config_digest(Some(&meta),&json!({ "env": { "ANTHROPIC_BASE_URL": "https://x/v1", "ANTHROPIC_AUTH_TOKEN": "k1" }, "permissions": { "allow": [] } }));
    let b = config_digest(Some(&meta),&json!({ "permissions": { "allow": [] }, "env": { "ANTHROPIC_AUTH_TOKEN": "k1", "ANTHROPIC_BASE_URL": "https://x/v1" } }));
    assert_eq!(a, b);
    assert_eq!(a.len(), 64);

    let other_key = config_digest(Some(&meta),&json!({ "env": { "ANTHROPIC_BASE_URL": "https://x/v1", "ANTHROPIC_AUTH_TOKEN": "k2" }, "permissions": { "allow": [] } }));
    assert_ne!(a, other_key, "rotating the key changes the digest");
    let mut other_protocol = meta.clone();
    other_protocol.api_format = Some("openai_responses".to_string());
    assert_ne!(a, config_digest(Some(&other_protocol),&json!({ "env": { "ANTHROPIC_BASE_URL": "https://x/v1", "ANTHROPIC_AUTH_TOKEN": "k1" }, "permissions": { "allow": [] } })));
    assert_ne!(a, config_digest(Some(&meta),&json!({ "env": { "ANTHROPIC_BASE_URL": "https://x/v1", "ANTHROPIC_AUTH_TOKEN": "k1", "CLAUDE_CODE_MAX_CONTEXT_TOKENS": "272000" }, "permissions": { "allow": [] } })), "common-config values reach the upstream too");

    // 与上游无关的 meta 字段不参与：改笔记类的开关不该让旧路由失效
    let mut irrelevant = meta.clone();
    irrelevant.endpoint_auto_select = Some(true);
    assert_eq!(a, config_digest(Some(&irrelevant),&json!({ "env": { "ANTHROPIC_BASE_URL": "https://x/v1", "ANTHROPIC_AUTH_TOKEN": "k1" }, "permissions": { "allow": [] } })));
}

// 摘要与运行文件都不回显配置内容
#[test]
fn ProxyRoutes_DigestHidesContent_002() {
    let digest = config_digest(None, &json!({ "env": { "ANTHROPIC_AUTH_TOKEN": "SECRET-KEY-VALUE" } }));
    assert!(!digest.contains("SECRET"));
    let snapshot = snapshot("p1", "SECRET-KEY-VALUE", "d");
    let debug = format!("{snapshot:?}");
    assert!(!debug.contains("SECRET-KEY-VALUE"), "snapshot Debug must redact the upstream key: {debug}");
    let route = ProxyRoute { base_url: "http://127.0.0.1:1/p/abc".to_string(), local_token: "LOCAL-TOKEN-SECRET".to_string() };
    assert!(!format!("{route:?}").contains("LOCAL-TOKEN-SECRET"));
    let value: Value = serde_json::to_value(&route).unwrap();
    assert_eq!(value, json!({ "baseUrl": "http://127.0.0.1:1/p/abc", "localToken": "LOCAL-TOKEN-SECRET" }), "camelCase on the wire");
}
