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

# 将会话输出作为 Artifact 共享

> Artifacts 将 Claude Code 的工作转化为 claude.ai 上的实时交互式页面，您可以将其保持私密、与您的组织共享或发布到公开链接。

> [!NOTE]
>
> Artifacts 在 Pro、Max、Ultra、Team 和 Enterprise 套餐中可用，需要使用 [`/login`](https://code.claude.com/docs/zh-CN/setup#authenticate) 登录的会话。有关完整的要求集，请参阅 [可用性](#availability)。

[Artifact](https://claude.com/features/artifacts) 是一个实时交互式网页，Claude Code 从您的会话发布到 claude.ai 上的私密 URL。您在浏览器中打开它，随着会话的继续，它会实时更新。当您希望其他人也看到它时，可以从页面标题中共享它。

![一个标题为 Deploy failures by service 的 Artifact，页面标题右侧有一个共享按钮。该页面是一个示例数据仪表板，包含指标卡片、按服务和原因划分的失败情况、每日部署次数图表以及最近的失败记录。](https://mintcdn.com/claude-code/dPifexZooABIGKLL/images/artifacts-viewer-light.png?fit=max\&auto=format\&n=dPifexZooABIGKLL\&q=85\&s=b73618902d26390f576fd7a40cff691e)

## 何时使用 artifact

当终端文本不是 Claude 生成内容的合适媒介时，请使用 artifact：输出内容更容易查看和交互，而不是逐行阅读。Claude 从您的会话可以访问的任何内容构建页面，包括您的代码库和通过您的[连接工具](https://code.claude.com/docs/zh-CN/mcp.md)拉取的数据，因此页面可以显示需要段落才能描述的内容。例如，要求 Claude：

* 通过带注释的 diff 向审查者讲解拉取请求
* 从会话已拉取的数据呈现仪表板
* 并排展示多个设计或实现选项
* 保持在长任务运行时填充的调查时间线
* 向团队成员发送链接，而不是将输出粘贴到 Slack
* 发布状态板，[每次有人打开时通过 MCP 连接器拉取新数据](#pull-live-data-with-mcp-connectors)

有关与这些相匹配的提示，请参阅[您可以构建的内容](#what-you-can-build)，有关连接器支持的板的提示，请参阅[使用 MCP 连接器拉取实时数据](#pull-live-data-with-mcp-connectors)。

对于需要后端的内部工具，请在您自己的基础设施上部署，而不是发布 artifact。有关 artifact 页面可以加载的内容，请参阅[页面约束](#page-constraints)。

## 创建 Artifact

Claude 可能会在输出适合作为页面时自动发布 Artifact，或者你可以直接请求创建一个。要请求创建，请用简洁的语言说出该功能的名称或描述你想要的视觉输出。任何比以文本形式阅读更容易看到的内容都是很好的候选，例如带有内联注释的 diff、图表或一组选项的比较。下面的提示是两个示例；有关更多模式，请参阅[你可以构建的内容](#what-you-can-build)。

```text wrap theme={null}
Make an artifact that walks through this PR with the diff annotated inline.
```

```text wrap theme={null}
Build a dashboard artifact of last week's deploy failures by service and keep it updated as you investigate.
```

在您[共享它](#share-an-artifact)之前，Artifact 仅对您可见。

首次发布后，Claude 会打印 URL，您的浏览器会打开新页面。

* **重新打开页面**：按 `Ctrl+]` 可重新打开会话中最近的 Artifact
* **查看本会话的 Artifact**：输入框下方的 `⧉` 标签会显示 Artifact 的名称，当会话中有多个 Artifact 时则显示数量。在[全屏模式](https://code.claude.com/docs/zh-CN/fullscreen.md)中，点击它可打开 [`/artifacts`](#find-an-artifact-again) 列表
* **阻止浏览器自动打开**：在您的环境中设置 `CLAUDE_CODE_ARTIFACT_AUTO_OPEN=0`
* **Remote Control**：如果您通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 从 claude.ai、Claude Desktop 或 Claude 移动应用发送提示词，运行会话的机器上不会打开标签页。下次 Claude 根据您在终端中输入的提示词发布该 Artifact 时，浏览器会在那台机器上打开

Claude 会为 Artifact 选择标题，以及与页面内容相匹配的浏览器标签页图标，例如图表或日历。标题会显示在您在 claude.ai 上的 [Artifact 库](#find-an-artifact-again)和共享链接中。如果您想要特定的标题或标签页图标，请告诉 Claude。

如果 Claude 回复说无法发布，或者写入了本地 HTML 文件但没有提供链接，则说明您的会话未启用 Artifact。请检查[可用性](#availability)要求。如果终端显示 `Artifacts need a claude.ai login`，请参阅[该错误的条目](https://code.claude.com/docs/zh-CN/errors.md#artifacts-need-a-claude-ai-login)了解如何登录。

### Claude Code 何时会在发布前询问

根据您的权限模式，Claude 根据您输入的提示词发布的新 Artifact 可以直接通过，无需权限提示。对于云端定时任务，请参阅[运行何时会无需询问即发布 Artifact](https://code.claude.com/docs/zh-CN/routines.md#when-a-run-publishes-an-artifact-without-asking)。

在 `bypassPermissions` 模式之外，在以下这类情况下，发布需要您的批准，或在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下需要分类器的审查：

| 情况 | Claude Code 的行为 |
| :- | :- |
| 会话处于[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode) | 在每个 Artifact 首次发布前询问 |
| 该发布声明了页面的运行时功能，例如[连接器调用](#pull-live-data-with-mcp-connectors)或[文件下载](#offer-a-file-download) | 在该次发布前询问 |
| 您已公开共享该 Artifact | 每个对话中在更改它之前至少询问一次，并在每次回复其上的评论之前询问 |
| Claude 在由您会话中触发的[会话级定时任务](https://code.claude.com/docs/zh-CN/scheduled-tasks.md)（而非您输入的提示词）启动的轮次中发布 | 在每个 Artifact 首次发布前询问 |
| Claude 从一个未经您批准无法读取的文件进行发布 | 在发布前询问，或拒绝使用该文件。针对 `Artifact` 工具的允许规则不算作批准 |
| 在 [Manual](https://code.claude.com/docs/zh-CN/permission-modes.md) 或 `acceptEdits` 模式下，Claude 对某个未经您批准无法编辑的 Artifact 文件进行小幅更改，例如 Manual 模式下的项目文件 | 在发布该更改前询问。即使有允许规则涵盖 `Artifact` 工具，也会询问您，因为对该文件的编辑需要您的批准 |

要让 Claude 无需您批准即可读取[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)之外的文件，请在启动时使用 [`--add-dir`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 或在会话期间使用 `/add-dir` 将其所在文件夹添加为工作目录。

如果发布提示中包含诸如 `Also makes 1 edit to that file on disk.` 的句子，说明 Claude 正在一步完成对 Artifact 文件的更改和发布。当您批准该提示后，Claude Code 会先发布页面，然后将更改写入您的文件。

## 更新一个 artifact

要求 Claude 修改页面，或让长时间运行的任务在进行过程中重新发布。Claude 会再次发布到相同的 URL。

```text wrap theme={null}
Add a per-region breakdown below the summary chart and republish.
```

要从不同的会话更新 artifact，请给 Claude 其 URL，或使用 [`/artifacts`](#find-an-artifact-again) 附加它。

```text wrap theme={null}
Update https://claude.ai/code/artifact/5fbea6f3-... with today's numbers.
```

### 关闭一步式 Artifact 更新

一步式更新是指 Claude 在发布过程中对 Artifact 文件所做的小幅更改，而不是通过 `Edit` 或 `Write` 调用进行的更改。

要关闭一步式更新，请将 [`CLAUDE_CODE_ARTIFACT_PUBLISH_EDITS`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `0`。以下示例将该变量添加到 `~/.claude/settings.json` 中的 `env` 块：

```json theme={null}
{
  "env": {
    "CLAUDE_CODE_ARTIFACT_PUBLISH_EDITS": "0"
  }
}
```

然后退出并重新启动 Claude Code，因为正在运行的会话不会重新读取该变量。

## 再次查找一个artifact

在Claude Code中运行`/artifacts`，以列出您拥有的Artifact以及与您共享的Artifact。当前会话的Artifact排在最前面，位于**This session**下。

选择一个Artifact，然后按以下任一按键：

* **`Enter`**：如果它已附加到当前会话，则在浏览器中打开它；如果尚未附加，则将其附加到当前会话
* **`o`**：在浏览器中打开它
* **`c`**：复制其链接
* **`d`**：在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)之外，经您确认后永久删除您拥有的Artifact。其链接将对所有人失效，包括您自己

Claude Code从您的claude.ai账户读取列表，因此当Artifact的链接已从终端滚出时，`/artifacts`在新会话中以及在`/clear`之后都能使用。在浏览器中，您位于[claude.ai/code/artifacts](https://claude.ai/code/artifacts)的图库会列出您创建的Artifact。

## 分享 Artifact

新创建的 Artifact 只有您能看到。要分享它，请在浏览器中打开该 Artifact，并使用页面标题中的 **Share** 控件。

部分查看者可以看到谁发布了该 Artifact：

* **您组织中已登录的查看者**：在组织内共享的 Artifact 上，他们会在标题菜单中看到您的名字；在公开 Artifact 上，他们会在页面标题中看到您的名字
* **公开链接的其他查看者**：如果您已将该 Artifact 添加到您的 [Claude 个人资料](https://support.claude.com/en/articles/18519800)中，他们会看到您的用户名。否则，他们会看到 `Content is user-generated and unverified.`，而不是您的名字

你可以与谁分享取决于你的套餐：

* **在你的组织内**：在 Team 和 Enterprise 套餐上，向组织中的特定人员或所有人授予访问权限。查看者以组织成员身份登录claude.ai以查看该页面。
* **有权访问共享文件夹的人员**：在 Team 和 Enterprise 套餐上，将该 Artifact 移动到您拥有或担任编辑者的文件夹中。请从 [Artifacts 页面](https://claude.ai/artifacts)进行移动，如果您可以使用 claude.ai 聊天，即可使用该页面。之后，有权访问该文件夹的每个人都可以打开它，并且该文件夹的所有者和编辑者可以更改它。
* **公开**：分享一个链接，互联网上的任何人都可以打开，无需登录 claude.ai。在 Team 和 Enterprise 套餐上，公开分享处于关闭状态，直到 Owner [为组织启用它](#control-public-sharing)。

### 链接到特定视图

如果一个页面有多个视图，例如标签页或章节，您可以直接链接到其中某一个。请让Claude提供这些链接：

```text wrap theme={null}
Give me a link to each tab of the deploy failures dashboard.
```

每个链接都是该Artifact的链接末尾加上一个锚点，例如`#overview`。

### 让某人与你一起编辑

在 Team 和 Enterprise 套餐上，您可以让某人成为 Artifact 的编辑者。在其[分享对话框](#share-an-artifact)中，添加一个人并选择 **Editor** 作为其角色。

编辑者发布新版本的方式与你[从另一个会话更新artifact](#update-an-artifact)的方式相同：他们向Claude提供artifact的URL，或从[`/artifacts`](#find-an-artifact-again)附加它，Claude会拉取当前内容并用他们的更改重新发布。打开该页面的每个人都会实时看到每个更新。

如果编辑者发布时Claude持有的是该页面的旧副本，Claude Code会拒绝基于该副本的发布。随后Claude会将其更改合并到较新的版本上并再次发布。

## 阅读与你共享的 Artifact

当有人与你共享一个 Artifact 时，你可以让 Claude 阅读它：给 Claude 提供其 URL，或从 [`/artifacts`](#find-an-artifact-again) 附加它。

Claude Code 可以将页面的完整源代码保存到本地文件，Claude 可以打开该文件。

在以下情况下，除了您的权限模式或规则所要求的任何提示之外，Claude Code 还可能在 [Artifact 工具](https://code.claude.com/docs/zh-CN/tools-reference.md)读取 Artifact 之前请求您的批准：

* **没有网络访问权限的云端会话**：对于[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#access-levels)，即 **None** 级别。在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下，可以改由分类器进行批准；在 [Cowork](https://claude.com/product/cowork) 会话中，只能由您本人批准。
* **其他组织的公开 Artifact**：即使在自动模式下，该工具也会先询问您。在 Claude Code 无法询问您的情况下（例如在 `bypassPermissions` 模式下），该工具无法读取您在此对话中未批准的此类 Artifact。只有在[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)开启时，该工具才能读取这些 Artifact。
* **无法确认所有者或网络设置**：当 Claude Code 无法确认 Artifact 的创建者，或无法确认云端会话的网络设置时，它会进行询问，且您的批准仅适用于该次请求。在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下，可以改由分类器批准或阻止该读取操作，而不是询问您。
* **计划模式**：在[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)下，Claude Code 会在 Artifact 工具读取您组织中其他人创建的 Artifact 之前进行询问。

当 Claude 使用 WebFetch 读取 Artifact 时，WebFetch 自身的[提示规则](https://code.claude.com/docs/zh-CN/tools-reference.md#webfetch-tool-behavior)仍然适用。

## 收集 Artifact 上的评论

要让组织中的人员对 Artifact 发表评论，请打开[共享对话框](#share-an-artifact)并为他们分配 **Commenter** 角色。您可以让 Claude 读取他们的评论并进行回复。您需要 Claude Code v2.1.221 或更高版本。要让 Claude 读取评论，请执行以下操作之一：

* **要求 Claude 读取评论**：向 Claude 提供 Artifact 的 URL 并要求查看评论。
* **向 Claude 发送评论**：在页面上的线程中，选中 **Send to Claude** 复选框后发送评论，或在评论中提及 `@claude`。无论哪种方式，您都会激活该线程。只有可以编辑该 Artifact 的人才能向 Claude 发送评论。

Claude 只能回复或解决您激活的线程。无人激活的线程会保持打开状态，直到有人在页面上解决它们。阅读线程的人会在来自您会话的回复上看到您的名字，显示为 `Claude · via <your name>`。

如果您公开共享 Artifact，只有其公开链接访问权限的人看不到其评论，也无法添加任何评论。现有评论线程保留在 Artifact 上，您和其编辑者仍然可以读取和回复它们。

要自己要求查看评论，请向 Claude 提供 URL：

```text wrap theme={null}
Read the comments on https://claude.ai/code/artifact/5fbea6f3-... and make the changes the commenters ask for.
```

在 v2.1.326 之前，Claude 需要开启[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)才能读取或监视评论。

### 让 Claude 自动回复评论

在您的会话发布 Artifact 后，Claude Code 会监视该 Artifact 的评论。当您就该 Artifact 向 Claude 发送评论时，评论会立即到达您的会话，Claude 可以读取线程并回复，而无需您询问。

您需要 Claude Code v2.1.228 或更高版本。

您的[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)决定了当您向 Claude 发送评论时 Claude 的行为：

* **Claude 自动回复**：如果您所处的权限模式允许 Claude 在不询问您的情况下发布回复，Claude 会读取线程并回复。
* **Claude 等待您**：在计划模式之外，当发布回复[需要您的批准](#when-claude-code-asks-before-publishing)时，您会看到 `Comments are waiting on Artifact: <name>`。Claude 然后要求您批准读取线程，再次批准发布回复。如果后续评论没有出现通知，请要求 Claude 读取并回复。
* **Claude 在计划模式中暂停**：您会看到 `Comments are waiting on Artifact: <name>`，Claude 不会回复，直到您离开计划模式并要求它读取和回复。您可能不会在每条评论时都看到该通知。

当其他编辑者向 Claude 发送评论时，该评论也可能到达您计算机上的会话，Claude 可以读取该线程而无需您询问。一旦您自己在该线程中向 Claude 发送了评论，Claude 就可以在该线程中作答。

如果其他编辑者在一小时内对某个 Artifact 发送了 60 条评论或线程激活，Claude 会跳过他们在该 Artifact 上的新评论，直到该小时内的评论过期。

运行 `/tasks` 查看您的会话正在监视的 Artifact。`/tasks` 会将 Claude Code 自行启动的监视归入 **System tasks** 行下。在该行上按 `Enter` 即可列出它们。

您可以通过以下任何方式停止 Claude 自动回复：

* **在空闲且为空的输入框处按一次 Ctrl+C**：Claude 暂停回复您的会话正在监视的每个 Artifact。在您发送下一条消息后，回复会重新开始。
* **在 `/tasks` 中停止任务**：Claude 停止回复该 Artifact。重新发布 Artifact 不会再次启动回复，当您稍后恢复会话时，停止仍然适用。您可以要求 Claude 恢复对该 Artifact 的回复，但 Claude 并非总能做到。
* **在 3 秒内按两次 `Ctrl+X Ctrl+K`**：[停止每个运行的后台子代理](https://code.claude.com/docs/zh-CN/interactive-mode.md#general-controls)的组合键也会让 Claude 在会话的剩余时间内不再回复任何 Artifact。要求 Claude 恢复回复不会撤销此停止。

如果您看到 `Stopped watching Artifact: <name>` 后跟 `(idle)`、`(connection lost)` 或 `(made room for a newer watch)`，请要求 Claude 重新发布该 Artifact 以重新启动监视。由 Claude Code 自行启动的监视可能会在数小时无活动后结束。

## 使用 MCP 连接器拉取实时数据

Artifact 可以在每次有人查看它时调用 [MCP 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)，因此页面显示的是当前数据，而不是构建它的会话中的快照。来自 Artifact 的连接器调用在 Pro、Max、Ultra、Team 和 Enterprise 套餐上可用，需要 Claude Code v2.1.209 或更高版本。在早期版本上，Claude 会发布该页面，其中包含会话在构建时收集的任何数据。

要创建一个由连接器支持的页面，请在提示中命名连接器和您想要的数据：

```text wrap theme={null}
构建一个我们未关闭的 Pull Request 的 dashboard Artifact，当页面加载时通过我的 GitHub 连接器拉取实时列表。
```

请使用来自您 claude.ai 账户的连接器。您在 Claude Code 中配置的本地 MCP 服务器（例如来自 `.mcp.json` 的服务器）可以在 Claude 构建页面时提供数据，但已发布的页面无法调用它们。

页面在加载时获取数据，可以按间隔刷新或当查看者在页面上使用刷新控件时刷新。响应缓存在查看者的浏览器中，因此重新打开的页面会立即从缓存的响应呈现，然后使用新结果更新。

### 连接器调用如何为查看者工作

默认情况下，当已发布的页面调用连接器时，该调用使用查看页面的人的账户，而不是发布它的人的账户：

* **每个查看者使用他们自己的连接器**：调用通过查看账户的已连接工具进行，因此两个打开同一 dashboard 的人可能会看到不同的数据，具体取决于他们的账户可以访问什么。该页面永远看不到任何人的凭证；claude.ai 代表页面进行调用。
* **查看者首先批准访问**：claude.ai 在页面的第一个连接器调用之前向每个查看者请求权限。拒绝的查看者或未连接页面使用的连接器的查看者仍然可以看到页面，但没有其实时部分。
* **操作也使用查看者的账户**：页面可以提供控件，调用具有副作用的连接器工具，例如发布消息或更新问题。该操作通过选择控件的任何人的账户进行。

当您计划共享一个由连接器支持的页面时，请要求 Claude 在每个实时部分中包含一条后备消息，该消息命名它需要的连接器。缺少连接的查看者随后会看到要连接的内容，而不是空部分。

您可以在您的组织内或公开[共享一个由连接器支持的页面](#share-an-artifact)，如您的套餐和组织设置所允许的那样。对于在未登录 claude.ai 的情况下或从您组织外部打开公开链接的查看者，连接器调用不会运行。该查看者看到的页面没有其实时部分。

> [!WARNING]
>
> 如果您为 dashboard 启用了[实时共享](https://support.claude.com/en/articles/17454700-get-started-with-claude-data#h_9b12806a2a)，您共享的调用将通过您的账户运行。在共享之前，请检查该 dashboard 显示了哪些数据。

### 页面对查看者显示没有实时数据

当由连接器支持的页面呈现但其实时部分对您组织中的查看者保持为空时，请解决这些原因：

* **查看者未连接连接器**：他们可以在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 添加它，然后重新加载页面。
* **查看者拒绝了权限请求**：拒绝在该页面加载的其余部分持续。重新加载页面会再次显示权限请求。
* **为组织关闭了连接器调用**：Owner 控制管理设置中的 [**Enable artifact connectors** 开关](#control-connector-calls-from-artifacts)。
* **页面调用连接器不公开的工具名称**：受影响的部分对所有人（包括您）保持为空。当页面命名网关风格连接器后面的单个工具，而该连接器仅公开其自己的几个工具时，可能会发生这种情况。要求 Claude 修复页面调用的工具名称并再次发布它。

## 提供文件下载

Artifact 可以向[查看者](#share-an-artifact)提供页面生成的文件，例如表格的 CSV 导出或图表的 PNG。查看者可以通过按钮或其他控件保存文件，这些控件使用 claude.ai 为 Artifact 提供的下载功能。

claude.ai 上的 Artifact 查看器会阻止页面本身启动的任何下载，包括指向 `data:` 或 `blob:` URL 的链接。如果页面具有以这种方式构建的下载按钮，请要求 Claude 使用下载功能重新构建它们。

要提供文件，请在您的提示中要求控制和文件格式：

```text wrap theme={null}
Add a button that downloads this table as a CSV file.
```

Claude 会在发布过程中声明下载功能。

您的 Team 或 Enterprise 组织中的人员可以从您与其共享的大多数 Artifact 中保存文件，即使其角色为 **Viewer** 也是如此。如果具有该角色的人员无法保存文件，请尝试在[共享对话框](#share-an-artifact)中为其授予更高的角色，例如 **Commenter**。组织外部仅通过公开链接访问的人员无法使用您页面上的下载控件。

## 您可以构建的内容

Artifact 是一个网页，因此您可以用 HTML、CSS 和内联 JavaScript 表达的任何内容都在范围内。下面的模式最常出现。

### 逐步讲解更改

要求一个页面，在相关行旁边呈现 diff 或设计更改并带有注释，以便审阅者可以在代码旁边阅读您的推理，而不是从描述中重建它。

```text wrap theme={null}
Make an artifact that walks through this PR. Render the diff with margin annotations and color-code findings by severity.
```

### 比较替代方案

要求在一个页面上有多个变体，以便您可以相互评估它们。这适用于布局、文案、API 形状或实现计划。

```text wrap theme={null}
Make an artifact with four distinctly different layouts for the settings panel. Vary density and grouping, and lay them out as a grid with a one-line tradeoff under each.
```

### 使用交互式控件进行调整

要求滑块、切换或输入字段绑定到您正在调整的任何内容，以便您可以直接探索值，而不是描述它们。

```text wrap theme={null}
Build an artifact with sliders for the easing curve, duration, and delay so I can try values on this transition. Show the animation live as I move them.
```

### 将结果带回您的会话

Artifact 可以充当您随后交给 Claude 的决定的轻量级编辑器。要求一个导出控件，生成您可以粘贴到终端的文本，以便与页面交互的结果流回会话，而不是停留在页面上。

```text wrap theme={null}
Make a triage board artifact with each open issue as a draggable card across Now, Next, Later, and Cut columns. Add a "Copy as prompt" button that gives me the final ordering to paste back here.
```

### 跟踪进行中的工作

要求 Claude 在长任务运行时保持 artifact 最新，以便任何拥有链接的人都可以跟随，而无需阅读终端。

```text wrap theme={null}
Turn this migration plan into a checklist artifact. Check items off as you complete them and add a note for anything you skip.
```

## 改进视觉设计

Claude 在构建 Artifact 时，会先查找您项目中是否存在现有设计系统，然后再选择自己的调色板、排版和布局。设计令牌是设计系统重复使用的命名颜色、排版和间距值。

为了保持 Artifact 与产品品牌的一致性，请将设计令牌记录在 Claude 可以找到的地方，例如项目的 [CLAUDE.md](https://code.claude.com/docs/zh-CN/memory.md) 或仓库中的主题文件：

```markdown theme={null}
## Design system

- Colors: primary #1a4d8f, accent #f59e0b, surface #f8fafc
- Typography: Inter for body, JetBrains Mono for code
- Spacing: 8px scale, 6px border radius
```

Claude 将您的设计系统视为比其自己的选择更高的优先级，您的提示比两者都更高的优先级。上面的标题和格式是一个示例；任何清晰的颜色、字体和间距列表都可以。

对于排版，Claude 可以从 Google Fonts 加载字体。Claude 将任何其他字体内联为 `@font-face` 数据 URI，并为每个字体提供备用字体堆栈，因此即使字体未加载，页面仍会呈现。要使用特定字体，请在提示或设计系统中命名它。

## 从模板开始创建 Artifact

您的 claude.ai 账户上的 [Artifact 模板](https://support.claude.com/en/articles/17153992-what-are-artifacts-and-how-do-i-use-them#h_11d5a9a5fa)也可以在 Claude Code 中使用。例如，使用 [Claude Design](https://support.claude.com/en/articles/14604416-get-started-with-claude-design) 模板进行视觉设计，或使用 [Claude Docs](https://support.claude.com/en/articles/16923645-get-started-with-claude-docs) 模板创建其他人将阅读和编辑的文档。您的账户还可能包含其他模板，例如 Sheets、Whiteboards 或 Data。要查看您的会话中有哪些模板，请让 Claude 列出您可用的 Artifact 模板。

要在 Claude Code 中使用模板，您需要：

* 一个 [Artifact 可用](#availability)的会话
* 在 Team 和 Enterprise 套餐上，您的组织已启用该模板。如果未启用，请让 Owner 在 claude.ai 的 [**Organization settings > Artifacts**](https://claude.ai/admin-settings/artifacts) 下[启用该模板](https://support.claude.com/en/articles/16994751-artifacts-admin-guide-for-team-and-enterprise-plans#h_6e06d8f1a8)。
* 在使用自定义角色的 Enterprise 套餐上，一个[包含该模板](https://support.claude.com/en/articles/16994751-artifacts-admin-guide-for-team-and-enterprise-plans#h_d830917488)的角色
* 对于 Docs 和 Sheets 模板，需要 [Claude Docs 连接器](#write-a-document-with-claude-docs)，Claude 使用它来编写这两者的内容。如果您[关闭了该连接器](https://code.claude.com/docs/zh-CN/mcp.md#disable-claude-ai-connectors)，请先重新启用它。
* 如果您通过 [`/design` 命令](#draft-a-design-canvas)启动 Design 模板，需要 Claude Code v2.1.265 或更高版本

要从模板开始，请说出模板名称或描述您想要的内容，例如"将此计划作为文档写给团队"或"制作一个共享任务电子表格"。Claude 选择匹配的模板，从您的请求和会话已有的内容填充它，并给您链接。如果您想要获取文件，请说明格式，例如 `.csv`。

要自行编辑 Artifact，请打开链接，该链接会转到 claude.ai 上该模板的编辑器。您也可以继续在会话中让 Claude 进行更改。有关导出格式，请参阅[查看和导出](https://support.claude.com/en/articles/17153992-what-are-artifacts-and-how-do-i-use-them#h_1403132eb8)。

### 草拟设计画布

要模拟 UI、屏幕流、登陆页面或海报，而不是构建页面，请运行 `/design` 并提供简要说明。Claude 将设计作为一个画布上的画板草拟，并将画布发布为一个 Claude Design Artifact。简要说明写明您想要绘制的内容：

```text wrap theme={null}
/design a settings screen for a mobile banking app
```

在桌面浏览器中打开已发布的 Artifact 以查看画板。在画板上选择一个元素并更改它，您的编辑会自动保存。您可以将每个画板导出为 PNG 或 PDF。

### 使用 Claude Docs 编写文档

Claude Docs 作为 claude.ai [连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)而不是命令到达 Claude Code。连接后，`/mcp` 将其列为 `claude.ai Claude Docs`。针对供其他人使用的文档的请求随后转到 Claude Docs 而不是 Artifact 页面：规范、提案或您在会话中完成的计划的书面总结。Claude 在文档草拟完成后给您文档的链接。

属于代码库的文档（例如 README）保持为文件。要为 Claude 否则会放在 Claude Docs 中的内容获取文件，请命名格式，例如 `.docx` 或仓库中的 Markdown 文件。要仅关闭 `claude.ai Claude Docs` 连接器，请参阅[禁用 claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#disable-claude-ai-connectors)。如果您使用 Sheets 模板，请保持该连接器启用，因为 Sheets 模板也需要它。

## 从您的仓库同步设计系统

[`/design-sync`](https://code.claude.com/docs/zh-CN/commands#all-commands) 会将 React 设计系统仓库中的组件作为 [Design System Artifact](https://support.claude.com/en/articles/14604397) 发布到 claude.ai，使您的设计使用真实的组件。

在该仓库中，于 Claude Code 输入框运行 `/design-sync`，可以选择附带一个提示，例如设计系统的名称：

```text wrap theme={null}
/design-sync Acme DS
```

如果该仓库之前没有同步过，Claude 会请您确认名称，创建一个新的 Artifact，并给出其链接。首次同步会验证每个组件，在大型仓库上可能需要几个小时。在您[共享它](#share-an-artifact)之前，新的 Artifact 仅对您可见。要持续同步到同一个 Artifact，请执行以下操作：

* **在代码中更改设计系统**：同步后 Artifact 的页面为只读，因此请编辑代码并再次运行 `/design-sync`。
* **提交 `.design-sync/artifact.json`**：Claude 会在此文件中记录 Artifact 的链接，这样您和您的团队成员在之后的同步中会更新同一个 Artifact。
* **允许团队成员同步**：在 Team 和 Enterprise 套餐中，将他们设为该 Artifact 的[编辑者](#let-someone-edit-with-you)，以便他们的同步可以发布到该 Artifact。

### 同步到从独立版 Claude Design 迁移而来的设计系统

如果您的仓库曾同步到位于 claude.ai/design 的独立版 Claude Design（该站点已关闭），请找到您的设计系统所迁移到的 Artifact，并将其链接提供给 `/design-sync`。

**1. 找到 Artifact 的链接**

在 claude.ai 上打开 [**Design systems** 设置](https://claude.ai/settings/design-systems)，选择该设计系统，然后复制 Artifact 的链接。如果该设计系统不存在或带有 **Standalone** 标签，下一步取决于其所有者是谁：

* **您是所有者**：查看[是否可以迁移以及如何迁移](https://support.claude.com/en/articles/17440474-move-from-standalone-claude-design-to-claude)，然后重复此步骤。
* **所有者是其他人**：向对方索要链接。如果该设计系统尚未迁移，请将[迁移指南](https://support.claude.com/en/articles/17440474-move-from-standalone-claude-design-to-claude)发送给对方。

**2. 获取 Artifact 的编辑权限**

如果 Artifact 的所有者是其他人，请让对方将您设为[编辑者](#let-someone-edit-with-you)。

**3. 开始同步**

运行 `/design-sync`。

**4. 向 Claude 提供 Artifact 的链接**

当 Claude 询问要同步到何处时，请回复 Artifact 的链接。如果同步在未询问的情况下停止，请检查 [`/design-sync` 的要求](#design-sync-requirements)。

**5. 检查文件并确认**

本次同步对 Artifact 所做的更改无法撤销。当 Claude 显示 Artifact 的链接以及要替换或删除的文件时，请判断您是否需要这些文件的当前版本：

* **您不需要它们**：确认。
* **您需要它们或不确定**：拒绝，打开 Artifact 的链接，并在标题菜单中选择 **Duplicate** 以保留备份。如果 **Duplicate** 不可用，请让所有者复制该 Artifact。然后再次运行 `/design-sync` 并确认。

如果要改为同步到新的 Artifact，请在 Claude 询问要同步到何处时，要求创建一个新的 Design System Artifact。如果旧的设计系统已经迁移或之后迁移，您将为同一个设计系统拥有两个 Artifact。

### 检查 `/design-sync` 未发布 Artifact 的原因

如果 `/design-sync` 提示无法发布、仅提供本地构建选项，或最终提示无法访问独立版项目，请修复下表中您缺少的任何要求。然后启动一个新会话并再次运行 `/design-sync`。

| 检查项 | 您需要满足的条件 |
| :- | :- |
| 版本 | Claude Code v2.1.334 或更高版本，或 v2.1.329 或更高版本且已开启[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching) |
| 遥测或功能标志已关闭 | 在 v2.1.334 或更高版本上，您可以保留 `DISABLE_TELEMETRY`、`DO_NOT_TRACK` 或 `CLAUDE_CODE_DISABLE_FEATURE_FLAGS` 的设置，因此如果您的版本较早，请进行更新。若要在设置了其中任一项的情况下发布，还需将 `ANTHROPIC_BASE_URL` 保持未设置或指向 `api.anthropic.com`。 |
| 会话 | 一个本地会话，且您的套餐和登录方式下[可以使用 Artifact](#availability)。[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)和 [`claude remote-control`](https://code.claude.com/docs/zh-CN/remote-control) 会话无法同步到 Artifact。 |
| Team 或 Enterprise 上的首个 Artifact | 已在 [**Organization settings > Artifacts**](https://claude.ai/admin-settings/artifacts) 下启用 **Design systems**；如果您的组织使用自定义角色，还需具备 [**Design systems** 能力](https://support.claude.com/en/articles/16994751-artifacts-admin-guide-for-team-and-enterprise-plans#h_d830917488)。该设置在 Enterprise 套餐中默认关闭。以上任一项均可请 Owner 处理。 |
| 已有 Artifact | 您是该 Artifact 的所有者或[编辑者](#let-someone-edit-with-you)，且该 Artifact 没有[公开链接](#share-an-artifact)。所有者可以将您设为编辑者或移除公开链接。 |
| 大小 | 最多 4,080 个已发布文件，总大小不超过 256 MiB。每个组件最多按两个文件计算，另加[从独立版迁移](#move-a-design-system-from-standalone-claude-design)后首次同步时迁移过来的文件。为满足限制，请告诉 Claude 要排除哪些组件，并提交 `.design-sync/config.json` 的更改。在 v2.1.334 之前，同步可能在约 1,000 个文件时停止，因此请更新 Claude Code。 |

## 页面约束

每个 Artifact 都在严格的内容安全策略 (CSP) 下提供服务，该策略限制了页面可以执行的操作。

| 约束 | 效果 |
| :- | :- |
| 外部字体和脚本 | 页面可以从 Google Fonts 加载字体。它可以从[六个公共 CDN 主机](https://code.claude.com/docs/zh-CN/network-config.md#third-party-hosts-for-artifact-fonts-and-libraries)加载脚本：cdnjs、Tailwind、jQuery、unpkg、Plotly，以及 jsDelivr 上的选定路径，例如 `/npm/`。 |
| 其他外部请求 | CSP 阻止页面从其他主机加载脚本。来自您服务器的图像，或对您 API 的 `fetch`、XHR 或 WebSocket 调用都会失败。[连接器调用](#pull-live-data-with-mcp-connectors)通过 claude.ai 进行，它自己进行网络调用。 |
| 下载 | 为了让用户保存页面生成的文件，Claude 会声明下载功能。请参阅[提供文件下载](#offer-a-file-download)。 |
| 源文件类型 | Claude 从以 UTF-8 保存的 HTML 文件发布页面。无法解码或包含替换字符 `U+FFFD` 的文件会被[拒绝](https://code.claude.com/docs/zh-CN/errors.md#the-source-file-is-not-valid-utf-8-text)。 |
| 源文件位置 | 路径指向网络主机的文件会被拒绝，且不会被读取。有关哪些路径会被拒绝以及 Windows 上映射驱动器的例外情况，请参阅 [Not published: that file is on a network share](https://code.claude.com/docs/zh-CN/errors.md#not-published-that-file-is-on-a-network-share)。 |
| 呈现大小 | 呈现的页面必须为 23 MiB 或更小。超过 16 MiB 的页面需要 Claude Code v2.1.348 或更高版本。大型嵌入图像通常是发布因大小而失败的原因。 |

生成 Artifact 使用输出 token，就像任何其他响应一样，样式化页面比相同内容作为终端文本更耗费 token。内联 CSS、用于交互控制的 JavaScript，尤其是嵌入为数据 URI 的图像是主要贡献者。要减少 Artifact 的 token 成本：

* 对于图表，优先使用 SVG 或 HTML 和 CSS，而不是嵌入的光栅图像
* 省略您不需要的交互性
* 让页面汇总大型数据集，而不是完整地内联它们

## 可用性

Artifacts 需要以下所有条件。当不满足其中一个时，Claude 写入本地 HTML 文件或说它无法发布。

| 要求 | 可用时间 |
| :- | :- |
| 套餐 | Pro、Max、Ultra、Team 或 Enterprise。在 Pro、Max 和 Ultra 套餐上，Artifact 仅对您私有，直到您共享它们，不适用任何管理员管理。在 Team 和 Enterprise 套餐上，Artifact 默认启用，Owner 可以在 claude.ai 管理设置中 [为组织关闭它们](#manage-artifacts-for-your-organization)。 |
| 身份验证 | 会话由 claude.ai 账户支持：在 CLI 或桌面应用中使用 `/login` 登录。Claude Tag 会话无需登录步骤。使用 API 密钥、[网关令牌](https://code.claude.com/docs/zh-CN/llm-gateway) 或云提供商凭据的会话无法发布。 |
| 模型提供商 | Anthropic API。在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 或 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 上不可用。 |
| 组织策略 | 客户管理的加密密钥 (CMEK)、HIPAA 和 [零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md) 未为组织启用。 |
| 使用入口 | Claude Code CLI、[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)、Claude 桌面应用版本 1.13576.0 或更高版本，或[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。当 Claude Tag 和 artifacts 都为组织启用时，[Claude Tag](https://claude.com/docs/claude-tag/overview) 会话也可以发布 artifacts。由 [`claude remote-control`](https://code.claude.com/docs/zh-CN/remote-control) 提供服务的会话，在会话由您自己启动时可以发布 artifacts。需要 Claude Code v2.1.281 或更高版本。 |

在以下情况下，artifacts 默认关闭：

* 在 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md)、GitHub Action 和 MCP 服务器上下文中
* 当您从自己的终端或脚本中使用 [`-p` 标志](https://code.claude.com/docs/zh-CN/headless) 运行 Claude Code 时
* 当设置了 [`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`](https://code.claude.com/docs/zh-CN/env-vars) 变量时

您的组织是否允许 artifacts 来自您的组织策略，Claude Code 从 `api.anthropic.com` 加载。当 Claude Code 无法加载策略时，artifacts 不可用。当您请求一个时，Claude 会说明原因。

如果涉及代理、VPN 或网络过滤器，请要求其运维方允许 `api.anthropic.com` 通过。Claude Code 会在后台继续重试，一旦策略加载并允许，artifacts 就会变得可用。

## 禁用 artifacts

要为您自己的会话关闭 artifacts，无论您的组织设置如何，请使用以下任何一种方法：

| 位置 | 操作 |
| :- | :- |
| [`/config`](https://code.claude.com/docs/zh-CN/commands#all-commands) | 关闭 **Artifacts** 行，这会将 [`"enableArtifact": false`](https://code.claude.com/docs/zh-CN/settings-reference#enableartifact) 写入您的用户设置 |
| [Settings 文件](https://code.claude.com/docs/zh-CN/settings.md) | 设置 `"enableArtifact": false`。已弃用的 `"disableArtifact": true` 也会关闭 artifacts |
| [环境变量](https://code.claude.com/docs/zh-CN/env-vars.md) | 设置 `CLAUDE_CODE_DISABLE_ARTIFACT=1` |
| [权限规则](https://code.claude.com/docs/zh-CN/permissions.md) | 将 `Artifact` 添加到 `permissions.deny` |

一旦您在 [`--settings`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 文件中或使用 `CLAUDE_CODE_DISABLE_ARTIFACT` 关闭 artifacts，或您的管理员在[托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中关闭它们，任何设置文件都无法将其重新打开。

您也可以在项目的 [`.claude/settings.json` 或 `.claude/settings.local.json`](https://code.claude.com/docs/zh-CN/settings#where-claude-code-looks-for-each-file) 中设置 `"enableArtifact": false`，为加载该文件的会话关闭 artifacts。这两个文件中任一文件里的 `"enableArtifact": true` 都不会将其重新打开。在项目和本地设置中支持此键需要 Claude Code v2.1.242 或更高版本。

如果您添加了没有 `domain:` 部分的 `WebFetch` deny 或 ask 规则，它不会关闭 artifacts 或阻止 artifact 读取。[`deny` 或 `ask` 中的 `WebFetch(domain:claude.ai)` 规则确实适用于 artifact 读取](https://code.claude.com/docs/zh-CN/permissions#allow-or-deny-every-fetch)。

## 管理组织的 Artifact

Team 和 Enterprise 套餐的 Owner 可以在 [claude.ai 管理设置](https://claude.ai/admin-settings/artifacts)中管理 Artifact。Artifact 内容存储在 Anthropic 运营的基础设施上，仅对发布该 Artifact 的组织中经过身份验证的成员以及这些成员与之共享的人员可见，除非该 Artifact 已被[公开共享](#control-public-sharing)。

### 启用或禁用 Artifact

要为整个组织启用或禁用 Artifact，请前往 [**Organization settings > Artifacts**](https://claude.ai/admin-settings/artifacts)，然后使用 **Artifacts** 开关。在具有基于角色的访问控制的 Enterprise 套餐中，您还可以将 Artifact 限定到特定角色：前往 [**Organization settings > Roles**](https://claude.ai/admin-settings/roles)，编辑某个角色，然后设置 **Artifacts** 权限。

### 控制来自 Artifact 的连接器调用

[来自 Artifact 的连接器调用](#pull-live-data-with-mcp-connectors)有其独立的开关，与用于启用或关闭 Artifact 的 **Artifacts** 开关相互独立。请前往 [**Organization settings > Capabilities**](https://claude.ai/admin-settings/capabilities)，然后使用 **Enable artifact connectors** 开关。该开关同样控制在 claude.ai 对话中创建的 Artifact 所发起的连接器调用。

### 控制公开共享

在 Team 和 Enterprise 套餐中，公开共享默认处于关闭状态。要允许成员将 Artifact 发布到任何人无需登录即可查看的公开链接，请前往 [**Organization settings > Artifacts**](https://claude.ai/admin-settings/artifacts)，然后打开 **Artifacts** 开关下方的 **External sharing**。重新关闭该选项会阻止通过现有公开链接进行访问，但不会更改各个 Artifact 的受众；如果您重新启用该选项，访问将恢复。

### 在 Enterprise 套餐中设置保留策略

要设置 Artifact 在被自动删除之前的保留时长，请前往 [**Organization settings > Data and privacy**](https://claude.ai/admin-settings/data-privacy-controls)。您可以分别为仍仅对作者私有的 Artifact 和已被共享的 Artifact 设置不同的保留期限。

### 使用 Compliance API 审计 Artifact 活动

在 Enterprise 套餐中，查询 Compliance API 的 [Activity Feed](https://platform.claude.com/docs/en/manage-claude/compliance-activity-feed)，即可查看谁发布、共享或删除了 Artifact。要查找可用于筛选的活动类型，请在 [Activity Feed 参考](https://platform.claude.com/docs/en/api/compliance/activities/list)中展开 `activity_types`，并查找名称中包含 `artifact` 的类型。

### 将查看器域名加入允许列表

claude.ai 上的查看器会从沙盒化的 `*.claudeusercontent.com` 源加载每个 Artifact。如果您的组织限制出站网络访问，请将该域名与 `claude.ai` 一起添加到允许列表中。有关完整列表，请参阅[网络访问要求](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements)。

Artifact 还可以从[第三方主机](https://code.claude.com/docs/zh-CN/network-config.md#third-party-hosts-for-artifact-fonts-and-libraries)加载字体和 JavaScript 库。

### 使用 Compliance API 列出和删除 Artifact

[Compliance API](https://docs.claude.com/en/api/compliance) 提供了用于列出组织的 Artifact、检索特定版本的内容以及删除 Artifact 的端点：

| 方法 | 端点 |
| :- | :- |
| `GET` | `/v1/compliance/apps/code/artifacts` |
| `GET` | `/v1/compliance/apps/code/artifacts/{artifact_id}/versions/{version_id}` |
| `DELETE` | `/v1/compliance/apps/code/artifacts/{artifact_id}` |

有关请求和响应的 schema，请参阅 [Compliance API 参考](https://platform.claude.com/docs/en/api/compliance/apps/code/artifacts)。

## 相关资源

* 浏览与 artifacts 配对的 [提示模式和工作流](https://code.claude.com/docs/zh-CN/prompt-library.md)
* 将您重复使用的 artifact 提示转换为 [skill](https://code.claude.com/docs/zh-CN/skills.md)，以便您可以将其作为命令调用
* [连接 MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)，以便 Claude 可以在构建页面时将数据拉入 artifact
