# Provider 额度呈现 阶段一（统一框架 + C1 余额 7 家 + C2 New API）实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Provider 卡片显示 API 账户余额：统一查询入口 `query_provider_usage`，按 host 识别 7 家余额厂商 + 88API（New API 通用端点），卡片渲染额度行。

**Architecture:** 新 Rust 模块 `provider_usage.rs`（单一注册表：每家厂商一个条目 = host 规则 + 查询函数 + 自包含解析函数）；命令走 `rpc_dispatch` `read()` 登记；前端 providers store 内存缓存（unsupported 记忆、5 分钟 stale、keep-last-good），ProviderCard 渲染 Amount/Invalid 两形态（Percent 渲染器阶段四加）。

**Tech Stack:** Rust（reqwest 经 `net::global()` 出站网关）+ Vue 3 Pinia + Vitest + `cargo test`

**Spec:** [docs/superpowers/specs/2026-12-21-provider-balance-design.md](../specs/2026-12-21-provider-balance-design.md)（阶段一 = spec「实施阶段」表的第一行；多类合并语义、空 Key 预检、设计原则五条都在 spec 里）

**移植源:** cc-switch 解析实现与实测样例常量在 `D:\orczh\Documents\office\cc-switch-main\src-tauri\src\services\balance.rs`（只读参考，逐函数移植；HTTP 层换成 net 网关，JS 引擎层不要）。

## Global Constraints

- 出站 HTTP 一律 `net::global()`；本功能用 `send`（不跟随重定向，余额端点是固定 API），超时 15s 在 `build` 闭包里设
- 前端 invoke 一律经 `src/api/transport.ts`；组件禁止直接 import `@tauri-apps/api`
- Rust 返回前端的统一结构 `#[serde(rename_all = "camelCase")]`
- 新命令 `query_provider_usage` → commands.rs 定义 → lib.rs invoke_handler 注册 → `rpc_dispatch.rs` registry `read()` 登记（守卫测试强制）
- 后端面向用户的失败走稳定 code：`provider.usage_unsupported` / `provider.usage_auth_failed` / `provider.usage_http_error`；上游业务原文作 `message` 透传（模式同 `TestConnectionResult`）
- Key 不进 IPC 返回值、事件与日志
- Key 提取复用 `provider_protocol::resolve_provider` 单一实现（AUTH_TOKEN 优先），不另写选择逻辑
- 前端文案 i18n 扁平键，zh/en 同步（`src/i18n/locales/zh.ts`、`en.ts`）
- 测试：断言独立真值来源（厂商实测响应原文）；Rust 测试在 `src-tauri/src/tests/`（`tests/mod.rs` 登记，`cd src-tauri && cargo test`）；前端测试在 `tests/`（`npm test`）；命名 `Feature_SubFeature_SeqNum` + 中文注释
- 简单解析函数可为 `pub(crate)` 供测试；`detect_usage_kinds` 等入口 `pub(crate)`
- 本机散热受限：跑 `cargo test` 按需指定测试名过滤，不全量长跑

## Review Focus

1. **中转站地址嵌厂商域名**（`https://api.deepseek.com.evil.com/v1`、`https://relay.example.com/a/api.deepseek.com`、`https://xapi.deepseek.com`）→ 不得识别为厂商，Key 绝不发往非官方域。→ Task 1 host 边界测试锚定
2. **双 env 变量不同值**（`ANTHROPIC_AUTH_TOKEN` ≠ `ANTHROPIC_API_KEY`）→ 额度查询用的 Key 必须与 CLI 实际用的同一把（同源同序）。→ Task 4 断言入口复用 `resolve_provider`，无第二份提取逻辑
3. **预设占位符空 Key 的新建卡** → 不发起查询、不渲染失败行（与「不支持的厂商完全无感」同一待遇）。→ Task 6 store 测试锚定
4. **上游返回字符串数字 / null / "NaN"**（`"total_credits": "100.00"`、`"availableBalance": null`）→ 数字/字符串都认，非法值整条拒绝不显示假余额。→ Task 2/3 解析测试锚定
5. **余额接口偶发 5xx / 超时** → 前端保留上次成功值继续展示，不闪成失败态；首次查询失败才显示可重试失败行。→ Task 6 keep-last-good 测试锚定

---

### Task 1: Rust 模块骨架：类型 + host 匹配 + detect

**Files:**
- Create: `src-tauri/src/provider_usage.rs`
- Create: `src-tauri/src/tests/provider_usage.rs`
- Modify: `src-tauri/src/lib.rs`（`mod provider_usage;`，按现有 mod 声明字母序或就近插入）
- Modify: `src-tauri/src/tests/mod.rs`（登记 `provider_usage`）

**Interfaces:**
- Produces: `UsageResult`/`UsageItem`（serde camelCase，Task 4 命令返回、Task 6 前端类型同构）、`UsageKind`、`detect_usage_kinds(base_url: &str) -> Vec<UsageKind>`、`host_matches(base_url: &str, hosts: &[&str]) -> bool`（均 `pub(crate)`）

- [ ] **Step 1: 写失败测试（host 边界 + detect）**

在 `src-tauri/src/tests/provider_usage.rs`（参照 `tests/provider_protocol.rs` 的模块引用方式）：

```rust
// Feature_ProviderUsage_HostBoundary_001
// host 标签边界匹配：合法域/子域/端口/大写/末尾点/无 scheme 认出
#[test] fn host_boundary_accepts_official_hosts_and_subdomains() {
    for url in ["https://api.deepseek.com/anthropic", "HTTPS://API.DEEPSEEK.COM",
        "https://eu.api.deepseek.com:8443/v1", "https://api.deepseek.com./v1",
        "api.deepseek.com/v1"] {
        assert!(crate::provider_usage::host_matches(url, &["deepseek.com"]), "{url}");
    }
}
// Feature_ProviderUsage_HostBoundary_002
// 中转站/伪造后缀/路径内域名/不同标签一律拒绝——Key 只发官方域
#[test] fn host_boundary_rejects_relay_and_spoofed_hosts() {
    for url in ["https://relay.example.com/api.deepseek.com/v1",
        "https://relay.example.com/v1?upstream=https://api.deepseek.com",
        "https://api.deepseek.com.relay.example.com/v1", "https://xapi.deepseek.com/v1",
        "https://api.deepseek.com.evil.com/v1"] {
        assert!(!crate::provider_usage::host_matches(url, &["deepseek.com"]), "{url}");
    }
    // 完全无关的 host 不误判
    assert!(!crate::provider_usage::host_matches("https://api.example.com", &["deepseek.com"]));
}
// Feature_ProviderUsage_Detect_003
// detect_usage_kinds：7 家 → [Balance]；88api 域 → [NewApiQuota]；智谱两域 → [Balance]；
// 未知域/官方 anthropic → 空
#[test] fn detect_maps_hosts_to_usage_kinds() {
    use crate::provider_usage::{detect_usage_kinds, UsageKind};
    assert_eq!(detect_usage_kinds("https://api.deepseek.com"), vec![UsageKind::Balance]);
    assert_eq!(detect_usage_kinds("https://api.siliconflow.com/v1"), vec![UsageKind::Balance]);
    assert_eq!(detect_usage_kinds("https://open.bigmodel.cn/api/anthropic"), vec![UsageKind::Balance]);
    assert_eq!(detect_usage_kinds("https://api.z.ai"), vec![UsageKind::Balance]);
    assert_eq!(detect_usage_kinds("https://api.88api.net/v1"), vec![UsageKind::NewApiQuota]);
    // http 明文的 88api 域不认（Key 明文外发风险）
    assert!(detect_usage_kinds("http://api.88api.net/v1").is_empty());
    assert!(detect_usage_kinds("https://88api.net.example.com/v1").is_empty());
    assert!(detect_usage_kinds("https://api.anthropic.com").is_empty());
    assert!(detect_usage_kinds("https://relay.example.com/v1").is_empty());
}
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cd src-tauri && cargo test provider_usage`
Expected: 编译失败（模块不存在）

- [ ] **Step 3: 实现 `provider_usage.rs` 骨架**

```rust
//! Provider 额度查询：统一入口 + 单一注册表（每家厂商自包含条目）。
//! 设计正本 docs/provider-management.md「额度查询」；spec docs/superpowers/specs/。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UsageKind {
    /// C1：厂商官方余额端点（DeepSeek/StepFun/SiliconFlow/OpenRouter/Novita/MiMo/智谱）
    Balance,
    /// C2：New API 通用令牌额度（GET {origin}/api/usage/token/，现仅 88api 白名单域）
    NewApiQuota,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageResult {
    pub success: bool,
    pub items: Vec<UsageItem>,
    /// 稳定错误码（provider.usage_*）；混合结果（部分类成功）为 None
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// 上游业务原文 / 附加说明；不得含 Key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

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
```

`host_matches(base_url, hosts)`：从 `base_url` 提取 host（`reqwest::Url::parse` 失败时按字符串手工提取：剥 `https?://`、截到第一个 `/ ? #`、去 `@` 前的 userinfo、去 `:port`、去末尾 `.`），小写化后与每个 suffix 比较：相等或以 `.suffix` 结尾。**注意** host 提取必须先剥 userinfo 再剥端口，否则 `evil.com#` 类构造可能绕过。

`detect_usage_kinds(base_url)`：按序匹配（命中即收集，一个域可命中多类）：
- `host_matches(url, &["deepseek.com"])` → Balance
- `&["stepfun.ai", "stepfun.com"]` → Balance
- `&["siliconflow.cn", "siliconflow.com"]` → Balance
- `&["openrouter.ai"]` → Balance
- `&["novita.ai"]` → Balance
- `&["xiaomimimo.com"]` → Balance
- `&["bigmodel.cn"]` 或 `&["z.ai"]` → Balance（智谱）
- 88api：仅当 URL scheme 为 https 且 `host_matches(url, &["88api.ai", "88api.net"])` → NewApiQuota

`lib.rs` 加 `mod provider_usage;`；`tests/mod.rs` 登记测试模块（照现有条目格式）。

- [ ] **Step 4: 跑测试确认通过**

Run: `cd src-tauri && cargo test provider_usage`
Expected: 3 个测试 PASS

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/provider_usage.rs src-tauri/src/tests/provider_usage.rs src-tauri/src/lib.rs src-tauri/src/tests/mod.rs
git commit -m "feat(provider): 额度查询模块骨架——host 边界识别与类别检测"
```

---

### Task 2: C1 解析器 A 组：DeepSeek / StepFun / SiliconFlow / OpenRouter

**Files:**
- Modify: `src-tauri/src/provider_usage.rs`（追加解析函数 + `parse_f64` 工具）
- Modify: `src-tauri/src/tests/provider_usage.rs`（追加测试）

**Interfaces:**
- Consumes: Task 1 的 `UsageItem::Amount`
- Produces: `pub(crate) async fn` 组在 Task 4 被引用；解析签名统一 `fn parse_xxx(body: &serde_json::Value) -> UsageResult`（纯函数）；`pub(crate) fn parse_f64(v: &serde_json::Value) -> Option<f64>`（数字与字符串都认，拒绝 NaN/inf，见 cc-switch `usage_http.rs::parse_f64` 同规则）

- [ ] **Step 1: 写失败测试（实测样例 = 厂商文档/真实响应，移植自 cc-switch balance.rs 测试）**

```rust
// Feature_ProviderUsage_ParseDeepSeek_004：多币种钱包只留非空行；全空/全有则全留；负余额照常返回
// 样例：{"balance_infos":[{"currency":"CNY","total_balance":"0.00"},{"currency":"USD","total_balance":"12.34"}]}
// 期望：success=true，items 仅剩 USD 行（remaining=12.34，unit="USD"，label="CNY"→币种名填 label）
// Feature_ProviderUsage_ParseStepFun_005：{"balance": "88.5"} → Amount{remaining:88.5, unit:"CNY", label:"StepFun"}
// Feature_ProviderUsage_ParseSiliconFlow_006：{"data":{"totalBalance":"42.10"}} → Amount{remaining:42.1, unit:"CNY"}
//   缺 data 字段 → success=false
// Feature_ProviderUsage_ParseOpenRouter_007：
//   {"data":{"total_credits":"100.00","total_usage":"25.50"}} → Amount{remaining:74.5, total:100.0, used:25.5, unit:"USD", label:"OpenRouter"}
//   {"total_credits":100,"total_usage":105}（顶层无 data 包装也认）→ remaining:-5.0，success=true
//   非法值组：{}、{"data":null}、缺 total_credits、缺 total_usage、"NaN"、"inf"、1e308 相减溢出 → 全部 success=false 且 items 空
```

以上每条断言的期望值全部来自响应样例本身手算（74.5 = 100 − 25.5），不接受从实现抄值。

- [ ] **Step 2: 跑测试确认失败**

Run: `cd src-tauri && cargo test provider_usage::tests -- provider_usage_parse`
Expected: 编译失败（解析函数不存在）

- [ ] **Step 3: 移植实现**

从 cc-switch `src-tauri/src/services/balance.rs` 移植四个纯解析函数（保持逐字段语义，含注释里的行为原因），改造点只有：返回类型换成 `UsageResult`/`UsageItem::Amount`；`parse_f64_field` 收敛为本模块 `parse_f64`：

- `parse_deepseek_balance`（多币种空钱包过滤逻辑原样保留：任一 > 0 时丢弃 0 值行）
- `parse_stepfun` 部分（`balance` 字段，unit CNY，label "StepFun"）
- `parse_siliconflow` 部分（`data.totalBalance`；cn/com 币种区分放 Task 4 查询函数——解析层只收 is_cn 参数或拆两个包装，签名自定但测试锚定 CNY）
- `parse_openrouter_balance`（含 `is_finite` 防溢出全部分支）

- [ ] **Step 4: 跑测试确认通过**

Run: `cd src-tauri && cargo test provider_usage`
Expected: Task 1 + 本任务全部 PASS

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/provider_usage.rs src-tauri/src/tests/provider_usage.rs
git commit -m "feat(provider): DeepSeek/StepFun/SiliconFlow/OpenRouter 余额解析"
```

---

### Task 3: C1/C2 解析器 B 组：Novita / MiMo / 智谱 / 88API

**Files:**
- Modify: `src-tauri/src/provider_usage.rs`
- Modify: `src-tauri/src/tests/provider_usage.rs`

**Interfaces:**
- Consumes: Task 2 的 `parse_f64`、`UsageItem::Amount`
- Produces: 四家解析函数（同 Task 2 签名模式）

- [ ] **Step 1: 写失败测试（实测原文常量从 cc-switch 测试模块移植）**

```rust
// 实测原文常量（cc-switch balance.rs 测试模块原样移植，标注采集日期）：
// ZHIPU_BALANCE_BODY = r#"{"code":200,"msg":"操作成功","data":{"balance":14.68002004,"rechargeAmount":15.0,...,"availableBalance":14.68002004,"frozenBalance":0.0,...},"success":true}"#
// API88_WALLET_BODY  = r#"{"code":true,"data":{...,"total_available":-14386383,...,"unlimited_quota":true,"user_quota":{"total_available":392024117933,...}},"message":"ok"}"#

// Feature_ProviderUsage_ParseNovita_008：单位 0.0001 USD → ÷10000
//   {"availableBalance":255000.0} → remaining 25.5；0 → 0；-50000 → -5；null/"invalid"/"inf"/缺字段 → success=false
// Feature_ProviderUsage_ParseMimo_009：
//   {"balance_infos":[{"currency":"CNY","total_available":"500.50","frozen_balance":"0.00"}]} → remaining 500.5 unit CNY label "Xiaomi MiMo"
//   frozen 12.00 + total 12.00 → remaining 0.0；balance_infos 空/缺 → success=false
// Feature_ProviderUsage_ParseZhipu_010：
//   ZHIPU_BALANCE_BODY → remaining 14.68002004 unit CNY label "Zhipu GLM"
//   {"success":true,"data":{"balance":"3.5"}}（无 availableBalance 回退 balance）→ 3.5
//   success=false → 透传 msg 作 message，success=false
//   availableBalance "inf" / data null → success=false
// Feature_ProviderUsage_Parse88api_011：
//   API88_WALLET_BODY → 1 行：remaining 784048.235866 CNY label "88API"（392024117933+14386383=406410512... 注意：直接 392024117933/500000 手算校验）
//   limited key（unlimited_quota=false + user_quota）→ 2 行：钱包行在前、Key 行在后（label "88API Key"，含 total/used）
//   unlimited 且无 user_quota → success=false，message 含「允许查询用户额度」指引（文案：在 88API 控制台为该 Key 打开「允许查询用户额度」）
//   code 非 true / data null → success=false 透传 message
```

实现者注意：88API 单位换算 `API88_QUOTA_PER_CNY: f64 = 500000.0`（500000 额度 = ¥1），期望值从样例原文手算得出，不从实现抄。

- [ ] **Step 2: 跑测试确认失败**

Run: `cd src-tauri && cargo test provider_usage`
Expected: 新增 4 组编译失败

- [ ] **Step 3: 移植实现**

从 cc-switch balance.rs 移植 `parse_novita_balance`、`parse_mimo_balance`、`parse_zhipu_balance`、`parse_88api_balance`（含 `API88_QUOTA_PER_CNY` 常量），改造点同 Task 2（返回类型 + parse_f64 收敛）。zhipu 的「透传上游业务 msg」对应 spec 的 message 语义。

- [ ] **Step 4: 跑测试确认通过**

Run: `cd src-tauri && cargo test provider_usage`
Expected: 全部 PASS

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/provider_usage.rs src-tauri/src/tests/provider_usage.rs
git commit -m "feat(provider): Novita/MiMo/智谱/88API 余额解析与实测样例"
```

---

### Task 4: HTTP 查询函数 + 统一入口 + 合并语义

**Files:**
- Modify: `src-tauri/src/provider_usage.rs`
- Modify: `src-tauri/src/tests/provider_usage.rs`

**Interfaces:**
- Consumes: Task 1–3 全部；`crate::providers::get_providers_config()`；`crate::provider_protocol::resolve_provider(meta, settings)`；`crate::net::global()`
- Produces: `pub(crate) async fn query_provider_usage(provider_id: &str) -> UsageResult`（Task 5 命令薄包装它）；`pub(crate) fn merge_kind_results(parts: Vec<(UsageKind, UsageResult)>) -> UsageResult`

- [ ] **Step 1: 写失败测试（合并语义纯函数 + 入口降级分支，不碰网络）**

```rust
// Feature_ProviderUsage_Merge_012：两类都成功 → success=true，items 顺序拼接，顶层无 code/message
// Feature_ProviderUsage_Merge_013：Balance 失败(success=false) + NewApi 成功 → success=true，失败类降级为 Invalid 行（message 取其 message），顶层无 code
// Feature_ProviderUsage_Merge_014：全部失败 → success=false，code/message 取第一个失败类的
// Feature_ProviderUsage_Entry_015：provider_id 不存在 → success=false code=provider.usage_unsupported
//   （实现里通过临时 providers.json 或直接测内部 fn find_provider 分支；不写网络）
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cd src-tauri && cargo test provider_usage`
Expected: `merge_kind_results` 等不存在

- [ ] **Step 3: 实现**

1. **读体 helper** `async fn fetch_json(url: String, key: &str, auth: AuthShape) -> Result<serde_json::Value, UsageFail>`：`net::global().send(&url, |client| client.get(&url).header(...).timeout(15s))` → 非 2xx 返回 `UsageFail::Http(status)`（401/403 → `UsageFail::Auth(status)`）→ 读体 + `serde_json::from_str` 失败 → `UsageFail::Body`。`AuthShape`：`Bearer`（大多）/ `Raw`（智谱裸 Key，无 Bearer 前缀）。88API 的 URL 用用户填写的 origin（从 base_url 提取 scheme+host+port，不带路径）。
2. **每家一个查询函数** `async fn query_deepseek(key) -> UsageResult` 等，形态统一：构造 URL 常量（智谱按 bigmodel.cn/z.ai 选站、SiliconFlow 按 cn/com 选站）→ fetch_json → 调对应 parse。集中一个 `match UsageKind` 的分发。
3. **合并** `merge_kind_results`：按 Step 1 语义。
4. **入口** `query_provider_usage(provider_id)`：
   - `get_providers_config()` 找不到 id → unsupported
   - `resolve_provider(p.meta.as_ref(), &p.settings_config)` Err → unsupported（Key 缺失/地址坏都归「当前无可查额度」，对齐 spec 空 Key 兜底）
   - `detect_usage_kinds(&resolved.base_url)` 空 → unsupported
   - codex_oauth Provider（`provider_protocol::is_codex_oauth`）→ unsupported（阶段三再接）
   - 顺序逐类查询 → `merge_kind_results`
   - **任何日志不得含 Key 与完整 URL（只留 host）**

- [ ] **Step 4: 跑测试确认通过**

Run: `cd src-tauri && cargo test provider_usage && cargo check`
Expected: PASS，编译干净

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/provider_usage.rs src-tauri/src/tests/provider_usage.rs
git commit -m "feat(provider): 额度查询统一入口与多类合并语义（net 网关出站）"
```

---

### Task 5: 命令注册链（commands → lib → rpc_dispatch）

**Files:**
- Modify: `src-tauri/src/commands.rs`（在 `test_provider_connection` 附近追加）
- Modify: `src-tauri/src/lib.rs`（invoke_handler 列表）
- Modify: `src-tauri/src/rpc_dispatch.rs`（registry，providers 组，即 `test_provider_connection` 登记行附近）

**Interfaces:**
- Consumes: Task 4 `query_provider_usage(provider_id: &str)`
- Produces: Tauri command `query_provider_usage(providerId: string) -> UsageResult`（`Err(String)` 仅瞬时网络失败，前端 keep-last-good 依赖它）

- [ ] **Step 1: 实现命令与登记**

```rust
// commands.rs（普通 #[tauri::command]，read 类不需要 #[cc_command] 宏——宏只用于写命令广播）
#[tauri::command]
pub async fn query_provider_usage(provider_id: String) -> Result<crate::provider_usage::UsageResult, String> {
    Ok(crate::provider_usage::query_provider_usage(&provider_id).await)
}
```

- `lib.rs` invoke_handler：追加 `commands::query_provider_usage,`（紧跟 `test_provider_connection` / `fetch_provider_models` 行）
- `rpc_dispatch.rs` registry：追加 `"query_provider_usage" => read() => |provider_id: String| crate::commands::query_provider_usage,`

- [ ] **Step 2: 编译 + 守卫测试**

Run: `cd src-tauri && cargo check && cargo test rpc_dispatch`
Expected: 编译干净；rpc_dispatch 守卫测试（强制所有 command 登记的那条）PASS

- [ ] **Step 3: 手动冒烟（桌面 dev）**

Run: `npm run tauri:dev`，浏览器/控制台执行（或临时在 Provider 卡片加 console）：
`window.__TAURI__.invoke('query_provider_usage', { providerId: '<某 DeepSeek 卡 id>' })`
Expected: 返回 `{ success, items: [{kind:'amount', ...}] }`；未识别厂商返回 `code: 'provider.usage_unsupported'`
（若本机无对应真 Key，此步降级为「返回 unsupported 结构正确」，真余额验证交给用户验收清单）

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/lib.rs src-tauri/src/rpc_dispatch.rs
git commit -m "feat(provider): query_provider_usage 命令与 rpc read() 登记"
```

---

### Task 6: 前端：类型 + API + store 缓存状态机

**Files:**
- Modify: `src/types/provider.ts`（追加 UsageItem/UsageResult，与 Rust serde 同构：`kind: 'amount' | 'percent' | 'invalid'`）
- Modify: `src/api/provider.ts`（`queryProviderUsage`，invoke 第三参 `{ timeoutMs: 30000 }`——远程 rpc 默认 15s 会截断多类查询）
- Modify: `src/stores/providers.ts`
- Test: `tests/providers-usage.test.ts`（新建，Vitest + `@tauri-apps/api/mocks` mockIPC，参照 `tests/` 现有 store 测试模式）

**Interfaces:**
- Consumes: Task 5 的命令名与返回结构
- Produces: store 内 `usage` 状态、`ensureUsage(id: string): Promise<void>`（挂载/进面板调）、`refreshUsage(id: string)`（点击刷新）、`clearUsage(id: string)`（update/remove 后清）、`hasUsableKey(provider): boolean`（前端空 Key 预检）

- [ ] **Step 1: 写失败测试（状态机五案例）**

```typescript
// Feature_ProviderUsage_StoreFirstQuery_001：首次 ensureUsage → loading → ok，items 存进 usage[id]；缓存 5 分钟内二次调用不重复 invoke
// Feature_ProviderUsage_StoreUnsupported_002：后端返回 code='provider.usage_unsupported' → state='unsupported'，之后不再 invoke（即使过 stale 窗口）
// Feature_ProviderUsage_StoreKeepLastGood_003：已有 ok 数据时 invoke reject（瞬时失败）→ 保留旧 items，state 仍 'ok'，不闪失败
// Feature_ProviderUsage_StoreFirstFail_004：首次即 reject/全败 → state='failed'，保留 code+message，可 refresh 重试
// Feature_ProviderUsage_StoreEmptyKey_005：provider.settingsConfig.env 里 AUTH_TOKEN/API_KEY 全空 → ensureUsage 直接返回，从不 invoke
// Feature_ProviderUsage_StoreClearOnEdit_006：update(id) / remove(id) 后 usage[id] 被清除（下次挂载重新查询）
```

- [ ] **Step 2: 跑测试确认失败**

Run: `npm test -- providers-usage`
Expected: FAIL（函数不存在）

- [ ] **Step 3: 实现**

store 内新增（不持久化，纯内存）：

```typescript
interface UsageEntry {
  state: 'loading' | 'ok' | 'failed' | 'unsupported'
  items?: UsageItem[]
  code?: string
  message?: string
  queriedAt?: number   // 成功时间戳，5 分钟 stale
}
```

- `ensureUsage`：unsupported 记忆永不重查（本次运行内存级）；ok 且 5 分钟内跳过；loading 跳过
- `refreshUsage` = 忽略缓存强制查
- `hasUsableKey`：读 `settingsConfig.env`，`ANTHROPIC_AUTH_TOKEN` / `ANTHROPIC_API_KEY` 任一非空字符串即真（与后端 extract_api_key 的前两个变量一致即可，**不搬完整优先级链**——前端只做「有没有」预检，用哪把由后端单一实现决定）
- `update`/`remove` 成功路径末尾调 `clearUsage(id)`

- [ ] **Step 4: 跑测试确认通过**

Run: `npm test -- providers-usage`
Expected: 6 案例 PASS

- [ ] **Step 5: Commit**

```bash
git add src/types/provider.ts src/api/provider.ts src/stores/providers.ts tests/providers-usage.test.ts
git commit -m "feat(provider): 前端额度查询状态机（缓存/unsupported 记忆/keep-last-good）"
```

---

### Task 7: ProviderCard 额度行 + i18n

**Files:**
- Modify: `src/components/settings/providers/ProviderCard.vue`
- Modify: `src/components/settings/providers/ProviderList.vue`（卡片挂载时触发 `ensureUsage`——触发点放列表层避免每卡自行 effect；若列表层已有挂载钩子则就地加）
- Modify: `src/i18n/locales/zh.ts` / `en.ts`

**Interfaces:**
- Consumes: Task 6 的 store 状态与 actions
- Produces: 卡片额度行渲染（amount / invalid 两形态；percent 分支留空 default，阶段四补）

- [ ] **Step 1: 渲染实现**

额度行放在 `provider-notes` 同层（备注行下方，样式同 `.provider-notes` 的 12px 行），规则：

- `state === 'ok'`：每个 item 一行（最多渲染 3 行防长列表）：
  - `amount`：`{{ label }}：{{ remaining }} {{ unit }}`，`remaining <= 0` 时数字用 `var(--status-error)` 红色；`remaining` 为 null 显示 `--`
  - `invalid`：灰字 `t('providerUsageFailed')` + `item.message` 截断（CSS ellipsis，title 提示全文）
  - `percent` / 未知 kind：本阶段不渲染
- `state === 'loading'`：一行灰字 `t('providerUsageQuerying')`
- `state === 'failed'`：一行 `t('providerUsageFailed')` + `message`；整行可点击
- `state === 'unsupported'` 或无 entry：**不渲染任何 DOM**（含不占位的空元素）
- 整个额度区（存在时）`@click="refreshUsage(provider.id)"`，`cursor: pointer`，触屏无 hover 也可达；不做行级重试（spec：刷新单位 = Provider 整体）
- 预置 88API/DeepSeek 等卡片的 label 由后端返回（如 "88API"、"88API Key"），前端只拼 `label` 不再翻译厂商名

i18n 键（zh/en 同步）：`providerUsageQuerying`（查询中…/Querying…）、`providerUsageFailed`（额度查询失败/Usage query failed）、`providerUsageRetryHint`（点击重试/Click to retry）。

- [ ] **Step 2: 手动验证（build 后交付检查清单，UI 摆放不写自动化测试）**

Run: `npm run build`，`npm run tauri:dev` 桌面看 + 检查清单交给用户：

1. 新建一个未填 Key 的 DeepSeek 预设卡 → 不出现任何额度行（不算 bug：设计如此）
2. 有真 Key 的 DeepSeek 卡 → 显示 `DeepSeek：¥xx.xx`；点击额度行 → 数字可能刷新（余额没变数字不变是正常的）
3. 随便一个自定义中转站卡 → 无额度行
4. 断网后点一张已有余额的卡 → 数字保持原值不闪错误（keep-last-good）
5. 手机浏览器（`npm run build` 后）同桌面表现，额度行不把卡片撑出横向滚动

- [ ] **Step 3: Commit**

```bash
git add src/components/settings/providers/ProviderCard.vue src/components/settings/providers/ProviderList.vue src/i18n/locales/zh.ts src/i18n/locales/en.ts
git commit -m "feat(provider): 卡片额度行渲染与点击刷新"
```

---

### Task 8: 文档落正本 + 收尾

**Files:**
- Modify: `docs/provider-management.md`
- Modify: `docs/development.md`「新增功能检查清单（完整版）」（如有登记表）

- [ ] **Step 1: provider-management.md 按正本写法落「额度查询」小节**

内容（机制 + 数据结构 + 踩坑，从 spec 浓缩）：统一入口与 detect 注册表、8 家端点表（含单位换算与实测要点）、多类合并语义、空 Key 预检、Key 复用 extract_api_key、host 边界安全规则、IPC 表加 `query_provider_usage` 行、关键文件表加 `provider_usage.rs`、「第一版不做」清单移除「额度查询」保留「保护」、阶段二/三/四的扩展路径一句话。

- [ ] **Step 2: spec 状态更新**

`docs/superpowers/specs/2026-12-21-provider-balance-design.md` 头部标注「阶段一已实施；阶段二/三/四待续」（spec 保留至四阶段全部完成后删除）。

- [ ] **Step 3: 全量验证**

Run: `cd src-tauri && cargo test provider_usage rpc_dispatch && cargo check` + `npm test` + `npm run build`
Expected: 全绿；build 产物无新告警

- [ ] **Step 4: Commit**

```bash
git add docs/provider-management.md docs/superpowers/specs/2026-12-21-provider-balance-design.md
git commit -m "docs(provider): 额度查询机制落正本"
```

---

## 验收（阶段一完成后交给用户的最小清单）

按用户手里的真 Key 逐厂商验证（解析有实测原文兜底，真实链路只有真 Key 能验）：

| # | 操作 | 预期 |
|---|---|---|
| 1 | 打开设置 → Provider，看有真 Key 的 DeepSeek/SiliconFlow/OpenRouter 卡 | 各自显示余额行，金额与厂商控制台一致 |
| 2 | 88API 卡（Key 开了「允许查询用户额度」） | 显示钱包余额；未开的显示指引文案 |
| 3 | 自定义中转站卡 | 无额度行、无报错 |
| 4 | 手机浏览器打开同一面板 | 同桌面；无横向溢出 |
| 5 | 真实调用一晚后次日再看 | 数字变化合理，无残留 loading |
