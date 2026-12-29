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

# Anthropic 的插件市场

> 获取 Anthropic 为 Claude Code 提供的官方插件市场，浏览其中的插件，并从已弃用的市场迁移。

Anthropic 为 Claude Code 提供的官方插件市场是 [`anthropics/claude-plugins-official`](https://github.com/anthropics/claude-plugins-official) GitHub 仓库中的插件目录。当您在 Claude Code 会话中从该市场安装插件时，需要在 `@` 后面输入市场的名称，如 `/plugin install commit-commands@claude-plugins-official`。

> [!NOTE]
>
> 这些情况在其他页面上有介绍：
>
> * **如何安装插件**：请参阅[安装插件](https://code.claude.com/docs/zh-CN/plugins/install.md)
> * **安装失败**：请参阅[插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md)

转到你需要的页面部分：

* 要继续使用社区市场中的插件，请参阅[已弃用的 `claude-community` 市场](#add-the-community-marketplace)。
* 要在官方市场中查找插件，请参阅[在官方市场中查找插件](#find-plugins-in-the-official-marketplace)。

## Anthropic 的插件市场

市场是一个插件目录，由仓库在其 `.claude-plugin/marketplace.json` 文件中定义。除官方的 `claude-plugins-official` 市场外，Anthropic 还发布主题特定的市场，例如 `anthropics/skills` 和 `anthropics/knowledge-work-plugins`，您可以在 Claude Code 会话中使用 `/plugin marketplace add <owner>/<repo>` 添加。

Claude Code 会在您首次启动交互式终端会话时添加官方市场，除非[托管策略](https://code.claude.com/docs/zh-CN/plugins/org.md#allow-the-official-marketplace-and-your-own)或 `CLAUDE_CODE_DISABLE_OFFICIAL_MARKETPLACE_AUTOINSTALL` 变量阻止了它。如果缺少官方市场，请参阅[市场 `claude-plugins-official` 未找到](https://code.claude.com/docs/zh-CN/plugins/troubleshooting#marketplace-claude-plugins-official-not-found)。

### 已弃用的 `claude-community` 市场

社区市场，即 [`anthropics/claude-plugins-community`](https://github.com/anthropics/claude-plugins-community) 中的 `claude-community`，已弃用，您从中安装的插件可能会停止加载。

如果您[使用 claude.ai 账户登录 Claude Code](https://code.claude.com/docs/zh-CN/plugins/loading.md#sign-in-requirements-for-terminal-sync)，请切换到该插件在 claude.ai 上的副本以继续使用它：

1. 在 [claude.ai/plugins](https://claude.ai/plugins) 将该插件添加到您的账户，然后重新启动 Claude Code，它会[在后台下载该插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#sync-timing-in-terminal-sessions)。
2. 要确认下载，请在 shell 中运行 `claude plugin list`，并在 `Synced from claude.ai` 下查找 `<plugin>@synced`。在您禁用社区副本之前，它可能显示为未加载。
3. 在 shell 中运行 `claude plugin disable <plugin>@claude-community`，以便您的下一个会话[加载 claude.ai 副本](https://code.claude.com/docs/zh-CN/plugins/loading.md#name-conflicts)。对于在项目作用域安装的插件，请在该项目中使用 `--scope local` 运行该命令，以便仅为您自己禁用它。

如果您使用其他方式登录，或者该插件不在 claude.ai 上或未同步，请在[官方市场](#find-plugins-in-the-official-marketplace)或[其作者的市场](#third-party-marketplaces)中查找它。安装后，使用第 3 步中的命令禁用社区副本。

### 已弃用的 `claude-code-plugins` 市场

> [!WARNING]
>
> `anthropics/claude-code` 中的 `claude-code-plugins` 市场已弃用。要添加插件，请在 shell 中运行 `claude plugin install <plugin>@claude-plugins-official`，并跳过任何运行 `/plugin marketplace add anthropics/claude-code` 的教程步骤。

除非您安装了下面两个插件之一，否则可以保持您的 `claude-code-plugins` 插件和该市场不变。它们会从 `claude-plugins-official` 仓库进行更新。

* **`ralph-wiggum`**：此插件现在名为 `ralph-loop`，其命令以 `/ralph-loop:` 开头。如果这些命令不可用，请在 shell 中运行 `claude plugin install ralph-loop@claude-plugins-official`。
* **`claude-opus-4-5-migration`**：此插件已停用，请在 shell 中运行 `claude plugin uninstall claude-opus-4-5-migration@claude-code-plugins` 将其移除。

如果有任何其他插件停止工作，请参阅[插件已安装但无法工作](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#plugin-installed-but-not-working)。

## 在官方市场中查找插件

默认情况下，Claude Code 为你添加了官方市场 `claude-plugins-official`。它列出的大部分内容来自合作伙伴和其他作者，而不是来自 Anthropic：工具供应商发布连接 Claude Code 到其服务的插件，Anthropic 维护一个较小的自己的插件集，例如 `commit-commands`、`code-review`、`feature-dev` 和[语言服务器插件](https://code.claude.com/docs/zh-CN/plugins/code-intelligence.md)。目录经常变化，所以此页面不列出它。

要查看其中的内容，请在 Claude Code 会话中使用 `/plugin` 的 **Discover** 选项卡（你可以搜索），或在网络上浏览 [Claude Marketplace](https://claude.com/marketplace/plugins)。

## 从 Anthropic 的市场浏览和安装

你可以在 Claude Code、网络或 GitHub 上搜索 Anthropic 的市场中的插件：

* **在 Claude Code 中，通过浏览**：在交互式会话中运行 `/plugin`。其 **Discover** 选项卡列出了你的市场中的插件。
* **在 Claude Code 中，按名称**：在会话中运行 `/plugin install <name>`，它会在您的市场中查找该名称。如果插件在其中某个市场中，则会在 `/plugin` 面板中[打开其详细信息](https://code.claude.com/docs/zh-CN/plugins/install.md#install-a-plugin)。如果不在，您会看到 `Plugin "<name>" not found in any marketplace`。
* **在网络上**：在 [Claude Marketplace](https://claude.com/marketplace/plugins) 上搜索完整目录，它显示安装计数并标记一些插件为 **Anthropic verified**。
* **在 GitHub 上**：打开市场存储库中的 `.claude-plugin/marketplace.json`，例如 [`anthropics/claude-plugins-official`](https://github.com/anthropics/claude-plugins-official)。该文件就是目录本身。

Anthropic 的目录与这些市场分开。该目录是 claude.ai 上的目录。你从 claude.ai 上的目录添加的插件通过[账户同步](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)到达 Claude Code。要在那里列出你自己的插件，请参阅[提交到 Anthropic 的目录](https://code.claude.com/docs/zh-CN/plugins/publish.md#submit-to-anthropics-directory)。

要从桌面应用或脚本安装，或查看云会话加载的内容，请参阅[安装插件](https://code.claude.com/docs/zh-CN/plugins/install.md)。

## 第三方市场

许多流行的插件不在任何 Anthropic 市场中。它们在其作者自己的市场中，通常是一个 GitHub 存储库，其根目录中有 `.claude-plugin/marketplace.json`。

Anthropic 不审查第三方市场，所以在添加一个之前，请阅读[插件安全和信任](https://code.claude.com/docs/zh-CN/plugins/security.md)。

要使用第三方市场，在 Claude Code 会话中使用 `/plugin marketplace add <owner>/<repo>` 添加其存储库，然后使用 `/plugin install <plugin>@<marketplace-name>` 安装。市场名称是该 `marketplace.json` 的 `name` 字段，Claude Code 在添加市场后会打印它。

有关添加市场的其他方式，请参阅[添加市场](https://code.claude.com/docs/zh-CN/plugins/install.md#add-a-marketplace)。

## 后续步骤

* [安装和管理插件](https://code.claude.com/docs/zh-CN/plugins/install.md)：从这些市场之一安装插件并选择范围
* [插件安全和信任](https://code.claude.com/docs/zh-CN/plugins/security.md)：插件可以在你的机器上做什么，以及在安装前如何审查插件
* [代码智能插件](https://code.claude.com/docs/zh-CN/plugins/code-intelligence.md)：安装官方市场的语言服务器插件之一
* [创建市场](https://code.claude.com/docs/zh-CN/plugins/create-marketplace.md)：在 Anthropic 的市场旁边运行你自己的市场
