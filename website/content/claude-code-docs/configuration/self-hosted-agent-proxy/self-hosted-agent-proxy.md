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

# 自托管 Agent Proxy

> 了解用于自托管会话的自托管 Agent Proxy：请求如何经过它、凭据来自何处，以及它的主要限制。

自托管 Agent Proxy 是您在自己的网络中运行的代理，位于[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中的 Claude Code 会话与这些会话所调用的服务之间。借助它，您自托管 [runner](https://code.claude.com/docs/zh-CN/self-hosted-environments#key-concepts) 上的会话可以使用 claude.ai 上[适用于它们](#which-sessions-get-bundle-credentials)的 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle)。bundle 是您在 Claude Tag 中创建的一组具名访问权限，例如连接器和允许的域名。

代理在转发会话的请求之前，会先向 Anthropic 检查这些请求。当 Anthropic 允许某个请求时，代理会添加您的组织为该请求的主机保存的凭据，然后转发该请求。这样，您的会话无需获得您服务的凭据，即可使用您的内部 API 和工具。要设置代理，请参阅[设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)。

该代理目前处于公测阶段，需要[已设置 Claude Tag](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#what-setup-needs)，并且在启用了[受限合规设置](#bundle-and-compliance-limits-of-the-agent-proxy)（例如 [HIPAA](https://code.claude.com/docs/zh-CN/legal-and-compliance.md#healthcare-compliance-baa)）时不可用。自托管环境的[可用性限制](https://code.claude.com/docs/zh-CN/self-hosted-environments#availability-and-limitations)同样适用。该代理在 Anthropic 的[支持地区](https://www.anthropic.com/supported-countries)可用。自托管 Agent Proxy 与 Anthropic 为 Anthropic 托管环境运行的 [Agent Proxy](https://claude.com/docs/claude-tag/concepts/agent-identity#agent-proxy) 是分开的。

## 自托管 Agent Proxy 的工作原理

自托管 Agent Proxy 在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments#how-self-hosted-environments-work)的环境、runner 和会话之外，增加了第四个组成部分。

默认情况下，runner 通过代理进行[注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#how-runners-register-through-the-agent-proxy)和轮询。runner 上的 Claude Code 会将会话的请求发送到代理，包括 Anthropic API 调用。代理需要在您的网络中拥有一台独立的机器或一个独立的 Kubernetes pod，与所有 runner 分开。会话可以访问其 runner 的[出站规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)所允许的任何内容，因此请将该规则限制为仅允许访问代理。

下图展示了各组成部分的运行位置（包括用于启动按需 runner 的可选[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)），以及哪些内容会发送到 Anthropic：

![带有 Agent Proxy 的自托管环境示意图：runner 及其会话将请求发送到代理，代理向 Anthropic 检查这些请求，将 API 调用转发到 Anthropic，并将允许的请求转发到会话所调用的主机。可选的编排器负责启动 runner，并直接轮询 Anthropic。](https://mintcdn.com/claude-code/YB7cfQ3GGHWloF2k/images/self-hosted-agent-proxy-pieces.svg?fit=max\&auto=format\&n=YB7cfQ3GGHWloF2k\&q=85\&s=9fdd7f88abf431cc9e306eb6ea9058b5)

### 会话请求经过 Agent Proxy 的路径

当会话通过 Agent Proxy 发送请求时，该请求会经过以下步骤：

1. 代理使用其拦截证书颁发机构（CA）解密请求，您的会话信任该 CA。
2. 如果您安装了[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)，该 hook 可以先阻止或直接应答该请求。
3. 代理向 Anthropic 发送一个描述该请求的[检查](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#request-details-in-each-check)，Anthropic 会答复代理应如何处理该请求。
4. 对于 Anthropic 允许的请求，如果已为该请求的主机设置了凭据，代理会添加该凭据，然后从您的网络将请求转发到该主机。除[默认允许的 Anthropic 主机](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#anthropic-hosts-allowed-by-default)外，如果会话请求的主机既不被任何 bundle 允许，也不被任何[直接添加的连接器或域名](#which-sessions-get-bundle-credentials)允许，该请求将被拒绝。这包括 HTTPS git clone，除非它们使用 [Anthropic 托管的 git](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#use-the-anthropic-git-proxy)。

[与 Anthropic API 的连接](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#api-calls-through-the-agent-proxy)以及[使用 Anthropic 托管 git 时的 GitHub 流量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#github-traffic-the-proxy-relays)会跳过其中部分步骤。

代理在您的网络中运行，但会话请求中的部分数据会到达 Anthropic。有关数据流示意图和详细信息，请参阅[自托管 Agent Proxy 向 Anthropic 发送的内容](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md)。

## Agent Proxy 从何处获取凭据

Agent Proxy 为会话请求添加的凭据来自其机密文件、其自身的云身份，或保存在您组织设置中的凭据：

* **代理的机密文件**：代理所在机器上的一个 YAML 文件。claude.ai 中的凭据通过[密钥引用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secret-references)指定其中的某个条目。要进行设置，请按照[使用密钥引用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#use-a-secret-reference)操作。
* **代理自身的云身份**：在 AWS 或 Google Cloud 上，代理可以以其所运行的机器或 pod 的身份对请求进行签名或获取令牌。要限制会话可以使用该身份执行的操作，请参阅[自托管 Agent Proxy 的云身份](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#cloud-identity-for-the-self-hosted-agent-proxy)。
* **您组织的设置**：您在 [**Organization settings > Claude Tag**](https://claude.ai/admin-settings/claude-tag) 中保存在 bundle 里的凭据。

当您在组织设置中保存密钥本身，或通过 OAuth 登录某项服务时，Anthropic 会存储该密钥。有关哪些密钥和令牌会在 Anthropic 与代理之间传递，请参阅[使用自托管 Agent Proxy 时的凭据](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#credentials-with-a-self-hosted-agent-proxy)。

会话可以使用已保存凭据能够访问的任何内容。如果某项服务在其响应中回显凭据，会话也能读取该凭据。使用代理云身份的调用可能会向会话返回密钥或凭据，因此请将[密钥存储和其他高风险主机](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#hosts-to-keep-out-of-a-cloud-identity-entry)排除在该身份的机密文件条目之外。请保存范围窄、有效期短的令牌。

对于 GitHub，请保存不具有管理员权限的令牌：

* **GitHub 令牌**：保存不具有 administration 权限的细粒度令牌或 GitHub App 令牌。
* **经典 GitHub 令牌**：如果您保存此类令牌，它应来自一个不是仓库、组织或站点管理员的机器人账户。

请勿将 Anthropic API 的主机 `api.anthropic.com` 加入 bundle 中允许的域名和凭据，包括通过 `*.anthropic.com` 之类的通配符加入。否则，对它的请求可能会因反复出现 401 而失败。

### 哪些会话可以获得 bundle 凭据

会话只能在 bundle 适用的范围内使用该 bundle。要选择 bundle 的适用范围，请在 [**Organization settings > Claude Tag**](https://claude.ai/admin-settings/claude-tag) 中 **Claude's access** 下的 **Bundles** 选项卡里打开该 bundle，然后使用 **Where it applies** 下的开关：

* **Slack、某个工作区或某个频道**：该 bundle 可用于那里的 Claude Tag 会话。请参阅 [bundle 的适用范围](https://claude.com/docs/claude-tag/admins/attach-to-scope#choose-where-a-bundle-applies)。默认情况下，那里的 Slack 用户无需 Claude 账户即可让 Claude 使用该 bundle。要限制谁可以在 Slack 中使用 Claude，请参阅[限制谁可以使用 Claude](https://claude.com/docs/claude-tag/admins/restrict-access#restrict-who-can-use-claude)。
* **Everywhere**：该 bundle 还可用于其他云端会话，例如在 claude.ai/code 启动的会话。它也可用于 Anthropic 托管环境中的云端会话。
* **PR Steward**：只有当 [PR Steward 的开关打开](https://code.claude.com/docs/zh-CN/pr-steward-setup.md#give-pr-steward-credentials-from-a-claude-tag-bundle)时，PR Steward 才能获得 bundle 的凭据。

管理员[直接添加到 Slack、某个工作区或某个频道](https://claude.com/docs/claude-tag/admins/attach-to-scope#add-a-single-connector-repository-plugin-or-skill)的连接器或域名，无需 bundle 也可用于那里的 Claude Tag 会话。在连接器页面的 **Assign access** 下将访问范围设置为 **Everywhere** 的连接器，也可用于其他云端会话。在检查会话可以访问哪些内容时，也请将这些计算在内。

## 自托管 Agent Proxy 的限制

在将会话迁移到 Agent Proxy 后方之前，请先检查以下限制，首先是会话仍然可以访问和发送的内容：

* **绕过代理的路径**：代理无法阻止会话在其[出站规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)允许的情况下直接访问 Anthropic API，也无法阻止会话读取 runner 启动时所用的密钥。要为每条路径做好规划，请参阅[会话绕过 Agent Proxy 的路径](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#paths-a-session-keeps-around-the-agent-proxy)。
* **会话向外发送的数据**：会话可以将其读取过的任何内容（例如您的代码或某个 API 响应）发送到它能访问的任何主机，包括您的 bundle 所允许的所有主机。请仅允许会话所需的主机、方法和路径。部分 [Anthropic 主机默认处于允许状态](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#anthropic-hosts-allowed-by-default)，您可以阻止对它们的请求。要根据内容阻止请求，请在[其限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#rules-for-a-request-hook)范围内使用[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)。

### Agent Proxy 的 bundle 和合规限制

请对照 Agent Proxy 的以下限制检查您的 bundle 和组织的合规设置：

* **受限合规设置**：启用了 [HIPAA](https://code.claude.com/docs/zh-CN/legal-and-compliance.md#healthcare-compliance-baa)、[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)（CMEK）或 FERPA 设置（[Claude for Teachers](https://support.claude.com/en/articles/15926041-claude-for-teachers-your-data-and-our-terms) 组织具有该设置）的组织无法使用该代理。[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md)、[BAA](https://code.claude.com/docs/zh-CN/legal-and-compliance.md#healthcare-compliance-baa) 和 CMEK 协议不涵盖自托管 Agent Proxy。自托管环境的[可用性限制](https://code.claude.com/docs/zh-CN/self-hosted-environments#availability-and-limitations)同样适用，包括零数据保留方面的限制。如果您组织的合规设置阻止了该代理，请求会以 403 或 503 失败。请联系您的 Anthropic 客户团队。
* **仅用于单个环境的 bundle**：当 bundle 的 [**Everywhere** 开关](#which-sessions-get-bundle-credentials)打开时，您无法将该 bundle 限制为仅用于某一个自托管环境的会话。
* **凭据类型**：Claude 无法通过代理使用 Claude Tag 的[联合连接](https://claude.com/docs/claude-tag/admins/federated-access/limits#where-federated-connections-work)或 [**Body parameter**](https://claude.com/docs/claude-tag/admins/connections/custom#credential-types) 凭据。

### Agent Proxy 的工具和协议限制

请检查您会话的哪些工具和协议可以通过 Agent Proxy 使用：

* **Git 和 GitHub**：通过代理时，基于 SSH 的 git 和 GitHub 的 GraphQL API 无法使用，其他 git 和 GitHub 访问则需要进行设置。请参阅[自托管 Agent Proxy 下的 Git 和 GitHub 限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#git-and-github-limits-behind-a-self-hosted-agent-proxy)。
* **直接连接和证书检查**：[runner 出站规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)会阻止不经过代理进行连接的程序，例如数据库客户端以及忽略会话代理设置的工具。代理会解密 HTTPS，因此拥有自身信任存储的工具需要添加[代理的 CA](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#trust-the-cas-of-a-self-hosted-agent-proxy)。
* **gRPC 和 WebSocket**：通过代理连接到 Anthropic API 以外主机的 WebSocket 会失败。gRPC 客户端（例如部分 Google Cloud 客户端库以及 Claude Code 的 `grpc` 遥测导出）也会失败。请在可用时使用库的 REST 传输。对于遥测，请将 [`OTEL_EXPORTER_OTLP_PROTOCOL`](https://code.claude.com/docs/zh-CN/monitoring-usage#common-configuration-variables) 变量设置为 `http/protobuf`，并将 `OTEL_EXPORTER_OTLP_ENDPOINT` 设置为您收集器的 HTTP 端点。在[适用于您会话的 bundle](#which-sessions-get-bundle-credentials) 中[允许对其主机和端口执行 `POST`](https://claude.com/docs/claude-tag/admins/add-connections#add-a-domain)。
* **API 追踪**：如果您使用[适用于 Claude API 的 OpenTelemetry 追踪](https://platform.claude.com/docs/en/manage-claude/opentelemetry)，您的追踪数据可能会缺少来自代理之后会话的模型调用。对于这些会话，请使用 [Claude Code 监控](https://code.claude.com/docs/zh-CN/monitoring-usage.md)。

### Agent Proxy 的其他限制

请对照 Agent Proxy 的以下限制检查您的网络和环境：

* **Runner 版本**：一旦某个环境拥有 [Agent Proxy 密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#secrets-and-data-in-each-part-of-a-proxy-setup)，该环境中运行过时版本 Claude Code 的会话就可能会失败，即使在不使用该代理的 runner 上也是如此。请在签发该密钥之前[更新该环境的所有 runner](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#issue-and-place-the-agent-proxy-key)。
* **企业出站代理**：转发的会话流量和 OAuth 2.0 令牌请求会忽略 `HTTPS_PROXY`，因此代理所在机器需要有一条[直达路由](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#plan-the-agent-proxy%E2%80%99s-network)，通往这些请求发往的主机，包括 Anthropic API。
* **纯 IPv6 网络**：代理无法连接到您的网络通过 NAT64 访问的纯 IPv4 主机。
* **在其他环境中的工作**：Anthropic 会[拒绝部分内置会话工具调用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#built-in-session-tool-calls-refused-behind-an-agent-proxy)，这些调用会将工作发送到会话所在环境之外，例如在 Anthropic 托管环境中启动会话。

## 相关资源

* [设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)：前提条件、设置步骤，以及让 runner 指向代理
* [自托管 Agent Proxy 向 Anthropic 发送的内容](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md)：数据流、请求检查、API 调用和 GitHub 流量
* [Agent Proxy 参考](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md)：设置、退出状态、文件、端口和被拒绝的地址范围
* [自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)：runner、环境和会话如何协同工作
