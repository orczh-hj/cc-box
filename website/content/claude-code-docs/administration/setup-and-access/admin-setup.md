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

# 为您的组织设置 Claude Code

> 针对部署 Claude Code 的管理员的决策地图，涵盖 API 提供商、托管设置、策略执行、使用情况监控和数据处理。

Claude Code 通过托管设置强制执行组织策略，这些设置优先于本地开发人员配置。您可以从 Claude 管理控制台、移动设备管理 (MDM) 系统或磁盘上的文件传递这些设置。这些设置控制 Claude 可以访问的工具、命令、服务器和网络目标。

本页按顺序介绍部署决策。每一行都链接到下面的部分和该区域的参考页面。

> [!NOTE]
>
> SSO、SCIM 预配和座位分配在 Claude 账户级别配置。有关这些步骤，请参阅 [Claude 企业管理员指南](https://claude.com/resources/tutorials/claude-enterprise-administrator-guide) 和 [座位分配](https://support.claude.com/en/articles/11845131-use-claude-code-with-your-team-or-enterprise-plan)。

| 决策 | 您的选择 | 参考 |
| :- | :- | :- |
| [选择您的 API 提供商](#choose-your-api-provider) | Claude Code 的身份验证位置和计费方式 | [身份验证](https://code.claude.com/docs/zh-CN/authentication.md)、[Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md)、[Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) |
| [决定设置如何到达设备](#decide-how-settings-reach-devices) | 托管策略如何到达开发人员机器 | [服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)、[交付机制](https://code.claude.com/docs/zh-CN/managed-settings.md#delivery-mechanisms) |
| [决定要强制执行的内容](#decide-what-to-enforce) | 允许哪些工具、命令和集成 | [权限](https://code.claude.com/docs/zh-CN/permissions.md)、[沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)、[沙箱策略](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md) |
| [设置使用情况可见性](#set-up-usage-visibility) | 如何跟踪支出和采用情况 | [分析](https://code.claude.com/docs/zh-CN/analytics.md)、[监控](https://code.claude.com/docs/zh-CN/monitoring-usage.md)、[成本](https://code.claude.com/docs/zh-CN/costs.md) |
| [审查数据处理](#review-data-handling) | 数据保留和合规性态势 | [数据使用](https://code.claude.com/docs/zh-CN/data-usage.md)、[安全性](https://code.claude.com/docs/zh-CN/security.md) |

## 选择您的 API 提供商

Claude Code 通过多个 API 提供商之一连接到 Claude。您的选择会影响计费、身份验证、您继承的合规性态势，以及您的开发人员可以使用的 Claude Code 功能。

| 提供商 | 何时选择 |
| :- | :- |
| Claude for Teams / Enterprise | 您希望 Claude Code 和 claude.ai 在同一订阅下，无需运行基础设施。这是默认建议。 |
| Claude Console | 您是 API 优先或希望按使用量付费 |
| Amazon Bedrock | 您希望继承现有的 AWS 合规控制和计费 |
| Google Cloud's Agent Platform | 您希望继承现有的 GCP 合规控制和计费 |
| Microsoft Foundry | 您希望继承现有的 Azure 合规控制和计费 |

[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)、[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)、[Code Review](https://code.claude.com/docs/zh-CN/code-review.md)、[Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 和 [Chrome 扩展](https://code.claude.com/docs/zh-CN/chrome.md) 需要 [Claude 订阅](https://code.claude.com/docs/zh-CN/feature-availability.md#features-that-require-a-claude-subscription)。如果您通过 Claude Console、Amazon Bedrock、Google Cloud's Agent Platform 或 Microsoft Foundry 部署，请计划开发人员是否还需要 Claude for Teams 或 Enterprise 座位。

要比较各提供商的计费、区域和身份验证，请参阅 [企业部署概览](https://code.claude.com/docs/zh-CN/third-party-integrations.md)。每个提供商的身份验证设置在 [身份验证](https://code.claude.com/docs/zh-CN/authentication.md) 中。

[网络配置](https://code.claude.com/docs/zh-CN/network-config.md) 中的代理和防火墙要求适用于所有提供商。如果您想要在多个提供商前面有单个端点或集中式请求日志记录，请参阅 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)。

## 决定设置如何到达设备

托管设置定义组织策略。Claude Code 按优先级顺序检查下表中的四个来源。[Claude Code 如何合并托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#precedence-within-the-managed-tier)说明其中哪些适用、策略助手更改什么，以及如何组合每个来源。该表是决策地图。

| 机制 | 传递 | 优先级 | 平台 |
| :- | :- | :- | :- |
| 服务器托管 | claude.ai 管理控制台，或用于网关登录的自托管 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) | 最高 | 全部 |
| plist / 注册表策略 | macOS: `com.anthropic.claudecode` plist Windows: `HKLM\SOFTWARE\Policies\ClaudeCode` | 高 | macOS、Windows |
| 基于文件的托管 | macOS: `/Library/Application Support/ClaudeCode/managed-settings.json` Linux 和 WSL: `/etc/claude-code/managed-settings.json` Windows: `C:\Program Files\ClaudeCode\managed-settings.json` | 中 | 全部 |
| Windows 用户注册表 | `HKCU\SOFTWARE\Policies\ClaudeCode` | 最低 | 仅 Windows |

Claude Code 在启动时获取服务器管理的设置，并在会话期间每小时刷新一次，无需部署端点基础设施。通过 claude.ai 管理控制台传递需要 Claude for Teams 或 Enterprise 套餐。在 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry 上的部署可以通过运行 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 获得相同的远程传递，或改用基于文件或操作系统级别的机制之一。

如果您在 claude.ai 的 [**Organization settings > Desktop 3P**](https://claude.ai/admin-settings/desktop-deployment) 下设置了提供商或网关，请参阅 Enterprise Admin Console 指南中的[哪些设置优先](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#which-settings-take-priority)。

如果您的组织混合使用提供商，请为 claude.ai 用户配置 [服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md) 加上 [基于文件或 plist/注册表的备用方案](https://code.claude.com/docs/zh-CN/managed-settings.md#delivery-mechanisms)，以便其他用户仍然接收托管策略。

plist 和 HKLM 注册表位置适用于任何提供商，并且由于需要管理员权限才能写入，因此可以抵抗篡改。Windows 用户注册表中的 HKCU 可以在没有提升权限的情况下写入，因此将其视为便利默认值而不是强制执行通道。

默认情况下，WSL 仅读取 `/etc/claude-code` 处的 Linux 文件路径。要将您的 Windows 注册表和 `C:\Program Files\ClaudeCode` 策略扩展到同一台机器上的 WSL，请在这些仅限管理员的 Windows 来源之一中设置 [`wslInheritsWindowsSettings: true`](https://code.claude.com/docs/zh-CN/settings-reference#wslinheritswindowssettings)。

无论您选择哪种机制，托管值都优先于用户和项目设置，除了一些安全敏感的[例外](https://code.claude.com/docs/zh-CN/settings.md#exceptions-to-managed-settings-precedence)。数组设置（如 `permissions.allow` 和 `permissions.deny`）会将来自[较低优先级设置](https://code.claude.com/docs/zh-CN/settings.md#lists-merge-instead-of-overriding)的条目合并到[适用的托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中，因此开发人员可以扩展托管列表但不能从中删除。对于 `fallbackModel`、`availableModels` 和 [`modelPicker`](https://code.claude.com/docs/zh-CN/settings-reference#modelpicker)，托管值替换较低层而不是合并。

### WSL 会话在 Claude Code Desktop 中

在 Windows 上，[Claude Code Desktop 可以在 WSL 2 发行版内运行 Code 会话](https://code.claude.com/docs/zh-CN/desktop-wsl.md)。会话的 Claude Code 进程在发行版内运行，因此它通过上述 WSL 发现路径解析托管设置：除非部署了 `wslInheritsWindowsSettings: true`，否则仅限 Windows 的来源无法到达它。

Claude Desktop 在检测到设备为组织管理的设备上默认关闭 WSL 会话，例如当 `C:\Program Files\ClaudeCode\managed-settings.json` 存在时。要打开它们，请部署 Windows 注册表策略，这需要 Claude Desktop v1.19367.0 或更高版本：

* 在 `HKLM\SOFTWARE\Policies\Claude` 下创建一个名为 `disableWslSessions` 的值，并将其设置为 `REG_SZ` 字符串 `false` 或 `REG_DWORD` `0`。此值位于 Claude Desktop 策略键下，与携带托管设置的 `ClaudeCode` 键分开。在 HKLM 下部署该值，这需要管理员权限才能写入。HKCU 下的值不会启用 WSL 会话。
* 如果部署了 `C:\Program Files\ClaudeCode\managed-settings.json`，请保留它。一旦 HKLM 下的 `disableWslSessions` 为 `false`，Desktop 即使该文件存在也允许 WSL 会话。

Desktop 在每次 WSL 会话启动时读取策略，因此在部署后无需重启应用。

如果设备仍然拒绝 WSL 会话，请在该设备上的 Claude Desktop 中打开 **Help > Troubleshooting > Show Logs in File Explorer**，这会将其日志文件夹的副本保存到 Downloads。在该副本中搜索 `main.log` 中的 `[wslPolicyGate] denying WSL session`。拒绝的原因在括号中，例如 `(cli-file-present)`。

启用 WSL 会话后，将您的托管设置扩展到它们：

* 通过 HKLM 注册表或 `C:\Program Files\ClaudeCode` 文件部署 `wslInheritsWindowsSettings: true`，以便 WSL 会话继承与主机会话相同的策略。
* 要验证设置是否生效，请在 WSL 发行版内的 [Claude Code CLI](https://code.claude.com/docs/zh-CN/quickstart.md) 中运行 `/status`，并读取 `Setting sources` 行。要解读该行，请参阅[在 /status 中读取来源](https://code.claude.com/docs/zh-CN/managed-settings.md#read-the-source-in-/status)。

如果您设置了 Claude Desktop 的 [`allowedWorkspaceFolders`](https://claude.com/docs/third-party/claude-desktop/configuration#allowedworkspacefolders) 键，请阅读其 `path` 字段的详细说明，了解该列表如何应用于 WSL 会话。

WSL 2 实用程序 VM 内的进程对 Windows 端端点检测传感器不可见。要观察发行版内的进程和文件活动，请查看您的端点检测供应商的 WSL 指南，了解您可以在发行版内运行的 Linux 传感器及其需要的排除项。要记录 WSL 会话中 Claude Code 的工具调用，请设置 [OpenTelemetry 事件](https://code.claude.com/docs/zh-CN/monitoring-usage.md#administrator-configuration)。

## 决定要强制执行的内容

托管设置可以锁定工具、启用沙箱隔离、限制 MCP 服务器和插件来源，并控制运行哪些 hook。每一行代表一个控制面，并列出驱动它的设置项。

| 控制项 | 作用 | 关键设置 |
| :- | :- | :- |
| [权限规则](https://code.claude.com/docs/zh-CN/permissions.md) | 允许、询问或拒绝特定的工具和命令 | `permissions.allow`、`permissions.deny` |
| [权限锁定](https://code.claude.com/docs/zh-CN/permissions.md#managed-only-settings) | 限制开发人员设置中的哪些[权限规则](https://code.claude.com/docs/zh-CN/settings-reference.md#allowmanagedpermissionrulesonly)生效。禁用 `--dangerously-skip-permissions` | `allowManagedPermissionRulesOnly`、`permissions.disableBypassPermissionsMode` |
| [起始权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#which-mode-a-session-starts-in) | 选择开发人员的终端会话启动时所用的权限模式，以替代内置的起始权限模式，或移除自动模式。[切换权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)列出了 VS Code 扩展何时读取您设置的 `defaultMode` | `permissions.defaultMode`、`permissions.disableAutoMode` |
| [沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md) | 操作系统级别的文件系统和网络隔离，并支持域名允许列表 | `sandbox.enabled`、`sandbox.network.allowedDomains` |
| [托管策略 CLAUDE.md](https://code.claude.com/docs/zh-CN/memory.md#deploy-organization-wide-claude-md) | 面向 Claude 的组织范围行为指导，而非由客户端强制执行的规则 | 位于托管策略路径下的文件 |
| [MCP 服务器控制](https://code.claude.com/docs/zh-CN/managed-mcp.md) | 限制用户可以添加或连接哪些 MCP 服务器、部署一组固定的服务器，或在用户自有服务器之外为每个用户提供远程服务器 | `allowedMcpServers`、`deniedMcpServers`、`allowManagedMcpServersOnly`、`managedMcpServers`，或已部署的 `managed-mcp.json` 文件 |
| [插件市场控制](https://code.claude.com/docs/zh-CN/plugins/org.md#restrict-what-users-can-install) | 限制用户可以添加和从中安装的市场来源，并拒绝在单次运行中旁加载插件、Agent 和 MCP 服务器的 CLI 标志。阻止 [`command` 插件来源](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference#command-plugin-source)，并通过允许列表指定哪些市场的插件可以在终端中被推荐 | `strictKnownMarketplaces`、`blockedMarketplaces`、`disableSideloadFlags`、`disableCommandPluginSources`、`pluginSuggestionMarketplaces` |
| [自定义锁定](https://code.claude.com/docs/zh-CN/settings-reference.md#strictpluginonlycustomization) | 阻止来自用户和项目来源的 skill、Agent、hook 和 MCP 服务器。锁定 skill 还会停止同步[开发人员在 claude.ai 上启用的 skill](https://code.claude.com/docs/zh-CN/skills.md#where-synced-skills-load) | `strictPluginOnlyCustomization` |
| [禁用 claude.ai 同步](https://code.claude.com/docs/zh-CN/settings-reference.md#syncclaudeaiskills) | 阻止终端会话下载开发人员在 claude.ai 上启用的 [skill](https://code.claude.com/docs/zh-CN/skills.md#how-synced-skills-behave) 和[插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)。如果您在 claude.ai 上为组织关闭 **Plugins and skills** 设置，Claude Code 会停止同步这两者。在 v2.1.273 或更高版本中，它还会移除已同步的内容。若要在保持该设置开启的情况下停止其中任意一项，请在托管设置中将其对应的键设置为 `false` | `syncClaudeAiSkills`、`syncClaudeAiPlugins` |
| [Hook 限制](https://code.claude.com/docs/zh-CN/settings-reference.md#allowmanagedhooksonly) | 限制运行哪些 hook 并限制 HTTP hook URL；完整的影响列表请参阅[在 `allowManagedHooksOnly` 下运行的内容](https://code.claude.com/docs/zh-CN/settings-reference#what-runs-under-allowmanagedhooksonly) | `allowManagedHooksOnly`、`allowedHttpHookUrls` |
| [登录方式强制](https://code.claude.com/docs/zh-CN/settings-reference.md#forceloginmethod) | 将登录限制为特定方式。该限制适用于 VS Code 扩展、Agent SDK、`claude setup-token` 和 `/install-github-app`。不要依赖 `claudeai` 或 `console` 值来阻止在终端的交互式登录界面（通过 `/login` 或首次运行引导进入）中进行其他方式的登录。在 v2.1.212 之前，只有终端登录会应用此键或 `forceLoginOrgUUID` | `forceLoginMethod` |
| [登录组织强制](https://code.claude.com/docs/zh-CN/settings-reference.md#forceloginorguuid) | 在终端、VS Code 扩展和 Agent SDK 中将 claude.ai 登录限制为您的组织。不要依赖此键来限制 Claude Console 登录的组织。Claude Code 不会对[网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)登录检查此键 | `forceLoginOrgUUID` |
| [登录键阻止的凭据](https://code.claude.com/docs/zh-CN/authentication.md#restrict-login-to-your-organization) | 设置任一键后，通过 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 进行身份验证的会话会在启动时被阻止。云提供商会话不受影响，除非同时存在上述凭据之一，或存在先前 Claude Console 登录时保存的 API 密钥 | `forceLoginMethod`、`forceLoginOrgUUID` |
| [提供商限制](https://code.claude.com/docs/zh-CN/settings-reference.md#allowedproviders) | 限制一台机器可以使用哪些 API 提供商。使用未列出提供商的会话会在启动时、登录时以及下次联系 API 时被拒绝。需要 Claude Code v2.1.285 或更高版本 | `allowedProviders` |
| [禁用 Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md#how-background-sessions-are-hosted) | 关闭 `claude agents`、`--bg`、`/background` 和按需启动的监督进程 | `disableAgentView` |
| [配置企业启动器](https://code.claude.com/docs/zh-CN/corporate-launcher.md) | 为[后台 Agent 监督进程](https://code.claude.com/docs/zh-CN/agent-view.md#how-background-sessions-are-hosted)、其工作进程以及[其他涵盖的后台进程](https://code.claude.com/docs/zh-CN/corporate-launcher.md#what-the-launcher-covers)添加所需的企业启动器前缀，而不是关闭 Agent 视图 | `processWrapper` |
| [模型限制](https://code.claude.com/docs/zh-CN/model-config.md#restrict-model-selection) | `availableModels` 筛选选择器中显示哪些模型。添加 `enforceAvailableModels` 还会约束自动选择的默认模型。有关此设置如何作用于 CLI、Web 和 IDE，请参阅[使用入口覆盖范围](https://code.claude.com/docs/zh-CN/model-config.md#surface-coverage) | `availableModels`、`enforceAvailableModels` |
| [Effort 上限](https://code.claude.com/docs/zh-CN/settings-reference.md#maxeffortlevel) | 在所有提供商上为所有模型或按模型限制 [effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)的上限 | `maxEffortLevel` |
| [版本下限](https://code.claude.com/docs/zh-CN/settings-reference.md#minimumversion) | 防止自动更新安装低于组织范围最低版本的版本 | `minimumVersion` |
| [必需版本范围](https://code.claude.com/docs/zh-CN/settings-reference.md#requiredminimumversion) | 当运行的版本超出组织批准的范围时完全拒绝启动。比仅阻止降级的 `minimumVersion` 更严格 | `requiredMinimumVersion`、`requiredMaximumVersion` |
| [选择退出遥测](https://code.claude.com/docs/zh-CN/data-usage.md#telemetry-services) | 在每台设备上关闭发送给 Anthropic 的使用指标、错误报告和调查 | 在 `env` 中将 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 设置为 `1`；链接的章节列出了各类别对应的变量 |

如果您的成员通过 claude.ai 或 Anthropic API 登录，并且您使用的是 Claude Enterprise 套餐，您还可以在组织的管理设置中管理模型，无需部署任何内容：

* [组织模型限制](https://code.claude.com/docs/zh-CN/model-config.md#organization-model-restrictions)：禁用单个模型。在服务器端强制执行。
* [组织默认模型](https://code.claude.com/docs/zh-CN/model-config.md#organization-default-model)：设置新会话启动时使用的模型。成员仍可切换模型。若要将其恢复为您的默认模型，请打开该章节中描述的覆盖选项。若要限制他们可以选择的模型，请使用[组织模型限制](https://code.claude.com/docs/zh-CN/model-config.md#organization-model-restrictions)。
* [组织 effort 限制](https://code.claude.com/docs/zh-CN/model-config.md#organization-effort-limits)：按角色限制 effort 级别上限。

这些控制项均不作用于 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 或 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 上的会话。在这些提供商上，请改用托管设置：用 `availableModels` 进行限制，用 `model` 设置默认模型，用 [`maxEffortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#maxeffortlevel) 设置 effort 上限。

[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)在 claude.ai 上有自己的管理入口：

* **Cloud environments 页面**：Owner 创建[组织共享环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#organization-shared-environments)，为成员的云端会话设置[网络访问级别](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)、环境变量和设置脚本。Owner 还可以在该页面[关闭个人环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#turn-off-personal-environments)。
* **默认环境**：Owner 在 [claude.ai/admin-settings/claude-code](https://claude.ai/admin-settings/claude-code) 单独选择组织的默认环境。
* **Git providers 页面**：有关关联到您组织的 GitHub 账户，请参阅[已连接的 GitHub 账户](#connected-github-accounts)。
* **Projects 页面**：Owner 为组织[打开或关闭 Projects](https://code.claude.com/docs/zh-CN/claude-projects.md#turn-projects-on-for-your-organization)。

权限规则和沙箱隔离覆盖不同的层级。拒绝 WebFetch 会阻止 Claude 的获取工具，但如果允许 Bash，`curl` 和 `wget` 仍然可以访问任何 URL。Bash 沙箱隔离可以限制这些命令能够访问哪些主机，但它[并非安全边界](https://code.claude.com/docs/zh-CN/sandboxing.md)。

有关这些控制项所防御的威胁模型，请参阅[安全](https://code.claude.com/docs/zh-CN/security.md)。

### 已连接的 GitHub 账户

在 Team 和 Enterprise 套餐中，[**Organization settings > Git providers**](https://claude.ai/admin-settings/source-control) 显示了哪些 GitHub 组织已通过 [Claude GitHub App](https://github.com/apps/claude) 关联。Claude Code、[Claude Tag](https://claude.com/docs/claude-tag/admins/configure-github) 和 Claude Security 共享这些关联。打开此页面需要您在 Claude 组织中拥有 [Owner 角色](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control)或 [Claude Ship Admin 权限](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)。

在 Enterprise 套餐中，用于关联和取消关联的 [Compliance API](https://platform.claude.com/docs/en/api/compliance/activities/list) 活动类型为 `github_app_installation_linked` 和 `github_app_installation_unlinked`。

#### 关联 GitHub 账户

默认情况下，可以通过 [Git providers 页面](https://claude.ai/admin-settings/source-control)关联账户，也可以通过将 GitHub 连接到 Claude 来关联账户：

* **Owner 连接**：Owner 或 [Claude Ship 管理员](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)在 GitHub 部分点击 **Connect** 或 **Add organization** 按钮，然后在其拥有的组织上安装该应用。
* **成员连接**：当成员[使用 GitHub 登录](https://code.claude.com/docs/zh-CN/web-quickstart.md#connect-github)时，Claude 可以关联该成员所拥有且已安装该应用的账户，包括其个人账户。

#### 解除与 GitHub 账户的关联

拥有 [Owner 角色](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control)时，您可以解除这些关联：

* **GitHub 组织**：在 [Git providers 页面](https://claude.ai/admin-settings/source-control)上，打开该组织所在行的菜单并选择 **Unlink from this workspace** 选项。Claude GitHub App 仍保持安装状态。若要防止该组织再次被关联，请[限制可以关联哪些账户](#limit-which-github-accounts-can-be-linked)，或在 GitHub 上从该组织卸载该应用。
* **个人账户**：请让该账户的所有者从该账户卸载该应用。如果您[限制可以关联哪些账户](#limit-which-github-accounts-can-be-linked)，则可以在 Git providers 页面上看到已关联的个人账户，并自行取消关联。

#### 限制可以关联哪些 GitHub 账户

若要限制哪些 github.com 组织和个人账户可以关联到您的 Claude 组织，请允许您批准的账户，并打开 **Only allowed accounts can be linked**。例如，如果您只允许 `example-corp`，那么成员和 Owner 都无法关联成员的个人账户。已关联的账户即使未被允许，也会继续正常工作，直到您取消关联为止。

账户关联后，Claude 可以以 Claude GitHub App 的身份对其仓库执行操作，用于 [Code Review](https://code.claude.com/docs/zh-CN/code-review.md) 和 Claude Tag 等功能。该设置打开时，成员仍可将 GitHub 连接到 Claude。成员自己的云端会话使用[每个成员的 GitHub 访问权限](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#github-authentication-options)，因此不要依赖此设置来限制这些会话可以访问哪些仓库。

**1. 允许组织**

在 Team 或 Enterprise 套餐中，[Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 可以进行此设置。在浏览器中打开 [**Organization settings > Git providers**](https://claude.ai/admin-settings/source-control) 的 GitHub 部分，然后点击 **Choose organizations**。在表格中选择您批准的组织，然后点击 **Allow**。请包括已关联的组织，因为它们不会被自动允许。

**2. 按名称允许其他账户**

若要允许某个个人账户或不在表格中的组织，请点击 **Allow by name** 并输入其 GitHub 用户名或组织名称。如果出现提示，请先连接您自己的 GitHub 账户。通过该提示进行连接不会关联任何账户。

**3. 打开该设置**

在表格上方，打开 **Only allowed accounts can be linked**，该设置默认处于关闭状态。

**4. 取消关联您未批准的账户**

取消关联某个账户后，Code Review 等功能将不再针对您的 Claude 组织在其仓库上运行。由 [Claude Agent 身份](https://claude.com/docs/claude-tag/concepts/agent-identity)在这些仓库上运行的定时任务会被关闭。成员自己的[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)保持开启。

如果您的组织在该账户的仓库上运行 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md)，请在取消关联之前先在这些仓库上[关闭 Approvals](https://code.claude.com/docs/zh-CN/approvals-setup.md#turn-off-approvals)，否则必需的检查可能会阻止合并。

若要查看未被允许的账户，请展开组织对应的 **Not allowed** 以及个人账户对应的 **Linked personal accounts**。选择要移除的已关联账户并点击 **Unlink**，或为要保留的账户点击 **Allow**。

**5. 关联已允许的账户**

如果某个已允许的账户显示 **Not linked**，请让在 GitHub 上拥有该账户的人员通过 [Owner 连接或成员连接](#connected-github-accounts)进行关联。对于成员连接，请让对方先在该账户上[安装 Claude GitHub App](https://github.com/apps/claude/installations/new)。

若要将某个账户从允许列表中移除并保留其关联，请在 **Allowed** 下选择该账户并点击 **Disallow**。如果您取消关联某个已允许的账户，它也会从允许列表中移除。

## 设置使用情况可见性

下表显示了每项监控功能为您提供的内容及其可用范围：

| 功能 | 您获得的内容 | 可用性 | 从何处开始 |
| :- | :- | :- | :- |
| 使用情况监控 | 会话、工具和 token 的 OpenTelemetry 导出 | 所有提供商 | [监控](https://code.claude.com/docs/zh-CN/monitoring-usage.md) |
| 分析仪表板 | Teams / Enterprise 上具有排行榜的采用和贡献指标；Console 上的每用户使用情况和支出指标 | Teams / Enterprise 在 [claude.ai/analytics](https://claude.ai/analytics/claude-code)，Console 在 [platform.claude.com/claude-code](https://platform.claude.com/claude-code) | [分析](https://code.claude.com/docs/zh-CN/analytics.md) |
| 编程式报告 | 通过 API 的每用户使用情况和成本数据 | Enterprise 的 [Enterprise Analytics API](https://platform.claude.com/docs/en/api/admin/analytics)，Console 的 [Claude Code Analytics API](https://platform.claude.com/docs/en/build-with-claude/claude-code-analytics-api) | [成本](https://code.claude.com/docs/zh-CN/costs.md#manage-costs-for-your-organization) |
| 支出控制 | 支出限制和速率限制 | Teams / Enterprise 的[组织设置](https://claude.ai/admin-settings/usage)，Console 的组织和工作区限制；在第三方云上，云预算控制或具有每用户[支出限制](https://code.claude.com/docs/zh-CN/claude-apps-gateway-spend-limits.md)的 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) | [成本](https://code.claude.com/docs/zh-CN/costs.md#manage-costs-for-your-organization) |

在 Teams 和 Enterprise 上，每用户使用情况和支出数字来自您组织的分析设置中的[支出报告](https://support.claude.com/en/articles/12883420-view-usage-analytics-for-team-and-enterprise-plans)。云提供商通过 AWS Cost Explorer、GCP Billing 或 Azure Cost Management 公开支出。有关跨 Claude chat、Claude Code 和 Cowork 规划企业预算的信息，请参阅 [Claude Enterprise consumption guide](https://support.claude.com/en/articles/14782391-claude-enterprise-consumption-guide)。

## 审查数据处理

在 Team、Enterprise、Claude API 和云提供商套餐上，Anthropic 不会使用您的代码或提示词训练模型。您的 API 提供商决定保留和合规性态势。

| 主题 | 需要了解的内容 | 从何处开始 |
| :- | :- | :- |
| 数据使用政策 | Anthropic 收集的内容、保留多长时间、永远不会用于训练的内容 | [数据使用](https://code.claude.com/docs/zh-CN/data-usage.md) |
| Zero Data Retention (ZDR) | Claude Code 会话期间生成的提示词和模型响应在响应返回后不会被 Anthropic 存储，但为遵守法律或打击滥用所需的情况除外。适用于 Claude for Enterprise 上符合条件的账户 | [零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md) |
| HIPAA 配置 | 适用于已启用 HIPAA 的 Claude for Enterprise 组织。部分 Claude Code 功能会被关闭，另一些功能默认关闭 | [为 HIPAA 就绪组织设置 Claude Code](https://code.claude.com/docs/zh-CN/hipaa-setup.md) |
| 安全架构 | 网络模型、加密、身份验证、审计跟踪 | [安全](https://code.claude.com/docs/zh-CN/security.md) |

如果您需要请求级别的审计日志或按数据敏感性路由流量，我们建议您在开发人员和您的提供商之间放置网关：自托管的 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 记录带有 IdP 身份的每个请求审计日志，或者您也可以使用另一个 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)。通过网关的会话不符合 HIPAA 配置的条件。[检查开发人员的登录和连接方式](https://code.claude.com/docs/zh-CN/hipaa-setup.md#check-how-developers-sign-in-and-connect) 列出了哪些登录和连接方式符合条件。有关监管要求和认证，请参阅 [法律和合规](https://code.claude.com/docs/zh-CN/legal-and-compliance.md)。

## 验证和入职

配置托管设置后，让开发人员在终端中的 Claude Code 内运行 `/status`。在 **Status** 选项卡上，在[设置源列表](https://code.claude.com/docs/zh-CN/managed-settings.md#read-the-source-in-/status)中查找 `Enterprise managed settings`。

分享这些资源以帮助开发人员入门：

* [快速入门](https://code.claude.com/docs/zh-CN/quickstart.md)：从安装到使用项目的首次会话演练
* [常见工作流](https://code.claude.com/docs/zh-CN/common-workflows.md)：代码审查、重构和调试等日常任务的模式
* [Claude Code 101](https://academy.claude.com/courses/claude-code-101) 和 [Claude Code in Action](https://academy.claude.com/courses/claude-code-in-action)：[Claude Academy](https://academy.claude.com/) 上的免费自定进度课程

对于登录问题，请将开发人员指向 [身份验证故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#login-and-authentication)。最常见的修复是：

* 运行 `/logout` 然后 `/login` 以切换账户
* 如果缺少企业身份验证选项，运行 `claude update`
* 更新后重启终端

如果开发人员看到"You haven't been added to your organization yet"，请确认您已按照您的[预配模式](https://support.claude.com/en/articles/13133195-set-up-jit-or-scim-provisioning)所要求的方式添加了他们，并且有可用的席位。

## 后续步骤

选择提供商和传递机制后，继续进行详细配置：

* [服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)：从 Claude 管理控制台传递托管策略
* [所有设置](https://code.claude.com/docs/zh-CN/settings-reference.md)：每个设置键、文件位置和示例
* [Claude Code 使用哪个值](https://code.claude.com/docs/zh-CN/settings.md#which-value-claude-code-uses)：跨托管、项目、本地和用户设置的优先级规则
* [为您的组织管理插件](https://code.claude.com/docs/zh-CN/plugins/org.md)：通过托管设置在每台机器上安装共享插件
* [Monorepo 和大型仓库](https://code.claude.com/docs/zh-CN/large-codebases.md)：为部署到 monorepo 的组织提供的按目录配置模式
* [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md)、[Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md)：提供商特定部署
* [Claude Enterprise Administrator Guide](https://claude.com/resources/tutorials/claude-enterprise-administrator-guide)：SSO、SCIM、座位管理和推出手册
