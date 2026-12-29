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

# 创建一个 mod

> 让 Claude 从描述中编写一个 Claude Code mod，或者自己编写一个来计算工具调用并添加命令。学习重新加载和验证循环。

Mod 是一个 Claude Code [插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)，具有一个入口文件，称为 hook 模块：一个 JavaScript 或 TypeScript 文件，其函数在事件发生时由 Claude Code 调用。创建方式如下：

* **让 Claude 编写它**：在 Claude Code 会话中[描述你想要的内容](#ask-claude-for-a-mod)
* **自己编写**：[按照教程](#write-a-mod-yourself)学习 mod 代码的工作原理。你不需要 Node.js、打包工具或构建步骤，因为 Claude Code 直接加载 `.js` 和 `.ts` 文件。

如果你还没有决定 mod 是否是合适的工具，请先阅读[概述中的比较](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#compare-mods-settings-hooks-skills-and-mcp-servers)。

> [!NOTE]
>
> 请使用 Claude Code v2.1.287 或更高版本。在 shell 中运行 `claude --version` 进行检查。要查看 mod 是否可以为您加载，请参阅[检查 mod 是否可以加载](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#check-whether-mods-can-load)。

## 让 Claude 为你编写一个 mod

在交互式 Claude Code 会话中描述您想要的 mod，Claude 会使用内置的 `plugin-authoring` [skill](https://code.claude.com/docs/zh-CN/skills.md) 编写它。当您请求 mod 时，Claude 可以加载该 skill，您也可以在 Claude Code 提示符处运行 `/plugin-authoring` 来自行加载它。

在 `auto` 和 `bypassPermissions` [权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)下，Claude Code [可以不经询问就加载 mod](#sessions-that-skip-the-approval)。如果希望先被询问，请在 `default` 或 `acceptEdits` 模式下启动新会话，或者在请求该会话的第一个 mod 之前[切换](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)到这两种模式之一。在[某些会话](#sessions-that-cant-load)中，mod 无法加载。

**1. 描述 mod**

用您自己的话请求 mod，例如 `make a mod that shows the current git branch above the prompt`。

Claude 在会话的 mods 文件夹中的单独目录中编写 mod，该文件夹是 `~/.claude/dev-mods/` 后跟会话的 ID。mod 的完整路径看起来像 `~/.claude/dev-mods/3f2a9c1e-5b7d-4e8a-9c21-6d0f4b8a7e13/git-branch/`。

**2. 批准 mod 的文件**

在 `default` 和 `acceptEdits` 模式下，请在 Claude 创建 mod 的每个文件之前批准该文件。Claude Code 之所以询问，是因为 mods 文件夹是一个[受保护的路径](https://code.claude.com/docs/zh-CN/permission-modes.md#protected-paths)。

**3. 启用 mod**

如果 Claude Code 询问是否启用 Claude 在此会话中编写的 mod，请选择一个答案：

* **Turn them on**：启用热重新加载。mod 会在轮次结束时加载，并在每个更改其代码的轮次之后重新加载。您的答案在整个会话中有效，包括在您恢复会话之后。
* **Not now**：mod 会在该会话下次启动时[不经询问就加载](#sessions-that-skip-the-approval)

**4. 检查 mod 是否已加载**

在 Claude Code 提示符处运行 `/plugin`，然后按 Tab 直到选中 **Installed** 选项卡。它列出了 mod，你可以在那里关闭它。

**5. 尝试 mod**

如果您在第一步中请求的是 git 分支 mod，请在输入框上方查找当前分支名称。要调整 mod，请告诉 Claude 需要更改什么。

如果会话记录中以该 mod 名称开头的某一行显示[更改未加载](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#this-mods-change-didnt-load)，请让 Claude 进行修复。将该行粘贴到您的消息中，以便 Claude 能看到它。

### 在其他会话中使用 mod

Claude 编写的 mod 仅在创建它的会话中加载，一旦 Claude Code 的会话比 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays) 更旧，它就会删除该会话的 mods 文件夹。要保留 mod，请将其目录从 mods 文件夹复制到你自己的位置，例如 `~/mods/git-branch`。然后选择如何加载它：

* **在你启动的会话中**：在你的 shell 中，运行 `claude --plugin-dir ~/mods/git-branch`
* **对于其他人**：[将其添加到市场](#share-your-mod)，以便他们可以安装它

### 不经询问就加载 mod 的会话

在 `auto` 和 `bypassPermissions` 模式下，Claude Code 可以不经询问就启用热重新加载，mod 会在轮次结束时加载。

当您恢复会话时（无论是以交互方式还是使用 `claude -p`），其 mods 文件夹中已有的 mod [可以](#sessions-that-cant-load)不经询问就加载。要在恢复时阻止某个 mod 加载，请删除其目录。

### Claude 编写的 mod 无法加载的会话

在以下情况下，Claude 编写的 mod 不会加载，Claude Code 也不会询问是否加载它：

* **没有人可以批准**：会话处于 [`dontAsk` 模式](https://code.claude.com/docs/zh-CN/permission-modes#allow-only-pre-approved-tools-with-dontask-mode)，或者是在会先询问的模式下编写该 mod 的 `claude -p` 运行
* **工作区不受信任的交互式会话**：您尚未接受该目录的信任提示
* **mod 已被禁用**：您使用 `--safe-mode` 或 `--bare` 启动，您设置了 `disableAllHooks`，或者您组织的[托管设置阻止了它](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md#choose-how-much-to-allow)

## 自己编写一个 mod

在本教程中，你构建一个名为 `first-mod` 的 mod，它计算 Claude 进行的工具调用，在 Claude 工作时在加载指示器旁边显示计数，并添加一个 `/tally` 命令来打印它。然后你读取 Claude Code 在你的 mod 旁边写入的类型声明，并运行 `claude plugin validate`。它们一起向你展示你的版本提供的事件和方法，以及 Claude Code 从你的代码中读取的内容。

这个录制显示了完成的 mod。加载指示器计算工具调用，`/tally` 打印计数，对代码的编辑在会话运行时生效：

<video autoPlay muted loop playsInline controls src="https://mintcdn.com/claude-code/dgiVO_Od1X1faduV/images/mods-first-mod-light.mp4?fit=max&auto=format&n=dgiVO_Od1X1faduV&q=85&s=eb561134afa90375777408453ba51c77" aria-label="在 Claude Code 会话中，输入并发送提示词“list the files here and read the README”。加载指示器显示“Thinking · tool calls: 1”，计数随着 Claude 工作而增加。/tally 命令打印“first-mod: Claude has made 3 tool calls since this mod loaded”。有一行显示 first-mod 已重新加载，并列出它的四个 hook。发送下一条提示词时，加载指示器显示“Thinking · tools used: 1”。" />

你编写三个文件：

```text theme={null}
first-mod/
├── .claude-plugin/
│   └── plugin.json
└── hooks/
    ├── hooks.json
    └── register.js
```

* **`plugin.json`**：插件的[清单](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md)
* **`hooks.json`**：[指向你的代码文件](https://code.claude.com/docs/zh-CN/plugins/mods/reference.md#files)
* **`register.js`**：你的代码，称为 hook 模块

**1. 创建插件目录**

创建保存文件的两个目录：

> [tab] Bash 或 Zsh
>
> ```bash theme={null}
> mkdir -p first-mod/.claude-plugin first-mod/hooks
> ```

> [tab] PowerShell
>
> ```powershell theme={null}
> New-Item -ItemType Directory -Force first-mod\.claude-plugin, first-mod\hooks
> ```

**2. 编写清单**

Mod 是一个插件，mod 需要一个[清单](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md)。这个 mod 的清单没有特殊字段。将其保存为 `first-mod/.claude-plugin/plugin.json`：

```json first-mod/.claude-plugin/plugin.json theme={null}
{
  "name": "first-mod",
  "version": "0.1.0",
  "description": "Counts Claude's tool calls, shows the count beside the spinner, and adds a /tally command",
  "author": { "name": "Your Name" }
}
```

**3. 告诉 Claude Code 你的代码在哪里**

当 Claude Code 加载一个插件时，它读取插件的 `hooks/hooks.json`。该文件中的 `modules` 键给出你的代码的路径，拥有它是使插件成为 mod 的原因。列出一个路径，相对于 `hooks.json`。这里它指向 `register.js`，你在下一步中编写。

将其保存为 `first-mod/hooks/hooks.json`：

```json first-mod/hooks/hooks.json theme={null}
{
  "description": "The first-mod hooks module",
  "modules": ["./register.js"]
}
```

**4. 编写代码**

此文件是 mod 的代码，称为 hook 模块。mod 加载时，Claude Code 会调用该文件导出的 `register` 函数，并向其传递一个名为 [`on`](https://code.claude.com/docs/zh-CN/plugins/mods/events#how-a-hook-handles-an-event) 的函数。每次调用 `on` 都会为其指定的事件注册一个事件处理程序，称为 hook。

将其保存为 `first-mod/hooks/register.js`：

```javascript first-mod/hooks/register.js theme={null}
// 计数，由下面的 hook 共享
let calls = 0

// mod 加载时，Claude Code 调用此函数一次
export function register(on) {
  // Runs when the session starts, before your first prompt
  on('session.start', async ($, e, next) => {
    // Add the /tally command
    await $.command.register({
      name: 'tally',
      description: 'Show how many tool calls Claude has made',
    })
    // Let the session start as usual
    return next(e)
  })

  // 每次 Claude 即将使用工具时运行
  on('tool.call', async ($, e, next) => {
    calls += 1
    // 请求 Claude Code 重新绘制界面，以显示新的计数
    $.ui.invalidate('ui.render')
    // 让工具照常运行
    return next(e)
  })

  // 在您键入 /tally 时运行，并且由于匹配器，仅在此时运行
  on('command.run', { command: 'tally' }, async () => {
    // 要打印到会话记录中的文本
    return { text: 'Claude has made ' + calls + ' tool calls since this mod loaded' }
  })

  // 每次 Claude Code 绘制加载指示器时运行
  on('ui.render', { component: 'Spinner' }, async ($, e, next) => {
    // 保留 Claude Code 的加载指示器，并在其文字后面添加计数
    return next({ ...e, props: { ...e.props, suffix: ' · tool calls: ' + calls + '…' } })
  })
}
```

该文件在 `calls` 中保持计数，并注册四个 hook：

* **[`session.start`](https://code.claude.com/docs/zh-CN/plugins/mods/api#add-a-command-or-a-tool)** 在会话启动时（在您的第一个提示词之前）运行，并在每次 mod 重新加载时再次运行。它将 `/tally` 命令添加到 Claude Code。
* **[`tool.call`](https://code.claude.com/docs/zh-CN/plugins/mods/events#guard-or-change-a-tool-call)** 在 Claude 每次即将使用工具时运行。它将 `calls` 加一，并请求 Claude Code 重新绘制界面。
* **[`command.run`](https://code.claude.com/docs/zh-CN/plugins/mods/api#add-a-command)** 在您键入 `/tally` 时运行。它返回要打印的文本。
* **[`ui.render`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#pick-where-to-draw)** 在 Claude Code 每次绘制加载指示器时运行。它在加载指示器的文字后面添加计数。

[示例 mod 如何工作](#how-the-example-mod-works)解释了每个 hook 采用的三个参数以及每个 hook 返回的内容。

**5. 加载 mod**

使用 `--plugin-dir` 标志启动 Claude Code，它为一个会话加载一个插件目录而不安装它：

```bash theme={null}
claude --plugin-dir ./first-mod
```

**6. 尝试 mod**

要求 Claude 做一些需要几个工具调用的事情，例如 `list the files here and read the README`。当 Claude 工作时，加载指示器的单词后跟一个上升的计数，如 `Thinking · tool calls: 2…`。当 Claude 完成时，键入 `/tally` 并按 Enter。会话记录显示 `first-mod: Claude has made 2 tool calls since this mod loaded`，带有你自己的计数。Claude Code 将插件的名称放在命令的文本前面。

要在非交互模式下检查命令，请运行它：

```bash theme={null}
claude -p "/tally" --plugin-dir ./first-mod
```

```text theme={null}
first-mod: Claude has made 0 tool calls since this mod loaded
```

如果 `/tally` 不在命令列表中，则模块未加载。请参阅[找出为什么 mod 什么都不做](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#find-out-why-a-mod-does-nothing)。

**7. 在会话运行时更改代码**

保持会话打开。在 `register.js` 中，在 `ui.render` hook 中将 `' · tool calls: '` 更改为 `' · tools used: '` 并保存。突出显示的行是更改的行：

```javascript first-mod/hooks/register.js {4} theme={null}
  // 每次 Claude Code 绘制加载指示器时运行
  on('ui.render', { component: 'Spinner' }, async ($, e, next) => {
    // 保留 Claude Code 的加载指示器，并在其文字后面添加计数
    return next({ ...e, props: { ...e.props, suffix: ' · tools used: ' + calls + '…' } })
  })
```

会话记录中的一行说 `first-mod` 重新加载并列出其 hook，下一个加载指示器使用新文本，如 `Thinking · tools used: 1…`。

### 示例 mod 如何工作

你传递给 `on` 的每个函数都是一个 hook，它是一个事件处理程序。Claude Code 将相同的三个参数传递给每个 hook：

* **mods API**，名为 `$`：mod 为访问自身之外的内容而可以调用的所有方法，分布在 `$.ui` 和 `$.command` 等[命名空间](https://code.claude.com/docs/zh-CN/plugins/mods/api.md)中
* **事件**，名为 `e`：以纯数据形式提供的[事件输入](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#how-a-hook-handles-an-event)，例如工具调用的名称和参数
* **下一个处理程序**，名为 [`next`](https://code.claude.com/docs/zh-CN/plugins/mods/events#how-a-hook-handles-an-event)：一个函数，将事件传递给其他 mod，然后传递给 Claude Code 自己的行为，并返回结果

`first-mod` 中的 hook 以下列方式处理各自的事件：

* **观察**：`session.start` 和 `tool.call` hook 返回 `next(e)`，因此会话照常启动，工具照常运行
* **回答**：`command.run` hook 返回自己的结果，从不调用 `next`。`on` 的第二个参数 `{ command: 'tally' }` 是一个过滤器，称为[匹配器](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#filter-which-events-a-hook-handles)，所以 hook 仅对 `/tally` 运行。
* **重写**：`ui.render` hook 使用 `e` 的副本调用 `next`，其 `suffix` 保持计数，所以 Claude Code 绘制其通常的加载指示器，你的文本在单词后面

当您在交互式 `--plugin-dir` 会话期间更改 hook 模块的代码时，Claude Code 会热重新加载该模块。每次重新加载都会再次运行 `register`，因此 `calls` 重置为 `0`，`/tally` 重新开始计数。要在重新加载之间保留值，请参阅[保持状态](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md#keep-state)。

## 继续处理 mod

一旦 mod 加载，你可以让 Claude 更改它，根据你的版本的类型定义检查你的代码，列出 Claude Code 在其中找到的事件和调用，并测试它。

### 使用 Claude 更改 mod

要更改你已有的 mod，使用 `--plugin-dir` 指向 mod 的目录启动会话，以便 Claude 编写的内容在同一会话中加载：

```bash theme={null}
claude --plugin-dir ./first-mod
```

然后请求更改，例如 `add a /tally-reset command to this mod that sets the tally back to zero`。Claude 编辑 hook 模块，运行 `claude plugin validate`，并修复它报告的内容。

您使用 `--plugin-dir` 加载的目录是一个[受保护的路径](https://code.claude.com/docs/zh-CN/permission-modes.md#protected-paths)，因此在 `default` 和 `acceptEdits` 模式下，系统会要求您批准 Claude 对 mod 的每次编辑。

mod 会在 Claude 的轮次结束时重新加载，因此 Claude 完成后您即可立即尝试 `/tally-reset`。

### 获取你的版本的类型定义

当 Claude Code 在交互式会话中从 `--plugin-dir` 加载 mod，或加载 [Claude 为您编写](#ask-claude-for-a-mod)的 mod 时，它会将 TypeScript 声明文件写入 mod 的 `.claude-plugin/types/` 目录。这些文件描述了您正在运行的 Claude Code 版本中的确切事件、mods API 方法和元素，因此您的编辑器可以对您的 hook 进行自动补全和类型检查。该目录包含以下文件：

| 路径 | 它声明的内容 |
| :- | :- |
| `claude-code/index.d.ts` | 每个事件及其输入和结果，每个 mods API 命名空间和方法，以及每个表面可以绘制的元素 |
| `claude-code-tools/index.d.ts` | 内置工具的输入和结果，以便检查 `e.tool === 'Bash'` 缩小 `e` |
| `claude-code-mcp/index.d.ts` | 会话中 MCP 工具的输入，在连接了服务器的情况下 mod 热重载时更新 |
| 以插件命名的目录中的 `index.d.ts` | 该插件添加到 mods API 的内容。你的 `plugin.json` 在 `dependencies` 下列出的每个插件都有一个目录。 |
| `tsconfig.json` | 适合 hook 模块的编译器选项 |

如果你的 mod 没有自己的 `tsconfig.json`，Claude Code 会在 mod 的根目录添加一个，扩展生成的那个，所以你的编辑器和 `tsc -p ./first-mod` 类型检查 mod 而无需更多设置。

要查找某个事件或方法，请[在 `claude-code/index.d.ts` 中搜索](https://code.claude.com/docs/zh-CN/plugins/mods/reference#look-up)其名称，例如 `'tool.call'`。

### 检查 Claude Code 从你的 mod 中读取的内容

要以 Claude Code 看到的方式查看你的 mod，而不运行你的代码或启动会话，请使用 `claude plugin validate`。它检查清单，并对 hook 模块的源代码运行与 Claude Code 加载 mod 时相同的静态分析。在你的 shell 中，对 mod 的目录运行它：

```bash theme={null}
claude plugin validate ./first-mod
```

对于 `first-mod`，输出包括这些行。

```text theme={null}
  ❯ ./register.js hooks: session.start, tool.call, command.run{command=tally}, ui.render{component=Spinner}
  ❯ ./register.js calls: $.command.register, $.ui.invalidate

✔ Validation passed
```

下表描述了输出中可能包含的行。

| 行 | 它列出的内容 |
| :- | :- |
| `hooks:` | 您的模块 hook 的事件，每个事件的过滤器显示在大括号中 |
| `calls:` | 您的模块调用的 mods API 方法 |
| `env reads:`、`env writes:` | 您的模块通过 `$.env` 读取或设置的环境变量 |
| `state reads:`、`state writes:` | 您的模块读取或写入的 [`$.state`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#keep-state) 值 |
| `gating hook` | 可以拒绝操作的 hook，以及它是否有 [`.catch` 处理程序](https://code.claude.com/docs/zh-CN/plugins/mods/events#handle-a-hook-that-fails)，例如 `gating hook without .catch: tool.call` |

如果您打算处理的某个事件未出现在 `hooks:` 行中，Claude Code 也不会调用该 hook。

请对照[您的构建版本的类型定义](#get-the-types-for-your-build)检查每个事件名称，因为验证并不能发现所有拼写错误。例如，`tool.calls` 会失败并报告 `"tool.calls" is not an event`，但 `tol.call` 能通过验证，随后该 mod 却无法加载。

遵循这些规则，以便静态分析可以找到每个 hook 和调用：

* 完整写出每个 mods API 调用：`$`、命名空间，然后是方法，例如 `$.store.get('notes')`。不要将 `$` 或其某个命名空间赋值给变量、对其解构，或使用计算名称对其进行索引。`const ui = $.ui` 会失败并报告 `$.ui is used as a value`。
* 在每个 `on` 调用中将事件名称写为字符串文字，例如 `'tool.call'`。变量或循环遍历名称列表会失败，出现 `the event name passed to on() is not a string literal`。
* 在 `register` 内，不要声明第二个名为 `on` 的变量或参数。验证失败，出现 `"on" is declared again (shadowed)`。
* 仅从插件目录内的文件导入，通过相对路径。唯一允许的裸导入是 `claude-code`，用于类型和一些帮助程序。
* 在文件顶部使用 `import` 声明，如 `import { name } from './file.js'`。动态 `import()` 失败，出现 `a dynamic import(); a hooks module imports its own files with an import declaration`。
* 将每个文件写为 ES 模块，使用 `import` 而不是 `require`

#### 将 `$` 传递给您的函数

您可以将 mods API `$` 从 hook 传递给以下函数：

* 在 hook 所在文件顶层声明的函数
* [`$.state`](https://code.claude.com/docs/zh-CN/plugins/mods/interface#keep-state) 使用的 `read` 和 `update` 函数
* 从您的其他文件导入、并在该文件中使用 `function` 关键字声明的函数，例如 `export function loadNotes($) { ... }`。需要 Claude Code v2.1.299 或更高版本。导入的箭头函数会失败，并报告 `a name bound to a function expression, outside the hook's own file`。

将 `$` 传递给方法或在 hook 内部定义的函数会导致验证失败。

### 向 mods API 添加命名空间

要向 mods API 添加命名空间，请在 `register` 函数中从 [`engine.create`](https://code.claude.com/docs/zh-CN/plugins/mods/reference#other-mods) hook 返回它。

以下 hook 添加了 `$.greeter.hello`：

```javascript theme={null}
on('engine.create', async ($, e, next) => {
  const api = await next(e)
  return { ...api, greeter: { hello: async ({ name }) => 'Hello, ' + name } }
})
```

### 测试 mod

您可以为 mod 编写自动化测试，并在 shell 中使用 `claude plugin test` 运行，无需会话、登录或网络。测试会触发您的 hook 所处理的事件，并检查 hook 执行了哪些操作。

以下测试触发两次工具调用，运行 `/tally`，并检查回复是否统计了这两次调用。将其保存为 `first-mod/tests/first-mod.test.ts`：

```typescript first-mod/tests/first-mod.test.ts theme={null}
import { expect, test } from 'claude-code/testing'

test('/tally reports the tool calls the mod has seen', async ($, on) => {
  // 代替 Claude Code 应答每次工具调用，因此不会实际运行任何工具
  on('tool.call', () => ({ result: 'ok' }))

  // 触发两次工具调用，由 mod 的 tool.call hook 进行计数
  await $.tool.call({ tool: 'Bash', command: 'ls' })
  await $.tool.call({ tool: 'Read', file_path: 'README.md' })

  // 运行 /tally 并检查其 hook 返回的文本
  const answer = await $.command.run({ command: 'tally', args: '' })
  expect(answer.text).toBe('Claude has made 2 tool calls since this mod loaded')
})
```

在你的 shell 中，从 `first-mod` 目录运行测试：

```bash theme={null}
claude plugin test
```

输出命名每个测试及其是否通过，时间从运行到运行变化：

```text theme={null}
tests/first-mod.test.ts:
(pass) /tally reports the tool calls the mod has seen [22.87ms]

 1 pass
 0 fail
Ran 1 test across 1 file. [0.19s]
```

[测试 mod](https://code.claude.com/docs/zh-CN/plugins/mods/test.md)涵盖存根模型调用或存储，以及测试计时器和绘图。

## 分享你的 mod

mod 是一个插件，所以您在清单中对其进行版本控制，人们使用 `/plugin` 命令安装和更新它。如何分享取决于分享对象：

* **少数几个人**：将插件的目录或其 `.zip` 文件发送给他们。请参阅[在没有市场的情况下分享插件](https://code.claude.com/docs/zh-CN/plugins/publish.md#share-a-plugin-without-a-marketplace)
* **您的团队**：将其列入[您自己的市场](https://code.claude.com/docs/zh-CN/plugins/publish.md#publish-through-your-own-marketplace)，例如每个插件各占一个目录的私有仓库。要为在某个仓库中工作的所有人添加该市场，请[在仓库的设置中注册它](https://code.claude.com/docs/zh-CN/plugins/host-marketplace.md#register-the-marketplace-for-everyone-in-a-repository)
* **您的整个组织**：管理员可以通过托管设置[安装您组织的 mod](https://code.claude.com/docs/zh-CN/plugins/mods/admin.md#install-your-organizations-mods)
* **任何人**：将您的市场仓库设为公开，或[将插件提交到 Anthropic 的目录](https://code.claude.com/docs/zh-CN/plugins/publish.md#submit-to-anthropics-directory)，该目录仅接受来自[已获得 Verified 认证的组织](https://claude.com/docs/directory/publish#prepare-for-review)的 mod

在分享 mod 之前，请对其目录运行 `claude plugin validate`。如果清单的 `name` [是为 Anthropic 自己的插件保留的名称](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md#name)，例如以 `claude-` 开头的名称，验证将失败。

## 后续步骤

* [在界面中绘制](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md)：打开一个窗格，在提示上方绘制，并添加按钮和文本字段
* [对事件做出反应](https://code.claude.com/docs/zh-CN/plugins/mods/events.md)：hook 工具调用、提示词和轮次
* [使用 mods API](https://code.claude.com/docs/zh-CN/plugins/mods/api.md)：添加命令和工具、调用模型、在计时器上运行工作
* [测试 mod](https://code.claude.com/docs/zh-CN/plugins/mods/test.md)：存根 Claude Code 会回答的内容，以及测试计时器和绘图
* [排查 mod 故障](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md)：mod 什么都不做的原因和调试日志
* [阅读内置 mod 的源代码](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#read-the-source-of-built-in-mods)：完整的插件，每个都有其 hook 模块和测试
