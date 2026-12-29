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

# 设置 PR Steward

> 为您的 Claude 组织启用 PR Steward：要求审查、添加仓库、设置支出限额，并选择它何时启动以及为哪些作者工作

要设置 [PR Steward](https://code.claude.com/docs/zh-CN/pr-steward.md)，请先为您的 Claude 组织启用它，然后为每个仓库启用它。您需要拥有 [Owner 角色](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control)或 [Claude Ship Admin 权限](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)。

在某个仓库中启用后，PR Steward 会向该仓库中的 Pull Request 推送提交以处理审查反馈，并尝试修复失败的检查和解决合并冲突。它会自行启动或在有人请求时启动，[具体由您为每个仓库选择](#choose-when-pr-steward-starts-in-each-repository)。

## 前提条件

请确认您的组织[符合使用 PR Steward 的条件](https://code.claude.com/docs/zh-CN/pr-steward.md#availability)。

在您于 [claude.ai](https://claude.ai/admin-settings) 管理的 Claude 组织中，您需要：

* [Owner 角色](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control)或 [Claude Ship Admin 权限](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)
* [使用额度](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans)，用于支付 PR Steward 的工作费用
* GitHub 连接器，需在 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中启用。启用后，您组织中的成员可以将其 [GitHub 账户连接](https://code.claude.com/docs/zh-CN/web-quickstart.md#connect-github)到 Claude

如果您仅拥有 Claude Ship Admin 权限，请在开始之前请一位 Owner 添加使用额度并启用 GitHub 连接器。在设置过程中，请该 Owner 设置[每月支出上限](#set-pr-steward’s-spend-limits)，并在 PR Steward 需要时选择[构建环境](#set-up-pr-steward’s-build-environment)。

在 GitHub 上，您需要具备以下权限，或由具备这些权限的人员操作：

* GitHub 组织的 Owner，用于安装 [Claude GitHub App](https://github.com/apps/claude) 并[将其关联到您的 Claude 组织](https://code.claude.com/docs/zh-CN/admin-setup.md#connected-github-accounts)
* 仓库的管理员，用于添加分支规则。私有仓库还需要 [GitHub 付费计划](https://docs.github.com/en/get-started/learning-about-github/githubs-plans)
* 您连接到 Claude 的 GitHub 账户对您添加的每个仓库拥有推送权限

## 使用分支规则要求审查

在启用 PR Steward 之前，请先在 GitHub 中添加以下规则。

**1. 要求一次审批**

在默认分支上添加一条规则集规则，要求通过 Pull Request 进行更改，且至少获得一次审批。

**2. 推送后要求重新审批**

在该规则中，设置在推送新提交时撤销过时的审批，或要求对最近一次推送进行审批。

**3. 检查规则集的绕过列表**

不要将 Claude GitHub App 加入规则集的绕过列表。在 GitHub Enterprise Server 上，这指的是[您的组织创建的应用](https://code.claude.com/docs/zh-CN/github-enterprise-server.md#admin-setup)。如果 PR Steward 在[自托管环境](#run-pr-steward-in-a-self-hosted-environment)中运行，也不要将运行器的 git 身份加入该列表。

**4. 保护其他分支**

为您希望免受 PR Steward 推送影响的任何其他分支添加规则。在您希望保留其历史记录的分支上阻止强制推送。

> [!NOTE]
>
> 在 [Claude Approvals 策略允许 Claude 批准](https://code.claude.com/docs/zh-CN/approvals-github-rules.md#merges-without-human-review)的情况下，Claude 的审查可以计为第 1 步中的审批。来自[自托管环境](#run-pr-steward-in-a-self-hosted-environment)中会话的审批也可以计入。

## 启用 PR Steward 并添加仓库

从 [**Organization settings > Claude Ship**](https://claude.ai/admin-settings/claude-ship) 开始。

该页面上的 **Repositories** 表列出了每个仓库及其 **Steward** 设置：

![Claude Ship 页面上的 Repositories 表，包含一个 Add 按钮和三个仓库，其 Steward 设置分别为 Manual、Off 和 On。每一行都有一个 Edit 按钮。](https://mintcdn.com/claude-code/m8g1GCAfXOC2S2lu/images/pr-steward-setup-repositories.png?fit=max\&auto=format\&n=m8g1GCAfXOC2S2lu\&q=85\&s=260950e9b8090a8295c678097002de9c)

> [!WARNING]
>
> 添加仓库可能会在该仓库中启动 [Code Review](https://code.claude.com/docs/zh-CN/code-review-setup.md)，这会产生费用。
>
> * **尚未列出任何仓库**：会弹出一个对话框，询问 Claude 在您添加的仓库上执行什么操作，默认选中 **Code review**。如果您在对话框中选择 **Steward**，PR Steward 会在您设置支出限额之前就为组织和这些仓库启用。
> * **已列出其他仓库**：不会弹出对话框，新仓库默认设置为在每次推送时进行审查。
>
> 要更改此行为，请为该仓库[设置审查的运行时机](https://code.claude.com/docs/zh-CN/code-review-setup.md#set-when-reviews-run)或[关闭 Code Review](https://code.claude.com/docs/zh-CN/code-review-setup.md#turn-off-code-review-or-remove-a-repository)。

**1. 添加仓库**

如果该仓库已列在 **Repositories** 下，请跳过此步骤。否则，点击 **Add**，在出现提示时连接您的 GitHub 账户，然后选择该仓库。如果随后弹出对话框询问 Claude 在其上执行什么操作，请点击 **Not now**，这样仓库会保留在列表中。

**2. 设置 PR Steward 为哪些作者工作**

在 **Steward** 开关下方，使用 **Runs for** 设置 PR Steward 处理哪些人的 Pull Request。选择 **All eligible authors**，或者选择 **Listed users only** 以先在少数人中试点，并输入他们的 GitHub 用户名。

如果您的仓库位于 GitHub Enterprise Server 实例上，请输入每个人在该实例上的用户名。如果某人也在您的 github.com 仓库中打开 Pull Request，请输入其两个用户名。

**3. 为组织启用 PR Steward**

点击 **Steward** 开关，然后点击 **Turn on**。

**4. 设置 PR Steward 的每月限额**

如果您仅拥有 Claude Ship Admin 权限，请在继续之前让 Owner 完成此步骤。

前往 [**Organization settings > Usage**](https://claude.ai/admin-settings/usage)。在 **Services** 下，在 **PR Steward** 行中设置限额。在您设置之前，PR Steward 没有自己的支出限额。

**5. 为仓库启用 PR Steward**

在 **Claude Ship** 页面上，点击该仓库旁边的 **Edit**。将 **Steward** 设置为 [**Manual (@claude steward)**](#choose-when-pr-steward-starts-in-each-repository)。点击 **Steward spend cap** 旁边的 **Change**，输入以美元计的上限。请参阅[上限的工作方式](#set-pr-steward’s-spend-limits)。

**6. 测试 PR Steward**

使用一个拥有写入权限且在 **Runs for** 覆盖范围内的账户打开一个 Pull Request。评论 `@claude steward`。随后会出现 `claude-pr-steward-watching` 标签。除非您已[将 PR Steward 静音](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#mute-pr-steward’s-comments)，否则还会出现一条标题为 **Claude PR Steward** 的评论。

如果该标签没有出现，请参阅 [PR Steward 故障排除](https://code.claude.com/docs/zh-CN/pr-steward-troubleshooting.md)。

## 将 PR Steward 推广到更多 Pull Request

当 PR Steward 的修复与您的审阅者会做的修改一致时，将该仓库设置为 **On**。对于之后添加的每个仓库，请先在该仓库中[要求审阅](#require-reviews-with-branch-rules)。然后从[启用 PR Steward 并添加仓库](#turn-on-pr-steward-and-add-repositories)开始重复以下步骤：添加仓库、为其启用 PR Steward，并测试 PR Steward。您最多可以在 256 个仓库中启用 PR Steward。

### 选择 PR Steward 在每个仓库中的启动时机

在 **Claude Ship** 页面上，点击某个仓库旁边的 **Edit**，然后打开 **Steward** 菜单：

![仓库 Edit 对话框中的 Steward 菜单，列出了 Off、On、On (including drafts) 和 Manual (@claude steward)，其中 Manual (@claude steward) 已被选中。](https://mintcdn.com/claude-code/m8g1GCAfXOC2S2lu/images/pr-steward-setup-edit-options-light.png?fit=max\&auto=format\&n=m8g1GCAfXOC2S2lu\&q=85\&s=2566eeee961b793ea64817c39f600b35)

选择您希望 PR Steward 何时启动：

| 选项 | PR Steward 的启动时机 |
| :- | :- |
| **Manual (@claude steward)** | 当拥有写入权限的人员评论 `@claude steward` 或添加 `claude-pr-steward-watching` 标签时 |
| **On** | 当[符合条件的 Pull Request](https://code.claude.com/docs/zh-CN/pr-steward.md#when-pr-steward-starts) 被打开、重新打开或标记为可供审阅时。此外，对于它此前尚未启动过的已打开 Pull Request，在下一次推送时也会启动。对于所列机器人的 Pull Request，仅在[检查失败后](#when-pr-steward-starts-on-pull-requests-from-bots)或有人请求时启动 |
| **On (including drafts)** | 与 **On** 相同，并且也会在草稿 Pull Request 上启动 |
| **Off** | PR Steward 不会在该仓库中启动 |

在 **Manual** 仓库中，评论或标签可以在[草稿](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#choose-what-pr-steward-works-on)上启动 PR Steward。对于 [PR Steward 会跳过](https://code.claude.com/docs/zh-CN/pr-steward.md#when-pr-steward-starts)的其他 Pull Request，它们不会启动 PR Steward。

如果开发者选择了 [**Act on its own**](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#turn-off-or-limit-pr-steward-on-all-your-pull-requests)，PR Steward 也会在 **Manual** 仓库中该开发者的 Pull Request 上启动。

### 限制 PR Steward 为哪些作者工作

要跳过某位作者，请将其 GitHub 用户名添加到 **Steward** 开关下方的 **Excluded users** 中。

## 在来自 bot 的 Pull Request 上运行 PR Steward

PR Steward 可以处理其他服务的 bot 打开的 Pull Request，例如来自 `renovate[bot]` 或 `dependabot[bot]` 的依赖更新。当其中某个 Pull Request 上的检查失败时，PR Steward 可以自行启动并尝试修复。仓库必须位于 github.com 上，并在其 `.claude/skills/steward/SKILL.md` 文件中列出该 bot。

在列出 bot 之前，请先[添加分支规则](#require-reviews-with-branch-rules)，然后[启用 PR Steward 并添加仓库](#turn-on-pr-steward-and-add-repositories)。

### 决定信任哪些 bot 并限制 PR Steward 可访问的范围

仅当您对某个 bot 的 Pull Request 的信任程度与对拥有写入权限的团队成员的 Pull Request 相同时，才列出该 bot。例如，请不要列出其 Pull Request 包含外部贡献者提交的 bot，例如镜像 bot 或导入 bot。

为了复现失败的检查，PR Steward 会检出 Pull Request 的分支，并可以运行仓库的安装、构建和测试。随后，更新后的依赖代码会在 [PR Steward 运行的位置](https://code.claude.com/docs/zh-CN/pr-steward-security.md#pr-steward’s-session-environment)运行。来自依赖扫描器或其他拦截软件包的工具的失败检查也可能启动 PR Steward，因此 PR Steward 可能会安装您的 CI 拒绝的版本。

在列出 bot 之前，请检查[修复何时可能在有人阅读之前就被合并](#pull-requests-from-bots-with-auto-merge-on)，以及 [PR Steward 会话](https://code.claude.com/docs/zh-CN/pr-steward-security.md)可以访问的内容：

* **分支**：会话可以推送到[仓库中 GitHub 允许 Claude GitHub App 推送的任何分支](https://code.claude.com/docs/zh-CN/pr-steward-security.md#requests-left-to-github’s-branch-rules)。请为默认分支和发布分支[添加分支规则](#require-reviews-with-branch-rules)。不要将该应用以及任何[自托管环境的 runner](#run-pr-steward-in-a-self-hosted-environment) 的 git 身份加入这些规则的绕过列表
* **工作流文件**：检查您安装的应用是否[授予了工作流的写入权限](https://code.claude.com/docs/zh-CN/pr-steward-security.md#pr-steward’s-github-access)，该权限允许 PR Steward 推送对工作流文件的更改。拥有该权限时，会话可以将工作流文件推送到新分支，而 GitHub Actions 可以在该分支上使用您的 Actions secrets 运行它。默认分支和发布分支上的分支规则不适用于该分支
* **环境和凭据**：将 PR Steward 的[环境](#choose-the-environment-pr-steward-runs-in)和[凭据](#give-pr-steward-credentials-from-a-claude-tag-bundle)限制在构建和测试代码所需的范围内。环境的[设置脚本](https://code.claude.com/docs/zh-CN/cloud-environments.md#setup-scripts)可以在 Claude Code 启动之前在 Pull Request 的分支上运行。如果该脚本安装了仓库的依赖，更新后的依赖代码可能会在 PR Steward 开始工作之前运行

### 检查 PR Steward 触发的 GitHub Actions 工作流

PR Steward 的推送以及它添加和移除的[标签](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#what-pr-steward-adds-to-a-pull-request)可能会触发您的 GitHub Actions 工作流。这些工作流随后可能会运行更新后的依赖。

在列出 Dependabot 之前，请检查您的 Actions secrets 和 `GITHUB_TOKEN` 权限，因为由 PR Steward 触发的工作流与由 Dependabot 触发的工作流获得的访问权限不同：

* **由 Dependabot 触发运行，或有人重新运行该次运行**：对于大多数事件，GitHub 会为其提供默认只读的 `GITHUB_TOKEN`，并以 [Dependabot secrets 代替 Actions secrets](https://docs.github.com/en/code-security/reference/supply-chain-security/troubleshoot-dependabot/dependabot-on-actions)
* **由 PR Steward 的推送或其某个标签触发运行**：该次运行获得的 `GITHUB_TOKEN` 权限和 Actions secrets 与团队成员触发的运行相同

如果您通过基于 `github.actor` 的条件（例如 `github.actor != 'dependabot[bot]'`）为任何已列出的 bot 跳过某个作业，那么当 PR Steward 触发该工作流时，该作业可能会运行。请检查该作业可以访问的内容。

### 为 bot 启用 PR Steward

一个仓库最多可以列出 20 个 bot，即登录名以 `[bot]` 结尾的其他服务的账户。请不要列出 `claude[bot]`，因为如果列表中包含该账户，PR Steward 会拒绝整个列表。第 2 步和第 3 步需要 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 角色或 [Claude Ship Admin 权限](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)。

要为 bot 启用 PR Steward，请列出该 bot、检查组织的设置并测试结果：

**1. 在 .claude/skills/steward/SKILL.md 中列出 bot**

在默认分支上，如果仓库中没有 `.claude/skills/steward/SKILL.md`，请创建该文件，并在其 front matter 中添加一个 `steward:` 块。

此示例列出了 `renovate[bot]` 并设置了[支出限额](#spending-limit-for-pull-requests-from-bots)：

```markdown theme={null}
---
name: steward
description: 此仓库中 PR Steward 的内部规则
user-invocable: false
disable-model-invocation: true
steward:
  bot_authors: ["bot:renovate"]
  max_usd_per_pr: 10
---
```

front matter 必须从文件的第一行开始。将每个 bot 写为 `bot:` 加上不含 `[bot]` 的登录名。如果该文件[已有 front matter](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#save-pr-steward-instructions-for-everyone-in-a-repository)，只需添加 `steward:` 块。

**2. 为仓库将 Steward 设置为 On**

前往 [**Organization settings > Claude Ship**](https://claude.ai/admin-settings/claude-ship)，然后点击仓库旁边的 **Edit**。要让 PR Steward 在该 bot 的 Pull Request 上启动（无论是自行启动还是在有人请求时启动），请将 **Steward** 设置为 **On** 或 **On (including drafts)**。无论选择哪个选项，PR Steward 也会在人员提交的[符合条件的 Pull Request](https://code.claude.com/docs/zh-CN/pr-steward.md#when-pr-steward-starts) 上自行启动。

**3. 检查 PR Steward 为哪些作者工作**

关闭 **Edit** 对话框。在 **Claude Ship** 页面上，查看 **Steward** 开关下方的 **Runs for** 设置。如果该设置为 **Listed users only**，请将该 bot 的登录名（例如 `renovate[bot]`）添加到列出的用户中。

**4. 在该 bot 的一个 Pull Request 上测试 PR Steward**

如果仓库此前没有 `steward:` 块，请在该块进入默认分支后等待最多一小时。然后，使用拥有写入权限的账户，在该 bot 的一个非草稿且已关闭自动合并的打开的 Pull Request 上评论 `@claude steward`。随后会出现 `claude-pr-steward-watching` 标签和一条标题为 **Claude PR Steward** 的评论。

如果 `claude-pr-steward-watching` 标签没有出现，请参阅 [PR Steward 未在来自 bot 的 Pull Request 上启动](https://code.claude.com/docs/zh-CN/pr-steward-troubleshooting.md#pr-steward-didn’t-start-on-a-pull-request-from-a-bot)。

### PR Steward 何时在来自 bot 的 Pull Request 上启动

在已列出 bot 的 Pull Request 上，一旦最新提交上的某项检查失败或超时，PR Steward 就会自行启动。该检查必须在 Pull Request 被打开、重新打开、标记为可供审查或被推送后的 24 小时内失败或超时。

PR Steward 不会在来自已列出 bot 的某些 Pull Request 上自行启动，例如：

* **在您为该 bot 启用 PR Steward 时已处于打开状态的 Pull Request**：PR Steward 可以在该 bot 下一次推送后启动。要更早启动它，请评论 `@claude steward`
* **草稿**：除非将 **Steward** 设置为 **On (including drafts)**，否则请将其标记为可供审查。如果其检查已经失败，还需评论 `@claude steward`
* **来自 `github-actions[bot]` 的 Pull Request**：评论 `@claude steward`
* **已开启自动合并的 Pull Request**：请参阅[已开启自动合并的来自 bot 的 Pull Request](#pull-requests-from-bots-with-auto-merge-on)

有关其他原因，请参阅 [PR Steward 未在来自 bot 的 Pull Request 上启动](https://code.claude.com/docs/zh-CN/pr-steward-troubleshooting.md#pr-steward-didn’t-start-on-a-pull-request-from-a-bot)。

### 来自 bot 的 Pull Request 的支出限额

来自已列出 bot 的每个 Pull Request 都有各自的支出限额，涵盖 PR Steward 在该 Pull Request 上的所有会话。除非您设置了 `max_usd_per_pr` 键（取值为 5 到 50 之间的数字），否则限额为 \$10。对该键的更改最多可能需要五分钟才能生效，并会在 PR Steward 下一次在某个 Pull Request 上启动时应用于该 Pull Request。

达到限额时，PR Steward 会在该 Pull Request 上停止，并在评论中说明。支出在停止之前可能会超过限额。拥有写入权限的人员可以再次启动它，并获得完整的限额。

以下费用和限制同样适用：

* **仓库的支出上限和组织的限制**：请参阅[设置 PR Steward 的支出限额](#set-pr-steward’s-spend-limits)。每个会话启动时采用支出上限与 Pull Request 剩余限额中较低的一个
* **Code Review**：在[每次推送后都运行审查](https://code.claude.com/docs/zh-CN/code-review-setup.md#set-when-reviews-run)的情况下，PR Steward 的推送可能会启动一次审查，该审查有[其自身的费用](https://code.claude.com/docs/zh-CN/code-review-costs.md)

### 已开启自动合并的来自 bot 的 Pull Request

PR Steward 不会在已开启 GitHub 自动合并的已列出 bot 的 Pull Request 上自行启动，因为 GitHub 可能会在任何人阅读修复之前将其合并。拥有写入权限的人员可以通过 `@claude steward` 在此类 Pull Request 上启动它。

要让 PR Steward 在已开启自动合并时自行启动，请在默认分支上的 `.claude/skills/steward/SKILL.md` 中，在 `steward:` 下添加 `allow_auto_merge: true`。如果 PR Steward 在您添加该键之前跳过了某个 Pull Request，请让该 bot 再次推送到该 Pull Request。

> [!WARNING]
>
> PR Steward 的修复可能会在任何人阅读之前被合并，例如：
>
> * 您设置了 `allow_auto_merge: true`
> * 有人在已开启自动合并的 Pull Request 上启动了 PR Steward
> * 在 PR Steward 启动后开启了自动合并
> * 该 bot 会合并自己的 Pull Request
>
> 您的[分支规则](#require-reviews-with-branch-rules)决定修复是否需要先经过审查。

### 在来自 bot 的 Pull Request 上停止 PR Steward

要阻止 PR Steward 在某个 bot 的 Pull Request 上启动，请从默认分支上 `.claude/skills/steward/SKILL.md` 中的 `bot_authors` 列表中移除该 bot。该更改最多可能需要五分钟才能生效。

PR Steward 会继续处理已带有 `claude-pr-steward-watching` 标签的 Pull Request。要在其中某个 Pull Request 上停止它，请移除该标签或[评论 `@claude stop`](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests#start-or-stop-pr-steward-on-one-pull-request)。

## 控制 PR Steward 的支出

[在关闭使用额度时计费仍会继续](https://code.claude.com/docs/zh-CN/claude-ship.md#how-each-claude-ship-agent-is-billed)。

### 查看 PR Steward 的支出

要查看某个仓库在 PR Steward 上的预估支出，请打开该仓库的 **Edit** 对话框。要查看您组织过去 30 天的预估总支出，请前往 [claude.ai/analytics/pr-steward](https://claude.ai/analytics/pr-steward)。

### 设置 PR Steward 的支出限额

在 [**Organization settings > Usage**](https://claude.ai/admin-settings/usage) 的 **Services** 下的 **PR Steward** 行中更改每月限额。该行在您首次启用 PR Steward 后出现。在仓库的 **Edit** 对话框中更改该仓库的支出上限或其[每月支出限额](https://code.claude.com/docs/zh-CN/code-review-costs.md#set-a-monthly-spend-limit-for-a-repository)。当 PR Steward 达到某个限额时，请查看它在 Pull Request 上发布的评论：

* **其每月限额，或您组织的使用额度限额**：PR Steward 暂停。一旦使用额度可以再次支付，它会在下一次推送或评论时恢复工作
* **仓库的每月支出限额**：PR Steward 会在每个 Pull Request 上经过一段无活动期后在该 Pull Request 上暂停。在此之前，它会继续工作，包括处理新的推送和评论。在[自托管环境](#run-pr-steward-in-a-self-hosted-environment)中，PR Steward 会改为停止，需要由拥有写入权限的人员再次启动它。在这两种情况下，支出都可能先超过限额
* **支出上限**：PR Steward 在该 Pull Request 上停止。在停止之前，支出可能会超过上限。拥有写入权限的人员可以再次启动它，并获得完整的上限。当 PR Steward 在某个 Pull Request 上工作超过大约一周时，它可以启动一个新的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，此时完整的上限会再次适用
* **机器人 Pull Request 的限额**：请参阅[来自机器人的 Pull Request 的支出限额](#spending-limit-for-pull-requests-from-bots)

达到仓库的每月支出限额时，PR Steward 不会在该仓库中的更多 Pull Request 上启动。在您提高限额或当月支出重置后，已暂停的 PR Steward 会在下一次推送或评论时恢复工作。由[促销额度](https://code.claude.com/docs/zh-CN/claude-ship.md#how-each-claude-ship-agent-is-billed)支付的工作在超过该限额后仍会继续。

当没有剩余可用的使用额度时，PR Steward 不会启动，**Claude Ship** 页面会显示 **Steward cannot start on pull requests**。请在 **Usage** 页面上添加使用额度或提高限额。

## 跳过对 PR Steward 推送的 Code Review

为了减少需要付费的审查次数，您可以通过 **Skip reviews of Steward's own pushes** 开关，让 [Code Review](https://code.claude.com/docs/zh-CN/code-review.md) 跳过 PR Steward 的推送。默认情况下，这些推送中的每一次都可能启动一次[计费审查](https://code.claude.com/docs/zh-CN/code-review-costs.md#how-often-reviews-run)。

> [!WARNING]
>
> 如果跳过这些审查，PR Steward 的提交可能会在未经审查的情况下被合并，因为必需的 **Claude Code Review** 检查仍会通过。在跳过这些审查之前，请[通过分支规则要求每次推送后都需要审批](#require-reviews-with-branch-rules)。如果您使用 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md)，还请检查[您的策略是否允许未经人工审查的合并](https://code.claude.com/docs/zh-CN/approvals-github-rules.md#merges-without-human-review)。

在 Code Review 和 PR Steward 均已启用的情况下，前往 [**Organization settings > Claude Ship**](https://claude.ai/admin-settings/claude-ship)，在以下任一位置打开 **Skip reviews of Steward's own pushes** 开关：

* **针对整个组织**：在 **Steward** 开关下方找到它。
* **针对单个仓库**：点击仓库旁边的 **Edit**。您为该仓库所做的选择会覆盖组织的设置。

当 Code Review 跳过 PR Steward 的某次推送时，检查运行的标题为 **Code review skipped: PR Steward's own push**。要审查被跳过的提交，请评论 [`@claude review`](https://code.claude.com/docs/zh-CN/code-review-pull-requests#comment-commands)。

### PR Steward 推送后仍可能运行的审查

在 **Skip reviews of Steward's own pushes** 开关打开的情况下，PR Steward 的推送仍可能启动计费审查，例如：

* **审查正在进行中**：PR Steward 推送时，该 Pull Request 的审查正在排队或运行
* **他人的提交尚未审查**：PR Steward 在他人推送的某个提交之上进行推送，而 Code Review 尚未完成对该提交的审查

### Code Review 跳过 PR Steward 的推送后的 Claude Approvals

如果您的 Claude Approvals 策略中的某个条件使用了 Code Review 的结果，Approvals 可能会以多种方式应对被跳过的审查，例如：

* 采用之前某次审查的结果，例如由您策略中的 [`reuse`](https://code.claude.com/docs/zh-CN/approvals-policy#reuse) 键保留的结果。这样，**Claude Approvals** 检查可能会在 Code Review 跳过的提交上通过。
* 自行启动一次计费审查。
* 使 **Claude Approvals** 检查失败。要为策略提供新的结果，请评论 `@claude review`。

## 设置 PR Steward 的构建环境

当 PR Steward 需要更多条件来构建和测试您的代码时，请为其选择一个环境。

### 选择 PR Steward 运行的环境

要添加设置脚本、环境变量或不同的网络访问权限，请使用[组织共享环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#organization-shared-environments)。在 **Claude Ship** 页面上，在 **Where it runs** 下选择一个 **Default environment**。要为某个仓库覆盖该设置，请在 **Edit** 对话框中点击 **Environment** 旁边的 **Change**。

如果两者都未设置，PR Steward 可以使用您组织的[默认环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#the-default-environment)。如果该默认环境是[自托管](#run-pr-steward-in-a-self-hosted-environment)环境，请在 **Where it runs** 下为 PR Steward 选择该环境或其他环境。在您完成此操作之前，Pull Request 可能会收到一条[说明 PR Steward 尚未启动的评论](https://code.claude.com/docs/zh-CN/pr-steward-troubleshooting.md#pr-steward-posted-a-comment-that-says-why)。如果您的组织没有默认环境，PR Steward 将在一个由 Anthropic 托管、没有设置脚本也没有环境变量的环境中运行。

### 在自托管环境中运行 PR Steward

对于 PR Steward 运行的环境，您可以选择[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)。其运行器需要 Claude Code v2.1.317 或更高版本。

> [!NOTE]
>
> 从 [2027 年 2 月 16 日](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md#when-the-fallback-ends)起，您的运行器需要 Claude Code v2.1.345 或更高版本才能运行 PR Steward。在该日期之前，请按照[为自动模式更新运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#update-runners-for-auto-mode)中的步骤操作。为使运行器保持在 PR Steward 的最低版本或更高版本，请在新的 Claude Code 版本发布时[升级您的运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#pin-the-version)。
>
> 如果您的运行器将 [`CLAUDE_CODE_AUTO_MODE_SERVER`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `0`，请确保任何代理或网关都[放行自动模式的服务器审查](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md#make-the-session-eligible)，然后删除该变量。这是一个临时设置。

[审批和合并方面的限制](https://code.claude.com/docs/zh-CN/pr-steward-security.md#limits-on-approvals-and-merges)仅针对 Anthropic 托管的会话进行描述。在没有 [Anthropic 托管 git](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#use-the-anthropic-git-proxy) 的运行器上，PR Steward 使用运行器自己的 git 凭据进行推送。

> [!WARNING]
>
> 在自托管环境中，Claude 可以使用[会话能够读取的任何 GitHub 凭据](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#harden-your-deployment)直接访问 GitHub。Anthropic 的服务无法拒绝以这种方式做出的审批。GitHub 可能会将其计入您要求的审批数量。

在自托管环境中，PR Steward 不会从运行器或运行器检出的 Pull Request 中加载 `CLAUDE.md` 或规则文件。它也不会加载[托管的 `CLAUDE.md`](https://code.claude.com/docs/zh-CN/memory#deploy-organization-wide-claude-md)。请将 PR Steward 应遵循的内容放在[仓库的默认分支上](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#save-pr-steward-instructions-for-everyone-in-a-repository)。

### 通过 Claude Tag 捆绑包为 PR Steward 提供凭据

要为 PR Steward 提供凭据（例如私有包注册表的登录信息），请将其保存在 [Claude Tag 捆绑包](https://claude.com/docs/claude-tag/concepts/glossary#bundle)中，并为 PR Steward 启用该捆绑包。在[自托管环境](#run-pr-steward-in-a-self-hosted-environment)中，PR Steward 只能通过[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 使用捆绑包。有关 PR Steward 在 Agent Proxy 之后进行的推送，请参阅[自托管 Agent Proxy 之后的 Git 和 GitHub 限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#git-and-github-limits-behind-a-self-hosted-agent-proxy)。

要将凭据放入捆绑包，请[设置 Claude Tag](https://claude.com/docs/claude-tag/admins/setup-overview) 并[创建捆绑包](https://claude.com/docs/claude-tag/admins/add-connections#create-a-bundle)。

> [!WARNING]
>
> PR Steward 在无人值守的情况下工作，并且会[读取其他人编写的 Pull Request 文本](https://code.claude.com/docs/zh-CN/pr-steward-security.md#pr-steward’s-session-environment)，这些文本可能会影响它使用凭据的方式。请[限制每个凭据](https://claude.com/docs/claude-tag/admins/add-connections#limit-access-to-specific-resources)，使其仅限于构建和测试您的代码所需的主机和权限。

当您为 PR Steward 启用某个捆绑包时，该开关适用于其中的每个凭据，并适用于 PR Steward 在您的组织中处理的每个 Pull Request。

要为 PR Steward 启用该捆绑包：

**1. 打开捆绑包**

前往 [**Organization settings > Claude Tag**](https://claude.ai/admin-settings/claude-tag)，选择 **Bundles** 选项卡，然后打开该捆绑包。

**2. 为该捆绑包启用 PR Steward**

在 **Where it applies** 下，打开 **PR Steward** 行中的开关，然后点击 **Save changes**。

PR Steward 会话中的安装或测试可能会失败，并返回以如下文本开头的 403 错误：

```text wrap theme={null}
denied by policy: this host's bundle of logins and rules isn't turned on for PR Steward
```

如果 PR Steward 需要该主机来构建或测试您的代码，请为包含该主机凭据的捆绑包打开 **PR Steward** 开关。即使该捆绑包已打开 **Everywhere**，也可能需要这样做，因为这两个开关是相互独立的。如果该捆绑包包含的内容超出 PR Steward 所需，请[创建一个](https://claude.com/docs/claude-tag/admins/add-connections#create-a-bundle)仅包含该凭据的捆绑包，并为该捆绑包启用 PR Steward。

## 关闭 PR Steward

您可以关闭 PR Steward，使其不再在更多 Pull Request 上启动。关闭后，对于已带有 `claude-pr-steward-watching` 标签的 Pull Request，它会在一段时间内继续工作。当您为某位作者关闭它时，这段时间可能长达约一周。

如果也要在这些 Pull Request 上停止 PR Steward，请先从此更改所涵盖的 Pull Request 中移除该标签。

然后在 **Claude Ship** 页面上关闭 PR Steward：

| 要为以下对象关闭 PR Steward | 操作 |
| :- | :- |
| 组织 | 点击 **Steward** 开关 |
| 某个仓库 | 点击该仓库旁边的 **Edit**，并将 **Steward** 设置为 **Off** |
| 某位作者 | 将其 GitHub 用户名添加到 **Excluded users** |

如果您先关闭了它，请在之后移除标签以停止 PR Steward，除非您的 GitHub 组织关联到多个 Claude 组织。

## 后续步骤

* [使用 PR Steward](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md)
* [PR Steward 可以访问的内容](https://code.claude.com/docs/zh-CN/pr-steward-security.md)
