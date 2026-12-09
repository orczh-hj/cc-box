<template>
  <div class="tv" @click="onClick">
    <!-- 压缩边界：之前的历史默认收起（原版「✻ Conversation compacted (ctrl+o for history)」） -->
    <button v-if="hiddenCount > 0" class="tv-cut" data-nosel @click="showHistory = true">
      <span>✻ Conversation compacted</span>
      <span class="tv-cut-hint">{{ hiddenCount }} earlier {{ hiddenCount === 1 ? 'message' : 'messages' }} · show history</span>
    </button>

    <template v-for="m in shown" :key="m.id">
      <template v-for="(b, i) in m.blocks" :key="i">
        <!-- 用户发言：浅灰底色块 + 行首 ❯，正文纯文本不渲染 markdown（原版 UserPromptMessage）；
             超长时头尾各留一截 -->
        <div
          v-if="b.kind === 'text' && m.role === 'user'"
          :id="userAnchorId(m)"
          class="tv-user"
          :class="{ 'is-flash': flashId === m.id }"
        >
          <span v-if="timeOf(m)" class="tv-time" data-nosel>{{ timeOf(m) }}</span>
          <div class="tv-user-row">
            <span class="tv-user-ptr" data-nosel>❯</span>
            <div class="tv-user-main">
              <div class="tv-user-text">{{ isUnfolded(key(m, i)) ? b.text : (fold(b.text)?.head ?? b.text) }}</div>
              <!-- 过长：中段折叠，只留收尾 80 行 -->
              <template v-if="fold(b.text) && !isUnfolded(key(m, i))">
                <button class="tv-more" data-nosel @click.stop="toggleUnfold(key(m, i))">··· {{ t('copyReaderExpandMiddle', { n: fold(b.text)!.hidden }) }} ···</button>
                <div class="tv-user-text">{{ fold(b.text)!.tail }}</div>
              </template>
            </div>
          </div>
        </div>

        <!-- Claude 正文：圆点 + markdown（表格 / 公式 / 高亮）；右上角复制键复制这一块的 markdown 源码 -->
        <div v-else-if="b.kind === 'text'" class="tv-text">
          <span class="tv-dot" data-nosel>{{ dot }}</span>
          <button
            class="tv-btn"
            data-nosel
            :aria-label="t('copyReaderCopyBlock')"
            @click.stop="flashCopy(b.text, key(m, i))"
          >
            <svg v-if="copiedKey === key(m, i)" viewBox="0 0 16 16" width="15" height="15"><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M3 8.5l3.2 3.2L13 5"/></svg>
            <svg v-else viewBox="0 0 16 16" width="15" height="15"><path fill="none" stroke="currentColor" stroke-width="1.4" d="M5.5 5.5V3.2c0-.7.5-1.2 1.2-1.2h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2h-2.3M3.2 5.5h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2V6.7c0-.7.5-1.2 1.2-1.2z"/></svg>
          </button>
          <!-- 过长：中段折叠，收尾两段各自渲染（切点避开代码围栏） -->
          <template v-if="fold(b.text) && !isUnfolded(key(m, i))">
            <div class="md-body" :data-bi="`${key(m, i)}:head`" v-html="rendered[`${key(m, i)}:head`]?.html"></div>
            <button class="tv-more" data-nosel @click.stop="toggleUnfold(key(m, i))">··· {{ t('copyReaderExpandMiddle', { n: fold(b.text)!.hidden }) }} ···</button>
            <div class="md-body" :data-bi="`${key(m, i)}:tail`" v-html="rendered[`${key(m, i)}:tail`]?.html"></div>
          </template>
          <div v-else class="md-body" :data-bi="key(m, i)" v-html="rendered[key(m, i)]?.html"></div>
        </div>

        <!-- 思考：一行收起（原版「∴ Thinking (ctrl+o to expand)」），展开后灰色斜体渲染全文 -->
        <details v-else-if="b.kind === 'thinking'" class="tv-think">
          <summary data-nosel>∴ Thinking</summary>
          <div class="md-body tv-think-body" v-html="rendered[key(m, i)]?.html"></div>
        </details>

        <!-- 读 / 搜索折叠组：连续的 Read / Grep / Glob 合成一行汇总（原版「Read 2 files, Searched for 3 patterns」） -->
        <details v-else-if="b.kind === 'tools' && groupSummary(b)" class="tv-group">
          <summary data-nosel>
            <span class="tv-group-dot">{{ dot }}</span>
            <span class="tv-group-text">{{ groupSummary(b) }}</span>
            <span v-if="groupHint(b)" class="tv-group-hint">{{ groupHint(b) }}</span>
          </summary>
          <TranscriptToolCall
            v-for="(c, ci) in b.children ?? []"
            :key="ci"
            :call="c"
            :html="rendered[cKey(m, i, ci)]?.html"
            :bi="cKey(m, i, ci)"
            :cwd="cwd"
          />
        </details>
        <!-- 其他工具：逐条显示，调用行 + 结果行 -->
        <TranscriptToolCall
          v-else-if="b.kind === 'tools' && b.children?.length"
          :call="b.children[0]"
          :html="rendered[cKey(m, i, 0)]?.html"
          :bi="cKey(m, i, 0)"
          :cwd="cwd"
        />

        <!-- CLI 系统内容（通知、压缩摘要、命令回显）与形态不认识的新块：折叠，按需展开 -->
        <details v-else-if="b.kind === 'system' || b.kind === 'other'" class="tv-fold">
          <summary data-nosel>{{ foldTitle(b) }}</summary>
          <pre class="tv-plain">{{ b.text }}</pre>
        </details>

        <!-- API 错误：红色，超长截断（原版 1000 字符），点击展开全文 -->
        <div v-else-if="b.kind === 'error' || b.kind === 'api_error'" class="tv-notice is-error" @click="toggleError(key(m, i))">
          {{ errorText(b.text, key(m, i)) }}
        </div>

        <!-- 用户中断（Esc） -->
        <div v-else-if="b.kind === 'interrupt'" class="tv-notice">Interrupted · What should Claude do instead?</div>

        <!-- 轮次耗时：原版动词随机取自 TURN_COMPLETION_VERBS，这里按消息 id 取定（刷新不变） -->
        <div v-else-if="b.kind === 'duration'" class="tv-notice">
          <span data-nosel>✻ </span>{{ verb(m.id) }} for {{ formatDuration(Number(b.text) || 0) }}
        </div>

        <!-- 压缩边界本身（历史已展开时）：一行分隔 -->
        <div v-else-if="b.kind === 'boundary'" class="tv-notice">
          <span data-nosel>✻ </span>Conversation compacted
        </div>
      </template>
    </template>

    <!-- 进行中（原版 spinner 行的对应物）：状态来自 hook，时长从本回合用户发言的落盘时间算起。
         末尾已经有本轮的耗时 / 中断行时让位 -->
    <div v-if="showWorking" class="tv-notice tv-working" data-nosel><span class="tv-working-star">✻</span> {{ turnVerb }}… {{ workingElapsed }}</div>
  </div>
</template>

<script setup lang="ts">
/**
 * transcript 消息视图（阅读器「原文」模式）。内容组织照搬 Claude Code 终端：
 * - 用户发言用背景块区分（没有角色标签），Claude 正文带圆点 `⏺` / `●`
 * - 思考、工具输出默认收起，点击展开（= 原版 ctrl+o 的完整视图）
 * - 相邻的读 / 搜索类工具调用合成一行汇总；其他工具逐条显示
 * - 压缩（compact）之前的历史默认收起，从边界处展开
 * - 正文按 markdown 渲染（表格 / 公式 / 高亮），长按选择复制的是看到的文字
 * JSONL 里没有的（权限确认、排队）不显示；进行中只显示末尾一行提示（`✻ Brewing… 40s`，
 * 状态来自 hook）。
 */
import { ref, shallowRef, computed, watch, nextTick, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import { copyText as copyToClipboard } from '@/api/platform'
import { isMac } from '@/utils/platform'
import type { TranscriptBlock, TranscriptMessage } from '@/types'
import type { RenderedMarkdown } from '@/utils/markdown-render'
import { collapseGroupSummary, formatDuration, toolUseSummary } from '@/utils/transcriptSummary'
import { splitFold } from '@/utils/fold-lines'
import { isUserSpeech, lastUserSpeech, turnStartMs } from '@/utils/turnProgress'
import TranscriptToolCall from './TranscriptToolCall.vue'

const props = defineProps<{
  messages: TranscriptMessage[]
  /** 项目目录：工具的文件路径写成相对路径 */
  cwd?: string
  /** 刚从左侧灰点跳转过来的用户发言 id：短暂高亮 */
  flashId?: string
  /** 会话正在工作（hook 状态）：消息流末尾显示进行中提示 */
  working?: boolean
}>()
/** 内容渲染完（高度已定）——阅读器据此滚动 */
const emit = defineEmits<{ rendered: []; historyHidden: [hidden: boolean]; anchors: [ids: string[]] }>()
const { t } = useI18n()

/** 用户发言块的锚点 id（左侧灰点跳转用） */
const userAnchorId = (m: TranscriptMessage) => `tv-user-${m.id.replace(/[^\w-]/g, '_')}`

const dot = isMac ? '⏺' : '●'

const rendered = shallowRef<Record<string, RenderedMarkdown>>({})
const copiedKey = ref('')
let copiedTimer: number | null = null

const key = (m: TranscriptMessage, i: number) => `${m.id}:${i}`
const cKey = (m: TranscriptMessage, i: number, ci: number) => `${m.id}:${i}.${ci}`

// ===== 压缩边界 =====

/** 压缩边界：`compact_boundary` 系统行，或带 isCompactSummary 的摘要（旧文件没有边界行） */
const isBoundary = (b: TranscriptBlock) => b.kind === 'boundary' || (b.kind === 'system' && b.title === 'compact')

/** 最近一次压缩所在的消息下标；没有压缩过为 -1 */
const cut = computed(() => props.messages.findLastIndex(m => m.blocks.some(isBoundary)))

/** 压缩之前的历史是否展开（默认收起，与原版一致） */
const showHistory = ref(false)

/** 最近一次压缩换了位置（又压缩了一次）→ 重新收起。向上翻页翻出更早的边界不算 */
watch(
  () => (cut.value >= 0 ? props.messages[cut.value]?.id : ''),
  (id, old) => {
    if (id && id !== old) showHistory.value = false
  },
)

const shown = computed(() =>
  showHistory.value || cut.value < 0 ? props.messages : props.messages.slice(cut.value),
)
/** 被收起的压缩前消息条数 */
const hiddenCount = computed(() => (showHistory.value || cut.value < 0 ? 0 : cut.value))

/** 当前显示着的用户发言（左侧灰点列表的数据）；锚点 id 与消息 id 的对应见 userAnchorId */
watch(
  () => shown.value.filter(isUserSpeech).map(m => m.id),
  ids => emit('anchors', ids),
  { immediate: true },
)

// 历史收起时不向上翻页（翻出来的也看不见）
watch(hiddenCount, n => emit('historyHidden', n > 0), { immediate: true })

// ===== 工具 =====

function groupSummary(b: TranscriptBlock): string | null {
  return collapseGroupSummary(b.children ?? [])
}

/** 汇总行行尾带最近一次读的路径 / 搜索的模式（原版折叠组的提示） */
function groupHint(b: TranscriptBlock): string {
  const last = b.children?.[b.children.length - 1]
  return last ? toolUseSummary(last.name, last.input, props.cwd) : ''
}

// ===== 错误 =====

/** 原版 MAX_API_ERROR_CHARS */
const ERROR_MAX = 1000
const openErrors = ref(new Set<string>())

function errorText(text: string, k: string): string {
  return text.length > ERROR_MAX && !openErrors.value.has(k) ? `${text.slice(0, ERROR_MAX)}…` : text
}

function toggleError(k: string) {
  const next = new Set(openErrors.value)
  if (next.has(k)) next.delete(k)
  else next.add(k)
  openErrors.value = next
}

// ===== 用户发言 =====

/** 过长的发言 / 正文：中段折叠（收尾各 80 行），点击展开；按块记住展开状态 */
const fold = (text: string) => splitFold(text)
const unfolded = ref(new Set<string>())

function isUnfolded(k: string): boolean {
  return unfolded.value.has(k)
}

function toggleUnfold(k: string) {
  const next = new Set(unfolded.value)
  if (next.has(k)) next.delete(k)
  else next.add(k)
  unfolded.value = next
}

/** 用户发言的时间：当天只给时分，更早的带月日 */
function timeOf(m: TranscriptMessage): string {
  if (!m.timestamp) return ''
  const d = new Date(m.timestamp)
  if (Number.isNaN(d.getTime())) return ''
  const pad = (n: number) => String(n).padStart(2, '0')
  const hm = `${pad(d.getHours())}:${pad(d.getMinutes())}`
  return d.toDateString() === new Date().toDateString() ? hm : `${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${hm}`
}

// ===== 轮次耗时 =====

/** 原版 TURN_COMPLETION_VERBS */
const TURN_VERBS = ['Baked', 'Brewed', 'Churned', 'Cogitated', 'Cooked', 'Crunched', 'Sautéed', 'Worked']

/** id → 非负整数：动词按它取定（刷新不变） */
function hashId(id: string): number {
  let h = 0
  for (let k = 0; k < id.length; k++) h = (h * 31 + id.charCodeAt(k)) >>> 0
  return h
}

function verb(id: string): string {
  return TURN_VERBS[hashId(id) % TURN_VERBS.length]
}

// ===== 进行中 =====

/** 原版 spinner 词表很长（近 200 个词），这里只取与完成动词同根的几个；和完成动词
 *  一样按本回合用户发言的 id 取定。两张表相互独立（原版也是） */
const TURN_ING_VERBS = ['Baking', 'Brewing', 'Churning', 'Cogitating', 'Cooking', 'Crunching', 'Sautéing', 'Working']

/** 消息流末尾已经是本轮的收尾行（轮次耗时 / 用户中断落了盘）：进行中提示让位，
    不和 `✻ Brewed for 40s` 叠在一起（hook 事件和文件轮询谁先到不保证） */
const turnClosed = computed(() => {
  const blocks = shown.value[shown.value.length - 1]?.blocks
  const kind = blocks?.[blocks.length - 1]?.kind
  return kind === 'duration' || kind === 'interrupt'
})

const showWorking = computed(() => !!props.working && !turnClosed.value)

/** 回合起点与进行时动词：进行中提示出现时取一次。起点 = 本回合用户发言的落盘时间，
    发言还没落盘（或时钟对不上）时从当前时刻起算；之后不随消息更新——回合中途追加的
    发言不重置计时。动词取不到发言时按当时的时刻选（等于随机） */
const startedAt = ref(0)
const turnVerb = ref('')
const now = ref(0)
let tickTimer: number | null = null

watch(
  showWorking,
  on => {
    if (!on) {
      if (tickTimer !== null) window.clearInterval(tickTimer)
      tickTimer = null
      return
    }
    const t = Date.now()
    now.value = t
    startedAt.value = turnStartMs(props.messages, t) ?? t
    turnVerb.value = TURN_ING_VERBS[hashId(lastUserSpeech(props.messages)?.id ?? String(t)) % TURN_ING_VERBS.length]
    tickTimer = window.setInterval(() => (now.value = Date.now()), 1000)
  },
  { immediate: true }
)

// 进行中提示出现 / 消失：高度变了，通知阅读器（停在底部时贴底）
watch(showWorking, async () => {
  await nextTick()
  emit('rendered')
})

/** 已用时长：整秒（首秒不出现小数） */
const workingElapsed = computed(() =>
  formatDuration(Math.max(0, Math.floor((now.value - startedAt.value) / 1000) * 1000)),
)

onBeforeUnmount(() => {
  if (tickTimer !== null) window.clearInterval(tickTimer)
})

/** 折叠块标题：系统内容 / 压缩摘要 / 其他内容（带原始类型名） */
function foldTitle(b: TranscriptBlock): string {
  if (b.kind === 'system') return b.title === 'compact' ? t('copyReaderCompact') : t('copyReaderSystem')
  return b.title ? `${t('copyReaderOther')} · ${b.title}` : t('copyReaderOther')
}

/** 渲染依赖较重，按需加载后再建 HTML。只渲染新出现的块（向上翻页不断在前面
 *  插消息，已渲染的不重算） */
watch(
  () => props.messages,
  async msgs => {
    const { renderMarkdown, renderCodeBlock, langFromFilename } = await import('@/utils/markdown-render')
    const out: Record<string, RenderedMarkdown> = { ...rendered.value }
    for (const m of msgs) {
      m.blocks.forEach((b: TranscriptBlock, i: number) => {
        if (b.kind === 'text' || b.kind === 'thinking') {
          if (!(key(m, i) in out)) out[key(m, i)] = renderMarkdown(b.text)
          // 长正文的收尾两段
          const f = b.kind === 'text' ? fold(b.text) : null
          if (f) {
            const hk = `${key(m, i)}:head`
            const tk = `${key(m, i)}:tail`
            if (!(hk in out)) out[hk] = renderMarkdown(f.head)
            if (!(tk in out)) out[tk] = renderMarkdown(f.tail)
          }
        } else if (b.kind === 'tools') {
          (b.children ?? []).forEach((c, ci) => {
            if ((c.kind === 'diff' || c.kind === 'code') && !(cKey(m, i, ci) in out)) {
              out[cKey(m, i, ci)] = renderCodeBlock(c.text, c.lang ?? langFromFilename(c.title) ?? '')
            }
          })
        }
      })
    }
    rendered.value = out
    await nextTick()
    emit('rendered')
  },
  { immediate: true }
)

async function flashCopy(text: string, k: string) {
  await copyToClipboard(text)
  copiedKey.value = k
  if (copiedTimer) window.clearTimeout(copiedTimer)
  copiedTimer = window.setTimeout(() => (copiedKey.value = ''), 1500)
}

/** 代码块 / 独行公式的复制键（v-html 内的按钮，事件委托到根）。按钮是 v-html 生成的不受
 *  响应式管辖，复制反馈直接改它的 data-copied 属性（样式换成打勾） */
function onClick(e: MouseEvent) {
  const btn = (e.target as HTMLElement).closest<HTMLElement>('[data-copy], [data-copy-tex]')
  if (!btn) return
  const tex = btn.dataset.copyTex
  const bi = btn.closest<HTMLElement>('[data-bi]')?.dataset.bi
  const code = tex ?? (bi ? rendered.value[bi]?.codes[Number(btn.dataset.copy)] : undefined)
  if (code === undefined) return
  btn.setAttribute('data-copied', '1')
  window.setTimeout(() => btn.removeAttribute('data-copied'), 1500)
  void copyToClipboard(code)
}
</script>

<style scoped>
.tv {
  padding-bottom: 24px;
  /* 字号继承阅读器根（= 终端字号），内部一律用 em */
  line-height: 1.5;
}

/* 块与块之间留白；同一条消息里相邻的正文块（流式拆行后再合并的除外）也一样 */
.tv > * + * {
  margin-top: 10px;
}

.tv .md-body {
  color: var(--text-primary);
}

/* ===== 压缩边界 ===== */

.tv-cut {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 4px 8px;
  width: 100%;
  padding: 8px 10px;
  margin: 0 0 12px;
  border: 1px dashed var(--border-color);
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary);
  font: inherit;
  font-size: 0.93em;
  text-align: left;
  cursor: pointer;
  user-select: none;
  -webkit-user-select: none;
}

.tv-cut-hint {
  color: var(--accent-secondary);
}

/* ===== 用户发言 ===== */

/* 底色和行首箭头的颜色同原版 UserPromptMessage：底色 userMessageBackground，
   箭头（pointer）取 subtle 色 */
.tv {
  --tv-user-bg: rgb(240, 240, 240);
  --tv-user-ptr: rgb(175, 175, 175);
}

:global([data-theme='dark'] .tv) {
  --tv-user-bg: rgb(55, 55, 55);
  --tv-user-ptr: rgb(80, 80, 80);
}

.tv-user {
  padding: 8px 12px 8px 10px;
  border-radius: 6px;
  background: var(--tv-user-bg);
  transition: background-color 0.4s ease;
}

/* 从左侧灰点跳转过来：短暂高亮，边框用主题的琥珀金 */
.tv-user.is-flash {
  box-shadow: 0 0 0 2px var(--accent-gold);
}

/* 时间在正文上方一行，左缘和正文对齐。em 是按元素自身字号算的：时间字号是 0.79em，
   要和正文（1em）里的「箭头列宽 1.1em + 间隙 0.35em」对齐，就得除以 0.79 */
.tv-time {
  display: block;
  margin: 0 0 2px calc(1.45em / 0.79);
  font-size: 0.79em;
  color: var(--text-tertiary);
  user-select: none;
  -webkit-user-select: none;
}

.tv-user-row {
  display: flex;
  align-items: flex-start;
}

/* 箭头和正文同一行；列宽固定，时间靠它对齐 */
.tv-user-ptr {
  flex: none;
  width: 1.1em;
  margin-right: 0.35em;
  color: var(--tv-user-ptr);
}

.tv-user-main {
  flex: 1;
  min-width: 0;
}

.tv-user-text {
  font-size: 1em;
  line-height: 1.6;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--text-primary);
}

.tv-omit {
  padding: 4px 0;
  font-size: 0.86em;
  color: var(--text-tertiary);
}

/* 中段折叠的展开按钮：一行居中的省略号 */
.tv-more {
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

/* ===== Claude 正文 ===== */

/* 圆点占一列，正文从第二列起；复制键浮在右上角，首段右侧留出按钮的位置 */
.tv-text {
  position: relative;
  display: grid;
  grid-template-columns: 1.6em minmax(0, 1fr);
}

.tv-dot {
  color: var(--text-primary);
  user-select: none;
  -webkit-user-select: none;
}

.tv :deep(.tv-text .md-body > :first-child:not(.md-code)) {
  padding-right: 40px;
}

.tv-btn {
  position: absolute;
  top: 0;
  right: 0;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0;
  width: 32px;
  height: 28px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
}

/* 触屏点击区域扩到约 44px（视觉大小不变） */
.tv-btn::after,
.tv :deep(.md-copy)::after {
  content: '';
  position: absolute;
  inset: -8px;
}

.tv-btn:active {
  background: var(--hover-bg);
}

/* ===== 思考 ===== */

.tv-think {
  color: var(--text-secondary);
  font-size: 0.93em;
}

.tv-think summary,
.tv-group summary,
.tv-fold summary {
  list-style: none;
  cursor: pointer;
  user-select: none;
  -webkit-user-select: none;
}

.tv-think summary::-webkit-details-marker,
.tv-group summary::-webkit-details-marker,
.tv-fold summary::-webkit-details-marker {
  display: none;
}

.tv-think summary {
  font-style: italic;
}

.tv-think-body {
  margin: 4px 0 0 1.6em;
  font-style: italic;
  color: var(--text-secondary);
}

/* ===== 读 / 搜索折叠组 ===== */

.tv-group summary {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 2px 8px;
  color: var(--text-secondary);
  overflow-wrap: anywhere;
}

.tv-group-dot {
  width: 1.6em;
  flex: none;
  color: var(--text-secondary);
}

.tv-group-text {
  min-width: 0;
}

/* 行尾的路径 / 搜索模式可能很长：允许收缩，否则会把阅读器撑出横向滚动 */
.tv-group-hint {
  min-width: 0;
  color: var(--text-tertiary);
}

.tv-group[open] > :deep(.tc) {
  margin-left: 1.6em;
}

/* ===== 系统内容 / 其他内容 ===== */

.tv-fold {
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-secondary);
}

.tv-fold summary {
  padding: 9px 10px;
  font-family: var(--font-mono);
  font-size: 0.86em;
  color: var(--text-secondary);
  overflow-wrap: anywhere;
}

.tv-plain {
  margin: 0;
  padding: 4px 10px 10px;
  font-family: var(--font-mono);
  font-size: 1em;
  line-height: 1.45;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--text-secondary);
}

/* ===== 提示行（中断 / 轮次耗时 / 压缩边界）===== */

/* 终端的 inactive 色，字号与正文相同（原版 `✻ Cooked for 29s`；浅色为终端实测值） */
.tv {
  --tv-inactive: rgb(102, 102, 102);
}

:global([data-theme='dark'] .tv) {
  --tv-inactive: rgb(153, 153, 153);
}

.tv-notice {
  color: var(--tv-inactive);
  font-size: 1em;
}

.tv-notice.is-error {
  color: var(--status-error);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  cursor: pointer;
}

/* ===== 进行中提示 ===== */

/* 原版 spinner 行的对应物：文字同提示行的 inactive 色，秒数等宽（每秒更新时不抖） */
.tv {
  --tv-claude: #d97757;
}

.tv-working {
  font-variant-numeric: tabular-nums;
}

/* 符号取 Claude 橙（同 TerminalCopyReader 的 `--cr-claude`），绕自身中心缓慢旋转。
   行高收到 1：盒子的中心才是字形的中心，转起来不画圈。系统开了「减少动画」则静止 */
.tv-working-star {
  display: inline-block;
  line-height: 1;
  color: var(--tv-claude);
  transform-origin: center;
  animation: tv-spin 3s linear infinite;
}

@keyframes tv-spin {
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .tv-working-star {
    animation: none;
  }
}

/* ===== markdown 正文 ===== */
.tv :deep(.md-body) {
  font-size: 1em;
  line-height: 1.65;
  overflow-wrap: anywhere;
}

/* 行内公式文字用蓝色（终端里的做法）；块级公式不变 */
.tv :deep(.md-body .katex) {
  color: var(--accent-secondary);
}

.tv :deep(.md-body .katex-display .katex) {
  color: inherit;
}

.tv :deep(.md-body > :first-child) {
  margin-top: 0;
}

.tv :deep(.md-body p),
.tv :deep(.md-body ul),
.tv :deep(.md-body ol),
.tv :deep(.md-body blockquote),
.tv :deep(.md-body pre),
.tv :deep(.md-body .katex-display) {
  margin: 0 0 10px;
}

.tv :deep(.md-body ul),
.tv :deep(.md-body ol) {
  padding-left: 22px;
}

/* 列表标记同原版：无序列表各级都是「-」，有序列表第 1、2 层用数字、第 3 层用字母、第 4 层用罗马数字 */
.tv :deep(.md-body ul > li::marker) {
  content: '-  ';
  font: inherit;
}

.tv :deep(.md-body ol ol ol) {
  list-style-type: lower-alpha;
}

.tv :deep(.md-body ol ol ol ol) {
  list-style-type: lower-roman;
}

/* 独行公式：正文字色、稍大，右上角浮一个复制 LaTeX 的键。
   公式是不可折行的整体，KaTeX 0.19 的样式表又不带 overflow——长公式会把阅读器
   整个撑出横向滚动，所以横向滚动开在这里（滚动条只出现在公式块内）。
   纵向不滚：KaTeX 给读屏软件准备的隐藏 MathML 比可见部分高出几像素，
   会被算成纵向溢出，桌面端每个长公式都多一条纵向滚动条（可见部分不超出容器） */
.tv :deep(.md-body .md-formula) {
  position: relative;
  display: block;
  margin: 0 0 10px;
  overflow: auto hidden;
  color: var(--text-primary);
  font-size: 1.12em;
}

/* 居中靠 auto 外边距：公式比容器宽时外边距归零、从左缘起，整条都滚得到
   （text-align / justify-content 的居中会让左半截滚不到） */
.tv :deep(.md-body .md-formula .katex-display) {
  display: flex;
  margin: 0;
}

.tv :deep(.md-body .md-formula .katex-display > .katex) {
  flex: none;
  margin: 0 auto;
}

/* 复制键要盖在公式上面：KaTeX 的 .katex-html 是 position: relative 且在 DOM 里排在
   按钮之后，不加 z-index 时按钮的图标看得到、点不到（点击落在 .katex-html 上） */
.tv :deep(.md-body .md-formula > .md-copy) {
  position: absolute;
  top: -10px;
  right: 0;
  z-index: 1;
}

/* 复制键的触屏扩展区只向左、向上扩：容器开了横向滚动，向右 / 向下超出会被算成
   滚动溢出，每个公式都多出一条滚动条（向上、向左超出不计入滚动区域） */
.tv :deep(.md-body .md-formula > .md-copy::after) {
  inset: -8px 0 0 -8px;
}

.tv :deep(.md-body li) {
  margin: 2px 0;
}

.tv :deep(.md-body li > p) {
  margin: 0;
}

/* 标题与正文同字号（原版 applyMarkdown）：h1 粗斜体加下划线，h2 及以下只加粗 */
.tv :deep(.md-body h1),
.tv :deep(.md-body h2),
.tv :deep(.md-body h3),
.tv :deep(.md-body h4) {
  margin: 14px 0 8px;
  font-size: 1em;
  font-weight: 700;
  line-height: 1.5;
}

.tv :deep(.md-body h1) {
  font-style: italic;
  text-decoration: underline;
}

/* 引用块：左边线 + 斜体，文字保持正文色（原版是 dim 竖线 + 斜体，文字不加 dim） */
.tv :deep(.md-body blockquote) {
  padding-left: 10px;
  border-left: 3px solid var(--border-color);
  font-style: italic;
}

/* 链接：原版只加超链接不改颜色，这里同样保持正文色，悬停才出下划线 */
.tv :deep(.md-body a) {
  color: inherit;
  text-decoration: none;
}

.tv :deep(.md-body a:hover) {
  text-decoration: underline;
}

/* 行内代码：同原版——只有字体色（theme.ts 的 permission 色），没有底色；
   等宽字体带中文回退（终端同一套字体栈）；小一号的字在基线上会显得
   整体偏下，改为盒中线对齐 */
.tv {
  --code-text: rgb(87, 105, 247);
}

:global([data-theme='dark'] .tv) {
  --code-text: rgb(51, 102, 255);
}

.tv :deep(.md-body code:not(.hljs)) {
  color: var(--code-text);
  font-family: var(--font-mono);
  font-size: 0.9em;
  line-height: 1.3;
  vertical-align: middle;
}

.tv :deep(.md-body hr) {
  margin: 12px 0;
  border: none;
  border-top: 1px solid var(--border-color);
}

/* 表格：块内横向滚动，不撑破窄屏 */
.tv :deep(.md-body table) {
  display: block;
  max-width: 100%;
  margin: 0 0 10px;
  overflow-x: auto;
  border-collapse: collapse;
  font-size: 0.93em;
}

.tv :deep(.md-body th),
.tv :deep(.md-body td) {
  padding: 5px 10px;
  border: 1px solid var(--border-color);
  white-space: nowrap;
}

.tv :deep(.md-body th) {
  background: var(--bg-secondary);
  font-weight: 600;
}

/* 代码块：标题栏（语言 + 复制键）不参与选择，正文横向滚动 */
.tv :deep(.md-code) {
  margin: 0 0 10px;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-secondary);
  overflow: hidden;
}

.tv :deep(.md-code-head) {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 30px;
  padding-left: 10px;
  border-bottom: 1px solid var(--border-light);
}

.tv :deep(.md-code-lang) {
  font-size: 0.79em;
  color: var(--text-tertiary);
}

.tv :deep(.md-copy) {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 30px;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
}

/* 公式的复制键：复制后图标不变（不换成带颜色的勾），只是加深一下 */
.tv :deep(.md-formula-copy[data-copied="1"]) {
  color: var(--text-primary);
}

.tv :deep(.md-copy::before) {
  content: '';
  width: 14px;
  height: 14px;
  background: currentColor;
  -webkit-mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='1.4' d='M5.5 5.5V3.2c0-.7.5-1.2 1.2-1.2h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2h-2.3M3.2 5.5h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2V6.7c0-.7.5-1.2 1.2-1.2z'/%3E%3C/svg%3E") center / contain no-repeat;
  mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='1.4' d='M5.5 5.5V3.2c0-.7.5-1.2 1.2-1.2h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2h-2.3M3.2 5.5h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2V6.7c0-.7.5-1.2 1.2-1.2z'/%3E%3C/svg%3E") center / contain no-repeat;
}

/* 复制成功：图标换成打勾（脚本在按钮上设 data-copied，1.5 秒后移除）。
   公式的复制键不在此列（见下方 .md-formula-copy） */
.tv :deep(.md-copy:not(.md-formula-copy)[data-copied="1"]) {
  color: var(--status-success);
}

.tv :deep(.md-copy:not(.md-formula-copy)[data-copied="1"]::before) {
  -webkit-mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round' d='M3 8.5l3.2 3.2L13 5'/%3E%3C/svg%3E") center / contain no-repeat;
  mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round' d='M3 8.5l3.2 3.2L13 5'/%3E%3C/svg%3E") center / contain no-repeat;
}

/* diff 行首标记：只是标记，选中时跳过（data-nosel） */
.tv :deep(.diff-sign.add) {
  color: var(--status-success);
}

.tv :deep(.diff-sign.del) {
  color: var(--status-error);
}

.tv :deep(.diff-sign.ctx) {
  opacity: 0.45;
}

.tv :deep(.md-code pre) {
  margin: 0;
  padding: 8px 10px;
  overflow-x: auto;
  -webkit-overflow-scrolling: touch;
}

.tv :deep(.md-code code) {
  display: block;
  min-width: max-content;
  padding: 0;
  background: transparent;
  font-family: var(--font-mono);
  font-size: 0.9em;
  line-height: 1.5;
  white-space: pre;
  color: var(--text-primary);
}

/* ===== 高亮配色（跟随主题变量） ===== */
.tv :deep(.hljs-comment),
.tv :deep(.hljs-quote) {
  color: var(--text-tertiary);
  font-style: italic;
}

.tv :deep(.hljs-keyword),
.tv :deep(.hljs-selector-tag),
.tv :deep(.hljs-meta) {
  color: var(--accent-secondary);
}

.tv :deep(.hljs-string),
.tv :deep(.hljs-regexp),
.tv :deep(.hljs-addition) {
  color: var(--status-success);
}

.tv :deep(.hljs-number),
.tv :deep(.hljs-literal),
.tv :deep(.hljs-symbol) {
  color: var(--status-warning);
}

.tv :deep(.hljs-title),
.tv :deep(.hljs-section),
.tv :deep(.hljs-name),
.tv :deep(.hljs-selector-id),
.tv :deep(.hljs-selector-class) {
  color: var(--accent-primary);
  font-weight: 600;
}

.tv :deep(.hljs-attr),
.tv :deep(.hljs-attribute),
.tv :deep(.hljs-variable),
.tv :deep(.hljs-template-variable),
.tv :deep(.hljs-type),
.tv :deep(.hljs-built_in),
.tv :deep(.hljs-builtin-name) {
  color: var(--accent-gold-dark);
}

.tv :deep(.hljs-deletion) {
  color: var(--status-error);
}
</style>
