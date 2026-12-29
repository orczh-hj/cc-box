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

# PR Steward 故障排除

> 修复 PR Steward 在 GitHub Pull Request 上未启动、已停止或已暂停的问题，并解决您在设置过程中看到的消息

当 [PR Steward](https://code.claude.com/docs/zh-CN/pr-steward.md) 在 Pull Request 上的行为不符合您的预期时，请先查找它发布的评论。如果 PR Steward 发布了评论，请[对照该评论](#pr-steward-posted-a-comment-that-says-why)。如果它没有在 Pull Request 上留下任何内容，请检查[它未启动的原因](#pr-steward-didn’t-start-on-a-pull-request)。

## PR Steward 未在 Pull Request 上启动

某些原因不会在 Pull Request 上留下任何内容，因此请逐一检查以下各节。

### PR Steward 未响应您的评论

如果您在 github.com 上评论了 `@claude steward`，但 PR Steward 没有启动，请查看您的评论：

| 您看到的情况 | 检查内容 |
| :- | :- |
| 没有 👀 回应 | 确认这是一条新评论而非编辑过的评论，并且您拥有写入权限 |
| 有 👀 回应，但之后没有出现 `claude-pr-steward-watching` 标签 | 确认该命令位于顶层评论的开头。然后检查 [PR Steward 未在 Pull Request 上启动](#pr-steward-didn’t-start-on-a-pull-request)下的其他各节 |

### PR Steward 不会启动的 Pull Request

检查您的 Pull Request 是否属于 PR Steward 会跳过的类型：

| 原因 | 处理方法 |
| :- | :- |
| 该 Pull Request 是草稿 | 将其标记为可供审查。如需在草稿上工作，请参阅[**Include your draft PRs**](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#choose-what-pr-steward-works-on) |
| 该 Pull Request 由 bot 创建 | 请参阅 [PR Steward 未在 bot 创建的 Pull Request 上启动](#pr-steward-didn’t-start-on-a-pull-request-from-a-bot) |
| 该 Pull Request 来自 fork，或其作者没有该仓库的写入权限 | 自行修复失败的检查并回复审查评论 |
| 描述中包含 `<!-- claude-pr-steward-disable -->` | 从描述中删除该标记，然后评论 `@claude steward` |
| 您的 Claude 组织中的另一个 Claude 会话已在监视该 Pull Request，例如启用了 [auto-fix](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#auto-fix-pull-requests) 的云端会话 | 在该会话中关闭 auto-fix，然后再次评论 `@claude steward` |

### 某项设置阻止 PR Steward 启动

某项设置可能会阻止 PR Steward 启动：

| 原因 | 处理方法 |
| :- | :- |
| 该仓库[设置为 **Manual**](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#choose-when-pr-steward-starts-in-each-repository)，或[您自己的选项](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#turn-off-or-limit-pr-steward-on-all-your-pull-requests)为 **Off** 或 **Only when tagged** | 在由人创建的 Pull Request 上评论 `@claude steward` |
| 该 Pull Request 属于某位团队成员，且其本人的选项为 **Off** | 请其评论 `@claude steward` |
| 已针对该仓库或作者的 GitHub 账户关闭 PR Steward | 请您的 Claude 组织的 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 或 [Claude Ship 管理员](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)[添加该仓库](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#turn-on-pr-steward-and-add-repositories)，或更改 [PR Steward 为哪些作者工作](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#limit-which-authors-pr-steward-works-for) |

要确认最后一种原因，请让作者打开其 [PR Steward 设置页面](https://claude.ai/settings/claude-code#pr-steward)。当您的组织关闭了 PR Steward 时，该页面会显示一条横幅。当作者在该页面关联的 GitHub 账户被排除时，页面也会显示横幅。

### PR Steward 未在 bot 创建的 Pull Request 上启动

在 github.com 上，仅当仓库的 `.claude/skills/steward/SKILL.md` 文件中的 `steward:` 块[列出了该 bot](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#run-pr-steward-on-pull-requests-from-bots) 时，PR Steward 才会处理由其他服务的 bot 创建的 Pull Request。在 GitHub Enterprise Server 上，或者如果该 Pull Request 由 `claude[bot]` 创建，请自行修复失败的检查。如果 PR Steward 留下了评论，请[查阅该评论](#comments-pr-steward-posts-on-a-pull-request-from-a-bot)。

如果已列出该 bot，请检查 PR Steward 的设置是否存在以下原因：

| 原因 | 处理方法 |
| :- | :- |
| 该仓库的 **Steward** 设置为 **Manual** | 请 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) [将其设置为 **On**](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#turn-on-pr-steward-for-a-bot)，这也会使 PR Steward 在由人创建的符合条件的 Pull Request 上启动。然后使用拥有写入权限的账户评论 `@claude steward` |
| **Runs for** 设置为 **Listed users only**，且所列用户中不包含该 bot 的登录名 | 请 Owner [添加该登录名](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#turn-on-pr-steward-for-a-bot)，然后评论 `@claude steward` |
| **Excluded users** 列表中包含该 bot 的登录名 | 请 Owner 从 [**Excluded users**](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#limit-which-authors-pr-steward-works-for) 中移除该 bot 的登录名，然后评论 `@claude steward` |
| `steward:` 块是在不到一小时前添加到此前没有该块的仓库中的 | 等待最多一小时，然后评论 `@claude steward` |
| PR Steward 无法读取 `steward:` 块 | [修复该块](#comments-pr-steward-posts-on-a-pull-request-from-a-bot)。PR Steward 关于此问题的评论可能位于另一个由 bot 创建的 Pull Request 上 |

如果 PR Steward 没有自动启动，还请检查该 Pull Request 及其检查是否存在以下原因：

| 原因 | 处理方法 |
| :- | :- |
| 在您列出该 bot 或将仓库设置为 **On** 时，该 Pull Request 已处于打开状态，且此后未被推送、重新打开或标记为可供审查 | 评论 `@claude steward`，或让该 bot 再次推送，以便检查重新运行 |
| 在该 Pull Request 最后一次被打开、重新打开、标记为可供审查或推送后的 [24 小时](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#when-pr-steward-starts-on-pull-requests-from-bots)内，没有任何检查失败 | 评论 `@claude steward` |
| 在公开仓库中，失败检查的运行可能是由没有写入权限的人启动的，或者 PR Steward 无法读取该运行的来源。例如，工作流在 `pull_request_target` 或 `workflow_run` 事件上运行，或者该运行由 `github-actions[bot]` 启动 | 评论 `@claude steward` |
| 该 Pull Request 启用了自动合并 | 请参阅[启用了自动合并的 bot 创建的 Pull Request](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#pull-requests-from-bots-with-auto-merge-on) |

### 短时间内打开了大量 Pull Request

如果 PR Steward 在短时间内于您组织中的大量 Pull Request 上启动，请评论 `@claude steward`。如果 `claude-pr-steward-watching` 标签仍未出现，请稍后再次评论。

## PR Steward 发布了说明原因的评论

以下表格列出了 PR Steward 在无法启动、停止或暂停时发布的评论，以及针对每条评论的处理方法。

### PR Steward 无法启动时的评论

此表给出了 PR Steward 未启动时所发布评论的后续处理步骤：

| 评论内容 | 处理方法 |
| :- | :- |
| `PR Steward didn't start: only someone with write access` | 请拥有写入权限的人添加 `claude-pr-steward-watching` 标签或评论 `@claude steward` |
| `PR Steward hasn't started: your organization has no extra usage available` | 请 Owner 在 [**Organization settings > Usage**](https://claude.ai/admin-settings/usage) 中添加使用额度或提高支出限额。如果是您请求 PR Steward 启动的，那么再次请求时它就会启动。否则，它将在下一次推送时启动。对于 bot 创建的 Pull Request，请改为评论 `@claude steward` |
| `PR Steward hasn't started: this repository has reached its monthly spend limit` | 请 Owner 提高[仓库的每月支出限额](https://code.claude.com/docs/zh-CN/code-review-costs.md#set-a-monthly-spend-limit-for-a-repository)，或等到下个月的第一天（UTC）。然后评论 `@claude steward` |
| `PR Steward hasn't started: billing for PR Steward isn't set up` | 请 Owner 或 Claude Ship 管理员选择一个已启用 PR Steward 的仓库，并将其 [**Steward** 设置更改](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#choose-when-pr-steward-starts-in-each-repository)为 **Off** 以外的其他选项。之后可以立即改回 |
| `PR Steward hasn't started: your Claude organization hasn't picked where it runs yet` | 请 Owner [为 PR Steward 选择一个环境](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#choose-the-environment-pr-steward-runs-in)，然后评论 `@claude steward` |
| `PR Steward hasn't started: it can't use the environment that your Claude organization picked for it` | 请 Owner [为 PR Steward 选择另一个环境](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#choose-the-environment-pr-steward-runs-in)，然后评论 `@claude steward` |
| `PR Steward hasn't started: the self-hosted runners it would run on need Claude Code 2.1.317 or newer` | 请负责运行您的[自托管环境](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#run-pr-steward-in-a-self-hosted-environment)的人[更新其 runner](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#pin-the-version)，然后评论 `@claude steward` |
| `Claude PR Steward couldn't start, so it isn't watching this pull request` | 添加标签或评论 `@claude steward` 以重试 |
| `Claude PR Steward couldn't start on this pull request because the setup script` | 请能够编辑 [PR Steward 运行所在环境](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#choose-the-environment-pr-steward-runs-in)的人修复其设置脚本，然后再次启动 PR Steward |
| `this repository has PR Steward enabled in more than one Claude workspace` | 请各 Owner 或 Claude Ship 管理员仅在一个 Claude 组织中保留该仓库，并将其从其他组织中移除 |

### PR Steward 在 bot 创建的 Pull Request 上发布的评论

PR Steward 会在由其他服务的 bot 创建的 Pull Request 上发布以下评论：

| 评论内容 | 处理方法 |
| :- | :- |
| `PR Steward didn't start: a bot opened this pull request` | 在默认分支上[列出该 bot](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#turn-on-pr-steward-for-a-bot)，并请 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 检查该仓库的 **Steward** 设置是否为 **On** 或 **On (including drafts)**。如果该仓库此前没有 `steward:` 块，请等待最多一小时。然后使用具有写入权限的账户评论 `@claude steward` |
| `PR Steward can't read this repository's settings for bots` | 按照评论所述修复 `.claude/skills/steward/SKILL.md` 中的 `steward:` 块。同时检查每个 bot 是否都以 `bot:renovate` 的形式书写，`bot_authors` 列表是否最多包含 20 个 bot 且不包含 `bot:claude`，以及该块中除 `bot_authors`、`max_usd_per_pr` 和 `allow_auto_merge` 之外是否没有其他键 |
| `PR Steward didn't start: it pushes commits to a pull request's branch` | PR Steward 无法从 GitHub 判断该 bot 创建了该 Pull Request 的分支或最后一次推送到该分支。有人推送到该分支后可能会出现此评论。如果您希望 PR Steward 也推送到该分支，请评论 `@claude steward` |
| `PR Steward didn't start: this pull request has auto-merge on` | 请参阅[启用了自动合并的 bot Pull Request](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#pull-requests-from-bots-with-auto-merge-on) |
| `PR Steward didn't start: it doesn't start by itself on a pull request from github-actions[bot]` | 要在该 Pull Request 上启动 PR Steward，请评论 `@claude steward` |
| `Claude PR Steward: I've used up this repository's limit for a bot's pull request, so I've stopped.` | 自行完成工作，或评论 `@claude steward` 以使用完整的[限额](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#spending-limit-for-pull-requests-from-bots)重新开始 |

### PR Steward 停止或暂停时的评论

此处按开头文字列出 PR Steward 在停止或暂停时发布的评论，以及其含义和处理方法：

| 评论内容 | 含义 | 处理方法 |
| :- | :- | :- |
| `PR Steward is paused on this pull request: this repository has reached its monthly spend limit` | PR Steward 的支出已达到[仓库的每月支出限额](https://code.claude.com/docs/zh-CN/code-review-costs.md#set-a-monthly-spend-limit-for-a-repository) | 请 Owner 提高该限额，或等到下个月的第一天（UTC）。然后向该 Pull Request 推送或在其上发表评论 |
| `Claude PR Steward: I've stopped watching this pull request because this repository has reached its monthly spend limit` | PR Steward 在自托管环境中运行，且其支出已达到[仓库的每月支出限额](https://code.claude.com/docs/zh-CN/code-review-costs.md#set-a-monthly-spend-limit-for-a-repository) | 请 Owner 提高该限额，或等到下个月的第一天（UTC）。然后按照评论所述再次启动 PR Steward |
| `PR Steward is paused on this pull request` | 如评论所述，PR Steward 工作期间使用额度已用尽，或计费设置尚未完成 | 请 Owner 添加使用额度或提高支出限额，或按照评论中的说明完成计费设置。PR Steward 将在下一次推送或评论时继续工作 |
| `Claude PR Steward stopped watching this pull request: this session's spend reached the repository's PR Steward budget` | 本次会话已达到为该仓库设置的[支出上限](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#set-pr-steward’s-spend-limits) | 自行完成剩余工作，或再次添加 `claude-pr-steward-watching` 标签以启动新会话 |
| `Claude PR Steward stopped watching this pull request because several of its requests to the model were declined` | PR Steward 已停止，以免继续发送被拒绝的请求 | 自行完成剩余工作，或按照评论中的说明（如有）再次启动 PR Steward。新会话将[照常计费](https://code.claude.com/docs/zh-CN/pr-steward.md#what-pr-steward-costs)，并且如果其请求持续被拒绝，它也可能会停止 |
| `Claude PR Steward stopped watching this pull request because your organization's PR Steward settings no longer cover it` | Owner 或 Claude Ship 管理员关闭了 PR Steward，或移除了该仓库或作者 | 请 Owner 或 Claude Ship 管理员将设置改回。改回之后，添加标签或评论 `@claude steward` |
| `Claude PR Steward stopped watching this pull request because for <N> days no person has commented or reviewed here` | 在评论给出的天数内，没有任何人发表评论或进行审查，并且除 PR Steward 外没有人推送过 | 添加标签或评论 `@claude steward` |

## Auto-fix 不可用

在 PR Steward 为您的 Pull Request 工作的仓库中，云端会话上的 **Auto-fix** 开关不可用。如果您请求对 PR Steward 正在监视的 Pull Request 进行 auto-fix，该请求将失败。在 claude.ai/code 上，显示的消息为 `PR Steward is already watching this PR.` 要在该仓库中使用 [auto-fix](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#auto-fix-pull-requests)，请为您自己关闭 PR Steward：

* **之后的 Pull Request**：将[您自己的 PR Steward 选项](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#turn-off-or-limit-pr-steward-on-all-your-pull-requests)设置为 **Off**，这将覆盖您在所有仓库中的 Pull Request
* **PR Steward 已在监视的 Pull Request**：还需[在该处停止 PR Steward](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md#start-or-stop-pr-steward-on-one-pull-request)

## 设置 PR Steward 时的消息

在您[设置 PR Steward](https://code.claude.com/docs/zh-CN/pr-steward-setup.md) 时，可能会在 [**Claude Ship**](https://claude.ai/admin-settings/claude-ship) 页面上看到以下消息：

| 您看到的情况 | 处理方法 |
| :- | :- |
| **The GitHub connector is not enabled for your organization.** | 在 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中启用该连接器 |
| 点击 **Add** 时，仓库列表中缺少某个仓库 | 前往 [**Organization settings > Git providers**](https://claude.ai/admin-settings/source-control)，在您的 GitHub 组织上安装 [Claude GitHub App](https://github.com/apps/claude)，并包含该仓库 |
| 一条消息提示您的 GitHub 账户“cannot push to that repository”，或添加该仓库“needs write access” | 关联一个可以推送的账户，或请一位可以推送的 Owner 或 Claude Ship 管理员来操作 |
| `PR Steward can't be enabled right now: billing setup is temporarily unavailable` | 几分钟后重试 |
| **PR Steward isn’t available for your organization.** | 检查[要求](https://code.claude.com/docs/zh-CN/pr-steward.md#availability)。如果 [**Runs for**](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#turn-on-pr-steward-and-add-repositories) 为 **Listed users only**，请添加一个用户名 |
| **PR Steward is on but not watching any repositories yet.** | [为仓库启用 PR Steward](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#turn-on-pr-steward-and-add-repositories) |

## 相关资源

* [在 Pull Request 上使用 PR Steward](https://code.claude.com/docs/zh-CN/pr-steward-pull-requests.md)
* [设置 PR Steward](https://code.claude.com/docs/zh-CN/pr-steward-setup.md)
* [PR Steward](https://code.claude.com/docs/zh-CN/pr-steward.md)
