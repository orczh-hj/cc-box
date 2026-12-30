# 发布：OSS、CLI 存档、插件市场、官网

> **桌面发布流程（`--local` 三机构建、构建机准备、CI 兜底、notes 尺度、累加 note、故障恢复、回滚）的正本已迁入 [cc-box-release skill](../.claude/skills/cc-box-release/SKILL.md)**，本文件不再重复。这里只放 skill 没有的领域：OSS 配置、Claude CLI 版本存档、ccbox-market、官网。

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


## Windows 安装包随带新版 ConPTY

**Windows 安装包随带新版 ConPTY**：`src-tauri/conpty/` 下的 `conpty.dll`、`OpenConsole.exe` 由 `installer.nsh` 装到 `cc-box.exe` 同目录，卸载时删除；CI 和本地构建都从这个目录取，不需要额外步骤。背景与机制见 [docs/terminal-integration.md](terminal-integration.md)「安装包随带新版 ConPTY」。更新版本时：从 NuGet 取稳定版（不用 preview），替换两个文件，用 `Get-AuthenticodeSignature` 复核微软签名，更新 `src-tauri/conpty/README.md` 里的版本和 SHA256。
