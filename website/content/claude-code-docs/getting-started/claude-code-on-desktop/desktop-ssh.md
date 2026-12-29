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

# Claude Desktop 中的 SSH 会话

> 从 Claude Desktop 通过 SSH 在远程机器上运行 Claude Code，并让任务在那里持续运行。

SSH 会话在远程机器（例如开发机或云虚拟机）上运行 Claude Code，而您在自己计算机上的 Claude Desktop 中工作。使用它来处理该机器上的代码，或在合上笔记本电脑后让任务继续运行。

> [!NOTE]
>
> 如果您的组织在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)（例如 Amazon Bedrock）上运行 Desktop，请按照[第三方 SSH 指南](https://claude.com/docs/third-party/claude-desktop/ssh-remote-sessions)设置 SSH 会话。

## 远程机器要求

要启动 SSH 会话，您需要一台可以从自己计算机上的终端使用 `ssh` 登录的远程机器。

远程机器还需要满足以下条件：

| 组件 | 要求 |
| - | - |
| 平台 | x86\_64 或 arm64 架构上的 Linux、macOS 或 Windows，且满足[系统要求](https://code.claude.com/docs/zh-CN/setup.md#system-requirements)。如果远程机器运行 Windows，请查看[有哪些不同之处](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#windows-remote-machines)。 |
| SSH 服务器 | 已启用 SFTP |
| 主目录 | 约 1 GB 可用空间，且所在文件系统未以 `noexec` 方式挂载。首次连接时，Claude Desktop 会在 `~/.claude/remote/` 中安装 Claude Code 和一个[辅助程序](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#what-claude-desktop-puts-on-a-remote-machine)。 |
| Shell | 为您的账户设置的 shell 必须能够[运行通过 SSH 发送的命令](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#failure-after-login)。 |
| 网络 | [Claude Code 所需的网络访问](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements)。如果远程机器运行 Linux 且需要代理或 CA 证书，请[为 SSH 会话设置它](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#set-a-proxy-or-a-ca-certificate-for-ssh-sessions)。 |

## 连接到远程机器并启动会话

要在远程机器上启动会话，请在 Claude Desktop 中添加 SSH 连接，在该机器上选择一个文件夹，然后发送您的任务。

> [!WARNING]
>
> 请仅连接到您信任的机器。控制了远程机器的人可以在 Claude 中冒充您，即使在您断开连接之后也是如此。在您保持连接期间，他们还可以在您自己的计算机上使用 Claude 的部分工具。

要连接并启动会话，请按以下步骤操作：

**1. 打开 Add SSH connection 对话框**

在 Desktop 的 **Code** 标签页中，打开[环境选择器](https://code.claude.com/docs/zh-CN/desktop.md#start-a-session)，其工具提示显示为 **Runs on** 或 **Environment**。如果选择器处于隐藏状态，请打开文件夹菜单（即输入框下方的第一个控件），然后打开 **Environments** 子菜单。

选择 **Add SSH connection**。如果您没有看到它，请先打开 **Other machines** 子菜单。

**2. 输入主机**

在 **SSH host** 字段中，输入以下任一内容：

* `~/.ssh/config` 中的名称，例如 `devbox`
* `user@hostname` 地址，例如 `dev@build.example.com`
* 仅设置了端口、用户或密钥文件的 `ssh` 命令，例如 `ssh -p 2222 -i ~/.ssh/id_ed25519 dev@build.example.com`

对于任何其他 `ssh` 选项（例如 `-J`），请使用 [`~/.ssh/config`](#use-your-ssh-configuration) 中的 `Host` 条目。

**3. 测试连接**

选择 **Test connection**。

Desktop 在连接时可能会显示以下对话框：

* `Connect to SSH host?`：仅对您信任的主机选择 **Connect**
* `Connect to <host> for the first time?`：在选择 **Trust and connect** 之前，请先[检查主机密钥](#check-a-remote-machines-host-key)
* 登录提示（如果 `ssh` 需要）：输入密码、密钥口令或一次性验证码

如果出现 `Connection failed`，请参阅[SSH 会话故障排除](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md)。

**4. 保存连接**

选择 **Add SSH connection** 按钮。

**5. 选择项目文件夹**

在 **Select remote folder** 对话框中，打开包含您代码的文件夹，然后选择 **Select folder**。

如果您没有看到该对话框，请选择环境选择器旁边的 **Choose folder**。如果这会打开一个菜单，请在看到 **Folders** 时选择它，然后选择与您的连接对应的 **Open a folder on** 项。

**6. 回应工作区信任对话框**

如果 Desktop 询问 `Trust this workspace?`，且您信任该文件夹的内容，请选择 **Trust workspace**。

**7. 启动会话**

在输入框中键入您的任务，然后按 **Enter**。

### 打开远程机器上的开发服务器

要在浏览器中打开远程机器的开发服务器，请将其端口[转发](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#reach-a-port-on-the-remote-machine)到您的计算机。

### 为现有连接设置 worktree 文件夹

要选择 Desktop 在远程机器上创建 [worktree](https://code.claude.com/docs/zh-CN/desktop.md#run-a-session-in-its-own-worktree) 的位置，请按以下步骤操作：

**1. 打开连接的设置**

在[环境选择器](https://code.claude.com/docs/zh-CN/desktop.md#start-a-session)中，将鼠标悬停在 **SSH** 或 **Other machines** 下的该连接上，然后点击齿轮图标。如果看到 **Edit connection…**，请选择它。

**2. 输入文件夹**

在 **Worktree folder** 字段中，输入远程机器上的一个文件夹，例如 `~/worktrees`，然后选择 **Save changes**。

在 Windows 远程机器上，或者如果您的组织限制会话可以使用的文件夹，Desktop 会将 worktree 保留在项目文件夹内。

### 检查新的主机密钥

主机密钥用于证明您正在连接的是哪台机器。要检查新的主机密钥，请将 Claude Desktop 或 `ssh` 显示的指纹与该机器自身的指纹进行比较。

Desktop 的对话框或 `ssh` 消息会给出机器的名称，该机器可能是一台[跳板机](#use-your-ssh-configuration)。要获取该机器自身的指纹，请执行以下操作之一：

* **机器由他人管理**：向对方索取其主机密钥指纹
* **机器由您管理，且运行 Linux 或 macOS**：在该机器的控制台上，或通过您已信任的连接，在机器上运行 `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub`。如果显示给您的是 ECDSA 或 RSA 密钥，请将 `ed25519` 替换为 `ecdsa` 或 `rsa`。

如果指纹一致，请在 Desktop 中选择 **Trust and connect** 或 **Trust new key**，或在终端中回答 `yes`。

> [!WARNING]
>
> 如果指纹不一致，或您无法检查，请勿连接：可能有人正在拦截该连接。

### 使用您的 SSH 配置、密钥或跳板机

除 Windows 上的某些情况外，Claude Desktop 通过运行您计算机上的 `ssh` 程序进行连接，因此会使用您的 SSH 配置、密钥、SSH agent 和跳板机。

在 **SSH host** 字段中输入某个 `Host` 条目的名称，即可使用该条目的设置进行连接，例如 `IdentityFile`、`CertificateFile`、`ProxyCommand` 和 [`ProxyJump`](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting#timeout-through-a-jump-host)。如果您已在 SSH 配置中为远程机器启用了 Kerberos 登录，它同样可用。

> [!NOTE]
>
> 如果您在 Windows 上使用 Claude 账户登录，Desktop 可能会使用其内置 SSH 客户端而不是 `ssh`，例如当您从 Microsoft Store 安装了 Desktop 时。要使用 `ProxyJump`、Kerberos 和 SSH 证书（`CertificateFile`）等配置，请[通过 Microsoft 的 OpenSSH 客户端连接](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#connect-on-windows-without-the-openssh-client)。

转发和 `RemoteCommand` 的工作方式与终端中的 `ssh` 不同：

* **转发**：Desktop 在其与远程机器的连接上会关闭 agent 转发、端口转发和 X11 转发。请参阅[哪些转发可以保持开启](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#forwarding-that-desktop-doesnt-turn-off)。
* **`RemoteCommand`**：Desktop 会跳过它。如果您用它进入容器，请参阅[容器中的会话](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#sessions-in-a-container)。

## 在 SSH 会话中使用您的插件、MCP 服务器、skill 和 hook

Claude Desktop 会将您的部分配置带到 SSH 会话中，其余部分则由您在远程机器上设置。

### 来自 Desktop 的插件、连接器和 MCP 服务器

在 SSH 会话中，您可以按以下方式使用来自 Claude Desktop 的插件、连接器和 MCP 服务器：

* **插件和 skill**：每个会话启动时，Desktop 会将您已启用的大部分[用户作用域](https://code.claude.com/docs/zh-CN/plugins/install.md#choose-an-install-scope)插件，以及您 Claude 账户中的大部分[插件](https://code.claude.com/docs/zh-CN/plugins/install.md#plugins-from-your-claude-ai-account)和 [skill](https://code.claude.com/docs/zh-CN/skills.md#how-synced-skills-behave) 复制到远程机器。会话会列出 Desktop 未复制的插件。如果某个插件的 hook 在会话中没有运行，请参阅[在 SSH 会话中不运行的插件 hook](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#plugin-hooks-that-dont-run-in-an-ssh-session)。
* **来自您 Claude 账户的[连接器](https://code.claude.com/docs/zh-CN/desktop.md#connect-external-tools)**：在 Desktop 与远程机器保持连接期间可用
* **来自 `claude_desktop_config.json` 的 MCP 服务器**：在远程机器上安装这些服务器所运行的命令，因为大多数服务器会在该机器上启动。如果某个服务器未出现在会话中，请[查明原因](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#mcp-servers-that-are-missing-or-wait-for-sign-in)。

> [!WARNING]
>
> Desktop 会原样复制插件和 skill 文件，并将 `claude_desktop_config.json` 中 MCP 服务器的参数和 `MCP_` 环境变量发送到远程机器。请勿在其中放入机密信息，除非您信任该机器可以保管这些机密信息。

### 设置 skill、hook、MCP 服务器和 Git 凭据

Claude Desktop 不会从您的计算机复制以下内容，因此请在远程机器上设置它们，然后启动新会话：

* **`~/.claude/skills/` 中的 skill**：将该文件夹复制到远程机器上的 `~/.claude/`
* **`~/.claude/settings.json` 中的 hook 和设置**：将它们复制到远程机器上的同名文件中。同时复制您的 hook 脚本，并更新 hook 中的脚本路径。
* **`~/.claude.json` 或项目的 `.mcp.json` 中的 MCP 服务器**：将它们添加到远程机器上的同名文件中，并在该机器上安装这些服务器所运行的命令
* **Git 凭据**：为需要凭据的命令（例如 `git push`）在远程机器上设置凭据，因为 Desktop 连接时会关闭 SSH agent 转发

只有 SSH 会话本身是通过 Desktop 登录的，因此如果某个 hook 或脚本运行 `claude`，请同时在远程机器上[登录 Claude Code](https://code.claude.com/docs/zh-CN/authentication.md)。该登录状态会保存在远程机器上，直到您在那里注销。

## 让任务持续运行

当您合上笔记本电脑、断开网络或退出 Claude Desktop 时，您的任务可以在远程机器上继续运行。如果您在 Desktop 保持连接时归档或删除会话，任务将停止。

如果远程机器重启，或该机器在您的 SSH 连接关闭时终止您的进程，任务将停止：

* **Linux 远程机器**：询问该机器的管理员，systemd-logind 的 `KillUserProcesses` 设置是否为 `yes` 且适用于您的用户。如果是，请让管理员[为您的用户设置豁免](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#when-the-processes-stop)。
* **[Windows 远程机器](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#windows-remote-machines)**：使用 Microsoft 的 OpenSSH Server 9.5 时，连接关闭后您的任务会继续运行。使用其他版本或其他 SSH 服务器时，请在任务运行期间保持 Desktop 连接，除非您确定该 SSH 服务器允许程序在启动它的连接关闭后继续运行。

### 让任务通宵运行

使用 Claude 账户时，Claude Desktop 会在远程机器上为 Claude Code 完成登录，登录过期后任务将等待或停止。部分套餐和组织可以获得最长持续 30 天的登录。如果您的套餐或组织可以获得，它会在您已保存 SSH 连接的情况下下次登录 Desktop 时生效。

Desktop 不会显示您是否拥有更长时间的登录，因此在离开之前，请执行以下操作之一：

* **任务需要六小时或更短时间**：在合上笔记本电脑或退出 Desktop 之前，发送最后一条消息，然后在 Claude 开始响应后等待两分钟，以便 Desktop 可以续期登录。
* **任务需要超过六小时**：保持 Desktop 运行并连接，同时让您的计算机保持唤醒和联网状态，并保持笔记本上盖打开，以便 Desktop 可以续期登录。对于该机器和任何跳板机，请使用无需输入密码、口令或验证码的登录方式，以便 Desktop 在网络中断后能够重新连接。

Desktop 不会显示登录的剩余时间，因此对于不能中断的任务，请启动[云端会话](https://code.claude.com/docs/zh-CN/desktop.md#run-long-running-tasks-in-the-cloud)。

### 减少权限提示和问题

在任何权限模式下，Claude 都可能停下来向您询问。要让 Claude 在您离开期间减少询问，请执行以下一项或两项操作：

* **允许更多步骤**：选择[自动模式](https://code.claude.com/docs/zh-CN/desktop.md#choose-a-permission-mode)，或在远程机器上的 `~/.claude/settings.json` 中添加[允许规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)
* **拒绝需要您批准的步骤**：在启动会话之前，在远程机器的 `~/.claude/settings.json` 中将 [`permissions.denyInsteadOfPrompting`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-denyinsteadofprompting) 设置为 `true`。需要远程机器上的 Claude Code v2.1.319 或更高版本。

如果您设置了 `permissions.denyInsteadOfPrompting` 键，请在回来后将其移除。在此之前，Claude Code 会拒绝需要您批准的步骤，并[省略其提问和计划工具](https://code.claude.com/docs/zh-CN/settings-reference.md#what-else-denyinsteadofprompting-stops)。

### 断开连接前准备任务

以下情况可能会在您离开期间延迟或终止任务，或导致 Claude Desktop 无法重新连接到任务：

* **Desktop 更新**：在开始长时间任务之前更新 Desktop，因为它并不总能重新连接到更新时正在运行的任务
* **Worktree**：启动会话时不要使用 [worktree](https://code.claude.com/docs/zh-CN/desktop.md#run-a-session-in-its-own-worktree)，因为在 Desktop 断开连接期间，worktree 中的编辑可能会失败
* **文件夹限制**：如果您的组织限制会话可以使用的文件夹，请保持 Desktop 连接，否则 Claude 可能无法编辑或读取文件
* **工作流**：如果任务会启动[工作流](https://code.claude.com/docs/zh-CN/workflows.md)，请保持 Desktop 连接，因为在 Desktop 断开连接期间，新的工作流可能会失败
* **登录节点**：如果您的 **SSH host** 会指向多台机器（例如集群的登录节点），请改为保存其中一台机器的主机名，以便 Desktop 重新连接到正在运行任务的那台机器
* **[连接器](https://code.claude.com/docs/zh-CN/desktop.md#connect-external-tools)**：如果任务会调用连接器，请保持 Desktop 连接，因为连接器调用通常会经过 Desktop，在 Desktop 断开连接期间可能会失败

### 回来后继续任务

要继续您留在后台运行的任务，请在 Claude Desktop 中打开该任务的 SSH 会话。

如果任务在完成之前停止了（例如显示 `Claude Code on <host> stopped when its sign-in ended`），请选择 **Try again** 或发送一条消息。如果会话显示 `Claude can’t edit files`，请启动新会话。

## 后续步骤

* [SSH 会话故障排除](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md)：查看连接失败或任务停止时 Desktop 显示的内容
* [为您的组织管理 SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md)：限制组织成员可以连接的 SSH 主机
