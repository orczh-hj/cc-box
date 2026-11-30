//! 事件单一出口（统一管理：桌面 Tauri emit 与远程浏览器端转发二合一）
//!
//! 所有"桌面 UI 与浏览器 UI 都需要"的控制类事件一律经 `emit_all` 发出：
//! 内部同时 Tauri emit（桌面前端）+ REMOTE_STATE.broadcast_event（浏览器端经
//! rpc.event 收取，payload 与 Tauri 事件同构）。
//!
//! 注意：数据流（pty.output / pty.exit）**不走这里**——pty.output 走远程协议
//! 专用 PtyOutput 消息（attach 即订阅、保序），在 pty.rs 的 push_output 链路。
//!
//! 新增事件的检查清单：事件名常量在此登记 → emit 点改用 emit_all →
//! 前端 transport.listen 名字与常量一致。

#![allow(dead_code)]

/// 事件名常量（前端 listen 字符串与此处必须一致）
pub mod names {
    pub const HOOK_EVENT: &str = "hook-event";
    /// hook 状态机单点计算的 working/pending（Rust apply_hook_event 唯一实现，
    /// 桌面/手机前端仅消费此事件应用状态，不再各自复刻状态机）
    pub const HOOK_STATUS: &str = "hook-status";
    pub const SESSION_TAKEN_OVER: &str = "session-taken-over";
    pub const SESSION_RECLAIMED: &str = "session-reclaimed";
    /// 会话被某端打开查看（attach）：pending（等待关注）视为已读清除，各端
    /// Tab 状态点同步（服务端 pending 持续为 true，若不同步，浏览器端会话
    /// 面板的 sessions.list 刷新会把已读状态冲回金黄）
    pub const SESSION_VIEWED: &str = "session-viewed";
    pub const REMOTE_SESSION_CREATED: &str = "remote-session-created";
    /// 用户显式关闭会话（桌面 pty_kill / 远程 session.kill 双路径统一广播）：
    /// 各端联动删 Tab。与自然退出（pty-exit 只置 stopped 保留 Tab）相区分
    pub const REMOTE_SESSION_CLOSED: &str = "remote-session-closed";
    pub const SESSION_RENAMED: &str = "session-renamed";
    pub const DOWNLOAD_PROGRESS: &str = "download-progress";
    /// 写命令统一状态广播（payload {id: section, data: revision}；全端按 section 刷新）
    pub const STATE_CHANGED: &str = "state-changed";
    /// 多实例：实例上/下线或会话集合变化（前端重拉聚合会话列表）
    pub const INSTANCES_CHANGED: &str = "instances-changed";
    /// 市场清单后台版本检查发现更新并完成重拉（payload {id: 市场名}；
    /// 前端在市场面板可见时自动重拉列表，不可见则下次打开自然读到新缓存）
    pub const MARKET_UPDATED: &str = "market-updated";
    /// 插件市场 CLI 输出流（PTY 执行实时上抛；payload {actionId, step, text,
    /// replace, reset}——reset=true 为整屏重置帧（TUI 绝对定位重绘，前端清空
    /// 重建），replace 为行级替换预留位，当前恒 false）
    pub const PLUGIN_CLI_OUTPUT: &str = "plugin-cli-output";
    /// 已配对设备上线/断开（仅桌面；「设置-远程」设备列表据此即时刷新，
    /// 不依赖低频轮询。payload 为空）
    pub const PAIRED_DEVICES_CHANGED: &str = "paired-devices-changed";
}

/// 控制类事件统一出口：Tauri emit + 远程 rpc.event 广播
/// （#[cfg(not(test))] 同 lib.rs EVENT_HOOK 门控：emit 闭包拉入 comctl32 v6 导入，
/// 测试 exe 无 side-by-side manifest）
#[cfg(not(test))]
pub fn emit_all(app: &tauri::AppHandle, name: &str, payload: serde_json::Value) {
    use tauri::Emitter;
    let _ = app.emit(name, payload.clone());
    crate::remote_state::REMOTE_STATE.broadcast_event(name, payload);
}

/// 测试构建：仅远程广播（无 Tauri emit；remote_state 测试依赖此路径验证转发）
#[cfg(test)]
pub fn emit_all(_app: &tauri::AppHandle, name: &str, payload: serde_json::Value) {
    crate::remote_state::REMOTE_STATE.broadcast_event(name, payload);
}
