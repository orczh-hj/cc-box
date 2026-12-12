import { defineStore } from 'pinia'
import { ref, computed, reactive } from 'vue'
import { uuid } from '@/utils/uuid'
import { SESSION_NAME_PLACEHOLDER, isPlaceholderSessionName } from '@/utils/session-name'
import type { RemoteSession } from '../../remote/protocol/protocol'
import {
  getSessions,
  getSessionDetails,
  deleteHistorySession,
  ptyKill,
  searchSessionMessages,
  markSessionViewed
} from '@/api/tauri'
import { useAppStore } from './app'
import { buildSearchRegex } from '@/utils/highlight'
import type { SessionSearchResult, SessionInfo } from '@/types'

// ==================== Tab-Centric 数据模型 ====================

/**
 * 终端 Tab — 跨越 PTY 生命周期的稳定 UI 单元
 *
 * - Tab 创建后一直存在，直到用户主动关闭
 * - PTY 退出后 status 变为 stopped，但 Tab 保留
 * - 有 sessionId 的 stopped Tab 可以 --resume 重启
 * - 无 sessionId 的 stopped Tab 重启时作为新会话
 */
export interface TerminalTab {
  tabId: string
  projectPath: string
  ptyId: string | null
  sessionId: string | null
  /** sessionId 演变历史（CLI --resume 会 fork 出新 id，旧 id 仍属同一对话） */
  sessionIds: string[]
  name: string
  status: 'starting' | 'running' | 'stopped'
  createdAt: number
  lastActiveAt: number
  working: boolean           // 正在工作中（用户发送消息后、响应返回前）
  model?: string
  pending: boolean           // 需要用户关注
  isResume: boolean          // 是否为恢复历史会话（创建时已有 sessionId）
  takenOver?: boolean        // 终端已被远程（手机）接管，显示遮罩
  /** 多实例远程：会话所属 CC-Box 实例（浏览器远程模式，桌面模式缺失） */
  instanceId?: string
  instanceName?: string
}

/**
 * 历史会话（从 Claude 原生数据读取，未被 Tab 占用）
 */
export interface HistorySession {
  sessionId: string
  name: string
  projectPath: string
  lastActiveAt: number
}

/** Gateway 名单中单窗口的会话快照（窗口管理展示用） */
export interface InstanceSessionInfo {
  id: string
  name?: string | null
  cwd: string
  sessionId?: string | null
  working?: boolean
  pending?: boolean
}

/** 多实例远程：Gateway 下发的单个实例（窗口）条目 */
export interface KnownInstance {
  id: string
  name: string
  /** 窗口内会话快照（instances-changed 载荷；旧桌面端缺失） */
  sessions?: InstanceSessionInfo[]
}

// ==================== Store ====================

export const useSessionStore = defineStore('session', () => {
  // ---- State ----
  const tabs = reactive(new Map<string, TerminalTab>())
  const activeTabId = ref<string | null>(null)
  /** 项目级历史会话缓存 Map */
  const historyCacheMap = reactive(new Map<string, HistorySession[]>())
  /** 已发起过 transcript 补名的 sessionId（见 resolvePlaceholderNames） */
  const resolvedNameSessionIds = new Set<string>()
  /** 当前展示历史会话的项目路径 */
  const currentHistoryProject = ref<string>('')
  /** 正在加载的项目路径（去重用） */
  const inflightLoadProject = ref<string | null>(null)
  const searchQuery = ref<string>('')
  /** 多实例远程：下一次 createTab 的实例归属（新建/恢复前的选择结果；
   *  createTab 消费后清空——桌面模式恒 null 无影响） */
  const pendingInstanceId = ref<string | null>(null)
  /** 多实例远程：Gateway 下发的全量实例名单（含零运行会话的实例与窗口内
   *  会话快照；单实例/桌面为空——knownInstances 回退按 Tab 推导） */
  const remoteInstances = ref<KnownInstance[]>([])
  /** 是否已收到过 Gateway 的实例名单（含空名单）：用于零窗口 UI 判定，
   *  避免首帧前把“尚未加载”误判为“没有窗口” */
  const remoteInstancesKnown = ref<boolean>(false)
  const isLoading = ref<boolean>(false)
  const isLoadingMore = ref<boolean>(false)
  const messageSearchResults = ref<SessionSearchResult[]>([])
  /** 正则搜索开关（会话级，不落盘：默认始终是简单搜索） */
  const searchRegex = ref(false)
  /** 消息搜索进行中（含防抖等待） */
  const isSearching = ref(false)
  /** 搜索请求序号：响应回来时与当前值不等即为过期 */
  let searchSeq = 0
  let messageSearchTimer: ReturnType<typeof setTimeout> | null = null

  // ---- Computed ----

  const activeTab = computed<TerminalTab | null>(() => {
    if (!activeTabId.value) return null
    return tabs.get(activeTabId.value) ?? null
  })

  /** 当前项目的 Tab 列表 */
  const projectTabs = computed<TerminalTab[]>(() => {
    // 不在这里过滤，因为 projectPath 需要外部传入
    return [...tabs.values()]
  })

  /** 已知实例集合（新建/恢复时供实例选择）：收到过 Gateway 名单后以名单为
   *  唯一来源——已关窗口的残留 Tab 不能再推导成幽灵条目（否则窗口管理里
   *  关掉的窗口一直不消失）；仅旧桌面/单实例（从不下发名单）回退 Tab 推导 */
  const knownInstances = computed<KnownInstance[]>(() => {
    // 浅拷贝：不把 store 内部数组引用泄露给消费者（避免绕过 setRemoteInstances
    // 直接改数组，也让 App.vue 的 JSON.stringify 名单比较保持可靠）
    if (remoteInstancesKnown.value) return [...remoteInstances.value]
    const out = new Map<string, string>()
    for (const t of tabs.values()) {
      if (t.instanceId && !out.has(t.instanceId)) {
        out.set(t.instanceId, t.instanceName || `窗口 ${out.size + 1}`)
      }
    }
    return [...out].map(([id, name]) => ({ id, name }))
  })

  /** 应用 Gateway 下发的实例名单（instances-changed 事件载荷） */
  function setRemoteInstances(list: KnownInstance[]) {
    remoteInstances.value = list
    remoteInstancesKnown.value = true
  }

  /** 新连接/切换设备：清空名单并回到“尚未加载” */
  function resetRemoteInstances() {
    remoteInstances.value = []
    remoteInstancesKnown.value = false
  }

  /**
   * 窗口被关闭：移除属于这些实例的 Tab。窗口关闭 = 宿主进程连同全部 PTY
   * 一起退出，这些 Tab 是死条目——只置 stopped 会永远留在侧边栏（与其他
   * 端「会话已不存在」的状态不一致）。不 ptyKill：PTY 在宿主上已死，本端
   * 无权也无需清理。受影响项目的历史缓存后台同步（被占用的会话回到历史），
   * 近期会话缓存一并重拉。
   */
  function removeTabsForInstances(instanceIds: string[]) {
    if (instanceIds.length === 0) return
    const ids = new Set(instanceIds)
    const projects = new Set<string>()
    for (const [tabId, tab] of tabs) {
      if (tab.instanceId && ids.has(tab.instanceId)) {
        projects.add(tab.projectPath)
        tabs.delete(tabId)
      }
    }
    if (activeTabId.value && !tabs.has(activeTabId.value)) {
      const remaining = [...tabs.values()].sort((a, b) => b.lastActiveAt - a.lastActiveAt)
      activeTabId.value = remaining[0]?.tabId ?? null
    }
    refreshRecentSessionsFromBackend()
    for (const p of projects) void syncHistory(p)
  }

  /** 浏览器模式切换设备：丢弃上一台设备的 Tab/历史缓存。
   *  不 kill PTY——PTY 属于另一台设备，本端无权也不应结束它们。 */
  function resetRemoteTabs() {
    tabs.clear()
    activeTabId.value = null
    historyCacheMap.clear()
    resolvedNameSessionIds.clear()
    currentHistoryProject.value = ''
    inflightLoadProject.value = null
    pendingInstanceId.value = null
    resetRemoteInstances()
  }

  /** 运行中的 Tab ID 列表 */
  const runningTabIds = computed<string[]>(() => {
    return [...tabs.values()]
      .filter(t => t.status === 'running')
      .map(t => t.tabId)
  })

  /** 已被 Tab 占用的 sessionId 集合（含演变历史——resume fork 出的新旧 id 都算占用） */
  const claimedSessionIds = computed<Set<string>>(() => {
    const ids = new Set<string>()
    for (const tab of tabs.values()) {
      for (const sid of tab.sessionIds) ids.add(sid)
    }
    return ids
  })

  /** 未被 Tab 占用的历史会话（去重 + 过滤） */
  const historySessions = computed<HistorySession[]>(() => {
    const cached = historyCacheMap.get(currentHistoryProject.value) ?? []
    const claimed = claimedSessionIds.value
    const seen = new Set<string>()
    return cached.filter(s => {
      if (claimed.has(s.sessionId) || seen.has(s.sessionId)) return false
      seen.add(s.sessionId)
      return true
    })
  })

  // ---- Tab 生命周期 ----

  /** 实例展示名：Gateway 名单优先，其次从已有 Tab 推导 */
  function instanceNameOf(instanceId: string): string | undefined {
    return remoteInstances.value.find(i => i.id === instanceId)?.name
      ?? [...tabs.values()].find(t => t.instanceId === instanceId)?.instanceName
  }

  /**
   * 创建新 Tab
   * @returns tabId
   */
  function createTab(projectPath: string, opts?: {
    sessionId?: string
    name?: string
    /** 显式归属（采纳远端会话）；缺省消费 pendingInstanceId（用户选择） */
    instanceId?: string
    instanceName?: string
  }): string {
    const tabId = uuid()
    const now = Date.now()
    const explicitInst = opts?.instanceId
    const instId = explicitInst ?? pendingInstanceId.value ?? undefined

    tabs.set(tabId, {
      tabId,
      projectPath,
      ptyId: null,
      sessionId: opts?.sessionId ?? null,
      sessionIds: opts?.sessionId ? [opts.sessionId] : [],
      name: opts?.name ?? (opts?.sessionId ? opts.sessionId.slice(0, 8) : SESSION_NAME_PLACEHOLDER),
      status: 'stopped',
      createdAt: now,
      lastActiveAt: now,
      working: false,
      pending: false,
      isResume: !!opts?.sessionId,
      // 多实例：显式归属优先，否则消费入口处的实例选择（spawn 时随 session.create 路由）
      instanceId: instId,
      instanceName: opts?.instanceName
        ?? (instId ? instanceNameOf(instId) : undefined),
    })
    // 显式归属（采纳远端会话）不消费用户选择；其余路径建 Tab 即用掉选择
    if (explicitInst === undefined) pendingInstanceId.value = null

    return tabId
  }

  /**
   * 为 Tab 启动 PTY
   * 调用者需要在拿到 ptyId 后传入
   */
  function setTabPty(tabId: string, ptyId: string) {
    const tab = tabs.get(tabId)
    if (!tab) return
    tab.ptyId = ptyId
    tab.status = 'running'
    tab.lastActiveAt = Date.now()
  }

  /**
   * 浏览器远程模式：采纳服务端运行中的会话列表（刷新/新设备连接后的恢复入口）。
   * 已有同 ptyId 的 Tab 仅更新 working/pending；新会话建 Tab 绑定 ptyId
   * （不 attach——用户点击 Tab 时才接管控制权，独占语义保持）。
   * Tab 名唯一来源 = 服务端 RemoteSession.name（display_name 优先，缺失时
   * 服务端按 transcript 解析，与历史/近期列表同名），前端不查历史缓存补名。
   * 无名时：有 sessionId 用占位名（占位类名可被 hook 自动命名、后续 sessions.list
   * 对齐；兼容旧桌面端另经 resolvePlaceholderNames 按 transcript 补名），否则用项目名
   */
  function adoptRemoteSessions(list: RemoteSession[]) {
    for (const s of list) {
      const serverName = s.name?.trim()
      const existing = getTabByPtyId(s.id)
      if (existing) {
        existing.working = s.working
        existing.pending = s.pending
        existing.lastActiveAt = Date.now()
        if (s.sessionId && existing.sessionId !== s.sessionId) {
          setTabSessionId(existing.tabId, s.sessionId)
        }
        existing.instanceId = s.instanceId
        existing.instanceName = s.instanceName
        // 采纳时名尚未就绪（占位类名）的 Tab：服务端名到了就对齐；用户改过/自动命名的不动
        if (serverName && isPlaceholderSessionName(existing.name, existing.sessionId)) {
          existing.name = serverName
        }
        continue
      }
      const parts = s.cwd.replace(/\\/g, '/').split('/')
      const name = serverName
        || (s.sessionId ? SESSION_NAME_PLACEHOLDER : parts[parts.length - 1] || s.cwd)
      // 显式归属：不消费 pendingInstanceId（用户选择只属于其下一步新建/恢复）
      const tabId = createTab(s.cwd, {
        name,
        sessionId: s.sessionId,
        instanceId: s.instanceId,
        instanceName: s.instanceName,
      })
      setTabPty(tabId, s.id)
      const tab = tabs.get(tabId)
      if (tab) {
        tab.working = s.working
        tab.pending = s.pending
      }
    }
    resolvePlaceholderNames()
  }

  /**
   * 兼容补名：旧桌面端的 sessions.list 不按 transcript 解析，普通会话 name 恒缺
   * （relay 的 WebUI 先于桌面端更新时出现）。对「占位类名 + 有 sessionId」的 Tab 走
   * get_session_details 取 transcript 名——名源仍是 transcript，只是换了个新旧桌面端
   * 都有的只读出口（v0.14.0 起存在）。新桌面端下只有真正无标题的会话会走到这里；
   * 按 sessionId 记录已请求过的，避免每次 sessions.list 重复请求
   */
  function resolvePlaceholderNames() {
    for (const tab of tabs.values()) {
      const sid = tab.sessionId
      if (!sid || !isPlaceholderSessionName(tab.name, sid) || resolvedNameSessionIds.has(sid)) continue
      resolvedNameSessionIds.add(sid)
      getSessionDetails(tab.projectPath, sid)
        .then(d => {
          const name = d?.name?.trim()
          if (!name || name === 'Unnamed session') return
          for (const t of tabs.values()) {
            if (t.sessionId === sid && isPlaceholderSessionName(t.name, sid)) t.name = name
          }
        })
        .catch(() => {})
    }
  }

  /**
   * 远程 attach 被拒的单一处理（按 reason 分支）：
   * - 控制权被其他端持有 → takenOver 遮罩 + 接管入口（显式接管后重新 attach）
   * - 会话不存在（宿主窗口已关/路由丢失）→ 按退出处理置 stopped——
   *   若误显示「被接管」，用户点接管后会永久循环被拒
   */
  function handleAttachDenied(ptyId: string, reason: string) {
    const tab = getTabByPtyId(ptyId)
    if (!tab) return
    if (/session not found/i.test(reason)) {
      if (tab.status === 'running') tab.status = 'stopped'
      return
    }
    tab.takenOver = true
  }

  /**
   * 远程会话被剥离（宿主窗口断开等，服务端 session.detached）：
   * Tab 置 stopped——不处理的话 Tab 永远 running、终端冻结无输出
   */
  function handleRemoteDetached(ptyId: string) {
    const tab = getTabByPtyId(ptyId)
    if (tab && tab.status === 'running') tab.status = 'stopped'
  }

  /**
   * 会话结束（用户关闭/自然退出）时刷新首页「近期会话」缓存：数据统一
   * 走 Rust 单一出口 get_all_recent_sessions（名称已合并 override/官方
   * 标题），前端不做 tab.name 内存合并（单一正本，避免与历史列表双源
   * 不一致）。只更新近期会话，不重置首页项目列表分页
   */
  function refreshRecentSessionsFromBackend() {
    void useAppStore().reloadRecentSessions()
  }

  /**
   * 处理 PTY 退出
   * 只更新状态，不删除 Tab
   */
  function handlePtyExit(ptyId: string) {
    for (const tab of tabs.values()) {
      if (tab.ptyId === ptyId) {
        tab.ptyId = null
        tab.status = 'stopped'
        tab.working = false
        tab.lastActiveAt = Date.now()
        // 会话已结束：并入近期会话缓存，首页立即可见（重启该 Tab 时运行中
        // 条目优先、缓存同 id 被排重，无副作用）
        refreshRecentSessionsFromBackend()
        break
      }
    }
  }

  /**
   * 关闭 Tab（用户主动操作）
   * 先删除 tab 让 UI 立即响应，再异步 kill PTY
   */
  async function closeTab(tabId: string) {
    const tab = tabs.get(tabId)
    if (!tab) return

    const projectPath = tab.projectPath
    const ptyId = tab.ptyId

    // 先删除 tab，UI 立即更新；Tab 携带的会话信息并入近期会话缓存，
    // 同时回到项目「历史」列表（缓存里还没有它：新建 / --resume 换 id 的会话）
    tabs.delete(tabId)
    refreshRecentSessionsFromBackend()
    void syncHistory(projectPath)

    if (activeTabId.value === tabId) {
      // 关闭当前活跃标签后，聚焦到同项目的相邻标签
      const remaining = getProjectTabs(projectPath)
      if (remaining.length > 0) {
        activeTabId.value = remaining[0].tabId
      } else {
        activeTabId.value = null
      }
    }

    // 异步 kill PTY（不阻塞 UI）
    if (ptyId) {
      ptyKill(ptyId).catch(() => {})
    }
  }

  /**
   * 关闭指定项目的所有 Tab
   */
  async function closeAllTabs(projectPath: string) {
    const projectTabList = getProjectTabs(projectPath)
    const ptyIds = projectTabList
      .map(t => t.ptyId)
      .filter((id): id is string => !!id)

    tabs.forEach((tab, tabId) => {
      if (tab.projectPath === projectPath) {
        tabs.delete(tabId)
      }
    })
    refreshRecentSessionsFromBackend()
    void syncHistory(projectPath)

    if (activeTabId.value && !tabs.has(activeTabId.value)) {
      activeTabId.value = null
    }

    for (const ptyId of ptyIds) {
      ptyKill(ptyId).catch(() => {})
    }
  }

  /**
   * 关闭除指定 Tab 外的所有同项目 Tab
   */
  async function closeOtherTabs(keepTabId: string) {
    const keepTab = tabs.get(keepTabId)
    if (!keepTab) return

    const projectPath = keepTab.projectPath
    const projectTabList = getProjectTabs(projectPath)
    const ptyIds: string[] = []

    for (const tab of projectTabList) {
      if (tab.tabId !== keepTabId) {
        if (tab.ptyId) ptyIds.push(tab.ptyId)
        tabs.delete(tab.tabId)
      }
    }

    if (activeTabId.value && !tabs.has(activeTabId.value)) {
      activeTabId.value = keepTabId
    }

    refreshRecentSessionsFromBackend()
    void syncHistory(projectPath)

    for (const ptyId of ptyIds) {
      ptyKill(ptyId).catch(() => {})
    }
  }

  /**
   * 更新 Tab 名称
   */
  function updateTabName(tabId: string, name: string) {
    const tab = tabs.get(tabId)
    if (tab) {
      tab.name = name
    }
  }

  /**
   * 重命名广播 key：running 用 ptyId；stopped Tab 的 ptyId 已被 handlePtyExit
   * 置空，用 sessionId（接收端按演变历史匹配）。两者都没有（从未启动的
   * New Session）返回 null——不广播，双端各自本地命名。
   */
  function renameKeyForTab(tabId: string): string | null {
    const tab = tabs.get(tabId)
    if (!tab) return null
    return tab.ptyId ?? tab.sessionId ?? null
  }

  /**
   * 应用远端重命名广播：key 为 ptyId（running）或 sessionId（stopped，
   * 按演变历史匹配 resume fork 的新旧 id）。命中返回 true。
   */
  function applyRemoteRename(key: string, name: string): boolean {
    const tab = getTabByPtyId(key) ?? getTabBySessionId(key)
    if (!tab) return false
    tab.name = name
    return true
  }

  /**
   * 更新 Tab 的 sessionId（匹配后赋值；新值记入演变历史，旧 id 保留认领）
   */
  function setTabSessionId(tabId: string, sessionId: string, name?: string) {
    const tab = tabs.get(tabId)
    if (!tab) return
    tab.sessionId = sessionId
    if (!tab.sessionIds.includes(sessionId)) tab.sessionIds.push(sessionId)
    if (name) tab.name = name
    tab.lastActiveAt = Date.now()
  }

  /**
   * 恢复会话入口的统一决策（复用优先）：按 sessionId 演变历史找同项目已有 Tab
   * ——命中即复用（running 切换显示 / stopped 由 startTab 走 --resume 重启，
   * 原名保留），未命中才新建。所有恢复路径（App/TerminalView 历史、
   * remote-session-created）必须经此方法，防同一对话二次 spawn/重复 Tab。
   */
  function resumeSessionTab(projectPath: string, sessionId: string, name?: string): { tabId: string; reused: boolean } {
    const existing = getTabBySessionId(sessionId)
    if (existing && existing.projectPath === projectPath) {
      existing.lastActiveAt = Date.now()
      return { tabId: existing.tabId, reused: true }
    }
    return { tabId: createTab(projectPath, { sessionId, name }), reused: false }
  }

  // ---- 活跃 Tab 管理 ----

  /**
   * 用户查看该 Tab：pending（等待关注）视为已读。pending 在 Rust 侧与前端
   * 各存一份，必须一起清——只清本地时 Rust 侧仍为 true，之后任意 hook 事件
   * （recap 的 SubagentStop、idle_prompt）都会随 hook-status 把旧值推回来。
   * 所有"本地清 pending"的入口统一走这里，不各自清
   */
  function markTabViewed(tab: TerminalTab | undefined) {
    if (!tab?.pending) return
    tab.pending = false
    if (tab.ptyId) {
      markSessionViewed(tab.ptyId).catch(() => {})
    }
  }

  function setActiveTab(tabId: string | null) {
    markTabViewed(tabs.get(tabId ?? ''))
    activeTabId.value = tabId
  }

  function getRunningTabForProject(projectPath: string): TerminalTab | null {
    for (const tab of tabs.values()) {
      if (tab.projectPath === projectPath && tab.status === 'running') {
        return tab
      }
    }
    return null
  }

  function getTabByPtyId(ptyId: string): TerminalTab | null {
    for (const tab of tabs.values()) {
      if (tab.ptyId === ptyId) return tab
    }
    return null
  }

  function getTabBySessionId(sessionId: string): TerminalTab | null {
    for (const tab of tabs.values()) {
      // 匹配演变历史：resume 旧 id 与 fork 新 id 指向同一对话
      if (tab.sessionIds.includes(sessionId)) return tab
    }
    return null
  }

  // ---- Session ID 直接分配（由 hook 事件驱动） ----

  function assignSessionIdByPtyId(ptyId: string, sessionId: string, model?: string) {
    for (const tab of tabs.values()) {
      if (tab.ptyId === ptyId) {
        setTabSessionId(tab.tabId, sessionId)
        if (model) tab.model = model
        tab.lastActiveAt = Date.now()
        return true
      }
    }
    return false
  }

  const hasPendingTabs = computed(() => {
    for (const tab of tabs.values()) {
      if (tab.pending) return true
    }
    return false
  })

  // ---- 历史会话 ----

  const BATCH_SIZE = 20

  /** 后端会话信息 → 历史缓存条目 */
  const toHistory = (s: SessionInfo): HistorySession => ({
    sessionId: s.sessionId,
    name: s.name,
    projectPath: s.projectPath,
    lastActiveAt: s.lastActiveAt,
  })

  /**
   * 加载历史会话（项目级缓存 + 去重 + 不提前清空）
   */
  async function loadHistorySessions(projectPath: string, force = false) {
    // 切换当前展示项目（即使还在加载中也立即切换，让 computed 指向正确项目）
    currentHistoryProject.value = projectPath

    // 缓存命中且非强制刷新，直接返回
    if (!force && historyCacheMap.has(projectPath)) return
    await fetchHistory(projectPath)
  }

  /**
   * 关闭 Tab 后同步项目历史缓存：缓存只在进入项目时加载，之后新建（或 --resume
   * 换了 id）的会话不在里面，Tab 一关本该回到「历史」却要手动刷新才出现。
   * 只重拉已加载过的项目；静默——不切当前展示的项目、不置 loading，全部到齐
   * 才写缓存，列表不闪
   */
  async function syncHistory(projectPath: string) {
    if (!historyCacheMap.has(projectPath)) return
    await fetchHistory(projectPath, true)
  }

  /** 拉取项目的全部会话写入缓存。`quiet` = 后台同步（见 syncHistory） */
  async function fetchHistory(projectPath: string, quiet = false) {
    // 去重：已在加载同一项目（在途那次同样读得到刚释放的会话）
    if (inflightLoadProject.value === projectPath) return

    inflightLoadProject.value = projectPath
    if (!quiet) {
      isLoading.value = true
      isLoadingMore.value = false
    }

    try {
      // 请求 BATCH_SIZE + 1 条来判断是否有更多
      const firstBatch = await getSessions(projectPath, BATCH_SIZE + 1, 0)
      const hasMore = firstBatch.length > BATCH_SIZE
      const firstPage = hasMore ? firstBatch.slice(0, BATCH_SIZE) : firstBatch

      let allSessions = firstPage.map(toHistory).sort((a, b) => b.lastActiveAt - a.lastActiveAt)

      // 数据就绪后才写入缓存（不提前清空）；首屏就绪即结束「加载中」——
      // 之前只在 catch 里复位，成功路径 isLoading 永远挂着，
      // 侧边会话底部「加载中...」不消失
      if (!quiet) {
        historyCacheMap.set(projectPath, allSessions)
        isLoading.value = false
      }

      if (hasMore) {
        if (!quiet) isLoadingMore.value = true
        let offset = BATCH_SIZE
        while (true) {
          const batch = await getSessions(projectPath, BATCH_SIZE, offset)
          if (batch.length === 0) break
          allSessions = [...allSessions, ...batch.map(toHistory)].sort((a, b) => b.lastActiveAt - a.lastActiveAt)
          offset += batch.length
          if (batch.length < BATCH_SIZE) break
        }
        historyCacheMap.set(projectPath, allSessions)
        isLoadingMore.value = false
      } else if (quiet) {
        historyCacheMap.set(projectPath, allSessions)
      }
    } catch (err) {
      console.error('[SessionStore] loadHistorySessions failed:', err)
      isLoading.value = false
      isLoadingMore.value = false
    } finally {
      inflightLoadProject.value = null
    }
  }

  /** 清除指定项目或全部历史缓存 */
  function invalidateHistoryCache(projectPath?: string) {
    if (projectPath) {
      historyCacheMap.delete(projectPath)
    } else {
      historyCacheMap.clear()
    }
  }

  /**
   * 删除历史会话：transcript 由后端移入 ~/.cc-box 回收站（30 天后自动清理）。
   * projectPath 可选回退：搜索结果可命中尚未加载进历史缓存的会话（后端按
   * 项目目录定位 transcript，缓存反查不到时用调用方传入的 projectPath）。
   * 成功后清理历史缓存、搜索结果与首页近期会话（transcript 已移走，
   * 近期列表若不刷新，点恢复会对着不存在的 transcript 走 --resume）
   */
  async function removeHistorySession(sessionId: string, projectPathFallback?: string) {
    let projectPath = projectPathFallback ?? ''
    for (const [path, list] of historyCacheMap) {
      if (list.some(s => s.sessionId === sessionId)) {
        projectPath = path
        break
      }
    }
    if (!projectPath) throw new Error(`history session not in cache: ${sessionId}`)

    await deleteHistorySession(projectPath, sessionId)
    for (const [path, list] of historyCacheMap) {
      historyCacheMap.set(path, list.filter(s => s.sessionId !== sessionId))
    }
    messageSearchResults.value = messageSearchResults.value.filter(r => r.sessionId !== sessionId)
    refreshRecentSessionsFromBackend()
  }

  // ---- 搜索 ----

  function setSearchQuery(query: string) {
    searchQuery.value = query
  }

  function debouncedSearchMessages(projectPath: string, query: string, isRegex = false) {
    if (messageSearchTimer) clearTimeout(messageSearchTimer)
    // 清空或非法正则：不发起搜索，结果与状态复位（非法正则由面板标红提示）
    if (!query || !buildSearchRegex(query, isRegex)) {
      messageSearchResults.value = []
      isSearching.value = false
      return
    }
    // 搜索发起即置位：防抖等待期间 UI 也要显示「加载中」而非「未找到」
    isSearching.value = true
    messageSearchTimer = setTimeout(async () => {
      const seq = ++searchSeq
      try {
        const results = await searchSessionMessages(projectPath, query, 50, isRegex)
        // 过期响应（后发请求已先返回）丢弃，避免旧结果覆盖新结果
        if (seq !== searchSeq) return
        messageSearchResults.value = results
      } catch (err) {
        console.error('[SessionStore] searchMessages failed:', err)
        if (seq === searchSeq) messageSearchResults.value = []
      } finally {
        if (seq === searchSeq) isSearching.value = false
      }
    }, 400)
  }

  // ---- 清理 ----

  async function cleanupAll() {
    const ids = [...tabs.values()]
      .filter(t => t.ptyId)
      .map(t => t.ptyId!)

    for (const id of ids) {
      try { await ptyKill(id) } catch {}
    }
    tabs.clear()
    historyCacheMap.clear()
    resolvedNameSessionIds.clear()
    currentHistoryProject.value = ''
    inflightLoadProject.value = null
  }

  function getProjectTabs(projectPath: string): TerminalTab[] {
    return [...tabs.values()]
      .filter(t => t.projectPath === projectPath)
      .sort((a, b) => b.lastActiveAt - a.lastActiveAt)
  }

  return {
    // State
    tabs,
    activeTabId,
    historySessions,
    searchQuery,
    isLoading,
    isLoadingMore,

    // Computed
    activeTab,
    projectTabs,
    runningTabIds,
    claimedSessionIds,
    hasPendingTabs,

    // Tab lifecycle
    createTab,
    setTabPty,
    adoptRemoteSessions,
    handleAttachDenied,
    handleRemoteDetached,
    handlePtyExit,
    closeTab,
    closeAllTabs,
    closeOtherTabs,
    updateTabName,
    renameKeyForTab,
    applyRemoteRename,
    setTabSessionId,
    resumeSessionTab,
    pendingInstanceId,
    remoteInstances,
    remoteInstancesKnown,
    setRemoteInstances,
    resetRemoteInstances,
    removeTabsForInstances,
    resetRemoteTabs,
    knownInstances,

    // Active tab
    setActiveTab,
    markTabViewed,
    getRunningTabForProject,
    getTabByPtyId,
    getTabBySessionId,
    getProjectTabs,

    // Session ID assignment
    assignSessionIdByPtyId,

    // History
    loadHistorySessions,
    syncHistory,
    invalidateHistoryCache,
    removeHistorySession,

    // Search
    setSearchQuery,
    debouncedSearchMessages,
    messageSearchResults,
    isSearching,
    searchRegex,

    // Cleanup
    cleanupAll,
  }
})
