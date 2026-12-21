import { describe, it, expect } from 'vitest'
import { usageRows } from '@/utils/provider-usage'
import type { UsageEntry, UsageItem } from '@/types/provider'

const amount = (over: Partial<Extract<UsageItem, { kind: 'amount' }>> = {}): UsageItem => ({
  kind: 'amount',
  label: 'DeepSeek',
  remaining: 12.34,
  total: null,
  used: null,
  unit: 'CNY',
  ...over,
})

// 行格式化：金额 → 货币符号 + 两位小数；label 与单位相同则省略（DeepSeek 的 label 是币种）
describe('usageRows 金额行', () => {
  // CNY → ¥，USD → $；其他单位原样跟在数字后
  it('ProviderUsage_RowsCurrency_001', () => {
    const cny = usageRows({ state: 'ok', items: [amount()] }, 'zh')
    expect(cny[0].text).toBe('DeepSeek ¥12.34')

    const usd = usageRows(
      { state: 'ok', items: [amount({ label: 'OpenRouter', remaining: 74.5, unit: 'USD' })] },
      'zh',
    )
    expect(usd[0].text).toBe('OpenRouter $74.50')

    const other = usageRows(
      { state: 'ok', items: [amount({ label: 'Xiaomi MiMo', unit: 'credits' })] },
      'zh',
    )
    expect(other[0].text).toBe('Xiaomi MiMo 12.34 credits')
  })

  // label 与单位相同（DeepSeek 多币种钱包）→ 不重复显示币种名
  it('ProviderUsage_RowsLabelEqualsUnit_002', () => {
    const rows = usageRows(
      { state: 'ok', items: [amount({ label: 'USD', unit: 'USD', remaining: 12.34 })] },
      'zh',
    )
    expect(rows[0].text).toBe('$12.34')
  })

  // 有总额时显示「剩余 / 总额」；零与负余额标红（余额用尽不是 Key 失效，但要醒目）
  it('ProviderUsage_RowsTotalAndNegative_003', () => {
    const rows = usageRows(
      {
        state: 'ok',
        items: [
          amount({ label: '88API Key', remaining: 5, total: 10, used: 5 }),
          amount({ label: 'DeepSeek', remaining: 0 }),
          amount({ label: 'DeepSeek', remaining: -24.96 }),
        ],
      },
      'zh',
    )
    expect(rows[0].text).toBe('88API Key ¥5.00 / ¥10.00')
    expect(rows[0].negative).toBe(false)
    expect(rows[1].text).toBe('DeepSeek ¥0.00')
    expect(rows[1].negative).toBe(true)
    // 欠费：负号在货币符号前面
    expect(rows[2].text).toBe('DeepSeek -¥24.96')
    expect(rows[2].negative).toBe(true)
  })

  // 大额不堆一长串小数（88API 实测值 784048.235866）
  it('ProviderUsage_RoundsToTwoDecimals_004', () => {
    const rows = usageRows(
      { state: 'ok', items: [amount({ label: '88API', remaining: 784048.235866 })] },
      'zh',
    )
    expect(rows[0].text).toBe('88API ¥784,048.24')
  })

  // 负零归成 0：欠费充值后余额是 -0.00，不能显示「-0.00」（与 cc-switch 同规则）
  it('ProviderUsage_RowsNegativeZero_009', () => {
    const rows = usageRows(
      { state: 'ok', items: [amount({ label: 'DeepSeek', remaining: -0 })] },
      'zh',
    )
    expect(rows[0].text).toBe('DeepSeek ¥0.00')
  })

  // 最多 3 行，其余折叠（防长列表把卡片撑开）
  it('ProviderUsage_RowsMaxThree_005', () => {
    const items = Array.from({ length: 5 }, (_, i) => amount({ label: `W${i}` }))
    expect(usageRows({ state: 'ok', items }, 'zh')).toHaveLength(3)
  })

  // invalid 行：灰字「查询失败」+ 上游原文；percent 行本阶段不显示
  it('ProviderUsage_RowsInvalid_006', () => {
    const rows = usageRows(
      {
        state: 'ok',
        items: [
          { kind: 'invalid', message: 'Authentication failed (HTTP 401)' },
          { kind: 'percent', label: '5h', utilization: 23 },
        ],
      },
      'zh',
    )
    expect(rows).toHaveLength(1)
    expect(rows[0].kind).toBe('invalid')
    expect(rows[0].message).toBe('Authentication failed (HTTP 401)')
  })
})

// 非展示态
describe('usageRows 状态', () => {
  // unsupported / 无缓存 → 没有任何行（卡片不渲染额度区）
  it('ProviderUsage_RowsHidden_007', () => {
    expect(usageRows({ state: 'unsupported' }, 'zh')).toEqual([])
    expect(usageRows(undefined, 'zh')).toEqual([])
  })

  // loading → 一行 querying；failed → 一行 failed 带上游文案
  it('ProviderUsage_RowsLoadingAndFailed_008', () => {
    const loading = usageRows({ state: 'loading' }, 'zh')
    expect(loading).toEqual([{ kind: 'querying', text: '', message: '', negative: false }])

    const failed: UsageEntry = { state: 'failed', code: 'provider.usage_http_error', message: 'API error (HTTP 500)' }
    const rows = usageRows(failed, 'zh')
    expect(rows).toHaveLength(1)
    expect(rows[0].kind).toBe('failed')
    expect(rows[0].message).toBe('API error (HTTP 500)')
  })
})
