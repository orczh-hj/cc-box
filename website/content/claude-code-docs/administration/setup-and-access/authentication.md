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

# 身份验证

> 登录 Claude Code 并为个人、团队和组织配置身份验证。

Claude Code 支持多种身份验证方法，具体取决于您的设置。个人用户可以使用 claude.ai 账户登录，而团队可以使用 Claude for Teams 或 Enterprise、Claude Console 或云提供商（如 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry）。

## 登录 Claude Code

[安装 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#install-claude-code) 后，在终端中运行 `claude`。Claude Code 首次启动时会打开浏览器窗口供您登录，但以下这类情况除外，此时可以跳过登录提示：

* **API 密钥**：您已设置 `ANTHROPIC_API_KEY` 环境变量，并在 Claude Code 询问是否使用该密钥时予以批准
* **之前已登录**：您在首次会话之前已在 shell 中运行过 [`claude auth login`](https://code.claude.com/docs/zh-CN/cli-reference#cli-commands)，或者您重建了一个将凭据保存在[卷](https://code.claude.com/docs/zh-CN/devcontainer.md#persist-authentication-and-settings-across-rebuilds)中的开发容器。如果仍然看到登录提示，请[查看可能的原因](#login-prompt-still-appears-after-an-earlier-sign-in)。

如果浏览器没有自动打开，请按 `c` 将登录 URL 复制到剪贴板，然后将其粘贴到浏览器中。

如果登录后浏览器显示登录代码而不是重定向回来，请在终端的 `Paste code here if prompted` 提示处粘贴该代码。

登录完成后，终端会显示 `Login successful`，并提示您按 `Enter` 继续。

您可以使用以下任一账户类型进行身份验证：

* **Claude Pro、Max 或 Ultra 订阅**：使用您的 claude.ai 账户登录。请在 [claude.com/pricing](https://claude.com/pricing?utm_source=claude_code\&utm_medium=docs\&utm_content=authentication_pro_max) 订阅。
* **Claude for Teams 或 Enterprise**：使用团队管理员邀请您加入的 claude.ai 账户登录。
* **Claude Console**：使用您的 [Console 凭据](#claude-console-authentication)登录。您可以在[创建 API 密钥](#sign-in-without-an-api-key)或不创建 API 密钥的情况下登录。
* **云提供商**：如果您使用 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 或 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md)，请在运行 `claude` 之前设置所需的环境变量。您也可以在登录提示处选择 **3rd-party platform**，这会启动 Bedrock 和 Agent Platform 的交互式设置向导。
* **Cloud gateway**：如果您的组织运行自托管的 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway)，请通过 `/login` 或[从 VS Code](https://code.claude.com/docs/zh-CN/vs-code.md#sign-in-to-a-claude-apps-gateway) 使用企业 SSO 登录。
* **Enterprise Admin Console**：如果 Owner 已为您组织的提供商或网关[开启此登录方式](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#turn-on-sign-in-from-claude-code)，请在 shell 中运行 `claude auth login`，然后在浏览器中选择您的组织。要进行确认，请在终端中查找 `Signed in to the organization`。有关所需的 Claude Code 版本，请参阅[开始之前](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#before-you-start)。

管理员可以指定开发人员使用的登录方式，并要求 claude.ai 登录必须属于特定组织；请参阅[将登录限制为您的组织](#restrict-login-to-your-organization)。

要注销并重新进行身份验证，请在 Claude Code 输入框中输入 `/logout`。注销还会重置您的首次启动设置状态，因此下次运行 `claude` 时，它会再次引导您完成登录和设置。

如果您在登录时遇到问题，请参阅[身份验证故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#login-and-authentication)。

### 之前已登录但仍出现登录提示

如果您之前已登录，但首次启动设置显示了登录提示而不是[跳过它](#log-in-to-claude-code)，请检查以下可能的原因：

* **登录已过期**：您之前的登录已过期，且 Claude Code 无法刷新。请在提示处重新登录。
* **登录限制为特定组织**：管理员在托管设置中设置了 [`forceLoginOrgUUID`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginorguuid)，以[要求从特定组织登录](#restrict-login-to-your-organization)。无论您的账户是否属于这些组织，都会出现该提示。请使用属于所需组织的账户登录。如果您没有此类账户，请让管理员将您添加进去。
* **要求的登录方式**：您的登录类型不符合设置文件中 [`forceLoginMethod`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginmethod) 的要求。设置为 `"claudeai"` 时，之前通过 Claude Console 登录获得的 API 密钥不算作现有登录。设置为 `"console"` 时，claude.ai 账户不算作现有登录。请使用该设置所指定类型的账户登录。
* **旧版本**：在 v2.1.290 之前，无论您是否已登录，设置期间都会出现该提示。请[更新 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code) 以跳过它。

### 使用多个账户登录

要同时保持多个账户的登录状态（例如工作账户和个人账户），请为每个账户提供单独的配置目录。启动 `claude` 时，将 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars#variables) 环境变量设置为您要使用的账户所对应的目录。每个目录都有自己的设置、会话历史记录以及 claude.ai 登录或 API 密钥。例如，在 Bash 或 Zsh 中，将以下别名添加到 `~/.bashrc` 或 `~/.zshrc`，这样 `claude-work` 使用您的工作账户，而 `claude` 保留您的个人账户：

```bash theme={null}
alias claude-work='CLAUDE_CONFIG_DIR=~/.claude-work claude'
```

打开新终端并首次运行 `claude-work` 后，Claude Code 会引导您为新目录完成登录和设置。对于[不使用 API 密钥](#sign-in-without-an-api-key)的两个 Claude Console 登录，单独的目录无法将它们区分开，因为 Claude Code 将此类登录存储在配置目录之外。

## 设置团队身份验证

对于团队和组织，您可以通过以下方式之一配置 Claude Code 访问：

* [Claude for Teams 或 Enterprise](#claude-for-teams-or-enterprise)，推荐用于大多数团队
* [Claude Console](#claude-console-authentication)
* [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway)，一个自托管网关，使用您的 IdP 让开发人员登录，并将推理路由到您配置的云提供商
* [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)
* [Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md)
* [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md)

### Claude for Teams 或 Enterprise

[Claude for Teams](https://claude.com/pricing?utm_source=claude_code\&utm_medium=docs\&utm_content=authentication_teams#team-&-enterprise) 和 [Claude for Enterprise](https://anthropic.com/contact-sales?utm_source=claude_code\&utm_medium=docs\&utm_content=authentication_enterprise) 为使用 Claude Code 的组织提供最佳体验。团队成员可以访问 Claude Code 和网络版 Claude，具有集中式计费和团队管理。

* **Claude for Teams**：自助服务计划，具有协作功能、管理工具、SSO、计费管理和 [服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)，用于组织范围的 Claude Code 配置。最适合较小的团队。
* **Claude for Enterprise**：添加域名捕获、基于角色的权限和合规性 API。最适合具有安全和合规性要求的大型组织。

**1. 订阅**

订阅 [Claude for Teams](https://claude.com/pricing?utm_source=claude_code\&utm_medium=docs\&utm_content=authentication_teams_step#team-&-enterprise) 或联系销售部门了解 [Claude for Enterprise](https://anthropic.com/contact-sales?utm_source=claude_code\&utm_medium=docs\&utm_content=authentication_enterprise_step)。

**2. 邀请团队成员**

从管理员仪表板邀请团队成员。

**3. 安装并登录**

团队成员安装 Claude Code 并使用其 claude.ai 账户登录。

### Claude Console 身份验证

对于偏好基于 API 的计费的组织，您可以通过 Claude Console 设置访问权限。

**1. 创建或使用 Console 账户**

使用您现有的 Claude Console 账户或创建新账户。

**2. 添加用户**

您可以通过以下任一方法添加用户：

* 从 Console 的 Members 页面 [platform.claude.com/settings/members](https://platform.claude.com/settings/members) 批量邀请用户：点击 **Invite to organization**
* [设置 SSO](https://support.claude.com/en/articles/13132885-setting-up-single-sign-on-sso)

**3. 分配角色**

邀请用户时，分配以下角色之一：

* **Claude Code** 角色：用户只能创建 Claude Code API 密钥
* **Developer** 角色：用户可以创建任何类型的 API 密钥

**4. 用户完成设置**

每个受邀用户需要：

* 接受 Console 邀请
* [检查系统要求](https://code.claude.com/docs/zh-CN/setup.md#system-requirements)
* [安装 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#install-claude-code)
* 使用 Console 账户凭据登录

#### 无需 API 密钥登录

您可以无需创建 API 密钥即可登录到您的 Console 账户，即使您的组织不允许开发人员创建 API 密钥。在 `/login` 提示符处选择 Anthropic Console 账户，Claude Code 会询问您想如何登录。需要 Claude Code v2.1.242 或更高版本。两种路由都会在浏览器中将您登录到 Console，但在 Claude Code 之后存储的内容不同：

* **Sign in with your Console account**，标记为 `(recommended)`：Claude Code 保留该登录的 OAuth 令牌，并将其存储为 [Anthropic 配置文件](#anthropic-profiles-and-federation-credentials)。它不创建 API 密钥
* **Create an API key**，标记为 `(legacy)`：Claude Code 为您创建 Console API 密钥，并将其与您的其他凭证一起存储

实际上，配置文件存储的是 OAuth 登录，而 API 密钥是静态凭据。Claude Code 会自动刷新配置文件的登录；刷新失败时，请求会失败并显示 [配置文件登录已过期错误](https://code.claude.com/docs/zh-CN/errors.md#anthropic-profile-login-expired)，直到您再次登录。

在以下情况下，您不会看到无密钥选项：

* 您针对云提供商运行，例如 [Amazon Bedrock、Google Cloud's Agent Platform 或 Microsoft Foundry](https://code.claude.com/docs/zh-CN/third-party-integrations.md) 或 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)
* 任何设置文件设置 [`forceLoginOrgUUID`](#restrict-login-to-your-organization)，或将 `forceLoginMethod` 设置为 `"claudeai"`
* 您从终端登录、`forceLoginMethod` 设置为 `"console"`，且没有任何设置文件设置 `forceLoginOrgUUID`，直到您在登录失败后从错误屏幕重试为止
* 您机器上存在托管设置源（例如托管设置文件、MDM 配置文件或缓存的服务器托管设置），但 Claude Code [无法读取它](https://code.claude.com/docs/zh-CN/managed-settings.md#invalid-entries-in-managed-settings)，且没有其他托管源提供策略

如果您的组织已[关闭无需 API 密钥的登录](#turn-off-sign-ins-without-an-api-key)，请在 `/login` 提示中选择 **Create an API key**。

在无密钥登录之前取消设置 `ANTHROPIC_API_KEY`。

无密钥登录后，您拥有配置文件而不是存储的 API 密钥：

* **它写入的配置文件**：Claude Code 写入由 `ANTHROPIC_PROFILE` 指定的配置文件，或您的活跃配置文件，或 `default`。如果该配置文件是联合配置文件，Claude Code 会拒绝登录而不是覆盖它
* **它将您登出的内容**：Claude Code 将您登出存储在机器上的任何 claude.ai 登录
* **如何撤销它**：运行 `/logout`，它会删除并撤销此登录写入的凭证

关于配置文件的所有其他内容都适用于此登录，包括它在您的其他凭证中的排名、您在 `/status` 中获得的 `Profile` 行，以及需要 claude.ai 登录的功能。请参阅 [Anthropic 配置文件和联合凭证](#anthropic-profiles-and-federation-credentials)。

#### 关闭无需 API 密钥的登录

您可以要求开发人员在使用 Console 登录 Claude Code 时使用 API 密钥。在您的 Claude Console 组织的 [Security](https://platform.claude.com/settings/security) 页面上，关闭 **Allow signing in to apps without an API key**。您需要在该组织中拥有 [Admin 角色](https://platform.claude.com/docs/en/manage-claude/admin-api#organization-roles-and-permissions)。

关闭之前，请为受其影响的开发人员做好准备：

* **使用 Console 登录 Claude Code 的开发人员**：在 Security 页面上，确认 **Allow creating new API keys** 设置已开启。为每位开发人员分配[可以创建 API 密钥的角色](#claude-console-authentication)。开发人员需要同时满足这两项，才能继续登录您的 Console 组织。
* **使用其他应用的人员**：他们将无法使用 [`ant auth login`](https://platform.claude.com/docs/en/cli-sdks-libraries/cli/authentication)，也无法使用 Console 账户登录 Claude Desktop。请让他们[在 `ant` 中使用 API 密钥](https://platform.claude.com/docs/en/cli-sdks-libraries/cli/authentication#api-key)，并[使用 API 密钥设置 Claude Desktop](https://claude.com/docs/third-party/claude-desktop/claude-api)。

关闭之后：

* **新登录**：开发人员在 `/login` 提示中选择 **Create an API key**，或在 VS Code 中选择会创建 API 密钥的选项。如果他们改为选择 **Sign in with your Console account**，登录会失败。他们可能会看到 `This organization doesn't allow signing in without an API key. Use an API key, or ask an admin.`
* **现有的[无需 API 密钥](#sign-in-without-an-api-key)登录**：大多数会在八小时内结束，但有些会持续更久。要更快地将开发人员切换到 API 密钥，请让他们使用 `/logout` 注销；如果该登录是由 `ant auth login` 创建的，则使用 `ant auth logout` 注销。然后他们运行 `/login` 并选择 **Create an API key**。

#### 在托管机器上停止提供无密钥登录

要让 Claude Code 停止提供 [无密钥登录](#sign-in-without-an-api-key)，请使用您的设备管理工具将 [托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md) 中的 [`forceLoginOrgUUID`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginorguuid) 部署到每位开发人员的机器上。将其设置为您的 [Console 组织 ID](https://platform.claude.com/settings/organization)。部署之前，请确保每位开发人员都拥有 [可以创建 API 密钥的角色](#claude-console-authentication)。部署之后，没有该角色的开发人员将无法在 `/login` 处登录 Console。

如果仅将 `forceLoginMethod` 设置为 `"console"`，开发人员可以重试失败的登录并选择无密钥选项。部署 `forceLoginOrgUUID` 后，登录屏幕会移除该选项，但开发人员仍可以使用他们已有的或通过 [`ant auth login`](https://platform.claude.com/docs/en/cli-sdks-libraries/cli/authentication) 创建的 [Anthropic 配置文件](#anthropic-profiles-and-federation-credentials)。部署之后，请在每台机器上按如下方式处理这些凭据和登录：

* **无密钥登录**：要将开发人员切换到 API 密钥，请让他们注销后再次登录 Console，这会创建密钥。对于无密钥登录，他们在 shell 中运行 `claude auth logout`。对于 `ant auth login` 配置文件，他们运行 `ant auth logout`。如果机器上同时存在配置文件和 API 密钥，Claude Code 会拒绝该会话，因此他们需要先注销。
* **环境和辅助程序凭据**：Claude Code 会拒绝使用 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 进行身份验证的会话，即使这些凭据由托管设置提供。请删除这些凭据，然后让开发人员运行 `/login` 以创建已保存的 API 密钥。
* **claude.ai 登录**：Claude Code 会 [拒绝登录](#restrict-login-to-your-organization) 到您未列出的组织，包括机器上已在使用的组织。要保留某个组织，请将其添加到 `forceLoginOrgUUID` 数组中。

### 云提供商身份验证

要在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 或 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 上设置团队，请按照相应提供商的设置页面操作。然后向您的用户提供[环境变量](https://code.claude.com/docs/zh-CN/env-vars.md#variables)以及生成云凭据的说明，并让他们[安装 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#install-claude-code)。

### 限制登录到您的组织

要求开发人员的 claude.ai 登录属于特定的 Anthropic 组织，请在 [托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md) 中设置 [`forceLoginMethod`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginmethod) 和 [`forceLoginOrgUUID`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginorguuid)。将 `forceLoginOrgUUID` 设置为您的组织 ID，该 ID 显示在 [claude.ai 管理员设置](https://claude.ai/admin-settings/organization) 中，适用于 Claude for Teams 或 Enterprise 组织。Claude Code 会为任何其他组织的 claude.ai 登录报告错误，如果使用中的 claude.ai 凭证属于未列出的组织，则在启动时退出。

如果您将 `forceLoginOrgUUID` 设置为单个 Console 组织 ID，Claude Code 会在 Claude Console 登录页面上预选该组织。您可以在 [platform.claude.com/settings/organization](https://platform.claude.com/settings/organization) 找到该 ID。

> [!NOTE]
>
> 启动时，Claude Code 不会检查已保存的 Console 凭据属于哪个组织。请勿依赖 `forceLoginOrgUUID` 来限制 Console 登录的组织。在您部署 `forceLoginMethod` 或 `forceLoginOrgUUID` 之后，已登录 Console 的开发者仍会保持登录状态。不过，在同时要求[网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)登录的机器上，或在选择了云提供商的会话中，已保存的 Console API 密钥可能会被阻止。

如果您在任何设置文件中设置 `forceLoginOrgUUID`，Claude Code 会停止在该文件适用的会话中提供 [无密钥 Console 登录](#sign-in-without-an-api-key)。要改为将开发人员定向到 claude.ai 登录，请将 `forceLoginMethod` 设置为 `"claudeai"`。

在 Claude Code v2.1.212 或更高版本上，此处列出的每个登录路径都应用 `forceLoginMethod`。在终端的交互式登录屏幕上（通过 `/login` 或首次运行入门到达），Claude Code 会预选 `claudeai` 或 `console` 方法。请勿依赖任一值来阻止该处的其他登录。

这些路径在 `forceLoginOrgUUID` 上有所不同：

* **终端、[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md) 和 Agent SDK 登录**：验证 claude.ai 账户登录的 `forceLoginOrgUUID`
* **`claude setup-token` 和 `/install-github-app`**：仅强制执行 `forceLoginMethod`，因此它们可以在不同的组织中铸造令牌
* **[网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 登录**：由 `forceLoginMethod: "gateway"` 选择而不是受其限制，并且不针对 Anthropic 组织进行身份验证，因此 `forceLoginOrgUUID` 不适用；使用您的网关身份提供商来限制访问

通过您的设备管理工具部署 `forceLoginMethod` 和 `forceLoginOrgUUID`。开发人员只有在通过您的组织身份验证之后才会收到 [服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)，因此您无法使用这些设置重定向首次登录。如果您还从 claude.ai 分发服务器托管设置，请在每个客户端都运行 v2.1.299 或更高版本之前，也在那里设置这两个设置项。有关此后在何处设置这些设置项以及应用哪个源的值，请参阅 [哪个托管源提供登录设置项](https://code.claude.com/docs/zh-CN/managed-settings.md#which-managed-source-supplies-login-keys)。

在 [网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 部署中，也要将 `forceLoginMethod` 和 `forceLoginOrgUUID` 保留在 [网关提供的设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#managed) 之外。

这些键还决定不使用登录凭证的会话是否可以启动。有关完整行为，请参阅设置参考中的 [`forceLoginOrgUUID`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginorguuid)。

* **使用 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 进行身份验证的会话**：在启动时被阻止。在 `forceLoginOrgUUID` 下，无法验证环境凭据的组织成员身份，在 `forceLoginMethod` 下，该凭据会代替所需的登录
* **云提供商会话，例如 Amazon Bedrock**：仅在 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 凭证，或由早期 Claude Console 登录保存的 API 密钥仍然存在于机器上时被阻止。删除它，会话就会启动。这些会话针对您的云提供商进行身份验证，其访问策略管理它们
* **[Anthropic 配置文件或联合凭证](#anthropic-profiles-and-federation-credentials)**：不被阻止，除非 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 凭证，或由早期 Claude Console 登录保存的 API 密钥也存在于机器上。这些键不检查配置文件属于哪个组织

### 限制机器可能使用的 API 提供商

[`allowedProviders`](https://code.claude.com/docs/zh-CN/settings-reference#allowedproviders) 在 [托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md) 中列出托管机器可能通过哪些服务访问 Claude，例如 Anthropic API、Amazon Bedrock 或 LLM 网关。它补充 `forceLoginMethod` 和 `forceLoginOrgUUID`，它们管理会话在与 Anthropic 通信时使用的账户。需要 Claude Code v2.1.285 或更高版本。

```json managed-settings.json theme={null}
{
  "forceLoginMethod": "claudeai",
  "forceLoginOrgUUID": ["xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"],
  "allowedProviders": ["anthropic", "bedrock"]
}
```

使用此文件，登录到您的 claude.ai 组织或为 Amazon Bedrock 配置的开发人员正常启动。为任何其他提供商设置的会话在启动时被拒绝，运行中切换到一个的会话在其下一个请求时被拒绝。[托管设置不允许此 API 提供商](https://code.claude.com/docs/zh-CN/errors.md#managed-settings-dont-allow-this-api-provider) 显示每条消息。

* **允许 LLM 网关或代理**：列出 `"customEndpoint"` 并在同一源的托管 `env` 块中设置网关的 URL。[设置参考](https://code.claude.com/docs/zh-CN/settings-reference.md#allowedproviders) 列出每个值并说明哪些端点变量需要托管 `env` 引脚。
* **在托管机器上部署**：将列表放在承载您的其余策略的托管源中。条目的 [范围说明](https://code.claude.com/docs/zh-CN/settings-reference.md#allowedproviders) 说明服务器托管列表如何与其结合。
* **仅服务器托管设置**：您仅在 [服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md) 中设置的列表仅到达获取您的组织设置的会话，因此将其视为您无法通过设备管理到达的机器的便利，而不是强制执行。[平台可用性](https://code.claude.com/docs/zh-CN/server-managed-settings.md#platform-availability) 列出哪些会话获取它们。

## 凭据管理

Claude Code 安全地管理您的身份验证凭证：

* **存储位置**：
  * 在 macOS 上，凭证存储在加密的 macOS Keychain 中。当 Keychain 拒绝写入时，例如在 SSH 会话中被锁定时，Claude Code 会改为将您的登录存储在 `~/.claude/.credentials.json` 中，文件模式为 `0600`，这与它在 Linux 上使用的存储相同。使用 Console 登录创建 API 密钥的操作会失败，直到 Keychain 可写。要将您的登录移回 Keychain，请按照[恢复步骤](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#not-logged-in-or-token-expired)进行操作。
  * 在 Linux 上，凭证存储在 `~/.claude/.credentials.json` 中，文件模式为 `0600`。
  * 在 Windows 上，凭证存储在 `%USERPROFILE%\.claude\.credentials.json` 中，并继承您的用户配置文件目录的访问控制，默认情况下将文件限制为您的用户帐户。
  * 如果您设置了 `CLAUDE_CONFIG_DIR` 环境变量，Claude Code 会将 `.credentials.json` 文件保存在该目录下，包括 macOS 回退写入的文件，并且还会将 macOS Keychain 条目绑定到该目录，因此使用不同 `CLAUDE_CONFIG_DIR` 的会话会读取不同的条目。
  * Claude Code 通过 `/login` 和 `/logout` 管理 `.credentials.json`。要通过自定义 API 端点路由请求，请改为设置 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 环境变量。
* **支持的身份验证类型**：claude.ai 凭证、Claude API 凭证、Microsoft Foundry Auth、Bedrock Auth、Vertex Auth、Anthropic 配置文件和 [Workload Identity Federation](https://platform.claude.com/docs/en/manage-claude/workload-identity-federation) 凭证，以及 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话令牌。
* **自定义凭证脚本**：配置 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 设置以运行返回 API 密钥的 shell 脚本。
* **刷新间隔**：请参阅 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 了解 Claude Code 重新运行助手的情况。
* **缓慢助手通知**：如果 `apiKeyHelper` 返回密钥需要超过 10 秒，Claude Code 会在提示栏中显示警告通知，显示经过的时间。如果您经常看到此通知，请检查您的凭证脚本是否可以优化。
* **助手失败**：当脚本以错误退出、超时或不输出任何内容时，请求在三次尝试内失败，显示 [`Your apiKeyHelper script is failing`](https://code.claude.com/docs/zh-CN/errors#your-apikeyhelper-script-is-failing)。

`apiKeyHelper`、`ANTHROPIC_API_KEY` 和 `ANTHROPIC_AUTH_TOKEN` 适用于 CLI 和包装它的表面，包括 VS Code 扩展、Agent SDK 和 GitHub Actions。Claude Desktop 和云会话不会调用 `apiKeyHelper` 或读取这些环境变量：它们使用 OAuth，除了运行[第三方推理配置](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md#desktop-app)的桌面会话外，这些会话使用该配置的凭证进行身份验证。

### 检查存储的登录何时结束

要查看您正在使用的 claude.ai 登录何时结束，请在 shell 中运行 `claude auth status --text`。在 Claude Code v2.1.318 或更高版本中，查找以 `Sign-in` 开头的行：

```text theme={null}
Sign-in ends: between 2026-11-20 and 2026-11-23 (2026-11-23T17:04:11.000Z)
```

请在较早的日期之前，使用 `/login` 或 `claude auth login` 在浏览器中重新登录。使用 Claude Code 不会延长登录。如果该行显示 `any day now` 或 `may have ended`，请立即登录。对于其他凭据，或在日期未知时，不会显示该行。

当较晚的日期距今不足 10 天时，以文本输出运行的 `claude -p` 会在 stderr 上打印 `Warning: this sign-in`，因此请在较早的日期之前重新登录。

### 续期即将过期的登录

从您登录的[两个结束日期](#check-when-a-stored-login-ends)中较早的那个开始，Claude Code 会显示一条警告，文本类似于 `login expires in 3 days`。

运行 `/login` 以续期。该警告仅在 claude.ai 登录是活跃凭据时出现。

#### 登录过期之后

一旦存储的登录过期且无法刷新，请运行 `/login` 重新登录。在您重新登录之前，请求要么失败，要么使用您保存的其他凭据：

* **没有其他凭据**：模型请求会失败，显示 [`Login reached its time limit` 或 `Login expired`](https://code.claude.com/docs/zh-CN/errors#login-expired)。
* **有其他凭据**，例如 [`ant auth login` 配置文件](#anthropic-profiles-and-federation-credentials)：请求可以改用该凭据，费用计入其所属组织。

您可以在请求失败之前检查登录是否已过期：[`/status`](https://code.claude.com/docs/zh-CN/commands) 会显示 `Login` 行，内容为 `Expired — log in again`。

对于无人值守运行的会话，提前续期最为重要。登录过期后仍在运行的 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话会断开连接，直到您重新登录。如果您没有保存其他凭据，[agent view 中的后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)会停止进展。

### 身份验证优先级

当存在多个凭据时，Claude Code 按以下顺序选择一个。如果您的组织让您[使用公司帐户登录其 LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway-rollout.md#set-up-sign-in-with-company-accounts)，该登录将取代第 2 至第 7 项：

1. 云提供商凭证，当设置了 `CLAUDE_CODE_USE_BEDROCK`、`CLAUDE_CODE_USE_VERTEX` 或 `CLAUDE_CODE_USE_FOUNDRY` 时。有关设置，请参阅[第三方集成](https://code.claude.com/docs/zh-CN/third-party-integrations.md)。
2. `ANTHROPIC_AUTH_TOKEN` 环境变量。作为 `Authorization: Bearer` 标头发送。当通过[LLM 网关或代理](https://code.claude.com/docs/zh-CN/llm-gateway)进行路由时使用此选项，该网关或代理使用持有者令牌而不是 Anthropic API 密钥进行身份验证。
3. `ANTHROPIC_API_KEY` 环境变量。作为 `X-Api-Key` 标头发送。用于直接 Anthropic API 访问，使用来自 [Claude Console](https://platform.claude.com) 的密钥。在交互模式下，系统会提示您一次批准或拒绝该密钥，您的选择会被记住。要稍后更改它，请使用 `/config` 中的"Use custom API key"切换。该切换仅在 `ANTHROPIC_API_KEY` 在您的环境中设置时出现。在非交互模式（`-p`）下，当密钥存在时始终使用该密钥。
4. [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 脚本输出。用于动态或轮换凭证，例如从保管库获取的短期令牌。
5. `CLAUDE_CODE_OAUTH_TOKEN` 环境变量。由 [`claude setup-token`](#generate-a-long-lived-token) 生成的长期 OAuth 令牌。用于无法进行浏览器登录的 CI 管道和脚本。如果您在设置了该变量时运行 `/login`，Claude Code 会将当前会话切换到新登录。要在新会话中保留该登录，请从您的 shell 配置文件以及[可以设置该变量的设置文件](https://code.claude.com/docs/zh-CN/settings-reference.md#variables-claude-code-ignores-in-env)（例如您的用户设置）中删除该变量。
6. Anthropic 配置文件和联合凭证，即 `ant` CLI 和 Workload Identity Federation 使用的凭证。`ant auth login` 写入的配置文件仅在您在 `ANTHROPIC_PROFILE` 中指定它时才排在此处；否则它排在 `/login` 下方。请参阅 [Anthropic 配置文件和联合凭证](#anthropic-profiles-and-federation-credentials)。
7. 来自 `/login` 的订阅 OAuth 凭据。这是 Claude Pro、Max、Ultra、Team 和 Enterprise 用户的默认设置。

当您已登录 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 时，模型请求会使用网关令牌，而不是此列表中的凭据，即使设置了 `CLAUDE_CODE_USE_BEDROCK`、`CLAUDE_CODE_USE_VERTEX` 或 `CLAUDE_CODE_USE_FOUNDRY` 也是如此。

如果您的组织在 Enterprise Admin Console 中设置了您的提供商或网关，并且您[已登录该组织](#log-in-to-claude-code)，请改为参阅[您的请求去往何处](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#how-console-settings-reach-claude-code)。

当以下所有条件都成立时，您的会话仅使用网关登录：

* 您从终端或 IDE 启动会话
* 您的机器的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)将 [`forceLoginMethod`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginmethod) 设置为 `"gateway"`，或设置了 [`forceLoginGatewayUrl`](https://code.claude.com/docs/zh-CN/settings-reference#forcelogingatewayurl)
* 您没有通过 `CLAUDE_CODE_USE_BEDROCK` 或 `CLAUDE_CODE_USE_VERTEX` 等变量选择云提供商

当机器上仍存在其他凭据时您会看到什么，请参阅 [Administrator policy requires a Cloud gateway sign-in](https://code.claude.com/docs/zh-CN/errors.md#administrator-policy-requires-a-cloud-gateway-sign-in)。需要 Claude Code v2.1.261 或更高版本，或在仅设置 `forceLoginGatewayUrl` 的机器上需要 v2.1.265 或更高版本。

如果您有活跃的 Claude 订阅，但环境中也设置了 `ANTHROPIC_API_KEY`，Claude Code 会在您批准后使用 API 密钥。如果密钥属于已禁用或过期的组织，这可能会导致身份验证失败。

运行 `unset ANTHROPIC_API_KEY` 以回退到您的订阅，并检查 `/status` 以确认哪种方法处于活跃状态。当登录和 API 密钥都已配置时，`/status` 会标记未在使用的凭证。

[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md) 始终使用您的订阅凭证。如果您在云环境中设置 `ANTHROPIC_API_KEY` 或 `ANTHROPIC_AUTH_TOKEN`，它不会覆盖您的订阅凭证。

#### Anthropic 配置文件和联合凭证

配置文件是您的 [Anthropic 配置目录](https://platform.claude.com/docs/en/manage-claude/wif-reference#configuration-directory)中的命名凭证配置文件，在 macOS 和 Linux 上默认为 `~/.config/anthropic`，在 Windows 上为 `%APPDATA%\Anthropic`。当您为 [Workload Identity Federation (WIF)](https://platform.claude.com/docs/en/manage-claude/workload-identity-federation) 设置配置文件时，其身份验证模式为 `oidc_federation`，或当 [`ant auth login`](https://platform.claude.com/docs/en/cli-sdks-libraries/cli/authentication) 写入它或您[在没有 API 密钥的情况下登录到 Console 帐户](#sign-in-without-an-api-key)时为 `user_oauth`。

Claude Code 不在 [bare 模式](https://code.claude.com/docs/zh-CN/headless.md#start-faster-with-bare-mode)、Claude Desktop 或云端会话中读取配置文件或联合变量。在这些会话中，`/status` 不显示 `Profile` 行。在会读取它们的情况下，Claude Code 按此顺序检查三个源，并在第一个已设置的源处停止。

| 源 | 设置者 | 相对于 claude.ai 登录 |
| :- | :- | :- |
| 命名配置文件 | `ANTHROPIC_PROFILE` | 上方，无论配置文件具有什么身份验证模式 |
| 联合变量 | `ANTHROPIC_FEDERATION_RULE_ID` 和 `ANTHROPIC_ORGANIZATION_ID`，两者都设置 | 上方 |
| 活跃配置文件 | 您的配置目录中的 [`active_config` 文件](https://platform.claude.com/docs/en/manage-claude/wif-reference#active-profile)，或名为 `default` 的配置文件 | 当其身份验证模式为 `oidc_federation` 时在上方；当其身份验证模式为 `user_oauth` 时在仍然有效的 claude.ai 登录下方 |

如果 `/login` 保存了 API 密钥且未设置 `CI`，Claude Code 会使用该密钥，而不使用上述任何源。要删除它，请[运行 `/logout`](https://code.claude.com/docs/zh-CN/troubleshoot-install#not-logged-in-or-token-expired)。

对于联合变量，Claude Code 还会在交换您的身份令牌时读取 [WIF 参考](https://platform.claude.com/docs/en/manage-claude/wif-reference#environment-variables)中的其他变量，例如 `ANTHROPIC_IDENTITY_TOKEN_FILE`。对于配置文件格式，请参阅 [WIF 参考](https://platform.claude.com/docs/en/manage-claude/wif-reference#profile-configuration-file)。

要确认 Claude Code 选择了哪个源，请运行 `/status`。`Profile` 行用源名称代替 `Login method` 行。当配置文件是正在使用的凭证时，`Organization` 和 `Email` 行显示其帐户。

当 `user_oauth` 配置文件的登录已过期且 Claude Code 无法续期时，请求会失败，显示 [Anthropic 配置文件登录已过期](https://code.claude.com/docs/zh-CN/errors.md#anthropic-profile-login-expired)。

需要您的 claude.ai 登录的功能，例如 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)和 [`/schedule`](https://code.claude.com/docs/zh-CN/routines)，在选择这些源之一时不可用。要停止 Claude Code 选择源：

* **命名配置文件或联合变量**：取消设置 `ANTHROPIC_PROFILE`，或取消设置任一联合变量
* **活跃配置文件**：对于通过[在没有 API 密钥的情况下登录到 Console 帐户](#sign-in-without-an-api-key)写入当前凭证的 `user_oauth` 配置文件运行 `/logout`，对于 `ant auth login` 写入当前凭证的配置文件运行 `ant auth logout`，或对于任一身份验证模式从您的配置目录中的 `configs/` 删除配置文件的文件

### 生成长期令牌

对于 CI 管道、脚本或其他不可用交互式浏览器登录的环境，使用 `claude setup-token` 生成一年期 OAuth 令牌：

```bash theme={null}
claude setup-token
```

该命令会打开与 `/login` 相同的浏览器授权流程，在您在浏览器中批准访问后，令牌会打印到终端。它不会将令牌保存在任何地方；复制它并将其设置为 `CLAUDE_CODE_OAUTH_TOKEN` 环境变量，无论您想在何处进行身份验证：

> [tab] macOS, Linux, WSL
>
> ```bash theme={null}
> export CLAUDE_CODE_OAUTH_TOKEN=your-token
> ```

> [tab] Windows PowerShell
>
> ```powershell theme={null}
> $env:CLAUDE_CODE_OAUTH_TOKEN = "your-token"
> ```

> [tab] Windows CMD
>
> ```batch theme={null}
> set CLAUDE_CODE_OAUTH_TOKEN=your-token
> ```

此令牌使用您的 Claude 订阅进行身份验证，需要 Pro、Max、Ultra、Team 或 Enterprise 套餐。它无法建立 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话或获取 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)。您在本地配置的 MCP 服务器仍然有效。

[bare 模式](https://code.claude.com/docs/zh-CN/headless.md#start-faster-with-bare-mode)不读取 `CLAUDE_CODE_OAUTH_TOKEN`。如果您的脚本传递 `--bare`，请改用 `ANTHROPIC_API_KEY` 或 `apiKeyHelper` 进行身份验证。
