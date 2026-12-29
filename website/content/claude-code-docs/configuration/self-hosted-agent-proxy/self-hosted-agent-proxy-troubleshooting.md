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

# 更新自托管 Agent Proxy 及故障排除

> 更新或回滚自托管 Agent Proxy，应对密钥泄露或机器暴露，并查找代理显示的错误。

更新正在运行的[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy)，替换其 Agent Proxy 密钥或其服务证书颁发机构（CA），或回滚更新。如需处理安全事件，请转到[应对 Agent Proxy 密钥泄露](#respond-to-a-leaked-agent-proxy-key)或[应对 Agent Proxy 机器暴露](#respond-to-an-exposed-agent-proxy-machine)。如果代理、runner 或会话出现故障，请参阅[自托管 Agent Proxy 故障排除](#troubleshoot-the-self-hosted-agent-proxy)。

## 更新 Agent Proxy 或替换其密钥

要更新 Agent Proxy，请更新其 Claude Code。每个 Claude Code 版本固定一个代理版本及其 SHA-256，在该版本缺失时下载它，并拒绝哈希不一致的版本。代理只有在重启时才会更换版本。

首先[检查是否原地更新代理](#check-whether-to-update-the-agent-proxy-in-place)。然后[更新到较新版本](#update-to-a-newer-agent-proxy-version)或[替换 Agent Proxy 密钥](#replace-the-agent-proxy-key)。除非是为了[回滚](#roll-back-an-agent-proxy-update)，否则不要将代理切换到较旧的 Claude Code。

> [!WARNING]
>
> 如果您的[机密文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secrets-file-entries)中有 `identity:` 条目，较新的代理可能会允许当前代理所拒绝的云调用，包括 AWS 写入和密钥读取。在原地更新或设置新代理之前，请将该条目的主机以及代理云身份的授权限制在代理和会话所需的范围内。同时设置用于[阻止危险云调用](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)的变量。

## 检查是否原地更新 Agent Proxy

仅当 Agent Proxy 满足以下条件时，才原地更新它（保留其账户、密钥路径、设置和 CA）：

* 除 root 和代理的账户外，没有其他账户能够更改代理的程序、设置和[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)。如果另一个非 root 账户控制着代理，也不要为该代理颁发新的 Agent Proxy 密钥。
* 其账户是仅为该代理服务的非 root 账户，没有 `sudo`，也不属于赋予 root 权限的组，包括通过 unit 的 `Group=` 或 `SupplementaryGroups=` 获得的组。[unit](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#write-the-agent-proxy-service) 是代理的 systemd 服务文件。
* 其 unit 和 drop-in 不以 root 身份运行任何内容。请检查 `PermissionsStartOnly` 以及包含 `+` 或 `!` 的 `Exec` 前缀。

否则，请在一台独立的机器上[设置新代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#set-up-the-self-hosted-agent-proxy)。除非旧代理[可能已暴露](#respond-to-an-exposed-agent-proxy-machine)，否则请保持其运行（连同其账户、文件和密钥），直到某个 runner 的会话已通过新代理成功运行。

## 更新到较新的 Agent Proxy 版本

先更新代理的每个副本，再更新其 runner。如果您的机密文件中有 `identity:` 条目，请[先限制其云访问](#update-the-agent-proxy-or-replace-its-key)。在 Kubernetes 中，发布包含新 Claude Code 的新代理镜像，并[等待发布完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。要更新 runner，请将其替换为包含新 Claude Code 的 runner，然后[检查它是否使用代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#check-that-runners-use-the-agent-proxy)。替换正在运行的 runner 会中断其会话。

在代理的 VM 上，请在您自己的终端中、以您自己的登录身份运行以下命令。这些命令以代理的账户运行 unit 的 `ExecStart` 中的 `claude`，因此请使用您的 unit 的账户和路径：

**1. 记录当前版本**

打印版本，并将其与 unit、设置、请求 hook 以及文件所有者和权限模式一起记录下来，以备回滚：

```bash theme={null}
sudo -u agent-proxy -H /var/lib/agent-proxy/.local/bin/claude --version
```

以 root 身份将 unit、其 drop-in，以及它所指定的任何 hooks 文件夹或 `EnvironmentFile=` 文件的副本保存在只有 root 可读写的文件夹中。不要包含密钥和 CA 文件。

**2. 更新 Claude Code**

更新代理账户的 Claude Code：

```bash theme={null}
sudo -u agent-proxy -H /var/lib/agent-proxy/.local/bin/claude update
```

它会打印 `Successfully updated from` 以及旧版本和新版本。

**3. 下载新的代理版本**

使用与 [`doctor`](#health-checks-for-the-agent-proxy) 相同的密钥文件和企业出站代理设置。如果 unit 设置了 `XDG_DATA_HOME` 环境变量，请在此处以及运行 `doctor` 时在 `-H` 之后添加 `env XDG_DATA_HOME=<path>`。

下载新 Claude Code 所固定的代理版本：

```bash theme={null}
sudo -u agent-proxy -H /var/lib/agent-proxy/.local/bin/claude self-hosted-agent-proxy download --key-file /etc/agent-proxy/agent-proxy-key
```

它会打印 `downloaded` 或 `already cached:`。正在运行的代理在重启前会保持其版本。

**4. 重启并检查代理**

在重启期间启动的 runner 可能无法注册并退出。如果代理停机时间[超过 runner 的租约](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)，runner 可能会退出并中断其会话。

在代理的 VM 上重启代理：

```bash theme={null}
sudo systemctl restart agent-proxy
```

检查此 `/readyz` 请求是否在约 30 秒内打印 `200`：

```bash theme={null}
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8081/readyz
```

运行 `doctor`，并检查其 `pinned version:`、`API:` 和 `proxy on this machine` 行是否显示对勾：

```bash theme={null}
sudo -u agent-proxy -H /var/lib/agent-proxy/.local/bin/claude self-hosted-agent-proxy doctor --key-file /etc/agent-proxy/agent-proxy-key
```

如果某项检查失败，请参阅[来自 Agent Proxy 的错误](#errors-from-the-agent-proxy)。在某个 runner 的会话已通过更新后的代理成功运行之前，请在磁盘上保留旧的 Claude Code 和代理版本。

如果您使用以下功能，更新后也请检查它们：

* **请求 hook**：重复[安装请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#install-a-request-hook) 的第 4 步和第 5 步。
* **[Anthropic 托管的 git](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#use-the-anthropic-git-proxy)**：从会话中推送到一个临时分支。
* **对危险云调用的阻止**：重启后，在代理的日志中查找 [`agent_proxy_dangerous_cloud_calls_blocked` 行](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)。

如果请求开始因 TLS 错误、502 或 403 而失败，请参阅[新的或已更新的 Agent Proxy 出现 TLS 故障](#tls-failures-with-a-new-or-updated-agent-proxy)。

## 替换 Agent Proxy 密钥

如果您的 Agent Proxy 密钥可能已泄露，请按照[应对 Agent Proxy 密钥泄露](#respond-to-a-leaked-agent-proxy-key)操作。对于计划内的替换，请仅在新密钥就位且 [`doctor`](#health-checks-for-the-agent-proxy) 的 `API:` 行通过后再撤销旧密钥。在颁发新密钥之前，请准备好写入密钥的命令或脚本，并确认它写入密钥的位置。

**1. 放置新密钥**

遵循适用于您平台的密钥规则：

> [tab] Linux VM
>
> 使用[颁发和放置 Agent Proxy 密钥](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#issue-and-place-the-agent-proxy-key)中的规则和密钥脚本，并写入现有文件。
>
> 在您自己的终端中启动脚本，然后颁发密钥，并在脚本提示时粘贴它：
>
> ```bash theme={null}
> sudo -u agent-proxy bash /usr/local/sbin/save-agent-proxy-key
> ```
>
> 脚本会打印 `Saved`。如果旧密钥本来就是错误的、已过期或已撤销，请接着[重启代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)。

> [tab] Kubernetes
>
> 确认集群仍满足[代理 pod 的两个条件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#run-the-agent-proxy-in-a-kubernetes-pod)。将密钥放入[新的 Secret](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#place-an-agent-proxy-key-in-a-pod)，让 pod 指向它，并发布更改后的 pod spec。如果代理停机时间[超过 runner 的租约](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)，runner 可能会退出并中断其会话。在检查密钥之前，请[等待发布完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。

**2. 检查新密钥**

按照 [Agent Proxy 健康检查](#health-checks-for-the-agent-proxy)中的说明运行 `doctor`，例如在代理的 VM 上使用以下命令：

```bash theme={null}
sudo -u agent-proxy -H /var/lib/agent-proxy/.local/bin/claude self-hosted-agent-proxy doctor --key-file /etc/agent-proxy/agent-proxy-key
```

检查其 `API:` 行是否以 `answered and took the agent proxy key` 结尾。如果不是，请参阅[来自 Agent Proxy 的错误](#errors-from-the-agent-proxy)。

**3. 撤销旧密钥**

在 [**Organization settings > Cloud environments**](https://claude.ai/admin-settings/cloud-environments) 中撤销旧密钥。在 VM 上，代理通常随后会在不重启的情况下切换到新密钥。切换期间，`/readyz` 可能会短暂返回 503。

**4. 检查代理是否就绪**

在代理的机器上，检查 `/readyz` 是否稳定返回 `200`：

```bash theme={null}
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8081/readyz
```

对于以 `/readyz` 作为就绪探针的 pod，您也可以改为[列出 pod](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。在撤销旧密钥两分钟后，检查每个 pod 是否已就绪。

## 替换 Agent Proxy 的服务 CA

要续期监听器证书，请同时替换服务 CA，因为 [CA 脚本](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#make-the-agent-proxy-cas-and-listener-certificate)会删除该 CA 的密钥。将 `DEST` 设置为一个新文件夹来运行该脚本，完成后删除该文件夹。仅使用新的 `serving-ca.crt`、`tls.crt` 和 `tls.key`。要替换拦截 CA，仅使用新的 `interception-ca.pem` 和 `interception-ca.crt`。

替换任一 CA 都必须满足以下条件：

* **先建立信任**：[在每个 runner 上将新 CA 添加到旧 CA 旁边，并检查其指纹](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#trust-the-cas-of-a-self-hosted-agent-proxy)。在使用新文件重启代理之前，请替换正在运行的 runner（这会中断其会话），使每个 runner 启动时都信任两个 CA。
* **保留回退途径**：保留旧文件，直到某个会话通过代理成功运行。然后删除它们，并从 runner 中移除旧 CA。
* **在 pod 中**：使用 [pod 的 `DEST` 和 `OWNER` 值](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy#requirements-for-the-agent-proxy-pod)，将新文件放入[新的 Secret](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#place-an-agent-proxy-key-in-a-pod)，让 pod 指向它，并[等待发布完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。

在 VM 上，将脚本中的 `PROXY_SAN` 设置为 runner 所连接的地址。每个 runner 都信任新 CA 后，请按以下步骤操作：

**1. 复制新文件**

以 root 身份使用 `cp -a --backup=simple --suffix=-old` 将该 CA 的新文件复制到 `/etc/agent-proxy`，这会保留每个旧文件，并在其名称后添加 `-old`。只运行一次复制，因为再次运行会覆盖这些文件。

**2. 重启并检查代理**

[重启代理](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)，并重复[启动并检查 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#start-and-check-the-agent-proxy) 中的检查。如需回退，请将每个 `-old` 文件重命名覆盖新文件，然后再次重启代理。

然后删除新文件夹，因为其中仍包含私钥。

如果代理的地址发生变化，请使用包含新地址的证书重复[将 runner 指向 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#point-runners-at-the-agent-proxy)。

## 应对 Agent Proxy 密钥泄露

如果您的 Agent Proxy 密钥可能已泄露，请先撤销它。然后替换该密钥以及适用于其环境中会话的已保存凭据，无论这些凭据位于 [Claude Tag bundle](https://claude.com/docs/claude-tag/concepts/glossary#bundle) 中，还是在没有 bundle 的情况下添加的。如果可能暴露的不止是密钥，例如代理的其他文件、其 Kubernetes Secret 或其云身份，请改为按照[应对 Agent Proxy 机器暴露](#respond-to-an-exposed-agent-proxy-machine)操作。

**1. 撤销泄露的密钥**

在 [**Organization settings > Cloud environments**](https://claude.ai/admin-settings/cloud-environments) 中撤销该密钥。在新密钥就位之前，通过代理的请求可能会失败，并且 [runner 可能会退出](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#outages-for-runners-that-register-through-the-agent-proxy)。

**2. 放置新密钥**

按照[替换 Agent Proxy 密钥](#replace-the-agent-proxy-key)的第 1 步和第 2 步操作，然后运行该节第 4 步中的 `/readyz` 检查。

**3. 轮换已保存的凭据**

找到每个[适用于该密钥所在环境中会话的 bundle](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#which-sessions-get-bundle-credentials)，以及每个适用于这些会话的[在没有 bundle 的情况下添加的连接器](https://claude.com/docs/claude-tag/admins/attach-to-scope#add-a-single-connector-repository-plugin-or-skill)。对于其中保存的每个密钥和 OAuth 登录，在颁发它的服务处进行轮换。然后保存新值，或重新登录。

### 应对 Agent Proxy 机器暴露

如果可能暴露的不止是 Agent Proxy 密钥，例如代理的其他文件、Kubernetes Secret 或云身份，请将代理拥有或见过的所有内容都视为已暴露。要替换代理，请按以下步骤操作：

**1. 切断旧代理**

对每个[环境密钥](https://code.claude.com/docs/zh-CN/self-hosted-environments#key-concepts)执行[疑似遭到入侵后的步骤](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#after-a-suspected-compromise)，但暂不启动新的 runner。

然后撤销 Agent Proxy 密钥。接下来，关闭旧代理，并移除其云身份的访问权限。

**2. 轮换凭据**

轮换旧代理能够读取的凭据。包括 bundle 凭据、每个[在没有 bundle 的情况下添加的连接器](https://claude.com/docs/claude-tag/admins/attach-to-scope#add-a-single-connector-repository-plugin-or-skill)的凭据，以及[会话通过它发送的](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#where-a-session%E2%80%99s-authorization-header-goes)登录凭据。

**3. 设置新代理**

在新的 [VM](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#set-up-the-self-hosted-agent-proxy) 或 [pod](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#run-the-agent-proxy-in-a-kubernetes-pod) 上设置新代理，使用新密钥、新 CA，如有需要还使用新的云身份。不要重复使用旧代理的文件或备份。从保存在旧机器之外的副本重新应用您的设置和[请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#request-hooks)。先从新的 runner 中移除旧 CA，最后再启动它们。

## 回滚 Agent Proxy 更新

在回滚之前，请重新开放 runner [对 Anthropic API 的直接访问](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#runner-traffic-that-skips-the-agent-proxy)。在开放期间，会话也可以直接访问 Anthropic API。在[直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)的 runner 上，会话仍通过代理，但所用令牌在没有代理的情况下也能使用。关于何时再次关闭直接 API 访问，请参阅[应用 runner 出站规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)。

将更新前所做的记录与代理机器的当前状态进行核对。然后一并恢复所记录的版本、unit、设置、请求 hook 以及文件所有者和权限模式。

回滚有以下限制：

* **版本**：必须是 Anthropic 仍提供下载的版本。在 VM 上，请在停止代理之前下载它，或使用 VM 上仍保留的版本。pod 会在启动时下载代理。
* **密钥文件**：在 VM 上，保持密钥、`interception-ca.pem` 和 `tls.key` 归代理的账户所有，权限模式为 600。
* **脱敏设置**：启用[脱敏设置](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#redact-or-strip-header-and-query-values)时，不要回滚到设置该项之前的版本，因为较旧的代理可能会忽略它并发送真实值。
* **对危险云调用的阻止**：如果恢复操作移除或更改了[用于这些阻止的变量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#block-dangerous-cloud-calls-from-the-proxy%E2%80%99s-identity)，请在重启前重新设置它。较旧的代理可能会忽略它，因此请依靠代理云身份的权限以及[已保存的云凭据](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#where-the-agent-proxy-gets-credentials)的权限作为限制。检查重启后代理的日志中是否有新的 `agent_proxy_dangerous_cloud_calls_blocked` 行。如果没有，则这些阻止处于关闭状态。

在 VM 或 Kubernetes 中恢复所记录的版本：

* **在 VM 上**：将保存的文件复制回来，删除记录之后添加的任何 drop-in，然后运行 `sudo systemctl daemon-reload`。以代理的账户使用您记录的版本运行 `claude install <version>`，然后重复[更新](#update-to-a-newer-agent-proxy-version)的第 3 步和第 4 步。
* **在 Kubernetes 中**：将[之前的镜像摘要](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#replicas-and-secrets-for-the-agent-proxy-pod)放回 Deployment，发布更改后的 pod spec，并[等待发布完成](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#wait-for-an-agent-proxy-rollout-to-finish)。

## 自托管 Agent Proxy 故障排除

当[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy)、runner 或会话出现故障时，请先进行[健康检查](#health-checks-for-the-agent-proxy)，然后在本页中搜索您看到的错误文本。对于通过代理注册的 runner 上的错误，请参阅[通过 Agent Proxy 注册的 runner 上的错误](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#errors-on-runners-that-register-through-the-agent-proxy)。

## Agent Proxy 健康检查

要查看 Agent Proxy 是否正常工作，请在代理的机器上以代理的账户运行以下检查：

* **就绪状态**：一旦 Anthropic 接受了来自代理的[心跳](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#calls-the-agent-proxy-makes-for-itself)，`curl http://127.0.0.1:8081/readyz` 就会返回 200。心跳开始失败后，它可能在最多 90 秒内继续返回 200。对于持续的 503，请参阅[来自 Agent Proxy 的错误](#errors-from-the-agent-proxy)。
* **`doctor`**：以代理的账户、通过其 `claude` 的完整路径运行 `claude self-hosted-agent-proxy doctor`。如果从您自己的登录身份运行，它会报告在该情况下预期会出现的失败。根据代理的运行位置设置 `doctor`：
  * **在 VM 上**：当 unit 设置了 `SELF_HOSTED_AGENT_PROXY_KEY_FILE` 时，使用 `--key-file <path>` 传入相同的路径。
  * **在位于企业出站代理之后的 VM 上**：当 unit 设置了 `HTTPS_PROXY` 或 `NO_PROXY` 时，还要在代理账户的 `~/.claude/settings.json` 中的 `env` 下设置相同的值，`doctor` 会读取该文件。确保该文件仅可由代理的账户读取。请在您自己的终端中写入这些值，不要将它们放在命令行上，因为出站代理 URL 可能包含密码。
  * **在 Kubernetes 中**：在代理的容器内运行 `doctor`。当 pod 无法访问 `downloads.claude.ai` 时，其更新主机行会失败，这是预期行为。
* **流量**：代理的日志是输出到标准错误或 `SELF_HOSTED_AGENT_PROXY_LOG_FILE` 所指定文件中的 JSON 行。对于代理读取并完成转发的每个请求，查找一条 `agent_proxy_forward_complete` 行。例外情况是[代理中继的 GitHub 流量](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-data.md#github-traffic-the-proxy-relays)以及到 Anthropic API 的 WebSocket 连接。

### Agent Proxy 的常见问题

请检查您的 Agent Proxy 设置是否存在以下各项问题：

* **从错误的机器进行检查**：请从代理的机器（而非您自己的计算机）检查 Anthropic API 和 Agent Proxy 密钥。环境的 `allowed_source_cidrs` 地址列表可以将该环境限制为其中列出的出站地址，例如代理和编排器的地址。要添加地址，请联系设置该列表的组织管理员，或联系您的 Anthropic 客户团队。
* **过于宽泛的内部规则**：允许内部流量的规则可能会将监听器向整个网络开放。请将其限制为 runner 的实际源地址范围。

## Runner 无法连接到 Agent Proxy

在每个会话开始之前，配置了代理地址的 runner 会尝试在 5 秒内连接到代理并完成 TLS 握手，如果无法完成，则使该会话失败。消息中包含 `reach the self-hosted agent proxy at`、代理的主机和端口以及原因。

要修复该故障，请根据消息中的原因进行相应检查：

* **连接失败**：检查代理是否正在运行，以及此 runner 能否解析其主机名并访问其端口。如果没有 DNS，请参阅[将 runner 切换到出站规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#switch-runners-to-the-egress-rule)。
* **证书或 TLS 握手失败**：检查该端口是否为代理的 TLS 端口。检查监听器证书 `tls.crt` 或 [TLS 终结器](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#tls-terminators-in-front-of-a-self-hosted-agent-proxy)的证书是否包含代理地址中的主机且未过期。同时检查 runner 是否[信任两个 CA](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#trust-the-cas-of-a-self-hosted-agent-proxy)。
* **此 runner 无法使用其 CA 或客户端证书文件**：检查每个文件是否为有效的 PEM，以及客户端密钥是否与客户端证书匹配。

通过代理注册或轮询的 runner 可能会记录 `on the way through the self-hosted agent proxy at` 或 `refused the connection (no readable reply)`。如果出现这种情况，请执行相同的检查。

### Agent Proxy 停机后会话一直处于排队状态

在小型[固定规模的 runner 集群](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#scale-the-fleet)上，一旦每个 runner 都使会话失败，会话可能会一直处于排队状态。请先恢复代理或修复证书，然后替换一个 runner。

## 来自 Agent Proxy 的错误

对于设置期间的错误，请先查看 [Agent Proxy 设置失败时](#if-agent-proxy-setup-fails)。Agent Proxy 或其后的会话可能会因以下错误而失败：

* **错误、已过期或已撤销的 Agent Proxy 密钥**：Anthropic 会拒绝它，`/readyz` 返回 503。如果密钥可能已泄露，请按照[应对 Agent Proxy 密钥泄露](#respond-to-a-leaked-agent-proxy-key)操作。否则，请按照[替换 Agent Proxy 密钥](#replace-the-agent-proxy-key)操作，然后重启代理。
* **`is not available for organizations with restricted compliance settings`**：您组织的合规设置不允许使用该代理，例如当您的组织已[启用 HIPAA](https://code.claude.com/docs/zh-CN/legal-and-compliance.md#healthcare-compliance-baa)、[客户管理的加密密钥](https://platform.claude.com/docs/en/manage-claude/cmek)（CMEK）或 [FERPA 设置](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy#bundle-and-compliance-limits-of-the-agent-proxy)时。请联系您的 Anthropic 客户团队。
* **提示代理版本 `is no longer supported` 的错误**：Anthropic 不再为该版本的代理提供服务。请按照[更新 Agent Proxy 或替换其密钥](#update-the-agent-proxy-or-replace-its-key)中的说明更新代理。

### Agent Proxy 心跳被拒绝，状态码为 401 或 403

当 `/readyz` 返回 503 且代理的日志显示心跳被拒绝、状态码为 401 或 403 时，请使用 `doctor` 查找原因。按照 [Agent Proxy 健康检查](#health-checks-for-the-agent-proxy)中的说明运行 `claude self-hosted-agent-proxy doctor`，并查看其 `API:` 行。如果该行通过，请联系您的 Anthropic 客户团队。

如果该行失败，请根据其消息采取相应的修复措施。对于 `refused to trade the agent proxy key`，请以 `deleted or different environment:` 之后的原因为准，因为其之前的文本列出了多种原因：

* **密钥错误、已过期、已撤销或无法识别**：该行显示 `refused the agent proxy key` 或 `this key doesn't match our records`。它也可能显示 `refused to trade the agent proxy key`，原因是密钥或令牌已撤销，或密钥无法识别。请按照[替换 Agent Proxy 密钥](#replace-the-agent-proxy-key)操作，然后重启代理。
* **环境不允许的地址**：请设置该环境[地址列表](#what-often-goes-wrong-with-an-agent-proxy)的组织管理员添加代理的出站地址。
* **IP 地址不在组织的 `allowed range` 内**：将代理的出站地址添加到您组织的 [IP 允许列表](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#harden-your-deployment)中。
* **其他情况**：检查代理的机器能否访问 Anthropic API，稍候，然后再次运行 `doctor`。如果仍然失败，请联系您的 Anthropic 客户团队。

### 通过 Agent Proxy 的请求出错

当会话的请求失败或未到达 Agent Proxy 时，请检查以下症状：

* **`proxy unavailable: the Anthropic API could not be reached`**：检查代理的机器能否访问 Anthropic API，以及是否没有[设备移除请求头或查询参数](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#network-access-for-each-machine)。然后按照 [Agent Proxy 心跳被拒绝，状态码为 401 或 403](#agent-proxy-heartbeats-refused-with-status-401-or-403) 中的说明查看 `doctor` 的 `API:` 行。
  * **负载**：当您代理之后的会话发送异常大量的请求时（例如陷入循环的会话），Anthropic 可能会拒绝代理的调用。请停止该会话。
* **代理的日志中没有测试会话的任何记录**：检查 runner 的 Claude Code 版本，以及由包装脚本或[生命周期 hook](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#lifecycle-hooks) 启动的任何 `claude`。如果 `claude` 不支持 Agent Proxy，或包装脚本未传递 runner 的环境，会话可能会直接连接。请更新每个 `claude`，让每个包装脚本传递 runner 的环境，并[应用 runner 出站规则](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#apply-the-runner-egress-rule)。

#### 会话中程序的 Claude API 错误

会话中程序发出的 Claude API 调用可能会因以下错误而失败：

* **显示 `Access restricted by network policy. Contact IT Administrator.` 的 403**：原因之一是会话中的某个程序使用另一个组织的密钥调用 Claude API。请参阅[允许其他组织的 API 密钥通过 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#allow-api-keys-from-other-organizations-through-the-agent-proxy)。
* **消息以 `Requests sent from a sandbox with restricted network access` 开头的 400**：原因之一是会话中的某个程序使用其自己的 API 密钥调用 Claude API，并使用了网页抓取、URL 来源或 MCP 服务器。[允许该密钥所属的组织](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#allow-api-keys-from-other-organizations-through-the-agent-proxy)并不会允许这些功能，因此请在会话之外运行该程序。

#### Agent Proxy 之后的 OAuth 和云调用错误

会话中使用 OAuth 2.0 凭据或调用云 API 的请求可能会因以下错误而失败：

* **来自凭据使用 OAuth 2.0 客户端凭据的主机的重复 401**：检查代理的机器能否直接访问令牌 URL，以及客户端密钥是否为最新。
* **响应体以 `request refused by the agent proxy, not by Google:` 开头的 403**：原因之一是使用 Google Cloud 服务账号密钥进行的调用。代理仅在部分 Cloud Storage JSON API 和 BigQuery 调用中发送该密钥的访问令牌。请阅读响应体的其余部分以了解原因和应对方法。可续传上传会被拒绝，因此请将客户端设置为在一个请求中完成上传。
  * **路径前缀**：密钥的路径前缀必须指明存储桶或项目，并以 `/` 结尾，例如 `/storage/v1/b/<bucket>/`。上传需要单独的前缀，例如 `/upload/storage/v1/b/<bucket>/`。前缀[不会限制 BigQuery 作业访问的数据](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#limit-bigquery-jobs-that-use-a-service-account-key)。
* **响应体包含 `a call that its operator blocks` 或 `operator blocks S3 and Cloud Storage copies` 的 403**：您通过代理的 `SELF_HOSTED_AGENT_PROXY_BLOCK_DANGEROUS_CLOUD_CALLS` 设置阻止了该调用。请使用响应体中指出的任何替代方案，或查看[您阻止的类型](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#types-of-cloud-call-the-agent-proxy-can-block)。

### Agent Proxy 之后的内置会话工具调用被拒绝

同时包含 `nothing was done` 和 `behind your organization's agent proxy` 的错误表示 Anthropic 拒绝了 Claude 对某个[内置会话工具](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#turn-off-built-in-session-tools)的调用。例如，Claude 尝试在 Anthropic 托管的环境中启动会话。要在另一个环境中启动会话，请您自己在 claude.ai/code 中启动。

### 新的或已更新的 Agent Proxy 出现 TLS 故障

如果通过新的或已更新代理的请求失败，原因之一是代理的 TLS 密钥交换。会话中的程序、服务器、防火墙或 TLS 检查设备可能会拒绝它。

被拒绝的密钥交换可能表现为以下形式：

* **带有 `target TLS handshake failed` 的 502**：首先排除[代理信任的证书](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md#certificates-the-agent-proxy-trusts)方面的问题。
* **来自主机的 403**：原因之一是主机前面的防火墙。首先检查请求的凭据。
* **`agent_proxy_mitm_handshake_failed` 日志行**：首先检查程序是否[信任拦截 CA](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#trust-the-cas-of-a-self-hosted-agent-proxy)。

要将整个代理切换到其早期版本的密钥交换方式，请在代理的每个副本上将 [`SELF_HOSTED_AGENT_PROXY_DISABLE_STRONG_TLS`](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference#proxy-settings) 环境变量设置为 `true`，然后重启代理。然后重试失败的请求。如果请求仍然失败，或者程序、服务器或设备已接受默认的密钥交换，请移除该变量并再次重启代理。

## Agent Proxy 设置失败时

在修复错误期间，请保持代理及其规则不变，仅开放这些页面列出的网络路径。对于此表中未列出的错误，请查看[来自 Agent Proxy 的错误](#errors-from-the-agent-proxy)。

下表列出了设置期间各种错误的处理方法：

| 您看到的内容 | 处理方法 |
| :- | :- |
| 提示某项内容 "not enabled for this organization" 的 403 | 就该密钥所属的组织联系您的 Anthropic 客户团队。 |
| 会话中出现 `Proxy refused to open a tunnel: 403` | 原因之一是 Anthropic 拒绝为您的组织使用该代理。运行 `doctor`，并按照 [Agent Proxy 心跳被拒绝，状态码为 401 或 403](#agent-proxy-heartbeats-refused-with-status-401-or-403) 中的说明查看其 `API:` 行。 |
| `source IP is not in this environment's allowed_source_cidrs allowlist` | 设置该环境[地址列表](#what-often-goes-wrong-with-an-agent-proxy)的组织管理员可以将被拒绝机器的出站地址添加到该列表中。该机器可能是代理、编排器或直接注册的 runner。您也可以联系您的 Anthropic 客户团队来添加该地址。 |
| 来自 runner 网络的证书错误或超时，或出现 `reach the self-hosted agent proxy at` | 请参阅 [Runner 无法连接到 Agent Proxy](#runners-that-fail-to-reach-an-agent-proxy)。 |
| 心跳被拒绝，状态码为 400 | 按照[更新 Agent Proxy 或替换其密钥](#update-the-agent-proxy-or-replace-its-key)中的说明更新代理。 |
| 响应体以 `request blocked: no rule allows host` 开头的 403 | 原因之一是该主机未在适用于此会话的任何 bundle 中被允许。如果会话应当访问该主机，请[在 bundle 中允许它，并检查该 bundle 的适用范围](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#hosts-that-sessions-reach-through-the-agent-proxy)。 |
| `this host is served by a built-in integration` | 对于此会话，代理会拒绝该主机，更改 bundle 也无法改变这一点。对于 `github.com`，请检查 [Anthropic 托管的 git 的要求](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#turn-the-anthropic-git-proxy-on)。如果会话仍需要访问该主机，请联系您的 Anthropic 客户团队。 |
| 重复出现 `http_status` 为 401 的 `agent_proxy_forward_complete` 行 | 原因之一是存在针对 `api.anthropic.com` 的 bundle 凭据，或者在 runner [直接注册](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md#register-a-runner-directly-with-anthropic)时该主机位于某个 bundle 的允许域名中。请从您的 bundle 的凭据和允许域名中移除该主机。 |
| 使用密钥引用的请求被拒绝 | 按顺序检查：`SELF_HOSTED_AGENT_PROXY_SECRETS_FILE` 已设置，该 id 位于[机密文件](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-credentials.md#secrets-file-entries)中，其值存在且不为空，并且该主机位于其 `allowed_hosts` 中。更改机密文件或设置后，请重启代理。新的 `file:` 值无需重启即可生效。 |
| 您的会话调用的主机收到了 `secret:<id>` | 勾选 **Use secret references from your self-hosted agent proxy** 复选框后重新输入该凭据。 |
| 出现 `agent_proxy_hook_failed` 行，且请求返回 503 | 请求 hook 失败，该行的 `reason` 字段说明了失败方式：`start`、`exit`、`response`、`timeout`、`busy`、`body`、`body_timeout`、`files` 或 `canceled`。按照[测试请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#test-a-request-hook) 中的说明，在示例请求上运行该 hook。 |
| 启动时出现 `agent_proxy_hook_missing` | 代理在 hooks 文件夹中未找到 `request` 文件，或未找到该文件夹，因此在没有请求 hook 的情况下运行。按照[安装请求 hook](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-hooks.md#install-a-request-hook) 中的说明安装并审阅该 hook。然后重启代理。 |
| 启动时出现 `secret config: entry <n> of <m> (ids sorted)` | 按 id 顺序计数条目，修复机密文件中的该条目，然后重启代理。 |
| CA 错误，例如 `not a CA`、`lacks a subject key identifier`、`omits CertSign`、`the CA's key must be RSA` 或 `combined CA PEM` | 按照[替换 Agent Proxy 的服务 CA](#replace-the-serving-ca-of-the-agent-proxy) 操作，但仅使用两个新的 `interception-ca` 文件。 |
| Runner 在启动时因其 Agent Proxy URL 相关错误而退出 | 修复 `spawn-runner` hook 或 runner 镜像所传递的 URL：它必须以 `https://` 开头，且不得包含任何用户名或密码。同时移除 `--proxy-authorization-command` 和 `--proxy-authorization-file`（它们不能与 Agent Proxy URL 同时使用），并满足 [runner 要求](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#runner-requirements-behind-the-agent-proxy)。 |
| 在提及 Agent Proxy 的消息中出现 `Required update to continue:` | 对于位于正在运行的代理之后的 runner，请[先更新代理，再更新 runner](#update-the-agent-proxy-or-replace-its-key)。对于其他 runner，请[按照更新步骤操作](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md#issue-and-place-the-agent-proxy-key)。 |
| 会话一直处于排队状态，且 runner 的日志中有一条提示移除 `--agent-proxy-url` 的 `[runner:error]` 行 | 联系您的 Anthropic 客户团队。 |

## 后续步骤

* [将 Agent Proxy 部署到生产环境](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-deploy.md)：runner 注册、绕过代理的路径、git 和 GitHub 限制，以及 Kubernetes
* [设置自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-setup.md)：前提条件、设置步骤，以及将 runner 指向代理
* [Agent Proxy 参考](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-reference.md)：设置、退出状态、文件、端口和被拒绝的地址范围
