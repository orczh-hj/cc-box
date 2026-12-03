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
    <!-- 原文模式只读 transcript：权限确认、报错提示这些只出现在终端里，这里看不到 -->
    <div v-else class="cr-hint">{{ t('copyReaderInteractiveHint') }}</div>

    <div class="cr-body">
      <!-- 左侧灰点：每个用户发言一个。悬停预览这条消息，点击跳过去（原版 ctrl+G 的用途） -->
      <div v-if="mode === 'source' && anchors.length" class="cr-rail" :style="{ '--n': anchors.length }" data-nosel>
        <button
          v-for="a in anchors"
          :key="a.id"
          class="cr-rail-btn"
          :aria-label="t('copyReaderJumpTo')"
          @click="jumpTo(a.id)"
        >
          <span class="cr-rail-tip">{{ a.text }}</span>
        </button>
      </div>
      <!-- 正文：系统原生长按选择手柄接管 -->
      <div ref="scrollRef" class="cr-content" :class="{ 'has-rail': mode === 'source' }" @scroll.passive="onScroll">
      <template v-if="mode === 'source'">
        <!-- 翻页状态条：只在加载中 / 已到开头时出现 -->
        <div v-if="loading || !hasMore" class="cr-loadmore" data-nosel>
          {{ loading ? t('copyReaderLoading') : t('copyReaderNoMore') }}
        </div>
        <!-- 原文：transcript 按消息渲染（表格 / 公式 / 高亮），长按复制看到的内容。
             内容异步渲染，高度要等 rendered 才定：首次滚到底（最新消息在底部），
             之后向上翻页插入旧消息时保持视口位置 -->
        <TranscriptView
          :messages="shownMessages ?? []"
          :cwd="cwd"
          :flash-id="flashId"
          @rendered="onRendered"
          @history-hidden="historyHidden = $event"
          @anchors="anchorIds = $event"
        />
      </template>
      <pre v-else>{{ displayText }}</pre>
    </div>
    </div>
    <!-- 向上翻阅时有新消息：视口不动，底部浮标提示，点击回到底部 -->
    <button v-if="pendingCount > 0" class="cr-new" data-nosel @click="applyPending">
      {{ t('copyReaderNew', { n: pendingCount }) }}
    </button>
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
  /** 项目目录：工具的文件路径写成相对路径 */
  cwd?: string
}>()

const emit = defineEmits<{ close: []; loadMore: [] }>()

const { t } = useI18n()

type Mode = 'source' | 'smart' | 'raw'
const mode = ref<Mode>('smart')

/** 实际渲染的消息：自动跟随送来的更新，在用户向上翻阅时先攒着（不打断阅读），
 *  回到底部或点浮标再上 */
const shownMessages = ref<TranscriptMessage[] | null>(props.messages)
const pendingCount = ref(0)
let pending: TranscriptMessage[] | null = null
/** 本次更新是跟随新消息：渲染完贴底 */
let stick = false
/** 压缩前的历史收起着：不向上翻页（翻出来的也看不见） */
const historyHidden = ref(false)

// ===== 左侧灰点列表 =====

/** 当前显示着的用户发言 id（TranscriptView 按它实际显示的范围给出） */
const anchorIds = ref<string[]>([])
/** 预览用的文字上限（预览最多两行，够用即可） */
const RAIL_TIP_MAX = 120

const anchors = computed(() => {
  const byId = new Map((shownMessages.value ?? []).map(m => [m.id, m]))
  return anchorIds.value.flatMap(id => {
    const m = byId.get(id)
    const text = m?.blocks.find(b => b.kind === 'text' && b.title !== 'compact')?.text ?? ''
    if (!m || !text) return []
    return [{ id, text: text.length > RAIL_TIP_MAX ? `${text.slice(0, RAIL_TIP_MAX)}…` : text }]
  })
})

/** 刚跳转到的用户发言 id：短暂高亮 */
const flashId = ref('')
let flashTimer: number | null = null

/** 跳到某条用户发言：滚到它的位置并高亮一下 */
function jumpTo(id: string) {
  const target = scrollRef.value?.querySelector(`[id="tv-user-${id.replace(/[^\w-]/g, '_')}"]`)
  if (!target) return
  target.scrollIntoView?.({ block: 'start' })
  flashId.value = id
  if (flashTimer) window.clearTimeout(flashTimer)
  flashTimer = window.setTimeout(() => (flashId.value = ''), 1200)
}

const hasMessages = computed(() => (shownMessages.value?.length ?? 0) > 0)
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
  if (!el || mode.value !== 'source' || !props.hasMore || props.loading || historyHidden.value) return
  if (el.clientHeight > 0 && el.scrollHeight <= el.clientHeight + LOAD_MORE_THRESHOLD) emit('loadMore')
}

/** 首次渲染完成前：每次 rendered 都贴底；之后：插入旧消息后恢复原视口位置，
 *  跟随新消息时贴底 */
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
  if (el && anchor) {
    el.scrollTop = el.scrollHeight - anchor.height + anchor.top
    anchor = null
  } else if (el && stick) {
    scrollToBottom()
  }
  stick = false
  fillIfShort()
}

/** 滚到接近顶部 → 请求更早的消息（原文模式专属） */
const LOAD_MORE_THRESHOLD = 80
function onScroll() {
  const el = scrollRef.value
  if (!el || mode.value !== 'source' || !props.hasMore || props.loading || historyHidden.value) return
  if (el.scrollTop < LOAD_MORE_THRESHOLD) emit('loadMore')
}

/** 离底部不超过这个距离算「停在底部」 */
const BOTTOM_THRESHOLD = 48

function atBottom(el: HTMLElement): boolean {
  return el.scrollHeight - el.scrollTop - el.clientHeight <= BOTTOM_THRESHOLD
}

/** 把一批消息上到视图：向上翻页（前面插入了旧消息）记视口锚点；
 *  跟随新消息（末尾变了）渲染完贴底 */
function applyMessages(now: TranscriptMessage[] | null) {
  const el = scrollRef.value
  const old = shownMessages.value
  if (settled && el && mode.value === 'source' && now && old && now.length > old.length && now[0]?.id !== old[0]?.id) {
    anchor = { height: el.scrollHeight, top: el.scrollTop }
  } else if (now && old && now[now.length - 1] !== old[old.length - 1]) {
    stick = true
  }
  shownMessages.value = now
  pending = null
  pendingCount.value = 0
}

function applyPending() {
  if (pending) applyMessages(pending)
}

watch(
  () => props.messages,
  now => {
    const old = shownMessages.value
    const el = scrollRef.value
    // 跟随更新（整批换成新对象，末尾那条不再是同一个）且用户正往上翻阅：
    // 先攒着，视口不动，底部浮标提示条数
    const follow = !!now && !!old && now[now.length - 1] !== old[old.length - 1]
    if (follow && settled && el && mode.value === 'source' && !atBottom(el)) {
      pending = now
      const lastShown = old[old.length - 1].id
      const idx = now.findIndex(m => m.id === lastShown)
      pendingCount.value = idx < 0 ? now.length : now.length - 1 - idx
      return
    }
    applyMessages(now)
  },
  // flush: 'pre' = DOM 更新前记下视口
  { flush: 'pre' }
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
    pending = null
    pendingCount.value = 0
    scrollToBottom()
  },
  { immediate: true }
)

// 原文模式下 transcript 变得不可用（会话被清、文件移走）→ 回退快照模式
watch(hasMessages, ok => {
  if (!ok && mode.value === 'source') mode.value = 'smart'
})

document.addEventListener('selectionchange', refreshSelection)
onBeforeUnmount(() => {
  document.removeEventListener('selectionchange', refreshSelection)
  if (copiedTimer) window.clearTimeout(copiedTimer)
  if (flashTimer) window.clearTimeout(flashTimer)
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

/* 新消息浮标：贴在底部居中，不挡住太多正文 */
.cr-new {
  position: absolute;
  left: 50%;
  bottom: calc(16px + env(safe-area-inset-bottom));
  transform: translateX(-50%);
  padding: 7px 14px;
  border: 1px solid var(--accent-color);
  border-radius: 16px;
  background: var(--bg-primary);
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.18);
  color: var(--accent-color);
  font-size: 12px;
  white-space: nowrap;
  cursor: pointer;
}

.cr-body {
  position: relative;
  display: flex;
  flex: 1;
  min-height: 0;
}

/* 左侧灰点列表：贴着正文左缘竖排。条数多时圆点间距自动收窄（不滚动——
   滚动容器会裁掉悬停预览），超过一屏放不下才会溢出 */
.cr-rail {
  position: absolute;
  top: 10px;
  bottom: 10px;
  left: 6px;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 2px;
  user-select: none;
  -webkit-user-select: none;
}

.cr-rail-btn {
  position: relative;
  flex: none;
  width: 16px;
  height: max(8px, min(16px, calc(100% / var(--n))));
  padding: 0;
  border: none;
  background: transparent;
  cursor: pointer;
}

/* 触屏点击区域扩到约 24px 宽（视觉大小不变） */
.cr-rail-btn::before {
  content: '';
  position: absolute;
  top: -2px;
  bottom: -2px;
  left: -4px;
  right: -4px;
}

.cr-rail-btn::after {
  content: '';
  position: absolute;
  inset: 0;
  margin: auto;
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--text-tertiary);
  opacity: 0.4;
  transition: transform 0.15s ease, opacity 0.15s ease;
}

.cr-rail-btn:hover::after,
.cr-rail-btn:focus-visible::after {
  transform: scale(2);
  opacity: 1;
}

/* 悬停预览：只有两行文字，不加框不加阴影 */
.cr-rail-tip {
  display: none;
  position: absolute;
  left: calc(100% + 8px);
  top: 50%;
  transform: translateY(-50%);
  width: max-content;
  max-width: min(260px, 60vw);
  padding: 3px 8px;
  border-radius: 4px;
  background: var(--bg-tertiary);
  color: var(--text-secondary);
  font-size: 12px;
  line-height: 1.5;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  overflow: hidden;
  text-align: left;
  pointer-events: none;
  z-index: 3;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  -webkit-box-orient: vertical;
}

.cr-rail-btn:hover .cr-rail-tip,
.cr-rail-btn:focus-visible .cr-rail-tip {
  display: -webkit-box;
}

.cr-content {
  flex: 1;
  overflow: auto;
  overscroll-behavior: contain;
  -webkit-overflow-scrolling: touch;
  padding: 8px 12px;
  /* 不设 touch-action：让浏览器原生滚动 + 长按选择生效 */
}

/* 有左侧灰点时给圆点让出位置 */
.cr-content.has-rail {
  padding-left: 28px;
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
