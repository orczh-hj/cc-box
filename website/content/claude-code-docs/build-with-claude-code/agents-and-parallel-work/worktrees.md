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

# 使用 worktrees 运行并行会话

> 在单独的 git worktrees 中隔离并行 Claude Code 会话，以便更改不会相互冲突。涵盖 `--worktree` 标志、子代理隔离、`.worktreeinclude`、清理和非 git VCS hooks。

[git worktree](https://git-scm.com/docs/git-worktree) 是一个单独的工作目录，具有自己的文件和分支，但与主检出共享相同的仓库历史和远程。在各自的 worktree 中运行每个 Claude Code 会话，可以为其提供一份单独的文件副本用于编辑，因此一个会话可以构建功能，而第二个会话可以修复错误。

> [!NOTE]
>
> 如果您使用其他版本控制系统或桌面应用，请按照适用于您环境的说明操作：
>
> * **其他版本控制系统**：[配置 hooks 来替换 git 逻辑](#non-git-version-control)
> * **桌面应用**：请参阅[在独立的 worktree 中运行会话](https://code.claude.com/docs/zh-CN/desktop.md#run-a-session-in-its-own-worktree)

Worktrees 是运行 Claude 并行的几种方式之一。它们隔离文件编辑。[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)在一个会话内分割工作，[跨会话消息传递](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)让 Claude 在您的 worktrees 中的会话之间传递发现。请参阅[并行运行 Agent](https://code.claude.com/docs/zh-CN/agents.md) 来比较这些方法，或跳到[使用 worktrees 隔离子代理](#isolate-subagents-with-worktrees)以同时使用 worktrees 和子代理。

大多数会话只需要前两个部分：[在 worktree 中启动 Claude](#start-claude-in-a-worktree)，然后[退出时清理](#clean-up-worktrees)。当您需要[恢复会话](#resume-a-worktree-session)、[更改 worktrees 的创建方式](#customize-worktree-creation)或[调试失败](#troubleshooting)时，请返回页面的其余部分。

## 在 worktree 中启动 Claude

使用名称传递 `--worktree` 或 `-w` 来创建 worktree 并在其中启动 Claude。默认情况下，worktree 在您的仓库根目录下的 `.claude/worktrees/<name>/` 下创建，在名为 `worktree-<name>` 的新分支上：

```bash theme={null}
claude --worktree feature-auth
```

在另一个终端中使用不同的名称再次运行该命令以启动第二个隔离会话。如果您省略名称，Claude 会生成一个名称，例如 `bright-running-fox`。

在尚未信任的目录中使用 `--worktree` 启动交互式会话之前，请先在该目录中运行一次 `claude` 并接受[信任对话框](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)。如果没有该信任，Claude Code 会以错误退出。对于 `claude -p --worktree`，您可以跳过此步骤，除非您同时传递了 `--restricted`。

> [!TIP]
>
> 将 `.claude/worktrees/` 添加到您的 `.gitignore`，以便 worktree 内容不会在您的主检出中显示为未跟踪的文件。

### 设置 worktree 环境

Worktree 是一个新的检出，因此请在那里初始化您的开发环境：要求 Claude 安装依赖项，或在 `.claude/worktrees/` 下的 worktree 目录中自己运行您的项目设置。要自动将 gitignored 文件（如 `.env`）携带到每个新 worktree 中，请添加一个[`.worktreeinclude` 文件](#copy-gitignored-files-into-worktrees)。

### 要求 Claude 创建 worktree

您也可以在会话期间要求 Claude "在 worktree 中工作"，它会使用 [`EnterWorktree`](https://code.claude.com/docs/zh-CN/tools-reference#enterworktree-tool-behavior) 工具创建一个。一旦进入 worktree，Claude 可以通过调用 `EnterWorktree` 并指定目标路径，直接切换到 `.claude/worktrees/` 下的另一个 worktree；之前的 worktree 保留在磁盘上不变。

当 Claude 进入仓库的 `.claude/worktrees/` 目录之外的路径时，Claude Code 会首先请求您的批准。该移动会将会话的工作目录、写入访问权限和项目配置（如 `CLAUDE.md` 和设置）转移到该位置。`EnterWorktree` [权限规则](https://code.claude.com/docs/zh-CN/permissions.md)或选择"不再询问"不会抑制此提示；只有 `bypassPermissions` 模式会跳过它。

> [!NOTE]
>
> **Hook 路径不跟随 worktree。** 在 Claude 进入 worktree 后，Claude Code 会在您的 [hooks](https://code.claude.com/docs/zh-CN/hooks.md#reference-scripts-by-path) 中保持 `${CLAUDE_PROJECT_DIR}` 不变，并以不同的方式将 worktree 路径传递给它们：
>
> * **`${CLAUDE_PROJECT_DIR}` 保持不变**：它仍然指向会话启动时所在的目录，因此 hook 命令（如 `${CLAUDE_PROJECT_DIR}/.claude/hooks/check-style.sh`）仍然在那里运行脚本。
> * **`cwd` 跟随 Claude**：hook 的[输入 JSON](https://code.claude.com/docs/zh-CN/hooks.md#common-input-fields) 中的 `cwd` 字段是 worktree 根目录，当 Claude 运行 `cd` 时它会再次移动。当 hook 需要 worktree 路径时读取它。

#### Claude 没有 `EnterWorktree` 工具

如果您要求 Claude 在 worktree 中工作，而它没有 `EnterWorktree` 或 `ExitWorktree` 工具，请检查 [`permissions.blockWritesOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockwritesoutsideworkingdirectories) 是否已开启。开启该设置项后，Claude Code 会移除这两个 worktree 工具，或拒绝对它们的调用。

在该设置项开启时，您仍可以继续在 worktree 中工作：

* **交互式会话**：使用 `claude --worktree` 在 worktree 中启动会话。
* **[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#how-file-edits-are-isolated)**：在后台会话调用 `EnterWorktree` 之前，Claude Code 会拒绝该会话在您主检出中的编辑，而该会话并没有这个工具。以下任一方式都可以让会话进行编辑：
  * 使用 `claude --bg --worktree` 启动会话
  * 将 [`worktree.bgIsolation`](https://code.claude.com/docs/zh-CN/settings-reference#worktree-bgisolation) 设置为 `"none"`
  * 让 Claude 在会话启动目录下使用 `git worktree add` 创建的 worktree 中进行编辑

要恢复这些工具，请在会话中运行 `/status` 以列出其[已加载的设置来源](https://code.claude.com/docs/zh-CN/settings.md#check-what-loaded)，并从每个设置了该设置项的文件中将其移除。然后重启 Claude Code。如果托管设置设置了该设置项，请询问您的管理员是否应更改该策略。

## 清理 worktrees

当您在 Claude 使用 git 创建的 worktree 中退出交互式会话时，Claude 会检查其中是否有工作：已更改或未跟踪的文件、已检出子模块内的未提交工作，以及新提交。被 gitignore 忽略的文件（例如 `.env`）不计算在内，因此退出时这些文件可能会丢失。请在退出前将所需文件复制出来。对于您的 [WorktreeCreate hook](https://code.claude.com/docs/zh-CN/hooks.md#worktreecreate) 创建的 worktree，请参阅 [WorktreeRemove](https://code.claude.com/docs/zh-CN/hooks.md#worktreeremove)。

* **Claude Code 发现 worktree 中有另一个会话**：即使您选择删除，worktree 和分支也会保留。请按照 `Worktree kept at` 消息操作
* **worktree 是干净的**：对于未命名的会话，Claude 会自动删除 worktree 及其分支。[已命名](https://code.claude.com/docs/zh-CN/sessions.md#name-your-sessions)的会话会先提示你，以便你可以保留 worktree 供以后使用
* **worktree 中有工作**：Claude 会提示您保留或删除 worktree。保留会保留目录和分支，以便您可以[稍后返回](#resume-a-worktree-session)。删除会删除 worktree 目录及其分支，以及其中的所有工作
* **已检出另一个分支**：如果 worktree 位于其自身分支以外的另一个分支上，且该分支包含 worktree 起始提交之后的提交，Claude 会提示您保留或删除 worktree。无论选择哪一项，都会保留该另一个分支及其提交。删除会删除 worktree 目录以及 worktree 自身的分支，即 Claude 随 worktree 一起创建的分支
* **无法验证 worktree 的状态**：当 Claude Code 无法计算 worktree 的更改或无法检查其子模块检出时，它会提示你而不是自动删除 worktree。提示会说明它无法检查的内容

使用 `-p` 的非交互式运行没有退出提示，因此 Claude 不会清理它们的 worktrees，Claude Code 会保留它在创建时对每个 worktree 所取的锁，直到稍后会话的[陈旧锁扫描](#clean-up-subagent-and-background-session-worktrees)释放它。要删除一个，请运行 `git worktree remove`；如果 git 拒绝因为 worktree 被锁定，请先在其上运行 `git worktree unlock`。

在 Windows 上，删除 worktree 不会删除其外部的文件。如果 worktree 内的文件夹是指向其他地方的链接，例如 NTFS 接合点或目录符号链接，Claude Code 只会删除该链接。

## 恢复 worktree 会话

要返回到您保留的 worktree，请从主检出运行 `claude --worktree <name> --resume <session-id>`，并使用退出时打印的会话 ID。对于 `<name>`，请输入 `.claude/worktrees/` 下的文件夹名称，并将其中的所有 `+` 替换为 `/`。

### 不使用 `--worktree` 恢复

当您恢复一个在其 worktree 中以[隔离](#how-claude-code-enforces-isolation)状态结束且您未[退出](#clean-up-worktrees)的会话时，Claude Code 会将该会话返回到该 worktree 并保持其隔离状态。这适用于交互式恢复、在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下与 `-p` 一起使用的 `--continue` 和 `--resume`，以及 Agent SDK。回到 worktree 后，[当会话拥有 `ExitWorktree` 工具时](#claude-has-no-enterworktree-tool)，Claude 可以使用 [`ExitWorktree`](https://code.claude.com/docs/zh-CN/tools-reference) 工具离开。

在将会话返回到其 worktree 之前，Claude Code 会验证 worktree 仍然是与主检出分开的检出，并拒绝重新进入未通过检查的 worktree。对于 git worktree，检查会读取其 git 元数据。没有 git 元数据的 worktree（例如 [`WorktreeCreate` hook](#non-git-version-control) 创建的）可以通过检查；Claude Code 仍然拒绝的情况列在[Claude Code 拒绝使用 worktree](#claude-code-refuses-to-use-a-worktree) 下及其恢复。有关消息和如何从每个消息恢复，请参阅[会话在其 worktree 外恢复](#the-session-resumes-outside-its-worktree)。

您从哪里启动以及如何恢复会改变 Claude Code 重新进入的内容：

* **启动目录**：从主检出或存储库的另一个目录使用 `--resume` 恢复。Claude Code 会重新进入它使用 git 在 `.claude/worktrees/` 下创建的 worktree，即使您从其内部启动。当您从任何其他 worktree 内启动时，Claude Code 只有在能够从那里为其担保时才会重新进入它：一个是其自己的存储库的 worktree、一个没有 git 元数据的 worktree，或从您使用 `git worktree add` 创建的 worktree 的子目录启动会拒绝，因此从主检出启动这些。
* **`--continue`**：Claude Code 会选择从您启动的目录下记录的最近会话。
* **`--fork-session`**：分叉的会话在您启动 Claude 的目录中启动，Claude Code 会保持原始会话的 worktree 不变。
* **已删除的 worktree**：如果 worktree 目录不再存在，Claude Code 会在您启动 Claude 的目录中恢复会话。它告诉您 worktree 已消失并清除会话的 worktree 绑定。

> [!NOTE]
>
> 在 v2.1.212 之前，非交互式恢复停留在启动目录中，`ExitWorktree` 报告没有活跃的 worktree 会话可以退出。

### 在 VS Code 中恢复 worktree 会话

要在 VS Code 扩展中恢复 worktree 会话，请[重新打开对话](https://code.claude.com/docs/zh-CN/vs-code-guide.md#resume-past-conversations)。当您重新打开它，或扩展[在窗口重新加载后重新打开它](https://code.claude.com/docs/zh-CN/vs-code-guide.md#continue-conversations-after-a-reload)时，如果该 worktree 是 Claude Code 在 `.claude/worktrees/` 下创建的且仍然存在，会话将在该 worktree 中恢复。要在新的 VS Code 窗口中打开该 worktree，请点击聊天面板中 worktree 横幅上的 **Open** 或 **Open worktree** 按钮。

### 会话记录位置

当 Claude 进入或退出 Claude Code 使用 git 创建的 worktree 时，会话记录会随之移动。Claude Code 在会话的新工作目录下记录会话，与 [`/cd`](https://code.claude.com/docs/zh-CN/permissions#move-the-session-to-another-directory) 的方式相同，因此 `/desktop` 和 `--resume` 会在那里找到它。退出时以相同的方式将其移回。

## Claude Code 如何强制隔离

当会话在 worktree 中被隔离时，Claude Code 会阻止下面的检查定义的工具调用。当您使用 `--worktree` 但未使用 `--tmux` 启动会话，或 Claude 使用 `EnterWorktree` 将会话移入 worktree 时，该会话即被隔离。

同样的强制措施也适用于 Claude 从隔离会话中生成的每个子代理。无论会话是交互式的还是在[后台](https://code.claude.com/docs/zh-CN/agent-view.md#how-file-edits-are-isolated)启动的，这些措施都适用。[在自己的 worktree 中运行的子代理](#isolate-subagents-with-worktrees)也会执行相同的检查。

Claude Code 应用以下检查：

* **文件编辑**：Claude Code 阻止针对主检出中的路径的 `Edit`、`Write` 或 `NotebookEdit`。要更改主检出中的文件，请自行编辑，或在那里启动交互式会话。
* **命令工作目录**：Claude Code 阻止其工作目录解析为主检出的 Bash、PowerShell 或 Monitor 命令，或无法验证其工作目录保持在主检出之外的命令。
* **Git 重定向**：当 Claude Code 能够从命令文本判断出该命令将 git 重定向到主检出时，它会阻止该 Bash 或 Monitor 命令。重定向可以通过 `git -C`、`--git-dir`、`GIT_DIR` 或 `GIT_WORK_TREE` 变量，或在运行 git 之前 `cd` 到主检出来进行。

命令仍可能通过以下这类方式触及主检出：

* **不使用 git**：命令在那里写入文件，例如使用 `cp` 或 shell 重定向
* **使用 git，但 Claude Code 无法从文本判断 git 在何处运行**：例如在脚本内部，或者命令在运行时才计算出路径

您的[权限](https://code.claude.com/docs/zh-CN/permissions.md)和[沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)设置仍适用于这些命令。

检查适用于您启动 Claude Code 的存储库。它们也涵盖链接的 worktree 链接自的主检出。对于 PowerShell 命令，Claude Code 仅应用工作目录检查。

Claude 将每个拒绝视为命名 worktree 并说明如何继续的工具错误。有关被拒绝的命令，请参阅[拒绝消息的含义以及如何清除它](https://code.claude.com/docs/zh-CN/errors.md#command-blocked-by-the-worktree-isolation-checks)。

## 使用 worktrees 隔离子代理

子代理可以在自己的 worktrees 中运行，以便并行编辑不会冲突。要求 Claude"为您的 Agent 使用 worktrees"，或在[自定义子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#supported-frontmatter-fields)的 frontmatter 中添加 `isolation: worktree`。

`.claude/agents/` 中的这个子代理设置了该字段：

```markdown theme={null}
---
name: refactorer
description: Applies mechanical refactors across many files
isolation: worktree
---

Apply the requested refactor across every affected file, then run the tests
and report the results.
```

如果子代理的 worktree 是由您的 [WorktreeCreate hook](https://code.claude.com/docs/zh-CN/hooks.md#worktreecreate) 创建的，请参阅 [WorktreeRemove](https://code.claude.com/docs/zh-CN/hooks.md#worktreeremove)。否则，Claude Code 会在子代理完成时使用 git 检查该 worktree：

* **已更改的文件、未跟踪的文件或新的提交**：该 worktree 会一直保留，直到符合[定期扫描](#clean-up-subagent-and-background-session-worktrees)的条件。
* **`git status` 干净且没有新的提交**：Claude Code 可以立即删除该 worktree。

子代理 worktrees 使用与 `--worktree` 相同的[基础分支](#choose-the-base-branch)，因此它们从您的存储库的默认分支分支，除非 `worktree.baseRef` 设置为 `"head"`。

在自己的 worktree 中运行的子代理会从您的主对话中获取其[启动时加载](https://code.claude.com/docs/zh-CN/sub-agents.md#what-loads-at-startup)的指令文件，而不是从其 worktree 中获取。当该 worktree 位于 `.claude/worktrees/` 下的默认位置时，子代理在读取其中的文件时也不会加载 worktree 根目录下的 `CLAUDE.md` 文件或 `.claude/rules/` 目录，即使它们在 worktree 的分支上有所不同。

### 清理子代理和后台会话 worktrees

Claude Code 运行定期扫描，删除 Claude 为子代理和[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#how-file-edits-are-isolated)创建的 worktrees，一旦它们超过您的 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays) 设置，遵循[保留扫描规则](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)。

当您将 `--worktree` 会话[转入后台](https://code.claude.com/docs/zh-CN/agent-view.md#send-the-session-to-the-background)时，其 worktree 会成为后台会话 worktree，清理过程可以将其移除。在以下等情况下，清理过程会保留 worktree：

* worktree 仍然保留工作：已更改或未跟踪的文件，或未推送的提交。被 git 忽略的文件不计算在内，因此请将您需要的文件复制出来。
* worktree 中已检出的子模块保留已更改或未跟踪的文件，或 Claude Code 无法检查 worktree 的子模块。此检查需要 Claude Code v2.1.274 或更高版本。
* 存在某个[会阻止 worktree 创建的 git 配置错误](#git-lfs-content-is-missing-from-a-worktree-claude-code-created)。
* 您在 `.claude/worktrees/` 之外使用 `git worktree add` 创建了该 worktree。

#### Worktree 锁与手动删除

Claude Code 会在其为 Agent 创建的 worktree 上加 `git worktree lock`，以便在 Agent 首次运行期间（在任何[恢复](https://code.claude.com/docs/zh-CN/sub-agents.md#resume-subagents)之前），并发清理无法删除它。Claude Code 为转入后台的会话创建的 worktree 在会话运行期间也带有相同的锁，因此扫描会保留该 worktree，并且 `git worktree remove` 会拒绝删除它。

扫描也会释放 Claude Code 为其进程已退出的会话设置的锁，因此被杀死的后台会话不会永久锁定其 worktree。扫描永远不会释放您自己使用 `git worktree lock` 设置的锁。

要清理扫描保留的 worktree，请运行 `git worktree remove`，如果 worktree 有未提交的更改或未跟踪的文件，请添加 `--force`。如果 git 拒绝因为 worktree 被锁定，请先在其上运行 `git worktree unlock`。

## 自定义 worktree 创建

Claude Code 的 worktree 创建默认值涵盖大多数会话：它在 `.claude/worktrees/` 下创建它们，从您的存储库的默认分支分支它们，并仅检出跟踪的文件。本部分中的选项会改变这些默认值。

### 选择基础分支

新 worktrees 从仓库的默认分支分支。在[设置](https://code.claude.com/docs/zh-CN/settings-reference.md#worktree-baseref)中设置 `worktree.baseRef` 以改为从您的本地 `HEAD` 分支。该设置接受两个值：

* `"fresh"`（默认）：从存储库在远程上的默认分支分支，通常是 `main`，因此 worktree 从与远程匹配的干净树开始。
* `"head"`：从您当前的本地 `HEAD` 分支，因此 worktree 携带您未推送的提交。在 worktree 内，`"head"` 解析为该 worktree 的 `HEAD`。

您无法将 `worktree.baseRef` 设置为分支名称。要从特定的现有分支启动 worktree，请[直接使用 git 创建它](#manage-worktrees-manually)。

对于 `"fresh"` 基础，Claude Code 会保持 `origin/HEAD` 最新：

* 当仓库在过去 24 小时内没有被获取时，它会获取默认分支，上限为 5 秒，如果获取失败则使用本地缓存的引用。
* 该获取操作从不等待您终端中的输入。当 git 或 ssh 要求输入密码、密钥密码短语或确认新的 SSH 主机时，也会被视为获取失败。
* 如果未配置远程，或 `origin/HEAD` 未在本地缓存且无法获取，worktree 会回退到您当前的本地 `HEAD`。

此示例使新 worktree 从您的本地 `HEAD` 分支：

```json theme={null}
{
  "worktree": {
    "baseRef": "head"
  }
}
```

### 从拉取请求分支

要从特定的拉取请求或合并请求分支，将 `--worktree` 传递以 `#` 为前缀的编号、GitHub 拉取请求 URL 或 GitLab 合并请求 URL，例如 `https://gitlab.com/group/repo/-/merge_requests/123`。Claude Code 从 `origin` 获取该更改的头提交并在 `.claude/worktrees/pr-<number>` 创建 worktree。给参数加上引号以便您的 shell 不会将 `#` 视为注释的开始：

```bash theme={null}
claude --worktree "#1234"
```

Claude Code 会忽略您传递的 URL 中的主机和仓库，并按 `origin` 的主机选择获取路径：

* **github.com**：获取 `pull/<number>/head`
* **gitlab.com**：获取 `merge-requests/<number>/head`
* **GitHub Enterprise、自管理 GitLab 或任何其他主机**：对拉取请求 URL 使用 `pull/`，对合并请求 URL 使用 `merge-requests/`，对 `#` 编号则使用存在的那一个。如果两者都存在且指向不同的提交，请按照 `Cannot use PR/MR #<number>` 消息操作。

此获取操作从不等待您终端中的输入。如果 git 或 ssh 会要求输入密码、密钥密码短语或确认新的 SSH 主机，获取会直接失败，Claude Code 会退出并显示 `Error creating worktree: Failed to fetch PR/MR #<number>` 消息。`ssh-agent` 持有的密钥仍然可用，因此请在开始之前将您的密钥加载到其中，并手动运行一次 `git fetch` 以记录新主机。

### 将 gitignored 文件复制到 worktrees

Worktree 是一个新的检出，因此来自您主存储库的未跟踪文件（如 `.env` 或 `.env.local`）不存在。要在 Claude 创建 worktree 时自动复制它们，请将 `.worktreeinclude` 文件添加到您的项目根目录。

该文件使用 `.gitignore` 语法。只有匹配模式且也被 gitignored 的文件才会被复制，因此跟踪的文件永远不会被重复。

如果您写一个以 `**/` 开头的模式，并且您想要的文件在一个作为整体被 gitignored 的目录内，Claude Code 仅在该目录本身匹配模式时或当 `**/` 之后的第一个名称是目录路径中的名称之一时才复制它们。例如，如果您写 `**/.claude/skills/*.md`，该第一个名称是 `.claude`，因此 Claude Code 从被忽略的 `.claude/` 目录中复制匹配的文件。要从 `**/` 模式无法到达的被忽略目录中复制文件，请在模式中命名该目录：写 `vendor/**/config.json` 而不是 `**/config.json`。在 v2.1.239 之前，Claude Code 仅当目录本身匹配模式时才为 `**/` 模式从完全被忽略的目录中复制文件。

此 `.worktreeinclude` 将两个 env 文件和一个 secrets 配置复制到每个新 worktree：

```text .worktreeinclude theme={null}
.env
.env.local
config/secrets.json
```

这适用于 Claude Code 使用 git 创建的每个 worktree：`--worktree` worktrees、[子代理 worktrees](#isolate-subagents-with-worktrees) 和[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md#work-in-parallel-with-sessions)中的并行会话。使用 [`WorktreeCreate` hook](#non-git-version-control)，在 hook 脚本内复制文件。

### 重用 worktree 名称

如果与您传递给 `--worktree` 的名称相同的 worktree 已存在，Claude Code 会打开它而不是创建一个新的。如果 Claude Code 因包含 `belongs to a different repository` 或 `is a leftover worktree` 的错误而停止，请参阅[worktree 目录 `belongs to a different repository`](#belongs-to-a-different-repository)。

> [!WARNING]
>
> 如果您使用 `git worktree remove` 删除了某个 worktree，之后又重用其名称，Claude Code 会覆盖 `worktree-<name>` 分支，而不检查是否存在未合并的提交。请先推送或合并这些提交。如果您已经丢失了提交，请让 Claude 使用 `git fsck --no-reflogs` 查找它们。

Claude Code 会在原来的顶端重新打开现有 worktree，或将其重置为仓库的默认分支。该重置需要使用默认的 `"fresh"` [基础](#choose-the-base-branch)，并满足以下所有条件：

* [沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md#filesystem-isolation)未在您的会话中限制文件写入，并且 worktree 和主检出的 `.claude` 设置文件均未启用沙箱。
* worktree 没有 git 报告的未提交更改或未跟踪文件。gitignored 文件不计入在内。
* 它仍然在 Claude Code 为其创建的分支上。
* 它没有自己的提交，或其工作已合并：其远程分支已删除，且其非合并提交已在默认分支上。

在其他情况下，Claude Code 也会跳过重置，例如当它无法验证 worktree 的状态，或名称是拉取请求或合并请求引用时。

如果您在使用 `"fresh"` 基础的同时使用沙箱，请运行 `git fetch origin`，然后向 `--worktree` 传递一个新名称，以从最新的默认分支开始。

### 使用 hook 替换 worktree 创建

配置 [`WorktreeCreate` hook](https://code.claude.com/docs/zh-CN/hooks#worktreecreate) 以完全替换默认的 `git worktree` 逻辑，包括将 worktrees 放在 `.claude/worktrees/` 之外的地方。有关完整示例，请参阅[非 git 版本控制](#non-git-version-control)。

## Worktrees 与主检出共享的内容

Worktree 获得自己的文件和分支，但它与主检出共享以下内容：

* **仓库的 `.git` 目录**：worktree 中的 git 命令会写入主仓库共享的 `.git` 目录。启用[沙箱](https://code.claude.com/docs/zh-CN/sandbox-reference.md#filesystem-isolation)后，`git commit` 等命令可以在位于 worktree 根目录的会话中正常工作，而 `--worktree` 正是在该位置启动会话。默认情况下，[如果您在 worktree 的子目录中运行 `claude`，这些命令会因 `index.lock` 错误而失败](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting#git-index-lock)。
* **插件**：在 CLI 会话中，当 worktree 的 `.claude/settings.json` 文件启用了从主检出在[项目作用域](https://code.claude.com/docs/zh-CN/plugins/loading.md#find-where-a-plugin-is-enabled)安装的插件时，这些插件也会在同一仓库的 worktree 中加载。
* **权限批准**：在 worktree 会话中为某个 Bash 命令选择“Yes, and don't ask again”时，该规则会保存到主检出的 `.claude/settings.local.json` 中。该规则适用于主检出以及该仓库的所有其他 worktree，并且在 worktree 被删除后依然保留。

  在 Windows 以及 Claude Code [不使用仓库根目录](https://code.claude.com/docs/zh-CN/settings.md#where-claude-code-looks-for-each-file)的其他情况下，规则保留在该 worktree 中。请参阅[批准保存的位置](https://code.claude.com/docs/zh-CN/permissions.md#permission-system)。
* **未跟踪的 skills、agents 和 commands**：当 worktree 检出在其根目录没有 `.claude/skills` 目录时（例如因为您的 `.claude/skills` 被 gitignored），Claude Code 会在 worktree 会话中加载主检出的[项目 skills](https://code.claude.com/docs/zh-CN/skills.md#where-skills-live)。在具有自己的 `.claude/skills` 目录的 worktree 中，只加载该副本。

  相同的读取覆盖也适用于 `.claude/agents` 和 `.claude/commands`。对于 skills，读取覆盖需要 Claude Code v2.1.277 或更高版本。

无论您是使用 `--worktree` 还是使用 `git worktree add` 创建 worktree，所有这些都适用。

### 从桌面应用启动的 worktree 会话

在从[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md#run-a-session-in-its-own-worktree)启动的 worktree 会话中，Claude Code 会同时使用主检出和 worktree：

* **主检出的根目录**：Claude Code 从该文件夹读取项目配置，例如设置、hook、skill、Agent、命令和 [`.mcp.json`](https://code.claude.com/docs/zh-CN/mcp#project-scope) 服务器。Hook 命令在该文件夹中运行，`${CLAUDE_PROJECT_DIR}` 也指向该文件夹。请参阅[MCP 服务器的启动位置](https://code.claude.com/docs/zh-CN/desktop.md#where-mcp-servers-start-in-a-worktree-session)。
* **Worktree**：`CLAUDE.md` 文件和 `.claude/rules/` 仍从该文件夹加载。在 hook 中，从 [`cwd` 输入字段](https://code.claude.com/docs/zh-CN/hooks#common-input-fields)读取 worktree 的路径，即可访问 Claude 正在处理的文件。

其中一些会话改为在 worktree 中读取项目配置并运行 hook 命令，例如在仓库的子文件夹上打开的 SSH 会话。此时 `${CLAUDE_PROJECT_DIR}` 指向该 worktree。

## 手动管理 worktrees

当您需要检出特定的现有分支或将 worktree 放在存储库外时，直接使用 Git 创建 worktrees。

在新分支上创建 worktree：

```bash theme={null}
git worktree add ../project-feature-a -b feature-a
```

从现有分支创建 worktree，将 `fix-issue-456` 替换为存储库中已存在的分支：

```bash theme={null}
git worktree add ../project-bugfix fix-issue-456
```

在 worktree 中启动 Claude：

```bash theme={null}
cd ../project-feature-a
claude
```

列出您的 worktrees：

```bash theme={null}
git worktree list
```

完成后删除一个：

```bash theme={null}
git worktree remove ../project-feature-a
```

有关完整的命令参考，请参阅 [Git worktree 文档](https://git-scm.com/docs/git-worktree)。

## 非 git 版本控制

Worktree 隔离默认使用 git。对于 SVN、Perforce、Mercurial 或其他系统，配置 [`WorktreeCreate` 和 `WorktreeRemove` hooks](https://code.claude.com/docs/zh-CN/hooks#worktreecreate) 以提供自定义创建和清理逻辑。因为 hook 替换了默认的 git 行为，当您使用 `--worktree` 时，[`.worktreeinclude`](#copy-gitignored-files-into-worktrees) 不会被处理。改为在您的 hook 脚本内复制任何本地配置文件。

此 `WorktreeCreate` hook 使用 `jq` 从 stdin 上的 JSON 读取 worktree 名称，检出一个新的 SVN 工作副本，并打印目录路径，以便 Claude Code 可以将其用作会话的工作目录。将配置添加到您的 [`settings.json`](https://code.claude.com/docs/zh-CN/settings#where-settings-live)：

```json theme={null}
{
  "hooks": {
    "WorktreeCreate": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "bash -c 'NAME=$(jq -r .name); DIR=\"$HOME/.claude/worktrees/$NAME\"; svn checkout https://svn.example.com/repo/trunk \"$DIR\" >&2 && echo \"$DIR\"'"
          }
        ]
      }
    ]
  }
}
```

将其与 `WorktreeRemove` hook 配对以在会话结束时进行清理。有关输入 schema，请参阅 [hooks 参考](https://code.claude.com/docs/zh-CN/hooks.md#worktreeremove)。

`WorktreeCreate` hook 还允许您在 git 存储库外运行 [`/batch`](https://code.claude.com/docs/zh-CN/commands#all-commands)。每个 `/batch` 子代理随后使用您项目的版本控制命令发布其更改，当它无法打开拉取请求时，报告它发布的内容。在 git 存储库外运行 `/batch` 需要 Claude Code v2.1.281 或更高版本。

## 故障排除

当 Claude Code 创建 worktree、在启动时进入一个或将恢复的会话返回到一个时，它会报告下面的错误。

### Claude Code 无法在启动时进入 worktree

当 Claude Code 无法在启动时进入 worktree 目录时，它会打印一个命名该路径的错误并以代码 1 退出。这可能发生在 [`WorktreeCreate` hook](https://code.claude.com/docs/zh-CN/hooks#worktreecreate) 打印除了它创建的目录之外的其他内容时，或当目录在设置后被删除时。

### Worktree 创建在符号链接路径上失败

当 `.claude`、`.claude/worktrees` 或 worktree 目录本身是符号链接时，Claude Code 拒绝创建 worktree，错误会命名符号链接的路径。删除符号链接并重试。在 v2.1.212 之前，如果存储库已经在这些路径之一包含提交的符号链接，worktree 创建会跟随它并可能在存储库外创建文件。

### Claude Code 创建的 worktree 包含被替换对象的原始内容

如果您的仓库使用 [`git replace`](https://git-scm.com/docs/git-replace)，Claude Code 创建的 worktree 中的文件保存的是原始对象的内容，而不是您的 `refs/replace/` 条目所指定的替换内容。Claude Code 在运行检出 worktree 文件的 git 命令时使用 `GIT_NO_REPLACE_OBJECTS=1`，并忽略您为该变量导出的任何值。

要获取替换后的内容，请使用 `git worktree add` [自行创建 worktree](#manage-worktrees-manually)，并在其中启动 Claude Code。

### Git LFS 文件在 Claude Code 创建的 worktree 中是指针文件

如果您使用 `git lfs install --local` 设置了 [Git LFS](https://git-lfs.com)，Claude Code 创建的 worktree 包含 LFS 指针文件而不是真实文件。`--local` 标志将 LFS 过滤器写入存储库自己的 `.git/config` 而不是您的全局 git 配置。普通的 `git lfs install` 写入您的全局配置并不受影响。相同的适用于在存储库自己的配置中定义的任何其他[过滤驱动程序](https://git-scm.com/docs/gitattributes)。

Claude Code 在创建 worktree 时跳过存储库自己的过滤驱动程序，因为过滤驱动程序是 shell 命令，任何可以写入存储库的东西（包括 Claude）都可能在那里放置一个。在 v2.1.247 之前，Claude Code 在 worktree 创建期间运行这些驱动程序。

要获取真实文件，请在 worktree 内运行 `git lfs pull`。

worktree 创建可能因以下错误而失败，每个错误都有各自的修复方法：

* **`Could not read the repository git config to neutralize filter drivers`**：Claude Code 无法读取存储库的 `.git/config`，例如因为其权限。修复它并重试。
* **`The repository git config defines a filter driver whose name cannot be neutralized (contains "=" or a newline)`**：在 `.git/config` 中重命名或删除该过滤驱动程序并重试。
* **`The repository git config has a conditional include (includeIf)`**：将 `includeIf` 在 `.git/config` 中拉入的设置直接移到该文件中，删除 `includeIf`，并重试。您全局 git 配置中的 `includeIf` 不会触发此问题。
* **`Git was not run: the repository's own git config sets <key>`**：消息命名一个指向 Git LFS 运行程序的键，例如 `lfs.customtransfer.<name>.path` 或 `lfs.standalonetransferagent`。如果该设置是您的，将其移到您的全局 git 配置。如果您不认识它，从存储库的 git 配置中删除它，因为您不信任的工具或检出可能已写入它。一旦键从存储库的配置中消失，重试。

### 在部分克隆中创建 worktree 失败

包含 `This repository is a partial clone` 的错误意味着 Claude Code 无法获取 worktree 起始提交所需的全部 git 对象。请执行消息中以 `try again` 结尾的那句话所述的步骤。然后在您执行该步骤的 shell 中重试：运行 `claude --worktree`，或在那里启动 `claude` 并再次提出请求。

### `Can only use --worktree in a git repository`

此错误意味着您在一个不是 git 检出的目录中传递了 `--worktree`，并且没有活动的 [`WorktreeCreate` hook](#non-git-version-control)。

* 在没有版本控制的文件夹中，在那里运行 `git init`，创建第一个提交，然后重试。
* 在其他版本控制系统的检出中，设置消息建议的 hook。
* 要直接在该目录中工作，请在不使用 `--worktree` 的情况下启动 Claude。

### worktree 目录 `belongs to a different repository`

错误 `belongs to a different repository` 和 `is a leftover worktree` 都意味着 git 将您所传递的 worktree 名称对应的目录关联到了另一个位置。这可能发生在您复制或移动项目之后。

请传递一个不同的 worktree 名称。如果该目录中没有需要保留的工作，并且您没有复制或移动项目，则可以删除该目录并使用相同的名称重试。在复制或移动之后，使用相同的名称重试可能会失败并显示 `is already checked out` 错误。

### Claude Code 拒绝使用 worktree

以 `Refusing to use <path> as an isolation worktree` 开头的错误意味着 Claude Code 在采用它作为会话或子代理的隔离检出之前检查了目录的 git 身份，并拒绝了它。检查运行无论 Claude Code 是创建 worktree、进入现有的还是重用早期运行中的。

在大多数情况下，消息的其余部分说目录的 git 元数据解析为主检出：例如，其 `.git` 文件指向主存储库自己的 `.git` 目录，或 git 通过 `core.worktree` 重定向将其工作树解析为主检出。从这样的目录，普通的 git 命令（如 `git reset --hard`）会作用于主检出而不是 worktree。Claude Code 也在目录有它无法读取的 `.git` 条目时拒绝，而不是假设 worktree 是安全的。

没有 git 元数据的目录（例如您的 [`WorktreeCreate` hook](#non-git-version-control) 创建的）仅当没有 git 存储库包含它时才通过检查。如果 hook 在存储库内创建目录，git 将其解析为该存储库的检出，Claude Code 拒绝它并显示 `git resolves its working tree to` 消息，因此让 hook 在任何存储库外创建其目录。

Claude Code 保留被拒绝的目录，因为它可能保留工作。将消息与其恢复匹配，无论它跟随 `Refusing to use <path>` 还是出现在[恢复消息](#the-session-resumes-outside-its-worktree)中；某些结尾仅在恢复消息中出现：

* **说 `launch from the parent checkout` 或 `Run the resume from the project checkout`**：您从 worktree 内启动了 Claude Code。改为从主检出启动；worktree 无需重新创建。
* **说 `it cannot be resumed or re-entered`**：此会话中没有任何东西从您启动的地方为 worktree 担保。重新创建它；目录及其工作保留在磁盘上以供手动恢复，当 worktree 有父检出时，从那里恢复也有效。
* **说 `it contains the protected checkout`**：被拒绝的目录是您主检出的父目录，例如您的主目录。不要删除它。更改 worktree 路径，例如您的 `WorktreeCreate` hook 返回的路径或 `EnterWorktree` 目标，以便 worktree 不包含检出。
* **说 `the protected checkout <path> has a .git entry that could not be examined` 或 `has git metadata that could not be resolved`**：问题是主检出的 git 元数据，而不是 worktree 的。不要删除 worktree，忽略消息的尾部建议重新创建它，这不适用于这两个结尾。修复主检出，例如权限问题或 git 对其 `.git` 的 `dubious ownership` 拒绝，并重试。

  在 v2.1.302 之前，使用 git 2.56 或更高版本时，如果 `the protected checkout` 之后的 `<path>` 中存在一个游离的 `.git` 文件，也会出现 `could not be resolved` 结尾。此处的"游离"是指该文件 `gitdir:` 行中的路径未指向有效的 git 仓库。要恢复，请[更新 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code) 并重试。当该 `gitdir:` 路径已不存在时，您也可以删除该 `.git` 文件并重试。
* **说 `its recorded path`**：如果您无法打开该路径上的文件夹，请恢复您对它的访问权限。否则，请在本地路径重新创建 worktree。Claude Code 不会恢复到网络路径上的 worktree。
* **任何其他结尾**：消息命名问题及其修复，例如删除 `core.worktree` 重定向或重新创建 worktree；遵循它。在删除消息说其 git 身份无法验证的目录之前，首先解决命名的原因，例如 worktree 路径中的符号链接或 git 本身无法运行，因为目录可能是健康的。当您确实重新创建时，从旧目录中拯救您需要的任何更改；它保留在磁盘上。

### 会话在其 worktree 外恢复

当您交互式恢复会话且 Claude Code 无法将其返回到其 worktree 时，Claude Code 会使用下面的消息之一说明。当 Claude Code 清除 worktree 绑定时，它在会话记录中记录清除。如果您[抑制记录写入](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)，消息改为说绑定无法被清除，Claude Code 将在稍后恢复时重新检查 worktree。

| 消息开头 | 发生了什么以及要做什么 |
| :- | :- |
| `Your worktree <path> no longer exists` | worktree 目录被删除。会话在当前目录中继续而不隔离，Claude Code 清除 worktree 绑定。无需操作。 |
| `Could not verify your worktree <path> this time` | Claude Code 无法验证 worktree，通常是由于暂时原因；绑定被保留，会话在当前目录中继续而不隔离。再次恢复以重试；如果它继续发生，在新会话中进入 worktree，并在[Claude Code 拒绝使用 worktree](#claude-code-refuses-to-use-a-worktree) 下找到与拒绝消息匹配的项目，该消息可能命名主检出的元数据而不是 worktree 的。 |
| `Did not re-enter your worktree <path>` | Claude Code 拒绝 worktree 绑定为不安全；它清除绑定，会话继续而不隔离。消息包括特定的拒绝：请在[Claude Code 拒绝使用 worktree](#claude-code-refuses-to-use-a-worktree) 下找到匹配的项目，因为修复对某些拒绝是重新创建，对其他的是路径更改。 |
| `Could not re-enter your worktree <path>` | Claude Code 无法从您启动的地方为 worktree 担保，最常见的是因为您从其内部启动；绑定被保留。消息的其余部分说明了修复方法；请在[Claude Code 拒绝使用 worktree](#claude-code-refuses-to-use-a-worktree) 下找到匹配的项目。 |

在[非交互式 `-p` 运行](https://code.claude.com/docs/zh-CN/headless)和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/sessions.md) 中，当 Claude Code 在 stderr 上打印 `Notice:` 消息时，会话会在不隔离的情况下继续。当它打印 `Error:` 消息时，它会拒绝恢复并停止。

使用 `--output-format stream-json`，拒绝也到达 stdout 作为 `result` 消息，子类型 `error_during_execution`，其 `errors` 数组携带相同的文本，因此 Agent SDK 应用程序接收原因而不仅仅是非零退出。在 v2.1.260 之前，worktree 恢复拒绝没有产生 `result` 消息。

消息与交互式消息表中的形状不同：

* `Error: cannot resume into worktree <path>: ...This session was not started.` 对于表中显示为 `Did not re-enter` 的拒绝。Claude Code 在退出前清除 worktree 绑定，错误说明了这一点；下次您恢复对话时，会话在当前目录中继续而不使用 worktree 隔离。在 v2.1.260 之前，Claude Code 没有写入清除的绑定，所以同一恢复的每次重试都以相同的错误失败。

  如果您[抑制记录写入](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)，清除无法被保存。错误然后说相同的命令将再次被拒绝，并命名 `--fork-session` 和启动新对话作为在没有 worktree 的情况下继续的方式。
* `Error: could not verify worktree <path> for this resume, so the resume was aborted...` 对于 `Could not verify`
* `Error: ...The worktree binding is kept.` 对于 `Could not re-enter`
* `Notice: the worktree <path> for this session no longer exists...` 或 `was partly removed...` 对于已删除的 worktree；Claude Code 打印它并继续会话，如交互式恢复一样

拒绝结尾嵌入在每个错误中与交互式通知共享，因此它仍然匹配[Claude Code 拒绝使用 worktree](#claude-code-refuses-to-use-a-worktree) 下的其条目。

在 stream-json 结果中，[`startup_failure_reason`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#startup_failure_reason) 对于 `could not verify worktree` 错误是 `worktree_unverified`，对于 `cannot resume into worktree` 和 `The worktree binding is kept` 错误是 `worktree_resume_refused`。应用程序可以根据它决定后续处理，而不是匹配错误文本。在 v2.1.274 之前，结果没有携带 `startup_failure_reason` 字段。

## 另请参阅

Worktrees 处理文件隔离。下面的相关页面涵盖将工作委派到这些隔离的检出中、在它们之间传递发现以及在您创建的会话之间切换：

* [子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)：在会话内将工作委派给隔离的代理
* [跨会话消息传递](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)：让您的 worktrees 中的会话相互传递发现
* [代理团队](https://code.claude.com/docs/zh-CN/agent-teams.md)：自动协调多个 Claude 会话
* [管理会话](https://code.claude.com/docs/zh-CN/sessions.md)：命名、恢复和在对话之间切换
* [在独立的 worktree 中运行桌面会话](https://code.claude.com/docs/zh-CN/desktop.md#run-a-session-in-its-own-worktree)：桌面应用中由 worktree 支持的会话
