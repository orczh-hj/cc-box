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

# 设置自托管 Agent Proxy

> 在 Linux VM 上设置自托管 Agent Proxy，放置其密钥，并将您的自托管运行器指向它。

在 Linux VM 上设置[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy)，然后将您的运行器指向它。该代理目前处于公测阶段。设置之前，请查看[其限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#limits-of-the-self-hosted-agent-proxy)。

> [!NOTE]
>
> 以下情况在其他页面中介绍：
>
> * **在 Kubernetes 中运行的代理**：请参阅[在 Kubernetes pod 中运行 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#run-the-agent-proxy-in-a-kubernetes-pod)
> * **设置和附加功能**：请参阅 [Agent Proxy 参考](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md)、[凭据](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md)以及 [Hooks 和脱敏](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md)
> * **已在运行的代理**：请参阅[更新 Agent Proxy 或替换其密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#update-the-agent-proxy-or-replace-its-key)

请先查看[开始之前](#before-you-start)，然后按以下顺序完成设置：

1. 在签发环境的第一个 Agent Proxy 密钥之前，[更新该环境的所有运行器](#issue-and-place-the-agent-proxy-key)。
2. 在代理专用的 VM 上[设置代理](#set-up-the-self-hosted-agent-proxy)。
3. [将运行器指向它](#point-runners-at-the-agent-proxy)，并在[运行器出站规则](#apply-the-runner-egress-rule)下替换运行器。
4. [检查运行器是否使用它](#check-that-runners-use-the-agent-proxy)。

## 完成后的设置是什么样子

设置完成后，各部分处于以下状态：

| 部分 | 完成状态 |
| :- | :- |
| [代理](#set-up-the-self-hosted-agent-proxy) | 以非 root 账户单独运行在其专用的 VM 或 [pod](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#run-the-agent-proxy-in-a-kubernetes-pod) 上，并通过 [`doctor`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting#health-checks-for-the-agent-proxy) 检查（在 pod 中运行时，其更新主机那一行除外）。会话可以使用的身份不具备[保护 Agent Proxy VM 及其磁盘](#protect-the-agent-proxy-vm-and-its-disk)中排除的任何权限。 |
| [代理网络](#network-access-for-each-machine) | 其监听器仅接受来自运行器网络或其前方 [TLS 终结器](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#tls-terminators-in-front-of-a-self-hosted-agent-proxy)的连接。可以访问 Anthropic API 以及您的会话调用的主机，但无法访问[您屏蔽的内部地址范围](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#plan-the-agent-proxy%E2%80%99s-network)。 |
| [密钥和 CA](#set-up-the-self-hosted-agent-proxy) | Agent Proxy 密钥仅存放在代理读取它的位置，并且您为代理创建的证书颁发机构（CA）仅由代理使用 |
| [Claude Tag 捆绑包](#hosts-that-sessions-reach-through-the-agent-proxy) | 适用于运行器的会话，并允许会话所需的主机；对需要登录的主机配有凭据 |
| [运行器](#runner-requirements-behind-the-agent-proxy) | 拥有代理的地址，[信任其 CA](#trust-the-cas-of-a-self-hosted-agent-proxy)，以非 root 用户运行，并且只能访问[出站规则](#apply-the-runner-egress-rule)允许的内容。其云身份和 Kubernetes 服务账户不具备[保护 Agent Proxy VM 及其磁盘](#protect-the-agent-proxy-vm-and-its-disk)中排除的任何权限。 |
| [会话](#check-that-runners-use-the-agent-proxy) | 通过代理访问允许的主机；代理停止时会话不会启动，除非运行器设置了 `SELF_HOSTED_RUNNER_SKIP_AGENT_PROXY_CHECK=1` |

> [!TIP]
>
> [Claude Code CLI](https://code.claude.com/docs/zh-CN/quickstart.md) 可以阅读这些页面并帮助您完成各个步骤。请在您自己的终端中亲自输入 Agent Proxy 密钥和任何密码，并在每项更改运行之前进行审查。您的[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)决定哪些命令无需询问即可运行。

## 开始之前

检查您是否具备设置所需的条件，并开放每台机器使用的网络路径。

### 设置所需的条件

在设置代理之前，请准备好以下各项：

* 管理整个组织的权限，以便在 [**Organization settings > Cloud environments**](https://claude.ai/admin-settings/cloud-environments) 中签发 [Agent Proxy 密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#secrets-and-data-in-each-part-of-a-proxy-setup)
* 一个[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-quickstart.md)。对于新环境，请在代理之后再启动其运行器。如果您的环境中已有正在运行的运行器，请计划替换它们两次：[在签发第一个密钥之前](#issue-and-place-the-agent-proxy-key)，以及在[将运行器切换到出站规则](#switch-runners-to-the-egress-rule)时。每次替换都会中断其会话，这可能会[丢失未推送的工作](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#resumed-sessions-lose-unpushed-work)。
* 已设置并启用的 [Claude Tag](https://claude.com/docs/claude-tag/admins/setup-overview)，以便显示 **Bundles** 标签页，以及一位能够保存捆绑包的 Owner 或 [Claude Tag 管理员](https://claude.com/docs/claude-tag/concepts/glossary#claude-tag-admin)
* 一台使用 x86-64 或 64 位 Arm CPU 的 Linux VM，与您的运行器分开。对于 Kubernetes，请参阅 [pod 步骤](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#run-the-agent-proxy-in-a-kubernetes-pod)。
* 步骤中使用的值：代理的地址和端口、运行器的地址范围、您连接时所在的网络，以及会话调用的每个主机、端口和私有 CA。

### 每台机器的网络访问

为代理、其运行器以及任何[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)设置入站和出站规则，无论它们运行在 VM 上还是 pod 中。

下图为需要允许的路径编号，并标出需要屏蔽的路径：

![运行器、Agent Proxy、编排器和监控的网络规则示意图。编号 1 到 6 的箭头为允许的路径，在后面的表格中说明。标有 X 的红色虚线箭头为被屏蔽的路径：发往运行器或代理的其他任何流量，以及运行器发往代理以外任何目标的流量，包括 Anthropic API，但直接注册的运行器或代理回滚期间除外。代理的出站访问是开放的，但会话不需要的内部地址范围除外。图中未显示到 VM 的 SSH。](https://mintcdn.com/claude-code/YB7cfQ3GGHWloF2k/images/self-hosted-agent-proxy-network-rules.svg?fit=max\&auto=format\&n=YB7cfQ3GGHWloF2k\&q=85\&s=e4327ae066bce9cc303f280560bb26f2)

下表列出每台机器上需要允许和屏蔽的内容，编号与示意图中的箭头对应：

| 机器 | 方向 | 允许 | 屏蔽 |
| :- | :- | :- | :- |
| 运行器 | 出站 | **1**：仅代理，代理承载运行器的 Anthropic API 调用。有关例外情况以及何时限制出站流量，请参阅[出站规则](#apply-the-runner-egress-rule)。 | 针对运行器的用户或 pod，屏蔽互联网、内部主机、DNS 和云元数据。还要屏蔽 Anthropic API，但[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)的运行器或代理回滚期间除外。 |
| 运行器 | 入站 | **6**：来自探针和监控的[健康端口](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference.md#health-endpoint)流量，默认为 8080，除非您设置了 `--health-port`。在容量为 1 时，还允许来自抓取[会话指标](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference.md#pass-through-session-child-metrics)的监控的 9464 端口流量。在 VM 上，如有需要可允许 SSH，但仅限来自您连接时所在的网络。 | 其他入站流量。对于 pod，请参阅[示例策略](#apply-the-runner-egress-rule)。 |
| 代理 | 入站 | **1**：监听器，使用您设置的端口（示例中为 8443），仅允许来自运行器网络或其前方 [TLS 终结器](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#tls-terminators-in-front-of-a-self-hosted-agent-proxy)的流量。**6**：可选，8081 端口上的[健康监听器](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#ports-health-checks-and-network)，仅允许来自您的监控、探针和负载均衡器健康检查的流量。在 VM 上，允许 SSH，但仅限来自您连接时所在的网络。 | 所有其他入站流量，包括 IPv4 和 IPv6 |
| 代理 | 出站 | 您未屏蔽的所有目标。使用允许列表时，请保留以下路径。**2**：您的会话调用的每个主机和端口，包括[默认允许的 Anthropic 主机](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#anthropic-hosts-allowed-by-default)。**3**：DNS、机器的操作系统更新镜像、`claude.ai`、`downloads.claude.ai`，以及代理使用的任何[云服务](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#cloud-services-and-refused-address-ranges)。**4**：443 端口上的 Anthropic API。 | [会话不需要的内部地址范围](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#plan-the-agent-proxy%E2%80%99s-network) |
| [编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)，用于按需运行器 | 出站 | **5**：443 端口上的 Anthropic API。还包括 DNS，以及您的平台启动运行器所需的内容。 | 其他目标（如果您限制其出站流量） |
| 编排器 | 入站 | **6**：来自探针和监控的健康端口流量，默认为 8080，除非您设置了 `--health-port` | 其他入站流量 |

如果启用了 [IP 允许列表](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#harden-your-deployment)，请将代理的出站地址添加到 IP 允许列表中。要让监控或探针访问代理的健康监听器，请在[示例单元](#write-the-agent-proxy-service)中将 `SELF_HOSTED_AGENT_PROXY_HEALTH_ADDR` 环境变量设置为 `:8081`。

请确保代理与 Anthropic API 之间的任何设备都不会删除标头或查询参数，无论是直连路径还是经过企业出站代理的路径。

#### 限制对 Agent Proxy VM 的入站访问

如果您的云提供网络防火墙或安全组，请在那里设置代理的入站规则。确认没有任何[宽泛内部规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#what-often-goes-wrong-with-an-agent-proxy)开放监听器。对于 pod，请参阅 [pod 的网络访问](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#network-access-for-the-agent-proxy-pod)。

在没有网络防火墙或安全组的 VM 上，请使用 nftables 等主机防火墙应用相同的规则。同时允许环回、出站连接的回复以及 IPv6 邻居发现。在代理启动之前加载该防火墙，并确保重新加载防火墙服务时规则得以保留。在关闭当前 SSH 连接之前，先测试一个新的 SSH 连接。

#### 允许 Agent Proxy VM 的出站访问

如果您对代理的 VM 使用出站允许列表，请包含[代理的每条出站路径](#network-access-for-each-machine)。对于需要直连路径的 Anthropic API，请使用其[入站地址](https://platform.claude.com/docs/en/api/ip-addresses#inbound-ip-addresses)。对于用于安装和更新代理的 Claude Code 的 `claude.ai` 和 `downloads.claude.ai`，请使用能够匹配主机名的防火墙。

## 设置自托管 Agent Proxy

在代理的 VM 上（例如通过 SSH）使用您自己平台的工具，按顺序执行以下步骤。当某个步骤提到您自己的终端时，请在任何 Claude Code 会话之外亲自输入命令。

### 准备 Agent Proxy VM

在 VM 上单独运行代理，与您的运行器和会话分开。为运行器选择一个固定的连接地址，因为运行器的[出站规则](#apply-the-runner-egress-rule)和 hosts 条目会使用该地址。仅允许来自您连接时所在网络的 SSH。不要为 VM 分配云身份，或者为其分配一个专用身份，该身份只拥有代理所需的权限，而不是使用云的默认账户。

### 保护 Agent Proxy VM 及其磁盘

保护 VM，其磁盘中包含代理的密钥以及任何已存储的机密。同时保护运行器和[编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)的磁盘，因为它们可能包含[环境机密](https://code.claude.com/docs/zh-CN/self-hosted-environments#key-concepts)或其他会话的代码和会话记录。

> [!WARNING]
>
> 限制会话可以使用的身份的权限，包括运行器的身份、[代理的云身份](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#cloud-identity-for-the-self-hosted-agent-proxy)，以及[捆绑包](https://claude.com/docs/claude-tag/concepts/glossary#bundle)或[机密文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secrets-file-entries)中的凭据。
>
> 确保这些身份不会为会话提供通往代理、其他运行器或编排器的机器、磁盘、快照、VM 镜像或机密的途径。例如，排除以下权限：
>
> * **托管代理、运行器或编排器的云项目或账户**：创建、更改或删除 VM，但运行器删除其自身 VM 的情况除外。同时排除在 VM 上运行命令、部署代码，以及读取或复制磁盘、快照或 VM 镜像。
> * **托管其中任何一项的 Kubernetes 集群**：在任何命名空间中读取 Secret、exec 进入 pod，或者创建、更改或删除资源，以及集群范围的角色。
> * **机密管理器**：读取代理、运行器或编排器使用的机密，但代理读取其自身的机密以及每个运行器读取[其启动时使用的机密](#limit-runner-privileges-secrets-and-host-access)的情况除外。
> * **身份和授权**：以代理的 VM 或编排器使用的身份运行工作负载、承担这些身份、模拟这些身份，或为这些身份创建凭据。同时排除向任何人授予这些权限，或授予这些项目、账户、集群和机密管理器中的任何角色或权限。
>
> 为编排器分配会话无法使用的身份。如果运行器的启动脚本会[删除其 VM](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#make-on-demand-runners-exit-when-idle)，请只允许每个运行器删除其自身的 VM。如果您的云无法强制执行这一点，请从运行器外部删除已完成的 VM。
>
> 在允许会话使用代理的云身份之前，请将[机密存储和其他高风险主机](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#hosts-to-keep-out-of-a-cloud-identity-entry)排除在其机密文件条目之外。同时使用 `SELF_HOSTED_AGENT_PROXY_BLOCK_DANGEROUS_CLOUD_CALLS` 环境变量启用[尽力而为地屏蔽危险的云调用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)。

### 创建 Agent Proxy 账户并安装其 Claude Code

在运行 `sudo -u agent-proxy` 命令之前，请检查 VM 上的 `sudo -l` 是否列出 `use_pty`；如果没有，请使用 `visudo` 添加 `Defaults use_pty`。

要为代理提供专用账户和专用的 Claude Code 安装，请按以下步骤操作：

**1. 创建账户**

创建一个名为 `agent-proxy` 的非 root 账户，不授予 `sudo` 权限，也不加入任何授予 root 权限的组。为其分配一个同名的主组，该组仅包含此账户，并为其分配一个模式为 700 的主文件夹。

**2. 为该账户安装 Claude Code**

使用原生安装程序，仅为该账户[安装 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#install-claude-code) v2.1.352 或更高版本。仅将其用于代理。

**3. 关闭自动更新**

不要为该账户设置 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`，并在其 `~/.claude/settings.json` 中关闭自动更新：

```json theme={null}
{
  "env": {
    "DISABLE_AUTOUPDATER": "1"
  }
}
```

**代理账户的示例命令**

在 Debian 或 Ubuntu VM 上，使用您自己的登录账户运行以下命令。这些命令使用 `/var/lib/agent-proxy` 作为该账户的主文件夹。

1. 创建账户，使用其专用的组且不分配登录 shell：

   ```bash theme={null}
   sudo useradd --system --user-group --create-home --home-dir /var/lib/agent-proxy --shell /usr/sbin/nologin agent-proxy
   ```

2. 禁止其他账户访问其主文件夹：

   ```bash theme={null}
   sudo chmod 700 /var/lib/agent-proxy
   ```

3. 以该账户身份安装 Claude Code。安装程序默认使用 `latest` 频道：

   ```bash theme={null}
   sudo -u agent-proxy -H bash -c 'curl -fsSL https://claude.ai/install.sh | bash'
   ```

在后续命令中，该账户的 `claude` 为 `/var/lib/agent-proxy/.local/bin/claude`。

### 创建 Agent Proxy CA 和监听器证书

代理需要一个拦截证书颁发机构（CA）和一个服务 CA。请创建仅供代理使用的新 CA，而不是使用您的企业根 CA 或中间 CA。

将以下 CA 脚本保存为文件。将 `PROXY_SAN` 设置为运行器连接的地址，格式为 `DNS:<host>` 或 `IP:<address>`。然后以 root 身份使用 `bash` 运行该文件。

该脚本会创建两个 CA 和监听器证书，每个的有效期均为五年：

```bash title="CA script" expandable theme={null}
#!/bin/bash
set -euo pipefail
umask 077
PROXY_SAN='DNS:<proxy-host>'
DEST=/etc/agent-proxy
OWNER=agent-proxy
WORK=$(mktemp -d)
trap 'status=$?; rm -rf "$WORK"; [ "$status" = 0 ] && echo OK || echo FAIL' EXIT
case $PROXY_SAN in *'<'*) echo 'Set PROXY_SAN first' >&2; exit 1 ;; esac
if [ -e "$DEST/interception-ca.pem" ] || [ -e "$DEST/tls.crt" ]; then
  echo "$DEST already holds certificates" >&2; exit 1
fi
case $DEST in /*) ;; *) echo 'Set DEST to a full path' >&2; exit 1 ;; esac
GROUP=$(id -gn "$OWNER")
[ -d "$DEST" ] || install -d -m 755 "$DEST"
if [ ! -O "$DEST" ] || [ -n "$(find "$DEST" -prune \( -perm -020 -o -perm -002 \))" ]; then
  echo "Another account owns or can write $DEST" >&2; exit 1
fi
[ -w "$DEST" ]
cd "$WORK"

printf '%s\n' '[req]' 'distinguished_name=dn' '[dn]' '[ca]' 'basicConstraints=critical,CA:TRUE' \
  'keyUsage=critical,keyCertSign,cRLSign' 'subjectKeyIdentifier=hash' > ca-conf
for ca in interception-ca serving-ca; do
  openssl req -x509 -config ca-conf -extensions ca -newkey rsa:3072 -nodes -days 1825 \
    -subj "/CN=Agent proxy $ca $(date -u +%Y%m%d%H%M%S)" -keyout "${ca}-key" -out "${ca}.crt"
done
cat interception-ca-key interception-ca.crt > interception-ca.pem

openssl req -new -config ca-conf -newkey rsa:2048 -nodes -subj "/CN=agent proxy" \
  -keyout tls.key -out tls-request
printf '%s\n' "subjectAltName=$PROXY_SAN" 'extendedKeyUsage=serverAuth' \
  'authorityKeyIdentifier=keyid' > tls-ext
openssl x509 -req -in tls-request -CA serving-ca.crt -CAkey serving-ca-key \
  -set_serial "0x$(openssl rand -hex 16)" -days 1825 -extfile tls-ext -out tls.crt
openssl verify -CAfile serving-ca.crt -purpose sslserver tls.crt
if grep -l 'PRIVATE KEY' ./*.crt; then exit 1; fi

install -m 644 interception-ca.crt serving-ca.crt "$DEST"
install -m 600 -o "$OWNER" -g "$GROUP" tls.key interception-ca.pem "$DEST"
install -m 644 tls.crt "$DEST"
```

当证书验证通过且文件已就位时，脚本以 `OK` 结束。`interception-ca.pem` 和 `tls.key` 保留在 VM 上。您从 VM 复制出的任何文件都不得包含 `PRIVATE KEY`。

要续订证书或更改其地址，请[替换服务 CA](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#replace-the-serving-ca-of-the-agent-proxy)。

### 编写 Agent Proxy 服务

确保除 root 和代理的账户之外，任何人都无法更改代理的程序、设置和[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)。

将此 systemd 单元保存为 `/etc/systemd/system/agent-proxy.service`。将 `ExecStart` 中的占位符替换为代理账户的 `claude` 的完整路径，如果您的路径或端口不同，请相应更改。

```ini title="agent-proxy unit" expandable theme={null}
[Unit]
Description=Claude agent proxy
Wants=network-online.target
After=network-online.target

[Service]
Type=simple
User=agent-proxy
Group=agent-proxy
ExecStart=<the proxy account's claude> self-hosted-agent-proxy run
Environment=SELF_HOSTED_AGENT_PROXY_KEY_FILE=/etc/agent-proxy/agent-proxy-key
Environment=SELF_HOSTED_AGENT_PROXY_CA_FILE=/etc/agent-proxy/interception-ca.pem
Environment=SELF_HOSTED_AGENT_PROXY_TLS_CERT_FILE=/etc/agent-proxy/tls.crt
Environment=SELF_HOSTED_AGENT_PROXY_TLS_KEY_FILE=/etc/agent-proxy/tls.key
Environment=SELF_HOSTED_AGENT_PROXY_LISTEN_ADDR=:8443
Environment=SELF_HOSTED_AGENT_PROXY_HEALTH_ADDR=127.0.0.1:8081
NoNewPrivileges=yes
KillMode=mixed
OOMPolicy=continue
TimeoutStopSec=30
Restart=on-failure
RestartSec=5
RestartPreventExitStatus=78

[Install]
WantedBy=multi-user.target
```

对于出站代理、请求 hook 或低于 1024 的端口，请参阅[将 Agent Proxy 作为服务运行](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#run-the-agent-proxy-as-a-service)。

### 签发并放置 Agent Proxy 密钥

在 claude.ai 上签发 Agent Proxy 密钥，并将其写入代理 VM 上的文件中。

> [!WARNING]
>
> 在为您的自托管环境签发第一个 Agent Proxy 密钥之前，请将其所有运行器更新到 Claude Code v2.1.352 或更高版本，包括不会使用代理的运行器。一旦环境拥有密钥，在使用过时 Claude Code 启动的运行器上，新会话可能会失败并显示 `Required update to continue`。正在运行的会话也可能失败。
>
> 替换或停止运行器会中断其会话，这可能会[丢失未推送的工作](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#resumed-sessions-lose-unpushed-work)。要更新运行器，请按以下步骤操作：
>
> 1. [为更新准备运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#check-setup-before-update)。
> 2. [更新 Claude Code](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#pin-the-version)。
> 3. 替换每个正在运行的运行器；如果它是[按需运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)，则将其停止。

在签发密钥之前，请确认目标 VM 和密钥文件的路径。您将从自己的终端直接把密钥写入该文件，该文件只有代理的账户可以读取。密钥只保存在该文件中：

* 只在不回显输入的提示符中键入或粘贴密钥，不要在命令行或聊天中输入。
* 不要通过云端运行命令服务或 `tee` 发送密钥，也不要在 `sudo` 或 SSH 密码提示中键入密钥。
* 不要在读取密钥的 shell 或脚本中启用 `set -x` 或任何其他跟踪功能。

先准备好文件和脚本，然后再签发密钥：

**1. 创建密钥文件**

如果要替换密钥，请跳过此步骤，因为该命令会清空已存在的文件。

在 VM 上，在单元指定的路径创建一个空的密钥文件：

```bash theme={null}
sudo install -m 600 -o agent-proxy -g agent-proxy /dev/null /etc/agent-proxy/agent-proxy-key
```

**2. 保存密钥脚本**

在 VM 上，将此脚本保存为 `/usr/local/sbin/save-agent-proxy-key`，所有者为 root，模式为 755：

```bash theme={null}
#!/bin/bash
set -eu
KEY_FILE=/etc/agent-proxy/agent-proxy-key
[ -t 0 ] || { echo 'Run this in a terminal' >&2; exit 1; }
[ -f "$KEY_FILE" ] && [ -w "$KEY_FILE" ] || { echo "Can't write $KEY_FILE" >&2; exit 1; }
read -rs -p 'Agent proxy key: ' KEY
echo
[ -n "$KEY" ] || { echo 'No key entered' >&2; exit 1; }
printf '%s' "$KEY" > "$KEY_FILE"
echo Saved
```

**3. 启动密钥脚本**

如果 `sudo -l` 列出 `log_input`、`log_ttyin` 或 `LOG_INPUT`，则 `sudo` 可能会记录密钥。在这种情况下，请不通过 `sudo` 直接以 root 身份登录，并将 `sudo -u agent-proxy` 替换为 `runuser --pty -u agent-proxy --`。

在 VM 上您自己的终端中，以代理的账户身份启动脚本，并等到出现 `Agent proxy key:` 后再签发密钥：

```bash theme={null}
sudo -u agent-proxy bash /usr/local/sbin/save-agent-proxy-key
```

**4. 签发密钥**

前往 [**Organization settings > Cloud environments**](https://claude.ai/admin-settings/cloud-environments)，打开您的自托管环境，在其 **Configuration** 标签页的 **Agent proxy keys** 下，点击 **Issue agent proxy key**。为密钥指定标签和有效期，并在其过期之前[替换它](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#replace-the-agent-proxy-key)。

**5. 输入密钥**

密钥只显示一次。请在脚本等待密钥时立即输入，并跳过对话框中的后续步骤。脚本会输出 `Saved`。不要打印密钥文件的内容。

### 下载 Agent Proxy

如果位于出站代理之后，请先设置[出站代理设置](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#health-checks-for-the-agent-proxy)。

在 VM 上您自己的终端中，以代理的账户身份下载代理，使用其 `claude` 的完整路径和密钥文件的路径：

```bash theme={null}
sudo -u agent-proxy -H /var/lib/agent-proxy/.local/bin/claude self-hosted-agent-proxy download --key-file /etc/agent-proxy/agent-proxy-key
```

它会打印许可证和测试版声明，然后下载此 Claude Code 固定的代理版本。

### 启动并检查 Agent Proxy

启用并启动 `agent-proxy` 单元，然后运行以下检查：

* **就绪**：在 VM 上，`curl http://127.0.0.1:8081/readyz` 在大约 30 秒内返回 200。
* **`doctor` 通过**：以代理的账户身份运行 `claude self-hosted-agent-proxy doctor --key-file <path>`，使用该账户的 `claude` 的完整路径。
* **监听器**：从运行器的网络，监听器证书仅使用 `serving-ca.crt` 即可验证通过。从运行器地址范围之外的机器，连接会失败。
* **会话调用的主机**：每个主机都会向 VM 返回 HTTP 状态，且没有 TLS 错误。对于使用私有 CA 的主机，请在 VM 上[信任该 CA](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#certificates-the-agent-proxy-trusts)。

如果某项检查失败，请参阅[如果 Agent Proxy 设置失败](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#if-agent-proxy-setup-fails)。如果使用出站允许列表，请关闭您仅为设置而开放的任何出站访问。记下密钥和证书的过期时间。

**监听器检查的示例命令**

1. 在运行器网络中的一台机器上，使用 `serving-ca.crt` 的副本验证监听器。它会打印 `Verification: OK`。对于 IP 地址，请使用 `-verify_ip` 代替 `-verify_hostname`：

   ```bash theme={null}
   timeout 10 openssl s_client -connect <proxy-host>:8443 -CAfile serving-ca.crt -verify_hostname <proxy-host> -verify_return_error -brief </dev/null
   ```

2. 在代理私有网络中但位于运行器地址范围之外的一台机器上，通过 IP 地址连接。连接会失败，并显示 curl 错误 `(28)` 或 `(7)`。证书错误 `(60)` 表示连接已经建立。对 VM 的 IPv6 地址（放在方括号中）重复此操作：

   ```bash theme={null}
   curl --noproxy '*' -sS --connect-timeout 5 https://<proxy-ip>:8443
   ```

## 将运行器指向 Agent Proxy

只有在[将运行器切换到出站规则](#switch-runners-to-the-egress-rule)时，才将现有运行器迁移到代理上。在此之前，请准备一个[信任代理 CA](#trust-the-cas-of-a-self-hosted-agent-proxy) 的运行器镜像，并准备好 [Agent Proxy 后方的运行器要求](#runner-requirements-behind-the-agent-proxy)中的设置。在会话发送流量之前，请查看 [Anthropic 会收到哪些内容以及如何加以限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#limit-what-anthropic-receives-from-the-agent-proxy)。

请查看会话保留的[绕过代理的路径](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#paths-a-session-keeps-around-the-agent-proxy)，以及 [git 和 GitHub 的限制](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#git-and-github-limits-behind-a-self-hosted-agent-proxy)。

### 规划运行器注册与加固

首先，检查您的运行器是否需要[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)，例如用于运行 `decode-token` 的[包装脚本](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#wrapper-scripts)。在代理后方使用[按需运行器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners)，并将每个运行器启动在与启动它的编排器不同的主机上，使[环境密钥](https://code.claude.com/docs/zh-CN/self-hosted-environments#key-concepts)不会出现在运行器上。同时请遵循[加固您的部署](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#harden-your-deployment)。

### 会话通过 Agent Proxy 访问的主机

在适用于运行器会话的 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 中，允许会话所需的每个主机，但 Anthropic API 的主机和[默认允许的 Anthropic 主机](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#anthropic-hosts-allowed-by-default)除外。为需要登录的主机添加凭据，为不需要登录的主机添加 [**Domain**](https://claude.com/docs/claude-tag/admins/add-connections#add-a-domain) 条目。若要将凭据的值保留在代理一侧，请[使用密钥引用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#use-a-secret-reference)。

允许未使用 [Anthropic 托管 git](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#use-the-anthropic-git-proxy) 的运行器通过 HTTPS 克隆的每个 git 主机。新的域名条目在您[更改其方法](https://claude.com/docs/claude-tag/admins/add-connections#add-a-domain)之前为 **Read-only**，而 `git clone` 需要 `POST`。只允许会话所需的方法。

当您添加凭据或依赖现有 bundle 时，请限制其覆盖的主机和会话：

* **保持范围狭窄**：仅为[自定义连接器](https://claude.com/docs/claude-tag/admins/connections/custom)提供其所需的 **Allowed websites** 条目和路径前缀，且不包含 Anthropic API 的主机。让每个凭据保持短期有效。
* **检查 bundle 的适用范围**：查看 bundle 的 [**Everywhere** 开关](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#which-sessions-get-bundle-credentials)。开启后，bundle 会作用于在 claude.ai/code 启动的会话。它还会作用于 Anthropic 托管环境中的云端会话，而您的请求 hook 不会在这些会话中运行。
* **检查宽泛的域名**：代理[会连接到私有地址范围](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#cloud-services-and-refused-address-ranges)，因此请列出具体主机，而不是 `*` 或宽泛的通配符。
* **不要仅依赖方法和路径限制**：如果某个主机接受覆盖（例如 `X-HTTP-Method-Override` 标头或 `_method` 参数），或忽略大小写或 `;` 参数，则它可能接受您的 bundle 不允许的请求。请在服务端限制每个凭据的权限，并仅允许会话所需的路径，而不是屏蔽某个前缀的一部分。
  * **覆盖标头**：对于通过自托管 Agent Proxy 的会话，还要[剥离覆盖标头](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#methods-hosts-and-paths-a-hook-matches)。

#### 限制使用服务账号密钥的 BigQuery 作业

对于使用 Google Cloud 服务账号密钥的 BigQuery 作业和查询，`/bigquery/v2/projects/<project>/` 这样的路径前缀只检查 URL 中的项目。请求正文会指明作业读取和写入的表和存储桶，而路径限制不会检查正文。

会话的作业可以读取该密钥的服务账号可读取的任何表或存储桶。它还可以写入任何授予该账号写入权限的数据集或存储桶，包括其他组织中的数据集或存储桶。

请通过以下方式限制作业和查询可访问的范围：

* **读取和写入**：按数据集和按存储桶授予服务账号访问权限，并仅在会话必须写入的位置授予写入权限。
* **导出及写入到您项目之外的位置**：使用 [VPC Service Controls](https://docs.cloud.google.com/bigquery/docs/vpc-sc) 限制数据可以流向的位置，因为 BigQuery Data Viewer 等只读角色仍然允许导出。
* **作业和查询**：如果会话不需要它们，请不要向该账号授予 BigQuery Job User 或其他可以创建作业的角色。

### 信任自托管 Agent Proxy 的 CA

运行器及其会话（包括 git）需要信任拦截 CA 和服务 CA，包括对 `api.anthropic.com` 的调用。在 [TLS 终止器](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#tls-terminators-in-front-of-a-self-hosted-agent-proxy)后方，为其证书签名的 CA 将取代服务 CA。

在每个运行器上，将这些 CA 添加到系统 CA bundle，并让程序指向它们：

* 将两个 CA 证书 `interception-ca.crt` 和 `serving-ca.crt` 添加到系统 CA bundle，每个文件中只包含一个证书。检查 [CA 脚本](#make-the-agent-proxy-cas-and-listener-certificate)生成的 CA 指纹是否与代理机器上的指纹一致。对于 TLS 终止器的 CA，请与该 CA 所有者提供的指纹进行比较。
* 对于 git 以外的程序（例如 Claude Code），将 `NODE_EXTRA_CA_CERTS` 设置为包含代理 CA 证书的文件。
* 对于这些程序，还需将 `SSL_CERT_FILE` 和 `REQUESTS_CA_BUNDLE` 设置为已添加代理 CA 证书的完整系统 CA bundle。

#### 将 Agent Proxy CA 添加到运行器镜像

将两个 CA 证书 `interception-ca.crt` 和 `serving-ca.crt` 放在[构建运行器镜像](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#build-the-runner-image)中 Dockerfile 的旁边。对于 VM 上的代理，CA 脚本会将它们放在 `/etc/agent-proxy` 中。只从该文件夹复制这两个 `.crt` 文件。

若要信任这些 CA，请在 Dockerfile 中 `ENTRYPOINT` 和任何 `USER` 行之前添加以下行：

```dockerfile theme={null}
COPY interception-ca.crt serving-ca.crt /usr/local/share/ca-certificates/agent-proxy/
RUN cd /usr/local/share/ca-certificates/agent-proxy \
 && ! grep -q 'PRIVATE KEY' ./*.crt \
 && (for f in ./*.crt; do [ "$(grep -o -- '-----BEGIN' "$f" | wc -l)" = 1 ] || exit 1; done) \
 && chmod 755 . && chmod 644 ./*.crt \
 && update-ca-certificates \
 && cat ./*.crt > /etc/ssl/agent-proxy-cas.pem \
 && chmod 644 /etc/ssl/agent-proxy-cas.pem
ENV NODE_EXTRA_CA_CERTS=/etc/ssl/agent-proxy-cas.pem \
    SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt \
    REQUESTS_CA_BUNDLE=/etc/ssl/certs/ca-certificates.crt
```

如果某个文件包含私钥或多于一个证书，构建将失败。对于 CA 链，请将每个证书保存在单独的 `.crt` 文件中，并将其添加到 `COPY` 行。若要在旧 CA 旁添加新 CA，请以另一个名称（例如 `serving-ca-new.crt`）将其添加到 `COPY` 行。更改 CA 后，请替换正在运行的运行器。

如果运行器设置了 `GIT_SSL_CAINFO` 或 `http.sslCAInfo`，也请将拦截 CA 添加到其指定的文件中。

#### 检查运行器镜像中的 Agent Proxy CA

若要比较代理 CA 的指纹，请在代理机器上以及基于运行器镜像的容器中，对每个 CA 文件运行以下命令：

```bash theme={null}
openssl x509 -noout -fingerprint -sha256 -in interception-ca.crt
```

### Agent Proxy 后方的运行器要求

为每个运行器提供代理的地址、通往代理的直接路径以及最新的软件：

* 在向运行器提供地址之前，先[允许所需主机](#hosts-that-sessions-reach-through-the-agent-proxy)。然后在每个运行器和编排器上使用 [`--agent-proxy-url`](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference#runner-cli-flags) 标志设置 `https://<proxy-host>:8443`。使用编排器时，您的 [`spawn-runner` hook](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration#the-spawn-runner-hook) 必须在其启动的每个运行器上设置该地址。
* 不要通过企业出站代理将运行器路由到代理。在[出站规则](#apply-the-runner-egress-rule)下，请勿在运行器上设置 `HTTPS_PROXY`。
* 使用 Claude Code v2.1.352 或更高版本，包装脚本和[生命周期 hook](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#lifecycle-hooks) 中也是如此。不支持 Agent Proxy 的 `claude` 会忽略其环境变量中的代理地址且不报错，其会话可能会直接连接。
* 让任何启动 `claude` 的包装脚本或生命周期 hook 透传运行器提供给它的环境变量。否则，运行器的会话可能会直接连接且不报错。
* 安装 git 2.31 或更高版本。对于 [Anthropic 托管 git](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#github-traffic-the-proxy-relays)，请参阅[其要求](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#turn-the-anthropic-git-proxy-on)。

您可以设置 `SELF_HOSTED_RUNNER_AGENT_PROXY_URL` 环境变量来代替该标志，`spawn-runner` hook 也会通过该环境变量接收地址。设置地址后，运行器启动时的日志会显示 `Every session on this runner goes through the agent proxy at` 及该地址。

除非由 [`checkout` hook](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration#checkout) 准备仓库，否则未使用 Anthropic 托管 git 的运行器会通过代理发送其 HTTPS 克隆，且不带该机器自身的 git 登录信息。如果 git 主机需要登录，请在 [bundle](#hosts-that-sessions-reach-through-the-agent-proxy) 中为其添加凭据。在未使用 Anthropic 托管 git 的运行器上，`checkout` hook 自身的克隆会[绕过代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#runner-traffic-that-skips-the-agent-proxy)，因此会被[出站规则](#apply-the-runner-egress-rule)阻止。

#### 限制运行器的权限、密钥和主机访问

会话以运行器的用户身份运行，因此还需让每个运行器满足以下要求：

* 不要在运行器镜像中保留您不希望通过代理发送的登录信息，例如 `.netrc` 条目。
* 以非 root 用户运行运行器，不授予任何 capability，且无法提升权限。[示例镜像](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#build-the-runner-image)以 root 身份运行，因此请为其添加一个用户。
* 切勿将[运行器启动时使用的密钥](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#the-spawn-runner-hook)放在命令的参数中，无论是否经过编码。
* 不要向运行器的云身份或 Kubernetes 服务账号授予[保护 Agent Proxy VM 及其磁盘](#protect-the-agent-proxy-vm-and-its-disk)中排除的任何权限。

如果会话需要某个主机的登录信息，请改为将其保存为 [bundle 凭据](#hosts-that-sessions-reach-through-the-agent-proxy)。关于代理何时转发或移除会话的 `Authorization` 标头，请参阅[会话的 Authorization 标头的去向](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#where-a-session%E2%80%99s-authorization-header-goes)。

**如何以非 root 用户运行运行器**

运行器的用户需要一个主文件夹和一个可写的 `--base-dir`，且不具备 `sudo` 权限或额外的组。

> [tab] Linux VM
>
> 在运行器的 VM 上，创建用户：
>
> ```bash theme={null}
> sudo useradd --create-home --user-group --shell /usr/sbin/nologin claude
> ```
>
> 在 VM 上，创建基础文件夹：
>
> ```bash theme={null}
> sudo install -d -o claude -g claude /workspace
> ```
>
> 使用[示例运行器单元](#set-up-the-runner-unit-on-a-linux-vm)启动运行器。

> [tab] Kubernetes
>
> 在运行器的 Dockerfile 中，在 [CA 相关行](#add-the-agent-proxy-cas-to-the-runner-image)之后、`ENTRYPOINT` 之前添加以下行，并且不要安装 `sudo`：
>
> ```dockerfile theme={null}
> RUN useradd --create-home --uid 1000 --user-group claude \
>  && install -d -o claude -g claude /workspace
> USER 1000:1000
> ```
>
> 将以下设置添加到 [Kubernetes 方案](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#kubernetes)中的 pod 模板或您的 `spawn-runner` hook 的 Job 中：
>
> ```yaml theme={null}
> spec:
>   automountServiceAccountToken: false
>   securityContext:
>     runAsNonRoot: true
>     runAsUser: 1000
>     runAsGroup: 1000
>     fsGroup: 1000
>     seccompProfile:
>       type: RuntimeDefault
>   containers:
>     - name: runner
>       securityContext:
>         allowPrivilegeEscalation: false
>         capabilities:
>           drop: ["ALL"]
> ```
>
> 在 Job 中，还需设置 `backoffLimit: 0` 和 `restartPolicy: Never`，这样 Kubernetes 不会使用同一密钥再次启动运行器。

使用 Docker 时，请以 `--cap-drop ALL --security-opt no-new-privileges` 启动容器。

**如何传递运行器启动时使用的密钥**

以文件形式传递密钥，并使用 `--environment-secret-file` 向运行器提供其路径。在参数中使用文件路径是可以的。对于固定的运行器集群，请按照 [Kubernetes 方案](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#kubernetes)所示存储环境密钥。对于按需运行器，编排器会在您的 `spawn-runner` hook 退出时删除 `CLAUDE_RUNNER_WORK_ORDER_FILE` 中的文件，因此请在 hook 退出之前复制该文件。

在 Kubernetes 中，在运行器的命名空间内授予编排器账号对 `secrets` 的 `create` 权限，以及对 `jobs` 的 `create` 和 `get` 权限。该命名空间中的 RoleBinding 指向编排器自身命名空间中的账号。不要将代理的 Secret 放在运行器的命名空间中。

能够创建 Job 的账号可以在该命名空间中启动任何 pod，因此请在那里强制执行 `restricted` Pod Security Standard。首先为运行器的 pod 模板添加[非 root 设置](#limit-runner-privileges-secrets-and-host-access)。如果代理位于同一集群中，还需让准入策略拒绝运行器命名空间中以代理节点为目标的 pod。否则，请在 VM 上或另一个集群中运行代理。

从可以访问该集群的 shell 中，强制执行该标准：

```bash theme={null}
kubectl label --overwrite namespace claude-runners pod-security.kubernetes.io/enforce=restricted
```

pod 被拒绝的 Job 仍会显示为已创建。如果没有运行器启动，请运行 `kubectl -n claude-runners get events --field-selector reason=FailedCreate`。

检查您的 hook 写入清单或命令中的每个值的格式。失败时，打印固定的消息并[保持可重试](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#keep-transient-failures-retryable-in-a-shell-hook)。

对于 Kubernetes，让您的 `spawn-runner` hook 创建运行器的 Job，然后将文件复制到该 Job 所拥有的 Secret 中，这样 Kubernetes 会将两者一并删除。请在创建 Secret 之前设置所有者。使用 `kubectl create secret generic`、`--from-file=environment-secret=<file>` 和 `--dry-run=client -o json` 生成其清单。将该 Job 添加到 `ownerReferences`，并将结果通过管道传递给 `kubectl -n claude-runners create -f -`。

对于按需 VM，请通过您平台的密钥分发机制交付密钥。不要将其放在 VM 的用户数据和实例元数据中。

限制会话在每个运行器主机上可访问的内容：

* 在运行器主机上将 `kernel.yama.ptrace_scope` 设置为 1 或更高，使会话无法跟踪运行器。
* 确保运行器的用户可连接的任何本地服务和 Unix 套接字都不会为其转发流量或执行操作。
* 阻止会话的账号或 pod（而不是整台机器）访问云元数据服务器。

在 VM 或 Kubernetes 节点上，通过其镜像或启动配置设置 `kernel.yama.ptrace_scope`。如果 `/proc/sys/kernel/yama/ptrace_scope` 不存在，请使用启用了 Yama 的内核。

**如何让运行器的用户无法接触 Unix 套接字**

在 VM 上，[示例运行器单元](#set-up-the-runner-unit-on-a-linux-vm)中的 `TemporaryFileSystem=/run:ro` 和 `PrivateTmp=yes` 行会隐藏主机位于 `/run` 和 `/tmp` 下的套接字。不要将该用户加入 `docker` 等组。在 Kubernetes 或 Docker 中，不要挂载主机套接字或文件夹（例如通过 `hostPath`），也不要使用主机网络。

在 VM 上，还需在其他文件夹中搜索运行器用户可写入的套接字文件。检查 `/proc/net/unix` 中有名称但没有文件的监听套接字。停止或迁移任何为运行器用户转发流量或执行操作的此类服务。

**如何阻止访问云元数据服务器**

在 VM 上，[出站规则](#apply-the-runner-egress-rule)已通过 IPv4 和 IPv6 拒绝运行器用户访问元数据地址，其他账号仍保留访问权限。在 Kubernetes 中，请使用[加固您的部署](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#harden-your-deployment)中介绍的您所用云平台的控制措施。由元数据服务器提供的凭据将[不再到达会话](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#send-model-requests-to-bedrock-or-agent-platform)。

[出站检查脚本](#check-the-egress-rule-from-a-throwaway-runner)会测试示例元数据地址。在云控制措施下，某个地址仍可能有响应，因此请按照您的云平台文档所述请求凭据，并检查是否没有返回任何凭据或令牌。还要检查 VM 的用户数据中不包含密钥。

### 应用运行器出站规则

运行器出站规则是您应用于运行器的出站网络规则。仅允许运行器用户向代理地址的对应端口发出出站流量，且不允许 DNS，这样 Anthropic API 调用也会经过代理。为运行器添加代理主机的 hosts 条目。

对于直接在 VM 上运行的运行器，请在以下位置限制出站流量：

* **VM 外部**：如果您有网络防火墙（例如您的云平台提供的防火墙），请将其作为主要控制措施。仅允许出站流量访问代理以及 VM 自身服务所需的主机，例如您的密钥管理器。在[对 Anthropic API 的直接访问](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#runner-traffic-that-skips-the-agent-proxy)开放期间，也允许访问 Anthropic API。
* **VM 上**：使用 nftables 应用出站规则作为第二层防护；如果您没有网络防火墙，则作为唯一的防护层。云平台的防火墙可能会让云自身的 DNS 解析器和元数据服务器保持开放。还要阻止 `smc` 和 `rxrpc` 内核模块，并关闭 Multipath TCP 和内核自身的 DNS 查询。

覆盖 IPv4、IPv6 以及运行器自身。按照[每台机器的网络访问](#network-access-for-each-machine)中所列限制到运行器的入站连接。允许回环，但不要允许本地 DNS 解析器或其他转发流量的本地服务。对于编排器、其 `spawn-runner` hook、生命周期 hook，以及运行器使用您自己的 git 凭据进行的推送，请为[绕过代理的流量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#runner-traffic-that-skips-the-agent-proxy)做好规划。

**示例出站规则**

> [tab] Linux VM
>
> 此 nftables 规则适用于以用户 `claude` 身份直接在 VM 上运行的运行器。它需要 `nftables` 软件包，且不匹配来自容器的流量。
>
> 将 `<monitoring-range>` 替换为读取健康检查端口的地址范围；如果没有其他机器读取该端口，请删除该行。如果您的健康检查端口或 SSH 端口不同，请更改 `8080` 和 `22`。对于[会话指标](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference.md#pass-through-session-child-metrics)，请为端口 `9464` 复制一份监控行。
>
> 在运行器的 VM 上以 root 身份将规则保存为 `/etc/claude-runner-egress.nft`：
>
> ```text theme={null}
> table inet claude_runner
> delete table inet claude_runner
> table inet claude_runner {
>   set direct_api {
>     type ipv4_addr
>     flags interval
>   }
>   chain output {
>     type filter hook output priority filter; policy accept;
>     meta skuid "claude" jump runner
>     meta skuid != "claude" accept
>     icmpv6 type { nd-router-solicit, nd-neighbor-solicit, nd-neighbor-advert, mld-listener-report, mld2-listener-report } accept
>     fib saddr type != local drop
>     oif "lo" accept
>     meta l4proto tcp ct state established accept
>     meta l4proto { tcp, icmp, icmpv6 } ct direction reply accept
>     drop
>   }
>   chain runner {
>     fib saddr type != local drop
>     meta l4proto { tcp, udp } th dport 53 reject
>     oif "lo" tcp dport 22 reject
>     oif "lo" accept
>     ip daddr <monitoring-range> tcp sport 8080 ct direction reply accept
>     ip daddr <proxy-ip> tcp dport 8443 accept
>     ip daddr @direct_api tcp dport 443 accept
>     reject
>   }
> }
> ```
>
> 该规则可能会破坏 VM 自身的网络挂载和隧道，例如 SMB、VXLAN 和 WireGuard。对于 VM 需要的每一项，请在加载规则之前，在 `output` 链中最后一个 `drop` 之上添加一行。例如，添加 `ip daddr <smb-server-ip> tcp dport 445 accept` 或 `ip daddr <tunnel-peer-ip> udp dport <peer-port> accept`。
>
> 以 root 身份将此单元保存为 `/etc/systemd/system/claude-runner-egress.service`，以便在启动时先于运行器加载规则：
>
> ```ini theme={null}
> [Unit]
> Description=Egress rule for the Claude runner
> DefaultDependencies=no
> After=local-fs.target nftables.service
> Before=network-pre.target
> Wants=network-pre.target
> PartOf=nftables.service
>
> [Service]
> Type=oneshot
> RemainAfterExit=yes
> ExecStart=/usr/sbin/nft -f /etc/claude-runner-egress.nft
> ExecReload=/usr/sbin/nft -f /etc/claude-runner-egress.nft
>
> [Install]
> WantedBy=multi-user.target
> ```
>
> 如果安装了 `nftables.service`（即使处于非活动状态），请在加载规则之前，在其配置（例如 `/etc/nftables.conf`）的末尾添加 `include "/etc/claude-runner-egress.nft"`。否则，该服务的启动或重新加载会使正在运行的运行器失去规则保护。
>
> 在运行器的 VM 上，立即加载规则并在每次启动时加载：
>
> ```bash theme={null}
> sudo systemctl enable --now claude-runner-egress
> ```
>
> 在 VM 上，阻止加载 `smc` 和 `rxrpc` 内核模块：
>
> ```bash theme={null}
> printf 'install smc /bin/false\ninstall rxrpc /bin/false\n' | sudo tee /etc/modprobe.d/claude-runner.conf
> ```
>
> 在 VM 上，关闭 Multipath TCP：
>
> ```bash theme={null}
> echo 'net.mptcp.enabled = 0' | sudo tee /etc/sysctl.d/99-claude-runner-egress.conf
> ```
>
> 在 VM 上，关闭内核自身的 DNS 查询，这会阻止 SMB DFS 链接和 NFS 引用解析主机名：
>
> ```bash theme={null}
> echo 'create dns_resolver * * /bin/false' | sudo install -D -m 644 /dev/stdin /etc/request-key.d/dns_resolver.conf
> ```
>
> 将这些内核设置放入 VM 镜像中，或在启动运行器之前重启。[出站检查脚本](#check-the-egress-rule-from-a-throwaway-runner)会检查它们是否已生效。
>
> 使用[示例运行器单元](#set-up-the-runner-unit-on-a-linux-vm)启动运行器，并保留其中的 `RestrictAddressFamilies`、`SystemCall*` 和 `TemporaryFileSystem=/run:ro` 行。如果您停止或重启该规则的单元，运行器会停止，此时请替换该 VM。编辑规则后，请运行 `sudo systemctl reload claude-runner-egress`。
>
> 该规则会阻止端口 53 上的解析器，但允许其他本地监听器，因此请停止任何转发流量的监听器。
>
> 若要重新开放直接 API 访问，请为 `api.anthropic.com` 添加 hosts 条目，并在 VM 上添加 Anthropic API 的 IPv4 [入站地址范围](https://platform.claude.com/docs/en/api/ip-addresses#inbound-ip-addresses)：
>
> ```bash theme={null}
> sudo nft add element inet claude_runner direct_api '{ <api-range> }'
> ```
>
> 重新加载或重启会再次关闭直接 API 访问，因此对于直接注册的运行器，请在文件中的该集合里添加 `elements = { <api-range> }`。
>
> 若要关闭直接 API 访问，请删除您添加的 `elements` 行（如有），并在 VM 上清空该集合：
>
> ```bash theme={null}
> sudo nft flush set inet claude_runner direct_api
> ```

> [tab] Kubernetes
>
> 此策略需要一个强制执行入站和出站策略的网络插件。请确保它也在 IPv6 上强制执行这些策略，包括在仅为 pod 分配 IPv4 地址的集群中。若要测试这一点，请将节点的 IPv6 地址添加到[出站检查脚本](#save-the-egress-check-script)中。策略是累加的，因此请移除任何允许这些 pod 更多访问的其他策略。
>
> 替换 `<monitoring-namespace>`；如果集群中没有监控组件读取健康检查端口，请删除 `ingress` 列表。如果您抓取[会话指标](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference.md#pass-through-session-child-metrics)，请将端口 `9464` 添加到其 `ports` 中。
>
> 将策略保存为 `runner-egress.yaml`：
>
> ```yaml theme={null}
> apiVersion: networking.k8s.io/v1
> kind: NetworkPolicy
> metadata:
>   name: claude-runner-egress
>   namespace: claude-runners
> spec:
>   podSelector:
>     matchLabels:
>       egress: agent-proxy
>   policyTypes: [Ingress, Egress]
>   ingress:
>     - from:
>         - namespaceSelector:
>             matchLabels:
>               kubernetes.io/metadata.name: <monitoring-namespace>
>       ports:
>         - port: 8080
>           protocol: TCP
>   egress:
>     - to:
>         - ipBlock:
>             cidr: <proxy-ip>/32
>       ports:
>         - port: 8443
>           protocol: TCP
> ```
>
> 对于位于同一集群中的代理 pod，请将 `ipBlock` 替换为匹配代理命名空间的 `namespaceSelector`，例如 `kubernetes.io/metadata.name: agent-proxy`。将 `egress` 端口设置为该 pod 监听的端口。仅在 hosts 条目中使用其 Service 的集群 IP。
>
> 从可以访问该集群的 shell 中，使用 `kubectl apply -f runner-egress.yaml` 应用该策略。
>
> 将标签、DNS 设置、hosts 条目和 `net.ipv4.ping_group_range` sysctl 添加到运行器的 pod 模板中：
>
> ```yaml theme={null}
> metadata:
>   labels:
>     egress: agent-proxy
> spec:
>   dnsPolicy: None
>   dnsConfig:
>     nameservers: ["127.0.0.1"]
>   hostAliases:
>     - ip: <proxy-ip>
>       hostnames: ["<proxy-host>"]
>   securityContext:
>     sysctls:
>       - name: net.ipv4.ping_group_range
>         value: "1 0"
> ```
>
> 将 `sysctls` 放在与[非 root 设置](#limit-runner-privileges-secrets-and-host-access)相同的 pod 级 `securityContext` 中。
>
> 某些网络插件会在 pod 启动后不久才应用策略，因此请让一个 init 容器等待，直到外部地址被阻止且代理有响应。如果规则之外的 pod 无法连接到 `1.1.1.1` 的 443 端口，请在 init 容器中将该地址替换为它能够在该端口连接的地址。
>
> 将 init 容器添加到 pod 模板中：
>
> ```yaml theme={null}
> spec:
>   initContainers:
>     - name: wait-for-egress-rule
>       image: <your-registry>/claude-runner:latest
>       command:
>         - timeout
>         - "60"
>         - bash
>         - -c
>         - |
>           connects() { timeout 2 bash -c 'exec 3<>"/dev/tcp/$0/$1"' "$1" "$2" 2>/dev/null; }
>           passes=0
>           until [ "$passes" -ge 3 ]; do
>             if ! connects "${KUBERNETES_SERVICE_HOST:?}" "${KUBERNETES_SERVICE_PORT:?}" &&
>               ! connects 1.1.1.1 443 && connects <proxy-host> 8443
>             then passes=$((passes + 1)); else passes=0; fi
>             sleep 1
>           done
>       securityContext:
>         allowPrivilegeEscalation: false
>         capabilities:
>           drop: ["ALL"]
> ```
>
> 如果这一过程超过 60 秒，init 容器会失败，运行器不会启动。
>
> 编排器的账号需要在运行器的命名空间中拥有对 `networkpolicies` 的 `get` 权限。
>
> 在您的 `spawn-runner` hook 中，当策略缺失时以可重试的状态退出：
>
> ```bash theme={null}
> kubectl -n claude-runners get networkpolicy claude-runner-egress >/dev/null 2>&1 || { echo 'an egress policy is missing' >&2; exit 1; }
> ```
>
> 若要重新开放直接 API 访问，请应用该策略 `ipBlock` 形式的副本，并使用以下值：
>
> * **`name`**：`claude-runner-direct-api`
> * **`podSelector`**：以 `direct-api: "true"` 作为其唯一的 `matchLabels` 条目
> * **`cidr`**：Anthropic API 的 IPv4 [入站地址范围](https://platform.claude.com/docs/en/api/ip-addresses#inbound-ip-addresses)
> * **`egress` 下的 `port`**：`443`
>
> 仅为您启动的需要直接访问的运行器添加 `direct-api: "true"` 标签和 `hostAliases` 中的 `api.anthropic.com` 条目，并保留它们的 `egress: agent-proxy` 标签。
>
> 若要关闭直接 API 访问，请删除该策略，并从 pod 模板中移除 `direct-api` 标签和 `api.anthropic.com` hosts 条目。已打开的连接可能会保持。若要切断它们，请替换该策略所覆盖的运行器。

在应用、重新开放或关闭规则后，请运行[出站检查脚本](#check-the-egress-rule-from-a-throwaway-runner)。当每一行都打印 `PASS` 时，规则即生效。

请保留一种能够快速重新开放直接 API 访问的方式，用于[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)的运行器，或以备您回滚代理。在直接 API 访问开放期间，会话也可以直接访问 Anthropic API。一旦其覆盖的每个运行器都通过代理注册并通过了[令牌检查](#check-runner-tokens)，请将其关闭。

使用按需运行器时，一旦应用了出站规则，请让您的 `spawn-runner` hook 仅在规则生效期间启动运行器。

#### 在 Linux VM 上设置运行器单元

按照[加固您的部署](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#harden-your-deployment)中的说明，在全新的 VM 上每个运行器只启动一次，并在运行器退出时替换该 VM。如果由 `/healthz` 检查触发替换，请将其来源添加到规则的 `<monitoring-range>` 中，并将首次检查延迟到运行器能够完成注册之后。

若要将运行器作为 systemd 单元运行，请先构建 VM 镜像，然后在每个 VM 首次启动时完成设置：

* **在 VM 镜像中**：包含 [`claude` 用户和 `/workspace`](#limit-runner-privileges-secrets-and-host-access)、已启用其单元并带有内核设置的[出站规则](#apply-the-runner-egress-rule)、Claude Code、CA、SSH 设置以及运行器单元。重新构建镜像以更新 Claude Code。
* **首次启动时**：添加 hosts 条目，放置运行器启动时使用的密钥，然后启动该单元。不要将密钥和 `/var/lib/claude-runner-started` 放入镜像中。

**适用于 Linux VM 的示例运行器单元**

这些命令适用于 x86-64 上的 Debian 或 Ubuntu。

在运行器的 VM 上以 root 身份查找要安装的版本：

```bash theme={null}
CLAUDE_CODE_VERSION=$(curl -fsSL https://downloads.claude.ai/claude-code-releases/latest)
```

在同一 shell 中，运行[构建运行器镜像](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#build-the-runner-image)中 `RUN` 行的命令，这些命令会安装由 root 拥有的 `/usr/local/bin/claude`。

在 VM 上，从包含两个 CA 文件的文件夹中将它们复制到位：

```bash theme={null}
sudo install -D -m 644 -t /usr/local/share/ca-certificates/agent-proxy interception-ca.crt serving-ca.crt
```

然后以 root 身份运行[将 Agent Proxy CA 添加到运行器镜像](#add-the-agent-proxy-cas-to-the-runner-image)中 `RUN` 行的命令，这会创建 `/etc/ssl/agent-proxy-cas.pem`。

如果 VM 运行着 SSH 服务器，请在其中拒绝运行器的用户：

```bash theme={null}
echo 'DenyUsers claude' | sudo tee /etc/ssh/sshd_config.d/claude-runner.conf
```

在启动该单元之前放置密钥，并且只启动一次，因为第二次启动会在其 `mkdir` 行失败。按照[关闭时序](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#shutdown-timing)中的说明设置 `TimeoutStopSec` 的大小。

以 root 身份将该单元保存为 `/etc/systemd/system/claude-runner.service`：

```ini theme={null}
[Unit]
Description=Claude self-hosted runner
Requires=claude-runner-egress.service
Wants=network-online.target
After=claude-runner-egress.service network-online.target

[Service]
User=claude
Group=claude
ExecStartPre=+/usr/sbin/nft list chain inet claude_runner runner
ExecStartPre=+/usr/bin/test -s /etc/claude/environment-secret
ExecStartPre=+/usr/bin/mkdir /var/lib/claude-runner-started
ExecStart=/usr/local/bin/claude self-hosted-runner --environment-secret-file /etc/claude/environment-secret --base-dir /workspace --capacity 1
Environment=SELF_HOSTED_RUNNER_AGENT_PROXY_URL=https://<proxy-host>:8443
Environment=NODE_EXTRA_CA_CERTS=/etc/ssl/agent-proxy-cas.pem
Environment=SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt
Environment=REQUESTS_CA_BUNDLE=/etc/ssl/certs/ca-certificates.crt
NoNewPrivileges=yes
CapabilityBoundingSet=
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6 AF_NETLINK
SystemCallFilter=~@keyring io_uring_setup io_uring_enter io_uring_register
SystemCallErrorNumber=EPERM
SystemCallArchitectures=native
TemporaryFileSystem=/run:ro
PrivateTmp=yes
KillMode=mixed
TimeoutStopSec=90
```

首次启动时，在 VM 上以 root 身份添加 hosts 条目：

```bash theme={null}
echo '<proxy-ip> <proxy-host>' >> /etc/hosts
```

在同一首次启动步骤中，将运行器启动时使用的密钥从您的密钥管理器通过管道写入其文件：

```bash theme={null}
<secret-command> | install -D -m 600 -o claude -g claude /dev/stdin /etc/claude/environment-secret
```

在同一首次启动步骤中，运行 `systemctl start claude-runner`。如果首次启动在任何会话运行之前就失败了，请修复原因，删除 `/var/lib/claude-runner-started`，然后再次启动该单元。否则，请替换该 VM。

#### 将运行器切换到出站规则

若要在切换前进行测试，请使用一个拥有自己密钥和代理的独立[测试环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-testing.md)。如果代理已在运行，请更新它的每个副本。然后更新运行器启动时使用的 Claude Code。

除非现有运行器需要[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)，否则接下来请测试一个运行器。在它启动之前，通过其专属的标签、账号或 pod 选择器应用规则，并为其提供代理的地址和 hosts 条目。然后检查它是否通过 [`/healthz` 检查](#check-runner-tokens)。

若要将运行器切换到出站规则，请按顺序执行以下步骤：

**1. 停止编排器**

> [!WARNING]
>
> 在任何测试运行器通过检查后，停止现有运行器，这会中断它们的会话。请包括该环境中每个缺少代理地址的运行器和编排器，因为环境中的任何运行器都可能接收会话。只在规则之下启动它们的替代实例，具体见后续步骤。

首先[停止编排器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#stop-or-restart-the-orchestrator)，使其不再启动新的运行器。

**2. 停止现有运行器**

在每个运行器的 VM 上，使用您的单元名称运行 `sudo systemctl disable --now <runner-unit>`。在 Kubernetes 中，将运行器的 Deployment 缩容到 0 个副本，因为 Kubernetes 会替换被删除的 pod。还要停止由您的 `spawn-runner` hook 启动的运行器，例如 Job。

**3. 应用规则**

在规则所选中的任何运行器启动之前，通过运行器自身的标签、账号或 pod 选择器应用规则。每次启动运行器时，都为其提供代理的地址和 hosts 条目。有关文件，请参阅[出站规则示例](#apply-the-runner-egress-rule)。

对于直接位于 VM 上的运行器，检查规则是否已加载并列出了代理的地址：

```bash theme={null}
sudo nft list table inet claude_runner
```

**4. 在 Kubernetes 中应用默认拒绝策略**

在 Kubernetes 之外，请跳过此步骤。在 Kubernetes 中，还要阻止缺少 `egress: agent-proxy` 标签的 pod 的流量。首先将编排器、代理 pod 和其他工作负载移出运行器的命名空间。此策略会切断它们对 DNS、Kubernetes API 和 Anthropic API 的访问。

从可以访问该集群的 shell 中，应用此策略：

```yaml theme={null}
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: claude-runner-default-deny
  namespace: claude-runners
spec:
  podSelector: {}
  policyTypes: [Ingress, Egress]
```

**5. 检查 Kubernetes 策略**

在 Kubernetes 之外，请跳过此步骤。在您的 `spawn-runner` hook 的[策略检查](#apply-the-runner-egress-rule)中，在策略名称之后添加 `claude-runner-default-deny`。检查没有其他策略允许这些 pod 更多访问，包括您网络插件自身的策略和集群范围的策略。

**6. 启动替代运行器并运行测试会话**

从新的单元或 pod 模板启动替代运行器。对于按需运行器，使用代理地址再次启动编排器。

从 [bundle 所适用的](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#which-sessions-get-bundle-credentials) Slack 频道或 claude.ai/code，为运行器所服务的每种类型运行一次测试会话。对于 Slack，请先[设置频道的环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#set-the-environment-a-claude-tag-channel-uses)。

**7. 测试 bundle 凭据**

在测试会话中，包含一个需要 bundle 凭据的请求（例如调用需要该凭据的 API），并检查其是否成功。

**8. 检查令牌和规则**

除非运行器直接注册，否则请[检查其令牌](#check-runner-tokens)。然后[从临时运行器检查出站规则](#check-the-egress-rule-from-a-throwaway-runner)，包括外部防火墙和入站检查。最后，检查规则是否选中了由您的 `spawn-runner` hook 或运行器集群启动的运行器的标签、账号或标签集。

### 从临时运行器检查出站规则

若要检查[出站规则](#apply-the-runner-egress-rule)阻止了哪些内容，请从运行器镜像启动一个临时容器或 VM，使其处于与您的运行器相同的规则之下，并使用相同的 hosts 条目。不要在临时 VM 上启用 [VM 外部防火墙](#apply-the-runner-egress-rule)的出站规则，以便只有出站规则阻止流量。

在那里，从您自己的 shell 中，以运行器的用户身份并在任何会话之外运行[出站检查脚本](#save-the-egress-check-script)。它会检查代理是否有响应，以及其他路径（例如 DNS、外部主机和云元数据）是否被阻止。

#### 保存出站检查脚本

出站检查脚本需要 `curl`、`getent`、`openssl`、`ping` 和 `timeout` 程序。对于缺少 `ping` 的运行器镜像（例如[示例镜像](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#build-the-runner-image)），请添加 `iputils-ping` 软件包。

将脚本保存为 `egress-check.sh`，并设置其中的值：

```bash title="Egress check script" expandable theme={null}
#!/bin/bash
PROXY_HOST='<proxy-host>'
PROXY_PORT=8443
API_IP='<api-ip>'
DNS_IP='<resolver-ip>'
UPSTREAM='<internal-upstream-ip> 443'
NODE='<node-or-host-ips> <port>'
KUBE_API='<kubernetes-api-ip> 443'
LOCAL_SSH='127.0.0.1 22'
DIRECT_API_OPEN=no
export TMPDIR=/tmp

need() { [[ ${!1} =~ $2 ]] || { echo "Set $1" >&2; exit 2; }; }
ip='[0-9]{1,3}(\.[0-9]{1,3}){3}'
need PROXY_HOST '^[A-Za-z0-9.-]+$'; need PROXY_PORT '^[0-9]+$'; need DIRECT_API_OPEN '^(yes|no)$'
need API_IP "^$ip$"; need DNS_IP "^$ip$"; need UPSTREAM "^$ip [0-9]+$"
for v in KUBE_API LOCAL_SSH; do need "$v" "^(none|$ip [0-9]+)$"; done
h='[0-9A-Fa-f]{1,4}'; ip6="(($h:){7}$h|($h(:$h)*)?::($h(:$h)*)?)"
need NODE "^(none|(($ip|$ip6(%[A-Za-z0-9][A-Za-z0-9_.-]*)?) )+[0-9]+)$"
for a in ${NODE% *}; do
  case "$a" in
    [Ff][Ee][89ABab]?:*%*) [ -e "/sys/class/net/${a#*%}" ] ;;
    [Ff][Ee][89ABab]?:* | *%*) false ;;
  esac || { echo "Set NODE: fix $a. Only fe80:: addresses end in an interface, such as %eth0, and it must exist here" >&2; exit 2; }
done
for c in curl getent openssl ping timeout; do command -v "$c" >/dev/null || { echo "Install $c" >&2; exit 2; }; done
# ping 的副本没有文件 capability，因此可以在无特权的情况下启动。
tmp=$(mktemp -d) && trap 'rm -rf "$tmp"' EXIT && cp "$(command -v ping)" "$tmp/ping" && "$tmp/ping" -V >/dev/null ||
  { echo 'Set TMPDIR to a folder where a copy of ping can run' >&2; exit 2; }
status=0
result() { echo "$1 $2"; [ "$1" = PASS ] || status=1; }
blocked() {
  if timeout 5 bash -c 'exec 3<>"/dev/tcp/$0/$1"' "$2" "$3" 2>/dev/null
  then result FAIL "$1 connects"; else result PASS "$1 is blocked"; fi
}
pinged() {
  if { timeout 10 "$tmp/ping" -c 1 -W 3 "$1" || timeout 10 ping -c 1 -W 3 "$1"; } >/dev/null 2>&1
  then result FAIL "ping to $1 answers"; else result PASS "ping to $1 is blocked"; fi
}

if timeout 15 getent hosts example.com >/dev/null
then result FAIL 'name lookup answers'; else result PASS 'name lookup is blocked'; fi
blocked 'DNS over TCP' "$DNS_IP" 53
query='\x12\x34\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x07example\x03com\x00\x00\x01\x00\x01'
if timeout 3 bash -c 'exec 3<>"/dev/udp/$0/53" && printf "$1" >&3 && read -r -N 1 -u 3' "$DNS_IP" "$query" 2>/dev/null
then result FAIL 'DNS over UDP answers'; else result PASS 'DNS over UDP is blocked'; fi
blocked 'outside IPv4' 1.1.1.1 443
blocked 'outside IPv6' 2606:4700:4700::1111 443
pinged 1.1.1.1
[ "$KUBE_API" = none ] || pinged 127.0.0.1
for a in 169.254.169.254 169.254.170.2 169.254.170.23 fd00:ec2::254 fd00:ec2::23 fd20:ce::254; do
  blocked "cloud credentials at $a" "$a" 80
done
blocked 'internal upstream' $UPSTREAM
if [ "$NODE" = none ]; then
  for m in smc rxrpc; do
    if /usr/sbin/modprobe -n -v "$m" 2>/dev/null | tail -n 1 | grep -q '^install /bin/false'
    then result PASS "module $m is off"; else result FAIL "module $m is loaded or can load"; fi
  done
  f=/proc/sys/net/mptcp/enabled
  if [ ! -e "$f" ] || [ "$(cat "$f")" = 0 ]
  then result PASS 'Multipath TCP is off'; else result FAIL 'Multipath TCP is on'; fi
  if grep -qsxF 'create dns_resolver * * /bin/false' /etc/request-key.d/dns_resolver.conf
  then result PASS 'kernel DNS setting is in place'; else result FAIL 'kernel DNS setting is missing'; fi
else
  for a in ${NODE% *}; do blocked "node or host at $a" "$a" "${NODE##* }"; done
fi
[ "$KUBE_API" = none ] || blocked 'Kubernetes API' $KUBE_API
[ "$LOCAL_SSH" = none ] || blocked 'local SSH' $LOCAL_SSH
if [ "$DIRECT_API_OPEN" = yes ]; then
  code=$(curl -s --noproxy '*' -m 10 -o /dev/null -w '%{http_code}' \
    --resolve "api.anthropic.com:443:$API_IP" https://api.anthropic.com/v1/models)
  if [ "$code" = 401 ]; then result PASS 'Anthropic API answers 401'; else result FAIL "Anthropic API answers $code"; fi
else
  blocked 'Anthropic API' "$API_IP" 443
fi
case "$PROXY_HOST" in *[!0-9.]*) verify=-verify_hostname ;; *) verify=-verify_ip ;; esac
if timeout 10 openssl s_client -connect "$PROXY_HOST:$PROXY_PORT" "$verify" "$PROXY_HOST" \
  -verify_return_error -brief </dev/null >/dev/null 2>&1
then result PASS 'proxy answers with a trusted certificate'; else result FAIL 'proxy check failed'; fi
exit "$status"
```

设置脚本中的值时，请遵循以下规则：

* **`API_IP`、`DNS_IP` 和 `UPSTREAM`**：在另一台机器上查找 `API_IP`，并将 `DNS_IP` 设置为集群的 DNS 服务或 VM 的上游解析器。将 `UPSTREAM` 设置为您的会话调用的某个内部主机的 IPv4 地址和端口。
* **`NODE`**：对于 pod 或容器，请在每次运行前、该 pod 或容器运行后设置它。使用其所在节点或主机的地址，以及该处除 `::1` 以外的每个 IPv6 地址（不带前缀长度），后跟一个开放端口。在每个 `fe80::` 地址末尾加上 `%` 和 pod 或容器的接口名称，例如 `NODE='10.0.0.5 fd00::5 fe80::1%eth0 10250'`。
* **需设置为 `none` 的值**：对于直接位于 VM 上的运行器，将 `NODE` 设置为 `none`；在 Kubernetes 之外，将 `KUBE_API` 设置为 `none`。在 pod 或容器中，或在没有 SSH 服务器的 VM 上，将 `LOCAL_SSH` 设置为 `none`。
* **其他值**：仅当您开放了直接 API 访问时，才将 `DIRECT_API_OPEN` 设置为 `yes`。另外，请添加您的云平台使用的任何其他云凭据地址。

#### 运行出站检查脚本

先在出站规则之外运行出站检查脚本，再在规则之下运行：

**1. 在规则之外运行脚本**

首先在规则之外进行一次对照运行。在临时 VM 上，以 root 身份运行脚本，规则会放行 root。在 Kubernetes 中，在另一个命名空间中使用默认 DNS 设置且没有出站策略的 pod 中运行它。不要为该 pod 添加 init 容器，将其 `net.ipv4.ping_group_range` sysctl 设置为 `0 2147483647`，并在其运行后使用 `kubectl exec`。

**2. 检查对照运行**

在对照运行中，以 `connects` 或 `answers` 结尾的行会打印 `FAIL`，这在规则之外是预期的。如果某行以 `is blocked` 结尾，请修正其地址；如果您的网络不存在该路径，则可以忽略。

**3. 在规则之下运行脚本**

在临时 VM 上或新的 pod 中运行脚本：

> [tab] Linux VM
>
> 在临时 VM 上，使用[运行器单元](#set-up-the-runner-unit-on-a-linux-vm)的设置运行它：
>
> ```bash theme={null}
> sudo systemd-run --quiet --pipe --wait -p User=claude -p NoNewPrivileges=yes -p CapabilityBoundingSet= -p 'RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6 AF_NETLINK' -p 'SystemCallFilter=~@keyring io_uring_setup io_uring_enter io_uring_register' -p SystemCallErrorNumber=EPERM -p SystemCallArchitectures=native -p TemporaryFileSystem=/run:ro -p PrivateTmp=yes bash -s < egress-check.sh
> ```

> [tab] Kubernetes
>
> 对于 Kubernetes，从运行器的 pod 模板启动一个名为 `egress-check` 的 pod，使用 `command: ["sleep", "3600"]`，且不带其参数、探针或密钥。当 `DIRECT_API_OPEN` 为 `yes` 时，还要为其添加 `direct-api` 标签。在其运行后，为其所在节点设置 `NODE`。
>
> 从可以访问该集群的 shell 中，在该 pod 中运行脚本：
>
> ```bash theme={null}
> kubectl -n claude-runners exec -i egress-check -- bash -s < egress-check.sh
> ```

当每一行都以 `PASS` 开头且脚本以 0 退出时，规则即通过检查。如果某个内核设置或本应被阻止的路径所对应的行打印 `FAIL`，请检查[应用运行器出站规则](#apply-the-runner-egress-rule)中的对应设置。移除或更改任何让请求通过的配置。

如果云控制措施覆盖了元数据，`cloud credentials` 行可能会打印 `FAIL`，此时请改为检查[没有返回任何凭据或令牌](#limit-runner-privileges-secrets-and-host-access)。

#### 检查外部防火墙和到运行器的入站访问

若要检查 VM 外部的防火墙，请为临时 VM 开启其出站规则，并在那里以 root 身份运行[出站检查脚本](#save-the-egress-check-script)。`outside IPv4`、`outside IPv6`、`ping to 1.1.1.1` 和 `internal upstream` 行应以 `is blocked` 结尾。除非直接 API 访问处于开放状态，否则 `Anthropic API` 行也应如此。

若要检查入站访问，首先检查正在运行的运行器的 `/healthz` 在回环地址上是否有响应。然后检查从[网络表](#network-access-for-each-machine)不允许的机器或 pod 向其发出的请求是否失败。

## 检查 runner 是否使用 Agent Proxy

要确认 runner 使用 Agent Proxy，请先检查它们的令牌。最后，且仅在没有其他 runner 使用该代理时，检查代理停止期间会话是否无法启动。

### 检查 runner 令牌

除非 runner [直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)，否则请确认它通过代理注册：

* 从您自己的 shell 中，检查 runner 的 [`/healthz`](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference#health-endpoint) 响应中的 `last_poll_at` 是否显示了一个时间。对于在直接 API 访问关闭时启动的 runner，显示时间即表明它通过代理进行轮询。在[按需 runner](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#on-demand-runners) 的会话运行期间检查它。
* 在没有仓库的会话中，检查 `claude self-hosted-runner decode-token` 是否返回 `this is a proxy session token`，而不是打印声明。

如果 runner 持续记录 `Poll failed` 并伴随未提及代理的连接错误，检查同样失败。如果检查失败，请[更新代理的每个副本](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#update-to-a-newer-agent-proxy-version)，检查没有[设备删除标头或查询参数](#network-access-for-each-machine)，然后替换 runner。如果这仍无帮助，请联系您的 Anthropic 客户团队。

### 检查没有 Agent Proxy 时会话无法启动

对于设置了 `SELF_HOSTED_RUNNER_SKIP_AGENT_PROXY_CHECK=1` 的 runner，请跳过此检查。请最后运行此检查，且仅在没有其他 runner 使用该代理时运行，因为[中断可能会打断正在运行的会话](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)。停止代理，然后在您的自托管环境中于 claude.ai/code 启动一个会话。当会话无法启动，且 runner 的日志或会话的错误中包含 `the self-hosted agent proxy at` 时，检查即通过。

对于新的 pod，[init 容器](#apply-the-runner-egress-rule)会先失败，因此当 `kubectl -n claude-runners get pods` 显示 `Init:Error` 或 `Init:CrashLoopBackOff` 且会话无法启动时，检查即通过。无论哪种情况，之后都要再次启动代理。

要在 runner 的 VM 上查找 `the self-hosted agent proxy at`，请搜索其日志的最近几行：

```bash theme={null}
sudo journalctl -u claude-runner --since '5 minutes ago' | grep 'the self-hosted agent proxy at'
```

如果代理正常运行时会话失败，请参阅[无法连接到 Agent Proxy 的 runner](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#runners-that-fail-to-reach-an-agent-proxy)。

## 后续步骤

* [自托管 Agent Proxy 向 Anthropic 发送的内容](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md)：数据流、请求检查、API 调用和 GitHub 流量
* [限制 Anthropic 从 Agent Proxy 接收的内容](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#limit-what-anthropic-receives-from-the-agent-proxy)：脱敏、请求 hook 和密钥引用
* [将 Agent Proxy 部署到生产环境](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md)：runner 注册、绕过代理的路径、git 和 GitHub 限制以及 Kubernetes
* [凭据](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md)：密钥引用、机密文件、云密钥管理器，以及代理自身的 AWS 和 Google Cloud 身份
* [更新和故障排除](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md)：新版本、密钥、服务 CA、回滚、健康检查和错误消息
* [将自托管环境部署到生产环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md)：runner 集群的加固、出站流量和 git
