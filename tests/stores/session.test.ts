import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'
import { useSessionStore } from '@/stores/session'
import { useAppStore } from '@/stores/app'
import { getSessions, ptyKill, searchSessionMessages, getSessionDetails, markSessionViewed } from '@/api/tauri'
import { randomUUID } from 'crypto'

// crypto.randomUUID polyfill for jsdom
if (typeof globalThis.crypto === 'undefined' || !globalThis.crypto.randomUUID) {
  Object.defineProperty(globalThis, 'crypto', {
    value: {
      ...globalThis.crypto,
      randomUUID: () => randomUUID(),
    },
    writable: true,
    configurable: true,
  })
}

// Mock @/api/tauri
// （session store → app store 链上的全部导出都需提供，缺导出会在 import 时抛错）
vi.mock('@/api/tauri', () => ({
  // session.ts 使用
  ptyKill: vi.fn().mockResolvedValue(true),
  getSessionCount: vi.fn().mockResolvedValue(0),
  getSessions: vi.fn().mockResolvedValue([]),
  deleteHistorySession: vi.fn().mockResolvedValue(undefined),
  searchSessionMessages: vi.fn().mockResolvedValue([]),
  getSessionDetails: vi.fn().mockResolvedValue(null),
  markSessionViewed: vi.fn().mockResolvedValue(undefined),
  // app.ts 使用（经 useAppStore 间接引入）
  getAppConfig: vi.fn().mockResolvedValue({}),
  updateAppConfig: vi.fn().mockResolvedValue(undefined),
  saveLastProject: vi.fn().mockResolvedValue(undefined),
  saveDefaultClaudeOptions: vi.fn().mockResolvedValue(undefined),
  getHomeData: vi.fn().mockResolvedValue({ projects: [], recentSessions: [], hasMore: false }),
  getAllRecentSessions: vi.fn().mockResolvedValue([]),
  getProjects: vi.fn().mockResolvedValue([]),
  getCheckResults: vi.fn().mockResolvedValue([]),
  runChecks: vi.fn().mockResolvedValue([]),
  getSystemLocale: vi.fn().mockResolvedValue('en'),
}))

describe('session store', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  // ==================== createTab ====================

  describe('createTab', () => {
    // 新建 tab：projectPath 取入参；带 sessionId 时 name 取 sessionId 前 8 字符
    it('CreateTab_InitialShape_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/home/user/project-a', { sessionId: 'abc12345def' })
      const tab = store.tabs.get(tabId)!
      expect(tab.projectPath).toBe('/home/user/project-a')
      expect(tab.name).toBe('abc12345')
    })
  })

  // ==================== markTabViewed / setActiveTab ====================

  describe('markTabViewed', () => {
    beforeEach(() => {
      vi.mocked(markSessionViewed).mockClear()
    })
    // 历史 bug：点击 Tab 查看只清前端本地 pending，Rust 侧仍为 true，recap 的
    // SubagentStop 等后续 hook 事件把旧值随 hook-status 推回，已读的金黄被冲回
    it('SetActiveTab_PendingTab_MarksViewedInRust_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project-viewed')
      store.setTabPty(tabId, 'pty-viewed')
      store.tabs.get(tabId)!.pending = true

      store.setActiveTab(tabId)

      expect(store.tabs.get(tabId)!.pending).toBe(false)
      expect(markSessionViewed).toHaveBeenCalledTimes(1)
      expect(markSessionViewed).toHaveBeenCalledWith('pty-viewed')
    })

    // 非 pending / 无 PTY 的 Tab：切换不触发已读通知
    it('SetActiveTab_NotPending_NoMarkViewed_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project-idle')
      store.setTabPty(tabId, 'pty-idle')

      store.setActiveTab(tabId)
      store.setActiveTab(null)

      expect(markSessionViewed).not.toHaveBeenCalled()
    })
  })

  // ==================== closeTab ====================

  describe('closeTab', () => {
    // 关闭活跃 tab 时 activeTabId 切换到同项目其他 tab
    it('CloseTab_SwitchActive_001', async () => {
      const store = useSessionStore()
      const id1 = store.createTab('/project-x')
      const id2 = store.createTab('/project-x')
      store.setActiveTab(id2)
      await store.closeTab(id2)
      expect(store.activeTabId).toBe(id1)
    })

    // 关闭项目中最后一个 tab 时 activeTabId 变为 null
    it('CloseTab_LastTab_001', async () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project-y')
      store.setActiveTab(tabId)
      await store.closeTab(tabId)
      expect(store.activeTabId).toBeNull()
    })

    // 关闭有 PTY 的 tab 时，tab 立即删除，PTY 异步 kill 不阻塞
    it('CloseTab_ImmediateDelete_001', async () => {
      const { ptyKill } = await import('@/api/tauri')
      const mockKill = ptyKill as ReturnType<typeof vi.fn>

      const store = useSessionStore()
      const tabId = store.createTab('/project')
      store.setTabPty(tabId, 'pty-immediate')

      // closeTab 不再 await ptyKill，tab 应立即删除
      await store.closeTab(tabId)
      expect(store.tabs.has(tabId)).toBe(false)
      expect(mockKill).toHaveBeenCalledWith('pty-immediate')
    })

    // 关闭 tab 后 claimedSessionIds 释放，历史会话自动显示
    it('CloseTab_ReleaseClaim_001', async () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-release' })

      expect(store.claimedSessionIds.has('sess-release')).toBe(true)
      await store.closeTab(tabId)
      expect(store.claimedSessionIds.has('sess-release')).toBe(false)
    })

    // 关闭 tab：触发近期会话重拉（统一走 Rust 单一出口，无前端内存合并）
    it('CloseTab_ReloadsRecent_001', async () => {
      const appStore = useAppStore()
      const spy = vi.spyOn(appStore, 'reloadRecentSessions').mockResolvedValue()
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-recent' })

      await store.closeTab(tabId)
      expect(spy).toHaveBeenCalledTimes(1)
      spy.mockRestore()
    })

    // 历史 bug：进入项目加载成功后 isLoading 不复位（只有失败分支复位），
    // 侧边会话底部「加载中...」永远挂着
    it('FetchHistory_ResetsLoadingOnSuccess_004', async () => {
      const mockGetSessions = vi.mocked(getSessions)
      mockGetSessions.mockReset().mockResolvedValue([
        { sessionId: 's1', name: 'S1', projectPath: '/p', lastActiveAt: 1 } as never,
      ])
      const store = useSessionStore()
      await store.loadHistorySessions('/p')
      expect(store.isLoading).toBe(false)
      mockGetSessions.mockReset().mockResolvedValue([])
    })

    // 历史 bug：项目历史缓存只在进入项目时加载，之后新建的会话关闭后不出现在
    // 历史里（要手动刷新才有）——关闭后同步一次缓存
    it('CloseTab_SyncsHistory_002', async () => {
      const mockGetSessions = vi.mocked(getSessions)
      mockGetSessions.mockReset().mockResolvedValue([])
      // 进入项目时的缓存：这个会话还没有
      mockGetSessions.mockResolvedValueOnce([])
      const store = useSessionStore()
      await store.loadHistorySessions('/project')
      const tabId = store.createTab('/project', { sessionId: 'sess-new' })
      store.setTabPty(tabId, 'pty-new')
      expect(store.historySessions).toHaveLength(0)

      // 关闭时会话文件已落盘
      mockGetSessions.mockResolvedValueOnce([
        { sessionId: 'sess-new', name: '新会话', projectPath: '/project', lastActiveAt: 10 } as never,
      ])
      await store.closeTab(tabId)
      await vi.waitFor(() => expect(store.historySessions.map(s => s.sessionId)).toEqual(['sess-new']))
      mockGetSessions.mockReset().mockResolvedValue([])
    })

    // 关闭的 Tab 属于别的项目（远程联动关闭）：只同步那个项目的缓存，
    // 当前展示的历史列表不跟着切过去
    it('CloseTab_SyncsOtherProject_KeepsShownProject_003', async () => {
      const mockGetSessions = vi.mocked(getSessions)
      mockGetSessions.mockReset().mockResolvedValue([])
      const info = (sessionId: string, projectPath: string) => ({ sessionId, name: sessionId, projectPath, lastActiveAt: 1 }) as never
      mockGetSessions
        .mockResolvedValueOnce([info('s-shown', '/a')])
        .mockResolvedValueOnce([info('s-other', '/b')])
      const store = useSessionStore()
      await store.loadHistorySessions('/a')
      await store.loadHistorySessions('/b')
      await store.loadHistorySessions('/a')
      expect(store.historySessions.map(s => s.sessionId)).toEqual(['s-shown'])

      const tabId = store.createTab('/b', { sessionId: 's-closed' })
      mockGetSessions.mockResolvedValueOnce([info('s-closed', '/b'), info('s-other', '/b')])
      await store.closeTab(tabId)
      // 同步在后台进行，期间展示的还是 /a 的历史
      expect(store.historySessions.map(s => s.sessionId)).toEqual(['s-shown'])
      // /b 的缓存已更新：切过去看能见到刚关闭的会话（缓存命中，不再发请求）
      await vi.waitFor(async () => {
        await store.loadHistorySessions('/b')
        expect(store.historySessions.map(s => s.sessionId)).toEqual(['s-closed', 's-other'])
      })
      expect(mockGetSessions).toHaveBeenCalledTimes(3)
      mockGetSessions.mockReset().mockResolvedValue([])
    })

    // PTY 自然退出（handlePtyExit）同样触发重拉
    it('PtyExit_ReloadsRecent_002', async () => {
      const appStore = useAppStore()
      const spy = vi.spyOn(appStore, 'reloadRecentSessions').mockResolvedValue()
      const store = useSessionStore()
      const tabId = store.createTab('/project')
      store.setTabPty(tabId, 'pty-r')
      store.handlePtyExit('pty-r')
      expect(spy).toHaveBeenCalledTimes(1)
      spy.mockRestore()
    })
  })

  // ==================== handlePtyExit ====================

  describe('handlePtyExit', () => {
    // PTY 退出后：tab 置 stopped、ptyId 清空、working 复位
    it('PtyExit_ReleasesTab_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project')
      store.setTabPty(tabId, 'pty-001')
      const tab = store.tabs.get(tabId)!
      tab.working = true
      store.handlePtyExit('pty-001')
      expect(tab.status).toBe('stopped')
      expect(tab.ptyId).toBeNull()
      expect(tab.working).toBe(false)
    })
  })

  // ==================== sessionId 演变历史（CLI fork 场景） ====================

  describe('sessionId 演变历史', () => {
    // 复现 bug：resume 传入旧 sessionId X 被 CLI fork 成新 sessionId Y 后，
    // claimedSessionIds 只认当前值 Y，旧 id X 变幽灵历史条目重复显示
    it('SessionIdHistory_ClaimedKeepsOldId_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-old' })
      store.setTabPty(tabId, 'pty-fork')
      store.assignSessionIdByPtyId('pty-fork', 'sess-new')
      expect(store.claimedSessionIds.has('sess-new')).toBe(true)
      expect(store.claimedSessionIds.has('sess-old')).toBe(true)
    })

    // 覆写后按旧 id 仍能找到运行中 tab（恢复入口前置匹配，防二次 spawn）
    it('SessionIdHistory_FindByOldId_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-old' })
      store.setTabPty(tabId, 'pty-fork')
      store.assignSessionIdByPtyId('pty-fork', 'sess-new')
      const tab = store.getTabBySessionId('sess-old')
      expect(tab?.tabId).toBe(tabId)
      expect(tab?.status).toBe('running')
    })

    // setTabSessionId 更新同样记录演变历史
    it('SessionIdHistory_SetTabSessionId_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-a' })
      store.setTabSessionId(tabId, 'sess-b')
      expect(store.tabs.get(tabId)!.sessionIds).toEqual(['sess-a', 'sess-b'])
    })

    // 重复赋相同值不产生重复记录
    it('SessionIdHistory_NoDuplicate_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-a' })
      store.setTabSessionId(tabId, 'sess-a')
      expect(store.tabs.get(tabId)!.sessionIds).toEqual(['sess-a'])
    })

    // createTab 初始化 sessionIds 数组
    it('SessionIdHistory_InitOnCreate_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-init' })
      expect(store.tabs.get(tabId)!.sessionIds).toEqual(['sess-init'])
      const tabId2 = store.createTab('/project')
      expect(store.tabs.get(tabId2)!.sessionIds).toEqual([])
    })
  })

  // ==================== resumeSessionTab（恢复入口统一决策：复用优先） ====================

  describe('resumeSessionTab', () => {
    // 复现 bug：恢复已有 Tab 的会话（running 或 stopped）时无条件新建 Tab，
    // 造成同一会话出现两份（一份原名 + 一份 sessionId 编码名）
    it('ResumeSessionTab_ReuseRunning_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-r', name: '原名' })
      store.setTabPty(tabId, 'pty-r')
      const r = store.resumeSessionTab('/project', 'sess-r')
      expect(r.reused).toBe(true)
      expect(r.tabId).toBe(tabId)
      expect(store.tabs.size).toBe(1)
      expect(store.tabs.get(tabId)!.name).toBe('原名')
    })

    // stopped Tab 同样复用（由 startTab 走 --resume 重启），名字保留
    it('ResumeSessionTab_ReuseStopped_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-s', name: '停用会话' })
      store.setTabPty(tabId, 'pty-s')
      store.handlePtyExit('pty-s')
      const r = store.resumeSessionTab('/project', 'sess-s')
      expect(r.reused).toBe(true)
      expect(r.tabId).toBe(tabId)
      expect(store.tabs.get(tabId)!.status).toBe('stopped')
    })

    // 覆写后的历史 id（CLI fork 前）同样命中复用
    it('ResumeSessionTab_MatchForkedHistoryId_001', () => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId: 'sess-old' })
      store.setTabPty(tabId, 'pty-f')
      store.assignSessionIdByPtyId('pty-f', 'sess-new')
      const r = store.resumeSessionTab('/project', 'sess-old')
      expect(r.reused).toBe(true)
      expect(r.tabId).toBe(tabId)
    })

    // 无已有 Tab 时新建（带名字），标记 reused=false
    it('ResumeSessionTab_CreateNew_001', () => {
      const store = useSessionStore()
      const r = store.resumeSessionTab('/project', 'sess-new-1', '会话名')
      expect(r.reused).toBe(false)
      const tab = store.tabs.get(r.tabId)!
      expect(tab.sessionId).toBe('sess-new-1')
      expect(tab.name).toBe('会话名')
    })
  })

  // ==================== isResume ====================

  describe('isResume', () => {
    // 创建 tab 时带 sessionId（%s）→ isResume=%s
    it.each([
      ['sess-resume-001', true],
      [undefined, false],
    ])('IsResume_BySessionId_%s_%s', (sessionId, expected) => {
      const store = useSessionStore()
      const tabId = store.createTab('/project', { sessionId })
      const tab = store.tabs.get(tabId)!
      expect(tab.isResume).toBe(expected)
    })

  })

  // ==================== adoptRemoteSessions（浏览器远程模式：运行中会话恢复入口） ====================

  describe('adoptRemoteSessions', () => {
    // 空列表采纳 2 个运行中会话：各建 running Tab，绑定 ptyId，name 取目录名
    it('AdoptRemoteSessions_NewSessions_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-1', type: 'claude', cwd: 'D:\\work\\proj-a', working: true, pending: false },
        { id: 'pty-2', type: 'claude', cwd: '/home/user/proj-b', working: false, pending: true },
      ])
      expect(store.tabs.size).toBe(2)
      const tab1 = store.getTabByPtyId('pty-1')!
      expect(tab1.status).toBe('running')
      expect(tab1.projectPath).toBe('D:\\work\\proj-a')
      expect(tab1.name).toBe('proj-a')
      expect(tab1.working).toBe(true)
      const tab2 = store.getTabByPtyId('pty-2')!
      expect(tab2.name).toBe('proj-b')
      expect(tab2.pending).toBe(true)
    })

    // 服务端 display_name 优先于历史缓存名与项目名（RemoteSession.name 是运行 Tab
    // 名的唯一来源；即使历史缓存里有同 id 的另一名字也不采用）
    it('AdoptRemoteSessions_ServerNameWins_001', async () => {
      const mockGetSessions = vi.mocked(getSessions)
      mockGetSessions.mockResolvedValue([
        { sessionId: 'sess-h', name: '历史缓存名', projectPath: '/p2', lastActiveAt: 1 } as never,
      ])
      const store = useSessionStore()
      await store.loadHistorySessions('/p2')

      store.adoptRemoteSessions([
        { id: 'pty-s', type: 'claude', cwd: '/p2', working: false, pending: false, sessionId: 'sess-h', name: '服务端显示名' },
      ])

      expect(store.getTabByPtyId('pty-s')!.name).toBe('服务端显示名')
    })

    // 重复采纳同 ptyId：不新建 Tab，仅更新 working/pending
    it('AdoptRemoteSessions_DedupByPtyId_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-1', type: 'claude', cwd: '/proj', working: false, pending: false },
      ])
      const tabId = store.getTabByPtyId('pty-1')!.tabId
      store.adoptRemoteSessions([
        { id: 'pty-1', type: 'claude', cwd: '/proj', working: true, pending: false },
      ])
      expect(store.tabs.size).toBe(1)
      const tab = store.getTabByPtyId('pty-1')!
      expect(tab.tabId).toBe(tabId)
      expect(tab.working).toBe(true)
    })

    // 服务端无名：有 sessionId 用占位名，不查历史缓存（历史缓存不再是运行 Tab
    // 的名源——它何时加载与采纳时序无关，双源取名正是首页/侧边栏名不一致的根因）；
    // 占位类名使 hook 自动命名与后续 sessions.list 对齐能生效
    it('AdoptRemoteSessions_NoServerName_PlaceholderWhenSessionId_001', async () => {
      const mockGetSessions = vi.mocked(getSessions)
      mockGetSessions.mockResolvedValue([
        { sessionId: 'sess-a', name: '历史缓存里的名', projectPath: '/p', lastActiveAt: 1 } as never,
      ])
      const store = useSessionStore()
      await store.loadHistorySessions('/p')

      store.adoptRemoteSessions([
        { id: 'pty-h1', type: 'claude', cwd: '/p', working: true, pending: false, sessionId: 'sess-a' },
      ])
      expect(store.getTabByPtyId('pty-h1')?.name).toBe('New Session')
      mockGetSessions.mockReset()
    })

    // 兼容旧桌面端（sessions.list 不按 transcript 补名，name 恒缺）：占位名 Tab 走
    // get_session_details 取 transcript 名（v0.14.0 起已有的只读命令，新旧桌面端都有）
    it('AdoptRemoteSessions_NoServerName_ResolvesFromSessionDetails_001', async () => {
      const mockDetails = vi.mocked(getSessionDetails)
      mockDetails.mockResolvedValue({ sessionId: 'sess-d', name: '修复登录 bug' } as never)
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-d', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-d' },
      ])
      await vi.waitFor(() => {
        expect(store.getTabByPtyId('pty-d')?.name).toBe('修复登录 bug')
      })
      expect(mockDetails).toHaveBeenCalledWith('/p', 'sess-d')
      mockDetails.mockClear()
    })

    // 补名只针对占位名：已有名（服务端名/用户改名）不请求；同一 sessionId 只请求一次
    it('AdoptRemoteSessions_NameResolve_SkipsNamedAndRepeats_001', async () => {
      const mockDetails = vi.mocked(getSessionDetails)
      mockDetails.mockResolvedValue({ sessionId: 'sess-e', name: 'Unnamed session' } as never)
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-e', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-e' },
        { id: 'pty-f', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-f', name: '服务端名' },
      ])
      await vi.waitFor(() => {
        expect(mockDetails).toHaveBeenCalledTimes(1)
      })
      // transcript 无标题（Rust 返回 "Unnamed session"）：保持占位名
      await new Promise(r => setTimeout(r, 0))
      expect(store.getTabByPtyId('pty-e')?.name).toBe('New Session')

      store.adoptRemoteSessions([
        { id: 'pty-e', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-e' },
        { id: 'pty-f', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-f', name: '服务端名' },
      ])
      expect(mockDetails).toHaveBeenCalledTimes(1)
      mockDetails.mockResolvedValue(null)
    })

    // 采纳时名尚未就绪（占位名）：再次 sessions.list 带回服务端名 → Tab 名对齐
    it('AdoptRemoteSessions_ExistingPlaceholderName_AlignedFromServer_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-h2', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-b' },
      ])
      expect(store.getTabByPtyId('pty-h2')?.name).toBe('New Session')

      store.adoptRemoteSessions([
        { id: 'pty-h2', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-b', name: '重构远程连接' },
      ])
      expect(store.getTabByPtyId('pty-h2')?.name).toBe('重构远程连接')
    })

    // 名已被改过（非占位类：用户重命名/hook 自动命名）的 Tab：服务端名不覆盖
    it('AdoptRemoteSessions_ExistingRenamedName_Kept_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-h3', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-c', name: '初始服务端名' },
      ])
      store.getTabByPtyId('pty-h3')!.name = '我的会话'

      store.adoptRemoteSessions([
        { id: 'pty-h3', type: 'claude', cwd: '/p', working: false, pending: false, sessionId: 'sess-c', name: 'transcript 解析名' },
      ])
      expect(store.getTabByPtyId('pty-h3')?.name).toBe('我的会话')
    })

    // 已退出的会话不在列表中返回时，已有 Tab 不受影响（等待 pty-exit 事件清理）
    it('AdoptRemoteSessions_KeepExistingTabs_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-1', type: 'claude', cwd: '/proj', working: false, pending: false },
      ])
      store.adoptRemoteSessions([])
      expect(store.tabs.size).toBe(1)
    })

    // 实例名单：未收到名单前按 Tab 推导；收到名单后以名单为唯一来源
    // （已关窗口的残留 Tab 不能再推导成幽灵条目，否则窗口管理里关掉的窗口
    // 一直不消失——真值：已下线实例不可作为新建/恢复的路由目标）
    it('KnownInstances_MergeRemoteRoster_001', () => {
      const store = useSessionStore()
      // 只有一个实例有运行会话（Tab 推导仅能看到它）
      store.adoptRemoteSessions([
        { id: 'pty-i1', type: 'claude', cwd: '/p', working: false, pending: false, instanceId: 'inst-1', instanceName: '实例 1' },
      ])
      expect(store.knownInstances.map(i => i.id)).toEqual(['inst-1'])

      // Gateway 名单补齐零会话实例；名单外残留 Tab（inst-9）被丢弃
      store.setRemoteInstances([
        { id: 'inst-1', name: '实例 1' },
        { id: 'inst-2', name: '实例 2' },
      ])
      store.adoptRemoteSessions([
        { id: 'pty-i9', type: 'claude', cwd: '/q', working: false, pending: false, instanceId: 'inst-9', instanceName: '实例 9' },
      ])
      expect(store.knownInstances).toEqual([
        { id: 'inst-1', name: '实例 1' },
        { id: 'inst-2', name: '实例 2' },
      ])
    })

    // 零窗口判定：空名单也是有效状态；重连前必须回到“尚未加载”
    it('RemoteInstances_EmptyKnownFlag_001', () => {
      const store = useSessionStore()
      expect(store.remoteInstancesKnown).toBe(false)
      store.setRemoteInstances([])
      expect(store.remoteInstancesKnown).toBe(true)
      expect(store.remoteInstances).toEqual([])
      store.resetRemoteInstances()
      expect(store.remoteInstancesKnown).toBe(false)
    })

    // 零窗口：残留 Tab 的实例不能继续出现在选择器里
    it('KnownInstances_EmptyRosterDropsTabs_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-dead', type: 'claude', cwd: '/p', working: false, pending: false, instanceId: 'dead', instanceName: 'dead' },
      ])
      store.setRemoteInstances([])
      expect(store.knownInstances).toEqual([])
    })

    // 窗口被关闭：属于该实例的 Tab 全部移除（窗口关闭 = PTY 随宿主退出，
    // 只置 stopped 会永远留在侧边栏）；其他实例与无实例的 Tab 不受影响
    it('RemoveTabsForInstances_DropsClosedWindowTabs_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-c1', type: 'claude', cwd: '/p', working: false, pending: false, instanceId: 'gone', instanceName: '被关窗口' },
        { id: 'pty-c2', type: 'claude', cwd: '/p', working: false, pending: false, instanceId: 'gone', instanceName: '被关窗口' },
        { id: 'pty-k1', type: 'claude', cwd: '/p', working: false, pending: false, instanceId: 'alive', instanceName: '存活窗口' },
      ])
      store.setActiveTab(store.getTabByPtyId('pty-c1')!.tabId)

      store.removeTabsForInstances(['gone'])

      expect(store.getTabByPtyId('pty-c1')).toBeNull()
      expect(store.getTabByPtyId('pty-c2')).toBeNull()
      expect(store.getTabByPtyId('pty-k1')).not.toBeNull()
      // 活跃 Tab 被移除后回落到剩余 Tab，不留悬挂引用
      expect(store.activeTabId).toBe(store.getTabByPtyId('pty-k1')!.tabId)
    })

    // 多实例远程：instanceId/instanceName 透传到 Tab（会话列表分组渲染依据）
    it('AdoptRemoteSessions_InstanceFields_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-i1', type: 'claude', cwd: '/proj-a', working: false, pending: false, instanceId: 'inst-1', instanceName: '实例 1' },
        { id: 'pty-i2', type: 'claude', cwd: '/proj-b', working: false, pending: false, instanceId: 'inst-2', instanceName: '实例 2' },
        // 旧桌面/单实例：无实例字段，Tab 侧为 undefined（降级平铺）
        { id: 'pty-i3', type: 'shell', cwd: '/proj-c', working: false, pending: false },
      ])
      expect(store.getTabByPtyId('pty-i1')?.instanceId).toBe('inst-1')
      expect(store.getTabByPtyId('pty-i1')?.instanceName).toBe('实例 1')
      expect(store.getTabByPtyId('pty-i2')?.instanceName).toBe('实例 2')
      expect(store.getTabByPtyId('pty-i3')?.instanceId).toBeUndefined()
    })

    // 采纳远端会话不得消费用户待用的实例选择（刷新列表不能劫持下一步新建/恢复）
    it('AdoptRemoteSessions_KeepsPendingInstance_001', () => {
      const store = useSessionStore()
      store.pendingInstanceId = 'inst-2'
      store.adoptRemoteSessions([
        { id: 'pty-i1', type: 'claude', cwd: '/proj-a', working: false, pending: false, instanceId: 'inst-1', instanceName: '实例 1' },
      ])
      // 采纳的 Tab 用自己的实例字段
      expect(store.getTabByPtyId('pty-i1')?.instanceId).toBe('inst-1')
      // 用户选择保留，下一步 createTab 仍路由到 inst-2
      expect(store.pendingInstanceId).toBe('inst-2')
      const tabId = store.createTab('/proj-new')
      expect(store.tabs.get(tabId)?.instanceId).toBe('inst-2')
      expect(store.pendingInstanceId).toBeNull()
    })

    // 已有 Tab 重复采纳时实例字段跟随更新（Gateway 重选后实例名可能变化）
    it('AdoptRemoteSessions_InstanceFieldsUpdate_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-i1', type: 'claude', cwd: '/proj-a', working: false, pending: false, instanceId: 'inst-1', instanceName: '实例 1' },
      ])
      store.adoptRemoteSessions([
        { id: 'pty-i1', type: 'claude', cwd: '/proj-a', working: false, pending: false, instanceId: 'inst-9', instanceName: '实例 9' },
        { id: 'pty-i1b', type: 'claude', cwd: '/proj-a', working: false, pending: false, instanceId: 'inst-9', instanceName: '实例 9' },
      ])
      // 已有 Tab 的实例字段跟随更新；新 Tab 用下发的值
      expect(store.getTabByPtyId('pty-i1')?.instanceId).toBe('inst-9')
      expect(store.getTabByPtyId('pty-i1')?.instanceName).toBe('实例 9')
      expect(store.getTabByPtyId('pty-i1b')?.instanceId).toBe('inst-9')
    })

    // 服务端下发 sessionId 时建 Tab 绑定该 id（重连后从历史恢复不再二次 spawn 的前提）
    it('AdoptRemoteSessions_WithSessionId_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-1', type: 'claude', cwd: '/proj', working: false, pending: false, sessionId: 'sess-x' },
      ])
      const tab = store.getTabByPtyId('pty-1')!
      expect(tab.sessionId).toBe('sess-x')
      expect(store.claimedSessionIds.has('sess-x')).toBe(true)
    })

    // 已有同 ptyId Tab 时，服务端 sessionId 补写到该 Tab（演变历史）
    it('AdoptRemoteSessions_BackfillSessionId_001', () => {
      const store = useSessionStore()
      store.adoptRemoteSessions([
        { id: 'pty-1', type: 'claude', cwd: '/proj', working: false, pending: false },
      ])
      store.adoptRemoteSessions([
        { id: 'pty-1', type: 'claude', cwd: '/proj', working: false, pending: false, sessionId: 'sess-y' },
      ])
      const tab = store.getTabByPtyId('pty-1')!
      expect(tab.sessionId).toBe('sess-y')
      expect(store.claimedSessionIds.has('sess-y')).toBe(true)
    })
  })

  describe('重命名双端同步（renameKeyForTab / applyRemoteRename）', () => {
  // 复现 bug：stopped Tab 的 ptyId 被 handlePtyExit 置空后重命名不广播，
  // 另一端名字不同步——修复后 stopped Tab 以 sessionId 为广播 key
  it('RenameKey_StoppedTab用sessionId做广播key_001', () => {
    const store = useSessionStore()
    const tabId = store.createTab('/proj', { sessionId: 'sess-abc-111', name: '旧名' })
    // 模拟启动后退出：ptyId 置空、status=stopped（handlePtyExit 语义）
    store.setTabPty(tabId, 'pty-1')
    store.handlePtyExit('pty-1')
    const tab = store.tabs.get(tabId)!
    expect(tab.ptyId).toBeNull()

    // 广播 key 回退到 sessionId
    expect(store.renameKeyForTab(tabId)).toBe('sess-abc-111')
  })

  it('RenameKey_RunningTab用ptyId_002', () => {
    const store = useSessionStore()
    const tabId = store.createTab('/proj')
    store.setTabPty(tabId, 'pty-2')
    store.setTabSessionId(tabId, 'sess-2')

    expect(store.renameKeyForTab(tabId)).toBe('pty-2')
  })

  // 从未启动的 New Session：无 ptyId 无 sessionId，不广播（null）
  it('RenameKey_无标识返回null_003', () => {
    const store = useSessionStore()
    const tabId = store.createTab('/proj')

    expect(store.renameKeyForTab(tabId)).toBeNull()
  })

  // 接收端：stopped Tab 按 sessionId（含演变历史）匹配广播并改名
  it('ApplyRemoteRename_按sessionId匹配stoppedTab_004', () => {
    const store = useSessionStore()
    const tabId = store.createTab('/proj', { sessionId: 'old-id', name: '旧名' })
    // resume fork：sessionId 演变，旧 id 保留在 sessionIds
    store.setTabSessionId(tabId, 'new-id')

    expect(store.applyRemoteRename('new-id', '新名')).toBe(true)
    expect(store.tabs.get(tabId)!.name).toBe('新名')
    // 旧 id 也命中同一 Tab（演变历史匹配）
    expect(store.applyRemoteRename('old-id', '旧id命中')).toBe(true)
    expect(store.tabs.get(tabId)!.name).toBe('旧id命中')
  })

  // 接收端：running Tab 按 ptyId 匹配（原有行为不回归）
  it('ApplyRemoteRename_按ptyId匹配runningTab_005', () => {
    const store = useSessionStore()
    const tabId = store.createTab('/proj')
    store.setTabPty(tabId, 'pty-3')

    expect(store.applyRemoteRename('pty-3', '运行中新名')).toBe(true)
    expect(store.tabs.get(tabId)!.name).toBe('运行中新名')
  })

  // 无匹配（如另一端已关闭该 Tab）返回 false，静默丢弃
  it('ApplyRemoteRename_无匹配返回false_006', () => {
    const store = useSessionStore()
    expect(store.applyRemoteRename('ghost', '名字')).toBe(false)
  })
  })
})

describe('session store 远程 attach 拒绝与剥离（同类问题回归）', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  /** 建立一个 running 的远程 Tab（ptyId 绑定） */
  function runningTab(): { tabId: string; ptyId: string } {
    const store = useSessionStore()
    const tabId = store.createTab('/project')
    const ptyId = 'pty-denied-1'
    store.setTabPty(tabId, ptyId)
    return { tabId, ptyId }
  }

  /**
   * attach 被拒必须按原因分支：控制权被占 → takenOver 遮罩（接管入口）；
   * 会话不存在（窗口已关）→ Tab 置 stopped——若统一显示「被接管」，
   * 用户点接管后会永久循环被拒
   */
  it('SessionStore_Attach被拒控制权分支_001', () => {
    const store = useSessionStore()
    const { tabId, ptyId } = runningTab()
    store.handleAttachDenied(ptyId, 'controller held by another device')
    const tab = store.tabs.get(tabId)!
    expect(tab.takenOver).toBe(true)
    expect(tab.status).toBe('running')
  })

  it('SessionStore_Attach被拒会话不存在分支_002', () => {
    const store = useSessionStore()
    const { tabId, ptyId } = runningTab()
    store.handleAttachDenied(ptyId, 'session not found')
    const tab = store.tabs.get(tabId)!
    expect(tab.status).toBe('stopped')
    expect(tab.takenOver).toBeUndefined()
  })

  /**
   * 宿主窗口关闭时 Broker 广播 session.detached{instance disconnected}——
   * 不处理的话 Tab 永远 running、终端冻结
   */
  it('SessionStore_远端剥离置Stopped_003', () => {
    const store = useSessionStore()
    const { tabId, ptyId } = runningTab()
    store.handleRemoteDetached(ptyId)
    expect(store.tabs.get(tabId)!.status).toBe('stopped')
  })
})

describe('resetRemoteTabs（切换设备）', () => {
  // 切换设备丢弃上一台设备的 Tab/历史缓存，但绝不能 kill 远端 PTY
  it('Session_ResetRemoteTabs_001', () => {
    const store = useSessionStore()
    const tabId = store.createTab('/old-device/project')
    store.setTabPty(tabId, 'pty-old')
    store.activeTabId = tabId
    store.pendingInstanceId = 'inst-old'
    store.setRemoteInstances([{ id: 'inst-old', name: '窗口 1' }])
    const kill = vi.mocked(ptyKill)
    kill.mockClear()

    store.resetRemoteTabs()

    expect(store.tabs.size).toBe(0)
    expect(store.activeTabId).toBeNull()
    expect(store.pendingInstanceId).toBeNull()
    expect(store.remoteInstances).toEqual([])
    expect(store.remoteInstancesKnown).toBe(false)
    expect(kill).not.toHaveBeenCalled()
  })
})

// ==================== removeHistorySession ====================

describe('removeHistorySession', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  // 删除成功：API 收到缓存条目所属项目路径，且该条目从缓存中消失
  it('RemoveHistorySession_RemovesFromCache_001', async () => {
    vi.mocked(getSessions).mockResolvedValue([
      { sessionId: 's1', name: 'A', projectPath: '/p1', lastActiveAt: 1 },
      { sessionId: 's2', name: 'B', projectPath: '/p1', lastActiveAt: 2 },
    ] as any)
    const { deleteHistorySession } = await import('@/api/tauri')
    const store = useSessionStore()
    await store.loadHistorySessions('/p1')
    await store.removeHistorySession('s1')
    expect(deleteHistorySession).toHaveBeenCalledWith('/p1', 's1')
    expect(store.historySessions.map(s => s.sessionId)).toEqual(['s2'])
  })

  // 缓存里不存在的 id：不调 API 直接报错（防误删未知条目）
  it('RemoveHistorySession_UnknownId_Throws_002', async () => {
    const { deleteHistorySession } = await import('@/api/tauri')
    vi.mocked(deleteHistorySession).mockClear()
    const store = useSessionStore()
    await expect(store.removeHistorySession('missing')).rejects.toThrow()
    expect(deleteHistorySession).not.toHaveBeenCalled()
  })
})

// ==================== debouncedSearchMessages ====================

describe('debouncedSearchMessages', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    setActivePinia(createPinia())
    vi.mocked(searchSessionMessages).mockReset()
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  // 先发的请求后回：结果不能覆盖后发请求的结果（过期响应丢弃）
  it('Search_StaleResponseDropped_001', async () => {
    const pending = new Map<string, (v: any[]) => void>()
    vi.mocked(searchSessionMessages).mockImplementation(
      (_p: string, q: string) => new Promise(resolve => { pending.set(q, resolve) }) as any,
    )
    const store = useSessionStore()
    store.debouncedSearchMessages('/p', 'a')
    await vi.advanceTimersByTimeAsync(400)
    store.debouncedSearchMessages('/p', 'ab')
    await vi.advanceTimersByTimeAsync(400)
    expect(store.isSearching).toBe(true)

    pending.get('ab')!([{ sessionId: 'new', name: 'N', projectPath: '/p', lastActiveAt: 2, snippet: 's' }])
    await vi.advanceTimersByTimeAsync(0)
    pending.get('a')!([{ sessionId: 'old', name: 'O', projectPath: '/p', lastActiveAt: 1, snippet: 's' }])
    await vi.advanceTimersByTimeAsync(0)

    expect(store.messageSearchResults.map(r => r.sessionId)).toEqual(['new'])
    expect(store.isSearching).toBe(false)
  })

  // 单个字符即可触发搜索（单个汉字/字母也能搜），且上限为 50
  it('Search_SingleChar_001', async () => {
    vi.mocked(searchSessionMessages).mockResolvedValue([] as any)
    const store = useSessionStore()
    store.debouncedSearchMessages('/p', '锁')
    await vi.advanceTimersByTimeAsync(400)
    expect(searchSessionMessages).toHaveBeenCalledWith('/p', '锁', 50, false)
  })

  // 正则开关开启：isRegex=true 传给后端
  it('Search_RegexFlagPassed_002', async () => {
    vi.mocked(searchSessionMessages).mockResolvedValue([] as any)
    const store = useSessionStore()
    store.searchRegex = true
    store.debouncedSearchMessages('/p', 'pty|conpty', true)
    await vi.advanceTimersByTimeAsync(400)
    expect(searchSessionMessages).toHaveBeenCalledWith('/p', 'pty|conpty', 50, true)
  })

  // 正则模式写法非法：不发请求，不进入搜索中状态
  it('Search_InvalidRegex_NoRequest_003', async () => {
    vi.mocked(searchSessionMessages).mockResolvedValue([] as any)
    const store = useSessionStore()
    store.debouncedSearchMessages('/p', '(unclosed', true)
    expect(store.isSearching).toBe(false)
    await vi.advanceTimersByTimeAsync(1000)
    expect(searchSessionMessages).not.toHaveBeenCalled()
    expect(store.messageSearchResults).toEqual([])
  })

  // 清空关键词：不发起搜索，结果与搜索中状态复位
  it('Search_Clear_Resets_001', async () => {
    const store = useSessionStore()
    store.debouncedSearchMessages('/p', 'ab')
    await vi.advanceTimersByTimeAsync(400)
    store.debouncedSearchMessages('/p', '')
    expect(store.isSearching).toBe(false)
    expect(store.messageSearchResults).toEqual([])
    vi.mocked(searchSessionMessages).mockClear()
    await vi.advanceTimersByTimeAsync(1000)
    expect(searchSessionMessages).not.toHaveBeenCalled()
  })
})
