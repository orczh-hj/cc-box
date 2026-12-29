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

# 在 VS Code 中使用 Claude Code

> 为 VS Code 或 Cursor 安装 Claude Code 扩展并登录，然后在文件旁边的聊天面板中与 Claude 开始您的第一次对话。

Claude Code 扩展会在 VS Code 中您正在处理的文件旁边添加一个聊天面板。无论您是在编写代码、文档还是笔记，Claude 都可以读取、创建和编辑项目中的文件并运行命令。您可以在编辑器中审查它的计划和编辑。

该扩展是在 VS Code 中使用 Claude Code 的推荐方式，您也可以在 Cursor 以及其他基于 VS Code 构建的编辑器中安装它。

其他 VS Code 扩展页面涵盖以下主题：

* [使用 VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code-guide.md)
  * [VS Code 扩展的组成部分](https://code.claude.com/docs/zh-CN/vs-code-guide.md#other-ways-to-open-claude-code)
  * [与 Claude 聊天](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-chat-panel)
  * [附加文件、切换模型和运行命令](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-prompt-box)
  * [为提示词添加上下文](https://code.claude.com/docs/zh-CN/vs-code-guide.md#add-context-to-a-prompt)
  * [避免将您的选择和打开的文件包含在消息中](https://code.claude.com/docs/zh-CN/vs-code-guide.md#keep-your-selection-and-open-file-out-of-your-messages)
  * [让 Claude 读取您的终端命令和打开的标签页](https://code.claude.com/docs/zh-CN/vs-code-guide.md#let-claude-read-your-terminal-commands-and-open-tabs)
  * [让 Claude 先询问，或关闭终端和标签页访问](https://code.claude.com/docs/zh-CN/vs-code-guide.md#control-access-to-your-terminal-and-tabs)
  * [在 Claude 工作时排队发送消息](https://code.claude.com/docs/zh-CN/vs-code-guide.md#queue-a-message-while-claude-works)
  * [更改模型和 effort 级别](https://code.claude.com/docs/zh-CN/vs-code-guide.md#change-the-model-and-effort-level)
  * [处理 Claude 的回复](https://code.claude.com/docs/zh-CN/vs-code-guide.md#work-with-responses)
  * [查看回复中的图表](https://code.claude.com/docs/zh-CN/vs-code-guide.md#mermaid-diagrams-in-responses)
  * [检查上下文使用情况和提示词缓存](https://code.claude.com/docs/zh-CN/vs-code-guide.md#prompt-box-indicators)
  * [控制和审查编辑](https://code.claude.com/docs/zh-CN/vs-code-guide.md#review-and-undo-edits)
  * [切换权限模式](https://code.claude.com/docs/zh-CN/vs-code-guide.md#switch-permission-modes)
  * [在 Claude 开始前审查计划](https://code.claude.com/docs/zh-CN/vs-code-guide.md#review-a-plan)
  * [审查建议的编辑](https://code.claude.com/docs/zh-CN/vs-code-guide.md#review-a-proposed-edit)
  * [在 Claude 编辑后审查更改](https://code.claude.com/docs/zh-CN/vs-code-guide.md#review-a-sessions-changes)
  * [使用检查点回退](https://code.claude.com/docs/zh-CN/vs-code-guide.md#rewind-with-checkpoints)
  * [提交更改并打开 Pull Request](https://code.claude.com/docs/zh-CN/vs-code-guide.md#commit-changes-and-open-a-pull-request)
  * [编辑 Jupyter 笔记本](https://code.claude.com/docs/zh-CN/vs-code-guide.md#work-with-jupyter-notebooks)
  * [管理会话和后台任务](https://code.claude.com/docs/zh-CN/vs-code-guide.md#manage-sessions)
  * [恢复过去的对话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-past-conversations)
  * [查找丢失的会话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#find-a-missing-session)
  * [从 claude.ai 恢复云端会话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-cloud-sessions-from-claude-ai)
  * [运行多个对话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#run-multiple-conversations)
  * [查看子代理和后台任务](https://code.claude.com/docs/zh-CN/vs-code-guide.md#monitor-background-processes)
  * [将正在运行的命令或子代理移至后台](https://code.claude.com/docs/zh-CN/vs-code-guide.md#move-a-running-command-or-subagent-to-the-background)
  * [重命名、归档或删除会话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#archive-or-restore-a-session)
  * [将会话整理成分组](https://code.claude.com/docs/zh-CN/vs-code-guide.md#organize-sessions-into-groups)
  * [筛选会话列表](https://code.claude.com/docs/zh-CN/vs-code-guide.md#filter-the-sessions-list)
  * [重新加载后继续对话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#continue-conversations-after-a-reload)
  * [连接 MCP 服务器、插件和 Chrome](https://code.claude.com/docs/zh-CN/vs-code-guide.md#connect-mcp-servers-plugins-and-chrome)
  * [通过 MCP 连接外部工具](https://code.claude.com/docs/zh-CN/vs-code-guide.md#connect-to-external-tools-with-mcp)
  * [管理插件](https://code.claude.com/docs/zh-CN/vs-code-guide.md#manage-plugins)
  * [使用 Chrome 自动执行浏览器任务](https://code.claude.com/docs/zh-CN/vs-code-guide.md#automate-browser-tasks-with-chrome)
* [VS Code 扩展设置和快捷键](https://code.claude.com/docs/zh-CN/vs-code-settings.md)
  * [更改常用设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#change-common-settings)
  * [打开或关闭 New Look 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)
  * [依赖 New Look 设置的控件](https://code.claude.com/docs/zh-CN/vs-code-settings.md#differences-with-new-look-off)
  * [选择聊天面板的打开位置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#choose-where-claude-lives)
  * [更改聊天面板的字体](https://code.claude.com/docs/zh-CN/vs-code-settings.md#change-the-font)
  * [避免将已排除或被 gitignore 忽略的文件中的选择内容包含在消息中](https://code.claude.com/docs/zh-CN/vs-code-settings.md#selected-text-from-excluded-or-ignored-files)
  * [使用或关闭建议的提示词](https://code.claude.com/docs/zh-CN/vs-code-settings.md#use-or-turn-off-suggested-prompts)
  * [VS Code 扩展设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#extension-settings)
  * [权限和上下文设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#permission-and-context-settings)
  * [外观设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#appearance-settings)
  * [键盘和会话设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#keyboard-and-session-settings)
  * [启动设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#startup-settings)
  * [使用输入框的命令菜单](https://code.claude.com/docs/zh-CN/vs-code-settings.md#command-menu)
  * [VS Code 命令和快捷键](https://code.claude.com/docs/zh-CN/vs-code-settings.md#vs-code-commands-and-shortcuts)
  * [用于打开和导航 Claude Code 的命令](https://code.claude.com/docs/zh-CN/vs-code-settings.md#commands-to-open-and-navigate-claude-code)
  * [用于提示词和编辑的命令](https://code.claude.com/docs/zh-CN/vs-code-settings.md#commands-for-prompts-and-edits)
  * [用于会话、日志和注销的命令](https://code.claude.com/docs/zh-CN/vs-code-settings.md#commands-for-sessions-logs-and-sign-out)
  * [使用屏幕阅读器](https://code.claude.com/docs/zh-CN/vs-code-settings.md#use-a-screen-reader)
  * [使用屏幕阅读器浏览对话](https://code.claude.com/docs/zh-CN/vs-code-settings.md#move-through-a-conversation-with-a-screen-reader)
  * [使用键盘更改批准的保存位置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#change-where-a-permission-approval-is-saved)
  * [将 Claude Code CLI、脚本和链接连接到 VS Code](https://code.claude.com/docs/zh-CN/vs-code-settings.md#use-the-cli-and-launch-links)
  * [VS Code 扩展与 Claude Code CLI 对比](https://code.claude.com/docs/zh-CN/vs-code-settings.md#vs-code-extension-vs-claude-code-cli)
  * [在 VS Code 中运行 Claude Code CLI](https://code.claude.com/docs/zh-CN/vs-code-settings.md#run-cli-in-vs-code)
  * [在 CLI 中继续聊天面板中的对话](https://code.claude.com/docs/zh-CN/vs-code-settings.md#continue-a-conversation-in-the-cli)
  * [切换到终端模式](https://code.claude.com/docs/zh-CN/vs-code-settings.md#switch-to-terminal-mode)
  * [Claude Code CLI 如何连接到 VS Code](https://code.claude.com/docs/zh-CN/vs-code-settings.md#the-built-in-ide-mcp-server)
  * [CLI 发送的编辑器上下文](https://code.claude.com/docs/zh-CN/vs-code-settings.md#editor-context-the-cli-sends)
  * [IDE MCP 服务器的连接安全性](https://code.claude.com/docs/zh-CN/vs-code-settings.md#ide-server-connection-security)
  * [IDE MCP 服务器上的工具](https://code.claude.com/docs/zh-CN/vs-code-settings.md#ide-server-tools)
  * [在 hook 和权限规则中匹配 VS Code 诊断工具](https://code.claude.com/docs/zh-CN/vs-code-settings.md#cover-diagnostics-in-hooks-and-permission-rules)
  * [确认 Jupyter 笔记本单元格的运行](https://code.claude.com/docs/zh-CN/vs-code-settings.md#confirm-notebook-cell-runs)
  * [从其他工具打开 Claude Code 标签页](https://code.claude.com/docs/zh-CN/vs-code-settings.md#launch-a-vs-code-tab-from-other-tools)
  * [分享插件安装链接](https://code.claude.com/docs/zh-CN/vs-code-settings.md#share-a-plugin-install-link)
  * [禁用或卸载 VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code-settings.md#uninstall-the-extension)
* [VS Code 扩展故障排除](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md)
  * [查找错误消息](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#fix-common-issues)
  * [按钮或命令缺失](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#a-button-or-command-is-missing)
  * [修复安装、启动和登录问题](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#fix-startup-and-sign-in-problems)
  * [无法安装 VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#extension-wont-install)
  * [Claude 图标不可见](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#spark-icon-not-visible)
  * [聊天面板为空白或无法加载](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#the-chat-panel-is-blank-or-couldn%E2%80%99t-load)
  * [聊天面板要求您登录](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#the-panel-asks-you-to-sign-in)
  * [Claude 没有响应](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#claude-code-never-responds)
  * [修复会话问题](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#fix-session-problems)
  * [对话仍在其他位置打开](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#the-conversation-is-still-open-somewhere-else)
  * [恢复的对话起初为空白](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#a-resumed-conversation-is-blank-at-first)
  * [对话冻结或未重新打开](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#a-conversation-was-not-reopened)
  * [恢复后计划模式处于关闭状态](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#plan-mode-is-off-after-you-resume)
  * [子代理下缺少 Run in background](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#the-run-in-background-action-is-missing-under-a-subagent)
  * [Claude 无法看到您的终端命令或打开的标签页](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#troubleshoot-access-to-your-terminal-and-tabs)
  * [修复快捷键](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#fix-keyboard-shortcuts)
  * [在 macOS 上按 Cmd+Esc 没有反应](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#cmd-esc-does-nothing-on-macos)
  * [Ctrl+J 在输入框中添加新行](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#ctrl-j-adds-a-new-line-in-the-prompt-box)
  * [听写或 Cloud 标签页在 TLS 检查代理后失败](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#dictation-or-the-web-tab-fails-behind-a-tls-inspecting-proxy)
  * [回复中的数学公式显示为代码而非方程式](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#a-formula-shows-as-raw-latex)
  * [卸载后 VS Code 扩展再次出现](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#an-uninstalled-extension-comes-back)
  * [卸载 VS Code 扩展后删除数据](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#remove-leftover-data)
  * [报告问题](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#report-a-problem)
  * [反馈已关闭](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#feedback-is-turned-off)

## 安装 VS Code 扩展

要安装适用于 VS Code 的 Claude Code 扩展，请选择您的编辑器，然后在打开的页面上点击 **Install**：

> [card] [为 VS Code 安装](vscode:extension/anthropic.claude-code)

> [card] [为 Cursor 安装](cursor:extension/anthropic.claude-code)

您也可以在编辑器的扩展视图中搜索"Claude Code"；对于其他基于 VS Code 构建的编辑器，也可以从 [Open VSX](https://open-vsx.org/extension/Anthropic/claude-code) 获取该扩展。

> [!NOTE]
>
> 扩展市场属于第三方软件，Anthropic 不为其背书、维护或审计。Anthropic 会将扩展提交至 Visual Studio Marketplace 和 Open VSX Registry 进行发布。

安装扩展后，请[打开 Claude Code 并登录](#get-started)。

### 前提条件

要使用 VS Code 扩展，您需要满足以下条件：

* VS Code 1.94.0 或更高版本
* [付费 Claude 套餐](https://claude.com/pricing)（Pro、Max、Ultra、Team 或 Enterprise），或者如果您为 API 用量付费，则需要 [Claude Console](https://platform.claude.com/) 账户

如果您的组织通过 Amazon Bedrock、Google Cloud、Microsoft Foundry 或其自己的网关提供 Claude，请参阅[登录并查看用量](#sign-in-and-check-usage)。

## 开始您的第一次对话

VS Code 扩展为聊天面板内置了自己的 Claude Code 副本，因此您只需登录即可。

> [!TIP]
>
> 如需在 VS Code 中获得引导式教程，请按 `Cmd+Shift+P`（Mac）或 `Ctrl+Shift+P`（Windows/Linux）打开命令面板，然后运行 **Claude Code: Open Walkthrough**。

在 VS Code 中打开项目后，请按照以下步骤向 Claude 提问并让它进行编辑：

**1. 打开聊天面板**

打开任意文件，然后点击编辑器右上角的 Claude 图标（一个橙色星芒图标）。如果没有该图标，请参阅 [Claude 图标不可见](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#spark-icon-not-visible)。

![VS Code 编辑器顶部，打开了一个文件，右上角的 Claude 图标被框出](https://mintcdn.com/claude-code/ixJJjRL6jU0loJl0/images/vs-code-editor-icon.png?fit=max\&auto=format\&n=ixJJjRL6jU0loJl0\&q=85\&s=d06871283abe8fab813f7a5774b25be6)

**2. 登录**

如果聊天面板显示登录界面，付费 Claude 套餐请点击 **Claude.ai subscription**；如果您为 API 用量付费，请点击 [**Anthropic Console**](#sign-in-with-an-anthropic-account)。然后在浏览器中完成登录。

**3. 提出问题**

在聊天面板底部的[输入框](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-prompt-box)中输入问题，然后按 `Enter`。默认情况下，Claude 可以看到您打开的是哪个文件以及您选中的文本，并且可以搜索和读取项目的其余部分来作答。

**4. 请求编辑**

让 Claude 修复打开的文件中的所有拼写错误。在 v2.1.283 或更高版本中，对话默认以[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#which-mode-a-session-starts-in)开始，因此 Claude 会直接进行编辑而不询问。如需先批准每项编辑，请[切换到 Manual 模式](https://code.claude.com/docs/zh-CN/vs-code-guide.md#switch-permission-modes)。

此屏幕截图显示了聊天面板中的一段对话，旁边是一个打开的文件：

![VS Code 编辑器，右侧打开了聊天面板，显示与 Claude 的对话](https://mintcdn.com/claude-code/hNjiHY9k1nEaBylM/images/vs-code-extension-interface.jpg?fit=max\&auto=format\&n=hNjiHY9k1nEaBylM\&q=85\&s=e9b6a7518c4c29f0bb86a233cc358ca8)

> [!NOTE]
>
> 屏幕截图显示的是自 v2.1.339 起桌面版 VS Code 首次安装时的默认设计。如果您的聊天面板看起来不同，请开启 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)。

## VS Code 扩展功能

完成第一次对话后，您可以使用 VS Code 扩展执行以下主要操作：

* **[与 Claude 聊天](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-chat-panel)**：将 Claude 指向文件、切换模型，并处理它的回复。
* **[控制和审查编辑](https://code.claude.com/docs/zh-CN/vs-code-guide.md#review-and-undo-edits)**：批准每项编辑、先审查计划，或撤销更改。
* **[管理会话和后台任务](https://code.claude.com/docs/zh-CN/vs-code-guide.md#manage-sessions)**：并行运行多个对话，并恢复过去的对话。
* **[连接其他工具](https://code.claude.com/docs/zh-CN/vs-code-guide.md#connect-mcp-servers-plugins-and-chrome)**：添加 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)和[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)，或让 Claude 使用 Chrome。
* **[登录并查看用量](#sign-in-and-check-usage)**：切换账户、使用提供商，并查看您的用量。

## 登录并查看用量

您可以通过 claude.ai 订阅、Claude Console 账户、[第三方提供商](#use-third-party-providers)或您组织的 [Claude apps 网关](#sign-in-to-a-claude-apps-gateway)使用 VS Code 扩展。

### 使用 Anthropic 账户登录

要登录，请在聊天面板的登录界面上点击与您账户对应的按钮，然后在浏览器中完成登录：

* **Claude.ai subscription**：使用 Pro、Max、Ultra、Team 或 Enterprise 套餐
* **Anthropic Console**：使用 Claude Console 账户并为 API 用量付费。登录时，Claude Code 会在您的 Console 组织中创建一个 API 密钥。
* **Anthropic Console (no API key)**：如果您看到此按钮，则可以[无需创建 API 密钥](https://code.claude.com/docs/zh-CN/authentication.md#sign-in-without-an-api-key)即可为 API 用量付费

如果登录期间浏览器没有打开，请在聊天面板中显示的 URL 处登录。回到 VS Code 后，粘贴您收到的授权码并点击 **Continue**。

### 切换账户或注销

VS Code 扩展和 [Claude Code CLI](https://code.claude.com/docs/zh-CN/vs-code-settings.md#vs-code-extension-vs-claude-code-cli) 共享同一个[已保存的登录](https://code.claude.com/docs/zh-CN/authentication.md#credential-management)。要查看或更改您正在使用的账户，请在[输入框](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-prompt-box)中输入 `/` 并选择以下条目之一：

* **Status**：查看您当前登录的账户
* **Switch account**：打开登录界面并使用其他账户登录
* **Sign out**：从您的 Anthropic 账户注销。您还会[丢失已保存的 MCP 服务器登录和插件密钥](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#not-logged-in-or-token-expired)。

如果您使用[第三方提供商](#use-third-party-providers)，则不会看到 **Sign out** 条目。在大多数情况下，您也不会看到 **Switch account** 条目。

### 使用第三方提供商

默认情况下，Claude Code 直接连接到 Anthropic 的 API。如果您通过 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry 使用 Claude，请按照以下步骤将 VS Code 扩展连接到该提供商：

**1. 关闭登录界面**

打开 [**Disable Login Prompt** 设置](vscode://settings/claudeCode.disableLoginPrompt)，或在 VS Code 设置中搜索 `claudeCode.disableLoginPrompt`，然后勾选该复选框。

**2. 设置您的提供商**

按照 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 或 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 的指南进行操作。

**3. 保存提供商的环境变量**

将提供商指南中的环境变量放入 `~/.claude/settings.json` 的 [`env`](https://code.claude.com/docs/zh-CN/settings-reference#env) 块中，以便扩展和 [Claude Code CLI](https://code.claude.com/docs/zh-CN/vs-code-settings.md#vs-code-extension-vs-claude-code-cli) 都能获取它们。`CLAUDE_CODE_USE_FOUNDRY` 就是其中一个例子。

使用第三方提供商时，需要 claude.ai 账户的功能不可用，例如[套餐用量条](#check-account-and-usage)、[语音听写](https://code.claude.com/docs/zh-CN/voice-dictation.md)以及[恢复云端会话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-cloud-sessions-from-claude-ai)。

### 登录 Claude apps 网关

如果您的组织运行 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)，那么在您的计算机上[设置网关 URL](https://code.claude.com/docs/zh-CN/claude-apps-gateway#set-the-gateway-url) 后，即可从聊天面板登录该网关。需要 Claude Code v2.1.316 或更高版本。

**1. 打开登录界面**

如果您看到的是对话而不是登录界面，请在输入框中输入 `/` 并选择 **Sign in to Cloud gateway**。如果您没有看到该条目，请选择 **Switch account**。

**2. 选择网关**

在登录界面上，点击标有 **Cloud gateway** 的按钮。

**3. 检查网关的身份**

将显示给您的网关 URL 以及任何证书指纹与管理员发布的信息进行比对。如果任一项不一致，请点击 **Cancel sign-in** 并告知您的管理员。否则，针对 URL 点击 **Sign in**，针对指纹点击 **Yes, trust this gateway**。

**4. 在浏览器中检查代码**

在浏览器中打开的页面上，检查代码是否与聊天面板中的代码一致。如果一致，请继续并使用您的工作账户登录。如果不一致，请关闭该页面并告知您的管理员。

如果登录界面显示一条以 `managed by your organization and must be completed in the terminal.` 结尾的消息，请更新 VS Code 扩展。如果该消息仍然存在，或者您不想更新，请[安装 Claude Code CLI](https://code.claude.com/docs/zh-CN/setup.md)，点击 **Run `claude` in terminal**，然后在其中运行 `/login`。

### 查看账户和用量

要查看套餐用量或会话费用，请在[输入框](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-prompt-box)中输入 `/usage`。打开的对话框中显示的数据取决于您的登录方式：

* **claude.ai 订阅**：您会看到套餐限额的用量条，以及[哪些内容计入这些限额的明细](https://code.claude.com/docs/zh-CN/costs.md#plan-usage-breakdown)
* **没有套餐限额的登录方式，例如 API 密钥或第三方提供商**：您会看到本会话的费用和 token 用量

## 后续步骤

以下页面涵盖 VS Code 扩展的日常任务、问题修复、设置和政策：

* [使用 VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code-guide.md)：与 Claude 聊天、审查编辑、管理会话和连接工具
* [VS Code 扩展故障排除](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md)：查找错误，或修复无法打开的聊天面板
* [设置和快捷键](https://code.claude.com/docs/zh-CN/vs-code-settings.md)：移动聊天面板、查找快捷键，或[使用屏幕阅读器](https://code.claude.com/docs/zh-CN/vs-code-settings.md#use-a-screen-reader)
* [VS Code 扩展与 Claude Code CLI 对比](https://code.claude.com/docs/zh-CN/vs-code-settings.md#vs-code-extension-vs-claude-code-cli)：了解两者共享哪些内容，以及哪些功能仅限 CLI
* [禁用或卸载 VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code-settings.md#uninstall-the-extension)：将其关闭或移除
* [安全](https://code.claude.com/docs/zh-CN/security.md)和[数据使用](https://code.claude.com/docs/zh-CN/data-usage.md)：Claude Code 的安全防护措施和数据政策
