/**
 * ChatGPT（Codex）登录状态 Store
 *
 * 只保存后端返回的公开状态与「本窗口发起的登录流程」的授权链接；不接触任何令牌。
 * 登录 / 轮询 / 取消 / 登出都经 Broker 单点执行，这里只负责触发与轮询节奏。
 */
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { CodexOAuthPublicStatus } from '@/types/provider'
import {
  codexOauthGetStatus,
  codexOauthStart,
  codexOauthPoll,
  codexOauthCancel,
  codexOauthLogout,
} from '@/api/provider'
import { providerErrorCode } from '@/utils/provider-errors'
import { uiConfirm } from '@/composables/useConfirm'

const SIGNED_OUT: CodexOAuthPublicStatus = {
  loggedIn: false,
  needsRelogin: false,
  accountId: null,
  workspaceId: null,
  email: null,
  authenticatedAtMs: null,
  flow: null,
}

/** 轮询间隔：登录流程本身有 15 分钟，不需要更密 */
const POLL_INTERVAL_MS = 1500

export const useCodexOauthStore = defineStore('codex-oauth', () => {
  const { t } = useI18n()

  const status = ref<CodexOAuthPublicStatus>({ ...SIGNED_OUT })
  const loaded = ref(false)
  /** 本窗口发起的登录流程的授权链接（登录完成 / 取消 / 失败后清空） */
  const flowUrl = ref<string | null>(null)
  const starting = ref(false)
  /** 最近一次操作的稳定错误码（空串 = 无） */
  const error = ref('')
  const isPolling = ref(false)

  let pollTimer: ReturnType<typeof setInterval> | null = null

  function stopPolling() {
    if (pollTimer !== null) {
      clearInterval(pollTimer)
      pollTimer = null
    }
    isPolling.value = false
  }

  function applyStatus(next: CodexOAuthPublicStatus) {
    status.value = next
    // 流程已不在进行（登录成功 / 被拒绝 / 超时）：授权链接不再需要
    if (!next.flow) flowUrl.value = null
    // 登录成功或开始了新流程：上一次失败的提示不再相关
    if (next.loggedIn || next.flow) error.value = ''
  }

  async function load() {
    try {
      applyStatus(await codexOauthGetStatus())
      loaded.value = true
    } catch (err) {
      error.value = providerErrorCode(err)
    }
  }

  function schedulePoll(flowId: string) {
    stopPolling()
    const tick = async () => {
      try {
        const next = await codexOauthPoll(flowId)
        applyStatus(next)
        if (!next.flow || next.flow.id !== flowId) stopPolling()
      } catch (err) {
        stopPolling()
        flowUrl.value = null
        error.value = providerErrorCode(err)
        await load()
      }
    }
    // 启动后刚 load 过，第一个轮询到一个间隔之后
    pollTimer = setInterval(tick, POLL_INTERVAL_MS)
    isPolling.value = true
  }

  /** 启动登录。返回授权链接：桌面前端直接打开浏览器，远程页面展示链接让用户在宿主机打开 */
  async function start(riskVersion: number): Promise<string> {
    starting.value = true
    error.value = ''
    try {
      const started = await codexOauthStart(riskVersion)
      flowUrl.value = started.authorizationUrl
      await load()
      schedulePoll(started.flowId)
      return started.authorizationUrl
    } catch (err) {
      error.value = providerErrorCode(err)
      flowUrl.value = null
      throw err
    } finally {
      starting.value = false
    }
  }

  async function cancel() {
    const flowId = status.value.flow?.id
    stopPolling()
    flowUrl.value = null
    if (!flowId) return
    try {
      applyStatus(await codexOauthCancel(flowId))
    } catch (err) {
      error.value = providerErrorCode(err)
    }
  }

  /** 退出登录（破坏性：先经项目统一确认框） */
  async function logout() {
    const ok = await uiConfirm(t('codexOauthLogoutConfirm'), { danger: true, okText: t('codexOauthLogout') })
    if (!ok) return
    try {
      applyStatus(await codexOauthLogout())
    } catch (err) {
      error.value = providerErrorCode(err)
    }
  }

  function clearError() {
    error.value = ''
  }

  return {
    status,
    loaded,
    flowUrl,
    starting,
    error,
    isPolling,
    load,
    start,
    cancel,
    logout,
    applyStatus,
    clearError,
    stopPolling,
  }
})
