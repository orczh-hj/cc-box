import { watch, onMounted, onUnmounted, type Ref } from 'vue'
import { getCurrentWindow, UserAttentionType } from '@tauri-apps/api/window'
import { useSessionStore } from '@/stores/session'
import { isTauriEnv } from '@/api/platform'
import { onHookStatus, onSessionViewed, markSessionViewed } from '@/api/tauri'
import type { HookStatusPayload } from '@/types/hook'
import { SESSION_NAME_PLACEHOLDER, isPlaceholderSessionName, truncateDisplayName } from '@/utils/session-name'

/**
 * Tab working/pending 状态监控：消费 Rust 状态机的 hook-status 事件。
 * 状态语义（回合保护、recap 防护、permission 恢复等）在 Rust
 * apply_hook_event 单点实现，桌面/手机同一份前端仅应用结果——不再复刻状态机。
 * 前端保留的 UI 决策：新 pending 的「正看不清 / 失焦任务栏跳动」、
 * userPromptSubmit 自动命名、sessionStart 的 sessionId 分配。
 */
export function useStatusMonitor(options: { isFocused: Ref<boolean>; isTerminalVisible: Ref<boolean> }) {
  const sessionStore = useSessionStore()
  // 任务栏跳动为桌面专属；浏览器模式 win 为 null（其余状态监控逻辑照常）
  const win = isTauriEnv ? getCurrentWindow() : null

  let unlisten: (() => void) | null = null
  let unlistenViewed: (() => void) | null = null

  // 用户正在看 → pending 已读：前端本地清，同时让 Rust 侧一起清。只清本地时
  // Rust 侧仍为 true，之后任意 hook 事件（recap 的 SubagentStop、idle_prompt）
  // 都会随 hook-status 把旧值再推一次，已读的金黄被冲回
  const markViewed = (tab: { ptyId?: string | null; pending: boolean } | undefined) => {
    if (!tab?.pending) return
    tab.pending = false
    if (tab.ptyId) {
      markSessionViewed(tab.ptyId).catch(() => {})
    }
  }

  const handler = (status: HookStatusPayload) => {
    const tab = sessionStore.getTabByPtyId(status.ptyId)
    if (!tab || tab.status !== 'running') return

    // Rust 状态机算好的最终状态直接应用
    const wasPending = tab.pending
    tab.working = status.working
    tab.pending = status.pending

    // 新进入 pending 的 UI 决策：用户正在看 → 不产生提示；应用失焦 → 任务栏跳动
    if (status.pending && !wasPending) {
      if (
        options.isFocused.value &&
        options.isTerminalVisible.value &&
        tab.tabId === sessionStore.activeTabId
      ) {
        markViewed(tab)
        return
      }
      if (!options.isFocused.value) {
        win?.requestUserAttention(UserAttentionType.Critical).catch(() => {})
      }
    }

    // sessionStart：分配 sessionId（Tab 元数据在前端；Rust 侧 set_session_id
    // 已维护远程会话表，两处存储各司其职）。带官方标题（CLI /rename、--name、
    // resume 历史标题）时 Tab 名对齐——占位类名才跟随，用户改过的名不动
    if (status.trigger.type === 'sessionStart') {
      const sessionId = status.sessionId
      if (sessionId) {
        const data = status.trigger.data
        sessionStore.assignSessionIdByPtyId(status.ptyId, sessionId, data.model)
        if (data.sessionTitle && isPlaceholderSessionName(tab.name, sessionId)) {
          sessionStore.updateTabName(tab.tabId, data.sessionTitle)
        }
      }
      return
    }

    // sessionEnd（对话切换）：/clear、/resume 后旧对话不再属于此 Tab——解除
    // sessionId 关联、释放认领（sessionIds）、名重置占位（旧 prompt 名不得残留
    // 到新对话）。退出类 reason（prompt_input_exit 等）不清：对话仍在，stopped
    // Tab 重启要走 --resume，名保留。Rust 侧 entry.session_id 不区分 reason 全清
    // （CLI 已退出，手机端此刻恢复本就该开新 PTY，无 --resume 语义）
    if (status.trigger.type === 'sessionEnd') {
      const reason = status.trigger.data.reason
      if (reason === 'clear' || reason === 'resume') {
        tab.sessionId = null
        tab.sessionIds = []
        if (tab.name !== SESSION_NAME_PLACEHOLDER) {
          sessionStore.updateTabName(tab.tabId, SESSION_NAME_PLACEHOLDER)
        }
      }
      return
    }

    // userPromptSubmit 命名：官方标题（用户显式命名，/rename 注入回执）优先于
    // prompt 自动命名；后者仅占位类名时生效，截断统一 '…'
    if (status.trigger.type === 'userPromptSubmit') {
      const title = status.trigger.data.sessionTitle?.trim()
      if (title) {
        if (tab.name !== title) {
          sessionStore.updateTabName(tab.tabId, title)
        }
        return
      }
      if (isPlaceholderSessionName(tab.name, tab.sessionId)) {
        const prompt = status.trigger.data.prompt?.trim()
        if (prompt) {
          sessionStore.updateTabName(tab.tabId, truncateDisplayName(prompt))
        }
      }
    }
  }

  // 聚焦 + 终端可见 + tab 激活 → 清除 pending
  watch(
    [() => options.isFocused.value, () => options.isTerminalVisible.value, () => sessionStore.activeTabId],
    ([focused, visible, activeTabId]) => {
      if (focused && visible && activeTabId) {
        markViewed(sessionStore.tabs.get(activeTabId))
      }
    },
    { immediate: true },
  )

  onMounted(async () => {
    unlisten = await onHookStatus(handler)
    // 某端打开（attach）了 pending 会话：服务端已清"待关注"，本端 Tab 状态点同步
    // 去金黄（不监听则会被后续 sessions.list/hook-status 的服务端旧值冲回）
    unlistenViewed = await onSessionViewed(({ id }) => {
      const tab = sessionStore.getTabByPtyId(id)
      if (tab) tab.pending = false
    })
  })

  onUnmounted(() => {
    unlisten?.()
    unlisten = null
    unlistenViewed?.()
    unlistenViewed = null
  })
}
