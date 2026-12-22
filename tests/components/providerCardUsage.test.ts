import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { setActivePinia, createPinia } from 'pinia'
import type { Provider, UsageEntry, UsageItem } from '@/types/provider'

// t 直接回 key，便于断言文案节点
const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT, locale: { value: 'zh' } }),
}))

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

vi.mock('@/config/providerPresets', () => ({ providerPresets: [] }))

import ProviderCard from '@/components/settings/providers/ProviderCard.vue'
import ProviderList from '@/components/settings/providers/ProviderList.vue'
import { useProvidersStore } from '@/stores/providers'

const AMOUNT: UsageItem = {
  kind: 'amount',
  label: 'DeepSeek',
  remaining: 12.34,
  total: null,
  used: null,
  unit: 'CNY',
}

const EMPTY_WALLET: UsageItem = { ...AMOUNT, remaining: 0 }

function provider(id: string): Provider {
  return {
    id,
    name: `Provider-${id}`,
    settingsConfig: { env: { ANTHROPIC_AUTH_TOKEN: 'sk-test' } },
    createdAt: Date.now(),
    inFailoverQueue: false,
  }
}

function mountCard(p: Provider, usage?: UsageEntry) {
  return mount(ProviderCard, {
    props: { provider: p, isActive: false, isTesting: false, usage },
  })
}

beforeEach(() => {
  setActivePinia(createPinia())
  mockT.mockClear()
})

// ---------- 卡片渲染（纯展示：额度由 prop 传入） ----------

describe('ProviderCard 额度行', () => {
  // 不支持的厂商 / 没有缓存 → 卡片里没有任何额度区 DOM（完全无感）
  it('ProviderUsage_CardHidden_001', () => {
    expect(mountCard(provider('p1'), { state: 'unsupported' }).find('.provider-usage').exists()).toBe(false)
    expect(mountCard(provider('p2')).find('.provider-usage').exists()).toBe(false)
  })

  // 有余额：一行「label ¥金额」；零余额行带 negative 类（标红）
  it('ProviderUsage_CardAmountRows_002', () => {
    const wrapper = mountCard(provider('p1'), { state: 'ok', items: [AMOUNT, EMPTY_WALLET] })
    const rows = wrapper.findAll('.provider-usage-row')
    expect(rows).toHaveLength(2)
    expect(rows[0].text()).toBe('DeepSeek ¥12.34')
    expect(rows[0].classes()).not.toContain('negative')
    expect(rows[1].text()).toBe('DeepSeek ¥0.00')
    expect(rows[1].classes()).toContain('negative')
  })

  // 查询中 / 失败：各一行状态文案，失败带上游原文
  it('ProviderUsage_CardLoadingAndFailed_003', () => {
    const loading = mountCard(provider('p1'), { state: 'loading' })
    expect(loading.find('.provider-usage').text()).toBe('providerUsageQuerying')

    const failed = mountCard(provider('p2'), {
      state: 'failed',
      code: 'provider.usage_http_error',
      message: 'API error (HTTP 500)',
    })
    const text = failed.find('.provider-usage').text()
    expect(text).toContain('providerUsageFailed')
    expect(text).toContain('API error (HTTP 500)')
  })

  // 套餐档位：两行百分比（5 小时 / 每周）；比时间进度用得快的那行标红，按进度走的不标
  it('ProviderUsage_CardPercentRows_008', () => {
    const queriedAt = new Date(2026, 11, 22, 12, 0).getTime()
    const DAY = 86400_000
    const wrapper = mountCard(provider('p1'), {
      state: 'ok',
      queriedAt,
      items: [
        // 5 小时窗口还剩 3 小时（已过 40%），只用了 23%：不红
        { kind: 'percent', label: 'five_hour', utilization: 23, windowSeconds: 18000, resetsAt: new Date(queriedAt + 3 * 3600_000).toISOString() },
        // 每周窗口才过 2 天（29%），已用 80%：比时间快，红
        { kind: 'percent', label: 'weekly', utilization: 80, windowSeconds: 604800, resetsAt: new Date(queriedAt + 5 * DAY).toISOString() },
      ],
    })
    const rows = wrapper.findAll('.provider-usage-row')
    // t 直接回 key：档位名与「剩余」是插值文案
    expect(rows[0].text()).toContain('providerUsageTier_five_hour providerUsageRemaining')
    expect(rows[0].text()).toContain('providerUsageResetsAt')
    expect(rows[0].classes()).not.toContain('negative')
    expect(rows[1].classes()).toContain('negative')
  })

  // 刷新入口是行尾小图标：点图标 → 发 refreshUsage(id)；
  // 额度文字区不可点（不做 hover 变化，点文字不发事件）
  it('ProviderUsage_CardClickRefresh_004', async () => {
    const wrapper = mountCard(provider('p1'), { state: 'ok', items: [AMOUNT] })
    expect(wrapper.find('.usage-refresh').exists()).toBe(true)
    await wrapper.find('.provider-usage').trigger('click')
    expect(wrapper.emitted('refreshUsage')).toBeUndefined()
    await wrapper.find('.usage-refresh').trigger('click')
    expect(wrapper.emitted('refreshUsage')).toEqual([['p1']])
  })

  // 查询进行中：刷新图标带 spinning 类（点击旋转的视觉反馈）；
  // 已有缓存的手动刷新走 refreshing 标记（行不闪「查询中」），图标同样旋转
  it('ProviderUsage_CardRefreshSpin_009', () => {
    const loading = mountCard(provider('p1'), { state: 'loading' })
    expect(loading.find('.usage-refresh').classes()).toContain('spinning')
    const idle = mountCard(provider('p2'), { state: 'ok', items: [AMOUNT] })
    expect(idle.find('.usage-refresh').classes()).not.toContain('spinning')
    const refreshing = mountCard(provider('p2'), { state: 'ok', refreshing: true, items: [AMOUNT] })
    expect(refreshing.find('.usage-refresh').classes()).toContain('spinning')
  })

  // 失败行 / 失效行被单行省略，全文放在 title 里（88API 的开通指引、上游原因要读得到）
  it('ProviderUsage_CardFailureTitle_007', () => {
    const guidance = '在 88API 控制台为该 Key 打开「允许查询用户额度」后才能显示钱包余额'
    const failed = mountCard(provider('p1'), {
      state: 'failed',
      code: 'provider.usage_http_error',
      message: guidance,
    })
    expect(failed.find('.provider-usage-row').attributes('title')).toBe(guidance)

    const partial = mountCard(provider('p2'), {
      state: 'ok',
      items: [AMOUNT, { kind: 'invalid', message: 'Authentication failed (HTTP 401)' }],
    })
    const rows = partial.findAll('.provider-usage-row')
    expect(rows[0].attributes('title')).toBeUndefined()
    expect(rows[1].attributes('title')).toBe('Authentication failed (HTTP 401)')
  })
})

// ---------- 列表层：接 store、触发查询 ----------

describe('ProviderList 额度接线', () => {
  // 面板挂载时配置还没加载完（列表为空）→ 不触发；列表到位后对每张卡触发一次。
  // 触发点必须在列表层：写在卡片 onMounted 会在首次打开时拿到空列表、永远不查
  it('ProviderUsage_ListTrigger_005', async () => {
    const store = useProvidersStore()
    store.providers = [provider('p1'), provider('p2')]
    const ensure = vi.spyOn(store, 'ensureUsage').mockResolvedValue(undefined)

    const wrapper = mount(ProviderList, {
      props: { providers: [], activeId: null, testingId: null },
    })
    await Promise.resolve()
    expect(ensure).not.toHaveBeenCalled()

    await wrapper.setProps({ providers: [provider('p1'), provider('p2')] })
    await Promise.resolve()

    expect(ensure).toHaveBeenCalledWith('p1')
    expect(ensure).toHaveBeenCalledWith('p2')
  })

  // 列表把 store 里的缓存传给卡片；卡片点击刷新 → 列表调 store.refreshUsage(id)
  it('ProviderUsage_ListWiring_006', async () => {
    const store = useProvidersStore()
    const list = [provider('p1'), provider('p2')]
    store.providers = list
    store.usage = { p1: { state: 'ok', items: [AMOUNT] } }
    vi.spyOn(store, 'ensureUsage').mockResolvedValue(undefined)
    const refresh = vi.spyOn(store, 'refreshUsage').mockResolvedValue(undefined)

    const wrapper = mount(ProviderList, {
      props: { providers: list, activeId: null, testingId: null },
    })
    const cards = wrapper.findAllComponents(ProviderCard)
    expect(cards[0].find('.provider-usage').exists()).toBe(true)
    expect(cards[1].find('.provider-usage').exists()).toBe(false)

    await cards[0].find('.usage-refresh').trigger('click')
    expect(refresh).toHaveBeenCalledTimes(1)
    expect(refresh).toHaveBeenCalledWith('p1')
  })
})
