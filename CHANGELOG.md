# Changelog

## [0.17.32] - 2026-12-30

### 新增

- **更新说明**：落后多个版本时，检查更新会一次看到每一版的变化，最新在前

### 修复

- **ChatGPT 接口**：修复使用 ChatGPT 订阅时切换模型报错、部分请求失败的问题

## [0.17.31] - 2026-12-28

本次更新

### 修复

- **插件市场加载错误**：以直链清单形式注册的市场，注册后不再显示加载错误
- **插件详情**：未安装的插件也能在详情里看到它包含的技能、命令与 MCP 服务
- **开关报错**：关闭 Skill、Agent 或 MCP 时，如果 CC-Box 之前存过同名的禁用备份，不再报错，直接以当前内容为准

## [0.17.30] - 2026-12-27

### 修复

- **已配对设备重复**：同一台手机重新扫码配对后，「设置 → 远程」的已配对设备列表不再多出一条，手动改过的名字与配对时间保留；手机上删过这台电脑的条目后再重扫也能认出来

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.29] - 2026-12-26

### 修复

- **侧边栏 Skills / Agents 面板为空**：修复部分账号下 Skills、Agents、Plugins 三个面板显示为空、新建条目后列表仍不出现的问题。原因是新版 Claude CLI 会为开启了内置插件特性的账号返回特殊插件条目，导致解析失败、面板整体报错；现已兼容该格式并增加容错，插件数据异常时本地条目仍正常显示

## [0.17.28] - 2026-12-23

### 新增

- **文档入口**：「设置 → 启动 → 环境变量」与「设置 → 接口 → 编辑通用配置」标题旁新增 ？ 图标，点击打开官网参数参考文档

### 修复

- **登录取消/退出卡住**：ChatGPT 登录刷新令牌期间，取消登录、退出登录不再卡住无响应
- **mac 系统代理**：修复 mac 上读取系统代理端口错误、请求被拒的问题
- **设置页图标对齐**：上述 ？ 图标与标题文字纵向对齐

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.27] - 2026-12-23

### 新增

- **接口额度显示**：Provider 卡片直接显示余额；智谱 Coding Plan 与 ChatGPT 订阅显示「5 小时 / 每周」剩余百分比和重置时间；支持 DeepSeek / StepFun / SiliconFlow / OpenRouter / Novita / MiMo / 智谱 / 88API，比时间进度用得快的窗口标红提醒
- **多协议接口与 ChatGPT 订阅登录**：OpenAI 等非 Anthropic 接口经 CC-Box 本地代理转换，Claude Code 用法不变；ChatGPT 账号点一下直接打开浏览器登录
- **可用模型列表**：拉取的模型直接列成「可用模型」，含 Fable 模型行
- **预设模板「常用」分类**：新增 Provider 时默认选中

### 修复

- **接口连不上**：出站请求按「上次走得通的路」自动选直连或系统代理；运行中打开系统代理不再超时
- **ChatGPT 订阅报 API error**：修复事件流响应被当普通 JSON 的转换错误，/model 切模型不再报验证失败
- **微信里终端字形缩成小点**：修复微信内置浏览器终端字形被缩成 10px
- **中继握手卡死**：中继无响应时不再卡死重连循环
- **统计图表**：切换统计时长现在过滤全部图表

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.26] - 2026-12-12

### 新增

- **使用统计**：设置里新增「统计」页，查看今日、近 7 天、近 30 天和全部历史的 Token 总量与日均，以及一天内、一周内的工作强度和各项目用量，可按时间范围切换

### 修复

- **加载中不消失**：修复进入项目后侧边栏底部「加载中...」一直显示的问题

### 调整

- **关于页**：赞赏卡片加上咖啡图标

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.25] - 2026-12-11

### 新增

- **窗口管理会话一览**：远程窗口管理显示每个窗口内打开的项目和会话，多窗口多会话时可滚动浏览
- **打赏入口**：首页新增咖啡图标，点击可支持 CC-Box

### 修复

- **关窗状态同步**：关闭桌面窗口后，手机端立即更新，不再残留已关闭的窗口和会话
- **零窗口恢复会话**：没有窗口时点击会话，自动创建窗口并打开该会话
- **接口排序**：拖动调整接口顺序后重启保持，不再回退旧顺序

### 调整

- **外观独立**：手机端主题/字号/语言按设备独立保存，不影响桌面；桌面多窗口修改外观后，其他窗口重启后生效
- **模型排序**：接口环境变量中模型项按 model、haiku、sonnet、opus 低到高排列

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.24] - 2026-12-09

### 修复

- **阅读器公式**：长公式在公式块内横向滚动，不再撑破阅读器；复制键不再被裁切、不跟着公式滚动
- **复制反馈**：所有复制键（含公式）点击后统一显示绿色打勾；行内公式与正文同色，只有行内代码带色
- **历史列表时间**：相对时间（刚刚、5分钟前）随时间更新，不再停在打开列表那一刻
- **关闭会话**：关闭终端后，新建或恢复的会话立即回到「历史」列表
- **插件市场**：Git 安装在用户主目录下时，添加插件市场、安装插件不再报 unsafe location
- **已配对设备**：同一浏览器重新扫码不再多出一条设备；超出数量上限时淘汰最久未连接的

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.23] - 2026-12-07

### 新增

- **阅读器进行中提示**：会话工作期间阅读器末尾显示 `✻ Brewing… 40s`，秒数实时更新，完成后换成耗时行
- **阅读器完整命令**：工具调用展开时顶部显示完整命令 / 入参（调用行摘要会被截断），可选中复制；Task / WebFetch 的 prompt 也完整可见

### 修复

- **完成提示回跳**：桌面查看会话时同步清除「待关注」状态，已读的完成提示不再被后续事件冲回
- **阅读器输出重复**：工具结果展开后，收起状态的输出预览不再与完整输出重复显示

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.22] - 2026-12-06

### 新增

- **阅读器**：终端右上角新增阅读器按钮，把会话内容按 Claude Code 终端的方式渲染成网页，公式可渲染、代码带高亮，手机上可以长按复制文字、整条消息或代码块
- **阅读器翻页**：向上滚动加载更早的消息，跟随会话自动更新

### 修复

- **会话列表**：不再出现名字相同却打不开的空会话（worktree 和后台代理留下的）；worktree 里的会话归到主项目下显示，不再单列成项目
- **新项目与新会话**：首页和历史列表里出现得更及时，手机端不再出现新项目历史为空
- **阅读器**：翻到页首是工具输出时加载中断的问题；深色主题下的配色；欢迎卡片的模型名不再被留空的设置清掉
- **Win10 终端**：安装包随带新版 ConPTY，修复部分 Windows 10 设备上全屏时鼠标失效、粗体和反色显示异常

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.21] - 2026-12-02

### 新增

- **手机端复制「原文」模式**：选择复制时直接读取会话原始记录，表格、公式、代码按排版显示；长按复制得到的就是看到的文字，消息右上角可一键复制整条原文，代码块右上角一键复制代码
- **工具调用折叠**：连续的工具调用合成一行，展开可查看每次调用及其输出，出错的输出标红；思考过程、系统通知默认折叠，按需展开
- **向上加载更早消息**：阅读器里滚到顶部自动加载更早的消息，位置不跳动

### 调整

- **更稳的内容识别**：兼容更多类型的工具调用与输出；无法识别的新内容会折叠保留而不是丢失

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.20] - 2026-12-02

### 新增

- **手机快捷键面板**：新增「CC-Box」命令组，可直接新建会话、重启会话、切换标签；「光标与历史」组新增 Home、End、Ctrl+Home、Ctrl+End，可跳到行首行尾、对话开头和最新消息
- **工具条 Tab 键**：手机工具条常驻 Tab，输入命令后一键补全
- **首页关闭会话**：首页「近期会话」里运行中的会话可直接点关闭，不必先进项目
- **手机页面自动更新**：手机浏览器回到 CC-Box 时自动加载新版本，不必手动刷新

### 修复

- **手机软键盘遮挡输入框**：修复弹出软键盘后终端下方被挡、输入框不可见、打字没有回显的问题
- **近期会话名**：修复手机和浏览器首页把运行中的会话显示成项目名的问题，现在直接显示会话名
- **新项目远程不可见**：修复桌面端启动之后才新建的项目，在手机和浏览器上历史为空、会话名不显示的问题
- **插件市场安装卡住**：修复首次安装插件时弹出「选择凭据助手」窗口、无人点击导致安装卡到超时的问题
- **键盘面板与底栏重叠**：手机键盘面板打开时收起底部按钮栏，给输入留出空间
- **图标按钮不显示**：修复部分图标按钮有占位却看不见的问题

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.19] - 2026-11-30

### 新增

- **设置 · 远程管理**：设置里的「远程」重做为管理入口，已配对设备集中管理，可直接开启/停止远程访问
- **设备自动标注与重命名**：新配对的手机/浏览器按设备和浏览器自动命名（如 iPhone · Safari），点击设备名即可就地改名，失焦自动保存
- **启动页路径可复制**：启动页的项目路径支持滚动和一键复制

### 修复

- **在线状态实时刷新**：已配对设备上线、断开即时更新，不再依赖轮询
- **中继未就绪时的连接码**：中继尚未连上时默认显示局域网连接码，不再出现空白
- **远程凭证不易丢失**：远程认证成功后自动为站点申请持久化存储，降低浏览器清理数据导致需要重新扫码的情况
- **远程会话名称**：手机/浏览器端的会话列表现在显示会话名称
- **删除 Provider 二次确认**：删除 Provider 改用统一确认框，取消不会删除
- **编辑器失焦不回写**：表单模式下文本失焦提交后，不再把刚输入的内容改写成规范格式
- **手机端布局**：修复手机端设置页整体横向溢出的问题

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.18] - 2026-11-29

### 改进

## [0.17.17] - 2026-11-27

### 新增

- **微信赞赏**：设置 → 关于 新增微信赞赏码，CC-Box 免费使用，如果它帮到了你可以请作者喝杯咖啡；点击赞赏码可放大，方便手机扫码

### 修复

- **远程连接失效提示**：连接失效页改为按原因给出操作步骤（令牌失效/身份已作废/连接码无效/设备离线等），并补上「复制链接在本页面打开」的做法，不再要求输入 token
- **换新连接码免刷新**：页面已打开时拿到带新连接码的链接，直接在本页面打开即可恢复连接，不用刷新
- **刷新密钥后不再出现两台主机**：重新配对后会替换同一台电脑的旧条目；手机用旧身份连接时立即提示重新扫码

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.16] - 2026-11-27

### 调整

- **MCP/Hook 编辑器 JSON 模式**：JSON 内容与配置文件真实形态完全一致——MCP 显示「名称 + 配置」，Hook 显示「事件 + 条目」；在 JSON 里改名称即重命名、改事件即跨事件移动
- **Hook 事件可修改**：编辑已有 Hook 时事件不再锁定，表单下拉或 JSON 中直接改，保存后自动从旧事件移动到新事件
- **类型切换更干净**：表单切换 Hook 类型（如命令改 HTTP）不再残留旧类型字段

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.15] - 2026-11-24

### 新增

- **手机输入中转框**：手机终端工具条新增「输入」按钮，唤出输入框支持打字、长按粘贴与复制，一键「上屏」写入终端输入行（多行文本不逐行执行），解决手机端无法稳定粘贴的问题
- **草稿保留**：中转框关闭不丢内容，上屏后可继续在终端行编辑，支持一键清空重写

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.14] - 2026-11-23

### 修复

- **插件更新/卸载报错**：修复侧边栏插件点「更新/卸载」直接显示操作失败（ReferenceError）的问题，现已可正常更新与卸载插件
- **插件市场版本显示**：修复插件更新后市场列表仍显示旧版本号的问题（清单漏改时以插件实际版本为准）
- **日志丢失**：修复日志目录暂时不可写时当天日志整日静默丢失的问题，日志文件打开失败后会在写入时自动重试

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.13] - 2026-11-22

### 新增

- **远程窗口管理**：手机/浏览器端首页按钮升级为「窗口管理」，可查看当前打开的窗口列表、新建窗口、关闭指定窗口（关闭前需二次确认），窗口过多时也能远程清理

提示：手机/浏览器请刷新页面获取新界面；远程关闭窗口功能需要电脑端也更新到本版本后生效。

## [0.17.12] - 2026-11-18

### 新增
- **快捷键面板**：按 Claude Code 最新文档补齐常用快捷键（权限模式切换、暂存输入、图像粘贴、组合键等），并注明 macOS 用 Ctrl+C 复制选中内容而非 Cmd+C
- **插件市场**：直接显示已装版本、启用状态和「有更新」标记，详情页可一键启用 / 停用

### 修复
- **远程连接提示**：手机 / 浏览器断线时立即显示重连图标，超过 10 秒弹出提示层、超过 60 秒给出强提示；从后台回到前台会自动检测失效连接并恢复
- **手机输入法**：修复软键盘粘贴、删除和中文输入时字符或换行丢失的问题
- **插件启停**：修复项目 / 本地作用域插件状态显示错误、点启用却提示「already enabled」的问题
- **Windows 后台窗口**：插件市场、版本检查等后台调用不再闪出命令行黑窗
- **Windows 托盘**：修复更新重启或多个窗口同时启动后托盘残留多个图标的问题

提示：手机 / 浏览器请刷新页面获取新前端。

## [0.17.11] - 2026-11-10

### 修复

- **Git 自动安装失败**：修复安装 Git 时最后一步移动文件被杀毒软件短暂锁定而报「拒绝访问」的问题，现在会自动重试直到成功
- **已装的 Git 检测不到**：修复从托盘或后台拉起的新窗口发现不了刚安装的 Git（一直提示未安装）的问题，无需重启应用

## [0.17.10] - 2026-11-10

### Fixes

## [0.17.9] - 2026-11-08

### 新增

- **手机软键盘**：终端新增可切换软键盘（字母 / 数字符号 / 电脑键盘三板块），支持 Shift 上档符号、全角中文标点切换、退格长按连发；电脑键盘键帽随 Shift 与大小写动态变化
- **历史会话删除**：会话面板的历史条目新增删除按钮，原地二次确认（按钮变为红色「确认删除？」，3 秒未确认自动取消）；对话记录移入回收站保留 30 天，期间可手动找回，超期自动清理
- **会话显示名对齐 CLI**：会话列表命名与 Claude Code 完全一致（自定义名 / AI 标题 / 首条提问逐级回退），重命名实时双端同步

### 修复

- **MCP / Hook 编辑器**：修复打开编辑、切换表单/JSON 模式后未做任何修改，关闭时也提示「丢弃未保存修改」的问题
- **Provider 激活反馈**：重新激活接口现在有成功/失败提示，不再静默无响应
- **手机端按钮**：修复部分手机上会话操作按钮不显示、无法点击的问题

### 调整

- 通知弹窗底色改为不透明，不再透出下方内容
- 启动性能优化：非关键初始化与清理任务全部转入后台执行，不阻塞窗口显示

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.8] - 2026-11-03

### 新增（官网）

- **站内全文搜索**：桌面搜索框常驻 header，平板图标浮层，手机收入汉堡菜单；构建期压成语料、首次搜索才加载
- 文档页手机目录改为可折叠块；reference/docs 页支持 `?a=` 章节锚点深链（含懒加载位移重对齐）

## [0.17.7] - 2026-11-03

### 修复

- **终端报错白屏**：修复 Claude CLI 启动失败或退出时报错信息不显示、终端空白无任何提示的问题，报错原文现在会保留在终端内
- **Mac 复制**：修复 Mac 终端内选中文字后按 Cmd+C 复制无效的问题，复制内容现在能正常写入剪贴板

提示：手机/浏览器请刷新页面获取新前端。

## [0.17.6] - 2026-11-02

### 新增

- **自动更新**：检测到新版本自动下载，无窗口运行时无人值守完成安装升级；可在 `设置 → 更新 → 更多设置` 中开关
- 托盘有新版本时显示「更新到 vX」并二次确认直接更新；支持 `cc-box -h` 查看启动参数、`cc-box -V` 查看版本
- 设置页默认打开「启动」，并展示当前 Claude Code 路径、版本与配置目录（只读）
- 扩展编辑器（skills / agents / MCP / hooks）表单与源码、JSON **实时双向同步**；源码失焦时校验，格式错误给出提示并拒绝保存
- 编辑器**保留未知字段**：粘贴含自定义 frontmatter 或额外字段的配置，保存与流转不再丢失
- skills / agents / MCP 空面板新增「新建」按钮；禁用插件的组件不再出现在 hooks 列表
- 浏览器/手机页面遇到旧版桌面时提示更新桌面端，不再出现无解释的失败

### 修复

- 修复自动更新下载完成后不立即安装、要等两小时的问题
- 修复更新完成后后台服务没有自动重启的问题
- 修复托盘点「退出 CC-Box」后手动运行 `cc-box --broker` 无反应的问题
- 修复插件市场拉取失败后列表被缓存为空的问题
- 修复编辑器粘贴整段源码保存后 name 与未知字段丢失的问题
- 修复全新环境下打开插件市场看不到官方精选市场、点击添加报「不可被其他来源占用」的问题；`ccbox-market` 现在内置为默认个人市场，开箱即用

> 提示：手机/浏览器请刷新页面获取新前端。

## [0.17.2] - 2026-10-29

### Bug Fixes
- 修复界面语言为中文时环境检查页仍显示英文的问题，检查结果跟随语言设置
- 界面默认语言改为中文，全新安装无需设置即显示中文

### Features
- 新增产品官网，设置 → 关于中可直达

## [0.17.1] - 2026-10-28

### Bug Fixes
- 修复 macOS 上输入框无法用 ⌘C/⌘V/⌘X/⌘A 复制、粘贴、剪切、全选的问题（粘贴 API Key 终于不用手动输入了）
- 修复 macOS 终端里 ⌘C 无法复制选中内容、只能用 Ctrl+C 的问题；⌘V 粘贴照常可用
- 修复多窗口同时打开时，一边修改设置另一边列表闪烁刷新的问题
- 修复手机端设备列表对离线设备的误报，现在能准确显示在线/离线/令牌失效

### Features
- 手机设备列表新增设备连通性探测，点击不可达设备前就能知道原因
- 网页端部署改为完整镜像替换，更新不再残留旧文件，加载更快更稳

## [0.17.0] - 2026-10-27

### Features
- Add device-level background Broker for multi-instance remote: phone sees sessions grouped by window, controls all windows, and can spawn a window remotely when none is open.
- Add tray update notification: Broker checks for new versions every 2h and shows "Update to vX" with a red dot badge; click jumps to Settings > Update.
- Add keyboard toggle icon to the mobile quick-key bar; tapping the terminal no longer summons the soft keyboard (scroll still dismisses it).
- Add instance picker for new/restored sessions on mobile, attach-denied reason handling, and session-detached handling.
- Add Cache-Control headers for the web UI (index.html no-cache, hashed assets immutable) to prevent stale bundles after updates.

### Fixed
- Fix rpc black hole after relay device reconnects (spawn window timed out while the phone held a zombie websocket).
- Fix white terminal after refresh when another device holds control (attach denied was never surfaced).
- Fix synthesized tap mouse events triggering xterm internal focus (keyboard popping up).
- Fix provider preset ordering to use an explicit zh-CN locale (independent of machine locale).

Note: refresh the phone browser to get the new bundle. If the relay is redeployed, paired phones must re-pair.

## [0.16.10] - 2026-10-25

### Fixed
- Fix orphaned port 8747 when the hosting instance quits: clear the socket inherit flag on listener creation so spawned instances and WebView2 children can no longer hold the port hostage
- Fix race where the shared-config watchdog could kill a freshly restarted server during a concurrent re-enable, leaving the toggle on but the server dead; watchdog shutdown now runs under the remote op lock
- Extend socket-inheritance hardening to the hook server listener and stop() probe listeners
- Add multi-instance regression tests: hosted-skip takeover, stale-port error message, and enabled rollback on start failure

Note: multi-instance remote toggle is now reliable across host restarts; no phone re-pairing needed.

## [0.16.9] - 2026-10-25

### Fixed
- Fix desktop split-screen windows being misdetected as phones, which showed the QuickKeyBar and select-copy button behind the window header
- Require touch input (hover: none) on top of the 768px width for mobile layout, aligned across JS and CSS breakpoints

## [0.16.8] - 2026-10-25

### Features
- Add one-time download ticket links so files can be downloaded in WeChat and system browsers
- Add one-step remote download: direct browsers start natively, relay browsers fetch in the current page
- Show the per-file size limit at the top of the file panel

### Fixed
- Fix the remote file panel keeping the previous project directory after switching projects without opening a terminal
- Fix uploads targeting the previous project when the current project has no active terminal
- Fix stale remote service port (8747) after disabling remote access in multi-instance setups
- Fix dev:relay LAN IP detection picking virtual network interfaces on macOS

## [0.16.7] - 2026-10-24

### Features
- Hide projects from home list (confirm dialog; re-adding restores the project and its recent sessions)
- Session status dot: opening a pending session marks it read across all devices (attach clears pending, session-viewed sync)
- Relay token v2: verification moved to desktop, paired phones auto-recover after relay restart

### Fixes
- Mobile copy reader: word-wrap within view width, collapse padding spaces
- Mobile quick-key bar: tapping keys no longer toggles the soft keyboard
- Relay: client.kick on token verify failure (prevents clients-table exhaustion)

### Dev
- npm run dev:relay: one-command local relay full-link dev startup

Note: after the relay update, existing paired phones need to re-scan the pair code once (v1 tokens are retired); browser clients should hard-refresh to get the new bundle.

## [0.16.6] - 2026-10-23

### Fixed
- Fix iPhone terminal touch scrolling (unreachable due to iOS gesture takeover) by adopting xterm 6 native gestures with pixel-follow and inertia
- Fix garbage aN;NaNM sequences during inertial scrolling in mouse-reporting apps (vim/htop)
- Stop auto-rotating remote credentials on stop/start; paired devices now persist across restarts
- Restore desktop quick-key focus after sending control sequences

### Features
- Add Rotate Secret button (two-step confirm) that revokes all paired devices instantly
- Add security explanation to the remote panel; compact panel layout
- Add Enter key to the mobile quick-key toolbar

Note: relay update restarts the service; phone clients need to re-pair after update, and browsers should hard-refresh.

## [0.16.5] - 2026-10-22

### Features
- Provider common config is now a defaults layer: provider overrides win, inheritance is resolved at activation time, can be disabled or removed per provider, with one-time schema v2 migration, backups and stale-key cleanup
- Add an "Open User Config" button to the API Providers page (desktop)
- Sidebar resource toggles refresh silently in place (no list unmount / scroll loss) and show inline errors on failure; plugin toggle RPC timeout raised for slow CLI operations

### Fixed
- Fix production-build terminal freeze caused by an esbuild/xterm dead-enum minification bug; add a build-time dist safety scan
- Fix "Open User Config" doing nothing on macOS by opening local settings from Rust instead of the URL-scoped JS shell API
- Prevent empty preset credentials from overwriting valid provider/user API tokens

Note: relay/web UI should be refreshed after deployment; no OSS upload is required for this release.

## [0.16.4] - 2026-10-22

### Features
- Add reusable global toast notifications (useToast + ToastHost) with an explicit close button
- Replace blocking alert dialogs in Provider save/import flows with non-blocking toasts; add save-failure feedback
- File transfer UI: download actions on their own row, copy-path and clear-path buttons, size pre-check, relative path display

### Fixed
- Apply hover styles on file transfer controls only on pointer devices
- Document local relay testing startup commands

Note: phone clients need to re-pair after the relay update; refresh the browser to load the new bundle.

## [0.16.3] - 2026-10-22

### Features
- Add remote file transfer for browser mode: upload phone files into the session project's .cc-box-files and insert the relative path into the terminal; browse and download authorized project files with connection-aware size limits (direct 200MB, relay 20MB)

### Fixed
- Prevent silent upload corruption from partial writes and concurrent name commits
- Normalize Windows verbatim paths in file listing and upload results
- Wait for WebSocket reconnect instead of failing file transfer RPCs when the phone returns from background
- Fix release script probes failing on Windows ( is not a valid cmd.exe path, causing false "OSS incomplete" locks)

Note: phone clients should refresh the browser to load the new bundle; relay deployment is required for the updated web UI.

## [0.16.2] - 2026-10-21

### Fixed
- Fix restart closing the session instead of restarting: quiet kill no longer broadcasts session-closed, tab is kept for respawn (desktop and phone)
- Fix LAN port 8747 not released after stopping remote access on Windows: stop waits for deterministic port release and start retries through the release window

### Changed
- Release tooling: two-phase resumable release script and one-command relay deploy (npm run deploy:relay)

Note: relay update required (protocol field + new web UI); phones need to re-pair after relay restart.

## [0.16.1] - 2026-10-21

### Fixed
- Fix restart closing the session instead of restarting: quiet kill no longer broadcasts session-closed, tab is kept for respawn (desktop and phone)
- Fix LAN port 8747 not released after stopping remote access on Windows: stop waits for deterministic port release and start retries through the release window

### Changed
- Release tooling: two-phase resumable release script and one-command relay deploy (npm run deploy:relay)

Note: relay update required (protocol field + new web UI); phones need to re-pair after relay restart.

## [0.16.0] - 2026-10-21

### Features
- Sync provider presets from cc-switch: 133 vendors with 74 vendor icons, new Local category (Ollama/LM Studio/llama.cpp/vLLM), one-command resync via npm run sync:presets
- Add manual pairing-code refresh button for relay remote access (pairing a second device no longer blocked by the one-time code)
- Add app icon and apple-touch-icon for the remote web UI

### Fixed
- Fix cargo tests polluting real ~/.cc-box/config.json (theme was forced to dark on every test run)
- Fix provider card action buttons losing spacing
- Increase mobile terminal font scale from 0.75 to 0.9 for readability

## [0.15.1] - 2026-10-21

### Fixed
- Mac: blank terminal when opening or creating sessions. Claude is now spawned directly on Unix/macOS (no shell wrapper), and immediate exits are detected with the CLI's own output shown as an error message in the terminal
- Remote: get_installed_claude_version allowed over RPC (mobile CLI version page was blocked)
- Less log noise: empty project directories no longer warn on every refresh; duplicate PTY kill is silent

### Features
- Home header gains pin / snap-left / snap-right buttons (same as terminal header)
- Closed sessions appear in the recent list immediately
- Mobile web terminal: media control symbols fall back to widely-supported glyphs

## [0.15.0] - 2026-10-21

### Features
- Add global controller mutex across desktop and remote devices (takeover, revision-filtered events, full resync)
- Add terminal copy reader with logical-paragraph reflow for partial selection on touch devices
- Add single command registry (registry! macro) unifying RPC whitelist, write gating and broadcast section
- Add automatic state broadcast via #[cc_command] attribute macro at command exit
- Add frontend state sync center (section loader registry) replacing hardcoded dispatch in App.vue
- Add web-assets shared crate: relay and desktop serve Web UI from disk dir (CC_BOX_RELAY_WEB_DIR / CC_BOX_WEB_DIR) with embedded fallback, enabling frontend-only scp updates
- Set browser tab title to current project name

### Fixed
- Fix remote skill toggle showing no feedback on failure (now shows cause, e.g. directory locked by a running Claude session)
- Fix remote open-tabs residue after desktop closes a session (broadcast remote-session-closed on both explicit-close paths)
- Fix takeover mask blocking desktop title bar (window drag and controls stay available)
- Fix settings startup section overflowing on mobile widths
- Fix remote-adopted tab names falling back to project name (backfill from history by sessionId)
- Fix terminal header showing project prefix (session name only)

Note: phone clients need to re-pair after updating the relay; refresh browser to get the new bundle.

## [0.14.0] - 2026-10-19

### Features
- Run the full UI in desktop and mobile browsers over WebSocket, unified with the Tauri desktop (single UI, no separate web app)
- Add remote access via public relay (wss) with one-time phone pairing; explicit enable/disable with zero config
- Add credential rotation when re-enabling remote to revoke leaked QR access instantly
- Add symmetric takeover masks with claim-back between any clients (desktop or remote)
- Add running-session recovery after browser refresh or from new devices
- Add on-PC directory picker for adding projects from the browser
- Add mobile responsive layout: bottom icon bar, drawer panels, quick-key toolbar
- Add touch-friendly actions (buttons visible without hover on touch screens)

### Fixed
- Fix terminal grid clipped at right edge on mobile (fit addon measured padded width)
- Fix overtaken remote client silently losing output (now keeps subscription and shows mask)

### Security
- Harden relay: cross-device routing ownership checks, connection and token limits, pairing rate limiting
- Sanitize token and device keys in remote config reads

Note: phone clients need to re-pair after relay update; refresh the browser page to get the new bundle.

## [0.13.10] - 2026-09-29

### Fixed
- Fix terminal display freezing after conversation completes on some machines: IME sync no longer touches DOM in the render hot path
- Add global frontend error logging to ~/.cc-box/logs for remote diagnosis

## [0.13.9] - 2026-09-23

### Fixed
- IME candidate window now follows the terminal cursor and stays in place during composition
- Keep custom args in the sidebar after starting a session
- Use localized placeholder text for custom args inputs

## [0.13.8] - 2026-08-28

### Fixed
- Fix version list loading failure when a stale system proxy points to a dead port: all OSS requests now bypass proxies and connect directly

## [0.13.7] - 2026-08-28

### Fixed
- Fix terminal garbled text (WebGL glyph atlas corruption) by upgrading xterm.js to 6.1.0-beta.303 with the upstream atlas fix
- Remove the black bar at the terminal bottom edge
- Hide the vertical scrollbar since scrolling is handled by Claude CLI

## [0.13.6] - 2026-08-12

### Features
- Map Cmd+Z (macOS) / Ctrl+Z (Windows/Linux) to readline native undo (Ctrl+_) so users can undo input with familiar shortcuts. The original Ctrl+Z SIGTSTP suspension on Windows/Linux is intercepted to prevent accidentally pausing the Claude process.

## [0.13.5] - 2026-07-23

### Fixed
- Fix Provider activation overwriting Claude Code state fields (enabledPlugins, disabledPlugins, extraKnownMarketplaces, hooks) modified via CLI by switching to deep merge into current settings.json
- Fix terminal glyph atlas corruption by reloading WebGL renderer on tab switch instead of the periodic refresh approach that was reverted in v0.13.3
- Fix environment check failure overlay missing the custom path input and docs link that the failure message promised
- Fix Auto Install swallowing specific error messages behind a generic banner; concrete HTTP/network errors now surface per task
- Fix install stage labels rendered as raw English (fetching/downloading/extracting/...) instead of localized text
- Fix welcome screen copy describing CC-Box as 'AI-powered assistant' instead of the multi-terminal manager positioning

### Features
- Add cancel button to Auto Install with proper half-downloaded file cleanup via cancel_auto_install command
- Add custom path input on environment check failure overlay for Claude CLI / Git Bash
- Add Tauri-native system locale detection via sys-locale crate for accurate language auto-select on Windows WebView2

## [0.13.4] - 2026-07-17

### Fixed
- Revert v0.13.3 atlas corruption workaround (patchClearTextureAtlas was insufficient for the page-overflow corruption path, xtermjs/xterm.js#6038)
- Switch to a periodic full refresh (every 10s) that forces the WebGL renderer to rebuild each row's texture coordinates from the current buffer, visually covering glyph atlas corruption without triggering the cross-tab atlas pollution path that dispose+reload or clearTextureAtlas would cause

## [0.13.3] - 2026-07-16

### Fixed
- Fix multi-tab terminal garbled text caused by WebGL glyph atlas sharing (xtermjs/xterm.js#6014) by patching clearTextureAtlas to propagate model rebuild across all terminals sharing the atlas
- Remove 5-minute WebGL addon reload timer that was itself a source of cross-tab atlas pollution

## [0.13.2] - 2026-07-16

### Fixed
- Fix multi-tab terminal garbled text caused by WebGL glyph atlas sharing (xtermjs/xterm.js#6014) by patching clearTextureAtlas to propagate model rebuild to all sharing renderers
- Remove 5-minute WebGL addon reload timer that was itself polluting shared atlas across tabs

## [0.13.1] - 2026-07-03

### Features
- Drop files inside the current project now insert relative paths into the terminal

### Fixed
- Disabling a user-scope plugin now hides its skills/agents/mcp from the sidebar panels immediately

## [0.13.0] - 2026-07-02

### Features
- Add user-level enable/disable toggle for skills / agents / mcp / plugins in sidebar (move to ~/.cc-box/disabled/ for skill/agent/mcp, claude plugin enable/disable for plugin)
- Add ToggleSwitch component with disabled state greyscale rendering
- Add multi-window safety: atomic file ops + conflict detection, optimistic update with rollback on failure

### Fixed
- Fix plugins panel filtering out disabled plugins, making them impossible to re-enable from UI
- Fix plugin toggle alignment in plugin header

## [0.12.8] - 2026-06-27

### Fixed
- Fix WebGL glyph corruption after long sessions by dispose + reload entire WebGL addon every 5 minutes (xterm.js designed renderer switch path, buffer untouched)
- v0.12.7 resize(rows-1)+resize(rows) was unreliable: xterm.js Buffer.resize is not lossless on row round-trip, caused duplicate last two lines
- Fix potential black screen on GPU context loss: onContextLoss now triggers full reload instead of dispose-only

## [0.12.7] - 2026-06-27

### Fixed
- Fix WebGL glyph corruption after long sessions: trigger real term.resize (rows-1 then restore) every 5 minutes to force full renderer rebuild. This matches the user-verified resize recovery path (clearTextureAtlas + refresh was unreliable and caused page distortion).
- Restore WebGL renderer for table/box-drawing continuity (revert v0.12.4 DOM renderer that showed visible cell gaps)
- Unify terminal disposal via disposeTerminal helper to prevent timer leaks

## [0.12.6] - 2026-06-26

### Fixed
- Fix WebGL glyph corruption after long sessions: combine clearTextureAtlas + term.refresh for full redraw (clearTextureAtlas alone caused page distortion during 5-min refresh)
- Restore WebGL renderer for table/box-drawing continuity (revert v0.12.4 removal that caused visible cell gaps in DOM renderer)
- Unify terminal disposal via disposeTerminal helper to prevent atlas timer leaks

## [0.12.5] - 2026-06-26

### Fixed
- Fix long-session glyph corruption (boxes with random ASCII letters) by periodically clearing WebGL texture atlas every 5 minutes, working around @xterm/addon-webgl@0.19.0 race condition bug (xtermjs/xterm.js#4325)
- Unify terminal disposal via disposeTerminal helper to prevent atlas timer leaks across tab close / restart / unmount

### Changed
- Restore WebGL renderer for better table/box-drawing continuity (DOM renderer showed visible gaps between cells)

## [0.12.5] - 2026-06-26

### Fixed
- Fix long-session glyph corruption (boxes with random ASCII letters) by periodically clearing WebGL texture atlas every 5 minutes, working around @xterm/addon-webgl@0.19.0 race condition bug (xtermjs/xterm.js#4325)
- Unify terminal disposal via disposeTerminal helper to prevent atlas timer leaks across tab close / restart / unmount

## [0.12.4] - 2026-06-25

### Fixed
- Fix terminal mojibake on long sessions via stateful PtyDecoder (UTF-8 priority + GBK per-segment scan)
- Fix multi-byte character corruption across PTY read boundaries (incomplete UTF-8 / GBK lead bytes)
- Fix xterm.js mixed CJK/emoji rendering: enable Unicode 11 width table, add emoji font fallback
- Fix terminal bottom row clipping caused by non-integer line height (fit precision)

### Changed
- ProviderCard always shows activate button (reactivate when already active) to reapply modified config
- Simplify read_output_loop from ~100 to ~50 lines using PtyDecoder
- Remove obsolete utf8_complete_boundary and utf8_seq_len helpers

## [0.12.4] - 2026-06-25

### Fixed
- Fix terminal mojibake on long sessions via stateful PtyDecoder (UTF-8 priority + GBK per-segment scan)
- Fix multi-byte character corruption across PTY read boundaries (incomplete UTF-8 / GBK lead bytes)
- Fix xterm.js mixed CJK/emoji rendering: enable Unicode 11 width table, add emoji font fallback
- Fix terminal bottom row clipping caused by non-integer line height (fit precision)

### Changed
- ProviderCard always shows activate button (reactivate when already active) to reapply modified config
- Simplify read_output_loop from ~100 to ~50 lines using PtyDecoder
- Remove obsolete utf8_complete_boundary and utf8_seq_len helpers

## [0.12.4] - 2026-06-25

### Fixed
- Fix terminal mojibake on long sessions: replace whole-buffer GBK fallback with greedy per-character scan (UTF-8 priority + GBK per-segment), so mixed UTF-8/GBK output no longer corrupts UTF-8 content
- Fix multi-byte character corruption across PTY read boundaries via stateful PtyDecoder
- Fix utf8_complete_boundary missing mid-buffer invalid bytes that triggered spurious GBK fallback

### Changed
- Introduce stateful PtyDecoder replacing carry buffer + boundary + decode_output triplet
- Rewrite decode_output with greedy scan: ASCII fast path, UTF-8 multibyte priority, GBK double-byte fallback, U+FFFD last resort
- Simplify read_output_loop from ~100 to ~50 lines
- Remove obsolete utf8_complete_boundary and utf8_seq_len helpers

## [0.12.3] - 2026-06-25

### Fixed
- Fix terminal mojibake on mixed UTF-8/GBK output: replace whole-buffer GBK fallback with greedy scan (UTF-8 multibyte priority, GBK double-byte fallback per segment, U+FFFD last resort)
- Fix multi-byte character corruption across PTY read boundaries (incomplete UTF-8 sequences and GBK lead bytes now buffered to next read)
- Fix utf8_complete_boundary missing mid-buffer invalid bytes by replacing with stateful PtyDecoder::find_safe_boundary

### Changed
- Introduce stateful PtyDecoder replacing carry + utf8_complete_boundary + decode_output triplet
- Rewrite decode_output with platform-unified greedy scan (remove #[cfg(target_os = "windows")] branch)
- Remove unused utf8_complete_boundary and utf8_seq_len helpers
- Simplify read_output_loop from ~100 lines to ~50 lines

### Tests
- Add 17 PtyDecoder tests covering cross-read UTF-8/GBK, isolated invalid bytes, flush, deadlock prevention, performance baseline (10KB < 100ms)
- Add 5 decode_output tests covering UTF-8+GBK mixing, isolated invalid bytes, 4-byte emoji, all-platform GBK

## [0.12.2] - 2026-06-22

### Fixed
- Fix terminal mojibake: PTY output now decodes via UTF-8 with GBK fallback, resolving black-block (U+FFFD) garble from Windows Chinese subprocesses (cmd.exe, git)

## [0.12.1] - 2026-06-17

### Fixed
- Fix restart tab failing with "Could not dispose an addon that has not been loaded" error when terminal element wait timed out before term.open()

## [0.12.1] - 2026-06-17

### Fixed
- Fix restart tab failing with "Could not dispose an addon that has not been loaded" error when terminal element wait timed out before term.open()

## [0.12.1] - 2026-06-17

### Fixed
- Fix restart tab failing with "Could not dispose an addon that has not been loaded" error when terminal element wait timed out before term.open()

## [0.12.1] - 2026-06-17

### Fixed
- Fix restart tab failing with "Could not dispose an addon that has not been loaded" error when terminal element wait timed out before term.open()

## [0.12.0] - 2026-06-17

### Features
- Add Claude CLI version history: list all available versions in Settings > Update with one-click install to ~/.local/bin/
- Support canceling in-progress Claude CLI downloads with partial-file cleanup
- Reuse local cached downloads when file size matches OSS record
- Switch startup check to local-only: no HTTP request to latest.json, just read installed version
- Maintain deps/claude/versions.json in OSS via download-deps.js with full version history
- Add rebuild-claude-versions.js to reconstruct versions.json from local releases
- Show Reinstall button for in-use version, Install for others

### Changed
- Sidebar update badge no longer driven by Claude CLI updates (CC-Box app updates only)
- Rename Download to Install and Installed to In Use in Claude CLI card
- Auto-detect running Claude process before install and prompt user to terminate

## [0.11.1] - 2026-06-16

### Fixed
- Fix terminal rendering glitches (floating characters, ghost overlap, misaligned CJK text) by enabling WebGL renderer (@xterm/addon-webgl)
- Restore per-platform font fallback: declare monospace CJK fonts on Windows/Linux to prevent cell-width miscalculation
- Remove padding interference on .xterm element that caused FitAddon column count errors

## [0.11.0] - 2026-06-12

### Features
- Add dark theme support with warm color palette
- Theme syncs across GUI, terminal (xterm.js), and CodeMirror editors
- Theme preference persists to config file
- SVG icons auto-invert colors in dark mode
- Enable dark theme option in Settings > Appearance

### Fixed
- Fix hardcoded colors in SVG icons (agents, mcp) to support theming
- Fix session panel action buttons text color in dark mode
- Fix empty-state button text color consistency

## [0.11.0] - 2026-06-12

### Features
- Add dark theme support with warm color palette
- Theme syncs across GUI, terminal (xterm.js), and CodeMirror editors
- Theme preference persists to config file
- SVG icons auto-invert colors in dark mode
- Enable dark theme option in Settings > Appearance

### Fixed
- Fix hardcoded colors in SVG icons (agents, mcp) to support theming
- Fix session panel action buttons text color in dark mode
- Fix empty-state button text color consistency

## [0.10.9] - 2026-06-10

### Features
- Add closeAllTabs/closeOtherTabs buttons to session panel
- Add plugin scope MCP support with env var expansion

### Improvements
- Refactor MCP loading from subprocess to direct JSON file reading
- Faster MCP panel loading without spawning claude process

### Fixed
- Fix MCP stdio client params null issue
- Fix MCP response id matching loop
- Add env injection support for stdio MCP servers

## [0.10.8] - 2026-06-03

### Fixed
- Fix session status staying working when Claude waits for tool permission (handle permission_prompt notification)
- Fix pending state incorrectly re-triggering when user switches tabs after work completes
- Fix recap/auto-compact after Stop incorrectly restoring working state (add turnEnded guard)
- Fix wrong notification_type mapping: add both permission_prompt and worker_permission_prompt
- Fix PreCompact/PostCompact events not registered in hooks.json
- Fix missing event data extraction for tool_name, agent_id, notification_type etc.
- Fix macOS build error in platform.rs (temporary value lifetime)
- Bump plugin version to 1.1.0 with PreCompact/PostCompact support

## [0.10.8] - 2026-06-03

### Fixed
- Fix session status staying working when Claude waits for tool permission (handle permission_prompt notification)
- Fix pending state incorrectly re-triggering when user switches tabs after work completes
- Fix recap/auto-compact after Stop incorrectly restoring working state (add turnEnded guard)
- Fix wrong notification_type mapping: add both permission_prompt and worker_permission_prompt
- Fix PreCompact/PostCompact events not registered in hooks.json
- Fix missing event data extraction for tool_name, agent_id, notification_type etc.
- Fix macOS build error in platform.rs (temporary value lifetime)
- Bump plugin version to 1.1.0 with PreCompact/PostCompact support

## [0.10.8] - 2026-06-03

### Fixed
- Fix session status staying working when Claude waits for tool permission (handle permission_prompt notification)
- Fix pending state incorrectly re-triggering when user switches tabs after work completes
- Fix recap/auto-compact after Stop incorrectly restoring working state (add turnEnded guard)
- Fix wrong notification_type mapping: permission_prompt did not exist in CLI source
- Fix PreCompact/PostCompact events not registered in hooks.json
- Fix missing event data extraction for tool_name, agent_id, notification_type etc.
- Bump plugin version to 1.1.0 with PreCompact/PostCompact support

## [0.10.7] - 2026-06-03

### Fixed
- Fix session status monitoring: only idle_prompt notification ends turn, not all notifications
- Fix recap after Stop: add turnEnded guard to prevent recap/internal ops from restoring working state
- Fix pending state not cleared when user is watching the tab
- Fix permission_prompt/worker_permission_prompt notifications: now correctly set pending while waiting for user approval
- Fix notification_type mapping to match actual Claude Code CLI values

### Features
- Add PreCompact/PostCompact hook event registration and monitoring
- Add structured data extraction for all hook events (tool_name, agent_id, notification_type, etc.)
- Add 37 Rust tests and 31 TypeScript tests for hook event processing and status monitoring

## [0.10.6] - 2026-05-23

### Fixed
- Fix macOS terminal blank content caused by non-monospace CJK font in xterm fontFamily
- Fix macOS update relaunch blocked by ACL (add process plugin permission)
- Fix macOS ARM64 auto-update platform key (darwin-aarch64)

## [0.10.5] - 2026-05-23

### Fixed
- Fix macOS update relaunch blocked by ACL (add process plugin permission)
- Fix macOS ARM64 platform key in auto-update (darwin-aarch64 instead of darwin-x86_64)

## [0.10.4] - 2026-05-23

### Fixed
- Fix npm-installed Claude CLI not detected on Windows (use cmd /C to support .cmd files)
- Fix macOS Apple Silicon detected as x64 (use sysctl instead of HOSTTYPE env var)
- Fix Linux ARM64 detected as x64 (use uname -m instead of HOSTTYPE env var)
- Fix installed Claude not having highest PATH priority after update
- Implement persistent PATH on macOS/Linux (write to ~/.zshenv or ~/.bashrc)

## [0.10.3] - 2026-05-21

### Fixed
- Add CJK font fallback (Microsoft YaHei, PingFang SC, Noto Sans CJK SC) for proper Chinese character rendering in terminal

## [0.10.2] - 2026-05-20

### Fixed
- Fix duplicated arrow and plus symbols in back and add-variable buttons

### Improved
- Add dedicated Custom Provider button in preset panel category row
- Add i18n support for Custom Provider label

## [0.10.1] - 2026-05-19

### Features
- Add Claude CLI update check from OSS in settings
- Auto-check Claude CLI updates on startup with badge notification
- Detect running Claude processes before update with confirmation dialog
- Kill all PTY tabs and Claude processes before updating

## [0.10.0] - 2026-05-18

### Features
- Add Windows Explorer right-click context menu: "Open with CC-Box" on folders and "Open CC-Box Here" on directory background
- Support opening project from CLI argument (cross-platform)
- Distinguish existing vs new project when opening from context menu

### Fixed
- Fix NSIS installer hook macro names for Tauri 2 compatibility

## [0.9.3] - 2026-05-18

### Fixed
- Fix working status not restoring after permission grant or plan confirmation
- Add missing always-on-top shortcut in settings shortcuts section
- Remove unused ShortcutsModal component

## [0.9.2] - 2026-05-17

### Features
- Add always-on-top toggle with pin button in terminal header (Ctrl+Shift+T / Cmd+Shift+T)

## [0.9.1] - 2026-05-16

### Fixed
- Fix session resume from home page not opening the correct session due to watcher race condition
- Fix active tab switching to wrong tab when returning to the same project
- Fix history sessions not refreshing after new session starts

### Improved
- Refactor history sessions to per-project caching for faster project switching

## [0.9.0] - 2026-05-15

### Features
- Add one-click update with custom confirmation dialog when active PTs detected
- Add manual download button opening GitHub Releases page
- Add i18n support with Chinese/English language switching
- Add useTimeFormat composable for localized relative time display

### Fixed
- Fix session name using last message instead of first user message
- Fix history session list reloading on resume (unnecessary full reload)
- Fix UI lag when closing tabs by deleting tab before async PTY kill

## [0.7.0] - 2026-05-14

### Fixed
- Add tests for startup environment variables (frontend 5, backend 6)
- Fix Windows CI: configure MSVC linker for windows-2022 runner

## [0.6.5] - 2026-05-14

### Fixed
- Add tests for startup environment variables (frontend 5, backend 6)

## [0.6.5] - 2026-05-14

### Fixed
- Add tests for startup environment variables (frontend 5, backend 6)

## [0.6.4] - 2026-05-12

### Fixed
- Preserve user startup options (skipPermissions, customArgs) when switching projects

### Changed
- Change Claude CLI auto-install path to standard .local/bin directory

## [0.6.3] - 2026-05-12

### Fixed
- Fix update info sync between sidebar and update store on startup
- Settings panel now shows update info immediately without re-check

## [0.6.2] - 2026-05-12

### Fixed
- Fix pending status not showing on home page Recent Sessions
- Fix pending incorrectly cleared when user is on home page
- Fix pending badge showing for all projects instead of current project only
- Show working/pending status indicators on home page session list
- Improve update check error display with specific message

## [0.6.1] - 2026-05-11

### Features
- Show running status dot for active sessions in Recent Sessions
- Show running session count on projects
- Merge active tabs into Recent Sessions list

### Fixed
- Fix resume session not opening when returning to same project
- Fix clicking already-running session creating duplicate PTY
- Fix historySessions duplicate keys Vue warning
- Fix readonly computed assignment error in TerminalView

## [0.6.0] - 2026-05-11

### Features
- Add auto-install system for Claude CLI and Git portable from OSS
- Add dependency download script for OSS distribution
- Add install progress UI with cancel support
- Unified dependency management for better first-run experience

### Changed
- Improve startup checks with install detection
- Add installer module to handle downloads and PATH setup

## [0.5.2] - 2026-05-10

### Features
- Add automated release script with full workflow
- Switch update system to Alibaba Cloud OSS for better China access
- Add download cancellation support
- Unify version management from package.json

### Changed
- Remove GitHub Actions workflow (migrated to local script)
- Improve update UI with manual download and cancel options

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.7] - 2026-04-30

### Fixed

- Claude CLI not found on macOS/Linux when launched from GUI (Finder/Dock/desktop)
- GUI apps don't inherit terminal PATH, now refreshes PATH from login shell

## [0.2.5] - 2026-04-29

### Fixed

- Projects list not loading when content height is too short to trigger scroll
- Claude CLI not launching on Mac with npm installation (cli.js symlink detection)
- Claude CLI not launching when path contains spaces (Windows)
- Node.js script detection for various installation methods (exe, npm shim, cli.js)

### Added

- "Load More Projects" button for manual loading trigger
- Claude launcher type detection and caching (direct/node)
- Claude launcher type saved to config for faster startup

### Changed

- Default terminal font size changed to 12px (from 14px/10px inconsistency)
- Improved Claude CLI startup detection for multiple installation types
- Updated terminal integration and startup checks documentation

## [0.2.4] - 2026-04-29

### Added

- Alt+N/Alt+R shortcuts for new/restart session (terminal view only)
- Shortcut hints on session buttons (Alt+N, Alt+R)
- Sidebar data preload on startup (skills, agents, MCP servers, plugins)
- Spawn new app instance instead of multi-window (Ctrl+Shift+N)

### Fixed

- Terminal copy not working (Ctrl+C with selection, Ctrl+Shift+C)
- Console window flash on Windows (CREATE_NO_WINDOW flag)
- New/restart session shortcuts not triggering (event listener timing)
- Window snap shortcuts not working (arrow key lowercase)
- Sidebar data not loading on app startup

### Changed

- Refactored sidebar store to support preloaded data
- Panel components now use centralized sidebar store
- Updated keyboard shortcuts documentation

## [0.2.3] - 2026-04-28

### Added

- Keyboard shortcuts reference in docs/interaction.md
- Session rename functionality in sidebar
- Empty state UI for sessions panel

### Fixed

- Terminal instances destroyed on view switch
- Focus issues after window restoration
- Keyboard shortcut interference between views

### Changed

- Refactored keyboard shortcuts handling (capture phase)
- Improved PTY lifecycle management
- Window title updates based on project folder

## [0.2.1] - 2025-04-27

### Added

- Global settings overlay accessible from any view (welcome, projects, terminal)
- Settings button in ProjectSelectView header (next to "Projects" title)
- Use app icon in About section instead of placeholder text

### Changed

- `Ctrl+,` shortcut now opens settings from any view
- Menu bar Settings/Shortcuts works in all views (not just terminal)
- Settings panel now displayed as global overlay instead of inline in terminal view

## [0.2.0] - 2025-04-27

### Added

- Settings panel with appearance, shortcuts, startup, and about sections
- Update check functionality (check GitHub Releases for new versions)
- Clipboard-manager plugin for paste support (Ctrl+V)
- Window snap buttons (snap to left/right half of screen)
- Custom app icons (claude-color design)
- `.idea/` to gitignore for JetBrains IDE users

### Fixed

- Window decorations missing in dev mode (added `decorations: true` to config)
- Sidebar toggle not working when settings panel is open
- Removed unused `-webkit-app-region` CSS (for borderless window)

### Changed

- Right-click disabled in production build for cleaner UX
- UI color system refinements (artisan terminal theme)
- Improved sidebar panel toggle logic

## [0.1.0] - 2025-04-24

### Added

- Initial release
- Multi-terminal support with xterm.js + portable-pty
- Sidebar panels: Sessions, Skills, Agents, MCP Servers, Plugins
- Project quick launch with per-project options
- Native terminal experience (runs real Claude CLI)
- Cross-platform builds (Windows, macOS, Linux)
- CI/CD with GitHub Actions