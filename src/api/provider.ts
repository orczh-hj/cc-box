/**
 * Provider API 函数
 * 封装 Tauri invoke 调用（经 transport 统一层，浏览器远程模式走 rpc.call）
 */
import { transport } from './transport'
import type { InvokeOpts } from './transport'
import type {
  Provider, ProvidersConfig, ImportResult, ProviderMeta, TestConnectionResult, AppliedSettings,
  CodexOAuthPublicStatus, CodexOauthStarted, UsageResult,
} from '@/types/provider'

const invoke = <T,>(cmd: string, args?: Record<string, unknown>, opts?: InvokeOpts): Promise<T> =>
  transport.invoke<T>(cmd, args, opts);

/** 获取 Provider 配置 */
export async function getProvidersConfig(): Promise<ProvidersConfig> {
  return invoke('get_providers_config')
}

/**
 * 用系统默认程序打开用户级 Claude settings.json（桌面专属）。
 * Rust 侧直接调用系统 open：JS shell 插件的 open 只允许 URL，本地路径会被 scope 拒绝。
 */
export async function openClaudeUserSettings(): Promise<void> {
  return invoke('open_claude_user_settings')
}

/** 保存 Provider 配置 */
export async function saveProvidersConfig(config: ProvidersConfig): Promise<void> {
  return invoke('save_providers_config', { config })
}

/** 激活 Provider（返回更新后的 appliedSettings；旧后端返回 null，调用方需守卫） */
export async function activateProvider(providerId: string): Promise<AppliedSettings> {
  return invoke('activate_provider', { providerId })
}

/** 创建 Provider */
export async function createProvider(
  name: string,
  settingsConfig: Record<string, any>,
  websiteUrl?: string,
  category?: string,
  icon?: string,
  iconColor?: string,
  meta?: ProviderMeta
): Promise<Provider> {
  return invoke('create_provider', {
    name,
    settingsConfig,
    websiteUrl,
    category,
    icon,
    iconColor,
    meta
  })
}

/** 更新 Provider */
export async function updateProvider(
  id: string,
  name?: string,
  settingsConfig?: Record<string, any>,
  notes?: string,
  meta?: ProviderMeta
): Promise<Provider> {
  return invoke('update_provider', {
    id,
    name,
    settingsConfig,
    notes,
    meta
  })
}

/** 删除 Provider */
export async function deleteProvider(id: string): Promise<void> {
  return invoke('delete_provider', { id })
}

/** 更新 Provider 排序 */
export async function updateProviderSortOrder(providerIds: string[]): Promise<void> {
  return invoke('update_provider_sort_order', { providerIds })
}

/** 更新通用配置 */
export async function updateCommonConfig(enabled: boolean, settings: Record<string, any>): Promise<void> {
  return invoke('update_common_config', { enabled, settings })
}

/** 检测 cc-switch 数据库是否存在 */
export async function checkCcSwitchDbExists(): Promise<boolean> {
  return invoke('check_cc_switch_db_exists')
}

/** 从 cc-switch 数据库导入 Provider */
export async function importFromCcSwitch(): Promise<ImportResult> {
  return invoke('import_from_cc_switch')
}

/** 测试 Provider 连接（按协议：代理协议经 Broker 的本地代理，anthropic 直连） */
export async function testProviderConnection(providerId: string): Promise<TestConnectionResult> {
  return invoke('test_provider_connection', { providerId })
}

/** 拉上游模型列表（四种协议；ChatGPT 订阅打 Codex 后端的模型列表）。只返回模型 ID */
export async function fetchProviderModels(providerId: string): Promise<string[]> {
  return invoke('fetch_provider_models', { providerId })
}

/**
 * 查 Provider 额度（余额 / 令牌额度），只读。
 * reject 仅表示瞬时传输失败（调用方保留上次成功值）。
 * 出站查询每类上限 15s、远程 rpc 默认也是 15s，显式放宽避免慢查询被误判失败
 */
export async function queryProviderUsage(providerId: string): Promise<UsageResult> {
  return invoke('query_provider_usage', { providerId }, { timeoutMs: 30000 })
}

/** ChatGPT 登录状态（不含令牌） */
export async function codexOauthGetStatus(): Promise<CodexOAuthPublicStatus> {
  return invoke('codex_oauth_get_status')
}

/**
 * 启动 ChatGPT 登录：只返回授权链接，后端不开浏览器。
 * `riskVersion` 是用户确认过的风险提示版本，与后端当前版本不一致时后端拒绝启动
 */
export async function codexOauthStart(riskVersion: number): Promise<CodexOauthStarted> {
  return invoke('codex_oauth_start', { riskVersion })
}

/** 轮询登录流程（状态变化时后端会广播 state-changed(providers)） */
export async function codexOauthPoll(flowId: string): Promise<CodexOAuthPublicStatus> {
  return invoke('codex_oauth_poll', { flowId })
}

/** 取消登录流程（释放 1455 回调端口） */
export async function codexOauthCancel(flowId: string): Promise<CodexOAuthPublicStatus> {
  return invoke('codex_oauth_cancel', { flowId })
}

/** 退出 ChatGPT 登录（清掉本机保存的令牌；调用前须经 uiConfirm） */
export async function codexOauthLogout(): Promise<CodexOAuthPublicStatus> {
  return invoke('codex_oauth_logout')
}