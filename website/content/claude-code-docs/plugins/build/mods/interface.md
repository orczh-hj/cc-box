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

# 使用 mod 在界面中绘制

> 从 Claude Code mod 中绘制窗格、输入框上方的条带、按钮和文本字段，处理按键和输入，并在重绘和会话之间保持状态。

mod 可以在 Claude Code 中绘制自己的界面，并更改 Claude Code 已经绘制的界面部分。mod 可以绘制的每个位置称为[渲染位置](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#render-sites)，例如窗格、输入框上方的条带或加载指示器。Claude Code 每次即将绘制渲染位置时都会触发 [`ui.render`](#pick-where-to-draw) 事件，您为该事件编写的 hook 返回要在那里绘制的内容。

此地图显示 mod 可以在终端会话中的绘制位置：

![全屏渲染模式下 Claude Code 终端会话的地图。mod 可以在右侧添加窗格作为侧边栏，在会话记录的右上角添加 toast，在会话记录中添加日志行，在输入框上方添加条带，以及在输入框下方添加状态栏。mod 可以重绘消息、工具调用行和加载指示器。输入框是 Claude Code 自己的。](https://mintcdn.com/claude-code/gL7ZNMqlDOLl_1GR/images/mods-screen-map.svg?fit=max\&auto=format\&n=gL7ZNMqlDOLl_1GR\&q=85\&s=438ce26d480d03ad19dc153987a97a83)

在较窄的终端中，窗格位于输入框上方而不是会话记录旁边。

在开始之前，请先构建您的[第一个 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md)。从完整示例开始，该示例构建一个具有两个选项卡和一个计数器的窗格，然后阅读您想要更改的每个部分对应的章节。

> [!NOTE]
>
> 要查找某个 prop 或限制，请参阅[参考](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md)。

## 构建带有选项卡的窗格

在本部分中，您将构建一个 mod，该 mod 添加 `/hello-tabs` 命令，该命令打开一个窗格。窗格是在宽全屏终端中会话记录旁边的侧边栏，或在其他情况下是输入框上方的框架区域。此窗格显示两个选项卡，第二个选项卡有一个按钮，可以将计数器加一。重新启动 Claude Code 后，计数仍然存在。

完成的 mod 看起来像这样。录制内容打开窗格，切换到第二个选项卡，按几次按钮，然后返回到第一个选项卡：

<video autoPlay muted loop playsInline controls src="https://mintcdn.com/claude-code/dgiVO_Od1X1faduV/images/mods-hello-tabs-light.mp4?fit=max&auto=format&n=dgiVO_Od1X1faduV&q=85&s=49d520094d87b5b44bfe50fa49677f06" aria-label="在 Claude Code 输入框中键入 /hello-tabs 命令，一个框架窗格在其上方打开，顶部显示&#x22;1: One&#x22;和&#x22;2: Two&#x22;，文本为&#x22;This is the first tab.&#x22;。第二个选项卡显示&#x22;Add one&#x22;按钮，旁边是&#x22;Count: 1&#x22;，计数上升到 3。窗格然后返回到第一个选项卡。" />

选项卡是一行中的两个按钮。mod 跟踪哪一个是活动的，并在该行下方绘制该选项卡的内容。

**1. 创建插件**

mod 是一个具有清单、指向您的代码的 `hooks.json` 和代码文件的插件。[创建 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#write-a-mod-yourself) 解释了每一个。创建一个名为 `hello-tabs` 的目录，其中包含 `.claude-plugin` 和 `hooks` 目录，然后保存前两个文件。

将清单保存为 `hello-tabs/.claude-plugin/plugin.json`：

```json hello-tabs/.claude-plugin/plugin.json theme={null}
{
  "name": "hello-tabs",
  "version": "0.1.0",
  "description": "Opens a pane with two tabs and a counter",
  "author": { "name": "Your Name" }
}
```

在 `hello-tabs/hooks/hooks.json` 中命名您的入口点：

```json hello-tabs/hooks/hooks.json theme={null}
{
  "modules": ["./register.js"]
}
```

**2. 编写代码**

此列表按照代码中出现的顺序说明每个 hook 的作用：

* 添加 `/hello-tabs` 命令，并加载早期会话保存的计数
* 运行该命令时打开窗格
* 绘制窗格的内容：选项卡行和打开的选项卡的主体

两个模块级变量 `tab` 和 `count` 保存窗格的状态。

将其保存为 `hello-tabs/hooks/register.js`：

```javascript hello-tabs/hooks/register.js theme={null}
// 窗格的 id，用于打开窗格和在绘制时识别它
const PANE = 'hello-tabs'

// 窗格显示的内容：哪个选项卡是打开的，以及计数器的值
let tab = 'one'
let count = 0

export function register(on) {
  // 在您的第一个提示词之前运行，以及重新加载后再次运行
  on('session.start', async ($, e, next) => {
    await $.command.register({ name: 'hello-tabs', description: 'Open the hello-tabs pane' })
    // 加载早期会话保存的计数（如果有的话）
    const saved = await $.store.get('count')
    if (typeof saved === 'number') count = saved
    return next(e)
  })

  // 当您键入 /hello-tabs 时运行
  on('command.run', { command: 'hello-tabs' }, async ($) => {
    // 打开窗格，给它键盘焦点，让 Esc 关闭它
    await $.ui.open({ id: PANE, title: 'Hello tabs', focus: true, closeOnEscape: true })
    // 在会话记录中不打印任何内容
    return {}
  })

  // 每次 Claude Code 绘制窗格时运行
  on('ui.render', { component: 'Pane' }, async ($, e, next) => {
    // 不理其他 mod 的窗格
    if (e.requestId !== PANE) return next(e)
    // 获取此应用可以绘制的元素
    const { Box, Text, Button } = $.ui.resolve(e)
    // 要求 Claude Code 再次运行此 hook
    const redraw = () => $.ui.invalidate('ui.render')

    // 一个选项卡：一个按钮，按下时切换到其选项卡
    const tabButton = (name, label, hotkey) =>
      Button({
        key: 'tab-' + name,
        label,
        hotkey,
        plain: true,
        // 使不是打开的选项卡变暗
        dimColor: tab !== name,
        onPress: () => {
          tab = name
          redraw()
        },
      })

    // 根据打开的选项卡，在选项卡下方显示的内容
    const body =
      tab === 'one'
        ? [Text({ children: ['This is the first tab.'] })]
        : [
            Box({
              flexDirection: 'row',
              columnGap: 2,
              children: [
                Button({
                  key: 'more',
                  label: 'Add one',
                  hotkey: 'a',
                  onPress: async () => {
                    count += 1
                    redraw()
                    // 保存计数，以便在重新启动后仍然存在
                    await $.store.set('count', count)
                  },
                }),
                Text({ children: ['Count: ' + count] }),
              ],
            }),
          ]

    // 整个窗格：选项卡行、空白行，然后是主体
    return Box({
      flexDirection: 'column',
      children: [
        Box({
          flexDirection: 'row',
          columnGap: 3,
          children: [tabButton('one', 'One', '1'), tabButton('two', 'Two', '2')],
        }),
        Text({ children: [' '] }),
        ...body,
      ],
    })
  })
}
```

每个 hook 也做代码没有明确说明的事情：

* **[`session.start`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#session)** 也从 [`$.store`](#keep-state) 读取保存的计数，这是一个在您的机器上于会话之间持久化的键值存储。
* **[`command.run`](https://code.claude.com/docs/zh-CN/plugins/mods/api#add-a-command)** 只告诉 Claude Code 窗格存在。打开窗格本身不绘制任何内容：Claude Code 然后触发 `ui.render` 来询问在其中放入什么。
* **`ui.render`** 返回元素树，即一个保存其他框、文本和按钮的 `Box`，并在每次运行时根据 `tab` 和 `count` 重新构建它。

按下按钮会运行其 `onPress` 回调，该回调更改变量并调用 `redraw`。Claude Code 然后再次运行 `ui.render` hook，该 hook 根据新值构建新树。每个交互式绘制都使用该渲染周期：回调更改状态，hook 根据新状态重新渲染。

**3. 打开窗格**

在您的 shell 中，使用 `claude --plugin-dir ./hello-tabs` 启动 Claude Code。在 Claude Code 输入框中，运行 `/hello-tabs`。一个窗格打开，顶部显示 `1: One` 和 `2: Two`。按 `2`，然后按几次 `a`（即 **Add one** 的快捷键）。计数上升。

**4. 检查计数是否已保存**

按 Esc 关闭窗格，然后退出会话。在您的 shell 中，使用相同的 `claude --plugin-dir ./hello-tabs` 命令再次启动 Claude Code，在 Claude Code 输入框中运行 `/hello-tabs`。计数仍停留在您离开时的值。

要清除计数，让 mod 调用 `$.store.delete('count')`。[保持状态](#keep-state) 涵盖每种值持续多长时间。

## 选择绘制位置

要选择 `ui.render` hook 在哪个渲染位置绘制，请将一个过滤器（称为[匹配器](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#filter-which-events-a-hook-handles)）作为第二个参数传递给 `on`。`{ component: 'Pane' }` 仅为窗格运行该 hook。在 hook 中，`e.component` 指明位置名称，`e.surface` 说明哪个应用在绘制，`e.props` 保存该位置自己的数据。对于窗格，`e.requestId` 是您打开它时使用的 `id`。

窗格、输入框上方的条带以及输入框旁边的空间在 mod 填充之前都是空的。

选择一个选项卡，查看每个位置是什么以及如何在其中绘制：

> [tab] 窗格
>
> 窗格在宽幅全屏终端中是会话记录旁边的侧边栏，在其他情况下是输入框上方的带边框区域。打开多个窗格时，每个窗格都会获得一个显示其标题的选项卡。
>
> 当您的 mod 使用您选择的 `id` 调用 `$.ui.open` 时，窗格就会出现，如 `$.ui.open({ id: 'hello-tabs' })`。[在正确的时间打开窗格](#open-a-pane-at-the-right-time) 介绍了其他字段以及窗格何时会等待更宽的终端。
>
> 要在您的窗格中绘制，请过滤 `{ component: 'Pane' }` 并检查 `e.requestId` 是否为您的 `id`。

> [tab] 输入框上方的条带
>
> 条带是紧贴输入框上方的一条区域。在其中绘制的每个 mod 都拥有自己的一行，这些行按照 [mod 的运行顺序](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#the-order-mods-run-in)从顶部开始堆叠。
>
> 要绘制您的 mod 的那一行，请过滤 `{ component: 'AbovePrompt' }` 并返回一棵[树](#build-a-tree-from-elements)。要不绘制任何内容，请返回 `next(e)`。
>
> 在 v2.1.323 之前，所有 mod 在条带中共享同一个绘制内容，您的树会替换在您之后运行的 mod 所绘制的内容。要同时支持这些版本，请将 `await next(e)` 的结果放在一个[保持有效的 `Box`](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot#another-mods-band-shows-and-yours-doesnt) 的子项中。在 v2.1.323 或更高版本中，该子项不会绘制其他 mod 的行。

> [tab] 输入框旁边
>
> 在 [`BesidePrompt`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#render-sites) 中绘制，可以在输入框旁边（终端右下角）持续显示一条简短的状态。请将状态控制在 `e.props.maxColumns` 列以内。
>
> 您需要 Claude Code v2.1.331 或更高版本。在终端中，您还需要[全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md)，因此请在 Claude Code 提示符处运行 `/tui fullscreen`。
>
> 此示例显示 `busy` 或 `idle` 以及工具调用次数：
>
> ```javascript theme={null}
> let calls = 0
>
> on('tool.call', async ($, e, next) => {
>   calls += 1
>   // 使用新的计数重新绘制
>   $.ui.invalidate('ui.render')
>   return next(e)
> })
>
> on('ui.render', { component: 'BesidePrompt' }, async ($, e, next) => {
>   const { Text } = $.ui.resolve(e)
>   const status = (e.props.isWorking ? 'busy ' : 'idle ') + calls
>   // 状态过宽时将事件传递下去
>   if (status.length > e.props.maxColumns) return next(e)
>   return Text({ children: [status] })
> })
> ```

mod 还可以[在会话记录中放置自己的一行](#place-a-row-in-the-transcript)。

### 更改 Claude Code 已经绘制的内容

要更改 Claude Code 绘制的某个部分，请让您的 `ui.render` hook 按此表中的某个渲染位置进行过滤：

| 位置 | 它是什么 |
| :- | :- |
| `UserMessage`, `AssistantMessage` | 会话记录中的一条消息 |
| `ToolUse`, `ToolResult`, `ToolGroup` | 工具调用的行、其结果，以及折叠起来的一组调用 |
| `CommandOutput` | 命令打印的行 |
| `AskUserQuestion` | Claude 打开以向您提问的对话框。`ui.render` hook 无法替换它。 |
| `Spinner`, `ToolProgress`, `TurnDuration` | 轮次的状态栏：Claude 工作时显示动画的行、正在运行的工具的实时进度行，以及结束轮次的行 |
| `InfoNotice`, `SessionMode`, `PromptHint` | 徽标下方的状态栏、页脚中的模式标签，以及输入框下方的提示行 |
| `AgentRow` | 子代理或队友在 Agent 面板中的行 |

`Pane`、`AbovePrompt`、`AskUserQuestion`、`Spinner`、`UserMessage`、`AssistantMessage` 以及工具调用位置在终端、Desktop 应用和 VS Code 扩展中均有效。[渲染位置表](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#render-sites) 列出了其他每个位置在哪里触发。要在不使用 `ui.render` hook 的情况下更改 Desktop 应用中消息的气泡和字体，请[使用主题设置消息样式](#style-messages-in-the-desktop-app)。

选择一个选项卡，查看 hook 如何更改加载指示器的某个细节、替换加载指示器，或保持其不变。这些示例读取由另一个 hook 计数的 `calls` 变量，如[教程 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#write-a-mod-yourself) 中所示。

> [tab] 更改细节
>
> 要保留 Claude Code 的绘制内容并更改其中一部分，请向 `next` 传递一个更改了 `props` 的事件副本。此 hook 更改加载指示器单词后面的文本：
>
> ```javascript theme={null}
> on('ui.render', { component: 'Spinner' }, async ($, e, next) => {
>   // 保留 Claude Code 的加载指示器，并更改其单词后面的文本
>   return next({ ...e, props: { ...e.props, suffix: ' · tool calls: ' + calls + '…' } })
> })
> ```
>
> 加载指示器保留其动画和单词，您的文本跟在单词后面：
>
> ```text theme={null}
> Thinking · tool calls: 2…
> ```

> [tab] 替换绘制内容
>
> 要在该渲染位置改为绘制您自己的内容，请返回一棵树，并且不要调用 `next`。此 hook 在加载指示器所在的位置绘制一行文本：
>
> ```javascript theme={null}
> on('ui.render', { component: 'Spinner' }, async ($, e) => {
>   const { Text } = $.ui.resolve(e)
>   // 不调用 next，因此这一行会绘制在加载指示器的位置
>   return Text({ children: ['Claude has made ' + calls + ' tool calls'] })
> })
> ```
>
> 当 Claude 工作时，显示的是您的这一行，而不是 Claude Code 的加载指示器：
>
> ```text theme={null}
> Claude has made 2 tool calls
> ```

> [tab] 保持不变
>
> 要让渲染位置保持 Claude Code 绘制的样子，请返回 `next(e)`。hook 通常对某些事件这样做，而对其他事件不这样做。此 hook 在出现可计数的调用之前保持加载指示器不变：
>
> ```javascript theme={null}
> on('ui.render', { component: 'Spinner' }, async ($, e, next) => {
>   // 尚无可显示的内容，因此原样传递事件
>   if (calls === 0) return next(e)
>   return next({ ...e, props: { ...e.props, suffix: ' · tool calls: ' + calls + '…' } })
> })
> ```
>
> 在第一次工具调用之前，加载指示器看起来与没有该 mod 时一样：
>
> ```text theme={null}
> Thinking…
> ```

在这些渲染位置上，`next(e)` 会返回对 Claude Code 绘制内容的引用 `{ type: 'engine', ref }`，除非在您之后运行的某个 mod 返回了它自己的树。要更改该绘制内容中的内容，请向 `next` 传递一个具有不同 props 的事件副本，就像 **更改细节** 选项卡所做的那样。您可以原样返回该引用，也可以将其与您自己的元素一起放在一个 `Box` 中：

```javascript theme={null}
on('ui.render', { component: 'Spinner' }, async ($, e, next) => {
  const { Box, Text } = $.ui.resolve(e)
  const theirs = await next(e)
  return Box({ flexDirection: 'column', children: [theirs, Text({ children: ['under the spinner'] })] })
})
```

当 Claude 工作时，加载指示器像以前一样显示动画，而 `under the spinner` 出现在其下方。

要在问题对话框 `AskUserQuestion` 中添加内容，请返回一棵恰好包含一次该引用的树，并将您的元素放在它的上方。否则，Claude Code 会绘制它自己的对话框。

### 在正确的时间打开窗格

窗格仅在您的 mod 打开它时出现。您如何以及何时打开它，决定了它是否获得键盘焦点、它请求多少空间，以及它在狭窄的终端中是否显示。

要打开窗格，请使用您选择的 `id` 调用 `$.ui.open`。`id` 是窗格的名称：您的 `ui.render` hook 会检查它，关闭窗格时您也要再次传递它。如果另一个 mod 已打开使用该 `id` 的窗格，则该调用会被拒绝。

```javascript theme={null}
await $.ui.open({ id: 'hello-tabs', title: 'Hello tabs', focus: true })
```

要关闭窗格，请使用打开它时所用的 `id` 调用 `$.ui.close`：

```javascript theme={null}
await $.ui.close({ id: 'hello-tabs' })
```

除了 `id`，`$.ui.open` 还接受以下可选字段：

| 字段 | 作用 |
| :- | :- |
| `title` | 打开多个窗格时窗格的选项卡标签 |
| `focus` | 请求[键盘焦点](#know-which-keys-your-mod-can-receive) |
| `closeOnEscape` | 使 Esc 关闭窗格 |
| `holdToasts` | 在终端中，当此窗格是正在显示的窗格时暂缓显示 toast。请参阅[在对话框后暂缓显示 toast](#hold-toasts-behind-a-dialog)。 |
| `rows` | 当窗格位于输入框上方时请求的高度。默认值为空间的三分之一。 |
| `columns` | 当窗格位于会话记录旁边时请求的宽度，最多为终端宽度的 45%。一旦用户在本会话或之前的会话中调整过会话记录旁边窗格的大小，之后在那里打开的窗格将改用用户设置的宽度。该宽度同样受 45% 的限制。 |

[VS Code 扩展](#draw-in-the-vs-code-extension)会忽略 `rows` 和 `columns`，并自行确定窗格的大小。

`focus`、`closeOnEscape` 和 `holdToasts` 是可选的，且仅接受 `true`。要不设置其中某一项，请直接省略。传递 `false` 会抛出错误，例如 `ui.open: focus is true or left out`。要有条件地设置其中某一项，请仅在条件成立时添加该字段。此调用仅在 `items` 不为空时请求键盘焦点：

```javascript theme={null}
const pane = { id: 'hello-tabs', title: 'Hello tabs' }
await $.ui.open(items.length > 0 ? { ...pane, focus: true } : pane)
```

要让命令在 Claude 工作时打开窗格，请在[注册命令](https://code.claude.com/docs/zh-CN/plugins/mods/api.md#add-a-command)时添加 `immediate: true`。如果不添加，在轮次进行期间输入的命令会等待轮次结束。

#### 在对话框后暂缓显示 toast

当窗格是用户作答后即离开的对话框时，请向 `$.ui.open` 传递 `holdToasts: true`，这样在用户做决定时不会出现 toast。在终端中，只要该窗格是正在显示的窗格，暂缓就会持续，在此期间触发的 toast 会等到暂缓结束后再显示。

除了您的 mod 通过 [`$.ui.toast`](https://code.claude.com/docs/zh-CN/plugins/mods/api#show-something-without-starting-a-turn) 触发的 toast 外，Claude Code 还会暂缓其他 mod 的 toast 以及它自己的短时通知。对于保持打开的窗格，请不要设置该字段，以便用户能继续看到这些通知。

#### 当窗格等待更宽的终端时

您的 mod 在未经用户请求的情况下打开的窗格不会出现在狭窄的终端中，因此它无法占据小屏幕。它是否出现取决于是什么打开了它：

* **由用户的操作打开**，例如用户运行的命令或按下的按钮，窗格在任何宽度下都会出现
* **由您的 mod 自行打开**，例如从计时器或 [`turn.start`](https://code.claude.com/docs/zh-CN/plugins/mods/events#follow-a-turn) hook 中打开，窗格仅在至少 144 列宽的终端中出现。用户亲自打开过该窗格一次后，110 列就足够了。

当窗格出现时，`$.ui.open` 解析为 `{ isPlaced: true }`。当窗格处于等待状态时，`isPlaced` 为 `false`，`reason` 是一个说明原因的字符串。等待中的窗格会在用户打开它或拓宽终端时出现。要在不打开窗格的情况下告知某些内容可用，请调用 `$.ui.toast('Your message')`，它会显示一条 toast 通知。

### 在 VS Code 扩展中绘制

在 VS Code 扩展中，当扩展版本为 2.1.299 或更高时，mod 绘制的内容会显示在聊天面板中。[不获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话（例如在 Amazon Bedrock 上运行的会话）需要 2.1.304 或更高版本。在面板的 `ui.render` hook 中，`e.surface` 为 `vscode`。要查看面板会绘制哪些内容，请参阅[渲染位置](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#render-sites)表和[元素](#build-a-tree-from-elements)表，以及[它会忽略的 prop](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#vs-code-ignored-props)。

要让 mod 既能在终端中运行，也能在面板中运行，请考虑以下差异：

* **窗格**：在宽度为 800 像素或以上的面板中，窗格停靠在对话旁边，`e.props.placement` 为 `'dock'`，`e.viewport.isFullscreen` 为 `true`。在较窄的面板中，窗格绘制在输入框上方，`placement` 为 `'inline'`，窗格显示 12 行后开始滚动。
* **Toast 和状态栏**：它们位于输入框正上方的同一个堆叠区域中，面板较窄时窗格也在其中，每个 mod 有一个状态栏。当显示权限请求或对话框时，该堆叠区域会被隐藏。
* **标签**：面板会为 mod 绘制或改写的内容加上边框，并用插件的名称标注，例如 **From the token-chart plugin** 或 **Edited by the token-chart plugin**。
* **键盘**：按钮没有快捷键，因此用户需点击按钮，或在按钮获得焦点后按 Enter。
* **键盘焦点**：只有当面板拥有焦点、Claude 处于空闲状态且没有待回答的问题，并且输入框为空时，面板才会批准窗格的 `focus: true` 请求。
* **问题对话框**：在 `AskUserQuestion` 处，面板会保留其自己的问题卡片，并在其上方绘制您的元素。您传递给 `next` 的 prop 不会更改该卡片。
* **提示词建议**：`$.prompt.suggest` 会以 `isShown: false` 解析且不显示任何内容，因为面板将输入框中的灰色建议文本保留给 Claude 自己的建议。
* **文本限制**：面板会将状态栏截断为 200 个字符或两行，将 toast 截断为 500 个字符。

### 在会话记录中放置一行

行是您的 mod 在终端中添加到会话记录里、位于最新消息之后的一行内容。随着对话的进行，它会停留在该位置，并且 Claude 看不到它。`$.ui.place` 需要 Claude Code v2.1.314 或更高版本。

**1. 放置行**

使用一个 `id` 调用 `$.ui.place`。`id` 是您为该行自拟的名称，例如 `build-status`。它可以包含 1 到 64 个字母、数字、`_` 或 `-`，并且您的 mod 在会话记录中的每一行都需要有自己的 `id`。

**2. 绘制行**

在 [`Placed`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#render-sites) 渲染位置绘制该行。

此示例添加了一个 `/build-status` 命令。当用户运行该命令时，mod 会添加一行显示 `Build: passing` 的内容。为了让示例保持简短，文本是固定的，实际的 mod 会绘制自己的结果：

```javascript theme={null}
export function register(on) {
  on('session.start', async ($, e, next) => {
    await $.command.register({ name: 'build-status', description: 'Show the build status' })
    return next(e)
  })

  on('command.run', { command: 'build-status' }, async ($) => {
    const placed = await $.ui.place({ id: 'build-status' })
    // 在没有任何内容绘制该行的地方，改为用文本回复
    return placed.isPlaced ? {} : { text: 'Build: passing' }
  })

  on('ui.render', { component: 'Placed' }, async ($, e, next) => {
    // 此 hook 会为每个 mod 的行运行，并且另一个 mod 可能使用相同的 id
    if (e.props.plugin !== $.plugin.name || e.props.id !== 'build-status') return next(e)
    const { Text } = $.ui.resolve(e)
    return Text({ children: ['Build: passing'] })
  })
}
```

要试用此示例，请将这段代码放入一个 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md) 中。在终端会话中，于 Claude Code 提示符处运行 `/build-status`。`Build: passing` 会作为一行出现在会话记录的末尾。

该调用并不总是会显示一行，而且一行之后也可能消失，因此请在您的 mod 中处理以下情况：

* **结果**：当终端绘制该行时，结果为 `{ isPlaced: true, requestId }`。否则 `isPlaced` 为 `false`，`reason` 说明原因，例如 `no attached surface draws placed rows yet`。其中一个原因是 mod 同一时间可拥有的[行数限制](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#limits)。
* **使用相同 `id` 的第二次调用**：当第一行仍在会话记录中时，该调用不会添加新行，而是以该行的 `requestId` 解析。要更改该行显示的内容，请[重新绘制该行](#redraw-when-something-changes)。
* **行何时消失**：对话结束时、用户回退到该行之前时，或者在[全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md)之外对话被压缩时。`--resume` 不会恢复该行。要再次显示该行，请再次调用 `$.ui.place`。

### 在对话后方放置背景

> [!NOTE]
>
> `$.theme.set` 和 `$.theme.clear` 取代了 `$.ui.backdrop`，后者已在 Claude Code v2.1.319 中移除。请将 `$.ui.backdrop({ id: 'your-backdrop' })` 改为类似本节示例中的 `$.theme.set` 调用，将 `$.ui.backdrop(undefined)` 改为 `$.theme.clear()`，后者会移除任何 mod 设置的背景。

要在 Desktop 应用的 Code 标签页中为对话添加背景，请使用 `backdrop` 调用 [`$.theme.set`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#mods-api-methods)，然后在 [`Backdrop`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#render-sites) 渲染位置绘制背景。要移除背景，请调用 `$.theme.clear()`。终端不绘制背景。`$.theme.set` 和 `$.theme.clear` 需要 Claude Code v2.1.319 或更高版本。

此示例需要 Claude Code v2.1.323 或更高版本，因此请先[检查您的版本](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#turn-mods-on-or-off)。此 mod 在会话开始时设置背景、绘制该背景，并添加一个用于移除背景的 `/plain` 命令：

```javascript theme={null}
export function register(on) {
  // Neither a reload of this mod nor --resume keeps the backdrop, so set it here
  on('session.start', async ($, e, next) => {
    await $.theme.set({ backdrop: { scene: 'night-sky' }, overrideColorScheme: 'dark' })
    await $.command.register({ name: 'plain', description: 'Take the backdrop off' })
    return next(e)
  })

  on('ui.render', { component: 'Backdrop' }, async ($, e, next) => {
    // 此 hook 会为每个 mod 的背景运行，并且另一个 mod 可能使用相同的 scene
    if (e.props.plugin !== $.plugin.name || e.props.scene !== 'night-sky') return next(e)
    const { Box, Text } = $.ui.resolve(e)
    return Box({ backgroundColor: 'blue', children: [Text({ children: ['Night sky'] })] })
  })

  on('command.run', { command: 'plain' }, async ($) => {
    const cleared = await $.theme.clear()
    return { text: cleared.reason }
  })
}
```

> [!NOTE]
>
> 在 v2.1.323 之前，请在 `$.theme.set` 调用和 `e.props` 中用 `id` 代替 `scene`，并将 `overrideColorScheme` 移入 `backdrop` 中，改为 `colorScheme`。

要试用此示例，请将这段代码放入一个 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#write-a-mod-yourself) 中，并将其保存在 [`~/.claude/skills/` 下](https://code.claude.com/docs/zh-CN/plugins/create#scaffold-a-plugin-that-loads-every-session)，然后在 Desktop 应用的 Code 选项卡中启动一个新的本地会话。要移除背景，请在 Claude Code 提示符处运行 `/plain`。会话记录会在 mod 名称后显示 `the theme is cleared`，例如对于名为 `night-sky` 的 mod，显示为 `night-sky: the theme is cleared`。

请了解 `backdrop` 接受哪些内容、调用结果会告诉您什么，以及其他 mod 可以更改什么：

* **`backdrop` 字段**：`scene` 是您为由您的 hook 绘制的背景选择的[名称](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#limits)。有关其他字段以及 `overrideColorScheme`，请参阅[适用于您所用版本的类型](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#get-the-types-for-your-build)。
* **背景是否被绘制**：当连接到该会话的应用表示它会绘制背景时，`$.theme.set` 以 `isDrawn: true` 解析。否则 `isDrawn` 为 `false`，`reason` 说明原因。
* **每个会话一个主题**：无论会话的背景、[颜色](#change-the-colors-of-the-desktop-app)、[消息样式](#style-messages-in-the-desktop-app)和[声音](#add-sound-to-a-theme)是由哪个 mod 设置的，调用 `$.theme.set` 的 mod 都会替换它们，调用 `$.theme.clear()` 的 mod 都会移除它们。请仅在用户要求时调用 `$.theme.clear()`。

如果您使用 [`Svg`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#elements) 元素绘制的背景在 Desktop 应用中显示为空白，请对照 [背景 `Svg` 限制](https://code.claude.com/docs/zh-CN/plugins/mods/reference#limits)检查其标记。

### 使用着色器为背景添加动画

要在 Desktop 应用的 Code 选项卡中制作一个会移动并跟随用户指针的[背景](#put-a-backdrop-behind-the-conversation)，请将 `Svg` 包裹在 [`Shader`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#elements) 元素中。该元素指定一个着色器文件，即在 GPU 上计算每个像素颜色的代码。应用会将结果绘制在 `Svg` 之上。`Shader` 需要 Code 选项卡中的 Claude Code 为 v2.1.326 或更高版本，因此请先[在那里检查版本](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)。

以下步骤会创建一个名为 `glow` 的 mod。它会在指针下方绘制一道光，点击背景会改变光的颜色。

**1. 保存清单和 hooks.json**

根据[自己编写 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#write-a-mod-yourself)，将 `.claude-plugin/plugin.json` 和 `hooks/hooks.json` 保存到 `~/.claude/skills/glow/` 中，并在这两个文件中将 `first-mod` 改为 `glow`。[位于 `~/.claude/skills/` 下](https://code.claude.com/docs/zh-CN/plugins/create#scaffold-a-plugin-that-loads-every-session)的 mod 会在您启动会话时加载。

**2. 编写着色器**

将此文件保存为 `~/.claude/skills/glow/hooks/glow.ts`。它导入的 `claude-code/shader` 模块由 Claude Code 提供。

着色器会在指针周围绘制一道光，`warm` 为 `0` 时为蓝色，为 `1` 时为橙色：

```typescript glow/hooks/glow.ts theme={null}
import {
  length, max, min, mix, picture, pointers, shader, smoothstep, values, vec2, vec3, vec4,
} from 'claude-code/shader'

// 声明 mod 通过 Shader 的 values 设置的每个数字及其范围
const { warm } = values({ warm: [0, 1] })

// 此函数为每个像素运行一次，并返回该像素的颜色
const glow = picture(pixel => {
  let light = 0
  // 循环会看到鼠标、每根手指，以及在一秒内每个已抬起的指针
  // 静止半秒的鼠标视为已抬起
  for (const pointer of pointers) {
    // 两个位置相减会分别减去它们的 x 和 y，单位为点
    // 结果的类型是普通数字，因此用 vec2() 将其重新标记为位置
    const near = smoothstep(200, 0, length(vec2(pixel.point - pointer.at)))
    // 指针在四分之一秒内淡入，然后随着 gone 从 0 计数到 1 而淡出
    const fade = min(pointer.age * 4, 1) * (1 - pointer.gone)
    light = max(light, near * near * fade)
  }
  const color = mix(vec3(0.25, 0.55, 1), vec3(1, 0.45, 0), warm)
  const alpha = 0.7 * light
  // 颜色是预乘的：红、绿、蓝分量都乘以 alpha
  return vec4(color * alpha, alpha)
})

// 着色器按顺序运行其各个通道，此着色器只有一个通道
export default shader({ passes: [glow] })
```

**3. 绘制背景**

将此文件保存为 `~/.claude/skills/glow/hooks/register.js`。该 mod 在会话开始时设置主题，并绘制一个带有一个 `Svg` 子项的 `Shader`。

该 mod 的 [`ui.pointer`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#interface) hook 在点击后运行，翻转 `warm`，并请求重新绘制：

```javascript glow/hooks/register.js theme={null}
const STILL =
  '<svg xmlns="http://www.w3.org/2000/svg"' +
  ' viewBox="0 0 1 1" preserveAspectRatio="none">' +
  '<rect width="1" height="1" fill="#1a3a9c"/>' +
  '</svg>'

let warm = 0

export function register(on) {
  on('session.start', async ($, e, next) => {
    // The scene is a name you choose for the backdrop your hook draws
    await $.theme.set({ backdrop: { scene: 'glow' }, overrideColorScheme: 'dark' })
    return next(e)
  })

  on('ui.render', { component: 'Backdrop' }, async ($, e, next) => {
    // 此 hook 会为每个 mod 的背景运行，因此将其他背景传递下去
    if (e.props.plugin !== $.plugin.name || e.props.scene !== 'glow') return next(e)
    const { Shader, Svg } = $.ui.resolve(e)
    // module 必须是相对于此文件的字符串字面量
    return Shader({
      module: './glow.ts',
      values: { warm },
      children: [Svg({ source: STILL, alt: 'A dark blue background' })],
    })
  })

  on('ui.pointer', async ($, e, next) => {
    warm = 1 - warm
    $.ui.invalidate('ui.render')
    return next(e)
  })
}
```

**4. 检查着色器**

此步骤是可选的，并且需要 [CLI](https://code.claude.com/docs/zh-CN/quickstart.md)，CLI 有自己的版本号。在 shell 中进入 `~/.claude/skills/`，运行 `claude plugin validate ./glow`，并在输出中查找 `shader hooks/glow.ts: runs on any GPU`。如果输出将 `glow.ts` 中的某一行指为错误，请修复该行。

早于 v2.1.326 的 CLI 会报告 `"ui.pointer" is not an event`。如果您的 CLI 报告了此错误，请[更新它](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)并再次运行该命令。

**5. 试用背景**

在 Code 选项卡中发送一条消息，以启动一个新的本地会话。背景会变为深蓝色。如果没有变化，请关闭任何其他设置主题的 mod 并启动新会话，因为一个会话只有[一个主题](#put-a-backdrop-behind-the-conversation)。如果背景仍然没有变化，请[找出 mod 不起作用的原因](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#find-out-why-a-mod-does-nothing)。

移动指针。一道蓝光会跟随指针，并在您停止移动时逐渐消失。如果没有出现光，请参阅[修复只显示 `Svg` 的背景](#fix-a-backdrop-that-shows-only-the-svg)。

点击对话旁边的空白区域，然后再次移动指针。光现在变为橙色。如果仍然是蓝色，请回答 Claude 的任何权限提示或问题，然后在远离消息和按钮的位置点击一次，不要按住或拖动，再移动指针。

移动指针时，请将橙色光与下图进行比较：

![Code 选项卡中的一段对话，背景为蓝色，消息后方颜色更深，左侧空白区域的指针周围有一道橙色光。](https://mintcdn.com/claude-code/dPifexZooABIGKLL/images/mods-glow-orange.png?fit=max\&auto=format\&n=dPifexZooABIGKLL\&q=85\&s=94a1bfd2d6c7c11826996b6762c26557)

要试用某项更改，请保存 `glow.ts` 或 `register.js`，mod 会在正在运行的会话中重新加载。如果几秒钟内未显示更改，请发送一条消息来加载它。要关闭该 mod，请将 `glow` 移出 `~/.claude/skills/` 并启动新会话。

在此示例的基础上进行构建时，请遵循以下关于指针输入、着色器和 `Svg` 的规则：

* **点击**：当您的 mod 已设置主题，并且用户点击了背景中未被应用覆盖的部分时，您的 mod 会收到 `ui.pointer`。应用每秒最多发送两次点击，其余的会被丢弃。要在不更改 mod 状态的情况下绘制按下效果，请在着色器中使用 `pointer.down * (1 - pointer.gone)`，它在按下期间为 `1`，之后逐渐减弱。
* **点击位置**：`e.x` 和 `e.y` 的范围是 `0` 到 `1`，从背景的左上角开始。在着色器中，`pixel.uv` 使用相同的比例，但从左下角开始。要在点击处绘制，请通过 `values` 传递 `e.x` 和 `1 - e.y`。
* **移动**：请在着色器中从 `pointers` 读取指针移动，因为移动指针不会触发 `ui.pointer`。要实现随时间变化的运动，请导入 `time`，即自着色器启动以来的秒数。
* **按下**：要从按下时开始为某个效果计时，请在循环中检查每个指针的 `down` 是否为 `1`，并读取其 `age`，即自按下以来的秒数。按下会作为一个新指针到达，因此它不一定是 `pointers` 中的第一个。
* **`values`**：在着色器文件中声明最多八个数字，并通过 `values` prop 设置它们。当您的 mod 的状态发生变化时，请调用 `$.ui.invalidate('ui.render')` 以发送新的数字。
* **着色器文件**：使用 TypeScript 的一个子集编写，不能使用 `while` 循环、递归或从其他文件导入。有关完整规则和可调用的函数，请[使用 CLI 获取类型定义](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#get-the-types-for-your-build)，并在其中搜索 `claude-code/shader`。
* **`Svg`**：请将其绘制为一幅完整的图片，因为当着色器无法运行时，用户只会看到它。

#### 修复只显示 `Svg` 的背景

请先检查减少动态效果，因为它会阻止任何着色器运行，然后再检查以下其他原因：

* **减少动态效果已开启**：如果您不需要减少动态效果，请在系统设置中将其关闭，并在 Desktop 应用的 **Settings > General** 中将 **Motion** 设置为 **System**。
* **着色器文件违反了某条规则**：在 shell 中，对 mod 的目录运行 `claude plugin validate`，并修复输出中指出的行。
* **着色器对 GPU 来说过于繁重**：如果 `claude plugin validate` 输出 `needs a fast GPU`，请简化着色器，直到输出显示 `runs on any GPU`。从输出中排列为开销最大的行开始。
* **`Svg` 包含会阻止着色器的内容**：将 `Svg` 源替换为 [`glow` 示例](#animate-a-backdrop-with-a-shader)中的 `STILL`。如果着色器随后能够运行，请恢复您的源，但去掉会阻止着色器的内容，例如光照滤镜或 `feTile`。
* **任一 mod 的着色器运行后停止了**：应用因闪烁或运行过慢而停止某个着色器后，在最多五分钟内不会启动任何着色器。请将亮度或颜色的大幅变化控制在每秒少于三次，或简化运行缓慢的着色器。然后等待五分钟，再启动新会话。

### 更改 Desktop 应用的颜色

要使用 mod 更改 Desktop 应用 Code 选项卡的颜色，请[让 Claude 编写一个](#ask-claude-for-a-colors-mod)或[自己编写一个](#write-a-colors-mod-yourself)。这两种方式都需要 Code 选项卡中的 Claude Code 为 v2.1.324 或更高版本，因此请先[在那里检查版本](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)。终端中的 Claude Code 会保留其自己的颜色。

#### 让 Claude 编写颜色 mod

**1. 描述颜色**

在 Code 选项卡中启动一个本地会话，并告诉 Claude 您想要哪些颜色。例如，输入 `make a mod that makes the app cream in light mode and dark brown in dark mode`。Claude 会编写该 mod 的文件。

**2. 批准 mod**

回答 Claude Code 就该 mod 的文件和热重载提出的问题。有关每个回答的作用，请参阅[让 Claude 编写 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#ask-claude-for-a-mod)。

**3. 检查颜色**

mod 加载后，Code 选项卡会改变颜色。要调整某种颜色，请告诉 Claude 要更改什么。如果没有任何变化，请参阅[修复缺失的 mod 颜色](#fix-missing-mod-colors-in-the-desktop-app)。

#### 自己编写颜色 mod

`makeColors` 是一个根据几个十六进制颜色构建主题的函数。以下步骤会创建一个使用它、名为 `paper` 的 mod。

**1. 让 Claude 复制 makeColors**

在 Code 选项卡中启动一个本地会话，然后输入 `copy make-colors.js and make-colors.d.ts from your plugin-authoring skill into ~/.claude/skills/paper/hooks/`。检查这两个文件是否都在该目录中。

**2. 保存清单和 hooks.json**

根据[自己编写 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#write-a-mod-yourself)，将 `.claude-plugin/plugin.json` 和 `hooks/hooks.json` 保存到 `~/.claude/skills/paper/` 中，并在这两个文件中将 `first-mod` 改为 `paper`。[位于 `~/.claude/skills/` 下](https://code.claude.com/docs/zh-CN/plugins/create#scaffold-a-plugin-that-loads-every-session)的 mod 会在您启动会话时加载。

**3. 编写代码**

将此文件保存为 `~/.claude/skills/paper/hooks/register.js`。会话开始时，该代码会调用 `$.theme.set`，为浅色模式和深色模式设置颜色：

```javascript theme={null}
import { makeColors } from './make-colors.js'

const { theme } = makeColors({
  label: 'Paper',
  // surface-0 是背景，text-primary 是主要文本，text-muted 是浅淡文本
  light: {
    gray: { anchors: { 'surface-0': '#efe6d3', 'text-primary': '#2a241d', 'text-muted': '#6a5f50' } },
  },
  dark: {
    gray: { anchors: { 'surface-0': '#1f1a15', 'text-primary': '#f0e7d7', 'text-muted': '#aca08d' } },
  },
})

export function register(on) {
  on('session.start', async ($, e, next) => {
    await $.theme.set({ colors: theme })
    return next(e)
  })
}
```

要使用您自己的颜色，请将这些十六进制值替换为其他六位十六进制颜色。

**4. 检查颜色**

在 Code 选项卡中启动一个新的本地会话。使用示例中的值时，背景在浅色模式下为奶油色，在深色模式下为深棕色。如果没有任何变化，请参阅[修复缺失的 mod 颜色](#fix-missing-mod-colors-in-the-desktop-app)。

#### 为会话窗口的标题栏着色

要为[在独立窗口中](https://code.claude.com/docs/zh-CN/desktop.md#work-in-parallel-with-sessions)打开的会话的标题栏着色，请在 [`makeColors`](#write-a-colors-mod-yourself) 返回的浅色和深色颜色中添加一个名为 `bg-title-bar` 的六位十六进制颜色。这需要 [Claude Desktop v19.28495.1 或更高版本](https://code.claude.com/docs/zh-CN/desktop.md#check-your-version)。使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)时，标题栏颜色需要 v19.56994.1 或更高版本。

此示例在[自己编写颜色 mod](#write-a-colors-mod-yourself) 中的 `paper` mod 里将标题栏着色为蓝色。在该 mod 的 `register.js` 中，紧接在 `makeColors` 调用之后添加以下几行：

```javascript theme={null}
Object.assign(theme.inputs.light, { 'bg-title-bar': '#1d5fd1' })
Object.assign(theme.inputs.dark, { 'bg-title-bar': '#7fb0ff' })
```

启动一个新的本地会话，然后在独立窗口中打开它。标题栏会呈现淡蓝色，因为应用只使用了该颜色的一小部分。如果它仍为灰色，请参阅[修复缺失的 mod 颜色](#fix-missing-mod-colors-in-the-desktop-app)。

要覆盖 mod 的着色，请使用窗口标题栏中的 **Window options** 按钮选择一种颜色或不使用颜色。

### 修复 Desktop 应用中缺失的 mod 颜色

如果您在 [Claude Desktop v5.11492.5 或更早版本](https://code.claude.com/docs/zh-CN/desktop.md#check-your-version)中使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)而不是 Claude 账户，Code 选项卡会保留其自己的颜色，因此请跳过这些检查。否则，如果 mod 的颜色没有出现在 Code 选项卡中，或者颜色消失了，请检查以下原因：

* **版本过旧**：[更新 Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)，重启它，然后在 Code 选项卡中启动一个新的本地会话。如果该 mod 是由 Claude 编写的，请在那里再次请求。
* **mod 未加载**：如果该 mod 是由 Claude 编写的，请在[让 Claude 编写 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#ask-claude-for-a-mod) 中了解它何时加载。如果是您自己编写的，请将您的文件及其路径与[自己编写颜色 mod](#write-a-colors-mod-yourself) 进行比较。
* **主题被拒绝**：请让 Claude 运行该 mod 的 [`makeColors`](#write-a-colors-mod-yourself) 调用。如果该调用抛出错误，或者其 `problems` 列表中有以 `Desktop won't paint this theme` 开头的条目，请让 Claude 修复该主题。如果该 mod 是您安装的，请将 Claude 发现的问题发送给其作者。
* **另一个 `$.theme` 调用**：当会话中的任何 mod 调用 `$.theme.set` 或 `$.theme.clear()` 时，之前调用设置的颜色、[背景](#put-a-backdrop-behind-the-conversation)、[消息样式](#style-messages-in-the-desktop-app)和[声音](#add-sound-to-a-theme)都会消失。在您自己的 mod 中，请在同一个 `$.theme.set` 调用中传递主题的所有部分。一次只使用一个设置主题的 mod。

### 从 Desktop 应用中移除 mod 颜色

要从 Code 选项卡中移除 mod 的颜色，请先关闭该 mod。仍处于启用状态的 mod 可能会再次设置其颜色。

**1. 关闭 mod**

* **mod 由 Claude 编写**：将其目录移出 Claude 编写它时所在会话的 [mod 文件夹](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#ask-claude-for-a-mod)。
* **您将 mod 放在 `~/.claude/skills/` 下**：将其目录（例如 `~/.claude/skills/paper/`）移到 `~/.claude/skills/` 之外的位置。
* **您安装了该 mod**：在 Desktop 应用中，从 **Manage plugins** [停用或卸载其插件](https://code.claude.com/docs/zh-CN/desktop.md#install-plugins)。如果您看不到 **Manage plugins**，并且您已安装 [CLI](https://code.claude.com/docs/zh-CN/quickstart.md)，则可以[从 shell 停用或卸载市场插件](https://code.claude.com/docs/zh-CN/plugins/install.md#manage-plugins-from-your-shell)。

**2. 启动新会话**

在 Code 选项卡中启动一个新的本地会话。

**3. 移除仍保留的颜色**

如果颜色仍然存在，请从 Code 选项卡打开 **Settings**，并在其中搜索 `code appearance`。打开搜索结果，然后选择 **Remove colors**。

### 在 Desktop 应用中设置消息样式

要为 Desktop 应用 Code 选项卡中的消息设置专属的气泡、字体和文本大小，请编写一个使用 `style` 对象调用 `$.theme.set` 的 mod。这需要 Code 选项卡中的 Claude Code 为 v2.1.329 或更高版本，因此请先[在那里检查版本](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)。终端、VS Code 扩展和移动应用显示消息时不会应用该样式。

此 mod 为消息设置衬线字体，并将每条消息放入圆角气泡中。如果 `$.theme.set` 拒绝该样式，mod 会将错误写入会话记录：

```javascript theme={null}
const style = {
  Text: { fontFamily: ['serif'], fontSize: 15, lineHeight: 22 },
  // 圆角顺序依次为左上、右上、右下、左下
  UserMessage: { backgroundColor: '#1d5fd1', color: '#ffffff', radius: [18, 18, 4, 18], padding: 12 },
  AssistantMessage: { backgroundColor: '#e9e9ec', color: '#1c1c1f', radius: [18, 18, 18, 4], padding: 12 },
}

export function register(on) {
  on('session.start', async ($, e, next) => {
    try {
      await $.theme.set({ style })
    } catch (error) {
      $.ui.log(error.message)
    }
    return next(e)
  })
}
```

要试用此示例：

**1. 保存 mod**

将代码保存为 `~/.claude/skills/bubbles/hooks/register.js`。根据[自己编写 mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#write-a-mod-yourself)，将 `.claude-plugin/plugin.json` 和 `hooks/hooks.json` 保存到 `~/.claude/skills/bubbles/` 中，并在这两个文件中将 `first-mod` 改为 `bubbles`。

**2. 关闭其他主题 mod**

[关闭任何其他调用 `$.theme.set` 的 mod](#remove-mod-colors-from-the-desktop-app)，因为每次调用都会替换整个主题。要同时使用样式和颜色，请参阅[将样式与颜色或背景结合使用](#combine-a-style-with-colors-or-a-backdrop)。

**3. 检查样式**

在 Code 选项卡中启动一个新的本地会话并发送一条消息。您的消息会显示在蓝色气泡中，Claude 的回复显示在浅灰色气泡中，两者都使用衬线字体。如果没有任何变化，请参阅[修复缺失的消息样式](#fix-a-missing-message-style-in-the-desktop-app)。

要移除该样式，请将 `~/.claude/skills/bubbles/` 移出 `~/.claude/skills/` 并启动新会话。

#### 将样式与颜色或背景结合使用

要将消息样式与[颜色](#write-a-colors-mod-yourself)或[背景](#put-a-backdrop-behind-the-conversation)一起使用，请由一个 mod 在一次调用中传递所有这些内容，例如 `$.theme.set({ colors: theme, style })`。v2.1.329 之前的 Claude Code 版本会拒绝包含 `style` 或 [`sound`](#add-sound-to-a-theme) 的调用。要在这些版本上保留您的颜色和背景，请捕获该错误、记录它，然后在不带 `style` 和 `sound` 的情况下重复该调用。

#### 选择要设置样式的对话部分

您传递给 `$.theme.set` 的 `style` 对象中的每个键都指定对话的一个部分。

| 键 | 设置样式的对象 | 可设置的内容 |
| :- | :- | :- |
| `Text` | 您的消息和 Claude 回复中的文字，在 `UserMessage` 或 `AssistantMessage` 未设置同一属性时生效 | 文本属性 |
| `Heading` | Claude 回复中的标题，否则这些标题使用回复的字体 | 文本属性 |
| `UserMessage` | 您的消息 | 文本属性、框属性和 `rotate` |
| `AssistantMessage` | Claude 回复中的每个文本块 | 文本属性、框属性和 `rotate` |
| `ToolUse` | 工具调用的行 | `color`、`fontFamily` 和框属性 |

其他部分保留应用的外观，例如权限提示、Claude 在对话框中提出的问题、代码块和输入框。

以下标签显示了在由 [`bubbles` 示例](#style-messages-in-the-desktop-app)设置样式的对话中每个键的作用位置，该示例设置了 `Text`、`UserMessage` 和 `AssistantMessage`：

![Code 选项卡中的一段对话，带有指向其各部分的标签：UserMessage 指向蓝色气泡，AssistantMessage 指向两个浅灰色气泡，ToolUse 指向一个 Read 行，Heading 指向一个标题，Text 指向两种气泡中的文字。](https://mintcdn.com/claude-code/dPifexZooABIGKLL/images/mods-message-style-parts-light.png?fit=max\&auto=format\&n=dPifexZooABIGKLL\&q=85\&s=60af8bc72b3b56592bb57cf99e141f13)

请以点数表示尺寸，例如 `lineHeight: 22`。有关每个值的格式和范围，请参阅[适用于您所用版本的类型](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#get-the-types-for-your-build)中的 `ThemeStyle`。

* **文本属性**：`color`、`fontFamily`、`fontSize`、`fontWeight`、`italic`、`letterSpacing` 和 `lineHeight`。请将 `fontFamily` 写成只含一项的列表，例如 `['serif']`。该项必须是 `sans`、`serif`、`mono`、`cursive` 或 `code`，`$.theme.set` 会拒绝任何其他值。使用 `code` 表示应用的代码字体。
* **框属性**：`backgroundColor`、`radius`、`borderColor`、`borderWidth`、`shadow`、`fill`，以及 `padding` 或 `paddingTop` 等内边距。将阴影写成 `{ x: 0, y: 2, blur: 8, color: 'rgba(0, 0, 0, 0.15)' }`。使用 `fill` 在文本后方绘制渐变或矢量图形，例如 `{ gradient: { stops: ['#dbe8ff', '#c4d6f5'] } }`。
* **`rotate`**：消息倾斜的度数，范围为 `-3` 到 `3`

要让气泡有所变化，请将 `UserMessage` 或 `AssistantMessage` 设置为最多包含四个对象的列表。每条消息会获得其中一个对象（顺序不固定），并一直保留它。

#### 为浅色模式和深色模式设置消息颜色

要在浅色模式和深色模式下为消息设置不同的颜色，请将以下消息颜色添加到 [`makeColors`](#write-a-colors-mod-yourself) 返回的主题中的 `inputs.light` 和 `inputs.dark`：

* **您的消息**：`bg-user-message` 用于气泡，`text-user-message` 用于文本
* **Claude 的回复**：`bg-assistant-message` 用于气泡，`text-assistant-message` 用于文本

在将它们添加到传递 `style` 的 mod 之前，请从对应的 `UserMessage` 或 `AssistantMessage` 中移除 `color` 和 `backgroundColor`，因为这些属性优先于消息颜色。

此示例为[自己编写颜色 mod](#write-a-colors-mod-yourself) 中的 `paper` mod 设置您的消息颜色。在该 mod 的 `register.js` 中，将以下几行添加到 `makeColors` 调用和 `register` 函数之间：

```javascript theme={null}
Object.assign(theme.inputs.light, { 'bg-user-message': '#d9c4a0', 'text-user-message': '#2a241d' })
Object.assign(theme.inputs.dark, { 'bg-user-message': '#4a3a2b', 'text-user-message': '#f0e7d7' })
```

将 `paper` 放在 `~/.claude/skills/` 下，并将其他主题 mod（例如 `bubbles`）移出该目录。启动一个新的本地会话并发送一条消息。您的气泡在浅色模式下为棕褐色，在深色模式下为棕色。如果不是，请参阅[修复缺失的 mod 颜色](#fix-missing-mod-colors-in-the-desktop-app)和[修复缺失的消息样式](#fix-a-missing-message-style-in-the-desktop-app)。

#### 修复 Desktop 应用中缺失的消息样式

如果消息样式的全部或部分没有出现在 Code 选项卡中，请检查以下原因：

* **mod 未加载**：[找出 mod 不起作用的原因](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#find-out-why-a-mod-does-nothing)
* **调用被拒绝**：像[示例](#style-messages-in-the-desktop-app)那样捕获 `$.theme.set` 的错误并将其写入会话记录。如果错误包含 `theme.set does not know the attribute "style"`，请在显示该错误的应用中[更新 Claude Code](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#turn-mods-on-or-off)。如果错误指出了某个属性，例如 `style.Text.fontSize is a number of points, 11 to 28`，请更改该属性的值。
* **另一个 `$.theme` 调用**：如果会话中的任何 mod 调用 `$.theme.clear()`，或在不带您的 `style` 的情况下调用 `$.theme.set`，样式就会消失。在您自己的 mod 中，请[在一次调用中传递整个主题](#combine-a-style-with-colors-or-a-backdrop)。关闭任何其他设置主题的 mod。
* **对比度低**：当文本与其背景的对比度低于 3:1 时，该消息、标题或工具行会以应用自己的颜色显示。`$.theme.set` 不会报告错误。请选择差异更大的颜色，并同时检查浅色模式和深色模式。
* **背景**：在[背景](#put-a-backdrop-behind-the-conversation)之上，文本颜色只会在不透明或接近不透明的背景上显示。凡是为 `UserMessage`、`AssistantMessage` 和 `ToolUse` 的文本设置颜色的地方（包括通过 `Text` 或 `Heading` 设置），都请为它们设置不透明的 `backgroundColor`。
* **辅助功能设置**：在应用或操作系统中开启更高对比度时，消息显示时不会应用该样式。使用 OpenDyslexic 等辅助功能字体时，消息会保留该字体。要查看完整样式，请关闭这些设置。
* **未关闭的提示**：当屏幕上有权限提示或 Claude 的问题时，新样式会等待。回答后即可看到样式。

### 为主题添加声音

要为您的主题在 Desktop 应用的 Code 选项卡中添加背景声音和事件短音效，请将 `sound` 传递给 [`$.theme.set`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#mods-api-methods)。`sound` 需要 Code 选项卡中的 Claude Code 为 v2.1.329 或更高版本，因此请先[在那里检查版本](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)。终端、VS Code 扩展和移动应用不播放主题声音。

您将每个声音描述为由音调和噪声组成的多个层，无需音频文件，Desktop 应用会生成音频。

此 mod 设置深色模式，在背景中播放柔和的噪声，并在 Claude 完成一个轮次时播放三个铃声音符：

```javascript theme={null}
// 主题的其余部分，没有声音时仍然有效
const look = { overrideColorScheme: 'dark' }

const sound = {
  ambience: {
    // 带有 drone: true 的层会不间断地播放
    // 带有 scatter 的层会时不时播放
    // gain 表示层的音量，范围为 0 到 1
    layers: [{ wave: 'brown', drone: true, gain: 0.2 }],
  },
  cues: {
    done: {
      // step 是从一个音符到下一个音符的秒数
      layers: [{ wave: 'bell', notes: ['C5', 'E5', 'G5'], step: 0.15, gain: 0.3 }],
    },
  },
}

export function register(on) {
  on('session.start', async ($, e, next) => {
    try {
      await $.theme.set({ ...look, sound })
    } catch (error) {
      // A refused call sets nothing, so set the theme again without sound
      $.ui.log(error.message)
      await $.theme.set(look)
    }
    return next(e)
  })
}
```

有关其他波形、字段和范围，请参阅[适用于您所用版本的类型](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#get-the-types-for-your-build)中的 `ThemeSound`。要试听此示例：

**1. 启动会话**

将代码放入一个 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#write-a-mod-yourself) 中，并将该 mod 的目录保存到 [`~/.claude/skills/` 下](https://code.claude.com/docs/zh-CN/plugins/create#scaffold-a-plugin-that-loads-every-session)，使其在您启动会话时加载。在 Code 选项卡中，发送第一条消息以[启动本地会话](https://code.claude.com/docs/zh-CN/desktop.md#start-a-session)。如果会话的标题栏中没有出现扬声器按钮，请参阅[修复缺失的扬声器按钮](#fix-a-missing-speaker-button)。

**2. 开启主题声音**

如果扬声器按钮显示为划掉状态，请选择它。三个音符会播放一次，以确认声音已开启，随后噪声会逐渐淡入。

声音开启时，扬声器图标会变为蓝色：

![带有蓝色图标的扬声器按钮，右侧有一个菜单箭头。](https://mintcdn.com/claude-code/dPifexZooABIGKLL/images/mods-theme-sound-button.png?fit=max\&auto=format\&n=dPifexZooABIGKLL\&q=85\&s=f2f508f9795418eb8b3831331ed9e83c)

要更改音量或关闭噪声，请打开按钮旁边的菜单。

**3. 试听提示音**

再发送一条消息。Claude 完成时会播放这三个音符。

#### 每种主题声音的播放时机

在用户通过扬声器按钮开启之前，主题声音处于关闭状态。开启后，它会在该设备上的其他会话和主题中保持开启，直到用户将其关闭、退出登录或切换账户。请选择合适的 `gain`，以适应主题一加载就会听到声音的用户。

Desktop 应用会在以下时刻自行播放每个声音，mod 无法触发任何声音：

| 声音 | 播放时机 |
| :- | :- |
| `ambience` | 当会话窗口拥有焦点时。无输入 10 分钟后暂停，并在下一次输入时恢复。 |
| `cues.send` | 用户发送消息 |
| `cues.tool` | Claude 开始工具调用 |
| `cues.compact` | 对话被压缩 |
| `cues.done` | Claude 完成一个轮次，除非用户停止了它或将另一条消息加入了队列 |
| `cues.ask` | 出现权限提示或问题 |
| `cues.error` | 轮次以错误结束 |
| `cues.click` | 用户点击背景中没有消息、控件或面板覆盖的位置 |

当用户开启声音或选择音量时，还会听到一个提示音，即主题按以下顺序拥有的第一个提示音：`send`、`done`、`tool`、`compact`、`ask`、`error`。

在有未回答的提示时、语音进行期间以及窗口没有焦点时，表中的声音会播放得更少。要重新听到所有声音：

* **有权限提示或问题正在等待**：回答它。在此之前，只有 `cues.ask` 可以播放。
* **听写、语音通话或朗读回复正在进行**：结束它。在此之前，环境声和提示音都保持静音。
* **窗口没有焦点**：点击窗口。在此之前，只有 `cues.done` 可以播放。

#### 修复缺失的扬声器按钮

如果会话的标题栏中没有扬声器按钮，请检查您的版本、mod 是否已加载，以及会话中的 `$.theme` 调用：

* **版本过旧**：如果 Code 选项卡中的 `/status` 显示的版本早于 v2.1.329，请[更新 Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)并启动新的本地会话。在这些版本上，调用会失败并显示错误，例如 `theme.set does not know the attribute "sound"`。
* **mod 未加载**：按照[找出 mod 不起作用的原因](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#find-out-why-a-mod-does-nothing)操作。
* **值超出范围**：调用会失败，因此借助示例中的 `catch` 块，主题会在不带声音的情况下加载。在会话记录中找到示例记录的错误，并修复其中指出的字段，例如 `sound.cues.done.layers[0].gain is a number, 0 to 1`。
* **另一个 `$.theme` 调用**：当任何 mod 之后在不带 `sound` 的情况下调用 `$.theme.set`，或调用 `$.theme.clear()` 时，声音就会消失。按钮也会随之消失，除非应用正在为某个 [`$.audio.play` 片段](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot#an-audio-clip-doesnt-play)显示它。在您自己的 mod 中，请在与主题其余部分相同的调用中传递 `sound`。关闭任何其他设置主题的 mod。

## 从元素构建树

`ui.render` hook 返回的是一个元素树：对要绘制的内容的描述，由相互嵌套的框、文本和控件组成。

要获取元素，请在您的 hook 中调用 `$.ui.resolve(e)`，如 `const { Box, Text, Button } = $.ui.resolve(e)`。每个元素都是一个函数。您向它传递属性，并把放在其中的元素和字符串放在 `children` 中。

选择一个选项卡以查看每个最常用的元素以及终端如何绘制它：

> [tab] Text
>
> `Text` 绘制一个字符串，带有可选的样式，如 `bold` 和 `color`：
>
> ```javascript theme={null}
> Text({ children: ['This is the first tab.'] })
> ```
>
> ```text theme={null}
> This is the first tab.
> ```

> [tab] Box
>
> `Box` 排列其中的内容，在一行或一列中。这个把一个按钮和一行文本并排放在一起，相隔两列：
>
> ```javascript theme={null}
> Box({
>   flexDirection: 'row',
>   columnGap: 2,
>   children: [
>     Button({ key: 'more', label: 'Add one', onPress: addOne }),
>     Text({ children: ['Count: 0'] }),
>   ],
> })
> ```
>
> ```text theme={null}
> [ Add one ]  Count: 0
> ```

> [tab] Button
>
> `Button` 是用户可以按下的控件。它运行您的 `onPress` 回调。使用 `plain: true` 时，它没有括号并显示其快捷键：
>
> ```javascript theme={null}
> Button({ key: 'more', label: 'Add one', onPress: addOne })
> Button({ key: 'tab-one', label: 'One', hotkey: '1', plain: true, onPress: showTabOne })
> ```
>
> ```text theme={null}
> [ Add one ]
> 1: One
> ```

> [tab] Input
>
> `Input` 是一个文本字段。当用户按 Enter 时，它使用文本运行您的 `onSubmit` 回调：
>
> ```javascript theme={null}
> Input({
>   key: 'new-note',
>   label: 'Note',
>   placeholder: 'Type a note and press Enter',
>   value: '',
>   submitLabel: 'add',
>   onSubmit: addNote,
> })
> ```
>
> ```text theme={null}
> Note: Type a note and press Enter
> ```
>
> 将 `rows` 设为 2 或更大，即可获得[可容纳多行的字段](https://code.claude.com/docs/zh-CN/plugins/mods/gallery.md#input)。

[界面图库](https://code.claude.com/docs/zh-CN/plugins/mods/gallery.md)提供了大多数元素的示例和屏幕截图。此表列出了主要元素：

| 元素 | 它绘制什么 | 位置 |
| :- | :- | :- |
| `Box` | 一个 flex 容器。接受布局 prop，如 `flexDirection`、[`borderStyle`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#box-border-styles)、`width` 和 `overflowX`。`columnGap` 和 `padding` 等间距 prop 接受一个数字，或从 `'xs'` 到 `'xl'` 的[步长名称](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#box-spacing-steps)。`overflowX` 需要 Claude Code v2.1.326 或更高版本。 | 到处 |
| `Text` | 样式化文本。接受 `color`、`bold`、`dimColor`、`italic`、`wrap`、`maxLines` 以及 [`weight`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#text-typography) 等其他 prop。`color` 是主题键或颜色，如 `'red'`。`wrap` 是 `'wrap'`、`'truncate'`、`'truncate-start'`、`'truncate-middle'`、`'truncate-end'` 或 `'clip'` 等值。`maxLines` 和 `'clip'` 需要 Claude Code v2.1.326 或更高版本。 | 到处 |
| `Button` | 调用 `onPress` 的控件 | 到处 |
| `Link`, `Code`, `Markdown` | 带有 `href` 和可选 `label` 的链接、代码块和格式化为 Claude 回复方式的文本。`Markdown` 在 `text` 属性中而不是在 `children` 中获取其内容，当您传递 `onLinkPress` 时需要 `key`。 | 到处 |
| `Input`, `Select` | 文本字段和下拉列表 | 终端、桌面、VS Code |
| `Shader` | 在 `Svg` 之上[由 GPU 绘制的背景](#animate-a-backdrop-with-a-shader) | 桌面 |
| `Svg` | SVG 文档 | 桌面、VS Code |
| `Client` | 由您的第二个文件绘制的区域，用于动画和指针输入。该文件没有 mod API。它通过发布数据到达您的 hook，该数据作为 `ui.message` 事件到达。如果它加载、绘制或运行失败，您的 hook 会收到 [`ui.fault`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#interface) 事件。 | 终端、桌面 |
| `Raster` | [彩色单元格网格](#draw-a-grid-of-colored-cells) | 终端 |
| `Image` | [图片](https://code.claude.com/docs/zh-CN/plugins/mods/gallery.md#image-and-client)。在桌面应用中，需要 [Code 选项卡中](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)的 Claude Code 为 v2.1.337 或更高版本。 | 终端、桌面 |

> [!NOTE]
>
> 间距步长名称以及 `Text` 的 prop `size`、`weight`、`mono` 和 `tabular` 需要 Claude Code v2.1.299 或更高版本。在更早的版本中，使用其中任何一个的树都不会绘制。

如果您的模块是 `.tsx` 或 `.jsx` 文件，您可以将树写成 JSX。首先从 `$.ui.resolve(e)` 解构元素。

如果您的绘制没有显示，请检查其树中是否有元素不接受的 prop，或是否在不应有子项的位置放置了子项。返回此类树的 hook 会[失败](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#handle-a-hook-that-fails)，并且会出现一行 [`hook skipped` 行](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot#a-pane-or-band-is-empty)，指出您的 mod 以及该树违反的规则。对于窗格中带有名为 `bogusProp` 的 prop 的 `Text`，该行内容为：

```text theme={null}
my-mod: ui.render hook skipped: returned the wrong shape (a tree Pane refuses: Text prop "bogusProp" is not allowed)
```

### 桌面应用和 VS Code 中的 `Link`

在桌面应用和 VS Code 扩展中，除非 `Link` 的 `href` 满足以下要求，否则它会绘制为纯文本：

* **协议和主机**：`https:` URL，或 `http://localhost` URL，例如 `http://localhost:3000`
* **不含 `@`**：将路径或查询中的 `@` 写为 `%40`
* **写法**：与 `new URL(href).href` 返回的内容一致，主机后缺少的 `/` 除外。这排除了大写主机、空格以及 `https:` URL 上的 `:443`。

在终端中，这些要求不适用。

### 当 `Client` 失败时

在终端中，当 `Client` 运行的文件失败时，一行暗色文本（例如 `my-mod: Client client/spinner.js: boom`）会取代 `Client` 的位置，而您绘制的其余部分仍会显示。

如果您的 mod 处理 `ui.fault`，Claude Code 随后会[再次绘制该渲染位置](#when-claude-code-redraws-without-being-asked)。该事件需要 Claude Code v2.1.289 或更高版本。

### 绘制彩色单元格网格

对于热力图、迷你图或终端中的游戏板，绘制一个 `Raster`，而不是为每个单元格绘制一个 `Box`。`Raster` 接受 `key`、其大小（以 `columns` 和 `rows` 为单位）和 `cells`，后者是一个打包了所有单元格的 base64 字符串。每个单元格是三个数字：字符的代码点、其颜色和其背景颜色。颜色是十六进制的 24 位 RGB 值，例如 `0xc62828` 表示红色。值 `0x01000000` 比该范围大一，表示终端的默认值。

终端以外的应用没有 `Raster`，所以请检查 `e.surface` 并在那里绘制文本。此窗格主体绘制一个三乘二的热力图：

```javascript theme={null}
// 表示"使用终端的默认颜色"的值
const DEFAULT_COLOR = 0x01000000

// 将 [character, color] 对的行打包到 Raster 接受的一个字符串中
// 一个单元格是三个数字：字符的代码点、其颜色和其背景
function cellsOf(rows) {
  const numbers = rows.flat().flatMap(([char, color]) => [char.codePointAt(0), color, DEFAULT_COLOR])
  return new Uint8Array(Uint32Array.from(numbers).buffer).toBase64()
}

on('ui.render', { component: 'Pane' }, async ($, e, next) => {
  // 仅在使用 id 'heat' 打开的窗格中绘制
  if (e.requestId !== 'heat') return next(e)
  const { Box, Text, Raster } = $.ui.resolve(e)
  // 三个单元格的两行，每个都是一个块字符及其颜色
  const rows = [
    [['█', 0x2e7d32], ['█', 0xf9a825], ['█', 0xc62828]],
    [['█', 0x2e7d32], ['█', 0x2e7d32], ['█', 0xf9a825]],
  ]
  if (e.surface !== 'terminal') {
    return Text({ children: ['The heat map needs the terminal.'] })
  }
  return Box({
    flexDirection: 'column',
    children: [Raster({ key: 'grid', columns: 3, rows: 2, cells: cellsOf(rows) })],
  })
})
```

在终端中，窗格显示网格：

![终端中的一个窗格，包含一个小的彩色块网格，两行三列。顶行是绿色、琥珀色和红色。底行是绿色、绿色和琥珀色。](https://mintcdn.com/claude-code/dgiVO_Od1X1faduV/images/mods-heat-map.svg?fit=max\&auto=format\&n=dgiVO_Od1X1faduV\&q=85\&s=b91bcce3bad74bc851149133d4acc5d5)

`rows` 数组是您要更改的部分，`cellsOf` 将其转换为打包的字符串。hook 仅在 `id` 为 `heat` 的窗格中绘制，所以请从命令中使用 `$.ui.open({ id: 'heat' })` 打开一个，如 [`hello-tabs` 示例](#build-a-pane-with-tabs) 打开其窗格。

每个字符必须是一个单元格宽。要动画化已经在屏幕上的 `Raster`，请使用窗格的 `id` 作为 `requestId`、`Raster` 的 `key`、相同的大小和新单元格调用 `$.ui.blit`。对于此示例，这是 `$.ui.blit({ requestId: 'heat', key: 'grid', columns: 3, rows: 2, cells: cellsOf(newRows) })`。它重新绘制该一个元素，而不再次运行您的 `ui.render` hook。

## 响应按键和输入

当用户按下您的 mod 绘制的按钮、在字段中输入或从列表中选择时，Claude Code 调用该控件的回调，它在您的模块中运行。每个控件接受其自己的回调：

* **`Button`**：接受 `onPress(e)`，其中 `e.surface` 是按键来自的应用
* **`Input`**：接受 `onSubmit(value)` 和 `onInput(value)`
* **`Select`**：接受 `onSelect(value)`，其选项在 `options` 中，这是一个至少包含一个选项且值唯一的列表，例如 `[{ value: 'sm', label: 'Small' }, { value: 'lg', label: 'Large' }]`

### 哪些控件需要 `key`

请为每个 `Input` 和 `Select` 指定一个 `key` prop，例如 `key: 'size'`。当 `Button` 具有 `label` prop 或单个字符串子元素时，可以不指定 `key`。此时其键为 `label` 的值或该字符串。

测试和其他 mod 通过键来识别控件：

* **测试**：[测试](https://code.claude.com/docs/zh-CN/plugins/mods/test.md#test-a-drawing)通过键按下控件或向其输入。
* **其他 mod**：Claude Code 在运行控件的回调之前，会触发 [`ui.press`、`ui.input` 或 `ui.select`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#interface)，并在 `e.element` 中带上控件的键。另一个 mod 的 hook 也可以[针对该事件运行](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#hook-other-mods-drawings-and-controls)。该 hook 能看到用户输入到您的 `Input` 中的内容，可以更改该文本或阻止您的回调运行。mod API 没有为该 mod 提供按下您的按钮的方法。

如果消息显示 `needs a key` 或 `is drawn twice`，请[根据该消息查找原因](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#needs-a-key)。

### 键盘焦点和快捷键

用户按下一个键，Claude Code 决定它属于您的哪个控件，然后该控件的回调运行。除了[条带上的数字快捷键或 `action` 绑定](https://code.claude.com/docs/zh-CN/plugins/mods/reference#look-up)，这仅在您的窗格或条带拥有键盘焦点时发生。

在 [VS Code 扩展](#draw-in-the-vs-code-extension)中，按钮没有快捷键：用户点击按钮或在按钮上按 Enter，并在字段中输入。

#### 窗格如何获得键盘焦点

窗格在以下情况下获得键盘焦点：

* 您的 mod 从命令或按键使用 `focus: true` 打开它
* 用户按 Ctrl+X 然后按 Tab
* 用户点击它，这在终端中需要[全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md)

Claude Code 仅在输入框为空且没有其他内容拥有键盘焦点时授予 `focus: true`。在用户输入时打开的窗格不会获取其按键。

#### 每个键做什么

此表列出了当您的窗格或条带拥有键盘焦点时每个键做什么：

| 键 | 它做什么 |
| :- | :- |
| Tab | 移动到下一个控件 |
| 上和下 | 在绘制内容能完整显示时在控件之间移动。当窗格或条带的行数超过它可以显示的行数时，它们会滚动它。在终端中的 `Input` 中，它们会[在字段的各行之间移动](https://code.claude.com/docs/zh-CN/plugins/mods/gallery.md#input)，并在位于字段的第一行或最后一行时移动到其前一个或后一个控件。 |
| Enter | 按下获得焦点的 `Button`、提交获得焦点的 `Input` 或在 `Select` 中选择 |
| 按钮的快捷键 | 按下该按钮。当 `Input` 拥有焦点时，每个可打印键都进入字段。 |
| Page Up、Page Down、Home 和 End | 当您的窗格或条带的行数超过它可以显示的行数时，滚动它 |
| Ctrl+X 然后按方向键 | 调整您的窗格大小。左或上为其提供更多空间，右或下将空间让回。位于会话记录旁边的窗格最多加宽到终端宽度的 45%。 |
| Ctrl+X 然后按 X | 关闭您的窗格，即使其某个字段拥有焦点 |
| Ctrl+X 然后按 Ctrl+A | 当有 mod 在条带中绘制时，将[条带折叠](#when-the-user-collapses-the-band)为一行，或再次展开它。这些按键在输入框拥有焦点时同样有效。 |
| Esc | 将键盘焦点返回到输入框。使用 `closeOnEscape: true` 时，它还会关闭窗格。 |

#### 设置快捷键和初始焦点

* **`hotkey`**：要让用户用一个键按下 `Button`，请为它指定一个 `hotkey`，值为一个数字或一个小写字母，如 `hotkey: 'a'`
* **`autoFocus`**：要选择窗格打开时哪个控件拥有焦点，请向它添加 `autoFocus: true`。在 [VS Code 扩展](#draw-in-the-vs-code-extension)中，`autoFocus` 不起作用：控件的绘制方式与省略它时相同，您无需做任何更改。该 prop 只接受 `true`，因此请在其他控件上省略它。

快捷键的显示方式取决于按钮和应用：

| 按钮 | 在终端中 | 在桌面应用中 | 在 VS Code 扩展中 |
| :- | :- | :- | :- |
| 带括号（默认） | `[ Add one ]`，不显示快捷键 | 标签旁边有一个小键；如果按钮有[子元素](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#button-children)，则在子元素旁边 | 标签，快捷键不起作用 |
| 使用 `plain: true` | `1: One` | 标签旁边有一个小键；如果按钮有子元素，则在子元素旁边 | 标签，快捷键不起作用 |

在终端中，请在带括号按钮的标签中写明按键，或使用 `plain: true`，以便用户知道要按什么。[类型声明](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#look-up)包含其他 `Button` 规则：`action`、条带上的数字快捷键，以及同一快捷键上的两个按钮。

#### 用户折叠条带时

在终端中，当有 mod 在条带中绘制时，用户可以将条带折叠为一行，使其不再碍事：

* **点击 `[-]`**：条带展开时，Claude Code 在其第一行的右端绘制此标记。在[全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md)中，用户点击它即可折叠条带。
* **按 Ctrl+X 然后按 Ctrl+A**：无论是输入框、条带还是窗格拥有键盘焦点，此操作都有效。用户可以通过 `abovePrompt:toggle` 操作为其[绑定其他按键](https://code.claude.com/docs/zh-CN/keybindings.md#above-prompt-actions)。

折叠的条带会隐藏 mod 在其中绘制的所有内容，改为显示一个暗色行，该行按用户的绑定方式列出展开条带的按键：

```text theme={null}
▸ plugin panel hidden · ctrl+x ctrl+a or click to show
```

相同的按键，或在全屏渲染中点击该行，可以再次展开条带。在此之前，任何方式都无法按下其中的按钮。如果用户折叠条带时条带拥有键盘焦点，焦点会返回到输入框，并且在条带折叠期间，Ctrl+X 然后按 Tab 会跳过条带。

条带会保持折叠状态直到用户展开它，即使在 `/clear` 之后也是如此，并会在下次启动 Claude Code 时重新展开。您的 mod 无法展开它。请不要让条带成为您的 mod 显示需要用户回应的内容的唯一位置。若要仅在条带折叠期间在其他位置显示这些内容，请在您的 `ui.render` hook 中读取 `e.props.isCollapsed`，该 hook 会继续运行。`isCollapsed` 需要 Claude Code v2.1.321 或更高版本。

### 获取输入的文本并为每个项目绘制一行

许多窗格是一个文本字段，下面有一个列表。本部分中的示例是一个笔记窗格：输入一条笔记并按 Enter 添加它，每条笔记都有一个用于删除它的 `x` 按钮。添加两条笔记后，终端这样绘制窗格：

```text theme={null}
╭────────────────────────────────────────────────────────✕─╮
│ Note: Type a note and press Enter ⏎ add                  │
│ x buy milk │
│ x call bob │
╰──────────────────────────────────────────────────────────╯
```

顶部边框上的 `✕` 是 Claude Code 自己用于关闭窗格的标记。

示例使用以下技术：

* **获取输入的文本**：当用户按 Enter 时，`Input` 使用字段的文本调用 `onSubmit(value)`，并在每次更改时调用 `onInput(value)`
* **绘制列表**：将您的数据映射为每项一行，并为每行的按钮指定其自己的 `key`

此 hook 绘制窗格的内容：

```javascript theme={null}
// 窗格绘制的列表
let notes = []

on('ui.render', { component: 'Pane' }, async ($, e, next) => {
  // 仅在使用 id 'notes' 打开的窗格中绘制
  if (e.requestId !== 'notes') return next(e)
  const { Box, Text, Button, Input } = $.ui.resolve(e)
  const redraw = () => $.ui.invalidate('ui.render')

  return Box({
    flexDirection: 'column',
    children: [
      Input({
        key: 'new-note',
        label: 'Note',
        placeholder: 'Type a note and press Enter',
        // 字段初始的文本
        value: '',
        submitLabel: 'add',
        autoFocus: true,
        // 在字段中按 Enter 时运行
        onSubmit: async (value) => {
          // 忽略空行
          if (!value.trim()) return
          notes = [...notes, value.trim()]
          redraw()
          await $.store.set('notes', notes)
        },
      }),
      // 每条笔记一行：一个删除按钮，然后是笔记的文本
      ...notes.map((note, i) =>
        Box({
          flexDirection: 'row',
          columnGap: 1,
          children: [
            Button({
              // 独有的键，以便区分每行的按钮
              key: 'delete-' + i,
              label: 'x',
              plain: true,
              onPress: async () => {
                notes = notes.filter((_, j) => j !== i)
                redraw()
                await $.store.set('notes', notes)
              },
            }),
            Text({ children: [note] }),
          ],
        }),
      ),
    ],
  })
})
```

在该窗格中，您可以添加和删除笔记：

* **添加笔记**：输入一行并按 Enter。该行显示为新行，字段清空。
* **删除笔记**：按 Tab 直到笔记的 `x` 按钮获得焦点，然后按 Enter。`x` 是按钮的标签，不是快捷键，因此输入该字母不会按下它。

每次更改都遵循与 `hello-tabs` 相同的渲染周期：回调更改 `notes`，调用 `redraw`，并将列表保存到 `$.store`。如果您的 hook 在用户输入笔记时再次绘制窗格，只要 hook 每次传入相同的 `value`，字段就会保留用户的文本。要用您自己的文本替换用户的文本，请传入不同的 `value`。

示例保存笔记但不加载它们。要在下一个本地会话中恢复它们，请在 `session.start` hook 中读取它们，就像 `hello-tabs` 读取 `count` 的方式一样。

以下属性组成字段的这一行，`Note: Type a note and press Enter ⏎ add`：

| 属性 | 在示例中 | 它是什么 |
| :- | :- | :- |
| `label` | `Note` | 字段前的文本。终端在其后绘制 `: `。 |
| `placeholder` | `Type a note and press Enter` | 当字段为空时显示的暗色文本 |
| `value` | `''` | 字段初始的文本。此处为空，因此显示占位文本。 |
| `submitLabel` | `add` | `⏎` 后的单词，说明 Enter 做什么 |

提交 `Input` 不会启动轮次，除非您的回调调用 [`$.prompt.submit`](https://code.claude.com/docs/zh-CN/plugins/mods/api#start-a-turn-from-a-background-job)。

## 重绘渲染位置

绘制是一个快照：它显示您的 `ui.render` hook 上次运行时返回的内容。要显示新内容，hook 必须再次运行。Claude Code 会针对某些更改再次运行它，其余情况则由您的 mod 发起请求。

### 当 Claude Code 在不被要求时重绘

当渲染位置的 prop 更改或终端的宽度更改时，Claude Code 会再次运行您的 `ui.render` hook。当该位置中的某个 `Client` 失败且您的 mod 处理 [`ui.fault`](#when-a-client-fails) 时，Claude Code 会在您的 `ui.fault` hook 返回后再运行一次该 hook，以便您的 `ui.render` hook 可以省略该 `Client`。它不会按计时器运行 hook，也无法判断您的模块中的变量何时更改。

### 当您的数据更改时重绘

要在您自己的数据更改后再次绘制您的渲染位置，请调用 `$.ui.invalidate('ui.render')`。此窗格统计按键次数。按钮的回调更改 `count`，然后请求重绘：

```javascript theme={null}
let count = 0

on('ui.render', { component: 'Pane' }, async ($, e, next) => {
  if (e.requestId !== 'counter') return next(e)
  const { Box, Text, Button } = $.ui.resolve(e)
  return Box({
    flexDirection: 'row',
    columnGap: 2,
    children: [
      Button({
        key: 'more',
        label: 'Add one',
        onPress: () => {
          count += 1
          // 数据更改了，所以要求 Claude Code 再次绘制窗格
          $.ui.invalidate('ui.render')
        },
      }),
      Text({ children: ['Count: ' + count] }),
    ],
  })
})
```

每次按键都会使窗格中的数字增加。[`hello-tabs` 示例](#build-a-pane-with-tabs) 将相同的调用包装在其 `redraw` 函数中。

您在 [`$.state`](#keep-a-value-in-\$-state) 中保存的值不需要此调用，因为写入值会重绘读取它的渲染位置。

### 按计时器重绘

要使时钟、倒计时或来自会话外部的值保持最新，请按计划重绘。在模块的 `session.start` hook 中启动计时器。如果模块已经有一个该 hook（如 `hello-tabs`），请将 [`$.clock.every`](https://code.claude.com/docs/zh-CN/plugins/mods/api#run-work-in-the-background) 这一行添加到其中：

```javascript theme={null}
on('session.start', async ($, e, next) => {
  // 每 1000 毫秒，要求 Claude Code 再次绘制您的渲染位置
  $.clock.every(1000, () => $.ui.invalidate('ui.render'))
  return next(e)
})
```

Claude Code 现在每秒运行您的 `ui.render` hook 一次。模块重新加载后计时器停止，模块的新实例会启动其自己的计时器。

### 渲染位置可以重绘的频率

Claude Code 会限制渲染位置的重绘频率，因此您的 mod 可以在数据每次更改时调用 `$.ui.invalidate`。有关每个位置可以重绘的频率，请参阅[限制表](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#limits)。

快于该限制的调用会被合并为一次重绘。该重绘只运行您的 hook 一次，hook 读取的是您的数据在那一刻的状态，因此显示的是最新值，而中间的值不会显示。动画的运行速度无法超过该限制。

## 保持状态

mod 将值保存在何处，决定了该值持续多长时间：直到模块重新加载、直到会话结束，或从一个会话持续到下一个会话。根据值需要持续的时长进行选择：

| 在其中保存 | 它持续到 | 用于 |
| :- | :- | :- |
| 模块级变量 | 模块重新加载，例如在开发期间编辑模块时 | 您可以丢失的值，如 `hello-tabs` mod 中的 `tab` 变量 |
| `$.state` | 会话结束，或用户运行 `/clear`、`/resume` 或 `/branch` | 绘制依赖的值，应该在重新加载后存活 |
| `$.store` | 您的 mod 删除它，或没有会话在 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays) 内读取或写入存储。在 Anthropic 托管的云端会话中，[值可能会更早丢失](#store-in-cloud-sessions)。 | 设置、历史记录、用户期望下次找到的任何内容 |

`$.store` 是一个键值存储，保存为您的插件自己的 JSON 文件，位于 `~/.claude/plugins/store/` 下。`$.store.get(key)` 解析为值或 `undefined`，`$.store.set(key, value)` 接受任何 JSON 值。

### 在云端会话中处理缺失的 `$.store` 值

在 Anthropic 托管的[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)中，Claude Code 将 `$.store` 保存在会话的 VM 上，因此对于您的 mod 仅在另一台机器或 VM 上保存的键，`$.store.get` 会解析为 `undefined`。请为每个值提供默认值，例如 `(await $.store.get('count')) ?? 0`，以应对如下情况：

* **用户启动新的云端会话**：它在开始时不包含先前本地会话或云端会话保存的值
* **用户在会话的 VM 被[回收](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#environment-expired)后重新打开该会话**：它在新的 VM 上运行，不包含它自己保存的值

### 在 `$.state` 中保存值

`$.state` 在会话期间保存值，并为您重绘。它是反应式状态：读取值的 `ui.render` hook 会订阅该值，因此每次您写入该值时，Claude Code 都会重绘该渲染位置，您无需调用 `$.ui.invalidate`。`$.state` 中的值也会在模块重新加载后存活，而变量不会。

要设置它，请声明您的值，将您的清单指向该声明，然后定义和使用每个值。示例将 `count` 从 `hello-tabs` 移到 `$.state`。

#### 声明值

在类型声明文件中声明值。外层键是您的插件的名称，其下的每个条目是一个值及其类型。将其保存为 `hello-tabs/types/index.d.ts`：

```typescript hello-tabs/types/index.d.ts theme={null}
declare module 'claude-code' {
  interface PluginState {
    'hello-tabs': {
      tab: 'one' | 'two'
      count: number
    }
  }
}
```

#### 将清单指向声明

要让 `claude plugin validate` 根据该文件检查您的代码，请向清单添加 `types` 字段及其路径：

```json hello-tabs/.claude-plugin/plugin.json theme={null}
{
  "name": "hello-tabs",
  "version": "0.1.0",
  "description": "Opens a pane with two tabs and a counter",
  "author": { "name": "Your Name" },
  "types": "./types/index.d.ts"
}
```

#### 定义、读取和写入值

在您的模块中，定义每个值及其默认值，在绘制时读取它，并从回调中写入它。`atom` 命名值及其默认值，`read` 返回它，`update` 写入它。这三个帮助程序会为您调用 `$.state.get` 和 `$.state.set`：

```javascript theme={null}
import { atom, read, update } from 'claude-code'

// 在模块顶部：命名值并给出其默认值
const count = atom({ plugin: 'hello-tabs', key: 'count' }, 0)

// 在 ui.render hook 中：读取值以绘制它
const n = await read($, count)

// 在按钮中：从旧值写入新值
onPress: () => update($, count, (value) => value + 1)
```

因为 `ui.render` hook 读取了 `count`，所以每次按钮写入它时，Claude Code 都会再次运行该 hook。

以下规则适用于代码：

* **将 `plugin` 和 `key` 写成字面字符串**：`claude plugin validate` 从您的源代码中读取它们
* **将每个 `atom` 调用的结果保存在 `const` 中**：如果您用 `let` 声明 `count`，验证失败，出现 `takes a source the scan can read`
* **在类型声明文件中声明每个值**：否则验证失败，出现 `hello-tabs.count is not declared`
* **从回调或另一个事件的 hook 中写入**：`ui.render` hook 可以读取状态，但不能写入它，因此请从 `onPress`、`onSubmit` 或另一个事件的 hook 中写入

#### 更改 `hello-tabs` 以使用 `$.state`

要将 `hello-tabs` 中的 `count` 移到 `$.state`，请更改使用它的每一行：

* **在模块顶部**：添加 `import` 行，并用 `atom` 行替换 `let count = 0`
* **在 `ui.render` hook 中**：在 `tabButton` 之前添加 `read` 行，并在 `Text` 中绘制 `'Count: ' + n`
* **在 Add one 按钮中**：用[从多个会话保存](#save-from-more-than-one-session)中的 `onPress` 替换 `onPress`，它在写入计数的同时也会保存计数
* **在 `session.start` hook 中**：用[在 `/clear` 后再次加载保存的值](#load-a-saved-value-again-after-clear)中的 `loadCount` 调用替换读取 `saved` 的两行

为选项卡按钮保留 `redraw`，因为 `tab` 仍然是一个变量。

### 在 `/clear` 后再次加载保存的值

如果您的 mod 在 `session.start` 事件时将 `$.store` 值复制到 `$.state`，请在 [`classic.SessionStart`](https://code.claude.com/docs/zh-CN/plugins/mods/events#hook-the-settings-hook-events) hook 中再次复制该值。`/clear`、`/resume` 和 `/branch` 命令会将 `$.state` 值重置为其默认值，并触发 `classic.SessionStart` 事件。如果您省略该 hook，您的绘制会显示默认值，而保存 `$.state` 值的回调会覆盖您存储的内容。

此代码从两个 hook 加载 `count`。它基于 `hello-tabs` 的 `$.state` 版本，其中 `count` 是原子，`update` 已被导入。将 `loadCount` 放在 `register` 上方，并将 `loadCount` 调用添加到您已有的 `session.start` hook。`classic.SessionStart` 也会在启动时和压缩后触发，而这些不会重置 `$.state`，因此对 `source` 的过滤将该 hook 限定于这三种重置：

```javascript theme={null}
// 将保存的计数从 $.store 复制到 $.state，如果没有保存任何内容则为 0
async function loadCount($) {
  const saved = Number((await $.store.get('count')) ?? 0)
  await update($, count, () => saved)
}

// 在您的第一个提示词之前运行，以及重新加载后再次运行
on('session.start', async ($, e, next) => {
  await loadCount($)
  return next(e)
})

// 在 /clear、/resume 和 /branch 后再次运行，/branch 报告为 fork
on('classic.SessionStart', { source: ['clear', 'resume', 'fork'] }, async ($, e, next) => {
  await loadCount($)
  return next(e)
})
```

两个 hook 就位后，窗格在 `/clear` 后显示保存的计数，而不是 `0`，并且下一次按下 **Add one** 会在保存的计数上累加。

`loadCount` 会用存储的值覆盖 `$.state` 中的值，并且每次模块重新加载时 `session.start` 都会再次触发。为了防止存储落后，请在每次更改时保存，就像 **Add one** 按钮所做的那样。

要在不启动会话的情况下检查重新加载，请[在 `/clear` 后测试绘制](https://code.claude.com/docs/zh-CN/plugins/mods/test#test-a-drawing-after-clear)。

### 从多个会话保存

您机器上运行您的 mod 的本地会话共享一个 `$.store`。`get` 后跟 `set` 不是原子的。当两个会话各自读取值、更改它并写回时，它们会发生竞争，第二次写入会替换第一次。

要降低写入丢失的可能性，请执行以下操作：

* **给每个项目其自己的键**：`set` 仅更改其自己的键，所以写入不同键的会话不会相互覆盖
* **在写入前立即再次读取**：对于多个会话更改的值，在回调中 `get` 该键，并从该值构建新值，而不是从您在 `session.start` 加载的副本构建。如果另一个会话的写入落在您的 `get` 和 `set` 之间，它仍然会丢失。

此按钮在存储当前保存的值上加一，然后更新绘制：

```javascript theme={null}
onPress: async () => {
  // 读取存储当前保存的内容，另一个会话可能已更改它
  const saved = Number((await $.store.get('count')) ?? 0)
  // 保存新计数，然后显示它
  await $.store.set('count', saved + 1)
  await update($, count, () => saved + 1)
}
```

如果自此会话启动以来，第二个会话已按下其自己的按钮三次，那么此次按下所显示并保存的计数会包含这三次。

## 后续步骤

* [对事件做出反应](https://code.claude.com/docs/zh-CN/plugins/mods/events.md)：从工具调用和轮次提供你的绘制
* [使用 mod API](https://code.claude.com/docs/zh-CN/plugins/mods/api.md)：从计时器和模型调用提供你的绘制
* [测试绘制](https://code.claude.com/docs/zh-CN/plugins/mods/test.md#test-a-drawing)：从测试按下你的按钮，在多个表面上
* [mod 参考](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md)：在哪里查找 prop、每个渲染位置由哪个应用绘制，以及各项限制
