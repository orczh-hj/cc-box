import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import type { Provider } from '@/types/provider'

const mocks = vi.hoisted(() => ({
  toast: { success: vi.fn(), info: vi.fn(), error: vi.fn(), remove: vi.fn(), toasts: [] },
  // 只给这两个错误码配了文案，模拟「有 / 没有 i18n 文案」两种情况
  known: new Set(['providerError_upstream_http_error', 'providerError_provider_proxy_broker_unsupported']),
}))

// 与真实文案文件同形：t(key, { detail }) → "key|detail"；其余记下调用参数供断言
const tMock = vi.hoisted(() => vi.fn((key: string, params?: Record<string, unknown>) => (params?.detail !== undefined ? `${key}|${params.detail}` : key)))
vi.mock('vue-i18n', () => ({
  useI18n: () => ({
    t: tMock,
    te: (key: string) => mocks.known.has(key),
  }),
}))

const storeMock = {
  providers: [] as Provider[],
  isLoading: false,
  activeProviderId: null as string | null,
  hasCcSwitchDb: false,
  commonConfig: { enabled: false, settings: {} },
  loadProvidersConfig: vi.fn(),
  activate: vi.fn(),
  testConnection: vi.fn(),
  update: vi.fn(),
}

vi.mock('@/stores/providers', () => ({ useProvidersStore: () => storeMock }))
vi.mock('@/stores/codex-oauth', () => ({ useCodexOauthStore: () => ({ load: vi.fn() }) }))
vi.mock('@/stores/app', () => ({ useAppStore: () => ({ theme: 'dark' }) }))
vi.mock('@/composables/useToast', () => ({ useToast: () => mocks.toast }))
vi.mock('@/api/provider', () => ({ openClaudeUserSettings: vi.fn() }))
vi.mock('@/api/platform', () => ({ isTauriEnv: true }))
vi.mock('@/composables/useConfirm', () => ({ uiConfirm: vi.fn(async () => true) }))

import ProvidersSection from '@/components/settings/sections/ProvidersSection.vue'

const provider: Provider = { id: 'p1', name: 'Provider-p1', settingsConfig: {}, inFailoverQueue: false }

const ProviderListStub = defineComponent({
  name: 'ProviderList',
  props: ['providers', 'activeId', 'testingId'],
  emits: ['edit', 'activate', 'test', 'delete', 'reorder'],
  setup(_, { emit }) {
    return () =>
      h('div', [
        h('button', { class: 'stub-test', onClick: () => emit('test', provider) }, 'test'),
        h('button', { class: 'stub-activate', onClick: () => emit('activate', provider.id) }, 'activate'),
      ])
  },
})

function mountSection() {
  storeMock.providers = [provider]
  return mount(ProvidersSection, {
    global: {
      stubs: { ProviderList: ProviderListStub, ProviderPresetPanel: true, CommonConfigPanel: true },
    },
  })
}

beforeEach(() => {
  vi.clearAllMocks()
})

// 测连接失败：有稳定错误码且有文案 → 按码渲染并带上 detail；旧后端的自由文本原样显示；成功用后端成功文案
describe('ProvidersSection 错误码渲染', () => {
  it('ProvidersSection_TestResultByCode_001', async () => {
    storeMock.testConnection.mockResolvedValue({ success: false, code: 'upstream.http_error', message: 'upstream.http_error: HTTP 401', latencyMs: 5 })
    const wrapper = mountSection()
    await wrapper.find('.stub-test').trigger('click')
    await flushPromises()
    expect(wrapper.find('.confirm-dialog .confirm-hint').text()).toBe('providerError_upstream_http_error|HTTP 401')

    // 没有文案的错误码：显示后端原文
    storeMock.testConnection.mockResolvedValue({ success: false, code: 'some.future_code', message: 'some.future_code: detail', latencyMs: 5 })
    await wrapper.find('.stub-test').trigger('click')
    await flushPromises()
    expect(wrapper.find('.confirm-dialog .confirm-hint').text()).toBe('some.future_code: detail')

    // 旧后端：没有 code 的自由文本
    storeMock.testConnection.mockResolvedValue({ success: false, message: '连接超时（30秒）', latencyMs: 30000 })
    await wrapper.find('.stub-test').trigger('click')
    await flushPromises()
    expect(wrapper.find('.confirm-dialog .confirm-hint').text()).toBe('连接超时（30秒）')

    storeMock.testConnection.mockResolvedValue({ success: true, code: 'ok', message: '连接成功（模型: m）', latencyMs: 9 })
    await wrapper.find('.stub-test').trigger('click')
    await flushPromises()
    expect(wrapper.find('.confirm-dialog .confirm-hint').text()).toBe('连接成功（模型: m）')
  })

  // 激活失败：旧版 Broker 等稳定错误码同样按码渲染进 toast
  it('ProvidersSection_ActivateErrorByCode_002', async () => {
    storeMock.activate.mockRejectedValue('provider.proxy_broker_unsupported: the running CC-Box background service predates provider proxying')
    const wrapper = mountSection()
    await wrapper.find('.stub-activate').trigger('click')
    await flushPromises()
    expect(mocks.toast.error).toHaveBeenCalledWith('providerActivateFailed', 6000)
    expect(tMock).toHaveBeenCalledWith('providerActivateFailed', {
      error: 'providerError_provider_proxy_broker_unsupported|the running CC-Box background service predates provider proxying',
    })
  })
})
