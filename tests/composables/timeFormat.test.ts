import { describe, it, expect, vi, beforeEach } from 'vitest'

// Mock vue-i18n 的 t 函数，直接返回 key+参数 方便断言
const mockT = vi.fn((key: string, params?: Record<string, unknown>) => {
  if (params) return `${key}:${JSON.stringify(params)}`
  return key
})

vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT }),
}))

import { useTimeFormat } from '@/composables/useTimeFormat'

describe('useTimeFormat', () => {
  beforeEach(() => {
    mockT.mockClear()
  })

  // 各时间档位落到对应的 i18n 键与数值参数：< 1 分钟 → timeNow，分钟/小时/天 → 带 n
  it.each([
    ['30 秒前', 30000, 'timeNow', undefined],
    ['5 分钟前', 5 * 60000, 'timeMinutes', { n: 5 }],
    ['2 小时前', 2 * 3600000, 'timeHours', { n: 2 }],
    ['3 天前', 3 * 86400000, 'timeDays', { n: 3 }],
    ['0 毫秒差', 0, 'timeNow', undefined],
  ])('TimeAgo_Levels_001 %s', (_, diff, key, params) => {
    const { formatTimeAgo } = useTimeFormat()
    expect(formatTimeAgo(Date.now() - diff)).toBe(params ? `${key}:${JSON.stringify(params)}` : key)
    expect(mockT).toHaveBeenCalledWith(key, ...(params ? [params] : []))
  })

  // 59 分钟 → timeMinutes（边界：不超过 60 分钟）
  it('TimeAgo_MinutesBoundary_001', () => {
    const { formatTimeAgo } = useTimeFormat()
    formatTimeAgo(Date.now() - 59 * 60000)
    expect(mockT).toHaveBeenCalledWith('timeMinutes', { n: 59 })
  })

  // 23 小时 → timeHours（边界：不超过 24 小时）
  it('TimeAgo_HoursBoundary_001', () => {
    const { formatTimeAgo } = useTimeFormat()
    formatTimeAgo(Date.now() - 23 * 3600000)
    expect(mockT).toHaveBeenCalledWith('timeHours', { n: 23 })
  })
})
