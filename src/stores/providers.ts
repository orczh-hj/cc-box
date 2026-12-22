/**
 * Provider Store
 * API Provider 配置管理
 */
import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { uuid } from '@/utils/uuid'
import type { Provider, ProvidersConfig, CommonConfig, AppliedSettings, ImportResult, TestConnectionResult, ProviderMeta, UsageEntry } from '@/types/provider'
import {
  getProvidersConfig,
  saveProvidersConfig,
  activateProvider,
  createProvider,
  updateProvider,
  deleteProvider,
  updateProviderSortOrder,
  updateCommonConfig,
  checkCcSwitchDbExists,
  importFromCcSwitch,
  testProviderConnection,
  queryProviderUsage
} from '@/api/provider'
import { providerPresets } from '@/config/providerPresets'
import type { ProviderPreset } from '@/types/provider'
import { replaceInSettings } from '@/utils/json'
import { resolveEffective, stripEmptyCoreEnv, stripCcStateFields } from '@/utils/provider-config'
import { useSidebarStore } from '@/stores/sidebar'

/** 额度查询结果超过这个时间视为过期，下次挂载重新查询 */
const USAGE_STALE_MS = 5 * 60 * 1000

/** 不支持的稳定错误码：记住后本次运行不再重查（改了配置会清缓存重新识别） */
const USAGE_UNSUPPORTED_CODE = 'provider.usage_unsupported'

/** 鉴权失败的稳定错误码：不走「保留上次成功值」 */
const USAGE_AUTH_FAILED_CODE = 'provider.usage_auth_failed'

/** 旧版桌面 rpc 白名单拒绝时的报错（`rpc_dispatch.rs`：`command not allowed: <name>`） */
const COMMAND_NOT_ALLOWED = /^command not allowed\b/

export const useProvidersStore = defineStore('providers', () => {
  const providers = ref<Provider[]>([])
  const commonConfig = ref<CommonConfig>({
    enabled: false,
    settings: {}
  })
  const activeProviderId = ref<string | null>(null)
  const schemaVersion = ref<number>(2)
  const appliedSettings = ref<AppliedSettings>({ providerId: null, paths: [] })
  const isLoading = ref(false)
  const hasCcSwitchDb = ref(false)
  const presets = ref<ProviderPreset[]>(providerPresets)
  const usage = ref<Record<string, UsageEntry>>({})

  /** 预检 effective 配置里有没有 Key（与后端 build_activation_snapshot 同一来源）；
   *  只判断「有没有」，用哪把由后端单一实现决定。
   *  ChatGPT 订阅没有 Key，额度由 Broker 代查，不受这个预检约束 */
  function hasUsableKey(provider: Provider): boolean {
    if (provider.meta?.providerType === 'codex_oauth') return true
    const effective = resolveEffective(commonConfig.value, provider.settingsConfig, provider.meta)
    const env = effective?.env
    if (!env || typeof env !== 'object') return false
    return [env.ANTHROPIC_AUTH_TOKEN, env.ANTHROPIC_API_KEY].some(
      value => typeof value === 'string' && value.trim() !== ''
    )
  }

  /** 发起查询并落缓存。失败时若已有成功值则保留（keep-last-good），不闪成失败态 */
  async function fetchUsage(id: string) {
    const previous = usage.value[id]
    if (!previous) usage.value[id] = { state: 'loading' }

    let result = null
    let failureMessage = ''
    try {
      result = await queryProviderUsage(id)
    } catch (err) {
      failureMessage = err instanceof Error ? err.message : String(err)
    }
    // 等待期间 Provider 被编辑 / 删除：缓存已清，丢弃这次迟到的结果
    if (!usage.value[id]) return

    if (result?.success) {
      usage.value[id] = { state: 'ok', items: result.items, queriedAt: Date.now() }
      return
    }
    // 旧版桌面的 rpc 白名单不认识这个命令：按「不支持」处理，而不是当成查询失败
    // （否则新 WebUI 配旧桌面时，每张有 Key 的卡都会显示失败行）
    if (result?.code === USAGE_UNSUPPORTED_CODE || COMMAND_NOT_ALLOWED.test(failureMessage)) {
      usage.value[id] = { state: 'unsupported' }
      return
    }
    const kept = usage.value[id]
    // 鉴权失败是上游的确定答复（Key 被吊销 / 轮换），不能一直显示旧余额。
    // 显式重建字段：不把 refreshing 标记带进结果（手动刷新的反馈随本次查询结束）
    if (kept?.items?.length && result?.code !== USAGE_AUTH_FAILED_CODE) {
      usage.value[id] = { state: kept.state, items: kept.items, queriedAt: undefined }
      return
    }
    usage.value[id] = {
      state: 'failed',
      code: result?.code,
      message: failureMessage || result?.message,
      // 瞬时失败（reject）不记时间：下次挂载立刻重试，网络恢复后自愈
      queriedAt: result ? Date.now() : undefined,
    }
  }

  /** 挂载 / 进面板时调用：无缓存或已过期才查；不支持的厂商与空 Key 不查 */
  async function ensureUsage(id: string) {
    const provider = providers.value.find(p => p.id === id)
    if (!provider || !hasUsableKey(provider)) return
    const entry = usage.value[id]
    // 手动刷新在途（refreshing）：等它收尾，不再叠加自动查询
    if (entry?.state === 'unsupported' || entry?.state === 'loading' || entry?.refreshing) return
    if (entry?.queriedAt !== undefined && Date.now() - entry.queriedAt < USAGE_STALE_MS) return
    await fetchUsage(id)
  }

  /** 用户点击刷新：忽略缓存强制重查（不支持的厂商不重查；查询进行中忽略点击，不叠加请求）。
   *  已有缓存时翻 refreshing 标记做旋转反馈（行保持旧值，不闪「查询中」），结束由 fetchUsage 落缓存时清掉 */
  async function refreshUsage(id: string) {
    const provider = providers.value.find(p => p.id === id)
    if (!provider || !hasUsableKey(provider)) return
    const entry = usage.value[id]
    // 首次查询（loading）与手动刷新（refreshing）都在途：忽略点击，不叠加请求
    if (entry?.state === 'unsupported' || entry?.state === 'loading' || entry?.refreshing) return
    if (entry) usage.value[id] = { ...entry, refreshing: true }
    await fetchUsage(id)
  }

  /** Provider 被编辑 / 删除后清掉缓存，下次挂载按新配置重新识别 */
  function clearUsage(id: string) {
    delete usage.value[id]
  }

  const activeProvider = computed(() => {
    if (!activeProviderId.value) return null
    return providers.value.find(p => p.id === activeProviderId.value) || null
  })

  const providersByCategory = computed(() => {
    const grouped: Record<string, Provider[]> = {}
    for (const provider of providers.value) {
      const category = provider.category || 'custom'
      if (!grouped[category]) {
        grouped[category] = []
      }
      grouped[category].push(provider)
    }
    return grouped
  })

  async function loadProvidersConfig() {
    isLoading.value = true
    try {
      const config = await getProvidersConfig()
      // 重载前后比对：别的窗口改过的 Provider、通用配置变化 → 清掉对应额度缓存
      // （缓存按 id 记，底层配置变了它就是第二份状态）；没变的保留，进面板不重复查询
      const before = new Map(providers.value.map(p => [p.id, p]))
      const commonChanged = JSON.stringify(commonConfig.value) !== JSON.stringify(config.commonConfig)
      providers.value = config.providers
      commonConfig.value = config.commonConfig
      if (commonChanged) {
        usage.value = {}
      } else {
        for (const id of Object.keys(usage.value)) {
          const next = config.providers.find(p => p.id === id)
          if (!next || JSON.stringify(before.get(id)?.settingsConfig) !== JSON.stringify(next.settingsConfig)) {
            delete usage.value[id]
          }
        }
      }
      activeProviderId.value = config.activeProviderId
      schemaVersion.value = config.schemaVersion ?? 2
      appliedSettings.value = config.appliedSettings ?? { providerId: null, paths: [] }

      // 检测 cc-switch 数据库
      hasCcSwitchDb.value = await checkCcSwitchDbExists()
    } catch (err) {
      console.error('Failed to load providers config:', err)
    } finally {
      isLoading.value = false
    }
  }

  async function saveConfig() {
    try {
      const config: ProvidersConfig = {
        schemaVersion: schemaVersion.value,
        providers: providers.value,
        commonConfig: commonConfig.value,
        activeProviderId: activeProviderId.value,
        appliedSettings: appliedSettings.value
      }
      await saveProvidersConfig(config)
    } catch (err) {
      console.error('Failed to save providers config:', err)
    }
  }

  async function activate(id: string) {
    // 本端写回环登记：后端广播 state-changed(providers) 时状态中心跳过全量刷新；
    // appliedSettings 用命令返回值精确更新（激活会改写 settings.json 托管路径）。
    // 旧后端返回 null（无返回值协议）：守卫跳过，保持现状
    useSidebarStore().markSelfWrite('providers')
    try {
      const applied = await activateProvider(id)
      if (applied) appliedSettings.value = applied
      activeProviderId.value = id
    } catch (err) {
      useSidebarStore().cancelSelfWrite('providers')
      console.error('Failed to activate provider:', err)
      throw err
    }
  }

  /** 从预设创建本地 Provider 对象（不写入后端），编辑面板保存时才持久化 */
  function createLocalFromPreset(preset: ProviderPreset, customName?: string): Provider {
    const name = customName || preset.name
    const settingsConfig = JSON.parse(JSON.stringify(preset.settingsConfig))
    const commonConfigEnabled = true

    // 处理 templateValues（替换占位符）
    if (preset.templateValues) {
      for (const [key, valueConfig] of Object.entries(preset.templateValues)) {
        const placeholder = `\${${key}}`
        const value = valueConfig.editorValue || valueConfig.defaultValue || ''
        replaceInSettings(settingsConfig, placeholder, value)
      }
    }

    // 分层语义：通用配置不物化，激活时再与覆盖层合成（Provider 优先）。
    // 预设里的空 token/baseUrl 视为未设置，避免激活时覆盖用户现有值。
    const cleanConfig = stripEmptyCoreEnv(settingsConfig)

    // 预设的协议字段带进 meta：激活与连接测试按它决定直连还是本地代理。
    // 只写预设里有的字段，缺失不凭空补
    const meta: ProviderMeta = { commonConfigEnabled }
    if (preset.apiFormat) meta.apiFormat = preset.apiFormat
    if (preset.apiKeyField) meta.apiKeyField = preset.apiKeyField
    if (preset.providerType) meta.providerType = preset.providerType

    return {
      id: uuid(),
      name,
      settingsConfig: cleanConfig,
      websiteUrl: preset.websiteUrl,
      category: preset.category,
      createdAt: Date.now(),
      sortIndex: undefined,
      notes: undefined,
      meta,
      icon: preset.icon,
      iconColor: preset.iconColor,
      inFailoverQueue: false,
    }
  }

  /** 将新 Provider 持久化到后端，并加入 store */
  async function create(provider: Provider): Promise<Provider> {
    useSidebarStore().markSelfWrite('providers')
    try {
      const created = await createProvider(
        provider.name,
        provider.settingsConfig,
        provider.websiteUrl,
        provider.category,
        provider.icon,
        provider.iconColor,
        provider.meta
      )
      providers.value.push(created)
      return created
    } catch (err) {
      useSidebarStore().cancelSelfWrite('providers')
      throw err
    }
  }

  async function update(id: string, updates: {
    name?: string
    settingsConfig?: Record<string, any>
    notes?: string
    meta?: Partial<ProviderMeta>
  }): Promise<Provider> {
    useSidebarStore().markSelfWrite('providers')
    try {
      const provider = await updateProvider(
        id,
        updates.name,
        updates.settingsConfig,
        updates.notes,
        updates.meta
      )

      const index = providers.value.findIndex(p => p.id === id)
      if (index >= 0) {
        providers.value[index] = provider
      }
      clearUsage(id)

      return provider
    } catch (err) {
      useSidebarStore().cancelSelfWrite('providers')
      console.error('Failed to update provider:', err)
      throw err
    }
  }

  async function remove(id: string) {
    useSidebarStore().markSelfWrite('providers')
    try {
      await deleteProvider(id)
      const index = providers.value.findIndex(p => p.id === id)
      if (index >= 0) {
        providers.value.splice(index, 1)
      }
      clearUsage(id)
      if (activeProviderId.value === id) {
        activeProviderId.value = null
      }
    } catch (err) {
      useSidebarStore().cancelSelfWrite('providers')
      console.error('Failed to delete provider:', err)
      throw err
    }
  }

  async function reorder(newOrder: string[]) {
    useSidebarStore().markSelfWrite('providers')
    try {
      await updateProviderSortOrder(newOrder)

      // 更新本地排序
      const reordered: Provider[] = []
      for (const id of newOrder) {
        const provider = providers.value.find(p => p.id === id)
        if (provider) {
          reordered.push(provider)
        }
      }
      // 添加未在 newOrder 中的 Provider
      for (const provider of providers.value) {
        if (!newOrder.includes(provider.id)) {
          reordered.push(provider)
        }
      }
      providers.value = reordered
    } catch (err) {
      useSidebarStore().cancelSelfWrite('providers')
      console.error('Failed to reorder providers:', err)
    }
  }

  async function updateCommon(settings: Record<string, any>) {
    useSidebarStore().markSelfWrite('providers')
    try {
      await updateCommonConfig(true, settings)
      // 后端落盘前会剥离 CC 状态字段（hooks/enabledPlugins 等）：本地镜像
      // 用同一规则剥离，避免抑制回环后编辑器显示未被剥离的原始输入
      commonConfig.value = { enabled: true, settings: stripCcStateFields(settings) }
      // 通用配置是所有 Provider effective 的一部分：变了就全部重新查
      usage.value = {}
    } catch (err) {
      useSidebarStore().cancelSelfWrite('providers')
      console.error('Failed to update common config:', err)
      throw err
    }
    // 清掉的缓存要马上补回来：通用配置面板是覆盖层，列表不重挂、本窗口的写又被
    // 回环抑制，不主动重查的话余额行会一直空白到退出再进面板
    for (const provider of providers.value) void ensureUsage(provider.id)
    // 重新激活当前 Provider，让新的默认值写入 settings.json。
    // 激活返回更新后的 appliedSettings（托管路径），无需全量拉取；
    // 第二次写命令各登记一次回环抑制
    if (activeProviderId.value) {
      useSidebarStore().markSelfWrite('providers')
      try {
        const applied = await activateProvider(activeProviderId.value)
        if (applied) appliedSettings.value = applied
      } catch (err) {
        useSidebarStore().cancelSelfWrite('providers')
        console.error('Failed to re-activate provider after common config update:', err)
        throw err
      }
    }
  }

  async function importCcSwitch(): Promise<ImportResult> {
    try {
      const result = await importFromCcSwitch()
      if (result.count > 0) {
        await loadProvidersConfig()
      }
      return result
    } catch (err) {
      console.error('Failed to import from cc-switch:', err)
      throw err
    }
  }

  function getPresetByCategory(category?: string): ProviderPreset[] {
    if (!category) return presets.value.filter(p => !p.hidden)
    return presets.value.filter(p => p.category === category && !p.hidden)
  }

  async function testConnection(id: string): Promise<TestConnectionResult> {
    return await testProviderConnection(id)
  }

  return {
    providers,
    commonConfig,
    activeProviderId,
    appliedSettings,
    isLoading,
    hasCcSwitchDb,
    presets,
    usage,
    activeProvider,
    providersByCategory,
    loadProvidersConfig,
    saveConfig,
    activate,
    createLocalFromPreset,
    create,
    update,
    remove,
    reorder,
    updateCommon,
    importCcSwitch,
    getPresetByCategory,
    testConnection,
    ensureUsage,
    refreshUsage,
    clearUsage,
    hasUsableKey
  }
})