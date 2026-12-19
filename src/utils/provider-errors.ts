/**
 * Provider 相关后端错误的稳定错误码（与 Rust `ProviderError` / `OAuthError` 的 `code` 对应）。
 *
 * 命令层把 Rust 错误转成字符串传给前端，形状是 `code: detail`。前端按 code 查 i18n 文案，
 * 查不到（旧后端的自由文本 / 未知码）就原样显示。
 */

const ERROR_CODE = /^([a-z0-9_]+(?:\.[a-z0-9_]+)+)(?::\s|$)/

function messageOf(err: unknown): string {
  if (typeof err === 'string') return err
  if (err instanceof Error) return err.message
  return ''
}

/** 从错误里取稳定错误码；不是 `code…` 形状返回空串 */
export function providerErrorCode(err: unknown): string {
  return messageOf(err).match(ERROR_CODE)?.[1] ?? ''
}

/** 错误码里 `code: ` 之后的人读说明；没有则空串 */
export function providerErrorDetail(err: unknown): string {
  const message = messageOf(err)
  const match = message.match(ERROR_CODE)
  if (!match) return ''
  return message.slice(match[0].length).trim()
}

/** 错误码 → i18n 键（文案文件是扁平键：点换成下划线） */
export function providerErrorKey(code: string): string {
  return `providerError_${code.replace(/\./g, '_')}`
}

/** 给用户看的错误文案：有对应 i18n 的错误码按 locale 渲染，否则显示原文 */
export function providerErrorText(
  t: (key: string, params?: Record<string, unknown>) => string,
  te: (key: string) => boolean,
  err: unknown,
): string {
  const message = messageOf(err)
  const code = providerErrorCode(err)
  if (!code) return message
  const key = providerErrorKey(code)
  if (!te(key)) return message
  return t(key, { detail: providerErrorDetail(err) })
}
