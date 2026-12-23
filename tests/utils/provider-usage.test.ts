import { describe, it, expect } from 'vitest'
import { usageRows } from '@/utils/provider-usage'
import type { UsageEntry, UsageItem } from '@/types/provider'

type Translate = (key: string, params?: Record<string, unknown>) => string

// 测试用的文案表：只列行格式化会用到的键，按 i18n 的插值方式渲染
const T: Translate = (key, params) =>
  ({
    providerUsageTier_five_hour: '5 小时',
    providerUsageTier_weekly: '每周',
    providerUsageTier_monthly: '每月',
    providerUsageTier_unknown: '额度',
    providerUsageTier_hours: `${params?.n} 小时`,
    providerUsageTier_days: `${params?.n} 天`,
    providerUsageRemaining: `剩余 ${params?.percent}%`,
    providerUsageResetsAt: `${params?.time} 重置`,
  })[key] ?? key

const rows = (entry: UsageEntry | undefined, locale = 'zh', now?: number) => usageRows(entry, T, locale, now)

const amount = (over: Partial<Extract<UsageItem, { kind: 'amount' }>> = {}): UsageItem => ({
  kind: 'amount',
  label: 'DeepSeek',
  remaining: 12.34,
  total: null,
  used: null,
  unit: 'CNY',
  ...over,
})

const percent = (
  label: string | null,
  utilization: number,
  resetsAt?: string,
  windowSeconds?: number,
): UsageItem => ({ kind: 'percent', label, utilization, resetsAt, windowSeconds })

// 行格式化：金额 → 货币符号 + 两位小数；label 与单位相同则省略（DeepSeek 的 label 是币种）
describe('usageRows 金额行', () => {
  // CNY → ¥，USD → $；其他单位原样跟在数字后
  it('ProviderUsage_RowsCurrency_001', () => {
    expect(rows({ state: 'ok', items: [amount()] })[0].text).toBe('DeepSeek ¥12.34')
    expect(
      rows({ state: 'ok', items: [amount({ label: 'OpenRouter', remaining: 74.5, unit: 'USD' })] })[0].text,
    ).toBe('OpenRouter $74.50')
    expect(
      rows({ state: 'ok', items: [amount({ label: 'Xiaomi MiMo', unit: 'credits' })] })[0].text,
    ).toBe('Xiaomi MiMo 12.34 credits')
  })

  // label 与单位相同（DeepSeek 多币种钱包）→ 不重复显示币种名
  it('ProviderUsage_RowsLabelEqualsUnit_002', () => {
    expect(
      rows({ state: 'ok', items: [amount({ label: 'USD', unit: 'USD', remaining: 12.34 })] })[0].text,
    ).toBe('$12.34')
  })

  // 有总额时显示「剩余 / 总额」；零与负余额标红（余额用尽不是 Key 失效，但要醒目）
  it('ProviderUsage_RowsTotalAndNegative_003', () => {
    const result = rows({
      state: 'ok',
      items: [
        amount({ label: '88API Key', remaining: 5, total: 10, used: 5 }),
        amount({ label: 'DeepSeek', remaining: 0 }),
        amount({ label: 'DeepSeek', remaining: -24.96 }),
      ],
    })
    expect(result[0].text).toBe('88API Key ¥5.00 / ¥10.00')
    expect(result[0].negative).toBe(false)
    expect(result[1].text).toBe('DeepSeek ¥0.00')
    expect(result[1].negative).toBe(true)
    // 欠费：负号在货币符号前面
    expect(result[2].text).toBe('DeepSeek -¥24.96')
    expect(result[2].negative).toBe(true)
  })

  // 大额不堆一长串小数（88API 实测值 784048.235866）
  it('ProviderUsage_RoundsToTwoDecimals_004', () => {
    expect(
      rows({ state: 'ok', items: [amount({ label: '88API', remaining: 784048.235866 })] })[0].text,
    ).toBe('88API ¥784,048.24')
  })

  // 负零归成 0：欠费充值后余额是 -0.00，不能显示「-0.00」（与 cc-switch 同规则）
  it('ProviderUsage_RowsNegativeZero_009', () => {
    expect(
      rows({ state: 'ok', items: [amount({ label: 'DeepSeek', remaining: -0 })] })[0].text,
    ).toBe('DeepSeek ¥0.00')
  })

  // 最多 3 行，其余折叠（防长列表把卡片撑开）
  it('ProviderUsage_RowsMaxThree_005', () => {
    const items = Array.from({ length: 5 }, (_, i) => amount({ label: `W${i}` }))
    expect(rows({ state: 'ok', items })).toHaveLength(3)
  })

  // invalid 行：灰字「查询失败」+ 上游原文；percent 行照常显示
  it('ProviderUsage_RowsInvalid_006', () => {
    const result = rows({
      state: 'ok',
      items: [
        { kind: 'invalid', message: 'Authentication failed (HTTP 401)' },
        percent('five_hour', 23),
      ],
    })
    expect(result).toHaveLength(2)
    expect(result[0].kind).toBe('invalid')
    expect(result[0].message).toBe('Authentication failed (HTTP 401)')
    expect(result[1].kind).toBe('percent')
  })
})

// 套餐档位：后端给「已用百分比」，用户要的是「还剩多少」
describe('usageRows 百分比行', () => {
  // 已用 23% → 「5 小时 剩余 77%」；重置时间（UTC ISO）换成本地时间跟在后面。
  // 「同天不显示月日」看的是查看时刻的真实时钟（resetTime 里 new Date()）：
  // 夹具按真实时钟取「今天 14:05」构造，永远同天——写死日期的用例过一天就红
  it('ProviderUsage_RowsPercent_010', () => {
    const today = new Date()
    const resetsAt = new Date(today.getFullYear(), today.getMonth(), today.getDate(), 14, 5).toISOString()
    const [row] = rows({ state: 'ok', items: [percent('five_hour', 23, resetsAt)] })
    expect(row.kind).toBe('percent')
    expect(row.text).toBe('5 小时 剩余 77% · 14:05 重置')
    expect(row.negative).toBe(false)
  })

  // 标红看的是「用得比时间快」，不是「剩得少」：已用% 比周期已过时间% 高出 2 个点以上才红
  // （规则与 cc-switch 的配速判定一致，容差 2 个点防止窗口边缘来回跳）
  it('ProviderUsage_RowsPercent_011', () => {
    const NOW = new Date(2026, 11, 22, 12, 0).getTime()
    const HOUR = 3600_000
    const inHours = (h: number) => new Date(NOW + h * HOUR).toISOString()
    const red = (item: UsageItem) => rows({ state: 'ok', items: [item] }, 'zh', NOW)[0].negative

    // 5 小时窗口已过 2 小时（40%），只用了 23%：低于进度，不红
    expect(red(percent('five_hour', 23, inHours(3), 18000))).toBe(false)
    // 已过 40%，已用 45%：超出 5 个点，红
    expect(red(percent('five_hour', 45, inHours(3), 18000))).toBe(true)
    // 刚好超出 2 个点算持平，不红；3 个点才红
    expect(red(percent('five_hour', 42, inHours(3), 18000))).toBe(false)
    expect(red(percent('five_hour', 43, inHours(3), 18000))).toBe(true)

    // 每周窗口只剩 8%，但时间也只剩 10 分钟：按进度走到的，不红
    expect(red(percent('weekly', 92, inHours(1 / 6), 604800))).toBe(false)

    // 算不出进度的永远不红：没有重置时间、没有周期时长、已过重置点
    expect(red(percent('five_hour', 90, undefined, 18000))).toBe(false)
    expect(red(percent('five_hour', 90, inHours(3), undefined))).toBe(false)
    expect(red(percent('five_hour', 90, inHours(-1), 18000))).toBe(false)
  })

  // 档位名：固定名走文案表；N 小时 / N 天按模板生成；认不出的档位和没有档位用通用名
  it('ProviderUsage_RowsPercent_012', () => {
    const text = (item: UsageItem) => rows({ state: 'ok', items: [item] })[0].text
    expect(text(percent('monthly', 10))).toBe('每月 剩余 90%')
    expect(text(percent('2_hour', 10))).toBe('2 小时 剩余 90%')
    expect(text(percent('3_day', 10))).toBe('3 天 剩余 90%')
    expect(text(percent('something_new', 10))).toBe('额度 剩余 90%')
    expect(text(percent(null, 10))).toBe('额度 剩余 90%')
  })
})

// 非展示态
describe('usageRows 状态', () => {
  // unsupported / 无缓存 → 没有任何行（卡片不渲染额度区）
  it('ProviderUsage_RowsHidden_007', () => {
    expect(rows({ state: 'unsupported' })).toEqual([])
    expect(rows(undefined)).toEqual([])
  })

  // loading → 一行 querying；failed → 一行 failed 带上游文案
  it('ProviderUsage_RowsLoadingAndFailed_008', () => {
    expect(rows({ state: 'loading' })).toEqual([{ kind: 'querying', text: '', message: '', negative: false }])

    const failed: UsageEntry = { state: 'failed', code: 'provider.usage_http_error', message: 'API error (HTTP 500)' }
    const result = rows(failed)
    expect(result).toHaveLength(1)
    expect(result[0].kind).toBe('failed')
    expect(result[0].message).toBe('API error (HTTP 500)')
  })
})
