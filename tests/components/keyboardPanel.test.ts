import { describe, it, expect, vi } from 'vitest'
import { mount } from '@vue/test-utils'

vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: (key: string) => key }),
}))

import KeyboardPanel from '@/components/KeyboardPanel.vue'

/**
 * 键盘面板（三模式）：tab 切换、快捷键项直发、原生键盘触发。
 * 快捷键项期望值为字面 ANSI 序列（readline/xterm 规范 + Claude Code 文档键位），
 * 独立于实现。
 */
function shortcutBtn(wrapper: ReturnType<typeof mount>, bytes: string) {
  const btn = wrapper.findAll('button').find(b => b.attributes('aria-label') === bytes)
  expect(btn, `shortcut ${JSON.stringify(bytes)} should exist`).toBeDefined()
  return btn!
}

describe('KeyboardPanel（手机键盘三模式）', () => {
  // 三个 tab 均渲染，active 高亮跟随 prop
  it('KeyboardPanel_RendersThreeTabs_001', () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts' } })
    const labels = wrapper.findAll('.kp-tab').map(b => b.text())
    expect(labels).toEqual(['kbTabNative', 'kbTabShortcuts', 'kbTabPc'])
    expect(wrapper.findAll('.kp-tab')[1].classes()).toContain('active')
  })

  // 切 tab：点击 emit update:activeTab
  it('KeyboardPanel_SwitchTab_002', async () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts' } })
    await wrapper.findAll('.kp-tab')[2].trigger('click')
    expect(wrapper.emitted('update:activeTab')![0]).toEqual(['pc'])
  })

  // 快捷键按功能名点按，发到 PTY 的字节必须是手写字面量（真值：Ctrl+字母 = 该字母的
  // ASCII 码减 0x40、Esc = 0x1B；方向键 = VT 序列 CSI A/B/C/D，上 A、下 B、右 C、左 D）。
  // 此前按 aria-label===bytes 找按钮再断言 emit 同一个 bytes，键位配错也测不出
  it.each([
    ['scInterrupt', '\x03'], // Ctrl+C = 0x03
    ['scNewline', '\x0a'], // Ctrl+J = 0x0A
    ['scCancelDialog', '\x1b'], // Esc
    ['scMoveLeft', '\x1b[D'],
    ['scPrevHistory', '\x1b[A'],
    ['scNextHistory', '\x1b[B'],
    ['scMoveRight', '\x1b[C'],
    ['scKillAgents', '\x18\x0b'], // 和弦 Ctrl+X Ctrl+K
  ])('KeyboardPanel_ShortcutSendsBytes_%s', async (label, bytes) => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts' } })
    const btn = wrapper.findAll('.kp-item').find(b => b.find('.kp-item-label').text() === label)
    expect(btn, `快捷键 ${label} 应存在`).toBeDefined()
    await btn!.trigger('click')
    expect(wrapper.emitted('send')).toEqual([[bytes]])
  })

  // 功能名渲染为文案、键位作为副标题（不把组合键当主文案）
  it('KeyboardPanel_ShowsActionNameNotKeys_004', () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts' } })
    const item = shortcutBtn(wrapper, '\x0a')
    expect(item.find('.kp-item-label').text()).toBe('scNewline')
    expect(item.find('.kp-item-keys').text()).toBe('Ctrl+J')
  })

  // 平台差异：macOS 目标 Alt 类快捷键显示 ⌥P（而非 Alt+P）
  it('KeyboardPanel_MacKeyLabels_005', () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts', platform: 'macos' } })
    const item = shortcutBtn(wrapper, '\x1bp')
    expect(item.find('.kp-item-keys').text()).toBe('⌥P')
  })

  // 原生键盘 tab：只切状态（系统软键盘由 TerminalView 监听 activeTab 开合），
  // 且原生模式下不渲染快捷键/电脑键盘内容
  it('KeyboardPanel_NativeTab_006', async () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts' } })
    await wrapper.findAll('.kp-tab')[0].trigger('click')
    expect(wrapper.emitted('update:activeTab')![0]).toEqual(['native'])
    expect(wrapper.emitted('send')).toBeUndefined()

    const native = mount(KeyboardPanel, { props: { activeTab: 'native' } })
    expect(native.findAll('.kp-tab')).toHaveLength(3) // 切换条常驻
    expect(native.find('.kp-shortcuts').exists()).toBe(false)
    expect(native.find('.virtual-keyboard').exists()).toBe(false)
    native.unmount()
  })

  // 电脑键盘 tab：渲染真实布局并透传 send
  it('KeyboardPanel_PcTabForwardsSend_007', async () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'pc' } })
    const cBtn = wrapper.findAll('button').find(b => b.attributes('aria-label') === 'c')
    expect(cBtn).toBeDefined()
    await cBtn!.trigger('click')
    expect(wrapper.emitted('send')![0]).toEqual(['c'])
  })

  // 快捷键面板不含粘贴项（已撤除：粘贴走原生键盘输入法路径，见 utils/ime-paste）
  it('KeyboardPanel_NoPasteAction_009', () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts' } })
    const pasteBtn = wrapper.findAll('button').find(b => b.attributes('aria-label') === 'paste')
    expect(pasteBtn).toBeUndefined()
  })

  // 关闭按钮：emit close，不发字节
  it('KeyboardPanel_Close_008', async () => {
    const wrapper = mount(KeyboardPanel, { props: { activeTab: 'shortcuts' } })
    await wrapper.find('.kp-close').trigger('click')
    expect(wrapper.emitted('close')).toHaveLength(1)
    expect(wrapper.emitted('send')).toBeUndefined()
  })
})
