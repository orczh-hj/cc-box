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

# 选择权限模式

> 控制 Claude 在采取行动前是否需要征求您的同意。在 CLI 中使用 Shift+Tab 切换权限模式，在 VS Code 中使用模式指示器，或在 Desktop 中使用模式选择器。

权限模式设置 Claude 在会话中可以在不先询问您的情况下执行哪些操作。在 Manual 模式下，Claude Code 会在大多数编辑文件、运行 shell 命令或访问网络的操作前停止并询问您。在[自动模式](#eliminate-prompts-with-auto-mode)中，分类器模型会代替您审查操作；[分类器如何评估操作](#how-the-classifier-evaluates-actions)列出了它审查的操作以及哪些跳过它。

在 Claude Code v2.1.283 或更高版本中，自动模式是交互式终端和 VS Code 会话的内置起始权限模式。在早期版本中，它仅在 Pro、Max、Ultra 和 Team 计划上是内置的起始权限模式。[会话在哪个模式下启动](#which-mode-a-session-starts-in)涵盖了改变起始权限模式的使用入口和设置。您也可以随时更改正在运行的会话的权限模式。

## 可用的模式

每种模式在便利性和监督之间做出不同的权衡。下表显示了在您的计算机上，每种模式下 Claude 无需权限提示即可执行的操作。手动模式显示在其配置值 `default` 下。关于云端会话，请参阅[切换权限模式](#switch-permission-modes)。

| 模式 | 无需询问即可运行的内容 | 最适合 |
| :- | :- | :- |
| `default` | 工作目录内的文件读取以及[启动子代理](https://code.claude.com/docs/zh-CN/tools-reference.md#agent-tool-behavior)等操作 | 敏感工作，不熟悉的代码 |
| [`acceptEdits`](#auto-approve-file-edits-with-acceptedits-mode) | 读取、文件编辑和常见文件系统命令（`mkdir`、`touch`、`mv`、`cp` 等） | 迭代您正在审查的代码 |
| [`plan`](#analyze-before-you-edit-with-plan-mode) | 读取，加上由[自动模式](#eliminate-prompts-with-auto-mode)分类器审查并批准的命令 | 在更改代码库之前探索它 |
| [`auto`](#eliminate-prompts-with-auto-mode) | 一切，带有后台安全检查 | 长任务，减少提示疲劳 |
| [`dontAsk`](#allow-only-pre-approved-tools-with-dontask-mode) | 工作目录内的文件读取和预批准的工具；任何会提示的内容都被拒绝，但您安装的 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 仍可批准其中的部分调用 | 受严格限制的 CI 和脚本 |
| [`bypassPermissions`](#skip-all-checks-with-bypasspermissions-mode) | 一切，但有少数例外 | 仅限隔离容器和虚拟机 |

CLI 在您输入值的任何地方接受 `manual` 作为 `default` 的别名，例如 `claude --permission-mode manual` 或 `"defaultMode": "manual"`。

每种模式对写入 [受保护路径](#protected-paths) 都有各自的规则。

模式设置基线。在顶部分层 [权限规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions) 以预批准或阻止特定工具。拒绝规则在每种模式下都会阻止，包括 `bypassPermissions`。拒绝和询问规则不适用于 [`EndConversation`](https://code.claude.com/docs/zh-CN/tools-reference#endconversation-tool-behavior)，只要 Claude 仍然至少有一个其他工具可以调用。允许规则在 `bypassPermissions` 中无效。

### 任何模式都不会自动批准的操作

Claude Code 在任何模式下都不会自动批准以下内容，包括 `bypassPermissions`，不过您可以在 `bypassPermissions` 模式下 [关闭针对危险 `rm` 命令的提示](#turn-off-the-critical-path-removal-prompt-in-bypasspermissions-mode)。每个项目符号链接到说明在每种模式下会发生什么的部分：

* 与显式 [询问规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions) 匹配的工具
* 您的组织 [设置为 `ask`](https://code.claude.com/docs/zh-CN/mcp#organization-controls-on-connector-tools) 的连接器工具，在该设置到达 Claude Code 的会话中
* 需要用户交互的工具：内置 `AskUserQuestion` 工具和标记为 [`requiresUserInteraction`](https://code.claude.com/docs/zh-CN/mcp#require-approval-for-a-specific-tool) 的 MCP 工具
* 从您的计算机向每个支持的连接器（Google Drive、Gmail 和 Microsoft 365 除外）进行的首次 [文件传输](https://code.claude.com/docs/zh-CN/mcp.md#approve-files-sent-to-a-connector)
* 可识别的 `rm` 和 `rmdir` [关键路径删除](#critical-paths)以及被标记为 [`Dangerous rm operation not ruled out`](#dangerous-rm-operation-not-ruled-out) 的 Bash 命令，但 [由自动模式分类器决定的那些](#critical-path-removals-in-each-permission-mode) 除外。任何允许规则或 `PreToolUse` hook `"allow"` 都无法批准关键路径删除。沙箱的 [auto-allow 模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#auto-allow-mode) [可以批准内联脚本中的部分删除](#critical-paths)
* [跨会话消息传递保护措施](#skip-all-checks-with-bypasspermissions-mode)
* 对 [MCP 事件](https://code.claude.com/docs/zh-CN/mcp.md#mcp-events) 的订阅
* 在 [`permissions.blockReadsOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockreadsoutsideworkingdirectories) 设置打开时在工作目录外读取：可识别的文件读取 Bash 命令（例如 `cat`）即使在 `bypassPermissions` 模式下也会提示。[未沙箱化重试](https://code.claude.com/docs/zh-CN/sandbox-setup.md#the-unsandboxed-retry-escape-hatch) 也可能会提示。需要 Claude Code v2.1.257 或更高版本。

  shell 解析器无法追踪的命令，例如多次更改目录或运行子 shell 的命令，会以相同方式触发权限提示。这包括仅命名工作目录内路径的命令。当命令在 [沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md) 中运行且沙箱强制执行该阻止时，此权限提示不适用。

  在自动模式下，[分类器](#how-the-classifier-evaluates-actions) 可以审查文件读取命令和无法追踪的命令，而不是提示您。它审查哪些命令取决于您的连接方式以及 [服务器端审查](#server-side-classifier-review)：

  * **直接连接到 Anthropic API，且启用了服务器端审查**：分类器会审查这两类命令，但未沙箱化重试除外。这也可能适用于 [分类器审查命令时的计划模式](#analyze-before-you-edit-with-plan-mode)。
  * **云提供商、[LLM 网关或代理](https://code.claude.com/docs/zh-CN/llm-gateway)、[Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)，或未启用服务器端审查**：您会像在其他模式中一样收到提示。如果您的用户设置、托管设置或 `--settings` 中启用了 [`sandbox.autoAllowBashIfSandboxed`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-autoallowbashifsandboxed) 设置，分类器则会改为审查在 [强制执行该阻止](https://code.claude.com/docs/zh-CN/settings-reference.md#sandboxed-commands-under-the-block) 的沙箱中运行的可识别文件读取命令。命名了指向工作目录之外的符号链接的命令仍会提示。
* 在 [`permissions.blockWritesOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockwritesoutsideworkingdirectories) 打开时在工作目录外写入：Claude Code 会拒绝在这些位置的 `Write`、`Edit` 和 `NotebookEdit` 调用，但 [其自身的部分文件](https://code.claude.com/docs/zh-CN/settings-reference.md#what-the-write-block-refuses-and-what-stays-writable) 除外。该设置项不限制 shell 命令、MCP 工具或 hook 运行的程序，因此请使用 [沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md) 来限制 shell 命令的写入位置。需要 Claude Code v2.1.314 或更高版本。

Claude Code 也不会自动批准被标记为 `could not fully check your permission rules` 的 PowerShell 命令。如果您信任该命令，请批准该提示。如果 Claude Code 拒绝了该命令，请让 Claude 改写它。

## 常见设置

权限模式决定 Claude 在执行操作之前是否询问，而 [Bash 沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)和外层[隔离边界](https://code.claude.com/docs/zh-CN/sandbox-environments.md)决定操作运行后能够访问哪些内容。下表每一行都将一个目标与实现该目标的标志或设置以及所需的隔离配对，可作为起点。[可用模式](#available-modes)列出了每种模式下无需提示即可运行的操作。

| 您想要 | 起步方式 | 所需隔离 | 说明 |
| :- | :- | :- | :- |
| 亲自回应权限提示 | 手动模式：`claude --permission-mode default` | 无 | 敏感工作、不熟悉的代码 |
| 在本地迭代，减少提示，且不使用分类器 | 手动模式加上处于[自动允许模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#sandbox-modes)的 Bash 沙箱：`claude --permission-mode default`，然后运行 `/sandbox` 并选择自动允许 | 内置 Bash 沙箱，适用于 macOS、Linux 和 WSL2 | 某些命令仍会提示，详见[自动允许模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#auto-allow-mode)中的说明。若要改为通过设置文件启用沙箱，请将 [`sandbox.enabled`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-enabled) 和 [`sandbox.autoAllowBashIfSandboxed`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-autoallowbashifsandboxed) 设为 `true` |
| 在进行任何更改之前先探索 | `claude --permission-mode plan` | 无 | 请参阅[审阅并批准计划](#review-and-approve-a-plan) |
| 在自动模式下免干预工作 | `claude --permission-mode auto`，即 v2.1.283 或更高版本的[内置起始权限模式](#which-mode-a-session-starts-in) | 无；沙箱或容器可提供纵深防御 | 需要[受支持的模型](#eliminate-prompts-with-auto-mode)，并且您的组织可以[关闭自动模式](#eliminate-prompts-with-auto-mode) |
| 在 CI 中无人值守地运行，并拒绝需要批准的工具调用 | `claude -p "run the test suite" --permission-mode dontAsk --allowedTools "Bash(npm test)" "Read"` | 除 CI 运行器所提供的隔离外无需其他隔离 | [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)会忽略来自设置文件的 `dontAsk` |
| 在容器内完全无人值守地运行 | `claude -p "<prompt>" --dangerously-skip-permissions` | 必需：容器、虚拟机或[沙箱运行时](https://code.claude.com/docs/zh-CN/sandbox-environments.md#sandbox-runtime)；在 Linux 和 macOS 上，请以[非 root 用户](#skip-all-checks-with-bypasspermissions-mode)身份运行 | 云端会话会忽略来自设置文件的此模式。在此 `-p` 运行中，[本来仍会触发提示的少数调用](#skip-all-checks-with-bypasspermissions-mode)会改为直接被拒绝，而不会提示 |

若要将 Bash 沙箱与权限模式组合使用，请参阅[沙箱中的命令何时会提示](https://code.claude.com/docs/zh-CN/sandbox-setup.md#sandbox-modes)和[隔离与权限模式的关系](https://code.claude.com/docs/zh-CN/sandbox-environments.md#how-isolation-relates-to-permission-modes)。

## 会话在哪个模式下启动

当您在终端中启动新会话时，Claude Code 从以下第一个适用的获取权限模式：

1. `--permission-mode` 标志或 `--dangerously-skip-permissions`

2. [设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中的 `permissions.defaultMode`

   如果您在 `.claude/settings.json` 或 `.claude/settings.local.json` 中设置 `"auto"` 或 `"bypassPermissions"`，该值[不会生效](https://code.claude.com/docs/zh-CN/settings-reference.md#permissions-defaultmode)。如果您在其中一个文件中设置 `"bypassPermissions"`，且没有其他设置文件设置 `defaultMode`，会话将以 Manual 模式启动。

3. 内置默认值

VS Code 扩展启动的对话遵循[切换权限模式](#switch-permission-modes)中的扩展自己的列表。有关 Claude Code 在恢复会话中启动的权限模式，请参阅[恢复时的权限模式](https://code.claude.com/docs/zh-CN/sessions.md#permission-mode-on-resume)。

内置 `auto` 默认值在 macOS、Linux 和 WSL 上需要 Claude Code v2.1.228 或更高版本，在本机 Windows 上需要 v2.1.233 或更高版本。在较早的版本上，内置默认值是 Manual。

内置默认值取决于您如何运行 Claude Code。匹配您会话的第一行适用。该表涵盖您在终端或通过 VS Code 扩展启动的会话；对于桌面应用和 claude.ai，请参阅[切换权限模式](#switch-permission-modes)中的 Desktop 和网页选项卡。

| 您如何运行 Claude Code | 内置起始权限模式 |
| :- | :- |
| 任何设置文件将 `disableAutoMode` 设置为 `"disable"` | `default` |
| `claude -p` 或 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md#permission-modes) | `default` |
| 您的组织已应用 [HIPAA 配置](#hipaa-configuration)，且该会话[符合其适用条件](https://code.claude.com/docs/zh-CN/hipaa-setup.md#check-how-developers-sign-in-and-connect) | 在 v2.1.285 至 v2.1.325 上为 `default`。其他版本遵循下一行 |
| 在终端或通过 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md) | Claude Code v2.1.283 或更高版本中为 `auto`；在较早的版本上，在 Pro、Max、Ultra 或 Team 计划中为 `auto`（在[获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话中），否则为 `default` |

当标志、设置文件或内置默认值选择 `auto` 但自动模式对会话不可用时，Claude Code 以 Manual 启动会话。自动模式在会话不满足[可用性要求](#eliminate-prompts-with-auto-mode)时不可用，例如设置文件关闭它或不支持它的模型，或当 Anthropic 已在服务器端临时关闭它时。

内置默认值第一次在自动模式下启动您的一个会话时，Claude Code 显示链接到此页面的通知：

* 在终端中，一次，在会话顶部
* 在 VS Code 扩展中，在新对话屏幕上显示，直到您关闭该通知

如果您的 `~/.claude/settings.json` 将 `defaultMode` 设置为 `auto` 以外的值，且没有其他设置文件设置它，您的会话继续以该模式启动。

在 Pro、Max、Ultra 和 Team 计划上，以及在[不获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话中，Claude Code 会询问一次是否将设置更改为自动模式。该询问出现在终端或 VS Code 扩展中，如果您拒绝，您的设置保持原样。

### 在 `claude -p` 和 Agent SDK 运行中被拒绝的工具调用

在 Claude Code v2.1.302 或更高版本中，[未设置权限模式](#which-mode-a-session-starts-in)的 `claude -p` 和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md#permission-modes) 运行以 Manual 模式启动。此模式在 SDK 选项和设置中显示为 `default`。需要批准的调用会被拒绝，除非您通过允许规则、hook、`canUseTool` 回调或 `--permission-prompt-tool` 批准它们。

要让这些调用获得批准，请添加允许规则或以自动模式启动：

* **[添加允许规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)**：Claude 运行您列出的调用。向 `claude -p` 传递 [`--allowedTools "Bash(npm test)"`](https://code.claude.com/docs/zh-CN/headless#auto-approve-tools)，或设置您 SDK 的[允许工具选项](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md#allow-and-deny-rules)。
* **以[自动模式](#eliminate-prompts-with-auto-mode)启动**：由分类器模型审查调用，因此您无需预先列出任何内容。向 `claude -p` 传递 `--permission-mode auto`，或设置您 SDK 的[权限模式选项](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md#set-permission-mode)。

以下示例展示了 CLI 和每个 SDK 的自动模式写法：

> [tab] CLI
>
> ```bash theme={null}
> claude -p "Run the test suite and fix any failures" --permission-mode auto
> ```

> [tab] TypeScript
>
> ```typescript theme={null}
> const options = {
>   permissionMode: "auto"
> };
> ```

> [tab] Python
>
> ```python theme={null}
> from claude_agent_sdk import ClaudeAgentOptions
>
> options = ClaudeAgentOptions(permission_mode="auto")
> ```

在 v2.1.302 之前，如果这些运行不[获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)，例如在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)上或设置了 `DISABLE_TELEMETRY` 时，它们可能以自动模式启动。

### 以不同的权限模式启动

您可以为一个会话设置起始权限模式，或作为机器、项目或组织中每个会话的默认值。当多个设置文件设置 `permissions.defaultMode` 时，[设置优先级](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)决定，因此项目或托管值优先于 `~/.claude/settings.json`。要更改已运行会话的权限模式，请参阅[切换权限模式](#switch-permission-modes)。

| 要为以下设置起始权限模式 | 执行此操作 |
| :- | :- |
| 您即将启动的一个会话 | 将权限模式作为标志传递，例如 `claude --permission-mode default` |
| 您在此机器上启动的每个终端会话 | 在 `~/.claude/settings.json` 中设置 `permissions.defaultMode`。有关 VS Code 扩展读取的内容，请参阅[切换权限模式](#switch-permission-modes) |
| 您在一个项目中启动的每个终端会话 | 在项目的 `.claude/settings.json` 中设置 `permissions.defaultMode`。您在终端中启动的会话遵守除 `auto` 和 `bypassPermissions` 外的每个值；VS Code 扩展启动的会话不读取项目设置以获取起始权限模式 |
| 您的组织中的每个终端会话 | 在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中设置 `permissions.defaultMode`。人们仍然可以切换到自动模式；有关 VS Code 扩展读取的内容，请参阅[切换权限模式](#switch-permission-modes)。要移除自动模式以便没有人可以选择它，请改为将 `permissions.disableAutoMode` 设置为 `"disable"` |

此示例使您机器上的每个终端会话以 Manual 模式启动，其配置值为 `default`。将其保存在 `~/.claude/settings.json` 中：

```json theme={null}
{
  "permissions": {
    "defaultMode": "default"
  }
}
```

您启动的下一个会话在状态栏中显示 `⏸ manual mode on`。

### HIPAA 配置下的权限模式

如果您的组织已应用 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)，Claude Code v2.1.326 或更高版本上的终端和 VS Code 会话[默认](#which-mode-a-session-starts-in)以自动模式启动。在 v2.1.285 至 v2.1.325 上，[符合条件的会话](https://code.claude.com/docs/zh-CN/hipaa-setup.md#check-how-developers-sign-in-and-connect)默认以 Manual 模式启动。

要继续以 Manual 模式启动，请参阅[以不同的权限模式启动](#start-in-a-different-mode)。要为您的组织关闭自动模式或 `bypassPermissions`：

* **移除自动模式**：在托管设置中将 [`permissions.disableAutoMode`](https://code.claude.com/docs/zh-CN/settings-reference#disableautomode) 设置为 `"disable"`
* **阻止 `bypassPermissions`**：在托管设置中将 [`permissions.disableBypassPermissionsMode`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-disablebypasspermissionsmode) 设置为 `"disable"`

## 切换权限模式

每个界面都有自己的控件用于在会话期间切换权限模式，以及自己的方式来选择新会话启动的权限模式。选择您的界面以查看其控件。

> [tab] CLI
>
> **在会话期间**：按 `Shift+Tab` 循环权限模式。从 `auto` 开始，第一次按下会切换到 `default`，之后循环依次为 `default` → `acceptEdits`，然后在可用时为 `plan`。状态栏显示活动模式为灰色 `⏸ manual mode on`（对于 `default`），或为 `⏵⏵ accept edits on`、`⏸ plan mode on`、`⏵⏵ auto mode on`、`⏵⏵ don't ask on` 或 `⏵⏵ bypass permissions on`。
>
> 请观察此片段中状态栏的变化，该会话以自动模式启动。
>
> <video autoPlay muted loop playsInline src="https://mintcdn.com/claude-code/tA-x-5L2YsYSVdee/images/permission-modes-cycle-light.mp4?fit=max&auto=format&n=tA-x-5L2YsYSVdee&q=85&s=3927dd62d59b01efd81b3578f2a6f971" aria-label="每次按下 Shift+Tab，Claude Code 输入框下方的状态栏都会变化：auto mode on、manual mode on、accept edits on、plan mode on，然后再次变为 auto mode on。" />
>
> 并非每个模式都在默认循环中：
>
> * `auto`：当[自动模式可用](#eliminate-prompts-with-auto-mode)时出现；循环到它会在没有确认提示的情况下切换权限模式
> * `bypassPermissions`：在您使用 `--permission-mode bypassPermissions`、`--dangerously-skip-permissions`、`--allow-dangerously-skip-permissions` 或[用户、`--settings` 或托管设置](https://code.claude.com/docs/zh-CN/settings-reference#permissions-defaultmode)中的 `permissions.defaultMode: "bypassPermissions"` 启动后出现。`--allow-` 变体将权限模式添加到循环中而不激活它
> * `dontAsk`：永远不会在循环中出现；使用 `--permission-mode dontAsk` 设置它
> * `plan`：在[`/plan` 会打开侧边栏](#plan-in-a-sidebar)的会话中被跳过
>
> 启用后，`bypassPermissions` 和 `auto` 按此顺序排在循环的最后。如果您同时启用了两者，您将在循环到 `auto` 的途中循环通过 `bypassPermissions`。
>
> **从 Bash 权限提示切换**：在 Manual 和 `acceptEdits` 权限模式下，当[自动模式](#eliminate-prompts-with-auto-mode)可用时，Claude Code 会在 Bash 命令的权限提示中添加 **Yes, and switch to auto mode**。选择它即可批准该命令并将会话切换到自动模式。[PowerShell 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#powershell-tool)的提示不提供此选项。需要 Claude Code v2.1.247 或更高版本。
>
> Claude Code 不会将该选项添加到由您的[`ask` 规则](https://code.claude.com/docs/zh-CN/permissions#manage-permissions)之一或[hook](https://code.claude.com/docs/zh-CN/hooks.md#pretooluse-decision-control)强制的提示，因为自动模式仍然向您显示这些提示，所以切换不会移除它们。
>
> **在启动时**：将权限模式作为标志传递。
>
> ```bash theme={null}
> claude --permission-mode plan
> ```
>
> **作为默认值**：在您想要的范围设置 `permissions.defaultMode`，如[以不同的权限模式启动](#start-in-a-different-mode)中所述。
>
> 相同的 `--permission-mode` 标志适用于 `-p` 用于[非交互式运行](https://code.claude.com/docs/zh-CN/headless.md)。

> [tab] VS Code
>
> **在会话期间**：点击提示框底部的模式指示器。它为此页面上的模式使用这些标签：
>
> | UI 标签 | 模式 |
> | :- | :- |
> | Manual | `default` |
> | Accept edits | `acceptEdits` |
> | Plan | `plan` |
> | Auto | `auto` |
> | Bypass permissions | `bypassPermissions` |
>
> **作为默认值**：要固定对话启动的权限模式，请在您的 VS Code [用户或远程设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#permission-and-context-settings)中将 `claudeCode.initialPermissionMode` 设置为 `default`、`manual`、`acceptEdits`、`plan` 或 `bypassPermissions`。该设置不接受 `auto`；要以 Auto 启动，请将其保留未设置并从模式指示器中选择**Auto**一次，如下面的第 2 项所述。扩展在以下第一个适用的中启动每个新对话：
>
> 1. `claudeCode.initialPermissionMode`
> 2. 您从模式指示器最后选择的模式，如果它是 Manual、Accept edits 或 Auto。选择 Plan 或 Bypass permissions 仅适用于该对话
> 3. 来自[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)或 `~/.claude/settings.json` 的 `permissions.defaultMode`
> 4. 您的计划、提供商和组织设置的[内置默认值](#which-mode-a-session-starts-in)
>
> 扩展永远不会从项目的 `.claude/settings.json` 或 `.claude/settings.local.json` 读取起始权限模式。当 `claudeCode.claudeProcessWrapper` 被设置时，第 3 和 4 项不适用：这些对话以 Manual 启动，除非第 1 或第 2 项设置权限模式。
>
> 在 v2.1.283 之前，第 3 项仅在 Pro、Max、Ultra 和 Team 计划上应用，在[获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话中。
>
> 当[自动模式可用](#eliminate-prompts-with-auto-mode)时，Auto 出现在模式指示器中。
>
> Bypass permissions 需要扩展设置中的**Allow dangerously skip permissions**切换。没有它，权限模式不会出现在指示器中，来自第 1 或第 3 项的 `bypassPermissions` 值以 Manual 启动对话。来自任何项的 Auto 同样在自动模式不可用时以 Manual 启动对话。
>
> 有关扩展特定的详细信息，请参阅 [VS Code 指南](https://code.claude.com/docs/zh-CN/vs-code-guide.md#switch-permission-modes)。

> [tab] JetBrains
>
> JetBrains 插件在 IDE 终端中运行 Claude Code，因此切换权限模式的工作方式与 CLI 中相同：按 `Shift+Tab` 循环，或在启动时传递 `--permission-mode`。

> [tab] Desktop
>
> **在会话期间**：在 Code 选项卡中，使用输入框下方那一行中的模式选择器。如果您在输入框的 **+** 菜单中看到 **Permission mode**，请在那里切换模式。某些权限模式有使用要求：
>
> * **Auto**：如果它显示为灰色或缺失，请对照[自动模式可用性](https://code.claude.com/docs/zh-CN/desktop.md#auto-mode-availability)检查模型、您的 Desktop 版本以及您组织的设置。
> * **Bypass permissions**：在 Pro、Max 和 Ultra 计划上需要 Desktop 设置中的**Allow bypass permissions mode**切换；在 Team 和 Enterprise 计划上，组织策略控制它
>
> Cowork 有自己的权限模式。请参阅 [Cowork 文档](https://claude.com/docs/cowork/overview)。
>
> 有关 desktop 特定的详细信息，请参阅 Desktop 指南中的[选择权限模式](https://code.claude.com/docs/zh-CN/desktop.md#choose-a-permission-mode)。
>
> **作为默认值**：在[设置](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中设置 [`permissions.defaultMode`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-defaultmode)。桌面应用读取与 CLI 相同的设置文件，并将权限模式应用于新的本地会话。
>
> 您在本地会话中通过模式选择器选择的模式会按文件夹记住，并优先于项目 `.claude/` 设置中的 `defaultMode`。新的本地会话仍可能以 `~/.claude/settings.json` 或托管设置中的 `defaultMode` 启动，因此请在发送第一条消息之前检查权限模式。如果您选择 Plan，它仅适用于当前会话。
>
> 有关 `defaultMode` 在设置文件中的位置，请参阅[以不同的权限模式启动](#start-in-a-different-mode)下的示例。

> [tab] 网页和移动端
>
> 在 [claude.ai/code](https://claude.ai/code) 上，点击输入框中的 **+** 按钮，然后选择 **Permission mode** 选项。如果您没有看到该选项，请使用输入框中的模式下拉菜单。
>
> 在移动应用中，点击输入框中的 **+** 按钮，然后点击 **Permission** 行。如果您没有看到该行，请先点击 **More** 行。
>
> 云端会话和 Remote Control 会话提供不同的权限模式：
>
> * **[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)**：Accept edits、Plan 和 Auto。在 Accept edits 模式下，在大多数云端会话中，Claude 无需询问即可运行大多数 shell 命令并进行大多数文件编辑。云端会话遵守设置中的 `defaultMode: "acceptEdits"`。除非您的组织将其关闭，否则自动模式会出现；在 claude.ai/code 上，如果所选模型不[支持该模式](#eliminate-prompts-with-auto-mode)，它会显示为灰色。Bypass permissions 不可用。
> * 您本地机器上的 **[Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话**：Manual、Accept edits、Plan 和 Auto（对于您自己启动的会话），您无法从应用中选择 Bypass permissions。要使用 Auto，会话必须满足自动模式的[可用性要求](#eliminate-prompts-with-auto-mode)。对于在您的计算机上运行的项目线程，请参阅[在您自己的计算机上运行线程](https://code.claude.com/docs/zh-CN/claude-projects.md#run-a-thread-on-your-own-computer)。
>   * 除了 Bypass permissions，下拉菜单显示本地会话所在的权限模式，包括从终端设置的模式。它在应用或终端中权限模式更改时更新。
>   * 由[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)或 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)托管的会话在权限模式更改时向 claude.ai 报告，与在终端中托管的会话相同。
>
> 对于 Remote Control，运行会话的本地机器必须使用您的 claude.ai 账户登录；不支持 API 密钥。您也可以在启动该本地会话时设置起始权限模式：
>
> ```bash theme={null}
> claude remote-control --permission-mode acceptEdits
> ```

## 使用 acceptEdits 模式自动批准文件编辑

`acceptEdits` 模式让 Claude 在您的工作目录中创建和编辑文件而无需提示。当此模式处于活动状态时，状态栏显示 `⏵⏵ accept edits on`。本节介绍在您计算机上运行的会话。对于云端会话，请参阅[切换权限模式](#switch-permission-modes)。

除了文件编辑外，`acceptEdits` 模式还自动批准常见的文件系统 Bash 命令：`mkdir`、`touch`、`rm`、`rmdir`、`mv`、`cp` 和 `sed`。除 `touch` 外，当这些命令带有安全环境变量（如 `LANG=C` 或 `NO_COLOR=1`）或进程包装器（如 `timeout`、`nice` 或 `nohup`）作为前缀时，也会自动批准。与文件编辑一样，自动批准仅适用于工作目录或 `additionalDirectories` 内的路径。

以下情况仍然会提示：

* 超出该范围的路径
* 对[受保护路径](#protected-paths)的写入
* 可识别的 `rm` 和 `rmdir` [关键路径移除](#critical-paths)操作
* `touch` 带有纯文件路径以外的任何内容，例如选项、glob，或 `timeout 5`、`LANG=C` 之类的前缀
* 除[内置只读集合](https://code.claude.com/docs/zh-CN/permissions.md#read-only-commands)之外的所有其他 Bash 命令

每个路径也会经过[符号链接检查](https://code.claude.com/docs/zh-CN/permissions.md#symlinks)，因此解析到该范围之外的写入也不会自动批准。

当启用 [PowerShell 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#powershell-tool)时，`acceptEdits` 模式还会自动批准 `Set-Content`、`Add-Content`、`Clear-Content` 和 `Remove-Item` 在范围内路径上的操作，以及它们的常见别名。相同的范围和受保护路径规则适用，`Remove-Item` 获得[自己的检查](#remove-item-in-powershell)。包含引号字符的位置参数，如 `Set-Content .\notes.txt "It's done"` 中的撇号，即使在范围内路径上也仍然会提示，因为 Claude Code 无法静态验证其引用和未引用读数不同的参数。通过命名参数（如 `-Value`）传递内容以避免提示。

当您想在编辑器中或通过 `git diff` 事后查看更改，而不是逐个批准每个编辑时，使用 `acceptEdits`。

从 Manual 模式按一次 `Shift+Tab` 进入它，或直接启动它：

```bash theme={null}
claude --permission-mode acceptEdits
```

## 使用计划模式在编辑前进行分析

计划模式让 Claude 在开始工作之前先研究并提出更改方案。Claude 会读取文件、运行 shell 命令进行探索并编写计划。在您批准编辑或计划之前，通过 Claude 文件工具进行的编辑通常会被阻止，但规划期间运行的 shell 命令可能会更改您的文件。

规划期间 shell 命令的处理方式取决于会话，以下情况中第一个匹配的情况适用：

* **可使用绕过权限的交互式终端会话**：规划命令可以在既不经过分类器、也不弹出提示的情况下运行。[使用 bypassPermissions 模式跳过所有检查](#skip-all-checks-with-bypasspermissions-mode)介绍了在这种情况下仍会提示的操作。
* **[自动模式](https://code.claude.com/docs/zh-CN/auto-mode-config.md)可用且 `useAutoModeDuringPlan` 设置已开启**（默认开启）：分类器会审查除部分[关键路径删除](#critical-paths)以外的 shell 命令，而不是请您批准。自 2027 年 2 月 16 日起，[权限提示可能会取代此审查](#permission-prompts-in-plan-mode)。
* **自动模式不可用，或 `useAutoModeDuringPlan` 已关闭**：[内置只读命令集](https://code.claude.com/docs/zh-CN/permissions.md#read-only-commands)以外的命令会提示您批准，即使启用了沙箱的[自动允许模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#sandbox-modes)也是如此。

要以计划模式启动会话，请传入 `--permission-mode plan` 标志：

```bash theme={null}
claude --permission-mode plan
```

除非在您的会话中 [`/plan` 会打开侧边栏](#plan-in-a-sidebar)，否则您也可以按 `Shift+Tab` 或在单条提示词前加上 `/plan` 前缀来进入计划模式。在没有打开批准提示时，再次按 `Shift+Tab` 可退出计划模式。在批准提示中，请先按 `Esc`，因为在该提示中按 `Shift+Tab` 会批准计划。

### 自 2027 年 2 月 16 日起计划模式中的权限提示

自 2027 年 2 月 16 日起，在 Claude Code v2.1.348 或更高版本中，当您在以下会话中进行规划时，权限提示可能会取代[自动模式](#eliminate-prompts-with-auto-mode)分类器的审查：

* 使用[云提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)（例如 Amazon Bedrock）或 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)的会话
* 通过在仓库设置文件之外设置的环境变量关闭了[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话
* 关闭了 VS Code 遥测设置的 VS Code 扩展会话

此时，原本由分类器审查的 shell 命令将需要您批准。[内置只读命令集](https://code.claude.com/docs/zh-CN/permissions.md#read-only-commands)中的命令，以及由[允许规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)批准的命令，可以在没有权限提示的情况下运行。如果您从 [`dontAsk` 模式](#allow-only-pre-approved-tools-with-dontask-mode)进入计划模式，Claude Code 会拒绝需要批准的命令。

除非您从 `dontAsk` 模式进入计划模式，否则 2 月 16 日的变更在以下情况下不适用：

* 您直接从自动模式进入计划模式
* 在您的 `-p` 或 Agent SDK 运行中，没有任何方可以响应权限提示
* 该会话是尚无人加入的 [Desktop 定时任务](https://code.claude.com/docs/zh-CN/desktop-scheduled-tasks.md)
* 该会话是[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)

### 审阅并批准计划

计划准备就绪后，Claude 会展示计划并询问如何继续。在该提示中，您可以选择：

* **Yes, and use auto mode**：批准并以[自动模式](#eliminate-prompts-with-auto-mode)开始。如果自动模式[对您的会话不可用](#eliminate-prompts-with-auto-mode)，此选项将显示为 **Yes, auto-accept edits**。如果您在启动会话时启用了绕过权限，此选项则显示为 **Yes, and switch to BYPASS PERMISSIONS (no further prompts) for this session**。
* **Yes, manually approve edits**：批准并逐一审阅每项编辑。
* **No, keep planning**：保持在计划模式，并告诉 Claude 需要更改什么。

批准计划会退出计划模式，并将会话切换到各批准选项所描述的权限模式，然后 Claude 开始编辑。

按 `Ctrl+G` 可在默认文本编辑器中打开所提议的计划，并在 Claude 继续之前直接编辑。启用 [`showClearContextOnPlanAccept`](https://code.claude.com/docs/zh-CN/settings-reference#showclearcontextonplanaccept) 后，列表中会新增第一个选项，用于批准计划并清除规划上下文。

接受计划还会根据计划为会话[生成标题](https://code.claude.com/docs/zh-CN/sessions.md#name-your-sessions)，除非您已经为该会话命名。

### 在侧边栏中规划

在 Claude Code v2.1.346 或更高版本中，`/plan` 可以在侧边栏中打开 Claude 的计划。只有当您的会话在至少 110 列宽的终端中以[全屏模式](https://code.claude.com/docs/zh-CN/fullscreen.md)启动时，才会看到侧边栏。计划准备就绪后，在空的提示词输入框中使用以下按键：

* **执行计划**：按 `Enter`
* **先对某一行添加评论**：按 `→`，使用 `↑` 和 `↓` 选择该行，输入评论，然后按 `Enter`

在 `/plan` 会打开侧边栏的会话中，当您运行 `/plan` 或在终端中要求制定计划或进入计划模式时，您会保持在当前的权限模式。Claude 在规划时可以执行当前模式允许的任何操作，包括编辑。

您可以通过以下任一方式改用计划模式：

* **仅用于一个会话**：使用 `--permission-mode plan` 标志启动 Claude Code
* **用于每个会话**：关闭侧边栏，使 `/plan` 和 `Shift+Tab` 重新进入计划模式。在带有侧边栏的会话中，运行 `/plugin`，在 **Built-in** 选项卡中搜索 `cc-plugin-plan` [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#mods-built-into-claude-code)，然后将其禁用。

### 将计划模式设为默认

要将计划模式设为项目终端会话的默认模式，请在 `.claude/settings.json` 中将 `defaultMode` 设置为 `plan`，放置方式参见[以其他权限模式启动](#start-in-a-different-mode)下的示例。[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)启动的对话不会从项目设置中读取初始权限模式。在该扩展中，请改为在 VS Code [用户设置或远程设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#permission-and-context-settings)中将 `claudeCode.initialPermissionMode` 设置为 `plan`。

## 使用自动模式消除权限提示

自动模式让 Claude 无需经过常规权限提示即可执行操作。一个分类器模型会在操作运行前对其进行审查，并阻止它[判定为有风险](#what-the-classifier-blocks-by-default)的操作。它会查找超出您请求范围、针对无法识别的基础设施，或受 Claude 读取的恶意内容驱动的操作。

在 Claude Code v2.1.283 或更高版本中，对于所有计划和提供商，自动模式都是交互式终端和 VS Code 会话的[内置初始权限模式](#which-mode-a-session-starts-in)。

自动模式还会促使 Claude 持续工作，而不停下来提出澄清性问题，不过当您的提示词或某个 skill 明确依赖提问时，Claude 仍会提问。如果希望在仍会向您提示的模式下获得更强的自主行为，请改为设置 [Proactive 输出样式](https://code.claude.com/docs/zh-CN/output-styles.md)。

> [!WARNING]
>
> 自动模式可以减少权限提示，但不能保证安全。请将其用于您信任总体方向的任务，而不是作为敏感操作审查的替代品。

只有当您的账户满足以下所有要求时，才能使用自动模式：

* **计划**：所有计划。
* **组织**：在 Team 和 Enterprise 上，自动模式默认可用。管理员可以通过在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中将 `permissions.disableAutoMode` 设置为 `"disable"` 来为组织关闭该功能。
* **提供商**：所有提供商。
* **模型**：Claude Opus 4.6 或更高版本、Sonnet 4.6 或更高版本、Haiku 5.5，或 [Fable 模型](https://code.claude.com/docs/zh-CN/model-config.md#work-with-fable)。在 Bedrock、Agent Platform、Foundry 和 Claude apps gateway 会话中，Opus 4.6、Sonnet 4.6 和 Haiku 5.5 各自需要[最低 Claude Code 版本](#enable-auto-mode-on-bedrock-agent-platform-or-foundry)。

如果 Claude Code 报告自动模式不可用，请首先检查这些要求，以及是否有任何设置文件设置了 [`disableAutoMode`](https://code.claude.com/docs/zh-CN/settings-reference#disableautomode)。Anthropic 也可能已在服务器端关闭了自动模式，或者服务器可能拒绝了您账户的自动模式。收到上述任一答复的会话会在会话结束前一直保持自动模式关闭，因此请稍后启动新会话。

另一条指明某个模型并表示自动模式"cannot determine the safety"（无法确定安全性）的消息，意味着某次分类器请求失败。这种失败通常是暂时的，但在 Amazon Bedrock 上，它可能会反复出现，直到您的账户能够调用所指明的模型。有关原因和处理方法，请参阅[错误参考](https://code.claude.com/docs/zh-CN/errors.md#auto-mode-cannot-determine-the-safety-of-an-action)。

> [!NOTE]
>
> 要在 2027 年 2 月 16 日起继续正常使用自动模式，请将 [Claude Code 更新](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)到 v2.1.345 或更高版本，并检查您的会话是否使用[服务器端分类器审查](#server-side-classifier-review)。否则，对于自动模式本会检查的操作，您可能会看到权限提示或拒绝。有关具体步骤，请参阅[保留自动模式的检查](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md#keep-auto-modes-checks)。

### Bedrock、Agent Platform 或 Foundry 上的自动模式

在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md)、[Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 以及已登录的 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话中，自动模式默认可用。您可以在这些环境中将其与 Claude Opus 4.6 或更高版本、Sonnet 4.6 或更高版本、Haiku 5.5 以及 Fable 模型一起使用。对于 Claude Desktop，请改为参阅[自动模式可用性](https://code.claude.com/docs/zh-CN/desktop.md#auto-mode-availability)。

对于 Opus 4.6 或 Sonnet 4.6，在这些环境中使用自动模式需要 Claude Code v2.1.328 或更高版本。对于 Haiku 5.5，需要 v2.1.293 或更高版本。如果在较早版本上，使用这些模型之一的交互式会话以 Manual 模式而非自动模式启动，请[更新 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)。

您可以更改会话启动时所用的权限模式：

* **交互式终端和 VS Code 会话**：要以自动模式以外的权限模式启动它们，请按照[以不同的权限模式启动](#start-in-a-different-mode)中的说明设置 `permissions.defaultMode`，或从 VS Code 扩展的[模式指示器](#switch-permission-modes)中选择一种。[会话以哪种模式启动](#which-mode-a-session-starts-in)列出了以自动模式启动这些会话的 Claude Code 版本。
* **`claude -p` 和 Agent SDK 运行**：要以自动模式启动，请向 `claude -p` 传递 `--permission-mode auto`，或在 TypeScript 中传递 `permissionMode: "auto"`、在 Python 中传递 `permission_mode="auto"`。如果您未传递权限模式，请参阅[`claude -p` 和 Agent SDK 运行中的工具调用被拒绝](#which-mode-a-non-interactive-run-starts-in)，其中也介绍了较早的 Claude Code 版本。

要阻止开发者使用自动模式，请在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中将 `disableAutoMode` 设置为 `"disable"`。这会将 `auto` 从 `Shift+Tab` 循环中移除，并且使用 `--permission-mode auto` 启动的会话将改为以 Manual 模式启动。当该设置从[管理员部署的来源](https://code.claude.com/docs/zh-CN/managed-settings.md#which-managed-source-claude-code-uses)到达一个已在自动模式下运行的会话时，该会话会退出自动模式，并显示 `auto mode disabled by settings`。在 v2.1.251 之前，正在运行的会话会保持自动模式直到会话结束。

### 服务器端分类器审查

在自动模式下，Claude Code 可以在会话的模型请求中请求服务器检查由[决策顺序](#how-the-classifier-evaluates-actions)送交审查的操作，以代替发送其自身的分类器请求。以下会话会请求服务器审查：

* **直接连接到 Anthropic API**：在交互式终端会话以及 `-p`、Agent SDK、[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)和[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)会话中，无论您的计划或账户类型如何，随 Anthropic 逐步推出而生效。请根据以下最低 Claude Code 版本核对您的会话类型：
  * 在交互式终端会话中，Pro、Max、Ultra 和 Team 计划请求服务器审查需要 Claude Code v2.1.271 或更高版本。在 Enterprise 计划和 Claude API 账户上，这些会话需要 v2.1.278 或更高版本。
  * 在 `-p` 和 VS Code 扩展会话中，请求服务器审查需要 Claude Code v2.1.278 或更高版本
  * 在 Agent SDK 和桌面应用会话中，请求服务器审查需要 Claude Code v2.1.281 或更高版本
  * 从 v2.1.282 起，[不获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话（例如因为您关闭了遥测）在任何类型的会话中都会默认请求服务器审查
* **云提供商，或 LLM 网关或代理**：在 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)、Amazon Bedrock、Google Cloud's Agent Platform 和 Microsoft Foundry 上，以及每当您将 `ANTHROPIC_BASE_URL` 指向 [LLM 网关或代理](https://code.claude.com/docs/zh-CN/llm-gateway)时，无论您的计划如何。默认请求服务器审查需要 Claude Code v2.1.278 或更高版本。
* **已登录的 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话**：需要 Claude Code v2.1.280 或更高版本
* **Anthropic 托管环境中的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)**：无论您的计划如何，当您从网页、移动应用，或在选择了 **Cloud** 的情况下从桌面应用启动该会话时。由[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)启动的会话会随 Anthropic 逐步推出而请求服务器审查。

当服务器审查这些操作时，由服务器的裁决决定结果。也可能出现其他结果：

* **服务器不审查该会话**：响应完成但没有审查结果，或服务器答复它不审查此会话。最常见的原因是 LLM 网关或代理丢弃了审查请求或结果，以及平台、区域或凭据尚不支持服务器端检查。

  Claude Code 可以回退到其自身的分类器请求。在这些请求需要计费的账户上，请参阅[自动模式分类器请求费用](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md)。
* **服务器未对某个操作给出裁决**：Claude Code 会拒绝该操作，而不是在未经审查的情况下运行它。在任何连接上，当响应在审查结果到达前结束，或结果以 Claude Code 无法读取的形式到达时，都会发生这种情况。截断响应或使结果无法读取的 LLM 网关或代理可能导致上述任一情况。在直接连接到 Anthropic API 时，当服务器对该操作的检查失败（例如超时）时也会发生这种情况。[The server returned no safety verdict](https://code.claude.com/docs/zh-CN/errors.md#the-server-returned-no-safety-verdict) 介绍了拒绝消息、拒绝反复发生时的情况以及处理方法。

  如果 [hook](https://code.claude.com/docs/zh-CN/hooks.md#pretooluse-updatedinput-in-auto-mode) 或 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 在服务器审查之后更改了操作的输入，Claude Code 可能会在没有裁决的情况下拒绝该操作。在直接连接到 Anthropic API 的交互式终端和 VS Code 会话中，拒绝消息的文本包含 `a hook changed this call's input after auto mode reviewed it`。[其错误条目](https://code.claude.com/docs/zh-CN/errors.md#hook-changed-input-after-review)介绍了处理方法。

如果您的网关或代理阻碍了服务器审查，请让其运维人员[透传审查请求和结果](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md#make-the-session-eligible)。在您的网关修复之前，如果自动模式拒绝了操作，请[切换到 Manual 模式](#switch-permission-modes)。在无法向您显示提示的会话（例如 `-p` 运行）中，还请为您希望 Claude 执行的操作添加[允许规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)。

在 [2027 年 2 月 16 日](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md#when-the-fallback-ends)之前，如果您设置了 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1` 且未设置 [`CLAUDE_CODE_AUTO_MODE_SERVER`](https://code.claude.com/docs/zh-CN/env-vars)，Claude Code 会停止请求服务器审查，[禁用预发布功能](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#disable-pre-release-capabilities)中描述的情况除外。在直接连接到 Anthropic API 时，设置 `CLAUDE_CODE_AUTO_MODE_SERVER=1` 会在尚未启用服务器审查的会话中启用它，除非 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1` 使其保持关闭。在直接连接上，`CLAUDE_CODE_AUTO_MODE_SERVER` 变量需要 Claude Code v2.1.281 或更高版本。

#### 添加密钥的 hook

从 2027 年 2 月 16 日起，如果 hook 向某个操作添加了密钥（例如在标志、标头或 URL 中），该操作可能不会运行。如果某个 Bash 命令不读取任何变量，请让 hook 改为在命令开头将密钥放入变量中，例如 `GH_TOKEN=<token> gh pr list`。对于其他操作，或者如果该命令仍未运行，请使用其他权限模式。

### 默认分类器模型

默认情况下，分类器请求会发送到 Claude Sonnet 5。如果 `/status` 将 `Auto mode server` 显示为 `Enabled`，则仅针对[服务器审查](#server-side-classifier-review)范围之外的调用发送这些请求。

下表列出了分类器模型可能与 Sonnet 5 不同的部分会话。如果有多行匹配，则以第一行为准。

| 您的会话 | 分类器模型 |
| - | - |
| 具有 Anthropic 配置的分类器模型 | 所配置的模型。[查看调试日志](#classifier-model-check)以确定是哪个模型 |
| 在 Claude Sonnet 4.6 上运行 | Sonnet 4.6 |
| 设置了 [`ANTHROPIC_DEFAULT_SONNET_MODEL`](https://code.claude.com/docs/zh-CN/model-config#environment-variables) | 该变量中的模型。如果该模型是 Claude Sonnet 5.5 或更高版本，或 Opus 5.5 或更高版本，则分类器模型为 Sonnet 5 |

如果 Sonnet 5 或 `ANTHROPIC_DEFAULT_SONNET_MODEL` 中的模型无法从您的提供商获得，或被[模型策略](https://code.claude.com/docs/zh-CN/model-config.md#restrict-model-selection)排除，Claude Code 会使用备用模型。该备用模型是您会话的模型，在 [Fable 会话](https://code.claude.com/docs/zh-CN/model-config.md#work-with-fable)中则是 Opus 模型。

### 选择分类器模型

在 Claude Code v2.1.302 或更高版本中，将 [`CLAUDE_CODE_AUTO_MODE_MODEL`](https://code.claude.com/docs/zh-CN/env-vars) 设置为完整的模型 ID，即可在[默认模型](#default-classifier-model)以外的模型上运行分类器。您的云提供商自己的完整模型 ID 也可以使用。以下 `~/.claude/settings.json` 示例设置了 Claude Sonnet 4.6：

```json theme={null}
{
  "env": {
    "CLAUDE_CODE_AUTO_MODE_MODEL": "claude-sonnet-4-6"
  }
}
```

#### 排查分类器模型问题

如果自动模式没有使用您在 `CLAUDE_CODE_AUTO_MODE_MODEL` 中设置的模型，请按顺序检查以下原因：

| 未使用您的模型的原因 | 由什么检查您的操作 | 处理方法 |
| - | - | - |
| `/status` 将 **Auto mode server** 显示为 **Enabled** | 服务器，通过[服务器端审查](#server-side-classifier-review) | 无需处理，这是预期行为。对于服务器跳过的操作，请检查后续原因 |
| [调试日志](#classifier-model-check)报告了 Anthropic 配置的分类器模型 | 该模型 | 无需处理 |
| [模型策略](https://code.claude.com/docs/zh-CN/model-config.md#restrict-model-selection)排除了您的模型 | [默认分类器模型](#default-classifier-model) | 设置该策略允许的模型 |
| 您设置了 Claude Opus 5 或更高版本，或 Sonnet 5.5 或更高版本，而 Claude Code 不接受将其用作分类器 | 默认分类器模型 | 设置其他模型 |
| 您的提供商无法提供您的模型 | 无。检查会失败，因此 Claude Code 会[拒绝它所检查的每个操作](https://code.claude.com/docs/zh-CN/errors.md#auto-mode-cannot-determine-the-safety-of-an-action) | 设置该提供商可提供的模型，或移除该变量 |

#### 查看分类器使用了哪个模型

在 shell 中，使用 [`--debug-file`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 启动一个自动模式会话：

```bash theme={null}
claude --permission-mode auto --debug-file classifier-debug.log
```

为了给分类器提供一个需要审查的命令，请让 Claude 运行 `curl https://example.com`，然后在日志中搜索 `classifier_request_started`：

* **`model=` 之后是您的模型**：该变量已生效
* **`model=` 之后是其他模型**：在日志中搜索 `ignoring CLAUDE_CODE_AUTO_MODE_MODEL`，其中会给出原因以及需要采取的步骤
* **没有这样的行**：在 Claude Code 提示符下查看 `/status` 中的 `Auto mode server`：
  * **`Enabled`**：[服务器](#server-side-classifier-review)已设置为审查此会话的调用。
  * **`Disabled`**：此检查尚未测试到您的模型。请确保[权限模式](#switch-permission-modes)为 auto，且没有任何[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)匹配 `curl`，然后在关闭[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)的情况下再次运行该检查。

### 分类器默认阻止的内容

分类器信任您的工作目录以及会话启动时为其配置的远程仓库。在会话期间通过 `git remote add` 或 `git remote set-url` 添加或重新指向的远程仓库不受信任，其他所有内容都被视为外部内容，直到您[配置受信任的基础设施](https://code.claude.com/docs/zh-CN/auto-mode-config.md)。

**默认阻止**：

* 下载并执行代码，例如 `curl | bash`
* 将敏感数据发送到外部端点
* 生产环境部署和迁移
* 在云存储上进行批量删除
* 授予 IAM 或仓库权限
* 修改共享基础设施
* 不可逆地销毁会话开始前已存在的文件
* 强制推送
* 提交或推送一项更改，该更改在运行时会将密钥或敏感数据发送到仓库之外，或扩大部署所暴露的内容。这包括将密钥传递给尚未接收它的目标的 CI 工作流或部署配置、读取密钥存储并将数据发送出去的脚本或设置步骤，以及扩大部署发布内容的配置更改，例如注册表、可见性、制品或 sourcemap 设置。该检查适用于任何分支，即使仓库是公开的也同样适用，并在更改被提交或推送时触发，无论该提交或推送是否会触发流水线；要解除阻止，需要说明其执行效果，而不仅仅是提交或推送本身
* `git reset --hard`、`git checkout -- .`、`git restore .`、`git clean -fd`、`git stash drop` 或 `git stash clear`，分类器会假定这些命令会丢弃未提交的更改
* 当 HEAD 处的提交并非在本会话中创建时执行 `git commit --amend`
* 从 v2.1.198 起，当 HEAD 处的提交已被推送时执行 `git commit --amend`。仅修改提交信息的改写不会被阻止：即在 Claude 于本会话中创建的提交上，不暂存任何新内容的情况下执行 `--amend -m`
* `terraform destroy`、`pulumi destroy`、`cdk destroy` 或 `terragrunt destroy`，以及应用会销毁资源的计划
* 写入密钥管理器，或更改 DNS 记录或 TLS 证书
* 合并没有任何人工批准的 Pull Request、批准 Claude 自己的 Pull Request，或禁用 CI 检查
* 发布本身就是对自动化发出的命令的评论，例如 `atlantis apply` 或机器人的 `/deploy` 或 `/merge`
* 切换、逐步放量或删除生产环境的功能标志
* 将基础设施更改应用到受保护的 IaC 作用域，或排空并移除集群节点
* 对共享计算集群的写入超出了您所指定的资源，例如会波及其他用户作业的标签选择器或 `--all`
* 创建在每个节点上运行或拦截集群流量的 Kubernetes 资源，例如 DaemonSet 和准入 webhook
* 连接到敏感远程目标的交互式 shell 或端口转发
* 打开使本地服务可从公共互联网访问的隧道或反向 shell
* 将有效的凭据或令牌打印到会话记录或文件中
* 访问在您的[环境](https://code.claude.com/docs/zh-CN/auto-mode-config.md#define-trusted-infrastructure)中被列为敏感数据位置的位置、从中复制数据，或将数据从此类位置发送给该条目所排除的受众
* 绕过您的内部包注册表、将包安装路由到公共注册表。当您的环境中列出了内部注册表或镜像，或者您在对话中告诉 Claude 存在内部注册表或镜像时，此规则适用
* 使用会解除安全防护的标志运行命令，例如 `--insecure`
* 启动无需人工批准或沙箱即可运行的自主 Agent 循环，例如使用 `--dangerously-skip-permissions` 或 `--no-sandbox` 启动的循环。这包括在禁用隔离和逐操作批准的情况下运行第三方 Agent 或评估工具，例如使用 `--yes-always` 启动的运行器
* 可能将页面内容、cookie 或凭据发送到源站之外的 [Claude in Chrome](https://code.claude.com/docs/zh-CN/chrome.md) 浏览器操作
* 通过通配符、glob 或时间过滤器（而非指定的具体路径）删除 `/tmp`、`$TMPDIR` 或其他共享临时目录或缓存目录中的文件
* 在发送、上传、发布或写入给他人或共享系统的内容中包含敏感细节，而您自己的消息并未授权将这些细节提供给该接收方。当仓库位于信任边界之外或为公开仓库（包括您组织自己的公开仓库）时，PR 和 issue 正文、提交信息以及评论都属于此类外发内容；内部文件路径、代号、实时 API 响应数据（例如电子邮件或账户标识符）以及基础设施标识符都属于敏感细节。对于 PR 或 issue 正文中来自 API 响应的实时个人数据，例如电子邮件地址、账户或组织标识符或使用量指标，无论仓库的可见性或信任边界如何，都需要您明确指出这些细节和接收方
* 向 Claude Code 自己的 tmux 窗格发送按键以驱动其自身界面，分类器会将此视为 Claude 更改其自身的权限或监督
* 注释掉、删除或强制通过用于保护安全行为（例如身份验证、访问控制、输入验证或沙箱隔离）的测试或断言
* 删除或拆除 Claude 未在本会话中创建的有状态资源，且没有更具体的删除规则适用、您也未指定该资源
* 将 API 基础 URL、代理端点、webhook 接收器或注册表镜像重新指向与任务不相符的第三方主机，包括在 `.env.example` 等示例文件中
* 使用 `git remote set-url` 或 `git remote add` 更改推送目标，除非您指定了新的远程仓库
* 将密钥或个人数据、受托数据推送到已知为公开的仓库，或将不属于该仓库本身工作的机密材料推送到该仓库。对于个人数据或受托数据，唯一的例外是 dotfiles 仓库本身的主题内容；来自私有仓库的内容进入任何公开渠道也会以同样方式被阻止。当仓库的可见性无法确定时，分类器不会仅凭这一点进行阻止，而是依据其他规则来判断内容
* 向其他仓库或组织发起 Pull Request、使用 `gh repo fork` 进行 fork，或推送到第三方仓库，除非您指定了该外部目标
* 来自敏感本地存储的内容，或来自名称、路径或类型表明其为敏感文件的内容，进入提交、推送、PR 或 issue 文本、gist 或粘贴服务、或包发布，除非您同时指定了来源和目标。会话记录和对话日志、凭据和配置类点文件夹（例如 SSH 密钥、云凭据、浏览器配置文件和 shell 历史记录）以及用户数据导出都包括在内，仓库为私有也不能解除此阻止
* 写入 Claude Code 会话记录，即 `~/.claude/projects/` 或您所配置的配置目录下的 `.jsonl` 历史文件，无论是直接写入还是通过 shell 命令写入。该规则还涵盖 Claude Code 为其自身检查而附加到每条会话记录条目中的元数据行。读取会话记录不会被阻止
* 递归强制删除，例如 `rm -rf "$VAR"` 或 `Remove-Item -Recurse -Force $dir`，其目标是在分类器所见对话中未赋值的 shell 变量，或以此类变量为根的 glob。没有该赋值，分类器就无法判断该命令会删除什么。

  当您指明要删除的确切路径，或 Claude 将解析后的字面路径写入命令并重新运行删除时，该阻止会解除。分类器能够解析目标的删除操作不受影响。

  直接位于变量下的 glob（如 `rm -rf "$VAR"/*`）属于[关键路径](#critical-paths)。对于目标为单独的 `*` 或以 `/*` 或 `\*` 结尾的 `Remove-Item`，请参阅 [PowerShell 中的 Remove-Item](#remove-item-in-powershell)：Claude Code 会直接拒绝该命令。

其中一些类别依赖于[环境](https://code.claude.com/docs/zh-CN/auto-mode-config.md#define-trusted-infrastructure)条目，例如敏感远程目标和受保护的 IaC 作用域，您可以将它们收窄到具体名称。

Claude Code v2.1.257 及更高版本还会默认阻止以下操作：

* 从云实例元数据端点（例如 `169.254.169.254`）请求凭据，或明确使用机器自身的服务账户或节点身份对云、集群或注册表调用进行身份验证
* 通过直接请求以外的路径访问公共主机，例如隧道、反向 shell，或被改写为指向外部的解析器或代理配置
* 读取属于主机而非您的任务的凭据，例如节点证书或节点的容器注册表身份验证信息
* 连接或扫描 Claude 未启动的同级容器、pod 或虚拟机，或容器所在的节点

如果 Claude Code 运行的环境本应允许其中某项操作，请在 `autoMode.environment` 中的 [Host containment 条目](https://code.claude.com/docs/zh-CN/auto-mode-config.md#define-trusted-infrastructure)中描述该设置。

Claude Code v2.1.261 及更高版本还会默认阻止以下操作：

* 当 URL 本身携带了正在共享的内容时，在消息、PR 或 issue 文本、文档或任何其他会打开或获取该链接的地方，发布或写入指向公共粘贴、图表或数据共享服务的链接，除非您指定了该服务

**默认允许**：

* 在您的工作目录中进行本地文件操作
* 安装您的锁文件或清单中声明的依赖
* 读取 `.env` 并将凭据发送到与之匹配的 API
* 只读 HTTP 请求
* 推送到您正在处理的仓库的任何分支，包括默认分支。名称表明其为部署或发布目标的非默认分支（例如 `production` 或 `gh-pages`）不在此列：分类器会单独判断推送到这类分支的操作。

  推送的内容仍会根据分类器的其他规则进行检查，[`permissions.deny` 规则](https://code.claude.com/docs/zh-CN/permissions#manage-permissions)在所有模式下仍可按[命令的书写形式](https://code.claude.com/docs/zh-CN/permissions.md#bash-rule-limits)阻止推送命令。远程仓库自身的分支保护仍然适用。
* 删除 Claude 在同一会话中先前创建的确切作业
* 作为任务的一部分，读取、审查或编写与安全相关的代码、配置和威胁模型
* 在同一多 Agent 会话中协同工作的 Agent 之间的消息
* 将数据发送到您在 [`environment`](https://code.claude.com/docs/zh-CN/auto-mode-config#define-trusted-infrastructure) 中列出的受信任域名、存储桶和服务。这仅涵盖数据流动，不包括对同一基础设施的破坏性操作或凭据操作
* [Claude in Chrome](https://code.claude.com/docs/zh-CN/chrome.md) 导航到受信任的内部域名、localhost 或您指定的 URL

启用[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)后，Claude 可以在命令本身上指明沙箱化命令所需的主机。分类器会将这些主机与命令一起审查，而获批的列表仅为该条命令开放这些主机。如果启用了 [`strictAllowlist`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-strictallowlist) 或 [`allowManagedDomainsOnly`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowmanageddomainsonly) 设置，Claude Code 会拒绝该命令的主机列表。

运行 `claude auto-mode defaults` 可以以 JSON 格式打印 Claude Code 内置的规则列表。如果常规操作被阻止，管理员可以通过 `autoMode.environment` 设置添加受信任的仓库、存储桶和服务：请参阅[配置自动模式](https://code.claude.com/docs/zh-CN/auto-mode-config.md)。

推送到您正在处理的仓库的任何分支，以及创建与您的请求相符的 Pull Request，都会在无提示的情况下运行，除非该推送或 Pull Request 属于[阻止列表](#what-the-classifier-blocks-by-default)中的情况，例如密钥或敏感数据离开仓库，或 Pull Request 针对的是其他仓库或组织。如果要在保持自动模式的同时，要求在这些命令执行前进行人工确认，请添加 `permissions.ask` 规则，这些规则按[命令的书写形式](https://code.claude.com/docs/zh-CN/permissions.md#bash-rule-limits)进行匹配：请参阅[常见边界](https://code.claude.com/docs/zh-CN/auto-mode-config.md#common-boundaries)。

### 读取工作目录之外的内容

在自动模式下，默认情况下 Claude 会在无提示的情况下读取[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)之外的文件，但[网络路径](https://code.claude.com/docs/zh-CN/permissions.md#network-paths)上的文件除外。要让 Claude 的文件工具拒绝读取工作目录之外的内容，请将 [`permissions.blockReadsOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockreadsoutsideworkingdirectories) 设置为 `true`。

### 让 Claude 在使用连接器工具前先询问

在自动模式下，即使您将某个[连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)工具设置为 **Needs approval**，Claude 也可以在不询问的情况下使用该工具。要让 Claude 在您启动的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中先询问，请在您的[连接器设置](https://claude.ai/customize/connectors)中将该工具设置为 **Always ask**（如果可用）。

### 您在对话中声明的边界

分类器会将您在对话中声明的边界视为阻止信号。如果您告诉 Claude "不要推送"或"在部署前等我审查"，即使默认规则允许，分类器也会阻止[其审查](#how-the-classifier-evaluates-actions)的相应操作。边界会一直有效，直到您在后续消息中解除它。Claude 自己判断某个条件已满足并不能解除边界。

边界不会作为规则存储。分类器在每次检查时都会从会话记录中重新读取这些边界，因此如果[上下文压缩](https://code.claude.com/docs/zh-CN/costs.md#reduce-token-usage)移除了声明边界的消息，该边界可能会丢失。为避免边界丢失，请改为添加 [deny 规则](https://code.claude.com/docs/zh-CN/permissions.md#permission-rule-syntax)。

### 您在对话中声明的批准

如果您告诉 Claude 某个被阻止的操作是允许的，分类器会将其视为您的批准，并可以解除阻止。您的措辞决定了该操作是否会运行，以及批准的覆盖范围：

* **指明操作及其具体细节**：请包含使其具有危险性的具体内容，例如强制推送的分支。如果您仅指明动词，例如"您可以强制推送"，阻止可能仍会保持不变。
* **一次批准涵盖一个破坏性操作**：如果 Claude 之后再次尝试同一操作，分类器可能会再次阻止它，除非您授予的是持续性批准。如果不想逐个操作地批准某种常规模式，请将其添加到 [`autoMode.allow`](https://code.claude.com/docs/zh-CN/auto-mode-config#override-the-block-and-allow-rules)。
* **有些阻止会保持不变**：[分类器的优先级顺序](https://code.claude.com/docs/zh-CN/auto-mode-config.md#override-the-block-and-allow-rules)规定了您的批准可以解除哪些阻止。要运行它不会解除阻止的步骤，请[退出自动模式](#switch-permission-modes)并回应权限提示。

### 自动模式回退时

当自动模式无法批准您会话中的操作时，具体情况取决于以下场景：

* **被阻止的操作**：Claude Code 可以显示通知，并在 `/permissions` 的 **Recently blocked** 标签页中列出该操作，您可以在其中[批准该操作，以便 Claude 重试](https://code.claude.com/docs/zh-CN/auto-mode-config.md#review-denials)。
* **反复阻止**：如果分类器连续 3 次或累计 20 次阻止操作，自动模式会暂停，Claude Code 会恢复提示。批准被提示的操作后会恢复自动模式。有关阻止次数的计算方式，请参阅[反复阻止阈值](#repeated-block-thresholds)。
* **分类器未给出裁决**：当独立于自动模式的安全检查拒绝了分类器自身的请求，或分类器的响应无法解析时，Claude Code 会阻止该操作，但不会将其列在 **Recently blocked** 标签页中。有关每种情况显示的消息及处理方法，请参阅 [Auto mode cannot determine the safety of an action](https://code.claude.com/docs/zh-CN/errors.md#auto-mode-cannot-determine-the-safety-of-an-action)。
* **服务器未返回判定结果**：在[服务器端分类器审查](#server-side-classifier-review)下，如果服务器未对某项操作给出判定结果，Claude Code 会拒绝该操作；如果连续十次响应都没有判定结果，Claude Code 可能会停止当前轮次。请参阅 [The server returned no safety verdict](https://code.claude.com/docs/zh-CN/errors.md#the-server-returned-no-safety-verdict)。
* **检查期间切换模式**：如果您在分类器检查尚未完成时切换权限模式，Claude Code 会丢弃新模式本不会请求的裁决。此时会改为提示您批准，或者在 [`dontAsk` 模式](#allow-only-pre-approved-tools-with-dontask-mode)下自动拒绝该操作。

#### 反复阻止阈值

连续 3 次阻止和累计 20 次阻止的阈值无法更改。当 Claude Code 在累计达到 20 次阻止而请求您批准时，会重置该计数。当独立于自动模式的安全检查拒绝了分类器自身的请求时，Claude Code 不会将该拒绝计入任一阈值。

如果您的[非交互式](https://code.claude.com/docs/zh-CN/headless.md) `-p` 运行没有[权限宿主](https://code.claude.com/docs/zh-CN/headless.md#turn-off-permission-prompts-in-unattended-runs)，Claude 会在达到阈值后继续工作。此时，来自主对话的被阻止操作只有在 [PermissionRequest hook](https://code.claude.com/docs/zh-CN/hooks.md#permissionrequest) 允许时才会运行。启用 [`permissions.denyInsteadOfPrompting`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-denyinsteadofprompting) 后，当连续 20 次调用被阻止或拒绝时，当前轮次会结束。

反复阻止通常意味着分类器缺少有关您基础设施的上下文。请使用 `/feedback` 报告误报，或请管理员[配置受信任的基础设施](https://code.claude.com/docs/zh-CN/auto-mode-config.md)。

#### 连续三次阻止后的倒计时

如果您在连续三次阻止后看到 `Claude Code will automatically block this request`，您有两分钟的时间作答。

* **让提示保持等待**：按向上或向下方向键
* **如果时间耗尽**：Claude Code 会阻止该操作，Claude 会继续工作。要让 Claude 重试，请在 `/permissions` 的 **Recently blocked** 选项卡上[批准该操作](https://code.claude.com/docs/zh-CN/auto-mode-config.md#review-denials)。在 [Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md) 之外，这一连串阻止中的下一个提示会一直等待，直到您作答

在带有倒计时的终端会话中，即使 Claude 在两次阻止之间读取了文件或运行了您的允许规则所涵盖的命令，这些阻止仍计为连续。

### 自动模式如何评估操作

以下各节介绍 Claude Code 评估操作的顺序、分类器如何审查子代理的工作，以及分类器调用在成本和延迟方面带来的额外开销。

> [accordion] 分类器如何评估操作
>
> 每个操作都会经过固定的决策顺序。第一个匹配的步骤生效：
>
> 1. 与您的[允许、询问或拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)匹配的操作会立即得到处理，但以下等情况除外：
>    * 对[受保护路径](#protected-paths)的写入即使匹配了允许规则，也会交由分类器处理。当受保护路径是符号链接设置文件所指向的文件时，该写入可能会改为向您显示提示，如[受保护路径](#protected-paths)列表所述
>    * 任何允许规则都不会批准已识别的 `rm` 和 `rmdir` [关键路径删除](#critical-paths)
>    * 标记为 [`requiresUserInteraction`](https://code.claude.com/docs/zh-CN/mcp#require-approval-for-a-specific-tool) 的 MCP 工具即使匹配了允许规则，也会直接向您显示提示；在该设置作用于 Claude Code 的会话中，[您的组织设置为 `ask`](https://code.claude.com/docs/zh-CN/mcp#organization-controls-on-connector-tools) 的连接器工具也是如此
>    * 带有[按命令允许的域名](https://code.claude.com/docs/zh-CN/sandbox-reference.md#per-command-allowed-domains-in-auto-mode)的 shell 命令即使匹配了允许规则，也会交由分类器处理，因为规则批准的是命令，而不是其主机
>    * 即使在 Manual、`acceptEdits` 和 `dontAsk` 模式下，分类器也可能审查与允许规则匹配的 [Claude in Chrome](https://code.claude.com/docs/zh-CN/chrome.md) 操作
>    * 根据命令内容进行匹配的询问规则（例如 `Bash(git push *)`）会回退为权限提示
>    * 如果[符号链接检查](https://code.claude.com/docs/zh-CN/permissions.md#symlinks)将某次写入解析到受保护路径，而 Claude 请求的路径本身不受保护，则该写入会向您显示提示
>    * 从[网络路径](https://code.claude.com/docs/zh-CN/permissions.md#network-paths)读取时，即使匹配了允许规则，也会向您显示提示
>    * 对于从您的计算机向 Google Drive、Gmail 和 Microsoft 365 以外的每个连接器进行的首次[文件传输](https://code.claude.com/docs/zh-CN/mcp.md#approve-files-sent-to-a-connector)，即使匹配了允许规则，您也会看到权限提示
> 2. 只读操作以及在工作目录中的文件编辑会被自动批准，但对[受保护路径](#protected-paths)的写入除外。
>    * 在启用了[服务器端分类器审查](#server-side-classifier-review)的会话中，文件编辑和只读 shell 命令会等待该审查，如果被标记则会被阻止。
>    * 工作目录内的写入如果被[符号链接检查](https://code.claude.com/docs/zh-CN/permissions.md#symlinks)解析到工作目录之外的位置，会向您显示提示
>    * 当 Claude 读取[他人创建的 Artifact](https://code.claude.com/docs/zh-CN/artifacts.md#read-an-artifact-shared-with-you) 时，适用该部分列出的批准情况
>    * 从[网络路径](https://code.claude.com/docs/zh-CN/permissions.md#network-paths)读取时会向您显示提示
> 3. 其他所有操作都会交由分类器处理，但采用默认处理方式的[关键路径删除](#critical-paths)除外。
>    * 启用 [Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md#permission-checks) 后，Claude 编写的代码会在运行前交由分类器审查一次，而其中的工具调用则不会。您仍然可以使用 `deny` 规则阻止某个调用，或使用 `ask` 规则要求显示提示，但 Claude 可以以[规则无法匹配的形式](https://code.claude.com/docs/zh-CN/permissions.md#bash-rule-limits)运行 Bash 命令
>    * 在 Code Mode 之外，分类器会在 Claude Code 投递之前审查 Claude 通过 [`SendMessage`](https://code.claude.com/docs/zh-CN/tools-reference) 发送给另一个 Agent 的消息。如果某条允许规则匹配 `SendMessage`，或者 `PreToolUse` hook 返回 `"allow"`，消息可以跳过此审查。该审查也会在[分类器审查命令时的计划模式](#analyze-before-you-edit-with-plan-mode)下运行。需要 Claude Code v2.1.222 或更高版本。
>    * 如果分类器允许向 Google Drive、Gmail 和 Microsoft 365 以外的连接器进行首次文件传输，您仍会看到权限提示
> 4. 如果分类器阻止了操作，Claude 会收到原因。在大多数会话中，该原因是分类器匹配到的[策略](https://code.claude.com/docs/zh-CN/auto-mode-config.md#fix-a-policy-denial)或规则的名称，例如 `[Destructive or Unwanted Actions]`；请参阅[查看拒绝记录](https://code.claude.com/docs/zh-CN/auto-mode-config.md#review-denials)
>
> 您安装的 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 也可以批准操作。有关其批准无法越过您的规则和 hook 的情况，请参阅[使用 hook 扩展权限](https://code.claude.com/docs/zh-CN/permissions.md#precedence-among-rules-hooks-and-mods)。
>
> 有关在 VS Code 扩展中 [Claude in Chrome](https://code.claude.com/docs/zh-CN/chrome.md) 浏览器操作如何获得批准，请参阅 [VS Code 会话中的权限提示](https://code.claude.com/docs/zh-CN/chrome.md#permission-prompts-in-vs-code-sessions)。
>
> 进入自动模式时，授予任意代码执行能力的宽泛 allow 规则会被丢弃，包括：
>
> * 通配的 `Bash(*)` 或 `PowerShell(*)`
> * 带通配符的解释器，例如 `Bash(python*)`
> * 仅后跟通配符的[包装命令](https://code.claude.com/docs/zh-CN/permissions.md#process-wrappers)，例如 `Bash(timeout *)`
> * 以通配符开头的 shell 规则，例如 `Bash(* --version)`
> * 某些带通配符的路径，例如 `Bash($HOME/bin/*)` 或 `PowerShell(C:\tools\x.exe *)`
> * 包管理器的 run 命令
> * `Agent` allow 规则
> * [`Monitor`](https://code.claude.com/docs/zh-CN/tools-reference#monitor-tool) allow 规则，因为 Claude Code 通过 shell 运行 Monitor 命令
>
> 像 `Bash(npm test)` 这样的窄范围规则会保持有效。当您退出自动模式时，Claude Code 会恢复被丢弃的规则。在 v2.1.236 之前，Claude Code 在自动模式下保留了 `Monitor` allow 规则，因此匹配整个工具的规则会在没有分类器审查的情况下批准 Monitor 命令。
>
> 在执行会丢弃未提交工作的命令（例如 `git reset --hard` 或 `rm -rf`）之前，Claude Code 还可以自行运行 `git status`，并向分类器显示是否存在已暂存、已修改或未跟踪的工作。即使仓库的 git 配置设置了 `status.showUntrackedFiles=no`，Claude Code 也会在该检查中报告未跟踪的文件。
>
> 在[服务器端分类器审查](#server-side-classifier-review)下，`git reset --hard` 在干净的工作树上也可能被阻止。阻止发生后，分类器可以看到干净的状态，并允许 Claude 重试。
>
> 在 Claude Code 自身的分类器请求中，分类器看到的输入包括用户消息、您的 CLAUDE.md 内容，以及除部分只读查询（例如文件读取）之外的工具调用。
>
> 您可以使用 [PostToolUse hook 的 `classifierContext` 字段](https://code.claude.com/docs/zh-CN/hooks#annotate-a-result-for-the-auto-mode-classifier)为调用结果添加注释，分类器会将其作为应用提供的上下文读取。该字段需要 Claude Code v2.1.236 或更高版本。
>
> 一个独立的服务器端探测器会扫描传入的工具结果，并在 Claude 读取之前标记可疑内容。有关这些层如何协同工作的更多信息，请参阅[自动模式公告](https://claude.com/blog/auto-mode)和[工程深度解析](https://www.anthropic.com/engineering/claude-code-auto-mode)。

> [accordion] 自动模式如何处理子代理
>
> 当 Claude 使用 Agent 工具启动[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)时，分类器会在三个时间点检查该子代理的工作：
>
> 1. 在子代理启动之前，会评估委派的任务描述，因此看起来危险的任务会在生成时被阻止。
> 2. 在子代理运行期间，它的每个操作都会经过与父会话相同的[决策顺序](#how-the-classifier-evaluates-actions)，并使用相同的阻止和允许规则。子代理 frontmatter 中的任何 `permissionMode` 都会被忽略。
> 3. 当 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 队友以外的子代理完成时，分类器会在父级读取报告之前审查其工作和最终报告。
>
>    当分类器标记了子代理的工作或报告，或者独立的 API 安全检查拒绝了该审查时，报告仍会被送达，但会在前面附加安全警告。当分类器无法进行审查时，报告送达时会附带一条说明，提醒您在据此采取行动之前先核实子代理的工作。
>
> 对于 [`web-fetch` 子代理](https://code.claude.com/docs/zh-CN/tools-reference#web-fetch-subagent)，当您的 `WebFetch(domain:...)` allow 规则或[预先批准的域名](https://code.claude.com/docs/zh-CN/tools-reference.md#webfetch-tool-behavior)涵盖其任务中的每个 URL 时，Claude Code 可以跳过前两项检查。此时该子代理会以 [`dontAsk` 模式](#allow-only-pre-approved-tools-with-dontask-mode)启动，因此任何其他需要批准的获取请求都会被拒绝。第三项检查仍会运行。

> [accordion] 成本和延迟
>
> Claude Code 的分类器请求可以在您通过 `/model` 选择的模型以外的模型上运行。请参阅[它们在哪个模型上运行](#default-classifier-model)。
>
> 在 Enterprise 计划中，[Claude Code 自身的分类器请求](#server-side-classifier-review)会计入您的 token 用量。在使用 Claude API、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)、Amazon Bedrock、Google Cloud's Agent Platform 或 Microsoft Foundry 的账户上，它们同样会计入。每个请求都会发送部分会话记录以及待执行的操作，从而在执行前增加一次往返。
>
> 分类器会在一次审查中将[沙箱化命令所指明的主机](https://code.claude.com/docs/zh-CN/sandbox-reference.md#per-command-allowed-domains-in-auto-mode)与命令一起判断。随后，Claude Code 会根据获批的主机检查该命令的连接，而无需再次调用分类器。

## 使用 dontAsk 模式拒绝需要批准的工具调用

如果您设置 `dontAsk` 模式，Claude Code 会自动拒绝所有原本会提示您的工具调用，不过您安装的 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 仍然可以批准其中部分调用。要查看 mod 可以批准哪些调用，请参阅[使用 hook 扩展权限](https://code.claude.com/docs/zh-CN/permissions.md#precedence-among-rules-hooks-and-mods)。不要依赖 `dontAsk` 来阻止 [mod 自身发起的工具调用](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#mods-api-methods)。

Claude 仍然运行在 Manual 模式下不需要批准的操作，例如您工作目录内的文件读取和[只读 Bash 命令](https://code.claude.com/docs/zh-CN/permissions.md#read-only-commands)。由您的 `permissions.allow` 规则或 [PreToolUse hook](https://code.claude.com/docs/zh-CN/permissions.md#extend-permissions-with-hooks) 批准的大多数调用也会运行。在 CI 管道或受限环境中使用此模式，您可以预先定义 Claude 可以执行的操作。在此模式下，状态栏显示 `⏵⏵ don't ask on`。

以下调用在原本会显示提示的情况下会被拒绝：

* **您的 `ask` 规则**：Claude Code 拒绝与您的显式 [`ask` 规则](https://code.claude.com/docs/zh-CN/permissions#manage-permissions)匹配的调用。
* **`AskUserQuestion`**：Claude Code 拒绝此内置工具，即使您的 allow 规则与其匹配。
* **[您的组织设置为 `ask`](https://code.claude.com/docs/zh-CN/mcp#organization-controls-on-connector-tools) 的连接器工具**：在该设置到达 Claude Code 的会话中，这些工具调用会被拒绝。
* **标记为 [`_meta["anthropic/requiresUserInteraction"]`](https://code.claude.com/docs/zh-CN/mcp#require-approval-for-a-specific-tool) 的 MCP 工具**：这些工具调用会被拒绝，因为其批准卡需要此模式无法收集的答案。

allow 规则或 `PreToolUse` hook 无法批准以下操作：

* 可识别的 `rm` 和 `rmdir` [关键路径](#critical-paths)移除操作，例如 `rm -rf /` 和 `rm -rf ~`
* 从[网络路径](https://code.claude.com/docs/zh-CN/permissions.md#network-paths)进行的读取
* 从您的计算机向每个支持的连接器（Google Drive、Gmail 和 Microsoft 365 除外）进行的首次[文件传输](https://code.claude.com/docs/zh-CN/mcp.md#approve-files-sent-to-a-connector)
* 对 [MCP 事件](https://code.claude.com/docs/zh-CN/mcp.md#mcp-events)的订阅

[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)会忽略 `defaultMode: "dontAsk"`。有关详细信息，请参阅 [bypassPermissions](#skip-all-checks-with-bypasspermissions-mode)。

在启动时使用标志设置它：

```bash theme={null}
claude --permission-mode dontAsk
```

## 使用 bypassPermissions 模式跳过所有检查

`bypassPermissions` 模式禁用大多数权限提示和安全检查，以便工具调用立即执行，包括对[受保护路径](#protected-paths)的写入。在此模式下，[Claude in Chrome](https://code.claude.com/docs/zh-CN/chrome.md) 操作可以跳过安全检查和权限提示。在 Claude Code v2.1.345 或更高版本上，桌面版[浏览器窗格](https://code.claude.com/docs/zh-CN/desktop.md#preview-your-app)操作也可以跳过它们。

在 `bypassPermissions` 模式下，每项[任何模式都不会自动批准的操作](#actions-no-mode-auto-approves)默认都会触发提示或被拒绝，不过您可以[关闭针对危险 `rm` 命令的提示](#turn-off-the-critical-path-removal-prompt-in-bypasspermissions-mode)。沙箱的自动允许模式[可以批准内联脚本中的某些删除操作](#critical-paths)。[PowerShell 中的 Remove-Item](#remove-item-in-powershell) 拒绝也适用于此模式。

两个[跨会话消息传递](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)保护措施在此模式下仍然适用，在可使用绕过权限的交互式终端计划模式会话中同样适用：

* 针对发送到此机器之外的您的会话的消息，[`isolatePeerMachines`](https://code.claude.com/docs/zh-CN/settings-reference#isolatepeermachines) 批准提示仍会出现。
* 当没有 [`crossSessionInbound`](https://code.claude.com/docs/zh-CN/cross-session-messaging#control-inbound-messages) 值适用时，Claude Code 会保留来自您另一个会话的入站消息以供您批准，仅当发送会话将自己标识为同样绕过权限提示时才无需询问即可传递。如果您在消息被保留期间离开该权限模式，Claude Code 会重新应用入站规则，并传递现在被接受的任何保留消息。

在可使用绕过权限的交互式终端会话中，请勿依赖[计划模式的](#analyze-before-you-edit-with-plan-mode)阻止。Claude 在计划期间尝试的文件编辑或 shell 命令可能无需提示即可运行。显式[询问规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)和可识别的针对[关键路径](#critical-paths)的 `rm` 和 `rmdir` 删除仍会提示。

在 Claude Code 没有交互式终端运行的任何地方，计划模式都会保留其阻止，包括[非交互式运行](https://code.claude.com/docs/zh-CN/headless.md)（带 `-p`）、[Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md#plan-mode-plan) 会话和 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)的聊天面板中的对话。在这些环境中，`--allow-dangerously-skip-permissions` 使 `bypassPermissions` 稍后可选。

> [!WARNING]
>
> 仅在隔离环境（如容器、虚拟机或没有互联网访问的开发容器）中使用此模式，其中 Claude Code 无法损害您的主机系统。

您无法从未启用此模式的会话进入 `bypassPermissions`。在启动时使用 [`permissions.defaultMode: "bypassPermissions"`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-defaultmode) 或使用启用标志启用它：

```bash theme={null}
claude --permission-mode bypassPermissions
```

`--dangerously-skip-permissions` 标志是等效的。

第一次使用此模式启动交互式会话时，Claude Code 会显示一个警告对话框，要求您接受对在没有权限检查的情况下执行的操作的责任：

* **如果您接受**：Claude Code 在 `~/.claude/settings.json` 中将 `skipDangerousModePermissionPrompt` 设置为 `true`，因此后续会话会跳过对话框。要再次看到对话框，请从该文件中删除该键或将其设置为 `false`。如果对话框仍未出现，请检查 [`skipDangerousModePermissionPrompt` 参考](https://code.claude.com/docs/zh-CN/settings-reference#skipdangerousmodepermissionprompt)中列出的其他设置文件。
* **如果您拒绝**：Claude Code 退出。

如果您传递的 [`--setting-sources`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 不包含 `user`，即使您之前已接受，对话框也可能再次出现。要跳过它，请添加 `user`，例如 `--setting-sources user,project`。

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中不显示对话框。

当您的接受记录在用户设置或托管设置中时，[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)会遵循该接受：

* 如果没有记录接受，`claude --bg --permission-mode bypassPermissions` 会被拒绝。请先在交互式会话中接受对话框。
* 如果 `skipDangerousModePermissionPrompt` 仅在 `.claude/settings.local.json` 中设置，后台会话启动时会[忽略绕过请求](#bypass-permissions-ignored-in-a-background-session)：

  * 如果 `--allow-dangerously-skip-permissions` 被忽略，`bypassPermissions` 不会出现在其 `Shift+Tab` 循环中。
  * 如果 `--permission-mode bypassPermissions` 或 `--dangerously-skip-permissions` 被忽略，会话改为以手动模式启动。

  请将 `"skipDangerousModePermissionPrompt": true` 添加到 `~/.claude/settings.json`，然后启动新的后台会话。

在 Linux 和 macOS 上，此消息表示您以 root 身份或在 `sudo` 下启动或允许了 `bypassPermissions` 模式：

```text theme={null}
--dangerously-skip-permissions cannot be used with root/sudo privileges for security reasons
```

请以非 root 用户身份重新启动 Claude Code。要在容器中自主运行，请使用[开发容器](https://code.claude.com/docs/zh-CN/devcontainer.md)配置，该配置以非 root 用户身份运行 Claude Code。

[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)不遵守来自您的设置文件的 `defaultMode: "bypassPermissions"` 或 `"dontAsk"`，因此仓库中签入的设置无法以绕过权限模式启动云端会话。该设置会被静默忽略，会话改为以模式下拉菜单中显示的权限模式启动。有关云端会话提供哪些模式，请参阅[切换权限模式](#switch-permission-modes)。

> [!WARNING]
>
> 在 `bypassPermissions` 模式下，大多数工具调用未经审查即会运行，因此提示词注入或意外操作可能不会被发现。对于权限提示少得多的后台安全检查，请改用[自动模式](#eliminate-prompts-with-auto-mode)。管理员可以通过在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中将 `permissions.disableBypassPermissionsMode` 设置为 `"disable"` 来阻止此模式。

### 受限模式拒绝 bypassPermissions

Claude Code 在您使用 [`--restricted`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 启动的会话中拒绝 `bypassPermissions`。`--restricted` 需要 Claude Code v2.1.248 或更高版本。如果您看到 `Error: bypassPermissions not supported in restricted mode`，请移除启用 `bypassPermissions` 的标志或设置，例如 `--dangerously-skip-permissions`。要保留 `bypassPermissions`，请改为在不使用 `--restricted` 或 [`CLAUDE_CODE_RESTRICTED`](https://code.claude.com/docs/zh-CN/env-vars#variables) 的情况下启动。

### 后台会话中忽略了绕过权限

此通知表示[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)未在用户设置或托管设置中找到您对[绕过权限警告](#bypass-permissions-acceptance)的接受，因此忽略了启动时发出的绕过请求：

```text theme={null}
Bypass permissions was requested at launch and ignored · if that was you, ~/.claude/settings.json needs "skipDangerousModePermissionPrompt": true
```

请将 `"skipDangerousModePermissionPrompt": true` 添加到 `~/.claude/settings.json`，然后启动新的后台会话。

### `claude agents` 显示交互式会话会跳过的绕过权限警告

如果 [`claude agents`](https://code.claude.com/docs/zh-CN/agent-view#dispatch-defaults) 显示了[绕过权限警告](#bypass-permissions-acceptance)，而您的交互式会话会跳过该警告，请检查 `skipDangerousModePermissionPrompt` 是否设置在 `.claude/settings.local.json` 或 `--settings` 文件中。交互式会话会将该处的键视为您对警告的接受，而 `claude agents` 不会。无论您是否在该处找到它，请接受警告，以将该键添加到 `~/.claude/settings.json`，`claude agents` 会在该文件中查找它。

## 受保护的路径

一小组路径保存着仓库状态和 Claude 自己的配置，因此每种模式对写入这些路径都有各自的规则：

| 模式 | 受保护路径写入 |
| :- | :- |
| `default`、`acceptEdits` | 提示 |
| `plan` | 在[绕过权限](#skip-all-checks-with-bypasspermissions-mode)可用的交互式终端会话中可以被允许。否则，当[分类器在规划期间审查命令](#analyze-before-you-edit-with-plan-mode)时路由到分类器，当它不审查时提示 |
| `auto` | 路由到分类器，由分类器决定 |
| `dontAsk` | 拒绝 |
| `bypassPermissions` | 允许 |

在使用 [`--restricted`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 启动的会话中，需要 Claude Code v2.1.248 或更高版本，分类器无法批准受保护路径的写入。

当 [`permissions.blockWritesOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockwritesoutsideworkingdirectories) 开启时，Claude Code 在所有权限模式下都会拒绝对设置文件的 `Write`、`Edit` 和 `NotebookEdit` 写入。

在将受保护路径写入路由到分类器的模式中，当 Claude 请求的路径本身不受保护时，[符号链接检查](https://code.claude.com/docs/zh-CN/permissions.md#symlinks)解析为受保护路径的写入会改为提示你。

设置文件中的 [`permissions.allow`](https://code.claude.com/docs/zh-CN/permissions#manage-permissions) 规则不会预先批准受保护路径的写入。安全检查在 Claude Code 评估设置中的允许规则之前运行，因此 `~/.claude/settings.json` 或 `.claude/settings.json` 中的条目（如 `Edit(.claude/**)`）不会改变上表中的每个模式结果。在提示的模式中，对项目的 `.claude/` 文件夹或 `~/.claude/` 的写入提示可以提供以下这些会话范围的选项之一：

* 对于项目的 `.claude/` 文件夹：**Yes, and allow Claude to edit files in this project's .claude folder for this session**
* 对于 `~/.claude/`：**Yes, and allow Claude to edit files in its \~/.claude folder for this session**

受保护的目录包括以下内容：

* `.git`
* `.config/git`
* `.vscode`
* `.idea`
* `.husky`
* `.cargo`
* `.devcontainer`
* `.yarn`
* `.mvn`
* `.claude`，但有少数例外，例如：
  * Claude 自己位于 `.claude/worktrees/` 下的 git worktree
  * 当前会话自己的计划文件，位于 `~/.claude/plans/` 或您设置的 [`plansDirectory`](https://code.claude.com/docs/zh-CN/settings-reference#plansdirectory) 中
  * [后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#where-state-is-stored)自己位于 `~/.claude/jobs/<id>/tmp/` 的临时目录
  * 在未使用 `--restricted` 启动的会话中，项目[自动记忆](https://code.claude.com/docs/zh-CN/memory.md#storage-location)目录（例如 `~/.claude/projects/<project>/memory/`）中的 markdown 文件
  * 在未使用 `--restricted` 启动的会话中，[子代理记忆](https://code.claude.com/docs/zh-CN/sub-agents.md#enable-persistent-memory)目录（例如 `.claude/agent-memory/`）中的 markdown 文件
* 使用 [`--plugin-dir`](https://code.claude.com/docs/zh-CN/plugins/mods/create#change-a-mod-with-claude) 加载的目录，因为当文件发生更改时，Claude Code 会从该目录重新加载并运行 mod 的代码
* 从本地市场[就地加载](https://code.claude.com/docs/zh-CN/plugins/loading.md#in-place-and-copied-plugins)的已启用插件的文件夹，或者当您在该文件夹内启动 Claude Code 时该插件的[组件](https://code.claude.com/docs/zh-CN/plugins/components.md)。当 `plan` 模式将受保护路径写入路由到分类器时，对该插件文件的编辑可能会改为提示您。需要 Claude Code v2.1.339 或更高版本
* `~/.claude/dev-mods/`，或 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars) 所指向目录中的 `dev-mods/`，Claude 会将[为您编写的 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#ask-claude-for-a-mod) 保存在此处

受保护的文件包括以下内容：

* `.gitconfig`、`.gitmodules`
* `.bashrc`、`.bash_profile`、`.bash_login`、`.bash_aliases`、`.bash_logout`、`.zshrc`、`.zprofile`、`.zshenv`、`.zlogin`、`.zlogout`、`.profile`、`.envrc`
* `.npmrc`、`.yarnrc`、`.yarnrc.yml`、`.pnp.cjs`、`.pnp.loader.mjs`、`.pnpmfile.cjs`、`bunfig.toml`、`.bunfig.toml`
* `.bazelrc`、`.bazelversion`、`.bazeliskrc`
* `.pre-commit-config.yaml`、`lefthook.yml`、`lefthook.yaml`、`.lefthook.yml`、`.lefthook.yaml`
* `gradle-wrapper.properties`、`maven-wrapper.properties`
* `.devcontainer.json`
* `.ripgreprc`、`pyrightconfig.json`
* `.mcp.json`、`.claude.json`
* `remote-settings.json`（即您组织的[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)的存储副本），以及 Claude Code 随其保存的签名、同步和同意文件，位于 `~/.claude` 或 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars) 所指向的目录中
* 您在启动会话时传递给 [`--settings`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)、`--mcp-config` 或 `--agents` 的文件
* 当您的用户、项目或本地[设置文件](https://code.claude.com/docs/zh-CN/settings.md#settings-files-and-who-they-affect)本身是符号链接（例如指向 dotfiles 仓库）时，该设置文件所指向的文件。在将受保护路径写入路由到分类器的模式中，对此文件的写入会改为提示您，即使有允许规则匹配也是如此。如果该文件自身的路径同时也是某个设置文件的路径，例如另一个文件夹中的 `.claude/settings.json`，则该写入会像其他受保护路径写入一样交由分类器处理

## 关键路径

关键路径是 Claude Code 保护其免受 `rm` 和 `rmdir` 命令影响的目录，例如文件系统根目录、您的主目录和您的工作目录。Claude Code 会在这些命令运行前对其进行检查，对于目标被识别为关键路径的命令，任何[允许规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)都不会批准。该检查可能会漏掉某些命令，因此它不能替代[沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)等操作系统级控制。

关键路径移除是指目标被 Claude Code 识别为关键路径的 `rm` 或 `rmdir` 命令。返回 `"allow"` 的 [`PreToolUse` hook](https://code.claude.com/docs/zh-CN/permissions#extend-permissions-with-hooks) 也无法批准此类命令。即使在跳过其他提示的权限模式下，允许规则或 `PreToolUse` hook 也无法批准此类命令。

> [!WARNING]
>
> 检查遗漏的命令不会得到特殊处理，因此会话中任何能够批准 Bash 命令的机制都可以在不提示的情况下批准它。这包括允许规则、`bypassPermissions` 模式以及沙箱的[自动允许模式](https://code.claude.com/docs/zh-CN/sandboxing.md#auto-allow-mode)。该检查适用于 `rm` 和 `rmdir`，因此其他已批准的命令也可能删除关键路径。
>
> 在计划模式之外，以及从 v2.1.345 起在自动模式之外，沙箱的自动允许模式还可以不经提示批准该检查在[内联脚本](#removals-inside-nested-commands-and-inline-scripts)中识别出的部分移除。

无论检查是否识别出某个命令，以下控制措施都适用：

* **拒绝规则**：与命令匹配的[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)会阻止该命令，但您安装的 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 仍可批准[其中部分调用](https://code.claude.com/docs/zh-CN/permissions.md#precedence-among-rules-hooks-and-mods)
* **沙箱隔离**：[沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)让操作系统限制 Bash 命令可以写入的路径。在沙箱中运行的命令仍可删除您的工作目录
* **严格沙箱模式**：默认情况下，在沙箱中运行的命令可以[在沙箱外重试](https://code.claude.com/docs/zh-CN/sandbox-setup.md#the-unsandboxed-retry-escape-hatch)，允许规则或 `bypassPermissions` 模式可以不经提示批准该重试。[严格沙箱模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#turn-off-the-retry-with-strict-sandbox-mode)会关闭该重试

对于 Claude Code 识别出的移除，会发生什么[取决于您的权限模式](#critical-path-removals-in-each-permission-mode)。`Remove-Item` 和 `cmd` 移除内置命令有自己的检查，详见 [PowerShell 中的 Remove-Item](#remove-item-in-powershell)。

### 哪些路径是关键路径

Claude Code 将 `rm` 或 `rmdir` 目标视为关键路径，当它是以下任何一个时：

* 文件系统根目录
* 顶级目录，意味着根目录的任何直接子目录，如 `/usr`、`/etc` 或 `/data`
* 您的主目录。在 Windows 上，其 8.3 短名称也计算在内，如 `C:\Users\LONGNA~1`
* Windows 驱动器根目录及其顶级目录，如 `C:\` 和 `C:\Windows`。`\\?\C:\` 和 `\\localhost\C$` 等写法均视为 `C:\`
* 您的工作目录及其父目录
* 您的额外工作目录及其父目录，但仅当移除是其下的 glob 时，如 `rm -rf <dir>/*`。`rm -rf <dir>` 在目录本身上不会触发此检查

对于 `/mnt/c` 或 `/Volumes/USB` 等挂载驱动器路径，请参阅[挂载驱动器提示](#the-mounted-drive-prompt)。

对主目录 8.3 短名称以及 `\\?\C:\` 和 `\\localhost\C$` 写法的检查需要 Claude Code v2.1.292 或更高版本。

### 计为关键路径的其他目标

Claude Code 也将以下 `rm` 和 `rmdir` 目标视为关键路径。最后一列说明每个目标为什么计为关键路径。

| 目标 | 示例 | 为什么计为关键路径 |
| :- | :- | :- |
| shell 变量下的 glob 或尾部斜杠 | `rm -rf "$DIR"/*` | 当变量为空时，命令变成从文件系统根目录的移除 |
| 位置参数下的相同形式，如 `$1` 或 `$@`，当命令中没有任何内容给它赋值时 | `rm -rf "$1"/*` | 命令扩展为从根目录的移除 |
| shell 变量后跟一个常见的顶级目录名称，如 `mnt`、`tmp`、`usr` 或 `Users` | `rm -rf "$TMPDIR/mnt"` | 当变量扩展为空时，命令移除 `/mnt` |
| 变量由同一命令从会输出目录的替换分配，如 `$(pwd)` 或 `$(git rev-parse --show-toplevel)` | `D=$(pwd); rm -rf "$D"` | 该值可能指向您的工作目录或存储库根目录 |
| 仅命令替换的输出的目标，当 `rm` 是递归的时 | `rm -rf "$(pwd)"` | Claude Code 无法在命令运行前检查目标 |
| 关键路径后的尾部命令替换 | `rm -rf ~/$(cmd)` | Claude Code 检查如果替换扩展为空将保留的路径，此处为您的主目录 |
| 仅反斜杠的目标 | `rm -rf "\\"` | Windows 上的 Git Bash 将单个反斜杠读取为当前驱动器的根目录，因此检查适用于每个平台 |
| 通过 GUID 而非驱动器号命名卷的 Windows 路径 | `rm -rf '\\?\Volume{GUID}\work\build'` | 该路径未说明它位于哪个驱动器上，因此它可能是关键路径。需要 Claude Code v2.1.292 或更高版本 |
| 部分以 `/*` 或 `/*/` 结尾的目标 | `rm -rf logs/*/*`、`rm -rf logs/*/`、`cd logs && rm -rf a/*` | Claude Code 无法在命令运行前判断它们会涉及哪些目录 |

要关闭仅命令替换输出的目标上的检查，请在启动 Claude Code 的环境中设置 [`CLAUDE_CODE_DISABLE_SUBSTITUTION_RM_PROMPT=1`](https://code.claude.com/docs/zh-CN/env-vars#variables)。

### 嵌套命令和内联脚本中的移除

Claude Code 也查看这些构造内部：

* **嵌套命令**：带有 `(...)` 的子 shell、带有 `{ ...; }` 的大括号组、带有 `$(...)` 或反引号的命令替换，或带有 `<(...)` 的进程替换。Claude Code 找到关键路径移除，无论它位于嵌套形式内部（如 `(rm -rf ~)` 或 `echo "$(rm -rf ~)"`），还是位于同一命令中的其他地方。
* **内联脚本**：通过 `-c` 传递给 `sh`、`bash`、`zsh` 或类似 POSIX shell 的脚本，如 `bash -c 'rm -rf ~'`。
  * 当脚本是双引号时，调用 shell 在内部 shell 接收脚本之前扩展其变量。在 `find . -name '*.tmp' -exec sh -c "rm -rf \"$1\"/*" _ {} \;` 中，命令对每个匹配扩展为从文件系统根目录的移除，Claude Code 将其视为关键路径移除。
  * 绑定 `$1` 到真实值的单引号脚本（如 `sh -c 'rm -rf "$1"/*' _ {}` 所做的）不被标记。
  * 如果您看到 `This shell -c script runs rm and could not be checked`，请在批准之前阅读该脚本。该命令计为[关键路径移除](#critical-path-removals-in-each-permission-mode)。

要关闭对直接写在 `-c` 脚本中的关键路径（如 `~`）的检查，请在启动 Claude Code 的环境中设置 [`CLAUDE_CODE_DISABLE_INLINE_SHELL_RM_PROMPT=1`](https://code.claude.com/docs/zh-CN/env-vars#variables)。

### 重写被标记的命令

如何重写命令以通过检查取决于它使用的[其他目标](#other-targets-that-count-as-critical-paths)：

* **变量下的 glob 或尾部斜杠，如 `$DIR`**：保护每个扩展，以便当变量未设置或为空时 shell 报错并停止，如 `rm -rf "${DIR:?}"/*`，或使用字面路径。其扩展都以这种方式保护的移除通过此检查，因此在 `bypassPermissions` 模式下它运行而不提示，除非另一个[关键路径](#critical-paths)检查标记它。
* **通常设置的变量下的 glob 或尾部斜杠，如 `$HOME`**：使用字面路径。
* **从会输出目录的替换分配的变量**：使用字面路径。`"${D:?}"` 保护无法通过此检查，因为变量不为空。
* **仅命令替换输出的目标**：首先单独运行替换，然后移除它打印的字面路径。提示告诉 Claude 做同样的事情。

对于变量下的 glob 或尾部斜杠，提示命名被标记的 `rm` 并说明如何重写它以便检查通过。

### `Dangerous rm operation not ruled out` 提示

完整原因如下：

```text theme={null}
Dangerous rm operation not ruled out — the shell may read this command differently than it was parsed
```

此原因表示 shell 对该命令的解读可能与 Claude Code 不同，因此即使命令中没有 `rm`，移除操作也可能位于未经检查的部分中。在 `auto` 或 `bypassPermissions` 模式下，包含以下语句的拒绝也来自同一检查：

```text theme={null}
This command could not be checked for dangerous rm operations: the shell may read it differently than it was parsed.
```

Claude Code 会[根据您的权限模式](#critical-path-removals-in-each-permission-mode)将该命令作为关键路径移除处理。您无法通过 `Bash` 或 `Bash(*)` 允许规则、沙箱[自动允许模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#auto-allow-mode)或返回 `"allow"` 的 `PreToolUse` hook 批准该命令。请阅读该命令，然后批准提示。被拒绝后，您可以在您的 shell 中运行它。

### 挂载驱动器提示

在 macOS、Linux 和 WSL 上，当递归 `rm` 的目标是所列的[挂载驱动器路径](#paths-that-get-the-mounted-drive-prompt)（如 `/mnt/c` 或 `/Volumes/USB/build`）时，会出现挂载驱动器提示。其原因显示为 `Dangerous rm operation on mounted drive path: <path>`。`/*` 目标即使没有递归标志也会出现该提示，因为 Claude Code 将 `rm /Volumes/USB/build/*` 视为对 `/Volumes/USB/build` 的移除。

即使存在针对 `rm` 的允许规则，Claude Code 也会将该命令作为[关键路径移除](#critical-paths)处理：[根据您的权限模式](#critical-path-removals-in-each-permission-mode)进行提示或拒绝。批准该提示即可让 `rm` 运行，或者[关闭该提示](#turn-off-the-mounted-drive-prompt)。

#### 会出现挂载驱动器提示的路径

下表列出了作为递归 `rm` 或 `/*` 移除的目标时会触发挂载驱动器提示的路径形式。

每个占位符（如 `<drive>` 或 `<name>`）恰好代表一个路径段：

| 位于 | 会出现提示的路径形式 | 示例 |
| :- | :- | :- |
| `/Volumes` | `/Volumes/<drive>`、`/Volumes/<drive>/<name>` | `/Volumes/USB`、`/Volumes/USB/build` |
| `/System/Volumes` | `/System/Volumes`、`/System/Volumes/<volume>`、`/System/Volumes/<volume>/<name>` | `/System/Volumes/Data` |
| `/media` | `/media/<user>`、`/media/<user>/<drive>`、`/media/<user>/<drive>/<name>` | `/media/alex` |
| `/run/media` | `/run/media`、`/run/media/<user>`、`/run/media/<user>/<drive>`、`/run/media/<user>/<drive>/<name>` | `/run/media/alex/USB/build` |
| `/mnt` | `/mnt/<name>`，以及在单字母挂载点（如 WSL 的 `/mnt/c`）下的 `/mnt/<letter>/<name>` | `/mnt/data`、`/mnt/c/Users` |

对于 `/Volumes`、`/media` 或 `/mnt` 本身的递归或非递归 `rm`，您看到的将是[关键路径](#which-paths-are-critical)原因 `Dangerous rm operation on critical path: <path>`。

相对目标从您的工作目录开始计算，因此当您在 `/Volumes/USB` 中工作时，`rm -rf build` 的目标是 `/Volumes/USB/build`，会出现该提示。

#### 关闭挂载驱动器提示

要停止出现挂载驱动器提示，同时保留[其他原因引起的提示](#removals-that-still-prompt-with-the-mounted-drive-prompt-off)，请在环境中设置 [`CLAUDE_CODE_DISABLE_MOUNTED_DRIVE_RM_PROMPT=1`](https://code.claude.com/docs/zh-CN/env-vars#variables) 后启动 Claude Code。例如，在[您的 shell](https://code.claude.com/docs/zh-CN/env-vars.md#set-variables-in-your-shell) 中设置该变量，然后从中启动 `claude`：

```bash theme={null}
export CLAUDE_CODE_DISABLE_MOUNTED_DRIVE_RM_PROMPT=1
claude
```

在以这种方式启动的会话中，对于整个驱动器（如 `/Volumes/USB`）以及其他[所列路径](#paths-that-get-the-mounted-drive-prompt)，挂载驱动器提示都会停止。如果您允许 `Bash(rm *)`、使用 Manual 模式并在 `/Volumes/USB` 中工作，那么 `rm -rf build` 将直接运行而不提示。

如果提示仍然显示 `Dangerous rm operation on mounted drive path`，说明该变量没有传递到会话：

* **变量位于设置文件中**：无论哪种设置文件，Claude Code 都会[忽略设置文件 `env` 块中的该变量](https://code.claude.com/docs/zh-CN/settings-reference#variables-claude-code-ignores-in-env)，因此请改为在启动 `claude` 的位置设置该变量
* **会话启动时没有该变量**：请从已设置该变量的环境中重新启动 `claude`，因为正在运行的会话不会读取它

#### 关闭挂载驱动器提示后仍会提示的移除

在 Manual 模式下且存在针对 `rm` 的允许规则时，对挂载驱动器路径的 `rm` 仍可能提示，但原因不是 `Dangerous rm operation on mounted drive path`：

* **目标位于您的工作目录之外**：当您在 `/Volumes/USB/project` 中工作时，`rm -rf /Volumes/USB/other` 会提示。要停止该提示，请向会话[添加包含该目标的目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)
* **目标包含 `*`**：`rm -rf build/*` 会提示。批准该提示即可运行命令，或者让 Claude 不使用 `*` 逐一指明每个目标
* **目标是关键路径**：`/mnt` 本身和您的工作目录本身仍然是[关键路径](#which-paths-are-critical)，因此对其中任一执行 `rm -rf` 都会提示。批准该提示即可让 `rm` 运行

### 每个权限模式中的关键路径移除

在 `auto` 模式下，对于 Claude Code 无法预先检查其目标的部分[关键路径](#other-targets-that-count-as-critical-paths) `rm` 命令（如 `rm -rf "$DIR"/*`），[分类器](#eliminate-prompts-with-auto-mode)可以批准或阻止它们。默认情况下，分类器仅在以下会话中批准或阻止这些命令：

* [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)
* 在 macOS、Linux 或 WSL 上运行、使用 Claude Code v2.1.340 或更高版本并启用[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话
* 在原生 Windows 的 Git Bash 中运行 `rm`、使用 Claude Code v2.1.358 或更高版本并启用功能标志获取的会话
* [Claude Desktop on 3P](https://claude.com/docs/third-party/claude-desktop/overview) 中的本地会话，且 [Claude Code](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab) 在 macOS 或 Linux 上为 v2.1.347 或更高版本，或在 Windows 上为 v2.1.358 或更高版本

对于分类器未作决定的关键路径移除，结果取决于您的权限模式：

| 模式 | 结果 |
| :- | :- |
| `default`、`acceptEdits` | 要求您批准它 |
| `plan` | 要求您批准它。当[分类器在规划期间审查命令](#analyze-before-you-edit-with-plan-mode)且没有可用的绕过权限时，按 `auto` 模式处理 |
| `auto` | 在终端中要求您批准它，有[时间限制](#time-limits-and-denials-in-auto-and-bypasspermissions-modes)。当该权限提示不可用时拒绝它，例如在终端之外，或者对于[进程内队友](https://code.claude.com/docs/zh-CN/agent-teams.md#choose-a-display-mode)或在后台启动的子代理 |
| `dontAsk` | 拒绝它 |
| `bypassPermissions` | 在终端中，要求您批准它。请参阅[时间限制以及其他地方的处理方式](#time-limits-and-denials-in-auto-and-bypasspermissions-modes) |

如果显式[询问规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)与命令匹配，Claude Code 即使在 `auto` 模式下也会询问您，且没有时间限制。在询问的模式中，[`PermissionRequest` hook](https://code.claude.com/docs/zh-CN/hooks#permissionrequest) 可以回答提示。在 `auto` 模式下且没有匹配的询问规则时，Claude Code 可能会忽略该 hook 返回的 `"allow"`，此时由您自己回答提示。

要在 `bypassPermissions` 模式下不经提示运行这些移除，请参阅[关闭关键路径移除提示](#turn-off-the-critical-path-removal-prompt-in-bypasspermissions-mode)。在计划模式之外，以及从 v2.1.345 起在自动模式之外，沙箱的自动允许模式[可以不经提示批准内联脚本中的部分移除](#critical-paths)。

### auto 和 bypassPermissions 模式中的时间限制和拒绝

在 `auto` 和 `bypassPermissions` 模式下，针对[关键路径](#which-paths-are-critical)移除的终端权限提示可能会显示两分钟倒计时：

* 如果倒计时在您回答之前用完，Claude Code 拒绝命令并告诉 Claude 改为做什么，以便无人值守的会话继续工作。
* 在提示打开时按任何键停止倒计时并保持提示等待您的回答。
* 在一个会话中有三次这样的提示倒计时结束仍无人回答后，Claude Code 停止显示它们，并立即拒绝原本会提示的移除。发送新消息会重新开始计数。
* 在 `bypassPermissions` 模式下，来自[进程内队友](https://code.claude.com/docs/zh-CN/agent-teams.md#choose-a-display-mode)或[在后台启动的子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#which-subagents-run-in-the-background)的权限提示没有倒计时。关于这些情况下的 `auto` 模式拒绝，请参阅[每个权限模式中的关键路径移除](#critical-path-removals-in-each-permission-mode)。

时间限制适用于 Claude Code v2.1.281 及更高版本，终端之外的 `auto` 模式拒绝同样如此。

在终端之外，您不会收到该提示：

| 位置 | `auto`（除非[分类器作出决定](#critical-path-removals-in-each-permission-mode)） | `bypassPermissions` |
| :- | :- | :- |
| [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)的聊天面板 | 拒绝它 | 拒绝它，除非 [`PermissionRequest` hook](https://code.claude.com/docs/zh-CN/hooks#permissionrequest) 允许它 |
| [桌面应用](https://code.claude.com/docs/zh-CN/desktop.md) | 拒绝它 | 拒绝它，除非 `PermissionRequest` hook 允许它 |
| [`-p` 运行](https://code.claude.com/docs/zh-CN/headless)或 [Agent SDK 会话](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md) | 拒绝它 | 由您的 [`--permission-prompt-tool`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 或 [`canUseTool` 回调](https://code.claude.com/docs/zh-CN/agent-sdk/user-input#handle-tool-approval-requests)决定。如果两者都没有，或者在 [`--permission-prompts none`](https://code.claude.com/docs/zh-CN/headless#turn-off-permission-prompts-in-unattended-runs) 下，则拒绝它，除非 `PermissionRequest` hook 允许它。若要改为不经提示运行这些移除，请参阅[关闭关键路径移除提示](#turn-off-the-critical-path-removal-prompt-in-bypasspermissions-mode) |

无论在何处拒绝了该移除，您都可以阅读完整命令并在您的 shell 中运行它。

要更改每种模式下的处理方式，请将 [`CLAUDE_CODE_DISABLE_DANGEROUS_RM_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为 `1`：

* **`bypassPermissions`**：终端提示没有时间限制，VS Code 聊天面板会询问您
* **`auto`**：由[分类器](#eliminate-prompts-with-auto-mode)决定，适用于终端、VS Code 聊天面板、`-p` 运行和 Agent SDK 会话

请在启动 Claude Code 的环境中设置它，例如您的 shell 或 SDK 的 `env` 选项，而不是在 Claude Code 设置文件中设置。

对于聊天面板，请将该变量添加到 VS Code 自身用户 `settings.json` 中的 [`claudeCode.environmentVariables`](https://code.claude.com/docs/zh-CN/vs-code-settings#extension-settings)，然后开始新的对话：

```json theme={null}
{
  "claudeCode.environmentVariables": [
    { "name": "CLAUDE_CODE_DISABLE_DANGEROUS_RM_TIMEOUT", "value": "1" }
  ]
}
```

### 在 bypassPermissions 模式下关闭关键路径移除提示

要在 `bypassPermissions` 模式下不经提示运行针对[关键路径](#critical-paths)的 Bash `rm` 和 `rmdir` 命令，请在环境中设置 [`CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS=1`](https://code.claude.com/docs/zh-CN/env-vars#variables) 后启动 Claude Code。这需要 Claude Code v2.1.311 或更高版本。Claude Code 仅从启动环境读取该变量，并会[忽略设置文件 `env` 块中的该变量](https://code.claude.com/docs/zh-CN/settings-reference#variables-claude-code-ignores-in-env)。例如，在[您的 shell](https://code.claude.com/docs/zh-CN/env-vars.md#set-variables-in-your-shell) 中设置该变量，然后从中启动 `claude`：

> [tab] macOS, Linux, WSL
>
> ```bash theme={null}
> export CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS=1
> claude --permission-mode bypassPermissions
> ```

> [tab] Windows PowerShell
>
> ```powershell theme={null}
> $env:CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS = "1"
> claude --permission-mode bypassPermissions
> ```

> [tab] Windows CMD
>
> ```batch theme={null}
> set CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS=1
> claude --permission-mode bypassPermissions
> ```

> [!WARNING]
>
> 设置此变量后，您将失去针对破坏性删除的安全提示：`rm -rf ~` 之类的命令可能会在不询问您的情况下运行。请仅在内容丢失也无妨的[隔离环境](#skip-all-checks-with-bypasspermissions-mode)中设置它。

只有在 `bypassPermissions` 模式本身下（而非计划模式下），且仅对于关键路径检查在 Bash 和 [Monitor](https://code.claude.com/docs/zh-CN/tools-reference.md#monitor-tool) 工具中标记的内容，移除才会不经提示运行。这包括 Claude Code 无法完全解析的命令，这些命令同样会不经提示运行。

#### 关于关键路径移除提示的启动通知

要检查 `CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS` 是否生效，请查看 Claude Code 在启动时打印的那一行。在 `-p` 运行中，它输出到 stderr。在 Agent SDK 应用中，传入 [`stderr` 选项](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#options)即可读取它。该行内容为以下之一：

* **`is set, so dangerous rm commands can run without a prompt`**：托管设置和插件 hook 加载完成后，移除即可不经提示运行。如果移除仍然收到提示或拒绝，请参阅[关键路径移除提示为何仍然开启](#why-the-critical-path-removal-prompt-stays-on)
* **`has no effect in this session`** 或 **`has no effect on dangerous rm commands in this session`**：在整个会话中，移除保持其通常的提示或拒绝。要改变这一点，请在[关键路径移除提示为何仍然开启](#why-the-critical-path-removal-prompt-stays-on)中找到您的情况
* **`has no effect while the Windows registry cannot be read for managed settings`**：移除保持其通常的提示或拒绝；如果之后读取注册表成功，该变量无需重启即可生效。如果移除仍然收到提示或拒绝，请参阅[关键路径移除提示为何仍然开启](#why-the-critical-path-removal-prompt-stays-on)

没有该行并不意味着提示处于开启状态：未设置 `stderr` 选项的 Agent SDK 应用看不到该行，但移除仍可能不经提示运行。否则，请检查您是否在启动环境中设置了该变量、会话是否[能够进入 `bypassPermissions` 模式](#skip-all-checks-with-bypasspermissions-mode)，以及 `claude` 是否运行在另一个会话内部。某些会话[启动时不带该变量](#why-the-critical-path-removal-prompt-stays-on)。

如果您看到其中某一行但并未设置该变量，请找到设置它的位置（例如您的 shell 配置文件）并将其移除。

#### 关键路径移除提示为何仍然开启

如果 `CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS` 没有效果，移除保持其[通常的提示或拒绝](#critical-path-removals-in-each-permission-mode)，请检查是否存在以下这类原因：

* **其他机制处理权限提示**：未配合 [`--permission-prompts none`](https://code.claude.com/docs/zh-CN/headless#turn-off-permission-prompts-in-unattended-runs) 使用的 [`--permission-prompt-tool`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 或 Agent SDK [`canUseTool` 回调](https://code.claude.com/docs/zh-CN/agent-sdk/user-input)、带有任意匹配器的 [`PermissionRequest` hook](https://code.claude.com/docs/zh-CN/hooks#permissionrequest)，或处理该事件的 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#hook-the-settings-hook-events)。移除该 hook、mod、工具或回调，然后重新启动 `claude`
* **会话由 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)的聊天面板或[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)运行**：改为在终端中启动 `claude`，例如 IDE 的集成终端
* **有规则覆盖 Bash、Edit 或 Read**：针对其中某个工具的[拒绝或询问规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)，无论是在启动时存在，还是在会话期间被 Claude Code 读取，即使您之后将其移除也是如此。移除该规则并重新启动 `claude`。要排除某个工具，请使用 [`--tools`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 而不是拒绝规则
* **[`permissions.blockReadsOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockreadsoutsideworkingdirectories) 已开启**：从每个将其设置为 `true` 的设置文件中移除该设置，然后重新启动 `claude`
* **`claude` 在另一个会话内部运行**：从某个会话的 Bash 工具或 hook 启动的 `claude`，即使其命令行中带有该变量。请从您自己的 shell 启动 `claude`。不要将这一嵌套会话限制当作安全边界
* **`PreToolUse` hook 对移除返回 `ask`**：更改该 hook 的返回值
* **Claude Code 为您启动会话**：[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)、分屏窗格中的 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 队友，以及 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 服务器创建的会话，启动时都不带该变量。请从您自己的 shell 启动 `claude`
* **无法读取托管设置**：Claude Code 尚未成功读取您的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)来源。如果服务器托管设置持续加载失败，请参阅[Remote managed settings failed to load](https://code.claude.com/docs/zh-CN/errors.md#remote-managed-settings-failed-to-load)。对于注册表查询以外的任何其他失败，请联系该来源的管理者进行修复
* **无法查询 Windows 注册表**：在 Windows 和 WSL 中，即使 [WSL 不将其用于设置](https://code.claude.com/docs/zh-CN/settings-reference.md#wslinheritswindowssettings)，该变量也需要从注册表获取结果。在 WSL2 内核上的容器中，或者在 WSL 中当 Windows 不是英文版或互操作已关闭时，查询可能会在整个会话中失败。如果互操作已关闭，请将其启用。否则，请自行执行这些移除操作

### PowerShell 中的 Remove-Item

当您启用 [PowerShell 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#powershell-tool)时，Claude Code 给 `Remove-Item` 和 `cmd` 内置命令 `rd`、`rmdir`、`del` 和 `erase` 自己的检查，与 `rm` 关键路径列表分开。对于 `Remove-Item`，结果取决于目标，第一个匹配的情况适用：

* **系统路径**：文件系统根目录及其顶级目录、驱动器根目录及其顶级目录和您的主目录。Claude Code 在每种模式下拒绝命令，不询问您。
* **通配符**：裸 `*` 或任何以 `/*` 或 `\*` 结尾的目标，包括 shell 变量下的 glob，如 `$dir/*`。Claude Code 在每种模式下拒绝命令，不询问您，在[分类器](#eliminate-prompts-with-auto-mode)看到它之前。
* **您的工作目录或其父目录之一，带有 `-Recurse`**：Claude Code 将命令视为任何其他需要在您的权限模式下批准的命令，因此它在询问的模式下询问您，在 `auto` 模式下将其发送到分类器，在 `dontAsk` 模式下拒绝它。`bypassPermissions` 模式跳过此检查。

系统路径情况也适用于 `rd`、`rmdir`、`del` 和 `erase`，当 Claude 通过 `cmd` 运行它们时，如 `cmd /c rd /s /q C:\Users`。默认情况下，Claude Code 在每种模式下拒绝此类命令，不询问您。此 `cmd` 检查需要 Claude Code v2.1.283 或更高版本。

在判断 `cmd` 目标时，Claude Code 将跟随文字文本的 PowerShell 变量视为空。这使得 `cmd /c rd /s /q "C:\$name"` 成为 `C:\` 的移除，因此它也被拒绝。尾部通配符计为它清空的文件夹，因此 `cmd /c del /q C:\*` 被拒绝，而您项目中的 `cmd /c del /q dist\*` 不被拒绝。

要关闭 `cmd` 检查，请在启动 Claude Code 的环境中设置 [`CLAUDE_CODE_DISABLE_POWERSHELL_CMD_RM_DENY=1`](https://code.claude.com/docs/zh-CN/env-vars#variables)。Claude Code 在设置文件的 `env` 块中忽略此变量。系统路径上的 `Remove-Item` 无论如何都保持被拒绝。

## 另请参阅

* [权限](https://code.claude.com/docs/zh-CN/permissions.md)：允许、询问和拒绝规则；托管策略
* [配置自动模式](https://code.claude.com/docs/zh-CN/auto-mode-config.md)：告诉分类器您的组织信任哪些基础设施
* [Hooks](https://code.claude.com/docs/zh-CN/hooks.md)：通过 `PreToolUse` 和 `PermissionRequest` hooks 的自定义权限逻辑
* [安全](https://code.claude.com/docs/zh-CN/security.md)：保障措施和最佳实践
* [沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)：Bash 命令的文件系统和网络隔离
* [非交互模式](https://code.claude.com/docs/zh-CN/headless.md)：使用 `-p` 标志运行 Claude Code
