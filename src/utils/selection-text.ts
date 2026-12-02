/**
 * 选区 → 文本：按渲染后的 DOM 提取（长按复制拿到的是「看到的文字」）。
 *
 * 不用 selection.toString()：表格在移动端 Safari 上跨单元格选区容易丢内容
 * 或粘成一串。这里按块边界补换行、单元格之间补制表符，粘到表格软件能直接成表；
 * 带 data-nosel 的元素（复制键、代码块标题栏）跳过；没展开的折叠块只带标题
 * （cloneContents 按复制 DOM，不管显示与否，不处理会把没显示的思考过程、
 * 工具输出一起带出来）。
 */

const BLOCK_PREFIX: Record<string, string> = {
  P: '\n\n', H1: '\n\n', H2: '\n\n', H3: '\n\n', H4: '\n\n', H5: '\n\n', H6: '\n\n',
  LI: '\n', UL: '\n', OL: '\n', BLOCKQUOTE: '\n\n', PRE: '\n\n', DIV: '\n',
  TABLE: '\n\n', TR: '\n', DETAILS: '\n', SUMMARY: '\n',
}

/** 一段选中文本；pre = 来自代码块（原样保留，不做空白整理） */
interface Piece {
  text: string
  pre: boolean
}

function walk(node: Node, inPre: boolean, out: Piece[]) {
  if (node.nodeType === Node.TEXT_NODE) {
    out.push({ text: node.nodeValue ?? '', pre: inPre })
    return
  }
  // KaTeX 的 MathML / SVG 不是 HTMLElement（里面的 annotation 是公式源码，不该进剪贴板）
  if (!(node instanceof HTMLElement)) return
  const tag = node.tagName
  if (tag === 'BR') {
    out.push({ text: '\n', pre: inPre })
    return
  }
  if (node.hasAttribute('data-nosel')) return
  if (tag === 'TD' || tag === 'TH') {
    if (node.previousElementSibling) out.push({ text: '\t', pre: false })
  } else {
    out.push({ text: BLOCK_PREFIX[tag] ?? '', pre: false })
  }
  // 没展开的折叠块：只走标题，内容不进剪贴板
  const skipContent = tag === 'DETAILS' && !node.hasAttribute('open')
  node.childNodes.forEach(child => {
    const isSummary = child instanceof HTMLElement && child.tagName === 'SUMMARY'
    if (skipContent && !isSummary) return
    walk(child, inPre || tag === 'PRE', out)
  })
}

/** 选区落在 root 内时提取其文本；否则返回空串 */
export function selectionTextIn(root: HTMLElement | null): string {
  const sel = window.getSelection()
  if (!root || !sel || sel.rangeCount === 0) return ''
  const range = sel.getRangeAt(0)
  if (!root.contains(range.commonAncestorContainer) || range.collapsed) return ''
  return fragmentText(range.cloneContents())
}

export function fragmentText(fragment: DocumentFragment): string {
  const out: Piece[] = []
  fragment.childNodes.forEach(node => walk(node, false, out))
  // 相邻的普通文本并成一段再整理（行尾空白和它后面的换行可能分属两个节点）：
  // 去行尾空白、收敛连续空行；代码块里的行尾空格和连续空行是内容，原样保留
  const chunks: Piece[] = []
  for (const p of out) {
    const last = chunks[chunks.length - 1]
    if (last && last.pre === p.pre) last.text += p.text
    else chunks.push({ ...p })
  }
  return chunks
    .map(({ text, pre }) => (pre ? text : text.replace(/[ \t]+\n/g, '\n').replace(/\n{3,}/g, '\n\n')))
    .join('')
    .replace(/^[\n\t]+/, '')
    .replace(/\n+$/, '')
}
