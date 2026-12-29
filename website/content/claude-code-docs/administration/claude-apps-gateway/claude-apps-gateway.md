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

# Amazon Bedrock、Claude Platform on AWS、Google Cloud 和 Microsoft Foundry 的 Claude 应用网关

> 通过自托管网关在 Amazon Bedrock、Claude Platform on AWS、Google Cloud 或 Microsoft Foundry 上运行 Claude Code，支持 SSO 登录、按组模型访问和 OTLP 遥测。

> [!NOTE]
>
> Claude 应用网关专为必须或倾向于通过自己的云提供商路由推理的组织设计，例如满足[数据驻留](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#compliance-posture)要求。如果您没有此要求，并且想要访问其他功能，例如 SCIM 配置或 Claude Code 网页和移动版本，Claude Enterprise 可能更适合。如需比较各种部署方法，请参阅[功能可用性](https://code.claude.com/docs/zh-CN/feature-availability.md)。
>
> Claude Code 一次只使用一种登录方式：网关登录会取代 Claude for Teams 或 Enterprise 登录。网关会话不会获取您在 claude.ai 管理控制台中设置的[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)，因此请通过网关的 [`managed` 块](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#managed)下发这些设置。请勿在该块中包含 `forceLoginMethod` 和 `forceLoginOrgUUID`，否则[部分已登录的会话会在启动时退出](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#client-side-managed-settings)。请参阅[可用性和限制](#availability-and-limitations)，了解网关会话会失去哪些功能。

Claude 应用网关是一个自托管服务，位于开发人员的 Claude Code 客户端和模型提供商之间。开发人员使用您的企业身份提供商 (IdP) 登录，而不是持有 API 密钥或云凭证。网关持有上游凭证，按 IdP 组强制执行模型访问和[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)，并将使用情况遥测转发到您自己的可观测性堆栈。

它包含在 `claude` 二进制文件中，因此在笔记本电脑上运行 Claude Code 的同一可执行文件可以使用 `claude gateway --config gateway.yaml` 运行网关服务器。

配套页面深入讲解。[配置参考](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md)涵盖快速入门编写的 YAML 文件中的每个选项，[部署指南](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md)涵盖每个 IdP 的设置、Kubernetes 和 Cloud Run 部署以及操作。

## 为什么使用 Claude apps gateway

Claude apps gateway 是 Anthropic 自己的[网关](https://code.claude.com/docs/zh-CN/gateways.md)，与每个 Claude Code 版本一起测试。它转发 Claude Code 发送的 [`anthropic-beta`](https://platform.claude.com/docs/en/api/beta-headers) 值和请求字段，无需操作员维护单独的允许列表。

部署后的网关为您提供以下功能：

* **凭据**：上游 API 密钥或云凭据仅存在于您的基础设施中。开发人员使用公司 SSO 进行身份验证并接收[短期的持有者令牌](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#session)。
* **访问控制**：您的 IdP 组映射到模型允许列表、[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)策略和[上游](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#send-each-team-to-its-own-upstream)。网关在服务器端强制执行模型访问，并选择每个组的托管设置策略，CLI 在[托管设置层](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)应用该策略。
* **遥测**：每个配置的目标接收[OpenTelemetry Protocol (OTLP) 指标](https://code.claude.com/docs/zh-CN/monitoring-usage.md)，默认包含 token 计数、模型和用户身份，日志和跟踪作为按目标的选择加入。
* **上游路由**：客户端使用 Anthropic Messages API 与网关通信，网关为每个上游进行转换，并在它们之间进行故障转移。上游可以是 Amazon Bedrock、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)、[Claude Models on Google Cloud（Anthropic 托管）](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#claude-models-on-google-cloud-anthropic-managed)、Google Cloud 的 Agent Platform、Microsoft Foundry 或 Anthropic API。您可以更改区域、提供商或故障转移顺序，而开发人员无需注意或重新配置。

![显示 Claude Code 客户端和 Claude Desktop 通过 HTTPS 和持有者令牌连接到您基础设施内自托管的 Claude apps gateway 的图表，网关通过您的 IdP 让用户登录，在 PostgreSQL 中存储身份验证状态，将遥测中继到您的 OTLP 收集器，并将推理转发到 Amazon Bedrock、Claude Platform on AWS、Google Cloud、Microsoft Foundry 或 Anthropic API](https://mintcdn.com/claude-code/gL7ZNMqlDOLl_1GR/images/claude-gateway-architecture.svg?fit=max\&auto=format\&n=gL7ZNMqlDOLl_1GR\&q=85\&s=ee639bd50f643e8f461a1fa9be3a6274)

要了解哪些数据会到达 Anthropic，请参阅[数据流](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#data-flow)。

### 其他网关实现

如果您已经运行满足您需求的 LLM 网关或 API 网关，请继续使用它；[其他 LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)涵盖针对它配置 Claude Code。

[网关兼容性指南](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md)记录了 Claude Code 期望从任何网关获得的内容：它调用的端点、要转发的标头和正文字段，以及删除它们时停止工作的内容。运行中的 Claude apps gateway 在 `GET /protocol` 处提供其自己的协议参考，该参考描述了它向 Claude Code 客户端公开的端点：SSO 登录、推理、托管设置交付、模型发现和遥测。使用 `curl https://claude-gateway.internal.example.com/protocol` 从任何已部署的网关（例如下面[快速入门](#quickstart)生成的网关）获取它。

协议的重大更改会提前宣布，但不保证无限期的向后兼容性。

> [!NOTE]
>
> 网关登录令牌标识的是批准该登录的开发人员，而不是使用它的程序。Claude Code 登录时不使用自己的客户端 ID 或密钥，因此网关无法验证是哪个程序在登录。任何客户端都可以设置 `User-Agent` 和其他请求字段，因此请将它们用于路由或指标，而不是作为请求来自 Claude Code 的证明。

## 快速入门

本快速入门演示最小路径：在您的 IdP 中注册 OAuth 客户端，编写 `gateway.yaml`，使用 Docker Compose 运行网关和 Postgres，并端到端验证登录。它使用 Amazon Bedrock 上游。如需使用其他上游，请按照[配置参考](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#upstreams)中所示替换 `upstreams` 块。

> [!NOTE]
>
> **在您的私有网络上部署。** `/login` 会拒绝位于公共地址上的网关，因为受信任的网关可以推送在开发人员机器上运行命令的设置。将网关放在内部负载均衡器或 VPN 后面，并给它一个仅解析为私有 IP 的主机名。如果您的内部网络使用您的组织拥有的公共 IPv4 空间编号，请参阅[允许网关在您拥有的公共地址空间上](#allow-a-gateway-on-public-address-space-you-own)。

### 前提条件

在开始之前，请准备好以下内容：

| 您需要 | 详情 |
| - | - |
| Claude Code v2.1.195 或更高版本 | 运行网关服务器的机器和每个开发人员的机器都必须是 v2.1.195 或更高版本；运行 `claude update` 获取最新版本。 |
| OpenID Connect (OIDC) 身份提供商 | Okta、Microsoft Entra ID、Google Workspace、Keycloak 或 Dex，或任何其他符合 OIDC 的 IdP，如 PingFederate。不支持 SAML 和 LDAP。 |
| PostgreSQL 11 或更高版本 | 支持设备登录流和速率限制计数器。托管 PostgreSQL 服务均可使用，包括最小层级；请参阅[支持哪些数据库](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#postgres)。建议通过 [`?sslmode=verify-full`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy#postgres) 使用 TLS。PostgreSQL 11、12 和 13 要求网关服务器上的 Claude Code 为 v2.1.290 或更高版本。 |
| 模型上游 | Amazon Bedrock 凭据、Claude Platform on AWS 凭据、Google Cloud 凭据、Microsoft Foundry 资源或 Anthropic API 密钥 |
| HTTPS | 网关必须可从开发人员笔记本电脑和用于登录的任何浏览器通过 `https://` 访问；网关在同一侦听器上提供设备验证页面。通过 `listen.tls` 提供 TLS 证书，或在 TLS 终止入口后运行，两种情况下都要将 `listen.public_url` 设置为外部源。在 `/login` 处，Claude Code 仅在网关主机是环回时才接受纯 `http://` 源：`localhost`、`127.0.0.1` 或 `::1`。 |
| 私有网络地址 | Claude Code 的 `/login` 要求网关的主机名或 IP 地址仅解析为私有地址：RFC 1918 和链路本地范围、CGNAT `100.64.0.0/10`、IPv6 ULA `fc00::/7` 以及环回。请参阅[威胁模型](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#threat-model-summary)。如果您的内部网络使用您的组织拥有的公共 IPv4 空间编号，[声明这些块](#allow-a-gateway-on-public-address-space-you-own)，以便 `/login` 接受那里的网关。 |
| Linux 运行时 | 网关服务器仅在本机 Linux 二进制文件上运行。macOS 适用于本地开发。Windows 不支持作为服务器平台。 |

当 `HTTPS_PROXY` 或 `HTTP_PROXY` 适用于网关主机时，登录还需要满足以下条件之一：代理的主机名解析为私有地址，或者开发人员机器上的 `NO_PROXY` 中包含网关主机。如果这些机器还设置了 `no_proxy`，也请将网关主机添加到其中，否则模型请求仍会通过代理。

### 步骤

要运行网关并让一名开发人员登录，请按照以下步骤操作：

**1. 在您的 IdP 中注册 OAuth 客户端**

首先决定网关的主机名，因为重定向 URI 必须与其匹配。创建新的 OIDC Web 应用程序并将重定向 URI 设置为 `https://claude-gateway.<your-domain>/oauth/callback`，其中主机是您在步骤 3 中设置为 [`listen.public_url`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#listen) 的相同值。记下 `client_id` 和 `client_secret`。每个 IdP 的说明在[身份提供商设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#identity-provider-setup)中。

**2. 配置 PostgreSQL 数据库**

为网关提供一个可以创建和修改表的数据库角色，因为网关会在启动时运行自己的 schema 迁移。请参阅 [`store`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#store)。

**3. 编写 gateway.yaml**

将以下最小配置保存为 `gateway.yaml`，并填入您自己的 `public_url`、`oidc` 和 [`upstreams`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#upstreams) 值：

```yaml gateway.yaml theme={null}
listen:
  host: 0.0.0.0
  port: 8080
  # 除非主机是环回地址，否则必需。用于 IdP
  # redirect_uri 和发现文档。
  public_url: https://claude-gateway.internal.example.com

oidc:
  issuer: https://login.example.com        # 必须提供 /.well-known/openid-configuration
  client_id: 0oa1example2
  client_secret: ${OIDC_CLIENT_SECRET}
  allowed_email_domains: [example.com]        # 拒绝组织外的 id_tokens
  userinfo_fallback: true                  # 对于 id_token 省略 email/groups 的 IdP；否则无害

session:
  jwt_secret: ${GATEWAY_JWT_SECRET}        # openssl rand -base64 32
  ttl_hours: 1                             # 会话生命周期

store:
  postgres_url: ${GATEWAY_POSTGRES_URL}    # 托管 Postgres：添加 ?sslmode=verify-full 并信任其 CA

upstreams:
  - provider: bedrock
    region: us-east-1
    auth: {} # 空：AWS 默认凭据链
# （IRSA、EC2/ECS 任务角色、环境变量、~/.aws）

# 模型会自动按上游转换。例如，内置目录
# 将 claude-opus-4-8 映射到 us.anthropic.claude-opus-4-8。
# 设置为 false 并添加 `models:` 列表以仅公开特定模型。
auto_include_builtin_models: true
```

网关通过 `${ENV_VAR}` 扩展读取机密，因此您可以将此文件保存在版本控制中。对于预配置吞吐量 ARN、非美国地区或 [Opus 5.6 和 Sonnet 5.6](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#offer-a-later-opus-or-sonnet)，请添加 [`models`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#models) 块。

> [!NOTE]
>
> Amazon Bedrock 上游需要一个 AWS 主体，具有对 `inference-profile/us.anthropic.*` ARN 和底层 `foundation-model/anthropic.*` ARN 的 `bedrock:InvokeModel` 和 `bedrock:InvokeModelWithResponseStream` 权限。它还需要在 Bedrock 控制台的模型目录中为该账户提交 Anthropic 的一次性用例表单。
>
> 使用 EKS 上的 IRSA、ECS 任务角色或 EC2 实例配置文件提供凭据，而不是静态密钥。有关 IAM 详情，请参阅 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#amazon-bedrock)。

**4. 运行它**

围绕 `claude` 二进制文件构建满足[镜像要求](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#container-image)的容器镜像，然后将其与 Postgres 一起运行。Compose 文件将镜像引用为 `registry.example.com/claude-gateway:<version>`；替换为您自己的注册表和镜像标签：

```yaml docker-compose.yaml theme={null}
services:
  gateway:
    image: registry.example.com/claude-gateway:<version>
    ports: ["8080:8080"]
    volumes: ["./gateway.yaml:/etc/claude/gateway.yaml:ro"]
    environment:
      OIDC_CLIENT_SECRET: ${OIDC_CLIENT_SECRET}
      GATEWAY_JWT_SECRET: ${GATEWAY_JWT_SECRET}
      GATEWAY_POSTGRES_URL: postgres://gw:pw@postgres/gateway
      # AWS 凭据：在生产中，省略这些并使用实例
      # 角色。对于本地 Compose 测试，传递您自己的：
      AWS_ACCESS_KEY_ID: ${AWS_ACCESS_KEY_ID}
      AWS_SECRET_ACCESS_KEY: ${AWS_SECRET_ACCESS_KEY}
      AWS_SESSION_TOKEN: ${AWS_SESSION_TOKEN}
    depends_on:
      postgres:
        condition: service_healthy
  postgres:
    image: postgres:16-alpine
    environment: { POSTGRES_USER: gw, POSTGRES_PASSWORD: pw, POSTGRES_DB: gateway }
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U gw"]
      interval: 5s
    volumes: ["pgdata:/var/lib/postgresql/data"]
volumes: { pgdata: }
```

当网关在新数据库上启动时，您应该在 stderr 上按顺序看到以下行，启动横幅位于迁移行和侦听行之间：

```text theme={null}
{"ts":"2026-06-10T17:03:21.114Z","evt":"config.load","path":"/etc/claude/gateway.yaml","sha256":"…"}
[gateway] 2026-06-10T17:03:21.395Z info waiting for migration lock (another replica may be migrating; check pg_locks for key 6775156 if this persists)
[gateway] 2026-06-10T17:03:21.408Z info migration 1 applied
…
[gateway] 2026-06-10T17:03:21.431Z info migration 8 applied
[gateway] 2026-06-10T17:03:21.512Z info claude gateway listening on http://0.0.0.0:8080
```

使用此配置时，网关会为任何客户端地址提供服务。要限制其服务的地址，请设置 [`access_control`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#http-tuning)。

如果启动在 `claude gateway listening on` 行之前退出，stderr 的最后一行会指出问题。有关修复方法，请参阅[启动和数据库错误](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#boot-and-database-errors)。

如果您已经有 TLS 终止入口，请跳过 Compose 并直接使用 `claude gateway --config gateway.yaml` 运行二进制文件。将 `public_url` 设置为入口源，并将 `listen` 绑定到环回或集群内部地址。

**5. 验证身份验证表面**

在将网关交给开发人员之前，通过三项检查确认网关可以对真实用户进行身份验证。

示例使用网关的公共 URL。对于没有入口的本地 Compose 设置，请进行以下更改：

* 在 `gateway.yaml` 中设置 `public_url: http://localhost:8080` 并重新启动网关。第三项检查的链接来自此值。
* 在步骤 1 的 OAuth 客户端上添加 `http://localhost:8080/oauth/callback` 作为第二个重定向 URI
* 在前两项检查中改用 `http://localhost:8080`

在 Windows PowerShell 中，运行 `curl.exe`；裸 `curl` 是 `Invoke-WebRequest` 的别名，拒绝这些标志。

首先，获取发现文档，确认网关已启动，配置有效，所有启动检查都通过：

```bash theme={null}
curl -s https://claude-gateway.internal.example.com/.well-known/oauth-authorization-server | jq
```

```json theme={null}
{
  "issuer": "https://claude-gateway.internal.example.com",
  "device_authorization_endpoint": "…/oauth/device_authorization",
  "token_endpoint": "…/oauth/token",
  "grant_types_supported": ["urn:ietf:params:oauth:grant-type:device_code", "refresh_token"]
}
```

响应包括其他字段，如 `response_types_supported` 和 `scopes_supported`。

其次，请求设备授权，确认设备登录流工作且 Postgres 可访问且可写：

```bash theme={null}
curl -s -X POST https://claude-gateway.internal.example.com/oauth/device_authorization | jq
```

```json theme={null}
{
  "device_code": "…",
  "user_code": "WDJB-MJHT",
  "verification_uri": "https://claude-gateway.internal.example.com/device",
  "verification_uri_complete": "https://claude-gateway.internal.example.com/device?user_code=WDJB-MJHT",
  "expires_in": 600,
  "interval": 5
}
```

第三，通过在浏览器中打开 `verification_uri_complete` 并确认代码来测试浏览器部分。您应该被重定向到您的 IdP 的登录页面，登录后，返回网关并显示已登录确认。

使用第一个失败的检查来定位问题：

* **第一个检查失败**：启动未完成；检查 stderr
* **第二个检查失败**：Postgres 无法从网关访问或角色无法写入；检查连接字符串和授予
* **第三个检查未到达 IdP**：检查 IdP 的重定向 URI 是否与 `https://<gateway>/oauth/callback` 完全匹配
* **第三个检查到达 IdP 但以错误反弹**：读取网关的审计日志以了解原因，例如 `email domain not allowed`

**6. 登录开发人员**

在开发人员机器上，将[设置网关 URL](#set-the-gateway-url) 中的三个键添加到[托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#delivery-mechanisms)，并将 `forceLoginGatewayUrl` 设置为您的网关的 `public_url` 值。然后在 Claude Code 会话中运行 `/login`，在 **Cloud gateway** 屏幕上按 Enter，并完成浏览器登录。

发送一条提示词以测试上游，因为 Amazon Bedrock 和 Google Cloud 的 Agent Platform 实例凭据在第一个请求时解析。

## 连接开发人员

开发人员在自己的笔记本电脑上使用企业工作账户，通过一次浏览器登录即可连接。他们不需要 claude.ai 账户、API 密钥或订阅，因为发往模型的请求会通过网关，使用组织的上游凭据。

CLI 在首次连接时会对网关的 TLS 叶证书生成指纹，并按主机名固定该指纹。在登录、静默会话刷新以及获取托管设置时，它会再次检查该固定指纹，而推理请求使用标准 TLS 验证，不检查固定指纹。通过 HTTPS 代理路由的请求会跳过固定指纹检查，因此请将网关主机添加到 `NO_PROXY`，使这些请求直接连接。

请将预期的 SHA-256 指纹与网关 URL 一起发布，以便开发人员有可比对的依据。`/login` 提示会以不带冒号的小写十六进制形式显示指纹的前 16 个字符。要从证书文件中以该形式输出完整指纹，请运行：

```bash theme={null}
openssl x509 -noout -fingerprint -sha256 -in cert.pem | cut -d= -f2 | tr -d : | tr 'A-F' 'a-f'
```

在轮换或续订证书之前，请将新指纹与当前指纹一起发布。证书更改后，通过 `/login` 登录的开发人员必须再次运行 `/login` 并接受信任提示。如果您的网关策略包含[需要批准的设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md#security-approval-dialogs)，开发人员在接受新证书后还会[再次看到该批准对话框](https://code.claude.com/docs/zh-CN/server-managed-settings.md#approval-memory)。

开发人员登录后，[模型选择器](https://code.claude.com/docs/zh-CN/model-config.md)会显示其 `availableModels` 允许列表中的模型。托管设置在启动时生效并每小时刷新一次，遥测会路由到您的收集器。

会话会在 `ttl_hours` 到期前静默刷新。当 IdP 取消配置后刷新失败时，Claude Code 会提示开发人员重新登录。

### 设置网关 URL

以下三个键需放入您通过 MDM 或直接在磁盘上部署的各操作系统对应的[托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#delivery-mechanisms)中。对于没有托管设置的机器，请改为参阅[在用户设置中设置网关 URL](#set-the-gateway-url-in-user-settings)。`forceLoginMethod` 和 `forceLoginGatewayUrl` 会让 `/login` 直接在 **Cloud gateway** 界面打开并填入 URL，而 `parentSettingsBehavior: "merge"` 允许 Claude Desktop 将网关的出站允许列表传递给它启动的 Claude Code 会话，详见[向 Claude Desktop 会话传递策略](#deliver-policy-to-claude-desktop-sessions)：

```json theme={null}
{
  "forceLoginMethod": "gateway",
  "forceLoginGatewayUrl": "https://claude-gateway.internal.example.com",
  "parentSettingsBehavior": "merge"
}
```

开发人员按 Enter 即可连接。[首次连接的 TLS 指纹提示](#connect-developers)仍会出现。文件部署到机器上后，尚未完成网关登录的开发人员会看到 [Administrator policy requires a Cloud gateway sign-in](https://code.claude.com/docs/zh-CN/errors.md#administrator-policy-requires-a-cloud-gateway-sign-in) 中描述的某条消息。通过 `CLAUDE_CODE_USE_BEDROCK` 等环境变量选择云提供商的开发人员不需要进行网关登录。

终端的登录选择器中没有网关选项，而在托管设置中只设置 `forceLoginMethod` 而不设置 URL，会让开发人员停留在“Contact your IT administrator”消息处。登录相关的键应放在您推送到机器的文件中，因为网关的 `managed.policies[].cli` 块只会到达已连接的客户端。

#### 在用户设置中设置网关 URL

在没有托管设置的机器上，请让每位开发人员将 `forceLoginMethod` 和 `forceLoginGatewayUrl` 添加到自己的用户设置文件 `~/.claude/settings.json` 中。这要求开发人员机器上的 Claude Code 为 v2.1.295 或更高版本。以下示例指定了位于 `claude-gateway.internal.example.com` 的网关：

```json theme={null}
{
  "forceLoginMethod": "gateway",
  "forceLoginGatewayUrl": "https://claude-gateway.internal.example.com"
}
```

当开发人员在 Claude Code 输入框中运行 `/login` 时，**Cloud gateway** 界面会以该地址打开，开发人员按 Enter 即可连接。[首次连接的 TLS 指纹提示](#connect-developers)仍会出现。

在用户设置中设置的键受以下限制：

* **仅限用户设置**：Claude Code 从 `~/.claude/settings.json` 读取这两个键，而不会从项目的 `.claude/settings.json` 或 `.claude/settings.local.json` 读取。
* **托管设置会使其失效**：一旦管理员的设置通过托管设置文件、macOS plist 或 Windows HKLM 策略，或[策略帮助程序](https://code.claude.com/docs/zh-CN/settings-reference.md#policyhelper)到达该机器，Claude Code 就会忽略用户设置中指定的网关。

### 允许位于您自有公网地址空间的网关

有些组织使用自己拥有的公网 IPv4 地址块为内部网络编址，例如运营商自己的地址空间或遗留的 `/8`，因此其网关没有私有地址。请在 `gatewayInternalNetworks` 托管设置中列出这些地址块。之后，当开发人员的机器从某个已列出地址块内的地址连接到位于同一地址块内的网关时，`/login` 会接受该网关。这要求开发人员机器上的 Claude Code 为 v2.1.268 或更高版本；更早的版本会忽略该键并应用私有地址规则。

> [!WARNING]
>
> `gatewayInternalNetworks` 适用于恰好使用公网地址空间编址的内部网络。它并不能让网关暴露在互联网上变得安全：受信任的网关可以推送在开发人员机器上运行命令的设置。
>
> 请通过防火墙或负载均衡器规则，确保从您的网络外部无法访问网关。将网关的 [`access_control.allow_cidrs`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#http-tuning) 设置为您在此处声明的相同地址块。如果负载均衡器或入口[应列入 `listen.trusted_proxies`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#listen)，也请将其列在那里，否则网关会用前端自身的地址而不是开发人员的地址来匹配 `allow_cidrs`。

请将该键添加到与登录键相同的托管设置来源中：托管设置文件、MDM 配置描述文件或注册表策略。Claude Code 会忽略用户设置、项目设置和服务器托管设置中的该键。

以下示例声明了一个地址块。请将 `203.0.113.0/24` 替换为您自己的地址块。它是文档专用范围，Claude Code 会拒绝此类范围。

```json theme={null}
{
  "gatewayInternalNetworks": ["203.0.113.0/24"]
}
```

Claude Code 会在 `/login` 联系任何网关之前验证该列表：

* 每个条目都是一个 IPv4 地址块，以其起始地址和 `/8` 到 `/32` 之间的前缀表示。
* 列表最多包含四个地址块，且任意两个不得重叠。
* 任何地址块都不得与私有地址空间重叠：`10.0.0.0/8`、`172.16.0.0/12`、`192.168.0.0/16`、`127.0.0.0/8`、`169.254.0.0/16` 和 `100.64.0.0/10`。`/login` 无需此键即可接受位于这些范围内的网关。
* 任何地址块都不得与绝不可能是组织网络的空间重叠：VPN 和 NAT64 客户端用作本地地址的 `198.18.0.0/15` 和 `192.0.0.0/24`；文档专用范围 `192.0.2.0/24`、`198.51.100.0/24` 和 `203.0.113.0/24`；以及保留范围 `0.0.0.0/8`、`192.88.99.0/24` 和组播 `224.0.0.0/4`。您可以声明 `240.0.0.0/4` 内的地址块，一些大型网络将其用作内部单播空间。

来自 `managed-settings.json` 及其 `managed-settings.d/` 附加文件的地址块会合并为一个列表，上述限制适用于合并后的列表。要缩小某个地址块，请替换其条目，而不是在附加文件中再添加一个重叠的条目；`/login` 会拒绝重叠。

如果某个条目违反规则，或者值不是字符串列表，Claude Code 会拒绝在该机器上进行新的网关登录。请先在一台机器上试用该值，再进行部署。Claude Code 还会将类型错误的值列入[其报告的无效托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#keys-that-fail-closed)中。

在列表有效的情况下，`/login` 会对地址位于已列出地址块内的网关执行三项检查：

* 网关主机名解析到的每个地址都位于同一个地址块内。如果某个名称还有位于该地址块之外的记录（包括私有地址和 IPv6 地址），Claude Code 会拒绝它。
* 开发人员的机器从同一地址块内进行连接。如果机器位于 NAT 之后、位于容器或 WSL2 内，或者使用地址池位于该地址块之外的 VPN，Claude Code 会拒绝，并指出该机器用于连接的地址。
* 连接是直接的。如果 `HTTPS_PROXY` 适用于网关主机，`/login` 会拒绝，并指出需要添加的 `NO_PROXY` 条目。

三项检查全部通过后，[信任提示](#connect-developers)会增加一行，指明机器的地址、网关的地址以及同时包含两者的已声明地址块。

该键对其他网关没有任何影响：对位于私有地址的网关的登录照常有效，对位于所有已列出地址块之外的公网地址的网关的登录照常被拒绝。

已声明的地址块会缩小可登录的范围，但无法证明机器所在的位置，因此请只声明您的组织所控制的地址空间。与其他租户共享的地址块（例如云提供商的公网范围）会让其中的任何人都能通过同样的检查。

### 在额外标头中发送短期令牌

如果网关前面的代理要求在额外的标头中携带短期令牌，请将 [`customHeadersHelper`](https://code.claude.com/docs/zh-CN/settings-reference#customheadershelper) 设置键设为一个输出该标头的脚本。Claude Code 会[重新运行该脚本](https://code.claude.com/docs/zh-CN/settings-reference.md#when-the-customheadershelper-command-reruns)以刷新令牌。需要开发人员机器上的 Claude Code 为 v2.1.341 或更高版本。

采用此设置后，Claude Code 会在登录、续期登录、获取设置或调用模型时发送该标头。如果开发人员选择了 Amazon Bedrock 等云提供商，该提供商也会收到该标头。[通过 `bootstrapUrl` 连接](#connect-claude-desktop)的 Claude Desktop 会话不会发送该标头，因此要求该标头的代理会阻止这些会话。

**1. 编写脚本**

在每台开发人员机器上，安装一个以 JSON 形式输出该标头的可执行脚本。

以下示例输出一个 `X-Workspace-Token` 标头，其中 `get-workspace-token` 代表签发您的令牌的命令：

```bash /usr/local/bin/gateway-headers.sh theme={null}
#!/bin/sh
token=$(get-workspace-token) || exit 1
printf '{"X-Workspace-Token": "%s"}\n' "$token"
```

**2. 将脚本添加到托管设置**

要在登录时发送该标头，请将 `customHeadersHelper` 键添加到您[设置网关 URL](#set-the-gateway-url) 的每个[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)文件、macOS 配置描述文件或注册表策略中：

```json managed-settings.json theme={null}
{
  "forceLoginMethod": "gateway",
  "forceLoginGatewayUrl": "https://claude-gateway.internal.example.com",
  "parentSettingsBehavior": "merge",
  "customHeadersHelper": "/usr/local/bin/gateway-headers.sh"
}
```

**3. 豁免浏览器登录和遥测路径**

为使浏览器登录和遥测正常工作，请让您的代理在没有该标头的情况下接受以下请求：

* 浏览器发往 `/device`、`/device/deny` 和 `/oauth/callback` 的登录请求
* 发往 `/v1/metrics`、`/v1/logs` 和 `/v1/traces` 的[遥测导出](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#telemetry)

**4. 检查设置**

要确认您的代理接受该标头，请在开发人员机器上运行 `/login` 并发送一个提示词。如果代理拒绝了某个请求，请检查豁免路径以及[脚本是否失败](https://code.claude.com/docs/zh-CN/settings-reference.md#when-the-customheadershelper-command-fails)。

### 向 Claude Desktop 会话传递策略

Claude Desktop 的各个标签页运行在嵌入式 Claude Code 会话之上，并通过网关发送其模型请求。它会向每个这样的会话传递策略，这些策略基于网关在 `/user/bootstrap` 处提供给它的配置构建。该配置包含从匹配策略的 `cli` 或 `code` 块派生出的模型允许列表、禁用的工具和出站允许列表，外加 [`desktop` 覆盖层](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#claude-desktop-overlay)。

该块中的其他键，例如 hook、`env` 以及 `Bash(npm *)` 这类限定范围的权限规则，会到达通过 `/login` 登录的客户端。在 `code` 下，当满足 [Code 标签页的条件](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#apply-code-settings-in-the-code-tab)时，它们也会到达 Code 标签页的会话。它们不会到达 Cowork 或 Chat 会话。Claude Desktop 从其自身的托管配置中读取网关 URL，并使用自己的流程登录，与[设置网关 URL](#set-the-gateway-url) 中的 `forceLoginMethod` 和 `forceLoginGatewayUrl` 键无关。

由启动进程传递的设置称为父设置。在任何具有管理员部署的托管来源的机器上，Claude Code 都会忽略父设置，除非[传递策略的来源](https://code.claude.com/docs/zh-CN/managed-settings.md#which-managed-source-claude-code-uses)设置了 `parentSettingsBehavior: "merge"`。

#### 哪些机器需要启用该选项

仅运行 Claude Desktop 的机器需要启用 `parentSettingsBehavior: "merge"` 选项。[`cli` 策略](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#choose-cli-or-code)下的 Code 标签页会话只能以[父设置](https://code.claude.com/docs/zh-CN/managed-settings.md#let-an-embedding-host-add-policy)的形式获取[出站允许列表](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#claude-desktop-overlay)，具体有两种形式：

* `WebFetch` 域规则，允许列出的主机，但不阻止其他主机
* 沙箱网络规则，在[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)运行的环境中限制 shell 命令

当 Claude Code 忽略父设置时，`cli` 策略下的 Code 标签页会话会失去这两类规则。Claude Desktop 仍会将模型列表和已禁用工具列表应用于嵌入式会话。网关仍会拒绝针对策略未授予的模型的推理请求。

插件市场允许列表也只能以父设置的形式到达嵌入式会话。当您在 Claude Desktop 的托管配置中关闭用户添加的插件市场时，Claude Desktop 2.16120.0 或更高版本会隐藏您的组织未配置的市场，并拒绝从这些市场安装。为阻止嵌入式会话加载已从这些市场安装的插件，它会以父设置的形式向这些会话发送 `strictKnownMarketplaces` 列表。如果不启用该选项，Claude Code 会忽略该列表，这些插件会继续加载。

在具有客户端托管设置的机器上，是否需要启用该选项取决于会话类型：

* **Cowork 会话，以及 [`cli` 策略](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#choose-cli-or-code)下的 Code 标签页会话**：启用该选项。对于通过 SSH 运行的 Code 标签页会话，请在远程主机上启用。
* **开发人员通过 `/login` 登录的会话**：每个会话都会从网关获取其策略，无需启用该选项。

由 [`policyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#policyhelper) 提供托管设置的机器群无法使用该选项：在这些机器群上，Claude Code 不会合并父设置。

#### 启用该选项

部署[设置网关 URL](#set-the-gateway-url) 中的托管设置片段，将其同步到任何优先级高于该文件的客户端来源，然后进行验证。

**1. 在托管设置文件中部署该选项**

[上方的片段](#set-the-gateway-url)已包含 `parentSettingsBehavior: "merge"`，因此您推送到机器的文件会带有该选项。

**2. 将片段同步到任何优先级高于该文件的来源**

Claude Code 只从[选定的来源](https://code.claude.com/docs/zh-CN/managed-settings.md#which-managed-source-claude-code-uses)读取 `parentSettingsBehavior`。向某个来源添加任何策略键都可能使该来源成为选定来源，因此在客户端来源中，请同步整个片段，而不仅仅是 `parentSettingsBehavior`。[客户端托管设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#client-side-managed-settings)介绍了通过组策略或配置描述文件传递策略的机器群。macOS 上的托管偏好设置 plist 或 Windows 上的 HKLM 策略优先级高于 `managed-settings.json` 文件，而网关自身的远程托管设置优先级高于这两者，因此在登录网关的机器上，还需在网关策略的 [`cli` 或 `code` 块](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#managed)中设置 `parentSettingsBehavior`。

**3. 检查选定的来源**

在仅运行 Claude Desktop 的机器上，调用 Agent SDK 的 [`resolveSettings()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#resolvesettings)，并读取其 `sources` 列表中 `managed` 条目上的 `policyOrigin`。该值指明选定的客户端来源：`plist`、`hklm` 或 `file`，即必须包含该片段的来源。

Cowork 和 Chat 会话不会获取网关策略，因此对它们而言，网关的块不是选定来源。

当策略的设置位于 `code` 下且满足 [Code 标签页的条件](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#apply-code-settings-in-the-code-tab)时，Code 标签页会话会获取网关策略。此时网关的 `code` 设置就是该会话的选定来源。

### 限制父设置

部署 `parentSettingsBehavior: "merge"` 后，任何启动 Claude Code 的宿主进程都可以提供父设置，不仅是 Claude Desktop，还包括 Agent SDK 应用程序或 IDE 扩展。

Claude Code 会根据一个限制性键的允许列表过滤父设置，但某些被允许的键可能授予访问权限而非限制访问。除非您设置了 `allowManaged*Only` 锁定，否则宿主提供的权限允许规则和沙箱允许列表仍然有效。无论哪种情况，您策略中的拒绝和询问规则都会保持有效；[它们会在任何允许规则之前进行评估](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)。

Claude Code 会以精简形式转发父进程提供的 [`sandbox.credentials`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-credentials) 条目：

* **`deny` 条目**：仅转发其 `path` 或 `name` 以及模式。
* **使用 [`mode: mask`](https://code.claude.com/docs/zh-CN/sandboxing#mask-credential-files) 的文件条目**：仅以哨兵形式转发，作为 `injectHosts` 为空列表的整文件掩码，因此在任何平台上，代理都不会针对父进程提供的条目将哨兵替换为真实值。所有结构化掩码字段也会被丢弃，因此父进程提供的提取模式无法取代其他来源为同一路径设置的更严格掩码。
* **使用 `mode: mask` 的 `envVars` 条目**：不转发。`deny` 是父通道通过 `envVars` 条目可以表达的唯一限制。
* **[`awsPairs` 和 `sigv4`](https://code.claude.com/docs/zh-CN/sandboxing#re-sign-aws-requests)**：仅以限制形式转发。对于 `sigv4`，只保留 `deny` 值，只要父进程定义了 `sigv4` 块，就会将全部三种请求形式 `streaming`、`presigned` 和 `sigv4a` 固定为 `deny`。`awsPairs` 中的配对绝不会以可重新签名的形式转发；指明某个常规 AWS 变量的配对会被替换为一个无效条目，该条目会继续抑制 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY` 和 `AWS_SESSION_TOKEN` 的自动配对。

#### 部署锁定

为了让父设置在过滤器支持的范围内尽可能接近纯限制性，请将全部五个 `allowManaged*Only` 锁定及其管控的允许列表添加到与合并选项相同的来源中：

```json theme={null}
{
  "forceLoginMethod": "gateway",
  "forceLoginGatewayUrl": "https://claude-gateway.internal.example.com",
  "parentSettingsBehavior": "merge",
  "allowManagedPermissionRulesOnly": true,
  "allowManagedMcpServersOnly": true,
  "allowManagedHooksOnly": true,
  "allowedMcpServers": [{ "serverUrl": "https://mcp.internal.example.com/*" }],
  "sandbox": {
    "network": {
      "allowManagedDomainsOnly": true,
      "allowedDomains": ["github.com", "*.npmjs.org"]
    },
    "filesystem": {
      "allowManagedReadPathsOnly": true,
      "denyRead": ["~/"],
      "allowRead": ["~/projects"]
    }
  }
}
```

如果您使用操作系统策略（例如 HKLM 注册表策略或托管偏好设置 plist），请将整个片段同时放入该策略和此文件中。默认情况下，该策略[对大多数键会取代该文件](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)。在 Windows 上，当 Claude Code 无法读取注册表时，它可以使用该文件。

还请将锁定、允许列表和合并选项同步到网关策略的 [`cli` 或 `code` 键](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#choose-cli-or-code)中。对于大多数键，已登录网关的客户端会优先使用网关的远程托管设置，而不是操作系统策略和该文件。请为不连接网关的客户端保留此文件的部署。

#### 跨来源的锁定行为

设置某个锁定不会限制其他锁定；每个键都记录在[设置参考](https://code.claude.com/docs/zh-CN/settings-reference.md#all-settings)中。

来自优先级低于胜出来源的管理员来源时，两个沙箱锁定仍然有效，`allowManagedPermissionRulesOnly` 仍会阻止父进程提供的允许规则和 `additionalDirectories`。在 Claude Code v2.1.273 或更高版本中，MCP 服务器锁定在来自优先级低于胜出来源的来源时也有效，并且在其开启期间，托管的 `allowedMcpServers` 列表来自设置了该列表的最高优先级管理员来源。

默认情况下，hook 锁定以及 `allowManagedPermissionRulesOnly` 对开发人员自身规则的作用需要由胜出来源设置；在 [Claude Code 如何组合托管来源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中所述的 `managedSourcesBehavior` 合并选项下，Claude Code 会对每个锁定应用任何来源所设置的最严格值。在 [`policyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#policyhelper) 机器群上，Claude Code 仅从帮助程序的输出中读取锁定。

请在锁定旁边包含您组织的允许列表：

* **网络域**：使用空的托管域列表进行锁定会阻止所有沙箱化的出站流量。
* **MCP 服务器**：只有当某个托管来源或父进程提供的设置包含 `allowedMcpServers` 列表时，该锁定才会阻止服务器。
* **读取路径**：`allowRead` 条目只会重新允许原本被拒绝的路径，例如被托管的 `denyRead` 或[默认隐藏的凭据](https://code.claude.com/docs/zh-CN/sandbox-reference.md#credentials-hidden-by-default)列表所拒绝的路径。

#### 锁定未覆盖的设置

即使设置了全部五个锁定，以下父进程提供的设置仍会通过过滤器：

* **`forceLoginOrgUUID`**：当 Claude Code 应用的托管设置未设置组织 UUID 时，Claude Code 会采用父进程提供的值。网关登录不检查此键。Claude Code 应用的托管设置中的组织 UUID 会阻止父进程的值，并成为 Claude Code 强制执行的组织 UUID。如果您的机器群固定了某个 Anthropic 组织，请参阅[哪个托管来源提供登录键](https://code.claude.com/docs/zh-CN/managed-settings.md#which-managed-source-supplies-login-keys)，了解应在何处设置 `forceLoginOrgUUID`。
* **`allowedMcpServers`**：当没有生效的管理员列表时，Claude Code 会采用父进程提供的允许列表。`allowManagedMcpServersOnly` 不会阻止它，因为该锁定会将胜出的列表作为托管值强制执行，在没有管理员来源提供列表时，这也包括父进程提供的列表。最高优先级管理员来源中的列表会阻止父进程的列表，并成为 Claude Code 强制执行的列表，因此请在那里、在锁定旁边设置 `allowedMcpServers`。在 v2.1.223 之前，任何管理员来源中这两个键之一的值都会阻止父进程的值。
* **`availableModels`**：当胜出的托管来源未设置模型列表时，Claude Code 会采用父进程提供的模型列表。如果您的机器群限制模型，请在胜出来源中设置 `availableModels`。
* **`allowedProviders`**：当胜出的托管来源未设置 API 提供商允许列表时，Claude Code 会采用父进程提供的该列表。如果您的机器群限制开发人员可以使用的 API 提供商，请在胜出来源中设置 `allowedProviders`。需要 Claude Code v2.1.285 或更高版本。
* **`strictKnownMarketplaces`**：当胜出的托管来源未设置插件市场允许列表时，Claude Code 会采用父进程提供的该列表。当 Claude Desktop 2.16120.0 或更高版本的托管配置关闭用户添加的插件市场时，它会发送该列表。如果您的机器群限制市场，请在胜出来源中设置 `strictKnownMarketplaces`。需要 Claude Code v2.1.282 或更高版本。
* **`blockedMarketplaces`**：父进程提供的市场拒绝列表会通过，并添加到托管来源设置的任何拒绝列表中，因为拒绝列表只会进一步增加限制。需要 Claude Code v2.1.282 或更高版本。
* **`strictPluginOnlyCustomization`**：无论设置了何种锁定，此键都会通过过滤器，并且它会让 Claude Code 忽略开发人员自己的自定义内容，包括保护性 hook。没有任何锁定能阻止它。

如果您将 `managedSourcesBehavior` 设置为 `"merge"`，请查看[每种键应用哪个来源的值](https://code.claude.com/docs/zh-CN/managed-settings.md#compose-every-managed-source)。

#### 父设置中的 hook 和 skill 键如何生效

您的应用程序在 Agent SDK 的 [`managedSettings`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#options) 选项中传递的键属于父设置。在管理员部署了托管设置的机器上，Claude Code 会忽略父设置，除非管理员[允许嵌入宿主添加策略](https://code.claude.com/docs/zh-CN/managed-settings.md#let-an-embedding-host-add-policy)。

如果您在 `managedSettings` 中传递 [`disableAllHooks: true`](https://code.claude.com/docs/zh-CN/settings-reference#disableallhooks)：

* **停止**：用户、项目和本地 hook，以及在 Agent frontmatter 或 SDK 的 [`settings` 选项](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#options)中声明的 hook。
* **继续运行**：您的应用程序的 [SDK hook 回调](https://code.claude.com/docs/zh-CN/agent-sdk/hooks.md)以及来自托管设置的管理员 hook。您的应用程序无法关闭管理员的 hook。

| 您传递的内容 | 结果 |
| :- | :- |
| `hooks`，或包含条目的 `allowedHttpHookUrls` 或 `httpHookAllowedEnvVars` | Claude Code 会忽略该键。请改用 SDK 的 `settings` 选项。 |
| `allowedHttpHookUrls: []` | 生效，除非管理员定义了 `hooks` 或启用了插件。不会运行任何 HTTP hook，但其他设置来源列出的 URL 除外。 |
| `httpHookAllowedEnvVars: []` | 生效，除非管理员定义了 `hooks` 或启用了插件。HTTP hook 标头只能包含其他设置来源列出的环境变量。 |
| [`disableSkillShellExecution: true`](https://code.claude.com/docs/zh-CN/settings-reference#disableskillshellexecution) | 生效。 |

在 `managedSettings` 中传递这些键需要 Claude Code v2.1.309 或更高版本，或 TypeScript Agent SDK v0.3.309 或更高版本。

### 连接 Claude Desktop

[Claude Desktop](https://code.claude.com/docs/zh-CN/desktop.md) 通过另一个 MDM 键连接到同一网关：在 Claude Desktop 的[托管配置](https://claude.com/docs/third-party/claude-desktop/configuration)中将 `bootstrapUrl` 设置为 `<listen.public_url>/user/bootstrap`，并通过 `desktop` 键让用户的策略启用该功能。[Claude Desktop 覆盖层](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#claude-desktop-overlay)介绍了这两部分。需要网关服务器上的 Claude Code 为 v2.1.203 或更高版本。连接后，Claude Desktop 会通过网关发送来自每个已启用标签页的模型请求。

Claude Desktop 通过网关的身份提供商、使用相同的浏览器 SSO 步骤让开发人员登录，然后从网关获取其配置。模型访问遵循与 CLI 相同的[按组规则](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#managed)。同时使用 CLI 和 Claude Desktop 的开发人员需要分别登录两者。

### CI 流水线和远程机器

请将 CI 作业直接配置为使用您的提供商，因为网关登录会运行一个必须由开发人员批准的浏览器设备流程。请将 `forceLoginMethod` 和 `forceLoginGatewayUrl` 部署到开发人员机器上，不要部署到 CI 运行器上。在托管设置中设置了这两个键的机器上，使用 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 进行身份验证的会话会[在启动时退出](https://code.claude.com/docs/zh-CN/errors.md#administrator-policy-requires-a-cloud-gateway-sign-in)。

开发人员登录后，之后启动并读取相同[已存储凭据](https://code.claude.com/docs/zh-CN/authentication.md#credential-management)的 Claude Code 会话都会使用网关会话，包括 `claude -p` 运行和 Agent SDK 会话。Claude Code 会对其中每一个应用[网关策略](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#managed)。凭据按操作系统账户和 `CLAUDE_CONFIG_DIR` 目录分别保存。

设备流程将轮询的 CLI 与进行批准的浏览器分离开来，因此没有显示器的远程开发机也能正常使用：开发人员通过 SSH 在远程机器上运行 `/login`，然后在笔记本电脑的浏览器中打开验证链接。

### 对开发人员强制执行的内容

以下控制措施适用于通过 `/login` 登录的会话。Claude Desktop 启动的嵌入式会话按照[向 Claude Desktop 会话传递策略](#deliver-policy-to-claude-desktop-sessions)中所述的方式获取策略，遥测一项说明了它们的导出数据发往何处。

* **模型访问**：针对策略未授予的模型的请求会返回 400，`/model` 选择器会被筛选为策略的 `availableModels` 允许列表。这也包括开发人员选择模型之前会话所使用的起始模型；请参阅[让会话以策略允许的模型启动](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#start-sessions-on-a-model-the-policy-allows)。
* **遥测目标**：在通过 `/login` 登录的会话中，CLI 会将其 OTLP/HTTP 导出数据发送到网关，而不是发送到本地设置的 `OTEL_EXPORTER_OTLP_ENDPOINT`，除非策略[将您的收集器指定为端点](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#export-directly-to-your-collector)。网关会将收到的导出数据中继到 [`telemetry.forward_to`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#telemetry) 中的目标。
  * 在 [Claude Desktop 启动](#connect-claude-desktop)的嵌入式会话中，CLI 会将其导出数据发送到已配置的 `OTEL_EXPORTER_OTLP_ENDPOINT`。只有当该端点指向网关本身时，CLI 才会在这些导出数据中附加网关会话令牌。
  * 如果某个信号没有配置目标，网关会接收并丢弃它。
  * 如果您已经在直接收集 Claude Code 遥测数据，请将您的收集器添加为 `forward_to` 目标，或者在策略中指定它以跳过中继。
* **凭据**：Claude Code 使用网关令牌对模型请求进行身份验证，而不是使用 [Anthropic 配置文件](https://code.claude.com/docs/zh-CN/authentication.md#anthropic-profiles-and-federation-credentials)或之前的 claude.ai 登录。对于已配置的 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 或 `apiKeyHelper` 凭据，或者之前 Claude Console 登录所保存的 API 密钥，请参阅 [Administrator policy requires a Cloud gateway sign-in](https://code.claude.com/docs/zh-CN/errors.md#administrator-policy-requires-a-cloud-gateway-sign-in)。
* **托管设置**：CLI 在启动时以[托管设置层级](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)应用策略。之后，它会在每小时一次的轮询中应用更改，但[仅在下次启动时生效的更改](https://code.claude.com/docs/zh-CN/server-managed-settings.md#fetch-and-caching-behavior)除外。
* **网关不可达时启动**：已登录的会话会在启动时以错误退出。
* **网关终止会话后启动**：有关以网关注销状态打开的启动，以及在网关返回 `401` 时退出的启动，请参阅[强制执行失败即关闭的启动](https://code.claude.com/docs/zh-CN/server-managed-settings.md#enforce-fail-closed-startup)。
* **取消配置**：如果 IdP 拒绝已禁用用户的下一次刷新，其会话会在 [`ttl_hours`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#session) 内过期。
* **注销**：`/logout` 会从开发人员的机器上删除网关凭据。
  * 当网关的发现文档在与网关 URL 相同的协议、主机和端口上公布了 `revocation_endpoint` 时，`/logout` 还会将存储的令牌发送到该端点，以便网关在其一侧终止会话。该请求为尽力而为，因此无论端点是否响应，开发人员机器上的注销都会完成。该撤销功能要求开发人员机器上的 Claude Code 为 v2.1.275 或更高版本。
  * `claude` 二进制文件中的网关服务器不公布任何撤销端点，因此从它注销只会终止开发人员机器上的会话。要在服务器端强制终止会话，请参阅 [JWT 密钥轮换](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#jwt-secret-rotation)。

### 组织可以看到的内容

组织的收集器会收到包含开发人员身份、token 数量和模型的使用遥测。网关不会记录或存储提示词或补全内容。是否收集更丰富的遥测数据（例如日志和追踪，其中可能包含提示词、响应、命令和文件路径）由组织[按目标自行选择](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#telemetry)。

## 可用性和限制

该表涵盖当开发人员通过网关连接时哪些 Claude Code 功能有效，以及网关服务器本身支持什么。

网关交付 CLI 发送给每个上游的 [`anthropic-beta`](https://platform.claude.com/docs/en/api/beta-headers) 值，因此操作员不维护 beta 允许列表。

| 功能 | 状态 | 注释 |
| - | - | - |
| 推理转发到 Amazon Bedrock、Claude Platform on AWS、Claude Models on Google Cloud (Anthropic managed)、Google Cloud 的 Agent Platform、Microsoft Foundry 和 Anthropic API | 可用 | 具有按上游模型转换和故障转移。在添加 [Amazon Bedrock Mantle](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#amazon-bedrock-mantle-endpoint)、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#claude-platform-on-aws) 或 [Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#claude-models-on-google-cloud-anthropic-managed) 上游之前，请检查网关的版本要求。 |
| 1M token 上下文窗口 | 可用 | Fable 模型、Sonnet 5 及更高版本、Haiku 5.5 以及 Opus 4.7 及更高版本默认使用 1M 窗口运行；请参阅[扩展上下文](https://code.claude.com/docs/zh-CN/model-config.md#extended-context)。Fable 和 Opus 模型的 1M 默认值需要开发人员机器上的 Claude Code v2.1.287 或更高版本 |
| 按 IdP 组的模型访问和托管设置 | 可用 | 模型访问在服务器端强制执行；托管设置按 IdP 组交付，由 CLI 在[托管设置层](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)应用 |
| Claude Desktop | 可用（需要选择加入） | 使用 [`desktop` 键](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#claude-desktop-overlay)让策略选择加入。需要网关服务器上的 Claude Code v2.1.203 或更高版本。 |
| 遥测扇出 (OTLP/HTTP) | 可用 | 按导出标识戳；protobuf 和 JSON 编码 |
| OIDC 身份提供商 | 可用 | 任何符合 OIDC 的 IdP。请参阅[身份提供商设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#identity-provider-setup)了解每个 IdP 的配置 |
| 按用户和按组支出限制 | 可用 | 请参阅[支出限制](https://code.claude.com/docs/zh-CN/claude-apps-gateway-spend-limits.md) |
| 服务器端网络搜索 | 不可用 | CLI 无法看到网关路由到哪个上游提供商，因此无法验证网络搜索支持并在网关会话上禁用 WebSearch |
| [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) | 不可用 | CLI 显示[提及网关的错误](https://code.claude.com/docs/zh-CN/errors.md#remote-control-requires-the-anthropic-api) |
| [`/design-sync`](https://code.claude.com/docs/zh-CN/commands#all-commands) | 不可用 | 它需要 claude.ai，而 CLI 在网关会话上不联系 claude.ai |
| 需要功能标志获取的功能，例如 `/import` 和 `claude import` | 不可用 | CLI 在网关会话上跳过标志获取。[需要功能标志获取的功能](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)列出了关闭的内容 |
| 标准提示缓存 | 可用 | 网关将 `cache_control` 断点转发到每个上游。[缓存位置](https://code.claude.com/docs/zh-CN/prompt-caching.md#where-the-cache-lives)涵盖 CLI 标记的块 |
| 1 小时缓存 TTL | 可用（需要选择加入） | CLI 在网关会话上默认使用 5 分钟 TTL。要请求 1 小时 TTL，请[在策略中](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#one-hour-prompt-cache)进行设置。仅当您的上游为网关提供的每个模型都提供 1 小时 TTL 时才设置此项，因为如果上游拒绝该 TTL，请求将失败 |
| 自动模式 | 可用 | 请参阅 [Bedrock、Agent Platform 或 Foundry 上的自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#enable-auto-mode-on-bedrock-agent-platform-or-foundry)，了解支持的模型以及其中部分模型在开发人员机器上所需的 Claude Code 版本。在 v2.1.207 之前，网关会话上的自动模式需要设置 `CLAUDE_CODE_ENABLE_AUTO_MODE=1`，可通过托管策略 `env` 块交付 |
| 自动模式服务器端检查 | 可用 | 网关会转发上游[在自动模式下检查操作](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)所需的内容 |
| 仅第一方优化，如全局缓存范围和令牌高效工具 | 不可用 | CLI 在网关会话上不启用它们；请参阅上面的 beta 标头注释 |
| OTLP/gRPC | 不支持 | 仅 OTLP over HTTP |
| SAML、LDAP 和其他非 OIDC 身份验证 | 不支持 | 仅 OIDC。如果需要，使用 OIDC 桥前置 |
| 多租户（多个 OIDC 发行者） | 不支持 | 每个网关一个发行者。运行单独的实例 |
| Windows 服务器 | 不支持 | 在 Linux 上部署。仅本地开发的 macOS |
| Helm chart | 不可用 | 网关作为标准无状态 Deployment 运行；请参阅[部署指南](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#kubernetes) |
| 管理员 UI | 仅支出限制 | 在[连接到网关](#connect-claude-desktop)的 Claude Desktop 4.23118.0 或更高版本中，[`admin.admin_groups`](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config#admin) 的成员可以管理支出限制。其他配置是 YAML 文件；重新部署以更改它 |

## 后续步骤

要超越快速入门的最小配置，接下来可以尝试以下内容：

* 扩展 `gateway.yaml` 超越最小配置，例如添加按组 RBAC、多上游故障转移或遥测目标。[配置参考](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md)涵盖每个选项。
* 从 Compose 迁移到 Kubernetes 或 Cloud Run 上的生产部署，正确设置您的 IdP，并审查安全模型。[部署和操作指南](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md)涵盖每个 IdP 的设置、容器镜像要求、健康探针和故障排除。
* 对个别开发人员或组设置支出上限。[支出限制](https://code.claude.com/docs/zh-CN/claude-apps-gateway-spend-limits.md)涵盖管理员 API 以及强制执行如何工作。
* 有关 AWS 上的完整工作示例，包括 ECS Fargate 或 EKS、Amazon RDS 和 Secrets Manager，请参阅[在 AWS 上部署](https://code.claude.com/docs/zh-CN/claude-apps-gateway-on-aws.md)。
* 有关 Google Cloud 的完整工作示例，包括 Cloud Run、Cloud SQL 和 Secret Manager，请参阅[在 Google Cloud 上部署](https://code.claude.com/docs/zh-CN/claude-apps-gateway-on-gcp.md)。
