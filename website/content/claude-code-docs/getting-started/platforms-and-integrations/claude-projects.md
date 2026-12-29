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

# 让 Claude 通过 Projects 协调持续进行的工作

> 在一个对话中为 Claude 提供一组相关工作，让它协调共享存储库、说明和内存的并行云会话。

> [!NOTE]
>
> Projects 目前在 Pro、Max、Ultra、Team 和 Enterprise 计划中处于公开测试版阶段。请在 [claude.ai/code](https://claude.ai/code) 的侧边栏或[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)的 Code 标签页中查找 **Projects** 项。如果在那里没有看到，请查看 **More** 菜单或 **Your library** 中的标签页。
>
> * **Pro、Max 和 Ultra**：如果您没有看到 **Projects** 项，Anthropic 可能尚未为您的账户启用 Projects。
> * **Team 和 Enterprise**：如果您没有看到 **Projects** 项，请让 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) [启用 Projects](#turn-projects-on-for-your-organization)。如果您看到 "Project coordinator is off for your organization" 或 "Projects aren't available to you right now"，也请同样操作。如果您使用的是自定义角色，请让 Owner 检查[您的角色所需的权限](#give-custom-roles-access-to-projects)。
> * **Enterprise Standard 和 Chat 席位**：在 [claude.ai](https://claude.ai) 的侧边栏中选择 **Projects**。您的席位不包含 Claude Code，因此您无法使用 Code 标签页。
>
> 如需在不使用 Projects 的情况下并行运行工作，请参阅[并行运行 Agent](https://code.claude.com/docs/zh-CN/agents.md)。

项目是一个持续进行的对话，Claude 在其中为您协调一系列相关工作。您告诉它需要做什么，它为每个任务启动一个线程。

线程并行运行，您可以通过手机查看并引导它们。每个线程都是一个[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，除非您让 Claude [在您的计算机上运行它](#run-a-thread-on-your-own-computer)。云端线程在您合上笔记本电脑后仍会继续运行。

## 项目可以做什么

如果您已经清楚希望项目执行哪些工作，可以直接前往[创建项目](#create-a-project)。

借助项目，您可以在工作出现时随时将其交给 Claude，并稍后回来查看结果：

* **将工作发送到同一个地方**：每当出现错误报告、堆栈跟踪或任务列表时，将其粘贴到项目对话中。Claude 会为每项工作启动一个线程，或将其交给已在该领域工作的线程，并直接在原处回答简单问题。
* **设置一次上下文**：每个新线程都以项目的说明开始，因此您陈述一次的规则（例如要针对哪个分支）会到达所有线程。
* **离开后回来查看已完成的工作**：[Overview 窗格](#see-what-needs-you-in-overview)会显示哪些线程已完成、哪些 Pull Request 已准备好审查，以及哪个线程正在等待您的回答。

[经典项目](#classic-projects)是 claude.ai 聊天和 Cowork 中较早的一种项目类型。它们用于归集对话和参考文件，但不包含线程。

## 何时使用项目

当工作有一个超越单个会话的目标并不断产生任务时，创建项目是值得的。这些类型的工作非常适合项目：

* **跨多个仓库的一个目标**："将每个服务升级到新的 lint 配置。"Claude 可以为每个仓库运行一个线程，每个都有自己的拉取请求，[Overview 窗格](#see-what-needs-you-in-overview)显示哪些已准备好审查。
* **您不断提供的一个领域**：一个服务的错误、堆栈跟踪和审查请求，当它们到达您时粘贴到对话中。您在一次修复后告诉 Claude 记住的陷阱在[项目记忆](#give-a-project-standing-context)中供下一次使用。
* **比一个会话更大的构建或迁移**："构建 `docs/spec.md` 描述的内容"或"将应用从已弃用的 ORM 迁移出去。"工作分成线程，每个处理一部分，您要求 Claude 记住的早期决定会到达后续云线程，您在构建期间发现的规范更改和错误进入同一对话。
* **非代码工作**：一个合同文件夹或支持工单导出，您不断回来提出新问题，例如"在这些工单中找到十个最常见的集成错误。"上传文档而不是添加仓库，线程将每个写作成果作为文件提交到项目的[**Context** 选项卡](#see-what-needs-you-in-overview)。

在任何情况下，您都可以发送一批任务，告诉 Claude 直接开始而无需您确认，然后离开。回来后，您可以在[**Waiting on you**](#see-what-needs-you-in-overview)下找到需要您处理的线程。您还可以要求 Claude 将部分工作作为[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)按计划运行。如果您属于其中一种情况，请[创建项目](#create-a-project)。

### 何时其他方式更合适

项目仍然适用于仅某些任务需要您的机器的情况。Cloud 线程在 GitHub 代码库以及您上传到项目的文件、文件夹和 Google Drive 文件夹上工作，对于偶尔需要本地数据库或您计算机上的工具的任务，您可以要求 Claude [在您自己的计算机上运行该任务的线程](#run-a-thread-on-your-own-computer)。在这些情况下，项目以外的方式更合适：

* **一个适合在一个会话中完成的任务**："修复不稳定的登录测试。"自己启动一个[云会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。
* **每个任务都需要您的机器的工作**：本地数据库、设备模拟器或 VPN 后面的 API。使用本地会话，或[代理视图](https://code.claude.com/docs/zh-CN/agent-view.md)同时运行多个。如果工作只需要本地文件，请将它们上传到项目。
* **一个按时间表重复的任务，周围没有对话**："每周一发布依赖报告。"单独创建一个[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)。
* **多个人在 Slack 频道中给 Claude 工作并一起引导它**：请参阅 [Claude Tag](https://claude.com/docs/claude-tag/overview)。

项目消耗您计划用量的速度比单个会话更快。[使用和成本](#usage-and-cost)介绍了哪些内容会消耗您的计划用量以及如何降低消耗。

## 项目如何组织

项目是一个与 Claude 的协调对话加上它启动的线程来完成工作。这些是它的部分：

* **项目对话**：一个长期运行的会话，Claude 在其中担任项目协调者。在此角色中，Claude 接收您发送的内容，决定哪些内容成为线程，并跟踪它启动的每个线程。它看到的是线程回报的内容，而不是线程执行的每一个步骤。
* **线程**：工作者。每个都是一个单独的会话，有自己的上下文窗口，完成一项工作并在完成时报告回对话。云线程在自己的分支上工作，当工作需要时打开拉取请求。
* **每个云线程开始时的内容**：
  * 项目的仓库和文件，加上其[说明和记忆](#give-a-project-standing-context)
  * [项目每个仓库](#what-threads-pick-up-from-your-repositories)中的 `CLAUDE.md`，但不包括这些仓库的 `.mcp.json` 服务器，也不包括 `.claude/settings.json` 中的 hook、权限规则和 `env`
  * 您 claude.ai 账户上、其环境的[网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)所允许的[连接器](#get-skills-plugins-connectors-and-tools-into-threads)
  * 一个[云环境](#choose-an-environment-for-threads)，设置其网络访问、环境变量、网络密钥和已安装的工具
* **Overview 窗格**：您在其中[一次看到所有线程](#see-what-needs-you-in-overview)以及哪些需要您。

云线程不会从您自己机器上的 Claude Code 设置中获取任何内容。[将 skills、plugins、连接器和工具放入线程](#get-skills-plugins-connectors-and-tools-into-threads)涵盖了如何为它们提供它们可能缺少的内容。

以下是这些部分如何连接的方式，从您通过对话到执行工作的线程，Overview 跟踪它们的状态：

![项目的图表。您在项目对话中写入，Claude 回答或启动线程。每个云线程在自己的分支和拉取请求上工作。Overview 窗格按状态列出线程，例如准备好审查、等待您和工作中。](https://mintcdn.com/claude-code/e8CLbxM17eD7cAiv/images/claude-projects-overview.svg?fit=max\&auto=format\&n=e8CLbxM17eD7cAiv\&q=85\&s=dbf446f69f0bbdb9961d21af207cb93b)

## 创建项目

您在 [claude.ai/code](https://claude.ai/code)、桌面应用的 Code 标签页或 Claude 移动应用中创建和使用项目，支持 [iOS](https://apps.apple.com/us/app/claude-by-anthropic/id6473753684) 和 [Android](https://play.google.com/store/apps/details?id=com.anthropic.claude)。在浏览器和桌面应用中，您可以通过以下方式启动项目：

* **从头开始**，当您知道希望 Claude 运行的工作流时：打开 **New project** 对话框并命名它。[从头开始启动新项目](#start-a-new-project-from-scratch)会逐步讲解对话框。
* **从已在进行该工作的云端会话开始**：[将该会话的工作引入项目](#start-from-an-existing-cloud-session)。

请先[检查前提条件](#check-the-prerequisites)。

### 前提条件

在创建项目之前，检查您的计划、GitHub 设置以及工作需要到达的内容：

* **计划**：您使用的是 Pro、Max、Ultra 或 Team 计划，或者拥有除 **Lite** 以外的 Enterprise 席位。然后确认您能看到 **New project** 或 **New** 按钮：
  * **Pro、Max 和 Ultra**：在浏览器中打开 [claude.ai/code/projects/browse](https://claude.ai/code/projects/browse) 并查找该按钮。如果您看到"Page not found"，则 Anthropic 可能尚未为您的账户启用 Projects。
  * **Team 和 Enterprise**：必须已[为您的组织启用 Projects](#turn-projects-on-for-your-organization)。在 claude.ai 聊天或 Cowork 的 **Projects** 页面上，出现 **New project** 按钮并不代表 Projects 已启用，因为该按钮也会创建[经典项目](#classic-projects)。要进行确认，请在浏览器中打开 [claude.ai/code/projects/browse](https://claude.ai/code/projects/browse)。该页面在 Enterprise 的 **Standard** 和 **Chat** 席位上也可以打开。如果您在该页面上看不到 **New project** 按钮，请联系 Owner。
* **GitHub（如果项目将处理代码）**：您的代码托管在 github.com 上，而不是 GitHub Enterprise Server、GitLab 或 Bitbucket。您关联的 GitHub 账户对该仓库具有推送权限，并且该仓库已安装 Claude GitHub App。具体步骤请参阅[设置 GitHub 访问权限](#set-up-github-access)。
* **网络访问、密钥和工具**：对于云端线程，这些来自项目的[云环境](#choose-an-environment-for-threads)。默认环境已经可以访问[常见的包注册表](https://code.claude.com/docs/zh-CN/cloud-environments.md#default-allowed-domains)，因此仅在工作需要其他域、密钥或未预装的工具时检查此项。如果工作需要 MCP 服务器，检查它是否在您的 [claude.ai 连接器](https://claude.ai/customize/connectors)中显示为已连接。

### 从头开始启动新项目

从头开始启动项目意味着打开 **New project** 对话框，命名工作流，并可选地为其提供目标以及它处理的仓库和文件。

**1. 打开 Projects**

在浏览器中，前往 [claude.ai/code/projects/browse](https://claude.ai/code/projects/browse)。在桌面应用的 Code 标签页中，在左侧边栏、其 **More** 菜单或 **Your library** 的标签页中选择 **Projects**。

在该页面上，选择 **New project** 或 **New**。

**2. 填写 New project 对话框**

将项目限定为一个您会持续补充的工作流，例如让某个 API 保持在延迟目标之内所需的全部工作。[何时使用项目](#when-to-use-a-project)提供了更多示例。然后填写对话框中的字段：

* **Name**：项目在 **Projects** 列表中显示的名称。
* **What do you want to work on?**（可选）：一行文字，将成为项目的目标，例如"Hold p95 API latency under 200 ms"。对话中的 Claude 会朝着该目标努力。您之后可以在 **Project settings > Memory** 中添加目标。
* **Context**（可选）：此项目要处理的 GitHub 仓库，以及线程应读取的任何文件、文件夹或 Google Drive 文件夹。每项都通过点击 **+** 添加。请添加大多数任务所需的仓库，而不是工作可能涉及的所有仓库；[决定要添加哪些仓库](#decide-which-repositories-to-add)介绍了如何选择，您之后也可以在 **Project settings > Environment** 中添加更多仓库。
* **Project coordinator**：如果您看到此开关，请保持开启。如果将其关闭，您创建的将是[经典项目](#classic-projects)。

关于线程应该如何工作的常规规则在[项目说明](#give-a-project-standing-context)中，您在项目存在后设置。

**3. 创建项目**

点击 **Create project**。项目的对话打开，底部有一个消息框，您可以在其中为 Claude 描述工作。

在您的第一个项目上，除非您先发送消息，否则 Claude 在项目创建后会自己进行一轮。该轮使用您的计划。在其中，Claude 可能会：

* 如果项目中有它可以读取的仓库，则启动一个线程来探索该仓库并提出后续步骤。
* 发布 **Setup recommendations**：要添加的仓库和要创建的定时任务。每个推荐的仓库和定时任务默认处于开启状态。关闭您不需要的项，然后点击 **Update setup** 添加其余项；或者忽略这些推荐，自行描述工作。

项目现在位于侧边栏中，其对话已打开。[您的第一批](#your-first-batch)涵盖了在您向其发送工作之前要设置的内容。

### 从现有会话启动

在 Team 和 Enterprise 计划中，会话的侧边栏菜单中不会显示 **Continue in project** 选项。在 Team 计划中，请改为对云端会话使用 [**Move to project**](#move-into-a-project)。在 Enterprise 计划中，请[自行将会话的工作引入项目](#bring-work-into-a-project-yourself)。

要将会话的工作引入项目，请在该会话的侧边栏菜单或其 **Move** 子菜单中查找 **Continue in project** 或 **Move to project** 选项。如果您在云端会话中看到 **Move to project** 选项，请[将该会话移入项目](#move-into-a-project)。

如果您在自己启动的会话中看到 **Continue in project** 选项，请选择它，然后从其子菜单中选择：

* 选择 **Continue as new project** 以从该会话创建新项目。项目会打开，Claude 读取会话并在项目对话中发布 **Setup recommendations** 供您确认。原始会话保留在您的会话列表中。如果它正处于某个轮次中间，它会继续运行，因此如果您不想两者同时工作，请自己停止它。
* 选择您现有的某个项目，将会话的工作带入该项目。该项目会打开，并以您的名义发送一条消息，要求 Claude 读取会话并从中断的地方继续。原始会话保留在您的会话列表中，保持不变。

您自己机器上的会话在通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md#start-a-remote-control-session) 连接后，也会在 claude.ai/code 上获得相同的侧边栏菜单。对于在您账户的 [**Require trusted devices**](https://code.claude.com/docs/zh-CN/remote-control.md#trusted-devices) 设置开启期间连接的会话，Claude 无法从项目中读取其会话记录。如果该设置处于关闭状态：

1. 如果会话尚未连接，请在其中运行 `/remote-control`。如果它是在该设置开启时连接的，请先断开连接，然后重新连接。
2. 在浏览器中，在 [claude.ai/code](https://claude.ai/code) 的侧边栏中找到该会话所在的行，打开其菜单，然后从 **Move > Continue in project** 子菜单中选择。

#### 自行将会话的工作引入项目

如果您在会话中看不到 **Continue in project** 或 **Move to project** 选项，请[从头开始一个项目](#start-a-new-project-from-scratch)或打开一个现有项目。然后，您可以在项目对话中描述该会话的工作；或者推送该会话的分支，将其仓库添加到项目中，并告诉 Claude 分支名称。

如果您看不到 **Move to project** 选项，并且符合以下任一情况，请对您自己机器上的会话执行同样的操作：

* 您账户的 [**Require trusted devices**](https://code.claude.com/docs/zh-CN/remote-control.md#trusted-devices) 设置处于开启状态。
* 您不使用 Remote Control。

### 将聊天或云端会话移入项目

您可以将 claude.ai 聊天或云端会话移入项目，它会在项目中作为线程继续进行。打开该聊天或会话的菜单，选择 **Move to project**，选择一个项目，并在系统要求时进行确认。如果您拥有 Projects，**Move to project** 可在 Pro、Max、Ultra 和 Team 计划中使用。它在 Enterprise 计划中不可用。

如果您在云端会话的侧边栏菜单中看不到 **Move to project** 选项，请查看 **Move** 子菜单。要将该会话移入新项目，请选择 **Move to project**，输入项目名称，选择 **Create**，然后确认。

#### 查找或删除已移动的聊天或会话

新线程从一份副本开始，原始内容会被归档：

* **聊天**：线程包含该聊天的消息和文件。您可以在聊天列表的 **Archived** 下找到原始聊天，在那里可以删除它，但无法取消归档。
* **云端会话**：线程包含该会话的消息和您附加的文件，但不包含 Claude 创建的文件。您可以在[已归档的会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#find-an-archived-session)中找到原始会话，在那里可以删除它或取消归档。

> [!WARNING]
>
> 已归档的原始内容会被自动删除，最早在移动后 14 天删除，而线程会保留在项目中。某些原始内容不会被自动删除，包括您在移动对话框中首次看到 14 天通知之前移动的任何内容。
>
> 您无法阻止聊天的 14 天删除。要保留云端会话，请在移动后 14 天内取消归档原始会话。

如果您删除项目，或在线程菜单中选择 **Delete**，已归档的聊天或云端会话通常也会被删除。如果它仍在您的归档中，请在那里将其删除。如果您只删除原始内容，线程及其文件仍会保留在项目中。

如果您删除线程，项目对话和其他线程会保留 Claude 已经从中读取的内容。

#### 从桌面应用移动本地会话

要将本地会话作为线程移入项目，请使用桌面应用中该会话的菜单。如果该会话有 worktree，请先参阅[在会话归档时保留未提交的更改](https://code.claude.com/docs/zh-CN/desktop.md#keep-uncommitted-changes-when-a-session-is-archived)。然后打开菜单，如果您在菜单中或 **Move** 子菜单中看到 **Move to project** 选项，请选择它。

移动本地会话时，应用会复制其中的一部分并归档原始会话：

* **会移动的内容**：您的消息（包括您粘贴的任何内容）、Claude 的回复，以及会话标题、文件夹路径、远程主机和工具名称等详细信息。您附加的文件也可以移动，但会话文件夹中的代码文件和文本文件除外。当您打开菜单以及移动会话时，应用还会将仓库的地址和任何远程主机名发送给 Anthropic。
* **不会移动的内容**：工具输出以及该文件夹中的代码文件和文本文件。要带上您的代码，请在移动会话之前[推送分支并添加仓库](#bring-work-into-a-project-yourself)。移动后，告诉 Claude 分支名称。
* **原始会话**：应用会将其归档，但如果其中部分内容无法移动，则可能使其保持打开状态。删除线程或项目不会删除它。

### 设置 GitHub 访问

大多数 GitHub 设置每次发生一次，而不是每个项目。您一次将 GitHub 账户连接到 Claude，Claude GitHub App 每个代码库安装一次，或如果您给它所有代码库，则为整个 GitHub 组织安装一次。当您添加 Claude GitHub App 还不覆盖的代码库或在强制 SSO 的 GitHub 组织中的代码库时，您会回到这些步骤。

**1. 连接您的 GitHub 账户**

如果您之前没有使用过 claude.ai/code，您的第一次访问会引导您连接 GitHub；请参阅[连接 GitHub](https://code.claude.com/docs/zh-CN/web-quickstart.md#connect-github)。否则使用[GitHub 身份验证选项](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#github-authentication-options)之一。

**2. 在项目的代码库上安装 Claude GitHub App**

安装 [Claude GitHub App](https://github.com/apps/claude) 并授予它项目将使用的代码库。在由 GitHub 组织拥有的代码库上，只有组织所有者可以完成安装；如果您不是，GitHub 会向所有者发送安装请求，项目在他们批准之前无法使用该代码库。

**3. 为强制 SSO 的组织授权 SSO**

如果 GitHub 组织强制 SAML SSO，重新连接 GitHub 并为该组织授权 Claude 应用。在您这样做之前，该组织的私有代码库不会出现在 **New project** 对话框或 **Project settings > Environment** 中。

当这些步骤之一不完整时，**New project** 对话框和项目页面会命名缺失的步骤并链接到您完成它的地方。在那里完成步骤，然后如果对话框提供，点击 **Check again**。如果代码库之后仍然缺失，请在 GitHub 上打开 Claude GitHub App 的安装，在 [github.com/settings/installations](https://github.com/settings/installations) 用于个人账户，并确认代码库在 **Repository access** 下列出。对于线程或项目在访问仍然错误时报告的错误消息，请参阅[代码库访问错误](#repository-access-errors)。

## 在项目中工作

通过项目对话向 Claude 分配工作：一次一个任务或同时多个任务，加上随时出现的更新和零散想法。Claude 会路由每条消息，线程执行工作并报告结果。

### 你的第一批工作

在向新项目发送一批工作之前，请设置它，使第一批线程以你想要的方式返回：

1. [编写项目说明](#write-project-instructions)：每个线程开始的简要说明，例如要针对哪个分支、线程如何检查其工作，以及什么需要你的批准。
2. 发送一小段真实工作，或启动 Claude 建议的某个线程（如果它提供了任何建议），并在线程完成时打开它，查看它如何报告以及它在其分支上做了什么。如果它假设了错误的内容或无法到达所需的内容，[线程猜测或停滞而不是询问](#threads-guessed-or-stalled-instead-of-asking)涵盖了在哪里修复这个问题。
3. 在 **Project settings > General** 的 **Threads** 设置中检查新线程的模型和 effort。要为某个任务或线程使用不同的模型，请参阅[选择模型并让 Claude 管理上下文](#choose-models-and-let-claude-manage-context)。
4. 要求 Claude [在启动线程之前提议线程并一次运行几个](#tune-how-claude-runs-a-project)，一旦几个线程以你想要的方式返回，就取消这些限制。

### 发送工作并读取结果

Claude 决定你在对话中发送的每条消息的去向：

* 快速问题通常会在对话中得到答案。
* 新工作会进入新线程或已在该区域工作的线程，Claude 会告诉您是哪一个。每个新线程都会显示在对话中，点击它即可打开该线程。
* 一条消息中的多个不相关的任务会变成单独的线程。

如果 Claude 路由的方式与你想要的不同，请说出来。[调整 Claude 如何运行项目](#tune-how-claude-runs-a-project)列出了你可以告诉它的事情，例如为后续工作重用现有线程或就地回答而不是启动线程。

线程的完整结果保留在线程中，因此请打开线程来阅读它们。线程生成的文件也位于项目的 [**Context** 选项卡](#see-what-needs-you-in-overview)中。

有时 Claude 会在 **Suggested threads** 列表中提议线程而不是启动它们。点击建议上的箭头来启动该线程。当列出多个时，列表下的按钮会启动所有这些线程。

### 审查线程的拉取请求

当云线程更改代码时，除非你另外告诉它，否则它会执行以下操作：

* **分支**：在新分支上工作，从存储库的默认分支开始。
* **拉取请求**：当你要求时打开一个，并且可以为错误修复或其他具体更改自动打开一个。
* **打开后**：使用[自动修复](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#auto-fix-pull-requests)打开的情况下监视拉取请求，无论你的其他云会话是否打开了自动修复。当 CI 失败时它会推送修复，处理审查评论，并在检查通过且拉取请求准备好供你使用时在线程中回复。

要更改线程何时打开拉取请求（例如仅在你要求时）或它们从哪个分支开始，请在任务中或在[项目说明](#write-project-instructions)中说明。

### 在 Overview 中查看需要你处理的内容

对话旁边的 Overview 窗格跟踪项目的线程。首次打开新项目时，它已处于打开状态。关闭后若要重新打开，请点击项目右上角的侧边面板按钮。窗格关闭期间，当有线程在等待您时，该按钮会显示一个圆点。

在桌面应用中，默认情况下，当 Claude 在对话中发布消息、线程遇到错误或线程需要您的输入时，会显示通知。当您正在查看该项目时不会显示通知。要在每次线程完成一轮时也收到通知，或为某个项目关闭通知，请在项目的侧边栏菜单中选择 **Notifications**。在浏览器中，请查看该侧边面板按钮上的圆点。

窗格的 **Threads** 选项卡按状态对线程进行分组：

| 组 | 其中的内容 |
| :- | :- |
| **Ready for review** | 拉取请求打开并等待审查的线程 |
| **Waiting on you** | 需要你的回复或批准的线程，或已失败的线程 |
| **Working** | 仍在运行的线程 |
| **Landing** | Pull Request 已排队等待合并，或已获批准且启用了自动合并的线程 |
| **Idle** | 已完成且不等待任何内容的线程 |
| **Resolved** | 标记为完成的线程：由你从线程的菜单标记，由 Claude 在你采取最后一步（例如合并其拉取请求）后标记，或在一周无活动后自动标记。你可以从同一菜单重新打开一个 |

在窗格中打开项目的文件和定时任务：

* **Context**：您添加的文件和文件夹，以及线程生成的文件。点击 **Threads** 旁边的 **Context** 选项卡。
* **Scheduled tasks**：Claude 从此项目设置的[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)。从选项卡后面的 **+** 中选择它。

### 当你需要控制时打开线程

点击对话中的线程或其在 **Threads** 选项卡中的对应行，即可在 Overview 窗格中打开该线程。在那里您可以：

* 阅读 Claude 的消息，并查看线程当前正在处理的内容。
* 通过在线程自己的消息框中写入来引导任务。那里的消息直接进入该线程，而项目对话中的后续消息仅在 Claude 将后续消息与该线程匹配时才到达它。
* 回答线程正在等待的权限提示。
* 使用 **Stop** 中断线程，该按钮在线程工作时会替换发送按钮。

### 选择模型并让 Claude 管理上下文

在 **Project settings > General** 中设置新线程的模型和 [effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)，以及项目对话的模型：

* **Threads**：新线程的模型和 effort。要为某个任务使用不同的模型，请在任务中提出；对于已在运行的线程，请使用该线程的模型选择器。
* **Coordinator**：项目对话中 Claude 使用的模型。

线程会自动[压缩](https://code.claude.com/docs/zh-CN/glossary.md#compaction)，对话依据最近的消息、最近的线程和项目记忆工作，而不是完整的历史记录。请将 Claude 需要记住的内容放入[项目记忆](#give-a-project-standing-context)。如果某个线程超出其上下文，它会显示 [Claude ran out of context on this turn](#context-limit)。

### 调整 Claude 如何运行项目

在对话中告诉 Claude 一次运行多少个线程、何时发布更新以及何时打开拉取请求。如果 Claude 以你不想要的方式进行协调，请说出来。例如，你可以说：

* "提议线程并在启动之前等待我的批准"或"现在启动这些而不要求我确认"
* "一次最多运行两个线程"或"为同一区域中的后续工作重用现有线程"
* "发布更短的更新"或"仅在某些内容完成或被阻止时发布"
* "给我每个线程的状态更新"
* "用较小的模型执行此任务"
* "在我看到计划之前不要打开拉取请求"
* "告诉我这些存储库中有什么问题，暂时不要修复任何内容"，当你想在任何内容变成线程之前查看发现时
* "在这里回答，而不是启动线程"，当 Claude 为你打算作为快速问题的内容启动线程时

Claude 会自动将这些偏好保存到[项目记忆](#give-a-project-standing-context)，并在后续云线程中遵循它们。它们是 Claude 遵守的指令，而不是强制执行的设置，因此你以这种方式给出的线程限制不是硬上限。当你想要它精确措辞并从一开始应用于每个线程时，将其添加到项目说明中。

### 解除等待批准的线程

当线程需要您批准时，提示位于该线程内部，线程会一直等待，直到您作出回答。如果您在项目对话中告诉 Claude 继续，线程仍会继续等待。

在自动模式可用时，线程会以[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)运行，因此大多数工具调用无需询问您即可执行。云端线程不会读取仓库 `.claude/settings.json` 中的[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)，因此您需要依靠自动模式以及您给出的批准。

### 在你自己的计算机上运行线程

有些任务需要只有您的计算机才有的东西，例如本地数据库、设备模拟器或位于您 VPN 后面的 API。对于这类任务，请让 Claude 在您的计算机上运行其线程。当 Claude 将其作为 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话启动时，该线程就是您计算机上某个文件夹中的 Claude Code 会话。

与云端线程相比，通过 Remote Control 运行的线程：

* 使用该机器上的文件、工具、MCP 服务器和 Claude Code 设置，包括其 hooks 和权限规则，而不是项目的云环境
* 从项目的说明开始，但不加载其记忆文件
* 仅在该计算机处于唤醒状态且 Remote Control 打开时运行

在 Team 和 Enterprise 计划中，[必须为组织启用 Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md#requirements)，并由 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 启用它。

**1. 连接文件夹**

在拥有任务所需文件夹的计算机上，通过以下两种方式之一使其可通过 Remote Control 访问。两种方式都需要该计算机上安装 Claude Code v2.1.302 或更高版本。

* **在 Claude 桌面应用中**：将 [Remote Control 下拉菜单](https://code.claude.com/docs/zh-CN/desktop.md#choose-what-remote-control-does)设置为 **Continue and start new sessions** 或 **Only start new sessions**。将该文件夹添加到应用设置中的 **Folders** 列表。应用打开期间，线程可以在此计算机上运行。如果您看不到该下拉菜单，请改为从终端连接。
* **在终端中**：在该文件夹中运行 `claude remote-control` 并保持运行。在 git 仓库中，添加 `--spawn worktree`，为在此运行的每个线程提供各自的 [worktree](https://code.claude.com/docs/zh-CN/worktrees.md)，而不是直接使用该文件夹本身。

**2. 提出任务**

在项目对话中，从 **+** 菜单中选择 **Work locally**（在桌面应用中为 **Work in a local folder**），然后写下您要完成的工作。也可以直接在消息中说明该任务应在您的计算机上运行。

**3. 如果 Claude 询问，允许访问该文件夹**

对于不在 **Project settings > Environment** 中 **Folders Claude can use without asking** 范围内的文件夹，Claude 会回复一张 **Allow Claude to work in a folder on your computer** 卡片。如果卡片列出了多个文件夹，请选择其中一个。

两个线程同时在同一文件夹中工作可能会覆盖彼此的更改。如果该文件夹是 git 仓库，您可以在文件夹的选项中启用 **Worktree**，改为给此线程提供其自己的 worktree。然后点击卡片上的 **Allow once**。

线程在[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)中运行，因此 Claude 在该文件夹中运行命令和编辑文件而不每次都询问你。如果自动模式在该计算机的 Claude Code 中不可用或已关闭，线程在没有它的情况下运行，它引发的任何权限提示都会在线程中等待你的答案，如[解除等待批准的线程](#unblock-a-thread-waiting-on-approval)所述。

要以其他模式运行线程，请使用 [`--settings`](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session) 和一个将 [`disableAutoMode`](https://code.claude.com/docs/zh-CN/settings-reference#disableautomode) 设置为 `"disable"` 的文件启动 `claude remote-control`。然后，该文件中或该计算机设置中的 [`permissions.defaultMode`](https://code.claude.com/docs/zh-CN/permission-modes#start-in-a-different-mode) 可以选择其他模式，例如 `default`、`plan` 或 `dontAsk`。

线程运行时，其标题中的笔记本电脑图标会显示您的计算机是否已连接。点击该图标可查看线程正在使用哪个文件夹，或关闭连接。当该计算机处于睡眠状态时，线程会暂停；如果桌面应用或 `claude remote-control` 退出，线程会停止。

* **要让线程重新运行**：请参阅 [Lost contact with your folder](#lost-contact-with-your-folder)
* **要防止计算机自动进入睡眠**：在桌面应用中，在 **Settings > Code** 或 **Settings > Claude Code** 中将 **Keep computer awake for Claude Code** 下拉菜单设置为 **While Remote Control is on**

### 向另一个项目发送消息

一个项目中的 Claude 可以向您另一个项目中的 Claude 发送消息，以传达决定、提出问题或移交工作。项目之间的消息功能适用于 Pro、Max 和 Ultra 计划。在 Team 和 Enterprise 计划中，需要先由 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在 [**Organization settings > Projects**](https://claude.ai/admin-settings/projects) 中启用 **Messages between projects** 设置。

在项目对话中，说明要发送的内容并指明接收消息的项目。例如：

* "告诉我的 Payments API 项目，v2 端点已上线"
* "问问我的 Docs site 项目，哪些页面仍然提到旧端点"
* "把这个堆栈跟踪发送给我的 Mobile app 项目，并请求修复"

首次向某个项目发送消息时，Claude 会向您显示该消息，并在发送前征求您的同意：

* **Allow once**：发送这条消息
* **Always allow**：发送这条消息，并允许这两个项目从此以后互相发送消息。
* **Deny**：不发送该消息

如果另一个项目中的 Claude 回复，回复会显示在您发送消息的那个对话中。

#### 停止项目之间的消息

在 claude.ai/code 或桌面应用中，打开 **Project settings > General** 并关闭 **Let this project and other projects message each other**。这也会清除该项目针对消息的 **Always allow** 选择。

### 让 Claude 读取另一个项目

如果您为某个项目启用访问权限，您所有其他项目中的 Claude 都可以读取其[项目对话](#how-a-project-is-organized)、线程、文件和说明。在某些情况下，它还可以读取[项目记忆](#give-a-project-standing-context)。Claude 还可以停止、重命名、归档或恢复该项目的线程。访问功能适用于 Pro、Max 和 Ultra 计划，并且默认对每个项目关闭。

要让 Claude 读取另一个项目，请在项目对话中指明该项目并说明您的需求，例如"查看我的 Payments API 项目是如何处理重试的"。Claude 随后会请求访问权限。如果您选择 **Always allow**，即会启用该项目的 **Let Claude access this project from elsewhere** 设置。之后，您所有其他项目中的 Claude 都可以访问该项目，直到您关闭该设置为止。

#### 启用或关闭 Claude 对项目的访问

在 claude.ai/code 或桌面应用中，在您希望 Claude 读取的项目中打开 **Project settings > General**，然后启用或关闭 **Let Claude access this project from elsewhere**。启用后，[Claude Duet](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) 也可以访问该项目。

如果您在 Claude Duet 中允许访问某个项目，您其他项目中的 Claude 也可以访问它，除非您已关闭该项目的此设置。如果您在 Claude Duet 的设置中启用 **Access all my projects**，您的所有项目都会彼此开放，但您已关闭其设置的项目除外。如果您之后关闭该开关，由它开放的项目仍保持开放。

## 给项目提供常规上下文

项目记忆、项目说明以及项目的仓库、文件和环境会跨线程携带上下文。每一项您只需设置一次。

| 上下文 | 它携带什么 | 您如何设置它 |
| :- | :- | :- |
| 项目记忆 | Claude 关于项目的笔记，例如要求、决定和陷阱，存储为文件。每个云线程在启动时读取索引文件 `MEMORY.md`，并在需要时打开其他文件 | 在项目对话或任何云线程中要求 Claude 记住要求、决定或陷阱，或忘记一个。在 **Project settings > Memory** 中读取这些文件，或删除除 `MEMORY.md` 以外的任何文件 |
| 项目说明 | 发送到每个新线程和项目对话中 Claude 的文本，最多 16,000 个字符。[编写项目说明](#write-project-instructions)涵盖了要放入其中的内容 | **Project settings > General > Project instructions**，或要求 Claude 更改说明 |
| 仓库、文件和环境 | 每个云线程克隆的仓库、它可以在 `/mnt/project-files` 下读取的文件夹和文件，以及它运行的云环境 | 仓库和环境在 **Project settings > Environment** 中设置，或在对话中要求 Claude 将仓库添加到项目。[文件和文件夹](#add-files-and-folders)在项目的 [**Context** 选项卡](#see-what-needs-you-in-overview)中设置 |

> [!NOTE]
>
> 项目记忆与您本地会话的[自动记忆](https://code.claude.com/docs/zh-CN/memory.md#auto-memory)是分开的。其文件显示在 **Project settings > Memory** 中的 **Auto memory** 下。

每个云线程在启动时还会读取项目仓库中的 `CLAUDE.md` 文件。将关于仓库的说明放在其 `CLAUDE.md` 中，将关于项目的笔记放在项目记忆中。

如果您在 [claude.ai 设置](https://claude.ai/settings/capabilities?highlight=memory)中关闭了记忆，Claude 将无法读取或保存项目记忆。请在那里将其打开，然后[重新启动 Claude](#claude-hasnt-responded) 并启动一个新线程。

### 编写项目说明

项目说明是每个新线程开始时的简报。点击项目标题中的齿轮图标打开 **Project settings**，然后转到 **General > Project instructions**。有用的简报涵盖：

* 项目的目的
* 工作发生的地方：哪些仓库、从哪个分支开始、如何命名 Pull Request
* 线程在宣布完成之前如何检查自己的工作
* 当它需要的东西缺失时该做什么
* 什么需要先获得您的批准

例如：

```text theme={null}
This project holds p95 latency for the payments API under 200 ms: profiling, query and caching fixes, and the dependency upgrades that come with them, in the payments-api repository.

- Branch from main and open one draft pull request per thread.
- Before you call work done, run `make test` and `make lint` and paste the summary lines in your final message.
- If you can't reach something you need, such as a repository, a secret, an API, or a connector, say exactly what's missing in your first message and stop. Don't substitute, mock, or guess.
- Don't merge, force-push, or change CI configuration without asking me in the thread.
```

关于某个仓库的规则，例如其构建命令，应放在该仓库的 `CLAUDE.md` 中；当该仓库属于项目时，每个云线程都会读取它。工作开始后，当您纠正某个线程时，也告诉 Claude 记住这个纠正：它会进入[项目记忆](#give-a-project-standing-context)，之后的云线程启动时就会带有它。

### 决定要添加哪些仓库

每个云线程启动时都会带有您添加到项目的仓库的代码和 `CLAUDE.md`，但[不包括其 `.mcp.json` 服务器，也不包括 `.claude/settings.json` 中的 hook、权限规则和 `env`](#what-threads-pick-up-from-your-repositories)。您未添加的仓库仍在可及范围内：当任务需要时，云线程可以将其添加到自身。大多数项目两者兼用：

* **将其添加到项目**，可在 **New project** 对话框中、**Project settings > Environment** 中，或在对话中要求 Claude 将其添加到项目。从那时起，每个云线程都会克隆它，并在启动时加载其 `CLAUDE.md`，无论任务是否涉及它。
* **不添加，让线程在需要时自行添加。** 如果云线程的任务需要项目中没有的仓库，它可以将其添加到自身，线程中会有一条说明，表明该仓库仅被添加到此线程。克隆发生在任务中途，因此线程启动时该仓库的 `CLAUDE.md` 并不存在。下一个线程启动时不会有它。以这种方式添加的仓库需要与项目仓库相同的[前提条件](#check-the-prerequisites)：在其上安装 Claude GitHub App，并且您的 GitHub 账户具有推送权限。

项目完全可以不包含仓库。其云线程仍然可以进行研究、编写文档，以及在自己的沙箱中编写和运行代码。它们会将文件交付到项目的 **Context** 选项卡。当任务需要时，它的任何云线程仍然可以将仓库添加到自身。

对于跨越许多仓库的项目，例如一个包含服务器、Web、移动和桌面代码的功能，请添加几乎每个任务都会涉及的一两个仓库，并在[项目说明](#write-project-instructions)中列出其他仓库，以便 Claude 知道其余代码在哪里。这样云线程启动时规模较小，仅在需要时为相应任务拉入其他仓库。

### 添加文件和文件夹

要为线程提供可读取的文件和文件夹，请在 **New project** 对话框的 **Context** 字段中添加它们，或之后在项目的 [**Context** 选项卡](#see-what-needs-you-in-overview)中添加。以下限制适用于您添加的内容：

* **您在 claude.ai/code 或桌面应用中上传的文件**：一次最多 1,000 个文件和 2 GB，单个文件最多 480 MB。
* **您上传的文件夹**：隐藏文件和 `node_modules` 不会被添加。一个项目最多可容纳 10 个文件夹和 Google Drive 文件夹（合计），单个文件不计入该限制。
* **上传后的更改**：上传的是副本，因此您之后在计算机上所做的更改不会同步到项目，直到您再次上传该文件并在询问现有名称时选择 **Replace**。

### 线程从您的仓库中获取什么

云线程可以加载每个仓库的 skill、Agent 和命令。云线程启动时会带有每个仓库的 `CLAUDE.md` 说明，但不包括这些仓库的 `.mcp.json` 服务器，也不包括 `.claude/settings.json` 中的 hook、权限规则和 `env`。

| 在每个仓库中 | 在云线程中 |
| :- | :- |
| 仓库根目录下的 `CLAUDE.md`、`.claude/CLAUDE.md` 和 `.claude/rules/` | 在线程启动时从每个仓库加载。[特定路径规则](https://code.claude.com/docs/zh-CN/memory.md#path-specific-rules)不会在启动时加载 |
| `.claude/` 下的 skill、Agent 和命令 | 从每个仓库加载，但[跳过它们的线程](#threads-that-skip-repository-skills)除外 |
| `.mcp.json` 中的 MCP 服务器 | 不加载。请改为使用您 claude.ai 账户上的连接器，如[将 skill、插件、连接器和工具引入线程](#get-skills-plugins-connectors-and-tools-into-threads)所述 |
| `.claude/settings.json` 中的权限规则 | 不适用。请在线程内批准工具调用，如[解除等待批准的线程的阻塞](#unblock-a-thread-waiting-on-approval)所述，或[将线程作为 Remote Control 会话运行](#run-a-thread-on-your-own-computer) |
| `.claude/settings.json` 中的 hook | 不运行。要使用您的 hook，请[将线程作为 Remote Control 会话运行](#run-a-thread-on-your-own-computer) |
| `.claude/settings.json` 中的 `env` | 不适用。请在[云环境](#choose-an-environment-for-threads)中设置环境变量 |

#### 跳过仓库 skill 的线程

在以下等情况下，云线程不会加载其仓库的 skill、Agent 或命令：

* **较旧的线程**：如果线程在 2026 年 10 月 1 日之前启动，请让 Claude 启动一个新线程
* **以点开头的仓库名称**：如果线程在 2026 年 12 月 8 日之前启动，并且除 `.github` 或 `.permissions` 以外的某个仓库名称以点开头，请让 Claude 启动一个新线程
* **自托管环境**：[将您的 skill、Agent 和命令添加到运行器镜像中](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#how-each-session’s-config-is-assembled)

### 为线程选择环境

每个新的云端线程都在项目的[云端环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)中启动。环境决定线程可以访问哪些域名、拥有哪些环境变量、哪些网络密钥会添加到其请求中，以及在 Claude 启动之前设置脚本会安装哪些内容。在您于 **Project settings > Environment** 中选择环境之前，云端线程使用默认环境。

如果云线程需要访问内部 API 或私有包注册表，或需要您的机器通常持有的令牌，请更改环境而不是项目：请参阅[网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)、[添加网络密钥](https://code.claude.com/docs/zh-CN/cloud-environments.md#add-network-secrets)和[设置脚本](https://code.claude.com/docs/zh-CN/cloud-environments.md#setup-scripts)。

### 将 skill、插件、连接器和工具引入线程

云线程不具备仅安装在您机器上的 skill、MCP 服务器、插件和工具。Claude 通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 在您机器上运行的线程会使用那里安装的内容。要让 skill、插件、MCP 服务器和工具对云线程可用，请执行以下操作：

* skill：为您的 claude.ai 账户启用它们，云线程会加载[您在那里启用的 skill](https://code.claude.com/docs/zh-CN/skills.md#skills-in-cowork-and-cloud-sessions)，但[自托管环境中的某些线程](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#how-each-session’s-config-is-assembled)除外。对于提交到仓库中的 skill，请参阅[线程从您的仓库中获取什么](#what-threads-pick-up-from-your-repositories)。
* 插件：在 [claude.ai/customize/plugins](https://claude.ai/customize/plugins) 为您的 claude.ai 账户启用它们，Claude 启动的云线程会加载它们。
* MCP 服务器：云端线程从您 claude.ai 账户上的连接器获取 MCP 工具，这些连接器是您在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 一次性连接的 MCP 服务器。[连接器如何到达 Claude Code](https://code.claude.com/docs/zh-CN/mcp.md#how-connectors-reach-claude-code) 列出了适用于云端会话的规则以及关闭连接器的设置。
* 命令行工具和包：在环境的[设置脚本](https://code.claude.com/docs/zh-CN/cloud-environments.md#setup-scripts)中安装它们。

要在 claude.ai/code 查看正在运行的云线程拥有哪些连接器，请打开该线程，并从其消息框旁的 **+** 菜单中选择 **Connectors**。在那里关闭某个连接器会将其从该线程中移除，并将此保存为您的账户默认值，因此在您重新打开它之前，新线程和 claude.ai 聊天启动时都不会带有它。在您向云线程发送下一条消息后，它才会获取您新添加或重新连接的连接器。

## 项目设置参考

您在 claude.ai/code 或桌面应用中更改项目设置，而不是在 `settings.json` 中。从项目侧边栏菜单中的 **Settings** 或项目标题中的齿轮图标打开 **Project settings**。

设置在您更改时保存；您正在编辑的文本字段，例如目标或说明，显示 **Save changes** 和 **Discard**，直到您离开它。对 **Project settings** 中的说明、仓库和环境的更改会应用到新线程，而不是已经运行的线程。

| 设置 | 部分 | 它控制什么 |
| :- | :- | :- |
| 名称和图标 | General | 侧边栏中项目的名称和图标 |
| Initial goal | Memory | 项目的一行目标 |
| Coordinator | General | 项目对话中 Claude 的模型 |
| Threads | General | 新线程的模型和 [effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level) |
| Project instructions | General | 每个新线程都会接收的[常规规则](#give-a-project-standing-context) |
| 每个线程中的仓库 | Environment | 新云端线程克隆的仓库 |
| Cloud environment | Environment | 新的云线程运行所在的[云环境](#choose-an-environment-for-threads) |
| Usage | Usage | 按线程的 [token 使用](#usage-and-cost) |
| Memory | Memory | 项目的[记忆文件](#give-a-project-standing-context) |
| Continue threads automatically when usage limits reset | General | [因用量限制而停止](#usage-limit-reached)的线程或项目对话是否在限制重置时自行继续。默认开启。 |
| Let Claude access this project from elsewhere | General | [您其他项目](#read-another-project)中的 Claude 是否可以读取此项目并管理其线程。默认关闭，除非您在 Claude Duet 中允许了访问。 |
| Let this project and other projects message each other | General | 此项目是否可以[向您的其他项目发送消息](#message-another-project)并接收来自它们的消息。默认开启。 |
| Restart Claude | Advanced | 当 [Claude 在那里停止响应](#claude-hasnt-responded)时重启项目对话 |
| Pause | Advanced | 暂停项目；请参阅[暂停、存档或删除项目](#pause-archive-or-delete-a-project) |

### 暂停、存档或删除项目

使用 **Project settings > Advanced** 中的 **Pause** 按钮，以及项目侧边栏菜单中的 **Archive** 和 **Delete** 选项：

* **Pause**：中断项目对话和每个正在运行的云端线程，并阻止新线程、定时任务运行和消息，直到您恢复项目。在同一位置或在取代项目消息框的横幅上点击 **Resume**；之后当您向已暂停的线程发送消息时，该线程会继续运行。
* **Archive**：从侧边栏中隐藏项目并归档其云端线程，这会停止任何正在运行或正在监视 Pull Request 的线程。项目处于归档状态时，其中的定时任务不会运行。要恢复项目，请从项目页面打开它并点击 **Unarchive**，然后在项目对话中告诉 Claude 要继续哪些工作。
* **Delete**：永久删除项目及其线程、其记忆和其文件，并关闭项目的定时任务。这无法撤销。线程推送到 GitHub 的分支和 Pull Request 不受影响。

暂停或归档项目后，[在您计算机上运行的线程](#run-a-thread-on-your-own-computer)会继续运行。要停止该线程，请点击其标题栏中的笔记本电脑图标并选择 **Disconnect**。

## 为您的组织启用 Projects

要为 Team 或 Enterprise 组织启用 Projects，[Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 需要按以下顺序启用三项设置：**Cloud sessions**、**Chat and Cowork unified** 和 **Project coordinator**。在 Team 计划中，**Project coordinator** 设置可能默认处于启用状态，您可以[将其关闭](#turn-projects-off)。部分组织无法使用 Projects，因此请在开始之前查看[组织和席位要求](#organization-and-seat-requirements)。

**1. 启用 Cloud sessions**

前往 [**Organization settings > Claude Code**](https://claude.ai/admin-settings/claude-code) 并启用 **Cloud sessions** 设置。

**2. 启用 Chat and Cowork unified**

前往 [**Organization settings > Capabilities**](https://claude.ai/admin-settings/capabilities) 并启用 **Chat and Cowork unified**，即用于[统一 Claude 体验](https://support.claude.com/en/articles/16761823-claude-cowork-and-chat-are-one-claude)的设置。

**3. 启用 Project coordinator**

前往 [**Organization settings > Projects**](https://claude.ai/admin-settings/projects) 并启用 **Project coordinator** 设置。[Project coordinator](#how-a-project-is-organized) 是 Claude 在项目中承担的角色。

![组织设置中的 Projects 页面，显示标记为 Beta 的 Project coordinator 设置，其开关已打开。](https://mintcdn.com/claude-code/m8g1GCAfXOC2S2lu/images/projects-admin-coordinator-light.png?fit=max\&auto=format\&n=m8g1GCAfXOC2S2lu\&q=85\&s=88b5f523430e9211c50926447a6bb5c1)

要确认 Projects 已启用，请前往 [claude.ai/code/projects/browse](https://claude.ai/code/projects/browse)，检查页面上是否有 **New project** 按钮。

有关计费和数据导出，请参阅帮助中心文章 [Turn on the new version of projects for your Team or Enterprise organization](https://support.claude.com/en/articles/18672918-turn-on-the-new-version-of-projects-for-your-team-or-enterprise-organization)。

### 组织和席位要求

部分组织无法使用 Projects，包括具有以下情况的组织：

* [已启用 HIPAA](https://code.claude.com/docs/zh-CN/hipaa-setup.md)
* [Zero Data Retention](https://code.claude.com/docs/zh-CN/zero-data-retention.md)
* 客户管理的加密密钥（CMEK）
* 某些[自定义数据保留](https://support.claude.com/en/articles/10440198-configure-custom-data-retention-controls-for-enterprise-plans)设置。如果您的组织属于其中之一，则在启用 **Project coordinator** 设置时会看到"Projects isn't available for organizations with a custom data retention period"。

在 Enterprise 上，成员需要 **Lite** 以外的[席位类型](https://support.claude.com/en/articles/13393991-purchase-and-manage-seats-on-enterprise-plans)，例如 **Standard** 或 **Chat**。要更改成员的席位类型，请前往 [**Organization settings > Members**](https://claude.ai/admin-settings/members)。

### 为自定义角色授予 Projects 访问权限

如果您的 Enterprise 组织使用[自定义角色](https://support.claude.com/en/articles/13930452)，则使用自定义角色的成员需要六项权限才能使用 Projects。请在 [**Organization settings > Roles**](https://claude.ai/admin-settings/roles) 中为该角色启用这些权限：

* **Chat 部分**：**Chat**、**Code execution and file creation**、**Chat and Cowork unified** 和 **Projects**
* **Claude Code 部分**：**Claude Code** 和 **Claude Code cloud sessions**。使用 **Standard** 或 **Chat** 席位的成员也需要这两项权限。

当某个自定义角色缺少这六项权限中的任何一项时，您会在 [**Organization settings > Projects**](https://claude.ai/admin-settings/projects) 的 **Project coordinator** 开关旁看到 **On for some roles** 说明。要添加缺少的权限，请选择开关旁的 **Edit role access**。

如果某个角色使用 **All generally available** 选项，还需在该角色中启用 **Projects** 权限，因为 Projects 处于 beta 阶段。

### 成员保留经典项目

启用 Projects 后，成员会保留其经典项目，即他们在 claude.ai chat 和 Cowork 中已有的项目类型。

成员可以从项目页面升级自己创建的经典项目。某些项目无法升级，例如共享或已归档的项目。

升级后，成员将拥有两个项目，即新项目和原始项目：

* **新项目**：包含原始项目的指令、文件和记忆的副本。其 `UPGRADE-NOTES.md` 文件会列出所有被跳过的内容。
* **原始项目**：已归档。成员可以在其页面上通过 **Restore** 按钮恢复它。新项目会保留，且成员在新项目中添加的内容不会被复制回原始项目。

### 关闭 Projects

要关闭 Projects，请前往 [**Organization settings > Projects**](https://claude.ai/admin-settings/projects) 并关闭 **Project coordinator** 设置。关闭期间，成员仍可打开、阅读、暂停、归档和删除其项目，但无法发送消息或启动线程。消息框的位置会显示一条消息，例如"Project coordinator is off for your organization. Ask your admin to turn it on."

当 **Project coordinator** 设置处于关闭状态时，项目中的[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)会跳过其运行。

#### 停止已在运行的线程

关闭 **Project coordinator** 设置时，已在运行的线程不会被中断。要停止这些线程，请让成员执行以下操作：

* **云端线程**：[暂停其项目](#pause-archive-or-delete-a-project)，然后在您重新启用 **Project coordinator** 设置后恢复这些项目。
* **在其自己计算机上运行的线程**：[退出桌面应用或 `claude remote-control`](#run-a-thread-on-your-own-computer)，以他们连接文件夹时所用的方式为准。

## 使用和成本

在达到您计划限制时停止的线程会等待，并默认在限制重置时自行继续。其工作随后计入您的下一个使用窗口。若要阻止线程继续，请参阅[线程达到用量限制](#usage-limit-reached)。

如果您需要的用量超出套餐所含额度，请[为您的订阅添加使用额度](https://code.claude.com/docs/zh-CN/costs.md#add-usage-credits-to-your-subscription)。如果您管理 Team 或 Enterprise 组织，请参阅[管理组织的费用](https://code.claude.com/docs/zh-CN/costs.md#manage-costs-for-your-organization)以及 [Claude Enterprise 消耗指南](https://support.claude.com/en/articles/14782391-claude-enterprise-consumption-guide)。

### 什么使用您的计划

与单个会话相比，使用项目时您会更快达到用量限制，在 Pro 套餐上尤其如此。

正在运行的线程、项目对话以及监视 Pull Request 的线程都会消耗您的套餐用量：

* **正在运行的线程**：每个线程都是一个完整的会话，并且可以同时运行多个线程。
* **对话**：Claude 使用自己的令牌读取线程报告的内容并决定下一步做什么。
* **线程监视拉取请求**：当 CI 失败或审查评论到达其拉取请求时，空闲线程唤醒并再次使用您的计划。要停止这个，请在线程中要求它停止监视拉取请求。

空闲的项目只有在被某些事件唤醒时才会消耗您的套餐用量，例如定时任务、被监视的 Pull Request，或者[正在等待限制重置](#usage-limit-reached)的线程。

### 查看和减少项目的使用

在 **Project settings** 中打开 **Usage**，以按线程查看 token 使用情况，以及有多少用于项目对话。您可以通过以下方式降低用量：

* 当某个线程的空闲时间超过[缓存生命周期](https://code.claude.com/docs/zh-CN/prompt-caching.md#cache-lifetime)时，请让 Claude 为新工作启动一个新线程。空闲线程在收到后续消息时会重新读取其完整对话，因此新线程的用量可能更少。
* 对于不需要最大模型的工作，请[选择更小的模型](#choose-models-and-let-claude-manage-context)，或为线程选择更低的 effort 级别。
* 在项目对话中要求 Claude 一次运行更少的线程，或自己回答小问题而不是启动线程。

## 项目与其他 Claude Code 功能的关系

几个 Claude Code 功能让多个会话同时工作，因此并行运行工作本身不是项目的目的。在项目中，Claude 启动和跟踪会话而不是您，每个都从相同的说明开始。这是每个相邻功能如何连接到项目的方式：

* **Claude Tag**：[Claude Tag](https://claude.com/docs/claude-tag/overview) 是您团队 Slack 频道中的 Claude，在 Team 和 Enterprise 计划上提供。频道中的任何人都可以给它分配工作，频道中的每个人都能看到并引导它，它使用管理员为该频道设置的连接。

  项目的工作由您分配，并使用您自己的 GitHub 访问权限和连接器。[Claude Tag 与 Cowork 和 Claude Code 的区别](https://claude.com/docs/claude-tag/concepts/how-it-works#how-claude-tag-differs-from-cowork-and-claude-code)中提供了并排对比。
* **云端会话**：每个线程都是一个[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，除非您让 Claude 在您的机器上运行它。无论哪种方式，都由 Claude 而不是您来启动和跟踪它。您还可以[将您自己启动的云端会话的工作引入项目](#start-from-an-existing-cloud-session)。
* **定时任务**：当您在项目中请求定时工作时，Claude 会创建一个[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)，它作为该项目中的线程运行，并显示在项目的 **Scheduled tasks** 视图中。您在项目之外创建的定时任务会继续独立运行。
* **Remote Control**：[Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 将 claude.ai 连接到在您机器上运行的 Claude Code 会话。项目[使用它在您的计算机上运行线程](#run-a-thread-on-your-own-computer)。
* **本地会话和 Agent 视图**：您自己在终端或 IDE 中启动的会话不属于您的项目，但您可以[将其工作带入某个项目](#start-from-an-existing-cloud-session)。[Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)是用于并排跟踪多个本地会话的屏幕，您仍然需要自己启动每个会话并为其分配任务。
* **Worktrees**：一个 [worktree](https://code.claude.com/docs/zh-CN/worktrees.md) 为每个本地会话提供其自己的仓库工作副本。云线程不需要它们：每个线程将其仓库克隆到其自己的云沙箱中，并在其自己的分支上工作。
* **Agent teams**：一个 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 是一个终端会话，它为单个任务启动队友会话。
* **Subagents**：一个[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)在一个会话内运行，在其自己的上下文窗口中执行一个辅助任务，并向该会话返回摘要。项目的线程是 Claude 启动的整个会话，向项目对话报告，一个线程仍然可以为其自己的辅助任务使用 subagents。

[并行运行 Agent](https://code.claude.com/docs/zh-CN/agents.md) 并排比较这些选项。

### 经典项目

经典项目是 claude.ai 聊天和 Cowork 中较早的一种项目。它将对话和参考文件分组，没有线程或 [Project coordinator](#how-a-project-is-organized)。要使用或升级经典项目，请参阅 [What are projects?](https://support.claude.com/en/articles/9517075-what-are-projects)。如果您是 Owner，请参阅[成员保留经典项目](#members-keep-classic-projects)。

## 限制

* 使用 Claude 账户时，Projects 可在 claude.ai/code、桌面应用和 Claude 移动应用中使用。它们在终端 CLI、VS Code 扩展或 JetBrains 插件中不可用。
* 项目线程是[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，或通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 连接的您自己机器上的会话。[安全](https://code.claude.com/docs/zh-CN/security.md#cloud-execution-security)和[数据使用](https://code.claude.com/docs/zh-CN/data-usage.md)介绍了云端会话如何隔离以及会保留哪些内容，[连接与安全](https://code.claude.com/docs/zh-CN/remote-control.md#connection-and-security)介绍了您机器上的线程如何连接以及会存储哪些内容。
* 云线程的沙箱在轮之间暂停，并在线程继续时恢复。如果沙箱无法恢复，线程从新克隆继续，因此未提交的更改可能会丢失。在长任务上，要求 Claude 提交和推送进行中的工作。
* 一个项目归属于一个用户。您无法与其他用户共享项目。
* 一个线程属于一个项目。您不能将线程移动或复制到另一个项目，或将其移出以独立存在。要将工作带入项目，请为聊天或云端会话选择 [**Move to project**](#move-into-a-project)，或者在会话菜单显示的是 [**Continue in project**](#start-from-an-existing-cloud-session) 时选择该选项。您不能将两个项目合并为一个。

## 故障排除

对于 **New project** 对话框中的 GitHub 设置提示，请参阅[设置 GitHub 访问](#set-up-github-access)。

### 线程看起来卡住了

Claude 不发布线程采取的每一步，因此显示为运行且项目对话中没有新消息的线程通常仍在工作。新云线程也在 Claude 开始之前配置其[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)，因此其第一次更新需要一会儿。打开线程即可查看它正在处理的内容。如果线程等待权限提示，请在那里回答。

### 线程猜测或停滞而不是询问

当多个线程回来时假设了错误的东西、绕过了缺失的访问权限或以"被阻止"状态停止，原因通常是项目设置中的相同缺口，而不是每个任务的问题。在修复任何东西之前先分辨哪些线程是正常的：

1. 在对话中要求 Claude："对于每个打开的线程，列出您要求它做什么、它假设或无法到达什么，以及它在等待什么。"Claude 读取每个线程并在对话中回答。
2. 对于从错误假设开始的线程，从 **Threads** 标签页打开该线程并从其菜单将其标记为已解决，或告诉它改为做什么。其分支和任何 Pull Request 会保留在 GitHub 上，直到您删除它们。
3. 一次修复缺口，在[项目说明](#give-a-project-standing-context)或[环境](#choose-an-environment-for-threads)中，然后在再次发送其余工作作为新线程之前发送一个线程。

### Claude's replies aren't getting through

如果项目对话显示"Claude's replies aren't getting through"横幅，请点击横幅上的 **Restart Claude**。您也可以转到 **Project settings > Advanced** 并在 **Restart Claude** 行中点击 **Restart**。Claude 会重新连接到对话；它正在编写的任何回复都会丢失，线程不受影响。

### 代码库访问错误

以下消息表示某个线程或项目无法访问其中一个仓库：

* **"Couldn't start the session — Claude doesn't have GitHub access to this project's repository"**，在线程启动之前报告，当 Claude GitHub App 未安装在该代码库上、已暂停或未链接到您连接的 GitHub 账户时。
* **"Unable to access your repository"**，由线程报告，当其克隆失败时：GitHub 拒绝了克隆、在项目拥有的名称下找不到代码库，或线程被要求启动的分支不存在。

要修复 GitHub 访问问题，请点击消息中提供的按钮，例如 **Install on GitHub** 或 **Select repositories**。如果没有按钮，请按照[设置 GitHub 访问权限](#set-up-github-access)操作。修复后，在项目对话中请 Claude 为同一项工作启动一个新线程。

### 线程达到使用限制

当线程或项目对话因达到您套餐的五小时或每周限制而停止时，它会等待，并默认在限制重置时自动继续。

若要阻止线程或对话继续，请在重置之前于 [**Project settings > General**](#project-settings-reference) 中关闭 **Continue threads automatically when usage limits reset**。该设置作用于整个项目。若要在关闭该设置的情况下继续，请在重置后向线程或对话发送消息。[用量限制错误](https://code.claude.com/docs/zh-CN/errors.md#youve-hit-your-session-limit)解释了这些限制及其重置时间。

### 需要额外的使用额度

线程或项目对话发出了一个您的套餐仅在使用额度下才支持的请求，而使用额度尚未开启。例如，它请求了您的套餐不包含的模型或上下文大小。[为您的订阅添加使用额度](https://code.claude.com/docs/zh-CN/costs.md#add-usage-credits-to-your-subscription)介绍了在各套餐中谁可以开启或购买使用额度。额度可用后，再发送一条消息即可重试。

### Lost contact with your folder

在您的计算机上运行的线程在该处的 Claude Code 会话停止响应时显示此消息，通常是因为计算机进入睡眠状态，或桌面应用或 `claude remote-control` 退出。唤醒计算机。如果桌面应用或 `claude remote-control` 不再在那里运行，请重新启动它：

* **桌面应用**：重新打开应用，并确认 [Remote Control 下拉菜单](https://code.claude.com/docs/zh-CN/desktop.md#choose-what-remote-control-does)仍设置为 **Continue and start new sessions** 或 **Only start new sessions**
* **终端**：在同一文件夹中再次运行 `claude remote-control`

### 其他消息

这些消息命名它们自己的原因。表格为每个提供下一步。

| 消息 | 要做什么 |
| :- | :- |
| "Unable to connect to repository"，带有"Claude couldn't reach GitHub to fetch your repository" | 等一会儿，然后在项目对话中要求 Claude 为相同的工作启动一个新线程 |
| "Unable to connect to repository"，带有"Claude couldn't access your repository or environment" | 您的 GitHub 账户需要对代码库的推送访问，环境必须仍然存在。在 **Project settings > Environment** 中检查两者，然后重试 |
| "Couldn't show the setup proposal" | 您打开的应用比 Claude 发送的 **Setup recommendations** 更旧。刷新页面或重启桌面应用，或要求 Claude 再次提议设置 |
| "The project's environment was removed" | 在 **Project settings > Environment** 中选择不同的环境；更改适用于新线程 |
| "Setup script failed" | [Setup script failed](https://code.claude.com/docs/zh-CN/web-quickstart.md#setup-script-failed) 列出了常见原因。在环境中修复脚本，然后在项目对话中要求 Claude 在新线程中运行该任务，以便脚本再次运行 |
| "Claude ran out of context on this turn" | 线程填满了其上下文窗口。如果消息说线程在新会话中继续，它自己继续；否则在项目对话中要求 Claude 为剩余工作启动新线程 |
| "Claude is out of date on your device" | 您选择用于运行线程的计算机需要 Claude Code v2.1.302 或更高版本。请在该计算机上更新 Claude Code；如果是通过桌面应用连接该文件夹的，则更新桌面应用。然后请 Claude 重新运行该任务 |
| "Reached the turn limit" | 线程达到了 [`CLAUDE_CODE_MAX_TURNS`](https://code.claude.com/docs/zh-CN/env-vars) 设置的代理轮次上限。发送另一条消息继续，或在设置它的地方提高或删除该变量 |

## 相关资源

* [在云中使用 Claude Code](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)：每个云线程背后的云会话如何工作，包括 GitHub 访问选项和拉取请求上的自动修复
* [配置云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)：更改云线程可以在网络上到达什么，为它们提供环境变量和网络密钥，并使用设置脚本安装工具
* [使用定时任务自动化工作](https://code.claude.com/docs/zh-CN/routines.md)：定时任务的时间表、触发器和管理，包括 Claude 从项目创建的那些
* [使用代理视图管理多个代理](https://code.claude.com/docs/zh-CN/agent-view.md)：当工作需要仅您的机器可以到达的工具或服务时，在您自己的机器上运行和跟踪多个会话
* [Projects redesigned: from folder to conversation](https://claude.com/blog/projects-redesigned)：发布公告，带有使项目成为与 Claude 对话的思考
