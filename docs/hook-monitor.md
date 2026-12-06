# Hook 监控系统

通过 Claude Code Plugin 机制注入 Hook，实时采集 Claude 运行时状态，经 HTTP 发送到 CC-Box 后端，再推送到前端展示。

## 设计理念

Hook 系统只采集**对 GUI 有意义**的信息：

1. **session_id** — 关联手动创建的 Claude 会话
2. **模型** — 从 SessionStart 提取，保留供未来使用
3. **工作状态** — 用户发消息后进入 working，响应完成后退出 working

其他事件详情不在后端提取。原始 JSON 仍完整传输，架构保持可扩展。

## 架构总览

```
┌─ CC-Box 启动 ────────────────────────────────────────────────┐
│  1. 生成 plugin 文件到 ~/.cc-box/claude-plugin/               │
│  2. 启动 axum HTTP 服务器（127.0.0.1:随机端口）                │
│  3. 端口写入 OnceLock，供 PTY spawn 读取                      │
└──────────────────────────────────────────────────────────────┘

┌─ 用户启动会话 ───────────────────────────────────────────────┐
│  pty.rs spawn_claude()                                        │
│  ├─ 命令追加：--plugin-dir ~/.cc-box/claude-plugin            │
│  └─ 环境变量：                                                │
│       CC_BOX_HOOK_PORT=<端口>     ← 共享，一个 CC-Box 实例一个 │
│       CC_BOX_SESSION_ID=<pty_id>  ← 每个 PTY 唯一             │
└──────────────────────────────────────────────────────────────┘

┌─ Claude 运行中 ─────────────────────────────────────────────┐
│  Hook 触发 → report-hook.sh 执行                              │
│  ├─ 检查 CC_BOX_HOOK_PORT（未设置则 exit 0）                  │
│  ├─ 检查 curl 可用性                                          │
│  ├─ 读取 stdin（Claude 传入的 JSON）                          │
│  └─ curl POST → http://127.0.0.1:$CC_BOX_HOOK_PORT/hook      │
│         header: X-CC-Box-Session: $CC_BOX_SESSION_ID         │
│         body: <hook 事件 JSON>                                │
└──────────────────────────────────────────────────────────────┘

┌─ CC-Box Rust 后端 ──────────────────────────────────────────┐
│  hook_server.rs handle_hook()                                 │
│  ├─ 从 header 读 pty_id（区分多终端）                         │
│  ├─ 从 body 读 session_id                                     │
│  ├─ 记入远程会话表 entry.session_id                           │
│  │   （SessionEnd 时由 on_hook_payload 解除关联）             │
│  ├─ hook_events.rs：推导状态 + 提取模型                        │
│  ├─ emit "hook-event" → 前端（原始事件，诊断用）              │
│  └─ remote_state.on_hook_payload → apply_hook_event           │
│       ├─ SessionStatus 广播（手机列表页圆点）                  │
│       └─ emit "hook-status" {ptyId, working, pending,         │
│            sessionId, trigger} → 桌面/手机前端                 │
└──────────────────────────────────────────────────────────────┘

┌─ Vue 前端（桌面/手机同一份代码） ─────────────────────────────┐
│  composables/useStatusMonitor.ts — hook-status 消费者         │
│  ├─ 应用 Rust 状态机算好的 working/pending（不复制状态逻辑）  │
│  ├─ 新 pending 的 UI 决策：正看清除 / 失焦任务栏跳动          │
│  ├─ trigger=sessionStart → 分配 session_id                   │
│  ├─ trigger=userPromptSubmit → 首条 prompt 自动命名           │
│  ├─ watch 聚焦+Tab 切换 → 清除 active tab 的 pending          │
│  └─ session-viewed → 某端 attach 打开会话即"已读"，           │
│       服务端清 pending 并双端广播，各端 Tab 同步去金黄        │
│                                                               │
│  SessionItem.vue ← tab.working → 指示灯样式                   │
└──────────────────────────────────────────────────────────────┘
```

## 多终端区分

| 标识 | 来源 | 用途 |
|------|------|------|
| `CC_BOX_SESSION_ID`（= PTY ID） | spawn 时注入环境变量 | 标识**哪个终端 tab** |
| `session_id` | Claude hook 事件 JSON | 标识 **Claude 内部会话** |
| `CC_BOX_HOOK_PORT` | CC-Box 启动时分配 | **HTTP 服务器端口**（所有终端共享） |

## Plugin 文件

源文件位于 `src-tauri/plugin/`，编译时通过 `include_str!()` 嵌入二进制，运行时写入 `~/.cc-box/claude-plugin/`。

```
src-tauri/plugin/                       运行时目标 ~/.cc-box/claude-plugin/
├── .claude-plugin/                     ├── .claude-plugin/
│   └── plugin.json                     │   └── plugin.json
├── hooks/                              ├── hooks/
│   └── hooks.json     ← 11 个事件定义   │   └── hooks.json
└── scripts/                            └── scripts/
    └── report-hook.sh                     └── report-hook.sh
```

**加载方式**：`--plugin-dir` 按 session 加载，仅在 CC-Box 启动的 Claude 会话中生效。
**更新方式**：修改 `src-tauri/plugin/` 下的文件，重新编译。`hook_config.rs` 的 `write_if_changed` 检测变化后覆盖。

## 采集的事件与数据

所有事件提取定义集中在 `src-tauri/src/hook_events.rs`，前端类型在 `src/types/hook.ts`，一一对应。

### SessionStart 事件

SessionStart 是最重要的 hook 事件，包含完整的会话元数据：

```json
{
  "session_id": "abc123",
  "transcript_path": "/Users/.../.claude/projects/.../abc123.jsonl",
  "cwd": "/Users/.../project",
  "hook_event_name": "SessionStart",
  "source": "startup",
  "model": "claude-sonnet-4-6"
}
```

**提取字段**：
| 字段 | 用途 |
|------|------|
| `session_id` | payload 顶层字段，用于给新建 Tab 分配 sessionId |
| `cwd` | 真实项目路径 |
| `transcript_path` | JSONL 文件路径，可解析出 Claude 项目目录 |
| `model` | 模型标识符 |
| `source` | 启动来源：startup/resume/clear/compact |

**前端处理**（useStatusMonitor.ts）：
```typescript
if (payload.detail.type === 'sessionStart') {
  const sessionId = payload.sessionId  // 从 payload 顶层获取
  if (sessionId) {
    const data = payload.detail.data    // SessionStartData
    sessionStore.assignSessionIdByPtyId(ptyId, sessionId, data.model)
  }
}
```

**后端处理**（hook_server.rs）：
- 收到 SessionStart 时自动 `invalidate_project_path_mapping()`（只刷新**本进程**的映射缓存；hook 由跑终端的窗口进程接收，Broker 进程收不到。Broker 侧靠 `get_project_dirs` 未命中自动重建兜底，见 docs/lessons.md「Broker 映射缓存过期」）
- 记入远程会话表 `entry.session_id`（手机端 sessions.list 防重复恢复依据；SessionEnd 时解除）

### 已注册的 11 个事件

| 事件 | 提取数据 | 推导状态 |
|------|----------|----------|
| `SessionStart` | session_id(顶层), cwd, transcript_path, model, source | → idle |
| `SessionEnd` | reason | → idle |
| `UserPromptSubmit` | prompt, session_title | → thinking |
| `PreToolUse` | — | → tool_executing |
| `PostToolUse` | — | → thinking |
| `PostToolUseFailure` | — | → thinking |
| `Stop` | — | → idle |
| `StopFailure` | — | → error |
| `Notification` | — | → waiting_permission（permission_prompt / worker_permission_prompt）/ idle（idle_prompt） |
| `SubagentStart` | — | → subagent_running |
| `SubagentStop` | — | → thinking |

### SessionEnd 的会话关联解除（clear/resume）

`SessionEnd` 到达时 `on_hook_payload` **无条件清 `entry.session_id`**（不区分 reason）：该 Claude 会话不再运行于此终端——`/clear`、`/resume`（选择器窗口期可达数十秒）后手机端 `sessions.list` 不再把旧会话判为"正运行于此终端"（防重复恢复依据）；随后的新 `SessionStart` 经 `set_session_id` 重建新关联。CLI 退出类 reason（`prompt_input_exit` 等）下清除同样正确：CLI 已退出，手机端此刻恢复本就该开新 PTY。清除时无 working/pending 变化也触发 `SessionUpsert` 上报（成员模式缓存一致）。

前端 `useStatusMonitor` 按 reason 二次区分（Tab 元数据在前端）：

- `reason=clear | resume`（对话切换）：`tab.sessionId = null` 且**清空 `tab.sessionIds` 认领**——否则旧会话被该 Tab 永久占用，历史列表无法恢复
- 退出类 reason：**保留 `sessionIds`**——stopped Tab 重启走 `--resume` 继续对话，清掉会退化为新会话

### 会话显示名（session_title 消费）

`SessionStart` / `UserPromptSubmit` 事件自带官方标题 `session_title`（用户显式命名：CLI 内 `/rename`、`--name`；旧版 CLI 缺失为 None）。三路消费：

- **hook_server**：`set_display_name`（手机运行列表 `RemoteSession.name` 实时名，内存镜像；正本在 transcript JSONL）
- **前端 useStatusMonitor**：sessionStart 占位类名对齐标题；userPromptSubmit 标题优先于 prompt 自动命名；sessionEnd(clear/resume) 名重置占位
- **名称唯一源 = transcript JSONL**：`extract_session_name` 复现 CLI `listSessionsImpl` 同路径（customTitle > aiTitle > lastPrompt > summary > firstPrompt，head/tail 各 64KB、截断 200 字符）；用户重命名 = 运行中注入 `/rename` 由 CLI 写 custom-title，`rename_session` 只做实时名镜像与双端广播，**不落盘、不触发重载**（历史/近期列表下次加载自然读到）

**远程运行会话名（`sessions.list`）**：`display_name` 只覆盖显式命名，普通会话为 None（旧版 CLI 的 hook 无 `session_title`）。服务端在应答出口 `gateway::merged_session_list`（锁外）对「有 sessionId、无 name」的条目按 (cwd, sessionId) 经 `store::resolve_session_name` 从 transcript 解析——运行会话名与历史/近期列表同源同名。前端 `adoptRemoteSessions` 只取 `RemoteSession.name`，不查历史缓存补名；曾按「服务端名 → 历史缓存名 → 项目名」回退并在历史加载后 backfill，两份缓存时序对不齐，手机首页近期会话显示项目名、进终端页后才回正。不缓存解析结果（避免 CLI 侧 `/rename` 后下发陈旧名），每次列表读 N 个 transcript 头尾各 64KB，只在连接/实例变化等离散时刻触发。

### 状态机

状态由 `derive_state()` 从事件类型无状态推导（不依赖前序状态），对丢事件具有容错性。

```
idle ──[UserPromptSubmit]──→ thinking
thinking ──[PreToolUse]──→ tool_executing ──[PostToolUse]──→ thinking
thinking ──[Notification:permission_prompt]──→ waiting_permission
thinking ──[Notification:idle_prompt]──→ idle（working = false、pending = true）
thinking ──[Stop]──→ idle
any ──[SubagentStart]──→ subagent_running ──[SubagentStop]──→ thinking
any ──[StopFailure]──→ error
```

### 状态指示灯 UI

**判断优先级**（SessionItem.vue 的 dotClass）：

```
1. stopped + 非激活 → hollow ring（空心圆，已关闭）
2. stopped + 激活 → gray dot（灰色，已停止但当前选中）
3. working → green pulsing（绿色脉冲，正在工作）
4. pending + 非激活 → gold pulsing（金色脉冲，需要关注）
5. running → green solid（绿色静止，空闲运行）
6. 默认 → gray dot（灰色，无状态数据）
```

| 状态 | 颜色 | CSS 变量 | 动画 | 含义 |
|------|------|----------|------|------|
| `working` | 墨蓝 | `--status-info` | 温和脉冲 | Claude 正在处理 |
| `pending`（非激活 Tab） | 琥珀金 | `--accent-gold` | 温和脉冲 | 等待用户关注 |
| `running`（idle） | 墨绿 | `--status-success` | 无动画 | 空闲运行态 |
| `stopped`（激活） | 浅灰 | `--text-tertiary` | 无 | 已停止 |
| `stopped`（非激活） | 空心灰 | `--border-color` | 无 | 已关闭 |

**pending 的"打开过即已读"语义**：`pending` 表示"等待用户关注"，一旦任一端**打开**（attach）该会话即视为已读——`remote_state.handle_attach` 在锁窗口内把 `SessionEntry.pending` 清 false 并双端广播 `session-viewed`（`{id, data:""}`，发起端排除），各端 `useStatusMonitor` 收到后清 Tab 金黄。服务端同步清除是关键：浏览器端会话面板打开时 `sessions.list` 会用服务端 `working/pending` 覆盖本地 Tab，若服务端不清除，"手机看过又切走"会被列表刷新冲回金黄。`working`（任务实时状态）不代表"待查看"，attach 不清。

**桌面查看同样清 Rust 侧**：前端所有"本地清 pending"的入口统一走 `sessionStore.markTabViewed`——清本地 `tab.pending` 并调 `mark_session_viewed` → `REMOTE_STATE.mark_viewed` 清 Rust 侧 pending，广播 `session-viewed` 与 `SessionStatus`。入口共三处：`setActiveTab`（点击/切换到该 Tab）、`useStatusMonitor` 收到完成事件时用户正在看、`useStatusMonitor` 的聚焦/可见/激活监听。历史 bug（2026-12，修了两轮）：只有浏览器 attach 清 Rust 侧，桌面查看只清前端本地；`hook-status` 对每个 hook 事件都下发（状态没变也发），recap 的 `SubagentStop`、Stop 后 60 秒的 `idle_prompt` 等被状态机忽略的事件会把 Rust 侧的旧 `pending: true` 再推一次，已读的金黄（失焦时还有任务栏跳动）被冲回。第一轮只改了 `useStatusMonitor` 两处，漏了 `setActiveTab`（点击 Tab 查看走的就是它，且它先清本地，随后的监听器看到 pending 已 false 就不再同步）。两份 pending 必须同时清，新增清理入口必须走 `markTabViewed`。

### 首页 Recent Sessions 状态展示

`ProjectSelectView.vue` 的 Recent Sessions 列表同样展示 working/pending 状态：

- 从 `sessionStore.tabs` 读取运行中 session 的 `working`/`pending` 字段
- 通过 `sessionDotClass()` 返回 `working`/`pending`/`running`
- 样式与 SessionItem 一致（绿色脉冲、金色脉冲、绿色静止）

**IconBar session 角标**：仅显示当前项目内非激活 tab 的 pending 数量，通过 `sessionStore.getProjectTabs(cwd)` 过滤。

### 新增/修改事件的步骤

1. 在 `src-tauri/plugin/hooks/hooks.json` 注册新事件
2. 在 `src-tauri/src/hook_events.rs` 的 `extract_detail` + `derive_state` 添加分支
3. 在 `src/types/hook.ts` 添加对应类型
4. 如需消费新事件，在对应 composable 中调用 `hookStore.subscribe([type], handler)`

## 前端数据结构

### HookEventPayload（从 Rust 后端 emit）

```typescript
interface HookEventPayload {
  ptyId: string | null
  sessionId: string | null
  eventName: string
  state: ClaudeState
  timestamp: number
  detail: HookEventDetail
}
```

### TerminalTab 状态字段（session.ts）

```typescript
interface TerminalTab {
  // ...
  working: boolean    // 正在工作中（用户发消息后、响应返回前）
  pending: boolean    // 需要用户关注（响应完成但用户未看到）
  model?: string      // 模型名（从 SessionStart 提取）
  // ...
}
```

## 稳定性保障

**原则：Hook 是监控通道，不是核心功能。异常不能影响 CC-Box 和 Claude 正常运行。**

| 层级 | 保障措施 |
|------|----------|
| **脚本** | 始终 `exit 0`；curl 不可用时跳过；`--max-time 3` 限超时；hook `timeout: 5` |
| **HTTP 服务器** | 启动失败仅日志告警；handler 内 catch 所有错误；独立 tokio task |
| **PTY** | `--plugin-dir` 路径不存在时 Claude 忽略正常启动 |
| **前端** | 无 hook 事件时 `working = false`，指示灯降级为默认样式 |

## 前端状态消费（hook-status）

状态机语义**单点在 Rust** `remote_state.rs apply_hook_event`（回合保护、recap 防护、
permission 恢复等，见其测试），前端不再复刻（原 `stores/hook.ts` 事件总线已删除——
唯一消费者 useStatusMonitor 改为直连事件后无存在必要）。

`hook-status` 事件由 `hook_server.rs` 在每个 hook 事件处理后 emit_all 双端下发：

```typescript
// useStatusMonitor.ts —— 桌面/手机同一份代码，消费同一事件
onHookStatus((status) => {
  // status: { ptyId, working, pending, sessionId, trigger }
  // working/pending 直接应用（Rust 已算好）；trigger 供 UI 决策
})
```

### 状态监控模块 (useStatusMonitor)

挂载在 `TerminalView.vue`，消费 `hook-status` 事件维护 Tab 状态：

#### working/pending 状态

直接应用 Rust 状态机算好的最终值（`tab.working = status.working` 等）。
状态语义参考 Rust 侧 `apply_hook_event`：

| 事件（trigger） | Rust 状态机操作 |
|------|------|
| `userPromptSubmit` | `working = true`，开启新回合 |
| `stop` / `stopFailure` / `notification(idle_prompt)` | `working = false` + `pending = true`，回合结束 |
| `notification(permission_prompt)` | `working = false` + `pending = true`，回合不结束 |
| activity（tool/subagent/compact） | 回合内恢复 `working`；回合结束后忽略（recap 防护） |
| `sessionEnd` | `working = false`，不设 pending、不结束回合；解除 session_id 关联（见下节） |

#### pending 状态（用户注意力管理）

**设置 pending 的时机**：stop/stopFailure/notification 事件到达，且 working=true 时：

```
事件到达（stop/stopFailure/notification）
  ├─ tab.working = false
  ├─ tab.pending = true（默认设置）
  ├─ 检查三条件：聚焦 + 终端可见 + tab激活
  │   ├─ 全满足 → tab.pending = false（用户正在看，不需要提醒）
  │   └─ 不满足 → 保持 pending
  └─ 应用失焦时 → 触发任务栏跳动（requestUserAttention）
```

**清除 pending 的时机**：watcher 监听三条件变化：

```
watch([isFocused, isTerminalVisible, activeTabId])
  ├─ 三条件全满足 → 清除当前 activeTab 的 pending（markTabViewed：本地 + 同步 Rust 侧）
  └─ 其他情况 → 不清除（保留其他 tab 的 pending）
```

**设计要点**：
- 用户在首页时（`isTerminalVisible=false`），所有完成的对话都设 pending
- 用户在终端但窗口失焦时，完成的对话设 pending + 任务栏跳动
- 用户切换 tab 后，旧 tab 的 pending 保留（切换回来能看到需要关注的 session）
- 只有"用户真正看到"（三条件全满足）才清除 pending

**设计理念**：pending 代表"需要用户注意力"，只有用户真正看到才消失，确保不错过任何需要关注的对话完成。

## 文件清单

| 文件 | 职责 |
|------|------|
| `src-tauri/src/hook_events.rs` | 事件数据结构、提取逻辑、状态推导 |
| `src-tauri/src/hook_server.rs` | HTTP 服务器：接收事件、路由、emit |
| `src-tauri/src/hook_config.rs` | Plugin 文件管理 |
| `src-tauri/plugin/` | Plugin 源文件（plugin.json + hooks.json + report-hook.sh） |
| `src/types/hook.ts` | 前端类型定义（含 HookStatusPayload） |
| `src/types/session.ts` | SessionInfo 类型（含 working/pending 字段） |
| `src/composables/useStatusMonitor.ts` | 状态消费：hook-status 事件 → Tab working/pending + UI 决策 |
| `src/composables/useWindowAttention.ts` | 窗口聚焦状态 + 取消任务栏跳动 |
| `src/components/sessions/SessionItem.vue` | Tab 状态指示灯 UI |
| `src/components/ProjectSelectView.vue` | 首页 Recent Sessions 状态展示 |
| `src/components/IconBar.vue` | Session 角标（按项目过滤 pending） |
