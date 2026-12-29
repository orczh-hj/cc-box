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

# Claude Approvals 策略文件参考

> Claude Approvals 策略文件 `.claude/approvals.yml` 的参考：其键、规则如何组合、审批如何计数，以及一个示例策略。

策略文件 `.claude/approvals.yml` 告诉 [Claude Approvals](https://code.claude.com/docs/zh-CN/approvals.md) 谁必须审批 Pull Request，以及 Claude 何时可以审批它。

> [!NOTE]
>
> 要了解 Pull Request 上 **Claude Approvals** 检查的标题含义，请参阅[在 Pull Request 上使用 Claude Approvals](https://code.claude.com/docs/zh-CN/approvals-pull-requests.md)。

## 策略文件的工作方式

策略文件是一个规则列表。每条规则在 `paths` 中指明其所针对的文件，并说明更改这些文件的 Pull Request 需要什么：

* **`seats`**：需要多少人审批
* **`claude`**：Claude 是 `approves`、`comments` 还是 `blocks`
* **`override`**：另一个裁决，在其 `if` 为真时替换规则自身的裁决

以下策略文件是[设置 Claude Approvals](https://code.claude.com/docs/zh-CN/approvals-setup.md#let-claude-approve-when-code-review-passes) 所使用的起始文件。它要求一项更改由两个人审批，或者在 Claude 的审查通过时由一个人审批。在这两种情况下，Pull Request 的作者都可以算作其中一人：

```yaml theme={null}
# .claude/approvals.yml
version: 1
mode: observe
rules:
  - purpose: "A change takes two people. When Claude's review passes, one is enough and Claude approves."
    paths: ["**"]
    verdict: { claude: comments, seats: 2 }
    override:
      - { if: "claude/code_review = pass", verdict: { claude: approves, seats: 1 } }
  - purpose: "A change in a .claude folder takes two people."
    paths: ["**/.claude/**"]
    nested: inherit
    verdict: { claude: comments, seats: 2 }
```

该文件的每一行各负责一项工作：

| 行 | 作用 |
| :- | :- |
| [`mode: observe`](#top-level-keys) | **Claude Approvals** 检查显示规则将会作出的决定。删除此行即可强制执行规则 |
| `purpose` | 说明规则存在的原因 |
| [`paths: ["**"]`](#paths) | 第一条规则匹配所有文件 |
| [`verdict`](#verdict) | 需要两个人审批，且[作者可以算作其中一人](#whether-a-pull-request’s-author-counts)。Claude 发表评论，不进行审批 |
| [`override`](#override) | 当 [`claude/code_review`](https://code.claude.com/docs/zh-CN/approvals-classifiers#classifiers-anthropic-provides) 读数为 `pass` 时，一个人（可以是作者）即可，且 Claude 可以审批 |
| `paths: ["**/.claude/**"]` | 第二条规则匹配任何 `.claude/` 目录下的文件，其中包括策略文件 |
| [`nested: inherit`](#policy-files-in-subdirectories) | 在您强制执行策略后，使第二条规则在拥有自己策略文件的子目录中仍然有效 |

`.claude/` 下的文件同时匹配这两条规则。Approvals [采用所适用裁决中最严格的那个](#how-rules-combine-into-one-verdict)，因此在您强制执行策略后，对该文件的更改需要两个人，因为第二条规则没有 `override`。

## 策略文件的存放位置

将策略文件保存为仓库根目录下的 `.claude/approvals.yml`，并将其合并到默认分支。Approvals 从默认分支读取策略文件，因此文件合并后其规则即生效。

您也可以将文件命名为 `.claude/approvals.yaml`，在 `.yml` 文件不存在时，Approvals 会读取它。

### 策略文件的更改何时生效

当对策略文件的更改处于一个打开的 Pull Request 中时，Approvals 可以检查更改后的文件是否有错误，但不会应用其中的任何规则。该 Pull Request 由默认分支上的规则决定。

更改合并后，新的 Pull Request 会采用新规则，打开中的 Pull Request 则从其下一次评估起采用新规则。Approvals 可能还会在几分钟内读取之前的副本。要立即评估一个打开的 Pull Request，请评论 [`@claude approvals rerun`](https://code.claude.com/docs/zh-CN/approvals-pull-requests#comment-commands-for-approvals)。

### 子目录中的策略文件

要在根策略文件之外为某个目录设置专属规则，请在该目录内添加 `.claude/approvals.yml`，例如 `services/billing/.claude/approvals.yml`。

对于每个更改的文件，Approvals 从该文件所在目录开始向上查找。第一个覆盖该更改文件、且其中有带 `verdict` 键的规则[适用](#how-rules-combine-into-one-verdict)于该文件的强制执行策略文件，将为该文件作出决定。

* **最近的策略文件作出决定**：它的要求可以低于根策略文件。在它之上，标记为 `nested: inherit` 的规则仍然有效。父级策略文件可以使用 `nested: bypass` [绕过它](#how-rules-combine-into-one-verdict)。
* **`paths` 从该目录开始**：在 `services/billing/.claude/approvals.yml` 中，写 `api/**` 即可匹配 `services/billing/api/` 下的文件
* **`locals` 向下可达**：在一个策略文件中，您可以使用其上层策略文件的 locals
* **每个策略文件有自己的 `mode`**：当根策略文件处于观察模式时，在某目录的强制执行策略文件之下，根策略文件的任何规则都不生效，包括 `nested: inherit` 规则
* **某些自定义分类器只能放在 `advisory` 下**：即 [`tools`](https://code.claude.com/docs/zh-CN/approvals-classifiers#tools) 列出了 `reviewers` 或 `labels` 的分类器，或者具有不带 `merge` 的[输入](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#inputs)的分类器。请在没有 `if` 的强制执行规则中列出它。如果某条规则读取其结果，则某目录策略文件之下的 Pull Request 上的检查可能显示 **Cannot evaluate: classifier outside advisory**

## 策略文件语法

在策略文件的每个部分都应遵循以下语法：

* **键和固定值**：键以及固定值（例如 `observe` 和 `approves`）均使用小写。如果文件包含未知的键，Approvals 会拒绝该文件
* **用途、模式和条件**：为每个用途、`paths` 模式和条件加上双引号
* **`!` 项**：在条件之外，为每个 `"!"` 项加上双引号；在条件之内，为其加上单引号。如果文件包含未加引号的 `!` 项，Approvals 会拒绝该文件
* **YAML**：文件必须只包含一个 YAML 文档，否则 Approvals 会拒绝该文件。锚点、别名和 `!!` 标签至少会触发警告

## 顶级键

在文件的顶层编写以下键：

| 键 | 必需 | 值 | 默认值 | 描述 |
| :- | :- | :- | :- | :- |
| `version` | 是 | `1` | | schema 版本，以纯数字表示 |
| `rules` | 是 | [规则](#rule-keys)列表 | | 规则顺序无关紧要 |
| `mode` | 否 | `enforce`、`observe` | `enforce` | `observe` 会显示规则将作出的决定，并适用于文件中的每条规则。有关仍非中立的检查，以及针对其他分支的 Pull Request，请参阅 [observe 模式下的审批](https://code.claude.com/docs/zh-CN/approvals-pull-requests.md#approvals-in-observe-mode) |
| `nested` | 否 | `overwrite`、`inherit`、[`bypass`](#organization-rules-and-repository-rules) | `overwrite` | 此文件中规则的默认值。请参阅[子目录中的策略文件](#policy-files-in-subdirectories) |
| `run` | 否 | `sequential`、`parallel` | `sequential` | 此文件中规则的默认值。请参阅[分类器何时运行](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#when-a-classifier-runs) |
| `locals` | 否 | 名称到值的映射 | | 可复用的值。请参阅 [`locals` 和 `use`](#locals-and-use) |

## 规则键

要向策略文件添加规则，请为该规则指定 `purpose` 和 `paths` 键，以及 `verdict`、`advisory` 和 `findings` 键中的至少一个。

您可以在规则上写入以下键：

| 键 | 类型 | 默认值 | 说明 |
| :- | :- | :- | :- |
| `purpose` | 一行文本 | 必填 | 该规则存在的原因 |
| [`paths`](#paths) | 模式列表 | 必填 | 该规则匹配的已更改文件 |
| [`verdict`](#verdict) | 映射 | | Claude 执行的操作以及必须由谁批准 |
| [`if`](#if) | 条件 | `true` | 仅当条件为真时该规则才适用 |
| [`override`](#override) | 列表 | | 其他 verdict，每个都附带一个条件 |
| [`advisory`](#advisory) | 分类器列表 | | 会运行但不做任何决定的分类器 |
| [`reuse`](#reuse) | 条件或映射 | | 在更改 diff 的推送之后，哪些之前的[审批](#earlier-approvals-after-a-new-push)和[分类器答案](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#when-a-classifier-runs)仍然有效 |
| [`findings`](#findings) | 映射 | 无列表 | 谁可以关闭分类器的发现 |
| [`use`](#locals-and-use) | `"@name"` 列表 | | 其键会被复制到规则中的 local |
| `mode` | `enforce`、`observe` | 沿用文件的设置 | 只有处于 enforce 模式的规则才会[适用于或涵盖](#how-rules-combine-into-one-verdict)文件 |
| `nested` | `overwrite`、`inherit`、`bypass` | 沿用文件的设置 | `inherit` 使该规则在下级策略文件中仍然有效。在带有 `verdict` 的规则上，[`bypass`](#organization-rules-and-repository-rules) 会应用该规则，以取代下级策略文件中的规则以及此文件的 `overwrite` 规则 |
| `run` | `sequential`、`parallel` | 沿用文件的设置 | 该规则自身的分类器是依次启动还是同时启动 |

### `paths`

将每个模式写为从包含 `.claude` 文件夹的目录开始的路径。被移动的文件在其旧路径和新路径下都会计入。

| 模式 | 匹配 |
| :- | :- |
| `*` | 单个文件夹内的任意字符 |
| `**` | 任意数量的文件夹，包括以点开头的文件夹。它必须是一个完整的路径段，如 `**/*.go` |
| `{a,b}`、`[ab]`、`?` | 备选项、字符集中的一个字符，以及任意一个字符 |
| `infra/**` | 该文件夹中的每个文件。单独的 `infra` 不匹配其中的任何文件，而 `infra/` 会被拒绝 |
| `*.md` | 与策略文件的 `.claude` 文件夹同级的 Markdown 文件。如需匹配任意深度，请写 `**/*.md` |
| `"!docs/**"` | 仅从此规则中排除这些文件。规则至少需要一个不带 `!` 的模式 |

### `if`

将条件写为 `true`、`false`，或者一个双引号括起的字符串，其左侧为事实或分类器的名称，例如 `"pr/files_changed > 50"`。

* **运算符**：`=`、`!=`、`<`、`<=`、`>`、`>=`
* **连接**：大写的 `AND` 和 `OR`。混合使用两者时请使用括号。
* **列表**：在 `pr/authors` 和 `pr/approved_by` 前写 `ANY` 或 `ALL`。当条件导致更宽松的 verdict 时，请使用 `ALL`：使用 `ANY` 时，只要有一位列出的作者，就会对其他所有人的提交放宽该规则。当条件导致更严格的 verdict 时，请使用 `ANY`：使用 `ALL` 时，只要有一位未列出的作者，就会使其失效。要测试空列表，两者都不写，如 `"pr/approved_by = empty"`。
* **引号**：登录名、分支模式或[人员列表](#people-lists)中整个 `!` 项需要用单引号括起，如 `"ANY pr/authors = [humans, '!acme/interns']"`。团队、`bot:` 名称或不带 `!` 的事实不需要引号，如 `"ALL pr/authors = ['ana-acme', acme/payments]"`
* **分类器**：`claude/code_review = pass`、`repo/change_risk <= medium`，以及[从规则中读取分类器的答案](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#read-a-classifier’s-answer-from-a-rule)下的其他形式

事实来自 Pull Request 或其仓库：

| 事实 | 示例 | 包含 |
| :- | :- | :- |
| `pr/files_changed`、`pr/files_added`、`pr/files_removed` | `"pr/files_changed > 50"` | 整个 Pull Request 的计数 |
| `pr/diff_lines` | `"pr/diff_lines <= 20"` | 整个 Pull Request 中更改的行数。一个二进制文件（例如图片）就可能使该计数超过您设置的任何数值 |
| `rule/files_changed`、`rule/files_added`、`rule/files_removed` | `"rule/files_changed = pr/files_changed"` | 此规则的 `paths` 所匹配文件中的计数 |
| `pr/authors` | `"ALL pr/authors = bot:dependabot"` | [已知作者](#whether-a-pull-request’s-author-counts)：编写或推送过提交的账户，以及打开该 Pull Request 的账户。关于来自云端会话的提交，请参阅[人员列表](#people-lists) |
| `pr/opened_by` | `"pr/opened_by = acme/release"` | 打开该 Pull Request 的账户。当其他人向机器人的 Pull Request 推送后，基于 `pr/opened_by = bot:dependabot` 的覆盖将不再降低该规则的要求 |
| `pr/approved_by` | `"ANY pr/approved_by = acme/security"` | 批准了当前 diff 且具有写入权限的账户，作者和 Claude 除外。仅当条件右侧的[人员列表](#people-lists)包含某个 bot 时，该 bot 才会被计入。也接受 `= empty` 和 `!= empty`，此时不带 `ANY` 或 `ALL` |
| `pr/base` | `"pr/base = 'release/**'"` | 该 Pull Request 的目标分支 |
| `settings/repo_visibility` | `"settings/repo_visibility = public"` | 仓库的可见性：`public`、`internal` 或 `private`。 |

如果您为规则指定了 `if` 键，请为相同文件再添加一条规则，该规则带有 `verdict` 键且不带 `if` 键。当条件为假时，第二条规则仍然[适用](#how-rules-combine-into-one-verdict)。

在此示例中，更改超过 50 个文件的 Pull Request 需要两人批准，较小的 Pull Request 需要一人批准：

```yaml theme={null}
# 位于 .claude/approvals.yml 中，rules 下
  - purpose: "A large change takes two people."
    paths: ["src/**"]
    if: "pr/files_changed > 50"
    verdict: { claude: comments, seats: 2 }
  - purpose: "Every change takes one person."
    paths: ["src/**"]
    verdict: { claude: comments, seats: 1 }
```

### `verdict`

`verdict` 说明 Claude 执行的操作以及必须由谁批准。在规则的 `verdict` 中，请写 `claude`；除非 `claude` 为 `blocks`，否则还要写 `seats`。

| 字段 | 值 | 说明 |
| :- | :- | :- |
| `claude` | `approves`、`comments`、`blocks` | `approves`：一旦 **Claude Approvals** 检查通过，如果[每条适用的规则都这样规定且每个已更改的文件都被涵盖](#how-rules-combine-into-one-verdict)，Claude 就可以发布批准审查。`comments`：Claude 不给出批准。`blocks`：检查失败 |
| `seats` | `0` 到 `16`，或最多八个集合的列表 | 该规则要求多少个[账户](#how-people’s-approvals-are-counted)。作者[可以是其中之一](#whether-a-pull-request’s-author-counts)。数字 `N` 是 `[{ count: N, from: humans }]` 的简写。与 `claude: blocks` 同时使用时会被拒绝 |
| `max_age` | 一个整数加上 `s`、`m`、`h` 或 `d`，范围从 `1m` 到 `83d` | 一次评估的结果在多长时间内有效。超过此时间后，检查会失败，标题为 **Results are older than the policy allows** |

为 `seats` 中的每个集合指定一个 `count`（从 `1` 到 `16`）和一个 `from`（一个[人员列表](#people-lists)）。每个集合都必须被填满，并且一个人可以同时填补多个集合中的席位。

### 人员列表

人员列表用于指定账户。可以将其写为 [`seats`](#verdict) 下某个集合的 `from`，或写在 [`findings`](#findings) 下，形式可以是单个项，也可以是方括号中的列表。只有对仓库具有写入权限的账户才会计入。

| 项 | 含义 |
| :- | :- |
| `humans` | 每个人，包括作者。机器用户（即由脚本或 Agent 驱动的用户账户）计为人员。Claude 的云端会话用于提交的 `claude` 用户账户则不计入 |
| `bots` | 每个机器人和 GitHub App，包括 Claude 的应用和 `github-actions` |
| `everyone` | `humans` 和 `bots` 的合集。请单独书写，不加方括号 |
| `nobody` | 无人。请单独书写，且仅用于 `findings` 下 |
| `ana-acme` | 一个登录名。在条件中，请用单引号括起 |
| `acme/payments` | 该仓库所属 GitHub 组织的一个团队 |
| `bot:dependabot` | 一个机器人，不带 `[bot]` 后缀。`bot:claude` 表示 Claude 的应用 |
| `pr/authors`、`pr/opened_by` | 该事实所包含的账户 |
| `"!pr/authors"` | 排除账户。请加引号（在条件中使用单引号），并将其与一个不带 `!` 的项放在一起 |

如果某个集合的 `from` 列表包含 Claude（例如通过 `bots`、`everyone` 或 `bot:claude`），并且每个适用的 verdict 都规定为 `approves`，则 Approvals 可以将 Claude 计入该集合。这样，**Claude Approvals** 检查可能在没有人工审查的情况下通过。

在针对 `pr/authors` 的[条件](#if)中，`bot:claude` 可以匹配 Claude 的应用。在 github.com 上，它还可以匹配由[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)创建并签名的提交。使用 `ALL` 时，该列表还必须包含 `pr/authors` 中的其他所有账户，例如打开该 Pull Request 的人员。这样，该条件也会匹配由这些账户在没有 Claude 参与的情况下编写的 Pull Request。

> [!WARNING]
>
> 任何具有写入权限的人都可以让云端会话提交其所选择的代码，而该提交可以匹配 `bot:claude`。Approvals 无法判断某个提交是由谁的云端会话创建的。

### `override`

当覆盖自身的 `if` 为真时，该覆盖会更改其所属规则的 verdict。Approvals 从上到下读取 `override` 列表，第一个为真的覆盖生效。

| 键 | 必填 | 说明 |
| :- | :- | :- |
| `if` | 是 | 一个[条件](#if) |
| `verdict` | 这三者中至少一个 | 它写入的每个字段都会替换规则中的对应字段。`seats` 会被整体替换 |
| `reuse`、`findings` | 这三者中至少一个 | 替换规则的整个值 |
| `purpose`、`use` | 否 | 与规则上的相同。此处 `use` 可以复制 `verdict` 和 `findings` |

当覆盖的 `if` 读取分类器时，**Claude Approvals** 检查通常会等待该分类器的运行：

* **运行仍在进行中**：检查保持进行中状态。当已有审批已满足该规则仍可能选择的每个 verdict 时，检查可以提前完成，除非该分类器的 `tools` 列出了 [`reviewers`](https://code.claude.com/docs/zh-CN/approvals-classifiers#reviewers)。如果子目录中有策略文件，[请仅在 `advisory` 下列出此类分类器](#policy-files-in-subdirectories)
* **您[重新运行了某个分类器](https://code.claude.com/docs/zh-CN/approvals-pull-requests.md#rerun-one-classifier)**：在新答案到达之前，其之前的答案可以计入
* **运行结束但没有答案**：读取在该覆盖处停止，并应用规则自身的 `verdict`。因此，请将严格的 verdict 放在规则上。
* **您希望捕获缺失的答案**：在读取答案的覆盖之上，放置一个基于 `= error` 或 `= incomplete` 的覆盖

> [!WARNING]
>
> Pull Request 的作者可以将分类器的结果强制变为 `error` 或 `incomplete`，即使在已得出 `fail` 等答案之后也是如此。

在规则自身的 `if` 中，没有答案的比较会使检查失败，无论谁批准，除非条件的其他部分已能确定结果。

### `advisory`

要运行分类器而不让规则依赖其答案，请在 `advisory` 下列出它们的名称或调用，例如 `[claude/code_review, repo/change_risk]`。

要保留 Code Review 的自动审查，请在一条匹配您希望审查的文件的规则中，在 `advisory` 下列出 `claude/code_review`，或在 `if` 中读取它。如果指定了分类器的规则带有 `if` 或处于 observe 模式，请为该规则指定一个 `verdict`。

您可能需要为在 `advisory` 下列出的分类器付费：

* **`repo/` 分类器**：每次[运行](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#when-a-classifier-runs)都会计费
* **`claude/code_review`**：您可能会[在每次推送时为一次审查计费](https://code.claude.com/docs/zh-CN/approvals-setup.md#what-approvals-costs)，即使 Code Review 已关闭或[设置为降低审查频率](https://code.claude.com/docs/zh-CN/code-review-setup.md#set-when-reviews-run)也是如此

要让 Approvals 在推送后重复使用分类器之前的审查或答案，请在一条处于 enforce 模式的规则中，于 [`reuse`](#reuse) 下为该分类器编写一个条件。某些推送仍可能触发一次新的、需计费的审查。

### `reuse`

`reuse` 说明在更改 diff 的推送之后，哪些之前的审批和分类器答案仍然有效，其条件通常读取 [`claude/diff`](https://code.claude.com/docs/zh-CN/approvals-classifiers#classifiers-anthropic-provides)。

当 `claude/diff` 的答案最多为 `same_intent`，且 Claude 对新提交的审查通过时，此示例可以保留人员的审批：

```yaml theme={null}
# 位于 .claude/approvals.yml 中，写在某条规则上
    reuse:
      seats: "claude/diff <= same_intent AND claude/code_review = pass"
```

请以下列形式之一编写 `reuse`：

| 形式 | 可以保留 |
| :- | :- |
| `seats: <condition>` | 人员的审批 |
| `<classifier>: <condition>` | 该分类器之前的答案 |
| `reuse: <condition>` | 人员的审批，以及该规则读取或在 `advisory` 下列出的分类器之前的答案 |
| `false` | 一旦推送更改了该规则的某个文件，便不保留任何内容，但[推送后仍可计入的内容](#what-can-still-count-after-a-push)除外 |

要在覆盖中移除规则的 `reuse` 值，请写 `reuse: unset`。

在依赖 `reuse` 之前，请检查以下情况：

* **匹配这些文件的每条规则**：在每条规则上都编写 `reuse`
* **当 `claude/diff` 没有给出答案时**：读取它的条件不会保留任何内容
* **在驳回或强制推送之后**：如果已更改文件上的规则使用该示例，则当 GitHub 在推送时驳回某项审批后，该审批将不再计入。在更改 diff 并替换已批准提交的强制推送（如变基、amend 或 squash）之后，该审批同样不再计入。您可以使用唯一分类器为 `claude/diff` 的 `seats` 条件保留这些审批，例如 `"claude/diff <= same_intent"`。
* **受保护的文件**：如果您的 `reuse` 键保留审批，则 Pull Request 的作者可以先获得审批，然后编辑[受保护文件](#protected-files)，并在没有人工审查的情况下合并该编辑。要使之前的审批不再计入，请[为该文件添加一条规则](#stop-reusing-approvals-after-a-protected-file-changes)。
* **之前的作者也会计入**：如果您的 `reuse` 键保留审批，则在之前某个提交中[未批准即被计入](#whether-a-pull-request’s-author-counts)的人员可以继续计入。两位这样的作者可能在无人批准的情况下满足 `seats: 2`。为防止这种情况，请在规则的 verdict 和覆盖中排除作者，如 `seats: [{ count: 2, from: [humans, "!pr/authors"] }]`。
* **推送到其他文件**：一旦策略文件包含 `reuse` 键，某人的审批在仅更改了该审批无法计入的文件的推送之后仍可能计入。其规则仅指定了其他审批人的文件就是一个例子。

#### 推送后仍可计入的内容

即使您的策略文件省略了 `reuse` 键或将其设置为 `false`，某些审批和答案在推送之后仍可能计入，包括：

* 之前的审批和答案，如果推送仅更改了没有任何规则[匹配](#how-rules-combine-into-one-verdict)的文件
* [审批](#earlier-approvals-after-a-new-push)、Code Review 的通过结果，或 `repo/` 或 `org/` 分类器的答案，如果 diff 恢复到给出它们时的版本

### `findings`

分类器可以将发现以审查线程的形式报告，条件可以通过 `.severity` 读取其严重程度。使用 `findings` 来说明谁可以关闭某个发现，方式是解决其线程或使用 [`@claude approvals resolve`](https://code.claude.com/docs/zh-CN/approvals-pull-requests#comment-commands-for-approvals)。

在规则的 `findings` 列出谁可以关闭发现之前，仅凭某人的解决操作不会降低 `.severity`。分类器关闭其自身的发现不需要列表，例如 Code Review 在之后的审查中发现问题已修复时就可以这样做。

此示例允许 `acme/leads` 团队关闭 Code Review 的发现，但 Pull Request 的作者除外：

```yaml theme={null}
# 位于 .claude/approvals.yml 中，写在一条没有 if 的规则上，与 verdict 并列
    findings:
      resolution:
        claude/code_review: [acme/leads, "!pr/authors"]
```

在 `findings` 下，使用以下值之一编写 `resolution`：

| 值 | 含义 |
| :- | :- |
| 一个[人员列表](#people-lists) | 适用于所有分类器发现的单个列表。`resolution: humans` 允许具有写入权限的人员（包括作者）关闭它们 |
| 分类器名称到列表的映射 | 每个分类器各一个列表 |
| 集合列表，每个集合为 `{ if, from }` | 每个集合的 `if` 条件可以读取 `finding/severity`，如 `{ if: "finding/severity >= high", from: acme/leads }`。当您的条件仅读取 `finding/severity` 时，由第一个条件为真的集合决定。请以一个省略 `if` 键的集合结尾 |
| `nobody` | 仅凭某人的解决操作无法关闭发现。分类器可以关闭其自身的发现 |

要允许人员关闭发现，请将列表放在一条没有 `if` 且涵盖该发现所在文件的规则上。将该规则放在对该文件[做出决定的策略文件](#policy-files-in-subdirectories)中。要使仅凭解决操作即可生效，适用于该文件的每个列表都必须包含执行解决操作的人员。

失败的 `claude/code_review` 是针对整个 Pull Request 的单一答案。请在比较该答案的规则（如 `claude/code_review = pass`）下检查每个已更改的文件：

* **每个文件的列表都包含执行解决操作的人员**：一旦该审查的每个 Important 发现都已关闭，它就可以读取为 `pass`，无需新的审查
* **某个文件的列表不包含执行解决操作的人员，或该文件为 `nobody` 或没有列表**：该人员的解决操作会使审查保持 `fail`。请为该文件编写一个包含该人员的列表。

关闭发现不会更改任何代码，因此人员可以在未修复任何问题的情况下降低 `.severity` 并使失败的审查通过。请保持列表简短。

### `locals` 和 `use`

要重复使用某个值，请在策略文件顶部的 `locals` 下为其命名。然后在需要该值的位置写入 `"@name"`，或使用 `use` 将整个映射复制到规则中。

在此示例中，`payments_owner` 指定了一组人员，`strict` 指定了一个完整的 verdict，由第一条规则通过 `use` 复制：

```yaml theme={null}
# .claude/approvals.yml
version: 1
locals:
  payments_owner: { count: 1, from: [acme/payments, "!pr/authors"] }
  strict:
    verdict: { claude: comments, seats: [{ count: 2, from: humans }, "@payments_owner"] }
rules:
  - purpose: "The payments API takes two people, one of them a payments owner."
    paths: ["services/payments/api/**"]
    use: ["@strict"]
  - purpose: "Everything else takes two people."
    paths: ["**"]
    verdict: { claude: comments, seats: 2 }
```

请检查 local 可以包含什么以及可以在哪里使用它：

* **local 包含的内容**：文本、数字、`true` 或 `false`、列表，或一个映射
* **作为整体值**：将 `"@name"` 写为 `paths`、人员列表、`seats`、`verdict` 或 `override` 的值
* **作为列表项**：将 `"@name"` 写为 `paths`、人员列表或 `seats` 中的一项
* **在条件内部**：直接书写名称而不加引号，如 `"pr/files_changed > @many"`

`use` 键遵循以下规则：

* **它复制的键**：`verdict`、`override`、`if`、`paths`、`reuse`、`advisory` 和 `findings`
* **您在规则上设置的值**：在 `verdict`、`findings` 和 `reuse` 映射内逐键替换复制而来的值，对于其他任何键则整体替换

## 规则如何组合成一个裁决

Approvals 采用所适用裁决中最严格的那个：`blocks` 高于 `comments`，`comments` 高于 `approves`，且每条规则的席位都必须被填满。哪些裁决适用，取决于规则是否匹配、适用于或覆盖某个更改的文件：

* **匹配**：当规则的 `paths` 包含该文件且没有 `"!"` 项将其排除时，规则匹配该更改的文件
* **适用**：当规则匹配、其 [`mode`](#rule-keys) 为 `enforce`，且其 `if` 为真或不存在时，规则适用于该更改的文件
* **覆盖**：当规则匹配、其 `mode` 为 `enforce` 且具有 `verdict` 时，无论其 `if` 如何，规则都覆盖该更改的文件，除非该 `if` 排除了仓库的可见性

Approvals 依次选出策略文件、规则，然后是裁决：

1. **策略文件**：对于每个更改的文件，选出覆盖该文件、且其中包含一条带 `verdict` 键的适用规则的[最近的强制执行策略文件](#policy-files-in-subdirectories)。
2. **规则**：适用于每个更改文件的规则，它们位于该策略文件中，或是在更上层策略文件中标记为 `nested: inherit`。如果一条带 `verdict` 的 [`nested: bypass`](#rule-keys) 规则适用，它会绕过该规则所在策略文件中的 `overwrite` 规则，以及其下方所有策略文件中的全部规则。
3. **每条规则的裁决**：规则自身的裁决，或其第一个为真的 [`override`](#override)。
4. **Pull Request 的单一裁决**：所有更改文件中最严格的裁决。一个人可以在多条规则中填充席位，且最短的 `max_age` 生效。

在强制执行的策略下，以下情况会以其他方式结束：

| 情况 | 结果 |
| :- | :- |
| 没有规则覆盖某个更改的文件 | Approvals 仅为被覆盖的文件设置要求，但仍可能为[受保护文件](#protected-files)要求一个人 |
| 没有规则覆盖任何更改的文件 | 通常不会出现检查。如果 GitHub 要求在默认分支上进行该检查，它通常以中性状态结束，标题为 **Nothing ran, not blocking: no file is covered**。GitHub 将其视为通过 |
| 在覆盖某个更改文件的每条规则中，`if` 条件均为假，且该文件不是[受保护的](#who-has-to-approve-a-change-to-a-protected-file)文件 | 检查失败，标题类似 **No rule applies to "src/app.go"** |
| 文件在规则覆盖的路径与不覆盖的路径之间移动 | Claude 会评论说明 Approvals 未运行。如果 GitHub 要求该检查，您需要拥有绕过该要求的权限才能合并 |

为避免这些情况，请使用没有 `if` 的根规则覆盖所有路径，就像[起始策略](#how-a-policy-file-works)的第一条规则那样。

## 人员的审批如何计数

当具有写入权限的账户在 GitHub 审查中或通过 [`@claude approve`](https://code.claude.com/docs/zh-CN/approvals-pull-requests#comment-commands-for-approvals) 评论给出审批时，该审批可以计入。它必须针对最新的提交，或针对[仍然有效](#earlier-approvals-after-a-new-push)的较早提交。

### Pull Request 的作者是否计入

在由具有写入权限的人打开的 Pull Request 上，作者无需审批即可在接纳他们的集合中填充一个席位。除了[来自 fork 或外部贡献者的 Pull Request](https://code.claude.com/docs/zh-CN/approvals-pull-requests.md#pull-requests-from-forks-and-outside-contributors) 之外，作者一人即可满足 `seats: 1`。`seats: 2` 可以是作者加上另一个人。

* **谁持有作者席位**：在打开 Pull Request 时的提交上，是打开它的人。在之后的推送之后，通常是既编写又推送了最新提交的人。
* **来自云端会话的后续推送**：在您打开的 Pull Request 上，除非该 Pull Request 更改了[受保护文件](#protected-files)，否则您可以保留作者席位。[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)必须创建并签名最新提交，并使用您的 github.com 账户推送它。
* **当没有人持有席位时**：例如，推送了一个由某人编写、由另一人推送的提交之后。**Claude Approvals** 检查的摘要会给出原因，如果您是该 Pull Request 的创建者，随后可以评论 [`@claude approve`](https://code.claude.com/docs/zh-CN/approvals-pull-requests#comment-commands-for-approvals)。
* **排除作者**：写 `seats: [{ count: 1, from: [humans, "!pr/authors"] }]`。在由指定人员组成的集合中，指定的人数至少要比 `count` 多一个，否则作者自己的 Pull Request 可能会一直等待。
* **`"!pr/authors"` 的依据**：已知作者，即 GitHub 认定为编写或推送了提交或打开了 Pull Request 的账户。它不读取 `Co-authored-by` 行，Agent 以另一个账户进行的提交也不会使某人成为作者。在[来自 fork 的 Pull Request](https://code.claude.com/docs/zh-CN/approvals-pull-requests.md#pull-requests-from-forks-and-outside-contributors) 上，Approvals 可能无法识别是谁进行了推送。
* **Bot**：bot 仅在接纳它的集合中、在由它打开且最新提交由它推送的 Pull Request 上填充该席位
* **机器用户**：以 `claude` 之外的用户账户工作的 Agent 与人一样持有该席位，并且可以是[受保护文件](#protected-files)所需的那一个人。要将其排除，请使用 `"!"` 将其登录名从规则的集合中排除，如 `[humans, "!acme-ci"]`。对于受保护文件，请将该集合放在一条 `paths` 指定这些文件、并标记为 `nested: inherit` 的规则中。

### 新推送之后的先前审批

推送之后，先前的审批是否继续计入取决于推送更改了什么：

* **diff 的文本与已审批的版本一致**：未被 GitHub 驳回的先前审批可以计入
* **diff 的文本发生变化**：先前的审批通常不再计入。在策略编写了 [`reuse`](#reuse) 的情况下，部分审批可以继续计入

Approvals 在评估推送时，通常会[请求 GitHub 驳回](https://code.claude.com/docs/zh-CN/approvals-github-rules.md#required-reviews-and-codeowners) Claude 自己的审批，且只有在 **Claude Approvals** 检查再次通过时，Claude 才会审批新的提交。

## 受保护文件

受保护文件是 Approvals 对控制 Pull Request 审查方式的文件的称呼，例如策略文件本身。对此类文件的编辑可能削弱之后 Pull Request 的审查。

在有规则覆盖某个更改文件的情况下，Approvals 通常会对受保护文件的更改[要求一个人审批](#who-has-to-approve-a-change-to-a-protected-file)。受保护文件的列表是内置的：

* **策略和分类器文件**：所有策略文件，以及 `.claude/classifiers/` 下的所有内容
* **审查说明**：仓库根目录下的 `REVIEW.md`
* **Git 文件**：`.gitmodules`、`.gitattributes`、符号链接和子模块指针
* **代码所有者**：任何名为 `CODEOWNERS` 的文件

不要依赖其他文件受到保护。请为对您重要的文件编写规则，例如 `.github` 文件夹、`CLAUDE.md`、`AGENTS.md`、`.mcp.json` 以及 `.claude` 文件夹的其余部分。

### 谁必须审批对受保护文件的更改

Approvals 要求的人可以是 Pull Request 的作者：

| Pull Request | 谁必须审批 |
| :- | :- |
| 有规则覆盖某个更改的文件 | 通常至少需要一个具有写入权限的人。该人可以是 Pull Request 的作者，且不是 bot |
| 没有规则覆盖任何更改的文件 | 可能需要一个人（可以是作者），也可能不需要任何人 |
| 在[观察模式](https://code.claude.com/docs/zh-CN/approvals-pull-requests.md#approvals-in-observe-mode)下更改了策略或分类器文件 | 可能需要一个人，可以是作者 |

### 受保护文件更改后停止复用审批

如果您的策略[复用审批](#reuse)，那么在某次推送添加了对受保护文件的更改后，审批仍可能计入。若要使该审批不再计入，请在根策略文件中为该受保护文件添加一条规则。仅在该规则中省略 `reuse` 键。

在此示例中，`nested: inherit` 使该规则在[子目录中的策略文件](#policy-files-in-subdirectories)下仍然有效：

```yaml theme={null}
# 位于 .claude/approvals.yml 的 rules 下
  - purpose: "Earlier approvals stop counting when a push adds a change to these files."
    paths: ["**/.claude/**", "REVIEW.md", "**/CODEOWNERS", "**/.gitmodules", "**/.gitattributes"]
    nested: inherit
    verdict: { claude: comments, seats: 1 }
```

由于您设置了 `claude: comments`，对于更改了其中任一文件的每个 Pull Request，Claude 也会[不予审批](#when-claude-approves-a-change-to-a-protected-file)。除非您在此规则中[排除作者](#whether-a-pull-request’s-author-counts)，否则仅作者一人即可满足 `seats: 1`。

> [!WARNING]
>
> 如果您有[组织策略](#organization-policy)，请改为将该规则添加到组织策略中，并使用 `nested: inherit` 和 `org:` 模式，例如 `"org:*/REVIEW.md"`。如果您将该规则添加到仓库的策略文件中，它[可能会替换更严格的组织规则](#organization-rules-and-repository-rules)。

在您[强制执行包含该规则的策略](https://code.claude.com/docs/zh-CN/approvals-setup.md#enforce-your-policy-and-require-claude-approvals)后，该规则即会生效。

### Claude 何时审批对受保护文件的更改

只有当有规则适用于受保护文件、且每条适用的规则都指定 `approves` 时，Claude 才会审批更改该文件的 Pull Request。基于 `"**"` 的规则可以计入。对于更改了 `.gitattributes` 文件、符号链接或子模块指针的 Pull Request，无论规则如何规定，Claude 都不会审批。

## 组织策略

要在整个 GitHub 组织中应用相同的规则，请将它们放入组织策略中。组织策略是保存在一个配置仓库中的策略文件：

1. 创建一个名为 `claude-config` 的仓库，并在组织的所有仓库上安装 [Claude GitHub App](https://code.claude.com/docs/zh-CN/approvals-setup.md#prerequisites)。规则仅在安装了该 App 的仓库中生效。

2. 保护 `claude-config` 的默认分支。任何能够推送到该分支的人都可以更改其他仓库的规则。

3. 在 `claude-config` 中，将规则写入 `.claude/approvals.yml`。每个 `paths` 模式都以 `org:` 加上仓库名称或通配符开头，例如 `"org:*/src/**"`；或使用 `"!org:*/docs/**"` 来排除文件。

   如果某条组织规则使用了 Code Review 或自定义分类器，那么在该规则匹配的每个仓库中，[您都可能需要为运行付费](https://code.claude.com/docs/zh-CN/approvals-setup.md#what-approvals-costs)，即使处于观察模式也是如此。

4. 如果规则使用了自定义分类器，请[将其保存在 `claude-config` 中](#share-locals-and-classifiers-across-repositories)。组织策略可以通过 `repo/<name>` 引用它，其他仓库则通过 `org/<name>` 引用它。

5. 将 `.claude/approvals.yml` 合并到 `claude-config` 的默认分支。组织策略默认处于启用状态，因此如果该文件无效，其他仓库中的 **Claude Approvals** 检查也会失败，即使处于观察模式也是如此。

以下模式展示了如何匹配仓库及其文件：

| 模式 | 匹配内容 |
| :- | :- |
| `"org:**"` | 每个仓库的每个文件 |
| `"org:web-*/src/**"` | 名称以 `web-` 开头的仓库中的顶层 `src` 文件夹 |
| `"org:**/.claude/**"` | 每个仓库中任意深度的 `.claude` 文件夹 |
| `"!org:sandbox/**"` | 将 `sandbox` 仓库排除在此规则之外 |
| `"src/**"` | 仅配置仓库中的 `src` 文件夹 |

以下示例默认要求两个人审批，并且对 `REVIEW.md` 或 `.claude/` 下的更改还要求 `acme/security` 中的一人审批：

```yaml theme={null}
# .claude/approvals.yml，位于 claude-config 中
version: 1
mode: observe  # 删除此行以开始强制执行
rules:
  - purpose: "By default, a change takes two people."
    paths: ["org:**", "!org:sandbox/**"]
    verdict: { claude: comments, seats: 2 }
  - purpose: "A change to the review rules takes someone from security."
    paths: ["org:**/.claude/**", "org:**/REVIEW.md", "!org:sandbox/**"]
    nested: inherit
    verdict: { claude: comments, seats: [{ count: 1, from: [acme/security, "!pr/authors"] }] }
```

合并 `.claude/approvals.yml` 后，先测试规则，然后再强制执行：

1. 在没有策略文件的仓库中，创建一个更改了规则所匹配文件的 Pull Request，并查看 **Claude Approvals** 检查。
2. 在 `claude-config` 中，如果文件中有 `mode: observe` 行，请将其删除。
3. 在规则匹配的每个仓库中[将该检查设为必需](https://code.claude.com/docs/zh-CN/approvals-setup.md#enforce-your-policy-and-require-claude-approvals)。

### 组织规则与仓库规则

组织策略是每个仓库根策略文件的父级，因此 `nested` 的工作方式与[任何父级策略文件](#policy-files-in-subdirectories)中相同。

要选择哪些规则优先，请在组织规则上设置 `nested`：

| `nested` | 结果 |
| :- | :- |
| `overwrite`（默认值） | 如果仓库自身带有 `verdict` 的规则适用于某个文件，Approvals 将使用该规则（无论更严格还是更宽松）来替代组织的规则 |
| `inherit` | Pull Request 必须同时满足组织的规则和仓库的规则 |
| `bypass` | 如果组织的规则带有 `verdict` 并适用于某个文件，则对于该文件，它会绕过仓库的规则，包括更严格的规则和标记为 `inherit` 的规则。它也会绕过组织的 `overwrite` 规则 |

### 在多个仓库之间共享 local 和分类器

要在多个仓库的策略文件中使用某个 local 或分类器，请先将其合并到配置仓库中：

* **[Locals](#locals-and-use)**：在组织的策略文件中定义该 local，然后在仓库的策略文件中写入 `"@name"`
* **[自定义分类器](https://code.claude.com/docs/zh-CN/approvals-classifiers.md#add-a-custom-classifier)**：将分类器保存在配置仓库的 `.claude/classifiers/<name>/` 文件夹中，然后在其他仓库的策略文件中写入 `org/<name>`

在删除共享的 local 或分类器之前，请先移除对它的引用，否则 Approvals 会拒绝这些策略文件。

### 更改或关闭组织策略

要改用另一个配置仓库或停止应用组织的规则，请按以下步骤操作：

1. 在各仓库的策略文件中，移除每个指向当前配置仓库的 `"@name"` 和 `org/<name>` 引用，除非您要迁移到的配置仓库定义了相同的名称。
2. 在每个将不再有任何规则的仓库中，[查看 GitHub 如何处理过时的审批，并停止将 **Claude Approvals** 检查设为必需](https://code.claude.com/docs/zh-CN/approvals-setup.md#turn-off-approvals)。
3. 使用 [Owner 角色](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control)或 [Claude Ship Admin 权限](https://code.claude.com/docs/zh-CN/claude-ship.md#delegate-claude-ship-administration)，前往 [**Organization settings > Claude Ship**](https://claude.ai/admin-settings/claude-ship)，并在该 GitHub 组织所在行点击 **Edit**。关闭 **Organization policy**，或请 Owner 选择另一个 **Config repository**。
4. 在每个不再有任何规则的仓库中，撤销 Claude 在未关闭的 Pull Request 上给出的批准审查。

当 **Organization policy** 开关处于关闭状态时，在没有策略文件的仓库中，默认分支上设为必需的 **Claude Approvals** 检查通常会以中性结果结束。GitHub 会将其视为通过。

如果删除组织的策略文件，或从配置仓库中移除 Claude GitHub App，组织的规则也会停止生效。在执行其中任一操作之前，请先完成步骤 1 和 2，并在执行该操作之后完成步骤 4。

### 在多个 GitHub 主机上指定人员

要在跨 GitHub 主机共享的策略文件中指定人员，请为每个主机分别列出每个登录名和团队一次。对于 github.com，在名称前加上 `github:` 前缀；对于其他主机，则加上主机名作为前缀，例如 `[github:acme/security, acme.ghe.com:corp/security]`。对于 `bot:claude` 和 `bot:github-actions` 以外的机器人，请将主机放在最前面，例如 `github:bot:renovate`。在单个主机上，书写名称时无需前缀。

## 策略文件的大小和数量限制

请将每个文件保持在以下限制之内，否则 Approvals 会拒绝它：

| 项目 | 限制 |
| :- | :- |
| 单个策略文件 | 448 KiB |
| 一个文件中的规则 | 512 |
| 一个文件中的 locals | 512 |
| 一条规则中的模式，不计 `"!"` 项 | 256 |
| 覆盖 | 每条规则 16 个，每个文件 128 个 |
| 任何列表中的条目 | 1,024 |
| `purpose` | 1,000 个字符 |
| 一个条件 | 4,096 个字符，八层括号 |
| 数字形式的 `seats`，或集合的 `count` | 16 |
| 一个 `seats` 中的集合 | 8 |
| `resolution` 下的集合 | 16 |
| 一个列表中，或一个 `seats` 所有集合中的团队 | 10 |
| 一个 `use` 下的名称 | 8 |
| 一个文件指定的自定义分类器 | 16 |
| 一个文件请求的不同分类器运行 | 32 |

## Pull Request 大小限制

Approvals 可以评估包含数千个变更文件的 Pull Request，但此时[分类器](https://code.claude.com/docs/zh-CN/approvals-classifiers.md)的结果可能为 [`incomplete`](https://code.claude.com/docs/zh-CN/approvals-classifiers#what-a-rule-sees-when-a-classifier-run-gives-no-answer)。要从分类器获得答案，请拆分该 Pull Request。

在强制执行的策略下，对于更改的文件或提交过多的 Pull Request，GitHub 会将 **Claude Approvals** 检查列为 **Action required**：

* **变更文件**：数量过多，Approvals 无法列出。该检查的标题显示为 **Change too large to evaluate**。请拆分该 Pull Request。
* **提交**：超过 250 个，且某个集合使用 `"!pr/authors"` 排除了作者。标题显示 **Too many commits to tell who wrote it**。请让作者将其压缩为 250 个或更少的提交并强制推送。

每个 Pull Request 适用的策略文件不得超过 64 个，总大小不得超过 1 MiB，计入的是其更改的文件所在目录及各级父目录中的策略文件，根策略文件除外。

超过任一限制时，检查可能显示 **Action required**，并附带 **Too many policy files apply; split the change** 或 **Policy files too large; split the change**。请按目录拆分该 Pull Request，或减少这些策略文件的数量或大小。

## 相关资源

* [设置 Claude Approvals](https://code.claude.com/docs/zh-CN/approvals-setup.md)：启用观察模式、强制执行策略，并将 **Claude Approvals** 检查设为必需
* [Claude Approvals 故障排除](https://code.claude.com/docs/zh-CN/approvals-troubleshooting.md)：修复被检查拒绝的策略文件
* [Claude Approvals 分类器](https://code.claude.com/docs/zh-CN/approvals-classifiers.md)：条件可以读取的分类器，以及如何定义您自己的分类器
