/**
 * 选区 → 文本：按渲染后的 DOM 提取（长按复制拿到的是「看到的文字」）。
 *
 * 不用 selection.toString()：表格在移动端 Safari 上跨单元格选区容易丢内容
 * 或粘成一串。这里按块边界补换行、单元格之间补制表符，粘到表格软件能直接成表；
 * 带 data-nosel 的元素（复制键、代码块标题栏）跳过。
 */

const BLOCK_PREFIX: Record<string, string> = {
  P: '\n\n', H1: '\n\n', H2: '\n\n', H3: '\n\n', H4: '\n\n', H5: '\n\n', H6: '\n\n',
  LI: '\n', UL: '\n', OL: '\n', BLOCKQUOTE: '\n\n', PRE: '\n\n', DIV: '\n',
  TABLE: '\n\n', TR: '\n', DETAILS: '\n', SUMMARY: '\n',
}

function walk(node: Node, out: string[]) {
  if (node.nodeType === Node.TEXT_NODE) {
    out.push(node.nodeValue ?? '')
    return
  }
  if (!(node instanceof HTMLElement)) return
  const tag = node.tagName
  if (tag === 'BR') {
    out.push('\n')
    return
  }
  if (node.hasAttribute('data-nosel')) return
  if (tag === 'TD' || tag === 'TH') {
    if (node.previousElementSibling) out.push('\t')
  } else {
    out.push(BLOCK_PREFIX[tag] ?? '')
  }
  node.childNodes.forEach(child => walk(child, out))
}

/** 选区落在 root 内时提取其文本；否则返回空串 */
export function selectionTextIn(root: HTMLElement | null): string {
  const sel = window.getSelection()
  if (!root || !sel || sel.rangeCount === 0) return ''
  const range = sel.getRangeAt(0)
  if (!root.contains(range.commonAncestorContainer) || range.collapsed) return ''
  return normalize(fragmentText(range.cloneContents()))
}

export function fragmentText(fragment: DocumentFragment): string {
  const out: string[] = []
  fragment.childNodes.forEach(node => walk(node, out))
  return normalize(out.join(''))
}

function normalize(s: string): string {
  // 代码块换行符、行尾空格保留；只收敛空白行与开头换行
  return s
    .replace(/[ \t]+\n/g, '\n')
    .replace(/\n{3,}/g, '\n\n')
    .replace(/^[\n\t]+/, '')
    .replace(/\n+$/, '')
}
