# 数据持久化

## 数据保存原则

1. **原生数据只读** — Claude Code 原生配置只读取不修改
2. **应用配置独立** — GUI 特有设置保存在 `~/.cc-box/`
3. **不重复存储** — 项目列表等数据直接从原生配置读取
4. **默认值持久化** — 用户偏好设置保存在应用配置

## 文件路径

### Claude Code 原生文件（只读，Provider 激活时写入）

| 文件 | 用途 |
|------|------|
| `~/.claude.json` | 项目列表、用户偏好、会话信息 |
| `~/.claude/settings.json` | 全局配置（MCP、权限、模型）—— **Provider 激活时完整替换写入** |
| `~/.claude/projects/<encoded-path>/` | 项目会话数据 |
| `<project>/.claude/settings.json` | 项目配置 |

### 应用专属文件（读写）

| 文件 | 用途 |
|------|------|
| `~/.cc-box/config.json` | GUI 配置（路径缓存、主题、字号、启动参数默认值） |
| `~/.cc-box/providers.json` | **Provider 配置**（列表 + 通用配置 + 激活状态） |
| `~/.cc-box/provider_proxy_state.json` | **Provider 本地代理运行状态**：loopback 端口 + 路由（route、Provider ID、能力令牌的 SHA-256、配置摘要）。不含任何明文秘密；删除后下次启动换端口（旧终端里的代理地址失效，重新激活即可）→ [provider-management.md](provider-management.md)「多协议与本地代理」 |
| `~/.cc-box/codex_oauth_auth.json` | **ChatGPT 订阅登录**（单账号）：本地账号 UUID、工作区 ID、邮箱、refresh token、id token、`protection`；Unix 0600。access token 不落盘。删除 = 退出登录 |
| `~/.cc-box/claude-plugin/` | Hook Plugin 文件（运行时生成） |
| `~/.cc-box/logs/` | 日志文件 |
| `~/.cc-box/trash/sessions/` | **历史会话回收站**（见下） |
| `~/.cc-box/cache/stats.json` | **使用统计缓存**（可随时删除，见下） |

### 使用统计缓存 `~/.cc-box/cache/stats.json`

设置 - 统计页（`stats.rs`）的文件级增量缓存：`{ version, files: { <transcript 绝对路径>: { mtimeMs, size, cwd, days: { "YYYY-MM-DD": [24 个小时桶的 Token] } } } }`。

- 每个 transcript 只留「本地日期 → 24 小时桶」，`mtime + size` 不变就不重读（本机 1400+ 文件约 2GB：首次全扫约 30 秒，之后增量约 0.15 秒）
- 首次扫描在后台线程执行，期间 `get_usage_stats` 返回已有缓存并带 `scanning: true`，前端轮询到结束
- `version` 不匹配或文件损坏时整体丢弃重扫；磁盘上已不存在的 transcript 在下次扫描时移除
- 由 `get_usage_stats` 命令生成（`rpc_dispatch.rs` 登记 `read()`，远程端可查），删除后自动重建 |

### 历史会话回收站 `~/.cc-box/trash/sessions/`

删除历史会话（会话面板 hover 删除按钮）时 transcript 不直接删除：

- **移入**：`delete_history_session` 把 `<sessionId>.jsonl`/`.txt` rename 进回收站，文件名编码删除时刻（`<millis>_<sessionId>.<ext>`）——rename 保留原 mtime（= 会话最后写入），不能作期限依据；运行中会话的 transcript 被写打开，Windows rename 失败直接报错
- **清理**：保留 30 天；启动时（lib.rs setup，`spawn_blocking` 异步执行不阻塞启动）+ 每次删除后惰性 `sweep_trash`，按文件名毫秒前缀判断超期即彻底删除

### 项目内传输目录 `.cc-box-files/`（远程文件上传）

远程（手机）上传的文件落盘到**会话项目根**下 `.cc-box-files/`（非 ~/.cc-box——文件归属项目，Claude 直接可读）：

- **创建**：`file_upload_begin` 按需 `create_dir_all`，路径由服务端拼接（客户端只传裸文件名，经 sanitize + canonicalize 锚点校验防穿越/junction 逃逸）
- **临时文件**：`.upload-<id>.part`（UUID 命名，`file_list` 过滤不展示）；finish 用 `hard_link` 原子 no-replace 提交（冲突自动 `(n)` 改名）
- **清理**：三层——begin/list 入口惰性 TTL（10 分钟）+ setup 定时 sweep（600s）+ 启动扫描已知项目删崩溃遗留 `.part`（仅过期文件且目录锚点校验通过）；连接断开即时回收该连接的会话
- **大小限额**：`config.json` `remote.fileTransferMaxDirect`（默认 200MB）/`remote.fileTransferMaxRelay`（默认 20MB，0=禁用）
- **不入任何 store**：纯文件系统数据，无跨端状态同步（发起端从 rpc 响应拿落盘路径）

## ~/.cc-box/config.json 结构

```json
{
  "claudePath": "C:\\Users\\xxx\\.local\\bin\\claude.exe",
  "gitBashPath": "C:\\Program Files\\Git\\bin\\bash.exe",
  "defaultSkipPermissions": false,
  "defaultCustomArgs": "",
  "theme": "light",
  "fontSize": 12,
  "lastOpenedProject": "D:/projects/my-app"
}
```

字段说明：

| 字段 | 类型 | 说明 |
|------|------|------|
| `claudePath` | string? | Claude CLI 路径（仅用户设置/安装器写入；自动检测不写盘） |
| `gitBashPath` | string? | Git Bash 路径（Windows，仅用户设置/安装器写入） |
| `defaultSkipPermissions` | boolean | `--dangerously-skip-permissions` 默认值 |
| `defaultCustomArgs` | string | 自定义参数默认值 |
| `theme` | string | GUI 主题 |
| `fontSize` | number | 终端字号 |
| `hiddenProjects` | string[]? | 隐藏项目路径（首页不再主动展示；重新添加该项目时解除） |
| `authorizedProjects` | string[]? | 远程会话白名单的显式授权项目（打开项目 = 授权；新项目 Claude 未运行过时远程 `session.create` 的放行依据，判定走 canonicalize 等价比较） |
| `lastOpenedProject` | string? | 上次打开的项目路径 |
| `remote.enabled` / `token` / `port` | boolean / string / number | 远程访问开关、局域直连令牌、端口（由 Broker 写入） |
| `remote.deviceId` / `deviceKey` / `deviceCode` | string | 中继设备身份、注册密钥、持久不变的设备码（刷新密钥只换前两者） |
| `remote.retiredDeviceIds` | string[] | 刷新密钥后作废的历史 device_id（注册时上报中继） |
| `remote.fileTransferMaxDirect` / `fileTransferMaxRelay` | number | 文件传输大小上限（字节，0=禁用） |
| `remote.pairedDevices` | object[] | **已配对设备明细（正本）**：`{secret, pairedAt?, lastSeenAt?, autoLabel?, name?, clientId?}`，时间为 Unix 毫秒；`autoLabel` 是浏览器 hello 上报的设备标签（首次连上记一次），`name` 是用户手动名（非空时优先显示）；`clientId` 是手机端稳定身份（hello 上报，已配对的旧手机首次带它上线时回填一次），同一手机重新配对时桌面按它把旧条目并入新条目；桌面「设置-远程」删除任一设备、或手动改名后，其余无手动名设备的当前显示名（自动标签/重名后缀/「设备 N」占位）会固化为 `name`（`namesToMaterializeOnRemove`），此后不再随删除/改名/新增漂移。LRU 上限 16（超限淘汰最久未连接的，从未上线视同最久；刚固化的新条目不参与），刷新密钥清空；同一浏览器重新扫码时旧条目被新配对替换并沿用其名字 / 标签 / 配对时间（见 [remote/docs/protocol.md](../remote/docs/protocol.md)「配对与凭证入口」） |
| `remote.pairedSecrets` | string[] | `pairedDevices` 的 secret 投影，每次同次写入；旧版本 CC-Box 只认这个字段做 token 校验 |

`remote.pairedDevices` 的写入只走 `remote_server::mutate_paired_devices`（读-改-写全程持进程内锁 + 跨进程 `config.lock`）。依据现有值修改的配置写入一律用 `store::update_app_config_with`，不要「先 `get_app_config` 再 `update_app_config`」——两步之间的读不在锁内，Broker 与 GUI 并发写会丢更新（如把刚移除的设备写回）。旧版本 CC-Box 写配置时会整体替换 `remote` 段、抹掉 `pairedDevices`，新版读回时按 `pairedSecrets` 重建，只丢时间与标签、不丢配对。

## 外观选项的同步语义（设计例外）

**外观参数（theme / fontSize / language）是「启动快照」语义，不参与跨端即时同步**：任一窗口修改后立即落盘并广播 `state-changed(config)`（广播链路不变），但其他窗口/设备收到刷新时**跳过外观字段的赋值**（`app.ts` 的 `appearanceLoaded` 门：仅首次加载应用），各自保持运行中的外观，重启后才统一到新值。浏览器/手机端外观另存本设备 localStorage（`ccbox.theme/fontSize/language`），本就不读桌面值。设置页外观区有说明文案（appearanceScopeHint）。**不要把这里的跳过当 bug 修回即时同步**——多窗口外观不一致是该设计的预期代价（用户明确要求）。`donateNudge` 等其余字段仍是即时同步。

## Store 命令 (IPC 通道)

| 命令 | 说明 |
|------|------|
| `get_home_data` | 一次获取项目列表 + 近期会话（合并 IO） |
| `get_projects` | 项目列表（分页） |
| `hide_project` | 隐藏项目（写命令，广播 state-changed(projects)；首页列表/近期会话过滤） |
| `unhide_project` | 取消隐藏（重新添加该项目时恢复展示） |
| `authorize_project` | 授权项目（写命令，广播 state-changed(projects)；打开项目时前端对未知项目调用，幂等） |
| `get_project_info` | 项目详情 |
| `get_sessions` | 会话列表（分页） |
| `get_session_count` | 会话总数 |
| `get_all_recent_sessions` | 跨项目近期会话 |
| `get_session_details` | 会话详情 |
| `search_session_messages` | 搜索会话消息内容 |
| `get_session_messages` | 会话最近的消息块（`transcript.rs`；首次只读 transcript 尾部 4MB，按 `message.id` 分组，首次返回最近 100 条、其中没有用户发言时往前扩到最近一条用户发言；块按**字段形态**识别（`tool_use_id`→输出、`name`→调用、`thinking`/`text`→正文），不依赖 type 名；调用与输出按 调用块 `id` ↔ 输出块 `tool_use_id` 配对，只有相邻的 Read / Grep / Glob 合成 `tools` 块，其他工具各自成块；Edit/Write 入参合成 diff/code；调用带 `name` / `input` / `toolUseResult`（裁剪过的摘要数据）；对话流上的 system 行（`compact_boundary` / `turn_duration` / `api_error`）与中断消息单独成条；`before`=首条消息 id → 整文件解析后取它之前的若干条（向上翻页）；文件不存在返回 null） |
| `get_session_file_stamp` | 会话文件当前的大小与修改时间（只 stat；阅读器自动跟随时轮询比对；文件不存在返回 null） |
| `get_model_effort` | 合并设置里的 `model` / `effortLevel`（只读；项目 `.claude/settings.local.json` > 项目 `.claude/settings.json` > 用户 settings.json；阅读器欢迎卡片用） |
| `delete_history_session` | 删除历史会话（写命令不广播；transcript 移入 `~/.cc-box/trash/sessions/`，30 天后自动清理，见下方「历史会话回收站」） |
| `get_app_config` | 获取应用配置 |
| `update_app_config` | 更新应用配置（合并更新） |
| `get_default_claude_options` | 获取默认启动选项 |
| `save_default_claude_options` | 保存默认启动选项 |
| `save_last_project` | 保存上次项目 |
| `get_project_config` | 获取项目 Claude 配置（只读） |
| `get_all_agents` | 获取所有 Agents |
| `get_all_skills` | 获取所有 Skills |
| `get_all_mcp_servers` | 获取所有 MCP Servers |
| `get_all_plugins` | 获取所有 Plugins |
| `get_mcp_server_detail` | 获取 MCP Server 详情（通过协议） |

## 兼容性

用户可随时回到 CLI：

- 项目列表由 Claude Code 自动维护
- 会话数据存储在原生目录
- GUI 配置不影响 CLI 行为
- 启动选项只是 CLI 参数的便捷封装
