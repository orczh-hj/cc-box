# 经验与偏好（动态）

> 本文件记录项目长期运行中形成的**动态内容**：修 bug 的经验、做功能的取舍、协作偏好、测试机与环境事实。CLAUDE.md 只放不随时间变的静态规则，本文件按需更新。
>
> **维护规则**：被用户纠正、踩坑、确认某方案有效后，立即在对应小节追加或改写条目；条目失效直接删除；同主题零散条目定期合并。每条写「做法 + 原因」，不写口号。

## 修复 bug

- **先建可复现环境再修**：修不了的问题（终端乱码拖了一个月）是在 `../xterm-webgl-repro` 建对照组（纯 WebGL / 10s refresh / 1s refresh）后才定位到 glyph atlas。没有复现手段就先造复现手段。
- **用户报障优先看日志或直接上测试机**：用户会发 `~/.cc-box/logs/*.log` 路径；有测试机就 ssh 过去看真实状态，不靠猜。
- **在测试机上用「和客户端完全相同的方式」重放一次，把链路逐段对半切**（2026-12，ChatGPT 登录后 `API error · Retrying`）：先核对落盘状态（登录凭据、激活的 Provider、`settings.json` 指向的代理地址与端口归属），再用 Python 按 Claude CLI 的请求形状直接打本地代理——1.7 秒拿到 `502 [upstream.invalid_response]`，一次就把问题从「登录 / 激活 / 终端」切到了「代理 → 上游」。失败路径原来不写日志，先补一行诊断（状态、类型、正文开头）再构建取证，日志显示「200、`content-type` 空、正文 `event: response.created`」才坐实：ChatGPT Codex 后端的流式响应不标类型，代理只看 `Content-Type` 判流式就中招。根因在 cc-switch 源码里有同样的注释和规则（「Codex OAuth 强制 SSE，但可能不标 Content-Type」），同类功能的坑先读它的实现能直接找到。对照实验要用时间戳逐行记（首字节 35 秒那次是偶发，重放两次都是 1.1–1.5 秒），别拿一次读数下结论。**重放的请求形态必须和真实客户端逐字段一致**：同一问题第二 round（`/model` 报 `undefined is not an object`），我重放时手写了 `"stream": false`，一次就通过，于是没修到点上；真实 SDK 的非流式请求根本不带 `stream` 字段，而代理把缺省当流式。用户两次点明「看看 cc-switch 怎么做的」——同类功能出兼容问题，第一步就该拿它的实现逐条对照（这次一对照就看到 `unwrap_or(false)` + 看 `Accept`），而不是先在测试机上造 pty / mock 做取证实验（那一轮花了很多步，还往测试机留了个 mock 进程）。
- **「关了也失败、重启才好」先查「设置是不是只在启动时读了一次」**（2026-12，智谱拉模型 `connection failed`）：reqwest 只在构建客户端时解析一次系统代理，CC-Box 运行中开关系统代理它不感知，旧客户端一直往旧代理端口连。取证顺序：先在测试机上用 curl 分别试直连与经代理（这次直连 25ms 通、经代理 SSL 失败），再看进程启动时间与用户改设置的时间先后，最后读库源码坐实（`Proxy::system()` 构建时调 `get_sys_proxies`）；cc-switch 源码里有同一条注释和对应的「连接被拒就重建客户端」做法。让用户重启验证是最直接的对照。
- **被用户点名「问题明确了吗」的那次**（同一天）：看到报错截图就按第一印象开始改，用户那句话里「我正用着 Codex 的代理」这层没核实，方案（选路规则）也没先给用户确认。报障里带场景描述的，先把场景的每种含义对上证据；有多种做法的修复先给方案，哪怕手已经很熟。
- **同一个根因有几份实现，就一次全改**（同一天第二轮）：「系统代理只在启动时读一次」这个坑在两个地方各有一份 HTTP 客户端——对话 / 拉模型用的 `UpstreamClients`，和 ChatGPT 刷新令牌用的 `codex_oauth::token::HttpClients`。第一轮只修了前者，我当时还写下「token.rs 不动」；结果用户运行中打开代理后对话仍失败，每笔等一分钟以上才报 `codex_oauth.network_error`。动手前先 grep 同类写法（`Client::builder()` 不带 `no_proxy` 的每一处），让它们走同一个出口；拿真实错误信息对照代码路径（这次的 `codex_oauth.network_error` 直接指向 token 刷新），不要只盯着自己刚改过的那条路。同类问题修到第三次用户要求统一设计，收敛成出站网关 [network.md](network.md)；对外 HTTP 现在只有这一个出口，再加请求不建新客户端。
- **「验证通过」要说得出现在哪一步的证据**：阅读器翻页中断那次，调试脚本只打印了「翻到 hasMore=false 就结束」，没核对是否真的到了开头，于是把后端误判成正常、去改前端。调试输出要带上「结束原因 + 结束位置」，排除一个环节前先确认它真的被排除了。
- **Claude Code 行为不确定就读源码**（`D:\orczh\Documents\office\claude-code-cli-master`）或官网文档 `website/content/claude-code-docs`。会话名解析就是复现 CLI `listSessionsImpl` 同路径解决的。
- **不逐个修，找共性**：用户明确要求「杜绝此类问题，而不是逐个修复」。Windows cmd 黑窗 → 统一 `platform::new_command` + 守卫测试；`claude_command` 找不到 `.cmd`、8747 端口占用、多实例远程失效，都是收敛成统一封装；系统代理的选路、重建在五个模块各修过一次，最后收敛成出站网关 [network.md](network.md)。判断信号：同一类问题在第二个模块出现，就不是再修一处，而是找统一出口。收敛之后请不带背景的新 agent 审核一次：这次它查出两条自己没看见的回归（重定向策略被统一改掉、总超时也会重发），都是「把几份实现并成一份时，漏看了各处原来不一样的默认行为」。
- **修完追问「有没有类似问题」**：一次把同类入口一起处理。
- **检查与执行必须闭环**：启动检查通过，后面执行就不该报错 → 检查和 spawn 共用 `platform::cli_target()` 单一入口。
- **不要把 bug 断言成预期行为**：曾有测试把主缺陷锁进断言。
- **修不动时先撤回再加码**：「关注代码改了什么，不要改得更复杂，大不了改回去」；方案行不通直接回滚到修改前。
- **根因判断以真机读数为准，复现页的预测先写在组名里再跑**：手机弹软键盘后输入框被遮这个问题，连着四轮「找到了」都被推翻（`vv` 阈值 / resizes-content、`offsetTop`、rAF 节流、xterm `_latestYDisp`），每一轮都是没有真机数据的推断；加了 `?vvdebug=1` 角标后一张截图就定了——raf、布局、fit 三组读数全正常，唯一异常是 `cursor row ∉ [vpY, vpY+rows)`。复现页把预测写进组名再跑，预测错的两组（公开 `scrollToBottom()` 到不了底、resize 前拉底无效）直接否决了当时的方案。真机取数工具优先于继续推理。微信里终端字形缩成 10px 那次同理，且多了两条：**探针要读出问题链路上的真实对象**（前两轮浮层量的都是自己另建的小 canvas，走的是另一条路径，全正常；换成读 xterm 真实字形图集里已栅格化字形的尺寸，才看出「量的」和「画的」差 2.6 倍）；**对照组优先同机另一浏览器**（同机夸克截同一页面，只差 `atlas` 那几行）。再加一轮逐项排除（回读 `ctx.font`）定到前导空格。
- **区分「帧不来」和「主线程忙」**：同时测 rAF 间隔、`setTimeout(0)` 延迟、longtask——rAF 慢而 setTimeout 正常且无 longtask = 浏览器节流帧，不是慢。Playwright `setViewportSize` 会把窗口压成 27px 高、Chrome 把 rAF 节流到 1Hz，是环境假象（真机 raf=61/s），别拿它当根因。**测过渡 / 动画类反馈前先量 raf**：本机自动化页面 raf 实测只有 2 帧/秒，真实鼠标点击后颜色过渡要等 0.6–1 秒才开始（过渡靠动画帧启动），看起来像「点了没反应」；程序触发的点击或调用 `getAnimations()` 会立即开始，别拿这两种读数互相印证。
- **scoped 样式里的深色主题覆盖要把整条选择器放进 `:global()`**：写成 `:global([data-theme='dark']) .tv { … }` 会被编译成 `[data-theme=dark]{…}`，后面的 `.tv` 被丢掉，变量挂在根元素上、对组件不生效且不报错——阅读器的深色配色（diff、用户发言底色、行内代码等）因此一直是浅色值。正确写法 `:global([data-theme='dark'] .tv) { … }`。加深色变量后要在深色主题下真看一眼，或到构建产物的 CSS 里搜一下编译结果
- **只在部分 Windows 设备上出现的终端问题，先怀疑系统自带的 ConPTY**：Win10 上全屏渲染鼠标全部失效、粗体 / 反色被重编码，根因都是 in-box ConPTY 太旧（不转发鼠标上报模式和备用屏幕切换）。对策是安装包随带微软单独发布的新版 ConPTY（`src-tauri/conpty/`），不在前端做接管——曾写的「滚轮转 PgUp/PgDn」兜底在出问题的机器上触发条件根本不成立。这类问题让 GPT 联网查官方 issue / PR 比自己翻快，但它给的版本号、PR 含义要自己复核（这次两处都有出入）。机制见 [docs/terminal-integration.md](terminal-integration.md)「安装包随带新版 ConPTY」。
- **`~/.claude/projects` 下的 `.jsonl` 不都是会话**：CLI 只把 `<UUID>.jsonl` 当会话文件（`getSessionFilesWithMtime`）。worktree 会在 `projects/` 下建一个新目录，里面只有元数据伴生文件（`mode` / `worktree-state` / `agent-name`）和 `<会话id>/subagents/agent-*.jsonl`；带 worktree 隔离的后台代理还会各留一个只跑过 `/clear` 的空壳会话文件。cc-box 曾按「任意 `.jsonl` / `.txt`」收，结果是同名 `clear` 的空壳进列表且打不开、元数据目录每次重建映射刷一条 warn。现在候选文件走 `store::is_session_file_name`，列表再滤掉无标题且名字只来自 slash 命令兜底的空壳（`is_slash_only_shell`，对 CLI 的有意偏离——CLI 的 `/resume` 仍列出它们）。排查时别只看文件首行下结论：worktree 伴生文件的 `cwd` 在后面的 system 行里。同仓库各 worktree 目录的会话现在并入主仓库项目展示（`build_project_mapping_in`：读 worktree 根目录的 `.git` 文件找主仓库，不起 git 子进程；同会话 id 保留 mtime 最新的一份，与 CLI 的 `/resume` 一致），worktree 不再作为独立项目出现；worktree 删除后其残留目录不再并入。CLI 2.1.179 在 worktree 存在时按会话 id 就能跨 worktree 恢复，不需要传文件路径。同一份数据在所有入口（首页、项目列表、历史会话、按 id 找文件）只读 `current_project_mapping` 一个来源：曾让首页读缓存判断「是不是 worktree」，worktree 在缓存建好之后才出现，下一次会话启动触发重建之前它一直作为独立项目显示。缓存现在每次调用做一次 `read_dir` 对账，新目录立即纳入（只读新目录）、节流窗口外重查没取到 cwd 的目录并重算 worktree 并入，不靠调用方手动失效。
- **读源码下的结论要用真实 CLI 做对照实验**：曾据 `loadSessionFile` 只查当前目录这一点断言「主仓库按 id 恢复不了 worktree 会话」，并据此规划了贯穿前端/协议的改动；实测 CLI 2.1.179 可以。先用「不存在的 id」做对照组再下结论，尤其是要据此扩范围的时候。
- **「同一条命令在 CC-Box 里失败、在终端里成功」：把失败进程的真实环境搬出来，只换一个变量做对照**：市场添加报 `Command 'git' not found or is in an unsafe location`，PATH 和 git 都正常，按报错字面查「git 在哪」没有出路。做法：读失败进程的环境块和 cwd（只读 PEB），原样灌给一次等价调用，先确认这样**不复现**，再逐个变量对照（这次换 cwd 一轮就定：主目录复现、项目目录不复现）。报错文案的判定逻辑从 `claude.exe` 里抽 JS 读（`dd` 定位字符串偏移），比猜它的查找规则可靠。机制与修法见 [docs/extensions.md](extensions.md)「CLI 输出实时呈现」。
- **PowerShell 下发布命令绕过 npm 直接调 node**：`npm run release -- --bump patch --notes '...'` 经 PowerShell 时 `--bump` / `--notes` 被 npm 吞掉、带空格的 notes 被拆散（报「需要指定 --bump」），用 `node scripts/release.js --bump patch --notes '...'` 传参干净。skill 里的 npm 写法是给 bash 的。
- **PowerShell 里逗号列表必须加引号**：`npm run download-deps -- --claude-versions 2.1.358,2.1.354,...` 经 PowerShell 时逗号列表被当成数组字面量展开成独立位置参数，`--claude-versions` 标志整个丢失，脚本只处理了第一个版本且 `--skip-git` 也没传到（2026-12 实际发生，白下载一半）。逗号列表加引号，或改用 Bash 工具跑。
- **Git Bash 调 wsl 时 `/mnt/...` 参数会被 MSYS 改写成本机路径**：`wsl -d Ubuntu-24.04 -- bash /mnt/c/.../x.sh` 经 Bash 工具跑，`/mnt/c/...` 被 Git Bash 补上 MSYS 安装前缀变成 `.../PortableGit/mnt/c/...`，WSL 内报 No such file；且 wsl.exe 自身 exit 0 掩盖失败（2026-12-30 准备 WSL 构建机时实际发生，脚本根本没跑）。调 wsl 传 WSL 侧路径用 PowerShell 工具，或命令前缀 `MSYS_NO_PATHCONV=1`。
- **Bash 工具每次调用都从会话起始目录跑，`cd` 不延续**：上一条命令里 `cd` 过的目录对下一条无效，`curl -o 文件名` 这类相对路径输出会落在仓库根（2026-12-30 发布 v0.17.32 期间实际发生两次：AppImage、插件脚本、api.json 落进仓库根）——而发布脚本的 `git add -A` 会把它们捞进 Release commit。下载/生成文件要么命令内显式 `cd`，要么写绝对路径；落错了先移走再 `git status` 确认干净。
- **wsl.exe 会剥掉参数里的嵌套引号，PowerShell 还会先行展开 `$(...)`**：`wsl -- bash -lc 'grep -nE "a|b" $f'` 到 bash 手里引号没了，`|` 被当管道拆；PowerShell 双引号串里的 `$()` `$f` 先被本机展开。调试类 wsl 命令的写法：grep 用多个 `-e` 替代带引号的 `|` 交替模式、需要变量时 PowerShell 里用反引号转义 `` `$ ``。构建命令（release.js 的 `remoteBuildCmd`）能正常是因为载荷里没有嵌套引号。
- **`pgrep -f` 的 pattern 出现在包装 bash 自己的 cmdline 里会自匹配**：`wsl -- bash -lc "pgrep -f 'tauri build'"` 永远返回 0（包装 bash 的 cmdline 就含 `tauri build` 字样），拿它做 until 轮询等「构建结束」永远等不到。pattern 写成 `[t]auri build`（括号转义让字面串不匹配自身正则）。
- **代码注释和手测条目里对第三方库行为的断言，按当前版本核实**：阅读器横向滚动的根因是注释写着「长公式由 KaTeX 自带的 `.katex-display`（`overflow-x: auto`）滚动」，据此容器没开滚动——katex 0.19.1 的样式表里没有任何 `overflow-x` 规则（行内公式则是 0.19 起自己会在运算符处折行）。同一缺陷还被手测条目写成「只有公式长到溢出时才有横向滚动条」的预期。排查时直接在 `node_modules/<库>/dist/*.css` 和构建产物里搜那条规则，再用真实组件渲染量 `scrollWidth`（临时 Vite 入口挂载组件 + Playwright 手机视口，别手抄 scoped CSS）。
- **全量测试偶发红、单跑稳定绿，先按「并行窗口竞争」排查再谈代码回归**（2026-12，`ProxyServer_PortLifecycle_009` 发布前两次全量红、单跑绿、第三次全量又全绿）：该测试故意探测端口生命周期（squatter 占住持久化端口 → 期望启动被拒 → 释放后重启复用同端口），释放与重启之间有窗口，并行测试或本机真实 CC-Box 的 provider-proxy 恰好绑走同端口就翻车。判断依据是「同一测试、失败点在端口绑定、三次运行结果不稳定」——这是环境竞争不是回归，不阻塞发布，报告里写明即可；发布前全量再跑一次取绿作为基线。
- **编辑面板的「视图合成」要以面板内的开关意图为准，不能直接传落盘 meta**（2026-12，Q Zhipu GLM 勾选「应用通用配置」没反应）：该 Provider 的 `meta.commonConfigEnabled` 已落盘为 `false`（曾被取消勾选），面板勾选后 `effectiveFrom` 把 `props.provider.meta` 原样传给 `resolveEffective`，过期 `false` 把本次勾选挡回覆盖层——JSON 一个字不变；保存路径不看 meta 反而正常，症状成了「勾选无即时反馈，保存重开才生效」。外部 common 更新触发的重算分支同理。对策：合并分支用 `viewMeta()` 强制 `commonConfigEnabled: true`（UI 意图就是「应用」）；以持久化数据为准的调用点（激活合成、Key 预检）继续用落盘 meta，不动。附带认知：覆盖层已物化通用配置内容的 Provider，勾选瞬间 JSON 不会有可见变化（物化值与 common 相同，合并结果一致），可见信号是保存后覆盖层被剔除、common 后续修改跟着生效。
- **mac 装「构建成功」的产物前，先证明这轮构建真的跑过**（2026-12，修复装到 mac 时第一次装的是旧产物）：一条 ssh 里 `git pull -q && nohup build & ; echo started`，pull 因 GitHub 网络失败（HTTP2 framing / promisor remote 报错）`&&` 短路——build 根本没启动，但结尾 `echo started` 无条件执行制造了假信号；构建监控 grep 的 `/tmp/cc-box-build.log` 是上次构建的旧日志，`Bundling CC-Box` 立即命中报完成，于是把旧产物装进 /Applications——哈希「一致」是假象（SRC 和安装目标本来就是同一个文件）。对策：启动构建前先 `rm -f` 旧日志再确认日志新建（`ls -la` 看 mtime）；完成标志用本轮独有且终态的行（`Finished 2 bundles`）；装完核对版本号与预期一致（本次 dmg 名还写 0.17.27，一眼暴露旧产物）。附带：mac 工作区的散文件残留（未提交改动与远程提交内容一致、diff 行数相同）会挡 pull，确认无独有内容后 `git checkout -- .` 丢弃再拉；mac 访问 GitHub 走 HTTP/1.1（`git -c http.version=HTTP/1.1 pull`）可缓解 HTTP2 framing 报错。

### 常见根因类型（排查时先对照）

| 现象 | 根因 | 对策 |
|---|---|---|
| 远程操作后桌面/另一端 UI 不刷新、状态不一致 | 两端各写一份逻辑 | 桌面单点执行 + `#[cc_command]` 出口广播 |
| 列表闪动、展开态丢失、性能差 | 局部更新用了全量刷新 | 静默刷新 + 本端写回环抑制 + 局部合并 |
| 关单个项目/会话整列表重载 | 同上 | 「处理一个元素时不必全体刷新」 |
| 手机端看不到新代码 | 只跑 `tauri:dev` 没 `npm run build` | 手机读磁盘 `dist/`，改前端必 build |
| 手机端「按钮明明在 DOM 里却看不见」 | `<button>` 的 UA 默认 padding 是 `4px 12px`，叠加全局 `box-sizing:border-box` 与小 `width`（如 20px）后内容区为负，里面的 SVG 被压成零宽——按钮在、占位在、computed style 全是 visible，肉眼就是没有。首页近期会话按钮抄了 SessionItem 的 `.action-btn`，却没带上 SessionsPanel 里 `:deep(.action-btn){padding:0}` 那层兜底 | 图标按钮一律显式 `padding:0`。排查**量图标元素的 `getBoundingClientRect()`**（不是按钮的），jsdom 组件测试与「样式 visible」检查都查不出这类问题；用本机 Playwright 自带的 Chromium 走 CDP 模拟手机（视口/DPR/`hover:none`/`pointer:coarse`/触屏/UA）打开生产页面截图，和用户截图逐项对照，三轮误判（怪数据、怪 CSS 特异性、怪缓存）一轮就定了 |
| 「mac 上没变化」 | 对方设备没 build / 没重启 dev | 先确认产物，再怀疑代码 |
| 输入框编辑键全失效 | Menu 复用 attach 冲突 | 菜单每次现建 |
| 弹窗整窗消失 | i18n 裸 `{...}` 编译炸 | 字面大括号转义 |
| 桌面出现手机布局 | 只按宽度判手机 | `≤768px and hover:none` |
| 手机上整页横向溢出（所有卡片一起被截断） | flex 子项默认 `min-width:auto`，被内容最小宽度撑开；`<input>` 有固有宽度（百分比/`flex:1` 在算最小宽度时不算数） | 给 flex 子项加 `min-width:0`（如 `SettingsView`），输入框加 `min-width:0`；只补内层元素没用，要看外层容器 |
| 新用户开启远程先看到局域访问码 | 弹窗保底逻辑把「中继未就绪」当成「中继不可用」，自动切局域视图 | 默认视图只看能力不看瞬时状态：仅中继未配置才默认局域；未连上就显示「连接中」等它 |
| 中继断开后一直显示断开，网络恢复也不重连 | tokio-tungstenite `connect_async` 全程无超时：TCP 已建立但对端 TLS/WS 握手无响应时 future 永久挂起，重连循环停在 `run_once` 里，代际取消也杀不掉它（要等连接返回才感知）。识别方法：日志停在最后一条 `relay disconnected, retry in Ns` 之后没有任何 relay 输出，而 `Get-NetTCPConnection -RemotePort 8800` 有 Established 且 CreationTime 对得上重试时刻，却没有 `relay connected` | 连接整体包 `tokio::time::timeout`（`connect_relay`，30s），超时按普通断线走退避。复现测试的假服务端必须攥住 accept 到的连接不读写，直接丢弃会立刻 RST，测出来的是 ConnectionReset 而不是挂起——判红时要看失败原因，不能只看红 |
| 配置丢更新（删掉的设备又回来、改名被覆盖） | 「`get_app_config` → 改 → `update_app_config`」三步，锁只盖住最后一步；Broker 与 GUI 并发写时后写者用旧值覆盖 | 依据现有值修改一律走 `store::update_app_config_with`（回调在锁内拿到当前值）；已配对设备只经 `mutate_paired_devices` 写 |
| 添加市场 / 安装插件报 `Command 'git' not found or is in an unsafe location`，终端里 git 正常 | 一次性 PTY 命令没给 cwd，portable-pty 回退主目录；Claude CLI 拒绝运行位于 cwd 内的 git，便携版 Git 就在主目录下 | `pty_once_cwd` 回退到 Claude 配置目录；给 portable-pty 的 `CommandBuilder` 传 `None` cwd ≠ 继承 → [docs/extensions.md](extensions.md) |
| v-for 里的输入框不聚焦 | 字符串 `ref` 在 `v-for` 内被收集成数组，取到的是数组而非元素，后续 `.focus()` 抛错被吞 | `v-for` 内用函数 ref；组件测试断言 `document.activeElement`，否则「通过」是假的 |
| 持状态锁时发事件 | `remove_conn` 在锁内 `emit`，当前不出事，但回调一旦回访状态即死锁 | 锁内只记标记，释放后再发 |
| 旧版用户功能异常 | 用了新版 CLI 特性 | 以旧版 CLI 为兼容基线 |
| 远程凭证「关闭浏览器就丢」 | 浏览器 localStorage 本身不持久化：Edge 配置的 LevelDB 损坏后半修复（2024-06 起所有站点的 localStorage 都不落盘）；同类还有 iPhone Safari 7 天清理、微信内置浏览器清缓存、存储不足淘汰 | 先判断范围：整个浏览器配置目录搜不到任何站点的 localStorage → 浏览器问题，不是 CC-Box 的。修法是把 `Default\Local Storage` 改名让浏览器重建。产品侧认证成功后调 `navigator.storage.persist()`（仅中继 HTTPS 有效，Safari 无效） |
| 手机弹软键盘后终端下方被挡、输入框不可见、打字没回显、不会自愈 | xterm 视口没贴底：用户滚动过（哪怕滚回了底部）之后，行数变少时可视范围的底边抬高；叠加 xterm 6 Viewport 的 `_latestYDisp` 被固定后 resize 不跟随 ydisp。移动端点「键盘」不走 keydown、打字经差分接管直发 PTY，触发不了 xterm 的 `scrollOnUserInput` | `XTermTerminal.vue` `pinToBottom`：fit 前贴底则 fit 后保持贴底（双 rAF，等 xterm 更新完滚动尺寸，调早了会被 clamp 回去）；`toggleSoftKeyboard` 聚焦前先钉到底。公开 `scrollToBottom()` 以视口当前位置为基准，视口与 ydisp 不同步时到不了底，必须用 `_core.scrollToBottom(true)`（升级 xterm 后复核）。与桌面平台/ConPTY/中继无关 |
| 远程首页「近期会话」的运行中会话显示项目名，进终端页后才变回会话名 | 服务端 `RemoteSession.name` 只来自内存镜像 `display_name`（仅显式重命名/hook `session_title` 才写，普通会话为 None）；前端 `adoptRemoteSessions` 回退项目名写进 `tab.name`，再靠另一份缓存 `historyCacheMap` 加载后 backfill 补救——同一信息两份状态各自补，时序对不齐 | 服务端在 `sessions.list` 唯一组装点 `merged_session_list` 按 transcript 一次解析（`store::resolve_session_name`），前端只取 `RemoteSession.name`，删掉历史缓存这条名源与 backfill；复现测试用 `CLAUDE_CONFIG_DIR` 临时目录造 transcript 走生产 `SessionsList` 路径 |
| 列表看着没按时间排序：右侧「刚刚 / 1h」交错 | 排序是对的，错的是时间文字——`computed` 里直接取 `Date.now()`，它不是响应式依赖，条目的文字冻结在挂载那一刻；后加入的条目挂载时是「刚刚」就一直「刚刚」 | 相对时间依赖共享时钟 `useNowTick()`（30 秒一跳，最后一个使用者卸载时停表）。模板里直接调函数的写法（如首页 `formatTimeAgo`）会随组件重渲染重算，不属于这一类 |
| 只在微信里终端字形缩成小点、格子大小正常，其他浏览器正常 | 微信 XWeb 内核（热更后）静默拒绝以空格开头的 `ctx.font`；addon-webgl 拼字体串 `${fontStyle} ${fontWeight}…` 非斜体时以空格开头，上下文停在默认 `10px sans-serif`；格子走 `measureText` 不受影响 | 构建期补丁给字体串补 `.trim()`（`scripts/lib/patch-xterm-font.ts`）；非法 `ctx.font` 不报错，靠回读判定。只在某个内置浏览器出现且突然出现，先怀疑内核热更而不是自己的近期改动。机制见 [docs/development.md](development.md)「xterm 字体串前导空格」 |
| SVG 图标 CSS 旋转偏心摆动（刷新图标，Chromium 预览正常、mac WebKit 上歪） | Safari/WKWebView 对 SVG 元素的 CSS 旋转默认原点是画布左上角而非中心；Chromium 按边框盒中心转，本地预览复现不了——跨引擎的动画问题别只用 Chromium 验 | 动画尽量放在普通 HTML 元素上（`ProviderCard` 的刷新按钮整体旋转，HTML 元素各引擎都绕自身中心）；必须转 SVG 时显式 `transform-box: fill-box; transform-origin: center`（`MarketBrowser` 市场刷新图标同类修） |
| 重建了 reqwest 客户端、重试还是不走系统代理（ChatGPT 登录「已收到授权」却登录不上；Broker 启动时代理关着、之后才打开） | reqwest 0.11 把系统代理（环境变量 + 系统设置）读进**进程级** `Lazy` 静态量（`proxy.rs` 的 `SYS_PROXIES`），`Client::builder()` 重建多少次拿到的都是第一次那份。「重建客户端 = 重读设置」这个前提在 reqwest 上不成立。线索：`rebuilt=true` 后仍失败、错误文本与直连一模一样、同机器上新起的进程却能通 | 代理地址自己读（`net::read_proxy_address`），显式 `.proxy()` / `.no_proxy()`。排查「只有长驻进程不行」时先对比**新起进程**走同一路径——通就说明是进程内缓存/状态，不是代码逻辑 |
| 面板里的开关勾了没反馈、保存重开才生效 | 视图合成函数直接传落盘 meta/配置，里面的过期布尔值压过面板刚切换的开关状态（Q Zhipu GLM 勾选「应用通用配置」不合并） | 面板内视图合成以 UI 意图为准（`viewMeta()` 覆盖对应字段），落盘状态只用于激活合成等「以持久化数据为准」的调用点 |
| 「一次性凭据 + 网络请求」的流程一失败就作废 | 授权码只能用一次，用户已经在浏览器确认过；网络抖一下就让人重来，体验上是「确认了但没反应」 | 网络类失败保留流程、退避重试到流程到期，并把「进行中」的阶段告诉前端（`flow.phase`）；上游明确拒绝（4xx）才立刻收尾 |
| 「取消登录 / 退出登录」点了没反应，正好在查额度 | 刷新 token 时持状态锁跨网络（为了单飞），代理不通一轮刷新卡十几秒，取消、退出全在锁上排队；页面上同时有别的功能在触发刷新（额度自动刷新）。所以「不相干的操作突然卡住」先查它们共享的那把锁 | 状态锁只在读写瞬间持有，网络刷新放进单独的刷新锁，排队方二次检查缓存；写回时核对「发出去的刷新令牌仍是当前登录的」，对不上就丢弃，不让在途刷新把已退出的账号复活 |
| 外部命令的输出字段名凭印象写（`scutil --proxy` 的端口写成 `HTTPSProxyPort`，实为 `HTTPSPort`） | 解析结果缺端口、连到 80 被拒；测试夹具照着错误的名字手写，于是解析器和测试一起「绿」 | 夹具用**真实机器上抓下来的输出**，不手写；解析器对「缺字段 / 非数字」必须返回 None 而不是拼出半截地址 |
| 并发时序测试假绿：量到「没被挡住」 | `#[tokio::test]` 默认单线程运行时，桩 handler 里的 `std::thread::sleep` 把测试任务自己也冻住，醒来时对手早已结束 | 涉及「A 卡住时 B 仍要及时返回」的测试用 `#[tokio::test(flavor = "multi_thread", worker_threads = 2)]`；写完加时间戳探针看一眼事件真实顺序，再删 |

## 开发新功能

- **CC-Box 只管 Claude Code；别的模型靠本地代理中转，不做多 CLI**（2026-12 用户定调：「ccbox不一样，它针对claude code设计，只处理它。只是对于别的apikey，想使用的话，需要中转」）。非 anthropic 协议的 Provider 由 Broker 持有的 loopback 代理做协议转换，用户操作不变；不写 `~/.codex/`、不依赖 Codex CLI、不做多应用类型。机制见 [docs/provider-management.md](provider-management.md)「多协议与本地代理」。
- **路由绑定激活快照，不绑定「当前激活的是谁」**：Claude settings 是全局文件、旧终端不会重读，所以代理请求按 route + 令牌找激活当时的配置快照——切换 Provider、编辑但没重新激活都不影响已在跑的终端；配置变了旧路由明确失败（`provider.route_stale`），不悄悄切到新配置。端口跨重启稳定：换端口 = 所有已写进 settings 的地址失效。
- **「需要代理」只按协议判断，严格校验放到建快照时**：官方订阅登录的 anthropic Provider 没有 Key，在激活入口调严格校验会把它拦掉。
- **Vue 未传的布尔 prop 会被转成 `false`**：`props.saved ?? true` 对未传的 `saved?: boolean` 永远走不到默认值；默认值要用 `withDefaults` 声明。
- **`concat!` 只接受字面量**：`include_str!` 可以直接放进 `concat!`，但 `const` 名不行；嵌入路径相对当前源文件（`src-tauri/src/` 下是 `../../`）。
- **axum 0.7（http 1.x）与 reqwest 0.11（http 0.2）的头类型不通用**：`axum::http::StatusCode` ≠ `reqwest::StatusCode`，跨界按名字 / `as_u16()` 传，不要互相比较。
- **测试里别用 `vi.stubGlobal('window', {...})` 整体替换 window**：展开拷贝丢了事件构造器，`trigger('click')` 直接报 `SupportedEventInterface is not a constructor`；只替换需要的属性（`window.open = fn`）。
- **第三方数据文件的导入执行要先看清链路**：用项目的 `sync:presets --dir` 同步 cc-switch 预设会执行上游的 TS 数据模块（项目既有流程）；先 grep 确认它只导入类型/枚举、没有 IO，再跑。上游新版可能已经自带你以为要自己加的条目（OpenAI API 预设），先看生成结果再决定要不要加自有预设。
- **优先复用 CLI，不自己造环节**：「不要自己额外引入环节，做多错多」。插件安装进度最终是把 CLI 的 PTY 输出实时推到前端，而不是自己做阶段通知。
- **不建第二份状态**：会话名唯一源 = transcript JSONL；编辑直接写 Claude 原生文件；不修改用户 `settings.json`（statusline 功能因此整体 git 撤回）。
- **兼容旧版 Claude Code**：大量用户仍在旧 CLI，mods/userConfig 等新特性暂缓。
- **远程操作一致性是铁律**：桌面端单点执行，远程只是触发器；每个新功能都要检查远程是否同样可用、手机宽度是否放得下。
- **简化方案优先**：能在现有链路上加就不新开链路（`--autostart` 与 `--broker` 合并成一个入口）。
- **用户给方向，实现自己想得更简**：「这是我的思路，具体实现你再想更好的方案」——要给出比用户设想更简洁的版本，而不是照抄。
- **方案可交叉评审**：用户会把方案贴给 GPT 对比，或要求「新 agent 评估优势和不足」；要能说清取舍。
- **破坏性操作二次确认**：桌面用 `uiConfirm`，Broker 托盘用原生确认对话框；单击显示/新建/开启远程/开启自启动/检查更新不确认。
- **UI 风格**：简洁、大气、与现有风格统一；图标而不是文字按钮；设置项多了要收敛；按钮间距/对齐/换行都要看；hover 时 padding 不应变。
- **表单只问用户才知道的事**（2026-12，Provider 编辑面板）：用户是来填的，不是来学的。只留「不填就没法用」的输入（地址、Key、模型），其余三类处理：程序能推断或纯属实现细节的不问、自动判断（走不走代理、地址是不是完整端点）；解释内部怎么工作的文案一律删（要靠一句话解释才看得懂的选项，问题在选项不在文案）；真正的少数派需求收进高级折叠，默认不可见。判据：删掉这项，大多数用户是否照样能用——能，就不该默认摆在界面上。标签被挤到折行算同一个问题（标签列宽写死过窄）。列表卡片同理：卡片上不写具体协议名（用户不关心），经本地代理的只标一个「代理」。
- **长列表的「好找」靠固定名单 + 分类，不靠猜热度**（2026-12，预设模板）：上游预设 148 个平铺按分类 + 拼音序，常用的被挤到后面；上游分类还有错位（OpenAI API、Gemini、Copilot 归到国内 / 第三方）。做法是手写一份「常用」名单放最前默认选中、一张分类修正表纠错，都不进生成物；不做搜索框、不做使用频次统计。名单内容主观，先拟好给用户增删再动手。
- **和 cc-switch 同类功能不比它多步骤**（2026-12，ChatGPT 登录）：CC-Box 自己加的风险勾选、说明段、要点第二次的链接，cc-switch 都没有——「能否像 cc-switch 一样，尽可能简洁」。做同类功能前先读 cc-switch 的对应实现（本机常有下载的源码），确认步骤不多于它；确实做不到的（授权网页里的步骤由 OpenAI 决定）拿参数对照说明白。
- **列表里的叶子卡片保持纯展示，store 在列表层接线**（2026-12，Provider 卡片额度行）：卡片只收 props、发事件，不在 `setup` 里调 store——现有卡片测试不装 Pinia，直接读 store 会让它们全挂；「挂载后去取数据」的触发点也放列表层的 `watch`，面板挂载时配置还没加载完、列表是空的，写在卡片 `onMounted` 会永远不触发。机制见 [docs/provider-management.md](provider-management.md)「额度查询」。
- **不做模糊猜测，用明确清单**（2026-12 用户纠正两次）：不按 Key 内容的前缀推断鉴权方式，也不按变量名子串（`TOKEN|KEY`）判定是否敏感——`CLAUDE_CODE_MAX_CONTEXT_TOKENS` 因此被显示成密码。特殊情况就那么几个，列成固定名单（预设自带的 `apiKeyField`、后端 `extract_api_key` 认的变量）；默认一种，名单里的例外。
- **远程文案不要局限「手机」**：电脑浏览器也能连；设备不要用「手机」图标。
- **手机适配**：hover 才出现的按钮在手机上要常显；软键盘只由图标开关唤出；点击终端不弹键盘；滚动自动收起键盘。
- **长耗时操作必须有可见进度**：转圈超过几秒就要有阶段信息，否则用户以为卡死。
- **失败要有提示和操作指导**：不提供 token 输入，提供改选设备/扫码/复制连接码的指导；连接恢复后自动复原，不要求用户手动操作。
- **发布纪律**：先 Gitee 后 GitHub 分开推；代理开了国内站点可能不通；release notes 中文、面向用户、不写模块名；`--bump major/minor` 只在明确指定时用；发布后核对 GitHub 编译目标平台。
- **屏幕帧里的文本猜不准就换数据源**：手机复制靠反渲染 xterm buffer 猜折行，表格/代码总出错；换成读 transcript JSONL 的 `message.content`（原文无折行），快照只做兜底。diff 不在正文里，由 Edit/Write 入参合成。
- **复制分两种口子**：长按选中 = 渲染后看到的文字（按 Range 遍历 DOM，表格单元格补制表符，不用 `selection.toString()`——移动端 Safari 跨单元格会丢）；块复制键 = 源码。复制键只给「整条消息」和「代码块」，正文/表格靠长按。
- **阅读器里所有复制键的反馈必须一致**（2026-12 用户在 mac 上指出「公式复制按钮点击没有响应」）：点击后一律变绿色打勾。公式的复制键曾照终端做成「图标不变、只把灰色加深一点」，实测点击有效、内容也进了剪贴板，但那点变化肉眼看不出来。同一次明确的还有：行内公式与正文同色，只有反引号的行内代码带色。
- **markdown-it 自定义 token 的渲染规则必须按 `idx` 取**：`rules.myToken = (tokens, idx) => …tokens[idx]`，写成 `tokens[0]` 会拿到前一个文本 token（inline 子 token 不在 0 位），且不报错只是渲染错内容。
- **解析 transcript 先对真实语料统计再写规则**：只看几份文件会漏情况。对 `~/.claude/projects` 全量跑一遍「顶层键 / 标志位 / 块类型 / 相邻同 id 行」的统计（610 份、30 万行），才发现 `server_tool_use`、`mcp_tool_result`、助手消息里的 `tool_result`、`isCompactSummary`、`<task-notification>` 这些形态。配对键两边名字不同：调用块是 `id`，输出块是 `tool_use_id`。源码副本可能缺文件（`types/message.ts`），改读构造函数（`utils/messages.ts`）和落盘代码（`utils/sessionStorage.ts`）。
- **对外部格式做「形态识别」而不是「类型名识别」**：按字段判断（有 `tool_use_id`→输出、有 `name`→调用、有 `text`→正文），新版本新增的类型只要字段不变就自动兼容；形态都不认识的块保留原始 JSON 折叠显示，不静默丢弃。
- **界面默认简洁，内容按需读取**：折叠的块只占一行；CLI 内部内容、未知块、思考过程、工具调用全部折叠，展开才占空间。长列表向上滚动按锚点翻页（消息 id），不按页码——翻页期间新增消息不会造成重复或遗漏。
- **「还有没有更多」由数据源判定，前端不按「拿满一页」猜**：历史 bug——首次只读文件尾部，尾部不足一页时被猜成没有更多，更早的消息永远加载不出来。后端返回 `hasMore`（窗口被截断 / 锚点之前还有）。另：列表滚不动就触发不了 scroll 事件，渲染完要补一次「不足一屏则直接加载」，否则短内容翻不了页。
- **用户报「只显示了一部分」先核对部署**：比对线上入口文件哈希（`curl` 首页的 `assets/index-*.js`）与本地 dist，确认运行的是新代码再查代码。
- **给 transcript 内容写匹配规则前先看真实文件**：终端上看到的不是文件里存的。历史 bug：Read 输出在屏幕上是 `N→内容`，按它写正则一条都不命中——transcript 里实际是「数字 + 制表符」，`→` 是 CLI 现场渲染的。
- **Token 统计只读 `~/.claude/projects/**/*.jsonl`，不读 `~/.claude/stats-cache.json`**：后者是 CLI 自己的缓存，本机停在 2026-09-30 不再更新，且没有按项目拆分。统计口径：assistant 行按 `message.id` 去重取最大值（一条回复拆成多行落盘、usage 相同）；`BufReader::lines()` 用 `filter_map(Result::ok)`，用 `map_while` 会在第一条坏行处截断整个文件。「全部历史」实际只覆盖磁盘上还留着的 transcript（本机最早 2026-07-09，更早的已被 CLI 清理）。
- **热更新的数据必须晚于「能读懂它的客户端」发布**（2026-12，ccbox-market 切 OSS 源）：`deploy:data` 的推荐市场清单对全体客户端即时生效，而读 url 源注册形态的 `read_marketplace_json` 修复还在没发布的桌面版里——清单先推了，约 1 分钟后发现回滚。判据：凡是客户端**按数据内容决定走哪条代码路径**的热更新内容（市场源形态、协议字段、预设 schema），发布前先问「线上最老的客户端拿到这份数据会怎样」，答不上来就先发客户端。发布对象的先后顺序写在 `cc-box-release`「顺序规则」。客户端发布后也不要无依据地再等几天：等待期本身有代价（本例是新版用户仍拿旧清单、照样撞登录墙），而残留面只是软问题（旧版未注册用户面板报错、升级自愈）——两边都摆出来再定，别只算一边。
- **Gitee 登录墙不在 CC-Box 能修的层面**：便携版 Git 的凭据助手只决定「怎么要凭据」，服务器要不要凭据由 Gitee 按网络出口决定（docs/development.md「续案 2026-11-30」）；再调 git 配置也只是换一种报错。绕开 git（清单走 URL、插件走 archive）才是解——Claude Code 原生支持，CC-Box 不用另造机制。
- **资源开关遇到同名旧内容一律覆盖，不报冲突**（2026-12 用户定调：「覆盖旧的，以用户新的为准」）。skill/agent/MCP 的启用/禁用曾把「目标位已有同名」当冲突报错，实际那是 CC-Box 自己以前存的备份（禁用过 X、后来又以同名新建了 X，再关闭就报 `already disabled`）。用户点的是当前列表里看得到的那一条，他的操作就是权威；守卫保护的只是一份用户看不到的残留。

## 协作偏好

- **先方案后实施**：讨论/分析任务只出方案，用户说「开始」才动手；大功能进 plan 或 worktree。
- **改文件只用 Read/Edit/Write**，不用 bash 脚本、sed、PowerShell 改文件（被强调多次；PowerShell 5.1 会把 UTF-8 中文写坏）。
- **不要老跑测试**：「测试又发现不了问题」。只在用户要求时跑；简单功能不写测试；审核时发现无意义自闭环测试直接删。
- **每次改动做测试决策，不必须新增测试**：2026-11 全量审查约 1400 条测试的结论——真正的自闭环不多，主要问题是「一个字面量一条测试」的碎片化和「名字说保护了、断言没保护」；治理顺序是先删恒真/透传、再表驱动合并、最后对失效保护做故障注入重写。详见 docs/测试编写原则.md。
- **重写关键测试必须做故障注入**：临时制造它声称能拦的错误确认会红再恢复；只读审查认为是有效保护的测试里，注入后有 3 条仍然绿（非持有者输入、订阅表清理因无 test-only 写入/订阅观测点无法断言，属已知缺口）。
- **审核用新 agent**：几乎每次发布前都说「新 agent 审核一遍」，可选 haiku 做轻量审核；大改动分多 agent 按模块审。
- **要快要简**：「这不是一个简单需求吗？跳出维度想简洁方案」「太久了」「给出最简实现」「改 global css 不优雅，直接改源」。简单需求不要拖长流程。
- **不擅自扩展**：只做点名的事，不顺手加功能；评估后不要的功能直接 git 撤回，非本会话的修改不动。
- **同一信息全局只留一个状态管理**：用户明确要求「同一个信息在全局应该只有一个状态管理，避免冗余和重复实现」（2026-12，远程会话名）。同一数据存多份、各处各补一层合并/回填，时序注定对不齐；修法是收敛到唯一出口一次解析，而不是在前端再加一层合并。但收敛到服务端出口时要考虑**版本错配**：手机 WebUI 由 relay 提供、版本跟 relay 走，桌面端可以长期不更新，`deploy:web` 后就是「新前端 + 旧桌面端」——删掉前端回退前先确认旧服务端缺该字段时不退化（会话名补名因此保留一条走旧只读命令 `get_session_details` 的兼容路径，名源仍是 transcript）。
- **Broker 映射缓存过期**（2026-12）：「真实项目路径 → `~/.claude/projects/` 目录」映射不可逆计算，只能扫描建表；表按进程各缓存一份，唯一的失效点是 hook SessionStart，而 hook 只到跑终端的窗口进程。手机的不带 `ptyId` 读请求（历史列表、首页数据、会话详情）全在 Broker 执行，Broker 的表自启动后从不刷新——缓存建好之后才出现的项目在手机上历史为空、会话名解析不到、首页不显示，桌面端却正常。修法是 `get_project_dirs` 未命中时节流重建（`PROJECT_MAPPING_REBUILD_GAP`），让每个进程都回到文件系统这个唯一来源，而不是加 IPC 互相同步。排查特征：Broker 启动时间早于出问题的项目目录创建时间。
- **不反复问**：「不要问我，持续监控直到解决问题」「无需确认，不要问我」。但不可逆操作（删除、覆盖、发布）仍先确认。
- **"已读"状态两端要一起清**（2026-12，会话 pending）：Rust 侧 `SessionEntry.pending` 与前端 `tab.pending` 是同一信息的两份，只有浏览器 attach 清 Rust 侧、桌面查看只清前端本地。`hook-status` 每个事件都下发，状态机忽略的事件（recap 的 `SubagentStop`、`idle_prompt`）照样把 Rust 侧旧值推回前端。排查方法：用 `[hook-server] received` 日志按终端还原事件序列，再对照 `apply_hook_event` 找哪条路径让状态变了；别先猜是哪个事件（这次先后错猜成自动提示和 brief 模式）。**修"同一信息多处写"的 bug 要全量搜所有写入点再改**：第一轮只在看到问题的那个文件里收敛，漏了 store 的 `setActiveTab`（点击 Tab 查看走的就是它），白跑一轮 mac 安装；写入点搜的是 `pending = false` 这种字面写法还不够，要把该字段的全部读写列出来逐个归类。
- **CLI 源码副本比本机 CLI 旧**：`claude-code-cli-master` 没有 recap / brief Stop 强制 / goal 续跑等新特性；源码里找不到时再到当前二进制里 grep 标识名（`grep -a -o ".\{N\}关键字.\{N\}"`）。读源码下的行为结论要用本机日志对照。
- **提交/推送/发布/部署都要明确说**：「不要自己就提交」；说「推送」就只推送。
- **本机的 CC-Box 不可随意操作，mac 测试机的可以直接杀、直接装**：本机（Windows 开发机）的 CC-Box 通常在跑用户的工作会话——往往也包括当前这个 Claude 会话——杀/重启会一起断掉；需要重启它（如注入 `CC_BOX_RELAY_URL`、`CC_BOX_WEB_DIR`）时给命令，由用户在外部 PowerShell 操作。mac 测试机 `wangdatong@192.168.5.119` 的 CC-Box 没有这层顾虑，kill / `open -a` / 重装都不用问。两边都只杀占端口者。
- **测试流程**：打包发到测试机（win `F416-02@192.168.5.200`、mac `wangdatong@192.168.5.119`）由用户手测，通过后再发布；给用户「最小测试条目清单」。
- **mac 只是测试机：上面不改代码、不暂存，本地推送、mac 拉取**（2026-12-02 用户明确）。要上 mac 测的版本 = 本地先提交并推送，再 ssh 到 mac `git pull` → `npm run tauri:build` → 替换 `/Applications/CC-Box.app`；未提交的 WIP 想上 mac 测也一样先提交。不要为了绕过推送把分支直接推到 mac 仓库，也不要在 mac 上 stash / 合并——从 Windows 拷过去的 WIP 文件常带 CRLF，mac 没开 `autocrlf`，`stash pop` 会把整文件当成改动而冲突（2026-12-02 实际发生）。
- **mac 测试机安装不备份旧版**：直接替换 `/Applications/CC-Box.app`，不要留 `CC-Box.app.bak-*`。
- **票据页（`/?dl=`）禁止任何落盘**：建连路径（hello）里新增会写 localStorage 的逻辑必须排除票据连接，否则系统浏览器打开直链会留下痕迹（守卫：`Transport_TicketBootUsesTicketToken_1` 的「setItem 未被调用」断言）。
- **「按公开标识认领 / 合并」只能在授权事件上做**：clientId、deviceCode 这类辨认用的 id 不做鉴权，凡是会**删别人条目**的合并（已配对设备、会话归属等同理）只能发生在带授权语义的时机（扫码后首次连接、持有旧 secret），不能挂在每次 hello 上——否则任何一台已配对设备报别人的 id 就能把对方永久踢出。写这类逻辑时先问「攻击者已有一台合法设备能干什么」，再看每次连接的路径有没有删东西。
- **远程/中继改动**：先 `npm run dev:relay` 本地全链路跑通再部署。
- **用户会切换设备**：常在 win 上开发、推送到 mac 拉取测试，再回 win；推送后说明 mac 端如何拉取/编译/安装。

## 文档与表达

- **客观冷静，拒绝口号式表达**；面向用户的文档不写内部实现细节（「生成设备身份与配对码」之类删掉）。
- **一段话能说清就不分点**；回复先结论。
- **踩坑记进正本，红线进 CLAUDE.md，经验进本文件**；一次性分析稿不新增文档；过期文档直接删。
- **记规则时一次说清写在哪**（「记到 CLAUDE.md，最多三行」「写进相关文档」），不重复解释。
- **不臆造机制**：CLAUDE.md 里曾出现不存在的「追加内容到 CLAUDE.md 记忆文件」表述，被要求删除。
- **Gitee 没有 release**，发布说明里不要提。
- 公开仓库（`C:/ccbox-plugins`、官网）不写 CC-Box 侧实现细节。

## 环境事实（会变，过期即改）

- GitHub 下载/克隆必须代理，推送偶尔可直连；代理经 `set_proxy` 开关，偶尔崩溃、不定时恢复；开代理后 Gitee/OSS 可能无法访问，用完及时关。
- 上传 OSS 不需要代理（国内站点）。
- 发布脚本按命令分域，全程开代理可一次跑完（见 cc-box-release skill「标准流程」）。
- `cargo test` 必须在 `src-tauri/` 下执行：`.cargo/config.toml` 按当前目录发现，其中的 `runner`（test-runner.ps1）负责给链接了 tauri 的 lib 测试 exe 放外挂 manifest。从项目根用 `--manifest-path` 跑不会加载它，测试程序启动即 `0xC0000139`（找不到 `TaskDialogIndirect`），cargo 只报 `test failed` 且没有任何用例输出；PowerShell 子进程继承了「严重错误不弹窗」的错误模式，系统弹窗也看不到。
- 本机 PortableGit 的状态不等于新用户首装：本机 `etc\gitconfig` 的 `credential.helper` 早已是 GCM，新解压的仍是包内 `helper-selector`。「只在用户机器出现」时先对比这类落盘状态。
- mac 打 DMG 时不要在 Finder 里拖动刚生成的卷，否则 `hdiutil detach` 失败。
- `claude plugins list --json` 的输出结构由账号级 feature flag 决定，不是只由版本决定：2.1.318 起开启内置插件特性的账号会多出 `cc-plugin-*@builtin` 伪插件条目（AGENTS.md、隐私开关等，无 installPath），同版本的本机没有这些条目——「本机同版本能解析」验证不了输出契约，曾被 installPath 必填的 serde 结构整体反序列化失败拖空 skills/agents/plugins 三面板（2026-12 用户报障）。CLI 文本输出契约一律按最宽兼容解析：外部输入的字段可选化（`Option` + 缺省跳过），下游面板对聚合数据源容错（`unwrap_or_default`），不让单源失败放大成三面板全空。
- `npm run release -- --bump` 在上个版本已完整发布后仍可能锁死旧版本续跑：`releaseFullyDone` 要查 GitHub Release 状态，网络抖动（schannel handshake failed）时查询失败被判「未完整发布」，`resolveTargetVersion` 锁定旧版本、每步幂等跳过，修复代码被吞进错误的 `Release vX.Y.Z` 提交且不产生新版本。症状：输出里 tag/CI/Release/OSS 全部「跳过」且目标版本等于已发布版本。处理：确认网络恢复后**重跑同一命令**即可正常 bump（工作区改动已在错误提交里，新 Release commit 无内容也没关系，tag 指向新提交即包含修复）；判据是看 `resolveTargetVersion` 的锁定提示行。
