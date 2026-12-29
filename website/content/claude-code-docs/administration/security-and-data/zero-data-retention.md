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

# 零数据保留

> 了解 Claude Code 的零数据保留 (ZDR)，适用于 Claude for Enterprise 上符合条件的账户，包括范围、禁用功能以及如何请求启用。

Claude Code 的零数据保留 (ZDR) 适用于 Claude for Enterprise 上符合条件的账户。启用 ZDR 后，Claude Code 会话期间生成的提示词和模型响应会实时处理，在返回响应后不会由 Anthropic 存储，除非需要遵守法律或防止滥用。

> [!NOTE]
>
> ZDR 不包含在标准 Claude for Enterprise 计划中，也无法从您的管理员设置中启用。它仅适用于符合条件的账户，需要由 Anthropic 单独启用。如果您的组织需要 ZDR，请[联系销售](https://www.anthropic.com/contact-sales?utm_source=claude_code\&utm_medium=docs\&utm_content=zero_data_retention_request)或您的 Anthropic 账户团队以确认资格。

已启用 HIPAA 的 Claude for Enterprise 组织，在应用统一 HIPAA 配置或较早的（本地模式）配置后，无需 ZDR 即可将 Claude Code CLI 和 Claude Desktop 中 Code 标签页的本地会话纳入其业务伙伴协议 (BAA) 的覆盖范围。请参阅[为 HIPAA 就绪组织设置 Claude Code](https://code.claude.com/docs/zh-CN/hipaa-setup.md)。未应用 HIPAA 配置的组织仍需要 ZDR 才能使 Claude Code 获得 BAA 覆盖。有关合格服务的列表，请参阅[实施指南](https://trust.anthropic.com/resources?s=l1wrssd9hsbi4gak0tp5a6\&name=%5Banthropic%5D-hipaa-ready-offering-implementation-guide)。

Claude for Enterprise 上的 ZDR 为企业客户提供了使用 Claude Code 并实现零数据保留的能力，同时可以访问管理功能：

* 按用户的成本控制
* [分析](https://code.claude.com/docs/zh-CN/analytics.md)仪表板
* [服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)
* 审计日志

Claude for Enterprise 上 Claude Code 的 ZDR 仅适用于 Anthropic 的直接平台。对于在 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry 上的 Claude 部署，请参考这些平台的数据保留政策。

## ZDR 范围

ZDR 涵盖 Claude for Enterprise 上的 Claude Code 推理。

> [!WARNING]
>
> ZDR 在每个组织的基础上启用。每个新组织都需要由您的 Anthropic 账户团队单独启用 ZDR。ZDR 不会自动应用于在同一账户下创建的新组织。请联系您的账户团队为任何新组织启用 ZDR。

### 将 Claude Code 流量路由到您的 ZDR 组织

ZDR 适用于向启用了 ZDR 的组织进行身份验证的请求。如果开发人员使用个人账户或来自不同组织的 API 密钥登录 Claude Code，这些会话不受保护。要求开发人员的 claude.ai 登录属于您的 ZDR 组织，请部署 `forceLoginMethod` 和 `forceLoginOrgUUID` 托管设置；请参阅[限制登录到您的组织](https://code.claude.com/docs/zh-CN/authentication.md#restrict-login-to-your-organization)，其中也解释了这些键如何处理 Claude Console 登录。

### ZDR 涵盖的内容

ZDR 涵盖通过 Claude for Enterprise 上的 Claude Code 进行的模型推理调用。当您在终端中使用 Claude Code 时，您发送的提示和 Claude 生成的响应不会由 Anthropic 保留。这适用于 ZDR 组织可用的每个模型。某些模型默认需要数据保留；请参阅 [ZDR 下的模型可用性](#model-availability-under-zdr)。

### ZDR 不涵盖的内容

ZDR 不适用于以下内容，即使对于启用了 ZDR 的组织也是如此。除非某行另有说明，否则这些功能遵循[标准数据保留政策](https://code.claude.com/docs/zh-CN/data-usage.md#data-retention)：

| 功能 | 详情 |
| - | - |
| claude.ai 上的聊天 | 通过 Claude for Enterprise 网络界面的聊天对话不受 ZDR 保护。 |
| Cowork | Cowork 会话不受 ZDR 保护。 |
| Artifact | 聊天对话和 Cowork 会话中的 Artifact 不受 ZDR 保护；除非您的组织为其设置了保留期限，否则它们会一直保留直至被删除。这包括 [Claude Docs](https://support.claude.com/en/articles/16923645-get-started-with-claude-docs) 和 [Claude Sheets](https://support.claude.com/en/articles/18324300-get-started-with-claude-sheets)。启用 ZDR 时，Claude Code 中不提供 Artifact。 |
| Claude in Chrome | [Claude in Chrome](https://support.claude.com/en/articles/13065128-claude-in-chrome-admin-controls) 浏览器扩展不受 ZDR 保护。启用 ZDR 时，它[在 Claude Code 中不可用](https://code.claude.com/docs/zh-CN/chrome.md#chrome-availability-with-hipaa-or-zero-data-retention)，但在您的组织允许的情况下，成员仍可在 Claude Code 之外使用它。 |
| Claude Code 分析 | 不存储提示或模型响应，但收集生产力元数据，如账户电子邮件和使用统计。对于 ZDR 组织，贡献指标不可用；[分析仪表板](https://code.claude.com/docs/zh-CN/analytics.md)仅显示使用指标。 |
| 用户和席位管理 | 管理数据，如账户电子邮件和席位分配，根据标准政策保留。 |
| 第三方集成 | 由第三方工具、MCP servers 或其他外部集成处理的数据不受 ZDR 保护。请独立审查这些服务的数据处理实践。 |

## ZDR 下禁用的功能

当为 Claude for Enterprise 上的 Claude Code 组织启用 ZDR 时，某些需要存储提示或完成的功能会在后端级别自动禁用：

| 功能 | 原因 |
| - | - |
| [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，包括从 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md#cloud-sessions)启动的会话 | 需要服务器端存储会话数据，包括包含提示和完成的对话历史。 |
| [Chat 和 Cowork 统一体验](https://support.claude.com/en/articles/17444462-set-up-and-manage-the-new-unified-claude-experience-for-your-enterprise-organization) | 需要云端会话。 |
| [Claude Tag](https://claude.com/docs/claude-tag) | 保留频道内存和会话记录。 |
| Claude Code 中的 [Artifacts](https://code.claude.com/docs/zh-CN/artifacts.md)，包括 [Claude Docs](https://support.claude.com/en/articles/16923645-get-started-with-claude-docs) 和 [Claude Sheets](https://support.claude.com/en/articles/18324300-get-started-with-claude-sheets) | 需要在 Anthropic 运营的基础设施上存储其内容。 |
| 反馈提交（`/feedback`、`/bug`、`/share`） | 提交反馈会将对话数据发送给 Anthropic。 |
| [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) | 在 Anthropic 服务器上存储会话记录以跨设备同步对话。 |

这些功能在后端被阻止，无论客户端显示如何。如果您在启动期间在 Claude Code 终端中看到禁用的功能，尝试使用它会返回一个错误，指示组织的政策不允许该操作。

如果未来的功能需要存储提示或完成，它们也可能被禁用。

### ZDR 下的模型可用性

Claude Fable 5.2、Fable 5.1 和 Fable 5 是[覆盖模型](https://support.claude.com/en/articles/15425695-covered-models)，[默认需要数据保留](https://platform.claude.com/docs/en/manage-claude/api-and-data-retention#model-specific-data-retention-requirements)，ZDR 组织或工作区是否可以使用它们由覆盖模型政策而非 Claude Code 管理。如果您的组织无法使用它们，这些模型要么在 `/model` 选择器中不存在，要么显示为禁用，服务器无论客户端配置如何都会拒绝对其的请求。

Claude Opus 5.6 是大多数计划的[默认模型](https://code.claude.com/docs/zh-CN/model-config.md#default-model-setting)，它同样是覆盖模型。它需要数据保留，除非 Anthropic 确认您的组织有资格在 ZDR 下将其用于您自己的内部用途，并且您接受了任何必需的条款。要查看您的资格，请联系您的 Anthropic 客户团队，或参阅[特定模型的数据保留要求](https://platform.claude.com/docs/en/manage-claude/api-and-data-retention#model-specific-data-retention-requirements)。其他模型在 ZDR 下仍然可用。

#### 切换到 ZDR 下可用的模型

如果您看到 `In order to access this model, your organization or workspace must have data retention enabled.`，请运行 `/model claude-opus-5-5` 切换到 Opus 5.5。如果该消息再次出现，请在[您设置模型的位置](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)更改模型。要为您的组织选择 Opus 版本，请参阅[控制用户运行的模型](https://code.claude.com/docs/zh-CN/model-config.md#control-the-model-users-run-on)。

## 政策违规的数据保留

即使启用了 ZDR，Anthropic 也可能在法律要求或解决使用政策违规时保留数据。如果会话因政策违规而被标记，Anthropic 可能会保留相关的输入和输出长达 2 年，与 Anthropic 的标准 ZDR 政策一致。

## 请求 ZDR

要为 Claude for Enterprise 上的 Claude Code 请求 ZDR，请[联系销售](https://www.anthropic.com/contact-sales?utm_source=claude_code\&utm_medium=docs\&utm_content=zero_data_retention_request)或您的 Anthropic 账户团队。您的账户团队将在内部提交请求，Anthropic 将在确认符合条件后在您的组织上审查并启用 ZDR。所有启用操作都会被审计记录。

如果您当前通过按使用量付费的 API 密钥使用 Claude Code 的 ZDR，您可以过渡到 Claude for Enterprise 以获得对管理功能的访问权限，同时为 Claude Code 保持 ZDR。请联系您的账户团队以协调迁移。
