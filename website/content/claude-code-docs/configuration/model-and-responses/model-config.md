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

# 模型配置

> 配置 Claude Code 使用的模型、工作量级别、扩展上下文和自动压缩窗口

Claude Code 会使用[您设置的模型](#setting-your-model)运行您的会话；如果您尚未设置模型，则使用[您账户的默认模型](#default-model-setting)。会话也可能在其他模型上运行，例如：

* **您所在的组织管控模型**：管理员可以[阻止模型](#restrict-model-selection)，或[设置覆盖您已保存模型的默认模型](#organization-default-model)
* **您的模型不可用，或安全分类器标记了某个请求**：Claude Code 可以切换到[备用模型](#fallback-models)

在会话中，运行 `/status` 查看当前使用的模型，运行 `/model` 更改模型。

## 可用模型

对于 Claude Code 中的 `model` 设置，您可以配置以下任一项：

* 一个**模型别名**
* 一个**模型名称**
  * Anthropic API：完整的**[模型名称](https://platform.claude.com/docs/en/about-claude/models/overview)**
  * Amazon Bedrock：推理配置文件 ID 或 ARN
  * Microsoft Foundry：部署名称
  * Google Cloud 的 Agent Platform：版本名称

有关哪种模型和 effort 级别适合不同类型工作的指导，请参阅博客上的 [Choosing a Claude model and effort level in Claude Code](https://claude.com/blog/claude-model-and-effort-level-in-claude-code)。

> [!NOTE]
>
> `ANTHROPIC_BASE_URL` 变量改变的是请求发送的位置。要通过 LLM 网关路由 Claude，请参阅 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)。

### 模型别名

使用模型别名来选择模型设置，而无需记住确切的版本号：

| 模型别名 | 行为 |
| - | - |
| **`default`** | 与 `--model` 标志或 `/model` 命令一起使用时，恢复到[您账户的运行时默认值](#default-model-setting) |
| **`best`** | 使用与 `opus` 相同的模型 |
| **`fable`** | 为您最困难和运行时间最长的任务使用[您的提供商的 Fable 模型](#fable-alias-resolution) |
| **`sonnet`** | 使用 Sonnet，适合较轻量、范围明确的任务 |
| **`opus`** | 使用 Opus，这是大多数编码及其他复杂、多步骤工作的推荐起点 |
| **`haiku`** | 为简单任务使用快速高效的 Haiku 模型 |
| **`sonnet[1m]`** | 当 `sonnet` 解析到 Sonnet 4.6 时，使用具有 [100 万 token 上下文窗口](https://platform.claude.com/docs/en/build-with-claude/context-windows#context-window-sizes-by-model) 的 Sonnet。当 `sonnet` 已解析到具有原生 1M 窗口的 Sonnet 5 或更高版本时无效 |
| **`opus[1m]`** | 为长会话使用具有 [100 万 token 上下文窗口](https://platform.claude.com/docs/en/build-with-claude/context-windows#context-window-sizes-by-model) 的 Opus。当 `opus` 已解析到具有原生 1M 窗口的 Opus 4.7 或更高版本时无效 |
| **`opusplan`** | 特殊模式，在计划模式期间使用 `opus`，然后在执行期间切换到 `sonnet` |

下表显示了每个别名在各提供商上对应的模型版本：

| 提供商 | `opus` | `sonnet` | `haiku` |
| :- | :- | :- | :- |
| Anthropic API | Opus 5.6 | Sonnet 5.6 | Haiku 5.5 |
| [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) | Opus 5.6 | Sonnet 5.6 | Haiku 4.5 |
| [Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-models-on-google-cloud-anthropic-managed.md) | Opus 5.6 | Sonnet 5.6 | Haiku 4.5 |
| Amazon Bedrock，包括 [Mantle](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#use-the-mantle-endpoint) | Opus 5.6 | Sonnet 5.6 | Haiku 4.5 |
| Google Cloud 的 Agent Platform、Microsoft Foundry | Opus 5.6 | Sonnet 5.6 | Haiku 4.5 |
| [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) | [由网关设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#which-opus-and-sonnet-versions-developers-get) | [由网关设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#which-opus-and-sonnet-versions-developers-get) | 如果网关提供 Haiku 4.5，则为 Haiku 4.5。否则，在 v2.1.354 或更高版本上，为网关提供的最新 Haiku |

在以下情况下，别名可能会为您提供较早的模型版本：

* **Amazon Bedrock**：您使用 Mantle，或[您的区域保留较旧的版本](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#when-a-default-model-would-run-outside-your-region)
* **组织限制**：您的组织[未允许所列版本](#organization-model-restrictions)
* **快速模式**：您保存了 `opus` 别名并启用了[快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md#opus-5-6-and-fast-mode)

`fable` 别名为您提供 Fable 5.2，在 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话中则为 Fable 5。

别名会[随时间更新](#version-history)。要固定模型版本，请使用其完整名称，例如 `claude-opus-5-5`，或设置该别名的环境变量，例如 `ANTHROPIC_DEFAULT_OPUS_MODEL`。

> [!NOTE]
>
> 使用 Opus 5.6 和 Sonnet 5.6 时，请使用 Claude Code v2.1.354 或更高版本。运行 `claude update` 进行升级。有关零数据保留下的可用性，请参阅 [ZDR 下的模型可用性](https://code.claude.com/docs/zh-CN/zero-data-retention.md#model-availability-under-zdr)。

#### Pro、Max 和 Ultra 套餐上的 Sonnet 4.6

当您无法使用 `/model` 选择 Sonnet 4.6 时，要在 Pro、Max 或 Ultra 套餐上继续使用它，请使用 `claude --model claude-sonnet-4-6` 启动会话。Anthropic 已于 2026 年 12 月 17 日[从这些套餐的模型列表中移除了 Sonnet 4.6](https://support.claude.com/en/articles/18537562)。

如果您在[用户设置](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中将 Sonnet 4.6 保存为模型，Claude Code 可能会将该设置更改为 `sonnet` 别名。

完成该更改后，当您下次在终端中启动 Claude Code 时，会看到类似如下的通知：

```text theme={null}
Your default is now Sonnet 5.6, as 4.6 left the model list
```

### 使用 Fable

[Claude Fable 模型](https://platform.claude.com/docs/en/about-claude/models/overview)是 Claude Code 中最强大的模型，适合一次无法完成的大型任务。要让 Fable 持续朝着某个结果工作，请[设置一个目标](https://code.claude.com/docs/zh-CN/goal.md)。有关提示词技巧，请参阅 [Prompting Claude Fable 5.2](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-2)。

任何 Fable 模型都不是任何套餐或提供商上的账户类型默认值。请显式选择一个：

* **Fable 5.2**：运行 `/model fable`，或使用 `claude --model fable` 启动。在 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话中，请改为运行 `/model claude-fable-5-2`。
* **Fable 5.1 或 Fable 5**：按模型 ID 选择它。在 Anthropic API 上，运行 `/model claude-fable-5-1` 或 `/model claude-fable-5`，或使用 `claude --model claude-fable-5-1` 启动。在其他提供商上，使用您的提供商的模型 ID，或使用 `ANTHROPIC_DEFAULT_FABLE_MODEL` [固定它](#pin-models-for-third-party-deployments)。

在 Pro、Max、Ultra、Team 和 Enterprise 套餐上，保存在您用户设置中的 `claude-fable-5-1` 模型会迁移到 `fable` 别名：

* **Pro、Max 或 Ultra 套餐**：迁移会在您首次运行 v2.1.321 或更高版本时进行。在终端中，启动模型行可能会显示一次 `(auto-updated)`。
* **Team 或 Enterprise 套餐**：迁移会等待您组织的设置，因此可能在之后的某次启动时进行，也可能根本不会进行。迁移从下一个会话开始生效，不会显示 `(auto-updated)` 行。要检查您的模型，请运行 `/model`。

迁移后，除非您已为 Fable 5.2 [设置了级别](#adjust-effort-level)，否则会话会以 Fable 5.2 的默认 effort 启动。Console 账户、第三方提供商以及项目、本地或托管设置会保留 `claude-fable-5-1`。

被 Fable 模型的安全分类器标记的请求（最常见于网络安全和生物学领域）会触发[自动模型回退](#automatic-model-fallback)。

> [!NOTE]
>
> Fable 5.2 需要 Claude Code v2.1.321 或更高版本，Fable 5.1 需要 v2.1.257 或更高版本。如果从较旧版本对其中某个模型的请求失败，请参阅 [Claude Code does not support this model](https://code.claude.com/docs/zh-CN/errors.md#claude-code-does-not-support-this-model)。运行 `claude update` 进行升级。有关零数据保留下的可用性，请参阅 [ZDR 下的模型可用性](https://code.claude.com/docs/zh-CN/zero-data-retention.md#model-availability-under-zdr)。

在 Anthropic API 上，Fable 模型会出现在 `/model` 选择器中，除非 [`availableModels`](#restrict-model-selection) 或[组织模型限制](#organization-model-restrictions)将其排除。当您的组织完全无法使用 Fable 时，例如在[零数据保留](https://code.claude.com/docs/zh-CN/zero-data-retention.md#model-availability-under-zdr)下，该行在选择器中保持灰显，并附有说明原因的注释。

#### Fable 和使用额度

根据您的套餐和席位等级，Fable 的使用可能计入[使用额度](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans)，而不是从您套餐包含的限额中扣除。在这种情况下，`/model` 选择器会在 Fable 行上显示"Requires usage credits"。要管理使用额度，请参阅 [向您的订阅添加使用额度](https://code.claude.com/docs/zh-CN/costs.md#add-usage-credits-to-your-subscription)。

在交互式会话中，Claude Code 可能会显示 Fable 使用额度同意提示。您可以选择使用使用额度继续使用 Fable，或切换到您的默认模型。您也可以关闭提示：

* 当您使用 `/model` 选择 Fable 模型时，将保持当前模型。
* 在会话中途，Claude Code 会[结束该轮次](https://code.claude.com/docs/zh-CN/errors.md#the-prompt-to-confirm-went-unanswered)，或在您的默认模型上继续该轮次。

当您通过 `/login` 登录并在终端或 VS Code 中选择继续使用 Fable 时，Claude Code 会为之后的会话保存该选择。在连接了 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 的交互式终端会话中，您也可以在设备上回答会话中途的提示，该回答在该会话期间持续有效。在设备上回答需要 Claude Code v2.1.323 或更高版本。

会话中途的提示会一直等待您的回答。但在以下会话中，它可能会在 [`dialogExpiry`](https://code.claude.com/docs/zh-CN/settings-reference#dialogexpiry) 截止时间（默认为五分钟）关闭：

* 连接了 Remote Control 的会话
* [分屏队友](https://code.claude.com/docs/zh-CN/agent-teams.md#choose-a-display-mode)会话
* [后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)
* [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 应用（如 VS Code）中的会话

如果超过截止时间，Claude Code 会结束该轮次而不发送请求，并保持您的模型不变。当您在 Fable 上发送下一条消息时，提示会再次出现。如果您在提示打开期间发送消息，该轮次也可能以相同的方式结束。

在使用 `-p` 标志的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中，以及在不显示提示的 Agent SDK 应用中，Claude Code 永远不会请求同意。当其中的 Fable 请求会计入使用额度时，Claude Code 会直接计费而不询问。

### 设置您的模型

您可以通过多种方式配置模型，按优先级顺序列出：

1. **在会话期间**：使用 `/model <alias|name>` 立即切换，或运行不带参数的 `/model` 打开选择器。参阅 [Claude Code 何时要求您确认切换](https://code.claude.com/docs/zh-CN/prompt-caching.md#switching-models)
2. **在启动时**：使用 `claude --model <alias|name>` 启动
3. **环境变量**：设置 `ANTHROPIC_MODEL=<alias|name>`
4. **设置**：使用 `model` 字段在设置文件中永久配置
5. **[新会话的默认值](#set-a-default-model-for-new-sessions)**：设置 `ANTHROPIC_DEFAULT_MODEL=<alias|name>`

`/model` 通过在您的用户设置中写入 `model` 字段，将您的选择保存为新会话的默认值。在选择器中：

* `Enter`：切换模型并保存为默认值
* `s`：仅为此会话切换模型，保持默认值不变。要使用其他按键，请重新绑定 [`modelPicker:thisSessionOnly`](https://code.claude.com/docs/zh-CN/keybindings#model-picker-actions)

直接输入 `/model <name>` 的行为与 `Enter` 相同。要仅为此会话切换，请使用 `/model` 打开选择器，然后在该模型的行上按 `s`。

在企业套餐上，当您使用 claude.ai 账户登录并使用 `/model` 保存默认值时，Claude Code 也会在该账户上记录该选择。这需要 Claude Code v2.1.280 或更高版本。

* 当您的管理员未设置[组织默认模型](#organization-default-model)时，[Default 选项](#default-model-setting)可以解析为记录的模型，此时选择器的 Default 行会显示该模型的名称。
* 如果[模型限制](#restrict-model-selection)排除了记录的模型，或该模型对您的账户不可用，并且您的管理员未设置组织默认模型，则 Default 选项会按未记录任何内容的情况解析。
* 如果您在 `/model` 中选择 Default 或 `opusplan`，记录的选择不会改变。

如果您使用 `/model` 切换模型，该切换也会影响[继承主对话模型的子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-a-model)，因为 Claude Code 会在 Claude 启动它们时根据会话正在使用的模型解析它们的模型。在 Claude 将研究或测试运行委派给其中某个子代理之前切换到 Opus，该工作也会在 Opus 上运行。要让自定义子代理保持使用较小的模型，请在其定义中设置 `model`。

如果您在使用 `-p` 标志的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中通过 `/model` 设置模型，您的选择仅适用于当前会话。该模式中的 `/model` 需要 Claude Code v2.1.205 或更高版本。

在 v2.1.144 到 v2.1.152 中，`/model` 仅适用于当前会话，在选择器中按 `d` 可保存默认值。

`--model` 标志和 `ANTHROPIC_MODEL` 环境变量仅适用于使用它们启动的会话。要同时在不同的终端中运行不同的模型，请分别使用各自的 `--model` 标志启动，而不是使用 `/model` 切换。

当 Claude Code 直接或通过代理 Anthropic API 的 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)与 Anthropic API 通信时，`/model` 选择器中会显示价格，每行的价格即该行所选模型的价格。在[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)（如 Amazon Bedrock）和 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 上，由您的提供商或网关决定您支付的费用，因此选择器行不显示价格。价格仅是显示标签；它不影响某行选择哪个模型，也不影响提供商的计费。在 v2.1.206 之前，[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 和网关会话显示 Anthropic 标价，且某行可能显示与其所选模型不同的模型的价格。

如果您或您的组织配置了 [PreModelSwitch hook](https://code.claude.com/docs/zh-CN/hooks.md#premodelswitch)，它们会在请求的切换生效之前运行，并可以阻止切换或要求您确认。要了解 hook 阻止切换的原因以及应如何处理，请参阅 [Model switch was blocked by a PreModelSwitch hook](https://code.claude.com/docs/zh-CN/errors.md#model-switch-was-blocked-by-a-premodelswitch-hook)。

如果某个[托管插件](https://code.claude.com/docs/zh-CN/settings-reference.md#enabledplugins)或其 hook 加载失败，您仍然可以切换模型。该插件的 PreModelSwitch hook 不会运行，因此原本会被其中某个 hook 阻止的切换可以继续进行。其他已加载的 PreModelSwitch hook 仍会运行，并可以阻止切换。如果 v2.1.323 之前的 Claude Code 以 `so organization-managed PreModelSwitch hooks could not be checked` 拒绝切换，请更新 Claude Code。

要查看失败的内容，请在会话中运行 `/plugin` 并打开 [**Errors** 选项卡](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#failed-to-load-hooks-from-and-hooks-that-dont-fire)。如果其中没有列出任何内容，请从 shell 使用 `claude --debug` 启动新会话并切换到其他模型，然后阅读[调试日志](https://code.claude.com/docs/zh-CN/hooks.md#debug-hooks)。在您修复插件后，或者[插件更新](https://code.claude.com/docs/zh-CN/plugins/install.md#keep-plugins-updated)将管理员的修复带到您的计算机上后，请在会话中运行 `/reload-plugins` 以使其 hook 运行。

当您通过 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 的 `setModel()` 方法、通过应用（如 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)）或从通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 连接的设备切换模型时，Claude Code 会在切换时检查该值：

* **Agent SDK 或应用**：使用 Claude Code v2.1.268 或更高版本时，除非 Claude Code 在本地接受该模型 ID（如对您的[自定义模型选项](#add-a-custom-model-option)所做的那样），否则它会在会话首次切换到该 ID 时向您的提供商确认。该确认在所有提供商上都会运行，您的提供商不提供的 ID 会在切换时被拒绝，而不是在您的下一个请求时失败。
* **Remote Control**：在 Anthropic API 上，Claude Code 在本地检查该值，不发送请求。

有关这些消息，请参阅 [Model is not a recognized model id](https://code.claude.com/docs/zh-CN/errors.md#model-is-not-a-recognized-model-id) 和 [Model not found](https://code.claude.com/docs/zh-CN/errors.md#model-not-found)。

如果您使用 `--model` 标志、`ANTHROPIC_MODEL` 环境变量或 `model` 设置来设置模型，Claude Code 不会预先拒绝拼写错误的值。会话会正常启动，第一个请求会产生 [There's an issue with the selected model](https://code.claude.com/docs/zh-CN/errors.md#theres-an-issue-with-the-selected-model)。在 Anthropic API 上，如果该值与某个模型名称或别名拼写相近且不以 `claude-` 开头，您可能会看到一条[建议最接近名称的警告](#fix-a-mistyped-model-name)。

例如，在 Opus 上启动会话：

```bash theme={null}
claude --model opus
```

然后在会话内切换模型：

```text theme={null}
/model sonnet
```

> [!NOTE]
>
> 默认情况下，您在 Anthropic API 上使用 Claude Opus 4 或 Opus 4.1 ID（例如 `claude-opus-4-1`）启动的会话会在 `opus` 解析到的模型上运行。

示例设置文件：

```json theme={null}
{
    "permissions": {
        "allow": ["Bash(npm run lint)"]
    },
    "model": "opus"
}
```

要覆盖在项目或托管设置中设置的模型，请运行 `/model`。项目或托管设置会在新会话中重新应用。

在嵌入 Claude Code 并设置 [`CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST`](https://code.claude.com/docs/zh-CN/env-vars) 的平台上，主机的模型配置优先于托管模型设置。托管的 `availableModels` 允许列表仍然有效，除非主机提供自己的允许列表。[托管设置优先级的例外情况](https://code.claude.com/docs/zh-CN/settings.md#exceptions-to-managed-settings-precedence) 说明主机会覆盖哪些键和变量。

#### 即将停用模型的警告

当您的 Claude Code 版本列出了所请求模型 ID 在您的提供商上的停用日期，或将该模型重新映射到较新的模型时，您会看到一条警告：

* 交互式会话将其显示为启动通知。
* 从 v2.1.182 开始，[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)在默认文本输出格式下会将其写入 stderr。使用 `--output-format json` 或 `stream-json` 时，请改为从[结果消息](https://code.claude.com/docs/zh-CN/headless.md#get-structured-output)的 `modelUsage` 字段读取实际模型。

有关当前的时间表，请查看[停用日期](https://platform.claude.com/docs/en/about-claude/model-deprecations)。

#### 恢复的会话使用哪个模型

您使用 `claude --resume` 或 `--continue` 恢复的会话会保持保存时所使用的模型，但以下等情况除外，此时会改为遵循[优先级顺序](#setting-your-model)：

* 您设置了别名变量，如 [`ANTHROPIC_DEFAULT_OPUS_MODEL`](#environment-variables)，或在其章节所列条件下设置了 [`ANTHROPIC_DEFAULT_MODEL`](#set-a-default-model-for-new-sessions)
* 保存的模型已被停用或被 [`availableModels`](#restrict-model-selection) 排除
* 您的提供商使用提供商特定的部署 ID 而不是 Anthropic 模型 ID，如 Amazon Bedrock、Google Cloud 的 Agent Platform 和 Microsoft Foundry
* 您的 `model` 设置为 `haiku`，且会话是在 Haiku 或 Sonnet 模型上保存的。例如，当 `haiku` 解析到 Haiku 5.5 后，在 Haiku 4.5 上保存的会话会在 Haiku 5.5 上恢复。
* 您的 `model` 设置为 `opusplan`，且会话是在 Opus 或 Sonnet 模型上保存的

要在您选择的模型上恢复，请传递 `--model` 或设置 `ANTHROPIC_MODEL`。

#### 修复拼写错误的模型名称

以下任一警告都表示 Claude Code 无法识别您设置的模型 ID，而该 ID 与它能识别的某个模型名称或别名拼写相近：

```text theme={null}
⚠ Model "<model>" isn't recognized · did you mean "<suggestion>"?
Claude Code doesn't recognize the model "<model>". Did you mean "<suggestion>"?
```

* **您输错了 ID**：[在您设置模型的位置](#setting-your-model)将其改为建议的值
* **该 ID 是有意设置的**：保持原样。会话会按您所写的内容发送它。如果 Claude Code 为其假定的上下文窗口不正确，请[更正该窗口](#correct-the-window-for-a-gateway-or-custom-model-id)

#### 为新会话设置默认模型

设置 `ANTHROPIC_DEFAULT_MODEL=<alias|name>` 来选择会话默认启动的模型。需要 Claude Code v2.1.236 或更高版本。

仅当以下各项都未选择模型时，Claude Code 才会在该变量的模型上启动新会话：

* `--model` 标志
* `ANTHROPIC_MODEL`
* 任何设置文件中的 `model` 值，包括您使用 `/model` 保存的选择
* [组织默认模型](#organization-default-model)

您使用 `/model` 保存的选择在后续启动时也优先于该变量。如果改为设置 `ANTHROPIC_MODEL`，无论您使用 `/model` 保存了什么，Claude Code 都会在下次启动时回到该变量的模型。

除非应用了组织默认模型，Claude Code 也会将 Default 选项解析为该变量的模型。当 Default 选项解析为该变量的模型时，`/model` 选择器中的 Default 行会显示标签 Set by ANTHROPIC\_DEFAULT\_MODEL。

在以下情况下，Claude Code 会忽略该变量，Default 选项会按未设置该变量的情况解析：

* 您将其设置为 `default`、`inherit`、`opusplan` 或 `haiku`
* [`enforceAvailableModels`](#enforce-the-allowlist-for-the-default-model) 已启用
* 您组织的[模型限制](#restrict-model-selection)排除了该模型
* 该模型对您的账户不可用

> [!NOTE]
>
> 如果您将 `ANTHROPIC_DEFAULT_MODEL` 设置为 `opus` 或 `sonnet`，而您的组织排除了该模型的 5.6 版本，Claude Code 可能会改用允许的最新版本。

当 `ANTHROPIC_DEFAULT_MODEL` 设置了您的启动模型时，[恢复的会话](#which-model-a-resumed-session-uses)也会在该模型上启动。

#### 新会话在与您所选不同的模型上启动

如果新会话没有在您使用 `/model` 所选的模型上启动，请检查以下原因：

* **您只为一个会话选择了它**：在选择器中按 `s` 或使用 `--model` 启动仅持续一个会话。在选择器中按 `Enter` 可保存默认值。
* **另一项设置优先**：检查项目和托管设置、shell 中的 `ANTHROPIC_MODEL`，以及您的[组织默认值](#organization-default-model)。
* **您的选择未保存**：参阅 [您在 Claude Code 中所做的更改在新会话中丢失](https://code.claude.com/docs/zh-CN/settings.md#a-change-you-made-in-claude-code-is-lost-in-new-sessions)。
* **您恢复了一个会话**：参阅[它使用哪个模型](#which-model-a-resumed-session-uses)。
* **较新的模型取代了您的选择**：要在终端中保持使用某个版本，请使用 `/model claude-opus-5-5` 等命令保存其完整 ID。

#### 选择模型后 Claude Code 切换回原模型

如果您看到类似以下的 `Switched back to` 消息，说明您的云提供商或 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)拒绝了 Claude Code 针对您所选模型发出的测试请求：

```text theme={null}
Switched back to Opus 4.8 because Opus 5.5 is not available to you on Amazon Bedrock
API error: 403 ...
```

要使用您所选的模型，请解决消息末尾的错误，然后重新选择该模型，或使用您的提供商为其提供的 ID 运行 `/model`。有关访问和权限，请参阅 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 或 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 的设置指南。

## 限制模型选择

管理员可以在[托管或策略设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中使用 `availableModels` 来限制用户可以选择的模型。每个条目匹配以下之一：

* 模型系列，如 `sonnet`
* 版本前缀，如 `claude-sonnet-4-5`。它也会匹配以另一个段扩展它的后续模型 ID。例如，`claude-fable-5` 允许 Fable 5、Fable 5.1 和 Fable 5.2，而 `claude-fable-5-1` 仅允许 Fable 5.1
* 完整模型 ID，如 `claude-sonnet-4-5-20250929`

要阻止列表允许的模型，或使每个模型 ID 条目仅允许它命名的版本，请参阅[阻止特定模型或版本](#block-specific-models-or-versions)。

在嵌入 Claude Code 并设置 [`CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST`](https://code.claude.com/docs/zh-CN/env-vars) 的平台上，主机的模型配置优先于托管模型设置，而托管的 `availableModels` 允许列表保持有效，除非主机提供自己的列表；[托管设置优先级的例外](https://code.claude.com/docs/zh-CN/settings.md#exceptions-to-managed-settings-precedence)说明了主机覆盖的键和变量。

设置 `availableModels` 时，允许列表适用于以下模型选择：

* **主会话模型**：`/model`、`--model` 标志、`ANTHROPIC_MODEL` 环境变量、`model` 设置、[`ANTHROPIC_DEFAULT_MODEL`](#set-a-default-model-for-new-sessions) 和[恢复会话](#setting-your-model)时恢复的模型
* **别名解析**：环境变量 `ANTHROPIC_DEFAULT_OPUS_MODEL`、`ANTHROPIC_DEFAULT_SONNET_MODEL`、`ANTHROPIC_DEFAULT_HAIKU_MODEL` 和 `ANTHROPIC_DEFAULT_FABLE_MODEL` 无法将允许的别名重定向到列表外的模型
* **快速模式**：当启用快速模式会切换到列表外的模型时，`/fast` 会拒绝启用快速模式，并显示消息“is not in your organization's allowed models”
* **子代理和队友模型**：[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-a-model) frontmatter 中的 `model` 字段、Agent 工具的 `model` 参数、[agent team](https://code.claude.com/docs/zh-CN/agent-teams.md#specify-teammates-and-models) 队友模型、`CLAUDE_CODE_SUBAGENT_MODEL`，以及在 v2.1.197 及更早版本中，`/agents` 向导中的模型选择器&#x20;
* **skill 和命令模型**：[skill 和命令](https://code.claude.com/docs/zh-CN/skills.md)中的 `model` frontmatter。要阻止 skill 或命令在您的列表所排除的 [Default 模型](#default-model-behavior)上运行，还需设置 [`enforceAvailableModels`](#enforce-the-allowlist-for-the-default-model)
* **顾问模型**：配置的 [`advisorModel`](https://code.claude.com/docs/zh-CN/advisor) 设置和 `--advisor` 标志
* **后台 Agent 模型**：在 [Dispatch 选择器](https://code.claude.com/docs/zh-CN/agent-view.md#set-the-model-effort-and-fast-mode)中选择的模型

在 Anthropic API 和 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 上，当允许列表允许该模型时，模型系列别名 `opus`、`sonnet`、`haiku` 或 `fable` 解析为其通常的模型。当允许列表阻止该模型时，Claude Code 改用允许列表允许的该系列的最新版本，并显示一条通知，指明请求的模型和替换后的模型。例如，使用 `["sonnet", "claude-opus-4-6"]`，`/model opus` 和 `--model opus` 都选择 Claude Opus 4.6，这是允许的最新 Opus。在 v2.1.205 之前，最新发布版本在列表外的别名被拒绝或替换，就像任何其他被阻止的选择一样，即使列表允许较旧版本。

替换需要一个允许的版本来落地：当允许列表不允许别名系列的任何版本时，别名遵循下面的拒绝和替换行为，就像任何其他被阻止的值一样。

当选择仍被阻止时，Claude Code 根据模型的设置位置进行处理：

* **`/model`**：Claude Code 以错误拒绝切换
* **`--model` 标志、`ANTHROPIC_MODEL` 或 `model` 设置**：Claude Code 在启动时替换该值并发出警告，指明请求的模型和替换后的模型，会话在默认模型上启动
* **[`ANTHROPIC_DEFAULT_MODEL`](#set-a-default-model-for-new-sessions)**：Claude Code 忽略该变量
* **子代理或队友覆盖**：Claude Code 在备用模型上运行子代理或队友，而不是使请求失败。有关子代理回退，请参阅[当允许列表阻止子代理模型时](https://code.claude.com/docs/zh-CN/sub-agents.md#when-an-allowlist-blocks-a-subagent-model)，有关队友回退，请参阅[指定队友和模型](https://code.claude.com/docs/zh-CN/agent-teams.md#specify-teammates-and-models)。

  在交互式会话中，当 Claude Code 替换顶层子代理的模型时，它会警告您。它不报告队友的回退。

  在上面的最新允许版本替换操作的地方，被阻止的系列别名遵循它。在 v2.1.222 之前，别名在每个提供商上像任何其他被阻止的值一样回退
* **skill 或命令覆盖**：Claude Code 忽略仍被阻止的覆盖，skill 或命令在会话模型上运行。[在子代理中运行](https://code.claude.com/docs/zh-CN/skills.md#run-skills-in-a-subagent)的 skill 或命令改为遵循上面的子代理行为
* **`advisorModel` 设置**：顾问对会话禁用
* **`--advisor` 标志**：Claude Code 在启动时以错误退出。在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，它改为在没有顾问的情况下启动会话，而不是退出
* **`CLAUDE_CODE_AUTO_MODE_MODEL`**：Claude Code 忽略该变量，并像您未设置它一样为其[自动模式分类器请求](https://code.claude.com/docs/zh-CN/permission-modes.md#default-classifier-model)选择模型

Claude Code 从 `/model` 选择器中隐藏排除的模型。您列出的模型 ID 是否也会获得自己的一行，因提供商而异：

* **Anthropic API、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)、[Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)或通过 `ANTHROPIC_BASE_URL` 设置的 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)**：您列出的没有内置选择器行的 Anthropic 模型 ID 显示为其自己的标记行。Claude Code 会为 Opus、Sonnet 和 Haiku 版本添加这样的行，例如列表固定的较旧版本。如果您在 [`modelPicker`](https://code.claude.com/docs/zh-CN/settings-reference#modelpicker) 阵容中设置了 `replaceBuiltInOptions`，则该行不会显示。在 v2.1.199 之前，这样的 ID 只能通过键入 `/model <id>` 来选择。
* **Amazon Bedrock、Google Cloud 的 Agent Platform 或 Microsoft Foundry**：除非您列出的模型 ID 以 `anthropic.` 开头，否则 Claude Code 不会为其添加行。[Mantle 模型 ID](#mantle-model-ids) 带有该前缀。要显示没有内置行的已列出版本，还需将其添加到 [`modelPicker`](https://code.claude.com/docs/zh-CN/settings-reference#modelpicker) 阵容中，该阵容接受您的提供商格式的 ID。

当 Claude Code 代表您更改模型时，在以下大多数情况下它会避开被排除的模型：

* **[备用模型链](#fallback-model-chains)**：允许列表外的条目被删除
* **计划模式升级**：升级到被排除的模型时，[会使用允许的版本或保留在会话的模型上](#opusplan-model-setting)
* **[自动模型回退](#automatic-model-fallback)**：您的会话仅切换到允许的模型或您的 [Default 模型](#default-model-behavior)
* **[自动模式分类器](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)**：当允许列表排除[默认分类器模型](https://code.claude.com/docs/zh-CN/permission-modes.md#default-classifier-model)时，原本会使用该模型的分类器请求改为在会话模型上运行，或在 [Fable](#work-with-fable) 会话中在 Opus 模型上运行。在 Anthropic API 以外的提供商上，该 Opus 回退在您于 `ANTHROPIC_DEFAULT_OPUS_MODEL` 中设置的模型上运行，否则在 Opus 5 上运行，不咨询允许列表。需要 Claude Code v2.1.210 或更高版本
* **[快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md)**：当会话之后运行的模型在允许列表外时，启用快速模式被拒绝
* **[Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#when-your-organization-enforces-a-model-allowlist)、[Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#when-your-organization-enforces-a-model-allowlist) 和 Microsoft Foundry 上的可用性回退**：Claude Code 可能会选择[前缀匹配](https://code.claude.com/docs/zh-CN/settings-reference.md#availablemodelsmatch)允许列表之外的替换模型。要使替换模型保持在允许列表内，还需在托管设置中设置 [`enforceAvailableModels`](#enforce-the-allowlist-for-the-default-model)。

此示例将 Sonnet 和 Haiku 系列加入允许列表：

```json theme={null}
{
  "availableModels": ["sonnet", "haiku"]
}
```

### 使用入口覆盖范围

每个使用入口都强制执行它接收的允许列表。哪个交付机制到达每个使用入口不同：

| 交付机制 | CLI 和 IDE | 桌面本地会话 | Web、移动和云端会话 | Agent SDK 和非交互式 | Cowork |
| :- | :- | :- | :- | :- | :- |
| 来自管理控制台的[服务器管理设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md) | 强制执行 | 强制执行 | 强制执行，但不会交付给 [Claude Tag](https://claude.com/docs/claude-tag/overview) 会话，也不会交付给[使用 Amazon Bedrock 或 Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#what-differs-from-sessions-on-the-anthropic-api) 的自托管运行器上的会话 | 强制执行 | 未交付。请参阅[当允许列表限制 Cowork 时](#when-the-allowlist-limits-cowork)。 |
| [MDM 或托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#delivery-mechanisms) | 强制执行 | 强制执行 | 在 Anthropic 托管环境中未交付；在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中，根据[Claude Code 如何组合托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)从运行器镜像强制执行 | 强制执行 | 在部署的地方强制执行 |

* [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)（包括您从桌面应用启动的会话）默认在 Anthropic 管理的 VM 上运行：部署到您的设备的设置不会到达它们，因此通过服务器管理设置交付允许列表。您的组织路由到[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)的会话在您自己的计算资源上运行，也读取运行器镜像中的托管设置文件。[Claude Code 如何组合托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)说明了该文件何时适用。云端会话中的中途模型切换在请求的模型被允许列表排除时被拒绝。当您的服务器管理设置中的 `availableModels` 列表非空时，服务器拒绝在 claude.ai/code 或从桌面应用以列表排除的模型启动云端会话的请求。
* [Claude Tag](https://claude.com/docs/claude-tag/overview) 会话在云环境中运行，但不接收服务器管理设置；在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中，它们仍然读取运行器镜像中的托管设置文件。要为这些会话设置模型，请参阅 Claude Tag 管理员指南中的[为作用域选择模型](https://claude.com/docs/claude-tag/admins/customize#choose-the-model-for-a-scope)。
* Cowork（Claude 桌面应用中的 Agent 式工作选项卡）在 Claude Code 上运行其会话，但按设计不从 claude.ai 管理控制台接收服务器管理设置。claude.ai 可以[将这些设置中的 `availableModels` 列表应用于 Cowork](#when-the-allowlist-limits-cowork)。
* 当托管设置文件存在于会话运行的地方时，它适用于 Cowork 会话；远程 Cowork 会话在 Anthropic 管理的 VM 上运行，其中不存在设备部署的文件。
* 对于[第三方提供商](https://code.claude.com/docs/zh-CN/server-managed-settings.md#platform-availability)（如 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 和 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)）上的会话，请通过 MDM 或托管设置文件交付允许列表。
* 来自管理控制台的交付要求会话使用登录到您组织的[符合条件的登录](https://code.claude.com/docs/zh-CN/server-managed-settings.md#platform-availability)或为您组织签发的 OAuth 令牌来获取设置。对于使用 API 密钥进行身份验证的设备群（无论是直接配置的，还是由 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 脚本生成的），请通过 MDM 或托管设置文件交付允许列表。
* 桌面代码选项卡还托管 [SSH 会话](https://code.claude.com/docs/zh-CN/desktop-ssh.md)，它们在远程主机上运行。它们读取该主机的托管设置文件，除非[排名更高的源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)（如服务器管理设置）优先。请参阅[桌面托管设置](https://code.claude.com/docs/zh-CN/desktop.md#managed-settings)。
* claude.ai 和桌面应用中 Claude Code 的模型选择器隐藏或灰显您的组织的允许列表排除的模型。选择器状态是用户的便利；它不强制执行允许列表。

#### 当允许列表限制 Cowork 时

您的计划决定了您的[服务器管理设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)中的 `availableModels` 列表是否会限制 Cowork：

* **Team 计划**：claude.ai 会将非空列表应用于 Cowork。
* **Enterprise 计划**：claude.ai 已于 2026 年 11 月 30 日停止将该列表应用于 Cowork 会话以及[新的统一 Claude 体验](https://support.claude.com/en/articles/17444462-set-up-and-manage-the-new-unified-claude-experience-for-your-enterprise-organization)中的对话。Cowork 之外的 Claude Code 仍然遵循该列表。

要在 Enterprise 计划上将某个模型排除在 Cowork 和统一对话之外，请在 [**Organization settings > Models**](https://claude.ai/admin-settings/models) 中禁用它。这会设置[组织模型限制](#organization-model-restrictions)。

Models 页面有以下限制：

* 它没有针对 Haiku 模型或尚未全面推出的模型的开关。
* 您无法在那里仅针对某一个产品禁用模型。
* 如果您看到针对 [**Auto** 选项](https://support.claude.com/en/articles/18415222)的设置并启用它，获得 Auto 的成员仍可以在 Chat 和 Cowork 中使用其涵盖的已禁用模型。

在 Team 计划上，成员会在 Cowork 的选择器和远程运行的会话中遇到 `availableModels` 列表：

* **模型选择器**：无论会话在何处运行，Cowork 的选择器通常会隐藏或灰显列表外的模型
* **远程 Cowork 会话**：服务器还会检查用户选择的模型，并拒绝列表外的模型
* **统一对话**：新的统一 Claude 体验中的对话在远程 Cowork 会话中运行之前（例如为了运行代码或处理文件）不会被检查。以列表外的模型转移到那里的对话通常会在没有通知的情况下切换到列表中的模型。在那里，选择列表外的模型会失败，通常会显示以 `Your organization's settings don't allow this model here` 开头的消息。
* **用户机器上的会话**：除选择器外，该列表不会被强制执行。[策略的适用位置和时间](https://code.claude.com/docs/zh-CN/managed-settings.md#where-and-when-a-policy-applies)介绍了哪项设备策略会到达这些会话。

### 默认模型行为

在默认的前缀匹配下，如果仅设置 `availableModels`，在您同时设置 [`enforceAvailableModels`](#enforce-the-allowlist-for-the-default-model) 之前，Default 选项可能仍停留在系统为该账户提供的[运行时默认值](#default-model-setting)上。如果该默认值是您打算限制的模型，请同时设置 `enforceAvailableModels`，或[阻止该模型](#block-specific-models-or-versions)。

使用 `availableModels: []`，命名的模型选择被阻止，`enforceAvailableModels` 无效。

### 为 Default 模型强制执行允许列表

要将允许列表扩展到 [Default 选项](#default-model-setting)，请在托管设置中将 `enforceAvailableModels: true` 与非空 `availableModels` 列表一起设置。对于 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)会话，请改为按照[在策略允许的模型上启动会话](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#start-sessions-on-a-model-the-policy-allows)操作。

此示例对 Sonnet 和 Haiku 模型列表强制执行：

```json theme={null}
{
  "availableModels": ["sonnet", "haiku"],
  "enforceAvailableModels": true
}
```

如果 `availableModels` 排除了成员帐户类型的[默认模型](#default-model-setting)，Default 选项会切换到该成员可以使用的第一个列出的模型。如果列表允许，被排除的 Opus 或 Sonnet 5.6 默认值会改为切换到 5.5 版本。

> [!WARNING]
>
> 在 `availableModels` 中保留至少一个每个成员都可以使用的模型。否则，在默认的[前缀匹配](https://code.claude.com/docs/zh-CN/settings-reference.md#availablemodelsmatch)下，使用 Default 选项的成员可能会运行列表外的模型。

在您交付的最高排名的托管源中一起部署 `availableModels` 和 `enforceAvailableModels`。默认情况下，Claude Code 仅读取该源，因此当管理控制台交付任何设置时，它会忽略托管设置文件中的这对设置。在[Claude Code 如何组合托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)中的选择加入合并下，Claude Code 仍然忽略来自排名低于设置 `availableModels` 的源的 `modelOverrides` 映射。

### 控制用户运行的模型

`model` 设置是初始选择，不是强制执行。它设置会话启动时哪个模型处于活动状态，但用户仍然可以打开 `/model` 并选择 Default，该值解析为系统的[运行时默认](#default-model-setting)，无论 `model` 设置为什么，除非 [`enforceAvailableModels`](#enforce-the-allowlist-for-the-default-model) 或[阻止特定版本的键](#block-specific-models-or-versions)适用于它。

要完全控制模型体验，请组合这些设置：

* **`availableModels`**：限制用户可以切换到的命名模型
* **`enforceAvailableModels`**：将 `availableModels` 允许列表扩展到 Default 选项
* **`deniedModels`** 和 **`availableModelsMatch`**：[阻止特定版本](#block-specific-models-or-versions)，`availableModels` 条目会允许这些版本
* **`model`**：在会话启动时设置初始模型选择
* **`ANTHROPIC_DEFAULT_SONNET_MODEL`** / **`ANTHROPIC_DEFAULT_OPUS_MODEL`** / **`ANTHROPIC_DEFAULT_HAIKU_MODEL`** / **`ANTHROPIC_DEFAULT_FABLE_MODEL`**：控制 `sonnet`、`opus`、`haiku` 和 `fable` 别名解析为什么，以及[帐户类型默认](#default-model-setting)使用哪个版本

此示例让用户在 Sonnet 5 上启动，将选择器限制为 Sonnet 5.x 和 Haiku，并确保 Default 解析为允许列表上的模型：

```json theme={null}
{
  "model": "claude-sonnet-5",
  "availableModels": ["claude-sonnet-5", "haiku"],
  "enforceAvailableModels": true,
  "env": {
    "ANTHROPIC_DEFAULT_SONNET_MODEL": "claude-sonnet-5"
  }
}
```

没有 `enforceAvailableModels` 或 `env` 块，在选择器中选择 Default 的用户获得[运行时默认](#default-model-setting)，而不是 `model` 中固定的版本。当限制模型系列足够时单独使用 `enforceAvailableModels`；当您还需要固定允许的别名（如 `sonnet`）解析为哪个版本时添加 `env` 块。

### 合并行为

当 Claude Code 应用的托管设置定义 `availableModels` 时，该列表单独适用，除了[提供自己的主机平台](https://code.claude.com/docs/zh-CN/settings.md#exceptions-to-managed-settings-precedence)：用户、项目或本地设置中的条目无法扩展它，Claude Code 也永远不会跨托管源合并 `availableModels`；[Claude Code 如何组合托管源](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)说明了哪个源的列表适用。否则，来自用户、项目和本地设置的列表像其他数组设置一样[连接和去重](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)。在 Claude Code v2.1.175 之前，来自较低优先级作用域的条目合并到托管列表中，而不是被它替换。

在有效列表中，命名系列中特定模型的条目（无论是版本前缀还是完整模型 ID）禁用该系列的通配符条目。例如，使用 `["sonnet", "claude-sonnet-4-5"]` 时，用户只能选择 `claude-sonnet-4-5` [匹配](#restrict-model-selection)的模型 ID，而不是每个 Sonnet 模型。

### Mantle 模型 ID

`availableModels` 中以 `anthropic.` 开头的条目会作为自定义选项添加到 `/model` 选择器中。这是[为第三方部署固定模型](#pin-models-for-third-party-deployments)中描述的别名匹配的例外。启用 [Amazon Bedrock Mantle 端点](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#use-the-mantle-endpoint)后，Claude Code 会将符合 Mantle 格式的条目路由到该端点。该设置仍然将选择器限制为列出的条目，Mantle ID 嵌入系列名称，因此它计为特定条目并禁用该系列的通配符：在任何 Mantle ID 旁边，列出您想保持可选择的版本前缀或完整 ID。请参阅[合并行为](#merge-behavior)。

### 阻止特定模型或版本

`availableModels` 条目（如 `claude-opus-5`）也允许扩展它的后续版本（如 Opus 5.5），一旦 Claude Code 支持它们。两个托管设置让您暂缓采用一个版本，两者都需要 Claude Code v2.1.283 或更高版本：

* [`deniedModels`](https://code.claude.com/docs/zh-CN/settings-reference#deniedmodels)：列出要阻止的模型。即使 `availableModels` 允许，列出的模型也被阻止，该键也适用于根本没有允许列表的情况。没有条目阻止的版本保持允许
* [`availableModelsMatch`](https://code.claude.com/docs/zh-CN/settings-reference#availablemodelsmatch)：将其设置为 `"exact"`，以便 `availableModels` 中的每个模型 ID 仅允许它命名的版本。列出的模型 ID 的较新版本然后保持被阻止，直到您将其添加到列表中

较早的版本忽略两个键，因此也设置 [`requiredMinimumVersion`](https://code.claude.com/docs/zh-CN/settings-reference#requiredminimumversion) 以防止这些版本启动。

此示例允许 Opus 和 Sonnet 模型，并在每种拼写中阻止 Opus 5.5，包括日期和提供商特定的 ID：

```json theme={null}
{
  "availableModels": ["opus", "sonnet"],
  "deniedModels": ["claude-opus-5-5"]
}
```

被阻止的模型（无论是 `deniedModels` 指定的，还是 `"exact"` 列表省略的）在[允许列表适用](#restrict-model-selection)的所有地方被视为被阻止的选择。它从 `/model` 选择器中隐藏，`/model <name>` 拒绝它。如果您用 `--model`、`ANTHROPIC_MODEL` 或 `model` 设置指定被阻止的模型 ID，Claude Code 在启动时忽略它并改为解析 Default 选项。如果 [hook](https://code.claude.com/docs/zh-CN/hooks.md) 或后台请求指定 `deniedModels` 阻止的模型（如 Agent hook 的 `model` 字段），该请求在会话的模型上运行。

`deniedModels` 和 `availableModelsMatch` 设置也适用于 Default 选项。如果其中任何一个阻止了默认模型，且您没有[强制执行允许列表](#enforce-the-allowlist-for-the-default-model)，Claude Code 会按以下顺序降级：

1. 同一模型系列中未被阻止的版本
2. 较低成本系列中允许的模型：Sonnet，然后 Haiku
3. 命名允许模型的第一个 `availableModels` 条目

如果没有任何步骤找到模型，在 Default 选项上的会话会[拒绝启动](https://code.claude.com/docs/zh-CN/errors.md#managed-settings-block-the-default-model)，并显示命名要修复的键的错误。`"exact"` 列表仅当托管 `availableModels` 列表至少命名一个模型或系列时才影响 Default 选项。

请在托管设置中设置 `deniedModels` 和 `availableModelsMatch`。在其他任何位置，Claude Code 都会忽略它们并显示警告。

### 组织模型限制

Claude Enterprise 计划上的组织管理员通过在 claude.ai 管理控制台中禁用单个模型来限制成员可以运行的模型。此限制在 Claude Code 进行身份验证时与帐户的权利一起交付，与设置中的任何 `availableModels` 列表分开，服务器在创建会话时独立强制执行相同的限制。需要 Claude Code v2.1.187 或更高版本。

当成员登录或使用自己的 API 密钥时，限制适用。限定于组织的凭据（如组织服务密钥）不与用户绑定，因此限制不适用于它们。

Claude Console 没有模型限制控制。没有 Claude Enterprise 计划的组织（包括其成员通过 Anthropic API 进行身份验证的组织）使用[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中的 [`availableModels`](#restrict-model-selection) 限制模型，添加 [`enforceAvailableModels`](#enforce-the-allowlist-for-the-default-model) 以覆盖 Default 选项。[使用入口覆盖范围](#surface-coverage)说明了每个使用入口如何接收和强制执行这些设置。

受限模型从 `/model` 选择器中隐藏。用 `--model`、`ANTHROPIC_MODEL` 环境变量或 `model` 设置按名称选择它显示通知 `Model "<name>" is restricted by your organization's settings. Using <model> instead.`，会话在允许的模型上启动。为受限模型键入 `/model <name>` 被拒绝，显示 `Model '<name>' is restricted by your organization's settings. Run /model to choose a different model.`，会话保持其当前模型。

[模型系列别名](#restrict-model-selection)（如 `opus`）当组织允许它时解析为其通常的模型。当组织限制该模型时，Claude Code 改用组织允许的该系列的最新版本，显示相同的替换通知。`/model <alias>` 仅当其系列的每个版本都被限制时才被拒绝；用 `--model`、`ANTHROPIC_MODEL` 或 `model` 设置的别名在这种情况下仍在启动时被替换。在 v2.1.205 之前，系列别名基于其最新发布版本单独被替换或拒绝，即使允许较旧版本。

限制适用于组织范围或按角色：

* 如果您在组织级别禁用某个模型，成员会失去对它的访问权限。在 Chat 和 Cowork 中，[**Auto** 的设置](#when-the-allowlist-limits-cowork)可以覆盖这一点。
* 角色级别访问向不同的自定义角色授予不同的模型，持有多个角色的成员可以使用其任何角色授予的模型。
* Haiku 模型始终可用，无法禁用，因此每个成员至少保留一个可用模型。
* 访问更改在约一分钟内对新请求生效；`/model` 选择器在下次会话启动时反映它。

两个限制一起适用：仅当模型由 `availableModels` 允许且不受组织限制时，模型才可选择。组织限制仅到达 Anthropic API 和[LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)部署上的会话。使用[网关凭据](https://code.claude.com/docs/zh-CN/llm-gateway#subscriptions-and-gateways)时、使用[公司登录](https://code.claude.com/docs/zh-CN/llm-gateway-rollout.md#set-up-sign-in-with-company-accounts)时或在任何其他提供商上，请改为使用 `availableModels`。

## 组织默认模型

Claude Enterprise 计划上的组织管理员可以从 claude.ai 管理控制台为 Claude Code 成员设置默认模型，可以为整个组织设置，也可以按自定义角色设置。设置后，Default 选项将解析为该模型。需要 Claude Code v2.1.196 或更高版本。

`/model` 选择器中的 Default 行显示组织默认值的名称，并带有"Org default"标签。无论管理员是为整个组织设置默认值还是为您的角色设置默认值，标签都显示"Org default"。角色默认值适用于该自定义角色的成员，优先于组织范围的默认值；当您的多个角色设置不同的默认值时，应用最强大的模型。

组织默认值是一个起点，而不是限制。这些选择优先于它：

* `--model` 标志和 `ANTHROPIC_MODEL` 环境变量
* [托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中的 `model` 值或通过 `--settings` 提供的值
* 您的用户、项目或本地设置中的 `model` 值，包括您使用 `/model` 保存的模型

管理员还可以配置组织默认值以覆盖用户选择。启用覆盖后，它优先于用户、项目和本地设置中的 `model` 值。此时您使用 `/model` 保存的模型在当前会话中应用，组织默认值在新会话中恢复。当您的选择不同时，`/model` 显示 `Your organization's default (<model>) applies on restart`。

在终端中，即使启用了覆盖，新会话仍会以 `--model` 标志、`ANTHROPIC_MODEL`、托管设置或 `--settings` 所设置的模型启动。要限制成员可以选择的模型，请使用[组织模型限制](#organization-model-restrictions)或 [`availableModels`](#restrict-model-selection)。

Claude Code 在启动时获取管理员对组织默认值的更改：

* **会话已打开时**：Claude Code 在启动时读取组织默认值一次，因此管理员在会话中期更改的默认值在下次启动时生效。
* **已保存模型时**：当组织默认值不覆盖用户选择时，该默认值更改后的第一次交互式启动可能会从您的用户设置中清除 `model` 键一次，以便应用新的默认值。

组织默认值在被采用之前会通过这些限制检查：

* 使用默认前缀匹配并设置了 [`enforceAvailableModels`](#enforce-the-allowlist-for-the-default-model) 时，[`availableModels`](#restrict-model-selection) 允许列表外的组织默认值会被重新映射到该列表中的某个模型
* [组织模型限制](#organization-model-restrictions)对您的账户拒绝的组织默认值会被替换为其系列中最新的允许模型，或当该系列的每个版本都被限制时被替换为成本较低的系列
* 对于 `deniedModels` 或 `"exact"` 列表阻止的组织默认值，请参阅[阻止特定模型或版本](#block-specific-models-or-versions)
* 您的账户完全无法使用的组织默认值会被跳过，Default 选项的解析方式与[没有组织默认值](#default-model-setting)时相同

从 v2.1.199 开始，当组织默认值是与您的账户类型通常默认值不同的模型系列时，`/model` 选择器会为该通常系列保留单独的行，以便您仍然可以为会话切换到它。在 v2.1.196 到 v2.1.198 中，该行在选择器中缺失。

组织默认值仅适用于使用 Anthropic API 进行身份验证的会话。要在其他任何地方设置默认值，包括 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)部署，请改用[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中的 `model` 键。

## 组织工作量限制

您的组织可以通过两种方式限制[工作量级别](#adjust-effort-level)。在 Claude Enterprise 计划中，组织管理员设置按角色的工作量限制，如下所述。在任何计划和任何提供商上，包括 Amazon Bedrock、Google Cloud 的 Agent Platform 和 Microsoft Foundry，[`maxEffortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#maxeffortlevel) 托管设置在客户端上限制工作量。当两者都适用于某个模型时，较低的限制适用。

Claude Enterprise 计划上的组织管理员可以为每个自定义角色按模型设置最大 [effort 级别](#adjust-effort-level)，以及角色级别的[组织模型限制](#organization-model-restrictions)。需要 Claude Code v2.1.195 或更高版本。

* 超过限制的级别不会在 `/effort` 选择器中提供，使用 `--effort` 或 `/effort` 指定更高级别时会改为以限制级别运行。如果您使用高于限制的 `--effort` 启动纯文本 `--print` 运行，stderr 上的警告会指出请求的级别和实际应用的级别。在交互式会话中、使用 `json` 或 `stream-json` 输出时，或在后台 Agent 中，该警告会改为写入[调试日志](https://code.claude.com/docs/zh-CN/errors.md#configuration-warnings)。
* 限制是按模型的，因此切换模型可能会改变哪些级别可用。
* 当您的多个角色授予相同的模型时，最不严格的限制适用。
* 如果您看到 `Your organization limits effort for <model>` 并且需要更高的级别，请联系组织管理员提高限制，然后重启 Claude Code。
* 如果请求失败并显示 `API Error: 400 Invalid effort level`，请更新到 v2.1.314 或更高版本并重启。如果仍然失败，请从 [`CLAUDE_CODE_EXTRA_BODY`](https://code.claude.com/docs/zh-CN/env-vars#variables) 中删除所有 `output_config.effort` 键。

工作量限制与[组织模型限制](#organization-model-restrictions)一起交付，并到达相同的会话。

## Claude Code 如何为 `default` 和 `opusplan` 选择模型

使用 `default` 别名时，Claude Code 会根据您的账户和提供商选择模型。使用 `opusplan` 别名时，它可以在您进入或退出[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)时切换模型。

### `default` 模型设置

下表列出了每种账户类型的默认模型：

| 账户类型 | 默认模型 |
| :- | :- |
| Pro、Max、Ultra、Team 和 Anthropic API | Opus 5.6 |
| Enterprise | Opus 5.5。要选择 Opus 5.6，[您的组织必须允许使用该模型](#organization-model-restrictions) |
| Claude Platform on AWS、Claude Models on Google Cloud (Anthropic managed) 和 Google Cloud's Agent Platform | Opus 5.6 |
| Amazon Bedrock | Opus 5.6；在 Mantle 上或[您的区域保留较旧版本](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#when-a-default-model-would-run-outside-your-region)的情况下，为较早的 Opus |
| [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway) | [网关所设置的 Opus 或 Sonnet 版本](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#which-opus-and-sonnet-versions-developers-get) |
| Microsoft Foundry | Sonnet 5.6 |
| 在没有已保存登录的机器（例如 CI runner）上使用来自 [`claude setup-token`](https://code.claude.com/docs/zh-CN/authentication#generate-a-long-lived-token) 的令牌 | Sonnet 5.6 |

在 Anthropic API 上（包括订阅套餐），如果您开启了[快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md#opus-5-6-and-fast-mode)，默认使用 Opus 5.6 的新会话可能会以 Opus 5.5 启动。

当管理员设置了[组织默认模型](#organization-default-model)时，`default` 会解析为该模型，而不是上面的账户类型默认值。需要 Claude Code v2.1.196 或更高版本。`default` 也可以解析为您使用 [`ANTHROPIC_DEFAULT_MODEL`](#set-a-default-model-for-new-sessions) 设置的模型，具体条件见其部分说明，或解析为[记录在您账户上的](#setting-your-model)模型。

当托管设置[强制执行允许列表](#enforce-the-allowlist-for-the-default-model)时，`default` 可能会解析为 `availableModels` 中的另一个模型。组织默认模型同样需要通过[限制检查](#organization-default-model)。

### `opusplan` 模型设置

`opusplan` 模型别名提供了一种自动化混合方法：

* **在计划模式中**：使用 `opus` 进行复杂推理和架构决策
* **在执行模式中**：自动切换到 `sonnet` 进行代码生成和实现

在 `opus` 和 `sonnet` 默认不具备 [1M 上下文窗口](#extended-context)的情况下，要请求该窗口，请将[模型设置](#setting-your-model)为 `opusplan[1m]`，例如使用 `/model opusplan[1m]`。

在 Anthropic API 和 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 上，如果 [`availableModels` 设置](#restrict-model-selection)阻止了您本应用于规划的版本，计划模式会改用其他模型：

* **`opusplan`**：使用最新的允许的 Opus 版本，例如在 `["sonnet", "claude-opus-4-6"]` 下使用 Opus 4.6，前提是该列表也允许您的默认 Sonnet 版本。如果没有符合条件的版本，计划模式使用 Sonnet。
* **`haiku`（在计划模式中使用 Sonnet）**：使用最新的允许的 Sonnet 版本，前提是 `haiku` 别名本身被允许。如果没有符合条件的版本，计划模式使用 Haiku。

在 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 和 Mantle 上，如果您[固定](#pin-models-for-third-party-deployments)了被阻止的版本，计划模式会保持在会话的模型上。

## 备用模型

当[您的模型不可用](#fallback-model-chains)或[安全分类器标记了请求](#automatic-model-fallback)时，Claude Code 可以将请求转移到另一个模型。

### 备用模型链

当主模型过载、不可用或返回另一个不可重试的服务器错误时，Claude Code 可以切换到备用模型，而不是使请求失败。当[某个模型对您的账户不可用](#when-a-model-is-not-available-to-your-account)时，Claude Code 也可以切换。

如果 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)以其自身的 400、401、402 或 403 错误拒绝请求，Claude Code 也可以转到备用模型。以下错误会让您保留在当前模型上：

* 速率限制错误和传输错误
* 来自 Anthropic API 的身份验证错误和请求大小错误
* [被您组织的策略检查拒绝](https://code.claude.com/docs/zh-CN/errors.md#automatic-retries)

配置一个或多个备用模型后，Claude Code 会按顺序尝试它们。在交互式会话中，Claude Code 切换模型时您会看到一条通知。Claude Code 仅在当前轮次中使用备用模型，因此您的下一条消息会再次首先尝试主模型。去除重复项后，Claude Code 将模型链上限设为三个模型，并忽略多余的条目。

使用 `--fallback-model` 标志为一个会话设置链，该标志接受逗号分隔的列表：

```bash theme={null}
claude --fallback-model sonnet,haiku
```

要在会话间保持链，在[设置](https://code.claude.com/docs/zh-CN/settings.md)中将 `fallbackModel` 设置为数组：

```json theme={null}
{
  "fallbackModel": ["claude-sonnet-5", "claude-haiku-5-5"]
}
```

`--fallback-model` 标志优先于 `fallbackModel` 设置。每个条目接受模型名称或别名，`"default"` 扩展为默认模型。

Claude Code 在启动时不确认链，`/status` 也不显示它。切换发生时显示的通知是回退已配置的第一个可见迹象。

#### Claude Code 尝试哪些条目

当请求失败转移时，Claude Code 会按顺序尝试每个条目，直到一个接受它。同样无法到达的条目，例如在设置中固定的已停用模型，会以相同方式失败转移到下一个。Claude Code 在以下情况下会略过某个条目：

* **超出允许列表**：当 Claude Code 读取链时，会删除 [`availableModels`](#restrict-model-selection) 不允许的任何条目。
* **压缩期间上下文窗口较小**：链也涵盖[压缩](https://code.claude.com/docs/zh-CN/context-window.md#what-survives-compaction)，但 Claude Code 不会回退到上下文窗口小于主模型的模型，因为在那里进行摘要会首先切断部分对话。如果每个备用模型都较小，压缩会显示原始错误，您可以重试。
* **自动模式不支持**：在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)中，以及分类器审查命令时的计划模式中，Claude Code 会跳过自动模式不支持的模型。如果您使用其中任一模式，请包含一个受支持的模型。

Claude Code 也将链应用于[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)。当子代理的请求失败转移时，Claude Code 会按顺序尝试您配置的备用模型，子代理继续在接受请求的模型上运行。您的会话模型保持不变。

#### 当某个模型对您的账户不可用时

如果您看到 `Switched to <fallback> because <model> is not available`，说明 Claude Code 已在另一个模型上重试了您的请求。当 Anthropic API、[Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#when-a-model-is-disabled-mid-session)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#when-a-model-is-disabled-mid-session) 或 Microsoft Foundry 拒绝该模型时，Claude Code 可以在没有[备用模型链](#fallback-model-chains)的情况下切换。要选择您的账户可以使用的模型，请运行 [`/model`](#setting-your-model)。

在 v2.1.354 或更高版本中，当 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 或 [Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-models-on-google-cloud-anthropic-managed.md) 拒绝该模型时，Claude Code 也可以切换。

若要让请求直接失败，请设置 [`CLAUDE_CODE_DISABLE_MODEL_ACCESS_FALLBACK=1`](https://code.claude.com/docs/zh-CN/env-vars)，并移除您配置的任何链。

### 自动模型回退

如果模型的[安全分类器](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#feature-availability)标记了您的请求（最常见于网络安全或生物学内容），Claude Code 可以在备用模型上重新运行该请求。关于模型过载或不可用的情况，请参阅[备用模型链](#fallback-model-chains)。

下表显示了在 Anthropic API 上每个[拒绝类别](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback/reference/categories)对应的备用模型：

| 您的模型 | 网络安全 | 生物学 | [密码分析](#fallback-for-cryptanalysis-flags) | LLM 研究（`frontier_llm`） |
| :- | :- | :- | :- | :- |
| Fable 5.2 | Opus 4.8 | Opus 5 | Fable 5.1 | Opus 5 |
| Fable 5.1 或 Fable 5 | Opus 4.8 | Opus 5 | 不标记 | Opus 5 |
| Opus 5.6 | Opus 4.8 | Opus 5 | Opus 5.5 | Opus 5.5 |
| Opus 5.5 | Opus 4.8 | Opus 5 | Opus 5 | Opus 5 |
| Opus 5 | Opus 4.8 | 无备用模型 | 不标记 | 无备用模型 |
| Sonnet 5.6 | Sonnet 5 | Sonnet 5.5 | Sonnet 5.5 | Sonnet 5 |
| Sonnet 5.5 | Sonnet 5 | 无备用模型 | 不标记 | Sonnet 5 |

**无备用模型**表示请求以拒绝结束。如果您的账户无法使用所列模型，请求会在另一个模型上重新运行，或以拒绝结束。密码分析回退需要 Claude Code v2.1.345 或更高版本。

在 Amazon Bedrock、Google Cloud's Agent Platform 和 Microsoft Foundry 上，Claude Code 通过您的部署的模型 ID 解析这些目标。请参阅[在 Bedrock、Agent Platform 和 Foundry 上启用回退](#enable-fallback-on-bedrock-agent-platform-and-foundry)。

当 Claude Code 将被标记的请求切换到其类别对应的备用模型时，它会在该模型上重新运行请求。在您的主对话中，它会在会话记录中显示通知。如果希望先被询问，请参阅[切换前询问](#ask-before-switching)。如果允许列表限制了您的模型，请参阅[限制模型选择](#restrict-model-selection)，了解您的会话可以切换到哪些模型。

回退后，会话继续在备用模型上。要返回到您的原始模型，运行 [`/model`](#setting-your-model)。

#### 回退后的 effort 级别

当 Claude Code 将您的会话切换到备用模型时，它会保留被标记请求运行时的 effort 级别。例如，在 Opus 5.5 上以其默认 `medium` 运行的会话回退到 Opus 4.8 后仍保持 `medium`，尽管 Opus 4.8 默认为 `high`。

在以下等情况下会应用不同的级别：

* **您自己的更改**：一旦您选择了 effort 级别、在 `/model` 中选择了模型或稍后恢复会话，被标记请求的级别就不再沿用。
* **为单个轮次设置的 effort**：如果您使用 `ultrathink` 提升了被标记的轮次，或 skill 的 `effort` frontmatter 设置了其级别，该级别适用于该轮次。后续轮次以 [effort 解析顺序](#adjust-effort-level)为备用模型给出的级别运行。

要查看回退后为您的会话设置的级别，请运行 `/effort status`。要更改它，请运行 `/effort`。

#### 密码分析标记的回退

如果您在拒绝消息中看到 `` Details: `[cryptanalysis]` `` 这一行，说明安全防护措施在 [`cryptanalysis` 拒绝类别](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback/reference/categories#cryptography-research)中标记了您的请求。该类别涵盖旨在破解广泛使用的密码学的研究。[Cyber Verification Program](https://support.claude.com/en/articles/14604842-real-time-cyber-safeguards-on-claude) 不会解除针对此类研究的标记。

关于您的请求会在哪个模型上重新运行，请参阅[自动模型回退](#automatic-model-fallback)中的表格。

#### 检查触发回退的原因

回退可以在会话的第一个请求上触发，在您发送任何不寻常的内容之前，因为第一个请求携带工作区上下文，例如您的 CLAUDE.md 内容和 git 状态。包含安全或生物学材料的仓库可以仅在该上下文上触发分类器。

要检查自定义是否是触发器，使用 `claude --safe-mode` 启动会话，这会[禁用您的自定义](https://code.claude.com/docs/zh-CN/debug-your-config.md#test-against-a-clean-configuration)，例如 CLAUDE.md、skill、MCP 服务器和 hook。Git 状态和目录名称仍然包括在内。

#### 切换前询问

要决定每次请求被标记时发生什么，运行 `/config`，选择 **Switch models when a message is flagged**，然后选择 **Ask each time**。您也可以在设置文件中将 [`switchModelsOnFlag`](https://code.claude.com/docs/zh-CN/settings-reference#switchmodelsonflag) 设置为 `false`。之后，Claude Code 会在将要切换模型的标记请求处暂停，并为您提供两个选项：切换到备用模型，或编辑提示词并重试。

在交互式会话中，第一次有标记的请求将要切换模型时，Claude Code 可能会询问今后是否自动切换。仅当您尚未设置 `switchModelsOnFlag` 时它才会询问，并将您的选择作为该键保存到您的用户设置中。

如果您选择保留在当前模型上，保存的值为 `false`，与 **Ask each time** 相同。如果您关闭该询问，Claude Code 不保存任何内容，并在下次有标记的请求将要切换模型时再次询问。

当您选择了 **Ask each time** 时，某些情况的行为不同：

* 当标记的类别没有备用模型时，例如 Opus 5 或 Sonnet 5.5 上的生物学标记，Claude Code 不显示提示，请求以拒绝结束。
* 在移动应用上的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)中，不支持编辑和重试。切换模型，或从桌面浏览器或桌面应用继续会话。
* 在[非交互模式](https://code.claude.com/docs/zh-CN/cli-reference.md#cli-flags)和无法显示提示的 SDK 集成中，标记的请求以拒绝结束轮次。
* 在 Claude 通过 [Agent 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#agent-tool-behavior)启动的子代理中，Claude Code 不会暂停询问，子代理会失败而不是切换模型。请参阅[子代理不经询问即切换或失败](#subagents-switch-or-fail-without-asking)。

#### 子代理不经询问即切换或失败

在 Claude 通过 [Agent 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#agent-tool-behavior)启动的内置或自定义[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)中，Claude Code 不会在被标记的请求处[暂停询问](#ask-before-switching)。如果有可用的备用模型，则根据您在 `/config` 中对 **Switch models when a message is flagged** 的选择，该请求会在备用模型上重新运行，或者子代理失败：

* **Switch automatically**，或尚未做出选择：请求在备用模型上重新运行，您的会话模型保持不变
* **Ask each time**：子代理失败，并显示 [`Agent terminated early due to an API error`](https://code.claude.com/docs/zh-CN/errors#agent-terminated-early-due-to-an-api-error) 和拒绝消息。Claude 会收到该错误，并决定如何处理未完成的任务。要允许子代理切换模型，请选择 **Switch automatically**。之后您的主对话也会不经询问即切换。

当没有可用的备用模型时，无论选择哪一项，子代理都会以相同方式失败。

#### 在 Bedrock、Agent Platform 和 Foundry 上启用回退

要在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 或 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 上设置[自动回退](#automatic-model-fallback)，请将 `ANTHROPIC_DEFAULT_OPUS_MODEL` 环境变量设置为 [Opus 模型 ID](#pin-models-for-third-party-deployments)。Fable 和 Sonnet 会话也需要设置它。回退到 Opus 的被标记请求会在您设置的版本上重新运行。

然后针对您的会话所运行的模型完成设置：

* **Fable 模型**：将 `ANTHROPIC_DEFAULT_FABLE_MODEL` 设置为您的 Fable 模型 ID
* **Opus 5 或更高版本**：使用完整模型 ID [启动会话](#setting-your-model)，并在 `ANTHROPIC_DEFAULT_OPUS_MODEL` 中使用另一个 Opus 模型的 ID
* **Sonnet 5.5 或更高版本**：使用完整模型 ID 启动会话，并将 `ANTHROPIC_DEFAULT_SONNET_MODEL` 设置为另一个 Sonnet 模型的 ID，供被标记的请求在其上重新运行
* **Claude Code 无法识别的部署名称，例如 `team-prod`**：如果它运行的是此列表中的某个 Opus 或 Sonnet 版本，请在 [`modelOverrides`](#override-model-ids-per-version) 中将该版本的 ID 映射到该名称，然后按照该版本的步骤操作。如果没有映射，Claude Code v2.1.312 或更高版本会使用与 Fable 模型相同的备用模型。

备用模型的上下文窗口必须至少与会话的上下文窗口一样大。在这些提供商上，Fable 模型、Opus 5 及更高版本以及 Sonnet 5.5 及更高版本默认使用 [1M 上下文窗口](#extended-context)。请固定一个同样默认使用 1M 的备用模型，例如在 `ANTHROPIC_DEFAULT_OPUS_MODEL` 中固定 Opus 4.8，或在 `ANTHROPIC_DEFAULT_SONNET_MODEL` 中固定 Sonnet 5。请使用 Claude Code [能够匹配到该模型](#pin-models-for-third-party-deployments)的 ID。

如果标记的请求以拒绝结束，请使用 [`/model`](#setting-your-model) 切换模型并重试。

#### 安全研究和生物学工作负载

进攻性安全或生物学领域的工作负载（包括渗透测试、夺旗赛 (CTF) 练习以及与生物学相关的代码库）经常触发回退，且通常在第一个请求时就会触发。如果被标记的请求阻碍了正当工作，请参阅 [Cyber Verification Program](https://support.claude.com/en/articles/14604842-cyber-verification-program) 和 [Life Sciences Verification Program](https://www.anthropic.com/news/life-sciences-verification-program)，或咨询您的 Anthropic 客户团队。

## Effort 与思考

要控制 Claude 在响应前进行多少推理，请[调整 effort 级别](#adjust-effort-level)或更改[扩展思考](#extended-thinking)设置。

### 调整 effort 级别

[Effort 级别](https://platform.claude.com/docs/en/build-with-claude/effort)控制自适应推理，它让模型根据任务复杂度决定在每个步骤中是否思考以及思考多少。

可用的 effort 级别取决于模型。此处未列出的模型不支持 effort：

| 模型 | 级别 |
| :- | :- |
| Fable 模型 | `low`、`medium`、`high`、`xhigh`、`max` |
| Opus 4.7 及更高版本、Sonnet 5 及更高版本，以及 Haiku 5.5 | `low`、`medium`、`high`、`xhigh`、`max` |
| Opus 4.6 和 Sonnet 4.6 | `low`、`medium`、`high`、`max` |

如果您设置活动模型不支持的级别，Claude Code 会回退到不高于您所设级别的最高支持级别。例如，`xhigh` 在 Opus 4.6 上运行为 `high`。您的组织或您自己的设置也可以限制模型提供的级别；请参阅[组织 effort 限制](#organization-effort-limits)。

Claude Code 按此顺序解析会话的 effort 级别，采用首先适用的：

1. [`CLAUDE_CODE_EFFORT_LEVEL`](https://code.claude.com/docs/zh-CN/env-vars#variables) 环境变量

2. 您在会话中选择的级别，例如通过 `/effort`、`/model` 选择器或 [`applyFlagSettings()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#applyflagsettings)

3. 使用 `--effort` 启动

4. 您的设置：您为模型保存的级别或 [`effortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#effortlevel) 键，在 [`modelSettings`](https://code.claude.com/docs/zh-CN/settings-reference#modelsettings) 中说明它们之间和跨设置文件的优先级

   如果 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 启用了 [**Always start with the default model and effort level**](https://claude.ai/admin-settings/models) 设置，则其设置的任何默认级别都会覆盖用户、项目和本地设置中的级别。该级别仅适用于[组织默认模型](#organization-default-model)。

5. 模型的默认 effort：

   * `medium`：Fable 5.2、Opus 5.5 及更高版本、Sonnet 5.5 及更高版本，以及 Haiku 5.5
   * `xhigh`：Opus 4.7
   * `high`：[effort 级别表](#adjust-effort-level)中的其他模型

   如果您的组织为其[组织默认模型](#organization-default-model)设置了默认 effort 级别，则当您运行该模型时，该级别即为默认值。

自动模型回退后适用的级别，请参阅[回退后的 effort 级别](#effort-level-after-a-fallback)。关于子代理和队友，请参阅[子代理和队友的 effort 级别](#effort-level-of-subagents-and-teammates)。

要为每个模型设置默认 effort 级别，请在项目、本地或托管设置中，或在使用 `--settings` 标志传递的设置中，添加顶级 `effortLevel` 键。在您的用户设置文件中，Claude Code 会对 Opus 5.5、Sonnet 5.5、Haiku 5.5、Fable 5.2 及更新的模型忽略顶级 `effortLevel` 键。

当您在本机的交互式会话中使用 `/effort` 或 `/model` 设置 low、medium、high 或 xhigh 时，您通过如何确认它来选择它持续多长时间：

* 在 `/effort` 滑块或 `/model` 选择器中使用 `Enter`，或在 `/effort` 后键入的级别：将级别保存为您的默认值
* 在 `/effort` 滑块或 `/model` 选择器中的 `s`：仅将级别应用于此会话。需要 Claude Code v2.1.257 或更高版本

Claude Code 在用户设置中的 [`modelSettings`](https://code.claude.com/docs/zh-CN/settings-reference#modelsettings) 键下按模型保存级别，因此每个模型保持其自己的保存级别。

`max` 是最深的推理级别。除非您通过 `CLAUDE_CODE_EFFORT_LEVEL` 环境变量设置它，Claude Code 仅将 `max` 应用于当前会话。

> [!NOTE]
>
> 您从通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md#what-connected-devices-see) 连接的手机或浏览器上的 effort 控件中选择的级别仅适用于该会话。

当您在 [`-p` 运行](https://code.claude.com/docs/zh-CN/headless)中使用 `/effort` 设置级别时，Claude Code 仅将其应用于该会话。

`/effort` 滑块也有一个 **Ultracode** 切换。Ultracode 是 Claude Code 设置而不是模型 effort 级别：启用它时，Claude 为实质性任务编排[动态工作流](https://code.claude.com/docs/zh-CN/workflows.md)，在会话运行的任何 effort 级别。关于它可以在哪里持久设置，请参阅 [`ultracode`](https://code.claude.com/docs/zh-CN/settings-reference#ultracode) 设置。

使用 `/effort` 或 `ultracode` 设置打开或关闭 ultracode 会使 effort 级别保持不变。`--effort ultracode` 标志和 Agent SDK `effortLevel: "ultracode"` 值打开它，也将级别设置为 `xhigh`。在 `/effort` 滑块或 `/model` 选择器中选择级别会使 ultracode 保持原样。

您可以通过以下任何方式打开 ultracode：

* **`/effort`**：运行 `/effort ultracode` 为当前会话打开它或 `/effort ultracode off` 关闭它。在 `/effort` 滑块中，按 `Tab` 翻转 **Ultracode** 切换，然后 `Enter` 应用它
* **`--effort` 标志**：使用 `claude --effort ultracode` 启动，这会在 `xhigh` effort 和 ultracode 打开的情况下启动会话
* **`ultracode` 设置**：在设置文件中、使用 `--settings` 或在 Agent SDK 控制请求中设置 [`"ultracode": true`](https://code.claude.com/docs/zh-CN/settings-reference#ultracode)。[`applyFlagSettings()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#applyflagsettings) 请求也接受 `effortLevel: "ultracode"`，它打开它并将 effort 级别设置为 `xhigh`

`/effort ultracode off` 形式、滑块切换和在 `xhigh` 以外的 effort 级别保持 ultracode 打开需要 Claude Code v2.1.284 或更高版本。在 v2.1.284 之前，打开 ultracode 将会话设置为 `xhigh` effort，选择另一个级别关闭它，effort 上限低于 `xhigh` 使其不可用。

将 `ultracode` 传递给 `--effort` 标志或 Agent SDK `effortLevel` 值需要 Claude Code v2.1.203 或更高版本。在 v2.1.203 之前，`--effort ultracode` 打印 `Unknown --effort value 'ultracode'`，会话以默认 effort 开始。

持久化的 `effortLevel` 设置和 `CLAUDE_CODE_EFFORT_LEVEL` 环境变量不接受 `ultracode`。如果 `CLAUDE_CODE_EFFORT_LEVEL` 或 [effort 上限](#organization-effort-limits)设置会话的级别，ultracode 在该级别保持打开。

Ultracode 在以下情况下不可用：

* [工作流被关闭](https://code.claude.com/docs/zh-CN/workflows.md#turn-workflows-off)
* 模型不支持 `xhigh` effort

在这些情况下，`--effort ultracode` 启动会话时 ultracode 关闭，effort 级别为模型和任何上限允许的最高级别，最高为 `xhigh`。

#### 选择 effort 级别

每个级别在 token 支出和能力之间进行权衡。默认值适合大多数编码任务；当您想要不同的平衡时进行调整。

| 级别 | 何时使用 |
| :- | :- |
| `low` | 快速交换，您审查每个结果，例如头脑风暴、初稿或小改动如重命名 |
| `medium` | 在默认为此级别的 Opus 和 Sonnet 模型上，适合具有明确范围的日常工程工作，例如实现新功能。在默认值更高的模型上，适合可以牺牲一些智能的成本敏感工作 |
| `high` | 验证重要或边界情况可能的工作，例如修复现有代码库中的错误 |
| `xhigh` | 更高 token 支出的更深推理 |
| `max` | 您想让 Claude 自己完成的难题，例如发现安全漏洞。`max` 可能显示收益递减，容易过度思考，所以在广泛采用前测试 |

要查看相同任务在各个级别下的运行情况，请阅读博客文章 [Using Claude Code: Spending your effort](https://claude.dev/blog/spending-your-effort/)。

Effort 规模按模型校准，因此相同的级别名称在模型间不代表相同的基础值。

#### 使用 ultrathink 进行一次性深度推理

在您的提示词中的任何地方包含 `ultrathink` 以请求该轮次的更深推理，而不改变您的会话 effort 设置。Claude Code 识别关键字并添加上下文内指令。Claude Code 将其他短语如"think"、"think hard"和"think more"作为普通提示词文本传递，不将它们识别为关键字。

要同时将该轮次提升到 `xhigh` effort，请在以下位置之一键入该词：

* 终端输入框，当该词可以提升轮次时会以彩虹色显示。需要 Claude Code v2.1.311 或更高版本。
* VS Code 的聊天框，该词在此处同样以彩虹色显示。需要 Claude Code v2.1.316 或更高版本。
* 桌面应用 Code 标签页中的本地会话。需要 Claude Code v2.1.316 或更高版本。

如果您开始新轮次时该词没有以彩虹色显示，请尝试以下方法之一：

* 在不以 `/` 开头的提示词中重新键入该词，并确保它不在引号、括号、路径或命令等任何内容之内
* 如果 `CLAUDE_CODE_EFFORT_LEVEL` 设置为低于 `xhigh` 的级别，请取消设置它。或者将您自己的 [`maxEffortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#maxeffortlevel) 提高到 `xhigh` 或更高。如果您所在的组织设有 [effort 限制](#organization-effort-limits)，请让组织管理员提高该限制
* 在会话中运行 `/model` 切换到 Opus 5.5 或更高版本、Sonnet 5.5 或更高版本、Haiku 5.5，或 Fable 5.1 或更高版本
* 如果 `ultrathink` 无法提升轮次（例如在 Claude Code v2.1.347 之前的 Amazon Bedrock、Agent Platform 或 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 上），请将 [effort 级别设置](#set-the-effort-level)为 `xhigh`

要关闭该关键字（包括其上下文内指令），请在您的 shell 或[设置文件](https://code.claude.com/docs/zh-CN/env-vars.md#in-settings-files)中将 `CLAUDE_CODE_DISABLE_ULTRATHINK` 设置为 `1`。需要 Claude Code v2.1.316 或更高版本。

#### 设置 effort 级别

您可以通过以下任何方式更改 effort：

* **`/effort`**：运行 `/effort` 不带参数以打开交互式滑块，`/effort` 后跟级别名称以直接设置它，或 `/effort auto` 以清除活动模型的保存级别
* **在 `/model` 中**：选择模型时使用左/右箭头键调整 effort 滑块。新级别最迟从您的下一条消息开始生效。在此之前，Claude 可能继续以旧级别工作，即使是在新模型上。当[优先级高于您所选级别的来源](#adjust-effort-level)（例如 `CLAUDE_CODE_EFFORT_LEVEL`）适用时，Claude 改为以该来源的级别工作。
* **`Shift+Up` 和 `Shift+Down`**：在输入框中[切换到下一个更高或更低的级别](#change-the-effort-level-with-keyboard-shortcuts)，仅适用于当前会话
* **`--effort` 标志**：启动 Claude Code 时传递级别名称以为单个会话设置它
* **环境变量**：将 `CLAUDE_CODE_EFFORT_LEVEL` 设置为级别名称。要让 Claude Code [不发送 effort 级别](#send-no-effort-level)，请改为将其设置为 `auto` 或 `unset`
* **设置**：在 [`modelSettings`](https://code.claude.com/docs/zh-CN/settings-reference#modelsettings) 中设置每个模型的级别，或将 [`effortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#effortlevel) 设置为 `low`、`medium`、`high` 或 `xhigh` 作为没有级别的模型的默认值。`max` 在任一键中都不被接受为级别，`ultracode` 有其自己的 [`ultracode`](https://code.claude.com/docs/zh-CN/settings-reference#ultracode) 键
* **从连接的设备**：在 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md#what-connected-devices-see) 会话中，从您的手机或浏览器上的 effort 控件中选择级别。该级别仅适用于当前会话。需要 Claude Code v2.1.234 或更高版本
* **Skill 和子代理 frontmatter**：在 [skill](https://code.claude.com/docs/zh-CN/skills.md#frontmatter-reference) 或[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#supported-frontmatter-fields) markdown 文件中设置 `effort` 以在该 skill 或子代理运行时覆盖 effort 级别

skill 的 `effort` 在其运行所在的轮次结束前一直适用；使用 `context: fork` 时，则在分叉出的子代理运行期间适用。子代理的 `effort` 在子代理运行期间适用，除非[其调用覆盖了它](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-an-effort-level)。当其中任一项适用时，skill 或子代理都以其级别运行，无论您启动时使用、保存或选择的是什么级别。如果设置了 `CLAUDE_CODE_EFFORT_LEVEL`，则改为应用该级别。

[`maxEffortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#maxeffortlevel) 或[组织 effort 上限](#organization-effort-limits)仍然限制 skill 或子代理运行的级别。如果您在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中设置 `effortLevel`，Claude Code 在 [effort 解析顺序](#adjust-effort-level)的设置步骤处应用它，用户仍然可以使用 `/effort` 或 `--effort` 更改级别。要将用户保持在或低于某个级别，设置 [`maxEffortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#maxeffortlevel)。

#### 使用快捷键更改 effort 级别

要切换到下一个更高或更低的 [effort 级别](#choose-an-effort-level)（例如从 medium 切换到 high），请在输入框中按以下快捷键之一。该更改仅在当前会话中有效。

* **提高级别**：`Shift+Up` 或 `Ctrl+X =`
* **降低级别**：`Shift+Down` 或 `Ctrl+X -`

按下 `Ctrl+X` 后，请先松开 Ctrl 再按第二个键，因为 Apple Terminal 等终端不会发送 `Ctrl+=`。

如果按下快捷键后 Claude Code 询问 **Change effort level?** 并且您确认，Claude 的下一条回复可能会因[提示缓存](https://code.claude.com/docs/zh-CN/prompt-caching.md)未命中而变慢且费用更高。

> [!NOTE]
>
> 对于您连接到 Claude 的每种方式，这些快捷键有以下要求：
>
> * **Claude 订阅或 Anthropic API 密钥**：在[获取功能标志](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)的会话中使用 Claude Code v2.1.311 或更高版本。`Ctrl+X` 快捷键需要 v2.1.323 或更高版本
> * **[云提供商](https://code.claude.com/docs/zh-CN/feature-availability.md#availability-by-model-provider)**：v2.1.354 或更高版本，并使用 Fable 5.1 或更高版本，或 Opus、Sonnet 或 Haiku 的 5.5 或更高版本。如果您设置了 [`CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS`](https://code.claude.com/docs/zh-CN/env-vars#variables)，则不可用
> * **[Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway)**：不可用

要关闭 effort 快捷键，请[取消绑定](https://code.claude.com/docs/zh-CN/keybindings.md#unbind-default-shortcuts)为 [`chat:increaseEffort` 和 `chat:decreaseEffort`](https://code.claude.com/docs/zh-CN/keybindings#chat-actions) 快捷键操作列出的每个键。

#### 如果快捷键未更改 effort 级别

某些终端（例如 Apple Terminal、Git Bash 和 Konsole）并不总是将 `Shift+Up` 和 `Shift+Down` 传递给 Claude Code。如果这些键没有任何作用或使窗口滚动，请改用 [Ctrl+X 快捷键](#change-the-effort-level-with-keyboard-shortcuts)。如果级别仍然不变，请检查[要求](#change-the-effort-level-with-keyboard-shortcuts)，或[使用 `/effort` 选择级别](#adjust-effort-level)。

#### 子代理和队友的 effort 级别

在主对话的模型上，[未设置其他级别](https://code.claude.com/docs/zh-CN/sub-agents.md#when-a-subagent-has-no-effort-field-or-parameter)的[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-an-effort-level)或[队友](https://code.claude.com/docs/zh-CN/agent-teams.md#specify-teammates-and-models)以您在会话中选择或使用 `--effort` 设置的级别运行。在其他模型上，该级别不适用。要选择子代理的级别，请在其定义中设置 `effort`。

#### 检查您设置的 effort 级别

会话标题中的级别（例如"with low effort"）来自您的 effort 设置或模型的默认值。当您更改级别时，页脚也会短暂显示该级别，不过 Claude 可能[仍在以旧级别工作](#when-a-new-effort-level-starts)。

#### 新 effort 级别何时生效

在终端会话中，一旦 `/effort` 确认了新级别，您发送的下一条消息就会以该级别运行。您可以在当前轮次结束后发送它，也可以[在 Claude 仍在工作时](https://code.claude.com/docs/zh-CN/interactive-mode.md#queue-messages-while-claude-works)发送：

* **轮次结束后**：在此之前您无需执行任何操作，如果该轮次以旧级别完成，这属于预期行为
* **Claude 仍在工作时**：输入一条消息（例如 `keep going`），然后按 `Enter` 将其加入队列，而不会中断当前轮次。Claude 会在其当前工具调用完成时（最迟在轮次结束时）收到该消息，并从那时起以新级别工作。

#### 不发送 effort 级别

当 Claude Code 不向[支持的模型](#adjust-effort-level)发送 effort 级别时，将应用 [API 的默认值](https://platform.claude.com/docs/en/build-with-claude/effort)，而不是 Claude Code 的默认值。要让 Claude Code 不发送任何级别，请从导出了 `CLAUDE_CODE_EFFORT_LEVEL` 且其值为 `auto` 或 `unset` 的 shell 中启动 `claude`，这两个值的作用相同：

```bash theme={null}
export CLAUDE_CODE_EFFORT_LEVEL=auto
```

未发送任何级别时，会话标题和页脚不显示 effort 级别。要确认未发送任何级别，请在 Claude Code 提示符处运行 `/effort status`：

* **`Effort level: auto`**：未发送任何 effort 级别。
* **`Effort level: auto (currently <level>)`**：仍在发送级别。要不发送任何级别，请解除对您 effort 级别的所有上限：
  * **[`maxEffortLevel`](https://code.claude.com/docs/zh-CN/settings-reference#maxeffortlevel) 设置**：移除该设置或将其设置为 `max`
  * **[按角色的限制](#organization-effort-limits)**：请组织管理员将其提高到 `high` 或更高，然后重新启动 Claude Code

> [!NOTE]
>
> 在 v2.1.304 之前，即使未发送任何级别，`/effort status` 也会打印 `Effort level: auto (currently high)`。

#### 自适应推理和固定思考预算

自适应推理使每个步骤的思考都成为可选项，因此 Claude 可以更快地响应常规提示词，并将更深入的思考留给能从中受益的步骤。要在提示词或 `CLAUDE.md` 文件中要求更多或更少的思考，请参阅 [Steering how often Claude thinks](https://platform.claude.com/docs/en/build-with-claude/thinking-steering-and-cost#tuning-thinking-behavior)。

Fable 模型、Sonnet 5 及更高版本、Haiku 5.5 和 Opus 4.7 及更高版本始终使用自适应推理。固定思考预算模式和 `CLAUDE_CODE_DISABLE_ADAPTIVE_THINKING` 不适用于它们。

在 Opus 4.6 和 Sonnet 4.6 上，您可以设置 `CLAUDE_CODE_DISABLE_ADAPTIVE_THINKING=1` 以恢复到由 `MAX_THINKING_TOKENS` 控制的先前固定思考预算。请参阅[环境变量](https://code.claude.com/docs/zh-CN/env-vars.md)。

### 扩展思考

扩展思考是 Claude 在响应前发出的推理。在支持[自适应推理](#adjust-effort-level)的模型上，effort 级别是对发生多少思考的主要控制；下面的设置打开或关闭思考并控制它如何显示。在 Anthropic API 上关闭思考时，Claude Code 向它知道[不接受该组合](https://code.claude.com/docs/zh-CN/errors.md#effort-isnt-available-with-thinking-turned-off)的模型（如 Opus 5）发送 effort `high` 而不是更高级别。

| 控制 | 如何设置 |
| :- | :- |
| 当前会话的切换 | 在 macOS 上按 `Option+T` 或在 Windows 和 Linux 上按 `Alt+T` |
| 设置全局默认值 | 运行 `/config` 并切换思考模式。保存为 `~/.claude/settings.json` 中的 `alwaysThinkingEnabled` |
| 通过环境变量禁用 | 设置 [`MAX_THINKING_TOKENS=0`](https://code.claude.com/docs/zh-CN/env-vars) |

Claude Code 默认折叠思考输出。按 `Ctrl+O` 切换详细模式并将推理视为灰色斜体文本。Anthropic API 上的交互式会话默认接收脱敏后的思考块，因此如果您想要完整摘要在展开时可用，请在设置中设置 [`showThinkingSummaries: true`](https://code.claude.com/docs/zh-CN/settings-reference#showthinkingsummaries)。您需要为所有生成的思考 token 付费，即使折叠或脱敏。

#### 无法关闭思考的情况

您不能在 Opus 5.5 及更高版本、Sonnet 5.5 及更高版本、Haiku 5.5 或 Fable 模型上关闭思考。对于这些模型，会话切换和 `/config` 行显示 `Thinking can't be turned off`。要更改它们的思考量，请[设置 effort 级别](#set-the-effort-level)。

要停止或减少思考，请使用适用于您的提供商的步骤：

* **Anthropic API**：您可以在 `claude-opus-5`、`claude-sonnet-5` 和 `claude-haiku-4-5` 等模型上关闭思考。`sonnet` 等[别名](#model-aliases)选择的是无法关闭思考的模型，因此请按其 ID [设置模型](#setting-your-model)。
* **[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)**：在 Amazon Bedrock 和 Microsoft Foundry 等提供商上，具有[自适应推理](#adaptive-reasoning-and-fixed-thinking-budgets)的模型在关闭思考后仍可能思考。请[降低 effort 级别](#set-the-effort-level)以减少思考。

## 扩展上下文

对于涉及大型代码库的长时间会话，您可以在[支持该功能的模型](https://platform.claude.com/docs/en/models/overview#all-models)上使用 100 万 token 的上下文窗口。

Fable 模型、Sonnet 5 及更高版本、Haiku 5.5 和 Opus 4.7 及更高版本默认运行 1M 窗口，无需 `[1m]` 后缀。这包括 Amazon Bedrock、Google Cloud's Agent Platform 和 Microsoft Foundry 上的会话，以及 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话。要改为以 200K 窗口运行它们，请参阅[关闭 1M 上下文](#turn-off-1m-context)。

Opus 4.6 和 Sonnet 4.6 仅通过其 `[1m]` 变体达到 1M，对该变体的访问取决于您的套餐。在 Max、Ultra、Team 和 Enterprise 套餐上，包括 Team Standard 和 Team Premium 席位，Opus 4.6 与 1M 上下文包含在您的订阅中。Sonnet 4.6 与 1M 上下文在每个订阅套餐上都需要[使用额度](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans)，包括 Max 和 Ultra。

| 套餐 | Opus 4.6 与 1M 上下文 | Sonnet 4.6 与 1M 上下文 |
| - | - | - |
| Max、Ultra、Team 和 Enterprise | 包含在订阅中 | 需要[使用额度](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans) |
| Pro | 需要[使用额度](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans) | 需要[使用额度](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans) |
| API 和按量付费 | 完全访问 | 完全访问 |

Claude Code 仅在直接连接到 Anthropic API 时检查这些套餐要求。如果您将 `ANTHROPIC_BASE_URL` 指向 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway#subscriptions-and-gateways)，且您保存的 claude.ai 登录仍为活跃凭据，Claude Code 不检查您套餐的使用额度。`/model` 中的 `[1m]` 选项保持可用，网关决定请求是否成功。在 v2.1.229 之前，当 Claude Code 无法确认账户上的使用额度时，它在该配置中拒绝 `/model sonnet[1m]`。

对于扩展上下文已包含在订阅中的套餐，使用量仍由您的订阅覆盖。对于通过使用额度访问扩展上下文的套餐，token 将从使用额度中计费。有关 Anthropic API 上长提示词的费用，请参阅[长上下文定价](https://platform.claude.com/docs/en/about-claude/pricing#long-context-pricing)。

### 为 Opus 4.6 或 Sonnet 4.6 选择 1M 上下文

对于 [Pro、Max 和 Ultra 套餐](#sonnet-4-6-model-list)上的 Sonnet 4.6，请使用 `claude --model 'claude-sonnet-4-6[1m]'` 启动会话。

要按名称选择 1M 变体，请在模型别名或完整模型名称后附加 `[1m]` 后缀：

```text theme={null}
# Append [1m] to a full model name
/model claude-opus-4-6[1m]
/model claude-sonnet-4-6[1m]

# Or to an alias: the suffix applies to the model the alias resolves to
/model opus[1m]
```

### LLM 网关后的上下文窗口

如果您将 `ANTHROPIC_BASE_URL` 设置为 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)或其他代理，Claude Code 会为其识别的每个模型提供与该模型在 Anthropic API 上相同的上下文窗口。[默认使用 1M 窗口运行的模型](#extended-context)无需 `[1m]` 变体即可获得 1M 窗口。只能通过其 `[1m]` 变体达到 1M 的模型（例如 Opus 4.6）在不使用该变体时以 200K 运行。

Claude Code 无法检测网关或其后面的服务器强制的更低限制。如果您的网关拒绝超过 200K token 的请求，请在启动 Claude Code 的环境中设置 [`CLAUDE_CODE_AUTO_COMPACT_WINDOW=200000`](https://code.claude.com/docs/zh-CN/env-vars)，以便所有模型上的会话都[在该边界处压缩](#set-the-auto-compact-window)。

### 关闭 1M 上下文

要将会话保持在 200K 窗口，请在您的 shell 或[设置文件](https://code.claude.com/docs/zh-CN/env-vars.md#set-environment-variables)中设置 `CLAUDE_CODE_DISABLE_1M_CONTEXT=1`。Claude Code 会从模型选择器中移除 `[1m]` 模型变体，同时将[默认使用 1M 窗口运行的模型](#extended-context)视为具有 200K 上下文窗口：

* 启用自动压缩时，会话在 200K 边界处通过[自动压缩](#set-the-auto-compact-window)进行压缩。将自动压缩窗口设置在 200K 以上不会解除该限制，因为 Claude Code 将该窗口限制为模型的上下文窗口。
* 禁用自动压缩时，会话在 200K 边界处停止，出现[上下文限制错误](https://code.claude.com/docs/zh-CN/errors.md#prompt-is-too-long)，而不是压缩。

### Haiku 5.5 上下文窗口和定价

在 Anthropic API 上，Haiku 5.5 在所有套餐中均以 1M 上下文窗口运行。

当 Haiku 5.5 请求的提示词超过 100K token 时，每 token 的费用更高。两种费率请参阅 [Anthropic 定价](https://platform.claude.com/docs/en/about-claude/pricing)。默认情况下，Haiku 5.5 会话会在[接近 400K token 时](#compaction-near-400k-on-a-1m-model)压缩，或[在某些情况下更晚压缩](#sessions-that-run-past-400k-on-auto)。要更早压缩，请为该模型[设置更小的自动压缩窗口](#set-the-auto-compact-window)。

## 上下文窗口和自动压缩

自动压缩窗口是指在 Claude Code 压缩对话之前，上下文窗口可以有多满。关于压缩保留和删除的内容，请参阅[压缩后保留的内容](https://code.claude.com/docs/zh-CN/context-window.md#what-survives-compaction)。

### 设置自动压缩窗口

> [!NOTE]
>
> 如果 Claude Code 就 `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 的值发出了警告，请参阅[该变量的值和警告](#claude_code_auto_compact_window-values)。

您可以在以下位置设置自动压缩窗口：

* **对于当前模型，在此会话及以后的会话中**：运行 `/autocompact` 命令并指定一个值，例如 `/autocompact 500k`。Claude Code 将其保存到您的用户设置中 [`modelSettings`](https://code.claude.com/docs/zh-CN/settings-reference#modelsettings) 下的当前模型条目，并将其应用于当前会话。如果更高优先级的[设置作用域](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence)（例如托管设置）为该模型或所有模型设置了自己的窗口，该命令会保存您的值，但会话会保持该作用域的窗口，命令会说明这一点。运行 `/autocompact auto` 以返回为您的模型调整的窗口。在 v2.1.288 之前，该命令会为所有模型保存同一个窗口，即顶层的 `autoCompactWindow`。
* **对于所有模型**：在设置文件中设置 [`autoCompactWindow`](https://code.claude.com/docs/zh-CN/settings-reference#autocompactwindow)，例如在 `~/.claude/settings.json` 中设置 `"autoCompactWindow": 200000`。对于某个模型，您使用 `/autocompact` 为该模型保存的窗口优先于同一文件中的此键。
* **对于一次启动**：使用 [`--autocompact`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 标志启动 Claude Code，例如 `claude --autocompact 500k`。您通过该标志传入的大小会覆盖任何设置作用域（包括托管设置）中设置的窗口，而不会更改您保存的设置。
* **在脚本和云环境中**：将 [`CLAUDE_CODE_AUTO_COMPACT_WINDOW`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 token 数，例如 `200000`。除非 Claude Code [忽略该值](#claude_code_auto_compact_window-values)，否则该变量优先于命令、标志和 `autoCompactWindow` 设置。此时 `/autocompact` 会报告该覆盖而不保存。
* **对于单个子代理**：请参阅[为单个子代理设置自动压缩窗口](https://code.claude.com/docs/zh-CN/sub-agents.md#subagent-auto-compact-window)。

命令和标志接受 100K token 或更大的窗口大小，采用以下任何形式：

* 纯 token 计数，例如 `200000`
* `k` 或 `M` 后缀，例如 `500k` 或 `1M`
* 100 到 1000 之间的裸数字，表示千位，所以 `200` 设置 200,000

无论您以哪种方式设置窗口，Claude Code 都会将其限制在模型的上下文窗口内。

#### 为云端会话保存自动压缩窗口

要为您的[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)设置自动压缩窗口，请在终端、VS Code、[Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)或 claude.ai/code 会话中运行带大小的 [`/autocompact`](#set-the-auto-compact-window)。如果您使用 claude.ai 订阅登录，Claude Code 会将该大小保存到您的账户中，用于当前模型。

请在[项目线程](https://code.claude.com/docs/zh-CN/claude-projects.md)之外、未设置 `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 环境变量的会话中运行该命令。在终端或 VS Code 中，请使用 Claude Code v2.1.340 或更高版本，并启用[功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)。要清除当前模型已保存的大小，请运行 `/autocompact auto`。

云端会话是否使用保存到您账户中的大小取决于会话类型：

* **您启动的大多数云端会话，例如从 claude.ai/code 启动的会话**：这些会话使用保存到您账户中的大小，除非该大小被覆盖，例如在仓库的 `.claude/settings.json` 中，或通过[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#set-environment-variables)的 `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 变量
* **[项目线程](https://code.claude.com/docs/zh-CN/claude-projects.md)、[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)和[自托管会话](https://code.claude.com/docs/zh-CN/self-hosted-environments)**：这些会话不使用保存到您账户中的大小

#### `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 的值和警告

如果警告中引用了您的 `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 值，则表示您的会话并未按您设置的方式使用该值。要消除该警告，请设置一个数字，例如 `CLAUDE_CODE_AUTO_COMPACT_WINDOW=200000`。在 Claude Code v2.1.304 或更高版本上，您也可以用 `k` 表示千、用 `M` 表示百万来书写该数字，例如 `200k` 或 `1M`。

在第一列中找到您的警告措辞，然后横向查看会话使用的窗口以及需要更改的内容：

| 您的警告包含 | 会话使用的窗口 | 需要更改的内容 |
| :- | :- | :- |
| `reads as <N> tokens, so Claude Code treats it as the 100k minimum` | 100,000 token 与模型上下文窗口中的较小者 | 至少设置为 `100000`，例如 `200000`；如果您的 `200` 是指千位，则设置为 `200k` |
| `isn't a usable size, so Claude Code ignores it` | 来自 `--autocompact`、`/autocompact` 或 `autoCompactWindow` 的窗口；如果均未设置，则为[默认值](#default-auto-compact-thresholds) | 设置一个数字，例如 `200000`，或取消设置该变量 |

不带后缀的数字会被读取为相应数量的 token，因此 `CLAUDE_CODE_AUTO_COMPACT_WINDOW=200` 表示 200 个 token，而 `/autocompact 200` 表示 200,000。

### 默认自动压缩阈值

如果您没有设置自动压缩窗口，Claude Code 会在对话达到模型的上下文限制时进行压缩，除了以下会话：

* Sonnet 4.6 和 Opus 4.6（不带[扩展上下文](#extended-context)）在 200K 边界处进行压缩
* 当您设置 [`CLAUDE_CODE_DISABLE_1M_CONTEXT=1`](https://code.claude.com/docs/zh-CN/env-vars) 时，具有原生 1M 窗口的模型（例如 Sonnet 5 和 Fable 模型）在 200K 边界处进行压缩
* 具有原生 1M 窗口的当前模型默认在[接近 400K token](#compaction-near-400k-on-a-1m-model) 时进行压缩，或在[某些情况下更晚](#sessions-that-run-past-400k-on-auto)进行压缩。这些模型包括 Fable 模型、Sonnet 5 及更高版本、Haiku 5.5 以及 Opus 4.7 及更高版本。在自定义 `ANTHROPIC_BASE_URL` 后面，请参阅[网关后面的上下文窗口](#context-window-behind-a-gateway)
* 在 Claude Code 不识别的模型 ID（例如 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)别名）上的会话在 Claude Code 为该 ID 假设的上下文窗口处进行压缩；请参阅[为网关或自定义模型 ID 更正窗口](#correct-the-window-for-a-gateway-or-custom-model-id)
* [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#manage-context)可能会在达到这些阈值之前进行压缩

关于 Claude Code 何时还会压缩您闲置的对话，请参阅 [`idleCompaction`](https://code.claude.com/docs/zh-CN/settings-reference#idlecompaction) 设置。

#### 1M 模型上接近 400K 时的压缩

默认情况下，您的会话使用 `auto`，这是 Anthropic 针对每个模型调整的自动压缩窗口，以实现最佳成本和性能。在[具有原生 1M 上下文窗口的当前模型](#default-auto-compact-thresholds)上，`auto` 为 400K，因此您的会话会在接近 400K token 时进行压缩，或在[某些情况下更晚](#sessions-that-run-past-400k-on-auto)进行压缩。压缩运行得越早，您后续的请求就越小，因此长会话使用的 token 更少。

类似以下的通知表示您的会话处于 400K 的 `auto`：

```text theme={null}
This session is on auto, which now autocompacts near 400k tokens instead of 1m to lower the cost of long sessions. To opt out, run /autocompact 1m.
```

在 400K 的 `auto` 下，压缩大约在 367K token 时运行。

`auto` 是推荐的设置，因此您可以照常继续工作。要使用完整的 1M，请自行设置窗口：

* **在当前模型上使用完整的 1M**：在会话中运行 `/autocompact 1M`。在您自己的机器上，该大小会为该模型版本的后续会话保存，压缩大约在 967K token 时运行。

* **为您的组织保持 1M**：在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中，为每个 1M 模型版本添加一个 [`modelSettings`](https://code.claude.com/docs/zh-CN/settings-reference#modelsettings) 条目，例如 `"claude-opus-5-5": { "autoCompactWindow": 1000000 }`。托管条目会替换开发者为该模型保存的大小。开发者仍可以使用 `--autocompact` 或 `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 覆盖它。

  如果运行 Desktop 应用的计算机尚无托管设置，还需将 [`parentSettingsBehavior`](https://code.claude.com/docs/zh-CN/settings-reference#parentsettingsbehavior) 设置为 `"merge"`，以便 [Desktop 自身的策略](https://code.claude.com/docs/zh-CN/managed-settings.md#let-an-embedding-host-add-policy)仍然适用。如果 Windows 上的 Desktop 用户在 WSL 中工作，还需[允许 WSL 会话](https://code.claude.com/docs/zh-CN/admin-setup.md#wsl-sessions-in-claude-code-desktop)，Desktop 会在托管设备上将其关闭。

* **在云端会话中使用完整的 1M**：在[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#manage-context)中运行 `/autocompact 1M`。请参阅[该命令何时还会为后续云端会话保存该大小](#save-a-window-for-cloud-sessions)。对于某个仓库上的后续会话，将相同的 `modelSettings` 条目提交到其 `.claude/settings.json`。您也可以将 `CLAUDE_CODE_AUTO_COMPACT_WINDOW=1000000` 添加到您云环境的[变量](https://code.claude.com/docs/zh-CN/cloud-environments.md#set-environment-variables)中，这适用于所有模型。[项目的线程](https://code.claude.com/docs/zh-CN/claude-projects.md#choose-models-and-let-claude-manage-context)会保留自己的窗口。

* **为所有模型或在脚本中设置大小**：请参阅[设置自动压缩窗口](#set-the-auto-compact-window)。

您闲置的对话仍可能在低于您设置的大小时进行压缩。要防止这种情况，请关闭[闲置压缩](https://code.claude.com/docs/zh-CN/settings-reference.md#idlecompaction)。

要检查会话的自动压缩窗口，请不带值运行 `/autocompact`。在恢复的对话中，请先等待 Claude 的回复。切换到较新的模型后请再次检查，因为 Anthropic 会继续为未来的模型评估 `auto`，并可能设置不同的窗口。

#### 回答一次性 400K 提示

如果您看到标题为 **Autocompact now defaults to 400k tokens** 的提示，请选择您的哪些原生 1M 模型使用 [400K 的 `auto`](#compaction-near-400k-on-a-1m-model)：

| 如果您选择 | 这些模型会发生什么 |
| :- | :- |
| **Apply (all models)** | 它们会切换到 `auto`，您为它们保存的大小会丢失 |
| 仅为当前模型选择 **Apply** | 该模型切换到 `auto`。其他模型保留其已保存的大小；如果它们原本处于 `auto`，则会保存为 1M。 |
| **Keep** | 您保存的大小保持不变，`/model` 选择器中原本处于 `auto` 的模型会保存为 1M。当您切换到之后发布的模型版本时，您没有为其保存的大小。 |

如果您关闭该提示，不会更改任何设置，因此处于 `auto` 的模型会在接近 400K 时进行压缩。要稍后更改您的回答，请为您正在使用的模型运行 `/autocompact 1M` 或 `/autocompact auto`。

如果您使用 claude.ai 订阅登录，您的 **Apply** 或 **Keep** 回答可以沿用到您的云端会话。如果新的云端会话没有遵循您的回答，请[为云端会话保存或清除自动压缩窗口](#save-a-window-for-cloud-sessions)。

#### 默认情况下超过 400K 的会话

在以下等情况中，您的会话在当前原生 1M 模型上的自动压缩窗口大于 400K，因此会话在压缩之前可能会超过 400K token：

| 情况 | 会话使用的自动压缩窗口 |
| :- | :- |
| 您在每个请求中发送超过约 180K token 的系统提示词、工具和指令文件 | 为该对话调高 |
| 您通过恢复已超过 400K token 的对话来启动会话，例如使用 `claude --resume` | 1M，直到对话被压缩 |
| 您运行 [Desktop 定时任务](https://code.claude.com/docs/zh-CN/desktop-scheduled-tasks.md)、[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)或[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments)中的会话 | 1M |
| 您运行的 Claude Code 版本早于 v2.1.334。对于本地 Desktop 会话，请检查 [Code 选项卡的 Claude Code 版本](https://code.claude.com/docs/zh-CN/desktop.md#claude-code-version-in-the-code-tab)，它可能与您终端中的版本不同。 | 1M |

要更早压缩，请[设置更小的窗口](#set-the-auto-compact-window)；如果您运行的是旧版本，也可以更新 Claude Code。

如果您看到通知 `Raised this conversation's auto-compact window`，请改为使用更少的工具或更短的指令文件，因为较小的窗口可能在每次压缩后立即再次填满。在终端会话中，运行 `/autocompact` 以查看调高后的大小。

### 为网关或自定义模型 ID 更正窗口

以下任一警告都表示 Claude Code 无法识别您会话的模型 ID，并假设其上下文窗口为警告中指出的大小：

```text theme={null}
⚠ Model "my-gateway-opus" isn't recognized · context assumed to be 1m tokens · ...
Claude Code doesn't recognize the model "my-gateway-opus", so it assumes a context window of 1m tokens. Update Claude Code, or see https://code.claude.com/docs/en/model-config#correct-the-window-for-a-gateway-or-custom-model-id to set the window.
```

Claude Code 会[自动压缩](#default-auto-compact-thresholds)对话以适应假设的窗口，因此如果警告中指出的正是模型的实际上下文窗口，则无需更正。否则，请将实际窗口告知 Claude Code：

* **比您的 Claude Code 版本更新的模型**：在 shell 中运行 `claude update`。如果更新后 Claude Code 能识别该 ID，则无需再配置其他内容。
* **您的网关或提供商为 Claude Code 已知模型使用的名称**：添加一个 [`modelOverrides`](#override-model-ids-per-version) 条目，将 Anthropic 模型 ID 映射到您的 ID，例如 `"claude-opus-4-8": "my-gateway-opus"`。您也可以改为在 [`modelPicker`](https://code.claude.com/docs/zh-CN/settings-reference#fields-for-modelpicker) 行中列出您的 ID，并将 `behavesAs` 设置为该模型。无论采用哪种方式，Claude Code 随后都会将该 ID 视为该模型。
* **具有 1M 窗口的模型**：在设置模型的位置为 ID 追加 `[1m]`，例如在 shell 中运行 `claude --model 'my-gateway-opus[1m]'`。如果您[关闭了 1M 上下文](#turn-off-1m-context)，则无论是否带有该后缀，您获得的窗口都相同。
* **任何其他窗口**：在启动 Claude Code 的环境中将 [`CLAUDE_CODE_MAX_CONTEXT_TOKENS`](https://code.claude.com/docs/zh-CN/env-vars) 设置为以 token 为单位的窗口大小，例如 `CLAUDE_CODE_MAX_CONTEXT_TOKENS=400000`。对于不以 `claude-` 开头且没有 `[1m]` 后缀的无法识别的 ID，该变量会单独生效。对于任何其他 ID，请先查看[它适用于哪些 ID](#which-ids-claude_code_max_context_tokens-applies-to)。

一旦 Claude Code 识别了该 ID 或使用了您提供的窗口，在该 ID 上启动会话时就不会再出现该警告。

#### `CLAUDE_CODE_MAX_CONTEXT_TOKENS` 适用于哪些 ID

在 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)或其他自定义部署上，Claude Code 可能会为模型 ID 假设一个与模型实际窗口不同的上下文窗口，无论它是否将 ID 解析为 Claude 模型。设置 [`CLAUDE_CODE_MAX_CONTEXT_TOKENS`](https://code.claude.com/docs/zh-CN/env-vars) 为 Claude Code 应该假设的窗口。

对于无法识别的 ID、带有 `[1m]` 的无法识别的 ID 以及 Claude Code 能识别的 ID，该变量的作用方式各不相同：

* 如果 Claude Code 无法识别该 ID，且该 ID 不包含 `[1m]`，则该变量会单独生效，主动压缩会在声明的窗口处继续进行。对于 `claude-sonnet-latest` 之类的 ID，这需要 Claude Code v2.1.324 或更高版本。
* 如果 Claude Code 无法识别该 ID，且该 ID 包含 `[1m]`（任何大小写），Claude Code 会为其假设 1M 窗口。该变量中小于 1M 的值不会单独生效。要在保持主动压缩的同时更正窗口，还需设置 [`CLAUDE_CODE_DISABLE_1M_CONTEXT=1`](https://code.claude.com/docs/zh-CN/env-vars)。设置该变量后，Claude Code 会像对待不带 `[1m]` 的相同 ID 一样确定该 ID 的窗口大小，因此 `CLAUDE_CODE_MAX_CONTEXT_TOKENS` 会生效。

  当声明的窗口大于 200K 时，在此配置中出现[200K 限制未被强制执行](https://code.claude.com/docs/zh-CN/errors.md#the-200k-limit-isnt-enforced)的警告是预期的。
* 如果 ID 解析为 Claude Code 识别的模型，则该变量仅在您同时设置 [`DISABLE_COMPACT`](https://code.claude.com/docs/zh-CN/env-vars) 时生效，这会禁用所有压缩。

  例如，包含 Claude Code 知道的 Claude 模型名称的 ID（例如 `anthropic/claude-opus-4-8`、`us.anthropic.claude-…-v1:0` 或带日期的 `claude-sonnet-4-5@20250929`）解析为该模型。这包括也包含 `[1m]` 的 ID：即使设置了 `CLAUDE_CODE_DISABLE_1M_CONTEXT`，Claude Code 也会将 `claude-opus-4-8[1m]` 解析为 Opus 4.8。

对于 Claude Code 不识别的模型 ID，设置 [`CLAUDE_CODE_DISABLE_UNKNOWN_MODEL_WINDOW_ENFORCEMENT=1`](https://code.claude.com/docs/zh-CN/env-vars) 以让 Claude Code 仅在 API 以 Claude Code 识别的[过长错误](https://code.claude.com/docs/zh-CN/errors.md#prompt-is-too-long)拒绝对话后才进行压缩。当网关[将错误重写](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md#troubleshoot-gateway-errors)为 Claude Code 不识别的措辞时，Claude Code 不会运行该恢复。

## 检查您当前的模型

您可以在两个位置查看您当前使用的模型：

* 在[状态行](https://code.claude.com/docs/zh-CN/statusline.md)中（如果已配置）
* 在 `/status` 中，它也显示您的账户信息

## 添加自定义模型选项

使用 `ANTHROPIC_CUSTOM_MODEL_OPTION` 向 `/model` 选择器添加单个自定义条目，而无需替换内置别名。这对于测试 Claude Code 默认不列出的模型 ID 很有用。对于 LLM 网关部署，当设置 `CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY=1` 时，Claude Code 可以从网关的 `/v1/models` 端点自动填充选择器，因此仅当发现被禁用或未返回您想要的模型时才需要此变量。请参阅 [网关模型发现](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#model-discovery)。

要列出多个模型，按您自己的顺序和您选择的标签，请设置 [`modelPicker`](https://code.claude.com/docs/zh-CN/settings-reference#modelpicker)。其条目说明当该阵容替换内置阵容时选择器保留哪些行。

此示例设置所有三个变量以使网关路由的 Opus 部署可选择。Claude Code 在启动时读取环境变量，因此在启动 `claude` 之前运行导出，或重启现有会话以获取它们：

```bash theme={null}
export ANTHROPIC_CUSTOM_MODEL_OPTION="my-gateway/claude-opus-5-5"
export ANTHROPIC_CUSTOM_MODEL_OPTION_NAME="Opus via Gateway"
export ANTHROPIC_CUSTOM_MODEL_OPTION_DESCRIPTION="Custom deployment routed through the internal LLM gateway"
```

`ANTHROPIC_CUSTOM_MODEL_OPTION_NAME` 和 `ANTHROPIC_CUSTOM_MODEL_OPTION_DESCRIPTION` 是可选的：

* 如果您省略名称，当 Claude Code [识别 ID](#customize-pinned-model-display-and-capabilities) 时条目显示模型的名称，否则显示模型 ID。
* 如果您省略描述，Claude Code 使用 `Custom model (<model-id>)`。

Claude Code 在内置条目之后列出自定义条目，您追加的任何 [`modelPicker`](https://code.claude.com/docs/zh-CN/settings-reference#modelpicker) 行都在其后面。

当设置 [`availableModels`](#restrict-model-selection) 时，也要在允许列表中包含自定义模型 ID。否则 Claude Code 会从选择器中过滤自定义条目，并拒绝对其进行 `--model` 选择，就像任何其他被排除的模型一样。

嵌入了系列名称的自定义 ID（例如 `my-gateway/claude-opus-5-5`），计为该系列的特定条目并禁用其通配符，因此还要列出您打算保持可选择的版本。请参阅 [合并行为](#merge-behavior)。

## 环境变量

使用以下环境变量来控制别名映射到的模型名称。每个值必须是完整的模型名称，或您的 API 提供商的等效标识符。要选择会话启动时使用的模型，请设置 [`ANTHROPIC_DEFAULT_MODEL`](#set-a-default-model-for-new-sessions)，此表中省略了该变量。

| 环境变量 | 描述 |
| - | - |
| `ANTHROPIC_DEFAULT_FABLE_MODEL` | 用于 `fable` 的模型，以及 Claude Code 识别为 Fable 模型的模型 ID，用于[第三方提供商上的自动模型回退](#automatic-model-fallback) |
| `ANTHROPIC_DEFAULT_OPUS_MODEL` | 用于 `opus` 的模型，或在计划模式活跃时用于 `opusplan` 的模型。 |
| `ANTHROPIC_DEFAULT_SONNET_MODEL` | 用于 `sonnet` 的模型，或在计划模式不活跃时用于 `opusplan` 的模型。 |
| `ANTHROPIC_DEFAULT_HAIKU_MODEL` | 用于 `haiku` 的模型，或用于后台功能的模型 |
| `CLAUDE_CODE_SUBAGENT_MODEL` | [子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-a-model)、[agent team](https://code.claude.com/docs/zh-CN/agent-teams.md#specify-teammates-and-models) 队友和[工作流](https://code.claude.com/docs/zh-CN/workflows.md) Agent 的默认模型，适用于未以其他方式分配模型的情况。接受别名（如 `haiku`）或完整模型名称。每次调用的模型或定义的 `model` 字段（包括 `inherit`）优先。要改变这一点，请设置 [`CLAUDE_CODE_SUBAGENT_MODEL_FORCE`](https://code.claude.com/docs/zh-CN/sub-agents#run-every-subagent-on-one-model) |

在第三方提供商上，[自定义固定模型显示和功能](#customize-pinned-model-display-and-capabilities)描述了固定模型在 `/model` 选择器中的行显示的内容。

注意：`ANTHROPIC_SMALL_FAST_MODEL` 已弃用，改为使用 `ANTHROPIC_DEFAULT_HAIKU_MODEL`。

## 为第三方部署固定模型

在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md)、[Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md)、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 或 [Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-models-on-google-cloud-anthropic-managed.md) 上推出 Claude Code 之前，请先固定模型版本。固定版本后，您可以控制用户何时迁移到新模型。

不固定模型，Claude Code 会使用模型别名（如 `fable`、`opus`、`sonnet` 和 `haiku`），这些别名会解析为每个提供商的内置默认模型 ID。该默认值可能滞后于最新的 Anthropic 版本，并且它指向的模型可能尚未在用户账户中启用。当默认值不可用时：

* **Amazon Bedrock 和 Google Cloud's Agent Platform**：经过[启动检查](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#startup-model-checks)后，用户会看到通知，会话会回退到该默认模型的早期版本。当默认值是 Opus 模型且没有可用的 Opus 版本时，会话会回退到默认 Sonnet 模型。
* **Microsoft Foundry**：Claude Code 会切换到较旧的模型，或者请求失败。

在 Amazon Bedrock 和 Google Cloud's Agent Platform 上，以特定 Sonnet 或 Opus 版本启动会话的用户（例如使用 `--model`、`ANTHROPIC_MODEL` 或 `model` 设置），会将该版本固定为会话的默认值，用于匹配的别名：启动检查会跳过它替换的内置默认值，并且不显示回退通知。在 v2.1.211 之前，即使会话模型被显式配置，检查也会运行并可能显示通知。

> [!WARNING]
>
> 如果您使用 [Google Cloud's Agent Platform](https://docs.cloud.google.com/gemini-enterprise-agent-platform/models/partner-models/claude/sonnet-4-5)、[Microsoft Foundry、Claude Platform on AWS 或 Claude Models on Google Cloud (Anthropic managed)](https://platform.claude.com/docs/en/about-claude/model-deprecations)，请停止使用 Sonnet 4.5。该模型已在这些平台上停用，因此请更新您的配置：
>
> * **在任何 Claude Code 版本上**：在您的配置中凡是指定 Sonnet 4.5 的地方（如 `ANTHROPIC_DEFAULT_SONNET_MODEL` 或 `ANTHROPIC_MODEL` 环境变量、`--model` 标志或 `availableModels` 允许列表），都将其替换。
> * **在 v2.1.332 之前的 Claude Code 上，在 Agent Platform 或 Microsoft Foundry 上**：`sonnet` 别名解析为 Sonnet 4.5，Microsoft Foundry 上的默认模型也是如此。请将 `ANTHROPIC_DEFAULT_SONNET_MODEL` 环境变量设置为较新的模型（如 `claude-sonnet-5`），在 Microsoft Foundry 上则设置为较新模型的部署名称。同时设置 `ANTHROPIC_DEFAULT_OPUS_MODEL` 环境变量，否则 Agent Platform 上的默认模型可能会变成您设置的 Sonnet 模型。
>   * 如果强制执行的 `availableModels` 列表包含 `sonnet` 但不包含 Opus，请在该列表中用较新模型的 ID 替换该别名。
>
> 在这些平台上，对 Sonnet 4.5 的请求会失败，包括后台任务。

对您的提供商使用以下环境变量和特定版本的模型 ID：

| 提供商 | 示例 |
| :- | :- |
| Amazon Bedrock | `export ANTHROPIC_DEFAULT_OPUS_MODEL='us.anthropic.claude-opus-4-8'` |
| Google Cloud's Agent Platform | `export ANTHROPIC_DEFAULT_OPUS_MODEL='claude-opus-4-8'` |
| Microsoft Foundry | `export ANTHROPIC_DEFAULT_OPUS_MODEL='claude-opus-4-8'` |

对 `ANTHROPIC_DEFAULT_FABLE_MODEL`、`ANTHROPIC_DEFAULT_SONNET_MODEL` 和 `ANTHROPIC_DEFAULT_HAIKU_MODEL` 应用相同的模式。有关所有提供商的当前和旧版模型 ID，请参阅[模型概览](https://platform.claude.com/docs/en/about-claude/models/overview)。要将用户升级到新模型版本，请更新这些环境变量并重新部署。

### 已固定的模型 ID 的上下文窗口

已固定的模型 ID 的[上下文窗口](#extended-context)取决于 Claude Code 将该 ID 匹配到哪个模型。例如，当 ID 包含模型的 Anthropic API ID（`us.anthropic.claude-opus-4-8` 就是这种情况），或者某个 [`modelOverrides`](#override-model-ids-per-version) 条目将该模型映射到该 ID 时，即视为匹配。

以下是各类 ID 的默认窗口：

* **匹配到原生支持 1M 窗口的模型（例如 Opus 4.8 或 Sonnet 5）的 ID**：1M
* **匹配到其他模型的 ID**：200K。对于 Opus 4.6 或 Sonnet 4.6，在 ID 后追加 `[1m]` 即可获得 1M。
* **Claude Code 无法匹配到任何模型的 ID**：1M。如果该 ID 背后的模型支持的窗口更小，请[设置真实窗口](#correct-the-window-for-a-gateway-or-custom-model-id)。在 v2.1.323 之前，Claude Code 默认假定为 200K，因此在这些版本上，如果模型支持 1M，请在 ID 后追加 `[1m]`。

以下示例以 1M 上下文窗口固定 Opus 4.6：

```bash theme={null}
export ANTHROPIC_DEFAULT_OPUS_MODEL='claude-opus-4-6[1m]'
```

以下规则适用于 `[1m]` 后缀：

* Claude Code 在将模型 ID 发送到您的提供商之前会删除该后缀。
* 仅当底层模型[支持 1M 上下文](https://platform.claude.com/docs/en/build-with-claude/context-windows#context-window-sizes-by-model)时才附加 `[1m]`。
* 要在 Amazon Bedrock、Google Cloud's Agent Platform 或 Microsoft Foundry 上获得 1M 窗口，请在每个指定 Opus 4.6 或 Sonnet 4.6 的变量中添加该后缀。

如果不想在 `ANTHROPIC_DEFAULT_OPUS_MODEL` 中添加后缀也能使用 1M 窗口，用户可以运行 `/model opus[1m]`，Claude Code 会将该后缀应用到该变量指定的模型上。`/model sonnet[1m]` 的工作方式相同。

### 将提供商模型 ID 添加到 `availableModels` 允许列表

[`availableModels`](#restrict-model-selection) 过滤会匹配模型别名（如 `opus`）、版本前缀（如 `claude-opus-4-8`）或完整的提供商形式模型 ID。`us.anthropic.` 等提供商特定前缀不会被去除，因此要允许某个特定模型，请通过 [`modelOverrides`](#override-model-ids-per-version) 映射它，或列出其完整的提供商形式 ID：

* **Google Cloud's Agent Platform**：当 Claude Code 请求的 ID 带有 `@` 日期（如 `claude-sonnet-4-5@20250929`）时，请在允许列表条目中包含该日期。单独的 `claude-sonnet-4-5` 在任一 [`availableModelsMatch`](https://code.claude.com/docs/zh-CN/settings-reference#availablemodelsmatch) 设置下都不会匹配该 ID。
* **固定模型**：列出您在该模型的 `ANTHROPIC_DEFAULT_*_MODEL` 变量中设置的值

在匹配之前，允许列表条目和所请求模型中的任何 `[1m]` 后缀都会被去除。

#### 隐藏固定模型的较旧版本

在 Amazon Bedrock 和 Google Cloud's Agent Platform 上，`/model` 选择器可能会列出比您通过 `ANTHROPIC_DEFAULT_*_MODEL` 变量固定的版本更旧的版本。例如，如果您在 Amazon Bedrock 上固定了 `us.anthropic.claude-opus-4-8`，使用 Claude Code v2.1.345 或更高版本的用户还可以选择 **Opus 4.7** 或 **Opus 4.6 (1M context)**。这些较旧版本可能包括您尚未在提供商处启用的版本。

默认情况下，选择器会隐藏固定模型每个较新版本对应的行，除非会话正在使用该版本或在该版本上启动。要同时隐藏较旧版本，请将 [`modelPicker`](https://code.claude.com/docs/zh-CN/settings-reference#modelpicker) 键添加到您的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中，并将其 `replaceBuiltInOptions` 字段设置为 `true`。然后在 `options` 字段中列出要显示的行：

* **固定模型**：使用[别名](#model-aliases)，例如 `opus`
* **其他模型**：使用提供商的模型 ID
* **回退**：为了让[自动模型回退](#automatic-model-fallback)保持正常工作，请添加各备用版本在您提供商处的 ID。例如，如果您尚未固定 Opus，请添加 4.8、5 和 5.5 版本；如果您尚未固定 Sonnet，请添加 5 和 5.5 版本。

以下示例在固定了 Fable、Opus、Sonnet 和 Haiku 的部署中隐藏较旧版本：

```json theme={null}
{
  "modelPicker": {
    "replaceBuiltInOptions": true,
    "options": [
      { "model": "fable" },
      { "model": "opus" },
      { "model": "sonnet" },
      { "model": "haiku" }
    ]
  }
}
```

要确认更改，请在新会话中运行 `/model`。选择器会显示 **Default** 行、您列表中的行（例如 **opus**），以及会话正在使用的任何其他模型。

用户仍然可以通过 ID 选择被隐藏的模型，例如使用 `--model` 标志。要阻止某个模型，请参阅[限制模型选择](#restrict-model-selection)。

### 自定义固定模型显示和功能

当您在第三方提供商上固定模型时，其在 `/model` 选择器中的行如果 Claude Code 识别固定 ID，则默认显示模型的名称，否则显示原始 ID：

* **已识别**：Claude Code 知道的模型的确切 ID，例如其 Anthropic API ID 或您的提供商或网关的形式，带或不带 `[1m]` 后缀。固定 `us.anthropic.claude-sonnet-4-5-20250929-v1:0`，该行显示 `Sonnet 4.5`。
* **未识别**：任何其他 ID，例如应用推理配置文件 ARN 或 Claude Code 不知道的模型版本，除非 [`modelOverrides`](#override-model-ids-per-version) 条目将模型映射到该 ID。在 Microsoft Foundry 上，部署名称是用户定义的，因此 Claude Code 在那里永远不会识别固定 ID，无论是否映射，该行默认显示部署名称。

当行显示模型的名称时，其默认描述包括固定 ID。

您可以自己设置显示名称和描述，并为每个固定模型使用伴随环境变量声明功能。这些变量在第三方提供商（如 Amazon Bedrock、Google Cloud's Agent Platform 和 Microsoft Foundry）上生效。`_NAME` 和 `_DESCRIPTION` 变量在 `ANTHROPIC_BASE_URL` 指向 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway) 时也生效。

| 环境变量 | 描述 |
| - | - |
| `ANTHROPIC_DEFAULT_OPUS_MODEL_NAME` | 固定 Opus 模型在 `/model` 选择器中的显示名称。未设置时，如果 Claude Code 识别固定 ID，该行显示模型的名称，否则显示固定 ID |
| `ANTHROPIC_DEFAULT_OPUS_MODEL_DESCRIPTION` | 固定 Opus 模型在 `/model` 选择器中的显示描述。未设置时，该行显示以 `Custom Opus model` 开头的默认描述 |
| `ANTHROPIC_DEFAULT_OPUS_MODEL_SUPPORTED_CAPABILITIES` | 固定 Opus 模型支持的功能的逗号分隔列表 |

相同的 `_NAME`、`_DESCRIPTION` 和 `_SUPPORTED_CAPABILITIES` 后缀可用于 `ANTHROPIC_DEFAULT_SONNET_MODEL`、`ANTHROPIC_DEFAULT_HAIKU_MODEL`、`ANTHROPIC_DEFAULT_FABLE_MODEL` 和 `ANTHROPIC_CUSTOM_MODEL_OPTION`。

Claude Code 通过将模型 ID 与已知模式匹配来启用 [effort 级别](#adjust-effort-level)和[扩展思考](#extended-thinking)等功能。提供商特定的 ID（如 Amazon Bedrock ARN 或自定义部署名称）通常与这些模式不匹配，导致支持的功能被禁用。设置 `_SUPPORTED_CAPABILITIES` 以告诉 Claude Code 模型实际支持的功能：

| 功能值 | 启用 |
| - | - |
| `effort` | [effort 级别](#adjust-effort-level)和 `/effort` 命令 |
| `xhigh_effort` | `xhigh` effort 级别 |
| `max_effort` | `max` effort 级别 |
| `thinking` | [扩展思考](#extended-thinking) |
| `adaptive_thinking` | 根据任务复杂性动态分配思考的自适应推理 |
| `interleaved_thinking` | 工具调用之间的思考 |

设置 `_SUPPORTED_CAPABILITIES` 时，Claude Code 会为匹配的固定模型启用列出的功能，并禁用未列出的功能。未设置该变量时，Claude Code 回退到基于模型 ID 的内置检测。

此示例将 Opus 固定到 Amazon Bedrock 自定义模型 ARN，设置友好名称，并声明其功能：

```bash theme={null}
export ANTHROPIC_DEFAULT_OPUS_MODEL='arn:aws:bedrock:us-east-1:123456789012:custom-model/abc'
export ANTHROPIC_DEFAULT_OPUS_MODEL_NAME='Opus via Bedrock'
export ANTHROPIC_DEFAULT_OPUS_MODEL_DESCRIPTION='Opus 4.7 routed through a Bedrock custom endpoint'
export ANTHROPIC_DEFAULT_OPUS_MODEL_SUPPORTED_CAPABILITIES='effort,xhigh_effort,max_effort,thinking,adaptive_thinking,interleaved_thinking'
```

### 按版本覆盖模型 ID

在嵌入 Claude Code 并设置 [`CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST`](https://code.claude.com/docs/zh-CN/env-vars) 的平台上，主机的模型配置优先于托管模型设置，而托管 `availableModels` 允许列表保持有效，除非主机提供自己的；[托管设置优先级的例外](https://code.claude.com/docs/zh-CN/settings.md#exceptions-to-managed-settings-precedence)说明主机覆盖的键和变量。

上面的家族级环境变量为每个家族别名配置一个模型 ID。如果您需要将同一家族中的多个版本映射到不同的提供商 ID，请改用 `modelOverrides` 设置。

`modelOverrides` 将单个 Anthropic 模型 ID 映射到 Claude Code 发送到您的提供商 API 的提供商特定字符串。当用户在 `/model` 选择器中选择映射的模型时，Claude Code 会使用您配置的值而不是内置默认值。

这让企业管理员可以将每个模型版本路由到特定的 Amazon Bedrock 推理配置文件 ARN、Google Cloud's Agent Platform 版本名称或 Microsoft Foundry 部署名称，用于治理、成本分配或区域路由。

在您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中设置 `modelOverrides`：

```json theme={null}
{
  "modelOverrides": {
    "claude-opus-4-7": "arn:aws:bedrock:us-east-2:123456789012:application-inference-profile/opus-prod",
    "claude-opus-4-6": "arn:aws:bedrock:us-east-2:123456789012:application-inference-profile/opus-46-prod",
    "claude-sonnet-4-6": "arn:aws:bedrock:us-east-2:123456789012:application-inference-profile/sonnet-prod"
  }
}
```

键必须是[模型概览](https://platform.claude.com/docs/en/about-claude/models/overview)中列出的 Anthropic 模型 ID。对于带日期的模型 ID，请包含日期后缀，完全按照其显示的方式。未知的键会被忽略。

要停止针对网关别名等 ID 的 `[claude-code:unrecognized_model]` [诊断行](https://code.claude.com/docs/zh-CN/errors.md#unrecognized-model-id-on-a-request)，请添加一个以该 ID 作为其值的条目。

覆盖替换了支持 `/model` 选择器中每个条目的内置模型 ID。在 Amazon Bedrock 上，`modelOverrides` 条目优先于 Claude Code 在启动时自动发现的任何推理配置文件。Claude Code 将已经是提供商原生的值（如 Amazon Bedrock 推理配置文件 ARN 或 Microsoft Foundry 部署名称）按原样传递给提供商。

#### 将 `modelOverrides` 与 `--model` 和 `availableModels` 一起使用

当您直接通过 `--model`、`ANTHROPIC_MODEL` 环境变量或 `ANTHROPIC_DEFAULT_*_MODEL` 环境变量传递 Anthropic 模型 ID 时，覆盖同样适用。在 v2.1.200 之前，`--model` 和环境变量的值会原样发送给提供商，而不经过覆盖映射。

在 Amazon Bedrock、Google Cloud's Agent Platform 和 [Mantle](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#use-the-mantle-endpoint) 上，没有 `modelOverrides` 条目的 Anthropic 模型 ID 会在提供商支持该模型版本时解析为提供商特定 ID。Mantle 仅支持部分版本。对于不在该范围内的 Anthropic 模型 ID，Claude Code 会将原始 ID 直接发送给 Mantle 而不进行映射，除非有 `modelOverrides` 条目涵盖它。

`modelOverrides` 与 `availableModels` 一起工作。允许列表针对 Anthropic 模型 ID 进行评估，而不是覆盖值，因此 `availableModels` 中的条目（如 `"opus"`）即使在 Opus 版本映射到 ARN 时也会继续匹配。当在托管设置中设置 `enforceAvailableModels` 时，强制执行的默认值仅通过来自[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)的 `modelOverrides` 解析。管理员的映射（如固定到推理配置文件 ARN 的版本）在强制执行的默认值中得到遵守。来自用户或项目设置的覆盖不会影响它。

当 `availableModels` 在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中设置时，仅来自托管设置的 `modelOverrides` 适用于通过 `--model` 或上述环境变量直接传递的 Anthropic 模型 ID。Claude Code 忽略用户或项目设置中针对这些 ID 的覆盖，并且永远不会通过任何设置源的 `modelOverrides` 解析托管列表排除的 ID。此托管源限制需要 Claude Code v2.1.200 或更高版本。有关如何处理被阻止的 ID，请参阅[限制模型选择](#restrict-model-selection)。

## 版本历史

此表列出了每个模型别名更改其解析模型的 Claude Code 版本，最新版本在前。

| 版本 | 更改 |
| :- | :- |
| v2.1.354 | `opus` 解析为 Opus 5.6，`sonnet` 解析为 Sonnet 5.6。在 Claude apps 网关会话中，只有在网关[提供这些模型](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#offer-a-later-opus-or-sonnet)之后，别名才会解析为这些模型。更早版本在 Amazon Bedrock Invoke API 上使用 Sonnet 4.5，在 Claude Platform on AWS 上使用 Sonnet 4.6，在 Claude Models on Google Cloud（Anthropic managed）上使用 Sonnet 5.5 |
| v2.1.354 | 在 Amazon Bedrock Invoke API 上，[欧盟和亚太区域](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#when-a-default-model-would-run-outside-your-region)可以继续使用 Opus 5.5 和 Sonnet 4.5 |
| v2.1.354 | 在 `default` 原先解析为 Sonnet 5.5 的情况下（例如在 Microsoft Foundry 上），现在解析为 Sonnet 5.6。在 Enterprise 套餐之外，在 `opus` 解析为 Opus 5.6 的提供商上，Opus 默认模型也解析为 Opus 5.6 |
| v2.1.352 | 在 Claude apps 网关会话中，`opus` 和 `sonnet` 解析为[由网关设置](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#which-opus-and-sonnet-versions-developers-get)的版本 |
| v2.1.332 | `sonnet` 在 Google Cloud 的 Agent Platform 和 Microsoft Foundry 上解析为 Sonnet 5.5，在仅使用 Mantle 的会话中解析为 Sonnet 5。在 Foundry 上，`opus` 和 `default` 分别解析为 Opus 5.5 和 Sonnet 5.5 |
| v2.1.321 | `fable` 解析为 Fable 5.2，Claude 应用网关会话中除外 |
| v2.1.321 | `best` 解析为与 `opus` 相同的模型。在可使用 Fable 的情况下，更早版本使用 `fable` 所解析的模型 |
| v2.1.293 | `haiku` 在 Anthropic API 上解析为 Haiku 5.5 |
| v2.1.284 | `sonnet` 在 Anthropic API 上解析为 Sonnet 5.5 |
| v2.1.280 | `opus` 在 Anthropic API、Claude Platform on AWS、Amazon Bedrock 和 Google Cloud 的 Agent Platform 上解析为 Opus 5.5 |
| v2.1.280 | `default` 在订阅套餐和 Anthropic API 上解析为 Opus 5.5。更早版本在 Pro 和 Team Standard 上使用 Sonnet |
| v2.1.257 | `fable` 解析为 Fable 5.1，Claude 应用网关会话中除外 |
| v2.1.219 | `opus` 在 Anthropic API、Claude Platform on AWS、Amazon Bedrock 和 Agent Platform 上解析为 Opus 5 |
| v2.1.207 | `opus` 在 Claude Platform on AWS、Amazon Bedrock 和 Agent Platform 上解析为 Opus 4.8 |
| v2.1.197 | `sonnet` 在 Anthropic API 上解析为 Sonnet 5 |
| v2.1.154 | `opus` 在 Anthropic API 上解析为 Opus 4.8 |
| 更早版本 | `opus` 在 Claude Platform on AWS 上解析为 Opus 4.7，在 Amazon Bedrock 和 Agent Platform 上解析为 Opus 4.6。`fable` 在每个提供商上解析为 Fable 5，`haiku` 在每个提供商上解析为 Haiku 4.5 |
