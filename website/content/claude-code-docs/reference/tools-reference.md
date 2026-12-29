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

# 工具参考

> Claude Code 可以使用的工具的参考，包括权限规则格式和每个工具的行为。

Claude Code 可以访问一组内置工具，帮助它理解和修改您的代码库。工具名称是您在[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#tool-specific-permission-rules)、[子代理工具列表](https://code.claude.com/docs/zh-CN/sub-agents.md#restrict-which-tools-a-subagent-can-use)和[hook 匹配器](https://code.claude.com/docs/zh-CN/hooks.md#matcher-patterns)中使用的确切字符串。

要控制 Claude 可以使用哪些工具以及何时首先询问，请配置您设置中的[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#tool-specific-permission-rules)、[hooks](https://code.claude.com/docs/zh-CN/hooks.md) 或[子代理的工具列表](https://code.claude.com/docs/zh-CN/sub-agents.md#supported-frontmatter-fields)。有关接受工具名称的每个位置，请参阅[使用权限规则和 hooks 配置工具](#configure-tools-with-permission-rules-and-hooks)。

要添加自定义工具，请连接一个 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)。要使用可重用的基于提示的工作流扩展 Claude，请编写一个[skill](https://code.claude.com/docs/zh-CN/skills.md)，它通过现有的 `Skill` 工具运行，而不是添加新的工具条目。

下表列出了内置工具及其各自的作用：

| 工具 | 描述 |
| :- | :- |
| `Agent` | 生成一个[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)，具有自己的上下文窗口来处理任务。启用 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 后，携带 `name` 的调用可以改为启动一个[队友](https://code.claude.com/docs/zh-CN/agent-teams.md#how-claude-starts-agent-teams)。请参阅 [Agent 工具行为](#agent-tool-behavior) |
| `Artifact` | 将 HTML 文件作为 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) 发布到 claude.ai：一个私有的交互式页面。您可以通过公开链接共享它，或在 Team 和 Enterprise 计划上在您的组织内共享，其中公开共享需要 Owner [启用它](https://code.claude.com/docs/zh-CN/artifacts.md#control-public-sharing)。需要 Pro、Max、Ultra、Team 或 Enterprise 计划和 `/login` 身份验证；请参阅[可用性](https://code.claude.com/docs/zh-CN/artifacts.md#availability) |
| `AskUserQuestion` | 提出多选问题以收集要求或澄清歧义。问题默认保持打开状态，直到您回答。请参阅 [AskUserQuestion 工具行为](#askuserquestion-tool-behavior) |
| `Bash` | 在您的环境中执行 shell 命令。请参阅 [Bash 工具行为](#bash-tool-behavior) |
| `CodeHost` | 以您的名义发表评论、解决讨论串，或重新运行失败的 GitLab 或 Azure DevOps 检查。在 GitLab、Bitbucket 或 Azure DevOps 上的 [`/ship` 或 `/steward` 监视](https://code.claude.com/docs/zh-CN/ship-command#what-claude-does-during-a-watch)期间可用，[受限监视](https://code.claude.com/docs/zh-CN/ship-command-troubleshooting.md#your-session-has-a-limited-watch)除外。需要 Claude Code v2.1.348 或更高版本 |
| `CronCreate` | 在当前会话中安排重复或一次性提示词。请参阅[会话级定时任务](https://code.claude.com/docs/zh-CN/scheduled-tasks.md) |
| `CronDelete` | 按 ID 取消会话级定时任务 |
| `CronList` | 列出所有会话级定时任务 |
| `Edit` | 对特定文件进行有针对性的编辑。请参阅 [Edit 工具行为](#edit-tool-behavior) |
| `EndConversation` | 结束会话，在持续输入辱骂性内容的罕见情况下，或当您要求 Claude 结束会话并随后确认时使用。请参阅 [EndConversation 工具行为](#endconversation-tool-behavior) |
| `EnterPlanMode` | 让 Claude 在编码前设计方法，可在计划模式中或在[侧边栏](https://code.claude.com/docs/zh-CN/permission-modes.md#plan-in-a-sidebar)中进行 |
| `EnterWorktree` | 创建一个隔离的 [git worktree](https://code.claude.com/docs/zh-CN/worktrees.md) 并切换到它，或切换到现有的 worktree。请参阅 [EnterWorktree 工具行为](#enterworktree-tool-behavior) |
| `ExitPlanMode` | 呈现计划以供批准并退出计划模式 |
| `ExitWorktree` | 退出 worktree 会话，保留或移除该 worktree，并返回到原始目录。在 v2.1.327 或更高版本的 [Manual 模式](https://code.claude.com/docs/zh-CN/permission-modes.md#available-modes)中，移除包含未推送提交或 `git status` 列出的文件的 worktree 之前会先询问。不适用于已在自己的工作目录中运行的子代理，例如 [`isolation: worktree`](https://code.claude.com/docs/zh-CN/sub-agents#supported-frontmatter-fields) |
| `Glob` | 基于模式匹配查找文件。在 macOS、Linux 和 WSL 上默认不存在。请参阅 [Glob 工具行为](#glob-tool-behavior) |
| `Grep` | 在文件内容中搜索模式。在 macOS、Linux 和 WSL 上默认不存在。请参阅 [Grep 工具行为](#grep-tool-behavior) |
| `ListAgents` | 列出 Claude 可以使用 `SendMessage` 向其发送消息的 Agent 和会话。支持 `/list-agents` 命令。请参阅[Claude 可以到达哪些会话](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#see-which-sessions-claude-can-reach)。仅在[启用跨会话消息传递](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#availability)的会话中出现 |
| `ListConnectors` | 列出已安装的 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)。仅限[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md) |
| `ListMcpResourcesTool` | 列出连接的 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)公开的资源。不包括 [MCP Apps UI 资源](https://code.claude.com/docs/zh-CN/mcp.md#reference-mcp-resources)，这些是主机应用程序要呈现的页面 |
| `ListPlugins` | 列出[为您的 claude.ai 账户启用的插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)。需要[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)或[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)。在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)上不可用 |
| `ListSkills` | 列出[为您的 claude.ai 账户启用的 skill](https://code.claude.com/docs/zh-CN/skills.md#how-synced-skills-behave)。在与 `ListPlugins` 相同的会话中可用 |
| `LSP` | 通过语言服务器的代码智能：跳转到定义、查找引用、报告类型错误和警告。请参阅 [LSP 工具行为](#lsp-tool-behavior) |
| `McpEvents` | 列出已连接的 MCP 服务器提供的事件并订阅其中一个。请参阅 [MCP 事件](https://code.claude.com/docs/zh-CN/mcp.md#mcp-events) |
| `Monitor` | 在后台运行命令并将每个输出行反馈给 Claude，以便它可以在对话过程中对日志条目、文件更改或轮询状态做出反应。还可以打开 WebSocket 并将每条传入消息视为事件。请参阅 [Monitor 工具](#monitor-tool) |
| `NotebookEdit` | 修改 Jupyter notebook 单元格。请参阅 [NotebookEdit 工具行为](#notebookedit-tool-behavior) |
| `PowerShell` | 原生执行 PowerShell 命令。请参阅 [PowerShell 工具](#powershell-tool)了解可用性 |
| `propose_skills` | 显示一张建议 skill 的卡片，供您审查并保存到您的 claude.ai 账户。在某些 [Projects](https://code.claude.com/docs/zh-CN/claude-projects.md) 和云端 [Cowork](https://claude.com/docs/cowork/overview) 会话中可用 |
| `PushNotification` | 从本地会话发送桌面通知，并在使用 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 时或在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中发送手机推送。推送传递通过 Anthropic 托管的基础设施运行，无法从 Amazon Bedrock、Claude Platform on AWS、Google Cloud 的 Agent Platform 或 Microsoft Foundry 访问 |
| `Read` | 读取文件的内容。在 Manual 模式下，读取[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)之外的大多数文件之前会先询问。请参阅 [Read 工具行为](#read-tool-behavior) |
| `ReadMcpResourceTool` | 按 URI 读取特定 MCP 资源 |
| `ReadNotifications` | 读取 [MCP 事件](https://code.claude.com/docs/zh-CN/mcp.md#mcp-events)以及为[云端](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)或 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话排队的通知 |
| `RemoteTrigger` | 在 claude.ai 上创建、更新、运行和列出[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)（以前称为 Routine）。支持 `/schedule` 命令。在 Claude Code v2.1.317 或更高版本上，创建、更改或运行任务需要权限。[`RemoteTrigger` 输入参考](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#remotetrigger)记录了其操作以及移除该工具的组织策略。需要 Pro、Max、Ultra、Team 或 Enterprise 计划。在 Amazon Bedrock、Claude Platform on AWS、Google Cloud 的 Agent Platform 或 Microsoft Foundry 上不可用 |
| `REPL` | 运行 Claude 在 [Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md) 中编写的 JavaScript。仅在 Code Mode 开启时可用。有关 Claude Code 如何检查该代码中的工具调用，请参阅[权限检查](https://code.claude.com/docs/zh-CN/code-mode.md#permission-checks) |
| `ReportFindings` | 将代码审查发现报告为结构化列表，每个发现都有文件、摘要和失败场景，以便 Claude Code 可以呈现它们。当活跃的代码审查指令要求它这样做时，Claude 会调用它。Claude 还可以为发现指定可选的 `category` 段，例如 `correctness` 或 `test-coverage` |
| `ScheduleWakeup` | 重新安排[自定步调 `/loop`](https://code.claude.com/docs/zh-CN/scheduled-tasks#let-claude-choose-the-interval)的下一次迭代。Claude 在每次迭代结束时调用此工具以选择下一次运行的时间，在一分钟到一小时之间。要改为结束循环，Claude 使用 `stop: true` 调用它，这会取消待处理的唤醒。待处理的唤醒出现在 [Stop hook 输入](https://code.claude.com/docs/zh-CN/hooks.md#stop-input)中的 `session_crons` 中 |
| `SearchMcpRegistry` | 按关键字搜索 claude.ai 连接器。仅限云端会话 |
| `SearchPlugins` | 搜索您的 claude.ai 插件目录。在与 `ListPlugins` 相同的会话中可用 |
| `SearchSkills` | 搜索 claude.ai skill。在与 `ListPlugins` 相同的会话中可用 |
| `SendFeedback` | 已于 2026 年 12 月 7 日移除。之前用于起草反馈报告供您审查和发送。请参阅 [SendFeedback 工具行为](#sendfeedback-tool-behavior) |
| `SendMessage` | 向 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 队友、[Claude 通过 Agent ID 或名称恢复的子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#resume-subagents)或您的其他 Claude Code 会话之一发送消息。有关 Claude 可以到达哪些会话，请参阅[跨会话消息传递](https://code.claude.com/docs/zh-CN/cross-session-messaging.md) |
| `SendUserFile` | 将会话中的文件（例如生成的报告、图表或屏幕截图）连同可选标题传递到 Claude 应用。需要[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)、[Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 或[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。使用 Remote Control 或在云端会话中时，文件会经过 Anthropic 托管的基础设施。在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)上的大多数会话中处于关闭状态 |
| `ShareOnboardingGuide` | 上传 `ONBOARDING.md` 并返回队友可以在 Claude Code 中打开的共享链接。在编写指南后从 `/team-onboarding` 调用。适用于 Team 和 Enterprise 计划上的 claude.ai 订阅者 |
| `Skill` | 执行[skill](https://code.claude.com/docs/zh-CN/skills.md#control-who-invokes-a-skill)。在运行设置了 `allowed-tools`、`disallowed-tools` 或 `hooks` 的 skill，或[来自 MCP 服务器的 skill](https://code.claude.com/docs/zh-CN/mcp.md#approvals-for-mcp-skills) 之前，可能会请求您的批准 |
| `SubagentHandback` | 将子代理的最终报告传递给接收该子代理结果的任何对话。仅在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)中提供，提供给除[分叉](https://code.claude.com/docs/zh-CN/sub-agents.md#fork-the-current-conversation)之外的大多数子代理。分类器在传递报告前审查它。需要 Claude Code v2.1.271 或更高版本 |
| `SuggestConnectors` | 根据 `SearchMcpRegistry` 的结果建议连接器。仅限云端会话 |
| `SuggestPluginInstall` | 显示一张您可以添加的[建议插件卡片](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#plugin-suggestions-in-the-conversation)。在与 `ListPlugins` 相同的会话中可用 |
| `SuggestSkills` | 显示一张您可以添加的 claude.ai skill 卡片。在与 `ListPlugins` 相同的会话中可用 |
| `TaskCreate` | 在任务列表中创建新任务。仅在[任务工具可用性](#task-tool-availability)下列出的模型上默认提供，在其他模型上当您选择加入时提供 |
| `TaskGet` | 检索特定任务的详细信息。仅在[任务工具可用性](#task-tool-availability)下列出的模型上默认提供，在其他模型上当您选择加入时提供 |
| `TaskList` | 列出所有任务及其当前状态。仅在[任务工具可用性](#task-tool-availability)下列出的模型上默认提供，在其他模型上当您选择加入时提供 |
| `TaskOutput` | 已在 v2.1.277 中移除。之前用于从后台任务检索输出；Claude 改为使用 `Read` 读取后台任务的[输出文件](https://code.claude.com/docs/zh-CN/interactive-mode.md#how-backgrounding-works) |
| `TaskStop` | 按 ID 停止运行中的后台任务。它还接受 [agent team 队友](https://code.claude.com/docs/zh-CN/agent-teams.md)或按 Agent ID 或名称指定的命名后台 Agent。当没有任务与 ID 匹配时，错误按 ID 和描述列出运行中的后台 Agent，包括由另一个 Agent 生成的 Agent |
| `TaskUpdate` | 更新任务状态、依赖项、详细信息或删除任务。仅在[任务工具可用性](#task-tool-availability)下列出的模型上默认提供，在其他模型上当您选择加入时提供 |
| `TodoWrite` | 管理会话任务清单。默认禁用，改为使用 `TaskCreate`、`TaskGet`、`TaskList` 和 `TaskUpdate`。设置 `CLAUDE_CODE_ENABLE_TASKS=0` 以在[具有任务跟踪工具的会话](#task-tool-availability)中重新启用它 |
| `ToolSearch` | 当[工具搜索](https://code.claude.com/docs/zh-CN/mcp.md#scale-with-mcp-tool-search)启用时，搜索并加载延迟工具 |
| `WaitForMcpServers` | 等待一个或多个仍在后台连接的 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)，以便请求可以使用它们的工具而无需重启会话。仅在[工具搜索](https://code.claude.com/docs/zh-CN/mcp.md#scale-with-mcp-tool-search)禁用时出现，因为启用时 `ToolSearch` 处理等待 |
| `WebFetch` | 从指定的 URL 获取内容。请参阅 [WebFetch 工具行为](#webfetch-tool-behavior) |
| `WebSearch` | 执行网络搜索。请参阅 [WebSearch 工具行为](#websearch-tool-behavior) |
| `Workflow` | 运行[动态工作流](https://code.claude.com/docs/zh-CN/workflows.md)：在后台编排许多子代理并返回一个合并结果的脚本 |
| `Write` | 创建或覆盖文件。请参阅 [Write 工具行为](#write-tool-behavior) |

## 使用权限规则和 hooks 配置工具

在大多数情况下，Claude 会决定何时使用这些工具，您在与 Claude 交互时不需要自己命名它们。在定义权限和其他配置时，您直接引用工具名称：

* 在设置中的 [`permissions.allow`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-allow) 和 [`permissions.deny`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-deny)，以及 `/permissions` 界面
* 在 `--allowedTools` 和 `--disallowedTools` [CLI 标志](https://code.claude.com/docs/zh-CN/cli-reference.md#cli-flags)中。使用 `--allowedTools` 标志可[在脚本中预先批准工具](https://code.claude.com/docs/zh-CN/headless.md#auto-approve-tools)
* 在 Agent SDK 的 [`allowedTools` 和 `disallowedTools`](https://code.claude.com/docs/zh-CN/agent-sdk/permissions#allow-and-deny-rules) 选项中
* 在 [skill 的 `allowed-tools`](https://code.claude.com/docs/zh-CN/skills#frontmatter-reference) frontmatter 中

所有这些都接受相同的规则格式 `ToolName(specifier)`。specifier 取决于工具，多个工具共享一种格式：

| 规则格式 | 适用于 | 详情 |
| :- | :- | :- |
| `Bash(npm run *)` | Bash, Monitor | [命令模式匹配](https://code.claude.com/docs/zh-CN/permissions.md#bash) |
| `PowerShell(Get-ChildItem *)` | PowerShell | [命令模式匹配](https://code.claude.com/docs/zh-CN/permissions.md#powershell) |
| `Read(~/secrets/**)` | Read, Grep, Glob, LSP | [路径模式匹配](https://code.claude.com/docs/zh-CN/permissions.md#read-and-edit) |
| `Edit(/src/**)` | Edit, Write, NotebookEdit | [路径模式匹配](https://code.claude.com/docs/zh-CN/permissions.md#read-and-edit) |
| `Skill(deploy *)` | Skill | [Skill 名称匹配](https://code.claude.com/docs/zh-CN/skills.md#restrict-claude%E2%80%99s-skill-access) |
| `Agent(Explore)` | Agent | [Subagent 类型匹配](https://code.claude.com/docs/zh-CN/permissions.md#agent-subagents) |
| `WebFetch(domain:example.com)` | WebFetch | [域名匹配](https://code.claude.com/docs/zh-CN/permissions.md#webfetch) |
| `WebSearch` | WebSearch | 无 specifier；允许或拒绝整个工具 |

要[匹配其他工具的所有使用](https://code.claude.com/docs/zh-CN/permissions.md#match-all-uses-of-a-tool)，例如 `ExitPlanMode` 或 `ShareOnboardingGuide`，请写出其名称且不带括号。有关范围更窄的拒绝和询问规则，请参阅[按输入参数匹配](https://code.claude.com/docs/zh-CN/permissions.md#match-by-input-parameter)。有关 hook 的 `if` 条件，请参阅[哪些工具接受模式](https://code.claude.com/docs/zh-CN/hooks-guide.md#filter-by-tool-name-and-arguments-with-the-if-field)。

`Edit(...)` 允许规则也授予对相同路径的读取访问权限，因此您不需要匹配的 `Read(...)` 规则。`Read(...)` 拒绝规则也会阻止同一路径上的 Edit 和 Write 工具，包括在该处创建新文件，因为两个工具都会更改 Claude 必须能够读回的内容。对于 Write 工具，`Read` 拒绝检查需要 Claude Code v2.1.228 或更高版本。

Hook `matcher` 字段使用裸工具名称，而不是带括号的规则格式。有关匹配规则，请参阅 [matcher 模式](https://code.claude.com/docs/zh-CN/hooks.md#matcher-patterns)。有关每个工具在 hooks 中传递给 `tool_input` 的字段名称，请参阅 [PreToolUse 输入参考](https://code.claude.com/docs/zh-CN/hooks.md#pretooluse-input)。

## Agent tool 行为

Agent tool 在单独的上下文窗口中生成一个子代理。子代理自主地完成其任务，然后向父对话返回其结果。父对话看不到子代理的中间 tool 调用或输出，只能看到最终结果。同一个 tool 也可以启动 teammate 或 fork：

* **Teammate**：启用 [agent teams](https://code.claude.com/docs/zh-CN/agent-teams.md) 后，携带 `name` 的调用可以改为启动一个[队友](https://code.claude.com/docs/zh-CN/agent-teams.md#how-claude-starts-agent-teams)，它通过团队消息而不是返回结果来报告
* **Fork**：在[分叉模式](https://code.claude.com/docs/zh-CN/sub-agents.md#turn-fork-mode-on-or-off)打开的任何地方，该 tool 都可以启动一个[分叉子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#fork-the-current-conversation)，它继承完整的父对话，而不是从头开始

要限制子代理运行的轮数，请在[子代理定义](https://code.claude.com/docs/zh-CN/sub-agents.md#supported-frontmatter-fields)中设置 `maxTurns`。

非 fork 子代理可以使用哪些 tools 取决于[子代理定义](https://code.claude.com/docs/zh-CN/sub-agents.md)中的 `tools` 和 `disallowedTools` 字段：

* **两个字段都未设置**：子代理继承每个[可供子代理使用的工具](https://code.claude.com/docs/zh-CN/sub-agents.md#available-tools)。
* **仅 `tools`**：子代理获得列出的 tools。启用 [`memory`](https://code.claude.com/docs/zh-CN/sub-agents#enable-persistent-memory) 后，它还会获得 Read、Write 和 Edit。
* **仅 `disallowedTools`**：子代理无法使用列出的 tools。
* **两者都设置**：`disallowedTools` 优先。同时列在两者中的 tool 被移除。

在任何情况下，解析的集合都限于[可供子代理使用的工具](https://code.claude.com/docs/zh-CN/sub-agents.md#available-tools)：不可用于子代理的 tool 永远不会被授予，即使在 `tools` 中列出。在 `SubagentHandback` tools-table 条目中的条件成立的地方，Claude Code 也会给子代理该 tool，即使您将其排除在 `tools` 之外或在 `disallowedTools` 中列出它。

如果 `tools` 中没有任何条目与可用的 tool 匹配，请参阅 [Agent would be spawned with zero tools](https://code.claude.com/docs/zh-CN/errors.md#agent-would-be-spawned-with-zero-tools)。

启动子代理本身不会提示权限。Claude Code 在运行时根据您的权限规则检查子代理自己的 tool 调用。

您看到子代理权限提示的位置取决于它是在前台还是后台运行。Claude Code 默认在后台运行子代理，但[在前台运行的情况](https://code.claude.com/docs/zh-CN/sub-agents.md#run-subagents-in-foreground-or-background)除外。

* **前台子代理**显示您在主对话中会看到的相同权限提示，在每个 tool 调用发生时。
* **后台子代理**在您的主会话中显示权限提示。提示会注明是哪个子代理在请求，按 Esc 会拒绝该单个 tool 调用而不停止子代理。

要从一开始就[限制子代理可以访问的内容](https://code.claude.com/docs/zh-CN/sub-agents.md#control-subagent-capabilities)，请缩小其 `tools` 字段，例如通过将 Bash 排除在列表之外，或在您的设置中设置拒绝规则。

## AskUserQuestion 工具行为

Claude 使用 `AskUserQuestion` 在需要决策或澄清时向您提出多选题。通过选择一个选项来回答，或通过 `Other` 行输入您自己的文本。

### 问题自动继续超时

问题保持打开状态，直到您回答。如果您想让一个未回答的问题最终关闭并让 Claude 在没有您的情况下继续，请在您的用户 `settings.json` 中或从 `/config` 中的 **Question auto-continue timeout** 行设置 [`askUserQuestionTimeout`](https://code.claude.com/docs/zh-CN/settings-reference#askuserquestiontimeout) 为 `60s`、`5m` 或 `10m`。

问题在没有输入的情况下保持该长时间后，对话框会自动关闭：它会提交您已经选择的任何选项，并告诉 Claude 您可能离开了键盘，因此 Claude 会根据自己的判断继续进行，稍后可以重新提问。您会看到最后 20 秒的倒计时。按任意键可重启计时器。当终端报告其窗口处于焦点状态时，计时器不会倒计时。

> [!NOTE]
>
> Claude 在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中、在[屏幕阅读器模式](https://code.claude.com/docs/zh-CN/accessibility.md)下，或在会话连接到 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 时提出的问题，会一直等待，直到您回答。超时仅适用于 `AskUserQuestion` 的多选题。

## Bash 工具行为

Bash 工具让 Claude 运行 shell 命令，例如构建、测试和 `git` 命令。各个命令不共享同一个 shell 进程，因此只有[部分状态会在命令之间保留](#what-persists-between-commands)。

您可以更改命令的限制及其运行方式：

* 如果命令超时或其输出被截断，请查看[超时和输出限制](#timeout-and-output-limits)
* 对于长时间运行的进程（例如开发服务器），Claude 可以启动[后台命令](#background-commands)
* 要限制命令可以使用的内存，请设置 [Linux 和 WSL 上的内存限制](#memory-limit-on-linux-and-wsl)
* 如果您审计 Claude Code 启动的进程，请参阅它如何运行 [Windows 上的只读命令](#read-only-commands-on-windows)

### 命令之间保留的内容

* 在主会话中，只有以退出码 0 退出的前台命令中的 `cd` 才会传递到后续的 Bash 命令。该命令还必须在项目目录或[额外工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)内结束，例如您使用 `--add-dir`、`/add-dir` 或设置中的 `additionalDirectories` 添加的目录。
  * 默认情况下，如果该命令在这些目录之外结束，Claude Code 会重置为项目目录，并将 `Shell cwd was reset to <dir>` 附加到工具结果中。
  * 要禁用此传递，请设置 `CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1`。
  * 子代理会话永远不会传递工作目录更改。
* 环境变量不会保留。一个命令中的 `export` 在下一个命令中不可用。
* Claude Code 会启动一个非交互式 shell，对于 Zsh 加载 `~/.zshrc`，对于 Bash 加载 `~/.bashrc`，并将它捕获的别名、函数和 shell 选项应用于 Bash 命令。

在启动 Claude Code 之前激活您的 virtualenv 或 conda 环境。要使环境变量在 Bash 命令之间保留，请在启动 Claude Code 之前将 [`CLAUDE_ENV_FILE`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 shell 脚本，或使用 [SessionStart hook](https://code.claude.com/docs/zh-CN/hooks.md#persist-environment-variables) 动态填充它。

### 超时和输出限制

每个前台命令都在超时限制下运行。当 Claude 需要比命令默认值更长的时间时，它会在该调用中传递 `timeout` 参数。

要更改前台超时时间，请以毫秒为单位设置以下[环境变量](https://code.claude.com/docs/zh-CN/env-vars.md)：

* `BASH_DEFAULT_TIMEOUT_MS`：Claude 未传递超时时间时使用的超时时间，默认为两分钟
* `BASH_MAX_TIMEOUT_MS`：限制 Claude 所请求超时时间的上限，默认为十分钟。如果 `BASH_DEFAULT_TIMEOUT_MS` 更大，则以其值作为上限。

[PowerShell 工具](#powershell-tool)遵循相同的超时规则并读取相同的两个变量。无人值守会话中的后台命令有单独的[时间限制](#time-limit-for-background-commands)。

#### 输出限制

Claude Code 会限制命令输出中以内联方式到达 Claude 的量，有效结果和失败各有一个限制：

| 结果 | Claude 获得的内容 |
| :- | :- |
| 有效 | 默认内联最多约 30,000 个字符。超过该值，为保存到会话目录的文件的路径（文件超过 64 MiB 的部分会被截断），加上最多 2,000 个字符的预览。Claude 可以读取或搜索该文件以获取其余部分 |
| 失败 | 内联最多约 10,000 个字符。超过该值，为该大小的头尾摘录，没有文件路径 |

以退出码 0 退出的命令为有效结果。在 Bash 工具中，仅以下命令的退出码 1 可以计为有效结果：

* `grep`、`rg`、`egrep`、`fgrep` 和 `git grep`
* `find`
* `diff` 和 `git diff`
* `test` 和 `[`

要让 Claude 看到长输出（例如详细的构建日志或完整的测试套件日志）中更多的内容，请更改以下其中一项：

* **有效结果**：将 [`bashOutputMaxChars`](https://code.claude.com/docs/zh-CN/settings-reference#bashoutputmaxchars) 设置设为 Claude 以内联方式接收的字符数，最多 128,000。
* **失败**：在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)之外，提高 [`BASH_MAX_OUTPUT_LENGTH`](https://code.claude.com/docs/zh-CN/env-vars) 变量，最多 150,000。摘录取自输出开头的这么多字符，默认为 30,000。

如果两者都设置，`bashOutputMaxChars` 会覆盖该变量。

Claude Code 会停止输出超过 5 GB 的命令。

### 后台命令

对于长时间运行的进程（例如开发服务器或监视构建），Claude 可以设置 `run_in_background: true` 以将命令作为后台任务启动并在其运行时继续工作。使用 `/tasks` 列出和停止后台任务。在您从那里停止一个后，或从连接的客户端（例如桌面应用）停止，Claude 继续而不是等待。如果子代理启动了命令，则是该子代理继续。

#### 后台命令何时停止

[前台子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#run-subagents-in-foreground-or-background)启动的命令在该子代理的运行结束时停止，无论它是完成、失败还是被中断。主对话或后台子代理启动的命令在最终回复后继续运行，直到它退出、被停止或达到其[时间限制](#time-limit-for-background-commands)。

当您使用 `-p` 标志以非交互模式运行 Claude Code 时，它可以[在结果之后等待](https://code.claude.com/docs/zh-CN/headless.md#background-tasks-at-exit)主对话启动的命令。当该 `-p` 运行退出时，Claude Code 会停止后台子代理启动的命令。

#### 后台命令的时间限制

在无人值守运行的会话中，例如使用 `-p` 标志的运行、Agent SDK 应用程序、CI 作业或云端会话，后台 Bash 和 PowerShell 命令有时间限制。您在终端、桌面应用或 VS Code 扩展中使用的本地会话对后台命令没有时间限制。

时间限制从命令进入后台的时刻开始计算：

* Claude 在后台启动的命令获得 30 分钟，或 Claude 使用 `run_in_background` 传递的 `timeout`，最多 2 小时
* 在前台启动、然后在达到其超时时移到后台的命令，从移动时起获得 30 分钟。如果 Claude 请求的 `timeout` 超过[前台上限](#timeout-and-output-limits)，则当未用完的部分更长时，命令获得该部分，最多 2 小时

在使用 `-p` 标志且以文本形式（而不是使用 `--input-format stream-json`）传递提示词的运行中，两个默认值都是 10 分钟而不是 30 分钟。

当后台命令达到其时间限制时，Claude Code 会停止它，并发出通知 `Background command "<description>" was stopped after reaching its background time limit`。Claude 可以使用更长的 `timeout` 重新启动该命令。

#### 提高后台命令的时间限制

两个[环境变量](https://code.claude.com/docs/zh-CN/env-vars.md)提高这些限制，对于 Bash 和 PowerShell 命令都是如此。两者都采用毫秒，都不能缩短限制：较低的值保留默认值和 2 小时的最大值。

* 将 `BASH_DEFAULT_TIMEOUT_MS` 设置为高于 `1800000` 以用该值替换 30 分钟的默认值，既适用于 Claude 启动的没有 `timeout` 的命令，也适用于移动的命令。在以文本形式传递提示词的 `-p` 运行中，任何高于 `600000` 的值都会替换其 10 分钟的默认值
* 将 `BASH_MAX_TIMEOUT_MS` 设置为高于 `7200000` 以将 2 小时的最大值提高到该值。将 `BASH_DEFAULT_TIMEOUT_MS` 设置为高于 `7200000` 以相同方式提高最大值

#### 移到后台的前台命令

当前台命令达到其超时时，Claude Code 可以将其移到后台。

设置 [`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`](https://code.claude.com/docs/zh-CN/env-vars#variables) 或在 [bare 模式](https://code.claude.com/docs/zh-CN/headless.md#start-faster-with-bare-mode)下运行会禁用自动后台处理，因此达到超时的命令会改为停止。

移到后台的命令的结果说明发生了什么：

* 当超时触发移动时，结果明确报告：`Command did not complete within its 120s timeout and was moved to the background`，秒数与应用的超时匹配，后跟任务 ID 和输出被写入的文件路径。
* 在交互式会话中，[后台子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#run-subagents-in-foreground-or-background)的命令可能在运行 3 分钟后、达到其超时之前被移到后台。此时结果包含 `Command was moved to the background (ID: <id>) after running for 180s`。
* 移到后台的命令内的 `cd`、`pushd`、`popd` 或 `chdir` 永远不会传递：结果说明 `Session cwd remains <dir>; directory changes made by the backgrounded command do not apply to subsequent commands.`，所以 Claude 不会对没有发生的目录更改进行操作。

### Linux 和 WSL 上的内存限制

在 Linux 和 WSL 上，设置 [`CLAUDE_CODE_TOOL_MEMORY_LIMIT`](https://code.claude.com/docs/zh-CN/env-vars#variables) 为大小（例如 `4G`）以限制 Bash、PowerShell 和 [Monitor](#monitor-tool) 工具命令可以使用的内存，这样一个失控的构建就不会占用会话其余部分需要的内存。需要 Claude Code v2.1.233 或更高版本。在 v2.1.246 之前，Monitor 工具命令在上限之外运行。

* 将大小写为字节数或带有 `K`、`M`、`G` 或 `T` 后缀。设置 `0`、`off`、`false`、`no` 或 `none` 以关闭上限。Claude Code 忽略任何其他无法读取为大小的值，例如 `4e9`。
* Claude Code 将会话的所有 Bash、PowerShell 和 Monitor 命令计入一个上限，而不是每个命令各自计入。
* Claude Code 使用内存 cgroup 应用上限。当它无法设置 cgroup 时，命令在没有上限的情况下运行，来自 `claude --debug` 的调试日志说明原因。
* 在 Claude Code 启动的第一个进程打开上限后，或因为关闭值或失败的 cgroup 设置而关闭它后，Claude Code 保持该结果直到您重新启动。要应用更改或删除的值，或修复后的设置，再次启动 `claude`。
* 当命令无法保持在上限以下时，内核会杀死一个命令。

Claude Code 也可以将它启动的其他类型的进程计入同一限制。设置 [`CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE`](https://code.claude.com/docs/zh-CN/env-vars#variables) 为逗号分隔的类型列表以豁免上限；Claude Code 对不在您列表中的每种类型应用上限。设置为 `none` 以限制每种类型，或设置为 `all-new` 以仅限制 Bash、PowerShell 和 Monitor 工具命令。需要 Claude Code v2.1.246 或更高版本。您可以命名的类型：

* `mcp`: 本地 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)
* `lsp`: [语言服务器](#lsp-tool-behavior)
* `hooks`: [hook](https://code.claude.com/docs/zh-CN/hooks.md) 命令
* `plugin`: [插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)运行的命令
* `helper`: Claude Code 自己的辅助命令，例如 `git`
* `agent`: 子 Claude Code 进程，例如 [Agent 队友](https://code.claude.com/docs/zh-CN/agent-teams.md)

无论您列出什么，这些规则适用：

* **未知名称**：Claude Code 忽略它不识别的名称
* **变量未设置**：Claude Code 从 Anthropic 从服务器传递的配置中获取其他限制类型的集合，该集合可能随时间变化，因此当您需要不变的集合时设置变量
* **权限门控 hook**：即使每种类型都受限，Claude Code 也会从上限中排除可以阻止或更改操作结果的 hook，以及任何此类 hook 调用的 MCP 服务器，因此内核杀死权限门控 hook 不能允许它阻止的操作

### Windows 上的只读命令

在 Windows 上，某些只读 Bash 命令（例如 `cat notes.txt | grep TODO`）可以在 Claude Code 内部运行，而无需启动它们所指定的程序。如果您的安全或审计工具需要这些命令在 [Git Bash](https://code.claude.com/docs/zh-CN/setup.md#set-up-on-windows) 中运行，请将 [`CLAUDE_CODE_DISABLE_IN_PROCESS_SHELL_READS`](https://code.claude.com/docs/zh-CN/env-vars#variables) 环境变量设置为 `1`。

## Edit 工具行为

Edit 工具执行精确字符串替换。它接受一个 `old_string` 和一个 `new_string`，并用后者替换前者。

编辑应用必须通过以下检查。在任何检查之前，与 [`Read` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#tool-specific-permission-rules)匹配的路径会被拒绝，包括在该路径创建新文件。

* **编辑前读取**：Claude 在编辑文件前在当前对话中读取该文件，并且以 [`PARTIAL view` 通知](#large-files)中断的读取不计数。Claude Opus 4.6、Claude Haiku 4.5 和更早的模型始终需要读取。较新的模型可以在读取不需要权限提示且 Read 工具可用时编辑未读文件。
* **匹配**：`old_string` 必须在文件中完全按照编写的方式出现。单个空格或缩进差异足以导致不匹配。
* **唯一性**：`old_string` 必须恰好出现一次。当它出现多次时，Claude 要么提供一个更长的字符串，其周围上下文足以确定一个出现位置，要么设置 `replace_all: true` 来替换所有出现位置。

当 `old_string` 与当前内容完全匹配且明确无误，且 Claude Code 可以在不提示的情况下读取文件时，在 Claude 最后读取后在磁盘上更改的文件仍然可以编辑。针对文件的当前内容进行匹配可以保持安全，结果会注明该文件包含其他更改，以便 Claude 在依赖周围内容的编辑前重新读取它。在任何其他情况下，例如过时的 `old_string` 或在没有 `replace_all` 的情况下匹配多次的情况，Claude 在编辑前再次读取文件。

Claude 使用 `cat` 或 `grep` 等 Bash 命令查看文件后，也可以在不单独执行 Read 的情况下编辑该文件。这些命令是 `cat`、`nl`、`bat`、`batcat`、`head`、`tail`、`sed -n 'X,Yp'`、`grep`、`egrep`、`fgrep` 和 `rg`，且每个命令都需在单个文件上运行，没有管道或重定向。如果命令没有输出该文件的任何文本（例如搜索没有匹配到任何内容时），编辑前读取检查仍然适用。

当 Claude 以这种方式查看文件时，Claude Code 还会加载适用于该文件的任何[子目录 `CLAUDE.md`](https://code.claude.com/docs/zh-CN/memory#how-claude-md-files-load) 和[路径范围规则](https://code.claude.com/docs/zh-CN/memory.md#path-specific-rules)。请参阅 [Read 和 Edit 权限规则](https://code.claude.com/docs/zh-CN/permissions.md#read-and-edit)，了解您的 `Read` 和 `Edit` 拒绝规则涵盖哪些 Bash 命令。

### 在 Perforce 中保护只读文件

要防止 Edit、Write 和 NotebookEdit 覆盖 Perforce 工作区中的只读文件，请将 [`CLAUDE_CODE_PERFORCE_MODE`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为 `1`。这样，这些工具会拒绝更改只读文件，并告诉 Claude 先运行 `p4 edit`。

### 非 UTF-8 文件

Edit、Write 和 [NotebookEdit](#notebookedit-tool-behavior) 工具会拒绝更改既不是有效 UTF-8、也没有小端 UTF-16 字节顺序标记的文件。被拒绝的文件包括以 Windows-1252 或 Shift-JIS 等旧编码保存的非 ASCII 文本、二进制文件，以及包含无效字节序列的 UTF-8 文件。

[错误消息](https://code.claude.com/docs/zh-CN/errors.md#file-is-not-valid-utf-8)会告诉 Claude 使用一条保留文件编码的 shell 命令来进行更改，或者先询问您是否将文件转换为 UTF-8。Claude 仍然可以通过删除被拒绝的文件并使用 Write 重新创建它来替换该文件。新文件为 UTF-8，因此原始编码会丢失。

## EndConversation 工具行为

EndConversation 工具结束当前会话。Claude 仅在两种情况下使用它：

* 当 Claude 发出明确警告且未能重定向对话后，您仍持续发送辱骂性消息时
* 当您明确要求 Claude 结束会话，并在 Claude 询问您是否仍要继续时予以确认

一般性的沮丧、粗言秽语或任务进行不顺利都不符合条件，对有害内容的请求也不符合，Claude 会拒绝这些请求而不是结束会话。Claude Code 遵循与 claude.ai 相同的方法，后者可以[结束少数聊天](https://www.anthropic.com/research/end-subset-conversations)。

Claude 结束交互式会话后，会话被锁定。新提示和大多数命令返回 `Claude ended this conversation. Start a new session (or /clear) to continue.`，只有 `/clear`、`/resume`、`/help`、`/exit` 和 `/feedback` 仍然可以运行。Claude Code 在会话的记录中记录结束，因此恢复已结束的会话会恢复锁定；会话的历史记录不会被删除。

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中使用 `-p` 标志恢复已结束的会话会出错并以代码 1 退出，因此脚本不会将已结束的运行读取为成功。

该工具从不提示权限，[PreToolUse hook](https://code.claude.com/docs/zh-CN/hooks.md#pretooluse) 也不会为其运行。只要还有任何其他工具存在，你也无法阻止它：命名 `EndConversation` 的[拒绝和询问规则](https://code.claude.com/docs/zh-CN/permissions.md#tool-specific-permission-rules)无效，`--disallowedTools` 和 `--tools` 列表都无法将其删除。这个豁免是有意的：该工具除了结束对话外什么都不做，从不读取或修改文件或数据，这种保护措施只有在应用它的会话无法将其关闭时才能有效。当你的拒绝规则删除所有其他工具并且也匹配 `EndConversation` 时，如 `"*"` 所做的那样，Claude Code 也会将其删除，而不是将其作为唯一工具保留，除非允许规则明确命名 `EndConversation`。删除所有其他工具但不匹配 `EndConversation` 的拒绝列表会将其保留在原位。

[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)永远不会获得该工具。共享主对话工具列表的后台任务会看到它，但在那里调用它不会结束任何内容。

在 CLI 中，该工具仅在以下所有条件都满足时出现：

* **模型**：会话的模型是 Claude Opus 4.8、Claude Sonnet 5、Claude Fable 5 或这些系列之一的更高版本。
* **使用入口**：交互式终端会话，包括 IDE 集成终端中的 `claude` 会话，这是 [JetBrains 插件](https://code.claude.com/docs/zh-CN/jetbrains.md)运行它的方式。该工具在以下会话等场景中不可用：
  * 非交互式 `-p` 运行
  * 通过 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) TypeScript 和 Python 包的会话
  * [GitHub Actions](https://code.claude.com/docs/zh-CN/github-actions.md)
  * [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)
* **启动模式**：不是 [`--bare`](https://code.claude.com/docs/zh-CN/headless#start-faster-with-bare-mode) 会话。bare 模式仅加载 shell 和文件工具，因此该工具从不在那里注册。
* **提供商**：在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 或 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 上不可用，或在通过[云网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)登录的会话上不可用。

## EnterWorktree 工具行为

EnterWorktree 工具会创建一个隔离的 [git worktree](https://code.claude.com/docs/zh-CN/worktrees.md) 并切换到其中。如果提供了 `path`，它会切换到一个现有的 worktree，而不是创建新的 worktree。

* **`path` 可以指定哪些 worktree**：首次进入时，目标可以是当前仓库的 worktree。在包含其他仓库的仓库中，目标也可以是嵌套在其中的仓库的 worktree。在 v2.1.352 或更高版本中，[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)可以拒绝嵌套仓库。
* **位于 `.claude/worktrees/` 之外的路径**：在 Claude 进入该位置的 worktree 之前，Claude Code 会请求您的批准，因为会话的工作目录和写入权限会移至该位置。
* **在 worktree 内部时**：在 worktree 会话中，只能使用 `path` 形式，且目标必须位于该会话所属仓库的 `.claude/worktrees/` 下。对于固定了工作目录的子代理（例如 [`isolation: worktree`](https://code.claude.com/docs/zh-CN/sub-agents#supported-frontmatter-fields)），同样如此。
* **工具缺失时**：一旦启用 [`permissions.blockWritesOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockwritesoutsideworkingdirectories)，Claude Code 会移除 `EnterWorktree` 和 `ExitWorktree`，或拒绝对它们的调用。如需继续在 worktree 中工作，请参阅 [Claude 没有 `EnterWorktree` 工具](https://code.claude.com/docs/zh-CN/worktrees#claude-has-no-enterworktree-tool)。

## Glob 工具行为

Glob 工具通过名称模式查找文件。在 Windows 上，它是默认工具集的一部分。在 macOS、Linux 和 WSL 上，Claude Code 将 Glob 和 [Grep](#grep-tool-behavior) 排除在默认工具集之外，Claude 改为通过 Bash 工具使用 `find` 和 `grep` 进行搜索。在 Claude 的 shell 中，这两个命令运行 `bfs` 和 `ugrep` 的嵌入式版本，搜索以 `Bash` 调用的形式到达您的 hook 和权限规则。

在 macOS、Linux 和 WSL 上，在以下情况下可以恢复 Glob 和 Grep 工具：

* 您在启动会话时在 [`--tools` 或 `--allowedTools`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 中指定 `Glob` 或 `Grep`，或在等效的 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 选项中指定。使用 `--tools` 时，您会获得列出的工具；在 `--allowedTools` 中指定任一工具会恢复两者。设置文件中的允许规则没有这种效果。
* 权限 [拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#match-all-uses-of-a-tool)、`--disallowedTools` 标志或 [`--restricted`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 从会话中移除 `Bash`。
* [子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#available-tools) 在其 `tools` 字段中列出 `Glob` 或 `Grep` 并排除 `Bash`。列出的工具仅对该子代理恢复；当它通过 [`--agent`](https://code.claude.com/docs/zh-CN/sub-agents#invoke-subagents-explicitly) 或 `agent` 设置作为主会话 Agent 运行时，则对整个会话恢复。
* 您使用 [Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md)，在该模式下，Claude 编写的代码默认可以调用这两个工具。如果您通过 `Bash` 规则或 hook 检查搜索，请[为这两个工具添加检查](https://code.claude.com/docs/zh-CN/code-mode.md#check-file-searches-from-code)。

### Glob 模式和结果

Glob 支持标准 glob 语法，包括用于递归目录匹配的 `**`：

* `**/*.js` 匹配任何深度的所有 `.js` 文件
* `src/**/*.ts` 匹配 `src/` 下的所有 `.ts` 文件
* `*.{json,yaml}` 匹配当前目录中的 `.json` 和 `.yaml` 文件

结果按修改时间排序，并有数量上限。如果达到上限，Claude 会在结果中看到截断标志，可以缩小模式范围。

Glob 默认不遵守 `.gitignore`，因此它会找到被 gitignore 的文件和跟踪的文件。这与 [Grep](#grep-tool-behavior) 不同，后者会跳过被 gitignore 的文件。要使 Glob 遵守 `.gitignore`，请在启动 Claude Code 前设置 `CLAUDE_CODE_GLOB_NO_IGNORE=false`。

### Glob 权限检查

Claude Code 在检查搜索目录是否存在之前决定 Glob 调用的权限。它仍然对 [工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories) 之外的缺失 `path` 运行读取权限检查，因此针对某个路径的权限提示并不意味着该路径存在。

## Grep 工具行为

Grep 工具在文件内容中搜索模式。在 macOS、Linux 和 WSL 上，Grep 在与 Glob 相同的条件下默认不可用。有关两个工具何时可用的信息，请参阅 [Glob 工具行为](#glob-tool-behavior)。

Grep 基于 [ripgrep](https://github.com/BurntSushi/ripgrep) 构建，使用 ripgrep 的正则表达式语法。包含正则表达式元字符的模式需要转义。例如，在 Go 代码中查找 `interface{}` 需要使用模式 `interface\{\}`。ripgrep 拒绝的模式、glob 或文件类型会返回一个包含 ripgrep 诊断信息的错误，以便 Claude 可以更正输入并重新搜索。

三种输出模式控制返回的内容：

* `files_with_matches`：仅文件路径，无行内容。这是默认值。
* `content`：匹配的行及其文件和行号。当工具的 `offset` 参数指向某个有匹配项的模式的最后一个匹配项之后时，Grep 返回 `No entries at this offset`，因此 Claude 会扩大或重置偏移量，而不是得出模式不匹配的结论。
* `count`：每个文件的匹配行数，后跟所有匹配文件的总计数。对于可以匹配换行符的 `multiline` 模式，Grep 统计的是匹配项数。

Claude 可以使用 `glob` 参数（如 `**/*.tsx`）按文件范围限制结果，或使用 `type` 参数（如 `py` 或 `rust`）按语言限制结果。默认情况下，模式在单行内匹配。Claude 可以设置 `multiline: true` 以跨行边界匹配。

Grep 遵守 `.gitignore`，因此被 gitignore 的文件会被跳过。要搜索被 gitignore 的文件，Claude 直接传递其路径。

Claude Code 在检查搜索 `path` 是否存在之前决定 Grep 调用的权限。它仍然对 [工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories) 之外的缺失 `path` 运行读取权限检查，因此路径的权限提示并不意味着该路径存在。

如果 Claude 在 Bash 工具中使用 `grep` 未能找到您确定存在的文本，则可能是它跳过了该文件：

* 在 macOS、Linux 和 WSL 上，默认情况下 Claude 的 shell 中的 `grep` 是[内嵌的 `ugrep`](#glob-tool-behavior)。它会在递归搜索中排除二进制文件和被 gitignore 的文件。
* 要在这些文件中搜索，请让 Claude 使用 `command grep -ra`，它会运行系统的 `grep`。

## LSP 工具行为

LSP tool 从运行的语言服务器为 Claude 提供代码智能。在每次文件编辑后，它会自动报告类型错误和警告，以便 Claude 可以在没有单独构建步骤的情况下修复问题。Claude 也可以直接调用它来导航代码：

* 跳转到符号的定义
* 查找对符号的所有引用
* 获取位置处的类型信息
* 列出文件中的符号
* 在工作区中按名称搜索符号
* 查找接口的实现
* 追踪调用层次结构

Claude Code 会保持该工具处于非活动状态，直到您为您的语言安装[代码智能插件](https://code.claude.com/docs/zh-CN/plugins/code-intelligence.md)。在[云会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中，Claude Code 不会启动 plugin 语言服务器，因此 LSP tool 在那里保持非活动状态。Claude Code 从 plugin 获取语言服务器的配置，您需要自己安装服务器二进制文件。

Claude Code 对于无法启动其语言服务器的文件上的每个 LSP 调用都会返回错误结果。

## Monitor 工具

Monitor 工具让 Claude 在后台监视某些内容，并在其发生变化时做出反应，而无需暂停对话。您可以要求 Claude：

* 跟踪日志文件并在错误出现时标记
* 轮询 PR 或 CI 作业并在其状态更改时报告
* 监视目录中的文件更改
* 跟踪您指向的任何长时间运行脚本的输出
* 连接到 WebSocket 源并在每条消息到达时报告

对于大多数监视，Claude 会编写一个小脚本，在后台运行它，并在每行输出到达时接收。对于已经推送事件的服务器，Claude 可以打开 [WebSocket](#websocket-source) 而不是运行脚本。

每个 Claude 启动的监视都有一个截止时间：默认为 5 分钟，最多 30 分钟，在 [非交互式](https://code.claude.com/docs/zh-CN/headless.md) 运行中使用单个提示和 `-p` 时最多 10 分钟。

在截止时间时，监视结束。Claude 会收到一个通知，因此如果仍然需要，它可以重新启动监视。

通过要求 Claude 取消监视或结束会话来停止监视。当您停止启动了监视的 [子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)（例如来自 `/tasks`）时，这些监视会随之停止。

当 Monitor 运行命令时，它使用与 Bash 相同的 [权限规则](https://code.claude.com/docs/zh-CN/permissions.md#tool-specific-permission-rules)，因此您为 Bash 设置的 `allow` 和 `deny` 模式也适用于此处。当 [自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode) 处于活动状态时，Claude Code 会搁置命名 `Monitor` 本身的允许规则，以及它删除的其他 [广泛允许规则](https://code.claude.com/docs/zh-CN/permission-modes.md#how-the-classifier-evaluates-actions)，因此分类器以与审查 Bash 命令相同的方式审查 Monitor 命令。

在以下情况下，Monitor 需要最低版本或 Git Bash：

* **最低版本**：在 Amazon Bedrock、Claude Platform on AWS、Google Cloud 的 Agent Platform 或 Microsoft Foundry 上，或者设置了 `DISABLE_TELEMETRY` 或 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 时，Monitor 需要 Claude Code v2.1.310 或更高版本。此要求在 [功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching) 关闭时适用
* **Windows**：仅当安装了 [Git Bash](https://code.claude.com/docs/zh-CN/setup.md#set-up-on-windows) 时该工具才可用

插件可以声明在插件处于活动状态时自动启动的监视，而不是要求 Claude 启动它们。请参阅 [插件监视器](https://code.claude.com/docs/zh-CN/plugins/components.md#monitors)。

### WebSocket 源

当服务器已经通过 WebSocket 推送事件时，Claude 可以直接连接到它，而不是编写轮询脚本。每种套接字活动要么成为一个事件，要么结束监视：

* **文本消息**：每条消息都成为一个事件，即使消息跨越多行。
* **二进制消息**：不通过。Claude 接收一个占位符行，例如 `[binary frame, 512 bytes]`。
* **大于 1 MiB 的消息**：监视结束，因此请订阅存在的过滤源。
* **套接字关闭**：监视结束，Claude 接收关闭代码。

WebSocket 监视采用 `ws` 输入代替 `command`，单个 Monitor 调用不能将两者结合。`ws` 输入有两个字段：

| 字段 | 必需 | 描述 |
| :- | :- | :- |
| `url` | 是 | 要连接的端点。必须是 `ws://` 或 `wss://` URL，不包含嵌入的凭据或空格，仅使用 ASCII 字符 |
| `protocols` | 否 | 在握手期间提供的 WebSocket 子协议名称。每个条目必须是有效的子协议令牌，列表不能包含重复项 |

`timeout_ms` 截止时间也适用于 WebSocket 监视：监视在截止时间结束，`TaskStop` 会提前取消它。

如果没有 `Monitor` 允许规则，Claude 打开 WebSocket 之前会向您显示权限提示；在 [自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode) 中则由分类器决定，除非适用某条 [询问规则](#bash-rules-that-deny-or-prompt-for-websocket-watches)。该提示不提供跳过同一主机的未来提示的选项。

#### WebSocket 监视被拒绝的地址和主机

Claude Code 拒绝指向私有、链接本地或云元数据地址的 URL，包括您的计算机解析为其中之一的主机名。在 [代理](https://code.claude.com/docs/zh-CN/network-config.md#proxy-configuration) 之后，监视可以访问私有、链接本地或云元数据地址，除非代理阻止它，因为 Claude Code 不会检查代理找到的地址。Claude Code 还拒绝 `sandbox.network.deniedDomains` 中的主机，以及当在托管设置中设置了 [`allowManagedDomainsOnly`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowmanageddomainsonly) 时，任何在托管允许列表之外的主机。

如果代理之后的监视因 `could not resolve <host>` 而失败，请将 [`CLAUDE_CODE_PROXY_RESOLVES_HOSTS`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为 `1` 并重新启动 Claude Code v2.1.319 或更高版本，以便由代理查找主机名。

#### 拒绝 WebSocket 监视或对其进行提示的 Bash 规则

如果 Claude Code 拒绝了打开 WebSocket 的 `Monitor` 调用，请查找写为 `Bash` 或 `Bash(*)` 的 [拒绝或询问规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)。如果尽管您设置了 `Monitor` 允许规则，该调用仍出现提示，也请同样检查。针对所有 Bash 命令的规则同样涵盖这些 WebSocket 监视：

* **拒绝规则**：如果该规则在会话开始时已存在，Claude 将不会拥有 Monitor 工具，因此无法启动监视。如果您在会话期间添加该规则，Claude 的下一次 `Monitor` 调用将被拒绝。拒绝信息为 `Permission to use Monitor has been denied: it runs code as Bash does, and a rule denies Bash.`
* **询问规则**：系统会请您批准该监视。允许规则、`PreToolUse` hook、`bypassPermissions` 模式或自动模式分类器都无法代您批准。您可以通过 [`PermissionRequest` hook](https://code.claude.com/docs/zh-CN/hooks#permissionrequest) 批准它。在无人能够响应的情况下（例如在 `dontAsk` 模式中），Claude Code 会拒绝该监视。

要允许这些监视运行，请将规则收窄到您实际针对的命令，例如 `Bash(rm *)`。

在 Claude Code v2.1.319 或更高版本中，询问规则以及您在会话期间添加的拒绝规则会涵盖这些监视。

## NotebookEdit 工具行为

NotebookEdit 一次修改一个 Jupyter notebook 单元格，按其 `cell_id` 定位单元格。

三种编辑模式控制目标单元格发生的情况：

* `replace`：覆盖单元格的源。这是默认值。
* `insert`：在目标后添加新单元格。没有 `cell_id` 时，新单元格位于 notebook 的开始。需要 `cell_type` 设置为 `code` 或 `markdown`。
* `delete`：删除目标单元格。

NotebookEdit 会拒绝更改某些[非 UTF-8 文件](#non-utf-8-files)，例如 Windows-1252 编码的 notebook。

权限规则使用 `Edit(...)` 路径格式。像 `Edit(notebooks/**)` 这样的规则涵盖该目录中的 NotebookEdit 调用。

### 替换单元格会清除文件中已保存的输出

当 NotebookEdit 替换代码单元格时，其执行计数和已保存的输出会被清除。要恢复输出，请重新运行该单元格以及所有使用其定义的函数或变量的单元格。有关 VS Code 工作流，请参阅[编辑 Jupyter notebooks](https://code.claude.com/docs/zh-CN/vs-code-guide.md#work-with-jupyter-notebooks)。

## PowerShell 工具

PowerShell 工具让 Claude 能够原生运行 PowerShell 命令。在 Windows 上，这意味着命令在 PowerShell 中运行，而不是通过 Git Bash 路由。该工具的可用性取决于您的平台：

* **Windows 不带 Git Bash**：该工具自动启用。
* **Windows 安装了 Git Bash**：对于 claude.ai 和 Console 账户，该工具默认启用；在 Amazon Bedrock、Google Cloud 的 Agent Platform 和 Microsoft Foundry 会话中，设置 `CLAUDE_CODE_USE_POWERSHELL_TOOL=1` 以启用它，或设置 `0` 以关闭它。
* **Linux、macOS 和 WSL**：该工具需要手动启用。

您的 [PreToolUse hook](https://code.claude.com/docs/zh-CN/hooks.md#powershell) 在 `tool_input.command` 中接收该工具的命令字符串，字段与 Bash 工具相同。

在检查 shell 命令的 hooks 中匹配 `Bash|PowerShell`；[PowerShell hook 输入部分](https://code.claude.com/docs/zh-CN/hooks.md#powershell)解释了为什么仅匹配 `Bash` 是不够的。

### 启用 PowerShell 工具

在您的环境或 `settings.json` 中设置 `CLAUDE_CODE_USE_POWERSHELL_TOOL=1`：

```json theme={null}
{
  "env": {
    "CLAUDE_CODE_USE_POWERSHELL_TOOL": "1"
  }
}
```

在 Linux、macOS 和 WSL 上，该工具需要 PowerShell 7 或更高版本：安装 `pwsh` 并确保它在您的 `PATH` 中。

在 Windows 上，Claude Code 自动检测 PowerShell 7+ 的 `pwsh.exe`，如果没有则回退到 PowerShell 5.1 的 `powershell.exe`。启用该工具后，Claude 将 PowerShell 视为主 shell。当安装了 Git Bash 时，Bash 工具仍可用于 POSIX 脚本。

Claude Code 使用 `-ExecutionPolicy Bypass` 仅在进程范围内生成 PowerShell，因此 `.ps1` 脚本和模块导入可以在默认 Windows 安装上工作，无需更改机器的策略。进程范围的绕过不会覆盖组策略 `MachinePolicy` 或 `UserPolicy`，因此企业策略仍然适用。要改为遵守机器的有效执行策略，请设置 `CLAUDE_CODE_POWERSHELL_RESPECT_EXECUTION_POLICY=1`。

### Bash 拒绝规则也会关闭 PowerShell 工具

在安装了 Git Bash 的 Windows 上，在您的某个设置文件中或通过 `--disallowedTools` 拒绝 Bash，也会在该会话中关闭 PowerShell 工具。

`Bash` 规则不会限制 PowerShell 工具，后者有[自己的权限规则](https://code.claude.com/docs/zh-CN/permissions.md#powershell)，因此让其保持开启可能会让 Claude 运行您的规则在 Bash 中所拒绝的内容。

要在存在 Bash 拒绝规则的同时保持 PowerShell 工具开启，请执行以下任一操作：

* 在您的环境或设置文件的 `env` 块中设置 `CLAUDE_CODE_USE_POWERSHELL_TOOL=1`，如[启用 PowerShell 工具](#enable-the-powershell-tool)中所示。
* 向设置文件添加限定范围的 [`PowerShell` 权限规则](https://code.claude.com/docs/zh-CN/permissions#powershell)，例如 `PowerShell(git push *)` 拒绝规则。

如果没有其中任何一项，Bash 拒绝规则会关闭什么取决于该规则：

* **限定范围的规则，例如 `Bash(git push *)`**：仅关闭 PowerShell，且不发出警告。
* **移除整个 Bash 工具的规则，例如单独的 `Bash`**：关闭两个 shell 工具，使 Claude 在该会话中没有任何 shell 工具可用。

### 设置、hooks 和 skills 中的 shell 选择

三个额外的设置控制 PowerShell 的使用位置：

* [`settings.json`](https://code.claude.com/docs/zh-CN/settings-reference#defaultshell) 中的 `"defaultShell": "powershell"`：通过 PowerShell 路由交互式 `!` 命令。需要启用 PowerShell 工具。
* 单个[命令 hook](https://code.claude.com/docs/zh-CN/hooks.md#command-hook-fields) 上的 `"shell": "powershell"`：在 PowerShell 中运行该 hook。Hooks 直接生成 PowerShell，因此无论 `CLAUDE_CODE_USE_POWERSHELL_TOOL` 如何，这都有效。
* [skill frontmatter](https://code.claude.com/docs/zh-CN/skills.md#frontmatter-reference) 中的 `shell: powershell`：在 PowerShell 中运行 `` !`command` `` 块。需要启用 PowerShell 工具。

### PowerShell 命令中的工作目录和变量

默认情况下，当主会话中的前台 PowerShell 命令结束时所在位置位于您的[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)之外，Claude Code 会重置到项目目录。要在每条命令之后都进行重置，请设置 `CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1`。

PowerShell 命令会接收 hook 通过 `CLAUDE_ENV_FILE` 持久化的变量，具体条件请参阅 [PowerShell 命令中的持久化变量](https://code.claude.com/docs/zh-CN/hooks.md#persisted-variables-in-powershell-commands)。需要 Claude Code v2.1.296 或更高版本。

### PowerShell 中搜索和 `git diff` 的退出码 1

如果 Claude 在 PowerShell 工具中运行的 `grep` 或 `rg` 搜索没有匹配到任何内容并显示 `Error: Exit code 1`，则该搜索并未失败。您无需执行任何操作。当搜索是较长命令的一部分时，可能会出现此错误。例如，当 `rg` 以退出码 1 退出时，`rg foo | Out-Null` 会显示该错误，而 `rg foo` 不会。

PowerShell 工具可以将来自 `grep`、`rg`、`egrep`、`fgrep`、`findstr`、`git grep` 和 `git diff` 的退出码 1 视为正常结果。这些搜索使用退出码 1 表示没有匹配。对于 `git diff`，退出码 1 表示文件存在差异。在带有 `shell: powershell` 的 skill 中，如果 Claude 运行某条命令时显示该错误，则该命令[被视为失败](https://code.claude.com/docs/zh-CN/skills.md#when-an-injected-command-fails)。

### Windows 编码和退出代码

当 PowerShell 工具使用 PowerShell 5.1 时，使用 `>` 和 `>>` 的重定向会写入 UTF-8 文件。

如果您在 PowerShell 工具中看到以下错误之一，则命令并未失败：

* **`where.exe`**：未找到匹配项时显示 `Error: Exit code 1`
* **`fc.exe` 和 `diff.exe`**：文件不同时显示 `Error: Exit code 1`
* **`robocopy`**：1 到 7 之间的退出码，用于报告诸如已复制文件之类的结果。复制失败时以 8 或更高的退出码退出。

### 预览限制

PowerShell 工具在预览期间有以下已知限制：

* PowerShell 配置文件未加载
* 在 Windows 上，不支持沙箱化

## Read 工具行为

Read 工具接收文件路径并返回带有行号的文件内容。它还可以读取图像、PDF 和 Jupyter 笔记本。

### 读取图像

Read 将 PNG、JPEG、GIF 和 WebP 文件作为 Claude 可以看到的视觉内容返回。Claude 可能会看到大型屏幕截图的缩小版本。如果 Claude 遗漏了细微的细节，请要求它裁剪您关注的区域，例如通过 Bash 使用 ImageMagick，然后读取裁剪后的图像。

Read 会拒绝读取大于 128 MB 的图像文件。请参阅 [File is too large to read as an image](https://code.claude.com/docs/zh-CN/errors.md#file-is-too-large-to-read-as-an-image)。

### 读取 PDF

Claude 完整读取短 `.pdf` 文件。对于超过 10 页的 PDF，它使用 `pages` 参数按范围读取，例如 `"1-5"`，一次最多 20 页。

如果页面范围读取失败并显示 `pdftoppm is not installed`，请为您的平台安装 poppler-utils：

* **macOS**：`brew install poppler`
* **Debian 和 Ubuntu**：`apt-get install poppler-utils`
* **Windows 和其他平台**：一个将 `pdftoppm` 放在 `PATH` 上的 poppler 构建

### 读取 Jupyter 笔记本

对于 `.ipynb` 文件，Read 返回所有单元格及其输出。

如果笔记本的单元格总量超过 256 KB，或超过 [token 限制](#large-files)，则会返回错误。在 v2.1.346 或更高版本中，Claude 随后可以使用 `offset` 和 `limit` 读取其中一定范围的单元格。Read 会拒绝读取超过 100 MB 的笔记本文件。

### Read 拒绝读取的二进制文件

Read 会拒绝读取其视为二进制扩展名的文件，例如 `.xlsx`、`.parquet`、`.heic` 或 `.zip`。如果有适用于该文件类型的 skill，错误会引导 Claude 使用该 skill，否则会引导其使用能够读取该格式的 shell 命令或脚本。

如果您 [`@` 提及](https://code.claude.com/docs/zh-CN/common-workflows#reference-files-and-directories)一个被 Read 拒绝的文件，Claude 会收到该文件的路径，但不会收到其内容。

### 大型文件

单次 Read 调用最多返回一定的 token 限制。要更改该限制，请设置 [`CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS`](https://code.claude.com/docs/zh-CN/env-vars) 变量。Claude 会使用 `offset` 和 `limit` 参数分页读取较大的文本文件。

在 Claude Code v2.1.296 或更高版本中，Claude 也可以改为设置 `allow_large: true`，在一次调用中读取整个文件或较长的行范围。它会在需要时这样做，例如因为您要求读取整个文件。此类读取的大小依据会话[上下文窗口](https://code.claude.com/docs/zh-CN/context-window.md)中的剩余空间来确定，而不是依据默认限制。图像、PDF 和笔记本仍保留各自的限制。

当读取超过默认限制时，Claude 收到的内容：

* **整个文件超过 token 限制**：文件的第一页，并附带 `PARTIAL view` 通知，说明它接收了多少文件内容以及如何使用 `offset` 和 `limit` 读取更多内容
* **整个文件超过 256 KB，或使用 `offset` 或 `limit` 的读取超过 token 限制**：一个错误，告诉它使用 `offset` 和 `limit` 读取一部分内容，或改用 [Grep](#grep-tool-behavior) 搜索特定内容

## SendFeedback 工具行为

Claude 起草的反馈已于 2026 年 12 月 7 日移除，同时移除的还有其 SendFeedback 工具、草稿卡片和 `/feedback` 队列。要发送反馈，请在 Claude Code 提示符处运行 [`/feedback`](https://code.claude.com/docs/zh-CN/commands#all-commands)，并自行撰写报告。

您未发送的草稿以 JSON 文件形式保留在 `~/.claude/feedback/drafts/` 中。自草稿最后一次保存起满 30 天后，[自动清理](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)可能会删除该草稿；如果您的 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays) 设置更短，则会更早删除。

## Task 工具可用性

Task 跟踪工具如下：

* 四个 Task 工具：`TaskCreate`、`TaskGet`、`TaskUpdate` 和 `TaskList`
* `TodoWrite`，当您设置 [`CLAUDE_CODE_ENABLE_TASKS=0`](https://code.claude.com/docs/zh-CN/env-vars) 时，它会取代 Task 工具

在以下情况下，Claude Code 默认提供这些工具：

* 您使用 Opus 4.7、Sonnet 4.6、Haiku 4.5 或更早的模型
* 您在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)或[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中工作，无论使用哪个模型

在其他情况下，这些工具处于关闭状态，直到您选择加入，并且 Claude 在工作时不会向[任务列表](https://code.claude.com/docs/zh-CN/interactive-mode.md#task-list)添加任何内容。这些情况包括 Claude Code 无法识别的模型 ID，例如通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)提供的自定义模型名称。

在较新的模型上，Claude 可以在没有书面清单的情况下跟踪多步骤工作，而这些工具的定义和提醒会占用上下文。若要选择加入，请执行以下操作之一：

* 在启动 Claude Code 之前导出 [`CLAUDE_CODE_ENABLE_TODO_TOOLS=1`](https://code.claude.com/docs/zh-CN/env-vars)，例如 `CLAUDE_CODE_ENABLE_TODO_TOOLS=1 claude`
* 在 [`--allowedTools`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 中命名其中一个工具，例如 `claude --allowedTools TaskCreate`
* 在 [`--tools`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 中列出这些工具，这会将会话的内置工具限制为它命名的工具。将您想要的工具与您使用的其他内置工具一起包括
* 在 Agent SDK 中，[`allowedTools` 和 `tools` 选项](https://code.claude.com/docs/zh-CN/agent-sdk/todo-tracking#model-availability)的工作方式与这两个标志相同

### 子代理和 agent team 中的 Task 跟踪工具

子代理仅在您的会话拥有 Task 跟踪工具时才拥有这些工具。进程内 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 队友在您的会话拥有 Task 跟踪工具时也拥有这些工具。

[分割窗格](https://code.claude.com/docs/zh-CN/agent-teams.md#choose-a-display-mode)队友是一个单独的 Claude Code 进程，它[继承](https://code.claude.com/docs/zh-CN/agent-teams.md#permissions)您的 `--tools` 列表和拒绝规则，但不继承 `--allowedTools`，因此请检查您的设置：

* **没有 `--tools` 列表或拒绝规则，且未为队友设置 `CLAUDE_CODE_ENABLE_TODO_TOOLS`**：队友拥有其自身模型默认具备的 Task 跟踪工具。
* **在您的 shell 中导出了 `CLAUDE_CODE_ENABLE_TODO_TOOLS`**：Claude Code 不会将该变量传递给队友。若要同时为队友设置该变量，请在启动会话时通过 [`--settings`](https://code.claude.com/docs/zh-CN/settings#change-a-setting-for-one-session) 传入：`claude --settings '{"env":{"CLAUDE_CODE_ENABLE_TODO_TOOLS":"1"}}'`。
* **`--tools` 中命名了 Task 跟踪工具**：队友在任何模型上都拥有这些工具。
* **某个 Task 跟踪工具未包含在 `--tools` 中或在拒绝规则中被命名**：队友不具备该工具。

## WebFetch 工具行为

Claude 使用 WebFetch 在网页上查找信息。URL 可以来自您，也可以来自 Claude，例如来自 [WebSearch](#websearch-tool-behavior) 的结果。对于大多数页面，Claude 看不到完整文本。它会针对页面提出一个问题，由单独的模型调用读取页面并返回答案。

### 允许某个域名

终端和 VS Code 会话[默认以自动模式启动](https://code.claude.com/docs/zh-CN/permission-modes.md#which-mode-a-session-starts-in)。在自动模式下，获取之前不会显示权限提示，但 `ask` 规则匹配的域名除外。此时由[分类器](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)审查获取操作，并且分类器可以阻止该操作。在 Manual 和 `acceptEdits` 模式下，Claude Code 会请求您的权限。

要预先批准某个域名，请在[设置文件](https://code.claude.com/docs/zh-CN/settings.md)中添加允许规则，或在权限提示提供该选项时选择 **Yes, and don't ask again for `<domain>`**。以下示例允许 `example.com`：

```json theme={null}
{
  "permissions": {
    "allow": ["WebFetch(domain:example.com)"]
  }
}
```

要进行确认，请在会话中运行 `/permissions`。对话框会列出该规则。选择该规则即可查看它来自哪个设置。

| 要允许 | 使用此规则 |
| :- | :- |
| 单个域名 | `WebFetch(domain:example.com)` |
| 其子域名 | `WebFetch(domain:*.example.com)` |
| 所有网站 | `WebFetch` 或 `WebFetch(domain:*)`。请参阅[两者的区别](https://code.claude.com/docs/zh-CN/permissions.md#allow-or-deny-every-fetch)。 |

有了 `domain:` 允许规则，[沙箱中的 Bash 命令](https://code.claude.com/docs/zh-CN/sandbox-setup.md#network-isolation)也可以访问该域名，除非某个设置（例如托管的 [`allowManagedDomainsOnly`](https://code.claude.com/docs/zh-CN/sandbox-admin-config#keep-developers-from-widening-the-policy) 键）使沙箱隔离忽略该规则。

### 阻止网站或关闭 WebFetch

| 要 | 请执行以下操作 |
| :- | :- |
| 阻止某个域名 | 将该域名的 `WebFetch(domain:...)` 规则添加到 `deny` |
| 要求对某个域名进行提示 | 将该域名的 `WebFetch(domain:...)` 规则添加到 `ask` |
| 关闭 WebFetch | 将 `WebFetch` 添加到 `deny`，或将 [`CLAUDE_CODE_DISABLE_WEB_FETCH`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为 `1` |

在沙箱之外，如果允许使用 Bash，Claude 仍然可以使用 `curl`、`wget` 或其他工具访问任何 URL。请参阅[特定于工具的权限规则](https://code.claude.com/docs/zh-CN/permissions.md#tool-specific-permission-rules)。

要将 `WebFetch` 规则应用于您的组织，请将其放入[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)。

### 修复意外的 WebFetch 提示和拒绝

下表列出了针对获取被阻止或拒绝的情况，以及出现意料之外的权限提示或未出现预期权限提示的情况的修复方法。

| 症状 | 处理方法 |
| :- | :- |
| 您已允许的域名获取失败 | 该 URL 还必须通过 [WebFetch 域名安全检查](https://code.claude.com/docs/zh-CN/data-usage.md#webfetch-domain-safety-check)，除非您使用 [`skipWebFetchPreflight`](https://code.claude.com/docs/zh-CN/settings-reference#skipwebfetchpreflight) 关闭该检查。请参阅 [WebFetch 域名安全检查失败](https://code.claude.com/docs/zh-CN/errors.md#webfetch-domain-safety-check-failed)。 |
| 在自动模式下，获取被阻止且您没有看到提示 | 为该域名添加允许规则。如果是分类器阻止了获取，您也可以在终端中打开 `/permissions`，并在 **Recently blocked** 选项卡下[批准该获取](https://code.claude.com/docs/zh-CN/auto-mode-config.md#review-denials)，以便 Claude 重试。 |
| 在 `claude -p` 或 Agent SDK 中，获取被拒绝 | 这些运行[以 Manual 模式启动](https://code.claude.com/docs/zh-CN/permission-modes.md#which-mode-a-non-interactive-run-starts-in)，需要批准的调用会被拒绝。请添加允许规则或以自动模式启动。 |
| 您自己设置文件中的规则不起作用 | 如果您的组织设置了 [`allowManagedPermissionRulesOnly`](https://code.claude.com/docs/zh-CN/settings-reference#allowmanagedpermissionrulesonly)，Claude Code 会在 `WebFetch` 调用中忽略该规则。请让管理员将其添加到托管设置中。 |
| 将域名添加到沙箱的 [`allowedDomains`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-alloweddomains) 后仍继续出现权限提示 | 该列表不会批准获取操作，因此请添加 WebFetch 允许规则 |
| 您未允许的域名没有出现提示 | 对于一组内置的预先批准文档域名，以及在 `auto` 和 `bypassPermissions` 模式下，Claude Code 会跳过提示。如果仍要求提示，请为该域名添加 `ask` 规则。沙箱中的 Bash 命令不会继承预先批准的集合。 |
| claude.ai Artifact 链接又带来了一个提示 | 请参阅[读取与您共享的 Artifact](https://code.claude.com/docs/zh-CN/artifacts.md#read-an-artifact-shared-with-you) |

### 修复失败的 WebFetch 请求

以下修复方法适用于 Claude 表示无法获取某个页面的情况。

| 症状 | 处理方法 |
| :- | :- |
| 在云端会话中，Claude 说网络阻止了该域名 | 在云端会话中仅有允许规则是不够的。还需将该域名[添加](https://code.claude.com/docs/zh-CN/cloud-environments.md#allow-specific-domains)到云环境的网络访问中。 |
| Claude 无法获取本地或内网服务器 | WebFetch [拒绝 `localhost`](https://code.claude.com/docs/zh-CN/errors#webfetch-cannot-fetch-localhost) 以及任何其他不含点的主机名。让 Claude 通过 Bash 工具使用 `curl` 访问该服务器。 |
| Claude 报告重定向并就此停止 | 让 Claude 获取新的 URL。当重定向对主机的更改不仅仅是添加或删除 `www.` 时，WebFetch 会返回新的 URL，而不返回页面内容。 |
| Claude 说下载超时 | 下载在五分钟后会失败。要更改该限制，请设置 [`CLAUDE_CODE_WEBFETCH_DEADLINE_MS`](https://code.claude.com/docs/zh-CN/env-vars#variables)。 |

### 修复缺失或过时的页面内容

Claude 的回复可能会遗漏页面上 Claude 未询问的任何内容。在终端中，按 `Ctrl+O` 可查看 Claude 提出的问题以及它收到的答案。

| 症状 | 处理方法 |
| :- | :- |
| Claude 说页面没有涵盖您知道其中存在的内容 | 让 Claude 重新获取该页面，并告诉它要查找什么。如需原始页面，请让它通过 Bash 工具对该 URL 运行 `curl`。 |
| Claude 遗漏了长页面的结尾部分，或说页面的一部分未被读取 | 让 Claude 获取页面的下一部分。这需要 Claude Code v2.1.290 或更高版本。[`web-fetch` 子代理](#web-fetch-subagent)会完整读取最多约 48,000 个字符的页面，而 Claude 调用 WebFetch 时，WebFetch 会读取前 100,000 个字符。 |
| Claude 描述的是页面最近更改之前的样子 | WebFetch 会在 15 分钟内重复使用页面的副本。要更改该时长，请设置 [`CLAUDE_CODE_WEBFETCH_CACHE_TTL_MS`](https://code.claude.com/docs/zh-CN/env-vars#variables)。 |

### 查明 WebFetch 不可用的原因

如果 Claude 无法获取任何页面，请在终端或 VS Code 会话中运行 `/status`，并检查 `Organization configuration` 和 `Organization policy` 行：

* **`Organization configuration` 列出了 `HIPAA`**：WebFetch 已关闭。请参阅[开发者在 Claude Code 中看到的内容](https://code.claude.com/docs/zh-CN/hipaa-setup.md#what-developers-see-in-claude-code)。
* **`Organization policy` 报告策略未加载并提到了 web fetch**：请按照该行给出的任何修复方法操作。一旦允许 WebFetch 的策略加载完成，WebFetch 就会恢复可用，无需重启。

如果 `/status` 两者都未显示，请在[设置文件](https://code.claude.com/docs/zh-CN/settings.md#find-or-create-your-settings-files)中查找 `deny` 下的 `WebFetch`，或查找是否将 `CLAUDE_CODE_DISABLE_WEB_FETCH` 设置为 `1`。要重新启用 WebFetch，请删除该规则，或取消设置该变量并启动新会话。如果规则位于[托管设置](https://code.claude.com/docs/zh-CN/settings.md#check-what-your-organization-enforces)中，请让管理员将其删除。

### web-fetch 子代理

`web-fetch` 是 Claude Code 内置的[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#built-in-subagents)，负责为 Claude 读取网页。当 Claude 需要某个页面时，它会调用 [Agent 工具](#agent-tool-behavior)，将 URL 和关于该页面的问题传给 `web-fetch`。该子代理调用 WebFetch、读取页面，并将答案发送给 Claude。

当您在 Claude Code v2.1.287 或更高版本上使用 claude.ai 账户登录时，您的会话可以使用该子代理。如果没有该子代理，Claude 会自行调用 WebFetch，并由 Claude Code 用于[后台任务](https://code.claude.com/docs/zh-CN/model-config.md#environment-variables)的模型读取页面。在以下等配置中，该子代理处于关闭状态：

* 您已[关闭该子代理](#turn-off-the-web-fetch-subagent)
* 您在 Claude Code v2.1.330 或更高版本上通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)连接
* Claude Code [不获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)，例如在 Amazon Bedrock 上或设置了 `DISABLE_TELEMETRY` 时

以下迹象表示页面是由该子代理获取的：

* **终端**：权限提示的标题为 `Fetch · from the web-fetch agent`。以 `Received` 开头的行只显示大小，例如 `Received 87 bytes`。
* **VS Code**：获取操作显示为 **Agent** 行
* **桌面应用或 claude.ai/code**：获取操作显示为可打开子代理窗格的行
* **`claude -p` 或 Agent SDK**：在 [`system/init` 事件](https://code.claude.com/docs/zh-CN/headless#read-session-metadata)中，`agents` 列出了 `web-fetch`，而 `tools` 未列出 `WebFetch`

#### web-fetch 子代理运行在哪个模型上

默认情况下，`web-fetch` 子代理运行在 `haiku` [模型别名](https://code.claude.com/docs/zh-CN/model-config.md#model-aliases)所指向的模型上。如果该子代理无法使用该模型，例如您的 [`availableModels`](https://code.claude.com/docs/zh-CN/model-config#restrict-model-selection) 允许列表未包含该模型，它会运行在与启动它的对话相同的模型上。要自行选择模型，请[让所有子代理运行在同一个模型上](https://code.claude.com/docs/zh-CN/sub-agents.md#run-every-subagent-on-one-model)。

#### web-fetch 子代理与规则、hook 和 CLAUDE.md

您的 `WebFetch` [权限规则](https://code.claude.com/docs/zh-CN/permissions.md#webfetch)适用于 `web-fetch` 子代理获取的页面，匹配 `WebFetch` 的 `PreToolUse` 和 `PostToolUse` [hook](https://code.claude.com/docs/zh-CN/hooks.md) 也同样适用。

| 您的配置 | 使用子代理时的变化 | 处理方法 |
| :- | :- | :- |
| 关于获取哪些页面的 CLAUDE.md 指令 | 子代理启动时不带您的 CLAUDE.md 文件，包括您组织的托管 CLAUDE.md | 使用 `WebFetch` 权限规则限制获取 |
| `SubagentStart` 或 `SubagentStop` hook | 只有在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中定义的 hook 会为此子代理运行 | 在任何其他设置文件中，使用匹配 `WebFetch` 的 `PreToolUse` 或 `PostToolUse` hook |
| 解析 `WebFetch` 结果的 `PostToolUse` hook | 结果是页面文本。当 Claude 自行调用 WebFetch 时，结果是对 Claude 问题的回答。 | 在 hook 中同时处理页面文本和回答 |
| 阻止 `Agent` 调用的 `PreToolUse` hook | Claude 使用 `Agent` 工具启动子代理，因此页面不会被获取 | [关闭该子代理](#turn-off-the-web-fetch-subagent) |

#### 关闭 web-fetch 子代理

当您的配置依赖于 Claude 自行调用 WebFetch 时，例如当 `PreToolUse` hook 阻止所有 `Agent` 调用时，请关闭 `web-fetch` 子代理。将此[拒绝规则](https://code.claude.com/docs/zh-CN/sub-agents.md#disable-specific-subagents)添加到[设置文件](https://code.claude.com/docs/zh-CN/settings.md)中，或添加到托管设置中以覆盖您的组织：

```json theme={null}
{
  "permissions": {
    "deny": ["Agent(web-fetch)"]
  }
}
```

要进行确认，请启动新会话，让 Claude 获取一个页面，并检查是否未出现[子代理的迹象](#web-fetch-subagent)。在 `system/init` 事件中，`tools` 会再次列出 `WebFetch`，而 `agents` 仍会列出 `web-fetch`。

如果您的组织设置了 [`allowManagedPermissionRulesOnly`](https://code.claude.com/docs/zh-CN/settings-reference#allowmanagedpermissionrulesonly)，Claude Code 会忽略您自己设置文件中的拒绝规则，因此请让管理员将其添加到托管设置中。

### 识别对您网站的 WebFetch 请求

WebFetch 会设置以 `Claude-User` 开头的 `User-Agent` 标头，以及优先选择 Markdown 而非 HTML 的 `Accept` 标头，以便支持内容协商的服务器可以直接返回 Markdown。

## WebSearch 工具行为

WebSearch 针对 Anthropic 的[网络搜索](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-search-tool)后端运行查询，并返回结果标题和 URL。它不会获取结果页面。要读取 Claude 在搜索结果中找到的页面，它会跟进使用 [WebFetch](#webfetch-tool-behavior)。

该工具每次调用最多可以发出八个后端搜索。Claude 可以使用 `allowed_domains` 限制结果范围以仅包含某些主机，或使用 `blocked_domains` 排除它们。这两个列表不能在单次调用中组合。

当搜索请求命中过载的 API 时，Claude Code 会使用退避策略重试；仍然失败的调用会返回错误结果。

WebSearch 权限规则不需要指定符。`allow` 或 `deny` 中的单独 `WebSearch` 条目是唯一的形式。

搜索后端不可配置。要使用不同的提供商进行搜索，请添加一个[MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)来公开搜索工具。

> [!NOTE]
>
> WebSearch 在 Claude API、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)、[Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-models-on-google-cloud-anthropic-managed.md) 和 Microsoft Foundry 上可用。在 Google Cloud 的 Agent Platform 上，它适用于 Opus 4、Sonnet 4、Haiku 4.5 及更高版本的模型。WebSearch 在 Amazon Bedrock 上不可用。

### 会话搜索限制

一个交互式终端会话最多可以进行 200 次 WebSearch 调用。来自主对话和[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)的搜索（例如并行研究扇出）计入同一限制。

当会话达到限制时，搜索在对话中显示为未执行任何操作的调用。Claude 会收到一个通知，告诉它继续使用已经收集的信息，在回答中说明这一点，并且如果需要更多搜索，则要求您提高限制。

要获得更多搜索次数，请提高上限、等待限制恢复，或开始新的对话：

* **提高上限**：将 [`CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION`](https://code.claude.com/docs/zh-CN/env-vars#variables) 环境变量设置为正整数，例如 `500`。上限可以提高但不能关闭。
* **等待恢复**：在 Claude Code v2.1.290 或更高版本中，交互式终端会话的限制大约每小时恢复 100 次调用。要更改该速率，请将 [`CLAUDE_CODE_WEB_SEARCH_REFILLS_PER_HOUR`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为每小时的调用次数，例如 `50`。
* **开始新的对话**：在 Claude Code 提示符处运行 [`/clear`](https://code.claude.com/docs/zh-CN/commands#all-commands) 也会重置计数。如果仍然可以生成子代理的工作（例如正在运行的工作流）在清除后继续存在，计数会改为继续累计。

在使用 `-p` 的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下以及在 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中，该限制按轮次而非按会话计算。一个轮次从您发送一条消息开始，直到 Claude 完成响应为止。当您在此之后发送下一条消息或开始新的 `claude -p` 运行时，限制会重置，即使使用 [`--continue` 或 `--resume`](https://code.claude.com/docs/zh-CN/headless#continue-conversations) 也是如此。如需更多搜索次数，请提高 [`CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION`](https://code.claude.com/docs/zh-CN/env-vars#variables)，或使用 [`CLAUDE_CODE_WEB_SEARCH_REFILLS_PER_HOUR`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置恢复速率。

## Write tool 行为

Write tool 创建一个新文件或用提供的完整内容覆盖现有文件。Write 会拒绝覆盖某些[非 UTF-8 文件](#non-utf-8-files)，例如 Shift-JIS 文本。

对于某些模型和文件，Claude 必须先在当前对话中读取现有文件，然后才能覆盖它：

* Claude Opus 4.6、Claude Haiku 4.5 和更早的模型始终需要读取，因此对未读的现有文件进行 Write 操作会失败并显示错误。
* 当读取文件不需要权限提示且 Read tool 可用时，其他模型可以覆盖未读的文件。对于位于您的[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)之外的文件，Claude 可能仍需要先读取。
* 某些文件在每个模型上都需要读取，例如 Jupyter notebooks 和 Claude 仅部分读取的文件（带有[`PARTIAL view` 通知](#large-files)）。

使用 Bash 查看文件也可能满足此要求，遵循[Edit tool 行为](#edit-tool-behavior)中描述的相同规则。

## 检查哪些工具可用

您的确切工具集取决于您的提供商、平台和设置。要检查在运行中的会话中加载了什么，请直接询问 Claude：

```text theme={null}
What tools do you have access to?
```

Claude 提供对话摘要。对于确切的 MCP 工具名称，请运行 `/mcp`。

> [!NOTE]
>
> [顾问工具](https://code.claude.com/docs/zh-CN/advisor.md)是一个 [server tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/advisor-tool)，由 API 运行，而不是 Claude Code 实现的工具。它没有您可以在权限规则或 hook 匹配器中引用的名称。

## 另请参阅

* [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)：通过连接外部服务器添加自定义工具
* [权限](https://code.claude.com/docs/zh-CN/permissions.md)：权限系统、规则语法和工具特定模式
* [子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)：为 subagents 配置工具访问
* [Hooks](https://code.claude.com/docs/zh-CN/hooks-guide.md)：在工具执行前后运行自定义命令
