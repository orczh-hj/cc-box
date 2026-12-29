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

# Bash 沙箱隔离概述

> 了解什么是 Bash 沙箱隔离、它限制哪些命令、它如何与权限配合工作，以及它是否适合您的工作。

Claude 会在您的计算机上运行 shell 命令来完成安装软件包、运行测试等工作。默认情况下，这些命令可以更改您有权编辑的任何文件，并连接到您能访问的任何网站或服务器。

Bash 沙箱隔离会在沙箱中运行 Claude 的 shell 命令。沙箱是操作系统对正在运行的程序施加的一组限制。在您[启用它](https://code.claude.com/docs/zh-CN/sandbox-setup.md)之前，沙箱隔离处于关闭状态。

> [!WARNING]
>
> Bash 沙箱隔离并不是安全边界。任何能够决定 Claude 运行哪些命令的人（例如通过恶意仓库）都可以绕过它。其中一种方式是让 Claude 在沙箱之外重新运行某个命令。要限制 Claude Code 本身能够访问的内容，请在[容器或虚拟机](https://code.claude.com/docs/zh-CN/sandbox-environments.md)中运行它。

启用沙箱隔离后，Claude 的 shell 命令默认具有以下访问权限：

* **写入文件**：命令可以写入您启动 Claude Code 时所在的文件夹，以及 Claude Code 创建的一个临时文件夹。写入其他任何位置（例如直接写入您的主文件夹）可能会失败。
* **连接网络**：当命令要连接到您尚未允许的网站或服务器（例如软件包注册表）时，Claude Code 可以先询问您。
* **读取文件**：命令可以读取您的大部分文件，包括许多凭据。您可以[拒绝访问](https://code.claude.com/docs/zh-CN/sandbox-setup.md#protect-credentials)特定文件。

Bash 沙箱隔离可在 macOS、Linux 和 WSL2 上运行。在 Windows 上，请在 [WSL2](https://code.claude.com/docs/zh-CN/setup.md#install-in-wsl) 中运行 Claude Code 以使用它。要为团队强制启用沙箱隔离，请参阅[为您的组织强制启用 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md)。

## 何时使用 Bash 沙箱隔离

Claude 运行的命令可能会无意中执行您不希望发生的操作，例如删除错误文件夹中的文件，或从陌生网站下载脚本。

Bash 沙箱隔离可以拦截这类错误。启用沙箱隔离后，此类命令可能会失败，而不是更改您启动 Claude Code 时所在文件夹之外的文件，或连接到您尚未允许的网站。无论您是自己批准这些命令还是使用[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)，这些限制都适用于沙箱化命令。

## Bash 沙箱隔离涵盖的命令

Claude 通过[工具](https://code.claude.com/docs/zh-CN/tools-reference.md)执行操作，其中有三个工具会运行 shell 命令。沙箱隔离涵盖来自这三个工具的命令：

* **Bash**：运行 shell 命令，例如构建和测试
* **[PowerShell](https://code.claude.com/docs/zh-CN/tools-reference.md#powershell-tool)**：如果您启用了 PowerShell 工具，则运行 PowerShell 命令
* **[Monitor](https://code.claude.com/docs/zh-CN/tools-reference.md#monitor-tool)**：在后台运行命令，并将其输出流式传输给 Claude

由 Bash、PowerShell 或 Monitor 命令启动的程序也会在沙箱中运行。[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)使用同一个沙箱。

### 在沙箱外运行的工具和程序

Claude 还可以不通过 shell 命令，而是通过 [Read](https://code.claude.com/docs/zh-CN/tools-reference.md#read-tool-behavior)、[Edit](https://code.claude.com/docs/zh-CN/tools-reference.md#edit-tool-behavior) 和 [Write](https://code.claude.com/docs/zh-CN/tools-reference.md#write-tool-behavior) 等内置工具读取和更改文件。这些工具由 Claude Code 自身运行，因此沙箱不会限制它们。您的[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#read-and-edit)和[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)决定它们可以读取或更改哪些文件。如果 Claude 使用 `sed` 等 shell 命令更改文件，该命令默认会在沙箱中运行。

命令 [hook](https://code.claude.com/docs/zh-CN/hooks.md) 和本地 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)在沙箱外运行，拥有与您相同的访问权限。[Bash 沙箱隔离参考](https://code.claude.com/docs/zh-CN/sandbox-reference.md#what-runs-outside-the-sandbox)列出了更多在沙箱外运行的程序和命令，例如您排除的命令。

## 权限与沙箱隔离如何协同工作

Claude 想要运行的 shell 命令会先经过权限检查，然后再经过沙箱隔离：

1. **权限决定命令是否运行。** Claude Code 会检查您的[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)和[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)。在 Manual 权限模式下，Claude Code 可以请您批准该命令。在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下，Claude Code 可以在不询问您的情况下批准命令。
2. **沙箱隔离在命令运行时对其加以限制。** 默认情况下，由操作系统允许或阻止命令的文件写入。被阻止的写入会失败并报错。Claude Code 还会检查命令所连接的网站和服务器。

例如，您在名为 `~/my-app` 的文件夹中启动 Claude Code，并使用 Manual 权限模式。Claude 请求运行两个 `touch` 命令，用于创建空文件。您批准了这两个命令。

下表显示了沙箱隔离关闭和开启时的结果：

| Claude 运行的命令 | 沙箱隔离关闭 | 沙箱隔离开启 |
| :- | :- | :- |
| `touch notes.txt` | 在 `~/my-app` 中创建该文件 | 在 `~/my-app` 中创建该文件 |
| `touch ~/notes.txt` | 在您的主文件夹中创建该文件 | 在 Linux 和 WSL2 上失败并显示 `Read-only file system`，在 macOS 上失败并显示 `Operation not permitted` |

这两个命令都通过了权限检查。沙箱阻止了 `touch ~/notes.txt`，因为您的主文件夹不在沙箱化命令可以写入的文件夹之列。在自动模式下，沙箱同样会阻止该写入，然后 Claude 可以在不询问您的情况下在沙箱外重新运行该命令。

启用沙箱隔离后，您的权限还决定命令能否离开沙箱，或连接到您尚未允许的网站或服务器：

* **在沙箱外运行命令**：Claude 可以请求这样做，例如在命令失败之后。在 Manual 权限模式下，您会看到一个权限提示。在终端中，其标题包含 **unsandboxed** 一词。自动模式、`bypassPermissions` 模式或匹配的[允许规则](https://code.claude.com/docs/zh-CN/permissions.md)可以在不提示的情况下批准该请求。
* **连接到您尚未允许的网站或服务器**：在 Manual 权限模式下，Claude Code 默认会询问您。在 `bypassPermissions` 模式下，命令可以在不提示的情况下连接。Bash 沙箱隔离参考介绍了[每种权限模式的处理方式](https://code.claude.com/docs/zh-CN/sandbox-reference.md#hosts-outside-your-allowed-domains)。

您还可以启用[自动允许](https://code.claude.com/docs/zh-CN/sandbox-setup.md#sandbox-modes)，这是一种会为您批准大多数沙箱化 Bash 命令的沙箱模式，从而减少您看到的权限提示。

## 开始使用 Bash 沙箱隔离

要启用 Bash 沙箱隔离，请在 Claude Code 中运行 `/sandbox` 并选择一种沙箱模式。在 Linux 和 WSL2 上，请先安装两个软件包。[设置 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-setup.md)会逐步介绍这两个步骤，然后说明如何允许您的工作所需的文件夹、网站和程序。

如果启用沙箱隔离后某个命令失败，请在[排查 Bash 沙箱隔离问题](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md)中查找其错误消息。该页面还提供了[适用于 Ubuntu 的 AppArmor 配置文件](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#add-an-apparmor-profile-for-bubblewrap)。有关默认访问权限以及每种权限模式的处理方式，请参阅 [Bash 沙箱隔离参考](https://code.claude.com/docs/zh-CN/sandbox-reference.md)。
