<template>
  <div v-if="visible" class="copy-reader" @contextmenu.stop>
    <!-- 顶栏：模式切换 + 复制操作（user-select:none 保证选区只在正文） -->
    <div class="cr-topbar">
      <div class="cr-modes">
        <button
          v-if="hasMessages"
          class="cr-mode-btn"
          :class="{ active: mode === 'source' }"
          @click="mode = 'source'"
        >{{ t('copyReaderSource') }}</button>
        <button
          class="cr-mode-btn"
          :class="{ active: mode === 'smart' }"
          @click="mode = 'smart'"
        >{{ t('copyReaderSmart') }}</button>
        <button
          class="cr-mode-btn"
          :class="{ active: mode === 'raw' }"
          @click="mode = 'raw'"
        >{{ t('copyReaderRaw') }}</button>
      </div>
      <div class="cr-actions">
        <button
          class="cr-btn primary"
          :disabled="!selectionText"
          @click="copySelected"
        >{{ copiedKind === 'selected' ? t('selectModeCopied') : t('selectModeCopy') }}</button>
        <button v-if="mode !== 'source'" class="cr-btn" @click="copyAll">
          {{ copiedKind === 'all' ? t('selectModeCopied') : t('copyReaderCopyAll') }}
        </button>
        <button class="cr-btn exit" @click="emit('close')">{{ t('selectModeExit') }}</button>
      </div>
    </div>
    <div v-if="truncated && mode !== 'source'" class="cr-truncated">{{ t('copyReaderTruncated') }}</div>
    <div v-if="mode !== 'source'" class="cr-hint">{{ t('selectModeHint') }}</div>

    <!-- 正文：系统原生长按选择手柄接管 -->
    <div ref="scrollRef" class="cr-content" @scroll.passive="onScroll">
      <template v-if="mode === 'source'">
        <!-- 翻页状态条：只在加载中 / 已到开头时出现 -->
        <div v-if="loading || !hasMore" class="cr-loadmore" data-nosel>
          {{ loading ? t('copyReaderLoading') : t('copyReaderNoMore') }}
        </div>
        <!-- 原文：transcript 按消息渲染（表格 / 公式 / 高亮），长按复制看到的内容。
             内容异步渲染，高度要等 rendered 才定：首次滚到底（最新消息在底部），
             之后向上翻页插入旧消息时保持视口位置 -->
        <TranscriptView :messages="messages ?? []" @rendered="onRendered" />
      </template>
      <pre v-else>{{ displayText }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import { copyText } from '@/api/platform'
import type { TranscriptMessage } from '@/types'
import { squeezeDisplaySpaces } from '@/utils/terminal-reflow'
import { selectionTextIn } from '@/utils/selection-text'
import TranscriptView from './TranscriptView.vue'

const props = defineProps<{
  visible: boolean
  smart: string
  raw: string
  truncated: boolean
  /** transcript 最近的消息（null/空 = 不可用，只给快照模式） */
  messages: TranscriptMessage[] | null
  /** 更早的消息是否还有（true 才会在滚到顶部时请求；由后端判定） */
  hasMore?: boolean
  /** 正在加载更早的消息 */
  loading?: boolean
}>()

const emit = defineEmits<{ close: []; loadMore: [] }>()

const { t } = useI18n()

type Mode = 'source' | 'smart' | 'raw'
const mode = ref<Mode>('smart')
const hasMessages = computed(() => (props.messages?.length ?? 0) > 0)
const selectionText = ref('')
const copiedKind = ref<'' | 'selected' | 'all'>('')
const scrollRef = ref<HTMLElement | null>(null)
let copiedTimer: number | null = null

/** 展示文本：smart 压缩终端帧的对齐/填充空格（窄屏换行后大片空隙不可读） */
const displayText = computed(() =>
  mode.value === 'smart' ? squeezeDisplaySpaces(props.smart) : props.raw,
)

/** 选区实时跟踪（顶栏禁用态）：按渲染后的 DOM 提取，表格单元格以制表符分隔 */
function refreshSelection() {
  selectionText.value = selectionTextIn(scrollRef.value)
}

function flashCopied(kind: 'selected' | 'all') {
  copiedKind.value = kind
  if (copiedTimer) window.clearTimeout(copiedTimer)
  copiedTimer = window.setTimeout(() => (copiedKind.value = ''), 2000)
}

async function copySelected() {
  if (!selectionText.value) return
  await copyText(selectionText.value)
  flashCopied('selected')
}

async function copyAll() {
  await copyText(displayText.value)
  flashCopied('all')
}

/** 滚到底：最新输出在底部（打开时一次；原文模式等内容渲染完再一次） */
function scrollToBottom() {
  if (scrollRef.value) scrollRef.value.scrollTop = scrollRef.value.scrollHeight
}

/** 渲染完成后内容不足一屏（滚不动，触发不了 scroll 事件）：直接请求更早的消息，
 *  否则短会话开头的消息永远加载不出来。clientHeight 为 0 = 还没量过布局，不判 */
function fillIfShort() {
  const el = scrollRef.value
  if (!el || mode.value !== 'source' || !props.hasMore || props.loading) return
  if (el.clientHeight > 0 && el.scrollHeight <= el.clientHeight + LOAD_MORE_THRESHOLD) emit('loadMore')
}

/** 首次渲染完成前：每次 rendered 都贴底；之后：插入旧消息后恢复原视口位置 */
let settled = false
/** 翻页前的视口快照（内容总高 + 滚动位置），渲染完成后据此还原 */
let anchor: { height: number; top: number } | null = null

function onRendered() {
  if (!settled) {
    scrollToBottom()
    settled = true
    fillIfShort()
    return
  }
  const el = scrollRef.value
  if (el && anchor) el.scrollTop = el.scrollHeight - anchor.height + anchor.top
  anchor = null
  fillIfShort()
}

/** 滚到接近顶部 → 请求更早的消息（原文模式专属） */
const LOAD_MORE_THRESHOLD = 80
function onScroll() {
  const el = scrollRef.value
  if (!el || mode.value !== 'source' || !props.hasMore || props.loading) return
  if (el.scrollTop < LOAD_MORE_THRESHOLD) emit('loadMore')
}

let previousMessages = props.messages

// 在更早的消息插到前面之前记下视口（flush: 'pre' = DOM 更新前）
watch(
  () => props.messages,
  () => {
    const el = scrollRef.value
    const now = props.messages
    const old = previousMessages
    previousMessages = now
    if (!settled || !el || mode.value !== 'source' || !now || !old) return
    if (now.length > old.length && now[0]?.id !== old[0]?.id) {
      anchor = { height: el.scrollHeight, top: el.scrollTop }
    }
  }
)

// 打开：收软键盘 + 滚到底（最新输出在底部）
watch(
  () => props.visible,
  async (v) => {
    if (!v) return
    // transcript 可用 → 默认「原文」（渲染表格/公式）；否则回退快照反渲染
    mode.value = hasMessages.value ? 'source' : 'smart'
    copiedKind.value = ''
    selectionText.value = ''
    ;(document.activeElement as HTMLElement | null)?.blur()
    await nextTick()
    settled = false
    anchor = null
    scrollToBottom()
  },
  { immediate: true }
)

document.addEventListener('selectionchange', refreshSelection)
onBeforeUnmount(() => {
  document.removeEventListener('selectionchange', refreshSelection)
  if (copiedTimer) window.clearTimeout(copiedTimer)
})
</script>

<style scoped>
.copy-reader {
  position: fixed;
  inset: 0;
  z-index: 1000;
  display: flex;
  flex-direction: column;
  background: var(--bg-primary);
  /* Android 长按选择菜单依赖 contextmenu（模板 @contextmenu.stop 已阻隔全局拦截） */
  -webkit-user-select: none;
  user-select: none;
}

.cr-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
  padding: 8px 12px;
  padding-top: calc(8px + env(safe-area-inset-top));
  background: var(--bg-secondary);
  border-bottom: 1px solid var(--border-color);
  -webkit-user-select: none;
  user-select: none;
}

.cr-modes {
  display: flex;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  overflow: hidden;
}

.cr-mode-btn {
  padding: 6px 12px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
}

.cr-mode-btn.active {
  background: var(--accent-color);
  color: var(--bg-primary);
}

.cr-actions {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.cr-btn {
  padding: 6px 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-primary);
  color: var(--text-primary);
  font-size: 12px;
  cursor: pointer;
}

.cr-btn.primary {
  border-color: var(--accent-color);
  color: var(--accent-color);
}

.cr-btn:disabled {
  opacity: 0.45;
  cursor: default;
}

.cr-btn.exit {
  color: var(--text-secondary);
}

.cr-truncated {
  padding: 6px 12px;
  background: var(--warning-bg, rgba(204, 153, 0, 0.12));
  color: var(--warning, #b8860b);
  font-size: 12px;
}

.cr-hint {
  padding: 4px 12px;
  color: var(--text-secondary);
  font-size: 11px;
  -webkit-user-select: none;
  user-select: none;
}

.cr-content {
  flex: 1;
  overflow: auto;
  overscroll-behavior: contain;
  -webkit-overflow-scrolling: touch;
  padding: 8px 12px;
  /* 不设 touch-action：让浏览器原生滚动 + 长按选择生效 */
}

.cr-content pre {
  margin: 0;
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, 'Courier New', monospace;
  font-size: 13px;
  line-height: 1.45;
  /* 在已有宽度内自动换行（不横向滚动）；长 token（URL/路径）强制断行防撑宽 */
  white-space: pre-wrap;
  overflow-wrap: break-word;
  /* 系统原生选择手柄（iOS 放大镜 / Android 双锚点） */
  -webkit-user-select: text;
  user-select: text;
  -webkit-touch-callout: default;
  color: var(--text-primary);
}

/* 原文模式：消息视图是块级结构，排版交给 TranscriptView；正文整体可选中，
   复制键 / 代码块标题栏在子组件里以 data-nosel 排除 */
.cr-content :deep(.tv) {
  -webkit-user-select: text;
  user-select: text;
  -webkit-touch-callout: default;
  color: var(--text-primary);
}

/* 纯标记（行号、diff 的 + - 空格、复制键）：系统长按菜单的原生选区也跳过。
   data-nosel 只管阅读器自己的「复制选中」，原生选区要靠 user-select: none */
.cr-content :deep(.tv [data-nosel]) {
  -webkit-user-select: none;
  user-select: none;
}

.cr-loadmore {
  padding: 8px 0 2px;
  text-align: center;
  font-size: 11px;
  color: var(--text-tertiary);
  -webkit-user-select: none;
  user-select: none;
}
</style>
