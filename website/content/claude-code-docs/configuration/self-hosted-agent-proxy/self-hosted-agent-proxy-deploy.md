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

# 将自托管 Agent Proxy 部署到生产环境

> 了解 runner 如何通过自托管 Agent Proxy 注册，针对仍然开放的路径和 GitHub 限制做好规划，并在 Kubernetes pod 中运行代理。

了解 runner 如何通过[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 注册、哪些路径会绕过它保持开放，以及 git 和 GitHub 的哪些功能可用。如需在 Kubernetes 中运行代理，请参阅[在 Kubernetes pod 中运行 Agent Proxy](#run-the-agent-proxy-in-a-kubernetes-pod)。

## runner 如何通过 Agent Proxy 注册

默认情况下，获得了[代理地址](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#runner-requirements-behind-the-agent-proxy)的 runner 会通过代理注册。在代理之后，runner 及其会话持有的令牌只能通过其环境对应的 Agent Proxy 使用。代理将它们的 Anthropic 令牌（即 Anthropic API 直接接受的 runner 令牌和会话令牌）保存在内存中，并将其添加到发往部分 API 路由的请求上，其中包括模型调用。[有些令牌在不经过代理时也能使用](#paths-a-session-keeps-around-the-agent-proxy)。

### 通过 Agent Proxy 注册的 runner 在代理中断时的情况

当 Agent Proxy 停止运行时，通过它注册的 runner 无法启动，其 API 调用也会失败。如果代理停止运行的时间超过该 runner 的[租约](https://code.claude.com/docs/zh-CN/self-hosted-environments#session-lifecycle)，该 runner [可能会被移除并随后退出](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#when-the-runner-exits)，从而中断在其上运行的会话。在另一个 runner 上恢复的会话会[丢失其未推送的工作](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#resumed-sessions-lose-unpushed-work)。

### 直接向 Anthropic 注册 runner

当您直接注册 runner 时，其注册过程以及它自身对 Anthropic 的调用都会绕过 Agent Proxy。它的会话仍然经过代理，但使用的令牌在不经过代理时也能使用。

请尽可能让 runner 通过代理注册。直接注册的 runner 需要直接访问 Anthropic API，而只要该访问处于开放状态，会话就可以[不经过代理访问 Anthropic API](#paths-a-session-keeps-around-the-agent-proxy)。如果您屏蔽了 GitHub 主机，还请查看[这些屏蔽的局限性](#limits-of-blocking-github-hosts-at-the-agent-proxy)。

仅在必要时才直接注册 runner，例如以下情况：

* 您[去除了 `Authorization` 标头](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks#redact-or-strip-header-and-query-values)
* runner 本身无法访问代理，或者只有某个[包装脚本](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#wrapper-scripts)信任代理的[证书颁发机构（CA）](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#trust-the-cas-of-a-self-hosted-agent-proxy)
* 某个包装脚本、[生命周期 hook](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#lifecycle-hooks) 或服务会[验证、解码或交换会话令牌](https://code.claude.com/docs/zh-CN/self-hosted-environments-identity.md)、检查令牌的格式，或将其直接发送到 Anthropic API
* 会话会自行启动 runner

要直接注册 runner，请先重新开放它们[对 Anthropic API 的直接访问](#runner-traffic-that-skips-the-agent-proxy)。然后使用 `--no-agent-proxy-session-tokens` 标志启动它们，或将 `SELF_HOSTED_RUNNER_NO_AGENT_PROXY_SESSION_TOKENS` 环境变量设置为 `1`。如果使用[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)，请在编排器上设置该标志，并让您的 `spawn-runner` hook 在其启动的每个 runner 上设置该变量。

> [!NOTE]
>
> 如果 runner 本身无法访问代理，或不信任其[监听器证书](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#make-the-agent-proxy-cas-and-listener-certificate)，请先重新开放直接 API 访问。然后在 runner 上设置 [`SELF_HOSTED_RUNNER_SKIP_AGENT_PROXY_CHECK=1`](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference#environment-variable-only-settings) 来代替该标志或变量，runner 就会直接注册。此时 runner 及其会话持有的令牌在不经过代理时也能使用。如果不设置 `SELF_HOSTED_RUNNER_SKIP_AGENT_PROXY_CHECK`，每个会话都会在 runner 的[代理检查](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#runners-that-fail-to-reach-an-agent-proxy)中失败。

要将 runner 切换回通过代理注册，请移除您设置的标志或变量，并替换该 runner。在退出之前，该 runner 会一直持有在不经过代理时也能使用的令牌。关于何时再次关闭直接 API 访问，请参阅[应用 runner 出口规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)。

### 绕过 Agent Proxy 的 runner 流量

在应用 [runner 出口规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)时，请针对以下来源中绕过 Agent Proxy 的流量做好规划：

* **编排器及其 `spawn-runner` hook**：在没有会话的机器上运行它们，或在 Kubernetes 中没有 runner 的命名空间中运行它们，并使其不在出口规则选择的范围内。为它们提供对 Anthropic API 的直接访问。
* **[直接注册](#register-a-runner-directly-with-anthropic)的 runner**：还需在 443 端口上允许 Anthropic API 的[入站地址](https://platform.claude.com/docs/en/api/ip-addresses#inbound-ip-addresses)，并为 `api.anthropic.com` 添加 hosts 条目。在 Kubernetes 中，应用 [`claude-runner-direct-api` 策略](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup#apply-the-runner-egress-rule)，并为这些 runner 添加其 `direct-api` 标签。
* **生命周期 hook 自身的网络调用、SSH 克隆，以及 [runner 使用您自己的 git 凭据进行的推送](#git-and-github-limits-behind-a-self-hosted-agent-proxy)**：这些操作以 runner 的用户身份运行，因此出口规则会阻止它们。您为它们开放的主机同样也对会话开放。
  * **在 Anthropic API 上从 [Anthropic 托管 git](#git-and-github-limits-behind-a-self-hosted-agent-proxy) 进行的 git 拉取**：除非 runner 直接注册，否则这些拉取可以经过代理。

### 通过 Agent Proxy 注册的 runner 上的错误

下表列出了位于 Agent Proxy 之后的 runner 上每种消息或故障的原因或修复方法：

| 您看到的内容 | 原因或修复方法 |
| :- | :- |
| `decode-token error: this is a proxy session token` | 这是预期行为，因为会话的令牌只能通过代理使用。如果包装脚本或生命周期 hook 需要其中的声明，请[直接注册 runner](#register-a-runner-directly-with-anthropic)，然后启动一个新会话。 |
| runner 在启动时退出，错误中包含 `(HTTP 407)` 并提到了 Agent Proxy | 更新代理的每个副本。检查 [runner 启动时使用的机密](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#secrets-and-data-in-each-part-of-a-proxy-setup)是否为最新，以及 [Agent Proxy 密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#issue-and-place-the-agent-proxy-key)是否属于同一环境。如果仍然失败，请联系您的 Anthropic 客户团队。在按照错误提示选择不通过代理注册之前，请参阅[直接向 Anthropic 注册 runner](#register-a-runner-directly-with-anthropic)。 |
| runner 在启动时退出，并且代理 `refused the connection (HTTP 403)` | 检查代理前面的某个设备是否拒绝了该 runner。如果不是，请联系您的 Anthropic 客户团队，因为您组织的合规设置可能不允许使用该代理。 |
| runner 在启动时退出，并且代理 `refused the connection (HTTP 503)` | 查看[通过 Agent Proxy 的请求上的错误](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#errors-on-requests-through-the-agent-proxy)中针对 `proxy unavailable` 列出的原因。 |
| 受[出口规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)约束的 runner 退出并显示 `RegisterRunner failed: getaddrinfo EAI_AGAIN api.anthropic.com` | 该 runner 正在直接注册。检查它是否获得了代理的地址。然后检查是否存在[较旧的 `claude`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup#runner-requirements-behind-the-agent-proxy)，包括由包装脚本启动的。[先更新代理的每个副本，再更新 runner 的 Claude Code](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#update-the-agent-proxy-or-replace-its-key)。最后，检查是否存在[使其直接注册的设置](#register-a-runner-directly-with-anthropic)。保持 DNS 关闭，并且不要设置 `HTTPS_PROXY`。 |
| 403 `proxy refused: with no live session, this credential carries only its own calls` | 检查会话是否已结束。如果被拒绝的请求是由 runner 发送的，并且您去除了 `Authorization` 标头，请直接注册该 runner。 |
| 会话启动的程序收到来自 Anthropic API 的 401 | 原因之一是程序读取的令牌早于会话令牌的刷新。请让会话重新启动该程序。 |

## 会话绕过 Agent Proxy 保留的路径

请针对以下每条路径做好规划，Agent Proxy 不会关闭这些路径：

* **Anthropic API**：只要[出口规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)允许，会话就可以直接访问它，例如在[直接注册](#register-a-runner-directly-with-anthropic)的 runner 上。只要该访问处于开放状态，就不要依赖代理来限制会话向何处发送数据。
* **runner 的机密、环境和文件**：会话以 runner 的用户身份运行，因此可以读取 runner 启动时使用的机密。它可能还能读取 runner 的环境，以及该用户可以读取的任何文件。runner 上的某些令牌在不经过代理时也能使用，包括该机密以及会话的部分令牌。
  * **应对措施**：保持出口规则生效，并[限制 runner 的权限、机密和主机访问](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#limit-runner-privileges-secrets-and-host-access)。
* **DNS、云元数据服务器以及 pod 自身所在的节点**：为运行会话的账户或 pod 屏蔽 DNS 和元数据。在 Kubernetes 中，某些网络插件仍然允许 pod 访问其自身所在的节点，因此请[测试这些路径](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#check-the-egress-rule-from-a-throwaway-runner)。

生命周期 hook 可能会运行会话在 git 配置中指定的凭据助手或过滤器驱动程序，如[生命周期 hook 中的 Git 配置](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#git-configuration-inside-lifecycle-hooks)所述。请将您的 hook 提供给 git 的任何凭据都视为会话可以获取的凭据。

### 在 Agent Proxy 上屏蔽 GitHub 主机的局限性

如果您使用 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 规则或[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks) 屏蔽 GitHub 主机，会话仍可通过 Anthropic 保留部分 GitHub 访问。在使用 [Anthropic 托管 git](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#github-traffic-the-proxy-relays) 或[直接注册](#register-a-runner-directly-with-anthropic)的 runner 上，更多此类访问可能保持开放，例如对名称以 `mcp__github__` 开头的内置 GitHub 工具的调用。

要限制会话通过 Anthropic 进行的 GitHub 访问，请让环境中的每个 runner 都[通过代理注册](#how-runners-register-through-the-agent-proxy)，且不使用 Anthropic 托管 git。在这些 runner 上，Claude 对内置 GitHub 工具的调用都会失败，除非该调用是开始或停止[监视 Pull Request](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#auto-fix-pull-requests)。

## 自托管 Agent Proxy 之后的 Git 和 GitHub 限制

通过 Agent Proxy 时，基于 SSH 的 git 和 GitHub 的 GraphQL API 不可用，其他 git 和 GitHub 访问则需要进行设置：

* **Anthropic 托管 git**：claude.ai 为会话设置的 git 访问适用于 github.com，前提是 runner 满足[使用 Anthropic git 代理](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#use-the-anthropic-git-proxy)中的要求。如果您屏蔽了 GitHub 主机，请先查看[这些屏蔽的局限性](#limits-of-blocking-github-hosts-at-the-agent-proxy)。
* **来自 runner 的推送**：由 `--push-outcome-on-release` 标志或生命周期 hook 向您的 git 主机发起的推送会绕过代理，因此[出口规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)会阻止它。请改为让会话推送其工作。

### Agent Proxy 之后的 GitHub 令牌和已保存凭据

Agent Proxy 按以下方式处理会话中的 `GH_TOKEN` 环境变量和已保存的 GitHub 凭据：

* **会话中的 `GH_TOKEN`**：对于发往 github.com 及其子域的请求，代理会移除会话的 `Authorization` 标头，因此会话中的 `GH_TOKEN` 无法让 `gh` 获得访问权限。
* **已保存的 GitHub 凭据**：在 github.com 的 REST API 上，代理会拒绝已知的、使用已保存凭据来获取令牌或机密、删除仓库或组织，或授予持久访问权限的请求。授予持久访问权限的请求包括添加密钥或人员，以及转移仓库。在其他主机上，请依靠您的规则和令牌自身的权限来限制该凭据。
* **GitHub 令牌的权限**：代理会在发往 github.com 的其他请求中附带已保存的凭据，包括对设置、分支保护和 webhook 的更改。请为令牌授予所需的最少权限，并使用[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks) 实施任何其他策略。

### 允许会话通过 Agent Proxy 创建 Pull Request

要让 Claude 创建 Pull Request，请为会话提供对 GitHub REST API 的访问。`gh pr` 命令会失败，因为它们调用的是 GitHub 的 GraphQL API，而代理不承载该 API。对于使用 Anthropic 托管 git 的 runner，请参阅 [Claude 何时获得内置的 `gh api` 命令](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy#github-api-access-without-the-github-cli)。

在不使用 Anthropic 托管 git 的 runner 上，使用一个[没有管理员权限的 GitHub 令牌](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#where-the-agent-proxy-gets-credentials)，向[适用于其会话的 bundle](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#hosts-that-sessions-reach-through-the-agent-proxy) 添加两个凭据：

* **REST API 调用**：为 `api.github.com` 添加一个 **Bearer** 凭据。之后 Claude 即可使用 `curl` 调用该 API。
* **分支推送**：为 `github.com` 添加一个 **Basic** 凭据，用户名为 `x-access-token`，密码为该令牌。

如果您[限制了凭据的方法](https://claude.com/docs/claude-tag/admins/add-connections#restrict-by-path-or-method)，请保持允许 `GET` 和 `POST`。

要让 Claude 使用带有 **Bearer** 凭据的 `gh api`，请在 runner 镜像中安装 GitHub CLI。在 runner 的环境中将 `GH_TOKEN` 环境变量设置为占位符（例如 `unused`），因为 `gh` 需要令牌才能启动。

## 在 Kubernetes pod 中运行 Agent Proxy

您可以在 Kubernetes pod 中运行[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy)。该代理目前处于公测阶段。在设置之前，请查看[其局限性](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#limits-of-the-self-hosted-agent-proxy)。如需了解在 Linux VM 上的步骤，请参阅[设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)。

仅当在任何密钥放入 Secret 之前以下两个条件都成立时，才使用 pod：

* **没有其他主体读取其机密**：在此集群或任何其他集群中，没有其他工作负载或账户（或它们之一可以获取的身份）能够读取 Agent Proxy 密钥或代理的 Secret。它们都无法获取代理或其节点的云身份、无法在其节点上运行，也无法访问其磁盘。
* **没有其他主体更改它**：其镜像按摘要固定。除集群自身的控制器和管理员外，没有其他工作负载或账户（或它们之一可以获取的身份）能够更改其工作负载、配置、Secret 或服务账户。它们都无法在其命名空间中启动 pod 或通过 exec 进入 pod。

如果您无法确认这两点，请使用 VM，并且不要将 Agent Proxy 密钥放在该集群中。

如果您使用 pod，并且您的 runner 与其共享集群，还需让准入策略拒绝 runner 命名空间中以代理节点为目标的 pod。有关此步骤和相关命名空间设置，请在[限制 runner 的权限、机密和主机访问](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#limit-runner-privileges-secrets-and-host-access)下展开 **如何传递运行器启动时使用的密钥**。

## Agent Proxy pod 的要求

在 Agent Proxy 的 pod 中，使用代理面向 VM 的[示例 systemd 服务文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#write-the-agent-proxy-service)中的命令和设置。以代理的非 root 用户身份运行它们，并提供[代理读取的文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#files-a-self-hosted-agent-proxy-reads)。

按照 [VM 步骤](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#make-the-agent-proxy-cas-and-listener-certificate)所述，在您信任的机器上制作代理的证书颁发机构（CA）和监听器证书。以您自己的身份运行 CA 脚本，将其 `DEST` 变量设置为您主目录中的一个新文件夹，并将 `OWNER` 设置为您的账户。私钥放入对应的 Secret 后，删除本地私钥。

代理的镜像必须满足以下要求：

* **Claude Code v2.1.352 或更高版本，而不是代理的二进制文件**：`run` 命令会在启动时将二进制文件下载到 `$XDG_DATA_HOME`。如果该路径上有其他用户可写的文件夹（例如 `emptyDir` 的顶层文件夹），它会拒绝使用。
* **镜像中的用户**：需要为代理的用户 ID 提供账户条目，否则 [`doctor`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting#health-checks-for-the-agent-proxy) 的登录检查会失败。
* **关闭自动更新**：在镜像中该用户的[设置文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#create-the-agent-proxy-account-and-install-its-claude-code)中关闭，或在容器环境中使用 `DISABLE_AUTOUPDATER` 变量关闭。

### Agent Proxy pod 的副本和 Secret

您可以运行一个或多个 Agent Proxy 副本，多个副本可以共享同一个 Agent Proxy 密钥。Claude Code 会话可以访问您的 Kubernetes Service 或负载均衡器后面的任一副本。请为各副本提供相同的[拦截 CA 和监听器证书](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#files-a-self-hosted-agent-proxy-reads)、[代理设置](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#proxy-settings)、[机密文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secrets-file-entries)和[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)。

使用 [`/readyz`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference#ports-health-checks-and-network) 作为就绪探针时，如果只有一个副本，请将 Service 的 `publishNotReadyAddresses` 字段设置为 `true`；如果有多个副本，则省略该字段。

代理的 pod 必须满足以下 Secret 要求：

* **独立的 Secret**：Agent Proxy 密钥、拦截 CA 和 TLS 文件各使用一个 Secret，这样您可以替换其中一个而无需读取其他 Secret。
* **密钥的挂载**：将密钥的 Secret 挂载到 `/etc/agent-proxy/agent-proxy-key` 以外的路径，因为 `doctor` 会拒绝该位置上 Secret 卷的链接文件。将 `SELF_HOSTED_AGENT_PROXY_KEY_FILE` 环境变量设置为该密钥文件。
* **谁可以读取 Secret**：代理的用户，通过每个 Secret 的文件模式或 pod 的组来读取，且 pod 中没有其他工作负载或容器共享该组。

> [!WARNING]
>
> 使用 pod 云身份的会话会获得该身份的权限。在允许这样做之前，请应用[云身份限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#cloud-identity-for-the-self-hosted-agent-proxy)，并开启[针对危险云调用的尽力而为屏蔽](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)。[保护 Agent Proxy VM 及其磁盘](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#protect-the-agent-proxy-vm-and-its-disk)中的限制同样适用于托管代理、runner 或编排器的每个集群和云账户。

**部署代理 pod 的示例步骤，包含镜像和清单**

此示例在代理专用的命名空间 `agent-proxy` 中运行代理，供同一集群中的 runner 使用。集群外部的 runner 需要使用内部负载均衡器来代替 `ClusterIP` Service。在可访问该集群的 shell 中运行每条 `kubectl` 命令，并将 `<context>` 替换为该集群的上下文。

要部署此示例，请按照以下步骤操作：

**1. 创建命名空间和 Service**

如果 Service 的 IP 地址需要写入监听器证书或 runner 的 hosts 条目，请先创建 Service。之后请保留它，因为新的 Service 可能会获得新的地址。

将以下清单保存为 `agent-proxy-service.yaml`：

```yaml theme={null}
apiVersion: v1
kind: Namespace
metadata:
  name: agent-proxy
---
apiVersion: v1
kind: ServiceAccount
metadata:
  name: agent-proxy
  namespace: agent-proxy
automountServiceAccountToken: false
---
apiVersion: v1
kind: Service
metadata:
  name: agent-proxy
  namespace: agent-proxy
spec:
  type: ClusterIP
  publishNotReadyAddresses: true
  selector:
    app: agent-proxy
  ports:
    - port: 8443
```

应用这些清单，并记下 Service 的集群 IP。

**2. 存储 CA 和 TLS 文件**

首先确认集群满足两个 [pod 条件](#run-the-agent-proxy-in-a-kubernetes-pod)。如果您尚未运行 CA 脚本，请[运行它](#requirements-for-the-agent-proxy-pod)。

在脚本的 `DEST` 文件夹中，为拦截 CA 创建一个 Secret，为 TLS 文件创建另一个 Secret：

```bash theme={null}
kubectl --context '<context>' -n agent-proxy create secret generic agent-proxy-ca --from-file=interception-ca.pem
kubectl --context '<context>' -n agent-proxy create secret generic agent-proxy-tls --from-file=tls.crt --from-file=tls.key
```

两个 Secret 都创建后，从该文件夹中删除 `interception-ca.pem` 和 `tls.key`，并保留 `.crt` 文件。

**3. 保存 Dockerfile**

在装有 Docker 的 Linux 或 macOS 机器上，将此 `Dockerfile` 保存到一个空文件夹中。对于 Arm 节点，请在此处使用 `linux-arm64`，并在构建命令中使用 `linux/arm64`。要验证下载内容，请参阅[二进制完整性和代码签名](https://code.claude.com/docs/zh-CN/setup.md#binary-integrity-and-code-signing)。

该镜像包含 Claude Code、CA 证书、`curl`，以及一个拥有独立组的用户：

```dockerfile theme={null}
FROM debian:bookworm-slim
ARG CLAUDE_CODE_VERSION
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL "https://downloads.claude.ai/claude-code-releases/${CLAUDE_CODE_VERSION:?set with --build-arg CLAUDE_CODE_VERSION}/linux-x64/claude" \
      -o /usr/local/bin/claude && chmod 755 /usr/local/bin/claude
RUN useradd --uid 10001 --user-group --create-home --home-dir /var/lib/agent-proxy agent-proxy
ENV DISABLE_AUTOUPDATER=1
USER 10001:10001
ENTRYPOINT ["/usr/local/bin/claude", "self-hosted-agent-proxy", "run"]
```

**4. 构建并推送镜像**

在 `Dockerfile` 所在文件夹中，从 `latest` 频道构建镜像，并将 `<your-registry>` 替换为您的镜像仓库：

```bash theme={null}
docker build --pull --no-cache --platform linux/amd64 \
  --build-arg CLAUDE_CODE_VERSION="$(curl -fsSL https://downloads.claude.ai/claude-code-releases/latest)" \
  -t <your-registry>/agent-proxy:latest .
```

然后使用 `docker push` 推送镜像，并从输出的最后一行复制 `sha256:` 摘要。

**5. 保存 Deployment 清单**

在清单中，将 `<your-registry>` 和 `<digest>` 替换为您镜像的值。将 `<pool-label>`、`<pool-name>` 和 `<pool-taint-key>` 替换为仅运行代理的节点池的标签和污点。

将清单保存为 `agent-proxy-deployment.yaml`：

```yaml theme={null}
apiVersion: apps/v1
kind: Deployment
metadata:
  name: agent-proxy
  namespace: agent-proxy
spec:
  replicas: 1
  strategy:
    type: Recreate
  selector:
    matchLabels:
      app: agent-proxy
  template:
    metadata:
      labels:
        app: agent-proxy
    spec:
      serviceAccountName: agent-proxy
      automountServiceAccountToken: false
      enableServiceLinks: false
      terminationGracePeriodSeconds: 30
      nodeSelector:
        <pool-label>: <pool-name>
      tolerations:
        - key: <pool-taint-key>
          operator: Exists
          effect: NoSchedule
      securityContext:
        runAsNonRoot: true
        runAsUser: 10001
        runAsGroup: 10001
        fsGroup: 10001
        seccompProfile:
          type: RuntimeDefault
      containers:
        - name: agent-proxy
          image: <your-registry>/agent-proxy@sha256:<digest>
          securityContext:
            allowPrivilegeEscalation: false
            capabilities:
              drop: [ALL]
          env:
            - name: SELF_HOSTED_AGENT_PROXY_KEY_FILE
              value: /etc/agent-proxy-key/agent-proxy-key
            - name: SELF_HOSTED_AGENT_PROXY_CA_FILE
              value: /etc/agent-proxy-tls/interception-ca.pem
            - name: SELF_HOSTED_AGENT_PROXY_TLS_CERT_FILE
              value: /etc/agent-proxy-tls/tls.crt
            - name: SELF_HOSTED_AGENT_PROXY_TLS_KEY_FILE
              value: /etc/agent-proxy-tls/tls.key
            - name: SELF_HOSTED_AGENT_PROXY_LISTEN_ADDR
              value: ":8443"
            - name: SELF_HOSTED_AGENT_PROXY_HEALTH_ADDR
              value: ":8081"
          readinessProbe:
            httpGet:
              path: /readyz
              port: 8081
            timeoutSeconds: 5
          volumeMounts:
            - name: key
              mountPath: /etc/agent-proxy-key
              readOnly: true
            - name: tls
              mountPath: /etc/agent-proxy-tls
              readOnly: true
      volumes:
        - name: key
          secret:
            secretName: agent-proxy-key
            defaultMode: 0440
        - name: tls
          projected:
            defaultMode: 0440
            sources:
              - secret:
                  name: agent-proxy-ca
              - secret:
                  name: agent-proxy-tls
```

**6. 调整并应用清单**

将 `/readyz` 用于就绪检查，而不是存活检查。如果使用请求 hook，当 hook 的[超时时间](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#proxy-settings)加上 15 秒的总和超过 30 秒时，将 `terminationGracePeriodSeconds` 提高到该总和。如需[多个副本](#replicas-and-secrets-for-the-agent-proxy-pod)，请提高 `replicas` 字段的值，将 `strategy` 类型设置为 `RollingUpdate`，并从 Service 中移除 `publishNotReadyAddresses`。然后应用这些清单。在密钥的 Secret 存在之前，pod 会一直处于 `ContainerCreating` 状态。

**7. 放置密钥**

首先限制 pod 的网络访问，例如使用[示例网络策略](#network-access-for-the-agent-proxy-pod)。然后将[密钥放入](#place-an-agent-proxy-key-in-a-pod) `agent-proxy` 命名空间中名为 `agent-proxy-key` 的 Secret。

要更新代理，请遵循[更新顺序](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#update-to-a-newer-agent-proxy-version)。在会话能够通过新 pod 正常工作之前，请保留之前的摘要及其镜像，以便您可以[回滚](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#roll-back-an-agent-proxy-update)。

### Agent Proxy pod 的网络访问

为 Agent Proxy 的 pod 提供固定地址和可访问的健康检查监听器，并限制其网络访问：

* **固定地址**：在 pod 前面放置 Service 或内部负载均衡器，这样在替换 pod 时，runner 使用的地址保持不变。对于同一集群中的 runner，请参阅 [runner 出口规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)。
* **健康检查监听器**：对于探针或监控，请将 `SELF_HOSTED_AGENT_PROXY_HEALTH_ADDR` 环境变量设置为 `:8081`，因为它们无法访问 pod 中的 `127.0.0.1`。
* **入站访问**：仅向您的 runner 或其前面的 [TLS 终止器](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#tls-terminators-in-front-of-a-self-hosted-agent-proxy)开放监听器，仅向您的监控、探针和负载均衡器健康检查开放健康检查监听器。不要为 pod 分配公网地址。使用您的网络插件在 IPv4 和 IPv6 上都会强制执行的 NetworkPolicy 来实施这些限制。对于集群外部的 runner，还需将内部负载均衡器的源规则限制为它们所在的网络。
* **出站访问**：保持开放，并屏蔽[会话不需要的地址范围](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#plan-the-agent-proxy%E2%80%99s-network)。如果需要允许列表，请包含[每台机器的网络访问](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#network-access-for-each-machine)中代理的出站路径，但不包括 `claude.ai` 和 `downloads.claude.ai`。如果 pod 拥有[自己的云身份](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#cloud-identity-for-the-self-hosted-agent-proxy)，请保持提供其凭据的端点可访问。

**代理 pod 的示例网络策略及其检查方法**

此策略适用于同一集群中的 runner，涵盖代理命名空间（示例中为 `agent-proxy`）中的每个 pod。在应用之前，请根据您的集群进行调整：

* **Runner**：示例允许 `claude-runners` 中带有 `app: claude-runner` 标签的 pod。还需为您的 [`spawn-runner` hook](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration#the-spawn-runner-hook) 启动的 pod 添加该标签。
* **屏蔽的地址范围**：在 `except` 下列出每个[要屏蔽的范围](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#plan-the-agent-proxy%E2%80%99s-network)，包括 IPv4 和 IPv6。包括集群的 pod 和 Service 地址范围、其节点和 API 服务器地址，以及云元数据地址（除非 pod 的身份使用该地址）。
* **同一集群中的主机**：对于会话调用的每个此类主机，为其 pod 和端口添加一个 `egress` 项。如果您的网络插件按集群 IP 匹配，还需允许 DNS 和这些主机的集群 IP。
* **DNS 和监控**：匹配您集群的 DNS，并替换 `<monitoring-namespace>`。如果没有任何监控或负载均衡器读取端口 `8081`，请删除该端口对应的那一个 `ingress` 项，包括其 `ports`。

要应用并检查该策略，请在可访问该集群的 shell 中按照以下步骤操作：

**1. 保存策略**

将策略保存为 `agent-proxy-network.yaml`：

```yaml theme={null}
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: agent-proxy-network
  namespace: agent-proxy
spec:
  podSelector: {}
  policyTypes: [Ingress, Egress]
  ingress:
    - from:
        - namespaceSelector:
            matchLabels:
              kubernetes.io/metadata.name: claude-runners
          podSelector:
            matchLabels:
              app: claude-runner
      ports:
        - port: 8443
    - from:
        - namespaceSelector:
            matchLabels:
              kubernetes.io/metadata.name: <monitoring-namespace>
      ports:
        - port: 8081
  egress:
    - to:
        - namespaceSelector:
            matchLabels:
              kubernetes.io/metadata.name: kube-system
          podSelector:
            matchLabels:
              k8s-app: kube-dns
      ports:
        - port: 53
          protocol: UDP
        - port: 53
          protocol: TCP
    - to:
        - ipBlock:
            cidr: 0.0.0.0/0
            except:
              - <blocked-range>
        - ipBlock:
            cidr: ::/0
            except:
              - <blocked-ipv6-range>
```

**2. 应用策略**

使用 `kubectl apply` 应用保存的文件。

**3. 检查策略**

pod 就绪后，检查以下结果：

* 在代理的容器中，[`doctor`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting#health-checks-for-the-agent-proxy) 的 `API:` 行通过。
* runner pod 可以连接到代理 Service 的 8443 端口，而其他命名空间中的 pod 不能。
* 代理的容器无法连接到 Kubernetes API、您屏蔽的每个范围中的主机，或其自身所在节点的任何地址。

要从代理的容器中测试被屏蔽的主机，请针对一个开放的 HTTPS 端口（例如节点上的 `10250`）运行 `curl --noproxy '*' --connect-timeout 5`。如果出现证书错误，则表明连接已经通过。如果任何检查失败，请修正策略并再次应用。某些网络插件仍然允许 pod 访问其自身所在的节点，因此如果节点的地址有响应，请检查插件的设置。

要移除该策略，请先停止代理，并在重新启动代理之前应用修正后的策略。

## 在 pod 中放置 Agent Proxy 密钥

在签发 Agent Proxy 密钥之前，请确认其目标位置：集群上下文、命名空间和 Secret 名称。检查 `kubectl` 能否访问该命名空间。按照 [VM 步骤](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#issue-and-place-the-agent-proxy-key)所述签发密钥，并在您自己的终端中输入或粘贴它，且只能输入或粘贴到不回显的读取提示中。

不要使用 `kubectl apply` 或 `--from-literal` 将此密钥或任何私钥写入 Secret。默认情况下，`kubectl apply` 会将该值复制到注解中，而 `--from-literal` 会将其放在命令行上。

在您自己的终端中，以下命令会在不回显的情况下读取密钥，并创建一个仅包含该密钥的新 Secret：

```bash theme={null}
read -rs KEY && [ -n "$KEY" ] && printf '%s' "$KEY" | kubectl --context '<context>' -n '<namespace>' create secret generic '<secret>' --from-file=agent-proxy-key=/dev/stdin; unset KEY
```

以后要替换某个文件时，请创建一个新的 Secret，其中包含新文件以及 pod 从旧 Secret 中读取的其他每个文件。将 pod 指向新的 Secret，并[等待发布完成](#wait-for-an-agent-proxy-rollout-to-finish)。在 `doctor` 的 `API:` 行通过且会话能够通过代理正常工作后，删除旧的 Secret。

密钥放置完成后，请通过以下方式检查代理：

* 阅读 pod 首次启动日志中的许可和测试版声明。
* 运行[健康检查](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#health-checks-for-the-agent-proxy)。
* 运行[启动并检查 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#start-and-check-the-agent-proxy) 中的监听器检查。

要完成设置，请[将您的 runner 指向代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#point-runners-at-the-agent-proxy)。

## 等待 Agent Proxy 发布完成

更改 Agent Proxy 的 Deployment 后，请等待发布完成后再检查代理。在此之前，旧 pod 可能会使用其旧的设置、机密文件和请求 hook 处理请求，检查可能会在旧 pod 上通过。

在可访问该集群的 shell 中，使用您的上下文、命名空间和 Deployment 名称等待发布完成：

```bash theme={null}
kubectl --context '<context>' -n agent-proxy rollout status deployment/agent-proxy
```

出现成功消息后，在同一命名空间中使用 `kubectl get pods` 列出 pod，并在没有任何 pod 处于 `Terminating` 状态后[检查代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#health-checks-for-the-agent-proxy)。如果有多个副本，请按名称逐个检查每个 pod。如果发布一直处于等待状态，或某个 pod 显示 `CrashLoopBackOff`，请阅读该 pod 的日志以了解原因，例如密钥被拒绝。

## 后续步骤

* [设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)：前提条件、设置步骤，以及将 runner 指向代理
* [Agent Proxy 参考](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md)：设置、退出状态、文件、端口和被拒绝的地址范围
* [凭据](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md)：机密引用、机密文件、云机密管理器，以及代理自身的 AWS 和 Google Cloud 身份
* [更新和故障排除](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md)：新版本、密钥、服务 CA、回滚、健康检查和错误消息
* [将自托管环境部署到生产环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md)：runner 集群的加固、出口和 git
