<template>
  <pre class="vv-debug" :class="{ bad: occluded }">{{ text }}</pre>
</template>

<script setup lang="ts">
/**
 * 远程 UI 调试角标（仅 URL 带 vvdebug=1 时由 App.vue 挂载，见 utils/vv-debug.ts）。
 * fixed 左上角、pointer-events:none，不进布局、不挡操作；每 250ms 刷新，
 * 并在 window/visualViewport 的 resize、scroll 时即时刷新——软键盘弹出动画期间也能跟上。
 *
 * 读数分三层，正好对应"终端被遮"的三个可能来源：
 *   win / vv / root   → 布局层：app-root 高度是否等于可视高度（vv.height）、有无偏移
 *   xcont / screen    → fit 层：xterm 画布是否超出容器（会被 overflow:hidden 裁掉）
 *   term / vscroll    → xterm 滚动层：viewport 实际滚动位置是否对齐 buffer 的 ydisp，
 *                       光标行（CLI 输入框）是否落在可视范围
 */
import { ref, onMounted, onUnmounted } from 'vue'
import { getDebugTerm } from '@/utils/vv-debug'

const text = ref('')
const occluded = ref(false)
let timer = 0
/** 最近 1 秒内 rAF 回调次数：浏览器节流（后台/被遮挡/IME 动画）时会掉到个位数 */
let rafCount = 0
let rafPerSec = 0
let rafWindowStart = 0
function rafLoop() {
  const now = performance.now()
  if (now - rafWindowStart >= 1000) {
    rafPerSec = rafCount
    rafCount = 0
    rafWindowStart = now
  }
  rafCount++
  requestAnimationFrame(rafLoop)
}

interface Internal {
  rows: number
  cols: number
  buffer: { active: { baseY: number; viewportY: number; cursorY: number } }
  _core?: {
    _viewport?: { _scrollableElement?: { getScrollPosition(): { scrollTop: number } } }
    _renderService?: { dimensions: { css: { cell: { height: number } } } }
  }
}

const r = (n: number) => Math.round(n * 10) / 10

function render() {
  const vv = window.visualViewport
  const root = document.querySelector('.app-root') as HTMLElement | null
  const rootRect = root?.getBoundingClientRect()
  const wrapper = document.querySelector('.terminal-wrapper.active')
  const xcont = wrapper?.closest('.xterm-container') as HTMLElement | null
  const screen = wrapper?.querySelector('.xterm-screen') as HTMLElement | null
  const term = getDebugTerm<Internal>()

  const lines: string[] = []
  lines.push(`vvdbg ${new Date().toLocaleTimeString()}  raf=${rafPerSec}/s`)
  lines.push(`win  H=${window.innerHeight} scrollY=${r(window.scrollY)} dpr=${window.devicePixelRatio}`)
  lines.push(`vv   H=${r(vv?.height ?? 0)} offTop=${r(vv?.offsetTop ?? 0)} offLeft=${r(vv?.offsetLeft ?? 0)} scale=${vv?.scale ?? 1}`)
  lines.push(`root H=${r(rootRect?.height ?? 0)} top=${r(rootRect?.top ?? 0)} css=${root?.style.height || '(100dvh)'}`)
  lines.push(`xcont H=${xcont?.clientHeight ?? '-'} screen H=${screen?.clientHeight ?? '-'}`)

  let bad = false
  if (term) {
    const b = term.buffer.active
    const cellH = term._core?._renderService?.dimensions.css.cell.height ?? 0
    const st = term._core?._viewport?._scrollableElement?.getScrollPosition().scrollTop
    const firstVis = cellH > 0 && typeof st === 'number' ? st / cellH : NaN
    const cursorAbs = b.baseY + b.cursorY
    const visible = !Number.isNaN(firstVis) && firstVis <= cursorAbs && cursorAbs < firstVis + term.rows
    const mismatch = typeof st === 'number' && cellH > 0 && Math.abs(st - b.viewportY * cellH) > 1
    bad = !visible
    lines.push(`term rows=${term.rows} cols=${term.cols} cellH=${r(cellH)} baseY=${b.baseY} vpY=${b.viewportY} cur=${cursorAbs}`)
    lines.push(`vscroll st=${typeof st === 'number' ? r(st) : '-'} exp=${r(b.viewportY * cellH)}${mismatch ? ' MISMATCH' : ''}`)
    const lo = Number.isNaN(firstVis) ? '-' : Math.round(firstVis)
    lines.push(`cursor row ${cursorAbs} in [${lo}, ${Number.isNaN(firstVis) ? '-' : Math.round(firstVis) + term.rows - 1}] -> ${visible ? 'visible' : 'OCCLUDED'}`)
  } else {
    lines.push('term (no instance)')
  }
  text.value = lines.join('\n')
  occluded.value = bad
}

const events = ['resize', 'scroll'] as const
onMounted(() => {
  render()
  timer = window.setInterval(render, 250)
  rafWindowStart = performance.now()
  requestAnimationFrame(rafLoop)
  for (const e of events) window.addEventListener(e, render, { passive: true })
  window.visualViewport?.addEventListener('resize', render)
  window.visualViewport?.addEventListener('scroll', render)
})
onUnmounted(() => {
  window.clearInterval(timer)
  for (const e of events) window.removeEventListener(e, render)
  window.visualViewport?.removeEventListener('resize', render)
  window.visualViewport?.removeEventListener('scroll', render)
})
</script>

<style scoped>
.vv-debug {
  position: fixed;
  top: 2px;
  left: 2px;
  z-index: 99999;
  margin: 0;
  padding: 6px 8px;
  font: 12px/1.45 ui-monospace, Menlo, Consolas, monospace;
  color: #7cfc00;
  background: rgba(0, 0, 0, 0.78);
  border-radius: 4px;
  white-space: pre;
  pointer-events: none;
  max-width: 96vw;
  overflow: hidden;
}

.vv-debug.bad {
  color: #ff5a5a;
  background: rgba(60, 0, 0, 0.85);
}
</style>
