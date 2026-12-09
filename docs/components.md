# 组件结构

## 组件树

```
App.vue
├── TitleBar.vue                    # 自定义标题栏（Windows 去除原生装饰）
├── SettingsOverlay.vue             # 全局设置浮层
├── DeviceSwitcherDialog.vue        # 浏览器模式多设备切换弹窗（remote/DeviceList.vue 复用设备列表）
├── TerminalView.vue                # 终端主视图（常驻 DOM，v-show 控制）
│   ├── IconBar.vue                 # 左侧图标栏（面板切换入口）
│   ├── SidebarPanel.vue            # 侧边栏面板容器
│   │   ├── SessionsPanel.vue       # 会话管理面板
│   │   │   ├── SessionList.vue
│   │   │   └── SessionItem.vue + SessionStatus.vue
│   │   ├── SkillsPanel.vue         # Skills 面板
│   │   ├── AgentsPanel.vue         # Agents 面板
│   │   ├── McpPanel.vue            # MCP Servers 面板
│   │   ├── PluginsPanel.vue        # Plugins 面板
│   │   └── FilesPanel.vue          # 文件传输面板（浏览器远程模式专属；上传/下载两 section）
│   ├── TerminalHeader.vue          # 终端标题栏（会话名 + 返回按钮；项目名由标签页 title 承载）
│   └── XTermTerminal.vue           # xterm.js 终端核心
│
│   （以下仅手机端 ≤768px 触屏渲染，由 XTermTerminal/终端容器挂载）
│   ├── QuickKeyBar.vue             # 快捷键工具条（Esc/Tab/Enter/换行/方向键 + 键盘开关/选择复制/输入）
│   ├── KeyboardPanel.vue           # 键盘面板（三模式：原生键盘/快捷键/电脑键盘；快捷键首组 CC-Box 应用命令走 action 不发字节）
│   └── VirtualKeyboard.vue         # 软键盘核心（vkeyToBytes 映射、Shift 上档、全角切换、退格长按连发）
│
├── WelcomeView.vue                 # 欢迎引导页（覆盖层，无收藏项目时）
└── ProjectSelectView.vue           # 项目选择页（覆盖层，有收藏项目时；左侧近期会话：运行中 Tab × 关闭，UI 同侧边栏 SessionItem；历史会话不给操作按钮，删除入口只在侧边栏 History）
```

状态同步中心（非组件，App.vue 消费）：`src/state/sections.ts` — state-changed section → loader 注册表。登记项：skills/agents/mcp/plugins（sidebar loader，plugins 级联子项）、providers/config（对应 store loader，设置面板打开期间 defer 暂存关闭补刷）。API：`registerSectionLoader` / `applyStateSection` / `flushPendingSections` / `registeredSections`（state-resync-needed 全量重拉遍历用）。

## 组件详情

### App.vue — 视图切换 + 环境检查

- 管理三个视图：`welcome` / `projects` / `terminal`
- TerminalView 使用 `v-show` 常驻 DOM（保持 PTY 和终端实例不销毁）
- WelcomeView/ProjectSelectView 使用 `v-if` 覆盖层叠加在终端之上
- 环境检查失败时显示全屏遮罩
- 初始化：hook store、快捷键监听、自动更新检查
- state-changed 订阅只转发到状态同步中心（`src/state/sections.ts` 查表分发：section → loader、级联、暂存——新功能在注册表加一行，不改本组件）
- 浏览器模式 document.title 跟随当前项目（多标签页区分；桌面窗口标题由 Tauri 管理）

### XTermTerminal.vue — 终端核心

职责：
- 管理多个终端实例（Map<tabId, TerminalInstance>）
- 加载 FitAddon、SearchAddon、WebLinksAddon、SerializeAddon
- 双向数据绑定：onData → ptyInput，onPtyOutput → term.write
- Tab 创建/切换/重启/关闭
- Ctrl+V 粘贴处理
- 会话匹配轮询（通过 sessionStore）

Props：
- `fontSize: number` — 终端字号

Events：
- `ptyStarted(tabId, ptyId)` — PTY 启动成功

### TerminalView.vue — 终端主视图

布局：
```
┌────┬──────────────┬───────────────────────────┐
│Icon│  SidebarPanel │  TerminalHeader (38px)     │
│Bar │  (sessions/   ├───────────────────────────┤
│(40px│  skills/     │                           │
│    │  agents/      │  XTermTerminal (flex:1)   │
│    │  mcp/         │                           │
│    │  plugins)     │                           │
└────┴──────────────┴───────────────────────────┘
```

职责：
- 组合 IconBar、SidebarPanel、TerminalHeader、XTermTerminal
- 管理会话操作（新建/切换/重命名/恢复/关闭）
- 监听 cwd 变化，加载项目配置和历史会话
- 初始化 `useWindowAttention`（窗口聚焦状态）和 `useStatusMonitor`（hook 事件→Tab 状态）
- 阅读器模式：`TerminalHeader` 最左侧按钮切换 `readerOpen`；`.terminal-stage` 里 `XTermTerminal` 与 `TerminalCopyReader` 共用同一个框；`pollCopyFollow` 在打开期间轮询会话文件版本戳并刷新 `copyMessages`

### TerminalCopyReader.vue / TranscriptView.vue / TranscriptToolCall.vue — 阅读器模式

铺满终端区域（`.terminal-stage` 内 absolute inset:0，z-index 5），终端在下层照常接收输出；手机端 QuickKeyBar 仍在它下方。没有顶栏和按钮，切换靠 header 的按钮，复制走系统原生选择。

- `TerminalCopyReader`：顶部一行提示、滚动与翻页（向上翻页保持视口）、自动跟随的贴底规则（停在底部贴底；向上翻阅时攒住新消息，浮标 `cr-new` 报条数）、左侧灰点列表
- `TranscriptView`：消息序列。用户发言背景块、Claude 正文圆点 + markdown、思考折叠、读/搜索折叠组、工具调用、压缩边界（`showHistory`）、中断 / 轮次耗时 / 错误行、进行中提示行（`working` prop，working 时末尾一行 `✻ Brewing… 40s`）；渲染结果缓存在 `rendered`（按 `消息id:块下标`，只渲染新出现的块）
- `TranscriptToolCall`：一次工具调用。调用行（`toolDisplayName` + `toolUseSummary`）、结果行（`toolResultSummary`，没有摘要时给输出预览；展开后预览让位，摘要行保留）、展开后的完整内容（顶部完整命令 / 入参块 `toolUseDetail`，与结果行同列缩进）；`open` 是组件内状态，按 key 保持

呈现规则正本 → [docs/interaction.md](interaction.md)「原文模式规则」。

### IconBar.vue — 左侧图标栏

固定宽度 40px，提供面板切换入口：
- Sessions、Skills、Agents、MCP、Plugins 图标按钮
- Settings 按钮
- Open Folder 按钮（桌面专属）
- 浏览器模式：Files 按钮（设备切换只在首页，避免手机底栏拥挤）
- 手机断点：底栏左侧面板组可横向滚动（隐藏滚动条），右侧 Files/Settings 固定不收缩；按钮宽度 36px、间距 4px 以节省横向空间

### SidebarPanel.vue — 侧边栏面板

根据 `sidebarStore.activePanel` 显示对应面板内容，支持 `v-show` 切换（保留各面板状态）。

### DeviceSwitcherDialog.vue / DeviceList.vue — 多设备切换（浏览器远程模式专属）

`DeviceSwitcherDialog` 全局挂载于 App.vue，只由**首页**（ProjectSelectView / 无项目时的 WelcomeView）右上角设备按钮打开（`useDeviceSwitcher` 单例状态）；终端页 IconBar 不放设备入口，避免手机底栏拥挤。`DeviceList` 复用同一列表 UI：名称、LAN/中继、令牌无效、当前设备高亮、移除配对（当前设备不显示移除按钮；其他设备 × 需二次确认）；TokenGate 也使用它。选择设备调用 `remoteTransport.activateDesktop`（同 origin 原地重连，跨 origin 跳转）。切换成功后 `remote-connected` 携带 `deviceChanged=true`，App 调用 `sessionStore.resetRemoteTabs()` 丢弃上一台设备的 Tabs/历史缓存（不 kill 远端 PTY）。

### TokenGate.vue — 浏览器远程认证门

两种挂载：认证完成前的首屏（`autoBoot` 默认 true，调 `remoteTransport.boot()`）与主 UI 之上的失效覆盖层（`:auto-boot="false"`，App.vue 的 `remoteAuthLost` 控制，不销毁主 UI）。内容 = 按失败原因选的标题与说明 + 分步扫码指导 + 复用的 `DeviceList`；**不提供 token 输入**。在途（连接/认证/重连）显示 spinner，断开累计超过 10s（`useConnHealth` 的 `overlay` 层级）退出 spinner 给指导，自动重连仍在后台进行。失败原因来自 `remoteTransport.failReason`；只有令牌失效才提「刷新密钥」。规则见 remote/docs/protocol.md「配对与凭证入口」。

### FilesPanel.vue — 文件传输面板（浏览器远程模式专属，IconBar `v-if="!isTauriEnv"` 守卫）

上传（手机 → 桌面 `.cc-box-files/`）与下载（授权项目内文件 → 手机）两 section，状态机 idle/transferring（进度+取消）/done/error。**职责分层**：分块循环/重试≤2/取消在 `src/api/fileTransfer.ts`（uploadFile/downloadFile/quotePath），本组件只做状态机与展示。

- 上传完成：仅当活动终端仍是发起时的 ptyId 且 running 才 `sendTerminalCommand(quotePath(targetPath))` 插入（防串终端；路径转义三档：裸/双引号/单引号）
- 下载：路径输入 + 项目内简易浏览器（`file_list`，入口=活动 Tab 项目根，回上级到根为止；文件点选回填不自动下载）；保存走 `saveBlobToFile`（utils/platform.ts，a[download]）
- 限额：挂载时 `file_transfer_limits` 拉取，按 `remoteTransport.viaRelay` 选档展示；中继常显流量成本提示
- 错误映射：超限 / 项目外路径 / 源文件已变化 / 超时等本地化文案（控制权被占分支已随全局控制权退役删除）

### TitleBar.vue — 自定义标题栏

Windows 平台去除原生装饰后自定义的拖拽区域 + 窗口控制按钮。

## Store 结构

### app.ts — 应用状态

```typescript
cwd: string                           // 当前工作目录
theme: string                         // 主题
fontSize: number                      // 终端字号
pendingResume: PendingResume | null   // 待恢复会话信息
checkResults: CheckResult[]           // 环境检查结果
cachedProjects: Project[]             // 项目列表缓存（分页）
cachedRecentSessions: SessionInfo[]   // 近期会话缓存
defaultClaudeOptions: DefaultClaudeOptions  // 持久化默认启动参数
claudeOptions: ClaudeOptions          // 当前启动参数
```

方法：loadAppConfig、runChecks、loadCache、loadMoreProjects、setCwd、setFontSize、getClaudeArgs 等

### session.ts — 会话管理

```typescript
// Tab 数据模型（跨越 PTY 生命周期的稳定 UI 单元）
interface TerminalTab {
  tabId: string              // 稳定 ID
  projectPath: string
  ptyId: string | null       // PTY 进程 ID（停止时 null）
  sessionId: string | null   // Claude session ID（匹配后赋值）
  name: string
  status: 'starting' | 'running' | 'stopped'
  createdAt: number
  lastActiveAt: number
  working: boolean           // 正在工作中（用户发消息后、响应返回前）
  pending: boolean           // 需要用户关注（响应完成但用户未看到）
  model?: string             // 模型名
}

tabs: Map<string, TerminalTab>        // 所有 Tab
activeTabId: string | null            // 当前活跃 Tab
historySessions: HistorySession[]     // 未被 Tab 占用的历史会话
```

方法：createTab、setTabPty、handlePtyExit、closeTab（关闭后静默同步该项目的历史缓存 `syncHistory`：新建 / `--resume` 换了 id 的会话立即回到「历史」；不切当前展示的项目、不置 loading、全部到齐才写缓存）、assignSessionIdByPtyId、adoptRemoteSessions（远程会话采纳：Tab 名唯一来源 = 服务端 `RemoteSession.name`，不查历史缓存；无名时有 sessionId 用占位名、否则项目名；已有 Tab 仅占位类名被服务端名对齐，用户改过/自动命名的不动；兼容旧桌面端（不解析 transcript、name 恒缺）：占位名 Tab 经 `resolvePlaceholderNames` 走只读 `get_session_details` 按 transcript 补名，按 sessionId 去重）

### sidebar.ts — 侧边栏状态

```typescript
activePanel: SidebarPanelType  // 'sessions' | 'skills' | 'agents' | 'mcp' | 'plugins' | 'files' | null
panelVisible: boolean
showSettings: boolean
// 预加载数据
skills: SkillInfo[]
agents: AgentInfo[]
mcpServers: McpServerInfo[]
plugins: PluginInfo[]
updateInfo: UpdateInfo | null
```

方法：togglePanel、loadAllSidebarData、openSettings

### config.ts — 项目配置

```typescript
projectConfig: ProjectConfigResult | null  // 当前项目 Claude 配置（只读展示）
```

方法：loadProjectConfig（带缓存）

## 色彩系统

主色调：**墨蓝 + 琥珀金**，温暖米灰基底。

```css
/* GUI 层 */
--bg-primary: #faf9f6;        /* 温暖米灰 */
--accent-primary: #1e3a5f;    /* 深邃墨蓝 */
--accent-gold: #d4a574;       /* 琥珀金 */

/* 状态语义色 */
--status-success: #3d8c6e;    /* 墨绿 */
--status-info: #2a5082;       /* 墨蓝 */
--status-warning: #c4964a;    /* 琥珀 */
--status-error: #c45c4a;      /* 赭红 */

/* 终端层 */
--terminal-bg: #f8f9fa;       /* 浅灰背景 */
--terminal-fg: #1a1816;       /* 深炭灰文字 */
```
