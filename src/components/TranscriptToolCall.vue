<template>
  <!-- 多次调用成组时每个子调用各自带标题折叠；单次调用由外层标题承担，这里直接展开 -->
  <details v-if="titled" class="tc">
    <summary data-nosel>{{ call.title || t('copyReaderResult') }}</summary>
    <div class="tc-body">
      <pre v-if="call.kind === 'tool'" class="tc-in">{{ call.text }}</pre>
      <div v-else-if="html" class="md-body" :data-bi="bi" v-html="html"></div>
      <pre v-if="call.result" class="tc-out" :class="{ 'is-error': call.isError }" v-html="outHtml"></pre>
    </div>
  </details>
  <div v-else class="tc tc-single">
    <div class="tc-body">
      <pre v-if="call.kind === 'tool'" class="tc-in">{{ call.text }}</pre>
      <div v-else-if="html" class="md-body" :data-bi="bi" v-html="html"></div>
      <pre v-if="call.result" class="tc-out" :class="{ 'is-error': call.isError }" v-html="outHtml"></pre>
    </div>
  </div>
</template>

<script setup lang="ts">
/** 工具组里的一次调用：入参（或 diff / 整文件代码）+ 它的输出，始终在一起 */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { TranscriptTool } from '@/types'

const props = defineProps<{
  call: TranscriptTool
  /** 已渲染的 diff / 代码 HTML；入参类调用为空 */
  html?: string
  /** 代码块复制键的定位键（data-bi） */
  bi: string
  /** 是否显示本调用的标题（组内多个调用时） */
  titled: boolean
}>()

const { t } = useI18n()

/** Read 工具输出的行号形态：`     1\t内容`。transcript 里是「数字 + 制表符」，
 *  终端上看到的 `→` 是 CLI 现场渲染的，文件里没有 */
const NUMBERED = /^\s*\d+\t/

function escapeHtml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}

/** 输出带行号（Read 等）时行号包进 data-nosel：看得见，但不进选区。
 *  要求非空行全是这个形态——普通输出里碰巧有 `1\t` 开头的行不适用 */
const outHtml = computed(() => {
  const text = props.call.result ?? ''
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
})
</script>

<style scoped>
.tc {
  margin: 0;
  border-bottom: 1px solid var(--border-light);
}

.tc:last-child {
  border-bottom: none;
}

.tc summary {
  padding: 9px 10px;
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, monospace;
  font-size: 12px;
  color: var(--text-secondary);
  overflow-wrap: anywhere;
}

.tc-body {
  padding: 0 10px 8px;
}

.tc-body pre {
  margin: 0;
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, monospace;
  font-size: 12px;
  line-height: 1.45;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--text-secondary);
}

/* 行号：只是标记，颜色更淡 */
.tc-ln {
  color: var(--text-tertiary);
  opacity: 0.6;
}

/* 入参与输出之间留一截间距；输出颜色更淡，一眼区分 */
.tc-body pre + pre {
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px dashed var(--border-light);
  color: var(--text-tertiary);
}

/* 出错的工具输出（is_error）标红 */
.tc-body pre.is-error {
  color: var(--status-error);
}
</style>
