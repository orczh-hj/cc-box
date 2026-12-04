import { describe, it, expect } from 'vitest'
import { FOLD_KEEP, FOLD_MIN, splitFold } from '@/utils/fold-lines'

const lines = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, i) => `l${from + i}`)

// 期望值手算：收尾各 80 行；不足 FOLD_MIN 行不折叠
describe('splitFold', () => {
  it('SplitFold_不折叠_001', () => {
    expect(splitFold('a\nb\nc')).toBeNull()
    expect(splitFold(lines(1, FOLD_MIN).join('\n'))).toBeNull()
  })

  it('SplitFold_收尾各80行_002', () => {
    const r = splitFold(lines(1, 250).join('\n'))!
    expect(r.hidden).toBe(90)
    expect(r.head).toBe(lines(1, 80).join('\n'))
    expect(r.tail).toBe(lines(171, 250).join('\n'))
  })

  it('SplitFold_切点避开代码围栏_003', () => {
    // 第 70 行开了一个代码块，到第 100 行才闭合：head 提前到第 69 行结束
    const text = [...lines(1, 69), '```ts', ...lines(70, 99), '```', ...lines(100, 250)].join('\n')
    const r = splitFold(text)!
    expect(r.head.endsWith('l69')).toBe(true)
    // tail 的起点在围栏外
    expect(r.tail.startsWith('l171')).toBe(true)
  })
})
