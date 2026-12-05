# 终端集成架构

## 架构概述

使用 **Tauri 2 + xterm.js + portable-pty** 直接运行 Claude CLI，实现完全的原生终端体验。

### 核心依赖

| 包名 | 版本 | 用途 |
|------|------|------|
| @xterm/xterm | 6.1.0-beta.303 | 终端 UI 渲染 |
| @xterm/addon-fit | 0.12.0-beta.300 | 自动适应容器大小 |
| @xterm/addon-webgl | 0.20.0-beta.299 | WebGL 渲染器（含 atlas corruption 修复） |
| @xterm/addon-unicode11 | 0.10.0-beta.300 | Unicode 11 宽度支持（CJK/emoji） |
| @xterm/addon-search | 0.17.0-beta.300 | 终端内搜索 |
| @xterm/addon-web-links | 0.13.0-beta.300 | 链接点击 |
| @xterm/addon-serialize | 0.15.0-beta.300 | 会话序列化 |
| portable-pty | ^0.8 | 伪终端进程管理（Rust） |
| tauri | ^2 | 应用框架 |

> xterm 6.1.0-beta 线包含 WebGL glyph atlas corruption 上游修复（xtermjs/xterm.js#6038，上游已修复）；beta 依赖使用精确版本号锁定。

## Rust 后端 PTY 模块 (src-tauri/src/pty.rs)

### 核心功能

```rust
pub fn spawn(&self, cwd: String, cols: u16, rows: u16, args: Option<Vec<String>>) -> Result<PtyInfo>
pub fn write(&self, id: &str, data: &str) -> Result<()>
pub fn resize(&self, id: &str, cols: u16, rows: u16) -> Result<()>
pub fn kill(&self, id: &str) -> Result<()>
pub fn kill_all(&self)
```

### Claude 进程启动

Claude CLI 有多种安装方式。当前实现**不区分启动类型**（native / npm / Homebrew 一律交给
平台查找），只判断“配置路径是否可运行”；未配置时由执行层按 PATH 解析。

#### 安装方式与文件特征

| 安装方式 | 命令 | 文件类型 | Windows路径示例 | Mac/Linux路径示例 |
|---------|------|---------|-----------------|-------------------|
| Native Install | `curl -fsSL https://claude.ai/install.sh \| bash` | 编译后可执行文件 | `~/.local/bin/claude.exe` | `~/.local/bin/claude` |
| npm | `npm install -g @anthropic-ai/claude-code` | Node.js脚本 | `...\node_global\node_modules\@anthropic-ai\claude-code\cli.js` | `.../node_modules/@anthropic-ai/claude-code/cli.js` |
| Homebrew | `brew install --cask claude-code` | 编译后可执行文件 | - | `/usr/local/bin/claude` |
| WinGet | `winget install Anthropic.ClaudeCode` | 编译后可执行文件 | 系统PATH | - |

#### 命令构建逻辑（pty.rs spawn_claude 实际实现）

检查与执行共用 `platform::cli_target(configured)` 这一个解析入口：

- 配置路径通过 `is_runnable_cli`（Unix：普通文件 + 执行位；Windows：PATHEXT 内扩展名）→ `CliTarget::Explicit(path)`
- 未配置 / 配置失效 → `CliTarget::PathLookup`

```rust
// Windows：.cmd/batch 包装必须经 shell 中转（Git Bash -c，未检出回退 PowerShell）
CommandBuilder::new(git_bash).args(["-c", "\"<path>\" --resume x ..."])  // Explicit
CommandBuilder::new(git_bash).args(["-c", "claude --resume x ..."])      // PathLookup

// Mac/Linux：直接 exec（结构化参数，不经 shell）
CommandBuilder::new(path).arg("--resume").arg(id)...      // Explicit
CommandBuilder::new(resolved).arg("--resume").arg(id)...  // PathLookup（先 resolve）
```

关键约定：

1. **Unix PathLookup 先解析再 exec**：用共享的 `platform::find_executable("claude")`（which + `is_runnable_cli` 过滤）取出第一个可运行路径，再以完整路径 exec。不能把裸名直接交给 portable-pty——它的 `search_path` 会优先取 `cwd/claude` 且只判 `exists()`，PATH 候选用 `access(X_OK)`（目录也能通过），与终端语义不一致，可能重蹈 `EACCES` 白屏。Windows 的 PathLookup 仍用裸名交给 Git Bash/PowerShell（shell 的查找规则才是终端语义）。
2. Unix 不经 shell 中转：`bash -i -c` 交互模式的 job control 在 PTY 下可能把 TUI 子进程停入后台（SIGTTIN/SIGTTOU），表现为终端白屏。
3. PATH 来源必须与执行 shell 一致：Unix 由 `refresh_path` 从登录 shell 获取；Windows 以 Git Bash 看到的 PATH 为准。这是裸命令可用的前提。
4. 配置路径失效时降级为 PathLookup，**执行层不写配置**；持久化 `claudePath` 只由用户设置或安装器写入。
5. 检查层用 `probe_cli()`（which/where）展示命中路径，但**绝不用该结果作为执行目标**。

npm 安装的 claude 是带 `#!/usr/bin/env node` shebang 的脚本，直接 exec 由内核 shebang 处理（要求 PATH 里有 node）；native 可执行文件直接运行。

#### 非 PTY 子进程 spawn（store.rs `claude_command`，插件市场/Plugins 面板的 CLI 调用）

与 PTY 路径的关键差异：PTY 经 Git Bash 执行，`is_runnable_cli` 对**无扩展名文件放行**（`None => true`，语义是「交给 shell 判定」）；但 `claude_command()` 是直接 CreateProcess——**无扩展名的 npm sh shim（`…\npm\claude`）无法作为 PE 执行**（BAD_EXE_FORMAT），所有 CLI 子进程调用静默失败（实测：插件市场安装/注册全部报错、`plugins list` 静默无徽标，而终端内同一 CLI 正常、cmd 手动跑也正常——两种安装形态的行为分叉）。修复：Windows 下 `spawnable_claude_command` 对无扩展名 Explicit 路径**优先取同目录 `.cmd`**（npm shim 必有，CreateProcess 经 cmd 可执行）；无 `.cmd` 维持原路径，失败经错误链上报。`blocking()`（commands.rs）用 anyhow `{:#}` 透出完整错误链——只打最外层 context 时 spawn 失败与 git 报错都会退化成「claude … failed」同一形态，无法定位。

**PathLookup 分支同坑（2026-11 用户事故）**：上述 `.cmd` 修复最初只接在 Explicit 分支，PathLookup 分支仍是裸名 `claude` 交 CreateProcess——Rust std 只补 `.exe`，用户 PATH 里只有 `claude`（sh shim）+ `claude.cmd` 而无 `claude.exe` 时 spawn 直接报 `program not found`（插件市场安装/注册市场全部失败，终端 PTY 经 Git Bash 正常，「终端能用、市场不能用」）。修复：Windows PathLookup 同样先 `find_executable("claude")`（`where` 查找，`is_runnable_cli` 接受 `.cmd/.bat/.exe`）再经 `spawnable_claude_command`；解析失败维持裸名保留原错误链。两个分支教训同源：**`.cmd` 补全逻辑接到一个分支时，必须检查所有构造 `claude` 子进程的分支**（守卫测试 `tests/claude_command_spawn.rs` 用「PATH 仅含 .cmd shim」环境锁定该行为）。

#### 立即退出检测（startup_check，spawn 契约：返回即存活）

进程可能在启动等待期（50ms）内就退出——此时前端终端实例尚未建立，pty-exit 与输出事件全部丢失，表现为**纯白屏且 Rust 侧仍报 spawned successfully**（Mac native claude 12ms 秒退白屏的实测根因）。`spawn_claude`/`spawn_shell` 共用 `startup_check` 收尾：

- reader 线程旁路收集启动期输出到 `StartupBuf`（上限 4KB，超限丢头部）
- 50ms 后 `child.try_wait()`：已退出 → 返回 `Err`（携带退出状态 + PTY 尾部输出，`strip_ansi` 清理后拼入错误信息）→ 前端 `showSpawnError` 红字显示 claude 自己的报错文本
- 存活 → 关闭缓存（不再收集），正常注册实例
- try_wait 自身失败不阻断启动（保守放行）

前端对称：`startTab`/`restartTab` 的 catch 打开终端写入 `[CC-Box] 启动失败: <原因>`——spawn 调用只有两个结局（有流的终端 / 有原因的红字），"成功但白屏"的第三态不可表达。

失败时还会把 `pty-error`（stage = detection/spawn/startup）反哺到 `appStore.cliHealth`，由 TerminalView 的状态条统一展示并提供「重试」入口；spawn 成功则清除 failed 状态。这是「检查 → 执行 → 失败反馈」闭环的反馈段。

### 数据流

```
PTY reader → PtyDecoder::decode()（跨 read 状态 + 贪心解码）→ emit('pty-output', { id, data }) → frontend
PTY exit → PtyDecoder::flush() 刷出残留 → emit('pty-exit', { id, exit_code }) → frontend
```

**pty-exit 保留报错现场**（`XTermTerminal.vue` 的 `onPtyExit`）：CLI 退出时前端**不销毁** Terminal 实例，仅把实例降级为占位（`ptyId` 置空，输入不再转发），Tab 照旧转 stopped。CLI 临终输出（如未配置 Provider 的报错）留在 scrollback 可见——销毁实例会让报错随 DOM 消失、终端区一片空白（Mac 新装用户白屏无提示的根因）。清理复用既有路径：重启由 `restartTab` 的 stale 占位替换，关闭 Tab 由 `watch(tabs.keys())` 兜底回收。

**OSC 52 剪贴板**（`src/utils/osc52-clipboard.ts`，`createTerminal` 里 load）：Claude CLI 的 TUI 自管选区，终端内 Cmd+C 由 CLI 发 OSC 52 转义序列（`ESC]52;c;<base64>`）、**由终端负责写入系统剪贴板**——xterm 默认不处理该序列，不装 `@xterm/addon-clipboard` 时复制静默失败（Mac 终端选中 + Cmd+C 剪贴板为空的根因）。自定义 provider 要点：写入委托 `platform.copyText`（addon 默认 provider 用 `navigator.clipboard`，macOS WKWebView 不可靠）；读取（`?` 查询）恒返回空——静默回传系统剪贴板给 PTY 内程序有隐私风险（iTerm2 等同样默认禁用），Claude 复制只走写入方向。仅支持 `'c'`（系统剪贴板）选区。

**输出编码处理**（`src-tauri/src/pty.rs::read_output_loop` + `src-tauri/src/pty_decoder.rs`）：

PTY 是字节流，子进程可能输出 UTF-8 或 GBK（Windows 中文 cmd.exe、某些 git 输出）。两层抽象协同：

1. **`PtyDecoder`**（有状态流式解码器，跨 read 边界）
   - 每次 `reader.read()` 的字节通过 `decoder.decode(&buf[..n])` 处理
   - 内部维护 `pending: Vec<u8>`，把末尾潜在不完整字符（UTF-8 续字节不足 / GBK 首字节缺次字节）保留到下次拼接
   - `find_safe_boundary` 贪心扫描：合法 UTF-8 序列前进对应字节、合法 GBK 双字节前进 2、末尾孤立 GBK 首字节保留、单字节非法前进 1
   - EOF 时调用 `decoder.flush()` 强制刷出残留（不完整 UTF-8 按 GBK 兜底，优于丢失）

2. **`decode_output`**（无状态字节 → 字符串，`src-tauri/src/platform.rs:117`）
   - 贪心扫描：ASCII 直解、合法 UTF-8 多字节序列优先、否则尝试 GBK 双字节、最后兜底 `U+FFFD`
   - 保证 UTF-8 与 GBK 混合输出（Claude CLI UTF-8 + cmd.exe GBK）各自正确解码，互不污染
   - 同时被 `installer.rs` 等一次性处理子进程 stdout 的场景复用

历史教训：
- v0.12.2 之前用 `String::from_utf8_lossy`，Windows 中文子进程的 GBK 字节变成黑色方块乱码
- v0.12.2 改为 UTF-8 优先 + 整体回退 GBK，但混合输出时整体 GBK 解码污染 UTF-8 内容
- v0.12.3 改为贪心扫描 + PtyDecoder 状态机，三个根源（整体 GBK 污染、carry 中间非法字节、GBK 跨 read 损坏）一并解决

回归测试：`src-tauri/src/tests/pty_decoder.rs`（PtyDecoder 行为）、`src-tauri/src/tests/pty.rs::PtyDecode_*`（decode_output 行为）。

## IPC 通道 (Tauri Commands)

### PTY 操作命令

| 命令 | 方向 | 参数 | 返回 |
|------|------|------|------|
| pty_spawn | renderer→main | { cwd, cols, rows, type, args } | PtySpawnResult |
| pty_input | renderer→main | { id, data } | boolean |
| pty_resize | renderer→main | { id, cols, rows } | boolean |
| pty_kill | renderer→main | { id, quiet? } | boolean（quiet=true 重启场景内部清理：不广播 remote-session-closed，默认显式关闭先广播再 kill） |
| pty_kill_all | renderer→main | - | void |

### PTY 事件

| 事件 | 方向 | 数据 |
|------|------|------|
| pty:output | main→renderer | { id, data } |
| pty:exit | main→renderer | { id, exit_code, signal? } |

## 前端 API (src/api/tauri.ts)

### PTY 操作

```typescript
interface PtySpawnOptions {
  cwd: string
  cols: number
  rows: number
  type: 'claude' | 'shell'
  args?: string[]
}

ptySpawn(options: PtySpawnOptions): Promise<PtySpawnResult>
ptyInput(id: string, data: string): Promise<boolean>
ptyResize(id: string, cols: number, rows: number): Promise<boolean>
ptyKill(id: string): Promise<boolean>
ptyKillAll(): Promise<void>
```

### PTY 事件监听

```typescript
onPtyOutput((payload) => { ... }): Promise<UnlistenFn>
onPtyExit((payload) => { ... }): Promise<UnlistenFn>
```

## 渲染进程终端组件 (XTermTerminal.vue)

### xterm.js 配置

```typescript
const term = new Terminal({
  fontFamily: 'Cascadia Code, Fira Code, Consolas, monospace',
  fontSize: 12,
  lineHeight: 1.2,
  cursorBlink: true,
  cursorStyle: 'bar',
  theme: lightTheme,
  allowProposedApi: true,
  macOptionIsMeta: true,
})
```

### 终端主题

主题常量在 `src/utils/terminal-theme.ts`（`lightTheme` / `darkTheme`），组件按 `appStore.theme` 选择并监听切换。

**浅色主题的 `white` / `brightWhite` 必须与背景保持 ≥ 4.5:1 对比度**。原因：Windows 10 的 ConPTY 无法表示 bold 与反色，它假设终端是深色背景并重编码输出——

| 应用（Claude）输出 | Win10 ConPTY 输出 | 含义 |
|---|---|---|
| `SGR 1`（粗体 + 默认前景） | `SGR 1;97` | 粗体被强插 brightWhite |
| `SGR 7`（反色，输入框光标块） | `SGR 30;47` | 反色展开成黑字白底 |

若 `brightWhite` / `white` 贴近纯白，Claude Code `light` 主题的粗体文字与光标块会在浅色背景上消失；Win11 的 ConPTY 不重编码，所以该问题只在部分设备（Win10）复现。守卫测试：`tests/utils/terminal-theme.test.ts`。

**安装包随带新版 ConPTY（`src-tauri/conpty/`）**。上面那条和「Win10 上全屏渲染（`/tui fullscreen`）鼠标滚轮、点击定位、拖选自动复制全部失效」是同一个来源：Windows 自带的 ConPTY 是先解析子进程输出、再重新生成 VT 序列的，不是透明转发；鼠标上报模式（DECSET 1000/1002/1003/1006）的转发是 Windows Terminal 1.9 才加的，备用屏幕切换（DECSET 1049）的透传是 1.14 才修的，Win10 自带的 conhost 拿不到这些更新。表现：CLI 申请了鼠标上报和备用屏幕，xterm 没收到，停在普通缓冲区的非鼠标模式（滚轮无反应、拖选是 xterm 自己的选区、点击到不了 CLI；`PgUp` / `PgDn` 仍可用，因为键盘通道不受影响）。另一条相关现象：切换渲染器后 xterm 对终端查询的应答（`CSI ? 1 ; 0 c`、`DCS > | xterm.js(…) ST`）泄漏进输入框，推断也是旧 ConPTY 转发输入时拆分序列所致，未单独验证。

- **做法**：微软把新版 ConPTY 单独发成 NuGet 包 `Microsoft.Windows.Console.ConPTY`（MIT，注明支持 Win10 17763 及以上）。取 x64 的 `conpty.dll` 和 `OpenConsole.exe` 放进仓库，`installer.nsh` 把它们装到 `cc-box.exe` 同目录；`portable-pty` 的 `load_conpty` 优先加载程序目录下的 `conpty.dll`，没有才退回系统版本，所以不用改 PTY 代码。版本、来源、哈希见 `src-tauri/conpty/README.md`
- **加载的是哪一套**：启动日志 `PTY manager initialized` 之前有一行 `conpty=bundled path=…` 或 `conpty=system (no conpty.dll alongside exe)`（`pty.rs` 的 `log_conpty_source`，只判断文件是否存在）
- **排障日志**：终端上的滚轮落在终端区域时，状态（缓冲区类型 / 是否鼠标上报模式 / 滚动条元素数）变化后的第一次滚轮写一行 `wheel: buffer=… mouse=… scrollbar=…`（`XTermTerminal.vue` 的 `handleAltWheel`，只观察不拦截）。没有这行 = 滚轮事件没到 CC-Box 的监听
- **终端滚动条随缓冲区显隐**（`XTermTerminal.vue` 的 `syncScrollbar`）：普通缓冲区（输出进 scrollback）显示，备用屏幕下隐藏。xterm 6 渲染滚动条时宽度取 `scrollbar.width ?? 0`，改选项时 `width` 必须一直带着（只设 `showScrollbar` 宽度是 0，滚动条不出现）。滚动条显示时容器加 `has-scrollbar` 贴到窗口右边缘（滚动条的 14px 代替平时的 12px 右留白，否则滚动条和窗口边缘之间有空隙），隐藏时恢复留白。滑块颜色在 `terminal-theme.ts` 里显式给了（浅色黑 25% / 深色白 30%，悬停和拖动更实）——xterm 默认是前景色 20% 透明度，太淡。滚动条显示时终端容器比阅读器宽 12px，`TerminalView` 用 `.terminal-stage:has(.terminal-wrapper.active.has-scrollbar)` 让阅读器也盖到右边缘，否则终端滚动条会露在阅读器右侧
- **不在前端做接管**：曾试过「备用屏幕 + 非鼠标模式下把滚轮转成 `PgUp` / `PgDn`」，在出问题的机器上触发条件根本不成立（xterm 没进备用屏幕），已删除；同类兜底不要再加
- **`tauri:dev` 不走这套**：调试目录里没有 `conpty.dll`，用的是系统版本

### 数据绑定

```typescript
// 用户输入 → PTY
term.onData(data => { ptyInput(instance.ptyId, data) })

// PTY 输出 → Terminal（浏览器远程模式经 mapTerminalGlyphs 兜底替换，
// 见下方「终端符号兜底替换」）
onPtyOutput(({ id, data }) => { instance.term.write(isTauriEnv ? data : mapTerminalGlyphs(data)) })

// resize 同步
term.onResize(({ cols, rows }) => { ptyResize(instance.ptyId, cols, rows) })
```

### 终端符号兜底替换（浏览器远程模式）

`src/utils/terminal-glyphs.ts` 的 `mapTerminalGlyphs`：Claude CLI 输出中的媒体控制符（"⏵⏵" 提示、⏸ 暂停等，U+23EF/U+23F4–U+23FA）在移动端系统字体普遍缺字形（渲染为 tofu），桌面端有 Segoe UI Symbol 等系统回退不受影响。浏览器端在写入 xterm 前替换为字形覆盖广的等义符号（▶ ◀ ▲ ▼ ‖ ■ ●，替换前后均为 1 列，不影响布局）；仅作用于 `!isTauriEnv` 路径，桌面端原样写入。

### Ctrl+V 粘贴处理

```typescript
term.attachCustomKeyEventHandler((event: KeyboardEvent) => {
  if (event.ctrlKey && event.key === 'v') {
    event.preventDefault()
    readText().then(text => { if (text) term.paste(text) })
    return false
  }
  return true
})
```

## 终端缩放与布局刷新

### 三层架构

```
容器尺寸变化（flexbox / 窗口缩放）
  → ResizeObserver 检测 .xterm-container 尺寸变化
    → fitCurrentTerminal()（debounce 50ms，仅 trailing）
      → requestAnimationFrame → FitAddon.fit()
        → xterm.js 计算新的 cols/rows
          → term.onResize → ptyResize(ptyId, cols, rows)
```

### 核心：fitCurrentTerminal（debounce）

```typescript
const fitCurrentTerminal = debounce(() => {
  if (isMinimized || !currentDisplayTabId.value) return
  const instance = terminalInstances.get(currentDisplayTabId.value)
  if (instance) {
    requestAnimationFrame(() => instance.fitAddon.fit())
  }
}, 50) // 仅 trailing，频繁调用时只有最后一次生效
```

- **防抖**：侧边栏 CSS transition（250ms）期间连续触发只生效一次
- **最小化守卫**：`isMinimized` 为 true 时跳过，避免无意义 fit
- **仅当前 tab**：`fitCurrentTerminal` 只处理活跃 tab

### 10 个触发源

| # | 触发源 | fit 路径 | rAF | 范围 |
|---|--------|---------|-----|------|
| 1 | **ResizeObserver** | `fitCurrentTerminal()` (debounced) | 是 | 仅当前 tab |
| 2 | **侧边栏开关** | 经由 ResizeObserver（flex 布局重算） | 是 | 仅当前 tab |
| 3 | **Tab 切换** | 直接 `fitAddon.fit()` | 是 | 目标 tab |
| 4 | **字体大小改变** | watcher 直接 `fitAddon.fit()` | 否（同步） | **所有实例** |
| 5 | **视图可见性恢复** | `fitCurrentTerminal()` via nextTick | 是 | 仅当前 tab |
| 6 | **窗口缩放/最大化/半屏** | 经由 ResizeObserver | 是 | 仅当前 tab |
| 7 | **新建 Tab** | `fitAddon.fit()` after `term.open()` | 是 | 新 tab |
| 8 | **重启 Tab** | `fitAddon.fit()` after `term.open()` | 是 | 新 tab |
| 9 | **Vue ref 回调** | `fitAddon.fit()` | 是 | 对应 tab |
| 10 | **同 tab 重选** | `fitCurrentTerminal()` | 是 | 当前 tab |

### 最小化/恢复处理

```typescript
win.onResized(async () => {
  const minimized = await win.isMinimized()
  if (isMinimized && !minimized) {
    // 从最小化恢复
    isMinimized = false
    await nextTick()
    instance.fitAddon.fit()
    instance.term.refresh(0, instance.term.rows - 1) // 刷新渲染
    instance.term.scrollToBottom()                     // 滚动到底部
  } else {
    isMinimized = minimized
  }
})
```

恢复时三步操作保证布局无变化：`fit()` 重算尺寸 → `refresh()` 刷新脏区域 → `scrollToBottom()` 保持滚动位置。

### PTY 初始尺寸

`startTab` / `restartTab` 以 `cols: 80, rows: 24` 创建 PTY，随后 `fitAddon.fit()` 修正为实际容器尺寸。存在短暂窗口，PTY 可能在 resize 到达前输出内容。

## 快捷键处理机制

**应用级快捷键由 `useAppShortcuts.ts` 通过 DOM `keydown` capturing phase 统一处理；终端快捷键由 xterm.js + PTY 原生处理。**

- 应用快捷键：`window.addEventListener('keydown', handler, true)` → capturing phase 拦截 → 匹配后 `preventDefault` + `stopPropagation`
- 终端快捷键：xterm.js 通过 `onData` 发送到 PTY，由 Claude CLI 处理
- 终端视图可见性检查：`document.querySelector('[data-terminal-view]').checkVisibility()`

### 应用级快捷键

| 快捷键 | 功能 |
|--------|------|
| Ctrl+, | 打开设置 |
| Ctrl+Shift+N | 新建应用实例 |
| Ctrl+Shift+←/→ | 窗口左移/右移半屏 |
| Ctrl+Shift+R | 重启应用 |
| Ctrl+Shift+H | 回到项目列表 |
| Ctrl+=/- | 增大/减小字体 |
| Ctrl+0 | 重置字体 |
| Alt+N | 新建会话（终端可见时） |
| Alt+R | 重启会话（终端可见时） |
| Alt+↑/↓ | 切换标签（终端可见时） |

详细快捷键架构 → [docs/interaction.md](interaction.md)

## 进程生命周期

```
启动 → 环境检查 → PTY spawn → Claude CLI 运行
                              ↓
                       用户交互（双向数据流）
                              ↓
关闭窗口 → kill_all() → PTY 进程清理 → Claude CLI 退出
```
