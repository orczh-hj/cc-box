import { setActivePinia, createPinia } from 'pinia'
import { beforeEach, describe, it, expect, vi } from 'vitest'
import type { CodexOAuthPublicStatus } from '@/types/provider'

const { api, confirm } = vi.hoisted(() => ({
  api: {
    codexOauthGetStatus: vi.fn(),
    codexOauthStart: vi.fn(),
    codexOauthPoll: vi.fn(),
    codexOauthCancel: vi.fn(),
    codexOauthLogout: vi.fn(),
  },
  confirm: vi.fn(),
}))

vi.mock('@/api/provider', () => api)

vi.mock('@/composables/useConfirm', () => ({
  uiConfirm: (...args: unknown[]) => confirm(...args),
}))

vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: (key: string) => key, te: () => true }),
}))

import { useCodexOauthStore } from '@/stores/codex-oauth'

const SIGNED_OUT: CodexOAuthPublicStatus = {
  loggedIn: false,
  needsRelogin: false,
  accountId: null,
  workspaceId: null,
  email: null,
  authenticatedAtMs: null,
  flow: null,
}

const LOGGED_IN: CodexOAuthPublicStatus = {
  ...SIGNED_OUT,
  loggedIn: true,
  accountId: 'local-1',
  workspaceId: 'ws-1',
  email: 'me@example.com',
  authenticatedAtMs: 1,
}

const FLOW = { id: 'flow-1', expiresAtMs: 2 }

beforeEach(() => {
  setActivePinia(createPinia())
  vi.clearAllMocks()
  vi.useFakeTimers()
})

// 加载：状态来自后端，不自己拼
describe('codex-oauth store', () => {
  it('CodexOauth_Load_001', async () => {
    api.codexOauthGetStatus.mockResolvedValue(LOGGED_IN)
    const store = useCodexOauthStore()
    await store.load()
    expect(store.status).toEqual(LOGGED_IN)
    expect(store.loaded).toBe(true)
  })

  // 启动登录：带上用户确认的风险版本；拿到授权链接；按流程 ID 轮询到流程结束为止
  it('CodexOauth_Start_002', async () => {
    api.codexOauthStart.mockResolvedValue({ flowId: 'flow-1', authorizationUrl: 'https://auth.openai.com/oauth/authorize?state=s', expiresAtMs: 2 })
    api.codexOauthGetStatus.mockResolvedValue({ ...SIGNED_OUT, flow: FLOW })
    api.codexOauthPoll
      .mockResolvedValueOnce({ ...SIGNED_OUT, flow: FLOW })
      .mockResolvedValueOnce(LOGGED_IN)
    const store = useCodexOauthStore()
    const url = await store.start(1)

    expect(api.codexOauthStart).toHaveBeenCalledWith(1)
    expect(url).toBe('https://auth.openai.com/oauth/authorize?state=s')
    expect(store.flowUrl).toBe('https://auth.openai.com/oauth/authorize?state=s')
    expect(store.starting).toBe(false)

    await vi.advanceTimersByTimeAsync(3500)
    expect(api.codexOauthPoll).toHaveBeenCalledTimes(2)
    expect(api.codexOauthPoll).toHaveBeenCalledWith('flow-1')
    expect(store.status).toEqual(LOGGED_IN)
    expect(store.isPolling).toBe(false)
    // 登录完成后授权链接不再需要
    expect(store.flowUrl).toBeNull()
  })

  // 后端拒绝启动（风险版本不符 / 1455 被占）：记下稳定错误码，不开始轮询
  it('CodexOauth_StartError_003', async () => {
    api.codexOauthStart.mockRejectedValue('codex_oauth.risk_not_confirmed: the risk notice was not acknowledged')
    const store = useCodexOauthStore()
    await expect(store.start(99)).rejects.toBeTruthy()
    expect(store.error).toBe('codex_oauth.risk_not_confirmed')
    expect(store.flowUrl).toBeNull()
    expect(store.starting).toBe(false)
    await vi.advanceTimersByTimeAsync(3500)
    expect(api.codexOauthPoll).not.toHaveBeenCalled()
  })

  // 轮询报错（超时 / 被拒绝）：停止轮询、记下错误码、按后端刷新状态
  it('CodexOauth_PollError_004', async () => {
    api.codexOauthStart.mockResolvedValue({ flowId: 'flow-1', authorizationUrl: 'https://auth.openai.com/x', expiresAtMs: 2 })
    api.codexOauthGetStatus.mockResolvedValue(SIGNED_OUT)
    api.codexOauthPoll.mockRejectedValue('codex_oauth.flow_expired: the login flow timed out')
    const store = useCodexOauthStore()
    await store.start(1)
    await vi.advanceTimersByTimeAsync(2000)
    expect(store.isPolling).toBe(false)
    expect(store.error).toBe('codex_oauth.flow_expired')
    expect(api.codexOauthGetStatus).toHaveBeenCalledTimes(2)
    expect(store.status).toEqual(SIGNED_OUT)
    expect(store.flowUrl).toBeNull()
  })

  // 取消：带上当前流程 ID，停止轮询，清掉授权链接
  it('CodexOauth_Cancel_005', async () => {
    api.codexOauthStart.mockResolvedValue({ flowId: 'flow-1', authorizationUrl: 'https://auth.openai.com/x', expiresAtMs: 2 })
    api.codexOauthGetStatus.mockResolvedValue({ ...SIGNED_OUT, flow: FLOW })
    api.codexOauthPoll.mockResolvedValue({ ...SIGNED_OUT, flow: FLOW })
    api.codexOauthCancel.mockResolvedValue(SIGNED_OUT)
    const store = useCodexOauthStore()
    await store.start(1)
    await store.cancel()
    expect(api.codexOauthCancel).toHaveBeenCalledWith('flow-1')
    expect(store.status).toEqual(SIGNED_OUT)
    expect(store.isPolling).toBe(false)
    expect(store.flowUrl).toBeNull()
    await vi.advanceTimersByTimeAsync(3500)
    expect(api.codexOauthPoll).not.toHaveBeenCalled()
  })

  // 没有进行中的流程时取消是空操作
  it('CodexOauth_CancelNoop_006', async () => {
    const store = useCodexOauthStore()
    await store.cancel()
    expect(api.codexOauthCancel).not.toHaveBeenCalled()
  })

  // 退出登录：先经 uiConfirm；取消不打后端，确认才登出并更新状态
  it('CodexOauth_Logout_007', async () => {
    const store = useCodexOauthStore()
    store.status = LOGGED_IN
    confirm.mockResolvedValue(false)
    await store.logout()
    expect(api.codexOauthLogout).not.toHaveBeenCalled()
    expect(store.status).toEqual(LOGGED_IN)

    confirm.mockResolvedValue(true)
    api.codexOauthLogout.mockResolvedValue(SIGNED_OUT)
    await store.logout()
    expect(api.codexOauthLogout).toHaveBeenCalledTimes(1)
    expect(store.status).toEqual(SIGNED_OUT)
  })

  // 授权已收到、后端正在连接 OpenAI 换 token：轮询拿到的流程带 phase=exchanging，
  // 轮询继续（流程还在）、授权链接保留——面板据此显示「正在连接 OpenAI」而不是「请在浏览器授权」
  it('CodexOauth_ExchangingPhase_008', async () => {
    api.codexOauthStart.mockResolvedValue({ flowId: 'flow-1', authorizationUrl: 'https://auth.openai.com/oauth/authorize?state=s', expiresAtMs: 2 })
    api.codexOauthGetStatus.mockResolvedValue({ ...SIGNED_OUT, flow: FLOW })
    api.codexOauthPoll.mockResolvedValue({ ...SIGNED_OUT, flow: { ...FLOW, phase: 'exchanging' } })
    const store = useCodexOauthStore()
    await store.start(1)

    await vi.advanceTimersByTimeAsync(1500)
    expect(store.status.flow?.phase).toBe('exchanging')
    expect(store.isPolling).toBe(true)
    expect(store.flowUrl).toBe('https://auth.openai.com/oauth/authorize?state=s')
  })

  // 上一次登录失败的错误码，在登录成功或开始新流程后不再残留（错误只在「没登录、没流程」时才有意义）
  it('CodexOauth_ErrorClearedOnSuccessOrNewFlow_009', async () => {
    const store = useCodexOauthStore()
    store.error = 'codex_oauth.network_error'

    // 仍未登录、没有流程：错误保留（这就是失败后的展示态）
    api.codexOauthGetStatus.mockResolvedValueOnce(SIGNED_OUT)
    await store.load()
    expect(store.error).toBe('codex_oauth.network_error')

    // 登录成功：清掉
    api.codexOauthGetStatus.mockResolvedValueOnce(LOGGED_IN)
    await store.load()
    expect(store.error).toBe('')
  })
})
