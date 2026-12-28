# 扩展管理正本：编辑器、Hook 面板与 Plugin 市场

侧边栏对 Claude Code 五类资源（skills / agents / mcp / plugin / hooks）的管理能力：浏览 + 开关 + **表单化新增/编辑**（四类）+ **标准市场浏览安装**（plugin）。本文是行为正本；速查见 CLAUDE.md。

## 设计定位

- **CLI 优先**：所有能力都落在「CLI 做不好」的事上——skill/agent 无 CLI 创建命令、MCP `add` 参数难记、plugin 市场操作全靠斜杠命令。
- **来源分组统一命名**：五个面板（skills/agents/mcp/plugins/hooks）的作用域分组标题统一为 **个人 / 项目 / 本地 / 插件**（agents/mcp 用裸键 `user/project/local/plugin`，skills/plugins 用 `xxxSkills/xxxPlugins` 后缀键但值同为单词，hooks 用 `hookGroup_*`；英文 Personal/Project/Local/Plugins）。plugin 来源条目一律归「插件」组（只读，随插件启停；MCP 面板此前漏渲染 local 来源，已补）。
- **不建第二份状态**：编辑直接写 Claude Code 原生文件（`~/.claude.json`、`.mcp.json`、`skills/agents` 目录、`settings.json` hooks）；市场注册事实源是 Claude 自己的 `known_marketplaces.json`。
- **不做官方推荐**：不做 CC-Box 自有市场格式与内容运营；plugin 走标准原生 marketplace 协议。

## 编辑器（四类统一）

入口：面板头部「＋」（新建）、条目「编辑」按钮（悬停显示，触屏常显）。点击条目展开详情（既有行为保留）。

| 编辑器 | 表单字段 | 源码/JSON 模式 | 落盘 |
|---|---|---|---|
| `McpEditor.vue` | 名称(可改)/作用域/类型(stdio\|http\|sse)/命令+参数/环境变量/URL+Headers | `{"<名称>": 配置}` 键值 JSON（双向同步，改键=重命名） | 三作用域，见下 |
| `SkillEditor.vue` | 名称(可改)/作用域/描述/正文 | SKILL.md 全文（校验 frontmatter 可解析 + name 一致） | `<scope skills>/<name>/SKILL.md` |
| `AgentEditor.vue` | 名称(可改)/作用域/描述/tools/model/正文 | md 全文 | `<scope agents>/<name>.md` |
| `HookEditor.vue` | 事件(可改)/作用域/类型(command\|http\|prompt\|agent\|mcp_tool)/匹配器/按类型字段/超时 | `{"<事件>": [matcher 条目]}` 键值 JSON（改键=跨事件移动） | settings.json `hooks.<event>` 合并 |

通用约定：

- **JSON 模式 = 带键原生形态**：MCP 显示 `{"<名称>": {…配置…}}`、Hook 显示 `{"<事件>": [matcher 条目]}`——与原生文件里该条目的形态 1:1（作用域决定落到哪个文件，不进 JSON）。单键语义：失焦/保存解析唯一键回填名称/事件（**JSON 改键 = 重命名 / 跨事件移动**，保存走 original/originalName 链路）；多键对象、Hook 事件数组多条条目报错拒绝。hook 事件不再锁死（表单下拉与 JSON 键均可改，保存时从原事件摘除写入新事件，自定义事件动态注入下拉）；旧「裸片段」格式不兼容（jsonText 不持久化，错误提示给出正确形态）。纯函数在 `model.ts`（`mcpEntryToJson/FromJson`、`hookEntryToJson/FromJson`）。
- **作用域**：skill/agent = user/project；mcp/hook = user/project/local，**编辑中可改**——保存时跨作用域移动（skill/agent 整目录 move + disabled 备份随迁；MCP 从旧作用域配置移除原 key；hook 从旧 settings 移除原条目，均不留 disabled 备份——条目是迁移不是删除）。删除/定位按打开时的原作用域（用户改选未保存不影响）。项目级写入前提示（`.mcp.json`/`.claude/` 会随 git 提交）。
- **原子写 + 跨进程锁**：JSON 走 `write_json_atomic`；锁文件集中放 `~/.cc-box/locks/<hash>.lock`（不在项目根落 `config.lock`，避免污染用户 git 工作区）。
- **可逆**：**删除一律彻底删**（四类资源，二次确认后直接移除并清理历史 disabled 备份，不可恢复）；可逆性由「开关」承担——禁用 = 移入 `~/.cc-box/disabled/`，启用移回。二次确认统一用前端 `uiConfirm`（`ConfirmDialog.vue`，App.vue 挂载一份），不用浏览器原生 confirm。
- **描述解析**：skill/agent 的 frontmatter description 支持普通单行、单/双引号与 YAML 块标量（`>-` 折叠 / `|` 字面量，可带 -/+），前后端各有一份同语义实现（`store.rs::parse_block_scalar` / `model.ts::parseBlockScalar`）；曾把 `description: >-` 误解析为字面量「>-」。
- **重命名**：skill 整目录 move（附属文件保留）、agent/md 文件 move、MCP 移除旧 key；与跨作用域移动可组合（一步到位 move）。
- **外部打开（可选入口）**：skill 与 agent 编辑器底部统一「打开目录」——skill 打开自身目录（`open_in_file_manager`），agent 在文件管理器中定位其 md（`reveal_in_file_manager`：Windows `explorer /select,`、macOS `open -R`、Linux 打开父目录）；两者均为桌面专属命令（EXCLUDED），远程（浏览器）降级为「复制路径」（`copyText`，非安全上下文回退 execCommand）。
- **Esc/脏检查**：`EditorModal.vue` 外壳统一处理（有未保存修改时确认丢弃）；手机端弹窗 = 底部抽屉（同一断点 CSS）。
- **MCP 密钥与变量引用**：只直写目标配置，CC-Box 不存储、不打日志；表单原样保留 `${VAR}` / `${VAR:-default}` 引用（Claude Code 对 command/args/env/url/headers 统一扩展，不展开）；http/sse 也可编辑 env；url 以 `${` 开头时放行静态校验。**args 与数组的转换是引号感知的**（`argsJoin`/`argsSplit`）：含空格的参数（如 `C:/Program Files (x86)/...`）join 时自动加双引号，裸空白 split 会把单个参数拆断（历史 bug）。
- **禁用条目查看**：skill/agent 被开关移入 `~/.cc-box/disabled/` 后，编辑器从备份目录读源码（`get_skill_source`/`get_agent_source` 兜底），不再报「Failed to read」。
- **样式归位**：`.editor-btn` 家族（primary/ghost/danger）定义在 `global.css`（非 scoped）——scoped 样式不作用于 slot 内按钮与 MarketBrowser 等独立组件（曾致打开目录/安装按钮裸样式）。

后端命令链：`store_edit.rs` → `commands.rs`（`#[cc_command(write = sect)]`）→ `rpc_dispatch.rs registry!` → `lib.rs generate_handler!` → `api/tauri.ts`。写命令自动广播 state-changed（mcp/skills/agents/hooks section），刷新回调链不含写操作（防写→广播→读→写死循环）。

## Hook 面板（第五面板）

- 数据：`get_hook_list` 合并 user（`~/.claude/settings.json`）/ project（`.claude/settings.json`）/ local（`.claude/settings.local.json`）三来源 + disabled 备份条目（`enabled: false`，分组单独展示）。
- **多类型**：hook 类型 = command / http / prompt / agent / mcp_tool（官方 hooks 文档）。表单按类型出字段（command→命令、http→URL+Headers、prompt/agent→Prompt(+model)）；mcp_tool 字段文档未稳定，编辑器自动切 JSON 模式原样保存。面板条目对非 command 类型显示类型徽标，摘要取 command→url→prompt 回退链。
- 条目定位：hooks 数组条目无 id，定位键 = `hash(event | matcher | hook0 签名)`（`hook_entry_key`）；command 类型签名 = 命令原文（老 disabled 备份文件名兼容），其他类型 = hook 对象 canonical JSON。前端一律使用列表下发的 `key`（`HookListItem.key`）做启停/删除/编辑定位；外部手改后失配报「配置已被外部修改，请刷新」——不做模糊匹配。
- **插件 hooks 分组**：Hooks 面板末尾有「插件」组（只读，头部/指示器/行样式与其他组同构——注意 `.expand-icon` 样式须在 HooksPanel 本地定义，HookGroup 的 scoped 样式不外溢），条目来自已安装插件的 hooks——`PluginInfo.hooks` 为 `PluginHookEntry[]`（事件 + matcher + 类型 + 摘要 + 超时），由 `parse_plugin_hooks_detail` 逐条展开（hooks/hooks.json、根 hooks.json、plugin.json 内联 object 或路径式声明；摘要取 command→url→prompt 回退）。行标题只显示事件名，点击展开只读详情（plugin/matcher/type/timeout/cmd），无开关、无编辑。Plugins 面板的 hooks 明细展示事件 + matcher + 摘要。
- 开关：禁用 = 条目摘出存 `disabled/hooks/hook-<key>.json`；启用 = 找回写回。前端与 skills/agents/mcp 同一模式：store `toggleHookEnabled` 乐观更新 + `markSelfWrite('hooks')` 抑制本端回环刷新，其他端经 state-changed 静默重拉。
- 事件清单：前端下拉为常用 13 事件（已对 Claude Code `HOOK_EVENTS` 源码核实），条目事件不在清单时（JSON 键改出/旧配置自定义事件）动态注入下拉首项；后端只校验形态（`^[A-Za-z_]{2,40}$`），向前兼容新事件。
- `_ccbox` 标记方案**已废弃**（本轮不需要商店所有权），hook 条目保持 Claude 原生结构零污染。

## Plugin 市场

- **市场与注册解耦**：「市场」= 可浏览的数据源；「注册」只在安装插件时懒发生。市场栏三段分组（后端 `get_plugin_marketplaces` 统一合并，条目带 `origin`/`registered`/`source`）：
  - **我的市场**（origin=user，存 `config.json::customMarkets`）——添加即入列表可浏览，不碰 Claude；带「已注册/未注册」徽标
  - **Claude 注册**（origin=registered）——CLI 等途径注册的 `known_marketplaces.json` 市场，可浏览/注销
  - **精选推荐**（origin=preset）——OSS 清单里未添加的，仅元数据（不拉取），一键「＋」加入列表
- **未注册市场浏览缓存**（仅 origin=user 且未注册）：本地目录直读；marketplace.json URL → HTTP GET（直连优先/系统代理兜底）存 `~/.cc-box/cache/markets/src-<hash>.json`；git 仓库（URL/owner-repo 简写/`file://` 本地仓库）→ **优先 raw 直拉清单**（`marketplace_raw_urls` 推导候选 URL，KB 级几百 ms；浏览只需清单，安装时由 Claude CLI 负责克隆仓库）存 `src-<hash>.json`，raw 全失败才回退 `git clone --depth 1`（120s 超时）到 `src-<hash>/`。刷新 = 删缓存重拉（同 raw 优先规则）；移除 = 连缓存清理（两种形态都清）；**注册后浏览切换到 Claude 的克隆，CC-Box 缓存即清**（不两份并存）。**踩坑 1：clone 半途失败（网络中断）会留下无 marketplace.json 的非空残留目录，git 拒绝克隆到非空目录、每次重试撞同一目录（添加市场被锁死）——clone 前先清残留**（`market_browse_local_copy`）。**踩坑 2：clone 换入路径必须同时清 raw json 缓存（local_copy 读 json 优先于目录，残留会让刷新结果不可见）**。列表加载的 `plugins list` 子进程、OSS 推荐清单、市场装配三路并行（`load_plugin_marketplaces`，首次打开 ~30s 的串行叠加是主要慢源）。
- **安装懒注册**：`install_plugin` 带可选 `market_source`；市场未在 `known_marketplaces.json` 时先 `claude plugin marketplace add <source>` 再 install（前端对未注册市场自动传参）。
- **推荐市场不写死在代码里**：数据文件 `${OSS}/data/plugin-markets.json`（仓库内 `data/plugin-markets.json`，`npm run deploy:data` 上传；`data/` 与官网、更新通道 `cc-box/`、`deps/` 完全独立）。后端 `get_market_presets` 拉取（OSS 直连、5s 超时），内存缓存 6h + 磁盘缓存 `~/.cc-box/cache/plugin-markets.json` 供离线兜底；拿不到就返回空列表（不显示推荐分组）。schema：`{ "version":1, "updatedAt":"…", "markets":[{ "name","source","description?" }] }`，按名称去重、丢弃空项。
- **启动期更新检查读缓存形态必须与浏览缓存一致**：`check_market_browse_update` 的 Git 分支读本地缓存做语义比较——缓存主形态已是 raw json 文件（`src-<hash>.json`），旧 clone 目录 manifest 回退兼容。踩坑：形态改造（raw 直拉提速）后这里仍读目录形态，`is_file()` 永不命中、git 源更新检查**静默失效**（收不到 market-updated 自动刷新，只剩手动刷新）。
- **缓存路径与并发锁约定（代码分析修复后）**：双形态（json/目录）+tmp/old 的路径构造**只经 `MarketCachePaths`**（json tmp 带 pid——Windows 下多实例写同一 tmp 会 rename 失败/串内容；写前校验合法 JSON——劫持页 200+HTML 入缓存会长期 loadError 且更新检查循环误判）；同一市场的**一切缓存写入/清理在双锁下**（进程内 `MARKET_REFRESH_LOCK` + 跨进程 `acquire_market_refresh_lock`，冷浏览 clone 段同样持锁）；`plugin enable/disable` 单点 `run_plugin_toggle`（幂等宽容单份，scope 恒显式 `-s`）；CLI 子进程执行统一 `run_command_parts_with_timeout`（宽松形态供「失败也读 stdout」的 plugins list，全部带超时树杀）。前端市场操作超时 240s（对齐后端最坏预算 raw 全候选 + clone）。
- **`plugins list --json` 输出的账号级差异与容错（2026-12 报障修复）**：CLI 2.1.318 起开启内置插件特性的账号会在输出里多出 `cc-plugin-*@builtin` 伪插件条目（AGENTS.md、隐私开关等内置功能，`version: "unknown"`、**无 installPath**），是否出现由账号 feature flag 决定、与 CLI 版本无关。解析层 `CliPluginInfo.install_path` 为 `Option`（`parse_cli_plugins_json` 单点，真实样例作测试夹具），`get_all_plugins` 对无 installPath 的条目直接跳过（无磁盘目录可解析）；`get_all_skills` / `get_all_agents` 对 `get_all_plugins` 容错（`unwrap_or_default`，与 `get_all_mcp_servers` 一致）——plugins 数据源失败只少 plugin 提供的条目，不拖垮本地 user/project 条目展示。
- **排序 = 已安装 → 精选 → 热度 → 名称**：**已安装置顶（第一优先级，无论精选/热度）** → `pinned` 置顶 → `order` 升序（缺省排后）→ 安装量降序 → 名称。精选字段写在 marketplace.json 条目里（Claude 忽略未知字段，仅 CC-Box 解析）：
  `"ccbox": { "pinned": true, "order": 10, "category": "文档处理", "icon": "📄" }`。
  `category` 在条目没有顶层 `category` 时作回退；`icon` 支持 emoji / 短文本 / `http(s)` 图片 URL（图片加载失败时整块隐藏）。OSS 推荐市场清单（`data/plugin-markets.json`）同样支持顶层 `pinned` / `order` / `icon` / `category`。热度来自 Claude 的 `plugins/plugin-catalog-cache.json::catalog.plugins[*].unique_installs`（键 `name@marketplace`）；无热度数据排最后。行尾显示 `↓ 3.4k`（悬停说明数据来源），置顶条目名称前带 ★；纯本地读取，无额外网络。
- **自有精选市场 `ccbox-market`**：源码仓库是本机开发目录 `C:/ccbox-plugins`（git 仓库，Gitee 镜像 `orczh/ccbox-market`；仓库内清单条目仍是相对路径，源码镜像不变）。**面向用户的发布形态是 OSS 上的 archive 源清单** `${OSS}/market/marketplace.json`：每个插件打成内容寻址的 zip（`market/plugins/<name>/<sha256>.zip`，同内容同文件名、历史包不下线），条目 `source` 为 `{"source":"archive","url","sha256"}`，有 plugin.json 版本的写进条目 `version`（archive 安装前 CLI 读不到 zip 里的 plugin.json），没有的不写（CLI 按 sha256 计版本，内容变即新版本），组件摘要写进 `ccbox.components`。**为什么不走 Gitee**：Gitee 对部分网络出口要求登录，而 Claude CLI 跑 git 是非交互的（`GIT_TERMINAL_PROMPT=0`），全新机器注册市场被登录墙拦死（docs/development.md「便携版 Git 的凭据助手」续案）；URL 清单 + archive 全程 HTTPS，不碰 git。版本门槛：archive 插件源要 Claude Code ≥ v2.1.224（CC-Box 自动安装的 CLI 远高于此，只有手动锁定很旧版本的用户装不了）。发布命令与切换顺序 → docs/release-process.md「ccbox-market 发布」。**该市场不可移除/卸载**（后端 `remove_plugin_marketplace` 守卫 `CCBOX_MARKET_NAME`，前端隐藏按钮）。
- **ccbox-market 是首个/默认市场**：来源优先级 = OSS 推荐清单 `data/plugin-markets.json` 的当前值（`pinned: true, order: 1`）→ 离线兜底常量 `store::CCBOX_MARKET_SOURCE`。两处都应是上面的 OSS URL；**改推荐清单的 source 必须在带 `read_marketplace_json` 修复的桌面版发布之后**（旧版读不了 url 源的注册形态，顺序红线见 release-process）。市场列表里置顶（`model.ts::orderMarkets`），打开面板时默认选中它；未注册时退回第一个已注册市场。开发期本地注册：`claude plugin marketplace add C:/ccbox-plugins`（注册名取自 marketplace.json 的 `name`），与 OSS 形态同名 `ccbox-market`，同一台机器只能注册其中一个。已知边界：很老的版本可能把 `ccbox-market` 写进了 `customMarkets`（现在 `add_custom_market` 有保留名守卫，新版本不可能），这类配置沿用旧源不改写（`with_builtin_market` 不动用户条目）。
- **已注册市场的缓存归 Claude 所有**：git 源 = 克隆目录 + `lastUpdated`；**url/file 源 = Claude 落盘的清单文件**（url 源是 `plugins/marketplaces/<name>`，**没有扩展名**）。`read_marketplace_json` 是已注册市场清单的唯一读取口，按「installLocation 是不是目录」判，不按后缀——踩坑：只认 `.json` 后缀时 url 源市场注册后整列 loadError（测试 `ReadMarketplaceJson_url源清单文件无扩展名`，installLocation 形态取自 CLI 2.1.318 真实落盘）。CC-Box 只把**解析结果**内存缓存 60s（组件目录扫描 + `plugins list` 代价随插件增长），市场增删/刷新、插件安装或启停时失效。
- **刷新分流**：当前市场已注册 → Claude 的 `marketplace update <name>`（git 源 = git pull，需访问 GitHub 时无代理失败补提示；url 源 = 重新 GET 清单）；未注册 → 重拉 CC-Box 浏览缓存（url 源 GET 写 json 缓存；git 源 raw 优先，失败 clone 到临时目录后原子换入，避免窗口期读到半成品）。本地缓存新旧用列表头「更新于 YYYY-MM-DD」展示（注册 = Claude `lastUpdated`；未注册 = 缓存目录 mtime）。
- **启动预检查（未注册市场自动更新）**：应用启动异步触发（`store::startup_market_version_check`，lib.rs 非关键初始化区），后台单线程逐个未注册市场（含内置 ccbox-market）只 GET raw `marketplace.json`（KB 级，直连优先/代理兜底），与本地缓存做 **JSON 语义比较**（空白/键序差异不算更新，比只比 version 更稳）；检测到更新才重拉浏览缓存并广播 `market-updated {id: 市场名}`（前端在市场面板可见且无进行中动作时自动重拉列表，否则下次打开读到新缓存）——用户打开面板即可见最新条目，面板读缓存零阻塞。raw URL 按主机推导（github=raw.githubusercontent `HEAD`、gitee=`raw/master|main`、gitlab=`-/raw/HEAD`，未知主机尝试通用 `/raw/<branch>/`）；**版本文件拉取不到即静默退化**为不自动检查（本地目录源直读也无需检查），手动刷新仍可用。**多实例冲突**：git 源刷新双重互斥（进程内 `MARKET_REFRESH_LOCK` + 跨进程 `~/.cc-box/locks/market-refresh-<hash>.lock` OS 排他文件锁，拿不到即让位跳过——另一实例刷新结果等价）；tmp 目录用 `src-<hash>.<pid>.tmp` 进程间唯一。
- **组件明细（详情页「包含内容」）**：解析顺序是「清单/plugin.json 声明 → 扫描插件目录」：`commands|agents/*.md` 取文件名、`skills/*/SKILL.md` 取目录名、`hooks/hooks.json` 取事件名、`.mcp.json`/`mcp.json`（agent-plugins 新 schema）或 `mcpServers` 对象取服务器名、条目或 plugin.json 内联 `lspServers` / `.lsp.json` 取 LSP 服务器名（plugin.json 支持根目录 fallback）。**commands 是老版 skill 形态，市场详情与插件面板均并入 Skills 展示不区分**。源码目录优先取市场仓库内相对 `source`；远程源未安装时退到 `~/.claude/plugins/cache/<市场>/<插件>/<版本>/`；两者都没有时回退条目 `ccbox.components`（archive 源市场如 OSS 上的 ccbox-market，安装前没有本地源码——摘要是 `scripts/deploy-market.mjs` 按同一套目录发现规则在发布时生成的；`parse_components` 只在声明与实扫都为空时用它，有本地源码一律实扫）；再没有则显示「未声明内容」提示。
- **安装/卸载/更新**：CLI 包装，显式 `-s user|project|local`（project 以项目路径为 cwd），成功后 `invalidate_plugins_list_cache()`；120s 超时（`run_command_with_timeout`，argv + cwd + 管道独立线程 + 超时树杀）。
- **CLI 输出实时呈现（PTY 流式执行）**：市场/插件 CLI 操作（install/uninstall/update、marketplace add/remove/update、enable/disable）带 `action_id` 时走 `run_claude_pty_command`（pty.rs）——**隐藏 PTY 内执行**，输出渲染进 `PtyScreen` 字符矩阵（80×24 + 跨 chunk 状态机，覆盖 CUP 定位/CUF 移动/ED·EL 清除/滚动/OSC/SCS——CLI 的 Ink TUI 用「光标右移画空格 + 绝对定位重绘」，线性清洗还原不了，实测词间空格都是 `ESC[1C` 画的），按帧 diff 经 `plugin-cli-output` 事件 `{actionId, step, text, replace, reset}` 推送（`events::emit_all`，桌面 + 手机远程同链路）：新帧为上一帧前缀 → 增量行；否则整屏重置帧（前端清空重建）。`action_id` 由前端 `runAction` 生成传入，**None 时退回管道一次性执行不 emit**（旧远程桌面兼容）。**为什么必须 PTY**：管道下 Node stdout 块缓冲（实测 install 两行输出进程退出才一帧到达），CLI 只在 TTY 下走无缓冲交互渲染——这是唯一实时信息源；git 克隆自身进度仍看不到（CLI 内部捕获 git stderr）。前端 `PluginCliOutput.vue` 输出区（等宽、自动滚底、用户上滚即暂停跟随、200 行上限——矩阵只有最后一屏，滚动历史靠 Screen reset 逐帧重建），成功 2s 后自动收起、失败保持展开供查看复制最后一屏的错误原文。目标解析与 PTY 终端同源（`platform::cli_target`）；Windows 参数经 bash/PowerShell 统一单引号包装（`shell_quote`，内部 `'` 以 `''` 转义；市场来源 `validate_marketplace_source` 拒绝单引号）。auto-enable 段 `quiet` 静默执行不流式（CLI 对「已启用」恒报 ✘ 误报，展示必被误读为失败）。**cwd 必须显式设置**（`pty::pty_once_cwd`：调用方给了就用，否则用 Claude 配置目录）：portable-pty 在未设 cwd 时不继承父进程目录而是回退主目录（`CommandBuilder::current_directory` 的 `cwd.or(home)`）；Claude CLI 解析 git 时拒绝位于**当前目录内**的可执行文件（`Command 'git' not found or is in an unsafe location`），CC-Box 自动安装的便携版 Git 在主目录下的 `%LOCALAPPDATA%\PortableGit`——用户级操作（`marketplace add`、`-s user`）全都没有 cwd，曾一律跑在主目录、git clone 必失败（交互终端不受影响：它的 cwd 是项目目录）。
- **信任确认**：安装前 confirm 展示名称/来源/作用域，明示插件可能包含可执行的 skills/agents/hooks/MCP（对齐 Claude Code `PluginTrustWarning` 的意图）。
- **UI**：`MarketBrowser.vue` 宽屏三栏（市场栏三段：我的市场（注册徽标）/ Claude 注册 / 精选推荐（＋ 添加）→ 插件列表（搜索 + 已安装徽标）→ 详情（简介 + 组件分组 + 作用域/安装操作））。**移除与取消注册是两个独立按钮**：「移除该市场」= 仅从 CC-Box 列表删除（不动 Claude 注册）；「取消注册」= 仅 `claude plugin marketplace remove`（列表条目保留仍可浏览）；按 origin/registered 条件显示。**≤860px（含桌面窄窗）**：市场栏改为**左侧抽屉**（头部「市场选择器」打开，竖向列表，数量多也不挤），内容区为列表/详情钻取（返回键）；**手机（≤768px 且触屏）**再降级为底部抽屉并放大触控目标（插件行 ≥56px、按钮 ≥38px、开关 38×22）。
- **进行中反馈**：添加/刷新/安装都可能同步阻塞几十秒，卡片底部统一进度条（spinner + 文案 + 已耗时秒数）；添加表单内另有「已等待 N 秒（首次克隆最长约 2 分钟）」提示。
- **单动作忙标记**：`busyKey` 按「市场/插件 + 动作」区分——安装某个插件时只有该行与详情按钮显示「处理中…」，其余按钮仅禁用，避免无关插件也被标成更新中。

## Plugins 面板（已安装插件管理）

- 分组 = 项目 / 个人（scope）；条目展开显示**全部七类组件明细**：skills / agents（可调用）/ mcpServers / hooks / lsp / monitors / themes。`commands` 是老版 skill 形态，**并入 skills 展示不区分**（invoke 格式 `/name`）。
- 解析单点 `parse_plugin_commands_hooks` + `parse_plugin_extra_components`（store.rs）：每类组件都覆盖「默认位置独立文件 + plugin.json 声明/内联」双形态——commands/ 目录与声明路径；hooks/hooks.json、根 hooks.json 与 plugin.json 内联 object（键=事件名）/路径（字符串或数组）；`.lsp.json` 与 `lspServers` 内联/路径；`monitors/monitors.json` 与 `monitors` 内联条目（取 name）/路径；`themes/` 目录与 `themes` 路径（目录→扫 *.json，文件→名）。声明值落得到真实文件按文件读，落不到即为内联名。
- **条目管理**：悬停（触屏常显）「更新 / 卸载」——包装 `update_plugin` / `uninstall_plugin`（CLI，project 作用域 cwd=projectPath），卸载走 `uiConfirm` 二次确认（明示会一并移除其 skills/agents/mcp/hooks）；成功后重拉列表（写命令出口也会广播 plugins state-changed 供其他端刷新）。启停开关与官方 `claude plugin enable/disable` 同一逻辑。

## 项目级开关

`set_skill_enabled` / `set_agent_enabled` / `set_mcp_server_enabled` 增加可选 `sourceType/scope + projectPath`（缺省 = user，旧调用兼容）：

- skill/agent project：active = `<proj>/.claude/skills|agents`，disabled = `~/.cc-box/disabled/<category>/<projectKey>/`。
- mcp project：剪切 `<proj>/.mcp.json::mcpServers`；local：剪切 `~/.claude.json::projects[cwd]::mcpServers`。
- 前端 `findToggleIndex` 按条目自身 `sourceType` 精确定位（同名 project/user 行由点击行决定；未传来源的旧调用只匹配 user，防误改）。

## 已知边界

- hook 定位依赖条目键精确匹配，用户手改 settings.json 后需刷新（不模糊匹配是刻意的）。
- hook http/prompt/agent 类型编辑从面板摘要回填（url/prompt 单字段）；多 hook 命令条目仍需先合并再编辑。
- plugin 安装无取消能力（同步 CLI + 120s 超时）；失败透传 CLI stderr。
- `vue-tsc` 存量类型告警（App.vue/TerminalView 等）与本次无关，见任务记录。

测试：后端 `src-tauri/src/tests/{plugin_market,store_edit}.rs`；前端 `tests/editor/model.test.ts`（表单↔配置纯函数真值对拍）。
