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

# 自动模式分类器请求费用

> 解决 Claude Code 自动模式通知提示此会话不符合条件的问题：它的含义、为什么出现，以及该怎么做。

在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下，分类器会在 shell 命令和网络请求等操作运行之前对其进行检查。在[已启用服务器端检查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)的情况下，服务器会将其中大部分检查作为会话自身模型请求的一部分来执行。

此通知表示服务器的检查未能作用于您的会话，因此 Claude Code 改为自行发起分类器请求：

```text theme={null}
We're changing auto mode to no longer charge for classifier requests in Claude Code. However, this session isn't eligible.
```

自动模式会继续正常工作，这些请求会像之前一样计入您账户的 token 用量，除非 [API 已停止接受这些请求](#stop-approval-prompts-behind-a-gateway)。

最常见的原因是 Claude Code 与 API 之间存在 LLM 网关或代理；当 Claude Code 能够识别出该网关或代理时，通知中会指明其名称。按 **Enter** 继续。如果原因是网关，请参阅[使会话符合条件](#make-the-session-eligible)，以避免该通知在新会话中出现。

## 响应通知

当您在 Claude Code 提示符处看到该通知时，Claude Code 会暂停其即将检查的操作，直到您回答：

* **按 Enter 继续**：被暂停的操作以及会话的其余部分将使用 Claude Code 自身的分类器请求，并像以前一样按 token 用量计费，除非 [API 已停止接受这些请求](#stop-approval-prompts-behind-a-gateway)。该通知在此会话中不会再次出现。如果通知中指明了网关，确认后该通知在此计算机上 24 小时内不会再次出现。
* **按 Esc 或 Ctrl+C 取消**：被暂停的操作不会运行，当前轮次停止，会话仍处于自动模式。通知会在下一个检查的操作之前再次出现。
* **停止使用自动模式**：在您回答后，使用 `Shift+Tab` 切换权限模式。

当通知无法等待回答时（例如在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中），会话将继续以自动模式运行。在 v2.1.337 或更高版本中，如果 [API 已停止接受 Claude Code 自身的分类器请求](#stop-approval-prompts-behind-a-gateway)，Claude Code 可能会拒绝自动模式本应检查的操作。

使用 `-p` 时，请在 stderr 中查找通知的文本。在 `stream-json` 输出中，该通知是一条 `system` 警告消息，Agent SDK 应用程序可以从消息流中读取该消息。在您确认指明了网关的通知后，Claude Code 可以在这台计算机上的 24 小时内跳过该通知的文本。

## 在网关后停止批准提示

当服务器端检查无法到达您的会话，并且 API 已停止接受 Claude Code 的回退分类器请求时，自动模式本应检查的大多数操作都需要您批准，否则会被拒绝。在终端中，您会看到 `Auto mode can't check actions in this session, so this one needs your approval`。在 v2.1.337 或更高版本中，VS Code 面板和 Desktop 的 Code 标签页也会进行询问。

在 v2.1.337 或更高版本中，Claude Code 在 `-p` 运行、后台会话、[agent teammates 的分割窗格](https://code.claude.com/docs/zh-CN/agent-teams.md#choose-a-display-mode)、Desktop Routine 以及默认情况下的 Agent SDK 中会直接拒绝操作，而不是询问。如果 `autoMode.soft_deny` 或 `autoMode.hard_deny` 规则来自托管设置或 `--settings` 标志，它也会直接拒绝而不是询问。

在 v2.1.337 或更高版本中，请按照以下步骤停止这些提示或拒绝：

1. 让您的网关放行服务器的检查，如[使会话符合条件](#make-the-session-eligible)中所述。
2. 如果您设置了 `CLAUDE_CODE_AUTO_MODE_SERVER=0`，请将其移除；如果您的网关不需要 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1`，也请将其移除。这两个变量中的任何一个都可能关闭服务器的检查，而 `0` 并不能停止这些提示或拒绝。
3. 重新启动 Claude Code。仅执行 `/clear` 是不够的。

在分类器收费通知处按 **Enter** 并不能停止这些提示。如果 Claude Code 提议将您切换到接受编辑模式，请注意该模式没有安全检查。

## 使会话符合条件

如果网关导致自动模式的服务器端检查无法到达您的会话，而您并不负责运行该网关，请将以下要求发送给您公司的管理员或网关提供商。在[上游接受网关所收到的格式](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#format-mismatch-with-the-upstream)的情况下，Claude Code 要求网关原封不动地传递请求和响应，如[网关兼容性指南](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#feature-pass-through)所述：

* **请求**：为了让检查通过，网关需原封不动地转发 `anthropic-beta` 请求头和 `safeguards` 正文字段，因为[两者是成对传递的](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#beta-header-and-body-field-pairs)。在 [Amazon Bedrock InvokeModel 格式](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#api-formats)上，网关转发 `anthropic_beta` 正文字段来代替该请求头。
* **响应**：网关返回响应和流式事件时，不得删除字段或重写工具使用 ID。为了让检查结果通过，网关需保留 `safeguard_results` 字段。

一旦您的网关做到这一点，如果您设置了 [`CLAUDE_CODE_AUTO_MODE_SERVER=0`](https://code.claude.com/docs/zh-CN/env-vars)，请将其移除。之后新会话将重新使用服务器的检查。`CLAUDE_CODE_AUTO_MODE_SERVER` 是一个临时设置，可能会在后续版本中移除。

在 [2027 年 2 月 16 日](#when-the-fallback-ends)之前，如果您设置了 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1` 且未设置 `CLAUDE_CODE_AUTO_MODE_SERVER`，则会关闭服务器的检查，[禁用预发布功能](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#disable-pre-release-capabilities)中所述的情况除外。

### Claude Code 自身的分类器请求何时结束

自 2027 年 2 月 16 日 18:00 UTC 起，如果您设置了 `CLAUDE_CODE_AUTO_MODE_SERVER=0`，Claude Code v2.1.345 或更高版本将不再发送其自身的分类器请求，无论使用哪个提供商。在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)之外，自该日期起 Claude Code 还会忽略该 `0`，并请求服务器检查每个需要检查的操作。若要使大多数操作免于这些检查，请使用[手动模式或接受编辑模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)。

在 Anthropic API 上（无论是直接访问还是通过 `ANTHROPIC_BASE_URL`），自 2027 年 2 月 16 日起，即使您设置了 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1`，服务器的检查也会保持开启。在网关之后，无论 `CLAUDE_CODE_AUTO_MODE_SERVER` 设置为何值，[批准提示](#stop-approval-prompts-behind-a-gateway)或拒绝都可能已经取代 Claude Code 自身的分类器请求。

#### 保留自动模式的检查

若要保留自动模式的检查，请在 2027 年 2 月 16 日之前按以下步骤操作：

1. 按照[各安装方式对应的步骤](https://code.claude.com/docs/zh-CN/errors.md#claude-code-does-not-support-this-model)，将您运行的每个 Claude Code 更新到 v2.1.345 或更高版本。自该日期起，在较早的版本上，您可能会看到权限提示、拒绝或[请求错误](https://code.claude.com/docs/zh-CN/errors.md#auto-mode-needs-a-newer-version-of-claude-code)。
2. 按照[停止批准提示或拒绝的步骤](#stop-approval-prompts-behind-a-gateway)操作。
3. 若要确认服务器是否会检查某个设置环境，请按照[调试自动模式检查](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#debug-auto-mode-checks)中所述，在 v2.1.345 或更高版本上进行测试。该部分还介绍了需要 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1` 的网关。

#### 没有服务器检查的会话

自 2027 年 2 月 16 日起，在以下这类会话中，自动模式原本会检查的操作需要由您批准，或者[由 Claude Code 拒绝](#stop-approval-prompts-behind-a-gateway)：

* 使用非 Claude 模型的会话，Anthropic [不提供支持](https://code.claude.com/docs/zh-CN/llm-gateway)
* 位于未转发[检查所需内容](#make-the-session-eligible)的网关之后的会话
* 位于[尚未提供这些检查的区域](#why-the-notice-appears)中的会话

自动模式会检查的操作包括会更改内容的 shell 命令。只读操作以及您工作目录中的大多数文件编辑仍会在不询问的情况下运行，[受保护路径](https://code.claude.com/docs/zh-CN/permission-modes.md#protected-paths)除外。

在没有服务器检查的会话中，当[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)使用自动模式的检查时，您会看到相同的批准提示或拒绝。若要避免这些情况，您可以[切换权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)。对于 `-p` 和 Agent SDK 运行，您可以将 [`dontAsk` 模式](https://code.claude.com/docs/zh-CN/permission-modes#allow-only-pre-approved-tools-with-dontask-mode)与允许规则结合使用。

## 为什么会出现通知

使用 Pro、Max、Ultra 或 Team 计划时，永远不会看到该通知。要了解哪些会话会向服务器请求分类器检查，请参阅[服务器端分类器审查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)。如果您看到该通知，请检查以下常见原因：

* **路径中存在 LLM 网关或代理**：一个会剥离或重写请求头、丢弃它不识别的请求字段或编辑响应的网关。服务器随后永远不会收到检查请求，或 Claude Code 永远不会收到结果。当您的配置或响应识别网关时，通知会将其命名。
* **服务器端检查尚未到达您的平台、区域或凭证**：平台或区域是否执行检查取决于该平台的推出情况。如果您看到通知且路径中没有网关或代理，并且它持续出现，这是可能的原因。要确认，请联系支持或您公司的管理员，或使用 `/feedback` 报告。

要检查处于自动模式的会话，请在 Claude Code 提示符处运行 `/status`：其 **Auto mode server** 行在服务器的检查决定会话的操作时显示为 `Enabled`，在会话回退后显示为 `Disabled`。

当网关截断响应或将结果重写为 Claude Code 无法读取的形式时，您会收到没有判决的拒绝，而不是此通知；请参阅[服务器端分类器审查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)。

## 在使用数据中查找分类器请求

如果您使用 API 密钥、[云账户](https://code.claude.com/docs/zh-CN/third-party-integrations.md)或 Enterprise `/login` 登录等凭据，那么在 v2.1.326 及更高版本中，您的 `/usage` 和 OpenTelemetry 总计会包含 Claude Code 自身的分类器请求：

* **在终端的 [`/usage`](https://code.claude.com/docs/zh-CN/costs#track-your-costs) 对话框中**：在 `Usage by model` 标签下找到[分类器的模型](https://code.claude.com/docs/zh-CN/permission-modes.md#default-classifier-model)，默认为 Claude Sonnet 5。该行包含该模型的任何其他用量。
* **在[成本](https://code.claude.com/docs/zh-CN/monitoring-usage.md#cost-counter)和 [token](https://code.claude.com/docs/zh-CN/monitoring-usage.md#token-counter) 指标中**：在 `query_source` 属性中筛选 `"auxiliary"`，并按 `model` 属性分组。结果包含分类器模型的任何其他 `"auxiliary"` 用量。
* **在 [`api_request` 事件](https://code.claude.com/docs/zh-CN/monitoring-usage#api-request-event)中**：在 `query_source` 属性中筛选 `"auto_mode"` 以查看单个请求。结果可能包含其他自动模式检查。需要 Claude Code v2.1.349 或更高版本。

您在[会话记录](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)中找不到这些单个请求。

## 相关资源

* [自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)：什么是自动模式以及它默认阻止的内容
* [服务器端分类器审查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)：哪些会话要求服务器检查操作，以及每个会话所需的 Claude Code 版本
* [网关兼容性指南](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#feature-pass-through)：当网关删除请求头或正文字段时会出现什么问题
* [The server returned no safety verdict](https://code.claude.com/docs/zh-CN/errors.md#the-server-returned-no-safety-verdict)：当服务器对操作没有给出判决时您看到的拒绝
* [有效管理成本](https://code.claude.com/docs/zh-CN/costs.md)：跟踪令牌使用情况并降低 Claude Code 成本
