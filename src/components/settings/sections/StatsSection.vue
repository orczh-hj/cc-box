<template>
  <div class="section-content">
    <h2 class="section-heading">{{ t('stats') }}</h2>

    <!-- 顶部数值：切换展示今日 / 近 7 天 / 近 30 天 / 全部 -->
    <div class="stats-top">
      <div class="segment">
        <button
          v-for="opt in RANGE_OPTIONS"
          :key="opt"
          class="segment-btn"
          :class="{ active: range === opt }"
          @click="range = opt"
        >
          {{ rangeLabel(opt) }}
        </button>
      </div>

      <div class="number-card">
        <div class="number-item">
          <span class="number-label">{{ t('statsTotalTokens') }}</span>
          <span class="number-value">{{ toM(current.total) }}<span class="number-unit">M</span></span>
        </div>
        <!-- 今日只有一天，日均与总量相同，不重复展示 -->
        <div v-if="range !== 'today'" class="number-item">
          <span class="number-label">{{ t('statsDailyAvg') }}</span>
          <span class="number-value">{{ toM(current.dailyAvg) }}<span class="number-unit">M</span></span>
        </div>
      </div>
      <p v-if="stats?.scanning" class="scanning-hint">{{ t('statsScanning') }}</p>
    </div>

    <template v-if="stats">
      <!-- 图 1：项目 Token 用量（随尺度切换） -->
      <div class="chart-card">
        <div class="project-header">
          <div>
            <h3 class="chart-title">{{ t('statsProjectTitle') }}</h3>
            <p class="chart-desc">{{ t('statsProjectDesc') }}</p>
          </div>
          <span class="project-count">{{ t('statsProjectCount', { count: projects.length }) }}</span>
        </div>
        <div v-if="topProjects.length" class="project-list">
          <div v-for="p in topProjects" :key="p.path" class="project-row" :title="p.path">
            <span class="project-name">{{ baseName(p.path) || p.path }}</span>
            <div class="project-track">
              <div class="project-fill" :style="{ width: (p.total / topProjects[0].total * 100) + '%' }"></div>
            </div>
            <span class="project-value">{{ toM(p.total) }} M</span>
          </div>
        </div>
        <p v-else class="empty-hint">--</p>
      </div>

      <!-- 图 2：24 小时强度曲线 -->
      <div class="chart-card">
        <h3 class="chart-title">{{ t('statsHourlyTitle') }}</h3>
        <p class="chart-desc">{{ t('statsHourlyDesc') }}</p>
        <div ref="hourlyEl" class="chart-body">
          <svg :width="chartWidth" :height="CHART_H">
            <g v-for="tick in hourlyTicks" :key="tick">
              <line
                :x1="PAD.left" :x2="chartWidth - PAD.right"
                :y1="yScale(tick, hourlyMax)" :y2="yScale(tick, hourlyMax)"
                class="grid-line"
              />
              <text :x="PAD.left - 6" :y="yScale(tick, hourlyMax)" class="axis-text">{{ axisM(tick) }}</text>
            </g>
            <!-- 悬停列：竖向参考线 + 数据点 -->
            <line
              v-if="hoverHour !== null"
              :x1="xScale(hoverHour)" :x2="xScale(hoverHour)"
              :y1="PAD.top" :y2="yScale(0, hourlyMax)"
              class="hover-line"
            />
            <path :d="areaPath" class="line-area" />
            <polyline :points="linePoints" class="line-stroke" />
            <circle
              v-if="hoverHour !== null"
              :cx="xScale(hoverHour)" :cy="yScale(hourlyData[hoverHour], hourlyMax)"
              r="4" class="line-dot"
            />
            <text
              v-if="hoverHour !== null"
              :x="hoverTextX" :y="PAD.top + 4"
              class="hover-value"
            >{{ axisM(hourlyData[hoverHour]) }} M</text>
            <text
              v-for="h in X_TICKS"
              :key="h"
              :x="xScale(h)" :y="CHART_H - 6"
              class="axis-text x"
              :class="{ lit: hoverHour === h }"
            >{{ h + 1 }}</text>
            <!-- 悬停的小时不在固定刻度上时，补一个刻度标签 -->
            <text
              v-if="hoverHour !== null && !X_TICKS.includes(hoverHour)"
              :x="xScale(hoverHour)" :y="CHART_H - 6"
              class="axis-text x lit"
            >{{ hoverHour + 1 }}</text>
            <!-- 每列一个透明热区，指针进入即响应 -->
            <rect
              v-for="(_, h) in hourlyData" :key="h"
              :x="xScale(h) - colW / 2" :y="0" :width="colW" :height="CHART_H - PAD.bottom"
              class="hit-area"
              @pointerenter="hoverHour = h"
              @pointerleave="hoverHour = null"
            />
          </svg>
        </div>
      </div>

      <!-- 图 3：周一至周日强度（今日只有一天，星期几分布无意义，不展示） -->
      <div v-if="range !== 'today'" class="chart-card">
        <h3 class="chart-title">{{ t('statsWeekdayTitle') }}</h3>
        <p class="chart-desc">{{ t('statsWeekdayDesc') }}</p>
        <div class="chart-body">
          <svg :width="chartWidth" :height="CHART_H">
            <g v-for="tick in weekdayTicks" :key="tick">
              <line
                :x1="PAD.left" :x2="chartWidth - PAD.right"
                :y1="yScale(tick, weekdayMax)" :y2="yScale(tick, weekdayMax)"
                class="grid-line"
              />
              <text :x="PAD.left - 6" :y="yScale(tick, weekdayMax)" class="axis-text">{{ axisM(tick) }}</text>
            </g>
            <rect
              v-for="(v, w) in weekdaysData" :key="w"
              :x="barX(w)" :y="yScale(v, weekdayMax)" :width="barW" :height="barH(v)" rx="3"
              class="bar"
              :class="{ lit: hoverWeekday === w }"
            />
            <text
              v-if="hoverWeekday !== null"
              :x="barX(hoverWeekday) + barW / 2" :y="yScale(weekdaysData[hoverWeekday], weekdayMax) - 6"
              class="hover-value"
            >{{ axisM(weekdaysData[hoverWeekday]) }} M</text>
            <text
              v-for="(label, w) in weekdayLabels" :key="label"
              :x="barX(w) + barW / 2" :y="CHART_H - 6"
              class="axis-text x"
              :class="{ lit: hoverWeekday === w }"
            >{{ label }}</text>
            <!-- 每个星期几一整列热区（柱子只有一半宽，按列响应更好点） -->
            <rect
              v-for="(_, w) in weekdaysData" :key="w"
              :x="slotX(w)" :y="0" :width="slotW" :height="CHART_H - PAD.bottom"
              class="hit-area"
              @pointerenter="hoverWeekday = w"
              @pointerleave="hoverWeekday = null"
            />
          </svg>
        </div>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { getUsageStats } from '@/api/tauri'
import type { UsageStats } from '@/api/tauri'

const { t, locale } = useI18n()

const RANGE_OPTIONS = ['today', 'week', 'month', 'all'] as const
type RangeKey = (typeof RANGE_OPTIONS)[number]

const range = ref<RangeKey>('week')
const stats = ref<UsageStats | null>(null)

const current = computed(() => stats.value?.[range.value] ?? { total: 0, dailyAvg: 0, days: 0 })

const RANGE_LABEL = { today: 'statsToday', week: 'statsLast7', month: 'statsLast30' } as const

/** 「全部」带历史跨度：全部 · 207 天 */
function rangeLabel(key: RangeKey): string {
  if (key === 'all') {
    const days = stats.value?.all.days ?? 0
    return days > 0 ? t('statsAllDays', { days }) : t('statsAll')
  }
  return t(RANGE_LABEL[key])
}

// 尺度 → 对应的项目用量列表
const PROJECTS_KEY = {
  today: 'projectsToday',
  week: 'projectsWeek',
  month: 'projectsMonth',
  all: 'projectsAll',
} as const
const projects = computed(() => stats.value?.[PROJECTS_KEY[range.value]] ?? [])
const topProjects = computed(() => projects.value.slice(0, 10))

function toM(tokens: number): string {
  return (tokens / 1e6).toLocaleString(locale.value, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })
}

function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? ''
}

/** 图上的数值：整数不带小数，小数最多留一位 */
function axisM(tokens: number): string {
  const m = tokens / 1e6
  return Number.isInteger(m) ? String(m) : m.toFixed(1)
}

// ---- 加载：后台扫描期间轮询 ----
let pollTimer: number | null = null

async function load() {
  try {
    stats.value = await getUsageStats()
  } catch {
    return
  }
  // 后台扫描中：每秒轮询，扫描结束后停止
  if (stats.value.scanning) {
    if (pollTimer === null) pollTimer = window.setInterval(() => void load(), 1000)
  } else {
    stopPolling()
  }
}

function stopPolling() {
  if (pollTimer !== null) {
    clearInterval(pollTimer)
    pollTimer = null
  }
}

// ---- 图表尺寸：随容器宽度伸缩 ----
const CHART_H = 170
const PAD = { left: 52, right: 12, top: 20, bottom: 26 }
// 横轴标 1–24（第几小时）：下标 0（0 点起的一小时）显示为 1
const X_TICKS = [0, 6, 12, 18, 23]

const hourlyEl = ref<HTMLElement | null>(null)
const chartWidth = ref(600)
let resizeObserver: ResizeObserver | null = null

// 图表在数据到达后才渲染（v-if），挂载点出现时再接 ResizeObserver
watch(hourlyEl, (el) => {
  resizeObserver?.disconnect()
  resizeObserver = null
  if (!el) return
  chartWidth.value = el.clientWidth || chartWidth.value
  resizeObserver = new ResizeObserver((entries) => {
    const w = entries[0]?.contentRect.width
    if (w) chartWidth.value = w
  })
  resizeObserver.observe(el)
})

// 尺度 → 对应的小时 / 星期几用量列表（hours/weekdays 是「全部」尺度）
const HOURS_KEY = { today: 'hoursToday', week: 'hoursWeek', month: 'hoursMonth', all: 'hours' } as const
const WEEKDAYS_KEY = { today: 'weekdaysToday', week: 'weekdaysWeek', month: 'weekdaysMonth', all: 'weekdays' } as const
const hourlyData = computed<number[]>(() => stats.value?.[HOURS_KEY[range.value]] ?? [])
const weekdaysData = computed<number[]>(() => stats.value?.[WEEKDAYS_KEY[range.value]] ?? [])

/** 纵轴最大值：取「好看的」上界（1 / 2 / 5 × 10^n），全 0 时给 1 避免除零 */
function niceMax(values: number[]): number {
  const max = Math.max(...values, 0)
  if (max <= 0) return 1
  const pow = 10 ** Math.floor(Math.log10(max))
  for (const m of [1, 2, 5, 10]) {
    if (m * pow >= max) return m * pow
  }
  return 10 * pow
}

// 两张图量级差别大（小时均值远小于星期均值），纵轴各自独立
const hourlyMax = computed(() => niceMax(hourlyData.value))
const weekdayMax = computed(() => niceMax(weekdaysData.value))

const ticksOf = (max: number) => [0, 0.25, 0.5, 0.75, 1].map((f) => Math.round(f * max))
const hourlyTicks = computed(() => ticksOf(hourlyMax.value))
const weekdayTicks = computed(() => ticksOf(weekdayMax.value))

function yScale(v: number, max: number): number {
  const inner = CHART_H - PAD.top - PAD.bottom
  return PAD.top + inner * (1 - v / max)
}

function innerW(): number {
  return chartWidth.value - PAD.left - PAD.right
}

function xScale(hour: number): number {
  return PAD.left + (innerW() * hour) / 23
}

const colW = computed(() => innerW() / 23)

const linePoints = computed(() =>
  hourlyData.value.map((v, h) => `${xScale(h)},${yScale(v, hourlyMax.value)}`).join(' ')
)

const areaPath = computed(() => {
  const hours = hourlyData.value
  if (!hours.length) return ''
  const max = hourlyMax.value
  const bottom = yScale(0, max)
  const top = hours.map((v, h) => `${xScale(h)},${yScale(v, max)}`).join(' L')
  return `M${xScale(0)},${bottom} L${top} L${xScale(23)},${bottom} Z`
})

// ---- 悬停反馈 ----
const hoverHour = ref<number | null>(null)
const hoverWeekday = ref<number | null>(null)

/** 悬停数值居中显示在列上方，靠近两端时收进来避免出界 */
const hoverTextX = computed(() => {
  const x = xScale(hoverHour.value ?? 0)
  const half = 26
  return Math.min(Math.max(x, PAD.left + half), chartWidth.value - PAD.right - half)
})

// ---- 图 3：周一至周日 ----
const slotW = computed(() => innerW() / 7)
const barW = computed(() => Math.min(48, slotW.value * 0.55))

function slotX(w: number): number {
  return PAD.left + slotW.value * w
}

function barX(w: number): number {
  return slotX(w) + (slotW.value - barW.value) / 2
}

function barH(v: number): number {
  return yScale(0, weekdayMax.value) - yScale(v, weekdayMax.value)
}

const weekdayLabels = computed(() => {
  const fmt = new Intl.DateTimeFormat(locale.value, { weekday: 'short' })
  // 2026-01-05 是周一
  return Array.from({ length: 7 }, (_, i) => fmt.format(new Date(Date.UTC(2026, 0, 5 + i))))
})

onMounted(() => {
  void load()
})

onBeforeUnmount(() => {
  stopPolling()
  resizeObserver?.disconnect()
  resizeObserver = null
})
</script>

<style scoped>
.section-content {
  padding: 8px 0;
}

.section-heading {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: 12px;
}

.stats-top {
  margin-bottom: 20px;
}

/* 分段切换 */
.segment {
  display: inline-flex;
  padding: 3px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  gap: 2px;
  max-width: 100%;
}

.segment-btn {
  padding: 5px 14px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  border-radius: 6px;
  white-space: nowrap;
  transition: background 0.15s ease, color 0.15s ease;
}

.segment-btn:hover {
  color: var(--text-primary);
}

.segment-btn.active {
  background: var(--accent-color);
  color: #fff;
}

.number-card {
  display: flex;
  align-items: flex-end;
  gap: 36px;
  margin-top: 14px;
}

.number-item {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.number-label {
  font-size: 12px;
  color: var(--text-tertiary);
}

.number-value {
  font-size: 28px;
  font-weight: 600;
  color: var(--text-primary);
  font-variant-numeric: tabular-nums;
  line-height: 1.2;
}

.number-unit {
  margin-left: 4px;
  font-size: 14px;
  font-weight: 400;
  color: var(--text-secondary);
}

.scanning-hint {
  margin-top: 8px;
  font-size: 12px;
  color: var(--text-tertiary);
}

/* 图表卡片 */
.chart-card {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 14px 16px 10px;
  margin-bottom: 16px;
}

.chart-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
}

.chart-desc {
  font-size: 12px;
  color: var(--text-tertiary);
  margin-bottom: 8px;
}

.chart-body {
  width: 100%;
  min-width: 0;
}

.grid-line {
  stroke: var(--border-color);
  stroke-width: 1;
  stroke-dasharray: 3 3;
}

.axis-text {
  fill: var(--text-tertiary);
  font-size: 11px;
  text-anchor: end;
  font-variant-numeric: tabular-nums;
}

.axis-text.x {
  text-anchor: middle;
}

/* 悬停的刻度：加深加粗 */
.axis-text.lit {
  fill: var(--text-primary);
  font-weight: 600;
}

.hover-line {
  stroke: var(--text-tertiary);
  stroke-width: 1;
  stroke-dasharray: 2 3;
}

.hover-value {
  fill: var(--text-primary);
  font-size: 11px;
  font-weight: 600;
  text-anchor: middle;
  font-variant-numeric: tabular-nums;
}

.line-area {
  fill: var(--accent-color);
  opacity: 0.12;
}

.line-stroke {
  fill: none;
  stroke: var(--accent-color);
  stroke-width: 2;
  stroke-linejoin: round;
  stroke-linecap: round;
}

.line-dot {
  fill: var(--accent-color);
  stroke: var(--bg-secondary);
  stroke-width: 2;
}

.hit-area {
  fill: transparent;
}

.bar {
  fill: var(--accent-color);
  opacity: 0.45;
  transition: opacity 0.1s ease;
}

.bar.lit {
  opacity: 1;
}

/* 项目 */
.project-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.project-count {
  font-size: 12px;
  color: var(--text-tertiary);
  white-space: nowrap;
  flex-shrink: 0;
}

.project-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.project-row {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.project-name {
  width: 160px;
  flex-shrink: 0;
  font-size: 12px;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-family: var(--font-mono);
}

.project-track {
  flex: 1;
  min-width: 0;
  height: 10px;
  background: var(--bg-primary);
  border-radius: 5px;
  overflow: hidden;
}

.project-fill {
  height: 100%;
  background: var(--accent-color);
  border-radius: 5px;
}

.project-value {
  width: 88px;
  flex-shrink: 0;
  text-align: right;
  font-size: 12px;
  color: var(--text-secondary);
  font-variant-numeric: tabular-nums;
}

.empty-hint {
  font-size: 12px;
  color: var(--text-tertiary);
}

/* 手机：数值与项目行收窄，避免横向溢出 */
@media (max-width: 768px) {
  .number-card {
    gap: 24px;
  }

  .project-name {
    width: 32%;
  }

  .project-value {
    width: 76px;
  }
}
</style>
