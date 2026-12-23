/** Provider 分类 */
export type ProviderCategory =
  | 'official'       // Anthropic 官方
  | 'cn_official'    // 国内官方（DeepSeek、智谱等）
  | 'cloud_provider' // 云服务商（AWS Bedrock、Vertex AI）
  | 'aggregator'     // API 聚合平台（OpenRouter、SiliconFlow）
  | 'third_party'    // 第三方供应商
  | 'local'          // 本机推理服务（Ollama、LM Studio 等）
  | 'custom'         // 自定义
  | 'omo'            // Oh My OpenCode
  | 'omo-slim'       // Oh My OpenCode Slim

/** API Key 字段名 */
export type ClaudeApiKeyField = 'ANTHROPIC_AUTH_TOKEN' | 'ANTHROPIC_API_KEY'

/** API 格式 */
export type ClaudeApiFormat =
  | 'anthropic'        // 原生 Anthropic Messages API
  | 'openai_chat'      // OpenAI Chat Completions 格式
  | 'openai_responses' // OpenAI Responses API 格式
  | 'gemini_native'    // Gemini Native API 格式

/** Provider 元数据（完全兼容 cc-switch ProviderMeta，22 个字段） */
export interface ProviderMeta {
  commonConfigEnabled?: boolean
  /** 显式屏蔽的通用配置继承路径（JSON Pointer，如 /env/FOO） */
  commonConfigRemoved?: string[]
  endpointAutoSelect?: boolean
  apiFormat?: string
  apiKeyField?: string
  isFullUrl?: boolean
  providerType?: string
  costMultiplier?: string
  pricingModelSource?: string
  limitDailyUsd?: string
  limitMonthlyUsd?: string
  isPartner?: boolean
  partnerPromotionKey?: string
  testConfig?: Record<string, any>
  usageScript?: Record<string, any>
  authBinding?: Record<string, any>
  promptCacheKey?: string
  codexFastMode?: boolean
  liveConfigManaged?: boolean
  githubAccountId?: string
  customEndpoints?: Record<string, any>
}

/** Provider 实例（完全兼容 cc-switch Provider） */
export interface Provider {
  id: string
  name: string
  settingsConfig: Record<string, any>
  websiteUrl?: string
  category?: string                   // 字符串类型，与 cc-switch 一致
  createdAt?: number
  sortIndex?: number
  notes?: string
  meta?: ProviderMeta
  icon?: string
  iconColor?: string
  inFailoverQueue: boolean            // 非可选，默认 false
}

/** 模板变量配置（用于预设中的动态替换） */
export interface TemplateValueConfig {
  label: string
  placeholder: string
  defaultValue?: string
  editorValue: string
}

/** Provider 预设模板 */
export interface ProviderPreset {
  name: string
  nameKey?: string
  websiteUrl: string
  apiKeyUrl?: string
  settingsConfig: Record<string, any>
  isOfficial?: boolean
  isPartner?: boolean
  partnerPromotionKey?: string
  category?: ProviderCategory
  apiKeyField?: ClaudeApiKeyField
  templateValues?: Record<string, TemplateValueConfig>
  endpointCandidates?: string[]
  icon?: string
  iconColor?: string
  apiFormat?: ClaudeApiFormat
  providerType?: string
  requiresOAuth?: boolean
  hidden?: boolean
  modelsUrl?: string
}

/** 通用配置片段 */
export interface CommonConfig {
  enabled: boolean
  settings: Record<string, any>
}

/** 上次激活写入 settings.json 的托管路径 */
export interface AppliedSettings {
  providerId: string | null
  paths: string[]
}

/** Provider 配置文件结构 */
export interface ProvidersConfig {
  /** 1 = 旧版物化语义；2 = 分层存储（通用默认 + Provider 覆盖） */
  schemaVersion?: number
  providers: Provider[]
  commonConfig: CommonConfig
  activeProviderId: string | null
  appliedSettings?: AppliedSettings
}

/** 导入结果 */
export interface ImportResult {
  count: number
  importedCommonConfig: boolean
  activeProviderName: string | null
}

/** 测试连接结果：`code` 是稳定错误码（成功为 "ok"），前端按 locale 渲染；`message` 是后端文字 */
export interface TestConnectionResult {
  success: boolean
  message: string
  code?: string
  latencyMs: number | null
}

/**
 * 额度查询的单条行，与 Rust `provider_usage::UsageItem`（serde tag=kind, camelCase）同构。
 * 后端加厂商不改这个结构；`percent` 由套餐档位类产生
 */
export type UsageItem =
  | {
      kind: 'amount'
      /** 后端给的行标签（厂商名 / 币种 / "88API Key"），前端原样显示 */
      label: string | null
      remaining: number | null
      total: number | null
      used: number | null
      unit: string | null
    }
  | {
      kind: 'percent'
      label: string | null
      /** 已用百分比 */
      utilization: number
      resetsAt?: string
      /** 周期总时长（秒）：与 resetsAt 一起算「已过时间占比」，判定消耗是否比时间快 */
      windowSeconds?: number
      usedAmount?: number
      totalAmount?: number
      amountUnit?: string
    }
  | {
      /** 该类别查询失败（其余类别的行照常显示） */
      kind: 'invalid'
      label?: string
      message: string
    }

/** 额度查询结果：`success:false` 时 `code` 是稳定错误码（`provider.usage_*`） */
export interface UsageResult {
  success: boolean
  items: UsageItem[]
  code?: string
  message?: string
}

/** 单个 Provider 的额度缓存（providers store 里，纯内存、不落盘） */
export interface UsageEntry {
  state: 'loading' | 'ok' | 'failed' | 'unsupported'
  items?: UsageItem[]
  code?: string
  message?: string
  /** 最近一次出结果的时间；保留上次成功值时清空，让下次挂载立刻重试 */
  queriedAt?: number
  /** 手动刷新进行中：已有缓存时不翻成 loading（行保持旧值），图标靠它旋转；查询结束即清 */
  refreshing?: boolean
}

/** ChatGPT（Codex）登录的公开状态：不含任何令牌，可下发到远程 Web UI */
export interface CodexOAuthPublicStatus {
  loggedIn: boolean
  /** 刷新令牌被明确拒绝，需要重新登录（账号仍保留） */
  needsRelogin: boolean
  accountId: string | null
  workspaceId: string | null
  email: string | null
  authenticatedAtMs: number | null
  /** 进行中的登录流程。`phase` 缺省（旧桌面）按「等授权」理解 */
  flow: {
    id: string
    expiresAtMs: number
    /** `authorizing` 等浏览器授权；`exchanging` 授权已收到、正在连接 OpenAI 换 token（网络不通时自动重试） */
    phase?: 'authorizing' | 'exchanging'
  } | null
}

/** 启动 ChatGPT 登录的结果：授权链接只在这里出现一次 */
export interface CodexOauthStarted {
  flowId: string
  authorizationUrl: string
  expiresAtMs: number
}
