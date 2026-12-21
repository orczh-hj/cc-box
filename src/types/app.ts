// App 配置相关类型定义

export interface CheckResult {
  name: string
  passed: boolean
  /** 稳定结论码（i18n 渲染键；旧版后端可能缺失，展示时回退 message） */
  code?: string
  message: string
  detectedPath?: string
  /** 来源标记："configured"（用户配置）| "path"（PATH 检测） */
  source?: 'configured' | 'path'
  /** 动作 i18n 键（旧后端为英文展示文本） */
  action?: string
  url?: string
}

export interface HomeData {
  projects: import('./project').Project[]
  recentSessions: import('./session').SessionInfo[]
  hasMore: boolean
}

// 设置 - 统计：Token 用量（后端 stats.rs）
export interface UsageRange {
  total: number
  /** 总量 ÷ 范围内的日历天数 */
  dailyAvg: number
  /** 范围内的日历天数（「全部」= 从首个有用量的日期到今天） */
  days: number
}

export interface UsageStats {
  today: UsageRange
  week: UsageRange
  month: UsageRange
  all: UsageRange
  /** 0–23 点的日均用量（全部尺度） */
  hours: number[]
  /** 周一–周日的日均用量（全部尺度） */
  weekdays: number[]
  /** 各尺度的小时日均（0–23 点），小时图随尺度切换；hours/weekdays 为「全部」，旧前端仍可读 */
  hoursToday: number[]
  hoursWeek: number[]
  hoursMonth: number[]
  /** 各尺度的星期几日均（周一–周日），星期图随尺度切换 */
  weekdaysToday: number[]
  weekdaysWeek: number[]
  weekdaysMonth: number[]
  /** 各尺度下的项目用量（降序），项目图随尺度切换 */
  projectsToday: { path: string; total: number }[]
  projectsWeek: { path: string; total: number }[]
  projectsMonth: { path: string; total: number }[]
  projectsAll: { path: string; total: number }[]
  /** 后台仍在扫描 */
  scanning: boolean
}

export interface AppConfig {
  defaultContinue?: boolean
  defaultSkipPermissions?: boolean
  defaultCustomArgs?: string
  theme?: 'light' | 'dark'
  fontSize?: number
  autoConnectIde?: boolean
  hiddenProjects?: string[]
  lastOpenedProject?: string
  windowSize?: { width: number; height: number }
  claudeEnvVars?: Record<string, string>
  language?: string
  remote?: RemoteConfig
  /** 自动更新：有新版本时自动下载，零窗口时自动安装（缺省视为 true） */
  autoUpdate?: boolean
  /** 打赏引导（首页咖啡图标）：上次打开关于页的时间 */
  donateNudge?: { lastOpenedAt?: number }
}

export interface RemoteConfig {
  enabled?: boolean
  token?: string
  port?: number
  /** 中继服务器地址（如 https://cc.orczh.top；空 = 未启用） */
  relayUrl?: string
  deviceId?: string
  deviceKey?: string
}

/** 远程连接状态（get_remote_status 返回） */
export interface RemoteStatus {
  enabled: boolean
  port: number
  token: string
  /** 手机直连 URL（含 token fragment）；token 未生成时为空 */
  url: string
  /** 中继已启用 */
  relayEnabled: boolean
  /** 中继已连接 */
  relayConnected: boolean
  /** 中继地址（如 https://cc.orczh.top） */
  relayUrl: string
  /** 当前有效配对码（5 分钟内）；无则空 */
  relayPairCode: string
  /** 中继配对二维码内容（relayUrl + #pair=code）；无效则空 */
  relayPairUrl: string
  /** 与后台 Broker 的 IPC 是否已注册 */
  brokerConnected: boolean
  /** 旧版 CC-Box 占用设备入口：设备级多实例控制暂不可用 */
  legacyOwned: boolean
  /** 局域网监听是否正常 */
  lanRunning: boolean
  /** 局域网不可用原因（第三方占口等） */
  lanError?: string
  /** 开机自启动（仅 Broker） */
  autostart: boolean
}

/** 已配对的远程设备（设置-远程；桌面专属，远程端不可见） */
export interface PairedDevice {
  /** 配对凭证（仅供移除时回传，不展示） */
  secret: string
  /** 配对时间（Unix 毫秒）；旧配置迁移的条目为 null */
  pairedAt: number | null
  /** 最近连接时间（Unix 毫秒） */
  lastSeenAt: number | null
  /** 自动标签（浏览器连接时上报，如「iPhone · Safari」） */
  autoLabel: string | null
  /** 用户手动设置的名字（非空时优先于自动标签） */
  name: string | null
  /** 当前是否有连接在线 */
  online: boolean
}

export interface DefaultClaudeOptions {
  skipPermissions?: boolean
  customArgs?: string
}

// Claude 启动选项（前端使用）
export interface ClaudeOptions {
  resume: string
  skipPermissions: boolean
  customArgs: string
}

// 软件更新信息
export interface PlatformAsset {
  name: string
  url: string
  size: number
}

export interface UpdateInfo {
  version: string
  currentVersion: string
  hasUpdate: boolean
  releaseNotes: string
  downloadUrl: string
  platformAsset: PlatformAsset | null
}

export interface DownloadProgress {
  downloaded: number
  total: number
  percent: number
}

// Claude CLI 更新信息
export interface ClaudeCliUpdateInfo {
  installedVersion: string | null
  latestVersion: string
  hasUpdate: boolean
  notInstalled: boolean
}

// Claude CLI 单个历史版本条目
export interface ClaudeVersionEntry {
  version: string
  releaseDate: string
  platforms: Record<string, ClaudePlatformInfo>
}

// Claude CLI 版本的平台产物信息
export interface ClaudePlatformInfo {
  url: string
  checksum: string
  size: number
}

// versions.json 顶层结构
export interface ClaudeVersions {
  latest: string
  updatedAt: string
  versions: ClaudeVersionEntry[]
}
