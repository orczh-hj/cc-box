import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { reactive } from 'vue'
import type { Provider } from '@/types/provider'

const mocks = vi.hoisted(() => ({
  status: {
    loggedIn: false,
    needsRelogin: false,
    accountId: null,
    workspaceId: null,
    email: null as string | null,
    authenticatedAtMs: null,
    flow: null as { id: string; expiresAtMs: number } | null,
  },
}))

// locale：卡片按它格式化额度金额
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: (key: string) => key, locale: { value: 'zh' } }),
}))

vi.mock('@/stores/codex-oauth', () => ({
  useCodexOauthStore: () => ({ status: reactive(mocks.status) }),
}))

import ProviderCard from '@/components/settings/providers/ProviderCard.vue'

function makeProvider(over: Partial<Provider> = {}): Provider {
  return { id: 'p1', name: 'P1', settingsConfig: {}, inFailoverQueue: false, ...over }
}

async function mountCard(provider: Provider) {
  const wrapper = mount(ProviderCard, { props: { provider, isActive: false, isTesting: false } })
  await Promise.resolve()
  return wrapper
}

beforeEach(() => {
  mocks.status.loggedIn = false
  mocks.status.needsRelogin = false
  mocks.status.email = null
})

// anthropic 协议不标；经本地代理的协议统一只标「代理」，不暴露具体协议名
describe('ProviderCard 协议标识', () => {
  it('ProviderCard_ProtocolBadge_001', async () => {
    expect((await mountCard(makeProvider())).find('.protocol-badge').exists()).toBe(false)
    expect((await mountCard(makeProvider({ meta: { apiFormat: 'anthropic' } }))).find('.protocol-badge').exists()).toBe(false)
    for (const apiFormat of ['openai_chat', 'openai_responses', 'gemini_native']) {
      const badge = (await mountCard(makeProvider({ meta: { apiFormat } }))).find('.protocol-badge')
      expect(badge.exists(), apiFormat).toBe(true)
      expect(badge.text(), apiFormat).toBe('proxyBadge')
    }
  })
})

// ChatGPT 订阅：卡片显示登录状态（邮箱 / 未登录 / 需重新登录），而不是 Key；其他 Provider 不显示
describe('ProviderCard ChatGPT 登录状态', () => {
  const codex = () => makeProvider({ meta: { apiFormat: 'openai_responses', providerType: 'codex_oauth' } })

  it('ProviderCard_CodexStatus_001', async () => {
    expect((await mountCard(makeProvider())).find('.codex-status').exists()).toBe(false)

    expect((await mountCard(codex())).find('.codex-status').text()).toBe('codexOauthNotLoggedIn')

    mocks.status.loggedIn = true
    mocks.status.email = 'me@example.com'
    expect((await mountCard(codex())).find('.codex-status').text()).toBe('me@example.com')

    mocks.status.needsRelogin = true
    expect((await mountCard(codex())).find('.codex-status').text()).toBe('codexOauthNeedsRelogin')
  })
})
