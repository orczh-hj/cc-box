<template>
<!-- 票据模式：系统浏览器打开 /?dl= 后只渲染受限下载页（不进入主 UI） -->
<DownloadTicketPage v-if="!isTauriEnv && ticketMode" />
<!-- 浏览器模式：WS 认证完成前只显示 TokenGate（主 UI 挂载后 invoke 才可用） -->
<TokenGate v-else-if="!isTauriEnv && !remoteReady" @connected="remoteReady = true" />
<div v-else ref="appRootRef" class="app-root" :class="{ 'browser-env': !isTauriEnv }">
  <!-- 自定义标题栏为桌面专属（浏览器使用原生标签栏；遮罩层顶部偏移随之取消） -->
  <TitleBar v-if="isTauriEnv" />

  <!-- 环境检查提示 -->
  <div v-if="appStore.checkFailed" class="check-failed-overlay">
    <div class="check-failed-card">
      <h2>{{ t('environmentCheck') }}</h2>
      <p class="check-hint">{{ t('envCheckHint') }}</p>
      <div class="check-list">
        <div v-for="check in appStore.checkResults" :key="check.name"
          class="check-item" :class="{ passed: check.passed, failed: !check.passed }">
          <div class="check-status-icon">{{ check.passed ? '✓' : '✗' }}</div>
          <div class="check-detail">
            <div class="check-item-header">
              <span class="check-name">{{ check.name }}</span>
              <span class="check-message">{{ checkCodeText(check.code, check.message) }}</span>
            </div>
            <div v-if="check.detectedPath" class="check-detected-path">
              {{ check.detectedPath }}
            </div>

            <!-- 失败项：自定义路径输入 + 文档链接 -->
            <template v-if="!check.passed">
              <div class="check-custom-path">
                <input
                  type="text"
                  class="custom-path-input"
                  v-model="customPathInputs[configKeyFor(check.name)]"
                  :placeholder="t('customPathPlaceholder')"
                  :disabled="isInstalling"
                />
                <button
                  class="custom-path-apply-btn"
                  @click="applyCustomPath(check.name, configKeyFor(check.name))"
                  :disabled="isInstalling"
                >
                  {{ t('customPathApply') }}
                </button>
              </div>
              <p v-if="customPathErrors[check.name]" class="custom-path-error">{{ customPathErrors[check.name] }}</p>
              <a v-if="check.url" href="javascript:void(0)" class="check-doc-link" @click="openUrl(check.url)">
                {{ checkActionText(check.action, t('viewDocs')) }} →
              </a>
            </template>
          </div>
        </div>
      </div>

      <!-- 安装进度显示（多任务） -->
      <div v-if="isInstalling" class="install-progress-section">
        <div class="install-tasks">
          <div v-for="task in installTasks" :key="task.name" class="install-task" :class="{ 'install-task-error': task.status === 'error' || task.status === 'cancelled' }">
            <div class="install-task-header">
              <span class="install-task-name">{{ task.name }}</span>
              <span class="install-task-status" :class="{ 'status-error': task.status === 'error', 'status-cancelled': task.status === 'cancelled' }">{{ stageLabel(task.status) }}</span>
            </div>
            <div class="install-task-progress-bar">
              <div class="install-task-progress-fill" :class="{ 'progress-fill-error': task.status === 'error', 'progress-fill-cancelled': task.status === 'cancelled' }" :style="{ width: task.progress + '%' }"></div>
            </div>
            <p v-if="task.message && (task.status === 'error' || task.status === 'cancelled')" class="install-task-message">{{ task.message }}</p>
          </div>
        </div>
      </div>

      <!-- 按钮：Auto Install / Cancel / Retry -->
      <div class="check-btn-row">
        <button v-if="!isInstalling" class="check-auto-btn" @click="autoInstall">
          {{ t('autoInstall') }}
        </button>
        <button v-if="isInstalling" class="check-cancel-btn" @click="cancelInstall">
          {{ t('cancelInstall') }}
        </button>
        <button class="check-retry-btn" @click="retryChecks" :disabled="isInstalling">
          {{ t('retry') }}
        </button>
      </div>
    </div>
  </div>

  <!-- 全局设置浮层 -->
  <SettingsOverlay />

  <!-- 终端视图常驻 DOM，保持所有 PTY 和终端实例不销毁 -->
  <TerminalView
    ref="terminalViewRef"
    v-show="currentView === 'terminal'"
    :visible="currentView === 'terminal'"
    @back="handleBack"
    @select-project="handleOpenProject"
  />

  <!-- 覆盖层视图（固定定位叠加在终端之上） -->
  <Transition name="fade" mode="out-in">
    <WelcomeView
      v-if="currentView === 'welcome'"
      class="overlay-view"
      @select-project="handleSelectProject"
    />
    <ProjectSelectView
      v-else-if="currentView === 'projects'"
      class="overlay-view"
      @select-project="handleOpenProject"
      @add-project="handleSelectProject"
      @resume-session="handleResumeSession"
      @open-settings="sidebarStore.openSettings()"
    />
  </Transition>

  <!-- 浏览器模式：添加项目的电脑目录选择器（桌面用系统原生选择器） -->
  <DirectoryPicker
    :visible="showDirPicker"
    @close="showDirPicker = false"
    @select="handleDirPicked"
  />

  <!-- 多实例远程：新建/恢复会话前的实例选择（Teleport 到 body） -->
  <InstancePickerDialog />
  <!-- 全局远程连接面板（IconBar 与托盘“远程连接”共用） -->
  <RemoteModal :visible="remotePanelVisible" @close="remotePanelVisible = false" />
  <!-- 浏览器模式：多设备切换弹窗 -->
  <DeviceSwitcherDialog />
  <!-- 浏览器模式：断开连接的页面级分层提示（恢复自动关闭，零用户操作） -->
  <ConnHealthOverlay v-if="!isTauriEnv" />
  <!-- 全局通知宿主（useToast 的唯一渲染点） -->
  <ToastHost />
  <!-- 远程 UI 调试角标：仅 URL 带 vvdebug=1 的浏览器模式（手机真机排查软键盘/视口问题） -->
  <VvDebugOverlay v-if="vvDebug" />
</div>

<!-- 浏览器模式：已进入主 UI 后连接被拒（token 失效/被刷新）→ 叠加扫码指导 + 设备列表覆盖层。
     不销毁主 UI，避免启动链重复注册；连上后自动收起。 -->
<TokenGate
  v-if="!isTauriEnv && remoteReady && remoteAuthLost"
  :auto-boot="false"
  @connected="remoteAuthLost = false"
/>

<!-- 统一确认框（uiConfirm 的挂载点，全应用仅此一份） -->
<ConfirmDialog />
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, defineAsyncComponent, nextTick, reactive, watch } from 'vue'
import { useAppStore } from '@/stores/app'
import { useSessionStore } from '@/stores/session'
import { useSidebarStore } from '@/stores/sidebar'
import { useUpdateStore } from '@/stores/update'
import { useI18n } from 'vue-i18n'
import { openExternal, isTauriEnv } from '@/api/platform'
import { transport } from '@/api/transport'
import type { RemoteSession } from '../remote/protocol/protocol'
import { applyStateSection, flushPendingSections, registeredSections } from '@/state/sections'
import {
  selectDirectory,
  onMenuSettings,
  onMenuShortcuts,
  onConfigFontSize,
  onTerminalRestart,
  checkForUpdates,
  getInstalledClaudeVersion,
  downloadAndInstallClaude,
  downloadAndInstallGit,
  cancelAutoInstall,
  updateAppConfig,
  onInstallProgress,
  onOpenDirectory,
  onOpenRemotePanel,
  takePendingOpenRemote,
  onOpenUpdate,
  takePendingOpenUpdate,
  updateMemberWindowTitle,
  onStateChanged
} from '@/api/tauri'
import { useAppShortcuts } from '@/composables/useAppShortcuts'
import TokenGate from '@/components/TokenGate.vue'
import DownloadTicketPage from '@/components/remote/DownloadTicketPage.vue'
import ConnHealthOverlay from '@/components/ConnHealthOverlay.vue'
import { remoteTransport } from '@/api/remote-transport'
import { getCurrentWindow } from '@tauri-apps/api/window'
import DirectoryPicker from '@/components/DirectoryPicker.vue'
import ConfirmDialog from '@/components/common/ConfirmDialog.vue'
import WelcomeView from '@/components/WelcomeView.vue'
import ProjectSelectView from '@/components/ProjectSelectView.vue'
import TitleBar from '@/components/TitleBar.vue'
import InstancePickerDialog from '@/components/InstancePickerDialog.vue'
import ToastHost from '@/components/ToastHost.vue'
import RemoteModal from '@/components/RemoteModal.vue'
import DeviceSwitcherDialog from '@/components/remote/DeviceSwitcherDialog.vue'
import VvDebugOverlay from '@/components/VvDebugOverlay.vue'
import { useRemotePanel } from '@/composables/useRemotePanel'
import { checkCodeText, checkActionText } from '@/utils/check-i18n'
import { isVvDebugEnabled } from '@/utils/vv-debug'
import { setupWebUpdateCheck } from '@/utils/web-update'

const TerminalView = defineAsyncComponent(() => import('@/components/TerminalView.vue'))
const SettingsOverlay = defineAsyncComponent(() => import('@/components/settings/SettingsOverlay.vue'))

type ViewType = 'welcome' | 'projects' | 'terminal'

const appStore = useAppStore()
const sessionStore = useSessionStore()
const sidebarStore = useSidebarStore()
const updateStore = useUpdateStore()
const { t } = useI18n()
const { setupShortcutListeners } = useAppShortcuts()
const { visible: remotePanelVisible, open: openRemotePanel } = useRemotePanel()
const currentView = ref<ViewType>('welcome')
/** 浏览器模式：添加项目的电脑目录选择器 */
const showDirPicker = ref(false)
/** 浏览器模式：远程 WS 认证完成（TokenGate 触发），主 UI 启动链的门控 */
const remoteReady = ref(false)
/** 浏览器模式：已进入主 UI 后连接被拒（token 失效），叠加设备选择覆盖层 */
const remoteAuthLost = ref(false)
let unlistenRemoteAuth: (() => void) | null = null
/** 票据模式（?dl=）：URL 在模块加载时已解析，首屏即确定，不启动主 UI */
const ticketMode = remoteTransport.downloadTicket !== null
const terminalViewRef = ref()
const appRootRef = ref<HTMLElement | null>(null)
/** 远程 UI 调试角标（?vvdebug=1 / #vvdebug=1，见 utils/vv-debug.ts） */
const vvDebug = !isTauriEnv && isVvDebugEnabled()

// 浏览器模式软键盘适配：仅当键盘弹出（vv 明显小于视口，如 <80%）时把高度
// 钉到 vv.height（100dvh 不反映键盘）；否则移除 inline 高度回落 100dvh。
// 阈值化是为了不影响普通滚动——iOS 滚动时地址栏收放也会触发 vv resize，
// 无条件钉高度会造成布局跳变、滚动中断。
let unlistenVvResize: (() => void) | null = null
/** WebUI 自更新：回前台比对入口 bundle，部署后自动整页刷新（浏览器模式） */
let unlistenWebUpdate: (() => void) | null = null
function setupVisualViewportSync() {
  if (isTauriEnv || !window.visualViewport) return
  const vv = window.visualViewport
  const apply = () => {
    if (!appRootRef.value) return
    const keyboardOut = vv.height < window.innerHeight * 0.8
    appRootRef.value.style.height = keyboardOut ? `${vv.height}px` : ''
    if (keyboardOut) {
      // iOS 聚焦输入时浏览器可能整页滚动，钉回顶部（否则输入行被推出可视区）
      window.scrollTo(0, 0)
    }
  }
  vv.addEventListener('resize', apply)
  // 部分移动浏览器键盘弹出只派发 window resize（不发 vv resize）
  window.addEventListener('resize', apply)
  apply()
  unlistenVvResize = () => {
    vv.removeEventListener('resize', apply)
    window.removeEventListener('resize', apply)
  }
}

// 自动安装状态
const isInstalling = ref(false)

// 多任务进度跟踪
interface InstallTask {
  name: string       // "Claude CLI" | "Git"
  status: string     // "waiting" | "fetching" | "downloading" | "extracting" | "placing" | "verifying" | "done" | "error" | "cancelled"
  progress: number   // 0-100
  message: string
}

const installTasks = ref<InstallTask[]>([])

// 失败项的自定义路径输入（key = claudePath / gitBashPath）
const customPathInputs = reactive<Record<string, string>>({})
const customPathErrors = reactive<Record<string, string>>({})

/** check.name → app config key 的映射 */
function configKeyFor(checkName: string): string {
  if (checkName === 'Claude CLI') return 'claudePath'
  if (checkName === 'Git Bash') return 'gitBashPath'
  return ''
}

/** 把后端 stage 字符串翻译为当前语言展示 */
function stageLabel(stage: string): string {
  const map: Record<string, string> = {
    waiting: t('stageWaiting'),
    fetching: t('stageFetching'),
    downloading: t('stageDownloading'),
    extracting: t('stageExtracting'),
    placing: t('stagePlacing'),
    verifying: t('stageVerifying'),
    done: t('stageDone'),
    error: t('stageError'),
    cancelled: t('stageCancelled'),
  }
  return map[stage] ?? stage
}

/** 应用自定义路径：保存到 config 后立即重试检查 */
async function applyCustomPath(checkName: string, configKey: string) {
  const value = (customPathInputs[configKey] || '').trim()
  if (!value) {
    customPathErrors[checkName] = t('customPathInvalid')
    return
  }
  delete customPathErrors[checkName]
  try {
    await updateAppConfig({ [configKey]: value })
    customPathInputs[configKey] = ''
    await appStore.runChecks(true)
    if (!appStore.checkFailed) {
      initAfterChecks()
    }
  } catch (e) {
    customPathErrors[checkName] = String(e)
  }
}

/** 取消正在进行的自动安装 */
async function cancelInstall() {
  try {
    await cancelAutoInstall()
  } catch (e) {
    console.error('Failed to cancel auto install:', e)
  }
}

let unlistenInstallProgress: (() => void) | null = null
let unlistenOpenDir: (() => void) | null = null
let unlistenOpenRemote: (() => void) | null = null
let unlistenOpenUpdate: (() => void) | null = null
let unlistenLaunchMode: (() => void) | null = null

// Unlisten functions for cleanup
let unlistenSettings: (() => void) | null = null
let unlistenShortcuts: (() => void) | null = null
let unlistenFontSize: (() => void) | null = null
let unlistenRestart: (() => void) | null = null
const shortcutUnlisteners: (() => void)[] = []

onMounted(async () => {
  // 浏览器模式：连接被拒时不再停留在不可用的主 UI（旧 token 失效/桌面刷新密钥）
  if (!isTauriEnv) {
    unlistenRemoteAuth = remoteTransport.subscribeConnState((s) => {
      if (s === 'denied' && remoteReady.value) remoteAuthLost.value = true
      else if (s === 'connected') remoteAuthLost.value = false
    })
  }
  // 桌面：托盘“远程连接”/新建窗口模式事件尽早订阅（500ms 后 Rust 才 emit）
  if (isTauriEnv) {
    try {
      // 必须先注册监听，再领取 pending：事件可能恰好落在两步之间
      unlistenOpenRemote = await onOpenRemotePanel(() => openRemotePanel())
      if (await takePendingOpenRemote()) openRemotePanel()
      // 托盘「更新到新版本」：显示窗口并跳到设置 → 更新（后续自动检查）
      unlistenOpenUpdate = await onOpenUpdate(() => sidebarStore.openSettings('update'))
      if (await takePendingOpenUpdate()) sidebarStore.openSettings('update')
    } catch {
      // 监听不可用不影响应用启动
    }
    try {
      unlistenLaunchMode = await transport.listen<{ newWindow?: boolean }>('launch-mode', (payload) => {
        if (payload?.newWindow) {
          // 新建窗口停留在项目页，不自动进入终端
          currentView.value = 'projects'
          appStore.setClaudeOptions({ resume: '' })
          resetWindowTitle()
        }
      })
    } catch {
      // 启动模式事件不可用不影响应用启动
    }
  }
  // 浏览器模式：等 TokenGate 完成 WS 认证（remoteReady watch 触发启动链）
  if (!isTauriEnv && !remoteReady.value) return
  await startApp()
})

/** 浏览器模式认证完成时机 */
watch(remoteReady, async (v) => {
  if (v) await startApp()
})

// 浏览器模式：运行中会话恢复入口（常驻订阅——TerminalView 未挂载的项目页也要能
// 恢复 Tabs）。remote-sessions = 服务端应答；remote-connected = 重连后重拉；
// instances-changed = 多实例远程的实例上/下线（Gateway 广播，重拉聚合列表）
let unlistenRemoteSessions: (() => void) | null = null
let unlistenRemoteConn: (() => void) | null = null
function setupRemoteSessionSync() {
  void transport.listen<RemoteSession[]>('remote-sessions', (list) => {
    // 会话名由服务端出口按 transcript 统一解析（RemoteSession.name），采纳即最终名
    sessionStore.adoptRemoteSessions(list)
  })
  void transport.listen<{ deviceChanged?: boolean }>('remote-connected', (payload) => {
    // 同 origin 切换设备：旧设备 Tabs/历史缓存必须丢弃（不能 kill PTY——
    // 它们属于另一台设备）。普通重连只清实例名单，保留 Tabs 就地恢复。
    if (payload?.deviceChanged === true) {
      sessionStore.resetRemoteTabs()
      // 项目/近期会话/配置都是设备级数据：清缓存回首页，按新设备重拉
      appStore.resetHomeCache()
      appStore.setCwd('')
      void appStore.loadAppConfig()
      void appStore.loadCache().then(() => {
        if (appStore.cachedProjects.length > 0 && currentView.value === 'welcome') {
          currentView.value = 'projects'
        }
      })
      if (currentView.value === 'terminal') currentView.value = 'welcome'
    } else {
      // 新连接/重连：清旧实例名单（新设备可能是旧桌面，不会再下发名单；
      // 不清会让选择器残留上一台设备的实例）
      sessionStore.resetRemoteInstances()
    }
    transport.sendClient({ type: 'sessions.list' })
  })
  // 实例名单随每次 sessions.list 应答补发。旧 Broker 无 solicited 字段，按
  // “应答”处理（只有名单变化才重拉，避免无限回环）；新 Broker 的主动通知
  // （会话增删/实例上下线）为 solicited=false，必须重拉以刷新会话列表。
  void transport.listen<{
    instances?: Array<{ id: string; name: string; sessions?: Array<{ id: string }> }>
    solicited?: boolean
  }>('instances-changed', (payload) => {
    // 空名单同样有效：零窗口时手机要能看到“启动窗口”入口
    const list = payload?.instances ?? []
    // 名单里消失的实例 = 窗口已被关闭：移除其残留 Tab（死条目会一直挂在
    // 侧边栏，与「会话已不存在」的实际状态不一致）。连接初期本端无 Tab，
    // diff 自然为空集，无误伤
    const knownIds = new Set(sessionStore.remoteInstances.map(i => i.id))
    const removed = knownIds.size > 0
      ? [...knownIds].filter(id => !list.some(i => i.id === id))
      : []
    const changed = JSON.stringify(list) !== JSON.stringify(sessionStore.remoteInstances)
    sessionStore.setRemoteInstances(list)
    if (removed.length > 0) sessionStore.removeTabsForInstances(removed)
    const solicited = payload?.solicited !== false
    if (changed || !solicited) transport.sendClient({ type: 'sessions.list' })
  })
  transport.sendClient({ type: 'sessions.list' })
}

// state-changed 统一状态刷新（桌面/浏览器双模式同构订阅）：任意端写操作
// （开关/Provider/配置）落盘后按 section 权威刷新本端。section → loader 的
// 分发/暂存/级联收敛在状态中心（src/state/sections.ts），本组件只订阅转发
let unlistenStateChanged: (() => void) | null = null
async function setupStateSync() {
  // 设置面板关闭：补刷打开期间被暂存的 section（defer 逻辑在状态中心）
  watch(() => sidebarStore.showSettings, (open, wasOpen) => {
    if (wasOpen && !open) flushPendingSections()
  })
  unlistenStateChanged = await onStateChanged(({ id }) => applyStateSection(id))
  // 版本跳变（中间事件可能丢失）：全 section 权威重拉兜底（remote-only，
  // 桌面经 Tauri emit 直达无过滤，不触发）
  void transport.listen('state-resync-needed', () => {
    for (const s of registeredSections()) {
      // resync 是权威兜底：必须绕过本端写回环抑制
      applyStateSection(s, { resync: true })
    }
  })
}

// 浏览器模式：标签页标题跟随当前项目（多标签页/多设备打开不同项目时区分；
// 桌面窗口标题由 Tauri 管理，不经此处）
watch(() => appStore.currentProject, (project) => {
  if (isTauriEnv) return
  document.title = project || 'CC-Box'
}, { immediate: true })

async function startApp() {
  await appStore.bootstrap()
  if (appStore.checkFailed) {
    return
  }

  if (!isTauriEnv) setupRemoteSessionSync()
  if (!isTauriEnv) unlistenWebUpdate = setupWebUpdateCheck()
  void setupStateSync()
  setupVisualViewportSync()
  initAfterChecks()
}

onUnmounted(() => {
  unlistenRemoteAuth?.()
  unlistenVvResize?.()
  unlistenWebUpdate?.()
  unlistenRemoteSessions?.()
  unlistenRemoteConn?.()
  unlistenStateChanged?.()
  unlistenSettings?.()
  unlistenShortcuts?.()
  unlistenFontSize?.()
  unlistenRestart?.()
  unlistenInstallProgress?.()
  unlistenOpenDir?.()
  unlistenOpenRemote?.()
  unlistenOpenUpdate?.()
  unlistenLaunchMode?.()
  shortcutUnlisteners.forEach(fn => fn())
  window.removeEventListener('app:toggleHome', handleToggleHome)
})

/** 目录选择器选中路径 → 与桌面选择器一致的打开流程 */
function handleDirPicked(path: string) {
  showDirPicker.value = false
  handleOpenProject(path)
}

async function handleSelectProject() {
  // 浏览器模式：目录选择器组件浏览电脑路径（rpc list_directories）
  if (!isTauriEnv) {
    showDirPicker.value = true
    return
  }
  const result = await selectDirectory()
  if (result) {
    const normalizePath = (p: string) => p.replace(/\\/g, '/').toLowerCase()
    const normalizedResult = normalizePath(result.path)
    const existingProject = appStore.cachedProjects.find(
      p => normalizePath(p.path) === normalizedResult
    )
    if (existingProject) {
      handleOpenProject(result.path)
    } else {
      // 隐藏项目不在 cachedProjects 中，会落到此分支：解除隐藏恢复展示
      void appStore.unhideProjectIfHidden(result.path)
      // 新项目：打开 = 显式授权（远程 session.create 白名单）
      void appStore.authorizeProjectIfUnknown(result.path)
      appStore.setCwd(result.path)
      // 保留用户的启动参数设置，只清除 resume（新项目不需要恢复会话）
      appStore.setClaudeOptions({
        resume: '',
        // 保留 skipPermissions 和 customArgs
      })
      currentView.value = 'terminal'
      sidebarStore.loadAllSidebarData(result.path)
    }
  }
}

async function handleOpenProject(path: string) {
  // 重新打开即恢复展示（隐藏项目经"添加项目"再次打开时解除隐藏）
  void appStore.unhideProjectIfHidden(path)
  // 打开项目 = 显式授权（远程 session.create 白名单放行新项目）
  void appStore.authorizeProjectIfUnknown(path)
  appStore.setCwd(path)
  currentView.value = 'terminal'
  // 启动时自动加载 sidebar 数据
  sidebarStore.loadAllSidebarData(path)

  // 当前激活 tab 属于该项目则保持，否则切换到运行中 Tab
  const activeTab = sessionStore.activeTab
  if (activeTab && activeTab.projectPath === path) return

  await nextTick()
  const runningTab = sessionStore.getRunningTabForProject(path)
  if (runningTab) {
    sessionStore.setActiveTab(runningTab.tabId)
  }
}

async function handleResumeSession(projectPath: string, sessionId: string, sessionName?: string) {
  appStore.setCwd(projectPath)

  currentView.value = 'terminal'
  sidebarStore.loadAllSidebarData(projectPath)

  // 复用优先（resumeSessionTab）：已有该对话的 Tab 切换/重启，未命中才新建
  // ——统一经 startResumeSession，防同一对话二次 spawn/重复 Tab
  await nextTick()
  if (terminalViewRef.value?.startResumeSession) {
    terminalViewRef.value.startResumeSession(projectPath, sessionId, sessionName)
  } else {
    // 异步组件尚未加载的 fallback
    appStore.setClaudeOptions({ resume: sessionId })
    appStore.setPendingResume(sessionId, sessionName)
  }
}

/** 回到项目页时窗口标题恢复 CC-Box（托盘/手机分组不残留上一个项目名） */
function resetWindowTitle() {
  if (!isTauriEnv) return
  getCurrentWindow().setTitle('CC-Box').catch(() => {})
  void updateMemberWindowTitle('CC-Box').catch(() => {})
}

function handleBack() {
  currentView.value = 'projects'
  resetWindowTitle()
}

function handleToggleHome() {
  if (currentView.value === 'terminal') {
    currentView.value = 'projects'
    resetWindowTitle()
  } else if (currentView.value === 'projects' && appStore.cwd) {
    currentView.value = 'terminal'
  }
}

function openUrl(url: string) {
  openExternal(url)
}

async function retryChecks() {
  await appStore.runChecks(true)
  if (!appStore.checkFailed) {
    initAfterChecks()
  }
}

function initAfterChecks() {
  // 应用主题到 DOM（bootstrap 已先加载配置并设置 theme 值）
  const html = document.documentElement
  html.setAttribute('data-theme', appStore.theme)
  html.classList.remove('light', 'dark')
  html.classList.add(appStore.theme)

  // 并行启动所有独立初始化任务
  appStore.loadCache().then(() => {
    if (appStore.cachedProjects.length > 0 && currentView.value === 'welcome') {
      currentView.value = 'projects'
    }
  })

  shortcutUnlisteners.push(...setupShortcutListeners())

  onMenuSettings(() => {
    sidebarStore.openSettings()
  }).then(fn => { unlistenSettings = fn })

  onMenuShortcuts(() => {
    sidebarStore.openSettings('shortcuts')
  }).then(fn => { unlistenShortcuts = fn })

  onConfigFontSize((size) => {
    appStore.setFontSize(size)
  }).then(fn => { unlistenFontSize = fn })

  onTerminalRestart((data) => {
    if (currentView.value === 'terminal') {
      appStore.setCwd(data.cwd)
    }
  }).then(fn => { unlistenRestart = fn })

  window.addEventListener('app:toggleHome', handleToggleHome)

  // 应用自动更新为桌面专属（浏览器经 Web 访问，更新动作在桌面执行）
  if (isTauriEnv) {
    checkForUpdates().then(info => {
      if (info) {
        sidebarStore.setUpdateInfo(info)
        updateStore.setUpdateInfo(info)
      }
    }).catch(() => {})
  }

  // 启动只读本地 Claude CLI 版本号，不发 HTTP 请求对比 OSS
  getInstalledClaudeVersion().then(version => {
    updateStore.setInstalledClaudeVersion(version)
  }).catch(() => {})

  // 监听右键菜单传入的目录
  onOpenDirectory((dir) => {
    if (appStore.isKnownProject(dir)) {
      handleOpenProject(dir)
    } else {
      // 隐藏项目不在 isKnownProject 判定内：打开即解除隐藏
      void appStore.unhideProjectIfHidden(dir)
      appStore.setCwd(dir)
      appStore.setClaudeOptions({ resume: '' })
      currentView.value = 'terminal'
      sidebarStore.loadAllSidebarData(dir)
    }
  }).then(fn => { unlistenOpenDir = fn })
}

// 自动安装（并发执行）
async function autoInstall() {
  isInstalling.value = true

  // 立即解绑上一轮监听：旧轮次残留事件不得写入本轮进度条
  unlistenInstallProgress?.()
  unlistenInstallProgress = null

  // 初始化任务列表
  installTasks.value = []

  // 根据检查结果添加任务
  for (const check of appStore.checkResults) {
    if (!check.passed) {
      installTasks.value.push({
        name: check.name,
        status: 'waiting',
        progress: 0,
        message: t('installWaiting')
      })
    }
  }

  // 监听进度事件
  onInstallProgress((progress) => {
    const taskName = progress.item === 'claude' ? 'Claude CLI' : 'Git Bash'
    const task = installTasks.value.find(t => t.name === taskName)
    if (task) {
      task.status = progress.stage
      task.progress = progress.progress
      task.message = progress.message
    }
  }).then(fn => { unlistenInstallProgress = fn })

  try {
    // 并发安装所有缺失项
    const installPromises: Promise<void>[] = []

    const needsClaude = appStore.checkResults.some(c => c.name === 'Claude CLI' && !c.passed)
    if (needsClaude) {
      installPromises.push(
        downloadAndInstallClaude().then(() => {
          const task = installTasks.value.find(item => item.name === 'Claude CLI')
          if (task && task.status !== 'cancelled' && task.status !== 'error') {
            task.status = 'done'
            task.progress = 100
            task.message = t('installComplete')
          }
        })
      )
    }

    const needsGit = appStore.checkResults.some(c => c.name === 'Git Bash' && !c.passed)
    if (needsGit) {
      installPromises.push(
        downloadAndInstallGit().then(() => {
          const task = installTasks.value.find(item => item.name === 'Git Bash')
          if (task && task.status !== 'cancelled' && task.status !== 'error') {
            task.status = 'done'
            task.progress = 100
            task.message = t('installComplete')
          }
        })
      )
    }

    // 等待所有安装完成：allSettled 而非 all——某项失败时另一项继续在后台跑，
    // all 提前 reject 会让 isInstalling 复位、监听解绑，后台孤儿下载的进度
    // 事件被下一轮监听接收，进度条被两路事件来回改写（曾致反复横跳）
    const results = await Promise.allSettled(installPromises)

    const failed = results.find(r => r.status === 'rejected') as PromiseRejectedResult | undefined
    if (failed) {
      const errorMsg = String(failed.reason)
      // 区分取消与其他错误
      const isCancelled = errorMsg === 'cancelled'
      for (const task of installTasks.value) {
        if (task.status === 'done') continue
        // 已被 progress 事件标记为 error/cancelled 的，保留其具体 message
        if (task.status === 'error' || task.status === 'cancelled') continue
        task.status = isCancelled ? 'cancelled' : 'error'
        task.message = isCancelled ? t('stageCancelled') : (errorMsg || t('installFailed', { error: errorMsg }))
      }
      if (!isCancelled) {
        console.error('Auto install failed:', failed.reason)
      }
    }

    // 延迟一秒后重新检查
    await new Promise(r => setTimeout(r, 1000))

    // 重新运行检查（会自动添加 PATH）
    await appStore.runChecks(true)

    // 检查是否全部通过
    if (!appStore.checkFailed) {
      initAfterChecks()
    } else {
      // 如果仍有失败项，更新错误信息（保留 error/cancelled 任务的原始 message）
      for (const task of installTasks.value) {
        if (task.status === 'done') continue
        if (task.status === 'error' || task.status === 'cancelled') continue
        task.status = 'error'
        task.message = t('installVerifyFailed')
      }
    }
  } catch (e) {
    console.error('Auto install failed:', e)
  } finally {
    isInstalling.value = false
    unlistenInstallProgress?.()
    unlistenInstallProgress = null
  }
}
</script>

<style scoped>
.app-root {
  display: flex;
  flex-direction: column;
  height: 100vh;
  height: 100dvh; /* 移动端动态视口：软键盘弹出/收起不被裁切 */
  overflow: hidden;
  /* 自定义标题栏高度（浏览器模式无标题栏置 0，遮罩层顶部随之贴边） */
  --titlebar-h: 32px;
}

.app-root.browser-env {
  --titlebar-h: 0px;
}

.overlay-view {
  position: fixed;
  top: var(--titlebar-h);
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 10;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.check-failed-overlay {
  position: fixed;
  top: var(--titlebar-h);
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 100;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.5);
}

.check-failed-card {
  background: var(--bg-primary);
  border-radius: var(--radius-lg);
  padding: 24px 32px;
  max-width: 480px;
  width: 90%;
  box-shadow: var(--shadow-lg);
  max-height: 90vh;
  overflow-y: auto;
}

.check-hint {
  font-size: 12px;
  color: var(--text-secondary);
  margin-bottom: 16px;
  line-height: 1.5;
}

.check-failed-card h2 {
  font-size: 16px;
  font-weight: 600;
  color: var(--status-error);
  margin-bottom: 16px;
}

.check-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-bottom: 20px;
}

.check-item {
  display: flex;
  gap: 10px;
  padding: 10px 12px;
  background: var(--bg-secondary);
  border-radius: var(--radius-md);
}

.check-item.passed {
  border-left: 3px solid var(--status-success, #4caf50);
}

.check-item.failed {
  border-left: 3px solid var(--status-error, #ef5350);
}

.check-status-icon {
  flex-shrink: 0;
  width: 20px;
  height: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 14px;
  font-weight: 700;
}

.check-item.passed .check-status-icon {
  color: var(--status-success, #4caf50);
}

.check-item.failed .check-status-icon {
  color: var(--status-error, #ef5350);
}

.check-detail {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.check-item-header {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.check-name {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.check-message {
  font-size: 12px;
  color: var(--text-secondary);
}

.check-detected-path {
  font-size: 11px;
  color: var(--text-secondary);
  font-family: var(--font-mono);
  padding: 2px 6px;
  background: var(--bg-primary);
  border-radius: var(--radius-sm);
  word-break: break-all;
}

/* 失败项自定义路径输入 */
.check-custom-path {
  display: flex;
  gap: 6px;
  margin-top: 8px;
}

.custom-path-input {
  flex: 1;
  min-width: 0;
  padding: 6px 8px;
  font-size: 12px;
  font-family: var(--font-mono);
  background: var(--bg-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-sm);
  color: var(--text-primary);
}

.custom-path-input:focus {
  outline: none;
  border-color: var(--accent-primary);
}

.custom-path-input:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.custom-path-apply-btn {
  padding: 6px 10px;
  font-size: 12px;
  background: var(--accent-primary);
  color: var(--text-inverse);
  border: none;
  border-radius: var(--radius-sm);
  cursor: pointer;
  white-space: nowrap;
}

.custom-path-apply-btn:hover:not(:disabled) {
  opacity: 0.9;
}

.custom-path-apply-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.custom-path-error {
  margin-top: 4px;
  font-size: 11px;
  color: var(--status-error, #ef5350);
}

.check-doc-link {
  display: inline-block;
  margin-top: 6px;
  font-size: 11px;
  color: var(--accent-primary);
  text-decoration: none;
}

.check-doc-link:hover {
  text-decoration: underline;
}

.check-btn-row {
  display: flex;
  gap: 8px;
  margin-top: 16px;
}

.check-auto-btn {
  flex: 1;
  padding: 10px;
  background: var(--status-success, #4caf50);
  color: var(--text-inverse);
  border: none;
  border-radius: var(--radius-md);
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
}

.check-auto-btn:hover:not(:disabled) {
  opacity: 0.9;
}

.check-auto-btn:disabled {
  opacity: 0.6;
  cursor: wait;
}

.check-retry-btn {
  flex: 1;
  padding: 10px;
  background: transparent;
  border: 1px solid var(--border-color);
  border-radius: var(--radius-md);
  font-size: 14px;
  font-weight: 600;
  color: var(--text-secondary);
  cursor: pointer;
}

.check-retry-btn:hover:not(:disabled) {
  border-color: var(--accent-primary);
  color: var(--accent-primary);
}

.check-retry-btn:disabled {
  opacity: 0.5;
  cursor: wait;
}

.check-cancel-btn {
  flex: 1;
  padding: 10px;
  background: transparent;
  border: 1px solid var(--status-error, #ef5350);
  color: var(--status-error, #ef5350);
  border-radius: var(--radius-md);
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
}

.check-cancel-btn:hover {
  background: var(--status-error, #ef5350);
  color: var(--text-inverse);
  opacity: 0.9;
}

/* 多任务进度 */
.install-progress-section {
  margin-top: 16px;
  padding: 16px;
  background: var(--bg-secondary);
  border-radius: var(--radius-md);
}

.install-tasks {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.install-task {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.install-task-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.install-task-name {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.install-task-status {
  font-size: 12px;
  color: var(--text-secondary);
}

.install-task-progress-bar {
  height: 6px;
  background: var(--bg-primary);
  border-radius: 3px;
  overflow: hidden;
}

.install-task-progress-fill {
  height: 100%;
  background: var(--accent-primary);
  transition: width 0.3s ease;
}

.install-task-message {
  margin-top: 4px;
  font-size: 11px;
  color: var(--text-secondary);
  word-break: break-word;
  line-height: 1.4;
}

.status-error {
  color: var(--status-error, #ef5350);
}

.status-cancelled {
  color: var(--text-tertiary);
}

.progress-fill-error {
  background: var(--status-error, #ef5350);
}

.progress-fill-cancelled {
  background: var(--text-tertiary);
}
</style>