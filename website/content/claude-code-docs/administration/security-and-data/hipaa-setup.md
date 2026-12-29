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

# 为 HIPAA 就绪组织设置 Claude Code

> 准备计算机和组织设置，以便在统一 HIPAA 配置下运行 Claude Code，并使用云端会话、定时任务和 Remote Control。

统一 HIPAA 配置是 Claude Enterprise 计划中的一项组织设置，适用于处理受保护健康信息（PHI）并与 Anthropic 签订了业务伙伴协议（BAA）的组织。它包括聊天、Claude Code（本地模式）、Cowork（本地模式）、统一 Claude、Claude Code 云端会话、在云端运行的定时任务以及 Remote Control。它还会限制这些产品中的部分功能。

应用统一 HIPAA 配置并不会启用云端会话、云端定时任务或 Remote Control。只有在应用统一 HIPAA 配置且 Owner 已启用相应功能之后，您的 BAA 才涵盖云端会话、云端定时任务和 Remote Control。

您的组织应用的可能不是统一配置，而是以下之一：

* **[早期 HIPAA 配置](https://support.claude.com/en/articles/17318731#h_0661d987dc)**，针对 Claude Code（本地模式）和 Cowork（本地模式）：在该配置下，云端会话、云端定时任务和 Remote Control 不可用
* **[仅为聊天启用 HIPAA](https://support.claude.com/en/articles/17318731#h_8fa7e371d8)**：未对 Claude Code 或 Cowork 应用任何 HIPAA 配置。有关您的 BAA 何时扩展到 Claude Code，请参阅[医疗保健合规（BAA）](https://code.claude.com/docs/zh-CN/legal-and-compliance.md#healthcare-compliance-baa)。

要了解是否应用了统一配置，请参阅[检查应用了哪种配置](#check-which-configuration-is-applied)。在本页中，“HIPAA 配置”指统一配置或早期配置。

> [!NOTE]
>
> "（本地模式）"指的是本地会话，而不是[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。本地会话在以下位置之一运行：
>
> * 终端中的 Claude Code
> * Claude Desktop 的 Code 标签页中的 Claude Code
> * Claude Desktop 中的 Cowork
>
> 适用于 VS Code 和 JetBrains 的 Claude Code 扩展不属于（本地模式）。应用 HIPAA 配置后，这些扩展仍可继续使用，但您的 BAA 不涵盖它们。有关合格服务的完整列表，请参阅[实施指南](https://trust.anthropic.com/resources?s=l1wrssd9hsbi4gak0tp5a6\&name=%5Banthropic%5D-hipaa-ready-offering-implementation-guide)。

本页面向负责准备开发人员计算机的 IT 或安全管理员，以及负责启用云端功能的 Owner。配置本身由您的 Claude 组织的 Primary Owner 应用。[面向 HIPAA 客户的统一 Claude 覆盖范围](https://support.claude.com/en/articles/17318731)说明了您的 BAA 包含哪些内容、哪些设置会被关闭，以及如何应用该配置。

如果您组织的成员也使用 Cowork，请同时按照[为 HIPAA 就绪组织设置 Cowork（本地模式）](https://claude.com/docs/cowork/hipaa-setup)进行操作。

下表列出了设置的各个部分应在何时完成：

| 时间 | 操作内容 |
| :- | :- |
| 应用配置之前 | [准备计算机](#prepare-computers-before-the-hipaa-configuration-is-applied)，首先[备份本地工作](#back-up-local-work)。请阅读[应用统一配置会带来哪些变化](#what-applying-the-unified-configuration-changes) |
| 应用配置之后 | [在计算机上确认配置](#confirm-the-configuration-on-a-computer)，然后[检查哪些云端功能仍保持启用](#what-applying-the-unified-configuration-changes) |
| 应用配置至少 1 小时之后 | 如果您的组织计划使用云端会话和 Remote Control，请[启用云端会话和 Remote Control](#turn-on-cloud-sessions-and-remote-control) |
| 持续进行 | [管理本地会话数据](#manage-local-session-data)。在向成员授予 Claude Code 访问权限之前，[请让其备份本地工作](#back-up-local-work) |

## 在应用 HIPAA 配置之前准备计算机

我们建议您从本节中的任务开始，并在应用配置之前完成这些任务。

### 备份本地工作

在您[部署托管设置](#deploy-managed-settings)之前，请让开发人员备份[本地工作](#manage-local-session-data)。应用配置后，他们的计算机可能会永久删除已闲置 30 天的工作，或闲置时间达到您或开发人员所设置清理期限的工作。这包括 Code 标签页会话、Cowork（本地模式）任务，以及 Claude Code 会话记录和提示词历史记录。这可能会在应用下次打开后的几分钟内开始。

如果您的组织已经使用较早的（本地模式）配置，迁移到统一配置不会删除本地工作。开发人员计算机上已在运行的清理会继续进行。

> [!WARNING]
>
> 应用 HIPAA 配置后，在为成员授予 Claude Code 访问权限之前，请让他们备份本地工作。这包括将他们从 **Chat** 席位转为 **Chat + Claude Code** 席位。之后，他们的计算机可能会永久删除已闲置 30 天的工作，或闲置时间达到所设置清理期限的工作。

### 检查开发人员的登录和连接方式

只有当开发人员使用 Claude Enterprise 账户登录且 Claude Code 直接连接到 Claude API 时，HIPAA 配置才会在会话中生效。通过其他任何连接方式，开发人员仍可继续使用 Claude Code，但不会应用 [HIPAA 配置](#what-developers-see-in-claude-code)。

下表显示了哪些连接方式符合条件。要了解您的 BAA 是否涵盖"否"行中的会话，请参阅 [Unified Claude Coverage for HIPAA customers](https://support.claude.com/en/articles/17318731)。

| Claude Code 的连接方式 | 是否符合 HIPAA 配置的条件 |
| :- | :- |
| Claude Enterprise 账户，直接连接到 Claude API | 是 |
| Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry、Claude Platform on AWS 或 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway) | 否 |
| [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)或任何其他自定义 `ANTHROPIC_BASE_URL` | 否 |
| 在未登录 Claude Enterprise 的计算机上使用 `ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` | 否 |
| Claude Console API 密钥或[联合凭据](https://code.claude.com/docs/zh-CN/authentication.md#anthropic-profiles-and-federation-credentials) | 否。这些会话属于 Claude Console 组织，该组织有自己的协议和设置 |

#### 检查计算机的连接方式

在计算机上打开终端，运行 `claude`，然后在输入框中输入 `/status`。**Status** 标签页会显示以下各行：

| 行 | 出现时机 |
| :- | :- |
| `Login method` 和 `Organization` | 会话使用 claude.ai 账户登录。对于 Claude Enterprise 账户，`Login method` 显示为 `Claude Enterprise account`，`Organization` 显示您的组织 |
| `API provider` | 仅当会话使用云提供商或 Claude apps 网关时 |
| `Anthropic base URL` | 仅当设置了 `ANTHROPIC_BASE_URL` 时 |

如果计算机使用的连接方式不符合 HIPAA 配置的条件，您可以使用[托管设置](#deploy-managed-settings)来阻止云提供商、网关以及通过 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 设置的凭据。

### 更新 Claude Code 和 Claude Desktop

HIPAA 配置要求 Claude Code v2.1.285 或更高版本，以及 Claude Desktop v2.19675.0 或更高版本。如果您的组织同时使用终端和 [Claude Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)，请同时更新两者。

要查看已安装的 Claude Code 版本，请在终端中运行以下命令。该命令在 Bash、Zsh 和 PowerShell 中相同：

```bash theme={null}
claude --version
```

受支持的安装会输出 `2.1.285 (Claude Code)` 或更高的版本号。

要查看已安装的 Claude Desktop 版本，请参阅[检查您的版本](https://code.claude.com/docs/zh-CN/desktop.md#check-your-version)。

#### 开发人员在旧版本上会看到什么

对于具有 HIPAA 配置的组织，Anthropic 的服务器会拒绝来自低于最低版本的请求。Anthropic 会随时间提高最低版本。

| 应用 | 开发人员在旧版本上会看到的内容 |
| :- | :- |
| Claude Code | 每个请求都会失败，并显示 [`API Error`](https://code.claude.com/docs/zh-CN/errors#claude-code-does-not-support-this-model)，其中会注明最低版本以及开发人员当前使用的版本 |
| Claude Desktop | 一个 **Update required** 对话框，提示开发人员更新 Claude Desktop 才能继续使用 **Code** 标签页 |

要让开发人员保持使用受支持的版本，请[保持 Claude Code 为最新版本](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)。对于 Claude Desktop，请参阅[更新 Claude Desktop](https://claude.com/docs/cowork/hipaa-setup#update-claude-desktop)。

### 允许网络访问

请通过您的代理和防火墙允许下表中的主机，使用 HTTPS 端口 443。请允许整个主机，而不是单个路径。

| 主机 | 用途 |
| :- | :- |
| `api.anthropic.com` | Claude API 请求、遥测，以及告知 Claude Code HIPAA 配置已开启的组织策略 |
| `claude.ai`、`claude.com`、`platform.claude.com` | 登录和令牌刷新 |
| `sso.claude.com` | 登录（当您的组织使用单点登录时） |
| `downloads.claude.ai` | 原生安装程序及其更新 |
| `mcp-proxy.anthropic.com` | [来自 claude.ai 的连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai) |

此表列出了终端中原生安装的 Claude Code 进行登录、运行和更新所需的主机。其余主机列在以下页面中：

* **其他安装方式和可选功能**：[网络访问要求](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements)列出了 npm 和 Homebrew 安装检查更新时使用的主机，以及插件安装等功能所需的主机
* **Code 标签页和 Cowork**：[Desktop 网络访问要求](https://code.claude.com/docs/zh-CN/desktop.md#network-access-requirements)列出了 Claude Desktop 所需的其他主机
* **检查 TLS 的代理**：[自定义 CA 证书](https://code.claude.com/docs/zh-CN/network-config.md#custom-ca-certificates)说明了如何信任您代理的证书

只要代理能够访问表中的主机，通过企业 HTTPS 代理的会话仍然符合 HIPAA 配置的条件。

Claude Code 通过从 `api.anthropic.com` 获取您组织的策略来得知您的组织具有 HIPAA 配置，获取时机为启动时，以及会话使用期间大约每小时一次。该策略记录了您组织的 HIPAA 状态及由此产生的功能限制。

要检查某台计算机是否已获取策略，请参阅[在计算机上确认配置](#confirm-the-configuration-on-a-computer)。

### 部署托管设置

您可以使用[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)引导开发人员使用 Claude Enterprise 账户登录、阻止云提供商和网关，并设置每台计算机保留本地会话数据的天数。无论 HIPAA 配置是否生效，这些设置都会生效。

本节中的设置是我们推荐作为起点的示例。您的组织有责任确定其自身环境的需求，并确认其配置满足这些需求。

以下示例设置了四个键，您可以将它们添加到组织部署的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#choose-a-delivery-mechanism)中：

```json theme={null}
{
  "forceLoginMethod": "claudeai",
  "forceLoginOrgUUID": "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx",
  "allowedProviders": ["anthropic"],
  "cleanupPeriodDays": 30
}
```

如需包含沙箱隔离、网络允许列表、凭据保护和本地数据保留的更完整 `managed-settings.json`，请参阅[设置示例仓库](https://github.com/anthropics/claude-code/tree/main/examples/settings)中的 `settings-hipaa.json` 和 `README-hipaa.md`。

如果开发人员将运行云端会话，请让 Owner 在[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中设置其策略，因为您部署到计算机上的托管设置不会作用于云端会话。请包含您托管设置文件中的键。

#### 每个键的作用

下表显示了每个键应设置的值，以及 Claude Code 对其强制执行的内容。

| 键 | 设置值 | Claude Code 强制执行的内容 |
| :- | :- | :- |
| [`forceLoginMethod`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginmethod) | `"claudeai"` | Claude Code 引导开发人员使用 claude.ai 登录，而不是 Claude Console |
| [`forceLoginOrgUUID`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginorguuid) | 您的组织 ID，[Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 可以从 [claude.ai 管理设置](https://claude.ai/admin-settings/organization)中复制 | 当 claude.ai 登录属于其他组织时，Claude Code 会在启动时退出 |
| [`allowedProviders`](https://code.claude.com/docs/zh-CN/settings-reference#allowedproviders) | `["anthropic"]` | Claude Code 拒绝在云提供商或网关上启动 |
| [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays) | 您的记录策略允许计算机保留会话数据的天数 | 每台计算机在相同天数后删除旧的会话数据 |

> [!WARNING]
>
> 部署前请检查 `forceLoginOrgUUID` 的值。如果它与您的组织 ID 不匹配，则每个使用 claude.ai 账户登录的开发人员在启动 Claude Code 时都会退出。

HIPAA 配置不限制 `cleanupPeriodDays`，因此开发人员可以在自己的设置中提高该值。当您在托管设置中设置它时，Claude Code 会忽略开发人员的值。

设置 `forceLoginMethod` 或 `forceLoginOrgUUID` 后，Claude Code 还会拒绝使用 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 进行身份验证的会话。

#### 确认设置已加载

在已具有这些设置的计算机上，运行 `claude`，使用 Claude Enterprise 账户登录，然后输入 `/status`。`Setting sources` 行会列出 `Enterprise managed settings`，后跟括号中的来源，例如 `(file)`，并且 `Allowed providers` 行显示为 `Anthropic API (managed allowedProviders)`。如果 `Setting sources` 中未列出它，或者缺少 `Allowed providers` 行，请参阅[检查策略是否生效](https://code.claude.com/docs/zh-CN/managed-settings.md#check-that-a-policy-is-in-force)。

#### 托管设置键无法阻止的会话

即使部署了这些键，某些会话仍可能在没有 HIPAA 配置的情况下运行：

* **Claude Console 登录和联合凭据**：`forceLoginOrgUUID` 仅检查 claude.ai 登录。[将登录限制为您的组织](https://code.claude.com/docs/zh-CN/authentication.md#restrict-login-to-your-organization)列出了 Claude Code 对每种登录路径和凭据检查的内容。
* **服务器托管设置**：如果您的组织还使用[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)，请让 Owner 在其中添加相同的键。[Claude Code 如何组合托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)说明了哪个来源生效。
* **低于 v2.1.285 的版本**：这些版本会忽略 `allowedProviders`，因此仍可能在云提供商或网关上启动。要让 v2.1.163 至 v2.1.284 拒绝启动，您可以在与[示例键](#deploy-managed-settings)相同的托管设置中添加值为 `"2.1.285"` 的 [`requiredMinimumVersion`](https://code.claude.com/docs/zh-CN/settings-reference#requiredminimumversion)。v2.1.163 之前的版本既会忽略 `allowedProviders`，也会忽略 `requiredMinimumVersion`，因此请[更新这些计算机](#update-claude-code-and-claude-desktop)。

要了解您的 BAA 是否涵盖在没有 HIPAA 配置的情况下运行的会话，请参阅 [Unified Claude Coverage for HIPAA customers](https://support.claude.com/en/articles/17318731)。

### 限制 Claude Desktop 登录

如果开发人员使用 Claude Desktop 的 Code 标签页，还需按照[将登录限制为您的组织](https://code.claude.com/docs/zh-CN/desktop.md#restrict-sign-in-to-your-organization)中的说明，在 Claude Desktop 策略中设置 `forceLoginOrgUUID`。如果您仅在 Claude Code 的托管设置中设置它，则已在 Claude Desktop 中使用 Claude API 密钥或 Claude Console 账户的开发人员仍可继续使用它运行 Code 标签页会话。

## 在计算机上确认配置

在为您的组织应用配置后，请在一台托管计算机上运行此检查。

此检查仅确认本地会话，并且在早期（本地模式）配置和统一配置下显示相同的结果。要检查是否已应用统一配置，请参阅[检查已应用的配置](#check-which-configuration-is-applied)。

**1. 重新启动 Claude Code**

退出所有正在运行的会话，打开终端，然后运行 `claude`。正在使用中的会话无需重新启动，会在大约一小时内获取配置。重新启动时，Claude Code 会立即获取配置。

**2. 检查启动通知**

确认 Claude Code 启动时输出 `Per your organization's policy, some features are limited · /status for details`。

**3. 检查页脚**

确认输入框下方页脚的右侧出现 `HIPAA configured` 标签。在 v2.1.286 之前，该标签显示为 `HIPAA`。

**4. 运行 /status**

在输入框中输入 `/status`。确认 **Status** 标签页的 `Organization configuration` 行中列出了 `HIPAA`。

**5. 检查 Claude Desktop**

应用 HIPAA 配置可能会为您的组织关闭 Code 选项卡。如果开发人员使用 Code 选项卡，请让 Owner 确保 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code) 中的 **Desktop** 开关处于打开状态。关于 Cowork，请参阅[在 Claude Desktop 中确认 HIPAA 配置](https://claude.com/docs/cowork/hipaa-setup#confirm-the-hipaa-configuration-in-claude-desktop)。

重新加载 Claude Desktop 或重新登录。确认标题栏显示 **HIPAA configured** 标签。在 Mac 上，需要打开侧边栏才能看到它。

如果 `/status` 中缺少 `HIPAA`，请按顺序检查以下原因：

1. **账户或连接方式错误**：确认 `/status` 在 `Organization` 行显示您的组织，并且未显示 `API provider` 或 `Anthropic base URL` 行。[检查开发人员的登录和连接方式](#check-how-developers-sign-in-and-connect)列出了哪些登录和连接方式不符合配置条件。
2. **策略获取被阻止**：在 `/status` 中查找 `Organization policy` 行，该行会给出原因。在会话之外，运行 `claude doctor` 并查看同一行，该行会说明 Claude Code 从何处加载了策略或策略未加载的原因。请通过您的代理允许 `api.anthropic.com`，然后重新启动 Claude Code。
3. **配置尚未应用**：询问 Primary Owner 是否已应用配置。

## HIPAA 配置下的云端会话和 Remote Control

将统一 HIPAA 配置应用到您的组织后，Owner 可以启用云端会话、云端定时任务和 Remote Control。

### 检查已应用的配置

要了解统一配置是否已应用，请 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 打开 [**Organization settings > Data and privacy**](https://claude.ai/admin-settings/data-privacy-controls)，查看 **HIPAA configuration** 行下方的内容：

* **带有勾选标记且没有按钮的 Unified HIPAA configuration 行**：表示已应用。
* **标题以 HIPAA configuration 结尾且带有 Apply 按钮的行**：表示尚未应用。只有 Primary Owner 可以应用该配置，且应用后无法撤销。如果该按钮对 Primary Owner 显示为灰色，请让其将鼠标悬停在按钮上查看原因。
* **仅显示 Apply HIPAA configuration 的按钮**：统一配置尚未应用，且点击该按钮并不会应用它。请联系您的 Anthropic 客户团队；如果您没有客户团队，请联系 [Anthropic 支持](https://support.claude.com)。
* **以上情况都不是**：请向您的客户团队或 Anthropic 支持询问是否已应用。

### 应用统一配置会带来哪些变化

应用该配置可能会关闭云端会话、云端定时任务和 Remote Control。其中已经启用且可供成员使用的功能可能会保持启用状态。应用后，请检查这三个开关，并关闭您的策略不允许的任何功能：

* **Cloud sessions** 和 **Remote Control**：位于 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code)
* **Scheduled tasks**：位于 [**Organization settings > Capabilities > Automation**](https://claude.ai/admin-settings/capabilities)

应用该配置还会更改 GitHub 和网络访问：

* **GitHub**：[**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中的内置 GitHub 集成会被关闭，因此开发人员无法连接 github.com 账户。云端会话和云端定时任务仍可使用开发人员在您应用配置之前连接的账户进行克隆和获取。如果 [Claude GitHub App](https://github.com/apps/claude) 有权访问您组织[关联的 GitHub 账户](https://code.claude.com/docs/zh-CN/admin-setup.md#connected-github-accounts)中的非公开仓库，它们还可以推送到这些仓库。
* **网络出站**：除非 Owner 已接受网络出站的条款且该接受已有记录，否则网络出站会被关闭。如果网络出站保持启用，请查看 [**Organization settings > Capabilities**](https://claude.ai/admin-settings/capabilities) 中 **Allow network egress** 下的各行，因为个人环境中的会话会使用它们。

在应用配置之前或刚刚应用之后启动的会话和定时运行不会被停止。它们可能会保留之前的网络访问权限。

> [!WARNING]
>
> 如果您的组织为 Claude Code 启用了[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)，应用统一 HIPAA 配置也会终止零数据保留，且此操作无法撤销。

### 启用云端会话和 Remote Control

请与 Owner 一起按顺序完成本节中的步骤。仅启用您的策略允许的功能。在应用配置后至少等待 1 小时。在这一小时内，**Data and privacy** 页面上的 **Unified HIPAA configuration** 行会显示等待何时结束。

如果您的组织为 Claude Code 启用了零数据保留，Anthropic 会自动将其关闭，通常在您应用配置后约一小时完成。在此之前，云端会话、云端定时任务和 Remote Control 仍不可用，该行会显示 **Cloud features aren't available yet**，而不是结束时间。请在该消息消失后再开始执行这些步骤。如果在您应用配置一天后该消息仍然存在，请联系您的 Anthropic 客户团队。

#### 启用功能开关

[等待结束后](#turn-on-cloud-sessions-and-remote-control)，请 Owner 前往 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code) 并启用 **Cloud sessions**。然后，如有需要，启用 **Remote Control**，它需要先启用云端会话。

#### 决定 GitHub 和网络访问

在决定 GitHub 和网络访问之前，请先审查您自己的网络策略。两者都可能为云端会话打开出站路径，而您的 BAA 不涵盖通过它们流出的数据。如果您让 GitHub 保持关闭，会话[仍可使用开发人员在您应用配置之前连接的 GitHub 账户](#what-applying-the-unified-configuration-changes)。跳过接下来四个步骤中您不需要的任何步骤。

**1. 检查保持启用的网络出站**

如果 [**Organization settings > Capabilities**](https://claude.ai/admin-settings/capabilities) 中的 **Allow network egress** 保持启用，请将其关闭或更改您不再需要的行。个人环境中的会话以及聊天和 Cowork 中的代码执行会使用这些行。

**2. 如需 GitHub，请重新启用**

如果开发人员需要连接 github.com 账户，请在 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中重新启用 GitHub 并接受通知。

**3. 如果会话需要推送，请关联您的 GitHub 组织**

如需让会话推送到尚未关联的 GitHub 组织，请在 **Connectors** 下启用 GitHub 的同时，在 [**Organization settings > Git providers**](https://claude.ai/admin-settings/source-control) 中关联该组织。建立关联的人必须是该 GitHub 组织的所有者。该 GitHub 组织需要安装 Claude GitHub App，并授予其访问会话所推送的每个仓库的权限。

**4. 如果会话需要更多域名，请允许它们**

如果云端会话需要访问某个域名（例如包注册表），请让 Owner 按照[统一 HIPAA 配置下的网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access-with-the-unified-hipaa-configuration)进行操作。

#### 将权限添加到自定义角色

如果您的组织使用[自定义角色](https://support.claude.com/en/articles/13930452)，请在 [**Organization settings > Roles**](https://claude.ai/admin-settings/roles) 中添加相应权限，以便拥有这些角色的成员可以使用这些功能。Remote Control 同时需要云端会话权限和 **Claude Code remote control** 权限。定时任务有其单独的权限。

#### 决定定时任务

只要 **Scheduled tasks** 开关处于启用状态，开发人员的云端定时任务就会运行，即使 **Cloud sessions** 已关闭也是如此。在开关关闭期间到期的任何任务都会运行一次，时间在您启用开关后的几秒到大约一小时之间。

在 [**Organization settings > Capabilities > Automation**](https://claude.ai/admin-settings/capabilities) 中设置 **Scheduled tasks** 开关：

* **如果您需要[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)**：将其启用
* **否则**：确保其处于关闭状态

如果 **Scheduled tasks** 开关处于启用状态，请立即要求开发人员[检查其云端定时任务](https://code.claude.com/docs/zh-CN/routines.md#edit-and-control-scheduled-tasks)，并暂停或删除他们不再需要的任务。每位开发人员只能看到自己的任务，且仅在开关启用时才能看到。在网页端，任务列表还需要启用 **Cloud sessions**。

#### 更新托管设置并重启 Claude Code

要允许 Remote Control，如果您的托管设置中将 [`disableRemoteControl`](https://code.claude.com/docs/zh-CN/settings-reference#disableremotecontrol) 设置为 `true`（如 [`settings-hipaa.json` 示例](https://github.com/anthropics/claude-code/tree/main/examples/settings)中那样），请将其移除。如果您已将该键复制到服务器托管设置中，也请从那里移除。

完成后，请开发人员重启 Claude Code，以使其应用这些更改。

### 开发人员在云端会话中会看到什么

即使 Owner 启用了云端会话，以下限制仍然适用：

| 开发人员注意到的情况 | 原因 |
| :- | :- |
| 推送到 github.com 仓库被拒绝 | 该仓库是公开的，或者您的组织在 **Git providers** 下关联的 Claude GitHub App 安装均未涵盖该仓库 |
| 云端会话无法访问某个域名 | Owner 设置云端会话可以访问哪些域名。请按确切名称[请求 Owner 允许该域名](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access-with-the-unified-hipaa-configuration)。云端会话会跳过通配符条目和内部名称，例如以 `.internal` 或 `.local` 结尾的名称 |
| `claude --cloud` 拒绝上传本地仓库 | 上传本地仓库功能已关闭。要从 GitHub 启动会话，开发人员如果尚未[连接 GitHub](https://code.claude.com/docs/zh-CN/web-quickstart.md#connect-github)，需要先进行连接，这需要 Owner [启用 GitHub](#decide-on-github-and-network-access)。然后在该仓库上安装 Claude GitHub App 并推送分支 |
| `/web-setup` 不可用 | Quick setup 已关闭。开发人员改为在浏览器中连接 GitHub |
| WebFetch 工具不可用 | WebFetch 在云端会话中同样处于关闭状态 |
| [`/big-bets`](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#big-bets)、[Code Review](https://code.claude.com/docs/zh-CN/code-review.md)、[ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md) 和[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)不可用 | 没有任何设置可以启用它们 |
| 无法共享云端会话 | 会话共享处于关闭状态，直到 Owner 在 [**Organization settings > Data and privacy**](https://claude.ai/admin-settings/data-privacy-controls) 中启用 **Share cloud sessions** |

## 开发人员在 Claude Code 中会看到什么

应用 HIPAA 配置后，部分 Claude Code 功能会在终端中关闭或表现不同。下表列出了开发者最可能向您询问的变化。对于早期配置，[HIPAA 功能可用性表](https://support.claude.com/en/articles/8114513-business-associate-agreements-baa-for-commercial-customers)列出了 Claude Code 和 Cowork 的功能，包括 Owner 可以重新启用的功能。对于统一配置，请参阅 [Unified Claude Coverage for HIPAA customers](https://support.claude.com/en/articles/17318731)。

| 开发人员注意到的情况 | 原因 |
| :- | :- |
| WebFetch 工具不可用 | WebFetch 已关闭。网页搜索仍然可用 |
| `--cloud`、`/teleport` 和 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 被拒绝 | [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)和 Remote Control 已关闭。应用[统一 HIPAA 配置](#cloud-sessions-and-remote-control-under-the-hipaa-configuration)后，Owner 可以启用它们 |
| `/feedback` 和 `/bug` 不可用 | 反馈提交已关闭 |
| Claude 无法发布 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) | Artifact 发布已关闭 |
| 读取 `ANTHROPIC_API_KEY` 的 MCP 服务器或 hook 无法再进行身份验证 | Claude Code 会从其启动的进程中[移除 Anthropic 凭据](#anthropic-credentials-in-commands-hooks-and-mcp-servers) |
| 通过 `/login` 切换到其他组织后限制仍然存在 | HIPAA 状态会一直持续到 Claude Code 重新启动 |

### 命令、hook 和 MCP 服务器中的 Anthropic 凭据

应用 HIPAA 配置后，Claude Code 会从其启动的 shell 命令、hook 和 MCP 服务器的环境中移除其用于访问 Anthropic 的凭据，例如 `ANTHROPIC_API_KEY` 和 `ANTHROPIC_AUTH_TOKEN`。

HIPAA 配置不会移除云提供商或 GitHub 凭据，因此推送到 GitHub 或调用其他服务的命令仍然可以使用该开发人员的访问权限正常工作。您与 Anthropic 签订的 BAA 不涵盖发送到这些位置的数据。有关合格服务的完整列表，请参阅[实施指南](https://trust.anthropic.com/resources?s=l1wrssd9hsbi4gak0tp5a6\&name=%5Banthropic%5D-hipaa-ready-offering-implementation-guide)。

## 限制 Claude Code 可以从开发者计算机访问的内容

默认情况下，Claude Code 在开发者计算机上启动的程序可以访问开发者能够访问的相同文件和服务。

这些程序包括：

* Claude 运行的 shell 命令
* hook 和本地 MCP 服务器，包括来自插件的那些
* [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 启动的程序

当您[阻止某个连接器](https://code.claude.com/docs/zh-CN/mcp.md#organization-controls-on-connector-tools)时，以及在 [WebFetch 关闭](https://code.claude.com/docs/zh-CN/tools-reference.md#webfetch-availability)期间，这些程序仍保留开发者的访问权限。例如，在您阻止 Slack 连接器后，Claude 无法使用该连接器，但 shell 命令或 hook 仍然可以连接到 Slack。

要限制运行的内容以及 shell 命令可以连接的主机，请在[托管设置](#deploy-managed-settings)中设置以下限制：

| 要限制的内容 | 设置 |
| :- | :- |
| Claude 运行哪些命令 | [权限规则](https://code.claude.com/docs/zh-CN/permissions.md#managed-settings) |
| 沙箱中的 shell 命令连接到哪些主机 | [强制 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md#enforce-sandboxing-with-managed-settings)，并配合[锁定的允许主机列表](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md#keep-developers-from-widening-the-policy) |
| 开发者及其插件添加的 hook 和 mod | [`allowManagedHooksOnly`](https://code.claude.com/docs/zh-CN/settings-reference#allowmanagedhooksonly) 键。设置该键后，请查看[仍会运行的内容](https://code.claude.com/docs/zh-CN/settings-reference.md#what-runs-under-allowmanagedhooksonly) |
| 加载哪些 MCP 服务器 | [托管 MCP 配置](https://code.claude.com/docs/zh-CN/managed-mcp.md)，例如服务器允许列表 |
| 开发者从何处安装插件 | [市场允许列表或拒绝列表](https://code.claude.com/docs/zh-CN/plugins/org.md#restrict-what-users-can-install) |

阻止连接器或强制使用沙箱会留下如下漏洞：

* **自带 MCP 服务器的插件**：阻止连接器不会阻止为同一服务自带服务器的插件。要阻止这些插件，请在您安装到每台计算机上的托管设置中[限制 MCP 服务器](https://code.claude.com/docs/zh-CN/managed-mcp.md#policy-based-control-with-allowlists-and-denylists)。
* **沙箱之外的程序**：hook、本地 MCP 服务器和 mod [在沙箱之外运行](https://code.claude.com/docs/zh-CN/sandbox-reference.md#what-runs-outside-the-sandbox)，并且默认情况下开发者可以将命令排除在沙箱之外。Bash 沙箱隔离[不是安全边界](https://code.claude.com/docs/zh-CN/sandboxing.md)。

要限制在开发者计算机上运行的其他任何内容，请使用您的设备管理和防火墙工具。

## 管理本地会话数据

Claude Code（本地模式）和 Cowork（本地模式）会在每位开发人员的计算机上存储会话数据。保护和删除这些数据是您组织的责任。

本节仅涵盖计算机上的数据。云端会话存储在 Anthropic 的服务器上。[Remote Control 会话记录](https://code.claude.com/docs/zh-CN/remote-control.md)既存储在这些服务器上，也存储在计算机上。请参阅[数据使用](https://code.claude.com/docs/zh-CN/data-usage.md)。

### Claude Code 数据

[应用程序数据](https://code.claude.com/docs/zh-CN/claude-directory.md#application-data)列出了 Claude Code（本地模式）在计算机上存储的内容、其保留清理在 `cleanupPeriodDays` 之后删除的内容，以及在有人删除之前一直保留的内容。该页面还说明了在已应用 HIPAA 配置的组织中有何不同。

保留清理仅在有人启动 Claude Code 时运行，因此无人启动 Claude Code 的计算机会保留其数据。

### Code 标签页数据

Code 标签页将数据存储在以下位置：

* **会话记录**：位于 `~/.claude/projects/`，与终端会话记录存放在一起。[自动清理](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)说明了保留清理何时删除它们。
* **Claude Desktop 数据文件夹**：在 macOS 上为 `~/Library/Application Support/Claude`。在 Windows 上为 `%APPDATA%\Claude`，对于从 Anthropic 下载的安装程序则为 `%LOCALAPPDATA%\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Claude`，因此请同时检查两者。应用 HIPAA 配置后，Claude Desktop 会删除不活动时间超过 `cleanupPeriodDays` 的本地 Code 标签页会话，包括已加星标的会话。它仅在运行时执行删除。Claude Desktop 会以下列方式之一处理已删除会话的 worktree：
  * **没有未提交的更改、会话未加星标或固定，且没有其他会话正在使用该 worktree**：Claude Desktop 会移除该 worktree
  * **其他任何情况**：worktree 保留在计算机上

在 Windows 上，`~` 表示 `%USERPROFILE%`。

### Cowork 数据

[管理每台计算机上的 Cowork 数据](https://claude.com/docs/cowork/hipaa-setup#manage-cowork-data-on-each-computer)列出了 Cowork（本地模式）存储数据的位置以及 Claude Desktop 删除的内容。

### 立即删除会话数据

如果贵组织需要在[保留清理](#claude-code-data)删除开发者的会话数据之前将其移除，您可以使用 [`claude purge`](https://code.claude.com/docs/zh-CN/claude-directory#clear-local-data) 命令移除其中的大部分数据。

清除操作会删除以下数据：

* `~/.claude/projects/` 中的会话记录和自动记忆
* `~/.claude/` 中 `tasks/`、`debug/` 和 `file-history/` 文件夹内的条目
* `~/.claude/history.jsonl` 中的提示词历史记录
* `~/.claude.json` 中的项目条目

在清除之前，请以该开发者身份登录计算机，完全退出 Claude Desktop，并退出在终端或编辑器中运行的每个 Claude Code 会话。在终端中仍处于打开状态的会话里输入的新提示词会在清除之后被保存。

在开发者使用 Claude Code 的每个环境中（例如 Windows 和 WSL），运行以下命令以停止[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#manage-sessions-from-the-shell)，然后清除数据：

```bash theme={null}
claude daemon stop --any
claude purge --all --yes
```

如需先查看删除计划并进行确认，请省略 `--yes` 标志。

> [!NOTE]
>
> `claude purge` 命令需要 Claude Code v2.1.288 或更高版本。在 v2.1.126 至 v2.1.287 版本上，请将第二条命令替换为 `claude project purge --all --yes`。

清除操作会保留其他可能包含会话内容的数据，因此还请检查以下位置：

* **`~/.claude/jobs/` 中的后台会话文件夹**：为每个会话运行 [`claude rm <id>`](https://code.claude.com/docs/zh-CN/agent-view#manage-sessions-from-the-shell)，其中 `<id>` 是文件夹的名称。如果 Claude Code [拒绝删除该会话](https://code.claude.com/docs/zh-CN/agent-view.md#delete-a-session-after-claude-code-refuses)，其文件夹将保留。
* **Claude Desktop 数据文件夹和 Cowork 数据**：有关其位置，请参阅 [Code 标签页数据](#code-tab-data)和 [Cowork 数据](#cowork-data)。
* **其他路径，例如 `~/.claude/paste-cache/` 中粘贴的文本**：[清除本地数据](https://code.claude.com/docs/zh-CN/claude-directory.md#clear-local-data)列出了您可以自行删除的路径。

如需彻底清理计算机（例如在重新分配之前），请[擦除该计算机](#offboard-a-developer)。

### 开发人员离职处理

移除开发人员的席位或账户不会删除其计算机上的任何内容，`/logout` 也不会删除会话数据。要移除所有数据，您可以使用设备管理工具擦除计算机。

## 相关资源

* [为 HIPAA 就绪组织设置 Cowork（本地模式）](https://claude.com/docs/cowork/hipaa-setup)
* [部署托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)
* [HIPAA 设置示例](https://github.com/anthropics/claude-code/tree/main/examples/settings)
* [企业网络配置](https://code.claude.com/docs/zh-CN/network-config.md)
* [零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)
* [法律与合规](https://code.claude.com/docs/zh-CN/legal-and-compliance.md)
* [数据使用](https://code.claude.com/docs/zh-CN/data-usage.md)
