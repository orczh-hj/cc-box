# Provider 管理

API Provider 配置管理，支持多厂商预设、自定义配置、通用参数合并、一键激活切换。

数据结构兼容 [cc-switch](https://github.com/area44/cc-switch)，支持从 cc-switch 数据库导入。

## 响应逻辑原则（schema v2：分层存储 + 读时合成）

### 一、分层模型

| 层级 | 来源 | 角色 |
|------|------|------|
| 第 3 层（最高） | `provider.settingsConfig` | Provider 显式覆盖（只存差异） |
| 第 2 层 | `commonConfig.settings` | 通用配置默认值 |
| 第 1 层 | `~/.claude/settings.json` 现状 | 用户配置底座（独有键全部保留） |

- `effective = deepMerge(通用配置, Provider 覆盖层)`，**Provider 优先**。
- 通用配置是否生效：`commonConfig.enabled && (meta.commonConfigEnabled ?? true)`。
- `meta.commonConfigRemoved`（JSON Pointer 数组）可显式屏蔽某条继承项。
- Claude Code 状态字段（`enabledPlugins` 等）不参与合成，始终由用户现状保留。

### 二、JSON 是唯一真相源（展示 effective）

ProviderEditPanel 的 `jsonContent` 持有当前展示内容：
- 勾选"应用通用配置"时展示 `effective`（通用默认 + 覆盖层）；
- 取消勾选时展示覆盖层本身。
- Env 表单只是 `env` 字段的结构化视图，所有读取走 `parsedConfig` computed 缓存。

### 三、保存 = effective → 覆盖层

保存时计算 `overrides = diffAgainstCommon(effective, common)`：
与通用配置相同的叶子不落盘（自动继承），不同的值写入 Provider。
用户删除的继承项记录到 `meta.commonConfigRemoved`。

### 四、勾选/取消可逆

- 勾选：把当前覆盖层展开为 effective（重新出现继承值）；
- 取消：把 effective 还原为覆盖层（继承值隐藏）。
- 通用配置从未物化进 Provider，因此取消勾选**完全可逆**，再次勾选即恢复。
- 面板 dirty 时，外部通用配置更新**不覆盖**编辑器，只显示提示。

### 五、通用配置保存不再批量改写 Provider

保存通用配置只更新 `commonConfig`；前端随后重激活当前活跃 Provider，
让新默认值写入 `settings.json`。不再遍历 Provider 做物化合并。

### 六、激活 = 分层合成 + 用户现状合并 + 残留清理

`activate_provider`：

1. `strip_cc_state_fields` 剥离状态字段；
2. 读取用户 `settings.json`（尊重 `CLAUDE_CONFIG_DIR`）；坏 JSON 拒绝覆盖；
3. 覆盖前备份 `settings.json.cc-box.bak`；
4. 删除 `appliedSettings.paths` 中「本次 effective 不再包含」的残留键；
5. `deepMerge(用户现状, effective)`：Provider/通用配置覆盖同名叶值，用户独有键保留；
6. 原子写入，并更新 `appliedSettings`。

### 七、不自动保存

所有编辑仅存于本地 ref，持久化只在用户点击保存时发生。

### 响应矩阵

| 用户操作 | 系统响应 | 持久化 |
|---------|---------|--------|
| 修改 JSON | Env 表单刷新 | 否 |
| 修改 Env 字段 | JSON 更新 | 否 |
| **勾选**"应用通用配置" | 覆盖层 → 展开 effective | 否（本地） |
| **取消勾选**"应用通用配置" | effective → 还原覆盖层，标记 `meta.commonConfigEnabled = false` | 否（本地） |
| 保存 Provider | `diffAgainstCommon` 得到覆盖层 + removed 路径 → 写 `providers.json` | 是（不写 `settings.json`） |
| 保存通用配置 | 只更新 `commonConfig` → 重新激活当前 Provider | **是** |
| 激活（"使用"按钮） | 合成 effective → 合并用户现状 → 清理残留键 | 是（写 `settings.json`） |

## 数据结构

### 文件存储

| 文件 | 用途 | 读写 |
|------|------|------|
| `~/.cc-box/providers.json` | Provider 列表 + 通用配置 + 激活状态 | 读写 |
| `~/.claude/settings.json` | Claude Code 运行时配置（激活时写入） | 写入 |
| `~/.cc-switch/cc-switch.db` | cc-switch SQLite 数据库（导入时读取） | 只读 |

> Provider 页工具栏「打开用户配置」：桌面端经 Rust 命令 `open_claude_user_settings` 在文件管理器中打开配置所在目录并选中文件（文件不存在时退化为打开 `~/.claude` 目录）
> 用户级 `settings.json`（尊重 `CLAUDE_CONFIG_DIR`）；浏览器/手机模式不显示该按钮。
> 注意不能走 JS `@tauri-apps/plugin-shell` 的 `open`——它只允许 http(s)/mailto/tel，本地路径会被 scope 拒绝。

### Provider 配置结构 (`providers.json`)

```jsonc
{
  "schemaVersion": 2,              // 1 = 旧版物化语义；2 = 分层存储
  "providers": [
    {
      "id": "uuid-123",
      "name": "我的 Anthropic",
      // 只存覆盖层：与通用配置相同的值会自动继承，不落盘
      "settingsConfig": {
        "env": {
          "ANTHROPIC_AUTH_TOKEN": "sk-ant-xxx",
          "ANTHROPIC_BASE_URL": "https://api.anthropic.com",
          "ANTHROPIC_MODEL": "claude-sonnet-4-6",
          "ANTHROPIC_DEFAULT_HAIKU_MODEL": "claude-haiku-4-5-20251001",
          "ANTHROPIC_DEFAULT_SONNET_MODEL": "claude-sonnet-4-6",
          "ANTHROPIC_DEFAULT_OPUS_MODEL": "claude-opus-4-7"
        },
        "model": "claude-sonnet-4-6"
      },
      "websiteUrl": "https://anthropic.com",
      "category": "official",
      "createdAt": 1715555555000,
      "sortIndex": 0,
      "notes": "我的主账号",
      "meta": {
        "commonConfigEnabled": true,
        "commonConfigRemoved": [],   // JSON Pointer，如 ["/env/FOO"]
        "apiFormat": "anthropic",
        "apiKeyField": "ANTHROPIC_AUTH_TOKEN"
      },
      "icon": "anthropic",
      "iconColor": "#D4915D",
      "inFailoverQueue": false
    }
  ],
  "commonConfig": {
    "enabled": true,
    "settings": {
      "env": { "CLAUDE_CODE_SCROLL_SPEED": "5" },
      "attribution": { "commit": "", "pr": "" },
      "includeCoAuthoredBy": false
    }
  },
  "activeProviderId": "uuid-123",
  "appliedSettings": {
    "providerId": "uuid-123",
    "paths": ["/env/ANTHROPIC_AUTH_TOKEN", "/env/ANTHROPIC_BASE_URL", "/model"]
  }
}
```

### Provider 字段说明

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | string | UUID，唯一标识 |
| `name` | string | 显示名称 |
| `settingsConfig` | object | **覆盖层**：Provider 显式值（通用配置相同的值不落盘；激活时合成） |
| `websiteUrl` | string? | 厂商官网 |
| `category` | string? | 分类（official / cn_official / aggregator / cloud_provider / third_party / custom / omo / omo-slim） |
| `createdAt` | number? | 创建时间戳（毫秒） |
| `sortIndex` | number? | 排序索引 |
| `notes` | string? | 用户备注（空字符串存储为 null） |
| `meta` | ProviderMeta? | 元数据（不写入 settings.json） |
| `icon` | string? | 图标名称（anthropic / deepseek / openrouter 等） |
| `iconColor` | string? | 图标颜色（十六进制） |
| `inFailoverQueue` | bool | 故障转移队列标记（默认 false） |

### settingsConfig 结构

`settingsConfig` 对应 `~/.claude/settings.json` 的结构，但只保存 Provider 的显式覆盖（与通用配置相同的值自动继承）。核心字段：

| 字段 | 类型 | 说明 |
|------|------|------|
| `env` | object | 环境变量（API Key、Base URL、Model 等） |
| `model` | string | 默认模型 |
| `permissions` | { allow: [], deny: [] } | 权限配置 |
| `attribution` | { commit: "", pr: "" } | 归属信息 |
| `includeCoAuthoredBy` | bool | 是否包含 co-authored-by |
| `effortLevel` | string | 推理强度 |

**6 个必需环境变量**（在编辑面板中不可删除）：

| 变量名 | 说明 |
|--------|------|
| `ANTHROPIC_AUTH_TOKEN` | API 密钥 |
| `ANTHROPIC_BASE_URL` | API 端点 |
| `ANTHROPIC_MODEL` | 默认模型 |
| `ANTHROPIC_DEFAULT_HAIKU_MODEL` | Haiku 模型 |
| `ANTHROPIC_DEFAULT_SONNET_MODEL` | Sonnet 模型 |
| `ANTHROPIC_DEFAULT_OPUS_MODEL` | Opus 模型 |

### ProviderMeta 字段（完全兼容 cc-switch，22 个字段）

| 字段 | 类型 | 说明 |
|------|------|------|
| `commonConfigEnabled` | bool? | 是否应用通用配置（默认 true） |
| `commonConfigRemoved` | string[]? | 显式屏蔽的通用配置继承路径（JSON Pointer，如 `/env/FOO`） |
| `endpointAutoSelect` | bool? | 自动选择最佳端点 |
| `apiFormat` | string? | API 格式：anthropic / openai_chat / openai_responses / gemini_native（决定直连还是走本地代理，见「多协议与本地代理」） |
| `apiKeyField` | string? | 预设自带的标记：该预设的 Key 写在 `ANTHROPIC_API_KEY`（面板据此决定 Key 行的变量名）。后端不读它——鉴权方式按 Key 实际所在的变量决定 |
| `isFullUrl` | bool? | 地址按完整端点原样使用。面板不再设置（旧数据 / cc-switch 导入带来的沿用）；地址带 query 时后端自动按完整端点处理 |
| `providerType` | string? | 供应商类型；`codex_oauth` = ChatGPT 订阅（强制 Responses 协议 + 登录，不需要 Key） |
| `costMultiplier` | string? | 成本倍率 |
| `pricingModelSource` | string? | 计价来源（request / response） |
| `limitDailyUsd` | string? | 日限额 |
| `limitMonthlyUsd` | string? | 月限额 |
| `isPartner` | bool? | 合作商 |
| `partnerPromotionKey` | string? | 促销 key |
| `testConfig` | object? | 连接测试配置 |
| `usageScript` | object? | 用量查询脚本配置 |
| `authBinding` | object? | 认证绑定配置 |
| `promptCacheKey` | string? | Prompt Cache key |
| `codexFastMode` | bool? | ChatGPT 订阅 FAST 模式（请求带 `service_tier: "priority"`） |
| `liveConfigManaged` | bool? | 是否由管理器控制 live 配置 |
| `githubAccountId` | string? | GitHub Copilot 账号 ID |
| `customEndpoints` | object? | 自定义端点列表 |

## 激活流程

用户点击"使用"按钮激活 Provider：

```
前端 providersStore.activate(id)
  → Rust activate_provider(provider_id)
      ├── 1) 读取 providers.json（legacy 在内存中按 v2 解释；落盘迁移在应用启动时完成）
      ├── 2) effective = resolve_effective(common, provider)   // Provider 优先
      ├── 2.5) 非 anthropic 协议：向 Broker 申请本地代理路由，effective 改写为代理投影
      │        （见下方「多协议与本地代理 → 激活投影」）
      ├── 3) 读取 CLAUDE_CONFIG_DIR 下的 settings.json（不存在视为 {}）
      │      └── 坏 JSON / 非对象根节点 → 报错退出，不覆盖
      ├── 4) 备份 settings.json → settings.json.cc-box.bak
      ├── 5) 删除 appliedSettings.paths 中本次 effective 不再包含的残留键
      ├── 6) deepMerge(用户现状, effective)   // 用户独有键保留
      ├── 7) 原子写入 settings.json
      └── 8) 更新 activeProviderId + appliedSettings，保存 providers.json
```

**关键规则**：
- 优先级：`Provider 覆盖层 > 通用默认层 > 用户 settings.json 现状`
- 状态字段（`enabledPlugins` 等）不会被 Provider 快照覆盖，避免回滚 CLI 修改
- `appliedSettings` 只记录上次由 cc-box 写入的叶子路径，清理时不误删用户自己加的键
- 新启动的终端会话使用新配置；已运行终端不受影响

## 多协议与本地代理（openai_chat / openai_responses / gemini_native / ChatGPT 订阅）

**定位**：CC-Box 只管 Claude Code。Claude Code 只会说 Anthropic Messages，所以非 anthropic 协议的 Provider 由 CC-Box 的**本地代理**做协议转换——用户操作不变（填 Key 或登录 → 使用）。机制正本在本节；踩坑经验在 [docs/lessons.md](lessons.md)。

### 协议矩阵

| `meta.apiFormat` | 上游请求 | 鉴权头 | 经代理 | 模型列表 |
|---|---|---|---|---|
| `anthropic`（缺省 / 未知值回退） | `POST {base}/v1/messages` | `x-api-key` 或 `Authorization: Bearer`（按 Key 字段：`ANTHROPIC_API_KEY` → x-api-key，其余 Bearer） | 否，直连 | `GET {base}/v1/models` |
| `openai_chat` | `POST {base}/v1/chat/completions` | Bearer | 是 | `GET {base}/v1/models` |
| `openai_responses` | `POST {base}/v1/responses` | Bearer | 是 | `GET {base}/v1/models` |
| `gemini_native` | `POST {base}/v1beta/models/{model}:streamGenerateContent?alt=sse` | `x-goog-api-key` | 是 | `GET {base}/v1beta/models` |
| `providerType=codex_oauth`（强制 Responses） | `POST https://chatgpt.com/backend-api/codex/responses` | Bearer access token + `chatgpt-account-id` + `originator: codex_cli_rs` + `version: 0.177.3` | 是 | `GET …/codex/models?client_version=0.177.3` |

- 解析与地址规则的单一实现：`src-tauri/src/provider_protocol.rs`（`protocol_of` / `resolve_provider` / `generation_url` / `models_url` / `auth_headers` / `parse_model_list`）。纯函数、不做网络 IO，前后端语义一致（前端 `src/config/providerApiFormats.ts` 的 `normalizeApiFormat`）。
- 协议优先级：`providerType=codex_oauth` 强制 Responses → `meta.apiFormat` → 旧数据 `settingsConfig.api_format` → anthropic。强制是因为可编辑的 apiFormat 不能把 Messages 请求体发给只认 Responses 的上游。
- 完整 URL（地址原样使用）：`isFullUrl=true` 或地址带 query。模型列表地址从端点推导（`…/responses`、`…/chat/completions` → `…/models`），推不出报 `provider.models_url_unavailable`。其余情况 base 误粘了完整端点时自动剥离再拼接，`/v1/v1` 去重。
- 上游地址只收 http(s)，拒绝 userinfo / fragment；拼接模式（无 query）的地址拒绝 query。私网 / loopback 地址允许（Ollama、LM Studio）。
- 已知限制：不带 query 的「不透明完整端点」（路径不以已知端点结尾、又不是根地址）无法自动识别，会按根地址拼接；面板没有开关可改，只能靠 cc-switch 导入带 `isFullUrl` 的数据。

### 激活投影

- `activate_provider` 里 `protocol_of(meta, effective).needs_proxy()` 为真 → 经 Broker IPC `providerProxyActivate` 拿到 `{baseUrl, localToken}` → `project_proxy_activation` 改写 effective 的 env：
  - `ANTHROPIC_BASE_URL = http://127.0.0.1:<port>/p/<route_id>`、`ANTHROPIC_AUTH_TOKEN = <local_token>`、**删除 `ANTHROPIC_API_KEY`**（Claude Code 优先用它，留着就会把上游真实 Key 发给本地代理）
  - 然后走原有「合并用户 settings.json + 清残留」流程；`appliedSettings.paths` 记的是投影后的路径，切回 anthropic 时代理地址与令牌作为残留被清掉
- providers.json 不变：真实上游地址 / Key 只在 providers.json 与 Broker 的激活快照里；settings.json 只出现回环地址与本机能力令牌
- **是否走代理只按协议判断**，激活时不校验 Key（官方订阅登录的 anthropic Provider 没有 Key）；严格校验在 Broker 建快照时做，失败返回稳定错误码

### 路由 = 激活快照（`src-tauri/src/provider_proxy/routes.rs`）

- 每次 `providerProxyActivate` 生成新的 `route_id`（64 hex）与能力令牌（64 hex），绑定当时的不可变快照（地址 / Key / 协议 / 配置摘要）。请求按 route + 令牌找快照，**不看当前激活的是谁** → 切换 Provider、编辑但没重新激活，都不影响已在跑的终端
- 请求必须同时满足：route 存在、令牌的 SHA-256 与记录一致（常量时间比较）、`POST /p/<route>/v1/messages`；其余一律 401 / 404 / 405。请求体上限 32 MiB
- 每个 Provider 保留最近 3 个版本，第 4 次激活淘汰最旧；删除 Provider → `providerProxyRevoke` 立即撤销它的全部路由
- 运行文件 `~/.cc-box/provider_proxy_state.json`：只存端口、route、Provider ID、令牌哈希、配置摘要（`config_digest` = 与上游请求相关的 meta + effective 的 SHA-256），**不含任何明文秘密**

### 代理归属与重启恢复

- 代理（和 ChatGPT 登录管理器）只由**设备级 Broker** 持有，一台电脑一个：多窗口 / 远程端都只是经 IPC 触发，不会各起一份去抢端口和全局 Claude settings
- Broker 启动时 `provider_proxy::runtime::ensure_started()`：读运行文件 → 重绑上次端口 → 对每条路由用 providers.json 重建快照：
  - 配置摘要一致 → 路由可用（旧终端里的地址与令牌照常有效）
  - 摘要不一致（Broker 没运行时 Provider 被改过）→ 路由保留但**失效**：请求返回 400 `provider.route_stale`，提示重新激活，不会悄悄切到新配置
  - Provider 已不存在 → 路由丢弃
- 端口被别的程序占：3 秒内重试，仍失败则代理不启动并记 error，之后任何需要代理的操作会再试。**不换端口**（换端口 = Claude settings 里的地址全部失效）
- 旧版 Broker 不认识新 op：解码失败后直接断开管理连接，GUI 归类为 `provider.proxy_broker_unsupported`（提示重启 CC-Box），绝不回退成直连非 Anthropic 上游

### 请求转发与协议转换（`provider_proxy/forward.rs`、`provider_proxy/transform/`）

- 服务端路由接受 `/v1/messages` 及其**子路径与尾斜杠**（Claude Code 2.1.352 起在自定义证书/TLS 下把部分模型请求发到 `/v1/messages/` 下的子路径，2027-01-05 起扩大到所有经代理/自定义 CA 的付费订阅，官方反代指引是按 `/v1/messages` 前缀匹配）；子路径请求一律仍按 messages 端点处理，鉴权与转发逻辑不变。守卫测试 `ProxyServer_SubPathMessages_015`。踩坑：axum 0.7 的通配段 `/*rest` 不匹配空尾段，尾斜杠要单列一条路由；`Path<String>` 在带通配参数的路由下有两个捕获段，提取直接 500，route_id 要从 `Uri` 手动解析
- 一个函数 `forward(clients, snapshot, codex, body)`：按协议转请求体 → 发上游 → 把响应流转回 Anthropic SSE。错误一律按 Anthropic `{type:"error", error:{type, message}}` 返回，message 以 `[code]` 结尾；上游 Key / access token 在错误信息里被替换成 `[redacted]`，不回显上游地址
- 客户端要流式还是一次性 JSON（`forward` 的 `wants_stream`）：`stream` 写了听它的；没写看 `Accept`（含 `text/event-stream` 才算流式）；再没有按非流式。**缺省不能当流式**——Anthropic SDK 发非流式请求时请求体里没有 `stream` 字段，Claude Code 的模型验证（`/model <名字>`，`max_tokens: 1`）就是这种，回事件流会让 SDK 报 `undefined is not an object (evaluating 'uo.usage.input_tokens')`。规则与 cc-switch 一致；守卫测试 `ProxyServer_StreamOmittedFollowsAccept_014`
- 非流式请求不拒绝：上游仍按流式拿，代理把事件流聚合成一条 Messages JSON（`aggregate_message_events`：`id` / `model` / `content` / `stop_reason` / `usage`，thinking 与 tool_use 分片归位；没有内容块时补一个空文本块）；流内 `error` 事件转成 502 错误体。守卫测试 `ProxyServer_NonStreamRequest_013`、`Aggregate_*`
- 上游无视 stream 返回完整 JSON 时聚合成一次性事件流

### 「拉取模型」与模型填写（ProviderEditPanel）

- 模型框固定五行：`ANTHROPIC_MODEL` + `ANTHROPIC_DEFAULT_HAIKU_MODEL` / `SONNET` / `OPUS` / `FABLE`（Fable 是 Claude Code 后加的一档，`ANTHROPIC_DEFAULT_FABLE_MODEL`）。都是普通输入框，可自由填写；没填过的 Fable 行保存时不写进配置
- 点「拉取模型」后，拉到的模型名排序列成「可用模型（N）」直接显示在按钮下方（原来只进输入框的原生候选，用户看不到有哪些模型）。交互：**先选中一个模型框，再点列表里的模型，模型名填进那个框**（`activeModelKey` 跟随输入框的焦点，没选过时是主模型；列表高亮的是选中框当前的值）。不做下拉框——用户确认列表就够了
- 各协议返回的是一组模型名（`parse_model_list` 只取 `slug` / `id` / `model` / `name`），其余字段不用
- 窄屏（≤768px，手机或桌面拉窄的窗口）：环境变量行的标签列固定 270px 放不下，改为标签独占一行、输入框换行占满（`.env-row` 的媒体查询）；`.env-input-wrap` / `.env-input` 带 `min-width: 0`，否则 flex 子项按内容宽撑出屏幕（历史 bug：手机上面板横向滚到 571px，输入框只露一半）
- **是否按事件流桥接不看 `Content-Type`**：ChatGPT Codex 后端的流式响应是 200、无 `Content-Type`、正文 `event: response.created`（mac 真机取证）。只认 `text/event-stream` 会把它当 JSON 整体读，等流结束才报 502 `upstream.invalid_response`，Claude Code 表现为一直 `API error · Retrying`。规则与 cc-switch 一致：上游没有明确标 JSON（`application/json` / `+json`）就按事件流处理；守卫测试 `ProxyServer_SseWithoutContentType_012`
- 2xx 但既非事件流也非 JSON 时记 warn（状态、类型、开头 200 字，凭据打码）——这条失败路径原来没有日志，排查时先补的
- 上游客户端不跟随重定向。**选路（直连还是系统代理）不在这一层做**：`forward::UpstreamClients` 只是出站网关的薄包装，规则、记录文件、重建逻辑与踩坑见 [network.md](network.md)；守卫测试 `tests/net.rs`
- 转换层是三条「请求纯函数 + 推送式流状态机」：`chat.rs`、`responses.rs` + `responses_stream.rs`、`gemini.rs`；共享 `reasoning_bridge.rs`（OpenAI reasoning 项 ↔ thinking 签名信封，前缀 `ccbox-openai-reasoning-v1:`）与 `mod.rs`（SSE 行式切分、计费头剥离、effort、schema 清理）
- Responses 部分精简移植自 cc-switch v4.0.58（MIT，Copyright (c) 2025 Jason Young）：对应关系见 `third_party/cc-switch/NOTICE.md`，全文经「设置 → 关于 → 第三方许可」展示（编译期嵌入，守卫测试 `third_party_notices`）
- 转换要点：工具显式 `strict:false`；`max_tokens` 1..15 抬到 16（Responses 下限）；Codex 契约 `store:false`、`include` 含 `reasoning.encrypted_content`、`instructions` / `tools` / `parallel_tool_calls` 必填、不发 `max_output_tokens` / `temperature` / `top_p`；thinking 块的 `content_block_stop` 等 `output_item.done`；usage 的缓存命中从输入里扣出来；EOF 时悬空的 tool / thinking 块报 `upstream.stream_truncated`，不伪成功
- 未移植：托管 WebSearch / 引用桥接（第一版不做）、`tool_media`、Gemini 会话级 shadow store。Gemini 不给 tool id 时按本次响应内顺序合成 `ccbox_gemini_N`

### 探测：模型列表与测连接（`provider_proxy/probe.rs`）

- `fetch_models` / `test_connection` 是唯一实现。GUI 侧 `provider_probe` 优先请 Broker 代为执行（`providerProbe{kind: models | testConnection}`）；Broker 不在线或是旧版时，除 ChatGPT 订阅外的协议在本进程直接探测（同一份实现，ChatGPT 的 access token 只在 Broker）
- 测连接走与真实请求完全相同的 `forward`（代理协议）或直连 `POST /v1/messages`（anthropic），收到 `message_start` 即成功
- 结果 `{success, code, latencyMs}`：`code` 是稳定错误码（成功 `ok`），前端按 `providerError_<code 点换下划线>` 渲染，没有文案的错误码或旧后端的自由文本原样显示（`src/utils/provider-errors.ts`）

### 额度查询（`src-tauri/src/provider_usage.rs`）

**定位**：让用户在 Provider 卡片上直接看到「还剩多少」，不用登录厂商控制台。按 Provider 地址自动识别可查的厂商，零配置。设计稿与分期：[docs/superpowers/specs/2026-12-21-provider-balance-design.md](superpowers/specs/2026-12-21-provider-balance-design.md)。

**组织方式（单一注册表）**：
- `REGISTRY` 是识别表：每家厂商一组官方主机名（host 标签边界匹配，子域认、同注册域的其他主机名如 `xapi.deepseek.com` 不认），识别与分发共用这一份，不散落第二处
- `endpoint(vendor, base_url)` 给出该厂商的官方端点与鉴权形态——端点主机名全部写死，用户地址只决定「认不认」和站点（SiliconFlow / 智谱的国内外站、88API 的 origin）
- 每家一个自包含的解析纯函数（`parse_*_balance(&Value) -> UsageResult`），单位换算跟着它；测试样例用厂商实测响应原文
- 有套餐档位的厂商另有 `plan_endpoint(vendor, base_url)`（与余额端点分开：智谱同一个 Key 既能查按量余额也能查套餐）
- 加一家厂商：`Vendor` 加变体、`REGISTRY` 加一行、写解析函数、`query_vendor` 接上（有套餐的再加 `plan_endpoint` 一行）；前端只认统一的行结构，不改

**已支持：按量余额（推理 Key 直查）**

| 厂商 | 识别主机名 | 端点 | 要点 |
|---|---|---|---|
| DeepSeek | `api.deepseek.com` | `GET /user/balance` | 多币种钱包，另一币种有钱时空钱包行不显示 |
| StepFun | `api.stepfun.ai` `.com` | `GET /v1/accounts` | CNY；`balance` 缺失 / 非法整条拒绝 |
| SiliconFlow | `api.siliconflow.cn` `.com` | `GET /v1/user/info` | 国内站 CNY、国际站 USD；`totalBalance` 缺失 / 非法整条拒绝 |
| OpenRouter | `openrouter.ai` | `GET /api/v1/credits` | 剩余 = total_credits − total_usage，可为负 |
| Novita AI | `api.novita.ai` | `GET /v3/user/balance` | 单位 0.0001 USD |
| 小米 MiMo | `api.xiaomimimo.com` | `GET /v1/platform/balance` | 可用 = total_available − frozen_balance |
| 智谱 | `open.bigmodel.cn`、`api.z.ai` | `GET /api/biz/account/query-customer-account-report` | 鉴权是裸 `Authorization`（无 Bearer）、带 `Accept-Language: en-US,en`；无公开文档，国内站实测。**先查套餐，有套餐只显示档位、不显示这一行**（见下） |
| 88API（New API 通用） | `88api.ai` `.net` 及子域，**仅 https** | `GET {origin}/api/usage/token/` | 500000 额度 = ¥1；钱包行 + 限额 Key 行；Key 没开「允许查询用户额度」时返回指引文案 |

**套餐档位（百分比行，推理 Key 直查）**：同一个 Key 既可能是有套餐的、也可能是按量的，所以有套餐端点的厂商**先查套餐**（`plan_endpoint`）：

| 厂商 | 套餐端点 | 解析 |
|---|---|---|
| 智谱 | `GET {open.bigmodel.cn \| api.z.ai}/api/monitor/usage/quota/limit`（裸 `Authorization`、`Accept-Language: en-US,en`） | `data.limits[]` 里 `type` 为 `TOKENS_LIMIT` / `CREDIT_LIMIT` 的条目，按 `unit` 分类：3 = 5 小时、6 = 每周；`percentage` 是**已用**百分比，`nextResetTime` 毫秒 |

- `Ok(Some(行))`：有套餐 → 只显示档位。套餐 Key 的按量钱包本来就是 0，再显示一行余额是噪音
- `Ok(None)`：没有套餐 → 回落查余额。只认「`success:false` 且 `msg` 提到 coding plan 且说没有」这一种（按量 Key 实测：`当前用户不存在coding plan`）
- `Err`：其余业务错误 / 缺字段是失败，**不能当成没套餐去显示余额**
- `unit` 缺失时兜底：没有 `nextResetTime` 的先归 5 小时，其余按重置时间升序补空位。有 `unit` 时绝不能按时间排序——周期末尾每周窗口会比 5 小时窗口更早重置，两桶会标反

**ChatGPT 订阅额度（`percent` 行，经 Broker）**：`providerType = codex_oauth` 的 Provider 没有 Key，access token 只在 Broker 的登录管理器里，所以走新增的 Broker 操作 `CodexOauthUsage`（`runtime::control` 里取 token → `query_codex_quota` → `BrokerPayload::Usage`），不和其他厂商一样在本进程直连。
- 端点 `GET https://chatgpt.com/backend-api/wham/usage`，请求头与 Codex CLI 一致（`Bearer` + `User-Agent: codex-cli` + `ChatGPT-Account-Id`）
- `rate_limit.primary_window` / `secondary_window`：`limit_window_seconds` 定档位名（18000 = `five_hour`、604800 = `weekly`、2592000 = `monthly`，其余 `{n}_hour` / `{n}_day`），`used_percent` 是已用百分比。已用为 0 时不带重置时间（上游此时回的是占位时间）
- 未登录 → `unsupported`（卡片本来就显示「未登录」，不出行）；登录态失效 → 失败行；旧版 Broker 不认识这个操作、后台没在跑 → `unsupported`
- 前端对 ChatGPT 订阅的卡不做「空 Key 不查」预检

**统一入口 `query_provider_usage(providerId)`**（本进程直连厂商官方端点，不经 Broker——不需要本地代理路由；ChatGPT 订阅是唯一例外）：
1. ChatGPT 订阅 → 请 Broker 代查（上一段）
2. 凭据与地址取自 `build_activation_snapshot`（effective = 通用配置 + 覆盖层），与本地代理、测连接是同一份实现——CLI 用哪把 Key、哪个地址，这里就是同一个
3. 识别不出厂商、Key 缺失 / 地址坏 → `success:false` + `provider.usage_unsupported`（前端记住，不再查、不显示）
4. 逐家查询（`net::global()` 出站，不跟随重定向，15s 超时）→ `merge_kind_results` 合并
5. 出站只认注册表里的官方主机名：中转站地址里嵌着这些域名（路径、query、伪造后缀）一律不识别，**Key 绝不发往非官方域**

**返回结构**（serde camelCase，`kind` 区分行形态）：`UsageResult{success, items[], code?, message?}`；`items` 是 `amount{label, remaining, total, used, unit}` / `percent{label, utilization, resetsAt?, windowSeconds?}`（`label` 是档位代码，`utilization` 是**已用**百分比，`windowSeconds` 是周期总时长）/ `invalid{message}` 三种。金额字段数字与字符串都认，缺失 / NaN / 无穷 / 非法值整条拒绝——余额未知不是余额为零，不显示假余额或红色的「余额用尽」。

**合并语义**：
- 至少一类成功 → `success:true`，失败的类在原位降级为一条 `invalid` 行（其余行不跳位），顶层不带 code
- 全部失败 → `success:false`，code / message 取第一个失败的：401/403 → `provider.usage_auth_failed`；其余非 2xx / 非 JSON → `provider.usage_http_error`，文案是 `API error (HTTP <状态码>): <原因>`，原因优先取 JSON 错误体里的 `message`（顶层或 `error.message`），否则截断的原文
- 任一类瞬时传输失败（请求没完成）→ 命令 `Err`（invoke reject），前端保留上次成功值

**余额为 0 或负数不是 Key 失效**：照常返回数字，前端红字显示；只有 401/403 才算鉴权失败。

**前端**（`src/utils/provider-usage.ts`、`src/stores/providers.ts` 的 `usage`）：
- 缓存纯内存、不落盘；成功值 5 分钟内不重查；`unsupported` 本次运行内不重查
- 旧版桌面的 rpc 白名单拒绝（`command not allowed`）也按 `unsupported` 处理：新 WebUI 配旧桌面时，不能每张有 Key 的卡都显示失败行
- 空 Key（预设占位符）不发起查询、不渲染——和不支持的厂商同样「完全无感」
- keep-last-good：已有成功值时遇到瞬时失败（reject）或上游 5xx（`usage_http_error`）都保留旧值不闪失败态，并清掉时间戳让下次挂载立刻重试；**鉴权失败（`usage_auth_failed`）不保留**——Key 被吊销 / 轮换后不能一直显示旧余额，直接进失败态
- 首次就遇到瞬时失败 → 失败行且不记时间戳，网络恢复后重进面板立刻重试；首次遇到确定性失败 → 失败行记时间戳，5 分钟内不自动重查（点击可重试）
- 缓存失效：`update` / `remove` 清单条；`updateCommon` 清全部并**立刻重查**（通用配置面板是覆盖层，列表不重挂、本窗口的写又被回环抑制，不主动重查余额行会一直空白到退出再进面板）；重载配置时逐个比对 `settingsConfig`，变了的清、没变的留（进面板就会重载，不能一重载全清）
- 卡片是纯展示组件（`usage` prop + `refreshUsage` 事件），store 在 `ProviderList` 接线；查询的触发点是列表层的 `watch`，不是卡片的 `onMounted`
- 刷新单位是 Provider 整个，不做行级重试；入口是额度行尾的小刷新图标（点击图标旋转并刷新，触屏可达），额度文字本身不可点、不做 hover 变化（可选中复制）。已有缓存的点击不闪「查询中」：行保持旧值，条目翻 `refreshing` 标记让图标旋转，结束（成败都一样）即清，keep-last-good 分支显式重建字段不带残留。在途时（`loading` 或 `refreshing`）手动点击与进面板的自动查询（`ensureUsage`）都不叠加请求
- 行数最多 3 条；金额两位小数，CNY / USD 用货币符号（`¥12.34`，欠费 `-¥24.96`，负零归成 `0.00`——与 cc-switch 同规则），label 与单位相同（DeepSeek 的币种）不重复显示
- 百分比行显示**剩余**：`5 小时 剩余 77% · 14:05 重置`（重置时间换成本地时刻，不是今天就带月日）；档位代码 → `providerUsageTier_*` 文案（`five_hour` / `weekly` / `monthly` 固定，`{n}_hour` / `{n}_day` 按模板，认不出的用「额度」）。额度区宽度收缩到内容宽度（刷新图标贴着最宽一行，不吊在卡片远端）；窄屏放不下时行文字**换行**、不省略号截断（重置时间是要读的信息）
- 百分比行标红看的是「**用得比时间快**」，不是「剩得少」：`已用% − 周期已过时间% > 2` 才红（容差 2 个点防止窗口边缘来回跳色；规则取自 cc-switch 的配速判定，它把超出再分成「偏快」黄、「极快 ≥ 20」红，这里超出即红）。周期时长由后端的 `windowSeconds` 给，已过时间按 `resetsAt` 与**查询时刻**算（缓存 5 分钟内不随时间变色）。算不出进度的（没有重置时间 / 周期时长、已过重置点）永不标红。例：每周窗口只剩 8% 但时间也只剩 10 分钟 → 不红；每周才过 2 天已用 80% → 红
- 失败行 / 失效行折行显示、最多 3 行，全文另放 `title`：触屏（微信内置浏览器 / Safari）不弹 title，原因和 88API 的开通指引必须直接读得到；金额行保持单行省略
- 手机布局实测（真实组件挂临时页，320 / 375 / 1280 视口）：整页与卡片无横向溢出；额度区随内容收缩，窄屏行文字换行（不省略号），失败行仍最多 3 行截断；每多一条额度行卡片高约 19px；操作按钮按卡片既有规则换到第二行

**踩坑**：
- 凭据别直接读 Provider 的原始 `settings_config`：通用配置层给的地址 / Key 会看不到，和 CLI 实际用的不是同一个。一律走 `build_activation_snapshot`
- 面板挂载时 `loadProvidersConfig()` 还没返回、列表是空的，触发写在卡片 `onMounted` 会在首次打开时永远不查
- 88API 限额 Key 行三个字段必须齐全合法，缺一个整条拒绝——照抄 cc-switch 的 Option 透传会显示一条假成功的空行
- enum 上的 `rename_all` 只管变体名，变体里的字段要另加 `rename_all_fields`：少了它 `percent` 行的 `resetsAt` 会序列化成 `resets_at`（`amount` 的字段都是单词，一直没暴露）。协议往返测试 `GatewayProto_UsagePayload_11` 守着

**扩展路径（未做）**：Claude 官方订阅额度（读 CLI 的 OAuth 凭据查 `api.anthropic.com/api/oauth/usage`）；其余套餐档位 8 家（Kimi / MiniMax M Plan / ZenMux / Opencode Go / CommandCode / Ollama Cloud / MiMo Token Plan / OpenKodo，按智谱的做法：注册表加一行 + `plan_endpoint` + 解析函数）。需要额外凭据的（火山 AK/SK、MiniMax Admin Key、智谱团队版、阿里 / 百度 / 腾讯云签名）与 xAI / Copilot（CC-Box 没有对应登录体系）不做；脚本引擎（rquickjs）不做。

### ChatGPT 订阅（Codex）登录（`src-tauri/src/codex_oauth/`）

- 浏览器授权码 + PKCE（S256）+ 固定回调 `http://localhost:1455/auth/callback`，与官方 Codex 客户端同一流程；**不依赖 Codex CLI**，不读写 `~/.codex/`
- 单账号。管理器只在 Broker 进程里；GUI 经 IPC `codexOauthStatus` / `codexOauthStart{riskVersion}` / `codexOauthPoll{flowId}` / `codexOauthCancel{flowId}` / `codexOauthLogout`，命令同名（`codex_oauth_*`）。登录状态变化时广播 `state-changed(providers)`，各端重新拉取
- 登录区块与 cc-switch 保持同样简洁：未登录时只有一个通栏的「登录 ChatGPT」按钮，风险提示是按钮下的一行小字，**没有勾选确认**。前端仍回传 `riskVersion`，与后端 `CODEX_OAUTH_RISK_VERSION` 不一致即拒绝（`codex_oauth.risk_not_confirmed`）；提示有实质变化时两端一起递增（`src/config/codexOauth.ts` 与 Rust 常量），旧前端会被挡住
- 打开授权页：桌面端用 `openExternal`（Tauri shell 插件，与 cc-switch 同一方式）交给系统浏览器，不在 WebView 里 `window.open`；等待期间只显示状态、「取消登录」和一个「浏览器没有打开？」的兜底小链接。远程网页上操作时回调指向宿主机，不开当前浏览器，只显示授权链接与远程提示
- 授权链接的参数与 cc-switch 逐个一致（client_id、scope、回调地址、`codex_cli_simplified_flow=true` 等）；浏览器里要登录、点授权由 OpenAI 决定，没有能再省的做法。回调页文案中英各一行（浏览器语言未知）
- 后端不打开浏览器，只返回授权链接：桌面端前端 `window.open`；远程 Web UI 只展示链接并提示在**宿主机**浏览器打开（回调是宿主机的 localhost）
- 1455 被占 → `codex_oauth.callback_port_busy`，不换端口；流程 15 分钟过期；回调严格校验 state、只消费一次；用户拒绝 → `codex_oauth.denied`
- **换 token 网络不通不作废流程**：授权码只能用一次、用户已在浏览器确认过，一失败就作废等于让人白确认一遍。回调一到就把公开状态的 `flow.phase` 标成 `exchanging`（面板显示「已收到授权，正在连接 OpenAI…」，而不是继续写「请在浏览器授权」），之后遇到 `network_error` 每 3 秒重试到流程到期；上游明确拒绝（4xx）不是网络问题，立刻按 `token_exchange_failed` 收尾。取消 / 被新登录顶掉会中止重试。守卫测试 `CodexOauth_ExchangeRetriesWhileNetworkIsDown_018` / `_019`。典型触发场景是 Broker 启动时系统代理关着、之后才打开（见 [network.md](network.md)「规则 4」）
- 落盘 `~/.cc-box/codex_oauth_auth.json`（Unix 0600）：本地账号 UUID、工作区 ID、邮箱、refresh token、id token、`protection: "plain"`；**access token 只在内存**。退出登录清令牌、保留账号 UUID
- 刷新：距过期不足 60 秒刷新。**状态锁不跨网络**：并发调用方在单独的刷新锁上排队（单飞），轮到时二次检查缓存，token 已是新的就不再发请求；网络刷新期间状态锁是空闲的，取消登录 / 退出登录不被挡（代理不通时一轮刷新十几秒，以前这段时间点「取消登录」「退出登录」没反应）。刷新回来写状态前核对「发出去的刷新令牌仍是当前登录的」，对不上（期间退出或换了账号）就丢弃结果并返回 `not_logged_in`，不让在途刷新把已退出的账号写回来。只有 HTTP 401 / `invalid_grant` / `refresh_token_expired` / `refresh_token_reused` / `refresh_token_invalidated` 标 `needs_relogin`，429 / 5xx / 网络错误保留登录。守卫测试 `CodexOauth_RefreshSingleflight_012` / `CodexOauth_CancelNotBlockedBySlowRefresh_020` / `CodexOauth_LogoutDuringRefreshStaysLoggedOut_021`
- 任何令牌、授权码、PKCE verifier 都不进公开状态、IPC、事件、日志与错误详情

### 第一版不做

多账号与账号切换、额度查询与保护、Device Code 登录、DPAPI / Keychain 加密、Codex CLI 配置互操作（`~/.codex/auth.json`）、托管 WebSearch 完整桥接、任意 URL 的通用代理。

### 与用户 settings.json 的合并规则

| 类型 | 行为 |
|------|------|
| 对象 | 递归合并 |
| 数组 | 整体替换（不并集）；数组路径按整段叶子管理 |
| 标量 | 高层覆盖 |
| 用户独有键 | 保留 |
| 旧 Provider 遗留键 | 通过 `appliedSettings.paths` 差值删除 |
| 项目级/本地级 settings | 完全不碰（Claude Code 运行时自行分层优先） |

### 被剥离的字段（CC_STATE_KEYS）

| 字段 | 剥离原因 |
|------|---------|
| `enabledPlugins` | Claude Code 通过 `claude plugin enable/disable` 维护，Provider 快照不得覆盖 |
| `disabledPlugins` | 同上（防御性纳入） |
| `extraKnownMarketplaces` | 由 `claude plugin marketplace add/remove` 维护 |
| `hooks` | Claude Code 运行时 hook 配置，独立于 Provider |

剥离位置：
- `resolve_effective`：合成 effective 时剥离（Provider 与通用配置两侧）
- `update_common_config`：保存通用配置前剥离
- `import_from_cc_switch`：导入时剥离（并与 `strip_core_env` 配合，核心 env 不作为通用默认值）

## 通用配置分层合并

### 合成规则

```
effective = deepMerge(
  通用配置 - meta.commonConfigRemoved,
  Provider 覆盖层
)   // Provider 覆盖层赢
```

`deep_merge_json(target, source)`：

| 类型组合 | 行为 |
|----------|------|
| Object + Object | 递归深度合并 |
| Array / 标量 | source 整体替换 |

**示例**：

```jsonc
// 通用配置（默认层）
{ "env": { "B": "99", "C": "3" }, "attribution": { "commit": "", "pr": "" } }

// Provider 覆盖层
{ "env": { "A": "1", "B": "2" }, "model": "claude-sonnet-4-6" }

// effective（Provider 的 B 优先）
{ "env": { "A": "1", "B": "2", "C": "3" }, "model": "claude-sonnet-4-6", "attribution": { "commit": "", "pr": "" } }
```

### 合并时机

| 操作 | 行为 |
|------|------|
| 勾选"应用通用配置" | 前端在编辑器中展开 effective（不落盘） |
| 取消勾选 | 前端还原为覆盖层（不落盘，完全可逆） |
| 修改通用配置（保存） | 后端只更新 `commonConfig`；前端重激活当前 Provider |
| 编辑 Provider（保存） | 前端 `diffAgainstCommon` → 只保存覆盖层 + removed |
| 创建 Provider | 预设配置直接作为覆盖层保存（不合并通用配置） |
| 删除 Provider | 清除 activeProviderId（若删除的是当前激活的） |
| 激活 Provider | 合成 effective → 合并用户现状 |

### enabled 决策

```
通用配置生效 = commonConfig.enabled && (meta.commonConfigEnabled ?? true)
```

- 缺省统一为 `true`（迁移时显式写入），不再有前端 true / 后端 false 的歧义。
- `commonConfigRemoved` 中的路径只抑制继承，不删除 Provider 显式覆盖值。

### 迁移（schema v1 → v2）

应用启动时 `ensure_providers_schema()` 一次性执行（读命令保持纯读，
legacy 文件在内存中按 v2 解释；写命令保存时会持久化迁移结果）：

1. 备份 `providers.json.cc-box.bak`；
2. 对每个启用通用配置的 Provider：移除与 `commonConfig.settings` 相同的叶子
   （这些值本来就是旧版物化写入的，移除后由通用层补回，已物化部分 effective 不变）；
3. 显式写入 `meta.commonConfigEnabled`，补齐 `commonConfigRemoved: []`；
4. `schemaVersion = 2`，原子写入。

**升级后的预期变化**：
- 旧版中 `commonConfig` 保存之后才创建的 Provider（旧 `create_provider` 不物化），
  升级后会开始继承 common 中原本未写入它的叶子——这是分层语义的预期结果；
- Provider 显式值恰好等于 common 时会被归一化为「继承」，common 日后变化会影响该值；
- 旧版中被通用配置覆盖掉的 Provider 原值已丢失，无法恢复（发布说明需注明）。

### 通用配置修改流程

```
用户修改通用配置并保存
  → providersStore.updateCommon(settings)
    → Rust update_common_config(enabled, settings)
        ├── 1) 校验 settings 是对象
        ├── 2) strip_cc_state_fields(settings)
        ├── 3) 保存 commonConfig（不改写任何 Provider）
        └── 4) 返回
  → Store 重载配置（providers 不变，appliedSettings 可能更新）
  → Store 重新激活当前活跃 Provider
  → ProviderEditPanel 若已打开且无未保存修改 → 按新 common 重新展开；有修改 → 仅提示
```

## 一致性契约

- Rust `src-tauri/src/providers.rs` 与前端 `src/utils/provider-config.ts` 实现同一套
  resolve / diff / removed 算法；
- 共享样例：`tests/fixtures/provider-merge/cases.json`，Rust 与 Vitest 各跑一遍；
- 修改合并语义时必须同时更新两端与 fixture。

## CRUD 操作

### 创建 Provider

```
用户选择预设模板 → ProviderPresetPanel
  → providersStore.createLocalFromPreset(preset)
    → 处理 templateValues（替换占位符）
    → API createProvider(name, settingsConfig, ...)
      → Rust create_provider()
        → 生成 UUID + 时间戳
        → 追加到 providers.json
```

### 编辑 Provider

```
用户点击编辑 → ProviderEditPanel（全屏面板，非 Modal）
  编辑内容：
    - 基本信息：名称、备注
    - 环境变量：6 个必需 + 自定义变量（可折叠），双向同步 JSON
    - 配置 JSON 编辑器：展示 effective（通用默认 + 覆盖层），可编辑
    - 通用配置：勾选展开/取消还原，完全可逆；保存时自动差分成覆盖层

  保存 → providersStore.update(id, { name, settingsConfig, notes, meta })
    → API updateProvider(id, ...)
      → Rust update_provider()
        → 更新 providers.json（不触发激活）
    → 弹窗提示"保存成功，请点击激活使其生效"
```

> 编辑面板只有「保存」；激活需在 Provider 卡片点击「使用」。

### 删除 Provider

```
用户点击删除 → 自定义确认对话框
  → providersStore.remove(id)
    → API deleteProvider(id)
      → Rust delete_provider()
        → 从 providers.json 移除
        → 如果是当前激活的，清除 activeProviderId
```

### 排序

```
拖拽卡片 → useDraggable (vue-draggable-plus)
  → handle=".drag-handle", forceFallback=true
  → onUpdate → providersStore.reorder(ids)
    → API updateProviderSortOrder(ids)
      → Rust update_provider_sort_order()
        → 更新 sortIndex，保存 providers.json
```

## cc-switch 数据导入

### 导入条件

- 检测 `~/.cc-switch/cc-switch.db` 是否存在
- 仅在"从 cc-switch 导入"按钮可见时（hasCcSwitchDb = true）

### 导入流程

```
providersStore.importCcSwitch()
  → API importFromCcSwitch()
    → Rust import_from_cc_switch()
        ├── 1) 打开 SQLite 数据库
        ├── 2) SELECT providers WHERE app_type = 'claude'
        │     字段：id, name, settings_config, website_url, category,
        │           created_at, sort_index, notes, icon, icon_color,
        │           meta, in_failover_queue, is_current
        ├── 3) 解析 meta JSON（含全部 22 个字段）
        ├── 4) 识别 is_current = true 的 Provider → 激活状态
        ├── 5) 按 ID 去重，追加到现有 providers
        ├── 6) 读取 settings 表 common_config_claude → 通用配置
        ├── 7) 如果 CC-Box 无激活的 Provider，设置为 cc-switch 当前的
        └── 8) 保存 providers.json，返回导入结果
```

### 导入结果

```typescript
interface ImportResult {
  count: number                    // 导入的 Provider 数量
  importedCommonConfig: boolean    // 是否导入了通用配置
  activeProviderName: string | null // cc-switch 中当前激活的 Provider 名称
}
```

### cc-switch 数据库表结构

**providers 表**（按 `app_type = 'claude'` 过滤）：

| 列 | 类型 | 映射到 CC-Box |
|----|------|-------------|
| id | TEXT | id |
| name | TEXT | name |
| settings_config | TEXT (JSON) | settingsConfig |
| website_url | TEXT? | websiteUrl |
| category | TEXT? | category |
| created_at | INTEGER? | createdAt |
| sort_index | INTEGER? | sortIndex |
| notes | TEXT? | notes |
| icon | TEXT? | icon |
| icon_color | TEXT? | iconColor |
| meta | TEXT (JSON) | meta（含 ProviderMeta 全部 22 字段） |
| in_failover_queue | BOOLEAN | inFailoverQueue |
| is_current | BOOLEAN | 用于识别 cc-switch 当前激活的 Provider |

**settings 表**（通用配置）：

| key | 说明 |
|-----|------|
| `common_config_claude` | Claude 通用配置片段（JSON） |

## 前端组件

### 组件树

```
ProvidersSection.vue          # 主面板容器
├── ProviderList.vue          # Provider 列表（useDraggable 排序）
│   └── ProviderCard.vue      # 单个卡片（图标 + 名称 + 备注 + 额度行 + 操作按钮；非 anthropic 协议带协议标识，ChatGPT 订阅显示登录状态）。纯展示：额度经 `usage` prop 传入、刷新发事件，store 在 ProviderList 接线
├── ProviderPresetPanel.vue   # 预设选择面板（分类筛选 + 网格布局）
├── ProviderEditPanel.vue     # 全屏编辑面板
│   ├── 基本信息表单           # 名称、备注、官网
│   ├── 接口协议              # 只有一个协议下拉（ChatGPT 订阅：协议固定、显示登录区块）；不放说明文案
│   ├── 环境变量编辑器         # Key + 地址 + 模型五项（主模型 + Haiku/Sonnet/Opus/Fable 四档默认，必需）+ 自定义（折叠）；只遮后端认的 Key 变量
│   └── JSON 编辑器           # CodeMirror (vue-codemirror)
├── CommonConfigPanel.vue     # 通用配置编辑面板（z-index: 200）
│   └── JSON 编辑器           # CodeMirror
└── 确认对话框                # 删除二次确认（z-index: 300）
```

### 面板层级

| 面板 | z-index | 说明 |
|------|---------|------|
| ProvidersSection | 默认 | 主面板 |
| ProviderEditPanel | 100 | 编辑面板，覆盖主面板 |
| CommonConfigPanel | 200 | 通用配置，覆盖编辑面板 |
| 确认对话框 | 300 | fixed 定位，覆盖所有 |

### Store 状态

```typescript
// src/stores/providers.ts
{
  providers: Provider[]           // 所有 Provider 列表
  commonConfig: CommonConfig      // 通用配置 { enabled, settings }
  activeProviderId: string | null // 当前激活的 Provider ID
  isLoading: boolean              // 加载状态
  hasCcSwitchDb: boolean          // cc-switch 数据库是否存在
  presets: ProviderPreset[]       // 预设模板列表
}
```

编辑面板只把协议写进 `meta`（`apiFormat`；没设置过也没改过的不凭空写）。Key 行用哪个变量由已有配置决定：预设 / 旧数据带 `apiKeyField`、或 env 里 `ANTHROPIC_API_KEY` 已有值就用它，否则 `ANTHROPIC_AUTH_TOKEN`；面板不提供切换，保存不搬值。完整 URL 不由面板设置，后端按地址判断。ChatGPT 登录状态在独立的 `src/stores/codex-oauth.ts`（只存公开状态与本窗口发起的授权链接，不接触令牌）。

## Tauri IPC 命令

| 命令 | 参数 | 返回 | 说明 |
|------|------|------|------|
| `get_providers_config` | — | ProvidersConfig | 读取 providers.json |
| `save_providers_config` | config: ProvidersConfig | void | 保存 providers.json |
| `activate_provider` | providerId: string | void | 合成 effective → 合并用户 settings.json → 清理残留托管键 |
| `create_provider` | name, settingsConfig, ... | Provider | 创建 Provider |
| `update_provider` | id, name?, settingsConfig?, notes?, meta? | Provider | 更新 Provider |
| `delete_provider` | id: string | void | 删除 Provider |
| `update_provider_sort_order` | providerIds: string[] | void | 更新排序 |
| `update_common_config` | enabled, settings | void | 只更新通用配置默认层（不改写 Provider） |
| `open_claude_user_settings` | — | void | 桌面端在文件管理器中定位用户 settings.json（打开所在目录并选中；尊重 CLAUDE_CONFIG_DIR；远程不可调用） |
| `check_cc_switch_db_exists` | — | bool | 检测 cc-switch 数据库 |
| `import_from_cc_switch` | — | ImportResult | 从 cc-switch 导入 |
| `test_provider_connection` | providerId | TestConnectionResult{success, message, code?, latencyMs} | 按协议测连接；`code` 为稳定错误码 |
| `fetch_provider_models` | providerId | string[] | 拉上游模型列表（四协议），只返回模型 ID |
| `query_provider_usage` | providerId | UsageResult{success, items[], code?, message?} | 查额度（余额 / 令牌额度）；只读、不含凭据；`Err` 仅表示瞬时传输失败 |
| `codex_oauth_get_status` | — | CodexOAuthPublicStatus | ChatGPT 登录状态（不含令牌） |
| `codex_oauth_start` | riskVersion | CodexOauthStarted{flowId, authorizationUrl, expiresAtMs} | 启动登录，返回授权链接（不开浏览器） |
| `codex_oauth_poll` | flowId | CodexOAuthPublicStatus | 轮询登录流程 |
| `codex_oauth_cancel` | flowId | CodexOAuthPublicStatus | 取消登录流程 |
| `codex_oauth_logout` | — | CodexOAuthPublicStatus | 退出登录（写命令，广播 providers） |
| `get_third_party_notices` | — | string | 第三方许可声明（编译期嵌入） |

Broker IPC（`BrokerOp`）新增：`providerProxyActivate{providerId}`（返回 `providerProxyRoute{baseUrl, localToken}`）、`providerProxyRevoke{providerId}`、`providerProbe{providerId, kind}`、`codexOauthStatus` / `codexOauthStart` / `codexOauthPoll` / `codexOauthCancel` / `codexOauthLogout` / `codexOauthUsage`（ChatGPT 订阅额度，返回 `payload = {kind:"usage", result}`）；管理响应新增可选 `payload` 字段（旧 GUI 忽略）。

## 预设配置

预设定义在 `src/config/providerPresets.ts`（**生成物，勿手改**），由 `scripts/sync-provider-presets.mts` 从 cc-switch 上游生成，当前 149 个条目（面板可见 148 个，另有 1 个自定义入口）。

> **如何更新预设及图标（一句话）**：从 https://github.com/farion1231/cc-switch 下载 main 分支 zip，然后 `npm run sync:presets -- --zip <zip路径>`（自动生成预设 + 复制图标，转换策略见 `scripts/lib/transform-presets.ts`）。

### 同步策略（2026-10 用户决策）

- **全量同步**上游 `src/config/claudeProviderPresets.ts`（仅排除 `hidden` 条目）
- **剥离全部推广跟踪码**：URL 查询参数黑名单（track_id/aff/utm_*/ic/from/code/source/ac/rc 等）+ 路径推广段（/invite/XX、/i/XX）
- **不引入** cc-switch 赞助体系（isPartner/partnerPromotionKey/primePartner）与预设族折叠（family/planKey/regionKey/theme/nameKey）
- CC-Box 自有 `Custom Provider` 恒在尾部；排序按分类（official→cn_official→cloud_provider→aggregator→third_party→local）+ 组内名称

### 面板的分类与「常用」（手写，不进生成物）

都在 `src/config/providerCategories.ts`，改常用名单或分类修正只动这个文件，不用重新同步预设：

- **「常用」**：`FEATURED_PRESETS` 数组即内容和顺序，面板里排在分类最前且默认选中；增删直接改数组。名单里的名称必须和预设一致，`tests/config/providerPresets.test.ts` 守卫（上游改名 / 下架会红，不让条目悄悄消失）。
- **分类修正**：`CATEGORY_OVERRIDES` 在运行时改类，覆盖上游归错的条目（国际厂商的官方接口被上游归到国内 / 第三方）；`filterPresetsByCategory` 返回的预设带修正后的 `category`，面板与测试都按它判断。
- 不做搜索框、不折叠预设族（用户确认：148 个条目靠「常用」+ 分类已经够找）。
- 图标从上游 `src/icons/extracted/` 三级匹配（精确 stem → 归一化 → 唯一前缀）复制到 `src/assets/icons/providers/` 并重命名为 icon 名；上游无资产的（34 个小众中转/本机工具）前端回退字母头像
- 生成物 + `providerPresets.meta.json`（条目数/缺失清单）由守卫测试 `tests/config/providerPresets.guard.test.ts` 锚定

### 分类

| 分类 | 厂商示例 |
|------|---------|
| `official` | Claude Official |
| `cn_official` | DeepSeek、智谱 GLM、Kimi、MiniMax、火山（豆包）、腾讯 Token Plan、QwenCloud、百度千帆、Longcat、BaiLing |
| `aggregator` | OpenRouter、SiliconFlow、ModelScope、DMXAPI、PPIO 等 |
| `cloud_provider` | AWS Bedrock、SambaNova、Fireworks、DigitalOcean、Microsoft Foundry |
| `third_party` | GitHub Copilot、Codex、xAI (Grok)、Gemini Native、PackyCode |
| `local` | Ollama、LM Studio、llama.cpp、vLLM（本机推理，无 Key） |

### 模板变量（templateValues）

部分预设包含模板变量（如 AWS Bedrock 需填 AWS_REGION、AWS_ACCESS_KEY_ID），创建时占位符自动替换。

### cc-switch 导入兼容性（2026-10 验证结论）

`import_from_cc_switch` 对 cc-switch 最新版**兼容无需更新**：providers 表 schema（含 `app_type` 多应用列与 `is_current`）、Provider 结构完全一致；ProviderMeta 新增字段均为 codex/opencode/Claude Desktop 专属，claude 条目不出现，serde 忽略未知字段无影响；CC-Box 只读其 db 永不写回，无数据破坏风险。

## 关键文件

| 文件 | 职责 |
|------|------|
| `src/types/provider.ts` | TypeScript 类型定义 |
| `src/config/providerPresets.ts` | 预设模板（**生成物**，sync:presets 产出） |
| `src/config/providerCategories.ts` | 「常用」名单、分类修正、分类筛选（手写，从生成物迁出） |
| `scripts/sync-provider-presets.mts` | 预设+图标同步脚本（--zip/--dir/--file） |
| `scripts/lib/transform-presets.ts` | 转换纯函数（剥离策略，可单测） |
| `src/assets/icons/providers/` | 厂商图标资产（同步脚本复制，74 个） |
| `src/api/provider.ts` | Tauri invoke 封装 |
| `src/stores/providers.ts` | Pinia Store（状态 + 操作） |
| `src-tauri/src/providers.rs` | Rust 后端（存储 + 合并 + 导入 + 激活投影 + 探测出口） |
| `src-tauri/src/provider_protocol.rs` | 协议解析 / 地址 / 鉴权 / 模型列表解析（纯函数，单一实现） |
| `src-tauri/src/provider_proxy/` | 本地代理：`routes`（激活快照与路由）、`forward`（转发）、`server`（loopback 服务）、`probe`（模型列表 / 测连接）、`runtime`（Broker 单例 + IPC 操作）、`transform/`（协议转换） |
| `src-tauri/src/codex_oauth/` | ChatGPT 订阅登录：`browser`（授权 / 回调）、`token`（换 / 刷新 / 失效判定）、`store`（落盘） |
| `src/utils/provider-errors.ts` | 稳定错误码解析与 i18n 映射 |
| `src-tauri/src/provider_usage.rs` | 额度查询：识别表 + 各厂商解析 + 统一入口与合并（见「额度查询」） |
| `src/utils/provider-usage.ts` | 额度缓存 → 卡片显示行的纯函数（货币符号、标红、行数上限） |
| `src/stores/codex-oauth.ts` | ChatGPT 登录状态 Store（轮询节奏；不接触令牌） |
| `third_party/cc-switch/` | cc-switch 的 MIT 许可与来源说明 |
| `src/components/settings/sections/ProvidersSection.vue` | 主面板 |
| `src/components/settings/providers/ProviderList.vue` | 列表（useDraggable） |
| `src/components/settings/providers/ProviderCard.vue` | 卡片组件 |
| `src/components/settings/providers/ProviderIcon.vue` | 图标（资产渲染 + 字母回退） |
| `src/components/settings/providers/ProviderEditPanel.vue` | 编辑面板 |
| `src/components/settings/providers/ProviderPresetPanel.vue` | 预设选择 |
| `src/components/settings/providers/CommonConfigPanel.vue` | 通用配置编辑 |
