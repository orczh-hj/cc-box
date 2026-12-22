/**
 * Provider 额度缓存 → 卡片上显示的行。纯函数，不做 IO。
 *
 * 展示规则（spec「Provider 余额查询与呈现」）：
 * - 金额行：货币符号 + 两位小数；有总额显示「剩余 / 总额」
 * - label 与单位相同则省略 label（DeepSeek 多币种钱包的 label 就是币种）
 * - 余额 ≤ 0 标红：余额用尽不是 Key 失效，但要醒目
 * - 百分比行（套餐档位 / 订阅额度）：后端给「已用百分比」，这里换算成「剩余 xx%」，
 *   重置时间换成本地时间跟在后面。标红看的是「用得比时间快」，不是「剩得少」：
 *   已用% 比周期已过时间% 高出 2 个点以上才红（规则与 cc-switch 的配速判定一致）
 * - 最多 3 行；不支持的厂商 / 无缓存：不产生任何行，卡片不渲染额度区
 */
import type { UsageEntry, UsageItem } from '@/types/provider'

type Translate = (key: string, params?: Record<string, unknown>) => string

export interface UsageRow {
  kind: 'amount' | 'percent' | 'invalid' | 'querying' | 'failed'
  /** 金额行 / 百分比行的正文（已含 label）；其余行为空，由组件按 kind 取 i18n 文案 */
  text: string
  /** 失败 / 失效行的上游原文 */
  message: string
  /** 余额用尽 / 档位快用完，组件据此标红 */
  negative: boolean
}

const CURRENCY_SYMBOLS: Record<string, string> = { CNY: '¥', USD: '$' }

/** 最多显示的行数（防长列表把卡片撑开） */
const MAX_ROWS = 3

/** 有固定文案的档位名（其余按 N 小时 / N 天生成） */
const NAMED_TIERS = ['five_hour', 'weekly', 'monthly', 'unknown']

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

/** 档位名：后端的档位代码 → 文案 */
function tierLabel(code: string | null | undefined, t: Translate): string {
  if (!code || NAMED_TIERS.includes(code)) return t(`providerUsageTier_${code ?? 'unknown'}`)
  const hours = /^(\d+)_hour$/.exec(code)
  if (hours) return t('providerUsageTier_hours', { n: hours[1] })
  const days = /^(\d+)_day$/.exec(code)
  if (days) return t('providerUsageTier_days', { n: days[1] })
  return t('providerUsageTier_unknown')
}

/** 重置时间：当地时刻 HH:mm；不是今天就带上月日 */
function resetTime(iso: string, locale: string): string | null {
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return null
  const time = new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit', hour12: false })
  const now = new Date()
  const sameDay =
    date.getFullYear() === now.getFullYear() &&
    date.getMonth() === now.getMonth() &&
    date.getDate() === now.getDate()
  if (sameDay) return time.format(date)
  const day = new Intl.DateTimeFormat(locale, { month: '2-digit', day: '2-digit' })
  return `${day.format(date)} ${time.format(date)}`
}

/** 已用与时间进度相差在这个百分点以内算持平（防止窗口边缘来回跳色） */
const PACE_TOLERANCE_PERCENT = 2

/**
 * 消耗是否比时间快：已用百分比 − 周期已过时间百分比 > 容差。
 * 需要同时有重置时间和周期时长；已过重置点、剩余时间超出周期、算不出进度的一律不算。
 * `asOf` 是判断时刻（用查询时刻，旧快照不随时间漂移把「超出」变成「低于」）
 */
export function isOverPace(
  item: Pick<Extract<UsageItem, { kind: 'percent' }>, 'utilization' | 'resetsAt' | 'windowSeconds'>,
  asOf: number,
): boolean {
  if (!item.resetsAt || !item.windowSeconds || item.windowSeconds <= 0) return false
  const resetMs = Date.parse(item.resetsAt)
  if (!Number.isFinite(resetMs)) return false
  const windowMs = item.windowSeconds * 1000
  const remainingMs = resetMs - asOf
  if (remainingMs <= 0 || remainingMs >= windowMs) return false
  const elapsedPercent = ((windowMs - remainingMs) / windowMs) * 100
  if (elapsedPercent <= 0 || elapsedPercent >= 100) return false
  const used = Math.max(0, Math.min(100, Math.round(item.utilization)))
  return used - Math.round(elapsedPercent) > PACE_TOLERANCE_PERCENT
}

function percentRow(
  item: Extract<UsageItem, { kind: 'percent' }>,
  t: Translate,
  locale: string,
  asOf: number,
): UsageRow {
  // 后端给已用百分比；剩余取整、不低于 0
  const remaining = Math.max(0, Math.round(100 - item.utilization))
  let text = `${tierLabel(item.label, t)} ${t('providerUsageRemaining', { percent: remaining })}`
  const reset = item.resetsAt ? resetTime(item.resetsAt, locale) : null
  if (reset) text += ` · ${t('providerUsageResetsAt', { time: reset })}`
  return { kind: 'percent', text, message: '', negative: isOverPace(item, asOf) }
}

/**
 * 把缓存条目变成要显示的行；不该显示的状态返回空数组。
 * `asOf`：配速判定的基准时刻，传查询时刻（缓存 5 分钟不变色）
 */
export function usageRows(
  entry: UsageEntry | undefined,
  t: Translate,
  locale: string,
  asOf = Date.now(),
): UsageRow[] {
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
        else if (item.kind === 'percent') rows.push(percentRow(item, t, locale, asOf))
        else if (item.kind === 'invalid')
          rows.push({ kind: 'invalid', text: '', message: item.message, negative: false })
      }
      return rows
    }
  }
}
