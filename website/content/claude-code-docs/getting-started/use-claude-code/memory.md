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

# Claude 如何记住您的项目

> 使用 CLAUDE.md 或 AGENTS.md 文件为 Claude 提供持久指令，并让 Claude 通过自动记忆自动积累学习。

每个 Claude Code 会话都以全新的上下文窗口开始。CLAUDE.md 文件和自动记忆可以跨会话传递知识：

* **CLAUDE.md 文件**：您编写的指令，为 Claude 提供持久上下文。Claude 也可以读取仓库的 [`AGENTS.md` 文件](#agents-md)来代替 CLAUDE.md
* **自动记忆**：Claude 根据您的更正和偏好自己编写的笔记

本页面涵盖以下内容：

* [编写和组织 CLAUDE.md 文件](#claude-md-files)
* [使用现有 AGENTS.md](#agents-md) 作为您的项目指令
* [使用 `.claude/rules/` 将规则范围限定为特定文件类型](#organize-rules-with-claude/rules/)
* [配置自动记忆](#auto-memory)，以便 Claude 自动记笔记
* [故障排除](#troubleshoot-memory-issues)当指令未被遵循时

## CLAUDE.md 与自动记忆

当您想指导 Claude 的行为时，使用 CLAUDE.md 文件。自动记忆让 Claude 从您的更正中学习，无需手动操作。

| | CLAUDE.md 文件 | 自动记忆 |
| :- | :- | :- |
| **谁编写** | 你 | Claude |
| **包含内容** | 指令和规则 | 学习和模式 |
| **范围** | 项目、用户或组织 | 每个存储库，跨 worktrees 共享 |
| **加载到** | 每个会话 | [启用了自动记忆](#enable-or-disable-auto-memory)的会话，最多加载 [`MEMORY.md`](#how-it-works) 的前 200 行或 25KB |
| **用于** | 编码标准、工作流、项目架构 | 你的偏好、你给 Claude 的更正、Claude 无法从代码中推导的项目上下文 |

Subagents 也可以维护自己的自动记忆。有关详细信息，请参阅 [subagent 配置](https://code.claude.com/docs/zh-CN/sub-agents.md#enable-persistent-memory)。

Claude 将 CLAUDE.md 文件和自动记忆视为上下文，而不是强制执行的配置。要阻止某个操作，无论 Claude 决定什么，请改用 [PreToolUse hook](https://code.claude.com/docs/zh-CN/hooks-guide.md)。您的指令越具体和简洁，Claude 遵循它们的一致性就越高。

## CLAUDE.md 文件

CLAUDE.md 文件是 markdown 文件，用于为 Claude 提供针对项目、您的个人工作流或整个组织的持久指令。您以纯文本编写这些文件；Claude 会在每个会话开始时读取它们。如果您的仓库使用的是 `AGENTS.md`，请参阅 [AGENTS.md](#agents-md)。

### 何时向 CLAUDE.md 添加内容

将 CLAUDE.md 视为记录那些您原本需要反复解释的内容的地方。在以下情况下向其中添加内容：

* Claude 第二次犯同样的错误
* 代码审查发现了 Claude 本应了解的关于此代码库的内容
* 您在聊天中输入了与上一个会话相同的更正或说明
* 新加入的团队成员需要相同的上下文才能高效工作

只保留 Claude 在每个会话中都应掌握的事实：构建命令、约定、项目布局、"始终执行 X"之类的规则。如果某个条目是多步骤流程，或者只对代码库的某一部分有意义，请将其移至 [skill](https://code.claude.com/docs/zh-CN/skills.md) 或[限定路径的规则](#organize-rules-with-claude/rules/)中。[扩展概述](https://code.claude.com/docs/zh-CN/features-overview.md#build-your-setup-over-time)介绍了何时使用各种机制。

### 选择 CLAUDE.md 文件的存放位置

CLAUDE.md 文件可以存放在多个位置，每个位置具有不同的作用域。下表按加载顺序列出这些位置，从作用域最广到最具体，因此项目指令在上下文中出现在用户指令之后。

| 作用域 | 位置 | 用途 | 使用场景示例 | 共享对象 |
| - | - | - | - | - |
| **托管策略** | • macOS：`/Library/Application Support/ClaudeCode/CLAUDE.md` • Linux 和 WSL：`/etc/claude-code/CLAUDE.md` • Windows：`C:\Program Files\ClaudeCode\CLAUDE.md` | 由 IT/DevOps 管理的组织级指令 | 公司编码标准、安全策略、合规要求 | 组织中的所有用户 |
| **用户指令** | `~/.claude/CLAUDE.md`，或您设置为 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars#variables) 的目录中的 `CLAUDE.md` | 适用于所有项目的个人偏好 | 代码风格偏好、个人工具快捷方式 | 仅您自己（所有项目） |
| **项目指令** | `./CLAUDE.md` 或 `./.claude/CLAUDE.md`。关于 `./AGENTS.md` 何时代替它们加载或与它们一起加载，请参阅 [AGENTS.md](#agents-md) | 团队共享的项目指令 | 项目架构、编码标准、常用工作流 | 通过源代码管理共享给团队成员 |
| **本地指令** | `./CLAUDE.local.md` | 个人的项目特定偏好；请添加到 `.gitignore` | 您的沙箱 URL、偏好的测试数据 | 仅您自己（当前项目） |

位于工作目录之上的目录层级中的 CLAUDE.md 和 CLAUDE.local.md 文件会在启动时加载。子目录中的文件按需加载。有关它们何时加载以及完整的解析顺序，请参阅 [CLAUDE.md 文件如何加载](#how-claude-md-files-load)。

对于大型项目，您可以使用[项目规则](#organize-rules-with-claude/rules/)将指令拆分为按主题划分的文件。规则允许您将指令限定到特定的文件类型或子目录。

### 设置项目 CLAUDE.md

项目 CLAUDE.md 可以存放在 `./CLAUDE.md` 或 `./.claude/CLAUDE.md` 中。创建此文件并添加适用于项目所有参与者的指令：构建和测试命令、编码标准、架构决策、命名约定以及常用工作流。这些指令通过版本控制共享，因此请专注于项目级标准，而不是个人偏好。

要确认文件已加载，请在新会话中运行 [`/context all`](https://code.claude.com/docs/zh-CN/commands#all-commands)，并查看 **Memory files** 下的列表。

> [!TIP]
>
> 运行 `/init` 可自动生成初始 CLAUDE.md。Claude 会分析您的代码库，并创建一个包含其发现的构建命令、测试说明和项目约定的文件。如果 CLAUDE.md 已存在，`/init` 会建议改进，而不是覆盖它。之后再补充 Claude 自己无法发现的指令来完善它。
>
> 如果想改用交互式的多阶段流程，请在运行 `/init` 之前将 `CLAUDE_CODE_NEW_INIT` 环境变量设置为 `1`。您可以在 shell 中设置，也可以在设置文件的 `env` 块中设置，如[设置环境变量](https://code.claude.com/docs/zh-CN/env-vars.md#set-environment-variables)所示。设置该变量后，`/init` 会询问要设置哪些内容：CLAUDE.md 文件、skill 和 hook。随后它会使用子代理探索您的代码库，通过后续问题补全缺失信息，并在写入任何文件之前提供一份可供审阅的方案。该变量只改变 `/init` 的运行方式，因此您可以保持其设置状态。

### 编写有效的指令

Claude 将 CLAUDE.md 文件视为上下文，而不是强制执行的配置，因此指令的编写方式会影响 Claude 遵循它们的可靠程度。请编写足够具体、可以验证的指令：

* 使用"使用 2 个空格缩进"，而不是"正确格式化代码"
* 使用"提交前运行 `npm test`"，而不是"测试您的更改"
* 使用"API 处理程序位于 `src/api/handlers/`"，而不是"保持文件井然有序"

保持文件简短、有条理且一致：

* **大小**：每个 CLAUDE.md 文件的目标是少于 200 行。较长的文件会消耗更多上下文并降低遵循程度。将仅对代码库部分内容有意义的指令移至[限定路径的规则](#path-specific-rules)中，这些规则仅在 Claude 处理匹配的文件时加载。[导入](#import-additional-files)可以帮助您组织较长的文件，但不会降低其上下文开销，因为被导入的文件会与导入它们的 CLAUDE.md 一起加载。
* **结构**：使用 markdown 标题和项目符号对相关指令进行分组。与密集的段落相比，条理清晰的章节更便于 Claude 遵循。
* **一致性**：如果两条指令相互矛盾，Claude 可能会任意选择其中一条。请定期检查您的 CLAUDE.md 文件、子目录中嵌套的 CLAUDE.md 文件以及 [`.claude/rules/`](#organize-rules-with-claude/rules/)，删除过时或冲突的指令。如果希望 Claude 帮您找出这些指令，请[运行提示词审计](#audit-your-instruction-files)。

#### 审计您的指令文件

要让 Claude 检查您的指令文件中是否存在过时或冲突的内容，请在会话中运行 `/doctor prompt-audit`。Claude 会查找诸如为旧模型编写的指令、对不存在的文件或命令的引用，以及相互矛盾的文件等问题。您会获得一份包含发现的问题及建议编辑的报告，在您要求 Claude 应用这些编辑之前，您的文件不会有任何更改。

默认情况下，审计涵盖您的 CLAUDE.md、CLAUDE.local.md 和 AGENTS.md 文件，以及 `.claude/` 和 `~/.claude/` 下的规则、skill、命令、子代理和输出样式。如果只想审计某个文件或目录，请传入其路径，例如 `/doctor prompt-audit .claude/skills/deploy`。

审计通过内置的 `/claude-api` skill 运行。当该 skill 在 [`skillOverrides`](https://code.claude.com/docs/zh-CN/skills#override-skill-visibility-from-settings) 中被关闭，或通过 [`disableBundledSkills`](https://code.claude.com/docs/zh-CN/settings-reference#disablebundledskills) 被关闭时，审计不可用。`/doctor prompt-audit` 需要 Claude Code v2.1.283 或更高版本。

### 导入其他文件

CLAUDE.md 文件可以使用 `@path/to/import` 语法导入其他文件。被导入的文件会被展开，并与引用它们的 CLAUDE.md 一起加载到上下文中。

相对路径相对于包含导入语句的文件进行解析，而不是相对于工作目录。被导入的文件可以递归地导入其他文件，最大深度为四层。

> [!NOTE]
>
> 在 Windows 上，请使用正斜杠编写导入路径，例如 `@C:/Users/me/docs/api-conventions.md`。如果您使用反斜杠分隔文件夹，该文件将不会被加载。

要导入路径中包含空格的文件，请在每个空格前加上反斜杠。如果没有反斜杠，路径会在第一个空格处结束，即使导入语句单独占一行也是如此。用引号括起来的路径无论是否带有反斜杠，都根本不会被导入。以下导入会从名为 `Design Docs` 的文件夹中加载一个文件：

```text theme={null}
- API 约定 @Design\ Docs/api-conventions.md
```

导入解析会跳过 Markdown 代码片段和围栏代码块。如果要在 CLAUDE.md 中提及某个路径而不导入它，请将其用反引号括起来：写成 `` `@README.md` `` 会保持文本原样，而反引号之外的 `@README.md` 会导入该文件。

要引入 README、package.json 和工作流指南，请在 CLAUDE.md 中的任意位置使用 `@` 语法引用它们：

```text theme={null}
参阅 @README.md 了解项目概述，参阅 @package.json 了解此项目可用的 npm 命令。

# 附加说明
- git 工作流 @docs/git-instructions.md
```

对于不应签入版本控制的私有项目偏好，请在项目根目录创建 `CLAUDE.local.md`。它会与 `CLAUDE.md` 一起加载，并以相同方式处理。请将 `CLAUDE.local.md` 添加到 `.gitignore` 中，以免它被提交。

如果您在同一仓库的多个 git worktree 中工作，被 gitignore 的 `CLAUDE.local.md` 只存在于您创建它的那个 worktree 中。要在多个 worktree 之间共享个人指令，请改为从主目录导入文件：

```text theme={null}
# 个人偏好
- @~/.claude/my-project-instructions.md
```

> [!WARNING]
>
> 当项目级记忆文件中的导入路径解析到工作目录之外时（例如上面的主目录导入），该导入即为外部导入。当您首次在包含外部导入的项目中启动交互式终端会话时，Claude Code 会显示一个列出这些文件的批准对话框。如果您拒绝，这些导入将保持禁用状态，且该对话框不会再次出现。
>
> Claude Code 显示此对话框是为了保护您免受他人提交到共享项目中的文件的影响。用户作用域的记忆文件（例如 `~/.claude/CLAUDE.md` 和 `~/.claude/rules/`）是您自己编写的文件。除桌面端的 [Cowork](https://claude.com/product/cowork) 会话外，Claude Code 会在不显示对话框的情况下加载其中的导入，并像信任您的其他个人配置一样信任它们。

### CLAUDE.md 文件如何加载

Claude Code 会从您当前的工作目录及其上级目录中加载 `CLAUDE.md` 和 `CLAUDE.local.md`。如果您在 `/app` 中启动，请将指令放在 `/app/CLAUDE.md` 而不是 `/CLAUDE.md` 中，因为 Claude Code 在检查父目录时会跳过文件系统根目录。

所有发现的文件都会被拼接到上下文中，而不是相互覆盖。在整个目录树中，内容按从最高层目录到您的工作目录的顺序排列，因此离您启动 Claude 的位置越近的指令越晚被读取。在每个目录内，`CLAUDE.local.md` 会追加在 `CLAUDE.md` 之后，因此您的个人备注是 Claude 在该层级最后读取的内容。

Claude 还会发现当前工作目录下子目录中的 `CLAUDE.md` 和 `CLAUDE.local.md` 文件。Claude Code 不会在启动时加载它们，而是在 Claude 读取、写入或编辑该子目录中的其他文件时加载每个文件。读取包括使用[算作读取](https://code.claude.com/docs/zh-CN/tools-reference.md#edit-tool-behavior)的 Bash 命令查看文件，例如对单个文件执行 `cat` 或 `head`。关于 `.claude/worktrees/` 下 worktree 中的文件，请参阅[使用 worktree 隔离子代理](https://code.claude.com/docs/zh-CN/worktrees.md#isolate-subagents-with-worktrees)。

例如，如果您的仓库是 `shop/`，并且您在 `shop/api/` 中启动 Claude Code，文件会在两个不同的时间加载：

* **启动时**：Claude Code 首先加载仓库级的 `shop/CLAUDE.md`，然后加载 `shop/api/CLAUDE.md`，再加载您在 `shop/api/CLAUDE.local.md` 中的个人备注。
* **之后**：当 Claude 读取、写入或编辑 `tests/` 中的其他文件时，Claude Code 会加载 `shop/api/tests/CLAUDE.md`。

下图展示了这些文件各自的位置以及加载时间：

![嵌套目录 shop、api 和 tests 的示意图。在 api 中启动时会在启动阶段加载三个文件，先加载顶层目录的文件。tests 中的文件会在 Claude 读取、写入或编辑该目录中的文件时加载。](https://mintcdn.com/claude-code/gL7ZNMqlDOLl_1GR/images/claude-md-load-order.svg?fit=max\&auto=format\&n=gL7ZNMqlDOLl_1GR\&q=85\&s=698853fa3c591719fc431f6c2481a59f)

如果您在大型 monorepo 中工作，而其他团队的 CLAUDE.md 文件被加载进来，请使用 [`claudeMdExcludes`](#exclude-specific-claude-md-files) 跳过它们。有关根目录和各目录 CLAUDE.md 文件及规则的完整布局，请参阅 [Monorepo 和大型仓库](https://code.claude.com/docs/zh-CN/large-codebases.md#layer-claude-md-files-by-directory)。

CLAUDE.md 文件中的块级 HTML 注释（`<!-- maintainer notes -->`）会在内容注入 Claude 的上下文之前被移除。您可以使用它们为人类维护者留下备注，而无需为此消耗上下文 token。代码块内的注释会被保留。当您使用 Read 工具直接打开 CLAUDE.md 文件时，注释仍然可见。

#### 从其他目录加载

`--add-dir` 标志可让 Claude 访问主工作目录之外的其他目录。默认情况下，不会加载这些目录中的 CLAUDE.md 文件。

要同时加载其他目录中的记忆文件，请设置 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD` 环境变量：

```bash theme={null}
CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1 claude --add-dir ../shared-config
```

这种内联形式会在 Bash 或 Zsh 中为该次启动设置该变量。要使其在每个会话中保持开启，请按照[设置环境变量](https://code.claude.com/docs/zh-CN/env-vars.md#set-environment-variables)中所示，将其添加到 `~/.claude/settings.json` 的 `env` 块中。

设置该变量后，Claude Code 会加载其他目录中的 `CLAUDE.md`、`.claude/CLAUDE.md`、`CLAUDE.local.md` 和 `.claude/rules/*.md` 文件，但设置了 [`paths` 字段](#path-specific-rules)的规则除外。如果您从 [`--setting-sources`](https://code.claude.com/docs/zh-CN/cli-reference) 中排除了 `local`，则会跳过 `CLAUDE.local.md`。

### 使用 `.claude/rules/` 组织规则

对于较大的项目，您可以使用 `.claude/rules/` 目录将指令组织到多个文件中。这使指令保持模块化，更便于团队维护。规则还可以[限定到特定文件路径](#path-specific-rules)，从而仅在 Claude 处理匹配的文件时才加载到上下文中，减少干扰并节省上下文空间。

> [!NOTE]
>
> 规则会在每个会话中或在打开匹配文件时加载到上下文中。对于无需始终保留在上下文中的特定任务指令，请改用 [skill](https://code.claude.com/docs/zh-CN/skills.md)，skill 仅在您调用它们或 Claude 判断它们与您的提示词相关时才会加载。

#### 设置规则

将 markdown 文件放在项目的 `.claude/rules/` 目录中。每个文件应涵盖一个主题，并使用描述性的文件名，例如 `testing.md` 或 `api-design.md`。所有 `.md` 文件都会被递归发现，因此您可以将规则组织到 `frontend/` 或 `backend/` 等子目录中：

```text theme={null}
your-project/
├── .claude/
│   ├── CLAUDE.md           # 主要项目指令
│   └── rules/
│       ├── code-style.md   # 代码风格指南
│       ├── testing.md      # 测试约定
│       └── security.md     # 安全要求
```

没有 [`paths` frontmatter](#path-specific-rules) 的规则会在启动时加载，其优先级与 `.claude/CLAUDE.md` 相同。

子目录中的 `.claude/rules/` 文件会像该子目录的 CLAUDE.md 一样[按需](#how-claude-md-files-load)加载。

如果您从 [`--setting-sources`](https://code.claude.com/docs/zh-CN/cli-reference) 中排除了 `project`，则会跳过项目规则。在 v2.1.211 之前，按需加载的规则（包括限定路径的规则和嵌套 `.claude/rules/` 目录中的规则）即使在排除了 `project` 时也会加载。

#### 特定路径规则

可以使用带有 `paths` 字段的 YAML frontmatter 将规则限定到特定文件。这些条件规则仅在 Claude 处理与指定模式匹配的文件时才适用。

```markdown theme={null}
---
paths:
  - "src/api/**/*.ts"
---

# API 开发规则

- 所有 API 端点都必须包含输入验证
- 使用标准的错误响应格式
- 包含 OpenAPI 文档注释
```

当 Claude 对匹配的文件使用 Read、Write 或 Edit 工具时，限定路径的规则会被加载。当 Claude 使用[算作读取](https://code.claude.com/docs/zh-CN/tools-reference.md#edit-tool-behavior)的 Bash 命令（例如对单个文件执行 `cat` 或 `head`）查看匹配的文件时，该规则也会加载。

如果 Claude 使用 `sed -i` 等 shell 命令更改匹配的文件，则限定路径的规则不会加载。要让 Claude 在进行这些更改时也获得该规则的指令，请将这些指令放入[在会话开始时加载](#set-up-rules)的规则中。

`paths` 中的每个模式都相对于规则的基准目录：

* **项目规则**：包含该规则所在 `.claude` 文件夹的目录
* **[用户级规则](#user-level-rules)**：会话的[主工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)

要让限定路径的规则对同级 git worktree 中的文件加载，请在该 worktree 中启动 Claude Code，或[使用 `/cd` 将会话移至该处](https://code.claude.com/docs/zh-CN/permissions#move-the-session-to-another-directory)。

在 `paths` 字段中使用 glob 模式，可按扩展名、目录或任意组合匹配文件：

| 模式 | 匹配 |
| - | - |
| `**/*.ts` | 基准目录下任意位置的 `.ts` 文件 |
| `src/**/*` | 基准目录的 `src/` 下的所有文件 |
| `*.md` | 基准目录下任意位置的 `.md` 文件 |
| `/*.md` | 直接位于基准目录中的 `.md` 文件，不包括子文件夹中的文件 |
| `src/components/*.tsx` | 直接位于基准目录的 `src/components/` 中的 `.tsx` 文件，不包括子文件夹中的文件 |

glob 语法将 `[` 视为方括号表达式（例如 `[abc]`）的开始。如果模式中的 `[` 无法被解读为方括号表达式，例如 `photos [2024/**`，则该模式无效：它不匹配任何内容，而该规则的其他模式仍可正常工作。要匹配文件名中的字面 `[`，请在单引号内对其进行转义，例如 `'photos \[2024/**'`。

您可以指定多个模式，并使用大括号展开在一个模式中匹配多个扩展名：

```markdown theme={null}
---
paths:
  - "src/**/*.{ts,tsx}"
  - "lib/**/*.ts"
  - "tests/**/*.test.ts"
---
```

每个大括号组都会使展开后的模式数量成倍增加：`src/*.{ts,tsx}` 展开为两个模式，`{a,b}/{c,d}/*.{ts,tsx}` 展开为八个。为了限制展开规模，一条规则的整个 `paths` 列表共享一个预算：1,000 个展开后的模式和 4 MiB，不含大括号的模式不计入该预算。

对于任何会超出预算的模式，Claude Code 会不加展开地使用它，其中的字面大括号不匹配任何文件。

#### 规则 frontmatter 参考

在文件顶部的 `---` 标记之间使用 YAML [frontmatter](https://code.claude.com/docs/zh-CN/glossary.md#frontmatter) 配置规则。`paths` 是 Claude Code 从规则中读取的唯一字段；其他任何字段都会被忽略且不报错。Claude Code 会在将规则加载到上下文之前移除 frontmatter。

| 字段 | 必填 | 描述 |
| :- | :- | :- |
| `paths` | 否 | [将规则限定到匹配文件](#path-specific-rules)的 glob 模式。接受 YAML 列表或以逗号分隔的字符串 |

如果标记之间的 YAML 无法解析，Claude Code 会忽略 frontmatter，并将该规则视为没有 `paths` 来加载。运行 `claude --debug` 可查看解析错误。

#### 使用符号链接在项目间共享规则

`.claude/rules/` 目录支持符号链接，因此您可以维护一组共享规则，并将其链接到多个项目中。

Claude Code 会将目标位于工作目录之外的符号链接视为[外部导入](#import-additional-files)。在您为该项目批准外部导入之前，链接的规则不会加载；批准之后，也只有不带 [`paths` 字段](#path-specific-rules)的规则会加载。如果要在无需该批准的情况下加载共享规则，请将它们保存在 [`~/.claude/rules/`](#user-level-rules) 中，这样它们会适用于您机器上的每个项目。

此示例同时链接了一个共享目录和一个单独的文件：

```bash theme={null}
ln -s ~/shared-claude-rules .claude/rules/shared
ln -s ~/company-standards/security.md .claude/rules/security.md
```

如果您将 `.claude/rules/` 或 `CLAUDE.md` 符号链接指向网络路径，例如 UNC 共享 `\\server\share`，或 `/net` 或 `/Network` 下的路径，则链接的指令不会加载。Claude Code 不会跟随该链接，因为查找此类路径可能会联系其指定的主机。`\\wsl$` 路径不算作网络路径。

#### 用户级规则

`~/.claude/rules/` 中的个人规则适用于您机器上的每个项目。如果您设置了 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars#variables)，请改为将它们保存在 `$CLAUDE_CONFIG_DIR/rules/` 文件夹中。要继续使用现有规则，请将该文件夹设为指向 `~/.claude/rules` 的符号链接。

将个人规则用于您希望在每个项目中都生效的偏好：

```text theme={null}
~/.claude/rules/
├── preferences.md    # 您的个人编码偏好
└── workflows.md      # 您偏好的工作流
```

Claude Code 会在项目规则之前加载用户级规则，因此项目规则在 Claude 上下文中出现的位置晚于用户规则。两组规则都不会覆盖对方：如果用户规则与项目规则冲突，Claude 可能会遵循其中任意一条，因此请保持两者一致。

### 为大型团队管理 CLAUDE.md

对于在多个团队中部署 Claude Code 的组织，您可以集中管理指令，并控制加载哪些 CLAUDE.md 文件。

#### 部署组织级 CLAUDE.md

组织可以部署一个集中管理的 CLAUDE.md，适用于机器上的所有用户。开发者可以使用 `claudeMdExcludes` 设置[排除其他 CLAUDE.md 文件](#exclude-specific-claude-md-files)，但不能排除此文件。如果开发者在完全关闭 CLAUDE.md 加载的情况下启动会话，则该会话也不会加载托管内容。请将该文件用于指导，并使用 `permissions.deny` 等[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)来强制执行规则。

**1. 在托管策略位置创建文件**

* macOS：`/Library/Application Support/ClaudeCode/CLAUDE.md`
* Linux 和 WSL：`/etc/claude-code/CLAUDE.md`
* Windows：`C:\Program Files\ClaudeCode\CLAUDE.md`

**2. 使用您的配置管理系统进行部署**

使用 MDM、组策略、Ansible 或类似工具将文件分发到开发者的机器上。

`claudeMd` 键允许您将托管 CLAUDE.md 内容直接放在 `managed-settings.json` 中，而无需部署单独的文件。

**作用域**：机器上的所有用户，适用于任何仓库。对于特定仓库的指导，请改为提交项目 CLAUDE.md。

**优先级**：与托管 CLAUDE.md 文件相同。在用户和项目 CLAUDE.md 之前加载。

**生效位置**：仅限托管设置和策略设置。在用户、项目或本地设置中设置 `claudeMd` 不会产生任何效果。

以下示例直接在托管设置文件中添加行为指令：

```json theme={null}
{
  "claudeMd": "Always run `make lint` before committing.\nNever push directly to main."
}
```

托管 CLAUDE.md 和[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)的用途不同。请使用设置进行技术性强制执行，使用 CLAUDE.md 提供行为指导：

| 关注点 | 配置位置 |
| :- | :- |
| 阻止特定工具、命令或文件路径 | 托管设置：`permissions.deny` |
| 强制执行沙箱隔离 | 托管设置：`sandbox.enabled` |
| 环境变量和 API 提供商路由 | 托管设置：`env` |
| 登录方式和组织限制 | 托管设置：`forceLoginMethod`、`forceLoginOrgUUID` |
| 代码风格和质量指南 | 托管 CLAUDE.md |
| 数据处理和合规提醒 | 托管 CLAUDE.md |
| 针对 Claude 的行为指令 | 托管 CLAUDE.md |

设置规则由客户端强制执行，无论 Claude 决定做什么。CLAUDE.md 指令会影响 Claude 的行为，但并不是硬性的强制执行层。

#### 排除特定 CLAUDE.md 文件

在大型 monorepo 中，上级目录的 CLAUDE.md 文件可能包含与您的工作无关的指令。`claudeMdExcludes` 设置允许您按路径或 glob 模式跳过特定文件。您无法使用 `claudeMdExcludes` 排除[托管 CLAUDE.md 文件](#deploy-organization-wide-claude-md)。

此示例排除了父文件夹中的顶层 CLAUDE.md 和一个规则目录。请将其添加到 `.claude/settings.local.json` 中，使排除仅在您的机器上生效：

```json theme={null}
{
  "claudeMdExcludes": [
    "**/monorepo/CLAUDE.md",
    "/home/user/monorepo/other-team/.claude/rules/**"
  ]
}
```

模式使用 glob 语法与绝对文件路径进行匹配。您可以在任何[设置层级](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中配置 `claudeMdExcludes`：用户、项目、本地或托管策略。数组会在各层级之间合并。

要排除通过[符号链接](#share-rules-across-projects-with-symlinks)访问的规则文件（无论链接的是文件本身还是其所在目录），可以针对以下任一路径编写模式：该文件在 `.claude/rules/` 下的路径，或其链接目标。与任一路径匹配的模式都会排除该文件。在 v2.1.239 之前，只有与链接目标匹配的模式才能排除该文件。

## AGENTS.md

Claude Code 可以将 [`AGENTS.md`](https://code.claude.com/docs/zh-CN/glossary#agents-md) 作为您的项目说明读取，因此已为其他编码代理设置的存储库无需添加 `CLAUDE.md`、导入或设置即可工作。此表显示了存储库中指令文件的每种组合下 Claude 默认读取的内容：

| 您的存储库有 | Claude 读取 |
| :- | :- |
| 一个 `AGENTS.md`，且在您的工作目录或其上方没有 `CLAUDE.md` 或 `CLAUDE.local.md` | 您的 `AGENTS.md` |
| 一个 `AGENTS.md` 和一个 `CLAUDE.md` 或 `CLAUDE.local.md` 在您的工作目录或其上方 | 仅您的 `CLAUDE.md` 文件 |
| 一个已[导入 `AGENTS.md`](#share-one-file-with-other-coding-tools)的 `CLAUDE.md` | 您的 `CLAUDE.md`，通过导入包含 `AGENTS.md` |

要更改默认值，例如让 Claude 始终读取两个文件、仅读取 `CLAUDE.md` 或仅读取您组织的托管说明，请[更改 **Project instructions** 设置](#choose-which-instruction-files-load)。

> [!NOTE]
>
> 直接读取 `AGENTS.md` 需要 Claude Code v2.1.277 或更高版本。在某些会话中 Claude [无法读取 `AGENTS.md`](#when-agents-md-support-is-unavailable)，因此请[从 `CLAUDE.md` 中导入它](#share-one-file-with-other-coding-tools)。

### Claude Code 何时读取 AGENTS.md

默认情况下，Claude 仅在您的工作目录或其上方没有 `CLAUDE.md` 时才读取 `AGENTS.md`。以下是此检查中计数的文件：

* **会被计入，因此 Claude 会读取它们而不是 `AGENTS.md`**：位于您的工作目录或其上级目录中的 `CLAUDE.md`、`.claude/CLAUDE.md` 或 `CLAUDE.local.md`
* **不计数，并继续与 `AGENTS.md` 一起加载**：您的 `~/.claude/CLAUDE.md`、您组织的托管 `CLAUDE.md` 和 `.claude/rules/` 文件

当没有计数时，以下是 Claude 读取的内容：

* **在会话开始时**：您的工作目录和其上方目录中的每个 `AGENTS.md` 和 `.claude/AGENTS.md`
* **当 Claude 在子目录中工作时**：当 Claude 使用 Read 工具打开该处的文件且该子目录没有三个 `CLAUDE.md` 文件中的任何一个时，子目录的 `AGENTS.md`
* **在每个 `AGENTS.md` 内**：[`@path` 导入](#import-additional-files)被展开，[`claudeMdExcludes`](#exclude-specific-claude-md-files) 模式适用，[启动时不带项目说明](https://code.claude.com/docs/zh-CN/sub-agents.md#what-loads-at-startup)的子代理启动时同样不带这些文件
* **不读取**：`AGENTS.local.md`、`AGENTS.override.md` 或 `.agents/` 目录下的任何内容

> [!NOTE]
>
> 因为 `CLAUDE.local.md` 也算在内，在依赖 `AGENTS.md` 的项目中添加一个来保留您自己的未提交说明会停止 Claude 为您读取 `AGENTS.md`。要保留您的 `CLAUDE.local.md` 并仍然让 Claude 读取 `AGENTS.md`，请将 **Project instructions** 设置为 [`claude-md-and-agents-md`](#choose-which-instruction-files-load)。

### 选择加载哪些说明文件

要更改 Claude 读取的文件，请在终端会话中键入 `/config` 以打开设置面板，然后将 **Project instructions** 设置为以下值之一：

| 值 | Claude 读取的内容 |
| :- | :- |
| `claude-md-or-agents-md` | 您的 `CLAUDE.md` 文件，或当您的工作目录或其上方没有 `CLAUDE.md` 或 `CLAUDE.local.md` 时您的 `AGENTS.md` 文件。这是默认值 |
| `claude-md-and-agents-md` | 您的 `CLAUDE.md` 和 `AGENTS.md` 文件一起，每个目录的 `CLAUDE.md` 文件首先，其 `AGENTS.md` 在之后。Claude Code 跳过已加载的 `AGENTS.md`，因此您的 `CLAUDE.md` 导入或符号链接到的 `AGENTS.md` 不会被读取两次 |
| `claude-md` | 仅您的 `CLAUDE.md` 文件 |
| `managed-only` | 启动时仅读取托管 `CLAUDE.md` 和[自动记忆](#auto-memory)。您的项目、本地和用户 `CLAUDE.md` 文件、您的 `.claude/rules/` 文件和每个 `AGENTS.md` 都被排除在外。子目录的 `CLAUDE.md` 和 `.claude/rules/` 文件以及[路径范围规则](#path-specific-rules)仍会按需加载 |

您也可以在设置文件中设置该值，而不是在 `/config` 中。将其添加到 [`pluginConfigs`](https://code.claude.com/docs/zh-CN/settings-reference#pluginconfigs) 中的 `cc-plugin-agents-md@builtin` 下，这是读取 `AGENTS.md` 的内置插件的 ID。Claude Code 从 `~/.claude/settings.json`、`--settings` 文件或[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中读取该条目，并在项目和本地设置文件中忽略它。此示例让 Claude 读取两个文件：

```json settings.json theme={null}
{
  "pluginConfigs": {
    "cc-plugin-agents-md@builtin": {
      "options": { "instructionFiles": "claude-md-and-agents-md" }
    }
  }
}
```

在 v2.1.285 之前，该插件的 ID 是 `agents-md@builtin`，并且 Claude Code 会忽略 `cc-plugin-agents-md@builtin` 下的条目。如果早期版本也会读取您的设置文件，请在其中使用 `agents-md@builtin`。Claude Code v2.1.285 及更高版本会读取任一 ID 下的条目。

您的更改从您发送的下一条消息和每个新会话中应用。

### 当 AGENTS.md 支持不可用时

在这些会话中，Claude 仅读取 `CLAUDE.md` 文件，**Project instructions** 不会出现在 `/config` 设置面板中：

* 您使用的是 v2.1.277 之前的 Claude Code 版本
* 您使用 `/plugin` 禁用了读取 `AGENTS.md` 的内置插件
* 在某些情况下，这是您[从 v2.1.276 或更早版本升级](https://code.claude.com/docs/zh-CN/env-vars.md#first-session-after-an-install-or-upgrade)后的第一个会话。Claude 从您的下一个会话开始读取 `AGENTS.md`

在 v2.1.281 之前，某些会话，例如在 Amazon Bedrock 上或禁用遥测的会话，仅读取 `CLAUDE.md` 文件。在这些版本上，更新 Claude Code。要在这些会话中向 Claude 提供您的 `AGENTS.md`，请[从 `CLAUDE.md` 中导入它](#share-one-file-with-other-coding-tools)。

### AGENTS.md 与 CLAUDE.md 的区别

通过 **Project instructions** 设置读取的 `AGENTS.md` 与 `CLAUDE.md` 在以下方面有所不同：

| | `CLAUDE.md` | 通过设置读取的 `AGENTS.md` |
| :- | :- | :- |
| 当设置了 [`CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD`](#load-from-additional-directories) 时，您使用 `--add-dir` 添加的目录 | 它们的 `CLAUDE.md` 加载 | 它们的 `AGENTS.md` 不加载 |
| `@path` 导入工作目录外的文件 | 交互式终端会话启动时，Claude Code 会要求您批准[外部导入](#import-additional-files) | 仅在您已为此项目批准外部导入时加载，无提示 |

### 删除早期的 AGENTS.md 解决方案

如果您在 Claude Code 自行读取 `AGENTS.md` 之前设置它来读取 `AGENTS.md`，以下是对每个常见设置的处理方法：

* **包含 `@AGENTS.md` 的 `CLAUDE.md`**：您可以保留它。如果 `CLAUDE.md` 不包含其他内容，请删除它，或如果您的某些会话[无法直接加载 `AGENTS.md`](#when-agents-md-support-is-unavailable)，请保留它。
* **告诉 Claude 用词语读取 `AGENTS.md` 的 `CLAUDE.md`**：仅当 Claude 决定打开文件时，它才会看到 `AGENTS.md`。删除 `CLAUDE.md` 以便 Claude 直接读取 `AGENTS.md`，或用 `@AGENTS.md` 导入替换该句子。
* **符号链接到 `AGENTS.md` 的 `CLAUDE.md`**：无，或删除符号链接。无论哪种方式，Claude 都会读取内容一次。
* **打印 `AGENTS.md` 的 `SessionStart` hook**：删除它。一旦 Claude 直接读取 `AGENTS.md`，该 hook 会向上下文添加第二个副本。

### 与其他编码工具共享一个文件

当 Claude 不直接读取您的 `AGENTS.md` 时，您仍然可以通过在其旁边的 `CLAUDE.md` 中放置 `@AGENTS.md` 导入来将其保留为每个工具共享的一个文件。当您的项目也有 `CLAUDE.md` 时、当您已将 **Project instructions** 设置为 `claude-md` 时，或在[无法加载 `AGENTS.md`](#when-agents-md-support-is-unavailable)的会话中执行此操作。

在导入下方添加任何 Claude 特定的说明：

```markdown CLAUDE.md theme={null}
@AGENTS.md

## Claude Code

Use plan mode for changes under `src/billing/`.
```

如果您不需要 Claude 特定的内容，符号链接也可以工作：

```bash theme={null}
ln -s AGENTS.md CLAUDE.md
```

该命令在成功时不打印任何输出。在选择符号链接而不是导入之前，请检查这些约束：

* **编辑**：Claude 通过链接读取 `CLAUDE.md`，但 Edit 和 Write 工具[拒绝通过符号链接写入](https://code.claude.com/docs/zh-CN/errors.md#refusing-after-a-symlink-changed)，拒绝指示 Claude 编辑链接的目标 `AGENTS.md`
* **Windows**：如果您或克隆存储库的任何人在 Windows 上工作，请改用 `@AGENTS.md` 导入。在那里创建符号链接需要管理员权限或开发人员模式，Git 会将提交的符号链接检出为纯文本文件，除非启用了 `core.symlinks`，这会使该克隆具有一行 `CLAUDE.md` 代替您的说明

使用任一方法，在您的下一个会话中运行 `/context all` 并确认 `CLAUDE.md` 出现在 **Memory files** 下。

### 从其他工具迁移说明

运行 [`/init`](https://code.claude.com/docs/zh-CN/commands#all-commands) 会读取其他工具的说明文件并将相关部分合并到生成的 `CLAUDE.md` 中：

* `.cursor/rules/` 或 `.cursorrules` 中的 Cursor 规则
* `.github/copilot-instructions.md` 中的 Copilot 规则
* 设置 `CLAUDE_CODE_NEW_INIT=1` 时：`AGENTS.md`、`.devin/rules/`、`.windsurf/rules/` 或 `.windsurfrules`，以及 `.clinerules`

您也可以运行 [`/import`](https://code.claude.com/docs/zh-CN/commands) 将支持的编码 Agent 的配置引入 Claude Code，这会将 `AGENTS.md` 等说明文件的一次性副本追加到匹配的 `CLAUDE.md`，并携带 MCP 服务器、命令、子代理和 skill。

## 自动记忆

自动记忆让 Claude 跨会话积累知识，无需你编写任何内容。在工作时，Claude 为自己保存四种笔记。Claude 在记忆文件的 frontmatter 中用 `type` 字段记录类型：

* `user`：你的角色、专业知识和工作偏好
* `feedback`：你给 Claude 的更正和你确认的方法
* `project`：正在进行的工作、截止日期和 Claude 无法从代码或 git 历史推导的决策
* `reference`：在项目外查找信息的位置，例如问题跟踪器或仪表板

Claude 跳过任何它可以从代码库推导的内容，例如架构、文件路径或调试修复。它也跳过你的 CLAUDE.md 文件已经说过的任何内容。

Claude 不会每个会话都保存内容。它根据信息在未来对话中是否有用来决定什么值得记住。

### 启用或禁用自动记忆

自动记忆在本地会话中默认开启。在 [Claude Tag](https://claude.com/docs/claude-tag/overview) 会话之外，[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#how-each-session’s-config-is-assembled)中的会话默认关闭自动记忆。

要切换它，在会话中打开 `/memory` 并使用自动记忆切换，它将 `autoMemoryEnabled` 保存到您的用户设置 `~/.claude/settings.json`。

在以下会话中，该切换可以关闭自动记忆，但无法将其重新开启：

* [后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)
* 由另一个 Claude Code 会话启动的会话，例如 Claude 通过其 Bash 工具运行 `claude` 时

在这些会话中自动记忆关闭时，切换显示为 `off · can't be turned on here; use a session started outside Claude Code`。要重新开启自动记忆，请直接在终端中运行 `claude`，并在该会话中使用 `/memory` 切换。

要为单个项目关闭它，请将 `autoMemoryEnabled` 设置项添加到[您的会话所加载](https://code.claude.com/docs/zh-CN/settings.md#where-claude-code-keeps-the-local-file-in-a-git-repository)的项目设置文件中：

```json theme={null}
{
  "autoMemoryEnabled": false
}
```

要通过环境变量禁用自动记忆，设置 `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`。

### 存储位置

每个项目在 `~/.claude/projects/<project>/memory/` 获得自己的记忆目录。`<project>` 路径来自 git 存储库，因此同一存储库中的所有 worktrees 和子目录共享一个自动记忆目录。在 git 存储库外，改用项目根目录。

如果你在 `CLAUDE_CONFIG_DIR` 旁边设置 [`CLAUDE_CODE_PROJECT_DIR_NAME`](https://code.claude.com/docs/zh-CN/sessions#name-the-project-directory-yourself)，Claude Code 会使用该名称作为 `<config dir>/projects/` 下的 `<project>` 目录，无论你在哪个存储库中启动它，因此使用该配置目录启动的项目共享一个自动记忆目录。需要 Claude Code v2.1.234 或更高版本。

要将自动记忆存储在不同位置，在你的 `settings.json` 中设置 `autoMemoryDirectory`。它从任何[设置范围](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)读取：用户、项目、本地、策略或 `--settings`。

```json theme={null}
{
  "autoMemoryDirectory": "~/my-custom-memory-dir"
}
```

该值必须是绝对路径或以 `~/` 开头。

当在项目的 `.claude/settings.json` 或 `.claude/settings.local.json` 中设置时，Claude Code 在与[设置文件中的 hooks 相同的工作区信任规则](https://code.claude.com/docs/zh-CN/permissions.md#what-runs-before-you-trust-a-folder)下遵守它。当 [`permissions.blockReadsOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockreadsoutsideworkingdirectories) 开启时，Claude Code 不从[存储库提供的设置文件](https://code.claude.com/docs/zh-CN/permissions.md#when-your-local-settings-file-needs-trust)选择的目录加载自动记忆，也不向其保存任何内容，无论该目录位于何处。

目录包含一个 `MEMORY.md` 索引和每个记忆一个主题文件：

```text theme={null}
~/.claude/projects/<project>/memory/
├── MEMORY.md           # Index, one line per memory, loaded at session start
├── user_role.md        # One memory
├── feedback_testing.md # One memory
└── ...                 # Any other topic files Claude creates
```

`MEMORY.md` 充当记忆目录的索引。Claude 在你的会话中读取和写入此目录中的文件，使用 `MEMORY.md` 跟踪存储的内容。

Claude Code 在 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays) 保留期后删除旧会话记录，但从该[保留清理](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)中排除记忆目录中的记忆文件。`MEMORY.md` 和主题文件保留到你或 Claude 编辑或删除它们。

### 它如何工作

自动记忆开启时，`MEMORY.md` 的前 200 行或前 25KB（以先到者为准）在会话开始时加载。Claude 通过将详细笔记移到单独的主题文件中来保持 `MEMORY.md` 简洁。

Claude 写入 `MEMORY.md` 后，Claude Code 根据 200 行和 25KB 读取限制测量文件。如果文件接近限制，Claude Code 提醒 Claude 缩短它：每个条目保留一行，将详细信息移到主题文件，并合并或删除陈旧条目。如果文件超过限制，写入仍然成功，但 Claude Code 返回一个[错误告诉 Claude 重写索引](https://code.claude.com/docs/zh-CN/errors.md#memory-index-is-over-its-read-limit)，因为下次加载时超过限制的所有内容都会被丢弃。

> [!NOTE]
>
> 此限制仅适用于 `MEMORY.md`。Claude Code 会跳过超过 4 MiB 的 CLAUDE.md 文件。路径限定的规则和子目录中的 CLAUDE.md 文件有[各自更小的单文件限制](#claude-ignores-the-end-of-my-subdirectory-claude-md)。

Claude Code 在启动时不加载主题文件，例如 `user_role.md` 或 `feedback_testing.md`。Claude 在需要信息时使用其标准文件工具按需读取它们。

当您看到"Saved 2 memories"或"Recalled 2 memories"之类的消息时，Claude 正在更新或读取其自动记忆。

当 Claude 写入以 YAML frontmatter 开头的记忆文件时，Claude Code 在 `modified` frontmatter 字段中记录写入时间为 ISO 8601 时间戳。时间戳显示事实有多新，对您和 Claude 读取记忆时都有用。

### 审计和编辑你的记忆

自动记忆文件是纯 markdown，你可以随时编辑或删除。运行 [`/memory`](#view-and-edit-with-%2Fmemory) 从会话中浏览和打开记忆文件。

## 使用 `/memory` 查看和编辑

`/memory` 命令列出您的 CLAUDE.md、CLAUDE.local.md 和其他记忆文件在用户和项目作用域内的位置。该列表包括尚不存在的文件的用户和项目 CLAUDE.md 条目。选择任何文件即可在您的编辑器中打开它。选择一个尚不存在的文件会先创建它。您还可以开启或关闭自动记忆，并打开 Claude 保存的内容。

VS Code 等 GUI 编辑器在单独的窗口中打开文件，您可以在文件打开时继续使用会话。Vim 等终端编辑器会接管终端，直到您退出。

当你要求 Claude 记住某些内容时，如"总是使用 pnpm，而不是 npm"或"记住 API 测试需要本地 Redis 实例"，Claude 将其保存到自动记忆。要改为添加指令到 CLAUDE.md，直接要求 Claude，如"将其添加到 CLAUDE.md"，或通过 `/memory` 自己编辑文件。

## 故障排除记忆问题

这些是 CLAUDE.md 和自动记忆最常见的问题，以及调试步骤。

### Claude 不遵循我的 CLAUDE.md

CLAUDE.md 内容作为用户消息在系统提示词之后传递，而不是系统提示词本身的一部分。Claude 读取它并尝试遵循它，但没有严格遵守的保证，特别是对于模糊或冲突的指令。

当 Claude 不遵循某条指令时，以下步骤可能会有所帮助：

* 运行 `/context all` 并检查 **Memory files** 下的列表，以验证应在启动时加载的 CLAUDE.md 和 CLAUDE.local.md 文件。如果其中某个文件不在列表中，Claude 就看不到它。使用 `/memory` 打开和编辑文件。
* 如果出现 `Instruction file not loaded` 提示，请参阅[其含义及处理方法](https://code.claude.com/docs/zh-CN/errors.md#instruction-file-not-loaded)。
* 工作目录的子目录中的 `CLAUDE.md` 不会出现在 **Memory files** 下，因为它是按需加载而不是在启动时加载的。加载时，终端中会出现一行带有其路径的 `Loaded`。要测试新建的此类文件，请从 shell 中创建它，而不是让 Claude 编写它，然后让 Claude 读取该子目录中的某个文件。
* 检查相关 CLAUDE.md 是否在为您的会话加载的位置（参见 [选择 CLAUDE.md 文件的位置](#choose-where-to-put-claude-md-files)）。
* 如果您设置了 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars#variables)，在 v2.1.347 或更高版本中，`~/.claude` 中的指令文件可能会停止加载。要让现有的 `CLAUDE.md` 文件继续加载，请将 `@~/.claude/CLAUDE.md` 添加到 `$CLAUDE_CONFIG_DIR/CLAUDE.md`。
* 使指令更具体。"使用 2 空格缩进"比"把代码格式化得好看些"效果更好。
* 查找跨 CLAUDE.md 文件的冲突指令。如果两个文件为相同行为提供不同的指导，Claude 可能会任意选择一个。
* 检查您的指令是否与 Claude Code 自身添加的指导相竞争。如果您的 CLAUDE.md 设置了提交或 Pull Request 规则，请使用 [`includeGitInstructions`](https://code.claude.com/docs/zh-CN/settings-reference#includegitinstructions) 关闭内置规则，或使用 [`attribution`](https://code.claude.com/docs/zh-CN/settings-reference#attribution) 更改归属文本。

如果指令是必须在特定点运行的内容，例如在每次提交之前或每次文件编辑之后，请将其写成 [hook](https://code.claude.com/docs/zh-CN/hooks-guide.md) 代替。hook 在固定的生命周期事件处作为 shell 命令执行，并且无论 Claude 决定做什么都适用。

对于希望处于系统提示词级别的指令，使用 [`--append-system-prompt`](https://code.claude.com/docs/zh-CN/cli-reference#system-prompt-flags)。它在启动时传递，因此更适合脚本和自动化而不是交互式使用。有关它在恢复对话时的行为，请参见 [恢复对话中的系统提示词标志](https://code.claude.com/docs/zh-CN/cli-reference.md#system-prompt-flags-in-resumed-conversations)。

> [!TIP]
>
> 使用 [`InstructionsLoaded` hook](https://code.claude.com/docs/zh-CN/hooks#instructionsloaded) 记录加载了哪些 `CLAUDE.md` 和规则文件、何时加载以及为什么。这对于调试特定路径规则或子目录中的延迟加载文件很有用。

### 我的 AGENTS.md 未加载

如果您的仓库有 `AGENTS.md` 而 Claude 似乎不知道它说什么，通常原因是项目路径上某处有 `CLAUDE.md`。默认情况下，Claude 仅在您的工作目录或其上方没有 `CLAUDE.md` 或 `CLAUDE.local.md` 时读取 `AGENTS.md`。按顺序检查这些：

1. 在您的工作目录或其上级目录中查找 `CLAUDE.md`、`.claude/CLAUDE.md` 或 `CLAUDE.local.md`（您的 `~/.claude/CLAUDE.md` 除外）。如果找到其中一个，Claude 会读取该文件而不是 `AGENTS.md`，除非您将 **Project instructions** 设置为 `claude-md-and-agents-md`。
2. 运行 `claude --version` 并确认 v2.1.277 或更高版本。在 v2.1.281 之前，某些会话，例如 Amazon Bedrock 上的会话或禁用遥测的会话，也[无法加载 `AGENTS.md`](#when-agents-md-support-is-unavailable)，因此在这些版本上请更新到 v2.1.281 或更高版本。
3. 在终端会话中输入 `/config` 以打开设置面板，并确认 **Project instructions** 未设置为 `claude-md` 或 `managed-only`。如果根本看不到该设置，则您的会话属于[无法加载 `AGENTS.md`](#when-agents-md-support-is-unavailable) 的会话。

要检查 Claude 是否读取了您的 `AGENTS.md`，运行 `/memory` 并在列表中查找其路径。

在 v2.1.280 之前，`/memory` 和 `/context` 没有列出 Claude 直接读取的 `AGENTS.md`。在这些版本上，改为询问 Claude 其项目指令说什么。

如果您想保留找到的 `CLAUDE.md`，或您的会话无法加载 `AGENTS.md`，请[在您的 `AGENTS.md` 旁边添加一个导入它的 `CLAUDE.md`](#share-one-file-with-other-coding-tools)。

### 我不知道自动记忆保存了什么

运行 `/memory` 打开 Claude 已保存的内容。如果您看到 **Open auto-memory folder** 选项，请选择它以读取、编辑或删除这些 [markdown 文件](#storage-location)。

### 我的 CLAUDE.md 太大了

超过 200 行的文件消耗更多上下文并可能降低遵守度。Claude Code 会跳过超过 4 MiB 的文件。使用[路径范围规则](#path-specific-rules)仅在 Claude 处理匹配文件时加载指令，或修剪不是每个会话都需要的内容。分割到 [`@path` 导入](#import-additional-files)有助于组织，但不会减少上下文，因为导入的文件会与导入它们的 CLAUDE.md 一起加载。

在终端中，当某个在会话开始时加载的 CLAUDE.md、规则文件或 `@path` 导入过大时，您会在 `/status` 中看到警告。在 200K 上下文窗口下，当单个文件达到 40,000 个字符时开始出现警告。当各自都低于该大小的文件加起来超过组合限制时，您也会看到警告。

[`/doctor`](https://code.claude.com/docs/zh-CN/commands#all-commands) 检查为已检入的 CLAUDE.md 提议修剪：它删除 Claude 可以从代码库派生的内容，例如目录布局、依赖项列表和架构概览，并保留与工具默认值不同的陷阱、基本原理和约定。

> [!NOTE]
>
> 请将每个路径范围规则文件控制在[其单文件大小限制](#claude-ignores-the-end-of-my-subdirectory-claude-md)之内，因为对于超过该限制的文件，Claude 只会收到文件的开头部分。

### Claude 忽略了我的子目录 CLAUDE.md 的末尾部分

当子目录中的 `CLAUDE.md` 或按需加载的规则文件超过单文件大小限制时，Claude 只会收到其开头部分。该部分末尾附有一条说明，告诉 Claude 使用 Read 工具读取其余内容；在 Claude 选择这样做之前，后面的指令不会出现在其上下文中。

检查您的文件是否超过限制，如果超过则缩减它：

1. 确认该限制适用于您的文件。该限制适用于以下按需加载的文件：
   * 您启动 Claude Code 所在目录的子目录中的 `CLAUDE.md` 和 `CLAUDE.local.md`，以及它们通过 `@path` [导入](#import-additional-files)的文件
   * 子目录的 `.claude/rules/` 中的规则文件
   * 项目的 `.claude/rules/` 或 `~/.claude/rules/` 中的[路径范围规则](#path-specific-rules)
2. 根据您会话的[上下文窗口](https://code.claude.com/docs/zh-CN/model-config.md#extended-context)找到对应的限制：
   * **200K 上下文窗口**：40,000 个字符
   * **1M 上下文窗口**：Claude Opus 4.6 和 Claude Sonnet 4.6 上为 200,000 个字符，更新的模型上为 150,000 个字符
3. 在 Bash 或 Zsh 中，运行 `wc -m path/to/CLAUDE.md` 以输出文件的字符数。
4. 将字符数与您的限制进行比较：
   * **超过限制**：精简文件，或将其中一部分移到一个或多个规则文件中，每个规则文件会单独计算是否超过限制
   * **未超过限制**：在 [Claude 不遵循我的 CLAUDE.md](#claude-isn’t-following-my-claude-md) 中查找其他原因

在 v2.1.309 之前，Claude Code 不会对按需加载的文件应用此限制。

### 在 `/compact` 后指令似乎丢失了

项目根 CLAUDE.md 在压缩后仍会保留：在 `/compact` 之后，Claude 从磁盘重新读取它并将其重新注入到会话中。具有 [`paths:` frontmatter](#path-specific-rules) 的规则会按需重新加载，子目录中的 CLAUDE.md 和 `.claude/rules/` 文件也是如此。

如果指令在压缩后消失，说明它要么仅在对话中给出，要么位于按需加载且尚未重新加载的文件中。将仅在对话中给出的指令添加到 CLAUDE.md 以使其持久化。请参阅 [压缩后保留的内容](https://code.claude.com/docs/zh-CN/context-window.md#what-survives-compaction)。

有关大小、结构和具体性的指导，请参阅 [编写有效的指令](#write-effective-instructions)。

## 相关资源

* [调试您的配置](https://code.claude.com/docs/zh-CN/debug-your-config.md)：诊断为什么 CLAUDE.md 或设置未生效
* [Skills](https://code.claude.com/docs/zh-CN/skills.md)：打包按需加载的可重复工作流
* [设置](https://code.claude.com/docs/zh-CN/settings.md)：使用设置文件配置 Claude Code 行为
* [Subagent 记忆](https://code.claude.com/docs/zh-CN/sub-agents.md#enable-persistent-memory)：让 subagents 维护自己的自动记忆
