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

# Bash 沙箱隔离故障排除

> 修复在 Claude Code 中失败的沙箱化命令，包括被阻止的主机、git 错误以及 Bash 沙箱隔离启动错误。

开启 [Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)后，Claude 的 shell 命令会在沙箱中运行，这会限制它们可以写入的位置，以及可以访问的网站或服务器（称为主机）。

> [!WARNING]
>
> 与 [`sandbox.excludedCommands` 设置](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands)中的模式匹配的命令可以在沙箱外运行，拥有与您相同的文件和主机访问权限，因此请尽量缩小模式的范围。

## 查找您的错误

要查看失败命令的错误，请按 `Ctrl+O` 打开[会话记录查看器](https://code.claude.com/docs/zh-CN/interactive-mode.md#transcript-viewer)。

下表将每种错误或症状链接到对应的解决方法：

| 您看到的内容 | 解决方法 |
| :- | :- |
| `CONNECT tunnel failed, response 403`、`Connection blocked by network allowlist`，或来自沙箱网络代理的原因，例如 `host is on the deny list` | [允许该主机](#connection-blocked-by-network-allowlist) |
| 沙箱化的 Git 命令通过 SSH 失败，或出现 `Permission denied (publickey)` | [检查 SSH 访问](#git-over-ssh-fails) |
| `ssh`、`dig` 或数据库客户端报告 `Network is unreachable`、`Could not resolve host` 或 `Operation not permitted` | [在沙箱外运行该程序](#tools-that-ignore-the-proxy) |
| 沙箱化命令无法访问 localhost 上的服务器 | [修复 localhost 访问](#a-command-fails-to-reach-a-server-on-localhost) |
| `resolved to a loopback address` | [添加 IP 地址](#hostnames-that-resolve-to-local-addresses) |
| 在 macOS 上，`gh`、`gcloud` 或 `terraform` 的 TLS 验证失败 | [在沙箱外运行该程序](#go-based-clis-fail-tls-verification-on-macos) |
| `aws`、`gcloud`、`az` 或 `vault` 报告缺少凭据，或出现 `No private key found` | [开放命令所需的凭据](#a-command-says-you-arent-logged-in) |
| `gpg: signing failed: No secret key` | [在沙箱外提交](#gpg-no-secret-key) |
| `jest` 挂起或失败 | `watchman` 与沙箱不兼容。请改为运行 `jest --no-watchman`。 |
| `docker` 命令失败 | [在沙箱外运行 `docker`](#docker-commands-fail) |
| `No usable sandbox!`、`cannot clone: Operation not permitted` 或 `unshare: unshare failed: Operation not permitted` | [修复用户命名空间错误](#chromium-or-rootless-podman-fails-inside-the-sandbox-on-linux) |
| 写入文件时出现 `Read-only file system`、`Device or resource busy` 或 `Operation not permitted` | [修复写入路径](#read-only-file-system) |
| `Sandboxed commands can't write through your symlinked home folder` | [添加真实路径](#symlinked-home-directory) |
| `unable to unlink old` | [在 Claude Code 之外完成操作](#a-git-command-fails-with-unable-to-unlink-old) |
| `could not lock config file .git/config` | [在 Claude Code 之外运行该命令](#could-not-lock-config-file) |
| `Unable to create '…/index.lock'` | [在仓库根目录重新启动](#git-index-lock) |
| 项目中出现空的只读文件 | [删除残留文件](#empty-read-only-files) |
| 沙箱化命令结束后，`HEAD`、`objects` 或 `refs` 被重命名或删除 | [重新创建或重命名该条目](#a-folder-named-objects-or-refs-disappears-after-a-command) |
| `/sandbox` 只显示 **Dependencies** 选项卡，或 `/status` 列出 `Sandbox not running` | [修复原因，然后重新启动](#commands-run-unsandboxed) |
| `Ubuntu's AppArmor restriction on user namespaces stops bubblewrap here`、`setting up uid map: Permission denied` 或 `loopback: Failed RTM_NEWADDR: Operation not permitted` | [修复 AppArmor 限制](#apparmor-restriction-stops-bubblewrap) |
| `Can't mount proc on /newroot/proc` | [参阅嵌套沙箱设置](#bubblewrap-fails-to-start-inside-a-container) |
| `sandbox required but unavailable` | [修复原因，或使用 WSL2](#sandbox-required-but-unavailable) |
| `Sandbox is required` | [修复原因，然后重新启动](#commands-refused-with-sandbox-is-required) |
| `Sandboxing is disabled for the rest of this session` | [重新启动 Claude Code](#sandbox-is-enabled-but-failed-to-initialize) |
| `Sandbox settings can't be changed here` 或 `Sandbox settings are overridden by a higher-priority configuration` | [查找设置这些键的位置](#sandbox-settings-overridden) |
| `Sandboxing needs WSL2` 或 `Sandboxing requires WSL2` | [迁移到 WSL2](#sandboxing-needs-wsl2) |
| `Sandbox settings not changed` | [修复 JSON 或文件夹](#sandbox-settings-not-changed) |

> [!NOTE]
>
> 如果您的组织[要求使用 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md#repository-settings-under-an-admin-required-sandbox)，请将本页中的修复保存到 `~/.claude/settings.json` 中。当要求使用 Bash 沙箱隔离时，Claude Code 可能会忽略保存在项目 `.claude` 设置文件中的更改。
>
> 任何被[托管设置锁定](https://code.claude.com/docs/zh-CN/sandbox-admin-config.md#keep-developers-from-widening-the-policy)的设置，都需要由编辑托管设置的管理员来更改。

## 沙箱化命令中的网络错误

当沙箱化命令无法连接到某个主机时，请检查您是否[允许了该主机](https://code.claude.com/docs/zh-CN/sandbox-setup.md#network-isolation)，以及该命令运行的程序是否使用了[沙箱网络代理](https://code.claude.com/docs/zh-CN/sandbox-reference.md#sandbox-network-proxy)。

### `response 403` 或 `Connection blocked by network allowlist`

沙箱化命令的请求失败，并显示 `CONNECT tunnel failed, response 403`。

**解决方法：**

1. 将该主机[添加](https://code.claude.com/docs/zh-CN/sandbox-setup.md#network-isolation)到 [`sandbox.network.allowedDomains` 列表](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-alloweddomains)中。
2. 如果请求仍然失败，请询问 Claude [沙箱网络代理](https://code.claude.com/docs/zh-CN/sandbox-reference.md#sandbox-network-proxy)拒绝该主机的原因。

下表列出了针对代理可能给出的各种原因的解决方法：

| 原因 | 解决方法 |
| :- | :- |
| `host is on the deny list` | 从 [`sandbox.network.deniedDomains` 列表](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-denieddomains)中移除该主机，或移除该主机的 `WebFetch(domain:...)` 拒绝规则 |
| `not in this command's allowed_domains` | 在 auto 权限模式下，请 Claude [重新运行该命令，并将该主机加入命令的 `allowed_domains` 参数](https://code.claude.com/docs/zh-CN/sandbox-reference#per-command-allowed-domains-in-auto-mode) |
| `only managed settings can add it` | 需要由管理员将该主机添加到托管设置中 |
| `For AWS STS and IAM the sandbox signs only GetCallerIdentity, because other calls can return credentials it cannot mask` | 若要允许[其他 STS 和 IAM 调用](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-credentials-awspairs)，请将消息中指明的 STS 或 IAM 主机添加到该访问密钥 ID 的 [`sandbox.credentials.envVars` 条目](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials-envvars)的 `injectHosts` 列表中。该列表会替换默认值（即所有已允许的主机），因此请同时包含该访问密钥所需的其他主机，例如 `*.amazonaws.com`。如果托管设置对该访问密钥 ID 进行了屏蔽，则需要由管理员添加该主机 |

### 沙箱化的 Git 命令通过 SSH 失败

**解决方法：**进行以下检查：

* **Git 主机**：将该主机添加到 [`sandbox.network.allowedDomains` 列表](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-alloweddomains)中，且不带端口。像 `github.com:443` 这样的条目会排除端口 22。如果您的 Bitbucket Cloud 远程仓库使用 `ssh.bitbucket.org`，也请添加该主机，因为 `bitbucket.org` 条目并不涵盖它。
* **企业代理**：确认您的企业代理允许端口 22。
* **SSH 密钥**：Claude Code v2.1.341 及更高版本默认隐藏 `~/.ssh` 文件夹的大部分内容，因此请在 `~/.claude/settings.json` 中将您的密钥文件以及任何 `~/.ssh/config` 文件添加到 [`sandbox.filesystem.allowRead` 列表](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread)中。之后，任何沙箱化命令都可以读取该密钥。然后检查您的 [`sandbox.credentials`](https://code.claude.com/docs/zh-CN/sandbox-setup#protect-credentials) 和 [`sandbox.filesystem.denyRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-denyread) 条目，确认您的 SSH 密钥文件可读。
* **SSH agent**：使用密钥文件，因为 SSH agent 的套接字默认被阻止。

如果完成这些检查后 Git 仍然失败，请移除这些 `allowRead` 条目，并使用以下任一解决方法：

* **HTTPS 远程仓库**：在 Claude Code 之外的终端中切换为 HTTPS 远程仓库。
* **在沙箱外运行的 Git 命令**：将 `git fetch *`、`git pull *` 和 `git push *` 添加到 [`sandbox.excludedCommands` 列表](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands)中。被排除的 Git 命令可以访问任何主机。请让 Claude 在这些命令中省略 `cd` 和 `git -C`，因为两者中的任何一个都可能使这些命令仍在沙箱中运行。

### 数据库客户端、`ssh` 或 `dig` 无法访问已允许的主机

诸如普通 `ssh`、`dig` 以及大多数数据库驱动程序之类的程序会忽略[沙箱网络代理](https://code.claude.com/docs/zh-CN/sandbox-reference.md#sandbox-network-proxy)。这些程序到已允许主机的连接会失败，并显示 `Network is unreachable`、`Could not resolve host` 或 `Operation not permitted` 等错误。

**解决方法：**将与该命令匹配的模式添加到 [`sandbox.excludedCommands` 列表](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands)中。

### 沙箱化命令无法访问 localhost 上的服务器

**解决方法：**macOS 有一种解决方法，Linux 和 WSL2 有另一种：

* **macOS**：将 [`sandbox.network.allowLocalBinding` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowlocalbinding)设为 `true`。此设置会向沙箱化命令开放所有 localhost 端口。
* **Linux 和 WSL2**：将该命令的模式添加到 [`sandbox.excludedCommands` 列表](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands)中。每个沙箱化命令都拥有一个独立于您计算机的 localhost。

### `resolved to a loopback address`

[沙箱网络代理](https://code.claude.com/docs/zh-CN/sandbox-reference.md#sandbox-network-proxy)拒绝了一个指向您自己计算机的已允许主机名。

**解决方法：**在 [`sandbox.network.allowedDomains` 列表](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-alloweddomains)中，在该主机名旁边添加其 IP 地址和端口，例如 `["myapp.test:3000", "127.0.0.1:3000"]`。

## 在沙箱化命令中失败的程序

某些程序（例如 `gh`、`docker` 和 Chromium）需要 Bash 沙箱隔离默认阻止的访问权限。

### 在 macOS 上，`gh`、`gcloud` 或 `terraform` 的 TLS 验证失败

在 macOS 上，`gh`、`gcloud` 和 `terraform` 等程序可能会 TLS 验证失败。默认情况下，Bash 沙箱隔离会阻止访问用于验证 TLS 证书的 macOS 服务。

**解决方法：**将 `gh *` 之类的模式添加到 [`sandbox.excludedCommands` 列表](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands)中，使该程序在沙箱外运行。如果您使用自定义 TLS 代理和证书颁发机构，请参阅 [`sandbox.enableWeakerNetworkIsolation` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-enableweakernetworkisolation)。该设置可能会让数据通过该服务外泄。

### 命令提示您未登录

即使您已登录，`aws`、`gcloud`、`az` 和 `vault` 等命令在沙箱内也可能报告缺少凭据。沙箱[默认隐藏它们保存的凭据](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)，因此重新登录并无帮助。在 macOS 上，`gcloud` 可能出于同样的原因失败并显示 `gcloud failed to load`。

**解决方法：**对于 `aws` 和 `vault` 等命令，请在您的用户设置中将[该工具的位置](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)添加到 [`filesystem.allowRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread) 中，这会让任何沙箱化命令都能读取它。如果您的组织[将 `allowRead` 限制为仅托管设置可用](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowmanagedreadpathsonly)，请联系您的管理员。

以下情况需要额外的步骤或不同的步骤：

* **`gcloud` 和 `az`**：将您需要的命令（例如 `gcloud projects list` 或 `az account show`）添加到 [`excludedCommands`](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands) 中，这会以您的完整访问权限运行它们。不要允许写入 `~/.config/gcloud` 或 `~/.azure`，因为沙箱化命令可能会在那里留下代码，而该工具稍后会在沙箱外运行这些代码。
* **承担角色或使用 SSO 的 AWS 配置文件**：还需创建 `~/.aws/cli/cache` 并将其添加到 [`filesystem.allowWrite`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowwrite) 中。对于 SSO，还需添加 `~/.aws/sso/cache`。之后，任何沙箱化命令都可以替换缓存的凭据，或在那里留下符号链接，导致 `aws` 稍后在沙箱外写入文件。
* **使用 SSH 密钥文件签名的提交**：这类提交会失败并显示消息 `No private key found`。请将私钥文件添加到 `filesystem.allowRead` 中。

您也可以将命令添加到 [`excludedCommands`](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands) 中，使其在沙箱外运行。带有 `--profile` 或 `AWS_PROFILE=` 前缀的 `aws` 命令在 `aws *` 模式下仍会在沙箱中运行，因此请对其使用 `allowRead` 和 `allowWrite`。

> [!WARNING]
>
> 在 Linux 和 WSL2 上，沙箱化命令写入[隐藏文件夹](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)中的文件可能会被丢弃，且不会报错。请在沙箱外运行登录命令。如果某个 Git 仓库跟踪该文件夹中的文件，沙箱化的 `git` 会将它们显示为已删除，而 `git commit -a` 会提交这一删除操作。

### GPG 签名的提交失败并显示 `No secret key`

由于 `~/.gnupg` [默认被隐藏](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)，GPG 签名的提交可能会失败并显示 `gpg: signing failed: No secret key`。

**解决方法：**在沙箱外进行提交：在您自己的终端中运行 `git commit`，或者如果 Claude 提供了[在沙箱外重试](https://code.claude.com/docs/zh-CN/sandbox-setup.md#the-unsandboxed-retry-escape-hatch)的选项，请批准该重试。

### `docker` 命令失败

**解决方法：**将仅匹配您所需 `docker` 命令的模式（例如 `docker compose *`）添加到 [`sandbox.excludedCommands` 列表](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands)中，使它们在沙箱外运行。请让 Claude 在这些命令中省略 `cd`，因为 `cd` [可能使该命令仍在沙箱中运行](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-excludedcommands)。

### Chromium 或 rootless Podman 在 Linux 上失败

在 Linux 和 WSL2 上，创建用户命名空间的程序（例如 Chromium 和 rootless Podman）可能会在沙箱化命令中失败。

**解决方法：**以下每种错误都有不同的解决方法：

| 错误 | 解决方法 |
| :- | :- |
| Chromium：`No usable sandbox!` | 传入 `--no-sandbox` 标志，这会关闭 Chromium 针对网页内容的沙箱 |
| Podman：`cannot clone: Operation not permitted` | 将仅匹配您所需 Podman 命令的模式（例如 `podman build *`）添加到 [`sandbox.excludedCommands` 列表](https://code.claude.com/docs/zh-CN/sandbox-setup#run-commands-outside-the-sandbox-with-excludedcommands)中 |
| `unshare: unshare failed: Operation not permitted` | 参阅 [`sandbox.allowNestedUserNamespaces` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-allownestedusernamespaces)。该设置可能会让代码逃逸出沙箱 |

## 沙箱化命令中的 Git 和文件错误

开启 Bash 沙箱隔离后，当沙箱化命令写入[可写文件夹](https://code.claude.com/docs/zh-CN/sandbox-reference.md#filesystem-isolation)之外的位置，或写入 `.git/config` 等[受保护路径](https://code.claude.com/docs/zh-CN/sandbox-reference.md#protected-paths)时，可能会失败。

### 写入文件时出现 `Read-only file system`、`Device or resource busy` 或 `Operation not permitted`

**解决方法：**找到该命令尝试写入的路径。以下解决方法分别涵盖隐藏的凭据文件夹、可写文件夹之外的其他文件夹以及受保护路径：

* **[隐藏的凭据文件夹](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)，例如 `~/.aws`**：在 Claude Code 之外运行该命令。
* **可写文件夹之外的其他文件夹**：将该文件夹添加到 [`sandbox.filesystem.allowWrite` 列表](https://code.claude.com/docs/zh-CN/sandbox-setup#allow-writes-to-another-folder)中。在 Linux 和 WSL2 上，请确保该文件夹存在。
* **[受保护路径](https://code.claude.com/docs/zh-CN/sandbox-reference.md#protected-paths)**：在 Claude Code 之外编辑该文件。

### 主目录位于符号链接之后时，写入已允许路径失败

如果您主目录的路径经过符号链接，沙箱化命令将无法写入您通过 [`allowWrite`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowwrite)、[`permissions.additionalDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-additionaldirectories) 或 [`Edit` 规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)允许的 `~/` 路径。在 Claude Code v2.1.341 或更高版本中，CLI 会发出警告 `Sandboxed commands can't write through your symlinked home folder`。要列出受影响的路径，请在 CLI 会话中运行 `/status`。

要允许这些写入，请保留您的 `~/` 允许和拒绝条目，并添加它们的真实路径。如果由管理员管理您的沙箱设置，请让他们按照以下步骤操作。请先更新拒绝条目，再更新允许的路径：

1. 在您的 shell 中运行 `cd ~ && /bin/pwd -P`，找到您主目录的真实路径，例如 `/data/you`。
2. 对于每个与已允许路径相同、包含已允许路径或位于已允许路径内的拒绝条目，在其旁边添加该条目的真实路径。否则，沙箱可能不会强制执行该条目。请检查每个[设置文件](https://code.claude.com/docs/zh-CN/settings.md)中的 [`denyRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-denyread)、[`denyWrite`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-denywrite)、[`credentials.files`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials-files) 以及 `Read` 和 `Edit` 拒绝规则。在权限规则中，真实路径需以 `//` 开头，例如 `Read(//data/you/work/secrets/**)`。
3. 添加每个已允许 `~/` 路径的真实路径。例如，在 `allowWrite` 中的 `~/work` 旁边添加 `/data/you/work`，或在 `Edit(~/work/**)` 旁边添加 `Edit(//data/you/work/**)`。对这些路径内的 [`allowRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread) 条目执行相同操作。

### `unable to unlink old`

在合并或检出过程中，Bash 沙箱隔离阻止了 Git 替换某个文件，例如位于[受保护路径](https://code.claude.com/docs/zh-CN/sandbox-reference.md#protected-paths)的文件。Git 可能会打印 `unable to unlink old`，切换分支，并保持被阻止的文件不变。

**解决方法：**在 Claude Code 之外打开一个终端，并按照以下步骤操作：

1. 检查 `git status`，查看是否有部分更新的文件。
2. 检查 `git stash list`，查看是否有 stash 的更改。
3. 在同一终端中完成合并或检出。

### `could not lock config file .git/config`

`git config` 和 `git remote add` 等 Git 命令会写入 `.git/config`，而它是一个[受保护路径](https://code.claude.com/docs/zh-CN/sandbox-reference.md#protected-paths)。

**解决方法：**在 Claude Code 之外的终端中运行这些 Git 命令。

### `Unable to create '…/index.lock'`

如果您在 Git 仓库的子文件夹中启动了 Claude Code，该仓库的 `.git` 文件夹可能位于可写文件夹之外。

**解决方法：**在仓库或 worktree 的根目录重新启动 Claude Code。

### 项目中出现空的只读文件

在 Linux 和 WSL2 上，当沙箱化命令运行时，您可能会在尚不存在文件的被拒绝路径（例如[受保护路径](https://code.claude.com/docs/zh-CN/sandbox-reference.md#protected-paths)）上看到 0 字节的只读占位文件。

占位文件可能会残留下来，例如当沙箱化后台命令仍在运行时您[将会话移至后台](https://code.claude.com/docs/zh-CN/agent-view.md#send-the-session-to-the-background)。在您删除残留的占位文件之前，创建同名的文件或文件夹可能会失败，即使在之后的会话中也是如此。

**解决方法：**如果命令结束后占位文件仍然存在，请按照以下步骤操作：

1. 在会话启动时所在的文件夹中运行 `claude doctor`。
2. 按照[删除这些沙箱遮罩文件的步骤](https://code.claude.com/docs/zh-CN/errors.md#stale-sandbox-mask-files-left-by-a-killed-session)操作。

### 沙箱化命令结束后，`HEAD`、`objects` 或 `refs` 被重命名或删除

沙箱化命令结束后，Claude Code 可能会重命名或删除新的 `HEAD`、`objects` 或 `refs` 条目，包括您自己创建的条目。这些条目可能会使某个文件夹看起来像一个裸 git 仓库。

**解决方法：**以下解决方法涵盖每种条目：

* **文件、链接或空文件夹**：关闭在包含该条目的文件夹中运行的 Claude Code 会话，然后重新创建被删除的条目。对于新的 `.git` 文件或空的 `.git` 文件夹，也使用相同的解决方法，因为 Claude Code 也可能会删除它们。
* **包含内容的 `objects` 或 `refs` 文件夹**：该文件夹可能会被重命名为 `<name>.claude-sandbox-quarantine-<hex>`，其内容保持完整。关闭在父文件夹中运行的 Claude Code 会话，将 `HEAD` 文件或符号链接移出父文件夹，然后将被隔离的文件夹重命名为 `<name>`。

要保留新的 `objects` 或 `refs` 文件夹，请在该文件夹旁边没有 `HEAD` 文件或符号链接的情况下启动 Claude Code 会话，并在该文件夹中保留一些内容。

## Bash 沙箱隔离启动错误和会话中途错误

Bash 沙箱隔离可能在 Claude Code 启动时失败，也可能在会话后期停止工作。在 Linux 和 WSL2 上，请先[安装 `bubblewrap` 和 `socat` 软件包](https://code.claude.com/docs/zh-CN/sandbox-setup#set-up-linux-and-wsl2)，再尝试本节中的解决方法。

### 开启 Bash 沙箱隔离后命令仍在沙箱外运行

`/sandbox` 只显示 **Dependencies** 选项卡，或 `/status` 列出 `Sandbox not running`。两者都表示 Bash 沙箱隔离未能启动，Claude 的 shell 命令可能会在沙箱外运行。

**解决方法：**修复 `/sandbox` 或 `/status` 显示的失败原因，然后重新启动 Claude Code。

### `Ubuntu's AppArmor restriction on user namespaces stops bubblewrap here`

如果 `sysctl kernel.apparmor_restrict_unprivileged_userns` 返回 `1`，则表示 Ubuntu 针对用户命名空间的 AppArmor 限制处于开启状态。开启该限制时，bubblewrap 还可能打印 `setting up uid map: Permission denied` 或 `loopback: Failed RTM_NEWADDR: Operation not permitted`。当该限制阻止 bubblewrap 时，除非开启了 [`sandbox.failIfUnavailable` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-failifunavailable)，否则 Claude 的 shell 命令会在沙箱外运行。

**解决方法：**

1. [添加 AppArmor 配置文件](#add-an-apparmor-profile-for-bubblewrap)。如果您的托管设置将 [`sandbox.bwrapPath`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-bwrappath) 设为 `/usr/bin/bwrap` 以外的路径，请跳过此步骤。
2. 如果该限制仍然阻止 bubblewrap，请运行 `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0` 并重新启动 Claude Code。该命令会对所有程序禁用此限制，直到您重新启动计算机。

#### 为 bubblewrap 添加 AppArmor 配置文件

在终端中运行以下命令，创建一个允许 `/usr/bin/bwrap` 使用用户命名空间的 AppArmor 配置文件：

```bash theme={null}
sudo tee /etc/apparmor.d/bwrap > /dev/null <<'EOF'
abi <abi/4.0>,
include <tunables/global>

profile bwrap /usr/bin/bwrap flags=(unconfined) {
  userns,
  include if exists <local/bwrap>
}
EOF
```

然后运行 `sudo systemctl reload apparmor` 并重新启动 Claude Code。如果该限制仍然阻止 bubblewrap，请[使用 `sysctl` 解除该限制](#apparmor-restriction-stops-bubblewrap)。

### `Can't mount proc on /newroot/proc`

当 Claude Code 在非特权容器中运行时，bubblewrap 可能会打印 `Can't mount proc on /newroot/proc`。

**解决方法：**参阅 [`sandbox.enableWeakerNestedSandbox` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-enableweakernestedsandbox)。该设置会暴露沙箱原本会隐藏的进程信息。

### `sandbox required but unavailable`

由于 Bash 沙箱隔离不可用且 [`sandbox.failIfUnavailable` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-failifunavailable)处于开启状态，Claude Code 在启动时退出。

**解决方法：**修复错误消息给出的原因，例如缺少 `bubblewrap` 或 `socat` 软件包。在原生 Windows 或 [WSL1](#sandboxing-needs-wsl2) 上，请[在 WSL2 中运行 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#install-in-wsl)。

### 命令被拒绝并显示 `Sandbox is required`

Bash 沙箱隔离在一个要求使用它的会话中失败，例如开启了 [`sandbox.failIfUnavailable` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-failifunavailable)的会话。

**解决方法：**修复错误消息中 `but failed to initialize:` 或 `stopped being available in this session:` 之后给出的原因。然后重新启动 Claude Code。

### `Sandboxing is disabled for the rest of this session`

Bash 沙箱隔离初始化失败，因此 Claude Code 拒绝了 Claude 尝试运行的命令，并关闭了沙箱隔离。Claude 在此会话中之后的命令将在沙箱外运行。

**解决方法：**重新启动 Claude Code 以重试 Bash 沙箱隔离。如果希望下次 Bash 沙箱隔离失败时，Claude Code 拒绝沙箱化命令而不是在沙箱外运行它们，请开启 [`sandbox.failIfUnavailable` 设置](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-failifunavailable)。

## `/sandbox` 命令错误

`/sandbox` 命令可能无法保存对您的 Bash 沙箱隔离设置所做的更改。

### `Sandbox settings can't be changed here`

`/sandbox` 命令停止并显示 `Sandbox settings can't be changed here`，因为以下某个键是在托管设置中或通过 `--settings` 标志设置的：

* `sandbox.enabled`
* `sandbox.autoAllowBashIfSandboxed`
* `sandbox.allowUnsandboxedCommands`

**解决方法：**

1. 运行 `/status` 并查看 **Setting sources** 行。
2. 修复该行列出的来源：
   * **`Command line arguments`**：从 `--settings` 标志中移除这些键，然后重新启动 Claude Code。
   * **`Enterprise managed settings`**：需要由管理员更改这些键。

### `Sandboxing needs WSL2`

**解决方法：**要将您的 Linux 发行版从 WSL1 迁移到 WSL2，请按照以下步骤操作：

1. 在 PowerShell 中运行 `wsl -l -v`，找到您的发行版名称。
2. 运行 `wsl --set-version <distribution> 2`。

### `Sandbox settings not changed`

Claude Code 未能将您在 `/sandbox` 中所做的更改保存到 `.claude/settings.local.json`。

**解决方法：**以下解决方法涵盖无效 JSON 以及错误消息给出的其他原因：

* **以 `Invalid JSON syntax in settings file` 开头**：修复该文件中的 JSON。
* **其他原因**：在您有写入权限的文件夹中重新启动 Claude Code，或在 `~/.claude/settings.json` 中设置 [`sandbox` 键](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-settings)。

## 后续步骤

要更改您的沙箱设置，请参阅以下页面：

* [设置 Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandbox-setup.md)
* [查阅沙箱设置](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-settings)
