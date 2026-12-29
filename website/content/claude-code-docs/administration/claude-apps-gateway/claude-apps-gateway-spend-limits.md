---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://code.claude.com/docs/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://code.claude.com/docs/llms.txt
> Use this file to discover all available pages before exploring further.

# Claude apps gateway 支出限额

> 按日、周或月限制每位开发者通过 Claude apps gateway 的支出。使用 Admin API 设置限额；网关会实时执行这些限额。

支出限制限定了每个开发者在给定的一天、一周或一个月内通过您的 [Claude 应用网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 可以花费的金额。当开发者超过其上限时，网关会对其后续请求返回 `429`，直到管理员提高上限，或者在上限高于 \$0 的情况下直到上限重置。使用支出限制可以为每个开发者、每个组或整个组织在所有人共享的凭据上设置一个上限。

默认情况下，Claude apps gateway 通过一个共享的上游凭据转发所有推理请求，因此您的提供商账单会将所有费用归属于该凭据，而不是归属于各个开发者。在 Amazon Bedrock 上，[按开发者的 AWS 成本归属](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#per-developer-aws-cost-attribution)可以改变这一点。

## 设置上限

要为支出设置上限，请将 [`admin:`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin) 块添加到 `gateway.yaml` 并重启网关。随后，网关会在 `/v1/organizations/spend_limits` 提供管理 API，并对推理请求实时执行上限。要创建或更新上限，请向该端点发送包含 `{scope, amount, period}` 的 `POST` 请求。

此请求为每个开发者设置了一个组织范围的默认值，每月 \$500：

```bash theme={null}
curl -sS https://claude-gateway.internal.example.com/v1/organizations/spend_limits \
  -H "x-api-key: $GATEWAY_ADMIN_WRITE_KEY" \
  -H "Content-Type: application/json" \
  -d '{"scope": {"type": "organization"}, "amount": "50000", "period": "monthly"}'
```

此请求在 `contractors` 组的每个成员上分层了一个更严格的每天 \$100 的上限：

```bash theme={null}
curl -sS https://claude-gateway.internal.example.com/v1/organizations/spend_limits \
  -H "x-api-key: $GATEWAY_ADMIN_WRITE_KEY" \
  -H "Content-Type: application/json" \
  -d '{"scope": {"type": "rbac_group", "rbac_group_id": "contractors"}, "amount": "10000", "period": "daily"}'
```

请求体接受以下字段：

| 字段 | 值 | 描述 |
| - | - | - |
| `scope.type` | `user`, `rbac_group`, `organization` | `user` 通过其 OpenID Connect (OIDC) `sub`（你的身份提供商分配的稳定用户 ID）针对一个开发者；将其作为 `scope.user_id` 传递。`rbac_group` 通过名称针对一个 [IdP 组](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#managed)；将其作为 `scope.rbac_group_id` 传递。`organization` 是组织范围的默认值。网关接受所有三个；Anthropic 的公共 `POST` 目前仅限用户。 |
| `amount` | USD 美分的整数字符串，或 `null` | `null` 是无限制的。`"0"` 是零上限，它阻止每个请求。 |
| `period` | `daily`, `weekly`, `monthly` | 一个作用域可以为每个时期保持一个上限，每个都独立执行：如果开发者超过其中任何一个，他们就会被阻止。 |

组或组织上限是每个席位的默认值，由每位成员继承。要为整个组设置一个统一的月度预算，请[设置共享预算](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#pooled-budget-order)。共享预算要求每个网关副本均为 v2.1.316 或更高版本。

对于每个周期，开发者的有效上限按以下顺序确定：

1. 针对单个用户的覆盖
2. 其所属各组上限中最严格的一个；如果您设置了 [`admin.group_limit_mode: max`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin)，则为最宽松的一个
3. 组织默认值
4. 无限制

### 向 admin API 进行身份验证

发送以下之一：

* 一个 `x-api-key` 标头，匹配 [`admin.write_keys`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin) 中的一个密钥以获得完全访问权限，或 `admin.read_keys` 以获得仅 `GET` 访问权限。每个密钥都有一个 `id`，在审计日志中显示为 `admin-key:<id>`，因此为 Terraform、CI 和每个自动化提供自己的密钥。
* 一个网关承载令牌，其 `groups` 声明包括 [`admin.admin_groups`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin) 中的一个。这是完全访问权限，审计为 `oidc:<sub>`，因此对人类管理员更好。

## 执行如何工作

当开发者超出任一上限时，其 `/v1/messages` 请求会失败，并返回：

* **状态**：`429`
* **错误类型**：`billing_error`
* **标头**：`x-should-retry: false`

上限在 00:00 UTC 重置。每周上限在周一重置，每月上限在每月第一天重置。

对于高于 `"0"` 的上限，消息会给出该上限重置的 UTC 日期。如果您设置了 [`admin.blocked_message`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin)，网关会将其附加在后面，如下例所示：

```text theme={null}
spend limit reached · resets Dec 1 · request an increase at https://go.example.com/claude-limits
```

对于 `"0"` 上限，由于重置不会解除该上限，消息中不包含日期。当开发者同时超过多个上限时，消息描述最后重置的上限。响应还包含一个 `retry-after` 标头，其中包含直到该上限期间结束的剩余秒数。

在网关服务器上的 v2.1.319 之前，消息会指明期间和重置时间，例如 `spend limit reached (daily; resets 2026-08-08 00:00 UTC)`。在 v2.1.225 之前，消息是 `spend limit reached`，没有期间、重置时间或 `retry-after` 标头。

### 请求如何定价

每次响应之后，用量计量器会读取 token 计数，并将费用累加到每日、每周和每月计数器中。这些金额是以美元计的估算值；如需计费，请以您的提供商的用量报告为准进行核对。

计量器按以下顺序为每个请求选择费率：

1. 为提供请求的上游匹配的 [`pricing.overrides`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#pricing) 行。需要 v2.1.227 或更高版本。
2. 上游模型 ID 的列表价格，即网关发送给提供商的字符串，当 Claude Code 成本表识别它时。该表接受 Anthropic、Amazon Bedrock、Google Cloud 的 Agent Platform 和 Microsoft Foundry ID 形式。
3. 你映射到该上游 ID 的 [`models[].id`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#models) 的列表价格，对于不包含模型名称的上游字符串，例如 Amazon Bedrock 应用推理配置文件 ARN 或 Microsoft Foundry 部署名称。需要 v2.1.218 或更高版本。
4. 未知模型层级 \$5/\$25 每百万输入/输出令牌，因此计量器无法识别的 ID 永远不会免费。网关在启动时和运行时每个 ID 一次警告何时使用此层级。

无论应用哪种费率，计量器然后将金额乘以 [`pricing.multiplier`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#pricing)，默认为 `1`。需要运行 Claude Code v2.1.227 或更高版本的网关服务器。

当流式响应在没有上游最终 token 计数的情况下结束时，计量器会按约每个 token 四个字符估算输出。

#### 长提示词费率

[Claude Haiku 5.5](https://platform.claude.com/docs/en/models/haiku-5-5/overview) 的列表价格对[超过 token 阈值的提示词采用更高费率](https://code.claude.com/docs/zh-CN/model-config.md#haiku-5-5-context-window-and-pricing)。当 Haiku 5.5 处理提示词超过该阈值的请求时，运行 Claude Code v2.1.293 或更高版本的网关服务器会按该费率为整个请求定价。计量器将输入 token、缓存读取和缓存写入计入该阈值。

如果您的某个 `pricing.overrides` 行与请求匹配，则无论提示词长度如何，都适用该行的费率，除非该行设置了 [`long_prompt`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#pricing)。

### Postgres 可用性

网关的支出检查以两秒超时时间查询 Postgres。当存储不可达或超时时，您可以选择如何处理请求：

* **失败放行（默认）**：请求继续执行，网关记录警告日志，响应中省略 `anthropic-ratelimit-unified-*` 标头
* **失败拒绝**：设置 [`enforcement.fail_closed_on_error: true`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#enforcement)，以返回 `429 billing_error`，消息为 `spend limit unavailable`，不含周期、重置时间或 `retry-after` 标头

失败打开仅在你的负载均衡器或编排器仍然将流量路由到网关时有帮助。有关 `store.readiness_grace_seconds` 的信息，请参阅 [中断行为](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#outage-behavior)，它使副本在短暂中断期间通过其就绪检查。

### Claude Code 中的使用警告

Claude Code 在开发者接近其上限时向其发出警告：一旦利用率超过 75% 时警告一次，超过其消耗最多的上限的 95% 时再次警告。当网关阻止请求时，Claude Code 按原样显示网关的 `429` 消息，包括您的 `admin.blocked_message`。它还会在 `/usage` 中显示该上限，并将其传递给开发者的[状态栏](https://code.claude.com/docs/zh-CN/statusline.md#spend-limit-fields)脚本。

每种显示都需要开发者机器和网关服务器上具备最低 Claude Code 版本：

| 开发者看到的内容 | 开发者的机器 | 网关服务器 |
| :- | :- | :- |
| 75% 和 95% 时的用量警告 | v2.1.225 或更高版本 | v2.1.225 或更高版本 |
| `/usage` 中的 **Spend limit** 栏，显示其上限已使用的百分比和重置时间，以及状态栏输入中的 `rate_limits.spend_limit` 对象 | v2.1.251 或更高版本 | v2.1.225 或更高版本 |
| **Spend limit** 栏中以美元表示的估计支出和上限，例如"\$271.40 / \$500.00 spent this month"，以及状态栏输入中的相同金额和上限期间 | v2.1.284 或更高版本 | v2.1.284 或更高版本 |
| 在带有 [`admin:`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin) 块的网关上，当没有上限适用于开发者时，`/usage` 中 **Spend (UTC)** 下显示的估计支出，例如"\$13.06 today · \$80.76 this week · \$272.06 this month" | v2.1.319 或更高版本 | v2.1.319 或更高版本 |

警告和百分比来自 `anthropic-ratelimit-unified-*` 标头，网关会将其添加到有上限的开发者的每个成功 `/v1/messages` 响应中。开发者看到的支出是网关自身的[估算值](#how-requests-are-priced)，与网关执行上限时所用的数字相同。

Claude Code 通过向网关发送单独的请求来读取美元金额，即使您在开发者机器上设置了 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`，它也会发送该请求。在 v2.1.295 之前，设置该变量时 Claude Code 会跳过该请求，`/usage` 和状态栏仅显示百分比和重置日期，不显示美元金额。

## Admin API 参考

下表列出了 Claude apps 网关提供的管理员端点：

| 方法和路径 | 描述 |
| - | - |
| `GET /v1/organizations/spend_limits` | 列出配置的上限，可选地过滤到 `organization`、`rbac_group` 或 `user` 的一个 `scope_type`。查询：`?limit=&after_id=&before_id=&scope_type=`。 |
| `POST /v1/organizations/spend_limits` | 为 `{scope, period}` 创建或更新上限。 |
| `GET /v1/organizations/spend_limits/{id}` | 通过其 `spl_` 前缀 ID 获取一个上限。 |
| `DELETE /v1/organizations/spend_limits/{id}` | 删除一个上限。返回 `{type: "spend_limit_deleted", id}`。 |
| `GET /v1/organizations/spend_limits/effective` | 每个主体每个时期的解析后上限和至今支出。 |
| `GET /v1/organizations/spend_limits/audit` | 管理员变更跟踪，最新优先。查询：`?limit=&after_id=`。 |
| `GET /v1/organizations/analytics/cost` | 成本报告：从必需的 `starting_at` 时间戳起最长 31 天范围内的支出，以 USD 美分计。要按每个开发者或每个组各输出一行，请将 `group_by[]` 设置为 `actor` 或 `rbac_group_id`。属于多个组的开发者会计入每个组的行。查询：`?starting_at=&ending_at=&time_bucket_width=&group_by[]=&actor_ids[]=&rbac_group_ids[]=&order_by=&order=&limit=&page=`。需要网关 v2.1.317 或更高版本。 |

约定与 Anthropic 的 [Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 保持一致：

* 上限金额为 USD 美分的整数字符串；`POST` 拒绝任何其他 `currency`，返回 `400`
* `{type: "error", error: {type, message}, request_id}` 错误信封
* 管理员响应上的 `request-id` 响应标头，成功或错误均有；错误正文也将其作为 `request_id` 携带

每个变更在同一事务中向 `admin_audit` 写入前/后行，归属于 `admin-key:<id>` 或 `oidc:<sub>`。

网关不提供 Anthropic 的 `spend_limit_increase_requests` 端点。

### `/effective`

`GET /v1/organizations/spend_limits/effective` 返回 Anthropic 的 `SpendSummary` 模式：每行是一个主体的一个时期，具有解析后的上限、期间至今的支出和一个 `actor` 对象。网关特定的差异：

* `user_id` 是 OIDC `sub`。
* `actor.name` 和 `actor.email_address` 是 `null`，直到主体通过网关的第一个推理请求。网关没有用户目录；它从每个用户自己的会话 JWT 记录最后看到的值。
* 每一行还带有一个 `groups` 数组，即最近一次为该主体记录的 IdP 组。
* 没有 `user_ids[]` 过滤器，它列出有记录支出的主体，因为网关无法枚举所有组织成员。

`/effective` 端点接受以下查询参数：

| 查询参数 | 描述 |
| - | - |
| `user_ids[]` | 可重复。按 OIDC `sub` 过滤到特定主体。 |
| `period[]` | 可重复。过滤到 `daily`、`weekly` 或 `monthly` 行。 |
| `sort` | `spend_desc` 首先列出最高支出者。需要恰好一个 `period[]`。 |
| `q` | 对 OIDC `sub`、最近一次记录的电子邮件和最近一次记录的显示名称的不区分大小写的子字符串过滤。 |
| `limit` / `page` | 页面大小（1–1000，默认 20）和前一个响应的 `next_page` 中的不透明游标。 |

> [!WARNING]
>
> `q=`、`user_ids[]=`、`page=` 以及成本报告的 `actor_ids[]=` 通过 GET 查询字符串传递，因此任何前置代理或负载均衡器都会在其访问日志中捕获它们。如果您的 PII 日志策略很严格，请在那里清理这些参数。`page=` 令牌以 base64url 形式包含最后一行的标识值。

### `/audit`

`/audit` 端点返回支出限额的变更记录：谁更改了哪个上限，并附有变更前/变更后快照，按从新到旧排序。

### 分页

要从这些端点获取下一页，请传入该端点所接受的游标：

* **`/spend_limits`**：将 `spl_…` ID 作为 `after_id` 或 `before_id` 参数传入。结果按创建顺序排列。
* **`/effective`**：将上一个响应的 `next_page` 令牌作为 `page` 参数传入
* **`/audit`**：将上一页最后一个事件的数字 `id` 作为 `after_id` 参数传入

`limit` 参数用于设置页面大小，范围为 1 到 1000。`/audit` 的默认值为 100，其他两个端点的默认值为 20。

## 按组记录支出

要查看每个团队或项目的支出，请选择一个您的 IdP 会为其成员发送的组，并在这些成员的 Claude Code 设置中设定该组。之后，网关会将该组与其请求的 token 数和费用一起记录下来。上限、共享预算和路由保持不变。

开始之前，请将每个网关副本升级到 Claude Code v2.1.327 或更高版本。开发者的机器也需要 v2.1.327 或更高版本。

**1. 在网关上设置 billing\_group\_tag**

在 `gateway.yaml` 的 [`admin:`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin) 块中，将 `billing_group_tag` 键设置为一个简短标签（例如 `team`），然后重新部署。该标签仅在 Claude Code 与网关之间使用。

```yaml gateway.yaml theme={null}
admin:
  billing_group_tag: team
```

如果这是 `gateway.yaml` 中的第一个 `admin:` 块，重新部署时还会启用[支出跟踪](#how-enforcement-works)，开发者可以在 [`/usage`](#usage-warnings-in-claude-code) 中看到自己的支出。

**2. 让开发者重新登录**

让开发者运行 `/login` 以应用此更改，或等待最长 [`session.ttl_hours`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#session) 让其登录状态自动续期。

**3. 在 Claude Code 中设定组**

在任意[设置级别](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)中，将 [`attributionProject`](https://code.claude.com/docs/zh-CN/settings-reference#usage-through-a-claude-apps-gateway) 键设置为该组。拼写须与您的 IdP 发送的完全一致，包括大小写。如果 Microsoft Entra ID 发送的是组的 [Object ID](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#configure-microsoft-entra-id)，请设置该组的 Object ID。

以下仓库设置文件指定了 `payments` 组，并在开发者[信任该文件夹](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)后生效：

```json .claude/settings.json theme={null}
{
  "attributionProject": "payments"
}
```

**4. 汇总每个组的费用**

在网关的[审计日志](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#logs)中，找到每个计入支出的请求对应的 `spend.metered` 事件：

```json theme={null}
{"ts":"2026-11-12T12:42:56.799Z","evt":"spend.metered","request_id":"d4be8cb3-143f-430c-9898-bbe6c7129127","sub":"robin-0001","billing_group":"payments","model":"claude-opus-4-7","input_tokens":100000,"output_tokens":20000,"cache_read_input_tokens":0,"cache_creation_input_tokens":0,"cents":100}
```

按每个 `billing_group` 值累加 `cents` 字段，即网关以美分为单位的费用[估算值](#how-requests-are-priced)。请将这些事件保留在您的日志管道中，因为网关不会存储它们。

要从网关设定组，请在网关[策略](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#managed)中下发 `attributionProject` 键。如果您为此创建一个策略，它可能会取代开发者的[当前策略](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#apply-every-matching-policy)或[端点托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)。

要将 Claude Desktop 的 Code 标签页计入某个组的总额，请先满足[在 Code 标签页中应用 `code` 设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#apply-code-settings-in-the-code-tab)中的条件。然后将设置（例如 `attributionProject`）放在网关策略的 `code` 键下。在同一次编辑中，[将每个 `cli` 块重命名为 `code`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#choose-cli-or-code)，以便网关能够启动。来自 Cowork、Chat 和其他 Code 标签页会话的支出可能不会计入总额。

### 修复组总额中缺失的支出

如果某位开发者的支出未计入其组的总额，请找到其没有 `billing_group` 字段的 `spend.metered` 事件，并检查这些事件中是否有 `billing_group_ignored` 字段：

* **`billing_group_ignored: true`**：您的 IdP 未发送请求中指定的组。将开发者的 `attributionProject` 值与 [admin API](#authenticate-to-the-admin-api) 的 [`/effective`](#%2Feffective) 端点为其返回的 `groups` 数组进行比较。

  对于所属组超过 200 个的开发者，Microsoft Entra ID 会省略组信息。请让 Entra [发送更少的组](https://learn.microsoft.com/en-us/security/zero-trust/develop/configure-tokens-group-claims-app-roles#group-overages)，并[保留您的设置中指定的组](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#request-headers-too-large-after-sign-in)。
* **没有 `billing_group_ignored` 字段**：检查开发者是否已设置 `attributionProject`、是否运行 v2.1.327 或更高版本，以及是否信任该仓库的文件夹。如果他们在您设置 `billing_group_tag` 之前登录，请让他们运行 `/login`。如果开发者使用 Claude Desktop 的 Code 标签页，请检查[在 Code 标签页中应用 `code` 设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#apply-code-settings-in-the-code-tab)中的条件。

请忽略来自 Claude Code 用量限制检查（例如启动时）的事件。该事件没有组，且最多显示一个输出 token。

## 数据生命周期

Claude apps 网关保留以下与支出相关的表，并通过每小时一次的清理任务执行保留期限：

| 表 | 内容 | 保留 |
| - | - | - |
| `spend` | 按主体期间至今的计数器（美分） | [`admin.spend_retention_months`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin)，默认 13 |
| `spend_limits` | 已配置的上限和共享预算 | 直到通过 API 删除 |
| `admin_audit` | 变更跟踪 | [`admin.audit_retention_days`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin)，默认 365 |
| `principal_emails` | 最近一次为每个主体记录的电子邮件、显示名称和 IdP 组。包含 PII。 | [`admin.identity_retention_days`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin) 自上次活动以来，默认 90 |
| `principal_groups` | 从网关 v2.1.317 起，每个主体令牌中的 IdP 组，按 UTC 日记录。包含 PII。 | 自该行所属日期起 [`admin.identity_retention_days`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin)，默认 90 |
| `pooled_spend` | 从网关 v2.1.316 起，每个组针对其共享预算的每月支出，以美分为单位。 | [`admin.spend_retention_months`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin)，默认 13 |

当开发者离职时，请通过 `DELETE /v1/organizations/spend_limits/{id}` 删除所有针对该用户的上限；其支出和身份记录将按照本节所列的保留期限自动过期。

## 相关

* [`admin` 和 `enforcement` 配置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin)：启用 admin API 和调整保留
* [部署指南](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#postgres)：Postgres 模式和备份指导
