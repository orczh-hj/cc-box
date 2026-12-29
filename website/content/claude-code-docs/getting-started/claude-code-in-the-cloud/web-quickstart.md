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

# 在云中开始使用 Claude Code

> 从浏览器或手机在云中运行 Claude Code。连接 GitHub 仓库、提交任务，并在无需本地设置的情况下审查 PR。

> [!NOTE]
>
> 云端会话可在 Pro、Max、Ultra 和 Team 套餐上使用，也适用于拥有[包含 Claude Code 的席位](https://support.claude.com/en/articles/11845131-use-claude-code-with-your-team-or-enterprise-plan)的 Enterprise 用户。

云端会话在云基础设施上运行 Claude Code，默认由 Anthropic 管理。此快速入门从浏览器中的 [claude.ai/code](https://claude.ai/code) 启动一个会话。您也可以从 Claude 移动应用、Desktop 应用或终端使用 `claude --cloud` 启动一个会话。

Claude 将您选择的 [GitHub 仓库](#connect-github)克隆到隔离的虚拟机中，进行更改，并为您推送一个分支以供审查。会话在设备间持久化，因此您在笔记本电脑上开始的任务稍后可以从手机上审查。每个会话都会与您的其他 Claude 和 Claude Code 用量一起计入您套餐的用量限制，云端虚拟机不会单独收费。

云会话适用于：

* **并行任务**：同时运行多个独立任务，每个任务在自己的会话和分支中，无需管理多个 worktrees
* **您本地没有的仓库**：Claude 在每个会话中新鲜克隆仓库，因此您无需检出它
* **不需要频繁指导的任务**：提交一个定义明确的任务，做其他事情，当 Claude 完成时审查结果
* **代码问题和探索**：理解代码库或追踪功能如何实现，无需本地检出

对于需要您的本地配置、工具或环境的工作，在本地运行 Claude Code 或使用 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 更合适。

## 会话如何运行

下面的步骤描述了 Anthropic 托管的会话。在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中，克隆及其之后的所有操作都在您组织自己的运行器上运行，其中网络边界、设置和推送行为由操作员配置。当您提交任务时：

1. **克隆和准备**：您的仓库被克隆到 Anthropic 管理的 VM，如果配置了，您的[设置脚本](https://code.claude.com/docs/zh-CN/cloud-environments.md#setup-scripts)会运行。
2. **配置网络**：互联网访问根据您的环境的[访问级别](https://code.claude.com/docs/zh-CN/cloud-environments.md#access-levels)设置。
3. **工作**：Claude 分析代码、进行更改、运行测试并检查其工作。您可以全程观看和指导，或者离开，当完成时返回。
4. **推送分支**：当 Claude 到达停止点时，它将其分支推送到 GitHub。您审查差异、留下内联注释、创建 PR 或发送另一条消息以继续。

PR 创建和进一步编辑都在同一对话中进行。

## 比较运行 Claude Code 的方式

Claude Code 在任何地方的行为都相同。改变的是会话运行的位置以及您的本地配置是否可用：

| | 云端会话 | 本地会话 | 使用 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 的本地会话 |
| :- | :- | :- | :- |
| **代码运行在** | 云端 VM，默认由 Anthropic 管理 | 您的机器 | 您的机器 |
| **您从以下位置启动它** | claude.ai/code、Claude 移动应用、选择了 **Cloud** 的 Desktop 应用，或 `claude --cloud` | 您的终端、您的 IDE，或选择了 **Local** 的 Desktop 应用 | 您的终端、VS Code 扩展、Desktop 应用，或[您的手机或浏览器](https://code.claude.com/docs/zh-CN/remote-control.md#start-a-new-session-from-your-phone-or-browser) |
| **您从以下位置聊天** | claude.ai、移动应用，或 Desktop 应用 | 您启动它的位置 | claude.ai 或移动应用，以及您启动它的位置 |
| **使用您的本地配置** | 否，仅限仓库 | 是 | 是 |
| **需要 GitHub** | 对于 GitHub 仓库为是，除非 `--cloud` [捆绑您的本地仓库](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#send-local-repositories-without-github) | 否 | 否 |
| **断开连接时继续运行** | 是 | 否 | 当会话在您的机器上保持打开时 |
| **[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)** | 接受编辑、Plan、自动 | 终端中的所有模式；请参阅 [切换权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes) 了解 IDE 和 Desktop 应用 | 从 claude.ai 和移动应用中的手动、接受编辑、Plan 或自动 |
| **网络访问** | 每个环境可配置 | 您的机器网络 | 您的机器网络 |

请参阅[终端快速入门](https://code.claude.com/docs/zh-CN/quickstart.md)、[Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)或 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 文档来设置本地会话。

## 连接 GitHub

连接 GitHub 是一次性步骤。如果您已经使用 GitHub CLI，可以[从终端执行此操作](#connect-from-your-terminal)，而不是使用浏览器。

> [!NOTE]
>
> 在 Team 和 Enterprise 套餐上，只有在您的 Claude 组织的 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在[**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors)处打开 GitHub 连接器后，才能在浏览器中连接 github.com。在此之前，您可能会看到"GitHub access is required for Claude Code cloud sessions"而不是登录按钮。连接器打开后，重新加载 [claude.ai/code](https://claude.ai/code)。

当您在浏览器中连接 GitHub 时，如果您拥有的 GitHub 账户安装了 [Claude GitHub App](https://github.com/apps/claude)，Claude 还可以将这些账户关联到您的 Claude 组织。在 Team 和 Enterprise 计划上，您的 Claude 组织的 Owner 可以[查看已关联的账户](https://code.claude.com/docs/zh-CN/admin-setup.md#connected-github-accounts)，包括您的个人 GitHub 账户。

按照以下步骤在浏览器中连接 GitHub：

**1. 访问 claude.ai/code**

转到 [claude.ai/code](https://claude.ai/code)并使用您的 claude.ai 账户登录。

**2. 使用 GitHub 登录**

当 claude.ai/code 要求您连接 GitHub 时，请继续前往 GitHub 并批准授权请求。

**3. 安装 Claude GitHub App**

会话可以克隆任何公共仓库。要在私有仓库中工作，请在拥有这些仓库的每个 GitHub 账户或组织上[安装 Claude GitHub App](https://github.com/apps/claude/installations/new)。GitHub 组织所有者可能需要批准安装。

如果 claude.ai/code 要求您安装该应用，而您想稍后再做，请单击 **Skip** 按钮。

**4. 设置您的 Default 环境**

[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)是保存的配置，控制会话期间 Claude 拥有的网络访问权限以及会话启动时运行的内容。连接 GitHub 后发生的情况取决于您的套餐：

* **Pro、Max 和 Ultra**：您会自动获得一个名为**Default**的环境。
* **Team 和 Enterprise**：在某些组织中，claude.ai/code 会为您创建**Default**。如果您看到的是**Create your first cloud environment**表单，请保持预填充的名称和网络访问不变，然后单击**Create & finish**按钮以创建**Default**环境。

**Default** 使用[**Limited** 网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#access-levels)：会话可以访问[常见包注册表](https://code.claude.com/docs/zh-CN/cloud-environments.md#default-allowed-domains)和其他允许列表中的域。有关无需任何配置即可使用的内容，请参阅[已安装的工具](https://code.claude.com/docs/zh-CN/cloud-environments.md#installed-tools)。

对于第一个项目，**Default** 环境可以按原样使用。要更改其网络访问、添加环境变量或在会话启动前运行[设置脚本](https://code.claude.com/docs/zh-CN/cloud-environments.md#setup-scripts)，请[编辑它或创建其他环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#configure-your-environment)。

### 从终端连接

如果您已经使用 GitHub CLI (`gh`)，可以从终端为云端会话连接 GitHub。这需要[Claude Code CLI](https://code.claude.com/docs/zh-CN/quickstart.md)。在 Team 和 Enterprise 套餐上，只有在 Owner 打开[Quick setup](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#quick-setup-for-team-and-enterprise)后，`/web-setup` 才可用。

当您确认 `/web-setup` 提示时，Claude Code 会将您的 `gh` 令牌发送给 Anthropic。Anthropic 在您的 claude.ai 账户下加密存储它，您的云端会话使用它进行 GitHub 访问，直到它过期或您[删除它](#remove-the-web-setup-token)。您自己启动的云端会话随后可以访问该令牌可以访问的任何仓库，无需 Claude GitHub App。

如果您已经在浏览器中连接了 GitHub，`/web-setup` 会警告您继续将替换您的云会话的该连接。

> [!NOTE]
>
> 启用了[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)的组织无法使用 `/web-setup` 或其他云端会话功能。使用[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)（CMEK）的组织也无法启动云端会话。
>
> 如果您的组织应用了 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)，则无法使用 `/web-setup`。应用[统一 HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md#cloud-sessions-and-remote-control-under-the-hipaa-configuration)后，Owner 可以打开云端会话，因此请询问 Owner 是否已应用该配置以及云端会话是否已打开。

如果未安装 GitHub CLI 或未进行身份验证，Claude Code 会打开浏览器入门流程。

**1. 使用 GitHub CLI 进行身份验证**

在您的 shell 中，如果您还没有进行身份验证，请对 GitHub CLI 进行身份验证：

```bash theme={null}
gh auth login
```

**2. 登录到 Claude**

在 Claude Code CLI 中，运行 `/login` 以使用您的 claude.ai 账户登录。如果您已经使用 claude.ai 账户登录，请跳过此步骤。使用 API 密钥进行身份验证不计数。要检查，请运行 `/status` 并确认**Login method**行显示 claude.ai 账户。

**3. 运行 /web-setup**

在 Claude Code CLI 中，运行：

```text theme={null}
/web-setup
```

确认提示以将您的 `gh` 令牌发送到您的 Claude 账户。成功后，Claude Code 打印 `Connected as <your-github-username>` 并在您的浏览器中打开 [claude.ai/code](https://claude.ai/code)。如果您保存的 `gh` 令牌每隔几小时续期一次，Claude Code v2.1.349 或更高版本会跳过该提示，改为打开一个页面供您连接 GitHub。

如果您还没有云环境，`/web-setup` 会在发送令牌后尝试创建 [**Default** 环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#the-default-environment)。新环境具有 **Limited** 网络访问且没有设置脚本。打开[环境选择器](https://code.claude.com/docs/zh-CN/cloud-environments.md#configure-your-environment)可以查看、编辑该环境或添加环境变量。`/web-setup` 完成后，您可以使用 [`--cloud`](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#from-terminal-to-cloud) 从终端启动云端会话，或使用 [`/schedule`](https://code.claude.com/docs/zh-CN/routines) 设置定期任务。

#### 删除 `/web-setup` 令牌

要从您的 Claude 账户中删除令牌，请在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 处断开 GitHub 连接。断开连接会删除您的云会话使用的 GitHub 凭据，无论它们来自浏览器还是 `/web-setup`，因此云会话会失去 GitHub 访问权限，直到您再次连接。您的本地 `gh` 保持登录状态，令牌在 GitHub 上保持有效。

要使令牌本身失效，请在 GitHub 上撤销它。如果您通过浏览器登录到 `gh`，令牌属于 GitHub 上[**Settings > Applications > Authorized OAuth Apps**](https://github.com/settings/applications)下的**GitHub CLI**条目，撤销该条目也会在您的机器上将 GitHub CLI 注销。云会话随后会失去 GitHub 访问权限，直到您再次运行 `gh auth login` 和 `/web-setup`。

## 开始任务

连接了 GitHub 和创建了环境后，您已准备好提交任务。

**1. 选择仓库和分支**

从 [claude.ai/code](https://claude.ai/code) 或 Claude 移动应用中的 Code 选项卡，单击输入框下方的仓库选择器，并为 Claude 选择要在其中工作的仓库。如果 claude.ai/code 中的输入框位于窗口中间，请打开其下方的第一个控件（文件夹菜单），然后打开 **Repositories** 子菜单。您可以添加多个仓库以在一个会话中跨它们工作。

在 claude.ai/code 中，若要从功能分支而不是默认分支启动 Claude，请在仓库选择器后面的控件中更改分支。若要在 claude.ai/code 中不使用仓库启动，请在仓库选择器中选择 **No repository** 或 **Start from scratch** 选项。

**2. 选择权限模式**

[权限模式控件](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)显示会话将在其中运行的权限模式。在 claude.ai/code 中，请在输入框的 **+** 菜单中选择 **Permission mode** 选项，然后选择一种权限模式：

* **Auto**：分类器审查 Claude 的操作，而不是询问您。除非您的组织关闭了[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)，否则会显示此选项。在 claude.ai/code 上，如果它显示为灰色，请选择支持自动模式的模型
* **Accept edits**：Claude 可以运行大多数 shell 命令并进行大多数文件编辑，而无需询问您
* **Plan**：Claude 提出方法并等待您批准后再编辑文件

云会话不提供 Manual 或 Bypass 权限。请参阅[权限模式的完整列表](https://code.claude.com/docs/zh-CN/permission-modes.md#available-modes)了解每种权限允许的操作。

**3. 描述任务并提交**

输入您想要的内容的描述并按 Enter。要具体：

* 指明文件或函数："Add a README with setup instructions" 或 "Fix the failing auth test in `tests/test_auth.py`" 比 "fix tests" 更好
* 如果您有错误输出，请粘贴它
* 描述预期行为，而不仅仅是症状

Claude 克隆仓库，如果配置了则运行您的设置脚本，并开始工作。每个任务都有自己的会话和自己的分支，因此您无需等待一个完成就可以开始另一个。

## 预填充会话

您可以通过向 [claude.ai/code](https://claude.ai/code) URL 添加查询参数来预填充新会话的提示、仓库和环境。使用此功能来构建集成，例如问题跟踪器中的按钮，该按钮使用问题描述作为提示打开 Claude Code。

| 参数 | 描述 |
| :- | :- |
| `prompt` | 要在输入框中预填充的提示文本。也接受别名 `q`。 |
| `prompt_url` | 要从中获取提示文本的 URL，用于太长而无法嵌入查询字符串的提示。URL 必须允许跨源请求。当也设置了 `prompt` 时被忽略。 |
| `repositories` | 要预选的 `owner/repo` 段的逗号分隔列表。也接受别名 `repo`。 |
| `environment` | [环境](#connect-github)的名称或 ID 以预选。 |

对每个值进行 URL 编码。下面的示例打开表单，其中已选择提示和仓库：

```text theme={null}
https://claude.ai/code?prompt=Fix%20the%20login%20bug&repositories=acme/webapp
```

## 审查和迭代

当 Claude 完成时，审查更改，在特定行上留下反馈，并继续直到差异看起来正确。

**1. 打开差异视图**

Claude 将其更改推送到分支后，聊天旁边面板中的 **Changes** 卡片会显示整个会话中添加和删除的行，例如 `+42 -18`。点击这些计数以打开差异视图。

* 若面板处于隐藏状态，要显示它，请点击会话标题栏中的 **Activity panel** 或 **Show session rail**。
  * 如果这两个按钮都看不到，请打开标题栏的 **⋯** 菜单。选择 **View options** 或 **More > View options**，然后选择 **Show session rail**。
* 要与其他分支进行比较或查找缺失的文件，请参阅[审查更改](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#review-changes)。

**2. 留下内联注释**

将鼠标悬停在 diff 中的某一行上，点击其行号旁出现的 **+** 以打开注释框，然后输入您的反馈并按 Enter。发送下一条消息即可将这些注释提供给 Claude。Claude 会看到每条注释及其位置。

**3. 创建拉取请求**

如果 **Changes** 卡片不在视图中，请[重新显示面板](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#review-changes)。从该卡片创建 Pull Request 或草稿：

* 点击 **Create PR**。Claude Code 会使用生成的标题和描述创建 Pull Request。
* 若要改为打开草稿，请右键点击 **Create PR**，选择 **Create draft PR** 以更改该按钮的行为，然后点击该按钮

**4. 在 PR 后继续迭代**

会话在创建 PR 后保持活跃。将 CI 失败输出或审查者注释粘贴到聊天中，并要求 Claude 解决它们。要让 Claude 自动监控 PR，请参阅[自动修复拉取请求](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#auto-fix-pull-requests)。

## 故障排除设置

### 连接 GitHub 后没有仓库出现

如果您在浏览器中连接了 GitHub，私有仓库仅在 Claude GitHub App 有权访问它时才会出现。在拥有该仓库的账户或组织上[安装该 App](https://github.com/apps/claude/installations/new)，并授予该 App 对该仓库的访问权限，或要求组织所有者安装或批准它。

如果您使用 `/web-setup` 连接，会话可以访问您的 `gh` 令牌可以访问的每个仓库。在您的 shell 中运行 `gh repo view OWNER/REPO` 以检查您的 GitHub CLI 登录是否可以看到该仓库，如果您自连接以来已切换 `gh` 账户，请再次运行 `/web-setup`。

### 页面仅显示 GitHub 登录按钮

要在云端会话中处理 GitHub 仓库，请[连接您的 GitHub 账户](#connect-github)，或者如果您使用 GitHub CLI，从您的终端运行 `/web-setup`。如果您根本不想连接 GitHub，请参阅 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 以在您自己的机器上运行 Claude Code 并从浏览器或手机监控它。

### "Claude Code isn't available on your account"

您在所选组织中的席位不包括 Claude Code。如果您属于另一个组织，请点击该页面上的 **Switch organization**。否则，请要求组织的 Owner 为您分配一个[包括 Claude Code 的席位](https://support.claude.com/en/articles/11845131-use-claude-code-with-your-team-or-enterprise-plan)。

### `/web-setup` 说 "Not signed in to Claude"

如果 `/web-setup` 响应 "Not signed in to Claude. Run /login first."，CLI 没有有效的 claude.ai 登录。当之前的登录已过期时，也会发生这种情况。运行 `/login`，使用您的 claude.ai 账户登录，然后再次运行 `/web-setup`。

### `/web-setup` 警告您的令牌没有 `workflow` 作用域

如果 `/web-setup` 说您的 GitHub CLI 令牌没有 `workflow` 作用域，您可以继续，但 GitHub 可能会拒绝使用该令牌进行的某些推送，例如更改 GitHub Actions 工作流文件的推送。要添加作用域，在您的 shell 中运行 `gh auth refresh -s workflow`，然后再次运行 `/web-setup`。

### `/web-setup` 显示 "No commands match" 或 "Unknown command"

`/web-setup` 在 Claude Code CLI 内运行，而不是在您的 shell 中。首先启动 `claude`，然后在提示符处输入 `/web-setup`。

如果 Claude Code 的命令菜单显示 `No commands match "/web-setup"`，或提交 `/web-setup` 返回 `Unknown command: /web-setup` 或提示其不可用，则说明该命令已被隐藏。原因通常是您使用 API 密钥或第三方提供商进行了身份验证。请移除任何[优先级高于 `/login` 登录的凭据](https://code.claude.com/docs/zh-CN/authentication#authentication-precedence)，重启 Claude Code，然后运行 `/login` 并使用您的 claude.ai 账户登录。

在 Team 和 Enterprise 套餐上，该命令默认被隐藏：[Quick setup 开关](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#quick-setup-for-team-and-enterprise)处于关闭状态，直到 Owner 将其打开。在其关闭期间，请改为[从浏览器连接 GitHub](#connect-github)。

该命令在另外两种情况下也被隐藏：

* 您组织的 `allow_remote_sessions` 策略处于关闭状态。在这种情况下，提交 `/web-setup` 返回 [`Cloud sessions are disabled by your organization's policy`](https://code.claude.com/docs/zh-CN/errors#cloud-sessions-are-disabled-by-your-organizations-policy)。在 v2.1.268 之前，这种情况也返回 `Unknown command: /web-setup`。
* 您的 Enterprise 组织启用了[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)，或应用了 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)。

### 使用 `--cloud` 时出现 "Could not create a cloud environment" 或 "No cloud environment available"

如果您的组织已[关闭个人环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#if-your-organization-turned-off-personal-environments)，请选择[组织共享](https://code.claude.com/docs/zh-CN/cloud-environments.md#organization-shared-environments)或[自托管](https://code.claude.com/docs/zh-CN/self-hosted-environments)环境。

否则，如果您没有云环境，云端会话功能会自动创建一个默认的云环境。如果您看到 "Could not create a cloud environment"，自动创建失败。如果您看到 "No cloud environment available"，您的 CLI 早于自动创建。在任何一种情况下，请从 [claude.ai/code](https://claude.ai/code) 的[环境选择器](https://code.claude.com/docs/zh-CN/cloud-environments.md#configure-your-environment)添加环境。

### Setup script failed

[设置脚本](https://code.claude.com/docs/zh-CN/cloud-environments.md#setup-scripts)以非零状态退出，因此会话未能启动，或者虽已启动但缺少脚本未能安装的内容。如果会话已启动，您可以继续在其中工作。

常见原因：

* 包安装失败，因为注册表不在您的[网络访问级别](https://code.claude.com/docs/zh-CN/cloud-environments.md#access-levels)中。勾选了 **Allow package managers** 的 **Limited** 涵盖大多数包管理器；**None** 会阻止它们的公共注册表。
* 脚本引用在新鲜克隆中不存在的文件或路径。
* 在本地工作的命令在 Ubuntu 上需要不同的调用。

要调试，在脚本顶部添加 `set -x` 以查看哪个命令失败。对于非关键命令，附加 `|| true`，以免它们导致脚本失败。修复原因后，启动新会话以便脚本再次运行。如果未能启动的是[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)的一次运行，请在该任务的详情页面上点击 **Run now**，而不是启动新会话。

### 新会话在设置期间挂起或超时

如果新会话在设置脚本步骤上停滞或在脚本完成前因通用容器错误而失败，脚本可能超过了构建[环境缓存](https://code.claude.com/docs/zh-CN/cloud-environments.md#environment-caching)的大约五分钟时间预算。拉取大型 Docker 镜像、同步完整依赖树或下载模型权重等繁重步骤经常会将总数推过限制，特别是当它们一个接一个运行时。

要解决此问题，修剪脚本使其可靠地在五分钟内完成：

* 使用 `&` 和最后的 `wait` 并行运行独立安装，而不是按顺序运行它们。
* 将最大的下载移出设置脚本，进入[SessionStart hook](https://code.claude.com/docs/zh-CN/cloud-environments.md#setup-scripts-vs-sessionstart-hooks)，在后台启动它们，以便在这些下载完成之前会话就可以使用。
* 从设置脚本中删除长重试睡眠，因为停滞的重试循环会计入预算。

### 关闭选项卡后会话继续运行

这是设计使然。关闭选项卡或导航离开不会停止会话。它在后台继续运行，直到 Claude 完成当前任务，然后空闲。从侧边栏，您可以[存档会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#archive-sessions)以将其从列表中隐藏，或[删除它](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#delete-sessions)以永久删除它。

## 后续步骤

以下页面介绍了完成第一个任务之后您可以做的事情：

* [在云端使用 Claude Code](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)：将会话 Teleport 到您的终端、共享会话以及自动修复 Pull Request
* [配置云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)：网络访问级别、环境变量和云会话的设置脚本
* [云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)：按计划、通过 API 调用或响应 GitHub 事件自动化工作
* [CLAUDE.md](https://code.claude.com/docs/zh-CN/memory.md)：给 Claude 持久指令和上下文，在每个会话开始时加载
* 为 [iOS](https://apps.apple.com/us/app/claude-by-anthropic/id6473753684) 或 [Android](https://play.google.com/store/apps/details?id=com.anthropic.claude) 安装 Claude 移动应用以从您的手机监控会话。从 Claude Code CLI，`/mobile` 显示 QR 码，用于 [claude.ai/mobile](https://claude.ai/mobile)，该码会为您的手机打开正确的应用商店。
