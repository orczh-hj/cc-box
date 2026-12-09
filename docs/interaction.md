# 交互规则

## 核心原则

**终端输入直接发送到 PTY，由 Claude CLI 处理；应用级快捷键由 `useAppShortcuts.ts` 通过 DOM `keydown` capturing phase 统一处理。**

```
用户按键 → window keydown (capturing phase)
                ↓
       匹配应用快捷键？
       ├─ 是 → preventDefault + stopPropagation → 执行应用操作
       └─ 否 → 正常传递到 xterm.js.onData → PTY → Claude CLI
```

## 快捷键处理架构

### 架构：DOM capturing phase → useAppShortcuts.ts

所有应用快捷键在 `src/composables/useAppShortcuts.ts` 中注册，通过 `window.addEventListener('keydown', handler, true)` 在 capturing phase 拦截：

```typescript
// useAppShortcuts.ts
function handleGlobalKeydown(e: KeyboardEvent) {
  const mod = e.ctrlKey
  // 匹配 → e.preventDefault() + e.stopPropagation()
  // 不匹配 → 传递到 xterm.js → PTY → Claude CLI
}

function setupShortcutListeners(): (() => void)[] {
  window.addEventListener('keydown', handleGlobalKeydown, true)
  return [() => window.removeEventListener('keydown', handleGlobalKeydown, true)]
}
```

### 终端视图可见性检查

部分快捷键（Alt+N/R、Alt+↑↓、Ctrl+Shift+H）仅在终端视图可见时生效：

```typescript
function isTerminalVisible(): boolean {
  const terminalView = document.querySelector('[data-terminal-view]')
  return terminalView !== null && terminalView.checkVisibility()
}
```

### 三种输入场景

| 场景 | 焦点位置 | 应用快捷键 | 终端输入 |
|------|---------|-----------|----------|
| **1. 终端聚焦** | xterm.js | DOM capturing → 执行 | xterm.js → PTY |
| **2. 标题栏点击** | 窗口框架 | DOM capturing → 执行（正常工作） | 无法输入 |
| **3. 窗口不在前台** | 其他应用 | OS 不派发 keydown → 不触发 | 正常 |

## 应用级快捷键

所有应用级快捷键在 `src/composables/useAppShortcuts.ts` 中定义：

| 快捷键 | 功能 | 作用域 |
|--------|------|--------|
| Ctrl+, | 打开设置 | 全局 |
| Ctrl+Shift+N | 新建应用实例 | 全局 |
| Ctrl+Shift+← | 窗口左移半屏 | 全局 |
| Ctrl+Shift+→ | 窗口右移半屏 | 全局 |
| Ctrl+Shift+R | 重启应用 | 全局 |
| Ctrl+Shift+H | 回到项目列表 | 全局 |
| Ctrl+= | 增大字体 | 全局 |
| Ctrl+- | 缩小字体 | 全局 |
| Ctrl+0 | 重置字体 | 全局 |
| Alt+N | 新建会话 | 终端可见时 |
| Alt+R | 重启会话 | 终端可见时 |
| Alt+↑ | 上一个标签 | 终端可见时 |
| Alt+↓ | 下一个标签 | 终端可见时 |

**Ctrl++ 特殊处理**：物理键盘上 `Ctrl++` 实际是 `Ctrl+Shift+=`，代码中 `e.key === '='` 匹配两种情况。

## 终端快捷键（Claude CLI 处理）

终端内的快捷键由 xterm.js 原生处理，通过 `onData` 发送到 PTY：

| 快捷键 | 功能 | 由谁处理 |
|--------|------|----------|
| Ctrl+C | 取消输入/生成 | xterm.js → PTY → Claude CLI |
| Ctrl+D | 退出 Claude Code | xterm.js → PTY → Claude CLI |
| Ctrl+L | 清屏 | xterm.js → PTY → Claude CLI |
| Ctrl+R | 反向搜索历史 | xterm.js → PTY → Claude CLI |
| Ctrl+B | 后台运行任务 | xterm.js → PTY → Claude CLI |
| Ctrl+W | 删除前一个单词 | xterm.js → `\x17` → PTY |
| Alt+P | 切换模型 | xterm.js → PTY → Claude CLI |
| Alt+T | 扩展思考 | xterm.js → PTY → Claude CLI |
| Ctrl+A/E | 行首/行尾 | xterm.js → PTY → Claude CLI |
| Ctrl+K/U | 删除到行尾/行首 | xterm.js → PTY → Claude CLI |
| Cmd+Z (macOS) / Ctrl+Z (Win/Linux) | Undo（readline 原生） | xterm.js 拦截 → 注入 `\x1f` → PTY → Claude CLI |

### Ctrl+W 处理

Tauri 无特殊绑定，xterm.js 原生处理：用户按 Ctrl+W → `term.onData('\x17')` → PTY → Claude CLI readline 删除前一个单词。无需额外代码。

### Ctrl+V 粘贴处理

```typescript
// src/components/XTermTerminal.vue
term.attachCustomKeyEventHandler((event: KeyboardEvent) => {
  if (event.ctrlKey && isKeyWithIme(event, 'KeyV', 'v')) {
    event.preventDefault()
    readText().then(text => { if (text) term.paste(text) })
    return false
  }
  return true
})
```

### 中文输入法下快捷键判定的 'Process' 兜底（utils/ime-keys.ts）

中文输入法开启时，WebView2/Chromium 对组合键的 keydown 可能报 `event.key === 'Process'`（IME 接管按键），`key === 'c'/'C'/'v'` 字面量判定全部失配——实测中文 IME 下 Ctrl+C 变成 SIGINT（终端出现 exit 提示）、Ctrl+Shift+C 复制与 Ctrl+V 粘贴静默失效，切英文输入法即恢复。Ctrl/⌘ 修饰键组合不是 IME 组合输入的目标键，`isKeyWithIme(event, code, ...keys)` 对 `key === 'Process'` 的情况用物理键 `event.code`（`KeyC`/`KeyV`）兜底；Ctrl+C 与 Ctrl+Shift+C 靠外层 `shiftKey` 互斥区分（code 同为 `KeyC`）。

### Undo 处理（Cmd+Z / Ctrl+Z）

Claude CLI 原生只把 `Ctrl+_`（即 `Ctrl+Shift+-`）绑给 readline undo，对用户不直观；而 `Ctrl+Z` 在 Unix 上是 SIGTSTP 挂起进程、`Cmd+Z` 在 macOS 终端里到不了 CLI——都没用作 undo。CC-Box 在 `attachCustomKeyEventHandler` 里拦截并改写：

| 平台 | 用户按 | 实际注入 PTY | 效果 |
|------|--------|-------------|------|
| macOS | `Cmd+Z` | `\x1f`（Ctrl+_） | readline undo |
| Windows / Linux | `Ctrl+Z` | `\x1f`（Ctrl+_） | readline undo |

**关键点**：必须 `return false` 阻止 xterm 默认行为，否则 Win/Linux 上 `\x1a` 会进入 PTY 触发 SIGTSTP 暂停 Claude 进程。GUI 层 Suspend 无意义（用户没有 shell 可以 `fg` 回来），屏蔽它换 undo 是净收益。

`Shift` 修饰（`Cmd+Shift+Z` / `Ctrl+Shift+Z`）当前**不命中**——预留给未来 redo。readline 本身没有 redo 接口，未来若要支持需要 CC-Box 自己维护 onData 输入镜像，复杂度高，暂不实现。

```typescript
// src/components/XTermTerminal.vue
if (isUndoShortcut(event)) {
  event.preventDefault()
  ptyInput(instance.ptyId, READLINE_UNDO)  // '\x1f'
  return false
}
```

判断逻辑抽到 `src/utils/keyboard.ts` 的 `isUndoShortcut(event, isMac)`，平台感知 + 单测覆盖。

## 视图切换

| 场景 | 触发 |
|------|------|
| 启动无收藏 | → WelcomeView |
| 启动有收藏 | → ProjectSelectView |
| 选择项目 | → TerminalView |
| 点击返回 | → ProjectSelectView |
| Ctrl+Shift+H | 终端 ↔ 项目列表 |

## 鼠标交互

- **文本选择**：xterm.js 原生支持
- **链接点击**：WebLinksAddon 处理
- **复制粘贴**：Ctrl+C/V（需聚焦终端）
- **侧边栏**：点击外部区域关闭侧边栏

## 触摸交互（手机断点 ≤768px）

手机端手势设计原则：**终端触摸零抢焦点**（tap 合成 click 由 xterm 自然处理，如光标跳转）、**触摸滚动经合成 wheel 走 xterm 正确通道**（capture 阶段 stopPropagation 断 xterm 的 touch 路径——其 touchmove 在应用鼠标模式下转序列时坐标异常，产生 `aN;NaNM` 垃圾输入；拖动量改为派发坐标可控的合成 WheelEvent：CLI 开 mouse reporting 时 xterm 编码滚轮序列发给 CLI **TUI 内部滚动**，未开时滚 scrollback——Claude CLI 是 TUI 自管滚动，scrollback 滚动对其无效）、**软键盘由点击终端区域唤出**（gesturetap 兜底聚焦裸 textarea）。

| 手势/入口 | 判定 | 行为 |
|------|------|------|
| tap 终端 | 位移 <10px 的起落 | 无自定义行为——浏览器合成 click/mousedown 透传 xterm（CLI 光标跳转等） |
| 滚动 | touchmove 位移 ≥10px | preventDefault + 拖动量累积满一行派发一次合成 wheel（deltaY 像素，触点为有效坐标）；同时 blur 收起已弹出的软键盘 |
| 复制 | 阅读器模式里长按选择 | 阅读器正文 `user-select: text`，系统原生选择手柄 + 系统复制菜单；`@contextmenu.stop` 放行 Android 长按菜单（阻隔 main.ts 的 PROD 全局拦截）。手机端没有单独的「选择复制」，快捷键工具条不再有这个按钮 |
| 阅读器模式（header 右侧按钮区的第一个按钮切换，与其他按钮同一套线性图标；平时和其他按钮一样取正文色（header 的图标按钮不用次级色——img 图标的颜色不随 `color` 变，用 `currentColor` 的按钮若取次级色会显得偏淡），开着时图标实心、不带强调色） | 全端 | 把会话内容按 **Claude Code 终端的组织方式**渲染成网页（公式可渲染、手机可长按复制），打开期间自动跟随。同一个按钮切过去、切回来；阅读器铺满终端区域（和终端同一个框 `.terminal-stage`），没有自己的顶栏、按钮和说明文字；字号跟随终端字号（`appStore.fontSize`，内部一律 em）；手机端工具条仍在阅读器下方可用。交互仍在终端里进行，阅读器只读。transcript 还不可用（会话刚开始）时显示空提示，消息落盘后自动出现。见下方「原文模式规则」 |

原文模式规则（`TranscriptView` / `TranscriptToolCall` / `TerminalCopyReader`）：

- **内容组织照搬 Claude Code 终端，视觉细节用 Web 样式**：用户发言是背景块（没有角色标签，块内显示时间），行首一个 `❯`（原版 `HighlightedThinkingText` 的 pointer，取 subtle 色，不进选区），底色取原版 `userMessageBackground`（浅 `rgb(240,240,240)` / 深 `rgb(55,55,55)`），正文纯文本不走 markdown，超 1 万字符头尾各留 2500；Claude 正文带圆点 `⏺`（mac）/ `●`，按 markdown 渲染（表格 / 公式 / 高亮）。文案用原版英文
- **默认态 = 原版普通模式，点击展开 = 原版 ctrl+o 的完整视图**：思考收成一行 `∴ Thinking`（展开为灰色斜体全文）；工具调用是一行「圆点 + 工具名 + 括号里的参数」，下面一条缩进的引用块给结果摘要（原版 `⎿` 行）；展开看完整输出 / Write 的整文件。文案规则移植在 `src/utils/transcriptSummary.ts`（`toolDisplayName` / `toolUseSummary` / `toolResultSummary`）。Bash 这类没有摘要、收起时给输出预览的工具，展开后预览让位（同一份输出不显示两遍）；摘要行不是重复，展开后保留。展开后的完整视图与结果行同列（1.6em），不再深一层。工具调用展开时顶部多一块**完整命令 / 入参**（`toolUseDetail`，与调用行摘要同一套格式但不截断：Bash 全命令、MCP 等不砍首行，Task / WebFetch 等多字段工具带全部有值字段——prompt 也可见）——调用行摘要按原版普通模式截断（Bash 2 行 160 字符、其他只留首行），完整命令只能在这里看；与摘要相同（本就不截断的工具）时不重复显示；块可选可复制（`user-select: text`），没有可格式化入参的工具退回显示原始 JSON
- **Edit 的 diff 默认展开**，样式照原版 `StructuredDiff`：每行「行号 + 行首标记 + 内容」，两层底色——增删行整行底色，加上词级 diff 标出的**改动字符**的底色（不是整段文字）。色值按主题切换（CSS 变量，`[data-theme='dark']` 覆盖）：浅色用终端实测值（Claude Code `theme: light` 下量得）新增行 `#DCFFDC` / 词 `#ACF6AC`、删除行 `#FFDCDC` / 词 `#FFC7C7`、文字 `#333333`、行首标记 `+` `#248A3D` / `-` `#CF222E`（标记的深色值未实测，取词级 diff 的两个色）——源码快照 `utils/theme.ts` 的浅色值（`rgb(105,219,124)` 等）与实际 CLI 版本渲染不一致，以实测为准；深色用源码 dark 主题的值 新增行 `rgb(34,92,43)` / 词 `rgb(56,166,96)`、删除行 `rgb(122,41,54)` / 词 `rgb(179,89,107)`、文字白（未实测）。词级规则同原版 `processAdjacentLines`：连续删除块与紧随的新增块按行配对逐行做词级 diff（`src/utils/diff-words.ts`，记号法同原版 `native-ts/color-diff` 的 `tokenize`：字母 / 数字 / 下划线连成词、空白连成空白串、其余字符每个一个记号。标点必须单独成记号，否则没有空格的中文串整段算一个记号、改动占比虚高，超过阈值后整行不标——历史 bug），改动占比超过 0.4 或格子数超限就不标。行号从 `toolUseResult.structuredPatch` 的 `oldStart` / `newStart` 起算，合成 diff（没有补丁数据）从 1 起；行号与标记 `data-nosel`
- **阅读器底色 = 终端底色**（`--terminal-bg`），和终端同一个观感
- **markdown 规则对齐原版 `applyMarkdown`**（`utils/markdown.ts`）：标题各级与正文同字号——h1 粗斜体加下划线，h2 及以下只加粗；引用块斜体、文字保持正文色（原版是 dim 竖线 + 斜体）；链接不改颜色（原版只加 OSC 8 超链接），悬停才出下划线；无序列表各级都是 `-`（`li::marker`，不进选区），有序列表第 1、2 层数字、第 3 层字母、第 4 层罗马数字；不解析删除线（原版关掉了，`~` 常表示「大约」）；图片只显示地址。仍是 Web 自己的做法：代码块带框和标题栏、表格带边框且表头加粗、分割线画成横线、独行公式稍大
- **兼容**：旧版 CLI 的 transcript 没有 `toolUseResult` 等字段时，摘要行退回显示输出预览，不报错；旧桌面端配新前端时 `get_session_file_stamp` 不在 rpc 白名单，连续失败 3 次后停止跟随，阅读器退回静态展示
- **折叠组**：相邻的 Read / Grep / Glob 合成一行汇总（`Read 2 files, Searched for 3 patterns`），由后端 `transcript.rs::merge_tools` 决定成组范围；其他工具（Bash、Edit…）逐条显示
- **压缩前历史默认收起**：最近一次压缩边界之前不显示，边界处一行 `✻ Conversation compacted` 点击展开；收起期间不向上翻页（`historyHidden`）
- **对话流上的系统行**：用户中断（`[Request interrupted by user…]` 的 user 消息）→ `Interrupted · What should Claude do instead?`；轮次耗时（`system`/`turn_duration` 的 `durationMs`）→ `✻ Worked for 1m 2s`（动词按消息 id 取定，刷新不变）；API 错误（`system`/`api_error`、以 `API Error` 开头的 assistant 正文）→ 红色，超 1000 字符截断、点击展开
- **JSONL 里没有的不显示**：排队、权限确认、Context low；进行中是例外，见下一条
- **进行中提示行**（`TranscriptView` 的 `working` prop）：`TerminalView` 把阅读器所在 Tab 的 `working`（hook 状态；Tab 存在 `readerTab` 里——`copyTabId` 不是响应式的，按它取的值不随切 Tab 重算）传给 `TerminalCopyReader`，再传给 `TranscriptView`。working 时消息流末尾多一行 `✻ Brewing… 40s`（橙色 `✻` 缓慢旋转，文字 inactive 色，秒数等宽、每秒更新），完成 / 等权限时消失。起点取 transcript 里本回合用户发言的落盘时间（`src/utils/turnProgress.ts` 的 `turnStartMs`），不另存状态，工作到一半才打开阅读器也算得准；发言还没落盘、旧文件没有时间、时间落在「未来」（手机与电脑时钟不同步）时从当前时刻起算。动词取原版 spinner 词表里与完成动词同根的几个，按本回合用户发言的 id 取定，与完成后的动词相互独立（原版是两张表）。末尾已有本轮的耗时 / 中断行时让位（`turnClosed`），不和 `✻ Brewed for 40s` 叠在一起。行出现 / 消失后发 `rendered`，阅读器停在底部时贴底
- **长内容中段折叠**（`src/utils/fold-lines.ts`）：用户发言、Claude 正文、展开后的工具输出、diff 超过 180 行时只留收尾各 80 行，中间是一行居中的 `···`（悬停显示折掉的行数），点击展开后不再折。正文按 markdown 源码切，切点避开代码围栏，收尾两段各自渲染
- **字号与高亮对齐终端**：阅读器根字号 = 终端字号，正文、用户发言、工具调用行都是 1em，结果行 0.93em、代码 / 输出 0.86–0.9em；行内公式与正文同色（终端里是蓝色，这里不跟——用户明确要求只有行内代码带色），块级公式也是正文字色
- **行内代码只有字体色、没有底色**：同原版 `applyMarkdown` 的 codespan（`color('permission')`），色值取 theme.ts 的 `permission`——浅色 `rgb(87,105,247)`、深色 `rgb(51,102,255)`（`TranscriptView` 的 `--code-text`，`[data-theme='dark']` 覆盖）；等宽字体与小一号字号是 Web 端自己的选择
- **段落里的 `$$…$$` 也渲染成块级公式**（`markdown-render.ts` 的 `math_display`）：历史会话里独行公式最常见的写法是跟在引出文字后面、不换行（`**数学形式**： $$L = …$$ **作用**：…`），只有独占一行的 `$$` 块会被原来的规则命中。现在段落内遇到成对的 `$$` 就按块级公式渲染，没有闭合的当普通文字；`$$` 开头的内容不再被行内规则接手（历史 bug：块级规则没命中时被当成 `$` + 行内公式，渲染成「$公式$」）。写进反引号 / 代码围栏的公式不特殊处理（偶尔出现，仍按代码显示）
- **独行公式的样式**（`.md-formula`，两种来源共用 `renderDisplayMath`）：正文字色、1.12em、居中，右上角一个复制键（与代码块、正文块的复制键同一套反馈：点击后变绿色打勾，1.5 秒后恢复；曾特意做成「图标不变、只把灰色加深一点」，和其余复制键不一致，用户看起来像点了没反应）复制 LaTeX 源码（`data-copy-tex`，`TranscriptView` 的 `onClick` 委托处理），带 `data-nosel` 不进选区。横向滚动开在公式自己身上（`.md-formula .katex-display`，`overflow: auto hidden`）：公式是不可折行的整体，KaTeX 0.19 的样式表不带任何 `overflow` 规则（此前注释以为 `.katex-display` 自带 `overflow-x: auto`，并不成立），长公式会把阅读器整个撑出横向滚动。外层 `.md-formula` 不滚动——它是复制键的定位基准，滚动开在外层的话复制键会被裁掉一截、还会跟着公式一起滚（mac 实测）。居中靠 `.katex-display`（flex）里 `> .katex` 的 auto 外边距——公式比容器宽时外边距归零、从左缘起，整条都滚得到（`text-align` / `justify-content` 的居中会让左半截滚不到）；纵向不滚，因为 KaTeX 给读屏软件准备的隐藏 MathML 比可见部分高出几像素，会被算成纵向溢出。行内长公式 KaTeX 自己会在运算符处折行，不用管。两个坑：① 复制键要 `z-index: 1`——KaTeX 的 `.katex-html` 是 `position: relative` 且在 DOM 里排在按钮之后，不加时图标看得到、点不到（点击落在 `.katex-html` 上）
- **工具调用与提示行的颜色**（终端实测）：工具调用的圆点是终端的 success 色（浅 `rgb(44,122,57)` / 深 `rgb(78,186,101)`），调用行整行加粗；轮次耗时等提示行是 inactive 色（浅 `rgb(102,102,102)` / 深 `rgb(153,153,153)`）、字号 1em
- **自动跟随**（`TerminalView::pollCopyFollow`）：打开期间每 500ms 调 `get_session_file_stamp`（只 stat）比对大小与修改时间，变了才调 `get_session_messages` 重取（条数照已加载的，上限 200）。用轮询是因为 hook 事件覆盖不了纯文本回复；桌面与手机端走同一条读命令。用户停在底部 → 渲染完贴底；用户往上翻（滚动事件表明离开底部）→ 先攒着，底部浮标报「N 条新消息」，点击才上屏。是否「停在底部」只由滚动事件判定，初始为是：刚打开、内容还没贴底时来的新消息直接上屏，不弹浮标。`/clear`、`/resume` 后会话 id 变化 → 内容整体重载。恢复 / 新建会话时会话 id 由 hook 晚一两秒上报，这期间打开的阅读器先显示欢迎卡片，轮询发现 id 到了再加载（历史 bug：id 未到时打开阅读器没有启动轮询，一直空着）。切到别的 Tab 后不再跟随。排查「滚到顶部显示欢迎卡片 / 加载不出更早的消息」看桌面日志里的 `[reader]`：`page before anchor is empty`（后端：翻页锚点不在文件里）、`loadMore reached start` / `loadMore failed`（翻页判到开头 / 失败及原因）、`follow reached start` / `follow lost tail`（轮询重取把状态改成到开头 / 顶掉了已翻出的历史）——前端几条经 `logMessage` 落盘，远程手机同样可查
- **左侧灰点列表**（`TerminalCopyReader`）：当前显示着的每条用户发言一个灰点（5px、中灰），竖排在正文左缘；悬停时圆点放大变强调色并预览该条消息的开头（120 字，最多两行，无框无阴影），点击滚到那条发言并短暂高亮。条数多时圆点间距自动收窄（flex 收缩，不滚动，滚动容器会裁掉预览），只列当前显示的范围（压缩前历史收起时不含）；圆点首尾各紧挨一个箭头 `˄` / `˅`（与圆点同规格的格子，等距），点击直接到顶部 / 底部；两个箭头始终显示，没有用户发言（没有圆点）时也在
- **切 Tab**：阅读器开着时内容跟着换成新 Tab 的会话（`watch(activeTabId)` → `loadReaderFor`），阅读器模式本身保持
- **欢迎卡片**：transcript 还不可用时显示；另外在已经加载到开头（`hasMore` 为假且不在加载中）后显示在第一条消息上方，代替原来的「已到开头」提示。边框 2px，线和标题 `Claude Code` 用 Claude 橙（`--cr-claude`，原版 `claude` 色，浅色 / 深色主题同一个值），里面的文字用主题的正文色，小螃蟹也是这个橙色。内容同原版终端的欢迎框、用 Web 样式画——居中的圆角卡片，标题 `Claude Code` 嵌在上边线上，里面是 `Welcome back!`、SVG 画的小螃蟹（原版橙色 `#d97757`）、当前模型与 effort（模型优先用会话启动时 hook 上报的实际模型，读不到用设置里的 `model`；effort 读设置里的 `effortLevel`，显示成 `with low effort`。读取方式对齐原版 `utils/effort.ts` 的层级：项目本地 > 项目 > 用户；会话里 `/model`、`/effort` 的临时切换不落盘，读不到）、当前项目目录
- **分块加载**：首次取尾部 100 条，其中没有用户发言时往前扩到最近一条用户发言（`transcript.rs::parse_messages_limited`；阅读器初始加载至少要带上一条用户发言，灰点和上下文都靠它）；滚到顶部以首条消息 id 为锚点取之前的 100 条插到前面，视口位置保持。`hasMore` 由后端判定（尾部窗口被截断、窗口内消息多于一页、锚点之前还有消息；翻页锚点在合并前的列表里找，页首是工具输出时连它的调用一起给出），前端不按条数猜；渲染完内容不足一屏（滚不动）时直接请求更早的
- **复制键**：Claude 正文块右上角一个（复制该块 markdown 源码），代码块标题栏右侧一个（复制代码本身）；都带 `data-nosel` 不进选区
- **选区只含内容**：圆点、Read 输出的行号（transcript 里是「数字 + 制表符」，终端上的 `→` 是 CLI 现场渲染的）、diff 的行号与行首标记都包在 `data-nosel` 里；阅读器内所有 `[data-nosel]` 加 `user-select: none`，系统长按菜单的原生选区跳过它们。Grep 输出（`N:内容`）按原样处理
- **数据层**（`transcript.rs`）：`TranscriptTool` 带 `name` / `input` / `toolUseResult`。`toolUseResult` 只透传摘要用得上的短字段（正文、补丁、结果列表丢弃，字符串截到 400、数组截到 200、嵌套 4 层），`structuredPatch` 换算成 `additions` / `removals`；Write 新建的行数由调用正文数出。工具输出行的摘要数据解析期借放在输出块的 `title` 里，`merge_tools` 时转给调用

关键约束：

- 收起键盘引发容器高度**回升**时只 fit 不 scrollToBottom（ResizeObserver 仅对骤降 >120px 滚底），翻阅位置不被打断
- 反渲染规则（终端是"内容渲染型"，buffer 存 Ink 帧而非线性文本）：isWrapped 无缝拼接 / 代码围栏内原样 / markdown 结构与 diff 标记保留换行 / 满宽启发式拼接（显示宽度按 CJK=2 算，英文词中断补空格中文直拼）/ box-drawing 与表格保护；已知误拼场景切「原始」模式兜底
- `copyText` 走 execCommand 降级（http 局域网非安全上下文可用）
- 快捷键工具条（QuickKeyBar，仅手机渲染：视口 ≤768px 且 `hover: none`；桌面鼠标设备窗口再窄也不显示）：键盘面板开关（图标）+ 输入中转框入口（两个 action 按钮）+ 高频键 Esc / Tab / Enter / 换行（Ctrl+J）/ ↑↓←→（直发转义序列）。Tab 常驻：软键盘没有 Tab，打字→补全→提交是最高频链路。工具条不放 Ctrl+C 等误触即打断的直发键，这些只在键盘面板内
- 键盘面板「快捷键」tab（KeyboardPanel，数据源 `src/config/claude-shortcuts.ts`）：首组「CC-Box」是应用命令（新建会话 / 重启会话 / 上一个 / 下一个标签），带 `action` 不带 `bytes`——点按 emit `action`，TerminalView 直接调桌面 Alt+* 快捷键的同一处理函数（`handleNewSession` / `handleRestartSession` / `switchTab`）。**绝不能发字节**：CLI 没有 Alt+N/R 绑定，ESC 前缀会被当成中断/清草稿再多出一个字母。键位文字按目标平台显示 `Alt+N` / `⌥N`（`keysMac`）。关闭标签（Alt+W）不入面板：误触直接关掉运行中会话，Sessions 面板已有带确认的入口。「光标与历史」组含 Home / End（输入框内等同 Ctrl+A / Ctrl+E，`CSI H`/`CSI F`，所有 CLI 版本有效）与 Ctrl+Home / Ctrl+End（CLI `scroll:top`/`scroll:bottom`，跳转对话开头 / 最新消息，`CSI 1;5 H/F`；依赖较新 CLI 的 Scroll 上下文，旧版 CLI 被识别但无动作）。工具条已超手机屏宽需横滑，这四个键只进面板不进工具条

## GUI 增强边界

| 增强 | 做 | 不做 |
|------|----|------|
| 终端主题 | 浅色主题 + CSS 变量 | AI 补全 |
| 多终端 | 标签切换 + 状态指示灯 | 复杂布局 |
| 会话管理 | 创建/切换/重命名/恢复 | 导出文件 |
| 信息面板 | MCP/Skills/Agents/Plugins 只读展示 | 编辑配置 |
| 搜索 | SearchAddon | 高级过滤 |
| 自动更新 | GitHub Releases 检测 + 下载安装 | 后台静默更新 |
