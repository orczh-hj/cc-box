<template>
  <div class="project-select-view">
    <!-- 左侧：近期会话列表（手机断点：折叠段，点 header 展开/收起） -->
    <aside class="sessions-panel">
      <header class="panel-header" :class="{ collapsible: isMobile }" @click="isMobile && (sessionExpanded = !sessionExpanded)">
        <h2>{{ t('recentSessions') }}</h2>
        <svg v-if="isMobile" class="chevron" :class="{ expanded: sessionExpanded }" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <polyline points="6 9 12 15 18 9"/>
        </svg>
      </header>

      <div class="session-list" :class="{ collapsed: isMobile && !sessionExpanded }">
        <template v-if="!appStore.cacheLoaded">
          <div v-for="i in 4" :key="i" class="skeleton-item">
            <div class="skeleton-icon"></div>
            <div class="skeleton-text-group">
              <div class="skeleton-text skeleton-name"></div>
              <div class="skeleton-text skeleton-sub"></div>
            </div>
          </div>
        </template>
        <template v-else>
          <!-- 容器用 div 而非 button：内部要嵌关闭按钮（button 不可嵌套 button），
               与侧边栏 SessionItem 同构 -->
          <div
            v-for="session in recentSessions"
            :key="session.sessionId"
            class="session-item"
            @click="handleResumeSession(session)"
          >
            <svg class="session-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <polyline points="4 17 10 11 4 5"/>
              <line x1="12" y1="19" x2="20" y2="19"/>
            </svg>
            <div class="session-info">
              <span class="session-name">{{ session.name }}</span>
              <span class="session-project">{{ getProjectName(session.projectPath) }}</span>
            </div>
            <!-- 运行中的 Tab：关闭（与侧边栏 Open Tabs 一致——hover 浮现 / 触屏常显，
                 无二次确认；closeTab 先删 Tab 再 kill PTY 并重拉近期会话缓存）。
                 历史（未打开的）会话不给操作按钮：删除入口只保留在侧边栏 History -->
            <button
              v-if="session.tabId"
              class="action-btn close-action-btn"
              :title="t('close')"
              @click.stop="handleCloseSession(session.tabId)"
            >
              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="18" y1="6" x2="6" y2="18"/>
                <line x1="6" y1="6" x2="18" y2="18"/>
              </svg>
            </button>
            <span v-if="isSessionRunning(session.sessionId)" class="status-dot" :class="sessionDotClass(session)"></span>
            <span v-else class="session-time">{{ formatTimeAgo(session.lastActiveAt) }}</span>
          </div>

          <div v-if="recentSessions.length === 0" class="empty-sessions">
            <span>{{ t('noRecentSessions') }}</span>
          </div>
        </template>
      </div>

      <!-- 底部：启动参数设置 -->
      <footer class="startup-options">
        <div class="options-header">
          <span class="options-title">{{ t('startupOptions') }}</span>
        </div>

        <label class="option-item">
          <input type="checkbox" v-model="localOptions.skipPermissions" />
          <span class="option-label">{{ t('allow') }}</span>
          <code class="option-flag warning">skip-permissions</code>
        </label>

        <div class="option-item text-option">
          <span class="option-label">{{ t('customArgs') }}</span>
          <input type="text" v-model="localOptions.customArgs" :placeholder="t('customArgsPlaceholder')" />
        </div>

        <button
          class="save-default-btn"
          :class="{ saving: isSaving, success: saveSuccess }"
          :disabled="isSaving"
          @click="handleSaveDefault"
        >
          <span v-if="isSaving">{{ t('saving') }}</span>
          <span v-else-if="saveSuccess">{{ t('saved') }}</span>
          <span v-else>{{ t('saveAsDefault') }}</span>
        </button>
      </footer>
    </aside>

    <!-- 右侧：项目列表 -->
    <div class="projects-panel">
      <header class="panel-header">
        <div class="header-row">
          <h2>{{ t('projects') }}</h2>
          <div class="header-actions">
            <!-- 浏览器远程：连接断开指示（断开即现，恢复自动消失；与终端 header 一致） -->
            <div
              v-if="!isTauriEnv && connLevel !== 'ok'"
              class="header-btn conn-indicator"
              :title="t('connHeaderReconnecting')"
            >
              <span class="mini-spinner" aria-hidden="true"></span>
            </div>
            <!-- 浏览器/手机：窗口管理（列出窗口 / 新建窗口 / 关闭窗口，Broker 经 RPC 执行） -->
            <button
              v-if="showNewWindowBtn"
              class="header-btn launch-window-btn"
              :disabled="launching"
              :title="t('windowManage')"
              :aria-label="t('windowManage')"
              @click="handleLaunchWindow"
            >
              <img src="@/assets/icons/window.svg" alt="Windows" />
            </button>
            <!-- 窗口管理按钮（置顶/半屏停靠）：与终端 header 一致，仅桌面 Tauri -->
            <template v-if="isTauriEnv">
              <button class="header-btn" :class="{ active: appStore.alwaysOnTop }" @click="appStore.toggleAlwaysOnTop()" :title="t('toggleAlwaysOnTop', { key: cmd + '+Shift+T' })">
                <img v-if="appStore.alwaysOnTop" src="@/assets/icons/pin-active.svg" alt="Pin" />
                <img v-else src="@/assets/icons/pin.svg" alt="Pin" />
              </button>
              <button class="header-btn" @click="snapWindow('left')" :title="t('snapLeft', { key: ctrl + '+Shift+←' })">
                <img src="@/assets/icons/half-left.svg" alt="Snap left" />
              </button>
              <button class="header-btn" @click="snapWindow('right')" :title="t('snapRight', { key: ctrl + '+Shift+→' })">
                <img src="@/assets/icons/half-right.svg" alt="Snap right" />
              </button>
            </template>
            <!-- 设备切换——仅浏览器远程模式 -->
            <button v-if="!isTauriEnv" class="header-btn" @click="openDeviceSwitcher()" :title="t('deviceSwitchTitle')">
              <img src="@/assets/icons/desktop.svg" alt="Devices" />
            </button>
            <!-- 打赏引导（请作者喝杯咖啡）：距上次打开关于页 ≥7 天时动态
                 （进入首页摇晃一次），点击后打开设置 → 关于并记 7 天静默 -->
            <button
              class="header-btn donate-btn"
              :class="{ sway: donateSway }"
              :title="t('donateNudgeTitle')"
              :aria-label="t('donateNudgeTitle')"
              @click="handleDonateClick"
            >
              <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none">
                <!-- Saucer -->
                <ellipse class="saucer" cx="11.5" cy="20.5" rx="10" ry="2.5"/>
                <g class="coffee-body">
                  <!-- Handle -->
                  <path class="cup" fill-rule="evenodd"
                        d="M18 9h2a3.5 3.5 0 0 1 0 7h-3v-2h3 a1.5 1.5 0 0 0 0-3h-2V9Z"/>
                  <!-- Cup body -->
                  <path class="cup"
                        d="M3 9.5h16l-1.2 6.8 C17.3 19.2 14.8 21 11 21 s-6.3-1.8-6.8-4.7L3 9.5Z"/>
                  <!-- Cup rim -->
                  <ellipse class="cup" cx="11" cy="9.5" rx="8" ry="3.8"/>
                  <!-- Coffee surface -->
                  <ellipse class="liquid" cx="11" cy="9.5" rx="6.5" ry="2.8"/>
                  <!-- Heart-shaped latte art -->
                  <path class="foam"
                        d="M11 11.6 C9.8 10.9 7.5 10.1 7.5 9.1 C7.5 7.8 10 7.8 11 9 C12 7.8 14.5 7.8 14.5 9.1 C14.5 10.1 12.2 10.9 11 11.6Z"/>
                  <!-- Soft ceramic highlight -->
                  <path class="foam" opacity="0.35"
                        d="M5.3 13.2Q6.2 13.6 7.3 13.8 L8 17.5Q6.2 17 5.9 15.6Z"/>
                </g>
                <!-- Steam -->
                <g class="steam" opacity="0.85">
                  <path d="M8 5.2C4.8 3.2 9.5 2.4 7.8 0.5 C12 2.8 7 3.6 8 5.2Z"/>
                  <path d="M13.5 4.8C10.5 2.9 15 2 13.3 0 C17.5 2.3 12.5 3.2 13.5 4.8Z"/>
                </g>
              </svg>
            </button>
            <button class="settings-btn" @click="handleSettingsClick" :title="t('titleSettings', { key: ctrl + '+,' })">
              <img src="@/assets/icons/settings.svg" alt="Settings" />
              <span v-if="sidebarStore.updateAvailable" class="update-badge"></span>
            </button>
          </div>
        </div>
        <div class="search-box">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="11" cy="11" r="8"/>
            <line x1="21" y1="21" x2="16.65" y2="16.65"/>
          </svg>
          <input
            type="text"
            v-model="searchQuery"
            :placeholder="t('search')"
          />
        </div>
      </header>

      <div class="project-list" ref="projectListRef" @scroll="handleProjectScroll">
        <template v-if="!appStore.cacheLoaded">
          <div v-for="i in 6" :key="i" class="skeleton-item">
            <div class="skeleton-folder"></div>
            <div class="skeleton-text-group">
              <div class="skeleton-text skeleton-name"></div>
              <div class="skeleton-text skeleton-sub"></div>
            </div>
          </div>
        </template>
        <template v-else>
          <div
            v-for="project in filteredProjects"
            :key="project.path"
            class="project-row"
          >
            <button
              class="project-item"
              @click="$emit('selectProject', project.path)"
            >
              <svg class="folder-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>
              </svg>
              <div class="project-info">
                <span class="project-name">{{ project.name }}</span>
                <span class="project-path">{{ project.path }}</span>
              </div>
              <span v-if="getProjectRunningCount(project.path) > 0" class="running-number">
                {{ getProjectRunningCount(project.path) }}
              </span>
            </button>
            <button
              class="project-hide-btn"
              :title="t('hideProject')"
              :aria-label="t('hideProject')"
              @click.stop="hideConfirmPath = project.path"
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="18" y1="6" x2="6" y2="18"/>
                <line x1="6" y1="6" x2="18" y2="18"/>
              </svg>
            </button>
          </div>

          <div v-if="!searchQuery && appStore.hasMoreProjects && !appStore.isLoadingProjects" class="load-more-section">
            <button class="load-more-btn" @click="handleLoadMore">
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="12" y1="5" x2="12" y2="19"/>
                <line x1="5" y1="12" x2="19" y2="12"/>
              </svg>
              <span>{{ t('loadMoreProjects') }}</span>
            </button>
          </div>

          <div v-if="appStore.isLoadingProjects" class="loading-more">
            <span>{{ t('loading') }}</span>
          </div>

          <div v-if="filteredProjects.length === 0 && !appStore.isLoadingProjects" class="empty-list">
            <span v-if="searchQuery">{{ t('noMatchingProjects') }}</span>
            <span v-else>{{ t('noProjectsYet') }}</span>
          </div>
        </template>
      </div>

      <footer class="panel-footer">
        <button class="add-btn" @click="$emit('addProject')">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <line x1="12" y1="5" x2="12" y2="19"/>
            <line x1="5" y1="12" x2="19" y2="12"/>
          </svg>
          <span>{{ t('addProject') }}</span>
        </button>
      </footer>
    </div>

    <!-- 窗口管理（远程端：列出窗口 / 新建窗口 / 关闭窗口） -->
    <div v-if="windowManageOpen" class="confirm-overlay" @click.self="windowManageOpen = false">
      <div class="confirm-dialog new-window-dialog">
        <p class="confirm-text">{{ t('windowManageTitle') }}</p>
        <div class="window-list">
          <p class="window-list-title">{{ t('newWindowCurrentTitle') }}</p>
          <p v-if="sessionStore.knownInstances.length === 0" class="window-list-empty">
            {{ t('newWindowNoneHint') }}
          </p>
          <div
            v-for="inst in sessionStore.knownInstances"
            :key="inst.id"
            class="window-manage-item"
          >
            <div class="window-manage-main">
              <span class="window-manage-name">{{ inst.name }}</span>
              <!-- 窗口内会话快照：chips 换行排列，单个 chip 超宽省略，多窗口整列表滚动 -->
              <div v-if="inst.sessions?.length" class="window-session-chips">
                <span v-for="s in inst.sessions" :key="s.id" class="window-session-chip">
                  <span
                    class="status-dot chip-dot"
                    :class="s.pending ? 'pending' : (s.working ? 'working' : 'running')"
                  ></span>
                  <span class="chip-name">{{ sessionChipName(s) }}</span>
                  <span class="chip-project">{{ getProjectName(s.cwd) }}</span>
                </span>
              </div>
            </div>
            <button
              class="btn-danger window-close-btn"
              :disabled="closingInstanceId === inst.id"
              @click="handleCloseInstance(inst)"
            >
              {{ closingInstanceId === inst.id ? t('windowClosing') : t('closeWindow') }}
            </button>
          </div>
        </div>
        <div class="confirm-actions">
          <button class="btn-cancel" @click="windowManageOpen = false">{{ t('close') }}</button>
          <button class="btn-primary" :disabled="launching" @click="confirmNewWindow">
            {{ launching ? t('launchingWindow') : t('newWindow') }}
          </button>
        </div>
      </div>
    </div>

    <!-- 隐藏项目确认对话框（样式与设置页删除确认一致） -->
    <div v-if="hideConfirmPath" class="confirm-overlay" @click.self="hideConfirmPath = null">
      <div class="confirm-dialog">
        <p class="confirm-text">{{ t('hideProjectTitle', { name: hideConfirmName }) }}</p>
        <p class="confirm-hint">{{ t('hideProjectHint') }}</p>
        <div class="confirm-actions">
          <button class="btn-cancel" @click="hideConfirmPath = null">{{ t('cancel') }}</button>
          <button class="btn-danger" @click="confirmHideProject">{{ t('hideProjectConfirm') }}</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAppStore } from '@/stores/app'
import { useSessionStore } from '@/stores/session'
import { useSidebarStore } from '@/stores/sidebar'
import { useIsMobile } from '@/composables/useMediaQuery'
import { useToast } from '@/composables/useToast'
import { snapWindow } from '@/composables/useAppShortcuts'
import { ctrl, cmd } from '@/utils/platform'
import { isTauriEnv } from '@/api/platform'
import { spawnNewInstance, closeInstance, type SessionInfo } from '@/api/tauri'
import { canLaunchNewWindow } from '@/utils/remoteWindows'
import { uiConfirm } from '@/composables/useConfirm'
import { useDeviceSwitcher } from '@/composables/useDeviceSwitcher'
import { useConnHealth } from '@/composables/useConnHealth'

const { t } = useI18n()

const emit = defineEmits<{
  selectProject: [path: string]
  addProject: []
  resumeSession: [projectPath: string, sessionId: string, sessionName?: string]
  openSettings: []
}>()

const appStore = useAppStore()
const sessionStore = useSessionStore()
const sidebarStore = useSidebarStore()
const toast = useToast()
const { open: openDeviceSwitcher } = useDeviceSwitcher()
const { level: connLevel } = useConnHealth()
const searchQuery = ref('')
const projectListRef = ref<HTMLElement | null>(null)
const isMobile = useIsMobile()
/** 手机断点：近期会话折叠段展开状态（默认收起，只露 header） */
const sessionExpanded = ref(false)

const localOptions = ref({
  skipPermissions: appStore.claudeOptions.skipPermissions,
  customArgs: appStore.claudeOptions.customArgs
})

const isSaving = ref(false)
const saveSuccess = ref(false)

/** 远程模式：首页常驻「窗口管理」按钮（列出/新建/关闭窗口，Broker 侧兜底上限） */
const showNewWindowBtn = computed(() =>
  canLaunchNewWindow(isTauriEnv, sessionStore.remoteInstancesKnown),
)
const launching = ref(false)
/** 窗口管理弹窗（远程端：列出窗口 / 新建 / 关闭） */
const windowManageOpen = ref(false)
/** 正在关闭的窗口 id（按钮 pending 态，防连点） */
const closingInstanceId = ref<string | null>(null)

function handleLaunchWindow() {
  if (launching.value) return
  windowManageOpen.value = true
}

async function confirmNewWindow() {
  if (launching.value) return
  launching.value = true
  try {
    await spawnNewInstance()
    toast.success(t('newWindowCreated'))
  } catch (err) {
    toast.error(t('launchWindowFailed', { error: String(err) }))
  } finally {
    // 窗口注册/events 到达前保持短暂 pending，防连点
    window.setTimeout(() => { launching.value = false }, 3000)
  }
}

/** 会话 chip 展示名：服务端名缺失时用 sessionId 前 8 位兜底 */
function sessionChipName(s: { name?: string | null; sessionId?: string | null }): string {
  const n = s.name?.trim()
  if (n) return n
  return s.sessionId ? s.sessionId.slice(0, 8) : '…'
}

/** 关闭指定窗口：二次确认后经 Broker 执行（v1 旧窗口不可控时后端报错提示） */
async function handleCloseInstance(inst: { id: string; name: string }) {
  if (closingInstanceId.value) return
  const ok = await uiConfirm(t('closeWindowConfirm', { name: inst.name }), { danger: true })
  if (!ok) return
  closingInstanceId.value = inst.id
  try {
    await closeInstance(inst.id)
    toast.success(t('windowClosed', { name: inst.name }))
  } catch (err) {
    toast.error(t('closeWindowFailed', { error: String(err) }))
  } finally {
    closingInstanceId.value = null
  }
}

const projects = computed(() => appStore.cachedProjects)

/** 路径归一（与 appStore.isPathHidden 同口径：Windows 大小写不敏感） */
function normalizePath(p: string): string {
  return p.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase()
}

/** 用户本端打开过该项目（setCwd 记录）——隐藏项目的"会话已打开"例外判定 */
function openedByUser(projectPath: string): boolean {
  for (const p of appStore.openedProjectPaths) {
    if (normalizePath(p) === normalizePath(projectPath)) return true
  }
  return false
}

/** 近期会话条目：运行中 Tab 附带 tabId（关闭按钮用）；历史会话无 tabId、不可关闭 */
type RecentSession = SessionInfo & { tabId?: string }

/** 合并缓存的历史会话和当前运行中的 tabs。
 *  隐藏项目的会话不再进近期会话；例外：用户本端打开过该项目（运行中 Tab
 *  可能是远程端自动采纳的，未打开过的不算"已打开"） */
const recentSessions = computed<RecentSession[]>(() => {
  const result: RecentSession[] = []
  const addedIds = new Set<string>()

  // 先添加运行中的 tabs
  for (const tab of sessionStore.tabs.values()) {
    if (tab.status === 'running' && tab.sessionId) {
      if (appStore.isPathHidden(tab.projectPath) && !openedByUser(tab.projectPath)) continue
      addedIds.add(tab.sessionId)
      result.push({
        sessionId: tab.sessionId,
        tabId: tab.tabId,
        name: tab.name,
        projectPath: tab.projectPath,
        lastActiveAt: tab.lastActiveAt,
        working: tab.working,
        pending: tab.pending,
      })
    }
  }

  // 再添加缓存的历史会话（排除已在运行中的；隐藏项目双保险过滤）
  for (const session of appStore.cachedRecentSessions) {
    if (addedIds.has(session.sessionId)) continue
    if (appStore.isPathHidden(session.projectPath)) continue
    result.push(session)
  }

  // 按时间排序
  return result.sort((a, b) => b.lastActiveAt - a.lastActiveAt)
})

/** 运行中的 sessionId 集合（用于 recent sessions 标记） */
const runningSessionIds = computed<Set<string>>(() => {
  const ids = new Set<string>()
  for (const tab of sessionStore.tabs.values()) {
    if (tab.status === 'running' && tab.sessionId) {
      ids.add(tab.sessionId)
    }
  }
  return ids
})

/** 每个 project 的运行会话数 */
const projectRunningCounts = computed<Map<string, number>>(() => {
  const counts = new Map<string, number>()
  for (const tab of sessionStore.tabs.values()) {
    if (tab.status === 'running') {
      const current = counts.get(tab.projectPath) ?? 0
      counts.set(tab.projectPath, current + 1)
    }
  }
  return counts
})

/** 检查会话是否运行中 */
function isSessionRunning(sessionId: string): boolean {
  return runningSessionIds.value.has(sessionId)
}

/** 运行中会话的状态圆点 class */
function sessionDotClass(session: SessionInfo): string {
  if (session.working) return 'working'
  if (session.pending) return 'pending'
  return 'running'
}

/** 获取项目的运行会话数 */
function getProjectRunningCount(projectPath: string): number {
  return projectRunningCounts.value.get(projectPath) ?? 0
}

const filteredProjects = computed(() => {
  const query = searchQuery.value.toLowerCase()
  const openedSet = appStore.openedProjectPaths

  let list = projects.value
  if (query) {
    list = list.filter(p =>
      p.name.toLowerCase().includes(query) ||
      p.path.toLowerCase().includes(query)
    )
  }

  return [...list].sort((a, b) => {
    const aOpened = openedSet.has(a.path) ? 1 : 0
    const bOpened = openedSet.has(b.path) ? 1 : 0
    if (aOpened !== bOpened) return bOpened - aOpened
    return (b.lastDuration ?? 0) - (a.lastDuration ?? 0)
  })
})

function handleSettingsClick() {
  if (sidebarStore.updateAvailable) {
    sidebarStore.openSettings('update')
  } else {
    sidebarStore.openSettings()
  }
}

// ---- 打赏引导（咖啡图标） ----

/** 静默期：点击后图标保持静态的天数 */
const DONATE_NUDGE_INTERVAL = 7 * 24 * 3600 * 1000

/** 距上次打开关于页是否已过静默期（过了 = 图标恢复动态） */
const donateDynamic = computed(
  () => Date.now() - appStore.donateLastOpenedAt >= DONATE_NUDGE_INTERVAL,
)

/** 进入首页时摇晃一次（1.3s 后静止，不持续循环——持续动画是余光里的干扰源） */
const donateSway = ref(false)

onMounted(() => {
  if (!donateDynamic.value) return
  if (window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) return
  donateSway.value = true
  window.setTimeout(() => { donateSway.value = false }, 1300)
})

function handleDonateClick() {
  void appStore.markDonateNudgeOpened()
  sidebarStore.openSettings('about')
}

function handleProjectScroll() {
  const el = projectListRef.value
  if (!el || searchQuery.value) return

  const nearBottom = el.scrollTop + el.clientHeight >= el.scrollHeight - 80
  if (nearBottom && appStore.hasMoreProjects && !appStore.isLoadingProjects) {
    appStore.loadMoreProjects()
  }
}

function handleLoadMore() {
  if (!appStore.isLoadingProjects && appStore.hasMoreProjects) {
    appStore.loadMoreProjects()
  }
}

watch(localOptions, (val) => {
  appStore.setClaudeOptions(val)
}, { deep: true })

function getProjectName(projectPath: string): string {
  const parts = projectPath.replace(/\\/g, '/').split('/')
  return parts[parts.length - 1] || projectPath
}

function formatTimeAgo(timestamp: number): string {
  const diff = Date.now() - timestamp
  const minutes = Math.floor(diff / 60000)
  const hours = Math.floor(diff / 3600000)
  const days = Math.floor(diff / 86400000)
  if (minutes < 1) return 'now'
  if (minutes < 60) return `${minutes}m`
  if (hours < 24) return `${hours}h`
  return `${days}d`
}

function handleResumeSession(session: SessionInfo) {
  emit('resumeSession', session.projectPath, session.sessionId, session.name)
}

/** 关闭运行中的 Tab：与侧边栏会话管理、Alt+W 走同一个 closeTab */
function handleCloseSession(tabId: string) {
  sessionStore.closeTab(tabId)
}

/** 隐藏项目：弹窗二次确认（防误触）；确认后列表原地移除，重新添加该项目时自动恢复展示 */
const hideConfirmPath = ref<string | null>(null)

const hideConfirmName = computed(() => {
  const p = projects.value.find(x => x.path === hideConfirmPath.value)
  return p?.name ?? hideConfirmPath.value ?? ''
})

function confirmHideProject() {
  const path = hideConfirmPath.value
  hideConfirmPath.value = null
  if (path) void appStore.hideProject(path)
}

async function handleSaveDefault() {
  isSaving.value = true
  saveSuccess.value = false
  const success = await appStore.saveAsDefault()
  isSaving.value = false
  if (success) {
    saveSuccess.value = true
    setTimeout(() => { saveSuccess.value = false }, 3000)
  }
}
</script>

<style scoped>
.project-select-view {
  display: flex;
  /* 本组件根元素同时挂 .overlay-view（fixed + top/bottom 定高）：不可再设
   * height:100%（相对视口解析，会顶掉 bottom 推导、底部溢出一个标题栏高） */
  background: var(--bg-primary);
}

/* 左侧近期会话面板 */
.sessions-panel {
  width: 280px;
  background: var(--bg-secondary);
  border-right: 1px solid var(--border-color);
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
}

.sessions-panel .panel-header {
  padding: 16px;
  border-bottom: 1px solid var(--border-color);
}

.sessions-panel .panel-header h2 {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
  letter-spacing: -0.3px;
}

.session-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}

.session-item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 10px 12px;
  border: none;
  background: transparent;
  border-radius: var(--radius-md);
  cursor: pointer;
  text-align: left;
  transition: all 0.15s ease;
}

.session-item:hover {
  background: var(--hover-bg);
}

.session-icon {
  flex-shrink: 0;
  color: var(--text-tertiary);
  transition: color 0.15s ease;
}

.session-item:hover .session-icon {
  color: var(--accent-gold);
}

.session-info {
  flex: 1;
  min-width: 0;
}

.session-name {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.session-project {
  font-size: 11px;
  color: var(--text-tertiary);
  display: block;
}

.session-time {
  font-size: 11px;
  color: var(--text-tertiary);
  flex-shrink: 0;
}

/* 条目操作按钮（与侧边栏 SessionItem 的 action-btn 一致）：运行中的 Tab = 关闭 ×；
 * 历史会话不给按钮。显示规则与本页项目行的 project-hide-btn 同构：默认常显，只有
 * hover 设备才收起、移入条目浮现（触屏 / 窄屏无需 hover 即可见）。
 * padding:0 不可省：<button> 的 UA 默认 padding 是 4px 12px，叠加全局
 * box-sizing:border-box 与 width:20px 后内容区为负，SVG 图标被压成零宽——按钮
 * 在、占位在，肉眼却看不见。侧边栏同类按钮靠 SessionsPanel 的
 * :deep(.action-btn){padding:0;width:24px} 兜底，这里没有那层 */
.action-btn {
  width: 20px;
  height: 20px;
  padding: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: 3px;
  flex-shrink: 0;
}

.action-btn:hover {
  background: var(--hover-bg);
  color: var(--text-primary);
}

@media (hover: hover) {
  .session-item:not(:hover) .action-btn {
    opacity: 0;
    visibility: hidden;
    transition: opacity 0.15s ease, visibility 0s 0.15s;
  }

  .session-item:hover .action-btn {
    opacity: 1;
    visibility: visible;
    transition: opacity 0.15s ease, visibility 0s;
  }
}

/* 状态圆点（与 SessionItem 样式一致） */
.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  flex-shrink: 0;
  transition: background 0.3s ease;
}

.status-dot.running {
  background: var(--status-success);
}

.status-dot.working {
  background: var(--status-success);
  animation: status-pulse 2.5s ease-in-out infinite;
}

.status-dot.pending {
  background: var(--accent-gold);
  animation: status-pulse 2s ease-in-out infinite;
}

@keyframes status-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.6; }
}

.empty-sessions {
  padding: 32px;
  text-align: center;
  color: var(--text-secondary);
  font-size: 13px;
}

/* 底部启动参数 */
.startup-options {
  border-top: 1px solid var(--border-color);
  padding: 12px;
}

.options-header {
  margin-bottom: 8px;
}

.options-title {
  font-size: 11px;
  font-weight: 600;
  color: var(--text-tertiary);
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.option-item {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
  cursor: pointer;
}

.option-item input[type="checkbox"] {
  width: 14px;
  height: 14px;
  accent-color: var(--accent-primary);
}

.option-label {
  font-size: 12px;
  color: var(--text-primary);
}

.option-flag {
  font-size: 10px;
  padding: 1px 5px;
  background: var(--bg-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-sm);
  font-family: var(--font-mono);
  color: var(--text-secondary);
}

.option-flag.warning {
  color: var(--status-error);
  border-color: rgba(196, 92, 74, 0.3);
}

.text-option {
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
}

.text-option input[type="text"] {
  width: 100%;
  padding: 6px 10px;
  background: var(--bg-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-md);
  font-size: 12px;
  color: var(--text-primary);
  transition: border-color 0.15s ease;
}

.text-option input[type="text"]:focus {
  outline: none;
  border-color: var(--focus-ring);
}

.save-default-btn {
  margin-top: 8px;
  padding: 8px 12px;
  background: transparent;
  border: 1px solid var(--border-color);
  border-radius: var(--radius-md);
  font-size: 11px;
  color: var(--text-secondary);
  cursor: pointer;
  transition: all 0.15s ease;
  width: 100%;
}

.save-default-btn:hover:not(:disabled):not(.success) {
  border-color: var(--accent-primary);
  color: var(--accent-primary);
}

.save-default-btn.saving {
  opacity: 0.6;
  cursor: wait;
}

.save-default-btn.success {
  border-color: var(--status-success);
  color: var(--status-success);
  background: rgba(61, 140, 110, 0.1);
}

/* 右侧项目列表 */
.projects-panel {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-width: 400px;
}

.projects-panel .panel-header {
  padding: 16px 20px;
  border-bottom: 1px solid var(--border-color);
}

.header-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
}

/* 右侧操作按钮组（窗口管理 + 设置，规格与 TerminalHeader 一致） */
.header-actions {
  display: flex;
  align-items: center;
  gap: 2px;
  flex-shrink: 0;
}

.header-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: 6px;
  transition: all 0.15s ease;
}

.header-btn img {
  width: 18px;
  height: 18px;
}

.header-btn:hover {
  background: var(--hover-bg);
  color: var(--text-primary);
}

.header-btn.active {
  color: var(--accent-color);
}

.mini-spinner {
  width: 14px;
  height: 14px;
  border: 2px solid var(--border-color);
  border-top-color: var(--accent-color);
  border-radius: 50%;
  animation: conn-spin 0.9s linear infinite;
}

@keyframes conn-spin {
  to { transform: rotate(360deg); }
}

.projects-panel .panel-header h2 {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
  letter-spacing: -0.3px;
}

/* 与 .header-btn 同规格（32px 按钮 / 18px 图标 / 不透明）：窗口、设备、设置三个
   图标并排，规格不一致会看出大小与深浅差异 */
.settings-btn {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: 6px;
  transition: all 0.15s ease;
}

.update-badge {
  position: absolute;
  top: 4px;
  right: 4px;
  width: 8px;
  height: 8px;
  background: var(--status-error);
  border-radius: 50%;
  border: 2px solid var(--bg-primary);
  animation: pulse 2s ease-in-out infinite;
}

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.6; }
}

.settings-btn img {
  width: 18px;
  height: 18px;
}

/* 打赏引导咖啡图标（彩色小插画，非单色工具图标）：配色按主题分两套，
 * class 来自 SVG（cup/liquid/foam/saucer/steam）；摇晃只出现在进入首页的
 * 一次（.sway 挂上 1.3s 后由脚本移除），平时完全静态 */
.donate-btn svg {
  width: 20px;
  height: 20px;
  overflow: visible;
}

.donate-btn .cup { fill: #c98245; }
.donate-btn .liquid { fill: #653820; }
.donate-btn .foam { fill: #fff0d4; }
.donate-btn .saucer { fill: #e8b96b; }
.donate-btn .steam { fill: #c5a080; }

:root[data-theme='dark'] .donate-btn .cup { fill: #e5a460; }
:root[data-theme='dark'] .donate-btn .liquid { fill: #78452b; }
:root[data-theme='dark'] .donate-btn .foam { fill: #fff4df; }
:root[data-theme='dark'] .donate-btn .saucer { fill: #b88a48; }
:root[data-theme='dark'] .donate-btn .steam { fill: #dec3a5; }

.donate-btn:hover svg {
  transform: scale(1.12);
}

.donate-btn svg {
  transition: transform 0.15s ease;
}

.donate-btn.sway .coffee-body {
  transform-origin: 50% 85%;
  animation: coffee-shake 1.2s ease-in-out;
}

.donate-btn.sway .steam {
  animation: coffee-steam-drift 1.2s ease-in-out;
}

@keyframes coffee-shake {
  0%, 100% { transform: rotate(0deg); }
  20% { transform: rotate(-6deg); }
  40% { transform: rotate(6deg); }
  60% { transform: rotate(-3deg); }
  80% { transform: rotate(3deg); }
}

@keyframes coffee-steam-drift {
  0% { transform: translateY(0); opacity: 0.85; }
  50% { transform: translateY(-1.5px); opacity: 1; }
  100% { transform: translateY(-3px); opacity: 0.4; }
}

@media (prefers-reduced-motion: reduce) {
  .donate-btn.sway .coffee-body,
  .donate-btn.sway .steam {
    animation: none;
  }
}

.settings-btn:hover {
  background: var(--hover-bg);
  color: var(--text-primary);
}

.search-box {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-md);
  transition: border-color 0.15s ease;
}

.search-box:focus-within {
  border-color: var(--focus-ring);
}

.search-box svg {
  color: var(--text-secondary);
}

.search-box input {
  flex: 1;
  border: none;
  background: transparent;
  font-size: 13px;
  color: var(--text-primary);
  outline: none;
}

.search-box input::placeholder {
  color: var(--text-secondary);
}

.project-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}

/* 项目行 = 打开按钮 + 隐藏按钮（button 不可嵌套，row 包两个平级按钮） */
.project-row {
  display: flex;
  align-items: center;
  gap: 4px;
}

.project-row .project-item {
  flex: 1;
  min-width: 0;
}

.project-item {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 12px 16px;
  border: none;
  background: transparent;
  border-radius: var(--radius-md);
  cursor: pointer;
  text-align: left;
  transition: all 0.15s ease;
}

.project-item:hover {
  background: var(--bg-secondary);
}

.folder-icon {
  flex-shrink: 0;
  color: var(--text-secondary);
  transition: color 0.15s ease;
}

.project-item:hover .folder-icon {
  color: var(--accent-gold);
}

.project-info {
  flex: 1;
  min-width: 0;
}

.project-name {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  display: block;
}

.project-path {
  font-size: 12px;
  color: var(--text-secondary);
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* 运行会话数（绿色数字） */
.running-number {
  font-size: 12px;
  color: var(--status-success);
  font-weight: 500;
  flex-shrink: 0;
}

/* 隐藏项目按钮：触屏常显（无 hover）；hover 设备移入项目行时浮现（包 @media (hover: hover)） */
.project-hide-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 26px;
  height: 26px;
  flex-shrink: 0;
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-tertiary);
  cursor: pointer;
  transition: all 0.15s ease;
}

.project-hide-btn:hover {
  color: var(--text-primary);
  background: var(--bg-secondary);
}

@media (hover: hover) {
  .project-hide-btn {
    opacity: 0;
  }

  .project-row:hover .project-hide-btn,
  .project-hide-btn:focus-visible {
    opacity: 1;
  }
}

/* 隐藏确认对话框（与设置页 ProvidersSection 删除确认同构） */
.confirm-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.3);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 300;
}

.confirm-dialog {
  background: var(--bg-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-lg);
  padding: 24px;
  /* 手机视口内收缩 */
  min-width: min(320px, calc(100vw - 64px));
  box-shadow: var(--shadow-xl);
}

.confirm-text {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  margin: 0 0 6px 0;
}

.confirm-hint {
  font-size: 12px;
  color: var(--text-tertiary);
  margin: 0 0 20px 0;
}

.confirm-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}

.confirm-actions .btn-cancel {
  padding: 7px 18px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-md);
  font-size: 13px;
  cursor: pointer;
  font-family: var(--font-sans);
}

.confirm-actions .btn-cancel:hover {
  background: var(--hover-bg);
}

.confirm-actions .btn-primary {
  padding: 7px 18px;
  background: var(--accent-primary);
  color: #fff;
  border: none;
  border-radius: var(--radius-md);
  font-size: 13px;
  cursor: pointer;
  font-family: var(--font-sans);
}

.confirm-actions .btn-primary:hover {
  opacity: 0.9;
}

/* 新建窗口确认：当前窗口列表（只读展示，帮助远程端确认目标设备状态） */
.new-window-dialog {
  min-width: min(360px, calc(100vw - 64px));
}

.window-list {
  margin: 0 0 18px 0;
  padding: 8px 10px;
  background: var(--bg-secondary);
  border-radius: var(--radius-md);
  /* 多窗口 + 多会话：限高滚动，不撑破弹窗（手机上 50vh 仍留出按钮区） */
  max-height: min(50vh, 340px);
  overflow-y: auto;
}

.window-list-title {
  margin: 0 0 6px 0;
  font-size: 11px;
  font-weight: 600;
  color: var(--text-tertiary);
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.window-list-item {
  margin: 0;
  padding: 5px 0;
  font-size: 13px;
  color: var(--text-primary);
  border-bottom: 1px solid var(--border-color);
}

.window-list-item:last-child {
  border-bottom: none;
}

.window-list-empty {
  margin: 0;
  padding: 4px 0;
  font-size: 12px;
  color: var(--text-tertiary);
}

/* 窗口管理条目：窗口名 + 会话 chips + 关闭按钮 */
.window-manage-item {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
  padding: 5px 0;
  border-bottom: 1px solid var(--border-color);
}

.window-manage-item:last-child {
  border-bottom: none;
}

.window-manage-main {
  flex: 1;
  min-width: 0;
}

.window-manage-name {
  font-size: 13px;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* 窗口内会话：chips 换行排列（不横向溢出）；单个 chip 超宽省略 */
.window-session-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 4px;
}

.window-session-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  max-width: 100%;
  padding: 2px 8px;
  background: var(--bg-primary);
  border: 1px solid var(--border-color);
  border-radius: 999px;
  font-size: 11px;
  line-height: 1.4;
  overflow: hidden;
}

.chip-dot {
  width: 6px;
  height: 6px;
}

.chip-name {
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  min-width: 0;
}

.chip-project {
  color: var(--text-tertiary);
  flex-shrink: 0;
}

.window-manage-item .window-close-btn {
  flex-shrink: 0;
  padding: 3px 10px;
  font-size: 12px;
}

.window-close-btn:disabled {
  opacity: 0.6;
  cursor: default;
}

.confirm-actions .btn-danger,
.window-close-btn {
  padding: 7px 18px;
  background: var(--status-error);
  color: #fff;
  border: none;
  border-radius: var(--radius-md);
  font-size: 13px;
  cursor: pointer;
  font-family: var(--font-sans);
}

.empty-list {
  padding: 32px;
  text-align: center;
  color: var(--text-secondary);
  font-size: 13px;
}

.load-more-section {
  padding: 16px;
  text-align: center;
}

.load-more-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 10px 20px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-md);
  color: var(--text-secondary);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s ease;
}

.load-more-btn:hover {
  border-color: var(--accent-primary);
  color: var(--accent-primary);
  background: var(--hover-bg);
}

.load-more-btn svg {
  opacity: 0.7;
}

.load-more-btn:hover svg {
  opacity: 1;
}

.loading-more {
  padding: 16px;
  text-align: center;
  color: var(--text-tertiary);
  font-size: 12px;
}

.panel-footer {
  padding: 12px 16px;
  border-top: 1px solid var(--border-color);
}

.add-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  width: 100%;
  padding: 10px 16px;
  background: transparent;
  border: 1px dashed var(--border-dark);
  border-radius: var(--radius-md);
  color: var(--text-secondary);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s ease;
}

.add-btn:hover {
  border-color: var(--accent-primary);
  color: var(--accent-primary);
  border-style: solid;
}

/* 滚动条 */
.session-list::-webkit-scrollbar,
.project-list::-webkit-scrollbar {
  width: 6px;
}

.session-list::-webkit-scrollbar-thumb,
.project-list::-webkit-scrollbar-thumb {
  background: var(--border-dark);
  border-radius: 3px;
}

.session-list::-webkit-scrollbar-track,
.project-list::-webkit-scrollbar-track {
  background: transparent;
}

/* 骨架屏 */
@keyframes skeleton-pulse {
  0%, 100% { opacity: 0.4; }
  50% { opacity: 0.8; }
}

.skeleton-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
}

.skeleton-icon,
.skeleton-folder {
  width: 16px;
  height: 16px;
  border-radius: 3px;
  background: var(--border-color);
  animation: skeleton-pulse 1.5s ease-in-out infinite;
  flex-shrink: 0;
}

.skeleton-folder {
  width: 18px;
  height: 18px;
}

.skeleton-text-group {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.skeleton-text {
  border-radius: 3px;
  background: var(--border-color);
  animation: skeleton-pulse 1.5s ease-in-out infinite;
}

.skeleton-name {
  width: 60%;
  height: 13px;
}

.skeleton-sub {
  width: 80%;
  height: 11px;
}

/* ============================================
 * 手机断点（≤768px 且触屏）：双栏 → 单栏纵向堆叠
 * 近期会话变折叠段（默认收起），项目列表占满宽
 * ============================================ */
@media (max-width: 768px) and (hover: none) {
  .project-select-view {
    flex-direction: column;
  }

  .sessions-panel {
    width: 100%;
    border-right: none;
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
  }

  /* 可折叠 header（chevron 旋转指示） */
  .sessions-panel .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    cursor: pointer;
    padding: 12px 16px;
  }

  .chevron {
    color: var(--text-tertiary);
    transition: transform 0.2s ease;
  }

  .chevron.expanded {
    transform: rotate(180deg);
  }

  /* 收起时完全隐藏列表；展开时限高（余下留给项目列表） */
  .session-list {
    max-height: 40vh;
  }

  .session-list.collapsed {
    display: none;
  }

  /* 手机首页不显示启动参数（skip-permissions/自定义参数）：屏幕空间留给列表，
   * 选项仍在桌面端/会话启动默认值中管理 */
  .startup-options {
    display: none;
  }

  /* 启动参数保留（轻量，不折叠） */
  .projects-panel {
    min-width: 0;
    /* column 布局中允许收缩到内容以下，project-list 才能出现滚动区 */
    min-height: 0;
  }
}
</style>
