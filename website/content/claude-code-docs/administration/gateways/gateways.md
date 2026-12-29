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

# 通过网关运行 Claude Code

> 通过自托管网关路由 Claude Code，实现集中式凭证管理、使用情况跟踪和成本控制。涵盖架构、Anthropic 的 Claude 应用网关以及使用其他网关产品。

网关是您的组织在 Claude Code 和模型提供商之间运行的代理。开发人员向网关进行身份验证，而不是持有提供商凭据，因此身份验证、使用情况跟踪、预算和审计日志都在您控制的一个地方进行。

Claude Code 在 `claude` 二进制文件中包含一个自托管网关，即 [Claude 应用网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)。如果您的组织已经运行了 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)，Claude Code 也可以与之配合使用。

## 网关的工作原理

Claude Code 将每个模型请求发送到网关。网关对开发人员进行身份验证，应用您配置的访问和预算规则，并使用组织的凭据将请求转发给您的提供商。

提供商可以是 Anthropic 的 API 或 [云提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)，例如 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry。使用 Claude 应用网关或另一个公开单个 Anthropic 格式端点的网关，更改提供商不需要触及开发人员的机器。

![显示 Claude Code 通过网关路由的图表。在开发人员机器区域中，Claude Code CLI 和 VS Code 扩展使用每个开发人员的凭证向网关地址发送请求。在标记为您的基础设施的区域中，网关处理身份验证、使用情况跟踪、预算和路由，并使用您的组织凭证转发请求。在模型提供商区域中，实线箭头指向您配置的提供商（显示为 Anthropic API），虚线箭头指向其他提供商选项，以 Amazon Bedrock、Google Cloud 和 Microsoft Foundry 为例。](https://mintcdn.com/claude-code/gL7ZNMqlDOLl_1GR/images/llm-gateway-flow.svg?fit=max\&auto=format\&n=gL7ZNMqlDOLl_1GR\&q=85\&s=bb21b971604043e7da29cd572941b204)

涉及两种凭证：

* **开发人员凭据**：每个开发人员持有自己的凭据，由网关颁发或通过[公司账户登录](https://code.claude.com/docs/zh-CN/llm-gateway-rollout.md#set-up-sign-in-with-company-accounts)获得。它向网关验证他们的身份，并在使用情况跟踪中识别他们
* **提供商凭据**：由网关持有，网关使用它调用您的提供商账户

## 选择网关

Claude Code 可与 Anthropic 自己的网关或您的组织已运行的网关配合使用。

### Claude apps gateway

Claude apps gateway 是 Anthropic 的自托管网关，包含在 `claude` 二进制文件中。它路由到 Amazon Bedrock、Claude Platform on AWS、Google Cloud、Microsoft Foundry 或 Anthropic API 作为上游。开发人员通过 `/login` 使用您的企业身份提供商登录，网关按 IdP 组强制执行模型访问和 [托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)，并向您自己的可观测性堆栈发出 [OpenTelemetry Protocol (OTLP)](https://code.claude.com/docs/zh-CN/monitoring-usage.md) 使用指标。

有关网关会话会失去哪些功能，请参阅 [可用性和限制](https://code.claude.com/docs/zh-CN/claude-apps-gateway#availability-and-limitations)。

> [!NOTE]
>
> 网关登录是一个需要开发人员批准的浏览器 SSO 步骤。请将 CI 管道直接指向您的上游，例如 Amazon Bedrock。请参阅 [CI 管道和远程机器](https://code.claude.com/docs/zh-CN/claude-apps-gateway#ci-pipelines-and-remote-machines)。

请参阅 [Claude 应用网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 来部署它。

### 其他网关

如果您的组织已经运行了 LLM 网关或 API 网关，您可以改用它。Anthropic 不认可、维护或审计其他网关产品，也不支持通过任何网关将 Claude Code 路由到非 Claude 模型。有关管理员推出清单、网关必须实现的内容以及如何将 Claude Code 指向它，请参阅 [其他 LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)。

## 订阅和网关

当开发人员通过具有网关凭据的网关连接时，使用情况按 API 费率计费到您的组织的提供商账户，他们的 claude.ai 订阅不被使用或收费。

如果您仅设置 `ANTHROPIC_BASE_URL`，而没有网关凭据或[公司登录](https://code.claude.com/docs/zh-CN/llm-gateway-rollout.md#set-up-sign-in-with-company-accounts)，则保存的 claude.ai 登录仍为活跃凭据。请求仍然通过网关路由，但订阅的用量限制和计费适用。[其他 LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway#subscriptions-and-gateways) 涵盖该配置以及网关必须转发的内容才能使其工作。

## 与网关分开配置

网关路由模型 API 请求。您可能期望它处理的一些事情在其他地方配置：

* **哪个模型回答**：使用 `/model` 命令或 [模型环境变量](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model) 选择模型。网关决定请求去向，而不是开发人员选择的模型。Claude 应用网关可以使用每个组的 `availableModels` 允许列表限制选择，但开发人员仍在其中选择。
* **其他网络流量**：Claude Code 本身将版本检查和下载直接发送到 Anthropic，与网关路径分开。您的网络仍需要出口到 [必需的域](https://code.claude.com/docs/zh-CN/network-config.md)，或设置 [`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`](https://code.claude.com/docs/zh-CN/env-vars) 以关闭可选流。
* **客户端遥测**：当会话登录到 Claude 应用网关时，Claude Code 会禁用其发往 Anthropic 的客户端分析。要在登录前启动分析也保持关闭，请在每个设备上的 [客户端托管设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#client-side-managed-settings) 中提供 [`DISABLE_TELEMETRY`](https://code.claude.com/docs/zh-CN/managed-settings#turn-telemetry-off-for-your-organization)。
* **其他网关上的客户端遥测**：Claude Code 是否发送可选的客户端遥测流取决于您的提供商，[遥测默认值表](https://code.claude.com/docs/zh-CN/data-usage.md#default-behaviors-by-api-provider) 涵盖每种情况。
* **遥测目标**：Claude Code 发送网关会话遥测的位置取决于会话如何登录，[开发人员上强制执行的内容](https://code.claude.com/docs/zh-CN/claude-apps-gateway#whats-enforced-on-developers) 说明每种会话的导出去向。
* **企业 HTTP 代理**：Claude Code 通过 `HTTPS_PROXY` 中的代理发送其请求，包括发往网关的请求。如果您的网络需要代理，请[配置代理](https://code.claude.com/docs/zh-CN/network-config.md)。如果该代理适用于您托管的 Claude 应用网关，[登录](https://code.claude.com/docs/zh-CN/claude-apps-gateway#prerequisites)要求代理的主机名解析为私有地址，或者要求将网关主机添加到 `NO_PROXY` 中。

## 后续步骤

下一页取决于谁运行网关。

* [Claude 应用网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 部署 Anthropic 的自托管网关，具有 SSO 登录和 OTLP 遥测
* [其他 LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway) 了解您的组织已运行的网关必须实现的内容，以及如何将 Claude Code 指向它
* [为您的组织设置 Claude Code](https://code.claude.com/docs/zh-CN/admin-setup.md) 了解网关是其中一部分的更广泛的推出决策
