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

# 配置云环境

> 为 Claude Code 云端会话配置云环境：网络访问级别、环境变量、设置脚本和环境缓存。

> [!NOTE]
>
> 云环境适用于[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，这些会话在 Pro、Max、Ultra 和 Team 套餐上可用，也适用于拥有[包含 Claude Code 的席位](https://support.claude.com/en/articles/11845131-use-claude-code-with-your-team-or-enterprise-plan)的 Enterprise 用户。

每个[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)都在云环境中运行。您可以配置环境以允许或拒绝[网络访问](#access-levels)、为会话[设置环境变量](#set-environment-variables)、存储[网络密钥](#add-network-secrets)，以及在 Claude 开始工作前运行[设置脚本](#setup-scripts)。

相同的环境适用于您启动云端会话的任何地方：

* [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)
* [Claude 移动应用](https://code.claude.com/docs/zh-CN/mobile.md)
* 浏览器中的 [claude.ai/code](https://claude.ai/code)
* 终端中搭配 [`claude --cloud`](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#from-terminal-to-cloud)
* [云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)
* [Claude Tag](https://claude.com/docs/claude-tag/overview)

这些使用入口中的每一个也可以路由到[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)。[可用性和限制](https://code.claude.com/docs/zh-CN/self-hosted-environments#availability-and-limitations)介绍了在其中运行的 Claude Tag 会话需要满足哪些条件才能使用 [Claude Tag 捆绑包](https://claude.com/docs/claude-tag/concepts/glossary#bundle)。

> [!NOTE]
>
> [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话将网页和移动界面连接到您自己机器上的会话，该会话使用您机器的网络和文件，而不是云环境。要选择 Claude Tag 频道使用的环境，请参阅[设置 Claude Tag 频道使用的环境](#set-the-environment-a-claude-tag-channel-uses)。

## Default 环境

如果您还没有环境，引导设置会为您设置 **Default** 环境，除非您的组织已[关闭个人环境](#if-your-organization-turned-off-personal-environments)。具体方式取决于您在哪里进行引导：

* **CLI 流程**：Claude Code 会尝试为您创建 **Default**，例如在 `/web-setup` 发送您的令牌之后
* **Pro、Max 和 Ultra 上的网页引导**：自动为您提供 **Default**
* **Team 和 Enterprise 上的网页引导**：在某些组织中，claude.ai/code 会为您创建 **Default**。如果您看到的是 **Create your first cloud environment** 表单，请保持表单的默认值并点击 **Create & finish** 按钮，以创建相同的 **Default** 环境

**Default** 本身不带有任何配置：

* [**Limited** 网络访问](#access-levels)：会话可以访问包注册表和其他[允许列表中的域](#default-allowed-domains)。
* 无其他配置：**Default** 不定义任何环境变量或设置脚本，因此会话只以[预安装的工具](#installed-tools)开始。

只有 **Default** 可用时，每个会话都在其中运行。当您有多个环境时，会话会按界面选择一个：

* 在 Desktop 应用、移动应用和 claude.ai/code 上，您自己启动的会话使用[选择器](#configure-your-environment)中显示的环境。当您尚未选择时，Owner 设置的[组织默认值](#organization-shared-environments)会填入选择。[项目](https://code.claude.com/docs/zh-CN/claude-projects.md#project-settings-reference)中的线程则改用项目设置中设置的环境。
* 从 CLI，Claude Code 使用您的 [`/remote-env` 选择](#select-an-environment-from-the-cli)，或在您的列表中有一个 Anthropic 托管环境时回退到该环境，否则回退到您列表中第一个不是桥接环境的环境。桥接环境是 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 注册的条目，用于代表您自己的机器而不是云环境。对于[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)，在[分派会话](https://code.claude.com/docs/zh-CN/self-hosted-environments-testing.md#run-the-test-loop)时使用其 `ccpool_` ID 传递 `--environment <environment-id>` 会覆盖该调用的 `/remote-env` 选择和回退。Claude Code 拒绝传递给该标志的 Anthropic 托管 `env_` ID，因此请使用 `/remote-env` 来定位这些。该标志需要 Claude Code v2.1.224 或更高版本。

当默认环境不够用时，请配置环境：当 Claude 需要访问[默认允许列表](#default-allowed-domains)之外的域、需要为其会话设置环境变量，或需要在开始工作前安装依赖项时。

## 配置您的环境

在 [claude.ai/code](https://claude.ai/code) 上启动新会话的页面中，通过消息框下方的环境选择器添加、编辑和归档环境。要进入该页面，请完成[网页入门引导](https://code.claude.com/docs/zh-CN/web-quickstart.md)。对于桌面应用，请参阅[云端会话](https://code.claude.com/docs/zh-CN/desktop.md#cloud-sessions)。您创建的环境是您账户的个人环境；由 Owner 创建的[共享环境](#organization-shared-environments)会与它们一起出现在选择器中。查看[已安装的工具](#installed-tools)，了解无需任何配置即可使用的工具。

选择器仅在您发送新会话的第一条消息之前显示。要编辑您自己正在运行的云端会话的环境，请打开顶部会话标题后的 **⋯** 菜单，然后选择 **Edit environment**。

**1. 打开环境选择器**

在新会话页面上，选择消息框下方行中的第一个控件。

**2. 添加或编辑环境**

菜单在何处列出您的环境，取决于消息框在您屏幕上的位置：

* **位于窗口中间**：打开 **Environments** 子菜单。要找到 **Default** 环境，请在第一个菜单顶部的搜索字段中输入其名称
* **位于其他任何位置**：在 **Cloud** 标题下查看。要查看长列表的其余部分，请选择 **More** 行

然后添加或编辑环境：

* **添加环境**：选择 **New environment** 以打开 **New environment** 对话框。填写表单并选择 **Add environment**。随后您的新会话将使用您添加的环境。
* **编辑环境**：悬停在该环境的行上，然后选择其右侧出现的设置图标以打开其对话框。

当您添加环境或编辑您自己的环境时，选择对话框中的 [**Network access**](#network-access)、[**Setup script**](#add-a-setup-script) 或 [**Environment variables**](#set-environment-variables) 行以打开相应设置。完成最后一项更改后，对于新环境请使用 **Add environment** 保存，对于现有环境请使用 **Save changes** 保存。要将 API 密钥存储在会话之外，请参阅[添加网络机密](#add-network-secrets)。

### 使用 Claude 设置环境

要让 Claude 为环境建议设置，请在 **New environment** 对话框中选择 **Set up with Claude** 按钮，然后发送预填的消息。要更改个人环境，请在使用该环境的云端会话中向 Claude 提出要求。

例如，以下提示词请求访问包注册表：

```text theme={null}
构建无法访问我们的包注册表。请更新此环境，使其能够访问。
```

Claude 会在卡片上显示其建议。当您接受该卡片时，会将其中的设置保存到环境中。请先检查这些设置，包括任何以 root 身份运行的[设置脚本](#setup-scripts)。如果卡片中包含您不希望[被 Claude 的命令读取](#set-environment-variables)的密钥、令牌或密码，请拒绝该卡片。

如果 Claude 要求提供密钥，请在 claude.ai/code 上 Claude 显示的表单中输入，这会将其保存为[网络机密](#add-network-secrets)。请勿将其粘贴到消息中。

### 设置环境变量

环境变量使用 `.env` 格式，每行一个 `KEY=value` 对。普通值不需要引号，如果您用匹配的一对引号括住一个值，引号不会成为该值的一部分。跨越多行或包含 `#` 的值需要加引号：在未加引号的值中，`#` 会开始注释，该行的其余部分会被丢弃。

以下示例定义了三个变量。

```text theme={null}
NODE_ENV=development
LOG_LEVEL=debug
DATABASE_URL=postgres://localhost:5432/myapp
```

会话会将环境中的值读入普通环境变量，供 Claude 运行的命令读取，但存在例外，例如：

* **`OTEL_*` 变量**：Claude Code 保留这些变量用于其自己的[遥测导出](https://code.claude.com/docs/zh-CN/monitoring-usage.md#telemetry-from-cloud-sessions-and-claude-tag)
* **模型提供商凭据**：Anthropic 托管的环境不会将 `ANTHROPIC_API_KEY` 等变量提供给命令

编辑、添加或删除变量后，Anthropic 托管环境中的现有会话会保持它最后读取的值，直到其 VM 被恢复或重建：

* **恢复**：VM [在空闲时暂停](#time-limits)后，您发送一条消息
* **重建**：暂停的 VM 已被[回收](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#environment-expired)后，您重新打开会话

要立即使用新值，请启动一个新会话，或要求 Claude 在它运行的命令上设置该值，例如 `LOG_LEVEL=trace npm test`。

云端会话在启动时也会自行设置一些变量。对于 [`CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`](https://code.claude.com/docs/zh-CN/env-vars)，会话设置的值会覆盖您在这里添加的值，因此在这里添加该键没有效果。

使用该环境的任何人都可以读取这些值。在 Anthropic 托管的环境中，对于 Agent 代理可以附加到请求中的密钥，请改用[网络机密](#add-network-secrets)。[永远不会获得机密的请求](#requests-that-never-get-the-credential)在该处列出。

### 添加网络机密

网络机密是您存储在云环境中的 API 密钥或令牌，使 Claude 可以调用该 API。密钥存储在会话的 VM 之外，每个请求离开 VM 后，Anthropic 的 Agent 代理会将密钥添加到发往您所列主机的请求中。会话可以使用该密钥，如果 API 在响应中重复该密钥，会话还可以读取它，因此请保存范围尽可能窄的密钥。

网络机密适用于 Pro、Max、Ultra、Team 和 Enterprise 套餐。

#### 要求

以下要求决定您是否可以添加机密，以及添加后 Agent 代理是否可以使用它：

* **角色**：在 Team 和 Enterprise 套餐上，如果您在 claude.ai 组织中拥有管理员（Admin）或用户（User）角色，则以下限制适用：
  * **您自己的环境**：**Add secret** 按钮会打开一个[简化表单](#add-a-secret-without-the-role)
  * **共享环境**：请让 Owner 添加机密。Owner 从管理设置中[添加和删除其机密](#add-a-credential)
* **环境类型**：Anthropic 托管的云环境。[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)没有网络机密
* **API 可达性**：API 接受来自互联网的连接，因为请求从 Anthropic 的网络发出
* **加密密钥**：如果您的组织使用客户管理的加密密钥，则无法保存网络机密

#### 添加机密

机密需要逐个添加。要更改机密的主机，请将其删除后重新添加。

要向[共享环境](#organization-shared-environments)添加机密，请从[管理设置](https://claude.ai/admin-settings)中的 **Cloud environments** 页面打开该环境进行编辑，选择其 **Network secrets** 行，然后从步骤 2 继续。如果您在 Team 或 Enterprise 套餐上拥有[管理员（Admin）或用户（User）角色](#requirements)，请在您自己的环境中执行步骤 1，然后[填写简化表单](#add-a-secret-without-the-role)。

**1. 打开环境的网络机密**

在 [claude.ai/code](https://claude.ai/code) [打开环境进行编辑](#configure-your-environment)。在 **Edit cloud environment** 对话框中，选择 **Network secrets** 行。您会看到环境中已有的机密，每个机密都附有其适用的主机。

**2. 添加机密**

选择 **Add secret** 并填写表单。对于在请求头中传输的 API 密钥，保留默认的 **Secret type**，即 **Bearer**，并填写以下字段：

* **Allowed websites**：API 的主机，例如 `api.example.com`。前导 `*.` 匹配所有子域
* **Custom headers**：用于携带密钥的请求头占一行。该行默认以 `Authorization` 作为 **Header name**，以 `Bearer` 作为 **Prefix**；将密钥本身粘贴为 **Value**。对于接受裸值的请求头（如 `X-Api-Key`），请更改名称并清除前缀

对于以其他方式进行身份验证的 API，请选择不同的 **Secret type**。该列表与 [Claude Tag](https://claude.com/docs/claude-tag/overview)（适用于 Team 和 Enterprise 套餐的 Slack 集成）为[连接](https://claude.com/docs/claude-tag/admins/add-connections)提供的列表相同。

**3. 保存机密**

选择 **Add**。机密会连同其主机一起出现在列表中，无需点击对话框的 **Save changes** 按钮即已保存。保存后您无法再次查看该值。

要确认机密是否有效，请在该环境中启动会话并让 Claude 调用 API，例如使用 `curl`。API 的响应就如同请求中带有密钥一样，而密钥不会出现在会话的环境变量中。

如果机密列表将某个机密标记为 **Not sent**，其下方的说明会解释原因和处理方法。对于两个机密共用的主机，Agent 代理只会发送其中一个。

#### 使用管理员（Admin）或用户（User）角色添加机密

如果您在 Team 或 Enterprise 套餐上拥有[管理员（Admin）或用户（User）角色](#requirements)，**Add secret** 表单只接受针对一个主机的一个机密。

要添加机密，请按照以下步骤操作：

1. 选择您环境的 [**Network secrets** 行](#add-a-credential)
2. 选择 **Add secret** 按钮
3. 填写以下字段：
   * **Host**：获得该机密的唯一主机，例如 `api.example.com`。该表单不接受 `*.` 通配符
   * **Secret type**：对于在请求头中传输的密钥选择 **Token**，或选择 **Username and password**。对于令牌，请将密钥粘贴到 **Token** 字段中。对于 `Authorization` 以外的请求头（例如 `X-Api-Key`），请将 **Header** 更改为该请求头的名称
4. 选择表单中的 **Add secret** 按钮进行保存

#### 哪些请求会获得机密

当请求的主机与您在某个机密上列出的主机匹配时，Agent 代理会将该机密附加到请求中。即使环境的[网络访问级别](#access-levels)原本不允许访问这些主机，会话也可以访问它们，但[永远不会获得机密的主机](#requests-that-never-get-the-credential)除外。机密适用于该环境的会话，无论由谁启动。

应用[统一 HIPAA 配置](#network-access-with-the-unified-hipaa-configuration)后，Owner 必须先允许该主机。

> [!NOTE]
>
> 要随设置脚本的请求发送机密，请[在命令前加上 `with-network-secrets`](#use-an-api-key-in-a-setup-script)。

#### 永远不会获得机密的请求

Agent 代理永远不会将您添加的机密附加到以下请求：

* **GitHub**：[GitHub 代理](#github-proxy)会代为对发往 GitHub 的请求进行身份验证，因此您无需为其设置网络机密
* **Anthropic API 和公共包注册表**：`api.anthropic.com`、`registry.npmjs.org`、`jsr.io`、`npm.jsr.io`、`pypi.org`、`files.pythonhosted.org`、`index.crates.io` 和 `proxy.golang.org`。如果您的程序使用 Console API 密钥调用 Claude API，请参阅[修复被阻止的 Claude API 调用](#call-the-claude-api)
* **Claude Code 的遥测导出**：如果您的 OpenTelemetry 收集器需要凭据，请参阅[来自云端会话和 Claude Tag 的遥测](https://code.claude.com/docs/zh-CN/monitoring-usage.md#telemetry-from-cloud-sessions-and-claude-tag)

### 从 CLI 选择环境

在终端中运行 `/remote-env`，为您从 CLI 创建的云端会话（例如 [`claude --cloud`](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#from-terminal-to-cloud)）选择默认环境。该命令会打开现有环境的选择器，并将您的选择保存到[用户设置](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中的 `remote.defaultEnvironmentId` 键，因此它适用于您机器上的每个项目，直到您更改它为止，除非在更高优先级的[设置层级](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)（例如仓库的项目设置）中设置了相同的键。

[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments) ID 的形式为 `ccpool_...`，遵循更严格的来源规则。查看 [`remote.defaultEnvironmentId`](https://code.claude.com/docs/zh-CN/settings-reference#remote-defaultenvironmentid)，了解 Claude Code 会从哪些设置层级采用该值。

`/remote-env` 仅设置默认值：它不会启动会话，也不能添加或编辑环境。请从[环境选择器](#configure-your-environment)管理环境。

### 归档环境

在归档环境之前，请更新使用该环境的内容，包括：

* **定时任务**：将使用该环境的[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md#edit-and-control-scheduled-tasks)指向另一个环境，因为归档会关闭这些任务。
* **网络机密**：让使用该环境机密的正在运行的会话完成，因为归档可能会终止它们的访问。删除不再需要的机密，因为它们在归档后可能仍保持存储状态。
* **CLI 默认值**：如果您已通过 `/remote-env` 保存了该环境，请再次运行该命令以选择另一个环境。归档后，在您完成此操作之前，CLI 云端会话会在[备用环境](#the-default-environment)中启动。

要归档您创建的环境，请打开它进行编辑，然后选择 **Archive environment** 并确认。Owner 从[管理设置](https://claude.ai/admin-settings)中的 **Cloud environments** 页面归档[共享环境](#organization-shared-environments)。归档后，已经在该环境中运行的会话会继续运行。

环境对话框和 **Cloud environments** 页面都没有删除 Anthropic 托管环境的选项。Owner 可以从该页面删除[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)。

### 组织共享环境

在 Team 和 Enterprise 套餐上，Owner 可以创建与组织每个成员共享的云环境。同一角色管理 **Cloud environments** 管理页面上的其他所有内容，包括[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)；管理员（Admin）角色无法打开该页面。可以打开该页面的完整角色列表与[管理服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control)的角色列表相同。

共享环境可以出现在每个成员的[环境选择器](#configure-your-environment)中，因此团队可以统一使用一套配置。在那里选择共享环境的设置图标，即可查看其配置摘要。该摘要对每个成员（包括 Owner）都是只读的。

Owner 可以通过以下两种方式之一使环境对组织可用：

* **创建共享环境**：使用[管理设置](https://claude.ai/admin-settings)中的 **Cloud environments** 页面，Owner 也在该页面编辑和归档共享环境。每个共享环境都有一个名称、一个[网络访问级别](#access-levels)、`.env` 格式的[环境变量](#set-environment-variables)和一个[设置脚本](#setup-scripts)。
* **共享个人环境**：在环境选择器中打开您自己的某个环境（**Default** 除外）进行编辑，然后从 **Who can use it** 行共享它。环境会保留其 ID，因此已经使用它的会话和定时任务不受影响，每个成员随后都可以看到它并在其中启动会话。

Owner 在 [claude.ai/admin-settings/claude-code](https://claude.ai/admin-settings/claude-code) 单独选择组织的[默认环境](#the-default-environment)。

要让共享环境的会话使用 API 密钥，请在 **Cloud environments** 页面编辑该环境时添加[网络机密](#add-network-secrets)。请勿在其变量中包含机密信息，因为成员的会话会读取这些变量。

### 关闭个人环境

要限制成员在云端会话中可以执行的操作（例如其会话可以访问哪些域），请在您的[共享环境](#organization-shared-environments)上设置这些限制，然后关闭个人环境。个人环境是属于某一个人的 Anthropic 托管环境，例如其 [**Default** 环境](#the-default-environment)。关闭个人环境需要 Team 或 Enterprise 套餐以及 [Owner 角色](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control)。

在个人环境处于关闭状态期间，新会话、[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)的运行以及[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)线程都无法在个人环境中启动，包括 Owner 的个人环境。已经在个人环境中运行的会话可以继续运行，直到其进入[空闲](#time-limits)状态，之后将无法运行命令或访问其文件，因此请让所有人先推送他们的工作。

**1. 为成员设置环境**

在 [**Organization settings > Cloud environments**](https://claude.ai/admin-settings/cloud-environments) 中，添加或编辑共享环境。要限制其域，请[选择 **Limited** 并列出您允许的域](#allow-specific-domains)。如果您的组织可以使用[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)，您也可以改用自托管环境。

应用统一 HIPAA 配置后，请按照[在共享环境中允许域](#allow-a-domain-in-a-shared-environment)操作，因为共享环境不会获得您在 **Allow network egress** 下允许的域。

**2. 将其设为组织的默认环境**

在 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code) 中，在 **Default environment** 列表中选择该环境。没有默认环境时，您无法关闭个人环境。

**3. 关闭个人环境**

在 [**Organization settings > Cloud environments**](https://claude.ai/admin-settings/cloud-environments) 中，关闭 **Allow members to create personal environments** 开关。可能需要几分钟才能生效。

[Code Review](https://code.claude.com/docs/zh-CN/code-review.md)、[Cowork](https://claude.com/docs/cowork/overview) 以及未选择环境的项目仍可以在 Anthropic 管理的内置环境中运行，而不是在您的共享环境中运行。

#### 如果您的组织关闭了个人环境

如果您看到"Environments are managed by your organization"或"Your organization doesn't allow sessions in this environment"，可能是 Owner 关闭了个人环境。请为您的新会话、[定时任务](https://code.claude.com/docs/zh-CN/routines.md#edit-and-control-scheduled-tasks)和[项目](https://code.claude.com/docs/zh-CN/claude-projects.md#choose-an-environment-for-threads)选择[共享](#organization-shared-environments)环境或[自托管](https://code.claude.com/docs/zh-CN/self-hosted-environments)环境。在 CLI 中，请使用 [`/remote-env`](#select-an-environment-from-the-cli)。您的个人环境仍保存在 [**Settings > Code**](https://claude.ai/settings/claude-code#cloud-environments) 中。

### 设置 Claude Tag 频道使用的环境

要为 [Claude Tag](https://claude.com/docs/claude-tag/overview) 频道提供未[预安装](#installed-tools)的工具链，Owner 可以创建一个[共享环境](#organization-shared-environments)，并使用其[设置脚本](#setup-scripts)安装该工具链。

通过以下两种方式之一将频道指向某个环境：

* 在 [claude.ai/admin-settings/claude-code](https://claude.ai/admin-settings/claude-code) 将共享环境或自托管环境设置为组织的[默认环境](#the-default-environment)。
* 在 Claude Tag 管理设置中[将某个环境固定到频道](https://claude.com/docs/claude-tag/admins/troubleshooting#channel-sessions-use-the-wrong-environment-or-can%E2%80%99t-find-one)。

## 网络访问

每个环境都设置一个网络访问级别，控制其会话可以进行的出站连接。新环境默认为 **Limited** 并勾选 **Allow package managers**，因此其会话可以访问包注册表和其他[允许列表中的域](#default-allowed-domains)。如果您的组织已应用统一 HIPAA 配置，请先阅读[统一 HIPAA 配置下的网络访问](#network-access-with-the-unified-hipaa-configuration)。

要更改环境的网络访问，[打开它进行编辑](#configure-your-environment)并在对话框中使用 **Network access** 选择器。[共享环境](#organization-shared-environments)在那里以只读方式打开，因此 Owner 改为从[管理设置](https://claude.ai/admin-settings)中的 **Cloud environments** 页面更改其网络访问。打开选择器的控件出现在[Default 环境](#the-default-environment)下列出的应用使用入口上，以及[云端定时任务编辑器](https://code.claude.com/docs/zh-CN/routines.md#environments-and-network-access)中。

> [!NOTE]
>
> 在您自己的环境中，您启用的 MCP 连接器无需将其主机添加到 **Allowed domains** 字段即可工作，因为连接器流量通过 Anthropic 的服务器传输。关闭任何您不需要的连接器，以限制 Claude 可以访问的工具。
>
> 在设置为 **None** 的[共享环境](#organization-shared-environments)中，或者在曾经以 **Limited** 保存且清除了 **Allow package managers** 复选框的共享环境中，会话启动时可能不包含其主机未被列出的连接器。要保留成员在会话或定时任务上启用的连接器，Owner 需选择 **Limited**，并将该连接器服务器 URL 的主机添加到 **Allowed domains** 字段。之后启动的会话会获得该连接器。

当您更改 Anthropic 托管环境的网络访问时，对于 `curl` 等命令通过 [Agent 代理](#add-network-secrets)发送的请求，现有会话会在约一分钟内遵循新设置。如果在此之后请求仍被阻止，请启动新会话。

### 访问级别

**Network access** 字段在[环境对话框](#configure-your-environment)中采用以下三个级别之一：

| 级别 | 出站连接 |
| :- | :- |
| **None** | 通过会话的网络没有出站网络访问 |
| **Limited** | 勾选 **Allow package managers** 时，包含包注册表、GitHub 和云 SDK 的[默认允许列表](#default-allowed-domains)，以及您[列出的任何域](#allow-specific-domains)。请参阅[被阻止的请求是什么样子](https://code.claude.com/docs/zh-CN/errors.md#host-not-allowed-in-a-cloud-session)。 |
| **Full** | 任何域 |

无论您选择哪个级别，会话仍然可以访问这些，因为每一个都采用不经过会话的网络允许列表的路径：

* GitHub，通过其[单独的代理](#github-proxy)
* 您在自己的环境中启用的 [MCP 连接器](#network-access)，通过 Anthropic 的服务器
* 您在环境的[网络密钥](#add-network-secrets)上列出的主机，除了[永远不会获得该密钥的主机](#requests-that-never-get-the-credential)
  * 在应用了[统一 HIPAA 配置](#network-access-with-the-unified-hipaa-configuration)的情况下，Owner 必须先允许该主机
* 在统一 HIPAA 配置之外，您的组织在 [**Organization settings > Claude Tag**](https://claude.ai/admin-settings/claude-tag) 的 **Everywhere** 设置中允许的域，通过 [Agent 代理](#add-network-secrets)
* Anthropic API，用于 Claude Code 自己的请求，即使在 **None** 下也是如此，如[安全性和隔离](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#security-and-isolation)下所述
* Anthropic API，用于您的代码发出的调用，[被阻止的调用](#call-the-claude-api)除外

保存为 **Trusted** 或 **Custom** 的环境仍可访问相同的主机，并按以下方式打开：

* **保存为 Trusted**：以 **Limited** 打开，并勾选 **Allow package managers**
* **保存为 Custom**：以 **Limited** 打开，其 **Allowed domains** 列表和 **Allow package managers** 保持您的设置；如果列表包含单独的 `*`，则以 **Full** 打开

### 允许特定域

如果已应用统一 HIPAA 配置，请改为按照[统一 HIPAA 配置下的网络访问](#network-access-with-the-unified-hipaa-configuration)操作。

要允许不在[默认允许列表](#default-allowed-domains)中的域，请在环境的 **Network access** 选择器中选择 **Limited**，然后在 **Allowed domains** 字段中每行列出一个域。前导 `*.` 匹配每个子域。此示例允许内部项目可能需要的三个主机。

```text theme={null}
api.example.com
*.internal.example.com
registry.example.com
```

勾选 **Allow package managers** 时，此环境中的会话除了可以访问您列出的域之外，还可以访问[默认允许列表](#default-allowed-domains)。清除该复选框可排除默认允许列表。在共享环境中，清除该复选框[还可能导致连接器被移除](#network-access)。重新勾选可能无法将其恢复。有关不经过此允许列表的流量，请参阅[访问级别](#access-levels)。

如果您的组织使用 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md#availability)，会话读取 Artifact 时不需要在列表中包含 `*.frame.claudeusercontent.com`。当列表中没有该主机时，Claude Code 通过会话与 Anthropic 的连接读取 Artifact 内容。在两种情况下保留允许列表中的主机：

* **此环境中的会话打开另一个组织的公开 Artifact**：Claude Code 直接从主机获取这些 Artifact，因此将其添加到此列表。
* **您正在配置本地 CLI 或自托管运行器**：在该允许列表中保留主机。请参阅[网络访问要求](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements)和自托管[网络要求](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#network-requirements)。

在[统一 HIPAA 配置](#network-access-with-the-unified-hipaa-configuration)之外，每个环境都有自己的允许域列表。没有任何[服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)会将域添加到该列表。要为团队提供一个标准列表，Owner 可以创建一个具有 **Limited** 网络访问和该列表的[组织共享环境](#organization-shared-environments)。

要阻止成员使用自己的列表，Owner 可以[关闭个人环境](#turn-off-personal-environments)。

### 统一 HIPAA 配置下的网络访问

如果您的组织已应用[统一 HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md#cloud-sessions-and-remote-control-under-the-hipaa-configuration)，并且云端会话[无法访问某个域](https://code.claude.com/docs/zh-CN/errors.md#host-not-allowed-in-a-cloud-session)（例如包注册表），请让 Owner 允许该域。将该域、您的会话运行所在的环境以及下文中与之对应的操作步骤发送给 Owner。

要检查是否已应用该配置，请打开 **Default** 或其他个人环境的[环境对话框](#configure-your-environment)并选择 **Network access**。如果对话框显示 "Your organization's policy sets which domains cloud sessions can reach."，则表示已应用。

#### 为个人环境允许域

在应用了统一 HIPAA 配置的情况下，对于 **Default** 以及成员的其他个人环境中的会话，由 Owner 完成前两个步骤，由开发者完成第三个步骤：

**1. 启用网络出站**

前往 [**Organization settings > Capabilities**](https://claude.ai/admin-settings/capabilities)，打开 **Allow network egress** 开关，如果出现提示则接受。聊天和 Cowork 中的代码执行也可以访问您在其下允许的域。

开关一打开，之前保存的值就会重新生效，因此请立即检查下一步中的各行，并更改任何您不再需要的值。

**2. 允许域**

设置 **Allow network egress** 开关下方出现的各行：

* **Domain allowlist**：选择 **Package managers only** 以允许 npm、Yarn、PyPI 和 crates.io 注册表以及其他一些主机，例如 Ubuntu 的软件包归档和 `raw.githubusercontent.com`。会话不会获得完整的[默认允许列表](#default-allowed-domains)。选择 **None** 则仅允许 **Additional allowed domains** 下列出的主机。
* **Additional allowed domains**：按确切名称添加其他每个主机，例如 `registry.example.com`。云端会话会跳过通配符条目（例如 `*.example.com`）和内部名称（例如以 `.internal` 或 `.local` 结尾的名称）。

当 **Domain allowlist** 设置为 **All domains** 时，云端会话无法访问您在此处允许的任何域，因此请选择 **Package managers only** 或 **None**。更改后如果出现提示，请接受。

**3. 选择 Limited 并启动新会话**

在您的环境对话框中，在 **Network access** 选择器中选择 **Limited**，该选择器保持可用。然后保存并启动新会话。**Full** 无法保存，并且 Owner 仍需先允许[网络密钥](#add-network-secrets)的主机，会话才能访问该主机。

#### 在共享环境中允许域

[共享环境](#organization-shared-environments)中的会话不会获得为个人环境允许的域。在应用了统一 HIPAA 配置的情况下，要为某个共享环境中的会话允许域，Owner 需按以下步骤操作：

**1. 在共享环境中选择 Limited**

前往[管理设置](https://claude.ai/admin-settings)中的 **Cloud environments** 页面，打开该环境进行编辑。在 **Network access** 下选择 **Limited**。保持 **Organization settings > Capabilities** 中的 **Allow network egress** 不变。

**2. 允许域**

使用 **Limited** 下方出现的任一字段或两个字段：

* **Allow package managers**：勾选此项以允许 npm、Yarn、PyPI 和 crates.io 注册表以及其他一些主机，例如 Ubuntu 的软件包归档和 `raw.githubusercontent.com`。会话不会获得完整的[默认允许列表](#default-allowed-domains)。
* **Allowed domains**：按确切名称添加其他每个主机。

**3. 保存环境**

保存环境，如果出现提示则接受。即使所有内容都已设置好，也请仍然保存，因为在 Owner 于已应用统一 HIPAA 配置的情况下保存该环境之前，会话不会获得其任何域。

Owner 保存后，开发者在该共享环境中启动新会话。

### 修复被阻止的 Claude API 调用

从 2026 年 12 月 14 日当周开始，在 [网络访问](#access-levels) 为 **None** 或 **Limited** 的 Anthropic 托管会话中，您的代码使用其他组织的凭据发起的部分 Claude API 调用将会失败。由于会话在您的 claude.ai 组织中运行，您的 Claude Console API 密钥也会被视为其他组织的凭据。

被阻止的调用包括 Messages、Files 和 [Managed Agents](https://platform.claude.com/docs/en/managed-agents/overview) 请求，以及[定时任务触发器](https://code.claude.com/docs/zh-CN/routines.md#trigger-a-scheduled-task)。

使用 API 密钥时，大多数被阻止的调用会返回 HTTP 403 以及以下消息：

```text theme={null}
Access restricted by network policy. Contact IT Administrator.
```

文件上传和下载会返回 HTTP 404。某些 Managed Agents 错误以 `Requests sent from a sandbox with restricted network access` 或 `The organization that sent this request is not allowed from this sandbox` 开头。

要继续使用 Console API 密钥，请在您的机器上、CI 中或您的服务器上运行程序。如果程序必须在会话中运行，请改为参阅[允许来自其他组织的 API 密钥](#allow-keys-from-other-organizations)。

迁移程序后，从以下位置移除该密钥，使会话不再使用它：

* 环境的[变量](#set-environment-variables)和[设置脚本](#setup-scripts)。对于[共享环境](#organization-shared-environments)，请联系 Owner。
* 您的[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)的提示词
* 会话使用的 `.env` 文件和仓库

#### 允许来自其他组织的 API 密钥

如果您的程序必须在云端会话中运行，您可以为运行您会话的 claude.ai 组织启用 **Allow API keys and sign-ins from any organization** 设置。并非所有组织或产品都提供此设置。

如果您的程序会创建或更改 Managed Agents 资源，请跳过此设置，并在会话之外运行该程序。即使启用了此设置，其中许多请求仍会失败，例如发送会话事件或运行部署的请求。

> [!WARNING]
>
> 不建议启用此设置，因为组织中的每个人都会失去阻止其他组织凭据的安全保护。受影响的产品包括：
>
> * Claude Code 云端会话和云端定时任务
> * 由用户、计划或触发器启动的 [Cowork](https://claude.com/docs/cowork/overview) 云端会话
> * Slack 中的 [Claude Tag](https://claude.com/docs/claude-tag/overview)
> * Claude 聊天中的代码执行

从您套餐的 **Capabilities** 页面启用该设置：

* **Free、Pro、Max 和 Ultra**：前往 [**Settings > Capabilities**](https://claude.ai/settings/capabilities)
* **Team 和 Enterprise**：请 Owner 在 [**Organization settings > Capabilities**](https://claude.ai/admin-settings/capabilities) 中启用

等待约 15 分钟让设置生效，然后启动新会话。如果您无法启用该设置，或者调用仍然失败，请在会话之外运行该程序。

关闭该设置同样需要约 15 分钟。在此之前启动或恢复的会话可以继续使用其他组织的密钥，直到这些会话[停止](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#environment-expired)。

### 修复无法下载的 Go 模块

如果您的 Anthropic 托管环境的网络访问为 **Limited**，对于位于不太常见主机上的模块（例如 `go.example.com/mylib`），`go get` 可能会失败。您可能会看到如下错误：

* `unrecognized import path`
* `The egress proxy does not look this Go module up`

要修复这些错误，请将该模块的主机添加到 [**Allowed domains** 字段](#allow-specific-domains)以及 Go 的 `GOPRIVATE` 变量中。对于 `GOPRIVATE` 中的主机，Go 会跳过 `sum.golang.org` 验证，因此请仅添加您信任的主机。

要设置 `GOPRIVATE`，请将包含该模块主机的以下行添加到[设置脚本](#setup-scripts)中，放在任何下载模块的行之前：

```bash theme={null}
go env -w GOPRIVATE=go.example.com
```

多个主机之间用逗号分隔。如果您在[环境变量](#set-environment-variables)中设置了 `GOPRIVATE`，也请将这些主机添加到那里。

启动新会话以运行更新后的脚本，然后重试下载。

### GitHub 代理

在 Anthropic 托管的环境中，所有 GitHub 操作都经过专用代理，使您的真实 GitHub 凭据保留在会话的 VM 之外，独立于环境的[访问级别](#access-levels)。自托管环境中的会话使用您的部署提供的凭据进行 git 操作身份验证；[配置 git](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#configure-git)涵盖了选项，包括按会话生成的凭据和选择加入此同一代理。代理提供：

* **Git 凭据**：VM 内的 git 客户端使用范围受限的凭据，代理验证并将其交换为您的实际 GitHub 令牌。
* **API 请求**：来自内置 GitHub 工具的请求，以及来自 [`proxy-injected` 占位符](#work-with-github-issues-and-pull-requests)下的 `gh` 的请求，会在替换为您的真实凭据后发出。
* **推送限制**：代理会拒绝分支删除，以及推送分支以外的任何内容（例如标签）。它不限制推送可以更新哪些分支。如需限制，请在 GitHub 上使用分支保护规则或规则集。
* **仓库范围**：代理为附加到会话的仓库处理 GitHub API 请求。针对其他仓库的 API 请求会收到 403，其消息以 `GitHub access to` 开头并包含 `is not enabled for this session`。当仓库未附加时，您通过 `github.com/{owner}/{repo}/archive/` 或 `codeload.github.com` URL 获取的源代码归档也会收到相同的 403，即使是公开仓库也是如此。
* **GraphQL 限制**：代理会拒绝发往 GitHub GraphQL 端点的请求，返回 403，其消息以 `GitHub GraphQL is not available from Claude Code sessions` 开头，并指明 REST 回退方式 `gh api repos/{owner}/{repo}/...`。使用 GraphQL 的 `gh` 子命令（例如 `gh pr` 和 `gh issue`）也会收到相同的 403。无论您提供的凭据如何，限制都适用于通过代理的每个请求，因此您设置的 `GH_TOKEN` 会收到相同的 403。Claude 无法通过代理访问仅存在于 GraphQL 中的 GitHub API，例如 Projects v2。

来自公开仓库的已提交文件通过 `raw.githubusercontent.com` 到达，改由[安全代理](#security-proxy)处理。该域在[默认允许列表](#default-allowed-domains)中，因此只要环境的[网络访问](#access-levels)允许该列表，这些文件就保持可访问。

### 安全代理

Anthropic 托管环境中的云端会话在 HTTP/HTTPS 网络代理后面运行，用于安全和滥用防范目的。在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#default-deny-egress)中，出站流量改为通过您自己的网络边界离开。来自 Anthropic 托管会话的 VM 的出站互联网流量会经过此代理，它提供：

* 防范恶意请求
* 速率限制和滥用防范

在 Anthropic 托管的会话中，如果 `curl` 报告 `CONNECT tunnel failed, response 403` 或 Chrome 报告 `net::ERR_TUNNEL_CONNECTION_FAILED`，请检查[网络访问](#network-access)是否允许该主机。

## 云端会话中可用的内容

在 Anthropic 托管的环境中，每个会话都会获得一台运行 Ubuntu 24.04 的全新虚拟机 (VM)（x86\_64 架构），无论您自己的操作系统和 CPU 架构是什么，您的仓库已克隆，常见的工具链已预安装。当依赖提供预编译的二进制文件（例如具有本机扩展的 Ruby gem 或预构建的 Python wheel）时，请使用其 x86\_64 Linux 构建版本以匹配 VM。本节涵盖 Anthropic 托管的默认值、内置 GitHub 工具、如何[运行测试和服务](#run-tests-start-services-and-add-packages)、每台 VM 获得的[资源限制](#resource-limits)，以及长时间运行的工作的[时间限制](#time-limits)。

> [!NOTE]
>
> 您的组织路由到[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)的会话在您自己的运行器上运行，使用您的运行器镜像提供的工具。

### 您的设置中会保留的内容

> [!NOTE]
>
> 对于此表中的仓库配置，[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)中的云端线程加载得更少。它启动时不包含 `.mcp.json` 服务器，也不包含 `.claude/settings.json` 中的 hook 和权限规则，并且可能会跳过 skill、Agent 和命令。请参阅[线程从您的仓库中获取的内容](https://code.claude.com/docs/zh-CN/claude-projects.md#what-threads-pick-up-from-your-repositories)。
>
> [PR Steward](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#save-pr-steward-instructions-for-everyone-in-a-repository) 会话和 [Approvals 分类器运行](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#what-a-classifier-run-can-read-and-change)加载的内容也更少。

云端会话从您仓库的全新克隆开始。

下表显示您的设置中哪些部分在云端会话中可用：

| | 在云端会话中可用 | 原因 |
| :- | :- | :- |
| 您的仓库的 `CLAUDE.md` | 是 | 克隆的一部分 |
| 您的仓库的 `.claude/settings.json` hook，以及 `deny` 和 `ask` 权限规则 | 是，前提是会话启动时只有一个仓库且此后未添加任何仓库，但 [Claude Tag](https://claude.com/docs/claude-tag/overview) 会话和[加载内容更少的会话](#what-carries-over-from-your-setup)除外 | 克隆的一部分。对于具有多个仓库的会话，请参阅[它读取哪些设置](https://code.claude.com/docs/zh-CN/settings.md#settings-in-cloud-sessions) |
| 您的仓库的 `.claude/settings.json` `allow` 规则和 [`additionalDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-additionaldirectories) | 否，在 Anthropic 托管的环境中 | 这些需要[工作区信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)，而会话启动时不具备该信任 |
| 您的仓库的 `.mcp.json` MCP 服务器 | 是，前提是会话启动时只有一个仓库且此后未添加任何仓库，但 Claude Tag 会话和[加载内容更少的会话](#what-carries-over-from-your-setup)除外 | 克隆的一部分，从会话的工作目录中找到。对于自托管环境，请参阅[哪个仓库的设置适用](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#repository-settings-in-sessions-with-several-repositories) |
| 您的仓库的 `.claude/rules/` | 是 | 克隆的一部分 |
| 您的仓库的 `.claude/skills/`、`.claude/agents/`、`.claude/commands/` | 是 | 克隆的一部分 |
| 在您的仓库的 `.claude/settings.json` 中声明的市场 | 否，在 Anthropic 托管的环境中 | 会话不会添加仓库在 [`extraKnownMarketplaces`](https://code.claude.com/docs/zh-CN/settings-reference#extraknownmarketplaces) 下列出的市场。对于自托管环境，请参阅[哪个仓库的设置适用](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#repository-settings-in-sessions-with-several-repositories) |
| 您组织的[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md) | 是，但 [Claude Tag](https://claude.com/docs/claude-tag/overview) 会话中以及[使用 Amazon Bedrock 或 Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#what-differs-from-sessions-on-the-anthropic-api) 的自托管运行器上除外 | 在会话启动时从 Anthropic 的服务器获取。请参阅[使用入口覆盖范围](https://code.claude.com/docs/zh-CN/model-config.md#surface-coverage)了解 `availableModels` 在云端会话中如何强制执行。通过 MDM 或托管设置文件部署到您设备的设置不会到达云环境。在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中，会话还会读取运行器镜像中的托管设置文件，根据 [Claude Code 如何组合托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources) |
| 您的用户 `~/.claude/CLAUDE.md` | 否 | 位于您的机器上，不在仓库中。请参阅[添加个人偏好而无需提交到仓库](#add-personal-preferences-without-committing-to-the-repo) |
| 您的用户 `~/.claude/skills/`、`~/.claude/agents/`、`~/.claude/commands/` | 否 | 位于您的机器上，不在仓库中。请改为将它们提交到仓库的 `.claude/` 目录。云端会话会自动加载[您在 claude.ai 上启用的 skill](https://code.claude.com/docs/zh-CN/skills.md#skills-in-cowork-and-cloud-sessions) |
| 仅在您的用户设置中启用的插件 | 否 | 用户作用域的 `enabledPlugins` 位于您机器上的 `~/.claude/settings.json`。要使用此类插件，请参阅[安装插件](https://code.claude.com/docs/zh-CN/plugins/install.md#install-a-plugin)下的**云端会话**标签页 |
| 您使用 `claude mcp add` 在默认本地作用域或用户作用域添加的 MCP 服务器 | 否 | 在这些作用域下，该命令会写入您机器上的 `~/.claude.json`。请从仓库根目录运行 `claude mcp add --scope project` 以写入仓库的 [`.mcp.json`](https://code.claude.com/docs/zh-CN/mcp#project-scope)，并提交该文件 |
| 您的仓库的 `.claude/settings.json` `env` 块中的代理和 TLS 变量，例如 `NODE_EXTRA_CA_CERTS` 和 [mTLS 客户端证书变量](https://code.claude.com/docs/zh-CN/network-config.md#mtls-authentication) | 否，在 Anthropic 托管的环境中 | 托管环境管理会话的 API 连接，因此 Claude Code 忽略这些键 |
| Claude 调用的服务的 API 密钥和令牌 | 在 Anthropic 托管的环境中，作为[网络密钥](#add-network-secrets) | 您在环境中添加一次密钥，Agent 代理会将其附加到发往您列出的主机的请求。Agent 代理[无法附加](#requests-that-never-get-the-credential)的密钥保留在环境变量中 |
| 交互式身份验证，例如 AWS SSO | 否 | 不支持。SSO 需要基于浏览器的登录，无法在云端会话中执行 |

要在云端会话中提供您自己的配置，请将其提交到仓库。

任何使用环境的人都可以读取其环境变量和设置脚本。对话框在 **Environment variables** 下的注释说明了这一点，并警告不要在那里放置密钥。在 Anthropic 托管的环境中，请改为将 Agent 代理可以附加的密钥存储为[网络密钥](#add-network-secrets)。

#### 添加个人偏好而无需提交到仓库

在 Anthropic 托管的环境中，对于您不希望放入共享仓库的偏好，请添加一个写入 `~/.claude/CLAUDE.md` 的[设置脚本](#setup-scripts)。Claude Code 会在会话中将该文件作为[用户指令](https://code.claude.com/docs/zh-CN/memory.md#choose-where-to-put-claude-md-files)加载。以下示例设置了一项提交信息偏好：

```bash theme={null}
#!/bin/bash
mkdir -p ~/.claude
cat > ~/.claude/CLAUDE.md <<'EOF'
Use conventional commit messages.
EOF
```

请将该脚本放在您自己的某个环境上，而不是[共享环境](#organization-shared-environments)上。

在下一个云端会话中运行 `/context`，并确认 `/root/.claude/CLAUDE.md` 出现在 **Memory files** 下。

### 已安装的工具

云端会话预安装了常见的语言运行时、构建工具和数据库。下表按类别总结了包含的内容。

| 类别 | 包含 |
| :- | :- |
| **Python** | Python 3.x，搭配 pip、poetry、uv、black、mypy、pytest、ruff |
| **Node.js** | 22（默认）和 24，搭配 npm、yarn、pnpm、bun¹、eslint、prettier、chromedriver。要使用 24，请在与 `node` 相同的命令中将 `/opt/node24/bin` 放在 `PATH` 的最前面 |
| **Ruby** | 3.1、3.2、3.3，搭配 gem、bundler、rbenv |
| **PHP** | 8.3，搭配 Composer |
| **Java** | OpenJDK 21，搭配 Maven 和 Gradle |
| **Go** | Go，搭配模块支持 |
| **Rust** | rustc 和 cargo |
| **C/C++** | GCC、Clang、cmake、ninja、conan |
| **Docker** | docker、dockerd、docker compose |
| **数据库** | PostgreSQL 16、Redis 7.0 |
| **浏览器** | Chrome for Testing，位于 `/usr/bin/google-chrome`，`CHROME_PATH` 环境变量设置为该路径 |
| **实用程序** | git、gh、jq、yq、ripgrep、tmux、vim、nano |

¹ Bun 已安装，但在包获取时存在已知的[代理兼容性问题](#install-dependencies-with-a-sessionstart-hook)。

要获取此表中大多数工具的版本，请让 Claude 在云端会话中运行 `check-tools`。它是安装在会话 VM 上的 shell 命令，不是您以 `/` 输入的命令；您让 Claude 运行是因为 [Claude 为您运行所有 VM 命令](#run-tests-start-services-and-add-packages)。对于它不报告的工具，例如 Ruby、PHP、bun、PostgreSQL 或 Redis，请让 Claude 运行该工具自己的版本命令，例如 `psql --version`。

此列表之外的工具链，例如 .NET SDK，即使其包注册表在[默认允许列表](#default-allowed-domains)上也不会预安装。请使用[设置脚本](#setup-scripts)安装它们。

### 使用 GitHub 问题和 Pull Request

云端会话包括内置 GitHub 工具，让 Claude 无需任何设置即可读取问题、列出 Pull Request、获取 diff 和发布评论。这些工具通过 [GitHub 代理](#github-proxy)，使用您在 [GitHub 身份验证选项](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#github-authentication-options)下配置的任何方法进行身份验证，因此您的令牌永远不会进入容器。

您可以在[环境设置](#set-environment-variables)中自己设置 `GH_TOKEN` 或 `GITHUB_TOKEN`，或者两者都不设置，让 [GitHub 代理](#github-proxy)为您进行身份验证：

* 如果您设置了令牌，它会原封不动地传递到容器中，因此您的脚本和 GitHub 的 [`gh` CLI](https://cli.github.com) 会直接使用它。
* 如果您都不设置，且由 [GitHub 代理](#github-proxy)为您的会话处理身份验证，这两个变量在 Claude 运行的命令中读取为占位符字符串 `proxy-injected`，代理在出站 GitHub 请求上替换为您的真实凭据。针对已附加仓库的 `gh api` 调用无需您自己的令牌即可工作，但直接读取 `GITHUB_TOKEN` 的脚本会得到占位符，而不是可用的令牌。

您设置的令牌是普通环境变量，因此使用环境的任何人都可以读取它；代理路径将凭据保留在环境配置和会话 VM 之外。

要检查哪种情况适用于您的会话，请让 Claude 运行 `echo $GH_TOKEN`。

GitHub 的 [`gh` CLI](https://cli.github.com) 已预安装。如果您需要内置工具未涵盖的 GitHub 操作，请让 Claude 使用 `gh api` 调用 REST API。使用 REST API 的 `gh` 子命令（例如 `gh workflow list`）也可以工作。代理会[拒绝使用 GraphQL 的子命令](#github-proxy)，例如 `gh pr` 和 `gh issue`。`gh` 会自动读取 `GH_TOKEN`，因此您不需要运行 `gh auth login`。

### 将输出链接回会话

每个云端会话在 claude.ai 上都有一个会话记录 URL，会话可以从 `CLAUDE_CODE_REMOTE_SESSION_ID` 环境变量读取自己的 ID。使用它在 PR 正文、提交信息、Slack 帖子或生成的报告中放置可追溯的链接，以便审阅者可以打开生成它们的运行。

Claude Code 会指示 Claude 在云端会话中为提交添加 `Claude-Session: <url>` git 尾注。要关闭该尾注指令，请在[会话读取的设置文件](https://code.claude.com/docs/zh-CN/settings.md#settings-in-cloud-sessions)中将 [`attribution.sessionUrl`](https://code.claude.com/docs/zh-CN/settings-reference#attribution-sessionurl) 设置为 `false`。

要在提交或 PR 以外的内容中包含会话链接，例如 Claude 发布的 Slack 消息或它编写的报告文件，请让 Claude 运行以下命令并使用其输出。该命令将环境变量值中的 `cse_` 前缀转换为会话记录 URL 预期的 `session_` 前缀：

```bash theme={null}
echo "https://claude.ai/code/${CLAUDE_CODE_REMOTE_SESSION_ID/#cse_/session_}"
```

### 运行测试、启动服务和添加包

让 Claude 在会话的 VM 中运行测试或启动服务。

#### 运行测试

要运行测试，请在您的提示词中向 Claude 提出要求，例如"修复 `tests/` 中的失败测试"或"在每次更改后运行 pytest"。随[预安装的工具链](#installed-tools)提供的测试运行器（例如 pytest 和 cargo test）无需额外设置即可工作。

#### 启动服务

PostgreSQL 和 Redis 已预安装但默认不运行。让 Claude 启动您需要的任何一个；它运行的命令是：

```bash theme={null}
service postgresql start
```

```bash theme={null}
service redis-server start
```

Docker 可用于运行容器化服务。让 Claude 运行 `docker compose up` 以启动您项目的服务。拉取镜像的网络访问遵循您环境的[访问级别](#access-levels)，[默认允许列表](#default-allowed-domains)包括 Docker Hub 和其他常见注册表。

如果您的镜像很大或拉取速度很慢，请将 `docker compose pull` 或 `docker compose build` 添加到您的[设置脚本](#setup-scripts)。[环境缓存](#environment-caching)保留拉取的镜像，因此每个新会话的磁盘上都有它们。缓存仅保存文件，不保存运行中的进程，因此 Claude 仍然在每个会话中启动容器。

#### 添加包

要添加未预安装的包，请使用[设置脚本](#setup-scripts)。您也可以让 Claude 在会话中途安装包，但这些安装不会带到其他会话。

### 资源限制

Anthropic 托管环境中的云端会话运行时具有可能随时间变化的近似资源上限：

* 4 vCPU
* 16 GB RAM
* 30 GB 磁盘

VM 可能会停止需要明显更多内存的任务，例如大型构建作业或内存密集型测试。对于超出这些限制的工作负载，请使用 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 在您自己的硬件上运行 Claude Code，或在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中运行云端会话，该环境在您的组织运营的计算资源上。

### 时间限制

在 Anthropic 托管的环境中，这些时间限制适用于云端会话中的长时间运行的工作，例如构建、安装或测试运行。每个条目链接到定义该限制的部分。

* **Claude 运行的命令**：云环境不设置自己的命令超时时间，因此 Bash 工具的默认值适用。Claude 默认为前台命令等待 2 分钟，最多可以要求 10 分钟。

  当命令达到其[超时](https://code.claude.com/docs/zh-CN/tools-reference.md#timeout-and-output-limits)时，Claude Code 可以[将其移到后台](https://code.claude.com/docs/zh-CN/tools-reference.md#foreground-commands-that-move-to-the-background)。以这种方式移动的命令可以继续运行，直到 Claude Code 在其[后台时间限制](https://code.claude.com/docs/zh-CN/tools-reference.md#time-limit-for-background-commands)处停止它。将 `BASH_DEFAULT_TIMEOUT_MS` 设置为大于 `1800000` 毫秒的值会延长该限制以及前台默认值。
* **SessionStart hook**：Claude Code 在 600 秒后取消 `command` hook，除非您在 hook 条目上设置 [`timeout`](https://code.claude.com/docs/zh-CN/hooks#common-fields)（以秒为单位）。Claude Code 不会对您使用 [`async: true`](https://code.claude.com/docs/zh-CN/hooks#run-hooks-in-the-background) 运行的 hook 强制执行超时。
* **设置脚本**：花费超过大约五分钟的脚本不会被缓存。[脚本要求](#script-requirements)涵盖如何保持在该时间以下。
* **空闲会话**：在几分钟没有活动后，会话的 VM 会暂停并保存其文件，暂停的 VM 之后可能会被回收。[设置环境变量](#set-environment-variables)描述会话在每种情况下会获取什么，[环境已过期](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#environment-expired)涵盖如何重新打开 VM 被回收的会话。如果您的组织[关闭了个人环境](#turn-off-personal-environments)，个人环境中暂停的 VM 将无法重新启动。

要为环境的会话提高命令超时时间，请将 [`BASH_DEFAULT_TIMEOUT_MS` 和 `BASH_MAX_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars#variables) 添加到其[环境变量](#set-environment-variables)。两者都采用毫秒。例如，`BASH_DEFAULT_TIMEOUT_MS=600000` 使 10 分钟成为默认值。

## 设置脚本

设置脚本是一个 Bash 脚本，在新的云会话启动时运行，在 Claude Code 启动之前运行。使用设置脚本来安装依赖项、配置工具，或获取会话需要但未预安装的任何内容。

脚本以 root 身份在 Ubuntu 24.04 上运行，因此 `apt install` 和大多数语言包管理器都能工作。

### 添加设置脚本

要为您自己的环境添加设置脚本，可以直接输入或粘贴脚本，也可以加载 `setup.sh` 等文本文件。[添加或编辑环境](#configure-your-environment)，然后选择 **Setup script** 行。在打开的框中输入脚本，或选择 **Choose file**，用不超过 64 KB 的文件文本替换框中的内容。然后选择 **Add environment** 或 **Save changes**。

此示例安装 [ShellCheck](https://www.shellcheck.net/)，它不是预安装的。

```bash theme={null}
#!/bin/bash
apt update && apt install -y shellcheck
```

### 脚本要求

设置脚本有四个需要考虑的约束：

* **以零退出**：如果脚本以非零状态退出，会话将[无法启动](https://code.claude.com/docs/zh-CN/web-quickstart.md#setup-script-failed)，或者在缺少脚本未能安装的内容的情况下启动。在非关键命令后附加 `|| true`，以便间歇性安装失败不会导致脚本失败。
* **在五分钟内完成**：将脚本的总运行时间保持在大约五分钟以内，以便[环境缓存](#environment-caching)可以建立。当设置耗时超过五分钟时，环境不会被缓存。使用 `&` 和 `wait` 并行运行独立的安装，并将任何无法容纳的单个下载移至 [SessionStart hook](#setup-scripts-vs-sessionstart-hooks)，在后台启动它。如果新会话在设置期间停滞或失败，请参阅[新会话在设置期间挂起或超时](https://code.claude.com/docs/zh-CN/web-quickstart.md#new-sessions-hang-or-time-out-during-setup)。
* **安装需要网络访问**：包安装需要连接到注册表。在默认的 **Limited** 级别下勾选 **Allow package managers** 时，可访问[常见包注册表](#default-allowed-domains)，包括 npm、PyPI、RubyGems 和 crates.io。使用 **None** 网络访问时，未[使用网络密钥](#use-an-api-key-in-a-setup-script)的注册表安装会失败。
* **环境的变量尚未设置**：脚本在会话设置环境的[环境变量](#set-environment-variables)之前运行。请在脚本本身中设置脚本所需的任何值。如需 API 密钥或令牌，请先查看是否可以[使用网络密钥](#use-an-api-key-in-a-setup-script)。

### 在设置脚本中使用 API 密钥

如果设置脚本中的某个命令需要 API 密钥或令牌，请为它调用的主机[添加网络密钥](#add-network-secrets)，并在该命令前加上 `with-network-secrets`。如果该命令遵循 `HTTPS_PROXY`（`npm` 和 `curl` 都是如此），它向该主机发出的 HTTPS 请求就会获得该密钥。某些主机（例如 `registry.npmjs.org`）[不会获得密钥](#requests-that-never-get-the-credential)。

> [!WARNING]
>
> 该命令及其启动的程序（例如包的安装脚本）可以使用环境的任何网络密钥以及会话的 [GitHub 访问权限](#github-proxy)发出请求。

此脚本使用为 `npm.example.com` 保存的密钥，从公司自己的注册表安装工具。某些会话启动时没有 `with-network-secrets`，因此脚本会先检查它是否存在：

```bash theme={null}
#!/bin/bash
if command -v with-network-secrets; then
  with-network-secrets npm install -g @example/cli --registry https://npm.example.com
fi
```

如果脚本跳过了安装，请让 Claude 在会话中尝试运行该安装命令，不带 `with-network-secrets`。

当您的脚本包含 `with-network-secrets` 时，新会话的启动可能会变慢，因为它们可能会[再次运行该脚本](#environment-caching)。

### 环境缓存

设置脚本在您第一次在环境中启动会话时运行。当设置在[大约五分钟](#script-requirements)内完成时，Anthropic 会对文件系统进行快照，并将该快照重用作后续会话的起点。新会话以您的依赖项、工具和 Docker 镜像已在磁盘上的状态开始，并跳过设置脚本步骤。即使脚本安装大型工具链或拉取容器镜像，这也能保持启动速度快。如果设置耗时超过大约五分钟，环境不会被缓存。

> [!NOTE]
>
> 如果您的脚本包含 [`with-network-secrets`](#use-an-api-key-in-a-setup-script)，该脚本可能会在每个新会话中再次运行。

缓存是文件系统快照，因此它会保留设置脚本写入磁盘的内容，并丢失任何仅在运行中的内容。您安装的包、您拉取的 Docker 镜像和您写入的文件都会保留。脚本启动的数据库、`docker compose up` 堆栈或任何其他后台进程不会保留；请通过询问 Claude 或使用 [SessionStart hook](#setup-scripts-vs-sessionstart-hooks) 在每个会话中启动这些。

设置脚本会再次运行以重建缓存，例如在以下情况下：

* 您更改了环境的设置脚本或允许的网络主机
* 缓存在大约两天后到期

在 Anthropic 托管环境中，当会话的 VM 在[空闲后恢复](#set-environment-variables)时，设置脚本不会运行。对脚本的更改仅在现有托管会话的 VM 被[回收](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#environment-expired)并重建时才会到达该会话。要立即应用更改，请在会话中运行命令或启动新会话。

您不需要自己启用缓存或管理快照。

### 设置脚本与 SessionStart hooks

使用设置脚本来配备 VM 本身：未[预安装](#installed-tools)的工具链和 CLI 工具。使用 [SessionStart hook](https://code.claude.com/docs/zh-CN/hooks.md#sessionstart) 进行应在各处运行的项目设置，包括云端和本地，例如 `npm install`。

设置脚本和 SessionStart hooks 在云会话启动时按固定顺序运行。下表比较了您在哪里配置它们、何时运行以及在哪里运行。

| | 设置脚本 | SessionStart hook |
| - | - | - |
| **您在哪里配置它们** | [claude.ai/code](https://claude.ai/code) 的环境对话框，以及[共享环境](#organization-shared-environments)的 **Cloud environments** 管理页面 | [设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)，例如您的存储库的 `.claude/settings.json`；请参阅[您的设置中会保留的内容](#what-carries-over-from-your-setup)，了解哪些文件会到达云会话 |
| **它们何时运行** | 在 Claude Code 启动之前，当存在[缓存环境](#environment-caching)时跳过 | 在 Claude Code 启动后，在每个会话（包括已恢复的会话）上 |
| **它们在哪里运行** | 仅限云会话 | 本地和云会话 |

用户级 `~/.claude/settings.json` 中的 SessionStart hook 会保留在您的机器上。以下 hook 会在各个环境中运行：

* **Anthropic 托管环境**：Claude Code 运行来自您组织的[服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)的 hook。某些会话不会接收这些设置，例如 [Claude Tag](https://claude.com/docs/claude-tag/overview) 会话。关于仓库的 hook，请参阅[您的设置中会保留的内容](#what-carries-over-from-your-setup)。
* **[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#permissions-and-tool-approval)**：Claude Code 还运行运行程序主机的 `~/.claude/` 中的运行程序操作员播种的 hooks，以及运行程序镜像的托管设置文件中的 hooks，当该文件是 [Claude Code 应用的托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)之一时。

### 使用 SessionStart hook 安装依赖项

要仅在[项目](https://code.claude.com/docs/zh-CN/claude-projects.md#what-threads-pick-up-from-your-repositories)线程之外的云端会话中安装依赖项，请将 SessionStart hook 与检查其运行位置的脚本配对。

首先，将 SessionStart hook 添加到您的存储库的 `.claude/settings.json`。此配置告诉 Claude Code 在会话启动或恢复时运行存储库中的 `scripts/install_pkgs.sh`：

```json theme={null}
{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "startup|resume",
        "hooks": [
          {
            "type": "command",
            "command": "bash \"$CLAUDE_PROJECT_DIR\"/scripts/install_pkgs.sh"
          }
        ]
      }
    ]
  }
}
```

`matcher` 将 hook 限制为 `startup` 和 `resume` 事件，`$CLAUDE_PROJECT_DIR` 解析为存储库根目录，因此无论会话的工作目录是什么，hook 都能找到脚本。

接下来，在 `scripts/install_pkgs.sh` 创建脚本。它在云端之外立即退出，否则安装您的依赖项。当 `package.json`、`package-lock.json` 和脚本本身自上次成功安装以来均未更改时，它会跳过 `npm install`：

```bash theme={null}
#!/bin/bash

if [ "$CLAUDE_CODE_REMOTE" != "true" ]; then
  exit 0
fi

cd "$CLAUDE_PROJECT_DIR" || exit 1
hashes=node_modules/.install_pkgs.sha256

if ! sha256sum --check --status "$hashes" 2>/dev/null; then
  # 先删除旧的哈希值，这样安装失败时下次会再次运行
  rm -f "$hashes"
  if npm install; then
    sha256sum scripts/install_pkgs.sh package.json package-lock.json > "$hashes" || rm -f "$hashes"
  fi
fi

# pip 会跳过已满足的依赖要求
pip install -r requirements.txt
exit 0
```

`CLAUDE_CODE_REMOTE` 检查是将安装限制在云会话的关键：会话 VM 的环境将该变量设置为 `true`，在本地永远不会是 `true`，因此在您的笔记本电脑上，脚本会在安装任何内容之前退出。

要确认 `npm install` 已成功，请启动一个云端会话，并让 Claude 显示 `node_modules/.install_pkgs.sha256`。该文件列出了这三个文件各自的哈希值。如果该文件不存在，请让 Claude 运行 `npm install` 并报告错误。

> [!NOTE]
>
> 如果 `npm install` 会读取其他文件，例如工作区的 `package.json`、`.npmrc` 或您的 `postinstall` 脚本的输入，请将它们添加到保存哈希值的 `sha256sum` 命令中。否则，在其中某个文件更改后，您仍会保留旧的包。

#### 云会话中的限制

SessionStart hooks 在云端的行为与本地相同，但有以下注意事项：

* **每个会话一个仓库**：在 Anthropic 托管环境中，具有多个仓库的会话不会从任何仓库的 `.claude/settings.json` 加载 hook，因此您在那里定义的 SessionStart hook 不会运行。请改为使用[设置脚本](#setup-scripts)为这些会话安装依赖项。对于自托管环境，请参阅[适用哪个仓库的设置](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#repository-settings-in-sessions-with-several-repositories)。
* **不适用于项目的云端线程**：[项目](https://code.claude.com/docs/zh-CN/claude-projects.md#what-threads-pick-up-from-your-repositories)中的云端线程不会运行来自仓库 `.claude/settings.json` 的 hook，无论仓库数量多少。在 Anthropic 托管环境中，请使用[设置脚本](#setup-scripts)为线程安装依赖项。在自托管环境中，请改为使用[运行程序主机设置](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#repository-settings-in-sessions-with-several-repositories)中的 hook。
* **没有仅云端的范围**：hooks 在本地和云会话中都运行。要跳过本地运行，请在 `CLAUDE_CODE_REMOTE` 环境变量不为 `true` 时提前退出，就像[依赖项安装脚本](#install-dependencies-with-a-sessionstart-hook)所做的那样。
* **需要网络访问**：安装命令需要连接到包注册表。如果您的环境使用 **None** 网络访问，这些 hook 会失败。在默认的 **Limited** 级别下勾选 **Allow package managers** 时，[默认允许列表](#default-allowed-domains)涵盖 npm、PyPI、RubyGems 和 crates.io。
* **代理兼容性**：在 Anthropic 托管环境中，来自会话 VM 的出站流量会经过[安全代理](#security-proxy)，某些包管理器无法与此代理正确配合工作；Bun 是一个已知的例子。在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#default-deny-egress)中，出站流量改为经过您自己的网络边界。
* **增加启动延迟**：hook 在每次会话启动或恢复时运行，不同于受益于[环境缓存](#environment-caching)的设置脚本。请通过跳过已完成的工作来保持安装脚本快速，就像[依赖项安装脚本](#install-dependencies-with-a-sessionstart-hook)所做的那样。

要自定义基础镜像，请使用设置脚本在[提供的镜像](#installed-tools)上安装您需要的内容，或使用 `docker compose` 将您自己的镜像作为 Claude 旁边的容器运行。目前不支持完全替换基础镜像。

## 默认允许的域

如果您的组织已应用统一 HIPAA 配置，请参阅[统一 HIPAA 配置下的网络访问](#network-access-with-the-unified-hipaa-configuration)，了解会话可以访问的域。

在 **Limited** 网络访问下勾选 **Allow package managers** 复选框时（新环境中默认即为此状态），会话可以访问以下域。

> [accordion] Anthropic 服务
>
> * api.anthropic.com
> * docs.claude.com
> * platform.claude.com
> * code.claude.com
> * claude.ai
> * claude.com
> * support.claude.com
> * anthropic.com
> * [www.anthropic.com](http://www.anthropic.com)

> [accordion] 版本控制
>
> * github.com
> * [www.github.com](http://www.github.com)
> * api.github.com
> * npm.pkg.github.com
> * raw\.githubusercontent.com
> * pkg-npm.githubusercontent.com
> * objects.githubusercontent.com
> * release-assets.githubusercontent.com
> * codeload.github.com
> * avatars.githubusercontent.com
> * camo.githubusercontent.com
> * gist.github.com
> * gitlab.com
> * [www.gitlab.com](http://www.gitlab.com)
> * registry.gitlab.com
> * bitbucket.org
> * [www.bitbucket.org](http://www.bitbucket.org)
> * api.bitbucket.org

> [accordion] 容器注册表
>
> * registry-1.docker.io
> * auth.docker.io
> * index.docker.io
> * hub.docker.com
> * [www.docker.com](http://www.docker.com)
> * production.cloudflare.docker.com
> * production.cloudfront.docker.com
> * download.docker.com
> * gcr.io
> * \*.gcr.io
> * ghcr.io
> * mcr.microsoft.com
> * \*.data.mcr.microsoft.com
> * public.ecr.aws

> [accordion] 云平台
>
> * cloud.google.com
> * accounts.google.com
> * gcloud.google.com
> * \*.googleapis.com
> * storage.googleapis.com
> * compute.googleapis.com
> * container.googleapis.com
> * azure.com
> * portal.azure.com
> * microsoft.com
> * [www.microsoft.com](http://www.microsoft.com)
> * \*.microsoftonline.com
> * packages.microsoft.com
> * dotnet.microsoft.com
> * dot.net
> * visualstudio.com
> * dev.azure.com
> * \*.amazonaws.com
> * \*.api.aws
> * oracle.com
> * [www.oracle.com](http://www.oracle.com)
> * java.com
> * [www.java.com](http://www.java.com)
> * java.net
> * [www.java.net](http://www.java.net)
> * download.oracle.com
> * yum.oracle.com
> * \*.r2.cloudflarestorage.com

> [accordion] JavaScript 和 Node 包管理器
>
> * registry.npmjs.org
> * [www.npmjs.com](http://www.npmjs.com)
> * [www.npmjs.org](http://www.npmjs.org)
> * npmjs.com
> * npmjs.org
> * yarnpkg.com
> * registry.yarnpkg.com
> * jsr.io
> * npm.jsr.io

> [accordion] Python 包管理器
>
> * pypi.org
> * [www.pypi.org](http://www.pypi.org)
> * files.pythonhosted.org
> * pythonhosted.org
> * test.pypi.org
> * pypi.python.org
> * pypa.io
> * [www.pypa.io](http://www.pypa.io)

> [accordion] Ruby 包管理器
>
> * rubygems.org
> * [www.rubygems.org](http://www.rubygems.org)
> * api.rubygems.org
> * index.rubygems.org
> * ruby-lang.org
> * [www.ruby-lang.org](http://www.ruby-lang.org)
> * rubyforge.org
> * [www.rubyforge.org](http://www.rubyforge.org)
> * rubyonrails.org
> * [www.rubyonrails.org](http://www.rubyonrails.org)
> * rvm.io
> * get.rvm.io

> [accordion] Rust 包管理器
>
> * crates.io
> * [www.crates.io](http://www.crates.io)
> * index.crates.io
> * static.crates.io
> * rustup.rs
> * static.rust-lang.org
> * [www.rust-lang.org](http://www.rust-lang.org)

> [accordion] Go 包管理器
>
> * proxy.golang.org
> * sum.golang.org
> * index.golang.org
> * golang.org
> * [www.golang.org](http://www.golang.org)
> * goproxy.io
> * pkg.go.dev
>
> 如果这些主机已被允许，但 `go get` 仍无法获取某个模块，请参阅[修复无法下载的 Go 模块](#fix-a-go-module-that-fails-to-download)。

> [accordion] JVM 包管理器
>
> * maven.org
> * repo.maven.org
> * central.maven.org
> * repo1.maven.org
> * repo.maven.apache.org
> * maven.google.com
> * jcenter.bintray.com
> * gradle.org
> * [www.gradle.org](http://www.gradle.org)
> * services.gradle.org
> * plugins.gradle.org
> * plugins-artifacts.gradle.org
> * kotlinlang.org
> * [www.kotlinlang.org](http://www.kotlinlang.org)
> * spring.io
> * repo.spring.io

> [accordion] 其他包管理器
>
> * packagist.org (PHP Composer)
> * [www.packagist.org](http://www.packagist.org)
> * repo.packagist.org
> * nuget.org (.NET NuGet)
> * [www.nuget.org](http://www.nuget.org)
> * api.nuget.org
> * pub.dev (Dart/Flutter)
> * api.pub.dev
> * hex.pm (Elixir/Erlang)
> * [www.hex.pm](http://www.hex.pm)
> * cpan.org (Perl CPAN)
> * [www.cpan.org](http://www.cpan.org)
> * metacpan.org
> * [www.metacpan.org](http://www.metacpan.org)
> * api.metacpan.org
> * cocoapods.org (iOS/macOS)
> * [www.cocoapods.org](http://www.cocoapods.org)
> * cdn.cocoapods.org
> * haskell.org
> * [www.haskell.org](http://www.haskell.org)
> * hackage.haskell.org
> * swift.org
> * [www.swift.org](http://www.swift.org)

> [accordion] Linux 发行版
>
> * archive.ubuntu.com
> * security.ubuntu.com
> * ubuntu.com
> * [www.ubuntu.com](http://www.ubuntu.com)
> * \*.ubuntu.com
> * ppa.launchpad.net
> * launchpad.net
> * [www.launchpad.net](http://www.launchpad.net)
> * \*.nixos.org

> [accordion] 开发工具和平台
>
> * dl.k8s.io (Kubernetes)
> * pkgs.k8s.io
> * k8s.io
> * [www.k8s.io](http://www.k8s.io)
> * releases.hashicorp.com (HashiCorp)
> * apt.releases.hashicorp.com
> * rpm.releases.hashicorp.com
> * archive.releases.hashicorp.com
> * hashicorp.com
> * [www.hashicorp.com](http://www.hashicorp.com)
> * repo.anaconda.com (Anaconda/Conda)
> * conda.anaconda.org
> * anaconda.org
> * [www.anaconda.com](http://www.anaconda.com)
> * anaconda.com
> * continuum.io
> * apache.org (Apache)
> * [www.apache.org](http://www.apache.org)
> * archive.apache.org
> * downloads.apache.org
> * eclipse.org (Eclipse)
> * [www.eclipse.org](http://www.eclipse.org)
> * download.eclipse.org
> * nodejs.org (Node.js)
> * [www.nodejs.org](http://www.nodejs.org)
> * developer.apple.com
> * developer.android.com
> * pkg.stainless.com
> * binaries.prisma.sh

> [accordion] 云服务和监控
>
> * http-intake.logs.datadoghq.com
> * \*.datadoghq.com
> * \*.datadoghq.eu
> * api.honeycomb.io

> [accordion] 内容分发和镜像
>
> * sourceforge.net
> * \*.sourceforge.net
> * packagecloud.io
> * \*.packagecloud.io
> * fonts.googleapis.com
> * fonts.gstatic.com

> [accordion] 架构和配置
>
> * json-schema.org
> * [www.json-schema.org](http://www.json-schema.org)
> * json.schemastore.org
> * [www.schemastore.org](http://www.schemastore.org)

> [accordion] Model Context Protocol
>
> * \*.modelcontextprotocol.io

## 相关资源

* [云端会话参考](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)：启动、管理和共享云会话
* [云端会话快速入门](https://code.claude.com/docs/zh-CN/web-quickstart.md)：连接 GitHub 并启动您的第一个云会话
* [Claude Tag](https://claude.com/docs/claude-tag/overview)：Claude 从 Slack 启动的会话在相同的环境中运行
* [云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)：定时运行使用相同的环境和网络访问级别
* [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md)：改为在您自己的机器的网络和文件上运行会话
* [自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)：在您的组织自己的基础设施上运行云会话
* [SessionStart hooks](https://code.claude.com/docs/zh-CN/hooks.md#sessionstart)：存储库提交的设置，在本地和云会话中运行
* [服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)：从管理控制台交付的组织策略
