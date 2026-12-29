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

# Code Review

> 使用 Code Review 捕获 GitHub Pull Request 中的错误：Claude 审查每项更改、验证其发现，并发布内联评论。适用于 Team 和 Enterprise 套餐

借助 [Code Review](https://claude.com/product/code-review)，Claude 会审查您 GitHub 仓库中的 Pull Request。多个 Agent 会结合周围代码阅读每项更改，查找逻辑错误、安全漏洞或破损的边界情况等问题。验证步骤会在报告发现之前对照代码检查这些发现。

发现以内联评论的形式出现在相关代码行上，按[严重程度](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#severity-levels)排序，并在 Pull Request 上附带检查运行。审查本身不会批准或阻止 Pull Request。如需根据审查结果设置必须由谁审批，请使用 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md) 策略文件。

![审查分为四个阶段的示意图。GitHub 上的 Pull Request 被交给多个 Agent，它们在 Anthropic 基础设施上并行搜索。验证步骤剔除误报，剩余的发现经过去重并按严重程度排序，然后审查将内联评论、摘要和检查运行发布回 GitHub。](https://mintcdn.com/claude-code/gL7ZNMqlDOLl_1GR/images/code-review-pipeline.svg?fit=max\&auto=format\&n=gL7ZNMqlDOLl_1GR\&q=85\&s=536ed72154271e9f16d87ecc91d7d854)

> [!NOTE]
>
> Code Review 使用 AI 审查代码，可能会遗漏错误、安全漏洞或其他问题。没有发现的审查并不意味着您的代码没有错误或是安全的。

要启用 Code Review，需由您 Claude 组织的 Owner 或 [Claude Ship 管理员](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)按照[设置 Code Review](https://code.claude.com/docs/zh-CN/code-review-setup.md)进行操作。如需通过其他方式获取审查，可在任何套餐上于 Claude Code 会话中运行 [`/code-review`](https://code.claude.com/docs/zh-CN/code-review-local)，或[比较所有选项](#compare-ways-to-get-a-review)。

## 可用性

在设置 Code Review 之前，请检查以下要求：

* **套餐**：[Team 和 Enterprise](https://code.claude.com/docs/zh-CN/feature-availability.md)
* **代码托管平台**：托管在 GitHub 上的仓库，包括 [GitHub Enterprise Server](https://code.claude.com/docs/zh-CN/github-enterprise-server.md) 和启用数据驻留的 GitHub Enterprise Cloud。对于数据驻留，请让 Owner 按照 [GitHub Enterprise Server 管理员设置](https://code.claude.com/docs/zh-CN/github-enterprise-server.md#admin-setup)操作，并输入您企业的 `ghe.com` 主机名。
* **数据保留**：对于启用了 [Zero Data Retention](https://code.claude.com/docs/zh-CN/zero-data-retention.md) 或应用了 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)的组织，Code Review 不可用，且不在 Anthropic 的业务伙伴协议（BAA）涵盖范围内。
* **加密密钥**：对于使用客户管理加密密钥（CMEK）的组织，Code Review 暂不可用。
* **云提供商**：即使您的开发人员通过 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry 使用 Claude Code，您也需要一个使用上述套餐之一的 Claude 组织

## 设置和使用 Code Review

根据您需要完成的操作选择相应页面：

> [card] [设置 Code Review](https://code.claude.com/docs/zh-CN/code-review-setup.md)
>
> 检查要求、安装 Claude GitHub App，并选择仓库、审查级别以及审查的运行时机

> [card] [自定义 Code Review](https://code.claude.com/docs/zh-CN/code-review-customize.md)
>
> 通过仓库中的 `REVIEW.md` 和 `CLAUDE.md` 文件调整标记的内容

> [card] [在 Pull Request 上阅读和请求审查](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md)
>
> 阅读发现及其严重程度，并通过评论请求再次审查

> [card] [Code Review 故障排除](https://code.claude.com/docs/zh-CN/code-review-troubleshooting.md)
>
> 修复未启动、失败或因预算而被跳过的审查

> [card] [Code Review 成本和使用情况](https://code.claude.com/docs/zh-CN/code-review-costs.md)
>
> 了解审查的计费方式、估算支出、设置每月支出上限并跟踪审查活动

## 审查工作原理

默认情况下，Code Review 专注于正确性：会破坏生产的错误。要更改其标记的内容，请[向仓库添加指导文件](https://code.claude.com/docs/zh-CN/code-review-customize.md)。

审查在 Anthropic 基础设施上分四个阶段运行：

1. **查找**：多个 Agent 并行检查 diff 和周围代码。
2. **验证**：验证步骤对照代码检查候选发现，并过滤掉误报。
3. **排序**：剩余的发现经过去重并按严重程度排序。
4. **发布**：审查将其结果发布到 Pull Request 上。

每次审查都会在 Pull Request 上留下以下内容：

* **发现的问题**：在受影响的行上添加内联评论，并在审查正文中提供摘要
* **检查运行**：名为 **Claude Code Review**，其[详细信息](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#check-run-output)中列出了各项发现
* **代替发现的说明**：当检查运行的标题显示 **Code review found no issues** 时发布

Code Review 会选择运行审查所用的 Claude 模型，其管理设置中不提供模型选择。要让审查更深入或更轻量，请更改[审查级别](#review-levels)。

启用 Code Review 后，Owner 可以更改每个仓库关于[审查运行时机](https://code.claude.com/docs/zh-CN/code-review-setup.md#set-when-reviews-run)的设置。无论设置了哪个选项，对仓库具有写入权限的人员都可以在 Pull Request 上评论 `@claude review` 来[启动审查](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#comment-commands)。

### 审查级别

审查级别决定每次审查的深入程度，审查越深入，成本越高：

* **Quick**：较轻量的检查。速度最快，成本最低。
* **Standard**：在深度、速度和成本之间取得平衡。默认级别。
* **Deep**：最深入的检查。耗时最长，成本最高。

Owner 或 Claude Ship 管理员[为组织选择一个级别](https://code.claude.com/docs/zh-CN/code-review-setup.md#set-the-default-review-level)。他们可以为单个仓库覆盖该级别，例如为常规代码库使用 Quick，为关键代码库使用 Deep。有关影响每次审查成本的其他因素，请参阅 [Code Review 成本和使用情况](https://code.claude.com/docs/zh-CN/code-review-costs.md)。

### 审查可以访问的内容

审查通过 Owner 或 Claude Ship 管理员[在设置期间安装](https://code.claude.com/docs/zh-CN/code-review-setup.md#turn-on-code-review)的 Claude GitHub App 访问您的仓库：

* **运行位置**：在 Anthropic 基础设施上的托管环境中运行。审查不会在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中运行。
* **读取和写入的内容**：在审查过程中，对仓库的访问是只读的，审查不会推送提交。在 Pull Request 上，它会发布评论和[检查运行](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#check-run-output)，解决自己之前的评论线程，并可以用 👀 回应评论命令。该应用本身拥有由其他 Claude 功能共享的[更广泛的权限集](https://code.claude.com/docs/zh-CN/github-actions.md#github-app-permissions)。
* **检查代码的方式**：审查通过阅读 diff 和周围代码进行，不会构建或运行您的代码。

### 谁可以控制审查

* **谁可以启动审查**：在自动运行审查的仓库中，打开 Pull Request 或向其推送都可以启动审查，[草稿和 fork 除外](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#review-drafts-and-pull-requests-from-forks)。在某些推送之后，Code Review 会改为[保留之前的结果](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#when-a-push-keeps-the-earlier-result)。只有对仓库具有写入权限的人员才能通过[评论命令](https://code.claude.com/docs/zh-CN/code-review-pull-requests.md#comment-commands)启动审查。
* **遵循哪些指令**：来自基础分支或默认分支的 `REVIEW.md`，[绝不会来自 Pull Request 自身的更改](https://code.claude.com/docs/zh-CN/code-review-customize.md#which-branch-review-md-is-read-from)。

## 比较获取审查的方式

下表按启动审查的方式、运行位置以及谁可以使用，对获取审查的各种方式进行了比较：

| 选项 | 启动审查的方式 | 运行位置 | 谁可以使用 |
| :- | :- | :- | :- |
| [Code Review](#how-reviews-work) | Pull Request 活动（取决于仓库的设置）或 `@claude review` 评论 | Anthropic 基础设施 | 拥有 GitHub 仓库、使用 Team 或 Enterprise 套餐的组织，在 Owner 或 Claude Ship 管理员启用后即可使用 |
| [`/code-review`](https://code.claude.com/docs/zh-CN/code-review-local) | 您在自己的分支上运行该命令 | 您的 Claude Code 会话 | 任何人，任何套餐 |
| [Ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md) | 您从 Claude Code 启动 | 云沙箱 | 需要使用 claude.ai 账户登录。有关可用性，请参阅 [Ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md) |
| 在您自己的 CI 中运行 Claude，使用 [GitHub Actions](https://code.claude.com/docs/zh-CN/github-actions.md) 或 [GitLab CI/CD](https://code.claude.com/docs/zh-CN/gitlab-ci-cd.md) | 您的流水线事件，例如每个 Pull Request 或 merge request | 您自己的 CI 运行器 | 在 GitHub 或 GitLab 上拥有 Claude API 密钥或云提供商凭据的任何人 |
| 您自己的审查器，作为[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)或 [skill](https://code.claude.com/docs/zh-CN/skills.md) | 您或 Claude 在会话中调用它 | 您运行 Claude Code 的任何位置 | 任何编写了审查器的人 |

## 相关资源

* [GitHub Enterprise Server](https://code.claude.com/docs/zh-CN/github-enterprise-server.md)：在自托管 GitHub 实例上使用 Code Review
* [GitHub App 权限](https://code.claude.com/docs/zh-CN/github-actions.md#github-app-permissions)：Claude GitHub App 请求的完整权限集
* [How Anthropic secures its AI-native software development lifecycle](https://claude.com/blog/how-anthropic-secures-its-ai-native-software-development-lifecycle)：自动化审查如何作为 Anthropic 安全开发流程的一个层级
