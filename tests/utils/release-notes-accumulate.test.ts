import { describe, it, expect } from 'vitest'
import { pickAccumulatedNotes, compareVersions, listVersionsBetween } from '@/utils/release-notes'

describe('compareVersions（累加 note 的裁剪依据）', () => {
  // 三段数字比较,不是字符串比较:"0.9.0" > "0.10.0" 是字符串比较的坑
  it('ReleaseNotes_CompareVersions_001', () => {
    expect(compareVersions('0.10.0', '0.9.0')).toBeGreaterThan(0)
    expect(compareVersions('0.17.32', '0.17.31')).toBeGreaterThan(0)
    expect(compareVersions('0.17.31', '0.17.31')).toBe(0)
    expect(compareVersions('0.17.31', '0.18.0')).toBeLessThan(0)
    expect(compareVersions('1.0.0', '0.99.99')).toBeGreaterThan(0)
  })

  // 非法输入按「相等」处理,不抛错——裁剪逻辑靠它把脏数据当「不属于本区间」
  it('ReleaseNotes_CompareVersions_002', () => {
    expect(compareVersions('abc', '0.17.31')).toBe(0)
    expect(compareVersions('', '')).toBe(0)
  })
})

describe('listVersionsBetween（客户端要拉哪些 notes/<版本>.json）', () => {
  // 常规:0.17.28 → 0.17.31 拉 3 个;升序给出,调用方并发拉
  it('ReleaseNotes_ListVersions_001', () => {
    expect(listVersionsBetween('0.17.28', '0.17.31')).toEqual(['0.17.29', '0.17.30', '0.17.31'])
  })

  // patch 进位到 minor + 上限 10:枚举 0.17.32..0.17.51(20) + 0.18.0..2(3) = 23 → 截最新 10
  it('ReleaseNotes_ListVersions_002', () => {
    expect(listVersionsBetween('0.17.31', '0.18.2')).toEqual([
      '0.17.45', '0.17.46', '0.17.47', '0.17.48', '0.17.49', '0.17.50', '0.17.51', '0.18.0', '0.18.1', '0.18.2',
    ])
  })

  // 跨 major:只拉最新 major 内的(0.16.5 → 1.0.0 只拉 1.0.0);不回溯 0.x;同样受上限 10
  it('ReleaseNotes_ListVersions_003', () => {
    expect(listVersionsBetween('0.16.5', '1.0.0')).toEqual(['1.0.0'])
    const b = listVersionsBetween('0.16.5', '1.2.3')
    expect(b).toHaveLength(10)
    expect(b.some((v) => v.startsWith('0.'))).toBe(false)
    expect(b.slice(-4)).toEqual(['1.2.0', '1.2.1', '1.2.2', '1.2.3'])
  })

  // 当前 >= 最新 → 空(无更新);非法输入 → 空,不抛
  it('ReleaseNotes_ListVersions_004', () => {
    expect(listVersionsBetween('0.17.31', '0.17.31')).toEqual([])
    expect(listVersionsBetween('0.17.32', '0.17.31')).toEqual([])
    expect(listVersionsBetween('bad', '0.17.31')).toEqual([])
  })

  // 上限保护:区间超过 10 个版本号时只保留**靠近最新**的 10 个(用户只关心最新变化,再多是噪音),
  // 更旧的 0.17.0..0.17.88 被丢弃,首尾都贴近 latest
  it('ReleaseNotes_ListVersions_005', () => {
    const list = listVersionsBetween('0.17.0', '0.17.99')
    expect(list).toHaveLength(10)
    expect(list[0]).toBe('0.17.90')
    expect(list.at(-1)).toBe('0.17.99')
  })

  // 真实场景:用户落后 12 版(0.17.20 → 0.17.32)只回溯最新 10 版:0.17.23..0.17.32,
  // 0.17.21/22 不拉(区间先按 patch 枚举到上限,再截最新 10 个)
  it('ReleaseNotes_ListVersions_006', () => {
    const list = listVersionsBetween('0.17.20', '0.17.32')
    expect(list).toEqual(['0.17.23', '0.17.24', '0.17.25', '0.17.26', '0.17.27', '0.17.28', '0.17.29', '0.17.30', '0.17.31', '0.17.32'])
  })
})

describe('pickAccumulatedNotes（已拉到的各版 notes 拼成一段,最新在前）', () => {
  const fetched = [
    { version: '0.17.30', notes: '- 修好 C' },
    { version: '0.17.32', notes: '- 修好 A' },
    { version: '0.17.31', notes: '- 修好 B' },
  ]

  // 乱序给、降序出:最新 0.17.32 在最前;每段带版本标题
  it('ReleaseNotes_Accumulate_001', () => {
    const out = pickAccumulatedNotes(fetched, 'fallback')
    expect(out).toBe(
      ['### 0.17.32', '', '- 修好 A', '', '### 0.17.31', '', '- 修好 B', '', '### 0.17.30', '', '- 修好 C'].join('\n'),
    )
  })

  // 一段都没有(全 404 / 网络 / 老格式) → 回退 body,绝不显示空白
  it('ReleaseNotes_AccumulateFallback_002', () => {
    expect(pickAccumulatedNotes([], 'fb')).toBe('fb')
    expect(pickAccumulatedNotes(undefined, 'fb')).toBe('fb')
    expect(pickAccumulatedNotes('bad' as unknown, 'fb')).toBe('fb')
  })

  // 只有一段时也带标题(用户知道这是哪个版本);脏条目(缺字段/空 notes/非对象)跳过
  it('ReleaseNotes_AccumulateDirty_003', () => {
    expect(pickAccumulatedNotes([{ version: '0.17.32', notes: '- ok' }], 'fb')).toBe('### 0.17.32\n\n- ok')
    const dirty = [{ version: '0.17.32', notes: '- ok' }, null, { notes: 'no version' }, { version: '0.17.31', notes: '   ' }]
    expect(pickAccumulatedNotes(dirty as unknown, 'fb')).toBe('### 0.17.32\n\n- ok')
  })
})
