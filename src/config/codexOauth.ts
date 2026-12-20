/**
 * ChatGPT（Codex）登录的风险提示版本。
 *
 * 必须与 Rust `codex_oauth::CODEX_OAUTH_RISK_VERSION` 一致，前端回传给后端、后端不一致即拒绝启动。
 * 面板不再要求勾选确认（与 cc-switch 一致），只把提示显示成一行小字；这个版本留给以后需要重新告知用户的实质变化。
 */
export const CODEX_OAUTH_RISK_VERSION = 1
