# CC-Box 远程连接协议

协议正本双端定义：Rust crate `remote/protocol/src/lib.rs`（桌面/relay 用）与 TypeScript `remote/protocol/protocol.ts`（浏览器 UI 用）。固定 JSON 样例在 `remote/protocol/samples/`，由 Rust 测试与 Vitest 契约测试（`tests/remote/protocol.test.ts`）共同执行，保证两端序列化不漂移。

> **行为规则唯一权威**：会话控制权（谁能操作哪个会话、如何抢占）、revision 过滤等**行为规则以本文档为正本**；README（设计背景）、CLAUDE.md（索引）、manual-test-cases（测试步骤）中的相关描述均为摘要引用，如有不一致以本文档为准，且不应在别处复述完整规则（防多处维护漂移）。

**协议变更检查清单**（改任何消息时逐项核对）：共享 crate 定义 → protocol.ts → JSON 样例与契约测试 → 本文档。

- 版本：`PROTOCOL_VERSION = 1`（`hello` / `hello.ok` 握手校验）
- 中继（relay）不解析 payload，应用层消息升级无需动 relay 二进制

## 消息总表

### 手机 → 桌面（ClientMessage）

| type | 字段 | 说明 |
|---|---|---|
| `hello` | `ver, client, token, name?, replaces?, clientId?` | 认证握手。token 三种：局域直连 = 桌面静态 token（连接层等值校验）；中继 = token v2 `<device_id>.<secret>`（relay 按前缀路由，**secret 由桌面 Hello 分支校验**——命中配对 pending 时固化为持久设备，LRU 上限 16）；**下载票据** = `<device_id>.<ticket>`（同格式复用 relay 路由，桌面命中票据表即建立受限会话，只允许 `file_download_ticket_chunk` 与 `ping`）。`name` 为浏览器端由 userAgent 推导的设备标签（如 `iPhone · Safari`，可选，旧手机不发）：桌面在该设备尚无标签时记为默认显示名，用户手动改过的名字不被覆盖；`replaces` 为这次配对替换掉的旧凭证（token v2 的 secret，可选）：同一浏览器重新扫码后随每次 hello 上报，桌面移除旧条目、新条目沿用其名字与配对时间；`clientId` 为手机端稳定身份（可选，只在中继配对凭证的连接上发送），桌面据此合并同一台手机的重复条目（均见下方「配对与凭证入口」） |
| `sessions.list` | `{}` | 拉取运行中会话列表 |
| `projects.list` | `{}` | 可操作项目白名单（Claude 已运行项目 + 显式授权项目 `config.authorizedProjects`，隐藏过滤、去重） |
| `session.create` | `path, sessionId?, skipPermissions?, customArgs?, instanceId?` | 新建（无 sessionId）或恢复（--resume sessionId）会话。白名单 = Claude 已运行项目（~/.claude/projects 扫描）**或显式授权项目**（打开项目 = 授权：任一端打开项目时前端对未知项目调 `authorize_project` 写入 config.authorizedProjects——否则全新项目远程首次建会话必被拒，与桌面不一致）。`instanceId`（可选）为窗口路由：Broker 按此转发到对应 GUI 成员；不带 = 路由到最近注册的默认成员，无成员时返回 `session.create.failed` |
| `session.kill` | `id, quiet?` | 关闭会话（ptyId）。显式关闭：先广播 `remote-session-closed` 再 kill（各端联动删 Tab），与桌面 `pty_kill` 双路径同语义；`quiet=true` 为重启场景内部清理——不广播 closed（各端保留 Tab 等 respawn，pty-exit 只置 stopped） |
| `sessions.history` | `path` | 项目历史会话（恢复入口） |
| `session.subscribe` | `id` | 只读订阅输出（附回放快照） |
| `session.unsubscribe` | `id` | 取消订阅 |
| `session.attach` | `id, cols, rows` | 接管会话（附回放快照 + resize）。**attach 即抢占**（后到优先）：旧持有者（桌面或其他远程）收到 `session-taken-over` 遮罩广播并保留订阅继续收输出；不同连接可同时 attach 不同会话互不干扰。**同一连接同一时刻只保留一个焦点会话**：浏览器切 Tab 时先对旧会话 detach（随后 subscribe 保留输出）再 attach 新会话 |
| `session.detach` | `id` | 归还终端给桌面（active → Desktop + 移除订阅）。切 Tab 场景由客户端紧跟 `session.subscribe` 保留后台输出；本端主动释放时不得按「断开」处理 Tab |
| `pty.input` | `id, data` | 输入注入（仅该会话 active 持有连接生效） |
| `pty.resize` | `id, cols, rows` | 终端尺寸（仅该会话 active 持有连接生效） |
| `ping` | `{}` | 30s 心跳 |
| `rpc.call` | `id, cmd, args` | RPC 桥：调白名单 Tauri command（rpc_dispatch 宏表；写命令不做控制权互斥，靠白名单 + revision 排序 + state-changed 广播收敛） |
| `controller.takeover` | `{}` | **deprecated**：全局控制权已 per-session 化（attach/claim 即会话级抢占）。服务端对旧版缓存 UI 的本消息 no-op 忽略 |

### 桌面 → 手机（ServerMessage）

| type | 字段 | 说明 |
|---|---|---|
| `hello.ok` | `ver, deviceName, connId, controller?, revision, downloadScope?, platform?` | 认证通过（桌面设备名）。`connId` = 本连接唯一标识；`controller` = **deprecated**（全局控制权已 per-session 化，服务端恒不发/缺省，旧端缓存 UI 解析为 null=无人持有即不遮罩，勿再消费）；`revision` = 状态版本基线（旧桌面端缺省 0）；`downloadScope` = 票据连接的下载范围 `{fileName, size}`（普通连接缺省）；`platform` = 目标电脑 OS（`windows`/`macos`/`linux`），手机键盘据此显示平台键名（Alt/Option、Win/Cmd），旧桌面端缺省按 Windows 显示 |
| `hello.error` | `error` | 认证失败。`invalid token`（relay 格式校验或桌面拒绝 secret）→ 前端停止重连、标记设备失效、显示重新配对指导；`relay busy`（连接数上限）→ 瞬态，前端按退避重连 |
| `sessions` | `list: RemoteSession[], revision` | 运行中会话列表 + 状态版本快照（全量刷新基线）。多实例时为设备级聚合（按 `instanceId/instanceName` 分组，见 RemoteSession）；旧桌面/单实例缺实例字段，手机端降级平铺 |
| `projects` | `list: RemoteProject[]` | 项目列表 |
| `session.created` | `id, path` | 新建成功（id = ptyId） |
| `session.create.failed` | `error` | 新建失败 |
| `history.sessions` | `list: RemoteHistorySession[]` | 历史会话 |
| `session.subscribed` | `id, tail` | 订阅成功，`tail` = 回放快照 |
| `session.unsubscribed` | `id` | 退订确认 |
| `session.attached` | `id, cols, rows, tail` | 接管成功，`tail` = 回放快照（attach 即抢占该会话 active） |
| `session.attach.denied` | `id, reason` | attach 被拒（现仅 `session not found`：会话已退出） |
| `session.detached` | `id, reason` | 归还确认（`self` = 本端主动 detach；`instance disconnected` = 宿主窗口/成员断开）。桌面 claim 不再发本消息，改发 taken-over |
| `session.status` | `id, working, pending` | hook 状态机变化 |
| `session.exit` | `id` | 会话退出 |
| `pty.output` | `id, data` | 增量输出流 |
| `pong` | `{}` | 心跳回复 |
| `rpc.result` | `id, ok, data?, error?` | RPC 应答 |
| `rpc.event` | `name, payload` | 控制面事件隧道（与 Tauri 事件同构）：`state-changed`（写命令状态广播）、`session-taken-over`（会话被抢占或桌面 claim 收回，payload `{id}`；广播排除接管者）、`session-reclaimed`（会话归还桌面，桌面端清遮罩；桌面 claim 仅单发桌面，避免清掉远程刚收到的 taken-over）、`remote-session-created/closed`（会话建立/显式关闭联动）、`session-renamed`、`session-viewed`（attach 打开即已读，服务端清 pending 并双端广播）、`hook-status` 等 |

## 配对与凭证入口（URL fragment）

浏览器页面只经 URL fragment 取得凭证，不提供令牌输入框。优先级：`?dl=` 票据 → `#pair=<连接码>` → `#token=<令牌>` → 已保存设备中同 origin 最近一台。凭证读取后立即用 `replaceState` 从地址栏抹掉（只消费一次，不留在历史记录里）。

- **页面已打开时同样生效**：地址栏打开只差 fragment 的链接是同文档导航、不重载页面，前端监听 `hashchange` 重新走同一入口（票据页除外）。首次进入页、失效覆盖层、主 UI 的离线重连循环三种状态下都会切到新凭证；票据页不响应
- **后到的选择作废在途结果**：每次建连选择（URL 凭证、设备列表切换）递增建连序号；`/api/pair` 请求返回时序号已变则丢弃结果。连续两次凭证变化、或配在途时用户手动选了别的设备，都只认最后一个
- **已连接时配对失败不打断现有连接**：只发本地事件 `pair-failed` 提示。未连接时进入 `denied` 并按原因给指导
- **`/api/pair` 错误 → 失败原因**：`too many attempts, try later` → `pair-locked`；`device offline` → `pair-device-offline`；`invalid or expired code` → `pair-rejected`；请求本身失败 → `pair-network`
- **连接码一经提交即被消费**，设备离线时也一样（relay 先移除码再查设备在线）。因此任何配对失败的指导都是「更新连接码后重扫」，不能重试同一个码
- **中继下「刷新密钥」立即提示**：桌面端把旧 device_id 记入 `retiredDeviceIds`（持久保存，每次注册用 `retiredIds` 上报），relay 对名单内身份的 hello 回 `device.status {online:false, rotated:true}`，前端停止重连、按 `identity-rotated` 给重扫指导。名单是 relay 内存态，重启后桌面重新注册即恢复；恢复前的窗口仍是普通离线
- **设备码（`deviceCode`）识别同一台电脑**：桌面端生成一次、永不变（刷新密钥也不换），经 `hello.ok.deviceCode` 与 `/api/pair` 应答的 `deviceCode` 下发。手机把它记在设备条目上，同 origin 下设备码相同的旧条目被新条目取代——刷新密钥后重新配对不会出现两台「主机」。旧桌面不下发，旧条目在下次连上后才拿到设备码
- **同一浏览器重新扫码不重复占位**：每次扫码都是一次新配对（新 secret），桌面端认不出「同一台设备」。手机端覆盖同设备的旧条目时把旧 token 的 secret 记在条目上（`replaces`），之后每次 hello 都带上；桌面收到后移除旧条目，新条目沿用旧条目的手动名字 / 自动标签 / 配对时间（`remote_client::replace_paired_device`，旧条目不存在时 no-op）。能说出旧 secret 即证明是它本人在换凭证。覆盖不了的情况：浏览器凭证已被清掉（站点数据被清理）后的重扫——那时手机自己也不知道上一条是谁，旧条目仍需手动移除。relay 把 hello 当原始 JSON 透传，不用更新
- **手机端稳定身份（`clientId`）**：与桌面 `deviceCode` 对称——手机浏览器生成一次、永不变（`getClientId`，单独存 `localStorage['ccbox-client-id']`，与设备列表分离：列表被删除 / LRU 淘汰不影响身份；存储被禁用时读抛错要兜住、本次页面会话内缓存同一值），**只在中继配对凭证的连接上**随 hello 上报：LAN 直连所有手机共享静态 token、无已配对列表，带了没用却在手机上留持久标识；票据连接不是配对设备且禁止落盘。桌面 `remote_client::adopt_client_id`，是否需要进入由 `verify_relay_token_detail` 用已读出的配置快照判定（已记同一 clientId 的常规 hello 不进写锁、不多读配置），合并与回填在同一次 `mutate_paired_devices` 内完成：
  - **合并（删旧条目）只在扫码后的首次连接**（`fresh` = 本次 hello 刚把 secret 固化为持久设备，持配对码即桌面用户授权）：已配对列表里另有 `clientId` 相同的旧条目 → 移除旧条目，新条目沿用其名字 / 标签 / 配对时间 / 身份（字段清单与 `replaces` 路径共用 `inherit_paired_entry`）
  - **非首次连接不得动别人的条目**：clientId 不做鉴权（公开随机数，relay 运营方明文可见），若每次 hello 都允许合并，任何一台已配对设备报别人的 clientId 就能把对方永久踢出配对名单（对方 secret 条目被删 → 之后 hello 直接 invalid token）。此时没别的条目占这个 clientId 才回填自己（已配对的旧手机首次带 clientId 上线即补齐）；已被占 → 什么都不做（回填会埋下「下次重扫把对方并掉」的坑）
  - 与 `replaces` 互补：`replaces` 要求手机还留着旧条目，本路径不要求（手机侧删过条目、被 LRU 淘汰后重扫仍合并）；两者都在时先走 `replaces`，`clientId` 无旧条目可并、只回填。已知不合并的情况：secret 经 relay fallback `pair.granted` 先于首次 hello 落盘（relay 在扫码与首连之间重启）——那时 hello 不是 fresh
  - 解不了的情况：同一手机换浏览器（微信内置 → Safari）、站点数据全清，clientId 必丢，等同新设备。不做 localStorage 之外的多份冗余——同 origin 的各类存储同属一个淘汰桶（Chrome 按 origin 整体清、Safari ITP 一并删），冗余几乎无收益。兼容：旧手机不发走 `replaces`；新手机 + 旧桌面时未知字段被忽略，不退化；relay 透传不用更新

无消息结构变更（`hello.ok` 新增可选字段，旧端忽略）。

## 会话控制权（per-session active）与 revision

**冲突单位是单个会话的输入流，不是整台设备**——每个 PTY 会话独立归属（`remote_state.rs` `SessionEntry.active: ActiveView`，`Desktop | Remote(connId)`），不同设备可同时操作不同会话。离散写命令（rpc write）不做控制权互斥（靠白名单 + revision 排序 + state-changed 广播收敛）：

- **attach 即抢占**（后到优先，单用户多设备无协商）：`session.attach` 无条件把该会话 active 置为发起连接；旧持有者收到 `session-taken-over` 遮罩广播（payload `{id: ptyId}`，排除接管者自己）并**保留订阅**继续收输出（被接管=暂时不显示，不是断流），随时可重 attach 抢回
- **同一连接单一焦点**：一个浏览器连接同一时刻只持有一个 active 会话（手机一次只看一个终端）。切 Tab 由前端先 `session.detach` 旧会话并立刻 `session.subscribe` 保留输出，再 attach 新会话；旧会话 active 归还桌面并清遮罩。不同连接之间仍可各自持有不同会话
- **输入独占**：`pty.input` / `pty.resize` 仅该会话 active 持有连接生效（被抢占/断连归还后 active 不再匹配，旧持有者输入静默丢弃）
- **桌面收回**：桌面 `pty_claim` command 无条件收回单个终端（向旧持有者发 `rpc.event session-taken-over` 遮罩 + **仅桌面端** `session-reclaimed` 清遮罩 + 恢复桌面尺寸）；订阅保留、输出继续同步，旧持有者可随时重新 attach 抢回。旧实现发 `session.detached` 会让对方把 Tab 置 stopped（断开但仍见内容），已废弃
- **断连归还**：连接断开自动归还其接管的全部会话（active → Desktop + `session-reclaimed` + 恢复桌面尺寸），其他设备可立即重新 attach
- **旧版兼容**：旧版缓存 UI 发 `controller.takeover` → 服务端 no-op；等 `controller-changed` 永远等不到 → `hello.ok` controller 缺省解析为 null=无人持有，不遮罩，行为正确
- **revision**：每次状态变化（写命令广播、会话建关）+1，附在 `state-changed`（写命令统一状态广播，payload `{id: section, data: revision}`）与 `hello.ok` / `sessions` 下发；前端单调过滤（不大于已应用版本的事件丢弃），防止旧事件乱序覆盖新状态。**版本跳变**（到达 revision > 已应用+1，中间事件可能丢失——如全量应答基线先于在途事件入队）时不丢弃该事件，并触发一次**权威重同步**（前端全 section 重拉，transport 广播 `state-resync-needed`），兜底乱序漏刷。**服务端保序**：`emit_state_changed` 的 revision 取号与入队在同一锁窗口完成（跨线程并发时到达序 = 取号序，回归测试 `Controller_并发广播到达序revision严格递增` 守卫）——否则低版本事件后到被前端过滤丢弃，状态永久丢失

## 写命令统一状态广播（state-changed）

任何一端（桌面或远程）执行写命令（开关 skill/agent/mcp/plugin、Provider CRUD/激活、配置保存）成功后，广播 `rpc.event("state-changed", {id: section, data: revision})`（桌面经 Tauri emit 同构下发），全端按 section 权威刷新。

- **广播执行**：`#[cc_command(write = "sect")]` 属性宏（`src-tauri/macros`）置于 `#[tauri::command]` 之上，函数出口 Ok 自动 `emit_state_changed`——桌面 invoke 与远程 rpc 调用同一函数，广播单点在出口（失败不广播），无手动 emit
- **声明登记**：`rpc_dispatch.rs` 的 `registry!` 宏表一行一命令（`read()` / `write(Sect)` / `write(None)` 三态），同时生成 RPC 白名单、写权限拦截标记与广播 section；section 值由 `StateSection` 枚举编译期约束（线上小写字符串：skills/agents/mcp/plugins/providers/config）
- **守卫测试**（`tests/state_broadcast.rs`）：写前缀命令必须登记 write(...)、registry 与宏属性双向对拍（防拼写错误/漏登记）、宏出口行为锚定（成功才广播）
- **前端消费**：状态同步中心 `src/state/sections.ts` 查表分发（section → loader；`alsoLoad` 级联、设置面板打开期间 defer 暂存关闭补刷），App.vue 只订阅转发

## 会话显式关闭与自然退出

用户显式关闭（桌面 `pty_kill` command / 远程 `session.kill`，双路径同语义）**先广播 `remote-session-closed`（payload `{id: ptyId}`）再 kill**：各端（桌面及其他浏览器端）收到后联动删 Tab，"打开的标签页"不残留；先发保证 closed 先于 pty-exit 到达（同连接保序，晚到会因 ptyId 已清而匹配不到 Tab）。自然退出（CLI 内 `/exit` 或进程崩溃）只走 `pty.output`/`session.exit` 链路，Tab 保留显示"已停止"（可重启）。

## 文件传输（rpc.call 命令，无专用消息）

浏览器远程模式与桌面互传文件，**不新增协议消息**——全部经 `rpc.call` 白名单命令（8 个 `file_*`），512KB 串行 base64 分块（单消息 < relay 4MiB 上限；串行等 ack 天然背压）。实现单点 `src-tauri/src/file_transfer.rs`，传输逻辑 `src/api/fileTransfer.ts`，UI `FilesPanel.vue`（仅浏览器模式渲染）。

| 命令 | 读/写 | 参数（camelCase） | 返回 |
|---|---|---|---|
| `file_transfer_limits` | read | — | `{directMax, relayMax}` |
| `file_list` | read | `path`（须在授权项目内） | `[{name, path, isDir, size?, modified?}]`（过滤 `.upload-*.part`，目录在前） |
| `file_upload_begin` | write(None) | `ptyId, fileName, size` | `{uploadId, targetPath, fileName}` |
| `file_upload_chunk` | write(None) | `uploadId, offset, dataB64` | `{received}` |
| `file_upload_finish` | write(None) | `uploadId` | `{targetPath}`（冲突自动 `(n)` 改名） |
| `file_upload_abort` | write(None) | `uploadId` | `null`（幂等） |
| `file_download_begin` | write(None) | `path` | `{downloadId, fileName, size, mtime?}` |
| `file_download_chunk` | write(None) | `downloadId, offset` | `{dataB64, bytes, eof}` |

- **服务端注入**：`handle_rpc` 对 `file_` 前缀命令权威注入 `connId`/`viaRelay`（覆盖客户端任何伪造值；未知连接按中继从严）。会话（uploadId/downloadId）绑定发起连接，他人使用返回同一错误文案（不泄露存在性）；桌面 invoke 路径（conn_id=None）上传/下载直接拒绝
- **权限**：读写范围锁定授权项目内（~/.claude/projects 已知项目，canonicalize 锚点校验防 `.cc-box-files` 符号链接/junction 逃逸）；上传路径服务端拼接（客户端只传裸文件名 + sanitize：拒 `..`/分隔符/Windows 保留名等），落盘 `<会话项目>/.cc-box-files/`；上传与下载不做控制权互斥（写命令直通）
- **可靠性**：chunk 幂等（`offset+len == written` 的重发不重写，ACK 丢失后前端重试安全）；finish 用 `hard_link` 原子 no-replace 提交，绝不覆盖已有文件；下载会话固化 size/mtime，源文件变化即返回 `source file changed during download`；eof 不清会话（最后一块重发幂等），TTL 10 分钟回收
- **双限额（流量成本）**：`config.json` `remote.fileTransferMaxDirect`（默认 200MB）/`remote.fileTransferMaxRelay`（默认 20MB——中继流量 ≈2.7× 文件大小：双程 + base64 膨胀；`0` = 禁用）。判定依据是「经由中继」（连接表 `via_relay`：relay 桥接 true / LAN 直连 false），非「公网」——局域网自建 relay 可调高
- **清理三层**：begin/list 入口惰性 TTL sweep（chunk/finish 不触发）+ lib.rs setup 定时（600s）+ 启动扫描已知项目 `.cc-box-files/*.upload-*.part`（崩溃遗留，仅 mtime >10 分钟且目录 canonicalize 后仍在项目内才删）；连接断开时即时回收该连接的传输会话
- **审计**：begin/finish/abort/download_begin 记 `~/.cc-box/logs`（方向/连接/路径/大小）

### 一次性下载票据（直链）

微信把下载交给系统下载器/系统浏览器时，`blob:` 与 WebView 内 token 都不可用——因此下载改为「签发票据 → 浏览器直接 GET」：

- 签发：`file_download_ticket(path)`（已认证 WS，复用白名单/限额校验）→ `{ticket, urlPath, fileName, size, expiresAt}`
- 直连：`GET /dl/<ticket>` 流式返回（`Content-Disposition: attachment`，支持单区间 Range；HEAD 只探测不扣次数）
- 中继：`GET /?dl=<device_id>.<ticket>` 返回同一 Web UI，前端以票据为 token 建连（relay 只按前缀路由，零改动）；`hello.ok.downloadScope` 下发文件名/大小，随后该受限连接只允许 `file_download_ticket_chunk(ticket, offset)` 与 `ping`
- 票据：128bit 随机、TTL 10 分钟、使用上限 256 次、**不绑连接**（交给系统浏览器后 WS 必然断开，不能随 `cleanup_conn` 回收）
- 旧版本降级：`file_download_ticket` 不存在（旧桌面）或 HEAD 探测到 HTML（旧静态 fallback）时，回退 `file_download_begin/chunk` + Blob

## 关键结构

### RemoteSession

```json
{ "id": "<ptyId>", "type": "claude|shell", "cwd": "<path>", "working": false, "pending": false, "sessionId": "<可选>", "name": "<可选>", "instanceId": "<可选>", "instanceName": "<可选>" }
```

- `id` 是 ptyId（Rust 注册表键，与 Claude sessionId 不同；UUID v4 跨实例全局唯一）
- `sessionId`（可选）：Claude 会话 id，hook `SessionStart` 等事件建立映射后由桌面端填充；shell 会话与旧版桌面端缺失。手机端用它把重连恢复的 Tab 与历史会话关联，**防止从历史恢复同一对话时二次 spawn**
- `name`（可选）：会话显示名。服务端优先取内存镜像 display_name（用户重命名 `rename_session` / hook `session_title` 维护）；镜像缺失时在 `sessions.list` 出口按 transcript 解析补齐（名称唯一源，与历史/近期列表同名；transcript 不存在或尚无标题时仍缺省）。手机端只取本字段作 Tab 名，缺失时回退占位名（有 sessionId）/项目名，**不查历史缓存补名**。旧版桌面端不做 transcript 解析，缺失场景更多
- `instanceId` / `instanceName`（可选）：多实例远程架构下会话所属 CC-Box 实例（设备级 Gateway 聚合所有实例的会话；`instanceName` 如「实例 2」）。缺失（单实例/旧桌面）时手机端降级为不分组平铺

### 回放快照（tail）

`session.subscribed` / `session.attached` 的 `tail` 字段为该会话自 spawn 起的输出回放（attach/subscribe 即可完整恢复终端内容，无需重开会话）：

- 预算 `TAIL_BUDGET = 256KB`（remote_state.rs），分块 ring buffer，超预算淘汰最旧块（小于 64B 的小块并入尾块，防逐键回显积累海量小块）
- 淘汰后头部对齐 ANSI 转义边界（丢弃首个 ESC 前的残缺片段），避免半截转义序列把 xterm 已写内容抹掉
- 快照在锁内先于订阅插入入队（同锁 + 单一有序队列保证 `SessionAttached` 先于后续 `PtyOutput` 增量）
- `SessionAttached` / `SessionSubscribed` 携带 `tailSeq`（快照末尾序号）；每条 `PtyOutput` 携带 `seq`。客户端丢弃 `seq <= tailSeq` 的重叠帧；检测到序号跳变时显示「输出中断」并可在下次 attach 时重新校准。旧桌面端不下发这两个字段（serde default / TS 可选），客户端按无序号模式工作
- 快照入队失败（慢消费者）时桌面主动断开该连接，客户端重连重拉

## 样例

每个消息在 `remote/protocol/samples/` 有一个固定 JSON 样例（`client-*.json` / `server-*.json`），两端契约测试按目录共跑：改动消息结构时同步更新样例，两端测试强制失败直至一致。

## 设备级 Broker IPC（多实例）

一台电脑 = 一个后台 Broker = 一个远程设备入口（一个 LAN 端口/一条 relay 连接/一套凭证）；多个 CC-Box GUI 窗口 = Broker 的成员。**手机协议按窗口分组但不感知进程拓扑**——`sessions.list` 条目带 `instanceId/instanceName`（分组展示；旧端忽略降级平铺）；`session.create` 可带 `instanceId` 指定窗口，其余会话消息按 `pty_id → instance_id` 路由表反查转发。GUI 不再参与 Gateway 选举。

### 传输与认证

| 平台 | 传输 | 权限 |
|---|---|---|
| Windows | Named Pipe `\\.\pipe\cc-box-broker-<user-hash>` | 显式 DACL（当前用户 + SYSTEM + Administrators）+ `reject_remote_clients` |
| Unix | `~/.cc-box/run/broker.sock` | 目录 `0700`、socket `0600`、`peer_cred` UID 校验 |

- 帧：4 字节大端长度 + UTF-8 JSON（上限 16 MiB）。
- 首帧 `member.hello`（v2）：`{ver:2, instanceId, secret, label?, pid, windowTitle?, sessions[]}`；`secret` 来自 `~/.cc-box/broker.secret`（与旧版 `gateway.secret` 分离）。`pid` 用于托盘关闭/重启窗口的强杀兜底；`windowTitle` 是托盘窗口列表展示名。v1 两者缺省。
- 首帧 `{"type":"admin", "id", "secret", "op": {...}}`：一次管理操作（`getStatus` / `setEnabled` / `restartRemote` / `refreshPairCode` / `rotateSecret` / `removePairedDevice{secret}` / `setRelayUrl` / `setAutostart` / `quit` / `prepareForUpdate{keepInstanceId?}`），执行后关闭。`removePairedDevice` 删除该设备的配对凭证并断开其连接（其他设备不受影响；全部作废用 `rotateSecret`）。
- Provider 代理与 ChatGPT 登录类管理操作（Broker 内由 `provider_proxy::runtime` 执行，机制见 [docs/provider-management.md](../../../docs/provider-management.md)「多协议与本地代理」）：
  - `providerProxyActivate{providerId}` → `admin.result.payload = {kind:"providerProxyRoute", baseUrl, localToken}`（localToken 是本机回环代理的一次性能力令牌，不是上游 Key）
  - `providerProxyRevoke{providerId}`：撤销该 Provider 的全部本地代理路由
  - `providerProbe{providerId, kind:"models"|"testConnection"}` → `payload = {kind:"models", models}` 或 `{kind:"testConnection", success, code, detail?, latencyMs?}`
  - `codexOauthStatus` / `codexOauthStart{riskVersion}` / `codexOauthPoll{flowId}` / `codexOauthCancel{flowId}` / `codexOauthLogout` → `payload = {kind:"codexOauth", status, started?{flowId, authorizationUrl, expiresAtMs}}`；status 不含任何令牌
  - `codexOauthUsage` → `payload = {kind:"usage", result:{success, items[], code?, message?}}`（与命令 `query_provider_usage` 同一结构）。ChatGPT 订阅额度只能在 Broker 里查——access token 只在 Broker 的登录管理器；未登录 → `provider.usage_unsupported`；瞬时失败 → 带 `provider.usage_transient` 的结果，GUI 侧据此让命令 reject
  - 响应新增可选 `payload` 字段：旧 GUI 忽略。**旧版 Broker 不认识这些 op**：`op` 解码失败后不回响应直接断开；新版 GUI 据此报 `provider.proxy_broker_unsupported`（提示重启 CC-Box），不回退成直连非 Anthropic 上游
  - 探测类操作要等上游响应，GUI 侧读超时放宽到 45s（其余 15s）
- 认证/版本/重复 instanceId 失败 → `reject` + 断开；首帧 10s 超时。
- 旧版 GUI 仍可用 `/internal/gw-ws` v1（`gateway.secret`）注册；Broker 对 v1 只发 v1 消息。

### Broker → 成员（GwDown）

- `register.ok { instanceName, gatewayId }`
- `reject { reason }`
- `client.msg { connId, viaRelay, msg }`：手机消息原样转发（per-session 化后不再携带 `holder`；旧 Broker 帧的该字段被成员忽略）
- `conn.drop { connId }`：成员侧 remove_conn（归还该连接 active + 恢复桌面尺寸）。（`controller.set` / `controller.strip` 已随全局控制权退役）
- `relay.status { enabled, connected, url, pairCode }`：v1 兼容
- v2-only：`broker.status { status: BrokerStatus }`、`desktop.event { name, payload }`、`broker.exit { reason: quit|update|idle|shutdown }`、`heartbeat.ack { ts }`、`window.command { action }`
  - `window.command.action = close | show | openRemote`：close 结束本窗口全部 PTY 后退出（5s 未退出按 `member.hello.pid` 强杀）；show 还原/置顶/聚焦；openRemote 显示并打开远程面板。
  - `broker.exit.idle` 仅为旧 Broker 兼容保留；新版 Broker 常驻，不再发送。

### 成员 → Broker（GwUp）

- `member.hello { ver, instanceId, secret, label?, pid, windowTitle?, sessions[] }`
- `window.title { title }`：GUI 窗口标题变化（项目切换）；Broker 同步更新托盘展示与手机分组展示名（同名去重），并刷新该成员已有会话的 `instanceName`。
- `state.changed { section }`：成员本地写命令成功后的状态广播；Broker 重新分配设备级 revision，经 `desktop.event` 扇出给所有 v2 成员，并广播给手机。避免窗口 A 改 provider/config 后窗口 B/C 不刷新。
- `session.upsert { session }` / `session.remove { id }`
- `to.conn { connId, msg }`：定向手机消息（attach 应答/RPC 结果/输出等）
- `heartbeat { ts }` / `bye` / `done`（`desktop.takeover` 已随全局控制权退役，旧成员上行该帧被忽略）

### BrokerStatus

```json
{
  "enabled": true, "lanRunning": true, "lanError": null, "legacyOwned": false,
  "instanceCount": 2, "port": 8747,
  "relayEnabled": true, "relayConnected": true, "relayUrl": "wss://...", "relayPairCode": "...",
  "revision": 3, "appVersion": "0.16.10", "brokerPid": 1234,
  "autostart": false, "onlineSecrets": ["0123…"]
}
```

`onlineSecrets`（旧 Broker 缺省为 `[]`）：当前有连接在线的已配对设备 secret，仅进程间传递，供桌面「设置-远程」标记在线状态；**不得下发远程浏览器**（`list_paired_devices` / `remove_paired_device` 均在 rpc_dispatch `EXCLUDED`）。

### 已配对设备存储

`~/.cc-box/config.json` 的 `remote.pairedDevices` 为正本：`[{secret, pairedAt?, lastSeenAt?}]`（Unix 毫秒）。`remote.pairedSecrets` 是其 secret 投影、每次同次写回，供旧版桌面校验 token。旧配置只有 `pairedSecrets` 时读取处按 secret 合并（`pairedAt` 未知）。`lastSeenAt` 在中继连接 hello 校验通过时更新，60 秒内不重复写盘。写入只经 `remote_server::mutate_paired_devices`（读-改-写全程持锁）。旧版本 CC-Box 写配置时会整体替换 `remote` 段、抹掉 `pairedDevices`，新版读回时按 `pairedSecrets` 重建——只丢时间与标签，不丢配对。

### 队列与可靠性

- 每个方向每个成员/连接**只有一条有序队列**；同一队列保证 `session.attached.tail` 先于后续 `pty.output`。
- 控制面/输入（路由变更、ConnDrop、Shutdown、SessionCreated/Attached、PtyInput/Resize、RPC）**不静默丢弃**：异步路径 `send().await`，5s 超时断开成员；同步广播满则断开成员（触发重注册 + 全量快照）。
- `PtyOutput` 可丢：发送端保留 25% headroom；超限丢弃，但每条带 `seq`，客户端检测缺口并显示「输出中断」。
- `session.attached` / `session.subscribed` 增加 `tailSeq`（快照末尾序号）；客户端丢弃 `seq <= tailSeq` 的重叠帧。重 attach/claim 时基线只允许抬高（`max(prev, tailSeq)`），不能把已收到的实时流序号降回去。
- 成员 PTY 退出只上行 `session.remove`，由 Broker 统一广播一次 `session.exit`；成员本地不再重复广播给桥接手机。

### 路由与恢复

- `session.created { id }` 到达时**先登记路由再投递手机**，随后 `session.upsert` 覆盖最小条目。
- 未知 `pty_id` 拒绝（`session.exit` / `attach.denied` / `rpc.result error`）并推送 `sessions` 快照，绝不回退 Broker 本地执行。
- `session.create` 不带 `instanceId` → 默认成员；无成员 → `session.create.failed`。
- 成员断连：清理路由/缓存/上传粘连/待处理 RPC 与创建，发 `session.detached{instance disconnected}`，待处理请求明确回失败。
- 成员重连：全量 `sessions` 快照重建路由；成员重置旧的远端 active 视图。

### 生命周期

`~/.cc-box/broker.state.json` 记录 `running | user_quit | update_in_progress`（旧版可能残留 `idle_exit`，仅按允许拉起读取）：

- `running`：Broker 常驻；所有窗口关闭也不退出。
- `user_quit`：「退出 CC-Box」写入，仅抑制 GUI 后台循环的自动拉起；Broker 自身启动不读它（手动 / 登录自启 / 更新重拉均直接运行，单实例由 broker.lock 保证）；手动打开 GUI 清除。
- `update_in_progress`：安装前退出，释放可执行文件；版本变化或 5 分钟后解除。
- `remote.enabled=false` 不是生命周期状态：Broker 继续运行，仅停止 LAN/relay。

### 窗口管理

- Broker 维护窗口名单（成员 id / 窗口标题 / pid / proto / 会话数），托盘动态生成「窗口 → 显示/重启/关闭」子菜单。
- 关闭：`window.command{action:"close"}` → GUI 杀 PTY 并退出 → 5s 超时按 pid 强杀；窗口已不存在视为成功（幂等）。用于「退出 CC-Box」和更新前关闭其他窗口。
- 显示：`window.command{action:"show"}` → GUI 还原/置顶/聚焦；托盘的一级窗口项单击即触发。
- 托盘不再提供单窗口关闭/重启（重启语义保留在内部能力中，不暴露菜单项）。
- 退出 CC-Box：写 `user_quit` → 关闭所有可控制窗口 → 广播 `BrokerExit{Quit}` → 停止 LAN/relay → 退出；旧版窗口无法被关闭，确认框会明确提示。
- 管理请求（Quit/PrepareForUpdate）先写回 `admin.result`，再触发 Broker 退出，避免 CLI/更新调用误判失败。
- `PtyInput/PtyResize` 只校验该会话 active 归属、不产生任何控制面副作用：输入必须建立在已有 attach 之上。
- 新建窗口：Broker 以 `--new-window` 拉起 GUI，窗口停留在项目列表，不自动进入终端。
- 远程零窗口：`rpc.call "spawn_new_instance"` 由 Broker 本地执行（无需成员在线），上限 12 窗口 + 2s 冷却；成功后新 GUI 注册并广播 `instances-changed`。
- `instances-changed` 载荷：`{ instances: [{ id, name, sessions: [{ id, name, cwd, sessionId, working, pending }] }], solicited }`。sessions 为该窗口会话快照（窗口管理展示用），name 缺失时 Broker 按 transcript 解析补齐、无 sessionId 的条目保持 null；旧桌面端无 sessions 字段，前端按缺失降级。前端收到名单后以名单为窗口列表唯一来源，不再用残留 Tab 推导实例（否则已关窗口的幽灵条目不消失）。
- 远程连接：托盘选择第一个可控制窗口发送 `openRemote`；无窗口时先新建一个再发送。
- 远程面板：所有窗口展示同一份 Broker 设备级状态（`get_remote_status` 优先 Broker 镜像），不展示宿主/在线数量；开机自启动位于设置页，不在远程面板。

