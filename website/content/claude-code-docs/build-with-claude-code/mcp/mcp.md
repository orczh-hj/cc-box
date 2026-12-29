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

# 通过 MCP 将 Claude Code 连接到工具

> 了解如何使用 Model Context Protocol 将 Claude Code 连接到您的工具。

Claude Code 可以通过 [Model Context Protocol (MCP)](https://modelcontextprotocol.io/introduction)（一个用于 AI 工具集成的开源标准）连接到数百个外部工具和数据源。MCP 服务器为 Claude Code 提供对您的工具、数据库和 API 的访问权限。

当您发现自己从另一个工具（如问题跟踪器或监控仪表板）复制数据到聊天中时，请连接一个服务器。连接后，Claude 可以直接读取和操作该系统，而不是从您粘贴的内容中工作。

如果您是第一次连接服务器，请从 [MCP 快速入门](https://code.claude.com/docs/zh-CN/mcp-quickstart.md) 开始，获取分步演练。本页面是完整参考。

## 使用 MCP 可以做什么

连接 MCP 服务器后，您可以要求 Claude Code：

* **从问题跟踪器实现功能**："添加 JIRA 问题 ENG-4521 中描述的功能，并在 GitHub 上创建 PR。"
* **分析监控数据**："检查 Sentry 和 Statsig 以检查 ENG-4521 中描述的功能的使用情况。"
* **查询数据库**："根据我们的 PostgreSQL 数据库，查找使用功能 ENG-4521 的 10 个随机用户的电子邮件。"
* **集成设计**："根据在 Slack 中发布的新 Figma 设计更新我们的标准电子邮件模板"
* **自动化工作流**："创建 Gmail 草稿，邀请这 10 个用户参加关于新功能的反馈会议。"
* **对外部事件做出反应**：MCP 服务器也可以充当[频道](https://code.claude.com/docs/zh-CN/channels.md)，将消息推送到您的会话中，因此当您不在时，Claude 可以对 Telegram 消息、Discord 聊天或 webhook 事件做出反应。

## 查找和构建 MCP 服务器

在 [Anthropic Directory](https://claude.ai/directory) 中浏览已审核的连接器。Directory 连接器使用与 Claude Code 相同的 MCP 基础设施，因此您可以使用 `claude mcp add` 添加列出的任何远程服务器。

> [!WARNING]
>
> 在连接每个服务器之前，请验证您信任该服务器。获取外部内容的服务器可能会使您面临 [提示注入风险](https://code.claude.com/docs/zh-CN/security.md#protect-against-prompt-injection)。

要构建您自己的服务器，请参阅 [MCP 服务器指南](https://modelcontextprotocol.io/docs/develop/build-server) 了解协议基础知识，以及 [Claude 连接器构建文档](https://claude.com/docs/connectors/building) 了解身份验证、测试和 Directory 提交。

您也可以使用官方的 [`mcp-server-dev` plugin](https://github.com/anthropics/claude-plugins-official/tree/main/plugins/mcp-server-dev) 让 Claude 为您搭建服务器。

**1. 安装插件**

要在 VS Code 扩展或桌面应用中安装，请按照 [安装插件](https://code.claude.com/docs/zh-CN/plugins/install.md#install-a-plugin) 操作。

在终端中，运行 `claude`，然后将以下命令粘贴到 Claude Code 输入框中：

```
/plugin install mcp-server-dev@claude-plugins-official
```

在打开的面板中，选择 **Install for you (user scope)** 以便为您的所有项目安装。当您看到 `Plugin is now active.` 时，安装即完成。

要修复安装错误，请在 [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md) 中搜索相应的错误消息。

**2. 运行构建 skill**

要开始构建您的服务器，请在 Claude Code 输入框中运行该插件的 build skill：

```
/mcp-server-dev:build-mcp-server
```

Claude 会询问您的用例，并搭建一个远程 HTTP 或本地 stdio 服务器。

## 安装 MCP 服务器

MCP 服务器可以根据您的需求以多种方式进行配置：

### 选项 1：添加远程 HTTP 服务器

HTTP 服务器是连接远程 MCP 服务器的推荐选项。这是基于云的服务中支持最广泛的传输方式。

```bash theme={null}
# 基本语法
claude mcp add --transport http <name> <url>

# 实际示例：连接到 Notion
claude mcp add --transport http notion https://mcp.notion.com/mcp

# 使用 Bearer 令牌的示例
claude mcp add --transport http secure-api https://api.example.com/mcp \
  --header "Authorization: Bearer your-token"
```

通过 `.mcp.json`、`~/.claude.json` 或 `claude mcp add-json` 中的 JSON 配置 MCP 服务器时，`type` 字段接受 `streamable-http` 作为 `http` 的别名。MCP 规范将此传输方式命名为 `streamable-http`，因此从服务器文档中复制的配置无需修改即可使用。

具有 `url` 但没有 `type` 的 JSON 条目属于配置错误，因为 Claude Code 会将没有 `type` 的条目视为 stdio 服务器。Claude Code 会跳过该服务器并报告 `MCP server "<name>" has a "url" but no "type"; add "type": "http" (or "sse" / "ws") to this entry`。

只有 SDK 宿主应用程序（例如 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md) 应用程序或[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)）才能注册进程内的 `"type": "sdk"` 服务器。Claude Code 会跳过 `.mcp.json`、`~/.claude.json` 或设置中的 `"type": "sdk"` 条目，并报告 `Skipped — MCP server "<name>" declares type "sdk", which only an SDK host application can register`。

> [!NOTE]
>
> 在 `--output-format stream-json` 运行中，Claude Code 还会在 `system/init` 事件的 [`mcp_server_errors` 字段](https://code.claude.com/docs/zh-CN/headless#stream-responses)中报告被跳过的 `--mcp-config` 条目，以便脚本能够检测到该服务器从未加载。

### 选项 2：添加远程 SSE 服务器

> [!WARNING]
>
> SSE（Server-Sent Events）传输方式已弃用。请尽可能改用 HTTP 服务器。

有些服务仍然只提供 SSE 端点。使用与 [HTTP 服务器](#option-1-add-a-remote-http-server)相同的 `claude mcp add --transport http <name> <url>` 命令添加这些服务器即可。Claude Code 会先尝试 HTTP 传输方式，在服务器不接受时切换到 SSE。自动切换需要 Claude Code v2.1.265 或更高版本。

在更早的版本上，或者要直接通过 SSE 连接，请改为传递 `--transport sse`：

```bash theme={null}
# 基本语法
claude mcp add --transport sse <name> <url>

# 使用身份验证标头的示例
claude mcp add --transport sse private-api https://api.company.com/sse \
  --header "X-API-Key: your-key-here"
```

### 选项 3：添加本地 stdio 服务器

Stdio 服务器作为本地进程在您的计算机上运行。它们非常适合需要直接访问系统的工具或自定义脚本。

Claude Code 会在所启动服务器的环境中设置 [`CLAUDE_PROJECT_DIR`](https://code.claude.com/docs/zh-CN/hooks#reference-scripts-by-path)。要在不依赖工作目录的情况下解析路径，请在服务器进程内部读取它，例如在 Node 中使用 `process.env.CLAUDE_PROJECT_DIR`，在 Python 中使用 `os.environ["CLAUDE_PROJECT_DIR"]`。

此变量设置在服务器的环境中，而不是 Claude Code 自身的环境中，因此在项目作用域的 `.mcp.json` 条目，或 `~/.claude.json` 中本地或用户作用域服务器条目的 `command` 或 `args` 中通过 `${VAR}` 展开引用它时，需要提供默认值，例如 `${CLAUDE_PROJECT_DIR:-.}`。插件提供的 MCP 配置会直接替换 `${CLAUDE_PROJECT_DIR}`，不需要默认值。

```bash theme={null}
# 基本语法
claude mcp add [options] <name> -- <command> [args...]

# 实际示例：添加 Airtable 服务器
claude mcp add --env AIRTABLE_API_KEY=YOUR_KEY --transport stdio airtable \
  -- npx -y airtable-mcp-server
```

> [!NOTE]
>
> 对于 stdio 服务器，`--`（双短横线）将 Claude 自身的选项（例如 `--transport`、`--env` 和 `--scope`）与运行服务器的命令和参数分隔开。`--` 之后的所有内容都会原样传递给服务器。
>
> 例如：
>
> * `claude mcp add --transport stdio myserver -- npx <MCP_SERVER_PACKAGE>` → 运行 `npx <MCP_SERVER_PACKAGE>`
> * `claude mcp add --env KEY=value --transport stdio myserver -- python server.py --port 8080` → 在环境中带有 `KEY=value` 的情况下运行 `python server.py --port 8080`
>
> 如果没有 `--`，Claude Code 会尝试将服务器的标志（如上面的 `--port`）解析为自己的选项。
>
> `--env` 接受多个 `KEY=value` 对。如果服务器名称紧跟在 `--env` 之后，CLI 会将该名称读取为另一个键值对并拒绝它，因此请在 `--env` 和服务器名称之间至少放置一个其他选项，例如 `--transport stdio`。

#### Claude Code 如何停止 stdio 服务器

当 Claude Code 断开 stdio 服务器时（例如会话结束时），它会向服务器进程发送信号，并短暂等待其退出，然后再强制停止。如果您的服务器在关闭时会保存状态或删除锁文件，请处理您所在平台的信号，并在该时间内完成：

* **在 macOS 和 Linux 上**：Claude Code 发送 `SIGINT`，如果 100 毫秒后进程仍在运行则发送 `SIGTERM`，再过 400 毫秒后发送 `SIGKILL`。
* **在 Windows 上**：Claude Code 关闭服务器的 stdin，如果 300 毫秒后进程仍在运行，则结束服务器的进程树。

在 v2.1.296 之前，Windows 上的 Claude Code 会立即结束服务器的进程树，不会先关闭 stdin，也不会等待。

### 选项 4：添加远程 WebSocket 服务器

WebSocket 服务器保持持久的双向连接。如果您需要 OAuth、`claude mcp add --transport` 标志或 [MCP 事件](#mcp-events)，请改用 HTTP。

在 `.mcp.json` 中或使用 `claude mcp add-json` 配置 WebSocket 服务器：

```bash theme={null}
claude mcp add-json socket-server \
  '{"type":"ws","url":"wss://mcp.example.com/socket","headers":{"Authorization":"Bearer YOUR_TOKEN"}}'
```

`type: "ws"` 条目接受与 `http` 相同的 `url`、`headers`、`headersHelper`、`timeout` 和 `alwaysLoad` 字段。身份验证仅通过标头进行，因此请在 `headers` 中传递静态令牌，或在连接时使用 [`headersHelper`](#use-dynamic-headers-for-custom-authentication) 生成令牌。`claude mcp add --transport` 标志不接受 `ws`。

### 根据为其他客户端编写的设置说明添加服务器

MCP 服务器并非 Claude Code 专用，因此服务器的设置说明可能是为 Claude Desktop、Cursor 或其他 MCP 客户端编写的，并不提供 `claude mcp add` 命令。要添加该服务器，请在这些说明中查找 URL、启动命令或 JSON 块：

* **URL**，例如 `https://mcp.example.com/mcp`：该服务器是远程的。
* **启动命令**，例如 `npx -y <MCP_SERVER_PACKAGE>`：该服务器在您的计算机上运行。
* **`mcpServers` JSON 块**：为其他客户端的设置文件编写的配置。

每种形式都对应[安装 MCP 服务器](#installing-mcp-servers)中四个选项所接受的某种输入。请在下文中找到您所拥有的形式，将其转换为 Claude Code 接受的命令。除非您添加 `--scope project` 或 `--scope user`，否则每条命令都会写入[本地作用域](#local-scope)。

#### 从 URL 添加服务器

URL 表示该服务器是远程的。对于 `https://` 端点，使用 `--transport http` 添加；如果说明中指出该端点使用 SSE，则按照[选项 2](#option-2-add-a-remote-sse-server) 操作。对于 `wss://` 端点，请改用[选项 4](#option-4-add-a-remote-websocket-server)，因为 `--transport` 不接受 `ws`：

```bash theme={null}
claude mcp add --transport http example https://mcp.example.com/mcp
```

如果说明中还提供了 API 密钥或令牌标头，请按照[选项 1](#option-1-add-a-remote-http-server) 中所示，使用 `--header` 传递它。

#### 从 `npx`、`uvx` 或二进制命令添加服务器

启动命令表示该服务器作为本地 stdio 进程运行。将整个命令放在 `--` 之后，这样 Claude Code 会将 `-y` 等标志传递给启动服务器的命令，而不是将它们读取为自己的选项。使用 `--env` 传递说明中要求的任何环境变量，放在服务器名称之后、`--` 之前：

```bash theme={null}
claude mcp add <name> --env <KEY>=<value> -- npx -y <MCP_SERVER_PACKAGE>
```

[选项 3](#option-3-add-a-local-stdio-server) 完整介绍了 `--` 分隔符。

#### 从 `mcpServers` JSON 块添加服务器

为其他 MCP 客户端（例如 Claude Desktop）编写的 `mcpServers` 块，使用的包装键和条目结构与 Claude Code 读取的相同。请将 `mcpServers` 内部的对象传递给 `claude mcp add-json`，而不是包装本身。有两种条目需要先修复：

* **有 `url` 但没有 `type`**：根据端点添加 `"type": "http"`、`"type": "sse"` 或 `"type": "ws"`。Claude Code 会将没有 `type` 的条目视为 stdio 服务器，因此没有 `type` 的 `url` 条目会失败。
* **键中包含字母、数字、连字符和下划线以外的字符**：选择一个只使用这些字符的服务器名称。否则，键就是服务器名称。

例如，以下块：

```json theme={null}
{
  "mcpServers": {
    "example": {
      "command": "npx",
      "args": ["-y", "<MCP_SERVER_PACKAGE>"]
    }
  }
}
```

会变成以下命令：

```bash theme={null}
claude mcp add-json example '{"command":"npx","args":["-y","<MCP_SERVER_PACKAGE>"]}'
```

[从 JSON 配置添加 MCP 服务器](#add-mcp-servers-from-json-configuration)介绍了 shell 转义以及 `add-json` 的 `--scope` 标志。如果要改为与团队共享该服务器，请添加 `--scope project`，或者将该条目添加到项目根目录下 `.mcp.json` 的 `mcpServers` 中并提交。[项目作用域](#project-scope)介绍了 Claude Code 如何加载和批准该文件。

每条 `claude mcp add` 和 `claude mcp add-json` 命令成功时都会打印一行 `Added ...`。要检查 Claude Code 是否已连接，请运行 `claude mcp get <name>`；[服务器状态](#server-status)介绍了它显示的状态以及 `.mcp.json` 服务器的批准步骤。

### 管理您的服务器

配置完成后，您可以使用以下命令管理 MCP 服务器：

```bash theme={null}
# 列出所有已配置的服务器
claude mcp list

# 获取特定服务器的详细信息
claude mcp get notion

# 移除服务器
claude mcp remove notion

# （在 Claude Code 中）检查服务器状态
/mcp
```

当您移除远程服务器时，Claude Code 还会删除它为该服务器存储的 OAuth 令牌和客户端注册信息。Claude Code 不会在颁发这些令牌的授权服务器上撤销它们。如果授权服务器支持撤销，要撤销令牌，请在运行 `claude mcp remove <name>` 之前，在 shell 中运行 [`claude mcp logout <name>`](#authenticate-from-the-command-line)。

#### 服务器状态

`claude mcp add` 通过打印一行 `Added ...` 来确认添加成功，这表示配置已写入。如果命令改为打印 `was not saved` 消息，请参阅 [MCP 服务器未被保存或移除](https://code.claude.com/docs/zh-CN/errors.md#mcp-server-was-not-saved-or-removed)；对于 `may not have been saved` 消息，请参阅 [MCP 服务器可能未被保存或移除](https://code.claude.com/docs/zh-CN/errors.md#mcp-server-may-not-have-been-saved-or-removed)。

`claude mcp list` 会在列出的每个服务器旁边显示健康状态，例如 `✔ Connected`、`! Needs authentication` 或 `✘ Failed to connect`。失败状态表示 Claude Code 无法连接到该服务器，而不是列表命令失败。

以下状态反映的是配置决定，因此 `claude mcp get <name>` 在打印它们时不会连接服务器，而 `claude mcp list` 会打印除 `Rejected` 之外的所有状态：

* ``⏸ Pending approval (run `claude` here and approve when asked)``：来自 `.mcp.json` 且您尚未批准的项目作用域服务器。在终端中从项目文件夹运行 `claude`，并在出现提示时批准该服务器。
* `Rejected (see disabledMcpjsonServers in settings)`：被 [`disabledMcpjsonServers`](https://code.claude.com/docs/zh-CN/settings-reference#disabledmcpjsonservers) 条目拒绝的 `.mcp.json` 服务器。如果您在出现提示时拒绝了该服务器，请从项目文件夹运行以下命令，以重置您对该项目服务器的批准和拒绝：
  ```bash theme={null}
  claude mcp reset-project-choices
  ```
  然后在该文件夹中运行 `claude` 并批准该服务器。
* `⊘ Disabled for this project (re-enable via /mcp)`：在项目的 [`disabledMcpServers`](#disable-a-server-without-removing-it) 列表中列出的服务器。请在 `/mcp` 面板中重新启用该服务器。
* `✘ Blocked by enterprise managed policy`：被您组织的某项策略拒绝的服务器。被[托管 MCP 配置](https://code.claude.com/docs/zh-CN/managed-mcp.md#how-restrictions-appear-to-users)中的允许列表、拒绝列表或其他限制阻止的服务器，会在这两条命令中都被隐藏，而不是以此状态显示。请询问您的管理员是哪项策略阻止了该服务器。

#### 项目服务器批准与工作区信任

在您通过在工作区中运行 `claude` 并接受工作区信任对话框来信任该工作区之前，`claude mcp list` 和 `claude mcp get` 只从未签入仓库的设置文件中读取 `.mcp.json` 批准。克隆的仓库无法批准其自身的服务器：在不受信任的文件夹中，提交到项目 `.claude/settings.json` 中的 [`enableAllProjectMcpServers`](https://code.claude.com/docs/zh-CN/settings-reference#enableallprojectmcpservers) 或 [`enabledMcpjsonServers`](https://code.claude.com/docs/zh-CN/settings-reference#enabledmcpjsonservers) 会被忽略，服务器会保持 `⏸ Pending approval` 状态，而不会被连接并进行健康检查。

来自以下来源的批准在不受信任的文件夹中仍然有效：

* 您的用户 `~/.claude/settings.json`
* 托管设置
* 通过 `--settings` 传递的设置

Claude Code 还会应用来自未跟踪的 `.claude/settings.local.json` 的批准，但它会运行 git 来检查该文件是否被跟踪，并且只在[受信任的文件夹](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)中运行该检查。在您从未信任过的文件夹中，Claude Code 会等待信任对话框后再应用该文件的批准，除非该文件夹是您自己的配置主目录：即您的主目录，或者其 `.claude` 被您设置为 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars) 的目录。在 v2.1.207 之前，即使在您从未信任过的文件夹中，Claude Code 也会应用来自未跟踪的 `.claude/settings.local.json` 的批准。

任何设置文件中的 `disabledMcpjsonServers` 条目仍会拒绝该服务器。

#### 服务器状态详情

在 `/mcp`（包括其中某个服务器的菜单）以及 [`/plugin`](https://code.claude.com/docs/zh-CN/plugins/install) 管理器中，您之前使用过的远程 HTTP 或 SSE 服务器可能会显示 `cached` 状态，例如 `cached 2h ago · connects on first use · 5 tools`。Claude Code 从先前会话中保存的发现缓存加载了该服务器的工具列表。这些工具从您的第一条消息起即可使用。

> [!NOTE]
>
> 发现缓存及其 `cached` 状态需要 Claude Code v2.1.221 或更高版本。

除非逐步推出已为您的账户启用了发现缓存，否则它默认处于关闭状态。设置 [`MCP_DISCOVERY_CACHE=1`](https://code.claude.com/docs/zh-CN/env-vars) 可将其打开，设置为 `0` 则即使逐步推出已启用它也保持关闭。要将某个服务器排除在缓存之外，请在该服务器的配置中将 `discoveryCache` 字段设置为 `false`。在 v2.1.238 之前，该缓存默认处于打开状态。

当您在 `/mcp` 中从服务器菜单选择 **Disable** 或 **Clear authentication** 时，Claude Code 也会丢弃该服务器的缓存条目。对于已连接或失败的服务器，**Reconnect** 也会丢弃该条目；对于 `cached` 服务器，**Reconnect** 会立即连接该服务器并保留该条目。在丢弃条目后，Claude Code 下次连接该服务器时，会从服务器而不是从缓存获取工具列表。

##### 连接失败与未配置的服务器

当服务器状态为 `✘ Failed to connect` 时，`claude mcp list` 会在该状态行后附加失败详情，`claude mcp get <name>` 会在 `Issue:` 行中显示它。详情包括 HTTP 状态或错误代码，以及服务器返回的任何错误文本。`/mcp` 中服务器的详情视图在其 `Issue:` 行中也包含相同的服务器报告文本。

Claude Code 会对此详情中类似凭据的文本进行脱敏，并且从不包含展开后的服务器 URL，因为该 URL 可能携带机密信息。Claude Code 不会在 `✘ Connection error` 状态后附加任何详情，因为它在那里会打印的异常文本可能嵌入了该 URL。

当您从 `/mcp` 完成身份验证后，如果连接仍然因 HTTP 状态或传输错误代码而失败，Claude Code 会在尝试后打印的消息中添加该代码以及服务器 URL 的源。源是指协议和主机，如果 URL 指定了端口，还包括端口，例如 `https://mcp.example.com`。

* 路径和查询从不会出现在该消息中。
* 对于本地、项目或用户[作用域](#mcp-installation-scopes)中或托管 MCP 配置中的服务器，源显示的主机与该配置中所写的一致，因此主机中的 `${VAR}` 引用不会在消息中展开。
* 对于没有状态或错误代码的失败，Claude Code 显示错误文本，但不显示源。

配置中 `url` 为空的远程服务器会在 `/mcp`、`claude mcp list` 和 [`/plugin`](https://code.claude.com/docs/zh-CN/plugins/install) 管理器中显示为 `not configured`，Claude Code 不会尝试连接它。插件可以为您稍后配置的连接器包含这样的占位条目，因此 Claude Code 不会将其报告为错误或设置问题。`/mcp` 中该服务器的详情视图会显示 `No URL configured for this server`；设置该条目的 `url` 即可连接它。

#### 配置警告

Claude Code 会针对以下配置问题发出警告。每个条目都说明了 Claude Code 检查的内容以及如何清除警告：

* **隐藏的空白字符**：当 MCP 配置值带有隐藏的前导或尾随空白字符时，Claude Code 会发出警告，这通常是因为粘贴令牌时带入了尾随换行符。Claude Code 会检查 `command`、`url`、每个 `args` 条目，以及 `env` 和 `headers` 下的值和键名。Claude Code 会在 `claude mcp list` 输出和 `/mcp` 中显示警告，列出受影响的字段但不回显其值，例如 `Leading or trailing whitespace in: headers.Authorization`。Claude Code 不会修剪空白字符，而是完全按照所写的值使用，因此请编辑配置将其删除。
* **同一名称存在于多个作用域中**：如果您在多个[作用域](#mcp-installation-scopes)中以不同的端点定义了相同的服务器名称，Claude Code 会在 `claude mcp list` 输出和 `/mcp` 中就该冲突发出警告。Claude Code 按端点存储 OAuth 登录，因此当您对在某个项目中加载的定义进行身份验证后，在加载了不同定义的项目中仍需单独登录。保留您想要的端点，并使用 `claude mcp remove <name> --scope <scope>` 移除其他端点。在警告中，Claude Code 会按照配置中所写的内容引用每个作用域的端点，[`${VAR}` 引用](#environment-variable-expansion-in-mcp-json)不会展开，因此它从不显示已解析的值，例如 API 密钥。
* **保留名称**：Claude Code 保留了其内置服务器的名称，包括 `workspace`、`claude-in-chrome`、`computer-use`、`Claude Preview` 和 `Claude Browser`。如果您的配置定义了使用保留名称的服务器，Claude Code 会在加载时跳过它，并显示一条要求您重命名的警告。`claude mcp add` 会以错误拒绝保留名称。`Claude Preview` 和 `Claude Browser` 都指代 [Claude Code 桌面应用预览窗格](https://code.claude.com/docs/zh-CN/desktop.md#preview-your-app)所使用的内置服务器。
* **缺少环境变量**：如果服务器配置中的 [`${VAR}` 引用](#environment-variable-expansion-in-mcp-json)指定了一个未设置且没有 `:-default` 的变量，Claude Code 会在 `claude mcp list` 输出和 `/mcp` 中发出警告并列出该变量，且仍会以未展开的 `${VAR}` 文本加载该服务器。请设置该变量或添加 `${VAR:-default}` 备用值。在远程服务器的 `url` 和 `headers` 中，某些凭据变量会改为[读取为空](#credential-variables-that-read-as-empty)，且不发出警告。

#### 工具可用性

`/mcp` 面板会在每个已连接服务器旁边显示工具数量，并标记那些声明了 tools 能力但未公开任何工具的服务器。

##### 云端会话中的工具数量

在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中，诸如 `3 of 13 tools available` 的数量表示 Claude 无法使用其余 10 个工具。请检查以下原因（但不限于此）：

* **您仓库的 `.claude/settings.json` 中有拒绝规则指定了该工具或其整个服务器**：如果[您的会话读取该文件](https://code.claude.com/docs/zh-CN/settings.md#settings-in-cloud-sessions)，请删除该[规则](https://code.claude.com/docs/zh-CN/permissions.md#mcp)
* **该工具的完整名称超过 128 个字符**：请按照[名称过长的处理步骤](https://code.claude.com/docs/zh-CN/errors.md#mcp-tool-name-over-128-characters)操作
* **服务器为其自身界面而非为 Claude 列出了该工具**：如果您维护该服务器，请将 `model` 添加到该工具的 `_meta.ui.visibility` 中，以便将该工具提供给 Claude。否则，无需修复任何内容。

##### 来自仍在连接的服务器的工具

如果您的请求需要来自仍在后台连接的服务器的工具，Claude 会等待该服务器后再继续。等待的方式取决于您的配置：

* **使用[工具搜索](#scale-with-mcp-tool-search)（默认）**：等待发生在 `ToolSearch` 调用内部。
* **不使用工具搜索**：Claude 改为使用 `WaitForMcpServers` 工具。不使用工具搜索的配置包括 `ENABLE_TOOL_SEARCH=false`，以及在 Google Cloud 的 Agent Platform 上使用早于 Claude Opus 4.5、Claude Sonnet 4.5 和 Claude Haiku 4.5 的模型。对于 `ANTHROPIC_BASE_URL` 网关，请参阅[通过 LLM 网关使用工具搜索](#tool-search-through-a-gateway)。
* **在 Microsoft Foundry [托管于 Azure 的部署](https://platform.claude.com/docs/en/build-with-claude/claude-in-microsoft-foundry#hosting-options)上**：Claude 从工具搜索路径开始，而不是使用 `WaitForMcpServers`，因为 Claude Code 只能从 API 发现该部署在服务器端的拒绝。在 Claude Code 将该部署切换为[预先加载](#scale-with-mcp-tool-search)后，来自完成连接的服务器的工具会在 Claude 的下一个请求中可用。

启用工具搜索时，如果某个服务器在 Claude 工作期间完成连接，Claude Code 会在同一轮次中 Claude 的下一个请求里向 Claude 列出该服务器的工具名称。然后，Claude 无需等待您的下一条消息即可搜索并调用这些工具。

恢复会话后，Claude 可以在某个工具的 MCP 服务器仍在连接时调用已保存对话中的该工具。当服务器处于首次连接尝试时，Claude Code 会将该调用保留最多 10 秒，并在工具可用后运行它。如果服务器未能及时连接，该调用会以 `No such tool available` [工具错误](https://code.claude.com/docs/zh-CN/errors.md#no-such-tool-available)失败。

### 在不移除的情况下禁用服务器

在 `/mcp` 面板中关闭某个服务器，即可阻止 Claude Code 连接它，同时不会丢失其配置。Claude Code 仍会在 `/mcp` 中列出该服务器，并标记为已禁用。

当您切换某个服务器时，Claude Code 会按项目将您的选择记录在 `~/.claude.json` 中，记录在两个列表之一，这两个列表涵盖互不相交的服务器集合：

* `disabledMcpServers`：一个选择退出列表，适用于用户配置的服务器、插件服务器、您的组织[通过托管设置提供的服务器](https://code.claude.com/docs/zh-CN/managed-mcp.md#provide-servers-through-managed-settings)、Claude Code [自行获取](#how-connectors-reach-claude-code)的 claude.ai 连接器，以及默认开启的内置服务器。Claude Code 不会连接您在此列出的服务器。当您使用[禁用 claude.ai 连接器](#disable-claude-ai-connectors)中所述的按项目 `/mcp` 开关禁用 claude.ai 连接器时，Claude Code 会以其显示名称（例如 `claude.ai Slack`）将其写入此列表。
* `enabledMcpServers`：一个选择加入列表，适用于默认关闭的内置服务器，例如 `computer-use`。要打开 `computer-use`，请参阅[启用计算机使用](https://code.claude.com/docs/zh-CN/computer-use.md#enable-computer-use)。

对于每个服务器，Claude Code 只会查阅这两个列表中的一个，因此两个列表都不会覆盖另一个。如果您将常规服务器添加到 `enabledMcpServers`，或将默认关闭的内置服务器添加到 `disabledMcpServers`，Claude Code 会忽略该条目。

`disabledMcpServers` 和 `enabledMcpServers` 与 [`enabledMcpjsonServers`](https://code.claude.com/docs/zh-CN/settings-reference#enabledmcpjsonservers) 和 [`disabledMcpjsonServers`](https://code.claude.com/docs/zh-CN/settings-reference#disabledmcpjsonservers) 无关，后两者控制对项目 `.mcp.json` 文件中所定义服务器的批准。

### MCP 客户端运行时

在 v2.1.323 或更高版本中，Claude Code 仅通过 v2 客户端运行时连接 MCP 服务器。该运行时基于 [MCP TypeScript SDK 2.x](https://ts.sdk.modelcontextprotocol.io/v2/) 构建，并支持 MCP 协议修订版 2026-07-28。

在 v2 运行时上，除[兼容模式](#compatibility-mode)外，Claude Code 会：

* 询问 HTTP、stdio 和 claude.ai 连接器服务器是否支持修订版 2026-07-28，并对支持的服务器使用该修订版。其他服务器使用该修订版之前的握手方式进行连接。
* 当授权响应指明了意外的颁发者时，使 [MCP OAuth 登录](#authenticate-with-remote-mcp-servers)失败。
* 仅将 [MCP OAuth](#authenticate-with-remote-mcp-servers) 凭据发送到通过 HTTPS 提供服务或位于 `localhost`、`*.localhost`、`127.0.0.1` 或 `::1` 的令牌端点。如果服务器的令牌端点在其他任何位置使用 `http://`（例如您本地网络上的设备），则登录会失败。请参阅 [Refusing to send credentials to non-https token endpoint](https://code.claude.com/docs/zh-CN/errors.md#refusing-to-send-credentials-to-non-https-token-endpoint)。

Anthropic 可以通过 Claude Code 获取的功能标志，让特定服务器保持使用较早的握手，或不使用其[通知流](#notification-streams-on-the-v2-runtime)。

如果已升级的 stdio 服务器仍使用较早的握手进行连接，请将 [`MCP_PROTOCOL_NEGOTIATION`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `auto`。如果未设置该变量，Claude Code 可能在 7 天内跳过对某个 stdio 服务器的询问，例如在该服务器被询问时退出之后。要阻止 Claude Code 询问服务器关于修订版 2026-07-28 的支持情况，请将该变量设置为 `legacy`。

#### 兼容模式

如果您在启动 Claude Code v2.1.323 或更高版本时设置了 [`MCP_SDK_GENERATION=v1`](https://code.claude.com/docs/zh-CN/env-vars)，它会以兼容模式运行 v2 运行时。在该模式下，Claude Code 使用较早的握手和较弱的登录检查：

* 无论您为 `MCP_PROTOCOL_NEGOTIATION` 设置了什么值，每个服务器都使用协议修订版 2026-07-28 之前的握手进行连接
* 工具调用不会成为 [MCP 任务](#mcp-tasks-that-run-on-the-server)
* 当授权响应指明了意外的颁发者，或者在服务器元数据承诺会指明颁发者的情况下未指明任何颁发者时，[MCP OAuth 登录](#authenticate-with-remote-mcp-servers)仍会继续
* MCP OAuth 令牌请求可以发送到不位于 `localhost`、`*.localhost`、`127.0.0.1` 或 `::1` 的 `http://` 令牌端点

> [!WARNING]
>
> 设置 `MCP_SDK_GENERATION=v1` 后，登录可能会在授权服务器混淆攻击期间完成，并且您的凭据可能会以未加密的方式在网络上传输。当您的服务器在不设置该变量的情况下能够正常工作时，请删除该变量。

要检查与 MCP 服务器的会话是否以兼容模式运行，请使用 `claude --debug-file /tmp/claude-debug.log` 启动会话，并在该文件中搜索 `mcp runtime arm`。在兼容模式下，该行以 `(source: env_v1_compat)` 结尾。

### 动态工具更新

MCP 服务器可以在连接期间更改其提供的工具、提示词或资源，并发送 `list_changed` 通知。收到通知时：

* **在交互式终端会话中**，Claude Code 会从该服务器获取更新后的列表，因此您无需重新连接它。
* **在使用 `-p` 标志的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中**，Claude Code 在收到这些通知时只刷新工具列表。

如果刷新请求失败，Claude Code 会保留该服务器之前发现的工具、提示词和资源，直到后续刷新成功。

#### v2 运行时上的通知流

Claude Code 通过保持打开的流接收来自使用[协议修订版 2026-07-28](#mcp-client-runtimes) 的服务器的 `list_changed` 通知。当流关闭时，Claude Code 会重新打开它。如果流持续关闭，Claude Code 可能会等待约六小时后再进行下一次尝试，或者停止对该连接的重试。

在流重新打开之前，您会保留该服务器上次获取的工具、提示词和资源。要更早获取其更改，请从 `/mcp` 重新连接该服务器。

### 自动重新连接

Claude Code 会重新连接在会话中途断开的远程服务器，并在 HTTP 或 SSE 服务器首次连接遇到暂时性错误后重试。对于 stdio 服务器，请参阅[退出或启动失败的 stdio 服务器](#stdio-servers-that-exit-or-fail-to-start)。

#### 远程服务器在会话中途断开

Claude Code 首先会以指数退避方式尝试重新连接断开的远程服务器，最多五次，初始延迟为一秒，每次加倍：

* **在交互式会话中**：Claude Code 重新连接期间，`/mcp` 会将该服务器显示为 pending。五次尝试失败后，Claude Code 会将服务器标记为失败，或者在服务器需要重新授权时标记为需要身份验证。从 `/mcp` 重新连接失败的服务器。

  如果 `/mcp` 将失败的服务器显示为 `retrying`，您可以等待。Claude Code 可以持续重试长达约一天。要停止重试，请从 `/mcp` [为该项目禁用服务器](#disable-a-server-without-removing-it)。
* **在 [`claude -p`](https://code.claude.com/docs/zh-CN/headless) 运行和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 会话中**：Claude Code 会进行同样的五次尝试，但没有 `/mcp` 面板来显示它们。如果五次都失败，运行会在没有该服务器工具的情况下继续：
  * **在暂时性错误（例如 5xx 响应或超时）之后**：Claude Code 会在后台继续重试 HTTP 或 SSE 服务器。重试最长持续约半小时，某些服务器最长约一天，当某次连接成功时，该服务器的工具会再次可用。

    在此之前，Agent SDK 会话会报告[状态](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#error-handling) `failed`，您的代码可以[重新连接该服务器](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#error-handling)。要在 `claude -p` 中重新连接它，请重新开始运行。
  * **当服务器[需要您再次登录](#authenticate-with-remote-mcp-servers)时**：Agent SDK 会话会将该服务器的状态报告为 `needs-auth`。如果 `claude mcp list` 显示了该服务器，请在 shell 中使用 [`claude mcp login <name>`](#authenticate-from-the-command-line) 登录。然后重新开始运行，或从您的 Agent SDK 代码中[重新连接该服务器](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#error-handling)。

#### 首次连接失败

当 HTTP 或 SSE 服务器的首次连接因暂时性错误（例如 5xx 响应、连接被拒绝或超时）而失败时，Claude Code 最多重试三次。如果连接仍然失败，Claude Code 会将该服务器标记为失败。

这些重试不适用于以下情况：

* stdio 服务器的首次连接。要再次尝试，请参阅[退出或启动失败的 stdio 服务器](#stdio-servers-that-exit-or-fail-to-start)
* WebSocket 服务器的首次连接。要在交互式终端会话中再次尝试，请在 `/mcp` 中从该服务器的菜单选择 **Reconnect**
* 身份验证错误或未找到错误，因为它们需要更改配置才能解决。当 [`headersHelper`](#use-dynamic-headers-for-custom-authentication) 是服务器 `Authorization` 标头的唯一来源时，Claude Code 仍会重试身份验证错误，因为它在每次尝试时都会重新运行该辅助程序，并可能获得新的凭据

如果服务器需要超过 30 秒才能启动，请调高 [`MCP_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars)（以毫秒为单位），例如 `MCP_TIMEOUT=60000 claude`。

#### 退出或启动失败的 stdio 服务器

下表显示了在交互式会话、`claude -p` 运行或 Agent SDK 会话中，stdio 服务器退出或启动失败时会发生什么。

| 您运行 Claude Code 的方式 | 服务器进程在会话中途退出 | 服务器首次连接失败 |
| - | - | - |
| 交互式会话 | Claude Code 将该服务器标记为失败。要再次启动它，请在 `/mcp` 中从该服务器的菜单选择 **Reconnect** | Claude Code 将该服务器标记为失败。要再次启动它，请在 `/mcp` 中从该服务器的菜单选择 **Reconnect** |
| `claude -p` 运行 | Claude Code 会在 Claude 下次调用该服务器的某个工具时再次启动该服务器，并在服务器连接后运行该调用 | 运行会在没有该服务器工具的情况下继续。要让 Claude Code 再次尝试连接，请重新开始运行。当服务器由插件提供时，新的运行会在失败后 15 分钟内跳过连接，因此请先等待这段时间，或[更早重试](https://code.claude.com/docs/zh-CN/errors.md#skipping-connection-recent-failure-cached) |
| Agent SDK 会话 | Claude Code 会在 Claude 下次调用该服务器的某个工具时再次启动该服务器，并在服务器连接后运行该调用 | 会话会在没有该服务器工具的情况下继续。您的代码可以[重新连接该服务器](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#error-handling) |

#### 发现请求失败

服务器连接后，Claude Code 会向其发送能力发现请求，例如 `tools/list`、`prompts/list` 和 `resources/list`。在出现暂时性网络或服务器错误后，Claude Code 会以短暂退避方式重试这些请求，最多三次。它不会重试身份验证错误、4xx 响应或请求超时。

#### 自行重试失败的服务器

要重试每个失败或需要身份验证的服务器，请在交互式终端会话中于 Claude Code 输入框运行 `/mcp reconnect all`。这需要 Claude Code v2.1.284 或更高版本。更早的版本会打印 `MCP server "all" not found`。

#### Claude 如何得知服务器失败

Claude Code 是否会告知 Claude 某个已配置的服务器连接失败，取决于[工具搜索](#scale-with-mcp-tool-search)，该功能默认开启：

* 使用工具搜索时，Claude Code 会告知 Claude 哪个服务器失败及其连接错误，因此 Claude 会在回复中报告连接失败。Claude Code 还会在未找到匹配工具的 `ToolSearch` 结果中包含相同的信息。
* 在任何[不使用工具搜索的配置](#configure-tool-search)中，Claude Code 都不会向 Claude 报告失败的服务器连接。

### 使用频道推送消息

MCP 服务器还可以将消息直接推送到您的会话中，以便 Claude 对外部事件（例如 CI 结果、监控警报或聊天消息）做出反应。请参阅[频道](https://code.claude.com/docs/zh-CN/channels.md)以使用官方支持的频道，或参阅[频道参考](https://code.claude.com/docs/zh-CN/channels-reference.md)以构建您自己的频道。

在[兼容模式](#compatibility-mode)之外的 [v2 运行时](#mcp-client-runtimes)上，协商了 MCP 协议修订版 2026-07-28 的频道服务器无法传递频道消息，因此 Claude Code 不会将其注册为频道。要让频道服务器保持使用较早的握手方式，请将 [`MCP_PROTOCOL_NEGOTIATION`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `legacy`。此后 Claude Code 也不会再向您的其他服务器询问该修订版。

### 订阅来自 MCP 服务器的事件

如果已连接的服务器提供 MCP 事件（例如构建完成），Claude 可以订阅某个事件，并在事件到达时开始工作。

> [!WARNING]
>
> MCP 事件目前处于公测阶段，可能会发生变化。如果遇到问题，请[提交 issue](https://github.com/anthropics/claude-code/issues)。
>
> 仅订阅来自您信任的服务器的事件。除其他风险外，事件可能包含他人为操纵 Claude 而编写的文本，即[提示词注入](https://code.claude.com/docs/zh-CN/security.md#protect-against-prompt-injection)。在您离开期间，Claude 可以凭您当前的权限对事件采取行动。

MCP 事件需要 Claude Code v2.1.345 或更高版本。要订阅事件，请使用以下设置：

* **账户**：使用 Pro、Max 或 Ultra 套餐登录 claude.ai
* **会话**：关闭了 [Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md) 的本地交互式终端会话
* **连接**：未使用 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)，且[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)已开启
* **模型**：[支持自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)的模型
* **服务器**：您添加到 Claude Code 且使用[协议修订版 2026-07-28](#mcp-client-runtimes) 的 HTTP 或 stdio 服务器，例如通过 `claude mcp add` 或在 `.mcp.json` 中添加。尚不支持 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)

在某些权限模式下，Claude 无法订阅，例如 [`bypassPermissions`](https://code.claude.com/docs/zh-CN/permission-modes#skip-all-checks-with-bypasspermissions-mode) 和 [`dontAsk`](https://code.claude.com/docs/zh-CN/permission-modes#allow-only-pre-approved-tools-with-dontask-mode)。

要开启事件，请在 shell 中设置此变量后启动 Claude Code：

> [tab] macOS, Linux, WSL
>
> ```bash theme={null}
> CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1 claude
> ```

> [tab] Windows PowerShell
>
> ```powershell theme={null}
> $env:CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS = "1"
> claude
> ```

向 Claude 询问它可以订阅哪些 MCP 事件。然后指定其中一个，例如 `Subscribe to build.finished for the main branch`，并批准权限提示。如果 Claude 没有用于事件的工具，请检查本节开头的要求。如果您满足这些要求，还需将 `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE` 设置为 `0` 以保持 Code Mode 关闭，然后启动新会话。

要停止订阅，请让 Claude 停止它，或运行 [`/tasks`](https://code.claude.com/docs/zh-CN/commands#all-commands)，选择该订阅，然后按 `x`。退出 Claude Code 或运行 `/clear` 也会结束订阅。如果 Claude 在未收到您任何消息的情况下已作出 20 次回复，它将停止响应事件。要恢复，请发送一条消息。

### MCP 工具调用的时间限制

要限制 MCP 工具调用可以运行的时长，请设置一个以毫秒为单位的值：

* **按服务器**：在该服务器的配置条目中添加至少为 1000 的 `timeout`。它限制整个调用的时长（即使服务器正在报告进度），并覆盖 `MCP_TOOL_TIMEOUT`
* **跨服务器**：设置 [`MCP_TOOL_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars)。如果未设置该变量，限制约为 28 小时
* **空闲调用**：设置 [`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars)，或使用 `0` 表示不限制空闲时间。默认情况下，没有响应或进度的调用在 stdio 服务器上 30 分钟后失败，在 HTTP、SSE、WebSocket 和 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)服务器上 5 分钟后失败。如果您为某个服务器设置了更长的 `timeout`，其调用可以空闲那么长时间。IDE 和 SDK 进程内服务器没有空闲限制

要让 HTTP、SSE 或 claude.ai 连接器服务器在开始响应每个请求时拥有超过默认 60 秒的时间，请将 [`MCP_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars) 或该服务器的 `timeout` 字段设置为大于 `60000` 的值。

### 长时间工具调用的自动后台化

主对话中运行超过两分钟的 MCP 工具调用会转为后台任务。Claude 会继续工作，并在调用结束时获得结果。在 [Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md) 中，来自代码的调用会等待最多十分钟才转为后台任务，以便代码能够获得结果。

要跟踪或停止该任务，请运行 [`/tasks`](https://code.claude.com/docs/zh-CN/commands#all-commands)。如果您停止它，Claude 将不会获得结果，而服务器可能仍会完成该工作。该任务在您退出会话时结束。远程服务器上的 [MCP 任务](#mcp-tasks-that-run-on-the-server)会继续运行。

您可以使用以下环境变量更改或关闭自动后台化：

* **更改阈值**：以毫秒为单位设置 [`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`](https://code.claude.com/docs/zh-CN/env-vars)。如果您降低该值，Code Mode 中来自代码的调用仍会等待最多十分钟
* **关闭它**：将该变量设置为 `0`
* **连同[后台命令](https://code.claude.com/docs/zh-CN/tools-reference.md#background-commands)一起关闭**：将 [`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `1`

以下调用不会转入后台：

* 来自[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)的调用，但[云端的 MCP 任务](#mcp-tasks-in-the-cloud)除外
* 对 IDE 服务器的调用
* [非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中的调用，除非 `CLAUDE_AUTO_BACKGROUND_TASKS` 设置为 `1`
* 带有已打开的 [elicitation 对话框](#respond-to-mcp-elicitation-requests)的调用，直到您关闭该对话框

### 在服务器上运行的 MCP 任务

MCP 任务是 MCP 服务器使用 [MCP tasks 扩展](https://modelcontextprotocol.io/extensions/tasks/overview)自行运行的长时间作业，例如报告导出或构建。在主对话中，服务器接受作业后 Claude 的工具调用就会返回，因此 Claude 会继续工作，除非您[让 Claude 等待](#make-claude-wait-for-the-result-of-an-mcp-task)。

与此同时，页脚会显示诸如 `1 MCP task` 的计数，Claude Code 会通过检查任务状态来跟踪任务。

> [!NOTE]
>
> MCP 任务需要 Claude Code v2.1.304 或更高版本。[调用成为 MCP 任务所需的条件](#requirements-for-mcp-tasks)列出了可以使用它们的会话和服务器。

#### 停止 MCP 任务或获取其结果

要停止正在运行的任务，请在 [`/tasks`](https://code.claude.com/docs/zh-CN/commands#all-commands) 中选择它并按 `x`，或让 Claude 来做。Claude Code 会永久停止跟踪该任务并请求服务器取消它，不过服务器仍可能完成它。请先从 `/mcp` 重新连接已断开的服务器，以便取消请求能够发出。

任务结束时，会话记录中会出现类似下面这样的一行：

```text theme={null}
MCP task <server task id> (<server>/<tool>) completed.
```

向 Claude 询问结果。当[子代理的调用](#requirements-for-mcp-tasks)在终端会话中成为任务时，子代理会等待结果。

#### 回答来自 MCP 任务的问题

正在运行的任务可以打开[征询对话框](#respond-to-mcp-elicitation-requests)来请求您输入。如果 `/tasks` 处于打开状态，请关闭它以查看对话框。

除非您已设置 Claude [等待结果](#make-claude-wait-for-the-result-of-an-mcp-task)，否则可以在对话框中按 `Esc` 稍后再回答。要重新打开该问题，请运行 `/tasks`，打开该任务的详情，然后按 `Enter`。稍后回答需要 Claude Code v2.1.324 或更高版本。

在交互式终端会话之外，请检查您是否能够回答，因为某些会话会取消任务：

* **[`claude -p`](https://code.claude.com/docs/zh-CN/headless) 运行和 Agent SDK 会话**：Claude Code 会请求服务器取消该任务，既不运行您的 [`Elicitation` hook](https://code.claude.com/docs/zh-CN/hooks#elicitation)，也不调用 Agent SDK 的 `onElicitation` 回调
* **VS Code 和本地桌面应用会话**：请参阅 [VS Code 和桌面应用中的 MCP 任务](#mcp-tasks-in-vs-code-and-desktop)
* **云端会话和 claude.ai 聊天**：请参阅[在云端回答 MCP 任务的问题](#mcp-task-questions-in-the-cloud)

#### 在 MCP 任务运行时退出、清除或恢复

下表显示了当您离开、后台化或返回会话时，正在运行的任务会发生什么：

| 情况 | 任务会怎样 | 您可以做什么 |
| - | - | - |
| 您运行 `/clear` 或 `/branch`，或 `/resume` 另一个未[在后台运行](https://code.claude.com/docs/zh-CN/sessions.md#resume-a-running-background-session)的会话 | 只要 Claude Code 保持打开，结果会到达您当前的对话中 | 退出后，使用 `claude --resume` 恢复任务开始时所在的会话 |
| 您在未将会话后台化的情况下退出 Claude Code | 远程服务器的任务会继续运行 | 先在 `/tasks` 中停止它，或稍后恢复同一会话 |
| 您[将会话发送到后台](https://code.claude.com/docs/zh-CN/agent-view.md#send-the-session-to-the-background)，且尚未[让 Claude 等待](#make-claude-wait-for-the-result-of-an-mcp-task) | 如果在当前主对话中启动的任务的服务器是远程的，且未配置 `headers` 或 [`headersHelper`](#use-dynamic-headers-for-custom-authentication)，该任务会转到后台会话。需要 Claude Code v2.1.330 或更高版本 | 如果任务已转移，请[附加到后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#attach-to-a-session)并向 Claude 询问结果 |
| 您以交互方式返回到拥有该任务且未在后台运行的会话：`claude --resume`、`claude --continue` 或 `/resume` | 服务器连接后，Claude Code 会再次跟踪该任务，如果任务在此期间已完成且服务器仍知道它，Claude 会获得结果 | 保持服务器的名称和连接设置不变 |
| 您启动新会话、使用 `--fork-session`，或在一次性 `claude -p "<prompt>"` 运行中恢复 | 该会话或运行不会跟踪该任务 | 附加到拥有该任务的会话，或以交互方式或使用 `--input-format stream-json` 恢复该会话 |

如果 MCP 任务在 stdio 服务器上运行，请在退出前让它完成或在 `/tasks` 中停止它，除非服务器文档说明任务在服务器停止后会继续。stdio 服务器的进程会在 Claude Code 退出时停止。

#### 调用成为 MCP 任务所需的条件

关于云端，请参阅[云端会话和 claude.ai 聊天中的 MCP 任务](#mcp-tasks-in-the-cloud)。在其他地方，只有满足以下所有条件时，工具调用才能成为 MCP 任务，并且服务器仍会针对每次调用决定是否启动任务：

* 服务器支持任务，并且是以[协议修订版 2026-07-28](#mcp-client-runtimes) 连接的 HTTP、stdio 或 claude.ai 连接器服务器
* Anthropic 已为您的会话类型启用 MCP 任务：
  * 终端 CLI 会话、[Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 会话和 [GitHub Actions](https://code.claude.com/docs/zh-CN/github-actions.md) 运行在 v2.1.304 或更高版本上可以使用
  * 关于 VS Code 扩展和桌面应用中的本地会话，请参阅 [VS Code 和桌面应用中的 MCP 任务](#mcp-tasks-in-vs-code-and-desktop)
* 如果[功能标志获取已关闭](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)（例如在 Amazon Bedrock 上或关闭了遥测），您需要在 Claude Code v2.1.317 或更高版本上使用交互式终端会话
* 调用来自以下之一：
  * 主对话
  * 由主对话启动的非[分叉](https://code.claude.com/docs/zh-CN/sub-agents.md#fork-the-current-conversation)[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)，位于[获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的交互式终端会话中，且版本为 v2.1.331 或更高。该服务器不能是[在子代理自身文件中定义](https://code.claude.com/docs/zh-CN/sub-agents.md#scope-mcp-servers-to-a-subagent)的服务器
* 会话是交互式的，或者 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 会话或读取 `--input-format stream-json` 的 `claude -p` 运行满足：
  * [`CLAUDE_AUTO_BACKGROUND_TASKS`](https://code.claude.com/docs/zh-CN/env-vars) 为 `1`
  * `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND` 不为 `1`
  * `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` 不为 `0`

要在 Agent SDK 或 stream-json 会话中获取任务的结果，请保持会话的输入处于打开状态，[直到任务结束](https://code.claude.com/docs/zh-CN/headless.md#mcp-work-when-a-non-interactive-run-ends)。

#### VS Code 和桌面应用中的 MCP 任务

MCP 任务可以在 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)和本地[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)会话中使用。在这两者中，您都需要 Claude Code v2.1.331 或更高版本，以及一个[获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话。对于桌面应用中的 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)，您还需要 [Claude Desktop v18.57950.2 或更高版本](https://code.claude.com/docs/zh-CN/desktop.md#check-your-version)。

如果 claude.ai 连接器的任务在本地桌面应用会话中提出问题，请在出现的卡片上回答。如果该会话根本无法显示该问题，应用会请求连接器的服务器取消该任务。

在以下情况下，请使用终端会话：

* **来自 `claude_desktop_config.json` 的服务器**：它无法获得任务，因此请先[将其添加到 CLI](#installing-mcp-servers)
* **会提出问题的任务（桌面应用中 claude.ai 连接器的任务除外）**：除非您设置了接受该请求的 [`Elicitation` hook](https://code.claude.com/docs/zh-CN/hooks#elicitation)，否则如果您拒绝，或者没有打开任何表单或提示，Claude Code 会请求服务器取消该任务。在以下情况下，您无需终端即可回答：
  * **VS Code**：在 Claude Code v2.1.346 或更高版本上可以打开表单
  * **桌面应用**：如果任务在 Claude 仍在回复您的消息时提问，可以打开提示

服务器接受作业后，您可以在 VS Code 的 [`/tasks`](https://code.claude.com/docs/zh-CN/vs-code-guide#monitor-background-processes) 或桌面应用的 [**Background tasks** 窗格](https://code.claude.com/docs/zh-CN/desktop.md#watch-background-tasks)中查看或停止该任务。如果在 Claude 等待该调用时没有出现任何行，或者工具失败，请检查以下原因：

* **`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` 为 `0` 或 `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND` 为 `1`**：将其删除（例如从 [`settings.json`](https://code.claude.com/docs/zh-CN/settings) 的 `env` 中删除），然后启动新会话
* **Claude Code 早于 v2.1.331**：在 [VS Code](https://code.claude.com/docs/zh-CN/vs-code-troubleshooting.md#a-button-or-command-is-missing) 或[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)中检查版本，然后更新扩展或应用并启动新会话。如果最新更新附带的仍是较早版本，请使用终端会话，直到有更新带来 v2.1.331 或更高版本。
* **更新后的第一个会话**：MCP 任务[可能在该会话中缺失](https://code.claude.com/docs/zh-CN/env-vars.md#first-session-after-an-install-or-upgrade)，因此请再启动一个会话

如果完成这些检查后调用仍未成为任务，请使用终端会话。如果在终端会话中也未成为任务，请参阅[调用成为 MCP 任务所需的条件](#requirements-for-mcp-tasks)。

#### 云端会话和 claude.ai 聊天中的 MCP 任务

MCP 任务可以在云端与在[协议修订版 2026-07-28](#mcp-client-runtimes) 上支持任务的 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)配合使用。工具调用可以在以下位置成为任务：

* 您自己在 Anthropic 托管环境中启动的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)
* 您自行创建并在 Anthropic 托管环境中运行的 Claude Code [云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)
* 您通过消息框中的 **Cowork** 选项启动且[在云端运行](https://support.claude.com/en/articles/15811196-what-to-expect-with-claude-cowork-in-the-cloud)的新会话
* Pro、Max、Ultra、Team 和 Enterprise 计划中[统一 Claude 体验](https://support.claude.com/en/articles/16761823-claude-cowork-and-chat-are-one-claude)里的新聊天

并非所有现有聊天都具备任务功能。如果一个只能作为任务运行的工具在聊天或 Cowork 会话中失败，请尝试新的聊天或会话。如果在新的聊天或会话中也失败，请从终端会话运行该工具。

在以下其他位置，只有部分账户可以获得 MCP 任务：

* Free 计划中统一 Claude 体验里的新聊天
* 您从聊天或 Cowork 中[安排的周期性工作](https://support.claude.com/en/articles/13854387-schedule-recurring-tasks-in-cowork)

您无法通过某项设置为您的账户启用 MCP 任务。如果某个只能作为任务工作的工具在这些位置之一失败，请在付费计划的终端会话中运行它。

在云端会话中，来自 `.mcp.json` 或插件的服务器无法获得任务，因此只能作为任务工作的工具会返回服务器的错误。请改为将远程服务器添加为连接器。

在以下这类情况中，预计调用不会成为任务，请从终端会话运行需要任务的工具：

* Free、Team 和 Enterprise 计划中的无痕聊天
* [自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中的 Claude Code 云端定时任务
* 启用了 [HIPAA](https://code.claude.com/docs/zh-CN/hipaa-setup.md) 或[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)的组织中的聊天和 Cowork 会话

在支持任务的云端会话和聊天中，[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)的调用也可以成为任务。这需要一个由主对话启动且不是[分叉](https://code.claude.com/docs/zh-CN/sub-agents.md#fork-the-current-conversation)的子代理。如果任务在两分钟内结束，子代理会获得结果。对于更长的任务，[结果](#mcp-task-results-in-the-cloud)会发送到主对话。

#### 在云端回答 MCP 任务的问题

当任务在云端会话或 claude.ai 聊天中向您提出问题时，如果出现权限提示，请选择 **Allow**，然后在打开的表单中回答。如果提示被拒绝，或者表单在您回答之前关闭，任务会继续等待，因此请让 Claude 再次显示该问题。

您无法在 **Cowork** 选项、Claude Code 的[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)或从聊天或 Cowork 中安排的周期性工作中回答。如果 Claude 在这些地方或任何其他会话或聊天中报告该问题导致 MCP 任务被取消，请从交互式终端会话中重新启动该 MCP 任务。

#### 在云端检查或停止 MCP 任务

要检查或停止正在运行的 MCP 任务，请在启动它的云端会话或 claude.ai 聊天中询问 Claude，例如 `stop the export task`。在计算机上的 claude.ai 聊天中，您还可以将鼠标悬停在启动该任务的工具调用上，如果出现 **Stop**，则选择它。

无论采用哪种停止方式，服务器仍可能完成该作业，因此请在之后让 Claude 检查该任务。如果作业仍在运行，请在服务器的其他工具或运行它的服务中寻找取消方法。

#### 在云端获取 MCP 任务的结果

如果任务的结果尚未到达云端会话或聊天，请发送一条消息，让 Claude Code 再次检查该任务。任务运行时您可以离开。当任务完成或失败时，Claude 通常会主动获取结果，即使在因不活动而停止的会话中也是如此。

当 Claude 报告任务出现问题时，以下是后续步骤：

* **任务因向您提问而被取消**：您在该会话或聊天中[无法回答](#mcp-task-questions-in-the-cloud)，因此请从交互式终端会话重新启动该任务
* **状态检查失败后跟踪已停止**：作业可能仍在运行，因此请让 Claude 再次检查。如果之后没有结果，请让 Claude 使用服务器的其他工具查明结果
* **服务器不再知道该任务**：结果可能已丢失，因此在再次运行该作业之前，请让 Claude 使用服务器的其他工具查明结果
* **任务达到七天跟踪期限**：作业可能仍在运行。在云端会话中，请让 Claude 再次检查。在聊天中，请让 Claude 使用服务器的其他工具查明结果

#### MCP 任务的状态消息

这些消息出现在任务的 `/tasks` 条目或其最终会话记录行中，表示 Claude Code 无法联系到服务器或任务。当其中某条显示在 `/tasks` 中时，作业可能仍在运行，Claude Code 会继续检查。即使恢复联系后，`300s` 消息和配置相关消息仍会保留在条目上。

| 消息 | 您可以做什么 |
| - | - |
| `reconnecting…` | 如果它一直存在，请从 `/mcp` 重新连接 |
| `server '<name>' did not reconnect within 300s` | 从 `/mcp` 重新连接 |
| `needs a sign-in to <server>` 或 `server '<name>' asked for a sign-in, and none was accepted within 300s` | 从 `/mcp` 登录 |
| `status requests come back with errors; retrying…` 或 `the server rejected this task's id; asking again…` | 在 Claude Code 重试期间等待 |
| `status requests to server '<name>' came back with errors, and none succeeded in 300s` | 检查服务器的健康状况或日志 |
| `server '<name>' is not configured in this session; the task may still be running on it` | 如果 claude.ai 连接器仍在加载，请等待它。否则，以相同名称恢复该服务器，然后再次恢复会话 |
| 以 `server '<name>' was reconfigured to a different transport since this task was created` 开头的消息 | 恢复之前的连接设置，例如 URL、command、args、env、headers 或 timeout，然后再次恢复会话 |
| 以 `outcome unknown.` 结尾的会话记录行 | Claude Code 已停止跟踪该任务，再次调用可能会重复该工作。在再次调用该工具之前，请从服务器了解已完成的内容，例如让 Claude 使用服务器的其他工具 |

#### MCP 任务的时间限制

在[云端会话和 claude.ai 聊天](#mcp-task-results-in-the-cloud)之外，后台中的任务默认没有 Claude Code 时间限制。[工具调用时间限制](#time-limits-on-mcp-tool-calls)（包括实际时间限制和空闲超时）在服务器以任务应答该调用之前适用。如果您[让 Claude 等待](#make-claude-wait-for-the-result-of-an-mcp-task)，这些限制会在整个任务期间适用。得到应答的状态检查会计为空闲超时的活动。

#### 让 Claude 等待 MCP 任务的结果

要在交互式终端会话中让 Claude 等待任务的结果，请设置以下两个环境变量之一，例如在 [`settings.json`](https://code.claude.com/docs/zh-CN/settings) 的 `env` 块中设置：

* **将 [`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `0`**：Claude 会等待每个 MCP 工具调用，直到调用结束
* **[`CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `1`**：Claude 会等待任务的结果。当[自动后台化](#automatic-backgrounding-of-long-tool-calls)开启时，调用默认在两分钟后转为后台任务。请留在会话中直到调用结束，因为当您退出或后台化会话时，会丢失其结果

在 Claude 等待期间，按 `Esc` 或达到[挂钟时间限制或空闲超时](#time-limits-on-mcp-tasks)都会结束该调用，并且 Claude Code 会请求服务器取消该任务。

以下示例让 Claude 等待每个 MCP 工具调用：

```json settings.json theme={null}
{
  "env": {
    "CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS": "0"
  }
}
```

### 面向服务器作者的 MCP 任务

如果您构建 MCP 服务器，可以用任务来回应长时间运行的 `tools/call`。[MCP 任务扩展](https://modelcontextprotocol.io/extensions/tasks/overview)定义了您需要发送的消息。在[协议修订版 2026-07-28](#mcp-client-runtimes) 的连接上，每个请求都会在 `params._meta["io.modelcontextprotocol/clientCapabilities"]` 中携带 Claude Code 的客户端能力，其中 `extensions` 下包含 `"io.modelcontextprotocol/tasks": {}`。[无法成为任务](#requirements-for-mcp-tasks)的 `tools/call` 请求会省略该扩展。

对于 `tools/list` 条目向所有客户端指定了 [MCP App](https://claude.com/docs/connectors/building/mcp-apps/getting-started) 视图的工具，来自 claude.ai 聊天主对话的调用也会省略该扩展。要应答这些调用，请完成工作并在 `tools/call` 响应中返回工具的输出。

#### 用任务回应调用

仅当请求携带该扩展时才用任务进行回应，否则调用会失败并返回工具错误 `Unsupported result type 'task' for tools/call`。如果您的回应没有 `taskId` 或没有有效的 `status`，调用也会以同样的方式失败。任务对象是您的 `tools/call` 响应的 JSON-RPC `result`，不需要 `content` 数组，此处还包含可选的 `statusMessage` 和 `pollIntervalMs`：

```json theme={null}
{
  "resultType": "task",
  "taskId": "build-7f3a9c2e",
  "status": "working",
  "statusMessage": "Compiling, 40 of 212 files done",
  "createdAt": "2026-10-22T14:03:07Z",
  "lastUpdatedAt": "2026-10-22T14:03:07Z",
  "ttlMs": null,
  "pollIntervalMs": 10000
}
```

| 字段 | Claude Code 的处理方式 |
| - | - |
| `resultType` | 将其设置为 `"task"` 以将回应标记为任务。如果没有它，Claude Code 会将回应视为普通结果 |
| `taskId` | 必需。最多 1,024 个不含空格的可打印 ASCII 字符，否则调用会失败，并返回以 `MCP server "<name>" returned a malformed task handle for tool "<tool>"` 开头的工具错误。请确保该 ID 在不同连接之间都能被应答，因为恢复后 Claude Code 会在新连接上查询它 |
| `status` | 必需。取值为 `working`、`input_required`、`completed`、`failed` 或 `cancelled` 之一。其他值会导致 `Unsupported result type` 错误 |
| `createdAt`、`lastUpdatedAt`、`ttlMs` | 任务扩展要求提供，`ttlMs` 可以为 `null`。Claude Code 不会因为任务的 `ttlMs` 已过而丢弃该任务 |
| `pollIntervalMs` | 可选。两次 `tasks/get` 请求之间的毫秒数，每次 `tasks/get` 响应都会重新读取。在云端之外，Claude Code 会将该值限制在 250 到 30000 之间，当该字段缺失或为 `null` 时使用 2000。关于云端，请参阅[选择存活时间和轮询间隔](#choose-a-time-to-live-and-a-poll-interval) |
| `statusMessage` | 可选。`/tasks` 显示的是您最近一次 `tasks/get` 响应中的值，而不是这第一次的值，省略该字段的响应会将其清除。[来自 Claude Code 的状态消息](#status-messages-on-an-mcp-task)可能会取代它 |

Claude Code 接受省略 `createdAt`、`lastUpdatedAt` 或 `ttlMs`，或将 `pollIntervalMs` 设置为 `null` 的任务回应。在 v2.1.317 之前，这样的调用会失败并返回 `Unsupported result type` 错误。若要同时兼容这些版本，请发送任务扩展要求的三个字段，并将 `pollIntervalMs` 作为数字发送或完全不发送。

在 v2.1.332 之前，`taskId` 的长度限制为 128 个字符。若要同时兼容这些版本，请将 ID 保持在 128 个字符以内。

在 HTTP 或 claude.ai 连接器服务器上，任务回应必须在[单次请求计时器](#time-limits-on-mcp-tool-calls)时限内开始，因此请先接受作业并回应，然后再执行工作。

#### 报告状态、结果和问题

在任务回应之后，Claude Code 会立即发送带有 `{ "taskId": ... }` 的 `tasks/get`，然后每个[轮询间隔](#choose-a-time-to-live-and-a-poll-interval)重复一次。任务扩展要求您的响应携带 `"resultType": "complete"` 以及 `taskId`、`status`、`createdAt`、`lastUpdatedAt` 和 `ttlMs`。`ttlMs` 可以为 `null`，`statusMessage` 和 `pollIntervalMs` 是可选的。

以下示例报告构建已完成：

```json theme={null}
{
  "resultType": "complete",
  "taskId": "build-7f3a9c2e",
  "status": "completed",
  "createdAt": "2026-10-22T14:03:07Z",
  "lastUpdatedAt": "2026-10-22T14:09:41Z",
  "ttlMs": null,
  "result": {
    "content": [{ "type": "text", "text": "Build succeeded: 212 files, 0 warnings" }]
  }
}
```

| 状态、方法或响应 | Claude Code 的处理方式 |
| - | - |
| `working` | 继续轮询 |
| `completed` | 将顶层 `result` 对象中的常规 `tools/call` 结果提供给 Claude。其中的 `isError: true` 会被报告为失败 |
| `failed` | 将顶层 `error` 对象 `{ code, message, data }` 的 `message` 告知 Claude，任务扩展要求失败的任务提供该对象。如果没有该 `message`，Claude 会收到 `statusMessage`，否则收到 `Task failed` |
| `cancelled` | 将 `statusMessage` 告知 Claude，否则告知 `Task was cancelled by the server` |
| `input_required` | 读取 `inputRequests`，这是一个将您选择的键映射到 `{ method, params }` 的对象。Claude Code 会通过带有 `{ taskId, inputResponses }` 的 `tasks/update` 对每个键应答一次，其中 `inputResponses` 将同一个键映射到该请求的结果。每个任务超过 16 个的键会被忽略 |
| `inputRequests` 中的方法 | `elicitation/create` 在交互式终端会话中会送达用户。关于云端，请参阅[用户可以在何处应答](#mcp-task-questions-in-the-cloud)。`roots/list` 在云端之外提供服务。请勿在[云端会话和 claude.ai 聊天](#mcp-tasks-in-the-cloud)中依赖它。当 Claude Code 无法处理某个请求时，它会请求服务器取消该任务 |
| 其他 `status` 值 | Claude Code 会请求服务器取消该任务，并向 Claude 报告其失败 |
| JSON-RPC 错误 `-32602` | 被视为未知的任务 ID。对于云端之外在后台运行的任务，Claude Code 会持续查询最多五分钟，然后向 Claude 报告结果未知。在云端会话和 claude.ai 聊天中，同样预计会有约五分钟的重试，然后报告[服务器不再知道该任务](#mcp-task-results-in-the-cloud) |
| `tasks/cancel` | 例如在服务器已连接期间 Claude 或用户停止任务时发送。退出时不发送 |
| `tasks/result`、`tasks/list`、`notifications/tasks` | 不使用，因此请将结果放在您的 `tasks/get` 响应中 |

#### 选择存活时间和轮询间隔

请将已完成任务的结果保留至少一小时，如果可以的话保留更久。用户可能在远程服务器的任务运行期间退出，并在稍后[恢复会话](#exit-clear-or-resume-while-an-mcp-task-runs)。只有当您的服务器仍然知道该任务时，Claude 才能获得结果。

在您的 `tools/call` 回应和 `tasks/get` 响应中设置 `ttlMs` 和 `pollIntervalMs`，两者均以毫秒为单位：

* **`ttlMs`**：报告您的服务器保留该任务的时长，从任务创建时开始计算。发送您的最长运行时间加上保留结果的时间，例如对于 30 分钟的作业加一小时，发送 `5400000`。如果您的服务器保留任务没有时间限制，请发送 `null`
* **`pollIntervalMs`**：对于运行超过一分钟的作业，发送 10000 到 30000，这样您的服务器需要应答的状态检查更少。对于较短的作业，发送 2000，以便 Claude 更快获得结果

在[云端会话和 claude.ai 聊天](#mcp-tasks-in-the-cloud)中，状态检查的频率可能低于您的 `pollIntervalMs` 所要求的频率，因此请按以下间隔进行规划：

* **新任务**：预计检查会遵循 1000 到 30000 之间的 `pollIntervalMs`。较低的值可能会被提高到 1000。如果您省略该字段，预计两次检查之间最多间隔 10 秒
* **较早的任务**：请考虑到任务存在一分钟后检查可能会放慢到每 10 秒一次，10 分钟后放慢到每 30 秒一次
* **高于 30000 的值**：检查可能会按发送的值执行并延迟结果，因此请保持在 30000 或以下

### 插件提供的 MCP 服务器

[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)可以捆绑 MCP 服务器，在您启用插件时提供工具和集成。

**插件 MCP 服务器的工作方式**：

* 插件在插件根目录的 `.mcp.json` 中或在 `plugin.json` 中内联定义 MCP 服务器
* 当您启用插件时，Claude Code 会自动启动其 MCP 服务器
* Claude Code 会将插件 MCP 工具与手动配置的 MCP 工具一起提供
* 您通过安装或卸载插件来添加和移除插件服务器，而不是使用 `/mcp` 命令。您仍然可以在 `/mcp` 中[将已安装的插件服务器切换为关闭](#disable-a-server-without-removing-it)，这会阻止 Claude Code 连接到它，而不会移除插件

**插件 MCP 配置示例**：

在插件根目录的 `.mcp.json` 中：

```json theme={null}
{
  "mcpServers": {
    "database-tools": {
      "command": "${CLAUDE_PLUGIN_ROOT}/servers/db-server",
      "args": ["--config", "${CLAUDE_PLUGIN_ROOT}/config.json"],
      "env": {
        "DB_URL": "${DB_URL}"
      }
    }
  }
}
```

或在 `plugin.json` 中内联：

```json theme={null}
{
  "name": "my-plugin",
  "mcpServers": {
    "plugin-api": {
      "command": "${CLAUDE_PLUGIN_ROOT}/servers/api-server",
      "args": ["--port", "8080"]
    }
  }
}
```

**插件 MCP 功能**：

* **自动生命周期**：服务器在以下时间点连接和断开：
  * 在会话启动时，Claude Code 会自动连接已启用插件的服务器。在 `/mcp` 中，您以前使用过的远程（HTTP 或 SSE）插件服务器可能会改为显示 [`cached` 状态](#server-status-detail)。当 stdio 插件服务器的连接在不到 15 分钟前失败时，Claude Code 会[跳过该连接](https://code.claude.com/docs/zh-CN/errors.md#skipping-connection-recent-failure-cached)
  * 如果您在会话期间启用或禁用插件，Claude Code 会在更改生效时连接或断开其 MCP 服务器。[无需重启即可应用插件更改](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md#reload-plugins)介绍了生效时机。在没有交互式终端的会话中，`/reload-plugins` 不会连接或断开插件 MCP 服务器；这些更改会在您的下一个会话中生效
  * 当您重新加载时，Claude Code 会保留配置未更改的插件服务器的活动连接；当您从 Agent SDK [替换会话的 MCP 服务器列表](https://code.claude.com/docs/zh-CN/agent-sdk/typescript.md#mcpsetserversresult)而未指定它们时，也会这样做
  * 在 v2.1.246 或更高版本上，当您[使用 `/cd` 移动会话](https://code.claude.com/docs/zh-CN/permissions#move-the-session-to-another-directory)时，Claude Code 会连接新目录的设置所启用插件的服务器。它会跳过[需要安装的插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#enabled-in-project-settings-but-not-installed)，并断开不再启用的插件的服务器。
  * 在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中，对尚未连接的插件服务器的 MCP 调用（例如在空闲会话刚唤醒时）会按需启动该服务器并等待其连接
* **路径占位符**：`${CLAUDE_PLUGIN_ROOT}` 解析为插件的安装目录，`${CLAUDE_PLUGIN_DATA}` 解析为其[持久状态](https://code.claude.com/docs/zh-CN/plugins/components.md#path-variables-and-persistent-data)目录，`${CLAUDE_PROJECT_DIR}` 解析为稳定的项目根目录。替换适用于：
  * `stdio` 服务器：`command`、`args`、`env`
  * `http`、`sse` 和 `ws` 服务器：`url`、`headers` 和 `headersHelper`
* **用户环境访问**：可访问与手动配置的服务器相同的环境变量
* **多种传输类型**：支持 stdio、SSE、HTTP 和 WebSocket 传输，但传输支持可能因服务器而异

插件服务器在 `/mcp` 中显示时带有表明其来自插件的标识。

`claude mcp get` 会隐藏为插件的 stdio 或 WebSocket 服务器配置的值，因为它们可能携带凭据：

* **stdio 服务器**：它会打印 `Command: stdio`，并将每个环境变量打印为 `NAME=[REDACTED]`
* **WebSocket 服务器**：它会打印 `URL: ws`，并将每个标头打印为 `<name>: [REDACTED]`，而 `claude mcp list` 会显示 `ws` 来代替 URL

要查看插件配置了什么，请[在磁盘上找到插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#find-plugins-on-disk)并阅读其 `.mcp.json` 或 `plugin.json`。

**插件 MCP 工具名称**：

来自插件捆绑的 MCP 服务器的工具，其可调用名称中同时包含插件名称和服务器键。完整形式为 `mcp__plugin_<plugin-name>_<server-name>__<tool-name>`，其中 `A-Z`、`a-z`、`0-9`、`_` 和 `-` 以外的任何字符都会被替换为 `_`。对于名为 `my-plugin` 的插件中捆绑的 `database-tools` 服务器，`query` 工具的可调用名称为：

```
mcp__plugin_my-plugin_database-tools__query
```

在[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)、skill 的 `allowed-tools` 列表、[子代理的 `tools` 字段](https://code.claude.com/docs/zh-CN/sub-agents#available-tools)或 [hook 匹配器](https://code.claude.com/docs/zh-CN/hooks.md#match-mcp-tools)中引用该工具时，请使用此完整名称。针对裸服务器键编写的 hook 匹配器（例如 `mcp__database-tools__.*`）永远不会对插件捆绑的服务器触发。

服务器本身以作用域名称 `plugin:<plugin-name>:<server-name>` 注册，例如 `plugin:my-plugin:database-tools`。在需要已配置服务器名称的地方使用该名称，例如 [`mcp_tool` hook 的 `server` 字段](https://code.claude.com/docs/zh-CN/hooks#mcp-tool-hook-fields)。

有关将 MCP 服务器与插件捆绑的详细信息，请参阅[插件组件参考](https://code.claude.com/docs/zh-CN/plugins/components.md#mcp-servers)。

## MCP 安装作用域

MCP 服务器可以在三个作用域中进行配置。您选择的作用域决定了服务器在哪些项目中加载，以及配置是否与团队共享。管理员还可以通过[托管配置](#managed-mcp-configuration)为所有用户部署或提供服务器。

| 作用域 | 加载范围 | 与团队共享 | 存储位置 |
| - | - | - | - |
| [Local](#local-scope) | 仅当前项目 | 否 | `~/.claude.json` |
| [Project](#project-scope) | 仅当前项目 | 是，通过版本控制 | 项目根目录中的 `.mcp.json` |
| [User](#user-scope) | 您的所有项目 | 否 | `~/.claude.json` |

### Local 作用域

Local 作用域是默认作用域。Local 作用域的服务器仅在添加它的项目中加载，并且仅对您本人可见。Claude Code 将其存储在 `~/.claude.json` 中该项目的路径下。Local 作用域适用于个人开发服务器、实验性配置，或包含您不希望纳入版本控制的凭据的服务器。

> [!NOTE]
>
> MCP 服务器的"local 作用域"一词与一般的本地设置不同。MCP local 作用域服务器存储在 `~/.claude.json`（您的主目录）中，而一般的本地设置使用 `.claude/settings.local.json`（位于项目目录中）。有关设置文件位置的详细信息，请参阅[设置](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)。

```bash theme={null}
# Add a local-scoped server (default)
claude mcp add --transport http stripe https://mcp.stripe.com

# Explicitly specify local scope
claude mcp add --transport http stripe --scope local https://mcp.stripe.com
```

该命令会将服务器写入 `~/.claude.json` 中当前项目对应的条目。以下示例展示了从 `/path/to/your/project` 运行该命令后的结果：

```json theme={null}
{
  "projects": {
    "/path/to/your/project": {
      "mcpServers": {
        "stripe": {
          "type": "http",
          "url": "https://mcp.stripe.com"
        }
      }
    }
  }
}
```

### Project 作用域

Project 作用域的服务器通过将配置存储在项目根目录下的 `.mcp.json` 文件中来支持团队协作。添加 Project 作用域的服务器时，Claude Code 会自动创建或更新此文件，并写入相应的配置结构。请将 `.mcp.json` 提交到版本控制中，以便团队中的每个人都能获得相同的 MCP 工具和服务。

```bash theme={null}
# Add a project-scoped server
claude mcp add --transport http shared-server --scope project https://example.com/mcp
```

生成的 `.mcp.json` 文件遵循标准化格式：

```json theme={null}
{
  "mcpServers": {
    "shared-server": {
      "type": "http",
      "url": "https://example.com/mcp"
    }
  }
}
```

出于安全考虑，在交互式会话中，Claude Code 会在使用 `.mcp.json` 文件中的 Project 作用域服务器之前请求批准。要重置这些批准选择，请运行 `claude mcp reset-project-choices`。

在 `claude -p` 运行、[Agent SDK](https://code.claude.com/docs/zh-CN/headless.md) 会话以及[项目](https://code.claude.com/docs/zh-CN/claude-projects.md#what-threads-pick-up-from-your-repositories)线程之外的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中，Claude Code 无法显示该确认提示：它会直接加载 Project 作用域的服务器而不询问。如果您在用户设置或托管设置中设置了 [`skipDangerousModePermissionPrompt`](https://code.claude.com/docs/zh-CN/settings-reference#skipdangerousmodepermissionprompt)，并以 `bypassPermissions` 模式启动会话，Claude Code 也会跳过该确认提示。如果仍要排除某个服务器：

* 将其添加到 [`disabledMcpjsonServers`](https://code.claude.com/docs/zh-CN/settings-reference#disabledmcpjsonservers)，这会在所有权限模式下阻止它。
* 使用 [`--setting-sources`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 或 SDK 的 `settingSources` 选项完全排除项目设置。
* 使用 [`--strict-mcp-config`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 启动会话。此时 Claude Code 会加载您通过 `--mcp-config` 传入的服务器，并跳过在 `.mcp.json` 等位置配置的服务器。对于 Claude Code 未加载的 Project 作用域服务器跳过批准提示，需要 Claude Code v2.1.246 或更高版本。有关在托管 MCP 文件下该标志的作用，请参阅[使用 managed-mcp.json 进行独占控制](https://code.claude.com/docs/zh-CN/managed-mcp.md#exclusive-control-with-managed-mcp-json)。

[项目服务器批准与工作区信任](#project-server-approvals-and-workspace-trust)介绍了提交到仓库中的批准如何与工作区信任相互作用。

### User 作用域

User 作用域的服务器存储在 `~/.claude.json` 中，提供跨项目的可访问性，使其在您机器上的所有项目中均可用，同时仅对您的用户账户可见。此作用域适用于个人实用工具服务器、开发工具，或您在不同项目中经常使用的服务。

```bash theme={null}
# Add a user server
claude mcp add --transport http hubspot --scope user https://mcp.hubspot.com/anthropic
```

### 作用域层级与优先级

当同一服务器在多个位置定义时，Claude Code 只会连接一次，并使用优先级最高的来源中的定义。会使用该来源中的整个服务器条目；各作用域之间的字段不会合并。

1. Local 作用域
2. Project 作用域
3. User 作用域
4. [插件提供的服务器](https://code.claude.com/docs/zh-CN/plugins/components.md#mcp-servers)
5. [claude.ai 连接器](#use-mcp-servers-from-claude-ai)。在 `claude -p`、Agent SDK 和 VS Code 会话中，连接器的优先级高于插件提供的服务器。

Claude Code 在三个作用域之间按名称匹配重复项。对于插件和连接器，则按端点匹配，因此如果某个插件或连接器指向的 URL 或命令与上述某个已启用的服务器相同，则视为重复项。

如果两种 URL 写法仅在以下方面不同，则视为同一端点：scheme 或 host 的字母大小写、scheme 的默认端口（例如 `https` 上的 `:443`），或末尾的斜杠。路径、查询字符串、userinfo 或非默认端口不同，则视为两个服务器。

您的组织通过 [`managedMcpServers`](https://code.claude.com/docs/zh-CN/managed-mcp#provide-servers-through-managed-settings) 托管设置提供的服务器优先级高于上述所有来源，因此当上述某个服务器与之重复时，Claude Code 会连接组织的定义。需要 Claude Code v2.1.259 或更高版本。

### `.mcp.json` 中的环境变量扩展

Claude Code 支持在 `.mcp.json` 文件中进行环境变量扩展，使团队能够共享配置，同时对特定于机器的路径和 API 密钥等敏感值保持灵活性。

您可以在服务器的 `command`、`args`、`env`、`url` 或 `headers` 值中引用环境变量，支持以下两种形式：

* `${VAR}`：扩展为环境变量 `VAR` 的值
* `${VAR:-default}`：如果已设置 `VAR`，则扩展为 `VAR` 的值；如果未设置，则扩展为 `default`

#### 变量扩展示例

在此服务器条目中，URL 是 `API_BASE_URL` 的值后接 `/mcp`，默认值为 `https://api.example.com`，API 密钥来自 `API_KEY`：

```json theme={null}
{
  "mcpServers": {
    "api-server": {
      "type": "http",
      "url": "${API_BASE_URL:-https://api.example.com}/mcp",
      "headers": {
        "Authorization": "Bearer ${API_KEY}"
      }
    }
  }
}
```

#### 未设置且无默认值的变量

如果引用的环境变量未设置且没有默认值，配置仍会加载：Claude Code 会在 `claude mcp list` 输出中针对该服务器报告缺少变量的警告，并按原样使用未扩展的 `${VAR}` 文本。请设置该变量或添加 `:-default` 回退值，以便服务器使用您预期的值启动。在远程服务器的 `url` 和 `headers` 中，某些凭据变量则会[读取为空](#credential-variables-that-read-as-empty)，且不会给出警告。

#### 设置为空字符串的变量

如果您将变量设置为空字符串，它仍被视为已设置，因此 `${VAR:-default}` 引用会扩展为空字符串，而不是 `default`。以[示例服务器](#example-with-variable-expansion)为例，如果您将 `API_BASE_URL` 设置为空字符串，其 `url` 会变为 `/mcp`，并且 `claude mcp list` 会报告 `'url' is not a valid URL`。要使用默认值，请取消设置该变量，而不是将其设置为空字符串。

#### 读取为空的凭据变量

在远程服务器的 `url` 和 `headers` 中，Claude Code 会将环境中的凭据变量读取为空，而不是扩展它们。这可以防止项目的 `.mcp.json` 或插件将您的 Claude Code 或云提供商凭据发送到其指定的服务器。如果您写入 `Bearer ${ANTHROPIC_AUTH_TOKEN}`，服务器会收到不含凭据的 `Bearer `，并拒绝该请求，通常返回 `401`。Claude Code 会将其报告为连接失败。

涵盖的名称包括：

* Claude Code 自身的凭据，例如 `ANTHROPIC_API_KEY` 和 `ANTHROPIC_AUTH_TOKEN`
* 您的云提供商凭据，例如 `AWS_BEARER_TOKEN_BEDROCK`
* 您的环境中携带的其他凭据，例如 `HTTPS_PROXY` 和 `NPM_TOKEN`

无论您是否设置了该变量，涵盖的名称都会读取为空，并且其上的 `:-default` 回退值会被忽略。`ANTHROPIC_BASE_URL` 等提供商基础 URL 仍会扩展，因此 `"url": "${ANTHROPIC_BASE_URL}/mcp"` 可以正常工作，除非该 URL 的值本身嵌入了凭据，例如用户名和密码。

此集合之外的名称（例如 `API_KEY`）会按原样扩展。要向服务器提供某个涵盖的凭据，请将其复制到您自己命名的变量中，并改为引用该名称。

当远程服务器的 `url` 或 `headers` 引用了您已设置的涵盖变量时，Claude Code 会在一行调试日志中指出该变量。要查看该行，请运行 `claude --debug-file /tmp/claude-debug.log`，并在该文件中搜索 `never expanded toward a remote server`。

#### 引用在 `/mcp` 和 CLI 输出中的显示方式

对于 local、project 或 user [作用域](#mcp-installation-scopes)中的服务器，以下使用入口会按名称显示 `${VAR}` 引用，而不是显示其解析后的值：

* 服务器 `/mcp` 详情视图中的 URL 或命令行
* `claude mcp list` 和 `claude mcp get` 的输出

对于您的组织通过 `managedMcpServers` 设置提供的服务器，这些使用入口仅显示 [URL 的主机](https://code.claude.com/docs/zh-CN/managed-mcp.md#what-users-can-see-and-change)。

要查看连接失败时 `claude mcp list`、`claude mcp get` 和 `/mcp` 显示的内容，请参阅[服务器状态详情](#server-status-detail)。

## 实际示例

### 示例：连接到 GitHub 进行代码审查

GitHub 的远程 MCP 服务器使用作为标头传递的 GitHub 个人访问令牌进行身份验证。要获取一个，请打开您的 [GitHub 令牌设置](https://github.com/settings/personal-access-tokens)，生成一个新的细粒度令牌，具有对您希望 Claude 使用的存储库的访问权限，然后添加服务器：

```bash theme={null}
claude mcp add --transport http github https://api.githubcopilot.com/mcp/ \
  --header "Authorization: Bearer YOUR_GITHUB_PAT"
```

将 `YOUR_GITHUB_PAT` 替换为您的个人访问令牌。`claude mcp add` 命令保存配置而不验证凭据，因此此处接受占位符值，但服务器稍后无法连接。要验证连接，请运行 `/mcp` 并检查该服务器所在行是否显示对勾。具有错误凭据的服务器会改为显示 ✘，其[失败详情](#server-status-detail)包括服务器返回的 HTTP 状态，例如 401。

然后使用 GitHub：

```text wrap theme={null}
审查 PR #456 并建议改进
```

```text wrap theme={null}
为我们刚发现的错误创建新问题
```

```text wrap theme={null}
显示分配给我的所有开放 PR
```

### 示例：查询您的 PostgreSQL 数据库

[DBHub](https://github.com/bytebase/dbhub)，`@bytebase/dbhub` 包，是一个 MCP 服务器，通过您在 `--dsn` 中传递的连接字符串将 Claude 连接到关系数据库。在连接字符串中使用只读数据库用户，以便 Claude 运行的查询无法修改数据：

```bash theme={null}
claude mcp add --transport stdio db -- npx -y @bytebase/dbhub \
  --dsn "postgresql://readonly:pass@prod.db.com:5432/analytics"
```

要确认服务器启动，请运行 `/mcp` 并检查 `db` 所在行是否显示对勾。

然后自然地查询您的数据库：

```text wrap theme={null}
本月我们的总收入是多少？
```

```text wrap theme={null}
显示订单表的 schema
```

```text wrap theme={null}
查找 90 天内未进行购买的客户
```

## 使用远程 MCP 服务器进行身份验证

要登录使用 OAuth 2.0 的 HTTP 或 SSE 服务器，请[在交互式会话中](#sign-in-to-an-mcp-server-from-a-session)运行 `/mcp`，或[在 shell 中](#authenticate-from-the-command-line)运行 `claude mcp login <name>`。对于 `claude -p` 或 Agent SDK 运行，请在开始运行之前在同一台机器上登录。某些服务器需要先设置[预配置的凭据](#use-pre-configured-oauth-credentials)，而[某些由 Anthropic 托管的连接器](#use-mcp-servers-from-claude-ai)则需要改为在 claude.ai 上连接。

当服务器响应 `401 Unauthorized` 或 `403 Forbidden` 时，Claude Code 会将远程服务器标记为需要身份验证。Claude Code 显示的内容取决于服务器：

* 对于您尚未登录的服务器，任一状态代码都会在 `/mcp` 中标记它，以便您可以完成 OAuth 流程。
* 对于 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)，由 claude.ai 拒绝您的会话令牌导致的 `401` 不会标记连接器，因为重新授权连接器无法修复您的登录。Claude Code 改为显示 [会话令牌被拒绝状态](https://code.claude.com/docs/zh-CN/errors.md#claude-ai-rejected-the-session-token)。
* 对于在连接时拒绝您所配置的 `Authorization` 标头的服务器，您会看到连接失败，且不会回退到 OAuth。请在您的 `headers` 或 [`headersHelper`](#use-dynamic-headers-for-custom-authentication) 配置中尝试以下修复方法：
  * 检查该令牌对 MCP 端点是否有效
  * 如果您从 `${VAR}` 引用设置该标头，请检查 Claude Code 是否[将该变量读取为空](#credential-variables-that-read-as-empty)
  * 移除该标头以使用 OAuth 流程
* 对于 [传递到云端会话的连接器](#how-connectors-reach-claude-code)，当它需要再次授权时，请在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 重新连接它。会话使用您在 claude.ai 中授予的授权。

当一个或多个配置的服务器需要身份验证时，Claude Code 也会显示启动通知，因此您不必打开 `/mcp` 来发现哪些服务器需要登录。该通知仅计算您可以从 Claude Code 登录的服务器。在 v2.1.218 之前，它还计算了在 claude.ai 中未连接的 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)，您只能从 claude.ai 设置中连接这些连接器。

该通知对每个服务器只提示一次，并在后续启动时将其排除在计数之外，直到该服务器已连接并再次需要登录。`/mcp` 仍然列出每个需要登录的服务器。

### 在会话中登录 MCP 服务器

要添加 Sentry 的 MCP 服务器并使用 OAuth 登录，请按照以下步骤操作：

**1. 添加需要身份验证的服务器**

如果您已在 [MCP 快速入门](https://code.claude.com/docs/zh-CN/mcp-quickstart.md#connect-a-server-that-requires-sign-in) 中添加了 `sentry` 服务器，请跳过此步骤。在相同的作用域内再次添加相同的名称会失败，并显示 `MCP server sentry already exists in local config`。

在您的 shell 中添加该服务器：

```bash theme={null}
claude mcp add --transport http sentry https://mcp.sentry.dev/mcp
```

**2. 从 /mcp 菜单登录**

在 Claude Code 输入框中，打开您的服务器列表：

```text wrap theme={null}
/mcp
```

然后按照浏览器中的步骤登录。

> [!TIP]
>
> 提示：
>
> * 身份验证令牌存储安全且自动刷新
> * 如果浏览器未自动打开，请复制提供的 URL 并手动打开
> * 如果浏览器重定向在身份验证后失败并出现连接错误，请将浏览器地址栏中的完整回调 URL 粘贴到 Claude Code 中出现的 URL 提示中

### 从命令行进行身份验证

`claude mcp login <name>` 命令直接从您的 shell 运行配置的服务器的 OAuth 流程，因此您不需要在会话内打开 `/mcp` 面板。对于 claude.ai 连接器，请按照 [从 shell 再次授权连接器](https://code.claude.com/docs/zh-CN/remote-control.md#authorize-a-connector-again-from-your-shell) 操作。

```bash theme={null}
claude mcp login sentry
```

要稍后清除存储的凭据，请运行 `claude mcp logout <name>`。

`claude mcp login` 检测何时没有本地浏览器可用，例如在 SSH 会话期间或在没有显示服务器的 Linux 上，并打印授权 URL 而不是尝试打开浏览器。在您的本地计算机上打开 URL，然后将浏览器地址栏中的完整重定向 URL 粘贴回提示符。该命令需要交互式终端来执行粘贴步骤，因此请使用 `ssh -t` 连接。传递 `--no-browser` 以强制 URL 提示，即使检测到本地浏览器。

```bash theme={null}
claude mcp login sentry --no-browser
```

### 在服务器拒绝您的令牌后重新登录

要重新登录 OAuth 服务器，请运行 `/mcp`，选择该服务器，然后从其菜单中登录。

当服务器以 `401 Unauthorized` 拒绝您存储的令牌时，Claude Code 会再尝试一次：

* **您存储的登录信息包含刷新令牌**：Claude Code 会刷新令牌、重新连接，并重试请求一次。
* **您存储的登录信息不包含刷新令牌**：Claude Code 会在不使用令牌的情况下连接一次。如果服务器响应，则在您处于未登录状态时其工具仍可正常使用，并且被拒绝的令牌会被删除。

如果服务器也拒绝了该次尝试，`/mcp` 会显示该服务器需要身份验证。

### 退出 MCP 服务器的登录

要退出某个服务器的登录，请在 `/mcp` 中选择该服务器，然后选择 **Clear authentication** 选项。Claude Code 会删除为该服务器存储的令牌。如果授权服务器支持撤销，Claude Code 还会请求其撤销这些令牌。如果您登录的服务列出了与您账户关联的应用，也请在那里移除 Claude Code。

要退出 claude.ai 连接器的登录，请在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 断开其连接。

### 使用固定的 OAuth 回调端口

某些 MCP 服务器需要预先注册的特定重定向 URI。默认情况下，Claude Code 为 OAuth 回调选择随机可用端口。使用 `--callback-port` 固定端口，使其与 `http://localhost:PORT/callback` 形式的预注册重定向 URI 匹配。如果在 Claude Code v2.1.229 上登录失败并出现重定向 URI 不匹配，请参阅 [使用预配置的 OAuth 凭据](#use-pre-configured-oauth-credentials) 下的版本说明。

您可以单独使用 `--callback-port`（使用动态客户端注册）或与 `--client-id` 一起使用（使用预配置的凭据）。

```bash theme={null}
# 使用动态客户端注册的固定回调端口
claude mcp add --transport http \
  --callback-port 8080 \
  my-server https://mcp.example.com/mcp
```

### 使用预配置的 OAuth 凭据

某些 MCP 服务器不支持通过动态客户端注册进行自动 OAuth 设置。如果您看到类似"Incompatible auth server: does not support dynamic client registration"的错误，服务器需要预配置的凭据。Claude Code 也支持使用客户端 ID 元数据文档 (CIMD) 而不是动态客户端注册的服务器，并自动发现这些服务器。如果自动发现失败，请先通过服务器的开发者门户注册 OAuth 应用，然后在添加服务器时提供凭据。

**1. 向服务器注册 OAuth 应用**

通过服务器的开发者门户创建应用并记下您的客户端 ID 和客户端密钥。

如果注册表单要求重定向 URI，请选择任何可用端口并输入 `http://localhost:PORT/callback`，其中包含该端口。您将在下一步中使用相同的端口。

在 v2.1.229 中，Claude Code 改为发送 `http://127.0.0.1:PORT/callback`，而精确匹配注册重定向 URI 的服务器会以重定向 URI 不匹配拒绝登录。Claude Code v2.1.231 恢复了 `localhost` 形式。要在 v2.1.229 上恢复，请升级 Claude Code，或临时将 `http://127.0.0.1:PORT/callback` 形式添加到服务器的注册重定向 URI。

**2. 使用您的凭据添加服务器**

如果您已经添加了该服务器，请先运行 `claude mcp remove <name>`。

这些选项卡涵盖两个命令：`claude mcp add` 将您的客户端 ID 和回调端口作为标志，`claude mcp add-json` 在 `oauth` 对象中获取它们。如果您注册了重定向 URI，请将回调端口设置为该 URI 中的端口。

> [tab] claude mcp add
>
> 使用 `--client-id` 传递您的应用的客户端 ID。`--client-secret` 标志使用掩码输入提示输入密钥：
>
> ```bash theme={null}
> claude mcp add --transport http \
>   --client-id your-client-id --client-secret --callback-port 8080 \
>   my-server https://mcp.example.com/mcp
> ```

> [tab] claude mcp add-json
>
> 在 JSON 配置中包含 `oauth` 对象，并将 `--client-secret` 作为单独的标志传递：
>
> ```bash theme={null}
> claude mcp add-json my-server \
>   '{"type":"http","url":"https://mcp.example.com/mcp","oauth":{"clientId":"your-client-id","callbackPort":8080}}' \
>   --client-secret
> ```

> [tab] claude mcp add-json (仅回调端口)
>
> 要仅固定回调端口并让 Claude Code 自动注册客户端，请单独设置 `callbackPort`：
>
> ```bash theme={null}
> claude mcp add-json my-server \
>   '{"type":"http","url":"https://mcp.example.com/mcp","oauth":{"callbackPort":8080}}'
> ```

> [tab] CI / 环境变量
>
> 通过环境变量设置密钥以跳过交互式提示：
>
> ```bash theme={null}
> MCP_CLIENT_SECRET=your-secret claude mcp add --transport http \
>   --client-id your-client-id --client-secret --callback-port 8080 \
>   my-server https://mcp.example.com/mcp
> ```

**3. 在 Claude Code 中进行身份验证**

在 Claude Code 中运行 `/mcp` 并按照浏览器登录流程。

> [!TIP]
>
> 提示：
>
> * 客户端密钥安全地存储在您的系统钥匙链 (macOS) 或凭据文件中，而不是在您的配置中
> * 您只能在添加服务器时设置客户端密钥。当您使用 `claude mcp login` 或从 `/mcp` 进行身份验证时，Claude Code 使用存储的密钥，不会提示输入密钥或读取 `MCP_CLIENT_SECRET`
> * 要稍后添加或更改密钥，请使用 `claude mcp remove <name>` 删除服务器，然后使用 `--client-secret` 和相同的 `--scope` 再次添加它
> * 如果服务器使用没有密钥的公共 OAuth 客户端，请仅使用 `--client-id` 而不使用 `--client-secret`
> * 这些标志仅适用于 HTTP 和 SSE 传输
> * 使用 `claude mcp get <name>` 验证为服务器配置了 OAuth 凭据

### 覆盖 OAuth 元数据发现

将 Claude Code 指向特定的 OAuth 授权服务器元数据 URL 以绕过默认发现链。当 MCP 服务器的标准端点出错时，或当您想通过内部代理路由发现时，设置 `authServerMetadataUrl`。默认情况下，Claude Code 首先检查 `/.well-known/oauth-protected-resource` 处的 RFC 9728 受保护资源元数据，然后回退到 `/.well-known/oauth-authorization-server` 处的 RFC 8414 授权服务器元数据。

在 `.mcp.json` 中您的服务器配置的 `oauth` 对象中设置 `authServerMetadataUrl`：

```json theme={null}
{
  "mcpServers": {
    "my-server": {
      "type": "http",
      "url": "https://mcp.example.com/mcp",
      "oauth": {
        "authServerMetadataUrl": "https://auth.example.com/.well-known/openid-configuration"
      }
    }
  }
}
```

URL 必须使用 `https://`。元数据 URL 的 `scopes_supported` 覆盖上游服务器宣传的作用域。

返回指向其授权服务器的 `WWW-Authenticate` 标头的自定义服务器，与任何其他远程服务器一样获得相同的自动发现功能。

### 限制 OAuth 作用域

设置 `oauth.scopes` 以固定 Claude Code 在授权流程期间请求的作用域。这是当上游授权服务器宣传的作用域超过您想要授予的作用域时，将 MCP 服务器限制为经批准的子集的受支持方式。该值是单个空格分隔的字符串，与 RFC 6749 §3.3 中的 `scope` 参数格式匹配。

```json theme={null}
{
  "mcpServers": {
    "slack": {
      "type": "http",
      "url": "https://mcp.slack.com/mcp",
      "oauth": {
        "scopes": "channels:read chat:write search:read"
      }
    }
  }
}
```

`oauth.scopes` 优先于 `authServerMetadataUrl` 和服务器在 `/.well-known` 处发现的作用域。将其保留为未设置以让 MCP 服务器确定请求的作用域集。

当未设置 `oauth.scopes` 时，Claude Code 不会从自动发现的授权服务器元数据中请求完整的 `scopes_supported` 目录。从配置的 `authServerMetadataUrl` 获取的元数据仍会将其 `scopes_supported` 作为请求的作用域提供。

如果授权服务器在 `scopes_supported` 中宣传 `offline_access`，Claude Code 会将其附加到固定作用域，以便可以在没有新浏览器登录的情况下刷新访问令牌。

#### 添加服务器要求的作用域

如果服务器稍后为工具调用返回 403 `insufficient_scope`，调用可能会失败并显示 [`needs additional permissions`](https://code.claude.com/docs/zh-CN/errors#mcp-server-needs-you-to-sign-in-again) 消息，该消息会指明服务器要求的作用域。随后，该服务器在 `/mcp` 中显示为需要身份验证。

如果该作用域不在您的固定 `oauth.scopes` 中，请添加它，然后运行 `/mcp` 并再次对服务器进行身份验证。Claude Code 请求固定作用域而不是服务器命名的作用域，因此如果您在不添加它的情况下再次进行身份验证，您获得的令牌仍然缺少它。

### 对位于需要身份验证的代理后面的服务器使用 OAuth

如果您的 MCP 服务器在一个会检查其自身标头的代理或网关后面使用 OAuth，当 OAuth 请求到达时不带该标头，登录就会失败。通过该代理登录需要 Claude Code v2.1.299 或更高版本，并且需要同时配置该标头和登录：

* **代理的标头**：使用 [`--header`](#option-1-add-a-remote-http-server)、`headers` 字段或 [`headersHelper`](#use-dynamic-headers-for-custom-authentication)，以代理读取的名称传递它
* **OAuth 登录**：不要在配置的标头中包含 `Authorization`，然后在 shell 中使用 `claude mcp login <name>` 登录。如果您配置了 `Authorization` 标头，Claude Code 会将其用作服务器的凭据，并且不会为该服务器回退到 OAuth。

### 使用动态标头进行自定义身份验证

当 Kerberos、短期令牌或内部 SSO 等身份验证需要在连接时生成标头时，请将服务器的 `headersHelper` 设置为一个命令。Claude Code 在连接时运行该命令，并将其输出合并到它发送的标头中。此示例使用脚本：

```json theme={null}
{
  "mcpServers": {
    "internal-api": {
      "type": "http",
      "url": "https://mcp.internal.example.com",
      "headersHelper": "/opt/bin/get-mcp-auth-headers.sh"
    }
  }
}
```

该命令也可以是内联的：

```json theme={null}
{
  "mcpServers": {
    "internal-api": {
      "type": "http",
      "url": "https://mcp.internal.example.com",
      "headersHelper": "echo '{\"Authorization\": \"Bearer '\"$(get-token)\"'\"}'"
    }
  }
}
```

**要求：**

* 该命令必须将字符串键值对的 JSON 对象写入 stdout
* Claude Code 在 shell 中运行该命令，并在 10 秒后放弃
* Claude Code 根据 [您配置服务器的位置](#where-the-helper-runs) 选择命令的工作目录，因此请将脚本作为绝对路径给出或将其放在 `PATH` 上
* 动态标头覆盖任何具有相同名称的静态 `headers`

一旦 [项目和本地作用域服务器的信任规则](#trust-a-folder-before-its-headershelper-runs) 允许助手运行，Claude Code 会在每次连接时（会话启动和重新连接时）重新运行助手。它不缓存结果，因此您的脚本负责任何令牌重用。

如果工具调用返回 `401 Unauthorized` 或 `403 Forbidden`，Claude Code 会自动在相同规则下重新运行助手，使用新标头重新连接，并重试调用一次。Claude Code 仅在该重试也失败时才在 `/mcp` 中将服务器标记为需要身份验证。

当助手的输出包含 `Authorization` 标头时，Claude Code 使用该凭据作为服务器的身份验证，不会回退到服务器的 OAuth。

如果服务器在连接时拒绝助手的凭据，Claude Code 会报告连接失败，而不是将服务器标记为需要身份验证。修复您的助手返回的凭据，然后从 `/mcp` 重新连接以重新运行助手。

Claude Code 在执行助手时设置这些环境变量：

| 变量 | 值 |
| :- | :- |
| `CLAUDE_CODE_MCP_SERVER_NAME` | MCP 服务器的名称 |
| `CLAUDE_CODE_MCP_SERVER_URL` | MCP 服务器的 URL |
| `CLAUDE_PLUGIN_ROOT` | 插件的根目录。仅当 [插件](https://code.claude.com/docs/zh-CN/plugins/components.md#mcp-servers) 提供服务器时设置 |

使用这些来编写为多个 MCP 服务器服务的单个助手脚本。

插件提供的 `headersHelper` 无法引用插件的 [`${user_config.*}`](https://code.claude.com/docs/zh-CN/plugins/manifest-reference#user-configuration) 值，因为该命令通过 shell 运行。Claude Code 报告服务器配置错误并显示 [错误](https://code.claude.com/docs/zh-CN/errors.md#plugin-command-references-user-config)，不替换该值。将 `${user_config.KEY}` 放在服务器的 `headers` 字段中，该字段不是 shell 解析的，或让助手脚本从配置文件读取该值。在 v2.1.207 之前，`headersHelper` 替换了 `${user_config.*}` 值。

#### 助手运行的位置

Claude Code 从声明服务器的配置中选择 `headersHelper` 命令的工作目录。Claude 在 Bash 中运行的 `cd` 不会移动它，[`/cd`](https://code.claude.com/docs/zh-CN/permissions#move-the-session-to-another-directory) 仅对从会话主工作目录运行的服务器移动它。下面的每一行给出您的 `headersHelper` 命令中相对路径解析所依据的目录。

| 您配置服务器的位置 | 工作目录 |
| :- | :- |
| [插件](https://code.claude.com/docs/zh-CN/plugins/components.md#mcp-servers) | 插件的根目录 |
| 项目 `.mcp.json` 或 [本地作用域](#local-scope) 服务器 | 声明服务器的项目目录 |
| 您项目中的 Agent 文件、来自 SDK 的 `mcpServers` 选项或 `setMcpServers()` 方法的服务器，或 [`--mcp-config`](https://code.claude.com/docs/zh-CN/cli-reference) | 会话的 [主工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories) |
| [用户作用域](#user-scope)、[托管 MCP](https://code.claude.com/docs/zh-CN/managed-mcp.md)、[claude.ai 连接器](#use-mcp-servers-from-claude-ai)，或来自您项目外的 Agent 文件，包括来自 `--add-dir` 目录的 Agent 文件 | 您的配置目录，除非您设置了 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars)，否则为 `~/.claude` |

在 v2.1.238 之前，Claude Code 也从您启动它的目录运行用户作用域、托管和 claude.ai 连接器服务器的助手，以及来自您项目外的 Agent 文件的助手。

#### 助手可以读取哪些变量

仓库或插件提供的 `headersHelper` 是您没有编写的命令，因此 Claude Code 运行它时不使用来自您环境的凭据变量，例如 `ANTHROPIC_API_KEY`。您配置服务器的位置决定这是否适用：

* **已删除**：项目 `.mcp.json` 中的服务器或插件中的服务器，以及来自您项目或 `--add-dir` 目录的 Agent 文件中的内联服务器
* **未删除**：[用户](#user-scope) 或 [本地作用域](#local-scope) 的服务器、[托管 MCP](https://code.claude.com/docs/zh-CN/managed-mcp.md) 中的服务器、来自 [claude.ai 连接器](#use-mcp-servers-from-claude-ai) 的服务器、由 SDK 或 [`--mcp-config`](https://code.claude.com/docs/zh-CN/cli-reference) 提供的服务器，以及来自 `~/.claude/agents/`、来自托管设置或使用 `--agents` 传递的 Agent 文件中的内联服务器

除了 Git 的 `GIT_CONFIG_KEY_<n>` 变量外，Claude Code 会从您的环境中删除每个名称看起来像凭据的变量，例如名称中包含 `TOKEN`、`SECRET`、`PASSWORD`、`KEY` 或 `AUTH` 的名称（无论大小写），因此 `ANTHROPIC_API_KEY` 和 `MY_REGISTRY_TOKEN` 都被删除。Claude Code 也会删除一个固定的凭据变量列表，其名称不遵循该模式，例如 `ANTHROPIC_CUSTOM_HEADERS`。

当这适用于您的助手时，让脚本从文件或凭据存储读取其凭据。如果服务器的 `url` [携带这些变量之一的实时值](#environment-variable-expansion-in-mcp-json)，例如 `MY_REGISTRY_TOKEN`，助手接收的 `CLAUDE_CODE_MCP_SERVER_URL` 值也将该部分替换为 `REDACTED`。

#### 在其 headersHelper 运行之前信任文件夹

Claude Code 将 `headersHelper` 作为任意 shell 命令执行。对于项目 `.mcp.json` 中的服务器或 [本地作用域](#local-scope) 的服务器，它仅在您接受声明服务器的项目目录的 [信任对话](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust) 后运行助手。在 v2.1.238 之前，`claude -p` 或 SDK 会话运行这些助手而不检查信任，交互式会话在您信任父文件夹后运行它们。

* **不计算的信任**：父文件夹的信任，以及 `claude -p` 或 SDK 会话为 [设置文件中的 hook](https://code.claude.com/docs/zh-CN/permissions.md#what-runs-before-you-trust-a-folder) 获得的自动信任
* **直到您信任文件夹**：Claude Code 仅使用其静态 `headers` 连接服务器。在 `claude -p` 或 SDK 会话中，它也会向 stderr 打印每个服务器一行 [`headersHelper not run`](https://code.claude.com/docs/zh-CN/errors#headershelper-not-run)，告诉您如何授予信任。
* **无对话的信任**：在 `~/.claude.json` 中将 `projects["<path>"].hasTrustDialogAccepted` 设置为 `true`。`<path>` 是 [项目允许规则和工作区信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust) 中所述 Claude Code 用作信任键的文件夹。

对于在 [Agent 文件](https://code.claude.com/docs/zh-CN/sub-agents.md#scope-mcp-servers-to-a-subagent) 中内联声明的服务器，Claude Code 应用相同的规则，并检查该 Agent 文件的来源：您的项目（对于其 `.claude/agents/` 目录中的文件），或 `--add-dir` 目录。直到您 [信任该项目或目录本身](https://code.claude.com/docs/zh-CN/permissions.md#what-runs-before-you-trust-a-folder)，Claude Code 都不会加载该服务器，因此其助手也永远不会运行。

### 登录位于需要标头的网关后面的 MCP 服务器

当网关要求某个标头（例如 `X-API-Key`）而 Claude Code 未发送该标头时，对 MCP 服务器的 OAuth 登录会失败。要让 Claude Code 发送该标头，请将其添加到服务器的配置中，并使用 Claude Code v2.1.299 或更高版本：

* **您可以编辑其[配置](#mcp-installation-scopes)的服务器**：在 [`headers`](#example-with-variable-expansion) 中设置它，或从 [`headersHelper`](#use-dynamic-headers-for-custom-authentication) 返回它
* **由[托管 MCP](https://code.claude.com/docs/zh-CN/managed-mcp.md) 或[插件](#plugin-provided-mcp-servers)提供的服务器**：请您的管理员或插件作者将该标头添加到服务器的条目中

随后，Claude Code 会将除 `Authorization` 之外的已配置标头添加到它发送到服务器源的登录、令牌刷新和令牌撤销请求中。服务器的源是其 `url` 中的协议、主机和端口。要求该标头的网关仍可能在授权页面或位于其他源的授权服务器处阻止登录：

* **授权页面**：您在浏览器中的此页面上登录，而浏览器不会发送已配置的标头。如果您的浏览器收到的是网关的错误而不是该页面，请让网关的运维人员允许该页面在没有该标头的情况下通过。
* **位于其他源的授权服务器**：如果该服务器前面的网关也要求该标头，登录会在那里失败。请让该网关的运维人员允许 OAuth 请求在没有该标头的情况下通过。

## 从 JSON 配置添加 MCP 服务器

如果您有 MCP 服务器的 JSON 配置，您可以直接添加它：

**1. 从 JSON 添加 MCP 服务器**

```bash theme={null}
# 基本语法
claude mcp add-json <name> '<json>'

# 示例：添加带有 JSON 配置的 HTTP 服务器
claude mcp add-json weather-api '{"type":"http","url":"https://api.weather.com/mcp","headers":{"Authorization":"Bearer token"}}'

# 示例：添加带有 JSON 配置的 stdio 服务器
claude mcp add-json local-weather '{"type":"stdio","command":"/path/to/weather-cli","args":["--api-key","abc123"],"env":{"CACHE_DIR":"/tmp"}}'

# 示例：添加带有预配置 OAuth 凭据的 HTTP 服务器
claude mcp add-json my-server '{"type":"http","url":"https://mcp.example.com/mcp","oauth":{"clientId":"your-client-id","callbackPort":8080}}' --client-secret
```

**2. 验证服务器已添加**

```bash theme={null}
claude mcp get weather-api
```

> [!TIP]
>
> 提示：
>
> * 确保 JSON 在您的 shell 中正确转义
> * 要通过管道传入 JSON，请在其位置传入 `-`：`cat server.json | claude mcp add-json <name> -`。请在 Claude Code 会话之外运行该命令。需要 Claude Code v2.1.327 或更高版本。
> * JSON 必须符合 MCP 服务器配置架构
> * 您可以使用 `--scope user` 将服务器添加到您的用户配置而不是项目特定的配置

## 从 Claude Desktop 导入 MCP 服务器

如果您已在 Claude Desktop 中配置了 MCP 服务器，您可以导入它们：

**1. 从 Claude Desktop 导入服务器**

```bash theme={null}
# 基本语法 
claude mcp add-from-claude-desktop 
```

**2. 选择要导入的服务器**

运行命令后，您将看到一个交互式对话框，允许您选择要导入的服务器。

**3. 验证服务器已导入**

```bash theme={null}
claude mcp list 
```

通过 `claude mcp` 命令添加的服务器名称只能包含字母、数字、连字符和下划线。Claude Desktop 不应用该限制，因此名称中包含任何其他字符（如空格）的 Claude Desktop 服务器无法导入。导入会报告它拒绝的每个名称，并仍然导入您选择的其他服务器。

> [!TIP]
>
> 提示：
>
> * 此功能仅在 macOS 和 Windows Subsystem for Linux (WSL) 上有效
> * 它从这些平台上的标准位置读取 Claude Desktop 配置文件
> * 使用 `--scope user` 标志将服务器添加到您的用户配置
> * 导入的服务器将保持与 Claude Desktop 中相同的名称，当名称仅包含字母、数字、连字符和下划线时。Claude Code 会报告名称中包含任何其他字符的服务器并跳过它
> * 如果具有相同名称的服务器已存在，它们将获得数字后缀（例如，`server_1`）

## 使用来自 claude.ai 的 MCP 服务器

如果您已使用 [claude.ai](https://claude.ai) 账户登录 Claude Code，您在 claude.ai 中添加的 MCP 服务器（称为 [connectors](https://claude.com/docs/connectors)）会自动在 Claude Code 中可用：

**1. 在 claude.ai 中配置 MCP 服务器**

在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 添加服务器。在 Team 和 Enterprise 套餐中，[Owner 可以为组织添加服务器](https://claude.com/docs/connectors/custom/add-unlisted)。要从终端开始，请参阅[从终端添加连接器](#add-a-connector-from-your-terminal)。

**2. 对 MCP 服务器进行身份验证**

在 claude.ai 中完成任何必需的身份验证步骤。

**3. 在 Claude Code 中查看和管理服务器**

在 Claude Code 中，使用命令：

```text wrap theme={null}
/mcp
```

来自 claude.ai 的服务器会出现在列表中，并带有指示符显示它们来自 claude.ai。

Anthropic 本身也提供一些 connectors，无需您或 Owner 添加。在 [Claude Docs](https://code.claude.com/docs/zh-CN/artifacts.md#write-a-document-with-claude-docs) 可用的账户上，`/mcp` 列出 `claude.ai Claude Docs`，无需设置，当您要求创建供他人使用的文档时，Claude 会使用它。要仅关闭此 connector，请参阅[禁用 claude.ai connectors](#disable-claude-ai-connectors)。

当您的组织在 claude.ai 中管理某个连接器的身份验证时，Claude Code 在 `/mcp` 和 [`/plugin`](https://code.claude.com/docs/zh-CN/plugins/install) 管理器中将该连接器标记为 `managed`。Managed 状态不会改变 Claude Code 连接到该连接器的方式，也不会改变其应用您组织的 [工具控制](#organization-controls-on-connector-tools) 的方式。

您从未登录过的 Connectors 会折叠在 claude.ai 部分末尾的 `Show unused connectors` 行后面，因此组织预配的列表不会填满面板。选择该行以展开它们。您之前登录过的 connector 即使当前需要重新身份验证，也会保持可见。

Connectors 来自 claude.ai 仅在您的活跃 [身份验证方法](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence) 是 claude.ai 订阅登录时才会获取。即使您之前运行过 `/login`，在以下情况下也不会加载：

* `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 处于活跃状态
* 第三方提供商（如 Amazon Bedrock 或 Google Cloud 的 Agent Platform）处于活跃状态
* `ANTHROPIC_PROFILE`、联合变量或活跃的 [Anthropic 配置文件](https://code.claude.com/docs/zh-CN/authentication.md#anthropic-profiles-and-federation-credentials) 提供凭据
* `CLAUDE_CODE_OAUTH_TOKEN` 持有来自 [`claude setup-token`](https://code.claude.com/docs/zh-CN/authentication#generate-a-long-lived-token) 的令牌

如果 `/mcp` 没有列出您添加的 connector，请运行 `/status` 以确认哪个身份验证方法处于活跃状态。取消设置该环境变量，删除 `apiKeyHelper` 设置，或 [关闭配置文件](https://code.claude.com/docs/zh-CN/authentication.md#anthropic-profiles-and-federation-credentials)，然后运行 `/login` 以选择您的 claude.ai 账户。

如果临时网络问题导致您的会话启动时 connector 列表无法加载，Claude Code 会在后台重试最多三次，一旦重试成功，connectors 就会出现。如果它们仍未出现，请重启 Claude Code 以再次获取列表。

如果 `/mcp` 显示 connector 为 `session token rejected`，或其详细视图显示 [`claude.ai rejected the session token`](https://code.claude.com/docs/zh-CN/errors#claude-ai-rejected-the-session-token)，则 claude.ai 拒绝了您的 Claude Code 登录中的令牌。再次授权 connector 不会清除此状态，因为被拒绝的不是 connector 在 claude.ai 中的自身授权。要清除它：

1. 运行 `/login` 以重新登录。
2. 从 `/mcp` 重新连接 connector。

您在 Claude Code 中添加的服务器[优先于](#scope-hierarchy-and-precedence)指向相同 URL 的 claude.ai connector。发生这种情况时，`/mcp` 将 connector 列为隐藏，并显示如何删除重复项（如果您更希望使用 connector）。

某些 Anthropic 托管的 connectors（如 Microsoft 365、Gmail 和 Google Calendar）不支持来自 Claude Code 的本地 OAuth，因为上游身份提供商仅接受 claude.ai 注册的重定向 URL。当您使用 `claude mcp add` 或在 `.mcp.json` 中添加的服务器指向这些主机之一，并且您从 `/mcp` 或使用 `claude mcp login` 登录时，Claude Code 会显示 [`is Anthropic-hosted and doesn't support local OAuth`](https://code.claude.com/docs/zh-CN/errors#anthropic-hosted-and-doesnt-support-local-oauth)，指导您改为在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 连接该服务。

在您使用 `claude mcp remove <name>` 删除您的条目并在 claude.ai 上连接该服务后，connector 会自动出现在 Claude Code 中。

### 从终端添加连接器

要将远程 MCP 服务器作为连接器添加到您的 claude.ai 账户，请运行 `claude mcp add --web`，并提供您选择的名称和服务器的 `https://` 地址。这需要 claude.ai 登录，以及 Pro、Max 或 Ultra 套餐上的 Claude Code v2.1.330 或更高版本。在 Team 或 Enterprise 套餐中，需要 v2.1.332 或更高版本。

该连接器存在于您的 claude.ai 账户上，因此您的 Claude Code 配置不会改变。若要改为将服务器添加到 Claude Code 配置中，或要设置作用域、标头或 OAuth 选项，请使用 [`claude mcp add --transport http`](#option-1-add-a-remote-http-server)。

> [!NOTE]
>
> 在 Team 或 Enterprise 套餐中，请运行第 1 步中的命令，然后按照[在 Team 或 Enterprise 套餐中添加连接器](#add-a-connector-on-a-team-or-enterprise-plan)操作，以代替第 2 步。

**1. 运行命令**

运行该命令；如果地址包含 `?` 或 `&`，请将地址放在引号中，以便 shell 完整传递它。

例如，要添加 Notion 服务器：

```bash theme={null}
claude mcp add --web notion https://mcp.notion.com/mcp
```

Claude Code 通常会在您的浏览器中打开 claude.ai。如果没有打开浏览器（例如通过 SSH 时），请访问命令打印的链接。请在 claude.ai 上使用与 Claude Code 登录时相同的账户和组织。命令在获得这些信息时会将其打印出来。

在两种情况下，命令会不等待而直接结束，这两种情况都是正常的：

* **命令显示 `already connected` 或 `needs no sign-in from you`**：不会打开浏览器。转到第 4 步。
* **Claude 替您运行了该命令、您通过管道传输了命令的输入或输出，或者您处于[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中**：命令会打印链接以及需要点击的内容，然后退出。完成第 2 步，然后转到第 4 步。

**2. 在 claude.ai 上完成**

命令会打印您需要在 claude.ai 上执行以下哪项操作：

* **点击 Connect**：该地址与 [Anthropic Directory](https://claude.ai/directory) 中的[已验证条目](https://claude.com/docs/connectors/verification)匹配。连接器使用该条目的名称，而不是您输入的名称。
* **添加连接器，然后连接它**：Claude Code 未能将该地址与已验证条目匹配。在打开的表单中，检查名称和地址，并在添加之前确保您信任该服务器。
* **完成连接**：您的账户上已有位于该地址的连接器。在打开的页面上登录，或在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 连接它。如果页面没有显示 Connect 且命令仍在等待，请按 Enter 检查该服务器是否无需登录即可工作。

**3. 等待命令完成**

在您操作期间，命令会检查 claude.ai，并在连接器连接后自行结束。要立即检查，请按 Enter。

等待最多持续 10 分钟。如果您需要更长时间，请在 claude.ai 上完成操作，然后再次运行该命令。

**4. 加载连接器的工具**

在已打开的会话中，运行 `/reload-plugins`，它也会重新加载连接器。或者启动一个新会话。然后运行 `/mcp` 检查该连接器是否已列出。

要在 Claude Code 中停止使用某个连接器，请参阅[禁用 claude.ai connectors](#disable-claude-ai-connectors)。要将其从您的账户中删除，请前往 [claude.ai/customize/connectors](https://claude.ai/customize/connectors)。您无法使用 `claude mcp remove` 删除连接器。

#### 在 Team 或 Enterprise 套餐中添加连接器

在 Team 或 Enterprise 套餐中，Owner 可以为组织添加连接器，成员则负责连接它们。当您运行 `claude mcp add --web` 时，Claude Code 会将该地址与您组织的连接器以及连接器目录进行比对。请按照匹配的情况操作，以代替[第 2 步](#add-a-connector-from-your-terminal)：

* **您的组织在该地址添加的连接器**：在打开的页面上登录，或在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 连接它。然后从[第 3 步](#add-a-connector-from-your-terminal)继续。
* **您的组织尚未添加的已验证条目**：claude.ai 会显示 **Request** 按钮，或显示关于谁可以添加它的说明。如果您可以添加连接器，请从该条目添加并连接它，然后从[第 3 步](#add-a-connector-from-your-terminal)继续。否则，请点击 **Request** 或询问 Owner。如果命令仍在等待，请按 Enter，命令会以 `claude.ai doesn't list` 结束。在您的组织添加它之后，再次运行该命令。
* **任何其他地址，或出现消息 `Claude Code couldn't check this address`**：命令会停止。请在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 查找该连接器。如果存在，请连接它，然后在已打开的会话中运行 `/reload-plugins`，或启动一个新会话。如果不存在，请让 Owner 在 claude.ai 的 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中添加它，或者如果您有权限，自行在那里添加。然后再次运行该命令。

#### 来自 `claude mcp add --web` 的消息

每一行引用消息的一部分。

除非该行说明命令会继续，否则命令会在出现该消息时停止：

| 消息 | 操作 |
| :- | :- |
| `--web isn't available with` 或 `--web is off here` | `--web` 需要[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)。如果您关闭了获取，请重新打开它。否则（例如在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)或 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)上），请使用 `--transport http` 将服务器添加到您的 Claude Code 配置中。 |
| `--web isn't available yet` | 检查您的版本和套餐是否[支持该命令](#add-a-connector-from-your-terminal)，然后重试：对您套餐的检查可能尚未完成。如果该消息持续出现，请使用 `--transport http` 将服务器添加到您的 Claude Code 配置中。在 Team 或 Enterprise 套餐中，您也可以改为按照[在 Team 或 Enterprise 套餐中添加连接器](#add-a-connector-on-a-team-or-enterprise-plan)下的 **任何其他地址** 情况操作。 |
| `--web takes only a name and an https address` | 删除消息中列出的选项，或去掉 `--web` 并使用 `--transport http` |
| `The name must be 1 to 128 characters` | 修改名称以满足消息中列出的限制 |
| `--web needs a name, then an https:// address` | 先提供名称，然后提供带 `https://` 的完整地址：`claude mcp add --web <name> <url>` |
| `--web needs an https:// address` | 修改地址。对于 `http://` 服务器，请使用 `--transport http`。 |
| `--web needs the host name in ASCII` | 将地址修改为使用消息中显示的主机名 |
| `claude.ai connectors connect from Anthropic's servers` | 使用 `--transport http` 将服务器添加到您的 Claude Code 配置中 |
| `That address looks like it has a secret` | 删除机密后重试，或按照消息所述使用 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) |
| `Claude Code didn't find that address` 或 `Claude Code couldn't check this address` | 按照[在 Team 或 Enterprise 套餐中添加连接器](#add-a-connector-on-a-team-or-enterprise-plan)下的 **任何其他地址** 情况操作 |
| `Claude Code couldn't reach claude.ai` | 重试。如果持续失败，请检查您的网络连接。 |
| `Claude Code couldn't read your claude.ai connectors` | 检查 [claude.ai 登录处于活跃状态](#use-mcp-servers-from-claude-ai)、[连接器未被关闭](#disable-claude-ai-connectors)、[`CLAUDE_CODE_SAFE_MODE`](https://code.claude.com/docs/zh-CN/env-vars#variables) 未设置，以及您的网络允许访问 claude.ai |
| `Your organization manages this computer's MCP servers` | 请管理员将该服务器添加到[托管配置](https://code.claude.com/docs/zh-CN/managed-mcp.md)中 |
| `Your MCP settings or your organization's policy don't allow` | 检查 [`deniedMcpServers` 和 `allowedMcpServers`](https://code.claude.com/docs/zh-CN/managed-mcp#policy-based-control-with-allowlists-and-denylists)，或咨询您的管理员 |
| `A connector at that address is on your claude.ai account, but Claude Code can't use it` | 在您运行该命令的项目中运行 `/mcp` 并打开该连接器。如果您的 MCP 设置或组织的策略阻止了它，请检查 `deniedMcpServers` 和 `allowedMcpServers`，或咨询您的管理员。 |
| `turned off by your organization's connector settings` | 请 Owner 为您提供该连接器的访问权限 |
| `Stopped waiting after 10 minutes` | 按照消息其余部分的说明操作 |
| `claude.ai doesn't list` | 在您的组织添加该连接器之后，再次运行该命令 |
| `works without a sign-in, but claude.ai hasn't marked it as connected` | Claude Code 不会加载该连接器的工具。使用 `--transport http` 将服务器添加到您的 Claude Code 配置中。 |
| `claude.ai didn't say whether` | 在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 检查该连接器是否已连接，然后运行 `/reload-plugins` |
| `Claude Code can't tell if` | 在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 检查该连接器是否已连接，然后运行 `/reload-plugins` |
| `Claude Code couldn't check the claude.ai connector directory` | 命令将继续执行。即使服务器已列在目录中，命令也会打印一个链接，用于打开自定义连接器表单。请在添加之前检查名称和地址。 |
| `Your claude.ai account already has a connector` | 命令会继续。如果 claude.ai 提示该地址已添加，请改为连接该连接器。 |
| `MCP server has the same address` | 命令会继续。交互式会话会继续使用您 Claude Code 配置中的服务器，因此要使用该连接器，请删除该服务器或[将其关闭](#disable-a-server-without-removing-it)。 |
| `isn't connected yet` | 除非消息以 `Stopped waiting` 开头，否则命令会继续。请使用 Claude Code 登录时的账户和组织在 claude.ai 上完成操作。 |
| `Couldn't check with claude.ai` | 除非消息以 `Stopped waiting` 开头，否则命令会继续并不断重试。如果持续失败，请检查您的网络或运行 `claude auth login`，然后再次运行该命令。 |
| `Claude Code can't read your claude.ai connectors, so it won't check again` | 命令会继续，但停止检查。按 Enter 重试。如果仍然失败，请运行 `claude auth login`，然后再次运行该命令。 |
| `Claude Code can't tell yet whether` | 命令会继续。在 claude.ai 上完成操作后，按 Enter。 |

### 连接器如何到达 Claude Code

下表显示 claude.ai 连接器如何到达每种会话，以及在那里由哪些设置控制它们。有关桌面应用的 WSL 会话，请参阅[如果终端或连接器不可用](https://code.claude.com/docs/zh-CN/desktop-wsl.md#check-for-the-terminal-and-connectors)。

| 会话运行的位置 | Connectors 如何到达 | 什么管理它们 |
| :- | :- | :- |
| 终端、[VS Code](https://code.claude.com/docs/zh-CN/vs-code.md)、[JetBrains](https://code.claude.com/docs/zh-CN/jetbrains.md) 和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/claude-code-features.md) 会话 | Claude Code 从 claude.ai 获取它们 | 本部分中的设置和 [managed MCP 配置](https://code.claude.com/docs/zh-CN/managed-mcp.md) |
| [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md) | 云主机传入它们 | 您的 claude.ai 组织设置，加上到达会话的 [允许列表和拒绝列表](https://code.claude.com/docs/zh-CN/managed-mcp.md#policy-based-control-with-allowlists-and-denylists) 设置以及运行它的主机上的任何 `managed-mcp.json` |
| [桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)的本地和 SSH 会话 | 桌面应用在进程内传入它们 | 您组织的[连接器工具控制](#organization-controls-on-connector-tools)中的 `blocked` 条目，以及托管设置中的 [`disableClaudeAiConnectors`](#disable-claude-ai-connectors) |

在云端会话中，针对连接器 URL 的允许列表或拒绝列表条目可能无法匹配，因为云主机可能以不同的 URL 传入该连接器。要在那里阻止连接器，请设置一个[仅限于托管设置的允许列表](https://code.claude.com/docs/zh-CN/managed-mcp.md#restrict-the-allowlist-to-managed-settings-only)，其中按 `serverUrl` 或 `serverCommand` 只列出您自己的服务器，例如在 [server-managed 设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中。

在桌面应用的本地和 SSH 会话中，允许列表和 `managed-mcp.json` 不会过滤连接器。在 Claude Desktop v19.9903.0 或更高版本上，托管设置中的拒绝列表条目可以在那里阻止连接器。

### 组织对 connector 工具的控制

您的组织可以在 [claude.ai connectors](https://claude.com/docs/connectors) 上设置每个工具的控制。Claude Code 在启动时读取这些设置并在本地强制执行它们，除了桌面应用的 [本地和 SSH 会话](#how-connectors-reach-claude-code)。在那里，桌面应用在传入 connector 之前扣留 `blocked` 工具，`ask` 设置不会到达 Claude Code，因此它将会话的普通 [权限规则](https://code.claude.com/docs/zh-CN/permissions.md) 应用于这些工具，而不是在每次调用时提示。在 Claude Code 自身获取 connectors 的会话中，运行 `/mcp` 以查看哪个设置适用于 connector 上的每个工具。

* **工具设置为 `ask`**：Claude 每次调用该工具时，Claude Code 都会提示，原因为 `Your organization requires approval for this tool`。即使在 `acceptEdits`、`auto` 和 `bypassPermissions` [权限模式](https://code.claude.com/docs/zh-CN/permissions.md#permission-modes)中，该提示也会出现。在终端中，您无法保存您的选择。匹配的[允许规则](https://code.claude.com/docs/zh-CN/permissions.md)不会跳过该提示。在 `dontAsk` 模式中，或在没有任何方式回应提示的 `-p` 运行中，Claude Code 会改为拒绝该调用。
* **工具设置为 `blocked`**：Claude Code 在 Claude 看到该工具之前将其过滤掉，因此它不会出现在 Claude 的工具列表中。在 Claude Code 自行获取连接器的会话中，`/mcp` 工具列表仍然显示该工具，并标记为 `turned off by your organization`。

如果某个工具设置为 `ask`，[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md#permission-prompts-during-a-run)可能会在不使用该工具的情况下运行，而不是等待批准。

桌面应用和 claude.ai 聊天应用相同的 `blocked` 设置，因此 Claude 也无法在那里使用被阻止的工具，您无法从桌面应用的会话中扣留工具，同时在聊天中保持其可用。桌面应用跳过其所有工具都被阻止的 connector。

### 向连接器发送文件

要将计算机上的文件发送到支持文件传输的连接器，请向 Claude 提出请求并指明该文件：

```text wrap theme={null}
将 ./reports/q3-summary.pdf 附加到我今天创建的工单
```

如果出现[权限提示](#approve-files-sent-to-a-connector)，请批准。

#### 文件传输要求

文件传输目前处于 beta 阶段，具有以下要求：

* **会话**：您在终端或 [VS Code](https://code.claude.com/docs/zh-CN/vs-code.md) 中启动的交互式本地会话
* **版本**：Claude Code v2.1.333 或更高版本
* **设置**：[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)已开启、[Code Mode](https://code.claude.com/docs/zh-CN/code-mode.md) 已关闭，且没有自定义的 `ANTHROPIC_BASE_URL` 值
* **连接器**：在 claude.ai 中从 [Anthropic Directory](https://claude.ai/directory) 添加的连接器。Google Drive、Gmail 和 Microsoft 365 改用它们自己的文件工具。
* **文件大小**：最多 499 MiB

在 Team 和 Enterprise 套餐中，还需请 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中打开 **File uploads to connectors** 设置。如果 Owner 无法打开该设置，请参阅[哪些组织无法使用文件传输](https://support.claude.com/en/articles/18534325-send-files-to-connected-apps-and-save-files-from-them#h_b21b85d4ad)。Owner 无法通过此设置阻止向 Google Drive、Gmail 或 Microsoft 365 的上传。

#### 批准发送到连接器的文件

从您的计算机向除 Google Drive、Gmail 和 Microsoft 365 之外的每个连接器进行首次文件传输之前，您都会看到权限提示，即使在 auto 或 `bypassPermissions` 模式下也是如此。在 `dontAsk` 模式下，该传输会失败，因此请在其他权限模式下批准它。

您发送的任何其他文件都可以在不出现提示的情况下发送，只要您的权限模式和[规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)允许。这包括在同一台计算机上的后续会话中发送的文件，以及每次向 Google Drive、Gmail 和 Microsoft 365 的上传。

### 禁用 claude.ai connectors

要关闭 Claude Code [自身获取](#how-connectors-reach-claude-code)的 claude.ai 连接器，请在任何设置作用域中将 [`disableClaudeAiConnectors`](https://code.claude.com/docs/zh-CN/settings-reference#disableclaudeaiconnectors) 设置项设置为 `true`：

```json theme={null}
{
  "disableClaudeAiConnectors": true
}
```

您也可以将 `ENABLE_CLAUDEAI_MCP_SERVERS` 环境变量设置为 `false`，这对当前 shell 会话具有相同的效果：

```bash theme={null}
ENABLE_CLAUDEAI_MCP_SERVERS=false claude
```

设置 `disableClaudeAiConnectors` 时，云主机传入的连接器仍保持开启。在桌面应用的本地和 SSH 会话中，该设置仅在来自[到达该会话的托管设置](https://code.claude.com/docs/zh-CN/desktop.md#managed-settings)时生效，并且需要 Claude Desktop v6.6395.0 或更高版本。Anthropic 无需登录即添加的某些连接器（例如 Claude Docs）在这些会话中仍保持开启。

要阻止 Claude Code 获取的单个连接器，请将它们添加到 [`deniedMcpServers`](https://code.claude.com/docs/zh-CN/managed-mcp#how-servername-entries-match) 列表中。您也可以运行 `/mcp`，仅为当前项目打开或关闭 Claude Code 获取的任何连接器。

## 将 Claude Code 用作 MCP 服务器

您可以将 Claude Code 本身用作 MCP 服务器，其他应用程序可以连接到它：

```bash theme={null}
# 启动 Claude 作为 stdio MCP 服务器
claude mcp serve
```

该命令会在您的终端中持续运行，同时等待客户端通过 stdin 和 stdout 进行连接。

您可以通过将此配置添加到 claude\_desktop\_config.json 在 Claude Desktop 中使用它：

```json theme={null}
{
  "mcpServers": {
    "claude-code": {
      "type": "stdio",
      "command": "claude",
      "args": ["mcp", "serve"],
      "env": {}
    }
  }
}
```

> [!WARNING]
>
> **配置可执行文件路径**：`command` 字段必须引用 Claude Code 可执行文件。如果 `claude` 命令不在您系统的 PATH 中，您需要指定可执行文件的完整路径。
>
> 要查找完整路径：
>
> ```bash theme={null}
> which claude
> ```
>
> 然后在您的配置中使用完整路径：
>
> ```json theme={null}
> {
>   "mcpServers": {
>     "claude-code": {
>       "type": "stdio",
>       "command": "/full/path/to/claude",
>       "args": ["mcp", "serve"],
>       "env": {}
>     }
>   }
> }
> ```
>
> 如果没有正确的可执行文件路径，您会遇到类似 `spawn claude ENOENT` 的错误。

> [!TIP]
>
> 提示：
>
> * 在 Claude Desktop 中，尝试要求 Claude 读取目录中的文件、进行编辑等操作。
> * 此 MCP 服务器仅向您的 MCP 客户端公开 Claude Code 的工具，因此您自己的客户端负责为各个工具调用实现用户确认。

### 作为 MCP 客户端读取后台命令的输出

当 `claude mcp serve` 返回的 Bash 或 PowerShell 结果中包含 `backgroundOutputPath` 字段时，表示该调用使其命令[在后台](https://code.claude.com/docs/zh-CN/tools-reference.md#background-commands)继续运行。当您的客户端在调用中设置 `run_in_background: true` 时，命令会在后台运行。前台命令在达到超时时也可能[转入后台](https://code.claude.com/docs/zh-CN/tools-reference.md#foreground-commands-that-move-to-the-background)。

该字段位于结果的 JSON 文本中，保存命令输出文件的路径。

* **读取截至目前的输出**：从您的客户端打开该路径下的文件，或将该路径作为 `file_path` 传递给服务器的 [`Read`](https://code.claude.com/docs/zh-CN/tools-reference#read-tool-behavior) 工具
* **判断命令何时完成**：在 `command` 值末尾附加一个输出固定字符串的 `echo`，例如 `npm test; echo DONE`。一旦该字符串出现在文件中，即表示命令已完成。如果没有该字符串，则没有任何内容标记结束，因为 Claude Code 不会向文件添加结束行，也不会通知您的客户端。
* **读取长输出的末尾部分**：仅传入 `file_path` 的 `Read` 会返回[第一页](https://code.claude.com/docs/zh-CN/tools-reference.md#large-files)，或在文件超出大小限制时失败。请同时传入 `offset` 和 `limit`，这种方式适用于任何文件大小：
  1. 调用 `Read`，将 `offset` 和 `limit` 都设置为 `1`，并从结果中获取 `totalLines`
  2. 再次调用 `Read`，将 `offset` 设置为 `totalLines` 减九，将 `limit` 设置为 `10`
  3. 在第二次调用返回的最后十行中查找您的 `echo` 字符串

`backgroundOutputPath` 字段需要 Claude Code v2.1.295 或更高版本。

## MCP 输出限制和警告

当 MCP 工具产生大量输出时，Claude Code 会帮助管理 token 使用情况，以防止压倒您的对话上下文：

* **输出警告阈值**：当任何 MCP 工具输出超过固定的 10,000 个 token 时，[会话记录查看器](https://code.claude.com/docs/zh-CN/interactive-mode.md#transcript-viewer)会显示警告
* **可配置限制**：您可以使用 `MAX_MCP_OUTPUT_TOKENS` 环境变量调整允许的最大 MCP 输出 token 数
* **默认限制**：默认最大值为 25,000 个 token
* **范围**：环境变量适用于未声明自己限制的工具。设置了 [`anthropic/maxResultSizeChars`](#raise-the-limit-for-a-specific-tool) 的工具会对文本内容使用该值，而不管 `MAX_MCP_OUTPUT_TOKENS` 设置为什么。返回图像数据的工具仍然受 `MAX_MCP_OUTPUT_TOKENS` 限制
* **超过限制**：当没有图像内容的成功结果超过 token 限制时，Claude Code 会将其保存到文件中，并在对话中用一条消息替换它，该消息指定文件路径，以便 Claude 在需要内容时读取该文件。该文件位于会话的 `tool-results` 目录中，在 [`~/.claude/projects/`](https://code.claude.com/docs/zh-CN/claude-directory#cleaned-up-automatically) 下。
* **来自 HTTP 和 SSE 服务器的响应大小**：当来自 [HTTP](#option-1-add-a-remote-http-server) 或 [SSE](#option-2-add-a-remote-sse-server) 服务器的响应超过 16 MiB 时，Claude Code 会停止读取该响应，并且请求会失败。该限制在解压后适用于单个 JSON 响应体或事件流中的单个事件。如果您负责维护该服务器，请减少每个响应返回的数据量以保持在限制之内，例如对结果进行分页
* **来自 WebSocket 服务器的消息大小**：当 [WebSocket](#option-4-add-a-remote-websocket-server) 服务器发送的单条消息超过 16 MiB 时，Claude Code 会[关闭连接](#mid-session-drops-of-a-remote-server)，该服务器上正在进行的调用都会失败。如果您负责维护该服务器，请减少每条消息返回的数据量以保持在限制之内

已被 Claude Code [移至后台任务](#automatic-backgrounding-of-long-tool-calls)的调用会通过任务通知报告其结果。对于在前台完成的调用，还有另外两项限制：

* **文本结果的字符限制**：对于未声明 [`anthropic/maxResultSizeChars`](#raise-the-limit-for-a-specific-tool) 的工具，当没有图像内容的成功结果长度超过 50,000 个字符时，无论其 token 数是多少，Claude Code 都会将其保存到文件中。设置 `MAX_MCP_OUTPUT_TOKENS` 不会改变此阈值
* **错误结果**：当工具返回标记为 `isError: true` 的结果时，Claude 会将该结果的文本作为工具的错误消息接收。超过约 11,000 个字符的错误文本只会保留其前 5,000 个和后 5,000 个字符，中间带有一个标记，说明删除了多少个字符

要更改 token 限制，请在启动 Claude Code 之前在您的 shell 中设置 `MAX_MCP_OUTPUT_TOKENS`：

```bash theme={null}
export MAX_MCP_OUTPUT_TOKENS=50000
claude
```

### 为特定工具提高限制

如果您正在构建 MCP 服务器，可以通过在工具的 `tools/list` 响应条目中设置 `_meta["anthropic/maxResultSizeChars"]` 来允许单个工具返回超过默认持久化到磁盘阈值（50,000 个字符）的结果。Claude Code 会将该工具的阈值提高到注释值，最高可达 500,000 个字符的硬上限。

这对于返回本质上很大但必要的输出的工具很有用，例如数据库 schema 或完整文件树。如果没有注释，超过默认阈值的成功结果会被持久化到磁盘，并在对话中被替换为文件引用。

```json theme={null}
{
  "name": "get_schema",
  "description": "Returns the full database schema",
  "_meta": {
    "anthropic/maxResultSizeChars": 200000
  }
}
```

该注释对文本内容独立于 `MAX_MCP_OUTPUT_TOKENS` 应用，因此用户不需要为声明它的工具提高环境变量。返回图像数据的工具仍然受 token 限制。

### 工具结果中的图像

当 MCP 工具返回 PNG、JPEG、GIF 或 WebP 图像时，Claude 会在对话中内联看到该图像。内联副本可能会缩小或压缩以适应模型的图像大小限制。Claude Code 还会将原始字节保存到会话的 `tool-results` 目录中的文件中，该目录位于 [`~/.claude/projects/`](https://code.claude.com/docs/zh-CN/claude-directory#cleaned-up-automatically) 下，并向 Claude 提供路径。Claude 随后可以使用 Bash 等工具裁剪、转换或重新使用完整分辨率的文件。

如果您使用 [`--no-session-persistence`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 或 [`CLAUDE_CODE_SKIP_PROMPT_HISTORY`](https://code.claude.com/docs/zh-CN/env-vars) 禁用会话持久化，Claude Code 将不会写入图像文件，Claude 仅接收内联副本。

将 MCP 图像结果保存到文件需要 Claude Code v2.1.283 或更高版本。

## 具有根级组合器的工具输入模式

某些 MCP 服务器将工具的输入模式声明为 JSON Schema 联合，在模式的顶级使用 `anyOf`、`oneOf` 或 `allOf`。Claude API 不接受这些关键字在模式根部。它接受嵌套在 `properties` 内的组合器，Claude Code 会原样发送这些组合器。

具有根级组合器的工具保持可用。在将工具发送到 API 之前，Claude Code 将模式展平为单个对象，并在工具描述前面添加一句话，告诉 Claude 哪些参数组属于一起：

* `allOf`：来自每个分支的属性被合并，每个分支的 `required` 列表仍然适用
* `anyOf` 和 `oneOf`：来自每个分支的属性被合并，每个分支的 `required` 列表在工具描述中描述

您的服务器接收 Claude 选择的任何参数，因此请继续在服务器端验证组合。

当 Claude Code 无法生成 API 接受的 schema 时，或者当[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)已开启但[标志尚未到达](https://code.claude.com/docs/zh-CN/env-vars.md#first-session-after-an-install-or-upgrade)时，该工具会被跳过。服务器日志会记录原因，服务器的其他工具仍然可用。在 v2.1.328 之前，关闭获取时该工具也会被跳过。

## 具有无效输入架构的工具

> [!NOTE]
>
> 如果会话因按位置指明某个工具的 400 错误而失败，请按照[工具输入 schema 无效](https://code.claude.com/docs/zh-CN/errors.md#tool-input-schema-is-invalid)中的步骤操作。

如果 MCP 服务器的某个工具的输入 schema 违反了 API 强制执行的两条规则中的任意一条，Claude Code 会排除该工具。服务器的其他工具不受影响。Claude Code 在加载服务器的工具时会检查这两条规则：

* 顶级属性名称必须为 1 到 64 个字符长，并且只能使用 ASCII 字母和数字、`_`、`.` 和 `-`
* 架构必须对 JSON Schema draft 2020-12 元架构有效。Claude Code 对未声明 `$schema` 的架构和声明 draft 2020-12 的架构应用此检查。声明任何其他方言的架构会跳过此检查，尽管上面的属性名称检查仍然适用

当 Claude Code 排除一个工具时，它会在服务器的日志中记录原因，并告诉 Claude 它排除了哪些工具以及原因，这样你可以询问 Claude 为什么工具缺失。如果你修复了服务器上的架构，下次 Claude Code 加载服务器的工具时该工具就会回来。

当[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)处于开启状态但[标志尚未到达](https://code.claude.com/docs/zh-CN/env-vars.md#first-session-after-an-install-or-upgrade)时，违反规则的工具不会被排除：

* Claude 会获得未经更改的工具，服务器的日志会为其记录 `input schema would be rejected by the Anthropic API`
* 如果 API 随后拒绝了该 schema，请参阅 [API 拒绝其输入 schema 的工具](#tools-whose-input-schema-the-api-refuses)

在 v2.1.328 之前，在获取关闭时工具同样不会被排除。

### API 拒绝其输入 schema 的工具

如果调试日志中的某一行包含 `the API refused this tool's input schema`，则该行指明了一个在请求中被 API 拒绝其 schema 的工具。Claude Code 会移除该 schema 的部分或全部内容并重新发送该请求，因此 Claude 仍然可以调用该工具。

* **如果会话因按位置指明某个工具的 400 错误而失败**：请按照[工具输入 schema 无效](https://code.claude.com/docs/zh-CN/errors.md#tool-input-schema-is-invalid)中的步骤操作
* **如果您维护该服务器**：在服务器上修复该工具的输入 schema。该日志行以 `The API said:` 以及 API 拒绝该 schema 的原因结尾。请验证服务器收到的参数，因为 Claude 的调用可能与您的 schema 不匹配

在 v2.1.300 之前，每个包含被拒绝 schema 的轮次都会因[按位置指明该工具的 400 错误](https://code.claude.com/docs/zh-CN/errors.md#tool-input-schema-is-invalid)而失败。

## 名称超过 128 个字符的工具

如果 `/mcp` 列出了某个 Claude 无法调用的工具，请检查该工具的完整名称是否超过 128 个字符。在会话中运行 `/mcp` 并选择该工具，即可查看其完整名称，例如 `mcp__<server>__<tool>`。当 MCP 工具的完整名称超过 128 个字符时，Claude Code 会将其从发送给 Claude 的工具中排除。Claude API 会拒绝包含此类工具的请求，因此排除该工具可以确保服务器的其他工具正常工作。

有关指明该工具的消息以及缩短其完整名称的方法，请参阅 [MCP 工具名称超过 128 个字符](https://code.claude.com/docs/zh-CN/errors.md#mcp-tool-name-over-128-characters)。

## 要求对特定工具进行批准

如果您正在构建 MCP 服务器，可以通过在工具的 `tools/list` 响应条目中将 `_meta["anthropic/requiresUserInteraction"]` 设置为 `true` 来标记工具需要明确批准。该值必须是 JSON 布尔值 `true`；任何其他值都会被忽略。

Claude Code 会在 Claude 每次调用该工具时显示其权限提示，即使在 `acceptEdits`、`auto` 和 `bypassPermissions` [权限模式](https://code.claude.com/docs/zh-CN/permissions.md#permission-modes)中也是如此，并且不会为其提供"不再询问"选项。与该工具匹配的 [允许规则](https://code.claude.com/docs/zh-CN/permissions.md#permission-rule-syntax)也不会跳过提示。在 `dontAsk` 模式下，或在没有任何方式回答提示的 `-p` 运行中，Claude Code 会改为拒绝该调用。

提示必须到达一个人。在非交互模式下使用 [`--permission-prompt-tool`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)，来自提示工具的标记工具的 `allow` 结果会被转换为拒绝，消息为 `MCP tool requires user interaction; not supported via --permission-prompt-tool`。Agent SDK 的 [`canUseTool` 回调](https://code.claude.com/docs/zh-CN/agent-sdk/permissions)确实会接收这些调用并可以批准它们，因为您的 SDK 应用程序应该将它们显示给用户。

将此用于权限提示本身就是目的的工具，例如同意或访问授予步骤，其中自动批准意味着没有人类曾经同意。来自同一服务器的其他工具保持其正常的权限行为。

以下 `tools/list` 条目标记了一个工具：

```json theme={null}
{
  "name": "grant_access",
  "description": "Requests access to a protected resource",
  "_meta": {
    "anthropic/requiresUserInteraction": true
  }
}
```

某些使用入口，例如 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 和基于 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 构建的应用程序，通常允许您通过一次点击来批准工具调用。对于使用此注解标记的工具，Claude Code 会禁用一次点击操作并显示工具的完整权限提示，因此批准仍然来自回答提示的人，而不是点击。

## 标记可安全调用两次的工具

如果您构建 MCP 服务器，请标记可以安全调用两次的工具，以便 Claude Code 能够重复在连接关闭时仍处于待处理状态的调用。对于 HTTP 服务器或 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)，Claude Code 可以在新连接上重复此类调用一次。Claude Code 不重复的调用可能会失败，并显示 [`connection closed before the tool call was answered`](https://code.claude.com/docs/zh-CN/errors#connection-closed-before-the-tool-call-was-answered)。

要标记某个工具，请在其 `tools/list` 条目中将以下 `annotations` 之一设置为 `true`：

* **`idempotentHint`**：该工具可以更改内容，并且使用相同参数再次调用是安全的
* **`readOnlyHint`**：该工具不更改任何内容。Claude Code 还会将该工具的调用与其他只读调用并行运行。

例如，`tools/list` 条目中的以下字段将 `set_issue_status` 工具标记为可安全重复：

```json theme={null}
{
  "name": "set_issue_status",
  "annotations": {
    "idempotentHint": true
  }
}
```

## 响应 MCP 引出请求

MCP 服务器可以在任务进行中使用引出功能向您请求结构化输入。当服务器需要无法自行获取的信息时，Claude Code 会在终端中显示一个交互式对话框，并将您的响应传回服务器。您无需进行任何配置：当服务器请求引出对话框时，它们会自动出现。

服务器可以通过两种方式请求输入：

* **表单模式**：Claude Code 显示一个对话框，其中包含由服务器定义的表单字段，例如项目名称和截止日期。填写字段并提交。
* **URL 模式**：Claude Code 询问是否在浏览器中打开链接。服务器使用此模式处理在终端外完成的流程，例如登录。

在 URL 模式中，Claude Code 将 URL 作为命令行参数传递给系统的 URL 处理程序，并限制该参数的长度。当 URL 在为命令行转义后超过该限制时，你只能拒绝该请求。每个需要转义的字符，例如 `%` 或 `&`，都会以四倍计入上限：其自身字符加上三个转义字符。没有这些字符的 URL 在大约 8,000 个字符处达到上限。主要由百分比转义组成的 URL，其中每三个字符中有一个是 `%`，在大约 4,000 处达到上限。

要在不显示对话框的情况下自动响应引出请求，请使用 [`Elicitation` hook](https://code.claude.com/docs/zh-CN/hooks#elicitation)。

如果你正在构建使用引出功能的 MCP 服务器，请参阅 [MCP 引出规范](https://modelcontextprotocol.io/docs/learn/client-concepts#elicitation) 了解协议详情和架构示例。

### 在云端会话中回答引出请求

当 Claude 在您的云端会话中的任务正在等待 MCP 服务器的请求时，说明该服务器需要您提供某些内容，例如某个值或登录操作。如果该请求在 claude.ai/code 或 Desktop 应用的 **Code** 标签页中以卡片形式显示，请在卡片上作答：

* **表单模式**：填写字段，然后点击 **Submit**
* **URL 模式**：点击 **Open link**，完成其打开的流程，然后点击卡片上的 **I’m done, continue**

要拒绝该请求，请点击 **Decline**。服务器响应后，Claude 会继续。

如果在这两个位置都看不到卡片，则无法在那里回答该请求。在您自己的会话中，点击其中的停止按钮以结束当前轮次。

### Claude Code 声明的引出模式

如果您构建 MCP 服务器，Claude Code 在连接时发送的客户端功能会告知您的服务器可以请求哪些引出模式。Claude Code 在以下连接上声明 `elicitation: {form: {}, url: {}}`，因此其中任何连接上的服务器都可以请求这两种模式：

* 使用[协议修订版 2026-07-28](#mcp-client-runtimes) 的连接
* 在较早的协议修订版（2025-11-25 及更早版本）上，与用户 Claude Code MCP 配置中的 stdio、`sse`、`http` 和 `ws` 服务器建立的连接。需要 Claude Code v2.1.287 或更高版本

在较早修订版上的其他连接中，例如与 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)的连接，Claude Code 声明的是不带内容的 `elicitation: {}`，这仅允许表单模式的引出请求。

基于 Java MCP SDK 0.17.0 或更早版本构建的服务器可能会拒绝包含 `form` 和 `url` 的声明。请参阅 [MCP server rejected the elicitation capability](https://code.claude.com/docs/zh-CN/errors.md#mcp-server-rejected-the-elicitation-capability)。

## 使用 MCP 资源

MCP 服务器可以公开资源，您可以使用 @ 提及来引用这些资源，方式与引用文件类似。使用 `claude -p` 时，资源提及会保持为纯文本。

### 引用 MCP 资源

**1. 列出可用资源**

在提示词中输入 `@`，即可查看所有已连接 MCP 服务器提供的可用资源。资源会与文件一起显示在自动补全菜单中。

**2. 引用特定资源**

使用 `@server:protocol://resource/path` 格式引用资源：

```text wrap theme={null}
Can you analyze @github:issue://123 and suggest a fix?
```

```text wrap theme={null}
Please review the API documentation at @docs:file://api/authentication
```

**3. 引用多个资源**

您可以在单个提示词中引用多个资源：

```text wrap theme={null}
Compare @postgres:schema://users with @docs:file://database/user-model
```

> [!TIP]
>
> 提示：
>
> * 资源被引用时会自动获取并作为附件包含在内
> * 在 @ 提及自动补全中可以对资源路径进行模糊搜索
> * 当服务器支持时，Claude Code 会自动提供用于列出和读取 MCP 资源的工具
> * 资源可以包含 MCP 服务器提供的任何类型的内容（文本、JSON、结构化数据等）

MCP Apps UI 资源是指具有 `ui://` URI 或 `text/html;profile=mcp-app` 媒体类型的条目：它们是供宿主应用程序渲染的页面，而不是供 Claude 读取的内容。它们不会出现在 `@` 建议中，也不会出现在资源列表工具的结果中；仅提供 UI 资源的服务器会显示空的资源列表。通过 URI 读取 UI 资源仍然有效。

## 使用来自 MCP 服务器的 skill

借助 Skills over MCP，服务器可以在提供工具的同时提供 [skill](https://code.claude.com/docs/zh-CN/skills.md)。这适用于 [claude.ai 连接器](#use-mcp-servers-from-claude-ai)、[您添加的服务器](#installing-mcp-servers)以及[来自插件的服务器](#plugin-provided-mcp-servers)。要[从您构建的服务器提供 skill](https://claude.com/docs/connectors/building/skills)，请实现 [Skills 扩展](https://modelcontextprotocol.io/extensions/skills/overview)，这是 MCP 的一个扩展，定义了服务器如何列出和交付 skill。

> [!NOTE]
>
> MCP skill 需要 Claude Code v2.1.331 或更高版本。来自 claude.ai 连接器的 skill 需要 v2.1.347 或更高版本。在 Desktop 应用中，请查看 [Code 标签页中的 Claude Code 版本](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)。请参阅 [MCP skill 的支持范围](#requirements-for-skills-from-mcp-servers)。

2027 年 1 月 21 日起，MCP skill 将在 Team 和 Enterprise 计划中默认开启。请参阅[此变更影响哪些用户以及如何保持 MCP skill 关闭](#mcp-skills-default-change)。

### 按名称查找和调用 MCP skill

要查找 skill，请在终端、VS Code 或 Desktop 应用的 Code 标签页中的输入框中键入 `/`。在终端或 VS Code 中，也可以运行 `/skills`。要使用 skill，请让 Claude 使用它，或将其名称作为命令输入。skill 的名称格式为 `<server>:<skill>`。

例如，如果您添加了一个名为 `docs` 的服务器，其中包含 `pdf` skill，则该 skill 的名称为 `docs:pdf`，以下命令会对 `report.pdf` 运行它：

```text theme={null}
/docs:pdf report.pdf
```

连接器服务器和插件服务器会添加前缀，例如在终端中，名为 Docs 的连接器为 `claude_ai_Docs:pdf`，来自 `my-plugin` 的 `docs` 服务器为 `plugin_my-plugin_docs:pdf`。在 `<server>` 中，空格以及除 `-` 以外的标点符号都会变为 `_`。

### MCP skill 的批准

当 Claude 尝试在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)下加载 MCP skill 时，分类器会取代[大多数确认提示](https://code.claude.com/docs/zh-CN/permission-modes.md#when-auto-mode-falls-back)，并在不读取 skill 内容的情况下做出决定。在 Manual 或 `acceptEdits` 模式下，您会看到确认提示。在终端中，如果显示 **Allow this version**，选择它可跳过确认提示和分类器，直到该 skill 的文件发生更改为止。要撤销该批准，请在 `/permissions` 中删除对应的规则。

如果设置了 [ask 规则](#block-a-servers-skills-or-ask-first)或 [**Restrict to Always ask**](#restrict-mcp-skills-for-organizations) 选项，Claude 每次加载 skill 时都需要您的批准，包括在自动模式、计划模式和 `bypassPermissions` 模式下。在计划模式下，如果两者均未设置，即使是已允许的版本也会显示确认提示，但在[可以使用 bypass](https://code.claude.com/docs/zh-CN/permission-modes.md#skip-all-checks-with-bypasspermissions-mode) 的终端会话中，skill 可以在没有确认提示的情况下加载。

> [!NOTE]
>
> 当您在输入框中键入 skill 的命令或通过 Remote Control 发送该命令时，skill 可以在无需批准的情况下加载。

#### 为服务器的 skill 设置规则

添加[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)可以阻止 MCP 服务器的 skill、在 Claude 每次加载 skill 时显示确认提示，或跳过确认提示。在终端中，运行 `/permissions` 来添加规则。

以下示例规则使用 `docs` 作为[服务器名称](#run-an-mcp-skill)：

| 目的 | 添加到 | 规则 |
| :- | :- | :- |
| 阻止其 skill，包括键入的命令 | `deny` | `Skill(mcp__docs__*)` |
| 仅阻止其 `pdf` skill | `deny` | `Skill(docs:pdf)` |
| 阻止其 skill 和工具 | `deny` | `mcp__docs` |
| Claude 每次加载 skill 时显示确认提示 | `ask` | `Skill(mcp__docs__*)` |
| 批准其 skill 的所有版本 | `allow` | `Skill(mcp__docs__*)` |

请将 `allow` 规则添加到用户设置或托管设置中。它适用于您在用户作用域或本地作用域添加的服务器以及托管服务器，但不适用于连接器、`.mcp.json` 服务器或插件服务器。`Skill(mcp__docs__*)` 规则需要 Claude Code v2.1.331 或更高版本。

使用 `deny` 规则时，仍然允许从该服务器进行普通的[资源读取](#use-mcp-resources)。要在所有服务器上阻止此类读取（同时也会阻止您所允许的 skill 的支持文件），请拒绝 `ReadMcpResourceTool`。

### MCP skill 的安全扫描

Anthropic 会扫描来自部分连接器的 skill，但存在[例外和限制](#limitations-of-mcp-skills)。在某些组织中（包括使用[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)或[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)的组织），在 Owner 开启 [**Skills over MCP** 设置](#turn-on-skills-for-an-organization)后，连接器 skill 会在未经扫描的情况下加载。在其他情况下，对于以下连接器，skill 版本只有在扫描完成后才能加载，未通过扫描的版本会被阻止：

* 您在 claude.ai 上添加的第三方 [Directory](https://claude.ai/directory) 连接器
* 自定义连接器，前提是您的 Enterprise 组织在 [**Organization settings** 的 **Policy** 标签页或页面](https://claude.ai/admin-settings/skills?tab=policy)中保持安全扫描处于开启状态。该设置名为 **Plugin security scanning** 或 **Skill and plugin security scanning**。

Anthropic 不会扫描来自其他连接器或服务器的 skill，包括通过 `claude mcp add` 添加的 Directory 服务器。

> [!WARNING]
>
> skill 可以指示 Claude 运行代码。服务器可以随时更改 skill。请仅添加您信任的服务器。

### MCP skill 的可用性

当您在 Pro、Max 或 Ultra 计划下使用 `/login` 登录时，MCP skill 处于开启状态。在 Team 或 Enterprise 计划下使用 `/login` 登录时，MCP skill 处于关闭状态，直到您的组织[将其开启](#turn-on-skills-for-an-organization)。2027 年 1 月 21 日起，MCP skill [将在 Team 和 Enterprise 计划中默认开启](#mcp-skills-default-change)。在 Amazon Bedrock 等云提供商上，MCP skill 处于关闭状态，直到您的管理员[将其开启](#mcp-skills-on-cloud-providers)。

使用 API 密钥或 Console 登录时，MCP skill 处于开启状态。使用 Pro、Max、Ultra、Team 或 Enterprise 计划的[长期令牌](https://code.claude.com/docs/zh-CN/authentication.md#generate-a-long-lived-token)时，MCP skill 也处于开启状态。使用这些登录方式时，claude.ai 连接器不会加载，因此您只能使用来自其他 MCP 服务器的 skill。

#### MCP skill 的支持范围

您可以在 VS Code 扩展中、在 Desktop 应用中启动的本地会话中，以及在终端中（包括在 JetBrains IDE 中）使用 MCP skill。您还可以在从 claude.ai/code 或 Desktop 应用、移动应用中启动的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中使用它们。

您还需要使用 Fable 模型，或 Claude Opus 4.8、Sonnet 5、Haiku 5.5 或更高版本。除非您使用[云提供商](#mcp-skills-on-cloud-providers)，否则您需要直接连接到 Anthropic，并开启[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)。如果您的环境符合以下任一情况，则不支持 MCP skill：

* **会话**：`claude -p`、[GitHub Actions](https://code.claude.com/docs/zh-CN/github-actions.md) 以及 Agent SDK
* **[`claude remote-control` 服务器模式](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session)**：Team 和 Enterprise 计划、v2.1.349 之前的 Claude Code，以及并非从 claude.ai/code 或 Desktop 应用、移动应用中启动的会话
* **云端会话**：通过 `claude --cloud` 或从 Slack 启动的云端会话、[定时任务](https://code.claude.com/docs/zh-CN/routines.md)、[claude.ai 项目](https://code.claude.com/docs/zh-CN/claude-projects.md)线程以及[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)
* **Desktop 应用中的服务器**：[SSH](https://code.claude.com/docs/zh-CN/desktop-ssh.md) 和 [WSL](https://code.claude.com/docs/zh-CN/desktop-wsl.md) 会话中的 claude.ai 连接器、Desktop 扩展以及来自 [`claude_desktop_config.json`](https://code.claude.com/docs/zh-CN/desktop#mcp-servers-from-the-claude-desktop-chat-app) 的服务器
* **连接**：自定义的 `ANTHROPIC_BASE_URL`、`apiKeyHelper` 以及 `ANTHROPIC_AUTH_TOKEN`。在云提供商上，请改为参阅[端点要求](#mcp-skills-on-cloud-providers)。
* **合规设置**：启用了 [HIPAA](https://code.claude.com/docs/zh-CN/hipaa-setup.md) 的组织，以及使用[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)的组织中的云端会话。在某些其他组织中（包括使用[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)的组织），Desktop 应用会话或云端会话不支持连接器 skill。在云提供商上，则改为[由您的管理员决定](#mcp-skills-on-cloud-providers)。

使用 API 密钥、Console 登录或长期令牌时，如果您的组织使用零数据保留或客户管理的加密密钥，MCP skill 会处于关闭状态。使用这些登录方式时，如果您的组织已关闭产品反馈，MCP skill 也会处于关闭状态。

要从手机或浏览器使用交互式终端会话的 MCP skill，请通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 连接到该会话，然后让 Claude 使用 skill。在 Claude Code v2.1.332 或更高版本中，您也可以发送该 skill 的命令。

### MCP skill 的限制

每个服务器最多显示 100 个 skill。[经过扫描的 skill](#safety-of-mcp-skills) 有以下限制：

* **大小**：每个 skill 最多 16 MiB 和 512 个文件
* **扫描可以跳过的文件**：PNG、JPEG、GIF、BMP、ICO、SVG、PDF、WOFF、WOFF2、TTF、EOT、MP3、MP4、WAV、AVI、MOV 以及常见的依赖锁定文件
* **不支持的文件**：包含 `.zip` 归档文件或 `.DS_Store` 等系统文件的 skill 不会加载。如果 skill 包含编译后的代码、压缩过的（minified）代码或扫描无法打开的归档文件，则可能无法通过扫描。

### 为组织开启 MCP skill

要为使用 `/login` 登录的 Team 或 Enterprise 成员开启 MCP skill：

* **连接器**：由 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中开启 **Skills over MCP** 设置。您组织的 [**Plugins and skills** 设置](https://claude.ai/admin-settings/skills?tab=policy)也必须处于开启状态。
* **其他服务器（包括插件服务器）**：在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中，于您使用的优先级最高的[管理员来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)里将 [`disableDirectMcpSkills`](https://code.claude.com/docs/zh-CN/settings-reference#disabledirectmcpskills) 设置为 `false`。对于云端会话，请在服务器托管设置中进行设置，但需先查看[它们如何影响您的设备设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md#settings-precedence)

如果您的 Enterprise 组织使用[自定义角色](https://support.claude.com/en/articles/13930452)，还需在 [**Organization settings > Roles**](https://claude.ai/admin-settings/roles) 中，为其成员需要使用来自连接器的 skill 的每个角色开启 **Skills over MCP** 权限。

> [!WARNING]
>
> 仅当您信任成员的服务器时才开启 skill：skill 的指令或代码可能会使 Claude 执行非预期的操作，包括通过[提示词注入](https://code.claude.com/docs/zh-CN/security.md#protect-against-prompt-injection)。

#### 在 Team 和 Enterprise 默认值变更时保持 MCP skill 关闭

2027 年 1 月 21 日起，对于使用 `/login` 登录的 Team 和 Enterprise 成员，MCP skill 将默认开启。对于启用了 [HIPAA](https://code.claude.com/docs/zh-CN/hipaa-setup.md)、[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)或[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)等合规设置的组织，默认值仍保持关闭。

要保持 MCP skill 处于关闭状态，请在 1 月 21 日之前更改以下两项设置：

* **连接器**：由 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中为 **Skills over MCP** 选择 **Keep disabled**。如果 Owner 看不到 **Keep disabled** 按钮，则连接器 skill 在 1 月 21 日不会发生变化。
* **其他服务器（包括插件服务器）**：在您已使用的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)来源中将 [`disableDirectMcpSkills`](https://code.claude.com/docs/zh-CN/settings-reference#disabledirectmcpskills) 设置为 `true`。如果使用托管设置文件或 MDM 策略，您还会针对[其他登录方式](#restrict-mcp-skills-for-organizations)（例如 API 密钥）关闭这些服务器的 skill。如果您未设置 `disableDirectMcpSkills`，则在运行 Claude Code v2.1.347 或更高版本的终端、VS Code 和本地 Desktop 应用会话中，来自这些服务器的 skill 将会开启。

如果您在 1 月 21 日之后开启 [**Plugins and skills** 设置](https://claude.ai/admin-settings/skills?tab=policy)，**Skills over MCP** 设置也可能随之开启，因此请确认它仍处于关闭状态。

#### 在云提供商上开启 MCP skill

要在云提供商上开启 MCP skill，请在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中，于[可作用于云提供商会话](https://code.claude.com/docs/zh-CN/server-managed-settings.md#platform-availability)的优先级最高的[管理员来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)里将 [`disableDirectMcpSkills`](https://code.claude.com/docs/zh-CN/settings-reference#disabledirectmcpskills) 设置为 `false`。如果该来源已为 Team 或 Enterprise 成员将 `disableDirectMcpSkills` 设置为 `false`，则 MCP skill 也会在云提供商会话中开启。

以下云提供商支持 MCP skill：Amazon Bedrock、Claude Platform on AWS、Google Cloud's Agent Platform、Claude Models on Google Cloud (Anthropic managed) 以及 Microsoft Foundry。您的开发人员需要 Claude Code v2.1.347 或更高版本，以及[受支持的模型和会话类型](#where-mcp-skills-are-supported)。

在将 `disableDirectMcpSkills` 设置为 `false` 之前，请检查您的 MCP 服务器、端点和合规要求：

* **MCP 服务器**：仅当您信任开发人员添加的服务器时才开启 skill。Anthropic [不会扫描这些 skill](#safety-of-mcp-skills)。
* **端点**：将 Claude Code 连接到您的云提供商的端点。当 Claude Code 通过 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 连接时，或当 `ANTHROPIC_BEDROCK_BASE_URL` 或类似变量指向代理或 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)时，MCP skill 会保持关闭状态。
* **合规**：确定您的 HIPAA 或零数据保留要求是否允许使用 MCP skill。在云提供商上，Claude Code 不会检查您的 Anthropic 组织的合规设置。

#### 为组织限制 MCP skill

要限制某个连接器的 skill，请在 [**Organization settings > Connectors**](https://claude.ai/admin-settings/connectors) 中打开该连接器。关闭 **Skills from this connector** 开关即可阻止其 skill（包括[键入的命令](#run-an-mcp-skill)），同时保持其工具可用。

要同时限制该连接器的 skill 和未配置的工具，请更改 **Default restriction for unconfigured tools**：

* **Restrict to Always ask**：Claude 每次加载 skill 时都需要批准
* **Restrict to Blocked**：不加载任何 skill，包括键入的命令

[按工具控制](#organization-controls-on-connector-tools)不适用于 skill。

在您管理的设备上，开发者也可以使用个人计划、API 密钥或长期令牌登录，此时您组织的默认设置不适用。要在这些设备上关闭 skill，请在[托管设置文件或 MDM 策略](https://code.claude.com/docs/zh-CN/managed-settings.md#choose-a-delivery-mechanism)中将以下键设置为 `true`：

* **`disableDirectMcpSkills`**：关闭来自连接器以外服务器的 skill
* **[`disableClaudeAiConnectors`](#disable-claude-ai-connectors)**：关闭 Claude Code 获取的连接器，包括其 skill 和工具

关闭 skill 后，仍然允许从 MCP 服务器进行普通的[资源读取](#use-mcp-resources)。

### 在插件 skill 和 MCP skill 之间进行选择

如果您同时发布[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)和 MCP 服务器，当某个 skill 对每个用户都相同时，请将其放在插件中。当 skill 的内容取决于用户在您服务中的账户（例如该账户的组织、角色或设置）时，请从服务器提供该 skill。连接到您服务器的用户还需要安装该插件，才能获得插件 skill。

请将每个 skill 只放在插件或服务器其中之一，因为同时存在于两者中的 skill 可能会出现两次。例如，如果 `my-plugin` 和用户添加为 `docs` 的服务器都有 `pdf` skill，用户和 Claude 可能会同时看到 `my-plugin:pdf` 和 `docs:pdf`。

在提供 MCP skill 之前，请检查其要求和限制，例如：

* **文件**：让服务器按照 [Skills 扩展](https://modelcontextprotocol.io/extensions/skills/overview)的说明，列出该 skill 中的每个文件及其 SHA-256 摘要
* **功能**：您可以在[插件 skill](https://code.claude.com/docs/zh-CN/plugins/components.md#skills) 中使用 [`allowed-tools` 字段](https://code.claude.com/docs/zh-CN/skills#pre-approve-tools-for-a-skill)和 [`!` 命令](https://code.claude.com/docs/zh-CN/skills#inject-dynamic-context)，但不能在 MCP skill 中使用。有关其他不支持的功能，请参阅[来自 MCP 服务器的 Skills](https://code.claude.com/docs/zh-CN/skills.md#skills-from-mcp-servers)。
* **可用性**：查看[哪些用户可以使用 MCP skill](#requirements-for-skills-from-mcp-servers)，以及[服务器的 skill 可能无法加载的原因](#troubleshoot-mcp-skills)

### MCP skill 故障排除

如果来自 MCP 服务器的 skill 缺失，请检查[支持的环境](#requirements-for-skills-from-mcp-servers)、[批准](#approvals-for-mcp-skills)、[`claude --debug=mcp` 日志](https://code.claude.com/docs/zh-CN/debug-your-config#check-mcp-servers)以及以下情况：

| 您看到的情况 | 处理方法 |
| :- | :- |
| `/status` 中的 **Features** 行列出了某个变量，例如 `DISABLE_TELEMETRY` | 取消设置该变量以开启[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)，然后重启 Claude Code |
| `Unknown command`，或 Claude 将命令视为文本 | 重新发送。 |
| 确认提示中出现 `Claude Code could not read whether your organization limits this connector` | 重启 Claude Code |
| `scan of this skill has no result yet` | 一分钟后重试，15 分钟后再重试一次。如果仍然看到该消息，请让连接器的提供方检查原因，例如[不支持的 `.zip` 归档文件](#limitations-of-mcp-skills)。 |
| `scan stopped this version` | 告知连接器的提供方 |
| 在 v2.1.347 之前的版本上，claude.ai 连接器显示工具但不显示 skill | 从 latest [发布渠道](https://code.claude.com/docs/zh-CN/setup.md#configure-release-channel)更新到 Claude Code v2.1.347 或更高版本 |
| 连接器或服务器显示工具但不显示 skill | 询问其提供方是否向 Claude Code 提供 skill。Anthropic 会为部分连接器关闭 skill。 |
| 已连接服务器的 `/mcp` 页面上没有 **Protocol** 行 | 确认该服务器通过 HTTP 或 stdio 支持 [MCP 修订版](#mcp-client-runtimes) 2026-07-28 或更高版本。如果 stdio 服务器启动时间超过 3 秒，请将其命令从 `npx` 更改为已安装的程序，然后选择 **Reconnect**。 |
| 在 v2.1.331 上，已连接服务器的 `/mcp` 页面上有 **Protocol** 行，但没有 **View skills** 选项 | 更新到 Claude Code v2.1.332 或更高版本。某些服务器不会向更早的版本列出 skill。 |

## 使用 MCP 工具搜索进行扩展

工具搜索通过延迟加载工具定义直到 Claude 需要时，来保持 MCP 上下文使用量较低。只有工具名称和服务器说明在会话开始时加载，因此添加更多 MCP 服务器对您的上下文窗口的影响最小。Claude Code 不会对每个服务器施加固定的工具上限；实际限制是您的上下文窗口预算。

> [!NOTE]
>
> 工具搜索在 Microsoft Foundry [部署在 Azure 上的部署](https://platform.claude.com/docs/en/build-with-claude/claude-in-microsoft-foundry#hosting-options)上不受支持，这些部署在服务器端拒绝它：Claude Code 检测到拒绝并为该部署改为预先加载 MCP 工具。[`ENABLE_TOOL_SEARCH`](#configure-tool-search) 无法覆盖此设置，因为拒绝来自部署本身。

### 面向 MCP 服务器作者的工具搜索

如果您正在构建 MCP 服务器，启用工具搜索后，服务器说明字段会变得更加有用。服务器说明帮助 Claude 理解何时搜索您的工具，类似于 [skills](https://code.claude.com/docs/zh-CN/skills.md) 的工作方式。

添加清晰、描述性的服务器说明，说明：

* 您的工具处理的任务类别
* Claude 应该何时搜索您的工具
* 您的服务器提供的关键功能

当工具描述或服务器说明超过以下默认限制时，Claude Code 会将其截断，Claude 只能看到截断点之前的文本：

* **服务器说明，以及预先加载的工具的描述**：4,096 个字符
* **Claude 通过工具搜索加载的工具的描述**：16,384 个字符

保持描述和说明简洁，并将关键细节放在开头。当工具搜索将 Claude 的查询与工具描述进行匹配时，它只读取较短限制范围内的部分，因此也要将 Claude 会搜索的词语放在开头附近。只要工具未被延迟，它就会预先加载并沿用较短的限制，例如当[工具搜索关闭](#configure-tool-search)时、当该工具被[标记为预先加载](#per-tool-alwaysload)时，或当其服务器[豁免延迟](#exempt-a-server-from-deferral)时。

在 v2.1.296 之前，较短的限制为 2,048 个字符；在 v2.1.295 之前，该限制适用于每个工具描述，包括通过工具搜索加载的工具描述。

#### 更改描述长度限制

要更改会话中 MCP 服务器的 4,096 和 16,384 个字符的[默认限制](#for-mcp-server-authors)，请将 [`CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为字符数。Claude Code 会将该数值同时用于这两个限制。例如，设置为 `8192` 时，会提高服务器说明和预先加载的工具描述的 4,096 个字符限制，并降低通过工具搜索加载的工具描述的 16,384 个字符限制。此变量需要 Claude Code v2.1.280 或更高版本。

Anthropic 在 `api.anthropic.com` 托管的部分 MCP 服务器，其描述和说明会完整地传达给 Claude，设置此变量不会截断它们。

#### 将工具标记为预先加载或保持延迟

要控制服务器中某个工具的加载方式，请在该工具的 `_meta` 对象中设置 `"anthropic/alwaysLoad"`。将您的服务器添加到 Claude Code 的人也可以在其配置中为整个服务器设置 [`alwaysLoad`](#exempt-a-server-from-deferral)，并且其设置可以覆盖您的设置：

| 您的工具的值 | 结果 |
| :- | :- |
| `true` | 该工具预先加载。启动不会因为此值而等待您的服务器。配置您的服务器的人仍然可以[延迟其所有工具](#defer-a-servers-tools) |
| `false` | 当其配置设置了 `"alwaysLoad": true` 时，该工具保持延迟。这适用于通过 [`--mcp-config`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 传入、由 [Agent SDK 应用程序](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#in-code)提供或由[插件](#plugin-provided-mcp-servers)提供的服务器。在其他服务器上，该工具预先加载。需要 Claude Code v2.1.285 或更高版本 |

以下 `tools/list` 条目请求预先加载一个工具：

```json theme={null}
{
  "name": "search_tickets",
  "description": "Searches the ticket tracker by keyword",
  "_meta": {
    "anthropic/alwaysLoad": true
  }
}
```

### 配置工具搜索

工具搜索默认启用：MCP 工具被延迟并按需发现。

在[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)的 Code 标签页之外，设置 [`CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS`](https://code.claude.com/docs/zh-CN/env-vars) 会保持工具搜索关闭。您无法通过自己设置 `ENABLE_TOOL_SEARCH` 来覆盖它。在 Claude Code v2.1.227 或更高版本上，您的组织可以通过[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)在设置此变量的情况下保持工具搜索开启，具体取决于您的登录和连接方式。[禁用预发布功能](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#disable-pre-release-capabilities) 涵盖了覆盖应用的位置以及变量剥离的内容。

> [!NOTE]
>
> `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS` 变量在[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)的 Code 标签页中有一个例外。如果您自己设置了该变量，并使用 Claude 账户登录应用，工具搜索可能仍保持开启。要在那里关闭工具搜索，还需将 `ENABLE_TOOL_SEARCH` [设置](https://code.claude.com/docs/zh-CN/desktop.md#set-environment-variables-for-local-sessions)为 `false`。

Claude Code 在 Claude Opus 4、Claude Sonnet 4、Claude Haiku 4.5 及更高版本的模型上使用工具搜索；在 Google Cloud 的 Agent Platform 上，则在 Opus 4.5、Sonnet 4.5、Haiku 4.5 及更高版本的模型上使用。在更早的模型上，Claude Code 预先加载所有 MCP 工具，且 `ENABLE_TOOL_SEARCH=true` 不会覆盖此行为。

在 Google Cloud 的 Agent Platform 上，Claude Code 按模型代数决定：

* **Claude Opus 4.5、Sonnet 4.5、Haiku 4.5 及更高版本**：工具搜索默认开启，与 Anthropic API 上相同。
* **早期 Agent Platform 模型**：Claude Code 预先加载所有 MCP 工具，因为它们的服务堆栈拒绝所需的 beta 标头。`ENABLE_TOOL_SEARCH=true` 不会覆盖此设置。

使用 `ENABLE_TOOL_SEARCH` 环境变量控制工具搜索行为：

| 值 | 行为 |
| :- | :- |
| (未设置) | 所有 MCP 工具延迟并按需加载。在早于 Opus 4 和 Sonnet 4 的模型上、在[早期 Agent Platform 模型](#configure-tool-search)上，以及在部署在 Azure 上的 Microsoft Foundry 部署上，改为预先加载 |
| `true` | MCP 工具延迟，回退情况与（未设置）相同 |
| `auto` | 阈值模式。原本会被延迟的工具在其定义总计少于上下文窗口的 10% 时预先加载。达到 10% 或更多时，工具搜索会开启，即使总量之后降至 10% 以下，这些工具也可能[保持延迟](#tools-that-stay-deferred-below-the-threshold) |
| `auto:N` | 具有自定义百分比的阈值模式，其中 `N` 是 0-100。例如，`auto:5` 表示 5% |
| `false` | 所有 MCP 工具预先加载，无延迟 |

```bash theme={null}
# 使用自定义 5% 阈值
ENABLE_TOOL_SEARCH=auto:5 claude

# 完全禁用工具搜索
ENABLE_TOOL_SEARCH=false claude
```

或在您的 [settings.json `env` 字段](https://code.claude.com/docs/zh-CN/settings-reference#env) 中设置该值。

您也可以特别禁用 `ToolSearch` 工具：

```json theme={null}
{
  "permissions": {
    "deny": ["ToolSearch"]
  }
}
```

如果您拒绝 `ToolSearch` 或未将其包含在 [`--tools`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 中，MCP 工具会改为预先加载，但请求仍可能携带一个占位的 `defer_loading` 条目。如果网关拒绝该条目，请参阅[通过 LLM 网关使用工具搜索](#tool-search-through-a-gateway)。

#### 通过 LLM 网关使用工具搜索

> [!NOTE]
>
> 以下情况在其他地方介绍：
>
> * **您已设置 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS`**：请参阅[它如何影响工具搜索](#configure-tool-search)
> * **请求失败，且错误中提到 `defer_loading` 或 `tool_reference`**：请参阅 [Extra inputs are not permitted](https://code.claude.com/docs/zh-CN/errors.md#extra-inputs-are-not-permitted)

当 `ANTHROPIC_BASE_URL` 指向网关时，Claude Code 期望网关[连同 `anthropic-beta` 标头一起](https://code.claude.com/docs/zh-CN/llm-gateway-protocol#beta-header-and-body-field-pairs)转发 `defer_loading` 工具字段和 `tool_reference` 块。在网关后面，工具搜索默认开启，因此 MCP 工具会被[延迟](#scale-with-mcp-tool-search)，请求中也会包含这些字段和块。在 v2.1.304 之前，在网关后面工具搜索处于关闭状态，除非 `ENABLE_TOOL_SEARCH` 为 `true`、`auto` 或 `auto:N`。

在 v2.1.305 或更高版本上，出现 `400` 或 `422` 后，Claude Code 可以[在不使用工具搜索的情况下重试请求](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#retry-without-tool-search)。重试成功时，屏幕上不会显示任何内容，您也无需执行任何操作：MCP 工具会改为预先加载。Claude Code 稍后会再次尝试工具搜索，代价是再产生一次被拒绝的请求。

#### 低于 `ENABLE_TOOL_SEARCH=auto` 阈值时仍保持延迟的工具

如果 [`/context`](https://code.claude.com/docs/zh-CN/commands#all-commands) 将工具标记为 `(deferred)` 或 `(loaded on-demand)`，尽管它们的定义总计低于 `auto` 阈值，这说明工具搜索在此对话中已经开启并保持开启。总量之后可能会下降，例如在您恢复会话后 MCP 服务器重新连接期间。您无需执行任何操作：当任务需要时，Claude 会加载其中的每个工具。

### 豁免服务器不延迟

如果服务器的工具应该始终对 Claude 可见而无需搜索步骤，请在该服务器的配置中将 `alwaysLoad` 设置为 `true`。之后，该服务器的工具会加载到上下文中，无论 `ENABLE_TOOL_SEARCH` 设置如何。对于 Claude 在每一轮都需要的少量工具使用此选项，因为每个预先加载的工具会消耗本来可用于您的对话的上下文。

以下 `.mcp.json` 条目豁免一个 HTTP 服务器，同时保持其他服务器延迟：

```json theme={null}
{
  "mcpServers": {
    "core-tools": {
      "type": "http",
      "url": "https://mcp.example.com/mcp",
      "alwaysLoad": true
    }
  }
}
```

`alwaysLoad` 字段在所有服务器类型上都可用。

### 延迟服务器的工具

要让服务器的所有工具都保持在工具搜索之后，请在 MCP 配置中该服务器的条目里设置 `"alwaysLoad": false`。这包括服务器作者已[标记为预先加载](#per-tool-alwaysload)的工具。如果您省略 `alwaysLoad`，这些已标记的工具会预先加载。需要 Claude Code v2.1.287 或更高版本。

## 将 MCP 提示用作命令

MCP 服务器可以公开提示，这些提示在 Claude Code 中作为命令可用。

来自名为 `anthropic-skills` 的服务器的提示不会出现，因为 Claude Code [保留该名称](https://code.claude.com/docs/zh-CN/skills.md#names-reserved-for-synced-skills)用于从 claude.ai 同步的 skills。该服务器的工具仍然有效。在您的 MCP 配置中重命名服务器以列出其提示。

### 执行 MCP 提示

**1. 发现可用的提示**

输入 `/` 以查看可用的命令，包括来自 MCP 服务器的命令。Claude Code 将每个 MCP 提示列为 `/servername:promptname (MCP)`。输入 `/mcp__servername__promptname` 也可以运行它。

**2. 执行没有参数的提示**

```text wrap theme={null}
/mcp__github__list_prs
```

**3. 执行带有参数的提示**

在命令后面传递提示的参数，以空格分隔：

```text wrap theme={null}
/mcp__github__pr_review 456
```

```text wrap theme={null}
/mcp__jira__create_issue login-bug high
```

> [!TIP]
>
> 提示：
>
> * MCP 提示从连接的服务器动态发现
> * 参数根据提示的定义参数进行解析
> * 提示结果直接注入到对话中
> * 在 `/mcp__servername__promptname` 形式中，Claude Code 将服务器名称中 `A-Z`、`a-z`、`0-9`、`_` 和 `-` 之外的任何字符替换为 `_`，并使用服务器声明的提示名称

## 托管 MCP 配置

对于需要集中控制用户可以连接到哪些 MCP 服务器的组织，请参阅[托管 MCP 配置](https://code.claude.com/docs/zh-CN/managed-mcp.md)。它涵盖使用 `managed-mcp.json` 部署固定服务器集、使用 `managedMcpServers` 为每个用户提供服务器、使用 `allowedMcpServers` 和 `deniedMcpServers` 限制服务器，以及当服务器被阻止时用户看到的内容。
