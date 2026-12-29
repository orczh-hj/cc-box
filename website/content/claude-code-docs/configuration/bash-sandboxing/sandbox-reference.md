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

# Bash 沙箱隔离参考

> Bash 沙箱隔离参考：默认访问权限、在沙箱外运行的内容、各权限模式下对新主机的处理，以及沙箱设置所在的设置文件。

Bash 沙箱隔离是 Claude Code 的一项功能，由操作系统限制 Claude 运行的 shell 命令可以在何处写入文件以及可以访问哪些网络主机。本页列出沙箱化命令可以访问的内容、在沙箱外运行的内容，以及仍由权限模式决定的请求。[Bash 沙箱隔离概述](https://code.claude.com/docs/zh-CN/sandboxing.md)介绍了沙箱隔离的工作原理，[设置参考](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-settings)介绍了每项设置。

## 沙箱化命令可以访问的内容

以下各节列出沙箱化命令默认可以写入、读取和连接的内容，以及哪些权限设置会改变这些访问权限。

### 沙箱化命令的默认访问权限

下表展示了在您更改任何沙箱设置之前，沙箱化命令可以访问的内容：

| 命令涉及的内容 | 默认可以访问的范围 |
| :- | :- |
| 写入文件 | 您的[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)、位于 `$TMPDIR` 的临时文件夹，以及[其他一些文件夹](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-filesystem) |
| 读取文件 | 在运行 Claude Code 的计算机上您可以读取的大多数文件，包括 `~/.npmrc` 和 `~/.kube/config` 等凭据文件。部分[常见凭据位置会被隐藏](#credentials-hidden-by-default) |
| 环境变量 | Claude Code 的环境，包括您导出的 `GITHUB_TOKEN` 等密钥 |
| 网络 | [允许列表](https://code.claude.com/docs/zh-CN/sandbox-setup.md#network-isolation)中的主机，该列表初始为空 |

主机是指以域名命名的网站或服务器，例如 `example.com`。对于其他主机，[由您的权限模式决定](#hosts-outside-your-allowed-domains)是询问您、让命令连接，还是阻止连接。

[设置 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-setup.md#configure-sandboxing)介绍了如何允许其他文件夹和主机，或拒绝访问凭据。

### 默认隐藏的凭据

在 macOS、Linux 和 WSL2 上，沙箱默认对沙箱化命令隐藏以下凭据位置。这也包括在[自托管运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments)上运行的沙箱化命令。需要 Claude Code v2.1.341 或更高版本。[部分 Claude Desktop 会话](#hidden-credentials-in-claude-desktop)会让这些位置保持可读。

| 凭据 | 隐藏的位置 |
| :- | :- |
| SSH | `~/.ssh`，但 `known_hosts`、`allowed_signers` 以及最多 100 个 `*.pub` 文件除外 |
| AWS | `~/.aws` |
| Google Cloud | `~/.config/gcloud` |
| Azure | `~/.azure` |
| Okta | `~/.okta` |
| Vault | `~/.vault-token` |
| Terraform | `~/.terraform.d/credentials.tfrc.json` 和 `~/.terraformrc` |
| GnuPG | `~/.gnupg` |
| Claude Code | 其登录令牌文件 |

> [!WARNING]
>
> 该列表仅适用于沙箱化命令。Claude 的 Read 工具、非沙箱重试以及[其他在沙箱外运行的内容](#what-runs-outside-the-sandbox)仍然可以读取这些位置。要阻止 Read 工具，请添加[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md)，例如 `Read(~/.aws/**)`。
>
> 如果您[禁用了文件系统隔离](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-filesystem-disabled)，或者在 Linux 和 WSL2 上设置了 [`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`](https://code.claude.com/docs/zh-CN/env-vars#what-the-subprocess-environment-scrub-removes)，则该列表不适用。如果您在某个位置内启动 Claude Code，或授予了对该位置的写入权限（例如通过 `filesystem.allowWrite` 或 `--add-dir`），该位置也会变为可读。在 Linux 和 WSL2 上，命令可以读取在其启动之后创建或被替换的位置。

npm、GitHub CLI、通过 HTTPS 使用的 Git、Docker 和 Kubernetes 的凭据保持可读，因为日常命令会用到它们。环境变量、macOS 钥匙串、保存在 `~/.claude.json` 中的 API 密钥，以及存储在其他位置的凭据不在覆盖范围内。在 WSL2 上，Windows 用户配置文件中的凭据也不在覆盖范围内。要保护其他文件或某个环境变量，请[添加您自己的条目](https://code.claude.com/docs/zh-CN/sandbox-setup.md#protect-credentials)。

要让沙箱化命令重新读取某个位置，请在用户设置中将其确切路径添加到 [`filesystem.allowRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread)。要关闭整个列表，请在同一文件中将 [`sandbox.credentials.preset`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials-preset) 设置为 `"none"`。如果您的组织[将 `allowRead` 限制为仅使用托管设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowmanagedreadpathsonly)，请让管理员进行更改。您信任的仓库仍然可以通过 hook、MCP 服务器以及其他任何[在沙箱外运行的内容](#what-runs-outside-the-sandbox)读取这些位置。

### Claude Desktop 中的隐藏凭据

在 Claude Desktop **Code** 选项卡的某些会话中，即使您将 [`sandbox.credentials.preset`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials-preset) 设置为 `"standard"`，沙箱化命令也可以读取[默认隐藏的凭据位置](#credentials-hidden-by-default)。

哪些 Desktop 会话会隐藏这些位置可能会发生变化，因此即使您的沙箱化命令已经可以正常工作，也请对每个需要隐藏或可读的位置进行配置。要在 Desktop 和终端会话中选择沙箱化命令可以读取的内容，请在运行该会话的计算机上编辑 `~/.claude/settings.json`：

* **隐藏某个位置**：为其路径在 [`sandbox.credentials.files`](https://code.claude.com/docs/zh-CN/sandbox-setup#protect-credentials) 中添加一个 `deny` 条目，例如 `~/.aws` 或 `~/.claude/.credentials.json`
* **让命令读取会话默认隐藏的位置**：将其确切路径添加到 [`sandbox.filesystem.allowRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread)。如果您的组织[将 `allowRead` 限制为仅使用托管设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowmanagedreadpathsonly)，请让管理员添加该条目。

如果您是管理员，请在添加托管设置之前查看 [Claude Code 何时应用 Desktop 传递给它的策略](https://code.claude.com/docs/zh-CN/managed-settings.md#let-an-embedding-host-add-policy)。除非您的[最高优先级托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)将 [`parentSettingsBehavior`](https://code.claude.com/docs/zh-CN/settings-reference#parentsettingsbehavior) 设置为 `"merge"`，否则 Claude Code 可能会丢弃该策略；如果沙箱仅由 Desktop 启用，这会导致沙箱被关闭。在 Windows 上，如果您创建了托管设置文件，用户还会失去 WSL 会话，直到您[允许它们](https://code.claude.com/docs/zh-CN/admin-setup.md#wsl-sessions-in-claude-code-desktop)。

### 阻止读取工作目录之外的内容

沙箱化命令默认可以读取您主文件夹中的文件。要限制这些读取，请在[设置文件](#settings-files-for-sandbox-settings)中将 [`permissions.blockReadsOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockreadsoutsideworkingdirectories) 键设置为 `true`。需要 Claude Code v2.1.257 或更高版本。

该键会限制沙箱化命令在您的主文件夹和常见挂载点（例如 `/mnt`）中可以读取的内容。它们仍然可以读取您的[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)以及 Git 和 Claude Code 所需的部分文件。Claude 的文件工具（例如 Read 和 Grep）也会拒绝大多数位于工作目录之外的读取。设置参考列出了[哪些内容保持可读，以及该阻止何时会跳过沙箱化命令](https://code.claude.com/docs/zh-CN/settings-reference.md#sandboxed-commands-under-the-block)。

### 沙箱化写入可能失败的配置文件

即使在您的工作目录内，沙箱化命令对某些配置文件的写入也可能失败。这类文件包括 `.claude` 设置文件、`.mcp.json`、`.git/hooks`、`.git/config`、`.zshrc`、`.vscode`、`.idea` 以及 `~/.claude` 的大部分内容。例如，`git config user.name "Your Name"` 会写入 `.git/config`，因此可能会失败。请在 Claude Code 之外自行编辑这些配置文件。

要查看当前会话的更多路径，请运行 `/sandbox` 并查看 **Config** 选项卡上的 **Writes denied** 行。

### 改变沙箱访问权限的权限规则

Claude Code 可以将[设置文件](#settings-files-for-sandbox-settings)中的以下[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)应用于沙箱化命令：

* **域名**：`WebFetch(domain:host)` 允许规则和拒绝规则。网络权限提示中的 **Yes, and don't ask again** 选项会添加一条此类允许规则。
* **写入路径**：`Edit(path)` 允许规则和拒绝规则
* **读取路径**：`Read(path)` 拒绝规则

对于域名，请使用确切的主机名或 `*.example.com`，因为沙箱隔离会忽略 `example.*` 这类域名通配符。关于路径中的通配符，请查看[沙箱路径中通配符的适用位置](https://code.claude.com/docs/zh-CN/settings-reference.md#where-wildcards-work-in-sandbox-paths)。

### 沙箱网络代理

默认情况下，操作系统会阻止沙箱化命令的直接网络连接，因此命令会通过您计算机上的沙箱网络代理进行连接。该代理会根据您允许和拒绝的域名检查每个主机。

大多数数据库驱动程序会忽略代理的环境变量（例如 `HTTPS_PROXY`），因此即使连接的是您允许的主机也会失败。[Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#tools-that-ignore-the-proxy)介绍了如何运行这类程序。

> [!WARNING]
>
> 该代理检查的是主机名，这可能给[域前置](https://code.claude.com/docs/zh-CN/agent-sdk/secure-deployment.md#sandbox-runtime)留下空间。

## 在沙箱外运行的内容

沙箱隔离覆盖 Claude 通过 Bash、PowerShell 和 Monitor 工具运行的 shell 命令，以及这些命令启动的程序。Claude 的文件和网络工具（例如 Read、Edit、Write、WebFetch 和 WebSearch）在沙箱外运行，并遵循您的[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)。Claude 通过 [computer use](https://code.claude.com/docs/zh-CN/computer-use.md) 控制的应用同样不在沙箱中运行，Claude Code 为 [worktree](https://code.claude.com/docs/zh-CN/worktrees.md) 等功能运行的 git 命令也是如此。

在 Claude Code 中配置的程序可以拥有与您在计算机上相同的访问权限运行，例如：

* 命令 [hook](https://code.claude.com/docs/zh-CN/hooks.md)
* 本地 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)
* [插件](https://code.claude.com/docs/zh-CN/plugins/security.md#understand-what-a-plugin-can-do)的 LSP 服务器和监视器
* [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#what-a-mod-can-reach)
* 您的[状态栏](https://code.claude.com/docs/zh-CN/statusline.md)命令和 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 脚本

shell 命令也可以在沙箱外运行，例如：

* 您[排除](https://code.claude.com/docs/zh-CN/sandbox-setup.md#run-commands-outside-the-sandbox-with-excludedcommands)的命令
* Claude [在沙箱外重试](https://code.claude.com/docs/zh-CN/sandbox-setup.md#the-unsandboxed-retry-escape-hatch)的命令
* 您[在 Claude Code 提示符下 `!` 之后](https://code.claude.com/docs/zh-CN/interactive-mode#shell-mode-with-prefix)输入的命令
* Claude 在[沙箱隔离启动失败](https://code.claude.com/docs/zh-CN/sandbox-setup.md#require-a-working-sandbox)时运行的命令

要限制在沙箱外运行的工具和命令，请在配有网络允许列表的[容器或虚拟机](https://code.claude.com/docs/zh-CN/sandbox-environments.md)中运行 Claude Code（本地模式）。

### 在沙箱内写入的 Git 数据

沙箱化命令可以写入仓库 `.git` 文件夹的部分内容。如果它在其中植入恶意文件，那么下次您、Claude Code 或 CI 运行 git 时，git 可能会在沙箱外写入文件或运行程序。

要降低这一风险，请将[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)与[常规权限](https://code.claude.com/docs/zh-CN/sandbox-setup.md#sandbox-modes)沙箱模式搭配使用，或[阻止写入](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-filesystem-denywrite) `.git` 文件夹。在链接的 worktree 中，请阻止主仓库的 `.git` 文件夹。如果您阻止了写入，执行写入操作的 git 命令（例如 `git commit`）在沙箱内会失败。

## 沙箱隔离开启时的批准

以下各节列出仍由您的[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)决定的请求，以及 [auto-allow](https://code.claude.com/docs/zh-CN/sandbox-setup.md#auto-allow-mode) 仍可能询问的命令。

### 各权限模式下的新主机和非沙箱命令

在沙箱隔离开启时，当命令尝试连接您尚未允许的主机时，仍由您的权限模式决定如何处理。当 Claude 请求在沙箱外运行命令时（例如在失败之后），同样由您的权限模式决定。被拒绝的域名、`strictAllowlist` 设置或托管的 `allowManagedDomainsOnly` 设置可能会在您的权限模式处理之前就[拒绝某个主机](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#connection-blocked-by-network-allowlist)。

下表展示了在两种[沙箱模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#sandbox-modes)下、即使允许的域名列表为空时，每种权限模式如何处理这两类请求：

| 权限模式 | 您尚未允许的主机 | 需要批准的非沙箱命令 |
| :- | :- | :- |
| 手动、`acceptEdits` | 询问您 | 询问您 |
| `auto` | Claude 可以在命令的 `allowed_domains` 参数中指明该主机，由[分类器](https://code.claude.com/docs/zh-CN/permission-modes.md#how-the-classifier-evaluates-actions)与命令一起审查。Claude 未指明的主机可能会被阻止 | 由分类器决定，但[任何模式都不会自动批准的操作](https://code.claude.com/docs/zh-CN/permission-modes.md#actions-no-mode-auto-approves)除外 |
| `plan` | 如果 `bypassPermissions` 模式可用，命令可以连接。否则会询问您 | 请参阅[计划模式如何处理命令](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode) |
| `dontAsk` | 被阻止 | 被拒绝 |
| `bypassPermissions` | 命令直接连接，不显示提示 | 命令可以直接运行，不显示提示，但[任何模式都不会自动批准的操作](https://code.claude.com/docs/zh-CN/permission-modes.md#actions-no-mode-auto-approves)除外 |

某些非沙箱命令可以跳过批准，例如：

* 与 `Bash(curl *)` 等允许规则匹配的非沙箱重试和[排除的命令](https://code.claude.com/docs/zh-CN/sandbox-setup.md#run-commands-outside-the-sandbox-with-excludedcommands)
* 只读的排除命令
* 在 `acceptEdits` 模式下排除的文件系统命令，例如 `mkdir` 和 `touch`

### auto-allow 仍可能询问的命令

开启 [auto-allow](https://code.claude.com/docs/zh-CN/sandbox-setup.md#auto-allow-mode) 后，Claude Code 会在不显示提示的情况下批准大多数沙箱化 Bash 命令。Claude Code 仍可能询问或阻止某些沙箱化命令，例如：

* 与 [Bash 拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#bash-rule-limits)匹配的命令，或与 `Bash(git push *)` 等[询问规则](https://code.claude.com/docs/zh-CN/permissions.md#how-permissions-interact-with-sandboxing)匹配的命令
* 某些指明了受 [`Read` 或 `Edit` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)约束的路径的命令，即使该路径位于 [`allowRead` 列表](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread)中。需要 Claude Code v2.1.345 或更高版本
* 针对已识别的[关键路径](https://code.claude.com/docs/zh-CN/permission-modes.md#which-paths-are-critical)的顶层 `rm` 或 `rmdir` 命令
* PowerShell 命令和某些 Monitor 命令
* 处于[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)或[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下的命令
* 先设置变量的命令，例如 `FOO=bar npm test`

## 沙箱设置所在的设置文件

请将沙箱设置添加到以下文件之一。文件决定了设置是应用于所有项目还是单个项目。

* **`~/.claude/settings.json`**：应用于所有项目。
* **`.claude/settings.local.json`**：应用于单个项目。Claude Code [可能会忽略此文件中的条目](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md#repository-settings-under-an-admin-required-sandbox)，例如当托管设置将 `allowManagedDomainsOnly` 设置为 `true` 或将 `allowUnsandboxedCommands` 设置为 `false` 时。[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#settings-and-provider)会从其运行所在的文件夹读取设置。

## 相关资源

以下页面介绍 Bash 沙箱隔离、其设置方法及其错误。

* [Bash 沙箱隔离概述](https://code.claude.com/docs/zh-CN/sandboxing.md)：什么是沙箱隔离，以及它如何与权限配合工作
* [设置 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-setup.md)：启用沙箱隔离，并允许文件夹、主机和程序
* [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md)：针对特定错误消息的修复方法
