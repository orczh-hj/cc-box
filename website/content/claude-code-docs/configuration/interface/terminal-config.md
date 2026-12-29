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

# 为 Claude Code 配置您的终端

> 修复 Shift+Enter 以插入新行、在 Claude 完成时获得终端铃声、配置 tmux、匹配颜色主题，以及在 Claude Code CLI 中启用 Vim 模式。

Claude Code 可以在任何终端中工作，无需配置。此页面适用于某些特定功能的行为不符合您预期的情况。在下方找到您的症状。

* [Shift+Enter 提交而不是插入新行](#enter-multiline-prompts)
* [macOS 上的 Option 键快捷键无效](#enable-option-key-shortcuts-on-macos)
* [Claude 完成时没有声音或警报](#get-a-terminal-bell-or-notification)
* [您在 tmux 内运行 Claude Code](#configure-tmux)
* [Windows 上的 Backspace 键删除整个单词](#fix-backspace-deleting-a-whole-word-on-windows)
* [显示闪烁或滚动条跳跃](#switch-to-fullscreen-rendering)
* [您想在提示符中使用 Vim 快捷键](#edit-prompts-with-vim-keybindings)

此页面是关于让您的终端向 Claude Code 发送正确的信号。要更改 Claude Code 本身响应的快捷键，请参阅 [快捷键](https://code.claude.com/docs/zh-CN/keybindings.md) 代替。

## 输入多行提示

按 Enter 键提交您的消息。要添加换行符而不提交，请按 Ctrl+J，或输入 `\` 然后按 Enter。两种方法在每个终端中都可以工作，无需任何设置。

在大多数终端中，您也可以按 Shift+Enter，但支持因终端模拟器而异：

| 终端 | Shift+Enter 换行 |
| :- | :- |
| Ghostty、Kitty、iTerm2、WezTerm、Warp、Windows Terminal 1.25 或更高版本 | 无需设置即可工作 |
| 支持 kitty 键盘协议的其他终端，例如 foot 和 Alacritty 0.16 或更高版本 | 无需设置即可工作。需要 Claude Code v2.1.269 或更高版本 |
| VS Code、Cursor、Devin Desktop、Alacritty 0.16 之前版本、Zed | 运行一次 `/terminal-setup` |
| gnome-terminal、Windows Terminal 1.25 之前版本、JetBrains IDE（如 PyCharm 和 Android Studio） | 不可用；使用 Ctrl+J 或 `\` 然后 Enter |

对于 VS Code、Cursor、Devin Desktop、Alacritty 0.16 之前版本和 Zed，`/terminal-setup` 会将 Shift+Enter 快捷键写入终端的配置文件。在第一次运行时，您会看到确认消息，例如 `Installed VSCode terminal Shift+Enter key binding`。现有绑定保持不变；如果您看到类似 `VSCode terminal Shift+Enter key binding already configured` 的消息，则未进行任何更改。在主机终端中直接运行 `/terminal-setup`，而不是在 tmux 或 screen 内运行，因为它需要写入主机终端的配置。

在 VS Code、Cursor 和 Devin Desktop 中，`/terminal-setup` 还会更新两个编辑器设置：它将 `terminal.integrated.gpuAcceleration` 设置为 `"off"` 以防止集成终端中的文本乱码，并设置 `terminal.integrated.mouseWheelScrollSensitivity` 以在[全屏模式](https://code.claude.com/docs/zh-CN/fullscreen.md)中实现更平滑的滚动。要撤销 GPU 加速更改，请将其设置回 `"auto"` 并重新加载编辑器窗口。

在 Zed 中，`/terminal-setup` 会就地更新您的 `keymap.json`：

* 如果 keymap 已有绑定且其中没有 Terminal `shift-enter`，Claude Code 首先会将其备份到同一目录中的副本，例如 `keymap.json.1a2b3c4d.bak`，然后将 Shift+Enter 绑定合并到您的 keymap 中，保留您的其他快捷键和注释
* 如果 Claude Code 无法读取或解析 keymap、无法备份或无法验证合并结果，它会[保持文件不变并打印快捷键块供您自己添加](https://code.claude.com/docs/zh-CN/errors.md#terminal-setup-left-your-zed-keymap-unchanged)
* 如果 keymap 是符号链接，请[自行添加快捷键](https://code.claude.com/docs/zh-CN/errors.md#terminal-setup-left-your-zed-keymap-unchanged)

如果您在 tmux 内运行，Shift+Enter 还需要下面的 [tmux 配置](#configure-tmux)。

要将换行绑定到不同的键，或交换行为使 Enter 插入换行而 Shift+Enter 提交，请在您的[快捷键文件](https://code.claude.com/docs/zh-CN/keybindings.md)中映射 `chat:newline` 和 `chat:submit` 操作。

## 在 macOS 上启用 Option 键快捷键

某些 Claude Code 快捷键使用 Option 键，例如 Option+Enter 用于换行或 Option+P 用于切换模型。在 macOS 上，大多数终端默认不会将 Option 作为修饰符发送，因此这些快捷键在启用之前不会起作用。终端设置通常标记为"Use Option as Meta Key"；Meta 是现在标记为 Option 或 Alt 的键的历史 Unix 名称。

> [tab] Apple Terminal
>
> 打开"设置"→"配置文件"→"键盘"并勾选"Use Option as Meta Key"。
>
> `/terminal-setup` 和首次运行终端设置提示仅在 macOS 26 及更早版本上启用此设置。两者还会关闭您的配置文件的可听见的铃声。
>
> 在[屏幕阅读器模式](https://code.claude.com/docs/zh-CN/accessibility.md)中，`/terminal-setup` 保持铃声设置不变，以便终端铃声保持可听见。如果较早的运行关闭了铃声，请在"设置"→"描述文件"→"高级"→"可听见的铃声"下将其重新打开。

> [tab] iTerm2
>
> 打开 Settings → Profiles → Keys → General 并将"Left Option key"和"Right Option key"设置为"Esc+"。
>
> 在 iTerm2 中运行 `/terminal-setup` 会在 Settings → General → Selection 下启用"Applications in terminal may access clipboard"，以便 `/copy` 命令可以写入您的系统剪贴板。该命令即使在 tmux 内运行时也能检测到 iTerm2。重启 iTerm2 以使更改生效。

> [tab] VS Code
>
> 将 `"terminal.integrated.macOptionIsMeta": true` 添加到您的 VS Code 设置中。

对于 Ghostty、Kitty 和其他终端，请在终端的配置文件中查找 Option-as-Alt 或 Option-as-Meta 设置。

## 获取终端铃声或通知

当 Claude 完成任务或暂停以等待权限提示，且您似乎离开了终端时，它会触发通知事件。请参阅[每种通知类型何时触发](https://code.claude.com/docs/zh-CN/hooks.md#notification)以了解确切的时间。将其显示为终端铃声或桌面通知可让您在长任务运行时切换到其他工作。

默认情况下，Claude Code 在某些终端中发送桌面通知，在其他终端中则发送铃声字符或不发送任何内容：

* **Ghostty、Kitty 和 iTerm2（当 Claude Code 检测到它们时）**：发送桌面通知，其中 iTerm2 仅在您启用其警报设置后才会显示。
* **Apple Terminal**：没有声音。当 Claude Code 发现您的 Terminal 描述文件中"Audible bell"已关闭时，发送铃声字符，否则不发送任何内容。如果该描述文件的"Visual bell"或 Dock 弹跳选项已启用，该铃声字符会显示为窗口闪烁，或在 Terminal 处于后台时显示为 Dock 图标弹跳。
* **其他终端**：不发送任何内容。

若要让 Claude Code 无论使用何种终端或描述文件都发送铃声字符，请将 [`preferredNotifChannel`](https://code.claude.com/docs/zh-CN/settings-reference#preferrednotifchannel) 设置为 `"terminal_bell"`。在 Apple Terminal 中，还需在 **Settings > Profiles > Advanced** 下启用 **Audible bell** 才能听到铃声。以下设置条目用于设置该通道：

```json ~/.claude/settings.json theme={null}
{
  "preferredNotifChannel": "terminal_bell"
}
```

若要在 tmux 之外通过 SSH 在 Ghostty、Kitty 或 iTerm2 中接收桌面通知，请将 `preferredNotifChannel` 保持为其默认值 `"auto"`。在 v2.1.326 之前，请在运行 Claude Code 的计算机上将其设置为 `"iterm2"`、`"kitty"` 或 `"ghostty"`。iTerm2 要求您启用转发：

**1. 打开 iTerm2 通知设置**

转到 Settings → Profiles → Terminal。

**2. 启用警报**

勾选"Notification Center Alerts"，然后单击"Filter Alerts"并启用"Send escape sequence-generated alerts"。

如果通知仍未出现，请确认您的终端应用程序在操作系统设置中具有通知权限，如果您在 tmux 内运行，请[启用传递](#configure-tmux)。

### 使用通知 hook 播放声音

在任何终端中，您可以配置[通知 hook](https://code.claude.com/docs/zh-CN/hooks-guide.md#get-notified-when-claude-needs-input) 以在 Claude 需要您的注意时播放声音或运行自定义命令。Hook 与内置通知一起运行，而不是替换它，因此不接收桌面通知的终端（如 Warp 或 VS Code 集成终端）可以使用 hook 或将 `preferredNotifChannel` 设置为 `"terminal_bell"`。

下面的示例在 macOS 上播放系统声音。链接的指南包含 macOS、Linux 和 Windows 的桌面通知命令。

```json ~/.claude/settings.json theme={null}
{
  "hooks": {
    "Notification": [
      {
        "hooks": [{ "type": "command", "command": "afplay /System/Library/Sounds/Glass.aiff" }]
      }
    ]
  }
}
```

## 在终端中查看会话状态

如果您的终端实现了 OSC 7501 Program Status Protocol，它可以显示每个交互式 Claude Code 会话是正在工作、正在等待您，还是已完成，这在您运行长时间任务或同时运行多个会话时很有帮助。Claude Code 中无需启用任何设置。要了解您的终端是否实现了该协议以及在何处显示状态，请查阅其文档。

如果终端已实现该协议，但您没有看到某个会话的状态，请逐一检查以下原因：

* **Claude Code 版本**：状态报告需要 Claude Code v2.1.295 或更高版本。在 shell 中运行 `claude --version` 进行检查。
* **tmux**：在 tmux 中，Claude Code 会检查 tmux 而非您的终端是否支持该协议，且 [`allow-passthrough`](#configure-tmux) 对此没有影响。请在 tmux 之外启动会话。
* **后台会话**：[连接到该会话](https://code.claude.com/docs/zh-CN/agent-view.md#attach-to-a-session)以在终端中查看其状态，或在 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)中查看其所在行。在连接状态下报告状态需要 Claude Code v2.1.326 或更高版本。如果更新后该会话仍在运行较早的版本，请在 shell 中运行 [`claude respawn <id>`](https://code.claude.com/docs/zh-CN/agent-view#manage-sessions-from-the-shell) 以重新启动它。
* **[`CLAUDE_CODE_DISABLE_TERMINAL_TITLE`](https://code.claude.com/docs/zh-CN/env-vars#variables)**：如果您将此变量设置为 `1`，Claude Code 将不会检查支持情况，也不会报告状态。请取消设置该变量。

在报告支持该协议的终端中，标签页标题不会以状态符号开头。终端会自行显示会话的状态，因此 Claude Code 会省略其在其他终端中置于标题前面的符号。

## 配置 tmux

当 Claude Code 在 tmux 中运行时，默认情况下 Shift+Enter 提交而不是插入换行符，桌面通知也无法到达外部终端。将这些行添加到 `~/.tmux.conf`，然后运行 `tmux source-file ~/.tmux.conf` 将其应用到运行中的服务器：

```bash ~/.tmux.conf theme={null}
set -g allow-passthrough on
set -g focus-events on
set -s extended-keys on
set -as terminal-features 'xterm*:extkeys'
```

要使用 Shift+Enter，请保留最后两行，然后从 tmux 分离、重新连接，并重启 Claude Code。要将通知从可见窗格发送到 Ghostty、Kitty 或 iTerm2，请保留 `allow-passthrough` 行并重启 Claude Code。使用此示例时，位于您未查看的窗口中的窗格不会发送任何通知。在 v2.1.326 之前的版本中，或在不支持 `allow-passthrough` 的 3.3 之前版本的 tmux 中，请将 [`preferredNotifChannel`](https://code.claude.com/docs/zh-CN/settings-reference#preferrednotifchannel) 设置为 `"iterm2"`、`"kitty"` 或 `"ghostty"`。

[mod 的 `Image`](https://code.claude.com/docs/zh-CN/plugins/mods/gallery#image-and-client) 需要 `allow-passthrough` 和 `focus-events` 行，以及其他[在 tmux 中绘制的要求](https://code.claude.com/docs/zh-CN/plugins/mods/gallery.md#draw-an-image-inside-tmux)。添加这些行后，还需要从 tmux 分离、重新连接，然后重启 Claude Code。

## 修复 Windows 上 Backspace 删除整个单词的问题

在 Windows 上，Claude Code 将以 `^H` 形式到达的 Backspace 读取为 Ctrl+Backspace，这会[删除前一个单词](https://code.claude.com/docs/zh-CN/interactive-mode.md#text-editing)，除非 `TERM_PROGRAM` 是 `mintty` 或 `TERM` 是 `cygwin`。在 macOS 和 Linux 上，Claude Code 将其读取为普通 Backspace。

如果每次按 Backspace 都会删除整个单词，说明你的终端为普通 Backspace 发送了 `^H`。设置 [`CLAUDE_CODE_BS_AS_CTRL_BACKSPACE=0`](https://code.claude.com/docs/zh-CN/env-vars)。此时 Backspace 和 Ctrl+H 将各删除一个字符。如果在 macOS 或 Linux 上 Ctrl+Backspace 仅删除一个字符，因为你的终端为它发送了 `^H`，则改为将变量设置为 `1`。

## 匹配颜色主题

使用 `/theme` 命令或 `/config` 中的主题选择器，选择与终端相匹配的 Claude Code 主题。选择自动选项会检测终端的浅色或深色背景，因此每当终端随操作系统外观变化时，主题也会随之变化。Claude Code 不控制终端自身的配色方案，该方案由终端应用程序设置。

要自定义界面底部显示的内容，请配置一个[自定义状态栏](https://code.claude.com/docs/zh-CN/statusline.md)，用于显示当前模型、工作目录、git 分支或其他上下文信息。

### 创建自定义主题

除内置预设外，`/theme` 还会列出您定义的所有自定义主题，以及已安装的[插件](https://code.claude.com/docs/zh-CN/plugins/components.md#themes-and-output-styles)所提供的主题。选择列表末尾的 **New custom theme…** 即可以交互方式创建主题：先为主题命名，然后选择要覆盖的各个颜色 token。在某个自定义主题处于高亮状态时按 `Ctrl+E` 可对其进行编辑。

每个自定义主题都是 `~/.claude/themes/` 中的一个 JSON 文件。去掉 `.json` 扩展名后的文件名即为主题的 slug，选择该主题后会将 `custom:<slug>` 存储为您的主题偏好。该文件包含三个可选字段：

| 字段 | 类型 | 描述 |
| :- | :- | :- |
| `name` | string | 在 `/theme` 中显示的标签。默认为文件名 slug |
| `base` | string | 主题所基于的内置预设：`dark`、`light`、`dark-daltonized`、`light-daltonized`、`dark-ansi` 或 `light-ansi`。默认为 `dark` |
| `overrides` | object | 颜色 token 名称到颜色值的映射。未在此列出的 token 会沿用基础预设 |

颜色值支持 `#rrggbb`、`#rgb`、`rgb(r,g,b)`、`ansi256(n)` 或 `ansi:<name>`，其中 `<name>` 是 16 种标准 ANSI 颜色名称之一，例如 `red` 或 `cyanBright`。未知的 token 和无效的颜色值会被忽略。

以下示例定义了一个主题，它保留 dark 预设，但重新设置了提示词强调色、错误文本和成功文本的颜色：

```json ~/.claude/themes/dracula.json theme={null}
{
  "name": "Dracula",
  "base": "dark",
  "overrides": {
    "claude": "#bd93f9",
    "error": "#ff5555",
    "success": "#50fa7b"
  }
}
```

Claude Code 会监视 `~/.claude/themes/`，并在添加或更改文件时重新加载，因此在编辑器中所做的修改无需重启即可应用于正在运行的会话。如果您的第一个主题文件未出现在 `/theme` 中，请重启一次 Claude Code。

以下参考涵盖了可在 `overrides` 中设置的 token。`/theme` 中的交互式编辑器会显示相同的 token 并提供实时预览，此外还有一些单一用途的强调色（例如引导界面颜色），此处未列出。

> [accordion] 颜色 token 参考
>
> 以下示例组合了下面几个分组中的 token：品牌强调色、计划模式边框、diff 背景以及消息背景。
>
> ```json ~/.claude/themes/midnight.json theme={null}
> {
>   "name": "Midnight",
>   "base": "dark",
>   "overrides": {
>     "claude": "#a78bfa",
>     "planMode": "#38bdf8",
>     "diffAdded": "#14532d",
>     "diffRemoved": "#7f1d1d",
>     "userMessageBackground": "#1e1b4b"
>   }
> }
> ```
>
> #### 文本和强调色
>
> 控制整个界面中使用的主品牌强调色和前景文本色调。
>
> | Token | 控制内容 |
> | :- | :- |
> | `claude` | 主品牌强调色，用于加载动画和助手标签 |
> | `text` | 默认前景文本 |
> | `inverseText` | 绘制在彩色背景上的文本，例如状态徽章 |
> | `inactive` | 次要文本，例如提示、时间戳和禁用项 |
> | `subtle` | 淡色边框、分隔线和符号 |
> | `suggestion` | 自动补全建议以及选择器中的选中高亮 |
> | `permission` | 权限提示边框 |
> | `remember` | 记忆和 `CLAUDE.md` 指示器 |
>
> #### 状态颜色
>
> 在消息和指示器中标示成功、失败和警告状态。
>
> | Token | 控制内容 |
> | :- | :- |
> | `success` | 成功消息和通过的检查 |
> | `error` | 错误消息和失败 |
> | `warning` | 警告、注意消息以及自动模式指示器 |
> | `merged` | 已合并的 Pull Request 状态 |
>
> #### 输入框和模式指示器
>
> 设置输入框边框颜色，以及权限模式或指示器处于活动状态时显示的强调色。
>
> | Token | 控制内容 |
> | :- | :- |
> | `promptBorder` | 输入框边框 |
> | `planMode` | 计划模式强调色和计划消息 |
> | `autoAccept` | 接受编辑模式强调色 |
> | `bashBorder` | 输入 `!` shell 命令时的输入框边框 |
> | `ide` | IDE 连接指示器 |
> | `fastMode` | 快速模式指示器 |
> | `effortUltra` | 启用 [ultracode](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level) 时输入框边框上的 `ultracode` 标签 |
>
> #### Diff 渲染
>
> 为文件编辑和审查中添加和删除的代码着色。
>
> | Token | 控制内容 |
> | :- | :- |
> | `diffAdded` | 添加行的背景 |
> | `diffRemoved` | 删除行的背景 |
> | `diffAddedDimmed` | 拒绝编辑后显示的淡化 diff 中添加行的背景 |
> | `diffRemovedDimmed` | 拒绝编辑后显示的淡化 diff 中删除行的背景 |
> | `diffAddedWord` | 添加行内的单词级高亮 |
> | `diffRemovedWord` | 删除行内的单词级高亮 |
>
> #### 全屏模式
>
> Claude Code 仅在[全屏渲染模式](https://code.claude.com/docs/zh-CN/fullscreen.md)中使用 `userMessageBackgroundHover`、`selectionBg` 和 `composerSidebarBackground`。`userMessageBackground`、`bashMessageBackgroundColor` 和 `memoryBackgroundColor` 则在默认渲染器和全屏渲染器中都会绘制。
>
> | Token | 控制内容 |
> | :- | :- |
> | `userMessageBackground` | 会话记录中您的消息的背景 |
> | `userMessageBackgroundHover` | 消息在悬停或展开时的背景 |
> | `bashMessageBackgroundColor` | 会话记录中 `!` shell 命令条目的背景 |
> | `memoryBackgroundColor` | 会话记录中 `#` 记忆条目的背景 |
> | `selectionBg` | 用鼠标选中的文本的背景 |
> | `composerSidebarBackground` | 对话旁边面板的背景，例如 [diff 面板](https://code.claude.com/docs/zh-CN/fullscreen.md#watch-your-changes-in-the-diff-panel)或 [mod 的窗格](https://code.claude.com/docs/zh-CN/plugins/mods/interface.md) |
>
> #### 用量计量条和发言者标签
>
> 调整 `/usage` 视图中显示的计量条，以及用于区分您的消息与 Claude 消息的标签。
>
> | Token | 控制内容 |
> | :- | :- |
> | `rate_limit_fill` | 用量计量条的已填充部分 |
> | `rate_limit_empty` | 用量计量条的未填充部分 |
> | `briefLabelYou` | 您的消息上 `You` 标签的颜色 |
> | `briefLabelClaude` | 助手消息上 `Claude` 标签的颜色 |
>
> #### 闪烁变体和子代理颜色
>
> 若干 token 有配对的闪烁变体，用于提供加载动画渐变中使用的较浅颜色。如果动画看起来不协调，请将闪烁变体与其基础 token 一起覆盖。
>
> * `claude` 和 `claudeShimmer`
> * `warning` 和 `warningShimmer`
> * `permission` 和 `permissionShimmer`
> * `promptBorder` 和 `promptBorderShimmer`
> * `inactive` 和 `inactiveShimmer`
> * `fastMode` 和 `fastModeShimmer`
>
> 每个[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)和并行任务都以八种命名颜色之一显示，以便您在会话记录中区分它们。token 名称遵循 `<color>_FOR_SUBAGENTS_ONLY` 模式，其中 `<color>` 为 `red`、`blue`、`green`、`yellow`、`purple`、`orange`、`pink` 或 `cyan`。覆盖这些 token 可更改每种命名颜色的外观。例如，定义中包含 `color: blue` 的子代理会使用 `blue_FOR_SUBAGENTS_ONLY` 的值进行绘制。
>
> 当 [`ultrathink`](https://code.claude.com/docs/zh-CN/model-config#use-ultrathink-for-one-off-deep-reasoning) 可以提高某一轮次的 effort 时，Claude Code 会在提示词输入框中以七色彩虹渐变渲染该词。token 名称遵循 `rainbow_<color>` 和 `rainbow_<color>_shimmer` 模式，其中 `<color>` 为 `red`、`orange`、`yellow`、`green`、`blue`、`indigo` 或 `violet`。

## 切换到全屏渲染

在[屏幕阅读器模式](https://code.claude.com/docs/zh-CN/accessibility.md)中，本部分不适用。Claude Code 始终呈现为纯滚动文本，除非在附加的[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，如果您在任何其他会话中运行 `/tui fullscreen`，Claude Code 会打印说明而不是切换。

如果显示闪烁或在 Claude 工作时滚动位置跳跃，请切换到[全屏渲染模式](https://code.claude.com/docs/zh-CN/fullscreen.md)。在此模式下，您可以使用鼠标或 PageUp 在 Claude Code 内滚动，而不是使用终端的原生回滚；请参阅[全屏页面](https://code.claude.com/docs/zh-CN/fullscreen.md#search-and-review-the-conversation)了解如何搜索和复制。

如果闪烁是唯一的问题，且您的终端支持同步输出但未被自动检测（例如 Emacs `eat`），请设置 [`CLAUDE_CODE_FORCE_SYNC_OUTPUT=1`](https://code.claude.com/docs/zh-CN/env-vars) 以停止闪烁而不更改渲染器。

运行 `/tui fullscreen` 以切换并保存偏好设置。您的对话将完整重新启动，未来的会话将以全屏启动，除非[全屏启动失败](https://code.claude.com/docs/zh-CN/fullscreen.md#fullscreen-renderer-didnt-finish-starting)。您也可以在启动 Claude Code 之前设置 `CLAUDE_CODE_NO_FLICKER` 环境变量：

```bash Bash and Zsh theme={null}
CLAUDE_CODE_NO_FLICKER=1 claude
```

```powershell PowerShell theme={null}
$env:CLAUDE_CODE_NO_FLICKER = "1"; claude
```

```json ~/.claude/settings.json theme={null}
{
  "env": {
    "CLAUDE_CODE_NO_FLICKER": "1"
  }
}
```

## 在宽终端中限制响应宽度

在宽终端中，Claude 响应中的每一行文本都会占据窗口的全部宽度。要改为在设定的列数处换行，请在您的设置中设置 [`maxProseWidth`](https://code.claude.com/docs/zh-CN/settings-reference#maxprosewidth)。

## 粘贴大型内容

当您粘贴超过 800 个字符或超过三行的内容到提示框时，Claude Code 会将输入折叠为占位符，例如 `[Pasted text #1 +120 lines]`，以保持输入框的可用性，并在您提交时仍会发送完整内容。对于非常大的输入（如整个文件或长日志），将内容写入文件并要求 Claude 读取它，而不是粘贴。对话记录保持可读性，Claude 可以在后续轮次中按路径引用文件。VS Code 集成终端也可能在非常大的粘贴到达 Claude Code 之前丢弃字符，因此在那里使用文件。

如果粘贴包含[不可见的 Unicode 字符](https://code.claude.com/docs/zh-CN/interactive-mode.md#invisible-characters-in-prompts)，Claude Code 会在您按 Enter 时移除它们。

### Claude 如何处理粘贴的文本

当您提交时，Claude 会看到每个 `[Pasted text #N]` 占位符后面的内容，标记为您从其他地方粘贴而不是输入的文本。粘贴内容也可能在未被标记的情况下到达 Claude，例如在您[安装后的第一个会话](https://code.claude.com/docs/zh-CN/env-vars.md#first-session-after-an-install-or-upgrade)中。

### 删除和恢复折叠的粘贴

当您使用单词或行快捷键（如 `Ctrl+W` 或 `Ctrl+K`）删除，或通过 vim 删除（如 `df]` 这样的 `f`/`t` 动作），且删除范围到达 `[Pasted text #N]` 占位符内部时，Claude Code 会完全移除占位符。要恢复它，在单词或行快捷键后使用 [`Ctrl+Y`](https://code.claude.com/docs/zh-CN/interactive-mode#text-editing) 粘贴删除的内容，或在 vim 删除后使用 [`p` 在 NORMAL 模式下](https://code.claude.com/docs/zh-CN/interactive-mode#editing-normal-mode)。

### 调用包含粘贴文本的提示

Claude Code 将每个 `[Pasted text #N]` 占位符后面的内容保存在 `~/.claude/paste-cache/` 下，因此当您从[命令历史](https://code.claude.com/docs/zh-CN/interactive-mode.md#command-history)中调用提示并重新提交时，完整的粘贴内容会再次发送，包括在后续会话中。

早于 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays) 的缓存文件会根据[保留扫描规则](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)被删除，因此调出的提示词可能引用不再存在的粘贴文本。当您提交这样的提示词时，Claude Code 不会发送字面上的 `[Pasted text #N]` 字符串，而是显示一个通知，指明缺失的粘贴：

* 在包含剩余文本的纯提示中，Claude Code 移除占位符并发送剩余文本。
* 在[shell 模式](https://code.claude.com/docs/zh-CN/interactive-mode.md#shell-mode-with-prefix)命令或 `/` 命令中，其中移除会改变运行内容，以及在任何移除会留下空白的提示中，Claude Code 取消提交并在输入中保留原始文本，占位符仍在其中。删除占位符或编辑命令，然后重新提交。

## 使用 Vim 快捷键编辑提示词

Claude Code 包含用于提示词输入的 Vim 风格编辑模式。通过 `/config` → Editor mode 启用它，或在 `~/.claude/settings.json` 中将 [`editorMode`](https://code.claude.com/docs/zh-CN/settings-reference#editormode) 设置为 `"vim"`。将 Editor mode 设置回 `normal` 以关闭它。

Vim 模式支持 NORMAL 和 VISUAL 模式动作和操作符的子集，例如 `hjkl` 导航、`v`/`V` 选择以及 `d`/`c`/`y` 与文本对象。有关完整的快捷键表，请参阅 [Vim 编辑器模式参考](https://code.claude.com/docs/zh-CN/interactive-mode.md#vim-editor-mode)。

Vim 动作无法通过快捷键文件重新映射。要将两个按键的 INSERT 模式序列（例如 `jj`）映射到 Escape，请在用户设置中设置 [`vimInsertModeRemaps`](https://code.claude.com/docs/zh-CN/interactive-mode#remap-insert-mode-key-sequences)。

在 INSERT 模式下按 Enter 仍会提交您的提示词，这与标准 Vim 不同。在 NORMAL 模式下使用 `o` 或 `O`，或使用 Ctrl+J 来插入新行。

## 相关资源

* [交互模式](https://code.claude.com/docs/zh-CN/interactive-mode.md)：完整的键盘快捷键参考和 Vim 快捷键表
* [快捷键](https://code.claude.com/docs/zh-CN/keybindings.md)：重新映射 Claude Code 快捷键，包括 Enter 和 Shift+Enter
* [全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md)：全屏模式下滚动、搜索和复制的详细信息
* [钩子指南](https://code.claude.com/docs/zh-CN/hooks-guide.md)：Linux 和 Windows 的更多通知钩子示例
* [故障排除](https://code.claude.com/docs/zh-CN/troubleshooting.md)：修复终端配置之外的问题
