import { describe, it, expect } from 'vitest'
import { CHANGE_THRESHOLD, changeRatio, wordDiff } from '@/utils/diff-words'

// 期望值按词级 LCS 手算；口径与 Claude Code 原版 diffWordsWithSpace 一致（空白保留为独立记号）
describe('wordDiff', () => {
  it('WordDiff_单处改动_001', () => {
    expect(wordDiff('const a = 1;', 'const a = 2;')).toEqual([
      { type: 'same', value: 'const a = ' },
      { type: 'removed', value: '1;' },
      { type: 'added', value: '2;' },
    ])
  })

  it('WordDiff_保留空白_002', () => {
    // `> {` 之间的空格是记号：新增内容两侧的空白各归各的
    expect(wordDiff('a > {', 'a >= {')).toEqual([
      { type: 'same', value: 'a ' },
      { type: 'removed', value: '>' },
      { type: 'added', value: '>=' },
      { type: 'same', value: ' {' },
    ])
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
    // 改动字符数 / 新旧两行总长度
    const parts = wordDiff('const a = 1;', 'const a = 2;')!
    expect(changeRatio('const a = 1;', 'const a = 2;', parts)).toBeCloseTo(4 / 24)
    expect(CHANGE_THRESHOLD).toBe(0.4)
    // 整行都变 → 1
    expect(changeRatio('abc', 'xyz', wordDiff('abc', 'xyz')!)).toBe(1)
  })
})
