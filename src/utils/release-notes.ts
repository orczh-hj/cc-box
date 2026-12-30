/**
 * 发布说明（Release notes）的极简 Markdown 渲染。
 *
 * 为什么自己写：说明内容是发布者手写的固定子集（标题 / 列表 / 加粗 / 行内代码），
 * 引入完整 Markdown 库对这点内容是浪费；自研还能保证「先转义再解析」——
 * 任何 `<` `>` `&` 都变成文本，`v-html` 不会执行注入标签。
 *
 * 支持：`#`~`######` 标题、`-`/`*` 无序列表、`1.` 有序列表、`**粗体**`、
 * `` `行内代码` ``、`[文字](链接)`（只保留文字，链接不注入，避免 WebView 内导航）。
 * 不支持：代码块、表格、图片——说明里用不到。
 */

const ESCAPES: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
}

function escapeHtml(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ESCAPES[c])
}

/** 行内标记（输入已转义，故只需处理标记本身） */
function inline(escaped: string): string {
  return escaped
    // 链接只保留文字：WebView 内导航会把应用页面替换掉
    .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/`([^`]+)`/g, '<code>$1</code>')
}

/**
 * 把 Markdown 子集渲染成 HTML 字符串（内容已转义，可安全用于 v-html）。
 * 空输入返回空串。
 */
export function renderReleaseNotes(md: string): string {
  const lines = md.replace(/\r\n?/g, '\n').split('\n')
  const out: string[] = []
  let list: 'ul' | 'ol' | null = null
  let paragraph: string[] = []

  const flushParagraph = () => {
    if (paragraph.length) {
      out.push(`<p>${paragraph.join('<br>')}</p>`)
      paragraph = []
    }
  }
  const closeList = () => {
    if (list) {
      out.push(`</${list}>`)
      list = null
    }
  }

  for (const raw of lines) {
    const line = raw.trim()
    if (!line) {
      flushParagraph()
      closeList()
      continue
    }

    const heading = line.match(/^(#{1,6})\s+(.*)$/)
    if (heading) {
      flushParagraph()
      closeList()
      // 整体降一级：说明里常用 `###`，渲染成 h4 才不至于比卡片标题还大
      const level = Math.min(heading[1].length + 1, 6)
      out.push(`<h${level}>${inline(escapeHtml(heading[2]))}</h${level}>`)
      continue
    }

    const bullet = line.match(/^[-*+]\s+(.*)$/)
    const ordered = line.match(/^\d+\.\s+(.*)$/)
    if (bullet || ordered) {
      flushParagraph()
      const want: 'ul' | 'ol' = bullet ? 'ul' : 'ol'
      if (list !== want) {
        closeList()
        out.push(`<${want}>`)
        list = want
      }
      out.push(`<li>${inline(escapeHtml((bullet ?? ordered)![1]))}</li>`)
      continue
    }

    closeList()
    paragraph.push(inline(escapeHtml(line)))
  }

  flushParagraph()
  closeList()
  return out.join('')
}

// --------------------------------------------
// 累加 note：跨多版本更新的用户看到中间每一版的变化
// --------------------------------------------

/**
 * 比较三段版本号（a > b 返回正数，相等 0，a < b 负数）。
 * 按数字逐段比而不是字符串比——"0.9.0" 与 "0.10.0" 字符串序是反的。
 * 任一方不是 `x.y.z` 形态时按相等处理：裁剪逻辑据此把它当作「不属于本区间」，不抛错。
 */
export function compareVersions(a: string, b: string): number {
  const parse = (v: string) => {
    const m = /^(\d+)\.(\d+)\.(\d+)$/.exec(v.trim())
    return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null
  }
  const pa = parse(a)
  const pb = parse(b)
  if (!pa || !pb) return 0
  for (let i = 0; i < 3; i++) {
    if (pa[i] !== pb[i]) return pa[i] - pb[i]
  }
  return 0
}

/** 某个版本的 notes（OSS 上 `cc-box/notes/<版本>.json`，发布脚本从 CHANGELOG 生成） */
export interface ReleaseNoteEntry {
  version: string
  notes: string
}

/** 跨 major 不回溯；最多回溯 10 个版本号（用户只关心最近的变化，再多也是噪音；兼防跳号失控请求） */
const ACCUMULATE_MAX_VERSIONS = 10

/**
 * 列出客户端需要拉取 notes 文件的版本号：(current, latest]，升序。
 *
 * 规则：
 * - 跨 major 时只取 latest 所在 major 内的——0.16.5 → 1.2.3 只拉 1.0.0…1.2.3，不回溯 0.17.x 几十版
 *   （早期 CHANGELOG 中英混杂、格式不一，回溯对用户是噪音）
 * - 版本号逐个递增列出，不假设文件存在——跳号（如 0.17.2 → 0.17.6）由拉取方按 404 跳过
 * - 超过 ACCUMULATE_MAX_VERSIONS(10) 只保留**靠近最新**的那一段，用户最关心最新变化
 * - current >= latest 或任一不是 x.y.z → 空
 */
export function listVersionsBetween(current: string, latest: string): string[] {
  const parse = (v: string) => {
    const m = /^(\d+)\.(\d+)\.(\d+)$/.exec(v.trim())
    return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null
  }
  const c = parse(current)
  const l = parse(latest)
  if (!c || !l) return []
  if (compareVersions(current, latest) >= 0) return []

  // 跨 major:起点改为 latest 的 major 的 .0.0(不回溯旧 major);同 major:从 current 的下一个 patch 起
  const sameMajor = c[0] === l[0]
  const startM = sameMajor ? c[1] : 0
  const startP = sameMajor ? c[2] + 1 : 0
  // 中间各 minor 的 patch 上限:客户端不知道某个 minor 的 patch 到哪结束(下一个 minor 从 .0 起),
  // 所以中间 minor 枚举到 PATCH_SCAN_LIMIT 后视为「该 minor 已结束」。真实跳号远小于此
  // (如 0.17.2 → 0.17.6);起点与终点两个 minor 用真实 patch 边界,不浪费请求
  const PATCH_SCAN_LIMIT = Math.max(c[2], l[2]) + 20
  const out: string[] = []
  for (let mnr = startM; mnr < l[1]; mnr++) {
    const pStart = mnr === startM ? startP : 0
    for (let p = pStart; p <= PATCH_SCAN_LIMIT; p++) out.push(`${l[0]}.${mnr}.${p}`)
  }
  // 终点 minor:到 latest 的 patch 为止
  const lastStart = l[1] === startM ? startP : 0
  for (let p = lastStart; p <= l[2]; p++) out.push(`${l[0]}.${l[1]}.${p}`)
  return out.length > ACCUMULATE_MAX_VERSIONS ? out.slice(-ACCUMULATE_MAX_VERSIONS) : out
}

/**
 * 把已拉到的各版 notes 拼成一段 Markdown：**最新在前**（用户先看最新变化），每段 `### 版本` 标题。
 *
 * 回退：没有任何有效条目（全 404 / 网络失败 / 文件缺失）→ 返回 fallback（即 update.body），
 * 绝不让用户看到空白说明。
 */
export function pickAccumulatedNotes(fetched: unknown, fallback: string): string {
  if (!Array.isArray(fetched)) return fallback
  const entries: ReleaseNoteEntry[] = []
  for (const item of fetched) {
    if (!item || typeof item !== 'object') continue
    const { version, notes } = item as Record<string, unknown>
    if (typeof version !== 'string' || typeof notes !== 'string') continue
    if (!notes.trim()) continue
    entries.push({ version, notes: notes.trim() })
  }
  if (entries.length === 0) return fallback
  entries.sort((x, y) => compareVersions(y.version, x.version))
  return entries.map((e) => `### ${e.version}\n\n${e.notes}`).join('\n\n')
}

/** 各版 notes 文件所在目录（与 latest.json 同一个 OSS bucket，发布脚本每次上传当版的那个文件） */
export const RELEASE_NOTES_BASE_URL = 'https://cc-box.oss-cn-beijing.aliyuncs.com/cc-box/notes'

/**
 * 拉取 (current, latest] 区间内各版本的 notes 文件，拼成累加 note（最新在前）。
 *
 * - 任何失败都不向上抛：单个 404（跳号）跳过该版；fetch 整体不可用 / 全部 404 → 返回 fallback
 *   （即 latest.json 的 notes，只有最新一版），检查更新本身永不因此失败
 * - 并发拉取，每个请求独立超时
 */
export async function fetchAccumulatedNotes(
  current: string,
  latest: string,
  fallback: string,
  fetchImpl: typeof fetch = fetch,
): Promise<string> {
  const versions = listVersionsBetween(current, latest)
  if (versions.length === 0) return fallback
  const results = await Promise.all(
    versions.map(async (version) => {
      try {
        const res = await fetchImpl(`${RELEASE_NOTES_BASE_URL}/${version}.json`, { signal: AbortSignal.timeout(8000) })
        if (!res.ok) return null
        const text = (await res.text()).trim()
        return text ? { version, notes: text } : null
      } catch {
        return null
      }
    }),
  )
  return pickAccumulatedNotes(results, fallback)
}
