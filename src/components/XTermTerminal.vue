<template>
  <div
    ref="containerRef"
    class="xterm-container"
    :class="{ 'drag-over': isDragOver }"
    :style="termBgStyle"
  >
    <!-- 动态渲染每个 Tab 的终端容器 -->
    <div
      v-for="[tabId] in terminalInstances"
      :key="tabId"
      :ref="(el: Element | ComponentPublicInstance | null) => setTerminalEl(tabId, el as HTMLElement | null)"
      :data-tab="tabId"
      class="terminal-wrapper"
      :class="{ active: tabId === currentDisplayTabId }"
    >
      <!-- 远程（手机）接管遮罩：显示层独占，数据层继续写入 -->
      <div v-if="isTabTakenOver(tabId)" class="taken-over-overlay">
        <div class="taken-over-card">
          <p class="taken-over-title">{{ takenOverTitle }}</p>
          <p class="taken-over-hint">{{ t('remoteTakenOverHint') }}</p>
          <button class="taken-over-btn" @click="handleClaim(tabId)">{{ t('remoteClaimBack') }}</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, watch, onMounted, onUnmounted, nextTick, markRaw, type ComponentPublicInstance } from 'vue'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import { WebglAddon } from '@xterm/addon-webgl'
import { Unicode11Addon } from '@xterm/addon-unicode11'
import { debounce } from 'lodash-es'
import { isPlaceholderSessionName } from '@/utils/session-name'
import '@xterm/xterm/css/xterm.css'
// Cascadia Code webfont：终端符号（box-drawing/箭头/spinner）跨端一致——
// 手机无雅黑/Consolas 等桌面字体，缺 webfont 时回退系统字体导致符号错位
import '@fontsource/cascadia-code/400.css'
import { useAppStore } from '@/stores/app'
import { useSessionStore } from '@/stores/session'
import { useI18n } from 'vue-i18n'
import { isMac } from '@/utils/platform'
import { isUndoShortcut, READLINE_UNDO } from '@/utils/keyboard'
import { attachImePositionSync } from '@/utils/ime'
import { isVvDebugEnabled, registerDebugTerm } from '@/utils/vv-debug'
import {
  ptySpawn,
  ptyInput,
  ptyResize,
  ptyKill,
  ptyClaim,
  onPtyOutput,
  onPtyExit,
  onPtyError,
  onSessionTakenOver,
  onSessionReclaimed,
  logMessage,
} from '@/api/tauri'
import { registerTerminalCommand } from '@/composables/useTerminalCommand'
import { useIsMobile } from '@/composables/useMediaQuery'
import { safeDispose } from '@/utils/dispose'
import { relativizePath } from '@/utils/path'
import { mapTerminalGlyphs } from '@/utils/terminal-glyphs'
import { buildTapMouseInit } from '@/utils/tap-mouse'
import { shouldInterceptImeInput, imeAppendDelta, imeBackspaceDelta } from '@/utils/ime-paste'
import { loadOsc52Clipboard } from '@/utils/osc52-clipboard'
import { lightTheme, darkTheme } from '@/utils/terminal-theme'
import type { SnapshotData } from '@/utils/terminal-reflow'
import { copyText as platformCopyText, readClipboardText as platformReadText } from '@/api/platform'
import { transport } from '@/api/transport'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { isTauriEnv } from '@/api/platform'
import { isKeyWithIme } from '@/utils/ime-keys'
import { getCurrentWebview } from '@tauri-apps/api/webview'

const props = defineProps<{
  fontSize?: number
}>()

const emit = defineEmits<{
  ptyStarted: [tabId: string, ptyId: string]
}>()

const appStore = useAppStore()
/** 遮罩文案按端区分：桌面上是「远程端接管」，手机上是「桌面/其他设备接管」 */
const takenOverTitle = computed(() => t(isTauriEnv ? 'remoteTakenOver' : 'remoteTakenOverByPeer'))
const sessionStore = useSessionStore()
const isMobile = useIsMobile()

const { t } = useI18n()
const containerRef = ref<HTMLElement>()
const isDragOver = ref(false)

// 等待 DOM 元素可用
async function waitForElement(tabId: string, timeout = 10000): Promise<HTMLElement | null> {
  const start = Date.now()
  while (Date.now() - start < timeout) {
    let el = terminalEls.get(tabId)
    if (el) return el

    el = containerRef.value?.querySelector(
      `.terminal-wrapper[data-tab="${tabId}"]`
    ) as HTMLElement
    if (el) {
      terminalEls.set(tabId, el)
      return el
    }

    await new Promise(r => requestAnimationFrame(r))
  }
  return null
}

// 每个 Tab 独立的 Terminal 实例（key 为 tabId）。
// 创建时 markRaw：Terminal 是高频访问对象（每输出块多次属性读写），
// 深 reactive Proxy 会让 xterm 内部全部走 trap——输出热路径显著变慢
const terminalInstances = reactive(new Map<string, {
  term: Terminal
  fitAddon: FitAddon
  ptyId: string
}>())

// Terminal DOM 元素引用
const terminalEls = reactive(new Map<string, HTMLElement | null>())

// 当前显示的 Tab ID
const currentDisplayTabId = ref<string | null>(null)

// 是否正在启动 PTY（防止并发）
const isPtyStarting = ref<boolean>(false)

// macOS 原生 Copy 事件：Tauri MenuBuilder 注册了 Copy 菜单项后，
// Cmd+C 会派发 copy 事件到 WebView，此处将 xterm 选中文本写入剪贴板
function handleNativeCopy(e: ClipboardEvent) {
  const tabId = currentDisplayTabId.value
  if (!tabId) return
  const instance = terminalInstances.get(tabId)
  if (!instance) return
  const selection = instance.term.getSelection()
  if (selection) {
    e.preventDefault()
    void platformCopyText(selection)
  }
}

// Unlisten functions
let unlistenPtyOutput: (() => void) | null = null
let unlistenTakenOver: (() => void) | null = null
let unlistenReclaimed: (() => void) | null = null
let unlistenPtyExit: (() => void) | null = null
let unlistenPtyError: (() => void) | null = null
let unlistenDragDrop: (() => void) | null = null
let unlistenWindowResized: (() => void) | null = null
let unlistenRemoteConn: (() => void) | null = null
let unlistenAttachDenied: (() => void) | null = null
let unlistenSessionDetached: (() => void) | null = null

// 浏览器远程模式：已 attach 的 ptyId 集合（attach = 接管输出流 + 控制权）。
// 重连后服务端订阅清空，标记失效需清空重 attach
const attachedPtyIds = new Set<string>()
// 浏览器远程模式当前焦点会话：同一连接同一时刻只持有一个会话的控制权。
// 切 Tab 先释放旧焦点（保留输出订阅）再接管新焦点，桌面只对当前查看的
// 会话显示「被接管中」。
let focusedPtyId: string | null = null
// 本端主动释放的 ptyId：忽略随后到达的 session.detached，Tab 保持 running
const releasingPtyIds = new Set<string>()

// ResizeObserver
let resizeObserver: ResizeObserver | null = null

/** 终端滚动条宽度（px），见 syncScrollbar */
const SCROLLBAR_WIDTH = 14

// 窗口最小化状态（最小化期间跳过 fit，恢复后主动刷新）
let isMinimized = false

// 终端背景色注入为 CSS 变量：xterm.css 给 .xterm-viewport 兜底 #000，
// 容器高度与行高不整除时底部露出的黑条由此而来；覆盖为主题背景色后缝隙不可见
const termBgStyle = computed(() => ({
  '--term-bg': appStore.theme === 'dark' ? darkTheme.background : lightTheme.background
}))

/** 滚动条随缓冲区显隐：普通缓冲区有 scrollback 可回看，显示；全屏渲染（备用屏幕）下滚动
 *  由 Claude CLI 实现，隐藏。xterm 6 渲染滚动条时取 `scrollbar.width ?? 0`，width 必须一直带着。
 *  滚动条占终端宽度，显示状态变了列数要重算；容器贴边跟着切换（见 .terminal-wrapper.has-scrollbar） */
function syncScrollbar(term: Terminal) {
  const el = term.element
  if (!el) return
  const show = term.buffer.active.type === 'normal'
  el.parentElement?.classList.toggle('has-scrollbar', show)
  if ((term.options.scrollbar?.showScrollbar ?? true) === show) return
  term.options.scrollbar = { showScrollbar: show, width: SCROLLBAR_WIDTH }
  fitCurrentTerminal()
}

// 设置 Terminal DOM 元素引用
function setTerminalEl(tabId: string, el: HTMLElement | null) {
  if (el) {
    terminalEls.set(tabId, el)
    const instance = terminalInstances.get(tabId)
    if (instance && !instance.term.element) {
      instance.term.open(el)
      loadRendererAddons(instance.term, tabId)
      syncScrollbar(instance.term)
      // 只为当前显示的 Tab 争取焦点；后台实例不得抢占控制权
      if (tabId === currentDisplayTabId.value) ensureBrowserFocus(tabId)
      if (tabId === currentDisplayTabId.value) {
        requestAnimationFrame(() => instance.fitAddon.fit())
      }
    }
  }
}

/** 把视口钉到 buffer 底部并复位用户滚动态。
 *
 *  软键盘弹出后"终端下方被挡、输入框不可见"的根因：xterm 6 的 Viewport 用 _latestYDisp
 *  记录视口最近所在行，用户滚动过一次后它被固定，此后 onResize → queueSync() →
 *  _sync(_latestYDisp) 的滚动条件恒假——行数变少时 Buffer.resize 已推进 ybase/ydisp，
 *  视口却停在旧位置；或者用户本就在看 scrollback（ydisp < ybase），行数变少后可视范围
 *  的底边抬高，光标行（CLI 输入框）落到可视区外。桌面端敲键时 xterm 会 scrollOnUserInput
 *  拉到底，移动端点「键盘」不走 keydown、打字又经差分接管直发 PTY，所以不会自愈。
 *
 *  公开 scrollToBottom() 是 scrollLines(ybase - ydisp)，以视口当前位置为基准——视口与
 *  ydisp 不同步时到不了底；_core.scrollToBottom(true) 直接 setScrollPosition 到 ybase，
 *  并经 _handleScroll 回路复位 isUserScrolling，后续输出才继续跟随。
 *  依赖内部路径 _core（同 hideNativeCursor 的 _core.coreService），升级 xterm 后复核。 */
function pinToBottom(term: Terminal) {
  const core = (term as unknown as { _core?: { scrollToBottom?: (disableSmoothScroll?: boolean) => void } })._core
  core?.scrollToBottom?.(true)
}

/** fit 之后的拉底要等 xterm 自己的 queueSync（渲染帧里才 setScrollDimensions）更新完
 *  滚动尺寸再做：同步调用会被旧尺寸 clamp 回去，反把 buffer 拽回旧位置 */
function pinToBottomAfterLayout(term: Terminal) {
  requestAnimationFrame(() => requestAnimationFrame(() => pinToBottom(term)))
}

// Fit 当前显示的终端（防抖，频繁调用时只有最后一次生效，最小化期间跳过）
const fitCurrentTerminal = debounce(() => {
  if (isMinimized || !currentDisplayTabId.value) return
  const instance = terminalInstances.get(currentDisplayTabId.value)
  if (instance) {
    requestAnimationFrame(() => {
      // fit 前贴底则 fit 后保持贴底；原本在看 scrollback 的不动
      const buf = instance.term.buffer.active
      const wasAtBottom = buf.baseY === buf.viewportY
      instance.fitAddon.fit()
      if (wasAtBottom) pinToBottomAfterLayout(instance.term)
    })
  }
}, 50)

// 按平台选择字体：等宽主字体（Cascadia Code 已打包为 webfont，全端一致命中，
// 桌面/手机符号字形统一）+ 各端系统 CJK 回退（PingFang=iOS/macOS、雅黑=Windows、
// Noto CJK=Android）。emoji 字体放在 monospace 前，确保渲染层能找到 emoji 字形
// （实际宽度由 Unicode 11 wcwidth 决定，与字体回退无关）
function pickFontFamily(): string {
  if (isMac) {
    return '"Cascadia Code", "Fira Code", "JetBrains Mono", Consolas, "PingFang SC", "Apple Color Emoji", monospace'
  }
  return '"Cascadia Code", "Fira Code", "JetBrains Mono", Consolas, "PingFang SC", "Microsoft YaHei", "Noto Sans CJK SC", "Noto Sans SC", "Segoe UI Emoji", monospace'
}

/** 手机断点字号 = 桌面设置 × 0.9（手机物理宽度小，缩小字号使每行列数接近桌面） */
function effectiveFontSize(size: number | undefined): number {
  const base = size ?? 12
  return isMobile.value ? Math.max(6, Math.round(base * 0.9)) : base
}

/**
 * 手机软键盘输入接管（差分模型正本与方案论证见 utils/ime-paste.ts）
 *
 * 发送职责矩阵（手机模式；对 textarea.value 只读不写——程序性改写 value 会
 * 与输入法内核的影子状态失同步，第 3 轮「无法删除」事故的红线）：
 * - keydown 229 → 拦断（阻断 xterm 定时差分，其 replace 算法会把全量 value
 *   当增量重发）；自己起 setTimeout(0) 差分兜底「无 input 事件」的内核形态
 * - keydown 非 229 可打印/退格 → 放行 xterm 发送（该路径可靠），记 pendingKey
 *   待差分剥离防双发（preventDefault 生效时无 input，下拍过期）
 * - keydown Enter → 放行（xterm 发 \r 并清空 value），下拍同步基线
 * - input 非组合 → 拦断，LCP/LCS 差分：纯插入发插入段（剥 pendingKey）；
 *   后缀删除发退格串（剥 pendingKey）；其余吞掉
 * - input 组合中 → 拦断，仅推进基线（组合文本由 xterm finalize 唯一发送）
 * - compositionend → 不发送、不碰 value，下拍同步基线（与 xterm finalize
 *   定时器读同一 value 快照，观察一致）
 * - blur → 下拍同步基线（xterm 清空 value 后归零）
 * 桌面模式不接管（保留显式粘贴形态拦截），行为零改动。
 */
function attachNativePasteIntercept(term: Terminal, tabId: string) {
  const el = term.element
  if (!el) return

  /** 已确认发送的 value 状态（差分基线；只随 value 变化推进，绝不写 value） */
  let baseline = ''
  let composing = false
  /** xterm keydown 已发送、待差分剥离的量（可打印字符 / '\x7f'） */
  let pendingKey = ''
  let pendingKeyTimer = 0

  const readValue = (): string => term.textarea?.value ?? ''

  /** 下拍基线同步（xterm blur/Enter 程序性清空 value 发生在事件之后） */
  const syncBaselineNextTick = () => {
    window.setTimeout(() => { baseline = readValue() }, 0)
  }

  /** 发送差分量：多行文本走 paste 归一（与桌面粘贴同路径）；纯换行直发 \r
   *  （括号包裹会让 CLI 进入粘贴态）；其余直发 PTY */
  const sendDelta = (delta: string) => {
    if (delta.includes('\n')) {
      if (delta === '\n') {
        const instance = terminalInstances.get(tabId)
        if (instance?.ptyId) ptyInput(instance.ptyId, '\r')
        return
      }
      term.paste(delta)
      // term.paste 内部程序性清空 value——同步基线
      baseline = readValue()
      return
    }
    const instance = terminalInstances.get(tabId)
    if (instance?.ptyId) ptyInput(instance.ptyId, delta)
  }

  /** 差分求值：返回应发送量（null=无需发送）。消费 pendingKey 防双发 */
  const diffDelta = (): string | null => {
    const value = readValue()
    let send: string | null
    const insert = imeAppendDelta(baseline, value)
    if (insert !== null) {
      send = pendingKey && insert.startsWith(pendingKey)
        ? insert.slice(pendingKey.length)
        : insert
    } else {
      // 后缀删除换算退格；xterm keydown(8) 已发过 \x7f 时剥离一个
      let bs = imeBackspaceDelta(baseline, value)
      if (bs !== null && pendingKey.startsWith('\x7f')) {
        bs = pendingKey.length > 1 ? bs.slice(0, -1) : ''
      }
      send = bs
    }
    baseline = value
    return send
  }

  el.addEventListener('keydown', (e: Event) => {
    if (!isMobile.value) return
    const ke = e as KeyboardEvent
    if (ke.keyCode === 229) {
      e.stopImmediatePropagation()
      // 兜底：无 input 事件的内核形态（删除只发 keydown229）——下拍差分
      window.setTimeout(() => {
        const send = diffDelta()
        if (send) sendDelta(send)
      }, 0)
      return
    }
    let pending = ''
    if (ke.key === 'Enter') {
      // xterm 发 \r 并清空 value——下拍同步基线
      syncBaselineNextTick()
    } else if (ke.key === 'Backspace') {
      pending = '\x7f'
    } else if (ke.key.length === 1 && !ke.ctrlKey && !ke.altKey && !ke.metaKey) {
      // 可打印键：xterm keydown 发送该字符（含 shift 大写走 keypress 的形态）
      pending = ke.key
    }
    if (pending) {
      pendingKey += pending
      window.clearTimeout(pendingKeyTimer)
      pendingKeyTimer = window.setTimeout(() => { pendingKey = '' }, 0)
    }
  }, true)

  el.addEventListener('compositionstart', () => {
    composing = true
  }, true)

  el.addEventListener('compositionend', () => {
    composing = false
    pendingKey = ''
    // 组合文本由 xterm finalize（内部 setTimeout(0)）唯一发送；我们与其定时器
    // 读同一 value 快照，下拍同步基线即可（iOS 等无组合期 input 的内核也在
    // 此兜底对齐）
    syncBaselineNextTick()
  }, true)

  el.addEventListener('blur', () => {
    pendingKey = ''
    syncBaselineNextTick()
  }, true)

  el.addEventListener('input', (e: Event) => {
    const ev = e as InputEvent
    if (!isMobile.value) {
      // 桌面：保留显式粘贴形态拦截（insertFromPaste 被 xterm 忽略/换行不归一）
      if (ev.isComposing) return
      if (!shouldInterceptImeInput(ev)) return
      e.preventDefault()
      e.stopImmediatePropagation()
      term.paste(ev.data ?? '')
      return
    }

    // 手机：一律接管。组合中仅推进基线（不发送——组合文本归 xterm finalize）
    e.stopImmediatePropagation()
    if (ev.isComposing || composing) {
      baseline = readValue()
      return
    }
    const send = diffDelta()
    pendingKey = ''
    if (send) sendDelta(send)
  }, true)
}

// 在 term.open(el) 之后加载 Unicode 11 + WebGL addon
//
// glyph atlas corruption(xtermjs/xterm.js#6038)已由上游修复:
// PR #6042(共享 atlas 页合并后 renderer 状态过期)+ PR #6043(atlas 页数超容量),
// 包含在 @xterm/xterm@6.1.0-beta.303 / @xterm/addon-webgl@0.20.0-beta.299。
//
// 每次切到 Tab 时主动 reload 该 Tab 的 WebGL addon(见 reloadWebgl)——保留作兜底:
// beta 线仍可能出现回归,reload 是唯一能消除已发生 corruption 的方式;
// 放在「Tab 切入」时机执行,切换动画遮盖 reload 的几十毫秒重建,用户无感。
//
// 详见 docs/webgl-corruption-fix.md
function loadRendererAddons(term: Terminal, tabId: string) {
  try {
    const unicode11 = new Unicode11Addon()
    term.loadAddon(unicode11)
    term.unicode.activeVersion = '11'
  } catch (err) {
    console.warn('[XTerm] Unicode 11 addon unavailable, fallback to default:', err)
  }

  attachNativePasteIntercept(term, tabId)
  attachWebgl(term)
}

// 跟踪每个 Terminal 的 WebGL addon 实例(用于 reload)
const webglAddons = new WeakMap<Terminal, WebglAddon>()

function attachWebgl(term: Terminal) {
  try {
    const webglAddon = new WebglAddon()
    webglAddon.onContextLoss(() => {
      try { webglAddon.dispose() } catch { /* 已 dispose */ }
      webglAddons.delete(term)
      setTimeout(() => attachWebgl(term), 0)
    })
    term.loadAddon(webglAddon)
    webglAddons.set(term, webglAddon)
  } catch (err) {
    console.warn('[XTerm] WebGL init failed, fallback to DOM renderer:', err)
  }
}

/**
 * 隐藏 xterm 原生光标。
 *
 * 为什么要隐藏：Claude CLI 的输入光标是它自己渲染的字符块，不走终端光标；
 * 原生光标在它那里纯属多余——TUI 重绘时跟着光标位置跳，表现为「随渲染
 * 点位闪烁的黑块/线条」（spinner 行更新处最明显）。
 *
 * 怎么做到：两种渲染器（DOM / WebGL）都只在 isCursorHidden 为 false 时画光标，
 * 而 CLI 会用序列把它改回去（ESC[?25h、软复位 ESC[!p）。与其过滤序列或在渲染
 * 入口反复盖回，不如让这个标志「写了也白写」：把 coreService 上的 isCursorHidden
 * 定义成 getter 恒返回 true 的访问器属性，setter 为空操作。
 *
 * setter 不能省：xterm 是 ES 模块（严格模式），对只有 getter 的属性赋值会抛
 * TypeError，且抛在它的写入循环里——write() 回调永不触发，终端输出流彻底卡死
 * （Chromium 实测：软复位一执行即卡住）。只读访问器此路不通。
 *
 * 依赖 xterm 内部路径 `term._core.coreService`（注意是 `_core`，没有 `term.core`；
 * 写错只会得到 undefined 且不报错）。coreService 在构造时就存在，不受 open()
 * 时机影响，也无需关心渲染器如何切换。allowProposedApi 已开；升级 xterm 后若
 * 光标复现先查这里。
 */
function hideNativeCursor(term: Terminal) {
  const coreService = (term as unknown as { _core?: { coreService?: object } })._core?.coreService
  if (!coreService || !('isCursorHidden' in coreService)) {
    console.warn('[XTerm] hideNativeCursor: xterm 内部结构不符，原生光标未能隐藏')
    return
  }
  Object.defineProperty(coreService, 'isCursorHidden', { get: () => true, set: () => {} })
}

/**
 * Reload Terminal 的 WebGL addon。
 * 用途:清除 glyph atlas corruption(详见 docs/webgl-corruption-fix.md)。
 *
 * 副作用:reload 时会触发 atlas page merge,可能短暂污染共享 atlas 的其他 Tab。
 * 因此只在「Tab 即将成为活跃 Tab」时调用 —— 此时其他 Tab 处于不可见状态,
 * 即使被污染用户也看不见。
 */
function reloadWebgl(term: Terminal) {
  const old = webglAddons.get(term)
  if (old) {
    try { old.dispose() } catch { /* ignore */ }
    webglAddons.delete(term)
  }
  attachWebgl(term)
}

// 统一清理 terminal
async function disposeTerminal(term: Terminal, context: string) {
  webglAddons.delete(term)
  await safeDispose(term, context)
}

// 创建新的 Terminal 实例
function createTerminal(tabId: string): Terminal {
  const term = new Terminal({
    fontFamily: pickFontFamily(),
    fontSize: effectiveFontSize(props.fontSize),
    lineHeight: 1.2,
    cursorBlink: true,
    cursorStyle: 'bar',
    theme: appStore.theme === 'dark' ? darkTheme : lightTheme,
    allowProposedApi: true,
    macOptionIsMeta: true,
    scrollback: 10000,
    // 滚动条按缓冲区切换（见下方 onBufferChange）：普通缓冲区有 scrollback 可回看，显示；
    // 全屏渲染（备用屏幕）下滚动由 Claude CLI 实现，不显示。
    // width 必须给：xterm 6 渲染滚动条时取 `scrollbar.width ?? 0`，只开 showScrollbar 宽度是 0
    scrollbar: { showScrollbar: true, width: SCROLLBAR_WIDTH },
  })
  hideNativeCursor(term)

  const fitAddon = new FitAddon()
  term.loadAddon(fitAddon)

  // 滚动条随缓冲区显隐（见 syncScrollbar）
  term.buffer.onBufferChange(() => syncScrollbar(term))

  // 手机系统软键盘的回车键文案：IME 默认显示「换行」，但 xterm 的回车实际
  // 是提交消息（\r），设为 send 避免误导（换行改走工具条「换行」按钮 = Ctrl+J）
  term.textarea?.setAttribute('enterkeyhint', 'send')

  // OSC 52 剪贴板：Claude CLI 自管选区，Cmd+C 由 CLI 发 OSC 52 序列、
  // 终端负责写入系统剪贴板——不装 addon 时复制静默失败
  loadOsc52Clipboard(term)

  // 用户输入 → 发送到对应的 PTY
  term.onData(data => {
    const instance = terminalInstances.get(tabId)
    // ptyId 为空 = spawn 失败留下的错误面板，没有底层进程可转发
    if (instance?.ptyId) {
      ptyInput(instance.ptyId, data)

      // Escape 按键：Claude 的 Stop hook 不在用户中断时触发，立即清除 working
      if (data === '\x1b') {
        const tab = sessionStore.tabs.get(tabId)
        if (tab?.working) tab.working = false
      }
    }
  })

  // 终端尺寸变化 → resize 对应的 PTY
  term.onResize(({ cols, rows }) => {
    const instance = terminalInstances.get(tabId)
    if (instance?.ptyId) {
      ptyResize(instance.ptyId, cols, rows)
    }
  })

  // 输入法候选框跟随光标：compositionstart 时把 textarea 定位到光标处一次。
  // 此回调仅做 dataset 幂等检查（挂接后零 DOM 操作），不干扰渲染管线
  term.onRender(() => attachImePositionSync(term))

  // 复制粘贴处理
  term.attachCustomKeyEventHandler((event: KeyboardEvent) => {
    if (event.type !== 'keydown') return true

    // Cmd+C (macOS) 复制选中内容
    if (event.metaKey && !event.ctrlKey && event.key === 'c') {
      const selection = term.getSelection()
      if (selection) {
        event.preventDefault()
        void platformCopyText(selection)
        return false
      }
      return true
    }

    // Ctrl+C 复制（有选中）或 SIGINT（无选中）。
    // 中文 IME 下 keydown 报 key='Process'，用 event.code 兜底（utils/ime-keys）
    if (event.ctrlKey && !event.metaKey && isKeyWithIme(event, 'KeyC', 'c') && !event.shiftKey) {
      const selection = term.getSelection()
      if (selection) {
        event.preventDefault()
        void platformCopyText(selection)
        return false
      }
      return true
    }

    // Ctrl+Shift+C 强制复制（IME 'Process' 形态由 shiftKey 与上一分支互斥区分）
    if (event.ctrlKey && event.shiftKey && isKeyWithIme(event, 'KeyC', 'C')) {
      event.preventDefault()
      const selection = term.getSelection()
      if (selection) {
        void platformCopyText(selection)
      }
      return false
    }

    // Ctrl+V / Cmd+V 粘贴（Ctrl 形态兼容 IME 'Process'；Cmd 形态 mac 输入法无此问题）
    if ((event.ctrlKey || event.metaKey) && isKeyWithIme(event, 'KeyV', 'v')) {
      event.preventDefault()
      platformReadText().then(text => {
        if (text) term.paste(text)
      }).catch(() => {})
      return false
    }

    // Shift+Enter => 插入换行（模拟 \ + Enter）
    if (event.shiftKey && event.key === 'Enter') {
      event.preventDefault()
      const instance = terminalInstances.get(tabId)
      // ptyId 为空 = 占位实例（spawn 失败/CLI 已退出），没有底层进程可转发
      if (instance?.ptyId) {
        ptyInput(instance.ptyId, '\\\r')
      }
      return false
    }

    // Undo: macOS Cmd+Z / Win+Linux Ctrl+Z → 注入 readline 原生 undo（Ctrl+_ = 0x1F）
    // 必须拦截原始字节：Win/Linux 上 \x1a 会触发 SIGTSTP 暂停 Claude 进程
    if (isUndoShortcut(event)) {
      event.preventDefault()
      const instance = terminalInstances.get(tabId)
      if (instance?.ptyId) {
        ptyInput(instance.ptyId, READLINE_UNDO)
      }
      return false
    }

    return true
  })

  return term
}

// Gesture 监听的宿主元素：onUnmounted 时模板 ref 已被 Vue 置 null，
// 必须在 onMounted 持有引用才能完成 removeEventListener
let gestureHostEl: HTMLElement | undefined

/** 软键盘唤出状态（工具条「键盘」按钮的开关反馈）：由 xterm helper textarea
 * 的 focus/blur 驱动（focusin/focusout 冒泡到容器统一监听，覆盖所有 Tab 实例） */
const softKeyboardOpen = ref(false)

function isXtermTextarea(el: EventTarget | null): boolean {
  return (el as HTMLElement | null)?.classList?.contains('xterm-helper-textarea') ?? false
}

function handleFocusIn(e: FocusEvent) {
  if (!isXtermTextarea(e.target)) return
  softKeyboardOpen.value = true
  // 每次聚焦兜底设置：软键盘回车键文案「发送」（xterm/浏览器可能重置属性）
  ;(e.target as HTMLElement).setAttribute('enterkeyhint', 'send')
}

function handleFocusOut(e: FocusEvent) {
  if (!isXtermTextarea(e.target)) return
  // focusout 先于新焦点落定：下一帧复查 activeElement（Tab 切换时新实例
  // textarea 立即聚焦，不应闪断按钮状态）
  requestAnimationFrame(() => {
    softKeyboardOpen.value = isXtermTextarea(document.activeElement)
  })
}

/** 工具条「键盘」按钮：软键盘唯一显式开关（tap 终端不自动唤出——避免阅读
 * 输出时误弹；移动端软键盘只经此用户激活态入口唤出） */
function toggleSoftKeyboard() {
  const term = currentInstance()?.term
  const ta = term?.textarea
  if (!term || !ta) return
  if (document.activeElement === ta) ta.blur()
  else {
    // 点键盘就是要输入：先把视口钉到底（等价桌面 keydown 的 scrollOnUserInput），
    // 否则看历史时弹出键盘、fit 之后输入框仍在可视区外
    pinToBottom(term)
    ta.focus()
  }
}

onMounted(async () => {
  await setupEventListeners()
  window.addEventListener('copy', handleNativeCopy)
  // capture：手势事件 bubbles=false，dispatch 在 .xterm-screen 上，仅捕获链可达容器
  gestureHostEl = containerRef.value
  gestureHostEl?.addEventListener(GESTURE_CHANGE, handleGestureChange, true)
  gestureHostEl?.addEventListener(GESTURE_TAP, handleGestureTap, true)
  // 终端上的滚轮诊断日志（只观察，不拦截）
  gestureHostEl?.addEventListener('wheel', handleAltWheel, true)
  // focusin/focusout 冒泡：容器级统一跟踪各 Tab textarea 的聚焦态
  gestureHostEl?.addEventListener('focusin', handleFocusIn)
  gestureHostEl?.addEventListener('focusout', handleFocusOut)

  // 调试角标（?vvdebug=1）：暴露当前显示实例供角标读 rows/滚动位置；常规路径不注册
  if (isVvDebugEnabled()) registerDebugTerm(() => currentInstance()?.term)

  // webfont 迟到兜底：Cascadia Code woff2 加载完成晚于 term.open 时，
  // 清掉按 fallback 字体缓存的 glyph atlas 并重新测量/重绘
  document.fonts.ready.then(() => {
    for (const instance of terminalInstances.values()) {
      try {
        instance.term.clearTextureAtlas()
        instance.term.refresh(0, instance.term.rows - 1)
      } catch { /* 实例可能已销毁 */ }
    }
    fitCurrentTerminal()
  })

  if (containerRef.value) {
    let lastContainerHeight = 0
    resizeObserver = new ResizeObserver((entries) => {
      const h = entries[0]?.contentRect.height ?? 0
      // 容器高骤降（软键盘弹出特征）：立即 fit 并钉到底，保证光标/输入行可见
      if (lastContainerHeight - h > 120) {
        const instance = terminalInstances.get(currentDisplayTabId.value)
        if (instance) {
          requestAnimationFrame(() => {
            instance.fitAddon.fit()
            pinToBottomAfterLayout(instance.term)
          })
          lastContainerHeight = h
          return
        }
      }
      lastContainerHeight = h
      fitCurrentTerminal()
    })
    resizeObserver.observe(containerRef.value)
  }

  // 监听窗口 resize → 追踪最小化状态，恢复时主动刷新（桌面专属）
  if (isTauriEnv) {
    const win = getCurrentWindow()
    unlistenWindowResized = await win.onResized(async () => {
      const minimized = await win.isMinimized()
      if (isMinimized && !minimized) {
        // 从最小化恢复 → fit + 刷新渲染 + 滚动到底部
        isMinimized = false
        const tabId = currentDisplayTabId.value
        if (tabId) {
          const instance = terminalInstances.get(tabId)
          if (instance) {
            await nextTick()
            instance.fitAddon.fit()
            instance.term.refresh(0, instance.term.rows - 1)
            instance.term.scrollToBottom()
          }
        }
      } else {
        isMinimized = minimized
      }
    })
  }

  registerTerminalCommand(sendText)

  // 浏览器远程模式：重连后（remote-connected）订阅已失效——
  // 清 attach 标记并重新 attach 当前 Tab（会话列表拉取由 App.vue 常驻处理）
  if (!isTauriEnv) {
    unlistenRemoteConn = await transport.listen('remote-connected', () => {
      attachedPtyIds.clear()
      releasingPtyIds.clear()
      focusedPtyId = null
      const tabId = currentDisplayTabId.value
      if (tabId) ensureBrowserFocus(tabId)
    })
  }
})

// 设置事件监听器
async function setupEventListeners() {
  // 文件拖放 → 将路径输入终端（桌面专属；浏览器可后续用 HTML5 drag events 补充）
  // 项目内文件转换为相对路径，便于 Claude 直接引用
  if (isTauriEnv) {
  unlistenDragDrop = await getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type === 'drop') {
      isDragOver.value = false
      const paths = event.payload.paths
      if (paths.length > 0) {
        const projectPath = sessionStore.tabs.get(currentDisplayTabId.value ?? '')?.projectPath ?? ''
        const text = paths
          .map(p => relativizePath(p, projectPath))
          .map(p => p.includes(' ') ? `"${p}"` : p)
          .join(' ')
        sendText(text)
      }
    } else if (event.payload.type === 'enter' || event.payload.type === 'over') {
      isDragOver.value = true
    } else {
      isDragOver.value = false
    }
  })
  }

  // PTY 输出 → 写入对应 Tab 的 Terminal
  unlistenPtyOutput = await onPtyOutput(({ id, data }) => {
    for (const [_tabId, instance] of terminalInstances) {
      if (instance.ptyId === id) {
        // 浏览器远程模式：移动端字体缺媒体控制符字形（⏵⏵/⏸ 渲染为 tofu），
        // 写入前兜底替换为等义通用符号；桌面端有系统字体回退，原样写入
        instance.term.write(isTauriEnv ? data : mapTerminalGlyphs(data))
        break
      }
    }
  })

  // 远程（手机）接管 → 该 Tab 显示遮罩（数据层继续写入，接管回来零缺失）
  unlistenTakenOver = await onSessionTakenOver(({ id }) => {
    const tab = sessionStore.getTabByPtyId(id)
    if (tab) tab.takenOver = true
  })

  // attach 被全局控制权拒绝（服务端 session.attach.denied）：按 reason 分支
  // （控制权被占 → Tab 级遮罩 + 接管入口；会话不存在 → 置 stopped）——
  // 不处理的话 attach 悬挂、终端白屏。同时清 attach 标记，
  // 接管后的重挂不被 attachedPtyIds 挡住
  unlistenAttachDenied = await transport.listen<{ id: string; reason: string }>(
    'session-attach-denied',
    ({ id, reason }) => {
      attachedPtyIds.delete(id)
      sessionStore.handleAttachDenied(id, reason)
    },
  )

  // 会话被剥离（宿主窗口断开，服务端 session.detached）：Tab 置 stopped，
  // 清 attach 标记——否则 Tab 永远 running、终端冻结无输出。
  // 例外：本端切 Tab/离开页面主动释放的会话仍保持订阅，不按断开处理。
  unlistenSessionDetached = await transport.listen<{ id: string }>('session-detached', ({ id }) => {
    if (releasingPtyIds.delete(id)) return
    attachedPtyIds.delete(id)
    sessionStore.handleRemoteDetached(id)
  })

  // 远程归还（手机断连/主动 detach/桌面 claim）→ 解除遮罩并触发一次 fit 恢复尺寸
  unlistenReclaimed = await onSessionReclaimed(({ id }) => {
    const tab = sessionStore.getTabByPtyId(id)
    if (tab) tab.takenOver = false
    for (const [tabId, instance] of terminalInstances) {
      if (instance.ptyId === id && tabId === currentDisplayTabId.value) {
        instance.fitAddon.fit()
        break
      }
    }
  })

  // PTY 退出 → 更新 Tab 状态（不删除 Tab）。实例降级为占位而非销毁：
  // CLI 临终输出（如未配置 Provider 的报错）留在 scrollback，销毁会让
  // 报错随 DOM 消失、终端区一片空白（Mac 新装用户白屏无提示的根因）。
  // 占位实例 ptyId 为空：输入不转发、无 attach 需求；重启由 restartTab
  // 替换实例，关闭 Tab 由 watch(tabs) 兜底回收。
  unlistenPtyExit = await onPtyExit(({ id }) => {
    for (const [tabId, instance] of terminalInstances) {
      if (instance.ptyId === id) {
        // 更新 store（Tab 保留，状态变 stopped，ptyId 清空）
        sessionStore.handlePtyExit(id)
        instance.ptyId = ''
        attachedPtyIds.delete(id)
        break
      }
    }
  })

  // PTY 启动失败 → 反哺 CLI 可用状态（统一状态源，提示条由此驱动）
  unlistenPtyError = await onPtyError(({ error, stage }) => {
    if (stage === 'detection' || stage === 'spawn' || stage === 'startup') {
      appStore.setCliFailure(error, stage)
    }
  })
}

// 监听 fontSize 变化
watch(() => props.fontSize, (newSize) => {
  if (newSize) {
    for (const instance of terminalInstances.values()) {
      instance.term.options.fontSize = effectiveFontSize(newSize)
      instance.fitAddon.fit()
    }
  }
})

/** 手机断点跨越（窗口缩放/旋转）时重算所有实例字号（×0.9 缩放） */
watch(isMobile, () => {
  for (const instance of terminalInstances.values()) {
    instance.term.options.fontSize = effectiveFontSize(props.fontSize)
    instance.fitAddon.fit()
  }
})

// 监听主题变化，更新所有终端实例
watch(() => appStore.theme, (newTheme) => {
  const themeConfig = newTheme === 'dark' ? darkTheme : lightTheme
  for (const instance of terminalInstances.values()) {
    instance.term.options.theme = themeConfig
  }
})

// Tab 被关闭时回收终端实例：正常运行由 pty-exit 事件清理，但 spawn 失败
// 留下的占位实例（ptyId 为空）没有 PTY 事件，必须靠 Tab 消失兜底回收，
// 否则错误面板会残留在容器里。监听 tabId 列表而非 size——同一 tick 内
// 「关一个 + 开一个」时 size 不变，会漏掉被关闭的 Tab。
watch(() => [...sessionStore.tabs.keys()].join('|'), () => {
  for (const [tabId, instance] of [...terminalInstances]) {
    if (sessionStore.tabs.has(tabId)) continue
    void disposeTerminal(instance.term, `tabsChange removed(tabId=${tabId})`)
    terminalInstances.delete(tabId)
    terminalEls.delete(tabId)
    if (instance.ptyId) {
      attachedPtyIds.delete(instance.ptyId)
      if (focusedPtyId === instance.ptyId) focusedPtyId = null
    }
  }
})

// 监听活跃 Tab 变化 → 切换显示
watch(() => sessionStore.activeTabId, async (newTabId, oldTabId) => {
  if (!newTabId) return

  if (newTabId === oldTabId) {
    fitCurrentTerminal()
    return
  }

  // 浏览器模式：切 Tab = 控制权转移。先释放旧焦点（保留订阅），
  // 再让新 Tab 接管；新 Tab 为 stopped 时只释放、不接管。
  // 放在 isPtyStarting 之前：新会话 spawn 期间用户切走也要归还旧会话。
  releaseBrowserFocus()

  if (isPtyStarting.value) return

  currentDisplayTabId.value = newTabId

  await nextTick()

  const existingInstance = terminalInstances.get(newTabId)

  if (existingInstance) {
    // ⚡ 切到的 Tab 主动 reload WebGL,清除可能的 atlas corruption
    // 详见 docs/webgl-corruption-fix.md
    reloadWebgl(existingInstance.term)

    const buf = existingInstance.term.buffer.active
    existingInstance.term.refresh(0, Math.max(buf.length - 1, 0))
    requestAnimationFrame(() => existingInstance.fitAddon.fit())
  } else {
    const tab = sessionStore.tabs.get(newTabId)
    if (!tab) return

    if (tab.ptyId && tab.status === 'running') {
      // PTY 在运行但没有 Terminal 实例 → 创建
      await createTerminalForTab(newTabId, tab.ptyId)
    } else if (tab.status === 'stopped') {
      // 已停止的 Tab：不自动启动，等用户操作
    }
  }

  ensureBrowserFocus(newTabId)
})

// 为已有 PTY 的 Tab 创建 Terminal 实例
async function createTerminalForTab(tabId: string, ptyId: string) {
  if (terminalInstances.has(tabId)) return

  const term = createTerminal(tabId)
  const fitAddon = new FitAddon()
  term.loadAddon(fitAddon)

  terminalInstances.set(tabId, { term: markRaw(term), fitAddon: markRaw(fitAddon), ptyId })

  const el = await waitForElement(tabId)
  if (el) {
    // display:none 时 xterm 无法获取尺寸，临时显示
    const isActive = tabId === currentDisplayTabId.value
    if (!isActive) el.style.display = 'block'

    term.open(el)
    loadRendererAddons(term, tabId)
    // 浏览器端 attach 输出流（刷新恢复/重新显示 Tab 场景；已 attach 时幂等跳过）
    ensureBrowserFocus(tabId)

    if (!isActive) {
      requestAnimationFrame(() => {
        fitAddon.fit()
        el.style.display = ''
      })
    } else {
      requestAnimationFrame(() => fitAddon.fit())
    }
  }
}

// ==================== Tab 操作（外部调用） ====================

/**
 * 启动 Tab 的 PTY
 * 由 TerminalView 调用，传入已创建好的 tabId
 */
async function startTab(tabId: string) {
  const tab = sessionStore.tabs.get(tabId)
  if (!tab) {
    logMessage('warn', `startTab: tab not found, tabId=${tabId}`)
    return
  }
  if (isPtyStarting.value) {
    logMessage('warn', `startTab: blocked by isPtyStarting, tabId=${tabId}`)
    return
  }

  // 已有运行中的 PTY
  if (tab.ptyId && tab.status === 'running') {
    if (!terminalInstances.has(tabId)) {
      await createTerminalForTab(tabId, tab.ptyId)
    }
    return
  }

  isPtyStarting.value = true

  let term: Terminal | null = null
  let fitAddon: FitAddon | null = null

  try {
    // 上次 spawn 失败留下的占位实例（ptyId 为空）仍占着 DOM：先释放，
    // 否则新 Terminal 与旧实例叠加、旧的永不回收
    const stale = terminalInstances.get(tabId)
    if (stale && !stale.ptyId) {
      await disposeTerminal(stale.term, `startTab(replace stale, tabId=${tabId})`)
      terminalInstances.delete(tabId)
      terminalEls.delete(tabId)
    }

    const args = buildClaudeArgs(tab)
    const cwd = tab.projectPath

    term = createTerminal(tabId)
    fitAddon = new FitAddon()
    term.loadAddon(fitAddon)

    // 浏览器模式：spawn 内部会 attach 新会话，必须先释放上一个焦点
    // （restartTab 同一 Tab 的旧 pty 已 kill，release 会因 activeTab 相同而跳过）
    if (!isTauriEnv) releaseBrowserFocus()

    const info = await ptySpawn({
      cwd,
      cols: 80,
      rows: 24,
      type: 'claude',
      args,
      // 浏览器远程模式：结构化启动选项（Rust 侧按同一规则拼接 CLI 参数）；
      // resumeName 带上有意义的显示名（历史会话名/prompt 名），桌面建 Tab 防编码名
      resume: tab.sessionId ?? undefined,
      // 多实例远程：随 session.create 路由到 Tab 所属实例（重启沿用原归属）
      instanceId: tab.instanceId,
      resumeName: !isPlaceholderSessionName(tab.name, tab.sessionId) ? tab.name : undefined,
      skipPermissions: appStore.claudeOptions.skipPermissions || undefined,
      customArgs: appStore.claudeOptions.customArgs || undefined,
    })

    if (info) {
      // 浏览器端 spawnSession 内部已 create+attach，记录标记防重复 attach
      attachedPtyIds.add(info.id)
      if (!isTauriEnv) focusedPtyId = info.id
      terminalInstances.set(tabId, { term: markRaw(term), fitAddon: markRaw(fitAddon), ptyId: info.id })
      sessionStore.setTabPty(tabId, info.id)
      sessionStore.setActiveTab(tabId)
      currentDisplayTabId.value = tabId
      appStore.clearCliFailure()

      const el = await waitForElement(tabId)
      if (el) {
        term.open(el)
        loadRendererAddons(term, tabId)
        requestAnimationFrame(() => fitAddon.fit())
      }

      emit('ptyStarted', tabId, info.id)
    }
  } catch (err) {
    console.error('[XTerm] startTab ERROR:', err)
    logMessage('error', `startTab failed, tabId=${tabId}: ${err}`)
    // CLI 相关失败反哺统一状态源（浏览器远程模式没有 pty-error，靠这里兜底）
    if (/claude/i.test(String(err))) appStore.setCliFailure(String(err), 'spawn')
    // spawn 失败（工作目录不存在/CLI 未检出/exec 失败）必须打开终端写入
    // 错误，否则表现为静默白屏（Mac 打开历史会话白屏的教训）
    if (term && fitAddon) await showSpawnError(tabId, term, fitAddon, err)
  } finally {
    isPtyStarting.value = false
  }
}

/**
 * 重启 Tab（停止的 Tab 恢复运行）
 */
async function restartTab(tabId: string) {
  const tab = sessionStore.tabs.get(tabId)
  if (!tab || isPtyStarting.value) return

  isPtyStarting.value = true

  let term: Terminal | null = null
  let fitAddon: FitAddon | null = null

  try {
    // 如果有旧 PTY 在运行，先 quiet kill（不广播 remote-session-closed：
    // 广播会让各端 closeTab 删 Tab，重启被误判为关闭；pty-exit 照常置 stopped
    // 保留 Tab，等下方 respawn 绑回）
    if (tab.ptyId) {
      try { await ptyKill(tab.ptyId, true) } catch {}
    }

    // 清理旧 Terminal 实例（dispose 失败不阻断重启流程，仍需清理 Map 引用）
    const oldInstance = terminalInstances.get(tabId)
    if (oldInstance) {
      await disposeTerminal(oldInstance.term, `restartTab(old term, tabId=${tabId})`)
      terminalInstances.delete(tabId)
      terminalEls.delete(tabId)
    }

    const args = buildClaudeArgs(tab)
    const cwd = tab.projectPath

    term = createTerminal(tabId)
    fitAddon = new FitAddon()
    term.loadAddon(fitAddon)

    // 浏览器模式：spawn 内部会 attach 新会话，先释放上一个焦点
    // （同一 Tab 重启时旧 pty 已 kill，release 会因 activeTab 相同而跳过）
    if (!isTauriEnv) releaseBrowserFocus()

    const info = await ptySpawn({
      cwd,
      cols: 80,
      rows: 24,
      type: 'claude',
      args,
      // 浏览器远程模式：结构化启动选项（与 buildClaudeArgs 同一规则）
      resume: tab.sessionId ?? undefined,
      // 多实例远程：随 session.create 路由到 Tab 所属实例（重启沿用原归属）
      instanceId: tab.instanceId,
      skipPermissions: appStore.claudeOptions.skipPermissions || undefined,
      customArgs: appStore.claudeOptions.customArgs || undefined,
    })

    if (info) {
      // 浏览器端 spawnSession 内部已 create+attach，记录标记防重复 attach
      attachedPtyIds.add(info.id)
      if (!isTauriEnv) focusedPtyId = info.id
      terminalInstances.set(tabId, { term: markRaw(term), fitAddon: markRaw(fitAddon), ptyId: info.id })
      sessionStore.setTabPty(tabId, info.id)
      sessionStore.setActiveTab(tabId)
      currentDisplayTabId.value = tabId
      appStore.clearCliFailure()

      const el = await waitForElement(tabId)
      if (el) {
        term.open(el)
        loadRendererAddons(term, tabId)
        requestAnimationFrame(() => fitAddon.fit())
      }

      emit('ptyStarted', tabId, info.id)
    }

    appStore.resetClaudeOptions()
  } catch (err) {
    console.error('[XTerm] restartTab ERROR:', err)
    logMessage('error', `restartTab failed, tabId=${tabId}: ${err}`)
    if (/claude/i.test(String(err))) appStore.setCliFailure(String(err), 'spawn')
    // 同 startTab：失败必须可见（写入终端），不允许静默白屏
    if (term && fitAddon) await showSpawnError(tabId, term, fitAddon, err)
  } finally {
    isPtyStarting.value = false
  }
}

/**
 * spawn 失败反馈：打开终端并写入错误（startTab/restartTab 的 catch 调用）。
 * 失败时 term 尚未 open，错误只进 console 的话终端区一片空白、无任何提示
 * （Mac 打开历史会话"白屏"的直接表象）——错误文本即 Rust spawn_pty_core
 * 的 Err 消息（如 "Working directory does not exist: ..."）
 */
async function showSpawnError(tabId: string, term: Terminal, fitAddon: FitAddon, err: unknown) {
  // wrapper 元素由 terminalInstances 驱动渲染：spawn 失败时同样要登记实例，
  // 否则 waitForElement 永远等不到元素（10s 后返回 null），终端从未 open，
  // 错误只进 console——这正是「spawn 失败 → 白屏」的成因。
  // 占位实例的 ptyId 为空：没有底层进程，不会触发 attach/输入转发。
  if (!terminalInstances.has(tabId)) {
    terminalInstances.set(tabId, { term: markRaw(term), fitAddon: markRaw(fitAddon), ptyId: '' })
  }
  // 失败 Tab 可能在启动期间未被激活（activeTab watcher 因 isPtyStarting 提前返回）。
  // 仅当它确实是当前活跃 Tab 时才切换显示，避免后台启动失败把用户视图切走
  if (sessionStore.activeTabId === tabId) currentDisplayTabId.value = tabId

  await nextTick()
  const el = await waitForElement(tabId)
  if (el && !term.element) {
    term.open(el)
    loadRendererAddons(term, tabId)
    requestAnimationFrame(() => fitAddon.fit())
  }
  term.write(`\r\n\x1b[31m[CC-Box] 启动 Claude CLI 失败: ${String(err)}\x1b[0m\r\n\r\n`)
}

/**
 * 根据 Tab 状态构建 Claude CLI 参数
 */
function buildClaudeArgs(tab: { sessionId: string | null }): string[] {
  const args: string[] = []
  const opts = appStore.claudeOptions

  // 有 sessionId → --resume；无 → 新建会话（不带 --resume）
  if (tab.sessionId) {
    args.push('--resume', tab.sessionId)
  }

  if (opts.skipPermissions) args.push('--dangerously-skip-permissions')
  if (opts.customArgs) {
    const custom = opts.customArgs.trim().split(/\s+/).filter(Boolean)
    args.push(...custom)
  }

  return args
}

/**
 * 使用启动选项创建并启动 Tab（兼容旧的 startWithOptions 入口）
 */
async function startWithOptions(cwd: string, opts: {
  resume?: string
  skipPermissions?: boolean
  customArgs?: string
}) {
  if (isPtyStarting.value) return

  const tabId = sessionStore.createTab(cwd, {
    sessionId: opts.resume || undefined,
  })

  sessionStore.setActiveTab(tabId)
  await startTab(tabId)
  appStore.resetClaudeOptions()
}

/**
 * 新建会话（无参数模式）
 */
async function startNewSession(cwd: string) {
  if (isPtyStarting.value) {
    logMessage('warn', `startNewSession: blocked by isPtyStarting, cwd=${cwd}`)
    return
  }

  const tabId = sessionStore.createTab(cwd)
  sessionStore.setActiveTab(tabId)
  await startTab(tabId)
  appStore.resetClaudeOptions()
}

// 清理所有 PTY
async function cleanup() {
  for (const [tabId, instance] of terminalInstances.entries()) {
    await disposeTerminal(instance.term, `cleanup(tabId=${tabId})`)
  }
  terminalInstances.clear()
  terminalEls.clear()
  await sessionStore.cleanupAll()
}

// 向活跃终端发送文字。移动端一律不聚焦：软键盘只由工具条「键盘」按钮唤出
// （gesturetap 兜底），侧边栏插入/工具条按键/拖放等程序化路径聚焦会突然弹出
// 键盘打断操作；桌面无软键盘问题，保持聚焦（接管/插入后键盘输入立即可用）

function sendText(text: string, focusAfter = true) {
  const tabId = currentDisplayTabId.value
  if (!tabId) return
  const instance = terminalInstances.get(tabId)
  if (instance?.ptyId) {
    ptyInput(instance.ptyId, text)
    if (focusAfter && !isMobile.value) instance.term.focus()
  }
}

/** 输入中转框上屏：走 term.paste（括号粘贴 + 换行归一，多行不逐行执行），
 *  不触碰 helper textarea（与手机差分模型无冲突）；onData → ptyInput 双端自动路由 */
function pasteText(text: string) {
  const tabId = currentDisplayTabId.value
  if (!tabId) return
  const instance = terminalInstances.get(tabId)
  if (instance?.ptyId) instance.term.paste(text)
}

// 浏览器远程模式：释放当前焦点会话的控制权，但保留输出订阅。
// detach 让服务端把 active 归还桌面（桌面清遮罩），立即 subscribe 保持后台
// Tab 继续收输出、重新接管时无需回放 tail。切 Tab 与离开终端页共用。
function releaseBrowserFocus(force = false, keepSubscription = true) {
  if (isTauriEnv) return
  const ptyId = focusedPtyId
  if (!ptyId) return
  // 已切回同一个会话（典型：startTab 先 setActiveTab 后设置 ptyId）时不要误释放；
  // 离开终端页（unmount）必须强制归还，此时 activeTab 仍指向该会话
  const activeTab = sessionStore.activeTabId
    ? sessionStore.tabs.get(sessionStore.activeTabId)
    : null
  if (!force && activeTab?.ptyId === ptyId) return
  focusedPtyId = null
  if (!attachedPtyIds.has(ptyId)) return
  releasingPtyIds.add(ptyId)
  transport.sendClient({ type: 'session.detach', id: ptyId })
  // 切 Tab：订阅保留让后台 Tab 输出不断档，重新 attach 时跳过 tail 防重复；
  // 离开终端页则无需后台输出，不重新订阅
  if (keepSubscription) transport.sendClient({ type: 'session.subscribe', id: ptyId })
}

// 浏览器远程模式：让当前显示的 Tab 成为本连接唯一焦点（attach = 抢占 + 订阅）。
// 已订阅 → claim 重 attach（跳过 tail 防重复）；未订阅 → 正常 attach 拿快照。
// 桌面 Tauri 模式 PTY 输出全局广播，无需 attach。
function ensureBrowserFocus(tabId: string) {
  if (isTauriEnv) return
  if (tabId !== currentDisplayTabId.value) return
  const tab = sessionStore.tabs.get(tabId)
  if (!tab?.ptyId || tab.status !== 'running') return
  const instance = terminalInstances.get(tabId)
  if (!instance) return
  const ptyId = tab.ptyId
  if (focusedPtyId === ptyId && attachedPtyIds.has(ptyId)) return
  if (attachedPtyIds.has(ptyId)) {
    // 已有实时订阅：只转移 active，跳过 attached 的 tail 快照
    void ptyClaim(ptyId, instance.term.cols, instance.term.rows)
  } else {
    attachedPtyIds.add(ptyId)
    transport.sendClient({
      type: 'session.attach',
      id: ptyId,
      cols: instance.term.cols,
      rows: instance.term.rows,
    })
  }
  focusedPtyId = ptyId
  // 切到该 Tab 即接管：清掉可能残留的他人持有遮罩
  tab.takenOver = false
}

// 浏览器远程模式：拉取服务端运行中的会话列表 → 重建 Tabs（刷新/新设备后的
// 恢复入口；用户点击 Tab 时 attach 接管，不自动抢当前控制权）
function refreshRemoteSessions() {
  if (isTauriEnv) return
  transport.sendClient({ type: 'sessions.list' })
}

// 当前显示终端实例（触摸/选择/键盘的统一取用）
function currentInstance() {
  const tabId = currentDisplayTabId.value
  return tabId ? terminalInstances.get(tabId) : undefined
}

// ===== 快照抓取（手机复制部分内容）=====
// 抓取当前 buffer 全量（scrollback + viewport）供复制阅读器反渲染展示；
// 终端不暂停，快照为静态视图，退出阅读器后重进可重抓最新

/** 快照行数上限：超出截头部（保留最新），防超大 scrollback 拖垮 DOM */
const MAX_SNAPSHOT_LINES = 5000

function captureSnapshot(): SnapshotData {
  const instance = currentInstance()
  if (!instance) return { lines: [], wrapped: [], cols: 80, truncated: false }
  const buf = instance.term.buffer.active
  const total = buf.length
  if (total === 0) return { lines: [], wrapped: [], cols: instance.term.cols, truncated: false }
  const start = Math.max(0, total - MAX_SNAPSHOT_LINES)
  const lines: string[] = []
  const wrapped: boolean[] = []
  for (let i = start; i < total; i++) {
    const line = buf.getLine(i)
    // trimRight：剥离行尾渲染填充空格（跨行拼接质量由 reflowSnapshot 保证）
    lines.push(line?.translateToString(true) ?? '')
    wrapped.push(line?.isWrapped ?? false)
  }
  return { lines, wrapped, cols: instance.term.cols, truncated: start > 0 }
}

// ===== 触摸：滚动交给 xterm 6 内置 Gesture 系统 =====
// 旧的 capture stopPropagation 自管层已删——它阻断了 Gesture 的 document 级
// touch 监听，且在 iOS 上因首个 touchmove（10px 阈值前）未 preventDefault 被
// WebKit 手势接管发 touchcancel，导致 iPhone 完全无法滚动；整行步进合成 wheel
// 也无跟手性与惯性。xterm 6 Gesture 自带：像素跟手滚动 + 惯性衰减，且按
// mouse-reporting→滚轮序列 / 有 scrollback→viewport 滚动 / 否则→方向键三通道
// 分发。GUI 侧只补两件 Gesture 不管的事：
// ① 滚动手势收起已弹出的软键盘；② tap 兜底聚焦（Gesture 对触点在
// .xterm-screen 内的 touchstart preventDefault，合成 mousedown 被杀，而 xterm
// lib 内无 TAP 消费者，不兜底则软键盘无法弹出）。
//
// 手势事件 dispatch 在 .xterm-screen 上且 bubbles=false，但容器是祖先，
// capture 监听可达，一份监听覆盖所有 tab 实例。
const GESTURE_CHANGE = '-xterm-gesturechange'
const GESTURE_TAP = '-xterm-gesturetap'

/** 手机滚动手感系数：Claude Code 的 CLAUDE_CODE_SCROLL_SPEED 会放大滚轮/
 *  方向键每步行数（实测约 5x）。xterm 把手指位移按 cellHeight 合成该通道，
 *  手机端除以 2 后约 2.5 行/行，接近用户期望的 2x。仅作用于滚轮/方向键
 *  通道；normal scrollback 是像素 1:1 直滚，不缩放。 */
const TOUCH_SCROLL_DIVISOR = 2

function shouldScaleTouchScroll(term: Terminal | undefined): boolean {
  if (!term) return false
  return term.buffer.active.type !== 'normal'
    || term.element?.classList.contains('enable-mouse-events') === true
}

// 惯性事件坐标修复：xterm 6 beta 的 _inertia（抬手惯性）派发的 CHANGE 不带
// clientX/clientY，mouse reporting 下 getMouseReportCoords 用缺失坐标换算出 NaN，
// 编码出 "aN;NaNM" 垃圾序列（加速滑动抬起后必现）。capture 链上先于 xterm 处理，
// 用手指抬起前最后一次有效坐标补齐
let lastGestureX = 0
let lastGestureY = 0

/** 滚动手势收起已弹出的软键盘（沿用旧版 10px 阈值语义，防 tap 抖动误收） */
function handleGestureChange(e: Event) {
  const ev = e as Event & { clientX?: number; clientY?: number; pageX?: number; pageY?: number }
  if (Number.isFinite(ev.clientX) && Number.isFinite(ev.clientY)) {
    lastGestureX = ev.clientX!
    lastGestureY = ev.clientY!
  } else {
    // 事件坐标是原型只读 getter，须以实例属性覆盖（直接赋值在 strict mode 下无效）
    Object.defineProperty(ev, 'clientX', { value: lastGestureX })
    Object.defineProperty(ev, 'clientY', { value: lastGestureY })
    Object.defineProperty(ev, 'pageX', { value: lastGestureX })
    Object.defineProperty(ev, 'pageY', { value: lastGestureY })
  }

  if (!isMobile.value) return
  const term = currentInstance()?.term
  const dy = (ev as Event & { translationY?: number }).translationY ?? 0
  if (shouldScaleTouchScroll(term)) {
    // 必须在 xterm 的 target 监听器之前改（本监听挂在祖先 capture 上）。
    // 事件属性是普通可写属性；只读实现下静默放弃，不影响功能。
    try {
      ;(ev as Event & { translationY?: number }).translationY = dy / TOUCH_SCROLL_DIVISOR
    } catch { /* 只读事件 */ }
  }
  if (Math.abs(dy) < 10) return
  const ta = term?.textarea
  if (ta && document.activeElement === ta) ta.blur()
}

/** tap 处理：不再自动聚焦唤出软键盘（用户反馈：点击终端非输入区阅读输出时
 *  误弹键盘打扰；唤出唯一入口 = 工具条「键盘」按钮，toggleSoftKeyboard）。
 *  仅保留 mouse reporting 合成：Gesture preventDefault touchstart 杀死合成
 *  mousedown，而 xterm 鼠标上报（SGR → onData → CLI）只挂在这些事件上——
 *  不合成则手机 tap（点击切光标等）到不了 CLI。 */
function handleGestureTap(e: Event) {
  if (!isMobile.value) return
  const instance = currentInstance()
  if (!instance) return
  forwardTapAsMouseEvents(instance.term, e)
}

/**
 * tap → 合成鼠标事件：Gesture 对触点在 .xterm-screen 内的 touchstart
 * preventDefault，浏览器合成的 mousedown/mouseup 被杀，而 xterm 的鼠标
 * 上报（SGR 序列 → onData → ptyInput → CLI）只挂在这些事件上——手机端
 * 点击（如切换光标位置）到不了 Claude CLI。按 TAP 坐标合成一对事件派发
 * 到 term.element：mousedown 内部会发 DOWN 序列并把 mouseup listener 注册
 * 到 document，bubbles 的 mouseup 冒泡触发 UP 序列并自动清理。
 * gate：仅在 CLI 开启 mouse reporting（enable-mouse-events class，由
 * MouseService 按协议自动维护）时合成；未开启时点击维持原语义（聚焦 +
 * 复制走快照阅读器），且此时 SelectionService 未被 disable，不触碰拖选。
 */
function forwardTapAsMouseEvents(term: Terminal, e: Event) {
  const el = term.element
  if (!el || !el.classList.contains('enable-mouse-events')) return
  const ev = e as Event & { pageX?: number; pageY?: number; tapCount?: number }
  const init = buildTapMouseInit(ev.pageX, ev.pageY, ev.tapCount, window.scrollX, window.scrollY)
  if (!init) return
  // xterm 内部 _handleMouseDown 会无条件 textarea.focus()（点击=聚焦语义）：
  // 合成事件会被它当作真实点击 → 弹软键盘。dispatch 期间临时屏蔽 focus，
  // 软键盘只由工具条「键盘」图标开关控制
  const ta = term.textarea
  const originalFocus = ta?.focus
  if (ta) ta.focus = () => {}
  try {
    el.dispatchEvent(new MouseEvent('mousedown', { ...init, buttons: 1 }))
    el.dispatchEvent(new MouseEvent('mouseup', { ...init, buttons: 0 }))
  } finally {
    if (ta && originalFocus) ta.focus = originalFocus
  }
}

// ===== 终端上的滚轮：诊断日志 =====
// 终端状态（缓冲区类型 / 是否鼠标上报模式 / 滚动条元素）变化后的第一次滚轮写一条日志，
// 用来判断滚轮事件有没有到达这里、终端处在什么状态（排障用，见 docs/terminal-integration.md
// 「ConPTY」）。系统自带 ConPTY 过旧的机器上鼠标上报、备用屏幕切换传不到 xterm；
// 根治办法是安装包随带新版 ConPTY，不在这里做接管
let wheelStateLogged = ''

function handleAltWheel(e: WheelEvent) {
  const term = currentInstance()?.term
  // 只看落在终端上的滚轮（阅读器等其他覆盖层不算）
  if (!term || e.deltaY === 0 || e.shiftKey || !term.element?.contains(e.target as Node)) return
  const mouse = term.element?.classList.contains('enable-mouse-events') === true
  const state = `buffer=${term.buffer.active.type} mouse=${mouse ? 'on' : 'off'} scrollbar=${document.querySelectorAll('.xterm .xterm-scrollbar').length}`
  if (state === wheelStateLogged) return
  wheelStateLogged = state
  void logMessage('info', `wheel: ${state} deltaMode=${e.deltaMode} deltaY=${e.deltaY} platform=${navigator.platform}`)
}

// 兼容：重启当前活跃 Tab
async function restartCurrentPty() {
  if (sessionStore.activeTabId) {
    await restartTab(sessionStore.activeTabId)
  }
}

onUnmounted(() => {
  // 浏览器模式离开终端页：归还控制权（此时 activeTab 仍指向该会话，需强制；
  // 无后台 Tab 需要输出，不再重新订阅）
  releaseBrowserFocus(true, false)
  fitCurrentTerminal.cancel()
  resizeObserver?.disconnect()
  window.removeEventListener('copy', handleNativeCopy)
  gestureHostEl?.removeEventListener(GESTURE_CHANGE, handleGestureChange, true)
  gestureHostEl?.removeEventListener(GESTURE_TAP, handleGestureTap, true)
  gestureHostEl?.removeEventListener('wheel', handleAltWheel, true)
  gestureHostEl?.removeEventListener('focusin', handleFocusIn)
  gestureHostEl?.removeEventListener('focusout', handleFocusOut)
  gestureHostEl = undefined
  unlistenPtyOutput?.()
  unlistenPtyExit?.()
  unlistenPtyError?.()
  unlistenTakenOver?.()
  unlistenReclaimed?.()
  unlistenAttachDenied?.()
  unlistenSessionDetached?.()
  unlistenDragDrop?.()
  unlistenWindowResized?.()
  unlistenRemoteConn?.()
  for (const [tabId, instance] of terminalInstances.entries()) {
    void disposeTerminal(instance.term, `onUnmounted(tabId=${tabId})`)
  }
})

/** 桌面端接管被远程持有的终端 */
async function handleClaim(tabId: string) {
  const instance = terminalInstances.get(tabId)
  if (instance?.ptyId) {
    // 浏览器端 claim = 重新 attach（sessionClaim），记录标记防重复；
    // 传当前实际尺寸（attach 会 resize PTY，默认值会把终端打回 80×24）
    attachedPtyIds.add(instance.ptyId)
    await ptyClaim(instance.ptyId, instance.term.cols, instance.term.rows)
    // claim 后 Rust 会 emit session-reclaimed 解除遮罩；主动 fit 恢复尺寸。
    // 接管者自身的遮罩没有对应的解除事件（taken-over 只发给被抢方），本地解除
    const tab = sessionStore.getTabByPtyId(instance.ptyId)
    if (tab) tab.takenOver = false
    if (!isTauriEnv) focusedPtyId = instance.ptyId
    instance.fitAddon.fit()
    // 移动端不聚焦：接管是点按钮触发的，聚焦会突然弹出软键盘（键盘只由工具条「键盘」按钮唤出）
    if (!isMobile.value) instance.term.focus()
  }
}

function isTabTakenOver(tabId: string): boolean {
  return sessionStore.tabs.get(tabId)?.takenOver ?? false
}

defineExpose({
  startTab,
  restartTab,
  startWithOptions,
  startNewSession,
  restartCurrentPty,
  cleanup,
  sendText,
  pasteText,
  fitCurrentTerminal,
  refreshRemoteSessions,
  captureSnapshot,
  /** 软键盘开关状态与切换（手机工具条「键盘」按钮） */
  softKeyboardOpen,
  toggleSoftKeyboard,
})
</script>

<style scoped>
.xterm-container {
  width: 100%;
  height: 100%;
  box-sizing: border-box;
  background: var(--terminal-bg);
  border-radius: 8px;
  position: relative;
  overflow: hidden;
  transition: box-shadow 0.15s ease;
}

/* 远程（手机）接管遮罩 */
.taken-over-overlay {
  position: absolute;
  inset: 0;
  z-index: 10;
  background: var(--bg-primary);
  display: flex;
  align-items: center;
  justify-content: center;
}

.taken-over-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 28px 32px;
}

.taken-over-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}

.taken-over-hint {
  font-size: 12px;
  color: var(--text-tertiary);
}

.taken-over-btn {
  margin-top: 6px;
  padding: 8px 18px;
  border: none;
  border-radius: 6px;
  background: var(--accent-color);
  color: #fff;
  font-size: 13px;
  cursor: pointer;
}

.taken-over-btn:hover {
  opacity: 0.9;
}

.xterm-container.drag-over {
  box-shadow: inset 0 0 0 2px var(--accent-gold);
}

/* 左右留白用 left/right 定位而非 padding：FitAddon 量的是本元素
   getComputedStyle().width（border-box 语义含 padding），padding 会让
   cols 按含留白的宽度计算 → 终端网格比可视区宽，右侧内容被裁 */
.terminal-wrapper {
  position: absolute;
  top: 0;
  left: 12px;
  right: 12px;
  height: 100%;
  box-sizing: border-box;
  display: none;
}

.terminal-wrapper.active {
  display: block;
}

.terminal-wrapper :deep(.xterm) {
  height: 100%;
}

/* 滚动条显隐见 syncScrollbar。滚动条显示时容器贴到右边缘：右侧的 12px 留白由滚动条
   （14px）充当，否则滚动条和窗口边缘之间有一条空隙；隐藏（全屏渲染）时恢复留白 */
.terminal-wrapper.has-scrollbar {
  right: 0;
}

/* 覆盖 xterm.css 的 .xterm:not(.allow-transparency) .xterm-viewport { background-color: #000 }：
   行高不整除的底部缝隙会露出该背景，改用主题终端背景色（--term-bg 由根元素注入） */
.terminal-wrapper :deep(.xterm-viewport) {
  background-color: var(--term-bg, transparent) !important;
}
</style>
