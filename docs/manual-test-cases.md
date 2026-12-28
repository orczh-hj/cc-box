# 手动测试条目

自动化测试无法覆盖的 UI 交互与端到端测试。按功能模块分类。

---

## i18n 多语言支持

### I18n_LanguageSwitch_001 — 设置中切换语言立即生效

**目标**：验证在设置 > 外观中切换语言后，所有 UI 文本立即更新

**前置条件**：应用已启动，语言为 English

**操作步骤**：
1. 打开 Settings（`Ctrl+,` 或点击图标栏齿轮图标）
2. 在 Appearance 区域找到 Language 选项
3. 点击「中文」卡片

**预期结果**：
- 设置导航标签立即变为中文：外观、启动、接口、快捷键、更新、关于
- 页面标题「Appearance」变为「外观」
- Font Size 标签变为「字体大小」
- Theme 标签变为「主题」
- Light/Dark 标签变为「浅色」/「深色」
- Language 标签变为「语言」

### I18n_LanguageSwitch_002 — 切换到英文后各页面文本正确

**目标**：切换到英文后，验证所有主要页面的文本都为英文

**前置条件**：语言已切换为中文

**操作步骤**：
1. 在设置中切换回「English」
2. 依次点击设置导航中的每个 section（Appearance、Startup、Providers、Shortcuts、Update、About）
3. 关闭设置，查看图标栏 tooltip
4. 打开项目，查看侧边栏面板（Sessions、Skills、Agents、MCP Servers、Plugins）

**预期结果**：
- 所有页面标题、描述、按钮文本为英文
- 无残留中文字符
- 图标栏 tooltip 为英文

### I18n_LanguageSwitch_003 — 切换到中文后各页面文本正确

**目标**：切换到中文后，验证所有主要页面的文本都为中文

**前置条件**：应用已启动

**操作步骤**：
1. 设置 > 外观中切换为「中文」
2. 依次点击设置导航中的每个 section
3. 关闭设置，查看图标栏 tooltip
4. 打开侧边栏面板
5. 查看 Provider 设置中的按钮和对话框

**预期结果**：
- 所有页面标题、描述、按钮文本为中文
- Provider 卡片的按钮：使用、编辑、测试、删除 为中文
- 删除确认对话框为中文
- 技术术语（Claude Code、MCP、Provider 等）保持英文

### I18n_LanguageSwitch_004 — 重启后语言设置保持

**目标**：切换语言后重启应用，语言设置持久化

**前置条件**：应用已启动

**操作步骤**：
1. 设置 > 外观中切换为「中文」
2. 关闭并重新启动应用
3. 打开设置查看语言选项

**预期结果**：
- 重启后 UI 文本全部为中文
- 语言选择器中「中文」卡片为选中状态
- `~/.cc-box/config.json` 中 `language` 字段为 `"zh"`

### I18n_LanguageSwitch_005 — 欢迎页和项目选择页文本随语言切换

**目标**：欢迎页和项目选择页的文本也随语言变化

**前置条件**：应用已启动，语言为 English

**操作步骤**：
1. 设置中切换为「中文」
2. 回到欢迎页（关闭所有项目）
3. 查看标题、副标题、按钮文本
4. 打开项目选择页，查看搜索框、按钮、分组标题

**预期结果**：
- 欢迎页标题保持「Claude Code」（品牌名不翻译）
- 副标题变为中文
- 按钮文本变为中文
- 项目选择页搜索框 placeholder 为中文
- 「近期会话」「项目」「启动选项」等标签为中文

### I18n_LanguageSwitch_006 — 环境检查页面文本随语言切换

**目标**：首次安装时的环境检查界面也支持多语言

**前置条件**：删除 Claude CLI 或 Git（或模拟环境检查失败）

**操作步骤**：
1. 设置语言为中文
2. 重启应用触发环境检查

**预期结果**：
- 环境检查标题为中文
- 「自动安装」按钮为中文
- 「重试」按钮为中文
- 安装状态消息为中文

### I18n_KeyboardShortcuts_007 — 快捷键面板文本随语言切换

**目标**：Shortcuts 设置页和快捷键弹窗文本随语言切换

**前置条件**：应用已启动

**操作步骤**：
1. 设置语言为中文
2. 打开设置 > 快捷键页面
3. 按 `Ctrl+Shift+/` 打开快捷键弹窗

**预期结果**：
- 快捷键分组标题为中文（应用快捷键、会话管理等）
- 快捷键描述为中文
- 弹窗标题为中文

---

## 终端退出保留报错现场

### Terminal_ExitRetain_ErrorVisible_001 — CLI 启动失败报错可见（原白屏场景）

**目标**：CLI 启动后立即报错退出（如未配置 Provider），报错原文保留在终端内，不白屏

**前置条件**：全新环境（无 Provider 配置、Claude CLI 未登录），应用已启动且检查通过

**操作步骤**：
1. 打开项目，点击「新会话」
2. 等待 CLI 启动并退出（报 Invalid API key 类错误）
3. 观察终端区域

**预期结果**：
- 终端内可见 CLI 报错原文（不清屏、不白屏）
- Tab 转停止状态，可右键/菜单重启会话

### Terminal_ExitRetain_NormalExit_002 — 正常退出同样保留现场

**目标**：CLI 内 `/exit` 正常退出后终端保留最后画面

**前置条件**：存在一个正常运行、已登录的会话

**操作步骤**：
1. 在会话内输入 `/exit`
2. 观察终端区域
3. 重启该会话（stopped Tab 恢复）

**预期结果**：
- 退出后最后画面保留，无新建空白实例叠加（DOM 不叠加）
- 重启成功恢复会话；关闭 Tab 后终端实例回收

### Terminal_Osc52Copy_CmdC_003 — 终端内选中 + Cmd+C 写入系统剪贴板（OSC 52）

**目标**：Claude CLI 自管选区的场景下，选中文字 + Cmd+C 后系统剪贴板有内容

**前置条件**：会话正常运行（新版 Claude CLI，TUI 自管选区）

**操作步骤**：
1. 在终端输出区用鼠标选中一段文字
2. 按 Cmd+C（Claude 提示 "sent N chars via OSC 52"）
3. 到其他应用（如备忘录）Cmd+V 粘贴

**预期结果**：
- 其他应用能粘贴出选中文字原文（剪贴板真实写入）
- Windows/Linux 对应 Ctrl+C / Ctrl+Shift+C 同样生效

---

## PTY 环境变量注入

环境变量从 PTY 启动时注入进程，不写入 `~/.claude/settings.json`。以下测试验证注入行为、设置面板交互、与 Provider 的兼容性。

### EnvVars_PtyInject_001 — 新建 Claude 终端默认环境变量已注入

**目标**：验证默认的 6 个环境变量在新建 Claude 终端时正确注入

**前置条件**：应用已启动，环境变量为默认值（未修改过）

**操作步骤**：
1. 选择一个项目，新建 Claude 终端
2. 等待终端出现输入提示符
3. 在终端中逐个输入以下命令查看值：
   - `echo $LANG`
   - `echo $LC_ALL`
   - `echo $PYTHONUTF8`
   - `echo $CLAUDE_CODE_SCROLL_SPEED`
   - `echo $PYTHONIOENCODING`
   - `echo $CLAUDE_CODE_NO_FLICKER`

**预期结果**：
- `LANG` → `en_US.UTF-8`
- `LC_ALL` → `en_US.UTF-8`
- `PYTHONUTF8` → `1`
- `CLAUDE_CODE_SCROLL_SPEED` → `5`
- `PYTHONIOENCODING` → `utf-8`
- `CLAUDE_CODE_NO_FLICKER` → `1`

### EnvVars_PtyInject_002 — 新建 Shell 终端环境变量已注入

**目标**：验证环境变量在 Shell 终端（非 Claude）中同样注入

**前置条件**：应用已启动

**操作步骤**：
1. 选择一个项目，新建 Shell 终端（通过终端标题栏的 `+` 按钮下拉选择 Shell）
2. 在终端中输入 `echo $CLAUDE_CODE_NO_FLICKER`
3. 输入 `echo $PYTHONUTF8`

**预期结果**：
- `CLAUDE_CODE_NO_FLICKER` → `1`
- `PYTHONUTF8` → `1`

### EnvVars_SettingsEdit_003 — 设置面板修改值后新终端生效

**目标**：在设置面板修改环境变量的值，新建终端后生效

**前置条件**：应用已启动

**操作步骤**：
1. 打开 Settings → Startup → Environment Variables
2. 将 `PYTHONUTF8` 的值从 `1` 改为 `0`
3. 关闭设置，回到终端
4. 新建一个 Claude 终端
5. 输入 `echo $PYTHONUTF8`

**预期结果**：
- 新终端输出 `0`
- 已运行的终端不受影响（仍为旧值）

### EnvVars_SettingsAddRemove_004 — 设置面板新增/删除环境变量

**目标**：验证新增和删除环境变量后，新终端正确反映变更

**前置条件**：应用已启动

**操作步骤**：
1. 打开 Settings → Startup → Environment Variables
2. 点击 `+` 按钮，添加 `MY_TEST_VAR` = `hello`
3. 关闭设置，新建 Claude 终端
4. 输入 `echo $MY_TEST_VAR`
5. 回到设置，删除 `MY_TEST_VAR` 这一行
6. 再新建一个 Claude 终端
7. 输入 `echo $MY_TEST_VAR`

**预期结果**：
- 第一个新终端输出 `hello`
- 第二个新终端输出空（变量不存在）

### EnvVars_SettingsRename_005 — 设置面板重命名 key

**目标**：验证修改 key 名称后，旧 key 不再注入，新 key 注入

**前置条件**：应用已启动

**操作步骤**：
1. 打开 Settings → Startup → Environment Variables
2. 新增一行 `TEST_OLD_KEY` = `test_value`
3. 关闭设置，新建终端验证 `echo $TEST_OLD_KEY` → `test_value`
4. 回到设置，将 `TEST_OLD_KEY` 的 key 改为 `TEST_NEW_KEY`（点击 key 名编辑）
5. 关闭设置，新建终端
6. 输入 `echo $TEST_OLD_KEY`
7. 输入 `echo $TEST_NEW_KEY`

**预期结果**：
- `TEST_OLD_KEY` 输出空
- `TEST_NEW_KEY` → `test_value`

### EnvVars_NoSettingsJsonWrite_006 — 不写入 ~/.claude/settings.json

**目标**：验证环境变量的修改不再写入 Claude Code 的 settings.json

**前置条件**：应用已启动

**操作步骤**：
1. 先记录 `~/.claude/settings.json` 当前内容（若文件存在）
2. 在 cc-box 设置中修改 `PYTHONUTF8` 为 `0`，新增 `MY_TEST` = `val`
3. 新建终端（触发 PTY 注入）
4. 重新打开 `~/.claude/settings.json` 查看内容
5. 检查 `env` 字段中是否包含 `PYTHONUTF8` 或 `MY_TEST`

**预期结果**：
- `settings.json` 的 `env` 字段中**没有** `PYTHONUTF8` 或 `MY_TEST`（如果 `env` 字段存在的话）
- 如果之前通过旧版 cc-box 写入过这些 key，它们可能仍残留，但本次修改不会更新它们

### EnvVars_ProviderNoConflict_007 — Provider 激活后环境变量仍生效

**目标**：验证激活 Provider 后，cc-box 环境变量注入不受影响

**前置条件**：至少配置了一个 Provider

**操作步骤**：
1. 激活一个 Provider（在 Settings → Providers 中点击「Use」）
2. 新建 Claude 终端
3. 输入 `echo $CLAUDE_CODE_NO_FLICKER`
4. 输入 `echo $PYTHONUTF8`

**预期结果**：
- `CLAUDE_CODE_NO_FLICKER` → `1`
- `PYTHONUTF8` → `1`
- 两者均不受 Provider 激活影响（Provider 写 settings.json，cc-box 注入 PTY 进程，互不干扰）

### EnvVars_PersistAcrossRestart_008 — 重启后环境变量配置保持

**目标**：验证环境变量配置在重启应用后保持不变

**前置条件**：应用已启动

**操作步骤**：
1. 打开 Settings → Startup → Environment Variables
2. 新增 `PERSIST_TEST` = `survived`
3. 关闭应用
4. 重新启动应用
5. 打开 Settings → Startup → Environment Variables，查看列表
6. 新建终端，输入 `echo $PERSIST_TEST`

**预期结果**：
- 设置面板中 `PERSIST_TEST` = `survived` 仍在
- 新终端输出 `survived`
- `~/.cc-box/config.json` 中 `claudeEnvVars` 包含 `PERSIST_TEST`

---

## 应用更新

### Update_OneClick_001 — 一键更新完整流程

**目标**：验证有新版本时，点击"下载并安装"能完成下载→安装→重启

**前置条件**：当前版本低于远程最新版本（可在 tauri.conf.json 中临时降低 version 触发）

**操作步骤**：
1. 启动应用，等待自动检查更新
2. 观察图标栏设置图标是否出现红色角标
3. 点击设置图标，确认自动跳转到"更新"设置页
4. 查看新版本号、release notes 内容
5. 点击「下载并安装」按钮
6. 观察进度条从 0% 推进到 100%
7. 观察状态从"下载中"变为"安装中"
8. 等待应用自动重启

**预期结果**：
- 设置图标右上角出现红色小圆点（脉冲动画）
- 点击设置图标直接跳转到更新 section
- 进度条正常推进，显示百分比和已下载/总大小
- 安装阶段显示脉冲动画文字和"将自动重启"提示
- 应用自动重启后版本号已更新

### Update_ConfirmActivePtys_002 — 有活跃 PTY 时更新确认提示

**目标**：有终端在运行时点击更新，弹出确认对话框

**前置条件**：应用已启动，至少有一个 Claude 终端在运行

**操作步骤**：
1. 打开一个项目，新建 Claude 终端，等待 Claude CLI 启动
2. 设置图标应显示红色更新角标
3. 点击设置图标进入更新页
4. 点击「下载并安装」

**预期结果**：
- 弹出系统确认对话框，内容提示"有正在运行的终端会话，更新将重启应用并关闭所有会话"
- 点击「取消」→ 不执行更新，停留在更新页面
- 再次点击「下载并安装」→ 点击「确定」→ 正常进入下载流程

### Update_ConfirmNoPtys_003 — 无活跃 PTY 时不弹确认

**目标**：没有终端运行时点击更新，直接进入下载流程

**前置条件**：应用已启动，未打开任何项目/终端

**操作步骤**：
1. 在项目选择页（或欢迎页），不打开任何终端
2. 点击设置图标（有红色角标时）进入更新页
3. 点击「下载并安装」

**预期结果**：
- 不弹出任何确认对话框
- 直接进入下载进度界面

### Update_ManualDownload_004 — 手动下载按钮打开 GitHub

**目标**：验证"手动下载"按钮在浏览器中打开正确的 Releases 页面

**前置条件**：应用已启动，检测到有新版本

**操作步骤**：
1. 进入设置 > 更新页
2. 找到「手动下载」按钮
3. 点击该按钮

**预期结果**：
- 系统默认浏览器打开 `https://github.com/orczh-hj/cc-box/releases`
- 页面正常加载，能看到各版本的 Release 列表
- 按钮样式为边框按钮（非主按钮），与"下载并安装"并排

### Update_ErrorRetry_005 — 更新失败后重试

**目标**：验证下载失败时显示错误信息，重试能重新下载

**前置条件**：当前版本低于远程最新版本

**操作步骤**：
1. 进入更新页，点击「下载并安装」
2. 下载过程中断开网络（或模拟网络故障）
3. 等待下载失败
4. 查看错误信息显示
5. 恢复网络，点击「重试」链接

**预期结果**：
- 显示红色错误提示区域，包含具体错误信息
- 出现「重试」链接按钮
- 点击重试后重新开始下载流程（进度归零重新推进）

### Update_UpToDate_006 — 已是最新版本时的反馈

**目标**：验证没有新版本时，检查更新给出正确反馈

**前置条件**：当前版本等于远程最新版本

**操作步骤**：
1. 进入设置 > 更新页
2. 点击「检查更新」按钮

**预期结果**：
- 按钮显示旋转图标 + "检查中..."文字
- 检查完成后显示绿色提示"已是最新版本！"
- 不显示"下载并安装"按钮

### Update_ManualDownloadI18n_007 — 更新页文本随语言切换

**目标**：验证更新页所有文本随语言切换正确变化

**前置条件**：应用已启动，检测到有新版本

**操作步骤**：
1. 设置 > 外观中切换为中文
2. 进入更新页查看所有文本
3. 切换回 English
4. 再次查看更新页

**预期结果**：
- 中文时：软件更新、当前版本、检查更新、版本可用、更新内容、下载并安装、手动下载、已是最新版本
- 英文时：Software Update、Current Version、Check for Updates、is available、What's New、Download & Install、Manual Download、You're up to date!
- 有 PTY 时确认对话框文本也随语言切换

---

## 时间格式显示

### TimeFormat_TimeAgo_001 — 会话列表时间显示正确

**目标**：验证侧边栏会话列表中的相对时间文本正确

**前置条件**：应用已启动，有历史会话

**操作步骤**：
1. 打开一个项目，查看侧边栏会话列表
2. 观察 1 分钟内的会话显示"刚刚"（中文）或"Now"（英文）
3. 观察 5 分钟前的会话显示"5 分钟前"或"5 minutes ago"
4. 观察 2 小时前的会话显示"2 小时前"或"2 hours ago"
5. 观察 3 天前的会话显示"3 天前"或"3 days ago"

**预期结果**：
- 时间文本随当前语言正确显示
- 各时间段使用正确的格式（刚刚/N分钟前/N小时前/N天前）
- 切换语言后时间文本立即更新

---

## 资源管理器右键菜单

### ContextMenu_FolderRightClick_001 — 右键文件夹显示"使用 CC-Box 打开"

**目标**：验证在 Windows 资源管理器中右键文件夹时出现"使用 CC-Box 打开"菜单项

**前置条件**：CC-Box 已通过 NSIS 安装包安装（非 portable/开发模式）

**操作步骤**：
1. 打开 Windows 资源管理器
2. 右键点击任意文件夹

**预期结果**：
- 右键菜单中出现"使用 CC-Box 打开"
- 菜单项左侧显示 CC-Box 图标

### ContextMenu_BackgroundRightClick_002 — 右键空白处显示"在此处打开 CC-Box"

**目标**：验证在文件夹内空白区域右键时出现"在此处打开 CC-Box"菜单项

**前置条件**：CC-Box 已通过 NSIS 安装包安装

**操作步骤**：
1. 打开 Windows 资源管理器
2. 进入一个文件夹（如 `D:\projects`）
3. 在文件列表的空白区域右键

**预期结果**：
- 右键菜单中出现"在此处打开 CC-Box"
- 菜单项左侧显示 CC-Box 图标

### ContextMenu_OpenExistingProject_003 — 右键打开已有项目

**目标**：右键点击一个 CC-Box 中已有缓存的项目文件夹，CC-Box 启动后直接打开该项目

**前置条件**：CC-Box 已安装，`~/.claude/projects/` 中存在该项目的会话记录

**操作步骤**：
1. 确认 CC-Box 未运行
2. 在资源管理器中右键一个之前使用过的项目文件夹
3. 点击"使用 CC-Box 打开"
4. 等待 CC-Box 启动

**预期结果**：
- CC-Box 启动后直接进入终端视图（不显示欢迎页或项目选择页）
- 终端工作目录为右键点击的文件夹
- 侧边栏显示该项目的会话数据

### ContextMenu_OpenNewProject_004 — 右键打开新项目

**目标**：右键点击一个 CC-Box 中没有缓存记录的文件夹，作为新项目打开

**前置条件**：CC-Box 已安装，目标文件夹不在 `~/.claude/projects/` 中

**操作步骤**：
1. 确认 CC-Box 未运行
2. 创建一个新文件夹（如 `D:\test-new-project`）
3. 右键该文件夹，点击"使用 CC-Box 打开"
4. 等待 CC-Box 启动

**预期结果**：
- CC-Box 启动后直接进入终端视图
- 终端工作目录为 `D:\test-new-project`
- Claude CLI 在该目录下启动新会话（不尝试 resume）

### ContextMenu_PathWithSpaces_005 — 路径含空格时正确打开

**目标**：验证路径中包含空格时右键菜单能正确传递目录

**前置条件**：CC-Box 已安装

**操作步骤**：
1. 创建一个名称含空格的文件夹（如 `D:\My Projects\web app`）
2. 右键该文件夹，点击"使用 CC-Box 打开"

**预期结果**：
- CC-Box 启动后工作目录为 `D:\My Projects\web app`
- 路径完整无误，未截断

### ContextMenu_ChinesePath_006 — 中文路径正确打开

**目标**：验证路径中包含中文字符时右键菜单能正确传递目录

**前置条件**：CC-Box 已安装

**操作步骤**：
1. 创建一个中文名称的文件夹（如 `D:\项目\前端开发`）
2. 右键该文件夹，点击"使用 CC-Box 打开"

**预期结果**：
- CC-Box 启动后工作目录为中文路径
- Claude CLI 正常启动，路径无乱码

### ContextMenu_UninstallCleanup_007 — 卸载后右键菜单项消失

**目标**：验证通过 NSIS 卸载 CC-Box 后，右键菜单项被清除

**前置条件**：CC-Box 已安装且右键菜单正常工作

**操作步骤**：
1. 通过系统"设置 > 应用"或卸载程序卸载 CC-Box
2. 在资源管理器中右键文件夹
3. 在文件夹空白区域右键

**预期结果**：
- 右键菜单中不再出现"使用 CC-Box 打开"和"在此处打开 CC-Box"
- 注册表 `HKCU\Software\Classes\Directory\shell\cc-box` 和 `HKCU\Software\Classes\Directory\Background\shell\cc-box` 不存在

### ContextMenu_BackgroundDir_008 — 右键空白处传入当前目录

**目标**：验证右键文件夹空白处时，传入的是当前目录而非空值

**前置条件**：CC-Box 已安装

**操作步骤**：
1. 在资源管理器中进入 `D:\projects\my-app` 目录
2. 在文件列表空白区域右键
3. 点击"在此处打开 CC-Box"

**预期结果**：
- CC-Box 启动后工作目录为 `D:\projects\my-app`
- 不是父目录 `D:\projects`

### ContextMenu_CliDirectInvoke_009 — 命令行直接传入目录路径

**目标**：验证通过命令行直接调用 `cc-box.exe <dir>` 也能正确打开（无需右键菜单）

**前置条件**：CC-Box 已安装，`cc-box.exe` 在 PATH 中或使用完整路径

**操作步骤**：
1. 打开命令提示符或 PowerShell
2. 执行 `"C:\Program Files\CC-Box\cc-box.exe" "D:\projects\test"`

**预期结果**：
- CC-Box 启动后工作目录为 `D:\projects\test`
- 行为与右键菜单打开一致

---

## Claude CLI 更新与安装

### ClaudeCli_VersionDetect_WinNpm_001 — Windows npm 安装的 claude 版本检测

**目标**：验证通过 npm 全局安装的 claude（`.cmd` 文件）能被正确检测到版本号

**前置条件**：Windows 系统，claude 通过 `npm install -g @anthropic-ai/claude-code` 安装

**操作步骤**：
1. 启动 CC-Box，确认启动检查通过（显示 Claude CLI ✓）
2. 进入设置 > 更新页
3. 点击 Claude CLI 区域的「检查更新」按钮

**预期结果**：
- 版本号区域显示 `vX.Y.Z`（而非"未安装"）
- 检查结果正确显示是否有更新可用

### ClaudeCli_OssNoProxy_001 — 系统代理残留时 OSS 请求仍直连

**目标**：验证代理工具退出后系统代理设置残留指向已死端口时，OSS 请求（版本列表/检查更新/下载）不受影响（OSS 经出站网关默认先直连，见 docs/network.md）

**前置条件**：Windows 系统；开启 Clash Verge 等代理工具后将其退出（注册表 `ProxyServer` 残留 `127.0.0.1:33210`，`ProxyEnable` 可能为 1）；无法自动化（依赖真实系统代理状态）

**操作步骤**：
1. 代理工具退出后，启动 CC-Box（或用已运行的实例）
2. 进入设置 > 更新页，点击 Claude CLI「检查更新」
3. 打开历史版本列表（加载 versions.json）
4. 任选一个历史版本下载

**预期结果**：
- 步骤 2/3 均成功，不出现「加载版本列表失败: ... unexpected EOF during handshake」
- 步骤 4 下载进度正常推进并完成
- 反证：修复前以上请求走系统代理（死端口）直接握手失败

### ClaudeCli_Startup_WinNpm_002 — Windows npm 安装的 claude 能在 CC-Box 终端启动

**目标**：验证 npm 全局安装的 claude（`%APPDATA%\npm\claude.cmd`）通过 git bash 调用时能正确进入 Claude 提示符，而不会被 PATH/PATHEXT 影响

**前置条件**：Windows 系统，claude 通过 `npm install -g @anthropic-ai/claude-code` 安装，`where claude` 返回结果包含 `.cmd` 文件，CC-Box 启动检查通过

**操作步骤**：
1. 启动 CC-Box
2. 在欢迎页点击「选择项目目录」，选择一个项目
3. 等待默认新建的 Claude 会话初始化
4. 观察终端输出，等待 Claude 提示符出现

**预期结果**：
- 终端不报「command not found」或类似错误
- 显示 Claude Code 版本号横幅与提示符（`>`）
- 可以输入消息并收到回复

### ClaudeCli_CustomPath_003 — 失败 overlay 中输入自定义路径后通过检查

**目标**：验证启动检查失败时，在 overlay 中粘贴已有 claude.exe 路径后能保存并立即通过检查

**前置条件**：把已有 claude.exe 移到非 PATH 路径（如 `D:\tools\claude.exe`），或保留它但不让 `where claude` 命中（如临时重命名 PATH 中的 claude → `claude_bak`）

**操作步骤**：
1. 启动 CC-Box，确认启动检查显示 Claude CLI ✗
2. 在 Claude CLI 失败项下的输入框中粘贴 `D:\tools\claude.exe`
3. 点击「保存并重试」按钮

**预期结果**：
- 输入框被清空
- 启动检查立即重新执行
- Claude CLI 变为 ✓，路径显示为 `D:\tools\claude.exe`
- overlay 关闭，进入欢迎页

### ClaudeCli_AutoInstallCancel_004 — Auto Install 取消按钮立即生效

**目标**：验证 Auto Install 过程中点击「取消」能立即停止下载并清理半成品文件

**前置条件**：删除 `~/.local/bin/claude.exe`（或 `claude`），让启动检查失败；网络需要稍慢以便有取消时机

**操作步骤**：
1. 启动 CC-Box，确认启动检查显示 Claude CLI ✗
2. 点击「自动安装」
3. 等下载进度走到 30%~70% 之间时，点击「取消」按钮

**预期结果**：
- 进度条立即停止增长，状态变为「已取消」（灰色）
- 任务条下方显示"已取消"消息
- `~/.local/bin/` 目录下没有半成品 `claude.exe` 或临时文件
- 「自动安装」按钮重新可点

### ClaudeCli_AutoInstallError_005 — Auto Install 失败显示具体错误

**目标**：验证 Auto Install 失败时显示具体错误原因（网络/HTTP/磁盘）而非通用 installFailed 文案

**前置条件**：断网或配置不可达的 OSS（如修改 hosts 把 `cc-box.oss-cn-beijing.aliyuncs.com` 指向 127.0.0.1）

**操作步骤**：
1. 启动 CC-Box，确认启动检查显示 Claude CLI ✗
2. 点击「自动安装」
3. 等待失败

**预期结果**：
- 状态显示「失败」（红色）
- 任务条下方显示具体错误，如「请求失败：...」「HTTP 错误：502」等
- 控制台同步打印错误堆栈

### ClaudeCli_AutoInstallGitCredHelper_006 — Git 便携版安装后凭据助手为 GCM

**目标**：验证 CC-Box 自动安装的 Git 便携版不再保留包内默认的 `helper-selector`（后台执行 git 需要凭据时弹窗挂死 120s 的根因）

**前置条件**：Windows；删除 `%LOCALAPPDATA%\PortableGit`（或在未装 Git 的机器上），让启动检查显示 Git Bash ✗

**操作步骤**：
1. 启动 CC-Box，点击「自动安装」，等 Git 便携版安装完成
2. 在终端执行 `"%LOCALAPPDATA%\PortableGit\mingw64\bin\git.exe" config --system --get-all credential.helper`
3. 在终端执行 `git ls-remote https://gitee.com/orczh/ccbox-market.git`

**预期结果**：
- 步骤 2 输出一个值，形如 `!"C:/Users/<用户名>/AppData/Local/PortableGit/mingw64/bin/git-credential-manager.exe"`，不是 `helper-selector`
- 步骤 3 不弹出「CredentialHelperSelector」选择框（若服务器要求登录，弹出的应是 GCM 的登录窗）
- 日志（`~/.cc-box/logs/{date}.log`）中没有 `Failed to set credential.helper`
- 反证：修复前步骤 2 输出 `helper-selector`

### ClaudeCli_VersionDetect_MacArm_002 — macOS ARM 版本检测

**目标**：验证 Apple Silicon Mac 上 claude 版本能被正确检测

**前置条件**：macOS Apple Silicon，claude 通过任意方式安装

**操作步骤**：
1. 启动 CC-Box
2. 进入设置 > 更新页
3. 点击 Claude CLI 区域的「检查更新」按钮

**预期结果**：
- 版本号区域显示 `vX.Y.Z`
- 不显示"未安装"

### ClaudeCli_InstallPlatform_MacArm_003 — macOS ARM 下载正确架构

**目标**：验证 Apple Silicon Mac 下载安装 `darwin-arm64` 二进制文件

**前置条件**：macOS Apple Silicon，有新版本可用

**操作步骤**：
1. 进入设置 > 更新页
2. 点击 Claude CLI 的「下载并安装」
3. 等待安装完成
4. 在终端执行 `file ~/.local/bin/claude`

**预期结果**：
- 下载进度正常推进
- 安装完成后版本号更新
- `file` 命令输出包含 `arm64` 或 `Mach-O 64-bit executable arm64`
- 无 "Platform xxx not supported" 错误

### ClaudeCli_InstallPlatform_MacIntel_004 — macOS Intel 下载正确架构

**目标**：验证 Intel Mac 下载安装 `darwin-x64` 二进制文件

**前置条件**：macOS Intel

**操作步骤**：
1. 进入设置 > 更新页
2. 点击 Claude CLI 的「下载并安装」
3. 等待安装完成
4. 在终端执行 `file ~/.local/bin/claude`

**预期结果**：
- 下载 `darwin-x64` 二进制文件
- `file` 命令输出包含 `x86_64`

### ClaudeCli_InstallPlatform_LinuxArm64_005 — Linux ARM64 下载正确架构

**目标**：验证 ARM64 Linux 桌面下载安装 `linux-arm64` 二进制文件

**前置条件**：Linux ARM64 桌面环境

**操作步骤**：
1. 启动 CC-Box（从桌面环境启动，非终端）
2. 进入设置 > 更新页
3. 点击「下载并安装」
4. 在终端执行 `file ~/.local/bin/claude`

**预期结果**：
- 下载 `linux-arm64` 二进制文件（不是 `linux-x64`）
- `file` 命令输出包含 `aarch64`

### ClaudeCli_PathPriority_Windows_006 — Windows 安装后 PATH 优先级最高

**目标**：验证安装完成后 `~/.local/bin` 在 PATH 最前面，优先于其他 claude

**前置条件**：Windows 系统，PATH 中已有其他 claude（如 npm 全局安装的）

**操作步骤**：
1. 进入设置 > 更新页，安装或更新 Claude CLI
2. 安装完成后，打开 cmd 执行 `where claude`
3. 观察 `claude.exe` 出现的顺序

**预期结果**：
- `%USERPROFILE%\.local\bin\claude.exe` 排在第一位
- 用户 PATH 环境变量中 `~/.local/bin` 位于最前面

### ClaudeCli_PathPriority_Mac_007 — macOS 安装后 PATH 持久化

**目标**：验证安装完成后 `~/.local/bin` 被持久写入 shell 配置

**前置条件**：macOS，默认 shell 为 zsh

**操作步骤**：
1. 进入设置 > 更新页，安装或更新 Claude CLI
2. 检查 `~/.zshenv` 文件内容
3. 打开新终端窗口，执行 `which claude`
4. 重启 CC-Box，确认启动检查仍通过

**预期结果**：
- `~/.zshenv` 中包含 `export PATH="$HOME/.local/bin:$PATH"`
- 新终端中 `which claude` 返回 `/Users/xxx/.local/bin/claude`
- 重启后启动检查通过

### ClaudeCli_PathPriority_Linux_008 — Linux 安装后 PATH 持久化

**目标**：验证安装完成后 `~/.local/bin` 被持久写入 shell 配置

**前置条件**：Linux，默认 shell 为 bash

**操作步骤**：
1. 进入设置 > 更新页，安装或更新 Claude CLI
2. 检查 `~/.bashrc` 文件内容
3. 打开新终端窗口，执行 `which claude`
4. 重启 CC-Box，确认启动检查仍通过

**预期结果**：
- `~/.bashrc` 中包含 `export PATH="$HOME/.local/bin:$PATH"`
- 新终端中 `which claude` 返回 `/home/xxx/.local/bin/claude`
- 重启后启动检查通过

### ClaudeCli_ReinstallPathPriority_009 — 重复安装后 PATH 不重复

**目标**：验证多次安装/更新后 PATH 中不会出现重复条目

**前置条件**：已安装 Claude CLI

**操作步骤**：
1. 进入设置 > 更新页，点击安装/更新
2. 安装完成后，再次点击安装/更新
3. 检查用户 PATH（Windows: 用户环境变量；macOS: `~/.zshenv`）

**预期结果**：
- PATH 中只有一条 `~/.local/bin` 相关条目
- 该条目在 PATH 最前面

---

## Claude CLI 历史版本切换

### Claude_Version_StartupNoHttp_001 — 启动检查零 HTTP 请求

**目标**：验证启动应用时不再调用 OSS `deps/claude/latest.json`，只读本地 Claude 版本号

**前置条件**：本机已安装 Claude CLI（任意版本）

**操作步骤**：
1. 启动 Fiddler/Wireshark 等抓包工具，过滤 `cc-box.oss-cn-beijing.aliyuncs.com`
2. 断网或保持抓包监听，启动 CC-Box
3. 等待应用完全启动（进入项目选择页或终端页）

**预期结果**：
- 应用启动速度与有网环境一致（不再等待 Claude latest.json 响应）
- 抓包记录中没有对 `deps/claude/latest.json` 的请求
- 抓包记录中仍可能有对 `cc-box/latest.json` 的请求（CC-Box 自身更新检查，保留）

### Claude_Version_StartupLocalVersion_002 — 启动显示本地 Claude 版本

**目标**：验证启动后进入设置 > 更新，Claude CLI 卡片显示本地实际版本号

**前置条件**：本机已安装 Claude CLI（如 `claude --version` 输出 `1.0.33`）

**操作步骤**：
1. 启动 CC-Box
2. 打开 Settings → Update section
3. 查看 Claude CLI 卡片顶部

**预期结果**：
- 卡片顶部显示 `Claude CLI` 与 `v1.0.33`（或当前实际版本）
- 未触发任何加载状态（直接显示版本号）

### Claude_Version_NotInstalled_003 — 未安装时显示「未安装」

**目标**：本机未装 Claude 时，启动后 Claude CLI 卡片显示「未安装」且版本列表正常加载

**前置条件**：本机 PATH 中无 `claude` 命令

**操作步骤**：
1. 启动 CC-Box
2. 打开 Settings → Update section

**预期结果**：
- Claude CLI 卡片顶部显示「未安装」
- 下方历史版本列表正常加载，可下载任意版本
- 不会有「已安装」徽标显示

### Claude_Version_List_004 — 历史版本列表正确展示

**目标**：验证 Claude CLI 卡片能从 OSS 拉取并展示所有历史版本

**前置条件**：能访问 `https://cc-box.oss-cn-beijing.aliyuncs.com/deps/claude/versions.json`

**操作步骤**：
1. 启动 CC-Box，进入 Settings → Update section
2. 等待 Claude CLI 卡片的版本列表加载完成

**预期结果**：
- 列表头部显示「历史版本」标题与版本计数（如「共 N 个版本，最新 v1.0.17」）
- 每行显示版本号、发布日期
- 当前已安装版本行右侧有绿色「已安装」徽标
- 最新版本行右侧有蓝色「最新」徽标
- 列表按版本号降序排列（1.0.17 → 1.0.16 → ...）

### Claude_Version_Refresh_005 — 手动刷新版本列表

**目标**：点击「刷新版本列表」按钮强制重新拉取

**前置条件**：版本列表已加载

**操作步骤**：
1. 点击 Claude CLI 卡片右上角「刷新版本列表」按钮

**预期结果**：
- 按钮显示旋转图标 + 「检查中...」文字
- 列表短暂闪烁后重新加载
- 5 分钟内重复点击会触发实际 HTTP 请求（缓存被强制跳过）

### Claude_Version_Download_006 — 下载历史版本到本地

**目标**：选择某个历史版本下载并自动安装，验证整个流程

**前置条件**：版本列表已加载，有可下载的版本；本机当前未运行 Claude CLI（即所有终端会话已关闭）

**操作步骤**：
1. 选择一个版本（如 v2.1.170），点击右侧「安装」按钮
2. 观察行内进度条
3. 等待下载完成 → 自动进入安装

**预期结果**：
- 按钮变为行内进度条 + 取消按钮，显示百分比
- 进度从 0% 推进到 100%
- 下载完成后短暂显示「正在安装 v2.1.170...」
- 安装完成后按钮变为「在文件夹中显示」
- 卡片顶部「使用中」徽标移到 v2.1.170 这一行
- 用户下载目录中存在 `claude-2.1.170.exe`（Windows）或 `claude-2.1.170`（Unix）
- 文件大小与 OSS 上对应版本一致

### Claude_Version_PlatformMissing_007 — 平台不支持时禁用下载

**目标**：当某版本缺失当前平台产物时，禁用下载按钮并显示提示

**前置条件**：手动改 OSS versions.json，删除某版本的 `win32-x64` 平台条目（仅测试时）

**操作步骤**：
1. 刷新版本列表
2. 查看被改动的版本行

**预期结果**：
- 该版本行的下载按钮变为「当前平台不支持此版本」灰色文字
- 鼠标悬停显示 tooltip
- 其他版本行不受影响

### Claude_Version_VersionsJsonMissing_008 — versions.json 不存在时降级

**目标**：OSS 上 versions.json 被删除时，UI 不崩溃且显示明确提示

**前置条件**：手动删除 OSS `deps/claude/versions.json`（仅测试时）

**操作步骤**：
1. 启动 CC-Box，进入 Update section

**预期结果**：
- 版本列表区域显示「暂无可用版本」灰底提示框
- 卡片不崩溃、其他区域（CC-Box 更新检查）仍正常工作
- 终端功能不受影响

### Claude_Version_DownloadError_009 — 下载失败后可重试

**目标**：网络中断或文件不存在时，显示错误并提供重试

**前置条件**：版本列表已加载

**操作步骤**：
1. 选择一个版本点击下载
2. 下载过程中断网或手动改 OSS 上该版本路径使请求 404

**预期结果**：
- 进度条变为错误状态，显示「下载失败」与「重试」按钮
- 点击「重试」后重新进入下载流程

### Claude_Version_OldCcBoxCompat_010 — 旧版 CC-Box 仍能更新 Claude

**目标**：保证旧版 CC-Box（不读 versions.json）的自动安装 Claude 流程未受影响

**前置条件**：使用改动前的 CC-Box 安装包（v0.11.1 或更早）

**操作步骤**：
1. 安装并启动旧版 CC-Box
2. 进入 Update section，点击 Claude CLI 的「检查更新」/「安装」

**预期结果**：
- 旧版仍能拉取 `deps/claude/latest.json` 并显示最新版本
- 点击「下载并安装」可成功安装最新版 Claude
- 整个流程无错误

### Claude_Version_CancelDownload_012 — 下载过程可取消

**目标**：下载进行中点击「取消」立即终止下载，并清理半成品

**前置条件**：版本列表已加载，下载目录无对应版本的缓存文件

**操作步骤**：
1. 点击某个版本「安装」按钮
2. 进度推进到 30%-60% 之间时，点击进度条旁的「取消」按钮
3. 等待状态切换

**预期结果**：
- 进度条立即消失，按钮恢复为「安装」
- 显示「已取消」灰色文字与「安装」按钮（可重新发起）
- 用户下载目录中无半成品文件（`claude-X.X.X.exe` 不存在）
- 后端日志记录 `Download cancelled`

### Claude_Version_LocalCacheReuse_013 — 本地缓存可复用

**目标**：用户下载目录已有完整文件时，跳过下载直接安装

**前置条件**：之前已成功下载过 v2.1.170，下载目录 `claude-2.1.170.exe` 仍存在且大小匹配

**操作步骤**：
1. 进入 Update section，点击 v2.1.170 行的「安装」按钮
2. 观察状态变化

**预期结果**：
- 不出现下载进度条
- 直接进入「正在安装 v2.1.170...」
- 安装完成后显示「在文件夹中显示」按钮
- 后端日志记录 `Reusing local cache`

### Claude_Version_LocalCacheInvalid_014 — 本地缓存损坏时重新下载

**目标**：本地文件 size 与 OSS 记录不一致时，自动删除并重新下载

**前置条件**：用户下载目录存在 `claude-2.1.170.exe` 但 size 小于实际大小（模拟下载中断）

**操作步骤**：
1. 手动用 `echo > claude-2.1.170.exe` 等方式制造 size 不匹配的文件
2. 点击「安装」按钮

**预期结果**：
- 后端日志记录 `Local file size mismatch, removing`
- 自动删除损坏文件并重新下载
- 流程正常完成

### Claude_Version_ClaudeRunning_015 — Claude 运行时弹窗确认

**目标**：用户在 Claude 终端会话运行时点击安装，提示终止并让用户选择

**前置条件**：在 CC-Box 中打开至少一个 Claude 终端会话（PTY 中运行 claude.exe）

**操作步骤**：
1. 下载完成后，安装阶段会检测到 claude 进程
2. 观察弹窗

**预期结果**：
- 出现确认对话框，标题「检测到 Claude 进程正在运行」
- 提示「继续安装需要终止所有正在运行的 Claude 终端会话」
- 「终止并安装」按钮 + 「取消」按钮
- 点击「取消」后状态回退为「在文件夹中显示」（下载文件保留）
- 点击「终止并安装」后所有 Claude 终端退出 → 文件被覆盖 → 「使用中」徽标更新

### Claude_Version_CancelButtonDuringInstall_016 — 安装阶段无取消按钮

**目标**：确认下载完成后进入安装阶段时不再显示取消按钮（防止部分文件覆盖）

**前置条件**：版本列表已加载，无 Claude 进程运行

**操作步骤**：
1. 点击「安装」
2. 等待下载完成进入安装阶段

**预期结果**：
- 下载阶段：进度条 + 「取消」按钮
- 安装阶段：显示「正在安装...」文字，无取消按钮
- 安装完成后：变为「在文件夹中显示」

### Claude_Version_PublishScript_011 — 发布脚本正确生成 versions.json

**目标**：验证 `npm run download-deps` 执行后，OSS 上 versions.json 被正确更新

**前置条件**：配置好 `scripts/oss-config.json` 与代理

**操作步骤**：
1. 运行 `npm run download-deps`
2. 浏览器访问 `https://cc-box.oss-cn-beijing.aliyuncs.com/deps/claude/versions.json`

**预期结果**：
- 脚本日志输出「versions.json 已更新（共 N 个版本，最新 vX.X.X）」
- 浏览器返回的 JSON 包含 `latest`、`updated_at`、`versions` 三个字段
- `versions` 数组按版本号降序排列
- 当前发布的版本在数组首位，platforms 字段完整
- `latest.json` 仍然存在且内容正确（未被破坏）

---

## 侧边栏 Plugin 子项过滤

### Sidebar_PluginFilter_DisableHidesChildren_001 — 禁用 plugin 后其 skill/agent/mcp 不再展示

**目标**：验证 user-scope plugin 被禁用时，其提供的 skill/agent/mcp 立即从侧边栏对应面板消失

**前置条件**：已安装至少一个 user-scope plugin（如 paper-tool@orczh），且该 plugin 提供 skill / agent / mcp 子项；该 plugin 当前为启用状态

**操作步骤**：
1. 打开 Plugins 面板，记住目标 plugin 提供的 skill / agent / mcp 名称
2. 打开 Skills 面板，确认 Plugin 分组下能看到该 plugin 的 skill
3. 打开 Agents 面板，确认 Plugin 分组下能看到该 plugin 的 agent
4. 打开 MCP 面板，确认 Plugin 分组下能看到该 plugin 的 mcp server
5. 回到 Plugins 面板，点击该 plugin 的 ToggleSwitch 关闭它
6. 不重启、不刷新，依次打开 Skills / Agents / MCP 面板

**预期结果**：
- 步骤 2-4：能看到目标 plugin 的子项
- 步骤 5：plugin ToggleSwitch 立即变为关闭状态（乐观更新），无报错提示
- 步骤 6：三个面板的 Plugin 分组中都不再出现该 plugin 的子项（如果某分组没有其他 plugin 子项，整组隐藏）

### Sidebar_PluginFilter_EnableShowsChildren_001 — 启用 plugin 后其 skill/agent/mcp 重新出现

**目标**：验证 user-scope plugin 从禁用切换为启用后，子项立即回到侧边栏

**前置条件**：目标 plugin 处于禁用状态（步骤同上一用例先关闭它）

**操作步骤**：
1. 在 Plugins 面板点击该 plugin 的 ToggleSwitch 开启它
2. 依次打开 Skills / Agents / MCP 面板

**预期结果**：
- 步骤 1：plugin ToggleSwitch 立即变为开启状态，无报错
- 步骤 2：三个面板的 Plugin 分组重新出现该 plugin 的子项

### Sidebar_PluginFilter_ToggleFailureRollback_001 — plugin toggle 失败时数据与子项展示均回滚

**目标**：验证 toggle API 失败时，plugin.enabled 与子项展示均保持原状

**前置条件**：构造 toggle 失败场景（例如手动停止 claude CLI 后端、或网络异常导致 `claude plugin` 命令失败）

**操作步骤**：
1. 在 Plugins 面板对一个 enabled=true 的 plugin 点击关闭
2. 观察错误反馈

**预期结果**：
- plugin ToggleSwitch 短暂变灰后弹回开启位置（乐观更新被回滚）
- 控制台/Toast 显示错误信息
- Skills / Agents / MCP 面板中该 plugin 的子项仍然展示（未被错误移除）


## Provider 激活不回滚 Claude Code 状态字段

### Provider_Activate_PreservesPluginToggle_001 — 切换/重新激活 Provider 不回滚 plugin 开关

**目标**：验证 activate Provider 走 deep merge + 剥离状态字段，不会用 Provider 快照覆盖用户后续 `claude plugin enable/disable` 的修改

**前置条件**：
- 已安装至少 2 个 Provider（设置 → Providers 列表非空）
- 已安装至少 1 个 Claude Code plugin（侧边栏 Plugins 面板有 user scope 项）
- 关闭其他 cc-box 实例避免干扰

**操作步骤**：
1. 用编辑器打开 `~/.claude/settings.json`，记录当前 `enabledPlugins` 中某个 plugin（如 `user-tool@orczh`）的值
2. 在 cc-box Plugins 面板切换该 plugin 开关（开启↔关闭）
3. 立即查看 `~/.claude/settings.json`，确认 `enabledPlugins` 已变化
4. 进入 Settings → Providers，**保存通用配置**（即使没改动也点保存，触发 `updateCommon` → 重新 activate）
5. 再次查看 `~/.claude/settings.json` 的 `enabledPlugins`
6. 在 Providers 列表切换到另一个 Provider，再切回原 Provider
7. 再次查看 `~/.claude/settings.json` 的 `enabledPlugins`

**预期结果**：
- 步骤 3：`enabledPlugins` 中目标 plugin 的值与 UI 开关一致
- 步骤 5：`enabledPlugins` 中目标 plugin 的值保持步骤 3 的状态（**未被 Provider 快照回滚**）
- 步骤 6/7：`enabledPlugins` 中目标 plugin 的值仍保持步骤 3 的状态

**回归标志**：若步骤 5/6/7 中目标 plugin 的值变回 Provider 创建时的快照值，说明 bug 复现。

### Provider_Activate_MergesEnvFields_001 — 切换 Provider 仍正确覆盖 env/model

**目标**：验证剥离状态字段不影响 Provider 应管的字段（env、model 等）的覆盖语义

**前置条件**：两个 Provider 的 `env.ANTHROPIC_BASE_URL` 不同

**操作步骤**：
1. 激活 Provider A，记录 `~/.claude/settings.json` 的 `env.ANTHROPIC_BASE_URL`
2. 激活 Provider B
3. 查看 `env.ANTHROPIC_BASE_URL`

**预期结果**：
- 步骤 3：`env.ANTHROPIC_BASE_URL` 已切换为 Provider B 的值
- A 独有的 env 子键（如有）保留，不被整体清空

### Provider_OpenUserConfig_001 — 打开用户配置按钮

**目标**：验证 Provider 页面可以一键打开用户级 Claude 配置

**前置条件**：
- 桌面端（非浏览器远程模式）
- 已存在 `~/.claude/settings.json`（或设置了 `CLAUDE_CONFIG_DIR`）

**操作步骤**：
1. 进入 Settings → Providers
2. 点击工具栏「打开用户配置」
3. 若设置了 `CLAUDE_CONFIG_DIR`，重复上述步骤验证打开的是该目录下的 `settings.json`

**预期结果**：
- 文件管理器中打开用户级配置所在目录，并选中 `settings.json`（内容与 CLI 实际读取的一致；不是用编辑器打开文件）
- 文件尚不存在时退化为打开 `~/.claude`（或 `CLAUDE_CONFIG_DIR`）目录
- 浏览器/手机模式下按钮不显示
- 文件与目录都不可用时显示错误 toast，不静默失败

## Undo 快捷键映射

### Undo_Shortcut_BasicUndo_001 — 输入过程中触发 undo 擦除字符

**目标**：验证 macOS `Cmd+Z` / Windows `Ctrl+Z` 在 Claude CLI 输入框中触发 readline 原生 undo（逐字回退）

**前置条件**：已打开项目并启动 Claude CLI 会话，焦点在终端

**操作步骤**：
1. 在 Claude CLI 输入框敲入 `hello world`（不要按 Enter）
2. 按 `Cmd+Z`（macOS）或 `Ctrl+Z`（Windows）
3. 再按一次 `Cmd+Z` / `Ctrl+Z`

**预期结果**：
- 步骤 2：输入框文字按 readline undo 规则回退（通常一次 undo 删除一个"原子输入"，连续敲入的字符可能整段或逐字回退，取决于 readline 行为）
- 步骤 3：进一步回退（多次 undo 累积）
- 全程 Claude CLI 进程**未暂停**（窗口仍能正常交互、Tab 仍可切换、Esc 仍能中断）

### Undo_Shortcut_NoSuspend_001 — Ctrl+Z 不触发 SIGTSTP 暂停进程

**目标**：验证 Win/Linux 上拦截 `Ctrl+Z` 后，不再向 PTY 注入 `\x1a`，Claude 进程不会被挂起

**前置条件**：Windows 或 Linux 系统，已打开项目并启动 Claude CLI 会话

**操作步骤**：
1. 在输入框敲入若干字符
2. 按 `Ctrl+Z`
3. 紧接着按若干普通字符（如 `abc`）
4. 按 `Enter` 提交

**预期结果**：
- 步骤 2 后：Claude 进程仍在前台运行（Hook 状态行不变成 suspended，输入框仍可继续输入）
- 步骤 3：字符正常显示在输入框
- 步骤 4：消息正常发送，Claude 正常响应
- 反证：未做本次修复前，步骤 2 会让进程挂起、步骤 3 字符不显示、步骤 4 无响应

### Undo_Shortcut_ShiftVariant_NotTrigger_001 — Cmd/Ctrl+Shift+Z 不触发 undo

**目标**：验证 Shift 修饰组合不命中 undo（预留给未来 redo）

**前置条件**：已打开项目并启动 Claude CLI 会话

**操作步骤**：
1. 在输入框敲入 `hello`
2. 按 `Cmd+Shift+Z`（macOS）或 `Ctrl+Shift+Z`（Windows）
3. 观察输入框

**预期结果**：
- 输入框内容不被 undo
- `hello` 保持原样（或被 Claude CLI 自己的 `Ctrl+Shift+Z` 行为处理，但不应该是 undo）

### Undo_Shortcut_MultiTabIsolation_001 — 多 Tab 各自独立 undo

**目标**：验证 undo 在多 Tab 间互不干扰

**前置条件**：打开两个 Tab，都启动 Claude CLI

**操作步骤**：
1. Tab A 输入框敲 `aaa`
2. 切换到 Tab B，输入框敲 `bbb`
3. 在 Tab B 按 `Cmd+Z` / `Ctrl+Z`
4. 切回 Tab A，观察 A 的输入框

**预期结果**：
- 步骤 3：Tab B 输入框触发 undo（擦除 `bbb`）
- 步骤 4：Tab A 输入框仍保留 `aaa`（未受 B 的 undo 影响）

## 终端渲染（xterm 6 升级）

> 背景：升级 `@xterm/xterm@6.1.0-beta.303` + `@xterm/addon-webgl@0.20.0-beta.299`，根治 WebGL glyph atlas corruption（xtermjs/xterm.js#6038，上游已修复），同时适配 xterm 6 滚动条重做与快捷键变化。

### TerminalRender_LongCjkSession_001 — 长中文会话无乱码

**目标**：验证上游 atlas corruption 修复在真实使用场景下生效

**前置条件**：已打开项目并启动 Claude CLI 会话

**操作步骤**：
1. 用中文与 Claude 对话 10 分钟以上（输出包含中文、emoji、代码块混合内容）
2. 滚动查看历史输出（触发 scrollback 重绘）
3. 期间不切换 Tab

**预期结果**：
- 全程无方块（□）、替换字符（�）、字符错位、字形张冠李戴
- 滚动回看历史内容渲染正确

### TerminalRender_MultiTabSwitch_001 — 多 Tab 长时间切换无乱码

**目标**：验证多 Tab 共享 atlas 场景（corruption 原始触发条件）下修复生效

**前置条件**：3 个 Tab 各自启动 Claude CLI 会话

**操作步骤**：
1. 3 个 Tab 分别进行中文对话（各产出 200+ 行含 CJK/emoji 的输出）
2. 来回切换 Tab 持续 10 分钟
3. 观察每次切入的 Tab

**预期结果**：
- 每次切到的 Tab 显示内容正确，无乱码
- 切换瞬间无可见闪烁异常（切 Tab reload 兜底仍会执行，视觉上应无感知）

### TerminalRender_Scrollbar_001 — 滚动条按缓冲区显隐，滚轮滚动正常

**目标**：验证 xterm 6 自绘滚动条在普通缓冲区（输出进 scrollback）显示、在全屏渲染（`/tui` fullscreen，备用屏幕）隐藏，滚轮两种模式下都能滚

**前置条件**：已打开项目并启动 Claude CLI 会话，终端有足够多的输出

**操作步骤**：
1. 默认渲染器下观察终端右侧边缘
2. 用鼠标滚轮向上滚动查看历史输出，再向下滚回底部；拖动滚动条滑块
3. 执行 `/tui` 切到 fullscreen，观察右侧边缘；用鼠标滚轮滚动；执行 `/tui` 切回

**预期结果**：
- 步骤 1、2：右侧有滚动条（有滑块和轨道），滚轮与拖动都能回看历史；滚动条紧贴窗口右边缘（它代替了右侧 12px 留白，中间没有空隙）；底部输入框不被滚动条遮挡（列数已按剩余宽度重算）
- 步骤 3：fullscreen 下右侧无滚动条，终端右侧恢复 12px 留白，滚轮滚动正常；切回默认渲染器后滚动条重新出现

### TerminalRender_BundledConpty_001 — 随包分发的新版 ConPTY 生效

**目标**：Windows 安装包装上了 `conpty.dll` / `OpenConsole.exe`，PTY 用的是它而不是系统自带的旧版（旧版在 Win10 上导致全屏渲染鼠标失效、粗体 / 反色被重编码）

**前置条件**：用安装包安装（`tauri:dev` 目录里没有这两个文件，不适用）；最好有一台 Windows 10

**操作步骤**：
1. 看安装目录（`%LOCALAPPDATA%\CC-Box\`）下有没有 `conpty.dll` 和 `OpenConsole.exe`
2. 看 `~/.cc-box/logs/` 当天日志里 `PTY manager initialized` 之前的那一行
3. `/tui fullscreen`，对话超过两屏：鼠标滚轮上下滚、点击输入框定位光标、拖选一段文字后到别处粘贴
4. `/tui default`，浅色主题下看粗体文字和输入框光标块；滚动输出看右侧滚动条
5. 卸载后再看安装目录

**预期结果**：
- 步骤 1：两个文件都在
- 步骤 2：`conpty=bundled path=…`（`conpty=system` 说明文件没装上）
- 步骤 3：滚轮滚动对话；点击能定位光标；拖选后自动复制，粘贴出刚选的文字；↑ / ↓ 仍切换输入历史（设计如此）
- 步骤 4：粗体是粗体、光标块是反色（Win10 上不再是黑字白底块）；右侧有滚动条；输入框里没有 `^[[?1;0c`、`xterm.js(…)` 这类字符
- 步骤 5：两个文件已删除

### TerminalRender_AltWheel_001 — 终端滚轮诊断日志

**目标**：滚轮落在终端上时写出终端状态日志（排障用：判断滚轮事件有没有到达、xterm 处在什么状态），且不改变滚轮行为

**前置条件**：`/tui fullscreen`，对话超过两屏

**操作步骤**：
1. 用鼠标滚轮向上、向下滚
2. 打开阅读器，在阅读器里滚动
3. 执行 `/tui default`，滚动输出
4. 把 `~/.cc-box/logs/` 当天的日志发回来

**预期结果**：
- 步骤 1：对话正常滚动，输入框内容不变
- 步骤 2：阅读器正常滚动，终端不动；这一步不产生滚轮日志
- 步骤 3：普通滚动，右侧有滚动条
- 步骤 4：日志里有 `wheel: buffer=… mouse=… scrollbar=… deltaMode=… deltaY=… platform=…` 的行（终端状态变化后的第一次滚轮各写一条；全屏下应是 `buffer=alternate mouse=on`）。完全没有这一行 = 滚轮事件没到达 CC-Box 的监听

### TerminalRender_ViewportGap_001 — 底部无缝隙黑条

**目标**：验证 viewport 黑色兜底背景已被主题色覆盖（容器高度与行高不整除时不再露黑）

**前置条件**：已打开项目并启动 Claude CLI 会话

**操作步骤**：
1. 暗色主题下调整窗口高度（连续小幅 resize，制造行高不整除的容器高度）
2. 观察终端底部边缘
3. 切换到浅色主题，重复 resize 观察

**预期结果**：
- 终端底部与容器边缘之间无黑色长条
- 露出的缝隙（如存在）与终端背景色一致，肉眼无色差

### TerminalRender_AltArrow_001 — Alt+方向键行为

**目标**：验证 xterm 6 移除 alt→ctrl+方向键默认映射（#5346）后输入行为正常

**前置条件**：已启动 Claude CLI 会话，焦点在终端

**操作步骤**：
1. 在输入框敲入多个英文单词
2. 按 `Alt+←` / `Alt+→`
3. 按 `Ctrl+←` / `Ctrl+→` 对比

**预期结果**：
- `Ctrl+←/→` 按词跳转正常（CLI 自身行为）
- `Alt+←/→` 行为与升级前一致（如 CLI 无绑定则无反应），不出现异常字符注入

### TerminalRender_TouchGesture_001 — 触屏触摸滚动回归（xterm 6 Gesture）

**目标**：验证触摸滚动已回归 xterm 6 内置 Gesture 系统（旧 capture 自管层已删除），iPhone 不再完全失效、其他触屏设备不再整行顿挫

**前置条件**：触屏设备（iPhone Safari 为主，Android Chrome 对照）经浏览器远程模式访问，进入会话并有足够历史输出

**操作步骤**：
1. 轻扫终端上下滚动（慢速拖动 + 快速甩动）
2. tap 终端 → 软键盘弹出并输入；再轻扫滚动
3. 打开 vim/htop（mouse reporting），上下轻扫并 tap 界面元素
4. 手机端详细清单 → [remote/docs/manual-test-cases.md](../remote/docs/manual-test-cases.md) U-13 / U-15

**预期结果**：
- 滚动像素级跟手、快速甩动有惯性滑行衰减；iPhone 上不再无效（旧实现首个 touchmove 未 preventDefault 被 WebKit 手势接管发 touchcancel）
- tap 唤出软键盘（Gesture preventDefault 杀死合成 mousedown 后由 gesturetap 兜底聚焦）、滚动即收键盘且轻点不误收
- vim/htop 滚动走 TUI 内部，输入行无 `aN;NaNM` 垃圾序列

### TerminalRender_WeChatGlyphSize_001 — 微信内置浏览器字形与格子大小一致

**目标**：微信 XWeb 内核拒绝以空格开头的 `ctx.font`，构建期补丁给 xterm 字体串补了 `.trim()`；验证安卓微信里字形与格子大小相称（机制见 [docs/development.md](development.md)「xterm 字体串前导空格」）

**前置条件**：安卓微信内置浏览器打开远程 Web UI（局域直连或中继均可；页面由 WebUI 部署产物提供，前端改动需 `npm run deploy:web`，桌面端更新不会更新它），进入一个有足够输出的会话

**操作步骤**：
1. 观察终端字形是否占满列宽、与行高相称
2. 设置里调一次字号，看字形与格子是否同步变化
3. 同一台手机用另一浏览器打开同一页面作对照

**预期结果**：
- 字形与格子大小一致，中英文都占满各自列宽
- 调字号后字形与格子同步变化
- 与同机另一浏览器观感一致。回归表现：格子正常、字缩成小点且变成系统无衬线体，其他浏览器正常

## 手机输入中转框

> 背景：系统粘贴菜单只认可见可编辑元素，终端画布上无处落脚（透明代理方案被国产 ROM 系统级识别抢走，已废弃）。QuickKeyBar「输入」按钮唤出底部中转框（`src/components/TerminalInputBox.vue`）：普通可见 textarea，打字/粘贴/复制全走系统原生菜单；「上屏」经 `term.paste`（括号粘贴归一）写入终端输入行，回车才提交。不做反向同步（PTY 字节流读不回 CLI 输入行）。

### MobileInputBox_PasteCommit_001 — 中转框粘贴多行并上屏

**目标**：验证中转框粘贴/上屏链路完整

**前置条件**：手机（Android Chrome / iOS Safari）经远程模式连接并 attach 终端，复制多行文本到剪贴板

**操作步骤**：
1. 点 QuickKeyBar「输入」→ 底部弹层滑出
2. 在 textarea 内长按粘贴多行文本（键盘回车 = 换行，属预期：草稿内换行即多行文本）
3. 点「上屏」
4. 剪贴板换单行文本重复 1-3；再试直接打字上屏、草稿内长按复制

**预期结果**：
- 步骤 3：弹层关闭、草稿清空、文本一次性出现在终端输入行（括号粘贴，无逐行执行——前提是 Claude CLI 已开启 bracketed paste；普通 shell 未开启时换行仍会逐行提交，属终端协议行为非中转框问题）
- 上屏后终端行内容可用软键盘继续编辑，回车才提交
- 草稿在弹层关闭后保留（再开「输入」内容还在）；上屏成功后清空
- 空草稿时「上屏」按钮禁用

### MobileInputBox_NoRegression_002 — 桌面与既有链路无回归

**目标**：验证中转框只作用于手机断点，桌面行为零变化

**前置条件**：桌面窗口（鼠标设备）

**操作步骤**：
1. 窗口缩窄到 <768px（鼠标设备）→ QuickKeyBar 不出现，无中转框入口
2. 桌面 Ctrl+V 粘贴、IME 输入回归正常
3. 手机上「选择复制」/「键盘」/高频键各操作一次

**预期结果**：桌面无任何变化；手机既有工具条功能不受影响

## 阅读器模式（桌面 + 手机）

**前置条件**：一个有内容的会话——多次连续回复、带公式的回复、Read / Grep 调用、Edit 调用、一次工具报错；另备一个压缩过（`/compact`）的长会话

**操作步骤**：

1. 点 header 右侧按钮区的第一个按钮「阅读器」
2. 向上滚到顶部继续滚
3. 对照终端：用户发言、Claude 正文、思考、Read/Grep、Edit、Bash 各是什么样
4. 点一条思考、一条 Read 的调用行；点一条 Edit 的调用行
5. 让 Claude 输出一段长回复；期间向上翻阅
6. 执行 `/clear` 后发一条消息
7. 打开压缩过的会话，点顶部的 `✻ Conversation compacted`
8. 点 AI 正文块右上角的复制键；展开一个 Read 调用，长按 / 拖选多行输出，用系统菜单复制；拖选一段 diff
9. 再点一次 header 的按钮
10. 切换浅色 / 深色主题
11. 左侧灰点：悬停、点击
12. 找一条独行公式写在段落里的回复（`**数学形式**： $$L = …$$ **作用**：…`，`$$` 不独占一行）；再找一条公式写进反引号的回复
13. 发一条消息后立刻打开阅读器；另起一轮，让回复长一些（多次工具调用），工作到一半再打开阅读器，并向上翻阅；再触发一次权限确认

**预期结果**：

1. 阅读器铺满终端区域（位置、大小和终端一致，手机端下方工具条还在），没有顶栏和说明文字；按钮平时和其他按钮一样是正文色（不偏淡），开着时图标变实心；文字大小和终端字号一致（调终端字号后阅读器跟着变）；停在最新消息
2. 顶部出现「加载中…」，加载后视口停在原来看的位置，旧消息插在上方，无重复；一直加载到开头后，第一条消息上方显示欢迎卡片（橙色粗边框，标题 `Claude Code` 也是橙色，里面的文字是正文色），不再有「已到开头」的提示；初始打开时，最近 100 条里没有用户发言的话会多加载一些，保证至少带上一条用户发言；左侧的回顶 / 回底箭头始终显示
3. 没有任何角色标签：用户发言是浅灰底色块，行首一个灰色 `❯`，Claude 正文带圆点，公式渲染成公式；标题各级和正文同字号（h1 粗斜体带下划线，h2 及以下加粗），引用块是斜体，链接和正文同色（悬停出下划线），无序列表各级都是 `-`；相邻的 Read / Grep 合成一行 `Read 2 files, Searched for 3 patterns`；其他工具逐条显示，调用行形如 `Read(src/a.ts)`、`Update(b.rs)`、`Bash(npm test)`，下面一行结果摘要（`Read 93 lines`、`Added 2 lines, removed 1 line`）
4. 思考展开成灰色斜体全文；Read 展开成完整输出；Edit 的 diff 默认就展开（每行行号 + `+`/`-` 标记，增删行整行浅绿 / 浅红底，和终端里的一样），点调用行可收起；Bash 展开（或收起）时输出只出现一份——收起是前 8 行预览，展开是完整输出且与结果行同列，不再深一层缩进；Bash（含超长 / 多行命令）展开时顶部有完整命令块，比输出醒目一档，手机长按可选中复制，收起时消失；Read 等本就不截断的工具展开没有这块（不重复显示）；Task / WebFetch 展开能看到 prompt（description 或 url 之外的字段也在）
5. 回复的每个内容块结束后约 1 秒内出现在阅读器里，停在底部时自动贴底；向上翻阅时视口不动，底部出现「N 条新消息」浮标，点它才上屏
6. 会话切换后阅读器清空并显示「还没有可显示的会话记录」，新消息落盘后重新出现
7. 默认只显示最近一次压缩之后的内容；点击后展开全部历史，边界处留一行 `✻ Conversation compacted`；收起期间滚到顶部不会加载更早的消息
8. 复制键粘贴出的是该块的 markdown 源码；Read 输出不带行号；diff 不带行号和行首的 `+` `-`
9. 回到终端，终端内容没有丢（阅读器打开期间的输出都在）；再打开时停在最新
10. 两种主题下用户发言背景块、diff 红绿底与文字、灰点列表都清晰可读；行内公式（`$…$`）与正文同色，只有行内代码（反引号）带色
11. 悬停灰点放大并预览该条消息的开头（两行）；点击滚到那条发言并高亮一下
12. 段落里的 `$$…$$` 渲染成块级公式，`$$` 不显示，前后的文字原样；独行公式是正文字色、比正文稍大、居中，没有多余的滚动条；公式比屏幕宽时滚动条只出现在这一条公式块内（整页不能左右滑，向左滑到头能看到公式的起点），无纵向滚动条；左右滑动公式时右上角的复制键留在原位不动、不被裁切；长行内公式在运算符处折行；右上角有复制键，点它变成绿色打勾、约 1.5 秒后恢复，粘贴出 LaTeX 源码——与代码块、正文块的复制键反馈一致；反引号里的公式仍按代码显示（设计如此）
13. 工作期间消息流末尾有一行 `✻ Brewing… 40s`：橙色的 `✻` 缓慢旋转，动词每回合可能不同，秒数每秒加 1、不抖动；工作到一半才打开阅读器时秒数从本回合发言的时刻算起（不是从 0 起）；停在底部时贴着它，向上翻阅时视口不动；回复结束后这一行消失、换成 `✻ Brewed for 40s`；终端里弹权限确认框期间这一行不显示

**设计如此，不算 bug**：阅读器里看不到权限确认和进行中的工具（进行中只有末尾一行 `✻ Brewing… 40s` 提示）；一个文字块没写完之前阅读器不出字（transcript 按内容块落盘）；发言刚提交、还没落盘的那一两秒里进行中行的秒数和动词可能各变一次。

## 手机虚拟键盘

> 背景：手机端软键盘按不出修饰键/功能键。快捷键工具条（QuickKeyBar）常驻高频键；「完整键盘」图标唤出完整虚拟键盘弹层（VirtualKeyboard，粘滞修饰键），按键经 `vkeyToBytes`（`src/utils/virtual-keys.ts`）转 ANSI 序列直发 PTY。工具条不放 Ctrl+C/Ctrl+D 直发键（历史决策：误触打断/退出 CLI），这些组合经弹层粘滞 Ctrl 达成。

### MobileVkb_OpenClose_001 — 弹层开合与软键盘互斥

**目标**：验证完整键盘弹层的开合入口与软键盘互斥

**前置条件**：手机经远程模式连接并 attach 终端（视口 ≤768px 且触屏）

**操作步骤**：
1. 点工具条「键盘」图标唤出软键盘，再点「完整键盘」图标
2. 观察软键盘是否收起、弹层是否从底部滑出
3. 点弹层右上角「×」收起弹层

**预期结果**：
- 步骤 1：软键盘自动收起，弹层独占底部（不双重挤压视口）
- 步骤 3：弹层收起后软键盘**不**自动回弹（需要时经「键盘」图标再唤出）
- 弹层打开期间「完整键盘」图标常亮高亮

### MobileVkb_StickyModifiers_002 — 粘滞修饰键组合

**目标**：验证粘滞 Ctrl/Shift 组合直发控制字符与序列

**前置条件**：终端有运行中的 Claude CLI 会话，输入行有待编辑文本

**操作步骤**：
1. 点 Ctrl（高亮）→ 点 C；观察 Claude 是否被打断
2. 输入文本后点 Ctrl → U；观察输入行是否清空
3. 点 Shift → Tab；观察工作模式是否切换
4. 点 Ctrl → Shift → ←；观察光标是否按词左移

**预期结果**：
- 每次组合后修饰键高亮自动熄灭（一次粘滞一次组合）
- Ctrl+C 打断、Ctrl+U 清行、Shift+Tab 切模式、Ctrl+Shift+← 按词跳转，与桌面键盘行为一致

### MobileVkb_FunctionKeys_003 — 功能键与导航键

**目标**：验证 F 键/方向/翻页/删除键序列正确

**前置条件**：同上；可另开 shell 会话运行 `cat -v` 直接观察注入序列

**操作步骤**：
1. 弹层点 F1-F12 若干、Esc、Tab、方向键、Home/End/PgUp/PgDn、Del/⌫
2. `cat -v` 会话中重复上述按键对照序列

**预期结果**：
- 方向键翻 Claude 历史输入（↑↓）、Del 删字符、PgUp/PgDn 翻终端回滚
- `cat -v` 中 F1 显示 `^[OP`、↑ 显示 `^[OA`、Del 显示 `^[ [ 3~` 等（xterm 标准序列）

### MobileVkb_DesktopNotRendered_004 — 桌面端不渲染

**目标**：验证弹层与工具条仅手机断点出现

**前置条件**：桌面 Tauri 窗口与宽屏浏览器各打开会话

**操作步骤**：
1. 桌面窗口缩放到很窄（<768px）
2. 浏览器开发者工具切手机模拟但 `hover: hover`（鼠标设备）

**预期结果**：
- 桌面窄窗口无工具条与弹层（判定含触屏条件，纯宽度不触发）


## 输入法候选框定位

> 背景：xterm 默认把 helper textarea 放在屏幕外（`left: -9999em`），IME 候选框跟随 textarea 的 caret 定位，导致候选框远离终端光标。修复方式为每次渲染/缩放后把 textarea 同步到光标像素位置（`src/utils/ime.ts`）。

### ImeCandidate_FollowCursor_001 — 候选框出现在光标附近

**目标**：验证中文输入法候选框紧跟终端光标，不再跳到远处

**前置条件**：Windows/macOS 系统安装中文输入法，已打开项目并启动 Claude CLI 会话，焦点在终端

**操作步骤**：
1. 切换到中文输入法
2. 在 Claude CLI 输入框敲入拼音（如 `nihao`），观察候选框出现的位置
3. 按 `Esc` 清空，将光标移到输入框中间（输入若干文字后用 `←` 移动），再次敲入拼音
4. 等待 Claude 输出较长内容使光标移动到下方，再次敲入拼音
5. 调整窗口大小（触发 fit/resize），再次敲入拼音

**预期结果**：
- 候选框始终出现在终端光标附近（紧挨光标所在行）
- 不出现在窗口左上角、屏幕角落等远离光标的位置
- 光标移动/窗口缩放后候选框位置仍正确跟随

## 启动选项

### StartupOptions_CustomArgsKeep_001 — 启动 session 后自定义参数保留

**目标**：验证侧栏「自定义参数」输入框在启动 session 后不被自动清空

**前置条件**：已打开项目，侧栏 Sessions 面板可见

**操作步骤**：
1. 在侧栏底部「自定义参数」输入框输入 `--model sonnet`
2. 点击「新建」启动一个新 session
3. 等待终端启动完成，查看输入框内容
4. 再点击「新建」启动第二个 session
5. 查看第二个终端是否带上 `--model sonnet` 参数（如模型切换提示）

**预期结果**：
- 步骤 3：输入框仍显示 `--model sonnet`（不被清空）
- 步骤 5：第二个 session 同样使用该参数（参数是持续意图，直到用户手动清除）


## Skill 开关失败提示

### SkillToggle_BusyHint_001 — 被占用 skill 关闭失败显示原因

**目标**：验证 skill 开关失败时 UI 显示错误原因（不再"无反应"）

**前置条件**：存在一个已被运行中 Claude Code 会话加载的用户级 skill（如当前开发会话正在用的）

**操作步骤**：
1. 打开 Skills 面板，关闭一个正在被 Claude Code 会话使用的 skill 开关
2. 观察开关下方提示与开关状态

**预期结果**：
- 开关下方出现一行红色提示（约 5 秒后消失）："Skill 'xxx' is in use (directory locked, likely by a running Claude Code session); close the session and retry"
- 开关保持原状态（乐观更新已回滚）；关闭占用它的会话后重试成功


## 终端符号兜底替换（浏览器远程模式）

### TerminalGlyphs_RemoteFallback_001 — 手机端 ⏵⏵ 提示符正常显示

**目标**：验证浏览器远程模式下 Claude CLI 输出的媒体控制符（⏵⏵ / ⏸）在手机上不显示为 tofu 空心方块

**前置条件**：桌面端已打开项目并启动会话；手机已通过局域网直连或中继连入并 attach 终端

**操作步骤**：
1. 手机端向 Claude 发送一条消息，等待回复完成进入输入提示态
2. 观察 CLI 底部 hint 行（如 "⏵⏵ run more commands" / "⏸ pause"）
3. 桌面端同一终端对照观察

**预期结果**：
- 手机端 hint 行显示 `▶▶`（暂停显示 `‖`），无空心方块（tofu）
- 桌面端仍显示原生 `⏵⏵`（桌面有系统字体回退，不经替换）
- 终端布局无错位（替换前后均为 1 列宽度）

## 会话关闭后首页近期会话即时可见

### RecentSessions_AfterClose_001 — 关闭会话后回到首页立即可见

**目标**：验证本次运行新建的会话被关闭后，无需刷新应用即出现在首页「近期会话」列表

**前置条件**：应用已启动并进入过首页；打开任一项目

**操作步骤**：
1. 在项目中「新建」启动一个全新会话，发送至少一条消息（确保 session 文件落盘）
2. 通过会话面板的关闭按钮（或 Tab 右键关闭）关闭该会话
3. 点击终端 header 的 home 按钮返回首页
4. 查看「近期会话」列表

**预期结果**：
- 步骤 4：刚关闭的会话出现在「近期会话」列表顶部（时间 now），无空档
- 浏览器远程模式同样生效（手机端切回首页同样可见）

### RecentSessions_CloseFromHome_002 — 首页近期会话直接关闭

**目标**：验证首页「近期会话」只给运行中的会话 × 关闭按钮（UI 与侧边栏 Open Tabs 一致，手机端无需 hover 即可见）；历史（未打开的）会话不带任何操作按钮——删除入口只保留在侧边栏 History

**前置条件**：首页「近期会话」列表中至少有一条运行中的会话（右侧状态圆点）和一条历史会话（右侧时间）

**操作步骤**：
1. 桌面鼠标移入运行中的会话条目 → 观察名称与圆点之间浮现「×」；移入历史会话条目 → 观察是否出现按钮
2. 点运行中会话的「×」
3. 手机端展开「近期会话」折叠段，观察两类条目的按钮显示；点条目本体

**预期结果**：
- 步骤 1：运行中条目的按钮与侧边栏同款（12px 线条图标、20px 按钮、hover 底色），未移入时隐藏；历史条目移入后**不出现任何按钮**（无删除入口）
- 步骤 2：无确认框；条目立即变为历史会话（圆点变时间，× 消失），对应终端 Tab 同步关闭（含另一端远程同步），PTY 进程结束
- 步骤 3：触屏无 hover，运行中条目的 × 常显，历史条目无按钮；点条目本体仍是「恢复会话」，点 × 不触发恢复

### RecentSessions_AfterClose_History_003 — 关闭会话后侧边栏「历史」立即出现

**目标**：验证本次运行新建的会话被关闭后，不点刷新就出现在侧边栏会话面板的「历史」里（历史缓存只在进入项目时加载，之后新建的会话不在缓存中）

**前置条件**：进入任一项目（历史缓存已加载）；会话面板打开并能看到「历史」区

**操作步骤**：
1. 新建会话，发一条消息并等回复结束
2. 在会话面板点该 Tab 的关闭按钮（手机端操作一次、桌面端操作一次各验一遍）
3. 观察「历史」区顶部；再从「历史」里点它恢复

**预期结果**：
- 步骤 2：约 1 秒内该会话出现在「历史」顶部，已有的历史条目不闪、不短暂变少；面板没有「加载中」
- 步骤 3：能正常恢复，名称与关闭前一致
- 从没发过消息的空会话关闭后不出现（设计如此）；PTY 自然退出的 Tab 仍留在「打开的标签页」显示「已停止」，不进「历史」（设计如此）

## 首页项目 header 窗口管理按钮

### HomeHeader_WindowButtons_001 — 置顶/半屏停靠按钮与终端 header 一致

**目标**：验证首页项目面板 header 右侧的窗口管理按钮行为与终端 header 一致

**前置条件**：桌面端应用已启动，处于首页（项目/近期会话视图）

**操作步骤**：
1. 观察项目面板 header 右侧按钮组（置顶、左停靠、右停靠、设置）
2. 点击置顶按钮，再点击一次取消
3. 点击左停靠 / 右停靠按钮
4. 切入终端视图对照 header 按钮排布

**预期结果**：
- 置顶按钮图标随状态切换（pin/pin-active），窗口置顶生效
- 左/右停靠将窗口贴到屏幕左/右半屏
- 浏览器模式下（任意宽度）不显示这三个窗口按钮，仅保留设置按钮
- 按钮图标、顺序、tooltip 与终端 header 一致

## 首页隐藏项目

### Projects_HideProject_001 — 关闭按钮隐藏项目与重新添加恢复

**目标**：验证首页项目卡片的关闭（×）按钮：隐藏后不再主动展示，重新添加该项目时恢复展示

**前置条件**：首页项目列表中有多个项目（至少一个含历史会话）

**操作步骤**：
1. 鼠标悬停某项目行 → 行尾浮现「×」关闭按钮；**手机/触屏设备 × 直接常显（无 hover）**
2. 点「×」→ 弹出确认对话框（标题含项目名 + 提示"隐藏后不再显示此项目，重新添加项目后恢复到列表"）；点「确认隐藏」→ 该项目立即从列表消失，近期会话中属于该项目的条目同步消失；点「取消」或遮罩 → 不隐藏
3. 重启应用 → 该项目仍未出现在首页（持久化于 `~/.cc-box/config.json` 的 `hiddenProjects`）
4. 点「添加项目」选择该项目目录打开 → 回到首页，该项目重新出现在列表中
5. 手机远程端隐藏某项目 → 桌面首页同步消失（state-changed(projects) 广播）

**预期结果**：
- 隐藏即时生效（列表原地移除，不整列表闪烁重建），hover 显示规则仅桌面鼠标设备生效
- `hiddenProjects` 记录路径；同路径不同大小写/分隔符写法视为同一项目（归一化去重）
- 近期会话不再出现该项目的会话；**例外：该会话运行中且用户本端打开过该项目（含隐藏前打开过的运行中 Tab）时保留显示**
- 运行中会话不受影响：已打开的 Tab、终端交互一切照旧
- 重新添加（含右键菜单打开、目录选择器打开）后项目恢复主动展示

## macOS 原生编辑快捷键（焦点驱动 Edit 菜单）

> 背景：WKWebView 中粘贴没有 keydown 默认行为（复制/全选有），无原生 Edit 菜单时输入框 Cmd+V 失效；而 NSMenu 菜单项的 key equivalent 会在按键到达 WebView 前被系统拦截，曾导致终端 Cmd+C 复制失效。方案：app 默认挂原生 Edit 菜单（undo/redo/cut/copy/paste/select_all），焦点进入 xterm-helper-textarea（终端持焦）时切空菜单让路，`lib.rs` 构建 + `commands.rs` `set_native_edit_menu` + `useAppShortcuts` focusin 联动。判定逻辑单测见 `tests/utils/mac-edit-keys.test.ts`。

### MacEdit_InputPaste_001 — 输入框 Cmd+V 原生粘贴

**目标**：验证 mac 输入框 Cmd+V 经系统 paste: selector 原生粘贴（如 provider 编辑面板粘贴 API key）

**前置条件**：macOS 桌面构建启动

**操作步骤**：
1. 复制任意 API key 文本
2. 打开 设置 → 接口，新建/编辑 Provider，聚焦 API Key 输入框
3. 按 `Cmd+V`

**预期结果**：
- 剪贴板文本完整粘贴进输入框，v-model 正常更新（保存后值正确）
- 连续粘贴多次正常，无重复/丢失

### MacEdit_InputEditKeys_002 — 输入框 Cmd+C/X/A/Z 原生生效

**目标**：验证输入框其余编辑快捷键原生响应

**前置条件**：同上

**操作步骤**：
1. 聚焦 Provider 名称输入框，输入文本
2. `Cmd+A` → `Cmd+C` → 点另一输入框 `Cmd+V`
3. 回原输入框 `Cmd+A` → `Cmd+X` → `Cmd+Z`

**预期结果**：
- `Cmd+A` 全选输入框内容
- `Cmd+C` 复制、另一输入框 `Cmd+V` 粘贴成功
- `Cmd+X` 剪切（内容清空且已进剪贴板）
- `Cmd+Z` 撤销剪切，内容恢复

### MacEdit_TerminalUntouched_003 — 终端按键零回归

**目标**：验证终端持焦时菜单已切走，xterm 按键处理不受任何影响

**前置条件**：macOS 桌面，已打开项目并启动 Claude CLI 会话，焦点在终端

**操作步骤**：
1. 终端选中一段输出 → `Cmd+C` → 输入框粘贴验证
2. `Cmd+V` 粘贴文本进终端
3. 输入若干字符 → `Cmd+Z`（readline undo）
4. 无选中按 `Ctrl+C`（SIGINT）
5. 切到设置输入框再点回终端，重复步骤 2

**预期结果**：
- `Cmd+C` 复制终端选区成功（修复点：此前被菜单拦截无法复制）
- `Cmd+V` 粘贴进终端正常
- `Cmd+Z` 触发 readline undo（逐字回退），Claude 进程不暂停
- `Ctrl+C` 正常中断
- 输入框 ↔ 终端往返切换后菜单状态正确（终端粘贴/复制始终正常）

### MacEdit_RightClick_004 — 右键菜单：输入框可用、终端禁用

**目标**：验证生产构建右键菜单按目标区分

**前置条件**：macOS/Windows 桌面生产构建（`npm run tauri:build` 产物）

**操作步骤**：
1. Provider 输入框上右键
2. 终端区域右键
3. 首页/设置空白区域右键

**预期结果**：
- 输入框弹出系统右键菜单（复制/粘贴可用，保留备用粘贴入口）
- 终端区域无右键菜单（xterm-helper-textarea 排除）
- 非可编辑区域无右键菜单

## Mac 终端启动（Unix 直接 exec）

### MacSpawn_ResumeSession_001 — 打开历史会话不再白屏

**目标**：验证 macOS 上恢复历史会话 Claude CLI 界面正常显示（曾因 `bash -i -c` shell 中转白屏）

**前置条件**：Mac 系统任意安装方式（native `~/.local/bin` / Homebrew / npm）；CC-Box 环境检查通过；存在至少一个历史会话

**操作步骤**：
1. 首页「近期会话」点击一个历史会话恢复
2. 观察终端区域
3. 再新建一个会话对照
4. 手机端（远程模式）同样恢复一个历史会话

**预期结果**：
- 步骤 2/3：Claude CLI 界面正常渲染（欢迎横幅/输入框），无白屏、无 "command not found"
- 步骤 4：手机端同样正常（桌面/远程共用 spawn 单一实现）
- 若启动失败，终端/日志出现明确错误（"Failed to spawn claude"），而非静默白屏

### MacSpawn_NvmNode_002 — PATH 检查与失败可见性

**目标**：验证 claude 检测通过但 node 不可达时（nvm 安装的 node 不在 GUI PATH）报错可见而非白屏

**前置条件**：Mac 上 node 仅经 nvm 安装（GUI 应用 PATH 无 node），claude 为 npm 安装的脚本

**操作步骤**：
1. 新建会话
2. 观察终端与 error 日志

**预期结果**：
- spawn 失败时报 "Failed to spawn claude" 明确错误（pty-error 可见），不再静默白屏；此时应在设置中配置 claudePath 或改用 native 安装

## 远程访问（中继连接码）

### RemoteRelay_RefreshPairCode_001 — 手动更新一次性连接码为下一台设备配对

**目标**：验证中继配对码被设备 A 消费后，面板「更新连接码」按钮能立即重申新码，设备 B 无需等 5 分钟 TTL 过期

**前置条件**：桌面已开启远程访问（公网中继模式，配对码已显示）；两台手机（A/B）可扫码

**操作步骤**：
1. 手机 A 扫面板上的配对码 → 配对成功进入远程界面
2. 不做任何操作，直接让手机 B 扫同一个码 → 应失败（码一次性）
3. 面板点「更新连接码」按钮
4. 手机 B 扫更新后的新码

**预期结果**：
- 步骤 2：B 配对失败（码已被 A 消费），且旧码在面板上仍展示（桌面不知道码已消费——这是已知行为）
- 步骤 3：按钮短暂变为 loading，随后二维码与 URL 原位替换为新码（≤3s，含 relay 往返）；已配对的手机 A 不受影响（连接不中断）
- 步骤 4：手机 B 配对成功进入远程界面
- 中继断开时点按钮：显示 "relay not connected" 错误，旧码保持展示不清空

### RemoteRelay_RefreshPairCode_002 — 更新码期间与失败时的 UI 状态

**目标**：验证刷新按钮的防重入与错误反馈

**前置条件**：远程开启、中继已连接、配对码可见

**操作步骤**：
1. 连点「更新连接码」按钮多次（防重入）
2. 断网（或停 relay）后点按钮

**预期结果**：
- 步骤 1：仅触发一次请求，按钮 loading 期间禁用
- 步骤 2：显示错误文案，二维码/URL 不变（不被清空或误切局域视图）

### RemoteRelay_ReScanReplacesOldDevice_003 — 同一浏览器重新扫码不重复占位

**目标**：验证已配对的浏览器再次扫码后，桌面「设置 → 远程 → 已配对设备」里仍是那一条（旧凭证条目被新配对替换），名字与配对时间沿用

**前置条件**：远程开启、中继已连接；手机某浏览器**经中继页面**（`https://<中继域名>/#pair=…` 扫码进入）配对并能连上；桌面「设置 → 远程」里能看到它。局域直连（`http://<局域网 IP>:8747`）用静态令牌、不走配对，验不了这条；中继页面由 WebUI 部署提供，桌面端更新不会更新它——旧版页面重扫仍会多一条

**操作步骤**：
1. 给该条设备改个名（点设备名就地编辑，如「我的手机」），记下它的配对时间
2. 在**同一个浏览器**里扫一个新的连接码（面板「连接新设备」出码），仍经中继页面进入
3. 回到桌面「设置 → 远程」看设备列表；把手机页面完全关闭后重新打开，再看一次

**预期结果**：
- 步骤 3：列表条数不变（没有多出一条同标签的设备）；那条设备仍叫「我的手机」，配对时间还是步骤 1 之前的那次；在线状态为在线
- 设计如此：换了浏览器 / 清过站点数据后重扫仍会新增一条——那时浏览器已不持有旧凭证，桌面无从认出，旧条目手动「移除」
- 设计如此：新版手机页面对旧版桌面（未更新）重扫仍会多一条，旧条目手动移除

### RemoteFiles_Upload_001 — 手机上传文件到会话项目（直连）

**目标**：验证上传落盘 `.cc-box-files/` 并把转义后路径插入当前活动终端输入行

**前置条件**：手机浏览器已直连（8747）；至少一个运行中的会话 Tab

**操作步骤**：
1. 手机点侧栏「文件传输」→ 上传区「选择文件」→ 选一个含空格文件名的文件（如 `my report.txt`）
2. 等待进度条走完
3. 查看桌面端 `<项目根>/.cc-box-files/` 目录与终端输入行

**预期结果**：
- 落盘文件与源文件字节一致；路径 `…\.cc-box-files\my report.txt` 自动插入当前活动终端（含空格 → 双引号包裹，纯插入不回车）
- 同名文件二次上传 → 落盘 `my report (1).txt`（不覆盖）
- 上传中切到另一终端 Tab → 完成后**不**插入，显示可复制路径

### RemoteFiles_Limit_002 — 中继限额与直连限额差异

**目标**：验证大文件仅中继模式被拒（流量成本），直连宽松

**前置条件**：桌面配置公网中继并已配对；准备一个 30MB 文件

**操作步骤**：
1. 手机经中继连接 → 文件面板上传 30MB 文件
2. 手机改局域直连 → 上传同一文件
3. 中继模式下载桌面一个 30MB 文件

**预期结果**：
- 步骤 1：前端预检直接拒绝并提示中继上限 20MB（面板常显限额提示与流量成本说明）
- 步骤 2：直连（默认上限 200MB）上传成功
- 步骤 3：下载同样被拒（download_begin 服务端校验）
- `~/.cc-box/config.json` 设 `remote.fileTransferMaxRelay: 0` 后中继上传/下载全拒（=禁用）

### RemoteFiles_Download_003 — 项目内浏览与下载

**目标**：验证路径输入 + 项目内浏览器选择并保存到手机

**前置条件**：手机已连接；当前项目内有嵌套目录与文件

**操作步骤**：
1. 下载区点「浏览」→ 逐级进入子目录 → 点选一个文件
2. 路径回填后点「下载」→ 等待完成
3. 在路径框手输项目外路径（如 `C:\Windows\System32\drivers\etc\hosts`）下载
4. 浏览器中点「上一级」到项目根

**预期结果**：
- 步骤 1：浏览器仅列当前项目内目录/文件（`.upload-*.part` 临时文件不可见），目录在前
- 步骤 2：手机下载目录出现同名同内容文件
- 步骤 3：被服务端拒绝（"path outside authorized projects"），前端显示本地化错误
- 步骤 4：到项目根后「上一级」禁用（浏览锁定项目内）

### RemoteFiles_Interrupt_004 — 传输中断与清理

**目标**：验证断网重试、源文件变化检测与 .part 残留清理

**前置条件**：手机已连接；桌面日志可见（`~/.cc-box/logs/`）

**操作步骤**：
1. 上传大文件中点「取消」→ 查桌面 `.cc-box-files/`
2. 下载进行中在桌面修改该文件 → 继续拉块
3. 上传中断开 WS（飞行模式）→ 等 10 分钟（或重启桌面）

**预期结果**：
- 步骤 1：进度停止、`.part` 临时文件立即删除（abort）
- 步骤 2：手机端报「下载中源文件已变化」错误
- 步骤 3：残留 `.upload-*.part` 被 TTL sweep / 启动清理删除（日志有 `[file-transfer]` 记录）

### RemoteFiles_Controller_005 — 文件传输不受控制权限制（写命令直通）

**目标**：per-session 控制权化后，文件命令（rpc write）任何设备随时可发，无「其他设备持有控制权」拒绝

**前置条件**：两台手机（A/B）同时连接；A 正在操作某会话（占用该会话）

**操作步骤**：
1. 手机 B（未占用任何会话）直接上传/下载
2. 上传目标会话正被 A 占用（另一会话）

**预期结果**：
- 步骤 1：上传/下载正常（无遮罩、无接管按钮、无 controller 错误）
- 步骤 2：同样正常（文件传输不占用会话 active，与终端输入互斥无关）

## 远程文件下载（一次性票据直链）

### FileDownload_WeChatDirect_001 — 微信内置浏览器 + 局域网直连

**目标**：微信把 `blob:` 交给系统下载器必然失败；票据直链应能拿到完整文件

1. 桌面开启远程，手机与桌面同一局域网
2. 微信扫码打开 Web UI → 文件面板 → 输入项目内文件路径 → 点「下载」
3. 页面直接呈现下载链接 + 「复制链接」，复制后在系统浏览器打开

**预期**：
- 微信内不尝试 Blob/自动下载（必然失败）；只呈现链接与统一提示
- 系统浏览器/下载器直接取到文件，文件名正确（含中文）
- 普通浏览器（非微信）同步骤会直接开始下载，无需第二次点击
- 链接 10 分钟后失效；重新点下载可再签发票据

### FileDownload_WeChatRelay_002 — 微信内置浏览器 + 中继

1. 扫码配对（中继），手机用微信打开 `https://orczh.top:8800`
2. 点「下载」→ 出现下载链接与「复制链接」（微信内不自动下载）
3. 在系统浏览器打开该链接

**预期**：
- 系统浏览器加载票据页，自动开始下载并保存
- 普通浏览器（非微信）点「下载」后**当前页面直接拉取并保存**（有进度、可取消），不跳转
- 下载中途切后台/断网重连后能续传（票据页需保持前台）
- relay 二进制无需重启（仅前端 dist 更新）

### FileDownload_Degrade_003 — 旧桌面/旧 relay 自动降级

**目标**：新前端配旧桌面时不报错

**步骤**：用旧版桌面（无 `file_download_ticket`）配合新版前端下载

**预期**：
- 前端捕获 `command not allowed` 后自动回退 Blob 分块下载（显示进度条与取消）
- 直连 + 旧版本静态 fallback：HEAD 探测到 `text/html` 走降级，不会下载到 HTML 文件
- 中继路径不依赖 relay 新端点（票据页由前端 dist 提供），旧 relay + 新 dist 仍可用

### FileDownload_AbuseGuard_004 — 票据滥用防护

1. 签发票据后等待超过 10 分钟再访问 `/dl/<ticket>`
2. 修改票据任意一位后访问
3. 尝试下载项目外路径

**预期**：
- 过期/伪造票据返回 410
- 项目外路径在签发阶段即被拒绝（不产生票据）

## 扩展编辑器与 Plugin 市场

> 自动化覆盖见 `tests/editor/model.test.ts`（表单↔配置纯函数）与 `src-tauri/src/tests/store_edit.rs`（落盘逻辑）；
> 以下为自动化无法覆盖的 UI 交互与端到端场景。

### ExtEdit_Mcp_001 — MCP 表单/JSON 双模式编辑

1. MCP 面板「＋」新建 stdio server（填名称/命令/参数/环境变量），保存
2. 再次打开同一 server，切换到 JSON 模式修改后切回表单
3. JSON 模式把唯一键改成新名称，直接保存

**预期**：
- 保存后 `~/.claude.json` 出现该 key，面板静默刷新出现条目
- JSON 为 `{"<名称>": {…配置…}}` 带键形态：表单改名称键实时跟随，表单改动出现在 JSON，反之亦然
- 步骤 3 = 重命名：旧 key 消失、新 key 出现；多键对象 / 名称键下不是对象时失焦报错且不能保存

### ExtEdit_Mcp_002 — 三作用域落盘

分别以 个人/当前项目/本地 作用域各建一个 server。

**预期**：
- user → `~/.claude.json::mcpServers`；project → `<项目>/.mcp.json`；local → `~/.claude.json::projects[项目]`
- 删除各自条目后 `~/.cc-box/disabled/mcp/` 出现备份（project/local 在按项目哈希隔离的子目录）

### ExtEdit_Skill_001 — Skill 新建/源码/重命名

1. 「＋」新建（表单：名称/描述/正文）→ 保存后检查目录生成
2. 打开编辑器切「源码」模式，改 frontmatter 的 name 与目录名不一致后保存
3. 重命名 skill（改名称字段保存）

**预期**：
- 生成 `<作用域>/skills/<名>/SKILL.md`，frontmatter 的 description 为 YAML 双引号转义
- 步骤 2 保存被拒，提示 name 与资源名不一致
- 重命名后附属文件（目录内其他文件）保留，旧目录消失

### ExtEdit_Hook_001 — Hook 新建/启停/外部改动

1. Hook 面板「＋」新建 PreToolUse hook（matcher 留空）→ 检查 `settings.json` 的 `hooks.PreToolUse` 追加
2. 关闭该 hook 开关 → 再打开
3. 手工编辑 settings.json 修改该条目命令后，在面板中再次编辑该 hook 并保存

**预期**：
- 追加条目为 `{ hooks: [{ type: "command", command }] }`，不含任何 CC-Box 标记字段
- 禁用后条目从 settings.json 消失、出现在「已停用」分组；启用写回原形态
- 手改后保存报「配置已被外部修改，请刷新」而非静默错改

### ExtEdit_Hook_002 — Hook 表单/JSON 双模式与跨事件移动

1. Hook 面板「＋」新建 PreToolUse hook（matcher Bash），保存
2. 编辑该条目：表单把事件下拉改为 PostToolUse（出现「保存时将从原事件移动」提示）→ 保存
3. 再次编辑，切 JSON 模式核对形态为 `{"<事件>": [ { matcher, hooks: [...] } ]}`；把事件键改回 PreToolUse 失焦后保存

**预期**：
- 步骤 2 后 settings.json 条目从 `hooks.PreToolUse` 移到 `hooks.PostToolUse`（旧事件数组为空时整个键消失）
- JSON 带键形态与表单事件实时同步；改键失焦后表单事件下拉跟随变化
- 步骤 3 保存后条目移回 `hooks.PreToolUse`；多键对象 / 事件数组多条条目失焦报错且不能保存

### ExtEdit_Scope_001 — 项目级开关

同一项目下 `.claude/skills/` 放一个与用户级同名的 skill。

**预期**：
- 两行都显示开关；点击项目行的开关只影响项目行（移入 `disabled/skills/<项目哈希>/`），用户级行不受影响
- 旧版调用语义保留：未带来源的开关只匹配 user 行

### ExtMarket_001 — Plugin 市场浏览与安装

1. Plugins 面板头部点市场图标 → 左栏出现「推荐市场」（来自 OSS `data/plugin-markets.json`，未注册态；断网时应回退本地缓存或隐藏该分组）
2. 一键添加推荐市场（需代理环境）→ 浏览插件列表、搜索
3. 点开一个插件看右侧详情：简介全文 + 「包含内容」按 skills / MCP / agents / hooks / 命令分组，名称以标签列出（本地源码或已安装缓存可解析；纯远程未安装的插件显示提示）
4. 选一个插件选「当前项目」作用域安装（confirm 展示来源与作用域）→ 卸载
5. 点头部刷新 → 只刷新当前市场，底部进度条显示已耗时

**预期**：
- 添加后列表出现在「已注册市场」并自动选中；添加过程中表单内与底部进度条都显示已等待秒数，失败时错误显示在添加表单内
- 安装过程中只有该插件行与详情按钮显示「处理中…」，其他插件行不出现更新中字样（按钮仅禁用）
- 成功后插件行出现「已安装」小徽标（不铺满整行），Plugins 面板同步出现
- 卸载后面板与徽标同步消失；市场内移除市场操作不影响已安装插件
- 窄屏（≤860px，含桌面窄窗）：头部显示「市场选择器」，点开左侧抽屉选择市场；内容区先看列表，点插件进入详情并有返回按钮
- 再次打开市场面板应立即显示（后端 60s 缓存），不重复扫描插件目录

### ExtMarket_OssArchive_004 — ccbox-market 走 OSS（archive 源）全程不碰 git

前置：`data/plugin-markets.json` 的 ccbox-market 已切到 `https://ccbox.orczh.top/market/marketplace.json` 且已 `deploy:data`（切换前提见 docs/release-process.md「ccbox-market 发布」）；桌面版 ≥ 带 `read_marketplace_json` 修复的版本；本机未注册 ccbox-market（已注册 gitee 形态的先在终端 `claude plugin marketplace remove ccbox-market`，注意会连带卸载其插件，只在测试机做）。最好在一台全新 Windows（只有 CC-Box 自动装的便携版 Git、从未登录过 Gitee）上过一遍。

1. 打开 Plugins 面板 → 市场 → ccbox-market（未注册态）
2. 点开 `pdf`、`superpowers`、`github` 看详情的「包含内容」
3. 以「用户」作用域安装 `pdf`（纯技能包，无 plugin.json）与 `code-simplifier`（有 plugin.json 1.0.0）
4. 对已注册的市场点头部刷新；再点开任一插件详情
5. 终端执行 `cat ~/.claude/plugins/known_marketplaces.json` 与 `ls ~/.claude/plugins/cache/ccbox-market/`
6. 卸载两个插件

**预期**：
- 步骤 1 几百 ms 出列表，不出现 `git` 相关输出，更不出现凭据/登录提示
- 步骤 2 未安装也能看到 skills / MCP / commands 等分组（来自清单的 `ccbox.components`），`typescript-lsp` 这类只有 README 的插件显示「未声明内容」属正常
- 步骤 3 输出区显示从 `ccbox.orczh.top` 下载 archive，无 `Cloning into`；安装后插件行出现「已安装」徽标，Plugins 面板同步出现
- 步骤 4 市场不显示加载错误（旧版在这里会整列 loadError）；详情「包含内容」与步骤 2 一致（此时改为实扫已安装缓存）
- 步骤 5 `ccbox-market` 的 `source.source` 是 `url`，`installLocation` 指向 `plugins/marketplaces/ccbox-market`（**无扩展名的文件**）；缓存下版本目录分别是 `pdf/<sha 前 12 位>` 与 `code-simplifier/1.0.0`
- 步骤 6 卸载后面板与徽标同步消失

### ExtMarket_GitUnderHome_003 — Git 装在主目录下时用户级安装能克隆

前置：机器上只有 CC-Box 自动安装的便携版 Git（`%LOCALAPPDATA%\PortableGit`，没有装在主目录外的 Git）；需要代理的源先开代理。

1. 在任意项目里打开 Plugins 面板 → 市场 → 添加一个未注册的 GitHub 市场（如 `nutlope/hallmark`）
2. 直接以「用户」作用域安装其中一个插件（触发懒注册 `marketplace add`）
3. 再对已注册市场点头部刷新（`marketplace update`，同样走 git）

**预期**：
- 输出区显示 `Cloning into …` 之类的 git 进度直至成功，**不出现** `Command 'git' not found or is in an unsafe location (current directory)`（出现即回退：这条命令的 cwd 落到了主目录）
- 网络不通时报的是 `unable to access` / 超时，属于代理问题，不是本条缺陷

### ExtEditor_002 — 手机端与远程端

1. `npm run dev:relay` 手机打开同一项目
2. 手机：MCP 面板新建 server；Skill 编辑器点「打开目录」；Hook 开关
3. 桌面端同时观察

**预期**：
- 手机端编辑器为底部抽屉（从底部滑入，软键盘弹起时正常输入），编辑器按钮 ≥38px
- 远程端「打开目录」变为「复制路径」；LAN http（非安全上下文）下也能复制成功
- 手机保存后桌面面板静默刷新（无 loading 闪烁），反向同理
- 桌面端 Agent 编辑器点「打开目录」= 文件管理器中打开所在目录并选中该 md 文件

## 侧边栏面板帮助链接

### Panel_HelpLink_001 — 五面板「?」跳转官网对应章节

**前置条件**：应用已启动并进入某项目

**操作步骤**：
1. 依次打开 Skills / Agents / MCP / Hooks / Plugins 五个侧边栏面板
2. 点击每个面板 header 中「＋」（插件面板为市场图标）右侧的「?」按钮

**预期**：
- 系统默认浏览器打开 `https://ccbox.orczh.top/docs.html#<锚点>`，分别定位到
  Skills → `#Skills`、Agents → `#Subagents`、MCP → `#MCP`、Hooks → `#Hooks`、Plugins → `#Plugins`
- 浏览器远程模式下点击为新标签页打开（`window.open`），同样定位到对应章节
- 按钮悬停 tooltip 显示「查看文档」（随界面语言切换）

## 自动更新（Broker）

### AutoUpdate_001 — 托盘检查更新与直接更新

**前置条件**：打包安装版（updater 可用）；当前无可用更新（或已停更通道）。

**操作步骤**：
1. 打开 Broker 托盘菜单，确认显示「检查更新」项
2. 点击「检查更新」，无更新时菜单不变
3. 发布新版本后再次「检查更新」，菜单项变为「更新到 vX.Y.Z」、托盘图标右上角出现小红点（缩小版、贴右上角）
4. 点击「更新到 vX.Y.Z」→ 原生确认框 → 点「更新」

**预期**：
- 确认后所有 CC-Box 窗口被关闭，Broker 下载并安装（复用已下载结果则秒装），随后自动重启
- 更新失败时 `broker.state.json` 的 update_in_progress 标记被清除，托盘/远程功能恢复正常
- GUI 设置页手动更新流程不受影响（仍可用）

### AutoUpdate_002 — 自动下载与零窗口自动安装

**前置条件**：已发布新版本；设置→更新→更多设置中「自动更新」开关已开启。

**操作步骤**：
1. 打开一个 CC-Box 窗口并使用（有活跃会话更佳），等待 Broker 启动检查或 2h 周期检查
2. 观察日志与托盘（红点出现，但窗口不被关闭）
3. 关闭所有窗口，等待下次周期检查（或重启 Broker 触发启动检查）

**预期**：
- 步骤 2：新版本被自动下载（日志 `downloaded vX ... install deferred`），窗口与使用不受任何影响
- 步骤 3：下次检查发现「已下载 + 零窗口 + 开关开启」→ 自动安装重启（日志 `installed ... restarting`）
- 有窗口期间绝不安装，绝不杀会话

### AutoUpdate_003 — 自动更新开关关闭

**前置条件**：设置→更新→更多设置中「自动更新」开关关闭。

**操作步骤**：
1. 有新版本时等待一次检查（启动或周期）
2. 关闭所有窗口，再等待一次检查
3. 打开开关（保存到 config.json），再等待一次检查

**预期**：
- 步骤 1-2：新版本仍被下载（下载无条件），但零窗口也不自动安装
- 步骤 3：开关打开后的下一次检查完成自动安装
- 设置页开关状态在重启后保持（存 `~/.cc-box/config.json::autoUpdate`，缺字段视为开启）

## 历史会话删除

### Sessions_HistoryDelete_001 — 历史会话删除（原地二次确认）

**目标**：验证历史会话 hover 删除按钮、原地二次确认与回收站行为

**前置条件**：某项目下存在历史会话（非运行中）

**操作步骤**：
1. 打开会话面板，鼠标悬停「历史记录」任一条目
2. 点击悬停出现的删除按钮（垃圾桶图标，不显示红色）
3. 按钮原地变为「确认删除？」文本，再次点击

**预期结果**：
- 首次点击不弹窗、不删除，按钮原地变为「确认删除？」；3 秒内未再点自动复位
- 第二次点击后该条目立即从列表消失；对应 `~/.claude/projects/<项目>/` 下 transcript 消失
- `~/.cc-box/trash/sessions/` 出现 `<毫秒时间戳>_<sessionId>.jsonl`
- 手机端（≤768px 触屏）历史条目同样有删除按钮（触屏常显，交互同上）
- 删除运行中会话的 transcript（如经远程 rpc 直接调用）应失败并提示

## 设置 - 统计

### Stats_Usage_001 — 首次扫描与增量刷新

**目标**：验证 Token 用量统计首次后台扫描、再次进入秒开、数值随新会话增长

**前置条件**：桌面端（`tauri:dev` 或已安装版本）；`~/.claude/projects/` 下有历史会话。入口：设置 → 统计（「外观」之后）

**操作步骤**：
1. 删除 `~/.cc-box/cache/stats.json`（如存在），重启 CC-Box，进入设置 → 统计
2. 等待数值出现，切到别的设置页再切回统计
3. 在任一项目里让 Claude 回复几轮，回到统计页（间隔 5 秒以上），切换「今日」

**预期结果**：
- 步骤 1：首次进入显示「正在统计历史记录…」和已有数值（本机约 2GB 数据约 30 秒），提示自动消失
- 步骤 2：立即显示，无「正在统计」提示
- 步骤 3：「今日」总 Token 比之前增大；尺度默认「近 7 天」，切换影响顶部数值和全部三张图：项目图、24 小时曲线、周一至周日柱状图都只统计所选时长内的数据（图表描述为「所选时长内……日均用量」）
- 选「今日」时不显示「一周内的工作强度」柱状图，其余尺度显示（单日的星期几分布无意义，设计如此，不算 bug）
- 「今日」只显示总量（单日的日均与总量相同，设计如此，不算 bug）；其余尺度显示总量和日均；「全部」标签带跨度（如「全部 · 207 天」）
- 鼠标移到 24 小时曲线的某一列：立即出现竖向参考线、数据点、数值，对应小时的刻度标签加粗；移到周图某一列：该柱加深、上方显示数值、星期标签加粗
- 删除历史会话后再次进入统计，该项目用量相应减少（5 秒后触发增量重扫）
- 手机端（≤768px 触屏）统计页无横向溢出，项目名过长时省略号截断

## 出站网关（对外 HTTP 的选路）

> 机制见 [network.md](network.md)。全部依赖真实的系统代理状态与真实上游，无法自动化。
> **公共前置**：mac 测试机，Clash Verge 可用；完全退出 CC-Box（含后台 Broker）后装新版再启动。日志看 `~/.cc-box/logs/` 里最新文件，搜 `[net]`。

### Net_Gateway_ProxyToggle_001 — 运行中开关系统代理，各出口不用重启

**前置**：系统代理关闭；已配置智谱 GLM Provider 与 ChatGPT 订阅（Codex）Provider。

**步骤**：
1. 系统代理关：智谱 Provider 点「拉取模型」
2. 系统代理关：切到 Codex Provider，新开终端发一句话（预期走不通，观察报错耗时）
3. 打开 Clash Verge 系统代理，**不重启 CC-Box**：再发一句话
4. 系统代理开：切回智谱，点「拉取模型」
5. 关闭系统代理，**不重启 CC-Box**：智谱再「拉取模型」，Codex 再发一句话

**预期**：
- 步骤 1 成功列出模型（直连）
- 步骤 2 报 `codex_oauth.network_error` 或连接失败，属于网络不通、设计如此；耗时应在十几秒内，不是一分钟以上
- 步骤 3 正常回复；日志有 `[net] auth.openai.com: Proxy unreachable` 与 `retrying via system proxy after a rebuild (rebuilt=true)`
- 步骤 4 成功：智谱仍走直连（日志里智谱主机没有换到代理），不出现之前的 SSL 握手失败
- 步骤 5 两者都成功或按网络如实报错，不需要重启 CC-Box

### Net_Gateway_ProxyTurnedOnAfterBrokerStart_001 — Broker 启动时代理关着，之后打开代理再登录 ChatGPT

**前置（严格按顺序）**：系统代理**关闭**状态下启动 CC-Box（确认 Broker 是这时起的：日志里有 `=== CC-Box started ===` 与 `[broker] started`）；已有一个 ChatGPT 订阅（Codex）Provider，未登录。

**步骤**：
1. 打开 Clash Verge 系统代理（CC-Box 不重启）
2. Codex Provider 点「登录 ChatGPT」，浏览器里完成授权
3. 回到 CC-Box 看登录区块

**预期**：
- 回调一到，面板提示从「请在浏览器里完成授权」变成蓝色「已收到授权，正在连接 OpenAI…」
- 几秒内登录成功，显示邮箱；日志里**没有**连续两次 `auth.openai.com: Proxy unreachable`
- 对照（可选）：代理仍关着时登录 → 面板停在蓝色「正在连接 OpenAI…」并自动重试；此时打开代理，不用重新点登录、不用再过浏览器，自动完成

### Net_Gateway_McpAndMarket_001 — MCP 详情与推荐市场

**步骤**：
1. 扩展 → MCP，添加一个远程 HTTP MCP 服务器（国内或 GitHub 上的都行），点刷新详情
2. 插件 → 市场：打开推荐市场列表（启动后首次加载）
3. 开着系统代理重复步骤 1、2

**预期**：都能加载；关闭系统代理后系统代理设置残留死端口时也不受影响（直连优先）。

### Net_Gateway_Redirects_001 — 靠重定向给出真文件的地址

**前置**：已安装新版。无法自动化（要真实的外部站点）。

**步骤**（地址均在 mac 测试机上实测过确实返回重定向）：
1. 插件 → 市场 → 添加自定义市场，地址填 `https://gitee.com/orczh/ccbox-market/raw/main/.claude-plugin/marketplace.json`（302 → raw.giteeusercontent.com，国内直连）；需要代理的例子：`https://github.com/anthropics/claude-plugins-official/raw/main/.claude-plugin/marketplace.json`（302 → raw.githubusercontent.com）
2. 扩展 → MCP，添加类型为 HTTP 的服务器，地址填 `http://mcp.firecrawl.dev/mcp`（308 → `https://mcp.firecrawl.dev/mcp`，不需要 Key 就能列出工具），获取详情
3. 开着系统代理重复步骤 1、2

**预期**：都能加载，不出现 `HTTP 302 Found` / `HTTP error 308`；MCP 能列出工具。

**不用测的**：回 301 / 302 的 MCP 地址（如 `http://mcp.exa.ai/mcp`）跟随后 POST 会变成 GET，服务器报 Parse error——跟不跟随都不可能成功，不是网关的问题。

### Net_Gateway_OssNoProxy_001 — 系统代理残留时 OSS 请求仍直连

见下方 `ClaudeCli_OssNoProxy_001`（步骤不变）。

## Provider 额度查询

> 机制见 [docs/provider-management.md](provider-management.md)「额度查询」。解析逻辑有厂商实测响应原文的自动测试兜底；下面是只有真 Key、真界面才能验的部分。

### Provider_Usage_RealKey_001 — 真实余额与厂商控制台一致（需真 Key）

**前置**：本机 `~/.claude` 已登录或已配置 Claude Code；至少一家受支持厂商（DeepSeek / SiliconFlow / OpenRouter / 智谱 / 88API 等）的 Provider 卡已填真实 Key

**操作步骤**：
1. 打开 设置 → Provider
2. 看对应卡片的额度行；打开厂商控制台核对余额
3. 点击额度行尾的刷新图标刷新；等待超过 5 分钟后切走再切回 Provider 页

**预期结果**：
- 首次进面板自动出现额度行，金额与控制台一致（两位小数；CNY / USD 显示为 ¥ / $）
- 点行尾刷新图标可刷新（图标旋转，出现「查询中…」）；5 分钟后回到页面会自动重查，5 分钟内不重复请求
- 多币种账户（如 DeepSeek 的 CNY + USD 钱包）只显示有钱的那个；余额为 0 或欠费显示红字
- 88API 的 Key 没开「允许查询用户额度」时，卡片显示开通指引而不是「查询失败」
- 自定义中转站卡、没填 Key 的卡：没有任何额度行，也没有报错

### Provider_Usage_BadKey_001 — Key 失效后不再显示旧余额

**前置**：某张受支持厂商的卡已显示余额

**操作步骤**：
1. 编辑该 Provider，把 Key 改成无效值并保存
2. 重新进入 Provider 页，等额度行出现

**预期结果**：额度行变为「额度查询失败 · Authentication failed (HTTP 401)」，不残留之前的余额

### Provider_Usage_OldDesktop_001 — 新网页配旧版桌面不出现失败行

**前置**：宿主机桌面版未更新到含额度查询的版本，网页端（浏览器 / 手机）是新部署的版本

**操作步骤**：网页端打开 设置 → Provider，逐张查看有 Key 的卡

**预期结果**：所有卡片都没有额度行（旧桌面不认识这个命令，按「不支持」处理），不出现「额度查询失败」

### Provider_Usage_ZhipuPlan_001 — 智谱套餐显示 5 小时 / 每周剩余百分比

**前置**：一张智谱卡填的是 Coding Plan（套餐）Key；另一张填按量 Key（没有套餐）

**操作步骤**：打开 设置 → Provider，查看两张智谱卡

**预期结果**：
- 套餐 Key：两行「5 小时 剩余 xx% · HH:mm 重置」「每周 剩余 xx% · …」，与智谱控制台的用量一致；**不显示「余额 ¥0.00」**
- 按量 Key：一行账户余额，没有百分比
- 比时间进度用得快的那一行是红字（如每周窗口才过 2 天已用 80%）；按进度走到尾声的不红（如只剩 8% 但离重置只剩 10 分钟）

### Provider_Usage_Codex_001 — ChatGPT 订阅额度

**前置**：一张 `providerType = codex_oauth` 的 Provider 卡，ChatGPT 已登录

**操作步骤**：打开 设置 → Provider，查看该卡；点行尾刷新图标刷新

**预期结果**：
- 一到两行「5 小时 剩余 xx%」「每周 剩余 xx%」（上游按套餐返回窗口，实测 Pro 100 只回每周一行；有几行显示几行，与 chatgpt.com/codex 页面的已用百分比相加为 100）
- 未登录时没有额度行（卡片只显示「未登录 ChatGPT」）
- 网页端（手机）同样能查到：由宿主机 Broker 代查，页面不出现任何令牌

## Provider 多协议与 ChatGPT 订阅（本地代理）

> 机制见 [provider-management.md](provider-management.md)「多协议与本地代理」。
> **公共前置**：先完全退出 CC-Box（托盘 → 退出，确认后台 Broker 也已结束）再启动新版本。旧版后台服务还在跑时，激活非 anthropic 协议会提示「后台服务是旧版本，请重启 CC-Box」——这是设计如此的降级提示，不算 bug。

### Provider_Proxy_OpenAIKey_001 — OpenAI API Key（Responses 协议）

**前置**：已安装新版；有一个 OpenAI API Key。

**步骤**：
1. 新增 Provider → 选「OpenAI API」预设，填 Key，保存
2. 点「测试」；点编辑面板里的「拉取模型」
3. 点「使用」，新开一个 Claude 终端，发一句话；再让它调用一次工具（如读文件）
4. 多轮：在工具调用之后继续对话两三轮

**预期**：
- 测试显示连接成功与延迟；模型下拉候选来自上游模型列表，手填的模型不会被列表覆盖
- 终端正常回复、能完成工具调用与多轮；回复里没有 JSON / 协议残留
- `~/.claude/settings.json` 的 `env.ANTHROPIC_BASE_URL` 是 `http://127.0.0.1:<端口>/p/<一长串>`，`ANTHROPIC_AUTH_TOKEN` 是一长串本地令牌；**文件里找不到 OpenAI 的真实 Key**；`ANTHROPIC_API_KEY` 不存在
- 终端输出里若出错，错误信息不含真实 Key

### Provider_Proxy_ChatAndGemini_001 — Chat Completions 与 Gemini Native

**前置**：一个 OpenAI 兼容中转的 Key（或任意 Chat Completions 端点）、一个 Gemini API Key。

**步骤**：
1. 自定义 Provider：地址填中转、协议选「OpenAI Chat Completions」、填 Key 与模型，保存 → 测试 → 使用 → 新终端对话 + 工具调用
2. 选「Gemini Native」预设，填 Key（Key 字段显示为 `ANTHROPIC_API_KEY`），保存 → 测试 → 使用 → 新终端对话 + 工具调用 + 多轮

**预期**：同上；卡片上有协议标识（非 anthropic 协议才显示）。

### Provider_Proxy_Isolation_001 — 旧终端不串线、编辑不影响已激活

**步骤**：
1. 激活 A（任意非 anthropic 协议），开终端 T1 对话一句
2. 切换激活 B，T1 再对话一句
3. 编辑 A 改 Key 但不点「使用」，A 对应的旧终端再对话一句
4. 切回一个 anthropic 协议的 Provider

**预期**：
- T1 始终走 A（可与上游后台 / 日志核对），不会因为切到 B 而换上游
- 未重新激活的编辑不影响旧终端；重新「使用」后才生效
- 切回 anthropic 后 `settings.json` 里的代理地址与本地令牌被清掉

### Provider_Proxy_RestartRecovery_001 — Broker 重启后的旧路由

**步骤**：
1. 激活一个非 anthropic Provider，开终端 T1
2. 托盘 → 退出 CC-Box，重新启动（开新窗口即可，T1 会随窗口关闭；这里验证的是设置文件与端口）：查看 `settings.json` 里的端口是否与重启前一致（`netstat -ano | findstr <端口>` 应是 Broker 进程在监听，且只监听 127.0.0.1）
3. 在 CC-Box 没运行时手工改 `providers.json` 里该 Provider 的 Key，再启动 CC-Box，用旧设置开终端对话

**预期**：
- 重启后端口不变；无需重新激活即可继续使用
- 改过配置后旧路由返回「配置已变化，请重新激活」（400），不会悄悄用新 Key；在界面上点一次「使用」后恢复

### Provider_Proxy_PortBusy_001 — 代理端口被占

**步骤**：记下 `~/.cc-box/provider_proxy_state.json` 里的端口；退出 CC-Box；用其他程序占住该端口；启动 CC-Box 后激活非 anthropic Provider。

**预期**：提示端口被占用、释放后重试或重启；不换端口；释放后再点「使用」成功。

### Provider_Proxy_OldBroker_001 — 旧版后台服务

**步骤**（仅升级验证时做）：保留旧版 Broker 在运行，用新版 GUI 激活非 anthropic Provider。

**预期**：提示「后台服务是旧版本，请完全退出并重新启动 CC-Box」；`settings.json` 没有被写入任何非 Anthropic 的直连地址。

### Provider_CodexOauth_Login_001 — ChatGPT 订阅登录（真实账号）

**前置**：ChatGPT Plus/Pro 账号；本机 1455 端口空闲（未在跑 Codex CLI 的登录）。

**步骤**：
1. 新增 Provider → 选「Codex」预设：编辑面板没有 Key / 地址行，「ChatGPT 账号」下只有一个通栏的「登录 ChatGPT」按钮，按钮下一行灰色小字是风险提示，没有勾选框
2. 直接点「登录 ChatGPT」：系统浏览器自动打开 OpenAI 授权页，不需要再点链接
3. 在浏览器完成登录
4. 回到 CC-Box：等待状态变成已登录（显示邮箱）；点「拉取模型」、「测试」、「使用」
5. 新开 Claude 终端：对话、工具调用、多轮；开两个终端同时用
6. 卡片显示邮箱与「代理」tag
7. 完全退出 CC-Box 再打开：仍是已登录，不用重新登录

**预期**：
- 点登录后不需要任何额外点击浏览器就打开；授权页关闭后几秒内状态更新；期间面板只显示「登录进行中」、一个「取消登录」和一个「浏览器没有打开？」的兜底小链接（远程网页上操作时改为显示授权链接与远程提示）
- 授权完成的浏览器页面显示「已收到授权，请返回 CC-Box 完成登录。」
- 模型列表来自 ChatGPT Codex 后端；终端正常使用
- `~/.cc-box/codex_oauth_auth.json` 存在、Windows 上仅当前用户可读；`settings.json` 里没有邮箱、令牌
- 日志（`~/.cc-box/logs/`）里搜不到 access token / refresh token

### Provider_CodexOauth_DenyAndCancel_001 — 拒绝 / 取消 / 超时

**步骤**：
1. 发起登录后在浏览器点拒绝
2. 再发起一次，在 CC-Box 点「取消登录」
3. 再发起一次后放着不管（或立即关掉编辑面板）

**预期**：分别显示「你在授权页面拒绝了授权」/ 流程取消、1455 端口释放（可立刻再次发起）/ 15 分钟后提示超时；三种情况下都没有账号被保存。

### Provider_CodexOauth_PortBusy_001 — 1455 被占

**步骤**：用另一个程序占住本机 1455 端口，发起登录。

**预期**：提示「本机 1455 端口被占用」，不换端口，不弹浏览器。

### Provider_CodexOauth_Refresh_001 — 自动刷新与断网

**步骤**：
1. 登录后使用一次，退出并重启 CC-Box，再用一次（重启后 access token 重新获取）
2. 断网后在终端发一句话，恢复网络再发一句
3. （可选）在 OpenAI 侧撤销授权后在终端发一句话

**预期**：重启后无感可用；断网时请求失败但登录状态保留、联网后恢复；授权被撤销后卡片提示「登录已失效，请重新登录」，重新登录后恢复。

### Provider_CodexOauth_Logout_001 — 退出登录

**步骤**：已登录状态下点「退出登录」，先取消、再确认。

**预期**：取消无变化；确认后卡片显示未登录，编辑面板回到登录入口；其他已打开的 CC-Box 窗口同步更新。

### Provider_CodexOauth_Remote_001 — 远程页面发起登录

**步骤**：在电脑浏览器 / 手机上打开远程页面 → 设置 → Provider → Codex → 登录。

**预期**：页面不自动打开授权页（手机上打开了也没用，回调在宿主机），显示授权链接与「请复制到运行 CC-Box 的电脑上打开」的提示；在宿主机浏览器完成登录后远程页面状态同步为已登录。

### Provider_Edit_ProtocolFields_001 — 编辑面板

**步骤**：编辑任意 Provider：切换协议下拉；展开「自定义变量」看 `CLAUDE_CODE_MAX_CONTEXT_TOKENS` 这类变量；编辑一个从 Gemini Native 等预设建的 Provider。

**预期**：「接口协议」下只有协议下拉，没有说明文字、Key 字段下拉、「完整 URL」开关；各标签（含「上游接口协议」）单行不折行；带 TOKEN 字样但不是 Key 的变量是明文输入框，只有 Key 行是密码框；预设建的 Provider 的 Key 行仍是它预设的变量名，保存后 Key 不搬家；未保存的新 Provider「拉取模型」是禁用的并提示先保存。

### Provider_About_Licenses_001 — 第三方许可

**步骤**：设置 → 关于 → 点「第三方许可」。

**预期**：展开显示 cc-switch 的来源说明与 MIT 许可全文（含 `Copyright (c) 2025 Jason Young`）；再点收起。
