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

# VS Code 扩展设置和快捷键

> Claude Code VS Code 扩展的设置、命令和快捷键参考，以及如何在 VS Code 中使用 CLI 和卸载扩展。

本页介绍 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)的设置、命令和键盘快捷键，以及如何将其与 Claude Code CLI 配合使用。要打开扩展的设置，请在 VS Code 中按 `Cmd+,`（Mac）或 `Ctrl+,`（Windows/Linux），然后搜索"Claude Code"。

权限规则、hook 和环境变量属于扩展与 CLI 共享的 [Claude Code 设置](https://code.claude.com/docs/zh-CN/settings.md)。您可以在 `~/.claude/settings.json` 中设置它们，[与团队共享](https://code.claude.com/docs/zh-CN/settings.md#share-settings-with-your-team)，或通过[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)为整个组织设置。

## 更改常用设置

您可以更改 VS Code 扩展的设计、位置和字体，以及它发送或建议的内容。

### 打开或关闭 New Look 设置

**New Look** 设置会更改[聊天面板](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-chat-panel)和[会话列表](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-past-conversations)的设计。如果您首次安装的 VS Code 扩展版本为 2.1.339 或更高，并且使用的是最新的 VS Code 桌面应用，则该设置默认处于打开状态。

要查看某个窗口显示的是哪种设计，请在[输入框](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-prompt-box)中输入 `/`。如果看到 **Turn off new look** 条目，则表示该窗口已打开 New Look。

要打开或关闭该设置，请在 VS Code 扩展 2.1.333 或更高版本中按以下步骤操作：

**1. 打开 New Look 设置**

打开 [**New Look** 设置](vscode://settings/claudeCode.newLook)，或在 VS Code 设置中搜索 `claudeCode.newLook`。然后选择 **User** 选项卡。

**2. 打开或关闭该设置**

勾选或取消勾选该复选框。在 v2.1.335 之前的版本中，请从该设置的下拉菜单中选择 **On**（`true`）或 **Off**（`false`）。

**3. 重新加载窗口**

在每个打开的窗口中，从命令面板运行 **Developer: Reload Window**。之后聊天面板和会话列表将显示您选择的设计。如果勾选了复选框但设计没有变化，请更新 VS Code 和扩展，然后再次重新加载。

#### 取决于 New Look 设置的控件

下表列出了在 **New Look** 设置打开和关闭时控件有所不同的常见任务：

| 任务 | 设置打开 | 设置关闭 |
| :- | :- | :- |
| 从对话的编辑器标签页打开过去的对话 | **Session history** 按钮 | **Session history** 按钮；如果没有该按钮，则使用[会话列表](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-past-conversations) |
| 从[上下文指示器](https://code.claude.com/docs/zh-CN/vs-code-guide.md#prompt-box-indicators)压缩对话 | 单击指示器，然后单击 **Compact** | 单击指示器 |
| 从会话的右键菜单将会话添加到[分组](https://code.claude.com/docs/zh-CN/vs-code-guide.md#organize-sessions-into-groups) | **Move to Group...** | **Add to group** 或 **New group from session** |
| 从 [`/plugins`](https://code.claude.com/docs/zh-CN/plugins/install#manage-plugins-in-vs-code) 中插件所在行配置插件 | **More actions > Configure options** | 齿轮图标 |
| 从 `/plugins` 中插件所在行卸载插件 | **More actions > Uninstall** | 垃圾桶图标 |

### 选择聊天面板的打开位置

要选择聊天面板的打开位置，请从命令面板运行以下命令之一：

* **Claude Code: Open in Side Bar**：在工作时保持其可见
* **Claude Code: Open in New Tab**：在文件旁边以标签页形式打开新对话

之后 Claude Code 默认会在该位置打开。

当对话的标签页在新的编辑器组中打开时，VS Code 扩展会锁定该组，因此您打开的文件会进入另一个组。要让扩展不再锁定新组，请关闭 [`lockEditorGroups` 设置](#appearance-settings)。已锁定的组会保持锁定，直到您将其解锁。

### 更改聊天面板的字体

要更改聊天面板的字体，请在 VS Code 设置中搜索 `chat font`。聊天字体设置也会应用于 VS Code 的内置聊天。

下表列出了每项字体设置所更改的内容：

| 设置 | 应用于 |
| - | - |
| [`chat.fontSize`](vscode://settings/chat.fontSize) | 对话文本和输入框的大小，以像素为单位。代码块和工具输出会随之缩放。需要 VS Code 1.104 或更高版本 |
| [`chat.fontFamily`](vscode://settings/chat.fontFamily) | 对话文本和输入框的字体。需要 VS Code 1.104 或更高版本 |
| [`chat.editor.fontSize`](vscode://settings/chat.editor.fontSize) | diff 的大小，以像素为单位。打开 [**New Look** 设置](#turn-the-new-look-on-or-off)时，此处设置的大小也会应用于代码块和工具输出。需要 Claude Code v2.1.300 或更高版本 |
| [`chat.editor.fontFamily`](vscode://settings/chat.editor.fontFamily) | 代码块和工具输出的字体 |

### 避免将排除文件或 gitignore 文件中的选中内容加入消息

默认情况下，VS Code 扩展会将您选中的文本添加到聊天面板中的消息里。对于以下文件，它最多只添加文件路径，而不添加选中的文本：

* 工作区内与您的 `files.exclude` 或 `search.exclude` 设置匹配的文件
* 被 git 忽略的文件，前提是 VS Code 的 `search.useIgnoreFiles` 设置和扩展的 [`respectGitIgnore` 设置](#extension-settings)都处于打开状态（这是默认值）

此过滤仅适用于聊天面板。当您在 VS Code 的集成终端中运行 [Claude Code CLI](#run-cli-in-vs-code) 时，Claude 可以接收您在这些文件中选中的文本。要在那里阻止 Claude 获取某个文件的内容，请添加 [`Read` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)。

### 使用或关闭建议的提示词

Claude 回复后，聊天面板可以在空输入框中以灰色斜体文本显示建议的下一条提示词。每条建议都会使用一个[简短的后台请求](https://code.claude.com/docs/zh-CN/interactive-mode.md#prompt-suggestions)，该请求会计入您套餐的用量限制或 API 费用。

要使用建议，请按 `Tab`，然后发送。要为新会话和重新打开的会话关闭建议，请取消勾选 [`promptSuggestions` 设置](#appearance-settings)。该设置需要 Claude Code v2.1.326 或更高版本。

## VS Code 扩展设置

要更改 Claude Code 扩展设置，请在 VS Code 设置中搜索其完整名称。每个完整名称都以 `claudeCode.` 开头，例如 `claudeCode.useTerminal`。本页中的**最低版本**列指的是扩展的版本。

### 权限和上下文设置

这些设置控制 Claude 何时请求批准，以及它如何处理编辑器中的文件：

| 设置 | 默认值 | 说明 | 最低版本 |
| :- | :- | :- | :- |
| `initialPermissionMode` | - | [新对话开始时使用的权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)：`default`、`plan`、`acceptEdits` 或 `bypassPermissions`（需要打开 `allowDangerouslySkipPermissions`）。`default` 值及其别名 `manual` 会选择 **Manual** 模式 | - |
| `allowDangerouslySkipPermissions` | `false` | 将 Bypass permissions 添加到模式选择器中。仅在无法访问互联网的沙箱中使用。 | - |
| `attachOpenFile` | `true` | 将编辑器中打开的文件路径添加到您的消息中。关闭时，仅在附带选中文本时才添加路径 | v2.1.271 |
| `attachSelection` | `true` | 将您在编辑器中选中的文本添加到消息中并在输入框中显示。关闭时，您仍可以[以 @-mention 的形式添加选中内容](https://code.claude.com/docs/zh-CN/vs-code-guide.md#add-context-to-a-prompt) | v2.1.300 |
| `respectGitIgnore` | `true` | 从工作区相对路径的 @-mention 建议和[聊天面板中的选中内容上下文](#selected-text-from-excluded-or-ignored-files)中排除与 `.gitignore` 模式匹配的文件 | - |
| `autosave` | `true` | 在 Read、Edit 和 Write 工具运行前自动保存文件 | - |
| `showFixActions` | `true` | 在编辑器错误、警告和失败的测试上显示 **Fix with Claude Code**。选择它会在输入框中放入一条修复请求 | v2.1.331 |

在 v2.1.225 或更高版本中，VS Code 会从您的用户设置中读取 `initialPermissionMode`，并忽略工作区中的值。在 WSL、SSH 或 dev container 窗口中，请在 VS Code 的远程设置中进行设置。

### 外观设置

这些设置控制 Claude 的打开位置以及聊天面板显示的内容：

| 设置 | 默认值 | 说明 | 最低版本 |
| :- | :- | :- | :- |
| `newLook` | [因安装情况而异](#turn-the-new-look-on-or-off) | 切换聊天面板和会话列表的设计。需要重新加载窗口 | v2.1.333 |
| `useTerminal` | `false` | 以终端模式而非聊天面板启动 Claude | - |
| `preferredLocation` | `panel` | Claude 的打开位置：`sidebar` 或 `panel`（编辑器标签页） | - |
| `lockEditorGroups` | `true` | [锁定 Claude 为其标签页创建的编辑器组](#choose-where-claude-lives)，使您在 Claude 标签页获得焦点时打开的文件进入另一个组 | v2.1.274 |
| `openSessionsInActiveGroup` | `false` | 当没有编辑器组包含 Claude 标签页时，使用活动组来放置您从会话列表中打开的标签页 | v2.1.335 |
| `focusView` | `false` | 将工具调用、工具结果和思考内容隐藏在可展开的行中。在 v2.1.225 或更高版本中，Claude 的最新待办事项列表保持可见 | v2.1.221 |
| `scrollToBottomOnSend` | `true` | 发送消息时将对话滚动到底部。关闭时，对话会停留在您离开时的位置 | v2.1.275 |
| `pinPrompt` | `true` | 在您滚动浏览 Claude 的回复时，将您的消息固定在顶部 | v2.1.330 |
| `showMessageTimestamps` | `true` | 显示每条消息的发送时间。打开 [**New Look** 设置](#turn-the-new-look-on-or-off)时，大多数时间戳在悬停时显示 | v2.1.284 |
| `promptSuggestions` | `true` | Claude 回复后在输入框中显示[建议的下一条提示词](#use-or-turn-off-suggested-prompts) | v2.1.326 |
| `contextUsageThreshold` | `50` | 当上下文使用率超过此百分比时显示上下文指示器 | v2.1.330 |
| `spinnerVerbs` | `{"mode": "append", "verbs": []}` | 设置轮次运行时对话加载指示器轮换显示的动词，其 `mode` 和 `verbs` 字段与 CLI 的 [`spinnerVerbs`](https://code.claude.com/docs/zh-CN/settings-reference#spinnerverbs) 相同。 | - |
| `hideOnboarding` | `false` | 隐藏入门清单（学士帽图标） | - |

### 键盘和会话设置

这些设置控制键盘快捷键、通知，以及空闲或中断的会话会如何处理：

| 设置 | 默认值 | 说明 | 最低版本 |
| :- | :- | :- | :- |
| `useCtrlEnterToSend` | `false` | 使用 Ctrl/Cmd+Enter 而非 Enter 发送提示词 | - |
| `escapeStopsClaude` | `true` | 使用 `Esc` 在轮次进行中停止 Claude。关闭时，请改为单击 **Stop**。`Esc` 仍会关闭菜单，并拒绝权限请求和问题 | v2.1.330 |
| `enableNewConversationShortcut` | `false` | 启用 Cmd/Ctrl+N 来开始新对话 | - |
| `enableReopenClosedSessionShortcut` | `true` | 使用 Cmd/Ctrl+Shift+T [重新打开最近关闭的 Claude 会话标签页](#vs-code-commands-and-shortcuts)。 | - |
| `archiveInactiveSessions` | `14` | 在会话无活动达到此天数后[自动归档会话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#archive-or-restore-a-session)：`1`、`2`、`7` 或 `14`。设置为 `0` 可将其关闭 | v2.1.265 |
| `continueAfterReload` | `true` | 窗口重新加载后，Claude 会在恢复的会话中[继续被中断的步骤](https://code.claude.com/docs/zh-CN/vs-code-guide.md#continue-conversations-after-a-reload) | v2.1.274 |
| `systemNotifications` | `false` | 当您位于其他窗口时，如果 Claude 完成任务或需要您的回答，会通过操作系统向您发送通知。需要打开 [**New Look** 设置](#turn-the-new-look-on-or-off) | v2.1.354 |

### 启动设置

这些设置控制 VS Code 扩展如何启动 Claude Code：

| 设置 | 默认值 | 说明 |
| :- | :- | :- |
| `environmentVariables` | `[]` | 为聊天面板会话设置环境变量，格式为包含 `name` 和 `value` 字段的对象列表 |
| `usePythonEnvironment` | `true` | 运行 Claude 时激活工作区的 Python 环境。需要 Python 扩展。 |
| `disableLoginPrompt` | `false` | 跳过身份验证提示（适用于第三方提供商配置） |
| `claudeProcessWrapper` | - | 用于启动 Claude 进程的可执行文件。存在捆绑的二进制文件时，其路径会作为第一个参数传入。如果扩展构建版本未包含适用于您平台的二进制文件，请将此项设置为单独安装的 `claude` 二进制文件。 |

如果您在 `environmentVariables` 设置中设置了 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars) 变量，请使用绝对路径。扩展不会展开 `~`，并且会忽略相对路径值。

#### 运行您自己的 Claude Code 二进制文件

当 VS Code 扩展已捆绑 `claude` 二进制文件时，若要在聊天面板中运行您自己的 `claude` 二进制文件，请将 `claudeProcessWrapper` 设置为 Claude Code v2.1.339 或更高版本的二进制文件。设置此项还会改变其他行为。例如，对话可能以不同的[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)开始，并且[终端和标签页访问](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#troubleshoot-access-to-your-terminal-and-tabs)不可用。

较早版本的二进制文件会将捆绑的二进制文件路径当作提示词读取，并可能因 `unknown option` 错误而失败。要在 macOS 或 Linux 上使用较早版本的二进制文件，请将 `claudeProcessWrapper` 设置为一个可执行的 shell 脚本，该脚本丢弃其第一个参数，并将其余参数传递给该二进制文件。

## 使用输入框的命令菜单

要运行命令或更改 Claude Code 的配置方式，请在[输入框](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-prompt-box)中输入 `/`，然后从命令菜单中选择一个条目。带有终端图标的条目会在 VS Code 的集成终端中打开。

下表列出了部分可用于自定义 Claude Code 的条目，以及每个条目所需的 VS Code 扩展版本：

| 条目 | 可执行的操作 | 最低版本 |
| :- | :- | :- |
| **Slash commands** | 浏览、筛选和运行命令，例如 `/usage` 或 [`/remote-control`](https://code.claude.com/docs/zh-CN/remote-control) | v2.1.257 |
| `/skills` | 更改 [skill 的可见性](https://code.claude.com/docs/zh-CN/skills.md#override-skill-visibility-from-settings) | v2.1.280 |
| **Instructions** | 打开或创建 Claude 读取的 [CLAUDE.md 文件](https://code.claude.com/docs/zh-CN/memory.md#claude-md-files) | v2.1.274 |
| **Memory** | 打开或关闭[自动记忆](https://code.claude.com/docs/zh-CN/memory.md#auto-memory)。打开时，可以读取、编辑或删除已保存的记忆 | v2.1.274；读取、编辑或删除需要 v2.1.275 |
| **Output styles** | 选择[输出样式](https://code.claude.com/docs/zh-CN/output-styles.md)或构建自定义样式 | v2.1.257；构建需要 v2.1.261 |
| **Permissions** | 查看会话的 Allow、Ask 和 Deny [权限规则](https://code.claude.com/docs/zh-CN/permissions.md)。在您的用户、项目或本地设置中添加或删除规则。您无法编辑来自其他来源的规则，例如托管设置或仅针对本会话做出的批准 | v2.1.269 |
| **Hooks** | 按事件查看会话的 [hook](https://code.claude.com/docs/zh-CN/hooks.md)。添加、编辑或删除保存在您的用户、项目和本地设置文件中的 hook。您无法编辑来自其他来源的 hook，例如托管设置或插件 | v2.1.269 |
| **Sandbox** | 查看 Claude 的 Bash 命令是否在[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)中运行、切换沙箱模式，以及添加[排除的命令](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-excludedcommands) | v2.1.280 |
| **Enable Remote Control for all sessions** | [自动将会话连接到 Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md#enable-remote-control-for-all-sessions)。此更改也适用于已在 VS Code 中打开的会话，关闭它会断开这些会话的连接 | v2.1.203；对于您其他 VS Code 窗口中的会话需要 v2.1.261 |

## VS Code 命令和快捷键

下表列出了常用命令、其键盘快捷键以及每个命令所需的 VS Code 扩展版本。要按名称运行大多数命令，请使用 `Cmd+Shift+P`（Mac）或 `Ctrl+Shift+P`（Windows/Linux）打开命令面板，然后输入"Claude Code"。如果某个快捷键要求 Claude 获得焦点，请先从编辑器运行 **Focus Input** 命令，将焦点移到[输入框](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-prompt-box)，然后再按该快捷键。

### 用于打开和导航 Claude Code 的命令

这些命令用于打开 Claude Code、移动焦点或更改视图：

| 命令 | 快捷键 | 说明 | 最低版本 |
| :- | :- | :- | :- |
| Focus Input | `Cmd+Esc`（Mac）/ `Alt+Y`（Windows）/ `Ctrl+Esc`（Linux） | 在编辑器和 Claude 之间切换焦点 | - |
| Open in New Tab | `Cmd+Shift+Esc`（Mac）/ `Shift+Alt+Y`（Windows）/ `Ctrl+Shift+Esc`（Linux） | 以编辑器标签页形式打开新对话 | - |
| Open in New Window | - | 在单独的窗口中打开新对话 | - |
| Open in Side Bar | - | 在侧边栏中打开 Claude。要在 Claude Code v2.1.330 或更高版本中预填新对话，请将按键绑定到 `claude-vscode.sidebar.open` 并使用 `"args": { "prompt": "Review this file" }` | - |
| Open in Terminal | - | 以[终端模式](#switch-to-terminal-mode)打开 Claude | - |
| Focus Last Message | - | 将键盘焦点移到聊天面板中最新的消息或等待中的权限提示 | v2.1.268 |
| Go to Previous Prompt, Go to Next Prompt | `Cmd+Option+Up`、`Cmd+Option+Down`（Mac）/ `Ctrl+Alt+Up`、`Ctrl+Alt+Down`（Windows/Linux） | 将对话滚动到您的上一条或下一条提示词。这些快捷键要求 Claude 获得焦点。需要 Claude Code v2.1.339 或更高版本，并打开 [**New Look** 设置](#turn-the-new-look-on-or-off) | v2.1.339 |
| Toggle Focus View | `Ctrl+Option+F`（Mac）/ `Ctrl+Alt+F`（Windows/Linux） | 在对话中隐藏或显示工具活动。该快捷键需要聊天面板可见 | v2.1.221 |

在 Windows 上，`Alt+Y` 和 `Shift+Alt+Y` 需要扩展版本 2.1.335 或更高。如果您在 Windows 上的 VS Code 窗口连接到 WSL、SSH 主机或 dev container，也请在其中使用 `Alt+Y` 和 `Shift+Alt+Y`。

### 用于提示词和编辑的命令

这些命令用于向提示词添加内容，或对 Claude 的编辑进行操作：

| 命令 | 快捷键 | 说明 | 最低版本 |
| :- | :- | :- | :- |
| Insert @-Mention Reference | `Option+K`（Mac）/ `Alt+K`（Windows/Linux） | 插入对当前文件和选中内容的引用（需要编辑器获得焦点） | - |
| Add Cell to Chat | - | 将笔记本单元格、其文本输出或错误，以及对该笔记本的 @-mention 添加到输入框 | v2.1.331 |
| Resolve Merge Conflicts | - | 在输入框中放入一条解决冲突的请求。可在存在冲突的文件的 **Editor Toolbar** 中或源代码管理的 **Merge Changes** 上单击此命令的按钮 | v2.1.331 |
| `claude-vscode.toggleDictation` | `Cmd+D`（Mac）/ `Ctrl+D`（Windows/Linux） | 开始或停止[语音听写](https://code.claude.com/docs/zh-CN/voice-dictation.md)。该快捷键要求 Claude 获得焦点。此命令不在命令面板中 | - |
| Accept Change at Cursor | - | 在逐个[审查建议的编辑](https://code.claude.com/docs/zh-CN/vs-code-guide.md#review-a-proposed-edit)时，接受光标处的更改 | v2.1.275 |
| Reject Change at Cursor | - | 在逐个审查建议的编辑时，还原光标处的更改 | v2.1.275 |
| Review Session Changes | - | 打开一个只读 diff 标签页，显示 Claude 在本会话中编辑的文件。该标签页会省略部分文件，例如仅由 shell 命令更改的文件。在[终端模式](#switch-to-terminal-mode)中不可用。需要 Claude Code v2.1.334 或更高版本 | v2.1.334 |

### 用于会话、日志和注销的命令

这些命令用于管理您的会话和 VS Code 扩展：

| 命令 | 快捷键 | 说明 | 最低版本 |
| :- | :- | :- | :- |
| New Session | `Cmd+N`（Mac）/ `Ctrl+N`（Windows/Linux） | 开始新对话。需要 Claude 获得焦点，且 `enableNewConversationShortcut` 设置为 `true` | - |
| Reopen Closed Session | `Cmd+Shift+T`（Mac）/ `Ctrl+Shift+T`（Windows/Linux） | 重新打开您最后关闭的 Claude 会话标签页。如果您最后关闭的标签页是文件，该快捷键会重新打开该文件 | - |
| Next Session, Previous Session | - | 切换到 [Session history](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-past-conversations) 中当前会话下方或上方的会话。需要 Claude Code v2.1.339 或更高版本，并打开 [**New Look** 设置](#turn-the-new-look-on-or-off) | v2.1.339 |
| Rename Session Tab | - | 重命名活动 Claude 标签页中的会话 | v2.1.257 |
| Add Session Tab to Group | - | 将活动 Claude 标签页中的会话添加到您选择或创建的[会话分组](https://code.claude.com/docs/zh-CN/vs-code-guide.md#organize-sessions-into-groups) | v2.1.257 |
| Mark Session as Unread | - | 在会话列表中将活动 Claude 标签页中的会话标记为未读 | v2.1.257 |
| Show Logs | - | 查看扩展调试日志 | - |
| Logout | - | 从您的 Anthropic 账户注销 | - |

## 使用屏幕阅读器

在 VS Code 扩展 2.1.236 或更高版本中，聊天面板无需任何设置即可与屏幕阅读器配合使用。对于终端界面，请打开 Claude Code CLI 单独的[屏幕阅读器模式](https://code.claude.com/docs/zh-CN/accessibility.md)。

屏幕阅读器会播报聊天面板中的以下事件：

* **回复**：每条回复在完成后播报，代码块会以行数概括
* **请求**：权限提示、来自 Claude 的问题，以及等待您审查的计划
* **状态变化**：例如 Claude 开始工作、准备好接收输入，或将您的消息加入队列时
* **错误和同意提示**：对话中的错误、[使用额度同意提示](https://code.claude.com/docs/zh-CN/model-config.md#fable-and-usage-credits)，以及[被标记请求提示](https://code.claude.com/docs/zh-CN/model-config.md#ask-before-switching)

### 使用屏幕阅读器浏览对话

您可以通过以下方式浏览对话：

* **在轮次之间跳转**：使用标题导航。每条提示词及其回复都有一个隐藏标题，标签为开启该轮次的提示词。
* **按自己的节奏阅读**：按 `Tab`，直到焦点到达对话。
* **转到最新消息或等待中的权限提示**：从命令面板运行 **Claude Code: Focus Last Message**。

### 使用键盘更改批准的保存位置

某些权限提示选项会保存您的批准，选项的标签会说明保存位置，例如"all projects"或"this session"。要通过键盘更改保存位置，请将焦点移到该选项，然后按 `Left` 或 `Right` 方向键。需要 Claude Code v2.1.268 或更高版本。

## 将 Claude Code CLI、脚本和链接连接到 VS Code

您可以将 Claude Code CLI 连接到 VS Code，或从脚本或链接打开对话。

### VS Code 扩展与 Claude Code CLI

Claude Code 还提供可在终端中运行的命令行界面（CLI）。VS Code 扩展和 CLI 共享您的对话历史和 [Claude Code 设置](https://code.claude.com/docs/zh-CN/settings.md)，因此您可以在其中一个中开始任务，然后在另一个中继续。

部分[命令](https://code.claude.com/docs/zh-CN/commands.md)和 [`!` shell 快捷方式](https://code.claude.com/docs/zh-CN/interactive-mode#shell-mode-with-prefix)仅在 CLI 中可用。要使用它们，请[在 VS Code 的终端中运行 CLI](#run-cli-in-vs-code)。

### 在 VS Code 中运行 Claude Code CLI

VS Code 扩展自带的 Claude Code 用于聊天面板，不会将 `claude` 命令添加到您的终端。要在任何终端（包括 VS Code 的终端）中运行 `claude`，请安装[独立 CLI](https://code.claude.com/docs/zh-CN/setup.md)。如果您的 shell 仍然找不到该命令，请[验证您的 PATH](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#verify-your-path)。

当 CLI 连接到扩展时，diff 会在编辑器中打开，Claude 可以读取 VS Code 的错误和警告。连接方式取决于所用的终端：

* **VS Code 的集成终端**：在已安装扩展的情况下，使用 `` Ctrl+` `` 打开终端，然后运行 `claude`。CLI 会自动连接。
* **外部终端**：在 VS Code 中打开的文件夹里运行 `claude`，输入 `/ide`，然后选择 VS Code。

如果您输入 `/ide` 后看到 `No available IDEs detected`，请检查扩展是否已安装，以及您运行 `claude` 的文件夹是否已在 VS Code 中打开。

#### 在 CLI 中继续聊天面板对话

要在 CLI 中继续[聊天面板](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-chat-panel)对话，请在开始该对话的文件夹中运行 `claude --resume`，然后选择该对话。

#### 切换到终端模式

您可以让编辑器中的 [Claude 图标](https://code.claude.com/docs/zh-CN/vs-code.md#get-started)打开 CLI 而非聊天面板。要进行此设置，请打开 [**Use Terminal** 设置](vscode://settings/claudeCode.useTerminal)，或在 VS Code 设置中搜索 `claudeCode.useTerminal`，然后勾选该复选框。需要[独立 CLI](https://code.claude.com/docs/zh-CN/setup.md)。

### Claude Code CLI 如何连接到 VS Code

CLI 通过名为 `ide` 的本地 [MCP](https://code.claude.com/docs/zh-CN/mcp.md) 服务器连接到 VS Code，该服务器由 VS Code 扩展运行。您无需配置它，因此它不会显示在 `/mcp` 中。要审查它，请参阅 [CLI 发送的内容](#editor-context-the-cli-sends)和[连接的安全保障方式](#ide-server-connection-security)。如果您的组织使用 [`PreToolUse` hook](https://code.claude.com/docs/zh-CN/hooks#pretooluse) 为 MCP 工具设置允许列表，请在该 hook 中考虑到[此服务器的工具](#ide-server-tools)。

#### CLI 发送的编辑器上下文

CLI 连接期间，会随每条提示词发送您的编辑器选中内容和活动文件的路径。包含选中内容时，CLI 的会话记录会显示 `⧉ Selected N lines from <file>`。您可以限制它发送的内容：

* **所有文件**：同时关闭 [**Attach Selection** 和 **Attach Open File** 设置](https://code.claude.com/docs/zh-CN/vs-code-guide.md#keep-your-selection-and-open-file-out-of-your-messages)。
* **敏感文件**：要排除 `.env` 等敏感文件，请为其路径添加 [`Read` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)。匹配的拒绝规则会阻止该文件的选中文本和打开文件通知发送给 Claude。

#### IDE MCP 服务器的连接安全

**传输和身份验证。** 该服务器绑定到 `127.0.0.1` 上 10000–65535 范围内的随机端口，且该端口不可配置。传输和身份验证令牌的工作方式如下：

* **传输**：未加密的 `ws://`。由于该套接字仅限回环，任何能够捕获流量的进程也能从锁文件中读取令牌，因此 TLS 不会增加保护。
* **身份验证令牌**：每次扩展激活都会生成一个新的随机身份验证令牌，并将其写入位于 `~/.claude/ide/<port>.lock` 的锁文件。CLI 必须以 `X-Claude-Code-Ide-Authorization` 标头提供该令牌才能连接。
* **锁文件权限**：在 macOS 和 Linux 上，锁文件的权限为 `0600`，因此只有运行 VS Code 的用户可以读取。如果您启动 VS Code 时其环境中设置了 `CLAUDE_CONFIG_DIR`，锁文件会改为写入 `$CLAUDE_CONFIG_DIR/ide/`。

#### IDE MCP 服务器上的工具

**向模型公开的工具。** 该服务器的工具中只有两个对模型可见。CLI 会在工具列表发送给 Claude 之前过滤掉其余工具。

| 工具名称（hook 中看到的名称） | 作用 | 只读 |
| - | - | - |
| `mcp__ide__getDiagnostics` | 返回语言服务器诊断信息：即 VS Code 问题面板中的错误和警告。可选择限定到单个文件。 | 是 |
| `mcp__ide__executeCode` | 在活动 Jupyter 笔记本的内核中运行 Python 代码。您需要[确认每次运行](#confirm-notebook-cell-runs)。 | 否 |

`mcp__ide__executeCode` 工具需要一个活动笔记本、一个 Python 内核和 Jupyter 扩展 `ms-toolsai.jupyter`。

#### 在 hook 和权限规则中匹配 VS Code 诊断工具

Claude 在 CLI 和聊天面板中使用不同的工具读取 VS Code 的错误和警告。要在 hook 或权限规则中同时涵盖两者，请为 CLI 指定 `mcp__ide__getDiagnostics`，为聊天面板指定 `mcp__claude-vscode__getDiagnostics`。聊天面板的工具需要 Claude Code v2.1.285 或更高版本。

以下 `~/.claude/settings.json` 示例使用[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#mcp)阻止这两个诊断工具：

```json theme={null}
{
  "permissions": {
    "deny": [
      "mcp__ide__getDiagnostics",
      "mcp__claude-vscode__getDiagnostics"
    ]
  }
}
```

#### 确认 Jupyter 笔记本单元格的运行

**Jupyter 执行总是先询问。** `mcp__ide__executeCode` 无法静默运行任何内容。每次调用都会经过以下步骤：

1. 代码以新单元格的形式出现在活动笔记本的末尾。
2. 一个 Quick Pick 菜单会要求您选择 **Execute** 或 **Cancel**。如果您取消或按 `Esc`，则不会运行任何内容。

Quick Pick 确认独立于 `PreToolUse` hook。`mcp__ide__executeCode` 的允许列表条目只是让 Claude 能够*提议*运行单元格；VS Code 中的 Quick Pick 才是让它*真正*运行的关键。

### 从其他工具打开 Claude Code 标签页

要从 shell 别名或脚本打开 Claude Code 标签页，请打开 URL `vscode://anthropic.claude-code/open`。该标签页会在获得焦点的 VS Code 窗口中打开；如果 VS Code 未运行，则会先启动 VS Code。

以下命令可从您的 shell 打开该 URL：

> [tab] macOS
>
> ```bash theme={null}
> open "vscode://anthropic.claude-code/open"
> ```

> [tab] Linux
>
> ```bash theme={null}
> xdg-open "vscode://anthropic.claude-code/open"
> ```

> [tab] Windows PowerShell
>
> ```powershell theme={null}
> Start-Process "vscode://anthropic.claude-code/open"
> ```

> [tab] Windows CMD
>
> ```cmd theme={null}
> start "" "vscode://anthropic.claude-code/open"
> ```

该 URL 接受两个可选查询参数：

| 参数 | 说明 |
| - | - |
| `prompt` | 预填到输入框中的文本。必须经过 URL 编码。提示词会被预填，但不会自动提交。 |
| `session` | 要恢复的[会话 ID](https://code.claude.com/docs/zh-CN/headless.md#continue-conversations)，来自 VS Code 中打开的文件夹。如果找不到该会话，则会开始一个新对话。 |

例如，以下 URL 会打开一个标签页，并在输入框中预填"review my changes"：

```text theme={null}
vscode://anthropic.claude-code/open?prompt=review%20my%20changes
```

### 分享插件安装链接

要让他人直接安装特定[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)，请向其提供 VS Code 扩展的 `install-plugin` URL。打开该链接会启动 VS Code 或将其置于焦点，打开聊天面板，并在插件对话框中打开该插件的作用域选择。在对方选择作用域之前，不会安装任何内容。如果该插件的市场尚未在对方的 Claude Code 中配置，对话框会先要求对方添加该市场。

以下示例链接到 Anthropic 官方市场中的 `code-review` 插件。请将 `plugin` 和 `marketplace` 的值替换为您插件的值：

```text theme={null}
vscode://anthropic.claude-code/install-plugin?plugin=code-review&marketplace=anthropics/claude-plugins-official
```

`install-plugin` URL 接受以下查询参数：

| 参数 | 说明 |
| - | - |
| `plugin` | 插件在其市场中列出的名称。必填。 |
| `marketplace` | 市场的[来源](https://code.claude.com/docs/zh-CN/plugins/install.md#add-a-marketplace)：GitHub `owner/repo`、`https://` URL，或 git SSH 地址（例如 `git@github.com:owner/repo.git`）。省略时默认为 `anthropics/claude-plugins-official`。 |

如果链接失败并显示 `Invalid plugin installation URL`，请检查您是否将 `marketplace` 参数设置为市场的来源，因为不接受市场的名称。要将 `anthropics` GitHub 组织以外的市场固定到某个分支或标签，请在 `marketplace` 值的末尾添加 `%23` 以及分支或标签名称。

在 GitHub 上，请将 URL 放在代码块中，因为[该链接在那里会以纯文本形式呈现](https://code.claude.com/docs/zh-CN/deep-links.md#the-link-renders-as-plain-text-instead-of-being-clickable)。

## 禁用或卸载 VS Code 扩展

要关闭或移除 Claude Code 扩展，请打开 VS Code 的扩展视图，选择 **Claude Code**，然后选择一项操作：

* **Disable**：关闭扩展但保留安装。要仅为当前工作区关闭它，请从 **Disable** 按钮的下拉菜单中选择 **Disable (Workspace)**。
* **Uninstall**：移除扩展。之后，您可以[移除它遗留的数据](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#remove-leftover-data)，并[防止 Claude Code CLI 重新安装它](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#an-uninstalled-extension-comes-back)。

## 相关资源

* [CLI 参考](https://code.claude.com/docs/zh-CN/cli-reference.md)：`claude` 的命令和标志
* [从链接启动会话](https://code.claude.com/docs/zh-CN/deep-links.md)：从 `claude-cli://` 链接打开终端会话
