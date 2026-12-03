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
    // 没有角色标签：身份只靠样式区分（用户发言 = 背景块，Claude 正文 = 圆点）
    expect(wrapper.findAll('.tv-role').length).toBe(0)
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

  it('CopyReader_消息形态_013：没有角色标签——用户发言是背景块、Claude 正文带圆点，按时间顺序逐条显示', async () => {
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
    expect(wrapper.findAll('.tv-role').length).toBe(0)
    // 用户发言：背景块，纯文本，不带圆点、不走 markdown
    const users = wrapper.findAll('.tv-user')
    expect(users.length).toBe(1)
    expect(users[0].text()).toBe('question')
    expect(users[0].find('.md-body').exists()).toBe(false)
    // Claude 正文：每块一个圆点
    const bodies = wrapper.findAll('.tv-text .md-body').map(b => b.text())
    expect(bodies).toEqual(['one', 'two', 'three'])
    expect(wrapper.findAll('.tv-dot').length).toBe(3)
    expect(wrapper.find('.tv-fold summary').text()).toBe('copyReaderSystem')
  })

  it('CopyReader_用户发言时间与截断_017：块内显示时间；超长只留头尾，中间折成行数提示', async () => {
    const messages = [
      { id: 'u1', role: 'user', timestamp: '2026-12-03T01:02:00.000Z', blocks: [
        { kind: 'text', title: '', text: `${'a'.repeat(2500)}\n${'b'.repeat(6000)}\n${'c'.repeat(2500)}`, lang: null },
      ] },
      { id: 'u2', role: 'user', blocks: [{ kind: 'text', title: '', text: 'short', lang: null }] },
    ]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const users = wrapper.findAll('.tv-user')
    // 时间按本地时区渲染：只断言存在
    expect(users[0].find('.tv-time').exists()).toBe(true)
    expect(users[0].find('.tv-omit').text()).toBe('… +3 lines …')
    expect(users[0].find('.tv-user-text').text()).toBe('a'.repeat(2500))
    expect(users[0].findAll('.tv-user-text')[1].text()).toBe('c'.repeat(2500))
    expect(users[1].find('.tv-time').exists()).toBe(false)
    expect(users[1].find('.tv-omit').exists()).toBe(false)
  })

  it('CopyReader_正文块复制键_014：每个 Claude 正文块右上角一个复制键，只复制这一块的 markdown 源码', async () => {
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
    // 用户发言是纯文本、直接可选，不带复制键
    expect(btns.length).toBe(2)
    await btns[1].trigger('click')
    expect(mockCopyText).toHaveBeenLastCalledWith('second block')
    // 思考：默认收起成一行「∴ Thinking」，展开才是全文
    const think = wrapper.find('.tv-think')
    expect(think.element.hasAttribute('open')).toBe(false)
    expect(think.find('summary').text()).toBe('∴ Thinking')
  })

  it('CopyReader_工具调用行_018：调用行 = 圆点 + 工具名 + 括号里的参数；结果行 = 摘要；点击展开看全文', async () => {
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Read a.ts', name: 'Read', kind: 'tool', text: '{}', lang: null, input: { file_path: '/p/src/a.ts' },
            result: '     1\tx\n     2\ty', toolUseResult: { type: 'text', file: { numLines: 2 } } },
        ] },
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Edit b.ts', name: 'Edit', kind: 'diff', text: '+new\n-old', lang: 'diff', input: { file_path: '/p/b.ts', old_string: 'old' },
            result: 'ok', toolUseResult: { additions: 1, removals: 1 } },
        ] },
      ],
    }]
    const wrapper = mountReader({ messages, cwd: '/p' })
    await vi.dynamicImportSettled()
    await flushPromises()
    const calls = wrapper.findAll('.tc-head')
    // 项目目录内的路径写成相对路径
    expect(calls[0].text()).toContain('Read(src/a.ts)')
    expect(calls[1].text()).toContain('Update(b.ts)')
    const quotes = wrapper.findAll('.tc-quote')
    expect(quotes.map(q => q.text())).toEqual(['Read 2 lines', 'Added 1 line, removed 1 line'])
    // 收起时没有输出正文；展开 Read → 完整输出
    expect(wrapper.findAll('.tc-out').length).toBe(0)
    await calls[0].trigger('click')
    expect(wrapper.find('.tc-full .tc-out').exists()).toBe(true)
    expect(wrapper.find('.tc-quote').text()).toBe('Read 2 lines')
  })

  it('CopyReader_读搜索折叠组_019：相邻的 Read / Grep / Glob 合成一行汇总，展开后逐条显示', async () => {
    const call = (name: string, extra: Record<string, unknown>) => ({
      title: '', name, kind: 'tool', text: '{}', lang: null, input: extra.file_path ? { file_path: extra.file_path } : { pattern: 'foo' },
      result: 'x', toolUseResult: extra,
    })
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '3', text: '', lang: null, children: [
          call('Read', { type: 'text', file: { numLines: 3 } }),
          call('Grep', { mode: 'files_with_matches', numFiles: 2 }),
          call('Read', { type: 'text', file: { numLines: 5 } }),
        ] },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const group = wrapper.find('.tv-group')
    expect(group.element.hasAttribute('open')).toBe(false)
    expect(group.find('summary').text()).toContain('Searched for 1 pattern, Read 2 files')
    expect(wrapper.findAll('.tc-head').length).toBe(3)
  })

  it('CopyReader_压缩前历史默认收起_020：边界之前不显示，点击展开；收起期间不向上翻页', async () => {
    const text = (t: string) => ({ id: t, role: 'assistant', blocks: [{ kind: 'text', title: '', text: t, lang: null }] })
    const messages = [
      text('old1'), text('old2'),
      { id: 'b1', role: 'system', blocks: [{ kind: 'boundary', title: 'compact', text: '', lang: null }] },
      text('new1'),
    ]
    const wrapper = mountReader({ messages, hasMore: true })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.findAll('.tv-text').map(e => e.text())).toEqual(['new1'])
    const cut = wrapper.find('.tv-cut')
    expect(cut.text()).toContain('Conversation compacted')
    expect(cut.text()).toContain('2 earlier messages')
    // 历史收起：内容不足一屏也不翻页
    const content = wrapper.find('.cr-content')
    Object.defineProperty(content.element, 'clientHeight', { value: 600, configurable: true })
    Object.defineProperty(content.element, 'scrollHeight', { value: 200, configurable: true })
    expect(wrapper.emitted('loadMore')).toBeUndefined()
    await cut.trigger('click')
    await flushPromises()
    expect(wrapper.findAll('.tv-text').map(e => e.text())).toEqual(['old1', 'old2', 'new1'])
    expect(wrapper.find('.tv-cut').exists()).toBe(false)
    // 展开后边界是一行分隔
    expect(wrapper.findAll('.tv-notice').map(e => e.text())).toEqual(['✻ Conversation compacted'])
  })

  it('CopyReader_提示行_021：中断、轮次耗时、API 错误照原版文案；错误超长截断、点击展开', async () => {
    const long = 'e'.repeat(1500)
    const messages = [
      { id: 'i1', role: 'system', blocks: [{ kind: 'interrupt', title: '', text: '', lang: null }] },
      { id: 'd1', role: 'system', blocks: [{ kind: 'duration', title: '', text: '62391', lang: null }] },
      { id: 'e1', role: 'system', blocks: [{ kind: 'api_error', title: '', text: long, lang: null }] },
    ]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const notices = wrapper.findAll('.tv-notice')
    expect(notices[0].text()).toBe('Interrupted · What should Claude do instead?')
    expect(notices[1].text()).toMatch(/^[A-Za-zé]+ for 1m 2s$/)
    expect(notices[2].text()).toBe(`${'e'.repeat(1000)}…`)
    await notices[2].trigger('click')
    expect(wrapper.findAll('.tv-notice')[2].text()).toBe(long)
  })

  it('CopyReader_选区不含行号与diff标记_015：Read 输出的行号、diff 的 + - 和前导空格看得见但不进选区', async () => {
    // transcript 里 Read 输出的行号是「数字 + 制表符」（历史 bug：按屏幕上的 `N→` 匹配，一条都没命中）
    const readOut = '     1\talpha\n     2\t\n     3\tbeta'
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Read a.ts', name: 'Read', kind: 'tool', text: '{}', lang: null, result: readOut },
        ] },
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Edit b.ts', name: 'Edit', kind: 'diff', text: '+added\n-removed\n kept', lang: 'diff' },
        ] },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 没有摘要的工具：收起时输出预览就在
    const out = wrapper.find('.tc-out')
    expect(out.element.textContent).toBe(readOut)
    expect(selectedText(out.element)).toBe('alpha\n\nbeta')
    // diff：展开后才能选到
    await wrapper.findAll('.tc-head')[1].trigger('click')
    const diff = wrapper.find('.md-code pre')
    expect(diff.text()).toBe('+added\n-removed\n kept')
    expect(selectedText(diff.element)).toBe('added\nremoved\nkept')
    // 普通输出（不是逐行带行号）原样可选
    await wrapper.setProps({ messages: [{
      id: 'a2', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Bash', name: 'Bash', kind: 'tool', text: '{}', lang: null, result: 'total 0\n1\todd\nplain' },
        ] },
      ],
    }] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(selectedText(wrapper.find('.tc-out').element)).toBe('total 0\n1\todd\nplain')
  })

  it('CopyReader_左侧灰点列表_023：每个用户发言一个灰点，预览是该条消息；点击高亮对应的用户块', async () => {
    const text = (id: string, role: string, t: string) => ({ id, role, blocks: [{ kind: 'text', title: '', text: t, lang: null }] })
    const wrapper = mountReader({ messages: [text('u1', 'user', '第一个问题'), text('a1', 'assistant', '回答'), text('u2', 'user', 'b'.repeat(400))] })
    await vi.dynamicImportSettled()
    await flushPromises()
    const dots = wrapper.findAll('.cr-rail-btn')
    expect(dots.length).toBe(2)
    expect(dots[0].find('.cr-rail-tip').text()).toBe('第一个问题')
    // 预览截到 120 字加省略号
    expect(dots[1].find('.cr-rail-tip').text()).toBe(`${'b'.repeat(120)}…`)
    expect(wrapper.findAll('.tv-user')[0].classes()).not.toContain('is-flash')
    await dots[0].trigger('click')
    expect(wrapper.findAll('.tv-user')[0].classes()).toContain('is-flash')
  })

  it('CopyReader_向上翻阅时攒住新消息_022：不在底部时视口内容不变、浮标报条数；点击浮标后上屏', async () => {
    const text = (id: string, t: string) => ({ id, role: 'assistant', blocks: [{ kind: 'text', title: '', text: t, lang: null }] })
    const wrapper = mountReader({ messages: [text('a1', 'one')] })
    await vi.dynamicImportSettled()
    await flushPromises()
    const content = wrapper.find('.cr-content')
    // 离底部还远（正在往上翻阅）
    Object.defineProperty(content.element, 'scrollHeight', { value: 2000, configurable: true })
    Object.defineProperty(content.element, 'clientHeight', { value: 600, configurable: true })
    Object.defineProperty(content.element, 'scrollTop', { value: 100, configurable: true })
    await wrapper.setProps({ messages: [text('a1', 'one'), text('a2', 'two')] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.findAll('.tv-text').map(e => e.text())).toEqual(['one'])
    expect(wrapper.find('.cr-new').text()).toBe('copyReaderNew')
    await wrapper.find('.cr-new').trigger('click')
    await flushPromises()
    expect(wrapper.findAll('.tv-text').map(e => e.text())).toEqual(['one', 'two'])
    expect(wrapper.find('.cr-new').exists()).toBe(false)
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
