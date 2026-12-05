import { describe, it, expect } from 'vitest'
import { CHANGE_THRESHOLD, changeRatio, wordDiff } from '@/utils/diff-words'

// 期望值按记号级 LCS 手算；记法同 Claude Code 原版 color-diff 的 tokenize：
// 词（字母 / 数字 / 下划线）、空白串、单个其他字符
describe('wordDiff', () => {
  it('WordDiff_单处改动_001', () => {
    expect(wordDiff('const a = 1;', 'const a = 2;')).toEqual([
      { type: 'same', value: 'const a = ' },
      { type: 'removed', value: '1' },
      { type: 'added', value: '2' },
      { type: 'same', value: ';' },
    ])
  })

  it('WordDiff_保留空白_002', () => {
    // `>` 和 `{` 之间的空格是记号，不并入别的记号；只多出一个 `=`
    expect(wordDiff('a > {', 'a >= {')).toEqual([
      { type: 'same', value: 'a >' },
      { type: 'added', value: '=' },
      { type: 'same', value: ' {' },
    ])
  })

  it('WordDiff_标点单独成记号_005：没有空格的中文串只标出真正改动的字符', () => {
    // 真值：原版 tokenize 把标点切开，改动只落在数字上；改动占比远低于阈值（整段算一个记号时是 0.7 以上）
    const old = '更新：2026-12-05 04:00。规则见'
    const now = '更新：2026-12-05 18:30。规则见'
    const parts = wordDiff(old, now)!
    expect(parts).toEqual([
      { type: 'same', value: '更新：2026-12-05 ' },
      { type: 'removed', value: '04' },
      { type: 'added', value: '18' },
      { type: 'same', value: ':' },
      { type: 'removed', value: '00' },
      { type: 'added', value: '30' },
      { type: 'same', value: '。规则见' },
    ])
    expect(changeRatio(old, now, parts)).toBeLessThan(CHANGE_THRESHOLD)
  })

  it('WordDiff_相同与空串_003', () => {
    expect(wordDiff('x = 1', 'x = 1')).toEqual([{ type: 'same', value: 'x = 1' }])
    expect(wordDiff('', '')).toEqual([])
    expect(wordDiff('', 'new')).toEqual([{ type: 'added', value: 'new' }])
    expect(wordDiff('old', '')).toEqual([{ type: 'removed', value: 'old' }])
  })

  it('WordDiff_超长行放弃_004', () => {
    const a = 'x '.repeat(1000).trim()
    const b = 'y '.repeat(1000).trim()
    // 1000 × 1000 超过格子数上限 → null
    expect(wordDiff(a, b)).toBeNull()
  })
})

describe('changeRatio', () => {
  it('ChangeRatio_口径同原版_001', () => {
    // 改动字符数 / 新旧两行总长度（这里是 1 → 2，两个字符）
    const parts = wordDiff('const a = 1;', 'const a = 2;')!
    expect(changeRatio('const a = 1;', 'const a = 2;', parts)).toBeCloseTo(2 / 24)
    expect(CHANGE_THRESHOLD).toBe(0.4)
    // 整行都变 → 1
    expect(changeRatio('abc', 'xyz', wordDiff('abc', 'xyz')!)).toBe(1)
  })
})
