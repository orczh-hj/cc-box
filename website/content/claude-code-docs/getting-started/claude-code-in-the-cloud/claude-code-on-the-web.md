---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://code.claude.com/docs/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://code.claude.com/docs/llms.txt
> Use this file to discover all available pages before exploring further.

# 在云端使用 Claude Code

> 从浏览器、手机、桌面应用或终端在云端运行 Claude Code 会话，使用 `--cloud` 和 `--teleport` 移动会话，以及自动修复 Pull Request。

> [!NOTE]
>
> 云端会话在 Pro、Max、Ultra 和 Team 计划上可用，也适用于拥有[包含 Claude Code 的席位](https://support.claude.com/en/articles/11845131-use-claude-code-with-your-team-or-enterprise-plan)的 Enterprise 用户。如果[自定义角色](https://support.claude.com/en/articles/13930452)管理您的访问权限，您还需要一个包含云端会话权限的角色，才能从浏览器、应用或终端在 Anthropic 的基础设施上启动会话。请让 Owner 在 [**Organization settings > Roles**](https://claude.ai/admin-settings/roles) 中将该权限添加到您的某个角色。

云端会话是在云基础设施上运行的 Claude Code 会话。默认情况下，它在 Anthropic 管理的基础设施上运行，或在路由到您的组织的[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)时在那里运行。

即使关闭笔记本电脑后，会话也会继续运行，您可以从任何设备检查或控制它。它会与您的其他 Claude 和 Claude Code 使用量一起计入您计划的用量限制，云端 VM 不会单独收费。

要让云端会话从 GitHub 克隆代码并推送分支，请使用其中一种 [GitHub 连接方式](#github-authentication-options)连接 GitHub。如果您的仓库位于 GitLab、Bitbucket 或其他托管平台上，请参阅[平台限制](#limitations)了解哪些功能可用。

你可以从以下任何使用入口启动云端会话：

* **浏览器**：[claude.ai/code](https://claude.ai/code)，也称为网络上的 Claude Code
* **移动设备**：[Claude 应用](https://code.claude.com/docs/zh-CN/mobile.md)中的 **Code** 标签页
* **桌面应用**：在[启动会话](https://code.claude.com/docs/zh-CN/desktop.md#run-long-running-tasks-in-the-cloud)时，在环境选择器中选择 **Cloud** 下的某个环境
* **终端**：[`claude --cloud`](#from-terminal-to-cloud)
* **云端定时任务**：[定时运行和触发运行](https://code.claude.com/docs/zh-CN/routines.md)每次都作为云端会话运行

完成设置后，可使用本页在终端和云端之间移动工作、管理和共享会话、为 Pull Request 启用自动修复，以及进行故障排除。

> [!NOTE]
>
> 以下情况在其他页面中介绍：
>
> * **启动您的第一个云端会话**：[云端会话入门](https://code.claude.com/docs/zh-CN/web-quickstart.md)介绍如何连接 GitHub，并引导您在浏览器中完成一个任务
> * **为一项工作使用多个云端会话**：[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)可让 Claude 为您启动并跟踪这些会话
> * **从其他设备控制本地会话**：在终端、IDE 或选择了 **Local** 的桌面应用中的会话在您的机器上运行，[Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 让您可以从手机或浏览器访问这些会话

## 云环境

每个云端会话都在一个[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)中运行，这是一个保存的配置，控制网络访问、环境变量和设置脚本。

* **您的第一个环境**：如果您还没有环境，入门流程可以设置一个具有 [**Limited** 网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#access-levels)的 **Default** 环境。请参阅 [Default 环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#the-default-environment)，了解入门流程在何种情况下会进行此设置
* **会话使用哪个环境**：请参阅 [Default 环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#the-default-environment)，了解当您有多个环境时会话如何选择环境
* **更改会话可以访问的内容或在启动时运行的内容**：请参阅[配置云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)
* **无需任何配置即已安装的内容**：请参阅[已安装的工具](https://code.claude.com/docs/zh-CN/cloud-environments.md#installed-tools)

## GitHub 身份验证选项

云端会话需要访问你的 GitHub 仓库来克隆代码和推送分支。你可以通过两种方式授予访问权限：

| 方法 | 如何连接 | 会话可以访问的存储库 | 最适合 |
| :- | :- | :- | :- |
| **GitHub App** | 在[网络快速入门](https://code.claude.com/docs/zh-CN/web-quickstart.md)期间授权 Claude GitHub App | 任何公开存储库，以及安装了 Claude GitHub App 的私有存储库 | 浏览器入门；想要[自动修复](#auto-fix-pull-requests)的团队 |
| **`/web-setup`** | 在终端中运行 `/web-setup` 以将本地 `gh` CLI 令牌发送到你的 Claude 账户 | 你的 `gh` 令牌可以访问的任何存储库，无论是否安装了 Claude GitHub App | 已经使用 `gh` 的个人开发者 |

以下功能依赖于仓库上已安装 Claude GitHub App：

* **自动修复**：在仓库上安装 Claude GitHub App 也会为其中的 Pull Request 启用[自动修复](#auto-fix-pull-requests)
* **项目**：[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)中的线程需要在其克隆的每个仓库上安装 Claude GitHub App，无论您使用哪种方法连接。请参阅[设置 GitHub 访问权限](https://code.claude.com/docs/zh-CN/claude-projects.md#set-up-github-access)

在 Anthropic 托管的环境中，你的 GitHub 凭证在 Anthropic 的服务器上保持加密状态，永远不会进入会话的虚拟机。来自虚拟机的 GitHub 操作通过 [GitHub 代理](https://code.claude.com/docs/zh-CN/cloud-environments.md#github-proxy)进行，它在服务器端附加凭证。

有关 `/web-setup` 的分步说明（包括 `/web-setup` 存储的内容以及如何删除它），请参阅[从终端连接](https://code.claude.com/docs/zh-CN/web-quickstart.md#connect-from-your-terminal)。

> [!NOTE]
>
> 启用了[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)的组织无法使用 `/web-setup` 或其他云端会话功能。使用[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)（CMEK）的组织也无法启动云端会话。
>
> 如果您的组织已应用 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)，则无法使用 `/web-setup`。应用[统一 HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md#cloud-sessions-and-remote-control-under-the-hipaa-configuration)后，Owner 可以启用云端会话，因此请询问 Owner 是否已应用该配置以及云端会话是否已启用。

### 面向 Team 和 Enterprise 的 Quick setup

Quick setup 是一项组织设置，可减少成员在 GitHub 和环境设置中的步骤。在 Team 和 Enterprise 计划中，该设置默认处于关闭状态。

启用后，成员会看到以下变化：

* **`/web-setup`**：成员可以使用 `/web-setup` 连接 GitHub。该设置关闭时，此命令处于隐藏状态
* **GitHub App 提示**：浏览器入门引导会跳过 Claude GitHub App 安装提示
* **第一个环境**：浏览器入门引导会为成员创建 [**Default** 环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#the-default-environment)，而不是显示环境表单

[Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 可以在 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code) 处通过 **Quick setup** 开关启用该设置。

## 在终端和云之间移动任务

这些工作流需要 [Claude Code CLI](https://code.claude.com/docs/zh-CN/quickstart.md) 登录到同一个 claude.ai 账户。您可以从终端启动新的云端会话，或将云端会话拉入终端以继续本地工作。云端会话即使在您关闭笔记本电脑后也会持续存在，您可以从任何地方（包括 Claude 移动应用）监控它们。

> [!NOTE]
>
> 从 CLI 来看，会话切换是单向的：您可以使用 `--teleport` 将云端会话拉入终端，但无法将现有的终端会话推送到云端。带有任务描述的 `--cloud` 标志会为您当前的仓库创建新的云端会话。带有 `-p` 和会话 ID 或 claude.ai/code URL 时，它会改为[将消息排队到该现有会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#send-follow-ups-from-the-cli)。
>
> 要将 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md#continue-in-another-surface) Code 标签页中的本地会话发送到云端，请在会话菜单中选择 **Continue in cloud**。

### 从终端启动云端会话

使用 `--cloud` 标志从命令行启动云端会话：

```bash theme={null}
claude --cloud "Fix the authentication bug in src/auth/login.ts"
```

这会在 claude.ai 上创建新的云端会话。云 VM 会在您当前分支克隆您当前目录的 GitHub 远程，因此如果您有本地提交，请先推送。有关 Claude Code 上传本地仓库的情况，请参阅 [不通过 GitHub 发送本地仓库](#send-local-repositories-without-github)。如果终端打印 `Branch <name> is not on GitHub`，请参阅 [Branch is not on GitHub](#branch-is-not-on-github)。

`--cloud` 一次只能与单个仓库配合使用。任务在云中运行，而您继续在本地工作。

在 claude.ai 或 Claude 移动应用上打开会话以检查进度或直接交互。

如果 Claude 提出问题且会话处于空闲状态，您仍然可以在返回时回答，直到 [环境过期](#environment-expired)，会话会从您的答案继续。

#### 云任务提示

**在本地规划，在云中执行**：对于复杂任务，启动 Claude 处于规划模式以协作制定方法，然后将工作发送到云：

```bash theme={null}
claude --permission-mode plan
```

在计划模式下，Claude 读取文件、运行命令进行探索，并在开始工作之前提出计划。一旦您满意，将计划保存到仓库、提交并推送，以便云 VM 可以克隆它。

然后启动云端会话以进行自主执行：

```bash theme={null}
claude --cloud "Execute the migration plan in docs/migration-plan.md"
```

**并行运行任务**：每个 `--cloud` 命令创建自己的云端会话，独立运行：

```bash theme={null}
claude --cloud "Fix the flaky test in auth.spec.ts"
claude --cloud "Update the API documentation"
claude --cloud "Refactor the logger to use structured output"
```

当会话完成时，您可以从 claude.ai/code 创建 PR，或 [teleport](#from-cloud-to-terminal) 会话到您的终端以继续工作。

#### 不通过 GitHub 发送本地仓库

当您在开启[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的情况下运行 `claude --cloud` 时，Claude Code 可以将您的本地仓库打包并上传用于云端会话。例如，它会上传没有 git 远程的仓库，或未安装 Claude GitHub App 的 github.com 仓库，即使您已使用 `/web-setup` 连接了 GitHub。

> [!NOTE]
>
> 应用 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)后，Claude Code 会拒绝上传本地仓库。

对于完整克隆，该捆绑包包括您在所有分支上的仓库历史记录，加上对已跟踪文件的未提交更改。

敏感文件中的未提交更改如何处理取决于您的平台：

* **macOS、Linux 和 WSL**：Claude Code 会将名称类似于凭据或密钥的文件的未提交更改排除在上传之外。这涵盖 `.env` 文件、Terraform `*.tfvars` 文件以及密钥文件，例如 `id_rsa` 和 `*.pem`。它还会排除由 git 过滤器（例如 Git LFS）管理的文件的未提交更改。`Left on this machine:` 通知会列出被排除的文件，会话以每个文件的已提交版本启动，如果该文件没有任何已提交版本，则不包含该文件。
* **原生 Windows**：对已跟踪文件的未提交更改会按原样上传，无论文件名称如何。在启动云端会话之前，请先 stash 或还原您不希望出现在云端会话中的编辑。

要在 Claude Code 原本会从远程克隆时也改为上传捆绑包，请设置 `CCR_FORCE_BUNDLE=1`：

```bash theme={null}
CCR_FORCE_BUNDLE=1 claude --cloud "Run the test suite and fix any failures"
```

捆绑的存储库必须满足这些限制：

* 目录必须是具有至少一个提交的 git 存储库
* 捆绑的存储库必须小于 100 MB。较大的存储库会回退到仅捆绑当前分支，然后回退到工作树的单个压缩快照，如果快照仍然太大则失败
* 未跟踪的文件不包括在内；对您希望云端会话看到的文件运行 `git add`
* 在 macOS、Linux 和 WSL 上，当 Claude Code 无法遵循影响哪些属性规则适用于您的文件的 git 设置时，它会拒绝上传，例如在包含的配置文件中设置的 `core.attributesFile`。[拒绝消息](https://code.claude.com/docs/zh-CN/errors.md#the-repository-upload-cant-follow-a-git-setting) 命名该设置和修复
* 从捆绑创建的会话只有在您的 [GitHub 连接](#github-authentication-options) 对该存储库具有推送访问权限时，才能推送回 GitHub 远程

在 macOS、Linux 和 WSL 上，上传还需要 git 2.31 或更高版本以及受支持的检出布局。当检出不满足这些要求时，Claude Code 不会启动会话。它会打印一条包含 `Not uploading this working tree:` 的错误，指明原因并说明需要更改的内容。以下是常见原因：

* **较旧的 git**：已安装的 git 早于 2.31。请更新 git，然后重试。
* **上传不支持的检出布局**：您在子模块内启动、在使用 `git clone --separate-git-dir`、`--shared` 或 `--reference` 创建的克隆中启动、在设置了 `core.worktree` 的检出中启动，或在以 reftable 格式保存 refs 的仓库中启动。请改为从使用普通 `git clone` 创建的克隆的主检出启动。
* **带有稀疏检出的链接 worktree**：`git sparse-checkout` 会将设置写入该 worktree 自己的 `config.worktree` 文件，而上传不接受该文件，因此具有这些设置的 worktree 不会被上传，Claude Code 使用 [`worktree.sparsePaths`](https://code.claude.com/docs/zh-CN/settings-reference#worktree-sparsepaths) 创建的 worktree 也不会被上传。请改为从仓库的主检出启动。
* **保存在工作树内的 git 配置**：您的 git 配置包含位于检出内部的文件，例如指向仓库内部的 `include.path` 条目。请将该文件移到工作树之外或删除该 include，然后重试。

在 macOS、Linux 和 WSL 上，使用 `git clone --filter` 创建的部分克隆会作为其工作树的快照上传，不包含历史记录，前提是该克隆在本地拥有每个已跟踪文件。

对于 `claude --cloud`，如果仓库位于 GitHub 上，您可以避免上传及其要求：推送您的分支，在仓库上安装 Claude GitHub App，然后再次启动会话，使其从 GitHub 克隆。

### 从 CLI 发送后续消息

一旦云端会话运行，无论它在哪里执行，都可以从任何您使用 `claude auth login` 登录的机器上的 `claude` CLI 向它发送后续消息。CLI 使用您的 Anthropic 账户凭据进行身份验证，不发送任何本地会话状态，因此该命令不需要从启动会话的机器运行。

该命令发布一条消息并退出：

```bash theme={null}
claude -p "your message" --cloud <session-id>
```

CLI 将消息排队到会话中并退出，无需等待回复。使用它来引导长时间运行的会话、在当前步骤仍在完成时排队下一步，或从 [CI 脚本](https://code.claude.com/docs/zh-CN/self-hosted-environments-testing.md#run-the-test-loop) 发送后续消息。您也可以在 stdin 上管道消息，而不是将其作为参数传递：`echo "your message" | claude -p --cloud <session-id>`。

对于 `<session-id>`，传递裸 ID，例如 `session_...` 或 `cse_...`，或会话的 `claude.ai/code/<id>` URL，带或不带方案或查询字符串。要复制 ID，请在 claude.ai/code 的侧边栏中将鼠标悬停在该会话上，打开其 **⋯** 菜单，然后选择 **Copy > Session ID**。

> [!NOTE]
>
> `--cloud` 需要 Anthropic 账户。当 Claude Code 为 Amazon Bedrock、Google Cloud 的 Agent Platform 或其他第三方提供商配置时，它不可用。仅通过 `ANTHROPIC_BASE_URL` 配置的 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway) 不算作此检查的第三方提供商，但您仍需要使用 `claude auth login` 登录。您组织的 `allow_remote_sessions` 策略也必须启用。请参阅 [Cloud sessions are disabled by your organization's policy](https://code.claude.com/docs/zh-CN/errors.md#cloud-sessions-are-disabled-by-your-organizations-policy)。

#### 输出

成功时，该命令打印会话 ID 和查看会话的链接：

```
Sent to cloud session.
Session ID: session_01HJKLMNOPQRSTUVWXYZ
View: https://claude.ai/code/session_01HJKLMNOPQRSTUVWXYZ?from=cli&m=0
```

传递 `--output-format json` 以获得机器可读的结果：成功时为 `{ok, session_id, url}`，或发送失败时为 `{ok: false, session_id, error}`，例如当会话缺失或已存档时。配置错误（例如不支持的提供商或禁用的组织策略）打印到 stderr，不带 JSON。`--output-format stream-json` 不支持 `--cloud <session-id>`。

如果发送失败，请参阅[发送到云端会话时的错误](#errors-when-sending-to-a-cloud-session)。

### 在终端中继续云端会话

使用以下任何方法将云端会话拉入您的终端：

* **使用 `--teleport`**：从命令行运行 `claude --teleport` 以获得交互式会话选择器，或 `claude --teleport <session-id>` 以直接恢复特定会话。[`--resume`](https://code.claude.com/docs/zh-CN/sessions#resume-a-session) 从此机器的本地历史记录重新打开对话，不列出云端会话。
* **使用 `/teleport`**：在现有 CLI 会话内，运行 `/teleport` 或 `/tp` 以打开相同的会话选择器，无需重启 Claude Code。
* **从 claude.ai/code**：从会话菜单中选择 **Open in > Terminal (copy command)**，然后将该命令粘贴到您的终端中。
* **从云端会话内部**：键入 `/teleport`，Claude Code 会回复该会话的确切 `claude --teleport <session-id>` 命令，可直接从仓库的检出运行。

当您 teleport 会话时，Claude 会验证您位于正确的仓库中，并将对话加载到您的终端。如需同时获取会话的分支，请查看[要求](#teleport-requirements)并运行 `claude --teleport`。

> [!NOTE]
>
> 如果 Claude Code 已对云端会话进行了[压缩](https://code.claude.com/docs/zh-CN/context-window.md#what-survives-compaction)（在较长的会话中会自动进行），则被其汇总的较早消息不会复制到您的终端。Claude 会从摘要继续。要阅读原始消息，请在 claude.ai 或 Claude 移动应用的云端会话中向上滚动。

终端获得会话的自己的副本：那里的新工作保持本地，不会出现在 claude.ai 上的云端会话或 Claude 移动应用中。要在 teleport 后继续从您的手机引导，请在本地会话中启动 [`/remote-control`](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session)。

#### Teleport 要求

在 teleport 会话之前，请检查以下要求。

| 要求 | 详情 |
| - | - |
| 干净的 git 状态 | 请先提交您的更改，或在 Teleport 提示时隐藏（stash）它们。 |
| 正确的仓库 | 您必须从同一仓库的检出运行 `--teleport`，而不是 fork。如果您从不同仓库的检出运行它，Claude Code 会显示一个错误，指明会话的仓库和您的检出的仓库。如果 Claude Code 无法将您的远程解析为主机名，例如 SSH 主机别名如 `git@work:owner/repo.git`，它会要求您确认，并在远程的所有者和仓库名称与会话的仓库匹配时接受检出。 |
| 分支可用 | 来自云端会话的分支必须已推送到远程。如果 `claude --teleport` 打印 `was not checked out`，请停止 Claude 仍在您的检出中运行的所有命令，然后在您自己的终端中运行它打印的 git 命令。 |
| 相同账户 | 您必须使用云端会话中使用的相同 claude.ai 账户进行身份验证。 |

当 teleport 获取会话的分支时，获取操作永远不会在您的终端中等待输入。如果 git 或 ssh 需要询问密码、密钥口令或确认新的 SSH 主机，获取就会失败，此时只有当您的本地克隆已包含该分支时，检出才能成功。对于两种 SSH 情况，请将您的密钥加载到 `ssh-agent` 中，并先手动运行一次 `git fetch` 以记录该主机。

#### `--teleport` 不可用

Teleport 需要 claude.ai 订阅身份验证。请找到与您相符的情况：

* **您使用 API 密钥或 Console 账户登录**：在您的 shell 中运行 `claude auth login`，然后使用 claude.ai 登录
* **错误指明了您的提供商**：云端会话无法通过第三方提供商使用。请参阅[错误表](#errors-when-sending-to-a-cloud-session)
* **您通过组织登录 claude.ai**：请询问 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 是否已[启用云端会话](https://code.claude.com/docs/zh-CN/errors.md#cloud-sessions-are-disabled-by-your-organizations-policy)

## 处理会话

会话出现在 claude.ai/code 的侧边栏中。从那里你可以审查更改、与队友共享、归档完成的工作或永久删除会话。

### 云端会话中的权限模式

在[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)之外，无论是在创建会话时还是在会话运行期间，您都可以从[模式下拉菜单](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)为云端会话选择[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)。

在以下任一情况下，Claude Code 会以会话原先所处的权限模式恢复该会话：

* 重新打开 Anthropic 托管的[环境已过期](#environment-expired)的会话
* 向自托管运行程序[在空闲时释放](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference.md#runner-cli-flags)的会话发送消息

### 在云端会话中使用您计算机上的文件夹

将您的计算机连接到云端会话，以便 Claude 可以使用仅存在于该计算机上的工具和文件。例如，Claude 可以在您的 Mac 上运行 Xcode 构建，读取结果，然后继续在云端工作。

会话在云端运行，但通过 Claude Desktop 访问您的计算机。请在计算机上保持该应用处于打开状态，否则云端会话将无法访问您的工具和文件。

> [!NOTE]
>
> 如果要在您的计算机上运行会话本身并从其他设备访问该会话，请参阅 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md)。
>
> 您可以在 Pro、Max、Ultra 和 Team 计划中，在您自己于[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)之外启动的会话中连接计算机。具体要求取决于您的计划：
>
> * **Pro、Max 和 Ultra**：macOS 或 Linux 上的 [Claude Desktop](https://code.claude.com/docs/zh-CN/desktop.md) v5.11492.5 或更高版本，或 x64 Windows 上的 v19.28495.0 或更高版本。连接 Windows 计算机的功能正在逐步推出。
> * **Team**：macOS 或 Linux 上的 Claude Desktop v19.28495.0 或更高版本。[Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 还需要在 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code) 中同时打开 **Remote Control** 和 **Remote tool calling** 开关。

#### 设置 Claude Desktop

要允许云端会话连接到您的计算机，请在 Claude Desktop 中打开 **Settings > Code** 或 **Settings > Claude Code**，滚动到 **Remote Control** 组，然后进行以下更改：

* 将 **Use Remote Control from your phone and other devices** 下拉菜单设置为 **Continue and start new sessions** 或 **Only start new sessions**。
* 在 **Cloud sessions on this computer** 下，打开 **Let cloud sessions use this computer** 开关，然后选择 **Allow** 按钮。
* 如果您希望 Claude 在其中工作的文件夹（例如您的 Xcode 项目）不在 **Folders** 列表中，请选择 **Add folder** 按钮。

在 Windows 上，如果 Claude 无法使用您的计算机，请在 **Folders** 下查找说明原因的一行文字。

#### 将会话连接到您的计算机

启动一个新的云端会话并发送请求，例如“在我的 Mac 上运行 Xcode 构建”。如果 Claude 询问您是否信任该会话的仓库，请检查列表并确认。随后 Claude 会请求使用您计算机上的某个文件夹。在选择 **Allow** 按钮之前，请了解连接会带来哪些变化：

* **Claude 使用哪些文件**：Claude 使用该文件夹中的文件，这些文件与会话在云端的仓库副本是分开的。如果该文件夹是会话可以推送到的 GitHub 仓库的克隆，请让 Claude 推送其云端更改，然后将这些更改拉取到该文件夹中。
* **Claude 可以访问什么**：命令从该文件夹开始运行，但 Claude 可以访问该文件夹之外的文件。在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下，Claude 会运行命令并编辑文件而不事先询问。在 macOS 或 Linux 上，Claude 在[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)下也可以运行命令而不询问。
* **如何限制 Claude**：在您计算机上的 `~/.claude/settings.json` 中添加[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)。在 macOS 或 Linux 上，还要为 shell 命令启用[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)。在 Windows 上，命令在没有沙箱的情况下运行。
* **共享和登录**：您无法共享该会话，并且该会话只能在[受信任的设备](https://code.claude.com/docs/zh-CN/remote-control.md#trusted-devices)上打开，因此尚未受信任的浏览器或 Desktop 应用可能会要求您重新登录。断开连接后，这两项限制仍会保留在该会话上。

要在 claude.ai 或 Desktop 中断开计算机连接，请选择会话顶部的计算机标签，然后选择 **Disconnect** 按钮。

### 审查更改

Claude 将其更改推送到分支后，聊天旁面板中的 **Changes** 卡片会显示添加和删除的行数，例如 `+42 -18`。点击 **Changes** 卡片上的行数即可打开 diff 视图。

* 面板隐藏时，要显示面板，请点击会话标题栏中的 **Activity panel** 或 **Show session rail**。
  * 如果这两个按钮都看不到，请打开标题栏的 **⋯** 菜单。选择 **View options** 或 **More > View options**，然后选择 **Show session rail**。
* 您也可以[将 **Changes** 作为窗格打开](https://code.claude.com/docs/zh-CN/desktop.md#arrange-your-workspace)。

在 diff 视图中，您可以对行添加评论，并与其他分支进行比较：

* **评论**：在特定行上留下内联评论，然后随下一条消息将这些评论发送给 Claude
* **比较**：diff 视图默认将会话的更改与其基础分支进行比较。要与仓库中的任何其他分支进行比较，请选择 **Compare against** 并选择一个分支

Claude Code 根据原始 git blob 内容计算这些 diff，因此仓库中配置的 diff 驱动程序和 `textconv` 过滤器不适用。

以下步骤在其他文档中介绍：

* **完整演练（包括 PR 创建）**：请参阅[审查和迭代](https://code.claude.com/docs/zh-CN/web-quickstart.md#review-and-iterate)
* **让 Claude 自动监控 PR 的 CI 失败和审查评论**：请参阅[自动修复 Pull Request](#auto-fix-pull-requests)

#### 排查 diff 视图中缺失的文件

当 diff 视图与基础分支进行比较时，您预期的某个文件可能未出现在 diff 视图的文件列表中：

* **尚未推送更改**：列表包含 Claude 自己所做的编辑，但不包含 Claude 运行的命令（例如格式化工具）所做的更改
* **已推送更改**：列表包含已推送的提交，但不包含上次推送之后所做的更改

要将缺失的更改添加到列表中，请让 Claude 提交并推送。

### 管理上下文

云端会话支持产生文本输出的[内置命令](https://code.claude.com/docs/zh-CN/commands.md)。仅在终端界面中运行的命令，如 `/resume`，不可用。在终端中打开选择器或面板的命令在云端会话中表现不同：

* **`/model`、`/effort`、`/color` 和 `/rename`**：将值作为参数传递，例如 `/model sonnet`，而不是打开终端选择器或滑块。参数形式遵循每个命令的[可用性说明](https://code.claude.com/docs/zh-CN/commands.md#all-commands)。
* **`/fast`**：当快速模式在[你的账户上可用](https://code.claude.com/docs/zh-CN/fast-mode.md#requirements)时，为会话切换[快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md#use-fast-mode-in-cloud-sessions)。需要会话环境中的 Claude Code v2.1.271 或更高版本。
* **`/config`**：在浏览器中访问 claude.ai/code 时，此命令会打开 **Settings > Code**。要更改云端会话的设置，请在环境中设置[环境变量](https://code.claude.com/docs/zh-CN/cloud-environments.md#set-environment-variables)。在[读取仓库 `.claude/settings.json` 的会话](https://code.claude.com/docs/zh-CN/settings#settings-in-cloud-sessions)中，您也可以改为将该键提交到该文件中。

对于[项目线程](https://code.claude.com/docs/zh-CN/claude-projects.md#choose-models-and-let-claude-manage-context)之外的云端会话中的上下文管理：

| 命令 | 在云端会话中工作 | 注释 |
| :- | :- | :- |
| `/compact` | 是 | 总结对话以释放上下文。接受可选的焦点指令，如 `/compact keep the test output` |
| `/context` | 是 | 显示当前在上下文窗口中的内容 |
| `/clear` | 是 | 在同一云端会话中以空上下文开始新的对话 |

在以下模型上，云端会话可能会在压缩之前达到上下文限制：

* Claude Haiku 4.5、Claude Sonnet 4.5、Claude Opus 4.5 及更早的模型
* 启用[扩展上下文](https://code.claude.com/docs/zh-CN/model-config.md#extended-context)的 Sonnet 4.6 和 Opus 4.6

在其他模型上，云端会话会在对话填满[自动压缩窗口](https://code.claude.com/docs/zh-CN/model-config.md#set-the-auto-compact-window)之前自动压缩。要在任何模型上更早地压缩，请在您的[环境变量](https://code.claude.com/docs/zh-CN/cloud-environments.md#set-environment-variables)中使用 [`CLAUDE_CODE_AUTO_COMPACT_WINDOW`](https://code.claude.com/docs/zh-CN/env-vars) 设置一个更小的窗口，例如 `150000`。

#### 使用子代理

Claude 可以使用 Agent 工具生成[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)，将研究或并行工作分流到单独的上下文窗口中，使主对话更轻量。仓库 `.claude/agents/` 目录中定义的子代理会自动加载。对于项目，请查看[哪些线程会加载仓库的子代理](https://code.claude.com/docs/zh-CN/claude-projects.md#what-threads-pick-up-from-your-repositories)。

### 对话中的插件建议

如果对话中出现一张列出一个或多个[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)并带有 **Add** 按钮的卡片，则表示 Claude 正在为您的任务建议插件。Claude 可能会在您未提出请求的情况下给出这些建议。您无需回应，无论如何 Claude 都会继续执行任务。

#### 添加或移除建议的插件

在插件上选择 **Add**，即可为您的 claude.ai 账户启用该插件，会话结束后该插件仍保持启用。要撤销，请从卡片中打开已添加的插件，选择 **Manage** 进入该插件在 claude.ai 上的页面，然后从该页面移除插件。

#### 关闭插件建议

要阻止 Claude 建议插件，请使用[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)拒绝 `SearchPlugins` 和 `SuggestPluginInstall` 工具。

在[读取仓库 `.claude/settings.json` 的会话](https://code.claude.com/docs/zh-CN/settings#settings-in-cloud-sessions)中，请将这些规则提交到该文件，并在 `permissions.deny` 下列出这两个工具名称：

```json theme={null}
{
  "permissions": {
    "deny": ["SearchPlugins", "SuggestPluginInstall"]
  }
}
```

当适用于该会话的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)设置了 [`allowManagedPermissionRulesOnly`](https://code.claude.com/docs/zh-CN/settings-reference#allowmanagedpermissionrulesonly) 时，Claude Code 会忽略仓库 `.claude/settings.json` 中的权限规则，包括这些拒绝规则。在这种情况下，请改为将规则放入这些托管设置中。对于其他配置，例如包含多个仓库的会话或项目中的云端线程，请参阅哪些[设置会作用于云端会话](https://code.claude.com/docs/zh-CN/settings.md#settings-in-cloud-sessions)。

### 取回已排队的消息

如果您在 Claude 工作时发送消息，该消息会排队，直到 Claude 读取它。要取回已排队的消息，请点击消息上的 ✕。文本会返回到消息框，以便您编辑或发送其他内容。

如果 Claude 已经读取了该消息，它会保留在对话中。

### 共享会话

有关如何通过链接共享会话、收件人可以读取哪些内容以及如何停止共享，请参阅[共享云端会话或 Remote Control 会话](https://code.claude.com/docs/zh-CN/share-sessions.md)。

### 归档会话

归档会话可将其从侧边栏的会话列表中移除。要归档会话，请在侧边栏中将鼠标悬停在该会话上，打开其 **⋯** 菜单，然后选择 **Archive**。

#### 查找已归档的会话

要查看已归档的会话，请前往 claude.ai/code 上的[已归档会话列表](https://claude.ai/code/sessions?surface=archived)。要将某个会话放回侧边栏的会话列表，请将鼠标悬停在该会话上，打开其 **⋯** 菜单，然后选择 **Unarchive**。

### 删除会话

删除会话会永久删除会话及其数据。此操作无法撤销。您可以从侧边栏、会话菜单或已归档会话列表中删除会话：

* **从侧边栏**：将鼠标悬停在会话上，打开其 **⋯** 菜单，然后选择 **Delete**
* **从会话菜单**：打开会话，打开会话标题旁的 **⋯** 菜单，然后选择 **Delete**
* **从 Archived**：[找到已归档的会话](#find-an-archived-session)，将鼠标悬停在该会话上，打开其 **⋯** 菜单，然后选择 **Delete**

删除会话前会要求你确认。

## 自动修复拉取请求

Claude 可以监视拉取请求并自动响应 CI 失败和审查评论。

> [!NOTE]
>
> 自动修复需要在你的存储库上安装 Claude GitHub App。如果你还没有，请从 [GitHub App 页面](https://github.com/apps/claude) 安装它。

根据 PR 来自何处以及你使用的设备，有几种方法可以打开自动修复：

* **在云端会话中创建的 PR**：打开 claude.ai/code 处的会话，在 [**Changes** 卡片](#review-changes)中找到该拉取请求。打开拉取请求标题旁边的 **⋯** 菜单并启用 **Auto-fix**
* **从终端**：在 PR 的分支上运行 [`/autofix-pr`](https://code.claude.com/docs/zh-CN/commands#all-commands)。Claude Code 使用 `gh` 检测打开的 PR，生成云端会话，并一步启用自动修复
* **从移动应用**：告诉 Claude 自动修复 PR，例如"watch this PR and fix any CI failures or review comments"
* **任何现有 PR**：将 PR URL 粘贴到会话中并告诉 Claude 自动修复它

要停止监视，请在会话的 [**Changes** 卡片](#review-changes)中，通过拉取请求的 **⋯** 菜单关闭 **Auto-fix**，或告诉 Claude 停止监视该 PR。

在由 PR Steward 处理您的拉取请求的仓库中，**Auto-fix** 开关不可用。对 PR Steward 正在监视的拉取请求发出的自动修复请求会失败。请参阅[自动修复不可用](https://code.claude.com/docs/zh-CN/pr-steward-troubleshooting.md#auto-fix-is-unavailable)。

### Claude 如何响应 PR 活动

当自动修复处于活动状态时，Claude 接收 PR 的 GitHub 事件，包括新的审查评论和 CI 检查失败。对于每个事件，Claude 调查并决定如何进行：

* **明确的修复**：如果 Claude 对修复有信心且不与早期指令冲突，Claude 会进行更改、推送它，并在会话中解释所做的工作
* **模糊的请求**：如果审查者的评论可以以多种方式解释或涉及架构上重要的内容，Claude 会在采取行动前询问你
* **重复或无操作事件**：如果事件是重复的或不需要更改，Claude 会在会话中记录它并继续

GitHub 不会在基础分支推进并创建合并冲突时发出 webhook，因此自动修复无法自行对冲突做出反应。要解决冲突，请打开会话并要求 Claude 进行变基。

Claude 可能会作为解决审查评论线程的一部分在 GitHub 上回复它们。这些回复使用你的 GitHub 账户发布，所以它们出现在你的用户名下，但每个回复都标记为来自 Claude Code，以便审查者知道它是由代理编写的，而不是由你直接编写的。

> [!WARNING]
>
> 如果你的存储库使用注释触发的自动化，例如 Atlantis、Terraform Cloud 或在 `issue_comment` 事件上运行的自定义 GitHub Actions，请注意 Claude 可以代表你回复，这可能会触发这些工作流。在启用自动修复之前审查你的存储库的自动化，并考虑为可能部署基础设施或运行特权操作的 PR 注释的存储库禁用自动修复。

## 使用 `/big-bets` 寻找高价值工作

`/big-bets` 会找出并排序那些最能为您带来收益或节省成本的大型工作，例如开发新功能或修复成本问题。Claude 会在云端会话中研究您的仓库或想法，所用的来源包括您的代码、issue、git 历史记录和网络。您会看到每项工作的价值估算，并选择由 Claude 处理哪些工作。

当您在决定下一步承接哪项大型工作时，可以在工作项目或个人项目中使用 `/big-bets`，例如：

* **某项成本持续增长**：找到能降低您最大几项账单之一的工作
* **您正在流失收入**：找到能收回尚未计费的收入或防止客户流失的工作
* **某个目标似乎遥不可及**：了解 Claude 能构建什么，以及 Claude 所需的时间与人类团队相比如何
* **您有一个想法，无论是否有仓库**：描述该想法，了解它可能的价值以及它与其他工作相比的排名

> [!NOTE]
>
> `/big-bets` 目前在[部分套餐](https://code.claude.com/docs/zh-CN/feature-availability.md#availability-by-subscription-plan)中处于公测阶段。在采用 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md#what-developers-see-in-cloud-sessions)的组织中无法使用该命令。
>
> 如果您在 Team 套餐中看到 `Ask your admin to turn on /big-bets`，请让 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code) 中打开 **Big bets** 开关。

### 运行 `/big-bets`

要让 Claude 找出并排序高价值工作，请在 Claude Code 提示符处或在[新的云端会话](https://claude.ai/code?q=/big-bets)中输入 `/big-bets`。该命令要求您能够使用[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)。

要将搜索聚焦于某个目标或想法，请在命令后添加提示词：

```text theme={null}
/big-bets 削减我们的云服务账单
```

打开的对话框会告知您此次运行是否会上传您的仓库。确认运行后，云端会话会以自动模式启动。大多数运行会在一小时内完成。

为帮助 Claude 找到更多工作，请在云端会话启动后打开它，并附上项目的账单和使用数据。Claude 还可以使用您已设置的[连接器](https://code.claude.com/docs/zh-CN/mcp.md#how-connectors-reach-claude-code)。要让 Claude 使用某个连接器，请在会话中的消息里提及它的名称。

### 从 `/big-bets` 结果中启动工作

`/big-bets` 运行完成后，Claude 会在云端会话中发布结果。要让 Claude 执行某项工作，请在会话中回复该工作的编号。如果您[可以使用 Artifact](https://code.claude.com/docs/zh-CN/artifacts.md#availability)，也可以打开链接的 Artifact，在某项工作上点击 **Start**，然后发送准备好的消息。

## 安全和隔离

默认情况下，云端会话在隔离的、Anthropic 管理的 VM 中运行其 shell 命令和文件编辑。您的组织路由到[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)的会话改为在您自己的基础设施上运行，其中隔离和网络出口是您的部署的责任。

* **网络访问控制**：在 Anthropic 托管的环境中，来自会话 VM 的网络访问默认受限，可以禁用。请参阅[网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)了解访问级别、[默认允许的域](https://code.claude.com/docs/zh-CN/cloud-environments.md#default-allowed-domains)和不通过允许列表的流量。在禁用网络访问的情况下，Claude Code 仍然可以与 Anthropic API 通信，这可能允许数据从 VM 中退出。
* **凭据保护**：在 Anthropic 托管的环境中，git 凭据和签名密钥保持在沙箱外，代理使用作用域凭据代表会话进行身份验证。在自托管环境中，您的部署提供 git 凭据；请参阅[配置 git](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#configure-git)
* **网络密钥**：在 Anthropic 托管的环境中，您[添加到云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#add-network-secrets)的密钥存储在沙箱外，并在匹配的请求离开会话后附加到这些请求。自托管环境没有网络密钥

## 故障排除

对于出现在对话中的运行时 API 错误，如 `API Error: 500`、`529 Overloaded`、`429` 或 `Prompt is too long`，请参阅[错误参考](https://code.claude.com/docs/zh-CN/errors.md)。

### 会话创建失败

如果新会话无法启动，显示 `Session creation failed` 或在配置时停滞，Claude Code 无法为会话分配 VM。

* 检查 [status.claude.com](https://status.claude.com) 以了解云端会话事件
* 一分钟后重试，因为容量是按需配置的
* 通过遵循[连接 GitHub 后没有存储库出现](https://code.claude.com/docs/zh-CN/web-quickstart.md#no-repositories-appear-after-connecting-github)来确认你的 GitHub 连接可以访问存储库

### Your new session couldn't start

您的提示词已返回到您发送它时所用的输入框中。

* **连接中断**：请检查您的网络连接以及您使用的任何 VPN 或代理，然后重新发送您的提示词
* **服务器错误**：请稍等片刻，然后重新发送您的提示词。如果该通知再次出现，请检查 [status.claude.com](https://status.claude.com)

### Can't rewind to this message

当您的会话在 Claude Code 版本早于 v2.1.246 的[自托管运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments)上运行时，对除最新消息之外的任何消息执行 **Rewind to here** 都会因此错误而失败。请让负责运行您组织运行器的人员[升级它们](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#pin-the-version)。

### Unable to get organization UUID

`claude --cloud` 和 `claude --teleport` 需要使用 claude.ai 账户登录。如果您改为使用 API 密钥或 Console 登录进行身份验证，或者存储的账户详情已过期，您会看到以下消息之一：

* `Unable to get organization UUID`
* ``Cloud sessions need a claude.ai sign-in. Run `claude auth login` (or /login in a local session), then try again.``
* ``Cloud sessions aren't available with this Console sign-in. They need a claude.ai sign-in. Run `claude auth login` (or /login in a local session), then try again.``
* 在不带会话 ID 运行 `claude --teleport` 时，会话选择器中显示 `Couldn't load cloud sessions`。在 v2.1.328 之前，该消息为 `Couldn't load Claude Code sessions` 或 `Error loading Claude Code sessions`

在 shell 中运行 [`claude auth login`](https://code.claude.com/docs/zh-CN/cli-reference#cli-commands) 以使用您的 claude.ai 账户登录，然后重试该命令。在正在运行的会话中，`/login` 的作用相同。如果错误中提到的是您的提供商，请参阅[错误表](#errors-when-sending-to-a-cloud-session)：云端会话无法通过第三方提供商使用。

### Branch is not on GitHub

当 `claude --cloud` 打印以 `Branch <name> is not on GitHub` 开头的一行时，云端会话仍会启动，但不是从您的分支启动。该行会指出会话改为从何处启动：您分支历史中一个已推送的提交，或仓库的默认分支。仅存在于您本机上的提交以及未提交的更改不会出现在会话中。

例如，当您从未推送该分支，或者 GitHub 在其 Pull Request 合并后删除了该分支时，您会看到这一行。如果该行指出的起点包含您的任务所需的内容，请直接使用该会话。否则，请推送该分支并启动一个新会话，使其克隆您的分支。

### Your organization doesn't allow this upload

当您的组织开启了 [**Allow self-hosted environments** 设置](https://code.claude.com/docs/zh-CN/self-hosted-environments#availability-and-limitations)时，需要上传您仓库的 [`/big-bets`](#big-bets) 运行会停止并显示 `Your organization doesn’t allow this upload`。要避免上传，请将该仓库推送到 github.com，并在其上安装 [Claude GitHub App](#github-authentication-options)。

### Remote Control 会话已过期或访问被拒绝

`--teleport` 通过与云端会话使用的相同 Remote Control 会话基础设施连接，所以身份验证和会话过期错误会显示 Remote Control 措辞。你可能会看到 `Remote Control session expired` 或 `Access denied`。连接令牌是短期的，并限定于你的账户。

* 在本地运行 `/login` 以刷新你的凭证，然后重新连接
* 确认你已登录到拥有会话的相同账户
* 如果你看到 `Remote Control may not be available for this organization`，说明 Owner 尚未为你的组织启用云端会话

### 云端会话中出现 `Sign in again to load this session`

在您[将计算机连接到](#connect-a-session-to-your-computer)云端会话后，即使 **Require trusted devices** 设置已关闭，该云端会话也可能会要求您重新登录。

要停止这些登录提示，请将您的工作转移到新的云端会话：

1. 如果该会话[可以推送到仓库](#limitations)，请登录并让 Claude 提交并推送您的工作。
2. [从已推送的分支](https://code.claude.com/docs/zh-CN/web-quickstart.md#start-a-task)启动一个新的云端会话，且不要连接您的计算机。

### 向云端会话发送消息时的错误

这些错误来自使用 [`--cloud <session-id>`](#send-follow-ups-from-the-cli) 运行 `claude`，无论是否带有 `-p`。CLI 会在错误前加上 `Error: ` 前缀。发送失败时会包装为 `failed to send message to cloud session <id>: <reason>`。

| 消息 | 含义 |
| - | - |
| `Cloud sessions aren't available with <provider>.` | Claude Code 配置为使用第三方提供商。消息会使用您的配置中的标签显示提供商名称，例如 `Amazon Bedrock` 或 `Google Vertex AI`。请移除该提供商的配置（例如取消设置 `CLAUDE_CODE_USE_BEDROCK`），并使用 Anthropic 账户登录（`claude auth login`）。 |
| `Cloud sessions are disabled by your organization's policy. Contact your organization admin to enable them.` | 您组织的 `allow_remote_sessions` 策略已关闭；请参阅 [Cloud sessions are disabled by your organization's policy](https://code.claude.com/docs/zh-CN/errors.md#cloud-sessions-are-disabled-by-your-organizations-policy)。如果消息中提到的是此会话正在使用的某个凭据，请参阅 [Cloud sessions use your claude.ai login](https://code.claude.com/docs/zh-CN/errors.md#cloud-sessions-use-your-claude-ai-login)。 |
| `Couldn't verify your organization's policy for cloud sessions. Check your network connection and try again.` | Claude Code 尚未完成加载您组织的策略，因此拒绝发送，而不是假定云端会话已被允许。请检查网络连接并重试。 |
| `Cloud sessions aren't available:` 后跟原因 | 加载您组织的策略失败，消息的其余部分说明了失败方式。请根据其中指出的原因采取相应措施；请参阅[Couldn't verify your organization's policy for cloud sessions](https://code.claude.com/docs/zh-CN/errors.md#couldnt-verify-your-organizations-policy-for-cloud-sessions)。 |
| `Attaching to an existing cloud session is not enabled for your account.` | 您在运行 `--cloud <session-id>` 时未带 `-p`。请使用 `claude -p "your message" --cloud <session-id>` 发送消息。 |
| `Session not found: <id>` | 该 ID 或 URL 与您可以访问的任何会话都不匹配。请对照该会话的 claude.ai/code URL 进行检查。 |
| `cloud session <id> is archived and cannot accept new messages` | 该会话已归档。请改为启动一个新会话。 |
| `--fork-session can't fork a cloud session, so nothing was opened or sent.` | 要向现有的云端会话发送消息，请运行 `claude -p "your message" --cloud <session-id>`，且不带 `--fork-session`。 |

### 环境已过期

在 Anthropic 托管的环境中，会话的 VM 会在一段时间不活动后[暂停](https://code.claude.com/docs/zh-CN/cloud-environments.md#time-limits)，之后可能会被回收。会话在等待您批准 [MCP 连接器](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)工具调用或登录 MCP 服务器时计为不活动状态。会话可能会在该等待期间过期。

如果 VM 已被回收，请从 [claude.ai/code](https://claude.ai/code) 重新打开该会话以预配新的 VM：

* **会恢复**：您的对话历史，以及对仍在连接器上运行的 [MCP 任务](https://code.claude.com/docs/zh-CN/mcp.md#mcp-task-results-in-the-cloud)的跟踪
* **不会恢复**：仍在运行或待处理的其他后台工作，以及仅存在于被回收 VM 上的文件，包括：
  * **Shell 命令**：Claude Code 会告知 Claude 哪些命令已停止。请让 Claude 重新运行您仍需要的命令。
  * **子代理**：Claude Code 会告知 Claude 哪些子代理已停止，以及其中哪些可以[恢复](https://code.claude.com/docs/zh-CN/sub-agents.md#resume-subagents)而无需从头开始。请让 Claude 继续它们的工作。
  * **会话范围的定时任务**：请让 Claude 重新[安排这些任务](https://code.claude.com/docs/zh-CN/scheduled-tasks.md)，或重新运行您之前的 `/loop` 命令。
  * **未推送的提交和文件编辑**：在离开一个[可以推送到仓库](#limitations)的会话之前，请让 Claude 提交并推送您想保留的工作。

## 限制

在依赖云端会话进行工作流之前，请考虑这些约束：

* **速率限制**：云端会话与您账户内所有其他 Claude 和 Claude Code 使用共享速率限制。并行运行多个任务会按比例消耗更多速率限制。
* **时间限制**：Claude 运行的命令和 SessionStart hooks 有你可以更改的默认超时，设置脚本仅在大约五分钟内完成时才被缓存。请参阅[时间限制](https://code.claude.com/docs/zh-CN/cloud-environments.md#time-limits)
* **平台限制**：在 Anthropic 托管环境中克隆仓库以及创建 Pull Request 需要 GitHub。Team 和 Enterprise 计划支持自托管的 [GitHub Enterprise Server](https://code.claude.com/docs/zh-CN/github-enterprise-server.md) 实例。您可以通过设置 `CCR_FORCE_BUNDLE=1` 将 GitLab、Bitbucket 或其他非 GitHub 仓库作为[本地捆绑](#send-local-repositories-without-github)发送到云端会话，但会话无法将结果推送回该远程
  * **自托管环境**：对于托管在其他 git 平台上的仓库，请参阅[使用 `--environment` 启动会话的要求](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy#start-a-session-on-a-repository-outside-github)。

## 相关资源

* [云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)：为云端会话配置网络访问、环境变量和设置脚本
* [Projects](https://code.claude.com/docs/zh-CN/claude-projects.md)：一个对话，Claude 在其中协调您的仓库上的并行云端会话并报告结果
* [Ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md)：在云沙箱中运行深度多代理代码审查
* [云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)：按计划、通过 API 调用或响应 GitHub 事件自动化工作
* [Hooks 配置](https://code.claude.com/docs/zh-CN/hooks.md)：在会话生命周期事件处运行脚本
* [所有设置](https://code.claude.com/docs/zh-CN/settings-reference.md)：所有配置选项
* [安全](https://code.claude.com/docs/zh-CN/security.md)：隔离保证和数据处理
* [数据使用](https://code.claude.com/docs/zh-CN/data-usage.md)：Anthropic 从云端会话保留的内容
* [Claude Tag](https://claude.com/docs/claude-tag/overview)：在 Slack 中由组织管理的 @Claude，运行在相同的云基础设施上
