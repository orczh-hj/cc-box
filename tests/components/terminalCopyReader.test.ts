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
import { selectionTextIn } from '@/utils/selection-text'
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

  /** 选区 → 文本 */
  function selectedText(root: Element) {
    stubSelection(root)
    document.dispatchEvent(new Event('selectionchange'))
    return selectionTextIn(root as HTMLElement)
  }

  it('CopyReader_连续Claude合并_013：连续的 Claude 回复只在首个前带标签，系统内容不打断', async () => {
    const text = (t: string) => [{ kind: 'text', title: '', text: t, lang: null }]
    const messages = [
      { id: 'a1', role: 'assistant', blocks: text('one') },
      { id: 'n1', role: 'system', blocks: [{ kind: 'system', title: 'system', text: '<task-notification>x</task-notification>', lang: null }] },
      { id: 'a2', role: 'assistant', blocks: text('two') },
      { id: 'u1', role: 'user', blocks: text('question') },
      { id: 'a3', role: 'assistant', blocks: text('three') },
    ]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const labels = wrapper.findAll('.tv-head .tv-role').map(h => h.text())
    expect(labels).toEqual(['Claude', 'copyReaderYou', 'Claude'])
    // 一节内的正文块相邻：one 和 two 之间没有别的标签
    const bodies = wrapper.findAll('.tv-text .md-body').map(b => b.text())
    expect(bodies).toEqual(['one', 'two', 'question', 'three'])
  })

  it('CopyReader_正文块复制键_014：每个正文块右上角一个复制键，只复制这一块的 markdown 源码', async () => {
    const messages = [
      { id: 'a1', role: 'assistant', blocks: [
        { kind: 'text', title: '', text: 'first **block**', lang: null },
        { kind: 'thinking', title: '', text: 'think', lang: null },
        { kind: 'text', title: '', text: 'second block', lang: null },
      ] },
      { id: 'u1', role: 'user', blocks: [{ kind: 'text', title: '', text: 'my question', lang: null }] },
    ]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const btns = wrapper.findAll('.tv-text .tv-btn')
    expect(btns.length).toBe(3)
    expect(wrapper.findAll('.tv-head button').length).toBe(0)
    await btns[1].trigger('click')
    expect(mockCopyText).toHaveBeenLastCalledWith('second block')
    await btns[2].trigger('click')
    expect(mockCopyText).toHaveBeenLastCalledWith('my question')
  })

  it('CopyReader_选区不含行号与diff标记_015：Read 输出的行号、diff 的 + - 和前导空格看得见但不进选区', async () => {
    // transcript 里 Read 输出的行号是「数字 + 制表符」（历史 bug：按屏幕上的 `N→` 匹配，一条都没命中）
    const readOut = '     1\talpha\n     2\t\n     3\tbeta'
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'text', title: '', text: '```diff\n+added\n-removed\n kept\n```', lang: null },
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Read a.ts', kind: 'tool', text: '{}', lang: null, result: readOut },
        ] },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 工具组默认折叠：展开后才能选到输出
    wrapper.findAll('details').forEach(d => d.element.setAttribute('open', ''))
    const diff = wrapper.find('.md-code pre')
    expect(diff.text()).toBe('+added\n-removed\n kept')
    expect(selectedText(diff.element)).toBe('added\nremoved\nkept')
    const out = wrapper.find('.tc-out')
    expect(out.element.textContent).toBe(readOut)
    expect(selectedText(out.element)).toBe('alpha\n\nbeta')
    // 普通输出（不是逐行带行号）原样可选
    await wrapper.setProps({ messages: [{
      id: 'a2', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Bash', kind: 'tool', text: '{}', lang: null, result: 'total 0\n1\todd\nplain' },
        ] },
      ],
    }] })
    wrapper.findAll('details').forEach(d => d.element.setAttribute('open', ''))
    expect(selectedText(wrapper.find('.tc-out').element)).toBe('total 0\n1\todd\nplain')
  })

  it('CopyReader_内容不足一屏自动翻页_016：滚不动时渲染完直接请求更早的消息', async () => {
    const messages = [
      { id: 'a1', role: 'assistant', blocks: [{ kind: 'text', title: '', text: 'hi', lang: null }] },
    ]
    const wrapper = mountReader({ messages, hasMore: true })
    await vi.dynamicImportSettled()
    await flushPromises()
    const content = wrapper.find('.cr-content')
    // 满一屏：不请求；不足一屏：请求
    Object.defineProperty(content.element, 'clientHeight', { value: 600, configurable: true })
    Object.defineProperty(content.element, 'scrollHeight', { value: 2000, configurable: true })
    await wrapper.setProps({ messages: [...messages, { id: 'a0', role: 'assistant', blocks: [{ kind: 'text', title: '', text: 'old', lang: null }] }] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.emitted('loadMore')).toBeUndefined()
    Object.defineProperty(content.element, 'scrollHeight', { value: 500, configurable: true })
    await wrapper.setProps({ messages: [...messages, { id: 'a0', role: 'assistant', blocks: [{ kind: 'text', title: '', text: 'old', lang: null }] }] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.emitted('loadMore')!.length).toBe(1)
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
