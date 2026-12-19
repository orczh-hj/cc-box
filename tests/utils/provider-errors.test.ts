import { describe, it, expect, vi } from 'vitest'
import { providerErrorCode, providerErrorText, providerErrorKey } from '@/utils/provider-errors'

// 后端稳定错误码：Rust 侧错误的文本形如 `code: detail`；不是这个形状的按原文返回
describe('providerErrorCode', () => {
  it('ProviderError_Code_001', () => {
    expect(providerErrorCode('provider.proxy_broker_unsupported: the running CC-Box background service predates provider proxying')).toBe('provider.proxy_broker_unsupported')
    expect(providerErrorCode('codex_oauth.callback_port_busy: cannot listen on 127.0.0.1:1455')).toBe('codex_oauth.callback_port_busy')
    expect(providerErrorCode(new Error('upstream.http_error: HTTP 500'))).toBe('upstream.http_error')
    expect(providerErrorCode('provider.not_found')).toBe('provider.not_found')
  })

  it('ProviderError_NoCode_002', () => {
    // 任意文本 / 含空格的前缀 / 大写 / 非字符串都不当作错误码
    expect(providerErrorCode('Provider not found')).toBe('')
    expect(providerErrorCode('something bad: happened')).toBe('')
    expect(providerErrorCode('HTTP 401')).toBe('')
    expect(providerErrorCode(undefined)).toBe('')
    expect(providerErrorCode({ code: 'x.y' })).toBe('')
    expect(providerErrorCode(42)).toBe('')
  })
})

// 错误码 → i18n 键：点换成下划线（文案文件是扁平键）
describe('providerErrorKey', () => {
  it('ProviderError_Key_001', () => {
    expect(providerErrorKey('provider.proxy_broker_unsupported')).toBe('providerError_provider_proxy_broker_unsupported')
    expect(providerErrorKey('codex_oauth.risk_not_confirmed')).toBe('providerError_codex_oauth_risk_not_confirmed')
  })
})

// 有对应文案的错误码按 locale 渲染（带 detail 插值）；没有文案的或不是错误码的显示原文
describe('providerErrorText', () => {
  const known = new Set(['providerError_provider_proxy_broker_unsupported'])
  const t = vi.fn((key: string, params?: Record<string, unknown>) => (params?.detail ? `${key}|${params.detail}` : key))
  const te = vi.fn((key: string) => known.has(key))

  it('ProviderError_Text_001', () => {
    expect(providerErrorText(t, te, 'provider.proxy_broker_unsupported: restart CC-Box')).toBe('providerError_provider_proxy_broker_unsupported|restart CC-Box')
    expect(providerErrorText(t, te, 'codex_oauth.denied: authorization was denied')).toBe('codex_oauth.denied: authorization was denied')
    expect(providerErrorText(t, te, 'plain failure')).toBe('plain failure')
    expect(providerErrorText(t, te, new Error('plain failure'))).toBe('plain failure')
  })
})
