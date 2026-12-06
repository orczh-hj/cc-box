import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { setActivePinia, createPinia } from 'pinia'

const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT }),
  // app store 经 @/i18n 间接调用 createI18n（composition 模式 locale 为 ref）
  createI18n: () => ({ global: { locale: { value: 'en' } } }),
}))

// snapWindow 内部调 Tauri 窗口 API，mock 隔离
vi.mock('@/composables/useAppShortcuts', () => ({
  snapWindow: vi.fn(),
}))

// isTauriEnv 按用例切换：getter 转发到可变状态（vi.mock 工厂不能引用普通外部变量）
const mockEnv = vi.hoisted(() => ({ isTauri: true }))
vi.mock('@/api/platform', () => ({
  get isTauriEnv() { return mockEnv.isTauri },
}))

import TerminalHeader from '@/components/TerminalHeader.vue'
import { useSessionStore } from '@/stores/session'

function mountHeader() {
  return mount(TerminalHeader)
}

/** 活跃 Tab 名为「会话A」的公共前置 */
function seedActiveTab() {
  const sessionStore = useSessionStore()
  sessionStore.tabs.set('t1', {
    tabId: 't1', projectPath: 'D:/demo', ptyId: null, sessionId: null,
    name: '会话A', status: 'running', createdAt: 0, lastActiveAt: 0,
    working: false, pending: false, isResume: false, sessionIds: [],
  })
  sessionStore.activeTabId = 't1'
}

describe('TerminalHeader（统一只显示会话名 + 窗口按钮仅桌面渲染）', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    seedActiveTab()
  })

  // 桌面 Tauri：header 显示当前会话名，项目名由窗口标题承载不拼接；
  // 窗口管理按钮（置顶/左半屏/右半屏）渲染
  it('Header_TauriShowsSessionAndWindowBtns_001', () => {
    mockEnv.isTauri = true
    const wrapper = mountHeader()
    expect(wrapper.find('.header-title').text()).toBe('会话A')
    expect(wrapper.find('.header-project').exists()).toBe(false)
    expect(wrapper.findAll('.window-btn')).toHaveLength(3)
    expect(wrapper.find('.home-btn').exists()).toBe(true)
    expect(wrapper.find('.conn-indicator').exists()).toBe(false)
  })

  // 浏览器远程端：统一只显示会话名（项目名由 document.title 承载，header 不再拼接）
  it('Header_BrowserShowsProject_004', () => {
    mockEnv.isTauri = false
    const wrapper = mountHeader()
    expect(wrapper.find('.header-project').exists()).toBe(false)
    expect(wrapper.find('.header-title').text()).toBe('会话A')
  })

  // 浏览器模式（任意宽度）：窗口管理按钮不渲染，只留阅读器开关和返回（两者全端可见）
  it('Header_BrowserHidesWindowButtons_003', () => {
    mockEnv.isTauri = false
    const wrapper = mountHeader()
    expect(wrapper.find('.window-btn').exists()).toBe(false)
    expect(wrapper.findAll('.header-btn')).toHaveLength(2)
    expect(wrapper.find('.reader-btn').exists()).toBe(true)
    expect(wrapper.find('.home-btn').exists()).toBe(true)
  })
})
