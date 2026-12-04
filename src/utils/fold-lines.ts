/**
 * 长内容的中段折叠：用户发言、Claude 正文、工具输出、diff 行数过多时只留收尾各
 * 80 行，中间折成一行「展开中间 N 行」，点击展开。
 */

/** 收尾各保留的行数 */
export const FOLD_KEEP = 80
/** 超过这个行数才折叠（刚好略多于两段，免得只折掉几行） */
export const FOLD_MIN = FOLD_KEEP * 2 + 20

export interface FoldSplit {
  head: string
  tail: string
  /** 被折掉的行数 */
  hidden: number
}

/** 行首是否是代码围栏（``` 或 ~~~，可带语言名） */
function isFence(line: string): boolean {
  return /^(```|~~~)/.test(line.trimStart())
}

/**
 * 不需要折叠返回 null。切点避开代码围栏：head 结束在围栏外，tail 从围栏外开始，
 * 免得一段未闭合的代码块把后面的内容全染成代码。
 */
export function splitFold(text: string): FoldSplit | null {
  const lines = text.split('\n')
  if (lines.length <= FOLD_MIN) return null
  // depth[i] = 第 i 行之前（不含）未闭合的围栏数
  let depth = 0
  const outside = lines.map(line => {
    const ok = depth === 0
    if (isFence(line)) depth = depth === 0 ? 1 : 0
    return ok
  })
  // head 切在第 cut 行之前（cut ∈ [FOLD_KEEP - 40, FOLD_KEEP]）
  let headCut = FOLD_KEEP
  while (headCut > FOLD_KEEP - 40 && !outside[headCut]) headCut--
  // tail 从 start 行开始（start ∈ [len - FOLD_KEEP, len - FOLD_KEEP + 40]）
  const want = lines.length - FOLD_KEEP
  let tailStart = want
  while (tailStart < want + 40 && tailStart < lines.length && !outside[tailStart]) tailStart++
  if (headCut >= tailStart) return null
  return {
    head: lines.slice(0, headCut).join('\n'),
    tail: lines.slice(tailStart).join('\n'),
    hidden: tailStart - headCut,
  }
}
