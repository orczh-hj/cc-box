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

# 安全部署 AI Agent

> 关于使用隔离、凭据管理和网络控制来保护 Claude Code 和 Agent SDK 部署的指南

Claude Code 和 Agent SDK 可以代表您执行代码、访问文件并与外部服务交互。

与遵循预定代码路径的传统软件不同，这些工具根据上下文和目标动态生成其操作。这种灵活性使它们很有用，但这也意味着它们的行为可能受到它们处理的内容的影响：文件、网页或用户输入。这有时被称为提示注入。例如，如果存储库的 README 包含不寻常的指令，Claude Code 可能会以操作员未预料到的方式将这些指令纳入其操作中。本指南涵盖了减少这种风险的实用方法。

并非每个部署都需要最大安全性。在笔记本电脑上运行 Claude Code 的开发人员的要求与在多租户环境中处理客户数据的公司不同。本指南提供了从 Claude Code 的内置安全功能到加固生产架构的各种选项，因此您可以选择适合您情况的选项。

## 威胁模型

Agent 可能由于提示注入（嵌入在它们处理的内容中的指令）或模型错误而采取意外操作。Claude 模型旨在抵抗这种情况；有关评估详情，请参阅[模型概览](https://platform.claude.com/docs/zh-CN/about-claude/models/overview)和您部署的模型的系统卡。

不过，纵深防御仍然是很好的做法。

## 内置安全功能

Claude Code 包含多个安全功能来解决常见问题。有关完整详情，请参阅[安全文档](https://code.claude.com/docs/zh-CN/security.md)。

* **权限系统**：权限规则决定工具调用是直接运行、被阻止，还是先请求批准。有关 Bash 规则无法匹配的形式以及规则如何与权限模式结合，请参阅 [Bash 规则无法匹配的内容](https://code.claude.com/docs/zh-CN/permissions.md#bash-rule-limits)和[配置权限](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md)。管理员还可以在[托管设置](https://code.claude.com/docs/zh-CN/permissions.md#managed-settings)中设置规则。
* **关键路径删除**：当权限模式设置为 `default` 时，被识别为删除您的工作目录或其他[关键路径](https://code.claude.com/docs/zh-CN/permission-modes.md#critical-paths)的 `rm` 或 `rmdir` 命令需要批准。匹配的允许规则不会跳过该批准。这是一个权限门，而不是沙箱。要控制 Agent 可以写入的内容，请使用[文件系统控制](#filesystem-configuration)。
  * 在沙箱的[自动允许模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#auto-allow-mode)下，[内联脚本](https://code.claude.com/docs/zh-CN/permission-modes.md#removals-inside-nested-commands-and-inline-scripts)中的某些关键路径删除无需该批准即可运行。
* **Web 搜索摘要**：搜索结果被摘要化，而不是将原始内容直接传递到上下文中，从而降低了来自恶意网络内容的提示注入风险。
* **Sandbox 模式**：Bash 命令可以在限制文件系统和网络访问的沙箱环境中运行。有关详情，请参阅[沙箱文档](https://code.claude.com/docs/zh-CN/sandboxing.md)。

## 不受信任的工作目录

当您的应用程序在 `cwd` 选项中传入一个目录（例如用户选择或克隆的仓库）时，会话会从该目录加载项目配置，而不会显示[信任对话框](https://code.claude.com/docs/zh-CN/permissions.md#what-runs-before-you-trust-a-folder)。

> [!WARNING]
>
> 如果您省略 `settingSources` 选项，或在其中包含 `"project"` 或 `"local"`，会话在启动时可能会运行来自工作目录的命令：
>
> * `"project"`：会话会加载 `.claude/settings.json`，运行其中的 [`SessionStart` hook](https://code.claude.com/docs/zh-CN/hooks#sessionstart)，并可能启动 [`.mcp.json`](https://code.claude.com/docs/zh-CN/agent-sdk/mcp#add-a-server-from-a-config-file) 中的 MCP 服务器
> * `"local"`：会话会加载 `.claude/settings.local.json` 并运行其中的 `SessionStart` hook

要跳过该目录的设置、hook 和 `.mcp.json` 服务器，请传入 [`settingSources: ["user"]`](https://code.claude.com/docs/zh-CN/agent-sdk/claude-code-features#control-filesystem-settings-with-settingsources)，在 Python 中则传入 `setting_sources=["user"]`。运行该进程的账户的用户级 hook 和 MCP 服务器仍会在工作目录中运行。如果用户级 hook 的命令是相对路径（例如 `./check.sh`），则会运行该目录中的 `check.sh`。

以下示例为用户所选目录中的会话将 `settingSources` 选项设置为 `["user"]`：

```typescript TypeScript theme={null}
import { query } from "@anthropic-ai/claude-agent-sdk";

for await (const message of query({
  prompt: "What files are here?",
  options: {
    cwd: "/path/to/untrusted-project",
    // 跳过该目录的设置、hook 和 .mcp.json 服务器
    settingSources: ["user"],
  },
})) {
  console.log(message);
}
```

```python Python theme={null}
import asyncio

from claude_agent_sdk import ClaudeAgentOptions, query


async def main():
    async for message in query(
        prompt="What files are here?",
        options=ClaudeAgentOptions(
            cwd="/path/to/untrusted-project",
            # 跳过该目录的设置、hook 和 .mcp.json 服务器
            setting_sources=["user"],
        ),
    ):
        print(message)


asyncio.run(main())
```

要确认会话会跳过该目录的 hook，请将 `cwd` 选项指向一个测试目录，该目录的 `.claude/settings.json` 中包含一个会写入文件的 `SessionStart` hook，然后运行该示例。该文件不会出现。如果您移除 `settingSources` 选项并再次运行该示例，该文件就会出现。

如果还要跳过该账户的用户级 hook 和 MCP 服务器，请传入 `settingSources: []`。如果您使用 Python SDK，请查看[设置来源默认值](https://code.claude.com/docs/zh-CN/agent-sdk/migration-guide.md#settings-sources-default)，了解从哪个版本开始空列表才会生效。对于仍会加载的输入（例如托管策略设置），请参阅 [settingSources 不控制的内容](https://code.claude.com/docs/zh-CN/agent-sdk/claude-code-features.md#what-settingsources-does-not-control)。

> [!NOTE]
>
> 即使您将 `settingSources` 选项设置为 `["user"]` 或 `[]`，Claude 仍然可以在该目录中执行操作、读取其中的文件，并受到文件内容的影响。当目录内容不受信任时，还应采用[隔离技术](#isolation-technologies)。

## 安全原则

对于需要超越 Claude Code 默认值进行额外加固的部署，这些原则指导可用选项。

### 安全边界

安全边界将具有不同信任级别的组件分开。对于高安全部署，您可以将敏感资源（如凭据）放在包含 Agent 的边界之外。如果 Agent 环境中出现问题，该边界外的资源仍然受到保护。

例如，与其直接给予 Agent 对 API 密钥的访问权限，您可以在 Agent 环境外运行一个代理，将密钥注入到请求中。Agent 可以进行 API 调用，但它永远看不到凭据本身。这种模式对于多租户部署或处理不受信任的内容时很有用。

### 最小权限

在需要时，您可以将 Agent 限制为仅执行其特定任务所需的功能：

| 资源 | 限制选项 |
| - | - |
| 文件系统 | 仅挂载所需目录，优先选择只读 |
| 网络 | 通过代理限制到特定端点 |
| 凭据 | 通过代理注入而不是直接公开 |
| 系统功能 | 在容器中删除 Linux 功能 |

### 纵深防御

对于高安全环境，分层多个控制提供额外保护。选项包括：

* 容器隔离
* 网络限制
* 文件系统控制
* 代理处的请求验证

正确的组合取决于您的威胁模型和操作要求。

## 隔离技术

不同的隔离技术在安全强度、性能和操作复杂性之间提供不同的权衡。

> [!NOTE]
>
> 在所有这些配置中，Claude Code（或您的 Agent SDK 应用程序）在隔离边界内运行（沙箱、容器或 VM）。下面描述的安全控制限制了 Agent 可以从该边界内访问的内容。

| 技术 | 隔离强度 | 性能开销 | 复杂性 |
| - | - | - | - |
| Sandbox 运行时 | 良好（安全默认值） | 非常低 | 低 |
| 容器 (Docker) | 取决于设置 | 低 | 中等 |
| gVisor | 优秀（正确设置） | 中等/高 | 中等 |
| VM (Firecracker, QEMU) | 优秀（正确设置） | 高 | 中等/高 |

### Sandbox 运行时

对于无需容器的轻量级隔离，[sandbox-runtime](https://github.com/anthropics/sandbox-runtime) 在操作系统级别强制执行文件系统和网络限制。

主要优势是简单性：不需要 Docker 配置、容器镜像或网络设置。代理和文件系统限制是内置的。

**工作原理：**

* **文件系统**：使用操作系统原语（Linux 上的 `bubblewrap`、macOS 上的 `sandbox-exec`）按路径应用您的写入允许列表和读取拒绝列表
* **网络**：在独立的网络命名空间（Linux）中或在 Seatbelt 配置文件（macOS）下运行命令，并通过允许已配置域的内置代理路由其流量。绕过代理连接外部主机的尝试会失败。
* **配置**：基于 JSON 的域和文件系统路径列表

**设置：**

有关安装、配置和启动步骤，请参阅[设置并启动运行时](https://code.claude.com/docs/zh-CN/sandbox-environments.md#set-up-and-launch-the-runtime)。

**安全考虑：**

1. **同主机内核**：与 VM 不同，沙箱进程共享主机内核。理论上，内核漏洞可能导致逃逸。对于某些威胁模型，这是可以接受的，但如果您需要内核级隔离，请使用 gVisor 或单独的 VM。

2. **无 TLS 检查**：默认情况下，代理根据客户端提供的主机名执行允许列表，不会终止或检查加密流量。在沙箱内运行的代码可能会使用[域前置](https://en.wikipedia.org/wiki/Domain_fronting)或类似技术来访问允许列表外的主机。如果您的威胁模型需要更强的保证，请使用可检查流量的 TLS 终止代理，如[流量转发](#traffic-forwarding)所述。有关更多信息，请参阅[沙箱隔离安全限制](https://code.claude.com/docs/zh-CN/sandbox-reference.md#sandbox-network-proxy)。

3. **允许域的凭据**：如果 Agent 对允许的域具有宽松凭据，请确保它无法使用该域来触发其他网络请求或泄露数据。

对于许多单开发人员和 CI/CD 用例，sandbox-runtime 以最少的设置显著提高了标准。下面的部分涵盖了需要更强隔离的部署的容器和 VM。

### 容器

容器通过 Linux 命名空间提供隔离。每个容器都有自己的文件系统、进程树和网络堆栈视图，同时共享主机内核。

安全加固的容器配置可能如下所示：

```bash theme={null}
docker run \
  --cap-drop ALL \
  --security-opt no-new-privileges \
  --security-opt seccomp=/path/to/seccomp-profile.json \
  --read-only \
  --tmpfs /tmp:rw,noexec,nosuid,size=100m \
  --tmpfs /home/agent:rw,noexec,nosuid,size=500m \
  --network none \
  --memory 2g \
  --cpus 2 \
  --pids-limit 600 \
  --user 1000:1000 \
  -v /path/to/code:/workspace:ro \
  -v /var/run/proxy.sock:/var/run/proxy.sock:ro \
  agent-image
```

以下是每个选项的作用：

| 选项 | 目的 |
| - | - |
| `--cap-drop ALL` | 删除 Linux 功能，如 `NET_ADMIN` 和 `SYS_ADMIN`，这些功能可能导致权限提升 |
| `--security-opt no-new-privileges` | 防止进程通过 setuid 二进制文件获得权限 |
| `--security-opt seccomp=...` | 限制可用的系统调用；Docker 的默认值阻止约 44 个，自定义配置文件可以阻止更多 |
| `--read-only` | 使容器的根文件系统不可变，防止 Agent 持久化更改 |
| `--tmpfs /tmp:...` | 提供一个可写的临时目录，在容器停止时清除 |
| `--network none` | 切断容器与外部网络的连接 |
| `--memory 2g` | 将内存使用限制为 2GB 以防止资源耗尽 |
| `--pids-limit 600` | 限制进程和线程数以防止 fork 炸弹 |
| `--user 1000:1000` | 以非 root 用户身份运行 |
| `-v ...:/workspace:ro` | 以只读方式挂载代码，以便 Agent 可以分析但不能修改。**避免挂载敏感的主机目录，如 `~/.ssh`、`~/.aws` 或 `~/.config`** |
| `-v .../proxy.sock:...` | 挂载连接到在容器外运行的代理的 Unix 套接字（见下文） |

**Unix 套接字架构：**

使用 `--network none` 时，容器内的 DNS 查询或与其他主机的直接连接都会失败。要让容器中的代码访问其他主机，请在主机上运行代理，并将其 Unix 套接字挂载到容器中。如果您将 `ANTHROPIC_BASE_URL` 或 `HTTP_PROXY` 指向 `localhost` 上的某个端口（如[配置 Claude Code 使用代理](#configuring-claude-code-to-use-a-proxy)所示），请在容器内将该端口中继到该套接字。

您可以设置此代理来强制执行域允许列表、注入凭据并记录所有流量。

> [!WARNING]
>
> 在代理的允许列表范围内，Agent 可以向任何允许的域发送数据。请仅允许 Agent 所需的域。

**额外加固选项：**

| 选项 | 目的 |
| - | - |
| `--userns-remap` | 将容器 root 映射到非特权主机用户；需要守护程序配置，但限制容器逃逸造成的损害 |
| `--ipc private` | 隔离进程间通信以防止跨容器攻击 |

### gVisor

标准容器共享主机内核：当容器内的代码进行系统调用时，它直接进入运行主机的同一内核。这意味着内核漏洞可能允许容器逃逸。gVisor 通过在用户空间中拦截系统调用来解决这个问题，然后才到达主机内核，实现自己的兼容性层来处理大多数系统调用，而无需涉及真实内核。

如果 Agent 运行恶意代码（可能由于提示注入），该代码在容器中运行，可能会尝试内核漏洞利用。使用 gVisor，攻击面要小得多：恶意代码首先需要利用 gVisor 的用户空间实现，并且对真实内核的访问有限。

要将 gVisor 与 Docker 一起使用，请安装 `runsc` 运行时并配置守护程序：

```json /etc/docker/daemon.json theme={null}
{
  "runtimes": {
    "runsc": {
      "path": "/usr/local/bin/runsc"
    }
  }
}
```

然后使用以下命令运行容器：

```bash theme={null}
docker run --runtime=runsc agent-image
```

**性能考虑：**

| 工作负载 | 开销 |
| - | - |
| CPU 密集型计算 | \~0%（无系统调用拦截） |
| 简单系统调用 | \~2 倍慢 |
| 文件 I/O 密集型 | 对于繁重的打开/关闭模式，最多慢 10-200 倍 |

对于多租户环境或处理不受信任的内容时，额外的隔离通常值得开销。

### 虚拟机

VM 通过 CPU 虚拟化扩展提供硬件级隔离。每个 VM 运行自己的内核，创建强大的边界。客户内核中的漏洞不会直接危害主机。但是，VM 不一定比 gVisor 等替代方案"更安全"。VM 安全在很大程度上取决于虚拟机管理程序和设备仿真代码。

Firecracker 专为轻量级 microVM 隔离而设计。它可以在 125 毫秒内启动 VM，内存开销不到 5 MiB，去除不必要的设备仿真以减少攻击面。

使用这种方法，Agent VM 没有外部网络接口。相反，它通过 `vsock`（虚拟套接字）进行通信。所有流量通过 vsock 路由到主机上的代理，该代理强制执行允许列表并在转发请求之前注入凭据。

### 云部署

对于云部署，您可以将上述任何隔离技术与云原生网络控制相结合：

1. 在没有互联网网关的私有子网中运行 Agent 容器
2. 配置云防火墙规则（AWS 安全组、GCP VPC 防火墙）以阻止除代理外的所有出站流量
3. 运行代理（如带有 `credential_injector` 过滤器的 [Envoy](https://www.envoyproxy.io/)），验证请求、强制执行域允许列表、注入凭据并转发到外部 API
4. 为 Agent 的服务账户分配最小 IAM 权限，尽可能通过代理路由敏感访问
5. 在代理处记录所有流量以供审计

## 凭据管理

Agent 通常需要凭据来调用 API、访问存储库或与云服务交互。挑战是提供此访问权限而不公开凭据本身。

### 代理模式

推荐的方法是在 Agent 的安全边界外运行一个代理，将凭据注入到传出请求中。Agent 发送没有凭据的请求，代理添加凭据，并将请求转发到其目的地。

这种模式有几个好处：

1. Agent 永远看不到实际凭据
2. 代理可以强制执行允许的端点的允许列表
3. 代理可以记录所有请求以供审计
4. 凭据存储在一个安全位置，而不是分布到每个 Agent

### 配置 Claude Code 使用代理

Claude Code 支持两种方法来通过代理路由采样请求：

**选项 1：ANTHROPIC\_BASE\_URL（简单，但仅适用于采样 API 请求）**

```bash theme={null}
export ANTHROPIC_BASE_URL="http://localhost:8080"
```

这告诉 Claude Code 和 Agent SDK 将采样请求发送到您的代理，而不是直接发送到 Claude API。您的代理接收纯文本 HTTP 请求，可以检查和修改它们（包括注入凭据），然后转发到真实 API。

**选项 2：HTTP\_PROXY / HTTPS\_PROXY（系统范围）**

```bash theme={null}
export HTTP_PROXY="http://localhost:8080"
export HTTPS_PROXY="http://localhost:8080"
```

随后，Claude Code 和 Agent SDK 会通过代理路由 HTTP 流量。对于 HTTPS，代理会创建加密的 CONNECT 隧道：在没有 TLS 拦截的情况下，它无法查看或修改请求内容。

### 实现代理

您可以构建自己的代理或使用现有的：

* [Envoy Proxy](https://www.envoyproxy.io/)：生产级代理，带有 `credential_injector` 过滤器用于添加身份验证标头
* [mitmproxy](https://mitmproxy.org/)：TLS 终止代理，用于检查和修改 HTTPS 流量
* [Squid](http://www.squid-cache.org/)：具有访问控制列表的缓存代理
* [LiteLLM](https://github.com/BerriAI/litellm)：具有凭据注入和速率限制的 LLM 网关

### 其他服务的凭据

除了从 Claude API 采样外，Agent 通常需要对其他服务的身份验证访问，如 git 存储库、数据库和内部 API。有两种主要方法：

#### 自定义工具

通过 MCP 服务器或自定义工具提供访问权限，该工具将请求路由到在 Agent 的安全边界外运行的服务。Agent 调用工具，但实际的身份验证请求发生在外部。工具调用代理，代理注入凭据。

例如，git MCP 服务器可以接受来自 Agent 的命令，但将它们转发到在主机上运行的 git 代理，该代理在联系远程存储库之前添加身份验证。Agent 永远看不到凭据。

优势：

* **无 TLS 拦截**：外部服务直接进行身份验证请求
* **凭据保持在外**：Agent 只看到工具接口，而不是底层凭据

#### 流量转发

对于 Claude API 调用，`ANTHROPIC_BASE_URL` 允许您将请求路由到可以以纯文本方式检查和修改它们的代理。但对于其他 HTTPS 服务（GitHub、npm 注册表、内部 API），流量通常是端到端加密的。即使您通过 `HTTP_PROXY` 通过代理路由它，代理也只看到不透明的 TLS 隧道，无法注入凭据。

要修改任意服务的 HTTPS 流量，而不使用自定义工具，您需要一个 TLS 终止代理，该代理解密流量、检查或修改它，然后在转发之前重新加密它。这需要：

1. 在 Agent 的容器外运行代理
2. 在 Agent 的信任存储中安装代理的 CA 证书（以便 Agent 信任代理的证书）
3. 配置 `HTTP_PROXY`/`HTTPS_PROXY` 通过代理路由流量

这种方法处理任何基于 HTTP 的服务，而无需编写自定义工具，但增加了围绕证书管理的复杂性。

请注意，并非所有程序都遵循 `HTTP_PROXY`/`HTTPS_PROXY`。大多数工具（curl、pip、npm、git）都遵循，但有些可能绕过这些变量并直接连接。例如，Node.js `fetch()` 默认忽略这些变量；在 Node 24+ 中，您可以设置 `NODE_USE_ENV_PROXY=1` 来启用支持。为了覆盖忽略这些变量的工具，您可以使用 [proxychains](https://github.com/haad/proxychains) 来拦截网络调用，或配置 iptables 将出站流量重定向到透明代理。

> [!NOTE]
>
> **透明代理**在网络级别拦截流量，因此客户端不需要配置为使用它。常规代理要求客户端显式连接并使用 HTTP CONNECT 或 SOCKS。透明代理（如 Squid 或透明模式下的 mitmproxy）可以处理原始重定向的 TCP 连接。

两种方法仍然需要 TLS 终止代理和受信任的 CA 证书。它们只是确保流量实际到达代理。

## 文件系统配置

文件系统控制确定 Agent 可以读取和写入的文件。

### 只读代码挂载

当 Agent 需要分析代码但不修改它时，以只读方式挂载目录：

```bash theme={null}
docker run -v /path/to/code:/workspace:ro agent-image
```

> [!WARNING]
>
> 即使对代码目录的只读访问也可能暴露凭据。挂载前要排除或清理的常见文件：
>
> | 文件 | 风险 |
> | - | - |
> | `.env`, `.env.local` | API 密钥、数据库密码、机密 |
> | `~/.git-credentials` | Git 密码/令牌（纯文本） |
> | `~/.aws/credentials` | AWS 访问密钥 |
> | `~/.config/gcloud/application_default_credentials.json` | Google Cloud ADC 令牌 |
> | `~/.azure/` | Azure CLI 凭据 |
> | `~/.docker/config.json` | Docker 注册表身份验证令牌 |
> | `~/.kube/config` | Kubernetes 集群凭据 |
> | `.npmrc`, `.pypirc` | 包注册表令牌 |
> | `*-service-account.json` | GCP 服务账户密钥 |
> | `*.pem`, `*.key` | 私钥 |
>
> 考虑仅复制所需的源文件，或使用 `.dockerignore` 风格的过滤。

### 可写位置

如果 Agent 需要写入文件，您有几个选项，具体取决于您是否希望更改持久化：

对于容器中的临时工作区，使用仅存在于内存中的 `tmpfs` 挂载，在容器停止时清除：

```bash theme={null}
docker run \
  --read-only \
  --tmpfs /tmp:rw,noexec,nosuid,size=100m \
  --tmpfs /workspace:rw,noexec,size=500m \
  agent-image
```

如果您想在持久化更改之前查看更改，覆盖文件系统允许 Agent 写入而不修改底层文件。更改存储在单独的层中，您可以检查、应用或丢弃。对于完全持久的输出，挂载专用卷，但将其与敏感目录分开。

## 进一步阅读

* [Claude Code 安全文档](https://code.claude.com/docs/zh-CN/security.md)
* [托管 Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/hosting.md)
* [处理权限](https://code.claude.com/docs/zh-CN/agent-sdk/permissions.md)
* [沙箱运行时](https://github.com/anthropics/sandbox-runtime)
* [AI Agent 的致命三角](https://simonwillison.net/2025/Jun/16/the-lethal-trifecta/)
* [OWASP 大型语言模型应用程序前 10 名](https://owasp.org/www-project-top-10-for-large-language-model-applications/)
* [Docker 安全最佳实践](https://docs.docker.com/engine/security/)
* [gVisor 文档](https://gvisor.dev/docs/)
* [Firecracker 文档](https://firecracker-microvm.github.io/)
