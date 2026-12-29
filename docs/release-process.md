# 版本发布流程

## 远程组件发布（每次版本发布的附加动作）

一套 UI 三端运行（桌面 Tauri / 宽屏浏览器 / 手机浏览器），除桌面版本外多出两条发布线：**手机/浏览器 UI = 主应用 dist**。**relay 二进制不内嵌 UI**（web-assets 以 `--no-default-features` 构建），生产（orczh.top:8800）由 `CC_BOX_RELAY_WEB_DIR=/opt/cc-box/web` 指向的磁盘目录供给 UI：前端改动 scp dist 即生效，免重编、免重启；relay 与前端部署完全独立。**relay 重启 = 内存态清空，已配对手机凭 token v2 自动重连，无需重新扫码**（重新配对仅在桌面「刷新密钥」后需要）。

### 改动类型 → 发布动作

| 本次改动 | 桌面版本发布 | relay 部署 | 说明 |
|---|---|---|---|
| 仅桌面功能（无前端、无远程改动） | 需要 | 不需要 | 标准流程 |
| 前端（src/ 任意改动） | 需要 | **不需要**（生产已磁盘分离） | `npm run build` + `scp -r dist/* root@orczh.top:/opt/cc-box/web/`（deploy.md §3.5）；未配置磁盘目录的部署才需重编 relay |
| 桌面 Rust（src-tauri/） | 需要 | 不需要 | relay 透传原则，不解析应用层 payload |
| relay / web-assets（remote/） | 不需要 | **必须** | 独立部署 |
| 协议（remote/protocol/） | 需要 | 不需要（改了 relay 层消息才需要） | 桌面 + Web UI dist 同步；relay 只透传应用层 payload |

### 每次版本发布的完整清单

1. **发布前检查**
   - `cd src-tauri && cargo test` + `npm test` 全绿
   - 协议改动：确认四处同步（crate 定义 / protocol.ts / samples / remote/docs/protocol.md，见 docs/development.md 新增功能检查清单）
   - 远程功能改动：remote/docs/manual-test-cases.md U/R 系列关键条目真机走查
2. **桌面版本发布**：`npm run release -- --bump <type> --notes "..."`（见下节全自动流程）
3. **relay 部署**（仅 relay 服务逻辑改动时需要）：`npm run deploy:relay`（一键：musl 交叉编译 → 预检磁盘 Web 目录 → scp `.new` + md5 校验 → 确认后切换重启 → 校验自动执行；不构建前端；手动细节见 remote/docs/deploy.md §3.5）
   - **纯前端改动**：`npm run build` + scp dist 到 `/opt/cc-box/web/`，不重编、不重启
   - **顺序：先桌面版本，后 relay 部署**——新桌面向后兼容旧 UI；反序会出现新 UI 调用旧桌面 rpc 白名单外的命令
4. **发布后验证**
   - relay 三查：md5 比对 / bundle hash / 新功能特征字符串（deploy.md §3.5 第 4 步）
   - 桌面：`~/.cc-box/logs/` 看 `relay connected/registered` 与新配对码
   - 手机：**无需重新扫码**——已配对 token 存于手机 localStorage，桌面重连并重新注册设备后手机自动重连（relay 重启仅丢失内存路由表）→ 打开会话走查
5. **Release notes 用户提示**（本次含远程改动时）
   - 浏览器端刷新页面拿新 bundle（缓存旧 JS 是"升级没反应"的头号原因）；已配对手机自动重连，无需重新扫码

### 协议兼容约束

- `PROTOCOL_VERSION` 目前握手携带但**不强校验**；兼容性靠同源部署保证（手机 UI 与 relay 同 binary 嵌入、桌面协议随桌面版本）
- 新增可选字段/消息属非破坏性（旧端忽略未知消息）；**破坏性变更**必须桌面与 relay 同窗口期更新，并递增 `PROTOCOL_VERSION` 考虑握手校验

## 自动化发布（推荐）

使用 `scripts/release.js` 脚本全自动发布。**2026-12 起标准路径为 `--local` 本地三机构建**，不再依赖 GitHub CI（排队不可控）；2026-10 重构的断点续跑结构保留：

```bash
# 全程开着代理即可一次跑完（脚本按命令分域,不需要中途开关）
npm run release -- --local --bump patch --notes "### Fixed\n- Fix terminal copy issue"

# 或直接运行脚本
node scripts/release.js --local --bump minor --notes "### Features\n- Add sidebar panel\n\n### Fixed\n- Memory leak"
```

### 本地构建拓扑（为什么是这三台机器）

**Linux x64 只能在 x86_64 上原生构建**——开发用 mac 是 Apple Silicon，装 Linux 虚拟机只能出 aarch64 包（现有 linux-x64 用户的更新通道会断），因此 Linux 包固定放 F416-02 的 WSL2（原生 x64、零模拟），mac 只出 mac 包：

| 构建机 | 产物 | 调用方式 |
|---|---|---|
| win 开发机（本机） | `CC-Box_x.y.z_x64-setup.exe` + `.sig` | 本机 `npm run tauri:build` |
| mac 测试机（192.168.5.119） | `..._aarch64.dmg`、`..._aarch64.app.tar.gz` + `.sig` | ssh，仓库 `/Users/wangdatong/Desktop/czh/cc-box` |
| F416-02 的 WSL2（Ubuntu） | `..._amd64.AppImage` + `.sig` | ssh → `wsl -d <发行版>`，仓库 `~/cc-box` |

- **远端统一入口** `scripts/remote-release-build.sh`：校验 HEAD == Release commit（pull 失败 / Gitee 镜像滞后在此拦截，绝不构建错版本）→ `npm install` → 注入签名钥 → `tauri build --config scripts/tauri-updater-config.json`。阻塞式 ssh，输出逐行带 `[mac]`/`[wsl]`/`[win]` 前缀实时回传。
- **签名私钥每机一份**（原只在 GitHub secrets）：约定路径 `~/.cc-box/release/signing.key` + `signing.pwd`。**红线：绝不入仓库**——持有者可给全体用户推任意更新。
- **顺序**：prepare + 推送 → 三机并行构建（收 `releases/vX.Y.Z/`）→ **OSS 先上（更新通道先上线）** → GitHub Release 建正式 + 产物 best-effort 上传（失败仅告警，重跑补传）。
- **每机独立幂等**：该机产物已就位（存在且非空）即跳过；失败的机器修复后重跑同一命令只补缺的机器。
- **产物完整性**：远端产物 scp 后做字节数核对（mac `stat -f%z` / WSL `stat -c%s`），拦半截传输（v0.13.7 半截产物教训）；内容完整性由签名链兜底（updater 校验 sig）。
- **WSL 产物中转**：WSL 文件系统无法直接 scp——先 `cp` 到 `/mnt/c/Users/F416-02/cc-box-out/`（每次收集前清旧文件），再按 Windows 路径 scp。
- **机器可覆盖**：环境变量 `CC_BOX_MAC_SSH` / `CC_BOX_WSL_SSH` / `CC_BOX_WSL_DISTRO` 临时改目标机器/发行版。
- **单机超时上限 60 分钟**；超时 kill 的只是本机 ssh，**远端进程可能仍在跑**——重跑前先确认该机安静（两个并发构建会同抢 cargo 锁）。

### 设计要点（为什么这样）

### 设计要点（为什么这样）

- **网络域路由**：每条网络命令显式声明域——GitHub（推送/Release/产物下载,注入代理,默认 `127.0.0.1:33210`,`CC_BOX_PROXY` 可覆盖）/ Gitee·OSS·阿里云（强制直连,清空代理 env,不受外部污染）/ 局域网 ssh·scp（`lan` 域,清代理含 ALL_PROXY）。**开着代理可一次跑完**,ossutil 永不走代理
- **断点续跑**：每个阶段幂等（版本文件/CHANGELOG 段/Release commit/远端 ref/各机产物/Release 状态/OSS HEAD 逐项检查）,任何一步失败后**重跑同一命令自动跳过已完成部分**——不再需要 `--exact/--skip-ci` 组合记忆
- **断点锁定（防二次 bump）**：`--bump` 重跑时,若检测到在途发布（版本文件与 CHANGELOG 顶部已是某版本、但该版本 tag/Release/OSS 未完整）,自动**锁定该版本续跑**而不是基于已变的 currentVersion 再 bump 一次——0.16.1 中断后重跑 `--bump patch` 曾二次 bump 出孤儿版本 0.16.2,此逻辑为该教训的修复。判定依据 `releaseFullyDone`（tag + 非 draft Release + OSS 三项全过才算完整）;gh 查询失败按未完整处理,锁定续跑只会触发幂等跳过,无破坏性
- **分仓库推送**：origin 配置了双 push URL,一条 `git push origin` 跨两域必挂一半——脚本改为单 URL 显式分推：GitHub（代理,失败阻断）+ Gitee（直连,失败仅告警可后补）。**注意：GitHub Actions 并不会自动同步 Gitee**,Gitee 同步只能靠脚本的手动推送;Gitee 滞后会让 WSL 构建机（remote 走 Gitee）SHA 校验失败——先补推再重跑
- **CI 已退出标准路径**（2026-12）：release.yml 改为仅 `workflow_dispatch` 手动触发,`--local` 推 tag 不再排队 CI;兜底用法见下文「CI 兜底」
- **产物完整性**：远端构建产物 scp 后做字节数核对;CI 兜底路径的 GitHub 下载仍为 size + sha256 digest 双校验（防半截文件,也防 CI re-run 后同 size 不同内容的漂移）
- **GIT_TERMINAL_PROMPT=0**：git 凭据缺失时直接失败,不在 execSync 下挂死等输入

### 参数说明

| 参数 | 必填 | 说明 |
|------|------|------|
| `--local` |  | **本地三机构建（标准路径）**：win 本机 + mac 测试机 + F416-02 WSL 并行构建，不触发/等待 GitHub CI |
| `--bump` | ✓* | 版本更新类型：`major` / `minor` / `patch`（与 `--exact` 二选一） |
| `--exact` | ✓* | 使用当前版本发布，不 bump 版本号（断点续跑时通常不需要——直接重跑原命令） |
| `--notes` | ✓ | Release notes 内容，用 `\n` 表示换行 |
| `--skip-ci` |  | 跳过 CI 监控（仅 CI 兜底路径收尾时使用） |
| `--oss-only` |  | 仅下载指定版本并上传 OSS（如 `--oss-only v0.5.1`；产物已完整时全程免代理） |

### 执行流程

```
--local（标准路径）:
  1. 更新版本号（Cargo.toml, package.json, tauri.conf.json）
  2. 更新 CHANGELOG.md（幂等:已含该版本段则跳过）
  3. Git 提交（幂等:Release commit 已存在则跳过）
  4. 分仓库推送 main + tag（GitHub 阻断 / Gitee 告警）
  5. 三机并行构建 → 收集到 releases/<ver>/（每机独立幂等,scp 后字节数核对）
  6. OSS 上传（幂等:latest.json version + 三产物 HEAD 校验;更新通道先上线）
  7. GitHub Release:建正式版 + 定制 notes + 产物 best-effort 上传（失败仅告警）

CI 兜底（旧链路,需先手动 dispatch workflow,见「CI 兜底」）:
  5. 按 tag 匹配并监控 CI（失败中止）
  6. GitHub Release:draft 转正式 + 定制 notes（幂等）
  7. 下载产物到 releases/<ver>/（size+digest 校验,完整则跳过）
  8. OSS 上传
```

失败时脚本会打印续跑指引——**开/关代理（如需）后重跑同一命令**即可。

#### 重跑操作提示（重要）

- **重跑请用与首次相同的完整命令**（含 `--bump` 与 `--notes`）,不要改成 `--exact`——脚本会自动锁定在途版本,`--notes` 用于补齐未完成阶段的 Release notes
- 重跑输出 `检测到未完成的发布 vX.Y.Z——锁定为续跑目标` 即为锁定生效,属正常行为
- 判断"在途"的三要素：版本文件已 bump + CHANGELOG 顶部段 = 该版本 + 该版本未完整发布（tag 未建 / Release 是 draft 或不存在 / OSS 未更新,任一即算未完成）
- **发布前必须先开代理**（2026-11-29 踩坑）：代理不通时 `gh release view <上次版本>` 查询失败,脚本把**已发布完的上一版**误判为「未完成的发布」——不 bump、不写 CHANGELOG,却把全部改动 `git add -A` 提交成一个与上一版同名的 `Release` commit,再在推 GitHub 时失败退出。症状：首次运行就打印 `检测到未完成的发布 vX.Y.Z`,而该版本其实早已发布。处置：确认该 commit 未推送后 `git reset --soft HEAD~1` 撤销,开代理（`gh release view <上一版>` 能查到）再重跑同一命令
- 上个版本已完整发布时重跑 `--bump`,正常计算新版本（不会误锁）

### Release Notes 格式

```bash
# 多行格式示例（用 \n 表示换行；内容用中文）
--notes "### Bug Fixes\n- 修复问题 A\n- 修复问题 B\n\n### Features\n- 新增功能 X"
```

**写作角度**：中文书写，**从用户使用的角度出发**——写「修好了什么影响你的问题、你能用到什么新能力」，不罗列提交/模块/实现细节（用户不关心 broker revision、attach 语义这类内部概念）。

### 常用示例

```bash
# 新版本发布（标准:本地三机构建）
npm run release -- --local --bump patch --notes "### Fixed\n- 修复复制问题"
npm run release -- --local --bump minor --notes "### Features\n- 新增侧边栏面板"

# CI 兜底收尾（先手动 dispatch workflow,见「CI 兜底」）
npm run release -- --exact --notes "### Fixed\n- Fix issue" --skip-ci

# 仅上传 OSS（补传某个版本）
npm run release -- --oss-only v0.5.1
```

## 构建机一次性准备（--local 前提）

三台机器共同一件事：签名私钥放 `~/.cc-box/release/`（Windows 本机 = `%USERPROFILE%\.cc-box\release\`）——`signing.key`（私钥原文）+ `signing.pwd`（密码,一行）；mac/WSL 侧 `chmod 600`。**从密钥生成时的原件复制，绝不入仓库**（release.js 的提交是 `git add -A`，放仓库内必泄漏）。

1. **win 开发机**：构建链已就绪（日常打包在用），只放签名钥
2. **mac 测试机**：仓库 `/Users/wangdatong/Desktop/czh/cc-box` 与 node（`/opt/homebrew/bin`）已就绪（development.md「测试机」），只需放签名钥；要求 mac 能 `git pull`（现网已可用）
3. **F416-02 装 WSL2**（系统级安装需管理员 + 重启，用户手动执行）：
   ```powershell
   wsl --install -d Ubuntu-24.04    # 完成后重启；记下发行版名(决定 CC_BOX_WSL_DISTRO)
   ```
4. **WSL 内环境**（装好 WSL 后可由开发机经 ssh 代跑）：
   - apt（与旧 CI 同清单 + git）：`sudo apt update && sudo apt install -y build-essential curl file git libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev`
   - node 20（nvm）+ rustup；国内慢则换镜像源；`npm config set registry https://registry.npmmirror.com`（可选，装依赖提速）
   - 仓库：`git clone https://gitee.com/orczh/cc-box.git ~/cc-box`——**remote 用 Gitee 直连**（国内免代理）；镜像滞后由 `remote-release-build.sh` 的 SHA 校验拦截，报错先补推 Gitee 再重跑
   - 签名钥放 WSL 内 `~/.cc-box/release/`（WSL 与 Windows 侧 home 不共享）
5. **发行版名对齐**：release.js 默认 `wsl -d Ubuntu`；装的是 `Ubuntu-24.04` 时发布命令前缀 `CC_BOX_WSL_DISTRO=Ubuntu-24.04`，或改 release.js 顶部默认值
6. **验证**：任一台手动全量跑 `ssh <host> "cd <repo> && bash scripts/remote-release-build.sh <release-commit-sha>"`（约一次完整构建时长），出现 `BUILD_OK` 且 bundle 目录出现产物即就绪（验证产物删掉即可）；日常验证交给首次 `--local` 发布本身

## 仅上传到 OSS

已有 Release 产物，只需上传到 OSS：

```bash
# 产物已完整（releases/<ver>/ 通过 size+digest 校验）时全程免代理；
# 产物不完整时会先从 GitHub 下载（需代理，失败打印断点提示）
npm run release:oss -- v0.5.1

# 或直接运行
node scripts/release.js --oss-only v0.5.1
```

OSS 侧幂等：latest.json version 正确且三主安装包 HEAD 200 时自动跳过重复上传。产物获取顺序：先从 GitHub Release 下载；GitHub 不可用（`--local` 发布后 best-effort 上传没传齐）时**自动回退本机 `releases/<ver>/` 的 7 个产物**——本地发布的补传全程免代理。

## OSS 配置

OSS 配置文件：`scripts/oss-config.json`

```json
{
  "bucketName": "cc-box",
  "region": "oss-cn-beijing",
  "accessKeyId": "YOUR_ACCESS_KEY_ID",
  "accessKeySecret": "YOUR_ACCESS_KEY_SECRET"
}
```

**注意**：此文件已加入 `.gitignore`，不会提交到仓库。首次使用需复制示例文件：

```bash
cp scripts/oss-config.example.json scripts/oss-config.json
# 编辑填入阿里云 AccessKey
```

## Claude CLI 版本存档（deps/claude）正本

用户在 cc-box 内下载/安装指定历史版本 Claude CLI 的数据源。**安全红线：bucket 根下 `deps/` 是依赖通道，绝不整目录删除。**

### 机制

- **下载源 = npm 镜像平台分包（国内直连免代理，默认）**：
  - 元数据 `https://registry.npmmirror.com/@anthropic-ai/claude-code-<platform>/<version>`（含 `dist.shasum` = SHA1 真值、`dist.size`）
  - tarball 302 → `https://cdn.npmmirror.com/packages/%40anthropic-ai/claude-code-<platform>/<version>/claude-code-<platform>-<version>.tgz`（包内仅 `package/claude[.exe]`）
  - 流程：下载 tgz → SHA1 校验 → `tar -xzf` 解包 → 算 SHA256 → 上传裸二进制到 OSS（客户端无需解压）
  - 实测：2.1.316 win32-x64 的 SHA1 `8dcbf9ee…` 与 registry 元数据一致，解开后 `--version` 正常
- **官方源（备用，需代理且节点要过 Cloudflare）**：`https://downloads.claude.ai/claude-code-releases/<version>/manifest.json`；部分节点握手失败表现为 `schannel: failed to receive handshake`
- **版本清单/发布日期**：`registry.npmmirror.com/@anthropic-ai/claude-code` 的 `time` 字段
- **脚本**：`npm run download-deps -- --claude-versions <v1,v2,...> [--platforms ...] [--skip-git]`
  - 无参数 = registry 最新版 × 三主平台
  - 已有裸二进制自动跳过（重跑同命令即断点续传）；单版本失败不中断后续版本
  - `latest.json` 仅在版本 = registry 最新时更新；`versions.json` 按平台合并同版本条目、`latest` 取最大版本号
- **产物**：`deps/claude/<version>/<platform>/claude[.exe]` + `deps/claude/versions.json`（`{latest, updated_at, versions:[{version, release_date, platforms:{<platform>:{url,checksum,size}}}]} `）
- **平台**：默认三主平台（win32-x64 + darwin-arm64 + linux-x64，与 CC-Box 发布面一致，每版 ≈ 0.7GB）；白名单另含 win32-arm64 / darwin-x64 / linux-arm64 / linux-arm64-musl / linux-x64-musl，需要时 `--platforms` 指定
- **客户端**：`installer.rs` 读 versions.json（`list_claude_versions` / `download_claude_version` / `install_claude_version`）；**按 size 校验下载完整性，checksum 字段目前只记录不校验**

### 踩坑记录

- **Windows 盘符 + tar/scp**：`tar -C D:\...` 被 Git Bash 的 GNU tar 当作远程主机（`Cannot connect to D:`）——参数一律用相对路径 + `cwd`
- **execSync 缓冲**：npm 包级元数据（557 个版本）超过默认 1MB，需 `maxBuffer: 64MB`
- **versions.json 覆盖风险**：拉取现有 versions.json 失败时若按空列表合并会**丢掉全部历史版本条目**（曾发生）。现策略：网络失败抛错中止写入，仅 HTTP 404（首次）才允许空
- **中断残留**：Ctrl+C 需连带杀 curl 子进程（已加 SIGINT 处理），否则 `.tmp` 被占用导致 EBUSY

### 已存档版本（2026-12 快照）

18 个版本，`latest = 2.1.358`。2026-11 快照起的 6 个新版为三主平台，更早 12 版不变。

| 版本 | 发布日期 | 平台 | 定位 |
|---|---|---|---|
| 2.1.358 | 2026-12-24 | 3 主 | 当前最新；追新用户目的版本 |
| 2.1.354 | 2026-12-22 | 3 主 | Opus/Sonnet 5.6 模型代际起点；「会话在别处打开」resume 提示等多会话改进 |
| 2.1.352 | 2026-12-05 | 3 主 | **第三方网关兼容大修收尾**（网关拒最新模型自动回退、整包 input、transcript GB 级增长修复）——多协议 provider 用户的推荐升级下限；`/v1/messages/` 子路径起点 |
| 2.1.348 | 2026-12-16 | 3 主 | UserPromptSubmit hook 新增 `attachments` 起点；349 大改（MCP 事件订阅、并发子代理 64）前收尾 |
| 2.1.339 | 2026-12-08 | 3 主 | 二进制全平台 AOT 化起点（Linux/macOS 运行时前提变化；受限栈主机可能启动失败） |
| 2.1.325 | 2026-11-14 | 3 主 | zstd 解码安全修复 + 沙箱逃逸修复 + sandbox 权限流默认值翻转收尾——明确的安全升级理由 |
| 2.1.318 | 2026-11-03 | 3 主 | 2026-11 快照时的最新；2.1.319 起权限/沙箱收紧波与 settings 并发写修复的对照锚点 |
| 2.1.316 | 2026-10-31 | 3 主 | cc-box 内置 changelog 快照的最新稳定锚点 |
| 2.1.295 | 2026-10-08 | 3 主 | statusline 数据面最全早期稳定点；10 月大改前收尾 |
| 2.1.284 | 2026-09-28 | 3 主 | spend_limit 美元值（used_usd/limit_usd）补全 |
| 2.1.260 | 2026-09-03 | 3 主 | workspace.repo、缓存 miss 原因等字段补全 |
| 2.1.251 | 2026-08-28 | 3 主 | **会话状态条核心字段起点**（rate_limits/prompt_cache/spend_limit）——状态条完整体验的推荐升级下限 |
| 2.1.179 | 2026-06-16 | 8 平台 | 曾长期作为 latest |
| 2.1.177 | 2026-06-13 | 8 平台 | |
| 2.1.170 | 2026-06-09 | 8 平台 | |
| 2.1.146 | 2026-05-20 | 8 平台 | 项目「不对新版本特性做开发」的兼容锚点之一 |
| 2.1.143 | 2026-05-15 | 8 平台 | |
| 2.1.138 | 2026-05-09 | 8 平台 | 旧基线 |

> 旧 6 版的 `checksum` 字段为空（条目在 2026-11-05 从 OSS 文件重建，OSS ETag 非 MD5 无法反推 SHA256）；客户端按 size 校验，不影响安装。如需补齐可下载后重算并重写 versions.json。

### 关键版本门槛（开发参考）

- `--settings`（文件路径形态，会话状态条注入的前提）：**v1.0.61**（2025-07-25）起支持——门槛极低，文案写「v1.0.61+」
- statusLine 丰富数据字段（rate_limits / prompt_cache / spend_limit 百分比）：**v2.1.251** 起
- spend_limit 美元值：v2.1.284 起；`workspace.repo` / `last_miss_cause`：v2.1.260 起
- statusLine `used_percentage` / `remaining_percentage` 语义：**v2.1.336** 起按 auto-compact 窗口计（对齐 `/context`），此前是全窗口口径——状态条展示百分比时按版本区分语义
- `/v1/messages/` 子路径请求：**v2.1.352** 起自定义证书/TLS 的付费订阅部分请求改走子路径，**2027-01-05 起**扩大到所有经代理/自定义 CA 的付费订阅，官方要求反代按 `/v1/messages` 前缀匹配；Broker 本地代理已做前缀兼容（docs/provider-management.md「请求转发」）
- 版本清单数据源：npm registry（`time` 字段）；功能节点判定源：`website/content/claude-code-docs/getting-started/changelog.md`（`npm run sync:cc-docs` 更新，需代理）

## ccbox-market 发布（插件市场 → OSS）

ccbox-market 面向用户的形态是 OSS 上的 archive 源清单（为什么不是 Gitee、清单怎么生成 → docs/extensions.md「ccbox-market」）。源码仓库 `C:/ccbox-plugins` 仍推 Gitee 做镜像，但用户不碰它。

```bash
npm run deploy:market -- --market C:/ccbox-plugins              # 构建 + 上传 + 公网校验（无需代理）
npm run deploy:market -- --market C:/ccbox-plugins --build-only # 只构建，产物在 C:/ccbox-plugins/dist/market/
```

- **做什么**：每个插件打成一个 zip（固定时间戳 + 固定压缩级别，同内容同字节），文件名即 sha256，上传到 `oss://cc-box/market/plugins/<name>/<sha256>.zip`（`Cache-Control: immutable`）；最后上传 `market/marketplace.json`（`Cache-Control: no-cache`）并逐个校验公网可达。先包后清单，清单引用的包一定先就位。
- **更新语义**：zip 文件名是内容哈希，历史包永不下线（已安装用户仍可能按旧清单下载）；只覆盖上传、不删除远端对象。插件有 plugin.json 版本的要 bump 版本才算更新（与 git 形态一致），纯技能包按内容自动追踪。
- **改插件名**：Claude Code 保留 `claude-`/`anthropic-` 等前缀给官方插件（名字里任何位置有这两个整词至少是警告），镜像的上游插件撞上时在本仓库改名，并在清单顶层 `renames` 记「旧名 → 新名」（只追加）。已在 CLI 2.1.318 实测：市场更新后 `settings.json::enabledPlugins` 的键自动改写为新名，但新名的缓存要等用户 `/plugin install 新名@ccbox-market` 一次才就位。
- **ossutil 1.x 踩坑**：`cp -r <dir> oss://bucket/<非空前缀>/` 传的是 `<dir>` 的**内容**（不含目录名）——传到 `market/` 会落成 `market/<插件名>/`，目标必须写全到 `market/plugins/`；根前缀 `oss://bucket/` 才保留目录名（deploy-site 的 `assets`）。`cp -r` 的 `--meta` 递归时不落，长缓存头用 `set-meta -r` 补。脚本的公网校验会在传错位置时直接报 404。
- **红线：先发桌面版，再切推荐清单**。`data/plugin-markets.json` 是热更新、全体客户端即时生效的；旧桌面版（≤0.17.30）的 `read_marketplace_json` 读不了 url 源的注册形态，提前切会让它们注册后整列 loadError。顺序：
  1. `deploy:market` 发布 OSS 上的市场（对线上用户无影响，旧清单仍指 Gitee）
  2. 带修复的桌面版正式发布并被用户装上
  3. 把 `data/plugin-markets.json` 里 ccbox-market 的 `source` 改为 `https://ccbox.orczh.top/market/marketplace.json`（描述去掉「Gitee」）→ `npm run deploy:data`
  4. 真机核对：未注册的 ccbox-market 能浏览、安装、显示「包含内容」
- **已知边界**：存量用户已注册的是 gitee git 源，不自动迁移（`marketplace remove` 会连带卸载插件）；他们在要求登录的网络下 `marketplace update` 会失败，已装插件不受影响。

## 产品官网（ccbox.orczh.top）

官网源码在 `website/`（独立 Vite 站点，正本见 [website.md](website.md)），部署在同一 OSS bucket 根路径，与版本发布互不依赖（页面动态 fetch `/cc-box/latest.json`，发版后官网自动更新）。此处只记录 **OSS 侧配置与证书**。

### OSS 控制台配置（一次性，已生效）

| 项 | 值 | 说明 |
|---|---|---|
| 静态页面 → 默认首页 | `index.html` | 根路径 `/` 直接出主页 |
| 静态页面 → 子目录首页 | 不开通 | `cc-box/`、`deps/` 是更新通道不是网站 |
| 默认 404 页 | `index.html`，响应码 **404** | 404 页只影响浏览器外观，状态码语义保留（不影响 updater / 部署校验） |
| 域名管理 → 自定义域名 | `ccbox.orczh.top` | CNAME → bucket endpoint，DigiCert 免费证书（OSS 托管） |

已知怪癖：OSS 默认域名（`cc-box.oss-cn-beijing.aliyuncs.com`）对网页文件强制 `Content-Disposition: attachment`（浏览器直接下载不渲染），**只有自定义域名能正常访问网页**；默认域名仅可作资源直链（安装包下载）。静态托管默认首页只处理 GET——`HEAD /` 返回 403 属正常，`deploy:site` 的根路径校验用 GET。

### 证书自动续签（跨项目，在 ortab 服务器）

官网证书有效期 3 个月（阿里云个人免费证书，无控制台自动续期），由 **ortab_backend 的 `update_ssl.py`** 自动续签（服务器 `website-tasks.service` 每天凌晨 3 点）：

- **触发**：剩余不足 **7 天**（`RENEW_THRESHOLD_DAYS`）
- **流程**：API 申请免费证书 → 自动 DNS 验证 → 部署到 OSS bucket 自定义域名 → **复核过期时间刷新**（API 成功但未刷新算失败）
- **通知**：触发后无论成败邮件通知 `orczh_hj@163.com`（正文含各域名续签前后过期日期）
- **额度**：个人免费证书 20 张/年，本证书 + `files.orczh.top` + ECS `orczh.top` 三目标每年约消耗 12 张（每张 3 个月 × 3 域名 × 4 次）
- 细节与变更记录 → `py_project/ortab_backend` 的 `docs/CHANGES.md`（2026-10-29 条目）

手动补跑（服务器上）：`cd /home/ortab && set -a && source .env && set +a && venv/bin/python update_ssl.py oss`

## 版本号更新位置

三个文件的版本号必须保持一致：

| 文件 | 路径 |
|------|------|
| Cargo.toml | `src-tauri/Cargo.toml` → `version` |
| package.json | `package.json` → `version` |
| tauri.conf.json | `src-tauri/tauri.conf.json` → `version` |

## CI 兜底（本地机器全不可用时）

标准路径是 `--local` 本地构建。release.yml 已改为**仅手动触发**（2026-12）——`--local` 推送的 tag 不会自动排队 CI。仅当三台构建机都不可用时使用：

1. GitHub 仓库 → Actions → Release → **Run workflow，ref 选已推送的 `vX.Y.Z` tag**（dispatch 必须选 tag ref，Release job 才会创建 draft）
2. 等 CI 完成（排队不可控——这正是本地化的原因）
3. 本地收尾：`npm run release -- --exact --notes "<同首次>" --skip-ci`——脚本幂等跳过已完成部分，draft 转正、下载产物、传 OSS

旧「手动发布」分步命令（手工改版本号 / commit / tag）已被脚本阶段覆盖，不再维护。

## 构建产物

三台构建机产出，`--local` 统一收集到 `releases/<ver>/` 后上传（OSS + GitHub）：

| 构建机 | 产物 |
|------|------|
| win 开发机 (x64) | `.exe` (NSIS) + `.exe.sig` |
| mac 测试机 (ARM) | `.dmg` + `.app.tar.gz` + `.app.tar.gz.sig` |
| F416-02 WSL2 (x64) | `.AppImage` + `.AppImage.sig` |

**裸 `npm run tauri:build` 只产出安装包、不生成签名产物**（`tauri.conf.json` 默认 `targets: "nsis"` 且未启用 `createUpdaterArtifacts`，无私钥也不报错）。发布构建统一走 `--config scripts/tauri-updater-config.json`（内容 = `{"bundle":{"createUpdaterArtifacts":true}}`；独立文件是为了绕开 cmd/bash/wsl 三层引号），updater 签名用各机 `~/.cc-box/release/signing.key`；macOS/Linux 的打包目标由 `tauri.macos.conf.json` / `tauri.linux.conf.json` 平台专属配置提供。MSI 已移除。

**Windows 安装包随带新版 ConPTY**：`src-tauri/conpty/` 下的 `conpty.dll`、`OpenConsole.exe` 由 `installer.nsh` 装到 `cc-box.exe` 同目录，卸载时删除；CI 和本地构建都从这个目录取，不需要额外步骤。背景与机制见 [docs/terminal-integration.md](terminal-integration.md)「安装包随带新版 ConPTY」。更新版本时：从 NuGet 取稳定版（不用 preview），替换两个文件，用 `Get-AuthenticodeSignature` 复核微软签名，更新 `src-tauri/conpty/README.md` 里的版本和 SHA256。

## CHANGELOG 格式

`CHANGELOG.md` 用于记录版本变更：

```markdown
## [v0.2.5] - 2026-05-05

### Bug Fixes
- 修复终端复制（Ctrl+C）

### Features
- 新增 Alt+N/Alt+R 快捷键
```

## 重要提醒

1. **每次发布必须编写 release notes**，说明变更内容
2. **release notes 与 CHANGELOG.md 用中文编写**（2026-10 起），**从用户使用角度出发**：写用户可感知的修复与新增能力，不罗列提交、模块名或内部实现概念
3. **GitHub 操作需要代理**（国内环境），OSS 操作无需代理
4. **OSS 配置文件包含敏感信息**，已在 `.gitignore` 中排除
5. **新增 Rust crate 时必须把它的 `target/` 加入 `.gitignore`**——release 脚本 `git add -A` 会把构建产物（.o/.pdb/.dll，数百文件）提交进 Release commit
6. **OSS 安装包路径带 v 前缀**：`/cc-box/v<x.y.z>/`（验收时注意，latest.json 内 url 为准）
7. **updater 签名私钥只在各构建机 `~/.cc-box/release/`**（signing.key + signing.pwd）——绝不入仓库、不进截图/日志；持有者可向全体用户推送任意更新

## 发布故障恢复（脚本中断后续跑）

脚本若在某步失败退出,2026-10 重构后**首选重跑同一命令**（各阶段幂等,自动跳过已完成部分）；以下为仍需人工介入的场景：

1. **Gitee 推送告警**（脚本内直连失败,不阻断发布）——一次性禁校验补推（公开代码无风险,不改全局配置）：

   ```bash
   git -c http.sslVerify=false push https://gitee.com/orczh/cc-box.git main --tags
   ```

   注意：多 URL origin 下手动 `git push origin` 仍会连推两仓库（代理环境 Gitee 必失败）——**始终分 URL 推送**：GitHub 用代理、Gitee 直连。

2. **commit 需要修正**（如误入构建产物）：先确认 GitHub 未收到（`git ls-remote https://github.com/orczh-hj/cc-box.git refs/heads/main` 是否为本地 HEAD），未收到才可安全 amend；产物文件用 `git rm -r --cached <target>` 移出跟踪后 amend。

3. **特殊情况手动步骤**（脚本已覆盖常规断点,以下仅在脚本本身故障时使用）：

   ```bash
   git tag -a v<x.y.z> -m "Release v<x.y.z>" && git push <两远程> v<x.y.z>
   # tag 推送不再自动触发 CI(2026-12):兜底构建去 Actions 手动 dispatch(ref 选该 tag)
   gh run watch <run-id> --exit-status                                        # 监控 CI
   sed -n '/^## \[<ver>\]/,/^## \[/p' CHANGELOG.md | sed '$d' > /tmp/notes.txt
   gh release edit v<x.y.z> --draft=false --notes-file /tmp/notes.txt         # CI 建 draft 后转正式
   npm run release -- --oss-only v<x.y.z>                                     # OSS 上传
   ```

## 回滚流程

```bash
git push origin :refs/tags/v0.2.5
git tag -d v0.2.5
gh release delete v0.2.5 --yes
```