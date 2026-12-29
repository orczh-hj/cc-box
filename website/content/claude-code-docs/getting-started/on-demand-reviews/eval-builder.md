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

# 使用 /eval-builder 测试和调优代码审查

> 了解 `/code-review` 能发现您过去的哪些 bug，根据结果调优 `REVIEW.md`，并测试 Claude Approvals 分类器。

`/eval-builder` 命令会向您展示 [`/code-review`](https://code.claude.com/docs/zh-CN/code-review-local) 遗漏了仓库过去的哪些 bug，并帮助您编写 [`REVIEW.md`](https://code.claude.com/docs/zh-CN/code-review-customize#use-review-md-for-review-only-rules) 规则，使其能发现更多此类 bug。

它会构建一个评估，对 Git 历史中的旧 Pull Request 运行 `/code-review`，以查看审查是否能发现其中的 bug。

首次运行 `/eval-builder` 时，Claude 会引导您完成以下步骤：

1. **查找过去的 bug**：Claude 查找引入了您后来修复的 bug 的 Pull Request，并将其保存为测试集。
2. **测试审查**：`/code-review` 按照合并时的状态审查测试集中的每个 Pull Request，您可以看到它发现了哪些 bug。
3. **弥补差距**：针对遗漏的 bug，您向 `REVIEW.md` 添加一条规则，然后再次运行测试，查看该规则是否有帮助。

`/eval-builder` 还可以为 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md) [测试自定义分类器](#test-a-claude-approvals-classifier)。

## 何时使用 `/eval-builder`

在以下情况下使用 `/eval-builder`：

* **您想在自己的代码上评估 `/code-review`**：查看它能发现哪些过去的 bug，以及存在哪些差距
* **某个 bug 通过了审查**：找出 `/code-review` 遗漏它的原因，并通过 `REVIEW.md` 规则弥补差距
* **您正在修改根目录的 `REVIEW.md`**：在合并之前确认该修改确实有帮助

## `/eval-builder` 的要求

`/eval-builder` 目前处于公测阶段。要使用它，您需要：

* [Claude 订阅](https://code.claude.com/docs/zh-CN/feature-availability.md#features-that-require-a-claude-subscription)。不支持 API 密钥，因此如果您在 shell 或设置中设置了 [`ANTHROPIC_API_KEY` 环境变量](https://code.claude.com/docs/zh-CN/authentication#authentication-precedence)，请在启动 Claude Code 之前将其移除。
* Claude Code v2.1.346 或更高版本
* 保持遥测开启。`DISABLE_TELEMETRY`、`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 以及[其他一些设置](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)会关闭 `/eval-builder`。
* 一个 Git 仓库的完整克隆，其历史中包含 bug 修复或回退
* 对于代码审查评估，需要使用 Claude Opus 5 以外的会话[模型](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)（例如 Claude Opus 5.5）来运行审查并评分
* 对于在原生 Windows 上进行的代码审查评估，需要 [Git Bash](https://code.claude.com/docs/zh-CN/setup.md#install-on-native-windows)

在 Claude 订阅下，已[启用 HIPAA](https://code.claude.com/docs/zh-CN/hipaa-setup.md) 的组织无法使用 `/eval-builder`。

## 使用 `/eval-builder` 测试 `/code-review`

要开始评估，请在终端中于仓库根目录打开 Claude Code，并在输入框中运行 `/eval-builder`：

```text theme={null}
/eval-builder
```

随后 Claude 会引导您构建测试集、运行评估、扩充测试集以及调优 `REVIEW.md`。再次运行该命令时，Claude 会复用您已保存的测试集。

### 构建测试集

测试集是一组用于运行 `/code-review` 的过去的 Pull Request。其中一些引入了您后来修复的 bug，其余则是健康的，没有已知 bug。

Claude 会为您查找 Pull Request，由您进行核对：

1. 告诉 Claude 您在何处记录事故，或让它仅使用 Git 历史。它最多会找到三个引入了 bug 的 Pull Request，以及类似的健康 Pull Request。
2. 核对每个 Pull Request 是否确实引入了对应的 bug，以及描述是否正确。然后告诉 Claude 将测试集保存到 `.claude/code-review/eval/` 文件夹。

要与团队共享测试集，请提交该文件夹。

### 运行评估

评估会对测试集中的每个 Pull Request 运行 `/code-review`，并检查它是否报告了您已知的 bug。要开始评估，请在 Claude 提出运行时予以批准。默认情况下，`/code-review` 会以 `high` effort 对每个 Pull Request 审查三次。

> [!NOTE]
>
> 构建测试集和运行评估都会计入您的用量。每次运行之前，Claude 会显示审查次数和本次运行的费用上限，您的总用量可能会高于该上限。

### 解读评估分数

评估完成后，Claude 会显示 `/code-review` 发现了多少已知 bug，以及它在健康 Pull Request 上发表了多少条评论。

以下简化示例来自在一个公共仓库上的首次运行：

```text theme={null}
Recall      3 of 4 findings caught
Noise       4.1 comments per review of a healthy PR, 0.3 of them important
```

这些行显示了 `/code-review` 的表现：

* **Recall**：`/code-review` 发现了多少已知 bug。每个 bug 算作一个发现项，一个 Pull Request 可以有多个发现项。当某个 Pull Request 超过半数的审查将该 bug 的严重程度评为 important 时，该 bug 即算作已发现。
* **Noise**：`/code-review` 在审查健康 Pull Request 时平均发表的评论数。该计数包括[审查可以隐藏的 nit 和既有 bug](https://code.claude.com/docs/zh-CN/code-review-local.md#show-nits-and-pre-existing-bugs)。您标记为真实 bug 的评论不计入在内。

> [!NOTE]
>
> 这些分数针对的是 `/code-review` 命令。[Code Review](https://code.claude.com/docs/zh-CN/code-review.md) 服务会在 GitHub 上对您的 Pull Request 发表评论，它运行的是自己的审查，因此其结果可能有所不同。

每个分数都汇总了许多 Pull Request 的结果。要查看 `/code-review` 遗漏了哪些 bug 及其原因，请询问 Claude。结果保存在测试集旁边，因此您也可以询问之前的运行。

要将健康 Pull Request 上的重要评论标记为真实 bug，请让 Claude 列出这些评论。如果在修改 `REVIEW.md` 后噪声下降，请询问 Claude 哪些评论消失了。其中一些可能是真实 bug。

### 扩充测试集

在测试 `REVIEW.md` 规则之前，请让 Claude 向测试集添加更多 Pull Request。目标是至少 20 个引入了 bug 的 Pull Request，以及同样数量的健康 Pull Request，以使分数足够稳定，便于比较。

修复另一个 bug 之后，请再次运行 `/eval-builder`，并让 Claude 添加引入该 bug 的 Pull Request。

### 调优 `REVIEW.md`

当测试集中有 20 个引入了 bug 的 Pull Request 后，评估会保留其中约三分之一作为最终检查。对于这三分之一，您只能看到总分，因此可以判断某条规则是否也适用于您编写它时未针对的 bug。

在合并每条 `REVIEW.md` 规则之前先对其进行测试：

1. 为使各次运行具有可比性，请[禁用自动更新](https://code.claude.com/docs/zh-CN/setup.md#disable-auto-updates)，并保持相同的模型和测试集。
2. 为了解相同运行之间分数的波动幅度，请在修改 `REVIEW.md` 之前运行两次评估。
3. 向仓库根目录的 `REVIEW.md` 添加一条规则，或请 Claude 提出建议。如果没有该文件，请创建一个。
4. 再次运行评估。Claude 会显示分数的变化是否 `more than chance`，并建议是否保留该规则。
5. 要让 [`/code-review` 遵循该规则](https://code.claude.com/docs/zh-CN/code-review-local#what-the-review-reads-and-edits)，请将 `REVIEW.md` 合并到默认分支。托管的 Code Review 服务[读取的是同一个文件](https://code.claude.com/docs/zh-CN/code-review-customize.md#which-branch-review-md-is-read-from)，因此其审查结果也可能发生变化。

## 使用 `/eval-builder` 测试 Approvals 分类器

要在合并[自定义分类器](https://code.claude.com/docs/zh-CN/approvals-classifiers.md)之前检查其答案，请在终端的 Claude Code 输入框中运行 `/eval-builder classifier`，后跟分类器名称。除了满足 [`/eval-builder` 的要求](#requirements)之外，分类器的 [`outputs`](https://code.claude.com/docs/zh-CN/approvals-classifiers#outputs) 键必须使用 `criteria` 或 `ordinal` 类型。

以下示例测试名为 `change_risk` 的分类器：

```text theme={null}
/eval-builder classifier change_risk
```

Claude 会帮助您挑选过去的 Pull Request，由您说明分类器对每个 Pull Request 应给出的答案。

随后评估会对这些 Pull Request 运行分类器，并显示有多少答案是正确的，如以下简化摘要所示：

```text theme={null}
Right       5 of 6 answers (83%), each by more than half of its case's 3 reviews
Wrong       pr-2092 (high, expected risk = low)
```

要修正错误的答案，请在工作树中修改分类器的文件，然后再次运行评估。分类器评估同样[计入您的用量](#run-an-eval)。

## 相关资源

* [使用 `/code-review` 在本地审查](https://code.claude.com/docs/zh-CN/code-review-local)：运行 `/eval-builder` 所测试的审查
* [自定义 Code Review](https://code.claude.com/docs/zh-CN/code-review-customize.md)：编写您要测试的 `REVIEW.md` 规则
* [Approvals 分类器](https://code.claude.com/docs/zh-CN/approvals-classifiers.md)：编写您要测试的自定义分类器
