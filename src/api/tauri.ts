// 传输层统一入口（统一管理：桌面 Tauri 与浏览器远程共用同一套封装）。
// invoke/listen 签名与 @tauri-apps/api 完全一致，下方函数体零感知运行环境。
// （箭头包装而非方法解构——remoteTransport.invoke 内部依赖 this）
import { transport, type Unlisten, type InvokeOpts, type SpawnSessionOptions } from './transport';

const invoke = <T,>(cmd: string, args?: Record<string, unknown>, opts?: InvokeOpts): Promise<T> =>
  transport.invoke<T>(cmd, args, opts);
const listen = <T,>(event: string, cb: (payload: T) => void): Promise<Unlisten> =>
  transport.listen<T>(event, cb);

// 桌面专属插件 API（浏览器模式调用会 reject；调用方负责 isTauri 守卫）
import { open } from '@tauri-apps/plugin-dialog';
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { fetchAccumulatedNotes } from '@/utils/release-notes';

export const isTauriEnv = transport.env.isTauri;
export const remoteTransportRef = transport;

// 从统一类型目录导入
import type {
  PtySpawnResult,
  PtyOutputPayload,
  PtyExitPayload,
  PtyErrorPayload,
  Project,
  SessionInfo,
  SessionDetails,
  SessionSearchResult,
  SessionMessages,
  SessionFileStamp,
  ModelEffort,
  AppConfig,
  DefaultClaudeOptions,
  ProjectConfigResult,
  AgentInfo,
  McpServerInfo,
  McpServerDetail,
  PluginInfo,
  SkillInfo,
  UpdateInfo,
  DownloadProgress,
  ClaudeCliUpdateInfo,
  ClaudeVersionEntry,
  ClaudeVersions,
  HomeData,
  CheckResult,
  HookEventPayload,
  HookStatusPayload,
  RemoteStatus,
  PairedDevice,
} from '@/types';

// 重新导出类型（保持兼容性）
export type {
  PtySpawnResult,
  PtyOutputPayload,
  PtyExitPayload,
  PtyErrorPayload,
  Project,
  SessionInfo,
  SessionDetails,
  SessionSearchResult,
  AppConfig,
  DefaultClaudeOptions,
  ProjectConfigResult,
  AgentInfo,
  McpServerInfo,
  McpServerDetail,
  PluginInfo,
  SkillInfo,
  UpdateInfo,
  DownloadProgress,
  ClaudeCliUpdateInfo,
  ClaudeVersionEntry,
  ClaudeVersions,
};

// ============================================
// PTY Operations
// ============================================

/** 与 transport.spawnSession 入参同一类型（单一正本，避免字段漂移） */
type PtySpawnOptions = SpawnSessionOptions

export const ptySpawn = async (options: PtySpawnOptions): Promise<PtySpawnResult> => {
  // 统一会话创建入口：桌面 pty_spawn / 浏览器 session.create+attach（transport 分发）
  const r = await transport.spawnSession(options);
  return { id: r.id, type: options.type, cwd: r.cwd };
};

export const ptyInput = async (id: string, data: string): Promise<boolean> => {
  return transport.sessionInput(id, data);
};

export const ptyResize = async (id: string, cols: number, rows: number): Promise<boolean> => {
  return transport.sessionResize(id, cols, rows);
};

export const ptyKill = async (id: string, quiet?: boolean): Promise<boolean> => {
  return transport.sessionKill(id, quiet);
};

export const ptyKillAll = async (): Promise<void> => {
  // 浏览器模式无此命令（系统级），静默跳过
  if (isTauriEnv) {
    await invoke<void>('pty_kill_all');
  }
};

/** 桌面端/本端接管被远程持有的会话（per-session 抢占：桌面 = pty_claim 收回，
 * 浏览器端 = 重新 attach 抢占，传实际尺寸防重置） */
export const ptyClaim = async (id: string, cols?: number, rows?: number): Promise<void> => {
  return transport.sessionClaim(id, cols, rows);
};

// ============================================
// Event Listeners (Tauri events)
// ============================================

export const onPtyOutput = (callback: (payload: PtyOutputPayload) => void): Promise<Unlisten> =>
  listen<PtyOutputPayload>('pty-output', callback);

export const onPtyExit = (callback: (payload: PtyExitPayload) => void): Promise<Unlisten> =>
  listen<PtyExitPayload>('pty-exit', callback);

/** PTY 启动/运行错误（stage 标明失败阶段），用于反哺 CLI 可用状态 */
export const onPtyError = (callback: (payload: PtyErrorPayload) => void): Promise<Unlisten> =>
  listen<PtyErrorPayload>('pty-error', callback);

/** 远程接管事件（payload 为 { id: ptyId }） */
export const onSessionTakenOver = (callback: (payload: { id: string }) => void): Promise<Unlisten> =>
  listen<{ id: string }>('session-taken-over', callback);

/** 远程归还事件（payload 为 { id: ptyId }） */
export const onSessionReclaimed = (callback: (payload: { id: string }) => void): Promise<Unlisten> =>
  listen<{ id: string }>('session-reclaimed', callback);

/** 远程（手机）新建会话事件（payload 为 { id: ptyId, data: cwd }），桌面建 tab 绑定该 PTY */
export const onRemoteSessionCreated = (callback: (payload: { id: string; data: string }) => void): Promise<Unlisten> =>
  listen<{ id: string; data: string }>('remote-session-created', callback);

/** 远程（手机）关闭会话事件（payload 为 { id: ptyId }），桌面关闭对应 Tab（用户显式关闭语义） */
export const onRemoteSessionClosed = (callback: (payload: { id: string }) => void): Promise<Unlisten> =>
  listen<{ id: string }>('remote-session-closed', callback);

/** 会话重命名双端同步（广播中转 command；两端收 session-renamed 应用同一结果）。
 * 名称唯一源 = transcript JSONL：运行中由前端注入 /rename 让 CLI 写 custom-title */
export const renameSession = (ptyId: string, name: string): Promise<void> =>
  invoke<void>('rename_session', { ptyId, name });

/** 用户已查看会话：清 Rust 侧 pending（与前端本地清除同一份状态）。非 pending 时无操作；
 * 旧桌面端无此命令时报错，调用方静默忽略 */
export const markSessionViewed = (ptyId: string): Promise<void> =>
  invoke<void>('mark_session_viewed', { ptyId });

/** 会话重命名同步事件（payload 为 { id: ptyId, data: 新名字 }），按 ptyId 应用 updateTabName */
export const onSessionRenamed = (callback: (payload: { id: string; data: string }) => void): Promise<Unlisten> =>
  listen<{ id: string; data: string }>('session-renamed', callback);

/** 会话被某端打开查看（attach，payload 为 { id: ptyId }）：pending 视为已读，各端 Tab 状态点同步清金黄 */
export const onSessionViewed = (callback: (payload: { id: string }) => void): Promise<Unlisten> =>
  listen<{ id: string }>('session-viewed', callback);

/** 已配对设备上线/断开（仅桌面；「设置-远程」设备列表据此即时刷新，不依赖轮询） */
export const onPairedDevicesChanged = (callback: () => void): Promise<Unlisten> =>
  listen<unknown>('paired-devices-changed', () => callback());

/**
 * 写命令统一状态广播（payload 为 { id: section, data: revision }）。
 * 任意端写操作（开关/Provider/配置）落盘后全端收到，按 section 权威刷新；
 * revision 单调递增，旧事件（≤ 已应用版本）应被丢弃。
 */
export const onStateChanged = (callback: (payload: { id: string; data: string }) => void): Promise<Unlisten> =>
  listen<{ id: string; data: string }>('state-changed', callback);

// Hook 监控事件
export const onHookEvent = (callback: (payload: HookEventPayload) => void): Promise<Unlisten> =>
  listen<HookEventPayload>('hook-event', callback);

/** hook 状态事件（Rust 状态机单点计算的 working/pending，前端唯一状态来源） */
export const onHookStatus = (callback: (payload: HookStatusPayload) => void): Promise<Unlisten> =>
  listen<HookStatusPayload>('hook-status', callback);

/** 插件市场 CLI 输出行（PTY 执行实时上抛）；reset=true 为整屏重置帧
 * （TUI 绝对定位重绘，前端清空重建），replace 保留给行级替换 */
export interface PluginCliOutputPayload {
  actionId: string
  step: string
  text: string
  replace: boolean
  reset?: boolean
}
export const onPluginCliOutput = (callback: (payload: PluginCliOutputPayload) => void): Promise<Unlisten> =>
  listen<PluginCliOutputPayload>('plugin-cli-output', callback);

// Menu events
export const onMenuSettings = (callback: () => void): Promise<Unlisten> =>
  listen('menu:settings', () => callback());

export const onMenuShortcuts = (callback: () => void): Promise<Unlisten> =>
  listen('menu:shortcuts', () => callback());

export const onConfigFontSize = (callback: (size: number) => void): Promise<Unlisten> =>
  listen<number>('config:fontSize', callback);

export const onTerminalRestart = (callback: (data: { cwd: string }) => void): Promise<Unlisten> =>
  listen<{ cwd: string }>('terminal:restart', callback);

// ============================================
// Projects and Sessions
// ============================================

export const getCheckResults = (): Promise<CheckResult[]> =>
  invoke<CheckResult[]>('get_check_results');

export const runChecks = (): Promise<CheckResult[]> =>
  invoke<CheckResult[]>('run_checks');

export const getHomeData = (projectLimit?: number, sessionLimit?: number): Promise<HomeData> =>
  invoke<HomeData>('get_home_data', { projectLimit, sessionLimit });

export const getProjects = (limit?: number, offset?: number): Promise<Project[]> =>
  invoke<Project[]>('get_projects', { limit, offset });

/** 隐藏项目（首页不再主动展示；写命令，广播 state-changed(projects)） */
export const hideProject = (path: string): Promise<void> =>
  invoke<void>('hide_project', { path });

/** 取消隐藏项目（重新添加该项目时恢复展示） */
export const unhideProject = (path: string): Promise<void> =>
  invoke<void>('unhide_project', { path });

/** 授权项目（打开项目 = 显式授权；远程 session.create 白名单放行新项目） */
export const authorizeProject = (path: string): Promise<void> =>
  invoke<void>('authorize_project', { path });

/** 目录浏览条目（远程端"添加项目"的目录选择器；仅子目录） */
export interface DirEntryLite {
  name: string
  path: string
  /** 修改时间（Unix 毫秒；取不到为 null） */
  modified: number | null
}

export const listDirectories = (path?: string): Promise<DirEntryLite[]> =>
  invoke<DirEntryLite[]>('list_directories', { path: path ?? null });

export const getProjectInfo = (path: string): Promise<Project | null> =>
  invoke<Project | null>('get_project_info', { path });

export const getSessions = (projectPath: string, limit?: number, offset?: number): Promise<SessionInfo[]> =>
  invoke<SessionInfo[]>('get_sessions', { projectPath, limit, offset });

export const getSessionCount = (projectPath: string): Promise<number> =>
  invoke<number>('get_session_count', { projectPath });

export const getAllRecentSessions = (limit?: number): Promise<SessionInfo[]> =>
  invoke<SessionInfo[]>('get_all_recent_sessions', { limit });

export const getSessionDetails = (projectPath: string, sessionId: string): Promise<SessionDetails | null> =>
  invoke<SessionDetails | null>('get_session_details', { projectPath, sessionId });

/** 删除历史会话：transcript 移入 ~/.cc-box 回收站（30 天后自动清理） */
export const deleteHistorySession = (projectPath: string, sessionId: string): Promise<void> =>
  invoke<void>('delete_history_session', { projectPath, sessionId });

export const searchSessionMessages = (
  projectPath: string,
  query: string,
  limit?: number,
  isRegex?: boolean
): Promise<SessionSearchResult[]> =>
  invoke<SessionSearchResult[]>('search_session_messages', { projectPath, query, limit, isRegex });

/** 会话最近的消息块（复制阅读器「原文」模式）；transcript 不存在返回 null。
 *  before = 已加载的第一条消息 id → 取它之前的若干条（向上翻页） */
export const getSessionMessages = (
  projectPath: string,
  sessionId: string,
  limit?: number,
  before?: string
): Promise<SessionMessages | null> =>
  invoke<SessionMessages | null>('get_session_messages', { projectPath, sessionId, limit, before });

/** 会话文件当前的大小与修改时间（阅读器自动跟随时轮询比对）；文件不存在返回 null */
export const getSessionFileStamp = (projectPath: string, sessionId: string): Promise<SessionFileStamp | null> =>
  invoke<SessionFileStamp | null>('get_session_file_stamp', { projectPath, sessionId });

/** 合并设置里的模型与 effort（阅读器欢迎卡片显示用）；没有设置为 null */
export const getModelEffort = (projectPath: string): Promise<ModelEffort> =>
  invoke<ModelEffort>('get_model_effort', { projectPath });

// ============================================
// Configuration
// ============================================

export const getAppConfig = (): Promise<AppConfig> =>
  invoke<AppConfig>('get_app_config');

export const updateAppConfig = (updates: Record<string, unknown>): Promise<void> =>
  invoke<void>('update_app_config', { updates });

// ============================================
// Remote
// ============================================

export const getRemoteStatus = (): Promise<RemoteStatus> =>
  invoke<RemoteStatus>('get_remote_status');

export const setRemoteEnabled = (enabled: boolean): Promise<RemoteStatus> =>
  invoke<RemoteStatus>('set_remote_enabled', { enabled });

/** 配置/停用中继（url 为空字符串 = 停用），返回最新状态 */
export const setRelayUrl = (url: string | null): Promise<RemoteStatus> =>
  invoke<RemoteStatus>('set_relay_url', { url });

/** 手动更新中继配对码（一次性码被设备消费后为下一台设备重申），返回最新状态 */
export const refreshRelayPairCode = (): Promise<RemoteStatus> =>
  invoke<RemoteStatus>('refresh_relay_pair_code');

/** 刷新访问密钥：轮换 LAN token 与中继设备身份并踢掉一切已连接设备，
 *  所有已配对设备失效须重新扫码，返回最新状态 */
export const rotateRemoteSecret = (): Promise<RemoteStatus> =>
  invoke<RemoteStatus>('rotate_remote_secret');

/** 列出已配对设备（桌面专属，设置-远程） */
export const listPairedDevices = (): Promise<PairedDevice[]> =>
  invoke<PairedDevice[]>('list_paired_devices');

/** 移除一台已配对设备并断开其连接，返回最新列表（桌面专属） */
export const removePairedDevice = (secret: string): Promise<PairedDevice[]> =>
  invoke<PairedDevice[]>('remove_paired_device', { secret });

/** 设置已配对设备的显示名（空串 = 清除，回退到自动标签），返回最新列表（桌面专属） */
export const renamePairedDevice = (secret: string, name: string): Promise<PairedDevice[]> =>
  invoke<PairedDevice[]>('rename_paired_device', { secret, name });

/** 开/关开机自启动（仅 Broker；桌面专属命令） */
export const setBrokerAutostart = (enabled: boolean): Promise<RemoteStatus> =>
  invoke<RemoteStatus>('set_broker_autostart', { enabled });

/** 更新安装前退出后台 Broker，释放可执行文件锁 */
export const prepareForUpdate = (): Promise<void> =>
  invoke<void>('prepare_for_update');

export const getDefaultClaudeOptions = (): Promise<DefaultClaudeOptions> =>
  invoke<DefaultClaudeOptions>('get_default_claude_options');

export const saveDefaultClaudeOptions = (options: Partial<DefaultClaudeOptions>): Promise<void> =>
  invoke<void>('save_default_claude_options', { options });

export const saveLastProject = (path: string): Promise<void> =>
  invoke<void>('save_last_project', { path });

export const getProjectConfig = (projectPath: string): Promise<ProjectConfigResult> =>
  invoke<ProjectConfigResult>('get_project_config', { projectPath });

export const getAllAgents = (projectPath: string): Promise<AgentInfo[]> =>
  invoke<AgentInfo[]>('get_all_agents', { projectPath });

export const getAllSkills = (projectPath: string): Promise<SkillInfo[]> =>
  invoke<SkillInfo[]>('get_all_skills', { projectPath });

export const getAllMcpServers = (projectPath: string): Promise<McpServerInfo[]> =>
  invoke<McpServerInfo[]>('get_all_mcp_servers', { projectPath });

export const getAllPlugins = (projectPath: string): Promise<PluginInfo[]> =>
  invoke<PluginInfo[]>('get_all_plugins', { projectPath });

// 切换 skill/agent/mcp/plugin 启用状态（skill/agent 支持 user|project，
// mcp 支持 user|project|local；缺省 = user，旧调用兼容）
export const setSkillEnabled = (
  name: string,
  enabled: boolean,
  sourceType?: string,
  projectPath?: string
): Promise<void> =>
  invoke<void>('set_skill_enabled', {
    name,
    enabled,
    sourceType: sourceType ?? null,
    projectPath: projectPath ?? null,
  });

export const setAgentEnabled = (
  name: string,
  enabled: boolean,
  sourceType?: string,
  projectPath?: string
): Promise<void> =>
  invoke<void>('set_agent_enabled', {
    name,
    enabled,
    sourceType: sourceType ?? null,
    projectPath: projectPath ?? null,
  });

export const setMcpServerEnabled = (
  name: string,
  enabled: boolean,
  scope?: string,
  projectPath?: string
): Promise<void> =>
  invoke<void>('set_mcp_server_enabled', {
    name,
    enabled,
    scope: scope ?? null,
    projectPath: projectPath ?? null,
  });

export const setPluginEnabled = (
  pluginId: string,
  enabled: boolean,
  /** 作用域（user/project/local）：project/local 必须带 projectPath（CLI 需在项目 cwd 执行） */
  scope?: string,
  projectPath?: string,
  actionId?: string,
): Promise<void> =>
  // 后端同步执行 `claude plugin enable/disable` 子进程，可能超过远程 rpc 默认 15s；
  // 桌面实现忽略 timeoutMs（本地 IPC 无超时）。超时会让远程先报错回滚、桌面最终成功。
  invoke<void>('set_plugin_enabled', { pluginId, enabled, scope, projectPath, actionId: actionId ?? null }, { timeoutMs: 60000 });

// ---------- Plugin 市场（浏览 + 安装管理）----------

export interface MarketplaceComponents {
  commands: string[];
  agents: string[];
  hooks: string[];
  mcpServers: string[];
  skills: string[];
  lspServers: string[];
}

export interface MarketplacePluginEntry {
  name: string;
  description?: string;
  version?: string;
  category?: string;
  tags: string[];
  components?: MarketplaceComponents;
  /** 安装量（Claude plugin-catalog-cache 的 unique_installs，列表按它降序） */
  installs?: number;
  /** 精选置顶（marketplace.json 的 ccbox.pinned） */
  pinned?: boolean;
  /** 精选排序（marketplace.json 的 ccbox.order，升序） */
  order?: number;
  /** 图标（marketplace.json 的 ccbox.icon：emoji / 短文本 / http(s) URL） */
  icon?: string;
  installed: boolean;
  enabled?: boolean;
  /** 已安装版本（plugins list 的 version；未安装为空） */
  installedVersion?: string;
  /** 市场清单版本是否比已装新（undefined/null = 任一侧缺版本，无法判定） */
  updateAvailable?: boolean | null;
  /** 各 scope 的安装明细（同插件可装在 user + 项目） */
  installations?: PluginInstallation[];
  /** 面板同视角匹配的安装位置（卸载/更新命令对准它；未安装为空） */
  matchedScope?: string | null;
  matchedProjectPath?: string | null;
}

/** 单个安装位置：scope（user/project/local）+ 启用态 + 项目路径 */
export interface PluginInstallation {
  scope: string;
  enabled: boolean;
  projectPath?: string | null;
}

export interface MarketplaceInfo {
  name: string;
  installLocation: string;
  /** 本地缓存时间（注册 = Claude lastUpdated；未注册 = CC-Box 浏览缓存拉取时间） */
  lastUpdated?: string;
  plugins: MarketplacePluginEntry[];
  loadError?: string;
  /** 来源：preset（OSS 推荐，未添加）/ user（用户添加）/ registered（仅 Claude 注册） */
  origin: 'preset' | 'user' | 'registered';
  /** 是否已注册到 Claude */
  registered: boolean;
  /** 市场来源（owner/repo、git URL、marketplace.json URL、本地路径） */
  source?: string;
  description?: string;
  /** 精选置顶（preset） */
  pinned?: boolean;
  /** 精选排序（preset，升序） */
  order?: number;
  icon?: string;
}

/** projectPath：当前项目路径——installed 徽标按 Plugins 面板同一项目视角判定 */
export const getPluginMarketplaces = (projectPath?: string): Promise<MarketplaceInfo[]> =>
  invoke<MarketplaceInfo[]>('get_plugin_marketplaces', { projectPath });

/** 推荐市场（OSS data/plugin-markets.json 热更新；离线回退本地缓存） */
export interface MarketPreset {
  name: string;
  source: string;
  description?: string;
  /** 置顶推荐 */
  pinned?: boolean;
  /** 推荐排序（升序，缺省排后） */
  order?: number;
  /** 图标：emoji / 短文本 / http(s) 图片 URL */
  icon?: string;
  /** 分类标签（展示用） */
  category?: string;
}

export const getMarketPresets = (): Promise<MarketPreset[]> =>
  invoke<MarketPreset[]>('get_market_presets');

// 市场与插件管理均为可能阻塞数十秒的 CLI 调用（clone/网络下载）。
// 上限对齐后端最坏预算：raw 全候选（每 URL 直连 20s + 代理 20s × 2 候选）
// + clone 120s ≈ 200s——前端先超时会让用户重试而后端仍在跑（叠加并发刷新）
const MARKET_TIMEOUT = { timeoutMs: 240000 };

/** 添加市场：只入 CC-Box 浏览列表（不注册 Claude）；返回清单里的市场名 */
export const addPluginMarketplace = (source: string): Promise<string> =>
  invoke<string>('add_plugin_marketplace', { source }, MARKET_TIMEOUT);

/** 移除市场：从 CC-Box 列表删除；alsoUnregister 时同时从 Claude 注销；
 * actionId：流式输出区定位键（缺省走管道一次性执行，无实时输出） */
export const removePluginMarketplace = (name: string, alsoUnregister?: boolean, actionId?: string): Promise<void> =>
  invoke<void>('remove_plugin_marketplace', { name, alsoUnregister: alsoUnregister ?? null, actionId: actionId ?? null }, MARKET_TIMEOUT);

/** 刷新市场：已注册 → Claude update；未注册 → 重拉 CC-Box 浏览缓存 */
export const refreshPluginMarketplace = (name: string, actionId?: string): Promise<void> =>
  invoke<void>('refresh_plugin_marketplace', { name, actionId: actionId ?? null }, MARKET_TIMEOUT);

/** 注册该市场（显式注册到 Claude；「卸载市场」的逆操作） */
export const registerPluginMarketplace = (name: string, actionId?: string): Promise<void> =>
  invoke<void>('register_plugin_marketplace', { name, actionId: actionId ?? null }, MARKET_TIMEOUT);

// pluginRef = name@marketplace；scope = user|project|local（project 必须带 projectPath）；
// marketSource：未注册市场安装时用于自动注册的来源
export const installPlugin = (
  pluginRef: string,
  scope: string,
  projectPath?: string,
  marketSource?: string,
  actionId?: string
): Promise<void> =>
  invoke<void>('install_plugin', { pluginRef, scope, projectPath: projectPath ?? null, marketSource: marketSource ?? null, actionId: actionId ?? null }, MARKET_TIMEOUT);

export const uninstallPlugin = (
  pluginRef: string,
  scope: string,
  projectPath?: string,
  actionId?: string
): Promise<void> =>
  invoke<void>('uninstall_plugin', { pluginRef, scope, projectPath: projectPath ?? null, actionId: actionId ?? null }, MARKET_TIMEOUT);

export const updatePlugin = (
  pluginRef: string,
  scope: string,
  projectPath?: string,
  actionId?: string
): Promise<void> =>
  invoke<void>('update_plugin', { pluginRef, scope, projectPath: projectPath ?? null, actionId: actionId ?? null }, MARKET_TIMEOUT);

// ---------- 扩展编辑（MCP / Skill / Agent / Hook 表单化新增与编辑）----------

export interface SaveMcpRequest {
  scope: 'user' | 'project' | 'local';
  name: string;
  config: Record<string, unknown>;
  projectPath?: string;
  originalName?: string;
  /** 跨作用域编辑：原作用域（不同则从旧作用域配置移除原条目） */
  originalScope?: string;
}

export interface SaveSkillRequest {
  scope: 'user' | 'project';
  name: string;
  projectPath?: string;
  originalName?: string;
  /** 跨作用域编辑：原作用域（不同则整目录 move 到新作用域） */
  originalScope?: string;
  asSource: boolean;
  description?: string;
  content: string;
}

export interface SaveAgentRequest {
  scope: 'user' | 'project';
  name: string;
  projectPath?: string;
  originalName?: string;
  /** 跨作用域编辑：原作用域（不同则文件 move 到新作用域） */
  originalScope?: string;
  asSource: boolean;
  description?: string;
  tools?: string;
  model?: string;
  content: string;
}

export interface SaveHookRequest {
  scope: 'user' | 'project' | 'local';
  event: string;
  matcher?: string;
  /** 完整 hook 对象（type: command/http/prompt/agent/mcp_tool + 各自字段） */
  hook: Record<string, unknown>;
  projectPath?: string;
  /** 编辑定位：key = 列表下发的条目键 */
  original?: { event: string; matcher?: string; key: string };
  /** 跨作用域编辑：原作用域（不同则从旧 settings 移除原条目） */
  originalScope?: string;
}

export interface HookListItem {
  event: string;
  matcher?: string;
  command?: string;
  hookType?: string;
  /** matcher 条目内命令数（>1 时禁止表单编辑，防止整条替换丢命令） */
  hookCount: number;
  timeout?: number;
  source: { type: string; label: string; path?: string };
  enabled: boolean;
  key: string;
  /** 原始作用域（停用条目启用时回到原 settings 文件） */
  scope: 'user' | 'project' | 'local';
  projectPath?: string;
  /** 原始 matcher 层条目（编辑器保留未知字段用） */
  raw?: Record<string, unknown>;
}

export const saveMcpServer = (request: SaveMcpRequest): Promise<void> =>
  invoke<void>('save_mcp_server', { request });

export const deleteMcpServer = (scope: string, name: string, projectPath?: string): Promise<void> =>
  invoke<void>('delete_mcp_server', { scope, name, projectPath: projectPath ?? null });

export const saveSkill = (request: SaveSkillRequest): Promise<string> =>
  invoke<string>('save_skill', { request });

export const deleteSkill = (scope: string, name: string, projectPath?: string): Promise<void> =>
  invoke<void>('delete_skill', { scope, name, projectPath: projectPath ?? null });

/** 返回 [source, path] */
export const getSkillSource = (
  scope: string,
  name: string,
  projectPath?: string
): Promise<[string, string]> =>
  invoke<[string, string]>('get_skill_source', { scope, name, projectPath: projectPath ?? null });

export const saveAgent = (request: SaveAgentRequest): Promise<string> =>
  invoke<string>('save_agent', { request });

export const deleteAgent = (scope: string, name: string, projectPath?: string): Promise<void> =>
  invoke<void>('delete_agent', { scope, name, projectPath: projectPath ?? null });

/** 返回 [source, path] */
export const getAgentSource = (
  scope: string,
  name: string,
  projectPath?: string
): Promise<[string, string]> =>
  invoke<[string, string]>('get_agent_source', { scope, name, projectPath: projectPath ?? null });

export const getHookList = (projectPath: string): Promise<HookListItem[]> =>
  invoke<HookListItem[]>('get_hook_list', { projectPath });

export const saveHook = (request: SaveHookRequest): Promise<void> =>
  invoke<void>('save_hook', { request });

export const deleteHook = (
  scope: string,
  event: string,
  key: string,
  projectPath?: string
): Promise<void> =>
  invoke<void>('delete_hook', {
    scope,
    event,
    key,
    projectPath: projectPath ?? null,
  });

export const setHookEnabled = (
  scope: string,
  event: string,
  key: string,
  enabled: boolean,
  projectPath?: string
): Promise<void> =>
  invoke<void>('set_hook_enabled', {
    scope,
    event,
    key,
    enabled,
    projectPath: projectPath ?? null,
  });

/** 在文件管理器中定位文件（桌面专属；远程端降级为复制路径） */
export const revealInFileManager = (path: string): Promise<void> =>
  invoke<void>('reveal_in_file_manager', { path });

export const getMcpServerDetail = (
  projectPath: string,
  serverName: string,
  forceRefresh: boolean = false
): Promise<McpServerDetail | null> =>
  invoke<McpServerDetail | null>('get_mcp_server_detail', { projectPath, serverName, forceRefresh });

// ============================================
// File Management
// ============================================

export const openInFileManager = (path: string): Promise<void> =>
  invoke<void>('open_in_file_manager', { path });

// ============================================
// File Transfer（远程浏览器模式上传/下载；传输逻辑层见 api/fileTransfer.ts）
// ============================================

export interface FileEntryLite {
  name: string;
  path: string;
  isDir: boolean;
  size?: number | null;
  modified?: number | null;
}

export interface TransferLimits {
  directMax: number;
  relayMax: number;
}

/** 慢命令超时（分块 rpc 在弱网下需超过默认 15s 的窗口） */
const FILE_RPC_TIMEOUT = 60_000;

export const fileTransferLimits = (): Promise<TransferLimits> =>
  invoke<TransferLimits>('file_transfer_limits', undefined, { timeoutMs: FILE_RPC_TIMEOUT });

export const fileList = (path: string): Promise<FileEntryLite[]> =>
  invoke<FileEntryLite[]>('file_list', { path }, { timeoutMs: FILE_RPC_TIMEOUT });

interface UploadBeginResult { uploadId: string; targetPath: string; relativePath: string; fileName: string }

export const fileUploadBegin = (ptyId: string, fileName: string, size: number): Promise<UploadBeginResult> =>
  invoke<UploadBeginResult>('file_upload_begin', { ptyId, fileName, size }, { timeoutMs: FILE_RPC_TIMEOUT });

export const fileUploadChunk = (uploadId: string, offset: number, dataB64: string): Promise<{ received: number }> =>
  invoke<{ received: number }>('file_upload_chunk', { uploadId, offset, dataB64 }, { timeoutMs: FILE_RPC_TIMEOUT });

export const fileUploadFinish = (uploadId: string): Promise<{ targetPath: string; relativePath: string }> =>
  invoke<{ targetPath: string; relativePath: string }>('file_upload_finish', { uploadId }, { timeoutMs: FILE_RPC_TIMEOUT });

export const fileUploadAbort = (uploadId: string): Promise<void> =>
  invoke<void>('file_upload_abort', { uploadId }, { timeoutMs: FILE_RPC_TIMEOUT });

interface DownloadBeginResult { downloadId: string; fileName: string; size: number; mtime?: number | null }

export const fileDownloadBegin = (path: string): Promise<DownloadBeginResult> =>
  invoke<DownloadBeginResult>('file_download_begin', { path }, { timeoutMs: FILE_RPC_TIMEOUT });

export const fileDownloadChunk = (downloadId: string, offset: number): Promise<{ dataB64: string; bytes: number; eof: boolean }> =>
  invoke<{ dataB64: string; bytes: number; eof: boolean }>('file_download_chunk', { downloadId, offset }, { timeoutMs: FILE_RPC_TIMEOUT });

export interface DownloadTicketResult {
  ticket: string;
  /** 服务端按连接类型给出：直连 /dl/<ticket>、中继 /?dl=<deviceId>.<ticket> */
  urlPath: string;
  fileName: string;
  size: number;
  expiresAt: number;
}

export const fileDownloadTicket = (path: string): Promise<DownloadTicketResult> =>
  invoke<DownloadTicketResult>('file_download_ticket', { path }, { timeoutMs: FILE_RPC_TIMEOUT });

export const fileDownloadTicketChunk = (ticket: string, offset: number): Promise<{ dataB64: string; bytes: number; eof: boolean }> =>
  invoke<{ dataB64: string; bytes: number; eof: boolean }>('file_download_ticket_chunk', { ticket, offset }, { timeoutMs: FILE_RPC_TIMEOUT });

// ============================================
// Updater (Tauri official plugin)
// ============================================

export type { Update } from '@tauri-apps/plugin-updater';
export { check, relaunch };

export const checkForUpdates = async (): Promise<UpdateInfo> => {
  const update = await check();
  if (!update) {
    return {
      version: __APP_VERSION__,
      currentVersion: __APP_VERSION__,
      hasUpdate: false,
      releaseNotes: '',
      downloadUrl: '',
      platformAsset: null,
    };
  }
  // 累加 note：跨多版本更新的用户看到中间各版变化（最新在前，最多回溯 10 版）。
  // 各版 notes 在 OSS 的 notes/<版本>.json，按当前版本区间拉取；全部失败回退 body（只有最新一版）
  const releaseNotes = await fetchAccumulatedNotes(__APP_VERSION__, update.version, update.body || '');
  return {
    version: update.version,
    currentVersion: __APP_VERSION__,
    hasUpdate: true,
    releaseNotes,
    downloadUrl: '',
    platformAsset: null,
  };
};

// ============================================
// App Instance
// ============================================

export const getAppPath = (): Promise<string> =>
  invoke<string>('get_app_path');

export const spawnNewInstance = (): Promise<void> =>
  invoke<void>('spawn_new_instance');

/** 远程「窗口管理」：关闭指定窗口（经 Broker 执行） */
export const closeInstance = (instanceId: string): Promise<void> =>
  invoke<void>('close_instance', { instanceId });

/** GUI 窗口标题变化上报 Broker（托盘窗口列表展示） */
export const updateMemberWindowTitle = (title: string): Promise<void> =>
  invoke<void>('update_window_title', { title });

/** 托盘“远程连接”：Broker 要求本窗口打开远程面板 */
export const onOpenRemotePanel = (callback: () => void): Promise<Unlisten> =>
  listen<unknown>('open-remote-panel', () => callback());

/** 前端启动时领取早于监听到达的“远程连接”请求 */
export const takePendingOpenRemote = (): Promise<boolean> =>
  invoke<boolean>('take_pending_open_remote');

/** 托盘「更新到新版本」：Broker 要求本窗口打开设置 → 更新 */
export const onOpenUpdate = (callback: () => void): Promise<Unlisten> =>
  listen<unknown>('open-update', () => callback());

/** 前端启动时领取早于监听到达的“更新”请求 */
export const takePendingOpenUpdate = (): Promise<boolean> =>
  invoke<boolean>('take_pending_open_update');

/** 更新安装失败：清除 update 抑制并恢复 Broker 连接（桌面专属） */
export const resumeBrokerConnection = (): Promise<void> =>
  invoke<void>('resume_broker_connection');

/** macOS：按焦点挂/撤原生 Edit 菜单（终端持焦时让路给 xterm 按键处理） */
export const setNativeEditMenu = (active: boolean): Promise<void> =>
  invoke<void>('set_native_edit_menu', { active });

// ============================================
// Logging
// ============================================

export const logMessage = (level: 'error' | 'warn' | 'info' | 'debug', message: string): Promise<void> =>
  invoke<void>('log_message', { level, message });

// ============================================
// Dialog (Tauri dialog plugin)
// ============================================

export const selectDirectory = async (): Promise<{ path: string } | null> => {
  const result = await open({
    directory: true,
    multiple: false,
    title: 'Select Project Directory'
  } as any);
  if (result && typeof result === 'string') {
    return { path: result };
  }
  return null;
};

// ============================================
// Dependency Installation
// ============================================

export interface ClaudeLatestInfo {
  version: string
  releaseDate: string
  platforms: Record<string, PlatformInfo>
}

export interface PlatformInfo {
  url: string
  checksum: string
  size: number
}

export interface GitLatestInfo {
  version: string
  releaseDate: string
  file: string
  url: string
  size: number
}

export interface LatestVersions {
  claude: ClaudeLatestInfo
  git?: GitLatestInfo
}

export interface InstallProgress {
  item: string        // "claude" | "git"
  stage: string       // "fetching" | "downloading" | "extracting" | "placing" | "done" | "error"
  progress: number    // 0-100
  message: string
}

export const getLatestVersions = (): Promise<LatestVersions> =>
  invoke<LatestVersions>('get_latest_versions');

export const checkInstalledVersions = (): Promise<Record<string, boolean>> =>
  invoke<Record<string, boolean>>('check_installed_versions');

export const downloadAndInstallClaude = (): Promise<void> =>
  invoke<void>('download_and_install_claude');

export const downloadAndInstallGit = (): Promise<void> =>
  invoke<void>('download_and_install_git');

// 取消正在进行的自动安装（首次启动 Auto Install 触发的）
export const cancelAutoInstall = (): Promise<boolean> =>
  invoke<boolean>('cancel_auto_install');

// 获取系统 locale（BCP-47 标签，如 "zh-CN"、"en-US"）
export const getSystemLocale = (): Promise<string> =>
  invoke<string>('get_system_locale');

export const onInstallProgress = (callback: (progress: InstallProgress) => void): Promise<Unlisten> =>
  listen<InstallProgress>('download-progress', callback);

// ============================================
// Claude CLI Update Check
// ============================================

export const checkClaudeCliUpdate = (): Promise<ClaudeCliUpdateInfo> =>
  invoke<ClaudeCliUpdateInfo>('check_claude_cli_update');

// 获取本地已安装 Claude CLI 版本号（无 HTTP）
export const getClaudeConfigDir = (): Promise<string> =>
  invoke<string>('get_claude_config_dir');

export const getInstalledClaudeVersion = (): Promise<string | null> =>
  invoke<string | null>('get_installed_claude_version');

// 设置 - 统计：Token 用量（scanning 为 true 时需轮询）
export const getUsageStats = (): Promise<UsageStats> => invoke<UsageStats>('get_usage_stats');
export type { UsageStats, UsageRange } from '@/types';
import type { UsageStats } from '@/types';

// 拉取所有支持的 Claude CLI 历史版本
export const listClaudeVersions = (): Promise<ClaudeVersions> =>
  invoke<ClaudeVersions>('list_claude_versions');

// 下载指定历史版本的 Claude CLI（返回本地保存路径）
export const downloadClaudeVersion = (version: string): Promise<string> =>
  invoke<string>('download_claude_version', { version });

// 取消指定历史版本的下载（返回是否找到活动下载并标记取消）
export const cancelClaudeVersionDownload = (version: string): Promise<boolean> =>
  invoke<boolean>('cancel_claude_download', { version });

// 把本地下载好的 Claude CLI 覆盖安装到 ~/.local/bin/
// 如果 claude 进程在运行，promise 会 reject 一个 'claude-running' 字符串
export const installClaudeVersion = (sourcePath: string, version: string): Promise<string> =>
  invoke<string>('install_claude_version', { sourcePath, version });

export const checkClaudeRunning = (): Promise<boolean> =>
  invoke<boolean>('check_claude_running');

export const killClaudeProcesses = (): Promise<void> =>
  invoke<void>('kill_claude_processes');

// 右键菜单打开目录
export const onOpenDirectory = (callback: (dir: string) => void): Promise<Unlisten> =>
  listen<string>('open-directory', callback);

// 第三方许可声明（编译期嵌入后端的只读文本；设置 → 关于）
export const getThirdPartyNotices = (): Promise<string> => invoke<string>('get_third_party_notices');