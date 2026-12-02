import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'

const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT }),
}))

const { mockCopyText } = vi.hoisted(() => ({ mockCopyText: vi.fn().mockResolvedValue(undefined) }))
vi.mock('@/api/platform', () => ({
  copyText: mockCopyText,
}))

import TerminalCopyReader from '@/components/TerminalCopyReader.vue'
import type { TranscriptMessage } from '@/types'

const PROPS = {
  visible: true,
  smart: 'smart paragraph text',
  raw: 'smart paragraph\ntext',
  truncated: false,
  messages: null as TranscriptMessage[] | null,
  hasMore: false,
  loading: false,
}

/** 选中 root 内全部内容（阅读器按选区范围遍历 DOM 提取文本，不用 toString） */
function stubSelection(root: Element) {
  const range = document.createRange()
  range.selectNodeContents(root)
  const sel = { rangeCount: 1, getRangeAt: () => range, toString: () => '' } as unknown as Selection
  vi.spyOn(window, 'getSelection').mockReturnValue(sel)
}

function noSelection() {
  const sel = { rangeCount: 0, toString: () => '' } as unknown as Selection
  vi.spyOn(window, 'getSelection').mockReturnValue(sel)
}

function mountReader(props: Partial<typeof PROPS> = {}) {
  return mount(TerminalCopyReader, { props: { ...PROPS, ...props } })
}

/** 顶栏按钮（按渲染顺序：智能/原始为模式钮，其后 复制选中/复制全部/退出） */
function actionBtn(wrapper: ReturnType<typeof mountReader>, index: number) {
  const btns = wrapper.findAll('.cr-actions button')
  return btns[index]
}

describe('TerminalCopyReader（复制阅读器）', () => {
  beforeEach(() => {
    mockT.mockClear()
    mockCopyText.mockClear()
    noSelection()
  })
  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('CopyReader_模式切换_002：切原始后 pre 显示 raw 文本', async () => {
    const wrapper = mountReader()
    await wrapper.findAll('.cr-mode-btn')[1].trigger('click')
    expect(wrapper.find('pre').text()).toBe(PROPS.raw)
  })

  it('CopyReader_空选区禁用_003：无选区时复制选中禁用且不调 copyText', async () => {
    const wrapper = mountReader()
    const btn = actionBtn(wrapper, 0)
    expect(btn.attributes('disabled')).toBeDefined()
    await btn.trigger('click')
    expect(mockCopyText).not.toHaveBeenCalled()
  })

  it('CopyReader_复制选中_004：selectionchange 后可点，传选中的渲染文本', async () => {
    const wrapper = mountReader()
    stubSelection(wrapper.find('pre').element)
    document.dispatchEvent(new Event('selectionchange'))
    await wrapper.vm.$nextTick()
    const btn = actionBtn(wrapper, 0)
    expect((btn.element as HTMLButtonElement).disabled).toBe(false)
    await btn.trigger('click')
    expect(mockCopyText).toHaveBeenCalledWith(PROPS.smart)
  })

  it('CopyReader_有transcript默认原文_010：无「复制全部」；消息可切回快照模式', async () => {
    const messages = [
      { id: 'a1', role: 'assistant', blocks: [{ kind: 'text', title: '', text: 'hi', lang: null }] },
    ]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    await wrapper.vm.$nextTick()
    expect(wrapper.findAll('.cr-mode-btn')[0].classes()).toContain('active')
    expect(wrapper.find('.tv').exists()).toBe(true)
    expect(wrapper.findAll('.cr-actions button').length).toBe(2)
    expect(wrapper.text()).toContain('hi')
    // 无 transcript：不显示「原文」模式钮，默认智能
    const plain = mountReader()
    expect(plain.findAll('.cr-mode-btn').length).toBe(2)
    expect(plain.findAll('.cr-mode-btn')[0].classes()).toContain('active')
  })

  it('CopyReader_系统内容与其他块折叠_011：不带角色头，标题按类型', async () => {
    const messages = [
      { id: 'n1', role: 'system', blocks: [{ kind: 'system', title: 'system', text: '<task-notification>x</task-notification>', lang: null }] },
      { id: 'c1', role: 'system', blocks: [{ kind: 'system', title: 'compact', text: 'This session is being continued', lang: null }] },
      {
        id: 'a1', role: 'assistant',
        blocks: [{ kind: 'other', title: 'future_block', text: '{"foo":1}', lang: null }],
      },
    ]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 前两条是 system 消息：没有「Claude / 你」角色头
    const heads = wrapper.findAll('.tv-head')
    expect(heads.length).toBe(1)
    const summaries = wrapper.findAll('.tv-fold summary').map(s => s.text())
    expect(summaries).toEqual(['copyReaderSystem', 'copyReaderCompact', 'copyReaderOther · future_block'])
    expect(wrapper.text()).toContain('{"foo":1}')
  })

  it('CopyReader_向上翻页_012：滚到顶部发 loadMore；加载中或已到开头不再发', async () => {
    const messages = [
      { id: 'a1', role: 'assistant', blocks: [{ kind: 'text', title: '', text: 'hi', lang: null }] },
    ]
    const wrapper = mountReader({ messages, hasMore: true })
    await vi.dynamicImportSettled()
    await flushPromises()
    const content = wrapper.find('.cr-content')
    // 离顶部还远：不请求
    Object.defineProperty(content.element, 'scrollTop', { value: 500, configurable: true })
    await content.trigger('scroll')
    expect(wrapper.emitted('loadMore')).toBeUndefined()
    // 接近顶部：请求
    Object.defineProperty(content.element, 'scrollTop', { value: 10, configurable: true })
    await content.trigger('scroll')
    expect(wrapper.emitted('loadMore')!.length).toBe(1)
    // 加载中：不重复请求；状态条显示加载中
    await wrapper.setProps({ loading: true })
    await content.trigger('scroll')
    expect(wrapper.emitted('loadMore')!.length).toBe(1)
    expect(wrapper.find('.cr-loadmore').text()).toBe('copyReaderLoading')
    // 已到开头：不请求；状态条提示
    await wrapper.setProps({ loading: false, hasMore: false })
    await content.trigger('scroll')
    expect(wrapper.emitted('loadMore')!.length).toBe(1)
    expect(wrapper.find('.cr-loadmore').text()).toBe('copyReaderNoMore')
  })

  it('CopyReader_复制全部按模式_005：smart 模式传 smart，切 raw 后传 raw', async () => {
    const wrapper = mountReader()
    await actionBtn(wrapper, 1).trigger('click')
    expect(mockCopyText).toHaveBeenCalledWith(PROPS.smart)
    mockCopyText.mockClear()
    await wrapper.findAll('.cr-mode-btn')[1].trigger('click')
    await actionBtn(wrapper, 1).trigger('click')
    expect(mockCopyText).toHaveBeenCalledWith(PROPS.raw)
  })

  it('CopyReader_Contextmenu放行_009：根元素 contextmenu 不冒泡到 window', async () => {
    const windowSpy = vi.fn()
    window.addEventListener('contextmenu', windowSpy)
    try {
      const wrapper = mountReader()
      await wrapper.find('.copy-reader').trigger('contextmenu')
      expect(windowSpy).not.toHaveBeenCalled()
    } finally {
      window.removeEventListener('contextmenu', windowSpy)
    }
  })
})
