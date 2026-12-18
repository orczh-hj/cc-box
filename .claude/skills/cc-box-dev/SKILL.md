---
name: cc-box-dev
description: CC-Box 开发任务的通用规则——修 bug、做新功能、改交互/面板/设置、分析报错或日志、新增命令/事件/协议消息，任何改动本项目代码的任务都用它。内容是"在什么条件下按什么规则判断"，不是固定流程：任务不确定性不同，节奏不同（只要结论 / 做法已明确 / 做法待定），以及本项目反复踩坑的共性——简单需求走最短路径、证据先于推理、不扩范围、该停才停。也含两台测试机（mac、win）的信息与安装命令、装完如何给测试清单、改动对应发哪个端。发布命令细节走 cc-box-release。
---

# CC-Box 开发

本 skill 不规定步骤顺序。它给的是判断依据：这件事有多大不确定性、什么时候该停、哪些做法在本项目反复被证明是对的。细节正本不在 skill 里：

- 取舍与偏好、常见根因 → [docs/lessons.md](../../../docs/lessons.md)
- 检查清单完整版、子进程封装、测试机与本地验证 → [docs/development.md](../../../docs/development.md)
- 测试写法 → [docs/测试编写原则.md](../../../docs/测试编写原则.md)
- 红线 → [CLAUDE.md](../../../CLAUDE.md)「开发约定」
- 发布的命令、故障处理、验收 → `cc-box-release`

## 先判断这件事的不确定性

动手前判断属于哪一档，按档决定节奏。判断依据是"做法或范围是否已经确定"，不是任务是 bug 还是功能。

| 档 | 什么时候是 | 默认节奏 |
|---|---|---|
| 只要结论 | 用户说"分析""只分析原因""不要修改""待我审核""给方案"，或问"为什么/怎么回事" | 读代码、日志、测试机，给结论和证据；不改代码 |
| 做法已明确 | 用户点名具体改动；根因和修法都清楚的小修；用户说"直接开始""无需确认"；已确认方案的延续 | 直接做，中途不问 |
| 做法或范围待定 | 有多种做法且取舍影响大；会新增环节、状态或入口；会动多处代码；用户在讨论思路 | 给方案（含更简的替代）和推荐，等用户说"开始" |

档位会在中途变化：已明确的改动做着做着发现要扩范围或换做法，就回到"待定"档先对齐；分析中途用户说"开始修"，就进"已明确"档。

## 贯穿全程的判断规则

### 简单需求走最短路径

先判断是不是简单需求。是，就找改动最小的做法（一条 CSS、复用 CLI 已有输出、合并两个入口），不新开链路。以下信号说明走偏了，退回问题本身重新找路径：

- 开始叠第二层补丁（过滤不够就包一层，包装不够再防重入）
- 为了一个功能新增一套状态、一个入口或一个中间环节
- 用户给的是思路，照抄实现而不是想更简的版本
- 简单需求做成了长流程
- 修 bug 时为准测的触发路径配机制

**不因为修问题而专门设计复杂机制。** 修 bug 的方案只改出问题的那一处：根因坐实的，一行 CSS / 一个守卫 / 一个参数就够了。根因没坐实的（读码只能推出"可能"），下一步是取证（一条 warn 日志、一次真机复现），不是为猜出来的每条路径各配一套互斥、重试、协议字段、兜底重载、调试通道——机制越多，新增的问题越多，而真正的原因还没碰到。方案里出现"为新场景新增状态 / 字段 / 入口"时先问证据是什么；拿不出证据的那部分从方案里拿掉，留成待取证项。

### 证据先于推理

- 根因和方案要建立在读到的代码、日志、真机读数上。连续几轮"找到了"都被推翻，说明是在推理而不是取证——先造取数手段。
- "还是不行 / 没变化 / 以前可以"：先确认对方运行的是新代码（手机要 `npm run build`、mac 测试机要拉取+build+重装、远程要部署、dev 要重启），确认前不改代码。
- 只在用户机器上出现：先查环境（PATH、代理、杀软、旧版 CLI、权限、落盘状态），再怀疑代码。
- Claude Code 行为不确定：读源码或 `website/content/claude-code-docs`，不凭印象。
- 不臆造机制：没读到的函数、文件、行为不写进结论和文档。
- 依赖平台/浏览器/ROM 行为的结论标明"待真机验证"，最小可用版本先让用户真机试。

### 不扩范围，但同类一起处理

- 只做点名的事，不顺手加功能、不加用户没要的环节。评估后不要的功能整体撤回，非本会话的改动不动。
- 修缺陷时找共性：同类入口、同类写法一起检查并收敛到统一封装，不逐个修。
- 改动越改越大时回滚到修改前重新想，而不是继续加。

### 新增代码要落到的位置（实施前对照）

- 远程：桌面单点执行，远程只是触发器；检查远程和手机宽度下是否同样可用
- 登记链：新 command → `rpc_dispatch` registry；写命令 → `#[cc_command]`；新事件 → `events.rs`；新协议消息 → `remote/protocol/` 四处同步；前端调用经 `transport.ts`；新 JS API → capabilities。完整版见 CLAUDE.md 检查清单
- 兼容：旧版 Claude Code CLI 能力基线；旧桌面/旧 relay 与新前端并存时的降级
- 状态：同一信息全局只有一个来源，直接读写 Claude 原生文件，不改用户 `settings.json`
- UI：与现有风格统一，图标优先；手机上 hover 按钮常显；长耗时操作有可见进度；失败有提示和操作指导；远程文案不局限"手机"
- 破坏性操作二次确认（`uiConfirm` / 托盘原生对话框）

## 需要停下来问的条件

只有命中这些才停，其余情况做完再说。多条命中时一次问完。

| 条件 | 为什么 |
|---|---|
| 不可逆且影响用户的东西：删除、覆盖、发布、部署、提交推送 | 「不要自己就提交」；说"推送"就只推送 |
| 会打断用户正在用的 CC-Box（本机 Windows 开发机，通常包含当前会话） | 杀/重启会一起断掉；要重启就给命令让用户在外部 PowerShell 操作。mac 测试机的可以直接杀、直接装 |
| 系统级副作用：计划任务、服务、注册表 | 由用户手动操作 |
| 范围要扩大或做法要换 | 用户确认的是原方案 |
| 同一问题修了两次仍不行，或连续两轮审核不过 | 再改是叠补丁；回到取证或方案 |
| 影响其他会话的并行工作 | 其他会话可能在同时改同一批文件 |

用户说"不要问我""继续"时，上表第一、二行仍然有效，其余不再问。

## 验证

测试通过不等于修复。验证方式跟改动类型走，不默认跑全量测试：

| 改动 | 验证 |
|---|---|
| `src/` 前端 | 桌面 `tauri:dev` 即时生效；手机/浏览器必须 `npm run build` |
| 远程相关 | `npm run dev:relay` 本地全链路，先跑通再部署 |
| 依赖/构建链/xterm | 生产构建 `npm run build`（dev 不复现压缩缺陷） |
| Rust | `cargo check` 确认编译 |
| 平台相关（mac 编辑键、Windows 子进程、手机浏览器） | 打包发测试机，给用户最小测试清单 |
| UI 样式 | build 后让用户看，每轮微调都要 build |

测试决策：改到的行为已有测试保护就复用；没有且有风险才新增；没有风险就不写。「不写测试」是正常结论。bug 修复默认先写复现测试（红→绿），依赖真实环境难以复现的可以不写，但给手动复现步骤。已有测试红了先怀疑实现，不放宽断言迁就实现。

跑测试、新 agent 审核在用户要求时做；审核范围 = 本次 diff，任务里写明"同时质疑方案是否是最短路径"。

### 涉及 UI 变化的改动：能验证的自己验，验不了的交给用户

测试通过只说明逻辑没坏，说明不了界面问题修好了——组件测试跑在 jsdom 里没有布局，样式、遮挡、滚动、闪烁、真机上的表现都反映不出来。所以这类改动按下面分工：

- **我能完全验证的，直接验，不交给用户**：逻辑（单元/组件测试，修复前红、修复后绿）；布局数值（真实组件挂到临时 Vite 入口，Playwright 模拟手机 / 桌面视口，量 `scrollWidth`、`getBoundingClientRect()`、截图对照）；编译与契约（`cargo check`、协议样例往返、类型检查）。验完写明量到了什么数。量数值不够：**每张截图逐个看操作后的状态**（滚动到底、展开、切换之后），控件有没有被裁、有没有跟着跑——只量容器溢出量、不看控件，复制键被裁和跟着滚这两处就是用户在 mac 上看出来的。
- **列待检查条目时写清前置条件**：入口是哪个页面（局域直连 / 中继页面 / 桌面窗口）、页面由谁提供（中继页面是 WebUI 部署的产物，桌面端更新不会更新它）。前置条件写错，用户按条目测出来的是旧代码，白跑一轮。
- **验不了的，装上 mac 测试机让用户人工检查**：真实应用里的整体观感、交互手感、动画与过渡、桌面端原生表现、手机真机（微信 / Safari 内核、软键盘、安全区）、时序类问题（闪一下、晚一秒出现）、需要真实会话 / 真实远程链路的现象。这类条目在报告里单列成「待你检查」，每条写操作和预期，标出哪条是设计如此不算 bug。
- **交付前逐条归类**，不许把没验的说成已修：一条改动里可能一半能量、一半只能看（如公式横向滚动：溢出量能量，复制键在真机上好不好点只能看）。
- **尽可能全自动**：上 mac 的流程（提交 → 推送 → ssh 拉取 → 后台构建 → 替换 → 重开 → 核对哈希）全部由我经 ssh 执行，不让用户手动操作；只有提交 / 推送本身要用户明确说。验证用的临时页面、脚本用完即删，不留在仓库里。

提交、推送、发布仍按原有规矩：用户说了才做。

## 改动方式与环境约束

- 改文件只用 Read/Edit/Write，不用脚本、sed、PowerShell 改文件。
- 按目录找文件，不全量搜索；本机散热受限，长时高负荷的任务（全量 cargo test、多 agent 并行）按需使用。
- `cargo test` 在 `src-tauri/` 下执行。
- 需要整体可撤回的大功能：开功能前 commit 基线或开 worktree；用户说不需要就不用。

## 测试机

### 三台机器的角色

| | 本机（Windows 开发机） | mac 测试机 `wangdatong@192.168.5.119` | win 测试机 `F416-02@192.168.5.200` |
|---|---|---|---|
| 用途 | 开发；桌面效果看 `tauri:dev` | 主要手测机，手机连它的局域网测远程 | Windows 平台问题的手测 |
| 杀进程 / 安装 | 不能：跑着用户的工作会话（通常包括当前会话），要重启就给命令让用户在外部 PowerShell 操作 | 可以，不用问 | 可以直接远程安装，不用问 |
| 代码怎么过去 | — | 本地提交推送 → mac `git pull`；没推的提交用 `git bundle` 经 ssh 送 | 本地打包，`scp` 安装包 |
| 安装 | — | mac 上构建后替换 `/Applications/CC-Box.app` | 远程静默安装；启动由用户手动点（ssh 启动的程序落在 Services 会话，桌面上看不到；计划任务拉起被用户拒绝过，不再用） |

两台测试机 SSH 都免密。

### 新代码在哪个端生效

- 桌面窗口：`tauri:dev` 即时生效
- 手机/浏览器：读磁盘 `dist/`，改完必须 `npm run build`
- 远程链路本地验证：`npm run dev:relay`（本地 relay + tauri dev，手机连电脑局域网）
- 用户在 mac 局域网用手测：装 mac 测试机，手机连 mac
- 想在真手机上看生产效果：`npm run deploy:web`（见「发布」）

### mac：拉取 → 构建 → 安装

mac 是测试机：上面不改代码、不暂存、不合并。源码在 `~/Desktop/czh/cc-box`，node 在 `/opt/homebrew/bin`。

ssh 前清掉代理环境变量（局域网地址不走代理）：

```bash
MSSH="env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy -u ALL_PROXY -u all_proxy ssh -o BatchMode=yes -o ConnectTimeout=10 wangdatong@192.168.5.119"
```

拉取并后台构建（增量约 2 分钟；依赖变了先 `npm install --no-audit --no-fund`）：

```bash
$MSSH 'export PATH=/opt/homebrew/bin:$PATH; cd ~/Desktop/czh/cc-box && git pull -q && (nohup npm run tauri:build > /tmp/cc-box-build.log 2>&1 < /dev/null &); echo started'
$MSSH 'tail -5 /tmp/cc-box-build.log; pgrep -fl "cargo|tauri build|vite build" | head -3'   # 查进度，出现 bundle 路径即完成
```

本地有未推送的提交：不打散文件、不把分支直接推到 mac 仓库，用 bundle。

```bash
git bundle create /tmp/cc-box.bundle <mac 上已有的提交>..main
scp -q /tmp/cc-box.bundle wangdatong@192.168.5.119:/tmp/cc-box.bundle
$MSSH 'cd ~/Desktop/czh/cc-box && git pull -q /tmp/cc-box.bundle main && git log --oneline -1'
```

不要 `scp` 散文件再在 mac 上 `stash`/合并：从 Windows 拷过去的文件带 CRLF，mac 没开 `autocrlf`，会把整文件当成改动而冲突。

安装（退出应用和 Broker → 替换，不留备份 → 重开 → 核对）：

```bash
$MSSH 'export PATH=/opt/homebrew/bin:$PATH
  SRC=~/Desktop/czh/cc-box/src-tauri/target/release/bundle/macos/CC-Box.app
  osascript -e "tell application \"CC-Box\" to quit" >/dev/null 2>&1; sleep 3
  pkill -f "CC-Box.app/Contents/MacOS/cc-bo[x]"; sleep 2
  rm -rf /Applications/CC-Box.app && ditto "$SRC" /Applications/CC-Box.app && echo installed
  shasum -a 256 "$SRC/Contents/MacOS/cc-box" /Applications/CC-Box.app/Contents/MacOS/cc-box | cut -c1-16
  defaults read /Applications/CC-Box.app/Contents/Info.plist CFBundleShortVersionString
  open -a CC-Box'
$MSSH 'ls -t ~/.cc-box/logs/*.log | head -1 | xargs tail -15'   # 启动日志无报错、relay 已连接
```

两行哈希一致才算装上。release 二进制已 strip，不要用 `strings` 查符号判断。

### win：打包 → 分发 → 远程安装

```bash
npm run tauri:build                                    # 本地构建，产物在 src-tauri/target/release/bundle/nsis/
F=src-tauri/target/release/bundle/nsis/CC-Box_<版本>_x64-setup.exe
scp -q "$F" "F416-02@192.168.5.200:C:/Users/F416-02/Desktop/"
ssh -o BatchMode=yes F416-02@192.168.5.200 "certutil -hashfile C:\Users\F416-02\Desktop\CC-Box_<版本>_x64-setup.exe SHA256" 2>&1 | tr -d '\0\r' | grep -E '^[0-9a-f]{64}'
sha256sum "$F"                                         # 两边一致
```

远程安装（结束进程 → 静默安装 → 核对 exe 时间和大小）：

```bash
ssh -o BatchMode=yes F416-02@192.168.5.200 "taskkill /f /im cc-box.exe & timeout /t 2 /nobreak >nul & C:\Users\F416-02\Desktop\CC-Box_<版本>_x64-setup.exe /S & timeout /t 8 /nobreak >nul & dir C:\Users\F416-02\AppData\Local\CC-Box\cc-box.exe & tasklist | findstr /i cc-box" 2>&1 | tr -d '\0'
```

- 安装位置 `C:\Users\F416-02\AppData\Local\CC-Box\`，日志 `C:\Users\F416-02\.cc-box\logs\`
- 装完由用户在桌面启动；启动后可 ssh 用 `tasklist | findstr /i cc-box` 和日志确认
- ssh 输出带 `\0` 和 GBK：加 `tr -d '\0'`、`grep -a`；嵌套引号会吞 `$`，带变量的 PowerShell 命令不经 ssh 传，改用 cmd 命令

### 装完之后

给用户「最小测试条目清单」：每条写操作和预期，标出哪条是设计如此不算 bug。用户按清单手测，通过后再发布。

## 发布

命令、故障处理、验收表的正本是 `cc-box-release`。这里只定"什么时候发哪个"和"发之前要满足什么"。

### 按目的选动作

| 用户想要的 | 动作 |
|---|---|
| 自己先在手机上看效果 | `npm run deploy:web`，不发版本 |
| 自己先在 mac/win 上手测 | 装测试机，不发版本 |
| 正式发版本 | `npm run release -- --bump patch --notes "..."`，走 `cc-box-release` |

### 这次改动要让哪些端更新

| 改了什么 | 手机能看到 | 桌面用户拿到 |
|---|---|---|
| 只改 `src/` 前端 | `deploy:web` | 发版本 |
| 改了 `src-tauri/` | 发版本 + `deploy:web` | 发版本 |
| 改了 `remote/relay/`、`remote/web-assets/` 服务逻辑 | 另加 `deploy:relay` | 按是否带桌面修复 |
| 改了 `remote/protocol/` | 发版本 + `deploy:web`（relay 只透传，不用重编） | 发版本 |

多个都发时先桌面、后 WebUI / relay：新桌面向后兼容旧 UI，反序会让新 UI 调到旧桌面白名单外的命令。用户问"需要桌面端也发布吗"按这张表答。

### 发之前

- 用户手测通过并明确说"发布"；说"部署"只部署，说"发布"只发布，不连带提交或推送别的
- 用户要求时先新 agent 审核，审核通过再发；没要求不默认做
- `release.js` 的提交是 `git add -A`，工作区所有未提交改动都会进发布提交。发布前看 `git status`，不属于这次的东西先分开，并告诉用户
- 用户说"先不发布"：停下，解释这次改了什么

### 发之后

- 按 `cc-box-release` 的验收表核对本次实际发布的对象
- 告诉用户另一端怎么拿到：mac 测试机 `git pull` 重装，手机/浏览器强刷
- 推送后 `deploy:web` 只更新手机端页面，桌面端仍要装新版本

## 收尾

- 向用户报告：改了什么、没做什么、如何验证。一段话说清就不分点。
- 文档按 CLAUDE.md「文档更新逻辑」表落到对应正本；经验与偏好进 `docs/lessons.md`。
- 修不动或方案行不通：干净回滚（还原修改文件、删除新增文件、恢复线上），复盘原因和备选方向。

## 症状 → 先查什么

| 症状 | 先查 |
|---|---|
| 远程操作后桌面/另一端 UI 不刷新 | 写命令是否走 `#[cc_command]` 出口、registry 是否登记 `write(Sect)` |
| 关单个项目/会话整列表重载、闪动 | 是否用了全量刷新而非静默刷新 / 本端回环抑制 |
| 手机端看不到新代码 / "以前可以" | 是否 `npm run build`；对方设备是否拉取并重装 |
| 手机端按钮在 DOM 里却看不见 | 量图标元素的 `getBoundingClientRect()`；图标按钮显式 `padding:0` |
| 日志里搜不到 | 哪个进程写的、文件按进程启动日期，搜全部日期 |
| 终端白屏无输出 | `pty-error` 是否到达前端；CLI 路径是否可执行（`platform::cli_target()`）；生产构建是否命中 xterm 坏产物 |
| Windows 弹 cmd 黑窗 | 是否绕过 `platform::new_command` |
| "8747 被占用" | 死进程的子进程持有继承句柄（`clear_socket_inherit`） |
| 插件/market 安装失败 | 报 `git not found or is in an unsafe location` → 命令 cwd 是否落到主目录（`pty_once_cwd`，docs/extensions.md）；用户是否开了代理；`claude_command` 是否解析到 `.cmd`；便携版 Git 的 `credential.helper`、服务器是否要求登录（docs/development.md） |
| 测试程序启动即 `0xC0000139` | 是否没在 `src-tauri/` 下执行 `cargo test` |
| 弹窗整窗消失 | i18n 文案里的裸 `{...}` |
| mac 输入框编辑键失效 | 原生 Edit 菜单是否每次现建 |
| 桌面出现手机布局 | 是否只按宽度判手机（应为 `≤768px and hover:none`） |
| 手机上整页横向溢出 | 外层 flex 子项和 `<input>` 是否缺 `min-width:0` |
| 配置丢更新 | 是否走了「读→改→写」三步；应用 `store::update_app_config_with` |
| 手机端新项目历史为空、桌面正常 | Broker 映射缓存过期（启动时间早于项目目录创建时间） |
| 中继断开后不自愈、网络恢复也不重连 | 日志是否停在最后一条 `relay disconnected, retry in Ns` 后再无 relay 输出（连接卡死）→ docs/lessons.md「中继断开后一直显示断开」 |
| 只有用户机器出现 | PATH、代理、杀软、旧版 CLI、TCC 权限 |
