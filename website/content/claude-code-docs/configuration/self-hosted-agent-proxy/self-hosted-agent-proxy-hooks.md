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

# 自托管 Agent Proxy 的请求 hook 与脱敏

> 为自托管 Agent Proxy 编写请求 hook，在代理的检查中对标头和查询值进行脱敏，或从请求中移除标头。

编写、测试并安装一个请求 hook，用于通过[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 阻止或应答请求。您还可以在代理发送给 Anthropic 的检查中[对标头和查询值进行脱敏](#redact-or-strip-header-and-query-values)，或从请求中移除标头。

## 请求 hook

请求 hook 是一个可选的可执行文件，名为 `request`，位于 `SELF_HOSTED_AGENT_PROXY_HOOKS_DIR` 环境变量所指定的文件夹中。它是一个程序，或者是一个其解释器位于代理所在机器上的脚本。该 hook 在 Anthropic 检查请求之前运行，可以阻止请求或应答请求。请将所有规则放在一个 hook 中，并按请求的主机选择规则。

代理会对发往 `api.anthropic.com` 以外主机的请求运行该 hook，不限端口，包括 IPv4 地址，也包括纯 HTTP 请求。它会解密该 hook 覆盖的每个连接。在 443 以外的端口上，除非客户端以 TLS 握手打开隧道，否则该隧道被视为纯 HTTP。

## 请求 hook 的存放位置

Agent Proxy 仅在启动时查找一次请求 hook，并且仅当 `SELF_HOSTED_AGENT_PROXY_HOOKS_DIR` 环境变量指明其位置时才会运行它。

在 VM 或 Kubernetes 中设置该变量并安装 hook：

* **在 VM 上**：按照[将 Agent Proxy 作为服务运行](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#run-the-agent-proxy-as-a-service)中的说明，将该变量添加到代理的单元（即其 systemd 服务文件）中。以 755 `root:root` 权限将 hook 安装在模式为 755 `root:root` 的文件夹中，例如 `/etc/agent-proxy/hooks`，这样代理的账户可以运行它，但无法修改它。
* **在 Kubernetes 中**：将该变量添加到 pod spec 的 `env` 中。在镜像中创建该文件夹，并从标记为 `immutable: true` 的 ConfigMap 将 hook 作为单个文件 `request` 挂载到其中，使用 `subPath: request` 和 `defaultMode: 0755`。

如果 `request` 不是带有执行位的常规文件，代理将拒绝启动。如果该文件夹、`request` 或其上级的任何目录可被组或所有人写入，或者其所有者既不是 root 也不是代理的账户，代理同样会拒绝启动。如果该文件夹或 `request` 不存在，代理会在没有 hook 的情况下启动，并记录 `agent_proxy_hook_missing`。

## 请求 hook 读取的内容

Agent Proxy 以代理的账户运行请求 hook，不带参数，不使用 shell，并以 `/` 作为工作目录。hook 从标准输入读取 HTTP/1.1 格式的请求：

* **请求行**：绝对形式的目标，包含其 scheme、主机和端口，例如 `GET https://git.example.com:443/org/repo/info/refs?service=git-upload-pack HTTP/1.1`。主机为小写，不带末尾的点，国际化域名以 punycode（`xn--`）表示。查询包含其真实值，包括已脱敏的参数。
* **标头**：先是 `Host`，然后是会话发送的标头，不包括 `Proxy-Authorization` 或 `SELF_HOSTED_AGENT_PROXY_STRIP_HEADERS` 中的标头。会话的 `Authorization` 和已脱敏的标头以其真实值提供。重复的标头以一行提供，其值为代理所转发的值。
* **正文**：在一个空行之后，最多到 [`SELF_HOSTED_AGENT_PROXY_HOOK_MAX_BODY_BYTES`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference#proxy-settings) 中的限制。分块正文以一个块的形式提供。更长的正文仅对 hook 截断，代理仍会转发完整的正文。如果正文到达过慢，代理会在不运行 hook 的情况下应答 503。

hook 的环境包含三个变量：`PATH=/usr/local/bin:/usr/bin:/bin`、`CLAUDE_AGENT_PROXY_REQUEST_ID`，以及设置为 `1` 或 `0` 的 `CLAUDE_AGENT_PROXY_BODY_TRUNCATED`。hook 不会获得[会话的凭据](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#request-details-in-each-check)。

## 请求 hook 的应答方式

请求 hook 通过其退出码进行应答：

* **0 表示放行**：Anthropic 检查该请求，与没有 hook 时相同。hook 无需将标准输入读到末尾。
* **2 表示阻止**：会话收到 403，正文为 hook 写入标准错误的内容。如果 hook 没有写入任何内容，正文为空。在退出码为 0 或 2 时，代理会忽略标准输出。
* **3 表示响应**：代理将 hook 写入标准输出的内容逐字节作为完整响应发送给会话，然后关闭连接。代理不添加任何内容，仅检查输出是否非空，因此请写入完整的 HTTP/1.1 响应。
* **其他任何情况都应答 503**：其他退出码、信号、退出码为 3 但没有输出，或者在[超时时间](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#proxy-settings)内未退出。超时时，代理会终止 hook 的进程组。请求不会回退到 Anthropic 的检查。

hook 的应答无法向请求添加凭据、更改其标头，或更改代理发送它的目标。

## 请求 hook 的规则

编写请求 hook 时请遵循以下规则：

* **仅安装您信任的 hook**：hook 能看到每个会话的 `Authorization` 和正文，并且可以读取代理自身的文件，包括其密钥。不要让它记录或存储这些内容。
* **失败时关闭**：即使 hook 启动的某个程序被终止，退出码 0 也会放行请求。在每次读取和每个命令后加上 `|| exit 1`，并避免使用管道，因为在 `sh` 中，管道的状态仅取决于其最后一个命令。使用 `grep` 时，仅将退出码 1 视为无匹配。
* **按代理转发的方式解析**：以字节形式读取输入，仅在 CRLF 处拆分行，仅在 ASCII 空格处拆分请求行。在 Go 中，使用 `url.ParseQuery` 解析查询，如果它返回错误，则阻止该请求。如果某条规则检查正文，即使没有 `Content-Length` 标头也要读取正文，因为分块正文不带该标头。
  * **只读取一次**：在请求行之后，用一个命令读取您要检查的标头和正文，因为之后再次读取标准输入可能会遗漏它们。
* **服务器解读不同的查询**：如果某条规则检查查询，请在解析之前阻止包含原始 `#` 或 `;`、大于 `0x7F` 的字节或损坏的百分号转义的查询。如果某条规则检查某个参数，还要阻止重复该参数的查询。

### hook 匹配的方法、主机和路径

让请求 hook 的规则与服务器路由所依据的内容相匹配：

* **方法和路径覆盖**：服务器可能会使用 `X-HTTP-Method-Override` 或 `X-Original-URL` 等标头中指定的方法或路径。如果某条 hook 规则按方法或路径匹配，或者某个 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 具有方法或路径限制，请[移除](#redact-or-strip-header-and-query-values)服务器所遵循的覆盖标头。例如，在 `SELF_HOSTED_AGENT_PROXY_STRIP_HEADERS` 中列出 `X-HTTP-Method*`、`X-Method-Override`、`X-Original-*` 和 `X-Rewrite-URL`。
* **`_method` 参数**：对于遵循 `_method` 参数的主机，请让规则与该服务器读取它的方式相匹配。
* **按发送形式的主机名**：hook 获得的是客户端发送的主机名或 IPv4 地址，因此针对某个主机名的规则仅覆盖该名称。如果阻止必须覆盖整个服务器，请仅放行您列出的主机，并阻止其余主机。
* **仍为百分号编码的路径和查询**：服务器可能会在路由请求之前解码目标、删除点段、重复的斜杠或 `;` 参数，或忽略字母大小写。请匹配服务器路由所依据的形式，并阻止在一次解码后仍处于编码状态的路径，或者仅放行您列出的目标，并阻止其余目标。

### hook 的截断正文、应答和速度

编写请求 hook 时，请为截断的正文、应答和负载做好规划：

* **截断的正文**：当 `CLAUDE_AGENT_PROXY_BODY_TRUNCATED` 为 `1` 时，代理仍会转发完整的正文。如果某条规则读取正文，请阻止此类请求。
* **只应答任何客户端都可以看到的内容**：阻止或应答发生在任何会话被检查之前，因此只包含您愿意提供给任何能访问代理的客户端的内容。对放入响应中的任何请求文本进行转义。
* **保持快速**：同时运行的数量超过 `SELF_HOSTED_AGENT_PROXY_HOOK_MAX_PROCESSES` 时，请求会等待，如果在[超时时间](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#proxy-settings)内没有任何运行结束，代理会应答 503。

## 请求 hook 示例

此示例 hook 会阻止发往 `git.example.com` 或任何 IPv4 地址的 `DELETE` 方法请求，并放行其他所有请求。它假定 `SELF_HOSTED_AGENT_PROXY_STRIP_HEADERS` 环境变量列出了[覆盖标头](#methods-hosts-and-paths-a-hook-matches) `X-HTTP-Method*`、`X-Method-Override`、`X-Original-*` 和 `X-Rewrite-URL`：

```sh theme={null}
#!/bin/sh
read -r method target _ || exit 1
host=${target#*://}
host=${host%%[:/]*}
case "$host" in
git.example.com) ;;
*[!0-9.]*) exit 0 ;;
esac
if [ "$method" = DELETE ]; then
  echo "deletes are blocked by our proxy rules" >&2
  exit 2
fi
exit 0
```

### 测试请求 hook

在您[安装并阅读请求 hook](#install-a-request-hook) 之后，在 Agent Proxy 使用它启动之前对其进行测试。在命令中，将 `<hooks folder>` 替换为您安装 hook 的文件夹路径。

以代理的账户，在设置了两个 `CLAUDE_AGENT_PROXY_*` 环境变量的情况下，将一个示例请求通过管道传入 hook：

```sh theme={null}
printf '%s\r\n' 'GET https://git.example.com:443/ HTTP/1.1' 'Host: git.example.com' '' | env -i PATH=/usr/local/bin:/usr/bin:/bin CLAUDE_AGENT_PROXY_REQUEST_ID=0 CLAUDE_AGENT_PROXY_BODY_TRUNCATED=0 <hooks folder>/request
```

在该命令之后立即运行 `echo $?` 查看退出码。当 hook 在其[超时时间](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#proxy-settings)内充裕地以 0、2 或 3 退出时，测试即为成功。退出码为 3 时，它必须已写入完整的 HTTP 响应。

## 安装请求 hook

请将新的或修改过的请求 hook 安装在正在运行的代理尚未使用的位置，因为代理会对每个请求运行 `request`。

要安装 hook，请按以下步骤操作：

**1. 在新的文件夹或 ConfigMap 中安装 hook**

按照[请求 hook 的存放位置](#where-a-request-hook-lives)中的说明，将 `request` 安装在一个新的、由 root 拥有的 hooks 文件夹或一个新的 ConfigMap 中。

**2. 阅读并测试 hook**

在 hook 首次运行之前（包括测试运行）阅读它：包括已安装的整个 `request` 文件或 ConfigMap 的 `request` 数据，以及它运行的任何文件。对照[请求 hook 的规则](#rules-for-a-request-hook)进行检查，然后[测试它](#test-a-request-hook)。

**3. 让代理指向该 hook**

将 `SELF_HOSTED_AGENT_PROXY_HOOKS_DIR` [环境变量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#run-the-agent-proxy-as-a-service)指向新文件夹，或将 pod 的挂载指向新的 ConfigMap，然后重启代理。如果代理停机时间[超过 runner 的租期](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)，runner 可能会退出并中断其会话。要在 Kubernetes 中重启它，请推出修改后的 pod spec，并[等待推出完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。

**4. 检查代理的日志**

检查代理自该次启动起直到其 `agent_proxy_listening` 行的日志中，没有 `agent_proxy_hook_missing` 行。

**5. 发送测试请求**

从一个会话中，向不存在的路径或其他安全目标发送一个会被 hook 阻止或应答的请求。检查其 `agent_proxy_hook_answered` 日志行的 `reason` 为 `block` 或 `respond`。仅有 403 也可能来自 Anthropic 的检查。

使用请求 hook 时，请求正文和 hook 的输出会经过代理临时文件夹 `TMPDIR`（默认为 `/tmp`）中的文件。请将该文件夹放在您信任的磁盘上，并确保其空间足以容纳 `SELF_HOSTED_AGENT_PROXY_HOOK_MAX_PROCESSES` 个达到 hook 正文限制的正文，外加该输出。

## 对标头和查询值进行脱敏或移除

要使某个标头值不进入 [Anthropic 的检查](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#request-details-in-each-check)，请对其进行脱敏或移除。您还可以对查询值进行脱敏，但仅[尽力而为](#limits-of-query-redaction)。

每个脱敏或移除设置都是一个环境变量。在对某个值进行脱敏之前，请检查其[对 bundle 规则的影响](#effect-of-redaction-on-bundle-rules)。然后在代理的 [systemd 服务文件或 pod spec](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#run-the-agent-proxy-as-a-service) 中设置该变量，并重启代理。

下表显示了在每个设置下，检查、主机和您的[请求 hook](#request-hooks) 分别获得的内容：

| 设置 | Anthropic 的检查获得的内容 | 主机和您的请求 hook 获得的内容 |
| :- | :- | :- |
| `SELF_HOSTED_AGENT_PROXY_REDACT_HEADERS` | 每个列出的标头，其值为 `redacted-by-agent-proxy` | 真实值 |
| `SELF_HOSTED_AGENT_PROXY_REDACT_QUERY_KEYS` | 每个列出的查询参数，其值为 `redacted-by-agent-proxy`，[尽力而为](#limits-of-query-redaction) | 真实值 |
| `SELF_HOSTED_AGENT_PROXY_STRIP_HEADERS` | 仅标头的名称 | 会话的该标头会从代理解密的每个请求中移除。主机仍会获得由已保存凭据设置的标头。 |

这两个脱敏设置不适用于请求路径，也不适用于[代理中继的 GitHub 流量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#github-traffic-the-proxy-relays)，后者会连同其值发送给 Anthropic。脱敏不会更改代理所转发请求中的值。在发往 Anthropic 自有主机之一的请求中，您脱敏内容的真实值仍会到达 Anthropic 或[为该站点提供服务的提供商](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#request-details-in-each-check)。

### 查询脱敏的限制

查询值的脱敏是尽力而为的。例如，它仅适用于您列出的参数名称，因此 URL 中其他位置的机密信息仍会到达 Anthropic 的检查。此类机密信息可能位于路径中、另一个参数的值中，或位于[拼写不同的名称](#names-to-check-before-you-redact-or-strip-a-value)下。请尽可能不要将机密信息放在 URL 中。

### 脱敏或移除值之前需要检查的名称

每个脱敏或移除设置都接受以逗号分隔的名称列表，例如 `Cookie,X-Api-Key` 或 `api_key`。只有移除设置接受以 `*` 结尾的前缀，因此在脱敏设置中请完整列出每个名称。标头和查询参数名称的匹配不区分字母大小写。对于查询参数，请列出您的工具发送的每种拼写，例如 `api_key` 和 `api-key`。

某些名称会导致代理无法启动或使您的工具出现故障，因此请在列出每个名称之前进行检查：

* **脱敏设置拒绝的名称**：如果某个脱敏设置列出了以下名称之一，代理将拒绝启动：
  * **标头**：Anthropic 的检查会读取的或用于构成请求框架的标头，例如 `Content-Type`、`Content-Length`、`User-Agent`、`Origin`，或者方法或路径覆盖标头。代理还会拒绝包含 `*` 的名称，以及 `Authorization`（其值会从每次检查中移除）。
  * **查询参数**：`x-id`、`uploadType`、`alt` 和 `predefinedAcl`，不区分字母大小写。
* **未编码的查询**：启用查询脱敏后，如果查询中在列出的参数旁边包含原始的 `;` 或 `#`，代理会应答 400。请让您的工具将它们作为 `%3B` 和 `%23` 发送。对于任何参数名称中或列出参数值中损坏的百分号转义，代理也会应答 400。
* **您的工具需要的标头**：在 `SELF_HOSTED_AGENT_PROXY_STRIP_HEADERS` 中仅列出会话中没有任何工具需要的标头。移除也适用于对 Anthropic API 的调用，因此如果您列出了 `Authorization`，请[直接注册 runner](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)。

### 脱敏对 bundle 规则的影响

在对某个值进行脱敏之前，请检查您的 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 中的规则，不要对它们所比较的值进行脱敏。Anthropic 的检查看到的是 `redacted-by-agent-proxy`，而不是每个已脱敏的值，这会改变您的规则的行为：

* **比较该值的规则**：通过比较已脱敏值来阻止请求的规则将不再匹配，因此不再阻止这些请求。
* **否定比较**：使用 `!=` 或其他否定测试编写的规则会匹配每个带有该已脱敏标头或参数的请求。
* **存在性检查**：仅测试标头或参数是否存在的规则，其行为与之前相同。

## 后续步骤

* [自托管 Agent Proxy 发送给 Anthropic 的内容](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md)：数据流、请求检查、API 调用和 GitHub 流量
* [Agent Proxy 参考](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md)：设置、退出状态、文件、端口和被拒绝的地址范围
* [更新与故障排除](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md)：新版本、密钥、服务 CA、回滚、健康检查和错误消息
