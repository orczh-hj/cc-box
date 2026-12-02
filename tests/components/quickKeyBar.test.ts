import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'

const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT }),
}))

import QuickKeyBar from '@/components/QuickKeyBar.vue'

/** 工具条常驻高频键 → 期望终端序列（字面量，来自 VT100 规范 / ASCII 表） */
const HOT_KEYS: Record<string, string> = {
  esc: '\x1b',
  tab: '\t', // 命令/路径补全：Tab = 0x09，软键盘没有 Tab 键
  enter: '\r',
  newline: '\x0a', // 换行不提交（Ctrl+J），与 Enter 提交互补
  up: '\x1b[A',
  down: '\x1b[B',
  left: '\x1b[D',
  right: '\x1b[C',
}

describe('QuickKeyBar（手机快捷键工具条）', () => {
  beforeEach(() => {
    mockT.mockClear()
  })

  // 键盘按钮 / 选择复制 / 输入：各自 emit 动作事件，不发字节
  it('QuickKeyBar_ActionEmits_002', async () => {
    const wrapper = mount(QuickKeyBar)
    const buttons = wrapper.findAll('button')
    await buttons[0].trigger('click')
    await buttons[1].trigger('click')
    await buttons[2].trigger('click')
    expect(wrapper.emitted('toggleKeyboard')).toHaveLength(1)
    expect(wrapper.emitted('select')).toHaveLength(1)
    expect(wrapper.emitted('input')).toHaveLength(1)
    expect(wrapper.emitted('send')).toBeUndefined()
  })

  // 高频键直发字面序列（Esc / Tab / Enter / 四个方向键）
  it('QuickKeyBar_HotKeysSendBytes_003', async () => {
    const wrapper = mount(QuickKeyBar)
    const hotBtns = wrapper.findAll('button').filter(b => (b.attributes('aria-label') ?? '') in HOT_KEYS)
    expect(hotBtns).toHaveLength(Object.keys(HOT_KEYS).length)
    for (const btn of hotBtns) {
      await btn.trigger('click')
    }
    const emitted = wrapper.emitted('send')!
    hotBtns.forEach((btn, i) => {
      expect(emitted[i]!).toEqual([HOT_KEYS[btn.attributes('aria-label')!]])
    })
  })

  // 点击按钮不转移焦点：容器 mousedown preventDefault
  it('QuickKeyBar_MousedownPrevented_005', async () => {
    const wrapper = mount(QuickKeyBar)
    let prevented = false
    wrapper.find('.quick-key-bar').element.addEventListener('mousedown', (e) => {
      prevented = e.defaultPrevented
    })
    await wrapper.findAll('button')[0].trigger('mousedown')
    expect(prevented).toBe(true)
  })
})
