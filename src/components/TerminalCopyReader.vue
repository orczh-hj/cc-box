<template>
  <!-- 阅读器：铺满终端区域（和终端同一个框），只读 transcript。长按 / 拖选走系统原生选择与复制 -->
  <div class="copy-reader" :style="{ fontSize: `${fontSize}px` }" @contextmenu.stop>
    <div class="cr-body">
      <!-- 左侧一列：上下两个箭头（到顶部 / 底部）始终显示；中间的灰点每条用户发言一个，
           悬停预览这条消息，点击跳过去 -->
      <div class="cr-rail" data-nosel>
        <button class="cr-rail-btn cr-rail-edge" :aria-label="t('copyReaderToTop')" @click="scrollToEdge('top')">˄<span class="cr-rail-tip">{{ t('copyReaderToTop') }}</span></button>
        <div class="cr-rail-dots">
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
        <button class="cr-rail-btn cr-rail-edge" :aria-label="t('copyReaderToBottom')" @click="scrollToEdge('bottom')">˅<span class="cr-rail-tip">{{ t('copyReaderToBottom') }}</span></button>
      </div>
      <!-- 正文：系统原生长按选择手柄接管 -->
      <div
        ref="scrollRef"
        class="cr-content"
        :class="{ 'has-rail': hasMessages || loading }"
        @scroll.passive="onScroll"
      >
        <!-- 欢迎卡片，内容同原版终端的欢迎框（标题、问候、小螃蟹、模型、当前目录）。
             两种情况显示：还没有可渲染的消息（会话刚开始 / transcript 不可用）时居中；
             已经翻到开头（更早的都加载完了）时放在第一条消息上方，代替「已到开头」的提示 -->
        <div v-if="showWelcome" class="cr-empty" :class="{ 'at-top': hasMessages }" data-nosel>
          <div class="cr-welcome">
            <span class="cr-welcome-title">Claude Code</span>
            <div class="cr-welcome-hi">Welcome back!</div>
            <svg class="cr-welcome-crab" viewBox="0 0 64 58" width="64" height="58" aria-hidden="true">
              <rect x="14" y="10" width="36" height="28" rx="3" fill="currentColor" />
              <rect x="6" y="15" width="8" height="9" rx="2" fill="currentColor" />
              <rect x="50" y="15" width="8" height="9" rx="2" fill="currentColor" />
              <rect x="19" y="40" width="5" height="12" rx="2" fill="currentColor" />
              <rect x="30" y="40" width="5" height="12" rx="2" fill="currentColor" />
              <rect x="41" y="40" width="5" height="12" rx="2" fill="currentColor" />
              <rect x="23" y="17" width="4" height="7" rx="1" class="crab-eye" />
              <rect x="37" y="17" width="4" height="7" rx="1" class="crab-eye" />
            </svg>
            <div v-if="model" class="cr-welcome-line">{{ model }}<template v-if="effort"> with {{ effort }} effort</template></div>
            <div v-if="cwd" class="cr-welcome-line cr-welcome-cwd">{{ cwd }}</div>
          </div>
        </div>
        <template v-if="hasMessages || loading">
          <!-- 翻页状态条：只在加载中出现 -->
          <div v-if="loading" class="cr-loadmore" data-nosel>{{ t('copyReaderLoading') }}</div>
          <!-- transcript 按消息渲染。内容异步渲染，高度要等 rendered 才定：首次滚到底
               （最新消息在底部），之后向上翻页插入旧消息时保持视口位置 -->
          <TranscriptView
            :messages="shownMessages ?? []"
            :cwd="cwd"
            :flash-id="flashId"
            :working="working"
            @rendered="onRendered"
            @history-hidden="historyHidden = $event"
            @anchors="anchorIds = $event"
          />
        </template>
      </div>
    </div>
    <!-- 向上翻阅时有新消息：视口不动，底部浮标提示，点击回到底部 -->
    <button v-if="pendingCount > 0" class="cr-new" data-nosel @click="applyPending">
      {{ t('copyReaderNew', { n: pendingCount }) }}
    </button>
  </div>
</template>

<script setup lang="ts">
/**
 * 阅读器模式：把会话 transcript 按 Claude Code 终端的方式渲染成网页（公式可渲染、
 * 手机上可长按复制）。交互仍在终端里进行，这里只读；打开与关闭由终端右上角的按钮切换。
 */
import { ref, computed, watch, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import type { TranscriptMessage } from '@/types'
import TranscriptView from './TranscriptView.vue'

const props = defineProps<{
  /** transcript 最近的消息（null/空 = 还没有可渲染的消息） */
  messages: TranscriptMessage[] | null
  /** 更早的消息是否还有（true 才会在滚到顶部时请求；由后端判定） */
  hasMore?: boolean
  /** 正在加载更早的消息 */
  loading?: boolean
  /** 项目目录：工具的文件路径写成相对路径 */
  cwd?: string
  /** 字号（px）：和终端字号一致 */
  fontSize?: number
  /** 当前会话使用的模型（欢迎卡片上显示；会话还没启动时退回设置里的） */
  model?: string
  /** effort 级别（读自设置；会话里 /effort 的临时切换读不到） */
  effort?: string
  /** 会话正在工作（hook 状态）：消息流末尾显示进行中提示 */
  working?: boolean
}>()

const emit = defineEmits<{ loadMore: [] }>()

const { t } = useI18n()

/** 实际渲染的消息：自动跟随送来的更新，在用户向上翻阅时先攒着（不打断阅读），
 *  回到底部或点浮标再上 */
const shownMessages = ref<TranscriptMessage[] | null>(props.messages)
const pendingCount = ref(0)
let pending: TranscriptMessage[] | null = null
/** 本次更新是跟随新消息：渲染完贴底 */
let stick = false
/** 压缩前的历史收起着：不向上翻页（翻出来的也看不见） */
const historyHidden = ref(false)

const hasMessages = computed(() => (shownMessages.value?.length ?? 0) > 0)
/** 欢迎卡片：没有消息时（会话刚开始）显示；有消息时只在已经加载到开头后显示在顶部 */
const showWelcome = computed(() => !props.loading && (!hasMessages.value || !props.hasMore))
const scrollRef = ref<HTMLElement | null>(null)

/** 滚到底：最新消息在底部（打开时一次；内容渲染完再一次） */
function scrollToBottom() {
  if (scrollRef.value) scrollRef.value.scrollTop = scrollRef.value.scrollHeight
}

/** 渲染完成后内容不足一屏（滚不动，触发不了 scroll 事件）：直接请求更早的消息，
 *  否则短会话开头的消息永远加载不出来。clientHeight 为 0 = 还没量过布局，不判 */
function fillIfShort() {
  const el = scrollRef.value
  if (!el || !props.hasMore || props.loading || historyHidden.value) return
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
    // 贴底后视为停在底部（不依赖滚动事件：内容不足一屏时不触发）
    pinned.value = true
  }
  stick = false
  fillIfShort()
}

/** 滚到接近顶部 → 请求更早的消息 */
const LOAD_MORE_THRESHOLD = 80
function onScroll() {
  const el = scrollRef.value
  if (el) pinned.value = atBottom(el)
  if (!el || !props.hasMore || props.loading || historyHidden.value) return
  if (el.scrollTop < LOAD_MORE_THRESHOLD) emit('loadMore')
}

/** 离底部不超过这个距离算「停在底部」 */
const BOTTOM_THRESHOLD = 48

function atBottom(el: HTMLElement): boolean {
  return el.scrollHeight - el.scrollTop - el.clientHeight <= BOTTOM_THRESHOLD
}

/** 用户是不是停在底部。初始为 true：刚打开（内容还在陆续到达、自动贴底）期间不弹
 *  「新消息」提示；只有滚动事件表明离开了底部（用户往上翻）才变 false，回到底部再变 true */
const pinned = ref(true)

/** 进行中提示出现 / 消失：内容高度变了。用户停在底部时贴底（同跟随新消息） */
watch(
  () => props.working,
  () => {
    if (pinned.value) stick = true
  }
)

/** 把一批消息上到视图：向上翻页（前面插入了旧消息）记视口锚点；
 *  跟随新消息（末尾变了）渲染完贴底 */
function applyMessages(now: TranscriptMessage[] | null) {
  const el = scrollRef.value
  const old = shownMessages.value
  if (settled && el && now && old && now.length > old.length && now[0]?.id !== old[0]?.id) {
    anchor = { height: el.scrollHeight, top: el.scrollTop }
  } else if (now && (!old || now[now.length - 1] !== old[old.length - 1])) {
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
    if (follow && settled && el && !pinned.value) {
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

// ===== 左侧灰点列表 =====

/** 当前显示着的用户发言 id（TranscriptView 按它实际显示的范围给出） */
const anchorIds = ref<string[]>([])
/** 预览用的文字上限（预览最多两行，够用即可） */
const RAIL_TIP_MAX = 120

const anchors = computed(() => {
  const byId = new Map((shownMessages.value ?? []).map(m => [m.id, m]))
  return anchorIds.value.flatMap(id => {
    const m = byId.get(id)
    const text = m?.blocks.find(b => b.kind === 'text')?.text ?? ''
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

/** 灰点列表上下的箭头：直接到顶部 / 底部 */
function scrollToEdge(edge: 'top' | 'bottom') {
  const el = scrollRef.value
  if (!el) return
  el.scrollTop = edge === 'top' ? 0 : el.scrollHeight
}

onBeforeUnmount(() => {
  if (flashTimer) window.clearTimeout(flashTimer)
})
</script>

<style scoped>
/* 铺满终端区域（父级 .terminal-stage 和终端同一个框），盖在终端上 */
.copy-reader {
  /* Claude 橙：原版 theme.ts 的 claude 色，浅色 / 深色主题是同一个值（欢迎卡片的边框、
     标题和小螃蟹用它） */
  --cr-claude: #d97757;
  position: absolute;
  inset: 0;
  z-index: 5;
  display: flex;
  flex-direction: column;
  border-radius: 8px;
  /* 底色与终端一致 */
  background: var(--terminal-bg);
  /* Android 长按选择菜单依赖 contextmenu（模板 @contextmenu.stop 已阻隔全局拦截） */
  -webkit-user-select: none;
  user-select: none;
}

.cr-body {
  position: relative;
  display: flex;
  flex: 1;
  min-height: 0;
}

/* 左侧灰点列表：贴着正文左缘竖排。条数多时圆点间距自动收窄（flex 收缩，不滚动——
   滚动容器会裁掉悬停预览），密到 6px 一格还放不下才会溢出 */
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
  /* 条目长到各自的上限后剩下的空间上下均分：整列（箭头 + 圆点 + 箭头）纵向居中 */
  justify-content: center;
  user-select: none;
  -webkit-user-select: none;
}

/* 圆点列表的包裹层不参与布局：圆点和上下两个箭头在同一条 flex 列里等距排布 */
.cr-rail-dots {
  display: contents;
}

/* 箭头与圆点同规格的格子（同样的伸缩与上限），所以间距一致；不画圆点，
   悬停预览沿用圆点的样式 */
.cr-rail-btn.cr-rail-edge {
  color: var(--text-tertiary);
  font-size: 0.86em;
  line-height: 1;
}

.cr-rail-btn.cr-rail-edge::after {
  display: none;
}

.cr-rail-btn.cr-rail-edge:hover {
  color: var(--text-primary);
}

.cr-rail-btn.cr-rail-edge:hover::after {
  transform: none;
}

.cr-rail-btn {
  position: relative;
  flex: 1 1 auto;
  min-height: 6px;
  max-height: 16px;
  width: 16px;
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
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--text-secondary);
  opacity: 0.6;
  transition: transform 0.15s ease, opacity 0.15s ease;
}

.cr-rail-btn:hover::after,
.cr-rail-btn:focus-visible::after {
  transform: scale(1.8);
  opacity: 1;
  background: var(--accent-color);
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
  color: var(--text-primary);
  font-size: 1em;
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

/* 阅读器自己的滚动条：细轨道透明，滑块取主题的辅助文字色（浅 / 深色各自可辨），悬停加深 */
.cr-content::-webkit-scrollbar {
  width: 8px;
}

.cr-content::-webkit-scrollbar-track {
  background: transparent;
}

.cr-content::-webkit-scrollbar-thumb {
  background: var(--text-tertiary);
  border-radius: 4px;
}

.cr-content::-webkit-scrollbar-thumb:hover {
  background: var(--text-secondary);
}

/* 欢迎卡片：在阅读器里居中的圆角卡片，标题嵌在上边线上；小螃蟹取原版的橙色 */
.cr-empty {
  flex: none;
  width: 100%;
  margin: auto;
  padding: 24px 0;
  display: flex;
  justify-content: center;
}

/* 放在第一条消息上方时（已加载到开头）贴顶，不参与上下居中 */
.cr-empty.at-top {
  margin: 0 auto;
}

.cr-welcome {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 14px;
  width: min(520px, 84%);
  padding: 36px 24px 32px;
  /* 边框加粗，线用 Claude 橙（原版 claude 色，浅色 / 深色主题同一个值）；里面的文字
     用主题的正文色 */
  border: 2px solid var(--cr-claude);
  border-radius: 14px;
  box-shadow: 0 8px 28px rgba(0, 0, 0, 0.06);
  color: var(--text-primary);
  text-align: center;
}

.cr-welcome-title {
  position: absolute;
  top: 0;
  left: 18px;
  transform: translateY(-55%);
  padding: 0 8px;
  background: var(--terminal-bg);
  color: var(--cr-claude);
  font-size: 0.93em;
  letter-spacing: 0.04em;
}

.cr-welcome-hi {
  font-size: 1.2em;
  font-weight: 600;
  color: var(--text-primary);
}

.cr-welcome-crab {
  color: var(--cr-claude);
}

.crab-eye {
  fill: var(--terminal-bg);
}

.cr-welcome-line {
  color: var(--text-primary);
  overflow-wrap: anywhere;
}

.cr-welcome-cwd {
  color: var(--text-secondary);
}

/* 阅读器正文整体可选中；复制键 / 代码块标题栏 / 行号等纯标记以 data-nosel 排除
   （data-nosel 只管「复制选中」，原生选区要靠 user-select: none） */
.cr-content :deep(.tv) {
  -webkit-user-select: text;
  user-select: text;
  -webkit-touch-callout: default;
  color: var(--text-primary);
}

.cr-content :deep(.tv [data-nosel]) {
  -webkit-user-select: none;
  user-select: none;
}

.cr-loadmore {
  padding: 8px 0 2px;
  text-align: center;
  font-size: 0.86em;
  color: var(--text-tertiary);
  -webkit-user-select: none;
  user-select: none;
}

/* 新消息浮标：贴在底部居中，不挡住太多正文 */
.cr-new {
  position: absolute;
  left: 50%;
  bottom: calc(12px + env(safe-area-inset-bottom));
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
</style>
