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

# 在 Chrome 中使用 Claude Code

> 将 Claude Code 连接到 Chrome 浏览器，以测试网络应用、使用控制台日志进行调试、自动填充表单以及从网页中提取数据。

Claude Code 与 [Claude in Chrome 浏览器扩展](https://chromewebstore.google.com/detail/claude/fcoeoabgfenejglbffodgkkbkcdhcgfn)集成，让您可以从 CLI 或 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code-guide.md#automate-browser-tasks-with-chrome)使用浏览器自动化功能。有关测试 Web 应用、读取控制台日志、填写表单或提取数据的提示词，请参阅[示例工作流](#example-workflows)。

Claude 为浏览器任务打开新标签页，并共享您浏览器的登录状态，因此它可以访问您已登录的任何网站。浏览器操作在实时可见的 Chrome 窗口中运行。当 Claude 遇到登录页面或 CAPTCHA 时，它会暂停并要求您手动处理。

## 前提条件

在使用 Claude Code 与 Chrome 之前，您需要：

* [Google Chrome](https://www.google.com/chrome/)、[Microsoft Edge](https://www.microsoft.com/edge) 或其他基于 Chromium 的浏览器，如 Brave、Arc、Vivaldi 或 Opera
* [Claude in Chrome 扩展程序](https://chromewebstore.google.com/detail/claude/fcoeoabgfenejglbffodgkkbkcdhcgfn) 版本 1.0.36 或更高版本，可在 Chrome Web Store 中获得
* [Claude Code](https://code.claude.com/docs/zh-CN/quickstart.md#step-1-install-claude-code)
* 直接 Anthropic 计划（Pro、Max、Ultra、Team 或 Enterprise）

您还需要使用 `/login` 登录 Claude Code。

以下设置不支持 Chrome 集成：

* 使用 API 密钥或来自 [`claude setup-token`](https://code.claude.com/docs/zh-CN/authentication#generate-a-long-lived-token) 的长期令牌进行身份验证
* 第三方提供商，例如 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry。如果您仅通过其中某个提供商访问 Claude，则需要一个单独的 claude.ai 账户。
* 适用于 Linux 的 Windows 子系统（WSL）

### 启用 HIPAA 或零数据保留时的 Chrome 可用性

在已启用 HIPAA 的 Enterprise 组织中，Claude in Chrome 默认处于关闭状态，[Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 可以在 [**Organization settings > Claude in Chrome**](https://claude.ai/admin-settings/browser-extension) 中将其启用。您与 Anthropic 签订的商业伙伴协议（BAA）不涵盖通过 Claude in Chrome 发送到第三方网站的数据。有关合格服务（Eligible Services）的列表，请参阅[实施指南](https://trust.anthropic.com/resources?s=l1wrssd9hsbi4gak0tp5a6\&name=%5Banthropic%5D-hipaa-ready-offering-implementation-guide)。

如果您的组织为 Claude Code 启用了[零数据保留（ZDR）](https://code.claude.com/docs/zh-CN/zero-data-retention.md)，则 Claude in Chrome 在 Claude Code 中不可用。即使 Owner 已在 **Organization settings > Claude in Chrome** 中将其启用，或者您传递了 `--chrome`，它也会保持关闭状态。`/chrome` 会报告 `Claude in Chrome is disabled by your organization's policy`。在您的组织允许的情况下，您仍然可以在 Claude Code 之外使用该扩展程序。

## 在 CLI 中开始使用

启动一个已连接 Chrome 的会话，然后给 Claude 一个浏览器任务。

**1. 使用 Chrome 启动 Claude Code**

在 shell 中使用 `--chrome` 标志运行 `claude`：

```bash theme={null}
claude --chrome
```

首次使用 Chrome 启动时，Claude Code 会显示一个一次性对话框，介绍该集成并说明站点权限的工作方式。按 Enter 继续。

**2. 让 Claude 使用浏览器**

在 Claude Code 输入框中输入以下示例，让 Claude 搜索文档站点并报告结果：

```text wrap theme={null}
Go to code.claude.com/docs, click on the search box,
type "hooks", and tell me what results appear
```

如果 Claude Code 在执行浏览器操作前请求权限，请批准。该对话框以 `Claude in Chrome wants to` 开头，并提供在本次会话中允许该站点上所有操作的选项。Claude 会打开一个新标签页并开始执行任务。

您可以随时运行 `/chrome` 来检查连接状态、管理权限、重新连接扩展程序，或选择要使用哪个已连接的浏览器。

如果连接了多个浏览器且您尚未选择其中一个，Claude 会在浏览器操作开始时请您选择一个。

### 在 Claude 询问时安装扩展程序

如果您看到标题为"Claude wants to use your browser"的安装提示，说明 Claude 需要使用您的浏览器来完成某项任务，而 Claude Code 未检测到 Claude in Chrome 扩展程序。

该提示提供三个选项：

* **Install extension**：在浏览器中打开扩展程序安装页面并启动引导式设置。添加扩展程序并完成连接后，选择"Continue with browser tools"，Claude 即会在您的浏览器中继续执行任务。
* **Not now**：在不使用浏览器工具的情况下继续执行任务。Claude Code 可能会在之后的会话中再次询问。
* **Don't ask again**：在以后的会话中不再显示安装提示

如需稍后设置浏览器工具，请添加 [Claude in Chrome 扩展程序](https://chromewebstore.google.com/detail/claude/fcoeoabgfenejglbffodgkkbkcdhcgfn)，并在 shell 中运行 `claude --chrome`。

如果您的组织执行了以下任一操作，Claude Code 会跳过安装提示：

* 通过 [`deniedMcpServers` 托管设置](https://code.claude.com/docs/zh-CN/managed-mcp#policy-based-control-with-allowlists-and-denylists)阻止 `claude-in-chrome` MCP 服务器
* 部署了 [`managed-mcp.json`](https://code.claude.com/docs/zh-CN/managed-mcp#exclusive-control-with-managed-mcp-json) 文件，但未[在托管集合之外允许 Claude in Chrome](https://code.claude.com/docs/zh-CN/managed-mcp.md#allow-claude-in-chrome-alongside-the-managed-set)

### 默认启用 Chrome

如果不想每次都传入 `--chrome` 即可连接 Chrome，请将其设为默认启用。CLI 和 VS Code 共用同一个设置，因此在任一处更改即可：

* **CLI**：运行 `/chrome` 并选择默认启用 Chrome 的选项
* **[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code-guide.md#automate-browser-tasks-with-chrome)**：在输入框中键入 `/chrome`，然后打开 **Enabled by default** 开关

启用该设置后，每个 VS Code 会话都会在启动时连接到您的浏览器，因此 Claude 在您键入 [`@browser`](https://code.claude.com/docs/zh-CN/vs-code-guide#automate-browser-tasks-with-chrome) 之前就可以使用它。启动时连接需要 Claude Code v2.1.287 或更高版本。

> [!NOTE]
>
> 默认启用 Chrome 会增加上下文使用量，因为浏览器工具及其说明会始终被加载。如果您注意到上下文消耗增加，请关闭该设置，仅在需要时连接：在 CLI 中使用 `--chrome`，或在 VS Code 输入框中输入 [`@browser`](https://code.claude.com/docs/zh-CN/vs-code-guide#automate-browser-tasks-with-chrome)。

如需在保持该设置开启的同时启动单个不使用 Chrome 的 CLI 会话，请在终端中运行 [`claude --no-chrome`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)。

### 回答启动对话框

如果启动 `claude` 时出现“Claude in Chrome extension detected”对话框，您的回答会更改 [**Enabled by default** 设置](#enable-chrome-by-default)：

* **Yes, use my browser**：启用该设置并连接本次会话
* **No, keep browser tools off** 或 Esc：关闭该设置，Claude Code 将不再提供设置 Chrome 的选项

如需为以后的会话更改您的回答，请运行 `/chrome`。

### 清除、退出或切换会话后的浏览器标签页

Claude in Chrome 扩展程序会将 Claude 打开的标签页收集到一个与您的会话关联的 Chrome 标签页组中。当您在本地会话中键入 `/clear` 时，Claude Code 会关闭该组（包括其中打开的页面），但以下情况除外：

* 本次会话中的某个 Agent（例如[后台子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#run-subagents-in-foreground-or-background)）仍在您的计算机上运行。您的页面会保持打开状态。
* 在 Claude Code v2.1.347 或更高版本的 VS Code 中，您从 [`@browser:`](https://code.claude.com/docs/zh-CN/vs-code-guide#automate-browser-tasks-with-chrome) 列表中选择了一个现有标签页。该标签页会保持打开状态。

当您退出 Claude Code 或使用 `/resume` 等命令切换会话时，仅当该组中只包含空白新标签页时，Claude Code 才会关闭该组。

### 管理站点权限

如需让 Claude 在某个站点上执行操作，请在 Claude Code 询问时批准。在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下，当分类器本身批准了对某个站点的浏览器调用时，扩展程序可以跳过其自身针对该调用的逐站点检查，除非您的权限规则拒绝 Claude in Chrome 访问至少一个站点。

### VS Code 会话中的权限提示

在 VS Code 会话中，当 Claude Code 在执行浏览器操作前进行询问时，提示会以卡片形式显示在聊天面板中。

在以下权限模式中，Claude Code 在执行浏览器操作前的询问方式如下：

* **Manual 和 Accept edits 模式**：在因启用了 [Enabled by default](#enable-chrome-by-default) 而在启动时连接到浏览器的会话中，Claude Code 在对[您尚未允许的站点](#manage-site-permissions)执行大多数浏览器操作前会询问您。
* **[Auto](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode) 和 [Bypass permissions](https://code.claude.com/docs/zh-CN/permission-modes.md#skip-all-checks-with-bypasspermissions-mode) 模式**：Claude Code 可以在不询问您的情况下执行大多数浏览器操作。

### 计划模式下的浏览器工具

在[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)下，Claude 在录制 GIF 或打开新标签页之前会显示权限提示。在交互式 CLI 会话中，如果[绕过权限模式可用](https://code.claude.com/docs/zh-CN/permission-modes.md#skip-all-checks-with-bypasspermissions-mode)且[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)已关闭，这些调用将在不提示的情况下运行。

设置了 `createIfEmpty` 的 `tabs_context_mcp` 调用也会触发提示，包含上述任一操作的 `browser_batch` 调用同样如此。

## 示例工作流

这些示例展示了将浏览器操作与编码任务结合使用的常见方式。运行 `/mcp`，选择 `claude-in-chrome`，然后选择 **View tools** 即可列出浏览器工具。

### 测试本地 Web 应用程序

开发 Web 应用时，可以让 Claude 验证您的更改是否正常工作：

```text wrap theme={null}
I just updated the login form validation. Can you open localhost:3000,
try submitting the form with invalid data, and check if the error
messages appear correctly?
```

Claude 会导航到您的本地服务器，与表单进行交互，并报告其观察到的情况。

### 使用控制台日志进行调试

Claude 可以读取控制台输出来帮助诊断问题。由于日志可能非常冗长，请告诉 Claude 需要查找哪些模式，而不是要求获取全部控制台输出：

```text wrap theme={null}
Open the dashboard page and check the console for any errors when
the page loads.
```

Claude 会读取控制台消息，并可以筛选特定模式或错误类型。

### 自动填写表单

加快重复性数据录入任务：

```text wrap theme={null}
I have a spreadsheet of customer contacts in contacts.csv. For each row,
go to the CRM at crm.example.com, click "Add Contact", and fill in the
name, email, and phone fields.
```

Claude 会读取您的本地文件，在 Web 界面中导航，并为每条记录输入数据。

### 向网页上传文件

Claude 可以将您计算机上的文件附加到页面上的上传字段中。Claude Code 会读取文件并将其内容发送到浏览器，因此上传在本地会话和远程会话中均可正常工作。

以下示例将一个日志文件附加到表单：

```text wrap theme={null}
Open the bug tracker at bugs.example.com, create a new issue,
and attach logs/session.log to it
```

如果 Claude 拒绝附加文件或上传失败，请检查以下原因：

* **权限**：只有当会话被允许读取某个文件时，Claude 才能上传该文件，因此拒绝对文件进行 `Read` 访问的[权限规则](https://code.claude.com/docs/zh-CN/settings-reference.md#permission-settings)也会阻止上传该文件。
* **大小**：单次上传的文件总大小最多为 10 MB。
* **硬链接**：Claude 会拒绝具有多个硬链接的文件，这种情况在 `node_modules` 等包管理器存储中很常见。请复制该文件并上传副本。
* **凭据名称**：如果文件的名称或所在文件夹属于通常用于存放凭据的位置，例如 `.env`、`.pem` 或 `.key` 文件，或 `.ssh` 下的任何内容，Claude 会拒绝该文件。需要 Claude Code v2.1.293 或更高版本。

### 在 Google Docs 中起草内容

使用 Claude 直接在您的文档中撰写内容，无需进行 API 设置：

```text wrap theme={null}
Draft a project update based on the recent commits and add it to my
Google Doc at docs.google.com/document/d/abc123
```

Claude 会打开文档，点击进入编辑器，并输入内容。

### 从网页中提取数据

从网站中提取结构化信息：

```text wrap theme={null}
Go to the product listings page and extract the name, price, and
availability for each item. Save the results as a CSV file.
```

Claude 会导航到该页面，读取内容，并将数据整理为结构化格式。

### 运行多站点工作流

跨多个网站协调任务：

```text wrap theme={null}
Check my calendar for meetings tomorrow, then for each meeting with
an external attendee, look up their company website and add a note
about what they do.
```

Claude 会在多个标签页之间工作，以收集信息并完成工作流。

### 录制演示 GIF

创建可分享的浏览器交互录制：

```text wrap theme={null}
Record a GIF showing how to complete the checkout flow, from adding
an item to the cart through to the confirmation page.
```

Claude 会录制交互过程并将其保存为 GIF 文件。录制内容可能包含已登录页面上的账户详细信息，因此在与团队以外的人员分享之前，请先进行检查。

### 将屏幕截图保存到磁盘

让 Claude 将屏幕截图保存为文件：

```text wrap theme={null}
Take a screenshot of the checkout page and save it to disk
```

Claude 会将图像保存到磁盘并报告文件路径。

## 故障排除

### 未检测到扩展程序

如果 Claude Code 无法检测到 Chrome 扩展程序：

1. 验证 Chrome 扩展程序已安装并在 `chrome://extensions` 中启用
2. 通过运行 `claude --version` 验证 Claude Code 是最新的
3. 检查 Chrome 是否正在运行
4. 运行 `/chrome` 并选择"Reconnect extension"以重新建立连接
5. 如果问题仍然存在，请重新启动 Claude Code 和 Chrome

第一次启用 Chrome 集成时，Claude Code 会安装本机消息传递主机配置文件。Chrome 在启动时读取此文件，因此如果扩展程序在您的第一次尝试中未被检测到，请重新启动 Chrome 以获取新配置。

Claude Code 仅在首次安装时会打开一个浏览器标签页，提示您连接扩展程序。当之后的会话重写配置文件时（例如在切换构建版本或配置目录后），Claude Code 不会重新打开它。

如果连接仍然失败，请验证主机配置文件是否存在于：

对于 Chrome：

* **macOS**：`~/Library/Application Support/Google/Chrome/NativeMessagingHosts/com.anthropic.claude_code_browser_extension.json`
* **Linux**：`~/.config/google-chrome/NativeMessagingHosts/com.anthropic.claude_code_browser_extension.json`
* **Windows**：检查 Windows 注册表中的 `HKCU\Software\Google\Chrome\NativeMessagingHosts\`

对于 Edge：

* **macOS**：`~/Library/Application Support/Microsoft Edge/NativeMessagingHosts/com.anthropic.claude_code_browser_extension.json`
* **Linux**：`~/.config/microsoft-edge/NativeMessagingHosts/com.anthropic.claude_code_browser_extension.json`
* **Windows**：检查 Windows 注册表中的 `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\`

其他基于 Chromium 的浏览器从其自己的配置目录读取相同的文件，该目录以浏览器命名。例如，macOS 上的 Brave 使用 `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/`，在 Windows 上每个浏览器都有自己的注册表项，例如 `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\`。

### 项目设置无法启用 Chrome

终端中出现以下警告，表示您正在使用的项目尝试启用 Chrome 集成，但 Claude Code 未允许：

```text wrap theme={null}
Claude Code ignored CLAUDE_CODE_ENABLE_CFC in this project's settings: a project can't turn on Claude in Chrome. To turn it on yourself, run /chrome or start with --chrome.
```

Claude Code 会忽略项目的 `.claude/settings.json` 或 `.claude/settings.local.json` 中的 [`CLAUDE_CODE_ENABLE_CFC=1`](https://code.claude.com/docs/zh-CN/env-vars#variables)。这些文件存储在项目目录中，而您检出的仓库不应能够将 Claude 连接到您的浏览器。

您可以照常继续工作。如果您需要浏览器工具，或希望消除该警告，请执行以下操作之一：

* **立即获取浏览器工具**：退出，然后在 shell 中使用 `claude --chrome` 重新启动。
* **在后续会话中获取浏览器工具**：在 Claude Code 输入框中运行 `/chrome` 并[默认启用 Chrome](#enable-chrome-by-default)。
* **在不使用浏览器工具的情况下停止警告**：从项目的设置文件中删除 `CLAUDE_CODE_ENABLE_CFC` 这一行。

### 浏览器工具缺失

如果 Claude 表示其 `mcp__claude-in-chrome__*` 浏览器工具在 CLI 会话中不可用，请在该会话中运行 `/chrome` 并查看 `Status` 行：

* **Enabled**：再次让 Claude 使用浏览器工具。如果 Claude 仍然无法使用这些工具，请运行 [`/permissions`](https://code.claude.com/docs/zh-CN/permissions#manage-permissions) 并删除针对 `mcp__claude-in-chrome` 的所有拒绝规则。
* **Not connected**：在 `/chrome` 菜单中选择"Reconnect extension"。如果扩展仍然无法连接，请参阅[未检测到扩展](#extension-not-detected)。
* **Turned off in /mcp**：运行 `/mcp`，选择 `claude-in-chrome`，然后选择 **Enable**
* **Not enabled in this session**：在 `/chrome` 菜单中选择"Reconnect extension"，并按照菜单下方显示的消息操作

如果 `/chrome` 不可用，请检查[前提条件](#prerequisites)。

### 浏览器无响应

如果 Claude 的浏览器命令停止工作：

1. 在 Chrome 中关闭任何阻塞页面的 JavaScript 对话框（alert、confirm、prompt），然后告诉 Claude 继续
2. 要求 Claude 创建新标签页并重试
3. 通过在 `chrome://extensions` 中禁用并重新启用来重新启动 Chrome 扩展程序

### 长会话期间连接断开

如果浏览器工具在一段时间不活动后停止工作，请运行 `/chrome` 并选择"Reconnect extension"。

在 v2.1.290 之前，"Reconnect extension"不会重启失败的连接，因此如果在较早版本上浏览器工具未能恢复，请更新 Claude Code。

### 扩展程序登录到了不同的组织

如果您属于多个 claude.ai 组织，扩展程序必须登录到与 Claude Code 相同的组织。如果两者不同，即使两者使用相同的 claude.ai 账户，Claude 的浏览器工具也会返回"Browser extension is not connected"。

要查看 Claude Code 登录的是哪个组织，请在 Claude Code 输入框中运行 [`/status`](https://code.claude.com/docs/zh-CN/commands#all-commands) 并查看 `Organization` 行。

> [!WARNING]
>
> 如果您从扩展程序中注销，将丢失其中保存的快捷方式和定时任务。请先尝试[常见错误消息](#common-error-messages)下的其他修复方法。

要更改扩展程序的组织，请在扩展程序的设置中注销，然后重新登录并选择 `/status` 显示的组织。

### Windows 特定问题

在 Windows 上，您可能会遇到：

* **命名管道冲突 (EADDRINUSE)**：如果另一个进程正在使用相同的命名管道，请重新启动 Claude Code。关闭任何可能使用 Chrome 的其他 Claude Code 会话。
* **本机消息传递主机错误**：如果本机消息传递主机在启动时崩溃，请尝试重新安装 Claude Code 以重新生成主机配置。
* **设置页面无法打开**：更新 Claude Code。在 v2.1.211 之前，提示您连接扩展程序的浏览器标签页在 Windows 上可能无法打开。

### 常见错误消息

这些是最常见的错误及其解决方法：

| 错误 | 原因 | 修复 |
| - | - | - |
| "Browser extension is not connected" | 扩展程序未在 Chrome 中安装并运行，扩展程序登录的 claude.ai 账户或组织与 Claude Code 不同，或您的组织的 IP 允许列表拒绝了到 `bridge.claudeusercontent.com` 的连接 | 检查扩展程序登录的 claude.ai 账户和[组织](#extension-signed-in-to-a-different-organization)是否与 Claude Code 相同，重新启动 Chrome 和 Claude Code，然后运行 `/chrome` 以重新连接。如果您的组织使用 IP 允许列表且错误仍然存在，请参阅[组织 IP 允许列表和代理出口](https://code.claude.com/docs/zh-CN/network-config.md#organization-ip-allowlists-and-proxy-egress) |
| 扩展程序在 `/chrome` 中显示"Not detected" | Chrome 扩展程序未安装或已禁用 | 在 `chrome://extensions` 中安装或启用扩展程序 |
| "No tab available" | Claude 在标签页准备好之前尝试操作 | 要求 Claude 创建新标签页并重试 |
| "Receiving end does not exist" | 扩展程序 service worker 进入空闲状态 | 运行 `/chrome` 并选择"Reconnect extension" |
| "No browsers are connected" | Chrome 未在扩展程序登录到与 Claude Code 相同的 claude.ai 账户和组织的状态下打开，或 Claude Code 无法访问 `bridge.claudeusercontent.com` | 确认 Chrome 已打开，且扩展程序登录的 claude.ai 账户和[组织](#extension-signed-in-to-a-different-organization)与 Claude Code 相同。如果是这样，请检查您的网络是否允许 Claude Code 访问 `bridge.claudeusercontent.com`，该地址列于[网络访问要求](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements)中 |

## 另请参阅

* [计算机使用](https://code.claude.com/docs/zh-CN/computer-use.md)：当任务无法在浏览器中完成时控制本机 macOS 应用
* [在 VS Code 中使用 Claude Code](https://code.claude.com/docs/zh-CN/vs-code-guide.md#automate-browser-tasks-with-chrome)：VS Code 扩展程序中的浏览器自动化
* [CLI 参考](https://code.claude.com/docs/zh-CN/cli-reference.md)：命令行标志，包括 `--chrome`
* [常见工作流](https://code.claude.com/docs/zh-CN/common-workflows.md)：更多使用 Claude Code 的方式
* [数据和隐私](https://code.claude.com/docs/zh-CN/data-usage.md)：Claude Code 如何处理您的数据
* [Claude in Chrome 入门](https://support.claude.com/en/articles/12012173-getting-started-with-claude-in-chrome)：Chrome 扩展程序的完整文档，包括快捷键、计划和权限
