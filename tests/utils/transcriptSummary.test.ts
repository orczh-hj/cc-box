import { describe, it, expect } from 'vitest'
import {
  collapseGroupSummary,
  displayPath,
  formatDuration,
  formatNumber,
  plural,
  toolDisplayName,
  toolResultSummary,
  toolUseDetail,
  toolUseSummary,
} from '@/utils/transcriptSummary'
import type { TranscriptTool } from '@/types'

/** 最小的一次调用：只填用例关心的字段 */
const tool = (t: Partial<TranscriptTool> & { name: string }): TranscriptTool => ({
  title: '',
  kind: 'tool',
  text: '',
  lang: null,
  ...t,
})

const CWD = 'C:\\proj'

// 期望值抄自 Claude Code 原版的格式字符串（各工具 UI.tsx 的 userFacingName / renderToolUseMessage）
describe('toolDisplayName', () => {
  it.each([
    ['Read', undefined, 'Read'],
    ['Bash', undefined, 'Bash'],
    ['Edit', { old_string: 'a' }, 'Update'],
    ['Edit', { old_string: '' }, 'Create'],
    ['MultiEdit', {}, 'Update'],
    ['Write', {}, 'Write'],
    ['Grep', {}, 'Search'],
    ['Glob', {}, 'Search'],
    ['WebSearch', {}, 'Web Search'],
    ['WebFetch', {}, 'Fetch'],
    ['Task', {}, 'Agent'],
    ['Task', { subagent_type: 'worker' }, 'Agent'],
    ['Task', { subagent_type: 'Explore' }, 'Explore'],
    ['NotebookEdit', {}, 'Edit Notebook'],
  ])('ToolDisplayName_原版_%s_%#', (name, input, expected) => {
    expect(toolDisplayName(name, input)).toBe(expected)
  })
})

describe('toolUseSummary', () => {
  it('ToolUseSummary_路径与模式_001', () => {
    // 项目目录内写成相对路径；目录外的原样
    expect(toolUseSummary('Read', { file_path: 'C:\\proj\\src\\main.rs' }, CWD)).toBe('src/main.rs')
    expect(toolUseSummary('Read', { file_path: 'D:\\other\\a.rs' }, CWD)).toBe('D:\\other\\a.rs')
    expect(toolUseSummary('Read', { file_path: 'C:\\proj\\a.pdf', pages: 3 }, CWD)).toBe('a.pdf · pages 3')
    expect(toolUseSummary('Edit', { file_path: 'C:\\proj\\a.rs' }, CWD)).toBe('a.rs')
    expect(toolUseSummary('Grep', { pattern: 'foo' })).toBe('pattern: "foo"')
    expect(toolUseSummary('Grep', { pattern: 'foo', path: 'C:\\proj\\src' }, CWD)).toBe('pattern: "foo", path: "src"')
    expect(toolUseSummary('Glob', { pattern: '*.ts' })).toBe('pattern: "*.ts"')
    expect(toolUseSummary('WebSearch', { query: 'tauri 2' })).toBe('"tauri 2"')
    expect(toolUseSummary('WebFetch', { url: 'https://x.dev' })).toBe('https://x.dev')
    expect(toolUseSummary('Task', { description: '找入口' })).toBe('找入口')
  })

  it('ToolUseSummary_Bash截断_002', () => {
    // 不超限：原样（含多行）
    expect(toolUseSummary('Bash', { command: 'a\nb' })).toBe('a\nb')
    // 超过 2 行：只留前 2 行并加省略号
    expect(toolUseSummary('Bash', { command: 'a\nb\nc' })).toBe('a\nb…')
    // 超过 160 字符：截到 160 并加省略号
    const long = 'x'.repeat(200)
    expect(toolUseSummary('Bash', { command: long })).toBe(`${'x'.repeat(160)}…`)
  })

  it('ToolUseSummary_其他工具_003', () => {
    // MCP 等工具：取第一个有值的说明性字段，多行只留首行
    expect(toolUseSummary('mcp__srv__run', { command: 'line1\nline2' })).toBe('line1')
    expect(toolUseSummary('mcp__srv__noop', {})).toBe('')
  })

  it('ToolUseDetail_完整版不截断_004', () => {
    // Bash：全命令，行数与长度都不截（独立真值：6 行命令逐行拼出）
    const command = ['python3 -c "', 'a', 'b', 'c', 'd', '"'].join('\n')
    expect(toolUseDetail('Bash', { command })).toBe(command)
    // MCP 等工具：完整值，不砍首行；没有可格式化的字段时为空（视图退回 JSON）
    expect(toolUseDetail('mcp__srv__run', { command: 'line1\nline2' })).toBe('line1\nline2')
    expect(toolUseDetail('mcp__srv__noop', {})).toBe('')
  })

  it('ToolUseDetail_多字段全带_005', () => {
    // Task 等多字段入参：完整版带全部有值字段（prompt 不只剩在 JSON 里），仍按优先级排序
    expect(toolUseDetail('Task', { prompt: '搜索一下', description: '找入口' })).toBe('找入口\n搜索一下')
    // 单字段与摘要一致（视图据此不重复显示）
    expect(toolUseDetail('Task', { description: '找入口' })).toBe('找入口')
    expect(toolUseDetail('Task', {})).toBe('')
  })
})

// 期望值抄自原版 renderToolResultMessage（非 verbose 分支）
describe('toolResultSummary', () => {
  it('ToolResultSummary_Read_001', () => {
    expect(toolResultSummary(tool({ name: 'Read', toolUseResult: { type: 'text', file: { numLines: 93 } } }))).toBe('Read 93 lines')
    expect(toolResultSummary(tool({ name: 'Read', toolUseResult: { type: 'text', file: { numLines: 1 } } }))).toBe('Read 1 line')
    expect(toolResultSummary(tool({ name: 'Read', toolUseResult: { type: 'file_unchanged' } }))).toBe('Unchanged since last read')
    // 没有可用的行数 → 不给摘要，由视图直接显示输出
    expect(toolResultSummary(tool({ name: 'Read' }))).toBeNull()
  })

  it('ToolResultSummary_Edit_002', () => {
    expect(toolResultSummary(tool({ name: 'Edit', toolUseResult: { additions: 2, removals: 1 } }))).toBe('Added 2 lines, removed 1 line')
    expect(toolResultSummary(tool({ name: 'Edit', toolUseResult: { additions: 1, removals: 0 } }))).toBe('Added 1 line')
    // 只删不增：Removed 首字母大写
    expect(toolResultSummary(tool({ name: 'Edit', toolUseResult: { additions: 0, removals: 3 } }))).toBe('Removed 3 lines')
    expect(toolResultSummary(tool({ name: 'Edit' }))).toBeNull()
  })

  it('ToolResultSummary_Write_003', () => {
    expect(
      toolResultSummary(tool({ name: 'Write', input: { file_path: 'C:\\proj\\n.md' }, toolUseResult: { type: 'create', numLines: 12 } }), CWD),
    ).toBe('Wrote 12 lines to n.md')
    expect(
      toolResultSummary(tool({ name: 'Write', toolUseResult: { type: 'update', additions: 4, removals: 4 } })),
    ).toBe('Added 4 lines, removed 4 lines')
  })

  it('ToolResultSummary_搜索类_004', () => {
    expect(toolResultSummary(tool({ name: 'Grep', toolUseResult: { mode: 'content', numLines: 5 } }))).toBe('Found 5 lines')
    expect(toolResultSummary(tool({ name: 'Grep', toolUseResult: { mode: 'count', numMatches: 1, numFiles: 1 } }))).toBe('Found 1 match across 1 file')
    expect(toolResultSummary(tool({ name: 'Grep', toolUseResult: { mode: 'count', numMatches: 7, numFiles: 3 } }))).toBe('Found 7 matches across 3 files')
    // 0 保持复数（原版：count === 0 || count > 1）
    expect(toolResultSummary(tool({ name: 'Grep', toolUseResult: { mode: 'files_with_matches', numFiles: 0 } }))).toBe('Found 0 files')
    expect(toolResultSummary(tool({ name: 'Glob', toolUseResult: { numFiles: 2 } }))).toBe('Found 2 files')
    // 没有 toolUseResult：按输出的非空行数计
    expect(toolResultSummary(tool({ name: 'Glob', result: 'a.ts\n\nb.ts\n' }))).toBe('Found 2 files')
    // 还没有输出也没有摘要数据 → null
    expect(toolResultSummary(tool({ name: 'Glob' }))).toBeNull()
  })

  it('ToolResultSummary_Bash与Task_005', () => {
    expect(toolResultSummary(tool({ name: 'Bash', result: 'out' }))).toBeNull()
    expect(toolResultSummary(tool({ name: 'Bash', result: '' }))).toBe('(No output)')
    expect(toolResultSummary(tool({ name: 'Bash', result: '', toolUseResult: { noOutputExpected: true } }))).toBe('Done')
    expect(toolResultSummary(tool({ name: 'Bash' }))).toBeNull()
    expect(
      toolResultSummary(
        tool({ name: 'Task', toolUseResult: { status: 'completed', totalToolUseCount: 3, totalTokens: 1321, totalDurationMs: 65000 } }),
      ),
    ).toBe('Done (3 tool uses · 1.3k tokens · 1m 5s)')
    expect(toolResultSummary(tool({ name: 'Task', toolUseResult: { status: 'completed', totalToolUseCount: 1 } }))).toBe('Done (1 tool use)')
  })
})

// 期望值抄自原版 collapseReadSearch 的汇总文案
describe('collapseGroupSummary', () => {
  it('CollapseGroup_汇总行_001', () => {
    const t = (name: string) => tool({ name })
    expect(collapseGroupSummary([t('Read'), t('Read'), t('Grep')])).toBe('Searched for 1 pattern, Read 2 files')
    expect(collapseGroupSummary([t('Read'), t('Read')])).toBe('Read 2 files')
    expect(collapseGroupSummary([t('Glob')])).toBeNull()
    // 夹着别的工具 → 不是折叠组
    expect(collapseGroupSummary([t('Read'), t('Bash'), t('Read')])).toBeNull()
  })
})

// 期望值抄自原版 format.ts / stringUtils.ts
describe('format helpers', () => {
  it('Format_原版_001', () => {
    expect(plural(1, 'file')).toBe('file')
    expect(plural(2, 'file')).toBe('files')
    expect(formatNumber(900)).toBe('900')
    expect(formatNumber(1321)).toBe('1.3k')
    expect(formatNumber(2_500_000)).toBe('2.5m')
    expect(formatDuration(62391)).toBe('1m 2s')
    expect(formatDuration(267721)).toBe('4m 27s')
    expect(formatDuration(40000)).toBe('40s')
    expect(formatDuration(3_725_000)).toBe('1h 2m')
    expect(formatDuration(500)).toBe('0.5s')
    expect(displayPath('C:\\proj\\src\\a.ts', CWD)).toBe('src/a.ts')
    expect(displayPath('C:\\proj', CWD)).toBe('C:\\proj')
  })
})
