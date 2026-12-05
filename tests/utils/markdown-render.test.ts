/** @vitest-environment jsdom */
import { describe, it, expect } from 'vitest'
import { fragmentText, selectionTextIn } from '@/utils/selection-text'
import { renderMarkdown, renderCodeBlock, langFromFilename } from '@/utils/markdown-render'

function el(html: string): HTMLElement {
  const d = document.createElement('div')
  d.innerHTML = html
  return d
}

describe('selectionTextIn：按渲染后的 DOM 提取选区', () => {
  it('Selection_表格_单元格制表符_行换行_001', () => {
    // 真值：粘到表格软件应得 2 行 2 列
    const root = el('<table><tr><th>层级</th><th>作用</th></tr><tr><td>a</td><td>b</td></tr></table>')
    expect(fragmentText(selectAll(root))).toBe('层级\t作用\na\tb')
  })

  it('Selection_跳过复制键与标题栏_002', () => {
    const root = el(
      '<p>前文</p><div class="md-code"><div class="md-code-head" data-nosel><span>ts</span><button>复制</button></div><pre><code>let a = 1\n</code></pre></div>'
    )
    expect(fragmentText(selectAll(root))).toBe('前文\n\nlet a = 1')
  })

  it('Selection_选区在_root_外返回空_003', () => {
    const root = el('<p>里面</p>')
    const outside = el('<p>外面</p>')
    document.body.append(root, outside)
    const p = outside.querySelector('p')!
    const range = document.createRange()
    range.selectNodeContents(p)
    const sel = window.getSelection()!
    sel.removeAllRanges()
    sel.addRange(range)
    expect(selectionTextIn(root)).toBe('')
  })

  it('Selection_未展开的折叠块只带标题_004：没显示的思考过程、工具输出不进剪贴板', () => {
    const root = el(
      '<p>前</p>'
      + '<details><summary data-nosel>思考过程</summary><pre>没显示的思考</pre></details>'
      + '<details open><summary data-nosel>Edit a.rs</summary><pre>+a</pre></details>'
      + '<p>后</p>'
    )
    // 真值：没展开的内容不可见，不应被复制；展开的可见，应该被复制（标题栏 data-nosel 不算）
    expect(fragmentText(selectAll(root))).toBe('前\n\n+a\n\n后')
  })

  it('Selection_代码块空白原样_005：行尾空格与连续空行是内容', () => {
    const root = el('<p>普通  </p><pre><code>let a = 1  \n\n\n\nlet b = 2</code></pre>')
    expect(fragmentText(selectAll(root))).toBe('普通\n\nlet a = 1  \n\n\n\nlet b = 2')
  })
})

function selectAll(root: HTMLElement): DocumentFragment {
  const range = document.createRange()
  range.selectNodeContents(root)
  return range.cloneContents()
}

describe('markdown 渲染：长按看到文字，复制键取源码', () => {
  it('Markdown_代码块复制序号对应原文_001', () => {
    // 真值：围栏内代码原样（去掉围栏行），第二个块序号为 1
    const r = renderMarkdown('说明\n\n```ts\nconst a = 1\n```\n\n```\nplain <b>\n```\n')
    expect(r.codes).toEqual(['const a = 1\n', 'plain <b>\n'])
    expect(r.html).toContain('data-copy="0"')
    expect(r.html).toContain('data-copy="1"')
    // html 关闭：正文里的标签不执行
    expect(r.html).not.toContain('<b>plain')
    // 高亮后的 DOM 里仍是纯文本节点
    const text = el(r.html).querySelector('code')!.textContent
    expect(text).toBe('const a = 1\n')
  })

  it('Markdown_表格与公式_002', () => {
    const r = renderMarkdown('| a | b |\n|---|---|\n| 1 | 2 |\n\n行内 $x^2$ 与 $5 和 echo $HOME')
    expect(el(r.html).querySelectorAll('th').length).toBe(2)
    expect(el(r.html).querySelectorAll('.katex').length).toBe(1)
    // 渲染的是公式本身，前面的文字不被吞进公式（历史 bug：渲染规则误取 tokens[0]）
    expect(el(r.html).querySelector('annotation')!.textContent).toBe('x^2')
    expect(el(r.html).querySelector('p')!.textContent!.startsWith('行内 ')).toBe(true)
    // 非公式部分原样留在文本里
    expect(el(r.html).textContent).toContain('$5 和 echo $HOME')
  })

  it('Markdown_独立代码块与文件名语言_003', () => {
    expect(renderCodeBlock('+a\n-b', 'diff').codes).toEqual(['+a\n-b'])
    expect(langFromFilename('main.rs')).toBe('rust')
    expect(langFromFilename('a.b.TS')).toBe('typescript')
    expect(langFromFilename('unknown')).toBeUndefined()
  })

  it('Markdown_不信任会话内容_004：图片不渲染（不向第三方发请求），脚本链接被拦', () => {
    const r = renderMarkdown('![追踪](https://tracker.example/p.png)\n\n[点我](javascript:alert(1))\n\n<svg onload="alert(1)"></svg>')
    const d = el(r.html)
    // 真值：不可信内容不能产生会发请求的元素或可执行链接
    expect(d.querySelector('img')).toBeNull()
    expect(d.querySelector('svg')).toBeNull()
    expect(d.querySelector('a[href^="javascript:"]')).toBeNull()
    expect(r.html).not.toContain('onload="alert')
  })

  it('Markdown_对齐原版渲染规则_006：不解析删除线，图片只显示地址，标题各级同级', () => {
    // 真值：原版 configureMarked 关掉删除线（~ 常表示「大约」）；applyMarkdown 的 image 只返回地址
    const r = renderMarkdown('约 ~100~ 个\n\n![图](https://example.com/a.png)\n\n# 一\n\n### 三')
    const d = el(r.html)
    expect(d.querySelector('del')).toBeNull()
    expect(d.querySelector('img')).toBeNull()
    expect(d.querySelector('p:nth-of-type(2)')!.textContent).toBe('https://example.com/a.png')
    expect(d.textContent).toContain('约 ~100~ 个')
    expect(d.querySelectorAll('h1, h3').length).toBe(2)
  })

  it('Markdown_写在段中的独行公式_005：`$$…$$` 不独占一行也渲染成块级公式', () => {
    // 真值：历史会话里最常见的写法——公式跟在引出文字后面，前后各空一格，不换行
    const r = renderMarkdown('**数学形式**： $$L_{align} = \\|h_j\\|^2$$ **作用**：把每个 $h$ 拉向')
    const d = el(r.html)
    expect(d.querySelectorAll('.katex-display').length).toBe(1)
    expect(d.querySelector('.katex-display annotation')!.textContent).toBe('L_{align} = \\|h_j\\|^2')
    // 真值：公式外的文字原样保留，`$` 定界符不显示；后面的行内公式照常
    expect(d.textContent).toContain('数学形式')
    expect(d.textContent).toContain('作用')
    expect(d.textContent).not.toContain('$$')
    expect([...d.querySelectorAll('.katex annotation')].map(a => a.textContent)).toEqual(['L_{align} = \\|h_j\\|^2', 'h'])

    // 真值：独行公式带一个复制 LaTeX 源码的键（键不进选区）
    const btn = d.querySelector('.md-formula [data-copy-tex]') as HTMLElement
    expect(btn.dataset.copyTex).toBe('L_{align} = \\|h_j\\|^2')
    expect(btn.hasAttribute('data-nosel')).toBe(true)

    // 真值：`$$` 没配成块级公式时原样显示，不再当成 `$` + 行内公式渲染成「$公式$」（历史 bug）
    const raw = el(renderMarkdown('$$x = \\really{y}$$').html)
    expect(raw.querySelector('.katex')).toBeNull()
    expect(raw.textContent).toContain('$$x = \\really{y}$$')

    // 真值：`$$` 独占一行的写法不受影响；没有闭合 `$$` 的当普通文字
    const own = el(renderMarkdown('前\n\n$$\nx = y\n$$\n\n后').html)
    expect(own.querySelectorAll('.katex-display').length).toBe(1)
    const unclosed = renderMarkdown('价格是 $$ 5')
    expect(el(unclosed.html).querySelector('.katex')).toBeNull()
    expect(el(unclosed.html).textContent).toContain('$$')
  })
})
