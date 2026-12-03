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
| 选择复制 | 工具栏按钮打开复制阅读器 | **冻结快照 + DOM 原生选择**：`captureSnapshot` 抓 buffer 全量（scrollback+viewport，5000 行上限）→ `reflowSnapshot` 反渲染（`src/utils/terminal-reflow.ts`）→ 全屏 `<pre>`（user-select:text）展示；用户**长按唤起系统原生选择手柄**选择，「复制选中」（getSelection → copyText）/「复制全部」/「智能·原始」模式切换；`@contextmenu.stop` 放行 Android 长按菜单（阻隔 main.ts 的 PROD 全局拦截）；终端不暂停，退出重进可重抓 |
| 阅读器模式（终端右上角按钮；手机工具条「选择复制」是同一入口） | 全端 | transcript 可用时默认「原文」：把会话内容按 **Claude Code 终端的组织方式**渲染成网页（公式可渲染、手机可长按复制），打开期间自动跟随。拿不到 transcript 时回退快照模式。交互仍在终端里进行，阅读器只读。见下方「原文模式规则」 |

原文模式规则（`TranscriptView` / `TranscriptToolCall` / `TerminalCopyReader`）：

- **内容组织照搬 Claude Code 终端，视觉细节用 Web 样式**：用户发言是背景块（没有角色标签，块内显示时间），正文纯文本不走 markdown，超 1 万字符头尾各留 2500；Claude 正文带圆点 `⏺`（mac）/ `●`，按 markdown 渲染（表格 / 公式 / 高亮）。文案用原版英文
- **默认态 = 原版普通模式，点击展开 = 原版 ctrl+o 的完整视图**：思考收成一行 `∴ Thinking`（展开为灰色斜体全文）；工具调用是一行「圆点 + 工具名 + 括号里的参数」，下面一条缩进的引用块给结果摘要（原版 `⎿` 行）；展开看完整输出 / Edit 的 diff / Write 的整文件。文案规则移植在 `src/utils/transcriptSummary.ts`（`toolDisplayName` / `toolUseSummary` / `toolResultSummary`）
- **折叠组**：相邻的 Read / Grep / Glob 合成一行汇总（`Read 2 files, Searched for 3 patterns`），由后端 `transcript.rs::merge_tools` 决定成组范围；其他工具（Bash、Edit…）逐条显示
- **压缩前历史默认收起**：最近一次压缩边界之前不显示，边界处一行 `✻ Conversation compacted` 点击展开；收起期间不向上翻页（`historyHidden`）
- **对话流上的系统行**：用户中断（`[Request interrupted by user…]` 的 user 消息）→ `Interrupted · What should Claude do instead?`；轮次耗时（`system`/`turn_duration` 的 `durationMs`）→ `✻ Worked for 1m 2s`（动词按消息 id 取定，刷新不变）；API 错误（`system`/`api_error`、以 `API Error` 开头的 assistant 正文）→ 红色，超 1000 字符截断、点击展开
- **JSONL 里没有的不显示**：进行中、排队、权限确认、spinner、Context low。阅读器顶部常驻提示「输入、权限确认请切回终端」
- **自动跟随**（`TerminalView::pollCopyFollow`）：打开期间每 500ms 调 `get_session_file_stamp`（只 stat）比对大小与修改时间，变了才调 `get_session_messages` 重取（条数照已加载的，上限 200）。用轮询是因为 hook 事件覆盖不了纯文本回复；桌面与手机端走同一条读命令。用户停在底部 → 渲染完贴底；向上翻阅 → 先攒着，底部浮标报「N 条新消息」，点击才上屏。`/clear`、`/resume` 后会话 id 变化 → 内容整体重载。切到别的 Tab 后不再跟随
- **左侧灰点列表**（`TerminalCopyReader`）：当前显示着的每条用户发言一个灰点（4px、淡色），竖排在正文左缘；悬停时圆点放大并预览该条消息的开头（120 字，最多两行，无框无阴影），点击滚到那条发言并短暂高亮。条数多时圆点间距按条数收窄（不滚动，滚动容器会裁掉预览），只列当前显示的范围（压缩前历史收起时不含）
- **分块加载**：首次取尾部 40 条；滚到顶部以首条消息 id 为锚点取之前的 40 条插到前面，视口位置保持。`hasMore` 由后端判定（尾部窗口被截断 / 锚点之前还有消息），前端不按条数猜；渲染完内容不足一屏（滚不动）时直接请求更早的
- **复制键**：Claude 正文块右上角一个（复制该块 markdown 源码），代码块标题栏右侧一个（复制代码本身）；都带 `data-nosel` 不进选区
- **选区只含内容**：圆点、Read 输出的行号（transcript 里是「数字 + 制表符」，终端上的 `→` 是 CLI 现场渲染的）、diff 行首的 `+ - 空格` 都包在 `data-nosel` 里，`selectionTextIn` 提取时跳过；阅读器内所有 `[data-nosel]` 另加 `user-select: none`，系统长按菜单的原生选区同样跳过。Grep 输出（`N:内容`）按原样处理
- **数据层**（`transcript.rs`）：`TranscriptTool` 带 `name` / `input` / `toolUseResult`。`toolUseResult` 只透传摘要用得上的短字段（正文、补丁、结果列表丢弃，字符串截到 400、数组截到 200、嵌套 4 层），`structuredPatch` 换算成 `additions` / `removals`；Write 新建的行数由调用正文数出。工具输出行的摘要数据解析期借放在输出块的 `title` 里，`merge_tools` 时转给调用

关键约束：

- 收起键盘引发容器高度**回升**时只 fit 不 scrollToBottom（ResizeObserver 仅对骤降 >120px 滚底），翻阅位置不被打断
- 反渲染规则（终端是"内容渲染型"，buffer 存 Ink 帧而非线性文本）：isWrapped 无缝拼接 / 代码围栏内原样 / markdown 结构与 diff 标记保留换行 / 满宽启发式拼接（显示宽度按 CJK=2 算，英文词中断补空格中文直拼）/ box-drawing 与表格保护；已知误拼场景切「原始」模式兜底
- `copyText` 走 execCommand 降级（http 局域网非安全上下文可用）
- 快捷键工具条（QuickKeyBar，仅手机渲染：视口 ≤768px 且 `hover: none`；桌面鼠标设备窗口再窄也不显示）：键盘面板开关（图标）+ 选择复制 + 输入中转框入口（三个 action 按钮）+ 高频键 Esc / Tab / Enter / 换行（Ctrl+J）/ ↑↓←→（直发转义序列）。Tab 常驻：软键盘没有 Tab，打字→补全→提交是最高频链路。工具条不放 Ctrl+C 等误触即打断的直发键，这些只在键盘面板内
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
