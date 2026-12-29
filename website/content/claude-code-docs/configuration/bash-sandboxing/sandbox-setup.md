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

# 设置 Bash 沙箱隔离

> 选择沙箱模式，启用 Bash 沙箱隔离，检查其是否正常工作，并更改沙箱中运行的命令可以访问哪些文件夹、主机和凭据。

[Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)会限制 Claude 的 shell 命令可以写入的位置，以及它们可以连接的网站和服务器。本页介绍如何启用它并更改这些限制。Bash 沙箱隔离[并不是安全边界](https://code.claude.com/docs/zh-CN/sandboxing.md)。

## 前提条件

Bash 沙箱隔离所需的软件包取决于您的操作系统。

> [tab] macOS
>
> 在 macOS 上，Bash 沙箱隔离无需安装任何内容即可运行。

> [tab] Linux 和 WSL2
>
> 安装 bubblewrap 和 socat，这是 Linux 沙箱使用的两个程序。在 Debian 或 Ubuntu 上，使用以下命令安装这两个程序，然后重启 Claude Code。
>
> ```bash theme={null}
> sudo apt-get install bubblewrap socat
> ```
>
> 在 Ubuntu 上，[AppArmor 可能会阻止 bubblewrap 启动](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#apparmor-restriction-stops-bubblewrap)。

> [tab] Windows
>
> 在 Windows 上，请在 [WSL2](https://code.claude.com/docs/zh-CN/setup.md#set-up-on-windows) 中运行 Claude Code 以使用 Bash 沙箱隔离，并安装 Linux 和 WSL2 选项卡中列出的程序。

## 启用 Bash 沙箱隔离

要启用沙箱隔离，请从两种沙箱模式中选择一种。然后为[单个项目](#turn-on-for-one-project)或跨项目启用沙箱隔离，并运行两条测试命令。

如果您使用[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)，请在启用沙箱隔离后重启 Claude Code。重启后，Claude 可以[列出命令所需的网站和服务器](https://code.claude.com/docs/zh-CN/sandbox-reference.md#per-command-allowed-domains-in-auto-mode)。

### 选择沙箱模式

沙箱模式决定 Claude Code 请求您批准沙箱中命令的频率。两种沙箱模式应用的限制相同。

下表说明每种沙箱模式的作用以及何时选择它：

| 模式（`/sandbox` 中的标签） | 行为 | 适用场景 |
| - | - | - |
| **Sandbox commands, with regular permissions** | Claude Code 按照您的权限规则和权限模式请求批准。 | 您希望继续审查命令。 |
| **Sandbox commands, with auto-allow** | Claude Code 会替您批准大多数沙箱中的 Bash 命令，因此您看到的提示更少。 | 您希望减少提示。 |

常规权限是[默认设置](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-autoallowbashifsandboxed)。使用 auto-allow 时，[某些命令仍可能提示](https://code.claude.com/docs/zh-CN/sandbox-reference.md#commands-auto-allow-can-still-ask-about)，例如与 `Bash(git push *)` 等 [ask 规则](https://code.claude.com/docs/zh-CN/permissions.md)匹配的命令。

auto-allow 是一种沙箱模式。[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md)是一种权限模式，在该模式下由[分类器](https://code.claude.com/docs/zh-CN/permission-modes.md#how-the-classifier-evaluates-actions)审查 Claude 的操作。在 Claude Code v2.1.345 及更高版本中，auto-allow 不会在自动模式下批准命令。在更早的版本中，auto-allow 批准的命令可以跳过该分类器。如果在自动模式下每条命令都会提示您，请参阅[权限如何与沙箱隔离交互](https://code.claude.com/docs/zh-CN/permissions.md#how-permissions-interact-with-sandboxing)。

> [!WARNING]
>
> 使用 auto-allow 时，Bash 命令可以在沙箱中命令可写入的文件夹里更改或删除文件，而不会出现提示。命令写入到那里的脚本之后可能会在沙箱外运行。例如，Claude 可能请求在沙箱外重新运行它，或者您可能自己运行它。

### 使用 `/sandbox` 为单个项目启用沙箱隔离

`/sandbox` 命令为单个项目启用沙箱隔离。项目是指您启动 Claude Code 时所在的文件夹，或包含该文件夹的 git 仓库。Claude Code 会将您选择的沙箱模式保存在项目的 `.claude/settings.local.json` 文件中。

**1. 打开沙箱面板**

在 Claude Code 中输入 `/sandbox` 并按 Enter。

**2. 选择沙箱模式**

在 **Mode** 选项卡上，按向下箭头键进入列表。使用箭头键移动到某个沙箱模式，然后按 Enter。

勾号表示当前使用的沙箱模式。

![沙箱面板包含三个选项卡：Mode、Overrides 和 Config。Mode 选项卡列出三个选项：Sandbox commands, with auto-allow；Sandbox commands, with regular permissions（光标指向此项）；以及 No sandbox（带有勾号）。](https://mintcdn.com/claude-code/sOlfBQ4GetwJV4mg/images/sandbox-mode-tab-light.png?fit=max\&auto=format\&n=sOlfBQ4GetwJV4mg\&q=85\&s=9e66bdb7c00a71ae5b5d04e606b63136)

**3. 查看确认信息**

Claude Code 会打印一行信息，例如 `✓ Sandbox enabled with regular bash permissions`。

![对话中的 /sandbox 命令，后面跟着一行：Sandbox enabled with regular bash permissions。](https://mintcdn.com/claude-code/DEDiQLmRznKLGtmF/images/sandbox-enabled-light.png?fit=max\&auto=format\&n=DEDiQLmRznKLGtmF\&q=85\&s=ffdd9279ad6513890402006703058c42)

#### 如果 `/sandbox` 只显示 Dependencies 选项卡

当沙箱所需的某个程序缺失时，`/sandbox` 面板只显示 **Dependencies** 选项卡。该选项卡列出每个程序并标记缺失的程序。请安装它们，然后重启 Claude Code。如果该选项卡报告 Ubuntu 的 AppArmor 限制，请[修复该限制](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#apparmor-restriction-stops-bubblewrap)。

在这张来自 Linux 的截图中，bubblewrap 缺失。

![沙箱面板只有一个选项卡 Dependencies。它显示 ripgrep 已找到，bubblewrap 未安装并附有提示 apt install bubblewrap，socat 和 seccomp 过滤器已安装。](https://mintcdn.com/claude-code/DEDiQLmRznKLGtmF/images/sandbox-dependencies-tab-light.png?fit=max\&auto=format\&n=DEDiQLmRznKLGtmF\&q=85\&s=a04c35d2f6a949b04e34afd0d32ed42e)

### 跨项目启用沙箱隔离

要跨项目启用沙箱隔离，请将以下设置添加到 `~/.claude/settings.json`。

```json theme={null}
{
  "sandbox": {
    "enabled": true
  }
}
```

要使用 auto-allow，请将 `sandbox.enabled` 和 `sandbox.autoAllowBashIfSandboxed` 都设置为 `true`。Bash 沙箱隔离参考说明了[适用哪个设置文件](https://code.claude.com/docs/zh-CN/sandbox-reference.md#settings-files-for-sandbox-settings)。

您可以让 Claude 替您进行这些编辑。

### 检查沙箱隔离是否正常工作

两条会被沙箱阻止的命令可以显示沙箱隔离是否正常工作。请在 Manual [权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)下运行此检查。其他权限模式可能会批准 Claude 在沙箱外重新运行命令的请求，重新运行随后可能会成功。

**1. 以 Manual 权限模式启动 Claude Code**

在已启用沙箱隔离的项目中启动 Claude Code，并切换到 Manual 权限模式。请选择主文件夹以外的项目文件夹，因为第一条测试命令会写入主文件夹。

**2. 让 Claude 运行两条命令**

让 Claude 运行以下两条命令，如被询问，请批准每一条。

```bash theme={null}
touch ~/sandbox-probe
curl --noproxy '*' https://example.com
```

**3. 拒绝任何在沙箱外的重试**

如果 Claude 请求在沙箱外重新运行其中任一命令，请选择 **No** 选项。

**4. 查看错误**

Claude 会收到错误文本，因此可以询问 Claude 每个错误的内容。第一条命令在 Linux 和 WSL2 上以 `Read-only file system` 失败，在 macOS 上以 `Operation not permitted` 失败。第二条命令以 `Could not resolve host` 失败。

如果出现了 `~/sandbox-probe` 文件，请将其删除。然后输入 `/sandbox`，检查沙箱隔离是否已启用，以及[所需的程序](#dependencies-tab)是否已安装。

### 关闭沙箱隔离

要为当前所在项目关闭沙箱隔离，请运行 `/sandbox`，并在 **Mode** 选项卡上选择 **No sandbox** 选项。

当以下两个条件都成立时，**No sandbox** 选项可能不会出现：

* 您的管理员启用了 [`allowManagedDomainsOnly`](https://code.claude.com/docs/zh-CN/sandbox-admin-config#repository-settings-under-an-admin-required-sandbox) 设置
* 您在用户设置文件 `~/.claude/settings.json` 中启用了沙箱隔离

要恢复该选项，请从用户设置文件中删除 `sandbox.enabled` 键。这样，依赖该文件的其他项目中的沙箱隔离也会随之关闭。

## 更改沙箱中的命令可以访问的内容

当命令运行的程序需要沙箱[默认](https://code.claude.com/docs/zh-CN/sandbox-reference.md#filesystem-isolation)允许范围之外的文件夹或主机时，沙箱中的命令可能会失败。主机是指网站或服务器。

### 允许写入其他文件夹

要让沙箱中的命令写入其他文件夹，请将该文件夹添加到 `~/.claude/settings.json` 中的 `sandbox.filesystem.allowWrite` 设置。如果某个程序在您启动 Claude Code 的文件夹之外保存缓存或构建产物，它首次写入该位置时可能会失败。

> [!WARNING]
>
> 请确保您允许的任何文件夹都不在 `$PATH` 中，并远离 `~/.bashrc` 等 shell 启动文件。命令可能会将程序写入那里，而该程序之后可能会在沙箱外运行。

在 Linux 和 WSL2 上，请在添加每个文件夹之前先创建它，否则写入会以 `Read-only file system` 失败。以下 `allowWrite` 设置允许两个文件夹。

```json theme={null}
{
  "sandbox": {
    "filesystem": {
      "allowWrite": ["~/.cache/my-tool", "/tmp/build"]
    }
  }
}
```

### 允许访问网站或服务器

要让沙箱中的命令连接到某个网站或服务器，请允许其主机名，例如 `example.com`。在 Manual 权限模式下，尝试连接到您未允许的主机的命令可能会弹出 **Network request outside of sandbox** 提示。**Yes** 选项会在本次会话中允许该主机。

> [!WARNING]
>
> 命令可以将其读取的任何内容发送到您允许的主机，因此请避免允许 `github.com` 等范围宽泛的主机。

要预先允许主机，请在 `~/.claude/settings.json` 的 `sandbox.network.allowedDomains` 中列出它们。在此示例中，`example.com` 只匹配该主机，`*.example.com` 匹配 `www.example.com` 等子域名。

```json theme={null}
{
  "sandbox": {
    "network": {
      "allowedDomains": ["example.com", "*.example.com"]
    }
  }
}
```

### 阻止您未允许的主机

默认情况下，由您的[权限模式决定如何处理您未允许的主机](https://code.claude.com/docs/zh-CN/sandbox-reference.md#hosts-outside-your-allowed-domains)，因此即使您未允许任何主机，命令也可能访问网络。要在不提示的情况下拒绝这些主机，请在 `~/.claude/settings.json` 中将 [`sandbox.network.strictAllowlist`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-strictallowlist) 设置为 `true`。

### 拒绝访问您的凭据

Claude Code v2.1.341 及更高版本[默认隐藏常见的凭据位置](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)。沙箱中的命令可以读取您的其他凭据文件，并查看您导出为环境变量的密钥。要限制这种访问，请在 `~/.claude/settings.json` 的 [`sandbox.credentials`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials) 设置中拒绝每个文件、文件夹和变量。

以下 `sandbox.credentials` 设置拒绝两个凭据位置和一个变量。

```json theme={null}
{
  "sandbox": {
    "credentials": {
      "files": [
        {"path": "~/.npmrc", "mode": "deny"},
        {"path": "~/.kube", "mode": "deny"}
      ],
      "envVars": [{"name": "GITHUB_TOKEN", "mode": "deny"}]
    }
  }
}
```

要同时阻止 Claude 的 Read 工具，请添加一条 [`Read` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)。

## 控制在沙箱外运行的内容

某些命令可以在沙箱之外运行，不受任何沙箱限制，例如您排除的命令。

### 在沙箱外运行程序

要运行在沙箱内失败的程序，请在 `~/.claude/settings.json` 的 `sandbox.excludedCommands` 中为其命令添加一个模式。请先尝试[允许该程序所需的文件夹](#allow-writes-to-another-folder)和[主机](#network-isolation)，因为这样可以让命令保持在沙箱中运行。

> [!WARNING]
>
> 被排除的命令在运行时不受任何沙箱限制，并会经过您的权限规则和权限模式，因此它可能会跳过提示。Claude 可以先编辑脚本或 Docker Compose 文件，然后在沙箱外运行它。请在程序允许的范围内让每个模式尽可能窄。

以下 `excludedCommands` 模式会让 `docker compose` 命令在沙箱外运行。在模式末尾加上 ` *`，即可匹配带或不带参数的命令。

```json theme={null}
{
  "sandbox": {
    "excludedCommands": ["docker compose *"]
  }
}
```

匹配命令的某些形式[可能仍在沙箱中运行](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-excludedcommands)，例如用 `&&` 串接在另一条命令之后的命令。在 Linux 和 WSL2 上，当 [`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`](https://code.claude.com/docs/zh-CN/env-vars#variables) 变量设置为 `1` 时，Claude Code 会忽略该列表。

### 关闭在沙箱外的重试

默认情况下，Claude 可以请求在沙箱外重试命令，例如在命令失败之后。在 Manual 权限模式下，您会看到一个提示。在终端中，其标题包含 **unsandboxed** 一词。匹配的[允许规则](https://code.claude.com/docs/zh-CN/permissions.md)、自动模式的分类器或 `bypassPermissions` 模式可以在不提示的情况下批准该请求。

要让这些重试保持在沙箱内，请通过 `/sandbox` 的 **Overrides** 选项卡上的 **Strict sandbox mode** 选项启用严格沙箱模式。您[排除](#run-commands-outside-the-sandbox-with-excludedcommands)的命令以及您[在 `!` 之后](https://code.claude.com/docs/zh-CN/interactive-mode#shell-mode-with-prefix)输入的命令仍可在沙箱外运行。要在设置文件中设置严格沙箱模式，请在 `~/.claude/settings.json` 中将 [`sandbox.allowUnsandboxedCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-allowunsandboxedcommands) 设置为 `false`。

### 要求沙箱正常可用

默认情况下，当沙箱隔离不可用时（例如未安装 bubblewrap），Claude 的命令会在沙箱外运行。输入 `/status` 可以看到一行 **Sandbox not running** 及其原因。该行需要 Claude Code v2.1.327 或更高版本。

要让 Claude Code 在这种情况下拒绝启动，请在 `~/.claude/settings.json` 中将 [`sandbox.failIfUnavailable`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-failifunavailable) 设置为 `true`。

## 相关资源

以下页面介绍设置、修复方法和团队配置。

* [Bash 沙箱隔离参考](https://code.claude.com/docs/zh-CN/sandbox-reference.md)：默认的文件和网络访问、每种权限模式的作用，以及沙箱设置的存放位置
* [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md)：针对特定错误消息的修复方法
* [为您的组织强制要求 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md)：面向团队的托管设置
