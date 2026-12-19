import type { ClaudeApiFormat } from '@/types/provider'

/**
 * 上游接口协议清单（与 Rust `provider_protocol.rs` 的 `ProviderProtocol` 同一语义）。
 * anthropic 直连；其余三种 Claude Code 不会说，由 CC-Box 本地代理转换。
 */
export const PROVIDER_API_FORMATS = ['anthropic', 'openai_chat', 'openai_responses', 'gemini_native'] as const

/** 归一化协议名：未知值回退 anthropic，大小写与首尾空白宽松 */
export function normalizeApiFormat(format?: string | null): ClaudeApiFormat {
  switch ((format ?? '').trim().toLowerCase()) {
    case 'openai_chat':
      return 'openai_chat'
    case 'openai_responses':
      return 'openai_responses'
    case 'gemini_native':
      return 'gemini_native'
    default:
      return 'anthropic'
  }
}

/** 非 anthropic 协议需要本地代理转换 */
export function apiFormatNeedsProxy(format?: string | null): boolean {
  return normalizeApiFormat(format) !== 'anthropic'
}
