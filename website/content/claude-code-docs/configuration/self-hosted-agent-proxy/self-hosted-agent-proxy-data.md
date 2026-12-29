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

# 自托管 Agent Proxy 向 Anthropic 发送的内容

> 了解自托管 Agent Proxy 向 Anthropic 发送哪些内容：请求检查、API 调用和中继的 GitHub 流量，以及如何避免发送特定值。

[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 运行在您的网络中，但会话请求中的部分数据会到达 Anthropic，包括：

* **API 调用**：模型调用、claude.ai 连接器调用、令牌兑换，以及记录 Claude 读取和写入内容的会话记录
* **检查**：对请求的描述，代理在转发请求之前发送这些描述。一次检查可以覆盖会话与 Anthropic API 的多个连接。
* **中继的 GitHub 流量**：在使用 [Anthropic 托管 git](#github-traffic-the-proxy-relays) 的会话中

有关 Anthropic 可以保留的记录，请参阅 [Anthropic 从 Agent Proxy 流量中保留的内容](#what-anthropic-keeps-from-agent-proxy-traffic)。

## 通过自托管 Agent Proxy 的数据流

Anthropic 令牌是 Anthropic API 直接接受的 runner 令牌和会话令牌。有关每个部分、令牌和密钥的说明，请参阅[代理设置中各部分的密钥和数据](#secrets-and-data-in-each-part-of-a-proxy-setup)。

下图展示了经过代理的流量，以及每条路径携带的内容：

![runner 及其会话、自托管 Agent Proxy、Anthropic、GitHub 以及其他服务和主机之间的数据流示意图。箭头 A 至 H 在下表中说明。](https://mintcdn.com/claude-code/YB7cfQ3GGHWloF2k/images/self-hosted-agent-proxy-data-flow.svg?fit=max\&auto=format\&n=YB7cfQ3GGHWloF2k\&q=85\&s=8f44c60a6566151482455c55e4f2ce11)

下表列出了图中的每个箭头及其路径和携带的内容：

| 箭头 | 路径 | 携带的内容 |
| :- | :- | :- |
| A | 从 runner 和会话到代理 | 会话的请求（包括 Anthropic API 调用），以及未使用 Anthropic 托管 git 的 runner 进行的 HTTPS 克隆。默认情况下，还包括 runner 的注册和轮询。 |
| B | 从代理到 Anthropic | [检查](#request-details-in-each-check)：方法、主机和路径等详细信息。默认情况下，还包括查询字符串和标头值，包括 cookie 以及 `Authorization` 以外标头中的 API 密钥；`Authorization` 的值会被省略。检查携带会话的凭据。当该凭据[仅能通过代理使用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#how-runners-register-through-the-agent-proxy)时，检查改为携带代理为其保存的 Anthropic 令牌。目前，检查不包含请求或响应正文。 |
| C | 从 Anthropic 到代理 | Anthropic 对每次检查的应答，其中可能携带来自您组织设置中保存的凭据的[密钥和令牌](#credentials-with-a-self-hosted-agent-proxy) |
| D | 从代理到 Anthropic | [API 调用](#api-calls-through-the-agent-proxy)，包括模型调用、[claude.ai 连接器调用](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#connector-traffic-leaves-your-network)和会话记录。代理会解密这些调用，并在部分 API 路由（包括模型调用）上将会话的令牌兑换为其 Anthropic 令牌。对于令牌在不经过代理时也能使用的会话，例如在[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)的 runner 上，代理可以直接透传连接而不解密。 |
| E | 从代理到 Anthropic | [令牌兑换](#api-calls-through-the-agent-proxy)，可能携带请求未脱敏的路径（不含查询字符串）。当 runner 注册时，它携带 [runner 启动时使用的密钥](#secrets-and-data-in-each-part-of-a-proxy-setup)。 |
| F | 从代理到 Anthropic | [代理自身的调用](#calls-the-agent-proxy-makes-for-itself)：使用其密钥获取令牌、心跳、获取 GitHub 中继的证书颁发机构（CA）证书，以及 Claude Code 对代理的下载 |
| G | 从代理到 Anthropic，再到 GitHub | [中继的 GitHub 流量](#github-traffic-the-proxy-relays)，完整发送，包括其标头、cookie、查询字符串和正文，但不含代理移除的标头。Anthropic 还会收到 GitHub 的响应。 |
| H | 从代理到您网络内外的服务和主机 | 被允许的请求，从您的网络转发。目前，除中继的 GitHub 流量外，正文直接在代理和主机之间传递。当主机属于 Anthropic 时，请求（包括正文）会到达 Anthropic 或[提供该站点服务的提供商](#request-details-in-each-check)。 |

代理不会将以下凭据发送给 Anthropic，除非某个服务在对会话的响应中回显了其中之一，或某个[使用其云身份的调用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#hosts-to-keep-out-of-a-cloud-identity-entry)返回了其中之一：

* 代理自身云身份的凭据
* 当条目的 `allowed_hosts` 不包含任何 Anthropic 主机时，来自[机密文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secrets-file-entries)的密钥，或代理创建的 Google Cloud ID 令牌

会话读取的内容可能会到达 Anthropic，例如在其[会话记录](#api-calls-through-the-agent-proxy)中。有关不经过代理的流量，请参阅[绕过 Agent Proxy 的 runner 流量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#runner-traffic-that-skips-the-agent-proxy)和[会话绕过 Agent Proxy 的路径](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#paths-a-session-keeps-around-the-agent-proxy)。

### 代理设置中各部分的密钥和数据

编排器、runner、会话、Agent Proxy 和 Anthropic 各自持有不同的密钥和数据：

* **[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)**：可选，但推荐使用。它持有您的[环境密钥](https://code.claude.com/docs/zh-CN/self-hosted-environments#key-concepts)，即用于注册 runner 的凭据。对于每个在排队时没有可用 runner 的会话，它会启动一个 runner。当每个 runner 在与编排器不同的主机上启动时，该密钥不会出现在 runner 上。
* **Runner**：一个 pod、虚拟机或容器，它向 Anthropic 注册、接受会话并检出其仓库。它持有启动时使用的密钥。该密钥是环境密钥，对于按需 runner，则是其 [`spawn-runner` hook](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration#the-spawn-runner-hook) 收到的一次性密钥。
  * **令牌**：默认情况下，runner 及其会话持有[仅能通过其环境的 Agent Proxy 使用的令牌](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#how-runners-register-through-the-agent-proxy)。[部分令牌在不经过代理时也能使用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#paths-a-session-keeps-around-the-agent-proxy)。
* **会话**：执行工作的 Claude Code 进程。它以 runner 的用户身份运行，代理会将您服务的凭据添加到其请求中。
* **Agent Proxy**：持有 Agent Proxy 密钥（用于向 Anthropic 标识代理），以及您保存在其机器上的任何密钥。它还持有其拦截 CA 的密钥，使其能够解密会话的请求。会话只会获得该 CA 的证书。代理将 runner 和会话的 Anthropic 令牌保存在内存中，并能看到 runner 启动时使用的密钥。
* **Anthropic**：持有会话的队列和会话记录，应答代理的检查，并存储您在组织设置中保存的凭据。

## 每次检查中的请求详细信息

当会话通过 HTTP 或 HTTPS 发送请求时，代理会在转发任何内容之前，向 Anthropic 发送一个描述该请求的检查。代理会解密任何端口上的 HTTPS 连接。与 Anthropic API 的连接[可能以不同方式处理](#api-calls-through-the-agent-proxy)。

对单个请求的检查包括以下部分：

* **请求详细信息**：请求的方法、协议、主机、端口、路径和内容长度等详细信息。检查还携带一个随机请求 ID 以及代理支持的功能。
* **查询字符串和标头值**：默认情况下，检查携带完整的查询字符串，以及代理未移除的每个标头及其值，包括 cookie 以及 `Authorization` 以外标头中的 API 密钥。
* **被移除标头的名称**：对于会话的 `Authorization` 标头和您[剥离](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values)的标头，Anthropic 只会收到名称。
* **会话的凭据**：会话将 Anthropic 颁发给它的凭据作为 `Proxy-Authorization` 发送给代理。代理会移除该标头，并在每次检查的单独字段中将该凭据发送给 Anthropic。当该凭据仅能通过代理使用时，该字段携带代理为其保存的 Anthropic 令牌。

目前，检查不包含请求或响应正文。目前，除代理[中继给 Anthropic 的 GitHub 流量](#github-traffic-the-proxy-relays)外，正文直接在代理和主机之间传递。当主机属于 Anthropic 时，例如[默认允许](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#anthropic-hosts-allowed-by-default)的主机，请求（包括正文）会到达 Anthropic 或提供该站点服务的提供商。例如，`code.claude.com/docs` 和 `claude.com/docs` 由第三方提供商提供服务。

### 会话的 Authorization 标头的去向

代理只会将会话自身的 `Authorization` 标头转发到该请求自身的主机。

会话中的程序可以将其能读取的登录凭据（例如 `.netrc` 条目或命令行工具的令牌）发送到被允许的 HTTPS 主机。当没有为该主机添加已保存的凭据时，代理会转发该登录凭据。

在以下情况下，代理会移除该标头：

* 在发往 `anthropic.com`、`claude.ai`、`claude.com` 及其子域（`api.anthropic.com` 除外）的请求上，在发往 github.com 及其子域的请求上，以及在发往 GitHub 用于用户内容及其容器注册表的主机的请求上
* 在纯 HTTP 请求上
* 默认情况下，在代理添加了已保存凭据的请求上
* 如果您[剥离](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values) `Authorization`，则在代理解密的每个请求上。设置 `Authorization` 的已保存凭据仍会被添加。如果您剥离 `Authorization`，runner 需要[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)。

## 通过 Agent Proxy 的 API 调用

无论是否使用 Agent Proxy，Claude 在会话中读取和写入的内容都会到达 Anthropic，例如在会话记录中。与 Anthropic API 的连接会跳过[会话请求经过 Agent Proxy 的路径](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#path-of-a-session%E2%80%99s-request-through-the-agent-proxy)中的部分步骤：

* **API 连接的解密**：代理会解密连接，并且可以在没有单独检查的情况下转发请求。在部分 API 路由（包括模型调用）上，它会将 runner 或会话发送的令牌兑换为 Anthropic 令牌。解密的流量包括模型调用、[claude.ai 连接器调用](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#connector-traffic-leaves-your-network)和会话记录。
* **不经过代理也能使用的令牌**：对于令牌在不经过代理时也能使用的会话，例如在[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)的 runner 上，代理会检查每个 API 连接。之后它可以直接透传该连接而不解密。
* **对 API 连接的检查**：一次检查可以覆盖会话的多个连接，且该检查不包含标头。为了兑换令牌，代理还可能发送请求未脱敏的路径（不含查询字符串）。当 runner 注册时，这些调用会将其启动时使用的密钥携带至 Anthropic 进行校验。

### Agent Proxy 为自身发起的调用

代理会为自身调用 Anthropic API 以完成以下任务：

* 使用其密钥获取短期令牌
* 将 runner 和会话的凭据兑换为 Anthropic 令牌
* 大约每 30 秒发送一次心跳，包含随机 ID 及其版本等详细信息
* 获取 GitHub 中继的 CA 证书

运行中的代理不发送任何遥测数据，也不会为自身调用任何其他 Anthropic 地址。

另外，在虚拟机和 Kubernetes 中，代理自身的 Claude Code 会从 Anthropic API 下载代理的二进制文件。在虚拟机上，该 Claude Code 从 `claude.ai` 和 `downloads.claude.ai` 安装和更新。代理的 [`doctor` 命令](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting#health-checks-for-the-agent-proxy)还会检查它能否访问 `downloads.claude.ai`。

## 代理中继的 GitHub 流量

[Anthropic 托管 git](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#use-the-anthropic-git-proxy) 是 claude.ai 为会话设置的 git 访问，适用于以 `--use-anthropic-git-proxy` 或 `CLAUDE_RUNNER_USE_GIT_PROXY=1` 启动的 runner。在使用 Anthropic 托管 git 的会话中，代理会将会话的 GitHub 流量中继给 Anthropic，Anthropic 使用会话的 Anthropic 托管 git 访问权限发出每个请求。这适用于 `git`、`gh` 以及会话中信任代理拦截 CA 的任何其他程序。

中继覆盖以下主机，Anthropic 会收到每个请求的以下部分：

* **被中继的主机**：代理会解密会话发往 github.com（提供 git 服务）以及 GitHub 的 API、上传和归档主机的请求。这些请求可能包括发往您组织已在 Claude 中注册的 GitHub Enterprise 主机的请求，即使在仓库[全部位于 github.com](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#use-the-anthropic-git-proxy) 的会话中也是如此。代理会将每个此类请求完整发送给 Anthropic，Anthropic 以会话的 GitHub 身份发出请求。
* **Anthropic 收到的内容**：Anthropic 会收到每个被中继的请求，包括其 cookie、查询字符串中的令牌及其正文，还会收到 GitHub 的响应。
* **代理移除的内容**：代理会移除 `Authorization`、`Proxy-Authorization` 以及您[剥离](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values)的标头，因此工具在 `Authorization` 中发送给 GitHub 的令牌不会被使用。工具放在被中继请求的查询字符串或正文中的令牌会到达 Anthropic。

## 限制 Anthropic 从 Agent Proxy 收到的内容

要限制 Anthropic 收到的内容，可以对值进行脱敏或剥离、使用请求 hook，或将密钥保留在代理一侧：

* **标头和查询值**：要使某个标头值不出现在检查中，请[对其进行脱敏或剥离](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values)。您也可以对查询值进行脱敏，但只能[尽力而为](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#limits-of-query-redaction)。脱敏不适用于请求路径，也不适用于[代理中继的 GitHub 流量](#github-traffic-the-proxy-relays)。
  * **转发的请求**：脱敏不会更改代理所转发请求中的值。在发往 Anthropic 自有主机的请求中，您脱敏内容的真实值仍会到达 Anthropic 或[提供该站点服务的提供商](#request-details-in-each-check)。
  * **[Claude Tag 包](https://claude.com/docs/claude-tag/concepts/glossary#bundle)规则**：通过比较已脱敏值来阻止请求的规则会[不再匹配](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#effect-of-redaction-on-bundle-rules)。
* **整个请求**：要阻止代理将某个请求发送给 Anthropic，请使用[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)，它对 `api.anthropic.com` 以外的主机运行。被 hook 阻止或由 hook 自行应答的请求不会发送给 Anthropic，但 hook 返回的内容可能出现在会话记录中。Claude 在会话中写入的内容（例如发出该请求的命令）仍会到达 Anthropic。
* **密钥**：要将密钥保留在代理一侧，请[使用密钥引用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#use-a-secret-reference)。您也可以[拒绝来自组织设置的密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#refuse-secrets-from-your-organization%E2%80%99s-settings)。启用该设置后，Anthropic 仍会存储您在组织设置中保存的内容。

## 自托管 Agent Proxy 的凭据

代理可以添加来自其机密文件、其自身云身份或您组织设置中保存的凭据。来自机密文件的密钥，或代理创建的 Google Cloud ID 令牌，不会发送给 Anthropic，以下情况除外：

* 条目的 `allowed_hosts` 包含 Anthropic 主机。
* 某个服务在对会话的响应中回显了它。
* 某个[使用代理云身份的调用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#hosts-to-keep-out-of-a-cloud-identity-entry)将其返回给会话。

会话读取的内容可能会到达 Anthropic，例如在其[会话记录](#api-calls-through-the-agent-proxy)中。

请检查每个来源在何处保存其密钥，以及代理从中获得什么：

* **代理的机密文件**：代理机器上的一个 YAML 文件。每个条目指定该密钥可以发送到的主机。它还指定代理从何处读取密钥，例如文件、环境变量、AWS Secrets Manager 或 Google Cloud Secret Manager。代理自行读取密钥。请参阅[设置步骤](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#use-a-secret-reference)和[值来源](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#value-sources-for-a-secrets-file-entry)。
* **代理自身的云身份**：在 AWS 或 Google Cloud 上，代理可以以其运行所在机器或 pod 的身份签名请求或获取令牌。有关该身份的凭据何时可能到达 Anthropic，请参阅[通过自托管 Agent Proxy 的数据流](#data-flow-through-the-self-hosted-agent-proxy)。
  * **权限**：当代理使用其 [AWS 身份](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#the-proxy%E2%80%99s-own-aws-identity)签名请求，或添加来自其 Google Cloud 身份的令牌时，该请求将获得该身份的权限。请仅为该身份授予会话所需的访问权限。
* **您组织的设置**：您在 [**Organization settings > Claude Tag**](https://claude.ai/admin-settings/claude-tag) 中保存到包里的凭据。Anthropic 会存储这些凭据。静态密钥（例如 bearer 令牌、密码或 AWS 私有访问密钥）会在请求需要时发送给代理。
  * **来自 Anthropic 的令牌**：对于保存在组织设置中的私钥或 Google Cloud 服务账号密钥，代理只会获得由其生成的令牌，其有效期由提供商设定。密钥本身保留在 Anthropic。
  * **OAuth 登录**：对于您组织以 OAuth 方式登录并作为包凭据的服务，代理会获得该服务的访问令牌。

## Anthropic 从 Agent Proxy 流量中保留的内容

对于 [Claude Tag](https://claude.com/docs/claude-tag/overview) 中的会话，以及它们启动的会话和 [Claude Tag Routine](https://claude.com/docs/claude-tag/users/proactivity#manage-standing-work)，Anthropic 可以为经过代理的请求保留[网络事件](https://claude.com/docs/claude-tag/concepts/data-lifecycle#network-events-from-a-self-hosted-agent-proxy)，但只能[尽力而为](https://claude.com/docs/claude-tag/admins/audit#what-the-network-events-export-can-miss)。对于[代理中继给 Anthropic 的 GitHub 流量](#github-traffic-the-proxy-relays)，事件最多包含请求正文和响应正文各自的前 4 KB。另请参阅使用已保存凭据的请求的[使用记录](https://claude.com/docs/claude-tag/concepts/data-lifecycle#usage-records-for-a-self-hosted-agent-proxy)。

有关所有会话中的日志、密钥和其他记录，请参阅 [Anthropic 为自托管 Agent Proxy 保留的其他记录](https://claude.com/docs/claude-tag/concepts/data-lifecycle#other-records-anthropic-keeps-for-a-self-hosted-agent-proxy)。

### 数据导出中的 Agent Proxy 密钥和网络事件

您组织的数据导出可能不包含 Agent Proxy 密钥详细信息和[网络事件](#what-anthropic-keeps-from-agent-proxy-traffic)，包括您的组织此前使用过代理、现在使用[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)（CMEK）的情况。

## 相关资源

* [自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy)：请求如何流经代理、凭据来自何处，以及其主要限制
* [设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)：前提条件、设置步骤，以及将 runner 指向代理
* [Agent Proxy 参考](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md)：设置、退出状态、文件、端口和被拒绝的地址范围
* [来自自托管 Agent Proxy 的网络事件](https://claude.com/docs/claude-tag/concepts/data-lifecycle#network-events-from-a-self-hosted-agent-proxy)：Anthropic 可以从经过代理的请求中保留的内容
