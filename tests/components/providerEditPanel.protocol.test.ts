import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { defineComponent, h, nextTick, reactive } from 'vue'
import type { Provider } from '@/types/provider'

const mocks = vi.hoisted(() => ({
  fetchModels: vi.fn(),
  isTauriEnv: true,
  open: vi.fn(),
  openExternal: vi.fn(),
}))

// ChatGPT 登录 store 的替身：面板只读 status / flowUrl / starting / error，调用 start / cancel / logout / load
const codexState = reactive({
  status: {
    loggedIn: false,
    needsRelogin: false,
    accountId: null,
    workspaceId: null,
    email: null as string | null,
    authenticatedAtMs: null,
    flow: null as { id: string; expiresAtMs: number } | null,
  },
  flowUrl: null as string | null,
  starting: false,
  error: '',
  isPolling: false,
  load: vi.fn(),
  start: vi.fn(),
  cancel: vi.fn(),
  logout: vi.fn(),
})

vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: (key: string) => key, te: () => true }),
}))

vi.mock('@/stores/app', () => ({
  useAppStore: () => ({ theme: 'dark' }),
}))

vi.mock('vue-codemirror', () => ({
  Codemirror: defineComponent({
    name: 'Codemirror',
    props: { modelValue: { type: String, default: '' } },
    emits: ['update:modelValue', 'change'],
    setup(props) {
      return () => h('textarea', { class: 'cm-stub', value: props.modelValue })
    },
  }),
}))

vi.mock('@/api/provider', () => ({
  fetchProviderModels: mocks.fetchModels,
}))

vi.mock('@/stores/codex-oauth', () => ({
  useCodexOauthStore: () => codexState,
}))

vi.mock('@/api/platform', () => ({
  get isTauriEnv() {
    return mocks.isTauriEnv
  },
  openExternal: mocks.openExternal,
}))

import ProviderEditPanel from '@/components/settings/providers/ProviderEditPanel.vue'

const BASE_ENV = {
  ANTHROPIC_BASE_URL: 'https://api.example.com',
  ANTHROPIC_MODEL: 'model-a',
  ANTHROPIC_DEFAULT_HAIKU_MODEL: 'haiku',
  ANTHROPIC_DEFAULT_SONNET_MODEL: 'sonnet',
  ANTHROPIC_DEFAULT_OPUS_MODEL: 'opus',
}

const commonConfig = { enabled: false, settings: {} }

function makeProvider(over: Partial<Provider> = {}): Provider {
  return {
    id: 'p1',
    name: 'P1',
    settingsConfig: { env: { ANTHROPIC_AUTH_TOKEN: 'sk-1', ...BASE_ENV } },
    inFailoverQueue: false,
    ...over,
  }
}

async function mountPanel(provider = makeProvider(), saved = true) {
  const wrapper = mount(ProviderEditPanel, { props: { provider, saved, commonConfig } })
  await nextTick()
  return wrapper
}

function envLabels(wrapper: ReturnType<typeof mount>): string[] {
  return wrapper.findAll('.env-key').map((node) => node.text().replace('*', '').trim())
}

async function select(wrapper: ReturnType<typeof mount>, selector: string, value: string) {
  const select = wrapper.find(selector)
  ;(select.element as HTMLSelectElement).value = value
  await select.trigger('change')
  await nextTick()
}

async function save(wrapper: ReturnType<typeof mount>): Promise<Provider> {
  await wrapper.find('.btn-save').trigger('click')
  const event = wrapper.emitted('save')
  expect(event, 'save event emitted').toBeTruthy()
  return event![event!.length - 1][0] as Provider
}

beforeEach(() => {
  vi.clearAllMocks()
  mocks.isTauriEnv = true
  mocks.fetchModels.mockReset()
  codexState.status = { loggedIn: false, needsRelogin: false, accountId: null, workspaceId: null, email: null, authenticatedAtMs: null, flow: null }
  codexState.flowUrl = null
  codexState.starting = false
  codexState.error = ''
  codexState.start.mockReset()
  codexState.cancel.mockReset()
  codexState.logout.mockReset()
  codexState.load.mockReset()
  mocks.open.mockReset()
  mocks.openExternal.mockReset()
  window.open = mocks.open as unknown as typeof window.open
})

// 非 anthropic 协议 + Key 字段是 ANTHROPIC_API_KEY：Key 行显示该字段、不出现 AUTH_TOKEN 行；
// 保存时协议与 Key 字段原样进 meta
describe('ProviderEditPanel 协议字段', () => {
  it('ProviderEditPanel_ProtocolFields_001', async () => {
    const provider = makeProvider({
      settingsConfig: { env: { ANTHROPIC_API_KEY: 'gk-1', ...BASE_ENV } },
      meta: { apiFormat: 'gemini_native', apiKeyField: 'ANTHROPIC_API_KEY' },
    })
    const wrapper = await mountPanel(provider)

    expect(envLabels(wrapper)).toEqual(['ANTHROPIC_API_KEY', 'ANTHROPIC_BASE_URL', 'ANTHROPIC_MODEL', 'ANTHROPIC_DEFAULT_HAIKU_MODEL', 'ANTHROPIC_DEFAULT_SONNET_MODEL', 'ANTHROPIC_DEFAULT_OPUS_MODEL', 'ANTHROPIC_DEFAULT_FABLE_MODEL'])
    expect((wrapper.find('.protocol-select').element as HTMLSelectElement).value).toBe('gemini_native')
    // Key 行是密码输入框，值是真实 Key
    const keyInput = wrapper.find('.env-row input.env-input')
    expect(keyInput.attributes('type')).toBe('password')
    expect((keyInput.element as HTMLInputElement).value).toBe('gk-1')

    const saved = await save(wrapper)
    expect(saved.meta?.apiFormat).toBe('gemini_native')
    expect(saved.meta?.apiKeyField).toBe('ANTHROPIC_API_KEY')
    expect(saved.settingsConfig.env.ANTHROPIC_API_KEY).toBe('gk-1')
    expect(saved.settingsConfig.env.ANTHROPIC_AUTH_TOKEN).toBeUndefined()
  })

  // 没有协议字段的旧 Provider：默认 anthropic + AUTH_TOKEN；保存不凭空写协议字段
  it('ProviderEditPanel_DefaultProtocol_002', async () => {
    const wrapper = await mountPanel()
    expect(envLabels(wrapper)).toEqual(['ANTHROPIC_AUTH_TOKEN', 'ANTHROPIC_BASE_URL', 'ANTHROPIC_MODEL', 'ANTHROPIC_DEFAULT_HAIKU_MODEL', 'ANTHROPIC_DEFAULT_SONNET_MODEL', 'ANTHROPIC_DEFAULT_OPUS_MODEL', 'ANTHROPIC_DEFAULT_FABLE_MODEL'])
    expect((wrapper.find('.protocol-select').element as HTMLSelectElement).value).toBe('anthropic')
    const saved = await save(wrapper)
    expect(saved.meta?.apiFormat).toBeUndefined()
    expect(saved.meta?.apiKeyField).toBeUndefined()
  })

  // Key 行用哪个变量由已有配置决定（预设 / 旧数据把 Key 放在 ANTHROPIC_API_KEY 就沿用），
  // 面板不再提供选择：保存后 Key 留在原变量，不搬家、不改 meta
  it('ProviderEditPanel_KeyFieldNotSwitchable_003', async () => {
    const wrapper = await mountPanel(
      makeProvider({ settingsConfig: { env: { ANTHROPIC_API_KEY: 'sk-1', ...BASE_ENV } } }),
    )
    expect(wrapper.find('.key-field-select').exists()).toBe(false)
    expect(envLabels(wrapper)[0]).toBe('ANTHROPIC_API_KEY')

    const saved = await save(wrapper)
    expect(saved.settingsConfig.env.ANTHROPIC_API_KEY).toBe('sk-1')
    expect(saved.settingsConfig.env.ANTHROPIC_AUTH_TOKEN).toBeUndefined()
    expect(saved.meta?.apiKeyField).toBeUndefined()
  })

  // 改协议：保存进 meta；没有「完整 URL」开关，保存不凭空写 isFullUrl
  it('ProviderEditPanel_ProtocolChange_004', async () => {
    const wrapper = await mountPanel()
    await select(wrapper, '.protocol-select', 'openai_chat')
    expect(wrapper.find('.full-url-toggle').exists()).toBe(false)
    const saved = await save(wrapper)
    expect(saved.meta?.apiFormat).toBe('openai_chat')
    expect(saved.meta?.isFullUrl).toBeUndefined()
  })
})

// 只遮 CC-Box 认的 Key 变量；按变量名子串（TOKEN|KEY）猜会把
// CLAUDE_CODE_MAX_CONTEXT_TOKENS 这类数值变量也显示成密码
describe('ProviderEditPanel 敏感变量', () => {
  it('ProviderEditPanel_SensitiveExactList_001', async () => {
    const wrapper = await mountPanel(
      makeProvider({
        settingsConfig: {
          env: { ...BASE_ENV, CLAUDE_CODE_MAX_CONTEXT_TOKENS: '200000', CLAUDE_CODE_MAX_OUTPUT_TOKENS: '32000' },
        },
      }),
    )
    await wrapper.find('.btn-toggle-custom').trigger('click')
    const types: Record<string, string> = {}
    for (const row of wrapper.findAll('.env-row')) {
      types[row.find('.env-key').text().replace('*', '').trim()] = row.find('input.env-input').attributes('type') ?? ''
    }
    expect(types.CLAUDE_CODE_MAX_CONTEXT_TOKENS).toBe('text')
    expect(types.CLAUDE_CODE_MAX_OUTPUT_TOKENS).toBe('text')
    expect(types.ANTHROPIC_AUTH_TOKEN).toBe('password')
  })
})

// ChatGPT 订阅：没有 Key / 地址行，协议固定；未登录时只有一个登录按钮，不需要先勾选风险确认；
// 桌面端点登录后把授权链接交给系统浏览器，已登录显示账号并可退出
describe('ProviderEditPanel ChatGPT 登录', () => {
  const codexProvider = () =>
    makeProvider({
      settingsConfig: { env: { ...BASE_ENV } },
      meta: { apiFormat: 'openai_responses', providerType: 'codex_oauth' },
    })

  it('ProviderEditPanel_CodexOAuth_001', async () => {
    codexState.start.mockImplementation(async () => {
      codexState.flowUrl = 'https://auth.openai.com/oauth/authorize?state=s'
      return codexState.flowUrl
    })
    const wrapper = await mountPanel(codexProvider())
    expect(codexState.load).toHaveBeenCalled()

    const labels = envLabels(wrapper)
    expect(labels).not.toContain('ANTHROPIC_AUTH_TOKEN')
    expect(labels).not.toContain('ANTHROPIC_API_KEY')
    expect(labels).not.toContain('ANTHROPIC_BASE_URL')
    expect(labels).toContain('ANTHROPIC_MODEL')
    expect((wrapper.find('.protocol-select').element as HTMLSelectElement).disabled).toBe(true)

    // 没有风险勾选框；风险提示收成一行小字
    expect(wrapper.find('.risk-accept').exists()).toBe(false)
    expect(wrapper.find('.codex-section').text()).toContain('codexOauthRiskNotice')

    const login = wrapper.find('.login-btn')
    expect((login.element as HTMLButtonElement).disabled).toBe(false)

    await wrapper.find('.login-btn').trigger('click')
    await nextTick()
    expect(codexState.start).toHaveBeenCalledWith(1)
    await nextTick()
    // 桌面：授权链接交给系统浏览器，不在当前窗口里 window.open
    expect(mocks.openExternal).toHaveBeenCalledWith('https://auth.openai.com/oauth/authorize?state=s')
    expect(mocks.open).not.toHaveBeenCalled()
    // 等待期间只留一行状态 + 取消，外加一个「浏览器没打开」时的兜底链接
    expect(wrapper.find('.codex-section').text()).toContain('codexOauthFlowPending')
    expect(wrapper.find('.auth-link').text()).toBe('codexOauthOpenLinkFallback')
    expect(wrapper.find('.codex-section .btn-secondary-sm').text()).toBe('codexOauthCancelFlow')
  })

  // 远程 Web UI：不在当前（手机）浏览器打开授权链接——回调是宿主机的 localhost；显示链接与提示
  it('ProviderEditPanel_CodexOAuthRemote_002', async () => {
    mocks.isTauriEnv = false
    codexState.start.mockImplementation(async () => {
      codexState.flowUrl = 'https://auth.openai.com/oauth/authorize?state=s'
      return codexState.flowUrl
    })
    const wrapper = await mountPanel(codexProvider())
    await wrapper.find('.login-btn').trigger('click')
    await nextTick()
    await nextTick()
    expect(mocks.openExternal).not.toHaveBeenCalled()
    const link = wrapper.find('.auth-link')
    expect(link.exists()).toBe(true)
    expect(link.attributes('href')).toBe('https://auth.openai.com/oauth/authorize?state=s')
    expect(wrapper.find('.codex-section').text()).toContain('codexOauthRemoteHint')
  })

  // 已登录：显示邮箱与退出按钮；点击退出走 store（确认框在 store 里）
  it('ProviderEditPanel_CodexOAuthLoggedIn_003', async () => {
    codexState.status.loggedIn = true
    codexState.status.email = 'me@example.com'
    const wrapper = await mountPanel(codexProvider())
    expect(wrapper.find('.codex-section').text()).toContain('me@example.com')
    expect(wrapper.find('.login-btn').exists()).toBe(false)
    await wrapper.find('.logout-btn').trigger('click')
    expect(codexState.logout).toHaveBeenCalled()
  })

  // 登录出错：显示稳定错误码对应的文案
  it('ProviderEditPanel_CodexOAuthError_004', async () => {
    codexState.error = 'codex_oauth.callback_port_busy'
    const wrapper = await mountPanel(codexProvider())
    expect(wrapper.find('.codex-section').text()).toContain('providerError_codex_oauth_callback_port_busy')
  })
})

// 拉模型列表：拉到的模型直接列在按钮下方；先选中一个模型框再点列表里的模型，模型名填进那个框；
// 输入框照常可手填；失败时显示错误；未保存的新 Provider 不能拉（后端按已保存的配置请求）
describe('ProviderEditPanel 模型列表', () => {
  const rowInput = (wrapper: ReturnType<typeof mount>, key: string) =>
    wrapper.findAll('.env-row').find((row) => row.find('.env-key').text().includes(key))!.find('input.env-input')

  it('ProviderEditPanel_FetchModels_001', async () => {
    mocks.fetchModels.mockResolvedValue(['m-b', 'm-a'])
    const wrapper = await mountPanel()
    // 没拉之前不显示列表
    expect(wrapper.find('.model-list').exists()).toBe(false)
    const button = wrapper.find('.fetch-models')
    expect(button.exists(), 'fetch button rendered').toBe(true)
    expect(button.attributes('disabled'), 'fetch button enabled for a saved provider').toBeUndefined()
    await button.trigger('click')
    await nextTick()
    await nextTick()
    expect(mocks.fetchModels).toHaveBeenCalledWith('p1')
    expect(wrapper.find('.fetch-error').exists()).toBe(false)

    // 拉到的模型按名称排序列出来；没选过模型框时目标是主模型，当前值不在列表里则没有高亮
    const chips = () => wrapper.findAll('.model-chip').map((node) => node.text())
    expect(chips()).toEqual(['m-a', 'm-b'])
    expect(wrapper.find('.model-list-title').text()).toBe('availableModels')
    expect(wrapper.findAll('.model-chip.current')).toHaveLength(0)

    // 先选中 HAIKU 框，再点列表里的模型：填进 HAIKU 框，别的模型框不动
    await rowInput(wrapper, 'ANTHROPIC_DEFAULT_HAIKU_MODEL').trigger('focus')
    await wrapper.findAll('.model-chip')[0].trigger('click')
    expect((rowInput(wrapper, 'ANTHROPIC_DEFAULT_HAIKU_MODEL').element as HTMLInputElement).value).toBe('m-a')
    expect((rowInput(wrapper, 'ANTHROPIC_MODEL').element as HTMLInputElement).value).toBe('model-a')
    expect((rowInput(wrapper, 'ANTHROPIC_DEFAULT_SONNET_MODEL').element as HTMLInputElement).value).toBe('sonnet')
    // 高亮跟着「选中的框里现在是哪个模型」
    expect(wrapper.findAll('.model-chip.current').map((node) => node.text())).toEqual(['m-a'])

    // 换选 OPUS 框再点另一个模型
    await rowInput(wrapper, 'ANTHROPIC_DEFAULT_OPUS_MODEL').trigger('focus')
    await wrapper.findAll('.model-chip')[1].trigger('click')
    expect((rowInput(wrapper, 'ANTHROPIC_DEFAULT_OPUS_MODEL').element as HTMLInputElement).value).toBe('m-b')
    expect(wrapper.findAll('.model-chip.current').map((node) => node.text())).toEqual(['m-b'])

    // 也能自己填：列表里没有的名字照样写进去
    await rowInput(wrapper, 'ANTHROPIC_DEFAULT_SONNET_MODEL').setValue('my-own-model')
    expect((rowInput(wrapper, 'ANTHROPIC_DEFAULT_SONNET_MODEL').element as HTMLInputElement).value).toBe('my-own-model')
  })

  // 模型框固定五行：主模型 + 四档默认模型（含 Claude Code 新增的 Fable），每行都是可自由填写的输入框
  it('ProviderEditPanel_ModelRows_004', async () => {
    const wrapper = await mountPanel()
    expect(envLabels(wrapper)).toEqual([
      'ANTHROPIC_AUTH_TOKEN',
      'ANTHROPIC_BASE_URL',
      'ANTHROPIC_MODEL',
      'ANTHROPIC_DEFAULT_HAIKU_MODEL',
      'ANTHROPIC_DEFAULT_SONNET_MODEL',
      'ANTHROPIC_DEFAULT_OPUS_MODEL',
      'ANTHROPIC_DEFAULT_FABLE_MODEL',
    ])
    // 没填过的 FABLE 行是空输入框；保存时不凭空写进配置
    expect((rowInput(wrapper, 'ANTHROPIC_DEFAULT_FABLE_MODEL').element as HTMLInputElement).value).toBe('')
    const saved = await save(wrapper)
    expect(saved.settingsConfig.env.ANTHROPIC_DEFAULT_FABLE_MODEL).toBeUndefined()
    await rowInput(wrapper, 'ANTHROPIC_DEFAULT_FABLE_MODEL').setValue('claude-fable-x')
    expect((await save(wrapper)).settingsConfig.env.ANTHROPIC_DEFAULT_FABLE_MODEL).toBe('claude-fable-x')
  })

  // 模型框与「可用模型」列表对所有接口一致，不是只有 ChatGPT 订阅：四种协议 + ChatGPT 订阅都是同样五行模型框，
  // 拉取后都能列表选填
  it('ProviderEditPanel_ModelRows_AllProviders_005', async () => {
    const MODEL_ROWS = [
      'ANTHROPIC_MODEL',
      'ANTHROPIC_DEFAULT_HAIKU_MODEL',
      'ANTHROPIC_DEFAULT_SONNET_MODEL',
      'ANTHROPIC_DEFAULT_OPUS_MODEL',
      'ANTHROPIC_DEFAULT_FABLE_MODEL',
    ]
    const providers = [
      { label: 'anthropic', meta: { apiFormat: 'anthropic' } },
      { label: 'openai_chat', meta: { apiFormat: 'openai_chat' } },
      { label: 'openai_responses', meta: { apiFormat: 'openai_responses' } },
      { label: 'gemini_native', meta: { apiFormat: 'gemini_native' } },
      { label: 'codex_oauth', meta: { apiFormat: 'openai_responses', providerType: 'codex_oauth' } },
    ]
    mocks.fetchModels.mockResolvedValue(['x-2', 'x-1'])
    for (const { label, meta } of providers) {
      const wrapper = await mountPanel(makeProvider({ meta }))
      expect(envLabels(wrapper).filter((key) => MODEL_ROWS.includes(key)), label).toEqual(MODEL_ROWS)
      await wrapper.find('.fetch-models').trigger('click')
      await nextTick()
      await nextTick()
      expect(mocks.fetchModels).toHaveBeenCalledWith('p1')
      expect(wrapper.findAll('.model-chip').map((node) => node.text()), label).toEqual(['x-1', 'x-2'])
      await rowInput(wrapper, 'ANTHROPIC_DEFAULT_FABLE_MODEL').trigger('focus')
      await wrapper.findAll('.model-chip')[0].trigger('click')
      expect((rowInput(wrapper, 'ANTHROPIC_DEFAULT_FABLE_MODEL').element as HTMLInputElement).value, label).toBe('x-1')
      wrapper.unmount()
    }
  })

  it('ProviderEditPanel_FetchModelsError_002', async () => {
    mocks.fetchModels.mockRejectedValue('upstream.http_error: HTTP 401')
    const wrapper = await mountPanel()
    await wrapper.find('.fetch-models').trigger('click')
    await nextTick()
    await nextTick()
    expect(wrapper.find('.fetch-error').text()).toContain('providerError_upstream_http_error')
    expect(wrapper.findAll('input.env-input').length).toBeGreaterThan(0)
    // 拉取失败：不显示「可用模型」列表，输入框照常可手填
    expect(wrapper.find('.model-list').exists()).toBe(false)
    expect(wrapper.findAll('.model-chip')).toHaveLength(0)
  })

  it('ProviderEditPanel_FetchModelsUnsaved_003', async () => {
    const wrapper = await mountPanel(makeProvider({ id: 'unsaved-id' }), false)
    const button = wrapper.find('.fetch-models')
    expect((button.element as HTMLButtonElement).disabled).toBe(true)
    expect(button.attributes('title')).toContain('fetchModelsSaveFirst')
  })
})
