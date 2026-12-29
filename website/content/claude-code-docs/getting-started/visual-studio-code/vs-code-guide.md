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

# 使用 VS Code 扩展

> 在 VS Code 中与 Claude 对话：添加文件、切换模型、审查和撤销编辑、管理会话，以及连接 MCP 服务器、插件和 Chrome。

[安装 VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md#install-the-extension)并登录后，您可以与 Claude 对话、审查其编辑、管理会话以及连接其他工具。

## VS Code 扩展的组成部分

VS Code 扩展添加了一个用于与 Claude 交谈的聊天面板、一个会话列表，以及用于打开它们的图标。

![VS Code 窗口，包含七个带编号的部分：活动栏中的 Claude 图标、会话列表、编辑器中的 Claude 图标、聊天面板、Session history 按钮、输入框和状态栏条目](https://mintcdn.com/claude-code/hNjiHY9k1nEaBylM/images/vs-code-window-parts.png?fit=max\&auto=format\&n=hNjiHY9k1nEaBylM\&q=85\&s=c6a1618d76297e4cd1947d3bef552a21)

下表介绍了每个带编号的部分：

| 编号 | 部分 | 用途 |
| :- | :- | :- |
| 1 | 活动栏中的 Claude 图标 | 打开会话列表 (2) |
| 2 | [会话列表](#resume-past-conversations) | 查看当前打开的文件夹中过去和正在进行的对话 |
| 3 | 编辑器中的 Claude 图标 | 在打开文件时打开聊天面板 (4) |
| 4 | [聊天面板](#use-the-chat-panel) | 在[编辑器标签页或侧边栏](https://code.claude.com/docs/zh-CN/vs-code-settings.md#choose-where-claude-lives)中阅读您与 Claude 的对话 |
| 5 | [**Session history** 按钮](#resume-past-conversations) | 查找过去的对话 |
| 6 | [输入框](#use-the-prompt-box) | 输入提示词、附加文件和选择模型 |
| 7 | 状态栏中的 **Claude Code** | 打开聊天面板 (4)，无论是否打开了文件 |

您也可以从命令面板打开聊天面板：按 `Cmd+Shift+P`（Mac）或 `Ctrl+Shift+P`（Windows/Linux），然后运行 **Claude Code: Open in New Tab**。

> [!NOTE]
>
> 截图显示的是自 v2.1.339 起在桌面版 VS Code 中首次安装时的默认设计。如果您的聊天面板看起来不同，请打开 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)。

## 与 Claude 对话

您在[聊天面板](#other-ways-to-open-claude-code)中与 Claude 交谈，对话显示在输入框上方。要打开聊天面板，请打开一个文件，然后点击编辑器右上角的 Claude 图标。

### 附加文件、切换模型和运行命令

输入框是您向 Claude 输入内容并控制对话的地方，位于聊天面板底部。按 `Enter` 发送提示词，按 `Shift+Enter` 添加新行。

此特写图为输入框中的控件标注了编号：

![输入框，包含六个带编号的控件：1 加号、2 斜杠、3 模型名称、4 所选行数旁的 X、5 模式名称、6 发送箭头](https://mintcdn.com/claude-code/hNjiHY9k1nEaBylM/images/vs-code-prompt-box.png?fit=max\&auto=format\&n=hNjiHY9k1nEaBylM\&q=85\&s=ab5bc3230ca5f0e0244cc57a9e435ca5)

下表说明了每个编号控件：

| 编号 | 控件 | 点击可以 |
| :- | :- | :- |
| 1 | **+** | [附加文件](#add-context-to-a-prompt) |
| 2 | **/** | 打开[命令菜单](https://code.claude.com/docs/zh-CN/vs-code-settings.md#command-menu)以运行命令、更改设置或[切换账户](https://code.claude.com/docs/zh-CN/vs-code.md#switch-accounts-or-sign-out) |
| 3 | 模型名称 | [更改模型及其思考量](#change-the-model-and-effort-level) |
| 4 | 所选行数旁的 **X** | 从消息中[排除所选行](#keep-your-selection-and-open-file-out-of-your-messages) |
| 5 | 模式名称，例如 **Auto** | [选择 Claude 何时请求权限](#switch-permission-modes) |
| 6 | 箭头 | 发送提示词 |

当 Claude 正在工作且输入框为空时，箭头会变为 **Stop** 按钮，用于停止回复。Claude [在后台](#monitor-background-processes)启动的工作在您点击 **Stop** 后可以继续运行。

### 为提示词添加上下文

默认情况下，Claude 可以看到您打开的是哪个文件以及您选中的文本。您可以通过以下方式添加文件、代码行、终端输出或附件：

* **文件或文件夹**：在输入框中输入 `@` 和其名称的一部分，然后选择一个匹配项。例如，`@auth` 会匹配 `auth.js` 和 `AuthService.ts`。您也可以在 VS Code 的资源管理器中右键点击文件或文件夹，然后选择 **Claude Code: Add to Chat**。
* **特定行**：在编辑器中选中这些行，然后按 `Option+K`（Mac）或 `Alt+K`（Windows/Linux）插入引用，例如 `@app.ts#5-10`
* **终端输出**：在输入框中输入 `@terminal:` 和终端的标题，并用下划线代替空格
* **附件**：将图片粘贴到输入框中，或点击其 **+** 按钮并选择 **Attach file**

此截图显示了一个关于 Python 文件中两行选中内容的问题：

![VS Code 编辑器中选中了 Python 文件的第 2-3 行，聊天面板中显示了一个关于这些行的问题以及一个 @ 提及引用](https://mintcdn.com/claude-code/hNjiHY9k1nEaBylM/images/vs-code-send-prompt.png?fit=max\&auto=format\&n=hNjiHY9k1nEaBylM\&q=85\&s=307b457c2cd9e1a75826386b37f41070)

#### 不在消息中包含您的选择和打开的文件

要从消息中丢弃某一次选择，请点击输入框中[所选行数](#use-the-prompt-box)旁的 **X**。当您选中其他文本时，行数会重新显示。

要停止自动发送您的选择或打开文件的路径，请关闭相应的 VS Code 设置：

* **选中的文本**：关闭 [Attach Selection 设置](vscode://settings/claudeCode.attachSelection)。需要 Claude Code v2.1.300 或更高版本。
* **打开的文件**：关闭 [Attach Open File 设置](vscode://settings/claudeCode.attachOpenFile)。除非您的消息包含您在该文件中选中的文本，否则不会包含该文件。

当您在 VS Code 的集成终端中运行 [Claude Code CLI](https://code.claude.com/docs/zh-CN/vs-code-settings.md#run-cli-in-vs-code) 时，这两项设置同样适用。只有聊天面板会[扣留您在某些已排除或已忽略的文件中选中的文本](https://code.claude.com/docs/zh-CN/vs-code-settings.md#selected-text-from-excluded-or-ignored-files)。

### 让 Claude 读取您的终端命令和打开的标签页

在聊天面板中，Claude 可以查看您在 VS Code 集成终端中运行过的内容以及您打开了哪些文件。例如，您可以直接问"我的构建为什么失败了？"，而无需粘贴输出。需要扩展版本 2.1.339 或更高版本。如果此功能无法正常工作，请参阅 [Claude 无法看到您的终端命令或打开的标签页](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#troubleshoot-access-to-your-terminal-and-tabs)。

除非您[添加规则](#control-access-to-your-terminal-and-tabs)，否则由您的[权限模式](#switch-permission-modes)控制 Claude 是否先询问您：

* **Manual 或 Accept edits**：Claude 默认会询问。**Allow reading this terminal text?** 提示会显示 Claude 将接收的文本。
* **Auto、Plan 或 Bypass permissions**：Claude 可能不会询问。如果您有 [`Read` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)，它会在读取您的终端之前询问。

> [!WARNING]
>
> 终端输出可能包含机密信息或您不希望 Claude 看到的文件内容。VS Code 扩展会对 Claude 查看的输出中疑似机密的内容进行遮盖，但可能会有遗漏。`Read` 规则、`Read` 工具上的 [hook](https://code.claude.com/docs/zh-CN/hooks.md) 以及[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)都不会过滤终端文本。如果您依赖它们来隐藏文件，请[让 Claude 先询问](#control-access-to-your-terminal-and-tabs)。

#### 让 Claude 先询问，或关闭终端和标签页访问

要让 Claude 在读取您的终端或列出您的标签页之前先询问，请为其使用的工具添加 `ask` [权限规则](https://code.claude.com/docs/zh-CN/permissions.md#mcp)。要关闭某个工具，请添加 `deny` 规则。

在规则中使用以下工具名称：

| 工具 | Claude 接收的内容 |
| - | - |
| `mcp__claude-vscode__getTerminalCommands` | 在工作区文件夹中启动的、位于仍处于打开状态的终端中的最近命令，以及它们的退出码和输出的末尾部分 |
| `mcp__claude-vscode__getOpenEditors` | 编辑器标签页中工作区文件的路径、可见范围内的行号，以及哪些文件有未保存的更改 |

要添加规则，请在[输入框](#use-the-prompt-box)中输入 `/` 并选择 **Permissions**，或编辑 `~/.claude/settings.json`。

VS Code 扩展从与 Claude Code CLI 相同的位置读取规则：您的用户、项目和本地[设置文件](https://code.claude.com/docs/zh-CN/settings.md#settings-files-and-who-they-affect)，以及您组织的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)。

在 `~/.claude/settings.json` 中使用以下规则后，Claude 会在读取您的终端之前询问，并且无法列出您的标签页：

```json theme={null}
{
  "permissions": {
    "ask": ["mcp__claude-vscode__getTerminalCommands"],
    "deny": ["mcp__claude-vscode__getOpenEditors"]
  }
}
```

您的活动文件和选择会通过独立于这些工具的方式发送给 Claude。要停止这一行为，请[不在消息中包含您的选择和打开的文件](#keep-your-selection-and-open-file-out-of-your-messages)。

### 在 Claude 工作时将消息加入队列

要将下一个提示词加入队列，请在 Claude 工作时发送它。[排队的消息](https://code.claude.com/docs/zh-CN/interactive-mode.md#queue-messages-while-claude-works)会保留您发送时的选择。

### 更改模型和 effort 级别

要切换模型，请点击[输入框](#use-the-prompt-box)底部的当前模型名称，或在其中输入 `/model`。当模型支持时，打开的模型选择器还提供以下控件：

* **Effort**：选择一个 [effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)。`max` 级别仅在本次会话中有效，其他任何级别都会成为该模型的默认级别。
* **Ultracode**：打开此开关后，Claude 会为本次会话中的每个实质性任务规划一个多 Agent [工作流](https://code.claude.com/docs/zh-CN/workflows.md#let-claude-decide-with-ultracode)。需要[动态工作流](https://code.claude.com/docs/zh-CN/workflows.md)。

[扩展思考](https://code.claude.com/docs/zh-CN/model-config.md#extended-thinking)让 Claude 可以花更多时间推理复杂问题。要在允许关闭的模型上关闭扩展思考，请在输入框中输入 `/` 并关闭 **Thinking** 开关。

### 处理 Claude 的回复

下表展示了如何保存、搜索、阅读对话以及就对话提问。以 `/` 开头的命令请在输入框中输入。

| 目的 | 操作 |
| :- | :- |
| 复制回复 | 将鼠标悬停在回复上并点击 **Copy response**，或输入 `/copy` 复制最新的回复 |
| 保存回复以便日后查看 | 将鼠标悬停在回复上并点击 **Bookmark response**。要在对话旁重新阅读本次会话的书签，请输入 `/bookmarks` 并选择一个 |
| 将整个对话复制为纯文本或保存到文件 | 输入 `/export` |
| 搜索对话 | 点击聊天面板，然后按 `Cmd+F`（Mac）或 `Ctrl+F`（Windows/Linux）。在侧边栏中，搜索需要 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)以及扩展版本 2.1.339 或更高版本 |
| [提出附带问题](https://code.claude.com/docs/zh-CN/interactive-mode.md#side-questions-with-%2Fbtw)而不添加到对话中 | 输入 `/btw` 和您的问题 |
| 将工具调用、结果和思考折叠为可展开的行 | 输入 `/` 并选择 **Focus view** |

### 查看回复中的图表

Claude 可以使用 [Mermaid](https://mermaid.js.org/)（一种用于图表的文本格式）编写流程图和其他图表。要将它们显示为图形而非代码，请打开 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)。图表需要 VS Code 扩展 2.1.334 或更高版本。

### 检查上下文使用情况和提示缓存

输入框中的两个指示器会告诉您对话的占用程度以及回复何时可能花费更多：

* **上下文指示器**：显示您已使用了多少[上下文窗口](https://code.claude.com/docs/zh-CN/context-window.md)，默认在使用量超过一半时出现。当需要空间时，对话会自动[压缩](https://code.claude.com/docs/zh-CN/context-window.md#what-survives-compaction)。要提前压缩，请在输入框中输入 `/compact`。
* **时钟图标**：跟踪[提示缓存何时过期](https://code.claude.com/docs/zh-CN/prompt-caching.md#check-the-prompt-cache-in-vs-code)。过期后，下一次回复可能会更慢且更昂贵。

## 控制和审查编辑

您可以在三个时间点检查 Claude 的工作：在 Claude 开始之前[批准计划](#review-a-plan)、在 Claude 提议时[审查每次编辑](#review-a-proposed-edit)，或在之后[阅读更改](#review-a-sessions-changes)。要撤销编辑，请[将文件回退到较早的消息](#rewind-with-checkpoints)。

### 切换权限模式

[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)控制 Claude 何时请求批准。要切换，请点击[输入框](#use-the-prompt-box)底部的当前模式名称，然后选择一种权限模式：

* **Auto**：由第二个模型审查大多数操作，而不是询问您。有关它审查和阻止的内容，请参阅[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)。
* **Manual**：Claude 在编辑文件和执行大多数 shell 命令之前请求权限。
* **Plan**：Claude 描述它打算做什么，并在进行更改之前等待您的批准。
* **Accept edits**：Claude 无需询问即可编辑工作区中的[大多数文件](https://code.claude.com/docs/zh-CN/permission-modes.md#protected-paths)。

要更改新对话的起始权限模式，请参阅 [VS Code 扩展如何选择起始权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)。

### 在 Claude 开始之前审查计划

要在 Claude 进行更改之前就方法达成一致，请将[权限模式切换](#switch-permission-modes)为 **Plan** 并发送您的任务。要一步完成切换到 **Plan** 并发送任务，请在输入框中输入 `/plan` 和任务。

此示例规划了一个 bug 修复。请将 `/plan` 后面的文本替换为您的任务：

```text wrap theme={null}
/plan 修复身份验证 bug
```

完成的计划会作为 Markdown 文档在编辑器中打开。要在 Claude 开始之前提供反馈，请在计划中添加行内评论。然后在聊天面板的批准提示中接受计划或发送您的反馈。要在计划模式下重新打开计划，请在输入框中输入 `/plan`。

### 审查提议的编辑

当 Claude 请求编辑文本文件的权限时（例如在 [Manual 模式](#switch-permission-modes)下），编辑器中会打开一个 diff。

例如，此截图显示了对 Python 文件的提议编辑以及权限提示：

![VS Code 显示 Claude 提议的更改的 diff，以及询问是否进行该编辑的权限提示](https://mintcdn.com/claude-code/hNjiHY9k1nEaBylM/images/vs-code-edits.png?fit=max\&auto=format\&n=hNjiHY9k1nEaBylM\&q=85\&s=2b8d45dbd3fd991d1528d2823a150b4e)

> [!WARNING]
>
> 在您点击聊天面板中的 **Yes** 或 **No** 之前，请保持 diff 处于打开且未保存状态。如果您保存了 diff，可能会意外接受该编辑。如果您关闭了它，您可能会丢失所做的调整或拒绝该编辑。

您可以通过以下方式调整编辑：

* **保留部分更改**：在包含最多 100 处更改的 diff 中，使用更改下方的 **Accept this change** 和 **Reject this change** 按钮。打开 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)后，按钮最初只显示在一处更改上，随着您做出决定会移动到下一处。
* **重写更改**：直接在 diff 中输入。

完成后，点击聊天面板中的 **Yes** 以应用包含您调整的编辑，或点击 **No** 拒绝它。

### 在 Claude 编辑后审查更改

要查看 Claude 在本次会话中编辑的文件，请从命令面板运行 **Claude Code: Review Session Changes**。这会打开一个只读 diff 标签页。该标签页可能会省略某些文件，例如仅由 shell 命令更改的文件。

### 使用检查点回退

要撤销 Claude 的文件编辑，请前往聊天面板，将鼠标悬停在您在这些编辑之前发送的消息上，点击其弯曲箭头按钮，然后选择 **Rewind code to here**。请参阅[其他回退选项](https://code.claude.com/docs/zh-CN/checkpointing.md#rewind-in-vs-code)以及[回退无法撤销或可能覆盖的内容](https://code.claude.com/docs/zh-CN/checkpointing.md#limitations)。

### 提交更改并创建 Pull Request

审查完成后，请让 Claude 提交这些编辑或[创建 Pull Request](https://code.claude.com/docs/zh-CN/common-workflows.md#create-pull-requests)。

### 编辑 Jupyter 笔记本

要让 Claude 基于您最新的单元格工作，请在请求编辑之前保存笔记本。

在 Claude 替换代码单元格后，[重新运行它以恢复其输出](https://code.claude.com/docs/zh-CN/tools-reference.md#replacing-a-cell-clears-its-saved-outputs-in-the-file)。

## 管理会话和后台任务

与 Claude 的每次对话都会保存为一个会话，因此您可以回到某个任务，或同时并行处理多个任务。

### 恢复过去的对话

点击聊天面板顶部的 **Session history** 按钮以访问您过去的对话，然后点击其中一个以恢复它。如果您看不到该按钮，请点击[活动栏](#other-ways-to-open-claude-code)中的 Claude 图标以打开会话列表。

例如，此截图显示了 **Session history** 按钮和四个过去的会话：

![聊天面板，右上角框出了 Session history 按钮，其下方框出了过去会话的列表](https://mintcdn.com/claude-code/hNjiHY9k1nEaBylM/images/vs-code-session-history.png?fit=max\&auto=format\&n=hNjiHY9k1nEaBylM\&q=85\&s=81de9422111ca814a50aa14f5c3c1bec)

### 查找丢失的会话

如果某个对话不在 [Session history 或会话列表](#resume-past-conversations)中，请检查以下位置：

* **已归档的会话**：关闭所有[筛选器](#filter-the-sessions-list)，然后展开任一列表底部的 **Archived sessions**。默认情况下，会话在 14 天无活动后会[移到那里](#archive-or-restore-a-session)。
* **其他文件夹**：列表显示的是您当前打开的文件夹的会话。请打开您开始该对话时所在的文件夹。
* **Cloud 标签页**：在那里查找[您在 claude.ai 上开始的会话](#resume-cloud-sessions-from-claude-ai)。

较早的对话可能已经不存在了，因为 Claude Code [默认会在 30 天后删除会话](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)，包括已归档的会话。

如果您使用了 [`claudeProcessWrapper` 设置](https://code.claude.com/docs/zh-CN/vs-code-settings#extension-settings)，请将 VS Code 扩展更新到 2.1.304 或更高版本以查看丢失的对话。

### 从 claude.ai 恢复云端会话

如果您使用 claude.ai 订阅登录，则可以在您的计算机上继续[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。当您恢复云端会话时，VS Code 扩展会下载对话历史的副本；更改不会同步回 claude.ai。

要恢复云端会话，请打开 [Session history 或会话列表](#resume-past-conversations)，点击 **Cloud** 标签页，然后选择该会话。在 v2.1.333 之前，请点击 **Web** 标签页。当您打开的文件夹是 GitHub 仓库时，该标签页仅显示该仓库的会话。

### 运行多个对话

要并行处理另一个任务，请从命令面板运行 **Claude Code: Open in New Tab** 或 **Claude Code: Open in New Window**。要使用相同的历史尝试第二种方法，请在 Claude 完成回复后在输入框中输入 `/fork`。

要了解何时应返回某个对话的标签页，请查看其图标上圆点的颜色：

* **蓝色**：Claude 正在等待您的权限
* **橙色**：Claude 在标签页隐藏期间已完成

### 查看子代理和后台任务

要查看会话的[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)和[后台任务](https://code.claude.com/docs/zh-CN/tools-reference.md#background-commands)（例如开发服务器），请在输入框中输入 `/tasks`。Agent 地图会打开并列出它们。要阅读子代理或任务的活动或停止它，请点击其所在行以打开其卡片。

### 将正在运行的命令或子代理移到后台

如果某个命令或子代理让 Claude 一直等待，请点击聊天面板中其条目下方的 **Run in background**。Claude 会继续其轮次，并在该工作完成时收到通知。如果您看不到 **Run in background** 操作，请查看[它何时出现](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#the-run-in-background-action-is-missing-under-a-subagent)。

### 重命名、归档或删除会话

您可以从[会话列表](#resume-past-conversations)重命名、归档、恢复或删除会话：

* **重命名**：将鼠标悬停在会话上并点击重命名图标
* **归档**：将鼠标悬停在会话上并点击归档图标
* **恢复**：关闭所有[筛选器](#filter-the-sessions-list)，展开 **Archived sessions**，将鼠标悬停在会话上，然后点击 **Unarchive session**
* **删除**：右键点击一个未在聊天中打开的会话，然后选择 **Delete...**。删除操作无法撤销。需要 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)以及 Claude Code v2.1.339 或更高版本。

会话在 14 天无活动后会自动归档，但处于打开状态、未读或位于[分组](#organize-sessions-into-groups)中的会话除外。要更改天数或关闭自动归档，请使用 [`archiveInactiveSessions` 设置](https://code.claude.com/docs/zh-CN/vs-code-settings#extension-settings)。[自动清理](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)仍会删除已归档的会话。

### 将会话整理到分组中

要将会话添加到新分组或现有分组，或将其从分组中移除，请在[会话列表](#resume-past-conversations)中右键点击该会话，然后从菜单中选择。[菜单的标签](https://code.claude.com/docs/zh-CN/vs-code-settings.md#differences-with-new-look-off)取决于 **New Look** 设置。要移动多个会话，请按住 `Cmd`（Mac）或 `Ctrl`（Windows/Linux）点击每个会话，然后右键点击所选内容。

要重命名或删除分组，请在会话列表中右键点击其标题。删除分组后，其中的会话会返回未分组列表。

### 筛选会话列表

要缩小活动栏中较长的会话列表，请使用列表顶部的筛选器。需要 Claude Code v2.1.271 或更高版本。启用筛选器时不会显示已归档的会话。

* **按状态筛选**：点击漏斗图标，然后勾选您想查看的状态，例如 **Needs input**、**Working** 或 **Completed**。
* **Active**：打开此开关后，仅显示需要您输入、正在工作或未读的会话，以及您最后聚焦的 Claude 标签页中的会话。如果您看不到此开关，请改为在 **Filter by status** 菜单中勾选 **Active**。

当 **Active** 筛选器处于打开状态，并且您在 **Filter by status** 菜单中勾选了其他条目时，您还会看到与您的勾选项匹配的所有会话。

### 重新加载后继续对话

在您重新加载窗口或重启 VS Code 后，对话可以回到您离开时的位置：

* **在编辑器标签页中**：对话会随其标签页一起恢复
* **在侧边栏中**：如果您在过去 10 分钟内发送过消息或 Claude 在过去 10 分钟内完成过回复，对话会恢复。要自行重新打开它，请[恢复它](#resume-past-conversations)

如果重新加载在过去一小时内中断了 Claude，Claude 默认会继续被中断的步骤。在某些情况下，Claude 会等待您，例如另一个 Claude Code 进程已打开该会话时。要让 Claude 在重新加载后等待您，请取消勾选 [`continueAfterReload` 设置](https://code.claude.com/docs/zh-CN/vs-code-settings#extension-settings)。

> [!NOTE]
>
> 当您在 VS Code 的环境或 [`environmentVariables` 设置](https://code.claude.com/docs/zh-CN/vs-code-settings#startup-settings)中设置以 `CLAUDE_CODE_RESUME_` 开头的[变量](https://code.claude.com/docs/zh-CN/env-vars.md#variables)时，它们在聊天面板中不起作用。

## 连接 MCP 服务器、插件和 Chrome

您可以使用 [Model Context Protocol (MCP)](https://code.claude.com/docs/zh-CN/mcp.md) 服务器将 Claude 连接到其他服务，使用[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)添加功能，并让 Claude 使用您的 Chrome 浏览器。

### 使用 MCP 连接外部工具

要让 Claude 访问外部工具、数据库和 API，请按照以下步骤添加 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)：

1. 在[输入框](#use-the-prompt-box)中输入 `/mcp`。
2. 在对话框中，点击 **Add server** 并输入名称。
3. 对于本地命令，选择 stdio 传输方式并输入命令。对于 URL，选择 HTTP 传输方式并输入 URL。
4. 选择一个[作用域](https://code.claude.com/docs/zh-CN/mcp.md#mcp-installation-scopes)，然后点击表单底部的 **Add server**。
5. 开始一个新对话，再次输入 `/mcp`，并检查服务器是否显示 **Connected**。

在 `/mcp` 对话框中，您可以登录服务器、重新连接服务器或关闭服务器。您还可以移除保存在本地、用户或项目作用域的服务器。

要在 Claude 中使用来自 `.vscode/mcp.json` 或 VS Code 配置文件的 `mcp.json` 文件中的服务器，也请在 `/mcp` 对话框中添加它们。

### 管理插件

[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)可以为 Claude Code 添加 [skill](https://code.claude.com/docs/zh-CN/skills.md)、[hook](https://code.claude.com/docs/zh-CN/hooks-guide.md) 和 MCP 服务器。要安装插件，请在[输入框](#use-the-prompt-box)中输入 `/plugins` 以打开插件对话框。点击插件所在行上的 **Install**，然后选择一个[作用域](https://code.claude.com/docs/zh-CN/plugins/install.md#choose-an-install-scope)。在插件对话框中，您还可以[配置或卸载插件以及管理市场](https://code.claude.com/docs/zh-CN/plugins/install.md#manage-plugins-in-vs-code)。

### 使用 Chrome 自动执行浏览器任务

要让 Claude 测试 Web 应用或读取控制台日志，请先查看 [Claude in Chrome 的前提条件](https://code.claude.com/docs/zh-CN/chrome.md#prerequisites)，然后在输入框中输入 `@browser` 和任务。Claude 会为浏览器任务打开新标签页并共享您浏览器的登录状态，因此它可以访问您已登录的任何网站。

此示例让 Claude 检查本地开发服务器的控制台错误。请将地址替换为您应用的地址：

```text wrap theme={null}
@browser 访问 localhost:3000 并检查控制台中的错误
```

要检查或管理与 Chrome 的连接，请在输入框中输入 `/chrome`。请参阅 [Claude 何时会在执行浏览器操作前询问](https://code.claude.com/docs/zh-CN/chrome.md#permission-prompts-in-vs-code-sessions)。

## 相关资源

* [设置和快捷键](https://code.claude.com/docs/zh-CN/vs-code-settings.md)：移动聊天面板或查找快捷键
* [VS Code 扩展故障排除](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md)：查找错误或症状
