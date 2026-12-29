---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://code.claude.com/docs/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://code.claude.com/docs/llms.txt
> Use this file to discover all available pages before exploring further.

# 错误参考

> 查找 Claude Code 运行时错误消息，了解每个错误的含义以及如何修复。

本页列出 Claude Code 显示的运行时错误以及如何从每个错误中恢复，以及当响应似乎有问题但没有错误时要检查的内容。对于安装错误（如 `command not found` 或设置期间的 TLS 失败），请参阅[排查安装和登录问题](https://code.claude.com/docs/zh-CN/troubleshoot-install.md)。

除了[包装器和 IDE 错误](#wrapper-and-ide-errors)（由启动程序打印而不是 Claude Code 本身打印）外，这些错误和恢复命令适用于 CLI、[桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)和[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，因为这三个都包装相同的 Claude Code CLI。对于其他特定于使用入口的问题，请参阅该使用入口页面上的故障排除部分。

> [!NOTE]
>
> Claude Code 调用 Claude API 来获取模型响应，因此大多数运行时错误映射到底层 API 错误代码。本页介绍每个错误在 Claude Code 中的含义以及如何恢复。有关原始 HTTP 状态代码定义，请参阅 [Claude Platform 错误参考](https://platform.claude.com/docs/en/api/errors)。

## 查找您的错误

下表列出了错误消息以及每条消息对应的章节或步骤。

| 消息 | 部分 |
| :- | :- |
| `API Error: 500 Internal server error` | [服务器错误](#api-error-500-internal-server-error) |
| `API Error: Repeated 529 Overloaded errors` | [服务器错误](#api-error-repeated-529-overloaded-errors) |
| `Opus is experiencing high load` / `Fable is experiencing high load` | [服务器错误](#api-error-repeated-529-overloaded-errors) |
| `Request timed out` | [服务器错误](#request-timed-out)，或如果消息提到您的互联网连接，则为[网络](#unable-to-connect-to-api) |
| `API Error: No response from API` | [服务器错误](#no-response-from-api) |
| `API Error: Stream idle timeout - no chunks received` | [流式空闲看门狗](https://code.claude.com/docs/zh-CN/network-config.md#streaming-idle-watchdogs)，或在 Claude apps gateway 后方时为[长时间思考导致代理超时](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#long-thinking-ends-in-proxy-timeouts) |
| `Server error mid-response. The response above may be incomplete.` | [服务器错误](#the-response-above-may-be-incomplete) |
| `Connection lost mid-response` / `Your computer went to sleep mid-response` / `The response stopped arriving` | [服务器错误](#the-response-above-may-be-incomplete) |
| `Connection closed mid-response` / `Response stalled mid-stream` | [服务器错误](#the-response-above-may-be-incomplete) |
| `Part of the response never arrived` / `The response stream was malformed` | [服务器错误](#the-response-above-may-be-incomplete) |
| `API Error: Content block not found` / `API Error: Content block already closed` / `API Error: Stream event unreadable` | [服务器错误](#the-response-above-may-be-incomplete) |
| `Connection lost before a response was produced` / `Your computer went to sleep before a response was produced` / `The response stalled before a response was produced` | [自动重试](#automatic-retries) |
| `Connection closed while thinking` / `Response stalled while thinking` | [自动重试](#automatic-retries) |
| `Connection lost while your computer was asleep` | [自动重试](#automatic-retries) |
| `The model's tool call could not be parsed (retry also failed).` | [自动重试](#automatic-retries) |
| `<model> is temporarily unavailable, so auto mode cannot determine the safety of...` | [服务器错误](#auto-mode-cannot-determine-the-safety-of-an-action) |
| `The request to <model> failed with HTTP <status>, so auto mode cannot determine the safety of...` | [服务器错误](#auto-mode-cannot-determine-the-safety-of-an-action) |
| `Auto mode could not evaluate this action and is blocking it for safety` | [服务器错误](#auto-mode-cannot-determine-the-safety-of-an-action) |
| `Not run · auto mode's check had no usable answer` | [服务器错误](#auto-mode-cannot-determine-the-safety-of-an-action) |
| `Agent's <tool> not run · auto mode's check had no usable answer` / `<N> agent actions not run · auto mode's check had no usable answer` | [服务器错误](#auto-mode-cannot-determine-the-safety-of-an-action) |
| `Auto mode classifier transcript exceeded context window` | [服务器错误](#auto-mode-cannot-determine-the-safety-of-an-action) |
| `Agent aborted: auto mode classifier request refused by the safety safeguard` | [服务器错误](#auto-mode-cannot-determine-the-safety-of-an-action) |
| `The server-side auto mode classifier gave no verdict` | [服务器错误](#the-server-returned-no-safety-verdict) |
| `The action didn't run because the conversation is too long for auto mode's safety check` | [服务器错误](#the-server-returned-no-safety-verdict) |
| `Auto mode can't check this action because the conversation is too long for its safety check` | [服务器错误](#the-server-returned-no-safety-verdict) |
| `Something on the network between this self-hosted runner and Anthropic may be blocking auto mode's safety check` | [使会话符合条件](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md#make-the-session-eligible) |
| `Auto mode fell back to billed classifier requests` | [`denyInsteadOfPrompting` 还会阻止什么](https://code.claude.com/docs/zh-CN/settings-reference#what-else-denyinsteadofprompting-stops) |
| `Auto mode's built-in safety check ends by <date>` / `Starting <date>, auto mode will require server-side safety checks`，自 v2.1.348 起 | [服务器端分类器审查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review) |
| `<tool> was not reviewed and did not run: the conversation is too long for auto mode's classifier` | [服务器错误](#was-not-reviewed-and-did-not-run) |
| `Auto mode is unavailable — the server returned no safety verdict for the last 10 responses` | [服务器错误](#the-server-returned-no-safety-verdict) |
| `Agent terminated early due to an API error` | [服务器错误](#agent-terminated-early-due-to-an-api-error) |
| `You've hit your session limit` / `You've hit your weekly limit` / `You've hit your Opus limit` / `You've hit your Sonnet limit` | [使用限制](#youve-hit-your-session-limit) |
| `Usage credits required for 1M context` | [使用限制](#usage-credits-required-for-1m-context) |
| `Usage credits ran out before the response was finished.` | [添加使用额度](https://code.claude.com/docs/zh-CN/costs.md#add-usage-credits-to-your-subscription) |
| `the prompt to confirm went unanswered · nothing was sent`，自 v2.1.324 起 | [用量限制](#the-prompt-to-confirm-went-unanswered) |
| `Claude stopped here · send a message to be asked again` | [用量限制](#the-prompt-to-confirm-went-unanswered) |
| `Claude stopped here because <model> now requires usage credits` | [用量限制](#the-prompt-to-confirm-went-unanswered) |
| `Out of usage credits · waiting for auto-reload` | 如果等待后请求仍然失败，请[添加使用额度](https://code.claude.com/docs/zh-CN/costs.md#add-usage-credits-to-your-subscription)。 |
| `Usage limit reached · wrapping up` | [达到用量限制后短暂继续工作](https://code.claude.com/docs/zh-CN/interactive-mode.md#keep-working-briefly-past-a-usage-limit) |
| `Server is temporarily limiting requests` | [使用限制](#server-is-temporarily-limiting-requests) |
| `Request rejected (429)` | [使用限制](#request-rejected-429) |
| `Credit balance is too low` | [使用限制](#credit-balance-is-too-low) |
| `You've hit your monthly spend limit` / `You've hit your individual spend limit` / `You've hit your org's monthly spend limit` / `You've hit your channel's monthly spend limit` / `You've hit your team's shared budget` / `You've hit your individual usage limit` | [使用限制](#youve-hit-your-monthly-spend-limit) |
| `Could not update your spend limit` / `Could not remove your spend limit` | [用量限制](#could-not-update-your-spend-limit) |
| `spend limit reached` / `spend limit unavailable` / `This request exceeds your group's budget` | [用量限制](#spend-limit-reached) |
| `Usage is paused for your organization` | [联系支持团队](https://support.claude.com/en/articles/9015913-how-to-get-support) |
| `Not logged in · Please run /login` | [身份验证](#not-logged-in) |
| `Couldn't save your login` | [身份验证](#couldnt-save-your-login) |
| `Sign in again to take your previous account or API key off the config file.` | [身份验证](#sign-in-again-to-take-your-previous-account-or-api-key-off-the-config-file) |
| `Your account or API key may still be in the config file. Run claude auth logout.` | [身份验证](#your-account-or-api-key-may-still-be-in-the-config-file) |
| `Authentication required · Sign in again to continue` | [身份验证](#not-logged-in) |
| `Couldn't revoke the MCP sign-in for` / `Couldn't revoke <N> MCP sign-ins` | 前往消息中指明的服务，逐一撤销每个登录。 |
| `Couldn't finish removing your saved GitLab` | 前往签发每个令牌的服务，逐一撤销这些令牌。 |
| `Sign in again to continue`，显示在 Code 标签页中的卡片上 | [包装器和 IDE 错误](#claude-code-needs-a-recent-sign-in) |
| `Sign in again to use Claude Code`，显示在 Code 标签页中的横幅中 | [包装器和 IDE 错误](#claude-code-needs-a-recent-sign-in) |
| `Could not resolve authentication method` | [身份验证](#could-not-resolve-authentication-method) |
| `Invalid API key` | [身份验证](#invalid-api-key) |
| `Your apiKeyHelper script is failing` | [身份验证](#your-apikeyhelper-script-is-failing) |
| `Your organization's settings need an update` | [身份验证](#claude-code-didnt-send-your-claude-ai-login) |
| `Couldn't load your organization's settings. Check your connection` | [身份验证](#claude-code-didnt-send-your-claude-ai-login) |
| `Restart Claude Code to finish signing in` | [身份验证](#claude-code-didnt-send-your-claude-ai-login) |
| `Invalid auth token · Fix external auth token` | [身份验证](#invalid-request-header-value) |
| `Invalid ANTHROPIC_CUSTOM_HEADERS · Fix the environment variable` | [身份验证](#invalid-request-header-value) |
| `Invalid request header from the environment · Fix the environment variable` | [身份验证](#invalid-request-header-value) |
| `This organization has been disabled` / `Your ANTHROPIC_API_KEY belongs to a disabled organization` | [身份验证](#this-organization-has-been-disabled) |
| `Your organization has disabled API key authentication` | [身份验证](#your-organization-has-disabled-api-key-authentication) |
| `Your organization has disabled Claude subscription access` | [身份验证](#your-organization-has-disabled-claude-subscription-access) |
| `Claude Code can't use your Claude subscription` | 按照消息中的修复方法操作。 |
| `Scheduled tasks are off for your organization` | [身份验证](#routines-are-disabled-by-your-organizations-policy) |
| `Routines are off for your organization` | [身份验证](#routines-are-disabled-by-your-organizations-policy) |
| `Not saved: Claude can’t create or change scheduled tasks while this session is connected to Remote Control` | 按照消息中的修复方法操作。 |
| `Remote Control is only available when using Claude via api.anthropic.com` | [身份验证](#remote-control-requires-the-anthropic-api) |
| `OAuth token refresh failed — run /login to re-authenticate` | [身份验证](#remote-control-couldnt-refresh-your-login) |
| `JWT refresh failed: no OAuth token — run /login` | [身份验证](#remote-control-couldnt-refresh-your-login) |
| `Claude.ai login expired` | [身份验证](#remote-control-couldnt-refresh-your-login) |
| `Claude.ai login was rejected — run /login, then /remote-control` | [身份验证](#remote-control-couldnt-refresh-your-login) |
| `OAuth token unavailable — run /login to restore Remote Control` | [身份验证](#remote-control-couldnt-refresh-your-login) |
| `Signed out of Claude — run /login, then /remote-control` | [身份验证](#remote-control-couldnt-refresh-your-login) |
| `Remote Control could not renew this computer's connection` | [身份验证](#remote-control-could-not-renew-this-computers-connection) |
| `signed-in claude.ai account or organization changed on this machine` / `Remote Control stopped because Claude Code on the computer running this session` | [身份验证](#remote-control-stopped-because-the-signed-in-account-changed) |
| `Remote Control stopped — the app running this session is now signed in to a different Claude account` | [身份验证](#remote-control-stopped-because-the-app-running-the-session-signed-out-or-switched-accounts) |
| `Remote Control stopped — the app running this session is signed out of Claude` | [身份验证](#remote-control-stopped-because-the-app-running-the-session-signed-out-or-switched-accounts) |
| `Couldn't verify your organization's policy for remote control` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#couldnt-verify-your-organizations-policy-for-remote-control) |
| `Remote Control didn't finish connecting` | [启动 Remote Control 会话](https://code.claude.com/docs/zh-CN/remote-control.md#start-a-remote-control-session) |
| `Remote Control is disabled by your organization's policy` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#remote-control-is-disabled-by-your-organizations-policy) |
| `Remote Control was turned off by your organization's policy` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#remote-control-was-turned-off-by-your-organizations-policy) |
| `Trusted devices now required — run /remote-control to start a new session` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#trusted-devices-now-required) |
| `Didn't start session <id>` 后跟 `(its folder was picked on claude.ai)`，或以 `Couldn't start —` 开头并提及所选文件夹的会话标题 | 如果消息或标题指明了修复方法，请照做。否则，请在不选择子文件夹的情况下启动新会话。 |
| `Session failed: working folder not found:` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#working-folder-not-found) |
| `The program file this Remote Control started from is gone` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#program-file-is-gone) |
| `Session failed: program not found:` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#program-file-is-gone) |
| `Session failed: spawn error:` 后跟一条 `ENOENT` 消息 | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#program-file-is-gone) |
| `Claude Code stopped because of a problem with your sign-in or organization settings`，出现在 Remote Control 会话中 | 要找出问题，请在运行 `claude remote-control` 的终端中阅读 `Session failed:` 之后的错误。 |
| `The answer was not the server's. A proxy may have answered in its place.` | 检查您的代理或网络是否允许 [`api.anthropic.com`](https://code.claude.com/docs/zh-CN/network-config#network-access-requirements) 通过，然后再次运行 `claude remote-control`。 |
| `Remote Control disconnected:` 后跟提及 `share link` 的原因 | [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md#what-connected-devices-see) |
| `may not be saved to your account`，在您更改推送通知设置后出现 | 要确认更改已保存，请在 [Claude 移动应用](https://code.claude.com/docs/zh-CN/remote-control.md#mobile-push-notifications)中检查该设置。 |
| `Remote Control doesn’t show this conversation’s earlier messages on your other devices` / `Earlier messages aren’t shown here because` | 在运行该会话的计算机上阅读之前的消息。 |
| `wasn’t run on your computer` / `weren’t run on your computer`，出现在 Remote Control 会话中 | 按照消息中的修复方法操作。 |
| `OAuth token revoked` / `API Error: 401 OAuth` 后接 `token has expired` | [身份验证](#oauth-token-revoked-or-expired) |
| `Failed to authenticate: OAuth token revoked` | [身份验证](#oauth-token-revoked-or-expired) |
| `Your account does not have access to Claude. Please login again or contact your administrator.` | [身份验证](#oauth-token-revoked-or-expired) |
| `API Error: 401 Invalid authentication credentials` | [身份验证](#api-error-401-invalid-authentication-credentials) |
| `Login expired · Please run /login` / `Login expired · Sign in again to continue` | [身份验证](#login-expired) |
| 云端会话中的 `Authentication error · This may be a temporary network issue` | 重新发送您的消息。 |
| Agent 视图中的 `login required — run /login` | 如果其后跟有本表中列出的消息，请参见该行。否则请运行 `/login`。 |
| `Warning: this sign-in` | [检查已存储的登录何时结束](https://code.claude.com/docs/zh-CN/authentication.md#check-when-a-stored-login-ends) |
| `The browser can't return the sign-in to Claude Code automatically` | [身份验证](#couldnt-start-the-local-sign-in-listener) |
| `Couldn't start the local listener that receives the browser sign-in. Try again.` | [身份验证](#couldnt-start-the-local-sign-in-listener) |
| `The sign-in service couldn't finish signing you in (HTTP <status>)` | [登录和身份验证](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#login-and-authentication) |
| `Couldn't get an answer from the sign-in service` | [网络访问要求](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements) |
| `Failed to start OAuth callback server` | [身份验证](#failed-to-start-oauth-callback-server) |
| `Claude login not accepted · Run /login, then try again` | [身份验证](#claude-login-not-accepted) |
| `Artifacts need a claude.ai login` | [身份验证](#artifacts-need-a-claude-ai-login) |
| `Your authentication token belongs to organization` | [将登录限制到您的组织](https://code.claude.com/docs/zh-CN/authentication.md#restrict-login-to-your-organization) |
| `Not signed in to the Cloud gateway — run /login.` | [身份验证](#administrator-policy-requires-a-cloud-gateway-sign-in) |
| `Administrator policy requires a Cloud gateway sign-in on this machine` | [身份验证](#administrator-policy-requires-a-cloud-gateway-sign-in) |
| `Managed settings on this machine configure a Cloud gateway sign-in; run interactive /login to authenticate.` | [`claude auth login`](https://code.claude.com/docs/zh-CN/cli-reference#cli-commands) |
| `You chose an organization that is managed in Anthropic's Enterprise Admin Console` | [从 Claude Code 启用登录](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#turn-on-sign-in-from-claude-code) |
| `The organization's settings won't apply on this computer` | [哪些设置优先](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#which-settings-take-priority) |
| `no usable organization sign-in` / `no readable organization sign-in` | [登录结束时](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#when-a-sign-in-ends) |
| `the session no longer runs under that sign-in` / `This Claude Code process ran under your organization` / `After a sign-in to your organization, only a new session sends requests` / `Claude Code needs to restart to use it` | [登录 Claude Code](https://code.claude.com/docs/zh-CN/authentication.md#log-in-to-claude-code) |
| `This conversation ran under organization` / `This conversation ran under more than one organization` | [登录 Claude Code](https://code.claude.com/docs/zh-CN/authentication.md#log-in-to-claude-code) |
| `Claude Code could not read the managed settings that apply to this computer, which may require a sign-in to Anthropic` | [`enforceAnthropicSignIn`](https://code.claude.com/docs/zh-CN/settings-reference#enforceanthropicsignin) |
| `This computer's managed settings require a sign-in to Anthropic` / `This computer's settings require a sign-in to Anthropic that this app cannot use` | [要求登录](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code#require-the-sign-in-with-managed-settings) |
| `This computer's managed settings set the Microsoft Foundry key or token in use` / `This computer's managed settings could not be read, so the Microsoft Foundry key or token in use may be theirs` | [与控制台冲突的托管设置](https://claude.com/docs/third-party/claude-desktop/admin-console-claude-code-reference#managed-settings-that-conflict-with-the-console) |
| `Not logged in · Run /status for details` / `Run /status for details · API Error` / `no usable credential — see detail` | 在运行 `/login` 之前先运行 `/status`。如果您使用 `/login` 登录另一个账户，将会替换您的 [Enterprise Admin Console 登录](https://code.claude.com/docs/zh-CN/authentication.md#log-in-to-claude-code)。 |
| `Failed to authenticate: OAuth session expired and could not be refreshed` | [身份验证](#login-expired) |
| `Programs started in a Claude app session can't use the app's sign-in` | 在运行 `claude` 命令的机器上，于终端中运行 `claude auth login`。 |
| `Login reached its time limit · Please run /login` / `Failed to authenticate: this login reached its time limit` | [身份验证](#login-expired) |
| `Failed to authenticate: your claude.ai login expired` | [登录过期之后](https://code.claude.com/docs/zh-CN/authentication.md#after-the-login-expires) |
| `Expired login` 对话框 / `Your login expired, so nothing was sent` / `Your login expired. Run /login before you move or fork this session.` / `Session paused: your login expired` | 按照消息中的修复方法操作。 |
| `claude.ai login ended · usage now billed to` / `Warning: the claude.ai login on this machine has ended` | [登录过期之后](https://code.claude.com/docs/zh-CN/authentication.md#after-the-login-expires) |
| `The refresh token in CLAUDE_CODE_OAUTH_REFRESH_TOKEN was used for this attempt` | 修复其上方打印的拒绝原因，然后将 [`CLAUDE_CODE_OAUTH_REFRESH_TOKEN`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为新的令牌。 |
| `Couldn't finish logging out.` | 按照消息所述删除或清空凭据文件；如果消息中提供了链接，再撤销您的登录。 |
| `Could not refresh your login because another Claude Code process is refreshing it` | [身份验证](#could-not-refresh-your-login) |
| `Failed to refresh OAuth token: another Claude Code process is refreshing it or exited mid-refresh` | [身份验证](#could-not-refresh-your-login) |
| `Could not refresh your login: the disk that holds the Claude Code config directory (~/.claude by default), or your disk quota on it, is full` | [身份验证](#could-not-refresh-your-login-disk-full) |
| `Failed to refresh OAuth token: the disk that holds the Claude Code config directory (~/.claude by default), or your disk quota on it, is full` | [身份验证](#could-not-refresh-your-login-disk-full) |
| `Your account is on hold and can't use Claude Code. View details or appeal: https://claude.ai/restricted` | [身份验证](#your-account-is-on-hold) |
| `This account is on hold and can't sign in` / `This Claude Design account is on hold` / `The account signed in to Claude Design is on hold` | 打开消息中的链接以查看详情或提出申诉。 |
| `Your account is on hold and can't sign in to Claude Code. View details or appeal: https://claude.ai/restricted` | [身份验证](#your-account-is-on-hold) |
| `[ACTION REQUIRED] We've updated our Consumer Terms and Privacy Policy` / `[ACTION REQUIRED] An update to our Consumer Terms and Privacy Policy has taken effect` | 运行 `claude` 或打开链接，以消息所指明的为准。如果消息指明了某个账户，请以该账户登录 claude.ai。 |
| `Anthropic profile login expired · Re-authenticate your Anthropic profile` | [身份验证](#anthropic-profile-login-expired) |
| `Login expired · Run /login to sign in again, or re-authenticate your Anthropic profile` | [身份验证](#anthropic-profile-login-expired) |
| `Anthropic profile login expired · Run /login to use your claude.ai account instead, or re-authenticate the profile` | [身份验证](#anthropic-profile-login-expired) |
| `does not meet scope requirement user:profile` | [身份验证](#oauth-scope-requirement) |
| `Your organization requires an API key. Create one, or ask your admin.` | 在 `/login` 提示中，从 [Console 登录选项](https://code.claude.com/docs/zh-CN/authentication.md#sign-in-without-an-api-key)中选择 **Create an API key**。 |
| `claude.ai rejected the session token` / `session token rejected` | [身份验证](#claude-ai-rejected-the-session-token) |
| `MCP server "<name>" needs you to sign in again (run /mcp to re-authenticate)` | [身份验证](#mcp-server-needs-you-to-sign-in-again) |
| `rejected the credential from its headersHelper` / `rejected the Authorization header in its config` | [身份验证](#mcp-server-needs-you-to-sign-in-again) |
| `(check the helper, then start a new task or chat)` / `(update it, then start a new task or chat)` | [身份验证](#mcp-credential-rejected-in-cowork) |
| `MCP server "<name>" needs additional permissions (scope: "<scope>") — run /mcp to re-authenticate` | [身份验证](#mcp-server-needs-you-to-sign-in-again) |
| `MCP server "<name>" requires re-authorization (token expired)` | [身份验证](#mcp-server-needs-you-to-sign-in-again) |
| `Couldn't read the stored credentials for MCP server "<name>", so the request didn't run` | [身份验证](#couldnt-read-the-stored-credentials-for-mcp-server) |
| `A request to MCP server "<name>" was sent without your stored credentials` | [身份验证](#couldnt-read-the-stored-credentials-for-mcp-server) |
| `Couldn't remove the saved sign-in for "<name>"` / `Couldn't confirm the sign-out from "<name>"` | [从命令行进行身份验证](https://code.claude.com/docs/zh-CN/mcp.md#authenticate-from-the-command-line) |
| `This server's URL is missing or not a valid URL, so sign-in can't start` | [身份验证](#mcp-server-url-is-missing-or-not-a-valid-url) |
| `This service doesn't accept sign-ins from Claude Code` / `Incompatible auth server: does not support dynamic client registration` | [使用预配置的 OAuth 凭据](https://code.claude.com/docs/zh-CN/mcp.md#use-pre-configured-oauth-credentials) |
| `Sign-in unavailable (HTTP <status>)` / `Sign-in returned a web page`，来自 MCP 服务器登录 | 按照消息中的修复方法操作。 |
| `Issuer mismatch in authorization response (RFC 9207)` | [身份验证](#issuer-mismatch-in-authorization-response) |
| `Stopped an OAuth request` | [身份验证](#stopped-an-oauth-request) |
| `Refusing to send credentials to non-https token endpoint` / `from the MCP SDK for <server-url>` | [身份验证](#refusing-to-send-credentials-to-non-https-token-endpoint) |
| `Cloud gateway session expired — run /login to reconnect.` | [身份验证](#cloud-gateway-session-expired) |
| `Cloud gateway <url> no longer accepts this session` | [身份验证](#cloud-gateway-session-expired) |
| `Sign-in timed out while waiting for you to continue. Try again.` | [身份验证](#sign-in-timed-out-while-waiting-for-you-to-continue) |
| `AWS credentials expired or invalid` | [身份验证](#aws-credentials-expired-or-invalid) |
| `AWS authentication failed` | [身份验证](#aws-authentication-failed) |
| `Google Cloud credentials expired or invalid` | [身份验证](#google-cloud-credentials-expired-or-invalid) |
| `Google Cloud authentication failed` | [身份验证](#google-cloud-authentication-failed) |
| `Microsoft Foundry authentication failed` | [身份验证](#microsoft-foundry-authentication-failed) |
| `Gateway refused the request` | [身份验证](#gateway-refused-the-request) |
| `Could not load AWS credentials` / `Could not load Google Cloud credentials` | [身份验证](#could-not-load-aws-or-google-cloud-credentials) |
| `Could not load Azure credentials` | [Foundry 凭据未加载](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#bedrock-agent-platform-or-foundry-credentials-not-loading) |
| `AWS default-chain credential resolve timed out` | [身份验证](#aws-default-chain-credential-resolve-timed-out) |
| `Timed out after 60s waiting for AWS` | [身份验证](#bedrock-setup-verification-timed-out-waiting-for-aws) |
| `A request to AWS timed out. Check your network and proxy settings, then try again.` | [身份验证](#bedrock-setup-verification-timed-out-waiting-for-aws) |
| `Could not load the default credentials`，出现在 Google Cloud 的 Agent Platform 上 | [身份验证](#could-not-load-aws-or-google-cloud-credentials) |
| `Unable to connect to API` | [网络](#unable-to-connect-to-api) |
| `Unable to connect to API (INVALID_PURPOSE)`，或在设置期间或 `/login` 时出现 `INVALID_PURPOSE` | [网络](#ssl-certificate-errors) |
| `Connection refused —` / `Can't reach the API server —` / `No internet route —` / `Couldn't connect through your proxy` / `Connection dropped`，每个都带有括号中的错误代码 | [网络](#unable-to-connect-to-api) |
| `Unable to connect to Anthropic services`，在设置期间出现 | [网络](#unable-to-connect-to-anthropic-services) |
| `Unable to fetch your privacy settings at this time` | [claude.ai 上的隐私设置](https://claude.ai/settings/data-privacy-controls) |
| `Socket is closed` | [网络](#socket-is-closed) |
| `Waiting for API response · will retry in` | [自动重试](#automatic-retries)，或如果持续存在，则为[网络](#unable-to-connect-to-api) |
| `API returned an empty or malformed response` | [网络](#api-returned-an-empty-or-malformed-response) |
| `Streaming response ended before any complete data was received` | [网络](#streaming-response-ended-before-any-complete-data-was-received) |
| `Bedrock streaming response has content-type "..."; expected "application/vnd.amazon.eventstream"` | [网络](#bedrock-streaming-response-has-an-unexpected-content-type) |
| `Claude Code used only the certificates that it could read in full from the NODE_EXTRA_CA_CERTS file` / `Claude Code ignored all of the NODE_EXTRA_CA_CERTS file: it holds no certificate that Claude Code can read` | [自定义 CA 证书](https://code.claude.com/docs/zh-CN/network-config.md#custom-ca-certificates) |
| `SSL certificate verification failed` | [网络](#ssl-certificate-errors) |
| `PERMITTED_VIOLATION` / `EXCLUDED_VIOLATION` / `NAME_CONSTRAINTS_WITHOUT_SANS` / `UNSUPPORTED_CONSTRAINT_TYPE`，出现在 SSL 证书错误中 | [网络](#ssl-certificate-errors) |
| `SSL certificate error (...)`，在登录或启动期间出现 | [网络](#ssl-certificate-errors) |
| `unable to get local issuer certificate` | [网络](#ssl-certificate-errors) |
| `API Error: Request blocked before it reached Anthropic's API (HTTP 403)` | 如果您使用代理，请参见[代理配置](https://code.claude.com/docs/zh-CN/network-config.md#proxy-configuration)；或针对您所在的地区参见[支持的国家/地区](https://www.anthropic.com/supported-countries) |
| `403` 并带有 `x-deny-reason: host_not_allowed`，出现在云端会话或云端定时任务中 | [网络](#host-not-allowed-in-a-cloud-session) |
| `proxy refused the connection` | [网络](#the-proxy-refused-the-connection) |
| `403` 并带有 `GitHub GraphQL is not available from Claude Code sessions`，出现在云端会话中 | [GitHub 代理](https://code.claude.com/docs/zh-CN/cloud-environments.md#github-proxy) |
| 云端会话或云端定时任务中出现带有 `Access restricted by network policy. Contact IT Administrator.` 的 `403` | [修复被阻止的 Claude API 调用](https://code.claude.com/docs/zh-CN/cloud-environments.md#call-the-claude-api)。如果位于[自托管 Agent Proxy](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy) 之后，请参阅[会话中程序的 Claude API 错误](https://code.claude.com/docs/zh-CN/self-hosted-agent-proxy-troubleshooting.md#claude-api-errors-for-programs-in-a-session)。 |
| 带有 `In this cloud session a host fails to resolve like this` 的 `ENOTFOUND` | [网络](#host-not-allowed-in-a-cloud-session) |
| `The cloud environments service returned an empty response` / `The cloud environments service returned a response in an unexpected format` | [网络](#the-cloud-environments-service-returned-an-empty-or-unexpected-response) |
| `Failed to fetch session from Sessions API: Failed to fetch session logs` | [网络](#failed-to-fetch-session-from-sessions-api) |
| `Couldn't load the history of cloud session` | [网络](#couldnt-load-the-history-of-cloud-session) |
| `Couldn't reconnect to your Remote Control session` | [Remote Control 故障排除](https://code.claude.com/docs/zh-CN/remote-control.md#couldnt-reconnect-to-your-remote-control-session) |
| `N sessions ended while this machine was offline — the environment was cleaned up on the server and can't be resumed.` | [网络](#sessions-ended-while-this-machine-was-offline) |
| `Couldn't share the transcript.` | [网络](#couldnt-share-the-transcript) |
| `Couldn't send feedback` | [网络](#couldnt-send-feedback) |
| `MCP server "<name>" connection timed out. Your computer went to sleep or its clock changed while connecting.` | [网络](#mcp-server-connection-timed-out-during-a-sleep-or-clock-change) |
| `Prompt is too long` / `Input is too long for requested model` | [请求错误](#prompt-is-too-long) |
| `Prompt is too long · automatic compaction failed:` | [请求错误](#prompt-is-too-long) |
| `Prompt is too long · this conversation is a single exchange` / `A single-exchange conversation cannot be compacted` | [请求错误](#prompt-is-too-long) |
| `Prompt is too long · the provider said:` | [请求错误](#prompt-is-too-long) |
| `Prompt is too long · compacted` / `Compacted, but the messages alone are still` / `Compacted, but nothing more can be compacted` | [请求错误](#prompt-is-too-long) |
| `Context limit reached · /compact or /clear to continue` | [请求错误](#prompt-is-too-long) |
| `Context limit reached · /clear to continue` | [请求错误](#prompt-is-too-long) |
| `Could not compact` | 运行消息中指明的命令。如果未指明任何命令，请修复其显示的所有错误，然后运行 `/compact`。 |
| `capability_rejected: prompt_too_long`，出现在 Claude apps gateway 会话中 | [请求错误](#prompt-is-too-long) |
| `Your message was too long to send to Claude in full, so it was saved to a file for Claude to read.` | 检查 Claude 的回答是否涵盖了您消息中要求的所有内容。 |
| `upstream rejected the request` / `request too large for this upstream`，出现在 Claude apps gateway 会话中 | [上游错误消息](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#upstream-error-messages) |
| `upstream rate limit exceeded`，出现在 Claude apps gateway 会话中 | [上游错误消息](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#upstream-error-messages) |
| `all upstreams failed (N attempted)`，出现在 Claude apps gateway 会话中 | [上游错误消息](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#upstream-error-messages) |
| `Claude Code may not be enabled for your organization`，在通过 Claude apps gateway 登录后出现 | [Claude apps gateway 故障排除](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#troubleshooting) |
| `Context exceeds the ...-token limit by ... tokens`，出现在 `/context` 输出中 | [请求错误](#context-exceeds-the-token-limit) |
| `Request too large` | [请求错误](#request-too-large) |
| `Request too large for the API's 32MB request limit` | [请求错误](#request-too-large) |
| `Image was too large` | [请求错误](#image-was-too-large) |
| `API Error: an image in the conversation could not be processed and was removed` | [请求错误](#image-was-too-large) |
| `An image in the conversation exceeds the dimension limit for many-image requests` | [请求错误](#image-was-too-large) |
| `Unable to resize image` | [请求错误](#unable-to-resize-image) |
| `This model can’t read images. Switch models to use them.` | [设置模型](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model) |
| `Request rejected as unprocessable by the model` | [请求错误](#request-rejected-as-unprocessable-by-the-model) |
| `PDF too large` / `PDF is password protected` / `pdftoppm is not installed` | [请求错误](#pdf-errors) |
| `Extra inputs are not permitted` | [请求错误](#extra-inputs-are-not-permitted) |
| `API Error: 400 ... tools.N.custom.input_schema: JSON schema is invalid` / `Property keys should match pattern` | [请求错误](#tool-input-schema-is-invalid) |
| `/mcp` 中服务器旁显示的 `N tools left out` / `Claude wasn't given N tools because the Anthropic API would reject their input schemas` | [输入 schema 无效的工具](https://code.claude.com/docs/zh-CN/mcp.md#tools-with-invalid-input-schemas) |
| `MCP tools exceed the API's limit` | [配置工具搜索](https://code.claude.com/docs/zh-CN/mcp.md#configure-tool-search) |
| `Tool "mcp__<server>__<tool>" is not sent to Claude: its name has <N> characters and the API accepts at most 128` | [请求错误](#mcp-tool-name-over-128-characters) |
| `tools.N.custom.name: String should have at most 128 characters` | [请求错误](#mcp-tool-name-over-128-characters) |
| `tool_use.name: String should have at most 200 characters` | [请求错误](#tool-use-name-over-200-characters) |
| `There's an issue with the selected model` | [请求错误](#theres-an-issue-with-the-selected-model) |
| `The model ... is not available on your <provider> deployment` | 按照消息中的修复方法操作。 |
| `Switched to <fallback> because <model> is not available` | [当您的账户无法使用某个模型时](https://code.claude.com/docs/zh-CN/model-config.md#when-a-model-is-not-available-to-your-account) |
| `The requested model is not available from any serving location permitted for this request` | [Microsoft Foundry 故障排除](https://code.claude.com/docs/zh-CN/microsoft-foundry.md#troubleshooting) |
| `<model> would run outside your AWS region` | [当默认模型将在您的区域之外运行时](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#when-a-default-model-would-run-outside-your-region) |
| `Model ... is not a recognized model id` | [请求错误](#model-is-not-a-recognized-model-id) |
| `Model ... not found` | [请求错误](#model-not-found) |
| `Couldn't confirm model ... with the API` | [请求错误](#couldnt-confirm-model-with-the-api) |
| `API error: ... · model not changed` | [请求错误](#api-error-model-not-changed) |
| `Claude Opus is not available with the Claude Pro plan` | [请求错误](#claude-opus-is-not-available-with-the-claude-pro-plan) |
| `Auto mode needs a newer version of Claude Code` | [请求错误](#auto-mode-needs-a-newer-version-of-claude-code) |
| `Claude Code ... does not support this model; version ... or newer is required` | [请求错误](#claude-code-does-not-support-this-model) |
| `Claude Code ... or later is required for your organization` | [请求错误](#claude-code-does-not-support-this-model) |
| `Not supported in this version of Claude Code` | [模型别名中的版本要求](https://code.claude.com/docs/zh-CN/model-config.md#model-aliases) |
| `Claude Code ... is older than the minimum version required by your organization's policy` | [请求错误](#claude-code-does-not-support-this-model) |
| `Model ... is restricted by your organization's settings` | [请求错误](#model-is-restricted-by-your-organizations-settings) |
| `Model ... is not available. Your organization restricts model selection.` | [请求错误](#model-is-restricted-by-your-organizations-settings) |
| `In order to access this model, your organization or workspace must have data retention enabled` | [切换到 ZDR 下可用的模型](https://code.claude.com/docs/zh-CN/zero-data-retention.md#switch-to-a-model-available-under-zdr) |
| `data retention mode ... is not available for this model` | [Amazon Bedrock 上的数据保留](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#data-retention-on-amazon-bedrock) |
| `Access to this model requires data sharing to be enabled` | [Agent Platform 上的数据共享](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#data-sharing-on-agent-platform) |
| `Couldn't check whether your account can use this model` | [设置您的模型](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model) |
| `1M context is turned off` | [`CLAUDE_CODE_DISABLE_1M_CONTEXT` 变量](https://code.claude.com/docs/zh-CN/model-config#turn-off-1m-context) |
| `Can't switch to the default model` | [请求错误](#cant-switch-to-the-default-model) |
| `Switched back to ...` 并带有 `... is not available to you` | [在您选择模型后 Claude Code 切换回原模型](https://code.claude.com/docs/zh-CN/model-config.md#claude-code-switches-back-after-you-pick-a-model) |
| `Model switch ... blocked by a PreModelSwitch hook` | [请求错误](#model-switch-was-blocked-by-a-premodelswitch-hook) |
| `couldn't save it as your default` / `couldn't confirm it was saved as your default` | [请求错误](#couldnt-save-it-as-your-default) |
| `Advisor is deprecated` / `Advisor turned off` / `The advisor is turned off` | [Advisor 工具](https://code.claude.com/docs/zh-CN/advisor.md) |
| `is less capable than the current main model` / `Advisor will not activate on the main model` / `cannot advise` | [请求错误](#advisor-is-less-capable-than-the-current-main-model) |
| `<model> runs at standard speed · /fast switches to <model>` / `Staying on <model> for fast mode` | [Opus 5.6 与快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md#opus-5-6-and-fast-mode) |
| `Fast mode needs Vertex region global, us or eu` | [在 Agent Platform 上使用快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md#use-fast-mode-on-agent-platform) |
| `thinking.type.enabled is not supported for this model` | [请求错误](#thinking-type-enabled-is-not-supported-for-this-model) |
| `Effort '<level>' isn't available with thinking turned off on this model` | [请求错误](#effort-isnt-available-with-thinking-turned-off) |
| `effort '<level>' is not supported when thinking is disabled` | [请求错误](#effort-isnt-available-with-thinking-turned-off) |
| `API Error: 400 Invalid effort level` / `Your organization limits effort for <model>, so Claude Code is using '<level>' instead of '<level>'` | [组织 effort 限制](https://code.claude.com/docs/zh-CN/model-config.md#organization-effort-limits) |
| ``'claude-opus-4-8' does not support the `speed` parameter`` | [快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md) |
| `max_tokens must be greater than thinking.budget_tokens` | [请求错误](#thinking-budget-exceeds-output-limit) |
| `Claude's response exceeded the ... output token maximum` | [请求错误](#response-exceeded-the-output-token-maximum) |
| `The last attempt reached the limit while still thinking` | 降低 [effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)。 |
| `API Error: 400 due to tool use concurrency issues` | [请求错误](#tool-use-or-thinking-block-mismatch) |
| `API Error: 400 orphaned tool_result in conversation history` | [请求错误](#tool-use-or-thinking-block-mismatch) |
| `API Error: 400 duplicate tool_use ID in conversation history` | [请求错误](#tool-use-or-thinking-block-mismatch) |
| `Invalid data in redacted_thinking block` | [请求错误](#invalid-data-in-redacted-thinking-block) |
| `Opus 5.6 has stronger safeguards that can block biology research` | [设置您的模型](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model) |
| `Claude can't use thinking from another organization` | [保留的思考](https://platform.claude.com/docs/en/build-with-claude/preserved-thinking#account-bound-thinking) |
| `If other sessions work and this one keeps failing, start a new session` | LLM 网关协议页面上的[先原样重试，再去掉先前的思考重试](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#retry-unchanged-then-without-earlier-thinking) |
| `[Unsupported tool content removed]` | [请求错误](#unsupported-tool-content-removed) |
| `role 'system' must precede an 'assistant' message` | [请求错误](#role-system-must-precede-an-assistant-message) |
| `Invalid encrypted_content in search_result block` / `Invalid encrypted_index in text block` / `Failed to decrypt web search result content` | [请求错误](#invalid-encrypted-content-in-search-result-block) |
| `Invalid encrypted_stdout in encrypted_code_execution_result block` | [请求错误](#invalid-encrypted-content-in-search-result-block) |
| `server_tool_use.name: Input should be`，在恢复会话的每一轮中出现 | [请求错误](#unsupported-tool-content-removed) |
| `<model> can't help with this. Start a new session to continue` | [请求错误](#usage-policy-refusal) |
| `Claude Code is unable to respond to this request, which appears to violate our Usage Policy` | [请求错误](#usage-policy-refusal) |
| `<model>'s safeguards flagged this message` | [请求错误](#safety-measures-flagged-a-cybersecurity-topic) |
| `<model>'s safeguards flagged this session` | [请求错误](#safety-measures-flagged-a-cybersecurity-topic) |
| `<model>'s cryptanalysis safeguards flagged this message` | [密码分析标志的回退](https://code.claude.com/docs/zh-CN/model-config.md#fallback-for-cryptanalysis-flags) |
| `The Cyber Verification Program is not available with the data retention setting of this session` | [Cyber Verification Program](https://support.claude.com/en/articles/14604842-real-time-cyber-safeguards-on-claude) |
| `<model>'s safeguards flagged an image in this session` / `The flag was for an image.` | 按照消息中的修复方法操作。 |
| `<model> has safety measures that flagged this message for a cybersecurity topic` | [请求错误](#safety-measures-flagged-a-cybersecurity-topic) |
| `` Details: `[reasoning_extraction]` `` | [请求错误](#safeguards-flagged-a-request-for-claudes-reasoning) |
| `` Details: `[cryptanalysis]` `` | [模型配置](https://code.claude.com/docs/zh-CN/model-config.md#fallback-for-cryptanalysis-flags) |
| `API Error: Output blocked by content filtering policy` | [请求错误](#output-blocked-by-content-filtering-policy) |
| `Installation was killed before it could finish (exit code 137)` | [安装和登录故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#installation-was-killed-before-it-could-finish) |
| `The connection dropped while downloading the update` | [安装和登录故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#the-connection-dropped-while-downloading-the-update) |
| `Download timed out: exceeded the total deadline` | [安装和登录故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#the-connection-dropped-while-downloading-the-update) |
| `Release verification failed for Claude Code <version> (<reason>). The update was not installed.` | [安装和登录故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#release-verification-failed) |
| `Auto-update failed · Run claude doctor` | [安装和登录故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#auto-update-failed) |
| `--bg and --print conflict` | [命令行错误](#conflict-between-bg-and-print) |
| `Couldn't tell whether --bg is a flag or text here, so nothing was started` | [命令行错误](#couldnt-tell-whether-bg-is-a-flag-or-text) |
| `Error: Cannot use both --append-subagent-system-prompt and --append-subagent-system-prompt-file. Please use only one.` | [命令行错误](#conflict-between-a-system-prompt-flag-and-its-file-form) |
| `Error: bypassPermissions not supported in restricted mode` | [受限模式](https://code.claude.com/docs/zh-CN/permission-modes.md#restricted-mode-refuses-bypasspermissions) |
| `Session was started with bypass permissions, so plan mode won't ask before most edits or commands` | [计划模式](https://code.claude.com/docs/zh-CN/permission-modes.md#analyze-before-you-edit-with-plan-mode) |
| `Cloud sessions cannot be created from a --restricted session` | [命令行错误](#cloud-sessions-cannot-be-created-from-a-restricted-session) |
| `--fork-session can't fork a cloud session, so nothing was opened or sent` | [发送到云端会话时的错误](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#errors-when-sending-to-a-cloud-session) |
| `Cloud sessions are disabled by your organization's policy` | [命令行错误](#cloud-sessions-are-disabled-by-your-organizations-policy) |
| `Cloud sessions use your claude.ai login`，出现在指明某个凭据的策略拒绝消息末尾 | [命令行错误](#cloud-sessions-use-your-claude-ai-login) |
| `Couldn't verify your organization's policy for cloud sessions` | [命令行错误](#couldnt-verify-your-organizations-policy-for-cloud-sessions) |
| `Cloud sessions aren't available:`，后跟无法加载您组织策略的原因 | [命令行错误](#couldnt-verify-your-organizations-policy-for-cloud-sessions) |
| `Branch '<branch>' was not checked out` | [Teleport 要求](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#teleport-requirements) |
| `Loaded from the session's last compaction, so the messages it summarized aren't here.` | [在终端中继续云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#from-cloud-to-terminal) |
| `Cloud sessions aren't available with this Console sign-in. They need a claude.ai sign-in.` | [Unable to get organization UUID](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#unable-to-get-organization-uuid) |
| `Cloud sessions need a claude.ai sign-in` | [Unable to get organization UUID](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#unable-to-get-organization-uuid) |
| `Nothing was stashed: "<path>" is now a folder in place of a tracked file or link` / `are now folders in place of tracked files or links` | [命令行错误](#nothing-was-stashed-because-a-folder-replaced-a-tracked-file) |
| `Nothing was stashed: this checkout has a MERGE_AUTOSTASH record` / `Nothing was stashed: refs/stash is set, but git lists no stash entries` / `the stash list holds something /teleport did not put there` | [Teleport 要求](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#teleport-requirements) |
| `Error: --json-schema is not a valid JSON Schema` | [命令行错误](#the-json-schema-value-is-not-a-valid-json-schema) |
| `Error: Invalid --agents configuration:` | [命令行错误](#invalid-agents-configuration) |
| `Error: --agents takes a JSON object, or a file path only with --print (-p)` | [命令行错误](#invalid-agents-configuration) |
| `Error: --agents file not found` | [命令行错误](#invalid-agents-configuration) |
| `Agent '<name>' loads now that you trust this folder. Run the command again.` / `can't start here, because trust in this folder isn't saved` / `can't start: this folder isn't trusted` | 按照消息中的修复方法操作。 |
| `Error: Settings file exceeds the 2MiB limit` | [命令行错误](#settings-file-exceeds-the-2mib-limit) |
| `Configuration error in` | [命令行错误](#configuration-error-in-claude-json) |
| `Restored <path> from <backup>` / `Claude Code couldn't restore <path>, so this run uses a backup` | [`CLAUDE_CODE_RESTORE_CONFIG_FROM_BACKUP`](https://code.claude.com/docs/zh-CN/env-vars)、[命令行错误](#configuration-error-in-claude-json) |
| `Claude configuration file at <path> was empty and no backup holds anything: starting with defaults.` | [命令行错误](#claude-configuration-file-was-empty) |
| `The current directory no longer exists (it was deleted or moved)` / `Can't read the current directory` | [命令行错误](#the-current-directory-no-longer-exists) |
| `Temp directory <dir> ... Refusing to use it` / `Claude Code's temporary directory <dir> could not be created` | [命令行错误](#temp-directory-refused-or-cannot-be-created) |
| `ENOSPC: no space left on device, mkdir '<dir>'` | [命令行错误](#temp-directory-refused-or-cannot-be-created) |
| `Error: Claude Code could not save ... because the disk is full (ENOSPC)` / `because your disk quota is used up (EDQUOT)` | [命令行错误](#could-not-save-because-the-disk-is-full) |
| `couldn't be resolved to a real location, so its skills, commands, and agents weren't loaded` | [命令行错误](#directory-couldnt-be-resolved-to-a-real-location) |
| `Error: Workspace not trusted`，在启动 Remote Control 时出现 | [命令行错误](#workspace-not-trusted-when-starting-remote-control) |
| `Error: Workspace not trusted`，在运行 `claude ultrareview` 时出现 | [命令行错误](#workspace-not-trusted-when-running-claude-ultrareview) |
| `Ultrareview could not launch` | 请阅读冒号后面的原因。如果原因与登录、套餐或提供商有关，请参阅 [Ultrareview 要求](https://code.claude.com/docs/zh-CN/ultrareview.md#requirements)。 |
| `Ultrareview did not start` | [命令行错误](#ultrareview-did-not-start) |
| `Remote Control did not start: "<question>" got no answer` | [命令行错误](#remote-control-did-not-start-got-no-answer) |
| `` `<flag>` before `remote-control` is not carried over to the sessions Remote Control starts `` | [命令行错误](#not-carried-over-to-the-sessions-remote-control-starts) |
| `Remote Control did not start, because sessions would skip part or all of the --settings file` | [命令行错误](#remote-control-did-not-start-because-of-the-settings-file) |
| `The settings file <file> has changed since Remote Control started, so this session did not start` | [命令行错误](#settings-file-changed-since-remote-control-started) |
| `Session <id> was archived. Starting a new session instead.` | [停止服务器后恢复会话](https://code.claude.com/docs/zh-CN/remote-control.md#resume-sessions-after-stopping-the-server) |
| `--sandbox is not supported by claude remote-control` / `--no-sandbox is not supported by claude remote-control` | [命令行错误](#sandbox-is-not-supported-by-claude-remote-control) |
| `` `claude import` is not yet available in this build `` | [命令行错误](#claude-import-is-not-yet-available-in-this-build) |
| `Could not read Claude Code config` | [命令行错误](#could-not-read-claude-code-config) |
| `Could not import <server>: <reason>` | [命令行错误](#could-not-import-a-server-from-claude-desktop) |
| `Cannot add MCP server to scope: managed` | [命令行错误](#cannot-add-mcp-server-to-the-managed-scope) |
| `Cannot add MCP server: your organization's managed settings allow only MCP servers that plugins provide` | [命令行错误](#cannot-add-mcp-server-when-managed-settings-allow-only-plugin-servers) |
| `is Anthropic-hosted and doesn't support local OAuth` | [命令行错误](#anthropic-hosted-and-doesnt-support-local-oauth) |
| `Can't add to .mcp.json: it lists servers at the top level` | 将服务器移到 `mcpServers` 键下，如[项目作用域格式](https://code.claude.com/docs/zh-CN/mcp.md#project-scope)所示。 |
| `Can't read .mcp.json: it isn't a regular file or is larger than 2097152 bytes` | [命令行错误](#cant-read-mcp-json) |
| `MCP server "<name>" was not saved to` / `was not removed from` | [命令行错误](#mcp-server-was-not-saved-or-removed) |
| `"command" must be a non-empty string` / `"args" must be an array of strings` / `A remote server needs a "url" string` / `A "url" needs "type": "http" or "sse"` / `Unsupported "type"`，来自 Agent SDK 的 `setMcpServers()` 方法 | [`McpServerConfig` 类型](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#mcpserverconfig) |
| `MCP server "<name>" may not have been saved` / `may not have been removed` | [命令行错误](#mcp-server-may-not-have-been-saved-or-removed) |
| `Names that start with "claude.ai " are claude.ai connectors, which Claude Code can't remove` / `is a claude.ai connector, Claude Code can't remove it` | [禁用 claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#disable-claude-ai-connectors) |
| `Server rejected the Authorization header minted by the configured headersHelper` | [命令行错误](#server-rejected-the-authorization-header-minted-by-the-configured-headershelper) |
| `This server (Java MCP SDK 0.17.0 or older) rejected Claude Code's elicitation capability` | [命令行错误](#mcp-server-rejected-the-elicitation-capability) |
| `Error: MCP tool <name> (passed via --permission-prompt-tool) not found` | [命令行错误](#mcp-permission-prompt-tool-not-found) |
| `OAuth callback port <port> is already in use — another process may be holding it` | [命令行错误](#oauth-callback-port-is-already-in-use) |
| `No available ports for OAuth redirect` | [命令行错误](#no-available-ports-for-oauth-redirect) |
| `Shell command failed for pattern "..."`，来自 `/security-review` 或任何注入动态上下文的 skill | [命令行错误](#security-review-fails-without-origin-head) |
| `Shell command permission check failed for pattern "..."`，来自注入动态上下文的 skill | [命令行错误](#security-review-fails-without-origin-head) |
| ``Couldn't run `<command>` for <name>. This folder or one above it looks like a bare git repository that may not be yours``，来自注入动态上下文的 skill | [注入命令的权限检查](https://code.claude.com/docs/zh-CN/skills.md#permission-checks-on-injected-commands) |
| ``Couldn't run `<command>` for <name>. A file named HEAD or .git in this folder or one above it may not be yours``，来自注入动态上下文的 skill | [注入命令的权限检查](https://code.claude.com/docs/zh-CN/skills.md#permission-checks-on-injected-commands) |
| 来自 `/security-review` 或注入动态上下文的 skill 的 `Not run in /<name>` / `Ran anyway in /<name>` / `[not run: blocked by hook` | [PreSkillShellCommand 决策控制](https://code.claude.com/docs/zh-CN/hooks.md#preskillshellcommand-decision-control) |
| ``Skill <name> requires bash (`shell: bash` in frontmatter) but Git Bash was not found`` | [命令行错误](#security-review-fails-without-origin-head) |
| 来自 skill 或命令的 `didn't run a shell command that reads piped text` | 不要通过管道传入任何内容，并且在命令名称之后只输入您信任的参数：`claude -p "/<name> <arguments>"`。 |
| `No shell command in <name> was run, because the <tool> tool does not accept one of them` | [命令行错误](#no-shell-command-was-run) |
| `This skill, command or hook and the arguments filled into it add up to more than 4,000,000 characters` | [命令行错误](#skill-command-or-hook-over-the-4000000-character-limit) |
| `Input must be provided either through stdin or as a prompt argument when using --print` | [命令行错误](#input-must-be-provided-when-using-print) |
| `Claude Code can't read the keyboard here: stdin is not a terminal` | [命令行错误](#claude-code-cant-read-the-keyboard-here) |
| 来自 `claude purge` 的 `Claude Code can't prompt here: stdin and stdout are both piped or redirected` | [清除本地数据](https://code.claude.com/docs/zh-CN/claude-directory.md#clear-local-data) |
| `Couldn't delete 1 item` / `Couldn't delete <N> items`，来自 `claude purge` | [完成失败的 `claude purge`](https://code.claude.com/docs/zh-CN/claude-directory#finish-a-failed-claude-purge) |
| `Sessions stay for a folder with a similar name`，来自 `claude purge` | 仅当消息中指出的文件夹是此项目的旧路径时，才对该文件夹运行 [`claude purge <path>`](https://code.claude.com/docs/zh-CN/claude-directory#clear-local-data)。 |
| `Transcripts stay for sessions in <path>` / `Transcripts may stay for any git worktrees`，来自 `claude purge` | 检查每个 worktree 是否属于此项目，然后对其运行 [`claude purge <path>`](https://code.claude.com/docs/zh-CN/claude-directory#clear-local-data)。 |
| `Git would use a repository that Claude Code cannot match to this project or to one you trusted` / `Claude Code cannot tell which repository git would use here` / `This project's git repository isn't trusted` | [工作区信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust) |
| `git could write through a symbolic link in it` | 如果您将 `.git/index` 本身或 `.git/objects` 中的某个条目设为符号链接，请将其替换为其目标的副本。 |
| `Error: Input contained only whitespace` | [命令行错误](#input-contained-only-whitespace) |
| `Blank prompt — the message was only whitespace, so nothing was sent to the model.` | [命令行错误](#input-contained-only-whitespace) |
| `Error: stream-json input carried over 256M characters with no newline` | [命令行错误](#stream-json-input-carried-over-256m-characters-with-no-newline) |
| `Skill "<name>" is disabled via disableBundledSkills` / `Workflow "<name>" is disabled via disableBundledSkills` | [`disableBundledSkills`](https://code.claude.com/docs/zh-CN/settings-reference#disablebundledskills) |
| `Unknown command: /<name>`，无论是否带有 `Did you mean` 建议 | [命令行错误](#unknown-command) |
| `Diff is too large for ultrareview` / `PR #<N> is too large for ultrareview` | [命令行错误](#diff-is-too-large-for-ultrareview) |
| `Could not find merge-base with <branch>` | [命令行错误](#could-not-find-merge-base-with-the-base-branch) |
| `Your checkout has no branches (detached HEAD only)` | [命令行错误](#your-checkout-has-no-branches) |
| `but its shell has moved to`，来自 `/code-review ultra` 或 `/ultrareview` | 在要审查的仓库中启动新会话。 |
| `/big-bets needs auto mode` | [自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode) |
| `/big-bets isn't available on your plan` / `/big-bets isn't available on Standard seats` / `/big-bets isn't available for your account yet` / `/big-bets needs a Max, Ultra, or Enterprise plan, or a Premium Team seat` | [使用 `/big-bets` 发现高价值工作](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#big-bets) |
| `Ask your admin to turn on /big-bets` | [使用 `/big-bets` 发现高价值工作](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#big-bets) |
| `Your organization doesn’t allow this upload`，来自 `/big-bets` | [您的组织不允许此上传](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#organization-doesnt-allow-this-upload) |
| `/big-bets couldn’t start` / `/big-bets seems to have stopped` / `/big-bets ended without a results link` | [使用 `/big-bets` 发现高价值工作](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#big-bets) |
| `Ultrareview clones <owner>/<repo> in the cloud with the GitHub account connected to your Claude account, and none is connected` | [命令行错误](#no-github-account-is-connected-to-your-claude-account) |
| `Your connected GitHub account can't see <owner>/<repo>` | [命令行错误](#your-connected-github-account-cant-see-the-repository) |
| `The GitHub App preflight failed transiently (network or service hiccup) — retry in a moment to start from GitHub instead` | [命令行错误](#the-github-app-preflight-failed-transiently) |
| `Not uploading this working tree` 并带有 `follow that setting` | [命令行错误](#the-repository-upload-cant-follow-a-git-setting) |
| `Not uploading this working tree` 并附带其他原因 / `Git will not work in this checkout because its folder, or the .git in it, belongs to another user` | [不通过 GitHub 发送本地仓库](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#send-local-repositories-without-github) |
| `GitHub isn't connected to your Claude account, so this repository can't be cloned in the cloud` | [命令行错误](#github-isnt-connected-to-your-claude-account) |
| `Your GitHub CLI token wasn't sent because it expires within hours` | 按照消息中的修复方法操作。 |
| `Your GitHub organization has an IP allowlist that is blocking Claude` | [命令行错误](#a-github-organization-policy-is-blocking-claude) |
| `Your GitHub organization requires single sign-on` | [命令行错误](#a-github-organization-policy-is-blocking-claude) |
| `Your GitHub organization's identity provider (Microsoft Entra ID) has a Conditional Access policy that is blocking Claude` | [命令行错误](#a-github-organization-policy-is-blocking-claude) |
| `Single sign-on authorization needed` | [命令行错误](#single-sign-on-authorization-needed) |
| `Failed to resume the conversation` | [命令行错误](#failed-to-resume-the-conversation) |
| `No conversation found with session ID: <session-id>` | [命令行错误](#no-conversation-found-with-the-session-id) |
| `This conversation is also open in` 后接 `can't see each other's work` | [分支会话](https://code.claude.com/docs/zh-CN/sessions.md#branch-a-session) |
| `The original session is still open and keeps its goal` | [让 Claude 持续朝目标工作](https://code.claude.com/docs/zh-CN/goal.md) |
| `Every session you can continue here is archived` | [归档会话](https://code.claude.com/docs/zh-CN/sessions.md#archive-a-session) |
| `Windows reported an error (EBADF) when Claude Code read this session's transcript file` | [命令行错误](#windows-reported-an-error-ebadf) |
| `Failed to resolve base branch "HEAD"` / `Failed to resolve HEAD in <folder>` | [使用 worktree 运行并行会话](https://code.claude.com/docs/zh-CN/common-workflows.md#run-parallel-sessions-with-worktrees) |
| `points to a bare repository` | [手动管理 worktree](https://code.claude.com/docs/zh-CN/worktrees.md#manage-worktrees-manually) |
| `Cannot use PR/MR #<number>` | 按照消息中的修复方法操作。 |
| `Cannot switch renderers in this session` | [命令行错误](#cannot-switch-renderers-in-this-session) |
| `Cannot switch renderers while work is running in the background` | [命令行错误](#cannot-switch-renderers-in-this-session) |
| `Can't restart while work is running in the background` | [命令行错误](#cant-restart-while-work-is-running-or-remote-control-is-connected) |
| `Can't restart while Remote Control is connected. To use the installed version, exit and start Claude Code again, then run /resume.` | [命令行错误](#cant-restart-while-work-is-running-or-remote-control-is-connected) |
| `Can't restart while the editor is open` / `The editor is open. Close it to background this session.` | 按照消息中的修复方法操作。 |
| `Claude Code couldn't restart` | [命令行错误](#claude-code-couldnt-restart) |
| `Command failed with ENOENT: <command>` 且带有 `Executable not found in $PATH` | 安装缺失的程序，或将其所在文件夹添加到您的 `PATH` 中。然后从能够找到该程序的 shell 中重新启动 Claude Code |
| `Couldn't open Claude Desktop` | [命令行错误](#couldnt-open-claude-desktop) |
| `Failed to open Claude Desktop. Please try opening it manually.` | [命令行错误](#couldnt-open-claude-desktop) |
| `Couldn't read your Zed keymap` / `Couldn't back up your Zed keymap` / `Couldn't update your Zed keymap` / `Your Zed keymap is a symbolic link` | [命令行错误](#terminal-setup-left-your-zed-keymap-unchanged) |
| `Your Zed keymap isn't a readable list of keybindings` | [命令行错误](#terminal-setup-left-your-zed-keymap-unchanged) |
| `--desktop requires signing in with a Claude account` | [从 CLI 转来？](https://code.claude.com/docs/zh-CN/desktop.md#coming-from-the-cli) |
| `Skill usage reports are not available on this connection.` | [命令行错误](#skill-usage-reports-are-not-available-on-this-connection) |
| `Custom output styles can't be selected over Remote Control or from a relayed message` | [命令行错误](#custom-output-styles-cant-be-selected-over-remote-control) |
| `didn’t start. To run it, type it yourself` / `/subtask only runs when you type it yourself in this session` | 请在终端或 Claude 移动应用中亲自输入该命令。请参阅 [Remote Control 限制](https://code.claude.com/docs/zh-CN/remote-control.md#limitations)。 |
| `/plan didn't start. Type it yourself in a session that only your account can send to`，在云端会话中 | 在 [claude.ai/code](https://claude.ai/code) 启动一个新会话，并在其中输入 `/plan`。 |
| `Output styles are saved to local settings (.claude/settings.local.json), which this session doesn't load` | [命令行错误](#output-styles-are-saved-to-local-settings-which-this-session-doesnt-load) |
| `/recap only runs when you ask for it yourself in this session` | [命令行错误](#recap-only-runs-when-you-ask-for-it-yourself) |
| `/feedback is disabled by your organization's policy`，或 `/bug` 或 `/share` 的相同消息 | [命令行错误](#feedback-is-disabled-by-your-organizations-policy) |
| `this computer's history stays with an organization's sign-in` | 取消设置任何其他[凭据或云提供商设置](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence)以及任何[网关](https://code.claude.com/docs/zh-CN/gateways.md)设置。然后登录到其策略导致该消息的 Claude Enterprise 组织。 |
| `Couldn't read loop.md` | [使用 loop.md 自定义默认提示词](https://code.claude.com/docs/zh-CN/scheduled-tasks.md#customize-the-default-prompt-with-loop-md) |
| `Sandbox settings not changed: <path> couldn't be updated` | [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#sandbox-settings-not-changed) |
| `Voice mode is turned off by` / `Voice mode is turned on by` | [设置优先级](https://code.claude.com/docs/zh-CN/settings.md#settings-precedence) |
| `This command didn't run. To install or manage plugins and marketplaces` | [安装插件](https://code.claude.com/docs/zh-CN/plugins/install.md#install-a-plugin)下的 **VS Code** 标签页 |
| `` `plugin eval` is currently in early access `` / `` `plugin eval` is currently unavailable `` | [插件错误](#plugin-eval-is-currently-in-early-access) |
| `credential store on this machine holds a symbolic link inside it` | [授予工具](https://code.claude.com/docs/zh-CN/plugin-evals.md#grant-tools) |
| `cannot be disallowed`，来自 `claude plugin eval` | 使用内置工具的[确切名称](https://code.claude.com/docs/zh-CN/plugin-evals.md#disallow-tools)，并[将目标放在 `--disallow-tools` 之前](https://code.claude.com/docs/zh-CN/plugin-evals#choose-what-to-evaluate) |
| `cannot be evaluated where sessions load it` | [使用 evals 测试插件](https://code.claude.com/docs/zh-CN/plugin-evals.md#cannot-be-evaluated-where-sessions-load-it) |
| `--output-dir was given an empty path` | [命令选项](https://code.claude.com/docs/zh-CN/plugin-evals.md#command-options) |
| `Marketplace "<name>" is registered from an untrusted source` | [插件错误](#marketplace-is-registered-from-an-untrusted-source) |
| `Claude Code refuses the marketplace name "<name>"` | [插件错误](#claude-code-refuses-the-marketplace-name) |
| `Marketplace name impersonates an official Anthropic/Claude marketplace` | [插件错误](#claude-code-refuses-the-marketplace-name) |
| `Can't use the marketplace name "<name>"` | [保留名称](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference.md#reserved-names) |
| `Marketplace "<name>" is already added from a different source` | [插件错误](#marketplace-is-already-added-from-a-different-source) |
| `"<name>" is another spelling of "<reserved>", a reserved marketplace name` | [插件错误](#marketplace-name-is-another-spelling-of-a-reserved-name) |
| `Cannot add marketplace "<name>": Claude Code cannot install plugins from a marketplace with this name` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#cannot-install-plugins-from-a-marketplace-with-this-name) |
| `Cannot add marketplace "<name>": Claude Code reserves this name and cannot register a marketplace under it` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#claude-code-reserves-this-name) |
| `Marketplace "<name>" is added but ignored` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#marketplace-is-added-but-ignored) |
| `Marketplace "<name>", which managed settings declare, stands from another source and cannot be taken back while its declared source is unreachable` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#marketplace-cannot-be-taken-back-while-its-declared-source-is-unreachable) |
| `The list of installed plugins (installed_plugins.json) could not be read, so marketplace "<name>", which managed settings declare, cannot be taken back from another source` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#installed-plugins-could-not-be-read-so-marketplace-cannot-be-taken-back) |
| `Marketplace "<name>" is registered but was refused (see the debug log)` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#marketplace-is-added-but-ignored) |
| `references ${user_config.*} in a shell-form command` | [插件错误](#plugin-command-references-user-config) |
| `Monitor "<name>" from plugin <plugin> references ${user_config.*} in its command` | [插件错误](#plugin-command-references-user-config) |
| `headersHelper for MCP server '<name>' references ${user_config.*}` | [插件错误](#plugin-command-references-user-config) |
| `Plugin archive integrity check failed` | [插件错误](#plugin-archive-integrity-check-failed) |
| `SHA pin verification failed: submodule` / `Could not confirm that this repository's submodules are on their recorded commits` | [市场仓库中的 Git 子模块](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference.md#git-submodules-in-the-marketplace-repository) |
| `Couldn't finish the checkout. Run with --debug.`，针对插件或市场 | 使用 [`claude --debug-file <path>`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 启动会话，然后在 `/plugin` 中重复安装或更新操作。查看该路径下的调试日志以了解原因。 |
| `npm did not load the script that saves it`，针对来自 npm 的插件 | 在 Node.js 上使用 npm 7 或更高版本。如果有脚本包装了 npm，请修改该脚本，使其传递所接收到的 `NODE_OPTIONS` 值。 |
| `An npm plugin source must name a registry package` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#an-npm-plugin-source-must-name-a-registry-package) |
| `The packages it lists are not installed` / `The packages it lists were not installed, because` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#the-packages-it-lists-are-not-installed) |
| `does not load (...), so Claude Code ignores the whole file` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#does-not-load-so-claude-code-ignores-the-whole-file) |
| `<plugin> stays at <version>, because version <version> would lack packages` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#the-packages-it-lists-are-not-installed) |
| `path escapes plugin directory` | [插件错误](#path-escapes-plugin-directory) |
| `path not loaded: <path> — it leads into .mcpb-cache` | [范围限制和存在](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md#containment-and-existence) |
| `path not read: <path> is absolute or has a ".." part` | [插件错误](#server-file-path-not-read) |
| `Plugin path not found: <path>` | 修复启动会话时使用的插件路径。对于从 claude.ai 同步的插件，请重新启动 Claude Code。 |
| `commands path not found: <path>` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#commands-path-not-found) |
| `Plugin not loaded: its manifest <path> was not read` | [插件错误](#plugin-not-loaded-its-manifest-was-not-read) |
| `path couldn't be checked` / `path could not be checked` | [插件错误](#path-could-not-be-checked) |
| `Couldn't load hooks from <path>` / `Failed to load hooks from <path>` / `Hook load failed` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#failed-to-load-hooks-from-and-hooks-that-dont-fire) |
| `hooks.json declares PreToolUse/PermissionRequest` | 将事件放在 `hooks` 键下，如[插件 hook 示例](https://code.claude.com/docs/zh-CN/plugins/components.md#hooks)所示。 |
| `its marketplace entry path does not stay inside the marketplace directory` | [插件错误](#marketplace-entry-path-does-not-stay-inside-the-marketplace-directory) |
| `Plugin source path refused` | [插件错误](#marketplace-entry-path-does-not-stay-inside-the-marketplace-directory) |
| `Failed to load marketplace configuration` | [插件错误](#failed-to-load-marketplace-configuration) |
| `Marketplace configuration file is corrupted` | [插件错误](#failed-to-load-marketplace-configuration) |
| `Not enabled because its enabledPlugins entry is a version list` | [`enabledPlugins`](https://code.claude.com/docs/zh-CN/settings-reference#enabledplugins) |
| `--plugin-dir copy of "<name>" ignored: your organization requires its own copy` | 如需同时加载您的副本，请更改副本清单中的 [`name` 字段](https://code.claude.com/docs/zh-CN/plugins/manifest-reference#name)。 |
| `is already taken by a plugin your organization requires` | 按照消息中的修复方法操作。请参阅[名称冲突](https://code.claude.com/docs/zh-CN/plugins/loading.md#name-conflicts)。 |
| `Plugin "<name>@synced" is required by your organization and can't be disabled here` | [插件错误](#plugin-is-required-by-your-organization) |
| `"<plugin>" was not uninstalled: it is still switched on in <file>` | [插件错误](#plugin-was-not-uninstalled) |
| `"<plugin>" was not uninstalled: <file> is there and could not be read` | [插件错误](#plugin-was-not-uninstalled) |
| `Plugin "<plugin>" was not uninstalled: installed_plugins.json` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#installed-plugins-json-holds-a-record-this-version-cannot-read) |
| `was updated or removed, so this hook did not run` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#plugin-directory-does-not-exist) |
| `Plugin directory does not exist: <path>` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#plugin-directory-does-not-exist) |
| `Plugin "<name>" set this session's agent` / ``A plugin's `agent` setting is deprecated`` | [`agent` 设置](https://code.claude.com/docs/zh-CN/settings-reference#agent) |
| `Language server "<name>" couldn't start` | [插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#language-server-doesnt-start) |
| `LSP server '<name>' quit, and its plugin turns restarts off` | [`restartOnCrash` 和 `maxRestarts` 字段](https://code.claude.com/docs/zh-CN/plugins/manifest-reference#lspservers) |
| `Skipping connection (recent failure cached; retries automatically in 15 min, or edit the plugin config to retry now)` | [插件错误](#skipping-connection-recent-failure-cached) |
| `Couldn't check this plugin's permissions` | [安装前审查插件](https://code.claude.com/docs/zh-CN/plugins/security.md#review-a-plugin-before-you-install) |
| `won't load as a plugin because your organization's managed settings set "strictPluginOnlyCustomization"` | [被托管设置阻止的 Skills 目录插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#skills-directory-plugins-blocked-by-managed-settings) |
| `is not added on this machine, so your organization's marketplace policy keeps its plugins off` | [添加市场](https://code.claude.com/docs/zh-CN/plugins/install.md#add-a-marketplace) |
| `A mod's http.fetch hook stopped this request` | [启用或关闭 mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#turn-mods-on-or-off) |
| `Subagent spawn denied by a plugin` / `Workflow agent spawn denied by a plugin` | [启用或关闭 mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#turn-mods-on-or-off) |
| `hook was skipped. "<mod>" runs first and sent the event on past it.` | 如果您在用户设置的 [`prependPlugins`](https://code.claude.com/docs/zh-CN/settings-reference#prependplugins) 中列出了引号中的 mod，请修改该 mod。否则，请询问您的管理员。 |
| `<file>: changed while it was read` | 如果这是 `claude plugin validate` 打印的，请重新运行它。否则，请重启会话。 |
| `installed mods are off for now` | [检查 mod 能否加载](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot.md#check-whether-mods-can-load) |
| `the hooks worker was lost with <mod>'s <event> hook in flight` | 修复所指名的 mod。关于其中一种原因，请参见 [`it crashed the hooks worker`](https://code.claude.com/docs/zh-CN/plugins/mods/troubleshoot#it-crashed-the-hooks-worker)。 |
| `dispatches in a row for fills by <mods>` | 修改所指名的 mod，使它们连续填充输入框的次数不超过八次。 |
| `changed a slash command's typed line` | [更改命令参数](https://code.claude.com/docs/zh-CN/plugins/mods/events.md#change-command-arguments) |
| `no prompt.submit in flight carries an attachment under that id` | 在 `e.attachments` 列出了您所传 `id` 的那个 `prompt.submit` hook 内部调用 `$.prompt.media`。在[适用于您构建版本的类型](https://code.claude.com/docs/zh-CN/plugins/mods/create.md#get-the-types-for-your-build)中查找 `$.prompt.media`。 |
| `Error: No such tool available: <tool name>` | [工具错误](#no-such-tool-available) |
| `Claude couldn't run /<name>. It runs only when you type it at the prompt.` | [控制谁来调用 skill](https://code.claude.com/docs/zh-CN/skills.md#control-who-invokes-a-skill) |
| `MCP server "<name>" connection closed before the tool call was answered` | [工具错误](#connection-closed-before-the-tool-call-was-answered) |
| `No file was sent: the first time that Claude Code sends a file to a connector` | [批准发送到连接器的文件](https://code.claude.com/docs/zh-CN/mcp.md#approve-files-sent-to-a-connector) |
| `No file was sent: an organization policy doesn't allow sending files to claude.ai connectors` / `Your organization's settings don't allow sending files to connectors` | [向连接器发送文件](https://code.claude.com/docs/zh-CN/mcp.md#send-files-to-a-connector) |
| `MCP server "<name>" is disabled — re-enable it via /mcp to use its tools` | [工具错误](#mcp-server-is-disabled) |
| `MCP server "<name>" has stopped. Call one of its tools or reconnect it.` | [退出或无法启动的 stdio 服务器](https://code.claude.com/docs/zh-CN/mcp.md#stdio-servers-that-exit-or-fail-to-start) |
| `Computer use is disabled by your organization's policy` / `Couldn't verify your organization's policy for computer use` / `Computer use is off because Claude Code couldn’t read your organization’s app list` | 如果消息指明了修复方法，请照做。有关 Team 和 Enterprise 的要求，请参见[计算机使用](https://code.claude.com/docs/zh-CN/computer-use.md)。 |
| `MCP server "<name>" tool "<tool>" timed out after <N>s. The server asked the user a question, and no answer came before the time limit.` | [工具错误](#mcp-tool-call-timed-out-with-the-servers-question-unanswered) |
| `The tool "<tool>" could not complete because it requires the user to open a URL` | [响应 MCP elicitation 请求](https://code.claude.com/docs/zh-CN/mcp.md#respond-to-mcp-elicitation-requests) |
| `The server's response is not a valid MCP response, so it was not read` | 重试之前，请检查该请求是否已执行。将此错误报告给 MCP 服务器的作者。 |
| `Permission prompt tool returned an invalid result` | [工具错误](#permission-prompt-tool-returned-an-invalid-result) |
| `would be spawned with zero tools — refusing` | [工具错误](#agent-would-be-spawned-with-zero-tools) |
| `File is covered by a Read deny rule in your permission settings` | [工具错误](#file-is-covered-by-a-read-deny-rule) |
| `Not run · permission denied` / `<N> actions not run · permission denied` | [管理权限](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions) |
| `needs approval before the command can run`，在 `claude -p` 运行中 | [自动批准工具](https://code.claude.com/docs/zh-CN/headless.md#auto-approve-tools) |
| `needs approval. The path is outside the working directories for this session` | 请参阅[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)。对于 `claude -p` 运行，另请参阅[自动批准工具](https://code.claude.com/docs/zh-CN/headless.md#auto-approve-tools)。 |
| `<path> is outside <dirs>; the permissions.blockWritesOutsideWorkingDirectories setting blocks writes outside the working directories` | [工具错误](#setting-blocks-writes-outside-the-working-directories) |
| `<path>: Writes outside the working directories are blocked (permissions.blockWritesOutsideWorkingDirectories)` | [工具错误](#setting-blocks-writes-outside-the-working-directories) |
| `Writes to Claude Code settings files are blocked while permissions.blockWritesOutsideWorkingDirectories is on` | [工具错误](#writes-to-claude-code-settings-files-are-blocked) |
| `This edit changes the frontmatter of a protected file`，在自动模式下 | 如果编辑持续失败，请自行编辑[受保护文件](https://code.claude.com/docs/zh-CN/permission-modes.md#protected-paths)的 frontmatter。 |
| `This call was refused: it, or a script it names, holds or reads the account's email address` | 请让 Claude 在不使用该地址的情况下重试。此拒绝并非安全边界 |
| `cannot contain null bytes (\0)` | [工具错误](#path-cannot-contain-null-bytes) |
| `Path contains null bytes` | [工具错误](#path-cannot-contain-null-bytes) |
| `CLAUDE_ENV_FILE (<path>) contains null bytes` | [持久化环境变量](https://code.claude.com/docs/zh-CN/hooks.md#persist-environment-variables) |
| `Environment variable <name> contains null bytes` | 从该变量的值中删除空字节，然后重新启动 Claude Code。 |
| `command contains the invisible character U+FEFF (byte order mark) or U+180E (Mongolian vowel separator), and was not run` | [工具错误](#command-contains-an-invisible-character) |
| `not run: a file here has the name of this option` | 按照消息中给出的修复方法重新运行该命令，例如用 `./*` 代替 `*`。 |
| `This command's variables and substitutions expand to more text than the permission check reads, so it was not run` | 请让 Claude 使用更少或更短的变量和替换。 |
| `it is too long to hand to PowerShell on Windows` / `on Windows, one this long runs only if it can be checked whole` | 请让 Claude 将较长的文本放入文件中，然后运行一个简短的命令。 |
| `This call was not run. Claude Code could not confirm that the shell is back in the directory`，自 v2.1.323 起 | [工具错误](#command-approved-before-a-restart-was-not-run) |
| `File is too large to read as an image (the limit is 128MB)` | [工具错误](#file-is-too-large-to-read-as-an-image) |
| `Cannot read this as an image: <path> is a pipe or a device` | [工具错误](#file-is-too-large-to-read-as-an-image) |
| `could not fully check your permission rules` | [任何模式都不会自动批准的操作](https://code.claude.com/docs/zh-CN/permission-modes.md#actions-no-mode-auto-approves) |
| `subagent_type is required: the general-purpose agent is not available in this session` | [工具错误](#subagent-type-is-required) |
| `agent() opts.model must be a string`，来自工作流 | [编辑已保存的脚本](https://code.claude.com/docs/zh-CN/workflows.md#edit-a-saved-script) |
| `Blocked: standalone sleep <N>` / `Blocked: sleep <N> followed by:`，或使用 `Start-Sleep` 的相同消息 | [Monitor 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#monitor-tool) |
| `Permission to use Monitor has been denied: it runs code as Bash does, and a rule denies Bash.` | [拒绝或提示 WebSocket 监视的 Bash 规则](https://code.claude.com/docs/zh-CN/tools-reference.md#bash-rules-that-deny-or-prompt-for-websocket-watches) |
| `Error: this write left the memory index at MEMORY.md at ..., over its ... read limit` | [工具错误](#memory-index-is-over-its-read-limit) |
| `Auto-memory’s MEMORY.md is over` / `Auto-memory’s MEMORY.md won’t load in full` | [自动记忆](https://code.claude.com/docs/zh-CN/memory.md#how-it-works) |
| `Working directory "<dir>" no longer exists, so this command was not run` | [命令之间保留的内容](https://code.claude.com/docs/zh-CN/tools-reference.md#what-persists-between-commands) |
| `the settings passed with --settings or the SDK's settings option configure the sandbox but failed validation` | [沙箱设置](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-settings) |
| `Sandbox is required but failed to initialize: <reason>` | [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#commands-refused-with-sandbox-is-required) |
| `too long for macOS, which limits their total size` / `one path in the sandbox's rules is longer than macOS accepts` | 按照消息中的修复方法操作，例如缩短路径列表或删除未使用的 git worktree。 |
| `Sandbox is required (sandbox.failIfUnavailable) and stopped being available in this session: <reason>` | [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#commands-refused-with-sandbox-is-required) |
| `its settings require a command sandbox, and none is available there`，在云端会话中 | 在消息中指明的 Linux 计算机上设置[沙箱前提条件](https://code.claude.com/docs/zh-CN/sandbox-setup.md#set-up-linux-and-wsl2)，然后在该计算机上重启 Claude Code。 |
| `does not let a cloud session write into a folder that Windows or PowerShell runs code from` | 请在消息中指明的计算机上自行进行此更改。 |
| `For AWS STS and IAM the sandbox signs only GetCallerIdentity` | 请参阅 [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#connection-blocked-by-network-allowlist)中此消息对应的行。 |
| `This command matches a sandbox exclusion but ran in the sandbox` | [`sandbox.excludedCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-excludedcommands) |
| `Sandbox prompt closed` | 让 Claude 再次尝试被阻止的操作。 |
| `Script execution timed out after 30000ms without yielding`，来自工作流 | 让 Claude 修复[脚本](https://code.claude.com/docs/zh-CN/workflows.md)中运行 30 秒却未 await 任何内容的部分。 |
| `could not apply the sandbox's protections to this session's worktree` | [沙箱设置](https://code.claude.com/docs/zh-CN/settings-reference.md#sandbox-settings) |
| `Cannot create worktree "<name>": git could write outside this repository` | [Claude Code 拒绝使用 worktree](https://code.claude.com/docs/zh-CN/worktrees.md#claude-code-refuses-to-use-a-worktree) |
| `Cannot enter worktree` / `Cannot enter an existing worktree` | [EnterWorktree 工具行为](https://code.claude.com/docs/zh-CN/tools-reference.md#enterworktree-tool-behavior) |
| `The session was not moved: <path> leads to another folder through a symlink` | [Claude Code 拒绝使用 worktree](https://code.claude.com/docs/zh-CN/worktrees.md#claude-code-refuses-to-use-a-worktree) |
| `No worktree was made or entered, because this session didn't start with the repository at <path>`，在自托管环境中 | 如果不使用 worktree 工作，请让 Claude `cd` 到该仓库。如果要在 worktree 中工作，请让 Claude 运行 `git worktree add`，然后 `cd` 到新的 worktree。 |
| `pkill: refusing to run` | [工具错误](#pkill-pattern-matches-the-claude-code-process) |
| `Sandbox settings can't be changed here` / `Sandbox settings are overridden by a higher-priority configuration` | [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#sandbox-settings-overridden) |
| `Nothing excluded.`，来自 `/sandbox exclude` | [`sandbox.excludedCommands`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-excludedcommands) |
| `GH_HOST names a host other than github.com` / `GH_REPO names a host other than github.com` | 请让 Claude 在 `gh api` 命令中传递 `--hostname <host>`，例如 `gh api --hostname ghe.example.com repos/my-org/my-repo/pulls`。对于 `GH_REPO`，还需让 Claude 将命令中的 `{owner}` 和 `{repo}` 替换为实际名称。 |
| `Failed to write to <name>'s inbox — nothing was sent` | [工具错误](#failed-to-write-to-a-teammate-inbox) |
| `Failed to write the plan approval request to the lead's inbox — plan not submitted` | [工具错误](#failed-to-write-to-a-teammate-inbox) |
| `Its agent definition was not restored: the folder its definition file came from is not trusted` | [工具错误](#teammate-agent-definition-not-restored) |
| `Only a teammate can approve a shutdown request` | [工具错误](#only-a-teammate-can-approve-a-shutdown-request) |
| `cannot be handed to a teammate intact` | [工具错误](#command-line-deny-rule-cannot-be-handed-to-a-teammate) |
| `Message too large for cross-session delivery` | [工具错误](#message-too-large-for-cross-session-delivery) |
| `Too many messages to this session just now` | [工具错误](#too-many-messages-to-this-session-just-now) |
| `Held a message from <sender>` / `Dropped the held message from <sender> without delivering it` | [控制传入消息](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#control-inbound-messages)；对于 `claude -p`，参见[非交互式会话](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#non-interactive-sessions) |
| `Refused a message from a session of another config directory` / `takes messages only from sessions that use its config directory` | [非交互式会话](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#non-interactive-sessions) |
| `Cross-session message was dropped at the recipient session's inbox` | [工具错误](#cross-session-message-dropped-at-the-inbox) |
| `Refusing to send: reply target is a symlink` / `Refusing to send: cannot vet reply target` | [工具错误](#refusing-to-send-a-cross-session-message) |
| `Refusing to read <path>: its symlink resolution changed after permission was checked (<reason>)` / `Refusing to search <path>: its symlink resolution changed after permission was checked` | [工具错误](#refusing-after-a-symlink-changed) |
| `Refusing to write <path>: its parent-directory symlink resolution changed after permission was checked` / `Refusing to write <path>: it is a symbolic link. Write to the link's target path instead` | [工具错误](#refusing-after-a-symlink-changed) |
| `Refusing to write through symlink: <path>` / `Refusing to write into symlinked directory: <path>` | [工具错误](#refusing-after-a-symlink-changed) |
| `Refusing to write <path>: where it leads on disk could not be determined` / `Refusing to read <path>: where it leads on disk could not be determined` | [工具错误](#refusing-after-a-symlink-changed) |
| `Cannot use '<path>': it is or leads to a device or process file` | 请为 Claude 提供一个不指向 `/proc` 或 `/dev` 的路径。 |
| `Refusing to search <path>: a path one of its Read deny rules is written through changed while the search was being prepared` / `Refusing to search <path>: it could not be opened` | [工具错误](#refusing-after-a-symlink-changed) |
| `not read: symlink to a likely secret`，出现在 `@` 提及之后 | 如果您希望 Claude 读取该符号链接所指向的文件，请为该文件添加一条 [`Read` 允许规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)，然后再次提及该符号链接。 |
| `not read: symlink is broken or leaves the project`，出现在 `@` 提及之后 | 如果符号链接已损坏，请修复它。否则，请让 Claude 读取它所指向的文件。 |
| `not read: too large`，出现在 `@` 提及之后 | 请让 Claude 通过路径读取该文件。 |
| `can't be verified and was not run` / `Claude can't use tools in its working folder` / `Claude couldn't use a tool in its working folder` | 如果问题持续出现，请在消息建议的位置启动新会话。 |
| `its permission check expired before it ran (too many concurrent file operations)` / `ripgrep was found only by name on PATH` | [工具错误](#refusing-after-a-symlink-changed) |
| `The search failed, so this is not a "no matches" result: matches may exist` | [工具错误](#the-search-failed) |
| `task output swap refused (tasks dir moved or linked)` | [工具错误](#task-output-swap-refused) |
| `Command killed: its output file was replaced or could no longer be verified` | [工具错误](#task-output-swap-refused) |
| `Disk full: this computer's volume holding <dir> (Claude Code's temporary directory) has <n> MB free` / `Nearly out of inodes: this computer's volume holding <dir>` | [工具错误](#disk-quota-or-temp-filesystem-is-full) |
| `Disk full: a test write beside this command's output file` / `Disk quota used up: a test write beside this command's output file` | [工具错误](#disk-quota-or-temp-filesystem-is-full) |
| `The command was not started: this computer's disk is full (ENOSPC)` / `the user's disk quota is used up (EDQUOT)` | [工具错误](#disk-quota-or-temp-filesystem-is-full) |
| `The sandbox could not create <dir>, a folder it must protect from the command, because the temp disk is full` | 释放临时磁盘上的空间或修复该磁盘，然后让 Claude 重新运行该命令。 |
| `EIO: the drive did not confirm that it stored the new content` | 检查驱动器是否有可用空间且工作正常，然后重新进行该更改。 |
| `Your disk quota is full on the filesystem with Claude Code's temp directory <dir> (EDQUOT)` / `The filesystem with Claude Code's temp directory <dir>, or your disk quota on it, is full (ENOSPC)` | [工具错误](#disk-quota-or-temp-filesystem-is-full) |
| `Command output was lost: the temp filesystem at <dir> is full` / `is out of inodes` | [工具错误](#disk-quota-or-temp-filesystem-is-full) |
| `File is not valid UTF-8` | [工具错误](#file-is-not-valid-utf-8) |
| `File has NUL bytes in its first 8 KB` / `File is UTF-16 big-endian (it starts FE FF), which these tools cannot write` | 请 Claude 使用能保留文件编码的 shell 命令进行更改。 |
| `File starts with the UTF-16LE byte-order mark (FF FE) but has an odd number of bytes` | 请 Claude 使用 shell 命令修复文件长度。 |
| `The existing file is too large to overwrite (1GB limit)` / `File is too large to edit` | 请 Claude 使用 shell 命令更改该文件。 |
| `git is not installed on this Mac. To install it, run xcode-select --install, then try again.` | [工具错误](#git-is-not-installed-on-this-mac) |
| `Refusing to apply edits to <path>: a hook is configured for file edits in this session` | [工具错误](#a-hook-is-configured-for-file-edits) |
| 在 VS Code 中接受 diff 后出现 `their editor did not confirm in time that it had saved their own changes to the file` | 在 VS Code 中保存该文件，然后请 Claude 重新进行编辑。 |
| `no longer leads where it did` / `Could not confirm that working directory "<cwd>" is the directory that this command was permission-checked in` | 请 Claude 重试。 |
| 来自 `PreToolUse` hook 的 `deferred this call, but` | [推迟工具调用以便稍后处理](https://code.claude.com/docs/zh-CN/hooks.md#defer-a-tool-call-for-later) |
| `Hook [<name>] exited with code <N>` / `Hook [<name>] ended without an exit code` | [输出中的 hook 错误](https://code.claude.com/docs/zh-CN/hooks-guide.md#hook-error-in-output) |
| `blocking because onFailure is "block"` | [hook 失败时阻止操作](https://code.claude.com/docs/zh-CN/hooks.md#block-the-action-when-a-hook-fails) |
| `in one call, so a Write could lose` | 请 Claude 在一次 Read 调用中读取整个文件，或改用 Edit。 |
| `the source file is not valid UTF-8 text` / `the source file is not valid UTF-16 text` | [工具错误](#the-source-file-is-not-valid-utf-8-text) |
| `the source file has the replacement character U+FFFD` | [工具错误](#the-source-file-is-not-valid-utf-8-text) |
| `Not published: that file is on a network share` | [工具错误](#not-published-that-file-is-on-a-network-share) |
| `Not published: Claude sent the same content again after a newer version of the artifact turned it away` / `Not published: Claude sent its changes again over the same file after a newer version of the artifact turned them away` | [工具错误](#not-published-a-newer-version-of-the-artifact-turned-it-away) |
| `Reading a local file from outside this session's connected folders, or through a link, needs the approval card` | [工具错误](#reading-a-local-file-from-outside-the-connected-folders) |
| `cannot read file_path (...) — the file could not be examined, and no one can answer the approval card` | [工具错误](#reading-a-local-file-from-outside-the-connected-folders) |
| `WebFetch cannot fetch localhost or other hostnames without a dot` | [工具错误](#webfetch-cannot-fetch-localhost) |
| `Claude Code is unable to fetch from ...` | [工具错误](#claude-code-is-unable-to-fetch-from-a-host) |
| `No data for <n>s. The site or this network isn't answering.` | 如果站点响应较慢，请将 [`CLAUDE_CODE_WEBFETCH_SILENCE_MS`](https://code.claude.com/docs/zh-CN/env-vars#variables) 环境变量设置为更长的时间（以毫秒为单位）。 |
| `The safety check for domain ... is rate-limited` | [工具错误](#webfetch-domain-safety-check-failed) |
| `The safety check for domain ... is temporarily rate-limited` | [工具错误](#webfetch-domain-safety-check-failed) |
| `Unable to verify if domain ... is safe to fetch` | [工具错误](#webfetch-domain-safety-check-failed) |
| `has closed, so this server no longer works` | [从独立版 Claude Design 迁移到 Claude](https://support.claude.com/en/articles/17440474-migrate-from-standalone-claude-design-to-claude) |
| `This design system moved to Claude` / `This design system is moving to Claude` | [从独立版 Claude Design 迁移到 Claude](https://support.claude.com/en/articles/17440474-migrate-from-standalone-claude-design-to-claude) |
| `MCP tool "<tool>" on server "<server>" needs a person's approval, which a hook's call can't ask for` | 该 [hook](https://code.claude.com/docs/zh-CN/hooks.md#mcp-tool-hook-fields) 未给出判定结果。请按照消息中的修复方法操作。 |
| `MCP tool "<tool>" on server "<server>" gave no answer that could be read` / `answered without its text` | [如何读取 MCP 工具 hook 的结果](https://code.claude.com/docs/zh-CN/hooks.md#how-the-tools-result-is-read) |
| `Can't open MCP settings while no terminal is attached to this background session` | [后台会话错误](#commands-refused-in-a-background-session) |
| `Can't open MCP settings in a background session` | [后台会话错误](#commands-refused-in-a-background-session) |
| `blocked because the path is spelled in a form that cannot be safely resolved` | [后台会话错误](#write-or-command-blocked-because-the-path-cannot-be-safely-resolved) |
| `blocked because the path is network-shaped` | [后台会话错误](#write-or-command-blocked-because-the-path-names-a-network-location) |
| `is isolated in the worktree <path>, but <reason>. Refusing to run` | [后台会话错误](#command-blocked-by-the-worktree-isolation-checks) |
| `too complex to verify that it stays inside the worktree` | [后台会话错误](#command-blocked-by-the-worktree-isolation-checks) |
| `This session has no saved transcript` | [后台会话错误](#this-session-has-no-saved-transcript) |
| `Can't move to the background. This session isn't fully saved to disk` | 运行 `/export` 以保留对话副本。修复[失败的会话记录写入](#transcript-writes-are-failing)。运行 `/compact` 以保存对话摘要，然后将会话移至后台。 |
| `Can't open — this session is running in another terminal` | [后台会话错误](#this-session-is-running-in-another-terminal) |
| `running in tmux pane <pane>` / `running in VS Code` / `running in the Claude Desktop app` | [后台会话错误](#this-session-is-running-in-another-terminal) |
| `running in a background agent`，在 Agent 视图中执行 `/resume` 之后 | 使用该[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#the-supervisor-process)，或将其停止后重试。 |
| `This conversation is already open in another running Claude session` | [后台会话错误](#this-session-is-running-in-another-terminal) |
| `This session's saved conversation is no longer on disk` | [后台会话错误](#this-sessions-saved-conversation-is-no-longer-on-disk) |
| `This forked session could not be started. Fork the conversation again to retry.` | [后台会话错误](#this-forked-session-could-not-be-started) |
| `Bypass permissions was requested at launch and ignored` | [后台会话中忽略了 Bypass permissions](https://code.claude.com/docs/zh-CN/permission-modes.md#bypass-permissions-ignored-in-a-background-session) |
| `kept <id> — its worktree is still at <path>` | 如果消息的下一行提到未推送的提交，请参阅 [后台会话错误](#worktree-has-commits-that-are-not-pushed-anywhere)，否则请参阅 [删除会话会移除哪些内容](https://code.claude.com/docs/zh-CN/agent-view.md#what-deleting-a-session-removes) |
| `kept <id> — <n> unpushed commits on <branch>` | [后台会话错误](#worktree-has-commits-that-are-not-pushed-anywhere) |
| `kept <id> — worktree has commits that are not pushed anywhere` | [后台会话错误](#worktree-has-commits-that-are-not-pushed-anywhere) |
| `Couldn't remove worktree` | [清理 worktree](https://code.claude.com/docs/zh-CN/worktrees.md#clean-up-worktrees) |
| `Worktree kept at` 并带有 `another Claude Code session (...) is running in it` | [清理 worktree](https://code.claude.com/docs/zh-CN/worktrees.md#clean-up-worktrees) |
| `is mounted in the worktree` / `has something mounted at` | 卸载挂载在 worktree 内的磁盘或文件夹，然后重试。 |
| `terminal host process died — press Enter to restart` / `This session's terminal host process died` | [后台会话错误](#terminal-host-process-died) |
| `Session isn't responding` / `Press enter again to restart this session — it isn't responding` | [后台会话错误](#session-isnt-responding) |
| `Session <id> was stopped while the respawn was in flight` | [后台会话错误](#session-was-stopped-while-the-respawn-was-in-flight) |
| `Can't /restart here. Exit and run claude respawn --all` | [从 shell 管理会话](https://code.claude.com/docs/zh-CN/agent-view.md#manage-sessions-from-the-shell) |
| `This session was running agent '<name>', which is no longer available` | [后台会话错误](#session-agent-no-longer-available) |
| `This session restarted <time> after its next /loop wakeup was due, so that wakeup will not fire` | [后台会话错误](#restarted-after-its-next-loop-wakeup-was-due) |
| `No LLM gateway: a gateway set in your shell isn't passed to a session opened from another folder` | [后台会话错误](#no-llm-gateway-opened-from-another-folder) |
| `No LLM gateway: opened from another folder · respawn from <folder>` | [后台会话错误](#no-llm-gateway-opened-from-another-folder) |
| `the background service doesn't have this session's API key, token or workload identity` / `this background session can't use its API key, token or workload identity here` | [从 shell 管理会话](https://code.claude.com/docs/zh-CN/agent-view.md#manage-sessions-from-the-shell) |
| `This session was started with <sign-in>, and this run would send its history using` | [`--allow-account-switch` 标志](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) |
| `Nothing was sent: this session can't continue on your current sign-in` | [登录 Claude Code](https://code.claude.com/docs/zh-CN/authentication.md#log-in-to-claude-code) |
| `Nothing was sent: this session's profile isn't here` / `crashed and not restarted, because a restart could change its profile` | [Anthropic 配置档案](https://code.claude.com/docs/zh-CN/authentication.md#anthropic-profiles-and-federation-credentials) |
| `this session was saved by an older version, which didn't keep its sign-in` / `the background service that is running is an older version, which can't keep this session's profile` | [状态的存储位置](https://code.claude.com/docs/zh-CN/agent-view.md#where-state-is-stored) |
| `CLAUDE_CODE_OAUTH_TOKEN wouldn't reach a background session` | [身份验证优先级](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence) |
| `CLAUDE_CODE_PROCESS_WRAPPER: launcher ...` | [后台会话错误](#claude_code_process_wrapper-launcher-errors) |
| `EUNKNOWN: unknown error, uv_spawn` | [后台会话错误](#eunknown-when-starting-a-background-session) |
| `lacks this shell's LLM gateway` / `doesn't see the LLM gateway that your shell sets` / `can't say whether it would keep your shell's LLM gateway` | 按照消息中指明的步骤操作。 |
| `EACCES: permission denied, posix_spawn` | [后台会话错误](#eacces-when-starting-a-background-session) |
| `exited before it became reachable` | [后台会话错误](#background-service-exited-before-it-became-reachable) |
| `Couldn't start a background session (working directory no longer exists or is not accessible: ...)` | [后台会话错误](#working-directory-no-longer-exists-when-starting-a-background-session) |
| `Workspace not trusted.`，在启动或重新启动后台会话时出现 | [后台会话错误](#workspace-not-trusted-when-dispatching-a-background-session) |
| `Claude Code is being updated by npm on this machine (still not runnable after 2 min, ...)` | [后台会话错误](#eacces-when-starting-a-background-session) |
| ``Couldn't start the session. Run `claude daemon stop --any` `` | [从 shell 管理会话](https://code.claude.com/docs/zh-CN/agent-view.md#manage-sessions-from-the-shell) |
| `daemon binary was deleted (upgrade in progress)` | [从 shell 管理会话](https://code.claude.com/docs/zh-CN/agent-view.md#manage-sessions-from-the-shell) |
| `Claude Code process exited with code N` | [包装器和 IDE 错误](#claude-code-process-exited-with-code-n) |
| `This session’s branch or tag couldn’t be found`，出现在自托管环境中 | [自托管环境故障排除](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#no-longer-exists-on-the-remote) |
| `The runner doesn't allow a setting in` / `The runner can't read`，出现在自托管环境中 | 请参阅 [`--confine-repo-settings` 标志](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference#runner-cli-flags)和[提交到仓库的权限规则](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#repository-committed-permission-rules)。 |
| `requires git >= 2.32, and its version could not be read` / ``git is there, but `git --version` failed``，出现在自托管运行器的日志中 | 按照消息中的修复方法操作。 |
| `This session’s repository couldn’t be prepared` / `Claude Code couldn’t start in this self-hosted environment` | [自托管环境故障排除](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#troubleshooting) |
| `This runner couldn’t reach bitbucket.org over SSH` / `could not reach bitbucket.org over SSH`，出现在自托管环境中 | 按照运行器日志中的 SSH 配置步骤操作，或请管理该运行器的团队按这些步骤操作。 |
| `This folder is not trusted, so`，出现在自托管运行器的日志中 | [`--trust-workspace` 标志](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference#runner-cli-flags)、[MCP 服务器](https://code.claude.com/docs/zh-CN/self-hosted-environments-configuration.md#mcp-servers) |
| `Not using the self-hosted runner's model access` | [`allowNestedModelAccessUnderForceLogin` 设置](https://code.claude.com/docs/zh-CN/settings-reference#allownestedmodelaccessunderforcelogin)、[`--nested-model-access` 标志](https://code.claude.com/docs/zh-CN/self-hosted-environments-reference#runner-cli-flags) |
| `Subprocess initialization did not complete within 60000ms` | [包装器和 IDE 错误](#subprocess-initialization-did-not-complete-within-60000ms) |
| `Claude Code didn’t finish starting in time` / `Claude Code did not finish starting` | [包装器和 IDE 错误](#subprocess-initialization-did-not-complete-within-60000ms) |
| `The connection to Claude Code ended. Your message may not have been processed` / `The connection to Claude Code ended before this message completed` | [包装器和 IDE 错误](#the-connection-to-claude-code-ended-before-this-message-completed) |
| `Dictation error: The speech service refused the connection` / `Dictation error: The connection to the speech service was lost` / `Dictation error: Couldn’t connect to the speech service`（在 VS Code 中） | 从命令面板运行 **Claude Code: Show Logs**，然后搜索 `Speech-to-text`。 |
| `The last request was refused`（在 VS Code 登录屏幕上） | 选择 **Cancel**，然后在此表中查找该对话的错误。 |
| `Plan not copied: The new session starts without a plan file.`（在 VS Code 中） | 如果需要该计划，请让 Claude 在新会话中重新编写。 |
| VS Code 中的 `Cloud sessions are unavailable while CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC is set` | 在 [claude.ai/code](https://claude.ai/code) 打开您的云端会话。 |
| `Voice dictation is turned off by your organization`，出现在 VS Code 中 | 请询问您的管理员，您的组织是否可以使用语音听写。 |
| `A message is still queued` / `A /clear is still queued`（在 VS Code 中回退代码时） | 停止 Claude，然后按照消息的其余部分操作。 |
| `Diffs didn’t load` / `Couldn’t load the diff view or code colors`，在 VS Code 中 | 点击某个 diff 重试，或重新加载窗口。 |
| `Settings file is empty, and another program may still be writing it: <path>`（在 VS Code 中） | 请在一分钟后重试。如果该消息反复出现，请在文件中写入 `{}`。 |
| `Session was interrupted`（在 Desktop 应用的 SSH 会话中） | [会话中的错误卡片](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#ssh-session-stops-or-fails-to-start) |
| `Claude Code on <host> stopped when its sign-in ended` / `Claude Code on <host> stopped when its sign-in expired`（在 Desktop 应用的 SSH 会话中） | [您离开期间任务已停止](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#limits-while-desktop-is-disconnected) |
| `<host> doesn’t have this conversation` / `<host> doesn’t have this conversation right now`（在 Desktop 应用的 SSH 会话中） | [会话中的错误卡片](https://code.claude.com/docs/zh-CN/desktop-ssh-troubleshooting.md#ssh-session-stops-or-fails-to-start) |
| `Claude no longer has the earlier messages`（在 Desktop 应用的 SSH 会话中） | 选择 **Start fresh**，或发送下一条消息，这会重新开始。 |
| `Couldn’t remove <folder>, so Claude still has access to it`（在 Desktop 应用中） | 如果消息中没有给出操作步骤，请参阅[在会话中添加或移除文件夹](https://code.claude.com/docs/zh-CN/desktop.md#add-folders-to-a-session)。 |
| `Couldn’t create a worktree on <host>`（在 Desktop 应用的 SSH 会话中） | 查看卡片详情以了解原因，然后选择 **Try again** 或发送一条消息。 |
| `Couldn’t start Claude Code on the remote host` / `Claude Code is missing on the remote host`（在 Desktop 应用的 SSH 会话中） | 选择 **Try again**，或再次发送您的消息，以在远程机器上重新安装 Claude Code。 |
| `Could not locate the Claude CLI on PATH` | [包装器和 IDE 错误](#could-not-locate-the-claude-cli-on-path) |
| `Claude Code could not be started from <command>: it is the <system> build, and this computer needs the <build> build` | 如果您设置了 [`claudeCode.claudeProcessWrapper`](https://code.claude.com/docs/zh-CN/vs-code-settings#extension-settings)，请将其指向为 `<build>` 构建的程序。否则，请安装适用于 `<build>` 的 VS Code 扩展包。 |
| `The Claude Code program for this computer, the <build> build, could not be found` / `Claude Code couldn’t start. The program for this computer, the <build> build, couldn’t be found` | [包装器和 IDE 错误](#the-claude-code-program-for-this-computer-could-not-be-found) |
| `Claude Code could not be started from <command> (permission denied)` | [包装器和 IDE 错误](#wrapper-and-ide-errors) |
| `Couldn't save your change to session groups` | [将会话整理到分组中](https://code.claude.com/docs/zh-CN/vs-code.md#organize-sessions-into-groups) |
| `Restored the code, but skipped N files` | [Rewind 警告和错误](#restored-the-code-but-skipped-files) |
| `No files were restored: N files failed (backup missing, or the file could not be updated)` | [Rewind 警告和错误](#no-files-were-restored) |
| `Couldn't restore N files: the backup is missing or the file can't be written` | 将失败的文件设为可写，然后从版本控制中恢复它们。 |
| `Kept N files created since then, because a restore failed` | 如果您不需要 Claude 在该检查点之后创建的文件，请将其删除。 |
| `The file backups are still being copied. Nothing was changed. Try again in a moment.` | 在 [`/rewind`](https://code.claude.com/docs/zh-CN/checkpointing) 中再次选择同一个点。如果您在 [`/branch`](https://code.claude.com/docs/zh-CN/sessions#branch-a-session) 之后不久恢复代码，Claude Code 可能仍在将文件备份复制到新会话。 |
| `Transcript writes are failing (...)` | [会话保存警告](#transcript-writes-are-failing) |
| `Transcript saving is off — CLAUDE_CODE_SKIP_PROMPT_HISTORY is set` | [会话保存警告](#transcript-saving-is-off-skip-prompt-history) |
| `Can't save this conversation` / `Can't save conversation to <folder>` | 如需保留对话副本，请在退出前运行 [`/export`](https://code.claude.com/docs/zh-CN/commands#all-commands)。如果消息中显示的文件夹路径被某个文件或损坏的符号链接占用，请移走该文件或修复该符号链接。 |
| `Transcript saving is off — inherited CLAUDE_CODE_CHILD_SESSION marker` | [会话保存警告](#transcript-saving-is-off-child-session-marker) |
| `Claude Code's fullscreen renderer didn't finish starting last time on this machine` / `Claude Code's fullscreen renderer has repeatedly failed to start on this machine` | [全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md#fullscreen-renderer-didnt-finish-starting) |
| `Claude Code exited after an unrecoverable interface error (...)` | [配置警告](#exited-after-an-unrecoverable-interface-error) |
| `Agent descriptions are over the 15.0k-token limit` | [配置警告](#agent-descriptions-are-over-the-15000-token-limit) |
| `agent descriptions are too long` | [配置警告](#agent-descriptions-are-over-the-15000-token-limit) |
| `declares type "claudeai-proxy", which only claude.ai connectors use` | 从您的 MCP 配置中删除该条目。请参阅[使用来自 claude.ai 的 MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)。 |
| `Debug log not written to <path>` | 按照消息中的修复方法操作，例如使用不同的 `--debug-file` 路径重新启动。 |
| `hook needs quotes around a path with a space` | [配置警告](#hook-needs-quotes-around-a-path-with-a-space) |
| `Instruction file not loaded` | [配置警告](#instruction-file-not-loaded) |
| `~/.claude/CLAUDE.md and ~/.claude/rules no longer load here because CLAUDE_CONFIG_DIR is set` / `~/.claude/CLAUDE.md no longer loads` | 在您的 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars#variables) 目录中的 `CLAUDE.md` 文件里添加 `@~/.claude/CLAUDE.md`，并将该目录的 `rules` 文件夹设为指向 `~/.claude/rules` 的符号链接，以保留您的规则。 |
| `CLAUDE_CONFIG_DIR needs a full path` | [在设置文件中设置变量](https://code.claude.com/docs/zh-CN/env-vars.md#in-settings-files) |
| `Not loaded: rename <path>, then restart — its name uses "<name>", a name reserved for the skills synced from your claude.ai account` | [配置警告](#a-skill-command-or-workflow-wasnt-loaded-because-its-name-is-reserved) |
| `N skill or command names refused: run with --debug to see which ([names]), rename, then restart` | [配置警告](#skill-or-command-name-refused) |
| `Ignoring N permissions.allow entries from ... this workspace has not been trusted` | [配置警告](#workspace-has-not-been-trusted) |
| `set your own sign-in in your shell or ~/.claude/settings.json` | [Claude Code 在 `env` 中忽略的变量](https://code.claude.com/docs/zh-CN/settings-reference#variables-claude-code-ignores-in-env) |
| `Two Claude Code config files exist: this run uses <path>, not <path>` | [配置警告](#two-claude-code-config-files-exist) |
| `a settings change wasn't saved` / `couldn't turn on <plugin>` | 将 `~/.claude/settings.json` 和项目的 `.claude/settings.local.json` 设为可写，然后再次进行更改。如果该文件由其他工具生成，请参阅[更改在新会话中丢失](https://code.claude.com/docs/zh-CN/settings.md#a-change-you-made-in-claude-code-is-lost-in-new-sessions)。如果某个文件无效，请参阅[修复损坏的设置文件](https://code.claude.com/docs/zh-CN/settings.md#fix-a-broken-settings-file)。 |
| `Turned off <rule> for now, but couldn't delete it from the settings file` | 从列出该规则的[设置文件](https://code.claude.com/docs/zh-CN/settings.md#edit-a-settings-file)中删除该规则。 |
| `Make this change again later: <path> could not be updated, so it applies to this session only` | [配置警告](#make-this-change-again-later) |
| `is a network path, which cannot be added as a working directory` | [配置警告](#working-directory-is-a-network-path) |
| `Remote managed settings failed to load (<cause>)` | [配置警告](#remote-managed-settings-failed-to-load) |
| `Your organization requires remote managed settings to load, but they could not be loaded` | [强制执行故障关闭式启动](https://code.claude.com/docs/zh-CN/server-managed-settings.md#enforce-fail-closed-startup) |
| `Settings from another organization were refused` | 按照消息中的修复方法操作。 |
| `Remote managed settings are still loading` | [配置警告](#remote-managed-settings-failed-to-load) |
| `Remote managed settings did not load` | [配置警告](#remote-managed-settings-failed-to-load) |
| `Claude Code couldn't load your organization's settings` / `Claude Code couldn't reach Anthropic to load your organization's settings` / `requires them before a session can start` | [配置警告](#couldnt-load-your-organizations-settings) |
| `Claude Code does not use ALL_PROXY to load your organization's settings` | [获取和缓存行为](https://code.claude.com/docs/zh-CN/server-managed-settings.md#fetch-and-caching-behavior) |
| `Claude Code can't start this session yet` | [配置警告](#couldnt-load-your-organizations-settings) |
| `Your Claude session has expired. Sign in again to continue (claude auth login).` | [配置警告](#couldnt-load-your-organizations-settings) |
| `Couldn't load settings from Cloud gateway <url>` | [强制执行失败关闭式启动](https://code.claude.com/docs/zh-CN/server-managed-settings.md#enforce-fail-closed-startup) |
| `Managed settings were not approved; exiting without applying them.` | [配置警告](#managed-settings-were-not-approved) |
| `Your organization's managed settings need your approval, which couldn't be asked for here.` | [配置警告](#managed-settings-need-your-approval) |
| `Your organization may apply global configuration to Claude Code` | [安全批准对话框](https://code.claude.com/docs/zh-CN/server-managed-settings.md#security-approval-dialogs) |
| `Claude Code can't start: your organization's managed settings block the default model` / `Claude Code can't start: your organization allows only the models listed in "availableModels"` | [配置警告](#managed-settings-block-the-default-model) |
| `Your organization's managed settings allow Claude Code to use: <providers>` | [配置警告](#managed-settings-dont-allow-this-api-provider) |
| `Your organization's managed settings allow Claude Code to use no API provider at all` | [配置警告](#managed-settings-dont-allow-this-api-provider) |
| `Your organization's managed settings (allowedProviders) leave no sign-in you can use here` | [`allowedProviders`](https://code.claude.com/docs/zh-CN/settings-reference#allowedproviders) |
| `MCP server <name> is blocked by enterprise managed policy` | [配置警告](#mcp-server-is-blocked-by-enterprise-managed-policy) |
| `blocked by an unexpected stop earlier in this session (reconnect via /mcp)` | [退出或无法启动的 Stdio 服务器](https://code.claude.com/docs/zh-CN/mcp.md#stdio-servers-that-exit-or-fail-to-start) |
| `"<name>" is a reserved MCP server name and was not loaded` | [配置警告](#mcp-server-name-is-reserved) |
| `Server "<name>" isn't used: anyone on this machine may have written <file>` | 按照消息中的修复方法操作。 |
| `Managed MCP server "<name>" was ignored` / `Managed MCP server was ignored` | [托管服务器条目可以包含的内容](https://code.claude.com/docs/zh-CN/managed-mcp.md#what-an-entry-can-contain) |
| `Managed settings document could not be parsed as a JSON object; none of its settings are in effect. Fix or remove it.` | [配置警告](#managed-settings-document-could-not-be-parsed) |
| `Your organization's policy could not be read, so this session cannot run a turn.` | 将该错误发送给您的管理员。 |
| `Managed settings drop-in directory could not be read` | [配置警告](#managed-settings-document-could-not-be-parsed) |
| `Unable to read managed policy settings` | [配置警告](#unable-to-read-managed-policy-settings) |
| `Managed settings contain invalid entries, including PreToolUse/PermissionRequest hooks that are NOT loaded; fix or remove each entry:` | [配置警告](#managed-settings-hooks-not-loaded) |
| `Not a Boolean, but it can still turn off hooks and block command-sourced plugins` / `sent a non-Boolean disableAllHooks` | 请让启动 Claude Code 的应用的开发者将 `disableAllHooks` 以不带引号的 `true` 或 `false` 形式发送。 |
| 在 `-p` 运行中出现 `did not load, so nothing in them is in effect` / `These settings entries were skipped` | [`-p` 运行中的损坏设置](https://code.claude.com/docs/zh-CN/settings#broken-settings-in-a-p-run) |
| `Your organization's <event> hook (<name>) failed, so the session continued without it` | [在 hook 失败时阻止操作](https://code.claude.com/docs/zh-CN/hooks.md#block-the-action-when-a-hook-fails) |
| `otelHeadersHelper failed; telemetry is not being exported. See /status: ...` | [配置警告](#otelheadershelper-failed) |
| `apply_flag_settings: nothing in this request was applied and earlier settings stay in force. Fix or remove these invalid settings and send it again` | [`applyFlagSettings()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#applyflagsettings) |
| `Invalid JSON provided to --settings` / `Invalid JSON provided to the settings option` | [`--settings` 标志](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)或 [`settings` 选项](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#options) |
| `"crossSessionInbound" must be one of "accept", "hold", "refuse"` | [配置警告](#crosssessioninbound-must-be-one-of-accept-hold-refuse) |
| `"teammateMode" must be one of "auto", "tmux", "iterm2", "in-process"` | [`teammateMode`](https://code.claude.com/docs/zh-CN/settings-reference#teammatemode) |
| `The approved plan was saved to <path>, which this session uses from now on` / `The approved plan could not be saved to <path>` | [`plansDirectory`](https://code.claude.com/docs/zh-CN/settings-reference#plansdirectory) |
| `API Error: ANTHROPIC_FOUNDRY_RESOURCE must be a Foundry resource name` | [配置警告](#anthropic-foundry-resource-must-be-a-foundry-resource-name) |
| `... isn't a valid region name · using ... instead` | [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#3-configure-claude-code) 或 [Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#4-configure-claude-code) 的区域变量 |
| `AWS region ... can't run ...` | [在 Amazon Bedrock 上固定模型版本](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#4-pin-model-versions) |
| `AWS region ... can't use ANTHROPIC_BEDROCK_REGION_PREFIX=...` | [跨区域推理配置文件前缀](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#cross-region-inference-profile-prefixes) |
| `No Vertex region is set for ...` | [Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#4-configure-claude-code) 的区域变量 |
| `headersHelper not run — this workspace has no persisted trust` | [配置警告](#headershelper-not-run) |
| `Invalid permission rule "..." was skipped: Malformed Tool(content) rule` | [配置警告](#malformed-tool-content-rule) |
| `matches no tool · check for typos` / `matches no known tool — check for typos` | [配置警告](#matches-no-tool) |
| `Parentheses in an MCP rule work only in deny and ask rules on one tool` | [匹配 MCP 工具上的参数](https://code.claude.com/docs/zh-CN/permissions.md#match-a-parameter-on-an-mcp-tool) |
| `lets <tool> run without asking only in the working directories` / `adds nothing to <tool>'s default` | [允许在工作目录之外使用文件工具](https://code.claude.com/docs/zh-CN/permissions.md#allow-a-file-tool-outside-the-working-directories) |
| `The parentheses need a parameter and a value` / `reads <letter> as a parameter name, not a drive` | 按照消息中的修复方法操作。 |
| `... is not matched by file permission checks` | [配置警告](#is-not-matched-by-file-permission-checks) |
| `Write(<path>) never matches · use Edit(<path>)` / `Glob(<path>) never matches · use Read(<path>)` | [配置警告](#is-not-matched-by-file-permission-checks) |
| `... has a * in a variable's value` / `allows any command at the * in its value · use an exact value` | [通配符模式](https://code.claude.com/docs/zh-CN/permissions.md#wildcard-patterns) |
| `... has a wildcard before the rest of the command` | [配置警告](#has-a-wildcard-before-the-rest-of-the-command) |
| `allows any option at its * · use an exact value` | [配置警告](#has-a-wildcard-before-the-rest-of-the-command) |
| `Denying Bash also turns off the PowerShell tool, so Claude has neither` | [配置警告](#denying-bash-also-turns-off-the-powershell-tool) |
| `defaultMode ignored · CLAUDE_CODE_SUBPROCESS_ENV_SCRUB set` / `permissions.defaultMode doesn't apply while CLAUDE_CODE_SUBPROCESS_ENV_SCRUB is set` | [管理权限](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions) |
| `CLAUDE_CODE_DISABLE_1M_CONTEXT is set, but the 200K limit isn't enforced` | [配置警告](#the-200k-limit-isnt-enforced) |
| `[1m] is in ... but not in ... · context is 200k tokens where it's missing` | [为第三方部署固定模型](https://code.claude.com/docs/zh-CN/model-config.md#pin-models-for-third-party-deployments)中的 `[1m]` 后缀 |
| `CLAUDE_CODE_AUTO_COMPACT_WINDOW="<value>" reads as <N> tokens, so Claude Code treats it as the 100k minimum` | [`CLAUDE_CODE_AUTO_COMPACT_WINDOW` 的值和警告](https://code.claude.com/docs/zh-CN/model-config#claude_code_auto_compact_window-values) |
| `CLAUDE_CODE_AUTO_COMPACT_WINDOW="<value>" isn't a usable size, so Claude Code ignores it` | [`CLAUDE_CODE_AUTO_COMPACT_WINDOW` 的值和警告](https://code.claude.com/docs/zh-CN/model-config#claude_code_auto_compact_window-values) |
| `Model "<model>" isn't recognized · context assumed to be <N> tokens` / `Claude Code doesn't recognize the model "<model>", so it assumes a context window of <N> tokens` | [为网关或自定义模型 ID 更正窗口](https://code.claude.com/docs/zh-CN/model-config.md#correct-the-window-for-a-gateway-or-custom-model-id) |
| `Model "<model>" isn't recognized · did you mean "<suggestion>"?` / `Claude Code doesn't recognize the model "<model>". Did you mean "<suggestion>"?` | [修正拼写错误的模型名称](https://code.claude.com/docs/zh-CN/model-config.md#fix-a-mistyped-model-name) |
| `this model isn't recognized` / `CLAUDE_CODE_AUTO_COMPACT_WINDOW isn't used as set` | [配置警告](#configuration-warnings) |
| `[claude-code:unrecognized_model]` | [配置警告](#unrecognized-model-id-on-a-request) |
| `is ignored — managed settings set allowManagedReadPathsOnly` / `is ignored — managed settings set allowManagedDomainsOnly` | [配置警告](#sandbox-allow-entries-are-ignored-under-a-managed-lock) |
| `sandbox deny path on another computer is not enforced` / `Sandbox deny paths on another computer are not enforced` | 从您的项目文件夹运行 `claude doctor`，列出这些路径并查看如何阻止它们 |
| `Sandbox mask files left behind at write-deny paths` | [配置警告](#stale-sandbox-mask-files-left-by-a-killed-session) |
| `Stale sandbox mask files left by a killed session` | [配置警告](#stale-sandbox-mask-files-left-by-a-killed-session) |
| `Ubuntu's AppArmor restriction on user namespaces stops bubblewrap here` | [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#apparmor-restriction-stops-bubblewrap) |
| `bwrap: setting up uid map: Permission denied` / `bwrap: loopback: Failed RTM_NEWADDR: Operation not permitted` | [Bash 沙箱隔离故障排除](https://code.claude.com/docs/zh-CN/sandbox-troubleshooting.md#bwrap-uid-map-permission-denied) |
| 响应质量似乎比平时低 | [响应质量](#responses-seem-lower-quality-than-usual) |

## 自动重试

Claude Code 在显示错误之前，会以指数退避方式重试瞬时故障最多 10 次。它并不总是重试在 Claude 响应过程中途出现的故障。当您看到本页面上的错误之一时，Claude Code 已经对该故障进行了适用的重试。

Claude Code 重试这些故障：

* 在 Claude 响应开始流式传输之前到达的服务器错误、过载响应和请求超时。
* 在 Claude 完成思考之后、但在开始任何文本或工具调用之前到达的服务器错误或过载响应。Claude Code 会在该点重试服务器错误最多两次。在 v2.1.284 之前，Claude Code 会在该点以该错误结束轮次。
* 连接断开。当连接在请求过程中途断开，且 Claude 尚未完成其响应的任何部分（包括其思考过程）时，Claude Code 会使用相同的退避重新发送请求，轮次继续进行，即使某些文本已经开始流式传输。当连接在 Claude 完成思考之后但在开始任何文本或工具调用之前断开时，Claude Code 改为快速连续重新发送请求最多两次，如果连接在该点继续断开，则以 `Connection lost before a response was produced` 结束轮次。
* 因计算机进入睡眠而断开的连接，重试的时间点与连接断开时相同。一旦重试标签指明具体原因，它会显示为 `Connection lost while your computer was asleep`。如果轮次在 Claude 完成思考之后、但在任何文本或工具调用之前结束，消息会显示为 `Your computer went to sleep before a response was produced`。
* 停滞的响应流，当响应头已到达但 Claude 响应的任何部分都未到达，或当 Claude 完成思考但尚未开始任何文本或工具调用时：Claude Code 中止停滞连接，并最多再以流式方式发送一次请求。如果响应在 Claude 完成思考之后但在任何文本或工具调用之前第二次停滞，Claude Code 以 `The response stalled before a response was produced` 结束轮次。
* API 从未以响应头回答的流式请求，前提是该连接上[首字节截止时间生效](https://code.claude.com/docs/zh-CN/network-config.md#streaming-idle-watchdogs)。到达截止时间时，Claude Code 会中止该请求，并在重试预算内重新发送。如果重新发送的请求也触发了截止时间，轮次将以 [No response from API](#no-response-from-api) 结束。当您设置 `CLAUDE_CODE_RETRY_WATCHDOG` 时，Claude Code 会改为在预算内持续重新发送。
* 在 Claude 完成思考或开始任何文本或工具调用之前，被 API 输出内容过滤器拦截的流式响应。Claude Code 会在重试预算内重新发送一次请求，如果过滤器也拦截了第二次响应，则显示 [Output blocked by content filtering policy](#output-blocked-by-content-filtering-policy)。
* 临时 429 节流，但不是网关的支出限制 `429`，这不是节流；请参阅 [Spend limit reached](#spend-limit-reached)。
  * 当您使用 claude.ai 订阅登录时，这包括不携带您套餐配额头的 429 节流。在 v2.1.199 之前，Claude Code 仅对 API 密钥和企业登录重试这些节流。
* 因为输入加上 `max_tokens` 超过上下文限制而被拒绝的请求。以相同方式重新发送它会以相同方式失败，所以 Claude Code 使用减少的 `max_tokens` 重试，并在两种情况下停止重试并改为压缩：
  * 当没有减少可以适应时，例如当对话本身几乎填满上下文窗口时。
  * 当重试无法进一步缩小 `max_tokens` 时。在 v2.1.218 之前，Claude Code 可以重新发送仍然不适应的减少请求，例如当扩展思考预算超过剩余上下文时，直到重试预算用尽。
* 声称 Claude 正在调用工具但不包含任何工具调用的响应。Claude Code 会通过要求 Claude 提供该工具调用来重试，最多两次。如果两次重试都以同样的方式失败，您会看到 `The model's tool call could not be parsed (retry also failed).`，并且轮次结束。要再次尝试，请发送另一条消息。在 v2.1.307 之前，Claude Code 会在结束轮次之前重试一次。
* [Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 上过期或缺失的 Google Cloud 凭据，或在您的机器上加载失败的 AWS 凭据。Claude Code 丢弃其缓存的凭据并重试最多两次，然后报告错误以便您可以立即重新身份验证，如 [Could not load AWS or Google Cloud credentials](#could-not-load-aws-or-google-cloud-credentials) 下所述。在 v2.1.228 之前，Claude Code 通过完整重试预算重试失败的 Google Cloud 凭据，然后显示错误。
* 来自 Anthropic API 的 `401` 或 `403`，直接或通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)，而 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 脚本提供凭据。Claude Code 重新运行脚本并使用其新输出重试，在完整重试预算内。当脚本本身在重新运行时失败时，Claude Code 改为显示 [Your apiKeyHelper script is failing](#your-apikeyhelper-script-is-failing)。

在 v2.1.227 之前，`Connection lost before a response was produced` 显示为 `Connection closed while thinking, before producing a response`，`The response stalled before a response was produced` 显示为 `Response stalled while thinking, before producing a response`。

Claude Code 不重试这些故障：

* 大多数 TLS 证书验证失败，例如 TLS 检查代理、缺少 `NODE_EXTRA_CA_CERTS` 证书包或证书过期。Claude Code 会在第一次尝试时报告该错误，以便您立即修复证书设置；请参阅 [SSL 证书错误](#ssl-certificate-errors)。Claude Code 仍会重试瞬时 TLS 状况，例如握手超时。在 v2.1.199 之前，Claude Code 会在用尽全部重试次数后才显示证书失败错误。
* 服务器错误、断开连接或停滞流在 Claude 完成文本块或工具调用之后到达，或在完成思考之后开始一个但在完成响应之前。Claude Code 不重新运行请求，因为这可能会执行相同的工具调用两次。它保留 Claude 完成的内容，运行 Claude 完成的任何工具调用，并从其结果继续轮次。对于您在交互式会话和非交互式会话中看到的内容，请阅读 [The response above may be incomplete](#the-response-above-may-be-incomplete)。在 v2.1.199 之前，当服务器错误在流中途到达时，Claude Code 丢弃部分输出并将整个轮次报告为错误。
* 在 Claude 完成响应之后出现的服务器错误、断开连接或停滞流。Claude Code 保留完整响应并正常结束轮次。
* [Amazon Bedrock 流式响应具有意外的 content-type](#bedrock-streaming-response-has-an-unexpected-content-type)，因为重写响应的网关或代理会以相同方式重写重试。需要 Claude Code v2.1.208 或更高版本。
* 失败的流式请求的非流式重试获得成功状态但 [body 中没有 Claude API 消息](#api-returned-an-empty-or-malformed-response)。Claude Code 以该错误结束轮次。
* 您的组织的策略检查拒绝的请求，其表现为携带拒绝消息的 `API Error:` 行。您的组织管理员使用 [Inference hooks](https://platform.claude.com/docs/en/manage-claude/inference-hooks)（Claude Enterprise 功能）设置检查，消息以他们配置的说明结尾，或默认告诉您联系他们。Claude Code 不会将拒绝的请求重新发送到相同模型或 [备用模型](https://code.claude.com/docs/zh-CN/model-config.md#fallback-model-chains)，因为拒绝涉及请求的内容而不是模型。在 v2.1.239 之前，Claude Code 可以重新发送拒绝的请求，不流式传输或在配置的备用模型上，然后向您显示拒绝。

### Claude Code 重试或等待时您看到的内容

重试期间，加载指示器会在错误标签之后显示 `retrying in Ns · attempt x/y` 倒计时。当网络断开或您达到套餐的用量限制时，标签会立即指明原因。对于大多数其他错误，标签显示为 `API error`，并从第三次尝试起指明原因；当 `CLAUDE_CODE_MAX_RETRIES` 允许的次数少于三次时，则从最后一次尝试起指明原因。

从 v2.1.198 开始，通常的加载指示器提示在重试期间被抑制。一旦错误原因被揭示，如果故障是 529 过载，倒计时下方的行也指明了检查服务状态的位置：Anthropic API 上的 `status.claude.com`，或在其他配置下为消息中指明的提供商或网关主机。

#### Waiting for API response

`Waiting for API response · will retry in … · check your network` 横幅表示 Claude Code 已等待至少 20 秒，但未收到某个请求的任何数据。请求尚未失败：倒计时运行到 Claude Code 中止停滞连接的点。如果发生中止：

* 在 Claude 完成文本块或工具调用之前，或在完成思考之后开始一个，Claude Code 重试请求或以错误结束轮次。[自动重试](#automatic-retries)说明它重试哪些停滞以及多少次。
* 在 Claude 完成文本块或工具调用之后，或在完成思考之后开始一个，但在 Claude 完成响应之前，Claude Code 保留 Claude 完成的内容，从 Claude 完成的任何工具调用继续轮次，并显示 [The response above may be incomplete](#the-response-above-may-be-incomplete)。在非交互式会话中，以及对于任何会话中的子代理响应，Claude Code 可能首先提示 Claude 继续响应；该条目说明何时执行以及何时您仍然在那里看到通知。
* 在 Claude 完成响应之后，Claude Code 正常结束轮次。

一旦数据恢复或重试成功，横幅会自动清除。如果它在每次尝试时重新出现，将其视为[网络问题](#unable-to-connect-to-api)。如果您通过网关连接，请参阅[通过网关连接时等待横幅时隐时现](#waiting-banner-behind-a-gateway)。在 v2.1.185 之前，横幅在 10 秒后出现，措辞不同。

#### 通过网关连接时等待横幅时隐时现

如果您通过网关连接，且在 Claude 思考时 `Waiting for API response` 横幅时隐时现，请[更新 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code) 到 v2.1.309 或更高版本。在以下连接上，横幅会在 45 秒无数据后出现：

* [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 Anthropic API 以外的主机，例如 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)
* [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话
* 设置了 `ANTHROPIC_AWS_BASE_URL` 的 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md)

在 v2.1.309 之前，这些连接上的横幅会在 20 秒后出现。

### 调整重试行为

您可以使用这些环境变量调整重试行为：

| 变量 | 默认值 | 效果 |
| :- | :- | :- |
| [`CLAUDE_CODE_MAX_RETRIES`](https://code.claude.com/docs/zh-CN/env-vars) | 10 | 重试尝试次数，上限为 15。降低它以在脚本中更快地显示故障。在 v2.1.199 或更高版本上设置 `CLAUDE_CODE_RETRY_WATCHDOG` 后，该上限不适用，且容量错误以外的瞬时错误的默认值为 300。 |
| [`CLAUDE_CODE_RETRY_WATCHDOG`](https://code.claude.com/docs/zh-CN/env-vars) | 未设置 | 在 CI 作业等无人值守会话中设置为 `1`，以便在超出 `CLAUDE_CODE_MAX_RETRIES` 后继续重试 `429` 和 `529` 容量错误。有关例外情况，请参阅[重试看门狗何时停止重试](#when-the-retry-watchdog-stops-retrying)。对于快速模式请求，请参阅 [处理速率限制](https://code.claude.com/docs/zh-CN/fast-mode.md#handle-rate-limits)。 |
| [`CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`](https://code.claude.com/docs/zh-CN/env-vars) | 未设置 | 设置 `CLAUDE_CODE_RETRY_WATCHDOG` 时，每个 API 请求等待 `429` 和 `529` 容量错误消除所花费的最长时间（毫秒）。未设置时，等待时间没有限制。需要 Claude Code v2.1.295 或更高版本。 |
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` | 无上限 | 设置 `CLAUDE_CODE_RETRY_WATCHDOG` 后，单个请求等待您套餐的[用量限制](#youve-hit-your-session-limit)（例如会话限制或每周限制）重置的最长时间（毫秒）。当重置时间晚于此上限时，请求会立即失败，除非使用额度仍有余量或 API 无法检查使用额度。在这些情况下，请求会被重试，如果在成功之前超过该上限，则请求失败。需要 Claude Code v2.1.301 或更高版本。 |
| [`CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS`](https://code.claude.com/docs/zh-CN/env-vars) | 未设置 | 设置 `CLAUDE_CODE_RETRY_WATCHDOG` 后，当请求等待[用量限制](#youve-hit-your-session-limit)重置时，检查该限制是否已提前解除的最短间隔（毫秒）。当检查发现限制已解除时，请求会立即发出。请提供 `60000` 到 `10800000` 之间的纯数字。未设置或超出该范围时，不进行检查。关于 Claude Code 何时跳过这些检查，请参阅[环境变量参考](https://code.claude.com/docs/zh-CN/env-vars.md)。需要 Claude Code v2.1.305 或更高版本。 |
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS` | 无上限 | 设置 `CLAUDE_CODE_RETRY_WATCHDOG` 后，子代理的请求等待按模型计算的[每周限制](#youve-hit-your-session-limit)（例如 Opus 限制）重置的最长时间（毫秒）。在 Fable 模型上，该上限还涵盖会话限制和每周限制。请求会按照 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` 一行所述失败或重试。如果同时设置这两个变量，则以较低的上限为准。需要 Claude Code v2.1.336 或更高版本。 |
| [`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`](https://code.claude.com/docs/zh-CN/env-vars) | 500 | 当 API 以 `529` 过载错误拒绝请求时，该请求各次重试之间退避的起始延迟（毫秒）。当 API 容量已满时，可将其提高（最高 32000），以便在更长的时间窗口内分散重试。当 `CLAUDE_CODE_RETRY_WATCHDOG` 设置为 `1`，或被拒绝的请求是在[快速模式](https://code.claude.com/docs/zh-CN/fast-mode.md#handle-rate-limits)下发送时，此变量无效。需要 Claude Code v2.1.292 或更高版本。 |
| [`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS`](https://code.claude.com/docs/zh-CN/env-vars) | 32000 | 当 API 以 `529` 过载错误拒绝请求时，该请求各次重试之间退避的上限（毫秒）。当 API 容量已满时，可将其提高（最高 300000），使后续重试之间的间隔持续拉大。高于 64000 的值需要 v2.1.323 或更高版本。在与 `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` 相同的情况下，此变量无效。需要 Claude Code v2.1.296 或更高版本。 |
| [`API_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars) | 600000 | 每次请求尝试接收其响应头的时限（毫秒）。它不限制流式响应在此之后持续的时长。为慢速网络或代理提高它。关于它如何限制首字节截止时间，请参阅 [No response from API](#no-response-from-api)。 |
| [`CLAUDE_CODE_NONSTREAMING_TIMEOUT_RETRIES`](https://code.claude.com/docs/zh-CN/env-vars) | 未设置 | 超时的[非流式请求](#streaming-response-ended-before-any-complete-data-was-received)的重新发送次数限制。达到该限制时，请求失败。生成时间超过超时时间的 Claude 响应在每次重新发送时都会再次超时，因此请设置较低的数值（例如 `0`）以更快地失败。关于每次尝试的超时时间，请参阅[非流式尝试的等待时长](#how-long-a-non-streaming-attempt-waits)。需要 Claude Code v2.1.285 或更高版本。 |
| [`CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars) | 未设置 | 流式请求的第一个响应字节的截止时间（毫秒）。需要 Claude Code v2.1.242 或更高版本。对于当此未设置时 Claude Code 如何选择截止时间，请参阅 [No response from API](#no-response-from-api)。 |

#### 重试看门狗何时停止重试

设置 `CLAUDE_CODE_RETRY_WATCHDOG` 后，对于快速模式以外的请求，Claude Code 会在收到如下响应时停止重试：

* **支出限制**：针对[使用额度支出限制](#youve-hit-your-monthly-spend-limit)的 `429`，或针对按计划重置的[网关支出上限](#spend-limit-reached)的 `429`。
* **[使用额度](https://code.claude.com/docs/zh-CN/costs.md#add-usage-credits-to-your-subscription)已耗尽**：额度耗尽的 `429`，且既不带 `anthropic-ratelimit-unified-overage-status` 标头，也不带 `anthropic-ratelimit-unified-representative-claim` 标头。
* **标记为不可重试**：带有 [`x-should-retry: false`](https://code.claude.com/docs/zh-CN/llm-gateway-protocol#response-headers) 标头的 `429` 或 `529`。当 API 无法检查您的使用额度时，Claude Code 仍会重试该请求。

支出限制和使用额度的情况需要 Claude Code v2.1.239 或更高版本。`x-should-retry` 的情况需要 v2.1.311 或更高版本。

#### 非流式尝试的等待时长

非流式尝试会在达到其请求超时或正文空闲超时时结束，以先到者为准：

* **请求超时**：当您为 `API_TIMEOUT_MS` 设置正值时为该值，否则在本地会话中为 300 秒。
* **[正文空闲超时](https://code.claude.com/docs/zh-CN/network-config.md#streaming-idle-watchdogs)（在其生效的情况下）**：默认情况下，5 到 6 分钟未收到响应即超时，无论您将 `API_TIMEOUT_MS` 设置得多高。

## 服务器错误

这些错误中的大多数来自推理提供商：Anthropic API 上的 Anthropic 服务，以及 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 或自定义网关上该提供商端点后面的服务。[Auto mode cannot determine the safety of an action](#auto-mode-cannot-determine-the-safety-of-an-action) 和 [Agent terminated early due to an API error](#agent-terminated-early-due-to-an-api-error) 也涵盖了您这一方的原因，例如无法调用分类器模型的 Amazon Bedrock 账户或达到用量限制的子代理。

### API Error: 500 Internal server error

Claude Code 显示任何 5xx 响应的状态代码和 API 的错误消息。下面的示例显示 Anthropic API 上的 500 响应：

```text theme={null}
API Error: 500 Internal server error. This is a server-side issue, usually temporary — try again in a moment. If it persists, check https://status.claude.com.
```

尾部句子指出了检查服务健康状况的位置，因提供商而异。Amazon Bedrock、Google Cloud 的 Agent Platform 和 Microsoft Foundry 配置会指出该提供商的服务状态。自定义 `ANTHROPIC_BASE_URL` 会指出网关主机。

API 本身的 5xx 表示 API 内部出现了意外故障。它不是由您的提示词、设置或账户引起的。

当代理、负载均衡器或网关用 HTML 错误页面回复时，消息显示状态代码和页面的标题，例如 `API Error: 502 Bad Gateway`。对于没有标题的页面，消息显示状态代码及其标准名称。在 v2.1.281 之前，当页面有标题时状态代码被丢弃，当页面没有标题时打印页面的原始标记。

**应该做什么：**

* 检查 [status.claude.com](https://status.claude.com) 或消息中指出的提供商状态页面，查看是否有活跃事件
* 等待一分钟，然后再次发送您的消息。您的原始消息仍在对话中，因此对于较长的提示词，您可以输入 `try again` 而不是粘贴整个内容。
* 如果 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 指向 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)，并且每个请求都以这种方式失败，请检查您的网关及其上游是否接受[工具搜索](https://code.claude.com/docs/zh-CN/mcp.md#tool-search-through-a-gateway)字段。默认情况下，Claude Code 会发送 `defer_loading` 工具字段和 `tool_reference` 块，并附带启用它们的 `anthropic-beta` 标头。在 v2.1.304 之前，除非您使用 `ENABLE_TOOL_SEARCH` 启用工具搜索，否则在网关后面工具搜索处于关闭状态。
* 如果错误持续存在且没有发布事件，请运行 `/feedback` 以便 Anthropic 可以使用您的请求详情进行调查。如果您的环境中 `/feedback` 不可用，请参阅[报告错误](#report-an-error)。

### API Error: Repeated 529 Overloaded errors

API 在所有用户中暂时处于容量限制。Claude Code 在显示此消息之前已经重试了多次：

```text theme={null}
API Error: Repeated 529 Overloaded errors. The API is at capacity — this is usually temporary. Try again in a moment. If it persists, check https://status.claude.com.
```

尾部句子因提供商而异，方式与上面的 500 错误相同。

529 不是您的用量限制，也不会计入您的配额。

**应该做什么：**

* 检查 [status.claude.com](https://status.claude.com) 或消息中指出的提供商状态页面，查看容量通知
* 几分钟后重试
* 运行 `/model` 并切换到不同的模型以继续工作，因为容量是按模型跟踪的。当一个模型处于特别高的负载下时，Claude Code 会提示您这样做，例如 `Opus is experiencing high load, please use /model to switch to Sonnet`。在 Fable 模型上，消息指出 Fable。

  在 Claude Desktop 应用运行的会话中，例如 Code 标签页或 Cowork，消息内容为 `Opus is experiencing high load. Switch to Sonnet.`，您可以使用应用的模型选择器切换模型。

### Request timed out

API 在连接截止时间之前没有响应。

```text theme={null}
Request timed out
```

默认请求超时时间为 10 分钟。如果您将 [`API_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `0`，此请求超时将关闭。设置 `0` 时，[首字节截止时间](#no-response-from-api)和响应体空闲超时不会关闭，因此流式请求仍受[适用于您连接的那些超时](https://code.claude.com/docs/zh-CN/network-config.md#streaming-idle-watchdogs)约束。在本地会话中，非流式尝试保留其 300 秒的限制，仍可能以此消息结束。

**应该做什么：**

* 如果每个请求都以此消息失败，且您将 `API_TIMEOUT_MS` 设置为了 `0`，请检查 `claude --version`。如果版本早于 v2.1.305，请更新 Claude Code 或设置一个正值。
* 重试请求
* 如果消息在 `Request timed out` 之后还有内容并指出了某个[环境变量](https://code.claude.com/docs/zh-CN/env-vars.md#set-environment-variables)，请按照消息的说明操作。`No data arrived` 表示[响应体空闲超时](https://code.claude.com/docs/zh-CN/network-config.md#streaming-idle-watchdogs)结束了该请求。
* 如果网络或代理较慢且版本早于 v2.1.328，请提高 [`API_TIMEOUT_MS`](#tune-retry-behavior)。如果请求仍然超时，请[更新到 v2.1.328 或更高版本](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)，并设置下一条超时消息中指出的任何变量。如果您无法更新，请将 [`API_FORCE_IDLE_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars) 设置为 `0`。
* 如果超时频繁且您的网络状况良好，请参阅下面的[网络和连接错误](#network-and-connection-errors)

### No response from API

Claude Code 发送了流式请求，API 在第一个字节的截止时间内没有返回响应头。Claude Code 会中止此类请求，而不是等待完整的 `API_TIMEOUT_MS` 请求超时时间，并在[重试预算](#tune-retry-behavior)允许的情况下再次发送该请求。当重试也超过截止时间时，该轮次以此消息结束，该消息显示每次尝试等待了多长时间。

如果您设置了 [`CLAUDE_CODE_RETRY_WATCHDOG`](https://code.claude.com/docs/zh-CN/env-vars)，Claude Code 会在[调整重试行为](#tune-retry-behavior)中描述的预算下持续重试，而不是结束该轮次。

```text theme={null}
API Error: No response from API (waited 3m, then 10m on the retry). If a proxy or gateway on your network holds responses until they complete, raise API_TIMEOUT_MS or CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS to wait longer.
```

Claude Code 分别为第一次尝试的等待响应头和重试的等待设置：

* **第一次尝试**：当您将其设置为 1 或更多时使用 [`CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars)，限制在 10 秒到 30 分钟之间。否则 Claude Code 使用[流式空闲监视程序](https://code.claude.com/docs/zh-CN/network-config.md#streaming-idle-watchdogs)中列出的字节级监视程序超时时间，因此改变该超时时间的变量也会改变此等待。无论哪种方式，Claude Code 为请求体的每 32KB 添加一秒。
* **重试**：比 `API_TIMEOUT_MS` 少一秒，默认略低于 10 分钟，以便重试可以超过保持响应直到生成完成的代理或网关。在 Amazon Bedrock 上，重试使用与第一次尝试相同的截止时间，消息显示一个持续时间而不是两个。

  除 Amazon Bedrock 外，如果您将 `API_TIMEOUT_MS` 设置为 `0`，重试将等待 10 分钟再加上每 32KB 一秒；如果第一次尝试的等待时间更长，则等待与第一次尝试相同的时长。

两个等待都不超过正 `API_TIMEOUT_MS` 少一秒，正 `API_TIMEOUT_MS` 低于 11 秒会关闭截止时间。字节级监视程序仅在响应头到达后才开始，因此在此之后停止发送字节的响应遵循[停滞流规则](#automatic-retries)而不是此截止时间。

在 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话中，只有当您通过将 `CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS` 设置为 `1` 或更大的值来[启用它](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#retry-an-unanswered-request-sooner-with-the-first-byte-deadline)时，此截止时间才会生效。

**应该做什么：**

* 再次发送您的消息。您的原始消息仍在对话中，因此对于较长的提示词，您可以输入 `try again` 而不是粘贴整个内容。
* 如果重复出现，将其视为[网络或代理问题](#unable-to-connect-to-api)。
* 如果您网络上的代理或网关保持响应直到完成，请提高 `API_TIMEOUT_MS` 以便重试等待更长时间。在 Amazon Bedrock 上，也提高 `CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS`。
* 如果第一次尝试持续超时，然后重试成功，请提高 `CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS` 以便第一次尝试也等待足够长的时间。

在 v2.1.242 之前，Claude Code 在未回复的流式请求失败之前等待完整的 `API_TIMEOUT_MS` 请求超时时间（默认为 10 分钟）。在 v2.1.261 之前，重试等待与第一次尝试相同的截止时间，消息没有显示持续时间。在 v2.1.307 之前，Claude Code 在 Claude apps gateway 会话中会忽略 `CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS`。

### The response above may be incomplete

流式请求在响应仍在进行中时失败，在 Claude 完成了一个文本块或工具调用之后，或在完成思考后开始了一个。重新发送请求可能会运行相同的工具调用两次，因此 Claude Code 保留 Claude 完成的输出并附加此通知，而不是丢弃该轮次。您看到的变体指出了原因：

```text theme={null}
API Error: Server error mid-response. The response above may be incomplete.
API Error: Connection lost mid-response. The response above may be incomplete.
API Error: Your computer went to sleep mid-response. The response above may be incomplete.
API Error: The response stopped arriving. The response above may be incomplete.
API Error: Part of the response never arrived. The response above may be incomplete.
API Error: The response stream was malformed. The response above may be incomplete.
```

* `Server error mid-response`：中流过载或 5xx 服务器错误。此变体需要 Claude Code v2.1.199 或更高版本；在此之前，该情况会丢弃部分输出并将整个轮次报告为错误。
* `Connection lost mid-response`：连接断开。您也会在代理或网关在响应完成之前干净地结束响应体时看到此变体。
* `Your computer went to sleep mid-response`：Claude Code 检测到您的计算机在响应流式传输时进入睡眠状态。一旦您的计算机唤醒，Claude Code 会将连接视为断开并停止从中读取。
* `Part of the response never arrived`：流事件在 API 和 Claude Code 之间被丢弃，因此后来的事件引用了从未到达的内容。在 v2.1.281 之前，此情况以 `API Error: Content block not found` 结束轮次。
* `The response stream was malformed`：为已完成的内容块到达了事件，或事件到达时已损坏。损坏的事件是指其数据不是有效 JSON、其内容缺失或其内容与事件类型不匹配的事件。在 v2.1.284 之前，当具有无效 JSON 的事件在 Claude 完成其思考、文本块或工具调用后到达时，解析器的原始错误（例如以 `API Error: JSON Parse error` 开头的错误）出现。
* `The response stopped arriving`：连接保持打开但停止传递数据，因此流式空闲监视程序中止了它。在 v2.1.222 之前，Claude Code 也可能在通过 `ANTHROPIC_BASE_URL` 或 `ANTHROPIC_AWS_BASE_URL` 到达的[网关](https://code.claude.com/docs/zh-CN/gateways.md)连接上报告此故障，同时服务器的保活 ping 仍在到达，因为它只在那里计算已解析的响应事件；升级会在这些路由上停止这些虚假超时。通过提供商基础 URL（如 `ANTHROPIC_BEDROCK_BASE_URL`）到达的网关不被字节监视程序包装；请参阅[流式空闲监视程序](https://code.claude.com/docs/zh-CN/network-config.md#streaming-idle-watchdogs)。

在 v2.1.227 之前，`Connection lost mid-response` 显示为 `Connection closed mid-response`，`The response stopped arriving` 显示为 `Response stalled mid-stream`。

当丢弃、重复或损坏的流事件在 Claude 开始任何文本或工具调用之前到达时，您看不到此通知：

* 如果 Claude 仅完成了其思考，Claude Code 会重新发出请求。当重新发出的流以相同方式中断时，轮次以 `Part of the response never arrived and no response was produced. Try again.` 或 `The response stream was malformed and no response was produced. Try again.` 结束。
* 如果没有完成任何内容，Claude Code 会改为重新发送请求而不流式传输。如果您使用 [`CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK`](https://code.claude.com/docs/zh-CN/env-vars) 关闭了该回退，轮次以 `API Error: Content block not found`（对于丢弃的事件）或 `API Error: Content block already closed`（对于重复的事件）结束。对于损坏的事件且回退关闭，轮次以 `API Error: Stream event unreadable` 或解析器的原始错误结束。

在四种情况下，Claude Code 处理故障而不立即显示此通知：

* 在响应的早期，Claude Code 要么重试故障，要么以不同的错误结束轮次。请参阅[自动重试](#automatic-retries)。
* 当服务器错误、连接断开或停滞发生在 Claude 完成响应之后时，Claude Code 保留完整响应并正常结束轮次。在 v2.1.222 之前，当连接在响应完成后断开或停滞时，Claude Code 会显示此通知，并将轮次报告为错误。
* 在[非交互式会话](https://code.claude.com/docs/zh-CN/headless.md)中，当主对话中的截断响应包含文本但没有工具调用时，该轮次会从部分输出继续。只有在 Claude Code 用完这些继续后，您才会看到此类响应的此通知。

  非交互式会话包括 `-p` 运行、[Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 运行和[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)。在 v2.1.246 之前，Claude Code 在第一次截断时以此通知结束非交互式轮次。
* 在[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#api-errors-in-subagents)中，无论会话是否交互式：当其截断响应包含文本但没有工具调用时，Claude Code 提示子代理继续。通知仅在这些继续用完后才成为子代理的最后一条消息。在 v2.1.257 之前，子代理在第一次截断时显示此通知。

**应该做什么：**

* 在交互式会话中，回复 `continue`。
* 在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)（`-p`）中：
  * 使用默认文本输出，Claude Code 打印它仍然从轮次早期保留的最后一个文本块，然后是此消息。当它不保留任何内容时，Claude Code 仅打印此消息，例如因为 Claude Code 在轮次中间压缩了对话并清除了该文本。在 v2.1.219 之前，Claude Code 仅在 `-p` 文本输出中打印此消息并丢弃它已经生成的响应。
  * 使用 `--output-format json` 或 `stream-json`，Claude Code 在 `result` 字段中报告此消息。
  * 一旦连接稳定，要继续该轮次，请恢复会话并按照[继续对话](https://code.claude.com/docs/zh-CN/headless.md#continue-conversations)中的说明发送 `continue`。

### Auto mode cannot determine the safety of an action

[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)使用的模型无法对操作进行分类，因此自动模式没有自动批准该操作。您看到的消息取决于分类器如何失败。

当分类器模型不可用时：

```text theme={null}
<model> is temporarily unavailable, so auto mode cannot determine the safety of <tool> right now. Wait a moment and then try this action again.
```

在交互式会话中，工具调用下方会显示一行暗色的 `Not run · auto mode's check had no usable answer`，而不是此消息。这一行也可以替代表明[服务器未给出判决](#the-server-returned-no-safety-verdict)的消息，或者在远程会话之外，替代以 `Auto mode could not evaluate` 开头的消息。按 `Ctrl+O` 可在[会话记录查看器](https://code.claude.com/docs/zh-CN/interactive-mode.md#transcript-viewer)中阅读其消息。在 v2.1.296 之前，该消息以红色错误的形式显示。

当 Claude Code 可以确定故障类别时，它在 `temporarily unavailable` 后的括号中指出该类别，例如 `<model> is temporarily unavailable (rate-limited), so auto mode cannot determine the safety of <tool> right now`。类别为 `(rate-limited)`、`(overloaded)`、`(server error)`、`(timed out)` 和 `(connection failed)`。如果 `(timed out)` 或 `(connection failed)` 重复出现，请检查您的连接；请参阅 [Unable to connect to API](#unable-to-connect-to-api)。在 v2.1.229 之前，消息从不指出类别，内容为 `Wait briefly and then try this action again`。

**应该做什么：**

* 几秒后重试；Claude 看到相同的消息，通常会自动重试。暂时故障与[自动模式资格](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)无关；您不需要更改设置
* 如果重试持续失败，继续进行只读任务，稍后回到被阻止的操作
* 在 Amazon Bedrock 上，如果消息在每次重试时返回，请检查您的账户是否可以调用它指出的模型：对于标准 Amazon Bedrock 模型，确认您的 [IAM 策略](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#iam-configuration)允许调用它；对于 Mantle 模型 ID，[联系您的 AWS 账户团队](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#mantle-endpoint-errors)
* 如果消息在每次重试时返回，并且指出的是您在 [`CLAUDE_CODE_AUTO_MODE_MODEL`](https://code.claude.com/docs/zh-CN/permission-modes#choose-the-classifier-model) 中设置的模型，请检查您的会话所运行的 API 或云提供商是否提供该模型 ID。如果不提供，请将该变量设置为其提供的模型 ID，或取消设置该变量以使用[默认分类器模型](https://code.claude.com/docs/zh-CN/permission-modes.md#default-classifier-model)。

当分类器请求失败是因为您的 OAuth 令牌过期或被另一个会话轮换时，Claude Code 刷新令牌并重试请求一次，因此常规的令牌过期不会显示为此消息。在 v2.1.216 之前，过期或轮换的令牌会导致每个分类器请求失败，自动模式会以此消息拒绝每个检查的操作，直到令牌被刷新。

当分类器返回无法解析的响应时：

```text theme={null}
Auto mode could not evaluate this action and is blocking it for safety — run with --debug for details
```

**应该做什么：**

* 重试该操作；这通常在下一次尝试时成功
* 运行 `claude --debug` 并重复该操作以在调试日志中查看详情

当单独的 API 安全检查因早期对话内容而阻止分类器请求时：

```text theme={null}
Auto mode could not evaluate this action and is blocking it for safety — a safety check separate from auto mode blocked this request because of earlier conversation content — it isn't about the action itself — run with --debug for details
```

Claude Code 拒绝该操作，但告诉 Claude 这不是对该操作不安全的判断，并继续进行其他任务而不是重试。这些拒绝不计入[自动模式的暂停阈值](https://code.claude.com/docs/zh-CN/permission-modes.md#when-auto-mode-falls-back)。在 [`permissions.denyInsteadOfPrompting`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-denyinsteadofprompting) 处于关闭状态的[非交互式](https://code.claude.com/docs/zh-CN/headless.md) `-p` 运行中，Claude 会收到错误结果或该拒绝：

* 如果 `-p` 运行中的[后台子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#run-subagents-in-foreground-or-background)请求了该操作，该操作可能会改为失败。其错误结果包含 `Agent aborted: auto mode classifier request refused by the safety safeguard in headless mode`，子代理会继续运行
* 在其他地方，包括交互式会话和 `-p` 运行的主对话，Claude Code 将该拒绝返回给 Claude

在 v2.1.225 之前，Claude Code 将这些拒绝计入暂停阈值，并返回与真正分类器阻止相同的拒绝消息。

**应该做什么：**

* 这不是对您的操作的决定。您对话中已有的内容在自动模式将对话发送给分类器时触发了 API 上的安全过滤器
* 重试无法帮助；相同的对话内容将再次触发过滤器
* 在交互式会话中，切换到不同的[权限模式](https://code.claude.com/docs/zh-CN/permission-modes.md)，以便您可以在提示时批准该操作
* 开始一个新对话，不包含触发内容

当对话对于 Claude Code 的分类器请求来说过长，且 Claude Code 无法[自行压缩对话](#was-not-reviewed-and-did-not-run)时：

```text theme={null}
Auto mode classifier transcript exceeded context window — falling back to manual approval (try /compact to reduce conversation size)
```

操作发生的情况取决于 Claude 请求它的位置：

* 在交互式会话中，自动模式回退到该操作的正常权限提示，以便您可以手动批准或拒绝它
* 如果您的 `-p` 运行没有用于回答提示的[权限主机](https://code.claude.com/docs/zh-CN/headless.md#turn-off-permission-prompts-in-unattended-runs)，请使用 [PermissionRequest hook](https://code.claude.com/docs/zh-CN/hooks.md#permissionrequest) 允许该操作，否则该操作不会运行
* 如果该运行中的[后台子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#run-subagents-in-foreground-or-background)请求了该操作，该操作可能会改为失败。其错误结果包含 `Agent aborted: auto mode classifier transcript exceeded context window in headless mode`，子代理和运行都会继续

**应该做什么：**

* 在交互式会话中，在出现的提示中批准或拒绝该操作
* 在交互式会话中，运行 `/compact` 以减少对话大小，以便后续操作再次适应分类器窗口

### The server returned no safety verdict

在[服务器端分类器审查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)下，当服务器对操作没有给出判决时，自动模式拒绝该操作。当 Claude Code 可以确定一个类别时，拒绝会在括号中指出一个类别，例如 `(timed out)`：

```text theme={null}
The server-side auto mode classifier gave no verdict (timed out), so auto mode cannot determine the safety of <tool>.
```

消息的其余部分告诉 Claude 一次重试是否可以帮助。在某些这些拒绝之前，Claude Code 会等待，以便 Claude 的下一次尝试不会立即跟随。在交互式会话中等待期间，加载指示器显示 `Auto mode check unavailable` 和倒计时，按 `Esc` 会中断轮次。

在连续十个响应都没有判决后，自动模式停止轮次：

```text theme={null}
Auto mode is unavailable — the server returned no safety verdict for the last 10 responses, so Claude stopped. Send a message to try again, or switch out of auto mode.
```

某些拒绝不计入这十次，包括[因 hook 或 mod 的更改而导致的拒绝](#hook-changed-input-after-review)。

停止消息在每种会话中出现在不同的位置：

* 在交互式会话中，消息作为警告出现在会话记录中，轮次结束
* 在[非交互式](https://code.claude.com/docs/zh-CN/headless.md) `-p` 运行中，运行结束并报告执行错误。使用默认文本输出，消息在 stderr 上打印。
* 当[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)达到限制时，子代理在完成之前停止，Claude 接收它生成的任何内容，并附带自动模式停止它的说明

**应该做什么：**

* 在交互式会话中，按 `Ctrl+O` 在[会话记录查看器](https://code.claude.com/docs/zh-CN/interactive-mode.md#transcript-viewer)中阅读拒绝文本。
* 如果拒绝指出 `(the conversation is too long for the check)`，请在 Claude Code 提示符处运行 `/compact` 以缩短对话。在对话变短之前，发送另一条消息会得到相同的拒绝。如果您关闭了[自动压缩](https://code.claude.com/docs/zh-CN/settings-reference.md#autocompactenabled)，请重新启用它，以便 Claude Code 下次自行压缩。
* 发送另一条消息以让 Claude 重试。响应计数重新开始。
* 如果停止重复且您的请求通过[LLM 网关或代理](https://code.claude.com/docs/zh-CN/llm-gateway)，检查它是否截断流式响应或重写它们。[服务器端分类器审查](https://code.claude.com/docs/zh-CN/permission-modes.md#server-side-classifier-review)说明哪种网关行为会导致拒绝，[网关兼容性指南](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#feature-pass-through)列出了要保持不变的内容。
* 要自己批准操作，请改为[切换出自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)。对于 `-p` 运行，请参阅[自动批准工具](https://code.claude.com/docs/zh-CN/headless.md#auto-approve-tools)。

在 v2.1.280 之前，Claude Code 立即拒绝来自没有判决的响应的每个操作，从不停止轮次。

在 v2.1.302 之前，在直接连接到 Anthropic API 时，Claude Code 不会压缩已增长到对服务器检查而言过长的对话。

#### `a hook changed this call's input after auto mode reviewed it`

此拒绝表示 hook 或 mod 在服务器审查该调用之后[更改了该调用的输入](https://code.claude.com/docs/zh-CN/hooks.md#pretooluse-updatedinput-in-auto-mode)，因此审查并未覆盖将要运行的内容。这并不是对该操作不安全的判断。

同一 Claude 回复中的后续调用可能会以此原因被拒绝：

```text theme={null}
another call in this response was changed after auto mode reviewed it, or could not be confirmed unchanged
```

Claude 随后可以再次发出每个被拒绝的调用，以便服务器对其进行审查。如果打开了权限提示，请作出回应。除非 Claude 在回复中说明自动模式无法检查该调用，否则您无需执行其他任何操作。在这种情况下，请停止该更改或自行批准该调用，然后让 Claude 再次尝试该调用：

* **停止该更改**：关闭更改了该调用或同一 Claude 回复中较早调用的 [hook](https://code.claude.com/docs/zh-CN/hooks.md#disable-or-remove-hooks) 或 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md#turn-mods-on-or-off)，或请您的管理员将其关闭。要查找 hook，请在 Claude Code 提示符处运行 [`/hooks`](https://code.claude.com/docs/zh-CN/hooks#the-%2Fhooks-menu)。在终端会话中，运行 `/plugin` 查看已启用的 mod。
* **自行批准该调用**：[切换到手动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#switch-permission-modes)

### Was not reviewed and did not run

`was not reviewed and did not run` 拒绝表示对话过长，[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)分类器无法检查该操作，因此该操作没有运行。Claude Code 向 Claude 返回以下消息：

```text theme={null}
<tool> was not reviewed and did not run: the conversation is too long for auto mode's classifier. Claude Code will try to compact the conversation before the next request; if this action is still needed after that, issue it again and it will be reviewed normally.
```

如果压缩失败，分类器无法检查的后续操作会收到以下两种消息之一：

* [`gave no verdict (the conversation is too long for the check)`](#the-server-returned-no-safety-verdict) 拒绝
* [`Auto mode classifier transcript exceeded context window`](#auto-mode-cannot-determine-the-safety-of-an-action) 消息

**应该做什么：**

* 如果消息中宣布的压缩成功，您无需执行任何操作。
* 如果您看到这两种消息中的任何一种，请在 Claude Code 提示符处运行 `/compact` 自行缩短对话。如果您关闭了[自动压缩](https://code.claude.com/docs/zh-CN/settings-reference.md#autocompactenabled)，请重新启用它，以便 Claude Code 下次自行压缩。

### Agent terminated early due to an API error

[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)的 API 请求终止失败，例如因为达到了用量限制或服务器错误的重试用尽，因此子代理在完成其任务之前停止。此消息需要 Claude Code v2.1.199 或更高版本；在此之前，API 错误文本被返回给 Claude，就像它是子代理的结果一样。

```text theme={null}
Agent terminated early due to an API error: <error detail>
```

**应该做什么：**

* 将冒号后的错误详情与此页面上的其自己的部分匹配，例如[用量限制](#usage-limits)或[服务器错误](#server-errors)，并按照该部分的步骤操作
* 一旦底层错误清除，请要求 Claude 重试任务或[恢复子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#resume-subagents)

当速率限制、过载或服务器错误中断已经生成文本输出的前台子代理时，Claude 接收该部分输出标记为不完整，而不是此错误。仅输出为工具调用的子代理也会收到此错误；在 v2.1.199 中，该形状返回了空的部分结果。请参阅[子代理中的 API 错误](https://code.claude.com/docs/zh-CN/sub-agents.md#api-errors-in-subagents)。

## 用量限制

本部分中的大多数错误意味着与您的账户或套餐相关的配额已达到。其中三个的工作方式不同：[`Server is temporarily limiting requests`](#server-is-temporarily-limiting-requests) 是与您的套餐配额无关的服务器端限流，[`Usage credits required for 1M context`](#usage-credits-required-for-1m-context) 是权限检查而非配额耗尽，[`The prompt to confirm went unanswered`](#the-prompt-to-confirm-went-unanswered) 表示使用额度同意提示未被回答而关闭，无论是否达到配额。

### You've hit your session limit

订阅套餐包括滚动用量额度。当额度用完时，您会看到以下消息之一：

```text theme={null}
You've hit your session limit · resets 3:45pm
You've hit your weekly limit · resets Mon 12:00am
You've hit your Opus limit · resets 3:45pm
You've hit your Sonnet limit · resets 3:45pm
```

Claude Code 会阻止进一步的请求，直到消息中显示的重置时间。会话和周限制在所有模型中共享，因此切换模型不会恢复访问权限。Opus 和 Sonnet 限制各自仅适用于对该模型系列的请求，因此使用 `/model` 切换到该系列之外的模型可以继续工作。

在使用 claude.ai 订阅登录的交互式会话中，Claude Code 也可以在打开的会话中等待，并在重置后不久继续中断的任务。有关您看到的内容、如何开始或取消等待以及如何关闭自动继续的信息，请参阅 [等待用量限制重置](https://code.claude.com/docs/zh-CN/interactive-mode.md#wait-for-a-usage-limit-to-reset)。在 v2.1.234 之前，Claude Code 不提供此等待功能。

使用量同时计入会话和周额度。单次大量活动突发（例如大型工作流扇出）可能会在会话窗口重置之前耗尽周额度。

**要做什么：**

* 等待错误中显示的重置时间
* 在 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)的 Code 选项卡中，会话限制卡提供 **Auto-continue when limits reset** 复选框。选中后，Desktop 应用会在重置后重试中断的轮次，并在卡上显示重试时间。要关闭自动继续，请取消选中该复选框，并同时[在 CLI 中关闭它](https://code.claude.com/docs/zh-CN/interactive-mode.md#turn-automatic-continue-off)。
* 对于 Opus 或 Sonnet 限制，运行 `/model` 并切换到该系列之外的模型以继续工作。每个模型都有自己的提示缓存，因此下一个请求会重新读取整个对话，没有缓存命中；请参阅 [切换模型](https://code.claude.com/docs/zh-CN/prompt-caching.md#switching-models)
* 运行 `/usage` 查看您的套餐限制以及何时重置
* 运行 `/usage-credits` 在 Pro、Max 和 Ultra 上购买额外用量，或在 Team 和 Enterprise 上向您的管理员请求。有关如何计费的信息，请参阅 [usage credits for paid plans](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans)。
* 要升级您的套餐以获得更高的基础限制，请参阅 [claude.com/pricing](https://claude.com/pricing)

在窗口用完之前，Claude Code 可以警告您已使用了大部分额度，显示类似 `You've used 85% of your session limit · resets 3:45pm` 的消息。要持续监视您的剩余额度，请将 `rate_limits` 字段添加到[自定义状态栏](https://code.claude.com/docs/zh-CN/statusline.md#rate-limit-usage)，或在 Desktop 应用中单击[用量环形图](https://code.claude.com/docs/zh-CN/desktop.md#check-usage)。

### Usage credits required for 1M context

您的请求需要 1M token 扩展上下文窗口，而您的套餐仅通过使用额度包含它。

```text theme={null}
API Error: Usage credits required for 1M context · run /usage-credits to turn them on (they take effect after you restart Claude Code), or /model to switch to standard context
```

在 Claude Desktop app 运行的会话中，提示不提及任何命令：它指向 claude.ai 用量设置页面，或在 Team 和 Enterprise 套餐上说在 claude.ai/admin-settings/usage 启用使用额度或向您的管理员请求。

这是权限检查，而非配额耗尽。即使您的会话和周额度有剩余容量，它也会触发。有关哪些套餐直接包含 1M 上下文以及哪些需要使用额度的信息，请参阅 [扩展上下文](https://code.claude.com/docs/zh-CN/model-config.md#extended-context)。

**要做什么：**

以下步骤适用于您明确选择 `[1m]` 模型的情况。

* 运行 `/model` 并选择不带 `[1m]` 后缀的模型以清除该错误
* 在消息提到 `/usage-credits` 的地方，运行它以在 Pro、Max 和 Ultra 上为 1M 变体启用按量计费，或在 Team 和 Enterprise 上向您的管理员请求使用额度。启用使用额度后，重启 Claude Code 或启动新会话，按消息所说的进行。在此之前，会话保持在标准上下文限制。
* 如果在 `/model` 后错误仍然存在，1M 模型 ID 可能在其他地方设置。有关要按优先级检查的配置位置，请参阅 [设置您的模型](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)。
* 要从模型选择器中完全删除 1M 变体，请设置 [`CLAUDE_CODE_DISABLE_1M_CONTEXT=1`](https://code.claude.com/docs/zh-CN/env-vars)

在 v2.1.268 之前，消息以 `run /usage-credits to turn them on, or /model to switch to standard context` 结尾，没有提及重启。

在 v2.1.172 之前的版本中，错误会在每个后续请求（包括 `/compact`）上重复；在这些版本上运行 `/clear` 以恢复。

### The prompt to confirm went unanswered

当您关闭会话中途出现的 [Fable 使用额度同意提示](https://code.claude.com/docs/zh-CN/model-config.md#fable-and-usage-credits)，或它在无人回答的情况下关闭时，Claude Code 可能会以以下消息之一结束轮次：

```text theme={null}
Fable limit reached · continuing on Fable 5.1 uses usage credits, and the prompt to confirm went unanswered · nothing was sent · answer it where this session is running, or /model to change
Fable 5.1 now uses usage credits · the prompt to confirm went unanswered · nothing was sent · answer it where this session is running, or /model to change
Claude stopped here because Fable 5.1 now requires usage credits.
```

消息会指明会话的 Fable 模型，因此在 Fable 5.2 上您会看到诸如 `continuing on Fable 5.2` 和 `Fable 5.2 now uses usage credits` 的文本。连接 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 时，前两条消息可能改为以 `Claude stopped here · send a message to be asked again, or switch models` 结尾。在 v2.1.257 之前，第一条消息以 `Fable 5 limit reached` 开头。

**要做什么：**

* 在会话运行的地方，在终端或托管它的应用程序中，发送另一个提示词并在同意提示重新出现时回答它。对于后台会话，首先从 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)附加到它。
* 当 Remote Control 连接到终端会话时，您也可以从您的设备回复，并在提示出现在那里时回答它
* 运行 `/model` 切换到不计费使用额度的模型
* 要给自己更多时间，请将 [`dialogExpiry`](https://code.claude.com/docs/zh-CN/settings-reference#dialogexpiry) 设置为更长的值或 `"never"`

### Server is temporarily limiting requests

API 应用了与您的套餐配额无关的短期限流。

```text theme={null}
API Error: Server is temporarily limiting requests (not your usage limit)
```

Claude Code 通过真正的限制响应所携带的统一配额标头是否缺失，来区分这种情况与您的套餐限制。从 v2.1.199 起，无论您使用哪种身份验证方式，此错误在显示之前都会以退避方式[自动重试](#automatic-retries)。在更早的版本中，使用 claude.ai 订阅登录的会话在首次出现此错误时，当前轮次就会直接失败；只有使用 API 密钥和 Enterprise 登录时才会重试。

**要做什么：**

* 稍等片刻后重试
* 如果问题仍然存在，请检查 [status.claude.com](https://status.claude.com)

### Request rejected (429)

您的 API 提供商、网关或代理正在限制请求。

```text theme={null}
API Error: Request rejected (429) · this may be a temporary capacity issue. If it persists, check https://status.claude.com.
```

尾部句子指明检查服务健康的位置，并因提供商而异。Amazon Bedrock、Google Cloud 的 Agent Platform 和 Microsoft Foundry 配置指明该提供商的服务状态，而不是 Anthropic 状态页面。自定义 `ANTHROPIC_BASE_URL` 指明网关主机。

当代理、负载均衡器或 Claude Code 和 API 之间的网关用其自己的 HTML 429 页面回答时，`·` 后的文本是该页面的标题（如果有的话），例如 `Too Many Requests`。在 v2.1.281 之前，整个页面的标记被打印在 `·` 后。

**要做什么：**

* 运行 `/status` 并确认活跃凭据是您期望的。环境中残留的 `ANTHROPIC_API_KEY` 可能会通过低层级密钥而不是您的订阅路由请求。
* 检查您的提供商控制台以了解活跃限制，如果需要请求更高的层级
* 对于 Anthropic API 密钥，请参阅 [rate limits reference](https://platform.claude.com/docs/en/api/rate-limits) 了解层级如何工作以及如何设置每个工作区的上限
* 降低并发：避免运行许多并行子代理，或使用 `/model` 为高容量脚本运行切换到更小的模型

### You've hit your monthly spend limit

您的套餐包含的用量无法覆盖此请求，而本应为其付款的 [usage credits](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans) 已达到支出限制。当您的套餐的用量窗口之一用完时，或当请求仅由使用额度支付时，您的套餐就无法覆盖该请求。一个例子是对[按使用额度计费](https://code.claude.com/docs/zh-CN/model-config.md#fable-and-usage-credits)的模型的请求。

`·` 之前的文字指明阻止您的限制，例如您组织的月度支出限制，其后的文本说明如何增加该限制。在云端会话中或在 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 下，该文本不提供 URL，而关于您自己的 `monthly spend limit` 的消息不会说明如何提高它。其他会话会显示类似以下形式的消息：

```text theme={null}
You've hit your monthly spend limit · raise it at https://claude.ai/settings/usage?from=cc_cli_limit_message
You've hit your individual spend limit · ask your admin for a higher limit
You've hit your org's monthly spend limit · visit https://claude.ai/admin-settings/usage to raise it
You've hit your team's shared budget · ask your admin to raise it at https://claude.ai/admin-settings/usage
You've hit your channel's monthly spend limit · an org owner or channel manager can raise it in the channel's Claude settings
```

`team's shared budget` 是管理员分配给您所属的组的汇总预算；消息不指明该组。`channel's monthly spend limit` 是会话运行的一个 Slack 频道的预算，因此您的组织可能在其外部仍有预算。

当您的套餐的窗口之一用完时，消息也会说该窗口何时重置，例如 `· your session limit resets 3:45pm`，访问权限会在那时恢复，无需任何人提高限制。在使用基于用量计费的组织中，消息说 `usage limit` 代替 `spend limit`，如 `You've hit your individual usage limit`。

如果您通过 Claude apps gateway 连接并看到小写 `spend limit reached`，那是您的网关操作员的上限；请参阅 [Spend limit reached](#spend-limit-reached)。

**要做什么：**

* 在 Pro、Max 和 Ultra 上，在 claude.ai 的 [**Settings > Usage**](https://claude.ai/settings/usage) 中增加您的月度支出限制，或运行 `/usage-credits`
* 在 Team 和 Enterprise 上，如果您管理计费，在 [**Organization settings > Usage**](https://claude.ai/admin-settings/usage) 中增加限制，或要求管理员这样做。`/usage-credits` 会代您向管理员发送该请求
* 对于频道的限制，要求组织所有者或频道的管理员在 claude.ai 上提高它。请参阅 Claude Tag 文档中的 [Per-channel limits](https://claude.com/docs/claude-tag/admins/set-spend-limit#per-channel-limits)
* 如果消息给出您的套餐窗口的重置时间，您可以改为等待它
* 运行 `/usage` 查看您的套餐窗口以及每个何时重置

### Spend limit reached

您通过 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 连接，并已达到您的网关操作员设置的[支出上限](https://code.claude.com/docs/zh-CN/claude-apps-gateway-spend-limits.md)。网关会阻止您的请求，直到操作员提高上限，或者在上限高于 \$0 时直到上限重置。它将每个被阻止的 `429` 响应标记为 `x-should-retry: false`，因此在终端中 Claude Code 会显示此消息而不重试。

```text theme={null}
spend limit reached · resets Dec 1
```

检查消息中是否有日期：

* **带有日期**：上限会在该日期的 00:00 UTC 重置
* **没有日期**：您的上限为 \$0，或您的网关运行的版本早于 v2.1.225

消息中的任何其他文本都是您的网关操作员的说明。

在网关服务器上从 v2.1.225 到 v2.1.319 期间，消息会指明上限的期间和重置时间，如 `spend limit reached (daily; resets 2026-08-09 00:00 UTC)`。

**要做什么：**

* 如果消息带有日期，请等待重置，或如果消息包含操作员的说明，请遵循该说明
* 如果消息没有日期、日期过后您仍被阻止，或您经常达到上限，请要求您的网关操作员提高上限

另一条网关消息 `This request exceeds your group's budget` 表示您所在组的[共享预算](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#pooled-budget-order)已用完。请按照其中列出的步骤操作：

```text theme={null}
This request exceeds your group's budget. Ask your organization's admins to raise it, or try again after it resets on November 1 at 00:00 UTC.
```

一条相关消息 `spend limit unavailable` 意味着网关无法读取其支出记录，并作为预防措施而不是超过您的上限而阻止了请求。它通常会自行清除；如果它持续存在，请告诉您的网关操作员。

### Credit balance is too low

您的 Console 组织已用完预付额度，或 Claude Code 使用 Console API 密钥发送您的请求，而您打算使用您的订阅。

```text theme={null}
Credit balance is too low
Credit balance too low · Add funds: https://platform.claude.com/settings/billing
```

**要做什么：**

* 如果您有 Pro、Max、Ultra、Team 或 Enterprise 套餐并看到这个，运行 `/status` 并检查 `API key` 行。环境中已批准的 `ANTHROPIC_API_KEY` 通过该密钥而不是您的订阅路由请求。在当前 shell 中取消设置它并从您的 shell 配置文件中删除它，然后重新启动 `claude`。如果您还没有使用您的订阅登录，运行 `/login`。
* 在 [platform.claude.com/settings/billing](https://platform.claude.com/settings/billing) 添加额度，并考虑在那里启用自动充值，以便余额在达到零之前重新填充
* 在 Console 中设置每个工作区的支出上限，以防止单个项目耗尽组织余额。请参阅 [有效管理成本](https://code.claude.com/docs/zh-CN/costs.md)。

### Could not update your spend limit

服务器拒绝了您所做的支出限额更改。

```text theme={null}
Could not update your spend limit: <reason from the server>
```

如果某个失败（例如连接断开）没有附带服务器提供的原因，您会看到通用的 `Could not update your spend limit` 消息。在 v2.1.216 之前，Claude Code 为每个失败显示通用形式。

如果您删除该限制，在 v2.1.327 或更高版本上，通用形式以 `Could not remove your spend limit` 开头。

**要做什么：**

* 如果消息包含原因，选择满足它的限制，例如较低的金额
* 如果消息仅显示通用形式，重试；失败可能是暂时的
* 如果更改持续失败，改为从浏览器中的 [claude.ai billing settings](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans) 进行

## 身份验证错误

这些错误表示 Claude Code 无法向 API 证明您的身份。您可以随时运行 `/status` 查看当前生效的凭据。

### Not logged in

此会话没有可用的有效凭据。

```text theme={null}
Not logged in · Please run /login
```

在由 Claude Desktop 应用运行的会话中（例如 Code 标签页或 Cowork），消息显示为 `Authentication required · Sign in again to continue`，您需要在应用中重新登录。

如果您在另一个使用相同[配置目录](https://code.claude.com/docs/zh-CN/claude-directory.md)的 Claude Code 窗口中使用 claude.ai 账户登录，显示此消息的交互式会话会自动开始使用该登录。您无需重启会话。

在 macOS 上的 v2.1.286 之前版本中，您在另一个窗口登录后，该会话可能仍会继续显示此消息。在这些版本中，请重启显示此消息的会话。

**解决方法：**

* 运行 `/login`，使用您的 Claude 订阅或 Console 账户进行身份验证
* 如果您原本希望通过环境变量进行身份验证，请确认在启动 `claude` 的 shell 中已设置并导出 `ANTHROPIC_API_KEY`
* 对于无法进行交互式登录的 CI 或自动化场景，请配置一个在启动时获取密钥的 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 脚本
* 如果有人重新登录同一个 claude.ai 账户和组织时，`claude -p` 作业因此消息而退出，请更新执行该登录的 Claude Code。在 v2.1.318 之前，Claude Code 会在该登录过程中、保存新登录之前删除已存储的登录。
* 请参阅[身份验证优先级](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence)，了解存在多个凭据时 Claude Code 使用哪一个

如果系统反复提示您登录，请参阅[未登录或令牌已过期](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#not-logged-in-or-token-expired)，了解系统时钟检查以及 macOS 凭据存储的恢复步骤。

### Could not resolve authentication method

会话在没有任何凭据的情况下到达了 API 客户端。如果交互式运行、`-p` 运行或 Agent SDK 运行显示了 [Not logged in](#not-logged-in)，且其调试日志中包含此字符串，请按照该条目进行处理。

```text theme={null}
Could not resolve authentication method. Expected one of apiKey, authToken, credentials, config, or profile to be set. Or for one of the "X-Api-Key" or "Authorization" headers to be explicitly omitted
```

在 v2.1.174 之前，分配给空闲的预初始化工作进程的后台会话即使已配置有效凭据，也可能以这种方式失败。在 v2.1.176 之前，在被认领前处于空闲状态的云端会话也可能如此。升级即可恢复。

**解决方法：**

* 如果此错误出现在后台会话或云端会话中，且您的凭据已经配置好，请升级到 v2.1.176 或更高版本
* 确认 `ANTHROPIC_API_KEY`、`CLAUDE_CODE_OAUTH_TOKEN` 或您的云服务提供商凭据已在启动工作进程的环境中设置，而不仅仅是在您的交互式 shell 中设置
* 对于 Agent SDK，请参阅[快速入门中的身份验证设置](https://code.claude.com/docs/zh-CN/agent-sdk/quickstart.md#setup)
* 在同一环境中的交互式会话里运行 `/status`，确认解析到的是哪个凭据来源

### Invalid API key

`ANTHROPIC_API_KEY` 环境变量或 `apiKeyHelper` 脚本返回了一个被 API 拒绝的密钥，或者 Claude Code 在发送前拦截了来自 `ANTHROPIC_API_KEY` 的密钥。

```text theme={null}
Invalid API key · Fix external API key
```

如果消息在 `Fix external API key` 之后还附有一段描述，例如 `Invalid X-Api-Key header value from ANTHROPIC_API_KEY: it contains a line break at character 41 (120 characters on 2 lines).`，则说明 API 从未收到该密钥。Claude Code 发现了一个 HTTP 标头无法承载的字符，并在发送前停止了请求。请参阅[请求标头值无效](#invalid-request-header-value)，了解如何解读该描述并修正该值。

**解决方法：**

* 检查是否有拼写错误，并在 [Console](https://platform.claude.com/settings/keys) 中确认该密钥未被撤销
* 在同一个 shell 中运行 `env | grep ANTHROPIC`，或在 PowerShell 中运行 `Get-ChildItem Env:ANTHROPIC*`。direnv、dotenv shell 插件以及 IDE 终端等工具可能会从项目中的 `.env` 文件加载过时的密钥，而您并未显式设置它。
* 取消设置 `ANTHROPIC_API_KEY` 并运行 `/login`，改用订阅身份验证
* 如果密钥来自 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 脚本，请直接运行该脚本，确认它在 stdout 上输出了有效的密钥
* 运行 `/status`，确认 Claude Code 实际使用的是哪个凭据来源

### Your apiKeyHelper script is failing

Claude Code 运行了您 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 设置中的命令，但没有获得密钥。没有密钥时，请求会携带占位凭据到达 API，API 会以 `401` 拒绝它。终端中的面板会显示发生了以下哪种情况：

* 命令以错误退出或超时
* 命令没有向 stdout 输出任何内容
* 命令输出了密钥以外的内容，例如登录横幅或日志行。面板会显示 `returned output that cannot be used as an API key` 并说明问题所在，但不会重复输出内容。在 v2.1.227 之前，Claude Code 会在去除首尾空白后发送命令输出的任何内容。

```text theme={null}
Your apiKeyHelper script is failing · This usually means you need to re-authenticate with your provider · Run /status to see the script's error output
```

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，stderr 也会带有具体原因，前缀为 `apiKeyHelper failed:`。

在显示此消息之前，Claude Code 会重新运行脚本并最多再重试请求两次，因此失败会在三次尝试内显现。在 v2.1.208 之前，Claude Code 会用完全部[重试预算](#automatic-retries)，用占位凭据反复重新发送请求，然后报告一个通用的 `401` 身份验证错误，而不是脚本失败。

此时运行 `/login` 没有帮助：只要该设置存在，helper 的输出就[优先于](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence)已保存的登录。

**解决方法：**

* 在您的 shell 中直接运行 `apiKeyHelper` 中配置的命令，以复现该失败
* 如果命令报告会话已过期，请向您的凭据提供方重新进行身份验证，例如重新登录您的 SSO 或密钥保管库
* 修正命令，使其只向 stdout 输出密钥（一个由可打印 ASCII 字符组成、最多 16,384 个字符的单一令牌），并以退出码 0 退出。请参阅[使用 apiKeyHelper 轮换凭据](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md#rotate-credentials-with-apikeyhelper)了解可用的设置方式。
* 运行 `/status` 查看失败情况，并确认 `apiKeyHelper` 是当前生效的凭据来源。`apiKeyHelper` 行会显示 `Failing` 以及上一次失败的详细信息，例如退出码和命令的错误输出，并会在下一次成功运行后消失。在 v2.1.274 之前，`/status` 只显示凭据来源，不显示失败情况。

### Claude Code didn't send your claude.ai login

这些消息表示 Claude Code 拒绝了您的请求，并且没有发送您的 claude.ai 登录信息：

```text theme={null}
Your organization's settings need an update. Ask your administrator to fix the API key helper configuration.
Couldn't load your organization's settings. Check your connection, then restart Claude Code.
Restart Claude Code to finish signing in.
```

**处理方法：**

* `Your organization's settings need an update`：请您的管理员修复 API key helper 配置
  * 要告诉管理员您的机器有哪些托管来源，请在 Claude Code 提示符处运行 `/status` 并复制 [`Setting sources` 行](https://code.claude.com/docs/zh-CN/managed-settings#read-the-source-in-/status)。如果出现 `Skipped sources` 或 `Partly applied sources` 行，也一并复制
  * 如果您负责管理这些设置，且 helper 位于机器的托管设置文件或 MDM 策略中，请参阅[当机器的 `apiKeyHelper` 未生效时](https://code.claude.com/docs/zh-CN/server-managed-settings#machine-apikeyhelper-not-in-effect)
* `Couldn't load your organization's settings`：检查网络连接，然后重启 Claude Code。如果重启后消息再次出现，请告知您的管理员
* `Restart Claude Code to finish signing in`：重启 Claude Code

在 v2.1.315 之前，被拒绝的提示词或文件上传会输出一条以 `Claude Code didn't send your claude.ai login` 开头的消息。

### 请求标头值无效

Claude Code 即将作为请求标头发送的某个值包含 HTTP 标头无法承载的字符：换行符、NUL 字节，或 `U+00FF` 以上的字符（例如弯引号或零宽空格）。Claude Code 会在发送任何内容之前停止请求，并指出需要修正的变量或设置。常见原因是从文档或聊天中粘贴的凭据带有不可见字符或多余的换行符。

当 Claude Code 直接或通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)向 Claude API 发送请求时，会执行此检查。在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md) 等第三方云服务提供商上，Claude Code 不会在发送前执行此检查。

```text theme={null}
Invalid auth token · Fix external auth token
Invalid ANTHROPIC_CUSTOM_HEADERS · Fix the environment variable
Invalid request header from the environment · Fix the environment variable
```

消息的第一部分取决于错误值的来源：

* `Invalid auth token`：来自 [`ANTHROPIC_AUTH_TOKEN`](https://code.claude.com/docs/zh-CN/env-vars) 或 [`CLAUDE_CODE_OAUTH_TOKEN`](https://code.claude.com/docs/zh-CN/env-vars) 的 bearer 令牌
* `Invalid ANTHROPIC_CUSTOM_HEADERS`：您在 [`ANTHROPIC_CUSTOM_HEADERS`](https://code.claude.com/docs/zh-CN/env-vars) 中设置的标头名称或值。描述会指出出错的是第几个 `Name: Value` 对，例如 `distinct header 2 of 3 parsed from ANTHROPIC_CUSTOM_HEADERS`，但不会重复名称或值，因为两者都是您自己设定的。
* `Invalid request header from the environment`：Claude Code 从另一个环境变量（例如 `CLAUDE_AGENT_SDK_CLIENT_APP`）复制到请求标头中的值。描述会指出需要修正的变量。

此检查捕获到的错误 `ANTHROPIC_API_KEY` 会被 Claude Code 报告为 [Invalid API key](#invalid-api-key)，并附带同样的尾部描述。错误的已保存 `/login` 凭据则会被报告为 [Not logged in](#not-logged-in)；运行 `/login` 保存一个新的凭据即可。[`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 脚本的输出永远不会进入此检查：Claude Code 在脚本运行时就会对其进行验证，HTTP 标头无法承载的输出会以 [Your apiKeyHelper script is failing](#your-apikeyhelper-script-is-failing) 的形式失败。

在第二个 `·` 之后，消息会描述问题，完整示例如下：

```text theme={null}
Invalid auth token · Fix external auth token · Invalid Authorization header value from ANTHROPIC_AUTH_TOKEN: it contains a line break at character 41 (120 characters on 2 lines).
```

位置按字符计数，从 1 开始。描述由固定短语和字符计数组成，因此永远不会包含值本身。只有当问题字符是众所周知的不可见字符或排版字符（例如字节顺序标记、零宽空格或弯引号）时，描述才会指出该字符，其他字符一律报告为 `a non-ASCII character`。

**解决方法：**

* 重新设置消息中指出的变量或设置，手动重新输入所报告位置附近的字符，而不是再次从同一来源粘贴
* 对于 `ANTHROPIC_CUSTOM_HEADERS`，每行保留一个 `Name: Value` 对，并重写消息所指出的那一对
* 运行 `/status`，确认当前生效的凭据来源

### This organization has been disabled

API 拒绝了请求，因为 Claude Code 发送的凭据属于一个已被禁用的组织。

```text theme={null}
Your ANTHROPIC_API_KEY belongs to a disabled organization · Unset the environment variable to use your subscription instead
Your ANTHROPIC_API_KEY belongs to a disabled organization · Update or unset the environment variable
API Error: 400 ... This organization has been disabled.
```

需要检查的凭据取决于消息的开头：

* **`Your ANTHROPIC_API_KEY`**：检查 `ANTHROPIC_API_KEY` 变量中是否有旧密钥，例如来自以前雇主或项目的密钥
* **`API Error: 400`**：检查您的其他凭据，例如已保存的登录或 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 密钥

如果您在 shell profile 中导出 `ANTHROPIC_API_KEY` 环境变量，或从 `.env` 加载它，您的请求可能会使用该密钥，而不是有效的订阅。解析顺序请参阅[身份验证优先级](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence)。

**解决方法：**

如果消息包含 `to use your subscription instead`，请在 shell 中取消设置该变量并重新启动：

> [tab] macOS/Linux
>
> ```bash theme={null}
> unset ANTHROPIC_API_KEY
> claude
> ```

> [tab] Windows PowerShell
>
> ```powershell theme={null}
> Remove-Item Env:ANTHROPIC_API_KEY
> claude
> ```

检查 `~/.zshrc`、`~/.bashrc` 或 `~/.profile` 中的 `export ANTHROPIC_API_KEY=...` 行并将其删除，使更改永久生效。在 Windows 上，检查位于 `$PROFILE` 的 PowerShell profile 以及用户环境变量中的 `ANTHROPIC_API_KEY`。在 Claude Code 中运行 `/status` 确认当前生效的身份验证方法。

当您取消设置变量后消息再次出现，或消息以其他形式出现时，适用以下修复方法：

* **再次出现相同的消息**：从您加载的所有 `.env` 文件以及[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)的 `env` 块中删除 `ANTHROPIC_API_KEY`
* **消息显示 `Update or unset`**：Claude Code 没有找到可回退使用的 claude.ai 登录。在 shell 中取消设置该密钥并在会话中运行 `/login`，或者将密钥替换为来自有效 Console 组织的密钥。在 [bare 模式](https://code.claude.com/docs/zh-CN/headless.md#start-faster-with-bare-mode)下，请替换密钥。
* **消息以 `API Error: 400` 开头**：在会话中运行 `/status` 查看正在使用的凭据，然后替换它。对于已保存的登录，请使用其他账户登录或联系支持团队。

### Your organization has disabled API key authentication

此消息需要 Claude Code v2.1.169 或更高版本。您的 Console 组织管理员已关闭 API 密钥身份验证，因此 API 会拒绝 Claude Code 发送的密钥。`·` 之后的恢复提示因密钥来源而异：

```text theme={null}
Your organization has disabled API key authentication · Run /login to sign in with your claude.ai account
Your organization has disabled API key authentication · Unset ANTHROPIC_API_KEY to use your claude.ai account instead
Your organization has disabled API key authentication · Unset ANTHROPIC_API_KEY and run /login to sign in with your claude.ai account
Your organization has disabled API key authentication · Unset the apiKeyHelper setting and run /login to sign in with your claude.ai account
Your organization has disabled API key authentication · Sign in again with your claude.ai account
```

最后一种形式出现在由 Claude Desktop 应用运行的会话中（例如 Code 标签页或 Cowork），此时您需要在应用中重新登录。

环境变量和 `apiKeyHelper` 优先于 `/login`，因此只要其中任何一个仍在提供密钥，单独运行 `/login` 是没有帮助的。请参阅[身份验证优先级](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence)。

**解决方法：**

* 如果消息中提到 `ANTHROPIC_API_KEY`，请在当前 shell 中取消设置它，并将其从 shell 配置文件或 `.env` 文件中删除，然后重新启动 `claude`
* 如果消息中提到 `apiKeyHelper`，请从您的 `settings.json` 中删除 [`apiKeyHelper`](https://code.claude.com/docs/zh-CN/settings-reference#apikeyhelper) 设置
* 运行 `/login`，使用您的 claude.ai 账户登录
* 之后运行 `/status`，确认当前生效的凭据是您的订阅而不是 API 密钥
* 如果您的自动化流程需要 API 密钥身份验证，请让组织管理员在 Console 中重新启用它

### Your organization has disabled Claude subscription access

此消息表示 API 不接受您所在 Claude 组织的订阅登录：

```text theme={null}
Your organization has disabled Claude subscription access for Claude Code · Use an Anthropic API key instead, or ask your admin to enable access
```

您无法通过本地设置、环境变量或 CLI 标志重新开启订阅访问。

Agent SDK 和 `-p` 非交互模式会将其呈现为 `oauth_org_not_allowed` 错误代码。

**解决方法：**

* 请管理员为您的组织启用 Claude Code 访问权限
* 改用 Console API 密钥而不是订阅进行身份验证。设置方法请参阅 [Claude Console 身份验证](https://code.claude.com/docs/zh-CN/authentication.md#claude-console-authentication)。
* 如果您是管理员但找不到启用访问的选项，请联系 [Anthropic 支持](https://support.claude.com)

### Scheduled tasks are off for your organization

您的组织已关闭[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)，因此您无法创建或运行它们。来自 claude.ai 的消息会将其称为 scheduled tasks 或 routines，后面跟着一句关于您的管理员的说明：

```text theme={null}
Scheduled tasks are off for your organization. …
Routines are off for your organization. …
```

您无法通过本地设置、环境变量或 CLI 标志启用它们。

**解决方法：**

* 询问您的 Team 或 Enterprise Owner 能否在 [**Organization settings > Capabilities > Remote sessions**](https://claude.ai/admin-settings/capabilities) 中开启标记为 **Scheduled tasks** 的开关

### Remote Control 需要 Anthropic API

该会话没有直接与 Anthropic API 通信，而这是 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 所必需的。

```text theme={null}
Remote Control is only available when using Claude via api.anthropic.com. CLAUDE_CODE_USE_BEDROCK is set, so this session is using Amazon Bedrock — unset it (or run in a shell without it) to use Remote Control.
```

第二句话解释了是什么让会话绕开了 Anthropic API；在 v2.1.219 之前，消息只有第一句话。根据原因不同，消息会指出：

* 某个 `CLAUDE_CODE_USE_*` 提供商变量，例如用于 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md) 的 `CLAUDE_CODE_USE_BEDROCK` 或用于 [Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 的 `CLAUDE_CODE_USE_VERTEX`
* [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 指向 `api.anthropic.com` 以外的主机，例如 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)或代理，即使您使用 claude.ai 登录也是如此；在 v2.1.196 之前，自定义 base URL 不会阻止 Remote Control
* 设置了 `ANTHROPIC_UNIX_SOCKET`，因此会话通过本地套接字而不是发往 `api.anthropic.com` 来发送请求
* 通过 `/login` 完成的企业[云网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)登录，它不支持 Remote Control，也没有可以取消设置的变量

**解决方法：**

* 取消设置消息中指出的变量（例如 `CLAUDE_CODE_USE_BEDROCK` 或 `ANTHROPIC_BASE_URL`）并重启会话，或从直接与 Anthropic API 通信的会话中启动 Remote Control
* 如果该变量并未在您的 shell 中设置，请检查您[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中的 `env` 键，它会将环境变量应用到每个会话
* 关于此消息及其他 Remote Control 启动消息，请参阅[排除 Remote Control 故障](https://code.claude.com/docs/zh-CN/remote-control.md#troubleshooting)

### Remote Control 无法刷新您的登录

Claude Code 使用短期凭据运行实时的 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 连接，这些凭据是它借助您已保存的 claude.ai 登录获取和续期的。当 claude.ai 不再接受该登录，或者 Claude Code 已没有任何已保存的登录时，Claude Code 会停止 Remote Control，需要您重新登录。这两种失败都可能发生在 Claude Code 仍在连接时，也可能发生在之后续期凭据时。

当 Claude Code 请求登录服务刷新您已保存的登录却没有得到响应时，它会保持 Remote Control 运行，并在连接的当前凭据仍然有效期间再次尝试刷新。当 Claude Code 无法访问登录服务、请求超时，或服务失败但并未拒绝您的登录时，刷新就会得不到响应。如果在该凭据过期时登录服务仍未响应，Claude Code 会停止 Remote Control 并报告 `OAuth token refresh failed`。

当 Claude Code 停止 Remote Control 时，它会在警告以及一条以 `Remote Control disconnected` 开头的会话记录行中显示原因。您的本地会话会在没有 Remote Control 的情况下继续运行。本节涵盖以下消息行：

```text theme={null}
Remote Control disconnected — Claude.ai login expired — run /login to restore Remote Control
Remote Control disconnected — Claude.ai login expired — run /login, then /remote-control
Remote Control disconnected — Claude.ai login was rejected — run /login, then /remote-control
Remote Control disconnected — OAuth token unavailable — run /login to restore Remote Control
Remote Control disconnected — OAuth token refresh failed — run /login to re-authenticate
Remote Control disconnected — JWT refresh failed: no OAuth token — run /login
Remote Control disconnected — Signed out of Claude — run /login, then /remote-control
```

Claude Code 会在消息中间部分说明原因：

* `Claude.ai login expired` 和 `Claude.ai login was rejected`：claude.ai 不再接受您已保存的登录令牌，因为它已过期或被撤销
* `OAuth token unavailable`：当连接的凭据到期需要续期时，Claude Code 没有已保存的登录令牌
* `OAuth token refresh failed`：Claude Code 重新连接时，claude.ai 拒绝了您已保存的登录令牌，且刷新令牌没有产生新令牌
* `JWT refresh failed: no OAuth token`：Claude Code 找不到可用于续期的已保存登录令牌
* `Signed out of Claude`：您在这台机器上退出了登录，例如在另一个终端中运行了 `/logout`，因此 Claude Code 已没有可用于续期连接的已保存登录

**解决方法：**

* 运行 `/login` 重新登录
* 运行 `/remote-control` 重新连接会话。以 `run /login to restore Remote Control` 结尾的消息不需要此步骤：您登录后 Claude Code 会自动重新连接。

在 v2.1.224 之前，`OAuth token refresh failed — run /login to re-authenticate` 显示为 `OAuth token refresh failed — re-authenticate, then re-enable Remote Control`，`JWT refresh failed: no OAuth token — run /login` 显示为 `no OAuth token available for recovery (code <N>)`。`Claude.ai login expired`、`Claude.ai login was rejected` 和 `OAuth token unavailable` 消息是在 v2.1.225 中添加的。

在 v2.1.238 之前，Claude Code 将现在显示为 `Signed out of Claude` 的情况报告为 `JWT refresh failed: no OAuth token — run /login`，并且只要有一次登录刷新未得到响应，就会以 `Claude.ai login expired — run /login to restore Remote Control` 停止 Remote Control。

### Remote Control could not renew this computer's connection

当服务器无法在连接凭据过期之前使用您的 claude.ai 登录对其续期时，运行 [`claude remote-control`](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session) 的终端中会出现此警告。警告的最后一句会说明当前凭据还能使用多长时间，或者说明它已经过期：

```text theme={null}
Remote Control could not renew this computer's connection: claude.ai did not accept the sign-in it uses. Run `claude /login` to sign in again. The connection keeps working for about 26 hours; if it still cannot sign in then, it stops.
```

**解决方法：**

* 如果警告提示您运行 `claude /login`，请在运行服务器的机器上打开另一个终端，在其中运行 `claude /login`，并使用您的 claude.ai 账户登录
* 如果连接的凭据过期后服务器仍然无法登录，它会输出一条包含 `Poll: Authentication failed (401)` 的错误并停止。请按照警告第二句话的说明重新登录，然后在服务器停止的终端中再次运行 `claude remote-control`。

### 由于登录账户已更改，Remote Control 已停止

在 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话期间，当您在这台机器上登录到另一个 claude.ai 账户或组织时，Claude Code 会显示这行消息。这种切换是在 Claude Code 会话之外进行的，例如在另一个终端中运行了 `/login`。

您在通过 `/login` 登录状态下启动的 Remote Control 会话，属于启动时所登录的 claude.ai 账户和组织。

```text theme={null}
Remote Control disconnected — signed-in claude.ai account or organization changed on this machine — run /remote-control to start a session for the current account, or /login to switch back, then /remote-control
```

一旦 claude.ai 确认账户或组织已更改，Claude Code 就会停止 Remote Control 会话。您的本地会话会在没有 Remote Control 的情况下继续运行。

**解决方法：**

* 运行 `/remote-control`，在当前账户或组织下启动新的 Remote Control 会话
* 如需切换回去，请运行 `/login` 并重新登录之前的账户或组织，然后运行 `/remote-control`。

在 v2.1.234 之前，当您在 Claude Code 会话之外切换到其他账户或组织时，Claude Code 不会察觉。Claude Code 会保持 Remote Control 会话连接，直到之后某个发往 Remote Control 服务器的请求以 `Remote Control server rejected the request (HTTP 404)` 失败。该失败可能在切换后数小时才出现。

### 由于运行会话的应用已退出登录或切换了账户，Remote Control 已停止

当 Claude 桌面应用或 IDE 托管您的会话时，Claude Code 会从该应用而不是从 `/login` 获取登录令牌。当 claude.ai 拒绝该令牌时，Claude Code 会向应用请求新令牌。如果应用回复它已退出登录，或者现在登录的是另一个 Claude 账户，Claude Code 会结束 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 会话，并向应用发送以下消息行之一：

```text theme={null}
Remote Control stopped — the app running this session is now signed in to a different Claude account
Remote Control stopped — the app running this session is signed out of Claude. Sign in there, then turn Remote Control back on
```

您的本地会话会在没有 Remote Control 的情况下继续运行。

**解决方法：**

* 如果应用已退出登录，请在应用中重新登录，然后在应用中重新打开 Remote Control
* 如果应用切换了账户，Claude Code 无法在新账户下继续已结束的会话。请在该账户下启动新的 Remote Control 会话。

在 v2.1.238 之前，这两种情况下 Claude Code 都会向应用发送[Remote Control 无法刷新您的登录](#remote-control-couldnt-refresh-your-login)中列出的 `run /login` 消息。

### OAuth 令牌已撤销或已过期

您保存的登录信息已失效。

如果已保存的登录信息在刷新失败后已被清除，请改为参阅 [Login expired](#login-expired)。如果您使用 [`CLAUDE_CODE_OAUTH_TOKEN`](https://code.claude.com/docs/zh-CN/env-vars) 中的长期令牌进行身份验证，当该令牌过期或被撤销时，您也会看到相同的消息。

```text theme={null}
OAuth token revoked · Please run /login
Please run /login · API Error: 401 OAuth access token has expired ...
```

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)（`-p`）和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中，消息如下，结构化错误代码为 `authentication_failed`：

```text theme={null}
Failed to authenticate: OAuth token revoked. Please log in again or contact your administrator.
Failed to authenticate: OAuth token revoked. Set CLAUDE_CODE_OAUTH_TOKEN to a new token from `claude setup-token`, or unset it and run `claude auth login`.
Failed to authenticate. API Error: 401 OAuth access token has expired ...
```

在 v2.1.287 之前，非交互模式和 Agent SDK 中的撤销消息为 `Your account does not have access to Claude. Please login again or contact your administrator.`

**解决方法：**

* 在 Claude Code 提示符下运行 `/login` 重新登录
* 如果您的 `-p` 命令或 Agent SDK 程序使用已保存的登录，请在同一环境中运行 `claude`，完成 `/login`，然后再次运行该命令或程序。对于无法交互式登录的自动化场景，请使用 [`ANTHROPIC_API_KEY`](https://code.claude.com/docs/zh-CN/env-vars) 进行身份验证，或[使用 `claude setup-token` 生成长期令牌](https://code.claude.com/docs/zh-CN/authentication#generate-a-long-lived-token)。
* 如果您使用 `CLAUDE_CODE_OAUTH_TOKEN` 环境变量进行身份验证，在请求以 401 失败后，Claude Code 会继续发送您设置的值，而不会切换到已存储登录的令牌。[`/status`](https://code.claude.com/docs/zh-CN/commands) 会将此凭据显示为一个 `Auth token` 行，内容为 `CLAUDE_CODE_OAUTH_TOKEN`。请使用 [`claude setup-token`](https://code.claude.com/docs/zh-CN/authentication#generate-a-long-lived-token) 生成新令牌并用它重启，或取消设置该变量并运行 `/login`。在 v2.1.225 之前，Claude Code 可能会在会话中途用已存储登录的短期访问令牌替换该变量的值，一旦该令牌过期，会话就会再次因 401 错误而失败。
* 如果每次启动都反复提示您登录，请参阅[故障排除](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#not-logged-in-or-token-expired)中的系统时钟检查和 macOS 凭据存储恢复步骤
* 对于其他失败，包括 `403 Forbidden` 和 OAuth 浏览器问题，请参阅[登录和身份验证](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#login-and-authentication)

### API Error: 401 Invalid authentication credentials

API 识别了您凭据的格式，但拒绝了其背后的账户或组织。当凭据最近被撤销、组织被停用或移除了您的访问权限，或账户本身被停用时，Anthropic 会返回此消息，因此原因并不是令牌过期。该凭据可能是您已保存的登录，也可能是已批准的 `ANTHROPIC_API_KEY`，两者的修复方法不同，因此请先运行 `/status` 查看当前生效的是哪一个。

```text theme={null}
Please run /login · API Error: 401 Invalid authentication credentials
```

**解决方法：**

* 如果 `/status` 显示一个未标记为未使用的 `API key` 行，说明已批准的 [`ANTHROPIC_API_KEY`](https://code.claude.com/docs/zh-CN/authentication#authentication-precedence) 是当前生效的凭据，并且优先于您的登录，因此 `/login` 不会替换它。请在 Claude Console 中轮换该密钥，或通过运行 `unset ANTHROPIC_API_KEY`（在 PowerShell 中为 `Remove-Item Env:ANTHROPIC_API_KEY`）回退到您的订阅。
* 如果 `/status` 只显示您的登录，请运行一次 `/login`。如果凭据已被撤销，新的登录会替换它。
* 如果同一登录账户再次出现相同消息，说明该账户或组织已不再活跃。请检查 `/status` 报告的账户和组织，并请您的组织管理员恢复访问权限。
* 如果 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 指向 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)，`401` 之后的文本是您网关的消息而不是 Anthropic 的消息，`/login` 不会改变它。请改为修正网关所需的凭据。
* 如果您的网关已获得其所需的凭据，但每个请求仍以 `401` 失败，请检查网关及其上游是否接受[工具搜索](https://code.claude.com/docs/zh-CN/mcp.md#tool-search-through-a-gateway)字段。默认情况下，Claude Code 会发送 `defer_loading` 工具字段和 `tool_reference` 块，以及启用它们的 `anthropic-beta` 标头。在 v2.1.304 之前，在网关之后工具搜索默认关闭，除非您通过 `ENABLE_TOOL_SEARCH` 将其打开。

### Login expired

Claude Code 尝试续期您已保存的 claude.ai 登录信息，但 OAuth 服务拒绝了已存储的刷新令牌，因此 Claude Code 清除了已保存的凭据。在没有[其他已保存凭据](https://code.claude.com/docs/zh-CN/authentication.md#after-the-login-expires)的情况下，模型请求随后会以此消息停止：

```text theme={null}
Login expired · Please run /login
```

您也可能会看到 `Login expired · Sign in again to continue`。

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)（`-p`）和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中，消息如下，结构化错误代码为 `authentication_failed`：

```text theme={null}
Failed to authenticate: OAuth session expired and could not be refreshed
```

如果登录达到了时间限制，在 Claude Code v2.1.318 或更高版本中，`/login` 和非交互模式下的消息会改为显示 `reached its time limit`。

对于以 `or re-authenticate your Anthropic profile` 结尾的 `Login expired` 消息，请参阅 [Anthropic profile login expired](#anthropic-profile-login-expired)。

当续期因账户本身被暂停而失败时，Claude Code 会改为显示 [Your account is on hold](#your-account-is-on-hold)。

**解决方法：**

* 运行 `/login` 重新登录。
* 如果您在另一个 Claude Code 窗口中使用 claude.ai 账户登录，请参阅 [Not logged in](#not-logged-in)，了解此会话何时会自动开始使用该登录。
* 在非交互模式下，请在同一环境中运行 `claude`，完成 `/login`，然后重新运行您的命令。对于无法交互式登录的自动化场景，请使用 `ANTHROPIC_API_KEY` 进行身份验证，或[使用 `claude setup-token` 生成长期令牌](https://code.claude.com/docs/zh-CN/authentication#generate-a-long-lived-token)。
* 如果登录一直失败，请参阅[登录和身份验证](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#login-and-authentication)

### Could not refresh your login because another Claude Code process is refreshing it

此消息并不表示您的登录被拒绝。您已保存的 claude.ai 登录已过期，需要续期。同一台机器上的另一个 Claude Code 进程持有共享的刷新锁，或者该进程已退出但遗留了该锁，在此会话等待期间刷新没有任何进展。Claude Code 会在发送前停止请求：

```text theme={null}
Could not refresh your login because another Claude Code process is refreshing it (or exited mid-refresh) · Try again in a minute; if it keeps happening, close other Claude Code windows or sign in again with /login
```

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)（`-p`）和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中，消息如下，结构化错误代码为 `server_error`：

```text theme={null}
Failed to refresh OAuth token: another Claude Code process is refreshing it or exited mid-refresh. This is usually transient; retry in a minute, and if it persists close other Claude Code processes or sign in again
```

**解决方法：**

* 一分钟后重试。如果另一个进程先完成了刷新，此会话会使用续期后的登录。
* 如果消息反复出现，请关闭其他 Claude Code 窗口和进程，然后重试。
* 如果在没有其他 Claude Code 进程运行的情况下仍出现该消息，请运行 `/login`。重新登录不会等待刷新锁。

### Could not refresh your login: the disk that holds the Claude Code config directory is full

请释放存放 Claude Code 配置目录的磁盘上的空间，然后再次发送您的消息。磁盘已满时重新登录没有帮助，因为新的登录无法被保存。除非您设置了 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars)，否则配置目录为您主目录中的 `~/.claude`。

```text wrap theme={null}
Could not refresh your login: the disk that holds the Claude Code config directory (~/.claude by default), or your disk quota on it, is full · Delete files you no longer need on that disk, then try again · Signing in again won't help
```

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)（`-p`）和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中，消息如下：

```text wrap theme={null}
Failed to refresh OAuth token: the disk that holds the Claude Code config directory (~/.claude by default), or your disk quota on it, is full. Delete files you no longer need on that disk and retry; signing in again won't help
```

**解决方法：**

* 对于脚本，请重新运行其 `claude -p` 命令
* 如果磁盘已显示有可用空间，磁盘配额或 inode 耗尽也会产生相同的消息。请删除您自己在该磁盘上的文件。如果消息再次出现，请删除大量小文件而不是少数几个大文件，因为无论文件大小如何，每个文件都占用一个 inode。

### Couldn't save your login

您已使用 claude.ai 登录，但 Claude Code 无法将登录保存到其凭据存储中，因此登录未完成。在 macOS 上，如果 Claude Code 在同一会话中已经读取或保存过登录钥匙串中的凭据，之后钥匙串被锁定（例如在睡眠或空闲时），就可能发生这种情况。

```text theme={null}
Couldn't save your login. If your Mac's keychain is locked, unlock it and log in again.
Couldn't save your login. Try logging in again.
```

第一种形式出现在 macOS 上，第二种形式出现在其他所有平台上。暂时性的凭据存储失败（例如超时或存储无法读取）也会产生同样的消息。

**解决方法：**

* 在 macOS 上，解锁登录钥匙串，然后再次运行 `/login`
* 在其他平台上，再次运行 `/login`
* 如果登录仍然无法保存，请参阅[未登录或令牌已过期](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#not-logged-in-or-token-expired)，了解钥匙串解锁命令和其他凭据存储恢复步骤

### Sign in again to take your previous account or API key off the config file

登录后出现此警告，表示您之前登录过的任何账户可能仍存储在 [`~/.claude.json`](https://code.claude.com/docs/zh-CN/claude-directory#ce-claude-json) 中：

```text theme={null}
Sign in again to take your previous account or API key off the config file.
```

如果在 Linux 或 Windows 上通过 Console 登录创建了 API 密钥，该 API 密钥也可能仍在 `~/.claude.json` 中。

**解决方法：**

* 在 shell 中运行 `claude auth login` 重新登录。随后 Claude Code 会重试保存操作，将被替换的账户或 API 密钥从文件中移除。

### Your account or API key may still be in the config file

您运行了 `/logout` 或 `claude auth logout`，Claude Code 已让此进程退出登录，但无法确认 [`~/.claude.json`](https://code.claude.com/docs/zh-CN/claude-directory#ce-claude-json) 中不再保存您的账户。原因可能是保存未生效，或者无法读回文件进行检查。

```text theme={null}
Your account or API key may still be in the config file. Run claude auth logout.
```

如果在 Linux 或 Windows 上通过 Console 登录创建了 API 密钥，该 API 密钥也可能仍在 `~/.claude.json` 中。

**解决方法：**

* 在 shell 中运行 `claude auth logout`，再次尝试保存

### Couldn't start the local listener that receives the browser sign-in

来自 `/login`、`claude auth login` 或 `claude setup-token` 的以下每条消息都表示 Claude Code 无法在 `127.0.0.1` 上打开供浏览器返回登录结果的端口。

如果出现以 `The browser can't return the sign-in to Claude Code automatically` 开头的通知，登录会在不使用该端口的情况下继续进行。不会打开浏览器，该通知会显示在一个 URL 上方，您需要在该 URL 处登录：

```text wrap theme={null}
The browser can't return the sign-in to Claude Code automatically. After you sign in, paste the code shown.
```

如果出现包含 `Couldn't start the local listener` 的消息，则登录已停止。例如，当您通过管道向 `claude auth login` 输入内容时就会发生这种情况：

```text theme={null}
Couldn't start the local listener that receives the browser sign-in. Try again.
```

**解决方法：**

* **`The browser can't return the sign-in to Claude Code automatically`**：您无需先修复任何问题。在浏览器中打开通知下方显示的 URL 并登录。浏览器随后会显示一个代码：将其粘贴到 Claude Code 的 `Paste code here >` 提示处，登录即可从那里继续。
* **`Couldn't start the local listener that receives the browser sign-in`**：再次运行相同的命令。如果它以同样的方式停止，请改用令牌或 API 密钥登录，而不是浏览器。或者，如果您是通过管道向 `claude auth login` 输入内容，请在终端中运行它，以便它能接收粘贴的代码。
* **改用令牌或 API 密钥而不是浏览器登录**：如果您使用 claude.ai 订阅，请在可以正常登录的计算机上运行 [`claude setup-token`](https://code.claude.com/docs/zh-CN/authentication#generate-a-long-lived-token)，然后在此计算机上将其输出的令牌设置为 [`CLAUDE_CODE_OAUTH_TOKEN`](https://code.claude.com/docs/zh-CN/env-vars) 环境变量。否则，请将 `ANTHROPIC_API_KEY` 环境变量设置为来自 [Claude Console](https://platform.claude.com/settings/keys) 的密钥。[身份验证优先级](https://code.claude.com/docs/zh-CN/authentication.md#authentication-precedence)说明了 Claude Code 如何在多个凭据之间进行选择。
* **恢复浏览器自动返回**：Claude Code 必须能够在 `127.0.0.1` 上监听。如果它在沙箱中运行，请检查沙箱的策略是否允许监听本地端口，然后重新登录。如果在该环境中监听本应可行但通知仍然出现，请运行 `/feedback`，以便报告中包含您的环境详细信息。

在 v2.1.305 之前，一旦无法打开端口，登录就会立即停止，并且不会显示可用于登录的 URL。例如，消息显示为 `Failed to start OAuth callback server: Failed to start server. Is port 0 in use?`。在这些版本上，请更新 Claude Code 并重新登录，或者改用令牌或 API 密钥而不是浏览器登录。

### Claude login not accepted

您尝试启动一个[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，服务器以 401 拒绝创建它：服务器不接受这台机器发送的 Claude 登录，通常是因为该登录已过期或被撤销。

如果服务器给出了原因，该行的第一部分就是服务器自己的原因。否则，该行显示为：

```text theme={null}
Claude login not accepted · Run /login, then try again
```

**解决方法：**

* 运行 `/login`，完成登录，然后再次启动会话

### Artifacts need a claude.ai login

Claude Code 拒绝了 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) 的发布或读取，因为该会话没有可用于 Artifact 的 claude.ai 登录。

该消息的每种形式都以相同的文字开头，后面跟着的补救措施取决于您的会话如何进行身份验证。没有竞争凭据时，消息显示为：

```text theme={null}
Artifacts need a claude.ai login. Run /login and select "Claude account with subscription", then retry — the "Anthropic Console account" option does not provide claude.ai credentials.
```

**解决方法：**

* 运行 `/login` 并选择 **Claude account with subscription**。**Anthropic Console account** 选项不提供 claude.ai 凭据。
* 当消息指出某个优先级更高的凭据时，例如 `ANTHROPIC_API_KEY`、`apiKeyHelper` 设置或之前的 `/login` 保存的 Console 密钥，请按消息所述将其移除，然后运行 `/login`
* 当消息说明此远程会话通过启动它的机器进行身份验证时，请在那台机器上登录 claude.ai，然后重新连接会话
* 当消息说明凭据由会话的宿主环境注入时，您无法在该会话中更改它；请启动一个已登录 claude.ai 的会话
* 请参阅[可用性](https://code.claude.com/docs/zh-CN/artifacts.md#availability)，了解 Artifact 的其他要求，例如套餐、模型提供商和组织策略

### Administrator policy requires a Cloud gateway sign-in

这台机器上管理员的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)将 [`forceLoginMethod`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginmethod) 设置为 `"gateway"`，或设置了 [`forceLoginGatewayUrl`](https://code.claude.com/docs/zh-CN/settings-reference#forcelogingatewayurl)。除非您通过 `CLAUDE_CODE_USE_BEDROCK` 等变量选择了云服务提供商，否则 Claude Code 只接受 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 登录。您会看到以下两种消息之一：

```text theme={null}
Not signed in to the Cloud gateway — run /login.
```

当会话没有网关登录时，模型请求会以此消息失败，例如因为在该策略下发到这台机器后您还没有运行过 `/login`。

如果这台机器上还存在 Anthropic 签发的凭据，并且托管设置设置了 `forceLoginMethod` 或 `forceLoginOrgUUID`，Claude Code 则会在启动时退出。该凭据可能是 `ANTHROPIC_API_KEY` 或 `ANTHROPIC_AUTH_TOKEN` 变量、`apiKeyHelper` 设置，或之前的 Claude Console 登录保存的 API 密钥。

启动消息会指出会话所配置的凭据、它的设置位置以及移除它的步骤。例如，当您在 shell 中设置了 `ANTHROPIC_API_KEY` 变量时，消息显示为：

```text theme={null}
Administrator policy requires a Cloud gateway sign-in on this machine, but this session is configured with an API key from ANTHROPIC_API_KEY, which a gateway machine does not accept.

To continue: unset ANTHROPIC_API_KEY (or run in a shell without it), then run claude and sign in with /login.
```

**解决方法：**

* 对于 `Not signed in to the Cloud gateway`，请运行 `/login` 并在 **Cloud gateway** 界面上完成登录
* 对于启动消息，请按照消息末尾的步骤移除该凭据
* 如果您认为这台机器不应要求使用网关，请让管理该机器的管理员从其托管设置中移除 `forceLoginMethod` 和 `forceLoginGatewayUrl`

在 v2.1.284 之前，启动消息会列出可能的凭据，而不是指出已配置的那一个。它以 `Administrator policy requires a Cloud gateway sign-in on this machine; the Anthropic-issued credential configured here (ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN, or apiKeyHelper) is not used.` 开头。如果您看到的是这种措辞且无法判断要移除哪个凭据，请更新到 v2.1.284 或更高版本，然后再次启动 `claude`。

在 v2.1.265 上，一个回归问题还会在某些使用 API 密钥、`apiKeyHelper` 或自定义标头进行身份验证的 LLM 网关和代理配置中显示第一条消息，即使机器上没有管理员要求也是如此。请更新到 v2.1.266 或更高版本。您无需更改配置。

在 v2.1.261 之前，在将 `forceLoginMethod` 设置为 `"gateway"` 的机器上，Claude Code 会使用遗留的已保存登录，而不是让模型请求失败，并且会以 `This machine's managed settings require a first-party login` 报告已配置的环境凭据，而不是显示启动消息。

### Your account is on hold

您登录所用的 Claude 账户已被暂停。当 Claude Code 尝试续期您已保存的登录并获知暂停时，会显示第一条消息；当您在浏览器中完成的登录报告暂停时，会显示第二条消息：

```text theme={null}
Your account is on hold and can't use Claude Code. View details or appeal: https://claude.ai/restricted
Your account is on hold and can't sign in to Claude Code. View details or appeal: https://claude.ai/restricted
```

使用同一账户重新登录不会清除该消息，因为暂停针对的是账户而不是登录。在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)（`-p`）和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中，结构化错误代码为 `account_on_hold`。在 v2.1.235 之前，Claude Code 会将被暂停的账户报告为 [Login expired · Please run /login](#login-expired)，而其恢复步骤无法解除暂停。

**解决方法：**

* 打开消息中的链接，查看暂停的详细信息或提出申诉
* 如果您有不受暂停影响的其他 Claude 账户或 API 密钥，可以在暂停解决期间继续工作：使用该账户运行 `/login`，或通过 `ANTHROPIC_API_KEY` 设置该密钥

### Anthropic profile login expired

Claude Code 正在通过某个 Anthropic 凭据配置档案进行身份验证，该配置档案中已保存的登录凭据已过期，且配置档案中没有 Claude Code 可用于续期的刷新凭据。Claude Code 会在本地停止每个请求，且不会重试。

```text theme={null}
Anthropic profile login expired · Re-authenticate your Anthropic profile
Login expired · Run /login to sign in again, or re-authenticate your Anthropic profile
```

**解决方法：**

* 如果消息以 `Login expired` 开头，请运行 `/login` 重新登录
* 要续期由无密钥 Console 登录或 Claude Platform CLI 的 `ant auth login` 写入的配置档案，请在[提供无密钥登录](https://code.claude.com/docs/zh-CN/authentication.md#sign-in-without-an-api-key)的机器上运行 `/login`。选择 Anthropic Console 账户，然后选择 **Sign in with your Console account**。Claude Code 会替换该配置档案中的过期凭据
* 如果您的组织关闭了不使用 API 密钥的登录方式，请改为[切换到 API 密钥](https://code.claude.com/docs/zh-CN/authentication.md#turn-off-sign-ins-without-an-api-key)
* 要续期由其他工具创建的配置档案，请使用该工具重新登录。如果您改为在 `/login` 中选择 **Sign in with your Console account**，Claude Code 会保留该配置档案不变并创建一个 API 密钥
* 如果该配置文件的凭据由管理员预配，请让他们签发一个新的凭据
* 运行 `/status`，确认当前生效的凭据来源和配置文件名称
* 如需停止使用该配置文件，请取消设置 `ANTHROPIC_PROFILE`（如果您设置过），然后以其他方式进行身份验证，例如 `/login` 或 `ANTHROPIC_API_KEY`

消息的开头说明了 Claude Code 是如何找到该配置档案的：

* 当 Claude Code 从您的配置目录中发现该配置档案且其身份验证模式为 `user_oauth` 时，消息以 `Login expired` 开头，并优先提供 `/login`。可用的 `/login` 优先于发现的配置档案，Claude Code 随后会改用您的 claude.ai 账户进行身份验证。从 v2.1.234 到 v2.1.277 之前，这种形式显示为 `Anthropic profile login expired · Run /login to use your claude.ai account instead, or re-authenticate the profile`。在 v2.1.234 之前，Claude Code 在这种情况下也会显示 `Re-authenticate your Anthropic profile` 形式。
* 当您通过 `ANTHROPIC_PROFILE` 选择该配置档案时，消息以 `Anthropic profile login expired` 开头。

只有当当前生效的凭据来自 Anthropic 凭据配置档案时才会出现此消息，该配置档案可以是您通过 `ANTHROPIC_PROFILE` 环境变量选择的、Claude Code 在您的 Anthropic 配置目录中发现的当前配置档案，或者是您[在没有 API 密钥的情况下登录](https://code.claude.com/docs/zh-CN/authentication.md#sign-in-without-an-api-key)时 Claude Code 写入的配置档案。使用 API 密钥、bearer 令牌（例如 `ANTHROPIC_AUTH_TOKEN`）或第三方服务商进行身份验证的会话永远不会看到此消息。

### OAuth 作用域要求

已存储的令牌早于某个新功能所需的权限作用域：

```text theme={null}
OAuth token does not meet scope requirement: user:profile
```

**解决方法：**

* 运行 `/login` 获取具有当前作用域的新令牌。您无需先注销。

### claude.ai rejected the session token

[claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)请求失败，因为 claude.ai 拒绝了来自您 Claude Code 登录的令牌。被拒绝的令牌是您的登录，而不是该连接器在 claude.ai 中自身的授权，因此重新授权连接器并不能解决问题。在 `/mcp` 中，该连接器显示为 `session token rejected`，其详细信息视图显示：

```text theme={null}
claude.ai rejected the session token. Run /login, then reconnect.
```

**解决方法：**

* 运行 `/login` 重新登录
* 从 `/mcp` 重新连接该连接器，或运行 `/mcp reconnect <server>`。在重新登录之前重新连接，连接器会保持相同状态。`/mcp` 面板的 **Reconnect** 选项会报告 `your claude.ai session token was rejected`；而键入的 `/mcp reconnect <server>` 形式会报告重新连接成功，尽管令牌仍然被拒绝。

在 v2.1.222 之前，Claude Code 会将该连接器标记为需要身份验证，这会引导您进入连接器的授权流程，而完成该流程并不能解决此状态。

### MCP server needs you to sign in again

远程 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)在会话中途的工具调用中拒绝了凭据，例如因为登录或令牌已过期，或者因为令牌缺少该工具所需的权限。

对于您从 Claude Code 登录的服务器（包括 claude.ai 连接器），消息内容如下：

```text theme={null}
MCP server "<name>" needs you to sign in again (run /mcp to re-authenticate)
```

运行 `/mcp`，选择该服务器，然后从其菜单中重新登录。

对于配置了 [`headersHelper`](https://code.claude.com/docs/zh-CN/mcp#use-dynamic-headers-for-custom-authentication) 脚本的服务器，Claude Code 在显示以下消息之前已经重新运行过该 helper 并重试了一次调用：

```text theme={null}
MCP server "<name>" rejected the credential from its headersHelper (check the helper and run /mcp to reconnect, or to authenticate if the server also uses OAuth)
```

检查该 helper 是否返回服务器接受的凭据，然后从 `/mcp` 重新连接，这会再次运行该 helper。

对于在配置中带有静态 `Authorization` 标头的服务器：

```text theme={null}
MCP server "<name>" rejected the Authorization header in its config (update it, then run /mcp to reconnect)
```

在配置该服务器的位置更新标头值，然后从 `/mcp` 重新连接。

在 Claude Desktop 应用中您机器上的 [Cowork](https://claude.com/docs/cowork/overview) 会话中，这些消息表示 MCP 服务器拒绝了提供给它的凭据。请修复消息中指出的凭据，然后在 Cowork 中启动新的任务或聊天：

```text theme={null}
MCP server "<name>" rejected the credential from its headersHelper (check the helper, then start a new task or chat)
MCP server "<name>" rejected the Authorization header in its config (update it, then start a new task or chat)
```

* **`headersHelper` 凭据被拒绝**：检查辅助脚本返回的凭据是否能被服务器接受，然后在 Cowork 中启动新的任务或聊天
* **`Authorization` 标头被拒绝**：更新该服务器配置中 `headers` 下的 `Authorization` 值，然后在 Cowork 中启动新的任务或聊天

在 v2.1.302 之前，Cowork 会话显示的是 `run /mcp to reconnect` 结尾，尽管 `/mcp` 在那里不可用。如果您在 Cowork 中看到这样的结尾，仍然请检查辅助脚本或更新标头，然后启动新的任务或聊天。在 v2.1.273 之前，登录过期、`headersHelper` 和 `Authorization` 标头这几种情况都显示 `MCP server "<name>" requires re-authorization (token expired)`。

服务器也可能以 HTTP 403 `insufficient_scope` 拒绝工具调用，要求您授权某个作用域，有时该作用域甚至已列在您的令牌中。消息会指出该作用域：

```text theme={null}
MCP server "<name>" needs additional permissions (scope: "<scope>") — run /mcp to re-authenticate
```

运行 `/mcp`，选择该服务器，然后从其菜单中重新进行身份验证。

当服务器的配置既未设置 [`oauth.scopes`](https://code.claude.com/docs/zh-CN/mcp#restrict-oauth-scopes) 也未设置 [`authServerMetadataUrl`](https://code.claude.com/docs/zh-CN/mcp#override-oauth-metadata-discovery) 时，Claude Code 会请求服务器指出的作用域。如果设置了其中任一项，Claude Code 会改为请求该设置中的作用域。如果您固定了 `oauth.scopes`，请在重新进行身份验证之前将缺失的作用域添加到该列表中。

在 v2.1.274 之前，这种情况显示 `needs you to sign in again` 消息；在 v2.1.273 之前，它与其他情况一样显示 `requires re-authorization (token expired)`。

### Couldn't read the stored credentials for MCP server

Claude Code 将您对 OAuth [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)的登录保存在凭据存储中。此消息表示 Claude Code 无法读取该存储，因此对服务器的请求没有运行：

```text theme={null}
Couldn't read the stored credentials for MCP server "<name>", so the request didn't run. If your Mac's keychain is locked, unlock it, then try again.
Couldn't read the stored credentials for MCP server "<name>", so the request didn't run. Try again.
```

您已存储的登录保持不变：在存储可以读取后重试即可，只有当服务器随后要求时才需要重新登录。

在 macOS 上的 [`claude -p`](https://code.claude.com/docs/zh-CN/headless) 或 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 运行中，钥匙串可能在某个请求已经在没有已存储登录的情况下发出之后才变为可读。该请求会以如下消息失败：

```text theme={null}
A request to MCP server "<name>" was sent without your stored credentials, so the server rejected it. The credentials are available now. Try again.
```

**解决方法：**

* 如果消息要求您解锁 Mac 的钥匙串，请在运行 Claude Code 的 shell 会话中运行 [`claude doctor`](https://code.claude.com/docs/zh-CN/cli-reference#cli-commands)，并检查其报告中是否有钥匙串警告：
  * 如果报告列出了以 `macOS Keychain is not writable` 开头的警告，或者您的 shell 中没有 `claude` 命令，请在该 shell 会话中运行以下解锁命令：

    ```bash theme={null}
    security unlock-keychain ~/Library/Keychains/login.keychain-db
    ```

  * 如果报告没有列出钥匙串警告，请跳过解锁命令

* 在您看到消息的地方重试：
  * 对于 `claude -p`，再次运行该命令
  * 在交互式会话中，如果服务器在 `/mcp` 中显示为失败，请从那里重新连接，然后让 Claude 重试
  * 在持续运行的 Agent SDK 应用中，在 TypeScript 中调用 [`reconnectMcpServer()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#methods) 或在 Python 中调用 [`ClaudeSDKClient.reconnect_mcp_server()`](https://code.claude.com/docs/zh-CN/agent-sdk/python#methods)，或者启动新的会话

* 如果服务器随后报告需要身份验证，说明 Claude Code 没有找到可用于该服务器的登录。请交互式登录：在 Claude Code 会话中运行 `/mcp`，或在 shell 中运行 [`claude mcp login <name>`](https://code.claude.com/docs/zh-CN/mcp#authenticate-from-the-command-line)。在 Agent SDK 应用中，请参阅 [Agent SDK 中的 OAuth2 身份验证](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#oauth2-authentication)。

在 v2.1.307 之前，在登录钥匙串被锁定的 Mac 上，`claude -p` 或 Agent SDK 运行会将服务器报告为需要身份验证，而不是显示上述任一消息。

### MCP 服务器 URL 缺失或不是有效的 URL

Claude Code 拒绝为某个远程 MCP 服务器启动 OAuth 登录，因为该服务器配置的 `url` 无法解析为 URL。除非 Claude Code 对该服务器有更具体的配置问题需要报告，否则在您的 shell 中运行 [`claude mcp login <name>`](https://code.claude.com/docs/zh-CN/mcp#authenticate-from-the-command-line) 会将该拒绝输出为：

```text theme={null}
Couldn't complete authentication for "<name>": This server's URL is missing or not a valid URL, so sign-in can't start. Fix the URL in its MCP config (or set the environment variable it uses) and try again.
```

**解决方法：**

* 在配置该服务器的位置，将该条目的 `url` 设置为服务器的真实端点，或设置其 [`${VAR}` 引用](https://code.claude.com/docs/zh-CN/mcp#environment-variable-expansion-in-mcp-json)所指的环境变量，然后再次运行登录。

### Issuer mismatch in authorization response

在 [MCP OAuth 登录](https://code.claude.com/docs/zh-CN/mcp.md#authenticate-with-remote-mcp-servers)期间，授权服务器重定向回 Claude Code 时所携带的 `iss` 参数与 Claude Code 根据服务器 OAuth 元数据所期望的颁发者不一致。此步骤中出现错误的颁发者正是授权服务器混淆攻击（mix-up attack）的表现形式，因此 Claude Code 会让登录失败，而不是交换授权码。Claude Code 会在浏览器登录后，在 `/mcp` 服务器菜单中显示该错误：

```text theme={null}
Issuer mismatch in authorization response (RFC 9207): expected "https://auth.example.com", received "https://other.example.com"
```

`expected` 是来自服务器 OAuth 元数据的颁发者，`received` 是重定向所携带的 `iss` 值。重定向未携带 `iss` 参数的登录会通过检查，除非服务器的元数据设置了 `authorization_response_iss_parameter_supported`，这种情况下 Claude Code 会让登录失败。

**解决方法：**

* 从 `/mcp` 再次尝试登录
* 如果错误重复出现，请向服务器运营方报告。需要在服务器端修复：授权服务器必须在 `iss` 参数中返回与其元数据中公布的相同的颁发者
* 如需在服务器修复期间进行连接，请使用 [`MCP_SDK_GENERATION=v1`](https://code.claude.com/docs/zh-CN/env-vars) 启动 Claude Code，这会[关闭此检查](https://code.claude.com/docs/zh-CN/mcp.md#compatibility-mode)，然后重新登录。这样您将失去针对所有服务器的混淆攻击防护，并且令牌请求可能会通过明文 HTTP 发送，因此请优先采用服务器端修复

### Stopped an OAuth request

此消息表示 Claude Code 停止了一个[针对 MCP 服务器的 OAuth 请求](https://code.claude.com/docs/zh-CN/mcp.md#authenticate-with-remote-mcp-servers)，因为某个 OAuth 端点对其进行了重定向。在该消息的两种形式中，第一个地址都是发送重定向的地址：

```text theme={null}
Stopped an OAuth request, which can hold secrets: https://auth.example.com redirected it to https://other.example.com. Ask the owner of https://auth.example.com to remove that redirect.
Stopped an OAuth request: https://auth.example.com redirected it more than 5 times. Ask the owner of https://auth.example.com to fix those redirects.
```

**解决方法：**

* 请第一个地址的运营者（例如 MCP 服务器的运营方）移除或修复该重定向。然后从 `/mcp` 再次尝试。

### Refusing to send credentials to non-https token endpoint

在 [v2 运行时](https://code.claude.com/docs/zh-CN/mcp.md#mcp-client-runtimes)上，Claude Code 默认仅向通过 HTTPS 提供服务或位于以下地址的令牌端点发送 [MCP OAuth](https://code.claude.com/docs/zh-CN/mcp.md#authenticate-with-remote-mcp-servers) 令牌请求：

* `localhost`
* `*.localhost`
* `127.0.0.1`
* `::1`

此消息表示服务器的令牌端点在其他地址上使用了 `http://`，因此 Claude Code 在发送请求之前停止了操作。这发生在浏览器登录之后，因此浏览器步骤会先成功；每当 Claude Code 刷新该服务器的令牌时，也会再次发生。

登录时，`claude mcp login <name>` 会在 `Couldn't complete authentication for "<name>":` 之后输出该消息，`/mcp` 会在服务器菜单下显示它：

```text theme={null}
Refusing to send credentials to non-https token endpoint 'http://192.168.1.50:8123/oauth/token'. OAuth token requests MUST use TLS (localhost / *.localhost / 127.0.0.1 / ::1 are exempt).
```

Claude Code 会将带有查询字符串或较长的看似随机的路径段的服务器 URL 视为可能包含机密信息。对于此类服务器，它会在显示或记录 MCP SDK 引发的登录错误之前对其进行脱敏。此时该错误会显示 `from the MCP SDK for` 以及脱敏后的服务器 URL。

对于此类服务器，来自 MCP SDK 的其他错误也具有相同的形式。仅当服务器的令牌端点在 `localhost`、`*.localhost`、`127.0.0.1` 或 `::1` 以外的地址上使用 `http://` 时，脱敏后的消息才可能是此错误。

**解决方法：**

* 通过 HTTPS 提供该令牌端点，例如将服务器置于终止 TLS 的反向代理或隧道之后，并配置服务器公布 `https://` 地址
* 如需在不更改服务器的情况下进行连接，请使用 [`MCP_SDK_GENERATION=v1`](https://code.claude.com/docs/zh-CN/env-vars) 启动 Claude Code，使令牌请求[可以通过普通 HTTP 发送](https://code.claude.com/docs/zh-CN/mcp.md#compatibility-mode)，然后重新登录。这样一来，凭据可能会以未加密的形式在网络上传输，并且登录您的任何服务器时都可能越过[颁发者检查](#issuer-mismatch-in-authorization-response)继续进行，因此请优先通过 HTTPS 提供该端点

在 v2.1.348 之前，Claude Code 还会拒绝位于 `*.localhost` 的 `http://` 令牌端点。

### AWS credentials expired or invalid

您的 AWS 会话令牌已过期或被拒绝。当 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 或 [Mantle 端点](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#use-the-mantle-endpoint)返回 401 时会出现此消息，这是这些提供商报告安全令牌过期的方式。

中间的操作提示因您的设置而异。稳定不变的部分是开头的 `AWS credentials expired or invalid`：

```text theme={null}
AWS credentials expired or invalid · run /login and select "Claude Platform on AWS · refresh credentials", or run `aws sso login --profile myprofile` in another terminal · API Error: 401 ...
```

在 v2.1.273 之前，只有在配置了 `awsAuthRefresh` 时才会出现此消息。

**解决方法：**

* 如果提示说明凭据由此环境管理，则凭据归启动 Claude Code 的应用所有，此处的其他步骤不适用：请重试，或联系您的管理员
* 如果设置了 [`awsAuthRefresh`](https://code.claude.com/docs/zh-CN/amazon-bedrock#advanced-credential-configuration)，请在另一个终端中运行消息中指出的命令（例如 `aws sso login --profile myprofile`）并完成浏览器登录，然后重试。否则，请自行刷新您所使用的 AWS 凭据：您的 SSO 登录、访问密钥、API 密钥或代理令牌
* 在设置了 `awsAuthRefresh` 的交互式会话中，您也可以运行 `/login`，选择 **3rd-party platform**，然后在 **Using 3rd-party platforms** 下选择 **Claude Platform on AWS · refresh credentials**，无需重启 Claude Code 即可运行同一命令。请参阅[配置 AWS 凭据](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md#1-configure-aws-credentials)
* 如果刷新命令成功后错误仍然重复出现，请在同一 shell 和 profile 中运行 `aws sts get-caller-identity`，确认该身份在 Claude Code 之外有效

### AWS authentication failed

您的 AWS 提供商返回了 403，或 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md) 返回了 401。

Amazon Bedrock 将安全令牌过期报告为 403，但 403 也是它报告授权被拒绝的方式，例如因缺少 IAM 权限而产生的 `AccessDeniedException`。Claude Code 无法区分这两种原因。

来自 Amazon Bedrock 的 401 也会归到这里，而不是 [AWS credentials expired or invalid](#aws-credentials-expired-or-invalid)，因为 Amazon Bedrock 不会将令牌过期报告为 401。来自该端点的 401 通常来自请求路径中的其他环节，例如企业代理。

刷新凭据可以修复令牌过期，但无法修复其他原因，因此消息同时提供了两种方案：

```text theme={null}
AWS authentication failed · run /login and select "Claude Platform on AWS · refresh credentials", or run `aws sso login --profile myprofile` in another terminal · if credentials are current, check AWS permissions and model access · API Error: 403 ...
```

中间的操作提示因您的设置而异。稳定不变的部分是开头的 `AWS authentication failed`。

当 403 是 Amazon Bedrock 表示您无权访问指定模型 ID 的模型时，提示会改为告诉您在 Amazon Bedrock 控制台中为您的账户和区域启用该模型。

在 v2.1.273 之前，只有在配置了 `awsAuthRefresh` 时才会出现此消息。

**解决方法：**

* 如果提示说明凭据由此环境管理，则凭据归启动 Claude Code 的应用所有，此处的其他步骤不适用：请重试，或联系您的管理员
* 刷新您的 AWS 凭据，以防原因是凭据过期：如果设置了 [`awsAuthRefresh`](https://code.claude.com/docs/zh-CN/amazon-bedrock#advanced-credential-configuration)，请运行消息中指出的该命令；否则请自行刷新您的 SSO 登录、访问密钥、API 密钥或代理令牌
* 如果您的凭据是最新的，请确认 [IAM 配置](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#iam-configuration)中的 IAM 权限已附加到您正在使用的身份，并且所选模型已为您的账户和区域启用
* 运行 `aws sts get-caller-identity`，确认您的请求使用的是哪个身份

### Google Cloud credentials expired or invalid

您用于 [Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 的 Google Cloud 凭据已过期或被拒绝：请求返回了 401，这是 Agent Platform 报告凭据过期的方式。

中间的操作提示因您的设置而异。稳定不变的部分是开头的 `Google Cloud credentials expired or invalid`：

```text theme={null}
Google Cloud credentials expired or invalid · refresh your Google Cloud credentials (application default sign-in, or the key file in GOOGLE_APPLICATION_CREDENTIALS) and retry · API Error: 401 ...
```

**解决方法：**

* 如果提示说明凭据由此环境管理，则凭据归启动 Claude Code 的应用所有，此处的其他步骤不适用：请重试，或联系您的管理员
* 如果您设置了 `CLAUDE_CODE_USE_ANTHROPIC_GOOGLE_CLOUD`，请改为按照 [Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-models-on-google-cloud-anthropic-managed.md#google-cloud-credentials-expired-or-invalid) 中的步骤操作
* 如果您使用应用默认凭据进行身份验证，请运行消息中指出的 [`gcpAuthRefresh`](https://code.claude.com/docs/zh-CN/google-vertex-ai#advanced-credential-configuration) 命令或 `gcloud auth application-default login` 并完成登录，然后重试
* 如果您在设置了 `CLAUDE_CODE_SKIP_VERTEX_AUTH` 的情况下通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)路由，请刷新 `ANTHROPIC_AUTH_TOKEN` 或 `ANTHROPIC_CUSTOM_HEADERS` 中的网关令牌，然后重试
* 如果您使用服务账号密钥文件进行身份验证，请确认 `GOOGLE_APPLICATION_CREDENTIALS` 指向有效的密钥。请参阅[配置 GCP 凭据](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#3-configure-gcp-credentials)
* 如果刷新后错误仍然重复出现，请在同一 shell 中运行 `gcloud auth application-default print-access-token`，确认该身份在 Claude Code 之外可以正常工作

在 v2.1.273 之前，来自 Agent Platform 的 401 会改为显示通用的 `Please run /login` 或 `Failed to authenticate` 消息，而这些消息无法刷新 Google Cloud 凭据。

### Google Cloud authentication failed

[Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 返回了 403，该平台使用此状态码表示授权被拒绝，而非凭据过期。通常是您用于身份验证的身份缺少某项 IAM 权限，或者您的项目未启用该模型。

中间的操作提示因您的设置而异。固定不变的部分是开头的 `Google Cloud authentication failed`：

```text theme={null}
Google Cloud authentication failed · refresh your Google Cloud credentials (application default sign-in, or the key file in GOOGLE_APPLICATION_CREDENTIALS) and retry · if credentials are current, check GCP IAM permissions and Vertex AI model access · API Error: 403 ...
```

**解决方法：**

* 如果提示表明凭据由当前环境管理，则凭据归启动 Claude Code 的应用所有，此处的其他步骤不适用：请重试，或联系您的管理员
* 如果您设置了 `CLAUDE_CODE_USE_ANTHROPIC_GOOGLE_CLOUD`，请改为按照 [Claude Models on Google Cloud (Anthropic managed)](https://code.claude.com/docs/zh-CN/claude-models-on-google-cloud-anthropic-managed.md#google-cloud-authentication-failed) 中的步骤操作
* 确认 [IAM 配置](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#iam-configuration)中的角色已授予您用于身份验证的身份
* 确认您的项目已启用该模型。请参阅[申请模型访问权限](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#2-request-model-access)

在 v2.1.273 之前，来自 Agent Platform 的 403 会改为显示通用的 `Please run /login` 或 `Failed to authenticate` 消息，而这些操作无法刷新 Google Cloud 凭据。

### Microsoft Foundry authentication failed

[Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 返回了 401 或 403：请求中的 Azure 凭据被拒绝，或其背后的身份无权访问 Foundry 资源。中间的操作提示因您的设置而异。

固定不变的部分是开头的 `Microsoft Foundry authentication failed`：

```text theme={null}
Microsoft Foundry authentication failed · refresh your Foundry credential (ANTHROPIC_FOUNDRY_AUTH_TOKEN, ANTHROPIC_FOUNDRY_API_KEY, Azure sign-in for Entra, or your proxy token) and retry · if credentials are current, check access to the Foundry resource · API Error: 401 ...
```

**解决方法：**

* 如果提示表明凭据由当前环境管理，则凭据归启动 Claude Code 的应用所有，此处的其他步骤不适用：请重试，或联系您的管理员
* 刷新您在[配置 Azure 凭据](https://code.claude.com/docs/zh-CN/microsoft-foundry.md#2-configure-azure-credentials)中配置的凭据：轮换 `ANTHROPIC_FOUNDRY_API_KEY`、生成新的 `ANTHROPIC_FOUNDRY_AUTH_TOKEN`，或运行 `az login` 以便默认的 Microsoft Entra 凭据链可以重新登录
* 如果凭据有效，请确认该身份有权访问 Foundry 资源。请参阅 [Azure RBAC 配置](https://code.claude.com/docs/zh-CN/microsoft-foundry.md#azure-rbac-configuration)

在 v2.1.273 之前，来自 Microsoft Foundry 的 401 或 403 会改为显示通用的 `Please run /login` 或 `Failed to authenticate` 消息，而这些操作无法刷新 Azure 凭据。

### Could not load AWS or Google Cloud credentials

Claude Code 无法从其运行所在机器上的 AWS 凭据提供程序链或 Google 应用默认凭据中获取可用凭据，因此没有请求到达您的云提供商。`·` 之后的详细信息指明了具体原因，例如 SSO 会话已过期、缺少应用默认凭据（报告为 `Could not load the default credentials`），或登录已被撤销（报告为 `invalid_grant`）：

```text theme={null}
API Error: Could not load AWS credentials · Could not load credentials from any providers. Check or refresh your AWS credentials and try again.
API Error: Could not load Google Cloud credentials · invalid_grant. Check or refresh your Google Cloud credentials and try again.
```

在使用 `-p` 的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)和 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中，结构化错误代码为 `cloud_credential_error`。在 v2.1.267 之前，该消息仅显示 `API Error:` 之后的详细文本，结构化代码为 `server_error` 或 `unknown`。

**解决方法：**

* 运行您的提供商的登录命令，例如 `aws sso login --profile myprofile` 或 `gcloud auth application-default login`，然后重试。[Bedrock、Agent Platform 或 Foundry 凭据无法加载](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#bedrock-agent-platform-or-foundry-credentials-not-loading)介绍了如何在 Claude Code 之外确认凭据
* 如果详细信息为 `AWS default-chain credential resolve timed out`，则表示凭据链卡住了而非失败，请改为按照 [AWS default-chain credential resolve timed out](#aws-default-chain-credential-resolve-timed-out) 进行处理

### AWS default-chain credential resolve timed out

AWS 默认凭据提供程序链未能在 60 秒内生成凭据，因此 Claude Code 停止了解析并使请求失败。此超时是 [Could not load AWS or Google Cloud credentials](#could-not-load-aws-or-google-cloud-credentials) 的原因之一。失败发生在本地凭据解析阶段：请求从未到达 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 或 [Mantle 端点](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#use-the-mantle-endpoint)。Claude Code 会在此错误出现之前清除其[凭据缓存](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#credential-caching-and-resolution-timeout)并重试，因此当您看到此错误时，凭据链已在多次尝试中停滞。

```text theme={null}
API Error: Could not load AWS credentials · AWS default-chain credential resolve timed out. Check or refresh your AWS credentials and try again.
```

常见原因包括：AWS 配置文件中的 `credential_process` 命令在等待它无法接收的输入，以及容器或虚拟机的实例元数据服务（IMDS）始终未响应凭据链的探测。

在 v2.1.267 之前，该消息为 `API Error: AWS default-chain credential resolve timed out`。
在 v2.1.207 之前，停滞的凭据链会让请求无限期等待，而不是失败。

**解决方法：**

* 在同一 shell 中使用相同的 `AWS_PROFILE` 运行 `aws sts get-caller-identity`。如果它也卡住，请修复该配置文件；以交互方式提示输入的 `credential_process` 命令是常见原因。
* 在启动 Claude Code 之前完成登录步骤，例如 `aws sso login --profile myprofile`
* 如果您的凭据链运行的交互式登录确实需要超过 60 秒，例如通过 `aws-vault` 等包装工具进行带 MFA 的 SSO，请使用 [`CLAUDE_CODE_AWS_CHAIN_RESOLVE_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars) 以毫秒为单位提高该限制

### Bedrock setup verification timed out waiting for AWS

在 [Bedrock 设置向导](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#sign-in-with-bedrock)的凭据验证过程中，对 AWS 的某个调用（例如凭据查找或身份检查）未能在 60 秒限制内完成。向导停止等待，并使验证步骤失败：

```text theme={null}
Timed out after 60s waiting for AWS. Check your network and proxy settings; if a credential helper needs longer to prompt you, raise CLAUDE_CODE_AWS_CHAIN_RESOLVE_TIMEOUT_MS.
```

其中的数字反映您的限制：默认为 60 秒，或您在 [`CLAUDE_CODE_AWS_CHAIN_RESOLVE_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars) 中设置的值。

常见原因包括：网络或代理使发往 AWS 的请求（包括 SSO 令牌刷新）停滞，以及凭据助手仍在等待您看不到的输入。仅当助手确实需要更多时间时才提高该限制。

发往 AWS 的单个停滞请求也可能因其自身的单次请求超时而失败，此时同一步骤会显示一条较短的消息：

```text theme={null}
A request to AWS timed out. Check your network and proxy settings, then try again.
```

当相同的超时发生在模型固定步骤时，向导会将模型标记为 `unreachable`，而不显示上述任一消息。

**解决方法：**

* 在同一 shell 中运行 `aws sts get-caller-identity`。如果它也卡住，则停滞发生在 Claude Code 之外，位于您的网络、代理或 AWS 配置文件中的凭据助手；请先修复该问题。
* 在打开向导之前完成所有交互式登录，例如 `aws sso login --profile myprofile`
* 如果 AWS 配置文件中的凭据助手确实需要超过 60 秒来提示您，请使用 [`CLAUDE_CODE_AWS_CHAIN_RESOLVE_TIMEOUT_MS`](https://code.claude.com/docs/zh-CN/env-vars) 以毫秒为单位提高该限制

### Cloud gateway session expired

您通过 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)登录，而保存在此机器上的网关会话已过期且无法续期，或者网关不再接受该会话，例如在网关的 [JWT 密钥被替换](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#jwt-secret-rotation)之后。如果您在以交互方式启动 `claude` 时看到这行消息，则表示会话已以未登录网关的状态打开：

```text theme={null}
Cloud gateway session expired — run /login to reconnect.
```

当网关凭据过期且 Claude Code 无法续期时，同一行消息也可能在会话中途出现。

在[非交互](https://code.claude.com/docs/zh-CN/headless.md)运行、后台或其他无人值守会话，或除 `claude auth` 以外的 `claude` 子命令中，当网关不再接受该会话时，Claude Code 会改为显示以下消息并退出：

```text theme={null}
Cloud gateway <url> no longer accepts this session. Start `claude` and sign in again with /login.
```

**解决方法：**

* 在会话中运行 `/login` 并完成浏览器登录
* 对于非交互式启动，请在同一环境中启动 `claude`，运行 `/login`，然后重新运行您的命令

### Sign-in timed out while waiting for you to continue

在 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)登录过程中，网关给出了已登录的账户，Claude Code 在保存凭据之前请您确认该账户。您让确认界面保持打开的时间超过了该次登录自身的有效期，且网关未签发可用于续期的刷新令牌，因此当您继续时，Claude Code 未存储任何内容：

```text theme={null}
Sign-in timed out while waiting for you to continue. Try again.
```

**解决方法：**

* 再次运行 `/login`，并在登录过期之前确认账户

### Gateway refused the request

您通过 [Claude apps 网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway)登录，而某个请求返回了 403：网关或其背后的上游拒绝了该请求。重新登录不会改变拒绝结果，因此消息会提示您联系网关管理员：

```text theme={null}
Gateway refused the request · signing in again won't change this — check with your gateway administrator · API Error: 403 ...
```

**解决方法：**

* 请您的网关管理员查询该请求。`API Error:` 之后的部分包含网关返回的拒绝信息
* 对于管理员：网关上的[访问控制规则](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#http-tuning)会返回 403，[审计日志](https://code.claude.com/docs/zh-CN/claude-apps-gateway-deploy.md#logs)会记录该 403 及其原因；上游的授权拒绝会按照[上游错误消息](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#upstream-error-messages)中的说明透传

在 v2.1.273 之前，网关会话上的 403 会改为显示通用的 `Please run /login` 或 `Failed to authenticate` 消息，且重新登录无法消除该拒绝。

## 网络和连接错误

这些错误大多意味着 Claude Code 发出的网络请求未能到达目的地，或者 Claude Code 与 API 之间的某个环节在响应返回途中修改了响应；如果某个条目还有本地原因（例如归档写入失败），其正文中会说明。这些错误通常源于您的本地网络、代理或防火墙，或者云环境的网络策略。

### Unable to connect to API

与 API 的 TCP 连接失败或始终未能建立。对于常见的连接错误代码，消息会说明失败类型，并在括号中保留错误代码：

```text theme={null}
Unable to connect to API. Check your internet connection
Connection refused — a firewall or proxy may be blocking it (ConnectionRefused)
Can't reach the API server — check your internet or DNS (ENOTFOUND)
No internet route — check your connection or VPN (EHOSTUNREACH)
Couldn't connect through your proxy (ERR_PROXY_TUNNEL) — the proxy refused the tunnel: check its credentials and that it allows this host
Connection dropped (ECONNRESET)
Request timed out. Check your internet connection and proxy settings
```

Claude Code 无法识别的代码会显示为 `Unable to connect to API`，后面的括号中为该代码。其中一些消息可能会显示不止一种代码：例如，`Connection refused` 可能显示 `ConnectionRefused` 或 `ECONNREFUSED`，而 `Can't reach the API server` 可能显示 `ENOTFOUND` 或 `FailedToOpenSocket`。

在 v2.1.227 之前，这些带代码的消息均显示为 `Unable to connect to API` 后跟代码，例如 `Unable to connect to API (ECONNREFUSED)`。

常见原因包括无法访问互联网、VPN 阻止了 `api.anthropic.com`，或者未配置所需的企业代理。

**解决方法：**

* 在同一个 shell 中运行 `curl -I https://api.anthropic.com`，确认可以访问 API 主机。在 Windows PowerShell 中请使用 `curl.exe -I https://api.anthropic.com`，以避免使用内置的 `Invoke-WebRequest` 别名。
* 如果您位于企业代理之后，请在启动 Claude Code 之前设置 `HTTPS_PROXY`，并参阅[网络配置](https://code.claude.com/docs/zh-CN/network-config.md)
* 如果您通过 LLM 网关或中继进行路由，请将 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 设置为其地址。有关设置方法，请参阅[将 Claude Code 连接到 LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md)。
* 如果 `ANTHROPIC_BASE_URL` 已指向您的网关，而每个请求都以 `Connection dropped` 结束，请检查您的网关及其上游是否接受[工具搜索](https://code.claude.com/docs/zh-CN/mcp.md#tool-search-through-a-gateway)字段。默认情况下，Claude Code 会发送 `defer_loading` 工具字段和 `tool_reference` 块，以及启用它们的 `anthropic-beta` 标头。在 v2.1.304 之前，在网关之后工具搜索默认处于关闭状态，除非您通过 `ENABLE_TOOL_SEARCH` 将其启用。
* 确保您的防火墙允许[网络访问要求](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements)中列出的主机
* 间歇性失败会[自动重试](#automatic-retries)

如果 `curl` 成功但 Claude Code 仍然失败，原因通常在于运行时与网络之间的某个环节，而非网络本身：

* 运行 `echo $ANTHROPIC_BASE_URL`（在 PowerShell 中运行 `echo $env:ANTHROPIC_BASE_URL`）检查是否设置了 `ANTHROPIC_BASE_URL`，并在[设置文件](https://code.claude.com/docs/zh-CN/settings.md)的 `env` 块中查找该变量。设置该变量后，Claude Code 会将模型请求发送到该地址而不是 `api.anthropic.com`，因此，如果残留的值指向一个已不再运行的本地代理或网关，即使 `curl` 能够访问 API，也会出现 `Connection refused`。请从 shell 配置文件或设置中将其删除，然后在新终端中启动 Claude Code。
* 在 Linux 和 WSL 上，检查 `/etc/resolv.conf` 中是否有无法访问的名称服务器。尤其是 WSL，可能会从主机继承损坏的解析器。
* 在 macOS 上，已断开或已卸载的 VPN 客户端可能会遗留隧道接口或路由规则。请使用 `ifconfig` 检查是否存在过时的 `utun` 接口，并在“系统设置”中移除该 VPN 的网络扩展。
* Docker Desktop 及类似的容器运行时可能会拦截出站流量。请退出这些程序后重试，以排除此因素。

### Unable to connect to Anthropic services

在首次运行设置期间，Claude Code 会在显示登录步骤之前检查是否能够访问 `api.anthropic.com` 和 `platform.claude.com`。任一检查失败时，Claude Code 会输出原因并退出。

```text theme={null}
Unable to connect to Anthropic services
Failed to connect to api.anthropic.com: ECONNREFUSED
Connection to api.anthropic.com timed out after 10 seconds
A proxy is configured via HTTPS_PROXY. Check that it allows connections to the host above.
```

Claude Code 通过与 API 请求相同的[代理配置](https://code.claude.com/docs/zh-CN/network-config.md)发送该检查，并为每次探测设置 10 秒的超时时间。当失败的探测经过代理时，消息会指出配置该代理的环境变量，例如 `HTTPS_PROXY`。在 v2.1.222 之前，该检查使用另一种没有超时的代理传输方式：在使用 `https://` 协议的代理 URL 之后，它可能会无限期停留在 `Checking connectivity...`，然后失败，即使通过同一代理的 API 请求能够成功。

当[托管设置文件、MDM 策略或策略辅助程序](https://code.claude.com/docs/zh-CN/managed-settings.md)将 [`forceLoginMethod`](https://code.claude.com/docs/zh-CN/settings-reference#forceloginmethod) 设置为 `"gateway"`，或者设置了 [`forceLoginGatewayUrl`](https://code.claude.com/docs/zh-CN/settings-reference#forcelogingatewayurl) 但未设置 `forceLoginMethod` 时，Claude Code 会跳过此检查。在这两种配置下，Claude Code 都会在 **Cloud gateway** 界面打开登录步骤，而不是 Anthropic 登录方式。当计算机上存在托管设置来源但无法读取时，Claude Code 也会跳过该检查，因为该来源可能包含网关配置。在 v2.1.247 之前，Claude Code 在此配置下也会运行该检查，并在无法访问 Anthropic 的端点时以此错误退出。

在没有托管设置的计算机上，当您自己的 `~/.claude/settings.json` 通过 `forceLoginMethod` 和 `forceLoginGatewayUrl` [指定网关](https://code.claude.com/docs/zh-CN/claude-apps-gateway#set-the-gateway-url-in-user-settings)时，Claude Code 也会跳过该检查。在 v2.1.295 之前，Claude Code 在这种情况下会运行该检查。

**解决方法：**

* 如果消息指出了代理变量，请检查其值是否指向正确的代理，并请您的网络团队允许通过该代理与消息中的主机建立 HTTPS 连接。请参阅[网络配置](https://code.claude.com/docs/zh-CN/network-config.md)。
* 按照 [Unable to connect to API](#unable-to-connect-to-api) 中的检查步骤逐一排查。其中的 `curl` 测试和防火墙指导同样适用于此检查。
* 如果您的网络畅通但失败仍然存在，则 Claude Code 可能未[在您所在的国家/地区提供](https://www.anthropic.com/supported-countries)

### Socket is closed

`Socket is closed` 表示承载流式响应的连接在响应仍在传输时被关闭。最常见的原因是 Windows 上的企业代理在响应中途断开了已建立的隧道。

根据响应已进行到的程度，Claude Code 会重试请求、保留 Claude 已生成的内容，或者结束该轮次。请参阅[自动重试](#automatic-retries)。

在 v2.1.214 之前，Claude Code 不会重试此类失败，该轮次会因包含 `Socket is closed` 的错误而停止。

**解决方法：**

* 如果您看到此错误，请使用 `claude update` 更新到 v2.1.214 或更高版本，然后重新发送消息
* 如果更新后在同一代理之后轮次仍持续失败，请按照 [Unable to connect to API](#unable-to-connect-to-api) 逐一排查，并检查[网络配置](https://code.claude.com/docs/zh-CN/network-config.md)中的代理设置

### API returned an empty or malformed response

当 Claude Code 对失败的流式请求进行非流式重试时，如果收到 HTTP 成功状态码，但响应正文不是 Claude API 消息（通常是 HTML 错误页或登录页、空正文，或其他格式的 JSON），就会显示此错误。通常的来源是代理、网关或网络登录页代替 API 作出了应答。Claude Code 不会重试该请求，该轮次以此错误结束。

```text theme={null}
API returned an empty or malformed response (HTTP 200) — check for a proxy or gateway intercepting the request.
```

在开头这句之后，消息会报告返回了什么内容以及哪个请求失败：

* 一个 `Response:` 子句，包含内容类型、正文类型（例如 `body is an HTML page` 或 `empty body`）、以字节为单位的大小，以及响应是否携带 Anthropic 请求 ID。当响应指明了可识别的服务器（例如 `nginx` 或 `cloudflare`），或携带中间方标头（例如 `cf-ray` 或 `via`）时，该子句也会列出这些信息。
* 一句指出失败的流式请求 ID 以及触发重试的失败原因的句子。如果在失败之前流已经打开，它还会报告收到了多少个流事件，以及（如果收到了事件）尝试失败时流已静默了多长时间。

在 v2.1.234 之前，消息在 `intercepting the request` 之后即结束。

在 v2.1.271 之前，如果回复以非 JSON 内容类型（例如 `text/plain`）携带有效的 API 消息，该轮次也会以此错误结束。部分 LLM 网关会对非流式回复使用该内容类型。

**解决方法：**

* 阅读 `Response:` 子句，查看是哪个系统作出了应答。HTML 正文、没有 Anthropic 请求 ID，或者指明了 `nginx`、`cloudflare` 等服务器，都意味着 Claude Code 与 API 之间的某个环节代替 API 作出了回复
* 如果您通过 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway-connect.md#troubleshoot-gateway-errors)进行路由，请通过直接请求测试该路由，并修复返回非 API 响应的那一跳
* 在有登录页的网络上（例如访客 Wi-Fi），请先在浏览器中完成登录，然后重试
* 如果只有经过网关的非流式路由出现故障，请设置 [`CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK=1`](https://code.claude.com/docs/zh-CN/env-vars#variables) 来关闭此回退机制；但当流式端点本身返回 `404` 时，Claude Code 仍会回退

### Streaming response ended before any complete data was received

来自模型提供商的流式响应在未传送任何可用数据的情况下结束，因此 Claude Code 以非流式方式重新发送了请求以完成该轮次。Claude Code 每个会话只显示一次该警告，且仅在交互式会话中显示。在 v2.1.239 之前，Claude Code 会静默地以非流式方式重试。

```text theme={null}
Streaming response ended before any complete data was received. Retrying without streaming. If this keeps happening, check any proxy or gateway between Claude Code and your model provider.
```

Claude Code 会将每个受影响的请求发送两次：一次是空的流式尝试，一次是重试。通常的原因是代理或网关在流式响应正文返回途中消耗或转换了它。

**解决方法：**

* 将 Claude Code 与模型提供商之间的所有代理或网关配置为原样透传流式响应正文及其标头
* 在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md) 上，请参阅[网关或代理之后的流式错误](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#streaming-errors-behind-a-gateway-or-proxy)了解标头和正文的要求

### Bedrock streaming response has an unexpected content-type

Claude Code 与 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md) 之间的网关或代理正在转换流式响应正文或其 `Content-Type` 标头。Amazon Bedrock 以 `application/vnd.amazon.eventstream` 格式流式传输响应。Claude Code 不会尝试解码它无法读取的正文，而是拒绝报告了其他 content-type 的成功流式响应。Claude Code 不会重试该请求。

```text theme={null}
Bedrock streaming response has content-type "text/event-stream"; expected "application/vnd.amazon.eventstream". A gateway or proxy between Claude Code and Bedrock is likely transforming the response body — Bedrock's binary event-stream format must be passed through unmodified. Set CLAUDE_CODE_DISABLE_BEDROCK_CONTENT_TYPE_GUARD=1 to suppress this check while the gateway is being fixed.
```

在 v2.1.208 之前，同样的配置错误会在整个响应被缓冲之后表现为 `API Error: Truncated event message received`。

**解决方法：**

* 将网关配置为原样透传 `InvokeModelWithResponseStream` 响应正文及其 `Content-Type` 标头。将流重新作为服务器发送事件（server-sent events）发出的中间方是常见原因。
* 设置 [`CLAUDE_CODE_DISABLE_BEDROCK_CONTENT_TYPE_GUARD=1`](https://code.claude.com/docs/zh-CN/env-vars) 可以隐藏此错误，但 Claude Code 不会解码标头被改写的二进制正文，因此这些请求会回退到较慢的非流式路径。请参阅[网关或代理之后的流式错误](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#streaming-errors-behind-a-gateway-or-proxy)。

### SSL 证书错误

如果您看到 SSL 证书错误，说明 Claude Code 无法验证它收到的 TLS 证书。

括号中代码之后的文字说明了需要修复的内容，如以下示例所示：

```text theme={null}
Unable to connect to API: SSL certificate verification failed (UNABLE_TO_GET_ISSUER_CERT_LOCALLY). The certificates the server sent don't lead to a trusted authority. If the server leaves out an intermediate certificate, which browsers fetch by themselves, whoever runs it must have it send its full chain. If it is a TLS-inspecting corporate proxy or a gateway signed by a private CA, set NODE_EXTRA_CA_CERTS to that CA bundle, or add it to the system certificate store · see https://code.claude.com/docs/en/network-config
Unable to connect to API: Self-signed certificate detected (SELF_SIGNED_CERT_IN_CHAIN). The certificate comes from an authority Claude Code doesn't trust, usually a TLS-inspecting corporate proxy or a gateway signed by a private CA: set NODE_EXTRA_CA_CERTS to that CA bundle, or add it to the system certificate store · see https://code.claude.com/docs/en/network-config
```

在 v2.1.273 之前，这两条消息均以 `Check your proxy or corporate SSL certificates` 结尾，不包含 OpenSSL 代码或 `NODE_EXTRA_CA_CERTS` 提示。

在 `/login` 和启动时的连接检查期间，同样的失败会产生另一条消息：

```text theme={null}
SSL certificate error (UNABLE_TO_GET_ISSUER_CERT_LOCALLY). If you are behind a corporate proxy or TLS-intercepting firewall, set NODE_EXTRA_CA_CERTS to your CA bundle path, or ask IT to allowlist *.anthropic.com. Run `claude doctor` for details.
```

在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md) 上，Claude Code 自身发送给 AWS 的请求（例如 STS 和 SSO 角色凭据调用、模型发现以及设置向导的检查）都依赖于相同的证书配置。请参阅[TLS 检查代理之后的证书错误](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#certificate-errors-behind-a-tls-inspecting-proxy)。

**解决方法：**

* 如果消息提示设置 `NODE_EXTRA_CA_CERTS`，并且您位于 TLS 检查代理或私有 CA 之后，请导出您组织的 CA 证书包，并通过 `NODE_EXTRA_CA_CERTS=/path/to/ca-bundle.pem` 让 Claude Code 使用该证书包
* 有关完整的设置说明，请参阅[网络配置](https://code.claude.com/docs/zh-CN/network-config.md#custom-ca-certificates)
* 如果您看到 `INVALID_PURPOSE`，请让您的 IT 团队重新签发所有未标记为证书颁发机构或不允许服务器身份验证的根证书或中间证书。然后替换 CA 证书包中的旧副本
* 不要设置 `NODE_TLS_REJECT_UNAUTHORIZED=0`，这会完全禁用证书验证

### 云端会话中不允许访问该主机

在云端会话或云端定时任务中，`403` 或 DNS 错误（例如 `ENOTFOUND`）可能意味着所请求的主机不在[云环境的允许列表](https://code.claude.com/docs/zh-CN/cloud-environments.md#access-levels)中。要确认这一点，请将该主机与该列表进行核对。带有以下标头的 `403` 可以确认请求已被阻止，但并非每个被阻止请求的 `403` 都带有该标头：

```text theme={null}
HTTP 403
x-deny-reason: host_not_allowed
```

您还可能看到与目标真实证书不匹配的 TLS 证书。云端会话通过一个执行网络策略的代理路由出站流量，因此证书不匹配意味着是该代理终止了连接，而不是目标主机。

此错误并非客户端网络问题。云端会话和[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)运行在沙箱虚拟机中，其经由会话网络的出站流量会按照[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)的允许列表进行过滤：

* **GitHub 和连接器流量**：[GitHub 操作](https://code.claude.com/docs/zh-CN/cloud-environments.md#github-proxy)和 MCP 连接器流量使用独立的通道，因此在其他主机被阻止时它们仍可能正常工作
* **默认环境**：**Default** 环境使用 **Limited** 访问级别，并勾选了 **Allow package managers**。其会话可以访问包含软件包仓库、云提供商 API、容器镜像仓库和常见开发域名的[默认允许列表](https://code.claude.com/docs/zh-CN/cloud-environments.md#default-allowed-domains)。

**解决方法：**

如果您的组织已应用统一 HIPAA 配置，请跳过以下步骤，并按照[该配置下的网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access-with-the-unified-hipaa-configuration)操作。

以下步骤用于更改您自己的环境。[组织共享环境](https://code.claude.com/docs/zh-CN/cloud-environments.md#organization-shared-environments)在选择器中以只读方式打开，因此请让 Owner 在[管理设置](https://claude.ai/admin-settings)的 **Cloud environments** 页面中更改其网络访问。

* 打开您的环境进行编辑，可以从[云端定时任务的表单](https://code.claude.com/docs/zh-CN/routines.md#environments-and-network-access)打开，也可以从您启动云端会话的[环境选择器](https://code.claude.com/docs/zh-CN/cloud-environments.md#configure-your-environment)打开。
* 在 **Edit cloud environment** 对话框中，在 **Network access** 下选择 **Limited**，然后将被阻止的域名添加到 **Allowed domains**。每行输入一个域名。勾选 **Allow package managers**，可在您自己的域名之外允许[默认允许列表](https://code.claude.com/docs/zh-CN/cloud-environments.md#default-allowed-domains)。如果您需要不受限制的访问，请改为选择 **Full**。
* 点击 **Save changes**。下一次运行将使用更新后的允许列表。对于已经打开的云端会话，请参阅[网络访问更改何时作用于现有会话](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)。

有关访问级别和默认允许列表，请参阅[网络访问](https://code.claude.com/docs/zh-CN/cloud-environments.md#network-access)。本地 CLI 会话不受此策略影响。

### The proxy refused the connection

当 Claude 通过您在 `HTTPS_PROXY` 或相关[代理变量](https://code.claude.com/docs/zh-CN/network-config.md#environment-variables)中设置的代理读取 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) 时，您会看到此消息。Artifact 内容来自 `*.frame.claudeusercontent.com`，因此 Claude Code 会先向代理发送一个 `CONNECT` 请求，要求其打开到该主机的隧道。当代理拒绝时，没有任何内容到达该主机，消息中会带有代理的 HTTP 状态码：

```text theme={null}
artifact content fetch failed (proxy refused the connection: HTTP 407)
artifact content fetch failed (proxy refused the connection: HTTP 403)
the proxy refused the connection to the artifact's content host (HTTP 502)
```

该状态码是代理对 `CONNECT` 的应答。主机从未作出应答，因此每种状态码对应不同的修复方法：

* `HTTP 407`：代理需要凭据，但没有收到。请按照[基本身份验证](https://code.claude.com/docs/zh-CN/network-config.md#basic-authentication)所示，将凭据放入代理 URL 中。
* `HTTP 403`：代理拒绝建立到 `*.frame.claudeusercontent.com` 的隧道。请让代理的管理方允许该主机，该主机已列在[网络访问要求](https://code.claude.com/docs/zh-CN/network-config.md#network-access-requirements)中。
* 其他任何状态码，例如 `HTTP 502`：代理出于自身原因没有打开隧道，例如无法访问该主机。请在代理的日志中查找该状态码。
* 显示 `unreadable reply` 或其他以 `readable reply` 结尾的文本而非状态码：代理地址上的服务器没有以 HTTP 状态行作出应答。请检查该地址是否为 HTTP 代理，以及该代理是否正在运行。

**解决方法：**

* 按照[代理配置](https://code.claude.com/docs/zh-CN/network-config.md#proxy-configuration)中的说明检查代理变量中的地址和凭据，然后在启动 Claude Code 的 shell 中运行 `curl -x http://proxy.example.com:8080 -I https://api.anthropic.com`，并使用您自己的代理 URL。在 Windows PowerShell 中，请运行 `curl.exe`。如果此探测以同样的方式失败，请先修复代理设置。如果探测成功，则说明该拒绝仅针对 Artifact 主机。
* 如果您的网络允许 Claude Code 直接访问 Artifact 主机，请将 `.frame.claudeusercontent.com` 添加到 [`NO_PROXY`](https://code.claude.com/docs/zh-CN/network-config#environment-variables)。请保持该条目的范围尽可能窄：更宽泛的 `.claudeusercontent.com` 条目还会让 `bridge.claudeusercontent.com` 绕过代理，而使用 [IP 允许列表](https://code.claude.com/docs/zh-CN/network-config.md#organization-ip-allowlists-and-proxy-egress)的组织需要让该主机继续经过代理。

在 v2.1.238 之前，Claude Code 会将被拒绝的隧道报告为通用网络错误。

### 云环境服务返回了空响应或意外响应

Claude Code 会在多个时间点请求您的[云环境](https://code.claude.com/docs/zh-CN/cloud-environments.md)列表，例如当您从 CLI 创建云端会话或运行 [`/remote-env`](https://code.claude.com/docs/zh-CN/cloud-environments#select-an-environment-from-the-cli) 时。当它无法读取服务器的应答时，会显示以下消息之一：

```text theme={null}
The cloud environments service returned an empty response (HTTP 200 with no body). This is usually temporary — try again in a moment.
The cloud environments service returned a response in an unexpected format (HTTP 200 with a non-JSON body). This is usually temporary — try again in a moment.
The cloud environments service returned a response in an unexpected format (HTTP 200 without a usable environments list). This is usually temporary — try again in a moment.
```

**解决方法：**

* 重试该操作。Claude Code 每次都会重新请求该列表
* 如果该消息持续出现，请访问 [status.claude.com](https://status.claude.com) 查看是否有正在发生的事件

在 v2.1.236 之前，Claude Code 会显示原始的 JavaScript TypeError，而不是这些消息。

### Failed to fetch session from Sessions API

此消息表示 Claude Code 找到了[您要求拉取到终端中的云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#from-cloud-to-terminal)，但无法从 Anthropic 的服务器读取其对话历史，因此没有打开该会话：

```text theme={null}
Failed to fetch session from Sessions API: Failed to fetch session logs
```

您会在执行 `claude --teleport`、`/teleport` 或在 [`/tasks`](https://code.claude.com/docs/zh-CN/commands) 列表中选择该会话之后看到此消息。`claude --teleport <session-id>` 会输出此消息并以代码 1 退出。

**解决方法：**

* 再次运行相同的 Teleport。如果以同样的方式失败，请[报告问题](#report-an-error)

在 v2.1.296 之前，Claude Code 不会重试失败的读取，并且在读取失败后可能会以空对话打开该会话并报告成功，而不是输出此消息。

### Couldn't load the history of cloud session

此消息表示 Claude Code 找到了[您要求拉取到终端中的云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#from-cloud-to-terminal)，但对其对话历史的请求返回了未找到的结果：

```text theme={null}
Couldn't load the history of cloud session session_01HJKLMNOPQRSTUVWXYZ. Check it at https://claude.ai/code/session_01HJKLMNOPQRSTUVWXYZ?from=cli
```

**解决方法：**

* 打开消息中的链接，在浏览器中检查该会话。如果该会话能在浏览器中打开，而相同的 Teleport 再次以这种方式失败，请[报告问题](#report-an-error)。

### Couldn't reconnect to your Remote Control session

有关原因和修复方法，请参阅 [Remote Control 故障排除中的此消息](https://code.claude.com/docs/zh-CN/remote-control.md#couldnt-reconnect-to-your-remote-control-session)。

### Sessions ended while this machine was offline

当您的计算机离线时间过长，导致服务器清理了该计算机所服务的 Remote Control 环境后，Claude Code 会在运行 [`claude remote-control`](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session) 的终端中显示此消息。该环境中的会话已结束，无法恢复。其中的数字是已结束的会话数量。

```text theme={null}
2 sessions ended while this machine was offline — the environment was cleaned up on the server and can't be resumed.
```

**解决方法：**

* 当 Claude Code 在此消息下方列出保留的 worktree 时，请从中取回所有未提交的工作
* 运行 `claude remote-control` 启动新环境

### Couldn't share the transcript

当您通过调查提示（例如[会话质量调查](https://code.claude.com/docs/zh-CN/data-usage.md#session-quality-surveys)）同意分享会话记录后，Claude Code 会将其上传到 Anthropic；而在第三方提供商上、在 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 会话中，以及没有可用的 Anthropic 凭据时，则会改为保存本地归档。此消息表示分享未能完成。

```text theme={null}
Couldn't share the transcript.
```

上传内容必须在 8 MiB 的限制以内。在较长的会话中，Claude Code 会逐步删减分享内容的部分。当无法发送任何缩减版本，或者网络或服务器错误导致上传中止时，您会看到此消息。当 Claude Code 改为保存本地归档时，此消息表示它无法写入该归档。

**解决方法：**

* 运行 `/feedback`，附上所发生情况的描述来发送会话记录。如果您的环境中无法使用 `/feedback`，请参阅[报告错误](#report-an-error)
* 如果其他请求也在失败，请检查您的网络连接，并参阅 [Unable to connect to API](#unable-to-connect-to-api)

### Couldn't send feedback

以 `Couldn't send feedback` 开头的消息表示反馈服务未确认您从 [`/feedback`、`/bug` 或 `/share` 对话框](https://code.claude.com/docs/zh-CN/commands#all-commands)提交的报告。请将其视为未被接收。如果冒号后面跟着一句关于您组织的说明，则表示您的组织拒绝接收反馈。

第二个示例是组织的拒绝：

```text wrap theme={null}
Couldn't send feedback (couldn't reach the service). If it keeps failing, you can file at https://github.com/anthropics/claude-code/issues instead.

Couldn't send feedback: Feedback has not been enabled for your organization. To report a bug, open an issue at https://github.com/anthropics/claude-code/issues. Issues are public, so leave out anything confidential.
```

**解决方法：**

* **未登录**：消息后续为 `: not signed in. Run /login, then retry.`。请运行 `/login`，然后再次发送
* **您的组织拒绝**：例如 `: Feedback has not been enabled for your organization.` 或 `: Feedback collection is not available for organizations with custom data retention policies.`。此后七天内，`/feedback` 可能会提示它[已被您组织的策略禁用](#feedback-is-disabled-by-your-organizations-policy)
* **凭据被拒绝**：消息后续为 `: the sign-in this session uses is not allowed to send feedback` 或 `: the server did not accept the credentials this session uses`。请在 Claude Code 提示符处运行 `/status`，查看此会话发送的是哪个登录、令牌或 API 密钥
* **紧跟在 `Couldn't send feedback` 之后的 `(request timed out)` 或 `(couldn't reach the service)`**：请再次发送报告。对话框会保留您输入的文本。如果其他请求也失败，请检查网络连接，并参阅 [Unable to connect to API](#unable-to-connect-to-api)。如果持续失败，请在 [github.com/anthropics/claude-code/issues](https://github.com/anthropics/claude-code/issues) 提交报告
* **紧跟在 `Couldn't send feedback` 之后的 `(server returned <status>)`，或没有任何原因**：该状态码是服务的响应代码。如果服务发送了自己的消息，该消息会跟在状态码之后，例如 `(server returned 403: Access Forbidden)`。如果持续失败，请在 [github.com/anthropics/claude-code/issues](https://github.com/anthropics/claude-code/issues) 提交报告

github.com/anthropics/claude-code 上的 issue 是公开的，因此在提交时请勿包含代码、会话记录以及其他任何机密内容。

在 v2.1.281 之前，如果在对话框打开期间收到了 Remote Control **Stop** 或紧急的跨会话消息，之后的每次发送都会以此消息失败。在这些版本上，请关闭对话框，重新打开，然后再次发送。

### 在睡眠或时钟更改期间 MCP 服务器连接超时

此消息表示与 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)的连接超时，并且 Claude Code 发现您的系统时钟在尝试期间向前跳变：

```text theme={null}
MCP server "<name>" connection timed out. Your computer went to sleep or its clock changed while connecting.
```

Claude Code 无法判断是您的计算机进入了睡眠，还是其时钟被向前调整，因此消息会同时提及这两种情况。

**解决方法：**

再次连接到该服务器，并在尝试完成之前保持计算机处于唤醒状态。如果服务器连接成功，则无需修复任何内容。

* **在交互式会话中**：运行 `/mcp`，选择该服务器，然后选择 **Reconnect**
* **在您的 shell 中**：再次运行 [`claude -p`](https://code.claude.com/docs/zh-CN/headless)、[`claude mcp list`](https://code.claude.com/docs/zh-CN/mcp#managing-your-servers) 或 `claude mcp get` 命令。如果服务器随后失败并显示以 `Skipping connection (recent failure cached` 开头的消息，请等待 15 分钟后再次运行该命令。
* **在 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 应用程序中**：在 TypeScript 中调用 [`reconnectMcpServer()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#methods)，或在 Python 中调用 [`ClaudeSDKClient.reconnect_mcp_server()`](https://code.claude.com/docs/zh-CN/agent-sdk/python#methods)
* **如果服务器再次失败**：如果消息与此不同，请参阅[MCP 服务器无法连接时应检查的内容](https://code.claude.com/docs/zh-CN/mcp-quickstart.md#troubleshooting)。如果您的计算机保持唤醒且时钟未被更改，但此消息仍再次出现，请参阅[报告错误](#report-an-error)。

在 v2.1.307 之前，Claude Code 会显示 `MCP server "<name>" connection timed out after <N>ms` 之类的超时消息，而不是此消息。

## 请求错误

这些错误与您的请求内容有关。大多数来自 API 拒绝请求后的返回；少数是由 Claude Code 在发送任何请求之前在本地生成的。

### Prompt is too long

对话加上附加文件超过了模型的上下文窗口。

```text theme={null}
Prompt is too long
```

在交互式会话中，Claude Code 将此错误显示为：

```text theme={null}
Context limit reached · /compact or /clear to continue
```

当设置了 [`DISABLE_COMPACT`](https://code.claude.com/docs/zh-CN/env-vars) 时，该行仅显示 `/clear`。较长形式的错误，例如下面的压缩失败形式，保留 `Prompt is too long ·` 的措辞。在 `-p` 输出和会话记录中，文本保持为 `Prompt is too long`。

当您在[用户设置](https://code.claude.com/docs/zh-CN/settings-reference.md#autocompactenabled)中关闭自动压缩时，该行也会显示：

```text theme={null}
Context limit reached · /compact or /clear to continue · auto-compact is off · /config to turn it on
```

`/config` 中的 **Auto-compact** 切换将 `autoCompactEnabled` 写入用户设置。该提示仅在 `/config` 更改会生效时出现。例如，当 [`DISABLE_AUTO_COMPACT`](https://code.claude.com/docs/zh-CN/env-vars) 或 [`DISABLE_COMPACT`](https://code.claude.com/docs/zh-CN/env-vars) 关闭自动压缩时，它不会出现。当更高优先级的作用域（如项目或托管设置）将 `autoCompactEnabled` 设置为 `false` 时，它也不会出现。在 v2.1.235 之前，该行没有自动压缩提示。

Amazon Bedrock 将此条件报告为 `Input is too long for requested model.`，Claude Code 以相同方式处理。在 v2.1.217 之前，Claude Code 不识别 Bedrock 的措辞，因此自动压缩从不在其上触发，`/compact` 失败并显示相同错误。

[Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway-config.md#upstream-error-messages) 在云上游以提供商自己的错误形状拒绝请求时，将此条件报告为 `capability_rejected: prompt_too_long`。Claude Code 将该错误标识视为与 `Prompt is too long` 相同。在 v2.1.228 之前，Claude Code 不识别该错误标识，因此自动压缩不会在其上触发。

当自动压缩在此轮上运行并因底层错误（如不可用的模型或身份验证失败）而失败时，该消息在分隔符后指明该错误：

```text theme={null}
Prompt is too long · automatic compaction failed: <the underlying error>
```

首先解决消息指明的错误；在您这样做之前，`/compact` 会因相同错误而失败。在 v2.1.229 之前，失败的自动压缩显示 `Prompt is too long` 而不显示原因。

当自动压缩在此错误上运行时，它通常会总结您最早的交换并保留最新的。作为最后的手段，Claude Code 会以不同的方式总结：

* 当它无法总结任何完整交换时，Claude Code 会逐字保留您最新的提示词，并总结其前面的所有内容。
* 在这种情况下，当对话不以您的提示词结尾时，Claude Code 会改为总结整个对话。

当它将转发的内容不包含模型回复且您自己的文本少于约 1,000 个 token（如在超大粘贴后发送的短重试）时，Claude Code 会跳过此恢复。运行 `/clear` 以重新开始。在 v2.1.269 之前，每当压缩无法总结完整交换时就会失败，因此处于该状态的会话在每一轮都会再次遇到此错误。

如果您看到下面的某条消息，说明您的对话只有一次交互，没有可供总结的更早轮次。

当 API 未在错误中报告 token 数量时，消息会在 `the provider said:` 之后引用提供商的错误，或显示为：

```text theme={null}
Prompt is too long · this conversation is a single exchange and cannot be compacted — the request size comes mostly from system prompt, tool definitions, or attachments.
```

当 API 在其错误中报告 token 计数时，Claude Code 将其与对话大小的自己估计进行比较，以判断请求的大部分是什么：对话自己的内容，还是 Claude Code 与其一起发送的系统提示词、工具定义和附件内容。当对话自己的内容是请求的大部分时，消息显示为：

```text theme={null}
Prompt is too long · the request is ~<request tokens> tokens (limit <limit>) and this conversation's own content is most of it. A single-exchange conversation cannot be compacted; start with less content (smaller files or pasted text).
```

当请求的大部分在对话之外时，消息显示为：

```text theme={null}
Prompt is too long · the request is ~<request tokens> tokens (limit <limit>) but this conversation is only ~<conversation tokens> tokens — the rest is system prompt, tool definitions, and attachment content. A single-exchange conversation cannot be compacted; reduce attached files/tools or start with less context.
```

在 v2.1.162 之前，Claude Code 仍会尝试压缩，并在失败时只显示 `Prompt is too long`。

**要做什么：**

* 运行 `/compact` 以总结较早的轮次并释放空间，或运行 `/clear` 以重新开始。如果 `/compact` 回答 `Not enough messages to compact.`，则对话是单个交换，没有更早的内容可总结，因此空间由该单个提示词和 Claude Code 与每个请求一起发送的内容占用：运行 `/clear` 并使用较少的粘贴文本或较小的附件重新发送，或使用下面的步骤减少工具定义和记忆文件
* 运行 `/context` 以查看窗口消耗内容的分解：系统提示词、工具、记忆文件和消息
* 使用 `/mcp disable <name>` 禁用您未使用的 MCP 服务器，以从上下文中删除其工具定义
* 修剪大型 `CLAUDE.md` 记忆文件，或将说明移到仅在相关时加载的[路径范围规则](https://code.claude.com/docs/zh-CN/memory.md#path-specific-rules)中
* 自动压缩默认开启，通常可防止此错误。如果您在 `/config` 中或使用 [`DISABLE_AUTO_COMPACT`](https://code.claude.com/docs/zh-CN/env-vars) 关闭了它，请将其重新打开。如果您保持关闭，请在窗口填满之前自己运行 `/compact`。
* 如果 Claude Code 警告无法识别您的模型 ID，该警告可能会说明它所假定的窗口大小。当模型的实际窗口与之不同时，请[向 Claude Code 提供实际窗口大小](https://code.claude.com/docs/zh-CN/model-config.md#correct-the-window-for-a-gateway-or-custom-model-id)。
  * 如果您使用自定义的 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars)，且错误以 `Prompt is too long · automatic compaction failed` 开头，请[设置模型的上下文窗口](https://code.claude.com/docs/zh-CN/model-config.md#correct-the-window-for-a-gateway-or-custom-model-id)，或[更新](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)到 v2.1.299 或更高版本。在 v2.1.299 之前，Claude Code 在接近假定的 200K 窗口时会以该消息结束轮次，而不是发送请求。
* 如果错误在您于 Claude 压缩对话时将其停止后立即出现，您的对话并未改变，仍然大到需要压缩。请运行 `/compact` 并重新发送您的消息。要避免此错误再次出现，请[更新 Claude Code](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code) 至 v2.1.304 或更高版本。在 v2.1.304 之前，在该时刻停止可能导致本轮以此错误结束。
* 在 v2.1.305 上，当存在大量 MCP 工具并直接连接 Anthropic API 时，此错误可能会掩盖 API 返回的一个无关的 400 或 422 错误。请将 [Claude Code 更新](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)到 v2.1.306 或更高版本以查看原始错误。

有关上下文如何填满的交互式视图，请参阅[探索上下文窗口](https://code.claude.com/docs/zh-CN/context-window.md)。

### Context exceeds the token limit

当对话增长到超出模型的上下文窗口时，`/context` 会在其输出顶部显示以下警告：

```text theme={null}
Context exceeds the 200k-token limit by 94k tokens — run /compact or /clear to continue.
```

出现 `Context exceeds` 警告后，只要[自动压缩](https://code.claude.com/docs/zh-CN/settings-reference.md#autocompactenabled)处于开启状态（这是默认设置），您就无需运行这两个命令中的任何一个：

* **自动压缩开启**：发送您的下一条消息。如果仍然因 [`Prompt is too long`](#prompt-is-too-long) 失败，请参阅该条目。
* **自动压缩关闭**：在会话中，如果警告中提及 `/compact` 则运行它，或运行 `/clear` 重新开始。在您运行其中之一之前，消息会因 `Context limit reached` 失败，在 `-p` 输出中则为 `Prompt is too long`。

当您超过的限制是压缩窗口（如 1M 上下文模型上的 200K 边界）时，警告的读取方式不同。压缩窗口可以位于模型的上下文窗口下方，因此超过它的请求仍然可以成功。

```text theme={null}
Context is 94k tokens past the 200k-token compaction window — run /compact to reduce usage.
```

当您设置了 [`DISABLE_COMPACT`](https://code.claude.com/docs/zh-CN/env-vars) 时，两种形式都提到 `/clear` 而不是 `/compact`。

**要做什么：**

* **出现压缩窗口警告后**：在多轮对话中，运行 `/compact` 总结较早的轮次并释放空间。如需重新开始，请运行 `/clear`。
* 有关减少使用的更多方法，请参阅 [Prompt is too long](#prompt-is-too-long)

在 v2.1.216 之前，`/context` 显示超过 100% 的使用情况，没有警告行解释这意味着什么或如何恢复。

### Request too large

原始请求体在 token 化之前超过了 API 的 32MB 限制，通常是由于大型粘贴内容、工具结果或附件。此限制与[上下文窗口](#prompt-is-too-long)分开。

```text theme={null}
Request too large (max 32MB). Accumulated images and attachments in the conversation pushed the request over the limit. Run /compact, or double press esc to go back and remove attachments.
```

当请求直接进入 Claude API 且 API 本身拒绝了它时，Claude Code 会测量对话并根据恢复是否可行来表述消息。通过代理、网关或云提供商，您会获得一般消息。测量的形式：

* `Request too large (max 32MB; 20.1MB of about 33.4MB is images or documents).`：图像或文档将请求推过了限制。Claude Code 会在去除它们后重试。
* `Request too large for the API's 32MB request limit`：消息本身超过了限制，因此消息说 `compacting cannot make it fit`，Claude Code 不会重试。在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)中，消息告诉您减少输入或启动新会话。

在 v2.1.212 之前，具有足够累积图像的对话在每一轮都失败，显示 `Request too large (max 32MB). Double press esc to go back and try with a smaller file.` 在 v2.1.229 之前，Claude Code 为每次拒绝显示附件建议，即使压缩无法帮助。

**要做什么：**

* 如果消息说 `compacting cannot make it fit`，按 Esc 两次回退到添加大型内容的轮次之前，或运行 `/clear` 以重新开始
* 否则，运行 `/compact`，它会删除累积的图像和附件
* 按路径引用大型文件而不是粘贴其内容，以便 Claude 可以分块读取它们
* 对于图像，请参阅下面的 [Image was too large](#image-was-too-large)

### Image was too large

粘贴或附加的图像超过了 API 的大小或尺寸限制。

```text theme={null}
Image was too large. Double press esc to go back and try again with a smaller image.
API Error: 400 ... image dimensions exceed max allowed size
API Error: an image in the conversation could not be processed and was removed.
An image in the conversation exceeds the dimension limit for many-image requests (3000px). Run /compact to remove old images from context, or start a new session.
```

`could not be processed and was removed` 行表示 API 拒绝了对话中的某张图片，例如超出大小或尺寸限制的图片。

如果其中某个错误反复出现，请更新 Claude Code。在较旧的版本中，图片错误可能由于以下这类原因而重复出现：

* 在 v2.1.299 之前，在包含许多图片的长对话中，Claude Code 可能会移除您最后附加的图片，而不是超出限制的那张。于是 `was removed` 行会在每一轮重复出现，且 Claude 看不到您新添加的图片。
* 在 v2.1.299 之前，在 VS Code、Desktop 应用和 Agent SDK 中，您在 Claude 工作期间附加的图片不会像其他附加图片那样被调整大小。它们以原始大小到达 API，导致长对话中反复出现图片错误。
* 在 v2.1.166 之前，粘贴的图片可能会留在对话中，之后的每条消息都会重复出现同一错误

**要做什么：**

* 在粘贴之前调整图像大小。API 接受单个图像最长边最多 8000 像素的图像，或当上下文中有超过 20 张图像时最多 3000 像素。
* 拍摄相关区域的更紧密屏幕截图，而不是整个屏幕
* 对于 `dimension limit for many-image requests` 消息，如果消息提及了 `/compact`，请在 Claude Code 提示符处运行它，或以更少的图片开始新会话

`dimension limit for many-image requests` 消息显示的是 API 错误中注明的像素限制。

### Unable to resize image

Claude Code 无法在将附加图像发送到 API 之前对其进行缩小。

```text theme={null}
Unable to resize image — image processing is unavailable and dimensions could not be read from the file header. Please convert the image to PNG, JPEG, GIF, or WebP.
Unable to resize image — dimensions exceed the 2000x2000px limit and image processing failed. Please resize the image to reduce its pixel dimensions.
Unable to resize image (… raw, … base64). The image exceeds the … API limit and compression failed. Please resize the image manually or use a smaller image.
Unable to resize image — could not verify image dimensions are within the 2000x2000px API limit.
Unable to resize image — it is a CMYK JPEG, which Claude Code cannot decode, and at …px it is over the 2000x2000px limit, so it cannot be sent. Re-save it as an RGB PNG or JPEG and try again.
Unable to resize image — it is an animated WebP whose first frame Claude Code cannot decode, and at …px it is over the 2000x2000px limit, so it cannot be sent. Save its first frame as a PNG or JPEG and try again.
Unable to resize image — its pixels could not be decoded (the file may be damaged, or use an encoding Claude Code cannot read), and it is over the … API limit (… raw, … base64), so it cannot be sent. Re-save it as a PNG or JPEG and try again.
Unable to resize image — the file is incomplete, damaged or 0 pixels wide or high. If it is still being written, read it again later. If not, get a new copy.
```

Claude Code 通常会自动调整大型图像的大小。这些错误意味着无法解码或调整图像大小以适应 API 限制。

您看到的错误可能会指明不同的像素限制，例如在这些示例显示 `2000x2000px` 的位置显示 `2576x2576px`。

**要做什么：**

* 如果消息要求您转换图像，请将其转换为 PNG、JPEG、GIF 或 WebP，然后再次附加。Claude Code 可以从文件头为这些格式验证尺寸，而无需解码图像。
* 如果消息报告尺寸或大小限制，请在附加之前将图像调整或重新压缩到该限制以下。
* 如果消息指明原因，例如 CMYK JPEG、动画 WebP 或可能损坏的文件，请按照消息中的修复方法操作。

### Request rejected as unprocessable by the model

API 以模型无法处理为由拒绝了请求。该消息是 API 自身的消息。

```text theme={null}
API Error: 400 Request rejected as unprocessable by the model (too many or oversized images, or unsupported parameters)
```

Claude Code v2.1.290 或更高版本可以从被拒绝的请求中移除较早的图片和文档并重新发送。在更早的版本中，包含数百张图片的会话可能在每个轮次都以此错误失败。

**解决方法：**

* 如果该消息在包含图片或文档的对话中反复出现，请自行移除它们。按两次 Esc 回退到添加它们的轮次之前，或运行 `/clear` 重新开始。

### PDF 错误

您附加的 PDF 无法处理。消息在此处以非交互形式显示；在交互式会话中，它们会提示您按 Esc 两次并重试。

```text theme={null}
PDF too large (max 100 pages, 20MB). Try reading the file a different way (e.g., extract text with pdftotext).
PDF is password protected. Try using a CLI tool to extract or convert the PDF.
The PDF file was not valid. Try converting it to text first (e.g., pdftotext).
```

**要做什么：**

* 对于超大 PDF，要求 Claude 使用 Read 工具读取页面范围，而不是附加整个文件，或使用 `pdftotext` 等工具提取文本并按路径引用输出文件
* 对于受保护或无效的 PDF，删除密码或从其源应用程序重新导出文件，然后重试

当 Claude 使用 Read 工具从 PDF 读取页面范围时，读取可能失败，显示不同的消息：

```text theme={null}
pdftoppm is not installed. Install poppler-utils (e.g. `brew install poppler` or `apt-get install poppler-utils`) to enable PDF page rendering.
```

页面范围读取使用 `pdftoppm` 呈现页面。使用消息提供的命令安装 poppler-utils，或在其他平台上安装将 `pdftoppm` 放在您的 `PATH` 上的 poppler 构建版本。请参阅[Read 工具行为](https://code.claude.com/docs/zh-CN/tools-reference.md#read-tool-behavior)以了解哪些 PDF 按页面范围读取。

### Extra inputs are not permitted

接收请求的端点将请求中的某个字段视为其不接受的输入而拒绝，端点的消息会指出该字段。

```text theme={null}
API Error: 400 ... context_management: Extra inputs are not permitted
```

Claude Code 会发送仅限 beta 的字段（例如 `context_management` 和工具搜索的 `defer_loading`），同时附带启用它们的 `anthropic-beta` 标头。当网关转发请求体但丢弃了该标头时，API 会看到它无法识别的字段。当网关将 Anthropic 格式的请求体转发到具有不同 schema 的上游时，该上游会拒绝此类字段。[Beta 标头与请求体字段对](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#beta-header-and-body-field-pairs)涵盖了这两种情况。

**要做什么：**

* 如果消息包含 `context_management: Extra inputs are not permitted`，请将 [Claude Code 更新](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)到 v2.1.304 或更高版本。更新后，Claude Code 会在遇到此拒绝时，不带该字段再发送一次请求。在 v2.1.304 之前，Claude Code 不会针对此拒绝进行重试。
* 如果消息指出 `defer_loading` 或 `tool_reference`，请将 [Claude Code 更新](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)至 v2.1.305 或更高版本。之后 Claude Code 会通过不带工具搜索字段[再发送一次请求](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#retry-without-tool-search)来应对这种拒绝。
* 如果您的网关丢弃了该标头，请将其配置为转发 `anthropic-beta` 标头。有关网关必须转发的内容，请参阅[功能透传](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#feature-pass-through)。
* 作为回退方案，在启动前设置 [`CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1`](https://code.claude.com/docs/zh-CN/env-vars)。[禁用预发布功能](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#disable-pre-release-capabilities)涵盖确切范围。

在 v2.1.302 之前，即使不涉及网关，此错误也可能列出字段 `diagnostics`。当已经使用过 Anthropic API 的会话在未重启的情况下转到 Amazon Bedrock 或 Google Cloud's Agent Platform 时，就会出现此错误。例如，当您在另一个 Claude Code 窗口中运行 [`/setup-bedrock`](https://code.claude.com/docs/zh-CN/commands#all-commands) 时，您保持打开的会话会转到 Bedrock。在这些版本中，请在该会话中运行 `/clear` 或重启会话。

### 工具输入 schema 无效

请求中的工具声明了 `input_schema`，该 schema 未通过 API 的 JSON Schema 验证，因此 API 拒绝了整个请求。`tools.` 后的数字是失败工具在请求的工具列表中的位置，而不是您可以查找的名称。

```text theme={null}
API Error: 400 ... tools.N.custom.input_schema: JSON schema is invalid
API Error: 400 ... tools.N.custom.input_schema.properties: Property keys should match pattern '^[a-zA-Z0-9_.-]{1,64}$'
```

第一种形式意味着 schema 不是有效的 JSON Schema draft 2020-12。第二种意味着顶级属性名称与消息引用的模式不匹配。

Claude Code [在加载服务器的工具时排除其输入 schema 会失败此验证的 MCP 工具](https://code.claude.com/docs/zh-CN/mcp.md#tools-with-invalid-input-schemas)，因此请求通常永远不会包含一个。

该错误仍可能发生，例如：

* [功能标志获取](https://code.claude.com/docs/zh-CN/env-vars.md#features-that-need-feature-flag-fetching)已开启，但[标志尚未到达](https://code.claude.com/docs/zh-CN/env-vars.md#first-session-after-an-install-or-upgrade)。在 v2.1.328 之前，即使关闭了获取，也可能出现该错误。
* 工具的 schema 在 `$schema` 中声明了 draft 2020-12 以外的 JSON Schema 方言。

**要做什么：**

* 如果您的 Claude Code 版本早于 v2.1.300，请在 shell 中运行 [`claude update`](https://code.claude.com/docs/zh-CN/setup#update-claude-code)。在 v2.1.300 之前，Claude Code 不会[在不带被拒绝工具参数的情况下重试请求](https://code.claude.com/docs/zh-CN/mcp.md#tools-whose-input-schema-the-api-refuses)，因此每个包含该工具的请求都会重复出现此错误。
* 删除或[禁用](https://code.claude.com/docs/zh-CN/mcp.md#disable-a-server-without-removing-it)声明无效 schema 的 MCP 服务器。该错误仅按位置指明工具。在 v2.1.216 或更高版本上，检查每个服务器的日志，查找指明其输入 schema 会被拒绝的工具的行。如果没有日志指明这样的工具，一次禁用一个服务器。
* 如果您维护服务器，请修复工具的 `input_schema`。schema 必须是有效的 JSON Schema，顶级属性名称必须为 1 到 64 个字符长，并仅使用 ASCII 字母和数字、`_`、`.` 和 `-`。请参阅[具有无效输入 schema 的工具](https://code.claude.com/docs/zh-CN/mcp.md#tools-with-invalid-input-schemas)。

### MCP 工具名称超过 128 个字符

MCP 服务器列出了一个工具，其完整名称（例如 `mcp__<server>__<tool>`）超过了 API 接受的 128 个字符。Claude Code [会将该工具排除在发送给 Claude 的工具之外](https://code.claude.com/docs/zh-CN/mcp.md#tools-with-names-longer-than-128-characters)，该服务器的其他工具仍可正常工作。在您从 shell 中使用 `claude --debug` 启动的会话中，Claude Code 会将以下消息写入位于 `~/.claude/debug/<session-id>.txt` 的调试日志：

```text theme={null}
Tool "mcp__<server>__<tool>" is not sent to Claude: its name has <N> characters and the API accepts at most 128
```

**要做什么：**

* 如果您维护该服务器，请缩短该工具的名称。
* 如果该服务器位于您的 [MCP 配置](https://code.claude.com/docs/zh-CN/mcp.md#mcp-installation-scopes)中，请在那里为其指定一个更短的名称，例如用 `db` 代替 `analytics-database`。然后更新通过旧名称引用该服务器或其工具的内容，例如[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#mcp)和 [hook 匹配器](https://code.claude.com/docs/zh-CN/hooks.md#match-mcp-tools)。
* 如果[插件捆绑了该服务器](https://code.claude.com/docs/zh-CN/mcp.md#plugin-provided-mcp-servers)，工具的完整名称还会包含插件名称。请让插件的维护者缩短服务器或工具名称。

在 v2.1.292 之前，Claude Code 仍会发送该工具，API 会拒绝包含它的每个请求，并显示 `API Error: 400 ... tools.N.custom.name: String should have at most 128 characters`。

### tool\_use.name 超过 200 个字符

对话历史中的工具调用携带的名称长度超过 API 在请求中接受的 200 个字符：

```text theme={null}
API Error: 400 ... tool_use.name: String should have at most 200 characters
```

Claude Code 在响应到达时以及加载保存的对话时将这样的名称截断为 200 个字符，因此该调用会失败并显示 [`No such tool available`](#no-such-tool-available) 工具错误，对话继续而不显示此 API 错误。

**要做什么：**

* 运行 `claude update`，然后恢复对话。更新的版本在加载会话记录时修复过长的名称，因此卡住的对话再次工作。

在 v2.1.281 之前，过长的名称保留在历史中，API 拒绝了重新发送对话的每个请求，包括 `/compact` 和 `--resume`，因此此错误重复，对话被卡住。

### There's an issue with the selected model

配置的模型名称未被识别，或您的帐户无权访问它。尾部提示（此处以其交互形式显示）因使用入口而异。

```text theme={null}
There's an issue with the selected model (claude-...). It may not exist or you may not have access to it. Run /model to pick a different model.
```

**要做什么：**

* **交互式 CLI**：运行 `/model` 从您帐户可用的模型中选择。
* **非交互模式 (`-p`)**：使用有效的别名或 ID 传递 `--model`，或设置 [`ANTHROPIC_MODEL`](https://code.claude.com/docs/zh-CN/env-vars)。错误文本在此使用入口上显示 `Run --model`。
* **Agent SDK**：错误文本省略提示，因为模型是以编程方式设置的。在 TypeScript 中的 [`Options` 上设置 `model`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#options)，或在 Python 中设置 [`ClaudeAgentOptions(model=...)`](https://code.claude.com/docs/zh-CN/agent-sdk/python#claudeagentoptions)，并处理结构化的 `model_not_found` 错误以显示您自己的重试或模型选择器。
* 在 Anthropic API 上，请使用 `sonnet` 或 `opus` 等别名，而不是完整的带版本 ID。别名会解析为可能随时间变化的默认模型。在第三方提供商上，请[固定一个当前可用的模型版本](https://code.claude.com/docs/zh-CN/model-config.md#pin-models-for-third-party-deployments)。
* 如果错误的模型在 CLI 中不断返回，则某处设置了过时的 ID。按[优先级顺序](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)检查您可以设置模型的位置，并删除过时的值。
* 在 v2.1.206 之前，已过期且无法再刷新的 claude.ai 登录会导致每个模型都以此错误失败。在这些版本上，请运行 `/login`。
* 如果 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 指向 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)，且每个模型都以这种方式失败，请检查您的网关及其上游是否接受[工具搜索](https://code.claude.com/docs/zh-CN/mcp.md#tool-search-through-a-gateway)字段。默认情况下，Claude Code 会发送 `defer_loading` 工具字段和 `tool_reference` 块，以及启用它们的 `anthropic-beta` 标头。在 v2.1.304 之前，在网关后面时工具搜索是关闭的，除非您通过 `ENABLE_TOOL_SEARCH` 开启它。
* 对于 Google Cloud 的 Agent Platform 部署，请参阅 [Google Cloud 的 Agent Platform 故障排除](https://code.claude.com/docs/zh-CN/google-vertex-ai.md#troubleshooting)。

### Model is not a recognized model id

您传递给模型切换的字符串不是 Claude Code 可以用作模型的字符串，因此它拒绝了切换而不发送请求，会话保持其当前模型。您可以在通过 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/typescript.md) `setModel()` 方法设置模型时获得此错误，通过运行 Claude Code CLI 的应用程序（如 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)），或当您从通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 连接的设备选择模型时。在 v2.1.200 之前，Claude Code 保存字符串并在下一个请求时失败，显示 [There's an issue with the selected model](#theres-an-issue-with-the-selected-model)。

```text theme={null}
Model "Sonnet5" is not a recognized model id. Did you mean 'claude-sonnet-5'?
```

在此示例中，应用程序发送了显示名称 `Sonnet 5`，消息重复时不带其空格。尾部提示给出最接近的匹配别名或模型 ID。当没有足够接近的内容时，它显示为 `Run /model to see available models.`。在 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)启动的会话中，无匹配提示显示为 `Switch to a different model.`

当您通过 Agent SDK 或在 Anthropic API 上的应用程序切换时，只有无法成为模型 ID 的字符串（如显示名称或空字符串）会获得此错误。

当您从 Remote Control 设备选择模型时，Claude Code 在本地检查字符串。任何不是模型别名、Claude Code 列出或您配置的模型，或以 `claude-` 开头的 ID 的字符串都会获得此错误，包括拼写错误的 ID（如 `claud-sonnet-5`）。在 v2.1.260 之前，此检查不涵盖 Remote Control 选择，因此无法识别的字符串被应用，下一个请求失败。

**要做什么：**

* 运行 `/model` 不带参数以打开选择器并从您帐户可用的模型中选择，然后传递那里显示的别名或 ID
* 如果您使用了只有较新 Claude Code 版本才支持的别名，运行 `claude update`，或传递模型的完整 ID。服务器仍然可能需要该模型的最低 Claude Code 版本；请参阅 [Claude Code does not support this model](#claude-code-does-not-support-this-model)。
* v2.1.200 之前保存的模型不会被此检查修复。如果过时的值不断返回，请从[设置您的模型](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)下列出的位置删除它。
* 在 Anthropic API 以外的任何提供商上，或在网关或自定义 `ANTHROPIC_BASE_URL` 后面，只有空字符串会获得此错误。Claude Code 仍然可以在请求时写入[无法识别的模型诊断行](#unrecognized-model-id-on-a-request)，在每个提供商上。

### Model not found

您使用名称切换到模型，Claude Code 无法确认存在具有该名称的模型。当名称不是[模型别名](https://code.claude.com/docs/zh-CN/model-config.md#model-aliases)或 Claude Code 在本地接受的另一种拼写时，Claude Code 使用最小 API 请求验证它，此错误通常是您的 API 端点的答案。使用 `/model <name>` 时，无法成为模型 ID 的名称（如包含空格的名称）会获得相同的消息。

```text theme={null}
Model 'claude-opus-9' not found
```

在具有提供商特定模型 ID 的提供商上，消息可能会添加 `Try '...' instead` 建议，该建议给出您提供商的备用模型 ID。

**要做什么：**

* 不带参数运行 `/model` 并从您账户可用的模型中选择，或在 Anthropic API 上使用 `sonnet` 等[模型别名](https://code.claude.com/docs/zh-CN/model-config.md#model-aliases)
* 如果您输入了完整 ID，请根据您提供商的模型目录检查它。新推出的模型可能在 Anthropic API 上可用，但您的提供商或地区尚未提供。
* 在 Agent SDK 中，`setModel()` 失败，显示此消息，会话继续在其前一个模型上运行。在 TypeScript SDK 中，调用 [`supportedModels()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#query-object) 以列出您可以切换到的模型。
* 在 v2.1.265 之前，`/model` 也以此错误拒绝了 `opusplan[1m]` 别名拼写。在这些版本上，更新 Claude Code，或在[设置](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)中或使用 `--model` 设置模型。

### Couldn't confirm model with the API

您通过 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/typescript.md) 的 `setModel()` 方法或为您运行 Claude Code CLI 的应用（例如 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)）切换了模型，而向您的 API 端点确认模型 ID 的请求在 15 秒内没有得到响应。会话保留其当前模型。

```text theme={null}
Couldn't confirm model "claude-sonnet-5" with the API. Try again, or run /model to see available models.
```

在 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)启动的会话中，消息在 `Try again.` 处结束。

**要做什么：**

* 再次切换到模型
* 如果切换继续失败，检查 Claude Code 是否可以到达您的 API 端点；请参阅[网络和连接错误](#network-and-connection-errors)

### 检查选择的模型时出现 API 错误

您使用 `/model <name>` 选择了模型，或连接到会话的应用程序请求了切换。API 拒绝了 Claude Code 发送以验证模型的最小请求，原因没有自己的条目，例如速率限制或服务器错误。会话保持其当前模型，消息以说明这一点结尾：

```text theme={null}
API error: 429 <the server's explanation> · model not changed
```

消息的中间是 HTTP 状态和服务器自己的解释。

**要做什么：**

* 根据服务器的解释采取行动；对于速率限制或 5xx 状态，等待并再次选择模型
* 具有自己措辞的拒绝由周围条目涵盖，例如 [Model not found](#model-not-found) 和 [Model is restricted by your organization's settings](#model-is-restricted-by-your-organizations-settings)

### Claude Opus is not available with the Claude Pro plan

您的活跃订阅计划不包括您选择的模型。

```text theme={null}
Claude Opus is not available with the Claude Pro plan. If you have updated your subscription plan recently, run /logout and /login for the plan to take effect.
```

在 Claude Desktop app 运行的会话中，消息会提示 `sign out and sign in again`，而不是列出命令。

**要做什么：**

* 运行 `/model` 并选择您的计划包括的模型
* 如果您最近升级了计划但仍然看到这个，运行 `/logout` 然后 `/login`。存储的令牌反映您登录时的计划，因此在现有会话中升级 claude.ai 不会生效，直到您重新进行身份验证。
* 有关每个计划包括哪些模型，请参阅 [claude.com/pricing](https://claude.com/pricing)

### Auto mode needs a newer version of Claude Code

API 拒绝了此[自动模式](https://code.claude.com/docs/zh-CN/permission-modes.md#eliminate-prompts-with-auto-mode)请求，原因是您的 Claude Code 版本低于其接受的最低版本，或者该请求缺少自动模式的服务器端检查。有关日期和版本，请参阅 [Claude Code 自身的分类器请求何时结束](https://code.claude.com/docs/zh-CN/auto-mode-classifier-billing.md#when-the-fallback-ends)。

该消息以以下文字开头：

```text theme={null}
API Error: 400 Auto mode needs a newer version of Claude Code
```

**解决方法：**

* 按照[适用于您安装方式的步骤](#claude-code-does-not-support-this-model)更新 Claude Code，然后重新启动它或重新运行您的 `claude -p` 命令
* 如果您使用的是 v2.1.345 或更高版本，您的网关可能正在移除自动模式的服务器端检查：请参阅[调试自动模式检查](https://code.claude.com/docs/zh-CN/llm-gateway-protocol.md#debug-auto-mode-checks)

### Claude Code does not support this model

API 以 400 拒绝了该请求，因为您的 Claude Code 版本低于所要求的最低版本。可能是您选择的模型需要更新的版本，也可能是您的组织要求使用更新的版本。该 400 错误带有错误代码 `claude_code_version_too_old`，消息中会说明适用的是哪个最低版本。

针对模型的措辞如下：

```text theme={null}
API Error: 400 Claude Code 2.1.219 does not support this model; version 2.1.255 or newer is required. Run 'claude update', or update the Claude desktop app, then try again.
```

组织范围的措辞如下：

```text theme={null}
API Error: 400 Claude Code 2.1.285 or later is required for your organization. You're on 2.1.240. Run 'claude update', or update the Claude desktop app, to continue. If your IT team manages updates, ask them for 2.1.285 or later.
```

发出请求的 Claude Code 二进制文件报告的版本是 API 检查的版本。

**要做什么：**

更新该二进制文件，然后启动新会话。二进制文件的来源决定了如何更新，除了在[自托管环境](https://code.claude.com/docs/zh-CN/self-hosted-environments-deploy.md#pin-the-version)中：

| 发出请求的二进制文件 | 如何更新它 |
| :- | :- |
| 您安装的 Claude Code | 运行 `claude update` |
| Claude 桌面应用 | 更新应用 |
| [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)捆绑的二进制文件 | 更新扩展 |
| Agent SDK 包捆绑的二进制文件 | [升级 SDK 包](https://code.claude.com/docs/zh-CN/agent-sdk/hosting.md#runtime-dependencies)，然后重启您的应用程序。在[编译的单文件可执行文件](https://code.claude.com/docs/zh-CN/agent-sdk/typescript.md#compile-to-a-single-executable)中，重新构建它 |

* 如果您在[稳定版发布渠道](https://code.claude.com/docs/zh-CN/setup.md#configure-release-channel)上运行 `claude update`，它不会让您越过最新的稳定版本，而该版本仍可能低于所需的最低版本。请切换到 latest 渠道，然后再次更新。如果您的组织通过[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)固定了您的渠道或版本，请让您的管理员进行更改
* 对于按模型措辞，您可以通过切换到另一个模型来继续在当前会话中工作：在 CLI 中运行 `/model`，在流式输入模式下的 TypeScript SDK 的 `Query` 对象上调用 [`setModel()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#query-object)，或在 Python SDK 的 `ClaudeSDKClient` 上调用 [`set_model()`](https://code.claude.com/docs/zh-CN/agent-sdk/python#claudesdkclient)
* 对于组织范围的措辞，请先更新再继续

组织范围消息的早期措辞为 `Claude Code ... is older than the minimum version required by your organization's policy`。如果您看到此消息，请按照组织范围措辞的步骤操作。

### Model is restricted by your organization's settings

您的组织管理员在 claude.ai 管理控制台中禁用了此模型，或托管设置中的 [`availableModels`](https://code.claude.com/docs/zh-CN/model-config#restrict-model-selection) 允许列表或 [`deniedModels`](https://code.claude.com/docs/zh-CN/model-config#block-specific-models-or-versions) 列表排除了它。当 `--model`、`ANTHROPIC_MODEL` 或 `model` 设置指定了受限制的模型时，通知在启动时出现，并指明会话改用的模型。如果托管设置没有为会话留下允许的模型，请参阅 [Managed settings block the default model](#managed-settings-block-the-default-model)。在管理员于 claude.ai 管理控制台中禁用会话正在运行的模型之后，替换通知也可能在会话中途出现。

```text theme={null}
Model "claude-opus-4-8" is restricted by your organization's settings. Using claude-sonnet-4-6 instead.
```

为受限制的模型键入 `/model <name>` 被拒绝，会话保持其当前模型。对于在管理控制台中禁用的模型，拒绝消息为 `Model '<name>' is restricted by your organization's settings. Run /model to choose a different model.`。对于托管设置排除的模型，拒绝消息为 `Model '<name>' is not available. Your organization restricts model selection.`

如果通知以[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-a-model)、skill 或命令名称开头，则只有该项在替换模型上运行。您的会话保持其模型不变。

Claude Code 将模型族别名（`opus`、`sonnet`、`haiku` 或 `fable` 之一）视为对该族的请求，而不是对其最新版本的请求。在 Anthropic API 和 [Claude Platform on AWS](https://code.claude.com/docs/zh-CN/claude-platform-on-aws.md) 上，受限制的族别名解析为您的组织的设置允许的族的最新版本，替换通知指明该版本。Claude Code 仅当族的每个版本都受限制时才拒绝 `/model <alias>`。在 v2.1.205 之前，族别名仅基于其最新版本被替换或拒绝，即使同一族的较旧版本被允许。

**要做什么：**

* 运行 `/model` 从您的组织允许的模型中选择。受限制的模型从选择器中隐藏。
* 如果受限制的模型在 `--model`、`ANTHROPIC_MODEL`、设置文件的 `model` 字段或[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-a-model)、skill 或命令的 `model` frontmatter 中设置，删除或更新该值，以便通知不会再次出现
* 如果您需要访问受限制的模型，请要求您的组织管理员启用它。请参阅[组织模型限制](https://code.claude.com/docs/zh-CN/model-config.md#organization-model-restrictions)。

### Can't switch to the default model

您选择了 Default 模型，例如通过在 `/model` 选择器中选择 Default 行或键入 `/model default`。Claude Code 拒绝了切换，因此会话保持其当前模型。

```text theme={null}
Can't switch to the default model: your organization's managed settings block it (claude-opus-4-6) in "deniedModels", and none of the models they allow can be used as the default instead. Ask your administrator to update "deniedModels" or "availableModels".
```

冒号后的措辞指明阻止切换的内容：

* **`your organization's managed settings block it ... in "deniedModels"`**：托管拒绝列表阻止了 Default 选项解析到的模型
* **`your organization allows only the models listed in "availableModels"`**：托管 [`availableModels`](https://code.claude.com/docs/zh-CN/model-config#restrict-model-selection) 允许列表，其 [`availableModelsMatch`](https://code.claude.com/docs/zh-CN/settings-reference#availablemodelsmatch) 设置为 `"exact"`，未包含 Default 选项解析到的模型
* **`Claude Code couldn't read your organization's managed settings to check which models they allow`**：[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)无法读取，Claude Code 拒绝切换而不是未检查地应用它

**要做什么：**

* 对于 [`deniedModels`](https://code.claude.com/docs/zh-CN/settings-reference#deniedmodels) 和 `availableModels` 措辞，运行 `/model` 并按名称选择您的组织允许的模型
* 要求您的管理员更新消息中提到的托管设置
* 对于 `couldn't read` 措辞，重启 Claude Code；如果它继续发生，要求您的管理员检查托管设置

如果会话改为在这些托管设置下以 `Claude Code can't start` 消息启动失败，请参阅 [Managed settings block the default model](#managed-settings-block-the-default-model)。

### Model switch was blocked by a PreModelSwitch hook

[PreModelSwitch hook](https://code.claude.com/docs/zh-CN/hooks.md#premodelswitch) 没有批准您或客户端请求的模型切换，因此会话保持其当前模型。当切换来自 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 主机或 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 而不是您键入的命令时，消息显示为 `Model switch blocked by a PreModelSwitch hook` 而不指明目标模型。

```text theme={null}
Model switch to Opus 4.6 was blocked by a PreModelSwitch hook: Opus 4.6 is retired for this project. Use a newer model.
```

冒号后的原因说明拒绝切换的原因：

* **hook 写入的原因**：PreModelSwitch hook 在[拒绝切换或要求确认](https://code.claude.com/docs/zh-CN/hooks.md#premodelswitch-decision-control)时提供了该原因。解决它要求的内容，或选择您的 hook 允许的模型。
* **`PreModelSwitch hook <name> did not respond before its timeout`**：在其[超时](https://code.claude.com/docs/zh-CN/hooks.md#timeouts)之前不回答的 hook 阻止切换。修复挂起的命令或提高该 hook 的 `timeout`，然后再次切换。
* **`confirmation required, and this session cannot ask`**：hook 回答 `ask` 而没有原因，控制请求无法显示确认提示。[`-p` 运行](https://code.claude.com/docs/zh-CN/headless)中的 `/model` 命令以原因后的 `(run /model interactively to confirm)` 报告相同条件。从交互式会话进行切换，或更改 hook 对此模型的决定。
* **`so organization-managed PreModelSwitch hooks could not be checked`**：v2.1.323 之前的 Claude Code 在无法判断您的[托管插件](https://code.claude.com/docs/zh-CN/settings-reference.md#enabledplugins)提供了哪些 PreModelSwitch hook 时会拒绝切换。此短语之前的文本指出了失败的内容。要停止拒绝，请更新 Claude Code。若还要让失败插件的 hook 运行起来，请修复该插件或联系管理员。有关详细信息，请在 shell 中启动 `claude --debug` 并切换模型，然后阅读[调试日志](https://code.claude.com/docs/zh-CN/hooks.md#debug-hooks)。
* **`a PreModelSwitch hook failed before answering`** 或 **`PreModelSwitch hooks were cancelled (the control stream closed) before answering`**：hook 运行在没有判决的情况下结束，Claude Code 不将其视为批准。运行 `claude --debug` 以查看失败的内容，然后再次切换。

在 v2.1.260 之前，托管插件的拒绝消息为 `plugin hooks could not be loaded, so PreModelSwitch hooks could not be checked; see the debug log`。Claude Code 重试了一次插件加载，然后在会话中拒绝了后来的切换，即使您的组织没有管理任何插件。在这些版本上重启会话以再次运行插件加载。

### Couldn't save it as your default

您选择了一个模型以保存为您的默认值，例如使用 `/model <name>` 或 `/model` 选择器中的 `Enter`，Claude Code 无法将选择写入您的用户设置文件 `~/.claude/settings.json`。切换本身已应用，因此当前会话在您选择的模型上运行，但您的默认值保持不变，下一个会话在旧值上启动。

```text theme={null}
Set model to Fable 5.1 for this session only · couldn't save it as your default: ~/.claude/settings.json can't be written (EROFS)
```

文件路径后的原因说明失败的内容：

* **`can't be written (<code>)`**：写入失败，显示括号中的操作系统错误代码，如 `EROFS`（当文件或其链接到的文件位于拒绝写入的文件系统上时）。使文件可写并再次切换。如果另一个工具生成文件，请在该工具中设置 `model` 键；请参阅[您在 Claude Code 中所做的更改在新会话中丢失](https://code.claude.com/docs/zh-CN/settings.md#a-change-you-made-in-claude-code-is-lost-in-new-sessions)。
* **`isn't valid JSON`**：磁盘上的文件无法解析，Claude Code 保持不动而不是覆盖它无法读回的内容。修复语法错误，然后再次切换；请参阅[修复损坏的设置文件](https://code.claude.com/docs/zh-CN/settings.md#fix-a-broken-settings-file)。

以 `couldn't confirm it was saved as your default (~/.claude/settings.json is still being written)` 结尾的通知意味着写入在三秒后未完成。它在后台继续，因此默认值可能仍然被保存；检查您的下一个会话启动的模型，或再次运行 `/model <name>`。

在 v2.1.265 之前，即使写入失败，通知也会说模型已 `saved as your default for new sessions`。

### Advisor 的能力低于当前主模型

您的 [advisor 模型](https://code.claude.com/docs/zh-CN/advisor.md#choose-an-advisor-model)排名低于会话的主模型，因此 Claude Code 保留该选择，但不会将 advisor 附加到主模型的请求上。

```text theme={null}
Advisor set to Opus 4.8
Note: Opus 4.8 is less capable than the current main model (Sonnet 5.5), so the advisor will not activate. Choose a more capable advisor, or switch to a smaller main model.
```

其他消息报告相同的情况：

* 在交互式会话中，通知显示 `Advisor will not activate on the main model (advisor is less capable). Subagents may still use it and may use more tokens · /advisor`。
* 当您在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下使用 `--advisor` 标志启动，且该运行不是[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)时，会向 stderr 输出一条警告，运行仍会开始。警告为 `"<advisor>" cannot advise "<main model>" (the advisor must be at least as capable as the main model). The advisor will not be used for the main model.`。交互式会话只会将该警告写入[调试日志](#configuration-warnings)。

**要做什么：**

* 选择排名更高的 advisor 或排名更低的主模型。[选择 advisor 模型](https://code.claude.com/docs/zh-CN/advisor.md#choose-an-advisor-model)展示了排名，并列出每个主模型可接受的 advisor。
* 如果您希望该 advisor 能够为其模型提供建议的[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)继续使用它，请保留 advisor 设置

在 v2.1.287 之前，Claude Code 对若干组合的排名不同。它会在 Sonnet 5.5 advisor 搭配 Opus 4.7 或 Opus 4.8 主模型时显示此提示，而现在接受该组合。它还会附加一些现在会产生此提示的 advisor，例如 Opus 4.8 advisor 搭配 Sonnet 5.5 主模型。

### thinking.type.enabled is not supported for this model

您的 Claude Code 版本早于所选模型的最低版本。CLI 发送了模型不再接受的思考配置。

```text theme={null}
API Error: 400 ... "thinking.type.enabled" is not supported for this model. Use "thinking.type.adaptive" and "output_config.effort" to control thinking behavior.
```

**要做什么：**

* 运行 `claude update` 并重启 Claude Code。Opus 4.7 需要 v2.1.111 或更高版本。Opus 4.8 需要 v2.1.154 或更高版本。Sonnet 5 需要 v2.1.197 或更高版本。Opus 5 需要 v2.1.219 或更高版本。Opus 5.5 需要 v2.1.280 或更高版本。Sonnet 5.5 需要 v2.1.284 或更高版本
* 在[稳定版发布渠道](https://code.claude.com/docs/zh-CN/setup.md#configure-release-channel)上，更新不会让您越过最新的稳定版本，而该版本仍可能早于这些版本。请切换到 latest 渠道，然后更新
* 如果您无法升级，运行 `/model` 并选择 Opus 4.6 或 Sonnet 4.6
* 如果您在 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 中遇到这个，升级 SDK 包。Opus 4.8 需要 TypeScript SDK v0.3.154 或更高版本和 Python SDK v0.2.88 或更高版本。Sonnet 5 需要 TypeScript SDK v0.3.197 或更高版本。Opus 5 需要 TypeScript SDK v0.3.219 或更高版本。Opus 5.5 需要 TypeScript SDK v0.3.280 或更高版本。Sonnet 5.5 需要 TypeScript SDK v0.3.284 或更高版本

### Effort isn't available with thinking turned off

您关闭了[扩展思考](https://code.claude.com/docs/zh-CN/model-config.md#extended-thinking)并以高于 `high` 的 [effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)运行。模型不接受该组合，因此 API 拒绝了请求。

```text theme={null}
API Error: Effort 'xhigh' isn't available with thinking turned off on this model · run /effort high to continue, or turn thinking back on (unset MAX_THINKING_TOKENS=0)
```

`·` 后的提示因会话而异：在非交互式会话中，它显示为 `use --effort high (or the effortLevel setting)`，在 Claude Desktop app 运行的会话中，它显示为 `you can lower effort to High`。

**要做什么：**

* [降低 effort 级别](https://code.claude.com/docs/zh-CN/model-config.md#set-the-effort-level)到 `high` 或以下。
* 重新打开思考，例如通过取消设置 [`MAX_THINKING_TOKENS`](https://code.claude.com/docs/zh-CN/env-vars) 或从您的设置中删除 [`"alwaysThinkingEnabled": false`](https://code.claude.com/docs/zh-CN/settings-reference#alwaysthinkingenabled)。

在 v2.1.242 之前，Claude Code 显示了 API 自己的消息：`API Error: 400 output_config.effort 'xhigh' is not supported when thinking is disabled on this model. Use effort 'high' or below, or enable thinking.` 在 v2.1.251 之前，Claude Code 以您设置的 effort 级别发送请求，因此 Opus 5 拒绝了关闭思考时高于 `high` 的每个请求。Claude Code 现在向它知道拒绝该组合的模型（如 Opus 5）改为发送 effort `high`。

### 思考预算超过输出限制

配置的扩展思考预算超过最大响应长度，因此实际答案没有剩余空间。

```text theme={null}
API Error: 400 ... max_tokens must be greater than thinking.budget_tokens
```

**要做什么：**

* 将 [`CLAUDE_CODE_MAX_OUTPUT_TOKENS`](https://code.claude.com/docs/zh-CN/env-vars) 提高到思考预算以上
* 请参阅 [`MAX_THINKING_TOKENS` 变量](https://code.claude.com/docs/zh-CN/env-vars#variables)以了解预算如何与输出长度交互

### Response exceeded the output token maximum

Claude 的回复达到了请求允许的最大输出 token 数，并在该处被截断：

```text theme={null}
API Error: Claude's response exceeded the ... output token maximum. To configure this behavior, set the CLAUDE_CODE_MAX_OUTPUT_TOKENS environment variable.
API Error: Claude's response exceeded the 64000 output token maximum for a request sent without streaming. The CLAUDE_CODE_MAX_OUTPUT_TOKENS environment variable cannot raise this limit.
```

提及 `a request sent without streaming` 的形式表示某个流式请求失败，Claude Code 以非流式方式重新发送了该请求，这会将回复限制在 64,000 个输出 token 以内。在 v2.1.299 之前，此类重新发送的请求上被截断的回复会在不显示此消息的情况下结束轮次，就像回复已经完整一样。

**解决方法：**

* 如果 Claude 在回复被截断之前已写了一些文本，请在交互式会话中回复 `continue` 以请求其余内容。该文本会保留在对话中。
* 如果消息提示设置 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`，请参阅 [`CLAUDE_CODE_MAX_OUTPUT_TOKENS`](https://code.claude.com/docs/zh-CN/env-vars) 了解该值的上限，并参阅[设置环境变量](https://code.claude.com/docs/zh-CN/env-vars.md#set-environment-variables)了解在何处设置
* 若要使每次回复都不超过限制，请让 Claude 分成更小的部分输出，例如每次回复一个文件或一个章节

### 工具使用或思考块不匹配

对话历史以不一致的状态到达 API。

```text theme={null}
API Error: 400 due to tool use concurrency issues. Run /rewind to recover the conversation.
API Error: 400 orphaned tool_result in conversation history. Run /rewind to recover the conversation.
API Error: 400 duplicate tool_use ID in conversation history. Run /rewind to recover the conversation.
API Error: 400 ... unexpected `tool_use_id` found in `tool_result` blocks
API Error: 400 ... thinking blocks ... cannot be modified
```

所有变体意味着相同的事情：历史中 `tool_use`、`tool_result` 和 `thinking` 块的序列不再与 API 期望的匹配。

**要做什么：**

* 如果您使用 Opus 4.7 或 Opus 4.8，首先运行 `claude update`。v2.1.156 之前的版本可能在正常工具使用期间触发此错误，`/rewind` 不会清除它。
* 运行 `/rewind`，或按 Esc 两次，回退到损坏轮次之前的检查点并从那里继续。请参阅[检查点](https://code.claude.com/docs/zh-CN/checkpointing.md)以了解如何创建和恢复检查点。

### Invalid data in redacted\_thinking block

API 拒绝了请求，返回 400，因为它无法接受对话历史中较早轮次携带的 `redacted_thinking` 块。

```text theme={null}
API Error: 400 ... Invalid `data` in `redacted_thinking` block
```

Claude Code 将对话的较早思考排除在请求之外并重试一次，因此会话继续而不显示错误。在 v2.1.282 之前，Claude Code 保留被拒绝的块，每个后来的轮次都以相同错误失败。

**要做什么：**

* 如果您在 v2.1.281 或更早版本上，每一轮都失败，显示此错误，运行 `claude update` 并恢复会话
* 如果错误持续，运行 `/clear` 以启动不携带该块的对话

### Unsupported tool content removed

当 Claude Code 直接连接到 Anthropic API 并加载或预览保存的会话时，它删除 Anthropic API 不接受的工具内容，并在两个思考块之间被删除内容所在的位置留下此行：

```text theme={null}
[Unsupported tool content removed]
```

当 Anthropic API 以外的东西以 API 的格式回答时，这样的内容到达会话文件，通常是通过 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 设置的第三方代理，它转换另一个提供商的工具调用。Claude Code 仅在会话直接连接到 Anthropic API 时删除它，并在会话通过代理或在另一个提供商上运行时按原样加载保存的历史。在 v2.1.246 之前，Claude Code 将工具使用及其结果发送回 API，恢复会话的每一轮都失败，显示 400 错误，如 `messages.1.content.0.server_tool_use.name: Input should be 'web_search', 'web_fetch', ...`。

**要做什么：**

* 当您看到占位符行时，无需任何操作。会话在没有已删除内容的情况下继续。
* 如果恢复会话的每一轮都失败，显示 400 错误，运行 `claude update` 并再次恢复会话。v2.1.246 之前的版本不删除内容。

### role 'system' must precede an 'assistant' message

API 拒绝了请求，返回 400，因为系统消息位于对话中它不接受的位置：

```text theme={null}
API Error: 400 messages.6: role 'system' must precede an 'assistant' message or end the array; ...
```

Claude Code 将其一些提醒和附件文本作为系统消息发送到对话中。当 API 拒绝其中一条的位置时，Claude Code 重试请求一次，将该文本作为普通用户消息发送。API 的同类位置措辞，如 `use the top-level 'system' parameter for the initial system prompt`，获得相同的恢复。

当错误确实出现时，被拒绝的系统消息不是 Claude Code 可以删除的。这通常意味着 Claude Code 和 API 之间的代理或 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)添加了自己的系统消息。

**要做什么：**

* 如果错误在通过 [`ANTHROPIC_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 配置的代理或网关后的每一轮上重复，不使用代理进行连接以确认来源，并向运营它的人报告错误
* 运行 `/clear` 以启动新对话。如果错误也在那里返回，原因在请求路径上，而不在保存的对话中。

在 v2.1.280 之前，Claude Code 不识别此措辞，因此当被拒绝的系统消息是 Claude Code 本身发送的时，错误也出现，对话的每个后来轮次都以相同方式失败。

### Invalid encrypted\_content in search\_result block

API 拒绝了请求，返回 400，因为对话历史包含它无法解密的托管网络搜索内容。措辞指明它无法读取的字段：

```text theme={null}
API Error: 400 ... Invalid `encrypted_content` in `search_result` block
API Error: 400 ... Invalid `encrypted_index` in `text` block
API Error: 400 ... Failed to decrypt web search result content
API Error: 400 ... Invalid `encrypted_stdout` in `encrypted_code_execution_result` block
```

来自 API 的托管[网络搜索工具](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-search-tool)的结果携带只有 API 可以读取的加密字段。`encrypted_stdout` 措辞指的是读取这样的结果的托管代码执行程序的输出，API 也会对其加密。API 拒绝重放它无法解密的内容的请求，如为不同组织生成的内容。

Claude Code 自己的 [WebSearch 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#websearch-tool-behavior)将搜索结果记录为纯文本，因此这些块通常通过自己运行了托管网络搜索的代理或 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)到达对话。

对于三个网络搜索措辞，Claude Code 将搜索调用、结果和引用排除在它发送的内容之外并重试请求一次，因此会话继续而不显示错误。`encrypted_stdout` 措辞没有这样的恢复，因此该消息仍然会显示给您。在 v2.1.282 之前，Claude Code 也保留了被拒绝的网络搜索块，每个后来的轮次和 `/compact` 都以相同方式失败。

**要做什么：**

* 如果您在 v2.1.281 或更早版本上，每一轮都失败，显示网络搜索措辞之一，运行 `claude update` 并恢复会话
* 如果错误持续，或消息提到 `encrypted_stdout`，运行 `/rewind` 回退到添加内容的轮次之前的检查点，或运行 `/clear` 启动不携带它的对话
* 如果您在代理或网关后运行 Claude Code，向运营它的人报告错误

### 使用政策拒绝

API 拒绝了响应，因为对话中的内容触发了[使用政策](https://www.anthropic.com/legal/aup)检查。

如果消息包含 `` Details: `[reasoning_extraction]` `` 行，请参阅[保护措施标记了索取 Claude 推理过程的请求](#safeguards-flagged-a-request-for-claudes-reasoning)。

消息包括请求 ID 和消息 ID，如果您认为拒绝不正确，可以将其提供给支持人员。

```text theme={null}
API Error: Opus 4.6 can't help with this. Start a new session to continue.

Send feedback with /feedback or learn more: https://www.anthropic.com/legal/aup
```

消息指明拒绝的模型，或当没有记录模型时显示 `Claude`。

只要被标记的内容仍在对话中，您在发送下一条消息时就可能看到相同的拒绝，包括使用 `--continue` 或 `--resume` 重新打开会话之后。在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud's Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 和 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 上，此消息还涵盖被模型安全措施标记为网络安全主题的请求。请参阅[安全措施标记了网络安全主题](#safety-measures-flagged-a-cybersecurity-topic)。

在 v2.1.219 之前，消息显示为 `Claude Code is unable to respond to this request, which appears to violate our Usage Policy (https://www.anthropic.com/legal/aup). Please double press esc to edit your last message or start a new session for Claude Code to assist with a different task.`

**要做什么：**

* 按 Esc 两次或运行 `/rewind` 回退到触发拒绝的轮次之前的检查点，然后重新表述或采取不同的方法。请参阅[检查点](https://code.claude.com/docs/zh-CN/checkpointing.md)。
* 如果您无法识别哪个轮次导致了它，运行 `/clear` 在同一项目中启动新对话。您之前的对话保留在磁盘上，并在 `/resume` 中保持可用。
* 在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)(`-p`) 中，由于无法回退，请在不带 `--continue` 的新会话中使用重新表述的提示词重试。政策检查因模型而异，因此使用 `--model` 切换到不同的模型在某些情况下也可能解决拒绝。

### 安全措施标记了网络安全主题

模型的安全措施将对话中的内容标记为网络安全主题。消息指明标记请求的模型：

```text theme={null}
API Error: Opus 4.8's safeguards flagged this message. Our intentionally broad safeguards allow us to deliver more capabilities faster, but can sometimes flag legitimate cybersecurity work. Send feedback with /feedback or learn more: https://support.claude.com/en/articles/14604842-real-time-cyber-safeguards-on-claude
```

如果消息包含以下某一行，请参阅该标志对应的部分：

* `` Details: `[reasoning_extraction]` ``：[安全措施标记了对 Claude 推理过程的请求](#safeguards-flagged-a-request-for-claudes-reasoning)
* `` Details: `[cryptanalysis]` ``：[密码分析标志的回退](https://code.claude.com/docs/zh-CN/model-config.md#fallback-for-cryptanalysis-flags)

此消息链接到 [Cyber Verification Program](https://support.claude.com/en/articles/14604842-real-time-cyber-safeguards-on-claude)，该计划为合法的网络安全工作授予访问权限。具有[自动模型回退](https://code.claude.com/docs/zh-CN/model-config.md#automatic-model-fallback)的模型会显示不同的消息；在 Opus 5.5 和 Sonnet 5.5 上，该消息以 `<model>'s safeguards flagged this session` 开头。该部分还介绍了 Claude Code 何时会改为切换模型。

在 [Amazon Bedrock](https://code.claude.com/docs/zh-CN/amazon-bedrock.md)、[Google Cloud 的 Agent Platform](https://code.claude.com/docs/zh-CN/google-vertex-ai.md) 和 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 上，网络安全标记会改为产生[使用政策拒绝](#usage-policy-refusal)消息。

**要做什么：**

* 如果您的工作需要此内容，通过 [Cyber Verification Program](https://support.claude.com/en/articles/14604842-real-time-cyber-safeguards-on-claude) 申请访问权限
* 如果您的请求不是关于网络安全主题，运行 `/feedback` 报告误报
* 要继续在同一会话中工作，按 Esc 两次或运行 `/rewind` 回退到触发标记的轮次之前的检查点，然后采取不同的方法。请参阅[检查点](https://code.claude.com/docs/zh-CN/checkpointing.md)。

如果您看到的消息措辞与以下某一项相同，则说明这是早期 Claude Code 版本中的同一判定：

* 在 v2.1.219 至 v2.1.296 版本中，消息还可能在结尾句之前包含 `Apply to the Cyber Verification Program to reduce these interruptions.`
* 在 v2.1.203 至 v2.1.218 版本中，消息内容为 `<model> has safety measures that flagged this message for a cybersecurity topic. To learn about the Cyber Verification Program and apply for access, visit our help center:`，后跟相同的帮助中心链接。在交互式会话中，其后还会接着显示 `If you were not engaging in a cybersecurity topic, please send feedback via /feedback.`
* 在 v2.1.203 之前，消息内容为 `<model>'s safeguards flagged this message for a cybersecurity topic. If your work requires this access, you can apply for an exemption:`，后跟豁免申请表链接

### 保护措施标记了索取 Claude 推理过程的请求

API 拒绝了该请求，因为保护措施将其标记为要求模型在响应中复述其内部推理过程。API 将此[拒绝类别](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#refusal-response)命名为 `reasoning_extraction`，拒绝消息包含以下行：

```text theme={null}
Details: `[reasoning_extraction]`
```

在 v2.1.234 之前，拒绝消息不包含 `Details` 行。

**要做什么：**

* 删除或改写任何要求 Claude 逐字或以固定格式写出其思考或推理过程的指令，例如 `<thinking>` 部分、草稿区部分或 JSON 输出中的 `reasoning` 字段。该指令可能位于您的提示词中，也可能位于 Claude Code 随其加载的自定义内容中，例如 CLAUDE.md、skill、子代理提示词、输出样式或 MCP 工具描述。
* 要检查某个自定义内容是否为触发原因，请在终端中运行 [`claude --safe-mode`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 以启动禁用自定义内容的会话，然后发送相同的提示词
* 更改自定义内容后，启动新会话
* 要改写您已发送的提示词，请参阅[回退并总结](https://code.claude.com/docs/zh-CN/checkpointing.md#rewind-and-summarize)
* 您仍然可以要求 Claude 解释其答案。可以要求简短的解释、结果背后的依据，或其所执行操作的摘要。要阅读 Claude 思考的摘要，请参阅 [`showThinkingSummaries`](https://code.claude.com/docs/zh-CN/settings-reference#showthinkingsummaries)。
* 有关更多示例，以及改写后的请求仍被拒绝时该怎么做，请参阅[将推理保留在思考块中](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#keep-reasoning-in-thinking-blocks)

### Output blocked by content filtering policy

API 的输出内容过滤器中止了 Claude 正在生成的响应。消息文本来自 API：

```text theme={null}
API Error: Output blocked by content filtering policy
```

**要做什么：**

* 重新表述您的上一条消息或采取不同的方法
* 要回退到触发拦截的轮次之前的检查点，请按 Esc 两次或运行 `/rewind`。请参阅[检查点](https://code.claude.com/docs/zh-CN/checkpointing.md)

## 命令行错误

这些错误来自 `claude` 命令行及其子命令、您在提示符处提交的命令名称，以及 `/security-review` 等在其提示词运行前通过执行 shell 命令收集上下文的命令。它们也可能来自会重新启动 CLI 的 `/tui`。

### `--bg` 与 `--print` 冲突

此消息需要 Claude Code v2.1.198 或更高版本。您在同一次 `claude` 调用中将 `--bg` 与 `-p` 或 `--print` 组合使用。`--bg` 会启动一个[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#from-your-shell)，您稍后可通过 `claude agents` 附加到该会话；而 `--print` 以[非交互方式](https://code.claude.com/docs/zh-CN/headless.md)运行，永远不会启动 `claude agents` 所附加的交互式会话。在 v2.1.198 之前，这种组合会静默创建一个永远无法附加的后台作业。

```text theme={null}
--bg and --print conflict: --print never starts the interactive session that `claude agents` attaches to, so the job would be unattachable. The prompt is the positional — drop --print: `claude --bg '<task>'`.
```

**解决方法：**

* 去掉 `-p` 或 `--print`。`--bg` 将提示词作为其位置参数，因此 `claude --bg "<task>"` 就是完整的命令。请参阅[从 shell 中 Dispatch 新的 Agent](https://code.claude.com/docs/zh-CN/agent-view.md#from-your-shell)。
* 若要以非交互方式运行提示词并打印结果，而不是创建后台会话，请去掉 `--bg` 并运行 `claude -p "<task>"`

### Couldn't tell whether `--bg` is a flag or text

您运行 `claude` 时，`--bg` 或 `--background` 所在的位置让 Claude Code 无法判断您是想将其用作后台标志还是文本。该命令没有启动任何内容，打印了下面这一行，并以退出码 1 退出：

```text theme={null}
Couldn't tell whether --bg is a flag or text here, so nothing was started. To start a background session put it first: claude --bg <prompt>
```

如果您输入的是 `--background`，这一行中显示的将是 `--background`。

**解决方法：**

* 要启动[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#from-your-shell)，请在 shell 中将该标志放在最前面重新运行命令：`claude --bg --name nightly-audit "<task>"`

### 系统提示词标志与其文件形式冲突

您在一次 `claude` 调用中同时传入了 [`--append-subagent-system-prompt`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 和 `--append-subagent-system-prompt-file`，因此 `claude` 以退出码 1 退出，而不是启动会话：

```text theme={null}
Error: Cannot use both --append-subagent-system-prompt and --append-subagent-system-prompt-file. Please use only one.
```

在 v2.1.283 之前，当您将 `--system-prompt` 与 `--system-prompt-file` 一起传入，或将 `--append-system-prompt` 与 `--append-system-prompt-file` 一起传入时，`claude` 也会以同样的方式退出，因为这些成对的标志会相互冲突，而不是[组合使用](https://code.claude.com/docs/zh-CN/cli-reference.md#system-prompt-flags)。在这些版本中，消息会指出您组合使用的那一对标志。

**解决方法：**

* 保留标志的一种形式并去掉另一种。若要将固定的提示词文件与每次运行的文本组合，请在启动前将文本合并到文件中，而不是同时传入两个标志

### Invalid `--agents` configuration

您传给 `--agents` 的值无效，因此 `claude` 以退出码 1 退出，而不是启动会话。当您传入 `--safe-mode` 或设置 [`CLAUDE_CODE_SAFE_MODE`](https://code.claude.com/docs/zh-CN/env-vars#variables) 时，Claude Code 会完全忽略 `--agents`。使用 `--resume` 或 `--continue` 时，内联 JSON 值不会被检查，会话会正常启动；从文件读取的值则在每次启动时都会被检查。在 v2.1.242 之前，Claude Code 无论如何都会启动会话。

```text theme={null}
Error: Invalid --agents configuration:
<what failed>
```

第一行之后的内容取决于该值失败的方式。Claude Code 按顺序运行以下检查，并在第一个失败的检查处停止。如果您的值有两类问题，您只有在修复第一类问题后才会看到第二类：

1. 当值以 `{` 开头但无法解析为 JSON，或 `--agents` 文件的内容无法解析时，Claude Code 会打印一行 `invalid JSON:`，其中包含 JSON 解析器自身的消息
2. 当值可以解析，但某个 Agent 定义不符合 [CLI 定义的子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-the-subagent-scope)的 schema 时，Claude Code 会为每个问题打印一行
3. 当 Agent 名称以 `-` 开头时，Claude Code 会打印 `<name>: agent names must not start with '-'`

当问题行超过 20 行时，Claude Code 会打印前 20 行，并将其余部分替换为 `…and N more`。

使用 `--print` 时，`--agents` 还接受 [JSON 文件的路径](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-the-subagent-scope)来代替内联对象。在 v2.1.281 之前，`--agents` 只接受内联 JSON，并将文件路径视为无效 JSON。文件形式有其自身的拒绝情况，会代替此消息打印出来，包括以下几种：

* **`Error: --agents takes a JSON object, or a file path only with --print (-p)`**：Claude Code 在交互式会话中将该值读取为文件路径。请以内联 JSON 的形式传入定义，或添加 `-p` 以从文件读取定义。
* **`Error: --agents file not found: <path>`**：该路径下不存在文件。不以 `{` 开头且不是有效 JSON 的值会被读取为路径，因此被 shell 破坏的内联 JSON 也可能以这种方式失败。请检查路径或引号，然后再次运行命令。

**解决方法：**

* 修复消息列出的每个问题，然后再次运行命令。请参阅 [CLI 定义的子代理可接受的字段](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-the-subagent-scope)。

### Cloud sessions cannot be created from a `--restricted` session

当您使用 [`--restricted`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 启动会话时，Claude Code 会拒绝从该会话创建[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#from-terminal-to-cloud)，因为新会话将在受限进程之外运行，不会强制执行受限模式。Claude Code 在客户端拒绝，且发生在联系服务器之前，因此不会创建任何云端会话：

```text theme={null}
Cloud sessions cannot be created from a --restricted session: they would not enforce it.
```

**解决方法：**

* 在受限会话中本地运行该任务
* 如果您能控制会话的启动方式，请不带 `--restricted` 启动一个新的 `claude` 会话，并从那里创建云端会话

在 v2.1.248 之前，Claude Code 没有 `--restricted` 标志；更早的版本会以未知选项错误拒绝该标志本身。

### Cloud sessions are disabled by your organization's policy

您组织的 `allow_remote_sessions` 策略已关闭，因此[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)以及使用云端会话的命令均不可用：

```text theme={null}
Cloud sessions are disabled by your organization's policy. Contact your organization admin to enable them.
```

当您[从终端创建云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#from-terminal-to-cloud)时，以及当您提交需要云端会话的命令（例如 `/teleport`、`/remote-env` 或 `/web-setup`）时，会出现此消息。在 v2.1.268 之前，提交这些命令之一会返回 [`Unknown command`](#unknown-command)。

如果您的组织应用了 [HIPAA 配置](https://code.claude.com/docs/zh-CN/hipaa-setup.md)，请参阅 [HIPAA 配置下的云端会话和 Remote Control](https://code.claude.com/docs/zh-CN/hipaa-setup.md#cloud-sessions-and-remote-control-under-the-hipaa-configuration)。如果消息改为指出此会话正在使用的凭据，并以 `Cloud sessions use your claude.ai login.` 结尾，请参阅 [Cloud sessions use your claude.ai login](#cloud-sessions-use-your-claude-ai-login)。如果 Claude Code 根本无法加载您组织的策略，您会看到[另一条消息](#couldnt-verify-your-organizations-policy-for-cloud-sessions)。

**解决方法：**

* 继续在本地会话中工作

### Cloud sessions use your claude.ai login

当[策略拒绝消息](#cloud-sessions-are-disabled-by-your-organizations-policy)指出此会话正在使用的某个凭据并以这句话结尾时，说明 Claude Code 检查的是签发该凭据的组织的云端会话策略。该组织可能与您的 claude.ai 登录所属的组织不同：

```text theme={null}
Cloud sessions are disabled by your organization's policy. This session is using ANTHROPIC_API_KEY, so Claude Code checked the policy for the organization that key belongs to. Cloud sessions use your claude.ai login.
```

最后一句话表示云端会话使用的是您的 claude.ai 登录，而不是该凭据。当您从 shell 启动、恢复云端会话或向其发送消息时（例如使用 `--cloud` 或 `--teleport`），会出现这种形式。在 v2.1.296 之前，这种情况下 Claude Code 也会打印提示您联系组织管理员的那种形式。

### Couldn't verify your organization's policy for cloud sessions

这些消息表示 Claude Code 无法加载您组织的策略，而它在创建、恢复[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)或向其发送消息之前都会检查该策略。当策略请求尚未完成时，消息为：

```text theme={null}
Couldn't verify your organization's policy for cloud sessions. Check your network connection and try again.
```

在会话内部，需要云端会话的命令（例如 `/teleport` 或 `/web-setup`）也会给出此消息。即使您的 shell 会打印 `Cloud sessions aren't available:` 形式的消息，它也会给出此消息，并且其第二句为 `Check your network connection, then restart Claude Code and try again.`

一旦策略请求失败，消息会说明失败的原因。这适用于您使用 `--cloud` 或 `--teleport` 等标志从 shell 启动、恢复云端会话或向其发送消息的情况。当无法连接到 API 时，消息为：

```text theme={null}
Cloud sessions aren't available: couldn't reach api.anthropic.com to load your organization's policy. Check your network or proxy.
```

其他失败情况以相同的开头加上各自的原因，例如代理以 HTTP 403 拒绝了请求、服务器错误，或 API 不接受的凭据。当 API 不接受此会话用来代替您的 claude.ai 登录的凭据（例如 `ANTHROPIC_API_KEY` 环境变量）时，消息还可能指出该凭据并提示您取消设置它：

```text theme={null}
Cloud sessions aren't available: api.anthropic.com didn't accept this session's credentials when Claude Code asked for your organization's policy. Cloud sessions use your claude.ai login. ANTHROPIC_API_KEY is set, so this session is using API-key auth — unset it (or run in a shell without it) to use cloud sessions.
```

在 v2.1.296 之前，这些失败情况也会打印 `Couldn't verify` 消息。

**解决方法：**

* 对于 `Couldn't verify` 消息，请检查网络连接后重试。如果在会话内部，请先重启 Claude Code
* 对于 `Cloud sessions aren't available:` 消息，请根据其原因采取相应措施，例如检查代理或取消设置其指出的凭据，然后再次运行该命令

### Nothing was stashed because a folder replaced a tracked file

此消息表示您检出中原本是 git 跟踪文件或链接的位置，现在是一个文件夹。它会在您将[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#from-cloud-to-terminal)拉取到终端（例如使用 `claude --teleport` 或 `/teleport`）时选择 stash 选项后出现。对这种状态执行 stash 可能会删除文件夹中的文件，因此 Claude Code 会拒绝 stash，并保持您的检出和索引不变：

```text wrap theme={null}
Error: Nothing was stashed: "f" is now a folder in place of a tracked file or link, and stashing could delete what's in it for good. Commit the change or move the folder somewhere else, then try again.
```

**解决方法：**

* 按照消息所述，提交该更改或将文件夹移到其他位置，然后再次运行 teleport

### `--json-schema` 的值不是有效的 JSON Schema

您在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md#get-structured-output)下传给 [`--json-schema`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 的 schema 未能通过 JSON Schema 编译，因此 `claude` 以退出码 1 退出，而不是运行提示词。在 v2.1.205 之前，无效的 schema 会产生非结构化输出且不报错，并且任何使用 `format` 关键字的 schema 都会被视为无效。

```text theme={null}
Error: --json-schema is not a valid JSON Schema: data/type must be equal to one of the allowed values
```

第二个冒号之后的文本是验证器的诊断信息，会指出失败的关键字或位置。使用 `format` 关键字的 schema（例如 `"format": "email"`）是有效的：Claude Code 将 `format` 作为注解接受，但不强制执行。

Claude Code 在 schema 编译之前会运行两项检查：对于无法解析为 JSON 的值，它会以 `Error: --json-schema is not valid JSON` 拒绝；对于是有效 JSON 但不是对象的值，它会以 `Error: --json-schema must be a JSON object` 拒绝。

**解决方法：**

* 修复诊断信息指出的 schema 部分，然后重新运行命令
* 请参阅[获取结构化输出](https://code.claude.com/docs/zh-CN/headless.md#get-structured-output)，了解可用的 schema 和命令示例

### Settings file exceeds the 2MiB limit

您传给 [`--settings`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 的文件大于 2 MiB，因此 `claude` 在启动时以退出码 1 退出，而不是加载该文件。在 v2.1.214 之前，Claude Code 读取文件时不检查大小，数 GB 的文件或 `/dev/zero` 之类的设备文件会使内存无限增长。

```text theme={null}
Error: Settings file exceeds the 2MiB limit: /path/to/settings.json
```

对于不是常规文件的 `--settings` 路径，Claude Code 也会以同样方式拒绝：设备、FIFO 或套接字会报告 `Error: Cannot use settings file (Not a regular file (device, FIFO, or socket))`，后跟路径；目录则会报告 `EISDIR` 原因。

**解决方法：**

* 将 `--settings` 指向一个小于 2 MiB 的常规 JSON 设置文件。有关格式，请参阅[设置](https://code.claude.com/docs/zh-CN/settings.md)。

### Configuration error in \~/.claude.json

Claude Code 无法解析 `~/.claude.json`，该文件包含您的账户详细信息、MCP 服务器以及各项目的状态。默认情况下，`claude -p` 等[非交互式](https://code.claude.com/docs/zh-CN/headless.md)启动会以退出代码 1 退出。在 v2.1.348 或更高版本中，如果设置了 [`CLAUDE_CODE_RESTORE_CONFIG_FROM_BACKUP`](https://code.claude.com/docs/zh-CN/env-vars)，`claude -p` 可以恢复备份并继续运行。

当 Claude Code 找到[备份](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)时，输出会指出该备份，并打印一行用于将其复制回来的 `cp` 命令：

```text wrap theme={null}
Claude configuration file at /home/user/.claude.json is corrupted: <JSON parser's message>
The corrupted file has been backed up to: /home/user/.claude/backups/.claude.json.corrupted.1793664000000
A backup file exists at: /home/user/.claude/backups/.claude.json.backup.1793660400000
You can manually restore it by running: cp -f "/home/user/.claude/backups/.claude.json.backup.1793660400000" "/home/user/.claude.json"

Configuration error in /home/user/.claude.json: <JSON parser's message>
```

**解决方法：**

* **输出中有 `cp` 行**：在终端中运行该行。在 Windows 上，请在 PowerShell 中运行。
* **输出中没有 `cp` 行，或运行后错误再次出现**：如果 `~/.claude.json` 中仍有您的配置，请修复其 JSON。如果无法修复，若 [`~/.claude/backups/`](https://code.claude.com/docs/zh-CN/claude-directory#cleaned-up-automatically) 中有其他 `.claude.json.backup.<timestamp>` 文件，请将其复制覆盖该文件，或将该文件重命名。当 `~/.claude.json` 不存在时，Claude Code 会以默认设置启动，原文件中保存的内容全部不会保留。
* **`~/.claude.json` 中已没有您的配置**：在 [`~/.claude/backups/`](https://code.claude.com/docs/zh-CN/claude-directory#cleaned-up-automatically) 或您的主目录中，找到仍包含您配置的 `.claude.json.corrupted.<timestamp>` 文件。修复其 JSON，然后将其复制覆盖 `~/.claude.json`。如果找不到或无法修复，请对包含您配置的 `.claude.json.backup.<timestamp>` 文件尝试相同的步骤。如果都没有，请重命名 `~/.claude.json`，并使用 [`claude mcp add`](https://code.claude.com/docs/zh-CN/mcp#installing-mcp-servers) 重新添加您的 MCP 服务器。

### Claude configuration file was empty and no backup holds anything

启动时出现此消息，表示其指出的文件为空，且该文件的所有 [`.backup` 副本](https://code.claude.com/docs/zh-CN/claude-directory#cleaned-up-automatically)中都没有任何内容。Claude Code 已为该文件所保存的内容使用默认值启动。您的 `settings.json` 文件和 `.mcp.json` 是单独的文件。

```text wrap theme={null}
Claude configuration file at /home/user/.claude.json was empty and no backup holds anything: starting with defaults.
```

**解决方法：**

* 重新设置您之前在该文件中配置的内容。例如，在终端中使用 `claude mcp add` 添加您 `user` 和 `local` 作用域的 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md#mcp-installation-scopes)。
* 如果 Claude Code 要求您重新登录，请重新登录

在 v2.1.318 之前，Claude Code 会将没有备份的空文件报告为[已损坏](#configuration-error-in-claude-json)。

### The current directory no longer exists

您从一个在 shell 进入后被删除或移动的目录中启动了 `claude`，例如被另一个 shell 删除的 worktree 或临时目录。Claude Code 无法读取其工作目录，因此无论是交互模式还是[非交互](https://code.claude.com/docs/zh-CN/headless.md)模式，它都会在启动会话前以退出码 1 退出。在 v2.1.239 之前，Claude Code 会崩溃，并在 stderr 上输出压缩后的 bundle 源代码和原始的 `ENOENT ... uv_cwd` 堆栈，而不是此消息。

```text theme={null}
The current directory no longer exists (it was deleted or moved). Start Claude Code from an existing directory.
error: The current working directory was deleted, so that command didn't work
```

两种形式的原因和解决方法相同。

当 Claude Code 因其他原因（例如权限变更）无法读取工作目录时，消息会改为指出错误代码：`Can't read the current directory (EACCES). Start Claude Code from a different directory.`

在 macOS 上，如果 `~/Desktop`、`~/Documents`、`~/Downloads` 或 iCloud Drive 中的目录出现 `EPERM`，通常意味着 macOS 阻止了您的终端应用访问该文件夹。读取该文件夹的其他命令也会以同样方式失败：在那里运行 `ls` 会报告 `Operation not permitted`，即使使用 `sudo` 也是如此。

**解决方法：**

* 切换到一个存在的目录，例如您的主目录或项目目录，然后再次运行 `claude`
* 如果该目录已在同一路径下重新创建，您的 shell 仍持有已删除的那个目录。运行 `cd "$PWD"`，或离开后重新进入该目录，然后再次运行 `claude`
* 对于 macOS 上的 `EPERM`，请使用 Cmd+Q 退出终端应用，重新打开它，返回该文件夹，然后运行 `claude`。如果在该文件夹中运行 `ls` 仍然失败，请打开 **System Settings > Privacy & Security > Files and Folders**，为您的终端应用启用该文件夹，然后重新打开终端

### 临时目录被拒绝或无法创建

在 macOS 和 Linux 上，Claude Code 会在启动时创建一个私有临时目录，即系统临时目录下或 [`CLAUDE_CODE_TMPDIR`](https://code.claude.com/docs/zh-CN/env-vars) 覆盖路径下的 `claude-<uid>`。当该目录无法创建，或该路径上已存在的条目未通过安全检查时，Claude Code 会将失败信息打印到 stderr，并以退出码 1 退出，而不是启动会话：

```text wrap theme={null}
Claude Code's temporary directory /tmp/claude-501 could not be created: the volume holding /tmp is full (ENOSPC). Free space on that volume, or set CLAUDE_CODE_TMPDIR to a directory on another one, then try again.

Temp directory /tmp/claude-501 is not a directory (may be an attacker-planted symlink). Refusing to use it. Set CLAUDE_CODE_TMPDIR to a directory you control, or ask an administrator to remove it.

Temp directory /tmp/claude-501 is owned by uid 502, expected 501. Refusing to use it — another user may have pre-created it. Set CLAUDE_CODE_TMPDIR to a directory you control, or ask an administrator to remove it.

Temp directory /tmp/claude-501 is not readable (its mode may have been altered, or a path component denies search). Refusing to use it — restore its permissions (chmod 0700) or remove it. Set CLAUDE_CODE_TMPDIR to a directory you control, or ask an administrator to remove it.
```

**解决方法：**

* 对于 `could not be created` 后跟 `is full (ENOSPC)` 的情况，请释放消息所指卷上的磁盘空间。当消息改为 `your disk quota on the volume holding /tmp is used up (EDQUOT)` 时，请删除您在该卷上不再需要的自有文件
* 对于 `is not a directory`，请删除错误中指出的符号链接（而不是其目标），然后再次启动 Claude Code
* 对于 `is not readable`，请对所指出的目录运行 `chmod 0700`，或将其删除后重新启动
* 对于 `owned by uid`，或在上述任何一种情况下，都可以将 [`CLAUDE_CODE_TMPDIR`](https://code.claude.com/docs/zh-CN/env-vars) 设置为您可控制的目录，然后再次启动 Claude Code，不必处理被拒绝的路径

在 v2.1.309 之前，当卷已满或配额已用尽时，Claude Code 只打印操作系统的错误文本。例如 `ENOSPC: no space left on device, mkdir '/tmp/claude-501'`，同样适用上述步骤。

### Claude Code could not save because the disk is full

在 [`claude -p`](https://code.claude.com/docs/zh-CN/headless) 运行后，stderr 上出现这一行表示磁盘已满或您的磁盘配额已用尽，因此 Claude Code 无法保存本次运行的全部内容：

```text wrap theme={null}
Error: Claude Code could not save all of this session's transcript under /Users/you/.claude because the disk is full (ENOSPC). If you resume this session, part of the conversation may be missing. Free up space on that disk before the next run.
```

当输出格式为 text 或 `json`，或消息中提到 `output sent to a file` 时，运行会以退出码 1 退出。其他 `stream-json` 运行保持其通常的退出码。

**解决方法：**

* **`the disk is full (ENOSPC)`**：在下次运行之前，释放存放输出文件或消息中所示路径的磁盘空间
* **`your disk quota is used up (EDQUOT)`**：在下一次运行之前，释放空间或申请更大的配额

### Directory couldn't be resolved to a real location

您对工作目录的某个子目录运行了 `/add-dir`，而 Claude Code 无法将该目录解析为其真实位置。

您对工作目录的子目录已有文件访问权限，因此 `/add-dir` 只会加载其中的 skill、命令和 Agent。在加载之前，Claude Code 会检查该目录解析所有符号链接后的真实位置是否位于工作目录内。当 Claude Code 无法解析该位置时，它不会加载任何内容，并显示以下消息：

```text theme={null}
packages/app couldn't be resolved to a real location, so its skills, commands, and agents weren't loaded. Check that it is a directory inside the working directory and try again.
```

**解决方法：**

* 检查该路径是否指向工作目录内的真实目录，然后再次运行 `/add-dir`
* 此消息不会改变您的文件访问权限；它只报告该目录的 `.claude/` 内容未被加载

在 v2.1.261 之前，当工作目录位于 `/net/<host>` 自动挂载点上时，每次运行 `/add-dir <subdirectory>` 都会出现此消息，因为 Claude Code 在设计上不会解析这类路径；目录本身没有问题，重试也无济于事。

### 启动 Remote Control 时工作区不受信任

> [!NOTE]
>
> 如果 `claude ultrareview` 打印了 `Error: Workspace not trusted`，请参阅[运行 claude ultrareview 时出现 Workspace not trusted](#workspace-not-trusted-when-running-claude-ultrareview)。

您在一个尚未信任的目录中使用 `claude remote-control` 或其别名 `claude rc` 启动了 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 服务器模式，而该命令无法询问您是否信任该目录。例如，该命令的标准输入或标准输出不是终端，因为其中之一被重定向或通过管道传输。该命令以退出码 1 退出：

```text theme={null}
Error: Workspace not trusted. Please run `claude` in /Users/you/project first to review and accept the workspace trust dialog.
```

还有两个同样以 `Error: Workspace not trusted.` 开头的变体，会出现在太小而无法显示信任该目录将启用哪些内容的终端中，或出现在未报告其尺寸的终端中。请放大窗口或切换到普通终端窗口，然后再次运行 `claude rc`。

在您的主目录中，消息会有所不同，因为工作区信任对话框永远不会为主目录保存信任，所以在那里接受信任无法满足此检查。在 v2.1.214 之前，主目录会显示上面的消息，而其建议在那里无法奏效。

```text theme={null}
Error: Workspace not trusted. /Users/you is your home directory, and for security home-directory trust is never saved, so running `claude` here first won't help. Run `claude rc` from a project directory instead (run `claude` there once to accept the trust dialog).
```

如果您在 [`Trust <directory>?` 问题](https://code.claude.com/docs/zh-CN/remote-control#requirements)处回答 `n` 或按 Enter，该命令会打印一条指出该目录的 `Remote Control did not start` 消息，并以退出码 1 退出。再次运行 `claude rc` 即可回答 `y`。

**解决方法：**

* 先在终端中信任该目录：在那里运行 `claude` 并接受[工作区信任对话框](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)，然后再次运行您原来的命令
* 如果在主目录中，请切换到项目目录，并在那里启动 Remote Control

在 v2.1.284 之前，即使在终端中，该命令也从不询问。

### 运行 claude ultrareview 时出现 Workspace not trusted

在您尚未信任的文件夹中，当 [`claude ultrareview`](https://code.claude.com/docs/zh-CN/ultrareview#trust-the-folder-before-the-review-runs) 无法询问您是否信任它时，运行会在审查开始前以退出码 1 退出：

```text theme={null}
Error: Workspace not trusted. Please run `claude` in /Users/you/project first to review and accept the workspace trust dialog. Or, in a script or CI job, pass `--trust-workspace` to trust the folder for this run only.
```

例如，当子命令的标准输入或标准输出不是终端时，它就无法询问。将输出发送到文件（如 `claude ultrareview --json > findings.json`）意味着标准输出不是终端。

**解决方法：**

* 在脚本或 CI 作业中，追加 `--trust-workspace` 以在该次运行中信任该文件夹：`claude ultrareview --trust-workspace`。仅对您信任的代码追加此标志，因为 git 和 Claude Code 随后可能会运行该文件夹的 git 配置和项目设置中指定的程序。对于您不信任其代码的 Pull Request，请[从您信任的分支运行审查](https://code.claude.com/docs/zh-CN/ultrareview.md#trust-the-folder-before-the-review-runs)。
* 在您自己的机器上，在该文件夹中运行 `claude` 并接受[工作区信任对话框](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)，然后再次运行您原来的命令

在会话中，`/ultrareview` 和 `/code-review ultra` 可能会以 `Ultrareview did not start: "<folder>" is not trusted, and this session started without asking whether you trust it` 停止。请在未设置 [`IS_DEMO`](https://code.claude.com/docs/zh-CN/env-vars#variables) 的情况下在该文件夹中启动 `claude`，接受工作区信任对话框，然后在新会话中运行该命令。

`claude ultrareview` 的以下每条消息都表示没有启动任何审查，且退出码为 1：

* **`Error: Workspace not trusted. This terminal ...`**：终端未报告行数和列数，或无法容纳信任问题及其警告。请放大终端或使用会报告其尺寸的终端，然后再次运行 `claude ultrareview`。在主目录之外，您也可以在该文件夹中运行一次 `claude` 并接受信任对话框，这样之后在那里运行时就不会再询问。
* **`Error: Workspace not trusted. <folder> is your home directory`**：由于主目录的信任从不保存，先在那里运行 `claude` 也无济于事。请改为在项目目录中运行 `claude ultrareview`（先在那里运行一次 `claude` 以接受信任对话框），或追加 `--trust-workspace`。
* **`No answer in time.` 后跟 `Error: Workspace not trusted`**：`Trust <folder>? [y/N]` 问题在 5 分钟内未得到回答。再次运行 `claude ultrareview` 并回答该问题。
* **`Ultrareview did not start: <folder> is not trusted`**：您在 `Trust <folder>? [y/N]` 问题处拒绝了，例如回答 `n` 或按 Enter。若要开始审查，请再次运行 `claude ultrareview` 并回答 `y`。
* **``Ultrareview did not start: `--trust-workspace` takes no value``**：`--trust-workspace` 后面跟了标志以外的内容，例如 PR 编号或 `false`。如果您不信任该文件夹，请不要使用该标志。要在此次运行中信任它，请将 PR 编号或基础分支放在该标志之前：`claude ultrareview 1234 --trust-workspace`。

在 v2.1.309 之前，`claude ultrareview` 不接受 `--trust-workspace`。

### Remote Control did not start because a question got no answer

此消息表示 [`claude remote-control`](https://code.claude.com/docs/zh-CN/remote-control) 提出了消息中引用的首次运行问题，但没有得到回答：

```text theme={null}
Remote Control did not start: "Enable Remote Control?" got no answer. Run `claude remote-control` at a terminal and answer y once; it won't ask again.
Remote Control did not start: "Choose [1/2] (default: 1):" got no answer. You can run `claude remote-control` and choose, or pass --spawn=same-dir or --spawn=worktree.
```

**解决方法：**

* **`Enable Remote Control?`**：在脚本或服务中，标准输入会在任何人能够回答之前结束。请以运行脚本或服务的用户身份，在终端中运行一次 `claude remote-control` 并回答 `y`。
* **`Choose [1/2] (default: 1):`**：重新运行 `claude remote-control` 并[选择生成模式](https://code.claude.com/docs/zh-CN/remote-control.md#set-the-default-spawn-mode-for-a-project)，或传入 [`--spawn=same-dir` 或 `--spawn=worktree`](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session) 以跳过该问题

### Not carried over to the sessions Remote Control starts

您在 `remote-control` 动词之前使用了一个全局 `claude` 标志来启动 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md)，而该标志会限制或配置 Remote Control 启动的会话，例如 `--settings`、`--setting-sources`、`--permission-mode`、`--disallowed-tools` 或 `--mcp-config`。放在动词之前的标志永远不会传递到这些会话。Claude Code 会拒绝启动，并指出该标志：

```text theme={null}
Error: `--settings` before `remote-control` is not carried over to the sessions Remote Control starts, so Remote Control refuses to start rather than drop it — remove it, and give Remote Control's own options after the verb (see `claude remote-control --help`). Pass settings with `claude remote-control --settings <file>`.
```

对于丢弃后无害的全局标志，例如 `--verbose`、`--model`，或由包装器注入的 `--session-id` 或 `--plugin-dir`，Claude Code 不会拒绝：它会忽略这些标志，Remote Control 照常启动。

对于尚未被识别为无害的全局标志，Claude Code 也会拒绝启动，因此较新版本中新增的标志可能会出现在此消息中，直到后续版本将其标记为无害。

**解决方法：**

* 从动词之前移除该标志，并在动词之后传入 [Remote Control 自己的选项](https://code.claude.com/docs/zh-CN/remote-control.md#start-a-remote-control-session)；`claude remote-control --help` 会列出这些选项

在 v2.1.248 之前，当全局标志在前时，`claude remote-control` 不接受其自身的标志，命令会以 `unknown option` 错误失败。

### 由于 `--settings` 文件，Remote Control 未启动

您传给 [`claude remote-control --settings`](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session) 的文件存在问题：

```text theme={null}
Error: Remote Control did not start, because sessions would skip part or all of the --settings file ./rc-settings.json: Invalid or malformed JSON
```

**解决方法：**

* 修复消息中指出的问题，然后再次运行您的 `claude remote-control` 命令

### The settings file has changed since Remote Control started

在运行 `claude remote-control` 的终端中出现此消息，表示会话不会基于您传给 [`--settings`](https://code.claude.com/docs/zh-CN/remote-control#start-a-remote-control-session) 的文件的当前内容启动：

```text theme={null}
Session failed: Error: The settings file /path/to/settings.json has changed since Remote Control started, so this session did not start. Restart `claude remote-control` to use it as it is now.
```

**解决方法：**

* 如果要使用该文件的当前内容，请停止 `claude remote-control` 并再次运行相同的命令。要恢复它之前提供服务的会话，请参阅[停止服务器后恢复会话](https://code.claude.com/docs/zh-CN/remote-control.md#resume-sessions-after-stopping-the-server)。
* 如果要保留 Remote Control 启动时使用的设置，请将文件内容恢复原样；如果 `claude remote-control` 已退出，则再次运行该命令

### `--sandbox` or `--no-sandbox` is not supported by claude remote-control

此错误表示启动您 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 服务器的命令在 `remote-control` 之后传入了 `--sandbox` 或 `--no-sandbox`，而 `claude remote-control` 不接受这两个标志中的任何一个。服务器以退出码 1 退出，而不会启动：

```text theme={null}
Error: --sandbox is not supported by claude remote-control. The flag had no effect and was removed. To sandbox sessions, set sandbox.enabled to true in settings.
Error: --no-sandbox is not supported by claude remote-control. The flag had no effect and was removed. Remove it from the command.
```

**解决方法：**

* 从命令中移除该标志（包括为您启动服务器的脚本或服务定义中的命令），然后再次运行
* 如果要将服务器启动的会话置于沙箱中，请在[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中将 [`sandbox.enabled`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-enabled) 设置为 `true`，以启用[沙箱隔离](https://code.claude.com/docs/zh-CN/sandboxing.md)

这两个标志已在 v2.1.300 中从 `claude remote-control` 移除，因此为早期版本编写的命令可能仍带有其中一个。

### claude import is not yet available in this build

您运行了 [`claude import`](https://code.claude.com/docs/zh-CN/cli-reference#cli-commands)，而 Claude Code 发现导入流程处于关闭状态，因此该命令以退出码 1 退出，而不是开始导入。在 v2.1.222 之前，关闭了导入流程的版本会将 `import` 视为提示词，并启动交互式会话，而不是打印此消息。

```text theme={null}
`claude import` is not yet available in this build. Run `claude` and use /mcp or edit ~/.claude/settings.json directly.
```

Claude Code 通过从 Anthropic 获取并缓存在磁盘上的功能标志来启用 `claude import`。此消息表示缓存的值为关闭。原因通常是以下之一：

* 安装后您尚未启动过会话，因此 Claude Code 还没有获取该标志。即使该功能对您可用，第一次运行 `claude import` 也可能打印此消息。
* 您通过 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 或 Claude Platform on AWS 使用 Claude Code，或通过 [Claude apps gateway](https://code.claude.com/docs/zh-CN/claude-apps-gateway#availability-and-limitations) 使用。Claude Code 在这些会话中不会获取功能标志，因此 `claude import` 始终不可用。
* 您设置了 `DISABLE_TELEMETRY`、`DO_NOT_TRACK`、[`CLAUDE_CODE_DISABLE_FEATURE_FLAGS`](https://code.claude.com/docs/zh-CN/env-vars#variables)、`DISABLE_GROWTHBOOK` 或 [`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`](https://code.claude.com/docs/zh-CN/env-vars)，这些变量会关闭功能标志的获取，因此 `claude import` 保持不可用。

**解决方法：**

* 在全新安装中，启动 `claude`，等待会话加载完成后退出，然后再次运行 `claude import`
* 在功能标志获取始终关闭的情况下，请自行进行配置：使用 [`claude mcp add`](https://code.claude.com/docs/zh-CN/mcp#installing-mcp-servers) 添加 MCP 服务器，并创建您想迁移的 [`CLAUDE.md` 文件](https://code.claude.com/docs/zh-CN/memory#how-claude-md-files-load)、[skill 和命令](https://code.claude.com/docs/zh-CN/skills.md#where-skills-live)以及[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-the-subagent-scope)。消息中还提到了 `~/.claude/settings.json`。在 `claude import` 迁移的配置中，该文件只保存[权限模式](https://code.claude.com/docs/zh-CN/settings-reference.md#permission-settings)；Claude Code 不会从中读取 MCP 服务器。

### Could not read Claude Code config

您在 Claude Code 无法解析 `~/.claude.json`（存储您的账户详细信息和各项目状态的文件）时运行了 [`claude import`](https://code.claude.com/docs/zh-CN/cli-reference#cli-commands)。该子命令会读取此文件以检查可用性，但不会显示交互式会话所显示的恢复对话框，因此以退出码 1 退出。在 v2.1.222 之前，在配置文件无法读取时运行 `claude import` 会启动交互式会话，由其恢复对话框处理该文件。

```text theme={null}
Could not read Claude Code config — run `claude` with no arguments to recover it.
```

**解决方法：**

* 不带参数运行 `claude`。Claude Code 会检测到无效文件并提供重置选项。然后再次运行 `claude import`。
* 若要保留您手动进行的编辑，请改为在编辑器中修复 `~/.claude.json` 中的 JSON 语法，然后重新运行 `claude import`

### 无法从 Claude Desktop 导入服务器

Claude Code 无法添加您在 `claude mcp add-from-claude-desktop` 中选择的某个服务器。该命令仍会导入其他选中的服务器，并为每个无法添加的服务器打印一行。在 v2.1.205 之前，第一个失败的服务器会中止导入。

```text theme={null}
Could not import my server: Invalid name my server. Names can only contain letters, numbers, hyphens, and underscores.
```

服务器名称之后的文本是原因。最常见的是名称检查：Claude Desktop 允许服务器名称中包含空格和句点等字符，而 `claude mcp` 将其限制为字母、数字、连字符和下划线。其他原因包括服务器配置未通过验证，以及服务器被您组织的 [MCP 策略](https://code.claude.com/docs/zh-CN/managed-mcp.md)阻止。

**解决方法：**

* 在 `claude_desktop_config.json` 中将服务器重命名为仅使用字母、数字、连字符和下划线，然后再次运行 `claude mcp add-from-claude-desktop`
* 使用 `claude mcp add` 或 `claude mcp add-json` 以有效名称直接添加该服务器。请参阅[从 Claude Desktop 导入 MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md#import-mcp-servers-from-claude-desktop)。

### 无法将 MCP 服务器添加到 managed 作用域

您使用 `--scope managed` 运行了 `claude mcp add` 或 `claude mcp add-json`。该作用域保存的是您的组织通过 [`managedMcpServers`](https://code.claude.com/docs/zh-CN/settings-reference#managedmcpservers) 托管设置提供的服务器。Claude Code 只从托管设置中读取它们，因此该命令无法将服务器写入该作用域。

```text theme={null}
Cannot add MCP server to scope: managed
```

**解决方法：**

* 将服务器添加到您可以写入的作用域：`local`、`user` 或 `project`。不带 `--scope` 时，该命令使用 `local`。请参阅 [MCP 安装作用域](https://code.claude.com/docs/zh-CN/mcp.md#mcp-installation-scopes)
* 若要向组织中的每个用户提供该服务器，请将其添加到您部署的托管设置中的 [`managedMcpServers`](https://code.claude.com/docs/zh-CN/settings-reference#managedmcpservers)

### 托管设置仅允许插件服务器时无法添加 MCP 服务器

您运行了 `claude mcp add` 或 `claude mcp add-json`，而您组织的托管设置将 [`strictPluginOnlyCustomization`](https://code.claude.com/docs/zh-CN/settings-reference#strictpluginonlycustomization) 设为 `true` 或设为包含 `mcp` 的列表。在该设置下，Claude Code 不会从 `~/.claude.json` 或 `.mcp.json` 加载 MCP 服务器，因此该命令以退出码 1 退出，而不是保存一个永远不会加载的服务器：

```text theme={null}
Cannot add MCP server: your organization's managed settings allow only MCP servers that plugins provide. Install a plugin that provides this server, or ask your administrator to make it available.
```

`claude mcp add-from-claude-desktop` 会将您选择的每个服务器报告为未导入，并以此消息作为原因。[`/import`](https://code.claude.com/docs/zh-CN/commands#all-commands) 会为其尝试添加的每个 MCP 服务器报告此消息，但仍会导入它找到的其他项目。

在 v2.1.284 之前，这些命令会保存服务器并报告成功，但该服务器永远不会加载。

**解决方法：**

* 安装一个提供该服务器的[插件](https://code.claude.com/docs/zh-CN/plugins/install.md)
* 请您的管理员通过[插件](https://code.claude.com/docs/zh-CN/plugins/org.md)分发该服务器；如果它是远程 HTTP 或 SSE 服务器，也可以通过 [`managedMcpServers`](https://code.claude.com/docs/zh-CN/settings-reference#managedmcpservers) 提供

### Can't read .mcp.json

读取项目 [`.mcp.json`](https://code.claude.com/docs/zh-CN/mcp#project-scope) 的命令（例如带 `--scope project` 的 `claude mcp add` 或 `claude mcp add-json`，或 `claude mcp remove`）发现当前目录中的该文件不是常规文件或大于 2 MiB，因此以此错误退出，而不是读取该文件。

```text theme={null}
Can't read .mcp.json: it isn't a regular file or is larger than 2097152 bytes. Fix or remove it, then run the command again.
```

在 v2.1.257 之前，`.mcp.json` 处的 FIFO 会使命令永远等待且没有任何输出，而指向 `/dev/zero` 等设备文件的符号链接会使内存持续增长，直到进程被终止。

**解决方法：**

* 检查当前目录中 `.mcp.json` 处是什么内容。将其替换为采用[项目作用域格式](https://code.claude.com/docs/zh-CN/mcp.md#project-scope)的普通 JSON 文件，或将其删除，然后再次运行命令。

### MCP 服务器未被保存或移除

此错误表示 `claude mcp add` 或 `claude mcp remove` 等命令未能将您的更改写入 `~/.claude.json`。可能是其他 Claude Code 进程一直锁定着该文件，也可能是该文件为只读或受沙箱保护。

```text theme={null}
MCP server "example" was not saved to /home/user/.claude.json. If other Claude Code processes use that file, they may have kept it locked: add the server again, with CLAUDE_CODE_CONFIG_LOCK_WAIT_MS=60000 set to wait up to a minute. If that file is read-only or protected by a sandbox, make it writable or run the command outside the sandbox first.
```

执行移除操作后，消息中的 `was not saved to` 会变为 `was not removed from`，`add the server again` 会变为 `remove the server again`。对于 `local` 作用域的服务器，路径后面会跟上该条目所属的项目目录，形式为 `(local scope for /path/to/project)`。

**解决方法：**

* **有其他 Claude Code 进程正在运行**：该命令会等待文件锁约 10 到 20 秒，然后放弃且不写入。请将 [`CLAUDE_CODE_CONFIG_LOCK_WAIT_MS`](https://code.claude.com/docs/zh-CN/env-vars#variables) 设置为以毫秒为单位的更长等待时间（例如 `60000`），再次运行同一命令。
* **文件为只读或受沙箱保护**：使消息所指的文件可写，然后再次运行同一添加或移除命令，或在沙箱之外运行该命令。

在 v2.1.283 之前，即使更改未写入文件，`claude mcp add`、`claude mcp add-json` 和 `claude mcp remove` 也会报告成功。在 v2.1.318 之前，消息中不会提及锁，Claude Code 也不会读取 [`CLAUDE_CODE_CONFIG_LOCK_WAIT_MS`](https://code.claude.com/docs/zh-CN/env-vars#variables)。

### MCP 服务器可能未被保存或移除

您对 `user` 或 `local` [作用域](https://code.claude.com/docs/zh-CN/mcp.md#mcp-installation-scopes)中的服务器运行了 `claude mcp add`、`claude mcp add-json` 或 `claude mcp remove`，而 Claude Code 无法回读 `~/.claude.json` 以确认更改。该更改可能已写入磁盘，也可能没有。`to confirm the change` 之后的括号中给出了原因。

```text theme={null}
MCP server "example" may not have been saved: /home/user/.claude.json could not be read to confirm the change (EACCES: permission denied, open '/home/user/.claude.json'). Run `claude mcp get example` to check, then add the server again if it is missing.
```

执行移除操作后，消息为 `may not have been removed`，并以 `then remove the server again if it is still listed` 结尾。如果原因是 `the file was not found`，该服务器可能仍处于已配置状态。

在 v2.1.283 之前，即使无法确认更改，这些命令也会报告成功。

**解决方法：**

* 运行 `claude mcp get <name>` 检查更改是否已写入磁盘。对于 `local` 作用域的服务器，请从该服务器所属的项目目录运行，因为 local 作用域是按项目划分的。
* 如果添加后服务器缺失，或移除后仍被列出，请再次运行相同的添加或移除命令。

### Server is Anthropic-hosted and doesn't support local OAuth

您为某个 MCP 服务器发起了登录，而其 URL 指向一个通过第三方身份提供商进行身份验证的 Anthropic 托管连接器主机。这些主机包括 `microsoft365.mcp.claude.com`、`gmail.mcp.claude.com` 和 `gcal.mcp.claude.com`。对于这些主机，Claude Code 在 `/mcp` 面板和 `claude mcp login` 中都会拒绝启动其本地 OAuth 流程，因为[它们的登录只能通过 claude.ai 完成](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)。

```text theme={null}
"gmail" is Anthropic-hosted and doesn't support local OAuth. Connect it via Settings → Connectors on claude.ai (requires `claude login`), then it'll be available here automatically.
```

**解决方法：**

* 使用 `claude mcp remove <name>` 移除您的条目，以免它遮蔽同一 URL 上的 claude.ai 连接器
* 移除后，在登录您在 Claude Code 中使用的账户的情况下，前往 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 连接该服务。连接完成后，如果您当前的身份验证方式是 claude.ai 订阅登录，[该连接器会自动出现在 Claude Code 中](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)

### Server rejected the Authorization header minted by the configured headersHelper

某个由 [`headersHelper`](https://code.claude.com/docs/zh-CN/mcp#use-dynamic-headers-for-custom-authentication) 提供 `Authorization` 标头的 MCP 服务器以 HTTP 401 或 403 响应了连接，因此 Claude Code 报告连接失败。由于该辅助程序提供了 `Authorization` 标头，Claude Code 对该服务器[不会回退到 OAuth](https://code.claude.com/docs/zh-CN/mcp.md#authenticate-with-remote-mcp-servers)：

```text theme={null}
Server rejected the Authorization header minted by the configured headersHelper (HTTP 401). Check that the helper command returns a valid credential for this MCP endpoint — OAuth fallback is disabled when the helper supplies Authorization.
```

Claude Code 在每次连接尝试时都会重新运行该辅助程序，因此在暂时性拒绝（例如令牌轮换竞争）之后重试，可能会以新的凭据成功连接。

**解决方法：**

* 按照 Claude Code 运行它的方式自行运行 `headersHelper` 命令：在 [Claude Code 运行它的目录](https://code.claude.com/docs/zh-CN/mcp.md#where-the-helper-runs)中，使用 [Claude Code 为其设置的环境变量](https://code.claude.com/docs/zh-CN/mcp.md#use-dynamic-headers-for-custom-authentication)，并且对于来自项目 `.mcp.json`、插件或项目 Agent 文件的服务器，不包含 [Claude Code 移除的凭据变量](https://code.claude.com/docs/zh-CN/mcp.md#which-variables-a-helper-can-read)。检查它打印的 `Authorization` 值是否被服务器端点接受
* 修复辅助程序或其凭据来源后，在 `/mcp` 中选择该服务器并选择 **Reconnect**

在 v2.1.248 之前，对于由辅助程序提供 `Authorization` 标头的服务器，Claude Code 会运行 OAuth 发现。该发现过程可能以 `Incompatible auth server: does not support dynamic client registration` 失败，而不是报告被拒绝的凭据。

### MCP server rejected the elicitation capability

一个基于 Java MCP SDK 0.11.0 至 0.17.0 构建的 MCP 服务器拒绝了连接。这些 SDK 版本无法解析 Claude Code 在握手中声明的 `form` 和 `url` [elicitation 模式](https://code.claude.com/docs/zh-CN/mcp.md#elicitation-modes-claude-code-declares)。消息为：

```text theme={null}
This server (Java MCP SDK 0.17.0 or older) rejected Claude Code's elicitation capability. Set "bareElicitationCapability": true for it, or upgrade to Java MCP SDK 0.17.1+ (Spring AI 1.0.7+ or 1.1.6+).
```

**解决方法：**

* 将服务器升级到 Java MCP SDK 0.17.1 或更高版本，或升级到消息中列出的 Spring AI 版本之一
* 或者在 MCP 配置中为该服务器的条目添加 `"bareElicitationCapability": true`，然后重启 Claude Code。该字段可用于 stdio、`sse`、`http` 和 `ws` 条目，需要 Claude Code v2.1.281 或更高版本

以下 `.mcp.json` 条目为一个 HTTP 服务器设置了该字段：

```json theme={null}
{
  "mcpServers": {
    "inventory": {
      "type": "http",
      "url": "https://mcp.example.com/mcp",
      "bareElicitationCapability": true
    }
  }
}
```

重启后，`/mcp` 会将该服务器显示为已连接。升级服务器后，请移除该字段。

服务器也可能以其自身的错误文本失败，例如包含 `Unrecognized field "form"` 的错误。解决方法相同。

### 未找到 MCP 权限提示工具

当运行首次需要权限决策时，您传给 [`--permission-prompt-tool`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 的工具不在已连接的 MCP 工具之中，原因可能是其服务器从未连接，或者没有任何已连接的服务器公开该名称的工具。Claude Code 仍会发送您的提示词：[非交互](https://code.claude.com/docs/zh-CN/headless.md)运行会在第一次工具调用时以此错误和退出码 1 退出，因此即使请求已经发出，也不会产生回答。在第一个提示词之前，Claude Code 会等待该服务器连接，最长等待由 [`MCP_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars) 设置的每服务器连接超时时间 30 秒。在 v2.1.206 之前，启动时不会等待服务器完成连接，因此启动较慢但运行正常的服务器也会产生此错误。

```text theme={null}
Error: MCP tool mcp__permissions__approve (passed via --permission-prompt-tool) not found. Available MCP tools: none
```

`Available MCP tools:` 之后的列表列出了已连接的 MCP 工具。

**解决方法：**

* 检查 Claude Code 是否连接到了该服务器：使用 `--output-format stream-json --verbose` 重新运行您的 `claude -p` 命令。在[包含 `"subtype":"init"` 的那一行](https://code.claude.com/docs/zh-CN/headless#read-session-metadata)中，确认 `mcp_servers` 字段将该服务器列为 `connected`。如果没有，请参阅[可能的状态及检查内容](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#error-handling)。
* 确认工具名称与服务器公开的 `mcp__<server>__<tool>` 名称一致
* 如果服务器需要超过 30 秒才能启动，请调高 [`MCP_TIMEOUT`](https://code.claude.com/docs/zh-CN/env-vars)

### OAuth callback port is already in use

当您使用 OAuth 登录远程 MCP 服务器时，Claude Code 会启动一个本地监听器来接收登录回调。如果该监听器所需的端口被另一个进程占用，登录就会以此消息失败。这种情况主要发生在通过 [`MCP_OAUTH_CALLBACK_PORT`](https://code.claude.com/docs/zh-CN/env-vars) 变量或 `--callback-port` 设置了[固定回调端口](https://code.claude.com/docs/zh-CN/mcp.md#use-a-fixed-oauth-callback-port)时，因为如果没有设置，Claude Code 会选择一个可用端口。

```text theme={null}
OAuth callback port <port> is already in use — another process may be holding it. Run `lsof -ti:<port> -sTCP:LISTEN` to find it.
```

在 Windows 上，建议的命令改为 `netstat -ano | findstr :<port>`。

**解决方法：**

* 运行消息中的命令找到占用该端口的进程，然后将其停止或等待其结束
* 如果其他程序需要永久占用该端口，请向服务器注册一个不同的重定向 URI，并使用 `MCP_OAUTH_CALLBACK_PORT` 或 `--callback-port`（取决于您使用哪一个）设置其端口
* 然后重新开始登录，例如在 `/mcp` 中选择该服务器

### No available ports for OAuth redirect

当您使用 [OAuth](https://code.claude.com/docs/zh-CN/mcp.md#authenticate-with-remote-mcp-servers) 登录远程 MCP 服务器时，Claude Code 会启动一个本地监听器来接收登录回调。当 Claude Code 无法为其绑定本地端口时，登录会以此消息失败。机器上的某些东西阻止了它在 `127.0.0.1` 上监听，例如安全软件或拒绝本地监听器的沙箱策略。

```text theme={null}
No available ports for OAuth redirect
```

在 v2.1.268 之前，Claude Code 不会回退到由操作系统分配的端口，因此当仅是其自行选择的端口无法绑定时，也会出现此消息。这种情况可能发生在 Hyper-V 预留了覆盖 Claude Code 选择范围的端口区间的 Windows 主机上。

**解决方法：**

* 检查安全软件或沙箱策略是否阻止进程在 `127.0.0.1` 上监听，并允许 Claude Code 绑定本地端口
* 然后重新开始登录，例如在 `/mcp` 中选择该服务器

### 缺少 origin/HEAD 时 /security-review 失败

[`/security-review`](https://code.claude.com/docs/zh-CN/commands#all-commands) 通过将您的分支与 `origin/HEAD`（记录 `origin` 远程默认分支的本地引用）进行 diff 来构建审查上下文。当该引用不存在时，收集 diff 的 git 命令会失败，审查在开始前就会停止。

```text theme={null}
Error: Shell command failed for pattern "!`git diff --name-only origin/HEAD...`": [stderr]
fatal: ambiguous argument 'origin/HEAD...': unknown revision or path not in the working tree.
Use '--' to separate paths from revisions, like this:
'git <command> [<revision>...] -- [<file>...]'
```

消息中引用的也可能是 `git log` 或其他 `git diff` 命令。只有当远程公布了默认分支且您的 fetch refspec 覆盖了它时，Git 才会创建 `origin/HEAD`；对包含提交的远程执行完整的 `git clone` 时就是如此。在以下设置中，该引用会缺失：

* 单分支或 CI 检出，其 fetch 的 refspec 范围过窄
* 服务器端 HEAD 指向一个从未有人推送过的分支的远程
* 没有 `origin` 远程的仓库，或您从未执行过 fetch 的仓库

对于任何[注入动态上下文](https://code.claude.com/docs/zh-CN/skills.md#when-an-injected-command-fails)的 skill，Claude Code 都会显示相同的错误，并且注入命令失败会中止该 skill 的调用。

以下相关消息会在命令运行之前就出现：

* `Shell command permission check failed for pattern "..."`：命令的权限检查未允许该命令。请参阅[注入命令的权限检查](https://code.claude.com/docs/zh-CN/skills.md#permission-checks-on-injected-commands)，了解在各权限模式下哪些结果会导致中止，以及 `allowed-tools` 何时会预先批准命令
* ``Skill <name> requires bash (`shell: bash` in frontmatter) but Git Bash was not found``：该 skill 的 frontmatter 要求在没有 bash 的机器上使用 bash。请安装 Git for Windows，或将 frontmatter 改为 `shell: powershell`。请参阅[注入命令的运行方式](https://code.claude.com/docs/zh-CN/skills.md#how-injected-commands-run)

**解决方法：**

* 通过指定远程的默认分支来创建该引用：`git remote set-head origin <default-branch>`。只要本地跟踪引用 `origin/<default-branch>` 存在，此方法就有效。如果它不存在（例如在单分支克隆中），请先 fetch 该分支：运行 `git remote set-branches --add origin <branch>`，然后运行 `git fetch origin`，再重新运行 set-head 命令。然后重新运行 `/security-review`。
* 如果您不想指定分支名，请运行 `git fetch origin`，然后运行 `git remote set-head origin --auto`，它会向远程询问哪个分支是默认分支。当远程未公布默认分支时（因为远程为空或其 HEAD 指向从未有人推送过的分支），它会以 `error: Cannot determine remote HEAD` 失败；此时请显式指定分支名。当您的克隆不 fetch 该分支时，它会以 `error: Not a valid ref` 失败；请先按上述方法扩大 refspec。
* 如果仓库没有远程，请使用 `git remote add origin <url>` 添加一个，并在创建引用之前执行 fetch。如果远程为空，请先使用 `git push -u origin HEAD` 推送您的分支，并在 set-head 命令中指定该分支；此后 `origin/HEAD` 指向您刚推送的分支，因此在该分支与其产生分歧之前，`/security-review` 看到的 diff 为空。

### No shell command in a skill or command was run

`No shell command in <name> was run` 表示该 skill 或命令文件中的某个 `` !`<command>` `` [动态上下文命令](https://code.claude.com/docs/zh-CN/skills.md#inject-dynamic-context)包含 Bash 或 PowerShell 工具拒绝的字符：

* **两种工具**：除制表符或换行符以外的原始控制字符
* **PowerShell 工具**：此外还有 U+FEFF 或 U+180E

消息末尾会附上被拒绝的命令，并将每个被拒绝的字符显示为 `�`，如以下 Bash 工具示例所示：

```text theme={null}
No shell command in /my-skill was run, because the Bash tool does not accept one of them: command contains control characters that would be hidden in the approval dialog. Unprintable characters are shown as � below: remove them from the skill or command file, or from the arguments or options substituted into it.
build.sh --target�dist
```

**解决方法：**

* 在消息末尾引用的命令中找到每个 `�`。从 [skill 或命令文件](https://code.claude.com/docs/zh-CN/skills.md#where-skills-live)中，或从替换到该文件中的参数或[选项](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md#user-configuration)中，移除它所代表的字符。

### skill、命令或 hook 超过 4,000,000 字符限制

包含 `more than 4,000,000 characters` 的消息表示某个 skill、命令或 [prompt 或 agent hook](https://code.claude.com/docs/zh-CN/hooks.md#prompt-and-agent-hook-fields) 没有运行。如果您将长文本作为参数粘贴，请将其保存到文件中，运行 `/clear`（因为该文本仍会留在对话中），然后传入其路径。

如果您的 `PreToolUse` 提示词或 Agent hook 超出限制，Claude 直接发起的工具调用不会被阻止。请使用没有此类限制的[命令 hook](https://code.claude.com/docs/zh-CN/hooks.md#command-hook-fields)。对于来自 Code Mode 中代码的调用，请参阅 [hook 失败后工具调用仍然运行](https://code.claude.com/docs/zh-CN/code-mode.md#tool-call-ran-after-a-hook-failed)。

### 使用 `--print` 时必须提供输入

不带参数的 `claude` 需要 stdout 是终端才能启动交互式 UI。当 stdout 被重定向，或控制台不是真正的终端（例如 PowerShell ISE 和某些 IDE 输出窗格）时，`claude` 会改为以[非交互方式](https://code.claude.com/docs/zh-CN/headless.md)运行。这与 `claude -p` 是同一种模式，而该模式需要提示词，因此即使您没有传入该标志，消息中也会提到 `--print`。在任何环境中，传入 `-p`/`--print` 却没有提示词、也没有通过 stdin 管道传入内容，都会产生相同的错误。

```text theme={null}
Error: Input must be provided either through stdin or as a prompt argument when using --print
```

**解决方法：**

* 对于交互式使用，请在真正的终端中运行 `claude`：使用 Windows Terminal 或 PowerShell 控制台而非 ISE，使用 IDE 的集成终端而非输出窗格
* 对于一次性使用，请传入提示词：`claude -p "your question"`，或通过管道传入：`echo "your question" | claude -p`

### Claude Code can't read the keyboard here

您在没有 [`-p`](https://code.claude.com/docs/zh-CN/headless) 的情况下运行了 `claude`，这会启动一个[交互式会话](https://code.claude.com/docs/zh-CN/interactive-mode.md)，但其标准输入不是终端。可能是某些东西通过管道传输或重定向了它，或者启动 `claude` 的程序提供了自己的输入流。

交互式会话需要一个终端来读取您的按键，而在没有终端时 Claude Code 的行为取决于您的平台：

* **Windows**：Claude Code 将消息打印到 stderr，并以退出码 1 退出，而不是启动界面
* **macOS 和 Linux**：Claude Code 从 `/dev/tty` 读取您的按键并启动会话，任何通过管道传入的文本都会作为您的第一个提示词。当 `/dev/tty` 无法打开时，您会看到此消息，其第一行会提到 `/dev/tty`，而不是 Windows 的措辞。

在 Windows 上，消息如下：

```text theme={null}
Claude Code can't read the keyboard here: stdin is not a terminal (it is piped, redirected, or supplied by the program that launched claude), and on Windows it can't fall back to the console for input yet.
Run claude directly in Windows Terminal, PowerShell, or Command Prompt, without piping or redirecting its input.
To send text as a prompt and print the reply instead, add -p; it also works with --continue and --resume <session-id> (for example: type notes.md | claude -p --continue).
```

**解决方法：**

* 若要以交互方式工作，请直接在终端中运行 `claude`，不要通过管道传输或重定向其输入
* 若要在不使用交互式界面的情况下获取回复（例如从脚本中），请添加 `-p`，并以参数或 stdin 的方式提供提示词，例如 `claude -p "your question"` 或 `echo "your question" | claude -p`。这同样适用于 `--continue` 和 `--resume <session-id>`。

在 v2.1.287 之前，Claude Code 会启动界面而不是打印此消息，然后要么屏幕上什么都不显示，要么以包含 `Raw mode is not supported` 的错误失败。

如果您是在 `claude install` 期间看到 `Raw mode is not supported`，请参阅[安装期间出现 `Raw mode is not supported`](https://code.claude.com/docs/zh-CN/troubleshoot-install#raw-mode-is-not-supported-during-install)。

### Input contained only whitespace

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，Claude Code 会拒绝完全由空格、制表符或换行符组成的提示词，而不是发送它，因为 API 会拒绝没有可见文本的消息。您看到哪条消息取决于空白提示词的来源：

* **`claude -p` 的提示词参数或通过管道传入的 stdin**：`claude` 以 `Error: Input contained only whitespace. Provide a prompt with text through stdin or as a prompt argument when using --print` 退出
* **提交到正在运行的 `--input-format stream-json` 或 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 会话的消息**：Claude Code 会在不调用模型的情况下结束该轮次，会话仍可继续使用。拒绝信息会以一条提示性消息以及该轮次的结果文本的形式送达：`Blank prompt — the message was only whitespace, so nothing was sent to the model.`

在 v2.1.229 之前，Claude Code 会将仅含空白字符的消息发送给 API，API 会以 400 错误拒绝该请求。

**解决方法：**

* 在提示词中包含可见文本。如果脚本从变量或文件构建提示词，请在调用 Claude Code 之前检查来源是否为空。

### stream-json input carried over 256M characters with no newline

您的程序在没有换行符的情况下，向 `claude -p --input-format stream-json` 运行的 stdin 发送了超过 268,435,456 个字符，因此 Claude Code 将此错误打印到 stderr 并以退出码 1 退出，而不是继续缓冲更多输入。消息将该上限表述为 `256M`。在 v2.1.257 之前，Claude Code 会无限制地缓冲此类输入，使内存不断增长，直到进程崩溃或被终止。

```text theme={null}
Error: stream-json input carried over 256M characters with no newline. Each stream-json message must be a single newline-terminated JSON line: either the producer is not newline-terminating its messages, or one message exceeded this budget.
```

如此长且没有换行符的输入，通常意味着生产方根本不是 stream-json 生产方，例如误通过管道传入的二进制文件或纯日志输出。单条消息超过上限也会导致同样的检查失败。

**解决方法：**

* 检查通过管道传入 stdin 的内容。使用 [`--input-format stream-json`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 时，每条消息都必须是以换行符结尾的单行 JSON
* 若要改为发送纯文本，请去掉 `--input-format stream-json`；`claude -p` 默认从 stdin 读取纯文本提示词

### Unknown command

在交互式终端会话中，您提交的 `/` 名称与此会话中的任何命令都不匹配，因此 Claude Code 会报告该名称，而不运行任何内容：

```text theme={null}
Unknown command: /hepl. Did you mean /help?
```

Claude Code 会建议菜单在此会话中列出的最接近的命令名称或别名。如果没有接近的名称，消息会在该名称之后结束。原因通常是以下之一：

* 拼写错误，例如将 `/help` 输成 `/hepl`。[命令菜单如何匹配您输入的内容](https://code.claude.com/docs/zh-CN/commands.md#how-the-command-menu-matches-what-you-type)介绍了如何在提交前选择一个接近的匹配项
* 命令存在，但由于未满足某项要求（例如您的平台、套餐或身份验证方式）而在此会话中不可用。请参阅 [`/web-setup`](https://code.claude.com/docs/zh-CN/web-quickstart#web-setup-shows-no-commands-match-or-unknown-command)、[`/schedule`](https://code.claude.com/docs/zh-CN/routines#schedule-returns-unknown-command) 或 [`/auto-mode-setup`](https://code.claude.com/docs/zh-CN/auto-mode-config#auto-mode-setup-returns-unknown-command) 的相关条目。某些命令在被您组织的策略禁用时会返回其自身的消息，例如 [`Cloud sessions are disabled by your organization's policy`](#cloud-sessions-are-disabled-by-your-organizations-policy)
* 来自[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)或 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-prompts-as-commands)的命令，而该插件或服务器在此会话中未安装或未连接

只有在交互式终端会话中，Claude Code 才会以这种方式回复未匹配的 `/` 名称。在其他所有会话中，它会将该提示词作为普通消息发送给 Claude，并附上一条说明，指出该命令未运行。这些会话包括：

* `-p` 运行
* [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 应用程序
* [桌面应用](https://code.claude.com/docs/zh-CN/desktop.md)的 Code 标签页
* [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)的聊天面板
* [云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)和[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)

对于无法在这些会话中运行的内置命令，Claude Code 仍会回应该命令不可用，而不是将其发送给 Claude。在 v2.1.274 之前，只有云端会话和云端定时任务会将不匹配的名称发送给 Claude。在 v2.1.273 之前，它们也会回应 `Unknown command`。

Claude Code 不会将每个以 `/` 开头的提示词都视为命令。当 `/` 之后的第一个词以标点开头（例如开启 Lean 文档注释的 `/--`），或者是一个路径（例如 `/var/log/syslog`）时，它会将该提示词作为普通消息发送给 Claude。

在 v2.1.236 之前，如果在命令菜单列出与您输入的名称相近的匹配项时按下 `Enter`，Claude Code 会运行该匹配项，因此像 `/hepl` 这样的拼写错误会运行 `/help`，而不是产生此消息。

**解决方法：**

* 运行建议的名称，或输入 `/` 后跟名称的一部分，以查看此会话中可用的命令
* 如果 Claude Code 将文档中记载的命令报告为未知，请在[命令参考](https://code.claude.com/docs/zh-CN/commands.md)中查看其所在行列出的要求

### Diff is too large for ultrareview

您的分支与基础分支之间的 diff（包括未提交和已暂存的更改）超出了 [ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md) 的大小限制，因此 `/code-review ultra` 和 `claude ultrareview` 子命令会在云端会话启动前拒绝审查。被拒绝的审查不会消耗免费次数，也不会计费使用额度。消息会指出生效的限制、您的 diff 大小，以及贡献最多更改行数的文件。在 v2.1.216 之前，消息只显示原始的 diff 统计信息。

```text theme={null}
Diff is too large for ultrareview: 812 files, 96,410 lines changed (limits: 500 files, 8,000 lines). Largest files: package-lock.json (41,904 lines), dist/bundle.js (18,210 lines), src/generated/api.ts (9,876 lines). Pass a closer base branch (`/code-review ultra <branch>`) to narrow the scope, or split the change.
```

审查 Pull Request 时适用相同的限制；该形式的消息以 `PR #<N> is too large for ultrareview` 开头，并指出该 PR 的文件数和行数。

**解决方法：**

* 传入一个更接近您工作的基础分支，例如 `/code-review ultra develop`，使审查仅覆盖相对于该分支的 diff
* 将更改拆分为更小的分支并分别审查。消息中指出的文件贡献了最多的更改行数，因此可以先将它们移到单独的分支中。

### Could not find merge-base with the base branch

`/code-review ultra` 和 `claude ultrareview` 子命令会审查您的分支与基础分支之间的 diff，这需要两者共享一个提交。当 `git merge-base` 找不到共同提交时，Claude Code 会在云端会话启动之前拒绝审查。如果 Claude Code 能够确认克隆是完整的，并且至少有一个分支，它会改为[审查每个已跟踪的文件](https://code.claude.com/docs/zh-CN/ultrareview.md#diff-limits-and-fallbacks)，而不是拒绝。

当 Claude Code 无法确认您的克隆是否完整时，您会看到此拒绝消息。在 Claude Code 无法对每个已跟踪文件生成 diff 的仓库中，您也会看到它。

```text theme={null}
Could not find merge-base with main. Pass the base branch explicitly (e.g. `/code-review ultra develop`) or make sure you're in a git repo with a main branch.
```

第一句之后的提示取决于 Claude Code 观察到的情况：

* **您没有传入基础分支**：Claude Code 与仓库的默认分支进行了比较，并建议您显式传入基础分支，如上例所示
* **您传入的基础分支已存在于您的克隆中**：提示为 ``Make sure <branch> exists locally or on origin (try `git fetch origin <branch>`)``
* **您传入的基础分支不在您的克隆中**：Claude Code 在比较前已从 origin 获取了该分支。提示内容为 ``<branch> was fetched from origin but shares no history with HEAD. If another branch is your real base, pass it explicitly (`/code-review ultra <branch>`)``；当 Claude Code 无法判断您的克隆是否为浅克隆时，它会改为建议 `git fetch --unshallow origin`。在 v2.1.221 之前，对于每个被获取的基础分支，提示都会建议 `git fetch --unshallow origin`，而在完整克隆上，该命令会以 `fatal: --unshallow on a complete repository does not make sense` 失败。

**解决方法：**

* 如果您真正的基础分支是另一个分支，请显式传入：`/code-review ultra <branch>`
* 如果您的克隆可能没有完整历史，请运行 `git fetch --unshallow origin` 并重新运行审查

### Your checkout has no branches

检出可能有提交却没有分支：如果您运行 `git init`，然后运行 `git fetch <url>` 和 `git checkout FETCH_HEAD`，就会得到一个没有任何引用的分离 HEAD。Claude Code 会将您的仓库打包为 git bundle 以上传用于 [ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md)，而它无法打包没有分支或其他引用的仓库，因此 `/code-review ultra` 和 `claude ultrareview` 子命令会在云端会话启动前拒绝审查。

```text theme={null}
Your checkout has no branches (detached HEAD only), which cloud review can't bundle. Create one first — `git checkout -b <name>` — then rerun /code-review ultra.
```

在 v2.1.221 之前，Claude Code 会尝试审查此检出中的每个被跟踪的文件，然后上传失败。

**解决方法：**

* 使用 `git checkout -b <name>` 在当前提交处创建一个分支，然后重新运行审查

### 您的 Claude 账户未连接 GitHub 账户

您运行了 `/code-review ultra <PR#>` 或 `claude ultrareview <PR#>`，在创建云端会话之前，Claude Code 会询问服务器[连接到您 Claude 账户的 GitHub 账户](https://code.claude.com/docs/zh-CN/ultrareview.md#review-a-pull-request)是否能访问该 PR 的仓库。由于没有连接账户，或连接已过期，云端克隆将会失败，因此 Claude Code 拒绝启动。对于被拒绝的启动，Claude Code 不会消耗免费次数，也不会计费使用额度。

```text theme={null}
Ultrareview clones <owner>/<repo> in the cloud with the GitHub account connected to your Claude account, and none is connected (or the connection expired). To fix: run /web-setup to reuse your GitHub CLI login, or connect an account at https://claude.ai/connect-github — then re-run /code-review ultra 1234 (allow a minute after connecting).
```

当 [`/web-setup`](https://code.claude.com/docs/zh-CN/web-quickstart#connect-from-your-terminal) 在您的会话中不可用时，消息只会给出 claude.ai 链接。

**解决方法：**

* 运行 `/web-setup` 将您的 GitHub CLI 登录连接到您的 Claude 账户，或在 [claude.ai/connect-github](https://claude.ai/connect-github) 连接一个账户
* 连接后等待一分钟再重新运行审查

在 v2.1.248 之前，Claude Code 不会在启动前进行此检查。

### Your connected GitHub account can't see the repository

您运行了 `/code-review ultra <PR#>` 或 `claude ultrareview <PR#>`，而[连接到您 Claude 账户的 GitHub 账户](https://code.claude.com/docs/zh-CN/ultrareview.md#review-a-pull-request)无法读取该 PR 的仓库，因此云端克隆将会失败，Claude Code 拒绝启动。对于被拒绝的启动，Claude Code 不会消耗免费次数，也不会计费使用额度。

```text theme={null}
Your connected GitHub account can't see <owner>/<repo> — usually the Claude GitHub app isn't installed on <owner> or wasn't granted this repo (web-connected accounts need it for private repos), or a different GitHub account is connected. To fix: run /web-setup to reuse your GitHub CLI login, or install the app at https://github.com/apps/claude/installations/new — then re-run /code-review ultra 1234.
```

当 [`/web-setup`](https://code.claude.com/docs/zh-CN/web-quickstart#connect-from-your-terminal) 在您的会话中不可用时，消息只会给出应用安装方式。

**解决方法：**

* 如果您本地的 `gh` CLI 可以读取该仓库，请运行 `/web-setup` 将该登录连接到您的 Claude 账户
* 更改后重新运行审查

在 v2.1.248 之前，Claude Code 不会在启动前进行此检查。

### The GitHub App preflight failed transiently

您从本地仓库启动了一个[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，而有两个步骤同时失败。Claude Code 无法构建或上传您仓库的 bundle。在上传之前，它检查了云服务能否从 GitHub 克隆该仓库，而该检查没有得到明确答复，而是以一个可通过重试消除的错误结束，例如网络错误、超时或临时服务器错误。完整消息以导致 bundle 失败的原因开头，例如 `Could not upload repo bundle (<error>)`，并以预检相关的句子结尾：

```text theme={null}
Could not upload repo bundle (<error>). The GitHub App preflight failed transiently (network or service hiccup) — retry in a moment to start from GitHub instead
```

**解决方法：**

* 稍后重新运行该命令。当 GitHub 检查通过时，Claude Code 可以从 GitHub 克隆启动会话，因此失败的上传不再阻止启动
* 如果重试持续失败，消息开头会指出导致上传失败的原因。如果该原因是您可以修复的，请修复它，使会话可以改为从您的本地仓库启动

在 v2.1.251 之前，即使 GitHub 检查只是暂时失败，Claude Code 也会以 `Please set up GitHub on https://claude.ai/code` 结束消息，而设置建议无法消除暂时性故障。

### 仓库上传无法遵循某个 git 设置

您启动了一个[上传本地仓库的云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#send-local-repositories-without-github)，或对某个分支进行 [ultrareview](https://code.claude.com/docs/zh-CN/ultrareview.md)，而上传无法遵循用于决定哪些属性规则适用于您文件的某个 git 设置。如果上传继续进行并遗漏了某条规则，那么 git 在存储前会转换的文件（例如由 clean 过滤器加密的文件）可能会以其在磁盘上的原样上传到云端。因此 Claude Code 会拒绝上传，不会上传任何内容：

```text theme={null}
Not uploading this working tree: core.ignoreCase (which decides whether .gitattributes patterns match file names regardless of letter case) is set in <file>. The upload can’t follow that setting, so a file git changes before storing it (to encrypt it, for example) could be uploaded unchanged. Move the core.ignoreCase line into this repository’s .git/config or directly into your ~/.gitconfig, then retry.
```

消息会指出该设置及其所在位置，并以适用于您所遇情况的解决方法结尾。对于 `core.attributesFile` 和 `attr.tree`，也会出现相同的拒绝信息，各自附带其对应的解决方法。

消息中指出的可能是您的 git 配置通过 `include` 或 `includeIf` 指令引入的配置文件，即使该指令的条件并不适用于此仓库。

**解决方法：**

* 按照消息最后一句中的解决方法操作

### GitHub isn't connected to your Claude account

您从本地仓库启动了一个[云端会话](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md)，例如使用 `/autofix-pr`。您的 Claude 账户没有连接 GitHub 账户，或连接已过期，因此 Claude Code 拒绝启动：

```text theme={null}
GitHub isn't connected to your Claude account, so this repository can't be cloned in the cloud. Run /web-setup to connect with your GitHub CLI login, or connect on the web at https://claude.ai/connect-github
```

当您使用 [`/schedule`](https://code.claude.com/docs/zh-CN/routines#create-from-the-cli) 创建云端定时任务时，同样的消息会以一条指出该仓库的设置说明形式出现；该说明不会阻止创建任务。

**解决方法：**

* 运行 `/web-setup` 将您的 GitHub CLI 登录连接到您的 Claude 账户，或在 [claude.ai/connect-github](https://claude.ai/connect-github) 连接一个账户。有关两者的区别，请参阅 [GitHub 身份验证选项](https://code.claude.com/docs/zh-CN/claude-code-on-the-web.md#github-authentication-options)。
* 连接后等待一分钟再重新运行该命令

在 v2.1.268 之前，Claude Code 会将此报告为 Claude GitHub App 检查的暂时性失败，并建议重试或安装该应用；但这两种做法都不会连接 GitHub 账户。

### GitHub 组织策略阻止了 Claude

您在 Claude Code 提示符下运行了一个会启动云端会话的命令，例如 [`/autofix-pr`](https://code.claude.com/docs/zh-CN/claude-code-on-the-web#auto-fix-pull-requests)。在创建会话之前，Claude Code 会检查 Claude 对 GitHub 上该仓库的访问权限，而 GitHub 拒绝了访问，因为您的 GitHub 组织有一项阻止 Claude 的策略。Claude Code 会就此停止，并显示一条指明该策略的消息。

当阻止访问的是 IP 允许列表时，消息内容为：

```text theme={null}
Your GitHub organization has an IP allowlist that is blocking Claude. Add Claude's IP ranges to your GitHub allowlist.
```

当阻止访问的是单点登录时，消息内容为：

```text theme={null}
Your GitHub organization requires single sign-on. Disconnect and reconnect GitHub on the Connectors page in Claude on the web, click Authorize next to your organization when GitHub asks, then try again.
```

当阻止访问的是 Microsoft Entra ID 条件访问策略时，消息内容为：

```text theme={null}
Your GitHub organization's identity provider (Microsoft Entra ID) has a Conditional Access policy that is blocking Claude. Ask your GitHub Enterprise or Entra ID admin to allow Claude in that policy.
```

**解决方法：**

* **IP 允许列表**：请您的 GitHub 组织或企业的所有者放行 Anthropic 的出站 IP 地址。有关这些地址以及需要更改的 GitHub 设置，请参阅 [GitHub 允许列表和防火墙](https://code.claude.com/docs/zh-CN/network-config.md#github-allow-lists-and-firewalls)。
* **单点登录**：在 [claude.ai/customize/connectors](https://claude.ai/customize/connectors) 断开 GitHub 连接，然后重新连接。当 GitHub 询问时，点击您的组织旁边的 **Authorize**，使新连接获得该组织单点登录的授权。
* **条件访问策略**：请您的 GitHub Enterprise 或 Microsoft Entra ID 管理员在该策略中放行 Claude
* 完成更改后，再次运行该命令

### Single sign-on authorization needed

您运行了 [`/install-github-app`](https://code.claude.com/docs/zh-CN/github-actions#quick-setup)，并选择了一个所属组织强制执行 SAML 单点登录的仓库。在设置之前，Claude Code 会使用 GitHub CLI 检查您对该仓库的访问权限，而 GitHub 拒绝了该检查，因为您的 `gh` 令牌尚未获得该组织的授权。向导会显示警告以及授权步骤：

```text theme={null}
Single sign-on authorization needed
<owner>/<repo> belongs to an organization that enforces SAML single sign-on, and your GitHub CLI token isn't authorized for it yet.
```

**解决方法：**

* 运行 `gh auth refresh -h github.com -s repo,workflow`，以 `repo` 和 `workflow` 作用域重新授权您的 GitHub CLI 登录，并在 GitHub 提示单点登录时授权该组织
* 如果您使用 `GH_TOKEN` 中的个人访问令牌进行身份验证，请打开 [github.com/settings/tokens](https://github.com/settings/tokens)，在该令牌上选择 **Configure SSO**，然后授权该组织
* 再次运行 `/install-github-app`

在 v2.1.273 之前，Claude Code 在这种情况下显示的是 `Admin permissions required` 警告。

### Failed to resume the conversation

Claude Code 无法读取或处理您从 [`claude --resume` 选择器](https://code.claude.com/docs/zh-CN/sessions#use-the-session-picker)中选择的会话的已保存会话记录，因此它会结束进程，而不是在部分加载的状态下继续运行。消息中包含用于重试的命令：

```text theme={null}
Failed to resume the conversation.
Run claude --resume <session-id> to retry, or claude to start a new session.
```

显示该消息后，Claude Code 以退出码 1 退出。而在运行中的会话内使用 `/resume` 选择器时，则会在对话中报告 `Failed to resume conversation`，您当前的会话会继续运行。在 v2.1.216 之前，从 `claude --resume` 选择器恢复失败时，会一直停留在 `Resuming conversation…` 加载动画上，而不是显示此消息。

**解决方法：**

* 使用消息中的会话 ID 运行 `claude --resume <session-id>` 进行重试
* 在 v2.1.285 之前的版本中，如果重试以同样的方式失败，请运行 `claude update` 后再次恢复。当已保存的会话记录包含这些版本无法读取的条目时，这些版本会恢复失败。
* 如果重试再次失败，请运行 `claude` 开始新会话

### No conversation found with the session ID

您向 `claude --resume <session-id>` 传入了一个会话 ID，但没有匹配的已保存会话记录：

```text theme={null}
No conversation found with session ID: <session-id>
```

Claude Code 在显示该消息后以退出码 1 退出。Claude Code 会[先在当前项目中查找该 ID，然后在本机上的所有其他项目中查找](https://code.claude.com/docs/zh-CN/sessions.md#resume-by-session-id-or-name)。在 v2.1.223 之前，查找仅限于当前项目目录及其 git worktree，因此需要从该会话最后工作的目录中恢复。

常见原因：

* **ID 输入错误**：对于非交互式运行，ID 是 [`--output-format json` 输出](https://code.claude.com/docs/zh-CN/headless#get-structured-output)中的 `session_id` 字段
* **会话记录已删除**：Claude Code 会在[保留期](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)（默认 30 天）结束后按照[保留清理规则](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)删除会话记录
* **不同的机器**：Claude Code 将会话记录存储在本地，因此请在运行该会话的机器上恢复它
* **重复副本**：如果您在 `~/.claude/projects` 下复制了项目目录，导致两份会话记录带有相同的 ID，Claude Code 会报告此消息，而不是任意恢复其中一份

**解决方法：**

* 对于交互式会话，使用 `claude --resume` 打开[会话选择器](https://code.claude.com/docs/zh-CN/sessions.md#use-the-session-picker)，按 `Ctrl+A` 将其范围扩大到这台机器上的所有项目，然后选择该会话
* 使用 `claude -p` 或 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 创建的会话不会出现在选择器中，因此请对照您最初运行时输出的 `session_id` 重新检查 ID

### Windows reported an error (EBADF) when Claude Code read this session's transcript file

您在 Windows 上恢复了一个会话，其已保存的[会话记录文件](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)正常打开，但随后读取时因系统错误 EBADF 而失败。该系统错误并未说明读取失败的原因，因此消息会提示可能的原因以及可以尝试的操作：

```text theme={null}
Windows reported an error (EBADF) when Claude Code read this session's transcript file, although the file had opened normally. This can happen when other software intercepts file reads — security, encryption or endpoint-management tools, for example. If it keeps happening for this conversation, try excluding the folder that holds Claude Code's session transcripts from such software (the .claude folder in your user profile, unless the app or CLAUDE_CONFIG_DIR points Claude Code elsewhere), or adding Claude Code to its allowed applications, then resume again.
```

该消息跟在命令自身的失败行之后，例如 `Failed to resume session <session-id>`。`claude --resume` 或 [`claude -p`](https://code.claude.com/docs/zh-CN/headless) 命令在显示该消息后以退出码 1 退出。在会话内使用 `/resume` 后，您当前的会话会继续运行。

**解决方法：**

* 在扫描或拦截文件读取的软件（例如安全、加密或终端管理工具）中排除存放会话记录的文件夹。会话记录默认位于 `%USERPROFILE%\.claude\projects` 下，或位于 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars) 指定的目录下
* 如果无法添加排除项，请改为将 Claude Code 添加到该软件的允许应用程序中
* 再次恢复该会话

在 v2.1.282 之前，失败时没有任何说明：`claude --resume <session-id>` 以 `Failed to resume session <session-id>` 结束，而 `-p` 运行只输出系统错误文本，例如 `Failed to resume session: EBADF: bad file descriptor, read`。

### Cannot switch renderers in this session

切换渲染器时，Claude Code 会重启其进程。您在一个 Claude Code 拒绝重启的会话中运行了 [`/tui`](https://code.claude.com/docs/zh-CN/fullscreen#enable-fullscreen-rendering)，因此它不会切换，也不会保存任何内容。您看到的消息会指明原因：

* `Cannot switch renderers while work is running in the background`：您有正在后台运行的工作，重启会使其被放弃，例如后台 shell 或子代理。请等待工作完成或使用 [`/tasks`](https://code.claude.com/docs/zh-CN/commands) 停止它，然后再次运行 `/tui fullscreen` 或 `/tui default`
* `Cannot switch renderers in this session`：该会话带有 Claude Code 无法传递给重启后进程的限制。在 v2.1.234 之前，Claude Code 仍会重启，而重新启动的会话将不带这些限制运行

在限制消息中，括号内的部分指明了 Claude Code 发现的限制：

```text theme={null}
Cannot switch renderers in this session — it has restrictions a restart can't carry over (permission rules set for this session only). Nothing was changed. Running /tui fullscreen in a session started without them switches every later session too.
```

消息括号中可能显示的各项原因：

* `launch flags: a custom system prompt, a tool allowlist, or restricted settings`：您启动会话时使用了 Claude Code 不会传回给重启后进程的标志。这些标志包括 [`--system-prompt`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)、`--system-prompt-file`、`--append-system-prompt-file`、[`--tools`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 允许列表、[`--setting-sources`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 和 [`--permission-prompt-tool`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)
* `permission rules set for this session only`：来自 hook 或 SDK 调用方的[权限更新](https://code.claude.com/docs/zh-CN/hooks.md#permission-update-entries)添加了目标为 `session` 的拒绝或询问规则。会话作用域的允许规则不会触发拒绝。重启会丢弃这些规则，Claude Code 会改为再次提示
* `ask-before-running rules with no command-line form`：来自 hook 或 SDK 调用方的权限更新在 Claude Code 以 `--allowed-tools` 和 `--disallowed-tools` 传回的规则之外，还添加了询问规则。询问规则没有对应的标志
* `permission rules a command line cannot carry intact` 和 `added directories a command line cannot carry intact`：权限更新在会话中途添加了规则或目录路径。重启后进程的命令行无法将其文本作为相同的值传递

**解决方法：**

* 在不带这些限制启动的会话中运行 `/tui fullscreen`，或运行 `/tui default` 切换回来。Claude Code 会在那里保存 [`tui` 设置](https://code.claude.com/docs/zh-CN/settings-reference#tui)

### Can't restart while work is running or Remote Control is connected

Claude Code 没有重启，您的会话会保持原样继续运行。请按照消息中的修复方法操作。

### Claude Code couldn't restart

当此消息表示您的对话已保存时，对话已存储在磁盘上，您可以从中断处继续。Claude Code 正在重启自身，例如在您运行 [`/tui`](https://code.claude.com/docs/zh-CN/fullscreen#enable-fullscreen-rendering) 后切换到全屏渲染或从全屏渲染切换回来，但无法启动新进程，因此以状态 1 退出：

```text theme={null}
Claude Code couldn't restart. Your conversation is saved. Start Claude Code again and run /resume to pick it up.
```

当重启时没有可重新打开的对话，例如 `/tui` 是您在新会话中的第一个输入时，消息为 `Claude Code couldn't restart. Start Claude Code again.`

**解决方法：**

* 在 shell 中再次运行 `claude`。如果消息表示您的对话已保存，请在新会话中运行 [`/resume`](https://code.claude.com/docs/zh-CN/sessions#resume-a-session) 并选择该对话。如果它不在列表中，请[扩大会话选择器的范围](https://code.claude.com/docs/zh-CN/sessions.md#where-the-session-picker-looks)
* 如果重启持续失败，请在 shell 中使用 [`claude --debug-file claude-debug.log`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 启动 Claude Code。如果从该会话重启失败，您启动时所在目录中的 `claude-debug.log` 会记录一行包含操作系统错误的 `Failed to relaunch:`。[报告问题](#report-an-error)时请附上该行

### Couldn't open Claude Desktop

您在会话中运行了 [`/desktop`](https://code.claude.com/docs/zh-CN/desktop#coming-from-the-cli) 或其别名 `/app`，或在 shell 中运行了 [`claude --desktop`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)，而 Claude Code 用于打开 Claude Desktop 的系统命令失败了。运行 `/desktop` 后，会话会留在终端中；`claude --desktop` 会输出不带 `Error:` 前缀的消息，并以状态 1 退出。

失败的命令显示在括号中，如以下 macOS 示例所示：

```text theme={null}
Error: Couldn't open Claude Desktop (`open` exited 1: LSOpenURLsWithRole() failed for the URL claude://resume?session=<session-id> with error -10814). Open Claude Desktop and try again.
```

**解决方法：**

* 手动打开 Claude Desktop，然后再次运行 `/desktop` 或 `claude --desktop`
* 如需在 macOS 或 Windows 上查看失败命令的完整错误输出，请在开启调试日志的情况下重试，然后查看调试日志：
  * 在会话中，先运行 `/debug`，再运行 `/desktop`
  * 在 shell 中，运行 `claude --desktop --debug-file <path>`

在 v2.1.285 之前，消息以 `Open Claude Desktop and run /desktop again.` 结尾。在 v2.1.275 之前，消息为 `Failed to open Claude Desktop. Please try opening it manually.`，且不会说明失败的内容。

### /terminal-setup 未更改您的 Zed 键位映射

您在 Zed 中运行了 [`/terminal-setup`](https://code.claude.com/docs/zh-CN/terminal-config#enter-multiline-prompts)，而 Claude Code 无法完成对您的 Zed `keymap.json` 的更新，因此保持该文件原样不变。

每条消息都会给出您的 keymap 路径，并附带需要您自行添加的快捷键代码块：

```text theme={null}
Couldn't update your Zed keymap, so it was left unchanged.
To add the binding yourself, add this block to the keymap array in <path to keymap.json>:
{ "context": "Terminal", "bindings": { "shift-enter": ["terminal::SendText", "\u001b\r"] } }
```

消息的第一行指明了原因：

* `Couldn't read your Zed keymap, so it was left unchanged.`：Claude Code 无法读取该文件，例如由于文件权限问题
* `Your Zed keymap isn't a readable list of keybindings, so it was left unchanged.`：文件可以正常读取，但即使允许 `//` 注释和尾随逗号，也无法解析为快捷键块数组
* `Your Zed keymap is a symbolic link, so it was left unchanged.`：`keymap.json` 链接到另一个文件
* `Couldn't back up your Zed keymap; not modifying it.`：Claude Code 无法将该文件复制为其旁边的 `.bak` 备份，因此未做任何更改
* `Couldn't update your Zed keymap, so it was left unchanged.`：合并后的结果未能验证为包含该快捷键的有效键位映射，因此 Claude Code 将其丢弃而未写入。包含重复键的快捷键块可能导致这种情况

**解决方法：**

* 将消息中的块复制到消息所指明路径下 `keymap.json` 的顶层数组中
* 对于 `isn't a readable list of keybindings`，请修复语法错误，或将文件的顶层值改为数组，然后再次运行 `/terminal-setup`

在 v2.1.247 之前，`/terminal-setup` 无法解析使用了 `//` 注释或尾随逗号的 Zed 键位映射，它会用仅包含自身快捷键的内容替换整个文件，同时报告快捷键已安装。要恢复被早期版本替换的键位映射，请使用[输入多行提示词](https://code.claude.com/docs/zh-CN/terminal-config.md#enter-multiline-prompts)中所述的 `.bak` 备份文件。

### Skill usage reports are not available on this connection

您通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 从手机或浏览器运行了 [`/skill-doctor`](https://code.claude.com/docs/zh-CN/skills#find-unused-skills)。Claude Code 不会通过 Remote Control 发送 skill 使用情况报告，而是回复以下消息：

```text theme={null}
Skill usage reports are not available on this connection.
```

**解决方法：**

* 在运行该会话的机器的终端中运行 `/skill-doctor`，或在该机器上运行 `claude -p "/skill-doctor"`

### Custom output styles can't be selected over Remote Control

您通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md) 从移动应用或网页运行了 [`/output-style`](https://code.claude.com/docs/zh-CN/output-styles#change-your-output-style)，或者该命令出现在转发到会话中的消息里。由于这样的轮次可能并非来自账户所有者，Claude Code 在其中只会列出和选择[内置样式](https://code.claude.com/docs/zh-CN/output-styles.md#built-in-output-styles)，并且每当该命令列出样式或无法识别您提供的名称时，都会附加此通知。[自定义样式](https://code.claude.com/docs/zh-CN/output-styles.md#create-a-custom-output-style)名称得到的回复与不存在的名称相同：

```text theme={null}
Custom output styles can't be selected over Remote Control or from a relayed message. Select one in the session itself, or pick a built-in style here.
```

**解决方法：**

* 选择一个内置样式，例如 `/output-style concise`
* 要使用自定义样式，请在项目的 `.claude/settings.local.json` 中设置 [`outputStyle`](https://code.claude.com/docs/zh-CN/settings-reference#outputstyle)，或者如果会话有自己的终端，请在该终端中运行 `/output-style <style>`

### Output styles are saved to local settings which this session doesn't load

您在一个设置来源不包含 `local` 的会话中尝试使用 `/output-style <style>` 或 `/config outputStyle=<style>` 切换[输出样式](https://code.claude.com/docs/zh-CN/output-styles.md)。例如，[`settingSources`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#options) 省略了 `"local"` 的 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/typescript.md) 会话，以及使用省略了 `local` 的 [`--setting-sources`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 值启动的 CLI 会话。这两个命令都会将样式保存到 `.claude/settings.local.json`，而这类会话永远不会读回该文件，因此 Claude Code 会拒绝操作，而不是写入一个不会生效的设置：

```text theme={null}
Output styles are saved to local settings (.claude/settings.local.json), which this session doesn't load, so the style can't be changed here.
```

**解决方法：**

* 将 `local` 添加到会话的设置来源中，然后再次切换
* 在会话确实会加载的设置文件中设置 [`outputStyle`](https://code.claude.com/docs/zh-CN/settings-reference#outputstyle) 键，例如项目中的 `.claude/settings.json` 或 `~/.claude/settings.json`。在 TypeScript SDK 中，请改为在内联 `settings` 对象中设置 `outputStyle`；请参阅[激活输出样式](https://code.claude.com/docs/zh-CN/agent-sdk/modifying-system-prompts.md#activate-an-output-style)

### /recap only runs when you ask for it yourself

该 [`/recap`](https://code.claude.com/docs/zh-CN/interactive-mode#session-recap) 请求并非来自您自己的输入。它来自从 Slack、Teams 或[项目](https://code.claude.com/docs/zh-CN/claude-projects.md)线程转发到会话中的消息，或者来自由[云端定时任务](https://code.claude.com/docs/zh-CN/routines.md)或其他程序发送的提示词。

即使转发的消息是您本人撰写的，也会收到此通知。Claude Code 无法判断转发或自动化的消息是否来自运行该会话的账户所有者，因此会以此通知代替摘要进行回复：

```text theme={null}
/recap only runs when you ask for it yourself in this session: from the terminal, the Claude app or claude.ai/code, or over Remote Control. A message relayed from Slack, Teams or a project thread, or sent by a scheduled task or another program, can't request it.
```

传给 `claude -p` 的 `/recap`，或您自己的 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 应用程序向其启动的会话发送的 `/recap`，都算作您自己的输入。

**解决方法：**

* 亲自打开该会话并在其中运行 `/recap`：在其终端中、在 [Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)或[移动应用](https://code.claude.com/docs/zh-CN/mobile.md)中、在 [claude.ai/code](https://claude.ai/code) 上，或通过 [Remote Control](https://code.claude.com/docs/zh-CN/remote-control.md)
* 如果是云端定时任务或其他程序发送的，请从该提示词中删除 `/recap`

在 v2.1.332 之前，提示中写的是 `sent by a routine or another program`。

### /feedback is disabled by your organization's policy

此消息表示产品反馈已关闭，因此您输入的命令不会打开反馈对话框。组织策略和之前的拒绝都会产生此消息：

* **组织策略**：您组织的策略不允许从 Claude Code 提交产品反馈。`/feedback`、`/bug` 和 `/share` 都会以此消息回应。
* **之前的拒绝**：反馈服务拒绝了您发送的报告，例如显示 [`Couldn't send feedback: Feedback has not been enabled for your organization.`](#couldnt-send-feedback)。此后 `/feedback` 和 `/bug` 可能会以此消息回应。该状态在本机上从该次拒绝起持续七天。这适用于所有套餐，包括 Pro 和 Max。

该消息会指出您在 Claude Code 提示符处输入的命令：

```text wrap theme={null}
/feedback is disabled by your organization's policy. To report a bug, open an issue at https://github.com/anthropics/claude-code/issues. Issues are public, so leave out anything confidential.
```

该消息也可能只有第一句。

**解决方法：**

* 如需报告 bug，请在 [github.com/anthropics/claude-code/issues](https://github.com/anthropics/claude-code/issues) 提交 issue。那里的 issue 任何人都可以阅读，因此请勿包含代码、会话记录以及任何其他机密内容。
* 如果是之前的拒绝导致的，请等待七天后再次发送报告，看服务是否仍然拒绝

在 v2.1.319 之前，之前的拒绝不会产生此消息。

在 v2.1.302 之前，完整消息为 `/feedback is disabled by your organization's policy. Contact your organization admin to enable it.`

## 插件错误

这些错误来自[插件](https://code.claude.com/docs/zh-CN/plugins/overview.md)和[市场](https://code.claude.com/docs/zh-CN/plugins/overview.md)的配置。对于不会产生本页所列消息的插件问题，例如市场 URL 无法加载，或插件安装后没有出现，请参阅[插件故障排除](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md)。

### plugin eval is currently in early access

您运行了 [`claude plugin eval`](https://code.claude.com/docs/zh-CN/plugin-evals) 或 `claude plugin eval init`，它在执行任何操作之前就以退出码 1 退出，并显示以下消息之一：

```text theme={null}
`plugin eval` is currently in early access
```

```text theme={null}
`plugin eval` is currently unavailable
```

第一条消息表示您的版本早于 v2.1.269，即该命令正式可用的第一个版本。第二条消息表示 Anthropic 已在服务器端关闭了该命令；您本机上的任何操作都无法重新启用它。

**解决方法：**

* 运行 `claude --version`，然后运行 `claude update`，并在新会话中再次运行该命令。请参阅[插件评估的要求](https://code.claude.com/docs/zh-CN/plugin-evals.md#requirements)
* 如果您在最新版本上看到第二条消息，请稍后再次运行 `claude update` 后重试

### Marketplace is registered from an untrusted source

有关原因和解决方法，请参阅[插件故障排除中的此消息](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#marketplace-is-registered-from-an-untrusted-source)。

### 市场名称是某个保留名称的另一种拼写

该市场的名称本身并不是保留名称，但 Claude Code 将其视为某个保留名称的另一种拼写。[保留名称](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference.md#reserved-name-spellings)列出了哪些拼写会被视为保留名称。添加市场时，Claude Code 会拒绝此类名称：

```text theme={null}
Failed to add marketplace: "claude.code.plugins" is another spelling of "claude-code-plugins", a reserved marketplace name.
```

如果某个市场已经以此类名称注册，其条目将停止加载，并且 `/plugin`、`claude plugin install` 和 `claude plugin update` 会发出警告：

```text wrap theme={null}
known_marketplaces.json has an entry named "claude.code.plugins", another spelling of the reserved marketplace name "claude-code-plugins", so it is ignored. Remove it with: claude plugin marketplace remove claude.code.plugins
```

当该名称需要 shell 引号时，添加时的拒绝消息为 `This marketplace's name is another spelling of "<reserved>", a reserved marketplace name. It is not exactly the reserved name it appears to be.`

**解决方法：**

* 将市场重命名为一个不会拼写成保留名称的名称，然后重新添加
* 对于条目被忽略的警告，请运行其中给出的 `claude plugin marketplace remove` 命令，或从 `~/.claude/plugins/known_marketplaces.json` 中删除该条目

### Claude Code refuses the marketplace name

某个已注册市场的名称按照该部分所列规则[冒充了 Anthropic 官方市场](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference.md#reserved-names)。

如果某个市场在此检查开始拦截此类名称之前就已以该名称注册，那么该市场以及从中安装的插件将停止加载，因为 Claude Code 每次读取市场目录时都会检查名称。当名称模仿官方名称时，`claude plugin list` 和 `/plugin` 的 **Errors** 选项卡会为每个受影响的插件报告一条以如下内容开头的消息：

```text theme={null}
Claude Code refuses the marketplace name "anthropic-plugins-v2"
```

对于模仿性名称，市场本身的错误会改为 `Claude Code refuses this marketplace's name: it looks like one of Anthropic's own`。`claude plugin marketplace add` 会以 `Marketplace name impersonates an official Anthropic/Claude marketplace` 拒绝任何冒充性名称。

在 v2.1.282 之前，`claude plugin list` 和 `/plugin` 会将模仿性名称市场中的插件报告为加载失败，但不会指明市场名称是原因。

**解决方法：**

* 如果要保留某个设置文件中以 `"source": "settings"` 内联声明的市场，请在删除旧名称之前先为其重命名，因为删除市场时也会从您的设置文件中删除其条目。Claude Code v2.1.292 或更高版本会在消息中列出以下步骤：
  1. 在每个于 `extraKnownMarketplaces` 下列出该市场的设置文件中，为该条目的键及其 `source.name` 设置同一个新的纯 ASCII 名称，且该名称看起来不像官方名称。如果管理员通过您组织的托管设置添加了该市场，则由管理员执行此步骤
  2. 运行 `claude plugin marketplace remove <old-name>`，或在 `/plugin` 的 **Marketplaces** 选项卡中删除旧名称。这还会卸载其插件，并[在可能的情况下](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md#plugin-marketplace-remove)删除这些插件的数据、选项和密钥
  3. 重新启动 Claude Code；如果该文件是项目的设置文件，请在项目文件夹中启动。然后从重命名后的市场安装插件
* 如果要保留任何其他市场，请等待其维护者为其重命名，然后运行 `claude plugin marketplace update <name>`
* 如果要删除该市场，请运行 `claude plugin marketplace remove <name>`。这还会卸载其插件，并[在可能的情况下](https://code.claude.com/docs/zh-CN/plugins/cli-reference.md#plugin-marketplace-remove)删除这些插件的数据、选项和密钥
* 如果您是该市场的发布者，请在 `marketplace.json` 中为其重命名；之后用户只需更新该市场，而无需删除它

### Marketplace is already added from a different source

您在会话中或从 shell 中，通过[安装命令上的 `--marketplace <source>`](https://code.claude.com/docs/zh-CN/plugins/install#add-a-marketplace-and-install-in-one-command) 指定了一个新的市场来源。Claude Code 从该来源获取的目录与您已从其他来源添加的某个市场同名。Claude Code 会保留现有市场而不是替换它，并且插件不会被安装。

```text theme={null}
Marketplace "acme-tools" is already added from a different source (github:acme/plugins). To use this source instead, remove that marketplace first with /plugin marketplace remove acme-tools.
```

**解决方法：**

* 如果您已添加的市场正是您想要的，请按名称从中安装：`/plugin install <plugin>@<name>`
* 如果要切换到新来源，请运行 `/plugin marketplace remove <name>`，然后重试安装

### 插件命令在 shell 命令中引用了 user\_config

某个插件 hook、[监视器](https://code.claude.com/docs/zh-CN/plugins/components.md#monitors)或 MCP [`headersHelper`](https://code.claude.com/docs/zh-CN/mcp#use-dynamic-headers-for-custom-authentication) 命令引用了 `${user_config.KEY}` [插件选项](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md#user-configuration)，而替换后的字符串会被传递给 shell。配置值中若包含 `$(...)`、反引号或 `;`，就会在那里作为代码运行，因此 Claude Code 会拒绝启动该组件，而不是替换该值。此检查针对命令模板执行，因此即使尚未配置任何值，也会出现该错误。在 v2.1.207 之前，该值会被替换到 shell 命令中。

消息的措辞取决于引用该选项的组件类型。shell 形式的 hook 会报告：

```text theme={null}
Hook from plugin formatter@acme-tools references ${user_config.*} in a shell-form command. The substituted value would be re-parsed by the shell. Use exec form instead — {"command": "<executable>", "args": ["${user_config.KEY}", ...]} — or read $CLAUDE_PLUGIN_OPTION_<KEY> from the hook's environment. Command: ./scripts/notify.sh ${user_config.webhook_url}
```

monitor 会报告：

```text theme={null}
Monitor "deploy-status" from plugin deploy-tools references ${user_config.*} in its command. The substituted value would be passed to a shell. Monitor commands cannot safely reference ${user_config.*}; have the monitor script read the value from a config file or prompt instead.
```

MCP `headersHelper` 会报告：

```text theme={null}
headersHelper for MCP server 'internal-api' references ${user_config.*}. The substituted value would be passed to a shell; read the value inside the helper script instead (e.g. from an env var set in the server's "env" block).
```

**解决方法：**

* 对于 hook，添加一个 `args` 数组，使其以 [exec 形式](https://code.claude.com/docs/zh-CN/hooks.md#exec-form-and-shell-form)运行，此时每个 `${user_config.KEY}` 都会成为一个参数，中间不经过 shell。或者删除该引用，改为在脚本中读取 `$CLAUDE_PLUGIN_OPTION_<KEY>` 环境变量
* 对于 monitor，删除该引用，并让 monitor 脚本从配置文件中读取该值
* 对于 `headersHelper`，将 `${user_config.KEY}` 移到服务器的 `headers` 字段中（该字段不会经过 shell 解析），或在辅助脚本中读取该值

### Plugin archive integrity check failed

有关原因和解决方法，请参阅[插件故障排除中的此消息](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#plugin-archive-integrity-check-failed)。

### Path escapes plugin directory

插件的某个组件路径指向插件目录之外，或无法确认其位于插件目录之内，因此 Claude Code 会丢弃该路径并加载插件的其余部分。对于插件在 `plugin.json` 或其[市场条目](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference.md#plugin-entries)中声明的路径，消息中的组件名称（例如 `commands` 或 `hooks`）指明了声明该路径的字段。

```text theme={null}
commands path escapes plugin directory: ./../shared.md
```

在 `claude plugin` 命令的输出中，同一错误显示为 `Path escapes plugin directory: ./../shared.md (commands)`。

Claude Code 既会拒绝按字面写法就指向插件之外的路径（例如 `../shared-utils`），也会拒绝指向插件之外且不在[市场符号链接规则](https://code.claude.com/docs/zh-CN/plugins/host-marketplace.md#share-files-within-a-marketplace-with-symlinks)允许范围内的符号链接。对于符号链接，消息还会说明该路径解析到的位置：

```text theme={null}
commands path escapes plugin directory: ./commands/deploy.md — it resolves to /home/user/shared/deploy.md, outside the plugin directory
```

如果某条消息给出了市场插件自身某个文件（例如 `hooks/hooks.json`）的完整路径，则表示 Claude Code 跳过了该文件。当 Claude Code 无法确认该文件位于插件内部，或者对于[本地市场](https://code.claude.com/docs/zh-CN/plugins/loading.md#in-place-and-copied-plugins)中的插件，无法确认该文件位于其市场内部时，就会跳过该文件。该消息会在下列组件名称下报告这些文件：

* `hooks/hooks.json`：`hooks`
* `monitors/monitors.json`：`monitors`
* 插件根目录下的 `SKILL.md`：`skills`

例如，以下消息针对的是一个解析到插件及其本地市场之外的 `hooks/hooks.json`：

```text theme={null}
hooks path escapes plugin directory: /home/user/my-marketplace/my-plugin/hooks/hooks.json — it resolves to /home/user/dotfiles/hooks.json, outside the plugin directory and its marketplace directory
```

在 macOS 和 Linux 上，Claude Code 还会拒绝任何位置包含反斜杠的组件路径，即使该路径仍在插件之内。组件路径使用 Windows 风格分隔符的插件在 Windows 上可以加载，但在其他平台上会触发此拒绝：

```text theme={null}
commands path escapes plugin directory: ./commands\deploy.md — its path contains a backslash, which is not resolved reliably on this platform
```

在 v2.1.251 之前，即使市场条目中声明的 `commands` 路径指向插件目录之外，Claude Code 也会加载它。

在 v2.1.257 之前，对插件所声明路径的检查只看路径的写法，而不看符号链接指向的位置。

**解决方法：**

* 如果您只是安装了该插件而不负责维护它，请将该消息报告给插件作者
* 对于插件声明的路径，请将被引用的文件移到插件目录内，并使用 `./` 相对路径指向它
* 如果该路径或其在插件内的某个上级文件夹是指向插件之外的符号链接，请用其指向内容的副本替换该符号链接
* 如果消息指出插件声明的路径包含反斜杠，请使用正斜杠编写该路径，例如 `./commands/deploy.md`
* 如果消息以 `EACCES` 结尾，请恢复您对通往该路径所指文件或文件夹的每个目录的执行权限。检查该路径上方的各个目录，然后跟随遇到的每个符号链接，并检查通往其指向位置的各个目录。对于任何其他错误代码，请在[无法检查路径的原因和处理步骤](#path-could-not-be-checked)中查找。
* 如果要与同一市场中的其他插件共享文件，请按照[符号链接规则](https://code.claude.com/docs/zh-CN/plugins/host-marketplace.md#share-files-within-a-marketplace-with-symlinks)，在插件目录内使用符号链接链接这些文件

### 未读取服务器文件路径

`path not read` 消息表示 Claude Code 由于文件路径的原因，没有读取插件所指定的 MCP 或 LSP 服务器文件。插件的其余部分会加载，但不包含该文件定义的服务器。

即使路径仍在插件之内，`..` 部分也会被计入，如下例所示：

```text theme={null}
mcp-servers path not read: ./sub/../x.json is absolute or has a ".." part
```

**解决方法：**

* 如果您只是安装了该插件而不负责维护它，请将该消息报告给插件作者
* 如果您是该插件的维护者，请将服务器文件保留在插件目录内。在清单或市场条目中使用以 `./` 开头且不含 `..` 的路径指定它，例如 `./servers/x.json`
* 如果要在同一市场的多个插件之间共享一个服务器文件，请按照[符号链接规则](https://code.claude.com/docs/zh-CN/plugins/host-marketplace.md#share-files-within-a-marketplace-with-symlinks)，使用符号链接将该文件链接到每个插件中

### Plugin not loaded: its manifest was not read

Claude Code 无法确认某个市场插件位于 `.claude-plugin/plugin.json` 的[清单](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md)是否在插件之内，因此不会从该插件加载任何内容。对于[本地市场](https://code.claude.com/docs/zh-CN/plugins/loading.md#in-place-and-copied-plugins)中的插件，Claude Code 同样无法确认该清单位于该市场之内。该消息出现在 `/plugin` 的 **Errors** 选项卡中，消息末尾的原因说明了 Claude Code 发现的情况。

例如，以下消息针对的是本地市场中的一个插件，其 `.claude-plugin` 文件夹是指向市场之外的符号链接：

```text theme={null}
Plugin not loaded: its manifest /home/user/my-marketplace/my-plugin/.claude-plugin/plugin.json was not read, because it resolves to /home/user/dotfiles/my-plugin/.claude-plugin/plugin.json, outside the plugin directory and its marketplace directory
```

**解决方法：**

* 如果原因以 `EACCES` 结尾，请恢复您对通往该清单的每个目录的执行权限。检查清单上方的各个目录，然后跟随遇到的每个符号链接，并检查通往其指向位置的各个目录。对于任何其他错误代码，请在[无法检查路径的原因和处理步骤](#path-could-not-be-checked)中查找。
* 如果您是该插件的维护者，且原因中说明了清单解析到的位置，则说明 `.claude-plugin` 文件夹或 `plugin.json` 本身是指向该位置的符号链接。请用其指向内容的副本替换该链接。
* 如果您只是安装了该插件而不负责维护它，请将该消息报告给插件作者

### Path could not be checked

Claude Code 向操作系统询问某个插件路径是否存在时，收到了“未找到”以外的错误，因此不会加载该路径所指的内容。插件能加载多少取决于哪个路径失败：

* 插件的某个[默认组件位置](https://code.claude.com/docs/zh-CN/plugins/manifest-reference.md#standard-layout)，例如 `skills/` 文件夹、`monitors/monitors.json` 文件或[插件根目录下的 `SKILL.md`](https://code.claude.com/docs/zh-CN/plugins/components#skills)：插件的其他组件仍会加载
* 插件自身的目录：不会加载该插件的任何内容

在 `/plugin` 中，该错误会指明路径以及操作系统返回的代码：

```text theme={null}
skills path couldn't be checked: /home/user/my-plugin/skills (ELOOP)
```

在 `claude plugin list` 中，同一错误显示为 `Path not found: /home/user/my-plugin/skills (skills, ELOOP)`。

产生此错误的原因包括：

* `ELOOP`：路径中的某个符号链接指向自身或形成了循环
* `EIO` 或 `ESTALE`：该路径位于已损坏或已失效的网络挂载上
* `EACCES`：路径上方的某个目录拒绝了您的遍历权限

**解决方法：**

* 用真实文件夹替换指向自身的符号链接，或将其删除
* 如果该路径位于网络挂载上，请重新挂载该共享
* 如果代码为 `EACCES`，请恢复您对该路径上方各目录的执行权限
* 修复路径后，运行 `/reload-plugins` 或重启 Claude Code，以加载该插件或组件

在 v2.1.265 之前，Claude Code 会将无法检查的默认组件文件夹视为不存在，并在不报任何错误的情况下加载缺少该组件的插件。

### Marketplace entry path does not stay inside the marketplace directory

插件的[市场条目](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference.md#plugin-entries)声明的来源路径，Claude Code 无法将其解析到市场自身目录内的某个位置，因此该插件不会被安装或加载。此拒绝涵盖以下情况：

* 条目路径为绝对路径、通过 `..` 跳出市场，或写成网络路径的形式
* 在 macOS 和 Linux 上，条目路径在开头的 `./` 之后的任何位置包含反斜杠
* 从远程来源（例如 git 或 URL）获取的市场中的条目，通过解析到市场目录之外的符号链接到达其目标
* 通过指向 `marketplace.json` 的直接 URL 添加的市场中的相对条目：Claude Code 只下载该文件，因此不存在可供该路径指向的本地插件文件。请参阅[在基于 URL 的市场中使用相对路径的插件会失败](https://code.claude.com/docs/zh-CN/plugins/troubleshooting.md#plugins-with-relative-paths-fail-in-url-based-marketplaces)

`claude plugin install` 会像这样报告此拒绝：

```text theme={null}
Cannot install my-plugin@my-marketplace: its marketplace entry path does not stay inside the marketplace directory (an absolute, climbing, network-shaped, backslash-containing or link-traversing entry, an entry of a fetched marketplace that resolves or opens outside its tree — or a relative entry in a url-catalog marketplace, which has no local directory)
```

当某个已安装插件的条目未通过同一检查时，`claude plugin list` 会将该插件显示为 `failed to load`，并附带：

```text theme={null}
Plugin source path refused: ./my-plugin does not stay inside its marketplace directory. Check that the marketplace entry has a plain relative path.
```

**解决方法：**

* 如果您是该市场的维护者，请将条目的 `source` 写成使用正斜杠的普通相对路径，例如 `./plugins/my-plugin`，并确保其经过的任何符号链接都指向市场目录之内
* 如果您通过直接 URL 添加了该市场，相对条目将无法解析。请要求市场作者使用[其他插件来源](https://code.claude.com/docs/zh-CN/plugins/marketplace-reference.md#plugin-sources)，或改为从其 git 仓库添加该市场

### Failed to load marketplace configuration

Claude Code 将您添加的插件市场保存在位于 `~/.claude/plugins/known_marketplaces.json` 的注册表文件中。当 Claude Code 无法使用该文件时，需要该注册表的插件命令（例如 `claude plugin install`）会失败，并显示以下两条消息之一：

* `Failed to load marketplace configuration`：文件存在，但不是有效的 JSON 或无法读取。空文件也会以这种方式失败。
* `Marketplace configuration file is corrupted`：文件是有效的 JSON，但其内容与注册表 schema 不匹配。

对于空文件，`claude plugin install` 会报告：

```text theme={null}
✘ Failed to install plugin "my-plugin": Failed to load marketplace configuration: JSON Parse error: Unexpected EOF
```

在 v2.1.246 之前，`claude plugin install` 不会报告此失败。

**解决方法：**

* 打开 `~/.claude/plugins/known_marketplaces.json` 并修复其中的 JSON，或修正消息中指出的与注册表 schema 不匹配的条目
* 如果无法修复，请删除该文件或将其内容替换为 `{}`，然后使用 `claude plugin marketplace add <source>` 重新添加每个市场。下次您在已信任的文件夹中启动 Claude Code 时，它会重新注册您的用户设置或托管设置在 [`extraKnownMarketplaces`](https://code.claude.com/docs/zh-CN/settings-reference#extraknownmarketplaces) 中声明的市场。

### Plugin is required by your organization

您运行了 `claude plugin disable`，或使用 `/plugin` 的 **Installed** 选项卡，尝试关闭一个被您的组织标记为必需的[从 claude.ai 同步的插件](https://code.claude.com/docs/zh-CN/plugins/loading.md#synced-plugins)：

```text theme={null}
Plugin "<name>@synced" is required by your organization and can't be disabled here. Contact your admin to change it.
```

Claude Code 不会保存任何内容，插件保持启用状态。

当您尝试禁用某个必需插件所依赖的插件时，Claude Code 会以同样的方式拒绝，并在消息中指出需要它的那个必需插件。

**解决方法：**

* 请您的 claude.ai 组织的 Owner 在 [**Organization settings** 中的插件页面](https://claude.ai/admin-settings/skills?tab=inventory)上更改该插件的必需状态

### Plugin was not uninstalled

您运行了 [`claude plugin uninstall`](https://code.claude.com/docs/zh-CN/plugins/cli-reference#plugin-uninstall)，或在 `/plugin` 的 **Installed** 选项卡中选择了 **Uninstall**，而卸载停止并显示一条以 `"<plugin>" was not uninstalled:` 开头的消息。如果冒号后的文本以 `installed_plugins.json` 开头，而不是指出某个设置文件，则原因是 `installed_plugins.json` 中包含当前版本的 Claude Code 无法读取的内容。对于这种形式，请参阅[`installed_plugins.json` 包含当前版本无法读取的记录](https://code.claude.com/docs/zh-CN/plugins/troubleshooting#installed-plugins-json-holds-a-record-this-version-cannot-read)。

Claude Code 从 `enabledPlugins` 中移除插件条目并重新读取该作用域的设置文件时，发现插件在其中仍处于启用状态，或者某个可能启用它的文件无法读取或检查。如果在某个设置条目仍可能重新启用插件的情况下删除插件已保存的选项、密钥和数据，这些内容就会丢失，因此卸载会停止：插件保持已安装状态，其保存的任何内容都不会被删除。

```text theme={null}
✘ Failed to uninstall plugin "formatter": "formatter" was not uninstalled: it is still switched on in /home/user/project/.claude/settings.local.json, although the settings change reported no error. It is still installed. Take it out of "enabledPlugins" in that file yourself, then uninstall it again.
```

消息的中间部分指出了文件和原因：

* `it is still switched on in <file>, although the settings change reported no error`：设置写入报告成功，但重新读取文件时该条目仍然存在
* `it is still switched on in <file>, and the settings change failed (<error>)`：文件无法保存，原因见括号内
* `<file> is there and could not be read`：文件存在，但无法作为设置读取，例如因为它不是有效的 JSON，因此它可能仍会启用该插件
* `<file> (not read: it is on a network path or is a link to one, or could not be checked)`：Claude Code 没有读取项目或本地设置文件，因为该文件或包含它的 `.claude` 文件夹是指向网络位置的链接，或者因为它无法检查该路径

`claude plugin uninstall` 以退出码 1 退出，使用 `--json` 时，结果中包含 `failureCode: "settings_still_on"`。`/plugin` 会显示相同的消息。

**解决方法：**

* 按照消息最后一句操作：修复或替换其中指出的设置文件，或自行从该文件的 `enabledPlugins` 中移除该插件的条目，然后再次运行卸载

### Skipping connection (recent failure cached; retries automatically in 15 min, or edit the plugin config to retry now)

此消息表示 Claude Code 没有启动某个 stdio [由插件提供的 MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md#plugin-provided-mcp-servers)，因为与该服务器的连接在不到 15 分钟前失败过：

```text theme={null}
Skipping connection (recent failure cached; retries automatically in 15 min, or edit the plugin config to retry now)
```

会话会在没有该服务器工具的情况下继续，并且 15 分钟结束后，Claude Code 也不会在该会话中再次尝试连接该服务器。当您在最近一次连接失败至少 15 分钟后启动新会话或进行 [`claude -p`](https://code.claude.com/docs/zh-CN/headless) 运行时，Claude Code 会再次尝试连接该服务器。

**解决方法：**

如果希望 Claude Code 无需等待即可再次尝试连接该服务器：

* **在交互式会话中**：运行 `/mcp`，选择该服务器，然后选择 **Reconnect**
* **在 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 应用程序中**：使用该服务器的名称，在 TypeScript 中调用 [`reconnectMcpServer()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#methods)，或在 Python 中调用 [`ClaudeSDKClient.reconnect_mcp_server()`](https://code.claude.com/docs/zh-CN/agent-sdk/python#methods)
* **在 `claude -p` 中**：在同一台机器上，使用与您的运行相同的操作系统账户和 [`CLAUDE_CONFIG_DIR`](https://code.claude.com/docs/zh-CN/env-vars) 值，启动一个加载同一插件的交互式会话。在其中通过 `/mcp` 重新连接该服务器。连接成功后，Claude Code 会在您的下一次运行中尝试该连接。
* **如果您正在开发该插件**：在插件的 `.mcp.json` 或 `plugin.json` 中更改该服务器的 `command`、`args` 或 `env`。Claude Code 会在加载已更改条目的下一个会话或 `claude -p` 运行中尝试该连接。

此消息会替代那次失败连接的错误。如果新的尝试也失败，Claude Code 会报告该次尝试的错误，而不是此消息。

## 工具错误

这些错误来自 Claude 的工具调用。大多数工具错误 Claude 会自行纠正。如果某个错误需要您进行更改，该错误的**处理方法**列表会说明需要更改的内容。

### No such tool available

Claude 调用的工具名称不在会话的工具列表中。Claude Code 会将该错误作为工具调用的结果返回给 Claude，轮次继续进行。当 Claude Code 能判断工具缺失的原因时，会在工具名称后追加一句话，说明原因或给出应改为调用的工具，如第二行所示：

```text theme={null}
Error: No such tool available: <tool name>
Error: No such tool available: read. Tool names are case-sensitive: call Read instead.
```

在您恢复会话后不久，当 Claude 调用某个 MCP 服务器的工具时，该服务器可能仍在进行首次连接尝试。此时 Claude Code 会[等待该服务器](https://code.claude.com/docs/zh-CN/mcp.md#tool-availability)，如果等待结束时该工具仍不可用，则返回此错误。在 v2.1.284 之前，此类调用会立即失败，而不会等待。

工具名称被 Claude Code [截断为 200 个字符](#tool-use-name-over-200-characters)的调用也会因此错误而失败。

**处理方法：**

* 如果只出现一次，无需任何操作。Claude 会读取该错误，轮次继续进行。
* 如果对某个 MCP 服务器工具的调用持续因此错误失败，请在会话中运行 `/mcp`，或在 shell 中运行 `claude mcp list` 来检查该服务器的[状态](https://code.claude.com/docs/zh-CN/mcp.md#server-status)，并从 `/mcp` 中重新连接失败的服务器。在 Agent SDK 中，请参阅[错误处理](https://code.claude.com/docs/zh-CN/agent-sdk/mcp.md#error-handling)。

### MCP server connection closed before the tool call was answered

对 HTTP [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)或 [claude.ai 连接器](https://code.claude.com/docs/zh-CN/mcp.md#use-mcp-servers-from-claude-ai)的工具调用在服务器应答之前断开了连接，因此 Claude Code 无法判断该工具是否已运行：

```text theme={null}
MCP server "<name>" connection closed before the tool call was answered. The tool may have run: check whether it did before running it again.
```

重复该调用可能会重复该工具的操作，例如创建第二个 issue。

**处理方法：**

* 在该工具所操作的服务中检查该操作是否已发生，例如它本应创建的 issue 或记录是否存在
* 如果该操作已发生，请不要再次运行该工具。Claude 收到的是这条消息而不是工具的结果，因此请告诉 Claude 实际结果。
* 如果该操作未发生，请让 Claude 再次运行该工具。您无需先重新连接服务器，因为 Claude Code 会在下一次调用该服务器的某个工具时重新连接它。如果该连接也失败，请参阅[远程服务器在会话中途断开](https://code.claude.com/docs/zh-CN/mcp.md#mid-session-drops-of-a-remote-server)。
* 如果您是该服务器的构建者，且该工具可以安全地调用两次，请[将其标记为可安全重复](https://code.claude.com/docs/zh-CN/mcp.md#tool-calls-pending-when-a-connection-closes)，以便 Claude Code 可以重复丢失的调用

### MCP server is disabled

工具结果中出现这条消息，表示 Claude 调用了一个已[关闭](https://code.claude.com/docs/zh-CN/mcp.md#disable-a-server-without-removing-it)的 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)上的工具。Claude Code 没有连接到该服务器，因此该工具没有运行，Claude 收到的是以下文本而不是结果：

```text wrap theme={null}
MCP server "<name>" is disabled — re-enable it via /mcp to use its tools
```

**处理方法：**

* 如果您本来就打算关闭该服务器，则无需任何操作
* 如果 Claude 需要该服务器的工具，请在 Claude Code 输入框中通过 `/mcp` 重新启用它
* 在 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 应用程序中，如需重新启用该服务器，请在 TypeScript 中调用 [`toggleMcpServer()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#togglemcpserver) 并将 `enabled` 设置为 `true`，或在 Python 中调用 [`toggle_mcp_server()`](https://code.claude.com/docs/zh-CN/agent-sdk/python#claudesdkclient) 并将 `enabled` 设置为 `True`

### MCP tool call timed out with the server's question unanswered

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，某个 [MCP 服务器](https://code.claude.com/docs/zh-CN/mcp.md)在工具调用期间通过 [elicitation](https://code.claude.com/docs/zh-CN/mcp.md#respond-to-mcp-elicitation-requests) 请求输入，而在收到回答之前，该调用的时间限制已用尽：

```text theme={null}
MCP server "<name>" tool "<tool>" timed out after <N>s. The server asked the user a question, and no answer came before the time limit. Do not call this tool again in this turn. Tell the user that the server's question got no answer, and wait for their reply.
```

在 v2.1.310 之前，结果以 `timed out after <N>s` 结尾，不会提及该问题。

**处理方法：**

* 设置一个用于回答服务器请求的 [`Elicitation` hook](https://code.claude.com/docs/zh-CN/hooks#elicitation)
* 在 TypeScript Agent SDK 应用程序中，让您的 [`onElicitation`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#options) 回调在限制用尽之前返回其回答
* 如需给回答留出更多时间，请在该服务器的配置条目中设置更长的 [`timeout`](https://code.claude.com/docs/zh-CN/mcp#time-limits-on-mcp-tool-calls)（以毫秒为单位），例如 `"timeout": 600000` 表示 10 分钟
* 改为在交互式会话中运行该任务，并自行回答服务器的[对话框](https://code.claude.com/docs/zh-CN/mcp.md#respond-to-mcp-elicitation-requests)

### Permission prompt tool returned an invalid result

您传给 [`--permission-prompt-tool`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 的工具返回了一个 Claude Code 无法读取的应答，因此等待该应答的工具调用没有运行，即使该应答允许了该调用：

```text wrap theme={null}
Permission prompt tool returned an invalid result. Expected a single text block param with type="text" and a string text value.
```

**处理方法：**

* 返回一个文本块，其文本为 `{"behavior": "allow"}` 或 `{"behavior": "deny", "message": "<reason>"}`。如需更改输入，请在 `allow` 对象中添加 `updatedInput`。从 v2.1.86 到 v2.1.206，`allow` 需要 `"updatedInput": {}` 才能保留输入。
* 不要返回 [`structuredContent`](https://code.claude.com/docs/zh-CN/agent-sdk/custom-tools#return-structured-data)，您的 MCP SDK 可能会自行添加它。例如，按以下方式注册该工具：
  * **来自 `mcp.server` 的 `FastMCP` 或 `MCPServer`**：使用 `structured_output=False`
  * **来自 `fastmcp` 的 `FastMCP`**：使用 `output_schema=None`，并返回字符串
  * **MCP TypeScript SDK**：不使用 `outputSchema`
* 如果该错误只在输入约为 40 KB 或更大时出现，请不要将输入复制到 `updatedInput` 或拒绝的 `message` 中。如需更改这么大的输入，请[提高您的提示工具的输出限制](https://code.claude.com/docs/zh-CN/mcp.md#raise-the-limit-for-a-specific-tool)。

### Agent would be spawned with zero tools

子代理 [`tools` 列表](https://code.claude.com/docs/zh-CN/sub-agents#supported-frontmatter-fields)中的每个条目都未能匹配到可用工具，因此 Claude Code 拒绝启动该子代理：没有任何工具，它无法执行操作。该消息按问题类型对您的条目进行分组：

* **Unrecognized**：该条目不匹配任何工具名称，通常是拼写错误，例如将 `Grep` 写成 `Grpe`。
* **Not available to subagents**：该条目指定的是一个真实存在但[子代理无法使用](https://code.claude.com/docs/zh-CN/sub-agents.md#available-tools)的工具。后台子代理保留的内置工具集较小，因此当子代理将在后台运行（这是默认行为）时，只有前台子代理才能使用的条目会归入此组。如果您列出了 `Agent`，消息会将其归入下一组。
* **Matched no tools in this session**：该条目有效，但当前会话中目前没有与之匹配的工具，例如未连接 GitHub MCP 服务器时的 `mcp__github__*`，或处于[深度限制](https://code.claude.com/docs/zh-CN/sub-agents.md#let-subagents-spawn-their-own-subagents)的子代理的 `Agent`。

省略 `tools` 字段永远不会触发此拒绝。如果您将 `tools` 列表留空，或 `disallowedTools` 移除了其中的每个条目，Claude Code 同样会跳过拒绝，并在没有工具的情况下启动子代理。

在 v2.1.208 之前，子代理会在没有工具的情况下启动，并可能返回空的或令人困惑的结果。

```text theme={null}
Agent 'code-reviewer' would be spawned with zero tools — refusing. Its tools list resolved to nothing: unrecognized [Grpe]. Fix the agent's tools frontmatter or pass a different subagent_type.
```

**处理方法：**

* 对照[子代理可用的工具](https://code.claude.com/docs/zh-CN/sub-agents.md#available-tools)更正错误中指出的每个条目
* 移除会话中不存在的工具条目，例如来自未连接服务器的 MCP 工具
* 如果条目指定的是已连接的 MCP 服务器，请将该条目与该服务器[工具名称](https://code.claude.com/docs/zh-CN/permissions.md#mcp)中拼写的服务器名称进行比较，例如 `mcp__reports__v2__get_totals` 中的 `reports__v2`。对于该服务器，请写成 `mcp__reports__v2__*`，即 `mcp__` 后接完整名称和 `__*`。如果使用较短的 `mcp__reports`（它指定的是名为 `reports` 的服务器），子代理将得不到任何 `reports__v2` 工具
* 对于[后台子代理会丢弃](https://code.claude.com/docs/zh-CN/sub-agents.md#available-tools)的工具（例如 `CronCreate`），请移除该条目
* 如果要保留 `CronCreate` 之类的工具，请[让 Claude 等待该子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#let-claude-wait-for-a-subagent)，因为 Claude 等待的子代理会在前台运行并保留该工具。如果定义中设置了 `background: true`，请先移除该字段，因为它会让子代理保持在后台运行
* 删除 `tools` 字段而不是列出工具，即可让子代理获得所有[子代理可用的工具](https://code.claude.com/docs/zh-CN/sub-agents.md#available-tools)
* 对于只包含 `Agent` 的 `tools` 列表，请提高[深度限制](https://code.claude.com/docs/zh-CN/sub-agents.md#let-subagents-spawn-their-own-subagents)，或为该 Agent 至少提供一个其他工具：达到该限制时 Claude Code 不会提供 `Agent`，因此不含其他任何内容的列表将解析为没有工具

### File is covered by a Read deny rule

Edit 或 Write 工具被调用于一个匹配 [`Read` 拒绝规则](https://code.claude.com/docs/zh-CN/permissions#read-and-edit)的路径，包括在该路径下创建新文件。这两个工具都会更改 Claude 必须能够回读的内容，因此 Claude Code 会在访问任何文件之前拒绝该调用。NotebookEdit 不受 `Read` 拒绝规则约束。在 v2.1.228 之前，该规则只阻止 Edit 工具；在 v2.1.208 之前，只有 `Edit` 拒绝规则会阻止编辑。

```text theme={null}
File is covered by a Read deny rule in your permission settings and cannot be edited.
```

当 Claude Code 拒绝 Write 工具时，消息的结尾改为 `and cannot be written`。

**处理方法：**

* 如果 Claude 应该能够更改该文件，请在 `/permissions` 或[设置](https://code.claude.com/docs/zh-CN/settings-reference.md#permission-settings)中移除或缩小该 `Read` 拒绝规则
* 如果该文件必须保持不变，请保留该规则，并为同一路径添加 `Edit` 拒绝规则，以同时阻止 NotebookEdit 工具

### Setting blocks writes outside the working directories

当 Claude 尝试写入文件且工具调用因以下消息失败时，表示该路径位于会话的[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)之外，且 [`permissions.blockWritesOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockwritesoutsideworkingdirectories) 已启用：

```text wrap theme={null}
<path> is outside <dirs>; the permissions.blockWritesOutsideWorkingDirectories setting blocks writes outside the working directories. Ask the user to add the directory with /add-dir, or to remove that setting and restart Claude Code.
```

在所有权限模式下，Claude Code 都会拒绝该写入。拒绝消息也可能是：

```text wrap theme={null}
<path>: Writes outside the working directories are blocked (permissions.blockWritesOutsideWorkingDirectories). Add the directory with /add-dir, or remove that setting and restart Claude Code.
```

在 v2.1.347 之前，这两条消息都以 `remove that setting` 结尾。

**处理方法：**

* 如果 Claude 不应写入该位置，则无需任何操作
* 如需让 Claude 写入包含该路径的现有目录，请在 Claude Code 输入框中运行 `/add-dir <directory>`，或在启动 Claude Code 时传入 `--add-dir <directory>`
* 如果该路径是 Claude Code 的设置文件，例如 `~/.claude/settings.json`，请自行编辑它。使用 `/add-dir` 添加其所在目录并无帮助，因为 Claude Code 随后会[将其作为设置文件](#writes-to-claude-code-settings-files-are-blocked)拒绝写入。
* 如需让某个目录在每个会话中都保持可写，请在您的用户设置或托管设置中将其列在 [`permissions.additionalDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-additionaldirectories) 下
* 如需关闭 `permissions.blockWritesOutsideWorkingDirectories`，请从所有设置了它的设置文件中将其移除，然后重新启动 Claude Code
* 如果您的设置文件中都没有 `permissions.blockWritesOutsideWorkingDirectories`，它可能来自 `--settings` 或宿主应用程序。当 Claude Code 无法读取您[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md#keys-that-fail-closed)中的 `permissions` 时，也会拒绝这些写入。请咨询启动或管理该会话的人员。

### Writes to Claude Code settings files are blocked

当 Claude 尝试写入文件且工具调用因以下消息失败时，表示 Claude Code 将该文件视为其设置文件之一，且 [`permissions.blockWritesOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockwritesoutsideworkingdirectories) 已启用：

```text wrap theme={null}
<path>: Writes to Claude Code settings files are blocked while permissions.blockWritesOutsideWorkingDirectories is on, because a settings file can lift that block. While a managed settings folder cannot be resolved, any .json file counts as one.
```

**处理方法：**

* 如需更改某项设置，请自行编辑该设置文件
* 如需让 Claude 再次编辑设置文件，请从所有设置了 `permissions.blockWritesOutsideWorkingDirectories` 的设置文件中将其移除，然后重新启动 Claude Code
* 如果该文件不是您的设置文件之一，请在 Claude Code 视为设置文件的其他文件中查找它：
  * **您传给 `--agents` 或 `--mcp-config` 的文件**：请自行编辑它
  * **[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md#security-considerations)的存储副本及与其一起保存的文件**：请让 [Owner](https://code.claude.com/docs/zh-CN/server-managed-settings.md#access-control) 在服务器托管设置中更改该设置。
  * **当 Claude Code 无法确定 [`managed-settings.d/`](https://code.claude.com/docs/zh-CN/managed-settings#split-a-file-based-policy-across-teams) 文件夹指向何处时的任何 `.json` 文件**：请让您的管理员检查该文件夹

### Path cannot contain null bytes

文件工具调用的路径或模式参数包含空字节，而文件系统和搜索工具无法接受空字节。Read、Write、Edit、NotebookEdit、Glob 和 Grep 会检查这一点，消息会指出工具和参数：

```text theme={null}
Read file_path cannot contain null bytes (\0). Remove the null byte and try again.
```

该工具调用失败，Claude 会看到该错误，轮次继续进行。

**处理方法：**

* 您无需任何操作：该错误会作为工具结果返回给 Claude，且消息本身会告诉 Claude 移除空字节后重试

在 v2.1.281 之前，Read、Write、Edit 或 NotebookEdit 路径中的空字节会以指出 `Path contains null bytes` 的错误结束整个轮次，且工具根本不会运行。

### Command contains an invisible character

[PowerShell 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#powershell-tool)拒绝运行包含 U+FEFF 或 U+180E 的命令：

```text theme={null}
Error: command contains the invisible character U+FEFF (byte order mark) or U+180E (Mongolian vowel separator), and was not run. Remove the character, keep the text that needs it in a file that the command reads, or write it as $([char]0xFEFF) or $([char]0x180E) inside a double-quoted string
```

**处理方法：**

* **对于 Claude 编写的命令**：您无需修复任何内容。该消息会告诉 Claude 如何重写该命令。
* **对于 skill 或命令文件**：该消息跟在 `No shell command in <name> was run` 之后。请参阅[在何处找到该字符并将其移除](#no-shell-command-was-run)。

### Claude Code 重启后已批准的命令未运行

您批准的一条 shell 命令没有运行，Claude 会收到以下消息作为该命令的结果：

```text wrap theme={null}
This call was not run. Claude Code could not confirm that the shell is back in the directory where it was approved. That directory may be gone or replaced, lie outside the directory where the session started, or be one that Claude Code needs approval to enter or is not allowed to examine. The shell's directory is <directory>. If the command still makes sense, cd to the directory it was meant for and make the call again; it may need approval again.
```

该消息的第三句也可能改为 `It does not keep track of that directory across a restart in a session that has been in a worktree.`

**处理方法：**

* 让 Claude 继续；如果系统要求您再次批准该命令，请回应该提示。

### File is too large to read as an image

Claude 尝试使用 [Read 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#read-tool-behavior)将文件作为图像读取，但该文件大于 128 MB，这是 Read 从图像文件加载的上限。未读取任何内容，Claude 会收到以下错误作为工具结果：

```text wrap theme={null}
File is too large to read as an image (the limit is 128MB): <path>. If it is an image, resize it or export a smaller copy, then read that.
```

当路径是管道或设备而非常规文件时，Read 会在接收到超过 128 MB 后停止，并返回以下错误：

```text wrap theme={null}
Cannot read this as an image: <path> is a pipe or a device, not a regular file, and it sent more than 128MB without ending.
```

**处理方法：**

* 如果 Claude 按照 `File is too large` 消息继续调整了图像大小或读取了较小的副本，则无需任何操作
* 如果 Claude 在该错误处停止，请自行导出一个小于 128 MB 的副本（例如降低分辨率），并让 Claude 读取该文件
* 如果路径是管道或设备，请改为让 Claude 读取常规图像文件

### subagent\_type is required

```text theme={null}
subagent_type is required: the general-purpose agent is not available in this session. Available agents: ...
```

Claude 调用 [Agent 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#agent-tool-behavior)时未提供 `subagent_type`，而此会话中没有可供回退的[通用子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#built-in-subagents)。这种情况出现在以下两种配置中：

* 在非交互模式下设置了 [`CLAUDE_AGENT_SDK_DISABLE_BUILTIN_AGENTS=1`](https://code.claude.com/docs/zh-CN/env-vars)，这会移除所有内置子代理
* 会话的主线程 Agent 具有一个不包含 `general-purpose` 的 [`tools: Agent(...)` 允许列表](https://code.claude.com/docs/zh-CN/sub-agents#restrict-which-subagents-can-be-spawned)

**处理方法：**

* 通常无需任何操作：消息会列出会话中实际可用的子代理，因此 Claude 可以使用其中之一重试
* 如果 Claude 持续失败，请将 `general-purpose` 添加到 `tools: Agent(...)` 允许列表中，或取消设置 `CLAUDE_AGENT_SDK_DISABLE_BUILTIN_AGENTS`

在 v2.1.235 之前，相同的调用会以 `Agent type 'general-purpose' not found` 失败。

### Memory index is over its read limit

Claude 写入了[自动记忆](https://code.claude.com/docs/zh-CN/memory.md#auto-memory)索引 `MEMORY.md`，导致其超出了某项读取限制：200 行或 25KB。写入已成功，但会话开始时只会加载前 200 行或前 25KB（以先达到者为准），因此每次读取索引时，超出限制的所有内容都会被丢弃。在 v2.1.210 之前，超出限制的索引会在下次加载时被静默截断，写入时不会发出任何提示。

```text theme={null}
Error: this write left the memory index at MEMORY.md at 214 lines, over its 200-line read limit. The write succeeded, but everything past the limit is silently dropped each time the index is loaded — entries at the end are already invisible to readers. Rewrite it to under 140 lines now: keep one line per entry, move detail into topic files, and merge or drop stale entries.
```

只有会被加载的内容才计入限制。YAML frontmatter 和块级 HTML 注释会在加载索引之前被剥离，因此不计入测量。在 v2.1.211 之前，Claude Code 测量的是原始文件，即使加载的内容在限制之内，frontmatter 或注释也可能触发此错误。

Claude Code 会在写入后将该错误传递给 Claude，而不是在您的终端中以横幅形式显示，因此您可能只会在会话记录中注意到它。

当 Claude 的写入使文件接近但未超过限制时，Claude Code 会返回一条较温和的提醒，要求压缩索引，而不是此错误。

**处理方法：**

* 让 Claude 重写 `MEMORY.md`，或要求它这样做：每个条目保留一行，将详细内容移到主题文件中，并合并或删除过时的条目
* 如需自行精简索引，请参阅[审核和编辑您的记忆](https://code.claude.com/docs/zh-CN/memory.md#audit-and-edit-your-memory)

### pkill pattern matches the Claude Code process

Claude Code 拒绝了 Bash 工具调用中的一条 `pkill` 或 `pkill -f` 命令，因为其模式匹配 Claude Code 进程自身。Claude Code 仅在 Linux 上拒绝，具体是在使用 `pgrep` 测试该模式并在结果中发现其自身的进程 ID 之后。在 v2.1.214 之前，该命令会在 Linux 上运行，匹配的模式会在轮次进行中终止 Claude Code 会话。

```text theme={null}
pkill: refusing to run — this pattern matches the Claude CLI process (PID 12345). Narrow the pattern, or target your own children with `pkill -P $$ ...`.
```

该拒绝会出现在 Bash 工具结果中，而不是在您的终端中以横幅形式显示，Claude 通常会自行调整命令。

**处理方法：**

* 缩小模式范围，使其仅匹配目标进程，例如使用目标二进制文件的完整路径，而不是较短的子字符串
* 如需停止当前 shell 启动的进程，请将 `pkill -P $$` 与模式一起使用，这会将匹配范围限制在该 shell 自身的子进程内

### Failed to write to a teammate's inbox

Claude Code 无法将消息写入 `~/.claude/teams/{team-name}/inboxes/` 下队友的邮箱文件，因此接收方什么也没收到。当 Claude Code 无法创建或更新该文件时，写入就会失败，例如磁盘已满、目录不可写，或其他 Agent 持有收件箱锁的时间过长。在 v2.1.224 之前，即使写入失败，Claude Code 也会报告消息已发送。

该错误会出现在发送方 Agent 的工具结果中，而不是在您的终端中以横幅形式显示，其文本会告诉 Claude 重试：

```text theme={null}
Failed to write to researcher's inbox — nothing was sent. Try again, or message the lead.
```

结构化的 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 协议消息也会以同样的方式失败，错误会指出未送达的消息：当 Claude Code 无法写入计划批准、计划拒绝、关闭请求或关闭拒绝时，错误内容为 `Failed to write the <message> to <name>'s inbox — nothing was sent`。该列表中的 `plan approval` 是负责人批准队友计划的决定；队友提交计划则是单独的 `plan approval request` 消息。该消息以及另外两条协议消息有各自的消息文本和后果：

* `Failed to write the plan approval request to the lead's inbox — plan not submitted; try again`：队友的计划从未送达负责人，队友会一直处于计划模式，直到重新提交成功
* `The permission request could not be delivered to the team lead (mailbox write failed)`：队友的权限请求从未送达负责人，因此没有人批准该工具调用
* `The confirmation could not be written to team-lead's inbox.`：关闭批准本身已生效，队友会退出；只是发给负责人的确认缺失

当您自己在负责人会话中输入 `@name` 并在其后输入消息来给队友发消息时，同样的失败会以通知形式出现：`Couldn't write to @name's inbox — message not sent. Try again.`，并且 Claude Code 会将您的文本保留在输入框中，以便您再次发送。

**处理方法：**

* 请发送方重新发送消息；收件箱锁的争用是暂时的，重试即可解决
* 检查可用磁盘空间，并检查 `~/.claude/teams` 及其下的文件是否可由您的用户写入

### Teammate's agent definition was not restored

Claude 给一个已停止的 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 队友发送了消息，Claude Code 将其恢复，但没有重新应用该队友生成时所依据的[子代理定义](https://code.claude.com/docs/zh-CN/agent-teams.md#use-subagent-definitions-for-teammates)。该通知紧跟在发送方 Agent 工具结果中的恢复报告之后，并说明原因。当定义文件来自一个没有已保存信任的文件夹时，内容如下：

```text wrap theme={null}
Its agent definition was not restored: the folder its definition file came from is not trusted (source: projectSettings), so the teammate is running with the team-essential tools and no custom instructions. To restore it, the user needs to run Claude Code in that folder once and accept the trust dialog (the --debug log names the folder); do not change trust settings on the user's behalf.
```

此检查适用于项目或 `--add-dir` 目录的 `.claude/agents/` 目录中的定义，对父文件夹接受信任对话框并不能满足此检查。

**处理方法：**

* 在[调试日志](https://code.claude.com/docs/zh-CN/debug-your-config.md)指出的文件夹中运行 `claude` 并接受信任对话框。下次 Claude Code 恢复该队友时会重新应用该定义；您无需重新启动负责人会话
* 或者在 `~/.claude.json` 中将 `hasTrustDialogAccepted` 条目设置为 `true`，使用调试日志打印的确切 `projects["<path>"]` 键

### Only a teammate can approve a shutdown request

Claude Code 拒绝了一次 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 关闭批准，因为发送它的会话并未作为队友运行。没有发送任何内容，也没有任何会话被关闭。该拒绝出现在发送会话的工具结果中：

```text wrap theme={null}
Only a teammate can approve a shutdown request, and this session is not running as one. Nothing was sent. To shut down a teammate, send that teammate a shutdown_request message. The teammate is the one that approves it.
```

**处理方法：**

* 如果该拒绝出现在您的负责人会话中，请先检查该队友此后是否已经关闭。该拒绝会连同改为发送 `shutdown_request` 的指示一起返回给 Claude，轮次继续进行。在交互式负责人会话中，当队友批准关闭请求时，会出现 `<name> has shut down.`。
* 如果该队友仍在运行，请在负责人的输入框中要求它关闭该队友，例如 `Ask the researcher teammate to shut down`。请参阅[关闭队友](https://code.claude.com/docs/zh-CN/agent-teams.md#shut-down-teammates)。
* 如果您自己使用 `claude --resume` 恢复的前队友收到了此拒绝，则没有发送任何内容。如需结束该会话，请在其输入框中运行 `/exit`。

### A command-line deny rule cannot be handed to a teammate intact

此消息表示 Claude Code 没有在您的 [agent team](https://code.claude.com/docs/zh-CN/agent-teams.md) 中启动[分屏](https://code.claude.com/docs/zh-CN/agent-teams.md#choose-a-display-mode)队友。Claude Code 会通过队友自己的命令行，将负责人的命令行拒绝规则传递给分屏队友；当队友对其中某条规则的解读会有所不同时，Claude Code 就会停止：

```text wrap theme={null}
The deny rule "<rule>" cannot be handed to a teammate intact, so the teammate was not started. Remove that rule or move it to permissions.deny in settings, then try again.
```

**处理方法：**

* 在负责人会话中运行 `/config`，将 **Teammate mode** 设置为 `in-process`。如果该行显示 `overridden` 且已显示 `in-process`，请循环切换各个值，直到回到该值。然后让 Claude 再次启动该队友。进程内队友[在负责人的实时拒绝规则下运行](https://code.claude.com/docs/zh-CN/agent-teams.md#permissions)。
* 之后从您的用户设置中读取 [`teammateMode`](https://code.claude.com/docs/zh-CN/settings-reference#teammatemode) 的会话也会以进程内方式启动队友，因为 `/config` 会将该选择保存在那里。如需在之后的会话中改回分屏，请将 **Teammate mode** 设置为 `auto`、`tmux` 或 `iterm2`，即您之前使用的那一项。

### Message too large for cross-session delivery

Claude 发给您在这台机器上另一个会话的[跨会话消息](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)太长，无法发送。Claude Code 拒绝了它，接收会话什么也没收到。该拒绝出现在发送会话的工具结果中，而不是在您的终端中以横幅形式显示。它会给出两个大小，以及如何让消息符合限制：

```text wrap theme={null}
Failed to send to api-worker: Message too large for cross-session delivery: the serialized message is 1,203,844 characters and the limit is 1,048,576. Shorten the message text — put bulk content in a file the recipient can read rather than in the message — or split it into smaller messages.
```

重新发送相同的文本也会以同样的方式失败。

**处理方法：**

* 请 Claude 总结该消息，或将大量内容放入文件中并发送该文件的路径
* 请 Claude 将内容拆分为多条较短的消息

在 v2.1.235 之前，Claude Code 会将过大的消息报告为已发送。接收会话会将其丢弃而不读取。

### Too many messages to this session just now

Claude 向您在这台机器上的某个会话快速连续发送了大量[跨会话消息](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)，达到了该会话收件箱的接收上限。Claude Code 拒绝了下一次发送，接收会话没有收到该消息。该拒绝出现在发送会话的工具结果中，而不是在您的终端中以横幅形式显示：

```text wrap theme={null}
Failed to send to api-worker: Too many messages to this session just now: 30 were sent recently and more would be dropped by its rate limit, so this one was not sent. Batch what remains into one message, or wait a little before sending more.
```

**处理方法：**

* 通常无需任何操作：Claude 会将剩余内容合并为一条消息，或等待一段时间后再发送
* 如果是您自己的提示词引发了这批发送，请让 Claude 将剩余内容合并为一条消息

在 v2.1.236 之前，Claude Code 会将这些发送报告为已发送。接收会话会将其丢弃而不读取。

### Cross-session message was dropped at the recipient session's inbox

Claude 向您在这台机器上的另一个会话发送了一条[跨会话消息](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)，而该会话的收件箱在该会话中的 Claude 读取之前将其丢弃了。该行会指出接收方，如果接收方给出了原因，还会在破折号后附上原因：

```text wrap theme={null}
Cross-session message was dropped at the recipient session's inbox (recipient: uds:/tmp/cc-socks/13605.sock) and not delivered — its queue of undelivered peer messages was full. Claude was told not to resend right away.
```

一行可以涵盖多条被丢弃的消息，此时会以复数形式开头，例如 `Cross-session messages (12) were dropped`。如需查找某个地址属于哪个会话，请将其与每个会话中 `/status` 显示的 [`Peer address` 行](https://code.claude.com/docs/zh-CN/cross-session-messaging#the-sessions-inbox-socket)进行比较。

破折号之后，该行会给出以下一个或多个原因：

* `its queue of undelivered peer messages was full`：接收方已持有其队列所允许的最大数量的来自其他会话的未送达消息
* `you sent faster than that session accepts`：发送会话的消息到达速度超过了接收方对单个发送方的接收速度
* `it repeated your previous message`：该消息与发送会话不久前发给此接收方的某条消息完全相同
* `a relay loop between sessions was cut`：该消息延续了一条较长的[可能被截断的回复链](https://code.claude.com/docs/zh-CN/cross-session-messaging.md#limitations)，例如包含这台机器之外某个会话的回复链

**处理方法：**

* 假定接收方从未看到被丢弃的消息。Claude Code 也会告诉 Claude 这一点，并告诉它将仍然重要的内容包含在之后的一条消息中，而不是立即重新发送
* 如果您的会话之间频繁互发更新，请让 Claude 发送更少、更大的消息，例如在会话完成工作时发送一份报告
* 对于 `a relay loop between sessions was cut`，请自己在其中一个会话中输入下一条指令。Claude 响应您自己的提示词而发送的消息会开始一条新的链条

在 v2.1.238 之前，当接收方的收件箱丢弃消息时，发送会话不会收到任何报告。

### Refusing to send a cross-session message

在 Claude Code 将[跨会话消息](https://code.claude.com/docs/zh-CN/cross-session-messaging.md)写入您在这台机器上的另一个会话之前，它会检查目标会话的收件箱套接字是否就是该消息所寻址的端点。如果检查失败，Claude Code 会在发送会话中拒绝发送，目标会话什么也不会收到。对于 Claude 发送的消息，该拒绝会出现在发送会话的工具结果中：

```text theme={null}
Failed to send to api-worker: Refusing to send: reply target is a symlink
```

`Refusing to send:` 后面的文本指出了失败的检查：

* `reply target is a symlink`：目标会话的套接字路径上有一个符号链接。Claude Code 不会通过它投递，因为该位置的链接可能会将消息重定向到目标会话未创建的端点。
* `cannot vet reply target`：Claude Code 根本无法检查目标路径，例如因为读取时出现权限错误。

**处理方法：**

* 通常无需任何操作：这些检查可防止消息到达其寻址会话以外的端点，且没有发送任何内容
* 如果某个会话反复出现 `reply target is a symlink`，请检查是什么在该会话的套接字路径上创建了链接，该路径显示在该会话 `/status` 的 `Peer address` 下

### Refusing to read, write, or search a path

Claude Code 会检查文件路径的[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#read-and-edit)，然后在工具打开文件或开始搜索时再次确认该路径的解析结果。如果无法确认该路径仍然指向检查时批准的位置，Claude Code 会拒绝该操作，而不是继续执行。该拒绝出现在工具结果中：

```text wrap theme={null}
Refusing to read /path/to/file: its symlink resolution changed after permission was checked (a link on the way now leads somewhere the check did not see). If a link in the working directory is being rewritten concurrently, stop that and retry.
```

每次拒绝都会说明其原因：

* `its symlink resolution changed after permission was checked`：路径上的某个符号链接，或 Grep 或 Glob 搜索根目录处的符号链接，在权限检查和操作之间被替换。在读取拒绝中，括号内的短语指出了哪项比较失败。
* `its parent-directory symlink resolution changed after permission was checked`：写入路径所经过的某个目录不再解析到已批准的位置
* `where it leads on disk could not be determined (a link on the way could not be examined, or the links do not resolve)`：Claude Code 无法沿该路径找到磁盘上的最终位置，例如因为路径上的符号链接形成了循环
* `it is a symbolic link. Write to the link's target path instead`：请求写入的位置本身就是一个符号链接，例如 `CLAUDE.md` 是指向 `AGENTS.md` 的符号链接；该消息会引导 Claude 写入链接的目标
* `Refusing to write through symlink: <path>. Resolve the symlink and pass the real target path explicitly.`：在其他写入程序打开文件时捕获到的相同情况，例如写入作为符号链接的 `.mcp.json`
* `Refusing to write into symlinked directory: <path>`：存放该文件的目录本身是一个符号链接，例如项目的 `.claude/` 目录链接到了其他位置
* `a path one of its Read deny rules is written through changed while the search was being prepared. Retry.`：该搜索的某条 `Read` 拒绝规则所指定的路径经过一个符号链接，而该链接在 Claude Code 准备搜索时发生了变化
* `it could not be opened (EACCES) — it is unreadable, or is being replaced concurrently.`：搜索根目录存在但无法打开；括号内的代码是操作系统错误
* `its permission check expired before it ran (too many concurrent file operations). Retry.`：在大量同时进行的文件操作下，Claude Code 在工具使用批准记录之前就将其逐出；重试会执行一次新的权限检查
* `ripgrep was found only by name on PATH, and a search outside the working directory cannot apply your Read deny rules in that configuration`：Claude Code 无法将 `rg` 二进制文件解析为绝对路径，因此拒绝在工作目录之外进行搜索，而不是运行一个您的拒绝规则无法覆盖的搜索

**处理方法：**

* 通常无需任何操作：该拒绝会作为工具结果传递给 Claude，被拒绝的操作不会运行
* 如果某个路径上反复出现符号链接拒绝，请找出是什么在不断重写该处的链接，例如构建工具或文件监视器，或者让 Claude 使用文件的解析路径，而不是链接路径
* 如果 Claude Code 在 Windows 上于 AppContainer 或受限令牌沙箱中运行时，每个文件都出现此拒绝，请升级到 v2.1.265 或更高版本
* 如果在 macOS 上，对于没有任何程序在重写的文件（例如拖入输入框的截图）出现读取拒绝，请升级到 v2.1.273 或更高版本
* 对于 ripgrep 拒绝，请使用包管理器安装 ripgrep，使 `rg` 在 `PATH` 上解析为绝对路径，或者将搜索保持在工作目录之内

在 v2.1.251 之前，Claude Code 仅对文件写入重新检查路径的解析结果，因此在权限检查之后被替换的链接可能会在没有任何消息的情况下将读取或搜索重定向到其他位置。在这些拒绝中，只有父目录、通过符号链接写入和符号链接目录这几种写入拒绝会出现在早期版本中。

在 v2.1.280 之前，不会出现 `where it leads on disk could not be determined` 拒绝。

### The search failed, so this is not a "no matches" result

Claude 运行的 [Grep](https://code.claude.com/docs/zh-CN/tools-reference.md#grep-tool-behavior) 或 [Glob](https://code.claude.com/docs/zh-CN/tools-reference.md#glob-tool-behavior) 搜索在返回任何结果之前就失败了，因此无法确定是否存在匹配项。Claude 收到的代替结果的消息以如下内容开头：

```text wrap theme={null}
The search failed, so this is not a "no matches" result: matches may exist. What happened to the search program (ripgrep) is not known, and no results were read. Run the search once more. If it fails again, tell the user that searches are failing.
```

**处理方法：**

* **首次出现时**：无需任何操作。该消息会要求 Claude 先再次搜索。
* **如果 Claude 表示搜索持续失败**：捕获 ripgrep 的错误以用于错误报告：
  1. 在 shell 中，使用与搜索失败的会话相同的标志启动一个会话，并加上 [`--debug-file claude-debug.log`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags)
  2. 向 Claude 发送导致搜索失败的请求
  3. 如果搜索再次失败，在 `claude-debug.log` 中找到包含 `rg error (signal=` 的行
  4. 在[报告问题](#report-an-error)时附上该行

### Task output swap refused

Claude Code 会将每个 Bash 命令的输出保存到其临时目录下的一个文件中。每次打开这些文件之一时，它都会检查该路径是否仍然指向它创建的文件，没有符号链接、额外的硬链接或被移动的目录将其重定向。此消息表示该检查失败，因此 Claude Code 拒绝了该操作，而不是通过该路径写入或读取输出。该消息出现在 Bash 工具结果中：

```text wrap theme={null}
task output swap refused (tasks dir moved or linked): /private/tmp/claude-501/-Users-you-my-project/1f0e62dc-4b0a-4f5e-9c2d-8a7b6c5d4e3f/tasks/b7k2f9m3q.output. To recover: restart Claude Code with CLAUDE_CODE_TMPDIR set to a fresh directory; or, if /private/tmp/claude-501/-Users-you-my-project is a stray directory or a symbolic link that should not be there, remove that entry itself (not what it points to) and restart.
```

括号内的文本指出了失败的检查。诸如 `output symlink was re-pointed`、`output file identity changed` 和 `not a regular file` 之类的原因都报告同一种情况：输出路径上或沿途的某个东西不再是 Claude Code 创建的文件。只有部分原因带有 `To recover:` 句子。

如果检查在命令仍在运行时失败，Claude Code 会停止该命令，其结果会报告：

```text theme={null}
Command killed: its output file was replaced or could no longer be verified
```

**处理方法：**

* 升级到 v2.1.260 或更高版本。早期版本有时会在不存在链接或被移动目录的情况下显示此消息
* 将 [`CLAUDE_CODE_TMPDIR`](https://code.claude.com/docs/zh-CN/env-vars) 设置为一个新目录后重新启动 Claude Code
* 或者检查 Claude Code 临时目录下您项目的目录，即示例消息中的 `/private/tmp/claude-501/-Users-you-my-project`。如果该路径是一个符号链接，或是一个不应该存在的目录，请删除该链接或目录本身，而不是链接的目标，然后重新启动 Claude Code
* 如果该拒绝反复出现，说明有某个进程在会话运行期间替换、链接或删除 Claude Code 临时目录下的条目。请将 [`CLAUDE_CODE_TMPDIR`](https://code.claude.com/docs/zh-CN/env-vars) 设置为一个没有其他程序管理的目录，然后重新启动

### Disk full or disk quota used up

请在存放 Claude Code 临时目录的卷上释放空间、inode 或磁盘配额。命令结果中以 `Disk full:`、`Disk quota used up:` 或 `Nearly out of inodes:` 开头的行会指出该目录。

Claude Code 会将每个 Bash 和 PowerShell 命令的输出保存到该目录下的一个文件中。如果由于该卷或您在其上的配额已满，Claude Code 无法创建该文件，您的命令将不会启动，Claude 读取到的结果为：

```text wrap theme={null}
The command was not started: this computer's disk is full (ENOSPC) on the volume holding /tmp/claude-501 (Claude Code's temporary directory), so the file that captures command output could not be created there and nothing ran. Free space on that volume, or restart Claude Code with CLAUDE_CODE_TMPDIR set to a directory on another one, then retry. If this is the user's own computer, tell them before deleting anything to make room.
```

`Disk full:`、`Disk quota used up:` 和 `Nearly out of inodes:` 消息出现在命令已运行并以非零代码退出之后。例如：

```text wrap theme={null}
Disk full: this computer's volume holding /tmp/claude-501 (Claude Code's temporary directory) has 3 MB free, so whatever this command printed was lost and its own writes may have failed with "No space left on device". Free space on that volume, or restart Claude Code with CLAUDE_CODE_TMPDIR set to a directory on another one, then retry. If this is the user's own computer, tell them before deleting anything to make room.
```

**处理方法：**

* 在 macOS 和 Linux 上，在 shell 中运行 `df -h <dir>`，查看哪个卷存放该目录以及其已用程度。`df -i <dir>` 会显示剩余的 inode 数量。`<dir>` 是您的消息中指出的目录，例如 `df -i /tmp/claude-501`
* **`Disk full: this computer's volume` 或 `disk is full (ENOSPC)`**：在该卷上的任意位置删除您不需要的文件
* **`Disk quota used up:`、`disk quota is used up (EDQUOT)` 或 `Disk full: a test write`**：删除您自己在该卷上的文件，即使该卷仍显示有可用空间
* **`Nearly out of inodes:`**：删除该卷上的大量文件。无论大小，每个文件都占用一个 inode，因此重要的是文件数量，而不是文件大小
* 或者将 [`CLAUDE_CODE_TMPDIR`](https://code.claude.com/docs/zh-CN/env-vars) 设置为有空间的卷上的目录，然后重新启动 Claude Code
* 然后让 Claude 再次运行该命令

在 v2.1.309 之前，消息内容如下，处理步骤相同：

* `Your disk quota is full on the filesystem with Claude Code's temp directory <dir> (EDQUOT)`
* `The filesystem with Claude Code's temp directory <dir>, or your disk quota on it, is full (ENOSPC)`
* `Command output was lost: the temp filesystem at <dir> is full` 或 `... is out of inodes`
* `The command was not started: this computer's disk is full (ENOSPC), so the file that captures command output could not be created. Nothing ran.`，或带有 `(EDQUOT)` 的相同消息。此形式不指出目录：请在存放系统临时目录（例如 `/tmp`）的卷上查找，或在 `CLAUDE_CODE_TMPDIR` 所设置目录所在的卷上查找

在 v2.1.305 之前，因磁盘已满而无法由 Claude Code 启动的命令只会返回操作系统的错误文本。该文本例如为 `ENOSPC: no space left on device, open <path>.output`。

### git is not installed on this Mac

此消息表示 Claude Code 中的某个步骤需要 git，而它找到的 git 是 Apple 位于 `/usr/bin/git` 的占位程序。提供 git 的开发者工具尚未安装。

Claude Code 不会启动该占位程序，而是显示以下文本，例如出现在一条较长的消息中：

```text wrap theme={null}
git is not installed on this Mac. To install it, run xcode-select --install, then try again.
```

**处理方法：**

* 在终端中运行 `xcode-select --install`，完成它启动的安装，然后在 Claude Code 中重试您之前进行的操作

### File is not valid UTF-8

Claude 对一个字节无法按 UTF-8 解码的文件使用了 Edit、Write 或 NotebookEdit 工具，Claude Code 拒绝了该更改。没有写入任何内容，因此文件保持原样。

该消息出现在工具结果中：

```text wrap theme={null}
File is not valid UTF-8: it uses a legacy encoding such as Windows-1252, Shift-JIS or GBK, it is UTF-8 with damaged or cut-off characters, or it is binary. These tools write UTF-8 (or UTF-16LE behind its byte-order mark) and never convert a file's encoding on their own, so nothing was written. If the file is text, make the change with a shell command that reads and writes it in its own encoding (iconv, or PowerShell Get-Content/Set-Content -Encoding; for damaged UTF-8, a command that works on bytes, such as LC_ALL=C sed) and keeps its other bytes, or ask the user whether to convert it to UTF-8 or repair it first. To replace the whole file with new UTF-8 text anyway, delete it first, then Write it.
```

本应是 UTF-8 的文件，只要包含哪怕一个无效字节序列，也会收到此消息，因为该检查针对的是文件的全部字节。

**处理方法：**

* 如需保持文件的当前编码，请按照消息的指示，让 Claude 使用以该编码读写文件的 shell 命令进行更改
* 如需继续使用 Edit 工具编辑该文件，请将其转换为 UTF-8，或修复本应是 UTF-8 的文件中的无效字节，然后让 Claude 再次进行编辑

在 v2.1.299 之前，Write 可能会替换此类文件并将其保存为 UTF-8。在 v2.1.296 之前，Edit 和 NotebookEdit 会应用此类编辑，并将它们无法解码的每个字节保存为替换字符 `U+FFFD`。在这些版本上，请更新 Claude Code。

### Refusing to apply edits: a hook is configured for file edits in this session

Claude 尝试通过[一步更新](https://code.claude.com/docs/zh-CN/artifacts.md#turn-off-one-step-artifact-updates)发布 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md)，即在发布中包含对该 Artifact 文件的一处小改动，但 Claude Code 拒绝了。没有发布任何内容，文件也保持不变。该消息出现在 Artifact 工具结果中：

```text wrap theme={null}
Refusing to apply edits to <path>: a hook is configured for file edits in this session, so a publish can't apply edits here. Edit the file, then publish it without edits. Nothing was published.
```

当您的会话中存在针对 `Edit` 或 `Write` 的 [`PreToolUse` hook](https://code.claude.com/docs/zh-CN/hooks#pretooluse) 或 [mod](https://code.claude.com/docs/zh-CN/plugins/mods/overview.md) 时，Claude Code 不允许一步更新。

**处理方法：**

* 如果 Claude 随后编辑了该文件并将其发布，则无需任何操作
* 如果 Claude 在该消息处停止，请让 Claude 编辑该文件并发布
* 如果该消息反复出现，请退出并重新启动 Claude Code
* 如果重新启动后该消息仍然出现，请[关闭一步更新](https://code.claude.com/docs/zh-CN/artifacts.md#turn-off-one-step-artifact-updates)

### The source file is not valid UTF-8 text

Claude 尝试从一个字节无法解码为文本、或其文本已包含替换字符 `U+FFFD` 的文件发布 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md)，因此 Claude Code 在上传任何内容之前拒绝了该发布。该消息出现在 Artifact 工具结果中，并指出需要修复的第一个位置：

```text wrap theme={null}
file_path: the source file is not valid UTF-8 text (first invalid byte at line 12, column 40). It may be saved in another encoding or contain binary data. Rewrite it as UTF-8, then publish again. Nothing was published.

file_path: the source file has the replacement character U+FFFD at line 12, column 40, usually left where an earlier edit or paste lost a character. Replace it with the intended text (in HTML, write an intended U+FFFD as &#xFFFD;), then publish again. Nothing was published.
```

Claude Code 会按 UTF-8 解码该文件；如果文件以小端序 UTF-16 字节顺序标记开头，则按 UTF-16 解码。当此类 UTF-16 文件无法解码时，第一条消息会指出 `UTF-16`，但仍会告诉您将文件重写为 UTF-8。当指出的位置之后还有更多位置时，消息会在该位置后附加一个计数，例如 `(+2 more)`。

**处理方法：**

* 通常无需任何操作：Claude 会重写该文件并再次发布
* 如果该文件是您编写或导出的，请将其重新保存为 UTF-8，并将每个 `U+FFFD` 替换为先前编辑、粘贴或转换中丢失的字符
* 如需在页面上显示有意使用的 `U+FFFD`，请在 HTML 中将其写为 `&#xFFFD;`，而不是使用字面字符

在 v2.1.267 之前，Claude Code 会不经检查地上传此类文件，改由服务器拒绝发布。

### Not published: that file is on a network share

Claude 尝试从一个指定了网络主机的路径上的文件发布 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md)：

* 在 Windows 上，是一个不在您启动时通过 [`--add-dir`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 传入的映射网络驱动器下的 `\\server\share` 路径
* 在 macOS 或 Linux 上，是一个自动挂载路径，例如 `/net/<host>/page.html`

查找此类路径会联系它所指定的主机，而在 Windows 上，这种联系可能会将您的凭据发送给该主机。Claude Code 拒绝发布该文件，也不会读取它。该拒绝出现在 Artifact 工具结果中：

```text theme={null}
Not published: that file is on a network share. Publish a file from this session's folders instead.
```

**处理方法：**

* 如果您不需要那个确切的文件，则无需任何操作：消息会告诉 Claude 改为从会话自己的文件夹中发布文件
* 如需发布那个确切的文件，请将其复制到本地磁盘上的文件夹中，然后再次请求
* 在 Windows 上，如需让 Claude 直接从共享发布，请将其映射到一个驱动器号，并在启动 Claude Code 时传入该驱动器。例如在 PowerShell 中，运行 `net use Z: \\server\share`，然后运行 `claude --add-dir Z:\`。之后 Claude 就可以从该驱动器发布文件。在会话中途使用 `/add-dir` 添加该驱动器是不够的。
* 在 macOS 或 Linux 上，请将共享挂载到某个目录（例如 `/mnt` 或 `/Volumes` 下的目录），并从该路径而不是自动挂载路径发布

### Not published: Claude sent the same content again after a newer version of the artifact turned it away

Artifact 调用下方的这行红色文字表示 Claude Code 阻止了一次重复发布：[Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) 没有更新，Claude 用于发布的文件也没有写入任何内容。除非 Claude 在未发布的情况下停止，否则您无需任何操作。

在会话早些时候，由于该 Artifact 有了更新的版本，例如由某位[编辑者](https://code.claude.com/docs/zh-CN/artifacts.md#let-someone-edit-with-you)或您的另一个会话发布的版本，Claude Code 拒绝了一次发布。该行的结尾说明了 Claude 接下来需要做什么：

```text wrap theme={null}
Not published: Claude sent the same content again after a newer version of the artifact turned it away. Claude needs to work from that newer version first.
Not published: Claude sent the same content again after a newer version of the artifact turned it away. The artifact hasn't changed since, so publishing it once more should go through.
Not published: Claude sent its changes again over the same file after a newer version of the artifact turned them away. Claude needs to work from that newer version first.
Not published: Claude sent its changes again over the same file after a newer version of the artifact turned them away. The artifact hasn't changed since, so publishing once more should go through.
```

**处理方法：**

* **以 `Claude needs to work from that newer version first` 结尾**：如果 Claude 在此处停止，请让它获取该 Artifact 的当前版本，将其更改合并进去，然后再次发布
* **以 `should go through` 结尾**：如果 Claude 在此处停止，请让它再次发布

### Reading a local file from outside the connected folders in a Cowork session

在 Claude Desktop 应用中于您的机器上运行的 [Cowork](https://claude.com/docs/cowork/overview) 会话里，Claude 为一个 [Artifact](https://code.claude.com/docs/zh-CN/artifacts.md) 指定了一个本地文件。Claude Code 无法确认该文件是会话已连接文件夹内的普通文件：该路径位于这些文件夹之外、经过了符号链接，或者其写法可能指向与表面上不同的文件。读取此类文件需要您的批准，而在无法向您显示批准卡片的会话中（例如设置为跳过所有批准的会话），Claude Code 会拒绝该读取。

该拒绝出现在 Artifact 工具结果中；当文件根本无法检查时，则会改为指出该失败：

```text wrap theme={null}
Reading a local file from outside this session's connected folders, or through a link, needs the approval card, and no one can answer it in this Cowork session. Use a plain file inside the connected folders; do not retry this file in this session.

cannot read file_path (ENOENT) — the file could not be examined, and no one can answer the approval card in this Cowork session. Check that the file exists as a plain file inside the connected folders, then retry with that path.
```

**处理方法：**

* 通常无需任何操作：消息会告诉 Claude 改为使用已连接文件夹内的普通文件
* 如需将那个确切的文件放入 Artifact，请将其作为常规文件（而不是符号链接）复制到会话的某个已连接文件夹中，然后再次请求

### WebFetch cannot fetch localhost

Claude 调用 [WebFetch](https://code.claude.com/docs/zh-CN/tools-reference.md#webfetch-tool-behavior) 时使用的 URL 的主机名不含点，例如 `http://localhost:3000`，或类似 `http://wiki/` 的纯内网名称。WebFetch 会在发出任何请求之前拒绝这些 URL：

```text wrap theme={null}
WebFetch cannot fetch localhost or other hostnames without a dot. To reach a local server, use Bash with curl instead.
```

**处理方法：**

* 通常无需任何操作：该消息会引导 Claude 通过 Bash 工具使用 `curl`，它可以访问本地和内网服务器

在 v2.1.268 之前，WebFetch 会以通用的 `Invalid URL` 错误报告这些 URL。

### Claude Code is unable to fetch from a host

在请求页面之前，WebFetch 会将 URL 的主机名发送到 `api.anthropic.com`，以对照 Anthropic 的域名安全阻止列表进行检查。此消息表示检查的答复是该主机名无法获取：

```text wrap theme={null}
Claude Code is unable to fetch from example.com
```

Claude Code 没有联系该主机，因为检查在请求之前运行。

有关该检查发送的内容，请参阅 [WebFetch 域名安全检查](https://code.claude.com/docs/zh-CN/data-usage.md#webfetch-domain-safety-check)。

### WebFetch domain safety check failed

在获取 URL 之前，WebFetch 会将该 URL 的主机名发送到 `api.anthropic.com`，以对照 Anthropic 的[域名安全阻止列表](https://code.claude.com/docs/zh-CN/data-usage.md#webfetch-domain-safety-check)进行检查。如果检查无法完成，WebFetch 就无法确认该域名是安全的，因此不会获取该页面，工具结果会改为包含以下消息之一：

```text wrap theme={null}
The safety check for domain example.com is rate-limited (too many domain checks from this network; the limit is shared and can stay exhausted for minutes). Do not retry WebFetch in a loop or sleep to wait it out; continue without this page and report that its safety check was rate-limited. A single later attempt is fine; if that is rate-limited too, stop.

Unable to verify if domain example.com is safe to fetch. This may be due to network restrictions or enterprise security policies blocking claude.ai.
```

* `rate-limited`：检查端点以 HTTP `429` 响应。该消息会告诉 Claude 在没有该页面的情况下继续，并且之后最多再尝试一次。Claude Code 不会缓存失败的检查，因此之后对该域名的获取会再次运行检查。如果您网络上的会话经常遇到这种情况，可以在设置中使用 [`skipWebFetchPreflight: true`](https://code.claude.com/docs/zh-CN/settings-reference#skipwebfetchpreflight) 跳过该检查。
* `Unable to verify`：检查请求失败、超时或收到其他错误状态。如果您的网络阻止了 `api.anthropic.com`，请将该域名加入允许列表，或在设置中使用 [`skipWebFetchPreflight: true`](https://code.claude.com/docs/zh-CN/settings-reference#skipwebfetchpreflight) 跳过该检查。

在 v2.1.286 之前，速率限制消息的内容为 `The safety check for domain example.com is temporarily rate-limited (too many domain checks from this network). Retry after about a minute; retrying sooner will fail the same way.`。
在 v2.1.285 之前，被速率限制的检查会改为以 `Unable to verify` 消息报告。

## 后台会话错误

[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)运行时没有属于自己的交互式终端，因此需要交互式终端的命令在其中的行为有所不同。这些消息会出现在后台会话的会话记录中、连接到后台会话的终端中、您从中分派会话的会话或 shell 中；对于下方的 [worktree 防护条目](#write-or-command-blocked-because-the-path-cannot-be-safely-resolved)，还会出现在任何隔离在 worktree 中或正在运行 worktree 隔离子代理的会话中。如果某条消息只出现在某一个使用入口，其条目会加以说明。

### 在后台会话中被拒绝的命令

在没有终端连接到后台会话时，会打开交互式对话框的命令无法打开对话框。`/install-github-app`、`/mcp` 设置列表以及 MCP 服务器菜单中的身份验证操作会以一条消息作为响应。对于 `/install-github-app` 和 `/mcp` 设置列表，该会话还会出现在 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)的 **Needs input** 下，以便您找到它、连接并再次运行该命令。在有终端连接时，这些命令可正常工作。

在 v2.1.216 之前，`/install-github-app` 或 `/mcp` 设置列表被拒绝后，会话不会出现在 **Needs input** 下。在 v2.1.213 至 v2.1.215 中，这些命令在有终端连接时仍可正常工作，拒绝消息会提示您连接并再次运行该命令。从 v2.1.208 至 v2.1.212，即使有终端连接，Claude Code 也会拒绝这些命令，并显示类似 `Can't open MCP settings in a background session` 的消息；在这些版本上，请改为在常规 `claude` 会话中运行该命令，或进行升级。在 v2.1.208 之前，这些命令会在后台会话内打开其对话框。仅在 v2.1.208 中，Claude Code 还会在后台会话中拒绝 `/model` 选择器，并且 `/upgrade` 会打印升级 URL 而不是打开浏览器。

消息措辞中会指明具体命令。`/mcp` 设置列表会报告：

```text theme={null}
Can't open MCP settings while no terminal is attached to this background session. This session now shows "needs input" in agent view — open it and run /mcp to manage servers, or use `/mcp enable|disable|reconnect <server>` to steer without the panel.
```

**解决方法：**

* 从 agent view [连接到该会话](https://code.claude.com/docs/zh-CN/agent-view.md#attach-to-a-session)，然后再次运行该命令
* 要在不连接的情况下管理服务器，请从 [peek 面板](https://code.claude.com/docs/zh-CN/agent-view.md#peek-and-reply)发送 `/mcp reconnect <server>`、`/mcp enable <server>` 或 `/mcp disable <server>`

### Write or command blocked because the path cannot be safely resolved

Claude 使用了一种 [worktree 隔离防护](https://code.claude.com/docs/zh-CN/agent-view.md#how-file-edits-are-isolated)无法解析为单一可验证位置的写法来引用文件或工作目录。该防护会在[任何隔离在 worktree 中的会话](https://code.claude.com/docs/zh-CN/worktrees.md#how-claude-code-enforces-isolation)（无论是交互式还是后台会话）以及 [worktree 隔离的子代理](https://code.claude.com/docs/zh-CN/worktrees.md#isolate-subagents-with-worktrees)中检查写入操作和命令的工作目录。它会先解析符号链接，再检查该操作是否会触及共享检出；当解析失败时，它会阻止该操作，而不是任其落入共享检出。消息会指明它拒绝的路径形式以及如何重试：

```text theme={null}
This write was blocked because the path is spelled in a form that cannot be safely resolved (for example through a symlink storing a raw dot segment, a network-share or device-namespace shape, or an unreadable ancestor directory). If the file is inside the worktree /path/to/worktree, address it by its direct symlink-free path instead.
```

被阻止的命令会针对其工作目录报告相同的原因，并以 `re-run the command from its direct symlink-free path` 结尾。在 v2.1.217 之前，该防护在比较路径写法时不解析符号链接，因此这些写法不会被阻止，经由符号链接路由的写入可能会落入共享检出。

**解决方法：**

* 通常无需操作：完整消息会作为工具错误发送给 Claude，Claude 会使用消息中指明的直接路径进行重试。对于被阻止的文件编辑，对话视图只显示一行简短的 `Error editing file`；完整消息显示在会话记录视图中，您可以按 `Ctrl+O` 打开该视图。被阻止的命令会在其命令输出中打印该消息。
* 如果同一文件上反复出现阻止，则该路径很可能经过一个已提交的、目标包含 `..` 的符号链接，例如 `docs/current -> ../README.md`；请让 Claude 通过目标文件的真实路径而不是通过该链接来编辑它

### Write or command blocked because the path names a network location

Claude 通过一个指向不在您机器上的驱动器的路径来引用文件或工作目录，例如 `\\server\share\file` 这样的 UNC 共享或 `/net` 自动挂载路径，而该会话的检出位于本地磁盘上。同一个 [worktree 隔离防护](#write-or-command-blocked-because-the-path-cannot-be-safely-resolved)无法验证此类路径不会进入共享检出，因此会阻止该操作。将会话隔离在 worktree 中并不能解除这一阻止。消息会指明应改用的路径形式：

```text theme={null}
This write was blocked because the path is network-shaped (a UNC share or /net automount spelling) while this session's checkout is local. Isolating cannot unblock it. If the file is genuinely inside the worktree /path/to/worktree, address it by its local, plainly-spelled path instead.
```

被阻止的命令会针对其工作目录报告相同的原因，并以 `re-run the command from its local, plainly-spelled path` 结尾。在 v2.1.217 之前，该防护只比较路径文本，因此通过 UNC 或 `/net` 路径引用检出内的文件不会被阻止。

**解决方法：**

* 通常无需操作：Claude 会使用消息要求的本地写法进行重试

### 命令被 worktree 隔离检查阻止

Claude 在[隔离在 worktree 中的会话](https://code.claude.com/docs/zh-CN/worktrees.md#how-claude-code-enforces-isolation)中运行了 Bash、[PowerShell](https://code.claude.com/docs/zh-CN/tools-reference.md#powershell-tool) 或 [Monitor](https://code.claude.com/docs/zh-CN/tools-reference.md#monitor-tool) 命令，而 Claude Code 拒绝了它。

消息会显示 `is isolated in the worktree <path>, but`，后面跟着原因，例如 git 指向了主检出（消息中称之为 shared checkout）：

```text wrap theme={null}
This session is isolated in the worktree /path/to/worktree, but this command runs git outside it, in the shared checkout or another worktree (/path/to/main-checkout). Refusing to run it — a worktree-isolated session's git commands must stay in its own worktree. Run the equivalent there, without that path.
```

原因包括：

* 该命令会在主检出中运行，或在主检出内的另一个 worktree 中运行。消息会说明其工作目录 `resolved to the shared checkout` 或 `is in a different worktree`。
* Bash 或 Monitor 命令将 git 指向了主检出，或指向了主检出内的另一个 worktree。消息会说明该命令 `runs git outside it`。

**解决方法：**

* **会在主检出中运行或将 git 指向主检出的命令**：无需操作。消息会告诉 Claude 如何继续
* 如果消息包含 `verify`、`verified`、`computed at runtime` 或 `hands text naming git to a shell`，请将 Claude Code [更新](https://code.claude.com/docs/zh-CN/setup.md#update-claude-code)到 v2.1.345 或更高版本。在 v2.1.345 之前，当 Claude Code 无法从命令文本判断 git 会在何处运行时，也会拒绝该命令
* 如果确实要对主检出进行操作，请在会话之外的终端中自行运行该命令

### This session has no saved transcript

您连接到了一个通过 `←` 或 `/background` [移至后台](https://code.claude.com/docs/zh-CN/agent-view.md#from-inside-a-session)、且在运行自己的任何一个轮次之前就已停止的会话。Claude Code 找不到您将其移出时所在的对话，因此该会话没有可恢复的内容。消息以该会话的 `claude respawn` 命令结尾：

```text theme={null}
This session has no saved transcript — it was stopped before its first response finished. If it was backgrounded from another conversation, that one is still intact; `claude respawn <id>` starts this one fresh.
```

**解决方法：**

* 要重新启动已停止的会话，请使用消息中的 ID 运行 `claude respawn <id>`，或在 agent view 中该会话的行上按两次 `Enter`
* 如果该会话确实完成了回复，但您在 v2.1.214 之前的版本上仍看到此拒绝，则可能是 `~/.claude/projects` 中某个不可读的文件夹导致会话记录扫描遗漏了已保存的对话；请更新到 v2.1.214 或更高版本，这些版本在扫描期间会容忍不可读的文件夹

### This session is running in another terminal

您在 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)中打开了一个已停止会话的行，而其已保存的对话已在本机另一个正在运行的 Claude Code 进程中打开，因此 Claude Code 拒绝启动第二个会写入同一会话记录的进程。您看到哪条消息取决于[占用该对话的是什么](https://code.claude.com/docs/zh-CN/agent-view.md#opening-a-session-says-the-conversation-is-already-open)：

```text theme={null}
Can't open — this session is running in another terminal
This conversation is already open in another running Claude session — use that one, or close it and try again
```

* **`this session is running in`**：打开该对话的是后台会话以外的进程，例如 `claude -p` 运行，或者您恢复了该对话的终端。该行还会显示 `Open in a terminal`。
* **`already open in another running Claude session`**：占用它的是另一个[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#the-supervisor-process)。

**解决方法：**

* 对于 `this session is running in`：在对话正在运行的地方继续。要从 agent view 打开该会话，请退出打开该对话的进程或等待其结束，然后重试。
* 对于 `already open in another running Claude session`：使用那个会话，或者将其停止后重试

在 v2.1.248 之前，只存在 `already open in another running Claude session` 这一种拒绝：在终端中恢复的对话不会被视为已打开，打开该行会启动第二个写入同一对话的 Claude Code 进程。

### This session's saved conversation is no longer on disk

您打开了一个在后台服务关闭期间结束的[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)，而此后[会话记录清理](https://code.claude.com/docs/zh-CN/settings-reference.md#cleanupperioddays)已删除了其保存的对话，例如在机器关机数周之后。打开此类行通常会[恢复其已保存的对话](https://code.claude.com/docs/zh-CN/agent-view.md#sessions-show-as-failed-after-shutdown)。由于没有任何可恢复的内容，Claude Code 会拒绝，而不是在未经询问的情况下重新运行该会话的原始提示词：

```text theme={null}
This session's saved conversation is no longer on disk (it ended while the background service was off, and old transcripts are cleaned up), so there is nothing to resume. `claude rm 7c5dcf5d` removes the row; `claude respawn 7c5dcf5d` runs its original prompt again instead.
```

`claude attach <id>` 会打印这段文本。在 agent view 中，页脚较短，并以 `ctrl+x removes the row` 结尾。

**解决方法：**

* 运行 `claude rm <id>` 删除该行。当适用某种[保留情形](https://code.claude.com/docs/zh-CN/agent-view.md#what-deleting-a-session-removes)时，`claude rm` 会改为保留该行和 worktree，并指明原因
* 要将该会话的原始提示词作为全新对话再次运行，请运行 `claude respawn <id>`

在 v2.1.248 之前，打开此类行会重新运行该会话的原始提示词而不是拒绝，从而把一个几周前的任务重新拉回前台。

### Worktree has commits that are not pushed anywhere

您尝试删除一个[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#what-deleting-a-session-removes)，而其 worktree 中包含 Claude Code 无法确认已保存在别处的提交。`claude rm` 会说明如何继续：

```text theme={null}
kept 7c5dcf5d — its worktree is still at “/home/you/project/.claude/worktrees/fix-login”
  2 unpushed commits on “claude/fix-login”: a1b2c3d “Fix login flow” and 1 more. They exist on no remote, so deleting the worktree would lose them.
  push them and run 'claude rm 7c5dcf5d' again, or discard the worktree and its commits: claude rm 7c5dcf5d --discard-unpushed a1b2c3d000000000000000000000000000000000@0123456789abcdef0123456789abcdef
```

当 Claude Code 无法汇总这些提交时，详情行会改为显示 `The worktree has unpushed commits`。在 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)中，该会话的行会显示 `not removed` 以及相同的原因。

**解决方法：**

* 要保留这些提交，请推送它们。推送使它们出现在某个远程跟踪分支（例如 `origin/claude/fix-login`）上之后，再次尝试删除该会话。
* 如果消息提供了丢弃这些提交的选项，请先确认您不再需要该 worktree、这些提交以及任何未提交的更改。然后执行消息给出的操作：在 agent view 中该会话的行上按两次 `Ctrl+X`，或运行 `claude rm` 打印的 `claude rm <id> --discard-unpushed <commit>@<worktree-id>` 命令。如果 Claude Code 再次拒绝，请按照新消息操作。
* 当消息说明该 worktree 还被另一个已结束的会话记录时，再次删除不会丢弃它：请推送这些提交，然后再次尝试删除该会话

在 v2.1.268 之前，`claude rm` 会将提交摘要放在 `kept` 行本身。当 `claude rm` 无法汇总提交时，`kept` 行会以 `worktree has commits that are not pushed anywhere` 代替摘要。

在 v2.1.260 之前，该消息不会指明分支或提交，也没有丢弃途径。您仍然可以删除该会话，这会丢失未提交的更改，但保留分支和提交。请使用拒绝消息中打印的路径运行 `git worktree remove --force --force <path>`，然后运行 `claude rm <id>`。对于已锁定的 worktree，Git 需要两次 `--force`。

### Terminal host process died

每个[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)的终端都运行在后台服务下的一个宿主进程中，而该进程在服务仍持有其连接时终止了，因此无法访问该会话。

在 Linux 和 WSL 上，后台服务每隔几秒检查一次每个宿主进程，当进程已退出但其与服务的连接从未关闭时，会将该会话标记为失败，并在 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md#read-session-state) 中该会话的行上显示原因：

```text theme={null}
terminal host process died — press Enter to restart
```

在 shell 中，`claude attach <id>` 会重新启动已因宿主终止而被标记为失败的会话，否则会打印原因并退出：

```text theme={null}
Couldn't attach to <id> — This session's terminal host process died (the conversation is saved) — run `claude attach <id>` again to restart it on a fresh host.
```

无论哪种情况，对话都已保存。

运行 [shell 命令](https://code.claude.com/docs/zh-CN/agent-view.md#run-a-shell-command)的行则会显示 `terminal host process died — its output is gone; the command was not run again`，而 `claude attach` 会打印 `This command's terminal host process died — its output is gone and the command was not run again`。Claude Code 从不会替您重新运行该命令。

**解决方法：**

* 在 agent view 中，在失败的行上按 `Enter`；会话会在一个新的宿主进程上重新启动，对话随之恢复
* 在 shell 中，再次运行 `claude attach <id>`。Claude Code 会打印 `Session <id>'s terminal host died — restarting it on a fresh one…` 并重新打开该会话
* 无法以这种方式重新启动 shell 命令行；请再次分派该命令以重新运行它

在 v2.1.247 之前，已终止的宿主进程可能会通过后台服务运行的所有存活检查，因此打开该会话时会无限期显示 `opening… · esc to cancel`，而 `claude attach <id>` 会一直等待而不报告错误。

### Session isn't responding

您打开了一个[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)，后台服务接受了打开请求，但大约十秒内都没有输出到达，因此 Claude Code 判定负责转发该会话终端的进程无法传递输出，并结束此次尝试而不是继续等待。

在 agent view 中，Claude Code 会在页脚中提供重新启动选项：

```text theme={null}
Press enter again to restart this session — it isn't responding (its conversation is saved and resumes).
```

在 shell 中，`claude attach <id>` 会打印原因并退出：

```text theme={null}
Couldn't attach to <id> — Session isn't responding — `claude stop <id>`, then `claude attach <id>` restarts it (the conversation is saved).
```

Claude Code 从不会替您重新启动运行 [shell 命令](https://code.claude.com/docs/zh-CN/agent-view.md#run-a-shell-command)的行，因为重新启动会再次运行该命令。

**解决方法：**

* 在 agent view 中，再次在同一行上按 `Enter`。Claude Code 会停止无响应的进程并重新启动会话，对话随之恢复。没有第二次按键，任何内容都不会被停止
* 在 shell 中，运行 `claude stop <id>`，然后运行 `claude attach <id>`
* 对于 shell 命令行，在 agent view 中按 `Ctrl+X` 或运行 `claude stop <id>` 将其停止；再次分派该命令以重新运行它

### Session was stopped while the respawn was in flight

您打开了一个进程未在运行的[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)，而在 Claude Code 重新启动它的过程中，另一个 Claude Code 进程停止了它，例如在另一个终端中运行的 `claude stop`。Claude Code 会让该会话保持停止状态：

```text theme={null}
Session <id> was stopped while the respawn was in flight
```

打开一个刚分派、其进程仍在启动中的会话时，会改为等待该进程。在 v2.1.246 之前，在那个时刻打开它可能会将其停止并显示此消息。

**解决方法：**

* 如果不是您停止的该会话，请在 agent view 中再次打开其行，或运行 `claude respawn <id>` 来重新启动它
* 如果是您自己停止的，则无需再做任何操作：该会话会保持停止状态

### Session agent no longer available

您恢复了一个正在运行[自定义 Agent](https://code.claude.com/docs/zh-CN/sub-agents.md#invoke-subagents-explicitly)（通过 `--agent` 或 `agent` 设置启动）的会话，而 Claude Code 找不到该名称的 Agent。它会先搜索该会话的原始目录（前提是您已[信任该工作区](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)），然后搜索您从中恢复的目录。该会话仍会恢复，但使用默认工具，因此该 Agent 的工具限制不再适用：

```text theme={null}
This session was running agent 'code-reviewer', which is no longer available (no agent by that name in /home/you/project). Continuing with the default tools and system prompt — the agent's tool restrictions no longer apply. To restore it, re-create the agent, or resume with an explicit --agent <name>.
```

该警告只会列出 Claude Code 搜索过的目录。使用 `--input-format stream-json` 的会话不会显示它，因为 Agent SDK 在启动后才提供 Agent。

Claude Code 不会将回退结果保存到会话中，因此在您采取行动之前，每次恢复时都会重复显示该警告。内置的 `claude` Agent 不会触发该警告，因为回退到默认工具集对它来说没有任何变化。在 v2.1.216 之前，Claude Code 会静默地以默认 Agent 继续，并且查找只覆盖您从中恢复的目录，因此从其他目录进行任何恢复时都会丢失项目范围的 Agent。

**解决方法：**

* 在该会话的项目中的 `.claude/agents/<name>.md` 重新创建 Agent 文件，或者对于个人 Agent，在 `~/.claude/agents/<name>.md` 重新创建，然后再次恢复
* 或者使用 `--agent <name>` 恢复，指定一个确实存在的 Agent，以该 Agent 的身份运行会话
* 如果该 Agent 属于项目范围，而您尚未信任该会话的原始目录，请在那里运行一次 Claude Code，接受信任对话框，然后再次恢复

### This session restarted after its next /loop wakeup was due

[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中一个[自定节奏的 `/loop`](https://code.claude.com/docs/zh-CN/scheduled-tasks#let-claude-choose-the-interval) 已停止。该会话的进程在循环等待下一次唤醒时结束了，而那次唤醒在该会话的[下一个进程](https://code.claude.com/docs/zh-CN/agent-view.md#the-supervisor-process)启动之前就已到期。错过的唤醒不会延后触发。通知会说明会话重新启动时该唤醒已逾期多久：

```text theme={null}
This session restarted 12m after its next /loop wakeup was due, so that wakeup will not fire. The loop stays stopped until Claude schedules it again: reply to continue it.
```

在 v2.1.295 之前，在这种情况下循环会停止，且不会显示通知。

**解决方法：**

* 要继续循环，请[回复该会话](https://code.claude.com/docs/zh-CN/agent-view.md#peek-and-reply)并说明这一点，例如 `keep the loop running`。Claude 会连同您的回复一起阅读该通知，并可以安排下一次唤醒
* 如果您不再需要该循环，则无需操作。它已经停止了

### No LLM gateway: a gateway set in your shell isn't passed to a session opened from another folder

显示此消息的[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)没有使用您的 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)：它没有获得网关的地址，因此其请求会失败。该消息会出现在对话中 Claude 回复的位置，并填入您会话的 ID 和文件夹：

```text wrap theme={null}
No LLM gateway: a gateway set in your shell isn't passed to a session opened from another folder. To fix, run `claude respawn abc12345` from ~/project in another terminal where your gateway is set, or set ANTHROPIC_BASE_URL and its API key or token in a settings file's env block.
```

当您连接到该会话时，其提示符下方的通知会显示简短形式 `No LLM gateway: opened from another folder · respawn from ~/project`。

您在 `ANTHROPIC_BASE_URL` 设置为您的网关时，从消息所指文件夹以外的文件夹分派、唤醒或重新启动了该会话。关于 shell 中导出的网关确实会传递到后台会话的情形，请参阅 [LLM 网关](https://code.claude.com/docs/zh-CN/agent-view.md#llm-gateway)。

**解决方法：**

* **您在一个其设置中设定了网关的项目中使用了 agent view**：将 `ANTHROPIC_BASE_URL` 及其 API 密钥或令牌放入[设置文件的 `env` 块](https://code.claude.com/docs/zh-CN/llm-gateway-connect#set-in-a-settings-file)中。使用 `~/.claude/settings.json`，或该会话自身项目中的 `.claude/settings.local.json`，重新启动的会话会读取这两者。然后在 shell 中从任意文件夹运行 `claude respawn <id>`。
* **您在终端中导出了网关**：在已导出网关变量的终端中，`cd` 到消息所指的文件夹，并运行消息中的 `claude respawn <id>` 命令。该会话会从其已保存的对话重新启动。
  * 只有当[监督进程](https://code.claude.com/docs/zh-CN/agent-view.md#the-supervisor-process)本身是从导出了相同网关的 shell 启动时，网关才会传递到该会话。如果监督进程不是这样启动的，请按照[分派失败，显示 `Could not resolve authentication method`](https://code.claude.com/docs/zh-CN/agent-view#dispatch-fails-with-could-not-resolve-authentication-method) 中的说明，从该终端重新启动它，然后再次运行 respawn 命令。

在 v2.1.302 之前，处于这种情况的后台会话会改为显示登录错误，例如 [`Not logged in · Please run /login`](#not-logged-in)，且不会指明文件夹。

### CLAUDE\_CODE\_PROCESS\_WRAPPER 启动器错误

已设置 [`CLAUDE_CODE_PROCESS_WRAPPER`](https://code.claude.com/docs/zh-CN/corporate-launcher)，但其值无法使用，因此 Claude Code 拒绝启动受影响的进程，而不是在没有启动器的情况下运行它。配置问题会以一条以该变量名开头并说明原因的消息报告，例如：

```text theme={null}
CLAUDE_CODE_PROCESS_WRAPPER: launcher `/opt/corp/launcher` is not an executable regular file
```

如果启动器启动后退出，却没有将自身替换为 Claude Code，则它正在启动的会话会失败，agent view 中该会话的行会报告启动器 `must exec, not daemonize`，后面跟着启动器打印的所有内容。因启动器而无法启动或无法连接后台服务的会话，会在 `Couldn't reach the background service (...)` 中将启动器问题作为原因报告。

**解决方法：**

* 将该变量设置为一个以调用 `exec "$@"` 结束的可执行文件的绝对路径。有关完整约定，请参阅[启动器约定](https://code.claude.com/docs/zh-CN/corporate-launcher.md#the-launcher-contract)
* 检查 `/status`，它会在其 Self-exec 条目中显示解析后的启动命令，并在正在运行的后台服务与之不匹配时发出警告；或者在 shell 中运行 `claude daemon status`
* 在[设置](https://code.claude.com/docs/zh-CN/corporate-launcher.md#set-up-the-launcher)的 `env` 块中修正该值后，使用 `claude daemon stop --any` 重新启动后台服务，以便下一次分派启动一个经过包装的服务

### 启动后台会话时出现 EUNKNOWN

Windows 拒绝启动某个程序，并返回了一个没有标准名称的错误码，因此该失败显示为 `EUNKNOWN`。常见的诱因是软件限制策略（例如组策略或 AppLocker）阻止了正在启动的程序。当您使用 `/background` 或 `claude --bg` 启动[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)时会出现该错误：

```text theme={null}
Couldn't reach the background service (spawn background service: EUNKNOWN: unknown error, uv_spawn) — run 'claude daemon status'
```

在某些账户上，该消息会用 `daemon` 代替 `background service`。

在 npm 安装中，如果 `EUNKNOWN` 出现在 `npm install -g @anthropic-ai/claude-code` 正在替换二进制文件期间，其原因与[重新安装期间的 `EACCES`](#eacces-when-starting-a-background-session) 相同，待安装完成后重试即可消除。

Claude Code 通过 PowerShell 启动后台服务，以便在关闭终端后服务仍能继续运行：如果已安装 PowerShell 7，则使用 PowerShell 7，否则使用 Windows PowerShell 5.1。当两种 PowerShell 都无法运行时，Claude Code 会改为直接启动服务，因此仅阻止 PowerShell 的策略不会导致此错误。

在 v2.1.212 之前，Claude Code 只使用 Windows PowerShell 5.1 来启动服务，因此任何组策略阻止了 PowerShell 5.1 的机器都会失败并显示 `Couldn't start the session — EUNKNOWN: unknown error, uv_spawn`，即使已安装 PowerShell 7 也是如此。

**解决方法：**

* 如果消息显示 `Couldn't start the session`，请升级到 v2.1.212 或更高版本。在更早的版本上，您也可以先在单独的终端中运行 `claude daemon run`，然后再次启动后台会话。该命令会在终端前台运行后台服务，因此服务只在该终端保持打开期间持续运行。
* 如果当时有 npm 安装正在替换二进制文件，请等待其完成，然后再次启动后台会话
* 如果在 v2.1.212 或更高版本上、没有 npm 安装正在运行时出现该错误，请向您的 Windows 管理员确认是否有限制策略阻止了 Claude Code 可执行文件
* 如果关闭终端时后台服务随之停止，说明 Claude Code 是在不使用 PowerShell 的情况下启动它的。请安装 PowerShell 7，或请管理员解除对 PowerShell 的阻止，以便服务能够在终端关闭后继续运行。

### 启动后台会话时出现 EACCES

Claude Code 无法运行自身的二进制文件来启动承载后台会话的[后台服务](https://code.claude.com/docs/zh-CN/agent-view.md#the-supervisor-process)。在 npm 安装中，这通常意味着 `npm install -g @anthropic-ai/claude-code` 当时正在替换该二进制文件，无论是您运行的还是[自动更新程序](https://code.claude.com/docs/zh-CN/setup.md#auto-updates)运行的。当您从 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)打开会话时会出现该错误：

```text theme={null}
Couldn't start the background service: spawn background service: EACCES: permission denied, posix_spawn '/usr/local/lib/node_modules/@anthropic-ai/claude-code/bin/claude'
```

当您使用 `/background` 或 `claude --bg` 启动会话时，相同的原因会出现在 `Couldn't reach the background service (...)` 中。在同一重新安装窗口期间，错误也可能显示其他错误码，例如 `ENOENT` 或 `ENOEXEC`，在 Windows 上则可能是 `EUNKNOWN` 或 `EPERM`；重试后仍持续出现的 `EUNKNOWN` 有[不同的原因](#eunknown-when-starting-a-background-session)。

在 npm 安装中，Claude Code 会等待重新安装完成并自行重试：最多等待十秒；若机器上明显仍有 Claude Code 的 npm 安装在运行，则最多等待两分钟，这涵盖了另一个 Claude Code 进程正在下载更新的情形。当安装时间超过该等待时长时，失败消息会指明更新，而不只是显示错误码：

```text theme={null}
Claude Code is being updated by npm on this machine (still not runnable after 2 min, EACCES) — try again when the update finishes
```

在 v2.1.257 之前，等待在任何情况下都会在十秒时停止，因此在另一个 Claude Code 进程仍在下载更新时会出现此错误。在 v2.1.246 之前，Claude Code 会立即失败，不会等待。

**解决方法：**

* 等待几秒钟，然后再次打开会话或分派。当消息说明 Claude Code 正在更新时，请在更新完成后重试。
* 如果在没有 npm 安装运行时错误仍然存在，则说明您的用户无法运行已安装的二进制文件。请检查该文件及其所在目录的权限，或重新安装 Claude Code。

### Background service exited before it became reachable

Claude Code 作为[后台服务](https://code.claude.com/docs/zh-CN/agent-view.md#the-supervisor-process)启动的进程在接受连接之前就退出了，因此 Claude Code 无法打开您的会话。如果服务在退出前打印了错误，括号中的原因会给出退出码或信号以及服务打印的第一行，该行会指明导致其停止的原因：

```text theme={null}
Couldn't reach the background service (background service exited before it became reachable (exit code N): <the service's first error line>) — run 'claude daemon status'
```

当您从 [Agent 视图](https://code.claude.com/docs/zh-CN/agent-view.md)打开会话时，相同的原因会跟在 `Couldn't start the background service` 之后。如果服务在退出前没有打印任何内容，消息会改为显示 `nothing on stderr`。

Claude Code 会连同服务的错误行一起报告失败。在 v2.1.246 之前，失败只会在等待 45 秒后才显示为 `background service did not become reachable within 45s`，且不包含服务的错误行。

有两种引用的原因具有已知成因：

* `Error: claude native binary not installed.`：当时有 npm 安装正在替换 Claude Code 二进制文件，因此服务运行的是 npm 的占位程序。请在安装完成后重试；如果在没有安装运行时该行仍然出现，请[完成 npm 安装](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#native-binary-not-found-after-npm-install)。在 v2.1.257 之前，macOS 上的 npm 自更新会在安装窗口期间的每次启动时都产生此失败。
* 在 Windows 上每次启动都出现退出码为 1 的 `nothing on stderr`：`daemon.lock` 指向一个 Claude Code 既无法发送信号、也无法证明已不存在的进程，因此每个新服务都会认定另一个服务持有该锁并退出。如果 Claude Code 能够证明锁的写入者已不存在，则会自行替换该锁，不会产生此失败。当每次启动都重复出现该失败时，请删除 `~/.claude/daemon.lock`，然后再次打开会话或分派。在 v2.1.257 之前，这样的锁会阻止每次启动，直到您删除该文件。

**解决方法：**

* 如果消息引用了某一行，请修复其所指的问题，然后再次打开会话或分派。下一次尝试会再次启动该服务
* 运行 `claude daemon status` 检查当前是否有服务正在运行

### 启动后台会话时工作目录已不存在

您启动[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)所在的目录在会话启动期间被删除了。Claude Code 不会启动该会话，消息会指明缺失的目录：

```text theme={null}
Couldn't start a background session (working directory no longer exists or is not accessible: /tmp/demo)
```

在 v2.1.257 之前，该会话看起来会启动，然后在 agent view 中显示为一个带有相同原因的失败行。

在 v2.1.281 之前，当目录在您启动会话之前就已不存在时，也会出现此消息。这种情况现在会报告 [`could not be resolved on disk`](#workspace-not-trusted-when-dispatching-a-background-session)。

**解决方法：**

* 重新创建消息所指的目录，或从一个存在的目录进行分派，然后重试

### This forked session could not be started

您从 claude.ai [分叉了一个 Remote Control 会话](https://code.claude.com/docs/zh-CN/remote-control.md#fork-a-session-from-your-browser)，而 Claude Code 无法完成启动在您机器上运行该分叉的[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)。此通知会出现在分叉会话的会话记录中：

```text theme={null}
This forked session could not be started. Fork the conversation again to retry.
```

您分叉的原会话会继续运行。

**解决方法：**

* 返回您分叉的那个会话，待该会话空闲后再次分叉

### 分派后台会话时工作区不受信任

您在一个尚未[信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)的目录中启动或重新启动了[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)，而工作区信任对话框无法出现来询问您。Claude Code 不会启动该会话：

```text theme={null}
Workspace not trusted. Run `claude` in /path/to/project once and accept the trust prompt, then retry.
```

如果在会话自身目录中的终端里运行同一命令，则会改为显示信任对话框，并在您接受后启动会话。此消息出现在无法显示对话框的场合，例如在脚本中，或者当您从会话自身目录以外的目录重新启动会话时。

有两种变体指明了不同的原因：

* **`The home directory is trusted one session at a time`**：会话的目录是您的主目录。Claude Code 从不保存对主目录的信任，因此在之前的会话中于该目录接受过对话框并不算数。
* **`<path> could not be resolved on disk`**：Claude Code 在磁盘上找不到该会话的目录。

在 v2.1.286 之前，在 Windows 上，如果某个您已信任的目录的信任记录以不同的字母大小写保存了路径，也可能出现此消息。请更新到 v2.1.286 或更高版本。

**解决方法：**

* 在消息所指的目录中运行 `claude` 并接受信任对话框，然后再次运行该命令
* 对于主目录消息，请在位于主目录的终端中运行该命令，以便对话框能够出现，或者改为从项目目录启动会话
* 对于 `could not be resolved on disk` 消息，请重新创建该目录，或从一个存在的目录启动新会话

## 包装器和 IDE 错误

这些错误来自启动 Claude Code 的程序，例如 IDE 扩展或 [Agent SDK](https://code.claude.com/docs/zh-CN/agent-sdk/overview.md) 应用程序，而不是来自 Claude Code 本身。

### Subprocess initialization did not complete within 60000ms

此错误表示由 [VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)或 Agent SDK 应用程序启动的 Claude Code 进程未能及时报告其已就绪。扩展或应用程序随后将其停止。

在 VS Code 对话中，该错误以 `Claude Code didn’t finish starting in time` 开头，例如：

```text theme={null}
Claude Code didn’t finish starting in time. The logs show how far it got. Slow plugins, MCP servers, hooks, disks, or network can cause this.
```

在扩展的输出日志中、其登录界面上以及 Agent SDK 应用程序中，该错误的措辞有所不同。它以 `Subprocess initialization did not complete within` 和时间限制开头，然后给出 Claude Code 报告的内容，例如：

```text theme={null}
Subprocess initialization did not complete within 60000ms. Claude Code did not answer the initialize request and reported no SessionStart or Setup hook running. Slow plugins, MCP servers, hooks that Claude Code does not report, disks or network can each cause this.
```

**应该怎么做：**

* 要在 VS Code 中重试，请发送一条消息。如果错误是在您登录时出现的，请改为再次选择登录方式。
* 要查看 Claude Code 进行到了哪一步，请点击对话错误下方的 **Show logs**，或从命令面板运行 **Claude Code: Show Logs**。[报告问题](https://github.com/anthropics/claude-code/issues)时，请附上 `Subprocess initialization` 行前后的条目。
* 要检查您的网络，请参阅[网络配置](https://code.claude.com/docs/zh-CN/network-config.md)。如果消息提示您检查登录或身份验证，请参阅[登录和身份验证](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#login-and-authentication)。
* 如果消息指出 [SessionStart](https://code.claude.com/docs/zh-CN/hooks.md#sessionstart) 或 [Setup](https://code.claude.com/docs/zh-CN/hooks.md#setup) hook 尚未完成，请[检查您的 hook 运行了多长时间](https://code.claude.com/docs/zh-CN/hooks.md#debug-hooks)。请让运行缓慢的 hook 更快完成、降低非异步 hook 的 [`timeout`](https://code.claude.com/docs/zh-CN/hooks#common-fields) 字段，或[移除该 hook](https://code.claude.com/docs/zh-CN/hooks.md#disable-or-remove-hooks)。
* 如果您的 Agent SDK 应用程序调用了 [`startup()`](https://code.claude.com/docs/zh-CN/agent-sdk/typescript#startup)，请将 `initializeTimeoutMs` 设置得足以覆盖整个启动过程，或者不设置它，这样最多 10 分钟的已报告 hook 时间不会计入。

在 VS Code 扩展 v2.1.304 至 v2.1.335 中，对话中的错误以 `Claude Code did not finish starting` 开头。在 VS Code 扩展 v2.1.334 之前，请点击对话错误下方的 **View output logs** 以打开日志。

在 VS Code 扩展 v2.1.304 和 TypeScript Agent SDK v0.3.304 之前，所有 hook 时间都计入限制。使用默认限制时，消息包含 `Subprocess initialization did not complete within 60000ms — check authentication and network connectivity`。如果您看到该措辞，请更新扩展或 SDK。

### Claude Code process exited with code N

底层 `claude` 进程以非零代码退出。仅凭退出代码无法说明失败的原因：真正的错误在于进程自身的输出，包装器会在捕获时附加该输出，否则将其保留在日志中。

```text theme={null}
Error: Claude Code process exited with code 1
```

在 Windows 上，本机构建可能在轮次完成后立即以代码 `4294967295` 退出。当该退出发生在轮次边界处，没有等待的消息且没有后台任务运行时，[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)会静默关闭会话而不显示此错误。您的下一条消息将恢复对话。

在 v2.1.273 之前，扩展在每个轮次边界处显示该退出的错误，即使没有任何内容丢失。

**应该怎么做：**

* 在 VS Code 中，点击错误显示的 **Show logs** 链接以查看底层故障。在 VS Code 扩展 v2.1.334 之前，该链接的标签为 **View output logs**。
* 在 Agent SDK 应用程序中，在消息循环周围捕获错误。[CLI 进程退出](https://code.claude.com/docs/zh-CN/agent-sdk/troubleshooting.md#cli-process-exit)下的条目涵盖了您的代码在每种 SDK 语言中接收的内容。
* 在终端中的同一项目中运行 `claude`。故障通常会在那里重现，并显示其真实错误消息，您可以在此页面上查找。
* 在终端中运行 `claude doctor` 以检查安装和配置

### Could not locate the Claude CLI on PATH

当您在集成终端中打开 Claude Code、终端的 shell 是 PowerShell 且扩展无法在 PATH 上找到已安装的 `claude` 可执行文件时，[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)在 Windows 上显示此错误。扩展拒绝启动 Claude Code，直到它在 PATH 上找到已安装的 `claude`。

```text theme={null}
Could not locate the Claude CLI on PATH. You can install it or add it to your system PATH (not only your PowerShell profile), then restart your editor.
```

**应该怎么做：**

* 在 VS Code 外打开新的 PowerShell 窗口并运行 `where.exe claude`。如果它没有打印路径，则 CLI 不在您的 PATH 上：按照[验证您的 PATH](https://code.claude.com/docs/zh-CN/troubleshoot-install.md#verify-your-path)添加其安装目录。如果它打印了路径，该条目来自您的 PowerShell 配置文件或 VS Code 尚未获取的 PATH 更改；接下来的两个步骤涵盖这些情况。
* 将 PATH 条目设置为用户或系统环境变量，而不是在您的 PowerShell 配置文件中。扩展不运行您的配置文件，因此仅存在于那里的 PATH 编辑永远无法到达它。
* 更改 PATH 后重启 VS Code。扩展检查 VS Code 在启动时捕获的 PATH，因此 PATH 更改仅在重启后生效。

### The Claude Code program for this computer could not be found

[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)查找其内置捆绑的 Claude Code 副本，但没有找到为您的计算机构建的版本。该消息会指明您的计算机所需的构建版本：

```text theme={null}
The Claude Code program for this computer, the Linux (linux-x64) build, could not be found.
```

在对话中，同一错误可能显示为：

```text theme={null}
Claude Code couldn’t start. The program for this computer, the Linux (linux-x64) build, couldn’t be found. Try reinstalling the extension.
```

**应该怎么做：**

* 如果消息说明了扩展包含的是哪个构建版本，则说明您安装的是适用于其他平台的扩展包：请安装为消息中指明的构建版本制作的扩展包
* 如果消息没有说明扩展包含的是哪个构建版本，请从编辑器的扩展视图中重新安装 Claude Code 扩展
* 或者，无论哪种情况，都可以将 [`claudeCode.claudeProcessWrapper`](https://code.claude.com/docs/zh-CN/vs-code-settings#extension-settings) 设置为单独安装的 `claude` 二进制文件

在 v2.1.290 之前，此错误显示为 `Unsupported platform: <platform>-<arch>. No compatible Claude Code binary found.`

### The connection to Claude Code ended

[VS Code 扩展](https://code.claude.com/docs/zh-CN/vs-code.md)将您的消息发送到 `claude` 进程，连接在进程确认或完成之前无错误地结束。扩展无法判断消息是否已处理，因此它要求您再次发送：

```text theme={null}
The connection to Claude Code ended. Your message may not have been processed. Send it again.
```

**应该怎么做：**

* 再次发送消息。下一条消息启动一个新的 `claude` 进程，该进程恢复对话。
* 如果重复发生，在同一项目的终端中运行 `claude`。持续结束进程的故障通常会在那里重现，并显示其真实错误消息。

在 v2.1.336 之前，该消息显示为 `The connection to Claude Code ended before this message completed — it may not have been processed, so please send it again.`

### Code 选项卡中的 `Sign in again to continue`

当 Code 选项卡中的本地、WSL 或 SSH 会话需要新的已保存登录，而您最近没有登录过时，[Claude Desktop 应用](https://code.claude.com/docs/zh-CN/desktop.md)会显示以下卡片：

```text theme={null}
Sign in again to continue
```

对于这些会话，无论是否使用单点登录（SSO），每台计算机上的每个账户和组织大约每月最多被要求登录一次属于常规情况。

**应该怎么做：**

* 点击卡片上的 **Sign in again**，然后登录
* 如果 Code 标签页顶部的横幅以 `Sign in again to use Claude Code` 开头，请点击横幅上的 **Sign in again**
* 如果在同一台计算机上使用相同的账户和组织，您在三周内再次被要求为这些会话登录，请[检查您的 Claude Desktop 版本](https://code.claude.com/docs/zh-CN/desktop.md#check-your-version)。如果版本早于 v5.11492.0，请更新：
  * **macOS**：选择 **Claude > Check for Updates…**
  * **Windows**：选择 **Help > Check for Updates…**；或者，如果您是从 Microsoft Store 安装的应用，请通过 Microsoft Store 更新
  * **Linux**：[通过 apt 更新](https://code.claude.com/docs/zh-CN/desktop-linux.md#update)
  * **托管更新**：如果您的组织[关闭了自动更新](https://code.claude.com/docs/zh-CN/desktop.md#device-management-policies)，请向管理员索取 v5.11492.0 或更高版本
* 如果在 v5.11492.0 或更高版本上仍然出现这种情况，请[联系支持](https://code.claude.com/docs/zh-CN/desktop.md#still-stuck)

如果您的消息以 `Authentication required` 开头，请改为参阅 [Not logged in](#not-logged-in)。

如果您在 Remote Control 会话中看到该卡片，请参阅[受信任设备](https://code.claude.com/docs/zh-CN/remote-control.md#trusted-devices)，该功能可能会要求更近期的登录。

在 Claude Desktop v5.11492.0 之前，当公司代理或网关以 JSON 错误响应其后台续期时，Code 标签页可能会丢失其已保存的登录。

## Rewind 警告和错误

这些消息来自 [`/rewind`](https://code.claude.com/docs/zh-CN/checkpointing) 代码恢复。`Restored the code, but skipped N files` 是一个警告，表示 Claude Code 跳过了某些路径。`No files were restored` 是一个错误，表示它没有恢复任何内容。

### Restored the code, but skipped files

一个 `/rewind` 代码恢复跳过了一个或多个跟踪的路径，而不是通过它们进行写入或删除。Claude Code 在以下情况下会跳过一个路径：

* 它是或变成了符号链接、硬链接或其他非常规文件
* 自检查点以来其目录已更改
* 其备份无法安全读取

跳过的路径保持其当前内容。在 v2.1.216 之前，`/rewind` 通过跟踪路径上的链接进行写入和删除，并且不报告部分恢复。

```text theme={null}
Restored the code, but skipped 2 files: the tracked path is (or became) a link or other non-regular file, its directory changed since the checkpoint, or its backup could not be safely read. Skipped files were left untouched — run with --debug for the paths.
```

**应该怎么做：**

* 确定哪些文件被跳过，以便您可以使用下面的步骤处理每个文件。该消息仅给出计数；`~/.claude/debug/<session-id>.txt` 中的调试日志在恢复运行时列出每个跳过的路径，因此在下次恢复之前使用 `/debug` 打开调试日志。在 macOS 或 Linux 上，您可以直接找到链接：`find . -type l` 用于符号链接，`find . -type f -links +1` 用于硬链接文件。
* 如果跳过的文件是您有意创建的链接，例如由点文件管理器管理的配置文件或由 pnpm 等工具硬链接的文件，rewind 保持其内容不变。要撤销会话对其所做的更改，请要求 Claude 反转编辑或自己编辑文件
* 如果您没有创建该链接，请在信任其内容之前检查该路径

### No files were restored

当 [`/rewind`](https://code.claude.com/docs/zh-CN/checkpointing) 代码恢复在至少一个文件上失败且未恢复任何文件时，您会看到此消息。

```text theme={null}
Failed to restore the code:
No files were restored: 1 file failed (backup missing, or the file could not be updated)
```

Claude Code 在[保留期清理](https://code.claude.com/docs/zh-CN/claude-directory.md#cleaned-up-automatically)中删除会话的备份，默认情况下在会话最后一次保存后约 30 天。如果您在之后恢复会话，`/rewind` 仍会列出其检查点，但恢复到其中一个可能会因此错误而失败。如果消息还说 `N paths were skipped for link safety`，请参阅 [Restored the code, but skipped files](#restored-the-code-but-skipped-files) 了解这些路径。

当您分叉会话时，例如使用 [`--fork-session`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 或 [`/branch`](https://code.claude.com/docs/zh-CN/sessions#branch-a-session)，Claude Code 会将原始会话的备份复制到分叉中。当 Claude Code 无法复制备份时，例如因为磁盘已满，该备份在分叉中丢失。恢复到需要它的检查点可能会因此错误而失败。

**应该怎么做：**

* 以另一种方式撤销更改：要求 Claude 反转其编辑，或从版本控制恢复文件。当备份消失时，再次运行 `/rewind` 会以相同方式失败。
* 如果在您选择 **Restore code** 后 Claude Code 无法写入或删除文件，请修复阻止写入的内容，例如文件权限，然后再次运行 `/rewind`。
* 要在将来的会话中保留更长时间的备份，请提高 [`cleanupPeriodDays`](https://code.claude.com/docs/zh-CN/settings-reference#cleanupperioddays)。

在 v2.1.260 之前，Claude Code 无声地跳过备份丢失的文件，恢复似乎成功了。

## 会话保存警告

当 Claude Code 未保存您的会话记录时，它会在输入框下方的持久行上显示这些警告。无论哪种方式，会话都会继续工作；这些警告告诉您该会话稍后可能在 [`--resume`](https://code.claude.com/docs/zh-CN/sessions) 中丢失。

### Transcript writes are failing

Claude Code 在您工作时将记录保存到磁盘，其对[记录文件](https://code.claude.com/docs/zh-CN/sessions.md#where-transcripts-are-stored)的写入失败。该消息会说明原因并显示底层错误代码，例如磁盘已满：

```text theme={null}
Transcript writes are failing (disk full — ENOSPC) · recent messages may not be saved for resume
```

警告在不同的时间点出现，具体取决于错误：

* 对于不会自行清除的条件，在首次失败时出现：磁盘已满、超过磁盘配额、文件系统为只读、路径超过文件系统长度限制，或在 macOS 和 Linux 上出现权限错误
* 对于大多数其他错误，在至少跨越一分钟的重复失败后出现，包括 Windows 上的权限错误

在 v2.1.217 之前，Claude Code 会在没有警告的情况下丢弃失败的写入，稍后 `--resume` 缺少最近的消息是第一个迹象。

**应该怎么做：**

* 修复错误代码指出的条件：对于 `ENOSPC` 释放磁盘空间；对于 `EDQUOT` 提高或清除配额；对于 `EACCES`、`EPERM` 或 `EROFS` 恢复对记录位置的写入访问
* 警告会在下一次成功写入时自动清除
* 在警告显示期间发送的消息稍后恢复会话时可能仍然丢失

### 因为设置了 CLAUDE\_CODE\_SKIP\_PROMPT\_HISTORY 所以记录保存已关闭

此会话启动时设置了 [`CLAUDE_CODE_SKIP_PROMPT_HISTORY`](https://code.claude.com/docs/zh-CN/env-vars)，因此 Claude Code 不会为其写入任何记录或提示历史记录：

```text theme={null}
Transcript saving is off — CLAUDE_CODE_SKIP_PROMPT_HISTORY is set · --resume will not find this session; if unintended, unset it and restart
```

该变量是针对临时脚本会话的有意选择退出，但它也可以通过 shell 配置文件、包装脚本或导出它的父进程到达会话。

**应该怎么做：**

* 如果您有意设置了该变量，无需采取任何操作；该通知确认该会话不会出现在 `--resume`、`--continue` 或向上箭头历史记录中
* 如果您没有，请从启动 `claude` 的 shell 或脚本中删除该变量，然后启动新会话。当前会话中的消息不会被追溯保存。

### 因为继承了 CLAUDE\_CODE\_CHILD\_SESSION 标记所以记录保存已关闭

当您在另一个已关闭保存功能的会话（例如 [`claude -p --no-session-persistence`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 运行）内部启动交互式会话时，您可能会在新会话中看到此通知：

```text theme={null}
Transcript saving is off — inherited CLAUDE_CODE_CHILD_SESSION marker · restart with CLAUDE_CODE_FORCE_SESSION_PERSISTENCE=1 to keep future transcripts
```

**应该怎么做：**

* 要保留此对话的副本，请在会话中输入 [`/export`](https://code.claude.com/docs/zh-CN/commands#all-commands)
* 要保存您的下一个会话，请退出，然后在设置了 [`CLAUDE_CODE_FORCE_SESSION_PERSISTENCE=1`](https://code.claude.com/docs/zh-CN/env-vars) 的情况下从 shell 启动 `claude`

在 v2.1.337 之前，Claude Code 不会保存您在另一个会话内部启动的交互式会话。

## 配置警告

要阅读出现在输入框下方的简短警告（例如 `this model isn't recognized`）的完整文本，如果您的会话中有 [`/notifications`](https://code.claude.com/docs/zh-CN/commands#all-commands) 命令，请运行该命令。如果 `/notifications` 未显示您在之前会话中看到的警告，请运行 `/status` 并查看 **System diagnostics** 部分。

要查找 Claude Code 在交互式会话启动时给出的警告，请先查看启动横幅下方，再查看调试日志：

* **启动横幅下方的行**：部分关于[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)的警告，例如 [`⚠ Deny rule Bsh matches no tool · check for typos`](#matches-no-tool)
* **调试日志**：Claude Code 仅在调试模式下保留此日志。要读取其中的警告，请在 shell 中使用 `claude --debug-file <path>` 启动 Claude Code，然后打开该路径下的文件。

在使用文本输出的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，且不在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中时，请在 stderr 上查找启动警告。

在 v2.1.305 之前，交互式会话中也需要在 stderr 上查找，包括现在显示为横幅下方行的权限规则警告。

### Claude Code exited after an unrecoverable interface error

当 Claude Code 因其终端界面遇到无法恢复的错误而退出时（无论使用哪种渲染器），会打印此消息。仅当错误发生在[全屏](https://code.claude.com/docs/zh-CN/fullscreen.md)渲染器启动期间时，才会出现第二句：

```text theme={null}
Claude Code exited after an unrecoverable interface error (<error>). It happened while the fullscreen renderer was starting, so the next launch will use the classic renderer (CLAUDE_CODE_DISABLE_ALTERNATE_SCREEN=1 forces that any time).
```

**解决方法：**

* 重新启动 Claude Code。要继续之前的对话，请在同一目录中运行 `claude --resume`。
* 如果消息提到全屏渲染器，[全屏渲染](https://code.claude.com/docs/zh-CN/fullscreen.md#fullscreen-renderer-didnt-finish-starting)说明了下次启动时的行为（这取决于您启用全屏的方式），以及如何再次尝试全屏或保留经典渲染器。

在 v2.1.236 之前，Claude Code 在发生此类错误后会直接退出而不打印消息。

### Agent descriptions are over the 15.0k-token limit

此警告及其[简短形式](#configuration-warnings) `agent descriptions are too long` 表示，除内置子代理之外，您的[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md)的描述总和估计超过 15,000 个 token。每个 Agent 计入其名称以及其 `description` frontmatter。Claude Code 仍会加载所有 Agent。

```text theme={null}
Agent descriptions are over the 15.0k-token limit (~16.2k tokens) · ask Claude to trim agent descriptions in .claude/agents/
```

**解决方法：**

* 缩短 Agent 文件中的 `description` frontmatter，或让 Claude 帮您精简。
* 删除不再使用的 Agent 文件。

### Hook needs quotes around a path with a space

对话视图中的此通知表示某个 hook 的脚本未运行，因为其路径包含空格且未加引号。该 hook 是 shell 形式的 [`asyncRewake`](https://code.claude.com/docs/zh-CN/hooks#run-hooks-in-the-background) hook。在其 `command` 中，`python3` 等解释器后面跟着一个未加引号的路径占位符，而解析后的路径包含空格。

通知以 hook 的事件名称开头，并指出脚本名称：

```text theme={null}
Stop hook needs quotes around a path with a space (check.py)
```

**解决方法：**

* 在运行通知所指脚本的 hook 的 `command` 中，用双引号包裹路径。在 JSON 文件中，写作 `"command": "python3 \"${CLAUDE_PLUGIN_ROOT}/hooks/check.py\""`。

### Instruction file not loaded

交互式会话对话视图中的此通知表示某个存在的[记忆文件](https://code.claude.com/docs/zh-CN/memory.md#how-claude-md-files-load)未被加载，原因是存在读取限制。

```text theme={null}
Instruction file not loaded (a Read deny rule covers it):
path: .claude/rules/shared.md
```

括号中说明原因，例如：

* **`a Read deny rule covers it`**：某条 `Read` [拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#read-and-edit)匹配该文件的书面路径或其上链接所指向的位置
* **`it's read from outside your working directories, where reads are blocked`**：在启用 [`permissions.blockReadsOutsideWorkingDirectories`](https://code.claude.com/docs/zh-CN/settings-reference#permissions-blockreadsoutsideworkingdirectories) 时，该文件解析到了[工作目录](https://code.claude.com/docs/zh-CN/settings-reference.md#permissions-blockreadsoutsideworkingdirectories)之外
* **`where it leads couldn't be worked out`**：例如，该文件是一个直接或通过其他链接指回自身的链接

当 Claude 在某个子目录中处理文件、而该子目录自身的记忆文件无法加载时，相同的行会在该轮次中出现在对话里。当被拦截的文件多于列出的行时，最后一行会统计其余数量，例如 `and 3 more instruction files not loaded`。

**解决方法：**

* 如果该限制是有意为之，则无需处理：会话在没有该文件指令的情况下运行。
* 要加载因 `a Read deny rule covers it` 而被拦截的文件，请[删除或收窄该规则](https://code.claude.com/docs/zh-CN/permissions.md#manage-permissions)，然后启动新会话。
* 要加载因 `it's read from outside your working directories, where reads are blocked` 而被拦截的文件，请将该文件或其链接目标移到工作目录内，然后启动新会话。
* 要加载因 `where it leads couldn't be worked out` 而被拦截的文件，请检查该文件是否是指回自身的链接。如果是，请将链接指向一个存在的文件，或用普通文件替换它，然后启动新会话。

在 v2.1.292 之前，通知会在同一行的原因之后列出文件名。

### A skill, command, or workflow wasn't loaded because its name is reserved

某个 skill 文件夹、frontmatter 中的 `name`、`.claude/commands/` 中的文件或子文件夹，或某个[已保存的工作流](https://code.claude.com/docs/zh-CN/workflows.md#save-the-workflow-for-reuse)使用了名称 `anthropic-skills` 或以 `anthropic-skills:` 开头的名称。Claude Code [将该名称保留给从 claude.ai 同步的 skill](https://code.claude.com/docs/zh-CN/skills.md#names-reserved-for-synced-skills)，因此不会加载该项。

Claude Code 会在启动时以通知形式显示此警告：

```text theme={null}
Not loaded: rename .claude/skills/anthropic-skills, then restart — its name uses "anthropic-skills", a name reserved for the skills synced from your claude.ai account
```

通知会针对被拒绝的第一项说明需要更改的内容：要重命名的文件夹或文件、要编辑的 `name:` 行，或要重命名的工作流。当被拒绝的项不止一个时，通知末尾会带有计数，例如 `· 2 more`，[调试日志](https://code.claude.com/docs/zh-CN/debug-your-config.md)会列出每一项。

**解决方法：**

* 重命名通知所指的项，或编辑其指向的 `name:` 行，然后重启会话。

在 v2.1.282 之前，Claude Code 会加载使用这些名称的 skill 和命令。

### Skill or command name refused

此启动通知表示 Claude Code 拒绝了至少一个 [skill 或自定义命令](https://code.claude.com/docs/zh-CN/skills.md)的名称，因此它未被加载，或在不带 `name` 字段的情况下加载：

```text theme={null}
1 skill or command name refused: run with --debug to see which ([names]), rename, then restart — a name may not hold hidden, direction-changing or blank-like characters, < or >, or be over 256 characters
```

* **未加载**：Claude Code 拒绝了 skill 或命令所使用的名称，例如其目录名、命令文件名或子文件夹。它不会出现在 `/` 菜单中，Claude 也无法调用它。它在调试日志中的行为 `<name> is not offered`。
* **忽略 `name` 字段**：Claude Code 拒绝了 skill 的 frontmatter `name`。该 skill 仍会加载，但 `/` 菜单不显示该 `name` 值，输入它也不会调用该 skill。它在调试日志中的行为 `<name value> is not shown for <skill>`。

**解决方法：**

* 在 shell 中使用 `claude --debug` 启动 Claude Code，并在[调试日志](https://code.claude.com/docs/zh-CN/debug-your-config.md)中搜索 `[names]`。通知统计的每个名称在其中各有一行。该行会将部分隐藏字符写成代码，例如用 `\u{200B}` 表示零宽空格，以便您看出它们的位置。
* 通过重命名文件夹或文件、或编辑 `name:` 行来删除 [skill 名称不能包含的字符](https://code.claude.com/docs/zh-CN/skills.md#characters-a-skill-name-cant-hold)，或缩短超过 256 个字符的名称。然后重启会话，除非该文件位于 Claude Code [监视更改](https://code.claude.com/docs/zh-CN/skills.md#live-change-detection)的目录中。对于来自非您编写的插件的 skill，请让插件作者重命名。

### Workspace has not been trusted

Claude Code 在项目的 `.claude/settings.json` 或 `.claude/settings.local.json` 中发现了 `permissions.allow` 规则或 `permissions.additionalDirectories` 条目，但没有应用它们，因为[来自项目设置的允许规则需要工作区信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)。消息中的数量、设置名称和文件会因您的配置而异。`deny` 和 `ask` 规则不受影响。

```text theme={null}
Ignoring 2 permissions.allow entries from .claude/settings.local.json: this workspace has not been trusted. Run Claude Code interactively here once and accept the trust dialog, or set projects["/Users/you/project"].hasTrustDialogAccepted: true in /Users/you/.claude.json.
```

**解决方法：**

* 在该目录中运行 `claude` 并接受信任对话框。[项目允许规则与工作区信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)说明了该接受操作覆盖哪个文件夹。
* 在使用 `-p` 的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下不会显示对话框。请使用消息中打印的确切 `projects` 键，在 `~/.claude.json` 中设置 `hasTrustDialogAccepted` 条目。
* 如果消息指出的是 `.claude/settings.local.json`，并且您是在 git 仓库之外或主目录中启动 Claude Code 的，请更新到 v2.1.200 或更高版本。版本 2.1.196 至 2.1.199 在这些工作区中会将您自己的 `.claude/settings.local.json` 视为由仓库提供。在 v2.1.207 及更高版本中，如果您尚未信任该文件夹，在 git 仓库之外仅更新是不够的：判断文件夹是否不在仓库内需要运行 git，而 Claude Code 只会在您接受信任对话框后才运行该检查，因此请使用第一步。您的主目录以及任何其他[配置主目录](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)不受此限制，无需等待对话框。请参阅[项目允许规则与工作区信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)。

### Working directory is a network path

Claude Code 不会将网络路径添加为工作目录。查找网络路径可能会联系其指定的主机，而在 Windows 上，这种联系可能会向该主机发送您的凭据。因此，Claude Code 会在不查找的情况下拒绝该路径。

当您使用网络路径运行 `/add-dir` 时会看到此消息：

```text theme={null}
\\server\share is a network path, which cannot be added as a working directory. On Windows, map the share to a drive letter and pass it at launch with --add-dir (a drive letter added mid-session does not yet carry remote-read trust).
```

如果改为在启动时通过 `--add-dir` 或 `permissions.additionalDirectories` 传入网络路径，Claude Code 会在不包含该目录的情况下启动。在交互式会话中，您不会在启动时看到此消息，因为它会与其他[启动警告](#configuration-warnings)一起写入调试日志。

Claude Code 以这种方式拒绝的路径包括：

* UNC 共享，例如 `\\server\share`
* 自动挂载路径，例如 `/net/<host>`，除非您是从该主机自动挂载下的目录启动 Claude Code 的。该自动挂载下的读取仍会经过[网络路径检查](https://code.claude.com/docs/zh-CN/permissions.md#network-paths)。
* 通过符号链接或联接点到达网络位置的本地路径

映射的驱动器号和 `\\wsl$` 路径不算作网络路径。

**解决方法：**

* 在 Windows 上，将共享映射到驱动器号，并在启动时传入该驱动器。例如，在 PowerShell 中运行 `net use Z: \\server\share`，然后运行 `claude --add-dir Z:\`。
* 在 macOS 或 Linux 上，将共享挂载到本地路径，然后改为添加该路径。
* 如果该路径位于 `permissions.additionalDirectories` 中，请从列出它的设置文件中删除它。

在 v2.1.257 之前，Claude Code 会接受可访问的网络路径作为工作目录。

### Remote managed settings failed to load

您的会话符合使用[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)的条件，但 Claude Code 无法获取这些设置，或无法应用服务器返回的内容，因此会在交互式会话以及 Claude Desktop 的 Code 标签页中显示此警告。

括号中的原因说明了失败的内容，例如 `network error`、`request timed out` 或 `authentication rejected (401)`。原因 `no setting in the server response could be applied as written` 表示服务器已响应，但其返回的设置均未通过[验证](https://code.claude.com/docs/zh-CN/server-managed-settings.md#invalid-entries-in-delivered-settings)。在 v2.1.282 之前，此原因显示为 `server returned invalid settings`。

该行的其余部分说明会话使用的策略：

* **存在此前成功获取时缓存的设置**：Claude Code 使用该缓存策略运行会话（[被保留的环境变量](https://code.claude.com/docs/zh-CN/server-managed-settings.md#fetch-and-caching-behavior)除外），该行显示 `using cached policy`。
* **没有可应用的缓存设置**：Claude Code 在没有服务器托管设置的情况下运行会话，该行显示 `no remote policy applied`。例如，此计算机尚未获取过设置，或上次获取设置已超过 [24 小时](https://code.claude.com/docs/zh-CN/server-managed-settings.md#fetch-and-caching-behavior)。

在 Code 标签页中，当您发送消息时，该警告会以一行的形式出现在对话中；当获取状态发生变化时，会出现新的一行。以下三条相关消息也以相同方式出现：

* `Remote managed settings are still loading`：会话继续进行时，获取仍在运行
* `Remote managed settings did not load`：获取已结束，但未得到响应
* `Remote managed settings have now loaded`：设置在上述某条警告之后加载完成，该行的其余部分说明是否应用了远程策略

**解决方法：**

* 根据消息指出的原因处理：对于网络原因，请检查此计算机能否访问 `api.anthropic.com`；对于身份验证原因，请使用 `/status` 检查您的登录状态
* 对于 `no setting in the server response could be applied as written`，请让管理员修正服务器上的设置
* 运行 `/status` 或 `claude doctor` 获取完整诊断

在 v2.1.248 之前，Claude Code 仅在调试日志中报告设置获取失败。

### Claude Code couldn't load your organization's settings

您的会话尚未启动，因为必须先加载您组织的设置（包括其[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)），而 Claude Code 无法加载它们。例如：

```text theme={null}
Claude Code couldn't reach Anthropic to load your organization's settings (could not connect). <Organization name> requires them before a session can start.
```

如果消息出现在标题为 `Claude Code can't start this session yet` 的对话框中，设置一旦加载完成，对话框就会关闭，会话随即启动。

在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)和[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，Claude Code 会改为打印该消息并以状态 1 退出。

**解决方法：**

* **`could not connect` 或 `the reply came from a network proxy, not Anthropic`**：请检查您的网络连接；如果在企业网络中，请让 IT 允许通过 HTTPS 访问 `api.anthropic.com/api/claude_code/policy_limits` 和 `api.anthropic.com/api/claude_code/settings`。然后选择 **Retry now**，或再次运行您的命令。
* **`timed out`、`Anthropic returned an error` 或 `Anthropic asked it to retry shortly`**：让对话框自动重试，或稍后再次运行您的命令。如果问题持续出现，请查看 [status.anthropic.com](https://status.anthropic.com)。
* **`still loading` 或 `couldn't verify your sign-in with Anthropic yet`**：让对话框自动重试，或再次运行您的命令。如果登录相关消息反复出现，请在 shell 中运行 `claude auth login` 重新登录。
* **`Your Claude session has expired`**：此计算机上存储的登录信息已失效，因此重试无济于事。在对话框中选择 **Sign in again** 关闭 Claude Code；然后在 shell 中运行 `claude auth login`，即使在会话无法启动时该命令也能正常工作。
* **`none of the settings the server returned could be applied as written`**：请让管理员修正组织的[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md#invalid-entries-in-delivered-settings)，然后重试。

### Managed settings were not approved

您组织的[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)包含需要您批准的设置，而您拒绝了[安全批准对话框](https://code.claude.com/docs/zh-CN/server-managed-settings.md#security-approval-dialogs)，因此 Claude Code 会在不应用这些设置的情况下退出：

```text theme={null}
Managed settings were not approved; exiting without applying them.
```

**解决方法：**

* 再次启动 Claude Code 并批准该对话框，以便在组织设置下继续使用。被拒绝的对话框不会被记住，因此下次启动时会再次出现。
* 如果您对对话框列出的某项设置不确定，请在批准前咨询负责维护组织托管设置的人员

### Managed settings need your approval

您组织的[服务器托管设置](https://code.claude.com/docs/zh-CN/server-managed-settings.md)包含需要您在[安全批准对话框](https://code.claude.com/docs/zh-CN/server-managed-settings.md#security-approval-dialogs)中批准的设置。您运行的 `claude plugin` 命令无法从键盘读取输入，因此无法显示该对话框。当您通过管道或重定向传入其输入、且（在 macOS 和 Linux 上）它也无法打开 `/dev/tty` 时，就会发生这种情况。该命令在做出任何更改之前就已停止：

```text theme={null}
Your organization's managed settings need your approval, which couldn't be asked for here. Run `claude` in a terminal and approve them, then run this command again.
```

**解决方法：**

* 在终端中运行 `claude`，如果出现对话框则批准这些设置，然后再次运行同一 `claude plugin` 命令。Claude Code 会将批准记录和已批准的设置保存在您的[配置目录](https://code.claude.com/docs/zh-CN/server-managed-settings.md#approval-memory)中。如果中断的命令是以其他用户身份运行的，或是在设置了 `CLAUDE_CONFIG_DIR` 的情况下运行的，请以相同方式运行 `claude`，使两者使用同一目录。

### Managed settings block the default model

您组织的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)阻止了 Default 选项解析到的模型，以及它可以降级到的所有模型。本应使用 Default 选项启动的会话会在启动时退出，而不是运行被阻止的模型。您看到的消息取决于阻止它的设置。当 [`deniedModels`](https://code.claude.com/docs/zh-CN/model-config#block-specific-models-or-versions) 列表阻止它时，消息为：

```text theme={null}
Claude Code can't start: your organization's managed settings block the default model (claude-opus-5-5) in "deniedModels", and none of the models they allow can be used as the default instead. Ask your administrator to update "deniedModels" or "availableModels".
```

当 [`availableModelsMatch`](https://code.claude.com/docs/zh-CN/settings-reference#availablemodelsmatch) 设为 `"exact"` 的 `availableModels` 列表未包含它时，消息为：

```text theme={null}
Claude Code can't start: your organization allows only the models listed in "availableModels", and none of them can be used as the default model (claude-opus-5-5 isn't listed). Ask your administrator to update "availableModels".
```

**解决方法：**

* 如果您负责管理这些设置，请向 `availableModels` 添加用户可以运行的模型，或收窄阻止所有备用模型的 `deniedModels` 条目。[阻止特定模型或版本](https://code.claude.com/docs/zh-CN/model-config.md#block-specific-models-or-versions)介绍了 Default 选项的降级方式
* 如果您不负责管理这些设置，请将消息发送给管理员。您自己的设置文件无法扩大托管的 `availableModels` 或 `deniedModels` 列表

### Managed settings don't allow this API provider

您组织的[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)设置了 [`allowedProviders`](https://code.claude.com/docs/zh-CN/settings-reference#allowedproviders) 列表，而会话的 API 提供商不在该列表中，或者会话使用的端点未按该条目要求的方式固定。Claude Code 会在启动时、登录前或会话下次联系 API 时拒绝。消息以允许的提供商开头：

```text theme={null}
Your organization's managed settings allow Claude Code to use: Anthropic API, Amazon Bedrock.
```

当列表为空时，消息改为：

```text theme={null}
Your organization's managed settings allow Claude Code to use no API provider at all (allowedProviders is an empty list), so it cannot start on this machine.
```

当所有条目都无法识别时，括号内容改为 `(allowedProviders lists only unrecognized entries)`。

**解决方法：**

* 按照消息中 `To continue:` 的步骤操作
* 如果您负责管理这些设置，消息中以 `Admins:` 开头的行会指出要添加的条目或要固定的值，[`allowedProviders`](https://code.claude.com/docs/zh-CN/settings-reference#allowedproviders) 条目说明了哪些来源的 `env` 块可以固定它

### MCP server is blocked by enterprise managed policy

您在 `/mcp` 中对某个服务器选择了 **Reconnect**，或在其中重新启用了已禁用的服务器，而某项[限制 MCP 服务器](https://code.claude.com/docs/zh-CN/managed-mcp.md)的设置阻止了该服务器。Claude Code 拒绝连接它并显示：

```text theme={null}
MCP server <name> is blocked by enterprise managed policy
```

以下任一设置都可能导致此消息：

* 与该服务器匹配的 [`deniedMcpServers`](https://code.claude.com/docs/zh-CN/managed-mcp#policy-based-control-with-allowlists-and-denylists) 条目，包括您自己的 `~/.claude/settings.json` 或项目的 `.claude/settings.json` 中的条目
* 该服务器不匹配的 [`allowedMcpServers`](https://code.claude.com/docs/zh-CN/managed-mcp#policy-based-control-with-allowlists-and-denylists) 列表
* 锁定了 `mcp` 的 [`strictPluginOnlyCustomization`](https://code.claude.com/docs/zh-CN/settings-reference#strictpluginonlycustomization)，它会阻止在 `~/.claude.json` 和 `.mcp.json` 中配置的服务器
* 当服务器是 claude.ai 连接器时的 [`disableClaudeAiConnectors`](https://code.claude.com/docs/zh-CN/mcp#disable-claude-ai-connectors)

**解决方法：**

* 检查您自己的用户和项目设置文件中是否有上述设置之一，并更改或删除它
* 如果您自己的设置都无法解释该阻止，请询问管理员是哪项托管设置阻止了该服务器

在 v2.1.257 之前，`/mcp` 中的 **Reconnect** 和重新启用操作可以连接被会话中途策略更新所阻止的服务器。

### MCP server name is reserved

此消息指出您的某个 MCP 服务器，其名称属于 Claude Code 保留的名称，例如其内置服务器的名称：

```text theme={null}
"workspace" is a reserved MCP server name and was not loaded
```

**解决方法：**

* 在定义该服务器的位置重命名它，例如从 `workspace` 改为 `my-workspace`
* 有关需要避免的其他保留名称，请参阅 [MCP 配置警告](https://code.claude.com/docs/zh-CN/mcp.md#configuration-warnings)

### Managed settings document could not be parsed

您的组织部署了[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)，其中某个已部署的文档存在但无法解析为 JSON 对象，因此 Claude Code 在启动时以退出码 1 退出，而不是在缺少该文档所含策略的情况下运行。该行会在消息之前指出失败的来源：

```text theme={null}
/Library/Application Support/ClaudeCode/managed-settings.json: Managed settings document could not be parsed as a JSON object; none of its settings are in effect. Fix or remove it.
```

来源为以下之一：

* `managed-settings.json` 文件或 `managed-settings.d` 下的附加文件的路径
* macOS 托管偏好设置描述文件，`per-user managed preferences` 或 `device-level managed preferences`
* Windows 注册表值，`Registry: HKLM\SOFTWARE\Policies\ClaudeCode\Settings`

[查找 Claude Code 丢弃的条目](https://code.claude.com/docs/zh-CN/managed-settings.md#find-entries-claude-code-dropped)列出了导致各来源无法解析的情况。

即使另一个管理员来源提供了有效策略，Claude Code 也会拒绝启动。您会在交互式会话、`claude -p`、Agent SDK 会话、[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)以及大多数子命令（包括 `claude doctor`）中看到此错误。这种拒绝是有意采用的失败即关闭策略：Claude Code 无法解析的文档中的设置无法被强制执行，而强行启动会使会话在没有组织管控的情况下运行。

可解析文档中的 schema 问题不会产生此错误。[查找 Claude Code 丢弃的条目](https://code.claude.com/docs/zh-CN/managed-settings.md#find-entries-claude-code-dropped)介绍了 Claude Code 如何处理这类问题。

当 `managed-settings.d/` 目录存在但无法列出时，Claude Code 会改为报告 `Managed settings drop-in directory could not be read:`，后跟底层错误。[查找 Claude Code 丢弃的条目](https://code.claude.com/docs/zh-CN/managed-settings.md#find-entries-claude-code-dropped)介绍了读取失败何时会导致启动时退出。

**解决方法：**

* 如果您负责管理该计算机，请修复所指出的文档使其能解析为 JSON 对象，或删除该文件、描述文件或注册表值。空的 `managed-settings.json` 会被视为 `{}`，不会阻止启动。
* 如果您不负责管理，请让管理员修复已部署的文档。您自己的设置文件不会导致或消除此错误。

### Unable to read managed policy settings

您的组织部署了[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)，其中某个已部署的来源存在但无法读取，原因是 I/O 错误等，而不是操作系统拒绝读取。在没有其他管理员来源提供策略的情况下，Claude Code 会在启动时退出，而不是在缺少该来源可能包含的策略的情况下运行：

```text theme={null}
Unable to read managed policy settings.
This machine may require organization login enforcement, but the policy file failed to load.
Contact your administrator.

Detail: <source>: <reason>
```

在同样的状态下，登录流程、已在运行的会话发出的 API 请求以及 [`claude gateway`](https://code.claude.com/docs/zh-CN/claude-apps-gateway) 服务器都会被拒绝，并显示第一行的一个变体，其中会提到 [`allowedProviders`](https://code.claude.com/docs/zh-CN/settings-reference#allowedproviders)。

被操作系统拒绝的读取（例如读取仅 root 可访问的文件）不会导致此退出：[会话会在不含该来源策略的情况下启动](https://code.claude.com/docs/zh-CN/managed-settings.md#find-entries-claude-code-dropped)。对于无法解析的来源，Claude Code 会以[另一条指出该来源的消息](#managed-settings-document-could-not-be-parsed)退出。

**解决方法：**

* 如果消息中显示 `Reading them timed out` 或 `The read did not finish`，请重试；如果问题持续出现，请联系您的管理员。在 macOS 上，即使[托管偏好设置描述文件](https://code.claude.com/docs/zh-CN/managed-settings.md#choose-a-delivery-mechanism)有效，您也可能看到诸如 `plutil timed out after 5 seconds` 之类的超时
* 否则：
  * 如果您是该计算机的管理员，请修复 `Detail:` 行中指出的问题，使部署的来源可以被读取，或者移除该来源
  * 如果您不是管理员，请将该消息发送给您的管理员

在 v2.1.321 之前，`Detail:` 行中的 `plutil did not finish converting it` 可能表示 Claude Code 在读取有效描述文件时超时。请更新到 v2.1.321 或更高版本，该版本会指出原因，并在超时后再次读取描述文件。

在 v2.1.285 之前，只有使用 claude.ai 或 Claude Console 凭据登录的会话才会以此消息退出，并且被操作系统拒绝的读取也会产生此消息。

### Managed settings contain invalid entries, including PreToolUse/PermissionRequest hooks that are NOT loaded

`-p` 运行输出的这段 stderr 内容表示某个[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)来源包含 Claude Code 无法加载的 hook 条目。该 hook 不会运行；当某一行列出该来源的 `hooks` 字段被忽略时，该来源的所有 hook 都不会运行。

每一行会指出来源、字段（如有）以及问题，例如未知的 hook `type`，或在 `hooks` 键之外声明的 hook：

```text theme={null}
Managed settings contain invalid entries, including PreToolUse/PermissionRequest hooks that are NOT loaded; fix or remove each entry:
  <source> (<field>): <message>
```

**解决方法：**

* 如果您负责管理该来源，请修复或删除列出的每个条目。[Hook 配置](https://code.claude.com/docs/zh-CN/hooks.md#configuration)展示了 Claude Code 在 `hooks` 下期望的结构。
* 如果某一行的来源是 `parent managed settings`，说明启动 Claude Code 的应用程序将该条目作为[父级设置](https://code.claude.com/docs/zh-CN/managed-settings.md#parent-settings-from-embedding-hosts)传入，请将其报告给该应用程序的开发者
* 否则，请将这段内容发送给管理员

在 v2.1.300 之前，`-p` 运行会将此情况列在 `Managed settings failed to load; policies from the failed source are NOT in effect:` 标题下。

### otelHeadersHelper failed

当 [`otelHeadersHelper`](https://code.claude.com/docs/zh-CN/settings-reference#otelheadershelper) 脚本失败，或其输出不符合[脚本要求](https://code.claude.com/docs/zh-CN/monitoring-usage.md#script-requirements)时，Claude Code 会在终端界面中以通知形式显示此警告，每个交互式会话显示一次。

只要脚本持续失败，导出就会失败，您的遥测后端将收不到该会话的任何数据。

`See /status:` 之后的文本说明了失败内容，例如脚本的退出码及其错误输出：

```text theme={null}
otelHeadersHelper failed; telemetry is not being exported. See /status: exited 1: token service unreachable
```

**解决方法：**

* 运行 `/status` 查看失败详情。
* 修复脚本，使其在 30 秒内以 0 退出，并在 stdout 上打印一个值为字符串的请求头 JSON 对象。请参阅[脚本要求](https://code.claude.com/docs/zh-CN/monitoring-usage.md#script-requirements)。
* 如果您的组织通过[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)部署该脚本，请让负责维护的人员修复它。

在使用 `-p` 的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，同样的失败会改为在 stderr 上显示为 `otelHeadersHelper failed (OpenTelemetry export headers unavailable): <error>`。

### headersHelper not run

Claude Code 仅使用静态 `headers` 连接了某个 MCP 服务器，并跳过了该服务器的 [`headersHelper`](https://code.claude.com/docs/zh-CN/mcp#use-dynamic-headers-for-custom-authentication)，因为该 helper 是一条 shell 命令，而该文件夹没有已保存的信任。当您手动在 `~/.claude.json` 中设置文件夹的条目，或（在主目录之外）在交互式会话中接受该文件夹的信任对话框时，该文件夹即获得已保存的信任。有关此检查适用于哪些服务器，请参阅[在运行 headersHelper 之前信任文件夹](https://code.claude.com/docs/zh-CN/mcp.md#trust-a-folder-before-its-headershelper-runs)。

Claude Code 仅在[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下写入此行，每个服务器一次。在交互式会话中，它会改为将相同的拒绝信息写入调试日志。

```text theme={null}
MCP server 'internal-api': headersHelper not run — this workspace has no persisted trust; accept the trust dialog here once interactively, or set projects["/Users/you/project"].hasTrustDialogAccepted in /Users/you/.claude.json.
```

消息打印的 `projects` 键就是[项目允许规则与工作区信任](https://code.claude.com/docs/zh-CN/permissions.md#project-allow-rules-and-workspace-trust)中所述 Claude Code 用于记录信任的文件夹。接受父文件夹的信任对话框不能满足此检查，`-p` 或 SDK 会话也不能满足。

**解决方法：**

* 在消息指出的文件夹中运行 `claude`，接受信任对话框，然后再次运行您的 `-p` 或 SDK 命令
* 使用消息打印的确切 `projects` 键，自行在 `~/.claude.json` 中设置 `hasTrustDialogAccepted` 条目
* 如果您是在主目录中启动会话的，请改在已信任的项目目录中工作。当您在主目录中接受信任对话框时，Claude Code 仅在当前会话中保留该信任。

### Malformed Tool(content) rule

您某个设置文件中的[权限规则](https://code.claude.com/docs/zh-CN/permissions.md#permission-rule-syntax)不符合 `Tool` 或 `Tool(content)` 的形式，例如右括号后面还有文本，或缺少其中一个括号。Claude Code 会跳过该规则，并在交互式会话启动时的无效设置对话框以及 [`claude doctor`](https://code.claude.com/docs/zh-CN/debug-your-config#check-resolved-settings) 输出中列出它：

```text theme={null}
Invalid permission rule "Bash(ls) x" was skipped: Malformed Tool(content) rule. Rules take the form Tool or Tool(content) and must end at the closing ")"; parentheses inside the content are literal
```

**解决方法：**

* 在消息所列的设置文件中重写该规则，使其以右括号结尾，例如用 `Bash(ls *)` 代替 `Bash(ls) x`
* 内容中的括号保持原样即可。它们按字面处理，因此 `Edit(./Finance (2024)/**)` 这样的规则无需转义即有效

在 v2.1.260 之前，Claude Code 会将括号不匹配的规则报告为 `Mismatched parentheses`。

### Matches no tool · check for typos

启动横幅下方的这一行指出某条拒绝或询问[权限规则](https://code.claude.com/docs/zh-CN/permissions.md)的工具名称 Claude Code 无法识别，因此该规则不会应用到您想要的工具上。写成 `Bsh` 的拒绝规则不会应用到 Bash，使用工具在会话记录中显示的标签而非其规范名称的规则也不会生效。该行会按您书写的原样重复该规则：

```text theme={null}
⚠ Deny rule Bsh matches no tool · check for typos
```

在使用文本输出的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，Claude Code 会改为在 stderr 上打印较长形式的警告：

```text theme={null}
Permission deny rule "Bsh" matches no known tool — check for typos.
```

**解决方法：**

* 更正规则中的工具名称，例如用 `Bash` 代替 `Bsh`。可在[工具参考](https://code.claude.com/docs/zh-CN/tools-reference.md)中查找规范名称。
* 要查找规则的定义位置，请在会话中运行 `/permissions` 并选择该规则。其详情会说明来源，例如 `From project local settings`，或对于 `--disallowedTools` 值显示 `From CLI argument`。
* 如果详情显示 `From enterprise managed settings`，请将该行转发给负责维护您[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)的人员，因为您无法自行更改该规则。

在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，或使用 `--output-format json` 或 `stream-json` 时，Claude Code 会将警告写入调试日志而不是 stderr。使用 `--debug` 运行可在 `~/.claude/debug/<session-id>.txt` 中捕获它。

在 v2.1.305 之前，交互式会话会在启动时于 stderr 上打印较长形式的警告，而不是显示该行。

### Is not matched by file permission checks

Claude Code 在您的某个[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)、[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)，或 `--allowedTools`、`--disallowedTools`、`--settings` 标志值中，发现了带路径的 `Write`、`NotebookEdit`、`MultiEdit` 或 `Glob` [权限规则](https://code.claude.com/docs/zh-CN/permissions.md#read-and-edit)。Claude Code 仅根据 `Edit` 和 `Read` 规则检查文件权限，因此永远不会参考指定其他文件工具的路径规则。它会保留该规则，不做其他更改。

* **交互式会话**：完整警告会写入[调试日志](#configuration-warnings)，此类形式的拒绝或询问规则还会在启动横幅下方显示为如下一行：

  ```text theme={null}
  ⚠ Deny rule Write(docs/**) never matches · use Edit(docs/**)
  ```

  此类形式的允许规则不会显示行。要查找规则的定义位置，请在会话中运行 `/permissions` 并选择该规则。
* **使用文本输出的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)**：stderr 上的完整警告会指出规则、括号中的来源以及应写入的替代规则：

  ```text theme={null}
  Permission deny rule (.claude/settings.json): Write(docs/**) is not matched by file permission checks — only Edit(path) rules are. Use Edit(docs/**) instead (Edit rules cover all file-editing tools).
  ```
* **[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)，或使用 `--output-format json` 或 `stream-json`**：完整警告会写入调试日志而不是 stderr，以保持机器读取的输出干净。使用 `--debug` 运行可在 `~/.claude/debug/<session-id>.txt` 中捕获它。

**解决方法：**

* 将 `Write(path)`、`NotebookEdit(path)` 和旧版 `MultiEdit(path)` 规则替换为 `Edit(path)`。`Edit` 规则涵盖所有文件编辑工具。
* 将 `Glob(path)` 规则替换为 `Read(path)`，但在 `--allowedTools` 中除外，Claude Code 在其中接受 `Glob` 规则而不发出警告。
* 在规则的来源处修复它，完整警告会在括号中指出来源：设置文件路径，或对于 `--allowed-tools` 和 `--disallowed-tools` 则是标志本身。磁盘上不存在的 `claude-settings-<hash>.json` 路径代表内联的 `--settings` 值。请修复您传给该标志的 JSON。
* 不要改动 `Write` 或 `Glob` 等仅含工具名的规则。Claude Code 在[工具级别](https://code.claude.com/docs/zh-CN/permissions.md#match-all-uses-of-a-tool)匹配它们，不会对其发出警告。
* 对于来自托管设置的规则，完整警告括号中显示 `managed policy settings`，`/permissions` 中该规则的详情显示 `From enterprise managed settings`。请将该警告转发给负责维护托管设置的人员，因为您无法自行消除它。

在 v2.1.210 之前，Claude Code 接受这些规则而不发出警告。在 v2.1.305 之前，交互式会话会在 stderr 上打印完整警告。

### Has a wildcard before the rest of the command

Claude Code 在您的某个[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)、[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)，或 `--allowedTools`、`--settings` 标志值中，发现了一条 `Bash` 允许规则，其 `*` 出现在决定命令身份的后续单词之前，例如 `Bash(git * main)` 或 `Bash(git -C * status *)`。`*` 匹配任意文本，包括插入在该位置的选项：`Bash(git * main)` 也会批准 `git -c core.fsmonitor=<script> diff main`，其中 `-c` 会让 git 运行命令中指定的程序。[通配符模式](https://code.claude.com/docs/zh-CN/permissions.md#wildcard-patterns)介绍了匹配规则。

此警告的目的是让您收窄通配符范围超出预期的规则。Claude Code 会保留该规则，不改变其匹配方式。在使用文本输出的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，stderr 上的警告会指出规则及括号中的来源：

```text theme={null}
Permission allow rule (.claude/settings.json): Bash(git -C * status *) has a wildcard before the rest of the command, so it also matches any options inserted at that position and approves them without a prompt. For git, options such as -c and --exec-path can run arbitrary commands. Replace that * with the exact value you mean, or only use * after the subcommand (for example Bash(git status *)).
```

在交互式会话中，完整警告会写入[调试日志](#configuration-warnings)，该规则会在启动横幅下方显示为如下一行：

```text theme={null}
⚠ Allow rule Bash(git -C * status *) allows any option at its * · use an exact value
```

要查找规则的定义位置，请在会话中运行 `/permissions` 并选择该规则。

**解决方法：**

* 将子命令之前的 `*` 替换为您想要的确切值：用 `Bash(git checkout main)` 代替 `Bash(git * main)`。
* 将所有 `*` 移到子命令之后：用 `Bash(git status *)` 代替 `Bash(git -C * status *)`。为每个要允许的子命令各写一条规则。
* 在规则的来源处修复它，完整警告会在括号中指出来源：设置文件路径，或 `--allowed-tools` 标志本身。磁盘上不存在的 `claude-settings-<hash>.json` 路径代表内联的 `--settings` 值。请修复您传给该标志的 JSON。
* 对于来自托管设置的规则，完整警告括号中显示 `managed policy settings`，`/permissions` 中该规则的详情显示 `From enterprise managed settings`。请将该警告转发给负责维护托管设置的人员，因为您无法自行消除它。

在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，或使用 `--output-format json` 或 `stream-json` 时，Claude Code 会将警告写入调试日志而不是 stderr，以保持机器读取的输出干净。使用 `--debug` 运行可在 `~/.claude/debug/<session-id>.txt` 中捕获它。在 v2.1.246 之前，Claude Code 接受这些规则而不发出警告。

在 v2.1.305 之前，交互式会话会在 stderr 上打印完整警告，而不是显示一行。

### Denying Bash also turns off the PowerShell tool

您移除了整个 Bash 工具，例如使用 `--disallowedTools Bash`，或在某个设置文件中使用仅含 `Bash` 或 `Bash(*)` 的[拒绝规则](https://code.claude.com/docs/zh-CN/permissions.md#match-all-uses-of-a-tool)。在安装了 Git Bash 的 Windows 上，[拒绝 Bash 也会关闭 PowerShell 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#bash-deny-rules-also-turn-off-the-powershell-tool)，因此会话启动时没有任何 shell 工具。

在使用文本输出的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，Claude Code 会在启动时于 stderr 上打印此警告，而交互式会话只会将其写入[调试日志](#configuration-warnings)：

```text theme={null}
Denying Bash also turns off the PowerShell tool, so Claude has neither. To use PowerShell, set CLAUDE_CODE_USE_POWERSHELL_TOOL=1.
```

**解决方法：**

* 要让 Claude 使用 PowerShell，请在您的环境中或设置文件的 `env` 块中将 [`CLAUDE_CODE_USE_POWERSHELL_TOOL`](https://code.claude.com/docs/zh-CN/env-vars) 设为 `1`，如[启用 PowerShell 工具](https://code.claude.com/docs/zh-CN/tools-reference.md#enable-the-powershell-tool)所示。这样 PowerShell 工具会与您的 Bash 拒绝规则同时保持启用。
* 要阻止特定命令而不是整个工具，请在同一设置文件或标志中，将仅含 `Bash` 的条目替换为有范围的规则，例如 `Bash(git push *)`。Claude 会保留 Bash 工具，而 PowerShell 工具会保持关闭，直到您同时设置该变量或添加有范围的 [`PowerShell` 权限规则](https://code.claude.com/docs/zh-CN/permissions#powershell)。

在[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，或使用 `--output-format json` 或 `stream-json` 时，Claude Code 会将警告写入调试日志而不是 stderr。使用 `--debug` 运行可在 `~/.claude/debug/<session-id>.txt` 中捕获它。在 v2.1.287 之前，Claude Code 会以相同方式关闭 PowerShell 工具，但不打印警告。

在 v2.1.305 之前，交互式会话也会在启动时于 stderr 上打印该警告。

### crossSessionInbound must be one of accept, hold, refuse

某个设置文件将 [`crossSessionInbound`](https://code.claude.com/docs/zh-CN/settings-reference#crosssessioninbound) 设为 Claude Code 无法识别的值，例如拼写错误的 `"reject"`。警告的第二句取决于该值所在的文件；在用户、项目、本地或 `--settings` 文件中，警告为：

```text theme={null}
"crossSessionInbound" must be one of "accept", "hold", "refuse"; received "reject". This value was ignored; while it is present, cross-session messages are held for your approval instead of being delivered. Set it to one of the values above.
```

在[托管设置](https://code.claude.com/docs/zh-CN/managed-settings.md)中，Claude Code 会将无法识别的值视为最严格的值 `refuse`，警告会说明在管理员修复之前，跨会话消息将被拒收。有关暂存行为如何与您其他设置文件中的值组合，请参阅 [`crossSessionInbound`](https://code.claude.com/docs/zh-CN/settings-reference#crosssessioninbound)。

**解决方法：**

* 将该键设为 `"accept"`、`"hold"` 或 `"refuse"`，或将其删除
* 当警告指出是托管设置时，请让管理员修复该值

在 v2.1.248 之前，Claude Code 会忽略无法识别的值而不发出警告。

### ANTHROPIC\_FOUNDRY\_RESOURCE must be a Foundry resource name

您将 [`ANTHROPIC_FOUNDRY_RESOURCE`](https://code.claude.com/docs/zh-CN/env-vars) 设为了单纯的 [Microsoft Foundry](https://code.claude.com/docs/zh-CN/microsoft-foundry.md) 资源名称以外的内容，例如端点 URL 或其主机名。Claude Code 在发送请求之前拒绝了该值。此消息会出现在 Claude 回复的位置，而不是作为启动警告：

```text theme={null}
API Error: ANTHROPIC_FOUNDRY_RESOURCE must be a Foundry resource name (2-64 letters, digits and hyphens, not starting or ending with a hyphen, such as my-resource), not a URL or host name. To use a full URL, set ANTHROPIC_FOUNDRY_BASE_URL instead.
```

**解决方法：**

* 将 `ANTHROPIC_FOUNDRY_RESOURCE` 仅设为资源名称，然后重启 Claude Code。对于端点 `https://my-resource.services.ai.azure.com/anthropic`，名称为 `my-resource`。
* 若要改为提供完整的端点 URL，请将 [`ANTHROPIC_FOUNDRY_BASE_URL`](https://code.claude.com/docs/zh-CN/env-vars) 设为该 URL 并删除 `ANTHROPIC_FOUNDRY_RESOURCE`，然后重启 Claude Code。Claude Code 只接受这两个变量之一。

### The 200K limit isn't enforced

您设置了 [`CLAUDE_CODE_DISABLE_1M_CONTEXT=1`](https://code.claude.com/docs/zh-CN/env-vars)，它通常会让[自动压缩](https://code.claude.com/docs/zh-CN/model-config.md#default-auto-compact-thresholds)将使用 1M 上下文模型的会话限制在 200K 窗口内，但没有任何压缩阈值将此会话限制在 200K 或以下，因此对话可能会超出该限制。

```text theme={null}
CLAUDE_CODE_DISABLE_1M_CONTEXT is set, but the 200K limit isn't enforced for <model>, so this session can grow past it. To enforce it, set CLAUDE_CODE_AUTO_COMPACT_WINDOW=200000 (or the autoCompactWindow setting).
```

对于 Claude Code 识别为原生具有 1M 窗口的每个模型，Claude Code 会自行强制执行 200K 限制；对于无法识别的模型 ID，它会在其假定的窗口处进行压缩。当其他配置使该强制执行失效时，就会出现此警告：

* 模型 ID 不是 Claude Code 能识别的，例如 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)别名，并且您设置了 [`CLAUDE_CODE_DISABLE_UNKNOWN_MODEL_WINDOW_ENFORCEMENT=1`](https://code.claude.com/docs/zh-CN/env-vars)，或通过 [`CLAUDE_CODE_MAX_CONTEXT_TOKENS`](https://code.claude.com/docs/zh-CN/env-vars) 将假定窗口提高到 200K 以上。在这种情况下，消息还会提供 `or update to a Claude Code version that recognizes <model>` 作为补救措施。
* 通过 [`ANTHROPIC_BETAS`](https://code.claude.com/docs/zh-CN/env-vars) 或 [`--betas`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 标志请求的 `context-1m` beta 仍会在接受该 beta 的模型上向 API 请求 1M 窗口，而没有任何机制在 200K 处压缩会话

**解决方法：**

* 设置 [`CLAUDE_CODE_AUTO_COMPACT_WINDOW=200000`](https://code.claude.com/docs/zh-CN/env-vars)，或将 [`autoCompactWindow`](https://code.claude.com/docs/zh-CN/settings-reference#autocompactwindow) 设置设为 `200000`，使自动压缩在 200K 边界处压缩
* 如果消息指出的是当前版本无法识别的模型 ID，请运行 `claude update`。能将该 ID 识别为 1M 上下文模型的版本会强制执行该限制，无需进一步配置。
* 如果您希望会话改为使用模型的完整窗口，请取消设置 `CLAUDE_CODE_DISABLE_1M_CONTEXT`；该警告仅报告 200K 限制未被强制执行

在使用文本输出的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，此警告会出现在 stderr 上。在交互式会话、[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，或使用 `--output-format json` 或 `stream-json` 时，它会改为写入调试日志。使用 `--debug` 运行可在 `~/.claude/debug/<session-id>.txt` 中捕获它。

在 v2.1.305 之前，交互式会话会在启动时于 stderr 上打印该警告。

### Unrecognized model ID on a request

Claude Code 发送了一个请求，其中的模型 ID 无法被您当前的 Claude Code 版本识别，并且未找到将该 ID 映射到其可识别模型的 [`modelOverrides`](https://code.claude.com/docs/zh-CN/model-config#override-model-ids-per-version) 条目。Claude Code 仍会使用您所配置的 ID 发送该请求。

```text theme={null}
[claude-code:unrecognized_model] {"model":"my-proxy-model","query_source":"sdk"}
```

在读取 stderr 的脚本或测试框架中，请匹配 `[claude-code:unrecognized_model]` 前缀。在前缀和一个空格之后，Claude Code 会写入一个单行 JSON 对象。Claude Code 可能会在后续版本中向其中添加字段，因此请忽略任何您未预期的字段。它至少会写入以下两个字段：

* `model`：您配置的模型字符串
* `query_source`：使用该模型的请求路径。例如，对于 `-p` 运行的主对话，该值为 `sdk`；对于子代理，该值以 `agent:` 开头。

根据运行方式，Claude Code 会将该行写入以下两个位置之一：

* 在使用 `-p` 的[非交互模式](https://code.claude.com/docs/zh-CN/headless.md)下，Claude Code 在任何 `--output-format` 下都会将其写入 stderr，因此您无需过滤该行即可解析 stdout
* 在交互式会话或[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md)中，Claude Code 会改为将其写入调试日志；使用 `--debug` 运行可在 `~/.claude/debug/<session-id>.txt` 中捕获它

Claude Code 每个进程对每个模型 ID 只写入一次该行。对于其他每个无法识别的 ID，例如[子代理](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-a-model)或[后台功能](https://code.claude.com/docs/zh-CN/model-config.md#environment-variables)使用的 ID，它会单独写入一行。

对于能解析到可识别模型的提供商 ID，Claude Code 不会写入该行，例如 Amazon Bedrock 的 `us.anthropic.claude-...` ID、带有 `@` 版本后缀的 Google Cloud Agent Platform ID，以及包含 Claude 模型 ID 的 Microsoft Foundry 部署名称。对于 Amazon Bedrock [应用推理配置文件 ARN](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#map-each-model-version-to-an-inference-profile)，Claude Code 检查的是其背后的模型，而不是 ARN 本身。对于无法解析的 ARN（例如输入错误的 ARN），它不会写入任何行。

**解决方法：**

* 如果您是有意设置该 ID 的，例如 [LLM 网关](https://code.claude.com/docs/zh-CN/llm-gateway)别名，请在您的[设置文件](https://code.claude.com/docs/zh-CN/settings.md#where-settings-live)中添加一个 [`modelOverrides`](https://code.claude.com/docs/zh-CN/model-config#override-model-ids-per-version) 条目，以该 ID 作为值。请使用 Anthropic 模型 ID 作为键，而不是 `opus` 等系列别名。对于示例行中的 `my-proxy-model`，请添加以下条目：

  ```json theme={null}
  {
    "modelOverrides": {
      "claude-opus-4-6": "my-proxy-model"
    }
  }
  ```

  之后，Claude Code 会将 `my-proxy-model` 视为 `claude-opus-4-6`，并停止写入该行。

* 如果该 ID 指的是比您的 Claude Code 版本更新的模型，请运行 `claude update`

* 如果该 ID 是拼写错误，请在保存它的[可设置模型的位置](https://code.claude.com/docs/zh-CN/model-config.md#setting-your-model)或[别名变量](https://code.claude.com/docs/zh-CN/model-config.md#environment-variables)中修正。如果 `query_source` 以 `agent:` 开头，请改为在设置[子代理模型](https://code.claude.com/docs/zh-CN/sub-agents.md#choose-a-model)的位置修正。

在 v2.1.233 之前，Claude Code 在针对无法识别的模型 ID 发送请求时不会写入任何行。

### Sandbox allow entries are ignored under a managed lock

`/status` 和 `claude doctor` 中的此警告表示托管设置设置了 [`allowManagedReadPathsOnly`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowmanagedreadpathsonly) 或 [`allowManagedDomainsOnly`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-allowmanageddomainsonly)，因此警告所指文件中的 [`allowRead`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-filesystem-allowread) 或 [`allowedDomains`](https://code.claude.com/docs/zh-CN/settings-reference#sandbox-network-alloweddomains) 条目不会生效：

```text wrap theme={null}
sandbox.filesystem.allowRead is ignored — managed settings set allowManagedReadPathsOnly, so only allowRead paths from managed settings are honored. The 3 entries in /home/you/.claude/settings.json will NOT apply (see https://code.claude.com/docs/en/settings#sandbox-settings).
```

对于网络锁定，警告会指出 `sandbox.network.allowedDomains` 和 `allowManagedDomainsOnly`，并说明 `only allowed domains (and WebFetch domain rules) from managed settings are honored`。

**解决方法：**

* 您无需对此警告采取行动
* 如果您需要这些路径或域名，且是组织的托管设置设置了该锁定，请让管理员将它们添加到这些设置中。在您同时从所指文件中删除这些条目之前，警告会一直存在。
* 要消除警告，请从所指文件中删除这些条目。对于共享的文件（例如项目的 `.claude/settings.json`），您可以为没有该锁定的团队成员保留这些条目，并让警告继续显示。

### Sandbox mask files left behind at write-deny paths

`claude doctor` 和 `/status` 中的此警告会列出掩码文件：位于[沙箱](https://code.claude.com/docs/zh-CN/sandboxing.md)拒绝写入的路径上的 0 字节只读占位文件。在 Linux 和 WSL2 上启用沙箱隔离且开启文件系统隔离时会出现此警告。

在 `claude doctor` 中，警告为：

```text theme={null}
- Sandbox mask files left behind at write-deny paths: /home/you/project/.claude/settings.local.json
  Fix: A session leaves one where it was killed, or where it exited while a sandboxed command was still running. Remove each with `rm <path>` while no other Claude Code session is running in that project — a 0-byte read-only file where a settings file belongs makes "Yes, and don't ask again" fail to save, and the sandbox binds it read-only again on every start
```

**解决方法：**

* 退出所有可以写入所列文件所在位置的 Claude Code 会话。请检查包含这些文件的项目中的会话、该项目的 worktree 中的会话，以及将该项目添加为[工作目录](https://code.claude.com/docs/zh-CN/permissions.md#working-directories)的会话。包括[后台会话](https://code.claude.com/docs/zh-CN/agent-view.md#manage-sessions-from-the-shell)以及 `/status` 显示该警告的任何会话
* 等待这些会话留下的仍在运行的命令完成。沙箱仍在使用的占位文件是其写入保护中正在生效的一部分
* 在 shell 中使用 `rm` 删除列出的每个文件，如果 `rm` 询问是否删除写保护文件，请确认。警告最多列出三个文件并统计其余数量，因此删除后请在看到该警告的文件夹中再次运行 `claude doctor`，以列出接下来的文件

在 v2.1.309 之前，该警告显示为 `Stale sandbox mask files left by a killed session`。

在 v2.1.257 之前，`claude doctor` 不会标记这些文件；当会话被终止时，更早的版本也会留下相同的占位文件。

### Two Claude Code config files exist

Claude Code 正在使用此消息列出的第一个文件，因此第二个文件中的内容不会生效。第一个文件是 `.config.json`，即 [`.claude.json`](https://code.claude.com/docs/zh-CN/claude-directory#ce-claude-json) 的旧名称。消息中包含一项检查，用于确定哪个文件保存了您的配置：

```text wrap theme={null}
Two Claude Code config files exist: this run uses /home/you/.claude/.config.json, not /home/you/.claude.json. The file with the higher count here is usually yours, and this prints nothing else from them: grep -c -E '"(hasCompletedOnboarding|mcpServers)"' "/home/you/.claude/.config.json" "/home/you/.claude.json". To end this: if several hosts share this home, first get every host to version 2.1.319 or later, since an older one can write a moved .config.json back. Then stop your Claude processes on every host, move aside the one you do not want, and start none until no host lists it.
```

在 Windows 上，`The one with hasCompletedOnboarding or mcpServers in it is usually yours.` 会替换包含 `grep` 命令的那句话。

**解决方法：**

**1. 找到保存您配置的文件**

* **在 Windows 上**：打开两个文件，查看哪个文件中包含 `hasCompletedOnboarding` 或 `mcpServers`
* **在其他平台上**：在 shell 中运行消息中的 `grep` 命令，查看哪个文件的计数更高

**2. 更新共享该主目录的每台主机**

如果多台主机共享此主目录，请先将每台主机上的 Claude Code 更新到消息中指出的版本或更高版本。

**3. 停止 Claude Code**

停止每台主机上的 Claude Code 进程。

**4. 移走您不需要的文件**

将您不需要的文件移出其所在文件夹。请移动而不是删除它，以便之后可以放回。

**5. 等待后再重新启动 Claude Code**

在没有任何主机仍在其原路径下列出已移走的文件之前，不要在任何主机上启动 Claude Code。

两个文件中的一个被移走后，该消息就不再出现。

### Make this change again later: \~/.claude.json could not be updated

stderr 上的此通知表示对 [`~/.claude.json`](https://code.claude.com/docs/zh-CN/claude-directory#ce-claude-json) 的某项更改（例如登录或对信任提示的回答）未保存到该文件：

```text theme={null}
Make this change again later: /home/user/.claude.json could not be updated, so it applies to this session only.
```

**解决方法：**

* 在之后的会话中再次进行该更改。例如，再次运行 `/login` 或再次回答信任提示。

## 回复质量似乎低于预期

如果 Claude 的回答似乎不如你预期的那样有能力，但没有显示错误，原因通常是对话状态而不是模型本身。Claude Code 不会无声地更改模型版本。它只能在这些情况下切换到备用模型：

* 配置的 [`--fallback-model`](https://code.claude.com/docs/zh-CN/cli-reference#cli-flags) 在可用性错误后接管该轮，并在记录中显示通知
* Amazon Bedrock 或 Google Cloud 的 Agent Platform 启动检查发现你的默认模型不可用，或你的账户[在会话中途失去对它的访问权限](https://code.claude.com/docs/zh-CN/amazon-bedrock.md#when-a-model-is-disabled-mid-session)
* 在 Fable 模型、Opus 5.5、Sonnet 5.5 和 Opus 5 上，[自动模型回退](https://code.claude.com/docs/zh-CN/model-config.md#automatic-model-fallback)会在被标记类别有备用模型时，将会话移至该类别的备用模型。会话记录中会显示通知

下面的模型选择检查捕获第二和第三种情况；第一种情况显示为记录通知而不是 `/model` 更改。[模型配置](https://code.claude.com/docs/zh-CN/model-config.md) 解释了每个备用何时适用。

首先检查这些：

* **模型选择**：运行 `/model` 以确认你在预期的模型上。之前的 `/model` 选择或 `ANTHROPIC_MODEL` 环境变量可能使你在比预期更小的模型上。
* **努力级别**：运行 `/effort` 以检查当前推理级别，并为困难的调试或设计工作提高它。默认值因模型而异，所以在假设你低于最大值之前请检查。有关每个模型的默认值和 `ultrathink` 快捷方式，请参阅[调整努力级别](https://code.claude.com/docs/zh-CN/model-config.md#adjust-effort-level)。
* **上下文压力**：运行 `/context` 以查看窗口有多满。如果接近容量，在自然断点处运行 `/compact` 或运行 `/clear` 以重新开始。有关 auto-compact 如何影响早期轮次的信息，请参阅[探索上下文窗口](https://code.claude.com/docs/zh-CN/context-window.md)。
* **过时的指令**：大型或过时的 `CLAUDE.md` 文件和 MCP 工具定义会消耗上下文并可能引导回复。`/doctor` 检查会标记超大内存文件和未使用的扩展，`/context` 显示 MCP 工具令牌使用情况。在 v2.1.205 之前，`/doctor` 打开一个诊断屏幕，标记超大内存文件和子代理定义。

当回复出错时，回退通常比用更正回复效果更好。按 Esc 两次或运行 `/rewind` 以回到坏轮之前，然后用更多细节重新表述提示。在线程中更正会将错误的尝试保留在上下文中，这可能会将后来的答案锚定到它。请参阅[检查点](https://code.claude.com/docs/zh-CN/checkpointing.md)。

如果在检查上述内容后质量仍然似乎有问题，运行 `/feedback` 并描述你期望的内容与你得到的内容。以这种方式提交的反馈包括对话记录，这是 Anthropic 诊断真实回归的最快方式。如果 `/feedback` 在你的环境中不可用，请参阅[报告错误](#report-an-error)。

如果 Claude 警告可疑的提示注入，或因可疑注入而拒绝请求，并且警告指出的文本是 Claude Code 自动添加到对话中的上下文而不是文件或网络内容，运行 `claude update` 并重试。如果更新后警告重复出现，[报告它](#report-an-error)而不是将标记的内容粘贴回提示中。在 v2.1.201 之前，Sonnet 5 以相同的方式拒绝了一些请求。

## 报告错误

对于此页面未涵盖的组件错误，请参阅相关指南：

* MCP 服务器连接或身份验证失败：[MCP](https://code.claude.com/docs/zh-CN/mcp.md)
* Hook 脚本失败或阻止了工具：[调试 hook](https://code.claude.com/docs/zh-CN/hooks.md#debug-hooks)
* 安装期间权限被拒绝或文件系统错误：[排查安装和登录问题](https://code.claude.com/docs/zh-CN/troubleshoot-install.md)

如果此处未列出错误或建议的修复方法无法帮助：

* 在 Claude Code 中运行 `/feedback` 将记录和描述发送给 Anthropic。该命令还提供打开预填充的 GitHub issue 的选项。发送到 Anthropic 需要[身份验证](https://code.claude.com/docs/zh-CN/authentication.md)。在 Amazon Bedrock、Google Cloud 的 Agent Platform、Microsoft Foundry 和其他第三方提供商上，或者当未配置 Anthropic 凭证时，`/feedback` 会保存一个本地存档，您可以将其发送给您的 Anthropic 账户代表。
* 如果 `/feedback` 提示它已被您组织的策略禁用，请参阅[该消息的条目](#feedback-is-disabled-by-your-organizations-policy)
* 从您的 shell 中运行 `claude doctor` 以获取安装的只读诊断，或在 Claude Code 中运行 `/doctor` 检查以查找和修复设置问题
* 检查 [status.claude.com](https://status.claude.com) 以了解活跃的事件
* 在 GitHub 上搜索[现有问题](https://github.com/anthropics/claude-code/issues)
