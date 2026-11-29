import { describe, it, expect } from 'vitest'
import { splitHighlight, searchMatches } from '@/utils/highlight'

describe('splitHighlight', () => {
  // 正则模式：alternation 的两种写法都高亮，不区分大小写
  it('SplitHighlight_RegexMode_001', () => {
    const parts = splitHighlight('ConPTY then winpty', 'conpty|winpty', true)
    expect(parts.filter(p => p.hit).map(p => p.text)).toEqual(['ConPTY', 'winpty'])
    expect(parts.map(p => p.text).join('')).toBe('ConPTY then winpty')
  })

  // 正则非法：不抛错，整段无高亮
  it('SplitHighlight_InvalidRegex_002', () => {
    expect(splitHighlight('abc', '(unclosed', true)).toEqual([{ text: 'abc', hit: false }])
  })

  // 零宽匹配不产生空的命中片段
  it('SplitHighlight_ZeroWidthMatch_003', () => {
    const parts = splitHighlight('abc', 'x*', true)
    expect(parts.every(p => !p.hit)).toBe(true)
    expect(parts.map(p => p.text).join('')).toBe('abc')
  })
  // 大小写不同也算命中，命中段与原文本拼回后逐字一致
  it('SplitHighlight_CaseInsensitive_001', () => {
    const parts = splitHighlight('Fix the PTY pty issue', 'pty')
    expect(parts.filter(p => p.hit).map(p => p.text)).toEqual(['PTY', 'pty'])
    expect(parts.map(p => p.text).join('')).toBe('Fix the PTY pty issue')
  })

  // 关键词含正则特殊字符：按字面量匹配，不抛错、不被当作模式
  it('SplitHighlight_RegexSpecialChars_001', () => {
    const parts = splitHighlight('call a(b) then c', 'a(b)')
    expect(parts.filter(p => p.hit).map(p => p.text)).toEqual(['a(b)'])
  })

  // 空关键词：整段返回、无命中
  it('SplitHighlight_EmptyQuery_001', () => {
    expect(splitHighlight('abc', '')).toEqual([{ text: 'abc', hit: false }])
  })

  // 无命中：整段一个未命中片段
  it('SplitHighlight_NoMatch_001', () => {
    expect(splitHighlight('abc', 'zzz')).toEqual([{ text: 'abc', hit: false }])
  })
})

describe('searchMatches', () => {
  // 正则含反向引用：(a)\1 在不包裹分组时才能正确匹配 "aa"
  it('SearchMatches_Backreference_001', () => {
    expect(searchMatches('xaay', '(a)\\1', true)).toBe(true)
    expect(searchMatches('xabay', '(a)\\1', true)).toBe(false)
  })

  // 非法正则与空关键词都不命中，且不抛错
  it('SearchMatches_InvalidOrEmpty_002', () => {
    expect(searchMatches('abc', '(unclosed', true)).toBe(false)
    expect(searchMatches('abc', '')).toBe(false)
  })

  // 连续调用结果一致（g 标志的 lastIndex 不残留到下一次）
  it('SearchMatches_Reusable_003', () => {
    expect(searchMatches('xxab', 'ab')).toBe(true)
    expect(searchMatches('xxab', 'ab')).toBe(true)
  })
})
