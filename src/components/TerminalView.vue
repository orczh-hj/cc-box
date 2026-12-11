<template>
  <div class="terminal-view" :class="{ 'kb-mode': kbMode }" data-terminal-view>
    <!-- 图标栏（常驻） -->
    <IconBar
      :active-panel="sidebarStore.activePanel"
      @toggle="handleTogglePanel"
      @toggle-settings="sidebarStore.toggleSettings()"
      @open-folder="handleOpenFolder"
      @open-remote="openRemotePanel()"
    />

    <!-- 侧边栏 + 终端 -->
    <SidebarPanel
      :visible="sidebarStore.panelVisible"
      :active-panel="sidebarStore.activePanel"
      @close="sidebarStore.closePanel"
      @switch-session="handleSwitchSession"
      @rename-session="handleRenameSession"
      @restart-session="handleRestartSession"
      @new-session="handleNewSession"
      @resume-session="handleResumeSession"
      @close-tab="handleCloseTab"
      @close-all-tabs="handleCloseAllTabs"
      @close-other-tabs="handleCloseOtherTabs"
    />

    <!-- 主内容区 -->
    <div class="main-content">
      <TerminalHeader
        @back="handleBack"
        @reader="toggleReader"
        :reader-open="readerOpen"
      />
      <!-- CLI 不可用状态条：检查失败或 spawn 失败统一在此展示与重试 -->
      <div v-if="cliHealthBar" class="cli-health-bar">
        <span class="cli-health-text">{{ cliHealthText }}</span>
        <button class="cli-health-btn" @click="handleRetryChecks">{{ t('retry') }}</button>
      </div>
      <div class="terminal-container">
        <!-- 空状态提示：没有任何 session -->
        <div v-if="showEmptyState" class="empty-state-overlay">
          <div class="empty-state-content">
            <template v-if="showLaunchWindow">
              <p class="empty-state-text">{{ t('noWindowsHint') }}</p>
              <button class="empty-state-btn" :disabled="launching" @click="handleLaunchWindow">
                <img src="@/assets/icons/plus.svg" alt="New window" />
                {{ launching ? t('launchingWindow') : t('launchWindow') }}
              </button>
            </template>
            <template v-else>
              <p class="empty-state-text">{{ t('startNewSession') }}</p>
              <button class="empty-state-btn" @click="handleNewSession">
                <img src="@/assets/icons/plus.svg" alt="New" />
                {{ t('newSession') }}
              </button>
            </template>
          </div>
        </div>
        <!-- 终端舞台：终端和阅读器共用同一个框，阅读器打开时盖在终端上（终端照常接收输出） -->
        <div class="terminal-stage">
          <XTermTerminal
            ref="terminalRef"
            :font-size="appStore.fontSize"
            @pty-started="handlePtyStarted"
          />
          <!-- 阅读器模式：transcript 按 Claude Code 终端的方式渲染（表格 / 公式），
               系统原生长按选择复制；打开期间自动跟随会话文件（见 pollCopyFollow） -->
          <TerminalCopyReader
            v-if="readerOpen"
            :messages="copyMessages"
            :has-more="copyHasMore"
            :loading="copyLoading"
            :cwd="copyCwd ?? undefined"
            :font-size="appStore.fontSize"
            :model="readerModel || undefined"
            :effort="readerEffort || undefined"
            :working="readerWorking"
            @load-more="loadMoreCopy"
          />
        </div>
        <!-- 快捷键工具条（仅手机：窄屏触屏）：键盘面板唯一入口；
             桌面鼠标设备窗口再窄也不渲染 -->
        <QuickKeyBar
          v-if="isMobile"
          :keyboard-open="kbMode"
          @input="showInputBox = true"
          @toggle-keyboard="toggleKeyboardPanel"
          @send="handleQuickKey"
        />
        <!-- 键盘面板（三模式：原生键盘 / 快捷键 / 电脑键盘）；快捷键 tab 首组
             「CC-Box」（新建/重启会话、切换标签）走应用动作不经 PTY -->
        <KeyboardPanel
          v-if="isMobile && kbMode"
          :active-tab="kbTab"
          :platform="targetPlatform"
          @update:active-tab="kbTab = $event"
          @send="handleQuickKey"
          @action="handleBoxAction"
          @close="toggleKeyboardPanel"
        />
        <!-- 输入中转框（手机补充输入）：系统原生粘贴/复制 + 上屏进终端行 -->
        <TerminalInputBox
          v-if="showInputBox"
          :visible="true"
          v-model:draft="inputBoxDraft"
          @commit="handleInputCommit"
          @close="showInputBox = false"
        />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch, nextTick, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAppStore } from '@/stores/app'
import { useSessionStore, type TerminalTab } from '@/stores/session'
import { useInstancePicker, NEW_INSTANCE } from '@/composables/useInstancePicker'
import { useSidebarStore, type SidebarPanelType } from '@/stores/sidebar'
import { useConfigStore } from '@/stores/config'
import { openInFileManager, logMessage, onRemoteSessionCreated, onRemoteSessionClosed, onSessionRenamed, renameSession, spawnNewInstance, updateMemberWindowTitle, getModelEffort, getSessionFileStamp, getSessionMessages } from '@/api/tauri'
import { sendTerminalCommand } from '@/composables/useTerminalCommand'
import { useWindowAttention } from '@/composables/useWindowAttention'
import { useStatusMonitor } from '@/composables/useStatusMonitor'
import { useToast } from '@/composables/useToast'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { isTauriEnv } from '@/api/platform'
import { remoteTransport } from '@/api/remote-transport'
import { shouldOfferLaunchWindow, waitForNewInstance } from '@/utils/remoteWindows'
import TerminalHeader from './TerminalHeader.vue'
import XTermTerminal from './XTermTerminal.vue'
import IconBar from './IconBar.vue'
import QuickKeyBar from './QuickKeyBar.vue'
import KeyboardPanel, { type KeyboardTab } from './KeyboardPanel.vue'
import TerminalCopyReader from './TerminalCopyReader.vue'
import TerminalInputBox from './TerminalInputBox.vue'
import SidebarPanel from './sidebar/SidebarPanel.vue'
import { useIsMobile } from '@/composables/useMediaQuery'
import { useRemotePanel } from '@/composables/useRemotePanel'
import { switchTab } from '@/composables/useAppShortcuts'
import type { BoxAction } from '@/config/claude-shortcuts'
import type { ModelEffort, SessionFileStamp, TranscriptMessage } from '@/types'
import { checkCodeText } from '@/utils/check-i18n'

const emit = defineEmits<{
  back: []
  /** 打开项目（远程承接会话时窗口停在项目页/其他项目 → 切到该会话项目） */
  selectProject: [path: string]
}>()

const props = defineProps<{
  visible?: boolean
}>()

const appStore = useAppStore()
const { open: openRemotePanel } = useRemotePanel()

// 远程新建会话监听清理函数
let unlistenRemoteCreated: (() => void) | null = null
// 远程关闭会话监听清理函数
let unlistenRemoteClosed: (() => void) | null = null
// 会话重命名同步监听清理函数
let unlistenSessionRenamed: (() => void) | null = null
const sessionStore = useSessionStore()
const { pick } = useInstancePicker()

/**
 * 选目标实例（三处新建/恢复入口共用）：
 * - 选「＋ 新建窗口」：拉起窗口并等待其上线，返回新实例 id
 * - 取消（多实例弹窗）：返回 undefined，调用方中止
 * - 其余：返回实例 id（单实例/桌面无感，可能为 null = 默认路由）
 *
 * 零窗口（known 为空）时 pick 直接 resolve undefined 也按取消中止——
 * 原实现继续走默认路由，但无成员时 session.create 必然 NoInstance 失败，
 * 中止更合理；新建入口已由 showLaunchWindow 分支先行拦截转拉起窗口。
 */
async function pickTargetInstance(): Promise<string | null | undefined> {
  const known = sessionStore.knownInstances
  // 零窗口（远程、名单已知）：不弹选择器，直接拉起新窗口——点会话/新建
  // 不该被「没有窗口」挡住，窗口自动创建后目标路由过去
  if (!isTauriEnv && sessionStore.remoteInstancesKnown && known.length === 0) {
    return spawnAndAwaitWindow()
  }
  const inst = await pick(known)
  if (inst === NEW_INSTANCE) {
    return spawnAndAwaitWindow()
  }
  if (inst === undefined && known.length > 1) return undefined // 取消
  return inst ?? null
}

/** 拉起新窗口并等待其上线（选「＋ 新建窗口」/ 零窗口自动建窗共用） */
async function spawnAndAwaitWindow(): Promise<string | undefined> {
  const knownIds = new Set(sessionStore.remoteInstances.map((i) => i.id))
  try {
    await spawnNewInstance()
  } catch (err) {
    toast.error(t('launchWindowFailed', { error: String(err) }))
    return undefined
  }
  const newId = await waitForNewInstance(knownIds)
  if (!newId) {
    toast.error(t('waitNewInstanceTimeout'))
    return undefined
  }
  return newId
}
const toast = useToast()
const sidebarStore = useSidebarStore()
const configStore = useConfigStore()
const terminalRef = ref()

const isMobile = useIsMobile()

// 阅读器模式（false = 显示终端；v-if 挂载即新实例，不常驻 DOM）
const readerOpen = ref(false)
/** transcript 最近的消息（null = 还没有可渲染的消息）；向上翻页时在前面追加 */
const copyMessages = ref<TranscriptMessage[] | null>(null)
/** 更早的消息是否还有、是否正在加载 */
const copyHasMore = ref(false)
const copyLoading = ref(false)
/** 翻页请求的目标会话（打开阅读器时的 Tab） */
let copyTarget: { projectPath: string; sessionId: string } | null = null

/** 每页的消息条数 */
const COPY_MESSAGE_LIMIT = 100

/** 快捷键工具条：直发控制序列到当前显示终端（移动端不聚焦由 sendText
 *  内部 isMobile 守卫处理——点按键不召唤软键盘；桌面回焦让键盘输入立即可用） */
function handleQuickKey(bytes: string) {
  terminalRef.value?.sendText(bytes)
}

/** 键盘面板「CC-Box」组：与桌面 Alt+* 走同一处理函数（桌面经 useAppShortcuts
 *  → window 事件 → 下列 handler；手机无物理键盘，面板是唯一入口） */
function handleBoxAction(action: BoxAction) {
  switch (action) {
    case 'newSession':
      void handleNewSession()
      break
    case 'restartSession':
      handleRestartSession()
      break
    case 'prevTab':
      switchTab('prev')
      break
    case 'nextTab':
      switchTab('next')
      break
  }
}

/** 键盘模式开关（唯一键盘入口）：打开即进入「原生键盘」——直接唤出系统
 *  软键盘，顶部常驻三类型切换条（向日葵/ToDesk 同款交互）；切到快捷键/
 *  电脑键盘时收起软键盘并展开对应面板，切回原生键盘反之。
 *  打开时刷新目标电脑平台（hello.ok 可能晚于首帧到达） */
const kbMode = ref(false)
const kbTab = ref<KeyboardTab>('native')
const targetPlatform = ref<string | null>(null)

function refreshTargetPlatform() {
  targetPlatform.value = remoteTransport.remotePlatform
}

/** 按 tab 同步系统软键盘：原生键盘开、其余模式关（面板与软键盘互斥，
 *  避免双重挤压视口） */
function syncSoftKeyboardForTab(tab: KeyboardTab) {
  const open = terminalRef.value?.softKeyboardOpen ?? false
  if (tab === 'native' && !open) terminalRef.value?.toggleSoftKeyboard()
  else if (tab !== 'native' && open) terminalRef.value?.toggleSoftKeyboard()
}

function toggleKeyboardPanel() {
  kbMode.value = !kbMode.value
  if (kbMode.value) {
    kbTab.value = 'native' // 每次打开都默认原生键盘
    refreshTargetPlatform()
    syncSoftKeyboardForTab('native')
  } else if (terminalRef.value?.softKeyboardOpen) {
    terminalRef.value.toggleSoftKeyboard()
  }
}

watch(kbTab, (tab) => syncSoftKeyboardForTab(tab))

/** 阅读器开关（终端右上角按钮，同一个按钮切过去、切回来）：打开 = 盖在终端上显示
 *  当前 Tab 的 transcript 并开始跟随；关闭 = 停止跟随。拿不到 sessionId / 文件不存在 /
 *  请求失败 → 阅读器先空着，等会话有消息落盘后自动出现 */
/** 打开序号：每次打开/关闭递增。请求在途时阅读器可能已被关闭或换 Tab 重开，
 *  返回后序号对不上就丢弃，不让旧会话的结果混进新打开的阅读器 */
let copySeq = 0

function toggleReader() {
  if (readerOpen.value) {
    closeReader()
    return
  }
  readerOpen.value = true
  loadReaderFor(sessionStore.tabs.get(sessionStore.activeTabId ?? ''))
}

/** 阅读器显示某个 Tab 的会话：取最近消息并开始跟随。拿不到 sessionId / 文件不存在 /
 *  请求失败 → 阅读器先空着（欢迎占位），等会话有消息落盘后自动出现。
 *  打开时和切换 Tab 时各调一次 */
function loadReaderFor(tab: TerminalTab | undefined) {
  const seq = ++copySeq
  copyMessages.value = null
  copyHasMore.value = false
  copyLoading.value = false
  copyPaged = false
  copyTarget = tab?.sessionId ? { projectPath: tab.projectPath, sessionId: tab.sessionId } : null
  copyCwd.value = tab?.projectPath ?? null
  copyTabId = sessionStore.activeTabId ?? null
  readerTab.value = tab
  readerSettings.value = null
  // 设置里的模型 / effort（欢迎卡片用）；旧桌面端没有这个命令，拿不到就不显示
  if (tab?.projectPath) {
    void getModelEffort(tab.projectPath)
      .then(v => { if (seq === copySeq) readerSettings.value = v })
      .catch(() => {})
  }
  // 跟随轮询必须无条件启动：恢复 / 新建会话时会话 id 要等 hook 上报（比终端晚一两秒），
  // 这期间打开的阅读器先显示欢迎卡片，轮询发现 id 到了再加载
  startCopyFollow()
  if (!tab?.sessionId) return
  void (async () => {
    try {
      const page = await withTimeout(getSessionMessages(tab.projectPath, tab.sessionId, COPY_MESSAGE_LIMIT), 3000)
      if (seq !== copySeq) return
      copyMessages.value = page?.messages.length ? page.messages : null
      copyHasMore.value = page?.hasMore ?? false
    } catch {
      // 阅读器先空着；跟随轮询会在文件变化后重取
    }
  })()
}

// 阅读器开着时切换 Tab：内容跟着换成新 Tab 的会话（不停留在上一个会话上）
watch(() => sessionStore.activeTabId, id => {
  if (readerOpen.value && id !== copyTabId) loadReaderFor(sessionStore.tabs.get(id ?? ''))
})

function closeReader() {
  copySeq++
  stopCopyFollow()
  readerOpen.value = false
  copyMessages.value = null
  copyTarget = null
}

/** 自动跟随：阅读器打开期间定时比对会话文件的大小与修改时间（只 stat，不读内容），
 *  变了才重新取消息。hook 事件覆盖不了纯文本回复（中间没有工具调用），所以用轮询；
 *  桌面与手机端走同一条读命令，不需要新增事件 */
/** 阅读器里已经翻出过更早的消息（跟随轮询据此只接末尾，不重取尾部窗口） */
let copyPaged = false
const COPY_POLL_MS = 500
let copyPollTimer: number | null = null
let copyStamp: SessionFileStamp | null = null
let copyPolling = false
/** 连续失败次数（旧桌面端 + 新前端时 get_session_file_stamp 不在白名单，几次后不再重试） */
let copyFailCount = 0
const COPY_FAIL_MAX = 3
/** 打开阅读器时所在的 Tab：切换 Tab 时由 watch 重新加载 */
let copyTabId: string | null = null
const copyCwd = ref<string | null>(null)
/** 阅读器所在 Tab 的模型：会话启动后 hook 上报的实际模型优先，读不到用设置里的；
 *  effort 只能读设置（会话里 /model、/effort 的临时切换不落盘） */
const readerSettings = ref<ModelEffort | null>(null)
const readerModel = computed(() => readerTab.value?.model || readerSettings.value?.model || '')
const readerEffort = computed(() => readerSettings.value?.effort || '')
/** 阅读器所在的 Tab（切 Tab 时换；`copyTabId` 不是响应式的，按它取的状态不会跟着重算） */
const readerTab = ref<TerminalTab>()
/** 阅读器所在 Tab 是否正在工作（hook 状态）：消息流末尾显示进行中提示 */
const readerWorking = computed(() => readerTab.value?.working ?? false)

function startCopyFollow() {
  stopCopyFollow()
  copyPollTimer = window.setInterval(() => void pollCopyFollow(), COPY_POLL_MS)
}

function stopCopyFollow() {
  if (copyPollTimer !== null) {
    window.clearInterval(copyPollTimer)
    copyPollTimer = null
  }
  copyStamp = null
  copyPolling = false
  copyFailCount = 0
}

async function pollCopyFollow() {
  const seq = copySeq
  // 打开时会话还没建立，或 /clear、/resume 之后会话换了：换目标，内容整体重载
  const tab = sessionStore.tabs.get(copyTabId ?? '')
  if (tab?.sessionId && (!copyTarget || tab.sessionId !== copyTarget.sessionId)) {
    copyTarget = { projectPath: tab.projectPath, sessionId: tab.sessionId }
    copyStamp = null
    copyMessages.value = null
    copyHasMore.value = false
    copyPaged = false
  }
  const target = copyTarget
  if (!target || copyPolling || copyLoading.value) return
  copyPolling = true
  try {
    const stamp = await withTimeout(getSessionFileStamp(target.projectPath, target.sessionId), 3000)
    if (seq !== copySeq || !stamp) return
    if (copyStamp && stamp.size === copyStamp.size && stamp.mtime === copyStamp.mtime) return
    copyStamp = stamp
    copyFailCount = 0
    // 已加载的条数照旧（上限 200）；还没有可渲染的消息时取默认一页
    const loaded = copyMessages.value?.length ?? 0
    const limit = loaded ? Math.min(200, Math.max(COPY_MESSAGE_LIMIT, loaded)) : COPY_MESSAGE_LIMIT
    const before = copyMessages.value
    const page = await withTimeout(getSessionMessages(target.projectPath, target.sessionId, limit), 15000)
    // 请求期间列表变过（向上翻页插入了一页）：丢掉这次结果，下一轮再取，
    // 否则尾部窗口会把翻出来的旧消息冲掉，hasMore 也会被误判成 false
    if (seq !== copySeq || !page) return
    const current = copyMessages.value
    if (current !== before) return
    // 已经翻出过更早的消息：只把末尾新增的接上，已加载的历史和 hasMore 保持不动
    // （按条数重取尾部会在压缩合并后对不上，把 hasMore 误判成 false）
    if (copyPaged && current?.length) {
      const idx = page.messages.findIndex(m => m.id === current[current.length - 1].id)
      if (idx >= 0) {
        copyMessages.value = [...current.slice(0, -1), ...page.messages.slice(idx)]
        return
      }
      // 末尾那条在重取结果里找不到：翻出的历史被整批替换掉，记下现场
      logMessage('warn', `[reader] follow lost tail, reloading: got=${page.messages.length} limit=${limit} loaded=${current.length}`)
      copyPaged = false
    }
    // 「还有更早」变成「已到开头」：阅读器顶部从此显示欢迎卡片，记下是哪次重取判的
    if (copyHasMore.value && !page.hasMore) {
      logMessage('info', `[reader] follow reached start: got=${page.messages.length} limit=${limit}`)
    }
    copyHasMore.value = page.hasMore
    copyMessages.value = page.messages.length ? page.messages : null
  } catch {
    // 旧版桌面端没有这个命令（rpc 拒绝）或请求出错：连续失败就停止跟随，阅读器退回静态展示
    if (++copyFailCount >= COPY_FAIL_MAX) stopCopyFollow()
  } finally {
    if (seq === copySeq) copyPolling = false
  }
}

/** 向上翻页：以已加载的第一条消息 id 为锚点取之前的消息，插到前面。
 *  锚点翻页不受期间新增消息影响；失败时保持现状（再滚到顶部会重试） */
async function loadMoreCopy() {
  const target = copyTarget
  const first = copyMessages.value?.[0]
  if (!target || !first || copyLoading.value || !copyHasMore.value) return
  const seq = copySeq
  const startedAt = Date.now()
  copyLoading.value = true
  try {
    // 翻页要解析整个文件，长会话给足时间
    const page = await withTimeout(getSessionMessages(target.projectPath, target.sessionId, COPY_MESSAGE_LIMIT, first.id), 20000)
    if (seq !== copySeq) return
    copyHasMore.value = page?.hasMore ?? false
    const more = page?.messages ?? []
    // 「已到开头」：空页 / 应答为空都记下现场（阅读器顶部从此显示欢迎卡片）
    if (!copyHasMore.value) {
      logMessage('info', `[reader] loadMore reached start: got=${more.length} pageNull=${!page} anchor=${first.id} loaded=${copyMessages.value?.length ?? 0} cost=${Date.now() - startedAt}ms`)
    }
    if (!more.length) return
    const current = copyMessages.value
    if (!current) return
    const seen = new Set(current.map(m => m.id))
    const fresh = more.filter(m => !seen.has(m.id))
    if (fresh.length) {
      copyMessages.value = [...fresh, ...current]
      copyPaged = true
    }
  } catch (err) {
    // 留给下次滚动重试
    logMessage('warn', `[reader] loadMore failed: ${err} anchor=${first.id} cost=${Date.now() - startedAt}ms`)
  } finally {
    // 阅读器已重开时 loading 归新实例管，旧请求不动它
    if (seq === copySeq) copyLoading.value = false
  }
}

function withTimeout<T>(p: Promise<T>, ms: number): Promise<T> {
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(() => reject(new Error('timeout')), ms)
    p.then(v => { window.clearTimeout(timer); resolve(v) }, e => { window.clearTimeout(timer); reject(e) })
  })
}

// 输入中转框（草稿由父组件持有：弹层 v-if 卸载不丢内容）
const showInputBox = ref(false)
const inputBoxDraft = ref('')

/** 中转框「上屏」：term.paste 写入终端输入行（括号粘贴归一），清草稿并关闭 */
function handleInputCommit(text: string) {
  terminalRef.value?.pasteText?.(text)
  inputBoxDraft.value = ''
  showInputBox.value = false
}

const { t } = useI18n()

// CLI 不可用状态条（检查失败或 spawn 失败的统一出口）
const cliHealthBar = computed(() => {
  const health = appStore.cliHealth
  return health && health.status !== 'ok' ? health : null
})

const cliHealthText = computed(() => {
  const health = cliHealthBar.value
  if (!health) return ''
  return health.status === 'missing'
    ? `${t('cliUnavailable')}: ${checkCodeText(health.code, health.message)}`
    : `${t('cliStartFailed')}: ${health.message}`
})

async function handleRetryChecks() {
  // failed = 执行失败，检查可能早已通过：重跑检查确认 CLI 可用后，
  // 还要重启当前 Tab 才算真正恢复（否则状态条消失而终端仍是错误页）
  const wasFailed = appStore.cliHealth?.status === 'failed'
  await appStore.runChecks(true)
  if (wasFailed && appStore.cliHealth?.status === 'ok') {
    await terminalRef.value?.restartCurrentPty?.()
  }
}

const { isFocused } = useWindowAttention()
const isTerminalVisible = computed(() => props.visible ?? false)
useStatusMonitor({ isFocused, isTerminalVisible })

/** 浏览器/手机且宿主零窗口：空状态改为“启动窗口” */
const showLaunchWindow = computed(() =>
  shouldOfferLaunchWindow(
    isTauriEnv,
    sessionStore.remoteInstancesKnown,
    sessionStore.remoteInstances.length,
  )
)

// 空状态：当前项目没有任何 tab；宿主零窗口时即使残留 stopped Tab
// 也优先显示“启动窗口”，否则手机无法从终端页重新拉起窗口。
const showEmptyState = computed(() => {
  if (showLaunchWindow.value) return true
  const cwd = appStore.cwd
  if (!cwd) return false
  const projectTabs = sessionStore.getProjectTabs(cwd)
  return projectTabs.length === 0
})
const launching = ref(false)

async function handleLaunchWindow() {
  if (launching.value) return
  launching.value = true
  try {
    await spawnNewInstance()
  } catch (err) {
    toast.error(t('launchWindowFailed', { error: String(err) }))
  } finally {
    window.setTimeout(() => { launching.value = false }, 3000)
  }
}

// 会话面板打开时刷新服务端运行中会话列表（浏览器远程模式：
// 其他端新建/关闭的会话经此同步到本地 Tabs）
watch(() => sidebarStore.panelVisible && sidebarStore.activePanel === 'sessions', (open) => {
  if (open) terminalRef.value?.refreshRemoteSessions?.()
})

function updateWindowTitle(cwd: string) {
  if (!isTauriEnv) return
  const parts = cwd.replace(/\\/g, '/').split('/')
  const folderName = parts[parts.length - 1] || 'CC-Box'
  getCurrentWindow().setTitle(folderName).catch(() => {})
  // 同步给 Broker 托盘（窗口列表显示真实 Title）
  void updateMemberWindowTitle(folderName).catch(() => {})
}

async function startResumeSession(projectPath: string, sessionId: string, sessionName?: string) {
  // 多实例远程：未命中已有 Tab（将新建）时先选目标实例——单实例/桌面无感
  const existing = sessionStore.getTabBySessionId(sessionId)
  if (!existing || existing.projectPath !== projectPath) {
    const inst = await pickTargetInstance()
    if (inst === undefined) return // 取消
    sessionStore.pendingInstanceId = inst
  }
  // 复用优先（resumeSessionTab）：已有该对话的 Tab 切换/重启，未命中才新建
  const { tabId } = sessionStore.resumeSessionTab(projectPath, sessionId, sessionName)
  sessionStore.setActiveTab(tabId)
  await nextTick()
  if (terminalRef.value?.startTab) {
    terminalRef.value.startTab(tabId)
  }
}

defineExpose({
  startResumeSession
})

// 初始化
onMounted(async () => {
  // 目标电脑平台（键盘面板键名依据）：首次挂载先取一次，打开面板时再刷新
  refreshTargetPlatform()

  // 监听快捷键事件（必须在 cwd 检查之前设置）
  window.addEventListener('terminal:newSession', handleNewSession)
  window.addEventListener('terminal:restartSession', handleRestartSession)

  // 远程（手机）新建/恢复会话：建 tab 绑定 Rust 侧已 spawn 的 PTY
  // data 为 JSON：{cwd, resume, name}（resume 为空串表示新建；JSON 避免 cwd 含 \t 时截断；
  // name 为恢复会话的显示名——历史列表提供，防 Tab 名变 sessionId 编码）
  unlistenRemoteCreated = await onRemoteSessionCreated(({ id, data }) => {
    if (!data) return
    let cwd = ''
    let resume = ''
    let name = ''
    try {
      const parsed = JSON.parse(data)
      cwd = parsed.cwd ?? ''
      resume = parsed.resume ?? ''
      name = parsed.name ?? ''
    } catch {
      return
    }
    if (!cwd) return
    // 复用优先：resume 命中已有 Tab（手机从历史恢复、桌面已开着该对话）→
    // 重绑新 ptyId、保留原名，不新建（防重复 Tab 与 sessionId 编码名）
    const tabId = resume
      ? sessionStore.resumeSessionTab(cwd, resume, name || undefined).tabId
      : sessionStore.createTab(cwd)
    sessionStore.setTabPty(tabId, id)
    sessionStore.setActiveTab(tabId)
    void nextTick(() => terminalRef.value?.startTab(tabId))
    // 桌面窗口承接远程会话：窗口停在项目页/其他项目时切到该会话的项目
    // （复用 App.handleOpenProject 全流程；进入终端页后 visible watcher 会
    // 同步窗口标题给 Broker → 托盘/手机分组名跟随项目名）
    if (isTauriEnv && cwd !== appStore.cwd) {
      emit('selectProject', cwd)
    }
  })

  // 远程（手机）显式关闭会话：桌面同步关闭对应 Tab（pty-exit 只置 stopped
  // 保留 Tab，远程关闭场景用户预期是关闭——与桌面 closeTab 语义对称）
  unlistenRemoteClosed = await onRemoteSessionClosed(({ id }) => {
    const tab = sessionStore.getTabByPtyId(id)
    if (tab) void sessionStore.closeTab(tab.tabId)
  })

  // 会话重命名双端同步：另一端（或本端回环，同名幂等）发起的重命名按
  // key（running=ptyId / stopped=sessionId 演变历史）应用到本地 Tab
  unlistenSessionRenamed = await onSessionRenamed(({ id, data }) => {
    sessionStore.applyRemoteRename(id, data)
  })

  const cwd = appStore.cwd
  if (!cwd) return

  updateWindowTitle(cwd)

  try {
    await sessionStore.loadHistorySessions(cwd)
    configStore.loadProjectConfig(cwd)

    // 检查是否已有该项目的运行中 Tab
    const runningTab = sessionStore.getRunningTabForProject(cwd)

    if (appStore.pendingResume) {
      const { sessionId, sessionName } = appStore.pendingResume
      appStore.clearPendingResume()
      await startResumeSession(cwd, sessionId, sessionName)
    } else if (runningTab) {
      sessionStore.setActiveTab(runningTab.tabId)
    }
  } catch (err) {
    console.error('[TerminalView] onMounted ERROR:', err)
  }
})

onUnmounted(() => {
  window.removeEventListener('terminal:newSession', handleNewSession)
  window.removeEventListener('terminal:restartSession', handleRestartSession)
  unlistenRemoteCreated?.()
  unlistenRemoteClosed?.()
  unlistenSessionRenamed?.()
  stopCopyFollow()
})

// KeepAlive 激活 → 改为 visible watcher（v-show 常驻 DOM）
// 项目切换（已在终端页时）也同步窗口标题给 Broker
watch(() => appStore.cwd, (cwd) => {
  if (cwd && props.visible) updateWindowTitle(cwd)
})

watch(() => props.visible, async (isVisible) => {
  if (isVisible) {
    const cwd = appStore.cwd
    if (cwd) {
      updateWindowTitle(cwd)
      await nextTick()
      terminalRef.value?.fitCurrentTerminal?.()
      configStore.loadProjectConfig(cwd)
    }
  }
})

// 监听 cwd 变化
watch(() => appStore.cwd, async (newCwd, oldCwd) => {
  if (newCwd && newCwd !== oldCwd) {
    updateWindowTitle(newCwd)

    try {
      await sessionStore.loadHistorySessions(newCwd)
      configStore.loadProjectConfig(newCwd)
    } catch (err) {
      console.error('[TerminalView] cwd watch ERROR:', err)
    }
  }
})

function handleBack() {
  emit('back')
}

function handleTogglePanel(panel: SidebarPanelType) {
  sidebarStore.togglePanel(panel)
}

function handleOpenFolder() {
  if (appStore.cwd) openInFileManager(appStore.cwd)
}

// 切换到已有 Tab
function handleSwitchSession(tabId: string) {
  sessionStore.setActiveTab(tabId)
}

// 重命名会话（本地应用 + 广播双端同步）
function handleRenameSession(tabId: string, name: string) {
  const tab = sessionStore.tabs.get(tabId)
  if (tab?.status === 'running' && tab.ptyId) {
    sendTerminalCommand(`/rename ${name}\r`)
  }
  sessionStore.updateTabName(tabId, name)
  // 双端同步：广播 key = ptyId（running）或 sessionId（stopped，ptyId 已空——
  // 修复：stopped Tab 此前不广播导致另一端名字不同步）。回环幂等。
  // 手机端同一份代码走 rpc.call → rename_session → 同一广播
  const key = sessionStore.renameKeyForTab(tabId)
  if (key) {
    void renameSession(key, name).catch((e) => {
      logMessage('warn', `rename broadcast failed: ${e}`)
    })
  }
}

// 新建会话（多实例远程：先选目标实例——单实例/桌面不弹窗无感）
async function handleNewSession() {
  // 宿主零窗口：新建会话无处路由，改为拉起窗口
  if (showLaunchWindow.value) {
    await handleLaunchWindow()
    return
  }
  const cwd = appStore.cwd
  if (!cwd) {
    logMessage('warn', 'handleNewSession: no cwd')
    return
  }
  if (!terminalRef.value) {
    logMessage('warn', 'handleNewSession: no terminalRef')
    return
  }
  const inst = await pickTargetInstance()
  if (inst === undefined) return // 取消
  sessionStore.pendingInstanceId = inst
  terminalRef.value.startNewSession(cwd)
}

// 重启会话
function handleRestartSession() {
  if (sessionStore.activeTabId && terminalRef.value) {
    terminalRef.value.restartTab(sessionStore.activeTabId)
  }
}

// 恢复历史会话（复用优先：已有 Tab 切换/重启，未命中才新建 Tab --resume；
// 多实例远程：未命中时先选目标实例——单实例/桌面不弹窗无感）
async function handleResumeSession(sessionId: string) {
  const cwd = appStore.cwd
  if (!cwd || !terminalRef.value) return

  // 查找历史会话的名称
  const historySession = sessionStore.historySessions.find(s => s.sessionId === sessionId)
  const name = historySession?.name

  const existing = sessionStore.getTabBySessionId(sessionId)
  if (!existing || existing.projectPath !== cwd) {
    const inst = await pickTargetInstance()
    if (inst === undefined) return // 取消
    sessionStore.pendingInstanceId = inst
  }
  const { tabId } = sessionStore.resumeSessionTab(cwd, sessionId, name)
  sessionStore.setActiveTab(tabId)

  terminalRef.value.startTab(tabId)
}

// 关闭 Tab
function handleCloseTab(tabId: string) {
  sessionStore.closeTab(tabId)
}

// 关闭所有 Tab
function handleCloseAllTabs() {
  const cwd = appStore.cwd
  if (cwd) {
    sessionStore.closeAllTabs(cwd)
  }
}

// 关闭其他 Tab
function handleCloseOtherTabs() {
  const activeId = sessionStore.activeTabId
  if (activeId) {
    sessionStore.closeOtherTabs(activeId)
  }
}

// PTY 启动回调
function handlePtyStarted(tabId: string, _ptyId: string) {
  const cwd = appStore.cwd
  if (cwd) {
    appStore.ensureProjectInList(cwd)
    // 恢复历史会话时不需要重载（claimedSessionIds 已自动过滤），仅新建会话时刷新
    const tab = sessionStore.tabs.get(tabId)
    if (!tab?.isResume) {
      sessionStore.loadHistorySessions(cwd, true)
    }
  }
}
</script>

<style scoped>
.terminal-view {
  display: flex;
  flex: 1;
  min-height: 0;
  background: var(--bg-primary);
}

/* 手机断点（≤768px 且触屏）：IconBar 变 fixed 底部横栏，主内容让出空间；
   键盘面板打开期间隐藏 IconBar 并撤回让位——打字时下方三栏（tab 条 +
   工具条 + IconBar）挤占纵向空间，底栏此时用不上 */
@media (max-width: 768px) and (hover: none) {
  .terminal-view {
    padding-bottom: calc(52px + var(--safe-area-bottom));
  }

  .terminal-view.kb-mode {
    padding-bottom: 0;
  }

  .terminal-view.kb-mode :deep(.icon-bar) {
    display: none;
  }
}

.main-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
}

/* CLI 不可用状态条：不占终端高度预算（flex-shrink: 0），终端 fit 自动让位 */
.cli-health-bar {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px;
  background: rgba(220, 80, 80, 0.12);
  border-bottom: 1px solid rgba(220, 80, 80, 0.35);
  color: var(--text-primary);
  font-size: 12px;
}

.cli-health-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.cli-health-btn {
  flex-shrink: 0;
  padding: 2px 10px;
  border: 1px solid var(--border-color);
  border-radius: 4px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 12px;
  cursor: pointer;
}

.cli-health-btn:hover {
  border-color: var(--accent-gold);
}

.terminal-container {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  position: relative;
  background: var(--terminal-bg);
}

/* 终端舞台：终端和阅读器共用这个框；阅读器 absolute inset:0 盖在上面 */
.terminal-stage {
  position: relative;
  width: 100%;
  height: 100%;
}

/* 终端滚动条显示时，终端容器贴到了窗口右边缘（比舞台宽 12px）；阅读器要盖到同一个
   右边缘，否则终端滚动条会露在阅读器右侧（一条竖线） */
.terminal-stage:has(.terminal-wrapper.active.has-scrollbar) :deep(.copy-reader) {
  right: -12px;
  /* 滚动条在滚动容器自己的右缘：多出来的 12px 只用来盖住终端滚动条，
     留成阅读器底色，否则滚动条落到舞台外被裁掉 */
  padding-right: 12px;
  border-top-right-radius: 0;
  border-bottom-right-radius: 0;
}

/* 手机断点（≤768px 且触屏）：终端 + 快捷键工具条纵向排布（工具条占高，终端 fit 随之收缩） */
@media (max-width: 768px) and (hover: none) {
  .terminal-container {
    display: flex;
    flex-direction: column;
  }

  .terminal-stage {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    height: auto;
  }

  .terminal-container :deep(.xterm-container) {
    flex: 1;
    min-height: 0;
    height: auto;
  }
}

.empty-state-overlay {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--terminal-bg);
  z-index: 10;
}

.empty-state-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
}

.empty-state-text {
  font-size: 14px;
  color: var(--text-secondary);
}

.empty-state-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 12px 24px;
  border: 1px solid var(--accent-primary);
  background: var(--accent-primary);
  color: #fff;
  cursor: pointer;
  border-radius: var(--radius-lg);
  font-size: 14px;
  font-weight: 500;
  transition: all 0.15s ease;
  box-shadow: var(--shadow-md);
}

.empty-state-btn img {
  width: 16px;
  height: 16px;
  filter: brightness(0) invert(1);
}

.empty-state-btn:hover {
  background: var(--accent-secondary);
  transform: translateY(-1px);
  box-shadow: var(--shadow-lg);
}
</style>
