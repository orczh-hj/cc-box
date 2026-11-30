import { describe, it, expect } from 'vitest'
import { mapTerminalGlyphs } from '@/utils/terminal-glyphs'

describe('mapTerminalGlyphs 终端符号兜底替换', () => {
  it('TerminalGlyphs_替换ClaudeCLI的⏵⏵提示符为▶▶', () => {
    // 用户报告的具体场景：远程端字体不支持 ⏵⏵（U+23F5）
    expect(mapTerminalGlyphs('⏵⏵ submit')).toBe('▶▶ submit')
  })

  it('TerminalGlyphs_替换暂停符号⏸为‖', () => {
    expect(mapTerminalGlyphs('⏸ pause')).toBe('‖ pause')
  })

  // 其余媒体控制符逐项映射到通用符号
  it.each([
    ['⏯ → ▶', '⏯', '▶'],
    ['⏴ → ◀', '⏴', '◀'],
    ['⏶ → ▲', '⏶', '▲'],
    ['⏷ → ▼', '⏷', '▼'],
    ['⏹ → ■', '⏹', '■'],
    ['⏺ → ●', '⏺', '●'],
  ])('TerminalGlyphs_媒体控制符映射 %s', (_, input, expected) => {
    expect(mapTerminalGlyphs(input)).toBe(expected)
  })

  it('TerminalGlyphs_普通文本与中文原样保留', () => {
    const text = 'hello 世界 → ← ● ✻ ✎ done'
    expect(mapTerminalGlyphs(text)).toBe(text)
  })

  it('TerminalGlyphs_ANSI转义序列与混合内容不受影响', () => {
    // 转义序列中的数字/字母不命中；仅 ⏵ 被替换
    const input = '\x1b[32mok\x1b[0m ⏵⏵ run more'
    expect(mapTerminalGlyphs(input)).toBe('\x1b[32mok\x1b[0m ▶▶ run more')
  })
})
