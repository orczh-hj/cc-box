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

# VS Code 扩展故障排除

> 当您无法安装、启动或登录 Claude Code VS Code 扩展，或者找不到某个按钮、快捷键或对话时，修复该扩展。

如果 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)无法正常工作，请先在 VS Code 的扩展视图中更新它。然后使用 `Cmd+Shift+P`（Mac）或 `Ctrl+Shift+P`（Windows/Linux）打开命令面板，并运行 **Developer: Reload Window**。

## 查找错误消息

下表将消息和症状与对应的修复方法关联起来：

| 您看到的内容 | 前往位置 |
| - | - |
| 登录后出现 `API Error: 403 Request not allowed` | [登录后出现 403 Forbidden](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#403-forbidden-after-login) |
| `Not logged in · Please run /login` | [聊天面板要求您登录](#the-panel-asks-you-to-sign-in) |
| 您已经登录后又被要求再次登录 | [未登录或令牌已过期](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#not-logged-in-or-token-expired) |
| 以 `managed by your organization and must be completed in the terminal.` 结尾的消息 | [登录 Claude apps 网关](https://code.claude.com/docs/zh-CN/vs-code.md#sign-in-to-a-claude-apps-gateway) |
| 云服务提供商凭据在终端中可用，但在 VS Code 扩展中不可用 | [Bedrock、Agent Platform 或 Foundry 凭据未加载](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#bedrock-agent-platform-or-foundry-credentials-not-loading) |
| `SSL certificate verification failed` 或 `Self-signed certificate detected` | [SSL 证书错误](https://code.claude.com/docs/zh-CN/errors.md#ssl-certificate-errors) |
| `Claude Code process exited with code 1` 或其他代码 | [Claude Code process exited with code N](https://code.claude.com/docs/zh-CN/errors.md#claude-code-process-exited-with-code-n) |
| `Claude Code didn’t finish starting in time` / `Claude Code did not finish starting` / `Subprocess initialization did not complete within 60000ms` | [Subprocess initialization did not complete within 60000ms](https://code.claude.com/docs/zh-CN/errors.md#subprocess-initialization-did-not-complete-within-60000ms) |
| `Could not locate the Claude CLI on PATH` | [Could not locate the Claude CLI on PATH](https://code.claude.com/docs/zh-CN/errors.md#could-not-locate-the-claude-cli-on-path) |
| `The connection to Claude Code ended. Your message may not have been processed` / `The connection to Claude Code ended before this message completed` | [The connection to Claude Code ended](https://code.claude.com/docs/zh-CN/errors.md#the-connection-to-claude-code-ended-before-this-message-completed) |
| `The Claude Code program for this computer, the <build> build, could not be found` / `Claude Code couldn’t start. The program for this computer, the <build> build, couldn’t be found` | [The Claude Code program for this computer could not be found](https://code.claude.com/docs/zh-CN/errors.md#the-claude-code-program-for-this-computer-could-not-be-found) |
| `Couldn’t set the model: Settings file is not valid JSON` / `Failed to set model: Settings file is not valid JSON` | [修复损坏的设置文件](https://code.claude.com/docs/zh-CN/settings.md#fix-a-broken-settings-file) |
| 发送消息时出现关于已移除不可见字符的通知 | 消息未发送。清理后的文本已放回输入框。请参阅[提示词中的不可见字符](https://code.claude.com/docs/zh-CN/interactive-mode.md#invisible-characters-in-prompts) |
| `Removed 3 invisible characters from the pasted text` 或其他数量 | 文本已输入，但不含这些字符。请参阅[提示词中的不可见字符](https://code.claude.com/docs/zh-CN/interactive-mode.md#invisible-characters-in-prompts) |
| Remote Control 连接后出现 `The usage fix wasn’t fully sent. Open usage and try again.` | [断开 Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md#check-connection-status)，然后重试 |
| `Claude Code couldn’t load` | [聊天面板为空白或无法加载](#the-chat-panel-is-blank-or-couldn’t-load) |
| `This session is still open somewhere else` | [对话仍在其他位置打开](#the-conversation-is-still-open-somewhere-else) |
| `was not reopened` / `Something went wrong` | [对话卡住或未重新打开](#a-conversation-was-not-reopened) |
| 在代理后出现 `Dictation error:` / `Couldn’t load cloud sessions` / `Cloud sessions could not be loaded` | [在检查 TLS 的代理后听写或 Cloud 标签页失败](#dictation-or-the-web-tab-fails-behind-a-tls-inspecting-proxy) |
| `Feedback is turned off by your organization's policy or this environment's settings.` | [反馈已关闭](#feedback-is-turned-off) |
| 在 VS Code 的集成终端中找不到 `claude` | [在 VS Code 中运行 Claude Code CLI](https://code.claude.com/docs/zh-CN/vs-code-settings.md#run-cli-in-vs-code) |

## 缺少按钮或命令

如果找不到某个按钮或命令，请检查它是否需要 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)，或者是否[随该设置而变化](https://code.claude.com/docs/zh-CN/vs-code-settings.md#differences-with-new-look-off)。此外，请在扩展视图中更新 VS Code 扩展，因为各项功能和[命令](https://code.claude.com/docs/zh-CN/vs-code-settings.md#vs-code-commands-and-shortcuts)都有最低版本要求。扩展的版本号与其捆绑的 Claude Code 版本一致。

## 修复安装、启动和登录问题

这些问题可能导致您无法安装 VS Code 扩展、打开[聊天面板](https://code.claude.com/docs/zh-CN/vs-code-guide.md#use-the-chat-panel)或开始对话。

### 无法安装 VS Code 扩展

如果[安装链接](https://code.claude.com/docs/zh-CN/vs-code.md#install-the-extension)无法打开编辑器，请在浏览器询问时允许其打开。您也可以在编辑器中按 `Cmd+Shift+X`（Mac）或 `Ctrl+Shift+X`（Windows/Linux），然后搜索"Claude Code"。

如果未列出 Claude Code 扩展，请从 [Open VSX](https://open-vsx.org/extension/Anthropic/claude-code) 下载适用于您平台的 `.vsix` 文件。然后从命令面板运行 **Extensions: Install from VSIX**。

### 看不到 Claude 图标

如果在编辑器右上角或左侧活动栏中看不到 [Claude 图标](https://code.claude.com/docs/zh-CN/vs-code.md#get-started)，请尝试以下检查：

* **打开一个文件**：编辑器中的图标会在打开文件时显示
* **检查工作区信任**：VS Code 扩展在[受限模式](https://code.visualstudio.com/docs/editor/workspace-trust)下无法工作。如果您信任该文件夹，请从命令面板运行 **Workspaces: Manage Workspace Trust**。
* **检查 VS Code 版本**：打开 VS Code 的 **About** 对话框，确认版本为 1.94.0 或更高
* **检查冲突**：暂时关闭其他 AI 扩展

您也可以[从状态栏或命令面板打开聊天面板](https://code.claude.com/docs/zh-CN/vs-code-guide.md#other-ways-to-open-claude-code)。

### 聊天面板为空白或无法加载

如果聊天面板打开后为空，请将 VS Code 扩展更新到 v2.1.309 或更高版本，并从命令面板运行 **Developer: Reload Window**。如果随后看到 `Claude Code couldn’t load` 通知，请尝试通知中的步骤。

如果聊天面板仍无法加载，请从命令面板运行 **Claude Code: Show Logs** 并复制日志。删除其中的任何隐私信息，然后在公共跟踪器上[报告该问题](https://github.com/anthropics/claude-code/issues)。

### 聊天面板要求您登录

意外的登录请求在以下每种情况下有不同的修复方法：

* **您看到 `Not logged in · Please run /login`**：在自动打开的界面上登录。如果没有打开任何界面，请从命令面板运行 **Developer: Reload Window**。
* **您在 shell 中设置了 `ANTHROPIC_API_KEY`**：使用您的 Claude 账户登录。如需改用该密钥，请按以下步骤操作：
  1. 安装[独立 CLI](https://code.claude.com/docs/zh-CN/setup.md)。
  2. 在该 shell 中运行 `claude` 并[批准该密钥](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence)。
  3. 退出 VS Code，然后在该 shell 中使用 `code .` 启动它，使其继承该变量。

### Claude 没有响应

如果 Claude 没有回复提示词，请安装[独立 CLI](https://code.claude.com/docs/zh-CN/setup.md)，并在终端中运行 `claude` 以查找更详细的错误。然后[报告问题](#report-a-problem)。

## 修复会话问题

这些问题会在您恢复对话、重新加载窗口或运行[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)时出现。如果找不到某个对话，请参阅[查找丢失的会话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#find-a-missing-session)。

### 对话仍在其他位置打开

如果在输入框的位置看到 `This session is still open somewhere else`，说明另一个 Claude Code 进程已打开该对话。在两个位置使用同一个对话可能会导致其消息混乱，因此在点击 **Open here anyway** 之前，请确保另一个进程已结束：

* **您在其他位置打开了它**：在运行 `claude` 的终端中退出它，或者在另一个 VS Code 窗口中关闭该对话。
* **您没有在其他位置打开任何内容**：等待大约 10 分钟。VS Code 扩展重启之前的进程通常会在这段时间内结束。

### 恢复的对话一开始是空白的

当您[恢复过去的对话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-past-conversations)，或者某个对话[在重新加载后恢复](https://code.claude.com/docs/zh-CN/vs-code-guide.md#continue-conversations-after-a-reload)时，在该对话的 Claude Code 进程启动期间，其消息可能一直为空白。大约一秒后，空白区域中会出现 `Waiting for your plugins…` 或 `Starting Claude Code…`。

请等待消息出现。消息会在进程就绪后出现；如果启动时间更长，则会在 20 秒后出现。

### 对话卡住或未重新打开

如果在重新加载后的通知中看到 `was not reopened`，说明该对话连续两次未能完成打开，因此打开了一个新的聊天。该对话本身没有变化。要重试，请点击 **Open it anyway**。

如果在对话加载时聊天面板卡住或显示 `Something went wrong`，请从命令面板运行 **Developer: Reload Window**。在 VS Code 扩展 2.1.301 或更高版本中，对话加载失败两次后会打开一个新的聊天。

### 恢复后计划模式已关闭

如果恢复对话后[计划模式](https://code.claude.com/docs/zh-CN/vs-code-guide.md#review-a-plan)已关闭，而您想继续制定计划，请在发送下一条消息之前将[权限模式切换](https://code.claude.com/docs/zh-CN/vs-code-guide.md#switch-permission-modes)为 **Plan**。

当您恢复的对话以计划模式结束时，Claude Code 会恢复计划模式。需要 Claude Code v2.1.246 或更高版本。在以下情况下，只有当您是在 VS Code 扩展 2.1.335 或更高版本中切换到计划模式时，Claude Code 才会恢复计划模式：

* 扩展根据 `claudeCode.initialPermissionMode` 设置或您在之前对话中选择的权限模式来[选择初始权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)
* 您配置了 `claudeCode.claudeProcessWrapper` 设置
* 某条[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)移除了 [`ExitPlanMode`](https://code.claude.com/docs/zh-CN/tools-reference) 工具
* [`permissions.denyInsteadOfPrompting`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-denyinsteadofprompting) 设置已开启

### 子代理下缺少 Run in background

当 Claude 开始等待它从主对话中派生的[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#run-subagents-in-foreground-or-background)时，您会立即看到 **Run in background** 操作。在命令下，该操作会在大约两秒后出现。

在 VS Code 中，默认情况下大多数子代理不会显示此操作。要了解某个子代理为何不显示，请在 [Agent 地图](https://code.claude.com/docs/zh-CN/vs-code-guide.md#monitor-background-processes)中查看它是从哪个 Agent 分支出来的：

* **主 Agent**：该子代理是在后台启动的，因此 Claude 不会等待它，您可以照常继续工作。如果希望 Claude 等待子代理，请参阅[让 Claude 等待子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#let-claude-wait-for-a-subagent)。
* **另一个子代理**：该操作仅对主 Agent 派生的子代理显示。要提前结束[嵌套子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#let-subagents-spawn-their-own-subagents)，请在地图中点击其所在行，然后点击其卡片上的 **Stop agent**。之后，正在等待它的子代理会继续运行。

## Claude 看不到您的终端命令或打开的标签页

如果 Claude 无法从聊天面板[看到您的终端命令或打开的标签页](https://code.claude.com/docs/zh-CN/vs-code-guide.md#let-claude-read-your-terminal-commands-and-open-tabs)，请检查以下常见原因：

* **没有 shell 集成**：Claude 通过 VS Code 的 [shell 集成](https://code.visualstudio.com/docs/terminal/shell-integration)查找命令，而命令提示符以及默认执行策略下的 Windows PowerShell 中不提供该功能。对于没有 shell 集成的终端，请[使用 `@terminal` 包含输出](https://code.claude.com/docs/zh-CN/vs-code-guide#add-context-to-a-prompt)。
* **Attach Open File 已关闭**：当 [Attach Open File 设置](https://code.claude.com/docs/zh-CN/vs-code-guide.md#keep-your-selection-and-open-file-out-of-your-messages)关闭时，Claude 无法列出您的标签页
* **您使用第三方提供商或关闭了遥测**：在 Amazon Bedrock 以及[其他跳过功能标志的会话](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)中，终端和标签页访问不可用
* **设置了进程包装器**：当您设置了 [`claudeProcessWrapper` 扩展设置](https://code.claude.com/docs/zh-CN/vs-code-settings#startup-settings)时，终端和标签页访问不可用

## 修复快捷键

当操作系统或 Claude Code 已经占用某个快捷键的按键时，该快捷键可能会失效。

### 在 macOS 上 Cmd+Esc 没有反应

在 macOS Tahoe 及更高版本中，系统的 Game Overlay 默认使用 `Cmd+Esc`，因此 VS Code 无法接收到它。要释放该快捷键，请前往 **System Settings > Keyboard > Keyboard Shortcuts > Game Controllers**，并取消勾选 **Game Overlay**。

或者，将 VS Code 扩展重新绑定到其他按键：打开 VS Code [键盘快捷方式编辑器](https://code.visualstudio.com/docs/configure/keybindings)（`Cmd+K Cmd+S`），搜索 `Claude Code: Focus Input`，并分配新的快捷键。如果该命令在结果中出现多次，请为每一行分配相同的快捷键。

### Ctrl+J 在输入框中添加新行

要阻止 `Ctrl+J` 添加新行，请在 `~/.claude/keybindings.json` 中[取消绑定该按键](https://code.claude.com/docs/zh-CN/keybindings.md#unbind-default-shortcuts)，然后从命令面板运行 **Developer: Reload Window**。需要 VS Code 扩展 2.1.309 或更高版本。如果您设置了 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars) 变量，则 `keybindings.json` 位于该目录中。

如果您已有该文件，请将 `"ctrl+j": null` 这一行添加到 `context` 字段为 `Chat` 的条目的 `bindings` 对象中。如果文件中没有 `Chat` 条目，请添加一个。

以下示例是一个取消绑定 `Ctrl+J` 的完整 `keybindings.json` 文件：

```json theme={null}
{
  "bindings": [
    {
      "context": "Chat",
      "bindings": {
        "ctrl+j": null
      }
    }
  ]
}
```

如果 `Ctrl+J` 仍会添加新行，请运行 **Claude Code: Show Logs**。如果日志中包含 `Ctrl+J in the chat input still inserts a newline`，请修复该消息指出的问题。

## 在检查 TLS 的代理后听写或 Cloud 标签页失败

如果您网络中的代理会检查 TLS 流量，那么在 Claude Code 信任该代理的证书之前，[语音听写](https://code.claude.com/docs/zh-CN/voice-dictation.md)和 [**Cloud** 标签页](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-cloud-sessions-from-claude-ai)可能会失败。您会看到如下消息：

* **听写**：`Dictation error: Couldn’t connect to the speech service`，在较早版本中为 `Dictation error: WebSocket error:`。要确认原因，请从命令面板运行 **Claude Code: Show Logs**。检查最新的 `WebSocket error` 行中是否有证书错误，例如 `unable to get local issuer certificate`。
* **Cloud 标签页**：`Couldn’t load cloud sessions`、`Cloud sessions could not be loaded` 或 `Cloud sessions could not be read right now`。您可能还会看到 `Your organization's policy could not be checked`。较早版本显示 `Remote server is not connected`。
* **扩展日志**（由 **Claude Code: Show Logs** 打开）：`an authority that Claude Code does not trust`

要信任该证书，请在 VS Code 扩展 2.1.307 或更高版本中按照以下步骤操作：

**1. 获取证书**

向您的 IT 团队索取代理的根 CA 证书（PEM 文件）。

**2. 让 Claude Code 指向该证书**

在 `~/.claude/settings.json` 的 `env` 块中，将 [`NODE_EXTRA_CA_CERTS`](https://code.claude.com/docs/zh-CN/network-config#custom-ca-certificates) 变量设置为该文件的完整路径，不要使用 `~`。在 Windows 上，请将每个反斜杠写成两个，例如 `C:\\certs\\example-ca.pem`。

如果您的窗口连接到 WSL、SSH 主机或开发容器，请将证书文件和该设置放在对应的系统上。

```json ~/.claude/settings.json theme={null}
{
  "env": {
    "NODE_EXTRA_CA_CERTS": "/etc/ssl/certs/example-ca.pem"
  }
}
```

**3. 重试**

运行 **Developer: Reload Window**，然后开始录音或打开 [**Cloud** 标签页](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-cloud-sessions-from-claude-ai)。如果出现 **Reconnect**，请点击它。

如果错误再次出现，请运行 **Claude Code: Show Logs** 并搜索 `NODE_EXTRA_CA_CERTS`。如果 Claude Code 无法使用该证书文件，匹配的行会给出原因。

## 回复中的数学公式显示为代码而不是公式

如果回复中显示的是 `\frac{a}{b}` 之类的 LaTeX 代码而不是公式，请检查 VS Code 扩展是否为 2.1.301 或更高版本。然后让 Claude 将该公式单独作为 `$$` 块重新发送。

## 卸载后 VS Code 扩展又出现了

当 VS Code 正在运行时，如果您在外部终端中运行 `/ide`，[Claude Code CLI](https://code.claude.com/docs/zh-CN/vs-code-settings.md#run-cli-in-vs-code) 会重新安装 VS Code 扩展。在 v2.1.318 之前，在集成终端中启动 `claude` 也会重新安装该扩展。

要阻止 CLI 重新安装扩展，请在 `~/.claude.json` 中将 [`autoInstallIdeExtension`](https://code.claude.com/docs/zh-CN/settings-reference#autoinstallideextension) 键设置为 `false`，然后再次[卸载扩展](https://code.claude.com/docs/zh-CN/vs-code-settings.md#uninstall-the-extension)。

## 卸载 VS Code 扩展后删除数据

卸载扩展后，Claude Code 的数据仍会保留在您的计算机上，包括：

* `~/.claude/projects` 中的会话，CLI 也会读取这些会话。要删除某个项目的会话及相关本地数据，请运行 [`claude purge`](https://code.claude.com/docs/zh-CN/claude-directory#clear-local-data)，这需要[独立 CLI](https://code.claude.com/docs/zh-CN/setup.md)。
* `~/.claude/settings.json` 中的设置，CLI 也会读取这些设置。要删除某个设置项，请从该文件中删除其键。
* VS Code 用户设置中的 `claudeCode.*` 设置。要删除它们，请从命令面板运行 **Preferences: Open User Settings (JSON)**，并删除 `claudeCode.*` 行。
* 您保存的[登录信息](https://code.claude.com/docs/zh-CN/authentication.md#credential-management)，CLI 也会使用它。要删除它，请在卸载前在输入框中输入 `/logout`，或者随时从独立 CLI 运行 `claude auth logout`。注销时，您还会失去已保存的 MCP 服务器登录信息和插件密钥。

要删除您的[书签](https://code.claude.com/docs/zh-CN/vs-code-guide.md#work-with-responses)以及每个会话已保存的权限模式，请删除您所在平台上该扩展的存储目录。

以下命令会删除本地 VS Code 窗口对应的目录：

> [tab] macOS
>
> ```bash theme={null}
> rm -rf ~/Library/"Application Support"/Code/User/globalStorage/anthropic.claude-code
> ```

> [tab] Linux
>
> ```bash theme={null}
> rm -rf ~/.config/Code/User/globalStorage/anthropic.claude-code
> ```

> [tab] Windows PowerShell
>
> ```powershell theme={null}
> Remove-Item -Recurse -Force "$env:APPDATA\Code\User\globalStorage\anthropic.claude-code"
> ```

## 报告问题

要报告错误，请在输入框中点击 `/`，然后在[命令菜单](https://code.claude.com/docs/zh-CN/vs-code-settings.md#command-menu)中点击 **Report a problem**。您也可以输入 `/bug` 或 `/feedback`，并附上可选的描述来预填报告。当您提交报告且通过第一方连接登录 Anthropic 时，Claude Code 会将报告发送给 Anthropic。需要 Claude Code v2.1.229 或更高版本。

在使用第三方提供商或没有 Anthropic 凭据的情况下，不会发送任何内容。报告对话框会在您填写之前说明这一点。提交会将报告保存为[位于 `~/.claude/feedback-bundles/` 下的本地归档](https://code.claude.com/docs/zh-CN/data-usage#telemetry-services)，其中已知的 API 密钥和令牌模式会被脱敏。将报告保存在您的计算机上需要 Claude Code v2.1.284 或更高版本。请将该归档发送给您的 Anthropic 客户代表，或将其附加到支持请求中。

### 反馈已关闭

如果您组织的策略关闭了产品反馈，**Report a problem** 将不会出现在[命令菜单](https://code.claude.com/docs/zh-CN/vs-code-settings.md#command-menu)中。`/bug` 和 `/feedback` 命令会显示 `Feedback is turned off by your organization's policy or this environment's settings.` 通知，而不是打开报告。在 Claude Code v2.1.284 或更高版本中，如果您设置了 `DISABLE_FEEDBACK_COMMAND` 或 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 环境变量，反馈也会被关闭，打开报告时会改为显示该通知。

## 相关资源

* [安装和登录故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md)：安装和登录错误
* [错误参考](https://code.claude.com/docs/zh-CN/errors.md)：其他错误消息
* [GitHub issues](https://github.com/anthropics/claude-code/issues)：搜索或提交错误报告
