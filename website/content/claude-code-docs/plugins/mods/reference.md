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

# Mods 参考

> 查找列出每个 mod 事件、方法和 prop 的类型声明，并查阅文件布局、各应用分别渲染哪些内容以及限制。

[GitHub 上的类型声明](https://github.com/anthropics/claude-code/blob/main/mods/types/claude-code.d.ts)记录了 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 可以使用的事件、mods API 方法和 prop。您可以从[如何搜索这些声明](#look-up)开始，或者直接前往 mod 的[文件](#files)、[按应用划分的渲染位置](#render-sites)或[限制](#limits)。

## 查找事件、方法或 prop

要查找某个名称，请打开 [GitHub 上的类型声明](https://github.com/anthropics/claude-code/blob/main/mods/types/claude-code.d.ts)，并按以下形式之一搜索该名称：

* **事件**：带引号的事件名称，例如 `'tool.call'`。该条目会指出包含该事件字段的类型，因此接下来请搜索该类型。
* **hook 的 `next` 参数**：`type Next<`
* **mods API 方法**：其命名空间、一个冒号和一个花括号，例如 `$.fs.write` 对应 `fs: {`。该命名空间的方法紧随其后。
* **[渲染位置](#render-sites)的 prop**：渲染位置的名称加一个冒号，例如 `AbovePrompt:`
* **元素的 prop**：元素名称加 `Props`，例如 `ButtonProps`

条目上方的注释说明了该事件、方法或 prop 的作用。如果浏览器的搜索功能在 GitHub 上找不到某个名称，请搜索[原始文件](https://raw.githubusercontent.com/anthropics/claude-code/main/mods/types/claude-code.d.ts)。

GitHub 上的副本所描述的 Claude Code 版本可能比您运行的版本更新或更旧。要获取与您的版本对应的声明，请搜索 [Claude Code 写入](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#get-the-types-for-your-build)您的 mod 目录中的副本。

## 文件

mod 是一个包含以下文件的插件目录：

| 文件 | 必需 | 内容 |
| :- | :- | :- |
| `.claude-plugin/plugin.json` | 是 | 插件[清单](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md)。mod 不会添加任何必需字段。 |
| `hooks/hooks.json` | 是 | `modules`：一个数组，包含一个指向 hook 模块的路径（相对于此文件），如 `"modules": ["./register.js"]`。也可以在 `hooks` 下包含[设置 hook](https://code.claude.com/docs/zh-CN/hooks.md)。 |
| hook 模块，例如 [`hooks/register.js`](https://code.claude.com/docs/zh-CN/plugins/mods/create#write-a-mod-yourself) | 是 | mod 的入口点。导出 `register(on, options)`。文件名以 `.js`、`.mjs`、`.cjs`、`.jsx`、`.ts`、`.mts`、`.cts` 或 `.tsx` 结尾。是一个 ES 模块。 |
| [`types/index.d.ts`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#declare-the-values)，除非清单中的 `types` 指定了其他路径 | 当 mod 使用 `$.state` 或向 mods API 添加命名空间时 | 声明 `PluginState` 值以及 mod 添加的任何命名空间。要在清单中省略 `types`，需要 v2.1.299 或更高版本。 |
| 名称以 `.test.ts` 或 `.test.tsx` 结尾的文件 | 否 | [`claude plugin test`](https://code.claude.com/docs/zh-CN/plugins/mods/test#write-a-test) 运行的测试 |

`register` 接收 `on` 和 `options`。`options` 包含清单所声明的 [`userConfig`](https://code.claude.com/docs/zh-CN/plugins/components#user-configuration) 字段的值，并已填入默认值。

## 遥测

`telemetry.log` 在即将记录一条遥测记录时触发。在您的 mod 中，为遥测 hook 指定过滤器 `{ to: 'collector' }`，例如 `on('telemetry.log', { to: 'collector' }, hook)`。如果没有该过滤器，该 mod 将无法通过 `claude plugin validate`。

> [!NOTE]
>
> 若要在加载[内置守卫](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md#know-what-happens-by-default)的会话中（例如使用 Team 或 Enterprise 登录时）运行您的 hook，请让组织的管理员[将您的 mod 作为其自己的 mod 安装](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md#install-your-organizations-mods)。如果改由您或其他用户安装，则在 Claude Code v2.1.328 或更高版本上，该 hook [不会在这些会话中运行](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md#hooks-the-guard-passes-over)。

## 使用 `breakPromptCache` 发送已更改的系统提示词部分或工具描述

要在正在运行的对话中更改某个部分或工具描述，请调用 `$.ui.invalidate('prompt.section')` 或 `$.ui.invalidate('tool.describe')`，使您的 hook 再次运行，并从中返回 `{ text, breakPromptCache: true }` 或 `{ description, breakPromptCache: true }`。如果没有该字段，对于某个部分或预先加载的工具，Claude 会继续读取[随对话保存](https://code.claude.com/docs/zh-CN/cli-reference.md#system-prompt-flags-in-resumed-conversations)的文本，直到开始新对话或进行[压缩](https://code.claude.com/docs/zh-CN/prompt-caching.md#compacting-the-conversation)。

更改后的文本会在下一轮次传达给 Claude，并且[提示缓存](https://code.claude.com/docs/zh-CN/prompt-caching.md)会重新开始，因此该轮次会更慢且成本更高。该字段需要 Claude Code v2.1.321 或更高版本。从 v2.1.299 到 v2.1.321 之前，正在运行的对话会在下一轮次获得更改后的文本。

## 发送变更后的工具列表

要更改主对话的工具列表，请调用 `$.ui.invalidate('tool.offer')`，并从您的 `tool.offer` hook 返回 `{ isOffered, breakPromptCache: true }`。随后[提示缓存](https://code.claude.com/docs/zh-CN/prompt-caching.md)会重新开始。需要 Claude Code v2.1.331 或更高版本。

## 子代理启动

`agent.spawn` 事件会在 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 队友启动之前以及大多数子代理启动之前触发。要为正在启动的 Agent 选择模型，请调用 `next({ ...e, model })`。[fork](https://code.claude.com/docs/zh-CN/sub-agents.md#fork-the-current-conversation) 会保留其父级的模型。

### 恢复的子代理运行

当已完成或已停止的子代理即将再次运行时，例如 Claude 使用 [`SendMessage`](https://code.claude.com/docs/zh-CN/sub-agents#resume-subagents) 工具向其发送消息时，您的 `agent.spawn` hook 也会运行。在该事件中，`e.resume` 为 `{ agentId }`。如果您的 hook 会统计子代理数量，请跳过设置了 `e.resume` 的事件，以免恢复的子代理被重复计数。

返回 `{ deny: reason }` 可拒绝恢复的运行。该运行不会开始，子代理保持原样。当运行是由 `SendMessage` 调用请求的时，Claude 读取到的该调用结果为 `a plugin declined the resume:` 后跟您给出的原因。如果您为恢复的运行向 `next` 传递更改后的事件，例如不同的 `model`，Claude Code 会忽略该更改。

> [!NOTE]
>
> 恢复运行的事件需要 Claude Code v2.1.299 或更高版本。在 v2.1.299 之前，子代理恢复时您的 `agent.spawn` hook 不会运行。在这些版本上，要拒绝恢复子代理的 `SendMessage` 调用，请在 [`tool.call`](https://code.claude.com/docs/zh-CN/plugins/mods/events#guard-or-change-a-tool-call) hook 中匹配该工具。

## Mods API 调用

大多数 [mods API 方法](#mods-api-methods)也是事件，以其命名空间和方法命名，如 `fs.read`、`model.complete` 或 `ui.open`。对于[您的构建版本对应的类型](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#get-the-types-for-your-build)中 `OpEventOf` 类型所列出的事件，您的 hook 可以返回 `next(e)`、`{ deny: reason }` 或 `{ value }`。

其中一些事件也会针对 Claude Code 自身的操作触发，此时 `next.origin.plugin` 为 `engine`，`next.origin.tier` 为 `core`。内置 mod 自身的调用也会触发这些事件，因此在拒绝某个事件之前，请先检查 `next.origin`。

### Claude Code 自身 `http.fetch` 请求中的字段

在 `http.fetch` hook 中，值为 `{ plugin: 'engine', tier: 'core' }` 的 [`next.origin`](#the-hook-function) 标记的是 Claude Code 自身的请求（例如模型请求），而不是 mod 的 `$.http.fetch` 调用。在加载了[内置守卫](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md#know-what-happens-by-default)的情况下，您的 hook 不会收到这些事件，除非您的 mod [被视为您组织的 mod](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md#install-your-organizations-mods)。

在这些事件中，`e.init` 以及 `next(e)` 解析得到的 `value` 可以包含以下字段等：

| 字段 | 含义 |
| :- | :- |
| `e.init.compress` | 当 Claude Code 在您的 hook 之后压缩请求体时设置。`e.init.body` 包含未压缩的请求体。要以未压缩形式发送请求体，请调用 `next({ ...e, init: { ...e.init, compress: undefined } })`。 |
| `value.isStreaming` | 设为 `true`，因为 Claude Code 会自行读取响应体，所以 `value.text` 为空。请改为读取 `value.status` 和 `value.headers`。要使用您自己的 `text` 应答，请返回不带 `isStreaming` 的 `value`。 |

这些事件和字段需要 Claude Code v2.1.321 或更高版本。

## 使用 `next.to` 跳过其他 mod 的 hook

要调用 `next.to`，您的 mod 必须在 `prepend` 或 `append` 层级中运行。要了解谁可以将其放在那里，请查看 [`prependPlugins`](https://code.claude.com/docs/zh-CN/settings-reference#prependplugins) 或 [`appendPlugins`](https://code.claude.com/docs/zh-CN/settings-reference#appendplugins) 的作用域。[`type Next<`](#look-up) 下的 `to` 条目列出了每个层级可以跳转到的层级。

## 您添加的命名空间

当另一个 mod 的 hook 调用您在 [`engine.create`](#look-up) 中添加的命名空间上的方法时，您的方法中的 `$` 调用会在该 hook 的上下文中运行，直到该事件上的每个 hook 都返回为止。例如，相对路径会基于该 hook 的工作目录进行解析；当轮次正在等待该 hook 时，`$.prompt.submit` 会拒绝。此后您的方法发起的调用会在您的 mod 自身的上下文中运行。

## 文件写入

`$.fs.write` 不是原子操作：它会原地替换文件的内容，因此其他进程可能会读取到写入了一部分的文件。请将多个会话都会更改的数据保存在 `$.store` 中。

## 渲染位置

渲染位置是 Claude Code 界面中的一个扩展点。每一行是 `ui.render` hook 中 `e.component` 的一个取值，并列出渲染该位置的应用。要了解某个位置的 `e.props`，请[搜索类型声明](#look-up)。有关 VS Code 扩展的版本要求和差异，请参阅[在 VS Code 扩展中绘制](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md#draw-in-the-vs-code-extension)。

| 位置 | 渲染于 |
| :- | :- |
| [`Pane`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#pick-where-to-draw) | 终端、Desktop、VS Code |
| [`AbovePrompt`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#pick-where-to-draw) | 终端、Desktop、VS Code |
| `AbovePromptList`，即 `AbovePrompt` 行的堆叠 | 终端、Desktop、VS Code。需要 Claude Code v2.1.323 或更高版本。 |
| `BesidePrompt`，输入框右侧的一个单元格 | 处于[全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md)模式的终端、Desktop。需要 Claude Code v2.1.331 或更高版本。 |
| `Underlay`，仅在界面空白处可见的图层 | 处于全屏渲染模式的终端。需要 Claude Code v2.1.331 或更高版本。 |
| `BesidePromptList` 和 `UnderlayList`，即 `BesidePrompt` 单元格和 `Underlay` 图层的顺序 | 与其所排序的位置相同的应用。需要 Claude Code v2.1.331 或更高版本。 |
| [`Placed`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#place-a-row-in-the-transcript) | 终端 |
| [`Backdrop`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#put-a-backdrop-behind-the-conversation) | Desktop |
| `UserMessage` | 终端、Desktop、VS Code |
| `AssistantMessage` | 终端、Desktop、VS Code |
| `ToolUse`、`ToolResult`、`ToolGroup` | 终端、Desktop、VS Code |
| `CommandOutput` | 终端、Desktop、VS Code。VS Code 需要该扩展的 v2.1.333 或更高版本。 |
| [`AskUserQuestion`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#change-what-claude-code-already-draws) | 终端、Desktop、VS Code |
| `ToolProgress` | 终端 |
| [`Spinner`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#change-what-claude-code-already-draws) | 终端、Desktop、VS Code |
| `TurnDuration` | 终端 |
| `InfoNotice` | 终端 |
| `SessionMode` | 终端、Desktop |
| `PromptHint` | 终端、Desktop |
| `AgentRow` | 终端以及 VS Code 的 [Focus 视图](https://code.claude.com/docs/zh-CN/vs-code.md#extension-settings)。需要 Claude Code 或该扩展的 v2.1.326 或更高版本。 |

`e.viewport` 包含 `columns`、`rows` 和 `isFullscreen`。在终端和 Desktop 应用中，在应用测量其窗口之前，它不存在。在这些应用中，其 `rows` 是整个窗口的高度。

要使树适配其所在位置，请在 hook 中读取以下 prop：

* **`Pane` 或横栏的宽度**：按 `e.props.bodyColumns` 绘制
* **会话记录旁的 `Pane` 的高度**：当 `e.props.placement` 为 `'dock'` 时，`e.props.scroll.bodyRows` 是该窗格可供您的树使用的行数
* **输入框上方的 `Pane` 的高度**：当 `e.props.placement` 为 `'inline'` 时，窗格会随您的树增高，直到达到上限，而 `bodyRows` 就是该上限。如需请求不同的上限，请参阅 [`$.ui.open` 的 `rows` 字段](https://code.claude.com/docs/zh-CN/plugins/mods/interface#open-a-pane-at-the-right-time)。

比窗格更高的树会整体滚动。

## 元素

元素是 `ui.render` hook 所返回的树的构建块。有关主要元素以及绘制它们的应用，请参阅[从元素构建树](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md#build-a-tree-from-elements)。有关元素的 prop，请[搜索类型声明](#look-up)。

### Desktop 应用和 VS Code 中带有子元素的按钮

对于带有 `children` prop 的 `Button`，Desktop 应用和 VS Code 扩展绘制的文本不同：

* **Desktop 应用**：子元素
* **VS Code 扩展**：按钮的 `label` prop，用于代替子元素

在这两个应用中，屏幕阅读器都会通过按钮的 `label` prop 来播报该按钮，因此请将 `label` 设置为适合作为按钮名称的文本。如果您未设置它，`label` 默认为子元素内的文本。子元素不是单个字符串的 `Button` 需要 Claude Code v2.1.295 或更高版本。

### VS Code 扩展忽略的 prop

VS Code 扩展会忽略某些元素 prop，并像您省略了这些 prop 一样绘制该元素：

* **`Box`**：`position` 及其 `top`、`left`、`right` 和 `bottom`，`alignSelf`、`borderDimColor` 和 `hover`
* **`Text`**：`size`、`mono`、`tabular` 和 `hover`
* **`Button`**：`hotkey`、`plain`、`autoFocus`、`action` 和 `hover`，因此用户在其中通过点击来按下按钮，或在按钮获得焦点后按 Enter。该扩展也会忽略 `variant` 和 `role`。
* **`Code`**：`language`、`path`、`startLine`、`format` 和 `wrap`，因此代码绘制时不带颜色或行号，而 `format: 'diff'` 代码块会显示 diff 的原始文本
* **`Input` 和 `Select`**：`autoFocus`，以及 `Input` 上的 `rows`
* **`Svg`**：`isInteractive`

终端也会忽略 `Text` 上的 `size`、`mono` 和 `tabular`。

### `Box` 边框样式

要在 `Box` 周围绘制边框，请将其 `borderStyle` 设置为以下名称之一，例如 `borderStyle: 'round'`。每一行说明终端针对该名称绘制的内容，并展示边框的上边缘。

| `borderStyle` | 终端绘制的内容 | 上边缘 |
| :- | :- | :- |
| `'single'` | 直角细线 | `┌──┐` |
| `'double'` | 双线 | `╔══╗` |
| `'round'` | 圆角细线 | `╭──╮` |
| `'bold'` | 粗线 | `┏━━┓` |
| `'singleDouble'` | 上下为细线，左右两侧为双线 | `╓──╖` |
| `'doubleSingle'` | 上下为双线，左右两侧为细线 | `╒══╕` |
| `'classic'` | ASCII 字符 `+`、`-` 和 `\|` | `+--+` |
| `'arrow'` | 指向 `Box` 内部的箭头 | `↘↓↓↙` |
| `'dashed'` | 虚线，四角留空 | `╌╌` |
| `'quote'` | 左侧一条竖条 `▎`，其他三边为空白单元格 | 空白 |

如果 `Box` 的 `borderStyle` 指定的是其他名称（例如 `'rounded'`），则绘制时不带边框。

## 限制

hook 和 mods API 调用受时间和大小限制。Claude Code 会跳过超出时间限制的 hook。超出嵌套、元素、`Raster` 单元格或 `Image` 字节限制的树[不会被绘制](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#a-pane-or-band-is-empty)。

| 限制 | 值 |
| :- | :- |
| 单个事件中 hook 自身的执行时间，不计入在 `next` 内或在除 `$.clock.sleep` 之外的 mods API 调用中花费的时间 | 在 v2.1.339 或更高版本中为 40 秒，在更早的版本中为 10 秒。对于 `prompt.edit` hook 为 50 毫秒。 |
| 单次按键中所有 `ui.key` hook 的合计执行时间，包括 mods API 调用 | 50 毫秒。`ui.key` 事件需要 Claude Code v2.1.333 或更高版本。 |
| `.catch` 处理程序的执行时间 | 在 v2.1.339 或更高版本中为 15 秒，在更早的版本中为 1 秒 |
| 单个事件中 `ui.render` 或 `plugin.register` hook 等待 mods API 调用的时间 | `ui.render` 为 30 秒。`plugin.register` 为 10 秒，不计入 `$.ui.ask`。`ui.render` 的限制和 `$.ui.ask` 的豁免需要 Claude Code v2.1.326 或更高版本。 |
| 所有 `session.end` hook 合计 | 与 [SessionEnd hook 预算](https://code.claude.com/docs/zh-CN/hooks.md#sessionend-input)相同，除非您更改，否则为 1.5 秒，从您设置中的 `SessionEnd` hook 完成时开始计算 |
| `$.process.run` 超时时间 | 默认 30 秒，最长 10 分钟 |
| `$.process.run` 的 `stdout` 和 `stderr` | 各 4 MiB。当其中一项被截断时，`isStdoutTruncated` 或 `isStderrTruncated` 为 `true`。 |
| `$.model.complete` `maxTokens` | 默认 1024，最多 64,000 或模型的输出上限 |
| `$.fs.read` 和 `$.fs.write` | 单个文件 4 MiB。在 v2.1.326 或更高版本中，可使用 `$.fs.read(path, { offset, length })` 分段读取更大的文件，两者均以字节为单位。 |
| `$.http.fetch` 请求正文 | 4 MiB，按字符计算。正文更大的调用会被拒绝。 |
| `$.http.fetch` 响应正文 | 4 MiB。`text` 保存前 4 MiB，其余部分不会被读取。当 `Content-Length` 标头声明的大小超出此限制时，该调用会改为被拒绝，拒绝原因以 `is over the 4194304-byte limit` 结尾。对于 204、205 或 304 响应，以及经过所有重定向后的最后一个请求使用 `HEAD` 方法时，该调用会忽略此标头。`HEAD` 情况需要 Claude Code v2.1.296 或更高版本，其他情况需要 v2.1.299 或更高版本。 |
| 单次 `$.http.fetch` 调用（包括重定向和正文） | 30 秒 |
| 单次 `$.http.fetch` 调用跟随的重定向次数 | 5 |
| hook 的 `drop` 原因或 `config.set` 的 `deny` 原因 | 4,096 个字符。更长的原因会被截去末尾部分，drop 或 deny 仍然生效。截断需要 Claude Code v2.1.292 或更高版本；在更早的版本中，该 hook 会改为[失败](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#handle-a-hook-that-fails)。 |
| 所有 mod 在[问题对话框上方](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md#change-what-claude-code-already-draws)的元素 | 终端中 12 行，Desktop 应用或 VS Code 扩展中 48 行，按 40 列宽度计算。超出此限制时，对话框会出现，但不显示您的元素。 |
| 调用另一个 mod 在其 [`engine.create`](#namespaces-you-add) hook 中添加的方法的超时时间，异步生成器方法除外 | 至少 10 秒。超时的调用会被拒绝，原因以 `did not answer within <n>ms` 结尾，其中 `<n>` 为该限制。 |
| 单个树中的文本 | 仅绘制前 100,000 个字符 |
| `Code` 的 `language` 或 `path`、`Select` 选项的 `value`，或 `Client` 的 `module` | 10,000 个字符。如果其中任何一项超出此长度，返回它的 `ui.render` hook 会[失败](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#handle-a-hook-that-fails)。 |
| `Link` 的 `href` | 2,048 个字符。如果超出此长度，返回它的 `ui.render` hook 会[失败](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#handle-a-hook-that-fails)。 |
| 单个树的嵌套深度 | 根元素以下 32 层 |
| 连同 prop 值一起计算的树的深度和大小 | Claude Code 会拒绝任何 `nested more than 100 lists and objects deep` 或 `more than 1000000 values once written out` 的内容。需要 Claude Code v2.1.326 或更高版本。 |
| 单个树中的元素和文本子项 | 20,000 |
| 单个树中的 `Raster` 单元格，即每个 `Raster` 的 `columns` 乘以其 `rows` | 262,144 |
| 单个 `Raster` | 512 列和 256 行 |
| 单个 `Image` | 255 列和 255 行 |
| 单个 `Svg` 的 `source` | 131,072 个字符 |
| 输入框上方堆叠的行 | 元素、`Raster` 单元格和 `Image` 字节数在这些行之间累加，并按单个树的限制计算 |
| 单个树中所有 `Image` 的 PNG 或 RGBA 字节数 | 2 MiB |
| `$.store` | JSON 总计 4 MiB |
| `$.session.messages()` | 最新的 4,096 个条目 |
| 传递给 `$.session.redact` 的文本 | 100,000 个字符。文本更长的调用会被拒绝。 |
| `$.ui.invalidate('ui.render')` 重绘 | 限制为每秒 10 次；在终端中，对于可见窗格、展开区域以及输入框下方的提示行，限制为每秒 30 次。更早到达的调用会被合并。 |
| [`ui.pointer`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#animate-a-backdrop-with-a-shader) 点击 | 每秒两次。应用会丢弃其余的点击。 |
| [`Shader`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#animate-a-backdrop-with-a-shader) 的 `values` | 八个数字 |
| Desktop 应用中[背景](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md#put-a-backdrop-behind-the-conversation) `Svg` 的 `source` 中的嵌套标签 | 128 层，包括根 `<svg>`。请为每个属性值加上引号，否则未嵌套的标签也可能被计为层级。超出此限制时，不会绘制该 `Svg`。 |
| Desktop 应用中背景 `Svg` 的 `source` 中的元素 | 名称以 `fe` 开头的滤镜元素（如 `<feOffset>` 或 `<feMergeNode>`）最多 512 个，`<pattern>`、`<mask>`、`<clipPath>` 和 `<marker>` 元素合计最多 256 个。超出任一限制时，不会绘制该 `Svg`。 |
| Desktop 应用中背景 `Svg` 的 `source` 中嵌套标签的最深层级乘以链接数 | 4,096，根 `<svg>` 计为一层。链接数为 `<use>`、`<pattern>`、`<mask>`、`<clipPath>` 和 `<marker>` 元素的总数，上限为 `id` 属性的数量。超出此限制时，不会绘制该 `Svg`。 |
| `$.ui.toast` | 显示 4 秒，除非您传入 `{ timeoutMs }`。在[经典渲染器](https://code.claude.com/docs/zh-CN/fullscreen.md#enable-fullscreen-rendering)中，mod 较新的 toast 可能会[取代其较早的 toast](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#a-toast-doesn’t-appear)，无论较早的 toast 正在显示还是正在等待显示。 |
| 非用户主动打开的窗格 | 终端至少 144 列宽时放置；用户打开过一次后，110 列宽即可 |
| 单个 mod 在一个对话中同时拥有的来自 `$.ui.place` 的行 | 500。达到此限制时，使用新 `id` 的调用会解析为 `{ isPlaced: false, reason: 'a plugin holds at most 500 placed rows' }`。 |
| mods API 调用参数的嵌套深度 | 28,000 层。超过此深度，调用会被拒绝，消息以 `nesting deeper than 28000 levels is not supported` 结尾。需要 Claude Code v2.1.299 或更高版本。 |
| 传递给 `next` 的已更改事件的嵌套深度，`ui.render` 和异步生成器 hook（例如 `turn.step` 上的 hook）除外 | 28,000 层。超过后，`next` 会被拒绝，消息以 `nesting deeper than 28000 levels is not supported` 结尾。需要 Claude Code v2.1.299 或更高版本。 |
| hook 返回值的嵌套深度，`ui.render`、`ui.resolve` 和异步生成器 hook 除外 | 28,000 层。超过此深度，该 hook 的结果会被拒绝，[报告此问题的通知](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#find-out-why-a-mod-does-nothing)中包含 `nesting deeper than 28000 levels is not supported`。需要 Claude Code v2.1.299 或更高版本。 |
| 在 hook 模块的单个文件中相互嵌套的作用域（如函数、代码块和循环） | 2,000 |
| 命令、工具、子代理类型和窗格名称，已放置行的 `id`，以及背景的 `scene` | 字母、数字、`_` 和 `-`，最多 64 个字符 |
| 单个 `claude plugin test` 测试 | 5 秒，除非该测试设置了 `timeoutMs` |

## 相关资源

* [响应事件](https://code.claude.com/docs/zh-CN/plugins/mods/events.md)和[在界面中绘制](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md)：常见事件和元素的示例
* [为您的组织管理 mod](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md)：控制 mod 的托管设置
* [插件和 skill 设置](https://code.claude.com/docs/zh-CN/settings-reference.md#plugins-and-skills)：`prependPlugins` 和 `pluginConfigs` 等键的作用域和类型
* [环境变量](https://code.claude.com/docs/zh-CN/env-vars.md)：`CLAUDE_CODE_PLUGIN_DIRS` 和 `CLAUDE_CODE_PLUGIN_DIR_WATCH` 等变量
* [插件 CLI 参考](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md)：`claude plugin validate` 和 `claude plugin test` 等命令
