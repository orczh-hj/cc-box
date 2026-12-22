import { setActivePinia, createPinia } from 'pinia'
import { beforeEach, describe, it, expect, vi } from 'vitest'
import { queryProviderUsage } from '@/api/provider'
import { useProvidersStore } from '@/stores/providers'
import type { Provider, UsageItem, UsageResult } from '@/types/provider'

// Mock @/api/provider：只关心 queryProviderUsage 的调用与返回
vi.mock('@/api/provider', () => ({
  getProvidersConfig: vi.fn(),
  saveProvidersConfig: vi.fn(),
  activateProvider: vi.fn(),
  createProvider: vi.fn(),
  updateProvider: vi.fn(),
  deleteProvider: vi.fn(),
  updateProviderSortOrder: vi.fn(),
  updateCommonConfig: vi.fn(),
  checkCcSwitchDbExists: vi.fn(),
  importFromCcSwitch: vi.fn(),
  testProviderConnection: vi.fn(),
  queryProviderUsage: vi.fn(),
}))

vi.mock('@/config/providerPresets', () => ({
  providerPresets: [],
}))

vi.mock('@/stores/sidebar', () => ({
  useSidebarStore: () => ({
    markSelfWrite: vi.fn(),
    cancelSelfWrite: vi.fn(),
  }),
}))

const mockedQuery = vi.mocked(queryProviderUsage)

const AMOUNT_ITEM: UsageItem = {
  kind: 'amount',
  label: 'DeepSeek',
  remaining: 12.34,
  total: null,
  used: null,
  unit: 'CNY',
}

const OK_RESULT: UsageResult = { success: true, items: [AMOUNT_ITEM] }

const UNSUPPORTED: UsageResult = {
  success: false,
  items: [],
  code: 'provider.usage_unsupported',
}

const HTTP_500: UsageResult = {
  success: false,
  items: [],
  code: 'provider.usage_http_error',
  message: 'API error (HTTP 500)',
}

/** 带 Key 的厂商卡（后端按 base_url 识别，前端只预检 Key 是否存在） */
function deepseekProvider(id: string, key = 'sk-test'): Provider {
  return {
    id,
    name: `Provider-${id}`,
    settingsConfig: {
      env: {
        ANTHROPIC_BASE_URL: 'https://api.deepseek.com',
        ANTHROPIC_AUTH_TOKEN: key,
      },
    },
    createdAt: Date.now(),
    inFailoverQueue: false,
  }
}

beforeEach(() => {
  setActivePinia(createPinia())
  mockedQuery.mockReset()
  vi.restoreAllMocks()
})

const MINUTE = 60 * 1000

// ---------- 首次查询与缓存 ----------

describe('ensureUsage 首次查询', () => {
  // 首次查询 → ok 且 items 入缓存；5 分钟内再次调用不重复 invoke
  it('ProviderUsage_StoreFirstQuery_001', async () => {
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]

    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('ok')
    expect(store.usage.p1.items).toEqual([AMOUNT_ITEM])
    expect(mockedQuery).toHaveBeenCalledTimes(1)

    await store.ensureUsage('p1')
    expect(mockedQuery).toHaveBeenCalledTimes(1)
  })

  // 超过 5 分钟后再次挂载 → 重新查询
  it('ProviderUsage_StoreStale_002', async () => {
    mockedQuery.mockResolvedValue(OK_RESULT)
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    await store.ensureUsage('p1')

    const start = Date.now()
    const spy = vi.spyOn(Date, 'now').mockReturnValue(start + 6 * MINUTE)
    await store.ensureUsage('p1')
    spy.mockRestore()

    expect(mockedQuery).toHaveBeenCalledTimes(2)
  })
})

// ---------- unsupported 记忆 ----------

describe('ensureUsage 不支持的厂商', () => {
  // 后端返回 usage_unsupported → state=unsupported；之后不再 invoke（即使过了 stale 窗口）
  it('ProviderUsage_StoreUnsupported_003', async () => {
    mockedQuery.mockResolvedValueOnce(UNSUPPORTED)
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]

    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('unsupported')

    const start = Date.now()
    const spy = vi.spyOn(Date, 'now').mockReturnValue(start + 60 * MINUTE)
    await store.ensureUsage('p1')
    await store.refreshUsage('p1')
    spy.mockRestore()

    expect(mockedQuery).toHaveBeenCalledTimes(1)
  })
})

// ---------- keep-last-good（Review Focus 5） ----------

describe('已有成功值时的失败', () => {
  // 已有 ok 数据 + 瞬时 reject → 保留旧 items，state 仍 ok
  it('ProviderUsage_StoreKeepLastGood_004', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')

    mockedQuery.mockRejectedValueOnce(new Error('network timeout'))
    await store.refreshUsage('p1')

    expect(mockedQuery).toHaveBeenCalledTimes(2)
    expect(store.usage.p1.state).toBe('ok')
    expect(store.usage.p1.items).toEqual([AMOUNT_ITEM])
  })

  // 已有 ok 数据 + 上游偶发 5xx（success:false）→ 同样保留旧值，不闪成失败态
  it('ProviderUsage_StoreKeepLastGoodOn5xx_005', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')

    mockedQuery.mockResolvedValueOnce(HTTP_500)
    await store.refreshUsage('p1')

    expect(mockedQuery).toHaveBeenCalledTimes(2)
    expect(store.usage.p1.state).toBe('ok')
    expect(store.usage.p1.items).toEqual([AMOUNT_ITEM])
  })

  // keep-last-good 后保持 stale：下次挂载立刻重试，而不是再等 5 分钟
  it('ProviderUsage_StoreRetryAfterKeep_006', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')
    mockedQuery.mockRejectedValueOnce(new Error('timeout'))
    await store.refreshUsage('p1')

    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')

    expect(mockedQuery).toHaveBeenCalledTimes(3)
  })

  // 手动刷新的旋转反馈：已有缓存时点击也要能看见——refreshing 在查询期间为 true，
  // 结束（无论成败）清掉；期间旧值保持显示，不闪「查询中」、不清缓存
  it('ProviderUsage_StoreRefreshingFlag_010', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')
    expect(store.usage.p1.refreshing).toBeFalsy()

    let resolveQuery!: (v: UsageResult) => void
    mockedQuery.mockImplementationOnce(() => new Promise<UsageResult>(resolve => { resolveQuery = resolve }))
    const promise = store.refreshUsage('p1')
    expect(store.usage.p1.refreshing).toBe(true)
    expect(store.usage.p1.items).toEqual([AMOUNT_ITEM]) // 旧值保持显示
    // 在途时再点：忽略，不叠加请求
    await store.refreshUsage('p1')
    expect(mockedQuery).toHaveBeenCalledTimes(2)
    // 在途时切走再切回面板（缓存已过 stale 窗口）：同样等刷新收尾，不叠加
    const spy = vi.spyOn(Date, 'now').mockReturnValue(Date.now() + 60 * MINUTE)
    await store.ensureUsage('p1')
    spy.mockRestore()
    expect(mockedQuery).toHaveBeenCalledTimes(2)
    resolveQuery(OK_RESULT)
    await promise
    expect(store.usage.p1.refreshing).toBeFalsy()
    expect(store.usage.p1.state).toBe('ok')

    // 失败同样清标记，keep-last-good 旧值保留且无 refreshing 残留
    mockedQuery.mockRejectedValueOnce(new Error('timeout'))
    await store.refreshUsage('p1')
    expect(store.usage.p1.refreshing).toBeFalsy()
    expect(store.usage.p1.state).toBe('ok')
    expect(store.usage.p1.items).toEqual([AMOUNT_ITEM])
  })
})

// ---------- 首次即失败 ----------

describe('首次查询失败', () => {
  // 首次 reject → state=failed，保留错误文案；refresh 可重试
  it('ProviderUsage_StoreFirstFail_007', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockRejectedValueOnce(new Error('network down'))
    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('failed')
    expect(store.usage.p1.message).toContain('network down')

    mockedQuery.mockResolvedValueOnce(HTTP_500)
    await store.refreshUsage('p1')
    expect(store.usage.p1.state).toBe('failed')
    expect(store.usage.p1.code).toBe('provider.usage_http_error')
    expect(store.usage.p1.message).toBe('API error (HTTP 500)')

    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.refreshUsage('p1')
    expect(store.usage.p1.state).toBe('ok')
  })
})

// ---------- 空 Key 预检（Review Focus 3） ----------

describe('空 Key 预检', () => {
  // AUTH_TOKEN / API_KEY 都为空或缺失 → ensureUsage 直接返回，从不 invoke、不写状态
  it('ProviderUsage_StoreEmptyKey_008', async () => {
    const store = useProvidersStore()
    const emptyToken = deepseekProvider('p1', '')
    const noEnv: Provider = {
      ...deepseekProvider('p2'),
      settingsConfig: {},
    }
    // 只有 API_KEY 有值也算有 Key
    const apiKeyOnly: Provider = {
      ...deepseekProvider('p3', ''),
      settingsConfig: {
        env: { ANTHROPIC_BASE_URL: 'https://api.deepseek.com', ANTHROPIC_API_KEY: 'sk-x' },
      },
    }
    store.providers = [emptyToken, noEnv, apiKeyOnly]

    await store.ensureUsage('p1')
    await store.ensureUsage('p2')
    await store.ensureUsage('p3')

    expect(mockedQuery).toHaveBeenCalledTimes(1)
    expect(store.usage.p1).toBeUndefined()
    expect(store.usage.p2).toBeUndefined()
    expect(mockedQuery).toHaveBeenCalledWith('p3')
  })

  // 不在列表里的 id → 不 invoke
  it('ProviderUsage_StoreUnknownId_009', async () => {
    const store = useProvidersStore()
    await store.ensureUsage('ghost')
    expect(mockedQuery).not.toHaveBeenCalled()
  })

  // Key 与地址取 effective（通用配置 + 覆盖层），与后端同一来源：
  // Provider 覆盖层没有 Key、通用配置里有 → 仍发起查询
  it('ProviderUsage_StoreKeyFromEffective_012', async () => {
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    const store = useProvidersStore()
    store.commonConfig = {
      enabled: true,
      settings: {
        env: {
          ANTHROPIC_BASE_URL: 'https://api.deepseek.com',
          ANTHROPIC_AUTH_TOKEN: 'sk-common',
        },
      },
    }
    store.providers = [{ ...deepseekProvider('p1'), settingsConfig: { model: 'deepseek-chat' } }]

    await store.ensureUsage('p1')

    expect(mockedQuery).toHaveBeenCalledWith('p1')
    expect(store.usage.p1.state).toBe('ok')
  })
})

// ---------- 编辑 / 删除后清缓存 ----------

describe('清缓存', () => {
  // remove(id) 后 usage[id] 被清除，下次挂载重新查询
  it('ProviderUsage_StoreClearOnRemove_010', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(UNSUPPORTED)
    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('unsupported')

    await store.remove('p1')
    expect(store.usage.p1).toBeUndefined()
  })

  // update(id) 改了 base_url 后：原先 unsupported 的记忆被清掉，重新识别
  it('ProviderUsage_StoreClearOnUpdate_011', async () => {
    const { updateProvider } = await import('@/api/provider')
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(UNSUPPORTED)
    await store.ensureUsage('p1')

    const updated = deepseekProvider('p1')
    vi.mocked(updateProvider).mockResolvedValueOnce(updated)
    await store.update('p1', { settingsConfig: updated.settingsConfig })

    expect(store.usage.p1).toBeUndefined()
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('ok')
  })
})

// ---------- 其他窗口改了配置（state-changed 触发重载） ----------

describe('重载配置后的缓存', () => {
  // 重载后某 Provider 的配置变了（别的窗口改了 base_url / Key）→ 该条缓存清掉；
  // 没变的 Provider 保留缓存（进面板就重载，不能一重载全清）
  it('ProviderUsage_StoreClearOnReload_013', async () => {
    const { getProvidersConfig } = await import('@/api/provider')
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1'), deepseekProvider('p2')]
    mockedQuery.mockResolvedValue(UNSUPPORTED)
    await store.ensureUsage('p1')
    mockedQuery.mockResolvedValue(OK_RESULT)
    await store.ensureUsage('p2')

    // p1 在别处把地址改成不支持的中转站；p2 原样
    const reloadedP1 = deepseekProvider('p1')
    reloadedP1.settingsConfig.env.ANTHROPIC_BASE_URL = 'https://relay.example.com'
    vi.mocked(getProvidersConfig).mockResolvedValueOnce({
      schemaVersion: 2,
      providers: [reloadedP1, deepseekProvider('p2')],
      commonConfig: { enabled: false, settings: {} },
      activeProviderId: null,
      appliedSettings: { providerId: null, paths: [] },
    })
    await store.loadProvidersConfig()

    expect(store.usage.p1).toBeUndefined()
    expect(store.usage.p2?.state).toBe('ok')
  })

  // 配置完全没变的重载（每次进面板）→ 缓存原样保留，不重复 invoke
  it('ProviderUsage_StoreKeepOnSameReload_014', async () => {
    const { getProvidersConfig } = await import('@/api/provider')
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    store.commonConfig = { enabled: false, settings: {} }
    mockedQuery.mockResolvedValue(OK_RESULT)
    await store.ensureUsage('p1')
    expect(mockedQuery).toHaveBeenCalledTimes(1)

    vi.mocked(getProvidersConfig).mockResolvedValueOnce({
      schemaVersion: 2,
      providers: [deepseekProvider('p1')],
      commonConfig: { enabled: false, settings: {} },
      activeProviderId: null,
      appliedSettings: { providerId: null, paths: [] },
    })
    await store.loadProvidersConfig()
    await store.ensureUsage('p1')

    expect(store.usage.p1?.state).toBe('ok')
    expect(mockedQuery).toHaveBeenCalledTimes(1)
  })

  // 通用配置变了（影响所有 Provider 的 effective）→ 缓存全部作废并立刻重查：
  // 连「不支持」的记忆也清掉（地址可能刚被通用配置改成了可查的厂商）
  // （观测点只能是查询函数：store 内部调用不走 store 上的属性，spy 拦不到）
  it('ProviderUsage_StoreClearOnCommonChange_015', async () => {
    const { updateCommonConfig } = await import('@/api/provider')
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(UNSUPPORTED)
    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('unsupported')

    mockedQuery.mockResolvedValue(OK_RESULT)
    vi.mocked(updateCommonConfig).mockResolvedValueOnce(undefined)
    await store.updateCommon({ env: { CLAUDE_CODE_SCROLL_SPEED: '5' } })

    expect(mockedQuery).toHaveBeenCalledTimes(2)
    expect(store.usage.p1.state).toBe('ok')
  })

  // 重查覆盖所有 Provider：通用配置面板是覆盖层，列表不重挂、本窗口的写又被回环抑制，
  // 不主动重查的话所有余额行会一直空白到退出再进面板
  it('ProviderUsage_StoreRequeryAfterCommonChange_016', async () => {
    const { updateCommonConfig } = await import('@/api/provider')
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1'), deepseekProvider('p2')]
    // 两张卡都有 5 分钟内的新鲜缓存：正常情况下 ensureUsage 会跳过它们
    store.usage = {
      p1: { state: 'ok', items: [AMOUNT_ITEM], queriedAt: Date.now() },
      p2: { state: 'ok', items: [AMOUNT_ITEM], queriedAt: Date.now() },
    }
    mockedQuery.mockResolvedValue(OK_RESULT)

    vi.mocked(updateCommonConfig).mockResolvedValueOnce(undefined)
    await store.updateCommon({ env: { CLAUDE_CODE_SCROLL_SPEED: '5' } })

    expect(mockedQuery).toHaveBeenCalledTimes(2)
    expect(mockedQuery).toHaveBeenCalledWith('p1')
    expect(mockedQuery).toHaveBeenCalledWith('p2')
  })
})

// ---------- 兼容：新 WebUI + 旧桌面 ----------

describe('旧桌面不认识这个命令', () => {
  // 旧版桌面的 rpc 白名单拒绝（command not allowed）→ 记成 unsupported、不再显示、不再重查；
  // 不能当成查询失败——否则每张有 Key 的卡（含中转站卡）都会显示失败行
  it('ProviderUsage_StoreCommandNotAllowed_017', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockRejectedValueOnce(new Error('command not allowed: query_provider_usage'))

    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('unsupported')

    await store.ensureUsage('p1')
    await store.refreshUsage('p1')
    expect(mockedQuery).toHaveBeenCalledTimes(1)
  })
})

// ---------- 失败后的自愈 ----------

describe('首次失败', () => {
  // 首次就遇到瞬时失败（开机早于代理就绪是常态）→ 失败行，但不记时间戳：
  // 网络恢复后重进面板立刻重试，而不是等 5 分钟
  it('ProviderUsage_StoreTransientRetriesOnNextMount_018', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockRejectedValueOnce(new Error('Network error: timeout'))
    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('failed')
    expect(store.usage.p1.queriedAt).toBeUndefined()

    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('ok')
    expect(mockedQuery).toHaveBeenCalledTimes(2)
  })

  // 鉴权失败（401/403）是上游的确定答复，不是抖动：Key 被吊销 / 轮换后不能一直显示旧余额
  it('ProviderUsage_StoreAuthFailureOverridesLastGood_019', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    await store.ensureUsage('p1')

    mockedQuery.mockResolvedValueOnce({
      success: false,
      items: [],
      code: 'provider.usage_auth_failed',
      message: 'Authentication failed (HTTP 401)',
    })
    await store.refreshUsage('p1')

    expect(store.usage.p1.state).toBe('failed')
    expect(store.usage.p1.code).toBe('provider.usage_auth_failed')
    expect(store.usage.p1.items).toBeUndefined()
  })

  // ChatGPT 订阅的 Provider 没有 Key：不受「空 Key 不查」预检约束，额度由 Broker 代查
  it('ProviderUsage_StoreCodexNeedsNoKey_021', async () => {
    const codex: Provider = {
      ...deepseekProvider('p1', ''),
      settingsConfig: {},
      meta: { commonConfigEnabled: true, providerType: 'codex_oauth' },
    }
    mockedQuery.mockResolvedValueOnce(OK_RESULT)
    const store = useProvidersStore()
    store.providers = [codex]

    await store.ensureUsage('p1')

    expect(mockedQuery).toHaveBeenCalledWith('p1')
    expect(store.usage.p1.state).toBe('ok')
  })

  // 查询进行中再次点击刷新不叠加请求（与 cc-switch 同规则：进行中忽略点击）
  it('ProviderUsage_StoreRefreshIgnoredWhileLoading_020', async () => {
    const store = useProvidersStore()
    store.providers = [deepseekProvider('p1')]
    let resolveFirst!: (value: UsageResult) => void
    mockedQuery.mockReturnValueOnce(new Promise<UsageResult>(resolve => { resolveFirst = resolve }))
    const first = store.ensureUsage('p1')
    expect(store.usage.p1.state).toBe('loading')

    await store.refreshUsage('p1')
    expect(mockedQuery).toHaveBeenCalledTimes(1)

    resolveFirst(OK_RESULT)
    await first
    expect(store.usage.p1.state).toBe('ok')
  })
})
