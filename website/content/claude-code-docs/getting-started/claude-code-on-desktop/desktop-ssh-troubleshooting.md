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

# 排除 Claude Desktop 中 SSH 会话的故障

> 修复 Claude Desktop 中失败的 SSH 连接和停止的 SSH 会话。找到 Desktop 显示的消息，然后按照相应步骤操作。

如果 Claude Desktop 中的 [SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh.md)无法连接或停止，请按照消息中显示的说明操作。如果没有看到任何说明，或者该消息再次出现，请[查找其含义](#find-your-message)。

> [!NOTE]
>
> 如果您看到 `Blocked by policy` 或有关组织设置的消息，请将该消息以及 [SSH 管理员指南](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md)的链接发送给您组织的管理员。
>
> 如果您的组织在第三方提供商（例如 Amazon Bedrock）上运行 Desktop，部分原因和步骤会有所不同，因此还请参阅[第三方 SSH 指南](https://claude.com/docs/third-party/claude-desktop/ssh-remote-sessions)。

## 查找您的消息

要找到与您的消息对应的章节，请在本页搜索错误的标题，或 `Connection failed:` 之后的简短原因。如果消息中包含主机名，请在搜索时将该名称替换为 `<host>`。

如果没有匹配的章节，请从以下情况之一开始：

* **标题为 `Couldn’t connect to <host>` 的错误**：如果错误提到主机密钥，请参阅[主机密钥已更改或不受信任](#changed-or-untrusted-host-key)。否则，请[在终端中尝试连接](#try-an-ssh-connection-in-a-terminal)。
* **带有简短原因的 `Connection failed:`，或只有 `Connection failed`**：[在终端中尝试连接](#try-an-ssh-connection-in-a-terminal)
* **会话已停止**：请参阅[已停止的会话](#stopped-sessions)

## 连接失败

连接失败后，要阅读完整错误，请在错误卡片上选择 **View details**，或打开 **Test connection** 按钮下方的 **Technical details**。

### 远程机器无响应，或主机名未知

以下消息表示您的计算机无法与远程机器建立 SSH 连接：

* `Host did not respond`，或 `<host> didn’t respond in time`
* `Host unreachable`，或 `Couldn’t reach <host>`
* `Host name not found`，或 `Couldn’t find <host>`
* `Connection refused`，或 `The connection to <host> was refused`
* `Connection timed out`、`Network error`、`SSH handshake failed` 或 `Host closed the connection`

如果机器需要超过 30 秒才能响应，或者您通过[跳板主机或 `ProxyCommand`](https://code.claude.com/docs/zh-CN/desktop-ssh#use-your-ssh-configuration) 访问它，请参阅[超时和跳板主机故障](#timeout-through-a-jump-host)。否则，或者如果您仍然看到该消息，请[在终端中尝试连接](#try-an-ssh-connection-in-a-terminal)。

### 在终端中尝试 SSH 连接

要查看连接在 Claude Desktop 之外是否同样失败，请在您计算机的终端中运行 `ssh`。在 Windows 上，请使用 PowerShell，因为 Desktop 不使用 Git Bash 或 WSL 中的 `ssh`。

如果您在错误的 **View details** 下看到了 `ssh` 命令，请运行该命令。

否则，请根据连接的设置构建命令：

**1. 打开连接的设置**

打开[环境选择器](https://code.claude.com/docs/zh-CN/desktop.md#start-a-session)，将鼠标悬停在 **SSH** 或 **Other machines** 下的连接上，然后点击齿轮图标。如果您看到 **Edit connection…**，请选择它。

**2. 使用您的值运行 ssh**

运行 `ssh -v`，使用 `-i` 加上 **SSH key (optional)** 的值、`-p` 加上 **SSH port** 的值，最后是 **SSH host** 的值，如下例所示：

```bash theme={null}
ssh -v -i ~/.ssh/id_ed25519 -p 2222 devbox
```

如果密钥或端口字段为空，请省略 `-i` 或 `-p`。

`ssh` 命令会产生以下结果之一：

* **`ssh` 连接成功**：检查您是否使用了[在终端中可用但在 Claude Desktop 中不可用的 SSH 设置](#connections-that-work-in-a-terminal-only)之一
* **`ssh` 询问或警告主机密钥**：在回答之前先[检查主机密钥](#check-the-host-key-from-a-terminal)
* **在 PowerShell 中找不到 `ssh`**：按照 [Windows 上的 `ProxyJump`、Kerberos 和主机密钥检查消息](#proxyjump-certificates-and-kerberos-on-windows)中安装 Microsoft OpenSSH 客户端的步骤操作
* **`ssh` 同样失败**：将输出发送给远程机器的管理员或您的网络管理员

### 登录被拒绝

以下消息表示远程机器拒绝了您的登录：

* **`SSH key not accepted`，或 `Check your username and SSH key for <host>`**：在[连接的设置](#open-the-connections-settings)中，将 **SSH host** 设置为您在 `ssh` 之后输入的 `user@hostname` 或 `~/.ssh/config` 名称。将 **SSH key (optional)** 设置为您通过 `-i` 传递的任何密钥文件。
* **`Password or code not accepted`，或 `Sign in to <host> again`**：重新登录

如果机器仍然拒绝登录，请将您的用户名、[`ssh -v`](#try-an-ssh-connection-in-a-terminal) 的输出以及您用于登录的任何密钥的指纹发送给该机器的管理员。要打印指纹，请在您计算机的终端中运行 `ssh-keygen -l -f ~/.ssh/id_ed25519.pub`，并将 `~/.ssh/id_ed25519.pub` 替换为您自己的密钥文件。

### 超时和跳板主机故障

如果您看到 `Proxy or jump host didn’t connect` 或 `Check the proxy or jump host for <host>`，请选择 **View details** 以阅读跳板主机或 `ProxyCommand` 的输出。如果输出没有显示原因，请[在终端中尝试连接](#try-an-ssh-connection-in-a-terminal)。

Desktop 可能会显示 `Change how you reach <host>’s jump host`，或者您通过 `ProxyCommand` 访问的跳板主机可能会要求输入密码或验证码。无论哪种情况，都请在您计算机的 `~/.ssh/config` 中替换或改写 `ProxyCommand`：

* **改用 `ProxyJump`**：将 `ProxyCommand` 行替换为 `ProxyJump <jump host>`
* **保留 `ProxyCommand`**：将命令写为 `ssh -W %h:%p <jump host>`，使用 `ssh` 而不是其绝对路径。将任何其他选项（例如 `-i` 或 `-o`）移到跳板主机自己的 `Host` 条目中。

如果连接超时（例如显示 `Connecting to <host> timed out`），请增大 `ConnectTimeout`：

**1. 为 ConnectTimeout 选择一个值**

跳板主机、`ProxyCommand` 和较慢的连接需要以下 `ConnectTimeout` 值：

* **您通过跳板主机或 `ProxyCommand` 连接**：超过 90 秒。再加上跳板主机等待您的任何时间，例如等待您在手机上批准的时间。
* **远程机器需要超过 30 秒才能响应**：超过其响应时间，因为 Desktop 默认的 `ssh` 超时时间为 30 秒

**2. 设置 ConnectTimeout**

在您计算机上的 `~/.ssh/config` 中，在远程机器的 `Host` 条目中设置 `ConnectTimeout`。如果您在 **SSH host** 字段中输入的是 `user@hostname`，请将该条目命名为 `Host hostname`。请将该条目放在任何设置了 `ConnectTimeout` 的 `Host *` 条目之前，因为 `ssh` 会使用它为某个主机找到的第一个值。

此示例使用跳板主机和 120 秒的超时时间：

```text theme={null}
Host devbox
  HostName devbox.internal.example.com
  User alice
  ProxyJump bastion.example.com
  ConnectTimeout 120
```

**3. 重启 Desktop**

退出并重新打开 Desktop。

如果远程机器本身在登录时等待您在手机上批准，那么无论您将 `ConnectTimeout` 设置得多高，您最多只有 75 秒的时间来批准。

### 主机密钥已更改或不受信任

以下消息表示 Claude Desktop 拒绝了机器提供的[主机密钥](https://code.claude.com/docs/zh-CN/desktop-ssh.md#check-a-remote-machines-host-key)：

* `Host key changed or not trusted` 或 `Host key changed`
* `<host>’s host key is not trusted` 或 `<host>’s host key has changed`
* `SSH host key verification failed` 或 `Host denied (verification failed)`

> [!WARNING]
>
> 经过重建或重新安装的机器会提供新密钥，拦截连接的第三方也会如此。如果您之前连接过，并且机器上没有任何变化，请不要连接。

在再次连接之前检查密钥：

* **Desktop 显示 Review new key 按钮**：选择该按钮，并将 Desktop 显示的指纹与机器自身的指纹进行[比较](https://code.claude.com/docs/zh-CN/desktop-ssh.md#check-a-remote-machines-host-key)。如果两者匹配，请选择 **Trust new key**，这会把为该主机保存的所有密钥替换掉。否则，请选择 **Cancel** 并且不要连接。如果机器由其他人管理，请告诉对方 Desktop 向您显示的指纹。
* **Desktop 指明了某个命令或设置**：仅当密钥的指纹[与机器自身的指纹匹配](https://code.claude.com/docs/zh-CN/desktop-ssh.md#check-a-remote-machines-host-key)时才信任该密钥，并按照 Desktop 的提示操作
* **Desktop 未显示任何按钮、命令或设置，显示 `Couldn’t show the new key`，或再次拒绝该密钥**：[从终端检查密钥](#check-the-host-key-from-a-terminal)

#### 从终端检查主机密钥

要查看 `ssh` 对主机密钥的反馈，请在您的计算机上[在终端中连接](#try-an-ssh-connection-in-a-terminal)。请阅读 `ssh` 在消息中指明的是哪台机器，因为该密钥可能属于您的计算机与远程机器之间的跳板主机。

以下是 `ssh` 对主机密钥的几种响应方式：

| `ssh` 的行为 | 处理方法 |
| - | - |
| 询问是否继续连接 | 将 `ssh` 显示的指纹与该机器自身的指纹进行[比较](https://code.claude.com/docs/zh-CN/desktop-ssh.md#check-a-remote-machines-host-key)。仅当两者匹配时才回答 `yes`。如果两者不同，或您无法检查，请不要连接。 |
| 警告主机密钥已更改 | 将警告中的指纹与该机器自身的指纹进行[比较](https://code.claude.com/docs/zh-CN/desktop-ssh.md#check-a-remote-machines-host-key)。如果两者不同，或您无法检查，请不要连接。仅当两者匹配时，才在警告中找到 `Offending <type> key in <file>:<line>`，在文本编辑器中打开该文件，并删除该行。然后再次运行 `ssh`。 |
| 直接拒绝未知主机密钥，不进行询问 | 向该机器的管理者获取其 `known_hosts` 行，但不要通过您正在检查的连接获取。将该行添加到您的 `known_hosts` 文件中，并使用 `ssh` 消息中的名称作为该行的主机名，然后再次运行 `ssh`。 |
| 直接登录或要求输入密码，而未询问密钥相关问题 | 不要输入密码。[检查 `ssh` 已信任的密钥](#check-the-keys-that-ssh-already-trusts)。 |

一旦 `ssh` 接受了您检查过的密钥，请在 Claude Desktop 中重试。如果 Desktop 再次拒绝该密钥，请[获取 Desktop 的日志](#get-claude-desktops-logs)。

#### 检查 `ssh` 已信任的密钥

重新运行同一个 `ssh` 命令并添加 `-v -S none`，不要输入密码。在其输出中，`Server host key:` 行显示一个指纹，紧随其后的 `Host '<name>' is known` 行指明该指纹所属的机器。将找到的每个指纹与相应机器自身的指纹进行[比较](https://code.claude.com/docs/zh-CN/desktop-ssh.md#check-a-remote-machines-host-key)。

* **跳板主机没有 `Server host key:` 行**：同样运行 `ssh -v -S none <jump host>`，并以相同方式比较该指纹。
* **某个指纹不匹配，或您无法检查它**：不要再次连接。删除已保存的密钥：在 `Host '<name>' is known` 下方，`Found key in <file>:<line>` 行指明了包含该密钥的文件。运行 `ssh-keygen -R "<name>" -f <file>`。如果您将主机密钥保存在多个文件中，请从每个文件中删除该密钥。如果您无法更改某个文件，请告知您计算机的管理者。
* **所有指纹都匹配**：在 Desktop 中重试。如果 Desktop 再次拒绝该密钥，请[获取 Desktop 的日志](#get-claude-desktops-logs)。

### 旧加密方法和 `Incompatible SSH server`

如果 SSH 服务器或您自己的密钥使用了旧的加密方法，您会看到警告 `Claude may stop connecting to <host>` 或错误 `Incompatible SSH server`。要查看是哪种方法，请在警告中选择 **Details**，或在错误中选择 **View details**。

针对该方法进行相应更改，然后退出并重新打开 Claude Desktop：

* **`SSH key exchange`，或 `no matching key exchange method`**：更新服务器上的 OpenSSH；如果文本中提到 `jump host`，则更新跳板主机上的 OpenSSH。检查该机器的 `sshd_config` 以及 `/etc/ssh/sshd_config.d/` 中的文件。在每个列表不以 `-` 开头的 `KexAlgorithms` 行中，添加 Claude Desktop 接受的 `ecdh-sha2-nistp521`。如果您编辑了其中任何一行，请重新加载 `sshd`。
* **`SSH key type ssh-dss (DSA)`**：您的 SSH Agent 使用 DSA 密钥登录。请添加一个新密钥，并将 DSA 密钥保留在原处（包括 SSH Agent 中的 DSA 密钥），因为 Agent 中可能存有您唯一的副本。在您 Windows 计算机上的 PowerShell 中：

  1. 要创建密钥，请运行 `ssh-keygen -t ecdsa -b 384` 并接受默认文件名。如果它询问是否覆盖某个文件，请输入 `n`，并在后续步骤中使用您现有的 `id_ecdsa` 密钥。
  2. 要将密钥加载到 SSH Agent 中，请运行 `ssh-add`。
  3. 要将密钥添加到您使用 DSA 密钥访问的每台 Linux 或 macOS 服务器，请运行此命令。将 `<host>` 替换为连接的 **SSH host** 值。如果连接有 **SSH port** 值，请在主机之前添加 `-p <port>`。在 Windows 服务器上，请改为将 `id_ecdsa.pub` 中的行添加到该账户的 `authorized_keys` 文件中。

     ```powershell theme={null}
     cat ~/.ssh/id_ecdsa.pub | ssh -o PubkeyAcceptedKeyTypes=+ssh-dss <host> "(echo; cat) >> .ssh/authorized_keys"
     ```
  4. 要检查新密钥，请运行 `ssh <host>`；如果您在第 3 步中使用了 `-p <port>`，请加上相同的参数。如果您无需输入账户密码即可登录，则说明该密钥有效。

  在 Claude Desktop 终止对 DSA 密钥的支持之前，该警告可能会一直存在。此后，它将使用新密钥。
* **`no matching` 后跟 `host key type`、`cipher` 或 `MAC`**：请服务器的管理员更新其 SSH 服务器

### SSH 登录后远程设置失败

以下消息表示 SSH 登录成功，但 Claude Desktop 无法将 Claude Code 复制到远程机器上的 `~/.claude/remote/`，或无法在那里启动它：

* `Remote setup failed` 或 `Setup didn’t finish`
* `Couldn’t set up Claude Code on <host>` 或 `Claude Code won’t start on <host>`

以下代码（在消息中显示在方括号内）有各自的处理步骤：

* **`[CLI_UNRESPONSIVE]`**：等待一分钟，然后重试
* **`[LINE_NOT_RUN]`**：执行消息中指明的检查。如果 `ForceCommand` 包装器、命令过滤器或会话录制器在您的 shell 运行 Desktop 的命令之前就拒绝了这些命令，请让该机器的管理员允许您账户的命令不经过滤地通过。

对于任何其他消息，请检查[远程机器要求](https://code.claude.com/docs/zh-CN/desktop-ssh.md#remote-machine-requirements)。

如果您再次看到该消息，或者消息只是提示重试或联系机器管理员，请将完整消息（包括代码）和 [Desktop 的日志](#get-claude-desktops-logs)发送给该管理员。

## 已停止的会话

要继续已停止的任务，请参阅[回来后继续任务](https://code.claude.com/docs/zh-CN/desktop-ssh.md#continue-a-task-when-you-come-back)。

### 会话中的错误卡片

SSH 会话中的某些错误卡片会报告会话已停止、对话缺失、连接丢失，或 macOS 可能阻止访问的文件夹：

| 卡片标题 | 含义 | 处理方法 |
| - | - | - |
| `Session was interrupted` | 会话已停止，例如因为远程机器上的 Claude Code 进程已结束 | 选择 **Try again** 或发送 `continue`，除非卡片提示您重新发送消息 |
| `<host> doesn’t have this conversation` | Claude Code 未找到该对话的[已保存历史记录](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)，默认情况下它位于远程机器上的 `~/.claude/projects/` 下 | 如果您的 SSH 用户缺少 `~/.claude/projects/`，请将其恢复（例如通过挂载主目录）。然后选择 **Try again**。如果选择 **Start fresh**，会话将无法返回之前的对话。 |
| `Lost connection to Claude Code on <host>` | Claude Desktop 无法判断 Claude Code 在远程机器上的工作是否仍在进行 | 如果该工作不能运行两次，请先在远程机器上检查它是否已完成。如果您选择 **Continue here anyway**，Claude Code 可能会重复该工作。不要在远程机器上针对该对话运行 `claude --resume`，因为该对话的 Claude Code 进程可能仍在运行。 |
| 在 macOS 远程机器上出现 `Couldn’t access this folder`，或在浏览文件夹时出现 `Couldn’t open this path` | macOS 可能会阻止 SSH 登录访问 `~/Desktop`、`~/Documents` 和 `~/Downloads` 下的文件夹 | 将项目从 `~/Desktop`、`~/Documents` 或 `~/Downloads` 移到主目录中的其他文件夹。或者，该 Mac 的管理员可以在 **System Settings > General > Sharing > Remote Login** 下打开 [**Allow full disk access for remote users**](https://support.apple.com/guide/mac-help/mchlp1066/mac)。该设置会授予所有远程用户对该 Mac 磁盘的完全访问权限。 |

如果同一张卡片反复出现，请[获取 Desktop 的日志](#get-claude-desktops-logs)。

### 离开期间任务已停止

当 Claude Desktop 断开连接时，任务可能会停止或等待，例如：

* **远程机器上 Claude Code 的登录已过期**：任务会等待 Desktop 重新连接，或者停止并显示 `Claude Code on <host> stopped when its sign-in ended`。为避免下次出现这种情况，请按照[让任务通宵运行](https://code.claude.com/docs/zh-CN/desktop-ssh.md#keep-a-task-running-overnight)操作。
* **Claude 需要您的批准或回答**：要让 Claude 减少询问，请参阅[减少权限提示和询问](https://code.claude.com/docs/zh-CN/desktop-ssh.md#reduce-permission-prompts-and-questions)

要继续在您离开期间停止的任务，请打开其会话，然后选择 **Try again**，或在该任务的对话中发送消息。

> [!WARNING]
>
> 如果您从远程机器上的终端继续某个对话，请不要在其 Claude Code 进程仍在运行时针对它运行 `claude --resume`。否则两个进程会写入同一个对话。如果您不确定，请添加 `--fork-session` 标志，它会在对话的副本中继续。两个进程仍然会处理相同的文件。

### 睡眠或网络中断后重新连接

如果您看到 `Can’t reach <host>, and automatic retries have stopped.`，请选择 **Retry**。如果 **Retry** 失败，请[检查 `ssh` 在终端中是否同样失败，并按照与您的结果对应的步骤操作](#try-an-ssh-connection-in-a-terminal)。

## SSH 在终端中可用但在 Claude Desktop 中不可用

以下 SSH 设置可能在终端中使用 `ssh` 时正常工作，但在 Claude Desktop 中仍然无法连接或表现不同：

* [Windows 上的 `ProxyJump`、SSH 证书或 Kerberos](#proxyjump-certificates-and-kerberos-on-windows)
* [macOS 或 Linux 上需要 shell 变量或 AWS 凭据的 `ProxyCommand`](#shell-variables-and-aws-credentials-in-a-proxycommand)
* [进入容器的 `RemoteCommand`](#sessions-in-a-container)
* [端口转发](#reach-a-port-on-the-remote-machine)
* [连接到其本地网络中其他设备的 macOS 远程机器](#no-route-to-host-on-a-macs-local-network)

如果您没有使用上述任何设置，请[获取 Desktop 的日志](#get-claude-desktops-logs)以排除连接故障。

### Windows 上的 `ProxyJump`、Kerberos 和主机密钥检查消息

如果您在 Windows 上看到以下消息之一，说明 Claude Desktop 正在使用其内置的 SSH 客户端进行连接，而不是 Microsoft 的 OpenSSH 客户端：

* `ProxyJump isn’t supported`，或 `<host> needs a jump host, which Claude can’t use here`
* `Kerberos isn’t supported`，或 `<host> needs Kerberos, which Claude can’t use here`
* `Host key can’t be checked`，或 `Claude can’t check <host>’s key here`

内置客户端还会忽略您 SSH 配置中的某些设置，例如 `CertificateFile` 设置。

要通过 Microsoft 的 OpenSSH 客户端进行连接，请按照以下步骤操作：

**1. 替换 Microsoft Store 安装**

如果您是从 Microsoft Store 安装的 Desktop，请使用 [Desktop 页面](https://code.claude.com/docs/zh-CN/desktop.md)上的下载按钮重新安装，以便 Desktop 可以使用 Microsoft 的 OpenSSH 客户端。

**2. 检查 OpenSSH 客户端的版本**

在 PowerShell 中运行 `ssh -V`。输出中需要包含 `OpenSSH_for_Windows_` 且版本为 9.4 或更高。

**3. 安装或更新客户端**

如果输出显示的是其他内容，请在 Windows 中添加 **OpenSSH Client** 可选功能并安装待处理的 Windows 更新，或者安装 [Microsoft 较新的 OpenSSH 构建版本](https://learn.microsoft.com/en-us/troubleshoot/windows-server/system-management-components/upgrade-in-box-openssh-to-latest-openssh-release)。

然后退出并重新打开 Desktop。

如果您再次看到同样的消息，并且您的 Windows 计算机由其他人管理，请将 [Desktop 的日志](#get-claude-desktops-logs)发送给对方。

### `Proxy program not found`，或仅在终端中可用的 `ProxyCommand`

在 macOS 和 Linux 上，`ProxyCommand` 可能在终端中正常工作，但在 Claude Desktop 中失败。它可能缺少某个环境变量，而您的登录 shell 在 Desktop 启动时不会导出该变量。请在 shell 启动文件（例如 `~/.zshrc`）中导出该变量，然后退出并重新打开 Desktop。

您可以通过以下方式修复 macOS 和 Linux 上的代理程序和 AWS CLI 错误：

* **`Proxy program not found`，或 `Install <host>’s proxy program, or fix its path`**：在 `ProxyCommand` 中给出程序的完整路径，或导出包含其所在文件夹的 `PATH`
* **AWS CLI 报告 `You must specify a region` 或 `Unable to locate credentials`**：如果您的 shell 导出了 `AWS_SESSION_TOKEN`、`AWS_SECURITY_TOKEN` 或 `AWS_CREDENTIAL_EXPIRATION`，`ProxyCommand` 将无法获取 shell 的 AWS 凭据、`AWS_REGION` 或 `AWS_PROFILE`。在 `ProxyCommand` 的 `aws` 命令中，使用 `--profile` 指定一个配置文件。`~/.aws/config` 中的该配置文件必须设置区域，并且能够在无需您输入的情况下获取凭据，例如通过 `credential_process`。

### 容器中的会话

要在未发布 SSH 端口的容器内运行会话，请使用 `ProxyCommand` 进行连接。如果您用于连接的 `~/.ssh/config` 条目使用 `RemoteCommand` 进入容器，会话将在 `ssh` 登录的机器上运行，而不是在容器中运行。

以下 `~/.ssh/config` 条目会为每个连接在容器中启动一个 SSH 服务器。请将 Docker 容器 `devbox`、其用户 `dev` 和机器 `build.example.com` 替换为您自己的值：

```text theme={null}
Host devbox-container
  User dev
  ProxyCommand ssh build.example.com docker exec -i devbox /usr/sbin/sshd -i
```

如果您为 `build.example.com` 设置的条目设置了 `RemoteCommand` 或 `RequestTTY`，请将两者都删除。之后，`ssh build.example.com` 会在该机器上打开 shell，而不是在容器中。

容器需要安装 OpenSSH 服务器，并且需要一个在镜像重建后仍然保留的主机密钥，同时 `ssh` 必须能够以容器用户（此处为 `dev`）身份登录且不提示您输入。在您计算机的终端中运行 `ssh devbox-container`。修复它报告的问题，然后再次运行，直到它无需提示即可在容器中打开 shell：

* **`ssh` 报告 `Cannot execute command-line and remote command.` 或 `Bad packet length`**：您为 `build.example.com` 设置的条目仍然设置了 `RemoteCommand` 或 `RequestTTY`
* **`ssh` 报告 `Connection closed by UNKNOWN port 65535`**：要测试容器的 SSH 服务器设置，请在同一终端中运行 `ssh build.example.com docker exec devbox /usr/sbin/sshd -t`。
  * 如果它打印 `Missing privilege separation directory: /run/sshd`，请在容器中创建该文件夹。
  * 如果它打印 `no hostkeys available` 且容器中有主机密钥，请在此命令和条目中的 `exec` 之后添加 `-u root`。

然后在 **SSH host** 字段中输入 `devbox-container`。

### 访问远程机器上的端口

要在浏览器中打开远程机器上的开发服务器，请在您计算机的终端中转发其端口。Claude Desktop 在其与远程机器的连接上不启用端口转发。

此示例转发一台通过 `ssh devbox` 访问的远程机器上的 3000 端口：

```bash theme={null}
ssh -N -L 3000:localhost:3000 devbox
```

连接后，该命令不会打印任何内容。让它保持运行，然后打开 `http://localhost:3000`。如果您需要指定 SSH 端口或密钥才能连接到远程机器，请使用 `-p` 传递端口，或使用 `-i` 传递密钥。如果 `ssh` 打印 `open failed: administratively prohibited`，请让该机器的管理员在 `sshd_config` 中启用 `AllowTcpForwarding`。

### Mac 本地网络上的 `No route to host`

在 macOS 远程机器上，macOS 可能会阻止您的会话访问该 Mac 的本地网络。此时，连接到该网络上其他设备的命令会失败并报告 `No route to host`，即使它在终端中通过 `ssh` 可以正常工作。

要让会话能够访问该网络，请让该 Mac 的管理员[将该网络添加到 Mac 允许的本地网络中](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy)，然后重新启动该 Mac。之后，该 Mac 上的所有程序都可以访问该网络。此设置需要 macOS 15.5 或更高版本。

## API、代理和证书错误

如果您的 Linux 远程机器需要代理或 CA 证书，并且您看到以下消息之一，请在该机器上的 `~/.claude/settings.json` 中设置[代理和 CA 变量](https://code.claude.com/docs/zh-CN/network-config.md)：

* `The connection from <host> to the API failed`
* `Claude Code on <host> couldn’t verify the API connection’s certificate`

SSH 会话启动时可能不带有您在以下文件中设置的代理和 CA 变量：

* `/etc/profile`
* `~/.profile`
* `~/.bash_profile`
* `~/.zprofile`
* `~/.zshrc`

添加变量时，请保留 `settings.json` 中已有的所有键。

此示例设置了一个代理和一个 [CA 证书文件](https://code.claude.com/docs/zh-CN/network-config.md#custom-ca-certificates)：

```json theme={null}
{
  "env": {
    "HTTPS_PROXY": "http://proxy.example.com:8080",
    "NODE_EXTRA_CA_CERTS": "/etc/ssl/certs/example-ca.pem"
  }
}
```

然后将您的消息重新发送给 Claude。如果仍然失败，请启动一个新会话。如果新会话也失败，请检查是否有[其他文件设置了代理或 CA 变量](#change-a-variable-that-the-remote-machine-sets-elsewhere)。

### 更改在 `settings.json` 之外设置的代理或 CA 变量

在您[将变量添加到 `settings.json`](#api-proxy-and-certificate-errors) 之后，会话仍可能失败，或显示 `The proxy setting isn’t a valid URL`。这时，您的 Linux 远程机器上可能有另一个文件设置了同一个变量。该文件中的值可能[优先于](https://code.claude.com/docs/zh-CN/settings-reference.md#how-env-values-interact-with-your-shell) `settings.json` 中的值。要更改该文件中的值，请按照以下步骤操作：

**1. 列出远程机器的环境变量**

在您计算机的终端中运行 `ssh devbox env`，并将 `devbox` 替换为您自己的主机。

**2. 更改变量**

如果输出显示了代理或 CA 变量，请在设置它的文件中进行更改，例如远程机器上的 `~/.zshenv`、`/etc/environment` 或 `~/.bashrc`。

**3. 停止 Desktop 的辅助程序，以便会话获取新值**

此步骤会中断您正在运行的任务。退出 Desktop，并结束 Desktop 在远程机器上运行的辅助程序的进程，方法与[删除它的步骤](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#remove-desktops-helper-and-claude-code-for-one-user)相同。在删除 `~/.claude/remote/` 文件夹的步骤之前停止。

## 缺失或等待登录的 MCP 服务器

如果 `claude_desktop_config.json` 中的某个 MCP 服务器在 SSH 会话中缺失或无法启动，请在输入框中输入 `/mcp` 以打开 **MCP servers** 对话框。在对话框中选择该服务器并阅读其状态栏以了解原因。

### 登录 SSH 主机上的 MCP 服务器

要登录状态栏显示为 `Needs a browser sign-in on <host>.` 的 MCP 服务器，请从远程机器上的终端获取该服务器的登录链接。然后在您计算机上的浏览器中打开该链接。

以下步骤适用于 Linux 远程机器，以及在您计算机的 `claude_desktop_config.json` 中其条目运行 [`mcp-remote`](https://www.npmjs.com/package/mcp-remote) 且没有 `env` 块的 MCP 服务器：

**1. 停止服务器的 mcp-remote 进程**

在远程机器上的终端中，列出您的 `mcp-remote` 进程：

```bash theme={null}
pgrep -u "$(id -un)" -af '^[^ ]*node [^ ]*/mcp-remote '
```

如果有任何行包含您服务器的 URL，请使用这些行开头的 PID 运行 `kill`。

**2. 运行服务器的命令**

在同一终端中，运行 `claude_desktop_config.json` 中您服务器的命令（如下例所示），并让它保持运行：

```bash theme={null}
npx mcp-remote https://mcp.example.com/mcp
```

**3. 批准登录**

在您计算机的浏览器中，打开 `Please authorize this client by visiting:` 下方打印的链接并批准登录。当浏览器重定向到 `http://localhost:` URL 时，复制完整 URL，并忽略任何页面加载错误。

**4. 将 localhost URL 发送给 mcp-remote**

在远程机器上的第二个终端中运行此命令（它不会显示提示符），然后粘贴 `http://localhost:` URL 并按 **Enter**：

```bash theme={null}
read -r url && printf 'url = "%s"\n' "$url" | curl --noproxy localhost -K -
```

输出中包含 `Authorization successful!`。

**5. 重新连接服务器**

在第一个终端中按 `Ctrl+C`。然后在 Desktop 的输入框中输入 `/mcp`，并在该服务器所在行中选择 **Reconnect**。

## 在 SSH 会话中不运行的插件 hook

当 Claude Desktop 将插件复制到远程机器时，可能会省略该插件的 [hook](https://code.claude.com/docs/zh-CN/hooks.md)，这些 hook 不会在 SSH 会话中运行。例如，当您的计算机或远程机器运行 Windows 时，Desktop 会省略它们。

> [!WARNING]
>
> 如果您的组织依赖 hook 来阻止操作，请让您的管理员[在远程机器上定义该 hook](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#define-a-guardrail-hook)。

您可以通过以下方式让插件的 hook 运行：

* **您看到 `<plugin> runs without its hooks on <host>` 并附有需要执行的步骤**：按照该步骤操作，然后启动新会话
* **您看到 `A hook of the "<plugin>" plugin gave no usable answer`**：在远程机器上安装该 hook 命令所调用的程序，例如 `python3` 或 `jq`
* **该插件来自您的组织**：请您组织的管理员[在远程机器上定义该 hook](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#define-a-guardrail-hook)
* **任何其他插件（除非您的组织依赖其 hook 来阻止操作）**：[在远程机器上安装该插件](#install-a-plugin-on-the-remote-machine)。如果您的组织[限制了 hook](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#restrict-hooks-in-ssh-sessions)，请改为让您的管理员[将该 hook 添加到托管设置](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md#define-a-guardrail-hook)。

### 在远程机器上安装插件

要在 SSH 会话中运行插件的 hook，请在远程机器上的终端中，从您在计算机上使用的插件市场[安装该插件](https://code.claude.com/docs/zh-CN/plugins/install.md#install-a-plugin)。如果终端找不到 `claude` 命令，请先在该机器上[安装 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#install-claude-code)，因为 Desktop 在那里安装的 Claude Code 不在您的 `PATH` 中。然后启动新会话，并检查该 hook 是否运行。

## 获取 Claude Desktop 的日志

要获取 `ssh.log`（Desktop 的 SSH 连接记录），请打开 **Help > Troubleshooting**，然后选择适用于您系统的项：

* **macOS**：**Show Logs in Finder**
* **Windows**：**Show Logs in File Explorer**
* **Linux**：**Show Logs in File Manager**

Desktop 会将其日志的 zip 文件保存到您的 Downloads 文件夹中。

> [!WARNING]
>
> 在发送这些文件之前，请先检查其内容，因为其中可能包含您环境中的名称和其他详细信息。

将该 zip 文件发送给远程机器的管理者，并告知对方是哪台主机在何时失败，因为日志中可能不会指明主机。如果您自己管理该机器，请参阅[仍然遇到问题？](https://code.claude.com/docs/zh-CN/desktop.md#still-stuck)。

## 相关资源

* [Claude Desktop 中的 SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh.md)
* [为您的组织管理 SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh-admin.md)
* [使用第三方提供商的 SSH 会话](https://claude.com/docs/third-party/claude-desktop/ssh-remote-sessions)
