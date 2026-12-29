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

# Amazon Bedrock 上的 Claude Code

> 了解如何通过 Amazon Bedrock 配置 Claude Code，包括设置、IAM 配置和故障排除。

**Deploying Claude Code across your organization?** Talk to sales about enterprise plans, SSO, and centralized billing.

View plans
Contact sales

本页介绍如何为 Claude Code CLI 和 IDE 扩展设置 Amazon Bedrock。

> [!NOTE]
>
> 要在 Claude Desktop 应用的 **Code** 标签页中使用 Amazon Bedrock，需要由您或您的管理员配置该应用：
>
> * **您的组织安装了该应用**：请您的管理员[为 Amazon Bedrock 配置该应用](https://claude.com/docs/third-party/claude-desktop/bedrock)
> * **您自行安装该应用**：按照[单机设置步骤](https://claude.com/docs/third-party/claude-desktop/installation#single-machine-setup)操作，并输入[Amazon Bedrock 的连接和模型值](https://claude.com/docs/third-party/claude-desktop/bedrock#configure-the-app)

## 前置条件

在使用 Amazon Bedrock 配置 Claude Code 之前，请确保您拥有：

* 启用了 Amazon Bedrock 访问权限的 AWS 账户
* 在 Amazon Bedrock 中访问所需的 Claude 模型（例如 Claude Sonnet 4.6）
* 已安装并配置 AWS CLI（可选 - 仅在您没有其他获取凭证的机制时需要）
* 适当的 IAM 权限

要使用您自己的 Amazon Bedrock 凭证登录，请按照下面的[使用 Amazon Bedrock 登录](#sign-in-with-bedrock)进行操作。要在团队中部署 Claude Code，请使用[手动设置](#set-up-manually)步骤并在推出前[固定您的模型版本](#4-pin-model-versions)。

## 使用 Bedrock 登录

如果您拥有 AWS 凭据，并希望通过 Amazon Bedrock 开始使用 Claude Code，登录向导会引导您完成整个过程。每个账户只需完成一次 AWS 端的前提条件；Claude Code 端的设置由向导处理。

**1. 在您的 AWS 账户中启用 Anthropic 模型**

在 [Amazon Bedrock 控制台](https://console.aws.amazon.com/bedrock/)中，打开 Model catalog，选择一个 Anthropic 模型，然后提交用例表单。提交后即可立即获得访问权限。有关 AWS Organizations，请参阅[提交用例详细信息](#1-submit-use-case-details)；有关您的角色所需的权限，请参阅 [IAM 配置](#iam-configuration)。

**2. 启动 Claude Code 并选择 Amazon Bedrock**

运行 `claude`。在登录提示中，选择 **3rd-party platform**，然后选择 **Amazon Bedrock**。如果您已经登录并看到的是聊天输入框，请运行 `/setup-bedrock` 打开向导。在设置 `CLAUDE_CODE_USE_BEDROCK=1` 之前，Claude Code 会[在命令菜单中隐藏该命令](https://code.claude.com/docs/zh-CN/commands.md#how-the-command-menu-matches-what-you-type)；请完整输入该命令。

**3. 按照向导提示操作**

选择您向 AWS 进行身份验证的方式：从您的 `~/.aws` 目录中检测到的 AWS 配置文件、Amazon Bedrock API 密钥、访问密钥和密钥，或环境中已有的凭据。向导会询问您的区域，验证您的账户可以调用哪些 Claude 模型，并允许您固定这些模型。它会将结果保存到您的[用户设置文件](https://code.claude.com/docs/zh-CN/settings.md)的 `env` 块中，因此您无需自行导出环境变量。

登录后，您可以随时运行 `/setup-bedrock` 重新打开向导，以更改您的凭据、区域或固定的模型。模型固定步骤会从您当前固定的模型开始。向导会写入 `~/.claude/settings.json`；如果设置了 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars#variables)，则写入 `$CLAUDE_CONFIG_DIR/settings.json`。

## 手动设置

要通过环境变量而不是向导来配置 Amazon Bedrock，例如在 CI 或脚本化企业部署中，请按照以下步骤操作。

### 1. 提交用例详情

在首次调用 Anthropic 模型之前，请提交用例详情。每个 AWS 账户只需执行一次。

1. 确保您拥有下面描述的正确 IAM 权限
2. 导航到 [Amazon Bedrock 控制台](https://console.aws.amazon.com/bedrock/)
3. 从**模型目录**中选择 Anthropic 模型
4. 完成用例表单。提交后立即授予访问权限。

如果您使用 AWS Organizations，可以使用 [`PutUseCaseForModelAccess` API](https://docs.aws.amazon.com/bedrock/latest/APIReference/API_PutUseCaseForModelAccess.html) 从管理账户提交一次表单。此调用需要 `bedrock:PutUseCaseForModelAccess` IAM 权限。批准会自动扩展到子账户。

### 2. 配置 AWS 凭证

Claude Code 使用默认 AWS SDK 凭据链。如果机器已经向该链提供凭据，例如 Amazon EC2 实例配置文件或 Amazon ECS 任务凭据，请直接跳到[第 3 步](#3-configure-claude-code)。

AWS [不建议在开发专用软件或处理真实数据时使用 IAM 用户的访问密钥](https://docs.aws.amazon.com/cli/latest/userguide/cli-authentication-user.html)。使用以下方法之一设置您的凭据：

* [`aws configure`](#use-aws-configure)：将 IAM 用户的访问密钥保存到 `~/.aws` 目录中的配置文件
* [访问密钥环境变量](#export-an-access-key)：仅在当前 shell 中设置访问密钥，或带会话令牌的临时凭据
* [SSO 配置文件](#use-an-sso-profile)：在浏览器中通过 IAM Identity Center 登录并获取临时凭据。如果您通过 IAM Identity Center 访问 AWS 账户，请使用此方法。
* [AWS 管理控制台凭据](#use-aws-management-console-credentials)：在浏览器中使用您的 AWS 管理控制台凭据登录并获取临时凭据。如果您以根用户、IAM 用户身份或通过 IAM 联合身份访问 AWS 账户，AWS [推荐此方法](https://docs.aws.amazon.com/signin/latest/userguide/command-line-sign-in.html)。
* [Amazon Bedrock API 密钥](#use-an-amazon-bedrock-api-key)：使用仅适用于 Amazon Bedrock 的持有者令牌进行身份验证，而不是使用 AWS 凭据

#### 使用 `aws configure`

运行 `aws configure`，并在提示时输入您的访问密钥 ID、秘密访问密钥和默认区域：

```bash theme={null}
aws configure
```

AWS CLI 会将密钥保存到 `~/.aws/credentials` 中的 `default` 配置文件，凭据链会从那里读取它。

#### 导出访问密钥

将您的访问密钥导出为环境变量。`AWS_SESSION_TOKEN` 仅在使用临时凭据时需要，因此如果您的访问密钥属于 IAM 用户，请省略该行：

```bash theme={null}
export AWS_ACCESS_KEY_ID=your-access-key-id
export AWS_SECRET_ACCESS_KEY=your-secret-access-key
export AWS_SESSION_TOKEN=your-session-token
```

#### 使用 SSO 配置文件

如果您还没有配置文件，请使用 `aws configure sso` 创建一个。然后登录 IAM Identity Center 并设置 `AWS_PROFILE`，使凭据链使用该配置文件。在运行这些命令之前，将 `your-profile-name` 替换为您的 AWS 配置文件的名称。

```bash theme={null}
aws sso login --profile=your-profile-name

export AWS_PROFILE=your-profile-name
```

Claude Code 从配置文件的 `sso_region` 命名的 IAM Identity Center 区域请求角色凭据，这不需要与您运行 Amazon Bedrock 的区域匹配。

#### 使用 AWS 管理控制台凭据

`aws login` 命令需要 AWS CLI 2.32.0 或更高版本。有关您的身份所需的 IAM 策略，请参阅 [AWS 关于 `aws login` 的说明](https://docs.aws.amazon.com/signin/latest/userguide/command-line-sign-in.html)。

运行以下命令，在浏览器中使用您的 AWS 管理控制台凭据登录：

```bash theme={null}
aws login
```

会话最长有效 12 小时，之后需要再次运行 `aws login`。

#### 使用 Amazon Bedrock API 密钥

Amazon Bedrock API 密钥是一种持有者令牌，可代替 AWS 凭据对您的请求进行身份验证。AWS 提供[两种类型的密钥](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys.html)：

* **短期密钥**：最长有效 12 小时。对于生产环境，AWS 更推荐使用短期密钥而非长期密钥。
* **长期密钥**：在您设置的到期日期之前一直有效。AWS 仅建议将其用于探索。

将密钥导出为 `AWS_BEARER_TOKEN_BEDROCK`：

```bash theme={null}
export AWS_BEARER_TOKEN_BEDROCK=your-bedrock-api-key
```

设置 `AWS_BEARER_TOKEN_BEDROCK` 后，Claude Code 会使用该密钥进行身份验证。[了解更多关于 Amazon Bedrock API 密钥](https://aws.amazon.com/blogs/machine-learning/accelerate-ai-development-with-amazon-bedrock-api-keys/)。

#### 凭证缓存和解析超时

Claude Code 解析 AWS 默认凭据提供程序链一次，并将解析的凭据保存在内存中。它重复使用这些凭据，直到它们过期前五分钟，或在没有过期时间时使用一小时，因此 SSO 支持的配置文件大约每个凭据生命周期从 IAM Identity Center 请求一次凭据。来自 API 的凭据错误会清除缓存，重试会解析新凭据。

缓存涵盖此步骤开头列出的所有凭据方法，但 Amazon Bedrock API 密钥除外，它不使用提供程序链。要在每个请求上解析链，请改为设置 [`CLAUDE_CODE_SKIP_AWS_CRED_CACHE=1`](https://code.claude.com/docs/zh-CN/env-vars)。

填充缓存的解析在 60 秒后超时。如果链中的某个步骤停滞，例如等待无法接收的输入的 `credential_process` 帮助程序，请求会失败并显示 [`AWS default-chain credential resolve timed out`](https://code.claude.com/docs/zh-CN/errors#aws-default-chain-credential-resolve-timed-out)。如果您的链运行合法需要更长时间的交互式登录，例如通过 `aws-vault` 等包装器进行基于浏览器的 SSO 和 MFA，请使用 [`CLAUDE_CODE_AWS_CHAIN_RESOLVE_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars) 以毫秒为单位提高限制。设置 `CLAUDE_CODE_SKIP_AWS_CRED_CACHE=1` 后，每个 API 请求解析链时不受此限制。

除了使用 Amazon Bedrock API 密钥进行身份验证外，[设置向导](#sign-in-with-bedrock)对它在验证您的凭证时进行的每个 AWS 调用以及每个模型检查之前的凭证查找应用相同的限制。在凭证验证期间，超过限制的检查会失败并显示 [`Timed out after 60s waiting for AWS`](https://code.claude.com/docs/zh-CN/errors#bedrock-setup-verification-timed-out-waiting-for-aws)。

#### 高级凭证配置

Claude Code 支持 AWS SSO 和企业身份提供程序的自动凭证刷新。将这些设置添加到您的 Claude Code 设置文件（有关文件位置，请参阅[设置](https://code.claude.com/docs/zh-CN/settings.md)）。

这两个设置有不同的触发条件：

* **`awsAuthRefresh`**：仅当 Claude Code 检测到您的 AWS 凭证已过期时运行，可以基于其时间戳在本地检测，或者当 API 返回凭证错误时，然后使用刷新的凭证重试请求。
* **`awsCredentialExport`**：在会话启动和每次凭证重新加载时运行，即使 AWS 默认凭证提供程序链中的凭证仍然有效。当您的 Amazon Bedrock 账户需要与默认提供程序链将解析的凭证不同的跨账户凭证时，请使用此选项。

在运行 `awsAuthRefresh` 命令之前，Claude Code 会进行 STS `GetCallerIdentity` 调用以确认您的凭据确实已过期，并在凭据仍然有效时跳过该命令。Claude Code 通过您的[代理配置](https://code.claude.com/docs/zh-CN/network-config.md#proxy-configuration)发送此检查，遵守 `HTTPS_PROXY` 和 `NO_PROXY`。

##### 使用 `awsAuthRefresh` 刷新凭据

对于修改 `.aws` 目录的命令（例如基于浏览器的 SSO 登录），请使用 `awsAuthRefresh` 设置。在交互式会话中，您会看到该命令的输出，例如 URL 或代码。您无法向该命令输入内容。

此示例为 `myprofile` 配置文件运行 `aws sso login`：

```json theme={null}
{
  "awsAuthRefresh": "aws sso login --profile myprofile",
  "env": {
    "AWS_PROFILE": "myprofile"
  }
}
```

##### 使用 `awsCredentialExport` 导出凭据

对于打印凭据的命令，请使用 `awsCredentialExport` 设置。Claude Code 会捕获输出而不显示它。

该命令必须输出以下格式的 JSON：

```json theme={null}
{
  "Credentials": {
    "AccessKeyId": "value",
    "SecretAccessKey": "value",
    "SessionToken": "value",
    "Expiration": "2026-01-01T00:00:00Z"
  }
}
```

来自 `aws configure export-credentials --format process` 的平面输出也被接受，在顶级而不是嵌套在 `Credentials` 下具有相同的键。

`Expiration` 是可选的。当命令返回有效的 ISO 8601 `Expiration` 时，Claude Code 会缓存凭证直到该时间前五分钟。没有它，凭证被缓存一小时。

### 3. 配置 Claude Code

设置以下环境变量以启用 Amazon Bedrock：

```bash theme={null}
# 启用 Bedrock 集成
export CLAUDE_CODE_USE_BEDROCK=1
export AWS_REGION=us-east-1  # 如果您的 AWS 配置文件已设置区域，则此项可选

# 可选：覆盖小型/快速模型的 AWS 区域（Bedrock 和 Mantle）。
# 在 Bedrock 上，如果未设置 ANTHROPIC_DEFAULT_HAIKU_MODEL
# 或已弃用的 ANTHROPIC_SMALL_FAST_MODEL，则此项无效。
export ANTHROPIC_SMALL_FAST_MODEL_AWS_REGION=us-west-2

# 可选：为自定义端点或网关覆盖 Bedrock 端点 URL
# export ANTHROPIC_BEDROCK_BASE_URL=https://bedrock-runtime.us-east-1.amazonaws.com
```

为 Claude Code 启用 Amazon Bedrock 时，请记住以下几点：

* 您只需设置 `AWS_REGION` 来覆盖您的 AWS 配置文件的区域或当您的配置文件没有区域时。Claude Code 按以下顺序解析区域：

  * `AWS_REGION`
  * `AWS_DEFAULT_REGION`
  * 在您的活跃 AWS 配置文件上设置的 `region`，首先从 AWS 共享凭证文件读取，然后从共享配置文件读取，匹配 AWS SDK 优先级
  * `us-east-1`

  如果来自任何这些源的值看起来不像区域名称，Claude Code 会将其视为未设置并继续按顺序进行。例如，Claude Code 将包含斜杠、点或空格的值视为未设置。

  活跃配置文件是 `AWS_PROFILE`（如果已设置），否则为 `default`。设置 `AWS_SHARED_CREDENTIALS_FILE` 或 `AWS_CONFIG_FILE` 以指向非默认文件路径。

  运行 `/status` 以查看解析的区域。当区域来自您的 AWS 配置文件或默认回退时，Claude Code 也会在 `/status` 输出中注明源。
* 使用 Amazon Bedrock 时，`/logout` 命令不可用，因为身份验证通过 AWS 凭证处理。
* WebSearch 工具在 Amazon Bedrock 上不可用。请参阅 [WebSearch 工具行为](https://code.claude.com/docs/zh-CN/tools-reference.md#websearch-tool-behavior)。
* 您可以对不想泄露给其他进程的环境变量（如 `AWS_PROFILE`）使用设置文件。有关更多信息，请参阅[设置](https://code.claude.com/docs/zh-CN/settings.md)。

### 4. 固定模型版本

> [!WARNING]
>
> 在部署到多个用户时固定特定模型版本。不固定的话，模型别名（如 `sonnet` 和 `opus`）会解析为 Claude Code 对 Amazon Bedrock 的内置默认值，这可能滞后于最新版本，并且可能在您的账户中尚不可用。Claude Code 在启动时当默认值不可用时会[回退](#startup-model-checks)到较早或较低级别的模型，但固定让您可以控制用户何时迁移到新模型。
>
> Claude Opus 5.6 有数据保留要求。部署之前，请阅读 [Amazon Bedrock 上的数据保留](#data-retention-on-amazon-bedrock)。

要固定模型版本，请将 `ANTHROPIC_DEFAULT_*_MODEL` 环境变量设置为特定的 Amazon Bedrock 模型 ID。

有关每个别名在 Amazon Bedrock 上的默认版本，请参阅[模型别名](https://code.claude.com/docs/zh-CN/model-config.md#model-aliases)。要在 v2.1.293 或更高版本中通过 Invoke API 使用 Haiku 5.5，请传递其 [Anthropic 模型 ID](#map-each-model-version-to-an-inference-profile)：`claude --model claude-haiku-5-5`。

此示例将每个别名固定到特定版本：

```bash theme={null}
export ANTHROPIC_DEFAULT_OPUS_MODEL='us.anthropic.claude-opus-4-8'
export ANTHROPIC_DEFAULT_SONNET_MODEL='us.anthropic.claude-sonnet-4-6'
export ANTHROPIC_DEFAULT_HAIKU_MODEL='us.anthropic.claude-haiku-4-5-20251001-v1:0'
```

这些 ID 使用 `us.` 跨区域推理配置文件前缀。如果您使用不同的区域前缀或应用程序推理配置文件，请相应调整。在 AWS GovCloud 区域中，使用 `us-gov.` 前缀。

要保留内置默认模型并仅更改其首选前缀，请改为设置 [`ANTHROPIC_BEDROCK_REGION_PREFIX`](#cross-region-inference-profile-prefixes)。差异显示在 `opus` 别名解析为什么：

| 您设置 | `opus` 别名解析为 |
| :- | :- |
| `ANTHROPIC_DEFAULT_OPUS_MODEL='us.anthropic.claude-opus-4-8'` | `us.anthropic.claude-opus-4-8`，您固定的确切 ID |
| `ANTHROPIC_BEDROCK_REGION_PREFIX=global` | `global.anthropic.claude-opus-5-6`，具有您首选前缀的内置默认值 |

有关当前和旧版模型 ID，请参阅[模型概览](https://platform.claude.com/docs/en/about-claude/models/overview)。有关完整的固定环境变量列表，请参阅[模型配置](https://code.claude.com/docs/zh-CN/model-config.md#pin-models-for-third-party-deployments)。

固定之后，您还可以[在 `/model` 选择器中隐藏旧版本](https://code.claude.com/docs/zh-CN/model-config#model-picker-with-a-pinned-model)。

未设置固定变量时，Claude Code 使用这些默认模型：

| 模型类型 | 默认模型 |
| :- | :- |
| 主要模型 | Opus 5.6，例如在 Invoke API 上 `us-*` 区域中的 `us.anthropic.claude-opus-5-6` |
| 小型/快速模型 | Invoke API 上为 Sonnet 5.6，例如 `us-*` 区域中的 `us.anthropic.claude-sonnet-5-6` |

在 Invoke API 上，您所在的区域可能会使您停留在较旧的模型版本上。请参阅[当默认模型会在您的区域之外运行时](#when-a-default-model-would-run-outside-your-region)。

后台任务（如会话标题生成）使用小型/快速模型，通常是 Haiku 级别的模型。在 Invoke API 上，Claude Code 为后台任务使用默认 Sonnet 模型，因为 Haiku 可能不会在每个账户或区域中启用。在仅使用 [Mantle](#use-the-mantle-endpoint) 的会话中，后台任务使用主要模型。两个选择改变哪个模型执行它们：

* 当您使用 `--model`、`ANTHROPIC_MODEL` 或 `model` 设置选择主要模型时，后台任务使用该模型。当 Claude Code 在您使用 [`ANTHROPIC_DEFAULT_MODEL`](https://code.claude.com/docs/zh-CN/model-config#set-a-default-model-for-new-sessions) 设置的模型上启动会话时，后台任务也使用该模型。设置 `ANTHROPIC_DEFAULT_OPUS_MODEL` 而不设置 `ANTHROPIC_DEFAULT_SONNET_MODEL` 也算作选择，因为内置 Sonnet 模型可能在引导自己的 Opus 的账户中不启用。
* 要为后台任务使用 Haiku，请将 `ANTHROPIC_DEFAULT_HAIKU_MODEL` 设置为在您的账户中可用的模型 ID。

> [!WARNING]
>
> Opus 模型的每 token 价格高于 Sonnet 模型，因此如果您不固定主要模型，将按 Opus 费率计费。要将 Sonnet 用作主要模型，请执行以下任一操作：
>
> * 将 `ANTHROPIC_MODEL` 设置为完整的 Sonnet 模型 ID。
> * 在 Invoke API 上，设置 `ANTHROPIC_DEFAULT_SONNET_MODEL` 并保持 `ANTHROPIC_DEFAULT_OPUS_MODEL` 未设置。这仅在[针对 Default 模型的允许列表强制执行](https://code.claude.com/docs/zh-CN/model-config.md#enforce-the-allowlist-for-the-default-model)处于关闭状态时有效。

要进一步自定义模型，请使用以下方法之一：

```bash theme={null}
# 使用推理配置文件 ID
export ANTHROPIC_MODEL='us.anthropic.claude-sonnet-4-6'
export ANTHROPIC_DEFAULT_HAIKU_MODEL='us.anthropic.claude-haiku-4-5-20251001-v1:0'

# 使用应用程序推理配置文件 ARN
export ANTHROPIC_MODEL='arn:aws:bedrock:us-east-2:your-account-id:application-inference-profile/your-model-id'

# 可选：如果需要禁用提示缓存
# export DISABLE_PROMPT_CACHING=1

# 可选：请求 1 小时提示缓存 TTL 而不是 5 分钟默认值
# export ENABLE_PROMPT_CACHING_1H=1
```

1 小时缓存 TTL 的计费费率高于 5 分钟默认值。请参阅[缓存生命周期](https://code.claude.com/docs/zh-CN/prompt-caching.md#cache-lifetime)。要为您的主要对话和 Claude Code 在其外部进行的请求设置不同的 TTL，请[自己选择 TTL](https://code.claude.com/docs/zh-CN/prompt-caching.md#choose-the-ttl-yourself)。

> [!NOTE]
>
> 提示缓存可能不在所有 Amazon Bedrock 区域中可用。如果缓存令牌计数保持为零，请检查 Amazon Bedrock 文档中的[支持的模型、区域和限制](https://docs.aws.amazon.com/bedrock/latest/userguide/prompt-caching.html#prompt-caching-models)。

#### Amazon Bedrock 上的数据保留

Claude Opus 5.6 是您的 AWS 区域提供该模型时的[默认 Opus 模型](https://code.claude.com/docs/zh-CN/model-config.md#model-aliases)，属于 [Covered Model](https://platform.claude.com/docs/en/manage-claude/api-and-data-retention#model-specific-data-retention-requirements)。除非 Anthropic 或 AWS 已确认您的账户可以在零数据保留的情况下使用该模型，否则它仅在会保留提示词和响应的[数据保留模式](https://docs.aws.amazon.com/bedrock/latest/userguide/data-retention.html)下运行：

* 如果您的账户已启用数据保留（例如为了使用 Claude Fable），那么一旦 Claude Code 开始使用此模型，您的提示词和响应就会被保留。
* 如果数据保留处于关闭状态，且您的账户未获确认可使用零数据保留，Amazon Bedrock 会拒绝对此模型的请求。

要在数据保留模式下使用该模型，请在您使用的每个 AWS 区域中[启用 `aws_review` 模式](https://docs.aws.amazon.com/bedrock/latest/userguide/data-retention.html)。在此模式下，AWS 可以审查您的提示词和响应。对于 AWS GovCloud (US)，请改为参阅[谁可以在该区域使用此模型](https://platform.claude.com/docs/en/build-with-claude/claude-on-amazon-bedrock-legacy#data-retention)。

如果您需要零数据保留，请继续使用 Claude Opus 5.5，直到您的 AWS 或 Anthropic 客户团队确认您的账户。要为您的用户固定该模型，请在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中将 `ANTHROPIC_DEFAULT_OPUS_MODEL` 变量设置为 `us.anthropic.claude-opus-5-5` 之类的 ID。在 [Mantle](#select-a-mantle-model) 上，请省略 `us.` 前缀。

#### 将每个模型版本映射到推理配置文件

`ANTHROPIC_DEFAULT_*_MODEL` 环境变量为每个模型系列配置一个推理配置文件。如果您的组织需要在 `/model` 选择器中公开同一系列的多个版本，每个版本路由到其自己的应用程序推理配置文件 ARN，请改为在您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中使用 `modelOverrides` 设置。

此示例将四个 Opus 版本映射到不同的 ARN，以便用户可以在它们之间切换，而无需绕过您的组织的推理配置文件：

```json theme={null}
{
  "modelOverrides": {
    "claude-opus-4-7": "arn:aws:bedrock:us-east-2:123456789012:application-inference-profile/opus-47-prod",
    "claude-opus-4-6": "arn:aws:bedrock:us-east-2:123456789012:application-inference-profile/opus-46-prod",
    "claude-opus-4-5-20251101": "arn:aws:bedrock:us-east-2:123456789012:application-inference-profile/opus-45-prod",
    "claude-opus-4-1-20250805": "arn:aws:bedrock:us-east-2:123456789012:application-inference-profile/opus-41-prod"
  }
}
```

当用户在 `/model` 中选择这些版本之一时，Claude Code 使用映射的 ARN 调用 Amazon Bedrock。当您通过 `--model` 或 `ANTHROPIC_MODEL` 直接传递 Anthropic 模型 ID 时，相同的映射也适用。没有覆盖的版本回退到内置 Amazon Bedrock 模型 ID 或在启动时发现的任何匹配推理配置文件。

有关覆盖如何与 `availableModels` 和其他模型设置交互的详细信息，请参阅[按版本覆盖模型 ID](https://code.claude.com/docs/zh-CN/model-config.md#override-model-ids-per-version)。

## 启动模型检查

启动时，Claude Code 会检查您的账户能否使用它计划运行的模型。结果取决于您是否[固定了模型版本](#4-pin-model-versions)：

* **您固定了较旧的模型版本**：如果您的账户可以在与您的固定版本相同的[前缀](#cross-region-inference-profile-prefixes)（例如 `eu.`）下调用较新版本，Claude Code 会提示您更新该固定版本。如果您接受，Claude Code 会将新的模型 ID 写入您的[用户设置文件](https://code.claude.com/docs/zh-CN/settings.md)并重启。
* **您未固定版本，且默认模型不可用**：Claude Code 会显示通知，并在该会话中使用较早的模型版本；如果没有可用的 Opus 版本，则使用 Sonnet 模型。要停止显示该通知，请启用通知中指明的模型，或固定该模型的某个版本。
* **您未固定版本，且您没有默认模型的配额**：在您提高配额或[固定模型版本](#4-pin-model-versions)之前，请求可能会失败。

Claude Code 不会检查以下固定版本，也不会针对它们进行提示：

* [托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)的 `env` 块中的固定版本
* 在 v2.1.354 或更高版本中，项目设置、本地设置或通过 `--settings` 传入的设置的 `env` 块中的固定版本
* 指向[应用推理配置文件 ARN](#map-each-model-version-to-an-inference-profile) 的固定版本，因为这些由您的管理员管理

### 当默认模型将在您的区域之外运行时

在 Invoke API 上，Claude Code 可以在区域[前缀](#cross-region-inference-profile-prefixes)下保留较旧的模型版本：

* **使用 EU 或亚太前缀时**：在您的账户于区域前缀下列出 5.6 版本之前，Opus 5.5 和 Sonnet 4.5 各自仍为默认模型。
* **如果您看到 `<model> would run outside your AWS region`**：该会话将使用较旧的版本。

请求仍可能发送到 `global.` 推理配置文件，例如：

* 您或您的设置通过 Anthropic 模型 ID 选择了更高的模型版本
* 您的账户仅在 `global.` 下列出 Opus 5.5 和 5.6，或 Sonnet 4.5 和 5.6
* [启动检查](#startup-model-checks)超时，且您的前缀不是 EU 或亚太前缀

要在终端会话中控制前缀，请[固定模型 ID](#4-pin-model-versions)。

### 在特定模型上启动会话

如果您在特定 Sonnet 或 Opus 版本上[启动会话](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)，例如使用 `--model`，Claude Code 会在该会话中将匹配的别名固定到该版本。它还会跳过对您的模型所替换的默认版本的启动检查。您已固定的别名会保留其版本。

在以下对象上启动会话时，它们不充当固定版本：

* 模型别名，例如 `opus`
* Claude Code 无法识别的模型 ID，例如应用推理配置文件 ARN

### 记住的模型拒绝

当启动模型检查发现您的账户无法调用的模型时，Claude Code 可以在这台机器上记住该拒绝长达一天。如果您的管理员重新启用了当前默认模型，请在距离上次检查至少十分钟后启动 Claude Code，以再次使用该模型。要阻止 Claude Code 记住拒绝，请设置 [`CLAUDE_CODE_SKIP_MODEL_ACCESS_MEMORY=1`](https://code.claude.com/docs/zh-CN/env-vars)。

### 当您的组织强制执行模型允许列表时

要将启动模型检查及其[回退](#startup-model-checks)限制为您的 `availableModels` 列表允许的模型，请在托管设置中设置 [`enforceAvailableModels`](https://code.claude.com/docs/zh-CN/model-config#enforce-the-allowlist-for-the-default-model)。这适用于 Amazon Bedrock Invoke API，并且需要 Claude Code v2.1.287 或更高版本。

检查会将每个条目与其将要发送的推理配置文件 ID（包括其[区域前缀](#cross-region-inference-profile-prefixes)）进行比较，因此请使用这些 ID 编写列表。

此示例为模型解析为 `us.` 配置文件的部署允许 Opus 4.8 和 Sonnet 4.5：

```json theme={null}
{
  "availableModels": ["us.anthropic.claude-opus-4-8", "us.anthropic.claude-sonnet-4-5-20250929-v1:0"],
  "enforceAvailableModels": true
}
```

有关别名、版本前缀和 `modelOverrides` 条目，请参阅[为第三方部署固定模型](https://code.claude.com/docs/zh-CN/model-config.md#pin-models-for-third-party-deployments)。

### 当模型在会话中被禁用时

当 Amazon Bedrock 以您的账户无法使用为由拒绝您会话的模型时，Claude Code 会将您的会话切换到另一个模型，您可以继续工作。您会看到一条以 `Switched to <fallback> because <model> is not available` 开头的消息。

如果您配置了[备用模型链](https://code.claude.com/docs/zh-CN/model-config.md#fallback-model-chains)，Claude Code 会改为切换到您配置的备用模型。

如果没有备用模型链，请求失败的情况包括以下几种：

* 您的会话使用的是[固定模型](#4-pin-model-versions)或[应用推理配置文件 ARN](#map-each-model-version-to-an-inference-profile)
* 您的会话仍在使用[您启动会话时所用的特定 Sonnet 或 Opus 版本](#start-a-session-on-a-specific-model)，例如通过 `--model` 标志指定的版本
* 在此会话中，您最近一次通过 `/model` 设置的是特定的[非默认](#4-pin-model-versions) Sonnet 或 Opus 版本，例如 Opus 4.8
* [Claude Code 尝试的模型](#startup-model-checks)均不可用。在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#enable-auto-mode-on-bedrock-agent-platform-or-foundry)中，Claude Code 仅切换到自动模式在 Amazon Bedrock 上支持的模型。

如果请求因模型不可用而失败，请运行 [`/model`](https://code.claude.com/docs/zh-CN/model-config#setting-your-model)，选中您的账户可以使用的模型，然后按 `s` 为此会话切换模型。`403` 会显示为 [AWS authentication failed](https://code.claude.com/docs/zh-CN/errors.md#aws-authentication-failed)。

要使被拒绝的请求失败而不是切换，请设置 [`CLAUDE_CODE_DISABLE_MODEL_ACCESS_FALLBACK=1`](https://code.claude.com/docs/zh-CN/env-vars)，并移除您配置的所有备用模型链。

## 跨区域推理配置文件前缀

在 Amazon Bedrock [Invoke API](https://docs.aws.amazon.com/bedrock/latest/APIReference/API_runtime_InvokeModelWithResponseStream.html) 上，Claude Code 将其内置默认模型解析为[跨区域推理配置文件](https://docs.aws.amazon.com/bedrock/latest/userguide/inference-profiles-support.html) ID；要通过您自己的推理配置文件路由模型版本，请参阅[将每个模型版本映射到推理配置文件](#map-each-model-version-to-an-inference-profile)。此表显示了 Claude Code 对每个已解析的 AWS 区域首选的前缀：

| AWS 区域 | 前缀 |
| :- | :- |
| `us-gov-*` (AWS GovCloud) | `us-gov.` |
| `us-*` | `us.` |
| `eu-*` | `eu.` |
| `ap-*` | `apac.` |
| 所有其他区域 | `global.` |

设置 `ANTHROPIC_BEDROCK_REGION_PREFIX` 以选择 Claude Code 首先尝试的前缀。有效值为 `us`、`eu`、`apac`、`jp`、`au` 和 `global`。例如，当您的账户启用了 `global.` 配置文件但 Claude Code 会从您的 AWS 区域派生地理位置特定的配置文件时，将其设置为 `global`。

此示例通过 `global.` 配置文件路由默认模型：

```bash theme={null}
export ANTHROPIC_BEDROCK_REGION_PREFIX=global
# 在 us-* 区域中，主模型现在解析为
# global.anthropic.claude-opus-5-6 而不是 us.anthropic.claude-opus-5-6
```

首选前缀是一个偏好，而不是保证，无论它来自您的区域还是来自变量。Claude Code 如何应用它取决于它是否可以检查您账户中的配置文件可用性：

* 当 Claude Code 可以[列出您账户中的推理配置文件](#iam-configuration)时，它按以下顺序解析每个模型：
  1. 具有您首选前缀的配置文件。
  2. 任何匹配的配置文件，用于没有该前缀的配置文件的模型。
  3. 具有您首选前缀的内置模型 ID，用于根本没有匹配配置文件的模型。Claude Code 在此步骤中应用此 ID 而不检查可用性；[启动模型检查](#startup-model-checks)仍然涵盖会话的默认模型。
* 当配置文件发现不可用时，Claude Code 应用前缀而不检查可用性。如果您的账户没有启用该前缀的推理配置文件，请求将失败并显示 400 错误。

Claude Code 不会重写您自己配置的 Amazon Bedrock 推理配置文件 ID 或 ARN，或 [`modelOverrides`](#map-each-model-version-to-an-inference-profile) 值；Anthropic 格式的模型 ID 通过[与 `/model` 选择器相同的映射](#map-each-model-version-to-an-inference-profile)解析。Claude Code 在两种情况下也会忽略该变量：

* 在 AWS GovCloud 区域中，Claude Code 始终使用 `us-gov.`，这是在 GovCloud 分区内路由的唯一前缀。
* 当您设置的值不是有效值之一时，Claude Code 会回退到区域派生的首选前缀。

## IAM 配置

创建具有 Claude Code 所需权限的 IAM 策略：

```json theme={null}
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "AllowModelAndInferenceProfileAccess",
      "Effect": "Allow",
      "Action": [
        "bedrock:InvokeModel",
        "bedrock:InvokeModelWithResponseStream",
        "bedrock:ListInferenceProfiles",
        "bedrock:GetInferenceProfile"
      ],
      "Resource": [
        "arn:aws:bedrock:*:*:inference-profile/*",
        "arn:aws:bedrock:*:*:application-inference-profile/*",
        "arn:aws:bedrock:*:*:foundation-model/*"
      ]
    },
    {
      "Sid": "AllowMarketplaceSubscription",
      "Effect": "Allow",
      "Action": [
        "aws-marketplace:ViewSubscriptions",
        "aws-marketplace:Subscribe"
      ],
      "Resource": "*",
      "Condition": {
        "StringEquals": {
          "aws:CalledViaLast": "bedrock.amazonaws.com"
        }
      }
    }
  ]
}
```

为了获得更严格的权限，您可以将资源限制为特定的推理配置文件 ARN。

`bedrock:GetInferenceProfile` 让 Claude Code 能够将[应用推理配置文件 ARN](#map-each-model-version-to-an-inference-profile) 解析为其支持的基础模型，该模型用于为该模型选择正确的请求形状。

如果令牌缺少此权限，Claude Code 会通过使用备用形状重试一次来自动恢复，因此请求仍然会成功，但每个新模型都会增加一个额外的往返。授予该权限可以避免重试。这最常适用于 `AWS_BEARER_TOKEN_BEDROCK` 部署，其中令牌的策略通常比完整的 IAM 角色更窄。

有关详情，请参阅 [Amazon Bedrock IAM 文档](https://docs.aws.amazon.com/bedrock/latest/userguide/security-iam.html)。

> [!NOTE]
>
> 为 Claude Code 创建一个专用的 AWS 账户，以简化成本跟踪和访问控制。

## 1M 令牌上下文窗口

以下模型在 Amazon Bedrock 上默认以 [1M token 上下文窗口](https://platform.claude.com/docs/en/build-with-claude/context-windows#context-window-sizes-by-model)运行，Invoke API 和 [Mantle 端点](#use-the-mantle-endpoint)均是如此，无需 `[1m]` 后缀：

* Fable 模型
* Sonnet 5 及更高版本
* Opus 4.7 及更高版本

Haiku 5.5 在 Invoke API 上也默认以 1M 窗口运行。当 [`modelOverrides`](#map-each-model-version-to-an-inference-profile) 条目将其模型映射到应用程序推理配置文件 ARN 时，该 ARN 将获得 1M 窗口。如需改为保留 200K 窗口，请设置 [`CLAUDE_CODE_DISABLE_1M_CONTEXT=1`](https://code.claude.com/docs/zh-CN/model-config#turn-off-1m-context)。

在 Invoke API 上，当您选择 Opus 4.6 和 Sonnet 4.6 的 `[1m]` 变体时，它们将使用 1M 窗口。[设置向导](#sign-in-with-bedrock)在固定其中任一模型时提供 1M 上下文选项。如需改为为手动固定的模型启用它，请在模型 ID 后附加 `[1m]`。请参阅[为第三方部署固定模型](https://code.claude.com/docs/zh-CN/model-config.md#pin-models-for-third-party-deployments)了解详情，包括如何在不更改固定的情况下使用 1M 窗口。

在 v2.1.287 之前，Fable 模型以及 Opus 4.7 及更高版本在 Invoke API 上默认以 200K 窗口运行，需通过 `[1m]` 后缀才能在其上使用 1M 窗口。

## 服务层级

[Amazon Bedrock 服务层级](https://docs.aws.amazon.com/bedrock/latest/userguide/service-tiers-inference.html)让您在成本和延迟之间进行权衡。将 `ANTHROPIC_BEDROCK_SERVICE_TIER` 设置为 `default`、`flex` 或 `priority`：

```bash theme={null}
export ANTHROPIC_BEDROCK_SERVICE_TIER=priority
```

对于设置了该变量的会话，Claude Code 会在其发出的每个 [Invoke API](https://docs.aws.amazon.com/bedrock/latest/APIReference/API_runtime_InvokeModelWithResponseStream.html) 请求上将此值作为 `X-Amzn-Bedrock-Service-Tier` 标头发送，但[模型访问检查](#startup-model-checks)除外。对于发往 [Mantle 端点](#use-the-mantle-endpoint)或经由 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)的请求，此设置不起作用。层级可用性因模型和区域而异。

若要覆盖您从终端启动的[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#settings-and-provider)，请在设置的 [`env`](https://code.claude.com/docs/zh-CN/settings-reference#env) 块中设置 `ANTHROPIC_BEDROCK_SERVICE_TIER`。只有当启动[监督进程](https://code.claude.com/docs/zh-CN/agent-view.md#the-supervisor-process)的 shell 导出了您 export 的值时，这些会话才会获得该值。

## AWS Guardrails

[Amazon Bedrock Guardrails](https://docs.aws.amazon.com/bedrock/latest/userguide/guardrails.html) 让您为 Claude Code 实现内容过滤。在 [Amazon Bedrock 控制台](https://console.aws.amazon.com/bedrock/)中创建 Guardrail 并发布一个版本。如果您使用跨区域推理配置文件，请在您的 Guardrail 上启用跨区域推理。

要通过 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)应用 Guardrail，请按照[应用 Amazon Bedrock guardrail](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#apply-an-amazon-bedrock-guardrail) 操作。

如果不使用 Claude apps 网关，请将 Guardrail 标头添加到您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md)中：

```json theme={null}
{
  "env": {
    "ANTHROPIC_CUSTOM_HEADERS": "X-Amzn-Bedrock-GuardrailIdentifier: your-guardrail-id\nX-Amzn-Bedrock-GuardrailVersion: 1"
  }
}
```

当 guardrail 在中途阻止响应时，已流式传输的文本会保留，并且回复将以 guardrail 上为被阻止响应配置的消息结尾。

## 使用 Mantle 端点

Mantle 是一个 Amazon Bedrock 端点，通过原生 Anthropic API 形状而不是 Amazon Bedrock Invoke API 提供 Claude 模型。它使用相同的 [AWS 凭证](#2-configure-aws-credentials) 和 [`awsAuthRefresh` 配置](#advanced-credential-configuration)。

Mantle 在 `bedrock-mantle:` 前缀下有自己的 IAM 操作，因此 [IAM 配置](#iam-configuration) 中的 `bedrock:` 操作不涵盖它。为推理授予您的 IAM 身份 `bedrock-mantle:CreateInference`，为令牌计数授予 `bedrock-mantle:CountTokens`。请参阅 AWS 文档中的[进行推理请求](https://docs.aws.amazon.com/bedrock/latest/userguide/inference.html)和[计数令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/count-tokens.html)，以及[服务授权参考](https://docs.aws.amazon.com/service-authorization/latest/reference/list_amazonbedrockpoweredbyawsmantle.html)了解每个 Mantle 操作。

### 启用 Mantle

配置好 AWS 凭据后，设置 `CLAUDE_CODE_USE_MANTLE` 和您的 AWS 区域：

```bash theme={null}
export CLAUDE_CODE_USE_MANTLE=1
export AWS_REGION=us-east-1
```

Claude Code 从 AWS 区域构造端点 URL，使用与[上面的 Amazon Bedrock](#3-configure-claude-code) 相同的优先级解析。要为自定义端点或网关覆盖 URL，请设置 `ANTHROPIC_BEDROCK_MANTLE_BASE_URL`。

在 Claude Code 内运行 `/status` 来确认。当 Mantle 处于活动状态时，提供者行显示 `Amazon Bedrock (Mantle)`。

### 选择 Mantle 模型

Mantle 使用以 `anthropic.` 为前缀且没有版本后缀的模型 ID，例如 `anthropic.claude-sonnet-5` 或 `anthropic.claude-haiku-4-5`。您的账户可用的模型取决于您的组织被授予的内容；其他模型 ID 列在您来自 AWS 的入门材料中。联系您的 AWS 账户团队以请求访问允许列表中的模型。

使用 `--model` 标志或在 Claude Code 内使用 `/model` 设置模型：

```bash theme={null}
claude --model anthropic.claude-haiku-4-5
```

### 在 Invoke API 旁边运行 Mantle

您在 Mantle 上可用的模型可能不包括您今天使用的每个模型。如果您不通过网关连接，请同时设置 `CLAUDE_CODE_USE_BEDROCK` 和 `CLAUDE_CODE_USE_MANTLE`，以便从同一会话中调用 Mantle 和 Invoke API。与 Mantle 格式匹配的模型 ID 被路由到 Mantle，所有其他模型 ID 转到 Amazon Bedrock Invoke API。

```bash theme={null}
export CLAUDE_CODE_USE_BEDROCK=1
export CLAUDE_CODE_USE_MANTLE=1
```

要在 `/model` 选择器中显示 Mantle 模型，请在您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md)中的 `availableModels` 中列出其 ID。此设置也将选择器限制为列出的条目。列出 `anthropic.claude-haiku-4-5` 会从选择器中移除裸 `haiku` 别名，因此也要列出版本前缀或您想保持可选择的版本的完整 ID。Mantle ID 和 `haiku` 别名解析为相同的模型族，因此合并仅保留更具体的条目。请参阅[合并行为](https://code.claude.com/docs/zh-CN/model-config.md#merge-behavior)：

```json theme={null}
{
  "availableModels": ["opus", "sonnet", "claude-haiku-4-5", "anthropic.claude-haiku-4-5"]
}
```

带有 `anthropic.` 前缀的条目被添加为自定义选择器选项，其中与 Mantle 格式匹配的条目被路由到 Mantle。将 `anthropic.claude-haiku-4-5` 替换为您的账户被授予的模型 ID。请参阅[限制模型选择](https://code.claude.com/docs/zh-CN/model-config.md#restrict-model-selection)了解 `availableModels` 如何与其他模型设置交互。

当两个提供商都处于活动状态时，`/status` 显示 `Amazon Bedrock + Amazon Bedrock (Mantle)`。

### 通过网关路由 Mantle

如果您的组织通过集中式 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)路由模型流量，该网关在服务器端注入 AWS 凭证，请禁用客户端身份验证，以便 Claude Code 发送没有 SigV4 签名或 `x-api-key` 标头的请求：

```bash theme={null}
export CLAUDE_CODE_USE_MANTLE=1
export CLAUDE_CODE_SKIP_MANTLE_AUTH=1
export ANTHROPIC_BEDROCK_MANTLE_BASE_URL=https://your-gateway.example.com
```

## 自动模式检查

在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#enable-auto-mode-on-bedrock-agent-platform-or-foundry)下，Claude Code 默认会请求 Amazon Bedrock 在 Claude 的操作运行之前对其进行检查。关于没有这些检查时会话中会发生什么，请参阅[服务器端分类器审查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)。

要确认检查正在针对主对话运行，请使用与您的连接方式相匹配的测试：

* **直接连接**：在 Claude Code v2.1.319 或更高版本上，在自动模式下使用[受支持的模型](https://code.claude.com/docs/zh-CN/permission-modes.md#enable-auto-mode-on-bedrock-agent-platform-or-foundry)发送提示词并等待回复。然后运行 `/status`，并在 **Auto mode server** 行中查找 `Enabled`。
* **通过网关或代理**：请按照[调试自动模式检查](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#debug-auto-mode-checks)进行操作。

### 子代理的自动模式检查

在自动模式下，对于使用 Sonnet 4.5、Opus 4.1 或更早模型的子代理，Claude Code 不会请求 Amazon Bedrock 进行检查。要为子代理启用检查，请将其 [`model` 字段设置](https://code.claude.com/docs/zh-CN/sub-agents#choose-a-model)为较新模型的完整 ID，例如 Sonnet 5。

对使用 Haiku 4.5 和 Opus 4.5 的子代理进行检查需要 Claude Code v2.1.341 或更高版本。

## 故障排除

### 使用 SSO 和企业代理的身份验证循环

如果在使用 AWS SSO 时浏览器登录标签页不断打开，请从您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md)中删除 `awsAuthRefresh` 设置。在启动 Claude Code 之前，在 shell 中使用您的 AWS 配置文件名称运行 `aws sso login --profile=your-profile-name`。

当企业 VPN 或 TLS 检查代理中断 SSO 浏览器流程时，可能会出现此循环。当后续请求发现凭据仍已过期时，Claude Code 会重新运行 `awsAuthRefresh`，从而打开另一个标签页。

### TLS 检查代理后的证书错误

Claude Code 将您的[CA 证书存储](https://code.claude.com/docs/zh-CN/network-config.md#ca-certificate-store)配置应用于其对 AWS 的请求，包括：

* 模型发现
* 令牌计数
* 解析您的 AWS 凭证的 STS 和 SSO 角色凭证调用
* [设置向导](#sign-in-with-bedrock)的凭证验证和模型检查

对于这些请求，您的 OS 信任存储或 `NODE_EXTRA_CA_CERTS` 包中的企业根证书不需要特定于 Amazon Bedrock 的设置。

在 v2.1.260 之前，Claude Code 仅在这些请求通过配置的代理时才将您的 CA 配置应用于这些请求，在直接连接上，它们仅信任运行时的默认证书存储。

在 v2.1.261 之前，使用 **Use credentials already in my environment** 选项时，设置向导模型检查背后的凭据查找仍然仅信任运行时的默认证书存储。在根证书仅位于操作系统存储中的 TLS 检查代理之后，受影响的请求会失败并显示 `unable to get local issuer certificate`，或者向导会将模型显示为 `unreachable`，而推理请求却能成功。请更新到 v2.1.261 或更高版本。

### 区域问题

如果您遇到区域问题：

* 检查模型可用性：`aws bedrock list-inference-profiles --region your-region`
* 切换到支持的区域：`export AWS_REGION=us-east-1`
* 考虑使用推理配置文件进行跨区域访问

如果您收到错误"不支持按需吞吐量"：

* 将模型指定为[推理配置文件](https://docs.aws.amazon.com/bedrock/latest/userguide/inference-profiles-support.html) ID

### 网关或代理后的流式传输错误

Amazon Bedrock 以二进制事件流格式流式传输 `InvokeModelWithResponseStream` 响应，标头为 `Content-Type: application/vnd.amazon.eventstream`。Claude Code 和 Amazon Bedrock 之间的网关或代理必须转发响应正文及其标头，包括 `Content-Type`，就像 Amazon Bedrock 发送的那样。

如果网关将 `Content-Type` 重写为另一个值，Claude Code 会拒绝响应，错误以 `Bedrock streaming response has content-type` 开头，命名它收到的值。常见的重写是 `text/event-stream`，来自将流重新发出为服务器发送事件的集成。有关错误消息中提到的 `CLAUDE_CODE_DISABLE_BEDROCK_CONTENT_TYPE_GUARD` 变量，请参阅 [Bedrock streaming response has an unexpected content-type](https://code.claude.com/docs/zh-CN/errors.md#bedrock-streaming-response-has-an-unexpected-content-type)。

如果网关删除或清空标头，Claude Code 会假设正文是 Amazon Bedrock 的事件流并对其进行解码，因此网关未修改地通过的正文会继续流式传输。

如果删除标头的网关也将流重新发出为服务器发送事件，Claude Code 无法解码正文，并在每个轮次上回退到较慢的非流式传输路径：每个响应仅在完成后才出现，而不是流式传输。在这种情况下，设置 [`CLAUDE_CODE_DISABLE_BEDROCK_CONTENT_TYPE_DEFAULT=1`](https://code.claude.com/docs/zh-CN/env-vars)，以便 Claude Code 将正文读取为服务器发送事件。

要修复错误或回退，请配置网关以未修改地转发 `InvokeModelWithResponseStream` 响应正文及其 `Content-Type` 标头。

将流转换为服务器发送事件的网关不再提供 Amazon Bedrock API。如果它也接受 Anthropic Messages API 请求，请使用 `ANTHROPIC_BASE_URL` 而不是 `CLAUDE_CODE_USE_BEDROCK` 将其作为 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md)连接。

### /context 中的零令牌计数

`/context` 命令通过将工具 schema 发送到 Amazon Bedrock count-tokens API 来计算每个工具组的 token。在 Claude Code v2.1.196 之前的版本中，Amazon Bedrock 拒绝了该请求，因为 schema 包含其 count-tokens API 不接受的字段，因此每个工具组显示 0 个 token。

更新到 v2.1.196 或更高版本。

### Mantle 端点错误

如果在设置 `CLAUDE_CODE_USE_MANTLE` 后 `/status` 没有显示 `Amazon Bedrock (Mantle)`，则该变量没有到达进程。确认它在您启动 `claude` 的 shell 中被导出，或在您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md)的 `env` 块中设置它。

要修复来自 Mantle 端点的 `403`，请检查错误是否注明了某个 IAM 操作：

* 如果错误命名了 `bedrock-mantle:` 操作，请为您的 IAM 身份授予该操作。
* 如果错误没有命名任何操作且您的凭证有效，您的 AWS 账户没有被授予访问您请求的模型的权限。联系您的 AWS 账户团队以请求访问。

指出模型 ID 的 `400` 意味着该模型不在 Mantle 上提供。Mantle 有其自己的模型阵容，与标准 Amazon Bedrock 目录分开，因此推理配置文件 ID（如 `us.anthropic.claude-sonnet-4-6`）不起作用。

要修复 `400`，请检查您是否通过网关连接：

* **不使用网关**：使用 Mantle 提供的 [Mantle 格式 ID](#select-a-mantle-model)，或[将 Mantle 与 Invoke API 一起运行](#run-mantle-alongside-the-invoke-api)，以便将其他格式的 ID 发送到该 API。
* **通过网关**：向网关的运营方询问应使用哪些模型 ID。

## 其他资源

* [Amazon Bedrock 文档](https://docs.aws.amazon.com/bedrock/)
* [Amazon Bedrock 定价](https://aws.amazon.com/bedrock/pricing/)
* [Amazon Bedrock 推理配置文件](https://docs.aws.amazon.com/bedrock/latest/userguide/inference-profiles-support.html)
* [Amazon Bedrock 令牌消耗和配额](https://docs.aws.amazon.com/bedrock/latest/userguide/quotas-token-burndown.html)
* [Amazon Bedrock 上的 Claude Code：快速设置指南](https://builder.aws.com/content/2tXkZKrZzlrlu0KfH8gST5Dkppq/claude-code-on-amazon-bedrock-quick-setup-guide)
* [Claude Code 监控实现 (Amazon Bedrock)](https://github.com/aws-solutions-library-samples/guidance-for-claude-code-with-amazon-bedrock/blob/main/assets/docs/MONITORING.md)
