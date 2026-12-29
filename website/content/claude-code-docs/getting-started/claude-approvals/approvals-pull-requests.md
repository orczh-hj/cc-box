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

# 在 Pull Request 上使用 Claude Approvals

> 了解 Claude Approvals 检查标题的含义及后续操作，使用评论命令，并处理来自 Claude 和来自 fork 的 Pull Request

在启用了 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md) 的地方，它会向其评估的 Pull Request 添加一个名为 **Claude Approvals** 的检查。该检查依据仓库中的[策略文件](https://code.claude.com/docs/zh-CN/approvals-policy.md)，报告还有谁需要批准该 Pull Request。如果您的仓库将该检查设为必需，GitHub 可以在检查通过之前阻止合并。如果您的 Pull Request 没有该检查（例如因为它是草稿），请参阅[未出现 Claude Approvals 检查](https://code.claude.com/docs/zh-CN/approvals-troubleshooting.md#no-claude-approvals-check-appeared)。

## 让您的 Pull Request 通过 Claude Approvals

Approvals 会在推送或批准等事件发生后评估您的 Pull Request。它在 Pull Request 上的两个位置报告结果：

* **Claude Approvals 检查**：位于 **Conversation** 标签页底部的检查列表中。其名称旁边的文本称为标题，给出审批状态，例如 **Waiting on human review from any person (1/2)**
* **Claude 的评论**：位于对话中，说明得出该结果的原因。结果变化时，Approvals 会编辑同一条评论，因此它始终保留在首次出现的位置

要让检查通过：

1. **阅读审批状态**：检查的标题说明了您的 Pull Request 当前所处的状态，例如还有谁需要批准
2. **按照状态的要求操作**：[查找该标题](#find-your-approval-status-and-what-to-do-next)以了解需要做什么。例如，请具有写入权限的人批准、修复 Code Review 发布的问题，或等待审查完成
3. **再次阅读状态**：标题可能会在下一次评估时发生变化，例如有人批准或您推送时。在一次更改了 diff 的推送之后，[之前的批准可能不再计入](https://code.claude.com/docs/zh-CN/approvals-policy.md#earlier-approvals-after-a-new-push)
4. **合并**：检查通过后，按照仓库的 GitHub 规则允许的方式合并。在策略允许的情况下，Claude 也可以发布一条批准审查

## 查找您的审批状态及后续操作

**Claude Approvals** 检查在其标题（即检查列表中其名称旁边的文本）中给出 Pull Request 的审批状态。在下列表格中查找您的检查标题，以了解其含义及后续操作。

对于任何其他标题，请打开 **Claude Approvals** 检查的摘要，其中会给出原因和下一步操作。要查找谁在维护策略文件 `.claude/approvals.yml`，请查看在默认分支上最后一次更改该文件的人。

### Approvals 等待人员操作

出现以下标题时，Approvals 正在等待某个人。在观察模式之外，GitHub 会将 **Claude Approvals** 检查列在待处理检查中，并标记为 **Action required**。

| 标题 | 操作 |
| :- | :- |
| **Waiting on human review from any person (1/2)** | 请具有写入权限的人批准。数字分别表示目前已计入的批准数和策略要求的批准数，并且作者通常已经[计为其中一个](https://code.claude.com/docs/zh-CN/approvals-policy.md#whether-a-pull-request’s-author-counts)。标题可能省略 "from any person"，也可能列出某条规则要求的人员或团队名称。如果标题列出了人员或团队而没有 "any person"，则数字仅计入他们的批准 |
| **Claude's approval still stands; dismiss it** | [驳回 Claude 的审查](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/dismissing-a-pull-request-review)，或请有权在该分支上驳回审查的人操作。GitHub 未允许 Approvals 驳回该审查 |

如需减少 **Claude's approval still stands; dismiss it** 出现的频率，请让仓库管理员启用 [**Dismiss stale pull request approvals when new commits are pushed**](https://code.claude.com/docs/zh-CN/approvals-github-rules.md#required-reviews-and-codeowners)。启用后，GitHub 会在大多数推送时撤销所有人此前的审批，因此审阅者可能需要[再次批准](https://code.claude.com/docs/zh-CN/approvals-policy.md#earlier-approvals-after-a-new-push)。

### Approvals 等待 Code Review 或分类器

出现以下标题时，Approvals 需要 [Code Review](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md) 或[分类器](https://code.claude.com/docs/zh-CN/approvals-classifiers.md)给出回复：

| 标题 | 操作 |
| :- | :- |
| **Waiting for Code Review**、**Waiting for repo/change\_risk**、**Waiting for classifiers** | 等待结果 |
| **A classifier had no result**、**A classifier has not run**，或以某个名称代替 "A classifier"，如 **repo/change\_risk has not run** | [重新运行 Claude Approvals 检查](#comment-commands-for-approvals)。请参阅[没有回复时规则看到的内容](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#what-a-rule-sees-when-a-classifier-run-gives-no-answer) |

### 规则或策略文件阻止 Approvals 通过

出现以下标题时，表示有规则阻止该 Pull Request，或策略需要修复：

| 标题 | 操作 |
| :- | :- |
| **Held by Code Review's findings** | 修复 Code Review 在 Pull Request 上发布的发现，然后推送。如果策略的 [`findings`](https://code.claude.com/docs/zh-CN/approvals-policy#findings) 列表中列出了您，您可以解决这些发现的讨论线程。如果在您解决这些线程后 **Claude Approvals** 检查仍处于挂起状态，请推送修复 |
| **Held by** 加上引号中的规则用途、**Held by a policy rule** | 询问策略文件的维护者，检查摘要中的规则需要什么，然后推送修复 |
| **No rule applies to** 加上引号中的文件名、**No rule applies to a changed file** | 请策略文件的维护者添加一条不带 `if` 且覆盖该文件的规则。该规则合并后，重新运行检查 |
| **This change breaks a policy file**、**Default branch policy file cannot be used** | [修复策略文件](https://code.claude.com/docs/zh-CN/approvals-troubleshooting.md#fix-a-policy-file-that-approvals-refuses) |

在您推送修复后，来自较早提交的失败 Code Review 仍可能阻止该检查。如果没有开始新的审查，请发布一条仅包含 [`@claude review`](https://code.claude.com/docs/zh-CN/code-review-pull-requests#comment-commands) 的新评论，这需要写入权限。

### Approvals 已通过或未运行

出现以下标题时，Approvals 已通过或未评估该 Pull Request：

| 标题 | 操作 |
| :- | :- |
| **Passed; no approval from Claude** | 如果 GitHub 要求批准，请找人批准 |
| **Nothing ran, not blocking: no file is covered** | 如果应有人审查该 Pull Request 更改的文件，请让[策略文件](https://code.claude.com/docs/zh-CN/approvals-policy.md)的维护者覆盖这些文件 |
| **Observe mode ended: not evaluated yet** | 推送一个提交或[重新运行 Claude Approvals 检查](#comment-commands-for-approvals)。如果检查通过，启用了自动合并的 Pull Request 可以立即合并 |

如果您看到 **Passed; no approval from Claude**，请检查是否存在以下等原因：

* 某条规则设置为 `claude: comments`
* 某个已更改的文件没有规则，或者是[符号链接、子模块指针或 `.gitattributes` 文件](https://code.claude.com/docs/zh-CN/approvals-policy#protected-files)
* Pull Request 由 `claude[bot]` 打开，除非已安装并关联 [Claude Approvals GitHub App](#pull-requests-that-claude-opens)

## 观察模式下的 Approvals

在观察模式下，**Claude Approvals** 检查以中性结果结束（GitHub 将其视为通过），其标题以 **(observe mode)** 开头。

在以下等情况中，检查可能会等待、失败、被暂扣或不出现：

| 情况 | 检查的行为 |
| :- | :- |
| Pull Request 更改了策略文件或分类器文件 | 它可能会等待一个人（可以是作者）。如果更改破坏了其中某个文件，检查将失败 |
| 默认分支的策略文件无法使用 | 在您[修复策略文件](https://code.claude.com/docs/zh-CN/approvals-troubleshooting.md#fix-a-policy-file-that-approvals-refuses)之前，检查会失败 |
| 标题显示 Withheld | Approvals 暂缓了一项已通过的检查，例如因为另一个处于打开状态的 Pull Request 具有相同的最新提交。请阅读该检查的摘要，了解如何解除此状态 |
| Pull Request 的目标分支不是默认分支 | 不会出现检查，除非该 Pull Request 更改了策略文件或分类器文件 |

## Approvals 的评论命令

要使用命令，请将其作为新评论发布在 Pull Request 上。您需要具有仓库的写入权限。如果您的评论收到 😕 反应，表示该命令未被完整执行。

| 命令 | 作用 |
| :- | :- |
| `@claude approvals rerun` | 再次评估最新提交。分类器可能会再次运行并产生费用。请将其单独放在评论的第一行。在来自 fork 的 Pull Request 上，[请先阅读更改，然后添加最新提交的完整 SHA，并使其成为评论的唯一文本](#pull-requests-from-forks-and-outside-contributors) |
| `@claude approvals rerun <classifier>` | 可以[重新运行单个分类器](#rerun-one-classifier)。每次运行都会产生费用 |
| `@claude approve` | 对于 **Claude Approvals** 检查，可以计为您对最新提交的批准。要指定某个提交，请添加其完整 SHA，来自 fork 的 Pull Request 必须这样做。请使其成为评论的唯一文本 |
| `@claude approvals resolve <ids>` | 如果策略的 [`findings`](https://code.claude.com/docs/zh-CN/approvals-policy#findings) 列表中包含您，可以关闭具有这些 ID 的问题。请将其单独放在第一行，并附上一到八个问题 ID，例如 `f-1a2b3c4d` |

Approvals 也可以响应来自 GitHub App 机器人账户的 `@claude approvals rerun`。该评论会启动一次评估，其中分类器可能会运行并产生费用，并且不会为 [fork 的提交](#pull-requests-from-forks-and-outside-contributors)作担保。

当检查摘要说明您[不计为一个批准](https://code.claude.com/docs/zh-CN/approvals-policy.md#whether-a-pull-request’s-author-counts)时，请在您自己的 Pull Request 上评论 `@claude approve`。要撤回该批准，请编辑或删除您的每条 `@claude approve` 评论。Approvals 不会将已编辑的评论计为批准，因此要再次批准，请发布一条新评论。

### 重新运行单个分类器

您可以重新运行策略所使用的 [Code Review](https://code.claude.com/docs/zh-CN/code-review.md) 或[自定义分类器](https://code.claude.com/docs/zh-CN/approvals-classifiers.md)。请在处于[观察模式](#approvals-in-observe-mode)之外的非草稿 Pull Request 上评论 `@claude approvals rerun <classifier>`。在来自 fork 的 Pull Request 上，请[先为最新提交作担保](#pull-requests-from-forks-and-outside-contributors)。请将该命令单独放在评论的第一行，如以下示例所示：

* **Code Review**：`@claude approvals rerun claude/code_review`
* **自定义分类器**：`@claude approvals rerun repo/change_risk`

一条评论可能会启动多次运行，例如当多个子目录中的 `.claude/classifiers/` 文件夹各自定义了您所指定的分类器时。每次运行都会产生费用。在新答案到达之前，分类器之前的答案仍可能生效，因此 **Claude Approvals** 检查已通过的 Pull Request 可能会在重新运行完成之前被合并。

在[对同一 diff 给出三次答案](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#when-a-classifier-runs)之后，当您重新运行自定义分类器时，它通常会重复其上一次的答案。要让它再次运行，请推送一个会改变 diff 的提交。

## 来自 Claude、fork 和外部贡献者的 Pull Request

在 Claude 能够批准由 `claude[bot]` 创建的 Pull Request 之前，您需要第二个 GitHub App。来自 fork 的 Pull Request，或来自没有写入权限的人员的 Pull Request，可能需要维护者处理。

### Claude 打开的 Pull Request

在您添加第二个 GitHub App 之前，由 `claude[bot]` 打开的 Pull Request 上的 **Claude Approvals** 检查可能会以标题 **Passed; no approval from Claude** 通过。

要让 Claude 批准这些 Pull Request，请添加第二个应用：

1. **安装**：请您的 GitHub 组织的所有者在该仓库上安装 [Claude Approvals GitHub App](https://github.com/apps/claude-approvals/installations/new)。
2. **关联**：请一位同时也是该 GitHub 组织所有者的 Owner 或 [Claude Ship 管理员](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)[将该应用关联到您的 Claude 组织](https://claude.ai/settings/claude-approvals/github/finish)。如果他们无法完成关联，请联系 [Anthropic 支持](https://support.claude.com)。

然后，在由 `claude[bot]` 打开的未关闭 Pull Request 上[重新运行检查](#comment-commands-for-approvals)。请保持必需检查的来源不变，因为 [Claude GitHub App](https://github.com/apps/claude) 仍会报告该检查。

### 来自 fork 和外部贡献者的 Pull Request

在来自 fork 的 Pull Request 上，Approvals 可能会等待维护者（即具有写入权限的人）：

* **在维护者为某个提交作担保之前**：任何分类器的回复都不计入，包括 Code Review 的回复。如果某条规则依赖于分类器，**Claude Approvals** 检查的标题可能显示为 **No classifier result counts on this commit**。
* **为提交担保**：在观察模式之外，如果您拥有写入权限，请先审阅该变更。然后发表评论 `@claude approvals rerun`，后跟最新提交的完整 SHA，作为该评论的唯一文本。之后分类器即可针对该提交运行。如果省略 SHA，该命令可能会覆盖您发表评论时的最新提交。
* **通过需要等待维护者**：这适用于观察模式之外、且有规则覆盖某个已更改文件的情况。在来自 fork 的 Pull Request 上，或在由没有写入权限的人打开的 Pull Request 上，只有在打开者以外的一位维护者批准之后，检查才能通过，这与作担保是分开的
* **带有 `"!pr/authors"` 的规则**：不是[已知作者](https://code.claude.com/docs/zh-CN/approvals-policy.md#whether-a-pull-request’s-author-counts)的维护者可以通过批准来填补排除作者的席位。如果检查的标题显示为 **Cannot tell who wrote this change**，请按照检查摘要中的步骤操作

## 相关资源

* [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md)：什么是策略以及它会影响什么
* [Claude Approvals 故障排除](https://code.claude.com/docs/zh-CN/approvals-troubleshooting.md)：未出现检查或检查未通过时
* [Claude Approvals 策略文件参考](https://code.claude.com/docs/zh-CN/approvals-policy.md)：检查摘要中提到的键
