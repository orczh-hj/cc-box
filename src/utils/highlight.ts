/**
 * 按关键词把文本切成 [{ text, hit }] 片段，hit=true 的段是命中部分。
 * 字面量模式（默认）按子串匹配，关键词里的正则特殊字符按字面量处理；
 * 正则模式按 pattern 解释。两种模式都不区分大小写。
 * 关键词为空或正则非法时，整段作为一个未命中片段返回。
 */
export interface HighlightPart {
  text: string
  hit: boolean
}

export function splitHighlight(text: string, query: string, isRegex = false): HighlightPart[] {
  const re = buildSearchRegex(query, isRegex)
  if (!re) return [{ text, hit: false }]
  const parts: HighlightPart[] = []
  let last = 0
  for (const m of text.matchAll(re)) {
    const i = m.index ?? 0
    const len = m[0].length
    // 零宽匹配（如 a*）没有可高亮的文本
    if (len === 0) continue
    if (i > last) parts.push({ text: text.slice(last, i), hit: false })
    parts.push({ text: m[0], hit: true })
    last = i + len
  }
  if (last < text.length) parts.push({ text: text.slice(last), hit: false })
  return parts
}

/**
 * 构造与后端搜索同语义的匹配正则（g + i）。关键词为空或正则非法时返回 null。
 * 不包裹分组：用 matchAll 的 m[0] 取命中文本，避免改变 pattern 的分组编号（\1 反向引用等）
 */
export function buildSearchRegex(query: string, isRegex = false): RegExp | null {
  if (!query) return null
  try {
    return new RegExp(isRegex ? query : query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'gi')
  } catch {
    return null
  }
}

/** 文本是否命中关键词（与后端字面量/正则两种模式同语义） */
export function searchMatches(text: string, query: string, isRegex = false): boolean {
  const re = buildSearchRegex(query, isRegex)
  if (!re) return false
  re.lastIndex = 0
  return re.test(text)
}
