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

# 在模拟器中测试 iOS 应用

> Claude Code Desktop 在 Claude 构建、运行或检查应用时，会在 iOS Simulator 窗格中打开您的应用。

> [!NOTE]
>
> iOS Simulator 窗格在 macOS 上的 Claude Code Desktop 中处于公开测试版。它在 Pro、Max、Ultra、Team 和 Enterprise 计划中可用，但在启用了 HIPAA 配置的 Enterprise 组织中不可用。如果您使用[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)，则无法使用此功能。

iOS Simulator 窗格在 Claude Code Desktop 中的对话旁边显示你的应用在 Apple 的 iOS Simulator 中运行。当 Claude 在模拟器中构建、安装、启动或检查你的应用时，该窗格会自动打开并实时流式传输设备屏幕。使用它来观看 Claude 运行和测试你的应用，或者在 Claude 继续工作时自己点击浏览应用。

在桌面应用中，Claude 直接控制模拟器，因此您不需要[计算机使用](https://code.claude.com/docs/zh-CN/desktop.md#let-claude-use-your-computer)，并且可以继续使用您的屏幕。从 CLI 中，Claude 则改为通过[计算机使用](https://code.claude.com/docs/zh-CN/computer-use.md#test-a-simulator-flow)访问 iOS Simulator。

## 要求

模拟器窗格使用 Apple 的模拟器工具，桌面应用不包含这些工具。在开始会话之前，请确保您有：

* Claude Desktop v1.24012.0 或更高版本
* 一台运行 macOS 15 或更高版本的 Mac
* [Xcode](https://developer.apple.com/xcode/)，其中安装了 iOS 平台，它提供模拟器设备。如果 Xcode 还没有列出任何模拟器，请参阅[模拟器窗格显示未找到模拟器](#the-simulator-pane-says-no-simulators-were-found)
  * 推荐使用 Xcode 26.x 或 Xcode 27，该窗格可与两者一起使用。如果您安装了多个 Xcode，请参阅[选择模拟器窗格使用的 Xcode](#choose-which-xcode-the-simulator-pane-uses)
  * 要在 iPhone Duo 上进行测试，您需要 Xcode 27.1 或更高版本。有关其他所需条件，请参阅[在 iPhone Duo 上测试您的应用](#test-your-app-on-an-iphone-duo)。
  * 要在 Apple TV 或 Apple Vision Pro 模拟器上进行测试，有关其他所需条件，请参阅[测试 tvOS 或 visionOS 应用](#test-a-tvos-or-visionos-app)

> [!NOTE]
>
> 在本页上，"设备"指的是模拟的 iPhone 或 iPad，而不是物理硬件。在 Xcode 27 上，您可以在 Device Hub 中管理这些模拟器设备；在 Xcode 26 及更早版本上，则在 **Window > Devices and Simulators** 下管理。

Claude 需要在[本地会话](https://code.claude.com/docs/zh-CN/desktop.md#environment-configuration)中才能使用模拟器窗格。

### 选择模拟器窗格使用的 Xcode

如果您安装了多个 Xcode，例如 Xcode 26.x 与 Xcode 27 并行安装，该窗格使用 `xcode-select` 指向的那一个。要使用不同的安装，请按其路径选择它。

例如，如果您想要的 Xcode 安装为 `/Applications/Xcode-26.4.app`，请在终端中运行以下命令：

```bash theme={null}
sudo xcode-select -s /Applications/Xcode-26.4.app
```

然后退出并重新打开 Claude Desktop，以便该窗格使用新选择的 Xcode。

要检查选择了哪个安装，请运行 `xcode-select -p`。它会打印所选安装的 Developer 文件夹，例如 `/Applications/Xcode-26.4.app/Contents/Developer`。

## 在模拟器中运行你的应用

你不需要命令或设置来打开模拟器窗格。当 Claude 在模拟器中运行你的应用时，它会打开该窗格。

**1. 打开你的 iOS 项目**

在 Claude Code Desktop 中，打开**Code** 选项卡并使用你的应用项目作为[项目文件夹](https://code.claude.com/docs/zh-CN/desktop.md#start-a-session)启动会话。任何为 iOS Simulator 构建应用的项目都可以使用。

**2. 要求 Claude 运行或测试应用**

围绕运行或验证应用来表述任务。例如：

```text theme={null}
构建应用并在模拟器中运行它以检查入门流程。
```

**3. 在模拟器窗格中观看应用**

当应用在模拟器中启动时，iOS Simulator 窗格会在对话旁边打开。Claude 第一次使用设备时，桌面应用会要求你允许它；请参阅[授予 Claude 对设备的访问权限](#grant-claude-access-to-a-device)。Claude 安装应用、点击浏览它，并读取屏幕以验证自己的更改，同时你观看。

当您的请求是关于查看应用时，例如"新屏幕看起来对吗？"，Claude 会在开始工作之前启动模拟器。在 Claude 修复错误或更改屏幕后，请要求它验证更改。

模拟器窗格显示应用实际启动的任何设备。要在特定设备上测试，在你的请求中命名它，例如"在 iPhone SE 模拟器上运行它"，Claude 在构建和启动时会针对该设备。

Claude 启动的设备也会出现在 Apple 的 Simulator 应用中，或在 Xcode 27 的 Device Hub 中。Claude 可以在你已经启动的设备上安装应用。

### 自行打开模拟器窗格

一旦会话连接了模拟器或 Claude Code 检测到 iOS 应用相关工作，请在会话的标题栏或[侧边面板](https://code.claude.com/docs/zh-CN/desktop.md#arrange-your-workspace)中选择 **iOS Simulator**。

如果窗格还没有显示设备，请单击 **Attach simulator**，或单击它旁边的箭头以选择特定设备；选择已关闭的设备会启动它。如果缺少 Xcode 或其模拟器，窗格会改为显示设置步骤，并在您完成每个步骤时将其勾选。

## 自己控制模拟器

模拟器窗格是交互式的，不仅仅是查看器。在 Claude 工作时或任务之间，你可以：

* 通过在设备屏幕上单击和拖动，在 iPhone 或 iPad 上点击和滑动
* 使用与 Apple 的 Simulator 应用相同的快捷键按下 iPhone 或 iPad 的硬件按钮：**Cmd+Shift+H** 表示主屏幕，**Cmd+L** 表示锁定，**Cmd+Up Arrow** 和 **Cmd+Down Arrow** 表示音量
* 使用窗格的旋转按钮或 **Cmd+Right Arrow** 将 iPhone 或 iPad 顺时针旋转四分之一圈
* 单击窗格顶部的设备名称并选择另一台设备，以切换窗格显示的设备。该列表显示每个模拟器的操作系统版本以及它是否已启动
* 使用 **Cmd+S** 保存屏幕截图或使用 **Cmd+R** 保存屏幕录制，使用窗格的捕获按钮或快捷键；文件保存到你的桌面
* 单击窗格顶部的设备名称并选择 **Detach simulator**，即可停止流式传输设备而不关闭它，这会将窗格返回到其 **Attach simulator** 状态

如果窗格的 **View** 菜单列出了 **Frame rate** 和 **Resolution**，可以使用它们来调整来自模拟器的视频流。如果窗格对您的 Mac 造成压力，请降低其中任一设置。这两项设置改变窗格显示设备的方式，而不是应用运行的方式。

要向 Claude 指明您所指的是应用屏幕上的哪个元素（例如按钮或标签），请将该元素添加到您的消息中。以下步骤需要 Claude Desktop v18.58791.0 或更高版本：

1. 在设备下方的控件中，单击 **Select element** 按钮。如果窗格太窄而无法显示该按钮，请打开设备下方的 **More actions** 菜单，然后单击 **Select element** 选项。
2. 单击设备屏幕上的元素，然后在打开的卡片中单击 **Add to chat** 按钮。
3. 要再次在应用中点击和滑动，请再次单击 **Select element** 按钮或菜单选项。

发送消息后，Claude 会收到您添加的每个元素的详细信息，例如该元素的图片及其无障碍标签和值。

你和 Claude 驱动同一设备，因此你的点击会改变 Claude 看到的应用状态。要让 Claude 检查特定屏幕，通过点击导航到它，然后提出要求。当 Claude 驱动设备时，窗格在屏幕上方显示**Claude is using this device** 徽章；在徽章清除之前暂停点击，以便结果反映应用而不是你的输入。

### 最小化或关闭模拟器窗格

您可以最小化或关闭模拟器窗格，无论哪种方式，Claude 仍然可以使用该设备。

* 如果最小化窗格，设备会以较小尺寸保持在视图中。要最小化窗格或再次展开它，请参阅[最小化窗格](https://code.claude.com/docs/zh-CN/desktop.md#minimize-a-pane)。
* 如果关闭全尺寸或已最小化的窗格，设备仍保持连接并继续运行，除非它[闲置时间过长而被关闭](#when-simulators-shut-down)。要再次显示设备，请[重新打开窗格](#open-the-simulator-pane-yourself)。

## 会话如何管理设备

当您运行[并行会话](https://code.claude.com/docs/zh-CN/desktop.md#work-in-parallel-with-sessions)时，Claude 在每个会话中使用哪个模拟器，取决于您的提示词是否指定了模拟器：

* **提示词未指定模拟器**：Claude 会选择一个没有被其他会话使用的、正在运行的模拟器。当 Claude 在某个会话中完成响应后，另一个会话可以将其构建版本安装到同一个模拟器上。跳过正被其他会话使用的模拟器需要 Claude Desktop v18.35363.0 或更高版本。
* **提示词指定了模拟器**：即使另一个会话正在使用该模拟器，Claude 仍会使用它。要为每个会话分配各自的模拟器，请在每个会话的提示词中指定不同的模拟器，例如 iPhone 17 和 iPhone 17 Pro。

### 当所有运行中的模拟器都在使用时

如果所有正在运行的模拟器都被其他会话使用，接下来会发生什么取决于一个限制：您的 Mac 每 8 GB 内存大约对应一个运行中的模拟器：

* **低于限制时**：Claude 会启动另一个模拟器
* **达到限制时**：Claude 会启动一个您指定的、处于关闭状态的模拟器，或者一个设备型号或 iOS 版本符合任务需要的模拟器。否则，如果在 Claude 执行其他工作期间没有模拟器空闲出来，它会在启动另一个模拟器之前先询问您。

达到限制时进行询问需要 Claude Desktop v18.35363.0 或更高版本。

### 模拟器何时关闭

Claude Code Desktop 会在其启动的模拟器不再使用时将其关闭：

* 当您退出应用时
* 当您归档所有附加了该模拟器的会话时
* 在您从窗格中分离设备后 10 分钟
* 在大约 60 分钟未使用之后，且 Claude 在所有本地会话中都处于空闲状态时。使用包括有窗格在屏幕上显示该设备。如果已附加的设备数量达到您的 Mac 每 8 GB 内存一个，那么除最近使用的设备外，其余设备都可能在大约 10 分钟未使用后关闭。需要 Claude Desktop v19.9903.0 或更高版本。

如果在上述任一时刻 Device Hub 或 Apple 的 Simulator 应用正在运行，Claude Code Desktop 会让其启动的设备继续运行。如果当时只有 Device Hub 在运行，且 Claude Code Desktop 仍处于打开状态，这些设备会在 Device Hub 退出后关闭。如果当时 Apple 的 Simulator 应用正在运行，或者您在 Device Hub 退出之前退出了 Claude Code Desktop，Claude Code Desktop 不会关闭这些设备。

在 Claude Code Desktop 外启动的设备，例如在 Apple 的 Simulator 应用或 Device Hub 中启动的设备，不会被自动关闭。要立即关闭附加的设备，请点击窗格顶部的设备名称，然后选择 **Shut down** 项，例如 **Shut down iPhone 17**。

## 授予 Claude 对设备的访问权限

Claude 在控制设备之前会征求您的同意，而构建或启动应用、在设备上打开 URL 则遵循您会话的权限模式。要完全移除 Claude 的访问权限，请[关闭模拟器访问](#turn-off-simulator-access)。

当您授予 Claude 对设备的访问权限时，Claude 可以接收该设备的屏幕截图和应用调试数据，例如其屏幕上各元素的文本。

### 第一次允许设备

Claude 第一次使用模拟器时，桌面应用会要求您允许它。同意涵盖控制该设备和对其进行屏幕截图。Claude 对设备的屏幕截图会被发送到 Anthropic，并根据您的正常对话保留设置进行保留，因此请不要在 Claude 使用的设备上登录真实账户。

在您允许设备后，Claude 对其执行的操作（例如点击、输入和拍摄屏幕截图）无需提示即可运行，但启动应用需要按照您的[权限模式](#actions-that-follow-your-permission-mode)的要求进行批准。

### 在不授予 Claude 访问权限的情况下使用设备

要自己使用设备而不授予 Claude 访问权限，请在模拟器窗格中单击 **Attach simulator**。在打开的权限屏幕上，下一步取决于您看到的按钮：

* 如果您看到 **Always allow** 按钮，请单击其旁边的 **Cancel**。
* 如果您看到 **Continue** 按钮，请单击它，然后在随后出现的对话框中单击 **Cancel**。

设备会连接并可用于您自己的点击，而 Claude 的访问保持关闭。之后，要授予 Claude 访问权限，请在窗格中单击 **Let Claude use it**。

### 遵循你的权限模式的操作

除非[严格沙箱模式阻止了这些操作](#test-your-app-with-strict-sandbox-mode-on)，否则即使在您允许设备之后，以下三个操作仍遵循您会话的[权限模式](https://code.claude.com/docs/zh-CN/permissions.md#permission-modes)：

* 在设备上打开 URL，例如测试深层链接或在设备的 Safari 中加载页面，因为 URL 可以将数据从设备中携带出去。
* 构建应用，因为 `xcodebuild` 在你的 Mac 上运行你的项目的构建脚本。检查已在进行的构建不会提示。
* 安装和启动应用，因为 Claude 可以运行它指定的任何应用，而不仅仅是您正在构建的应用。

### 在启用严格沙箱模式的情况下测试应用

如果在您的[用户、项目或本地设置](https://code.claude.com/docs/zh-CN/settings.md#find-or-create-your-settings-files)中启用了 [Bash 沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)和[严格沙箱模式](https://code.claude.com/docs/zh-CN/sandbox-setup.md#turn-off-the-retry-with-strict-sandbox-mode)，Claude 的模拟器工具会拒绝执行[构建、运行和打开 URL 操作](#actions-that-follow-your-permission-mode)。这些操作之所以被阻止，是因为它们会在沙箱之外的 Mac 上运行。

要在启用严格沙箱模式的情况下继续测试，请从 Xcode 在模拟器上运行您的应用，然后让 Claude 在该模拟器上点击、输入和拍摄屏幕截图。

要让 Claude 构建和运行您的应用，请关闭严格沙箱模式，这也会允许 Claude [在沙箱之外重试 shell 命令](https://code.claude.com/docs/zh-CN/sandbox-setup.md#the-unsandboxed-retry-escape-hatch)：

1. 在桌面应用中，打开 **Settings > Code** 或 **Settings > Claude Code**（以您看到的为准），然后关闭 **Strict sandbox mode** 开关。关闭该开关时，您更改的是用户设置，该设置适用于您的所有项目。
2. 在仍设置了 `"allowUnsandboxedCommands": false` 的任何用户、项目或本地设置文件中，从 `sandbox` 对象中移除该项。如果您将该修改提交到 `.claude/settings.json`，它也会应用于您的团队成员。

### 关闭模拟器访问

要移除 Claude 的模拟器工具，请在桌面应用的设置中关闭模拟器访问。

如果模拟器窗格显示“Claude's iOS Simulator tools are turned off by your organization.”，说明您的组织设置了以下设置之一：

* 如果您的组织要求使用[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)，则在 Claude Desktop v5.1231.0 或更高版本上，Claude 的模拟器工具处于关闭状态。当管理员在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中将 `sandbox.enabled` 设置为 `true` 并将 `sandbox.allowUnsandboxedCommands` 设置为 `false` 时，即要求使用沙箱。您仍然可以自己在模拟器窗格中点击。
* 如果您的组织在 Mac 上设置了 Claude Desktop 的 [`allowedWorkspaceFolders`](https://claude.com/docs/third-party/claude-desktop/configuration#allowedworkspacefolders) 策略，则在 Claude Desktop v5.1231.0 或更高版本上，Claude 的模拟器工具处于关闭状态。
* `disableMobileSimulatorTools` [托管设置](https://code.claude.com/docs/zh-CN/desktop.md#managed-settings)阻止 Claude 的模拟器工具。模拟器窗格仍可用于你自己的点击，该设置无法从应用内覆盖。

要重新启用这些工具，请让您的管理员移除沙箱要求、`allowedWorkspaceFolders` 或 `disableMobileSimulatorTools` 中您的组织所设置的那一项。如果您是管理员并且要求使用沙箱，您也可以改为[在要求沙箱的情况下保持模拟器工具开启](#keep-simulator-tools-on-with-a-required-sandbox)。

如果窗格显示“The simulator isn't available while the full VM sandbox is required.”，说明您的组织设置了 `requireCoworkFullVmSandbox` 策略键。在您的管理员移除该键之前，该键会禁用模拟器窗格和 Claude 的模拟器工具。

### 在要求沙箱的情况下保持模拟器工具开启

如果您在托管设置中要求使用沙箱，则在 Claude Desktop v5.1231.0 或更高版本上，Claude 的 iOS Simulator 工具处于关闭状态。要在继续要求沙箱的同时重新启用它们，请在托管设置中将 [`allowMobileSimulatorToolsOutsideSandbox`](https://code.claude.com/docs/zh-CN/settings-reference#allowmobilesimulatortoolsoutsidesandbox) 设置为 `true`。

> [!WARNING]
>
> 当您将 `allowMobileSimulatorToolsOutsideSandbox` 设置为 `true` 时，Claude 通过模拟器工具运行的构建脚本和应用会在沙箱之外的 Mac 上运行。

在您要求沙箱的每个位置添加该键，这些位置可以是服务器托管设置、Mac，或两者兼有：

* **[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)**：如果您在此处将 `sandbox.enabled` 设置为 `true` 并将 `sandbox.allowUnsandboxedCommands` 设置为 `false`，请添加该键。
* **Mac**：如果您在 Mac 的 [MDM 配置文件或托管设置文件](https://code.claude.com/docs/zh-CN/managed-settings.md#where-each-mechanism-stores-the-policy)中将 `sandbox.enabled` 设置为 `true` 并将 `sandbox.allowUnsandboxedCommands` 设置为 `false`，请添加该键。如果 `com.anthropic.claudecode` MDM 配置文件[设置了任何策略键](https://code.claude.com/docs/zh-CN/managed-settings.md#how-claude-code-combines-managed-sources)，请将该键添加到该配置文件中。否则，请将其添加到托管设置文件中。

如果您将 `disableMobileSimulatorTools` 设置为 `true`，或在 Mac 上设置了 `allowedWorkspaceFolders`，请移除您所设置的那一项：只要其中任一项处于设置状态，即使设置了 `allowMobileSimulatorToolsOutsideSandbox`，这些工具也会保持关闭。

以下 `managed-settings.json` 保留了沙箱要求，并重新启用 Claude 的模拟器工具：

```json managed-settings.json theme={null}
{
  "sandbox": {
    "enabled": true,
    "allowUnsandboxedCommands": false
  },
  "allowMobileSimulatorToolsOutsideSandbox": true
}
```

在每台 Mac 上，让用户退出并重新打开 Claude Desktop，以便其重新加载托管设置。

要确认更改，请让开发人员打开模拟器窗格，并要求 Claude 构建并运行其应用。

如果重启后窗格仍显示“Claude's iOS Simulator tools are turned off by your organization.”，请检查是否存在配置错误，例如：

* 您在服务器托管设置和 Mac 上都要求使用沙箱，但只在其中一处设置了该键。请在两处都添加该键。
* 您在托管设置文件中设置了该键，但该 Mac 的 MDM 配置文件设置了某个策略键。请将该键移到该配置文件中。
* 您将该键设置为字符串 `"true"`。请使用布尔值 `true`。

## 在 iPhone Duo 上测试您的应用

您可以在模拟器窗格中使用 iPhone Duo 模拟器测试应用，并将设备折叠为其各个姿态：合上、半开和展开。要在该设备上测试，您需要：

* Claude Desktop v4.29.0 或更高版本，该版本比模拟器窗格本身所需的 v1.24012.0 更新。要进行更新，请打开 **Claude > Check for Updates…**，然后重启应用。
* Xcode 27.1 或更高版本及其 iOS 模拟器运行时，其中包含 iPhone Duo 模拟器。对于 Xcode 27.1，该运行时为 iOS 27.1。如果缺少该运行时，请[从 Xcode 的 Components 设置中下载](https://developer.apple.com/documentation/xcode/downloading-and-installing-additional-xcode-components)。如果您安装了多个 Xcode，请[选择 Xcode 27.1 或更高版本](#choose-which-xcode-the-simulator-pane-uses)。

要在窗格中打开 iPhone Duo，请在请求中指明该设备，或[自行将窗格切换到该设备](#control-the-simulator-yourself)。如果设备列表中尚未包含 iPhone Duo，请选择该列表末尾的 **Add simulator…**，然后选择 iPhone Duo 设备类型。

例如，要让 Claude 在每种姿态下检查应用的某个屏幕：

```text theme={null}
Run the app on the iPhone Duo simulator and check the settings screen closed, half open, and open.
```

### 折叠 iPhone Duo

* **自行折叠**：点击旋转按钮旁边的三个姿态按钮之一。将指针悬停在按钮上可查看其名称：**Closed**、**Half open** 或 **Open**。如需介于这些姿态之间的角度，请将指针移到姿态按钮上，然后拖动其上方出现的滑块。
* **让 Claude 折叠**：请求三种姿态之一，或请求 1 到 179 度之间的半开铰链角度。

### 当 Claude 询问是否导出 Xcode Agent skill 时

在 iPhone Duo 上进行布局检查之前，Claude 可能会询问是否将 Xcode 的 Agent skill 导出到您的[个人 skill 文件夹](https://code.claude.com/docs/zh-CN/skills.md#where-skills-live)。这些 skill 随 Xcode 提供，用于指导编码 Agent；一旦它们位于该文件夹中，Claude Code 也会在您的其他项目中加载它们。其中包括一个用于让应用布局适配 iPhone Duo 的 skill。

## 测试 tvOS 或 visionOS 应用

您可以在模拟器窗格中，在 Apple TV 模拟器上测试 tvOS 应用，或在 Apple Vision Pro 模拟器上测试 visionOS 应用。除了该窗格的[要求](#requirements)之外，还需要满足以下条件：

* Claude Desktop v18.35363.0 或更高版本。如果看到以 `isn’t supported. Use an iPhone or iPad simulator instead.` 结尾的错误，请打开 **Claude > Check for Updates…** 进行更新，然后重启 Claude Desktop。
* 适用于 Apple TV 的 tvOS 模拟器运行时，或适用于 Apple Vision Pro 的 visionOS 模拟器运行时。如果缺少该运行时，请[从 Xcode 的 Components 设置中下载](https://developer.apple.com/documentation/xcode/downloading-and-installing-additional-xcode-components)。
* 一个 Apple TV 或 Apple Vision Pro 模拟器。如果没有，请在 Xcode 27 上[通过 Device Hub 创建](https://developer.apple.com/documentation/xcode/managing-your-simulated-and-physical-devices-in-device-hub)，或在 Xcode 26 及更早版本上通过 **Window > Devices and Simulators** 创建。通过窗格设备列表中的 **Add simulator…** 项，只能创建 iOS 模拟器。

要在窗格中打开 Apple TV 或 Apple Vision Pro 模拟器，请在要求 Claude 运行您的应用时告诉它使用哪个模拟器。

例如，以下提示词要求 Claude 构建一个 tvOS 应用并在 Apple TV 模拟器上检查它：

```text theme={null}
构建应用，在 Apple TV 模拟器上运行它，并检查设置界面。
```

您还可以[使用窗格的控件](#control-the-simulator-yourself)切换到 Apple TV 或 Apple Vision Pro 模拟器、保存其屏幕截图和录屏，以及将其分离。

### 控制 Apple TV

要在 Apple TV 模拟器上控制您的 tvOS 应用，请点击模拟器窗格中电视屏幕旁边遥控器上的按钮。要使用键盘，请先点击电视屏幕。按方向键移动，按 **Return** 选择，按 **Esc** 返回。选中文本字段后直接键入即可输入文本。

要测试轻扫和长按手势，请使用实体 Apple TV。

### 控制 Apple Vision Pro

要在 Apple Vision Pro 模拟器上使用您的 visionOS 应用，请在模拟器窗格中点击模拟器屏幕以执行轻点操作，并通过键入来输入文本。点击并按住可执行捏合并按住操作，拖动可执行捏合并拖动操作。要打开主视图，请点击屏幕下方的 **Home**。要测试双手缩放，请让 Claude 进行缩放。

要环顾四周或在模拟房间中移动，请点击模拟器屏幕旁边 **Look** 或 **Move** 方向板上的箭头，或使用鼠标或键盘：

| 操作 | 鼠标 | 键盘（需先点击屏幕） |
| :- | :- | :- |
| 环顾四周 | 在屏幕上右键拖动或按住 **Control** 拖动 | **Option** 加方向键 |
| 向前、向后或侧向移动 | 在屏幕上滚动 | **Option+Shift** 加方向键 |

要返回初始视图，请点击 **Look** 和 **Move** 方向板之间的 **Reset view** 箭头。

Claude 可以在您的应用中轻点和键入，但无法环顾四周或在房间中移动。如果应用窗口不在视野内，请环顾或移动直到看到它，然后再让 Claude 检查应用。

## 限制

Claude 仅驱动模拟设备，无法控制物理 iPhone 或 iPad。要在其上测试，从 Xcode 自己在其上运行应用，然后描述你看到的内容或将屏幕截图附加到对话中供 Claude 使用。

## 故障排除

### 当 Claude 运行应用时模拟器窗格不打开

Claude 可能没有识别出你想要运行或测试应用，或者模拟器工具可能缺失。检查以下内容：

* 明确说明目标，例如"在 iOS Simulator 中运行应用并点击浏览注册流程"。
* 确认 Xcode 和 iOS 模拟器已安装，并且你的 Xcode 版本符合[要求](#requirements)。
* 如果你的组织管理 Claude Code，[模拟器工具可能被策略禁用](#turn-off-simulator-access)。
* 如果您在启用了 HIPAA 配置的 Enterprise 组织中，或者您使用的是[第三方提供商](https://code.claude.com/docs/zh-CN/third-party-integrations.md)，模拟器窗格对您不可用。
* 模拟器窗格需要 Claude Desktop v1.24012.0 或更高版本。打开 **Claude > Check for Updates…**，然后重启应用。

### 模拟器窗格显示未找到模拟器

Xcode 已安装但没有 iOS 模拟器可列出。模拟器窗格显示要遵循的设置步骤，并在每个步骤完成时检查它们。要手动安装缺失的部分，从 Xcode 的设置中下载 iOS 模拟器运行时，或运行 `xcodebuild -downloadPlatform iOS`。

## 另请参阅

* [Desktop 中的计算机使用](https://code.claude.com/docs/zh-CN/desktop.md#let-claude-use-your-computer)：没有专用窗格的应用的屏幕控制
* [CLI 中的计算机使用](https://code.claude.com/docs/zh-CN/computer-use.md)：CLI 如何访问 iOS Simulator
* [在独立的 worktree 中运行会话](https://code.claude.com/docs/zh-CN/desktop.md#run-a-session-in-its-own-worktree)：会话如何隔离更改
* [开始使用 Claude Code Desktop](https://code.claude.com/docs/zh-CN/desktop-quickstart.md)
