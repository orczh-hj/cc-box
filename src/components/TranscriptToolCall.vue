<template>
  <div class="tc">
    <!-- 调用行：圆点 + 工具名 + 括号里的参数（原版 `⏺ Read(src/a.ts)`）。可展开时整行可点 -->
    <button
      v-if="call.kind !== 'result'"
      class="tc-head"
      :class="{ 'is-expandable': expandable }"
      data-nosel
      @click="toggle"
    >
      <span class="tc-dot">{{ dot }}</span>
      <span class="tc-call">
        <!-- 工具名与括号之间不留空格（原版 `Read(src/a.ts)`） -->
        <b v-if="display">{{ display }}</b><span v-if="use">{{ display ? `(${use})` : use }}</span>
      </span>
      <svg v-if="expandable" class="tc-chev" :class="{ open }" viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
        <path fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" d="M6 3.5l4.5 4.5L6 12.5" />
      </svg>
    </button>

    <!-- 结果行（原版 `⎿ …`，这里用缩进的引用块）：有摘要只给摘要；没有摘要给输出预览 -->
    <div v-if="summary !== null" class="tc-quote">{{ summary }}</div>
    <pre v-else-if="preview !== null" class="tc-quote tc-out" :class="{ 'is-error': call.isError }" v-html="previewHtml"></pre>

    <!-- 展开 = 原版 ctrl+o 的完整视图：diff / 整文件 / 完整输出 / 入参。
         代码块复制键的点击冒泡到 TranscriptView 根，由它按 data-bi 查已渲染的代码 -->
    <div v-if="open" class="tc-full">
      <div v-if="html" class="md-body" :data-bi="bi" v-html="html"></div>
      <pre v-else-if="call.result !== undefined" class="tc-quote tc-out" :class="{ 'is-error': call.isError }" v-html="fullHtml"></pre>
      <pre v-else-if="call.kind === 'tool'" class="tc-quote tc-out">{{ call.text }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
/**
 * 一次工具调用：调用行 + 结果行。默认收起（原版普通模式），点击展开成原版
 * ctrl+o 的完整视图。文案由 transcriptSummary 按原版规则生成。
 */
import { ref, computed } from 'vue'
import { isMac } from '@/utils/platform'
import type { TranscriptTool } from '@/types'
import { toolDisplayName, toolResultSummary, toolUseSummary } from '@/utils/transcriptSummary'

const props = defineProps<{
  call: TranscriptTool
  /** 已渲染的 diff / 代码 HTML；入参类调用为空 */
  html?: string
  /** 代码块复制键的定位键（data-bi） */
  bi: string
  /** 项目目录：路径写成相对路径（原版 getDisplayPath） */
  cwd?: string
}>()

const dot = isMac ? '⏺' : '●'

/** 结果行没有摘要时，收起状态下输出预览的行数上限 */
const PREVIEW_LINES = 8

const open = ref(false)

const display = computed(() => toolDisplayName(props.call.name, props.call.input))
const use = computed(() => toolUseSummary(props.call.name, props.call.input, props.cwd))

/** 结果摘要（原版 renderToolResultMessage）；出错的输出没有摘要，直接标红显示 */
const summary = computed(() => (props.call.isError ? null : toolResultSummary(props.call, props.cwd)))

/** 没有摘要时显示的输出（原版直接显示输出本身的工具：Bash、MCP 等） */
const preview = computed(() => {
  if (summary.value !== null) return null
  return props.call.result === undefined ? null : limitLines(props.call.result)
})

/** 有可以展开看的内容：diff / 代码、完整输出、入参 */
const expandable = computed(() => !!props.html || props.call.result !== undefined || props.call.kind === 'tool')

function toggle() {
  if (expandable.value) open.value = !open.value
}

function escapeHtml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}

/** Read 工具输出的行号形态：`     1\t内容`。transcript 里是「数字 + 制表符」，
 *  终端上看到的 `→` 是 CLI 现场渲染的，文件里没有 */
const NUMBERED = /^\s*\d+\t/

/** 输出带行号（Read 等）时行号包进 data-nosel：看得见，但不进选区。
 *  要求非空行全是这个形态——普通输出里碰巧有 `1\t` 开头的行不适用 */
function numberedHtml(text: string): string {
  const lines = text.split('\n')
  if (!lines[0] || !NUMBERED.test(lines[0]) || !lines.filter(l => l.trim()).every(l => NUMBERED.test(l))) {
    return escapeHtml(text)
  }
  return lines
    .map(l => {
      const m = l.match(/^\s*\d+\t/)
      return m ? `<span class="tc-ln" data-nosel>${escapeHtml(m[0])}</span>${escapeHtml(l.slice(m[0].length))}` : escapeHtml(l)
    })
    .join('\n')
}

const previewHtml = computed(() => numberedHtml(preview.value ?? ''))
const fullHtml = computed(() => numberedHtml(props.call.result ?? ''))

/** 收起时只留前几行，其余折成一行提示 */
function limitLines(text: string): string {
  const lines = text.split('\n')
  if (lines.length <= PREVIEW_LINES) return text
  return [...lines.slice(0, PREVIEW_LINES), `… +${lines.length - PREVIEW_LINES} lines`].join('\n')
}
</script>

<style scoped>
.tc {
  margin: 4px 0;
}

/* 调用行：整行按钮，外观像一行文字 */
.tc-head {
  display: flex;
  align-items: baseline;
  gap: 0;
  width: 100%;
  padding: 2px 0;
  border: none;
  background: transparent;
  color: var(--text-primary);
  font: inherit;
  font-size: 14px;
  line-height: 1.5;
  text-align: left;
  cursor: default;
  overflow-wrap: anywhere;
}

.tc-head.is-expandable {
  cursor: pointer;
}

.tc-dot {
  flex: none;
  width: 1.6em;
  color: var(--text-primary);
  user-select: none;
  -webkit-user-select: none;
}

.tc-call {
  min-width: 0;
}

.tc-call b {
  font-weight: 600;
}

.tc-chev {
  flex: none;
  align-self: center;
  margin-left: 6px;
  color: var(--text-tertiary);
  transition: transform 0.15s ease;
}

.tc-chev.open {
  transform: rotate(90deg);
}

/* 结果行：缩进的浅色引用块（原版的 `⎿` 行） */
.tc-quote {
  margin: 2px 0 2px 1.6em;
  padding: 2px 10px;
  border-left: 2px solid var(--border-color);
  color: var(--text-secondary);
  font-size: 13px;
  line-height: 1.5;
  overflow-wrap: anywhere;
}

/* 出错的工具输出（is_error）标红 */
.tc-quote.is-error {
  color: var(--status-error);
}

.tc-out {
  white-space: pre-wrap;
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, monospace;
  font-size: 12px;
  user-select: text;
  -webkit-user-select: text;
  -webkit-touch-callout: default;
}

/* 行号：只是标记，颜色更淡 */
.tc-out :deep(.tc-ln) {
  color: var(--text-tertiary);
  opacity: 0.6;
}

.tc-full {
  margin: 4px 0 4px 1.6em;
}
</style>
