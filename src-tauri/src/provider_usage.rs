//! Provider 额度查询：统一入口 + 单一注册表（每家厂商一个自包含条目：host 规则 +
//! 查询函数 + 解析函数）。设计正本 `docs/provider-management.md`「额度查询」；
//! spec `docs/superpowers/specs/2026-12-21-provider-balance-design.md`。
//!
//! 阶段一：C1 余额 7 家（DeepSeek / StepFun / SiliconFlow / OpenRouter / Novita /
//! 小米 MiMo / 智谱）+ C2 New API 通用令牌额度（88API 白名单域）。
//! host 标签边界匹配是安全边界：推理 Key 只发给识别出的官方域名。

use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

use crate::provider_protocol::is_codex_oauth;

/// 可查额度类别（阶段四再追加套餐档位类）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UsageKind {
    /// C1：厂商官方余额端点
    Balance,
    /// C2：New API 通用令牌额度（GET {origin}/api/usage/token/）
    NewApiQuota,
}

/// 额度查询结果（命令返回值；`success:false` = 确定性失败，瞬时网络失败走 invoke reject）。
/// 同时是 Broker IPC `codexOauthUsage` 的返回结构，所以要能反序列化
#[derive(Debug, Clone, PartialEq, Serialize, serde::Deserialize)]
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

    /// 带稳定错误码的确定性失败（鉴权失败 / 非 2xx / 登录态问题）
    pub(crate) fn failed(code: &str, message: impl Into<String>) -> Self {
        Self {
            success: false,
            items: Vec::new(),
            code: Some(code.to_string()),
            message: Some(message.into()),
        }
    }
}

/// 瞬时失败的结果：只带标记码、不带文案。入口据此让整个命令 reject，前端保留上次成功值
pub(crate) fn transient_result() -> UsageResult {
    UsageResult {
        success: false,
        items: Vec::new(),
        code: Some(TRANSIENT_CODE.to_string()),
        message: None,
    }
}

/// 单条额度行；`kind` 区分形态，前端按 kind 渲染。
/// `rename_all` 只管变体名，字段名要另用 `rename_all_fields`——少了它 `resetsAt` 会变成 `resets_at`
#[derive(Debug, Clone, PartialEq, Serialize, serde::Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[allow(dead_code)] // 金额明细字段（usedAmount 等）由带 USD 额度的套餐产生，当前没有厂商填
pub enum UsageItem {
    /// 金额行（C1/C2）
    Amount {
        label: Option<String>,
        remaining: Option<f64>,
        total: Option<f64>,
        used: Option<f64>,
        unit: Option<String>,
    },
    /// 档位百分比行（套餐档位 / 订阅额度）。`utilization` 是已用百分比；
    /// `window_seconds` 是周期总时长，前端拿它和 `resets_at` 算「已过时间占比」，
    /// 判定消耗是否比时间快（标红的依据）
    Percent {
        label: Option<String>,
        utilization: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        resets_at: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        window_seconds: Option<i64>,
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

/// 可自动识别的厂商。加一家厂商：这里加一个变体、注册表加一行、写它的解析函数并在
/// `query_vendor` 里接上——识别表与分发共用同一份主机名，不散落第二处
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Vendor {
    DeepSeek,
    StepFun,
    SiliconFlow,
    OpenRouter,
    Novita,
    Mimo,
    Zhipu,
    /// 88API（New API 部署，走通用令牌额度端点）
    Api88,
}

/// 单一注册表：官方主机名 → 厂商。粒度照抄 cc-switch 每家条目（官方主机名，其下子域认；
/// 同注册域的其他主机名如 `xapi.deepseek.com` 不认）
const REGISTRY: &[(&[&str], Vendor)] = &[
    (&["api.deepseek.com"], Vendor::DeepSeek),
    (&["api.stepfun.ai", "api.stepfun.com"], Vendor::StepFun),
    (&["api.siliconflow.cn", "api.siliconflow.com"], Vendor::SiliconFlow),
    (&["openrouter.ai"], Vendor::OpenRouter),
    (&["api.novita.ai"], Vendor::Novita),
    (&["api.xiaomimimo.com"], Vendor::Mimo),
    (&["bigmodel.cn", "api.z.ai"], Vendor::Zhipu),
    (&["88api.ai", "88api.net"], Vendor::Api88),
];

impl Vendor {
    /// 88API 只认 https：余额接口用推理 Key 鉴权，明文 http 有外发风险
    fn requires_https(self) -> bool {
        matches!(self, Vendor::Api88)
    }

    fn kind(self) -> UsageKind {
        match self {
            Vendor::Api88 => UsageKind::NewApiQuota,
            _ => UsageKind::Balance,
        }
    }
}

/// 按地址识别厂商（命中多个都收集）
pub(crate) fn detect_vendors(base_url: &str) -> Vec<Vendor> {
    let trimmed = base_url.trim();
    let is_https = reqwest::Url::parse(trimmed)
        .map(|url| url.scheme() == "https")
        .unwrap_or_else(|_| trimmed.starts_with("https://"));
    REGISTRY
        .iter()
        .filter(|(hosts, vendor)| host_matches(trimmed, hosts) && (is_https || !vendor.requires_https()))
        .map(|(_, vendor)| *vendor)
        .collect()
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

/// StepFun `GET /v1/accounts` → 顶层 `balance`。
/// 缺字段 / 非法值整条拒绝：余额未知不是余额为零，不能显示成红色的「余额用尽」
pub(crate) fn parse_stepfun_balance(body: &Value) -> UsageResult {
    let Some(balance) = field_f64(body, "balance") else {
        return failed("Missing or invalid StepFun balance");
    };
    ok_result(vec![amount("StepFun", Some(balance), "CNY")])
}

/// SiliconFlow `GET /v1/user/info` → `data.totalBalance`；国内站 CNY、国际站 USD。
/// 同 StepFun：`totalBalance` 缺失 / 非法整条拒绝（HTTP 200 的业务错误体也会走到这里）
pub(crate) fn parse_siliconflow_balance(body: &Value, is_cn: bool) -> UsageResult {
    let Some(data) = body.get("data").filter(|d| d.is_object()) else {
        return failed("Missing 'data' field in SiliconFlow response");
    };
    let Some(total) = field_f64(data, "totalBalance") else {
        return failed("Missing or invalid SiliconFlow totalBalance");
    };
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

/// Novita AI `GET /v3/user/balance` → `availableBalance`，单位 0.0001 USD（÷10000）。
/// 余额 0/负数不代表 Key 失效，交给 UI 红字显示。
pub(crate) fn parse_novita_balance(body: &Value) -> UsageResult {
    let Some(available) = field_f64(body, "availableBalance")
        .map(|v| v / 10000.0)
        .filter(|v| v.is_finite())
    else {
        return failed("Missing or invalid Novita AI balance");
    };
    ok_result(vec![amount("Novita AI", Some(available), "USD")])
}

/// 小米 MiMo `GET /v1/platform/balance` → `balance_infos[]`。
/// 可用余额按文档口径：`total_available`（现金+赠金+可用授信）减 `frozen_balance`。
pub(crate) fn parse_mimo_balance(body: &Value) -> UsageResult {
    let rows: Vec<UsageItem> = body
        .get("balance_infos")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|info| {
            let total = field_f64(info, "total_available")?;
            let frozen = field_f64(info, "frozen_balance").unwrap_or(0.0);
            let currency = info
                .get("currency")
                .and_then(Value::as_str)
                .unwrap_or("CNY");
            Some(amount("Xiaomi MiMo", Some(total - frozen), currency))
        })
        .collect();
    if rows.is_empty() {
        return failed("Unexpected MiMo balance response shape");
    }
    ok_result(rows)
}

/// 智谱 `GET /api/biz/account/query-customer-account-report`（无公开文档，2026-10
/// 国内站按量 Key 实测）：接受推理 Key（裸 Authorization，无 Bearer），
/// `availableBalance` 是扣掉冻结的可用余额，缺失回退 `balance`。国际站同结构、
/// 币种记 USD（未实测）。业务失败透传上游 `msg`。
pub(crate) fn parse_zhipu_balance(body: &Value, is_cn: bool) -> UsageResult {
    if body.get("success").and_then(Value::as_bool) == Some(false) {
        let msg = body
            .get("msg")
            .and_then(Value::as_str)
            .unwrap_or("Unknown error");
        return failed(format!("API error: {msg}"));
    }
    let data = body.get("data").filter(|d| d.is_object()).unwrap_or(body);
    let Some(available) = field_f64(data, "availableBalance")
        .or_else(|| field_f64(data, "balance"))
        .filter(|v| v.is_finite())
    else {
        return failed("Missing or invalid Zhipu balance");
    };
    ok_result(vec![amount(
        if is_cn { "Zhipu GLM" } else { "Z.ai" },
        Some(available),
        if is_cn { "CNY" } else { "USD" },
    )])
}

// ── 套餐档位（百分比行） ────────────────────────────────────

/// 档位名：前端按它取 i18n 文案。5 小时 / 每周 / 每月是固定名，其余按小时或天数生成
pub(crate) fn window_seconds_to_tier(secs: i64) -> String {
    match secs {
        18000 => "five_hour".to_string(),
        604800 => "weekly".to_string(),
        2_592_000 => "monthly".to_string(),
        secs => {
            let hours = secs / 3600;
            if hours >= 24 {
                format!("{}_day", hours / 24)
            } else {
                format!("{}_hour", hours)
            }
        }
    }
}

fn unix_to_iso(secs: i64) -> Option<String> {
    chrono::DateTime::from_timestamp(secs, 0).map(|dt| dt.to_rfc3339())
}

fn percent(label: &str, utilization: f64, resets_at: Option<String>, window_seconds: Option<i64>) -> UsageItem {
    UsageItem::Percent {
        label: Some(label.to_string()),
        utilization,
        resets_at,
        window_seconds,
        used_amount: None,
        total_amount: None,
        amount_unit: None,
    }
}

/// 智谱 `GET /api/monitor/usage/quota/limit` 的套餐档位。
/// - `Ok(None)`：账户没有 Coding Plan（按量 Key 实测：HTTP 200 + 业务错误
///   「当前用户不存在coding plan」），调用方改查余额
/// - `Err`：其他业务错误 / 响应缺字段——是失败，不能当成没套餐去显示余额
///
/// `limits[]` 按 `unit` 分类（3 = 5 小时、6 = 每周）。不能按 `nextResetTime` 排序代替：
/// 周期末尾每周窗口会比 5 小时窗口更早重置，时间排序必然把两桶标反。
/// `unit` 缺失时兜底：没有 `nextResetTime` 的先归 5 小时，其余按重置时间升序补空位。
pub(crate) fn parse_zhipu_plan(
    body: &Value,
) -> Result<Option<Vec<UsageItem>>, UsageResult> {
    if body.get("success").and_then(Value::as_bool) == Some(false) {
        let msg = body.get("msg").and_then(Value::as_str).unwrap_or("").to_lowercase();
        let compact: String = msg
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '_' && *c != '-')
            .collect();
        // 只认「msg 提到 coding plan 且说没有」；Key 无效、其他业务错误都不算。
        // 英文站文案未实测，关键词放宽了几个说法
        let no_plan = compact.contains("codingplan")
            && [
                "不存在",
                "没有",
                "未开通",
                "not exist",
                "not found",
                "not have",
                "doesn't have",
                "no coding plan",
                "not subscribed",
            ]
            .iter()
            .any(|kw| msg.contains(kw));
        if no_plan {
            return Ok(None);
        }
        return Err(failed(format!(
            "API error: {}",
            body.get("msg").and_then(Value::as_str).unwrap_or("Unknown error")
        )));
    }
    let Some(data) = body.get("data").filter(|d| d.is_object()) else {
        return Err(failed("Missing 'data' field in Zhipu plan response"));
    };

    type Entry = (Option<i64>, f64, Option<String>);
    let mut five_hour: Option<Entry> = None;
    let mut weekly: Option<Entry> = None;
    let mut unclassified: Vec<Entry> = Vec::new();
    for limit in data.get("limits").and_then(Value::as_array).into_iter().flatten() {
        let limit_type = limit.get("type").and_then(Value::as_str).unwrap_or("");
        if !(limit_type.eq_ignore_ascii_case("TOKENS_LIMIT") || limit_type.eq_ignore_ascii_case("CREDIT_LIMIT")) {
            continue;
        }
        // `percentage` 是已用百分比；缺失按 0
        let percentage = field_f64(limit, "percentage").unwrap_or(0.0);
        let reset_ms = limit.get("nextResetTime").and_then(Value::as_i64);
        let entry = (
            reset_ms,
            percentage,
            reset_ms.and_then(|ms| unix_to_iso(ms.div_euclid(1000))),
        );
        match limit.get("unit").and_then(Value::as_i64) {
            Some(3) if five_hour.is_none() => five_hour = Some(entry),
            Some(6) if weekly.is_none() => weekly = Some(entry),
            _ => unclassified.push(entry),
        }
    }
    unclassified.sort_by_key(|(reset, _, _)| (reset.is_some(), reset.unwrap_or(i64::MIN)));
    let mut fallback = unclassified.into_iter();
    let mut rows = Vec::new();
    // 周期时长：智谱的 5 小时 / 每周两个窗口
    for (name, seconds, slot) in [
        ("five_hour", 18000, five_hour),
        ("weekly", 604800, weekly),
    ] {
        if let Some((_, percentage, resets_at)) = slot.or_else(|| fallback.next()) {
            rows.push(percent(name, percentage, resets_at, Some(seconds)));
        }
    }
    // 一条都没有：按没有套餐处理（调用方改查余额）
    Ok((!rows.is_empty()).then_some(rows))
}

/// ChatGPT 订阅 `GET backend-api/wham/usage`：`rate_limit` 的 primary / secondary 窗口。
/// `used_percent` 是已用百分比；已用为 0 时上游回的是「当前时间 + 窗口时长」的占位，
/// 不带重置时间，免得显示虚假的倒计时。没有 `rate_limit` 也算成功（没有行）。
pub(crate) fn parse_codex_usage(body: &Value) -> UsageResult {
    let mut rows = Vec::new();
    if let Some(rate_limit) = body.get("rate_limit") {
        for window in ["primary_window", "secondary_window"]
            .into_iter()
            .filter_map(|key| rate_limit.get(key))
        {
            if let Some(used) = field_f64(window, "used_percent") {
                let window_seconds = window.get("limit_window_seconds").and_then(Value::as_i64);
                let tier = window_seconds
                    .map(window_seconds_to_tier)
                    .unwrap_or_else(|| "unknown".to_string());
                let resets_at = if used == 0.0 {
                    None
                } else {
                    window.get("reset_at").and_then(Value::as_i64).and_then(unix_to_iso)
                };
                rows.push(percent(&tier, used, resets_at, window_seconds));
            }
        }
    }
    UsageResult {
        success: true,
        items: rows,
        code: None,
        message: None,
    }
}

/// 88API（New API 部署）`GET {origin}/api/usage/token/`，额度单位 500000 = ¥1。
/// `user_quota` 是 Key 所属账户钱包（需在控制台开「允许查询用户额度」）；
/// 其余字段是 Key 自身额度，仅设上限（unlimited_quota=false）时才有意义。
pub(crate) fn parse_88api_balance(body: &Value) -> UsageResult {
    const QUOTA_PER_CNY: f64 = 500000.0;

    let ok = body.get("code").and_then(Value::as_bool) == Some(true);
    let Some(data) = body.get("data").filter(|d| ok && d.is_object()) else {
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .filter(|m| !m.is_empty())
            .unwrap_or("Invalid 88API balance response");
        return failed(message);
    };
    let to_cny = |obj: &Value, field: &str| {
        field_f64(obj, field)
            .map(|v| v / QUOTA_PER_CNY)
            .filter(|v| v.is_finite())
    };

    let mut rows = Vec::new();
    if let Some(wallet) = data.get("user_quota").filter(|v| v.is_object()) {
        let Some(remaining) = to_cny(wallet, "total_available") else {
            return failed("Missing or invalid 88API wallet balance");
        };
        rows.push(amount("88API", Some(remaining), "CNY"));
    }
    if data.get("unlimited_quota").and_then(Value::as_bool) == Some(false) {
        // Key 自身额度：设了上限就必须三个数都合法，缺一个整条拒绝（不显示假成功的空行）
        let (Some(remaining), Some(total), Some(used)) = (
            to_cny(data, "total_available"),
            to_cny(data, "total_granted"),
            to_cny(data, "total_used"),
        ) else {
            return failed("Missing or invalid 88API key quota");
        };
        rows.push(UsageItem::Amount {
            label: Some("88API Key".to_string()),
            remaining: Some(remaining),
            total: Some(total),
            used: Some(used),
            unit: Some("CNY".to_string()),
        });
    }
    if rows.is_empty() {
        // 不限额的 Key 又没开「允许查询用户额度」：没有可显示的数字，说明原因
        return failed(
            "在 88API 控制台为该 Key 打开「允许查询用户额度」后才能显示钱包余额 / Turn on \"Allow querying user quota\" for this key in the 88API console",
        );
    }
    ok_result(rows)
}

// ── HTTP 查询（经出站网关；Key 只发识别出的官方域） ─────────

/// 余额端点的鉴权形态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuthShape {
    /// `Authorization: Bearer <key>`
    Bearer,
    /// `Authorization: <key>`（智谱：与套餐接口一致，不加 Bearer）
    Raw,
}

/// 上游给出的确定答复（与 cc-switch `JsonReply` 同语义）
#[derive(Debug)]
pub(crate) enum JsonReply {
    /// 2xx + JSON 体
    Body(Value),
    /// 401 / 403
    Denied(u16),
    /// 其余状态码，或完整响应体不是 JSON
    Failed(String),
}

/// 非 2xx 原文的截断长度（不把整页 HTML 塞进卡片行）
const HTTP_ERROR_BODY_MAX_CHARS: usize = 200;

/// 瞬时失败的标记码：合并时整个命令返回 Err，前端保留上次成功值
pub(crate) const TRANSIENT_CODE: &str = "provider.usage_transient";

/// 非 2xx 的文案：JSON 错误体取里面的 message（顶层或 `error.message`，多数厂商用它
/// 说明「令牌无效」「额度不足」这类原因），否则带状态码 + 截断的原文
pub(crate) fn http_error_text(status: u16, body: &str) -> String {
    let trimmed = body.trim();
    let message = serde_json::from_str::<Value>(trimmed)
        .ok()
        .and_then(|value| {
            value
                .get("message")
                .or_else(|| value.get("error")?.get("message"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map(str::to_string)
        });
    match message {
        Some(message) => format!("API error (HTTP {status}): {message}"),
        None if trimmed.is_empty() => format!("API error (HTTP {status})"),
        None => format!(
            "API error (HTTP {status}): {}",
            trimmed.chars().take(HTTP_ERROR_BODY_MAX_CHARS).collect::<String>()
        ),
    }
}

/// 稳定 code 的失败结果
fn coded_failure(code: &str, message: impl Into<String>) -> UsageResult {
    UsageResult {
        success: false,
        items: Vec::new(),
        code: Some(code.to_string()),
        message: Some(message.into()),
    }
}

/// 各厂商的附加请求头（与 cc-switch 一致）。智谱余额接口带 `Accept-Language`，与它的套餐接口相同
pub(crate) fn extra_headers(vendor: Vendor) -> &'static [(&'static str, &'static str)] {
    match vendor {
        Vendor::Zhipu => &[("accept-language", "en-US,en")],
        _ => &[],
    }
}

/// 发一个 GET 读 JSON；超时在 build 闭包里设（每条选路各算一次）
async fn fetch_json(
    url: &str,
    auth: AuthShape,
    key: &str,
    extra_headers: &'static [(&'static str, &'static str)],
) -> Result<JsonReply, String> {
    let header = match auth {
        AuthShape::Bearer => format!("Bearer {key}"),
        AuthShape::Raw => key.to_string(),
    };
    // 网关每条选路各调一次 build：闭包持有地址与头的副本，每次调用再 clone 给请求
    let owned_url = url.to_string();
    let response = crate::net::global()
        .send(url, move |client| {
            let mut request = client
                .get(owned_url.clone())
                .header("authorization", header.clone())
                .header("accept", "application/json")
                .timeout(Duration::from_secs(15));
            for (name, value) in extra_headers {
                request = request.header(*name, *value);
            }
            request
        })
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    send_for_json_raw(response).await
}

/// 已拿到 Response 后读 JSON 答复。`Err` = 请求没完成（读体中断），属瞬时；
/// 服务端给的决定（2xx JSON / 401、403 / 其余状态 / 非 JSON 体）一律进 [`JsonReply`]。
/// 先 bytes() 再解析：reqwest 的 json() 把读体错误也包成 decode，无法区分瞬时与确定性。
async fn send_for_json_raw(response: reqwest::Response) -> Result<JsonReply, String> {
    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Ok(JsonReply::Denied(status.as_u16()));
    }
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Ok(JsonReply::Failed(http_error_text(status.as_u16(), &body)));
    }
    let raw = response
        .bytes()
        .await
        .map_err(|e| format!("Failed to read response: {e}"))?;
    Ok(match serde_json::from_slice(&raw) {
        Ok(body) => JsonReply::Body(body),
        Err(e) => JsonReply::Failed(format!("Failed to parse response: {e}")),
    })
}

/// 上游答复 → 2xx 的 JSON 体；其余转成带稳定 code 的失败结果：
/// 401/403 → `provider.usage_auth_failed`；其余非 2xx / 非 JSON → `provider.usage_http_error`；
/// 请求没完成 → 带 `TRANSIENT_CODE` 的结果（合并时转成整个命令 reject）。
/// 余额与套餐两条查询路共用这一份判定
fn classify_reply(reply: Result<JsonReply, String>) -> Result<Value, UsageResult> {
    match reply {
        Ok(JsonReply::Body(body)) => Ok(body),
        Ok(JsonReply::Denied(status)) => Err(coded_failure(
            "provider.usage_auth_failed",
            format!("Authentication failed (HTTP {status})"),
        )),
        Ok(JsonReply::Failed(message)) => Err(coded_failure("provider.usage_http_error", message)),
        Err(error) => {
            // 只记错误类别，不记地址与凭据
            log::warn!("[provider-usage] transient request failure: {error}");
            Err(transient_result())
        }
    }
}

/// 一个余额端点的查询：fetch 拿上游答复，parse 解析为行
pub(crate) async fn query_endpoint<F, P>(fetch: F, parse: P) -> UsageResult
where
    F: std::future::Future<Output = Result<JsonReply, String>>,
    P: FnOnce(&Value) -> UsageResult,
{
    match classify_reply(fetch.await) {
        Ok(body) => parse(&body),
        Err(failure) => failure,
    }
}

/// 一个套餐端点的查询：有套餐 → `Ok(Some(行))`；没有套餐 → `Ok(None)`（调用方改查余额）；
/// 其余都是 `Err`
async fn query_plan(
    url: &str,
    auth: AuthShape,
    key: &str,
    extra_headers: &'static [(&'static str, &'static str)],
) -> Result<Option<Vec<UsageItem>>, UsageResult> {
    let body = classify_reply(fetch_json(url, auth, key, extra_headers).await)?;
    parse_zhipu_plan(&body)
}

/// ChatGPT 订阅额度 `GET https://chatgpt.com/backend-api/wham/usage`。
/// 只能在 Broker 里调用：access token 只存在于 Broker 的登录管理器，调用方取好了传进来。
/// 请求头与 cc-switch / Codex CLI 一致（Bearer + `User-Agent: codex-cli` + 账号 ID）。
/// `Err` 只用于瞬时传输失败；未登录等登录态错误由调用方在取 token 时处理
pub(crate) async fn query_codex_quota(access_token: &str, account_id: &str) -> Result<UsageResult, String> {
    let token = access_token.to_string();
    let account = account_id.to_string();
    let response = crate::net::global()
        .send(CODEX_USAGE_URL, move |client| {
            client
                .get(CODEX_USAGE_URL)
                .header("authorization", format!("Bearer {}", token))
                .header("user-agent", "codex-cli")
                .header("accept", "application/json")
                .header("ChatGPT-Account-Id", account.clone())
                .timeout(Duration::from_secs(15))
        })
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    let body = match classify_reply(send_for_json_raw(response).await) {
        Ok(body) => body,
        Err(failure) => return failure_to_result(failure),
    };
    Ok(parse_codex_usage(&body))
}

/// 带稳定 code 的失败结果 → 命令层返回值：瞬时失败向上抛（调用方 reject），
/// 确定性失败原样返回（调用方显示失败行）
fn failure_to_result(failure: UsageResult) -> Result<UsageResult, String> {
    if is_transient(&failure) {
        Err("transient network failure".to_string())
    } else {
        Ok(failure)
    }
}

const CODEX_USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";

/// 88API：查询沿用用户填写的 origin（88api.ai 与大陆直连 88api.net 是同一个接口）。
/// 主机名来自 `Url::parse` 且一律 https——这是唯一由用户地址参与拼 URL 的地方
fn api88_origin(base_url: &str) -> Option<String> {
    let url = reqwest::Url::parse(base_url.trim()).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if !host_matches(&host, &["88api.ai", "88api.net"]) {
        return None;
    }
    Some(match url.port() {
        Some(port) => format!("https://{host}:{port}"),
        None => format!("https://{host}"),
    })
}

/// 厂商的查询端点与鉴权形态。端点主机名全部写死；用户地址只决定站点
/// （SiliconFlow / 智谱的国内外站）和 88API 的 origin
pub(crate) fn endpoint(vendor: Vendor, base_url: &str) -> Option<(String, AuthShape)> {
    let (url, auth) = match vendor {
        Vendor::DeepSeek => ("https://api.deepseek.com/user/balance".to_string(), AuthShape::Bearer),
        Vendor::StepFun => ("https://api.stepfun.com/v1/accounts".to_string(), AuthShape::Bearer),
        Vendor::SiliconFlow => {
            let domain = if host_matches(base_url, &["api.siliconflow.cn"]) {
                "api.siliconflow.cn"
            } else {
                "api.siliconflow.com"
            };
            (format!("https://{domain}/v1/user/info"), AuthShape::Bearer)
        }
        Vendor::OpenRouter => ("https://openrouter.ai/api/v1/credits".to_string(), AuthShape::Bearer),
        Vendor::Novita => ("https://api.novita.ai/v3/user/balance".to_string(), AuthShape::Bearer),
        Vendor::Mimo => ("https://api.xiaomimimo.com/v1/platform/balance".to_string(), AuthShape::Bearer),
        Vendor::Zhipu => {
            let host = if host_matches(base_url, &["bigmodel.cn"]) {
                "https://open.bigmodel.cn"
            } else {
                "https://api.z.ai"
            };
            (
                format!("{host}/api/biz/account/query-customer-account-report"),
                AuthShape::Raw,
            )
        }
        Vendor::Api88 => (format!("{}/api/usage/token/", api88_origin(base_url)?), AuthShape::Bearer),
    };
    Some((url, auth))
}

/// 有套餐档位可查的厂商的套餐端点（与余额端点分开：智谱同一个 Key 既能查按量余额也能查套餐）
fn plan_endpoint(vendor: Vendor, base_url: &str) -> Option<(String, AuthShape)> {
    match vendor {
        Vendor::Zhipu => {
            let host = if host_matches(base_url, &["bigmodel.cn"]) {
                "https://open.bigmodel.cn"
            } else {
                "https://api.z.ai"
            };
            Some((format!("{host}/api/monitor/usage/quota/limit"), AuthShape::Raw))
        }
        _ => None,
    }
}

/// 查一家厂商：端点 + 鉴权 + 解析都只在这里接上。
/// 有套餐端点的先查套餐：有套餐只显示档位（套餐 Key 的按量钱包本来就是 0，再显示余额是噪音），
/// 接口明确说没有套餐才回落查余额
async fn query_vendor(vendor: Vendor, base_url: &str, key: &str) -> UsageResult {
    let Some((url, auth)) = endpoint(vendor, base_url) else {
        return UsageResult::unsupported();
    };
    let extra = extra_headers(vendor);
    if let Some((plan_url, plan_auth)) = plan_endpoint(vendor, base_url) {
        match query_plan(&plan_url, plan_auth, key, extra).await {
            Ok(Some(rows)) => return ok_result(rows),
            Ok(None) => {} // 没有套餐：继续查余额
            Err(failure) => return failure,
        }
    }
    let fetch = fetch_json(&url, auth, key, extra);
    match vendor {
        Vendor::DeepSeek => query_endpoint(fetch, parse_deepseek_balance).await,
        Vendor::StepFun => query_endpoint(fetch, parse_stepfun_balance).await,
        Vendor::SiliconFlow => {
            let is_cn = host_matches(base_url, &["api.siliconflow.cn"]);
            query_endpoint(fetch, move |body| parse_siliconflow_balance(body, is_cn)).await
        }
        Vendor::OpenRouter => query_endpoint(fetch, parse_openrouter_balance).await,
        Vendor::Novita => query_endpoint(fetch, parse_novita_balance).await,
        Vendor::Mimo => query_endpoint(fetch, parse_mimo_balance).await,
        Vendor::Zhipu => {
            let is_cn = host_matches(base_url, &["bigmodel.cn"]);
            query_endpoint(fetch, move |body| parse_zhipu_balance(body, is_cn)).await
        }
        Vendor::Api88 => query_endpoint(fetch, parse_88api_balance).await,
    }
}

// ── 多类合并 ────────────────────────────────────────────────

/// 按类别结果合成统一结果（spec「多类合并语义」）：
/// - 至少一类成功 → `success:true`，失败类降级为行级 Invalid 行，顶层无 code
/// - 全部失败 → `success:false`，code/message 取第一个失败类的
/// - 任一类瞬时失败 → 返回带 `TRANSIENT_CODE` 的结果，入口据此让整个命令 reject
///   （前端保留上次成功值，不把网络抖动显示成确定的失败行）
pub(crate) fn merge_kind_results(parts: Vec<(UsageKind, UsageResult)>) -> UsageResult {
    if parts.iter().any(|(_, result)| is_transient(result)) {
        return transient_result();
    }
    let any_success = parts.iter().any(|(_, result)| result.success);
    let mut merged = UsageResult {
        success: any_success,
        items: Vec::new(),
        code: None,
        message: None,
    };
    let mut first_failure: Option<&UsageResult> = None;
    // 按类别原位拼接：成功的类放它的行，失败的类在同一位置放一条 Invalid 行
    // （某类在成功/失败之间切换时，其余行不会上下跳）
    for (_, result) in &parts {
        if result.success {
            merged.items.extend(result.items.iter().cloned());
            continue;
        }
        if first_failure.is_none() {
            first_failure = Some(result);
        }
        if any_success {
            merged.items.push(UsageItem::Invalid {
                label: None,
                message: result
                    .message
                    .clone()
                    .unwrap_or_else(|| "query failed".to_string()),
            });
        }
    }
    if !any_success {
        let failure = first_failure.expect("all failed means at least one failure");
        merged.code = failure.code.clone();
        merged.message = failure.message.clone();
    }
    merged
}

fn is_transient(result: &UsageResult) -> bool {
    result.code.as_deref() == Some(TRANSIENT_CODE)
}

/// 解析「CLI 实际会用的地址与 Key」：复用 `build_activation_snapshot`（effective =
/// 通用配置 + Provider 覆盖层 → `resolve_provider`），与本地代理、测连接同一份实现。
/// ChatGPT 订阅（没有 Key）、Provider 不存在、Key 缺失 / 地址坏 → `None`（无可查的厂商余额）
pub(crate) fn resolve_usage_target(
    config: &crate::providers::ProvidersConfig,
    provider_id: &str,
) -> Option<crate::provider_protocol::ResolvedProvider> {
    let provider = config.providers.iter().find(|p| p.id == provider_id)?;
    if is_codex_oauth(provider.meta.as_ref()) {
        return None;
    }
    crate::provider_proxy::build_activation_snapshot(config, provider_id)
        .ok()
        .map(|snapshot| snapshot.resolved)
}

/// ChatGPT 订阅额度：access token 只在 Broker 的登录管理器里，GUI 只能请 Broker 代查。
/// 旧版 Broker 不认识这个操作、或后台服务没在跑 → `unsupported`（不出失败行）；
/// 其余 Broker 错误 → 失败结果；Broker 报瞬时 → `Err`（调用方 reject）
async fn query_codex_usage_via_broker() -> Result<UsageResult, String> {
    use crate::gateway_proto::{BrokerOp, BrokerPayload};
    use crate::provider_proxy::runtime::codes;
    match crate::provider_proxy::runtime::request_codex(BrokerOp::CodexOauthUsage).await {
        Ok(BrokerPayload::Usage { result }) => failure_to_result(result),
        Ok(_) => Ok(UsageResult::unsupported()),
        Err(e) if matches!(e.code, codes::BROKER_UNSUPPORTED | codes::BROKER_UNAVAILABLE) => {
            Ok(UsageResult::unsupported())
        }
        Err(e) => Ok(UsageResult::failed("provider.proxy_broker_error", e.detail)),
    }
}

/// 统一入口：读 providers.json → ChatGPT 订阅走 Broker；其余解析凭据（单一实现）→
/// 识别厂商 → 逐家查询 → 合并。
/// `Err` 只用于瞬时传输失败（命令 reject → 前端保留上次成功值）；其余都是 `Ok(UsageResult)`。
pub(crate) async fn query_provider_usage(provider_id: &str) -> Result<UsageResult, String> {
    let config = crate::providers::get_providers_config().map_err(|e| e.to_string())?;
    let Some(provider) = config.providers.iter().find(|p| p.id == provider_id) else {
        return Ok(UsageResult::unsupported());
    };
    if is_codex_oauth(provider.meta.as_ref()) {
        return query_codex_usage_via_broker().await;
    }
    let Some(resolved) = resolve_usage_target(&config, provider_id) else {
        return Ok(UsageResult::unsupported());
    };
    let vendors = detect_vendors(&resolved.base_url);
    if vendors.is_empty() {
        return Ok(UsageResult::unsupported());
    }
    let mut parts = Vec::with_capacity(vendors.len());
    for vendor in vendors {
        let result = query_vendor(vendor, &resolved.base_url, &resolved.api_key).await;
        parts.push((vendor.kind(), result));
    }
    let merged = merge_kind_results(parts);
    if is_transient(&merged) {
        return Err("transient network failure".to_string());
    }
    Ok(merged)
}
