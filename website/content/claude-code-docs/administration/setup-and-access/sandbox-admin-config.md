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

# 为您的组织强制启用 Bash 沙箱隔离

> 通过托管设置强制启用 Bash 沙箱隔离，限制开发者可以更改的设置，并测试您的策略。

您可以通过[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)在组织的计算机上强制启用 [Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)。Bash 沙箱隔离让操作系统限制 Claude 的 shell 命令可以写入的位置，以及它们可以访问的网站和服务器。如需在单台计算机上设置，请参阅[设置 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-setup.md)。

在[示例策略](#enforce-sandboxing-with-managed-settings)下，Claude Code 会在原生 Windows 上启动时退出；在 Linux 或 WSL2 上，如果缺少 `bubblewrap` 或 `socat` 软件包，也会在启动时退出。请在部署策略之前[准备好您的计算机](#prepare-computers-for-sandboxing)。

## 为沙箱隔离准备计算机

Bash 沙箱隔离在 macOS 上无需安装任何内容即可运行。Linux 和 WSL2 计算机需要两个软件包，Windows 计算机则需要选择一种推行方式。

### 准备 Linux 和 WSL2 计算机

在 Linux 和 WSL2 上，[安装 Bash 沙箱隔离所需的 `bubblewrap` 和 `socat` 软件包](https://code.claude.com/docs/zh-CN/sandbox-setup#set-up-linux-and-wsl2)。如果您的策略将 `sandbox.enabled` 和 [`sandbox.failIfUnavailable`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-failifunavailable) 键设置为 `true`，Claude Code 会在缺少任一软件包的计算机上[启动时退出](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#sandbox-required-but-unavailable)。在 Ubuntu 上，请检查是否需要[为 bubblewrap 配置 AppArmor 配置文件](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#apparmor-restriction-stops-bubblewrap)。

如果您在 Windows 上部署策略，请将 [`wslInheritsWindowsSettings`](https://code.claude.com/docs/zh-CN/settings-reference#wslinheritswindowssettings) 键设置为 `true`，以便 WSL2 中的 Claude Code 读取该策略。请在 HKLM 注册表或 Windows 托管设置文件中设置此键。

### 为 Windows 计算机选择推行方式

在 Windows 上，Bash 沙箱隔离仅在 WSL2 中运行。如果您的策略将 `sandbox.enabled` 和 `sandbox.failIfUnavailable` 键设置为 `true`，Claude Code 会在原生 Windows 上启动时退出。在部署策略之前，请通过以下方式之一处理 Windows 计算机：

* **将开发者迁移到 WSL2**：让他们[在 WSL2 中安装 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#install-in-wsl)，然后[准备其 WSL2 环境](#prepare-linux-and-windows-machines)。如果您使用[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)，请选择此方式，因为这些设置也会下发到原生 Windows 计算机。
* **跳过 Windows 计算机**：通过 MDM 或 `managed-settings.json` 文件将策略仅下发到 macOS 和 Linux 计算机

如果您将 `failIfUnavailable` 键改为 `false` 或将其删除，Claude Code 会在原生 Windows 上启动，但无法对命令进行沙箱隔离：

* **Bash 工具**：命令以非沙箱方式运行
* **PowerShell 工具**：如果您还将 [`sandbox.allowUnsandboxedCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-allowunsandboxedcommands) 键设置为 `false`，命令将不会运行，部分[排除的命令](https://code.claude.com/docs/zh-CN/sandbox-setup.md#run-commands-outside-the-sandbox-with-excludedcommands)除外。在大多数未安装 [Git for Windows](https://code.claude.com/docs/zh-CN/setup.md#install-on-native-windows) 的计算机上，PowerShell 是 Claude 唯一的 shell。

## 部署 Bash 沙箱隔离策略

要强制启用 Bash 沙箱隔离，请[以托管设置的形式下发策略](https://code.claude.com/docs/zh-CN/managed-settings.md#delivery-mechanisms)。先从[每个平台一台测试计算机](#test-your-policy-on-one-machine-per-platform)开始。

> [!WARNING]
>
> 在您的策略下，部分工具和命令会[以非沙箱方式运行](#plan-for-what-runs-outside-the-sandbox)，并且开发者可以通过 [`excludedCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-excludedcommands) 键排除更多命令。Bash 沙箱隔离[不是安全边界](https://code.claude.com/docs/zh-CN/sandboxing.md)。

此示例策略强制启用 Bash 沙箱隔离，设置托管的允许主机列表，并拒绝两个凭据路径和一个环境变量。请将其中的主机和凭据条目替换为您自己的内容。

```json managed-settings.json theme={null}
{
  "sandbox": {
    "enabled": true,
    "failIfUnavailable": true,
    "allowUnsandboxedCommands": false,
    "autoAllowBashIfSandboxed": false,
    "enableWeakerNestedSandbox": false,
    "enableWeakerNetworkIsolation": false,
    "allowAppleEvents": false,
    "allowNestedUserNamespaces": false,
    "allowNewRepositories": false,
    "filesystem": { "disabled": false },
    "network": {
      "allowManagedDomainsOnly": true,
      "allowedDomains": ["git.example.com", "packages.example.com"],
      "allowAllUnixSockets": false,
      "allowLocalBinding": false
    },
    "credentials": {
      "files": [
        { "path": "~/.aws/credentials", "mode": "deny" },
        { "path": "~/.ssh", "mode": "deny" }
      ],
      "envVars": [{ "name": "GITHUB_TOKEN", "mode": "deny" }]
    }
  }
}
```

下表说明部署后示例策略中每个键的作用：

| 键 | 结果 |
| - | - |
| [`enabled`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-enabled) | Claude Code 启用 Bash 沙箱隔离，并以托管值覆盖开发者设置的任何值 |
| `failIfUnavailable` | 当沙箱隔离未通过启动检查（例如缺少软件包）时，Claude Code 会退出；如果沙箱隔离在会话后期失败，Claude Code 会[拒绝沙箱命令](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#commands-refused-with-sandbox-is-required)。在后期失败之后，排除的命令以及开发者[在 `!` 之后](https://code.claude.com/docs/zh-CN/interactive-mode#shell-mode-with-prefix)输入的命令仍可运行。 |
| [`allowUnsandboxedCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-allowunsandboxedcommands) | Claude Code 忽略 Claude [以非沙箱方式运行命令](https://code.claude.com/docs/zh-CN/sandbox-setup.md#the-unsandboxed-retry-escape-hatch)的请求 |
| [`autoAllowBashIfSandboxed`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-autoallowbashifsandboxed) | 沙箱命令遵循权限规则和权限模式。将此键设置为 `true` 可启用[自动允许](https://code.claude.com/docs/zh-CN/sandbox-setup.md#auto-allow-mode)，它会在不显示提示的情况下批准大多数沙箱 Bash 命令。 |
| [`network.allowManagedDomainsOnly`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowmanageddomainsonly)、[`network.allowedDomains`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-alloweddomains) | [沙箱网络代理](https://code.claude.com/docs/zh-CN/sandbox-reference.md#sandbox-network-proxy)拒绝您未在托管设置中允许的主机，包括[在自动模式下 Claude 为命令指定的主机](https://code.claude.com/docs/zh-CN/sandbox-reference.md#per-command-allowed-domains-in-auto-mode) |
| [`credentials`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials) | 沙箱阻止读取所列路径，Claude Code 会从启动沙箱命令时使用的环境中移除所列变量。如果您拒绝 `~/.ssh`，沙箱命令中的 [git over SSH 可能会失败](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#git-over-ssh-fails)。 |
| 其他设置为 `false` 的键 | [放宽沙箱隔离的设置](#keep-developers-from-widening-the-policy)保持关闭 |

如果您从示例中移除 `failIfUnavailable` 键，当沙箱隔离未通过启动检查时，Claude Code 会以非沙箱方式运行 Bash 命令。

请将 `allowedDomains` 列表限制为开发者需要的主机，因为沙箱命令可以向任何允许的主机发送数据。沙箱网络代理按主机名过滤，这可能为[域前置](https://code.claude.com/docs/zh-CN/agent-sdk/secure-deployment.md#sandbox-runtime)留下空间。

### 在桌面应用中保持 iOS Simulator 工具开启

在 Claude Desktop v5.1231.0 或更高版本上，示例策略还会关闭 Claude 用于 iOS Simulator 窗格的工具。如果您的开发者需要这些工具，请设置 [`allowMobileSimulatorToolsOutsideSandbox`](https://code.claude.com/docs/zh-CN/desktop-ios-simulator#keep-simulator-tools-on-with-a-required-sandbox)。Claude 使用这些工具启动的构建和应用会在沙箱之外运行。

### 通过企业代理发送沙箱流量

如果您的网络使用企业代理，请将 `HTTPS_PROXY` 或 `HTTP_PROXY` [环境变量](https://code.claude.com/docs/zh-CN/network-config.md#proxy-configuration)设置为 `http://` 或 `https://` URL。随后，[沙箱网络代理](https://code.claude.com/docs/zh-CN/sandbox-reference.md#sandbox-network-proxy)会根据您允许和拒绝的域检查每个主机，并通过您的企业代理转发允许的流量。

### 在每个平台的一台计算机上测试沙箱隔离策略

请使用您团队所用的程序测试策略，包括会写入 macOS 钥匙串的程序。

**1. 确认策略已加载**

在 Claude Code 输入框中运行 `/status`。`Setting sources` 行会列出 [`Enterprise managed settings`](https://code.claude.com/docs/zh-CN/managed-settings#read-the-source-in-/status)。

**2. 确认在项目外写入会失败**

在终端中，打开主文件夹以外的某个项目文件夹，然后运行 `claude --permission-mode manual`。让 Claude 运行 `touch ~/sandbox-probe`，并批准该命令。该命令会[失败](https://code.claude.com/docs/zh-CN/sandbox-setup.md#confirm-commands-run-inside-the-sandbox)，在 Linux 和 WSL2 上显示 `Read-only file system`，在 macOS 上显示 `Operation not permitted`。

当您团队使用的某个程序在策略下失败时，请在[排查 Bash 沙箱隔离问题](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md)中查找与其错误对应的设置，然后将该设置添加到您的托管设置中。

## 限制开发者和仓库可以更改的内容

开发者可以通过其用户设置放宽 Bash 沙箱隔离，仓库也可以通过其 `.claude` 设置文件放宽。以下各节说明您可以锁定哪些设置。

### 限制开发者可以更改的沙箱设置

开发者可以在 `~/.claude/settings.json` 中或使用 `--settings` 标志放宽 Bash 沙箱隔离。

下表列出了您可以锁定以防止开发者更改的设置，各键以其在 `sandbox` 对象中的路径命名：

| 设置 | 如何在托管设置中锁定 |
| - | - |
| `network.allowedDomains`、`WebFetch(domain:...)` 允许规则、[`network.httpProxyPort`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-httpproxyport)、[`network.socksProxyPort`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-socksproxyport) | 将 `network.allowManagedDomainsOnly` 设置为 `true`。否则，开发者通过自己的代理端口发送的流量会绕过您托管的允许和拒绝域。 |
| [`filesystem.allowRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread) | 将 [`filesystem.allowManagedReadPathsOnly`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowmanagedreadpathsonly) 设置为 `true` |
| [`credentials.preset`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials-preset) | 将此键设置为 `"standard"`。需要 Claude Code v2.1.341 或更高版本。开发者仍然可以打开[默认隐藏](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)的位置，例如通过 `filesystem.allowRead` 条目。[部分 Claude Desktop 会话](https://code.claude.com/docs/zh-CN/sandbox-reference.md#hidden-credentials-in-claude-desktop)会忽略此键，因此请为需要在其中隐藏的位置添加托管 `deny` 条目。 |
| [`filesystem.disabled`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-disabled)、[`enableWeakerNestedSandbox`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-enableweakernestedsandbox)、[`enableWeakerNetworkIsolation`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-enableweakernetworkisolation)、[`allowAppleEvents`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-allowappleevents)、[`allowNestedUserNamespaces`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-allownestedusernamespaces)、[`allowNewRepositories`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-allownewrepositories)、[`network.allowAllUnixSockets`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowallunixsockets)、[`network.allowLocalBinding`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowlocalbinding) | 将每个键设置为 `false` |

除您的托管条目外，开发者还可以向以下键添加条目：

* `excludedCommands`
* [`filesystem.allowWrite`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowwrite)
* [`filesystem.ask`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-ask)
* [`network.allowUnixSockets`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowunixsockets)
* [`network.allowMachLookup`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowmachlookup)
* [`ignoreViolations`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-ignoreviolations)

开发者还可以通过 [`Edit` 允许规则](https://code.claude.com/docs/zh-CN/sandbox-reference#permission-rules)、`permissions.additionalDirectories` 设置和 `--add-dir` 标志，添加沙箱命令可以写入的路径。

### 限制仓库放宽 Bash 沙箱隔离的方式

仓库的 `.claude/settings.json` 和 `.claude/settings.local.json` 文件可能包含放宽 Bash 沙箱隔离的条目。您可以让 Claude Code 忽略其中部分条目。需要 Claude Code v2.1.285 或更高版本。

在托管设置中，将 `sandbox.enabled` 键设置为 `true`，并进行以下任一更改：

* 将 `sandbox.network.allowManagedDomainsOnly` 键设置为 `true`
* 将 `sandbox.allowUnsandboxedCommands` 键设置为 `false`。您也可以使用 `--settings` 标志将 `allowUnsandboxedCommands` 设置为 `false`，除非托管设置将其设置为 `true`。

[示例策略](#enforce-sandboxing-with-managed-settings)同时进行了这两项更改。

进行任一更改后，Claude Code 会针对沙箱命令忽略以下仓库条目：

| 仓库设置 | Claude Code 忽略的条目 |
| - | - |
| `excludedCommands`、`ignoreViolations`、`allowedDomains`、`allowUnixSockets`、`allowMachLookup` | 列表条目 |
| `httpProxyPort`、`socksProxyPort` | 端口值 |
| `allowWrite`、`Edit` 允许规则、`additionalDirectories` | 写入路径 |
| `WebFetch` 允许规则 | 主机 |
| `enableWeakerNestedSandbox`、`enableWeakerNetworkIsolation`、`allowAllUnixSockets`、`allowLocalBinding` | `true` 值 |
| `enabled`、`failIfUnavailable` | `false` 值（当该键在用户设置中为 `true` 时） |
| `allowRead` | 网络路径、包含末尾 `/**` 以外通配符的路径，以及位于托管设置、`--settings` 或用户设置中被拒绝路径本身或其下的路径 |

如果某个仓库需要其中某个条目，请将该条目移至托管设置。当 Claude Code 忽略仓库条目时，开发者可能不会看到任何通知。

Claude Code 仍会应用仓库的拒绝条目及其 `autoAllowBashIfSandboxed` 值。要控制自动允许，请在您的策略中设置 `autoAllowBashIfSandboxed` 键。

## 规划以非沙箱方式运行的工具和命令

部分工具和程序会在沙箱隔离策略的文件、主机和凭据限制之外运行。以下列表列出了每一类对应的单独控制方式：

* **Claude 的文件和 Web 工具**：添加[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#tool-specific-permission-rules)，例如 [`Read` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)
* **命令 hook**：请参阅 [`allowManagedHooksOnly`](https://code.claude.com/docs/zh-CN/settings-reference#allowmanagedhooksonly) 键
* **本地 MCP 服务器**：请参阅[托管 MCP](https://code.claude.com/docs/zh-CN/managed-mcp.md)
* **其他进程**：请参阅[以非沙箱方式运行的工具和命令](https://code.claude.com/docs/zh-CN/sandbox-reference.md#what-runs-outside-the-sandbox)

部分 shell 命令和会话也可能在策略限制之外运行：

* **排除的命令**：与您或[开发者](#keep-developers-from-widening-the-policy)设置的 `excludedCommands` 条目匹配的命令可以以非沙箱方式运行，并可访问与开发者相同的文件、凭据和主机
* **手动输入的命令**：在大多数会话中，开发者[在 `!` 之后](https://code.claude.com/docs/zh-CN/interactive-mode#shell-mode-with-prefix)输入的命令以非沙箱方式运行
* **Anthropic 托管的会话**：在 Anthropic 托管环境中的会话[可能会在缺少沙箱隔离依赖的情况下启动](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-failifunavailable)，随后在不应用您的 `sandbox` 规则的情况下运行

## 后续步骤

以下页面介绍如何修复沙箱隔离错误、沙箱命令可以访问哪些内容，以及每项沙箱设置的作用：

* [修复 Bash 沙箱隔离错误](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md)
* [查阅沙箱命令可以访问的内容](https://code.claude.com/docs/zh-CN/sandbox-reference.md)
* [查阅沙箱设置](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-settings)
