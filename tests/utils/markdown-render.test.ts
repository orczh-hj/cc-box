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
    const cells = root.querySelectorAll('th, td')
    expect(fragmentText(selectAll(root))).toBe('层级\t作用\na\tb')
    expect(cells.length).toBe(4)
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
})
