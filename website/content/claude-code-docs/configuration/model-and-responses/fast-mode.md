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

# 使用快速模式加快响应速度

> 通过使用 `/fast` 切换快速模式，在 Claude Code 中获得更快的 Opus 和 Fable 响应。

> [!NOTE]
>
> Claude Fable 5.2 和 Claude Opus 5.5 的快速模式现已可用，Claude Opus 5 的快速模式目前为[研究预览版](#research-preview)。

快速模式是受支持模型的高速配置，使模型速度提高最多 2.5 倍，但每个 token 的成本更高。当您需要速度进行交互式工作（如快速迭代或实时调试）时，使用 `/fast` 将其打开，当成本比延迟更重要时，将其关闭。

在 Anthropic API 上，快速模式在 Fable 5.2、Opus 5.5 和 Opus 5 上受支持。它尚未对 [Opus 5.6](#opus-5-6-and-fast-mode) 全面开放。在订阅套餐上，快速模式仅从使用额度（usage credits）中扣费。请参阅[要求](#requirements)和[定价](#understand-the-cost-tradeoff)。

> [!WARNING]
>
> Opus 4.8 的快速模式已于 2026 年 10 月 30 日弃用，并于 2026 年 11 月 30 日移除。如果您仍在使用 Opus 4.8 且开启了快速模式，API 将拒绝您的请求。请切换到 Opus 5.5，或在会话中关闭快速模式：
>
> * **保留快速模式**：运行 [`/model claude-opus-5-5`](https://code.claude.com/docs/zh-CN/model-config#setting-your-model) 切换到 Opus 5.5，这需要 Claude Code v2.1.280 或更高版本。如果新会话仍以 Opus 4.8 启动，请参阅[新会话启动时使用的模型与您选择的不同](https://code.claude.com/docs/zh-CN/model-config.md#a-new-session-starts-on-a-different-model-than-you-picked)。
> * **以标准速度继续使用 Opus 4.8**：运行 [`/fast off`](https://code.claude.com/docs/zh-CN/commands#all-commands)

## 切换快速模式

在 Google Cloud 上，`/fast` 和 `fastMode` 设置的工作方式有所不同，因此请改为参阅 [Agent Platform](#use-fast-mode-on-agent-platform) 或 [Claude Models on Google Cloud (Anthropic managed)](#use-fast-mode-on-claude-models-on-google-cloud-anthropic-managed) 对应的章节。

可以通过以下任一方式切换快速模式：

* 运行 `/fast`，按 Space 切换开启或关闭，然后按 Enter 确认
* 在 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)中，使用 **Toggle fast mode** 命令
* 在支持快速模式的模型上，在[用户设置文件](https://code.claude.com/docs/zh-CN/settings.md)中设置 `"fastMode": true`。在 Fable 5.2 上，仅设置此项不会生效，直到您在使用 Fable 5.2 时运行 `/fast`。

默认情况下，在 Anthropic API 上，在受支持的模型上于交互式会话中开启的快速模式会跨会话保留。在 Fable 5.2 上，仅当您[在使用 Fable 5.2 时开启](#switch-models-while-fast-mode-is-on)快速模式，它才会保留。您可以将快速模式配置为每个会话重置。有关详细信息，请参阅[要求按会话选择启用](#require-per-session-opt-in)。

要在[云端会话](#use-fast-mode-in-cloud-sessions)之外的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下使用 `/fast`，请在启动会话时于其 [`--settings`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 值中包含快速模式。如果您随后切换快速模式，更改仅影响该会话。

以下示例在快速模式下使用 Opus 5.5 运行一个提示词：

```bash theme={null}
claude -p "Summarize this project" --model claude-opus-5-5 --settings '{"fastMode": true}'
```

为获得最佳成本效益，请在会话开始时启用快速模式，而不是在对话中途切换。有关详细信息，请参阅[了解成本权衡](#understand-the-cost-tradeoff)。

使用 `/fast` 启用快速模式时：

* 在 Anthropic API 上，如果您使用的是大多数不支持快速模式的模型，Claude Code 默认会将您切换到 Opus 5.5
* 您将看到一条确认消息："Fast mode ON"
* 快速模式处于活动状态时，提示词旁边会出现一个小的 `↯` 图标

当您再次使用 `/fast` 禁用快速模式时，您仍将使用当前模型。要切换到其他模型，请使用 `/model`。

### 在 Claude 工作时切换快速模式

您可以在 Claude 工作时使用 `/fast` 关闭或开启快速模式：

* **关闭**：正在运行的轮次以及任何正在运行的[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)或[进程内队友](https://code.claude.com/docs/zh-CN/agent-teams.md#choose-a-display-mode)会从其下一个发送给模型的请求开始使用标准速度。在 v2.1.354 之前，正在运行的轮次及其子代理可能会以快速模式完成。
* **开启**：如果正在运行的轮次以标准速度开始，快速模式会从您的下一轮次开始生效。
* **重新开启**：当您在以快速模式开始的轮次中重新开启快速模式时，该轮次会从其下一个请求开始恢复快速模式。

如果开启快速模式时 Claude Code 还会[切换您的模型](#toggle-fast-mode)，它会从正在运行的轮次中的下一个请求开始使用新模型。

### 在快速模式开启时切换模型

快速模式会跟随您的模型切换：

* **切换离开**：当您切换到大多数不受支持的模型（例如 Opus 4.7）时，快速模式会关闭。
* **切换回来**：如果快速模式已关闭，当您保存的偏好为开启时，它会在受支持的 Opus 模型上再次开启。如果使用[按会话选择启用](#require-per-session-opt-in)，请改为运行 `/fast`。
* **在 Anthropic API 上切换到 Opus 4.8**：快速模式开启时，请求会失败。快速模式会在切换后保持开启，或者在您保存的偏好为开启且未设置[按会话选择启用](#require-per-session-opt-in)时再次开启。要以标准速度使用 Opus 4.8，请运行 `/fast off`。
* **切换到 Fable 5.2**：除非您在使用 Fable 5.2 时开启了快速模式，否则快速模式会关闭。要开启快速模式，请在 Fable 5.2 上运行 `/fast`。除非您设置了[按会话选择启用](#require-per-session-opt-in)，否则在 Anthropic API 上此选择会跨会话保留，直到您关闭快速模式或在其他模型上开启快速模式。

### Opus 5.6 与快速模式

在 Anthropic API 上（包括订阅套餐），Opus 5.6 尚未正式全面提供快速模式。开启快速模式后，Claude Code 会尽可能使用 Opus 5.5：

* **新会话**：终端、VS Code 和 Agent SDK 会话会以快速模式定价在 Opus 5.5 上启动，直到您选择 Opus 5.6。当您账户的[默认模型](https://code.claude.com/docs/zh-CN/model-config.md#default-model-setting)或您保存的 `opus` 别名会让您在 Opus 5.6 上启动时，此规则适用。
* **如果您选择 Opus 5.6**：即使 `/fast` 显示 **ON**，它也会以标准速度运行。要返回快速模式，请运行 `/model claude-opus-5-5`。
* **[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)**：这些会话不会切换到 Opus 5.5，因此 Opus 5.6 以标准速度运行。

在出现[被标记的请求](https://code.claude.com/docs/zh-CN/model-config.md#automatic-model-fallback)之后，Claude Code 可能会将您的会话从 Opus 5.6 移至支持快速模式的模型，例如 Opus 5。如果快速模式已开启，之后的轮次可能会按快速模式定价计费。

### 在云端会话中使用快速模式

当您的账户可以使用快速模式时，快速模式可在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中使用，无论会话是在 Anthropic 托管的基础设施上运行，还是在 Anthropic API 上的[自托管运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments)上运行。需要会话环境中的 Claude Code 为 v2.1.271 或更高版本。

在会话中输入 `/fast on` 以开启快速模式。它仅对该会话保持开启，不会保存为您的默认设置。[要求](#requirements)同样适用于云端会话。

在 [claude.ai/code](https://claude.ai/code) 的浏览器中，您还可以从消息框上的模型菜单开启和关闭快速模式。当您的套餐包含快速模式且所选模型支持快速模式时，菜单会显示该开关。

## 了解成本权衡

快速模式的每 token 定价高于标准速度。以下是 Anthropic 的费率：

| 模型 | 输入 (MTok) | 输出 (MTok) |
| - | - | - |
| Fable 5.2 | \$16 | \$80 |
| Opus 5.6（在 [Google Cloud 上的 Claude 模型（Anthropic 托管）](#use-fast-mode-on-claude-models-on-google-cloud-anthropic-managed)上） | \$8 | \$40 |
| Opus 5.5 | \$8 | \$40 |
| Opus 5 | \$10 | \$50 |

快速模式定价在整个 1M token 上下文窗口中是固定的。有关要比较的标准费率，请参阅 [Claude 定价参考](https://platform.claude.com/docs/zh-CN/about-claude/pricing)。

> [!NOTE]
>
> 在对话中首次启用快速模式时，截至当时的对话会按快速模式定价作为[缓存写入](https://platform.claude.com/docs/zh-CN/about-claude/pricing#prompt-caching)计费。在对话开始时启用，此项费用最低。由于快速模式和标准速度使用[各自独立的缓存](https://code.claude.com/docs/zh-CN/prompt-caching.md#turning-on-fast-mode)，之后的每次切换都会再次对部分或全部对话计费。

### 查看快速模式支出出现的位置

您看到快速模式支出的位置取决于您如何登录，因此首先运行 [`/status`](https://code.claude.com/docs/zh-CN/commands#all-commands) 来检查。如果它显示 `Login method` 行（例如 `Claude Max account`），则您使用 Claude 订阅登录。如果它显示 `API key` 行，则您的请求计费到 Claude Console 组织。

* **Pro、Max 和 Ultra**：您从使用额度中支付快速模式费用。转到 claude.ai 上的 [**Settings > Usage**](https://claude.ai/settings/usage)，其中 **Usage credits** 部分显示您本月在使用额度中花费了多少。该数字包括快速模式，但不单独列出。
* **Team 和 Enterprise**：您的组织从其使用额度中支付您的快速模式使用费用。要查看您自己的使用额度支出，运行 [`/usage`](https://code.claude.com/docs/zh-CN/costs#check-your-usage-credits-spend)。有关您的组织在哪里看到该支出，请参阅 [Claude for Teams 和 Enterprise](https://code.claude.com/docs/zh-CN/costs.md#claude-for-teams-and-enterprise)。
* **Claude Console**：您的组织会将快速模式费用与其余 API 用量一并支付。在 Console [Usage](https://platform.claude.com/usage) 和 [Cost](https://platform.claude.com/cost) 页面上，在 **Group by** 菜单中选择 **Speed** 以将快速模式与标准速度使用分开。只有当选定的日期范围包括快速模式使用时，您才会看到该选项。

## 决定何时使用快速模式

快速模式最适合响应延迟比成本更重要的交互式工作：

* 快速迭代代码更改
* 实时调试会话
* 时间敏感的工作，有紧迫的截止日期

标准模式更适合：

* 速度不那么重要的长期自主任务
* 批处理或 CI/CD 管道
* 成本敏感的工作负载

### 快速模式与努力级别

快速模式和努力级别都会影响响应速度，但方式不同：

| 设置 | 效果 |
| - | - |
| **快速模式** | 相同的模型质量，更低的延迟，更高的成本 |
| **较低的努力级别** | 更少的思考时间，更快的响应，在复杂任务上可能质量较低 |

您可以结合两者：在直接任务上使用快速模式和较低的[努力级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)以获得最大速度。

## 要求

快速模式需要以下所有条件：

* **受支持的提供商**：快速模式可通过 Anthropic 控制台 API、使用使用额度的 Claude 订阅套餐以及 Google Cloud 获得。有关 Google Cloud 上的条件，请参阅 [Agent Platform](#use-fast-mode-on-agent-platform) 或 [Claude Models on Google Cloud (Anthropic managed)](#use-fast-mode-on-claude-models-on-google-cloud-anthropic-managed)。

  快速模式在 Amazon Bedrock、Microsoft Foundry 或 Claude Platform on AWS 上不可用，在这些平台上 `/fast` 会显示"Fast mode is not available on this provider"。控制台组织还必须[配置快速模式访问权限](#enable-fast-mode-for-your-organization)，才能在 Opus 5 上使用快速模式。
* **为订阅套餐启用使用额度**：在 Pro、Max、Ultra、Team 或 Enterprise 套餐上，您的账户必须[启用使用额度](https://code.claude.com/docs/zh-CN/costs.md#add-usage-credits-to-your-subscription)，这允许在您的套餐包含的使用量之外进行计费。在启用之前，`/fast` 显示"Fast mode requires usage credits"。要启用它们，请按照适用于您套餐的步骤操作：
  * 在 Pro、Max 和 Ultra 上，在 claude.ai 上的[**Settings > Usage**](https://claude.ai/settings/usage)的**Usage credits**部分中启用它们，或运行 `/usage-credits` 来打开该页面。
  * 在 Team 和 Enterprise 上，具有计费访问权限的成员在[**Organization settings > Usage**](https://claude.ai/admin-settings/usage)处为组织启用它们，没有访问权限的成员运行 `/usage-credits` 向组织的管理员发送请求。

> [!NOTE]
>
> 快速模式使用直接计入使用额度，即使您的计划上还有剩余使用量。

* **付费控制台组织**：Claude 控制台账户不使用使用额度，您的组织按令牌为快速模式付费，与其余 API 使用量一起。在控制台的免费 Evaluation 计划上，`/fast` 显示"Fast mode unavailable during evaluation. Please purchase credits."。要清除它，在您的[控制台计费设置](https://platform.claude.com/settings/billing)中购买额度。

  Fable 5.2 或 Opus 5.5 上的快速模式还取决于您的组织的[使用层级](https://platform.claude.com/docs/en/api/rate-limits)。
* **Team 和 Enterprise 的 Owner 启用**：快速模式默认对 Team 和 Enterprise 组织禁用。Owner 必须明确[启用快速模式](#enable-fast-mode-for-your-organization)，用户才能访问它。

> [!NOTE]
>
> 四个组织设置可以阻止使用 `/fast` 启用快速模式：
>
> * **快速模式未启用**：如果您的组织尚未启用快速模式，使用 `/fast` 启用快速模式会显示"Fast mode has been disabled by your organization."。
> * **快速模式被托管设置关闭**：如果您的组织部署[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)，设置 [`fastMode: false`](https://code.claude.com/docs/zh-CN/settings-reference#fastmode)，使用 `/fast` 启用快速模式会显示相同的"Fast mode has been disabled by your organization"消息。
> * **需要每个会话选择加入**：托管设置设置 [`fastModePerSessionOptIn: true`](#require-per-session-opt-in) 在除交互式终端会话外的任何地方都拒绝 `/fast on`，显示相同的消息。
> * **快速模式模型不允许**：如果您的组织的 [`availableModels`](https://code.claude.com/docs/zh-CN/model-config#restrict-model-selection) 允许列表排除了 `/fast` 要切换到的模型，启用它会被拒绝，显示"is not in your organization's allowed models"。在已在支持快速模式的允许模型上运行的会话中，`/fast` 改为在您当前的模型上启用快速模式，而不是切换模型。

### 为您的组织启用快速模式

您启用快速模式的位置取决于您的组织使用的产品：

* **控制台**（API 客户）：管理员在 [**Capabilities > Claude Code**](https://platform.claude.com/settings/claude-code) 中启用它
* **Claude AI**（Team 和 Enterprise）：Owner 在[**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code)中启用它

使用 Claude Opus 5 的控制台组织还需要配置访问权限，如 [Claude API 上的快速模式](https://platform.claude.com/docs/en/build-with-claude/fast-mode)中所述。在您的组织获得该访问权限之前，Opus 5 上的快速模式请求会触发[快速模式速率限制](#handle-rate-limits)，并回退到标准速度。

另一个完全禁用快速模式的选项是设置 `CLAUDE_CODE_DISABLE_FAST_MODE=1`。请参阅[环境变量](https://code.claude.com/docs/zh-CN/env-vars.md)。

### 在 Agent Platform 上使用快速模式

在 [Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 上，您可以为 Opus 5.6 和 Fable 5.2 启用快速模式。Fable 5.2 需要 Claude Code v2.1.322 或更高版本，Opus 5.6 需要 v2.1.354 或更高版本。在 [Claude Desktop](https://code.claude.com/docs/zh-CN/desktop.md) 的 Code 标签页中，Opus 5.6 在此提供商上以标准速度运行。

要使用快速模式，请在 global [区域](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#region-configuration)或 US 或 EU 多区域中运行 Opus 5.6 或 Fable 5.2。在其他区域中，`/fast` 会显示 `Fast mode needs Vertex region global, us or eu`，而非交互式会话以标准速度运行。

请在启动 Claude Code 之前在 shell 中设置区域，例如将两个模型都设置为 `global`：

```bash theme={null}
export VERTEX_REGION_CLAUDE_5_6_OPUS=global
export VERTEX_REGION_CLAUDE_FABLE_5_2=global
```

然后启用快速模式：

* **在交互式会话中**：在每个会话中运行 `/fast`。在终端中，请先在 `/model` 中选择 Opus 5.6 或 Fable 5.2。如果当前使用的是 Agent Platform 上不支持快速模式的模型，`/fast` 会将您切换到这两个模型之一。
* **在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中**：将 Opus 5.6 或 Fable 5.2 作为 [`--model`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 传入，并在 [`--settings`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 中传入快速模式，例如：

  ```bash theme={null}
  claude -p "Summarize this project" --model claude-fable-5-2 --settings '{"fastMode": true}'
  ```

在 Agent Platform 上，用户、项目、本地或托管设置中的 `"fastMode": true` 不起作用。

如果 Agent Platform 拒绝快速模式，Claude Code 会回退到标准速度。此时交互式会话会显示以下终端消息之一：

* `Using standard speed on <model> · fast mode wasn't available`：运行 `/fast on` 以再次尝试快速模式
* `Fast mode paused: your cloud provider refused a fast request · trying again in 30m`：Agent Platform 对快速模式请求返回了 403 或 404 错误。要更早重试，请运行 `/fast on`。需要 Claude Code v2.1.323 或更高版本。

### 在 Claude Models on Google Cloud (Anthropic managed) 上使用快速模式

在 [Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-models-on-google-cloud-anthropic-managed.md) 上，您可以为 Opus 5.5 及更高版本以及 Fable 5.2 启用快速模式。需要 Claude Code v2.1.352 或更高版本。对于 Opus 5.6，请使用 v2.1.354 或更高版本。有关费率，请参阅[快速模式定价](https://platform.claude.com/docs/en/about-claude/pricing#fast-mode-pricing)。在此提供商上，快速模式在 [Claude Desktop](https://code.claude.com/docs/zh-CN/desktop.md) 的 Code 标签页中不可用。

您可以通过以下方式启用快速模式：

* **在交互式会话中**：在每个会话中运行 `/fast`。它会将您从此提供商上不支持快速模式的模型切换到 Opus 5.5。
* **在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中**：将 Opus 5.5 或更高版本，或 Fable 5.2，作为 [`--model`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 传入，并在 [`--settings`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 中传入快速模式，例如：

  ```bash theme={null}
  claude -p "Summarize this project" --model claude-opus-5-5 --settings '{"fastMode": true}'
  ```

在此提供商上，当 `"fastMode": true` 保存在您的用户、项目、本地或托管设置中时，Claude Code 会忽略它。

如果您看到以下终端消息之一（第一条消息中包含您的模型名称），则说明您的会话已回退到标准速度：

* `Using standard speed on Opus 5.5 · fast mode wasn't available`：运行 `/fast on` 以再次尝试快速模式
* `Fast mode paused: your cloud provider refused a fast request · trying again in 30m`：快速模式请求因 403 或 404 错误而失败。要更早重试，请运行 `/fast on`。

### 在代理和 LLM 网关后面使用快速模式

在 Anthropic API 上提供快速模式之前，Claude Code 会通过直接请求 `api.anthropic.com` 来检查您的组织的快速模式可用性。该检查不遵循 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/llm-gateway-connect#set-the-base-url-and-credential)，因此在通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)路由 Claude 流量并阻止直接出站到 `api.anthropic.com` 的网络上，即使推理请求有效，检查也会失败。

该检查确实使用配置的 [HTTP 代理](https://code.claude.com/docs/zh-CN/network-config.md#proxy-configuration)，因此网络阻止仅在 `api.anthropic.com` 即使通过代理也无法到达的地方才会导致检查失败。如果您的组织已启用快速模式，而 `/fast` 显示的结果与之不符，请在以下情况中查找它显示的消息。

#### Fast mode unavailable due to network connectivity issues

可用性检查失败（例如因为您的网络阻止了 `api.anthropic.com`），请求以标准速度运行。过去成功的检查会从其缓存结果继续工作，因此被阻止的检查主要影响新安装。

要恢复快速模式，请在允许列表中允许直接出站到 `api.anthropic.com`，或设置 `CLAUDE_CODE_SKIP_FAST_MODE_NETWORK_ERRORS=1`，它会将失败的检查视为可用，并仍然遵守"disabled by your organization"响应。

#### Fast mode is currently unavailable

在网关后面时，请检查是否存在以下配置，在这些配置中 Claude Code 不会发送可用性检查，且没有缓存之前的成功检查：

* 您将 `ANTHROPIC_BASE_URL` 指向您的网关，并将 [`ANTHROPIC_API_KEY`](https://code.claude.com/docs/zh-CN/llm-gateway-connect#set-the-base-url-and-credential) 设置为网关颁发的、不符合 Anthropic API 密钥格式的密钥。
* 您设置了 [`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`](https://code.claude.com/docs/zh-CN/env-vars)，因此 Claude Code 会跳过该检查。

要在上述任一配置中恢复快速模式，请设置 `CLAUDE_CODE_SKIP_FAST_MODE_NETWORK_ERRORS=1`。

#### Fast mode has been disabled by your organization

在网关后面时，即使您的组织已启用快速模式，在以下任一配置中您也可能看到此消息：

* 您仅使用 [`ANTHROPIC_AUTH_TOKEN`](https://code.claude.com/docs/zh-CN/llm-gateway-connect#set-the-base-url-and-credential) 进行身份验证，没有 claude.ai 登录、没有 API 密钥，也没有缓存的成功检查。此时 Claude Code 会将快速模式视为由您的组织禁用，而不发送请求。
* 代理拦截了检查并用自己的页面进行回答，例如返回 HTTP 200 阻止页面的 TLS 检查代理。Claude Code 会将该页面读取为表明您的组织已禁用快速模式的响应。

在这两种情况下，请设置 `CLAUDE_CODE_SKIP_FAST_MODE_ORG_CHECK=1`（它会完全跳过检查），而不是 `CLAUDE_CODE_SKIP_FAST_MODE_NETWORK_ERRORS`（它不适用于其中任何一种情况）。

> [!NOTE]
>
> `CLAUDE_CODE_SKIP_FAST_MODE_ORG_CHECK` 和 `CLAUDE_CODE_SKIP_FAST_MODE_NETWORK_ERRORS` 变量仅更改客户端的可用性检查。如果 API 因您的组织已禁用快速模式而拒绝快速模式请求，Claude Code 会以标准速度重试该请求并关闭快速模式。随后 `/fast` 会报告您的组织已禁用快速模式。

### 要求每个会话选择加入

在 Anthropic API 上，默认情况下，用户在交互式会话中启用的快速模式会在支持的模型上跨会话保持。在 Fable 5.2 上，仅当用户[在使用 Fable 5.2 时启用了快速模式](#switch-models-while-fast-mode-is-on)时，它才会保持。

要让每个会话都以快速模式关闭的状态开始，请在任何[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中将 `fastModePerSessionOptIn` 设置为 `true`。之后，用户需要在每个会话中使用 `/fast` 启用它。[Team](https://claude.com/pricing?utm_source=claude_code\&utm_medium=docs\&utm_content=fast_mode_teams#team-&-enterprise) 或 [Enterprise](https://anthropic.com/contact-sales?utm_source=claude_code\&utm_medium=docs\&utm_content=fast_mode_enterprise) 套餐上的 Owner 可以通过[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)在组织范围内部署它。

```json theme={null}
{
  "fastModePerSessionOptIn": true
}
```

这对于在用户运行多个并发会话的组织中控制成本很有用。用户的快速模式偏好仍然被保存，因此删除此设置会恢复默认的持久行为。

当托管设置设置该键时，`/fast on` 仅在交互式终端会话中有效。在其他任何地方，包括[非交互式模式](https://code.claude.com/docs/zh-CN/headless.md)、[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)和[云会话](#use-fast-mode-in-cloud-sessions)，它会被拒绝，显示您的组织已禁用快速模式的消息。

## 处理速率限制

快速模式与标准速度有单独的速率限制；对于 Console 组织，Claude Platform 的[速率限制](https://platform.claude.com/docs/en/api/rate-limits)页面对此进行了说明。当您达到快速模式速率限制时：

1. 快速模式自动回退到标准速度
2. `↯` 图标变灰以指示冷却
3. 您继续以标准速度和定价工作
4. 冷却过期时，快速模式自动重新启用

要手动禁用快速模式而不是等待冷却，请再次运行 `/fast`。

如果您在会话中途用完使用额度，Claude Code 会在标准速度和定价下重试每个被拒绝的快速模式请求，因此您可以继续工作，没有冷却。您看到拒绝的方式取决于会话类型：

* 在交互式会话中，Claude Code 显示"Fast mode disabled · Out of usage credits"通知，并关闭快速模式。您保存的快速模式偏好设置不会改变；运行 `/fast` 以重新打开快速模式。
* 在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中使用 `--output-format stream-json` 时，以及通过 Agent SDK 时，Claude Code 会在消息流上以子类型为 `notification` 的 `system` 消息发出相同的文本。在您用完使用额度期间，该消息每个轮次出现一次。快速模式保持打开。

## 研究预览

Claude Opus 5 的快速模式是一个研究预览功能。这意味着：

* 该功能可能会根据反馈而改变
* 可用性和定价可能会改变
* 底层 API 配置可能会演变

通过 Anthropic 支持渠道报告问题或反馈。

## 另请参阅

* [模型配置](https://code.claude.com/docs/zh-CN/model-config.md)：切换模型并调整努力级别
* [有效管理成本](https://code.claude.com/docs/zh-CN/costs.md)：跟踪令牌使用情况并降低成本
* [状态行配置](https://code.claude.com/docs/zh-CN/statusline.md)：显示模型和上下文信息
