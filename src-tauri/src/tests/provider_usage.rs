//! provider_usage 单元测试：host 边界识别、类别检测、余额解析。
//!
//! 期望值来源（独立于实现）：
//! - 各厂商余额端点的文档结构与 cc-switch 实测响应原文（采集日期随样例标注）
//! - host 匹配规则：host 标签边界（`a.deepseek.com` 认、`xapi.deepseek.com` /
//!   `api.deepseek.com.evil.com` 不认），与推理 Key 的安全边界一致

use serde_json::json;

use crate::provider_usage::{
    detect_vendors, host_matches, parse_deepseek_balance, parse_openrouter_balance,
    parse_siliconflow_balance, parse_stepfun_balance, UsageKind, Vendor,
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
// 识别表：各家官方主机名 → 对应厂商；http 明文 88api / 伪造后缀 / 官方 anthropic /
// 未知域 → 空
#[test]
fn detect_maps_hosts_to_vendors() {
    assert_eq!(detect_vendors("https://api.deepseek.com"), vec![Vendor::DeepSeek]);
    // 同注册域下非官方主机名不认（xapi 是另一个服务）
    assert!(detect_vendors("https://xapi.deepseek.com/v1").is_empty());
    assert_eq!(detect_vendors("https://api.siliconflow.com/v1"), vec![Vendor::SiliconFlow]);
    assert_eq!(
        detect_vendors("https://open.bigmodel.cn/api/anthropic"),
        vec![Vendor::Zhipu]
    );
    assert_eq!(detect_vendors("https://api.z.ai"), vec![Vendor::Zhipu]);
    assert_eq!(detect_vendors("https://api.88api.net/v1"), vec![Vendor::Api88]);
    // http 明文的 88api 域不认（Key 明文外发风险）；伪造后缀不认
    assert!(detect_vendors("http://api.88api.net/v1").is_empty());
    assert!(detect_vendors("https://88api.net.example.com/v1").is_empty());
    assert!(detect_vendors("https://api.anthropic.com").is_empty());
    assert!(detect_vendors("https://relay.example.com/v1").is_empty());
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

// Feature_ProviderUsage_Merge_018
// 任一类瞬时失败 → 整个结果按瞬时处理（入口据此 reject，前端保留上次成功值），
// 不把网络抖动显示成确定的失败行；即使另一类成功也一样
#[test]
fn merge_treats_any_transient_kind_as_transient() {
    let transient = UsageResult {
        success: false,
        items: Vec::new(),
        code: Some("provider.usage_transient".to_string()),
        message: None,
    };
    let merged = merge_kind_results(vec![
        (UsageKind::Balance, ok_amount("Zhipu GLM", 14.68)),
        (UsageKind::NewApiQuota, transient),
    ]);
    assert!(!merged.success);
    assert!(merged.items.is_empty());
    assert_eq!(merged.code.as_deref(), Some("provider.usage_transient"));
}

// Feature_ProviderUsage_Entry_019
// 单一注册表：识别出的厂商 → 它的官方端点与鉴权形态。用户地址只决定「认不认」
// 和站点（SiliconFlow / 智谱的国内外站、88API 的 origin），端点主机名不由用户输入拼出
#[test]
fn endpoint_routes_each_vendor_to_its_official_url() {
    use crate::provider_usage::{detect_vendors, endpoint, AuthShape};
    let bearer = AuthShape::Bearer;
    for (base_url, url, auth) in [
        ("https://api.deepseek.com/anthropic", "https://api.deepseek.com/user/balance", bearer),
        ("https://api.stepfun.ai/v1", "https://api.stepfun.com/v1/accounts", bearer),
        ("https://api.siliconflow.cn/v1", "https://api.siliconflow.cn/v1/user/info", bearer),
        ("https://api.siliconflow.com/v1", "https://api.siliconflow.com/v1/user/info", bearer),
        ("https://openrouter.ai/api/v1", "https://openrouter.ai/api/v1/credits", bearer),
        ("https://api.novita.ai/v1", "https://api.novita.ai/v3/user/balance", bearer),
        ("https://api.xiaomimimo.com/anthropic", "https://api.xiaomimimo.com/v1/platform/balance", bearer),
        ("https://open.bigmodel.cn/api/anthropic", "https://open.bigmodel.cn/api/biz/account/query-customer-account-report", AuthShape::Raw),
        ("https://api.z.ai/api/paas/v4", "https://api.z.ai/api/biz/account/query-customer-account-report", AuthShape::Raw),
        ("https://88api.ai/v1/", "https://88api.ai/api/usage/token/", bearer),
        ("https://api.88api.net:8443/v1", "https://api.88api.net:8443/api/usage/token/", bearer),
    ] {
        let vendors = detect_vendors(base_url);
        assert_eq!(vendors.len(), 1, "{base_url}");
        let (actual_url, actual_auth) = endpoint(vendors[0], base_url)
            .unwrap_or_else(|| panic!("no endpoint for {base_url}"));
        assert_eq!(actual_url, url, "{base_url}");
        assert_eq!(actual_auth, auth, "{base_url}");
    }
    // 中转站 / 伪造后缀 / 明文 http 的 88api → 不认任何厂商
    for base_url in [
        "https://api.deepseek.com.evil.com/v1",
        "https://relay.example.com/api.deepseek.com/v1",
        "http://api.88api.net/v1",
    ] {
        assert!(detect_vendors(base_url).is_empty(), "{base_url}");
    }
}

// Feature_ProviderUsage_Entry_022
// 上游答复分类：2xx JSON → 交给解析；401/403 → auth_failed；其余非 2xx / 非 JSON →
// http_error；请求没完成 → transient（入口据此 reject）
#[tokio::test]
async fn query_endpoint_classifies_upstream_replies() {
    use crate::provider_usage::{query_endpoint, JsonReply};

    let ok = query_endpoint(
        async { Ok(JsonReply::Body(json!({ "balance": "88.5" }))) },
        parse_stepfun_balance,
    )
    .await;
    assert!(ok.success);
    assert_eq!(ok.items.len(), 1);

    for status in [401u16, 403] {
        let denied = query_endpoint(async { Ok(JsonReply::Denied(status)) }, parse_stepfun_balance).await;
        assert!(!denied.success);
        assert_eq!(denied.code.as_deref(), Some("provider.usage_auth_failed"));
        assert!(denied.message.as_deref().unwrap().contains(&status.to_string()));
    }

    let failed = query_endpoint(
        async { Ok(JsonReply::Failed("API error (HTTP 500)".to_string())) },
        parse_stepfun_balance,
    )
    .await;
    assert_eq!(failed.code.as_deref(), Some("provider.usage_http_error"));
    assert_eq!(failed.message.as_deref(), Some("API error (HTTP 500)"));

    let transient = query_endpoint(
        async { Err("Network error: timeout".to_string()) },
        parse_stepfun_balance,
    )
    .await;
    assert_eq!(transient.code.as_deref(), Some("provider.usage_transient"));
    assert_eq!(transient.message, None);
}

// Feature_ProviderUsage_Entry_026
// 各厂商的附加请求头（与 cc-switch 一致）：智谱余额接口带 Accept-Language，其余没有
#[test]
fn extra_headers_match_cc_switch() {
    use crate::provider_usage::{extra_headers, Vendor};
    assert_eq!(
        extra_headers(Vendor::Zhipu),
        &[("accept-language", "en-US,en")]
    );
    for vendor in [
        Vendor::DeepSeek,
        Vendor::StepFun,
        Vendor::SiliconFlow,
        Vendor::OpenRouter,
        Vendor::Novita,
        Vendor::Mimo,
        Vendor::Api88,
    ] {
        assert!(extra_headers(vendor).is_empty(), "{vendor:?}");
    }
}

// ── 套餐档位（百分比行） ────────────────────────────────────

use crate::provider_usage::{parse_codex_usage, parse_zhipu_plan, window_seconds_to_tier};

/// 取出 Percent 行的 (label, utilization, resets_at, window_seconds)；window_seconds 是周期总时长，
/// 前端拿它和重置时间算「已过时间占比」，判定消耗是否比时间快
fn percent_rows(result: &UsageResult) -> Vec<(Option<String>, f64, Option<String>, Option<i64>)> {
    result
        .items
        .iter()
        .filter_map(|item| match item {
            crate::provider_usage::UsageItem::Percent {
                label, utilization, resets_at, window_seconds, ..
            } => Some((label.clone(), *utilization, resets_at.clone(), *window_seconds)),
            _ => None,
        })
        .collect()
}

// 2026-10-18 智谱国内站按量 Key 实测：账户没有 Coding Plan 时 HTTP 200 + 业务错误
const ZHIPU_NO_PLAN_BODY: &str = r#"{"code":500,"msg":"当前用户不存在coding plan","success":false}"#;

// Feature_ProviderUsage_PlanZhipu_027
// 没有套餐 → Ok(None)：调用方据此改查余额（按量 Key 的套餐接口就是这样回的）
#[test]
fn zhipu_plan_without_plan_falls_back_to_balance() {
    let body: serde_json::Value = serde_json::from_str(ZHIPU_NO_PLAN_BODY).unwrap();
    assert!(parse_zhipu_plan(&body).unwrap().is_none());
}

// Feature_ProviderUsage_PlanZhipu_028
// 有套餐：limits[] 按 unit 分类（3 = 5 小时、6 = 每周），percentage 是已用百分比，
// nextResetTime 是毫秒时间戳。其他 type 的条目忽略
#[test]
fn zhipu_plan_classifies_windows_by_unit() {
    let result = parse_zhipu_plan(&json!({
        "success": true,
        "data": { "level": "Pro", "limits": [
            { "type": "TOKENS_LIMIT", "unit": 6, "percentage": 44.0, "nextResetTime": 2_000_000_000_000_i64 },
            { "type": "TIME_LIMIT", "unit": 3, "percentage": 99.0, "nextResetTime": 1_000_000_000_000_i64 },
            { "type": "TOKENS_LIMIT", "unit": 3, "percentage": 53.0, "nextResetTime": 1_000_000_000_000_i64 }
        ]}
    }))
    .unwrap()
    .expect("has a plan");
    // 1_000_000_000_000 ms = 2001-09-09T01:46:40Z；2_000_000_000_000 ms = 2033-05-18T03:33:20Z
    assert_eq!(
        percent_rows(&UsageResult { success: true, items: result, code: None, message: None }),
        vec![
            // 周期时长随档位带上：5 小时 = 18000 秒、每周 = 604800 秒
            (Some("five_hour".to_string()), 53.0, Some("2001-09-09T01:46:40+00:00".to_string()), Some(18000)),
            (Some("weekly".to_string()), 44.0, Some("2033-05-18T03:33:20+00:00".to_string()), Some(604800)),
        ]
    );
}

// Feature_ProviderUsage_PlanZhipu_029
// unit 缺失时的兜底：没有 nextResetTime 的先归 5 小时，其余按重置时间升序补空位；
// 周期末尾每周窗口可能比 5 小时窗口更早重置，所以有 unit 时绝不能按时间排序
#[test]
fn zhipu_plan_falls_back_without_unit() {
    let result = parse_zhipu_plan(&json!({
        "success": true,
        "data": { "limits": [
            { "type": "TOKENS_LIMIT", "percentage": 53.0, "nextResetTime": 2_000_000_000_000_i64 },
            { "type": "TOKENS_LIMIT", "percentage": 44.0, "nextResetTime": 1_000_000_000_000_i64 }
        ]}
    }))
    .unwrap()
    .expect("has a plan");
    let rows = percent_rows(&UsageResult { success: true, items: result, code: None, message: None });
    assert_eq!(rows[0].0.as_deref(), Some("five_hour"));
    assert_eq!(rows[0].1, 44.0);
    assert_eq!(rows[0].3, Some(18000));
    assert_eq!(rows[1].0.as_deref(), Some("weekly"));
    assert_eq!(rows[1].1, 53.0);
    assert_eq!(rows[1].3, Some(604800));

    // 老套餐只有一条：只显示 5 小时
    let single = parse_zhipu_plan(&json!({
        "success": true,
        "data": { "limits": [{ "type": "CREDIT_LIMIT", "percentage": 25.0, "nextResetTime": 2_000_000_000_000_i64 }] }
    }))
    .unwrap()
    .expect("has a plan");
    assert_eq!(single.len(), 1);
}

// Feature_ProviderUsage_PlanZhipu_030
// 套餐接口的其他业务错误（不是「没有套餐」）是失败，不能当成没套餐去显示余额
#[test]
fn zhipu_plan_reports_other_business_errors() {
    let result = parse_zhipu_plan(&json!({ "code": 401, "msg": "令牌已过期或验证不正确", "success": false }));
    assert!(result.is_err());
    let result = parse_zhipu_plan(&json!({ "success": true }));
    assert!(result.is_err());
}

// Feature_ProviderUsage_PlanCodex_031
// ChatGPT wham/usage：primary / secondary 窗口按 limit_window_seconds 命名，
// 已用 0 时不带重置时间（上游此时回的是占位时间）
#[test]
fn codex_usage_maps_windows_to_tiers() {
    let result = parse_codex_usage(&json!({
        "plan_type": "plus",
        "rate_limit": {
            "primary_window": { "used_percent": 23.0, "limit_window_seconds": 18000, "reset_at": 1_700_000_000_i64 },
            "secondary_window": { "used_percent": 0.0, "limit_window_seconds": 604800, "reset_at": 1_700_000_000_i64 }
        },
        "credits": { "has_credits": false, "balance": "0" }
    }));
    assert!(result.success);
    // 1_700_000_000 s = 2023-11-14T22:13:20Z
    assert_eq!(
        percent_rows(&result),
        vec![
            (Some("five_hour".to_string()), 23.0, Some("2023-11-14T22:13:20+00:00".to_string()), Some(18000)),
            (Some("weekly".to_string()), 0.0, None, Some(604800)),
        ]
    );
}

// Feature_ProviderUsage_PlanCodex_032
// 窗口命名：5 小时 / 7 天 / 30 天是固定名，其余按小时或天数生成；没有 rate_limit 也算成功（没有行）
#[test]
fn codex_window_names_and_empty_usage() {
    assert_eq!(window_seconds_to_tier(18000), "five_hour");
    assert_eq!(window_seconds_to_tier(604800), "weekly");
    assert_eq!(window_seconds_to_tier(2_592_000), "monthly");
    assert_eq!(window_seconds_to_tier(7200), "2_hour");
    assert_eq!(window_seconds_to_tier(3 * 86400), "3_day");

    let empty = parse_codex_usage(&json!({ "plan_type": "free" }));
    assert!(empty.success);
    assert!(empty.items.is_empty());
}

// Feature_ProviderUsage_HttpErrorText_023
// 非 2xx 的文案：JSON 错误体取里面的 message（顶层或 error.message），
// 否则带状态码 + 截断的原文——不把整页 HTML 塞进卡片行
#[test]
fn http_error_text_prefers_json_message() {
    use crate::provider_usage::http_error_text;
    assert_eq!(
        http_error_text(401, r#"{"success":false,"message":"无效的令牌"}"#),
        "API error (HTTP 401): 无效的令牌"
    );
    assert_eq!(
        http_error_text(500, r#"{"error":{"message":"upstream down","type":"server_error"}}"#),
        "API error (HTTP 500): upstream down"
    );
    assert_eq!(
        http_error_text(502, "<html><body>Bad Gateway</body></html>"),
        "API error (HTTP 502): <html><body>Bad Gateway</body></html>"
    );
    assert_eq!(http_error_text(404, ""), "API error (HTTP 404)");
    // 超长原文截断
    let long = "x".repeat(1000);
    assert!(http_error_text(500, &long).chars().count() < 300);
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

// Feature_ProviderUsage_ParseStepFun_024
// 缺字段 / null / NaN：余额未知不是余额为零——不能显示成红色的「余额用尽」，整条拒绝
#[test]
fn parse_stepfun_rejects_missing_or_invalid_balance() {
    for body in [json!({}), json!({ "balance": null }), json!({ "balance": "NaN" }), json!({ "balance": "inf" })] {
        let result = parse_stepfun_balance(&body);
        assert!(!result.success, "unexpected success for {body}");
        assert!(result.items.is_empty());
    }
}

// Feature_ProviderUsage_ParseSiliconFlow_025
// 同 StepFun：data 在但 totalBalance 缺失 / 非法 → 拒绝，不显示假 ¥0.00
#[test]
fn parse_siliconflow_rejects_invalid_total_balance() {
    for body in [
        json!({ "data": {} }),
        json!({ "data": { "totalBalance": null } }),
        json!({ "data": { "totalBalance": "abc" } }),
        json!({ "data": { "totalBalance": "NaN" } }),
    ] {
        let result = parse_siliconflow_balance(&body, true);
        assert!(!result.success, "unexpected success for {body}");
        assert!(result.items.is_empty());
    }
    // 真正的 0 余额照常返回（不是非法值）
    let zero = parse_siliconflow_balance(&json!({ "data": { "totalBalance": 0 } }), true);
    assert!(zero.success);
}
