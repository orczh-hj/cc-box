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

# 安装和管理插件

> 从任何使用的界面上的市场安装 Claude Code 插件，选择安装范围，以及稍后更新或删除它们。

安装插件会将其 skills、agents、hooks 和 MCP servers 添加到您机器上的 Claude Code。

本页面适用于在自己的机器或账户上使用插件的任何人，无论是在终端、桌面应用、IDE 还是云会话中：它涵盖安装、选择范围、添加市场和保持插件更新。

> [!NOTE]
>
> 这些情况在其他页面上有介绍：
>
> * **您使用 claude.ai 聊天或 Cowork，而不是 Claude Code**：请参阅 [claude.ai 和 Cowork 中的插件](https://claude.com/docs/plugins/overview)
> * **Claude Code 打印了错误**：在 [排查插件问题](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md) 中找到它

从 [安装插件](#install-a-plugin) 开始。如果有人发送给您的安装命令的 `@` 名称不是 `claude-plugins-official`，请先 [添加该市场](#add-a-marketplace)。

## 安装插件

作为示例，本节安装来自 [Anthropic 官方市场](https://code.claude.com/docs/zh-CN/plugins/anthropic-marketplaces.md) 的 [`commit-commands`](https://github.com/anthropics/claude-plugins-official/tree/main/plugins/commit-commands)，它添加了用于提交、推送和打开拉取请求的命令。

相同的步骤可以安装任何其他插件：在 `commit-commands` 和 `claude-plugins-official` 出现的地方替换其名称和其市场的名称。如果该插件来自不同的市场，请先 [添加该市场](#add-a-marketplace)。

选择运行 Claude Code 的位置的选项卡。

> [tab] 终端
>
> 在您的项目中使用 `claude` 启动 Claude Code。要在[用户作用域](#choose-an-install-scope)安装且无需确认步骤，请输入 `/plugin install` 并附上插件的名称和市场，或从该命令的建议列表中选择插件。需要 Claude Code v2.1.339 或更高版本。
>
> ```text theme={null}
> /plugin install commit-commands@claude-plugins-official
> ```
>
> 如果安装插件会运行命令，请参阅[该命令何时在无提示的情况下运行](https://code.claude.com/docs/zh-CN/plugins/host-marketplace.md#how-users-accept-a-headershelper-command)。要先查看插件并选择作用域，请按照以下步骤操作：
>
> **1. 使用安装命令打开插件的详细信息**
>
> 仅使用插件名称运行 `/plugin install`，不选择任何建议。如果多个市场列出了该名称，请检查详细信息窗格中的 **Marketplace** 行。
>
> ```text theme={null}
> /plugin install commit-commands
> ```
>
> 要浏览，请运行不带插件名称的 `/plugin`：面板在 **Discover** 选项卡上打开，该选项卡列出您的市场中的插件，您可以输入搜索，然后在插件上按 **Enter** 打开其详细信息。
>
> **2. 查看插件添加的内容**
>
> 详细信息窗格显示插件的描述。它还可以显示：
>
> * **Will install**：插件添加的命令、agents、skills、hooks 和 MCP 及 LSP servers。
> * **Last updated**：为 Anthropic 官方市场中的插件显示。
> * **Context cost**：对于 Anthropic 官方市场中的插件，有两个 token 估计。**Every turn** 是插件添加到您发送的每条消息的内容，**When invoked** 是其 skills 和 agents 在 Claude 加载它们后添加的内容。要查看这些估计，请从 `/plugin` 中的 **Marketplaces** 选项卡打开该插件。
>
> 来自本地或自定义市场的插件可以改为显示 `Components will be discovered at installation`。
>
> 插件可以运行 hooks 和 MCP servers，因此在安装前请阅读窗格。请参阅 [插件安全和信任](https://code.claude.com/docs/zh-CN/plugins/security.md)。
>
> **3. 选择作用域**
>
> 选择三个安装选项之一：
>
> * **Install for you (user scope)**：您在此机器上的每个项目中获得该插件
> * **Install for all collaborators on this repository (project scope)**：为在此存储库中工作的每个人启用它
> * **Install for you, in this repo only (local scope)**：您仅在此存储库中获得它
>
> [选择安装作用域](#choose-an-install-scope) 说明每个选项写入哪个设置文件，以及当同一插件在多个位置设置时哪个适用。
>
> 选择作用域后，Claude Code 会安装插件，然后打印安装摘要。
>
> **4. 阅读安装摘要**
>
> 摘要末尾会告诉您该插件是否已可在当前会话中使用：
>
> * **已激活**：`Plugin is now active.`
> * **已激活，但服务器需要设置**：`Plugin is now active.` 后跟一条以 `Its bundled MCP server needs` 开头的说明。在您设置其选项之前，插件的[捆绑 MCP 服务器](https://code.claude.com/docs/zh-CN/plugins/components.md#include-a-packaged-mcpb-server)无法启动。在 `/plugin` 的 **Installed** 选项卡上选择该插件，然后选择 **Configure**。
> * **需要重新加载**：`Run /reload-plugins to apply.` 面板会关闭，Claude Code 会为您运行该重新加载。如果重新加载会[使提示缓存失效](https://code.claude.com/docs/zh-CN/prompt-caching.md#enabling-or-disabling-a-plugin)，它会发出警告，并改为让插件保持待处理状态。运行 `/reload-plugins --force` 可强制激活它，这会产生一次未缓存的请求。
> * **加载失败**：摘要中包含 `The plugin couldn't` 或 `Part of the plugin didn't load`。在 `/plugin` 中打开 **Errors** 选项卡查看原因，然后参阅[安装后：插件不工作](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#plugin-installed-but-not-working)。
>
> **5. 确认插件正常工作**
>
> 输入 `/`，并在插件名称下查找其 skill，形式为 `/<plugin>:<skill>`。对于 `commit-commands`，会出现 `/commit-commands:commit`。另外还有两个地方会列出该插件：
>
> * 在 `/plugin` 中打开 **Installed** 选项卡，该选项卡列出带有其范围的插件。
> * 在您的 shell 中，运行 `claude plugin list`，它打印相同的列表，带有 `Version`、`Scope` 和 `Status` 行。
>
> 如果 `/commit-commands:commit` 没有出现，请参阅[安装后：插件不工作](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#plugin-installed-but-not-working)。
>
> 从任何其他市场安装需要先执行一个额外步骤：[添加市场](#add-a-marketplace)。Claude Code 在您第一次启动交互式终端会话时为您添加 Anthropic 的官方市场，这就是为什么示例跳过该步骤。如果您在 [claude.com/marketplace](https://claude.com/marketplace) 上找到了插件，其 **Claude Code** 按钮会复制其 [shell 形式](#install-from-your-shell) 中的安装命令，`claude plugin install <name>@claude-plugins-official`。

> [tab] 桌面应用
>
> 在桌面应用的 **Code** 选项卡中的本地或 SSH 会话中：
>
> **1. 打开插件浏览器**
>
> 单击输入框旁边的 **+** 按钮，然后选择 **Add plugins**。如果 **+** 菜单显示的是 **Plugins** 而不是 **Add plugins**，请选择 **Plugins**，然后选择 **Browse plugins**。如果没有 **Browse plugins**，请选择 **Manage plugins**。插件浏览器会打开，显示来自您的市场的插件。
>
> **2. 选择插件**
>
> 找到 `commit-commands` 并选择它。
>
> **3. 选择作用域**
>
> 选择[作用域](#choose-an-install-scope)：您的用户账户、此项目或仅本地。
>
> 要稍后启用、禁用或卸载插件，请参阅[在桌面应用中安装插件](https://code.claude.com/docs/zh-CN/desktop.md#install-plugins)。

> [tab] VS Code
>
> 在 VS Code 中的 Claude Code 面板中：
>
> **1. 打开 Manage plugins**
>
> 在提示框中输入 `/plugins` 以打开 **Manage plugins**。
>
> **2. 安装插件**
>
> 在 **Plugins** 选项卡上，搜索 `commit-commands` 并单击 **Install**。如果选项卡未列出任何插件，请先在 **Marketplaces** 选项卡上添加 `anthropics/claude-plugins-official`。
>
> **3. 选择作用域**
>
> 选择 [作用域](#choose-an-install-scope)：**Install for you**、**Install for this project** 或 **Install locally**。
>
> 要稍后配置、关闭或卸载插件，请参阅[在 VS Code 中管理插件](#manage-plugins-in-vs-code)。

> [tab] 云端会话
>
> 要在[云端会话](https://code.claude.com/docs/zh-CN/cloud-environments.md)中使用插件，请在 [claude.ai/customize/plugins](https://claude.ai/customize/plugins) 将其添加到您的 claude.ai 账户，然后启动新会话。您可以[选择列出的插件、添加市场或上传插件](https://claude.com/docs/plugins/overview#find-and-add-a-plugin)。在 Team 和 Enterprise 计划中，由 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 控制您可以使用其中哪些方式。对于自托管环境，请参阅[在 Amazon Bedrock 或 Google Cloud 的 Agent Platform 上有何不同](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#what-differs-from-sessions-on-the-anthropic-api)。
>
> 您在计算机上以用户或本地作用域安装的插件在云端会话中不可用。对于您的组织通过托管设置分发的插件，请参阅[为您的组织管理插件](https://code.claude.com/docs/zh-CN/plugins/org.md)。关于您设置的其余部分，请参阅[哪些设置会沿用](https://code.claude.com/docs/zh-CN/cloud-environments.md#what-carries-over-from-your-setup)。

### 选择安装作用域

您可以为自己、为仓库中的每个人，或仅在某一个仓库中为自己启用插件。每个作用域都会在各自的设置文件中记录该插件：

* **User scope**：该插件在此机器上的每个项目中为您启用。条目进入 `~/.claude/settings.json` 中的 `enabledPlugins`。
* **Project scope**：该插件为在此仓库中工作的每个人启用。条目进入 `.claude/settings.json`，由您提交。提交该条目会为您的协作者打开插件，但不会将其下载到他们的机器上。每个协作者还需在每个克隆中运行一次 `claude plugin install <name>@<marketplace> --scope project`；请参阅[在项目设置中启用但未安装](https://code.claude.com/docs/zh-CN/plugins/loading.md#enabled-in-project-settings-but-not-installed)。
* **Local scope**：该插件仅在此存储库中为您启用。条目进入 `.claude/settings.local.json`。

某些插件由其作者通过 [`defaultEnabled`](https://code.claude.com/docs/zh-CN/plugins/manifest-reference#defaultenabled) 字段设置为默认关闭。这样的插件已安装但保持关闭，直到您在 shell 中使用 `claude plugin enable <name>` 或从会话中 `/plugin` 的 **Installed** 选项卡打开它。

当同一插件在多个范围设置时，本地设置覆盖项目设置，项目设置覆盖用户设置。请参阅 [查找插件的启用位置](https://code.claude.com/docs/zh-CN/plugins/loading.md#find-where-a-plugin-is-enabled) 了解完整规则。

终端、桌面应用的本地会话和一台计算机上的 VS Code 扩展读取相同的设置文件，因此您在其中任何一个中以用户范围安装的插件在其他两个中可用。

### JetBrains、非交互式运行和 Agent SDK

您运行 Claude Code 的某些地方没有自己的插件浏览器：

* **JetBrains IDEs**：JetBrains 插件在 IDE 的终端中运行 Claude Code，因此在那里使用 **终端** 选项卡的步骤。
* **`claude -p`**：`/plugin` 不运行，Claude 回复 `/plugin isn't available in this environment.` 您已安装的插件确实会加载。使用 [`claude plugin` 命令](#install-from-your-shell) 从 shell 安装和管理它们。
* **Agent SDK**：通过 SDK 的插件选项加载插件。请参阅[在 Agent SDK 中加载插件](https://code.claude.com/docs/zh-CN/agent-sdk/plugins.md)。

如果 Claude Code 报告在存储库的 `.claude/settings.json` 中启用的插件未安装，请参阅 [在项目设置中启用但未安装](https://code.claude.com/docs/zh-CN/plugins/loading.md#enabled-in-project-settings-but-not-installed)。

> [!TIP]
>
> 如果您是插件作者，正在测试磁盘上的插件副本，请从 shell 使用 `--plugin-dir` 启动 Claude Code，以便为一个会话加载它，而不是安装它。请参阅 [为一个会话加载插件的标志](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md#flags-that-load-a-plugin-for-one-session)。

### 来自您的 claude.ai 账户的插件

您的 claude.ai 账户是插件的单独来源，与您安装的市场并列：

* **同步的内容**：您为 claude.ai 账户打开的每个插件，以及您的组织为其成员打开的每个插件。在终端会话中，每次您在使用该账户登录时启动 Claude Code 时，它们在后台同步；在 Cowork 会话中，它们在会话启动时下载。
* **在哪里查看**：在 `/plugin` 中，以及在 `claude plugin list` 中 ID 为 `<name>@synced` 的条目下。您可以在自己的作用域中将其关闭，除非您的组织要求启用它。
* **不会反向同步的内容**：您使用 `/plugin` 或 `claude plugin install` 安装的插件保留在此机器上，不会添加到您的 claude.ai 账户。

有关同步时间、登录要求和关闭同步，请参阅 [从 claude.ai 同步的插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)。

### 从 shell 安装

在 shell 中运行 `claude plugin install` 以安装插件，而无需启动 Claude Code 会话，例如从设置脚本。

* **作用域**：默认为用户作用域。传递 `--scope project` 或 `--scope local` 以更改它。
* **加载插件**：启动新会话，或在已打开的会话中运行 `/reload-plugins`。
* **新机器上的市场**：在还没有人打开过交互式 Claude Code 会话的机器上，官方市场未注册，因此从它安装的脚本在安装前运行 `claude plugin marketplace add anthropics/claude-plugins-official`。请参阅[从 shell 添加和安装](#add-and-install-from-your-shell)。

```bash theme={null}
claude plugin install formatter@your-org --scope project
```

在终端中，命令完成时打印 `Installed plugin: formatter@your-org (scope: project)`。

某些插件通过运行其市场命名的命令来安装，称为 [`command` 源](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference#command-plugin-source)。`claude plugin install` 会向您显示该命令，并要求您在其运行前接受它。脚本没有人来回答该提示，因此在那里传递 `--yes` 以接受它。

有关其他 `claude plugin install` 标志，请参阅 [plugin install](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md#plugin-install)。

## 添加市场

当您想要的插件不在 Anthropic 官方市场中时，您才需要本节，例如同事发布的插件。

市场是插件的目录，Claude Code 必须了解市场才能从中安装。您添加一次市场。之后，其插件出现在 **Discover** 选项卡上，并使用 `/plugin install <plugin>@<marketplace>` 在会话中或 `claude plugin install <plugin>@<marketplace>` 在 shell 中安装，其中 `<marketplace>` 是市场注册的名称。要在一个步骤中同时执行两者，请参阅 [用一条命令添加市场并安装](#add-a-marketplace-and-install-in-one-command)。

在 Claude Code 会话中，运行 `/plugin marketplace add` 后跟市场的来源：GitHub 存储库、任何主机上的 git 存储库、本地目录或文件，或托管的 `marketplace.json`。

| 来源 | 输入内容 | 示例 |
| :- | :- | :- |
| GitHub 仓库 | `owner/repo`。添加 `#ref` 以固定分支或标签。 | `/plugin marketplace add anthropics/claude-plugins-official`，或 `/plugin marketplace add your-org/plugins#v1.2.0` 以固定 `v1.2.0` 标签 |
| 任何主机上的 Git 仓库 | 完整的克隆 URL。添加 `#ref` 以固定分支或标签。 | `/plugin marketplace add https://gitlab.example.com/your-group/your-marketplace.git#v1.0.0` |
| 本地目录或文件 | 指向包含 `.claude-plugin/marketplace.json` 的目录或该 JSON 文件本身的相对或绝对路径。相对路径请以 `./` 或 `../` 开头，因为 Claude Code 会将裸 `name/name` 视为 GitHub 仓库。 | `/plugin marketplace add ./my-marketplace` |
| 托管的 `marketplace.json` | 其 `https://` URL | `/plugin marketplace add https://example.com/marketplace.json` |

从 shell，`claude plugin marketplace add` 采用相同的来源。

> [!TIP]
>
> `/plugin market` 也可作为 `/plugin marketplace` 的较短形式。

在每个 URL 上包含 `https://` 前缀，或对 SSH 使用 `git@host:path` 形式。如果您输入裸 `gitlab.example.com/your-group/your-marketplace.git`，Claude Code 将其读取为 GitHub `owner/repo` 简写并拒绝它。

要确认添加成功，请在 Claude Code 会话中运行 `/plugin`，并在 **Marketplaces** 选项卡上查找该市场。如果添加失败，请在[插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#add-a-marketplace)中查找对应的错误消息。

### 用一条命令添加市场并安装

要从您尚未添加的市场安装插件，请在安装命令中使用 `--marketplace` 命名市场来源，可以在会话中或从 shell 中执行。来源采用 [与 `/plugin marketplace add` 相同的形式](#add-a-marketplace)，例如 GitHub `owner/repo`、git URL 或本地路径。单独给出插件名称，不带 `@marketplace` 后缀。

#### 在会话中添加和安装

在 Claude Code 会话中运行 `/plugin install`，并指定插件和来源。需要 Claude Code v2.1.275 或更高版本。在会话中，来源不能包含空格。

```text theme={null}
/plugin install deploy-helper --marketplace your-org/plugins
```

在 v2.1.339 或更高版本上，如果您输入的命令使用 `owner/repo` 之类的 git 地址，插件会在用户作用域安装，无需确认步骤。在更早的版本上，或者使用本地路径或托管的 `marketplace.json` URL 时，您需要确认尚未添加的市场。然后您在插件的详细信息中选择[安装作用域](#choose-an-install-scope)。

#### 从 shell 添加和安装

在 shell 中，无需启动会话，运行 `claude plugin install` 并指定插件和来源。需要 Claude Code v2.1.292 或更高版本。

```bash theme={null}
claude plugin install deploy-helper --marketplace your-org/plugins
```

shell 命令添加市场时没有确认步骤。您已从该来源添加的市场会被重用。新市场会经过与 `claude plugin marketplace add` 相同的[组织策略检查](https://code.claude.com/docs/zh-CN/plugins/org.md#restrict-what-users-can-install)后添加，并且即使您传递 `--scope project`，也会在您的用户设置中声明。

如果您尚未添加该市场，您的终端会显示 `Added marketplace: <name> (declared in user settings)`，然后该命令会[安装插件](#install-from-your-shell)。

### 从 git 地址安装

要直接从插件的 git 仓库安装插件，请在终端会话中使用该仓库的地址运行 `/plugin install`。使用 GitHub `owner/repo`、不带用户名的 `https://` 克隆 URL 或 `git@` 地址。Claude Code 安装时没有确认步骤，因此请先克隆该仓库并[阅读插件的源代码](https://code.claude.com/docs/zh-CN/plugins/security.md#review-a-plugin-before-you-install)。需要 Claude Code v2.1.337 或更高版本。

请自行输入 `/plugin install`，然后输入或粘贴地址，如下例所示：

```text theme={null}
/plugin install your-org/deploy-helper
```

当仓库包含一个插件时，Claude Code 会在[用户作用域](#choose-an-install-scope)安装它并运行 `/reload-plugins`。如果有多个插件，您会看到它们的名称。使用 `/plugin install <plugin>@<marketplace>` 安装其中一个。

### 添加私有市场

私有市场是您需要凭证才能克隆的存储库中的市场，在 GitHub 或任何其他 git 主机上。您使用与公共市场相同的 `/plugin marketplace add` 或 `claude plugin marketplace add` 命令添加它。Claude Code 使用已在您的机器上的 git 凭证克隆它，从不提示，因此每种连接方式都有要求：

* **HTTPS**：您的 git 凭据助手适用，因此您使用 `gh auth login`、macOS Keychain 或 `git-credential-store` 设置的访问权限有效。git 的提示和 askpass 程序均被关闭，包括在 `GIT_ASKPASS` 中设置的程序，因此当 git 需要询问凭据时，克隆会直接失败而不是提示。
* **SSH**：主机必须已在您的 `known_hosts` 文件中，密钥必须在没有密码短语提示的情况下工作。如果您的 git 设置在 `GIT_SSH_COMMAND`、`GIT_SSH` 或您的 git 配置的 `core.sshCommand` 中命名 SSH 程序，Claude Code 运行该程序。
* **GitHub `owner/repo` shorthand**：Claude Code 检查您的 SSH 密钥是否向 `github.com` 认证，如果认证则通过 SSH 克隆，如果不认证则通过 HTTPS 克隆。设置 [`CLAUDE_CODE_PLUGIN_PREFER_HTTPS=1`](https://code.claude.com/docs/zh-CN/env-vars#variables) 以跳过该检查并始终通过 HTTPS 克隆。

当您运行 `/plugin install`、`/plugin marketplace update` 和 `claude plugin update` 时，相同的凭证适用。

在 GitHub Enterprise Server 主机上，请参阅 [GHES 上的插件市场](https://code.claude.com/docs/zh-CN/github-enterprise-server.md#plugin-marketplaces-on-ghes) 了解每个操作需要的凭证。

如果您的组织通过托管设置为您注册市场，您不需要自己添加它。请参阅 [预安装和要求插件](https://code.claude.com/docs/zh-CN/plugins/org.md#pre-install-and-require-plugins)。

### 从 claude.ai 添加市场

在[插件从您的 claude.ai 账户同步](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)的终端会话中，claude.ai 也可以为您列出插件市场，例如您的组织的插件库和您自己的 claude.ai 上传。您通过其名称而不是来源添加其中之一。从 claude.ai 添加市场需要 Claude Code v2.1.273 或更高版本。

从 `/plugin` 面板或从 shell 添加 claude.ai 市场：

* **在会话中**：运行 `/plugin` 并转到 **Marketplaces** 选项卡，该选项卡列出来自 claude.ai 的市场。在那里选择一个以添加它。
* **从 shell 中**：运行 `claude plugin marketplace list`，它在 `From claude.ai:` 部分中打印它们。然后使用 `--claudeai` 标志和列表中显示的名称运行 `claude plugin marketplace add`。

例如，此命令添加名为 `claudeai-organization-library` 的市场：

```bash theme={null}
claude plugin marketplace add --claudeai claudeai-organization-library
```

Claude Code 在以 `claudeai-` 开头的本地名称下注册市场，该名称源自 claude.ai 列出的名称。例如，列为"Organization library"的市场变为 `claudeai-organization-library`。通过该名称安装其插件，例如使用 `claude plugin install <plugin>@claudeai-organization-library`。

如果您登出或登录到不同的 claude.ai 组织，市场保持配置但不显示插件，您已从中安装的插件继续加载。

`From claude.ai:` 部分也可以列出通过 claude.ai 共享的基于 git 的市场，并为每个市场打印来源。通过该来源添加它们，如 [添加市场](#add-a-marketplace) 中所示，而不是使用 `--claudeai`。

## 管理已安装的插件

`/plugin` 中的 **Installed** 选项卡列出您的插件，以及启用、禁用、更新或卸载每个插件的操作。在 Claude Code 会话中，运行 `/plugin` 并按 **Tab** 到达它，或运行 `/plugin enable`、`/plugin disable` 或 `/plugin uninstall` 以打开面板并在那里进行更改。

除您收藏的插件外，已禁用的插件会分组显示在列表底部的折叠标题下。在列表上使用这些键：

* 输入以按名称或描述过滤。
* 按 **Space** 启用或禁用所选插件，按 **f** 将其收藏。
* 按 **Enter** 打开插件的详细信息。

插件的详细信息菜单提供 **Disable plugin** 或 **Enable plugin**、**Update now** 和 **Uninstall**。接受设置的插件还会显示两个更多项目，一个插件可以同时显示两者：

* **Configure options**：当插件的清单声明您可以更改的 [`userConfig` 选项](https://code.claude.com/docs/zh-CN/plugins/manifest-reference#user-configuration)时显示。打开这些选项的对话框
* **Configure**：当市场插件包含[捆绑的 MCP 服务器](https://code.claude.com/docs/zh-CN/plugins/components.md#include-a-packaged-mcpb-server)时显示。设置该服务器自身的 `user_config` 设置

该选项卡也可以显示 **Managed** 范围的插件。您的组织通过[托管设置](https://code.claude.com/docs/zh-CN/settings.md#settings-files)安装了这些，您无法在此处启用、禁用或卸载它们。

对于您的组织在 claude.ai 上要求的同步插件，请参阅 [管理从 claude.ai 同步的插件](#manage-plugins-synced-from-claude-ai)。

当您关闭 `/plugin` 面板并在其中进行待处理更改时，Claude Code 为您运行 `/reload-plugins` 以应用它们。如果重新加载会[使提示缓存失效](https://code.claude.com/docs/zh-CN/prompt-caching.md#enabling-or-disabling-a-plugin)，它会警告并改为保留更改待处理。运行 `/reload-plugins --force` 以应用它们。

### 管理从 claude.ai 同步的插件

`/plugin` 中的 **Installed** 选项卡也列出[从您的 claude.ai 账户同步的插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)。同步插件在 Claude Code v2.1.273 或更高版本的终端会话中出现。

* **启用或禁用**：使用 **Installed** 选项卡，除非您的组织将插件标记为必需。
* **移除**：在 claude.ai 上关闭插件。

当 Claude Code 将添加或删除的插件同步到交互式会话中时，您会在该会话中看到 `Plugins changed. Run /reload-plugins to activate.`。在该会话中运行 `/reload-plugins` 以加载更改，或将其留到下次启动 Claude Code 时。

### 卸载项目启用的插件

当您为此存储库的 `.claude/settings.json` 启用的插件选择 **Uninstall** 时，无论是从 **Installed** 选项卡还是使用 `/plugin uninstall`，Claude Code 都会询问是为您禁用它还是为所有人卸载它：

* **Disable for me**：Claude Code 在您的 `.claude/settings.local.json` 中为插件写入 `false`，并为项目保留其已安装状态。
* **Uninstall for everyone**：Claude Code 从共享的 `.claude/settings.json` 中删除插件。

### 查看已安装插件为您的会话添加的内容

在 shell 中，为已安装的插件运行 `claude plugin details <name>`。`Always-on` 行是插件添加到启用它的每个会话的令牌数，每个组件行显示哪个 skill 或 agent 贡献最多。有关完整输出和每个数字的含义，请参阅 [测量插件的成本](https://code.claude.com/docs/zh-CN/plugins/measure.md#measure-what-a-plugin-costs)。

### 查找您不再使用的插件

在 `/plugin` 中的 **Installed** 选项卡上，查看 [**Not used recently** 标题](https://code.claude.com/docs/zh-CN/plugins/measure.md#not-used-recently-in-/plugin)下仍会增加启动和上下文成本的未使用插件，然后禁用或卸载它们。

### 具有依赖项的插件

插件可以声明它依赖的其他插件。当您从市场安装、禁用或卸载这样的插件时，Claude Code 也对这些依赖项进行操作：

* **Install**：Claude Code 也在相同范围安装并启用插件的声明依赖项。成功消息列出它们。
* **Enable**：Claude Code 也启用已安装但禁用的插件的依赖项。如果声明的依赖项未安装，启用失败，消息告诉您先安装它。
* **Disable**：当另一个启用的插件仍需要您命名的插件时，Claude Code 拒绝并打印以正确顺序禁用两者的链式命令。
* **Uninstall**：自动安装的依赖项保留到您在 shell 中运行 `claude plugin prune` 为止；请参阅 [plugin prune](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md#plugin-prune)。

如果您改为使用 `--plugin-dir` 加载插件，请参阅 [在本地测试插件及其依赖](https://code.claude.com/docs/zh-CN/plugins/dependencies.md#test-a-plugin-and-its-dependency-locally)。

### 从 shell 管理插件

您也可以在不启动 Claude Code 会话的情况下管理插件。在 shell 中，运行 `claude plugin install`、`enable`、`disable` 或 `uninstall` 作为普通终端命令；它们更改 `/plugin` 面板所做的相同设置。每个都采用 `--scope` 以针对一个范围，并在您省略它时使用默认范围：

* `enable` 和 `disable` 作用于其设置已列出插件的最具体范围。
* `install` 和 `uninstall` 作用于用户范围。

例如，这些命令禁用并重新启用插件，然后在项目范围卸载它：

```bash theme={null}
claude plugin disable formatter@your-org
claude plugin enable formatter@your-org
claude plugin uninstall formatter@your-org --scope project
```

## 保持插件更新

当插件来自的市场打开了自动更新时，插件会自动更新。会话启动后，Claude Code 刷新这些市场并更新您从中安装的插件的磁盘副本。

要在正在运行的会话中加载新版本，请运行 [`/reload-plugins`](https://code.claude.com/docs/zh-CN/plugins/cli-reference#reload-plugins)。否则，它们会在您下次启动 Claude Code 时加载。

这些是每种市场类型的自动更新默认值：

* **默认开启**：`claude-plugins-official` 和其他 [官方市场名称](https://code.claude.com/docs/zh-CN/plugins/security.md#official-marketplace-names)（除了 `knowledge-work-plugins` 和 `first-party-plugins`）以及 [从 claude.ai 添加的市场](#add-from-claude-ai)。
* **默认关闭**：大多数其他市场，包括社区市场、第三方市场和本地开发市场。

有关自动更新何时运行、它跳过哪些插件以及关闭它的环境变量，请参阅 [自动更新何时运行](https://code.claude.com/docs/zh-CN/plugins/loading.md#when-auto-update-runs)。

### 为市场打开或关闭自动更新

在 Claude Code 会话中，运行 `/plugin` 并转到 **Marketplaces** 选项卡。选择市场以打开其菜单，然后打开或关闭自动更新。

### 立即更新插件

要更新单个插件，请在会话中于 `/plugin` 的 **Installed** 选项卡上打开该插件并选择 **Update now**，或在 shell 中运行 `claude plugin update <plugin>@<marketplace>`。

没有可一次性更新所有插件的命令。要一次性更新您从某个市场安装的插件，请转到 `/plugin` 中的 **Marketplaces** 选项卡，选择该市场，然后选择 **Update marketplace**。这会刷新该市场的列表，更新您从中安装的插件，并报告留待您自行更新的任何插件。具有 [`command` 源](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference#command-plugin-source) 的插件，或其市场条目设置了 `headersHelper` 命令的插件，不会通过这种方式更新，因此您需要在 **Installed** 选项卡上该插件的视图中更新它，或使用 `claude plugin update <plugin>@<marketplace>` 进行更新。

如果您在 shell 中运行不带名称的 `claude plugin marketplace update`，它会刷新每个市场的列表，但会将您已安装的插件保留在当前版本。

### 从私有市场自动更新

对于私有市场，请参阅 [后台自动更新对凭据的处理](https://code.claude.com/docs/zh-CN/plugins/host-marketplace.md#what-background-auto-update-does-with-credentials) 了解后台自动更新如何通过 SSH 和 HTTPS 认证，以及 [排查插件问题](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#add-a-marketplace) 了解您在失败时看到的消息。

## 管理市场

`/plugin` 中的 **Marketplaces** 选项卡列出您注册的每个市场及其来源。选择一个以浏览其插件、更新其列表、打开或关闭自动更新，或删除它。

您也可以使用命令从 shell 或会话内列出、更新和删除市场：

| 操作 | 在 shell 中 | 在会话内 |
| :- | :- | :- |
| 列出市场 | `claude plugin marketplace list` | `/plugin marketplace list` |
| 更新某个市场的列表 | `claude plugin marketplace update <name>` | `/plugin marketplace update <name>` |
| 删除市场 | `claude plugin marketplace remove <name>` | `/plugin marketplace remove <name>` |

删除市场可能会[卸载您从中安装的插件](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md#plugin-marketplace-remove)。**Marketplaces** 选项卡中的 **Remove marketplace** 选项会在您确认前列出这些插件。

## 在 VS Code 中管理插件

要在 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)中管理插件，请在输入框中输入 `/plugins` 以打开插件对话框。您在其中所做的更改将应用于该 VS Code 窗口中打开的会话。

### 在 VS Code 中配置插件

安装完成后，会出现一个表单，要求您填写插件中尚未设置且没有默认值的必需[配置选项](https://code.claude.com/docs/zh-CN/plugins/components.md#user-configuration)。要设置或更改任何选项，请点击插件所在行上的 **Configure options** 齿轮图标。如果该行显示的是 **More actions**（三个点）按钮，请从其菜单中选择 **Configure options**。

敏感文本字段会被遮盖，您之前保存的密钥会显示 **(unchanged)**。将字段留空即可保留已保存的值。在 **Configure options** 打开的表单中保存更改后，打开的会话会重新加载其插件，插件对话框会显示 **Restart Claude to apply plugin changes**。

### 在 VS Code 中关闭或卸载插件

要关闭某个插件，请输入 `/plugins`，然后使用 **Plugins** 标签页中该插件所在行上的开关。如果您项目中共享的 `.claude/settings.json` 启用了该插件，VS Code 扩展会先进行询问。选择 **Disable for me** 仅为您自己关闭它，或选择 **Disable for everyone** 以更改该文件。

从插件所在行上显示的[作用域](#choose-an-install-scope)卸载插件的方式取决于 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)：

* **设置开启**：在该行上选择 **More actions > Uninstall**
* **设置关闭**：点击该行上的垃圾桶图标

### 在 VS Code 中管理市场

要添加、更新或移除市场，请输入 `/plugins` 并打开 **Marketplaces** 标签页：

* 输入 GitHub 仓库、URL 或本地路径以添加市场
* 点击刷新图标以更新市场的插件列表
* 点击垃圾桶图标以移除市场。在确认之前，请检查提示中列出的已安装插件，因为移除市场可能会[卸载它们](#manage-marketplaces)

## 后续步骤

* [Anthropic 的市场](https://code.claude.com/docs/zh-CN/plugins/anthropic-marketplaces.md)：在哪里浏览官方市场的插件
* [插件加载参考](https://code.claude.com/docs/zh-CN/plugins/loading.md)：为什么插件加载、未加载或在更新后未更改
* [插件安全和信任](https://code.claude.com/docs/zh-CN/plugins/security.md)：在从您不认识的市场安装插件前要查看的内容
* [排查插件问题](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md)：安装和市场错误消息及其修复
* [创建插件](https://code.claude.com/docs/zh-CN/plugins/create.md)：构建您自己的
