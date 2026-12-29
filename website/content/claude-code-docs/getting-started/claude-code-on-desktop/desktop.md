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

# 桌面应用

> Claude Desktop 中 Code 选项卡的参考：并行会话、diff 审查、应用预览、计算机使用、连接器和企业配置。

在 Claude Desktop 应用中，Claude Code 就是 **Code** 选项卡。该应用还包含聊天和 [Cowork](https://claude.com/product/cowork)，后者负责更长的代理工作。本页是 Code 选项卡的参考。

> [card] [下载 macOS 版本](https://claude.ai/claude-code/desktop-download?platform=mac\&utm_source=claude_code\&utm_medium=docs)
>
> 适用于 Intel 和 Apple Silicon 的通用版本

> [card] [下载 Windows 版本](https://claude.ai/claude-code/desktop-download?platform=win\&utm_source=claude_code\&utm_medium=docs)
>
> 适用于 x64 处理器，以及 Windows 11 上的 ARM64

> [card] [获取 Claude for Linux（测试版）](https://code.claude.com/docs/zh-CN/desktop-linux.md)
>
> Ubuntu 和 Debian 的 apt 或 .deb

要在配备 ARM64 处理器的 Windows 10 上安装，请下载 [ARM64 安装程序](https://claude.ai/claude-code/desktop-download?platform=win-arm64\&utm_source=claude_code\&utm_medium=docs)。在 Linux 上，使用 apt 安装；请参阅 [Claude Desktop on Linux](https://code.claude.com/docs/zh-CN/desktop-linux.md)。

安装后，启动 Claude，登录，然后点击 **Code** 选项卡。有关首次会话的演练，请参阅[快速开始指南](https://code.claude.com/docs/zh-CN/desktop-quickstart.md)。

在 Code 选项卡中，每个对话都是一个**会话**，拥有自己的聊天历史。侧边栏列出您的会话，让您可以并行运行多个会话。在一个会话中，您可以：

* [使用 diff 视图审查和评论更改](#review-changes-with-diff-view)，然后[通过 CI 监控生成的 PR](#monitor-pull-request-status)
* [在浏览器窗格中预览你的运行应用](#preview-your-app)，同时 Claude 验证自己的更改，并[在其旁边打开外部网站](#browse-external-sites)
* 在 iOS Simulator 窗格中[观看 Claude 运行和测试你的 iOS 应用](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md)
* [整理窗格](#arrange-your-workspace)，将聊天、diff、浏览器、终端和文件编辑器并排放置
* 提出[侧边问题](#ask-a-side-question-without-derailing-the-session)，使用会话的上下文而不偏离主线
* 让 Claude [检查、消息或存档你的其他会话](#work-across-sessions)
* [连接外部工具](#connect-external-tools)，如 GitHub、Slack 和 Linear
* 让 Claude [打开应用和控制你的屏幕](#let-claude-use-your-computer)
* 在你的机器上、[云中](#run-long-running-tasks-in-the-cloud)或通过 [SSH](#ssh-sessions) 运行

有关[计划的定期工作](https://code.claude.com/docs/zh-CN/desktop-scheduled-tasks.md)、[快捷键](#keyboard-shortcuts)或[从手机发送任务](https://code.claude.com/docs/zh-CN/mobile.md)，请参阅链接的页面和部分。如果您已经使用基于终端的 CLI，请参阅 [CLI 比较](#coming-from-the-cli)了解哪些内容可以继续使用。

## 启动会话

在发送第一条消息之前，请在输入框下方的一行中选择环境、项目文件夹和模型，并选择权限模式：

* **环境**：使用环境选择器选择 Claude 运行的位置。请参阅[环境配置](#environment-configuration)。
  * 如果新会话将环境显示在输入框上方而不是下方，请按照[早期布局的步骤](#check-which-layout-you-have)操作。
  * 如果输入框位于窗口中间，请按照[居中输入框的步骤](#start-a-session-from-a-centered-prompt-box)操作。
* **项目文件夹**：点击环境选择器旁边的项目文件夹控件，选择 Claude 工作的文件夹。
  * **云端会话**：选择[仓库](#run-long-running-tasks-in-the-cloud)而不是文件夹
  * **[已保存的本地或 SSH 环境](#create-a-saved-environment)**：该环境已包含其文件夹。要更改文件夹，请[编辑该环境](#use-edit-or-remove-a-saved-environment)。
* **权限模式**：使用该行中的[模式选择器](#choose-a-permission-mode)，或输入框 **+** 菜单中的 **Permission mode** 选项，选择 Claude 拥有多少自主权。您可以在会话期间更改权限模式。
* **模型**：从该行靠右端的模型选择器中选择一个[模型](https://code.claude.com/docs/zh-CN/model-config.md#available-models)。您可以在会话期间更改模型。

输入您的任务并按 **Enter** 启动。

### 从居中的输入框启动会话

如果新会话将输入框显示在窗口中间，请使用输入框下方的菜单选择文件夹以及 Claude 运行的位置：

* **项目文件夹**：打开文件夹菜单（第一个控件），然后选择一个最近使用的文件夹或 **Open a folder** 选项。云端会话的仓库位于 **Repositories** 子菜单中，已保存的环境位于 **Environments** 子菜单中。
* **Claude 运行的位置**：打开 **Runs on** 菜单（第二个控件），然后选择 **Local** 或 **Cloud**。
  * SSH 连接和 WSL 发行版位于 **Other machines** 子菜单中。
  * 如果您选择了一个文件夹且它是本地 Git 仓库，**Branch** 选项和 **Worktree** 开关位于 **Runs on** 菜单的底部。
* **Runs on 菜单被隐藏**：要重新显示该菜单，请打开文件夹菜单，并从您所选的环境切换出去：
  * **在您的计算机上或云端**：选择 **Open a folder** 并选择一个文件夹
  * **在 SSH 机器或 WSL 发行版上**：在 **Environments > Other machines** 下选择其名称

## 使用代码

为 Claude 提供正确的上下文，控制它自主执行的工作量，并审查它所做的更改。

### 使用提示框

输入您想让 Claude 做的事情，然后按 **Enter** 发送。Claude 会读取您的项目文件，进行更改，并根据您的[权限模式](#choose-a-permission-mode)运行命令。您可以随时重定向 Claude：点击停止按钮立即中断，或输入更正并按 **Enter** 发送，无需停止正在运行的操作。Claude 会在当前操作完成后立即读取更正，并在下一步之前进行调整。

点击提示框旁边的 **+** 按钮，可以访问文件附件、[skill](#use-skills)、[连接器](#connect-external-tools) 和[插件](#install-plugins)。

### 与 Claude 进行语音通话

要开始语音通话，如果您在输入框中看到 **Talk to Claude** 按钮，请点击它。Claude 会以语音回答，并将您的请求传递给会话。请在屏幕上回答权限提示和计划批准。要挂断，请点击 **End call**。

**Talk to Claude** 按钮的图标如下：

![Talk to Claude 图标：五条竖线，中间一条最高](https://mintcdn.com/claude-code/4KnY2PXVwLx7T7zv/images/voice-call-icon.svg?fit=max\&auto=format\&n=4KnY2PXVwLx7T7zv\&q=85\&s=43f4ee93a8165ece34f8b98e1d32860c)

语音通话目前在 Pro、Max、Ultra 和 Team 套餐上处于公测阶段。如果您在 [claude.ai/code](https://claude.ai/code) 的云端会话中看到同样的按钮，它也会在那里开始通话。

### 接受建议的提示词

Claude 回复后，Code 选项卡可能会在空的输入框中以灰色文本显示建议的下一条提示词。Claude Code 通过一个简短的后台请求，根据您的对话[生成每条建议](https://code.claude.com/docs/zh-CN/interactive-mode.md#prompt-suggestions)，该请求会计入您套餐的用量限制或您的 API 费用。

* **使用建议**：按 **Tab** 或 **右箭头** 将其放入输入框，根据需要进行编辑，然后按 **Enter** 发送。在接受建议之前按 **Enter** 不会发送它。
* **编写自己的提示词**：直接开始输入。建议仅在输入框为空且没有附加文件时显示。

在 **Settings > Code** 或 **Settings > Claude Code** 中关闭 **Prompt suggestions** 即可停止显示建议。每个会话会在下次启动或恢复时停止显示建议。

### 向提示添加文件和上下文

要向 Claude 提供文件，请在输入框中 @mention 它或附加它：

* **@mention 文件**：输入 `@` 后跟文件名，将文件添加到对话上下文。
  * **在云端会话中**：`@` 只有在您发送第一条消息后才能列出文件。如果 `@` 未列出任何文件，请先发送不含该文件的第一条消息，然后在下一条消息中 @mention 该文件。
* **附加文件**：通过输入框旁边的 **+** 按钮将图像、PDF 和其他文件附加到您的提示词，或直接将文件拖放到提示词中。这对于共享错误的屏幕截图、设计模型或参考文档很有用。
  * **在 [WSL 会话](https://code.claude.com/docs/zh-CN/desktop-wsl.md)中**：如果 **+** 菜单显示 **Add image** 而不是 **Add files or photos**，则您只能附加图像。要向 Claude 提供会话文件夹中的任何其他文件，请 @mention 它。

### 选择权限模式

权限模式控制 Claude 是否在编辑文件、运行命令或两者之前询问。要自己批准更改，请切换到 Manual。

您可以通过以下任一您看到的控件切换权限模式：

* 输入框下方一行中的模式选择器
* 输入框 **+** 菜单中的 **Permission mode** 选项

要为新的本地会话设置默认权限模式，请将 `permissions.defaultMode` 添加到您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)。

您在本地会话中选择的模式会按文件夹被记住，并优先于项目 `.claude/` 设置中的 `defaultMode`。新的本地会话仍可能以 `~/.claude/settings.json` 或托管设置中的 `defaultMode` 启动，因此请在发送第一条消息之前检查权限模式。如果您选择 Plan，它仅适用于当前会话。

| 模式 | 设置键 | 行为 |
| - | - | - |
| **Manual** | `default` | Claude 在编辑文件或运行命令之前询问。您会看到 diff，可以接受或拒绝每项更改。 |
| **Accept edits** | `acceptEdits` | Claude 自动接受文件编辑和常见的文件系统命令，如 `mkdir`、`touch` 和 `mv`，但在云端会话之外，运行其他非只读的终端命令之前仍会询问。当您信任文件更改并希望更快迭代时，请使用此选项。 |
| **Plan** | `plan` | Claude 读取文件并运行命令进行探索，然后在开始工作之前提出计划。适合复杂任务，您想先审查方法。 |
| **Auto** | `auto` | Claude 在运行时不会出现常规的权限提示；在大多数 shell 命令和网络请求等操作运行之前，后台分类器会检查这些操作是否符合您的请求。如果模式选择器中的 **Auto** 选项显示为灰色或缺失，请参阅[自动模式可用性](#auto-mode-availability)。 |
| **Bypass permissions** | `bypassPermissions` | Claude 会跳过大多数权限提示。检查仍可能阻止[任何模式都不会自动批准的操作](https://code.claude.com/docs/zh-CN/permission-modes.md#actions-no-mode-auto-approves)以及删除会话等桌面操作，不过[归档会话](#work-across-sessions)会照常运行。等同于 `--dangerously-skip-permissions`。在 Pro、Max 和 Ultra 套餐上，请在 **Settings > Code** 或 **Settings > Claude Code** 中启用"Allow bypass permissions mode"。在 Team 和 Enterprise 套餐上，由组织策略控制它。仅在沙箱容器或虚拟机中使用。 |

当您在以下任一位置将 `permissions.defaultMode` 键设置为 `dontAsk` 时，模式选择器会为新的本地、SSH 或 WSL 会话列出 [`dontAsk` 模式](https://code.claude.com/docs/zh-CN/permission-modes#allow-only-pre-approved-tools-with-dontask-mode)：

* [服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)
* [您计算机的托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)。在 Windows 上，请在添加托管设置文件之前[保持 WSL 会话开启](https://code.claude.com/docs/zh-CN/admin-setup.md#wsl-sessions-in-claude-code-desktop)
* `~/.claude/settings.json`，适用于本地会话

在 WSL 会话中，`dontAsk` 需要 Claude Desktop v18.57950.0 或更高版本；使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)时，需要 v5.11492.0 或更高版本。

> [!TIP]
>
> 在 Plan 中开始复杂任务，以便 Claude 在进行更改之前制定方法。一旦您批准计划，切换到 Accept edits 或 Manual 来执行它。有关此工作流的更多信息，请参阅[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)。

云端会话支持 Accept edits、Plan 和 Auto。在 Accept edits 模式下，在大多数云端会话中，Claude 无需询问即可运行大多数 shell 命令并进行大多数文件编辑。Bypass permissions 在云端会话中不可用，包括[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中的会话。

Enterprise 管理员可以限制哪些权限模式可用。有关详细信息，请参阅[企业配置](#enterprise-configuration)。

#### 自动模式可用性

自动模式对 Anthropic API 上的所有用户可用，需要 Claude Opus 4.6 或更高版本、Sonnet 4.6 或更高版本、Haiku 5.5，或 [Fable 模型](https://code.claude.com/docs/zh-CN/model-config.md#work-with-fable)。组织管理员可以使用[托管设置](#managed-settings)中的 `disableAutoMode` 键关闭自动模式。

使用 Amazon Bedrock、Microsoft Foundry 或 Google Cloud 的 Agent Platform（前身为 Vertex AI）等[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)时，自动模式同样适用于相同的模型。在这些提供商上，Opus 4.6 和 Sonnet 4.6 还需要 Claude Desktop v6.28899.2 或更高版本。如果在选择 Opus 4.6 或 Sonnet 4.6 时 **Auto** 选项显示为灰色并提示 `Not available for the selected model`，请[检查您的版本](#check-your-version)并更新 Desktop。

### 预览您的应用

Claude 可以启动开发服务器并在浏览器窗格中打开它以验证其更改。这适用于前端 Web 应用以及后端服务器：Claude 可以测试 API 端点、查看服务器日志，并迭代它发现的问题。您可以随时要求 Claude 进行预览。

在本地会话中，点击 Claude 回复中指向 HTML、PDF 或视频文件的链接，即可在浏览器窗格中打开它。在 SSH 或 WSL 会话中，您可以[预览 HTML 文件](#preview-html-files-in-ssh-and-wsl-sessions)。

> [!NOTE]
>
> 在 [SSH 会话](#ssh-sessions)中，Claude 没有浏览器窗格的工具，因此无法在窗格中打开您的应用，也无法[自动验证](#auto-verify-changes)其更改。该窗格的 **Dev servers** 菜单和您[配置的预览服务器](#configure-preview-servers)也不可用。要自己查看应用，请在远程机器上启动其服务器，然后[将其端口转发到您的计算机](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#reach-a-port-on-the-remote-machine)。

如果在本地会话中 Claude 启动服务器后浏览器窗格没有打开，请点击聊天中该服务器卡片上的 **Open**。

从浏览器窗格，您可以：

* 直接在浏览器窗格中与运行的应用交互
* 观看 Claude 验证其自己的更改：它拍摄屏幕截图、检查 DOM、点击元素、填充表单，并修复它发现的问题
* 从浏览器窗格标题栏中的 **Dev servers** 菜单启动或停止服务器，或一次停止所有服务器
* 通过浏览器窗格 **⋯** 菜单中的 **Keep cookies**，选择浏览器在您退出 Desktop 后是否保留 cookie。在 SSH 会话中，无论您选择哪个选项，都会丢失这些 cookie。

Claude 根据您的项目创建初始服务器配置。如果您的应用使用自定义开发命令，编辑 `.claude/launch.json` 以匹配您的设置。有关完整参考，请参阅[配置预览服务器](#configure-preview-servers)。

要清除浏览器保存的数据，请在浏览器窗格的 **⋯** 菜单中选择 **Clear browsing data**。要打开或关闭 **Let Claude use the built-in browser**，请前往 **Settings > Code** 或 **Settings > Claude Code**。

#### 在 SSH 和 WSL 会话中预览 HTML 文件

在 [SSH](#ssh-sessions) 或 [WSL](https://code.claude.com/docs/zh-CN/desktop-wsl.md) 会话中，点击 Claude 回复中指向 HTML 文件的链接，即可在浏览器窗格中预览该文件。如果预览中的图表或表格一直为空，预览上方的提示会告诉您原因：

* **提示说明脚本不会运行**：在 Claude Desktop v4.23118.0 之前，这些预览不运行脚本，因此请更新 Desktop 并重新打开该文件。如果 Desktop 已是最新版本而提示仍然存在，请重启 Desktop。如果提示依然存在，可能是[您的组织关闭了脚本](#turn-off-scripts-in-ssh-and-wsl-previews-for-your-organization)，请咨询您的管理员。
* **提示未提及脚本**：例如 `Parts may be missing here`。文件中编写的脚本会运行，但从网络加载其库的图表会保持为空。如果提示中有 **Export** 按钮，请选择它，然后在您的浏览器中打开保存的文件，网络内容会在那里加载。

如果您关闭了该提示，请重新打开文件以使其再次显示。

#### 为您的组织关闭 SSH 和 WSL 预览中的脚本

要阻止 [SSH 和 WSL 会话中的 HTML 预览](#preview-html-files-in-ssh-and-wsl-sessions)在浏览器窗格和 [**Files** 窗格](#open-and-edit-files)中运行脚本，请将 [`disableRemotePreviewScripts` 托管设置](#managed-settings) 设为 `true`。用户仍可浏览外部网站。浏览器窗格需要 Claude Desktop v5.1231.0 或更高版本，文件窗格需要 v7.37095.0 或更高版本。

> [!NOTE]
>
> 要在 v5.1231.0 之前的版本中阻止浏览器窗格 HTML 预览中的脚本，请更新 Desktop，或同时将 `disableBrowserExternalNavigation` 设置为 `true`。这样，在任何接收 `disableBrowserExternalNavigation` 的计算机上，用户都[无法浏览外部网站](#restrict-external-browsing-for-your-organization)。在设置 `disableBrowserExternalNavigation` 之前，请查看[它对 Cowork 和聊天的影响](#external-browsing-settings-also-apply-to-cowork-and-chat)。对于文件窗格，这两个键都需要 v7.37095.0 或更高版本，因此请更新 Desktop。

请在您的[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中设置每个键，或在运行 Desktop 的计算机上的 [Claude Code MDM 策略或托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)中设置。Desktop 不会从远程机器、WSL 发行版、[`policyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#policyhelper) 或 [Desktop 自身的策略](#device-management-policies)中读取这些键。使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)时，请使用 MDM 策略或该文件。

> [!WARNING]
>
> 如果运行 Desktop 的计算机尚未接收任何 Claude Code 托管设置，还请在您创建的托管设置中将 [`parentSettingsBehavior`](https://code.claude.com/docs/zh-CN/settings-reference#parentsettingsbehavior) 设置为 `"merge"`。Desktop 会将其自身的策略传递给 Claude Code，如果没有 `"merge"`，一旦该计算机拥有托管设置，Claude Code 就会[忽略该策略](https://code.claude.com/docs/zh-CN/managed-settings.md#let-an-embedding-host-add-policy)。在 Windows 上，如果您创建了托管设置文件，用户也会失去 WSL 会话，直到您[允许它们](https://code.claude.com/docs/zh-CN/admin-setup.md#wsl-sessions-in-claude-code-desktop)。
>
> 如果该计算机已经接收 Claude Code 托管设置，请将此设置添加到这些设置中，并保持其中的 `parentSettingsBehavior` 不变。在拥有多个 MDM 策略或托管设置文件的计算机上，请使用[优先级最高的那一个](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)。

然后让用户重启 Desktop 以确保设置生效，并告诉他们会出现什么情况：

* **他们在浏览器窗格中打开的 SSH 和 WSL 文件**：预览不运行脚本，因此由脚本绘制的图表和表格会保持为空
* **正在运行脚本的浏览器窗格预览**：如果 Desktop 在重启之前就获取了该设置，这些预览会关闭。用户会看到一条以 `This preview closed because scripts are turned off for previews.` 开头的消息
* **他们在文件窗格中打开的 SSH 和 WSL 文件**：HTML 文件会以代码形式显示，而不是显示其预览。用户会看到 `HTML preview isn’t available here, so this file is shown as code.`
* **他们导出的文件**：如果用户[导出文件](#preview-html-files-in-ssh-and-wsl-sessions)并在浏览器中打开，无论是否启用此设置，其脚本都会在那里运行

##### 检查计算机上是否仍有脚本运行

重启后，在该计算机上的浏览器窗格中，从 SSH 或 WSL 会话[打开任意 HTML 文件](#preview-html-files-in-ssh-and-wsl-sessions)。如果预览上方的提示未提及脚本，说明脚本在那里仍会运行。请检查 [Desktop 的版本](#check-your-version)、您放置该键的位置，以及其值是否为 JSON 布尔值 `true`。

然后[选择 **Files**](#arrange-your-workspace)，并从文件树中打开同一文件。脚本关闭时，几秒钟后该窗格不会为该文件提供 **Preview**（眼睛图标）。如果窗格显示了页面或仍提供 **Preview**，说明脚本在那里仍会运行。请进行相同的检查；对于文件窗格，[Desktop 的版本](#check-your-version)必须为 v7.37095.0 或更高版本。

### 浏览外部网站

浏览器窗格是一个选项卡式浏览器，因此您可以在运行的应用旁边打开文档、问题跟踪器或任何其他网站。要打开浏览器，在 macOS 上按 **Cmd+Shift+B** 或在 Windows 上按 **Ctrl+Shift+B**，或[选择 **Browser**](#arrange-your-workspace)。您可以在窗格中登录网站，包括弹出式登录流程，例如 Google OAuth。

您第一次点击聊天中的外部链接时，会出现一个对话框，询问链接是在浏览器窗格中打开还是在您的默认浏览器中打开。要在之后更改您的选择，请使用浏览器窗格 **⋯** 菜单中的 **Open links in built-in browser**。如果该选项不在其中，请在该菜单中打开 **More settings**。在 macOS 上 **Cmd** 点击或在 Windows 上 **Ctrl** 点击会直接在您的默认浏览器中打开链接。

Claude 可以使用与[验证您的应用](#preview-your-app)相同的工具读取和交互外部页面，并进行两项额外的安全检查：

* 当会话的[自动模式可用](#auto-mode-availability)时，其安全分类器会审查 Claude 在外部页面上的写入操作，例如输入。该审查适用于每个权限模式，不过 Claude Code v2.1.345 或更高版本[可以在 Bypass permissions 模式下跳过它](https://code.claude.com/docs/zh-CN/permission-modes.md#skip-all-checks-with-bypasspermissions-mode)。被标记的操作会被阻止，或在[多次被阻止](https://code.claude.com/docs/zh-CN/permission-modes.md#when-auto-mode-falls-back)后需要您的批准。
* 在 Claude 使用新网站之前，权限卡可能会请求您批准该网站。

#### 批准 Claude 在网站上的操作

在 Auto 和 Bypass permissions 模式之外，Claude 使用您尚未批准的外部网站之前，会出现权限卡。请选择 **Deny** 选项或某个允许选项。一张卡片上最多会显示以下其中两个允许选项：

* **Allow once**：批准 Claude 在浏览器窗格选项卡中所在或正在打开的页面，直到该选项卡重新加载或加载其他页面
* **Allow for this session**：在此会话中批准该网站，最长 24 小时；如果您退出应用或归档该会话，则会提前结束
* **Always allow**：在您的设备上保存该网站的批准，您可以在设置中撤销它

每个网站都需要自己的批准。您的本地开发服务器和项目文件不需要批准。

在金融类、高风险和公司内部网站上，即使在 Auto 和 Bypass permissions 模式下，Claude 也可能请求您的批准，有时每个操作都需要批准。

即使在批准的网站上，Claude 也不会在没有您的输入的情况下购买物品、创建账户或绕过 CAPTCHA。在浏览器窗格中浏览使用与 [Claude in Chrome 扩展程序](https://code.claude.com/docs/zh-CN/chrome.md)相同的安全模型。有关 Claude 如何处理敏感网站和风险操作的信息，请参阅[安全使用 Chrome 中的 Claude](https://support.claude.com/en/articles/12902428-using-claude-in-chrome-safely)。

#### 在浏览器和 Chrome 扩展之间选择

浏览器窗格使用与您的个人浏览器分开的浏览器配置文件。将其用于构建和测试您的应用以及不需要您的身份的网站。当您想让 Claude 在您的登录会话中以您的身份操作时，请改用 [Claude in Chrome 扩展程序](https://code.claude.com/docs/zh-CN/chrome.md)，它共享您的浏览器的登录状态。

#### 为您的组织限制外部浏览

浏览器遵循与 Claude in Chrome 扩展相同的[网站允许列表和阻止列表控制](https://support.claude.com/en/articles/13065128-claude-in-chrome-admin-controls)。如果您的组织已经为扩展配置了这些列表，浏览器会自动遵循它们。管理员也可以使用 [`browserExternalPageTools` 托管设置](#managed-settings)关闭 Claude 在外部页面上的工具。禁用工具后，用户仍然可以访问外部网站；Claude 的工具无法读取或操作它们。

要完全关闭外部浏览，请将 [`disableBrowserExternalNavigation` 托管设置](#managed-settings)设置为 `true`。这会阻止浏览器中的所有外部导航，包括您的组织允许列表上的网站。localhost 开发服务器和文件预览继续工作，但 [SSH 和 WSL 会话中的 HTML 预览](#turn-off-scripts-in-ssh-and-wsl-previews-for-your-organization)不会运行脚本。使用 `browserExternalPageTools` 让用户继续浏览外部网站而不使用 Claude 的工具，使用 `disableBrowserExternalNavigation` 为用户和 Claude 阻止外部网站。

#### 外部浏览设置同样适用于 Cowork 和聊天

如果您设置了 `browserExternalPageTools` 或 `disableBrowserExternalNavigation`，也会限制 Desktop 应用的 [Cowork](https://claude.com/docs/cowork/overview) 和聊天中的内置浏览器，因为它与 Code 选项卡的浏览器窗格是同一个浏览器。

每项设置在 Cowork 和聊天中的限制都比在 Code 选项卡中更多：

* **`browserExternalPageTools` 设为 `"disabled"`**：Claude 的工具无法打开、读取或操作内置浏览器中的页面，包括 localhost 页面。用户仍可自行在其中浏览。
* **`disableBrowserExternalNavigation` 设为 `true`**：内置浏览器对用户和 Claude 均处于关闭状态，包括 localhost 页面

设置任一键后，[Claude in Chrome 扩展程序](https://code.claude.com/docs/zh-CN/chrome.md)仍保持开启。要限制该扩展，请使用 [Claude in Chrome 管理员控制](https://support.claude.com/en/articles/13065128-claude-in-chrome-admin-controls)。

### 使用 diff 视图审查更改

Claude 对您的代码进行更改后，diff 视图让您在创建 Pull Request 之前逐个文件审查修改。要打开 diff 视图，请点击[会话详情面板](#see-session-details)的 **Changes** 卡片中的行数统计，例如 `+12 -1`，或[选择 **Changes**](#arrange-your-workspace)。云端会话相对于基础分支的 diff 可能[不包含尚未推送的更改](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#troubleshoot-a-missing-file-in-the-diff-view)。

要对特定行进行评论，请将鼠标悬停在某一行上，然后点击其行号旁出现的 **+** 以打开评论框。输入您的反馈并按 **Enter** 添加评论。在多行添加评论后，一次提交所有评论：

* **macOS**：按 **Cmd+Enter**
* **Windows**：按 **Ctrl+Enter**

Claude 读取您的评论并进行请求的更改，这些更改显示为您可以审查的新 diff。

### 审查您的代码

要让 Claude 在您提交之前审查您的更改，请在[输入框](#use-the-prompt-box)中输入 `/code-review`。审查完成后，结果会出现在对话中。

在本地、[SSH](#ssh-sessions) 和 [WSL](https://code.claude.com/docs/zh-CN/desktop-wsl.md) 会话中，结果会显示为一张按文件分组的 **Code review** 卡片。使用该卡片处理这些结果：

* 点击 **Walk through in changes** 打开 diff 视图，逐条查看结果。当前 diff 中的结果会显示在其对应的行上，您可以在那里点击 **Fix this one** 或忽略它。
* 点击 **Apply fixes** 让 Claude 修复仍未处理的结果。

在任何会话中，您也可以在输入框中要求 Claude 修复审查发现的问题。有关 `/code-review` 检查的内容及其接受的参数，请参阅[使用 `/code-review` 在本地审查](https://code.claude.com/docs/zh-CN/code-review-local)。

### 监控 Pull Request 状态

要让 Claude 修复失败的检查，或让 GitHub 合并 Pull Request，请打开 **Auto-fix** 或 **Merge when ready**。打开 Pull Request 后，它会连同其 CI 检查状态一起显示在[会话详情面板](#see-session-details)的 **Changes** 卡片中。打开其标题旁边的 **⋯** 菜单：

* **Auto-fix**：在本地、SSH 或 WSL 会话中，Claude 还会处理除您之外的其他人留下的新审查评论。评论作者必须拥有该仓库的推送权限，或者是 GitHub App。
* **Merge when ready**：为该 PR 启用 GitHub 的自动合并。在本地、SSH 或 WSL 会话中，Desktop 会请求 squash 合并，除非仓库不允许 squash 合并或基础分支使用合并队列。
  * **在 SSH 和 WSL 会话中**：对于 github.com 上将您的账户列为作者的 Pull Request，您可以打开 **Merge when ready**。对于任何其他 Pull Request，请在 GitHub 上启用自动合并。
  * **如果仓库不允许自动合并**：**Merge when ready** 无法打开，因此请先在您的 [GitHub 仓库设置](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-auto-merge-for-pull-requests-in-your-repository)中启用自动合并
* **[早期布局](#check-which-layout-you-have)**：会话有 Pull Request 后，点击其状态栏上的 **CI**。

要在 PR 合并或关闭后自动归档会话，请在 **Settings > Code** 或 **Settings > Claude Code** 中打开[自动归档](#archive-a-session)。

> [!NOTE]
>
> PR 监控需要在您的机器上安装并认证 [GitHub CLI (`gh`)](https://cli.github.com/)。
>
> 在 [SSH 会话](#ssh-sessions)中，请在点击 **Create PR** 之前在远程机器上设置好 `git` 和 `gh`，因为 Claude 会在那里推送分支并运行 `gh pr create`。然后在那里检查 `git push` 是否可用，以及 `gh auth status` 是否报告您已登录。

## 整理工作区

Code 选项卡围绕可以以任何布局排列的窗格构建：聊天、diff、浏览器、终端、文件、计划、任务和子代理，以及 macOS 上的 [iOS Simulator](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md)。通过窗格的选项卡或其顶部的手柄拖动窗格来重新定位它，或拖动窗格边缘来调整大小。在 macOS 上按 **Cmd+\\** 或在 Windows 上按 **Ctrl+\\** 来关闭焦点窗格。

要打开其他窗格，请将鼠标悬停在会话顶部的图标上，查看每个按钮的名称，例如 **Terminal** 或 **Show side panel**。然后按照您所看到的按钮执行相应步骤：

* **Show side panel** 或 **Hide side panel**：如果面板处于隐藏状态，请先显示它，然后从面板的列表或 **+** 菜单中选择一个窗格。
* **Terminal**、用于 diff 视图的 **Changes**、**Browser** 和 **Files**：点击该窗格的按钮。如果您看不到该按钮，请在会话标题后的 **⋯** 菜单中，从 **View options** 或 **More > View options** 里选择该窗格。

要打开 **Background tasks** 或 **Plan**，请在会话有内容可在其中显示后，从侧边面板或从 **View options** 或 **More > View options** 中选择它。

要在多个屏幕上工作，可以将 diff 或终端等窗格弹出到其自己的窗口中，完成后再停靠回来。Claude 继续在主窗口中工作。

> [!NOTE]
>
> 本部分中的窗格布局、终端、文件编辑器和视图模式需要 Claude Desktop v1.2581.0 或更高版本。在 macOS 上打开 **Claude > Check for Updates…** 或在 Windows 上打开 **Help > Check for Updates…** 来更新。如果是通过 Microsoft Store 安装的，请在 Store 中更新。

### 查看会话详细信息

会话详细信息面板是聊天旁的一组卡片，显示会话在何处运行、它更改了什么以及它正在运行什么。该面板在您启动会话后出现，前提是聊天区域足够宽。

#### 查看或编辑指令和记忆

在本地会话中，如果面板的 **Environment** 卡片显示 **Instructions** 和 **Memory**，您可以查看和编辑该文件夹的 [`CLAUDE.md`](https://code.claude.com/docs/zh-CN/memory#claude-md-files) 以及保存在您计算机上的[自动记忆](https://code.claude.com/docs/zh-CN/memory.md#auto-memory)：

* **要求**：Pro、Max、Ultra、Team 或 Enterprise 套餐以及 Claude Desktop [v18.19841.0 或更高版本](#check-your-version)
* **打开方式**：点击 **Instructions** 或 **Memory**，或为已保存的本地环境打开 [**Edit environment**](#use-edit-or-remove-a-saved-environment)
* **从草稿开始**：如果 **Instructions** 为空，请点击 **Draft for me**，让 Claude 根据该文件夹中的文件建议指令

在 SSH 或 WSL 会话中，如果 **Environment** 卡片显示 **Instructions** 和 **Memory**，您可以查看这两者。如果其中任一项为只读，请让 Claude 进行更改。

#### 隐藏或显示会话详细信息面板

要隐藏或显示该面板，请点击会话标题栏中的 **Hide session rail** 或 **Show session rail**，或在标题栏 **⋯** 菜单的 **View options** 下点击它们。如果标题栏显示的是 **Activity panel** 按钮，请点击该按钮。如果仍然看不到该面板，请[检查您使用的是哪种 Code 选项卡布局](#check-which-layout-you-have)。

如果在 mod 的[背景](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md#put-a-backdrop-behind-the-conversation)显示时面板消失，请点击 **Show session rail** 或 **Activity panel** 将其恢复。

### 最小化窗格

要让终端、浏览器、[iOS Simulator](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md) 或[侧边聊天](#ask-a-side-question-without-derailing-the-session)以较小尺寸保持在视野中，请点击窗格标题中的 **Minimize**。该按钮需要 Claude Desktop v4.0.0 或更高版本。使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)时，则需要 v5.11492.0 或更高版本，因此请[检查您的版本](#check-your-version)。在云端会话中，浏览器窗格没有该按钮。

最小化的窗格会出现在[会话详细信息面板](#see-session-details)中，或悬浮在聊天区域的一角：

* **在面板中**：最小化的窗格位于面板卡片下方，此时无法移动或调整其大小。要改为让它悬浮在聊天区域上方，请[隐藏面板](#hide-or-show-the-session-details-panel)。
* **在聊天区域的一角**：将鼠标悬停在最小化的窗格上以显示其标题。拖动标题可将其移动到另一个角落。要调整其大小，请拖动最小化窗格中最靠近聊天区域中心的那个角。

要恢复完整窗格，请点击最小化窗格标题中的 **Expand**。要改为关闭最小化的窗格，请点击 **Expand** 旁的关闭按钮。

### 在终端中运行命令

集成终端让您无需切换到另一个应用即可在会话旁运行命令。要打开它，请[选择 **Terminal**](#arrange-your-workspace)，或在 macOS 或 Windows 上按 **Ctrl+\`**。终端在您的会话工作目录中打开，因此 `npm test` 或 `git status` 等命令看到的是 Claude 正在编辑的相同文件。

要打开第二个终端选项卡，请点击终端上方的 **+**，如果打开了菜单，再选择 **Terminal**。

终端在本地和 [SSH](#ssh-sessions) 会话中可用，但在以下情况下可能不可用：

* **部分 WSL 会话**：请参阅[如果终端或连接器不可用](https://code.claude.com/docs/zh-CN/desktop-wsl.md#check-for-the-terminal-and-connectors)
* **Windows 远程机器上的部分 SSH 会话**：请让 Claude 运行您的命令，或在您自己的终端中使用 `ssh`

### 打开和编辑文件

要打开 Claude 提到的文件，请点击聊天中的文件路径。

要自己编辑文件，请使用[文件窗格](#arrange-your-workspace)：

* **本地会话**：您可以编辑会话工作目录中的文件，但 `.mcp.json` 和 `.claude/settings.json` 等部分文件为只读。要更改这些文件，请[在其他应用中打开](#open-files-in-other-apps)。
* **Linux 机器上的 SSH 会话以及 WSL 会话**：您同样可以编辑大多数文本文件。需要 Claude Desktop v19.28495.1 或更高版本。
* **如果文件窗格为只读**：请让 Claude 编辑该文件。只读的情况包括云端会话、macOS 或 Windows 机器上的 SSH 会话，以及使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)的 SSH 或 WSL 会话。

#### 在文件窗格中保存编辑

默认情况下，您在文件窗格中的编辑会自动保存，因此窗格中不显示 **Save** 按钮。要自行保存编辑，请在窗格的 **⋯** 菜单中取消勾选 **Auto save**。关闭 **Auto save** 后，更改文件后点击 **Save** 来写入您的编辑，或点击 **Cancel** 来撤销编辑。

如果窗格警告文件已在磁盘上更改，请在该警告中选择是用您的编辑覆盖该版本，还是放弃您的编辑。

### 在其他应用中打开文件

右键点击聊天、diff 查看器或文件窗格中的任何文件路径来打开上下文菜单：

* **Attach as context**：将文件添加到您的下一个提示词
* **Open in**：在已安装的编辑器（如 VS Code、Cursor 或 Zed）中打开文件
* **Show in Finder**（macOS）、**Show in Explorer**（Windows）：打开包含文件夹
* **Copy**：一个子菜单，可复制文件的 **Absolute path**、**Relative path** 或 **Filename**

### 切换视图模式

视图模式控制聊天会话记录中显示的详细程度。要切换视图模式，请打开会话标题后的 **⋯** 菜单，选择 **Transcript view**，然后选择一种模式。如果菜单中显示的是 **View options**，请选择它，然后在 **Transcript view** 下选择一种模式。

要循环切换模式，请在 macOS 或 Windows 上按 **Ctrl+O**。只有在 Claude 于您正在查看的会话中产生思考后，Thinking 模式才会出现在菜单中。

| 模式 | 显示内容 |
| - | - |
| **Normal** | 工具调用折叠成摘要，带有完整文本回复 |
| **Thinking** | 工具调用折叠成摘要，加上 Claude 的思考 |
| **Verbose** | Claude 采取的每个工具调用、文件读取和中间步骤，加上 Claude 的思考 |

使用 Thinking 来跟踪 Claude 的推理，工具调用仍然折叠。在调试 Claude 为什么采取特定操作时使用 Verbose。Claude Desktop 1.46388.1 之前的版本也列出了 Summary 模式，仍然设置为 Summary 的会话在您更新后会以 Normal 打开。

### 快捷键

在 macOS 上按 **Cmd+/** 或在 Windows 上按 **Ctrl+/** 来查看 Code 选项卡中可用的所有快捷键。本部分中的表格显示的是 macOS 按键。在 Windows 和 Linux 上，请按如下方式替换这些按键：

* **Cmd+Option**：按 **Alt**
* **Cmd+Ctrl**：按 **Ctrl+Alt**
* **Cmd**：按 **Ctrl**

以 `Ctrl` 开头的快捷键在每个平台上保持不变。

| 快捷键 | 操作 |
| - | - |
| `Cmd` `/` | 显示快捷键 |
| `Cmd` `N` | 新会话 |
| `Cmd` `Option` `1`–`9` | 在[当前布局](#check-which-layout-you-have)的新会话屏幕上，选择一个环境 |
| `Cmd` `Option` `0` | 在当前布局的新会话屏幕上，打开 [**New environment** 对话框](#create-a-saved-environment) |
| `Cmd` `W` | 关闭会话 |
| `Ctrl` `Tab` / `Ctrl` `Shift` `Tab` | 在会话之间切换 |
| `Cmd` `Shift` `]` / `Cmd` `Shift` `[` | 下一个或上一个会话 |
| `Esc` | 停止 Claude 的回复 |
| `Tab` / `Right arrow` | 在空输入框中[接受建议的提示词](#accept-a-suggested-prompt) |
| `Cmd` `Shift` `D` | 切换 diff 窗格 |
| `Cmd` `Shift` `B` | 切换浏览器窗格 |
| `Cmd` `Shift` `S` | 在浏览器中选择元素 |
| `Ctrl` `` ` `` | 切换终端窗格 |
| `Cmd` `\` | 关闭焦点窗格 |
| `Cmd` `Ctrl` `W` | 将焦点会话移出[分屏视图](#work-in-parallel-with-sessions) |
| `Cmd` `;` | 打开侧边聊天 |
| `Ctrl` `O` | 循环视图模式 |
| `Cmd` `Shift` `M` | 打开权限模式菜单 |
| `Cmd` `Shift` `I` | 打开模型菜单 |
| `Cmd` `Shift` `E` | 打开工作量菜单 |
| `1`–`9` | 在打开的菜单中选择项目 |

这些快捷键适用于 Code 选项卡。在 Desktop 中，`Shift+Tab` 不会像在终端的[交互模式](https://code.claude.com/docs/zh-CN/interactive-mode.md#keyboard-shortcuts)中那样循环切换权限模式。

### 检查使用情况

在任一 Code 选项卡布局中，您都可以查看此会话的上下文窗口已使用了多少：

* **当前布局**：点击输入框下方的上下文指示器，可按类别查看占用上下文窗口的内容。如果[会话详细信息面板](#see-session-details)中有 **Context** 卡片，请改为打开该卡片。
* **[早期布局](#check-which-layout-you-have)**：点击模型选择器旁的使用环形图。其弹出窗口会显示您的上下文窗口使用情况。

在任一布局中，在输入框中输入 `/context`，即可在聊天中打印此会话上下文窗口的按类别细分。

点击使用环形图可查看您的套餐使用情况，该使用情况在您所有的 Claude Code 使用入口之间共享。该环形图位于输入框下方，或位于侧边栏底部您的名称旁边。

## 让 Claude 使用您的计算机

Computer use 让 Claude 能够打开您的应用、控制您的屏幕，并像您一样直接在您的计算机上工作。您可以让 Claude 操作没有 CLI 的桌面工具，或自动化只能通过 GUI 完成的任务。对于运行和测试 iOS 应用，Desktop 会打开专用的 [iOS Simulator 窗格](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md)，而不是控制您的屏幕；该窗格无需启用 computer use 即可使用。

> [!NOTE]
>
> Code 标签页中的 computer use 可在 macOS 和 Windows 上使用，适用于 Pro、Max 和 Ultra 套餐。对于 Team 和 Enterprise 套餐，computer use 目前处于公测阶段。Claude Desktop 应用必须处于运行状态。在 macOS 上，computer use 需要 macOS 14 或更高版本。
>
> 在 Team 和 Enterprise 上，您需要 Claude Desktop [v18.33141.0 或更高版本](#check-your-version)，并且必须由 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在 [**Organization settings > Capabilities**](https://claude.ai/admin-settings/capabilities) 中启用 computer use。[部分组织无法启用 computer use](https://support.claude.com/en/articles/18483812-set-up-computer-use-for-team-and-enterprise-plans#h_4a9b58b109)。

在让 Claude 控制您的屏幕之前，请先确认 computer use 已[在设置中启用](#enable-computer-use)。在 macOS 上，您还需要授予辅助功能和屏幕录制权限。

在 macOS 15 或更高版本上，以及在使用 Pro、Max 或 Ultra 套餐的 Windows 上，computer use 还可以在后台运行：Claude 在您已批准的应用中工作，同时您可以继续自己的工作。

> [!WARNING]
>
> 与[沙箱隔离的 Bash 工具](https://code.claude.com/docs/zh-CN/sandboxing.md)不同，computer use 在您的实际桌面上运行，可以访问您批准的任何内容。Claude 会检查每个操作，并标记来自屏幕内容的潜在提示词注入，但信任边界有所不同。有关最佳实践，请参阅 [computer use 安全指南](https://support.claude.com/en/articles/14128542)。

### Computer use 的适用场景

Claude 有多种方式与应用或服务交互，其中 computer use 的适用范围最广，但速度最慢。Claude 会优先尝试最精确的工具：

* 如果您有某个服务的[连接器](#connect-external-tools)，Claude 会使用该连接器。
* 如果任务是 shell 命令，Claude 会使用 Bash。
* 如果任务是浏览器操作，并且 [Browser 窗格](#browse-external-sites)或 [Claude in Chrome](https://code.claude.com/docs/zh-CN/chrome.md) 可用，Claude 会使用其中一个浏览器。
* 如果任务是运行或测试 iOS 应用，Claude 会使用 [iOS Simulator 窗格](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md)，该窗格不使用屏幕控制。
* 如果以上都不适用，Claude 会使用 computer use。

[按应用划分的访问级别](#app-permissions)进一步强化了这一点：浏览器的权限上限为仅查看，终端和 IDE 的上限为仅点击，从而在 computer use 处于活动状态时仍引导 Claude 使用专用工具。屏幕控制仅保留给其他方式无法触及的对象，例如原生应用、硬件控制面板或没有 API 的专有工具。

### 启用 computer use

**1. 更新桌面应用**

请确保您使用的是最新版本的 Claude Desktop。在 macOS 和 Windows 上，请前往 [claude.com/download](https://claude.com/download) 下载或更新；在 Linux 上，请通过您的包管理器更新（[说明](https://code.claude.com/docs/zh-CN/desktop-linux.md)）。然后重启应用。

在 Team 或 Enterprise 上，如果[您的版本](#check-your-version)仍低于 v18.33141.0，请稍后再次检查更新。如果[设备策略](#device-management-policies)关闭了自动更新，请向您的管理员索取 v18.33141.0 或更高版本。

**2. 启用 computer use**

在桌面应用中，打开 **Settings > Capabilities**。在 **Computer use** 下，如果 **Enable computer use** 开关处于关闭状态，请将其打开：

* **Windows**：设置完成
* **macOS**：继续下一步

**3. 授予 macOS 权限**

在 macOS 上，开关生效前需要授予两项系统权限：

* **辅助功能**：让 Claude 能够点击、输入和滚动
* **屏幕录制**：让 Claude 能够看到您屏幕上的内容

点击每项尚未授予的权限旁边的 **Open System Settings** 按钮，然后允许该权限。

如果 **Enable computer use** 开关缺失或显示为灰色，请确认您满足[套餐和平台要求](#let-claude-use-your-computer)，然后更新并重启应用。如果您在 Enterprise 上使用的是自定义角色，请让 Owner 为该角色授予 computer use 的访问权限。

### 应用权限

Claude 首次需要使用某个应用时，您的会话中会出现一个权限提示。点击 **Allow for this session** 或 **Deny**。

该提示还会显示 Claude 对该应用获得的控制级别。这些级别按应用类别固定，无法更改：

| 级别 | Claude 可以执行的操作 | 适用于 |
| :- | :- | :- |
| 仅查看 | 在屏幕截图中查看应用 | 浏览器、交易平台 |
| 仅点击 | 点击和滚动，但不能输入或使用快捷键 | 终端、IDE |
| 完全访问 | 点击、输入、拖动和使用快捷键 | 大多数其他应用 |

影响范围较广的应用（例如终端、Finder 或文件资源管理器，以及系统设置或设置）会在提示中显示额外警告，以便您了解批准它们意味着授予了什么权限。

在设置中，您[启用计算机使用](#enable-computer-use)所在的 **Computer use** 部分包含以下选项：

* **Denied apps**：将应用添加到此处即可直接拒绝，而无需提示。Claude 仍可能通过在已允许应用中的操作间接影响被拒绝的应用，但无法直接与被拒绝的应用交互。
* **Unhide apps when Claude finishes**：当 computer use 未在后台运行时，Claude 会在工作期间隐藏您的其他窗口，以便只与已批准的应用交互。Claude 完成后，隐藏的窗口会恢复显示，除非您关闭此设置。

## 管理会话

每个会话是一个独立的对话，拥有自己的上下文。您可以并行运行多个会话、开启[侧边聊天](#ask-a-side-question-without-derailing-the-session)、让 Claude 查看您的其他会话并向其发送消息，或将工作发送到云端。

### 使用会话并行工作

点击侧边栏中的 **+ New** 或 **New session**，或在 macOS 上按 **Cmd+N**、在 Windows 上按 **Ctrl+N**，即可并行处理多个任务。按 **Ctrl+Tab** 和 **Ctrl+Shift+Tab** 可在会话之间切换。

您还可以在当前会话旁边或在单独的窗口中打开第二个会话：

* **并排显示**：在 macOS 上按住 **Option** 或在 Windows 上按住 **Alt** 并点击侧边栏中的会话，或右键点击该会话并选择 **Open in**，然后选择 **Split view**
* **在单独的窗口中**：在 macOS 上按住 **Cmd** 或在 Windows 上按住 **Ctrl** 并点击会话，或右键点击该会话并选择 **Open in**，然后选择 **New window**

在分屏视图中，您最后打开或点击的窗格具有焦点，另一个窗格会变暗。要更改某个窗格显示的会话，请在该窗格中点击使其获得焦点，然后点击侧边栏中的会话。要将具有焦点的会话移出分屏视图，请在 macOS 上按 **Cmd+Ctrl+W** 或在 Windows 上按 **Ctrl+Alt+W**。

#### 请 Claude 打开另一个会话

在本地会话中，您可以请 Claude 在分屏视图中显示另一个本地或 SSH 会话。例如，输入"Open auth-fix in split view."。需要 Claude Desktop v8.23656.0 或更高版本。

您会先看到一张批准卡片，但从此会话启动的会话，或此会话处于某些[权限模式](#choose-a-permission-mode)时除外：

* **从此会话启动的会话**，例如[建议的任务](#start-a-task-that-claude-suggests)：通常不会出现卡片，除非此会话处于 Plan 模式。
* **其他会话**：当此会话处于 Auto 或 Bypass permissions 模式时，Claude 通常会在不显示卡片的情况下打开该会话。在某些情况下您仍会看到卡片，例如此会话处于 Auto 模式而另一个会话处于 Bypass permissions 模式时。

在您自行打开会话时会恢复的工作，在 Claude 打开该会话时也会恢复，并以该会话的权限模式运行。例如，因退出 Desktop 而中断的轮次。

要阻止本地会话中的 Claude 在屏幕上打开会话，请将以下[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)添加到 `~/.claude/settings.json` 或您组织的[托管设置](#managed-settings)中：

```json theme={null}
{
  "permissions": {
    "deny": ["mcp__ccd_window__open_session_in"]
  }
}
```

如果您的组织设置了 [`allowManagedPermissionRulesOnly`](https://code.claude.com/docs/zh-CN/settings-reference#allowmanagedpermissionrulesonly)，请让管理员将该规则添加到托管设置中。

#### 在独立的 worktree 中运行会话

在作为 Git 仓库的项目中，请在开始会话之前启用 **Worktree**，以便在其专属的 [Git worktree](https://code.claude.com/docs/zh-CN/worktrees.md)（项目的一个隔离副本）中运行该会话。默认情况下，**Worktree** 处于关闭状态，Claude 直接在项目文件夹本身中工作。

在[当前布局](#check-which-layout-you-have)中，请在[提示词输入框下方的一行](#start-a-session)中查找 **Worktree**。在以下情况下，您需要在其他位置进行设置：

* **[提示词输入框位于窗口中间](#start-a-session-from-a-centered-prompt-box)时**：打开 **Runs on** 菜单，并在底部启用 **Worktree**。如果某个已保存的本地或 SSH 环境隐藏了该菜单，请将 **Worktree** 设置为[该环境的默认值](#use-edit-or-remove-a-saved-environment)。
  * **有多个文件夹时**：在 **Runs on** 菜单中选择 **Branch**，选择要隔离的文件夹，然后在其分支列表底部启用 **Worktree**
* **使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)且提示词输入框不在中间时**：如果该行中显示了项目文件夹控件，但没有显示 **Worktree**，请点击项目文件夹控件并启用 **Worktree**
* **作为[已保存的本地或 SSH 环境](#create-a-saved-environment)的默认值**：在创建或编辑环境时设置 **Worktree**
* **[早期布局](#check-which-layout-you-have)**：选中输入框上方分支名称旁边的 **worktree** 复选框

Worktree 默认存储在 `<project-root>/.claude/worktrees/` 中。要改为将其存储在自定义目录中，请更改与您的会话类型对应的设置：

* **本地会话**：在 **Settings > Code** 或 **Settings > Claude Code** 中设置 **Worktree location**
* **SSH 会话**：在 [SSH 连接](https://code.claude.com/docs/zh-CN/desktop-ssh.md#set-the-worktree-folder-on-an-existing-connection)上设置 **Worktree folder**

您还可以在 **Settings > Code** 或 **Settings > Claude Code** 中设置 **Branch prefix**。Desktop 会将其添加到每个 worktree 分支名称的前面，这有助于让 Claude 创建的分支保持条理。

要在新 worktree 中包含被 gitignore 的文件（如 `.env`），请在项目根目录中创建一个 [`.worktreeinclude` 文件](https://code.claude.com/docs/zh-CN/worktrees#copy-gitignored-files-into-worktrees)。有关 worktree 会话从何处读取项目设置、hook 和 skill，请参阅 [worktree 与主检出共享的内容](https://code.claude.com/docs/zh-CN/worktrees.md#what-worktrees-share-with-the-main-checkout)。

> [!NOTE]
>
> 会话隔离需要 [Git](https://git-scm.com/downloads)。大多数 Mac 默认已包含 Git。在终端中运行 `git --version` 进行检查；如果输出了版本号，则说明 Git 已安装。如果遇到 Git 错误，请在 [Cowork](https://claude.com/product/cowork) 中请 Claude 帮助排查您的设置。

#### worktree 会话中 MCP 服务器的启动位置

如果您启用了 **Worktree**，来自 `.mcp.json`、`~/.claude.json` 和插件的 stdio [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)会在主检出中启动。其中部分会话会改为在 worktree 中启动这些服务器，例如在仓库的子文件夹上打开的 SSH 会话。每个服务器的 `CLAUDE_PROJECT_DIR` 变量指向其启动所在的文件夹。

要在 worktree 中运行这些服务器，请使用 [`claude --worktree`](https://code.claude.com/docs/zh-CN/worktrees#start-claude-in-a-worktree) 从终端启动会话。

### 在会话中添加或移除文件夹

您可以在会话启动前或运行期间添加文件夹：

* **本地或 SSH 会话启动前**：在[创建已保存的环境](#create-a-saved-environment)或编辑已保存的环境时，在 **Folders** 下添加文件夹，然后[从该已保存的环境启动会话](#use-edit-or-remove-a-saved-environment)。
* **本地或 [SSH](#ssh-sessions) 会话运行期间**：点击输入框旁边的 **+** 并选择 **Add folder**。Claude 会直接在该文件夹中工作，不使用 [worktree](#run-a-session-in-its-own-worktree)。

要在 Claude Desktop [v18.57950.1 或更高版本](#check-your-version)上从会话中移除已添加的文件夹，请在[会话详情面板](#see-session-details)的 **Environment** 卡片中右键点击其名称，然后选择 **Remove folder**。

如果您无法移除某个文件夹，请按照与您的情况对应的步骤操作：

* **因该文件夹位于另一个已添加的文件夹内而移除失败**：先移除外层文件夹，再移除内层文件夹。
* **其他任何情况，例如[项目文件夹](#start-a-session)或云端会话的仓库**：如果会话的[已保存环境](#use-edit-or-remove-a-saved-environment)在 **Folders** 下列出了该文件夹，请在那里将其移除。然后启动一个不包含该文件夹、也不包含任何含有该文件夹的文件夹的新会话。

Claude 仍然可以访问您已移除或未添加的文件夹，例如通过会话中的父文件夹、[`permissions.additionalDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-additionaldirectories) 设置，或 [Auto 或 Bypass permissions 模式](#choose-a-permission-mode)。

### 存档会话

在存档带有 worktree 的会话之前，请参阅[存档会话时保留未提交的更改](#keep-uncommitted-changes-when-a-session-is-archived)。要存档会话，请将鼠标悬停在侧边栏中的该会话上，打开其菜单，然后选择 **Archive**。该会话会移至您的[已存档会话](#organize-and-find-sessions)。

要让会话在其 Pull Request 合并或关闭时自动存档，请在 **Settings > Code** 或 **Settings > Claude Code** 中打开 **Auto-archive sessions after PR merge or close**。云端会话和仍在运行的会话不会自动存档。

#### 存档会话时保留未提交的更改

会话被存档时，该会话 worktree 中的工作可能会丢失，因此请先保存您想保留的内容：

* **如果您需要被 Git 忽略的文件（例如 `.env`）**：请在会话被存档之前将它们复制到 worktree 之外的文件夹中。它们不算作更改，因此 Desktop 可能会删除该 worktree
* **如果 Desktop 询问未提交的更改**：选择 **Archive anyway** 以丢弃它们，或取消并提交它们
* **如果更改仅为未跟踪的文件**：请在 Claude 于该会话中创建的 Pull Request 合并之前，提交您想保留的文件，因为届时 Desktop 可能会在不询问的情况下删除它们
* **存在未提交更改的其他任何情况**：worktree 及其更改会保留在磁盘上。对于本地会话，Desktop 会在会话被存档或您最后一次打开它（以较晚者为准）约 30 天后将两者一并删除。要保留这些更改，请从您的[已存档会话](#organize-and-find-sessions)中打开该会话并选择 **Unarchive**

### 整理和查找会话

您可以通过侧边栏会话列表中的图标对会话进行分组、排序和查找：

* **当前布局**：将鼠标悬停在会话列表中的标题上以显示 **Group and sort** 图标，然后点击它。
  * 要查找已存档的会话，请选择 **View all**，然后打开 **Archived** 选项卡。如果您没有看到该选项卡，请打开 **Active** 菜单并选择 **Archived**。
* **[早期布局](#check-which-layout-you-have)**：**Filter** 图标无需悬停即会显示。点击它可使用 **Group by** 或 **Sort by** 排列列表。要显示已存档的会话，请选择 **Status**，然后选择 **Archived**。

要重命名会话，请打开该会话并点击标题栏中的会话标题。

### 检查并释放上下文

要检查上下文使用情况，请参阅[检查使用情况](#check-usage)。当上下文填满时，Claude 会自动总结对话并继续工作。您也可以输入 `/compact` 提前触发总结并释放上下文空间。有关压缩工作原理的详细信息，请参阅[上下文窗口](https://code.claude.com/docs/zh-CN/how-claude-code-works.md#the-context-window)。

### 在会话完成时获得通知

当 Code 会话完成任务且您当前未在查看该会话时，桌面应用会发送操作系统通知。对于属于某个[项目](https://code.claude.com/docs/zh-CN/claude-projects.md#see-what-needs-you-in-overview)的会话，您将收到该项目的通知。

### 在不偏离会话的情况下提出侧边问题

侧边聊天让您可以向 Claude 提出有关会话的问题。Claude 在侧边聊天中的回答不会自动添加到主对话中。您可以使用侧边聊天来理解一段代码、检查某个假设或探索某个想法。

在 macOS 上按 **Cmd+;** 或在 Windows 上按 **Ctrl+;** 打开侧边聊天，或在输入框中输入 `/btw`。侧边聊天可以读取主线程中截至该时刻的所有内容。完成后，关闭侧边聊天并返回主会话。

侧边聊天可在本地、SSH、WSL 和云端会话中使用。

### 查看后台任务

任务窗格显示当前会话内正在运行的后台工作：子代理、后台 shell 命令和[动态工作流](https://code.claude.com/docs/zh-CN/workflows.md)。会话中有后台工作后，请[打开 **Background tasks** 窗格](#arrange-your-workspace)。

点击任意条目可在子代理窗格中查看其输出或将其停止。要查看其他会话正在做什么，请使用[侧边栏](#work-in-parallel-with-sessions)，或请 Claude [为您查看](#work-across-sessions)。

### 跨会话工作

Claude 可以列出您的其他 Code 选项卡会话，读取每个会话一直在做的工作，并在它们之间发送消息。用自然语言提问即可："哪个会话涉及了身份验证重构？"、"API 会话得出了什么结论？"或"告诉支付会话 schema 已更改"。

您也可以请 Claude 重命名或存档会话。例如，请它存档 PR 已合并的会话。

通过此使用入口，Claude 只能看到桌面应用自身运行的会话：Code 选项卡中的本地、[SSH](#ssh-sessions) 和 [WSL](https://code.claude.com/docs/zh-CN/desktop-wsl.md) 会话。Claude 看不到云端会话，也看不到您从终端 CLI 或 VS Code 扩展启动的会话，即使它们位于同一项目的 worktree 中也是如此。因此，如果打开了九个终端 worktree 和两个桌面会话，在其中一个桌面会话中回答的 Claude 只会报告另一个桌面会话。Claude 从不会列出您正在提问的那个会话。默认情况下，它可以看到最近活跃的 20 个会话，并跳过已存档的会话，除非您明确要求。[跨会话消息传递](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)则另外让 Claude 可以向[您的其他 Claude Code 会话](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#see-which-sessions-claude-can-reach)发送消息，包括终端会话。

当 Claude 通过此使用入口向另一个会话发送消息时，Claude Code 会在对方会话中将其显示为一张卡片，卡片标有发送会话的标题和返回链接，因此您始终可以知道消息来自何处。如果接收会话正在执行任务，Claude Code 会暂存该消息，Claude 会在当前工作完成后读取它。接收方的 Claude 可以回复，Claude Code 会通过此使用入口将回复传回。Claude 无法向已存档的会话发送消息，并会在消息未送达时告知您。

Claude Code 在跨会话时应用三项安全行为：

* 在 Claude 存档会话之前，您会看到一张批准卡片，但自动模式和 Bypass permissions 模式除外，在这两种模式下 Claude 可以在没有批准卡片的情况下存档会话。如需在存档前被询问，请切换到 Manual。
* Claude Code 会根据接收会话的[入站控制](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#control-inbound-messages)检查来自此使用入口的每条消息，即使接收会话本身未启用[跨会话消息传递](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#availability)。如果您在接收会话中将 [`crossSessionInbound`](https://code.claude.com/docs/zh-CN/settings-reference#crosssessioninbound) 设置为 `refuse`，Claude Code 会丢弃来自此使用入口的消息。Claude Code 会向 Claude 桌面应用报告该拒绝。在 v2.1.234 之前，对于未启用跨会话消息传递的接收会话，Claude Code 会丢弃来自此使用入口的所有消息。
* Claude Code 会引用每条传入消息并注明其来自哪个发送会话，且 Claude 在据此执行操作时仍遵循接收会话自身的权限设置。

### 启动 Claude 建议的任务

当 Claude 注意到您当前工作之外值得修复的问题时，会在聊天中建议该工作。如果您希望完成这项工作，可以选择在单独的会话中运行它，还是在此会话中运行。

在[当前布局](#check-which-layout-you-have)的本地、SSH 和云端会话中，从建议中启动该工作：

* **在单独的会话中运行**：点击 **Start session** 按钮。要更改环境、模型、[worktree](#run-a-session-in-its-own-worktree) 或权限，请先点击 **Options** 按钮。从本地或 SSH 会话启动时，新会话默认使用此会话的环境，并显示在[侧边栏](#work-in-parallel-with-sessions)中此会话的下方。
* **并行运行多个任务**：当 Claude 同时建议多个任务时，点击 **Start all** 按钮，为每个任务分配各自的会话。
* **在此会话中处理**：点击 **Do it here** 按钮，将该工作作为消息发送给 Claude。

在早期布局中，点击 **Suggested task** 卡片上的主按钮（例如 **Send to cloud** 或 **Start with worktree**），即可按按钮标签所示的位置运行该工作。如需其他选项（包括 **Do it here**），请点击该按钮旁边的下拉箭头。

### 在云端运行长时间运行的任务

对于大型重构、测试套件、迁移或其他长时间运行的任务，请在启动会话时，在[环境选择器](#start-a-session)中选择 **Cloud** 下的某个环境。云端会话默认在 Anthropic 管理的基础设施上运行，即使您关闭应用或关闭计算机也会继续运行。您可以随时回来查看进度，或引导 Claude 转向不同的方向。您也可以从 [claude.ai/code](https://claude.ai/code) 或 [Claude 移动应用](https://code.claude.com/docs/zh-CN/mobile.md)监控云端会话。

云端会话还支持多个仓库。选择仓库的位置：

* **当前布局**：选择云端环境后，在输入框下方的一行中选择。
* **[早期布局](#check-which-layout-you-have)**：在输入框上方选择。要添加另一个仓库，请点击所选仓库旁边的 **+**。

有关云端会话工作方式的更多信息，包括如何[让会话使用您计算机上的文件夹](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#use-a-folder-on-your-computer-from-a-cloud-session)，请参阅[在云端使用 Claude Code](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。当一项工作需要许多云端会话时，请使用[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)：Claude 会在一个对话中为您启动并跟踪这些会话。

> [!NOTE]
>
> [SSH 会话](#ssh-sessions)中的任务也可以[在 Desktop 断开连接时继续运行](https://code.claude.com/docs/zh-CN/desktop-ssh.md#leave-a-task-running)，但如果使用 Claude 账户，该任务可能会在登录过期时停止。

### 在另一个使用入口继续

要在其他地方继续会话，请打开会话标题后面或侧边栏中该会话所在行上的 **⋯** 菜单：

* 选择 **Continue in cloud** 可启动一个[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，您的对话会以摘要形式带过去。在您确认之前，对话框会说明您的文件是否也会一并移动，以及云端会话就绪后此会话是否会被存档。通过 [SSH](#ssh-sessions) 或在 [WSL](https://code.claude.com/docs/zh-CN/desktop-wsl.md) 中运行的会话无法以这种方式移动。
* 选择 **Open in**，然后选择已安装的编辑器或文件管理器，即可在该应用中打开该会话的文件夹

### 将聊天移至 Claude Code

要在 **Code** 选项卡中继续 claude.ai 聊天，请将其移至新的[本地会话](#start-a-session)，或使用 `@` 将其添加到本地会话的提示词中。这两个选项正在逐步推出。

* **移动聊天**：在侧边栏的聊天列表中右键点击该聊天，然后选择 **Move to Claude Code**。如果移动成功，会打开一个新会话，并且原始聊天会被存档。要恢复它，请在[会话菜单](#continue-in-another-surface)中选择 **Move back to Chat**。如果您将聊天移回，Code 会话仍会保留。
* **添加聊天**：在本地会话的输入框中输入 `@` 并选择该聊天。原始聊天保持原位。

Claude Code 会在您的计算机上保存该聊天的副本，之后的会话可以读取该副本。该副本可能包含聊天的文件和工具结果。删除聊天不会删除该副本。如果您的组织为聊天设置了[自定义数据保留期限](https://support.claude.com/en/articles/10440198-configure-custom-data-retention-controls-for-enterprise-plans)，该期限不适用于该副本。

要移除该副本，请删除该会话；如果该会话也列在 [claude.ai/code](https://claude.ai/code) 上，也请在那里删除。其他副本可能仍会保留。Anthropic 也会保留该会话的副本：有关其使用方式以及[如何删除](https://code.claude.com/docs/zh-CN/data-usage.md#data-retention)，请参阅[数据使用](https://code.claude.com/docs/zh-CN/data-usage.md)。

### 控制哪些会话显示在您的其他设备上

本地会话在 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 将其连接后，会显示在您的其他设备上。已连接的会话会出现在 [claude.ai/code](https://claude.ai/code) 的会话列表中，以及登录了您 claude.ai 账户的设备上的 Claude 应用中。

本地会话会在您为其打开 Remote Control 时连接，或在启动时自动连接：

* **您为该会话打开它**：使用该会话的 **Remote Control** 开关，或在其输入框中输入 `/remote-control`。
* **在启动时连接**：新会话会根据 [Remote Control 下拉菜单](#choose-what-remote-control-does)自动连接，除非托管设置中的 [`remoteControlAtStartup`](https://code.claude.com/docs/zh-CN/settings-reference#remotecontrolatstartup) 为 `false`。在您保存选择之前，Desktop 会使用您的用户设置或托管设置中的 `remoteControlAtStartup`。

要查看会话是否已连接，请查看其[会话详情面板](#see-session-details)中 **Environment** 卡片内的 **Remote Control** 开关。

#### 选择 Remote Control 的行为

要设置哪些会话会连接以及其他设备是否可以启动会话，请打开 **Settings > Code** 或 **Settings > Claude Code**。

在 **Use Remote Control from your phone and other devices** 下拉菜单中选择一个选项：

| 选项 | 新 Desktop 会话是否连接 | Desktop 是否向其他设备提供您的文件夹以用于[新会话](https://code.claude.com/docs/zh-CN/remote-control.md#start-a-new-session-from-your-phone-or-browser) |
| :- | :- | :- |
| **Off** | 否 | 否 |
| **Only continue existing sessions** | 是 | 否 |
| **Only start new sessions** | 否 | 是 |
| **Continue and start new sessions** | 是 | 是 |

如果您看到的是 **Connect new sessions to Remote Control** 开关，请将其打开或关闭，以设置新会话是否连接。

#### 让会话不出现在您的其他设备上

可以为单个会话、此计算机上的会话或您管理的计算机关闭 Remote Control：

* **单个会话**：关闭其 **Remote Control** 开关。在启动时已自动连接的会话中，输入 `/remote-control` 会保持 Remote Control 打开，并显示 `Remote Control is already on. This session connected automatically when it started.`。点击该行上的 **Turn off** 即可断开连接。
* **此计算机上的新 Desktop 会话**：将 [Remote Control 下拉菜单](#choose-what-remote-control-does)更改为 **Off** 或 **Only start new sessions**，或关闭 **Connect new sessions to Remote Control** 开关。如果 Desktop 询问是否连接新会话，请选择 **Keep off**。完成后，您在 Desktop 中启动的会话不会自动连接，即使 `remoteControlAtStartup` 设置要求连接也是如此。

  如果下拉菜单或开关已显示 **Off** 或 **Only start new sessions**，且您从未更改过这两个控件中的任何一个，则 Desktop 没有已保存的选择。要阻止新会话连接，请在 `~/.claude/settings.json` 中将 `remoteControlAtStartup` 设置为 `false`，这也会阻止终端会话自动连接。如果托管设置将该键设置为 `true`，请按照 **此计算机上的任何会话** 步骤操作。
* **Desktop 向其他设备提供的文件夹**：在 [Remote Control 下拉菜单](#choose-what-remote-control-does)中选择 **Off** 或 **Only continue existing sessions**。
* **此计算机上的任何会话，包括 CLI**：在 `~/.claude/settings.json` 中将 [`disableRemoteControl`](https://code.claude.com/docs/zh-CN/settings-reference#disableremotecontrol) 设置为 `true`，以阻止会话连接。保存该文件时已连接的会话可能会保持连接，直到您为其关闭 Remote Control。
* **您管理的计算机上的 Desktop 会话**：如果您在计算机的[优先级最高的 MDM 策略或托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中将 `remoteControlAtStartup` 设置为 `false`，该计算机上的会话不会自动连接，即使该键在[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中为 `true` 也是如此。请勿为此使用用户级别的 `HKCU` 注册表值。用户仍然可以自行为会话打开 Remote Control；要阻止这种情况，请使用[管理控制台](#admin-console-controls)。需要 Claude Desktop v4.4212.0 或更高版本。

要隐藏已显示在您其他设备上的会话，请在 Desktop 中将其存档。Desktop 也会存档该会话的 Remote Control 副本，使其从这些设备上的默认会话列表中移除。要在那里查看或删除它，请参阅[存档会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#archive-sessions)。

### 来自 Dispatch 的会话

Dispatch 已停用。要从手机发送工作，请参阅[移动端 Claude Code](https://code.claude.com/docs/zh-CN/mobile.md)。要保存您的 Dispatch 记忆和聊天，请参阅 [Dispatch 帮助文章](https://support.claude.com/en/articles/13947068)。

## 扩展 Claude Code

连接外部服务、添加可重用工作流、自定义 Claude 的行为并配置预览服务器。要在一个地方管理连接器、skill 和插件，请点击侧边栏中的 **Customize** 或 **Plugins**。桌面应用中的 [Cowork](https://claude.com/product/cowork) 从此配置获取其 skill、插件和连接器，该配置通过您的 claude.ai 账户同步，而不是从 CLI 的 `~/.claude` 目录获取。

要了解为您的 claude.ai 账户启用的 skill 和插件还会在哪些其他位置加载，请参阅[从 claude.ai 同步的 Skills](https://code.claude.com/docs/zh-CN/skills.md#how-synced-skills-behave) 和[从 claude.ai 同步的插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)。

### 连接外部工具

连接器是具有图形设置流程的 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)。

在会话开始之前或期间，点击提示框旁的 **+**，即可在使用 Claude 账户的本地或 [SSH](#ssh-sessions) 会话中添加连接器。根据菜单显示的条目打开连接器目录：

* **Add connectors**：选择它
* **Connectors**：选择它，然后选择 **Browse connectors**
* **两个条目都没有**：点击侧边栏中的 **Plugins**，该目录会同时列出连接器和插件

> [!NOTE]
>
> 以下情况在其他页面中介绍：
>
> * **WSL 会话中 Connectors 显示为灰色**：请参阅[如果终端或连接器不可用](https://code.claude.com/docs/zh-CN/desktop-wsl.md#check-for-the-terminal-and-connectors)
> * **云端会话**：请参阅[连接器如何接入 Claude Code](https://code.claude.com/docs/zh-CN/mcp.md#how-connectors-reach-claude-code)

连接后，Claude 可以读取您的日历、发送消息、创建 issue 并直接与您的工具交互。您可以询问 Claude 在您的会话中配置了哪些连接器。要管理或断开连接器，请点击侧边栏中的 **Customize** 或 **Plugins**，然后打开 **Connectors** 选项卡。如果看不到 **Connectors** 选项卡，请在 **Your plugins** 部分中查找您的连接器。

对于连接器目录中未列出的集成，请[手动添加 MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md#installing-mcp-servers)。您也可以[创建自定义连接器](https://support.claude.com/en/articles/11175166-getting-started-with-custom-connectors-using-remote-mcp)。

### 使用 skills

[Skills](https://code.claude.com/docs/zh-CN/skills.md)扩展 Claude 可以做的事情。Claude 在相关时自动加载它们，或者你可以直接调用一个：在提示框中输入 `/` 或点击 **+** 按钮并选择 **Slash commands** 来浏览可用的内容。这包括[内置命令](https://code.claude.com/docs/zh-CN/commands.md)、你的[自定义 skills](https://code.claude.com/docs/zh-CN/skills.md#create-your-first-skill)、来自你的代码库的项目 skills 以及来自任何[已安装插件](https://code.claude.com/docs/zh-CN/plugins/install.md)的 skills。选择一个，它会在输入字段中突出显示。在它之后输入你的任务并照常发送。

本地会话从 `~/.claude/skills/` 加载你的个人 skills。[SSH](#ssh-sessions) 会话从远程主机的主目录读取 `~/.claude/skills/`，而不是从你的机器。

本地和云会话也加载为你的 claude.ai 账户启用的 skills；但当你的组织设置了 [`disableSideloadFlags`](https://code.claude.com/docs/zh-CN/settings-reference#disablesideloadflags) 时，本地会话除外。云会话改为加载它们，而不是 `~/.claude/skills/`，如[Cowork 和云会话中的 Skills](https://code.claude.com/docs/zh-CN/skills.md#skills-in-cowork-and-cloud-sessions)所述。

### 安装插件

[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)是可重用的包，为 Claude Code 添加 skills、agents、hooks、MCP servers 和 LSP 配置。你可以从桌面应用安装插件，而无需使用终端。

在本地会话或 [SSH 会话](#ssh-sessions)中，点击提示框旁的 **+**。根据菜单显示的条目打开插件浏览器：

* **Add plugins**：选择它
* **Plugins**：选择它，然后选择 **Browse plugins**。如果没有该选项，请选择 **Manage plugins**。

当 **+** 菜单显示 **Plugins** 时，要启用、禁用或卸载插件，请选择 **Plugins > Manage plugins**。在本地会话中，您也可以点击侧边栏中的 **Customize** 或 **Plugins**。

您可以将插件限定到您的用户账户、特定项目或仅本地。如果您的组织集中管理插件，这些插件在本地会话中的可用方式与在 CLI 中相同，但桌面应用[根据 `disableSideloadFlags` 扣留的插件](https://code.claude.com/docs/zh-CN/settings-reference#disablesideloadflags)除外。

> [!NOTE]
>
> 您在计算机上以用户作用域或本地作用域安装的插件在云端会话中不可用。要在云端会话中使用插件，请参阅[安装插件](https://code.claude.com/docs/zh-CN/plugins/install.md#install-a-plugin)下的**云端会话**选项卡。插件在 WSL 会话中不可用。

有关完整的插件参考，包括创建您自己的插件，请参阅[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)。

### 配置预览服务器

Claude 自动检测你的开发服务器设置并将配置存储在启动会话时选择的文件夹根目录的 `.claude/launch.json` 中。Preview 使用此文件夹作为其工作目录，因此如果你选择了父文件夹，具有自己开发服务器的子文件夹将不会自动检测。要使用子文件夹的服务器，要么直接在该文件夹中启动会话，要么手动添加配置。

要自定义服务器的启动方式，例如使用 `yarn dev` 而不是 `npm run dev`，或更改端口，请编辑 `.claude/launch.json`。该文件支持带注释的 JSON。

```json theme={null}
{
  "version": "0.0.1",
  "configurations": [
    {
      "name": "my-app",
      "runtimeExecutable": "npm",
      "runtimeArgs": ["run", "dev"],
      "port": 3000
    }
  ]
}
```

你可以定义多个配置来从同一项目运行不同的服务器，例如前端和 API。请参阅下面的[示例](#examples)。

#### 自动验证更改

启用 `autoVerify` 时，Claude 在编辑文件后自动验证代码更改。它拍摄屏幕截图、检查错误并在完成响应之前确认更改有效。

自动验证默认开启。可通过在 `.claude/launch.json` 中添加 `"autoVerify": false` 来按项目禁用它，或在 Browser 窗格的 **⋯** 菜单中关闭 **Auto-verify changes**。如果该选项不在其中，请在该菜单中打开 **More settings**。

```json theme={null}
{
  "version": "0.0.1",
  "autoVerify": false,
  "configurations": [
    {
      "name": "my-app",
      "runtimeExecutable": "npm",
      "runtimeArgs": ["run", "dev"],
      "port": 3000
    }
  ]
}
```

禁用时，预览工具仍然可用，您可以随时要求 Claude 进行验证。

#### 配置字段

`configurations` 数组中的每个条目接受以下字段：

| 字段 | 类型 | 描述 |
| - | - | - |
| `name` | string | 此服务器的唯一标识符 |
| `runtimeExecutable` | string | 要运行的命令，例如 `npm`、`yarn` 或 `node` |
| `runtimeArgs` | string\[] | 传递给 `runtimeExecutable` 的参数，例如 `["run", "dev"]` |
| `port` | number | 你的服务器监听的端口。默认为 3000 |
| `cwd` | string | 相对于你的项目根目录的工作目录。默认为项目根目录。使用 `${workspaceFolder}` 显式引用项目根目录 |
| `env` | object | 其他环境变量作为键值对，例如 `{ "NODE_ENV": "development" }`。不要在这里放置秘密，因为此文件会被提交到您的仓库。有关秘密，请参阅[为开发服务器设置环境变量](#set-environment-variables-for-dev-servers)。 |
| `autoPort` | boolean | 如何处理端口冲突。请参阅[端口冲突](#port-conflicts) |
| `program` | string | 用 `node` 运行的脚本。请参阅[何时使用 `program` vs `runtimeExecutable`](#when-to-use-program-vs-runtimeexecutable) |
| `args` | string\[] | 传递给 `program` 的参数。仅在设置 `program` 时使用 |
| `url` | string | preview 打开的地址，而不是 `http://localhost:<port>`。请参阅[在特定 URL 打开 preview](#open-the-preview-at-a-specific-url) |

##### 何时使用 `program` vs `runtimeExecutable`

使用 `runtimeExecutable` 和 `runtimeArgs` 通过包管理器启动开发服务器。例如，`"runtimeExecutable": "npm"` 和 `"runtimeArgs": ["run", "dev"]` 运行 `npm run dev`。

当你有一个想用 `node` 直接运行的独立脚本时，使用 `program`。例如，`"program": "server.js"` 运行 `node server.js`。使用 `args` 传递其他标志。

##### 在特定 URL 打开 preview

默认情况下，preview 打开 `http://localhost:<port>`。当你的服务器需要不同的地址时，设置 `url`。常见情况是需要本地 HTTPS 的服务器、使用 `*.localhost` 子域的应用以及通过重定向登录你的应用。

```json theme={null}
{
  "version": "0.0.1",
  "configurations": [
    {
      "name": "my-app",
      "runtimeExecutable": "npm",
      "runtimeArgs": ["run", "dev"],
      "port": 8443,
      "url": "https://localhost:8443"
    }
  ]
}
```

Localhost 地址直接打开，完全像默认端口地址一样。这包括 `localhost`、任何 `*.localhost` 子域、`127.0.0.1` 和 `::1`。出于安全考虑，localhost `url` 必须仅是你的服务器的源 — 没有路径或查询，端口必须与条目的端口匹配。要显示特定页面，在 preview 打开后要求 Claude 导航到那里。带有路径、查询或不匹配端口的 localhost `url` 被报告为配置错误，该错误命名 url 并显示修复。

任何其他地址都需要经过与 Claude 在 preview 中打开新网站时相同的[网站批准](#browse-external-sites)。外部地址可以包含路径。限制 preview 中外部网站的组织策略仍然适用。

要预览你已经自己运行的服务器，设置 `url` 而不设置命令。Claude 将 preview 附加到你的运行服务器，而不是启动一个：

```json theme={null}
{
  "version": "0.0.1",
  "configurations": [
    {
      "name": "my-app",
      "url": "https://app.localhost:3000"
    }
  ]
}
```

`url` 必须是 `http` 或 `https`，且不能包含用户名或密码。

#### 端口冲突

`autoPort` 字段控制当你的首选端口已在使用时会发生什么：

* **`true`**：Claude 自动查找并使用空闲端口。适合大多数开发服务器。
* **`false`**：Claude 失败并出现错误。当你的服务器必须使用特定端口时使用此选项，例如 OAuth 回调或 CORS 允许列表。
* **未设置（默认）**：您的服务器会获得下一个空闲端口，与 `true` 相同，但下面这一种情况除外。在 Claude Desktop v2.37337.0 之前，Claude 会改为询问服务器是否需要该确切端口，然后将您的回答保存在 `launch.json` 中。

如果您的首选端口已被占用且未设置 `autoPort`，当以下条件全部成立时，您的服务器将保持停止状态：

* 您通过 `npm`、`yarn`、`pnpm` 或 `bun` 脚本启动服务器。
* 您的首选端口在该脚本中是硬编码的，或者 Claude 无法检查该脚本。
* 您没有在 `runtimeArgs` 中传递端口。

在这种情况下，请释放该端口、删除硬编码的值，或更改 `port` 以与脚本保持一致。改为设置 `"autoPort": true` 仅对读取 `PORT` 的脚本有效。

请让您的服务器从 `PORT` 环境变量读取其端口，该变量包含所分配的端口。当 Claude 将您的服务器移到其他端口时，它还会相应地重写 `runtimeArgs` 中的 `--port` 或 `-p` 值。

#### 示例

这些配置显示了不同项目类型的常见设置：

> [tab] Next.js
>
> 此配置使用 Yarn 在端口 3000 上运行 Next.js 应用：
>
> ```json theme={null}
> {
>   "version": "0.0.1",
>   "configurations": [
>     {
>       "name": "web",
>       "runtimeExecutable": "yarn",
>       "runtimeArgs": ["dev"],
>       "port": 3000
>     }
>   ]
> }
> ```

> [tab] 多个服务器
>
> 对于具有前端和 API 服务器的 monorepo，定义多个配置。前端使用 `autoPort: true`，因此如果 3000 被占用，它会选择空闲端口，而 API 服务器需要端口 8080：
>
> ```json theme={null}
> {
>   "version": "0.0.1",
>   "configurations": [
>     {
>       "name": "frontend",
>       "runtimeExecutable": "npm",
>       "runtimeArgs": ["run", "dev"],
>       "cwd": "apps/web",
>       "port": 3000,
>       "autoPort": true
>     },
>     {
>       "name": "api",
>       "runtimeExecutable": "npm",
>       "runtimeArgs": ["run", "start"],
>       "cwd": "server",
>       "port": 8080,
>       "env": { "NODE_ENV": "development" },
>       "autoPort": false
>     }
>   ]
> }
> ```

> [tab] Node.js 脚本
>
> 要直接运行 Node.js 脚本而不是使用包管理器命令，使用 `program` 字段：
>
> ```json theme={null}
> {
>   "version": "0.0.1",
>   "configurations": [
>     {
>       "name": "server",
>       "program": "server.js",
>       "args": ["--verbose"],
>       "port": 4000
>     }
>   ]
> }
> ```

## 环境配置

您在[启动会话](#start-a-session)时选择的环境决定了 Claude 在何处执行以及您如何连接：

* **Local**：在您的计算机上运行，可直接访问您的文件
* **Cloud**：默认在 Anthropic 托管的基础设施上运行。即使您关闭应用，会话也会继续。
* **SSH**：在您通过 SSH 连接的远程计算机上运行，例如您自己的服务器、云虚拟机或开发容器。正在运行的任务可以[在 Desktop 断开连接时继续运行](https://code.claude.com/docs/zh-CN/desktop-ssh.md#leave-a-task-running)，但使用 Claude 账户时，任务可能会在其登录过期时停止。
* **WSL**（Windows）：在您计算机上的 [WSL 2 发行版](https://code.claude.com/docs/zh-CN/desktop-wsl.md)内运行，使用该发行版的 Linux 工具链和原生路径

### 创建已保存的环境

已保存的环境是[环境选择器](#start-a-session)中的一个条目，记录 Claude 的运行位置，以便您之后在该位置启动会话。本地或 SSH 环境还会保存 Claude 工作所用的文件夹。已保存的本地和 SSH 环境属于[当前布局](#check-which-layout-you-have)，因此如果您看不到它们，请检查您使用的是哪种布局以及如何获取当前布局。

如果输入框位于窗口中间，且您尚未启动任何会话，请先在任意文件夹中启动一个会话，以便显示 **Environments** 子菜单。

**1. 打开 New environment 对话框**

使用输入框周围的控件打开对话框：

* **输入框位于窗口中间时**，使用输入框下方的控件：
  1. 打开第一个控件文件夹菜单。
  2. 对于本地或 SSH 环境，如果您看到 **Open a folder**，请选择它并选择您的项目文件夹。然后再次打开文件夹菜单。
  3. 在 **Environments** 子菜单中，选择 **New environment** 选项。
* **输入框位于其他任何位置时**：打开环境选择器，然后选择其菜单底部的 **New environment**

**2. 选择 Claude 的运行位置**

在对话框的 **Runs on** 下拉列表中，选择 **Your computer**、**SSH** 或 [**Cloud**](#cloud-sessions)。如果您看到选项卡，请选择 **Local**、**SSH** 或 **Cloud**。

对于 SSH，选择一个[连接](#ssh-sessions)以及远程机器上的一个文件夹。

**3. 保存环境**

选择 **Create environment** 或 **Add environment**。

#### Desktop 为您创建的环境

如果环境选择器中列出了并非由您创建的本地或 SSH 环境，则它们是 Desktop 为您创建的。当您首次在[当前布局](#check-which-layout-you-have)中打开 Code 选项卡时，Desktop 会创建最多八个环境。这些环境来自您在过去一个月中最常使用的本地和 SSH 文件夹。您可以[编辑或删除它们](#use-edit-or-remove-a-saved-environment)。

#### 使用、编辑或移除已保存的环境

已保存的环境列在[环境选择器](#start-a-session)中。如果输入框位于窗口中间，请打开输入框下方的第一个控件文件夹菜单，然后打开 **Environments** 子菜单。

找到该环境的条目，然后使用、编辑或移除它：

* **启动会话**：选择该条目。
* **编辑或删除**：将鼠标悬停在条目上并点击齿轮图标。要删除本地或 SSH 环境，请在 **Edit environment** 中点击 **Delete environment**。
* **归档云端环境**：请参阅[归档环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#archive-an-environment)。

### 本地会话中的环境变量

要为本地会话设置环境变量，请[将其添加到已保存的本地环境](#set-environment-variables-for-local-sessions)，然后从该环境启动新会话。

`PATH` 和 `CLAUDE_CONFIG_DIR` 等变量有各自的说明：

| 变量 | 应改为执行的操作 |
| :- | :- |
| `PATH`，即系统搜索 `npm` 等程序的文件夹 | 请参阅[会话找不到已安装的工具](#session-not-finding-installed-tools)。在 Windows 上，Desktop 不读取 PowerShell 配置文件，因此请在用户或系统环境变量中设置 `PATH`，然后退出并重新打开 Desktop。 |
| 来自 [`claude_desktop_config.json`](#mcp-servers-from-the-claude-desktop-chat-app) 的 MCP 服务器所用的变量 | 退出 Desktop，在该服务器的 `env` 块中设置它，然后重新打开 Desktop |
| [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars#variables) 或 [`CLAUDE_CODE_TMPDIR`](https://code.claude.com/docs/zh-CN/env-vars#variables) | 在[为开发服务器设置变量的位置之一](#set-environment-variables-for-dev-servers)中设置它，然后退出并重新打开 Desktop |
| `API_TIMEOUT_MS`、`ANTHROPIC_BASE_URL` 或 Desktop 自行设置的其他变量 | 请参阅 [Desktop 自行设置的环境变量](#environment-variables-desktop-sets-itself) |

在 macOS 或 Linux 上，如果您使用 `export` 设置的变量在 Claude 运行的命令中缺失或值不正确，请参阅[导出的变量在 Claude 运行的命令中缺失或不正确](#exported-variable-missing-or-wrong-in-commands-claude-runs)。

#### 为本地会话设置环境变量

要为本地会话提供您自己的环境变量，请将它们添加到已保存的本地环境中，并从该环境启动会话。对于 [Desktop 自行设置的](#environment-variables-desktop-sets-itself)变量（例如 `API_TIMEOUT_MS`），Desktop 的值可能会替换您的值。

> [!NOTE]
>
> 如果新会话在输入框上方而不是下方显示环境，则说明您使用的是[早期布局](#check-which-layout-you-have)，该布局没有已保存的本地环境。请改用[本地环境编辑器](#use-the-local-environment-editor)。

**1. 打开本地环境的表单**

* **创建已保存的本地环境**：选择 [**New environment**](#create-a-saved-environment)，然后选择 **Your computer** 或 **Local**
* **修改已有的环境**：在[环境选择器](#start-a-session)中找到它。如果输入框位于窗口中间，请打开输入框下方的第一个控件文件夹菜单，然后打开 **Environments** 子菜单。将鼠标悬停在该环境上，点击齿轮图标以打开 [**Edit environment**](#use-edit-or-remove-a-saved-environment)

**2. 输入变量**

选择 **Environment variables**，每行输入一个 `KEY=value`。如果您看到 **Done**，请选择它。

**3. 保存环境**

选择 **Create environment** 或 **Save**。

只有从该环境启动的会话才会获得这些变量。

要为每个本地会话设置变量，请将其添加到 `~/.claude/settings.json` 文件中的 [`env` 键](https://code.claude.com/docs/zh-CN/env-vars#set-variables-in-settings-files)。如果该变量已存在于 Desktop 启动会话时所用的环境中，Claude Code 会[忽略该值](https://code.claude.com/docs/zh-CN/settings-reference.md#how-env-values-interact-with-your-shell)。有关支持的变量的完整列表，请参阅[环境变量](https://code.claude.com/docs/zh-CN/env-vars.md)。

#### 为开发服务器设置环境变量

要在不将密钥提交到 [`launch.json`](#configure-preview-servers) 的情况下为开发服务器提供密钥，请在以下位置之一进行设置，然后重启 Desktop：

* **macOS 和 Linux**：在您的 shell 配置文件中导出它
* **Windows**：将其添加到您的用户或系统环境变量中
* **任何平台**：如果您能打开[本地环境编辑器](#use-the-local-environment-editor)，请将其保存在其中

开发服务器不会获得您添加到[已保存的环境](#create-a-saved-environment)或 `~/.claude/settings.json` 中的变量。

#### 使用本地环境编辑器

要打开本地环境编辑器，请点击代表您自己计算机的条目上的齿轮图标，而不是已保存环境上的齿轮图标：

* **输入框下方的选择器**：将鼠标悬停在代表您计算机的条目上，即 **Local** 下的第一个条目。如果出现齿轮图标，请点击它。如果没有出现，则表示编辑器不可用，请通过其他方式为[本地会话](#set-environment-variables-for-local-sessions)或[开发服务器](#set-environment-variables-for-dev-servers)设置变量。
* **输入框上方的选择器**：将鼠标悬停在 **Local** 上并点击齿轮图标

每行输入一个 `KEY=value` 对，然后点击 **Save changes** 按钮。您在此处保存的变量会以加密方式存储在您的机器上。本地会话会获得这些变量，但 [Desktop 自行设置的值](#environment-variables-desktop-sets-itself)可能会替换您的值。重启 Desktop 即可将您的变量提供给开发服务器。

#### Claude 运行的命令中缺少导出的变量或变量值错误

如果 Claude 在 macOS 或 Linux 上运行的命令没有获得您在 `~/.zshrc` 或 `~/.bashrc` 中使用 `export` 设置的变量，或者获得了错误的值，请按顺序尝试以下操作：

**1. 启动新会话**

让 Claude 再次运行该命令。

**2. 退出并重新打开 Desktop**

然后启动新会话。

**3. 检查已保存的变量**

如果命令获得了错误的值，请检查您是否也在[已保存的环境](#use-edit-or-remove-a-saved-environment)或[本地环境编辑器](#use-the-local-environment-editor)中设置了该变量。如果是，请在那里修改该值并启动新会话。

**4. 使用已保存的环境**

将该变量添加到[已保存的本地环境](#set-environment-variables-for-local-sessions)，然后从该环境启动新会话。对于 `PATH`、`CLAUDE_CONFIG_DIR` 或 `API_TIMEOUT_MS` 等变量，请改为按照[其各自的说明](#environment-variables-in-local-sessions)操作。

在 v2.1.304 之前，Claude Code 不会将导出的变量传递给命令，因此请[检查会话运行的版本](#claude-code-version-in-the-code-tab)。

#### Desktop 自行设置的环境变量

如果您设置了 `API_TIMEOUT_MS` 或 `ANTHROPIC_BASE_URL`，但本地会话中没有任何变化，这是因为 Desktop 会自行设置这些[变量](https://code.claude.com/docs/zh-CN/env-vars.md#variables)以及其他一些变量。在本地会话中，对于您在设置文件中为这两个变量中任一个设置的值，Claude Code 也会[忽略该值](https://code.claude.com/docs/zh-CN/settings-reference.md#how-env-values-interact-with-your-shell)。

* `API_TIMEOUT_MS`：本地会话获得的值为 `900000`，即 15 分钟。如需更长的超时时间，请[安装 Claude Code CLI](https://code.claude.com/docs/zh-CN/quickstart.md)，[在您的 shell 中设置该变量](https://code.claude.com/docs/zh-CN/env-vars.md#set-variables-in-your-shell)，然后在终端中运行 `claude`。
* `ANTHROPIC_BASE_URL`：当您使用 Claude 账户登录时，本地会话获得的是 Anthropic 的 API 主机。要使用网关，请改为设置 Desktop 的[第三方推理配置](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md#desktop-app)。
* `OTEL_RESOURCE_ATTRIBUTES` 和 `OTEL_SERVICE_NAME`：请参阅[在 Desktop 本地会话中设置自定义属性](https://code.claude.com/docs/zh-CN/monitoring-usage.md#set-custom-attributes-in-desktop-local-sessions)

#### 关闭扩展思考

[扩展思考](https://code.claude.com/docs/zh-CN/model-config.md#extended-thinking)默认启用，它可以提升复杂推理任务的表现，但会消耗额外的 token。要关闭它，请在[已保存的本地环境](#set-environment-variables-for-local-sessions)或[本地环境编辑器](#use-the-local-environment-editor)中将 `MAX_THINKING_TOKENS` 设置为 `0`。随后，对于[允许关闭思考的模型](https://code.claude.com/docs/zh-CN/model-config.md#where-you-cant-turn-thinking-off)，思考功能会在 Anthropic API 上关闭。

在 Opus 5 上，还需要在启动会话之前选择 `high` 或更低的 effort。在[当前布局](#check-which-layout-you-have)中，打开模型选择器并在 **Effort** 下选择一个级别。如果您以更高的级别启动了会话，请以 `high` 或更低的级别启动一个新会话。

#### 固定思考预算

在支持[自适应推理](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)的模型上，Claude Code 会忽略正值 `MAX_THINKING_TOKENS` 中的具体数值，因为自适应推理会改为控制思考深度。在 Opus 4.6 和 Sonnet 4.6 上，将 `CLAUDE_CODE_DISABLE_ADAPTIVE_THINKING` 设置为 `1` 可使用固定的思考预算；Fable 模型、Sonnet 5 及更高版本、Haiku 5.5 以及 Opus 4.7 及更高版本始终使用自适应推理，没有固定预算模式。

### 受管设备上的本地会话

如果代表您计算机的条目在环境选择器中显示为灰色，并带有工具提示 **Disabled by your organization**，则表示您的管理员已[关闭本地会话](#managed-settings)。在 Windows 上，[WSL](https://code.claude.com/docs/zh-CN/desktop-wsl.md) 条目也会以同样的方式显示为灰色，其在受管设备上的可用性[另行管控](https://code.claude.com/docs/zh-CN/admin-setup.md#wsl-sessions-in-claude-code-desktop)。

如果已配置 SSH 连接，新会话默认使用第一个 SSH 连接。如果您尝试继续现有的本地会话，Desktop 会显示一条消息，说明此设备上无法使用本地会话。当您选择[已保存的本地环境](#create-a-saved-environment)时，会显示此错误：`Couldn’t switch environments: the Local environment isn’t available anymore.` 请改为选择 [SSH](#ssh-sessions) 或[云端](#cloud-sessions)环境，或联系您的 IT 团队。

### 云端会话

即使您关闭应用，云端会话也会在后台继续运行。用量计入您的[订阅套餐限额](https://code.claude.com/docs/zh-CN/costs.md)，不单独收取计算费用。

要添加、编辑或[归档](https://code.claude.com/docs/zh-CN/cloud-environments.md#archive-an-environment)云端环境，请打开[环境选择器](#use-edit-or-remove-a-saved-environment)：

* **添加环境**：打开 [**New environment** 对话框](#create-a-saved-environment)，如果对话框询问环境的运行位置，则选择 **Cloud**
* **编辑或归档您自己的某个环境**：将鼠标悬停在该环境上，然后点击齿轮图标

有关配置网络访问和环境变量的详细信息，请参阅[配置云端环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)。

### SSH 会话

SSH 会话让您可以在远程计算机上运行 Claude Code，同时使用桌面应用作为界面。这对于处理位于云虚拟机、开发容器或具有特定硬件或依赖的服务器上的代码库非常有用。

以下页面介绍 SSH 会话：

* [SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh.md)：检查远程计算机的要求、进行连接，以及让任务保持运行
* [SSH 会话故障排除](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md)：查找您在 Desktop 中看到的消息
* [为您的组织管理 SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md)：限制主机、为团队提供连接，以及查看 Desktop 在远程计算机上放置的内容

## 企业配置

Team 或 Enterprise 套餐上的组织可以通过管理员控制台控制、托管设置文件和设备管理策略来管理桌面应用行为。

### 管理员控制台控制

这些设置通过[管理员设置控制台](https://claude.ai/admin-settings/claude-code)配置：

* **Desktop**：控制您的组织中的用户是否可以在桌面应用中访问 Claude Code
* **Cloud sessions**：为您的组织启用或禁用[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)
* **Remote Control**：为您的组织启用或禁用 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md)

在启用了 HIPAA 的 Enterprise 组织中，**Desktop** 开关默认关闭，[Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 可以将其打开。应用 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)可能会关闭 **Desktop** 开关。如果该开关处于关闭状态，请让 Owner 将其打开。

在启用了 HIPAA 的 Enterprise 组织中，**Cloud sessions** 和 **Remote Control** 也默认关闭。应用 HIPAA 配置后，一旦组织采用了[统一 HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md#cloud-sessions-and-remote-control-under-the-hipaa-configuration)，Owner 即可将它们打开。

> [!NOTE]
>
> Cowork 的 OpenTelemetry 表单位于管理员控制台的[数据和隐私设置](https://claude.ai/admin-settings/data-privacy-controls)中的 **Monitoring** 下，仅适用于 Cowork 会话。在此机器上的 Cowork 会话中，桌面应用将该收集器作为 `OTEL_*` 环境变量传递给 Claude Code，因此该表单生效，尽管该会话中的 Claude Code [从不获取管理员控制台设置](#managed-settings)。
>
> 要从 Code 选项卡会话导出遥测，请在 Claude Code 托管设置的 `env` 块中设置 `CLAUDE_CODE_ENABLE_TELEMETRY` 和 `OTEL_*` 变量，如[监控的管理员配置](https://code.claude.com/docs/zh-CN/monitoring-usage.md#administrator-configuration)中所示。本地、云端和 SSH 会话各自[从不同来源读取托管设置](#managed-settings)。有关云端会话可以到达的主机，请参阅[网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)。有关 Code 选项卡会话报告的 `service.name`，请参阅[服务信息](https://code.claude.com/docs/zh-CN/monitoring-usage.md#service-information)。
>
> 要了解 SSH 会话在哪台远程机器上运行，请参阅[将遥测归因于 Desktop SSH 会话](https://code.claude.com/docs/zh-CN/monitoring-usage.md#attribute-telemetry-to-desktop-ssh-sessions)。

### 托管设置

托管设置覆盖项目和用户设置，并应用于 Desktop 中的 Claude Code 会话。您可以在您的组织的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)文件中设置这些键，或通过管理员控制台远程推送它们，除非某个键所在的行另有说明。

| 键 | 描述 |
| - | - |
| `permissions.disableBypassPermissionsMode` | 设置为 `"disable"` 以防止用户启用 Bypass permissions 模式。 |
| `disableAutoMode` | 设置为 `"disable"` 以使 [Auto](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode) 模式在模式选择器中不可用。也在 `permissions` 下接受。 |
| `autoMode` | 自定义自动模式分类器在您的组织中信任和阻止的内容。请参阅[配置自动模式](https://code.claude.com/docs/zh-CN/auto-mode-config.md)。 |
| `model` | 设置[新本地会话的起始模型 ID](#set-the-model-that-new-sessions-start-on) |
| `browserExternalPageTools` | 设置为 `"disabled"` 以防止 Claude 使用工具在[浏览器窗格](#browse-external-sites)中读取或作用于外部页面。用户仍然可以自己访问外部网站，Code 选项卡中的本地开发服务器预览不受影响。在 [Cowork 和聊天](#external-browsing-settings-also-apply-to-cowork-and-chat)中，Claude 无法在内置浏览器中的页面上使用其工具，包括 localhost 页面。 |
| `disableMobileSimulatorTools` | 设置为 `true` 以阻止 Claude 在 [iOS Simulator 窗格](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md#turn-off-simulator-access)中控制和捕获设备的工具。该窗格仍可用于用户自己的点击；仅删除 Claude 的访问权限。该值必须是 JSON 布尔值 `true`；字符串 `"true"` 被忽略。 |
| `allowMobileSimulatorToolsOutsideSandbox` | 设置为 JSON 布尔值 `true`，以便在您于托管设置中要求使用沙箱的位置保持 Claude 的 iOS Simulator 工具处于启用状态。[在您要求使用沙箱的所有位置设置它](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md#keep-simulator-tools-on-with-a-required-sandbox)。需要 Claude Desktop v5.1231.0 或更高版本。 |
| `disableBrowserExternalNavigation` | 设置为 `true` 以在[浏览器窗格](#browse-external-sites)中为用户和 Claude 阻止外部网站。Code 选项卡的 localhost 预览仍会加载。在 [Cowork 和聊天](#external-browsing-settings-also-apply-to-cowork-and-chat)中，它会关闭内置浏览器。用户在 Desktop 的 SSH 和 WSL 会话中打开的 HTML 文件[不运行脚本](#turn-off-scripts-in-ssh-and-wsl-previews-for-your-organization)。对于文件窗格，这需要 Claude Desktop v7.37095.0 或更高版本。该值必须是 JSON 布尔值 `true`；字符串 `"true"` 被忽略。 |
| `disableRemotePreviewScripts` | 设置为 `true` 以[关闭用户在 Desktop 的 SSH 和 WSL 会话中打开的 HTML 文件中的脚本](#turn-off-scripts-in-ssh-and-wsl-previews-for-your-organization)，而不关闭外部浏览。Desktop 不会从远程机器或 WSL 发行版中读取它。该值必须是 JSON 布尔值 `true`；字符串 `"true"` 被忽略。对于浏览器窗格，需要 Claude Desktop v5.1231.0 或更高版本；对于文件窗格，需要 v7.37095.0 或更高版本。 |
| `sshConfigs` | 预配置[SSH 连接](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#pre-configure-ssh-connections-for-your-team)，在环境选择器中显示。用户无法删除托管连接，也无法编辑除其自己的 **Worktree folder** 之外的任何内容。 |
| `sshHostCommands` | 为用户提供[主机来自命令的 SSH 连接](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#distribute-commands-to-your-team)，与用户自己的连接并存。Desktop 从计算机上的托管设置文件或 MDM 策略中读取它，并在[服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中忽略它。需要 macOS 或 Linux 上的 Claude Desktop v3.6556.0 或更高版本，或 Windows 上的 v4.16336.0 或更高版本，并使用 Claude 帐户登录。在 Windows 上，Desktop 还必须[通过 OpenSSH 客户端连接](https://code.claude.com/docs/zh-CN/desktop-ssh.md#use-your-ssh-configuration)。 |
| `sshHostAllowlist` | 将 [SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#restrict-which-ssh-hosts-users-can-connect-to)限制为只能连接到已解析主机名与这些模式之一匹配的主机。仅从托管设置中读取。使用服务器管理的设置时，请[在两处设置相同的列表](#which-ssh-host-allowlists-apply)。 |
| `disableDesktopLocalSessions` | 设置为 `true` 以关闭[在设备上运行的 Code 会话](#local-sessions-on-managed-devices)，仅保留到其他主机的 SSH 会话和云端会话可用。请使用 JSON 布尔值 `true`。仅从托管设置中读取。需要 Claude Desktop v1.37937.0 或更高版本。使用服务器管理的设置时，请[在两处都设置它](#keys-that-apply-from-server-managed-settings-and-managed-settings-on-a-computer)。 |
| `disableSshSavedPasswords` | 设置为 JSON 布尔值 `true` 以阻止 Desktop 提供记住 SSH 密码的选项，并阻止其在连接时使用已保存的密码。启用此设置不会删除这些密码。仅从托管设置中读取。需要 Claude Desktop v1.49585.0 或更高版本。使用服务器管理的设置时，请[在两处都设置它](#keys-that-apply-from-server-managed-settings-and-managed-settings-on-a-computer)。 |
| `desktopMcpServersListScope` | 选择您托管的 `allowedMcpServers` 和 `deniedMcpServers` 列表在何处应用于[用户添加到桌面应用的 MCP 服务器](https://code.claude.com/docs/zh-CN/managed-mcp.md#local-servers-in-claude-desktop)。需要 Claude Desktop v6.28899.2 或更高版本。 |
| `managedMcpServers` | 将 MCP 服务器推送给 [3P 上的 Claude Desktop](https://claude.com/docs/third-party/claude-desktop/overview) 的所有用户。在每个条目中，设置 `"http"`、`"sse"` 或 `"stdio"` 的传输、连接详细信息，以及可选的 `toolPolicy` 映射，用于限制该服务器的工具。通过 Desktop 的[设备管理策略](#device-management-policies)或 Claude apps gateway 策略的 [`desktop` 块](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#claude-desktop-overlay)提供此键。通过网关提供时，请在网关服务器上运行 Claude Code v2.1.232 或更高版本。Claude Code 的[同名设置](https://code.claude.com/docs/zh-CN/managed-mcp.md#provide-servers-through-managed-settings)采用不同的字段。 |

如果您在计算机的[最高优先级 MDM 策略或托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中使用以下四个键之一关闭某项功能，该功能将在该计算机上保持关闭：

* **`browserExternalPageTools`、`disableMobileSimulatorTools`、`disableBrowserExternalNavigation`**：需要 Claude Desktop v4.4212.0 或更高版本
* **`disableRemotePreviewScripts`**：对于浏览器窗格，需要 Claude Desktop v5.1231.0 或更高版本

即使您的[服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)未设置该键或允许该功能，它也会保持关闭。请勿为此使用用户级 `HKCU` 注册表值。要重新打开该功能，请在您设置该值的所有位置将其删除。

在 Desktop 的本地、SSH、WSL 和 Cowork 会话中，您无法使用托管设置中的 `env` 键来选择提供商或会话的模型，也无法用它来设置 `CLAUDE_CODE_DISABLE_FEATURE_FLAGS`。

哪些托管设置到达 Desktop 会话取决于该会话运行的位置。模型限制（如 [`availableModels`](https://code.claude.com/docs/zh-CN/model-config#restrict-model-selection)）在 Desktop 的 Claude Code 会话中的执行方式与在终端 CLI 中相同；请参阅[使用入口覆盖范围](https://code.claude.com/docs/zh-CN/model-config.md#surface-coverage)。

* **此机器上的本地会话**：部署到磁盘的托管设置文件适用。当会话使用[符合条件的登录](https://code.claude.com/docs/zh-CN/server-managed-settings.md#platform-availability)向 Anthropic 的 API 进行身份验证时，通过管理员控制台远程推送的托管设置也会到达这些会话。此时，Claude Code 默认会[忽略磁盘上该文件的大部分内容](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)。
* **[云端会话](#cloud-sessions)**：接收[服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)；设备部署的文件无法到达它们，因为它们在 Anthropic 管理的虚拟机上运行。路由到[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)的会话也读取运行程序镜像中的托管设置文件。[Claude Code 如何组合托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)说明该文件何时适用。[Amazon Bedrock 或 Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#what-differs-from-sessions-on-the-anthropic-api) 上的自托管会话不会接收服务器管理的设置。
* **[SSH 会话](#ssh-sessions)**：会话从远程主机读取托管设置文件，除非有[更高优先级的来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)优先。Desktop 本身在本地机器上读取 `sshConfigs`、`sshHostAllowlist`、`disableSshSavedPasswords` 和 `disableDesktopLocalSessions`。如果您提供多个托管源，有关 `sshConfigs` 键请参阅 [`sshConfigs`](https://code.claude.com/docs/zh-CN/settings-reference#sshconfigs)，有关其他三个键请参阅[从服务器管理的设置和计算机上的托管设置中应用的键](#keys-that-apply-from-server-managed-settings-and-managed-settings-on-a-computer)。
* **[Cowork](https://claude.com/docs/cowork/overview) 会话**：在此机器上的 Cowork 会话中，Claude Code 永远不会获取管理员控制台设置，即使用户使用 Team 或 Enterprise 帐户登录，并读取部署到机器的策略，除非您的 Claude Desktop 配置设置了 `requireCoworkFullVmSandbox`。远程 Cowork 会话两者都不接收。请参阅[策略应用的位置和时间](https://code.claude.com/docs/zh-CN/managed-settings.md#where-and-when-a-policy-applies)了解哪些设备文件到达 Cowork，以及[MCP 权限规则](https://code.claude.com/docs/zh-CN/permissions.md#mcp)了解 `Bash` 和 `WebFetch` 规则如何应用于 Cowork 的工具。

  如果您设置了 `browserExternalPageTools` 或 `disableBrowserExternalNavigation`，还会在聊天以及本地、完整 VM 沙箱和远程 Cowork 会话中[限制 Desktop 的内置浏览器](#external-browsing-settings-also-apply-to-cowork-and-chat)。Desktop 会独立于 Claude Code，自行从管理员控制台或该机器上 Claude Code 的 MDM 策略或托管设置文件中读取这两个键。

要在本地和 SSH 会话中阻止 claude.ai 连接器的工具，请使用您的组织的[连接器工具控制](https://code.claude.com/docs/zh-CN/mcp.md#organization-controls-on-connector-tools)。[连接器如何到达 Claude Code](https://code.claude.com/docs/zh-CN/mcp.md#how-connectors-reach-claude-code)显示在每种会话中哪些设置管理连接器。

要防止用户覆盖 `permissions.disableBypassPermissionsMode` 或 `disableAutoMode`，请在托管设置中设置它。如果您在本地机器上生效的托管设置中设置了 `permissions.disableBypassPermissionsMode` 或 `disableAutoMode`，则无论远程主机如何设置，SSH 会话的模式选择器都不会提供该模式。

有关仅托管源可以设置的权限、插件和交付键，请参阅[仅托管设置可以设置的键](https://code.claude.com/docs/zh-CN/managed-settings.md#managed-only-settings)。

#### 从服务器管理的设置和计算机上的托管设置中应用的键

Claude Desktop v3.1623.0 或更高版本会同时从[服务器管理的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)和计算机上 Claude Code 的 [MDM 策略或托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)中读取以下键。如果您使用 MDM 策略，请在 Claude Code 的策略中设置它们，即 macOS 上的 `com.anthropic.claudecode` 域或 Windows 上的 `HKLM\SOFTWARE\Policies\ClaudeCode`，而不是在 Desktop 自己的[设备管理策略](#device-management-policies)中设置。

对于使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)、不使用 Claude 帐户登录的用户，请参阅 [3P 上 Claude Desktop 中的 SSH 远程会话](https://claude.com/docs/third-party/claude-desktop/ssh-remote-sessions)。

| 键 | 适用方式 | 放宽方法 |
| - | - | - |
| `sshHostAllowlist` | 主机必须与您设置的每个列表匹配，[哪些 SSH 主机允许列表适用](#which-ssh-host-allowlists-apply)下列出的例外情况除外 | 将该主机添加到您设置的每个列表中 |
| `disableDesktopLocalSessions` | 计算机上的 `true`，或 Desktop 获取服务器管理的设置后其中的 `true`，会关闭本地会话，即使另一处为 `false` | 在您设置 `true` 的所有位置将其删除 |
| `disableSshSavedPasswords` | 计算机上的 `true`，或 Desktop 获取服务器管理的设置后其中的 `true`，会关闭已保存的密码，即使另一处为 `false` | 在您设置 `true` 的所有位置将其删除 |

* **一台计算机上同时有 Claude Code 的 MDM 策略和托管设置文件**：请在策略中设置这些键。只要策略设置了任何策略键，Desktop [默认](https://code.claude.com/docs/zh-CN/settings-reference.md#managedsourcesbehavior)就会[忽略文件中的这些键](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)。
* **v3.1623.0 之前的版本**：同样在服务器管理的设置中设置每个键。[默认情况下](https://code.claude.com/docs/zh-CN/settings-reference.md#managedsourcesbehavior)，一旦 Desktop 获取了服务器管理的设置，这些键就仅从那里应用。
* **两个 `disable` 键**：在服务器管理的设置和每台计算机上都设置 `true`，以便在 Desktop 只有一个来源时该键仍然适用。

##### 哪些 SSH 主机允许列表适用

请在服务器管理的设置和每台计算机上设置相同的列表，因为在以下这类情况下，用户并不会同时受两个列表的约束：

* **每次启动后，直到 Desktop 获取服务器管理的设置之前**：请在计算机上保留一个列表，因为没有它，Desktop 可能允许任何主机。Claude Desktop v4.16336.0 或更高版本还会根据早先获取的服务器管理列表副本检查主机（前提是存在不足 30 天的副本）。请勿依赖该副本，因为用户可以删除或编辑它。
* **用户登录到其他组织或个人帐户**：请在计算机上保留一个列表，因为此时 Desktop 不会获取您的服务器管理列表。
* **您在[最高优先级来源](https://code.claude.com/docs/zh-CN/managed-settings.md#compose-every-managed-source)中将 [`managedSourcesBehavior`](https://code.claude.com/docs/zh-CN/settings-reference#managedsourcesbehavior) 设置为 `"merge"`**：为每个来源提供相同的列表。Desktop 会[将服务器管理的列表与计算机上的列表合并](https://code.claude.com/docs/zh-CN/settings-reference.md#sshhostallowlist)，并可能允许仅其中一个列表包含的主机。

空数组被视为没有任何主机能匹配的列表，这与未设置的键不同，后者不施加任何限制。要关闭 SSH 会话，请在每个来源中设置空数组。

#### 设置新会话启动时使用的模型

模型选择器中某个模型旁边显示 **Set by admin**，表示您的托管设置将其设为 [`model`](https://code.claude.com/docs/zh-CN/model-config#control-the-model-users-run-on)。如果显示该标签，则在新的本地会话启动时，只要用户可以选择该模型，它就会优先于用户上次的选择。用户仍然可以为会话选择其他模型。

要停止设置新会话启动时使用的模型，请按照以下步骤操作：

1. 从每个设置了 `model` 键的[托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中删除它，并让用户重新启动 Claude Desktop。
2. 让每个用户在其使用的每个文件夹中，在发送会话的第一条消息之前选择一个模型。在此之前，新会话仍可能以您删除的模型启动。

如果您的[组织默认模型](https://code.claude.com/docs/zh-CN/model-config.md#organization-default-model)覆盖用户选择，则当用户可以选择该默认模型时，这些会话会以该默认模型启动，即使在终端中您的 `model` 优先。要让用户自行选择，还需在 [**Organization settings > Models**](https://claude.ai/admin-settings/models) 以及每个具有自己默认值的自定义角色中关闭 **Always start with the default model and effort level**。

启用该覆盖后，模型保持为 **Default** 的本地[定时任务](https://code.claude.com/docs/zh-CN/desktop-scheduled-tasks.md)在按计划运行或通过 **Run now** 运行时，会以您的 `model` 值启动。如果用户无法使用您的模型，或在 Claude Desktop v5.9827.0 之前的版本中，该任务会以组织默认模型启动（前提是用户可以选择该模型）。有关在应用打开时启动的运行，请参阅[创建定时任务](https://code.claude.com/docs/zh-CN/desktop-scheduled-tasks.md#create-a-scheduled-task)。

#### 为所有用户部署 Skill

要在本地和 SSH 会话中为每个用户提供相同的 skill，请将它们部署为[企业 skill](https://code.claude.com/docs/zh-CN/skills.md#where-skills-live)，您只需在一台机器上安装一次，即可供该机器的所有用户使用。请将它们安装在会话运行所在的机器上：

* **本地会话**：每个用户的计算机
* **SSH 会话**：每台远程主机

请将每个 skill 安装在对应该机器平台的路径下：

| 平台 | 路径 |
| :- | :- |
| macOS | `/Library/Application Support/ClaudeCode/.claude/skills/<skill-name>/SKILL.md` |
| Linux | `/etc/claude-code/.claude/skills/<skill-name>/SKILL.md` |
| Windows | `C:\Program Files\ClaudeCode\.claude\skills\<skill-name>\SKILL.md` |

要确认您的 skill 已加载，请使用一个 [frontmatter](https://code.claude.com/docs/zh-CN/skills.md#frontmatter-reference) 仅设置 `name` 和 `description` 的 skill 进行测试。启动一个新会话并发送一条消息，然后在输入框中键入 `/` 和该 skill 名称的前几个字母。该 skill 会出现在列表中。

#### 在 Code 选项卡中行为不同的 Claude Code 设置

在本地会话中，以下键（以及其他一些键）的效果有所不同或没有可见效果，因为 Code 选项卡取代了终端界面。它们在终端中仍然适用，因此您可以保留这些设置。

| 键 | 在本地会话中 |
| - | - |
| `askUserQuestionTimeout` | 超时不适用，因此 Claude 提出的问题会保持打开状态，等待用户回答 |
| `awaySummaryEnabled` | 该键无效 |
| `companyAnnouncements` | 使用 Claude Desktop v5.1231.0 或更高版本时，用户在启动应用后首次打开 Code 标签页时，会看到一条随机选取的公告。公告来自[适用于其计算机的托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources) |
| `defaultShell` | 用户在 `!` 之后键入的命令在应用选择的 shell 中运行：macOS 和 Linux 上为其登录 shell，Windows 上为 PowerShell |
| `fileSuggestion` | `@` 文件选择器构建自己的文件列表，不运行您设置的命令 |
| `modelPicker` | 模型选择器列出每个用户帐户可用的模型。要限制这些模型，请设置 [`availableModels`](https://code.claude.com/docs/zh-CN/model-config#restrict-model-selection)。 |
| `pluginTrustMessage` | 用户安装插件时看到的警告不包含您设置的消息 |
| `prUrlTemplate` | Pull Request 链接使用 Pull Request 自身的 URL，而不是模板 |
| `respectGitignore` | `@` 文件选择器构建自己的文件列表，不读取此键 |
| `respondToBashCommands` | 无论值如何，Claude 都会响应用户使用 `!` 运行的命令的输出 |
| `showClearContextOnPlanAccept` | 用户在批准计划时没有清除上下文的选项 |
| `skipDangerousModePermissionPrompt` | Code 选项卡对 [Bypass permissions 模式](#choose-a-permission-mode)有自己的确认，此键不会跳过该确认 |
| `verbose`, `viewMode` | 每个用户在[会话菜单中的 **Transcript view**](#switch-view-modes) 下选择视图 |
| `worktree.baseRef`, `worktree.sparsePaths`, `worktree.symlinkDirectories` | 不用于 Code 选项卡为会话创建的 worktree |

#### 阻止 Claude 使用 Desktop 自身的工具

要阻止 Claude 使用 Claude Desktop 添加到 Code 会话中的工具，请将针对其 MCP 服务器的[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#mcp)添加到[到达该会话的托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中。对于 SSH 会话，请将这些规则添加到远程机器上适用的托管设置中。对于 WSL 会话，请[将您的托管设置扩展到 WSL](https://code.claude.com/docs/zh-CN/admin-setup.md#wsl-sessions-in-claude-code-desktop)。

您无法使用 [`allowedMcpServers` 或 `deniedMcpServers`](https://code.claude.com/docs/zh-CN/managed-mcp#how-a-server-is-evaluated) 阻止 Desktop 自身的工具。

此示例按 Claude Desktop 为这些服务器指定的名称拒绝它们：

```json theme={null}
{
  "permissions": {
    "deny": [
      "mcp__ccd_*", "mcp__terminal", "mcp__scheduled-tasks",
      "mcp__Claude_Browser", "mcp__computer-use", "mcp__claude-in-chrome",
      "mcp__Claude_Code_iOS_Simulator", "mcp__mcp-registry", "mcp__visualize"
    ]
  }
}
```

如果某台机器上尚无托管设置，还需将 [`parentSettingsBehavior`](https://code.claude.com/docs/zh-CN/settings-reference#parentsettingsbehavior) 设置为 `"merge"`，以便 Claude Code 继续应用 [Desktop 传递给它的策略](https://code.claude.com/docs/zh-CN/managed-settings.md#let-an-embedding-host-add-policy)。使用这些规则后，当终端 CLI 读取相同的设置时，Claude 也会失去该 CLI 内置的 [`computer-use`](https://code.claude.com/docs/zh-CN/computer-use) 和 [`claude-in-chrome`](https://code.claude.com/docs/zh-CN/chrome) 服务器。

Desktop 以后可能会添加服务器。要查找其名称，请在 [`tool_decision` 事件](https://code.claude.com/docs/zh-CN/monitoring-usage#tool-decision-event)中查找 `mcp_server_name`。为每个新的 Desktop 服务器添加一条拒绝规则，并将其名称中的所有空格或 `.` 替换为 `_`。

### 设备管理策略

IT 团队可以通过 macOS 上的 MDM、Windows 上的组策略或 Linux 上的策略文件管理桌面应用。可用的策略包括启用或禁用 Claude Code 功能。在 macOS 和 Windows 上，策略还可以控制自动更新。

* **macOS**：通过使用 Jamf 或 Kandji 等工具的 `com.anthropic.claudefordesktop` 偏好域配置
* **Windows**：通过 `SOFTWARE\Policies\Claude` 处的注册表配置
* **Linux**：通过位于 `/etc/claude-desktop/managed-settings.json` 的 root 所有的文件配置，该文件以 JSON 对象形式保存策略键。如果除 root 之外的任何人可以写入该文件或其所在文件夹，Desktop 将拒绝使用该文件。它与 Claude Code 的[托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md)是不同的文件。

#### 将登录限制为您的组织

要限制哪些 claude.ai 组织可以登录 Claude Desktop，请在 Claude Desktop 策略中设置 `forceLoginOrgUUID`。

该键需要 Claude Desktop v1.2581.0 或更高版本。

在 Linux 上，仅设置此键的策略文件如下：

```json /etc/claude-desktop/managed-settings.json theme={null}
{
  "forceLoginOrgUUID": "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
}
```

将占位符替换为您的 claude.ai 组织 ID，该 ID 显示在 [claude.ai 管理员设置](https://claude.ai/admin-settings/organization)中。它与 Claude Code 的 [`forceLoginOrgUUID`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginorguuid) 设置所采用的 ID 相同。有关设置此键的 macOS 和 Windows 示例，请参阅面向 HIPAA 就绪组织的 Cowork 指南中的[部署 Claude Desktop 策略](https://claude.com/docs/cowork/hipaa-setup#deploy-the-claude-desktop-policy)。

> [!WARNING]
>
> 部署之前，请检查 `forceLoginOrgUUID` 值。如果该 ID 不是您组织的 ID，您组织中的人员将无法使用 Claude Desktop，除非他们同时属于具有该 ID 的组织。要恢复，请部署正确的 ID，并让他们重新启动 Claude Desktop。

如果您仅在 Claude Code 的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中设置 `forceLoginMethod` 和 `forceLoginOrgUUID` 键，则已在 Claude Desktop 中使用 Claude API 密钥或 [Claude Console 帐户](https://claude.com/docs/third-party/claude-desktop/claude-api#which-devices-offer-the-claude-api-account-sign-in)的开发人员可以继续使用它运行 Code 选项卡会话。

要要求开发人员使用您的 claude.ai 组织登录 Claude Desktop，还需在 Claude Desktop 策略中（Windows 上位于 `HKLM` 中）部署 `forceLoginOrgUUID`，并填入您的组织 ID。除非策略本身[选择了 Claude API](https://claude.com/docs/third-party/claude-desktop/claude-api#choose-an-authentication-approach)，否则 Claude Desktop 会在应用下次启动时停止使用开发人员的 API 密钥或 Console 帐户。

部署之前，请检查以下三种情况：

* **Claude Console 组织**：不要仅凭 Claude Console 组织的 ID 单独部署 `forceLoginOrgUUID`，否则会将您组织中的人员锁定在 Claude Desktop 之外。请改为参阅[哪些设备提供 Claude API 帐户登录](https://claude.com/docs/third-party/claude-desktop/claude-api#which-devices-offer-the-claude-api-account-sign-in)。
* **Enterprise Admin Console**：如果它为您的计算机提供 Claude Desktop 配置，请先将这些计算机更新到 Claude Desktop v2.37337.0 或更高版本，因为一旦设置了此键，早期版本会忽略该配置。请参阅[使设备保持使用其托管配置文件](https://claude.com/docs/third-party/claude-desktop/admin-console#keep-a-device-on-its-managed-profile)。
* **第三方提供商**：如果用户在应用中设置了自己的[第三方推理配置](https://claude.com/docs/third-party/claude-desktop/in-app-configuration)，则在您部署此键后，Claude Desktop 会从下次启动起忽略该配置。要让用户继续使用 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 或 LLM 网关，请在同一 Claude Desktop 策略中向其计算机[部署配置](https://claude.com/docs/third-party/claude-desktop/configuration)。

#### 将登录限制为 Claude Console

如果您在 Claude Code 的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中将 `forceLoginMethod` 设置为 `"console"`，用户仍然可以使用 claude.ai 帐户运行本地 Code 选项卡会话。如果您在其中将 `forceLoginOrgUUID` 仅设置为 Console 组织 ID，这些会话将无法启动，但用户仍然可以通过该帐户使用 Chat。要同时阻止这两种情况，请将整个应用迁移到使用 Claude Console 登录的第三方 (3P) 部署。

在 Claude Desktop v4.16336.0 或更高版本上，请在 Claude Desktop 策略中设置以下键：

* **`inferenceProvider`**：[将其设置为 `anthropic`](https://claude.com/docs/third-party/claude-desktop/claude-api)
* **`deploymentMode`**：[将其设置为 `3p`](https://claude.com/docs/third-party/claude-desktop/mdm#restrict-a-device-to-one-deployment-mode)
* **`disableDeploymentModeChooser`**：只要仍有任何设备运行早期版本，就将其设置为 `true`，因为早期版本会忽略 `deploymentMode`

部署之前，请查看[功能比较](https://claude.com/docs/third-party/claude-desktop/feature-matrix)中的 3P 列，并阅读[您的 Claude Code 设置在 3P 上如何应用](https://claude.com/docs/third-party/claude-desktop/code#interaction-with-claude-code%E2%80%99s-own-managed-settings)。您可以保持 `forceLoginMethod` 设置为 `"console"`。在 Windows 上将策略部署在 `HKLM` 中，在 macOS 上将其部署为[机器配置文件](https://claude.com/docs/third-party/claude-desktop/mdm#4-deploy-the-configuration)。

从应用下次启动起，用户将[使用 Claude Console 登录](https://claude.com/docs/third-party/claude-desktop/claude-api#choose-an-authentication-approach)，并且无法将应用切换到 claude.ai 帐户。即使设置了 Claude Code 的 `forceLoginOrgUUID`，他们也可以选择任何 Console 组织，包括个人组织。要限制该选择，请按照[使设备保持使用其托管配置文件](https://claude.com/docs/third-party/claude-desktop/admin-console#keep-a-device-on-its-managed-profile)操作。Code 选项卡[不会列出](https://claude.com/docs/third-party/claude-desktop/data-storage#data-shared-with-standard-claude-desktop)他们使用 claude.ai 帐户启动的会话。

### 网络访问要求

Desktop 从 Anthropic CDN 主机加载其应用程序代码和用户内容。

```text theme={null}
anthropic.com
*.anthropic.com
claude.ai
*.claude.ai
claude.com
*.claude.com
claude.app
*.claude.app
*.claudeusercontent.com
*.claudemcpcontent.com
```

除[语音通话](#talk-to-claude-in-a-voice-call)音频之外，流量在端口 443 上使用 HTTPS，除非您为 [OTLP](https://code.claude.com/docs/zh-CN/monitoring-usage.md)、LLM 网关或 MCP 服务器配置自定义端口。

有关代理服务器、自定义证书颁发机构、mTLS 和独立 CLI 需要的域，请参阅[网络配置](https://code.claude.com/docs/zh-CN/network-config.md)。

要减少防火墙通配符的数量，请改为允许这些 Anthropic 主机。某些子域是动态生成的，必须保持为通配符。

```text theme={null}
anthropic.com
api.anthropic.com
s-cdn.anthropic.com
assets-proxy.anthropic.com
claude.ai
a.claude.ai
assets.claude.ai
downloads.claude.ai
*.livepreview.claude.ai
claude.com
platform.claude.com
sso.claude.com
*.livepreview.claude.app
*.claudeusercontent.com
*.claudemcpcontent.com
```

无论使用哪个列表，还需允许以下用于浏览器检查的第三方主机：

* **`hcaptcha.com` 和 `*.hcaptcha.com`**：登录时的 [hCaptcha](https://www.hcaptcha.com) 检查。如果您阻止这些主机，登录可能会失败，并显示 "couldn't verify your browser" 消息。
* **`challenges.cloudflare.com`**：claude.ai 可能在页面加载之前显示的 Cloudflare 检查，包括登录页面。如果您阻止此主机，该检查将无法完成。

[Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) 还可以从[第三方主机](https://code.claude.com/docs/zh-CN/network-config.md#third-party-hosts-for-artifact-fonts-and-libraries)加载字体和 JavaScript 库。

如果您的组织为 Claude 启用了[IP 允许列表](https://support.claude.com/en/articles/13200993-restrict-access-to-claude-with-ip-allowlisting)，请通过与 `claude.ai` 和 `api.anthropic.com` 相同的代理出口路由 `bridge.claudeusercontent.com`。如果您无法以这种方式路由它，请将您的代理用于该主机的出口地址添加到您的组织的 IP 允许列表，但仅当该地址专用于您的组织时：共享代理出口范围也允许代理供应商的其他客户。

Anthropic 根据连接的来源地址检查与该主机的连接是否符合您的组织的 IP 允许列表。如果您的代理通过不在该允许列表上的地址为其发送流量，Chrome 中的 Claude 和通过网桥连接的其他功能将停止工作，而应用的其余部分继续工作。

### 身份验证和 SSO

Team 和 Enterprise 组织可以要求所有用户使用 SSO。有关套餐级别的详细信息，请参阅[身份验证](https://code.claude.com/docs/zh-CN/authentication.md)，有关 SAML 配置，请参阅[设置 SSO](https://support.claude.com/en/articles/13132885-setting-up-single-sign-on-sso)；OIDC 设置在 [Claude Enterprise Administrator Guide](https://claude.com/resources/tutorials/claude-enterprise-administrator-guide) 中介绍。

### 数据处理

Claude Code 在本地会话中本地处理您的代码，或在云端会话中在 Anthropic 管理的基础设施上处理，除非您的组织将它们路由到[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)。云端会话（包括在自托管环境中）将对话和代码上下文发送到 Anthropic 的 API 进行处理；本地和 SSH 会话将它们发送到您的部署配置的任何[模型提供商](#feature-comparison)，默认为 Anthropic 的 API。有关数据保留、隐私和合规性的详细信息，请参阅[数据处理](https://code.claude.com/docs/zh-CN/data-usage.md)。

### 部署

Desktop 可以通过企业部署工具分发：

* **macOS**：通过您的移动设备管理 (MDM) 工具部署 `.pkg` 安装程序，如[为 macOS 部署 Claude Desktop](https://support.claude.com/en/articles/12611117-deploy-claude-desktop-for-macos) 中所述
* **Windows**：通过 MSIX 包部署。有关企业部署选项（包括静默安装），请参阅[为 Windows 部署 Claude Desktop](https://support.claude.com/en/articles/12622703-deploy-claude-desktop-for-windows)

有关需要在防火墙中加入允许列表的域，请参阅上面的[网络访问要求](#network-access-requirements)。有关代理设置、自定义证书颁发机构和 LLM 网关，请参阅[网络配置](https://code.claude.com/docs/zh-CN/network-config.md)。

有关完整的企业配置参考，请参阅[企业配置指南](https://support.claude.com/en/articles/12622667-enterprise-configuration)。

#### 在 Windows 虚拟桌面 (VDI) 上运行 Code 选项卡

Code 选项卡中的[本地、云端和 SSH 会话](#environment-configuration)在 Windows 虚拟桌面上不需要嵌套虚拟化。[Cowork](https://claude.com/docs/cowork/overview) 和 [WSL 会话](https://code.claude.com/docs/zh-CN/desktop-wsl.md)需要嵌套虚拟化，以运行各自在虚拟桌面内使用的虚拟机。您无需嵌套虚拟化即可安装和启动 Desktop。

要部署 Desktop，请将其添加到您的基础镜像中，并持久保存其数据：

* **基础镜像**：使用管理员权限运行[预配命令](https://support.claude.com/en/articles/12622703-deploy-claude-desktop-for-windows)，将 MSIX 包添加到镜像中
* **用户数据**：在非持久性虚拟桌面上，持久保存每个用户的 Windows 配置文件。如果您使用漫游配置文件，请添加配置文件容器或其他可持久保存 `%LOCALAPPDATA%` 的工具，因为漫游配置文件默认会排除该文件夹。请确保您的工具持久保存 `%LOCALAPPDATA%` 下的所有这些文件夹：`Claude-Data`、`Claude-3p` 和 `Packages\Claude_pzs8sxrjxfjjc`。如果您使用 FSLogix，请检查[它保留的内容](https://claude.com/docs/third-party/claude-desktop/data-storage#virtual-desktops)。

如果没有这些文件夹，用户每次登录 Windows 时都会丢失 Desktop 的数据。例如，他们需要重新登录其 Claude 帐户，会丢失本地和 SSH 会话列表，并需要重新添加自己的 SSH 连接。Desktop 也无法[重新加入](https://code.claude.com/docs/zh-CN/desktop-ssh.md#continue-a-task-when-you-come-back)仍在远程机器上运行的任务。

要在远程机器上而不是在虚拟桌面上运行 Code 选项卡会话，请[关闭本地会话并分发 SSH 连接](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#turn-off-local-sessions-and-distribute-ssh-connections)。

> [!NOTE]
>
> 有关 Cowork 在没有嵌套虚拟化时显示的内容，请参阅[为 Windows 部署 Claude Desktop](https://support.claude.com/en/articles/12622703-deploy-claude-desktop-for-windows)。

## 来自 CLI？

如果您已经使用 Claude Code CLI，Desktop 运行相同的底层引擎，具有图形界面。您可以在同一台机器和同一项目上同时运行两者。

CLI 和 Desktop 通过 CLAUDE.md 文件共享配置和项目记忆。默认情况下，当您在计算机上的同一仓库或文件夹中工作时，您的[自动记忆](https://code.claude.com/docs/zh-CN/memory.md#storage-location)笔记也可在两者中使用。在 Windows 上，来自 [WSL](https://code.claude.com/docs/zh-CN/desktop-wsl.md) 会话的笔记通常与在 WSL 之外保存的笔记保持分开。

### 将 CLI 会话移动到 Desktop

要将 CLI 会话移动到 Desktop，请在使用以下任一登录方式时，在终端中运行 `/desktop`：

* **Claude 订阅**：Claude Code 会保存您的会话，在桌面应用中打开它，然后退出。
* **Claude Console 账户或 API 密钥**：Claude Code 会询问要在应用中打开什么，例如您会话的副本或一个新会话。

`/desktop` 命令可在 macOS、Windows 和 WSL 之外的 [Linux](https://code.claude.com/docs/zh-CN/desktop-linux.md) 上使用，但有以下限制：

* **ARM64 Windows**：需要 Claude Code v2.1.334 或更高版本。
* **Linux**：需要 Claude Code v2.1.335 或更高版本以及图形桌面环境。在 Linux 上，此命令在 Docker 中、通过 SSH 或在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中不可用。
* **Console 账户和 API 密钥**：需要 Claude Code v2.1.347 或更高版本，或者在启用[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的情况下需要 v2.1.339 或更高版本。使用这些登录方式时，此命令无法通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)使用。
* **其他提供商**：此命令在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)上或 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话中不可用。

要在当前目录中打开 Desktop 而不启动终端会话，请在您的 shell 中运行 [`claude --desktop`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)。`--desktop` 标志需要 Claude Code v2.1.285 或更高版本，并具有与 `/desktop` 命令相同的要求。

使用 Claude 订阅时，您还可以打开现有的 CLI 会话。添加 `--continue` 以获取当前目录中最近的对话。

对于其他会话，添加 `--resume` 以及 `/status` 显示的 ID：

```bash theme={null}
claude --desktop --resume <session-id>
```

Claude Code 打印 `Opening session <session-id> in Claude Desktop`，会话在应用中打开，命令退出。会话名称或会话记录路径不能代替 ID。Claude Code 不会移动在另一个终端中打开或仍在后台运行的会话。

您也可以从 Desktop 内部使用 `/resume` 选择 CLI 会话。此命令在本地会话中可用，不在 SSH、WSL 或云端会话中可用。

要在 Desktop 中继续终端会话：

1. 在终端中关闭会话。
2. 在 Desktop 输入框中，输入 `/resume`。Desktop 列出您从 CLI 在此计算机上启动的会话。按标题、文件夹或分支搜索，并预览每个会话的停止位置。
3. 选择会话。它在应用中继续，具有完整的对话和上下文。

Desktop 继续相同的会话而不是副本，所以之后在终端中 `claude --resume` 仍然可以找到它。

> [!TIP]
>
> 何时使用 Desktop vs CLI：当您想要在一个窗口中管理并行会话、并排排列窗格或可视化审查更改时，使用 Desktop。当您需要脚本、自动化或更喜欢终端工作流时，使用 CLI。

### CLI 标志等效项

此表显示了常见 CLI 标志的桌面应用等效项。

| CLI | Desktop 等效项 |
| - | - |
| `--model sonnet` | 输入框下方一行中的模型选择器 |
| `--resume`, `--continue` | 点击侧边栏中的会话，或在输入框中输入 `/resume` 来选择您从 CLI 启动的会话 |
| `--permission-mode` | [模式选择器](#choose-a-permission-mode) |
| `--dangerously-skip-permissions` | Bypass permissions 模式。在 Pro、Max 和 Ultra 套餐上，在 **Settings > Code** 或 **Settings > Claude Code** 中启用"Allow bypass permissions mode"；在 Team 和 Enterprise 套餐上，由组织策略控制 |
| `--add-dir` | 在本地和 SSH 会话中[向会话添加文件夹](#add-folders-to-a-session)，或在云端会话中选择[多个仓库](#run-long-running-tasks-in-the-cloud) |
| `--agent` | 在新的本地会话中，输入 `@` 并选择一个[用户级子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-the-subagent-scope)，以使用该子代理的系统提示词和工具限制运行整个会话。会话使用模型选择器中的模型运行。 |
| `--allowedTools`, `--disallowedTools` | 无每个会话的等效项。[设置文件](https://code.claude.com/docs/zh-CN/settings.md)中的权限规则仍然适用。 |
| `--verbose` | [Verbose 视图模式](#switch-view-modes) |
| `--print`, `--output-format` | 不可用。Desktop 仅是交互式的。 |
| `ANTHROPIC_MODEL` 环境变量 | 输入框下方一行中的模型选择器 |
| `MAX_THINKING_TOKENS` 环境变量 | 请参阅[关闭扩展思考](#turn-off-extended-thinking) |

### 共享配置

对于 SSH 会话，请参阅[在 SSH 会话中使用您的插件、MCP 服务器、skill 和 hook](https://code.claude.com/docs/zh-CN/desktop-ssh.md#bring-your-setup-to-the-remote-machine)。

在本地会话中，Desktop 和 CLI 读取相同的配置文件，因此您的设置会沿用：

* 项目中的 **[CLAUDE.md](https://code.claude.com/docs/zh-CN/memory.md)** 和 `CLAUDE.local.md` 文件由两者共同使用
* 在 `~/.claude.json` 或 `.mcp.json` 中配置的 **[MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)** 在两者中均可使用
* 在设置中定义的 **[hook](https://code.claude.com/docs/zh-CN/hooks.md)** 和 **[skill](https://code.claude.com/docs/zh-CN/skills.md)** 适用于两者
* `~/.claude.json` 和 `~/.claude/settings.json` 中的 **[设置](https://code.claude.com/docs/zh-CN/settings.md)** 是共享的。权限规则、允许的工具和 `settings.json` 中的其他设置适用于 Desktop 会话。某些设置项[在 Code 选项卡中的行为有所不同](#claude-code-settings-that-behave-differently-in-the-code-tab)。
* **模型**：在 Desktop 中，从输入框下方一行中的模型选择器中选择模型。您可以在会话期间从同一选择器更改模型。

#### 来自 Claude Desktop 聊天应用的 MCP 服务器

Desktop 应用会将 `claude_desktop_config.json` 中的 MCP 服务器加载到本地 Code 选项卡会话中，与来自 `~/.claude.json` 和 `.mcp.json` 的服务器一起使用。`claude_desktop_config.json` 中的服务器也会加载到 [WSL 会话](https://code.claude.com/docs/zh-CN/desktop-wsl.md)中，除非该会话[缺少连接器](https://code.claude.com/docs/zh-CN/desktop-wsl.md#check-for-the-terminal-and-connectors)。在 WSL 会话中，这些服务器在 Windows 上运行。在 SSH 会话中，其中大多数在远程机器上启动：请参阅[来自 Desktop 的插件、连接器和 MCP 服务器](https://code.claude.com/docs/zh-CN/desktop-ssh.md#plugins-connectors-and-mcp-servers-from-desktop)。

Desktop 可以同时运行 `claude_desktop_config.json` 中同一服务器的多个副本，例如一个用于聊天，另一个用于 Cowork 和 Code 选项卡。如果您的服务器使用固定端口、锁文件、数据文件或后台同步，请确保多个副本可以并行运行。

> [!NOTE]
>
> 独立 CLI 不会从 `claude_desktop_config.json` 加载 MCP 服务器。在 macOS 和 WSL 上，运行 `claude mcp add-from-claude-desktop` 将这些服务器复制到 `~/.claude.json`。请参阅[从 Claude Desktop 导入 MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md#import-mcp-servers-from-claude-desktop)了解导入流程和作用域选项。

### 功能比较

此表比较了 CLI 和 Desktop 之间的核心功能。有关 CLI 标志的完整列表，请参阅 [CLI 参考](https://code.claude.com/docs/zh-CN/cli-reference.md)。

| 功能 | CLI | Desktop |
| - | - | - |
| 权限模式 | 所有模式，包括 `dontAsk` | Manual、Accept edits、Plan 和 Auto。当[您将 `dontAsk` 设置为默认模式](#choose-a-permission-mode)时可使用它。在 Team 和 Enterprise 套餐上，Bypass permissions 也可能出现。要在这些套餐上将其保持关闭，请在[托管设置](#managed-settings)中将 `permissions.disableBypassPermissionsMode` 设置为 `"disable"`。在 Pro、Max 和 Ultra 套餐上，通过设置开关启用它 |
| [第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md) | Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry | 默认使用 Anthropic 的 API。对于网关路由，请参阅[将桌面应用连接到网关](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md#desktop-app)。要在 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 或自托管 LLM 网关上运行 Code 选项卡，请参阅 [Claude Desktop on 3P](https://claude.com/docs/third-party/claude-desktop/overview)。 |
| [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md) | `claude mcp add` 命令或 `.mcp.json` 文件 | 本地和 SSH 会话的连接器 UI，或[共享配置文件](#shared-configuration) |
| [插件](https://code.claude.com/docs/zh-CN/plugins/overview.md) | `/plugin` 命令 | 插件管理器 UI |
| @mention 文件 | 带自动完成 | 带自动完成，云端会话的第一条消息除外 |
| 文件附件 | [图像，通过粘贴或拖放](https://code.claude.com/docs/zh-CN/common-workflows.md#work-with-images) | 图像、PDF |
| 会话隔离 | [`--worktree`](https://code.claude.com/docs/zh-CN/cli-reference) 标志 | [在独立的 worktree 中运行会话](#run-a-session-in-its-own-worktree) |
| 多个会话 | 单独的终端 | 侧边栏选项卡 |
| 定期任务 | Cron 作业、CI 管道 | [定时任务](https://code.claude.com/docs/zh-CN/desktop-scheduled-tasks.md) |
| 计算机使用 | [在 macOS 上通过 `/mcp` 启用](https://code.claude.com/docs/zh-CN/computer-use) | 在 macOS 和 Windows 上的[应用和屏幕控制](#let-claude-use-your-computer) |
| iOS 模拟器 | 通过[计算机使用](https://code.claude.com/docs/zh-CN/computer-use.md#test-a-simulator-flow)驱动模拟器 | [iOS Simulator 窗格](https://code.claude.com/docs/zh-CN/desktop-ios-simulator.md)自动打开 |
| 脚本和自动化 | [`--print`](https://code.claude.com/docs/zh-CN/cli-reference)、[Agent SDK](https://code.claude.com/docs/zh-CN/headless.md) | 不可用 |

### Desktop 中不可用的内容

以下功能在 Desktop 中不可用，除非另有说明：

* **第三方提供商**：Desktop 默认连接到 Anthropic 的 API。要通过网关路由 Desktop，或在 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 或自托管 LLM 网关上运行 Code 选项卡，请按照[第三方提供商行](#feature-comparison)中的链接操作。
* **Linux (beta)**：Linux 桌面应用中尚不提供计算机使用。请参阅 [Linux 上的 Claude Desktop](https://code.claude.com/docs/zh-CN/desktop-linux.md)。
* **内联代码建议**：Desktop 不提供自动完成风格的代码补全。它通过对话式提示词和显式代码更改工作，并可以在 Claude 回复后[建议您的下一个提示词](#accept-a-suggested-prompt)。
* **Agent team**：协调的团队（由 Claude 作为团队负责人从共享任务列表中为队友分配任务）在 [CLI](https://code.claude.com/docs/zh-CN/agent-teams.md) 中可用，不在 Desktop 中。对于一个会话内的多 Agent 工作，请使用[动态工作流](https://code.claude.com/docs/zh-CN/workflows.md)，它可在 Desktop 中运行；Claude 也可以直接[向您的其他会话发送消息并管理它们](#work-across-sessions)。
* **Code Mode**：Desktop 会话启动时不包含实验性的 [Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md)，即使您在设置中启用了它。要使用它，请在终端中运行 CLI。
* **Terminal-dialog 命令**：在终端中打开交互式面板的内置命令，其行为在 Code 选项卡中有所不同。直接编辑[设置文件](https://code.claude.com/docs/zh-CN/settings.md)来管理权限规则和配置，或从独立 CLI 运行命令。
  * `/config` 打开 **Settings > Code** 或 **Settings > Claude Code**。
  * 其他一些命令，例如 `/ide`，会回复 `isn't available in this environment`。

## 故障排除

下面的部分涵盖特定于桌面应用的问题。对于出现在聊天中的运行时 API 错误，如 `API Error: 500`、`529 Overloaded`、`429` 或 `Prompt is too long`，请参阅[错误参考](https://code.claude.com/docs/zh-CN/errors.md)。

对于失败的 SSH 连接或会话，请参阅[排除 SSH 会话故障](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md)。

### 检查你的版本

要查看您运行的桌面应用版本，请执行以下操作：

* **macOS**：点击菜单栏中的 **Claude**，然后点击 **About Claude**
* **Windows**：点击 **Help**，然后点击 **About Claude**

点击版本号将其复制到你的剪贴板。

要进行更新，请在 macOS 上选择 **Claude > Check for Updates…**，或在 Windows 上选择 **Help > Check for Updates…**。对于通过 Microsoft Store 安装的应用，请在 Store 中更新。如果您的组织[关闭了自动更新](#device-management-policies)，**Check for Updates…** 会被隐藏，此时请向管理员索取更新。

要在 Claude Desktop v4.29.0 或更高版本上更早获取新版本，请将 **Release channel** 设置为 **Latest**。前往 **Settings > This computer > System**，如果菜单中没有列出 **This computer**，则前往 **Settings > Desktop app**。有关该设置在何处可用以及切换回 **Stable** 时会出现什么情况，请参阅[选择发布渠道](https://support.claude.com/en/articles/10065433-install-claude-desktop#h_ac219b3bde)。

#### Code 选项卡中的 Claude Code 版本

要查看会话运行的 Claude Code 版本，请在 **Code** 选项卡的本地会话中输入 `/status`，然后查看 **Claude Code** 行，其中会显示版本号，例如 `2.1.286`。

要为本地会话获取更新的版本，请[更新 Desktop](#check-your-version)，然后启动新会话。

在本地会话中，**Code** 选项卡运行其自己的 Claude Code 副本，该副本有自己的版本号。桌面应用会下载并更新该副本，因此它可能与终端中的 `claude` 命令版本不同，并且更新其中一个不会更新另一个。

### 检查您使用的布局

如果新会话在输入框上方而不是下方显示[环境](#start-a-session)，则说明您使用的是早期布局。要在使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)时将环境移到输入框下方，请根据会话运行的位置将 Desktop [更新](#check-your-version)到相应版本：

* **在您的计算机上**：v3.1623.0 或更高版本
* **在您组织的基础设施上**：v4.29.0 或更高版本，请向管理员获取。如果您不清楚会话在哪里运行，请询问管理员。

在早期布局中，在输入框上方选择环境以及任何项目文件夹或仓库，在其下方的一行中选择权限模式和模型。早期布局没有[会话详细信息面板](#see-session-details)和[已保存的本地和 SSH 环境](#create-a-saved-environment)。

### Code 选项卡中的 403 或身份验证错误

对于标题为 `Sign in again to continue` 的卡片，请参阅[被要求重新登录时该怎么做](https://code.claude.com/docs/zh-CN/errors.md#claude-code-needs-a-recent-sign-in)。

如果在使用 Code 选项卡时看到 `Error 403: Forbidden` 或其他身份验证失败：

1. 从应用菜单中注销并重新登录。这是最常见的修复。
2. 验证您有活跃的付费订阅：Pro、Max、Ultra、Team 或 Enterprise。
3. 如果 CLI 工作但 Desktop 不工作，完全退出桌面应用，而不仅仅是关闭窗口，然后重新打开并登录。
4. 检查你的互联网连接和代理设置。

### 启动时屏幕空白或卡住

如果应用打开但显示空白或无响应的屏幕：

1. 重启应用。
2. 检查更新，并在更新就绪后重启：
   * **macOS**：在菜单栏中选择 **Claude > Check for Updates…**
   * **Windows**：按 **Alt** 键，然后在菜单中选择 **Help > Check for Updates…**；或者，如果您是从 Microsoft Store 安装的应用，请通过 Microsoft Store 更新
   * **Linux**：[使用 apt 更新](https://code.claude.com/docs/zh-CN/desktop-linux.md#update)
3. 在托管网络上，确认你的防火墙允许[网络访问要求](#network-access-requirements)中的 CDN 主机。
4. 在 Windows 上，在 **Windows 日志 → 应用程序** 下的事件查看器中检查崩溃日志。

### "Failed to load session"

如果你看到 `Failed to load session`，选定的文件夹可能不再存在，Git 存储库可能需要未安装的 Git LFS，或文件权限可能阻止访问。尝试选择不同的文件夹或重启应用。

### Claude Code 报告 "newer than the maximum version allowed by your organization"

当桌面应用[自带的 Claude Code 副本](#claude-code-version-in-the-code-tab)比您的组织通过 [`requiredMaximumVersion`](https://code.claude.com/docs/zh-CN/settings-reference#requiredmaximumversion) 设置的上限更新时，本地会话会失败，并出现一个详细信息中显示此消息的错误。请让管理员将该上限提高到至少为消息中的 Claude Code 版本，或者移除该上限。

### 会话找不到已安装的工具

如果 Claude 找不到 `npm`、`node` 或其他 CLI 命令等工具，验证工具在你的常规终端中工作，检查你的 shell 配置文件是否正确设置 PATH，并重启桌面应用以重新加载环境变量。

### Git 和 Git LFS 错误

在其自己的 worktree 中运行的会话需要 Git。如果你看到"Git is required"，安装 [Git](https://git-scm.com/downloads)，或在 Windows 上安装 [Git for Windows](https://git-scm.com/downloads/win)，然后重试。在 Windows 上，1.49585.0 之前的 Claude Desktop 版本在启动任何本地会话之前要求 Git；如果你看到该提示且不使用 worktrees，请更新应用。

如果你看到"Git LFS is required by this repository but is not installed"，从 [git-lfs.com](https://git-lfs.com/) 安装 Git LFS，运行 `git lfs install`，并重启应用。

### MCP servers 在 Windows 上不工作

如果 MCP server 切换不响应或服务器在 Windows 上连接失败，检查服务器在你的设置中是否正确配置，重启应用，验证服务器进程在任务管理器中运行，并查看服务器日志以获取连接错误。

### 应用无法退出

* **macOS**：按 Cmd+Q。如果应用不响应，使用 Cmd+Option+Esc 强制退出，选择 Claude，然后点击强制退出。
* **Windows**：使用 Ctrl+Shift+Esc 的任务管理器来结束 Claude 进程。

### Windows 特定问题

* **安装后 PATH 未更新**：打开新的终端窗口。PATH 更新仅适用于新的终端会话。
* **并发安装错误**：如果你看到关于另一个安装正在进行的错误，但实际上没有，尝试以管理员身份运行安装程序。

### 在 CLI 中打开时"Branch doesn't exist yet"

云端会话可以创建在您的本地机器上不存在的分支。点击会话中的分支名称并选择 **Copy branch name**，然后在本地获取它：

```bash theme={null}
git fetch origin <branch-name>
git checkout <branch-name>
```

### 仍然卡住？

* 在桌面应用中打开 Help → Get Support，或直接访问 [Claude 支持中心](https://support.claude.com/)
* 对于在独立 `claude` CLI 中也能重现的问题，在 [GitHub Issues](https://github.com/anthropics/claude-code/issues) 上搜索或提交错误

提交问题时，请包括您的桌面应用版本、您的操作系统、确切的错误消息和相关日志。要将日志保存为 zip 文件，请打开 **Help > Troubleshooting** 并选择以 **Show Logs** 开头的项目。在将日志摘录发布到公开问题之前，请查看它们；它们可能包含来自您环境的文件路径和其他详细信息。
