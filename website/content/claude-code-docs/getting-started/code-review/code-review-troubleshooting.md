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

# Code Review 故障排除

> 修复未启动、失败或因预算原因被跳过的 Code Review，查找缺失的发现项，并解决设置和 `REVIEW.md` 问题。

要对 Pull Request 上的 [Code Review](https://code.claude.com/docs/zh-CN/code-review.md) 进行故障排除，请先查看 **Claude Code Review** 检查运行。它的标题会说明审查进行到了哪一步。

## 查看审查进行到了哪一步

下表列出了您的 Pull Request 上 **Claude Code Review** 检查运行的常见标题的含义，以及相应的处理方法：

| 检查运行标题 | 含义 | 处理方法 |
| :- | :- | :- |
| **Code review queued...** 或 **Code review in progress...** | 审查正在等待开始或正在运行 | 等待标题变化 |
| **Code review found no issues** | 审查已完成，未发布任何发现项 | 如果该 Pull Request 之前有过审查，请在审查正文中查看[审查未包含的发现项](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#what-a-later-review-covers)的数量 |
| 表示发现了问题的标题 | 审查已完成并有发现项 | 如果在 diff 上看不到这些发现项，请参阅[查找未显示为内联评论的问题](#find-issues-that-aren’t-showing-as-inline-comments) |
| **Code review skipped — no new changes** | 在您最新的推送之后，Code Review 保留了之前审查的结果 | 如果仍想获得审查，请评论 `@claude review` |
| **Code review skipped: PR Steward's own push** | 该推送未被审查，因为您的组织选择了[跳过对 PR Steward 推送的 Code Review](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#skip-code-review-on-pr-steward’s-pushes) | 如果仍想获得审查，请评论 `@claude review` |
| **Code review not repeated — earlier findings still open** | 在您最新的推送之后，Code Review 保留了之前审查的结果，且该审查中的 Important 发现项仍未解决 | 推送修复；如果仍想获得审查，请评论 `@claude review`。请参阅[推送保留之前结果的情况](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#when-a-push-keeps-the-earlier-result) |
| **Code review failed** 或 **Code review timed out** | 审查未完成 | 要重新运行，请参阅[重新触发失败或超时的审查](#retrigger-a-failed-or-timed-out-review) |
| **Code review not run: no policy rule uses it** | 由于仓库的 Claude Approvals 策略，自动审查未运行 | 请参阅[Code review not run: no policy rule uses it](#code-review-not-run-no-policy-rule-uses-it) |
| **Code review declined** | 审查未运行 | 阅读检查运行的摘要。如果其中提到预算或支出限额，请参阅[审查未运行且 PR 显示预算消息](#review-didn’t-run-and-the-pr-shows-a-budget-message) |
| 没有检查运行 | 没有启动任何审查 | 评论 `@claude review`。如果之后仍未出现检查运行，请参阅[评论命令未启动审查](#a-comment-command-didn’t-start-a-review) |

## 审查未启动

当未出现 **Claude Code Review** 检查运行，或 Claude 发布评论称审查已被跳过时，请参考以下情况。其中一种情况涉及标题表明未运行任何审查的检查运行。

### 评论命令未启动审查

在您评论 `@claude review` 后，请在 Pull Request 上查找标题为 **Code review queued...** 或 **Code review in progress...** 的 **Claude Code Review** 检查运行。您的评论上出现 👀 表情回应并不能确认审查即将进行。如果没有出现检查运行，请逐一排查以下原因：

* **此仓库未启用 Code Review**：请让 Owner 或 [Claude Ship 管理员](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)[添加该仓库](https://code.claude.com/docs/zh-CN/code-review-setup.md#add-more-repositories)。如果某个 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md) 策略会读取 Claude 的审查，那么仅包含 `@claude review` 的新评论仍可启动审查。
* **评论不满足某个条件**：如果您将命令放在了内联评论、审查正文或编辑后的评论中，请在一条新的顶层评论开头重新发布该命令。有关其他要求，请参阅[评论命令的条件](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#comment-commands)。
* **您没有写入权限**：您需要拥有该仓库的 write、maintain 或 admin 权限；对于来自 fork 的 Pull Request，起作用的是基础仓库上的权限。除非该 Pull Request 是您自己的，否则 Claude 可能会回复一条[提示](https://code.claude.com/docs/zh-CN/code-review-setup.md#turn-tip-comments-on-or-off)："No review was started: manual reviews can only be requested by someone with write access to this repository."。请让具有写入权限的人来发表评论。
* **预算已用尽**：Claude 会发布一条以 "⚠️ Code review skipped" 开头的评论。请参阅[审查未运行且 PR 显示预算消息](#review-didn’t-run-and-the-pr-shows-a-budget-message)。

### Code review not run: no policy rule uses it

**Claude Code Review** 检查上的这个标题表示该仓库有一个 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md) 策略文件，并且该策略不要求对此 Pull Request 进行审查。如果仍想获得审查，请在 Pull Request 上评论 `@claude review`。如需恢复自动审查，请[在一个具有 `verdict` 且匹配已更改文件的规则中指定 Code Review](https://code.claude.com/docs/zh-CN/approvals-policy#advisory)。

### 审查未运行且 PR 显示预算消息

当您组织的预算不足以支付一次审查时，Code Review 会跳过该审查，Claude 会在 Pull Request 上发布一条以 "⚠️ Code review skipped" 开头的评论。在其中某些情况下，还会出现标题为 **Code review declined** 的检查运行。

评论的措辞会告诉您审查被跳过的原因：

* **"has reached its monthly code review spending cap"**：已达到 [Code Review 的每月支出限额](https://code.claude.com/docs/zh-CN/code-review-costs.md#limit-your-spend)。审查将在下一个计费周期开始时恢复。如需更早恢复，请让 Owner 提高该限额。
* **"monthly spend limit for this repository is used up"**：[该仓库的每月支出限额](https://code.claude.com/docs/zh-CN/code-review-costs.md#set-a-monthly-spend-limit-for-a-repository)剩余部分不足以支付另一次审查。请让 Owner 提高该限额，或等待支出在每月第一天（UTC）重置。
* **"has no extra usage available to pay for this review"**：您组织的[使用额度](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans)余额已用完，或已达到其总体每月支出限额。请让 Owner [添加使用额度或提高该限额](https://code.claude.com/docs/zh-CN/code-review-costs.md#limit-your-spend)。
* **"is too low to start another review"**：剩余的预算或余额低于一次审查的预计费用。请让 Owner [提高限额或添加使用额度](https://code.claude.com/docs/zh-CN/code-review-costs.md#limit-your-spend)。

预算恢复后，在 Pull Request 上评论 `@claude review` 即可获得之前被跳过的审查。[评论命令的条件](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#comment-commands)同样适用，因此评论者需要拥有写入权限。

## 重新触发失败或超时的审查

如果检查运行的摘要显示 "The review session was interrupted before it could finish. A new review of this commit has been queued automatically."，请等待新的审查。

否则，当检查运行的标题为 **Code review failed** 或 **Code review timed out** 时，请通过评论或重新运行来再次运行审查：

* **评论 `@claude review`**：将其作为顶层评论发布在 Pull Request 上。
* **点击 Re-run**：如果该 Pull Request 不是[来自 fork](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#review-drafts-and-pull-requests-from-forks)，请在 GitHub 的 **Checks** 标签页中点击 **Claude Code Review** 检查上的 **Re-run**。

## 查找未显示为内联评论的问题

如果检查运行标题表示发现了问题，但您在 diff 上看不到内联审查评论，请查看以下其他展示发现项的位置：

* **检查运行表格**：打开 **Checks** 标签页并选择 **Claude Code Review**。严重程度表会列出发现项及其文件、行号和摘要，其中包括内联评论被 GitHub 拒绝的发现项。
* **Files changed 注释**：打开 PR 上的 **Files changed** 标签页。有行号但未作为内联评论发布的发现项会以注释的形式显示在相关行上。
* **整个文件的评论**：打开 PR 上的 **Conversation** 标签页，查找 Claude 针对整个文件发布的评论
* **审查正文**：在 **Conversation** 标签页中，查找 Claude 审查中的 **Additional findings** 标题

## 检查运行提到 REVIEW\.md

检查运行可能携带的关于 `REVIEW.md` 的消息中，有以下四条：

* **"This review applied the repository's review instructions (REVIEW\.md) from its default branch, which is not protected against direct pushes."**：该审查仅读取了根目录下的文件。请参阅[从哪个分支读取 REVIEW.md](https://code.claude.com/docs/zh-CN/code-review-customize.md#which-branch-review-md-is-read-from)，了解保护该分支会带来哪些变化。
* **"were not applied to this review: branch protection could not be confirmed"**：该审查跳过了所有 `REVIEW.md`。
* **"they link to a file this pull request modifies, or carry more links than the review checks"**：该审查跳过了根目录下的 `REVIEW.md`，或跳过了消息中给出数量的子目录 `REVIEW.md` 文件。请针对以下每种原因检查被跳过的文件。对于根目录下的 `REVIEW.md`，还需检查[它所包含的文件](https://code.claude.com/docs/zh-CN/code-review-customize.md#include-other-files-in-review-md)：
  * **链接过多**：文件包含超过 64 个 Markdown 链接。请将链接削减至 [64 个或更少](https://code.claude.com/docs/zh-CN/code-review-customize.md#include-other-files-in-review-md)。
  * **审查无法解析的链接**：文件中有格式错误的 Markdown 链接。请修复或删除该链接。
  * **指向已更改文件的链接**：文件链接到此 Pull Request 更改的文件或文件夹，且审查无法仅排除包含该链接的行。请直接在 `REVIEW.md` 中编写该规则。
* **"include line(s) in the root REVIEW\.md were skipped on this review"**：根目录下的 `REVIEW.md` 已应用，但这些行所指定的文件未被应用。请查看[在 REVIEW.md 中包含其他文件](https://code.claude.com/docs/zh-CN/code-review-customize.md#include-other-files-in-review-md)下的列表；对于 skill，还需查看[包含 skill 文件](https://code.claude.com/docs/zh-CN/code-review-customize.md#include-a-skill-file)下的列表。

## 设置问题

以下情况会在 Owner 或 Claude Ship 管理员[设置 Code Review](https://code.claude.com/docs/zh-CN/code-review-setup.md) 时出现。

### 仓库未在 Add a repository 中列出

请先按名称搜索仓库，因为对话框只会加载长列表中的一部分。只有当 Claude GitHub App 可以访问某个仓库时，对话框才会列出该仓库。点击 **Install GitHub App** 并授予该应用访问该仓库的权限。当未列出任何仓库时，**Install GitHub App** 是对话框中的一个按钮。否则，它位于对话框的 GitHub 组织筛选菜单底部。

### 测试 Pull Request 上没有出现检查运行

在 [**Organization settings > Claude Ship**](https://claude.ai/admin-settings/claude-ship#code-review) 中，确认 **Review** 下的开关已开启，并且该仓库已列在 **Repositories** 下。同时确认 Claude GitHub App 可以访问该仓库。在启用了自动审查的仓库中，将草稿 Pull Request 标记为可供审查。在设置为 **Manual (@claude review)** 的仓库中，评论 `@claude review` 以启动首次审查。

## 相关资源

* [在 Pull Request 上阅读和请求审查](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md)：发现项和检查运行的含义，以及评论命令
* [设置 Code Review](https://code.claude.com/docs/zh-CN/code-review-setup.md)：供 Owner 和 Claude Ship 管理员使用，启用 Code Review 并管理仓库
* [Code Review 费用和使用情况](https://code.claude.com/docs/zh-CN/code-review-costs.md)：预算消息背后的支出限额
* [自定义 Code Review](https://code.claude.com/docs/zh-CN/code-review-customize.md)：审查读取的是哪一份 `REVIEW.md`
