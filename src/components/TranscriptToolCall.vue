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

    <!-- 结果行（原版 `⎿ …`，这里用缩进的引用块）：有摘要只给摘要；没有摘要给输出预览。
         展开后完整输出会出现，预览让位（同一份内容不显示两遍）；摘要行不是重复，保留 -->
    <div v-if="summary !== null" class="tc-quote">{{ summary }}</div>
    <pre v-else-if="preview !== null && !open" class="tc-quote tc-out" :class="{ 'is-error': call.isError }" v-html="previewHtml"></pre>

    <!-- 展开 = 原版 ctrl+o 的完整视图：diff / 整文件 / 完整输出 / 入参。
         代码块复制键的点击冒泡到 TranscriptView 根，由它按 data-bi 查已渲染的代码 -->
    <div v-if="open && call.kind === 'diff'" class="tc-diff">
      <!-- 行数过多时中段折叠（收尾各 80 行），点击展开 -->
      <div v-for="(l, li) in diffHead" :key="li" class="tc-diff-line" :class="l.cls">
        <span class="tc-diff-ln" data-nosel>{{ l.ln }}</span><span class="tc-diff-sign" data-nosel>{{ l.sign }}</span><span class="tc-diff-text"><span v-for="(p, pi) in l.parts" :key="pi" :class="{ word: p.hl }">{{ p.text }}</span></span>
      </div>
      <button v-if="diffHidden > 0" class="tc-more" data-nosel @click="unfold = true">··· {{ t('copyReaderExpandMiddle', { n: diffHidden }) }} ···</button>
      <div v-for="(l, li) in diffTail" :key="`t${li}`" class="tc-diff-line" :class="l.cls">
        <span class="tc-diff-ln" data-nosel>{{ l.ln }}</span><span class="tc-diff-sign" data-nosel>{{ l.sign }}</span><span class="tc-diff-text"><span v-for="(p, pi) in l.parts" :key="pi" :class="{ word: p.hl }">{{ p.text }}</span></span>
      </div>
    </div>
    <div v-else-if="open" class="tc-full">
      <!-- 完整命令 / 入参：调用行摘要的完整版（不截断），可选可复制 -->
      <pre v-if="fullUse" class="tc-cmd">{{ fullUse }}</pre>
      <div v-if="html" class="md-body" :data-bi="bi" v-html="html"></div>
      <template v-else-if="call.result !== undefined">
        <pre class="tc-quote tc-out" :class="{ 'is-error': call.isError }" v-html="outHead"></pre>
        <button v-if="outHidden > 0" class="tc-more" data-nosel @click="unfold = true">··· {{ t('copyReaderExpandMiddle', { n: outHidden }) }} ···</button>
        <pre v-if="outHidden > 0" class="tc-quote tc-out" :class="{ 'is-error': call.isError }" v-html="outTail"></pre>
      </template>
      <pre v-else-if="!fullUse && call.kind === 'tool'" class="tc-quote tc-out">{{ call.text }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
/**
 * 一次工具调用：调用行 + 结果行。默认收起（原版普通模式），点击展开成原版
 * ctrl+o 的完整视图；Edit 的 diff 默认展开（带行号、整行红绿底色）。
 * 文案由 transcriptSummary 按原版规则生成。
 */
import { ref, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { isMac } from '@/utils/platform'
import { FOLD_KEEP, FOLD_MIN, splitFold } from '@/utils/fold-lines'
import type { TranscriptTool } from '@/types'
import { CHANGE_THRESHOLD, changeRatio, wordDiff } from '@/utils/diff-words'
import { toolDisplayName, toolResultSummary, toolUseDetail, toolUseSummary } from '@/utils/transcriptSummary'

const props = defineProps<{
  call: TranscriptTool
  /** 已渲染的 diff / 代码 HTML；入参类调用为空（diff 改用组件内的带行号渲染） */
  html?: string
  /** 代码块复制键的定位键（data-bi） */
  bi: string
  /** 项目目录：路径写成相对路径（原版 getDisplayPath） */
  cwd?: string
}>()

const dot = isMac ? '⏺' : '●'
const { t } = useI18n()

/** 结果行没有摘要时，收起状态下输出预览的行数上限 */
const PREVIEW_LINES = 8

/** diff 默认展开 */
const open = ref(props.call.kind === 'diff')

/** 旧版桌面端下发的调用没有 name：按空串处理（显示为空的调用行） */
const name = computed(() => props.call.name ?? '')
const display = computed(() => toolDisplayName(name.value, props.call.input))
const use = computed(() => toolUseSummary(name.value, props.call.input, props.cwd))

/** 展开视图顶部的完整命令 / 入参：调用行摘要会截断（Bash 2 行 160 字符、其他只留首行），
 *  这里给完整版。与摘要相同（本就不截断的工具）时不重复显示；没有可格式化的入参时为空，
 *  退回显示原始 JSON */
const fullUse = computed(() => {
  if (props.call.kind !== 'tool') return ''
  const detail = toolUseDetail(name.value, props.call.input, props.cwd)
  return detail && detail !== use.value ? detail : ''
})

/** 结果摘要（原版 renderToolResultMessage）；出错的输出没有摘要，直接标红显示 */
const summary = computed(() => (props.call.isError ? null : toolResultSummary({ ...props.call, name: name.value }, props.cwd)))

/** diff 的一行：行号（按新文件计，删除行按旧文件计）+ 行首标记 + 内容。
 *  内容切成若干段，`hl` 的段是词级 diff 标出的真正改动处（原版字符底色） */
interface DiffLine {
  cls: 'add' | 'del' | 'ctx'
  sign: string
  text: string
  ln: number
  parts: { text: string; hl: boolean }[]
}

/**
 * 起始行号来自 toolUseResult 的 structuredPatch；合成 diff（没有补丁数据）从 1 起。
 * 词级高亮的规则同原版 processAdjacentLines：连续的删除块与紧随的新增块按行配对，
 * 逐行做词级 diff；改动占比超过阈值（或整行改动太大）就不标
 */
const diffLines = computed<DiffLine[]>(() => {
  const tur = props.call.toolUseResult ?? {}
  let oldNum = typeof tur.oldStart === 'number' ? tur.oldStart : 1
  let newNum = typeof tur.newStart === 'number' ? tur.newStart : 1
  const plain = (cls: DiffLine['cls'], sign: string, text: string): DiffLine =>
    ({ cls, sign, text, ln: 0, parts: [{ text, hl: false }] })
  const lines: DiffLine[] = (props.call.text ?? '').split('\n').map(raw => {
    const sign = raw[0] ?? ' '
    if (sign === '+') return { ...plain('add', '+', raw.slice(1)), ln: newNum++ }
    if (sign === '-') return { ...plain('del', '-', raw.slice(1)), ln: oldNum++ }
    const n = newNum++
    oldNum++
    return { ...plain('ctx', '', raw[0] === ' ' ? raw.slice(1) : raw), ln: n }
  })

  // 删除块 + 新增块 配对做词级 diff
  let i = 0
  while (i < lines.length) {
    if (lines[i].cls !== 'del') {
      i++
      continue
    }
    let j = i
    while (j < lines.length && lines[j].cls === 'del') j++
    const delEnd = j
    while (j < lines.length && lines[j].cls === 'add') j++
    const pairCount = Math.min(delEnd - i, j - delEnd)
    for (let k = 0; k < pairCount; k++) {
      const del = lines[i + k]
      const add = lines[delEnd + k]
      const parts = wordDiff(del.text, add.text)
      if (!parts || changeRatio(del.text, add.text, parts) > CHANGE_THRESHOLD) continue
      del.parts = parts.filter(p => p.type !== 'added').map(p => ({ text: p.value, hl: p.type === 'removed' }))
      add.parts = parts.filter(p => p.type !== 'removed').map(p => ({ text: p.value, hl: p.type === 'added' }))
    }
    i = j
  }
  return lines
})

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

/** 展开后的完整输出 / diff 行数过多：中段折叠，收尾各 80 行；点开后就不再折 */
const unfold = ref(false)

const outFold = computed(() => (unfold.value ? null : splitFold(props.call.result ?? '')))
/** 被折掉的行数（0 = 没有折叠） */
const outHidden = computed(() => outFold.value?.hidden ?? 0)
const outHead = computed(() => numberedHtml(outFold.value?.head ?? props.call.result ?? ''))
const outTail = computed(() => numberedHtml(outFold.value?.tail ?? ''))

const diffHidden = computed(() => (unfold.value || diffLines.value.length <= FOLD_MIN ? 0 : diffLines.value.length - FOLD_KEEP * 2))
const diffHead = computed(() => (diffHidden.value > 0 ? diffLines.value.slice(0, FOLD_KEEP) : diffLines.value))
const diffTail = computed(() => (diffHidden.value > 0 ? diffLines.value.slice(-FOLD_KEEP) : []))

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
  /* 工具调用圆点：终端的 success 色（浅色为终端实测值） */
  --tc-dot: rgb(44, 122, 57);
}

:global([data-theme='dark'] .tc) {
  --tc-dot: rgb(78, 186, 101);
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
  font-size: 1em;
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
  color: var(--tc-dot);
  user-select: none;
  -webkit-user-select: none;
}

/* 调用行整行加粗（原版工具名与括号里的参数同一个字重） */
.tc-call {
  min-width: 0;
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
  font-size: 0.93em;
  line-height: 1.5;
  overflow-wrap: anywhere;
}

/* 出错的工具输出（is_error）标红 */
.tc-quote.is-error {
  color: var(--status-error);
}

.tc-out {
  white-space: pre-wrap;
  font-family: var(--font-mono);
  font-size: 0.86em;
  user-select: text;
  -webkit-user-select: text;
  -webkit-touch-callout: default;
}

/* 行号：只是标记，颜色更淡 */
.tc-out :deep(.tc-ln) {
  color: var(--text-tertiary);
  opacity: 0.6;
}

/* 展开后的完整视图与结果行同列（1.6em）；里面的输出块不再自带一层缩进 */
.tc-full {
  margin: 4px 0 4px 1.6em;
}

.tc-full .tc-quote {
  margin-left: 0;
}

/* 完整命令 / 入参块（展开视图）：摘要被截断时的完整版。可选可复制（同输出的选中规则）；
   字色比输出醒目一档——亮的是输入、暗的是输出 */
.tc-cmd {
  margin: 4px 0;
  padding: 2px 10px;
  border-left: 2px solid var(--border-color);
  font-family: var(--font-mono);
  font-size: 0.86em;
  line-height: 1.5;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--text-primary);
  user-select: text;
  -webkit-user-select: text;
  -webkit-touch-callout: default;
}

/* 中段折叠的展开按钮：一行居中的省略号 */
.tc-more {
  display: block;
  margin: 4px auto;
  padding: 2px 12px;
  border: none;
  background: transparent;
  color: var(--text-tertiary);
  font: inherit;
  font-size: 1em;
  letter-spacing: 0.2em;
  cursor: pointer;
  user-select: none;
  -webkit-user-select: none;
}

/* diff：每行 = 行号 + 行首标记 + 内容；增删行整行浅红 / 浅绿底。
   行号与标记只是标记，不进选区 */
/* diff 配色对齐终端 diff（Claude Code 的 light 主题）：两层——行底色，以及词级
   diff 标出的改动字符的底色；文字与行首标记 `+` `-` 各有自己的颜色。浅色全部取终端
   实测值（源码快照的色值与实际 CLI 版本不一致，以实测为准），深色取源码 dark
   主题的值（标记色未实测，取词级 diff 的两个色） */
.tc-diff {
  --diff-add: #dcffdc;
  --diff-add-word: #acf6ac;
  --diff-del: #ffdddd;
  --diff-del-word: #ffc7c7;
  --diff-text: #333333;
  --diff-sign-add: #248a3d;
  --diff-sign-del: #cf222e;
}

:global([data-theme='dark'] .tc-diff) {
  --diff-add: rgb(34, 92, 43);
  --diff-add-word: rgb(56, 166, 96);
  --diff-del: rgb(122, 41, 54);
  --diff-del-word: rgb(179, 89, 107);
  --diff-text: rgb(255, 255, 255);
  --diff-sign-add: rgb(56, 166, 96);
  --diff-sign-del: rgb(179, 89, 107);
}

.tc-diff {
  margin: 4px 0 4px 1.6em;
  border-radius: 6px;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 0.9em;
  line-height: 1.5;
  user-select: text;
  -webkit-user-select: text;
  -webkit-touch-callout: default;
  color: var(--diff-text);
}

.tc-diff-line {
  display: flex;
  padding: 0 8px 0 0;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.tc-diff-line.add {
  background: var(--diff-add);
}

.tc-diff-line.del {
  background: var(--diff-del);
}

/* 改动的字符：再叠一层底色 */
.tc-diff-text .word {
  background: var(--diff-add-word);
  border-radius: 2px;
}

.tc-diff-line.del .tc-diff-text .word {
  background: var(--diff-del-word);
}

.tc-diff-text {
  min-width: 0;
  flex: 1;
}

.tc-diff-ln {
  flex: none;
  width: 3.2em;
  padding-right: 0.6em;
  text-align: right;
  color: var(--text-tertiary);
  user-select: none;
  -webkit-user-select: none;
}

.tc-diff-sign {
  flex: none;
  width: 1.2em;
  color: var(--text-secondary);
  user-select: none;
  -webkit-user-select: none;
}

/* 行首标记跟着增删变色（原版 + 绿、- 红） */
.tc-diff-line.add .tc-diff-sign {
  color: var(--diff-sign-add);
}

.tc-diff-line.del .tc-diff-sign {
  color: var(--diff-sign-del);
}
</style>
