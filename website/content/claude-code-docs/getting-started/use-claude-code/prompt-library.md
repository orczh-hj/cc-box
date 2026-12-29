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

# 提示词库

> 复制粘贴提示词到 Claude Code，按任务和角色标记。

这是一个提示词库，可以复制到 Claude Code 中使用。使用它来探索你还没有尝试过的工作方式，或者当你不确定从哪里开始时。

这些提示词来自各种 Anthropic 指南，包括[常见工作流](https://code.claude.com/docs/zh-CN/common-workflows.md)、[最佳实践](https://code.claude.com/docs/zh-CN/best-practices.md)和[Anthropic 团队如何使用 Claude Code](https://claude.com/blog/how-anthropic-teams-use-claude-code)。它们是起点而不是脚本。选择提示词的标题并阅读**为什么这样做有效**，了解其背后的模式，以便您编写自己的提示词。

在将这些示例提示词发送给 Claude Code 之前，请将文件名和数字等细节替换为您自己的内容。

* **快速熟悉新仓库**：`给我概述一下这个代码库：架构、关键目录，以及各部分之间如何关联`
* **解释不熟悉的代码**：`解释 src/scheduler/queue.ts 的作用以及数据如何在其中流动。将其写成一个带图表的 HTML 页面，然后在我的浏览器中打开它`
* **找到某个行为发生的位置**：`我们在哪里验证上传的文件类型？`
* **删除前检查会破坏什么**：`如果我删除retryWithBackoff 辅助函数，会破坏什么？`
* **追踪代码如何演变**：`查看 internal/auth/session.go 的提交历史，总结它是如何演变的以及原因`
* **开始前确定更改的范围**：`要在设置中添加深色模式开关，我需要修改哪些文件？`
* **向代码库提出产品问题**：`我是PM。请带我了解当用户点击导出为 PDF时会发生什么，从 UI 一直到最终结果`
* **在改动代码前规划多文件更改**：`规划如何重构支付模块以支持多种货币。列出需要修改的文件，但暂时不要编辑任何内容`
* **通过访谈起草规范**：`我想构建按工作区划分的速率限制。就实现、UX、边界情况和权衡向我提问，直到所有内容都覆盖到，然后将规范写入 SPEC.md`
* **将会议转化为工单**
  * 需要：您的问题跟踪器添加为 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai) 或 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)。
  * `阅读 @meeting-notes.md 并整理出行动项，然后在我们的问题跟踪器中为每一项创建一个包含验收标准的工单`
* **构建前梳理边界情况**：`列出设计中需要覆盖的文件上传流程的错误状态、空状态和边界情况`
* **将设计稿转化为可运行的原型**
  * 粘贴、拖动或 @-提及您的设计稿图片，然后发送此内容：
  * `这是一份设计稿。构建一个可以点击操作的可运行原型，与其中展示的布局和状态保持一致`
* **根据截图实现并自行检查**
  * 需要：Claude 能够呈现和截图结果的方式。[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md#preview-your-app)内置了此功能。在终端中，安装 [Chrome 扩展](https://code.claude.com/docs/zh-CN/chrome.md)或 Playwright [MCP](https://code.claude.com/docs/zh-CN/mcp.md) 服务器。
  * 粘贴、拖动或 @-提及您的设计图像，然后发送此内容：
  * `实现这个设计，然后对结果截图，与原图进行比较，并修复所有差异`
* **遵循现有模式**：`查看 现有的 webhook 处理程序 的实现方式以理解其模式，然后用相同的方式构建 支付 webhook 处理程序`
* **为缺少文档的代码生成文档**：`找出没有 JSDoc 注释的src/auth/ 中的公共函数并添加注释，与文件中已有的风格保持一致`
* **添加一个小而明确的功能**：`添加一个 /health 端点，返回应用版本和运行时长`
* **从零构建一个小型内部工具**：`使用 HTML、CSS 和原生 JavaScript 创建一个包含三列的拖放式看板，然后在我的浏览器中打开它`
* **端到端处理一个 issue**
  * 需要：[gh CLI](https://cli.github.com) 已认证，或 GitHub 添加为 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)。
  * `阅读 issue #312，实现修复，并运行测试`
* **在代码库中查找并更新文案**：`找到所有提到“免费注册”或类似说法的地方，逐一展示其上下文，然后将它们全部更新为“开始免费试用”。不要改动测试和 changelog`
* **根据以往示例起草文档**：`阅读 legal/pia/ 中的隐私影响评估以学习其结构和语气，然后为新的分析集成起草一份新的`
* **编写测试、运行测试、修复失败**：`为 app/parsers/feed.py 编写测试，运行它们，并修复所有失败`
* **用测试驱动实现**：`先为密码重置流程编写测试，然后实现它，直到测试通过`
* **根据覆盖率报告填补空白**：`阅读 coverage/coverage-summary.json，为覆盖率最低的文件添加测试，直到每个文件都超过 80%`
* **在整个代码库中迁移模式**：`将所有内容从旧的日志 API迁移到结构化日志记录器：先找出每一处需要修改的地方，然后进行修改`
* **将代码移植到另一种语言**：`将这个 Python 模块移植到 Rust，保持相同的公共 API 和测试行为`
* **针对可量化目标进行优化**：`优化搜索查询，将p95 延迟从 2s 降低到 500ms 以下`
* **修复精确的视觉问题**：`在移动端上，登录按钮超出卡片边框 20px。请修复。`
* **提交前审查您的更改**：`审查我尚未提交的更改，在我提交前标出任何看起来有风险的地方`
* **审查 Pull Request**
  * 需要：[gh CLI](https://cli.github.com) 已认证，或 GitHub 添加为 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)。
  * `审查 PR #247，总结更改内容，然后列出任何疑虑`
* **应用前审查基础设施更改**
  * 首先将您的计划输出粘贴到提示词中，然后发送此内容：
  * `这是我的 Terraform plan 输出。它会做什么？其中有没有会导致问题的内容？`
* **使用子代理运行安全审查**：`使用子代理审查 src/api/ 中的安全问题，并报告其发现`
* **在正式审查前发现问题**：`审查 launch-post.md 中的无依据的说法、缺失的出处标注以及品牌规范问题，并列出在提交给法务之前需要修复的内容`
* **纠正错误的方向**：`这不对：函数签名需要保持向后兼容。换一种方法试试`
* **缩小更改的范围**：`改动太多了。只保留对src/forms/ 中的验证逻辑的更改，撤销其他编辑`
* **将纠正转化为规则**：`反复出现在本项目使用具名导出的情况下使用默认导出的问题。请在 CLAUDE.md 中添加一条规则，避免再次发生`
* **解决合并冲突**：`解决此分支中的合并冲突，并说明从每一方各保留了哪些内容`
* **使用生成的提交信息进行提交**：`提交这些更改，并附上一条总结我所做工作的提交信息`
* **根据工单创建 Pull Request**
  * 需要：您的问题跟踪器添加为 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai) 或 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)。
  * `在我们的问题跟踪器中找到关于登录超时的工单，并创建一个实现它的 PR`
* **根据 git 历史起草发布说明**：`比较 v2.3.0 和 v2.4.0，按功能、修复和破坏性变更分组起草发布说明`
* **编写 CI 工作流**：`编写一个 GitHub Actions 工作流，在每次推送到 main 时运行测试并部署到预发布环境`
* **找到并修复失败的测试**：`UserAuth 测试失败了，找出原因并修复`
* **调查报告的错误**：`用户在 /api/settings 上遇到了500 错误。请调查并告诉我发生了什么`
* **从根源修复构建错误**
  * 首先将错误输出粘贴到提示词中，然后发送此内容：
  * `这是一个构建错误。修复根本原因并验证构建成功`
* **调查生产事件**：`结账端点从一小时前开始返回 500。检查日志、最近的部署和配置更改，然后告诉我最可能的原因`
* **根据控制台截图进行诊断**
  * 粘贴、拖动或 @-提及您的屏幕截图，然后发送此内容：
  * `这是我们的 Kubernetes 仪表板的截图。请带我分析这个 pod为什么失败，并给出修复它的确切命令`
* **用自然语言查询日志**
  * 需要：您的数据仓库或日志存储添加为 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai) 或 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)。
  * `显示认证服务在过去 24 小时内的所有登录失败。编写查询、运行它，并告诉我哪些地方值得注意`
* **分析数据文件**
  * 将您的文件拖到提示词中，或将下面的路径替换为您自己的 @-提及：
  * `读取 @reports/q1-signups.csv，总结关键规律，并将结果写入一个带图表的 HTML 页面，然后在我的浏览器中打开它`
* **根据效果数据生成变体**
  * 将您的文件拖到提示词中，或将下面的路径替换为您自己的 @-提及：
  * `读取 @ads-performance.csv，找出表现不佳的标题，并生成 20 个不超过 90 个字符的新变体`
* **将重复任务转化为 skill**：`为此项目创建一个 /precommit skill，用于运行 linter 和测试，然后起草提交信息`
* **为重复行为添加 hook**：`编写一个 hook，在每次编辑 .ts 或 .tsx 文件后运行 prettier`
* **使用 MCP 连接工具**：`通过 MCP 连接我们的错误跟踪器，以便能直接读取其堆栈跟踪`
* **记录下次需要记住的内容**：`总结我们在本次会话中做了什么，并建议向 CLAUDE.md 添加哪些内容`

## 这些提示词为什么有效

上面的提示词共享一些模式。识别它们有助于你将此处的任何提示词调整到你自己的任务。

**描述结果，而不是步骤。** 说出你想要的内容，让 Claude 找到文件。下面的提示词无需指明任何文件路径即可工作。

```text wrap theme={null}
add rate limiting to the public API and make sure existing tests still pass
```

**给它一种检查自己工作的方式。** 在同一提示词中要求运行、测试、比较或验证，以便 Claude 迭代而不是在一次尝试后停止。要检查完成的更改与运行中的应用程序，请运行 [`/verify`](https://code.claude.com/docs/zh-CN/skills#run-and-verify-your-app)。

```text wrap theme={null}
write the migration, run it against the dev database, and confirm the schema matches
```

**指向参考。** 指明要匹配的现有文件、测试或模式，以便新代码与你已有的内容一致。

```text wrap theme={null}
add a settings page that follows the same layout as the profile page
```

**说明可测量的目标。** 当目标是性能或覆盖率时，给出指标和阈值，以便完成是明确的。

```text wrap theme={null}
get the bundle size under 200KB and show me what you removed
```

**给它工件。** 直接在提示词中粘贴错误、日志、屏幕截图和计划输出，或键入 `@` 来引用文件。Claude 读取源而不是你对它的描述。

```text wrap theme={null}
why is the build failing? @build.log
```

**说出你想要答案的方式。** 指明格式、长度或受众，以便解释适合你将如何使用它。要使格式成为每个响应的默认值，请设置 [输出样式](https://code.claude.com/docs/zh-CN/output-styles.md)。

```text wrap theme={null}
explain how the payment retry logic works as an HTML page with a diagram, then open it in my browser
```

有关每个模式的更多信息，请参阅[最佳实践](https://code.claude.com/docs/zh-CN/best-practices.md)。

## 这些来自哪里

这些提示词基于已发布的 Anthropic 资源中的模式：

* [常见工作流](https://code.claude.com/docs/zh-CN/common-workflows.md)：核心任务的分步指南
* [最佳实践](https://code.claude.com/docs/zh-CN/best-practices.md)：提示词模式和项目设置
* [Anthropic 团队如何使用 Claude Code](https://claude.com/blog/how-anthropic-teams-use-claude-code)：来自工程、产品、设计和数据团队的真实工作流，深入探讨[法律](https://claude.com/blog/how-anthropic-uses-claude-legal)、[营销](https://claude.com/blog/how-anthropic-uses-claude-marketing)和[网络安全](https://claude.com/blog/how-anthropic-uses-claude-cybersecurity)
* [扩展代理编码指南](https://resources.anthropic.com/hubfs/Scaling%20agentic%20coding%20across%20your%20organization.pdf)：企业采用指南

有关这些模式的视频演练，请参阅 [Claude Academy](https://academy.claude.com/) 上的免费 [Claude Code in Action](https://academy.claude.com/courses/claude-code-in-action) 课程。

## 相关资源

此页面上的提示词是起点。一旦一个对你的项目有效，下一步是使其可重复：将其保存为 [skill](https://code.claude.com/docs/zh-CN/skills.md)，以便团队中的任何人都可以将其作为 `/command` 运行，并在 [CLAUDE.md](https://code.claude.com/docs/zh-CN/memory.md) 中记录 Claude 学到的约定，以便每个会话都以该上下文开始，而不是 Claude 重新学习它。对于更大或更危险的更改，[计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode)在任何编辑发生前显示文件列表。

如果你在团队中引入 Claude Code，请参阅[管理](https://code.claude.com/docs/zh-CN/admin-setup.md)以获取托管设置和策略，以及[成本和使用](https://code.claude.com/docs/zh-CN/costs.md)以了解此工作如何在你的计划上计费。
