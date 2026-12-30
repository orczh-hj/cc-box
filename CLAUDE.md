# CC-Box

针对 Claude Code 开发的多终端管理器，用 Tauri 2 + Vue 3 + xterm.js + portable-pty 直连 Claude CLI，在原生终端体验基础上增加外围功能和信息呈现。

> **本文件只放静态规则。** 会随项目变化的内容——踩坑经验、协作偏好、测试机与环境事实、发布/部署细节——分别在 [docs/lessons.md](docs/lessons.md)（经验与偏好）与各领域正本文档中，处理对应事项时按下方「详细文档」表读取。

## 核心思想

**面向 Claude Code 重度用户的多会话管理器。GUI 做增强不做替代，让 CLI 做不好的事变得容易。**

### 产品定位

- **面向谁**：已熟练使用 Claude Code CLI 的开发者，尤其是需要同时管理多个会话、多个项目的重度用户
- **解决什么问题**：CLI 在单会话交互上已经足够好，但在多会话并行、信息总览、跨会话状态追踪上力不从心
- **核心价值**：
  1. **多会话并行管理** — 一个窗口内同时运行多个 Claude 会话，快速切换、互不干扰
  2. **信息可视化增强** — MCP 工具详情等 CLI 不方便展示的信息，通过侧边栏面板呈现
  3. **工作流加速** — 快捷命令、prompt 片段、项目预设等 CLI 之外的外围辅助

### 设计原则

- **CLI 优先，GUI 增强** — 直接运行 Claude CLI 二进制文件，输入行为与原生终端完全一致；GUI 只做 CLI 做不好或做起来不方便的事
- **轻量透明** — JSON 文件存储，不引入数据库/路由/状态机；原生数据只读，GUI 配置独立保存在 `~/.cc-box/config.json`
- **功能边界** — CLI 里已经很好用的功能（对话交互、slash 命令、快捷键、模型切换），不在 GUI 里重复实现；GUI 专注于管理、可视化、辅助三类增强
- **可逆性** — 用户可随时回到纯 CLI，GUI 不修改任何 Claude Code 原生配置文件，不留副作用
- **最小依赖** — 完全兼容 Claude Code 任何更新，无需适配 SDK API；新功能通过读取原生配置文件和 CLI 命令获取

### 不做什么

- 不做 AI 补全/输入建议（CLI 已有）
- 不做 slash 命令的 GUI 封装（CLI 已有）
- 不做对话消息的结构化展示（终端原生渲染足够好）
- 不做 Claude Code 配置的编辑器（只做只读展示，编辑由 CLI/settings.json 完成）
- 不做独立的 prompt 管理系统（CLI 的 /memory 和 CLAUDE.md 已覆盖）

## 技术栈

Tauri 2.x (Rust) + Vue 3 + TypeScript + Vite + xterm.js + portable-pty + Pinia + 自定义 CSS

## 项目架构

```
cc-box/
├── src-tauri/                  # Rust 后端
│   ├── src/
│   │   ├── lib.rs              # 初始化、插件注册、Command 注册
│   │   ├── pty.rs              # PTY 管理（portable-pty 封装）
│   │   ├── commands.rs         # Tauri IPC 命令
│   │   ├── store.rs            # Claude Code 原生数据读取
│   │   ├── transcript.rs       # transcript 消息块提取（复制阅读器原文模式；Edit/Write 合成 diff）
│   │   ├── providers.rs        # Provider 管理（存储、合并、激活、cc-switch 导入）
│   │   ├── provider_protocol.rs # Provider 协议解析（地址 / 鉴权 / 模型列表，纯函数，单一实现）
│   │   ├── provider_proxy/     # Provider 本地代理（Broker 持有；协议转换 / 激活路由 / 转发 / 探测）
│   │   ├── codex_oauth/        # ChatGPT 订阅（Codex）登录：授权回调、token 刷新、落盘
│   │   ├── mcp.rs              # MCP 协议客户端（HTTP/SSE + stdio）
│   │   ├── net.rs              # 出站网关（对外 HTTP 的唯一出口：直连 / 系统代理选路）
│   │   ├── hook_events.rs      # Hook 事件数据结构与提取
│   │   ├── hook_server.rs      # Hook HTTP 服务器（接收 Claude 运行时事件）
│   │   ├── hook_config.rs      # Hook Plugin 文件管理
│   │   ├── remote_server.rs    # 远程直连服务器（axum WS + Web UI + token 认证）
│   │   ├── remote_state.rs     # 远程状态与消息处理（会话聚合、per-session 控制权、revision、广播）
│   │   ├── remote_client.rs    # 中继出站客户端（连接 relay、手机桥接、断线重连）
│   │   ├── file_transfer.rs    # 远程文件传输（分块上传/下载、票据直链、双限额、三层清理）
│   │   ├── rpc_dispatch.rs     # RPC 命令单一注册表（registry! 宏表）
│   │   ├── events.rs           # 事件单一出口（事件名常量 + emit_all）
│   │   ├── checks.rs           # 环境检查
│   │   ├── logger.rs           # 日志系统（FileLogger、文件轮转）
│   │   └── updater.rs          # 自动更新（GitHub Releases）
│   ├── plugin/                 # Claude Code Plugin 文件（编译时嵌入）
│   ├── macros/                 # cc-box-macros（#[cc_command] 写命令出口广播）
│   ├── capabilities/           # Tauri 权限配置
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── src/                        # Vue 3 前端
│   ├── api/                    # 传输层（transport 按环境选桌面/浏览器实现）+ 各 API 封装
│   ├── components/             # UI 组件（App、终端、sessions/skills/agents/mcp/plugins/files/settings 面板）
│   ├── config/                 # providerPresets.ts（生成物勿手改）+ providerCategories.ts
│   ├── stores/                 # Pinia：app、session、sidebar、config、providers
│   ├── state/sections.ts       # 状态同步中心（state-changed → loader 注册表）
│   ├── types/                  # TypeScript 类型定义
│   ├── composables/            # useAppShortcuts、useTerminalCommand、useStatusMonitor 等
│   ├── utils/                  # 平台与终端工具
│   └── styles/global.css       # CSS 变量与全局样式
│
├── remote/                     # 远程连接（协议正本 protocol/、中继 relay/、web-assets/、docs/）
├── third_party/                # 第三方许可（cc-switch MIT：协议转换来源说明与许可全文）
├── website/                    # 产品官网（独立 Vite 站点，与 src/ 零共享）
├── docs/                       # 详细文档（见下方文档表）
├── package.json
└── vite.config.ts
```

> Provider 预设生成：`npm run sync:presets -- --zip <zip路径>`，策略见 docs/provider-management.md。

## 核心数据流

```
桌面：  xterm.js ←→ transport(tauri) ←→ Tauri invoke/listen ←→ pty.rs (Rust) ←→ portable-pty ←→ Claude CLI
浏览器：xterm.js ←→ transport(remote) ←→ WS(rpc.call/session.*) ←→ remote_state/rpc_dispatch ←→ pty.rs
```

- 用户输入 → `onData` → `transport.sessionInput` → PTY writer → Claude CLI
- CLI 输出 → PTY reader → `decode_output()`（UTF-8 优先，失败回退 GBK）→ `pty-output` 事件 → `term.write()`
- 浏览器远程模式：TokenGate 认证（`#token=`/`#pair=`）→ WS → rpc.call 调 Tauri command（rpc_dispatch 白名单）；PTY 数据流走 session.create/attach/pty.input 专用消息
- Hook 监控：`hook_server.rs` 接收 CLI hook 上报 → Rust `apply_hook_event` 单点状态机 → `hook-status` 事件 → `useStatusMonitor`
- Claude CLI 启动：`platform::cli_target()` 是检查与 spawn 的唯一解析入口；失败经 `pty-error` → `appStore.cliHealth` 统一展示
- 非 anthropic 协议的 Provider：Claude CLI → `http://127.0.0.1:<port>/p/<route>`（Broker 内的 `provider_proxy`，只绑回环）→ 协议转换 → 真实上游；Claude Code 只会说 Anthropic Messages，用户操作不变

详细架构 → [docs/terminal-integration.md](docs/terminal-integration.md)、[docs/hook-monitor.md](docs/hook-monitor.md)、[docs/provider-management.md](docs/provider-management.md)「多协议与本地代理」

## 开发命令

```bash
npm install                # 安装依赖
npm run tauri:dev          # 开发模式（前端 :1420 + Rust 热重载）
npm run tauri:build        # 生产构建
npm run dev:relay          # 本地中继全链路（relay + tauri dev，改远程相关代码后必跑）
```

环境配置、代理、双仓库、测试机、远程本地测试注意事项 → [docs/development.md](docs/development.md)、[docs/lessons.md](docs/lessons.md)「环境事实」。

## 详细文档

| 文档                                                           | 内容                                                    |
|--------------------------------------------------------------|-------------------------------------------------------|
| [docs/lessons.md](docs/lessons.md)                           | **经验与偏好（动态）**：修 bug 经验、功能取舍、协作偏好、环境事实 |
| [docs/development.md](docs/development.md)                   | **定向细节手册**：环境/代理/双仓库/测试机、检查清单完整版、子进程封装、Broker、控制权、会话管理、移动端适配、mac 编辑键、i18n 陷阱 |
| [docs/测试编写原则.md](docs/测试编写原则.md)   | 项目如何编写测试                                              |
| [docs/manual-test-cases.md](docs/manual-test-cases.md)   | **手动测试条目**：自动化无法覆盖的 UI 交互与端到端测试                  |
| [docs/terminal-integration.md](docs/terminal-integration.md) | 终端集成架构、PTY 生命周期、IPC 命令与事件对照                           |
| [docs/shortcuts.md](docs/shortcuts.md)                       | 快捷键完整清单（默认绑定、作用域与冲突说明）                             |
| [docs/hook-monitor.md](docs/hook-monitor.md)                 | **Hook 监控系统**：Plugin 注入、事件采集、状态机、多终端区分、会话显示名                |
| [docs/provider-management.md](docs/provider-management.md)   | **Provider 管理**：数据结构、激活流程、通用配置合并、CRUD、cc-switch 导入    |
| [docs/provider-test-cases.md](docs/provider-test-cases.md)   | **Provider 测试条目**：9 大类 80+ 测试用例，覆盖 CRUD、激活合并、导入、UI 交互 |
| [docs/layout-design.md](docs/layout-design.md)               | 布局设计、窗口结构、色彩系统、排版规范                                   |
| [docs/components.md](docs/components.md)                     | 组件树、各组件职责与 props/events、Store 结构                      |
| [docs/interaction.md](docs/interaction.md)                   | **快捷键处理架构**、三场景输入处理、DOM 捕获期监听                         |
| [docs/capabilities.md](docs/capabilities.md)                 | **Tauri 权限管理**、查询/确认/添加 capabilities 权限的方法            |
| [docs/data-persistence.md](docs/data-persistence.md)         | 数据存储架构、文件路径、JSON 结构                                   |
| [docs/extensions.md](docs/extensions.md)                     | **扩展管理正本**：四类表单编辑器、Hook 面板、Plugin 标准市场、项目级开关、CLI 实时输出             |
| [docs/env-injection.md](docs/env-injection.md)               | **环境变量注入**：PTY 启动时注入环境变量、注入顺序、扩展方式       |
| [docs/startup-checks.md](docs/startup-checks.md)             | 启动先决条件检查、路径检测与自动保存、检查文案双语                            |
| [docs/logging.md](docs/logging.md)                           | 日志文件路径、级别策略、轮转与清理机制                                   |
| [docs/network.md](docs/network.md)                           | **出站网关**：对外 HTTP 的唯一出口、直连 / 系统代理选路规则、调用方式、踩坑         |
| [docs/release-process.md](docs/release-process.md)           | **发布外围正本**：OSS 配置、Claude CLI 版本存档、ccbox-market 发布、官网 OSS/证书、ConPTY 随包；**桌面发布流程正本在 `cc-box-release` skill** |
| [docs/website.md](docs/website.md)                           | **产品官网正本**：渲染/虚拟模块/排序/SEO/全文搜索/手机适配、部署命令与安全红线        |
| [remote/README.md](remote/README.md)                         | **远程连接设计文档**：双模式架构、统一管理、消息协议、中继部署、实施阶段 |
| [remote/docs/deploy.md](remote/docs/deploy.md)               | **中继部署指南**：构建、systemd、nginx 反代、桌面接入、本地测试、日常更新部署 |
| [remote/docs/protocol.md](remote/docs/protocol.md)           | **协议与行为规则正本**：消息定义、配对凭证、会话控制权（per-session）、文件传输与下载票据、Broker IPC             |
| [remote/docs/multi-instance-gateway.md](remote/docs/multi-instance-gateway.md) | **多实例远程实施与操作说明**：设备级 Broker 架构、窗口管理与托盘、生命周期、路由、兼容矩阵、已知限制 |
| [remote/docs/manual-test-cases.md](remote/docs/manual-test-cases.md) | **远程手动测试条目**：真机访问、状态圆点、断线重连、token 安全、快捷键工具条、窗口管理/托盘 |

外部参考：Claude Code 官方文档的本地副本在 [website/content/claude-code-docs/](website/content/claude-code-docs/)（查 Claude Code 行为与配置时先读它）、[Claude Code 线上文档](https://code.claude.com/docs/llms.txt)、[Tauri 2.x JS API 线上文档](https://v2.tauri.org.cn/reference/javascript/api/)

## 文档更新逻辑

**单一正本原则**：每个领域的实现细节只存一篇正本文档；CLAUDE.md 只放静态规则与指针，不复制正本细节、不放会变的事实。改动后按下表判去向：

### 变更 → 文档去向

| 变更类型 | 写入位置 | 写法 |
|---|---|---|
| 踩坑经验、协作偏好、被用户纠正的做法 | docs/lessons.md | 一条一段：做法 + 原因；失效即删 |
| 测试机、代理现状、环境事实 | docs/development.md「测试机与环境事实」+ docs/lessons.md「环境事实」 | 事实过期直接改 |
| 开发命令、代理、双仓库 | docs/development.md | 可复制命令 + 注意事项 |
| 新 Tauri command / 事件 / IPC | 对应正本（终端类 → docs/terminal-integration.md 对照表）+ 检查清单登记 | 补表行，不写背景 |
| 远程协议消息、控制权行为 | remote/docs/protocol.md（四处同步见检查清单） | 消息定义 + 行为规则 |
| 远程部署/操作流程、Broker 实施细节 | remote/docs/deploy.md、multi-instance-gateway.md | 步骤化，含验证命令 |
| 终端/PTY/xterm 行为变化 | docs/terminal-integration.md | 机制 + 关键函数名 |
| Hook 监控、Provider、扩展/插件市场、环境变量注入、启动检查、日志 | 各自正本（hook-monitor / provider-management / extensions / env-injection / startup-checks / logging.md） | 机制 + 数据结构 + 踩坑 |
| 快捷键 | 架构 → docs/interaction.md；清单 → docs/shortcuts.md | 架构写机制，清单写表格 |
| 权限、数据存储、布局/组件 | docs/capabilities.md / data-persistence.md / layout-design.md + components.md | 补对应条目 |
| 桌面发布流程、构建机、notes、回滚 | `.claude/skills/cc-box-release/SKILL.md`（正本） | 步骤 + 红线 |
| OSS 配置、CLI 存档、插件市场发布、官网、证书 | docs/release-process.md、docs/website.md | 步骤 + 红线 |
| 新增手动测试场景（自动化覆盖不了） | docs/manual-test-cases.md、remote/docs/manual-test-cases.md | 条目式：前置 + 步骤 + 预期 |
| 测试原则层面变化 | docs/测试编写原则.md | 原则 + 正反例 |
| 长期不变的跨会话红线 | CLAUDE.md「开发约定」 | 一条一句 + 指针到正本；只有在确认不会再变时才写入 |

### 写法规则

- 全中文、条目化，命令可直接复制执行；事实性描述以代码现状为准，写完自查与实现一致
- **正本 = 背景 + 机制 + 踩坑**，允许展开；CLAUDE.md 不展开
- 一次性分析稿、已完成的修复方案、已废弃的设计**不新增文档**，过期文档**直接删除**（git 历史可找回）并清理全部引用
- 新增/移动/删除 docs 文档必须同步更新上方「详细文档」表；表是文档体系的唯一索引

## 开发约定（红线）

- **远程操作一致性**：桌面端原生实现单点执行，远程只是触发器 + 事件同步的镜像，不另写一份执行逻辑；远程安全守卫（白名单/并发上限/独占）包住共用核心，不因统一而放宽 → [remote/docs/protocol.md](remote/docs/protocol.md)
- **不建第二份状态**：会话名唯一源 = transcript JSONL；编辑直接写 Claude 原生文件；不修改用户 Claude Code 原生配置 → [docs/hook-monitor.md](docs/hook-monitor.md)「会话显示名」、[docs/extensions.md](docs/extensions.md)
- **Provider 的真实上游地址 / Key 只在 providers.json 与 Broker 激活快照里**：非 anthropic 协议经 Broker 持有的本地代理，`~/.claude/settings.json` 只写回环地址与本机能力令牌；ChatGPT 登录的 access token 只在内存 → [docs/provider-management.md](docs/provider-management.md)「多协议与本地代理」
- **同一逻辑只留一份**（如 `spawn_pty_core`、`apply_hook_event`、`platform::cli_target()`、`pty::build_claude_args`）；两端各自需要的状态靠事件同步，不靠复制代码
- **离散操作必广播**：用户离散操作（建/关/重命名会话等）经 Rust 广播事件让对端走同一个原生函数；写命令走 `#[cc_command]` 宏出口广播 state-changed，刷新回调链不得包含写操作
- **不对 Claude Code 新版本特性做开发**：以旧版 CLI 能力为兼容基线（大量用户仍在旧版）
- **对外 HTTP 一律经出站网关 `net::global()`**（`send` / `send_blocking`），不新建 `reqwest::Client`；选路规则、必须走代理清单只有一份 → [docs/network.md](docs/network.md)
- **子进程一律经 `platform::new_command` 统一封装**（Windows 永不弹 cmd 黑窗）；不在用户项目根目录落任何锁/临时文件（锁集中 `~/.cc-box/locks/`）→ [docs/development.md](docs/development.md)
- **面向用户的后端文案走稳定 code**：Rust 返回结论码/i18n 键，前端按 locale 渲染 → [docs/startup-checks.md](docs/startup-checks.md)「检查文案与双语」
- **确认框统一走 `uiConfirm`**，禁止 `window.confirm`；破坏性操作先二次确认
- **Rust 结构体返回前端统一 `#[serde(rename_all = "camelCase")]`**
- **前端 invoke/listen 一律经 `src/api/transport.ts`**，组件禁止直接 import `@tauri-apps/api`
- 添加新 Tauri Command：commands.rs 定义 → lib.rs 注册 → api/tauri.ts 封装（并完成检查清单登记）；新增 Tauri JS API 调用须确认 `capabilities/default.json` 有对应权限 → [docs/capabilities.md](docs/capabilities.md)
- 修改项目后按「文档更新逻辑」同步文档；经验与偏好写入 docs/lessons.md，不往 CLAUDE.md 追加
- **开发任务（修 bug、做功能、分析报障）走 `cc-box-dev`**（项目级 skill，`.claude/skills/`），发布走 `cc-box-release`

### 新增功能检查清单

UI 已浏览器化（一套 UI 走桌面 Tauri / 宽屏浏览器 / 手机浏览器），新功能必须登记到对应单一注册链：

- **新 Tauri command** → `rpc_dispatch.rs` 的 `registry!` 宏表登记（`read()` / `write(Sect)` / `write(None)`），或 `EXCLUDED` 显式排除
- **新写命令** → registry! 登记 `write(Sect)` + 函数标 `#[cc_command(write = "sect")]`（写而不广播用 `#[cc_command(write)]`）
- **新事件** → `events.rs` 常量 + `emit_all`；远程会话类事件用 `remote_state::emit_event` / `emit_event_ex` / `emit_desktop_only`
- **新协议消息** → `remote/protocol/` 四处同步：crate 定义 → protocol.ts → samples/ → remote/docs/protocol.md
- **新 Broker IPC 操作**（`gateway_proto.rs` 的 `BrokerOp`）→ `broker::control_with_payload` + `broker_client::dispatch` + `remote/docs/protocol.md`「设备级 Broker IPC」；RPC 登记的命令不带 `AppHandle`，跨端同步走 `state-changed`
- **CLI 启动参数** → 只改 `pty::build_claude_args`；**CLI 进程启动** → 目标只由 `platform::cli_target()` 决定
- 守卫测试、背景与踩坑 → [docs/development.md](docs/development.md)「新增功能检查清单（完整版）」

## 测试要求

- **每次修改必须做测试决策，但不必须新增测试**：改到的行为已有测试保护就复用；没有且有风险才新增；没有风险就不写。「不写测试」是正常结论，禁止凑数
- **默认不写**：纯 UI 摆放/顺序、样式、文案；无业务约束的默认值；简单 getter/setter、无逻辑转发；编译器/类型系统/第三方库已保证的行为。默认值本身是契约（安全、资源限额、兼容）时除外
- **断言必须有独立真值来源**：期望值来自协议规范、业务规则、手算字面量、历史 bug，不从实现里抄（抄成字面量也算自闭环）。写前过四项检查：能拦哪个具体 bug、不看实现能否推出预期、换种正确实现还能过吗、红了能否定位
- **bug 修复必须先写测试复现**，确认失败后再修复；依赖真实环境难以自动复现的允许例外，但要说明原因和验证方式
- **现有测试红了先怀疑实现**：改断言必须有需求/契约变更的依据；禁止放宽断言、加 mock 绕过、skip、吞异常
- **自动测试优先**：能用自动测试覆盖的场景必须写成自动测试；手动测试仅记录自动化无法覆盖的场景 → [docs/manual-test-cases.md](docs/manual-test-cases.md)
- **测试文件独立存放**：前端 `tests/`（`npm test`）；后端 `src-tauri/src/tests/`（`cd src-tauri && cargo test`）
- **基础设施**：前端 Vitest + jsdom + `@tauri-apps/api/mocks`（mockIPC）；后端 `#[cfg(test)]` 模块、被测函数 `pub(crate)`
- **命名**：英文函数名 `Feature_SubFeature_SeqNum` + 中文注释；测纯函数、数据转换、解析、状态管理、边界与错误路径
- 编写原则详情 → [docs/测试编写原则.md](docs/测试编写原则.md)
