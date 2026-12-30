---
name: cc-box-release
description: CC-Box 发布（桌面安装包 / WebUI / relay / 官网 / Claude Code 参考文档）。当用户说"发布"、"release"、"版本更新"、"部署 webui"、"部署 relay"、"部署官网"、"更新文档"时使用此 skill。
---

# CC-Box 发布

## 先判断：这次要发什么

CC-Box 有 **6 个相互独立的发布对象**。桌面版本发布 ≠ 其他生效；不同改动只需要发对应部分。
先读 `git log` / `git diff --stat` 与用户意图，按下表决定动作，再逐项执行。

| # | 发布对象 | 内容 | 命令 | 什么时候需要 |
|---|---|---|---|---|
| 1 | **桌面程序包** | 各平台安装包 + `latest.json`（OSS 更新通道 + GitHub Release 存档） | `npm run release -- --local --bump patch --notes "..."` | 任何 `src-tauri/`、`src/`（桌面内嵌 UI）、版本号、发布说明改动 |
| 2 | **WebUI** | 手机/浏览器页面（生产 relay 磁盘目录 `/opt/cc-box/web`） | `npm run deploy:web` | `src/` 前端改动，且希望手机端立刻看到新 UI |
| 3 | **relay 二进制** | 服务端（认证/配对/透传） | `npm run deploy:relay` | `remote/relay/`、`remote/web-assets/` 服务逻辑改动 |
| 4 | **官网** | `website/`（ccbox.orczh.top） | `npm run deploy:site` | `website/` 改动，或参考文档数据更新后需要上线 |
| 5 | **Claude Code 参考文档** | `website/content/claude-code-docs/` 数据源 | `npm run sync:cc-docs`（只更新本地） | 需要同步最新官方文档时；上线还要跟 #4 |
| 6 | **ccbox-market 插件市场** | OSS 上的 archive 源清单 + 插件 zip（`oss://cc-box/market/`） | `npm run deploy:market -- --market C:/ccbox-plugins` | `C:/ccbox-plugins` 仓库的插件内容或清单有变动 |

**常见组合**

| 本次改动 | 需要发布 |
|---|---|
| 只改桌面 Rust（`src-tauri/`） | 仅 #1 |
| 改前端（`src/`），用户希望手机端也更新 | #1（桌面内嵌 UI）+ #2（手机/浏览器） |
| 改 relay 服务逻辑 | #1（可选，若同时带桌面修复）+ #3 |
| 改协议（`remote/protocol/`） | #1 + #2（relay 只透传，不用重编） |
| 改官网 | #4 |
| 更新 Claude Code 文档数据 | #5，再 #4 上线 |

**顺序规则（涉及多个对象时）**

1. **先桌面 #1，后 WebUI #2 / relay #3**：新桌面向后兼容旧 UI；反序会出现新 UI 调用旧桌面 `rpc_dispatch` 白名单外的命令
2. **推荐市场清单（`deploy:data`）的 source 切换必须在承载它的桌面版 #1 之后**：清单是热更新、全体客户端即时生效，旧桌面版读不了 url 源市场的注册形态（→ #6）
3. 官网与参考文档互不依赖桌面版本，可随时独立发布

---

## 1. 桌面程序包

### 发布前检查（必做）

1. **测试全绿**：`cd src-tauri && cargo test` + `npm test`（`remote/web-assets` 改动时另跑 `cd remote/web-assets && cargo test`）
2. **协议改动**：确认四处同步（crate 定义 / protocol.ts / samples / remote/docs/protocol.md）
3. **敏感文件与无关改动**：`git status` 不应有 oss-config.json、截图、日志、本地测试安装包（`*-setup-local.exe` 已在 .gitignore）。**release.js 提交是 `git add -A`**——无关改动会一并进 Release commit，发现时先单独提交或暂存；新增 Rust crate 时必须把它的 `target/` 加进 `.gitignore`（否则数百个 .o/.pdb 进 Release commit）
4. **版本号一致性**：`package.json` / `src-tauri/tauri.conf.json` / `Cargo.toml` 三处由脚本统一 bump；手工本地试构建不要只改其中一个（`APP_VERSION` 取 `package.json`，包版本取 `tauri.conf.json`，二者不一致会让更新标记 `fromVersion` 判等失效）
5. **构建机就位（`--local` 前提）**：三台构建机（win 本机 / mac 测试机 / 本机 WSL2）的 `~/.cc-box/release/signing.key + signing.pwd` 在位（WSL 侧指 WSL 内 home）且 mac 可 ssh。私钥文件、密码、各机路径记在仓库根 `SIGNING-KEY.local.md`（`.gitignore` 的 `*.local.md` 忽略，`git add -A` 捞不到）——**丢了密码只能换钥、存量用户自动更新断一次**，找密码先看它
6. **先开代理**：代理不通时 `gh release view <上次版本>` 查询失败，脚本会把**已发布完的上一版**误判为「未完成的发布」——不 bump、不写 CHANGELOG，却把全部改动 `git add -A` 提交成一个与上一版同名的 `Release` commit。症状：首次运行就打印 `检测到未完成的发布 vX.Y.Z`。处置：确认该 commit 未推送后 `git reset --soft HEAD~1` 撤销，开代理再重跑

### 标准流程

```bash
npm run release -- --local --bump <level> --notes "<notes>"
```

prepare（bump 三处版本号 → CHANGELOG → `git add -A` 提交）→ 分仓库推送 main + tag → **三机并行本地构建**（不走 GitHub CI）→ OSS（产物 + 当版 `notes/<版本>.json` + `latest.json`）→ GitHub Release 建正式版（产物 best-effort 上传，失败仅告警）。全程开着代理即可一次跑完（脚本按命令分域）。

- **断点续跑**：任何一步失败 → **重跑与首次完全相同的命令**（含 `--bump` 与 `--notes`），脚本幂等并自动锁定在途版本。不要改成 `--exact`。构建按机器粒度跳过：该机产物已就位（存在且非空）则不再构建
- **构建机日志**：输出逐行带 `[mac]`/`[wsl]`/`[win]` 前缀实时回传；单机超时 60 分钟，超时只 kill 本机进程句柄——**任一机失败导致脚本退出时同理，wsl 内/远端构建会被孤儿化继续跑**（v0.17.32 实测发生两次），重跑前先确认已安静（`pgrep -f 'tauri build'`，并发构建会同抢 cargo 锁；产物判定只认本地 `releases/`，孤儿跑完也不会被收集，白烧电）
- **网络域**：GitHub 走代理（默认 `127.0.0.1:33210`，`CC_BOX_PROXY` 可覆盖），Gitee/OSS 强制直连，局域网 ssh/scp 清代理。代理不可用但 GitHub 直连正常时，用 `NO_PROXY="github.com,githubusercontent.com,objects.githubusercontent.com"` 前缀直连续跑（`release.js` 只覆盖 `*_PROXY`，不碰 `NO_PROXY`）
- **分仓库推送**：GitHub 失败阻断；Gitee 失败仅告警。**Gitee 滞后会让 WSL 构建机（remote 走 Gitee）SHA 校验失败**——报错先按提示补推 Gitee 再重跑

### 构建拓扑（为什么是这三台机器）

**Linux x64 只能在 x86_64 上原生构建**——mac 是 Apple Silicon，装 Linux 虚拟机只能出 aarch64 包（现有 linux-x64 用户的更新通道会断），因此 Linux 包固定放本机 WSL2（原生 x64、零模拟、`wsl` 直调），mac 只出 mac 包：

| 构建机 | 产物 | 调用方式 |
|---|---|---|
| win 开发机（本机） | `CC-Box_x.y.z_x64-setup.exe` + `.sig` | 本机 `npm run tauri:build` |
| mac 测试机（192.168.5.119） | `..._aarch64.dmg`、`CC-Box.app.tar.gz` + `.sig` | ssh，仓库 `/Users/wangdatong/Desktop/czh/cc-box` |
| 本机 WSL2（Ubuntu-24.04） | `..._amd64.AppImage` + `.sig` | `wsl -d Ubuntu-24.04`，仓库 `~/cc-box`（remote 走 Gitee 直连） |

- **构建机构建的是 tag 指向的 commit，不是 main HEAD**：调用方（`release.js` 的 `remoteBuildCmd`）先 `git fetch origin` + `git checkout --detach <sha>`，构建机平时停在 detached HEAD（上一轮留下的），所以是 fetch 不是 pull。main 在 tag 之后继续前进（如 Cargo.lock 补提交、发布脚本修复）不影响发布。checkout 放调用方而不是 runner 里——构建机执行的是 checkout 后工作树里的 runner，可能是旧版。取 tag 的 commit SHA 用 `rev-parse "vX.Y.Z^{commit}"`（annotated tag 对象 SHA ≠ commit SHA，且 Windows cmd 会吃掉裸的 `^`，必须带引号）
- **统一构建入口** `scripts/remote-release-build.sh`（mac 与 WSL 共用）：校验 HEAD == Release commit（fetch/checkout 没落地或 Gitee 镜像滞后在此拦截，绝不构建错版本）→ `npm install` → 显式检查签名钥文件（不能靠 `cat` 失败兜底：`export` 内建会吞掉命令替换的退出码，`set -e` 拦不住）→ `tauri build --config scripts/tauri-updater-config.json`
- **产物名**：mac updater 包是 Tauri `createUpdaterArtifacts` 的固定命名 `CC-Box.app.tar.gz`（无版本/架构后缀，与 `.sig` 同在 `bundle/macos/`，dmg 在 `bundle/dmg/`），与 GitHub 资产、OSS 历史版本同名；其余为 `产品_版本_架构` 命名
- **签名产物**：裸 `tauri:build` 不生成 `.sig`（`tauri.conf.json` 未启用 `createUpdaterArtifacts`）；发布构建统一加 `--config scripts/tauri-updater-config.json`（独立文件是为了绕开 cmd/bash/wsl 三层引号）。macOS/Linux 的打包目标由 `tauri.macos.conf.json` / `tauri.linux.conf.json` 提供
- **顺序**：OSS 先上（更新通道先上线）→ GitHub Release。更新通道在 OSS，GitHub 产物只是存档镜像
- **产物完整性**：mac 产物 scp 后字节数核对（`stat -f%z`，拦半截传输）；WSL 产物经 `/mnt/c/Users/orczh/cc-box-out/` 中转本地复制，`cp` 失败即非零退出；内容完整性由签名链兜底
- **目标可覆盖**：`CC_BOX_MAC_SSH` / `CC_BOX_WSL_DISTRO` 环境变量临时改 mac 目标 / WSL 发行版

**WSL 构建机环境**（2026-12-30 已就绪，记备查）：Ubuntu-24.04 默认用户 `orczh`（密码锁定，root 走 `-u root`）；apt 清单 `build-essential curl file git xz-utils pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev libfuse2t64`（**libssl-dev 必装**，干净系统没有它 `openssl-sys` 编译失败；**libfuse2t64** 是 AppImage 工具运行时依赖）；node 20 在 `~/.local/node`、PATH 写进 `~/.profile`（runner 的 `bash -lc` 靠它）；rustup + cargo 走 rsproxy 镜像；npm registry npmmirror。全链路国内直连免代理。装包用 `wsl -d Ubuntu-24.04 -u root --`（默认用户带 sudo 会挂死）。

### WSL 打包工具缓存（一次性，防 GitHub 下载拖死构建）

tauri 首次 AppImage 打包要从 GitHub 下载 5 个文件到 WSL 的 `~/.cache/tauri/`，**命中即跳过**。WSL 直连 GitHub 慢且不可靠（16MB 数分钟~更久，还可能停住），是本地发布最常见卡点——**预置缓存 = 一次投入，之后每次发布免下载**，出错面大幅缩小。

| # | 缓存文件名 | 来源 |
|---|---|---|
| 1 | `linuxdeploy-x86_64.AppImage` | `github.com/linuxdeploy/linuxdeploy`（continuous） |
| 2 | `linuxdeploy-plugin-appimage.AppImage` | `github.com/linuxdeploy/linuxdeploy-plugin-appimage`（continuous） |
| 3 | `AppRun-x86_64` | `github.com/tauri-apps/binary-releases`（tag `apprun-old`） |
| 4 | `linuxdeploy-plugin-gtk.sh` | `raw.githubusercontent.com/tauri-apps/linuxdeploy-plugin-gtk/master/` |
| 5 | `linuxdeploy-plugin-gstreamer.sh` | `raw.githubusercontent.com/tauri-apps/linuxdeploy-plugin-gstreamer/master/` |

- **缓存名不全是 URL basename**：#2 没有 `-x86_64` 后缀（v0.17.32 实测：按 basename 放 miss，tauri 重新下载了一份无后缀的），其余 4 个按 basename 放即命中。文件都要 `chmod +x`
- **现成恢复源**：Windows 中转目录 `C:\Users\orczh\cc-box-out\tauri-cache\` 已存全套（2026-12-30 经代理下载）。WSL 缓存丢失/换机时直接恢复，**不需要再走网络**：`wsl -d Ubuntu-24.04 -- bash -lc "cp /mnt/c/Users/orczh/cc-box-out/tauri-cache/* ~/.cache/tauri/ && chmod +x ~/.cache/tauri/*"`（cp 后把 #2 重命名去掉 `-x86_64`）
- **命中判定**：构建日志出现 `Downloading https://...` = 该文件缓存 miss；`Bundling CC-Box_*_amd64.AppImage` 出现且没有新的 Downloading 行 = 全部命中
- **疑似卡住时先分辨**：`ls -la ~/.cache/tauri/` 看目标文件字节数是否在长——在长就是慢不是死，等；不动才是真卡（杀进程→恢复缓存→重跑）
- **枚举方法**（tauri 升级后清单可能变）：从 WSL 的 `node_modules/@tauri-apps/cli-linux-x64-gnu` 二进制抽 URL——`grep -a -o -E https://[A-Za-z0-9_./-]+ <二进制>`，**要同时搜 `github.com` 和 `raw.githubusercontent.com` 两个域**（gtk 插件就漏在后者过）；Windows 版二进制没有 Linux 打包代码，只能去 WSL 抽。字符串可能相邻拼接，读的时候留意还原
- 代理只绑 Windows `127.0.0.1`，WSL 经宿主网关 IP（`172.27.0.1`）连不上代理，别绕这条路；Windows 侧下载用 `-x http://127.0.0.1:33210`（配 `--http1.1` + 重试更稳）

### 特殊情况

| 场景 | 处理 |
|------|------|
| 脚本中断/失败 | 重跑同一命令（首选） |
| 单个构建机失败 | 修复该机后重跑同一命令（已完成平台自动跳过）；SHA 校验失败 = 构建机没 checkout 到 Release commit（fetch/checkout 失败、工作区有冲突改动、Gitee 镜像滞后），先看 `[mac]`/`[wsl]` 日志里的 git 报错 |
| 发布中途要改发布脚本/文档 | **先单独 `git commit` 再重跑**：重跑的 `gitCommit` 是 `git add -A` + `Release vX.Y.Z` 消息，不单独提交会被当成 Release commit推走（v0.17.32 实测：Cargo.lock 补提交就是这样被推上 main 的）。main 领先 tag 不影响构建 |
| 仅补传 OSS | `npm run release -- --oss-only vX.Y.Z`（GitHub 产物没传齐时自动回退本机 `releases/<ver>/` 产物，全程免代理） |
| GitHub Release 产物上传失败 | 不阻断（更新通道在 OSS）；重跑同一命令自动补传 |
| Gitee 推送告警 | 不阻断；补推：`git -c http.sslVerify=false push https://gitee.com/orczh/cc-box.git main --tags`。**始终分 URL 推送**（多 URL origin 下 `git push origin` 会连推两仓库，代理环境 Gitee 必失败） |
| Release commit 误入文件 | 先确认 GitHub 未收到（`git ls-remote` 对比本地 HEAD），未收到才可 `git rm -r --cached <target>` 后 amend |
| CI 兜底重发 | 见下文「CI 兜底」 |
| 指定级别 | `--bump patch/minor/major`（**major/minor 仅在用户明确要求时使用**） |
| 没有变更 | 提示用户，中止 |
| 撤回某版本后重发下一版 | **先清 CHANGELOG 顶部段 + 三处 tag**，见「删除/回滚已发布版本」 |
| 产物下载失败（仅 CI 兜底路径） | 手动断点续传预下载到 `releases/vX.Y.Z/`，再 `--oss-only`。逐个文件 `curl -sSL --http1.1 -C - --max-time 120 --speed-time 20 --speed-limit 1024 -o "$f" <GitHub 资产 URL>` 循环重试；资产名用 `gh api repos/orczh-hj/cc-box/releases/tags/vX.Y.Z --jq '.assets[] | "\(.name) \(.size)"'` 对照 |

### CI 兜底（本地机器全不可用时）

标准路径是 `--local`。release.yml 已改为**仅手动触发**（`--local` 推 tag 不排队 CI）。兜底步骤：GitHub → Actions → Release → **Run workflow，ref 选已推送的 `vX.Y.Z` tag**（必须选 tag ref，Release job 才建 draft）→ 等 CI 完成 → 本地 `npm run release -- --exact --notes "<同首次>" --skip-ci`（幂等跳过已完成部分，draft 转正、下载产物、传 OSS）。CI 路径的产物下载做 size + sha256 digest 双校验。

### Notes 格式（**用 Markdown 子集**）

设置页按 **Markdown 子集**渲染发布说明：支持 `#` 标题、`-` 列表、`**加粗**`、`` `行内代码` ``，先转义再解析（无注入风险）。超出子集的语法（代码块、链接、表格、图片）不支持，不要写。

正确写法 = `### 分组标题` + 每条一行 `- **关键词**：描述`：

```
### 修复

- **终端报错白屏**：修复 Claude CLI 启动失败或退出时报错信息不显示、终端空白无提示的问题，报错原文现在保留在终端内
- **Mac 复制**：修复终端内选中文字后按 Cmd+C 复制无效的问题

提示：手机/浏览器请刷新页面获取新前端。
```

- 分组标题用 `### 新增` / `### 修复` / `### 调整`（与 CHANGELOG 各段格式一致）
- 每条 `- **关键词**：` 开头，一句话说清影响，大致描述即可
- 提示行（如「手机/浏览器请刷新页面」）放在末尾，不进列表

**尺度红线**：只写**由这一版安装包带来的、用户能在界面上察觉的**产品改动。发布流程、构建链、文档、测试、CI、内部重构——**一律不进 notes**，哪怕工作量大；不写模块名、机制名、根因分析、CLI 版本号。

写每条前问三个问题，都「是」才写：

1. 用户能不能在界面上察觉？不能 → 不写
2. **是不是由装上这一版带来的？** 不是 → 不写。热更新数据（推荐市场清单 `deploy:data`）、手机端页面（`deploy:web`）、relay（`deploy:relay`）、官网——这些变化用户可见，但不经发版就生效：没升级的用户已经有了，写进 notes 会让 TA 误以为是升级带来的；`deploy:*` 还没跑的话，升级了也没有。**一条 note 的隐含承诺是「装上这版就有」**
3. 单独看这一条，用户看得懂吗？看不懂 → 改写，不堆实现细节

第 2 条最容易漏：市场源从 Gitee 切到 OSS 直链是实实在在的插件安装稳定性改进，但它靠 `deploy:data` 推给所有版本，**不进任何一版的 notes**——归宿是市场自己的渠道（市场描述、插件市场页说明）。写 notes 前先按生效途径把改动分两堆：随安装包的进 notes，靠 `deploy:*` 生效的走各自渠道。

反例（0.17.29）：「原因是新版 Claude CLI 会为开启了内置插件特性的账号返回特殊插件条目，导致解析失败……」整段删掉，只留「修复部分账号下 Skills / Agents / Plugins 面板显示为空」。

**累加 note**：用户落后多个版本时，设置页显示从当前版本到最新版之间各版的 notes（**最新在前**），所以**每版 notes 要自成一体**，不写「同上」「见上版」。机制：发布脚本把当版 notes 原文传到 OSS `cc-box/notes/<版本>.json`（`latest.json` 的 `notes` 字段不变，老客户端零影响）；客户端 `fetchAccumulatedNotes` 在 `check()` 发现更新后列出中间版本号、并发拉各文件（**404 跳过**，跳号如 0.17.2→0.17.6 属正常），按版本降序拼接、每段加 `### 版本` 标题。**回溯上限 10 版**（超出只留靠近最新的）；跨 major 不回溯旧 major；中间 minor 的 patch 枚举到 `max(起点, 终点)+20`（客户端不知道该 minor 在哪结束，多出的都是 404）。全部 404 / 网络失败 → 回退 `latest.json` 的 notes，检查更新永不因此失败。机制上线前的旧版本没有 notes 文件，自动跳过。**notes 上传的目标必须写完整 key**（`oss://…/notes/<版本>.json`）：cp 到目录前缀 `notes/` 会保留临时文件原名 `cc-box-notes-<版本>.json`，客户端按版本号取就 404——而 404 被静默跳过、用户端表现为「累加 note 缺这一版」，很难发现（v0.17.32 实测；验收时 `curl …/notes/<版本>.json` 应返回 notes 原文而非 HTML 回退）。

**传参必须用单行 + `\n` 转义**（`--notes '本次更新\n\n新增\n...'`）：多行字符串经 `npm run` 传参只会保留首行，其余行被丢弃——CHANGELOG 与 Release notes 会变成只有标题的空段。若已发生：补全 CHANGELOG 后 `git commit --amend --no-edit`（未推送时），再用正确的单行 notes 重跑即可，`updateChangelog` 会跳过已存在的段。

### 已发布后修正 notes

Release 已上线但 notes 需要改（格式/错别字）：

```bash
# 1) 写 notes（Markdown 子集格式）到文件，改 GitHub Release
gh release edit vX.Y.Z --notes-file notes.txt
# 2) 同步 OSS latest.json（--oss-only 因幂等会跳过，需直接改字段再上传）
curl -s https://cc-box.oss-cn-beijing.aliyuncs.com/cc-box/latest.json -o latest.json
node -e "const fs=require('fs');const j=JSON.parse(fs.readFileSync('latest.json','utf8'));j.notes=fs.readFileSync('notes.txt','utf8').trim();fs.writeFileSync('latest.json',JSON.stringify(j,null,2))"
./ossutil64.exe cp latest.json "oss://cc-box/cc-box/latest.json" -f
```

`--oss-only` 的幂等判据只看 version + 三产物，**不会**发现 notes 变化。

### 删除/回滚已发布版本

需要撤回某个版本时（用户明确要求才做），四处都要清：

```bash
# GitHub Release + tag（--cleanup-tag 同时删远端 tag）
NO_PROXY="github.com,githubusercontent.com" gh release delete vX.Y.Z --repo orczh-hj/cc-box --yes --cleanup-tag
# Gitee tag
git push https://gitee.com/orczh/cc-box.git :refs/tags/vX.Y.Z
# 本地 tag
git tag -d vX.Y.Z
# OSS 产物与 latest.json（ossutil64.exe 在仓库根）
./ossutil64.exe rm "oss://cc-box/cc-box/vX.Y.Z/" -r -f
./ossutil64.exe rm "oss://cc-box/cc-box/latest.json" -f
```

删除 `latest.json` 期间更新通道不可用，应尽快重新发布以恢复。**安全红线**：只删 `cc-box/vX.Y.Z/` 前缀与 `latest.json`，绝不 `rm oss://cc-box/cc-box/` 或 `oss://cc-box/` 整体。

**撤回后立即发下一版：必须先清干净，否则会被锁回被删版本。** `resolveTargetVersion` 的断点锁定判据是「版本文件 == CHANGELOG 顶部版本 且该版本未完整发布」——撤回后版本文件仍是旧版本、CHANGELOG 顶部段还在，会被误判为「在途发布」并**重新打上被删版本的 tag**（实测：删 0.17.3 后 `--bump patch` 又发了 0.17.3）。正确顺序：

1. 删除 CHANGELOG 顶部的该版本段（或改成下一版应有的内容）
2. 删除本地 / GitHub / Gitee 三处 tag（`git tag -d` + 两条 `git push <url> :refs/tags/vX.Y.Z`）
3. 确认 `gh release list` 已无该版本
4. 再执行 `--bump patch`

若已经误锁并推出了 run：先 `gh run cancel`，再按上面 1–3 清理，然后重来。

---

## 2. WebUI（手机/浏览器前端）

relay 二进制**不内嵌 UI**；生产 UI 唯一来源是磁盘目录 `CC_BOX_RELAY_WEB_DIR=/opt/cc-box/web`。因此前端改动免重编、免重启 relay。

```bash
npm run deploy:web            # 构建 → staging → md5 校验 → 原子切换 → 线上 bundle 校验
npm run deploy:web -- --skip-build
npm run deploy:web -- --keep-prev   # 保留上一版目录供回滚
```

- **不要**用 `scp -r dist/*` 直接覆盖：历史 `index-*.js` 会永久堆叠
- 部署后手机/浏览器**强刷**即生效；已配对设备无需重新扫码
- 校验：`curl -s https://orczh.top:8800/ | grep -o 'assets/index-[^"]*'` 与本地 `dist/assets/` 一致

---

## 3. relay 二进制

仅在 `remote/relay/` 或 `remote/web-assets/`（服务逻辑）改动时需要。

```bash
npm run deploy:relay
```

musl 交叉编译（**不构建前端、不依赖 dist**）→ ssh 预检（磁盘 Web 目录必配）→ scp `.new` + md5 → **切换前人工确认**（`--yes` 跳过）→ 重启 → 三查（md5 / 服务端 bundle hash / HTTP 特征）。

- 重启 = 内存态清空；**token v2 存于桌面，已配对手机用本地 token 自动重连，无需重新扫码**（仅「刷新密钥」后才需重新配对）
- 细节与故障处理 → `remote/docs/deploy.md` §3.5

---

## 4. 官网

`website/` 是独立的 Vue 3 + Vite 站点（与主应用零共享、仅浅色主题），部署在 OSS bucket `cc-box` 根路径，对外 `https://ccbox.orczh.top/`。

```bash
npm run dev:site      # 本地预览
npm run build:site    # 构建
npm run deploy:site                 # 部署
npm run deploy:site -- --skip-build
npm run deploy:site -- --clean-assets
```

- 版本号与下载链接**动态 fetch `/cc-box/latest.json`**：桌面发版后官网自动更新，**无需重新部署官网**
- 改入口页 / 域名时同步 sitemap 与 canonical
- **安全红线**：bucket 根下有更新通道 `cc-box/` 与依赖 `deps/`，绝不 `rm -r oss://cc-box/`；清旧 hash 产物只能用 `--clean-assets`
- 实现细节 → `docs/website.md`

---

## 5. Claude Code 参考文档

`website/content/claude-code-docs/` 是参考文档页的数据源。

```bash
npm run sync:cc-docs     # 拉取最新官方文档到本地（需要代理）
```

- **只更新本地，不自动部署**；要让线上生效，再执行 `npm run deploy:site`
- 同步后检查 `git status` 的变更范围，只提交文档数据本身

---

## 6. ccbox-market 插件市场

源码仓库 `C:/ccbox-plugins`（先提交并推 Gitee 镜像），发布到 OSS 不需要代理：

```bash
npm run deploy:market -- --market C:/ccbox-plugins              # 构建 + 上传 + 公网校验
npm run deploy:market -- --market C:/ccbox-plugins --build-only # 只构建
```

- 机制、更新语义、ossutil `cp -r` 踩坑 → docs/release-process.md「ccbox-market 发布」
- 只发市场对线上用户无影响，可随时独立发布；历史 zip 不删
- **切换 `data/plugin-markets.json` 里 ccbox-market 的 source 是单独的一步**，前提是带 `read_marketplace_json` 修复的桌面版已发布（步骤见 release-process 同节）。2026-12-29 已随 v0.17.31 切到 OSS，清单现为 url 源；再改 source 同样先发桌面版

---

## 验收标准

按本次实际发布的对象逐项检查：

| 对象 | 检查方式 | 预期 |
|------|----------|------|
| 桌面：GitHub Release | `gh release view v<x.y.z>` | 存在、非 draft、notes 匹配；产物为 best-effort——缺失不阻断，重跑同一命令补传 |
| 桌面：Notes | `gh release view` | 非字面 `\n`，内容与改动匹配 |
| 桌面：Gitee | `git ls-remote https://gitee.com/orczh/cc-box.git refs/heads/main` | 与 GitHub main 一致 |
| 桌面：OSS | curl `https://cc-box.oss-cn-beijing.aliyuncs.com/cc-box/latest.json` | `version` 正确（无 `v` 前缀）；`v<x.y.z>/` 下三平台安装包 HEAD 200 |
| 桌面：本地 | `git describe --tags` | 与发布版本一致 |
| WebUI | curl relay 首页 bundle hash | 与本地 `dist/assets/` 一致 |
| relay | deploy:relay 自动三查 | 新二进制已上线 |
| 官网 | 打开 `https://ccbox.orczh.top/` | 页面正常、版本号/下载链接正确 |
| 文档 | 打开 `https://ccbox.orczh.top/reference.html` | 新内容已上线 |

注：Gitee Release 自 2026-08 起不再创建（仅同步代码），无需验收。

任一失败 → 桌面流程优先「重跑同一命令」续跑；其他对象各自重跑对应 deploy 命令（均幂等）。
