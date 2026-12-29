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

# 自托管 Agent Proxy 的凭据

> 通过密钥引用将凭据值保留在自托管 Agent Proxy 一侧，并为代理赋予其自己的 AWS 或 Google Cloud 身份。

为[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 设置密钥引用和机密文件，并选择代理从何处读取每个值。要为代理赋予其自己的 AWS 或 Google Cloud 身份，请参阅[自托管 Agent Proxy 的云身份](#cloud-identity-for-the-self-hosted-agent-proxy)。

## 密钥引用

密钥引用是一种可选方式，用于将凭据的值保留在代理一侧，而不是保存在 claude.ai 中。claude.ai 中的凭据只包含 `secret:<id>`，其中 id 指向代理机密文件中的一个条目。代理从[该条目指定的来源](#value-sources-for-a-secrets-file-entry)读取值。它只会将该值添加到发往该条目 `allowed_hosts` 的请求中，并拒绝任何其他需要该值的请求。

在 VM 上，请在您自己的终端中于代理所在机器上写入每个 `file:` 值。您也可以将值保存在代理可读取的[云密钥管理器](#values-from-a-cloud-secret-manager)中。

在 Kubernetes 中，`file:` 和 `env:` 值来自 Secret：

* **`file:` 值**：来自以整个卷形式只读挂载的 Secret，因为 `subPath` 挂载不会更新
* **`env:` 值**：来自 `secretKeyRef`

要使 Secret 保持最新，请使用您自己的同步机制，代替[用于其他密钥管理器的 root 脚本](#other-secret-managers-through-a-root-script)。

## 使用密钥引用

要将凭据的值保留在代理一侧，请将其存储在那里，并在[机密文件](#secrets-file-entries)中为其添加一个条目。然后在 claude.ai 上输入该条目的 id 来代替值。

### 表单何时提供密钥引用

要在 claude.ai 上保存密钥引用，您需要使用[自定义连接器表单](https://claude.com/docs/claude-tag/admins/connections/custom)上的 **Use secret references from your self-hosted agent proxy** 复选框。

表单在以下条件下显示该复选框：

* 您拥有管理整个组织的权限。这比[保存引用](#where-a-secret-reference-works)所需的权限范围更广。
* 您正在向 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 添加凭据，或替换 bundle 凭据的密钥。
* 您组织的某个自托管环境拥有一个未被吊销且未过期的 [Agent Proxy 密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#issue-and-place-the-agent-proxy-key)。

> [!WARNING]
>
> 如果您看不到该复选框，请不要在值字段中输入 `secret:<id>`。在那里输入的文本会被保存为密钥本身。请检查是否存在 Agent Proxy 密钥，并请有权管理整个组织的人员保存该凭据。

### 设置示例密钥引用

以下步骤从 id 为 `example-api-token` 的条目向 `api.example.com` 发送 bearer 令牌。存储的值是完整的标头值，因此命令会在令牌前写入 `Bearer `。有关其他凭据类型，请参阅[每个密钥值包含的内容](#what-each-secret-value-holds)。

在 Kubernetes 命令中，将 `<context>` 和 `<namespace>` 替换为代理的集群上下文和命名空间。

要设置引用，请按以下步骤操作：

**1. 在 VM 上保存令牌脚本**

在 Kubernetes 中，请跳过此步骤。

在代理的 VM 上，将此脚本保存为 `/usr/local/sbin/save-agent-proxy-secret`，所有者为 root，权限模式为 755：

```bash theme={null}
#!/bin/bash
set -eu
umask 077
DIR=/etc/agent-proxy/secrets
[ -t 0 ] || { echo 'Run this in a terminal' >&2; exit 1; }
install -d -m 755 "$DIR"
read -rs -p 'Token: ' TOKEN
echo
[ -n "$TOKEN" ] || { echo 'No token entered' >&2; exit 1; }
TMP=$(mktemp -p "$DIR")
trap 'rm -f "$TMP"' EXIT
printf 'Bearer %s' "$TOKEN" > "$TMP"
chown agent-proxy:agent-proxy "$TMP"
mv "$TMP" "$DIR/example-api-token"
echo Saved
```

该脚本一步完成文件替换，因此代理只会读取到完整的值。

**2. 在代理一侧存储令牌**

仅在脚本或命令等待输入时，在您自己的终端中输入令牌。

> [tab] Linux VM
>
> 如果 `sudo -l` 列出了 `log_input`、`log_ttyin` 或 `LOG_INPUT`，则 `sudo` 可能会记录令牌。在这种情况下，请不使用 `sudo` 以 root 身份登录，并且不使用 `sudo` 运行脚本。
>
> 在代理的 VM 上运行脚本，粘贴令牌，并检查它是否输出 `Saved`：
>
> ```bash theme={null}
> sudo /usr/local/sbin/save-agent-proxy-secret
> ```

> [tab] Kubernetes
>
> 在您自己的 Bash 终端中，创建一个仅包含该值的 Secret，并在命令等待时粘贴令牌：
>
> ```bash theme={null}
> read -rs TOKEN && [ -n "$TOKEN" ] && printf 'Bearer %s' "$TOKEN" | kubectl --context '<context>' -n '<namespace>' create secret generic example-api-token --from-file=example-api-token=/dev/stdin; unset TOKEN
> ```
>
> 该命令会输出 `secret/example-api-token created`。

**3. 写入机密文件**

将条目保存为 `secrets.yaml`。该条目指明值所在的位置以及它可以发送到的主机。

> [tab] Linux VM
>
> 该条目指向脚本写入的文件：
>
> ```yaml theme={null}
> example-api-token:
>   material: file:/etc/agent-proxy/secrets/example-api-token
>   allowed_hosts: [api.example.com]
> ```
>
> 在代理的 VM 上安装该文件，使代理的账户可以读取但不能修改它：
>
> ```bash theme={null}
> sudo install -m 640 -o root -g agent-proxy secrets.yaml /etc/agent-proxy/secrets.yaml
> ```

> [tab] Kubernetes
>
> 该条目指向 Pod 挂载 Secret 的路径：
>
> ```yaml theme={null}
> example-api-token:
>   material: file:/etc/agent-proxy-secrets/example-api-token
>   allowed_hosts: [api.example.com]
> ```
>
> 在包含该文件的文件夹中，将其放入 ConfigMap：
>
> ```bash theme={null}
> kubectl --context '<context>' -n '<namespace>' create configmap agent-proxy-secrets-file --from-file=secrets.yaml
> ```

**4. 让代理指向该文件并重启代理**

如果文件无法解析，代理将不会启动，而[长时间中断](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)可能会终止正在运行的 runner。重启后请立即检查代理是否已启动。

> [tab] Linux VM
>
> 在代理的 VM 上，为代理的 unit（即其 systemd 服务文件）打开一个 drop-in 文件：
>
> ```bash theme={null}
> sudo systemctl edit agent-proxy
> ```
>
> 添加以下行并保存：
>
> ```ini theme={null}
> [Service]
> Environment=SELF_HOSTED_AGENT_PROXY_SECRETS_FILE=/etc/agent-proxy/secrets.yaml
> ```
>
> 在代理的 VM 上重启代理：
>
> ```bash theme={null}
> sudo systemctl restart agent-proxy
> ```

> [tab] Kubernetes
>
> 如果 Pod 已经设置了 `fsGroup`，请保留它。否则，请使用一个只有代理用户所在的组。
>
> 将以下设置添加到代理的 Pod spec 中您的容器名称下，并发布更改后的 Pod spec：
>
> ```yaml theme={null}
> spec:
>   securityContext:
>     fsGroup: <proxy-group-id>
>   containers:
>     - name: agent-proxy
>       env:
>         - name: SELF_HOSTED_AGENT_PROXY_SECRETS_FILE
>           value: /etc/agent-proxy-config/secrets.yaml
>       volumeMounts:
>         - name: secrets-file
>           mountPath: /etc/agent-proxy-config
>           readOnly: true
>         - name: secret-values
>           mountPath: /etc/agent-proxy-secrets
>           readOnly: true
>   volumes:
>     - name: secrets-file
>       configMap:
>         name: agent-proxy-secrets-file
>     - name: secret-values
>       projected:
>         defaultMode: 0440
>         sources:
>           - secret:
>               name: example-api-token
> ```
>
> 对于每个额外的 Secret，请在 `sources` 下再添加一项。

**5. 检查代理是否已启动**

检查 [`/readyz`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting#health-checks-for-the-agent-proxy) 是否返回 200。在 Kubernetes 中，请先[等待发布完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。如果代理未启动，请在其日志中查找 `secret config:` 行，修复该文件，然后重启代理。

**6. 向 bundle 添加自定义连接器**

前往 [**Organization settings > Claude Tag**](https://claude.ai/admin-settings/claude-tag)，打开一个[适用于您 runner 会话](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#which-sessions-get-bundle-credentials)的 bundle。在 **What's in it** 下，点击 **Add**，选择 **Connector**，然后选择 **Custom connector**。

将 **Credential type** 设置为 **Bearer**，并确保已选中 **Use secret references from your self-hosted agent proxy** 复选框。

**7. 在连接器中保存引用**

保留 `Authorization` 作为标头名称，并在 **Secret reference** 列中输入 `example-api-token`。表单会保存 `secret:example-api-token`。

在 **Allowed websites** 字段中输入 `api.example.com`。该主机必须同时位于该字段和条目的 `allowed_hosts` 中。

**8. 从会话中测试引用**

将 `<path>` 替换为 `api.example.com` 上一个只读路径，该路径在没有令牌时返回 401。

在您的某个 runner 上启动一个新会话，并向其发送以下提示词：

```text wrap theme={null}
运行 curl -sS -o /dev/null -w '%{http_code}\n' https://api.example.com/<path> 并告诉我它输出了什么。
```

返回 200 表示令牌有效。如果返回 401，请检查存储的值、其 `Bearer ` 前缀以及 **Allowed websites** 字段。如果返回 403 或 502，请参阅[如果 Agent Proxy 设置失败](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#if-agent-proxy-setup-fails)。

之后要添加或修复条目，请安装新文件或替换 ConfigMap，然后重启代理。在 Kubernetes 中，请对其 Deployment 使用 `kubectl rollout restart` 重启代理，并[等待发布完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。

### 轮换密钥引用的令牌

要轮换示例令牌，请按照[设置步骤](#set-up-an-example-secret-reference)存储新值，并重复会话测试。然后吊销旧令牌并再次测试。在 Kubernetes 中，向创建 Secret 的命令添加 `--dry-run=client -o yaml`，并使用相同的上下文和命名空间，将其输出通过管道传给 `kubectl replace -f -`。请将这些标志和管道放在 `; unset TOKEN` 之前。

在第一次测试之前，请确保代理使用的是新值：

* **`file:` 值**：代理无需重启即可获取新值。在 Pod 中，文件会在一段延迟后才更改，延迟可能超过一分钟，因此请先检查文件的时间。在吊销旧令牌之前，请在代理的容器中运行 `ls -lL /etc/agent-proxy-secrets/example-api-token`。
* **`env:` 值或已更改的机密文件**：重启代理。
* **[云密钥管理器](#values-from-a-cloud-secret-manager)中的值**：等待 5 分钟。

### 谁可以发送机密文件条目

有权编辑组织设置中已保存凭据的人员，可以让任意引用指向任意条目。该人员可以使条目的密钥被发送（例如在 bearer 标头中）到其 `allowed_hosts` 中的每个主机。机密文件不会标记每个条目包含的是哪种密钥。

> [!WARNING]
>
> 请为每个条目设置其所需的最小主机列表。覆盖整个 AWS 的通配符也会覆盖由其他 AWS 客户运行的端点，例如他们的 API Gateway 或 S3 网站主机。确切的主机也可能是共享的，例如 `storage.googleapis.com`，任何人都可以在其上拥有存储桶。因此，文件中只应保留您愿意交给所有可编辑凭据人员的密钥。

## 密钥引用在何处有效

密钥引用仅在某些字段和会话中有效，并且您需要特定权限才能保存引用：

* **字段**：bearer 标头值、basic 密码、OAuth 2.0 客户端凭据的客户端密钥或私钥，或 OAuth 2.0 JWT bearer 私钥。引用也适用于 AWS SigV4 秘密访问密钥，以及 Google Cloud 服务账号密钥和随其保存的任何附加标头值。
* **其他字段和其他类型的引用**：保存凭据时，Anthropic 会拒绝任何其他字段中的引用，以及任何其他类型的引用，例如 `file:<path>`。
* **OAuth 2.0 客户端凭据**：如果凭据的客户端密钥或私钥是引用，同时又带有附加标头，表单将不会保存该凭据。带有 resource 或附加参数的凭据可以保存，但使用它的每个请求都会被拒绝。
* **谁可以保存**：拥有全组织范围内管理 [Claude Tag](https://claude.com/docs/claude-tag/overview)（即 Slack 集成）权限的人员。仅拥有某一个 Slack 频道的权限是不够的。关于谁能看到引用复选框，请参阅[表单何时提供密钥引用](#when-the-form-offers-secret-references)。
* **哪些会话**：引用仅适用于通过自托管 Agent Proxy 的会话。

## 机密文件条目

机密文件是 Agent Proxy 所在机器上的一个 YAML 文件。在 VM 上，将机密文件的权限模式设为 640、所有者设为 `root:agent-proxy`，使代理的账户可以读取但不能修改它。将 `SELF_HOSTED_AGENT_PROXY_SECRETS_FILE` 环境变量设置为其路径。每个条目都有一个最多 256 个字符的 id，由字母、数字、`.`、`_` 和 `-` 组成。

此条目将文件中的 API 令牌发送到 `api.example.com`：

```yaml theme={null}
example-api-token:
  material: file:/etc/agent-proxy/secrets/example-api-token
  allowed_hosts: [api.example.com]
```

### 机密文件条目允许的主机

以下规则限制 Agent Proxy 将密钥发送到何处：

* **`allowed_hosts`**：必需。每一项都是至少包含一个点的确切主机，或者是 `*.` 加上一个您控制的、至少包含两个标签的域名。单独的 `*` 会被拒绝，某些共享域名上的通配符也会被拒绝。不要在任何人都可以注册名称的域名上使用通配符。决定密钥可以发往何处的是此列表，而不是凭据的主机。
* **Anthropic 的主机**：请将其排除在 `allowed_hosts` 之外，否则密钥或代理创建的 Google Cloud ID 令牌可能会到达 Anthropic。
* **仅限 TLS**：通过纯 HTTP 携带已保存凭据的请求会被以 HTTP 403 拒绝，并且不会向主机发送任何内容。`allowed_hosts` 不限制端口。

如[谁可以发送机密文件条目](#who-can-send-a-secrets-file-entry)所述，请为每个条目设置其所需的最小 `allowed_hosts`。要对使用 AWS 或 Google Cloud 密钥进行的 S3 和 Cloud Storage 复制添加尽力而为的阻止，请启用 [`storage` 类型的阻止](#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)。

### 机密文件条目的值来源

以下规则涵盖条目的 `material` 字段以及 Agent Proxy 读取机密文件的方式：

* **`material`**：值的来源：`file:<path>`、`env:<NAME>`，在 AWS 上为 `aws-secretsmanager:<arn-or-name>`，在 Google Cloud 上为 `gcp-secretmanager:projects/<project>/secrets/<secret>/versions/<version>`。不要写 `inline:`，它会将值放入文件中。`file:` 值在每次请求时读取，因此更改无需重启即可生效。`env:` 值在启动时读取。
* **VM 上的 `env:`**：不要将密钥值放在 unit 的 `Environment=` 行中。请使用 `file:` material，或者使用所有者为 root、权限模式为 600 的 `EnvironmentFile=`。在该文件中，systemd 可能会更改包含反斜杠或引号的值，因此 `env:` 仅用于简单的令牌。
* **读取**：代理仅在启动时读取机密文件，如果文件无法解析则不会启动。对于每个需要某个值的请求，如果该值无法读取、为空或包含控制字符，代理会以 HTTP 502 拒绝该请求。

## 每个密钥值包含的内容

请按照每种凭据类型所需的格式存储每个密钥值，因为 Agent Proxy 会移除末尾的换行符，并按存储的原样读取其余内容：

* **Bearer**：完整的标头值，包括其前缀，例如 `Bearer ` 加上令牌。
* **Basic**：仅密码。用户名以纯文本形式在表单中输入，不能为空，也不能包含冒号或控制字符。代理用冒号连接两者并发送 `Authorization: Basic`。
* **OAuth 2.0 客户端凭据**：客户端密钥。对于客户端密钥或任何私钥（包括 JWT bearer），该 id 的 `allowed_hosts` 必须同时列出令牌 URL 的主机以及该凭据使用的每个主机。如果缺少任一项，代理会拒绝该请求。
* **私钥**：对于客户端凭据或 JWT bearer，为未加密密钥的 PEM 文本，经 base64 编码且不含换行。在 Linux 上使用 `base64 -w0 <key-file>`，在 macOS 上使用 `base64 -i <key-file>`。请使用 2048 到 4096 位、PKCS #1 或 PKCS #8 格式的 RSA 密钥。客户端凭据还接受 SEC 1 或 PKCS #8 格式、基于 P-256、P-384 或 P-521 的 EC 密钥。
* **AWS SigV4**：整个凭据，作为一行 JSON，包含 `access_key_id` 和 `secret_access_key`，如有会话令牌还需包含 `session_token`。对于包含引用的 SigV4 凭据，请将任何会话令牌放在此 JSON 中，因为该凭据本身不保存会话令牌。
* **Google Cloud 服务账号密钥**：密钥文件，以单行的 JSON 或 base64 形式存储。该条目的 `allowed_hosts` 必须列出 `oauth2.googleapis.com` 以及令牌发往的主机，例如位于 Identity-Aware Proxy (IAP) 之后的主机，代理会使用该密钥为这些主机创建 ID 令牌。

### 输入并检查每个密钥值

请亲自输入每个值，不要在命令行或聊天中输入。任何长于简短令牌的值（例如私钥的 base64 文本），请通过文件或标准输入上的管道传入。终端会截断键入或粘贴的行，在 Linux 上为 4,095 个字符，在 macOS 上为 1,024 个字符。

请以代理账户的身份通过大小检查每个值，对于私钥则使用 `base64 -d <file> | openssl pkey -noout -passin pass:` 检查，不要将其打印出来。

## 来自云密钥管理器的值

在 AWS 或 Google Cloud 上，Agent Proxy 会自行从 [AWS Secrets Manager](#aws-secrets-manager-references) 或 [Google Cloud Secret Manager](#google-cloud-secret-manager-references) 读取值。对于任何其他密钥管理器，请[使用 root 脚本将每个密钥复制到文件中](#other-secret-managers-through-a-root-script)。

### AWS Secrets Manager 引用

在 AWS 上，Agent Proxy 会自行读取 AWS Secrets Manager，具有以下要求和限制：

* **`material` 值**：`aws-secretsmanager:<arn-or-name>`，使用密钥的 ARN，或其在 `AWS_REGION` 变量所设置区域中的名称。添加 `#<key>` 可发送包含 JSON 对象的密钥中的某一个字符串字段。
* **身份**：在 VM 上为实例配置文件，除非[另一个来源](#where-the-agent-proxy-finds-its-aws-identity)提供了身份。在 Kubernetes 中，请通过 EKS Pod Identity 或服务账号的 IAM 角色 (IRSA) [为代理的 Pod 赋予其自己的 IAM 角色](#where-the-agent-proxy-finds-its-aws-identity)。该身份需要仅针对这些密钥的 `secretsmanager:GetSecretValue` 权限，以及针对客户托管密钥的 `kms:Decrypt` 权限。VM 上的任何进程都可以使用该身份，因此对于 `aws-secretsmanager:` material，请不要授予其任何其他权限。
* **存在 `identity: aws_credentials` 条目时**：会话的调用使用读取这些密钥的同一身份。请应用 [AWS 限制](#limit-aws-permissions-for-session-calls)，并将 [Secrets Manager 及其他有风险的主机](#hosts-to-keep-out-of-a-cloud-identity-entry)排除在该条目之外。
* **网络**：到该区域 Secrets Manager 端点的出站 443，或其 VPC 端点。
* **缓存**：代理会将每个值重用 5 分钟，因此已轮换或已吊销的值最多可能继续使用 5 分钟。

### Google Cloud Secret Manager 引用

在 Google Cloud 上，Agent Proxy 以其自己的 Google Cloud 身份读取 Secret Manager，具有以下要求和限制：

* **`material` 值**：`gcp-secretmanager:projects/<project>/secrets/<secret>/versions/<version>`，其中版本为数字或别名，例如 `latest`。如果此值省略了版本，代理将不会启动。
* **身份**：在 VM 上为附加的服务账号，除非[凭据文件](#google-cloud-identity-for-the-agent-proxy)指定了其他账号。在 Kubernetes 中，请[设置 Workload Identity](#google-cloud-identity-for-the-agent-proxy)，使代理以其 Kubernetes 服务账号的身份读取密钥。仅针对这些密钥向该身份授予 Secret Manager Secret Accessor 角色，并为 VM 赋予 `cloud-platform` 作用域。VM 上的任何进程都可以使用该身份，因此对于 `gcp-secretmanager:` material，请不要授予其任何其他权限。
* **Workload Identity**：在 Kubernetes 中，请检查在共享该工作负载身份池的任何集群中，没有其他任何东西可以以该命名空间和服务账号的身份运行。
* **存在 `identity: gcp_access_token` 条目时**：会话的调用使用读取这些密钥的同一身份。请应用 [Google Cloud 限制](#limit-google-cloud-roles-for-session-calls)，并将 [Secret Manager 及其他有风险的主机](#hosts-to-keep-out-of-a-cloud-identity-entry)排除在该条目之外。
* **网络**：到 `secretmanager.googleapis.com` 的出站 443，可通过 Private Google Access 使用。
* **缓存**：代理会将每个值重用 5 分钟，因此 `latest` 背后的新版本会在 5 分钟内生效，已停用的版本会在 5 分钟内停止使用。

### 通过 root 脚本使用其他密钥管理器

对于 AWS Secrets Manager 或 Google Cloud Secret Manager 以外的密钥管理器，请编写一个 root 脚本，将每个密钥复制到文件中。在机密文件中使用 `file:` 指定每个文件。

该脚本必须满足以下要求：

* **访问**：它以 VM 自身的身份登录，该身份只能读取这些密钥。VM 上的任何进程都可以使用该身份，因此请不要授予其任何其他权限。
* **文件**：它将每个值写入 `/run/agent-proxy-secrets/<id>`，权限模式为 600，所有者为代理的账户，所在目录的权限模式为 755、所有者为 `root:root`。它在该目录中写入一个在 `umask 077` 下创建的临时文件，然后将其移动到位。它不记录值。
* **已吊销的密钥**：对于表示"稍后重试"的失败（例如超时），它保留上一个文件。对于任何其他失败（例如密钥已删除或已停用），它会删除该文件，使已吊销的密钥不再被发送。
* **服务**：它的所有者为 root，并从其自己的 root 服务运行：在开机时于代理启动之前运行，之后按定时器运行。不要从代理的 unit 中运行它。已轮换掉或已吊销的值最多可能继续使用一个间隔周期；如果获取因表示"稍后重试"的原因持续失败，使用时间还会更长。

## 拒绝来自组织设置的密钥

要拒绝保存在组织设置中的密钥，请在代理的环境中将 `SELF_HOSTED_AGENT_PROXY_ACCEPT_INLINE_SECRETS` 设置为 `false`。默认情况下，代理接受 Anthropic 根据组织设置中已保存凭据发送的密钥和令牌。设置为 `false` 后，代理会告知 Anthropic，随后 Anthropic 会拒绝通过该代理的、需要以下任一项的每个请求：

* 保存在组织设置中的密钥
* bundle 中的规则添加的标头值
* 用于 OAuth 登录的令牌
* 由已保存的私钥或服务账号密钥生成的令牌

代理本身也会拒绝发送给它的任何此类值，但仍会获取[它所保留的 Anthropic 令牌](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#how-runners-register-through-the-agent-proxy)，即 Anthropic API 直接接受的 runner 令牌和会话令牌。使用指向机密文件的密钥引用的凭据仍然有效。

当该设置为 `false` 时，Anthropic 仍会存储您在组织设置中保存的内容。默认情况下，[检查](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#request-details-in-each-check)仍会携带您会话自身请求中包含的值，例如 cookie、`Authorization` 以外标头中的 API 密钥，以及查询字符串中的令牌。

## 自托管 Agent Proxy 的云身份

您可以为[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 赋予其自己的 AWS 或 Google Cloud 身份，并在代理[机密文件](#secrets-file-entries)的条目中使用该身份。

> [!WARNING]
>
> 默认情况下，会话可以在代理的机密文件条目列出的主机上，进行代理云身份有权进行的调用，包括写入操作和密钥读取。在添加该条目之前，请应用 [AWS](#limit-aws-permissions-for-session-calls) 或 [Google Cloud](#limit-google-cloud-roles-for-session-calls) 限制，包括以下各项：
>
> * **角色**：不要授予 Owner、Editor 或管理员级别的角色或策略，也不要授予管理 IAM 的权限。
> * **计算**：在托管代理、runner 或[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)的任何账户或项目中，不要授予更改 VM、读取磁盘或部署或运行代码的权限。同样的限制也适用于拥有代理云身份或密钥的账户或项目。
> * **密钥**：仅授予对代理所读取密钥的读取权限，不授予其他密钥的读取权限，并将[密钥存储及其他有风险的主机](#hosts-to-keep-out-of-a-cloud-identity-entry)排除在该条目之外。
> * **阻止**：将 `SELF_HOSTED_AGENT_PROXY_BLOCK_DANGEROUS_CLOUD_CALLS` 环境变量设置为 `all`；如果会话需要 `all` 所阻止的调用，则设置为类型列表。[这些阻止](#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)默认关闭且为尽力而为，因此请依赖身份的权限作为限制。

## 代理自己的 AWS 身份

在 AWS 上，要让 Agent Proxy 以其 AWS 身份对会话的请求进行签名，请在机密文件条目中设置 `identity: aws_credentials`，以代替其 `material` 字段。当组织设置中保存的凭据使用代理的 AWS 身份时，代理随后会以该身份对请求进行签名。

代理仅为该条目的 `allowed_hosts` 签名，这些主机必须是确切主机，并且机密文件中只能包含一个此类条目。在 Kubernetes 中，请在添加此条目之前[为代理的 Pod 赋予其自己的 IAM 角色](#where-the-agent-proxy-finds-its-aws-identity)。

### 为 AWS 身份条目保存凭据

添加或更改条目后，请重启代理。然后按照[示例步骤](#set-up-an-example-secret-reference)并在[相同条件](#when-the-form-offers-secret-references)下，向 bundle 添加一个新的自定义连接器。填写以下字段，然后点击 **Connect**：

* **Credential type**：列表中 **Self-hosted agent proxy** 组下的 **AWS attached IAM role**
* **Allowed websites**：该条目的主机

### Agent Proxy 在何处找到其 AWS 身份

Agent Proxy 在使用 [`aws-secretsmanager:` material](#aws-secrets-manager-references) 或 `identity: aws_credentials` 条目时需要 AWS 身份，并以与 AWS SDK 相同的方式查找它。其来源包括 EKS Pod Identity、其服务账号的 IAM 角色、ECS 任务角色、EC2 实例配置文件，或为其设置的 `AWS_*` 环境变量。不要为代理的账户使用某个人的登录信息或某个人的访问密钥。

代理会拒绝使用 IAM Identity Center、`aws login` 或 `credential_process` 的配置文件。在 Kubernetes 中，请通过 EKS Pod Identity 或服务账号的 IAM 角色 (IRSA) 为代理的 Pod 赋予其自己的 IAM 角色。如果 Pod 没有自己的角色或其他 AWS 凭据，并且可以访问实例元数据，则代理会使用节点的角色。

### 限制会话调用的 AWS 权限

对于会话的调用，仅向代理的 AWS 身份授予调用所需的权限，并遵守以下限制：

* **计算**：不要授予[保护 Agent Proxy VM 及其磁盘](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#protect-the-agent-proxy-vm-and-its-disk)中排除的权限。在拥有代理、其身份、其密钥、runner 或[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)的任何账户中，不要允许它管理 VM 或部署或运行代码。
* **策略和角色**：不要授予管理员级别的策略（例如 `AdministratorAccess`）或 CloudFormation 操作。不要针对代理的角色、编排器的角色，或任何可以读取代理密钥或代理、runner、编排器磁盘的角色授予 `iam:PassRole`。不要允许它代入这些角色中的任何一个，或更改在这些角色下运行的代码。
* **共享**：不要允许它设置资源策略或对象 ACL、共享资源、导出数据，或更改或绕过 S3 Object Lock 保留和法定保留设置。
* **数据**：在条目中列出每个存储桶自己的 S3 主机，按存储桶和前缀授予 S3 访问权限，并保持 S3 Block Public Access 开启。[Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 的[路径限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#hosts-that-sessions-reach-through-the-agent-proxy)不会检查复制操作读取的对象或批量删除操作移除的对象。要拒绝 S3 复制和批量删除，请启用 [`storage` 类型的阻止](#types-of-cloud-call-the-agent-proxy-can-block)。

Amazon ECR、AWS CodeArtifact 和 Amazon S3 的只读策略可能包含返回令牌的调用。此类令牌在过期之前可在代理之外使用，最长可达 12 小时。除非会话需要这些调用，否则请从身份的策略中省略它们。[`credentials` 类型的阻止](#types-of-cloud-call-the-agent-proxy-can-block)涵盖 ECR、CodeArtifact、S3 Access Grants 和 S3 Express 的令牌调用。

## Agent Proxy 的 Google Cloud 身份

当您的机密文件[读取 Google Cloud Secret Manager](#google-cloud-secret-manager-references) 或向会话的请求[添加 Google Cloud 令牌](#google-cloud-tokens-from-the-proxy%E2%80%99s-identity)时，Agent Proxy 需要 Google Cloud 身份。否则，请跳过本节。

请为代理提供一个服务账号，而不是某个人的登录信息。它以与 Google Cloud 的 Application Default Credentials 相同的方式查找该账号：

* **在 Google Cloud VM 上或 GKE 中**：除非设置了 `GOOGLE_APPLICATION_CREDENTIALS` 环境变量，否则代理使用 VM 附加的服务账号，或者在使用 Workload Identity 时使用 Kubernetes 服务账号的身份。它从元数据服务器获取其中之一。在 GKE 中，请为代理的 Kubernetes 服务账号设置 Workload Identity，因为如果没有它，代理可能会使用节点的服务账号。
* **来自凭据文件**：将 `GOOGLE_APPLICATION_CREDENTIALS` 环境变量设置为文件路径，例如在 Google Cloud 之外的机器上。即使文件有误，代理也会启动，因此请发送一个测试请求。
* **网络**：代理通过纯 HTTP 访问元数据服务器。通过 HTTPS，它访问 `secretmanager.googleapis.com` 以及其凭据文件指定的令牌主机，例如 `oauth2.googleapis.com`、`sts.googleapis.com` 和 `iamcredentials.googleapis.com`。这些调用可通过 Private Google Access 使用。

凭据文件可以是服务账号密钥、Workload Identity Federation，或来源为前两者之一的服务账号模拟。对于联合身份，令牌必须来自文件，或来自环回或链路本地 IP 地址上的 URL。代理会拒绝 AWS、可执行文件和证书来源。

使用联合身份的 ID 令牌需要文件中包含 `service_account_impersonation_url`。对于模拟，或对于使用联合身份的 ID 令牌，来源凭据或联合主体需要在该服务账号上拥有 Service Account Token Creator 角色。

## 来自代理身份的 Google Cloud 令牌

要向会话的请求添加 Google Cloud 令牌，请在机密文件条目中设置 `identity: gcp_access_token` 或 `identity: gcp_id_token`，以代替其 `material` 字段。

存在此类条目时，Agent Proxy 会以其自己的 Google Cloud 身份创建令牌，并将其添加到发往该条目主机的请求中。机密文件中每种类型只能包含一个条目。

此示例中每种类型各有一个条目：

```yaml theme={null}
gcp-access:
  identity: gcp_access_token
  allowed_hosts: [storage.googleapis.com, bigquery.googleapis.com]
  scopes: [https://www.googleapis.com/auth/cloud-platform]
gcp-id:
  identity: gcp_id_token
  allowed_hosts: [example.com]
```

在 `gcp_access_token` 条目中，`scopes` 字段限制请求可以申请的作用域。要限制令牌能做什么，请依赖[身份的角色](#limit-google-cloud-roles-for-session-calls)，而不是 `scopes`。在 `gcp_id_token` 条目中，`audiences` 字段可以为每个允许的主机指定该主机令牌唯一可用的受众。如果未列出任何受众，则受众必须是该主机自己的 URL。

请按类型限制每个条目的主机：

* **`gcp_access_token`**：只列出 Google 的 API 主机，因为代理会拒绝对其他主机的调用。位于您自己 DNS 名称下的 Private Service Connect 端点不属于 Google API 主机。
* **`gcp_id_token`**：将 Google 的 API 主机排除在 `allowed_hosts` 之外，因为大多数针对危险云调用的阻止不涵盖该条目。

### 为 Google Cloud 令牌条目保存凭据

添加或更改条目后，请重启代理。然后按照[示例步骤](#set-up-an-example-secret-reference)并在[相同条件](#when-the-form-offers-secret-references)下，向 bundle 添加一个新的自定义连接器。在 **Allowed websites** 字段中输入该条目的主机。

将 **Credential type** 设置为与条目 `identity` 值对应的类型，位于列表的 **Self-hosted agent proxy** 组中。填写该类型的字段，然后点击 **Connect**：

* **`gcp_access_token`**：选择 **GCP workload identity access token**。如果条目列出了 `scopes`，请在 **OAuth scopes (optional)** 中仅输入该列表中的作用域。仅当条目允许默认作用域 `https://www.googleapis.com/auth/cloud-platform` 时，才将该字段留空。
* **`gcp_id_token`**：选择 **GCP workload identity IAP**。在 **Audience** 中输入您的服务所期望的受众，或将该字段留空以使用第一个主机的 URL。每个主机都会获得此受众。对于 URL 与该受众不同或已列出受众的每个主机，请在条目的 `audiences` 字段中列出该受众。

### 限制会话调用的 Google Cloud 角色

对于会话的调用，仅向代理的 Google Cloud 身份授予调用所需的权限，并遵守以下限制：

* **身份**：不要允许它以自身、[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)，或任何有权访问代理密钥或代理、runner、编排器磁盘的身份运行代码或命令。不要允许它模拟这些身份。
* **项目**：在拥有代理、其服务账号、其密钥、runner 或编排器的项目中，不要允许它部署代码。对于任何项目中的模型调用，请使用带有 `aiplatform.endpoints.predict` 的自定义角色，因为 `roles/aiplatform.user` 还可以运行训练作业。
* **角色**：不要在其自身、编排器的服务账号，或它们所在的项目、文件夹或组织上授予它 Service Account User 或 Service Account Token Creator。不要授予 Owner、Editor，或任何可授予角色或创建服务账号密钥的角色。保留[凭据文件](#google-cloud-identity-for-the-agent-proxy)的联合身份或模拟所需的 Token Creator 授权。不要允许会话使用拥有该授权的联合主体或来源凭据。
* **数据**：按存储桶或数据集授予访问权限，不使用管理员角色。要让会话运行 BigQuery 查询，还需在某个项目上授予 BigQuery Job User。对会话可以写入的存储桶，开启统一存储桶级访问和禁止公开访问。

[bundle 的方法和路径限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#hosts-that-sessions-reach-through-the-agent-proxy)仅检查请求所显示的内容，因此批量或复制请求可能会作用于该身份可以访问的其他对象。要拒绝批量请求，请至少启用一种[阻止类型](#types-of-cloud-call-the-agent-proxy-can-block)。`storage` 类型还涵盖部分 Cloud Storage 复制。

不要向代理的 Google Cloud 身份授予[保护 Agent Proxy VM 及其磁盘](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#protect-the-agent-proxy-vm-and-its-disk)中排除的权限，例如读取磁盘。请检查每个层级的角色，从每个 VM 的磁盘和服务账号一直到组织。也要检查只读角色，因为其中一些包含对磁盘的读取权限。

## 阻止来自代理身份的危险云调用

要对可能暴露密钥、云凭据或代理所在机器的会话调用添加尽力而为的阻止，请设置 `SELF_HOSTED_AGENT_PROXY_BLOCK_DANGEROUS_CLOUD_CALLS` 环境变量。该变量适用于使用 `identity: aws_credentials` 或 `identity: gcp_access_token` 条目的调用，并部分适用于 `gcp_id_token` 条目。默认情况下，它为空，不阻止任何此类调用。

如果您设置了 `all` 或列出了 [`storage` 类型](#types-of-cloud-call-the-agent-proxy-can-block)，使用其他凭据（例如已保存的密钥）进行的 S3 和 Cloud Storage 复制也可能失败。没有其他类型适用于这些凭据，因此请用它们自身的权限来限制它们。这些阻止是尽力而为的，因此请依赖身份的 [AWS 权限](#limit-aws-permissions-for-session-calls)或 [Google Cloud 角色](#limit-google-cloud-roles-for-session-calls)作为限制，并检查[应排除在条目之外的主机](#hosts-to-keep-out-of-a-cloud-identity-entry)。

要设置的值取决于会话使用该身份执行的操作：

* **仅限 S3 读取、Google Cloud `GET` 读取和 BigQuery 查询**：设置为 `all`，它会阻止每种[调用类型](#types-of-cloud-call-the-agent-proxy-can-block)。此时会话以 AWS 身份进行的调用仅限于在存储桶自身主机上的 S3 读取。对于 `gcp_access_token` 条目，只有 BigQuery 查询和作业，以及未被任何类型阻止的 `GET` 和 `HEAD` 读取可以通过。
* **其他调用**：只列出会话不需要其调用的[类型](#types-of-cloud-call-the-agent-proxy-can-block)。如果会话需要写入、调用其他 AWS 服务，或以 `POST` 方式发送 Google Cloud 调用（例如在 Google Cloud 的 Agent Platform 上进行预测），请省略 `read-only`。要阻止其他四种类型，请设置 `secrets,credentials,compute,storage`。

要启用阻止，请[设置该变量并重启代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#run-the-agent-proxy-as-a-service)。然后检查代理的日志中是否有一条带有您所设置值的 `agent_proxy_dangerous_cloud_calls_blocked` 行。如果缺少该行，则阻止处于关闭状态，请[更新代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#update-the-agent-proxy-or-replace-its-key)。

### Agent Proxy 可以阻止的云调用类型

要阻止某些类型的云调用，请将 `SELF_HOSTED_AGENT_PROXY_BLOCK_DANGEROUS_CLOUD_CALLS` 环境变量设置为逗号分隔的列表，例如 `secrets,credentials`。如果列表中有未知值，代理将不会启动。请尽可能使用 `all`，因为一种类型的调用可能导致获得另一种类型所阻止的访问权限。

Anthropic 的[对每个请求的检查](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#request-details-in-each-check)会应用这些阻止，因此即使代理的版本保持不变，调用也可能开始失败。如果 Anthropic 向您所阻止的类型中添加了调用，或在您使用 `all` 时添加了新类型，就会出现这种情况。要保持一组固定的类型，请按名称列出它们。

下表给出了每种类型所阻止的服务和调用的示例：

| 类型 | AWS | Google Cloud |
| :- | :- | :- |
| `secrets` | Secrets Manager、Systems Manager API 和 KMS | Secret Manager、Parameter Manager 和 Cloud KMS |
| `credentials` | STS、IAM，以及某些返回其他服务令牌的调用 | STS、IAM、API 密钥、`setIamPolicy` 调用，以及 Cloud Build 和 GKE 等服务 |
| `compute` | EC2 和 EBS | 执行写入的 Compute Engine 调用，以及读取 VM 串行控制台输出或屏幕截图的 Compute Engine 调用 |
| `storage` | S3 复制和批量删除 | 部分 Cloud Storage 复制 |
| `read-only` | 除了在存储桶或访问点自身主机上的 S3 `GetObject`、`HeadObject`、`HeadBucket`、`ListObjects`、`ListObjectsV2` 和 `GetBucketLocation` 之外的所有调用 | 除了 `GET` 和 `HEAD` 读取以及 BigQuery 查询和作业之外的所有调用 |

列出任何类型后，一些间接访问这些服务的调用也会失败，例如 AWS CloudFormation 调用、Google Cloud 批量请求，以及发送到 Google API 的表单正文。

在 Google Cloud 上，`read-only` 类型有以下限制：

* **密钥和凭据读取**：单独使用时，它允许其他类型所阻止的 `GET` 调用，例如 Secret Manager 读取。请将它与其他类型一起列出，或设置 `all`。
* **BigQuery**：即使使用 `all`，查询和作业仍然可以写入或导出数据。除 BigQuery Data Viewer 和 BigQuery Job User 外，不要向该身份授予任何 BigQuery 角色。这些角色仍然允许导出。作业还可以写入任何向该身份授予写入权限的数据集或存储桶。请使用 [VPC Service Controls](https://docs.cloud.google.com/bigquery/docs/vpc-sc) 限制数据可以流向何处。

### 应排除在云身份条目之外的主机

使用 `aws_credentials` 或 `gcp_access_token` 条目的调用以代理的云身份运行，因此会话可能读取其云密钥，或获取可在代理之外使用的云凭据。

> [!WARNING]
>
> 无论您是否设置了 `SELF_HOSTED_AGENT_PROXY_BLOCK_DANGEROUS_CLOUD_CALLS` 环境变量，都应将以下类型的主机排除在该条目的 `allowed_hosts` 之外：
>
> * **密钥和秘钥存储**：例如 AWS Secrets Manager、AWS Systems Manager、AWS KMS、Google Cloud Secret Manager、Parameter Manager 和 Cloud KMS
> * **身份服务**：例如 STS 和 IAM
> * **AWS CloudFormation**
> * **以调用者身份运行命令的服务**：例如 `cloudcli.googleapis.com` 和 `geminicloudassist.googleapis.com`
> * **共享主机**：例如 `www.googleapis.com`，它提供多个 Google API
>
> 在列出管理 VM 或部署或运行代码的服务（例如 EC2、Lambda、ECS 和 Compute Engine）之前，请应用 [AWS](#limit-aws-permissions-for-session-calls) 或 [Google Cloud](#limit-google-cloud-roles-for-session-calls) 限制。在拥有代理、其身份、其密钥、runner 或[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)的任何账户或项目中，不要允许该身份管理 VM 或部署或运行代码。
>
> 如果没有 `read-only` 类型，其中一些调用仍不会被阻止，例如 Lambda 调用和大多数 ECS 调用。即使使用 `all`，大多数 Compute Engine `GET` 读取也不会被阻止。

## 后续步骤

* [Hooks 和脱敏](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md)：请求 hook、对标头和查询值进行脱敏，以及移除标头
* [自托管 Agent Proxy 向 Anthropic 发送的内容](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md)：数据流、请求检查、API 调用和 GitHub 流量
* [Agent Proxy 参考](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md)：设置、退出状态、文件、端口和被拒绝的地址范围
