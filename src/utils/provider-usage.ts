/**
 * Provider 额度缓存 → 卡片上显示的行。纯函数，不做 IO。
 *
 * 展示规则（spec「Provider 余额查询与呈现」）：
 * - 金额行：货币符号 + 两位小数；有总额显示「剩余 / 总额」
 * - label 与单位相同则省略 label（DeepSeek 多币种钱包的 label 就是币种）
 * - 余额 ≤ 0 标红：余额用尽不是 Key 失效，但要醒目
 * - 最多 3 行；`percent` 行由套餐档位（阶段四）产生，本阶段不显示
 * - 不支持的厂商 / 无缓存：不产生任何行，卡片不渲染额度区
 */
import type { UsageEntry, UsageItem } from '@/types/provider'

export interface UsageRow {
  kind: 'amount' | 'invalid' | 'querying' | 'failed'
  /** 金额行的正文（已含 label 与货币符号）；其余行为空，由组件按 kind 取 i18n 文案 */
  text: string
  /** 失败 / 失效行的上游原文 */
  message: string
  /** 余额 ≤ 0，组件据此标红 */
  negative: boolean
}

const CURRENCY_SYMBOLS: Record<string, string> = { CNY: '¥', USD: '$' }

/** 最多显示的行数（防长列表把卡片撑开） */
const MAX_ROWS = 3

function money(value: number, locale: string): string {
  // 负零归成 0：欠费充值后余额是 -0.00，不能显示「-0.00」（与 cc-switch 同规则）
  const safe = value === 0 ? 0 : value
  return new Intl.NumberFormat(locale, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(safe)
}

function amountRow(item: Extract<UsageItem, { kind: 'amount' }>, locale: string): UsageRow {
  const unit = item.unit ?? ''
  const symbol = CURRENCY_SYMBOLS[unit]
  // 认识的币种：符号在前（¥12.34，欠费 -¥24.96）；其他单位原样跟在后面（12.34 credits）
  const show = (value: number) => {
    const formatted = money(value, locale)
    if (!symbol) return unit === '' ? formatted : `${formatted} ${unit}`
    return value < 0 ? `-${symbol}${money(-value, locale)}` : `${symbol}${formatted}`
  }
  const label = item.label && item.label !== unit ? `${item.label} ` : ''
  let text: string
  if (item.remaining === null) {
    text = `${label}--`
  } else if (item.total !== null) {
    text = `${label}${show(item.remaining)} / ${show(item.total)}`
  } else {
    text = `${label}${show(item.remaining)}`
  }
  return {
    kind: 'amount',
    text,
    message: '',
    negative: item.remaining !== null && item.remaining <= 0,
  }
}

/** 把缓存条目变成要显示的行；不该显示的状态返回空数组 */
export function usageRows(entry: UsageEntry | undefined, locale: string): UsageRow[] {
  if (!entry) return []
  switch (entry.state) {
    case 'unsupported':
      return []
    case 'loading':
      return [{ kind: 'querying', text: '', message: '', negative: false }]
    case 'failed':
      return [{ kind: 'failed', text: '', message: entry.message ?? '', negative: false }]
    case 'ok': {
      const rows: UsageRow[] = []
      for (const item of entry.items ?? []) {
        if (rows.length >= MAX_ROWS) break
        if (item.kind === 'amount') rows.push(amountRow(item, locale))
        else if (item.kind === 'invalid')
          rows.push({ kind: 'invalid', text: '', message: item.message, negative: false })
      }
      return rows
    }
  }
}
