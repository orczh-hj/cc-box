import { describe, it, expect } from 'vitest'
import { PROVIDER_API_FORMATS, normalizeApiFormat } from '@/config/providerApiFormats'

// 四种协议都在清单里，anthropic 排第一（默认项）
describe('PROVIDER_API_FORMATS', () => {
  it('ApiFormat_List_001', () => {
    expect([...PROVIDER_API_FORMATS]).toEqual(['anthropic', 'openai_chat', 'openai_responses', 'gemini_native'])
  })
})

// 与 Rust ProviderProtocol::parse 同一语义：未知值回退 anthropic，大小写与空白宽松
describe('normalizeApiFormat', () => {
  it('ApiFormat_Known_001', () => {
    expect(normalizeApiFormat('openai_chat')).toBe('openai_chat')
    expect(normalizeApiFormat('openai_responses')).toBe('openai_responses')
    expect(normalizeApiFormat('gemini_native')).toBe('gemini_native')
    expect(normalizeApiFormat('anthropic')).toBe('anthropic')
  })

  it('ApiFormat_UnknownFallback_002', () => {
    expect(normalizeApiFormat('grpc_future')).toBe('anthropic')
    expect(normalizeApiFormat(undefined)).toBe('anthropic')
    expect(normalizeApiFormat('')).toBe('anthropic')
  })

  it('ApiFormat_LenientCase_003', () => {
    expect(normalizeApiFormat(' OpenAI_Chat ')).toBe('openai_chat')
  })
})
