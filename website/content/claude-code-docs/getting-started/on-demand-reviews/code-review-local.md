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

# 使用 /code-review 在本地审查

> 在 Claude Code 会话中运行 `/code-review`，查找分支变更中的 bug，将审查指向 Pull Request 或路径，并让 Claude 应用修复。

`/code-review` 是一个在 Claude Code 输入框中输入的命令，在您正在工作的会话中运行。Claude 会审查您分支上的变更，查找正确性 bug，并在对话中报告发现的问题。

该命令适用于任何套餐。审查在您自己的会话中运行，因此与会话中的其他部分一样，计入您套餐的用量或 API 计费。

> [!NOTE]
>
> 如需在 GitHub 上自动审查仓库中的每个 Pull Request，请参阅 [Code Review](https://code.claude.com/docs/zh-CN/code-review.md)，这是一项由 Owner 或 [Claude Ship 管理员](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)启用的托管服务。

`/review` 是 `/code-review` 的别名。

**1. 运行 /code-review**

运行命令：

```text theme={null}
/code-review
```

不指定目标时，审查涵盖当前分支上的变更。如需将审查指向 Pull Request、其他分支、路径或提交范围，请参阅[选择审查内容](#choose-what-to-review)。

您还可以添加标志：

* `--fix`：在审查后还要求 Claude 将发现的问题修复应用到您的工作树。其编辑会经过您的[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)。
* `--comment`：将发现的问题以行内评论形式发布到 GitHub Pull Request 上，或以单条备注形式发布到 [GitLab merge request](#post-findings-to-a-gitlab-merge-request)上

**2. 继续工作**

在终端会话中，审查作为后台[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)运行，拥有自己的上下文窗口，因此不会占满您的对话。审查完成后，发现的问题会出现在您的对话中。

**3. 处理发现的问题**

让 Claude 修复审查发现的问题。使用 `--fix` 或 `--comment` 时，Claude 会在审查过程中应用或发布发现的问题，系统可能会请您批准其编辑。

## 选择审查内容

如需审查当前分支以外的内容，请在 effort 级别和任何标志之后输入目标。Claude 会将该文本作为审查目标接收。目标可以是 Pull Request 编号、分支名称、文件路径或 Git 修订范围。

下表列出了常见目标对应的输入内容：

| 审查目标 | 输入 |
| :- | :- |
| 当前分支和未提交的变更 | `/code-review` |
| 最近 15 个提交 | `/code-review HEAD~15..HEAD` |
| 一个分支相对于另一个分支 | `/code-review main...my-feature` |
| 单个提交，其中 `abc1234` 是该提交的哈希值 | `/code-review abc1234^..abc1234` |
| 按编号指定的 Pull Request | `/code-review 1234` |
| 文件或目录路径 | `/code-review src/auth` |

不指定目标时，`/code-review` 会审查您的分支领先于 `origin` 远程默认分支的提交，以及对已跟踪文件的未提交变更。以下情况会改变其审查的提交范围：

* **使用 Graphite 或 git-town 堆叠的分支**：Claude Code v2.1.347 或更高版本在检测到堆叠时会与父分支进行比较。
* **其他任何情况下，使用 Claude Opus 5 且 [effort](#tune-effort-and-arguments) 为 `medium` 或 `high` 时**：审查会与您分支的上游进行比较，因此会跳过您已推送到上游的提交。如需审查整个分支，请传入 `main...my-feature` 之类的目标。

使用 `ultra` 时，Claude Code 会以不同方式解读目标，详见 [effort 级别和标志之后的文本](#text-after-the-effort-level-and-flags)。

## 审查读取和编辑的内容

在运行审查之前，尤其是使用 `--fix` 时，请检查以下内容：

* **编辑**：不使用 `--fix` 时，审查的指令仅要求 Claude 提供报告。使用 `--fix` 时，还会要求它将发现的问题修复应用到您的工作树。无论哪种情况，任何编辑都会经过您的权限模式。
* **回退**：后台审查在会话的[检查点](https://code.claude.com/docs/zh-CN/checkpointing.md#subagent-edits-not-restored)之外应用其 `--fix` 编辑。在此之后，`/rewind` 只会恢复 Claude 此前已在您的对话中编辑过的文件。审查对其他文件的编辑会保留，因此请使用 git 撤销这些编辑。当审查[在前台运行](#run-in-the-foreground)时，它会在您自己的轮次中编辑工作树，因此 `/rewind` 会照常恢复其编辑。
* **`CLAUDE.md`**：审查会遵循您的 `CLAUDE.md`，包括在非交互的 `-p` 运行中。
* **根目录 `REVIEW.md`**：审查会遵循您的 `origin` 远程仓库默认分支中根目录的 [`REVIEW.md`](https://code.claude.com/docs/zh-CN/code-review-customize#use-review-md-for-review-only-rules)，以您最近一次 fetch 时的状态为准。需要 Claude Code v2.1.333 或更高版本。
* **子目录 `REVIEW.md` 文件**：当您传入提交范围或省略[目标](#choose-what-to-review)时，审查还会遵循默认分支中[大多数](https://code.claude.com/docs/zh-CN/code-review-customize.md#when-a-subdirectory-review-md-doesnt-apply)包含已提交更改的子目录中的 `REVIEW.md` 文件。需要 Claude Code v2.1.334 或更高版本。

## 如何报告发现的问题

在以下两种运行中，Claude 都会在回复中以文本形式报告发现的问题：

* 在终端会话中，`/code-review` 以[分叉子代理](https://code.claude.com/docs/zh-CN/skills.md#run-skills-in-a-subagent)的形式运行审查
* 在输出为文本或 JSON 的 `-p` 运行中

在请求发现列表的宿主应用程序（例如[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md#review-your-code)）中，Claude 会改为通过 [`ReportFindings` 工具](https://code.claude.com/docs/zh-CN/tools-reference)报告审查发现的问题。宿主请求适用于所有 effort 级别。当 Claude 在会话后续修复已报告的问题时，会再次报告这些问题。Claude Code 随后会在更新后的发现列表中将每个问题标记为已修复、已跳过或无需更改。

发现的问题可以具有以下严重程度之一，按从高到低排列：

| 严重程度 | 含义 |
| :- | :- |
| Important | 应在合并前修复的 bug，因为所审查的更改引入了它或使其更加严重 |
| Pre-existing | 代码库中已存在的 bug，该更改未对其作任何改动 |
| Nit | 值得修复的小问题：违反 `CLAUDE.md` 规则的代码，或不会造成任何危害的 bug，例如具有误导性的日志消息 |

### 显示 nit 和预先存在的 bug

在 [Fable 模型](https://code.claude.com/docs/zh-CN/model-config.md#work-with-fable)以及 Claude Opus 5.5 或更高版本上，当 [effort](#tune-effort-and-arguments) 低于 `max` 时，`/code-review` 默认会隐藏预先存在的 bug 以及称为 nit 的小问题。要包含这些发现，请运行 `/code-review --include-nits --include-pre-existing`。此默认行为适用于终端，并且从 Claude Code v2.1.347 起也适用于 [`claude -p`](https://code.claude.com/docs/zh-CN/headless) 和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md)。从 v2.1.348 起，它还适用于 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)、[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)和[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。

如果 Claude 将某个 nit 或预先存在的 bug 标记为安全问题或违反 [`REVIEW.md`](https://code.claude.com/docs/zh-CN/code-review-customize#use-review-md-for-review-only-rules) 的问题，它仍会显示。在输出为文本或 JSON 的 `claude -p` 运行中，Claude 会在回复文本中以值为 `security` 或 `review-md` 的 `category` 标记这些发现。

## 调整 effort 和参数

除了 `--fix` 和 `--comment` 之外，该命令还接受以下标志：

* `--post`：在对 `github.com` Pull Request 进行 `ultra` 云端审查时，在启动对话框中预先选择将最终发现的问题发布到 PR。请参阅[将发现的问题发布到 Pull Request](https://code.claude.com/docs/zh-CN/ultrareview.md#post-findings-to-the-pull-request)。需要 Claude Code v2.1.227 或更高版本。
* `--max-findings <n>`、`--max-findings all` 或 `--max-findings default`：最多报告 `n` 个发现的问题，或使用 `all` 取消上限，以替代审查的常规上限。如果审查通过 `ReportFindings` 工具报告，则最多报告 32 个。之后的审查会沿用您输入的值，直到您传入 `--max-findings default`，但在非交互的 `-p` 运行中传入的值不会被记住。需要 Claude Code v2.1.288 或更高版本。
* `--include-nits` 和 `--include-pre-existing`：显示审查默认隐藏的[细节问题和已有 bug](#show-nits-and-pre-existing-bugs)。可传入其中一个或两个。需要 Claude Code v2.1.339 或更高版本。

传入 [effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)以在覆盖范围和置信度之间进行权衡。在 `low` 级别，审查会报告它最有把握的问题，因此您看到的误报更少。从 `medium` 到 `max`，审查会扩大覆盖范围。

如果您不输入级别，审查会沿用您上次输入的 `low` 到 `max` 之间的级别，即使是在之前的会话中输入的。Claude Code 会显示类似 `Reusing high effort, the level you typed last time` 的提示。以下规则决定一次运行使用哪个级别：

* **输入级别**：您输入的级别（如 `/code-review high`）会改变之后运行所沿用的级别
* **非交互运行**：在非交互的 `-p` 运行中传入的级别不会更新记住的级别
* **`ultra`**：审查既不使用也不更新记住的级别
* **从未输入过级别**：审查使用会话当前的 effort

### 将发现的问题发布到 GitLab 合并请求

当您为 GitLab 合并请求传入 `--comment` 时，Claude Code 会通过 GitLab 的 `glab` CLI 发布发现的问题。需要 Claude Code v2.1.257 或更高版本。如果未安装 `glab`，Claude 会改为在终端中打印发现的问题。

请以 URL 或 `!123` 引用的形式传入合并请求。仅当检出的 origin 位于 `gitlab.com` 上时，Claude Code 才会将单独的数字或分支名称视为合并请求。在自托管的 GitLab 实例上，请传入 URL 或 `!123` 形式。

### effort 级别和标志之后的文本

在 effort 级别和标志之后，Claude Code 会将该行的其余部分读取为审查目标。`ultra` 参数会改变这种解读方式：

* **使用 `ultra` 时**：Claude Code 会将单个单词读取为基础分支或 PR 编号。未指明分支或 PR 的较长文本会成为[附加到审查的备注](https://code.claude.com/docs/zh-CN/ultrareview.md#pass-a-request-in-plain-words)。`/code-review ultra check my auth changes` 会审查您的当前分支，Claude 会将发现的问题与您的备注关联起来。
* **不使用 `ultra` 时**：剩余的所有内容都是审查目标，即使它以另一个命令名称开头。`/code-review /fix-issue 123` 会以 `/fix-issue 123` 作为目标文本进行审查，而不是将 `/fix-issue` 作为第二个[叠加的 skill](https://code.claude.com/docs/zh-CN/skills.md#stack-several-skills-in-one-message) 加载。

## 在前台运行

如需让审查在前台运行，请执行以下操作之一：

* 在非交互模式下运行，使用 `-p` 标志或 Agent SDK。Claude Code 会等待本地审查完成，并在响应中包含发现的问题。对于云端审查，请参阅[以非交互方式运行 ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md#run-ultrareview-non-interactively)。
* 将 [`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `1`，这也会关闭其他后台任务功能
* 在之前的审查仍在进行时再次运行 `/code-review`

## 让 Claude 启动审查

Claude 可以自行启动 `/code-review`，无需您输入命令：

* **当您用自然语言提出请求时**：请 Claude 审查您的变更，它就可以运行该 skill
* **通过定时任务**：以 `/code-review` 作为提示词的[会话级定时任务](https://code.claude.com/docs/zh-CN/scheduled-tasks.md)会运行审查

会话级定时任务永远不会启动[云端审查](#escalate-to-ultrareview)，因此请在不带 `ultra` 参数的情况下安排 `/code-review`。

如需阻止 Claude 和定时任务启动审查，同时保留 `/code-review` 供您手动输入，请在[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)（例如 `~/.claude/settings.json`）中添加 [`skillOverrides`](https://code.claude.com/docs/zh-CN/skills#override-skill-visibility-from-settings) 条目：

```json theme={null}
{
  "skillOverrides": {
    "code-review": "user-invocable-only"
  }
}
```

## 升级到 ultrareview

`/code-review ultra --fix` 会在云端运行更深入的 [ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md)，然后在发现的问题返回到您的会话时，要求 Claude 将其修复应用到您的工作树。

Ultrareview 使用自己的范围：

* **比较内容**：您的当前分支与仓库默认分支的对比，以及工作树中未提交和已暂存的变更
* **敏感文件**：对于名称类似凭据或密钥的文件（例如 `.env` 和 `*.tfvars` 文件）的未提交变更，Claude Code 会遵循[将本地仓库上传到云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#send-local-repositories-without-github)的规则
* **不同的基础分支**：传入分支名称（例如 `/code-review ultra develop`）以与不同的基础分支进行比较

当目标是 `github.com` Pull Request 时，您可以让 Claude 以您的 GitHub 账户身份[将最终发现的问题作为评论发布到 PR](https://code.claude.com/docs/zh-CN/ultrareview.md#post-findings-to-the-pull-request)。需要 Claude Code v2.1.227 或更高版本。

> [!NOTE]
>
> Ultrareview 需要使用 claude.ai 账户进行身份验证，以及满足[其他要求](https://code.claude.com/docs/zh-CN/ultrareview.md#requirements)。如果您的组织启用了零数据保留、对 Claude Code 和 Cowork 应用了 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)，或使用[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)（CMEK），则无法运行它。如需在本地审查您的变更，请运行 `/code-review`。
>
> Ultrareview 不适用于 Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry。如果您在这些提供商上运行 `/code-review ultra`，Claude Code 会改为在您的会话中运行本地审查。

如需从脚本或 CI 作业运行云端审查，请使用 [`claude ultrareview` 子命令](https://code.claude.com/docs/zh-CN/ultrareview#run-ultrareview-non-interactively)，它会等待发现的问题并将其打印到 stdout。

## 使用 `/eval-builder` 衡量审查效果

要了解 `/code-review` 能捕获仓库中过去的哪些 bug，或在合并 `REVIEW.md` 更改之前对其进行测试，请运行 [`/eval-builder`](https://code.claude.com/docs/zh-CN/eval-builder)。

## 修改或基于审查进行构建

`/code-review` 是一个[随附 skill](https://code.claude.com/docs/zh-CN/skills.md#bundled-skills)：其指令内置于 Claude Code 中，因此磁盘上没有可打开或编辑的 `SKILL.md` 文件。如需为审查提供需遵循的项目规则，请将其添加到 [`REVIEW.md` 文件](#what-the-review-reads-and-edits)中。如需更进一步，请从以下页面之一开始：

* **替换命令**：编写一个名为 `code-review` 的项目或个人 skill 来替换 `/code-review`。请参阅[解决同名 skill 的冲突](https://code.claude.com/docs/zh-CN/skills.md#resolve-skills-that-share-a-name)。
* **构建您自己的审查器**：编写一个审查[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)或审查 [skill](https://code.claude.com/docs/zh-CN/skills.md)
* **使用相邻命令**：[`/simplify`](https://code.claude.com/docs/zh-CN/commands#all-commands) 仅审查清理方面的问题并应用其修复，[`/verify`](https://code.claude.com/docs/zh-CN/skills#run-and-verify-your-app) 会运行您的应用以确认变更有效

## 相关资源

* [Code Review](https://code.claude.com/docs/zh-CN/code-review.md)：为您的组织审查 GitHub 上每个 Pull Request 的托管服务
* [Ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md)：更深入的云端审查的设置、限制和费用
* [命令](https://code.claude.com/docs/zh-CN/commands.md)：`/code-review`、`/review`、`/simplify` 和 `/verify` 的单行参考
* [Skills](https://code.claude.com/docs/zh-CN/skills.md)：随附 skill 的工作原理以及如何编写您自己的 skill
