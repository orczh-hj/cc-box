//! provider_usage 单元测试：host 边界识别、类别检测、余额解析。
//!
//! 期望值来源（独立于实现）：
//! - 各厂商余额端点的文档结构与 cc-switch 实测响应原文（采集日期随样例标注）
//! - host 匹配规则：host 标签边界（`a.deepseek.com` 认、`xapi.deepseek.com` /
//!   `api.deepseek.com.evil.com` 不认），与推理 Key 的安全边界一致

use crate::provider_usage::{detect_usage_kinds, host_matches, UsageKind};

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
