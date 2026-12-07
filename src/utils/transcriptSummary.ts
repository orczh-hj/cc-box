/**
 * 阅读器「原文」模式的工具调用文案：移植 Claude Code 终端的呈现规则
 * （原版各工具的 userFacingName / renderToolUseMessage / renderToolResultMessage，
 * 以及 collapseReadSearch 的汇总行）。阅读器默认态对应原版普通模式（一行摘要），
 * 点击展开对应原版 ctrl+o 的完整视图。
 *
 * 只做文案，不做渲染。数据来自 transcript 的 tool_use 入参与 tool_result 所在行的
 * `toolUseResult`（后端已裁剪，只留短字段）；原版依赖运行时状态的
 * （进行中、排队、等待授权、Bash 进度）这里没有对应物。
 */
import type { TranscriptTool } from '@/types'
import { relativizePath } from '@/utils/path'

/** 原版 BashTool/UI.tsx：命令预览最多 2 行、160 字符 */
const BASH_MAX_LINES = 2
const BASH_MAX_CHARS = 160

/** 原版 plural：`n === 1 ? word : word + 's'` */
export function plural(n: number, word: string): string {
  return n === 1 ? word : `${word}s`
}

/** 原版 formatNumber：紧凑记数（1321 → 1.3k，900 → 900，2_500_000 → 2.5m） */
export function formatNumber(n: number): string {
  if (n >= 1_000_000) return `${trimZero(n / 1_000_000)}m`
  if (n >= 1_000) return `${trimZero(n / 1_000)}k`
  return String(n)
}

function trimZero(x: number): string {
  return x.toFixed(1).replace(/\.0$/, '')
}

/** 原版 formatDuration：`40s` / `1m 2s` / `1h 3m` / `2d 3h`（不足 1 秒保留一位小数） */
export function formatDuration(ms: number): string {
  if (ms > 0 && ms < 1000) return `${(ms / 1000).toFixed(1)}s`
  const s = Math.floor(ms / 1000)
  if (s < 60) return `${s}s`
  const m = Math.floor(s / 60)
  if (m < 60) return `${m}m ${s % 60}s`
  const h = Math.floor(m / 60)
  if (h < 24) return `${h}h ${m % 60}m`
  return `${Math.floor(h / 24)}d ${h % 24}h`
}

/** 原版 getDisplayPath：项目目录内的路径写成相对路径，其余原样 */
export function displayPath(p: string, cwd?: string): string {
  const rel = relativizePath(p, cwd ?? '')
  return rel === '.' ? p : rel
}

type Input = Record<string, unknown>

const str = (input: Input | undefined, k: string): string => {
  const v = input?.[k]
  return typeof v === 'string' ? v : ''
}

/** 工具的显示名（原版 userFacingName）：调用行圆点后加粗的那个词 */
export function toolDisplayName(name: string, input?: Input): string {
  switch (name) {
    case 'Read':
    case 'Write':
    case 'Bash':
      return name
    case 'Edit':
      return str(input, 'old_string') === '' ? 'Create' : 'Update'
    case 'MultiEdit':
      return 'Update'
    case 'Grep':
    case 'Glob':
      return 'Search'
    case 'WebSearch':
      return 'Web Search'
    case 'WebFetch':
      return 'Fetch'
    case 'Task':
    case 'Agent': {
      // 通用 / worker 类型统称 Agent，其余显示类型名
      const type = str(input, 'subagent_type')
      return !type || type === 'worker' || type === 'general-purpose' ? 'Agent' : type
    }
    case 'NotebookEdit':
      return 'Edit Notebook'
    // 原版这几项不显示名字（也没有参数文案），阅读器退回工具名，不至于整行空白
    default:
      return name
  }
}

/** 调用行括号里的参数（原版 renderToolUseMessage 的非 verbose 分支）；空串 = 不带括号。
 *  `full` = 展开视图用的完整版：不截断（Bash 全命令、其他工具不砍首行），格式同一套 */
function toolUse(name: string, input: Input | undefined, cwd: string | undefined, full: boolean): string {
  const path = (k = 'file_path') => displayPath(str(input, k), cwd)
  switch (name) {
    case 'Read': {
      const pages = input?.['pages']
      return typeof pages === 'number' ? `${path()} · pages ${pages}` : path()
    }
    case 'Edit':
    case 'MultiEdit':
    case 'Write':
      return path()
    case 'Bash': {
      const command = str(input, 'command')
      if (full) return command.trim()
      const lines = command.split('\n')
      let out = lines.length > BASH_MAX_LINES ? lines.slice(0, BASH_MAX_LINES).join('\n') : command
      let cut = lines.length > BASH_MAX_LINES
      if (out.length > BASH_MAX_CHARS) {
        out = out.slice(0, BASH_MAX_CHARS)
        cut = true
      }
      return cut ? `${out.trim()}…` : out.trim()
    }
    case 'Grep':
    case 'Glob': {
      const parts = [`pattern: "${str(input, 'pattern')}"`]
      const dir = str(input, 'path')
      if (dir) parts.push(`path: "${displayPath(dir, cwd)}"`)
      return parts.join(', ')
    }
    case 'WebSearch':
      return `"${str(input, 'query')}"`
    case 'WebFetch':
      // WebFetch 的 prompt（改写指令）摘要不显示；完整版带上
      return full ? [str(input, 'url'), str(input, 'prompt')].filter(Boolean).join('\n') : str(input, 'url')
    case 'Task':
    case 'Agent':
      return full
        ? [str(input, 'description'), str(input, 'prompt')].filter(Boolean).join('\n')
        : str(input, 'description')
    default: {
      // 其他工具（MCP 等）：取有值的说明性字段。摘要只取第一个且留首行；
      // 完整版带全部有值字段（Task 的 prompt、WebFetch 的 prompt 等）且不砍首行
      const parts: string[] = []
      for (const k of ['description', 'file_path', 'pattern', 'command', 'query', 'url', 'skill', 'prompt']) {
        const v = str(input, k)
        if (!v) continue
        if (!full) return k === 'file_path' ? displayPath(v, cwd) : (v.split('\n')[0] ?? '')
        parts.push(k === 'file_path' ? displayPath(v, cwd) : v)
      }
      return parts.join('\n')
    }
  }
}

export function toolUseSummary(name: string, input?: Input, cwd?: string): string {
  return toolUse(name, input, cwd, false)
}

/** 展开视图的完整入参文本：与 toolUseSummary 同一套格式，只是不截断 */
export function toolUseDetail(name: string, input?: Input, cwd?: string): string {
  return toolUse(name, input, cwd, true)
}

type Tur = Record<string, unknown>

const num = (v: unknown): number | null => (typeof v === 'number' && Number.isFinite(v) ? v : null)

/** Edit / Write 更新的结果行：`Added N lines, removed M lines`（原版按补丁的行首 +/- 计数） */
function editStats(tur: Tur | undefined): string | null {
  const additions = num(tur?.['additions'])
  const removals = num(tur?.['removals'])
  if (additions === null || removals === null) return null
  const parts: string[] = []
  if (additions > 0) parts.push(`Added ${additions} ${plural(additions, 'line')}`)
  if (removals > 0) parts.push(`${additions === 0 ? 'R' : 'r'}emoved ${removals} ${plural(removals, 'line')}`)
  return parts.join(', ')
}

/** 搜索类工具的结果行：`Found N files` / `Found N lines` / `Found N matches across M files`（单复数按原版） */
function found(count: number, label: string, across?: number | null): string {
  // 单数去掉词尾（matches → match，lines → line）；0 保持复数
  const word = count === 1 ? (label.endsWith('es') ? label.slice(0, -2) : label.slice(0, -1)) : label
  const secondary = across == null ? '' : ` across ${across} ${across === 1 ? 'file' : 'files'}`
  return `Found ${count} ${word}${secondary}`
}

/** 结果行文案（原版 renderToolResultMessage 的非 verbose 分支）。
 *  null = 没有一行摘要可用，直接显示输出 */
export function toolResultSummary(tool: TranscriptTool, cwd?: string): string | null {
  const tur = (tool.toolUseResult ?? {}) as Tur
  const output = tool.result ?? ''
  switch (tool.name) {
    case 'Read': {
      const file = (tur['file'] ?? {}) as Tur
      const type = tur['type']
      if (type === 'image') return 'Read image'
      if (type === 'pdf') return 'Read PDF'
      if (type === 'notebook') return `Read ${(file['cells'] as unknown[] | undefined)?.length ?? 0} cells`
      if (type === 'file_unchanged') return 'Unchanged since last read'
      const lines = num(file['numLines'])
      return lines === null ? null : `Read ${lines} ${plural(lines, 'line')}`
    }
    case 'Edit':
    case 'MultiEdit':
      return editStats(tur)
    case 'Write':
      return tur['type'] === 'create'
        ? `Wrote ${tur['numLines'] ?? ''} lines to ${displayPath(str(tool.input, 'file_path'), cwd)}`
        : editStats(tur)
    case 'Grep':
    case 'Glob': {
      if (tool.name === 'Grep' && tur['mode'] === 'content') {
        const lines = num(tur['numLines'])
        return lines === null ? null : found(lines, 'lines')
      }
      if (tool.name === 'Grep' && tur['mode'] === 'count') {
        const matches = num(tur['numMatches'])
        return matches === null ? null : found(matches, 'matches', num(tur['numFiles']))
      }
      // files_with_matches 与 Glob 同一形态
      const files = num(tur['numFiles']) ?? (tool.result === undefined ? null : countLines(output))
      return files === null ? null : found(files, 'files')
    }
    case 'Bash': {
      // 原版：空输出时显示 Done / (No output)；有输出时直接显示输出本身
      if (output.trim() || tool.result === undefined) return null
      return tur['noOutputExpected'] ? 'Done' : '(No output)'
    }
    case 'Task':
    case 'Agent': {
      if (tur['status'] !== 'completed') return null
      const uses = num(tur['totalToolUseCount'])
      if (uses === null) return null
      const parts = [`${uses} ${plural(uses, 'tool use')}`]
      const tokens = num(tur['totalTokens'])
      if (tokens !== null) parts.push(`${formatNumber(tokens)} tokens`)
      const ms = num(tur['totalDurationMs'])
      if (ms !== null) parts.push(formatDuration(ms))
      return `Done (${parts.join(' · ')})`
    }
    default:
      return null
  }
}

function countLines(s: string): number {
  return s.split('\n').filter(l => l.trim()).length
}

/** 读 / 搜索类调用（Read / Grep / Glob）——原版折叠组的范围 */
export function isSearchRead(name: string): boolean {
  return name === 'Read' || name === 'Grep' || name === 'Glob'
}

/** 折叠组的汇总行（原版 getSearchReadSummaryText）：
 *  `Searched for 3 patterns, Read 2 files`。不是折叠组（不足两个，或夹着别的工具）返回 null */
export function collapseGroupSummary(children: TranscriptTool[]): string | null {
  if (children.length < 2 || !children.every(c => isSearchRead(c.name))) return null
  const searches = children.filter(c => c.name !== 'Read').length
  const reads = children.length - searches
  const parts: string[] = []
  if (searches > 0) parts.push(`Searched for ${searches} ${plural(searches, 'pattern')}`)
  if (reads > 0) parts.push(`Read ${reads} ${plural(reads, 'file')}`)
  return parts.join(', ')
}
