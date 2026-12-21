//! Provider 额度查询：统一入口 + 单一注册表（每家厂商一个自包含条目：host 规则 +
//! 查询函数 + 解析函数）。设计正本 `docs/provider-management.md`「额度查询」；
//! spec `docs/superpowers/specs/2026-12-21-provider-balance-design.md`。
//!
//! 阶段一：C1 余额 7 家（DeepSeek / StepFun / SiliconFlow / OpenRouter / Novita /
//! 小米 MiMo / 智谱）+ C2 New API 通用令牌额度（88API 白名单域）。
//! host 标签边界匹配是安全边界：推理 Key 只发给识别出的官方域名。

use serde::Serialize;
use serde_json::Value;

/// 可查额度类别（阶段四再追加套餐档位类）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UsageKind {
    /// C1：厂商官方余额端点
    Balance,
    /// C2：New API 通用令牌额度（GET {origin}/api/usage/token/）
    NewApiQuota,
}

/// 额度查询结果（命令返回值；`success:false` = 确定性失败，瞬时网络失败走 invoke reject）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageResult {
    pub success: bool,
    pub items: Vec<UsageItem>,
    /// 稳定错误码（`provider.usage_*`）；混合结果（部分类成功）为 None
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// 上游业务原文 / 附加说明；不得含 Key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl UsageResult {
    pub(crate) fn unsupported() -> Self {
        Self {
            success: false,
            items: Vec::new(),
            code: Some("provider.usage_unsupported".to_string()),
            message: None,
        }
    }
}

/// 单条额度行；`kind` 区分形态，前端按 kind 渲染
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum UsageItem {
    /// 金额行（C1/C2）
    Amount {
        label: Option<String>,
        remaining: Option<f64>,
        total: Option<f64>,
        used: Option<f64>,
        unit: Option<String>,
    },
    /// 档位百分比行（阶段四 C3 用；本阶段不产生）
    Percent {
        label: Option<String>,
        utilization: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        resets_at: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        used_amount: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        total_amount: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        amount_unit: Option<String>,
    },
    /// 该类查询失败的行级展示（不拖垮其他类的结果）
    Invalid {
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        message: String,
    },
}

/// 从地址提取 host：先试 `Url::parse`；失败按字符串手工提取
/// （剥 scheme、截到第一个 `/ ? #`、去 `@` 前的 userinfo、去 `:port`、去末尾 `.`）。
/// userinfo 先于端口剥除：先剥端口会让 `evil.com@real.com` 类构造留下错误 host。
fn extract_host(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Ok(url) = reqwest::Url::parse(trimmed) {
        return url.host_str().map(|h| h.trim_end_matches('.').to_ascii_lowercase());
    }
    // 手工提取：剥 scheme
    let no_scheme = match trimmed.find("://") {
        Some(i) => &trimmed[i + 3..],
        None => trimmed,
    };
    // 截到第一个路径/查询/片段分隔符
    let authority = no_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(no_scheme);
    // 去 userinfo（最后一个 `@` 之后才是 host 段）
    let host_port = match authority.rfind('@') {
        Some(i) => &authority[i + 1..],
        None => authority,
    };
    // 去 IPv6 方括号外的端口：取最后一个 `:` 之后是纯数字才剥
    let host = match host_port.rfind(':') {
        Some(i) if host_port[i + 1..].chars().all(|c| c.is_ascii_digit()) && i > 0 => {
            &host_port[..i]
        }
        _ => host_port,
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

/// host 标签边界匹配：`host == suffix` 或 `host` 以 `.suffix` 结尾。
/// `xapi.deepseek.com` / `api.deepseek.com.evil.com` 不算——中转站地址里嵌着
/// 官方域名不能拿来查余额，否则 Key 会发给第三方。
pub(crate) fn host_matches(base_url: &str, hosts: &[&str]) -> bool {
    let Some(host) = extract_host(base_url) else {
        return false;
    };
    hosts
        .iter()
        .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
}

/// 按地址识别可查类别（单一注册表的 detect 侧；命中多类都收集）。
/// suffix 粒度照抄 cc-switch 每家条目（官方主机名，其下子域认；同注册域的
/// 其他主机名如 `xapi.deepseek.com` 不认）。88API 只认 https：余额接口用
/// 推理 Key 鉴权，明文 http 有外发风险。
pub(crate) fn detect_usage_kinds(base_url: &str) -> Vec<UsageKind> {
    let mut kinds = Vec::new();
    let balance_hosts: [&[&str]; 7] = [
        &["api.deepseek.com"],
        &["api.stepfun.ai", "api.stepfun.com"],
        &["api.siliconflow.cn", "api.siliconflow.com"],
        &["openrouter.ai"],
        &["api.novita.ai"],
        &["api.xiaomimimo.com"],
        &["bigmodel.cn", "api.z.ai"],
    ];
    if balance_hosts
        .into_iter()
        .any(|hosts| host_matches(base_url, hosts))
    {
        kinds.push(UsageKind::Balance);
    }
    let is_https = reqwest::Url::parse(base_url.trim())
        .map(|url| url.scheme() == "https")
        .unwrap_or_else(|_| base_url.trim().starts_with("https://"));
    if is_https && host_matches(base_url, &["88api.ai", "88api.net"]) {
        kinds.push(UsageKind::NewApiQuota);
    }
    kinds
}

// ── 工具 ────────────────────────────────────────────────────

/// 解析 JSON 值为 f64：数字与字符串都认；拒绝 NaN / 无穷 / 非数字字符串。
/// 厂商接口常见字符串金额（"100.00"），统一在此收敛。
pub(crate) fn parse_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64().filter(|v| v.is_finite()),
        Value::String(s) => s.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
        _ => None,
    }
}

fn field_f64(obj: &Value, field: &str) -> Option<f64> {
    obj.get(field).and_then(parse_f64)
}

fn amount(label: &str, remaining: Option<f64>, unit: &str) -> UsageItem {
    UsageItem::Amount {
        label: Some(label.to_string()),
        remaining,
        total: None,
        used: None,
        unit: Some(unit.to_string()),
    }
}

fn failed(message: impl Into<String>) -> UsageResult {
    UsageResult {
        success: false,
        items: Vec::new(),
        code: None,
        message: Some(message.into()),
    }
}

fn ok_result(items: Vec<UsageItem>) -> UsageResult {
    UsageResult {
        success: true,
        items,
        code: None,
        message: None,
    }
}

// ── C1 解析（纯函数：JSON in → UsageResult out） ─────────────

/// DeepSeek `GET /user/balance` → `balance_infos[]`。
/// 同一账号列 CNY/USD 两个钱包，扣费走有钱的那个：任一币种有余额时不再列出
/// 空钱包（否则空行红字还会把卡片撑开）。零/负余额照常返回数字，不算查询失败。
pub(crate) fn parse_deepseek_balance(body: &Value) -> UsageResult {
    let Some(infos) = body.get("balance_infos").and_then(Value::as_array) else {
        return failed("Missing balance_infos in DeepSeek response");
    };
    let mut rows: Vec<UsageItem> = infos
        .iter()
        .filter_map(|info| {
            let total = field_f64(info, "total_balance")?;
            let currency = info
                .get("currency")
                .and_then(Value::as_str)
                .unwrap_or("CNY");
            Some(amount(currency, Some(total), currency))
        })
        .collect();
    if rows.iter().any(|row| match row {
        UsageItem::Amount { remaining, .. } => remaining.is_some_and(|v| v > 0.0),
        _ => false,
    }) {
        rows.retain(|row| match row {
            UsageItem::Amount { remaining, .. } => remaining.is_none_or(|v| v > 0.0),
            _ => true,
        });
    }
    if rows.is_empty() {
        return failed("DeepSeek response has no wallet rows");
    }
    ok_result(rows)
}

/// StepFun `GET /v1/accounts` → 顶层 `balance`（缺失按 0，照常显示）。
pub(crate) fn parse_stepfun_balance(body: &Value) -> UsageResult {
    let balance = field_f64(body, "balance").unwrap_or(0.0);
    ok_result(vec![amount("StepFun", Some(balance), "CNY")])
}

/// SiliconFlow `GET /v1/user/info` → `data.totalBalance`；国内站 CNY、国际站 USD。
pub(crate) fn parse_siliconflow_balance(body: &Value, is_cn: bool) -> UsageResult {
    let Some(data) = body.get("data").filter(|d| d.is_object()) else {
        return failed("Missing 'data' field in SiliconFlow response");
    };
    let total = field_f64(data, "totalBalance").unwrap_or(0.0);
    let label = if is_cn { "SiliconFlow" } else { "SiliconFlow (EN)" };
    ok_result(vec![amount(label, Some(total), if is_cn { "CNY" } else { "USD" })])
}

/// OpenRouter `GET /api/v1/credits` → `data.total_credits / total_usage`。
/// `/key` 的 limit_remaining 是消费上限不是余额，不用。超支为负数照常返回：
/// 免费账户 0 余额还能用免费模型，不判 Key 失效。
pub(crate) fn parse_openrouter_balance(body: &Value) -> UsageResult {
    let data = body.get("data").unwrap_or(body);
    let (Some(total_credits), Some(total_usage)) = (
        field_f64(data, "total_credits"),
        field_f64(data, "total_usage"),
    ) else {
        return failed("Missing or invalid OpenRouter credit amounts");
    };
    let remaining = total_credits - total_usage;
    if !remaining.is_finite() {
        return failed("Invalid OpenRouter credit balance");
    }
    ok_result(vec![UsageItem::Amount {
        label: Some("OpenRouter".to_string()),
        remaining: Some(remaining),
        total: Some(total_credits),
        used: Some(total_usage),
        unit: Some("USD".to_string()),
    }])
}
