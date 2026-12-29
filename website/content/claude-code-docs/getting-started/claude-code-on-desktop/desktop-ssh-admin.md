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

# 管理组织的 SSH 会话

> 限制 Claude Desktop 通过 SSH 连接的主机，为团队提供已保存的 SSH 连接，并查看 Desktop 在远程机器上安装和运行的内容。

Claude Desktop 的 [SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh.md)会在远程机器上运行 Claude Code。要控制这些会话，请使用 Claude Code 的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)。

在用户的计算机上部署托管设置，以[限制会话的运行位置](#limit-where-sessions-run)。要[强制执行 hook](#enforce-hooks-in-ssh-sessions)，请在远程机器上部署托管设置。

> [!NOTE]
>
> 本页中针对用户计算机的步骤适用于使用 Claude 账户登录 Desktop 的用户。使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)时，SSH 会话默认关闭，而设置 `sshHostAllowlist` 键可以将其开启。在部署任何设置键之前，请阅读[第三方 SSH 指南](https://claude.com/docs/third-party/claude-desktop/ssh-remote-sessions)。

## 限制 Claude Desktop 运行会话的位置

要控制 Claude Desktop 在何处运行 Claude Code 会话，请将以下一个或两个[托管设置](#where-the-settings-go)键部署到每位用户的计算机上：

* **将 SSH 会话限制为已批准的主机**：[`sshHostAllowlist`](https://code.claude.com/docs/zh-CN/settings-reference#sshhostallowlist) 键
* **关闭本地会话**：[`disableDesktopLocalSessions`](https://code.claude.com/docs/zh-CN/settings-reference#disabledesktoplocalsessions) 键

### SSH 设置的存放位置

要应用 `sshConfigs`、`sshHostAllowlist` 和 `disableDesktopLocalSessions` 设置键，请将它们放入每位用户计算机上 Claude Code 的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)中。如果计算机上有 Claude Code 的移动设备管理 (MDM) 策略，请使用该策略。该策略在 macOS 上是 `com.anthropic.claudecode` 托管偏好设置域，在 Windows 上是 `HKLM\SOFTWARE\Policies\ClaudeCode` 注册表项。

如果计算机上没有 Claude Code 的 MDM 策略，请使用托管设置文件，例如 macOS 上的 `/Library/Application Support/ClaudeCode/managed-settings.json`。

以下部署情况会影响这些键的设置位置：

* **同一台计算机上同时有 MDM 策略和文件**：如果您在 MDM 策略中设置了任何[策略键](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)，Claude Desktop 默认会忽略托管设置文件中的 SSH 设置键，因此请在策略中设置它们
* **服务器托管设置**：如果您下发[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)，请在其中以及每台计算机上都设置这些键
* **Desktop 的设备管理策略**：不要将这些键放入 Desktop 的[设备管理策略](https://code.claude.com/docs/zh-CN/desktop.md#device-management-policies)中，该策略与 Claude Code 的 MDM 策略是分开的。使用 Claude 账户时，Desktop 会忽略其中的这些键。

### 为团队提供已保存的 SSH 连接

要为每位用户提供一个已保存的 SSH 连接，请在[托管设置](#where-the-settings-go)的 `sshConfigs` 键中添加一个条目。

以下示例添加了一个连接：

```json managed-settings.json theme={null}
{
  "sshConfigs": [
    {
      "id": "shared-dev-vm",
      "name": "Shared Dev VM",
      "sshHost": "dev.example.com"
    }
  ]
}
```

如果您为 `sshHost` 值添加 `user@` 前缀，Claude Desktop 会以该用户名登录。否则，Desktop 会以每位用户 `~/.ssh/config` 中该主机的 `User` 值登录，若没有该值，则以其本地用户名登录。

部署连接并不会将用户限制为只能使用这些连接，因为用户可以在自己的 `~/.claude/settings.json` 文件中添加 `sshConfigs` 条目。要限制 Desktop 可连接的主机，请[限制主机](#restrict-hosts-or-turn-ssh-sessions-off)。

### 限制主机或关闭 SSH 会话

要将 Claude Desktop 的 SSH 会话限制为已批准的主机，请在[托管设置](#where-the-settings-go)的 `sshHostAllowlist` 键中列出主机名模式。之后，如果 `ssh -G` 为某个主机输出的 `hostname` 与所有模式都不匹配，Desktop 就会拒绝连接该主机。Desktop 检查的[跳板主机](#allow-jump-hosts)也必须与某个模式匹配。

以下示例允许 `devboxes.example.com`、其子域以及主机 `bastion.example.com`：

```json managed-settings.json theme={null}
{
  "sshHostAllowlist": ["*.devboxes.example.com", "bastion.example.com"]
}
```

要关闭 SSH 会话，请在每个[托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中将 `sshHostAllowlist` 键设置为空数组 `[]`。

> [!WARNING]
>
> 如果您只在服务器托管设置中设置该列表，那么在 Desktop 尚未获取您组织的设置时，它可能允许连接任何主机，因此请在每台计算机上设置相同的列表。请参阅[适用哪些 SSH 主机允许列表](https://code.claude.com/docs/zh-CN/desktop.md#which-ssh-host-allowlists-apply)。

该列表管控的是 Desktop 连接哪些主机，而不是网络出站流量。如果您需要硬性边界，请将其与组织的网络或零信任控制措施结合使用。

用户仍可通过以下方式访问其他主机，例如：

* **其他 Claude Code 使用入口**：Claude Code CLI 和 IDE 扩展不会读取该键
* **会话中的命令**：该键不会限制 Claude 通过 Bash 工具运行的 `ssh` 命令
* **`ProxyCommand` 设置**：当您允许某个名称时，也就允许了用户 SSH 配置中该名称的 `Host` 条目里 `ProxyCommand` 设置所连接的任何目标

### 允许跳板主机

如果 Claude Desktop v3.1623.0 或更高版本上的会话因跳板主机不在 `sshHostAllowlist` 中而失败，会话错误详细信息中的 `SSH host` 就是需要添加的主机名：

```text theme={null}
SSH host "bastion.example.com" is not allowed by your organization's managed settings. It is a jump host on the way to "devbox".
```

在您设置了列表的每个[托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中，将该主机名（本例中为 `bastion.example.com`）添加到 `sshHostAllowlist`。如果缺少多个跳板主机，错误一次只会列出一个。然后让用户退出并重新打开 Desktop。

> [!WARNING]
>
> 条目无法限定为仅用作跳板主机，因此用户也可以在您列出的任何主机上启动会话。只列出您同样允许用户在其上运行会话的跳板主机。

### 关闭本地会话

本地会话在用户的计算机上运行 Claude Code。要关闭它们，请在[托管设置](#where-the-settings-go)中将 `disableDesktopLocalSessions` 键设置为 JSON 布尔值 `true`。之后，Claude Desktop 也会拒绝连回用户计算机的 SSH 连接。该键需要 Claude Desktop v1.37937.0 或更高版本。

以下示例关闭了本地会话，添加了一个连接，并将 SSH 会话限制为该连接的主机：

```json managed-settings.json theme={null}
{
  "disableDesktopLocalSessions": true,
  "sshConfigs": [
    {
      "id": "shared-dev-vm",
      "name": "Shared Dev VM",
      "sshHost": "dev.example.com"
    }
  ],
  "sshHostAllowlist": ["dev.example.com"]
}
```

`disableDesktopLocalSessions` 键不影响以下内容：

* **CLI**：`disableDesktopLocalSessions` 键不会阻止用户在自己的计算机上运行 Claude Code CLI
* **Cowork**：该键不适用于 [Cowork](https://claude.com/docs/cowork/overview) 会话或 Cowork 定时任务
* **云端会话**：要关闭云端会话，请使用 [Admin console 控制项](https://code.claude.com/docs/zh-CN/desktop.md#admin-console-controls)下的 **Cloud sessions** 设置

### 检查 SSH 设置是否已生效

要检查 SSH 设置键是否已生效，请在您[部署了这些键](#where-the-settings-go)的计算机上，查看它们在 Claude Desktop 环境选择器中的效果：

**1. 打开环境选择器**

重启 Desktop，然后在 **Code** 标签页中打开[环境选择器](https://code.claude.com/docs/zh-CN/desktop.md#start-a-session)。

**2. 查看选择器显示的内容**

已生效的设置会产生以下效果：

* **已部署的 SSH 连接**：其名称显示在 **SSH** 或 **Other machines** 下。如果没有显示，请展开 **SSH**、**More** 或 `Show <count> more` 行。
* **`disableDesktopLocalSessions` 设置为 `true`**：您正在测试的计算机显示为灰色或未列出
* **`sshHostAllowlist` 设置为 `[]`**：未列出任何已保存的连接，且 **Add SSH connection** 消失

**3. 尝试连接不在 SSH 主机允许列表中的主机**

如果您部署了非空的允许列表，请使用不在列表中的主机名（例如 `other.example.com`）[添加一个 SSH 连接](https://code.claude.com/docs/zh-CN/desktop-ssh.md#connect-to-a-remote-machine-and-start-a-session)，然后选择 **Test connection**。如果允许列表已生效，您会看到 `Connection failed: Blocked by policy`。

如果某个设置键未生效，请检查[您放置它的位置](#where-the-settings-go)。对于托管设置文件，请检查它是否为有效的 JSON，以及每位用户的账户是否都能读取它。

## 查看 Claude Desktop 在远程机器上安装和运行的内容

默认情况下，对于 Desktop 登录远程机器时所用的每个用户，Claude Desktop 会在 `~/.claude/remote/` 中安装 Claude Code 和一个辅助程序（在 Linux 和 macOS 上为 `server`）。两者都以该用户身份运行，安装和启动它们都不需要 `sudo`。

### 远程机器上的文件、进程、端口和 SSH 用户账户

在 Linux 或 macOS 上，Claude Desktop SSH 会话会使用 Desktop 所登录用户主目录中的路径，包括以下路径：

| 路径 | 内容 |
| - | - |
| `~/.claude/remote/srv/` | 辅助程序 `server`，每个版本一个文件夹 |
| `~/.claude/remote/ccd-cli/` | Claude Code，每个版本一个文件 |
| `~/.claude/remote/run/` | 辅助程序的套接字和日志，以及 Desktop 向辅助程序出示的令牌 |
| `~/.claude/remote/plugins/` | [Claude Desktop 复制的插件、skill 和 MCP 服务器值](#plugins-and-skills-that-desktop-copies) |
| `~/.claude/uploads/` | 消息附件 |
| `~/.claude/` 和 `~/.claude.json` | Claude Code 的数据，例如会话记录 |

Claude Code 及其启动的程序也可能写入其他位置，例如将临时文件写入 `~/.ccd/t/`。

用户账户、端口、套接字和登录的工作方式如下：

* **用户**：在远程机器上，检查 Desktop 所登录用户的权限，包括其 `sudo` 规则
* **端口**：辅助程序不监听任何网络端口，但 Claude Code 及其启动的程序可能会监听
* **套接字**：Desktop 通过用户的 SSH 连接，经由 `~/.claude/remote/run/` 下的 Unix 套接字 `rpc.sock` 访问辅助程序。除 root 外，Linux 或 macOS 机器上的其他用户无法连接该套接字，因为其模式为 600，且所在文件夹的模式为 700。
* **登录**：除非您的组织在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)上运行 Desktop，否则 Desktop 会为使用 Desktop 的人在远程机器上登录 Claude Code。请参阅 [SSH 会话的 Claude Code 登录时长与人员离职处理](#ssh-sign-in-length-and-offboarding)。

#### Claude Desktop 在远程机器上的进程何时停止

在 Linux 或 macOS 远程机器上，Claude Code 及其所运行于其下的 Desktop 辅助进程在 Desktop 断开连接或退出后仍可继续运行。如果 Desktop 30 天内未连接，辅助程序会停止，并结束其下的所有 Claude Code 进程。

这些进程可能更早结束，例如：

* **注销时**：在 Linux 远程机器上，如果 systemd-logind 的 `KillUserProcesses` 设置为 `yes` 且适用于该用户，则 SSH 连接关闭时该用户的进程会结束。要让任务在那里继续运行，请将该用户排除在外，例如使用 `KillExcludeUsers` 设置。
* **经过您设定的时间后**：在 Linux 远程机器上，您可以[限制进程在无连接状态下运行的时长](https://claude.com/docs/third-party/claude-desktop/ssh-disconnects#limit-how-long-engines-run-with-no-connection)。链接的指南面向第三方提供商，但该限制同样适用于 Claude 账户。
* **用户归档会话时**：会话的 Claude Code 进程在任务完成后仍会继续运行。要结束它，请让用户在 Desktop 连接到远程机器时[归档该会话](https://code.claude.com/docs/zh-CN/desktop.md#archive-a-session)。
* **当您将该机器从您的 [`sshHostAllowlist`](#restrict-hosts-or-turn-ssh-sessions-off) 中移除时**：如果 Claude Desktop v3.6556.0 或更高版本在读取新列表时仍连接到该机器，它会尝试结束该用户在那里的会话。Desktop 可能需要半小时或更长时间才能读取到变更。

要停止仍在继续运行的会话，请[结束机器上残留的所有进程](#remove-desktops-helper-and-claude-code-for-one-user)。

#### 为某个用户删除 Claude Desktop 安装的程序

要为某个用户从 Linux 或 macOS 远程机器上删除 Claude Code 本身以及 Desktop 的辅助程序（`server` 进程），请按以下步骤操作：

**1. 退出 Desktop**

在该用户用于连接的每台计算机上退出 Desktop。Desktop 下次连接时会重新安装这两个程序，而且它可能会自行重新连接。

**2. 列出 Claude Code 和辅助程序进程**

以该用户身份登录远程机器，然后运行 `pgrep -fl "$HOME/.claude/remote/"`。要在输出中找到每个 Claude Code 进程，在 macOS 上查找 `ccd-cli/` 下的路径，在 Linux 上查找类似 `2.1.321-3fb3e65` 的版本号。

**3. 先结束 Claude Code**

使用每个 Claude Code 进程的 PID 运行 `kill`，并重复运行 `pgrep` 命令，直到输出中不再显示 Claude Code 进程。如果您先结束 `server` 进程，Claude Code 正在运行的命令可能会继续运行。

**4. 结束辅助程序**

使用每个 `server` 进程的 PID 运行 `kill`。

**5. 结束 Claude Code 留在后台的程序**

Claude Code 留在后台的程序不会出现在 `pgrep` 输出中。使用 `ps -u "$(id -un)" -f` 查找它们，并结束您确认由 Claude Code 启动的程序。

**6. 删除已安装的文件**

删除 `~/.claude/remote/`。如需同时删除 `~/.claude/` 中 Claude Code 的数据，请参阅[删除配置文件](https://code.claude.com/docs/zh-CN/setup.md#remove-configuration-files)。

### SSH 会话的 Claude Code 登录时长与人员离职处理

使用 Claude 账户时，Claude Desktop 可以在远程机器上为 Claude Code 保持登录最长 30 天，如果[您组织的会话时长](#shorten-the-session-length)更短，则以其为准。SSH 会话也可以使用 Desktop Code 标签页的单独登录运行，该登录最长持续 30 天，不受组织会话时长影响。

并非所有套餐和组织都能获得远程机器登录功能，而且您无法列出哪些成员拥有该功能，因此请按每次登录最长持续 30 天进行规划。没有任何设置能够只关闭远程机器上的 Claude Code 登录。每位成员都可以在 claude.ai 的 **Settings > Account** 下退出自己的登录，其中 Desktop 的登录名为 **Claude desktop app**。

> [!WARNING]
>
> 登录凭据保存在远程机器上，因此管理该机器的人或在该机器上共用该用户登录账户的人都可以读取它。请为每个人在远程机器上提供各自的账户。

#### 缩短组织登录的会话时长

要缩短组织的会话时长，请在 [**Organization settings > Organization and access**](https://claude.ai/admin-settings/organization) 的 **Security** 下设置 **Shortened session length**，不过这不会缩短 Desktop Code 标签页的登录时长。该设置限制的是新的登录，因此已有的登录可能仍保持其完整时长。要结束已有的登录，请[让该成员退出登录](#end-a-members-sign-ins)。

#### 结束成员的登录

要结束某位成员在您组织中的所有登录（包括远程机器上的登录），请执行以下操作之一：

* **让成员退出登录**：在 claude.ai 的 [**Organization settings > Members**](https://claude.ai/admin-settings/members) 下，打开该成员所在行的菜单并选择 **Sign out everywhere**。其成员身份保持不变。
* **移除成员**：要办理人员离职，请在 **Members** 页面上移除该成员
* **通过 SCIM 移除成员**：如果您的身份提供商通过 [SCIM](https://claude.com/resources/tutorials/claude-enterprise-administrator-guide) 管理成员身份，请改为在身份提供商中移除。删除或停用该成员，或将其从映射到角色的每个组中移出。

被移除成员的登录通常会在几分钟内结束。使用 SCIM 时，这几分钟从身份提供商发送变更后开始计算。

移除后，请在 **Members** 页面上确认该成员已不在列表中。如果其电子邮件地址之前在身份提供商中被更改过，也请查找之前的地址。

要完成仍在列表中的成员的离职处理，请按以下步骤操作：

**1. 让该成员退出登录**

在其所在行的菜单中选择 **Sign out everywhere** 以结束其登录。

**2. 同步目录**

如果您使用 SCIM，请让一位 Owner 在 **Members** 页面的 **Directory sync** 下选择 **Check for updates**，然后在对话框中选择 **Sync**。

**3. 再次查找该成员**

在所有同步完成后，再次查看 **Members** 页面。如果该成员仍在列表中，请[联系 Anthropic 支持团队](https://support.claude.com/en/articles/9015913-how-to-get-support)。

### Claude Desktop 复制的插件、skill 和 MCP 服务器值

Claude Desktop 会将用户已启用的大部分[用户作用域](https://code.claude.com/docs/zh-CN/plugins/install.md#choose-an-install-scope)插件，以及其 [Claude 账户中已启用的大部分插件和 skill](https://code.claude.com/docs/zh-CN/desktop-ssh.md#plugins-connectors-and-mcp-servers-from-desktop)，复制到远程机器上的 `~/.claude/remote/plugins/`。它会在每个 SSH 会话启动时进行复制。Desktop 不会对副本进行脱敏，因此被复制文件（例如插件的 `.mcp.json`）中的密钥也会被一并复制。

Desktop 还会将 [`claude_desktop_config.json`](https://code.claude.com/docs/zh-CN/desktop-ssh#plugins-connectors-and-mcp-servers-from-desktop) 中每个 MCP 服务器的参数及其以 `MCP_` 开头的环境变量原样发送到远程机器。请勿在其中放入密钥，除非您信任远程机器可以持有这些密钥。

### Agent、端口和 X11 转发

在连接远程机器时，无论用户的 SSH 配置如何设置，Claude Desktop 都会关闭 `ForwardAgent`、`ForwardX11`、`LocalForward`、`RemoteForward`、`DynamicForward`、`Tunnel` 和 `GSSAPIDelegateCredentials` 设置。Claude Desktop v4.16336.0 或更高版本在[终端](https://code.claude.com/docs/zh-CN/desktop.md#run-commands-in-the-terminal)中以及对于[以 `!` 开头的命令](https://code.claude.com/docs/zh-CN/interactive-mode#shell-mode-with-prefix)也会关闭这些设置。

部分或全部转发遵循用户 SSH 配置的情况包括：

* **跳板主机**：在连接经过的机器上，Desktop 会遵循 `GSSAPIDelegateCredentials` 设置。除非您希望在跳板主机上启用该设置，否则请为跳板主机移除该设置。
* **运行 `ssh` 的 `ProxyCommand`**：该 `ssh` 可以转发用户 SSH 配置中为其所登录主机设置的内容。如果您不希望如此，请移除该主机的相关设置。
* **共享连接，即 `ControlMaster` 配合 `ControlPath`**：在 macOS 或 Linux 上，加入用户共享 `ssh` 连接的终端或 `!` 命令会保留该连接所转发的内容。要结束这种转发，请从用户计算机上的 SSH 配置中移除为该连接的主机开启转发的设置。然后运行 `ssh -O exit <host>`，这会关闭共享连接以及使用它的所有内容。

### 查看谁进行了连接

要了解谁连接了远程机器，请阅读该机器上 SSH 服务器的日志，其中来自 Claude Desktop 的登录与来自终端的登录看起来相同。

当任务仍在拒绝该用户密钥的机器上运行时，Desktop 会不断尝试登录。每次尝试都会在服务器日志中记录为一次失败的登录。

如果 SSH 服务器的日志中显示有在登录之前就关闭的连接，这些连接可能是 Desktop 对 SSH 端口进行的测试。Desktop 会打开一个到该端口的连接，然后在不发送任何内容的情况下将其关闭。

### 记录会话读取或写入了哪些文件

要记录会话读取或写入了哪些文件，请在远程机器本身上审计文件访问，例如在 Linux 上使用 `auditd`。SSH 服务器的 SFTP 日志会遗漏未经过服务器 SFTP 服务的文件，例如：

* Claude Code 直接在机器上读取和编辑的文件
* Claude Desktop 读取、保存和传输的部分文件

在服务器 SFTP 服务之外进行的文件访问会绕过 `Subsystem sftp` 选项，例如用于只读访问的 `-R`。

### Windows 远程机器

在 Windows 远程机器上，请使用 Microsoft 的 OpenSSH Server。SSH 服务器启动的 shell 可以是 `cmd.exe`、Windows PowerShell 5.1 或 Git Bash。

Claude Code 以及 Claude Desktop 默认随其一起安装的[辅助程序](#what-claude-desktop-puts-on-a-remote-machine)在 Windows 上的工作方式与在 Linux 或 macOS 远程机器上不同，包括以下方面：

| 方面 | 在 Windows 远程机器上 |
| - | - |
| 沙箱 | Claude Code 在原生 Windows 上运行，在那里它会在[无沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)的情况下运行命令 |
| Desktop 断开连接期间的任务 | 使用 Microsoft 的 OpenSSH Server 9.5 时，以及使用任何其他允许程序在启动它的连接关闭后继续存在的 SSH 服务器时，任务会继续运行 |
| 需要检查的残留进程 | 会话结束后，请检查机器上由 Claude Code 启动的程序，因为它们可能会继续运行。`~/.claude/remote/` 中的辅助程序不会自行停止。 |

## 拒绝未加载服务器托管设置的 SSH 会话

要拒绝未加载您[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)的 SSH 会话，请在每台远程机器的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)中设置两个键。如果机器上有 Claude Code MDM 策略，请使用该策略，否则使用其托管设置文件。如果您是首次为该机器添加托管设置，请参阅[它们如何影响来自 Desktop 自身策略的限制](#enforce-hooks-in-ssh-sessions)。

这些键会在以下情况下拒绝会话：

* **Claude Code 无法获取您的设置**：将 [`forceRemoteSettingsRefresh`](https://code.claude.com/docs/zh-CN/settings-reference#forceremotesettingsrefresh) 设置为 `true`。如果机器需要代理，请先[为 Claude Code 设置代理](https://code.claude.com/docs/zh-CN/network-config.md)，否则在该机器上无法启动任何会话。
* **会话使用其他提供商，例如 Amazon Bedrock**：将 [`allowedProviders`](https://code.claude.com/docs/zh-CN/settings-reference#allowedproviders) 设置为 `["anthropic"]`，因为这些会话不会获取您的设置

当有人在该机器的终端中运行 Claude Code 时，这些键同样适用。如果会话使用的[凭据不会获取您的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md#platform-availability)，会话仍可启动。

## 在 SSH 会话中强制执行 hook

请在远程机器（而非用户计算机）的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)中为 SSH 会话设置 [hook](https://code.claude.com/docs/zh-CN/hooks.md) 策略，因为 SSH 会话中的 Claude Code 读取的是该机器的托管设置。

以下条件会改变 Claude Code 在远程机器上应用哪些托管设置，以及来自 [Claude Desktop 自身策略](https://code.claude.com/docs/zh-CN/desktop.md#device-management-policies)的哪些限制在该机器上生效，而且一台机器可能同时满足这两个条件：

* **[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)，或机器上 Claude Code 的 [MDM 策略](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)**：默认情况下，Claude Code 使用[设置了策略键的最高优先级托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)，并忽略其他来源。几乎任何设置键都算作策略键，因此服务器托管设置中只要有一项偏好设置，Claude Code 就会跳过该机器的托管设置文件或 MDM 策略。

  要让 Claude Code 应用每个托管来源，请在您部署的最高优先级来源中将 [`managedSourcesBehavior`](https://code.claude.com/docs/zh-CN/settings-reference#managedsourcesbehavior) 设置为 `"merge"`。机器上的文件无法自行选择与其上级来源合并。如果机器上有 MDM 策略，也请在其中设置该键，因为会话可能在没有您服务器托管设置的情况下运行。[组合所有托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#compose-every-managed-source)说明了何时可以安全地合并。
* **机器本身尚无托管设置文件或 MDM 策略**：要让 Desktop 的限制保持生效，请在您添加到该机器的托管设置中将 [`parentSettingsBehavior`](https://code.claude.com/docs/zh-CN/settings-reference#parentsettingsbehavior) 键设置为 `"merge"`。如果没有该设置，来自 [Desktop 自身策略](https://code.claude.com/docs/zh-CN/desktop.md#device-management-policies)的限制可能会在 Claude Code 中不再生效。

  如果您还下发了服务器托管设置，那么在服务器托管设置所管控的会话中，Claude Code 只会从服务器托管设置读取 `parentSettingsBehavior` 键。要让 Desktop 的限制在这些会话中也生效，请按照[允许嵌入宿主添加策略](https://code.claude.com/docs/zh-CN/managed-settings.md#let-an-embedding-host-add-policy)进行操作，其中说明了该键还会放行哪些内容。

### 限制 hook

要只运行您组织部署的 hook，请在远程机器的托管设置中将 [`allowManagedHooksOnly`](https://code.claude.com/docs/zh-CN/settings-reference#allowmanagedhooksonly) 键设置为 `true`。然后启动一个新会话。

### 定义在远程机器上阻止操作的插件 hook

要让插件的 hook 在 SSH 会话中阻止操作，请在每台远程机器的托管设置中定义它，因为 Claude Desktop 在将插件复制到远程机器时会[省略某些插件的 hook](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#plugin-hooks-in-ssh-sessions)。

> [!WARNING]
>
> 以下任何步骤都无法使 hook 防篡改。它在每位用户自己的登录下运行，因此用户可以绕过它，Claude 在被允许修改该用户文件的情况下也可以绕过它。如需用户无法解除的限制，请使用机器自身的账户和权限。

要将插件的 hook 复制到托管设置中并进行测试，请按以下步骤操作：

**1. 复制脚本和 hook**

将 hook 运行的脚本及其读取的文件从插件复制到远程机器上的某个文件夹。从插件的 `hooks/hooks.json` 文件中复制 hook。

**2. 设置脚本文件夹的权限**

为 hook 所适用的每位用户授予读取该文件夹和运行脚本的权限。只允许管理员写入该文件夹、其内容或其上级文件夹。

**3. 安装程序并使用其完整路径**

安装脚本调用的程序，例如 `python3` 或 `jq`。在脚本、脚本首行以及 hook 的命令中，使用位于用户文件夹之外的完整路径来指定每个程序。

**4. 将密钥移至文件**

将每个密钥（例如令牌）从脚本和 hook 中移出，因为机器的其他用户可以读取它们。让脚本从一个只有 hook 所适用的人员才能读取的文件中读取密钥。

Claude 以这些人员的身份运行，因此它也能读取该文件：请使用您愿意交给这些人员和 Claude 的密钥。

**5. 替换插件的路径和选项变量**

在脚本和您复制的 hook 中替换插件的[变量](https://code.claude.com/docs/zh-CN/plugins/components.md#environment-quoting-and-matching-mcp-tools)，因为设置中的 hook 无法获取这些变量：

* **`CLAUDE_PLUGIN_ROOT`**：使用新文件夹的路径
* **`CLAUDE_PLUGIN_OPTION_<KEY>`，或 hook 中的 `${user_config.<key>}`**：使用该选项的值，除非它是密钥。对于值为密钥的选项，请从 hook 中移除每个包含它的参数，并让脚本从存放密钥的文件中读取它。

**6. 替换插件的数据文件夹**

在 hook 中，移除每个包含 `${CLAUDE_PLUGIN_DATA}` 的参数。让脚本在 `$HOME` 中创建一个文件夹，并用它代替该变量或该参数。不要让 hook 的决策依赖于该文件夹中的文件，因为用户可以修改它们。

**7. 检查托管设置的组合方式**

为 hook 选择托管设置文件或 Claude Code MDM 策略，并根据[在 SSH 会话中强制执行 hook](#enforce-hooks-in-ssh-sessions) 确认 Claude Code 会应用它。

不要在[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中定义该 hook，因为服务器托管设置也会应用于缺少其脚本的计算机。

**8. 将 hook 添加到托管设置**

将 hook 添加到机器上您选择的托管设置文件或策略中，并确保 hook 所适用的每个人都能读取该文件。

以下示例适用于之前没有托管设置的 Linux 机器，因此它还设置了 [`parentSettingsBehavior`](#enforce-hooks-in-ssh-sessions)：

```json /etc/claude-code/managed-settings.json theme={null}
{
  "parentSettingsBehavior": "merge",
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "/opt/claude-hooks/scripts/guard.sh"
          }
        ]
      }
    ]
  }
}
```

如果机器已有托管设置，请只将 `hooks` 块合并到其中。

**9. 在脚本的消息中添加测试词**

为了区分新 hook 与插件的 hook，请在复制的脚本用于阻止操作的消息中添加一个词。

**10. 测试 hook**

以 hook 所适用的用户身份在 Claude Desktop 中启动一个新的 SSH 会话，并尝试一个 hook 应当阻止的无害操作。如果操作被阻止且消息中包含您添加的词，则测试通过。然后从脚本中移除该词。

如果测试失败，请重新检查变量、程序和文件夹的权限，或参阅 [Hook 未触发](https://code.claude.com/docs/zh-CN/hooks-guide.md#hook-not-firing)。

**11. 在 hook 失败时阻止操作**

要在 hook 本身失败时阻止操作，请在 `"command"` 旁边添加 `"onFailure": "block"`，并[测试该设置](https://code.claude.com/docs/zh-CN/hooks.md#block-the-action-when-a-hook-fails)。

如果您之后开始下发服务器托管设置或 Claude Code MDM 策略，请重新执行 **检查托管设置的组合方式** 步骤并再次测试 hook。

## 允许用户通过命令创建机器

要允许用户使用您的命令行工具创建远程机器并从 Claude Desktop 连接到它，请添加一个 [`sshHostCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sshhostcommands) 条目。

对于名为 `Dev box` 的条目，用户会在[环境选择器](https://code.claude.com/docs/zh-CN/desktop.md#start-a-session)的 **SSH** 或 **Other machines** 下看到 **Create Dev box**。当用户选择 **Create Dev box** 时，Desktop 会在用户的计算机上运行您的命令，保存一个到该命令所输出主机的 SSH 连接，然后进行连接。当[本地会话](#turn-off-local-sessions)处于关闭状态时，该项不会出现，并且它需要满足[设置参考](https://code.claude.com/docs/zh-CN/settings-reference.md#sshhostcommands)中列出的版本和账户要求。

> [!WARNING]
>
> Desktop 不会停止或删除机器。每台机器都会持续运行，并可能持续产生费用，直到有人使用您的工具将其删除。如果您的命令创建了机器但 Desktop 没有保存其主机，该机器同样会保留。

### 编写创建远程机器的命令

要允许用户从 Claude Desktop 创建远程机器，请将 `sshHostCommands` 条目中的 `command` 设置为用于创建机器并[输出其主机](#output-that-desktop-reads-from-a-command)的程序和参数。

程序的指定方式取决于平台：

| 要使用 | macOS 和 Linux | Windows |
| - | - | - |
| 程序 | 用户登录 shell 导出的 `PATH` 上的名称，或绝对路径 | `.exe`、`.cmd` 或 `.bat` 文件从驱动器号开始的绝对路径。在 JSON 中，每个反斜杠需写两次，或改用 `/`。 |
| shell 语法，例如管道、变量或带引号的参数 | 将其放入带有 shebang (`#!`) 行的可执行脚本中，并将 `command` 设置为该脚本的绝对路径 | 将其放入 `.cmd` 或 `.bat` 文件中，Desktop 会通过 `cmd.exe` 运行它 |

编写命令时，请遵守 Desktop 在路径引号、终端输入和运行时间方面的限制：

* **包含空格的路径**：将路径放在单引号中。引号（单引号或双引号）需要 Claude Desktop v4.16336.0 或更高版本，并且只能用于程序路径两侧。
* **无终端**：Desktop 启动程序时不提供终端或输入。如果程序需要用户登录，请让用户先在终端中登录。
* **时间限制**：Desktop 会在 10 分钟后停止该程序

要在分发条目之前试用它，请将其添加到您计算机上的 `~/.claude/settings.json`（在 Windows 上为 `%USERPROFILE%\.claude\settings.json`）。

以下适用于 macOS 和 Linux 的示例添加了一个名为 Dev box 的 `sshHostCommands` 条目。命令 `acme-dev create` 代表您的工具，`~/project` 是 Desktop 在该命令创建的每台机器上选择的文件夹：

```json ~/.claude/settings.json theme={null}
{
  "sshHostCommands": [
    {
      "id": "devbox",
      "name": "Dev box",
      "command": "acme-dev create",
      "startDirectory": "~/project"
    }
  ]
}
```

#### Claude Desktop 从 `sshHostCommands` 命令读取的输出

`sshHostCommands` 条目中的命令必须以下列格式之一在标准输出上输出要连接的主机，不得在标准输出上输出其他任何内容，并以退出码 0 退出：

* **单行**：`host` 或 `user@host`，写法与[SSH 链接](#share-links-that-open-an-ssh-session)中的 `ssh_host` 参数相同
* **单个 JSON 对象**：必需的 `sshHost` 和可选的数值 `sshPort`，例如 `{"sshHost": "dev@devbox-1234.example.com", "sshPort": 2222}`。添加 `startDirectory` 可替换 `sshHostCommands` 条目中的 `startDirectory`。

### 主机密钥与复用的主机名

对于 `sshHostCommands` 命令所创建的主机，请保持主机密钥检查处于开启状态，并为它们维护一个 `known_hosts` 文件。如果 `StrictHostKeyChecking` 为 `no` 或 `accept-new` 且没有任何地方记录该密钥，那么当您的工具复用某个主机名时，用户可能会在没有任何警告的情况下连接到另一台机器。

> [!WARNING]
>
> Claude Desktop 可能会在无人操作计算机的情况下，自行连接到由命令创建的机器。如果您的工具将旧主机名分配给新机器，用户在该主机无法访问期间发送的消息可能会发送到这台新机器。请让用户在您的工具删除机器之前[停止使用该机器](#stop-using-a-machine)。

### 停止使用机器

在删除由 [`sshHostCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sshhostcommands) 条目创建的机器之前，请让用户按照以下步骤操作，以阻止 Claude Desktop 自动连接到该机器：

**1. 归档该机器的会话**

在侧边栏中，[归档](https://code.claude.com/docs/zh-CN/desktop.md#archive-a-session)其[详细信息面板](https://code.claude.com/docs/zh-CN/desktop.md#see-session-details)显示该机器主机的每个会话。让这些会话保持归档状态。

**2. 替换该机器或移除其 sshHostCommands 条目**

如果这是该 `sshHostCommands` 条目创建的最新机器，Desktop 会将其保留为该条目的 SSH 连接，因此请执行以下操作之一：

* 创建另一台机器
* 移除该 `sshHostCommands` 条目。如果该条目由管理员部署，请让该管理员将其移除。

**3. 删除到该机器的剩余连接**

在 Desktop 中删除到该机器的所有剩余 SSH 连接，或移除该连接的 [`sshConfigs`](https://code.claude.com/docs/zh-CN/settings-reference#sshconfigs) 条目。

**4. 重启 Desktop**

退出并重新打开 Desktop，这会关闭它与该机器的连接。

移除 `sshHostCommands` 条目或更改其 `id` 后，其机器上的会话仍会保留，因此 Desktop 仍可能连接到这些机器。每位用户仍需归档自己的会话。

### 向团队部署 `sshHostCommands`

要向团队部署 [`sshHostCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sshhostcommands)，请[在每台计算机上](#where-the-settings-go)的 Claude Code 移动设备管理 (MDM) 策略或托管设置文件中设置该键。Claude Desktop 会忽略服务器托管设置中的该键。

部署之前，请设置 `sshHostCommands` 条目所运行程序的路径，并检查以下设置键：

* **程序路径**：在条目的 `command` 字段中使用程序的完整路径。为 Windows 计算机部署一个条目，为 macOS 和 Linux 计算机部署另一个条目。
* **`sshHostAllowlist`**：如果您设置了该键，请添加一个与您条目的命令所创建的每台机器的主机名相匹配的模式。要查找该主机名，请在用户的计算机上运行 `ssh -G <host>`（其中 `<host>` 是您的命令输出的主机），并读取 `hostname` 行。对于 Claude Desktop v18.35363.0 之前的版本，还需添加一个与您的命令所输出主机（不含 `user@`）相匹配的模式。
* **[`strictPluginOnlyCustomization`](https://code.claude.com/docs/zh-CN/settings-reference#strictpluginonlycustomization)**：要只允许您的条目并关闭用户自己的条目，请将该键设置为 `["hooks"]`，如果您已设置该键，则将 `"hooks"` 添加到数组中。它还可能阻止来自用户、项目和本地设置的 Claude Code hook，[具体取决于您的其他托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)。
* **`disableAllHooks`**：如果您使用该键禁用 hook，您的 `sshHostCommands` 条目也会被关闭

部署后，请在测试计算机上[检查环境选择器](#check-that-your-settings-applied)。您会在 **SSH** 或 **Other machines** 下看到以下结果之一：

* **以您的条目命名的项，例如 Create Dev box**：用户可以选择它来创建机器并进行连接
* **灰色项**：将鼠标悬停在其上即可查看原因
* **没有该项**：检查[您放置该键的位置](#where-the-settings-go)、[本地会话是否已开启](#turn-off-local-sessions)，以及 `sshHostAllowlist` 是否不为空。另外，请检查测试计算机是否满足设置参考中为 [`sshHostCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sshhostcommands) 列出的版本和账户要求。

## 分享可打开 SSH 会话的链接

要打开 Claude Desktop 中用于在某个 SSH 主机上启动新会话的页面，请在 `claude://code/new` 链接中将 `ssh_host` 设置为该主机。SSH 链接需要 Claude Desktop v2.110.0 或更高版本。

以下链接指定了主机 `build.example.com`、端口 2222 和文件夹 `/srv/payments`，并预填了一个提示词：

```text theme={null}
claude://code/new?ssh_host=build.example.com&ssh_port=2222&ssh_folder=/srv/payments&q=Investigate%20the%20failed%20deploy
```

SSH 链接接受以下参数，其中只有 `ssh_host` 是必需的：

| 参数 | 值 |
| - | - |
| `ssh_host` | `host` 或 `user@host`，写法与 **SSH host** 字段中相同。在面向多个用户的链接中，请省略用户名，以便每个用户都以自己的账户登录。来自 `~/.ssh/config` 的别名仅对拥有该条目的用户有效。 |
| `ssh_port` | 1 到 65535 之间的端口号 |
| `ssh_folder` | 远程机器上的文件夹。以 `/` 或 `~/` 开头，或使用 `~`。 |
| `q` | 用于输入框的 URL 编码文本 |

任何人都可以编写链接，因此 Desktop 会限制链接的作用：

* **确认**：Desktop 在选择连接之前会请求用户确认
* **提示词**：Desktop 会填入提示词，替换用户尚未发送的任何文本，但不会发送提示词
* **提示词中的特殊字符**：开头的 `!` 和 `@` 文件引用在这里都是纯文本。开头的 `/` 仍可能使提示词成为命令，该命令只有在用户发送后才会运行。
* **SSH 主机允许列表**：链接不会绕过 [`sshHostAllowlist`](#restrict-which-ssh-hosts-users-can-connect-to) 键，Desktop 会在连接时检查该键

请告知打开您链接的用户，在确认之前检查主机和文件夹，在发送之前检查提示词和所选环境。

## 相关资源

* [Claude Desktop 中的 SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh.md)
* [排查 SSH 会话问题](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md)
* [托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)
