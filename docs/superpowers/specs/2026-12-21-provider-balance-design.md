# Provider 额度呈现：统一查询接口，分类处理（设计方案）

日期：2026-12-21（v3：纳入 C5 子集，用户已批准「把能做的做了」）
状态：阶段一（按量余额 8 家）、阶段三（ChatGPT 订阅额度）、阶段四的智谱已实施（机制正本已落 `docs/provider-management.md`「额度查询」）；阶段二（Claude 官方订阅）与其余 8 家套餐档位待续，本稿保留作后续阶段的依据

## 意图

参考 cc-switch，让用户在 Provider 卡片上直接看到「还剩多少」——真金白银的余额，或套餐档位的剩余百分比。核心要求（用户原话）：**形成统一接口，分类处理**。

补上 `docs/provider-management.md`「第一版不做」里的「额度查询」；「额度保护」（限额拦截）继续不做。

## 目标 / 非目标 / 反目标

**目标**
- 统一入口：一个命令查一个 Provider 的全部可查额度；统一返回结构；卡片统一渲染
- 识别即启用：按 base_url 的 host/path 自动识别可查类别，零配置；命中多类就都查、合并展示（如智谱 = 套餐档位 + 账户余额）
- 余额为 0 / 套餐用尽不误报 Key 失效；失败有可重试状态；Key 只发给识别出的官方域名
- 桌面 / 浏览器 / 手机三端可见（桌面单点执行，远程只是读结果）

**非目标（不做，见 C4/C5 表内的 ❌ 行）**
- 脚本引擎（rquickjs：custom / general / newapi 自定义脚本模板）
- 需要额外凭据的厂商（火山 AK/SK、MiniMax Admin Key、智谱团队版、阿里/百度/腾讯云签名）
- OAuth 登录管理体系（xAI、GitHub Copilot 的额度查询前置）
- 自动轮询、托盘显示、额度保护

**实施阶段（用户已确认「把能做的做了」）**

| 阶段 | 内容 |
|---|---|
| 一 | 统一框架（detect + UsageResult + 卡片渲染）+ C1 余额 7 家 + C2 New API（88API） |
| 二 | Claude 官方订阅额度（读 CLI 凭据 + oauth/usage，无 Broker 改动） |
| 三 | ChatGPT 订阅额度（Broker 新 op + wham/usage） |
| 四 | C3 套餐档位 9 家（表驱动追加，入口不变） |

**反目标**
- 不做第二份状态：额度只在内存缓存，不落盘、不进 providers.json
- 不支持的厂商完全无感（不渲染任何额度痕迹、不报错）

## 厂商全景表（调查结论）

### C1 类：余额（金额，推理 Key 直查，识别即启用）

| id | host（host 标签边界匹配） | 端点 | 鉴权 | 单位 | 要点 |
|---|---|---|---|---|---|
| deepseek | api.deepseek.com | GET /user/balance | Bearer | CNY/USD | 多币种钱包只留非空行 |
| stepfun | api.stepfun.ai/.com | GET /v1/accounts | Bearer | CNY | |
| siliconflow | api.siliconflow.cn/.com | GET /v1/user/info | Bearer | CNY/USD | cn/com 定币种 |
| openrouter | openrouter.ai | GET /api/v1/credits | Bearer | USD | remaining = total_credits − total_usage |
| novita | api.novita.ai | GET /v3/user/balance | Bearer | USD | 单位 0.0001 USD，÷10000 |
| mimo | api.xiaomimimo.com | GET /v1/platform/balance | Bearer | CNY | total_available − frozen |
| zhipu | open.bigmodel.cn / api.z.ai | GET /api/biz/account/query-customer-account-report | Authorization 裸 Key | CNY/USD | availableBalance 缺失回退 balance |

### C2 类：New API 通用令牌额度（推理 Key 直查，白名单域识别即启用）

| id | host | 端点 | 单位 | 要点 |
|---|---|---|---|---|
| api88 | 88api.ai / 88api.net 及子域（仅 HTTPS） | GET {origin}/api/usage/token/ | CNY（500000 = ¥1） | 钱包行 + 限额 Key 行；未开「允许查询用户额度」给明确错误 |

`/api/usage/token/` 是 New API 系的通用令牌额度端点（用 sk- 推理 Key 查）。第一版只认 88api 白名单域；对任意未知站点启用留作后续手动开关（避免把 Key 发给陌生站）。

### C3 类：Coding Plan 套餐档位（百分比 + 重置时间，推理 Key 直查，识别即启用）

| id | host（部分带 path 条件） | 端点要点 | 要点 |
|---|---|---|---|
| kimi | api.kimi.com / api.kimi.ai + /coding | GET {base}/usages | 5h / 周 / 月档位 |
| zhipu | bigmodel.cn / api.z.ai | 套餐档位接口 | 无 Coding Plan 时静默跳过（C1 已有余额） |
| minimax | api.minimaxi.com/.cn/.io | M Plan 档位 | M Plan 套餐（按量余额要 Admin Key，见 C4） |
| zenmux | zenmux.ai、opencode.ai + /zen/go | usage 端点 | 档位带 USD 额度值 |
| opencode_go | opencode.ai + /inference/go | usage 端点 | |
| commandcode | api.commandcode.ai | quota 端点 | |
| ollama_cloud | ollama.com | GET /api/balance | 实为金额余额，归 C1 形态 |
| mimo_token_plan | token-plan-cn.xiaomimimo.com | GET /v1/platform/token_plan | 与 C1 的 mimo 同厂不同域，互不冲突 |
| openkodo | api.openkodo.ai/.dev | GET /api/plugin/usage | |

### C4 类：可查但需额外凭据（第一版不做，只在此登记扩展路径）

| 厂商 | 需要什么 | 原因 |
|---|---|---|
| 火山方舟 Agent Plan | 控制面 AK/SK 签名 | 与推理 Key 分离（cc-switch 亦如此，存 usage_script） |
| MiniMax 按量余额 | Admin Key（不可推理） | 平台规定 Admin API 与推理 Key 分离 |
| 智谱团队版 | API Key + 组织 ID + 项目 ID | 与个人版同域，无法自动识别 |
| 阿里百炼 / 百度千帆 / 腾讯混元 | 云平台 AK/SK 签名 OpenAPI | 无 API-Key 查余额接口 |
| ModelScope | —（免费额度，无公开余额 API） | |
| OpenAI / Anthropic / Google 官方 | —（无公开余额 API） | |

### C5 类：OAuth 订阅额度（做子集；cc-switch 策略 = 仅读取 CLI 已有凭据，不实现登录/刷新）

| 成员 | 凭据来源 | 端点 | CC-Box 决定 |
|---|---|---|---|
| Claude 官方订阅 | `~/.claude/.credentials.json`（尊重 CLAUDE_CONFIG_DIR；`claudeAiOauth.accessToken`）/ macOS Keychain（`security find-generic-password -s "Claude Code-credentials"`，经 `platform::new_command`） | GET api.anthropic.com/api/oauth/usage | ✅ 阶段二 |
| ChatGPT 订阅 | CC-Box 自有 codex_oauth 的 access token（只在 Broker 内存） | GET chatgpt.com/backend-api/wham/usage（+ rate-limit-reset-credits） | ✅ 阶段三，经 Broker 新 op |
| xAI SuperGrok / GitHub Copilot | 需各自 OAuth 登录管理体系（cc-switch 自建，CC-Box 无） | — | ❌ 前置是登录体系，不搭便车 |
| Gemini | — | — | ❌ Google 已停个人账号 Gemini CLI 服务（无可查） |

**挂载位置（设计决策）**：订阅额度是 CLI 登录状态的属性，不是 Provider 的属性——
- Claude 订阅额度：ProvidersSection 面板顶部通栏一行（有 CLI 登录就显示，与是否配置 Provider 无关）；凭据读不到 / 未登录则不显示
- ChatGPT 订阅额度：挂 ChatGPT Provider 卡的额度行（复用 codexStatusText 的先例位置；单账号全局状态）
- Claude OAuth access token 只在内存使用，不落盘、不进日志（与 ChatGPT token 同红线）

## 设计原则（代码组织，用户思想：统一管理，分类处理，便于更新，减少出错）

1. **单一注册表**：每家厂商一个条目 `{ id, host/path 匹配规则, 类别, 查询函数, 解析函数 }`，detect 与分发都从注册表走。加厂商 = 加一个条目 + 一个自包含实现 + 测试样例，不改框架代码
2. **每家自包含**：端点 URL、鉴权头、单位换算、解析逻辑全部聚在该厂商的实现单元内，不散落他处
3. **统一解析约定**：数字字段统一走一个 `parse_f64`（数字/字符串都认）；金额单位换算在条目里声明（88API `500000=¥1`、Novita `÷10000`）；「余额 0 ≠ Key 失效」的 is_valid 语义全类一致
4. **测试模式统一**：每家一条实测响应原文常量 + 同一组断言模式（success / items 数值 / unit）；照模板补，不发明新写法
5. **前端零改动扩展**：前端只认 `UsageItem` 三种形态的渲染器；后端加厂商，前端不需要新分支

## 统一接口设计

### 后端命令（唯一入口）

```
query_provider_usage(providerId) -> Result<UsageResult, String>
  1) 读 providers.json；凭据与地址取自 build_activation_snapshot（effective = 通用配置 +
     Provider 覆盖层 → resolve_provider），与本地代理 / 测连接同一份实现——CLI 用哪把
     Key、哪个地址，这里就是同一个。不直接读 Provider 原始 settings_config（通用层的值看不到）
  2) detect_usage_kinds(base_url) -> Vec<UsageKind>   // C1/C2/C3 可同时命中多类；host 匹配需新写（本项目无现成函数）
  3) 空集 → success:false, code=provider.usage_unsupported（前端记住，不再查、不显示）
  4) 逐类查询（net::global() 出站，15s 超时），items 合并返回
  5) 单类失败不拖垮整体：该类在原位记 Invalid 行，其余类照常展示
  6) 任一类瞬时传输失败 → 命令返回 Err（invoke reject），前端保留上次成功值
```

**多类合并语义**：
- 顶层 `success` = 至少一类成功；全部失败才 false，此时 `code`/`message` 取第一个失败的
- 混合结果顶层不带失败码（失败由行级 Invalid 行承载，附上游原文）
- 前端 `state` 只四态：`ok`（有任一 items）/ `failed`（全败）/ `loading` / `unsupported`；Invalid 行照常渲染为行内失败文本
- 刷新单位 = Provider 整体（点击重查全部命中类），不做行级重试——保持「一个 Provider 一次查询」的简单语义

**空 Key（预设占位符）**：前端发起前预检 `settingsConfig.env` 里提取到的 Key 为空 → 不发起查询、不渲染任何行、不记状态（填 Key 后挂载自然恢复）；后端兜底同样返回 unsupported。避免新卡未填 Key 就渲染失败行。

### 统一返回结构（serde camelCase）

```rust
struct UsageResult { success: bool, items: Vec<UsageItem>, code: Option<String>, message: Option<String> }
// UsageItem 三种形态，kind 区分：
//   Amount  { label, remaining, total?, used?, unit }        // C1/C2：金额行
//   Percent { label, utilization, resetsAt?,                 // C3：档位行（used 百分比）
//             usedAmount?, totalAmount?, amountUnit? }       // 可选金额（ZenMux USD 额度等），渲染「已用 23% · $1.2/$5」
//   Invalid { label?, message }                              // 该类查询失败/Key 失效行
```

- 前端按 kind 渲染：Amount → `余额 ¥12.34`（零/负红字）；Percent → `5h 档 已用 23% · 05:00 重置`
- 解析函数全部 `pub(crate)` 纯函数；测试样例移植 cc-switch 的厂商实测响应原文（ZHIPU_BALANCE_BODY、API88_WALLET_BODY、Kimi usages 等），真值来源 = 各厂商文档/实测
- 鉴权 401/403 → `provider.usage_auth_failed`；其余 HTTP 非 2xx → `provider.usage_http_error` + 状态码；上游业务原文作 message 透传（沿用 `TestConnectionResult` 的 code + message 模式）
- 瞬时网络失败 → 命令返回 Err（invoke reject），前端保留上次成功值（keep-last-good）

### 模块组织

- `src-tauri/src/provider_usage.rs`：统一入口 + detect + UsageResult 定义 + 余额解析（C1/C2，移植 cc-switch balance.rs）
- C3 档位解析量大（cc-switch coding_plan.rs 2200+ 行），独立 `provider_usage_plans.rs`；分两阶段实施（阶段一 C1+C2 统一框架上线，阶段二接 C3），detect 表驱动，加一类不改入口

### 前端

- `src/api/provider.ts`：`queryProviderUsage(providerId)`（经 transport）
- `src/stores/providers.ts`：内存缓存 `usage: Record<id, { items?, state: 'ok'|'failed'|'unsupported'|'loading', queriedAt }>`；卡片挂载/进面板时无缓存或超 5 分钟才查；unsupported 记住不再查
- `ProviderCard.vue` info 区加额度行（备注行同款）：Amount/Percent 各一行；零/负余额红字；加载「查询中…」；失败显示「额度查询失败」+ message，整行可点重试；正常态整行可点手动刷新（触屏可达）；unsupported 不渲染
- i18n：zh/en 键（`providerUsage`、`providerUsageQuerying`、`providerUsageFailed` 等）
- 手机/浏览器：rpc `read()` 通路天然可用；每端各自拉取的内存缓存，不走事件广播

### 登记链（检查清单）

新命令 `query_provider_usage` → commands.rs 定义 → lib.rs 注册 → `rpc_dispatch` registry `read()` → api/provider.ts 封装。无新事件、无新协议消息、无新 Broker op。

## 测试决策

**写**（独立真值来源）：
- C1/C2 各家解析纯函数测试（样例 = 厂商实测响应原文，含业务失败分支：88API 未开查询权限、智谱业务错误等）
- host 边界识别测试：子域/端口/大小写/末尾点认出；中转站路径/query/伪造后缀（`api.deepseek.com.evil.com`、`relay.example.com/.../api.deepseek.com`）、`xapi.deepseek.com`、http 明文 88api 拒绝——安全规则必须拦
- 多类命中合并测试：智谱（C1+C3）、MiMo（C1）与 MiMo Token Plan（C3）不同域互不误触；混合结果的顶层 success/Invalid 行语义（全败才顶层失败）
- Key 提取走 `extract_api_key` 单一实现的行为随它（不单独断言变量优先级，避免双份契约）

**交付边界**：每阶段是独立交付物，各自可发版、各自落正本文档；发版节奏由用户届时决定。远程 rpc 对该命令显式传更大 `timeoutMs`（出站查询 15s 上限 + 多类顺序执行余量，取 30s）。

**不写**：卡片 UI 摆放与样式（真机观感走手动检查清单）

## 文档去向（实施完成后）

- `docs/provider-management.md`：本节内容落为「额度查询」正本；IPC 表加命令行；「第一版不做」移除「额度查询」（保留「保护」）；关键文件表加新模块
- 本 spec 实施合入后删除（机制已落正本）

## 留给 builder 的细节

- host 标签边界匹配函数需新写（builder check 已核实 provider_protocol.rs 无现成可复用）
- 逐类查询的顺序（每类一个请求，顺序执行即可；不做并发复杂度）
- Percent 行的重置时间本地化格式
