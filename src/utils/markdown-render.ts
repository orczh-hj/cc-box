/**
 * 复制阅读器的 markdown 渲染：表格、公式（KaTeX）、代码高亮（highlight.js）。
 *
 * 渲染结果里的文本仍是纯文本节点（高亮只上色），所以长按选择拿到的就是
 * 看到的文字；markdown 源码只经「块复制键」取（renderMarkdown 返回的 codes
 * 与 HTML 里 data-copy 序号一一对应）。代码块里的纯标记（diff 行首的 + - 空格）
 * 包在 data-nosel 里，不进选区。
 *
 * 依赖较重（KaTeX + highlight.js），调用方用动态 import 按需加载。
 */
import MarkdownIt from 'markdown-it'
import hljs from 'highlight.js/lib/common'
import katex from 'katex'
import 'katex/dist/katex.min.css'

export interface RenderedMarkdown {
  html: string
  /** 代码块原文，序号 = HTML 里的 data-copy */
  codes: string[]
}

/** 文件扩展名 → highlight.js 语言（Write 块的整文件内容） */
const EXT_LANG: Record<string, string> = {
  ts: 'typescript', tsx: 'typescript', mts: 'typescript', js: 'javascript', mjs: 'javascript',
  cjs: 'javascript', jsx: 'javascript', py: 'python', rs: 'rust', go: 'go', java: 'java',
  c: 'c', h: 'c', cpp: 'cpp', cc: 'cpp', hpp: 'cpp', cs: 'csharp', rb: 'ruby', php: 'php',
  swift: 'swift', kt: 'kotlin', scala: 'scala', sh: 'bash', bash: 'bash', zsh: 'bash',
  ps1: 'powershell', json: 'json', yml: 'yaml', yaml: 'yaml', toml: 'ini', xml: 'xml',
  html: 'xml', htm: 'xml', vue: 'xml', svg: 'xml', css: 'css', scss: 'scss', less: 'scss',
  sql: 'sql', md: 'markdown', makefile: 'makefile', dockerfile: 'dockerfile',
}

export function langFromFilename(name: string): string | undefined {
  const ext = name.split('.').pop()?.toLowerCase() ?? ''
  if (ext === name.toLowerCase()) return name.toLowerCase() === 'makefile' ? 'makefile' : undefined
  return EXT_LANG[ext]
}

function escapeHtml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
}

/** diff 逐行渲染：行首的 + / - / 空格只是标记，包进 data-nosel——看得见、按语法着色，
 *  但不进选区（选中复制得到纯内容）。文件头两行的 --- / +++ 是文件名不是内容 */
function renderDiffLines(content: string): string {
  return content.split('\n').map((line, i) => {
    const sign = line[0] ?? ''
    if (i < 2 && /^(---|\+\+\+) /.test(line)) {
      return `<span class="diff-sign hljs-meta">${escapeHtml(line)}</span>`
    }
    if (sign === '+' || sign === '-' || sign === ' ') {
      const cls = sign === '+' ? 'add' : sign === '-' ? 'del' : 'ctx'
      return `<span class="diff-sign ${cls}" data-nosel>${escapeHtml(sign)}</span>${escapeHtml(line.slice(1))}`
    }
    if (line.startsWith('@@')) return `<span class="hljs-meta">${escapeHtml(line)}</span>`
    return escapeHtml(line)
  }).join('\n')
}

/** 渲染一段代码为带「复制」键的代码块；codes 追加原文 */
function renderCode(content: string, lang: string, codes: string[]): string {
  let body: string
  try {
    body = lang === 'diff'
      ? renderDiffLines(content)
      : lang && hljs.getLanguage(lang)
        ? hljs.highlight(content, { language: lang, ignoreIllegals: true }).value
        : escapeHtml(content)
  } catch {
    body = escapeHtml(content)
  }
  const idx = codes.push(content) - 1
  return (
    `<div class="md-code"><div class="md-code-head" data-nosel>`
    + `<span class="md-code-lang">${escapeHtml(lang)}</span>`
    + `<button class="md-copy" data-copy="${idx}" aria-label="copy code"></button>`
    + `</div><pre><code class="hljs language-${escapeHtml(lang)}">${body}</code></pre></div>`
  )
}

function katexOk(tex: string, display: boolean): boolean {
  try {
    katex.renderToString(tex, { displayMode: display, throwOnError: true })
    return true
  } catch {
    return false
  }
}

/** 独行公式：KaTeX 块级渲染，右上角带一个复制 LaTeX 源码的键（图标同代码块的复制键；
 *  复制后的反馈不一样，见 TranscriptView 的 .md-formula-copy） */
function renderDisplayMath(tex: string): string {
  return (
    `<span class="md-formula">`
    + `<button class="md-copy md-formula-copy" data-copy-tex="${escapeHtml(tex)}" aria-label="copy formula" data-nosel></button>`
    + katex.renderToString(tex, { displayMode: true, throwOnError: false })
    + `</span>`
  )
}

type MarkdownInstance = InstanceType<typeof MarkdownIt>

function makeRenderer(codes: string[]): MarkdownInstance {
  const md = new MarkdownIt({ html: false, linkify: false, breaks: false })
  // 不渲染图片：transcript 内容来自会话，不可信；外链图片会让浏览器自动请求
  // 第三方地址（暴露 IP、可被用于追踪）。同原版：图片只显示地址——分词照常（才能拿到
  // 地址），渲染规则换成输出地址文字，不产生 <img>
  md.renderer.rules.image = (tokens, idx) => escapeHtml(tokens[idx].attrGet('src') ?? '')
  // 不解析删除线：模型常用 ~ 表示「大约」（如 ~100），同原版 configureMarked
  md.disable('strikethrough')

  md.renderer.rules.fence = (tokens, idx) => {
    const token = tokens[idx]
    return renderCode(token.content, token.info.trim().split(/\s+/)[0] ?? '', codes)
  }
  md.renderer.rules.code_block = (tokens, idx) => renderCode(tokens[idx].content, '', codes)

  // 块级公式：$$ 独占一行 … $$（规则同 fence，无匹配按普通段落处理）
  md.block.ruler.before('fence', 'math_block', (state, startLine, endLine) => {
    const begin = state.bMarks[startLine] + state.tShift[startLine]
    if (state.src.charCodeAt(begin) !== 0x24 || state.src.charCodeAt(begin + 1) !== 0x24) return false
    const open = state.getLines(startLine, startLine + 1, 0, false)
    if (open.trim() !== '$$') return false
    let line = startLine + 1
    for (; line < endLine; line++) {
      if (state.getLines(line, line + 1, 0, false).trim() === '$$') break
    }
    if (line >= endLine) return false
    const tex = state.getLines(startLine + 1, line, state.blkIndent, true).trim()
    const token = state.push('math_block', 'div', 0)
    token.block = true
    token.content = tex
    token.map = [startLine, line + 1]
    state.line = line + 1
    return true
  })
  md.renderer.rules.math_block = (tokens, idx) => {
    const tex = tokens[idx].content
    if (!katexOk(tex, true)) return `<p>${escapeHtml(`$$\n${tex}\n$$`)}</p>`
    return renderDisplayMath(tex)
  }

  // 段落里的块级公式：$$…$$ 不独占一行（跟在引出文字后面，前后各空一格）。
  // 独占一行的由上方 math_block 处理；没有闭合的 $$ 当普通文字
  md.inline.ruler.after('escape', 'math_display', (state, silent) => {
    const src = state.src
    const start = state.pos
    if (!src.startsWith('$$', start)) return false
    const end = src.indexOf('$$', start + 2)
    if (end === -1 || end + 2 > state.posMax) return false
    const body = src.slice(start + 2, end).trim()
    if (!body) return false
    if (silent) return true
    if (!katexOk(body, true)) return false
    const token = state.push('math_display', 'span', 0)
    token.content = body
    state.pos = end + 2
    return true
  })
  // 渲染规则按 idx 取当前 token（inline 子 token 不在 0 位）
  md.renderer.rules.math_display = (tokens, idx) => renderDisplayMath(tokens[idx].content)

  // 行内公式：$…$。收紧匹配，避开 shell 变量与金额：内侧不留空格、
  // 结尾 $ 后不接数字、内容非空。`$$` 开头不在此处理（没配成块级公式时原样显示，
  // 历史问题：曾把它当成 `$` + 行内公式，渲染成「$公式$」）
  md.inline.ruler.after('math_display', 'math_inline', (state, silent) => {
    const src = state.src
    const start = state.pos
    if (src.charCodeAt(start) !== 0x24 || start + 1 >= state.posMax) return false
    if (src.charCodeAt(start + 1) === 0x24) return false
    const prev = start > 0 ? src[start - 1] : ''
    if (/\d\\$/.test(prev)) return false
    let end = src.indexOf('$', start + 1)
    while (end !== -1 && end < state.posMax) {
      const body = src.slice(start + 1, end)
      if (body && !/^\s|\s$/.test(body) && !/\d/.test(src[end + 1] ?? '')) {
        if (silent) return true
        if (!katexOk(body, false)) return false
        const token = state.push('math_inline', 'span', 0)
        token.content = body
        state.pos = end + 1
        return true
      }
      end = src.indexOf('$', end + 1)
    }
    return false
  })
  md.renderer.rules.math_inline = (tokens, idx) =>
    katex.renderToString(tokens[idx].content, { displayMode: false, throwOnError: false })

  // 外链在新页打开（阅读器是覆盖层，当前页离开即丢失终端视图）
  const defaultLink = md.renderer.rules.link_open ?? ((tokens, idx, options, _env, self) => self.renderToken(tokens, idx, options))
  md.renderer.rules.link_open = (tokens, idx, options, env, self) => {
    tokens[idx].attrSet('target', '_blank')
    tokens[idx].attrSet('rel', 'noopener')
    return defaultLink(tokens, idx, options, env, self)
  }
  return md
}

/** 渲染 markdown 源码；codes 顺序与 HTML 里 data-copy 序号一致 */
export function renderMarkdown(source: string): RenderedMarkdown {
  const codes: string[] = []
  return { html: makeRenderer(codes).render(source), codes }
}

/** 代码块（diff / Write 整文件）：包成围栏后走同一渲染路径 */
export function renderCodeBlock(code: string, lang: string): RenderedMarkdown {
  const codes: string[] = []
  return { html: renderCode(code, lang, codes), codes }
}
