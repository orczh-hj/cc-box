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

# 自托管 Agent Proxy 参考

> 自托管 Agent Proxy 参考：设置、文件、服务配置、端口和网络。

本页列出[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 的设置、文件、服务配置、端口和网络。要设置该代理，请参阅[设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)。

## 代理设置

下表列出了 Agent Proxy 在启动时从环境变量中读取的设置：

| 变量 | 默认值 | 设置内容 |
| :- | :- | :- |
| `SELF_HOSTED_AGENT_PROXY_KEY_FILE` | `/etc/agent-proxy/agent-proxy-key`，由 `run` 设置 | Agent Proxy 密钥文件的路径 |
| `SELF_HOSTED_AGENT_PROXY_CA_FILE` | 必需 | 拦截证书颁发机构（CA）的 PEM 文件路径 |
| `SELF_HOSTED_AGENT_PROXY_LISTEN_ADDR` | `:8080` | 监听器的 `host:port` 或 `:port` |
| `SELF_HOSTED_AGENT_PROXY_HEALTH_ADDR` | `:8081` | 健康检查监听器的 `host:port` 或 `:port`，须使用与监听器不同的端口 |
| `SELF_HOSTED_AGENT_PROXY_TLS_CERT_FILE` | 无 | 监听器证书的路径 |
| `SELF_HOSTED_AGENT_PROXY_TLS_KEY_FILE` | 无 | 监听器证书私钥的路径 |
| `SELF_HOSTED_AGENT_PROXY_TLS_TERMINATED_IN_FRONT` | `false` | 当位于此代理前面的负载均衡器或其他代理终止 TLS 时设为 `true`。请参阅[自托管 Agent Proxy 前面的 TLS 终止器](#tls-terminators-in-front-of-a-self-hosted-agent-proxy)。 |
| `SELF_HOSTED_AGENT_PROXY_DISABLE_STRONG_TLS` | `false` | 设为 `true` 时，与主机及会话中的程序通信时使用早期代理版本的 TLS 密钥交换。请参阅[新的或更新后的 Agent Proxy 出现 TLS 故障](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#tls-failures-with-a-new-or-updated-agent-proxy)。 |
| `SELF_HOSTED_AGENT_PROXY_SECRETS_FILE` | 无 | [机密文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secrets-file-entries)的路径 |
| `SELF_HOSTED_AGENT_PROXY_ACCEPT_INLINE_SECRETS` | `true` | 设为 `false` 时，拒绝 Anthropic 根据保存在 claude.ai 上您组织设置中的凭据所发送的密钥和令牌。请参阅[拒绝来自组织设置的密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#refuse-secrets-from-your-organization%E2%80%99s-settings)。 |
| `SELF_HOSTED_AGENT_PROXY_BLOCK_DANGEROUS_CLOUD_CALLS` | 无 | `all`，或由 `secrets`、`credentials`、`compute`、`storage` 和 `read-only` 组成的逗号分隔列表：当会话以代理的云身份发起这些类型的调用时，尽力予以拒绝。`storage` 和 `all` 还可以拒绝使用其他凭据进行的 S3 和 Cloud Storage 复制。请参阅[阻止以代理身份发起的危险云调用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)。 |
| `SELF_HOSTED_AGENT_PROXY_STRIP_HEADERS` | 无 | 在转发请求之前要额外移除的请求标头名称，以逗号分隔。以 `*` 结尾的名称表示前缀。请参阅[对标头和查询值进行脱敏或移除](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values)。 |
| `SELF_HOSTED_AGENT_PROXY_REDACT_HEADERS` | 无 | 其值在 Anthropic 检查中显示为 `redacted-by-agent-proxy` 的标头。通过比较已脱敏值来阻止请求的规则将不再匹配。请参阅[对标头和查询值进行脱敏或移除](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values)。 |
| `SELF_HOSTED_AGENT_PROXY_REDACT_QUERY_KEYS` | 无 | 其值在 Anthropic 检查中显示为 `redacted-by-agent-proxy` 的查询参数，[尽力而为](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#limits-of-query-redaction)。通过比较已脱敏值来阻止请求的规则将不再匹配。请参阅[对标头和查询值进行脱敏或移除](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values)。 |
| `SELF_HOSTED_AGENT_PROXY_EXTRA_ALLOWED_ORG_IDS` | 无 | 其他 Anthropic 组织的 ID，以逗号分隔；会话中的程序可以使用这些组织的 API 密钥。请参阅[允许通过 Agent Proxy 使用其他组织的 API 密钥](#allow-api-keys-from-other-organizations-through-the-agent-proxy)。 |
| `SELF_HOSTED_AGENT_PROXY_HOOKS_DIR` | 无 | [hook 文件夹](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#where-a-request-hook-lives)的绝对路径 |
| `SELF_HOSTED_AGENT_PROXY_HOOK_TIMEOUT_SEC` | `30` | [请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks) 单次运行可花费的时长，以整秒计，范围为 1 到 240 |
| `SELF_HOSTED_AGENT_PROXY_HOOK_MAX_PROCESSES` | `64` | 可同时进行的请求 hook 运行数，范围为 1 到 1024 |
| `SELF_HOSTED_AGENT_PROXY_HOOK_MAX_BODY_BYTES` | 64 MiB | 向请求 hook 展示的请求正文的最大字节数。请设置为整数字节数。`0` 表示展示完整的正文。 |
| `SELF_HOSTED_AGENT_PROXY_LOG_LEVEL` | `info` | `info` 或 `debug`。仅在排查问题时使用 `debug`。 |
| `SELF_HOSTED_AGENT_PROXY_LOG_FILE` | 无 | 用于追加日志行的文件的绝对路径，取代标准错误输出 |
| `GOMEMLIMIT` | 无 | 代理运行时的内存限制，例如 `2GiB` |
| `GOOGLE_APPLICATION_CREDENTIALS` | 无 | 代理 Google Cloud 身份所用[凭据文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#google-cloud-identity-for-the-agent-proxy)的路径，取代元数据服务器 |
| `AWS_EC2_METADATA_SERVICE_ENDPOINT` | 无 | 在 AWS 上，移动后的实例元数据服务：主机为 IP 地址的 `http://` 或 `https://` URL。主机名会被拒绝。代理不会向此地址发送会话流量。 |
| `GCE_METADATA_HOST` | `169.254.169.254` | 在 Google Cloud 上，元数据服务器的 IP 地址，可带端口。IPv6 地址需放在方括号中。主机名会被拒绝，且代理不会向此地址发送会话流量。 |

除非监听器位于环回 IP 地址上，否则它需要 TLS。仅使用默认值时代理无法启动，因为 `:8080` 会在所有网络接口上监听。

请仅以下列方式之一设置 TLS：

* **在监听器上启用 TLS**：同时设置 `SELF_HOSTED_AGENT_PROXY_TLS_CERT_FILE` 和 `SELF_HOSTED_AGENT_PROXY_TLS_KEY_FILE` 环境变量。
* **在代理前面启用 TLS**：位于 [TLS 终止器](#tls-terminators-in-front-of-a-self-hosted-agent-proxy)之后时，将 `SELF_HOSTED_AGENT_PROXY_TLS_TERMINATED_IN_FRONT` 环境变量设为 `true`。

设置日志文件、身份标头和连接限制时，请注意以下几点：

* **日志文件**：代理不会轮转 `SELF_HOSTED_AGENT_PROXY_LOG_FILE` 指定的文件，也不会限制其大小，因此请使用 logrotate 等工具配合 `copytruncate` 对其进行轮转。
* **身份标头**：如果代理前面的登录代理或负载均衡器添加了用于标识用户的标头（例如 `X-Forwarded-User`），请将其列入 `SELF_HOSTED_AGENT_PROXY_STRIP_HEADERS`。
* **连接**：代理最多同时处理 1024 个连接。设置 `GOMEMLIMIT` 后，每 4 MiB 限额最多处理一个连接。

### 允许通过 Agent Proxy 使用其他组织的 API 密钥

当会话中的程序使用另一个组织的密钥调用 Claude API 时，调用可能以 403 失败。您的 Claude Console API 密钥也算作另一个组织的密钥，因为会话运行在您的 claude.ai 组织中。claude.ai 中[允许使用其他组织 API 密钥](https://code.claude.com/docs/zh-CN/cloud-environments.md#allow-keys-from-other-organizations)的设置不适用于代理之后的会话。

要允许某个组织，请将其完整 ID（UUID）添加到每个代理副本的 `SELF_HOSTED_AGENT_PROXY_EXTRA_ALLOWED_ORG_IDS` [环境变量](#run-the-agent-proxy-as-a-service)中，然后重启代理。Console 组织的 ID 位于 [platform.claude.com/settings/organization](https://platform.claude.com/settings/organization)。

> [!WARNING]
>
> 请仅列出您控制的组织，因为代理之后的每个会话都可以向所列组织发送数据。

使用所列组织密钥进行的[某些调用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#claude-api-errors-for-programs-in-a-session)仍可能失败。如果程序需要这些调用，请在会话之外运行该程序。

### Agent Proxy 启动失败时的退出状态

当 Agent Proxy 启动失败时，`claude self-hosted-agent-proxy run` 会以下列状态之一退出：

* **2**：设置缺失或无效，或者日志文件或 hook 文件夹无法被代理使用。消息（例如 `invalid setting: SELF_HOSTED_AGENT_PROXY_CA_FILE: required`）会指出变量名，但不会显示其值。
* **78**：重启无法解决的拒绝，例如缺少 Agent Proxy 密钥或 `run` 命令输入有误。当 `run` 需要下载代理时，密钥已过期或输入有误，或者版本已不再受支持，也会以 78 退出。当代理已下载时，被拒绝的密钥表现为 [`/readyz` 返回 503](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting#errors-from-the-agent-proxy)。
* **1**：任何其他故障，例如下载失败或代理无法加载 CA 文件。

## 自托管 Agent Proxy 读取的文件

Agent Proxy 会读取其设置所指定的文件以及其[机密文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secrets-file-entries)中的 `file:` 路径，因此其账户必须能够读取所有这些文件：

* **Agent Proxy 密钥**：将其存储在只有代理账户可以读取的文件中。要更换该密钥，请参阅[更换 Agent Proxy 密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#replace-the-agent-proxy-key)。
* **拦截 CA**：一个 PEM 文件，包含 CA 证书及其未加密的 RSA 私钥，长度至少为 2048 位。该证书必须是 CA（`basicConstraints=critical,CA:TRUE`），允许证书签名，并带有主体密钥标识符。代理使用此 CA 为会话访问的每个主机签发证书，因此会话信任的是此 CA 的证书，而不是其密钥。
* **监听器证书和密钥**：PEM 文件。该证书由服务 CA 签名，允许 `serverAuth`，并在其主体备用名称中以 `DNS:` 或 `IP:` 条目包含 runner 连接的每个地址。服务 CA 的证书是允许证书签名的 CA（`basicConstraints=critical,CA:TRUE`）。当监听器位于环回 IP 地址上或位于 [TLS 终止器](#tls-terminators-in-front-of-a-self-hosted-agent-proxy)之后时，不需要此项。
* **机密文件**：可选。请参阅[密钥引用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secret-references)。

Claude Code 下载代理时会打印许可证和 beta 声明；当代理作为服务运行时，这些内容会输出到日志中。首次下载后，`LICENSE.txt` 和 `THIRD_PARTY_NOTICES.txt` 位于已下载代理旁边的 `claude-agent-proxy/versions/<version>/` 中。该文件夹位于代理账户的 `$XDG_DATA_HOME` 下，默认为 `~/.local/share`。

### Agent Proxy 信任的证书

要信任使用私有 CA 的主机，请将该 CA 的证书添加到代理所在机器的信任存储中，然后[重启代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)。代理使用该机器受信任的证书来验证 Anthropic API 以及您的会话所调用的主机，同时也遵循 `SSL_CERT_FILE` 和 `SSL_CERT_DIR`。精简的容器镜像必须包含 CA 证书。对于 pod，请将私有 CA 添加到镜像的信任存储中。

## 将 Agent Proxy 作为服务运行

要更改 Agent Proxy 设置，请编辑其环境变量，然后重启代理。如果代理停机时间[超过 runner 的租约](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)，runner 可能会退出并中断其会话。

在 VM 或 Kubernetes 中编辑变量：

* **在 VM 上**：运行 `sudo systemctl edit agent-proxy`，在 `[Service]` 行下的 `Environment=` 行中设置变量的完整值，然后重启代理。该行会覆盖服务文件中的同一变量。如果某个 `EnvironmentFile=` 文件设置了该变量，请在该文件中编辑，因为该文件会覆盖所有 `Environment=` 行。
  * **编辑服务文件本身**：在重启之前运行 `sudo systemctl daemon-reload`。
* **在 Kubernetes 中**：编辑 pod spec 的 `env` 字段，发布更改后的 pod spec，并[等待发布完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。

如果[企业出站代理](#plan-the-agent-proxy%E2%80%99s-network)的 URL 包含密码，请将其放在只有 root 可读的 `EnvironmentFile=` 中，或通过 `secretKeyRef` 从 Secret 中读取。

请保留[示例单元](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#write-the-agent-proxy-service)中的重启、停止和内存不足相关行。当您需要请求 hook 或低于 1024 的端口时，使用 `sudo systemctl edit agent-proxy` 添加以下行：

* **请求 hook**：添加 `Environment=SELF_HOSTED_AGENT_PROXY_HOOKS_DIR=/etc/agent-proxy/hooks`；当请求 hook 的超时时间加 15 秒的总和超过 30 秒时，将 `TimeoutStopSec` 提高到该总和。
* **低于 1024 的端口**：添加 `AmbientCapabilities=CAP_NET_BIND_SERVICE`。代理不需要 root 权限。

### 自托管 Agent Proxy 前面的 TLS 终止器

如果您设置了 `SELF_HOSTED_AGENT_PROXY_TLS_TERMINATED_IN_FRONT=true`，runner 和会话的凭据（包括 runner 启动时使用的密钥）会以明文 HTTP 从终止器传输到监听器。请将这一段保持在环回地址上，或位于只有终止器可以访问的私有网络中。

位于终止器之后时，请更改代理的设置和所用的证书：

* **代理设置**：代理没有自己的证书或密钥。请不要在其单元或 pod spec 中设置 `SELF_HOSTED_AGENT_PROXY_TLS_CERT_FILE` 和 `SELF_HOSTED_AGENT_PROXY_TLS_KEY_FILE`，否则代理将拒绝启动。
* **证书**：凡是某个步骤检查或安装 `tls.crt` 或 `serving-ca.crt` 的地方，请改用终止器的证书及为其签名的 CA。该证书仍需包含 runner 所使用的主机名，拦截 CA 保持不变。如果终止器的 CA 是公共 CA，runner 无需在其系统 CA 包中为其额外添加任何内容。

## 端口、健康检查和网络

自托管 Agent Proxy 有两个监听器：

* **监听器**（`SELF_HOSTED_AGENT_PROXY_LISTEN_ADDR`）：runner 和会话像连接 HTTPS 代理一样连接到这里。
* **健康检查监听器**（`SELF_HOSTED_AGENT_PROXY_HEALTH_ADDR`）：纯 HTTP，最好保持在 `127.0.0.1` 上，或仅允许您的监控、探针和负载均衡器健康检查访问。进程运行期间 `GET /healthz` 返回 200；Anthropic 接受心跳后 `GET /readyz` 返回 200。

如果您在负载均衡器后运行多个代理副本，请让负载均衡器移除 `/readyz` 返回 503 的副本。如果只运行一个副本，请将其保留在负载均衡器中，因为它在关闭之前会持续接受连接。

收到 `SIGTERM`、`SIGINT` 或 `SIGHUP` 时，代理会让进行中的请求在最多 15 秒内完成，并在约 25 秒内退出。安装了请求 hook 时，如果 hook 的超时时间加 5 秒更长，则改为最多等待这么长时间。

### 规划 Agent Proxy 的网络

按照[每台机器的网络访问](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#network-access-for-each-machine)设置规则，并注意以下几点：

* **入站**：仅允许您的 [runner](https://code.claude.com/docs/zh-CN/self-hosted-environments#key-concepts) 访问监听器或其前面的 TLS 终止器，并阻止所有其他客户端。
* **出站**：保持开放，由您的 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 决定会话在[默认允许的 Anthropic 主机](#anthropic-hosts-allowed-by-default)之外可以访问哪些主机。
* **会话不需要的地址范围**：代理[会连接私有地址范围](#cloud-services-and-refused-address-ranges)，因此请阻止到集群控制平面、管理和生产网络以及 runner 网络等范围的新连接。如果您的云或平台的元数据地址不是链路本地地址，也请将其阻止，除非代理的云身份需要它。请保持代理的出站路径及其云凭据端点可访问。在您的 bundle 中，还请[检查宽泛的域名](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#hosts-that-sessions-reach-through-the-agent-proxy)。
* **企业出站代理**：为代理所在机器提供到您会话所调用主机和 Anthropic API 的直接路由。代理在发出 OAuth 2.0 令牌请求或转发流量（包括来自 runner 和会话的 Anthropic API 调用）时会直接连接，并忽略 `HTTPS_PROXY` 和 `NO_PROXY`。使用来自[密钥引用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secret-references)的 Google Cloud 服务账号密钥发出的令牌请求也会直接连接。

  代理自身向 Anthropic API 和 AWS 发出的 HTTPS 调用，以及为其[云身份](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#google-cloud-identity-for-the-agent-proxy)和 Secret Manager 向 Google Cloud 发出的 HTTPS 调用，都会遵循 `HTTPS_PROXY` 和 `NO_PROXY`。[代理中继的 GitHub 流量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#github-traffic-the-proxy-relays)也会遵循它们。

## 云服务和被拒绝的地址范围

如果代理使用其云身份、密钥管理器、OAuth 2.0 客户端凭据或 JWT bearer 凭据，还请允许出站访问它为此调用的服务。这些服务包括 AWS STS 和 Secrets Manager、Google Cloud 的令牌主机和 `secretmanager.googleapis.com`，以及每个 OAuth 凭据的令牌 URL。对于来自[密钥引用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secret-references)的 Google Cloud 服务账号密钥，请允许 `oauth2.googleapis.com`。

代理拒绝将会话请求发送到其所在机器上的环回地址、链路本地地址和已知的云元数据地址，以及其他特殊用途范围。这些范围包括 `198.18.0.0/15` 以及嵌入 IPv4 地址的 IPv6 范围：NAT64、6to4 和 Teredo。代理确实会连接私有地址范围，因此会话可以调用您网络内部的主机。

## 默认允许的 Anthropic 主机

默认情况下，自托管 Agent Proxy 之后的会话可以访问某些没有任何 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 允许的 Anthropic 主机，具体取决于您的组织和会话类型。代理会将请求转发到这些主机，而不添加凭据。

默认包括以下主机：

* **`*.frame.claudeusercontent.com`**：[Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) 主机，也会提供您组织以外的人员发布的页面
* **`code.claude.com`**：Claude Code 文档
* **`claude.com/docs`、`claude.com/blog` 和 `claude.com/resources/articles`**：通过 HTTPS 的 `GET` 和 `HEAD` 请求

默认情况下，发往 Artifact 主机和 `code.claude.com` 的请求不限于 `GET` 和 `HEAD`，并且可以携带正文。如果您在 bundle 中使用[域名条目](https://claude.com/docs/claude-tag/admins/add-connections#add-a-domain)限制了所列主机的方法或路径，则该 bundle 适用的会话只能获得您的 bundle 为该主机所允许的内容。

您可以通过以下方式阻止发往默认允许主机的请求：

* **在 bundle 中阻止主机**：将该主机作为被阻止的域名添加到 bundle 中。在该 bundle 适用的会话中，此阻止会覆盖默认设置。如果另一个 bundle 允许同一主机，请查看[哪个条目优先](https://claude.com/docs/claude-tag/admins/attach-to-scope#allowed-and-blocked-domains)。如果您在不带路径模式的情况下阻止 `claude.com`，则会阻止其上的所有路径。

  在 Slack 之外使用个人自己的 claude.ai 账户的会话（例如 claude.ai/code 会话或[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)）会在 bundle 的 [**Everywhere** 开关](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#which-sessions-get-bundle-credentials)打开时受到该阻止。

* **使用请求 hook**：要在有或没有 bundle 的会话中阻止这些主机，请编写[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)，并查看[它如何匹配主机](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#methods-hosts-and-paths-a-hook-matches)。

阻止 Artifact 主机并不会关闭 Artifact 工具。要关闭该工具，请在 runner 上将 [`CLAUDE_CODE_DISABLE_ARTIFACT`](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference#environment-variable-only-settings) 环境变量设为 `1`。

## 为 WebFetch 和 shell 命令阻止主机

要阻止会话访问某个主机，请让 runner 遵循 [runner 出站规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)，并在代理处阻止该主机。可以使用[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)，或者确保没有任何 bundle 或[直接添加的连接器或域名](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#which-sessions-get-bundle-credentials)允许该主机（包括通过通配符允许）。会话无需 bundle 即可访问某些主机，例如[默认允许的 Anthropic 主机](#anthropic-hosts-allowed-by-default)。对于 GitHub，请查看[阻止其主机的限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#limits-of-blocking-github-hosts-at-the-agent-proxy)。

如果您仅在 Claude Code 的[沙箱设置](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-network)中的 `deniedDomains` 里列出某个主机，那么当代理允许该主机时，Claude 的 [WebFetch 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#webfetch-tool-behavior)仍然可以访问它。沙箱列表适用于在沙箱中运行的 shell 命令。代理也会将主机的凭据添加到 WebFetch 请求中。要关闭 WebFetch，请在[到达您会话的托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#where-and-when-a-policy-applies)中将 `WebFetch` 添加到 `permissions.deny`。

## 后续步骤

* [设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)：前提条件、设置步骤，以及将 runner 指向代理
* [自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy)：请求如何流经代理、凭据来自何处，以及其主要限制
* [自托管 Agent Proxy 向 Anthropic 发送的内容](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md)：数据流、请求检查、API 调用和 GitHub 流量
* [将自托管环境部署到生产环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md)：runner 集群的加固、出站和 git
