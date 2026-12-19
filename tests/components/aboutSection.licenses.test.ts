import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'

const mocks = vi.hoisted(() => ({
  getThirdPartyNotices: vi.fn(),
}))

vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: (key: string) => key }),
}))
vi.mock('@/api/platform', () => ({ openExternal: vi.fn() }))
vi.mock('@/api/tauri', () => ({ getThirdPartyNotices: mocks.getThirdPartyNotices }))
vi.mock('@/components/CoffeeIcon.vue', () => ({ default: { name: 'CoffeeIcon', render: () => null } }))

import AboutSection from '@/components/settings/sections/AboutSection.vue'

const NOTICE = '# Third-Party Notices\n\n| cc-switch | MIT, Copyright (c) 2025 Jason Young |\n\n---\n\nMIT License\n\nPermission is hereby granted, free of charge'

// 第三方许可默认折叠；展开时才向后端取文本并原样显示；再点收起
describe('AboutSection 第三方许可', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    mocks.getThirdPartyNotices.mockResolvedValue(NOTICE)
  })

  it('AboutSection_Licenses_001', async () => {
    const wrapper = mount(AboutSection)
    expect(wrapper.find('.license-text').exists()).toBe(false)
    expect(mocks.getThirdPartyNotices).not.toHaveBeenCalled()

    await wrapper.find('.license-toggle').trigger('click')
    await flushPromises()
    expect(wrapper.find('.license-text').text()).toContain('Copyright (c) 2025 Jason Young')

    await wrapper.find('.license-toggle').trigger('click')
    expect(wrapper.find('.license-text').exists()).toBe(false)
    // 已取过一次后不再重复请求
    await wrapper.find('.license-toggle').trigger('click')
    expect(mocks.getThirdPartyNotices).toHaveBeenCalledTimes(1)
  })

  // 取不到（旧后端）：给出提示而不是空白
  it('AboutSection_LicensesUnavailable_002', async () => {
    mocks.getThirdPartyNotices.mockRejectedValue('command not found')
    const wrapper = mount(AboutSection)
    await wrapper.find('.license-toggle').trigger('click')
    await flushPromises()
    expect(wrapper.find('.license-text').text()).toBe('aboutLicensesUnavailable')
  })
})
