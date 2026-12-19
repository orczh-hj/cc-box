/**
 * ChatGPT（Codex）登录的风险提示版本。
 *
 * 必须与 Rust `codex_oauth::CODEX_OAUTH_RISK_VERSION` 一致：登录前用户确认的是当前版本的风险文案，
 * 前端把该版本回传给后端；文案有实质变化时两端一起递增，旧确认自动失效。
 */
export const CODEX_OAUTH_RISK_VERSION = 1
