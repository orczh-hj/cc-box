# cc-switch

- 上游项目：cc-switch（https://github.com/farion1231/cc-switch）
- 参考版本：v4.0.58（源码快照 `cc-switch-main`，2026-12）
- 许可：MIT License，Copyright (c) 2025 Jason Young（全文见同目录 `LICENSE`）

## 使用方式

CC-Box 的本地协议代理（`src-tauri/src/provider_proxy/transform/`）从 cc-switch 的 Messages ↔ Responses
转换核心**精简移植**：只保留纯转换函数与流式状态机，删去了 WebSearch / 引用桥接、数据库、多应用、
Provider 路由与日志耦合。移植时做了以下改动：

- reasoning 信封前缀由 `ccswitch-openai-reasoning-v1:` 改为 `ccbox-openai-reasoning-v1:`
- tool_result 错误标记由 `[cc-switch:tool-result-error]` 改为 `[ccbox:tool-result-error]`
- 不移植 `prompt_cache_key` 派生与 `tool_media` 媒体剥离
- SSE 事件切分用 CC-Box 自己的行式切分器，未移植 `proxy/sse.rs`

## 上游文件 → CC-Box 文件

路径相对上游 `src-tauri/src/proxy/` 与本项目 `src-tauri/src/provider_proxy/transform/`：

| 上游 | CC-Box |
|---|---|
| `providers/transform_responses.rs` | `responses.rs` |
| `providers/streaming_responses.rs` | `responses_stream.rs` |
| `providers/reasoning_bridge.rs` | `reasoning_bridge.rs` |
| `providers/transform.rs`（计费头剥离、effort、schema 清理） | `mod.rs` |
| `json_canonical.rs`（`canonical_json_string`） | `mod.rs` |
| `providers/transform.rs`、`providers/streaming.rs` | `chat.rs` |
| `providers/transform_gemini.rs`、`gemini_schema.rs`、`streaming_gemini.rs` | `gemini.rs` |
