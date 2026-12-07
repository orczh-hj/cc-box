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
  messages: null as TranscriptMessage[] | null,
  hasMore: false,
  loading: false,
}

function mountReader(props: Partial<typeof PROPS> = {}) {
  return mount(TerminalCopyReader, { props: { ...PROPS, ...props } })
}

describe('TerminalCopyReader（阅读器模式）', () => {
  beforeEach(() => {
    mockT.mockClear()
    mockCopyText.mockClear()
  })
  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('CopyReader_没有顶栏_002：阅读器里没有模式切换和复制按钮（切换靠终端右上角的按钮，复制走系统原生选择）', () => {
    const wrapper = mountReader()
    expect(wrapper.findAll('button').filter(b => !b.classes().includes('cr-rail-btn') && !b.classes().includes('cr-new')).length).toBe(0)
  })

  it('CopyReader_没有消息_003：transcript 还不可用时显示欢迎占位，消息到达后换成正文', async () => {
    const wrapper = mountReader({ cwd: 'C:\\proj' })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 内容同原版终端的欢迎框：问候、小螃蟹、当前目录
    const empty = wrapper.find('.cr-empty')
    expect(empty.text()).toContain('Claude Code')
    expect(empty.text()).toContain('Welcome back!')
    expect(empty.text()).toContain('C:\\proj')
    expect(empty.find('.cr-welcome-crab').exists()).toBe(true)
    expect(wrapper.find('.tv').exists()).toBe(false)
    // 消息到达（更早的还有，没加载到开头）：换成正文，不显示欢迎卡片
    await wrapper.setProps({ hasMore: true, messages: [{ id: 'a1', role: 'assistant', blocks: [{ kind: 'text', title: '', text: 'hi', lang: null }] }] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.find('.cr-empty').exists()).toBe(false)
    expect(wrapper.text()).toContain('hi')
  })

  it('CopyReader_系统内容与其他块折叠_011：不带角色头，标题按类型', async () => {
    const messages = [
      { id: 'n1', role: 'system', blocks: [{ kind: 'system', title: 'system', text: '<task-notification>x</task-notification>', lang: null }] },
      { id: 'c1', role: 'system', blocks: [{ kind: 'system', title: 'system', text: '<local-command-stdout>/clear</local-command-stdout>', lang: null }] },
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
    expect(summaries).toEqual(['copyReaderSystem', 'copyReaderSystem', 'copyReaderOther · future_block'])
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
    // 已到开头：不请求；没有「已到开头」的状态条，改为在第一条消息上方显示欢迎卡片
    await wrapper.setProps({ loading: false, hasMore: false })
    await content.trigger('scroll')
    expect(wrapper.emitted('loadMore')!.length).toBe(1)
    expect(wrapper.find('.cr-loadmore').exists()).toBe(false)
    expect(wrapper.find('.cr-empty.at-top .cr-welcome').exists()).toBe(true)
    // 还没加载到开头时不显示欢迎卡片
    await wrapper.setProps({ hasMore: true })
    expect(wrapper.find('.cr-empty').exists()).toBe(false)
  })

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
    // 用户发言：背景块，行首 ❯（不进选区）+ 纯文本，不带 Claude 的圆点、不走 markdown
    const users = wrapper.findAll('.tv-user')
    expect(users.length).toBe(1)
    expect(users[0].find('.tv-user-text').text()).toBe('question')
    expect(users[0].find('.tv-user-ptr').attributes('data-nosel')).toBeDefined()
    expect(users[0].find('.md-body').exists()).toBe(false)
    // Claude 正文：每块一个圆点
    const bodies = wrapper.findAll('.tv-text .md-body').map(b => b.text())
    expect(bodies).toEqual(['one', 'two', 'three'])
    expect(wrapper.findAll('.tv-dot').length).toBe(3)
    expect(wrapper.find('.tv-fold summary').text()).toBe('copyReaderSystem')
  })

  it('CopyReader_用户发言时间与中段折叠_017：块内显示时间；超过 180 行只留收尾 80 行，点「···」展开', async () => {
    const long = Array.from({ length: 250 }, (_, i) => `line ${i + 1}`).join('\n')
    const messages = [
      { id: 'u1', role: 'user', timestamp: '2026-12-03T01:02:00.000Z', blocks: [
        { kind: 'text', title: '', text: long, lang: null },
      ] },
      { id: 'u2', role: 'user', blocks: [{ kind: 'text', title: '', text: 'short', lang: null }] },
    ]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const users = wrapper.findAll('.tv-user')
    // 时间按本地时区渲染：只断言存在
    expect(users[0].find('.tv-time').exists()).toBe(true)
    const parts = users[0].findAll('.tv-user-text')
    expect(parts[0].text()).toBe(Array.from({ length: 80 }, (_, i) => `line ${i + 1}`).join('\n'))
    expect(parts[1].text()).toBe(Array.from({ length: 80 }, (_, i) => `line ${i + 171}`).join('\n'))
    expect(users[0].find('.tv-more').text()).toBe('··· copyReaderExpandMiddle ···')
    await users[0].find('.tv-more').trigger('click')
    expect(users[0].find('.tv-more').exists()).toBe(false)
    expect(users[0].find('.tv-user-text').text()).toBe(long)
    // 短发言不折叠
    expect(users[1].find('.tv-time').exists()).toBe(false)
    expect(users[1].find('.tv-more').exists()).toBe(false)
  })

  it('CopyReader_正文与工具输出中段折叠_025：长正文收尾两段各自渲染，切点避开代码围栏；工具输出同理', async () => {
    const code = ['```ts', ...Array.from({ length: 60 }, (_, i) => `const a${i} = ${i};`), '```'].join('\n')
    const text = [code, ...Array.from({ length: 110 }, (_, i) => `para ${i + 1}`), code].join('\n\n')
    const out = Array.from({ length: 300 }, (_, i) => `out ${i + 1}`).join('\n')
    const wrapper = mountReader({ messages: [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'text', title: '', text, lang: null },
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Bash', name: 'Bash', kind: 'tool', text: '{}', lang: null, result: out },
        ] },
      ],
    }] })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 正文：收尾两段（两个 md-body）+ 一个展开按钮；两段里都没有未闭合的代码块
    const bodies = wrapper.findAll('.tv-text .md-body')
    expect(bodies.length).toBe(2)
    expect(bodies[0].text()).toContain('const a0 = 0;')
    expect(bodies[0].text()).not.toContain('para 110')
    expect(bodies[1].text()).toContain('para 110')
    expect(wrapper.find('.tv-text .tv-more').exists()).toBe(true)
    await wrapper.find('.tv-text .tv-more').trigger('click')
    expect(wrapper.findAll('.tv-text .md-body').length).toBe(1)
    // 工具输出：展开后 300 行也只留收尾 80 行
    await wrapper.find('.tc-head').trigger('click')
    const outs = wrapper.findAll('.tc-full .tc-out')
    expect(outs.length).toBe(2)
    expect(outs[0].text().split('\n')[0]).toBe('out 1')
    expect(outs[1].text().split('\n')[0]).toBe('out 221')
    await wrapper.find('.tc-more').trigger('click')
    expect(wrapper.findAll('.tc-full .tc-out').length).toBe(1)
    expect(wrapper.find('.tc-full .tc-out').text().split('\n').length).toBe(300)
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

  it('CopyReader_独行公式复制键_020：每个独行公式一个复制键，点它复制 LaTeX 源码；代码块的复制键不受影响', async () => {
    // 真值：独行公式两种来源（$$ 独占一行、写在段落里）都带复制键，复制的是公式本身（不带 $$）
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'text', title: '', text: '前\n\n$$\nx = y\n$$\n\n说明： $$a = b$$ 后\n\n```js\nlet c = 1\n```', lang: null },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const btns = wrapper.findAll('.md-formula [data-copy-tex]')
    expect(btns.length).toBe(2)
    await btns[0].trigger('click')
    expect(mockCopyText).toHaveBeenLastCalledWith('x = y')
    await btns[1].trigger('click')
    expect(mockCopyText).toHaveBeenLastCalledWith('a = b')
    await wrapper.find('.md-code [data-copy]').trigger('click')
    expect(mockCopyText).toHaveBeenLastCalledWith('let c = 1\n')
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

  it('CopyReader_展开不重复输出_028：Bash 这类没有摘要的调用，展开后收起态的输出预览让位，收起时恢复', async () => {
    const result = Array.from({ length: 30 }, (_, i) => `line-${i + 1}`).join('\n')
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Bash ls', name: 'Bash', kind: 'tool', text: '{}', lang: null, input: { command: 'ls' }, result },
        ] },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 收起：结果行是前 8 行预览 + 折行提示
    const quote = wrapper.find('.tc > .tc-out')
    expect(quote.text()).toContain('line-8')
    expect(quote.text()).toContain('+22 lines')
    // 展开：预览让位，完整输出只在 .tc-full 里出现一次
    await wrapper.find('.tc-head').trigger('click')
    expect(wrapper.find('.tc > .tc-out').exists()).toBe(false)
    expect(wrapper.findAll('.tc-out').length).toBe(1)
    expect(wrapper.find('.tc-full .tc-out').text()).toContain('line-30')
    // 收起：预览恢复
    await wrapper.find('.tc-head').trigger('click')
    expect(wrapper.find('.tc > .tc-out').exists()).toBe(true)
    wrapper.unmount()
  })

  it('CopyReader_展开完整命令_029：Bash 展开后显示完整命令（摘要被截断的部分也在），可读的入参文本而不是 JSON', async () => {
    // 超过 160 字符 / 2 行的多行命令：调用行摘要会截断
    const command = ['python3 -c "', ...Array.from({ length: 6 }, (_, i) => `line-${i + 1} of a very long script that keeps going`), '"'].join('\n')
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Bash', name: 'Bash', kind: 'tool', text: '{"command":"..."}', lang: null, input: { command }, result: 'done' },
        ] },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 收起：只有调用行（摘要截断），没有命令块
    expect(wrapper.find('.tc-cmd').exists()).toBe(false)
    expect(wrapper.find('.tc-call').text()).toContain('…')
    // 展开：完整命令块在输出之前，末尾的行也在（没被截断）；不是原始 JSON
    await wrapper.find('.tc-head').trigger('click')
    const cmd = wrapper.find('.tc-cmd')
    expect(cmd.exists()).toBe(true)
    expect(cmd.text()).toContain(command)
    expect(cmd.text()).not.toContain('{')
    // 命令块后面跟着完整输出
    expect(wrapper.find('.tc-cmd + .tc-quote').exists()).toBe(true)
    // 收起：命令块消失
    await wrapper.find('.tc-head').trigger('click')
    expect(wrapper.find('.tc-cmd').exists()).toBe(false)
    wrapper.unmount()
  })

  it('CopyReader_完整命令块按需出现_030：单字段与摘要相同不重复显示；多字段入参（Task 的 prompt）完整可见', async () => {
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Read a.ts', name: 'Read', kind: 'tool', text: '{"file_path":"/p/src/a.ts"}', lang: null, input: { file_path: '/p/src/a.ts' }, result: 'x', toolUseResult: { type: 'text', file: { numLines: 1 } } },
        ] },
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Task', name: 'Task', kind: 'tool', text: '{"description":"找入口","prompt":"搜索一下"}', lang: null, input: { description: '找入口', prompt: '搜索一下' } },
        ] },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    // Read：路径本就不截断，展开不重复显示一块一样的命令
    const tcs = wrapper.findAll('.tc')
    await tcs[0].find('.tc-head').trigger('click')
    expect(tcs[0].find('.tc-cmd').exists()).toBe(false)
    // Task（还没有结果）：完整命令块带上 prompt；不是只剩 description 的 JSON
    await tcs[1].find('.tc-head').trigger('click')
    const cmd = tcs[1].find('.tc-cmd')
    expect(cmd.exists()).toBe(true)
    expect(cmd.text()).toContain('找入口')
    expect(cmd.text()).toContain('搜索一下')
    expect(tcs[1].find('.tc-full .tc-quote').exists()).toBe(false)
    wrapper.unmount()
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
    expect(wrapper.findAll('.tv-text .md-body').map(e => e.text())).toEqual(['new1'])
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
    expect(wrapper.findAll('.tv-text .md-body').map(e => e.text())).toEqual(['old1', 'old2', 'new1'])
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
    expect(notices[1].text()).toMatch(/^✻ [A-Za-zé]+ for 1m 2s$/)
    expect(notices[2].text()).toBe(`${'e'.repeat(1000)}…`)
    await notices[2].trigger('click')
    expect(wrapper.findAll('.tv-notice')[2].text()).toBe(long)
  })

  it('CopyReader_进行中提示_027：working 时消息流末尾一行提示；本轮耗时行落盘后让位，不叠在一起', async () => {
    const speech = { id: 'u1', role: 'user', blocks: [{ kind: 'text', title: '', text: 'hi', lang: null }], timestamp: new Date().toISOString() }
    const messages = [speech, { id: 'a1', role: 'assistant', blocks: [{ kind: 'text', title: '', text: 'working on it', lang: null }] }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    // 没在工作：没有这一行
    expect(wrapper.find('.tv-working').exists()).toBe(false)
    // 工作中：末尾出现「✻ 动词… 秒数」，排在消息流的最后
    await wrapper.setProps({ working: true })
    await flushPromises()
    const row = wrapper.find('.tv-working')
    expect(row.text()).toMatch(/^✻ .+… \d+s$/)
    expect(wrapper.find('.tv').element.lastElementChild).toBe(row.element)
    // 本轮耗时行已经落盘、完成事件还没到：让位，不和「✻ Brewed for 40s」叠在一起
    await wrapper.setProps({
      messages: [...messages, { id: 'd1', role: 'system', blocks: [{ kind: 'duration', title: '', text: '40000', lang: null }] }],
    })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.find('.tv-working').exists()).toBe(false)
    expect(wrapper.text()).toContain(' for 40s')
    wrapper.unmount()
  })

  it('CopyReader_选区标记_015：Read 输出的行号、diff 的行号和 + - 标记是纯标记（data-nosel），内容原样', async () => {
    // transcript 里 Read 输出的行号是「数字 + 制表符」（终端上的 `→` 是 CLI 现场渲染的）
    const readOut = '     1\talpha\n     2\t\n     3\tbeta'
    const messages = [{
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Read a.ts', name: 'Read', kind: 'tool', text: '{}', lang: null, result: readOut },
        ] },
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Edit b.ts', name: 'Edit', kind: 'diff', text: '+added\n-removed\n kept', lang: 'diff',
            toolUseResult: { oldStart: 10, newStart: 10 } },
        ] },
      ],
    }]
    const wrapper = mountReader({ messages })
    await vi.dynamicImportSettled()
    await flushPromises()
    const out = wrapper.find('.tc-out')
    expect(out.element.textContent).toBe(readOut)
    expect(out.find('.tc-ln').attributes('data-nosel')).toBeDefined()
    // diff 默认展开：行号按 newStart 起，删除行按旧文件计；行号与标记不进选区
    expect(wrapper.findAll('.tc-diff-line').map(l => l.classes())).toEqual([
      ['tc-diff-line', 'add'], ['tc-diff-line', 'del'], ['tc-diff-line', 'ctx'],
    ])
    expect(wrapper.findAll('.tc-diff-text').map(t => t.text())).toEqual(['added', 'removed', 'kept'])
    expect(wrapper.findAll('.tc-diff-ln').map(t => t.text())).toEqual(['10', '10', '11'])
    expect(wrapper.findAll('.tc-diff-sign').map(t => t.text())).toEqual(['+', '-', ''])
    expect(wrapper.findAll('.tc-diff [data-nosel]').length).toBe(6)
    // 普通输出（不是逐行带行号）不加行号标记
    await wrapper.setProps({ messages: [{
      id: 'a2', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'Bash', name: 'Bash', kind: 'tool', text: '{}', lang: null, result: 'total 0\n1\todd\nplain' },
        ] },
      ],
    }] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.find('.tc-out').find('.tc-ln').exists()).toBe(false)
  })

  it('CopyReader_左侧灰点列表_023：每个用户发言一个灰点，预览是该条消息；点击高亮对应的用户块', async () => {
    const text = (id: string, role: string, t: string) => ({ id, role, blocks: [{ kind: 'text', title: '', text: t, lang: null }] })
    const wrapper = mountReader({ messages: [text('u1', 'user', '第一个问题'), text('a1', 'assistant', '回答'), text('u2', 'user', 'b'.repeat(400))] })
    await vi.dynamicImportSettled()
    await flushPromises()
    const dots = wrapper.findAll('.cr-rail-dots .cr-rail-btn')
    expect(dots.length).toBe(2)
    // 上下箭头也带悬停提示
    expect(wrapper.findAll('.cr-rail-edge .cr-rail-tip').map(e => e.text())).toEqual(['copyReaderToTop', 'copyReaderToBottom'])
    expect(dots[0].find('.cr-rail-tip').text()).toBe('第一个问题')
    // 预览截到 120 字加省略号
    expect(dots[1].find('.cr-rail-tip').text()).toBe(`${'b'.repeat(120)}…`)
    expect(wrapper.findAll('.tv-user')[0].classes()).not.toContain('is-flash')
    await dots[0].trigger('click')
    expect(wrapper.findAll('.tv-user')[0].classes()).toContain('is-flash')
  })

  it('CopyReader_diff词级高亮_024：删除行与新增行配对做词级 diff，只给改动的字符加第二层底色；改动过大不标', async () => {
    const diff = (text: string) => ({
      id: 'a1', role: 'assistant', blocks: [
        { kind: 'tools', title: '1', text: '', lang: null, children: [
          { title: 'a.rs', name: 'Edit', kind: 'diff', text, lang: 'diff', input: { file_path: '/p/a.rs', old_string: 'x' } },
        ] },
      ],
    })
    // 一对只有小改动（标出改动的字符），一对整行都变（改动占比超过 0.4，不标）
    const wrapper = mountReader({ messages: [diff('-const a = 1;\n+const a = 2;\n-first line here\n+completely different words')] })
    await vi.dynamicImportSettled()
    await flushPromises()
    const lines = wrapper.findAll('.tc-diff-line')
    expect(lines.map(l => l.classes())).toEqual([
      ['tc-diff-line', 'del'], ['tc-diff-line', 'add'], ['tc-diff-line', 'del'], ['tc-diff-line', 'add'],
    ])
    // 配对的第 1、2 行：只有变动的字符带 word 底色（分号是单独的记号，没变，不带）
    expect(lines[0].findAll('.word').map(w => w.text())).toEqual(['1'])
    expect(lines[1].findAll('.word').map(w => w.text())).toEqual(['2'])
    // 配对的第 3、4 行：整行同色
    expect(lines[2].findAll('.word').length).toBe(0)
    expect(lines[3].findAll('.word').length).toBe(0)
    // 文本仍是完整的一行
    expect(lines[0].find('.tc-diff-text').text()).toBe('const a = 1;')
  })

  it('CopyReader_初始进入不弹新消息_026：刚打开、内容还没贴底时来了新消息，直接上屏，不出浮标', async () => {
    const text = (id: string, t: string) => ({ id, role: 'assistant', blocks: [{ kind: 'text', title: '', text: t, lang: null }] })
    const wrapper = mountReader({ messages: [text('a1', 'one')] })
    await vi.dynamicImportSettled()
    await flushPromises()
    const content = wrapper.find('.cr-content')
    // 模拟「内容渲染后高度还在变、尚未贴底」：此时没有用户的滚动事件
    Object.defineProperty(content.element, 'scrollHeight', { value: 2000, configurable: true })
    Object.defineProperty(content.element, 'clientHeight', { value: 600, configurable: true })
    // scrollTop 在真实 DOM 上可写：组件渲染完会直接赋值滚到底，这里也必须可写
    Object.defineProperty(content.element, 'scrollTop', { value: 0, configurable: true, writable: true })
    await wrapper.setProps({ messages: [text('a1', 'one'), text('a2', 'two')] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.find('.cr-new').exists()).toBe(false)
    expect(wrapper.findAll('.tv-text .md-body').map(e => e.text())).toEqual(['one', 'two'])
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
    Object.defineProperty(content.element, 'scrollTop', { value: 100, configurable: true, writable: true })
    // 用户往上翻：滚动事件表明离开了底部
    await content.trigger('scroll')
    await wrapper.setProps({ messages: [text('a1', 'one'), text('a2', 'two')] })
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(wrapper.findAll('.tv-text .md-body').map(e => e.text())).toEqual(['one'])
    expect(wrapper.find('.cr-new').text()).toBe('copyReaderNew')
    await wrapper.find('.cr-new').trigger('click')
    await flushPromises()
    expect(wrapper.findAll('.tv-text .md-body').map(e => e.text())).toEqual(['one', 'two'])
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
