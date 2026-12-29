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

# 检查点功能

> 跟踪、回溯和总结 Claude 的编辑和对话以管理会话状态。

Claude Code 会在您工作时自动跟踪 Claude 所做的文件编辑。要撤销编辑，请在会话中运行 `/rewind` 或其别名 `/undo` 以打开[回溯菜单](#rewind-and-summarize)。

## 检查点的工作原理

检查点是 Claude 所编辑文件的还原点。

### 自动跟踪

Claude Code 会跟踪其文件编辑工具所做的更改：

* 您发送的每条开启新轮次的提示词都会创建一个新的检查点
* Claude Code 会为会话中最近的 100 个检查点保留文件快照。丢弃较旧的检查点时，会删除不再被任何剩余检查点引用的快照文件，但每个文件的首个快照除外。
* Claude Code 会将检查点与对话一起保存，因此在恢复会话后您仍然可以运行 `/rewind`
* Claude Code 会在[保留期清理](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)中删除会话的文件快照，默认情况下约为该会话最后一次保存快照后的 30 天。回退到快照已被删除的检查点时，可能会失败并显示 [`No files were restored`](https://code.claude.com/docs/zh-CN/errors#no-files-were-restored)。如需更长时间地保留快照，请设置 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays)。

### 回退与摘要

运行 `/rewind`，或在提示词输入框为空时按两次 `Esc`，即可打开回退菜单。

> [!NOTE]
>
> 在 [vim 模式](https://code.claude.com/docs/zh-CN/interactive-mode.md#vim-editor-mode)下，请在 NORMAL 模式中按两次 `Esc`。在 vim 模式之外，如果提示词输入框中有文本，双击 `Esc` 会清除该文本，而不是打开菜单。被清除的文本会保存到输入历史记录中，因此在回退菜单中操作完成后，按 `Up` 即可找回。

回退菜单会列出您在会话期间发送的提示词。选择您要操作的位置，然后选择一个操作：

* **Restore code and conversation**：将代码和对话都恢复到该位置
* **Restore conversation**：回退到该消息，同时保留当前代码
* **Restore code**：还原文件更改，同时保留对话
* **Summarize from here**：将从该位置开始往后的对话压缩为摘要，以释放上下文窗口空间
* **Summarize up to here**：将该位置之前的对话压缩为摘要，并完整保留之后的消息
* **Never mind**：返回消息列表，不做任何更改

只有当所选检查点存在可还原的已跟踪文件更改时，才会显示这两个代码恢复选项。

恢复对话或选择 Summarize from here 后，所选消息中的原始提示词会恢复到输入框中，以便您重新发送或编辑。

选择 Summarize up to here 后，您会停留在对话末尾，输入框为空。无论选择哪个摘要选项，对话中被压缩消息所在的位置都会显示一个 **Summarized conversation** 标记。

#### 删除已回退的消息

您回退掉的消息会保留在该会话的[会话记录](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)中，直到[保留期清理](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)将其删除；您的提示词也会保留在[提示词历史记录](https://code.claude.com/docs/zh-CN/claude-directory.md#kept-until-you-delete-them)中。

如需删除某个项目的会话记录、提示词历史记录及相关状态，请在 shell 中运行 [`claude purge`](https://code.claude.com/docs/zh-CN/claude-directory#clear-local-data)。您粘贴的图片和[大段文本](https://code.claude.com/docs/zh-CN/terminal-config.md#paste-large-content)在清除后仍会保留，直到保留期清理按时间将其删除。如需尽早删除它们，请删除 `~/.claude/paste-cache/` 以及 [Claude Code 临时目录](https://code.claude.com/docs/zh-CN/claude-directory.md#session-scratchpad-directory)下每个会话的 `images/` 文件夹。

#### 如果在发送下一条提示词之前退出，已回退的消息可能会重新出现

要移除重新出现的已回退消息，请在该会话中运行 `/rewind`，选择您之前回退到的那条提示词，然后选择 **Restore conversation** 选项。在退出之前，请向 Claude 发送一条提示词。您已恢复的文件会保持回退后的状态。

#### 回退到已清除的对话之前

如果您之前在同一个 Claude Code 进程中运行过 `/clear`，回退菜单会在列表顶部显示一个额外条目，标记为 `/resume <session-id> (previous session)`。选择该条目即可恢复运行 `/clear` 之前处于活动状态的对话。在您退出 Claude Code 或恢复其他会话之前，该条目会一直可用。

#### 引导摘要

摘要不会更改磁盘上的文件，原始消息也会保留在会话记录中，因此 Claude 仍然可以引用其中的细节。如需引导摘要的侧重点，请使用方向键高亮某个 **Summarize** 选项，在该行显示 **add context (optional)** 的位置输入说明，然后按 `Enter`。使用数字键选择该选项则会立即生成摘要，不附带任何说明。

> [!NOTE]
>
> 摘要会让您停留在同一会话中并压缩上下文，类似于有针对性的 `/compact`。如果想在完整保留原始会话的同时另起分支尝试不同的方法，请改用 [`/branch`](https://code.claude.com/docs/zh-CN/sessions#branch-a-session) 或 `claude --continue --fork-session`。

### 在 VS Code 中回退

在 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)中，您可以从聊天面板进行回退。将鼠标悬停在某条消息上，点击其回退按钮，然后选择一个选项：

* **Rewind code to here**：在[限制](#limitations)范围内，将文件更改还原到此消息之前的状态，并保留完整对话。
* **Fork session from here**：从此消息处开启对话的新分支，并保留文件更改。
* **Fork session and rewind code**：开启对话的新分支，并将文件更改还原到此消息之前的状态。
* **Rewind session to here**：将此会话替换为一个在此消息之前结束的副本，同时完整保留代码更改。如需查看之后的消息，请在 [**Archived sessions**](https://code.claude.com/docs/zh-CN/vs-code-guide.md#archive-or-restore-a-session) 下打开原始会话。需要 Claude Code v2.1.339 或更高版本，并启用 [**New Look** 设置](https://code.claude.com/docs/zh-CN/vs-code-settings.md#turn-the-new-look-on-or-off)。

## 常见用例

Checkpoints 在以下情况下特别有用：

* **探索替代方案**：尝试不同的实现方法，而不会丢失起点
* **从错误中恢复**：快速撤销引入错误或破坏功能的更改
* **迭代功能**：进行变体实验，知道您可以恢复到工作状态
* **释放上下文空间**：从中点开始总结冗长的调试会话，保持初始说明完整

## 限制

### Bash 命令更改未跟踪

一旦 Claude 在您的对话中使用其文件编辑工具编辑过某个文件，`/rewind` 就会撤销之后 Bash 命令对该文件所做的更改。仅由 Bash 命令更改过的文件不会被跟踪，并保持原样。要还原此类文件，请使用版本控制，例如 Git。

在每条提示词下，回溯菜单会统计对 Claude 已编辑过的文件所做的更改，无论这些更改由什么产生。如果某条提示词中有 shell 命令更改了此类文件，该提示词同样会列出文件更改。

### 子代理编辑未恢复

[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)使用 Claude 的文件编辑工具进行编辑，但 Claude Code 通常不会在您的会话检查点中捕获这些编辑。回溯是否恢复这些编辑取决于子代理的运行方式：

* **前台分叉 skill**：在前台运行的[具有 `context: fork` 的 skill](https://code.claude.com/docs/zh-CN/skills#run-skills-in-a-subagent)会在您自己的轮次期间编辑您的工作树，因此回溯会照常恢复其编辑。设置 `background: false` 以在前台运行分叉；有几种情况（[列在 skill 页面上](https://code.claude.com/docs/zh-CN/skills.md#run-skills-in-a-subagent)）无论设置如何都会在那里运行。
* **任何其他子代理**：回溯只会恢复 Claude 已在您的对话中编辑过的文件。子代理对其他文件的编辑会保留，因此请使用版本控制（例如 Git）来还原它们。这包括在后台运行的分叉 skill（默认设置）和后台 [`/code-review --fix`](https://code.claude.com/docs/zh-CN/code-review-local) 运行。

### 外部更改可能会丢失

如果 Claude 在您的对话中对某个文件使用过其文件编辑工具，恢复代码可能会丢弃您或其他会话在所选检查点之后对该文件所做的更改。请在恢复之前自行提交或复制该文件。Claude 的文件编辑工具未触及的文件会保持原样。

### 中途发送的消息未检查点

在回溯菜单中，您[在 Claude 仍在工作时输入的](https://code.claude.com/docs/zh-CN/interactive-mode.md#queue-messages-while-claude-works)消息可能会被标记为 **No code restore**。被标记的消息没有属于自己的[检查点](#how-checkpoints-work)。

要撤销 Claude 在该消息之后所做的文件编辑，请选择启动该轮次的提示词，然后选择 **Restore code** 或 **Restore code and conversation**。这会还原 Claude 在整个轮次中所做的文件编辑，包括您的消息到达之前所做的编辑。

### 符号链接和硬链接路径未恢复

当您从 `/rewind` 菜单中选择 **Restore code** 或 **Restore code and conversation** 时，Claude Code 会跳过任何是符号链接或硬链接的跟踪路径，并显示 `Restored the code, but skipped N files` 警告。跳过的文件保持其当前内容。要撤销会话对其中一个文件的更改，请要求 Claude 反转编辑或自己编辑文件。

要查看恢复跳过的路径，请在恢复前使用 `/debug` 打开调试日志：`~/.claude/debug/<session-id>.txt` 中的调试日志会列出每个跳过的路径。有关每个跳过原因和恢复步骤，请参阅[错误参考中的 skipped-files 条目](https://code.claude.com/docs/zh-CN/errors.md#restored-the-code-but-skipped-files)。

### 不是版本控制的替代品

Checkpoints 设计用于快速的会话级恢复。对于永久版本历史和协作，继续使用版本控制（例如 Git）进行提交、分支和长期历史。

## 另请参阅

* [交互模式](https://code.claude.com/docs/zh-CN/interactive-mode.md) - 快捷键和会话控制
* [命令](https://code.claude.com/docs/zh-CN/commands.md) - 使用 `/rewind` 访问 checkpoints
* [CLI 参考](https://code.claude.com/docs/zh-CN/cli-reference.md) - 命令行选项
