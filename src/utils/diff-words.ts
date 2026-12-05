/**
 * 词级 diff：两行文本切成记号做最长公共子序列，返回逐段结果。
 * 对应 Claude Code 原版 color-diff 的 `tokenize` + `wordDiffStrings`（native-ts/color-diff）：
 * 字母 / 数字 / 下划线连成词，空白连成空白串，其余字符每个单独一个记号。标点必须单独成
 * 记号——否则「04:00。规则见」这种没有空格的中文串会整段算一个记号，改动占比被放大，
 * 超过阈值后整行都不标（历史 bug：阅读器的 diff 没有字符级底色）。
 * 阅读器的 Edit diff 用它标出一行里真正改动的字符。
 */

export interface WordPart {
  /** same 两边都有 | removed 只在旧文本 | added 只在新文本 */
  type: 'same' | 'removed' | 'added'
  value: string
}

/** LCS 格子数上限：超长的行（压缩过的代码等）不做词级 diff */
const CELL_LIMIT = 400_000

/** 切成记号：词（字母 / 数字 / 下划线）、空白串、单个其他字符（按码点，emoji 不被拆开） */
function tokenize(text: string): string[] {
  return text.match(/[\p{L}\p{N}_]+|\s+|[\s\S]/gu) ?? []
}

export function wordDiff(oldText: string, newText: string): WordPart[] | null {
  if (oldText === newText) return oldText ? [{ type: 'same', value: oldText }] : []
  const a = tokenize(oldText)
  const b = tokenize(newText)
  // 行太长：放弃（返回 null，调用方按整行同色处理）
  if (a.length * b.length > CELL_LIMIT) return null

  // same[i][j] = a[i..] 与 b[j..] 的 LCS 长度
  const n = a.length
  const m = b.length
  const same: Uint32Array[] = Array.from({ length: n + 1 }, () => new Uint32Array(m + 1))
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      same[i][j] = a[i] === b[j] ? same[i + 1][j + 1] + 1 : Math.max(same[i + 1][j], same[i][j + 1])
    }
  }

  const parts: WordPart[] = []
  const push = (type: WordPart['type'], value: string) => {
    const last = parts[parts.length - 1]
    // 相邻的同类型段合并
    if (last && last.type === type) last.value += value
    else parts.push({ type, value })
  }
  let i = 0
  let j = 0
  while (i < n && j < m) {
    if (a[i] === b[j]) {
      push('same', a[i])
      i++
      j++
    } else if (same[i + 1][j] >= same[i][j + 1]) {
      push('removed', a[i])
      i++
    } else {
      push('added', b[j])
      j++
    }
  }
  while (i < n) push('removed', a[i++])
  while (j < m) push('added', b[j++])
  return parts
}

/** 改动占比（与原版同一口径：改动字符数 / 新旧两行总长度）。
 *  超过 0.4 就不做词级高亮（整行都变了，标出来只是噪声） */
export const CHANGE_THRESHOLD = 0.4

export function changeRatio(oldText: string, newText: string, parts: WordPart[]): number {
  const total = oldText.length + newText.length
  if (total === 0) return 0
  const changed = parts.filter(p => p.type !== 'same').reduce((sum, p) => sum + p.value.length, 0)
  return changed / total
}
