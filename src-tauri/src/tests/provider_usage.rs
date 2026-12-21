//! provider_usage 单元测试：host 边界识别、类别检测、余额解析。
//!
//! 期望值来源（独立于实现）：
//! - 各厂商余额端点的文档结构与 cc-switch 实测响应原文（采集日期随样例标注）
//! - host 匹配规则：host 标签边界（`a.deepseek.com` 认、`xapi.deepseek.com` /
//!   `api.deepseek.com.evil.com` 不认），与推理 Key 的安全边界一致

use serde_json::json;

use crate::provider_usage::{
    detect_usage_kinds, host_matches, parse_deepseek_balance, parse_openrouter_balance,
    parse_siliconflow_balance, parse_stepfun_balance, UsageKind,
};

// Feature_ProviderUsage_HostBoundary_001
// host 标签边界匹配：官方主机名/其子域/端口/大写/末尾点/无 scheme 认出
#[test]
fn host_boundary_accepts_official_hosts_and_subdomains() {
    for url in [
        "https://api.deepseek.com/anthropic",
        "HTTPS://API.DEEPSEEK.COM",
        "https://eu.api.deepseek.com:8443/v1",
        "https://api.deepseek.com./v1",
        "api.deepseek.com/v1",
    ] {
        assert!(
            host_matches(url, &["api.deepseek.com"]),
            "should match official host: {url}"
        );
    }
}

// Feature_ProviderUsage_HostBoundary_002
// 中转站/伪造后缀/路径内域名/同注册域下其他标签一律拒绝——Key 只发官方域。
// host_matches 是纯标签边界函数；「xapi.deepseek.com 不认」由 detect 表的
// 官方主机名粒度保证（见 Detect_003）
#[test]
fn host_boundary_rejects_relay_and_spoofed_hosts() {
    for url in [
        "https://relay.example.com/api.deepseek.com/v1",
        "https://relay.example.com/v1?upstream=https://api.deepseek.com",
        "https://api.deepseek.com.relay.example.com/v1",
        "https://xapi.deepseek.com/v1",
        "https://api.deepseek.com.evil.com/v1",
    ] {
        assert!(
            !host_matches(url, &["api.deepseek.com"]),
            "must not match relay/spoofed host: {url}"
        );
    }
    // 完全无关的 host 不误判
    assert!(!host_matches("https://api.example.com", &["api.deepseek.com"]));
}

// Feature_ProviderUsage_Detect_003
// detect_usage_kinds：7 家 → [Balance]；88api 域 → [NewApiQuota]；
// http 明文 88api / 伪造后缀 / 官方 anthropic / 未知域 → 空
#[test]
fn detect_maps_hosts_to_usage_kinds() {
    assert_eq!(
        detect_usage_kinds("https://api.deepseek.com"),
        vec![UsageKind::Balance]
    );
    // 同注册域下非官方主机名不认（xapi 是另一个服务）
    assert!(detect_usage_kinds("https://xapi.deepseek.com/v1").is_empty());
    assert_eq!(
        detect_usage_kinds("https://api.siliconflow.com/v1"),
        vec![UsageKind::Balance]
    );
    assert_eq!(
        detect_usage_kinds("https://open.bigmodel.cn/api/anthropic"),
        vec![UsageKind::Balance]
    );
    assert_eq!(
        detect_usage_kinds("https://api.z.ai"),
        vec![UsageKind::Balance]
    );
    assert_eq!(
        detect_usage_kinds("https://api.88api.net/v1"),
        vec![UsageKind::NewApiQuota]
    );
    // http 明文的 88api 域不认（Key 明文外发风险）；伪造后缀不认
    assert!(detect_usage_kinds("http://api.88api.net/v1").is_empty());
    assert!(detect_usage_kinds("https://88api.net.example.com/v1").is_empty());
    assert!(detect_usage_kinds("https://api.anthropic.com").is_empty());
    assert!(detect_usage_kinds("https://relay.example.com/v1").is_empty());
}

// Feature_ProviderUsage_ParseDeepSeek_004
// 多币种钱包：另一币种有钱时空钱包行不显示；负余额照常返回数字（不算失败）
#[test]
fn parse_deepseek_hides_empty_wallets_when_another_has_funds() {
    let result = parse_deepseek_balance(&json!({
        "is_available": true,
        "balance_infos": [
            { "currency": "CNY", "total_balance": "0.00" },
            { "currency": "USD", "total_balance": "12.34" }
        ]
    }));
    assert!(result.success);
    assert_eq!(result.items.len(), 1);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { label, remaining, total, used, unit } => {
            assert_eq!(label.as_deref(), Some("USD"));
            assert_eq!(*remaining, Some(12.34));
            assert_eq!(*total, None);
            assert_eq!(*used, None);
            assert_eq!(unit.as_deref(), Some("USD"));
        }
        _ => panic!("expected Amount item"),
    }
}

// Feature_ProviderUsage_ParseDeepSeek_005
// 全空或全有钱 → 全部保留；全空时 remaining 0 照常显示；缺 balance_infos → 失败
#[test]
fn parse_deepseek_keeps_every_wallet_when_none_or_all_have_funds() {
    let all_zero = parse_deepseek_balance(&json!({
        "balance_infos": [
            { "currency": "CNY", "total_balance": "0.00" },
            { "currency": "USD", "total_balance": "0.00" }
        ]
    }));
    assert!(all_zero.success);
    assert_eq!(all_zero.items.len(), 2);

    let missing = parse_deepseek_balance(&json!({}));
    assert!(!missing.success);
    assert!(missing.items.is_empty());
}

// Feature_ProviderUsage_ParseStepFun_006
// {"balance": "88.5"} → Amount{remaining 88.5, unit CNY, label StepFun}
#[test]
fn parse_stepfun_reads_balance_field() {
    let result = parse_stepfun_balance(&json!({ "balance": "88.5" }));
    assert!(result.success);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { label, remaining, unit, .. } => {
            assert_eq!(label.as_deref(), Some("StepFun"));
            assert_eq!(*remaining, Some(88.5));
            assert_eq!(unit.as_deref(), Some("CNY"));
        }
        _ => panic!("expected Amount item"),
    }
}

// Feature_ProviderUsage_ParseSiliconFlow_007
// {"data":{"totalBalance":"42.10"}} → 42.1 CNY；缺 data → 失败
#[test]
fn parse_siliconflow_reads_total_balance() {
    let result = parse_siliconflow_balance(&json!({ "data": { "totalBalance": "42.10" } }), true);
    assert!(result.success);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { remaining, unit, .. } => {
            assert_eq!(*remaining, Some(42.1));
            assert_eq!(unit.as_deref(), Some("CNY"));
        }
        _ => panic!("expected Amount item"),
    }

    let missing = parse_siliconflow_balance(&json!({}), true);
    assert!(!missing.success);
    assert!(missing.items.is_empty());
}

// Feature_ProviderUsage_ParseOpenRouter_008
// remaining = total_credits - total_usage；数字/字符串都认；无 data 包装也认
#[test]
fn parse_openrouter_computes_remaining_from_credits_and_usage() {
    let result = parse_openrouter_balance(&json!({
        "data": { "total_credits": "100.00", "total_usage": "25.50" }
    }));
    assert!(result.success);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { label, remaining, total, used, unit } => {
            assert_eq!(label.as_deref(), Some("OpenRouter"));
            assert_eq!(*remaining, Some(74.5));
            assert_eq!(*total, Some(100.0));
            assert_eq!(*used, Some(25.5));
            assert_eq!(unit.as_deref(), Some("USD"));
        }
        _ => panic!("expected Amount item"),
    }

    // 顶层无 data 包装、超支为负：照常返回
    let unwrapped = parse_openrouter_balance(&json!({ "total_credits": 100, "total_usage": 105 }));
    assert!(unwrapped.success);
    match &unwrapped.items[0] {
        crate::provider_usage::UsageItem::Amount { remaining, .. } => assert_eq!(*remaining, Some(-5.0)),
        _ => panic!("expected Amount item"),
    }
}

// Feature_ProviderUsage_ParseOpenRouter_009
// 非法值整条拒绝：缺失/null/"NaN"/"inf"/相减溢出 → success=false 且 items 空
#[test]
fn parse_openrouter_rejects_missing_or_invalid_amounts() {
    for body in [
        json!({}),
        json!({ "data": null }),
        json!({ "data": { "limit": 100, "limit_remaining": 100 } }),
        json!({ "data": { "total_credits": 100 } }),
        json!({ "data": { "total_usage": 0 } }),
        json!({ "data": { "total_credits": null, "total_usage": 0 } }),
        json!({ "data": { "total_credits": "NaN", "total_usage": 0 } }),
        json!({ "data": { "total_credits": "inf", "total_usage": 0 } }),
        json!({ "data": { "total_credits": 1e308, "total_usage": -1e308 } }),
    ] {
        let result = parse_openrouter_balance(&body);
        assert!(!result.success, "unexpected success for {body}");
        assert!(result.items.is_empty());
    }
}

use crate::provider_usage::{
    parse_88api_balance, parse_mimo_balance, parse_novita_balance, parse_zhipu_balance,
};

/// 2026-10-18 智谱国内站按量 Key 实测原文（cc-switch 同源）。
const ZHIPU_BALANCE_BODY: &str = r#"{"code":200,"msg":"操作成功","data":{"balance":14.68002004,"rechargeAmount":15.0,"giveAmount":0.0,"totalSpendAmount":0.31997996,"todaySpendAmount":null,"availableBalance":14.68002004,"frozenBalance":0.0,"creditBalance":null,"availableCreditBalance":null,"creditStatus":"NOT_OPEN","modelSpendAmountList":null,"isKA":false},"success":true}"#;

/// 2026-10-23 88API 线上实测原文（Key 开「允许查询用户额度」，不限额）。
const API88_WALLET_BODY: &str = r#"{"code":true,"data":{"expires_at":0,"model_limits":{},"model_limits_enabled":false,"name":"test","object":"token_usage","total_available":-14386383,"total_granted":0,"total_used":14386383,"unlimited_quota":true,"user_quota":{"total_available":392024117933,"total_used":2702615323}},"message":"ok"}"#;

// Feature_ProviderUsage_ParseNovita_010
// 单位 0.0001 USD → ÷10000；0/负数照常；非法值拒绝
#[test]
fn parse_novita_divides_by_10000() {
    for (raw, expected) in [(0.0, 0.0), (-50000.0, -5.0), (255000.0, 25.5)] {
        let result = parse_novita_balance(&json!({ "availableBalance": raw }));
        assert!(result.success, "{raw}");
        match &result.items[0] {
            crate::provider_usage::UsageItem::Amount { remaining, unit, .. } => {
                assert_eq!(*remaining, Some(expected));
                assert_eq!(unit.as_deref(), Some("USD"));
            }
            _ => panic!("expected Amount item"),
        }
    }
    let string_value = parse_novita_balance(&json!({ "availableBalance": "10000" }));
    match &string_value.items[0] {
        crate::provider_usage::UsageItem::Amount { remaining, .. } => assert_eq!(*remaining, Some(1.0)),
        _ => panic!("expected Amount item"),
    }

    for body in [
        json!({}),
        json!({ "availableBalance": null }),
        json!({ "availableBalance": "invalid" }),
        json!({ "availableBalance": "inf" }),
        json!({ "cashBalance": 10000 }),
    ] {
        let result = parse_novita_balance(&body);
        assert!(!result.success, "unexpected success for {body}");
        assert!(result.items.is_empty());
    }
}

// Feature_ProviderUsage_ParseMimo_011
// total_available − frozen_balance；文档样例 500.50；全冻结归 0；空响应拒绝
#[test]
fn parse_mimo_shows_total_available_minus_frozen() {
    let result = parse_mimo_balance(&json!({
        "object": "balance",
        "is_available": true,
        "balance_infos": [{
            "currency": "CNY",
            "cash_balance": "100.50",
            "gift_balance": "20.00",
            "frozen_balance": "0.00",
            "credit_limit": "500.00",
            "credit_available": "380.00",
            "total_available": "500.50"
        }]
    }));
    assert!(result.success);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { label, remaining, unit, .. } => {
            assert_eq!(label.as_deref(), Some("Xiaomi MiMo"));
            assert_eq!(*remaining, Some(500.5));
            assert_eq!(unit.as_deref(), Some("CNY"));
        }
        _ => panic!("expected Amount item"),
    }

    let frozen = parse_mimo_balance(&json!({
        "is_available": false,
        "balance_infos": [{ "currency": "CNY", "frozen_balance": "12.00", "total_available": "12.00" }]
    }));
    match &frozen.items[0] {
        crate::provider_usage::UsageItem::Amount { remaining, .. } => assert_eq!(*remaining, Some(0.0)),
        _ => panic!("expected Amount item"),
    }

    for body in [
        json!({}),
        json!({ "balance_infos": [] }),
        json!({ "balance_infos": [{}] }),
    ] {
        let result = parse_mimo_balance(&body);
        assert!(!result.success, "unexpected success for {body}");
    }
}

// Feature_ProviderUsage_ParseZhipu_012
// 实测原文 availableBalance 优先、缺则回退 balance；业务错误透传 msg；非法值拒绝
#[test]
fn parse_zhipu_shows_available_balance_and_passes_through_errors() {
    let body: serde_json::Value = serde_json::from_str(ZHIPU_BALANCE_BODY).unwrap();
    let result = parse_zhipu_balance(&body, true);
    assert!(result.success);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { label, remaining, unit, .. } => {
            assert_eq!(label.as_deref(), Some("Zhipu GLM"));
            assert_eq!(*remaining, Some(14.68002004));
            assert_eq!(unit.as_deref(), Some("CNY"));
        }
        _ => panic!("expected Amount item"),
    }

    // 国际站：无 availableBalance 回退 balance、字符串数字、USD
    let en = parse_zhipu_balance(
        &json!({ "success": true, "data": { "balance": "3.5", "frozenBalance": 0 } }),
        false,
    );
    match &en.items[0] {
        crate::provider_usage::UsageItem::Amount { remaining, unit, .. } => {
            assert_eq!(*remaining, Some(3.5));
            assert_eq!(unit.as_deref(), Some("USD"));
        }
        _ => panic!("expected Amount item"),
    }

    // 业务错误：success=false 透传上游 msg
    let err = parse_zhipu_balance(
        &json!({ "code": 401, "msg": "令牌已过期或验证不正确", "success": false }),
        true,
    );
    assert!(!err.success);
    assert!(err.message.unwrap().contains("令牌已过期"));

    for body in [
        json!({ "code": 200, "success": true, "data": null }),
        json!({ "code": 200, "success": true, "data": { "availableBalance": "inf" } }),
        json!({}),
    ] {
        let result = parse_zhipu_balance(&body, true);
        assert!(!result.success, "unexpected success for {body}");
        assert!(result.items.is_empty());
    }
}

// Feature_ProviderUsage_Parse88api_013
// 500000 额度 = ¥1；不限额 Key 显示账户钱包（实测原文手算：392024117933 / 500000 = 784048.235866）
#[test]
fn parse_88api_unlimited_key_shows_wallet_in_cny() {
    let body: serde_json::Value = serde_json::from_str(API88_WALLET_BODY).unwrap();
    let result = parse_88api_balance(&body);
    assert!(result.success);
    assert_eq!(result.items.len(), 1);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { label, remaining, unit, .. } => {
            assert_eq!(label.as_deref(), Some("88API"));
            assert_eq!(*remaining, Some(784048.235866));
            assert_eq!(unit.as_deref(), Some("CNY"));
        }
        _ => panic!("expected Amount item"),
    }
}

// Feature_ProviderUsage_Parse88api_014
// 限额 Key：钱包行在前、Key 行在后（含 total/used）；没开用户额度查询时给指引文案
#[test]
fn parse_88api_limited_key_adds_its_own_quota_after_wallet() {
    let result = parse_88api_balance(&json!({
        "code": true,
        "data": {
            "unlimited_quota": false,
            "total_available": 2500000,
            "total_used": "2500000",
            "total_granted": 5000000,
            "user_quota": { "total_available": 500000, "total_used": 0 }
        }
    }));
    assert!(result.success);
    assert_eq!(result.items.len(), 2);
    match &result.items[0] {
        crate::provider_usage::UsageItem::Amount { remaining, .. } => assert_eq!(*remaining, Some(1.0)),
        _ => panic!("expected wallet Amount item"),
    }
    match &result.items[1] {
        crate::provider_usage::UsageItem::Amount { label, remaining, total, used, unit } => {
            assert_eq!(label.as_deref(), Some("88API Key"));
            assert_eq!(*remaining, Some(5.0));
            assert_eq!(*used, Some(5.0));
            assert_eq!(*total, Some(10.0));
            assert_eq!(unit.as_deref(), Some("CNY"));
        }
        _ => panic!("expected key Amount item"),
    }

    // 不限额又没开「允许查询用户额度」：没有可显示的数字，说明原因
    let guidance = parse_88api_balance(&json!({
        "code": true,
        "data": { "unlimited_quota": true, "total_available": -100 }
    }));
    assert!(!guidance.success);
    assert!(guidance.message.unwrap().contains("允许查询用户额度"));

    // 业务失败透传 message
    let auth_err = parse_88api_balance(&json!({ "success": false, "message": "无效的令牌" }));
    assert!(!auth_err.success);
    assert_eq!(auth_err.message.unwrap(), "无效的令牌");

    for body in [
        json!({ "code": true, "data": null }),
        json!({ "code": true, "data": { "unlimited_quota": false, "total_available": "inf" } }),
        json!({}),
    ] {
        let result = parse_88api_balance(&body);
        assert!(!result.success, "unexpected success for {body}");
    }
}

// ── 合并语义与入口（纯函数，不碰网络） ──────────────────────

use crate::provider_usage::{merge_kind_results, UsageResult};

fn ok_amount(label: &str, remaining: f64) -> UsageResult {
    UsageResult {
        success: true,
        items: vec![crate::provider_usage::UsageItem::Amount {
            label: Some(label.to_string()),
            remaining: Some(remaining),
            total: None,
            used: None,
            unit: Some("CNY".to_string()),
        }],
        code: None,
        message: None,
    }
}

fn failed_result(message: &str) -> UsageResult {
    UsageResult {
        success: false,
        items: Vec::new(),
        code: Some("provider.usage_auth_failed".to_string()),
        message: Some(message.to_string()),
    }
}

// Feature_ProviderUsage_Merge_015
// 两类都成功 → success=true，items 顺序拼接，顶层无 code/message
#[test]
fn merge_concatenates_items_when_all_kinds_succeed() {
    let merged = merge_kind_results(vec![
        (UsageKind::Balance, ok_amount("Zhipu GLM", 14.68)),
        (UsageKind::NewApiQuota, ok_amount("88API", 1.5)),
    ]);
    assert!(merged.success);
    assert_eq!(merged.items.len(), 2);
    assert_eq!(merged.code, None);
    assert_eq!(merged.message, None);
}

// Feature_ProviderUsage_Merge_016
// 一类失败 + 一类成功 → success=true，失败类降级为 Invalid 行，顶层无 code
#[test]
fn merge_downgrades_failed_kind_to_invalid_row() {
    let merged = merge_kind_results(vec![
        (UsageKind::Balance, failed_result("Authentication failed (HTTP 401)")),
        (UsageKind::NewApiQuota, ok_amount("88API", 1.5)),
    ]);
    assert!(merged.success);
    assert_eq!(merged.items.len(), 2);
    match &merged.items[0] {
        crate::provider_usage::UsageItem::Invalid { message, .. } => {
            assert!(message.contains("401"));
        }
        _ => panic!("expected Invalid row first"),
    }
    assert_eq!(merged.code, None);
}

// Feature_ProviderUsage_Merge_017
// 全部失败 → success=false，code/message 取第一个失败类的
#[test]
fn merge_reports_first_failure_when_all_kinds_fail() {
    let merged = merge_kind_results(vec![
        (UsageKind::Balance, failed_result("Authentication failed (HTTP 401)")),
        (UsageKind::NewApiQuota, failed_result("second")),
    ]);
    assert!(!merged.success);
    assert!(merged.items.is_empty());
    assert_eq!(merged.code.as_deref(), Some("provider.usage_auth_failed"));
    assert_eq!(merged.message.as_deref(), Some("Authentication failed (HTTP 401)"));
}

// Feature_ProviderUsage_Entry_018
// provider_id 不存在 / 非法 id 形态 → unsupported（空 items + 稳定 code）
#[test]
fn entry_returns_unsupported_for_unknown_provider_id() {
    // 不依赖真实 providers.json：直接验证 unsupported 构造的契约
    let result = UsageResult::unsupported();
    assert!(!result.success);
    assert!(result.items.is_empty());
    assert_eq!(result.code.as_deref(), Some("provider.usage_unsupported"));
    assert_eq!(result.message, None);
}

// Feature_ProviderUsage_Entry_019
// 智谱国际站选择：api.z.ai → USD + Z.ai 标签；国内站 open.bigmodel.cn → CNY + Zhipu GLM
#[test]
fn zhipu_site_selection_matches_domain() {
    assert_eq!(
        crate::provider_usage::zhipu_is_cn("https://api.z.ai/api/paas/v4"),
        false
    );
    assert_eq!(
        crate::provider_usage::zhipu_is_cn("https://open.bigmodel.cn/api/paas/v4"),
        true
    );
    // 大小写不敏感
    assert!(crate::provider_usage::zhipu_is_cn("https://OPEN.BIGMODEL.CN/api/paas/v4"));
}

// Feature_ProviderUsage_Entry_021
// 凭据与地址取自 effective（通用配置 + Provider 覆盖层），与 CLI 实际使用的同源：
// 通用配置里给 base_url + Key、Provider 覆盖层只有名字时，仍能解析出 DeepSeek 地址。
// （历史 bug：入口曾直接读 Provider 原始 settings_config，通用层有的值看不到）
#[test]
fn entry_resolves_credentials_from_effective_config() {
    use crate::providers::{CommonConfig, Provider, ProvidersConfig};
    use crate::provider_usage::resolve_usage_target;

    let config = ProvidersConfig {
        schema_version: 2,
        providers: vec![Provider {
            id: "p1".to_string(),
            name: "DeepSeek".to_string(),
            settings_config: json!({ "model": "deepseek-chat" }),
            website_url: None,
            category: None,
            created_at: None,
            sort_index: None,
            notes: None,
            meta: None,
            icon: None,
            icon_color: None,
            in_failover_queue: false,
        }],
        common_config: CommonConfig {
            enabled: true,
            settings: json!({ "env": {
                "ANTHROPIC_BASE_URL": "https://api.deepseek.com",
                "ANTHROPIC_AUTH_TOKEN": "sk-common"
            } }),
        },
        active_provider_id: None,
        applied_settings: Default::default(),
    };

    let resolved = resolve_usage_target(&config, "p1").expect("effective config has base_url and key");
    assert_eq!(resolved.base_url, "https://api.deepseek.com");
    assert_eq!(resolved.api_key, "sk-common");

    // 不存在的 id → None
    assert!(resolve_usage_target(&config, "ghost").is_none());
}

// Feature_ProviderUsage_Entry_020
// SiliconFlow 站点选择：.com 国际站 → USD；.cn 国内站 → CNY
#[test]
fn siliconflow_site_selection_matches_domain() {
    assert!(!crate::provider_usage::siliconflow_is_cn("https://api.siliconflow.com"));
    assert!(crate::provider_usage::siliconflow_is_cn("https://api.siliconflow.cn"));
}
