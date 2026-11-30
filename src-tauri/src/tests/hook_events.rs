use crate::hook_events::{derive_state, extract_detail, HookPayload, HookEventDetail};
use serde_json::json;

// ---- derive_state 测试 ----

// 事件名（Notification 还要看 notification_type）→ 工作状态；真值：docs/hook-monitor.md 状态表，
// 未列出的 notification_type / 事件名一律 unknown（不改变当前状态）
#[test]
fn DeriveState_EventToState_001() {
    let cases: &[(&str, Option<&str>, &str)] = &[
        ("UserPromptSubmit", None, "thinking"),
        ("PreToolUse", None, "tool_executing"),
        ("PostToolUse", None, "thinking"),
        ("PostToolUseFailure", None, "thinking"),
        ("Stop", None, "idle"),
        ("StopFailure", None, "error"),
        (
            "Notification",
            Some("worker_permission_prompt"),
            "waiting_permission",
        ),
        ("Notification", Some("permission_prompt"), "waiting_permission"),
        ("Notification", Some("idle_prompt"), "idle"),
        ("Notification", Some("computer_use_enter"), "unknown"),
        ("Notification", Some("elicitation_complete"), "unknown"),
        ("Notification", Some("something_else"), "unknown"),
        ("SubagentStart", None, "subagent_running"),
        ("SubagentStop", None, "thinking"),
        ("PreCompact", None, "compacting"),
        ("PostCompact", None, "thinking"),
        ("SessionStart", None, "idle"),
        ("SessionEnd", None, "idle"),
        ("NonExistentEvent", None, "unknown"),
    ];
    for (event, notification_type, want) in cases {
        let data = match notification_type {
            Some(t) => json!({ "notification_type": t }),
            None => json!({}),
        };
        assert_eq!(
            derive_state(event, &data),
            *want,
            "input {:?} {:?}",
            event,
            notification_type
        );
    }
}

// ---- extract_detail 测试 ----

// 会话/工具类事件：CLI 上报 JSON 的键逐个落到对应字段（键名写错会静默变成 null）；
// 真值：Claude Code hook 输入字段名 + 本结构体定义，旧版 CLI 无 session_title 时为 None
#[test]
fn ExtractDetail_SessionTool_001() {
    let cases = vec![
        (
            "SessionStart",
            json!({
                "model": "claude-sonnet-4-20250514",
                "cwd": "/home/user/project",
                "transcript_path": "/tmp/transcript.jsonl",
                "source": "cli"
            }),
            json!({
                "model": "claude-sonnet-4-20250514",
                "cwd": "/home/user/project",
                "transcriptPath": "/tmp/transcript.jsonl",
                "source": "cli",
                "sessionTitle": null
            }),
        ),
        (
            "SessionStart",
            json!({"session_title": "修复登录 bug", "source": "resume"}),
            json!({
                "model": null,
                "cwd": null,
                "transcriptPath": null,
                "source": "resume",
                "sessionTitle": "修复登录 bug"
            }),
        ),
        (
            "UserPromptSubmit",
            json!({"prompt": "hello world"}),
            json!({"prompt": "hello world", "sessionTitle": null}),
        ),
        (
            "UserPromptSubmit",
            json!({"prompt": "继续", "session_title": "登录模块重构"}),
            json!({"prompt": "继续", "sessionTitle": "登录模块重构"}),
        ),
        (
            "SessionEnd",
            json!({"reason": "prompt_input_exit"}),
            json!({"reason": "prompt_input_exit"}),
        ),
        (
            "PreToolUse",
            json!({"tool_name": "Write", "tool_use_id": "tool-123"}),
            json!({"toolName": "Write", "toolUseId": "tool-123"}),
        ),
        (
            "PostToolUse",
            json!({"tool_name": "Read", "tool_use_id": "tool-456"}),
            json!({"toolName": "Read", "toolUseId": "tool-456"}),
        ),
        (
            "PostToolUseFailure",
            json!({
                "tool_name": "Bash",
                "tool_use_id": "tool-789",
                "error": "command failed",
                "is_interrupt": true
            }),
            json!({
                "toolName": "Bash",
                "toolUseId": "tool-789",
                "error": "command failed",
                "isInterrupt": true
            }),
        ),
        (
            "Stop",
            json!({"stop_hook_active": true, "last_assistant_message": "Done!"}),
            json!({"stopHookActive": true, "lastAssistantMessage": "Done!"}),
        ),
        (
            "StopFailure",
            json!({"error": "API error"}),
            json!({"error": "API error"}),
        ),
    ];
    for (event, data, want) in &cases {
        let detail = extract_detail(event, data);
        let got = match &detail {
            HookEventDetail::SessionStart(d) => serde_json::to_value(d),
            HookEventDetail::SessionEnd(d) => serde_json::to_value(d),
            HookEventDetail::UserPromptSubmit(d) => serde_json::to_value(d),
            HookEventDetail::PreToolUse(d) => serde_json::to_value(d),
            HookEventDetail::PostToolUse(d) => serde_json::to_value(d),
            HookEventDetail::PostToolUseFailure(d) => serde_json::to_value(d),
            HookEventDetail::Stop(d) => serde_json::to_value(d),
            HookEventDetail::StopFailure(d) => serde_json::to_value(d),
            _ => panic!("input {:?} {:?}: unexpected variant {:?}", event, data, detail),
        }
        .unwrap();
        assert_eq!(got, *want, "input {:?} {:?}", event, data);
    }
}

// Notification / Subagent / Compact 事件：JSON 键逐个落到对应字段；
// 真值：Claude Code hook 输入字段名 + 本结构体定义
#[test]
fn ExtractDetail_NotifySubagentCompact_001() {
    let cases = vec![
        (
            "Notification",
            json!({
                "notification_type": "idle_prompt",
                "message": "waiting for input",
                "title": "Claude"
            }),
            json!({
                "notificationType": "idle_prompt",
                "message": "waiting for input",
                "title": "Claude"
            }),
        ),
        (
            "SubagentStart",
            json!({"agent_id": "agent-abc", "agent_type": "Explore"}),
            json!({"agentId": "agent-abc", "agentType": "Explore"}),
        ),
        (
            "SubagentStop",
            json!({"agent_id": "agent-xyz", "agent_type": "general-purpose"}),
            json!({"agentId": "agent-xyz", "agentType": "general-purpose"}),
        ),
        ("PreCompact", json!({"trigger": "auto"}), json!({"trigger": "auto"})),
        ("PostCompact", json!({"trigger": "manual"}), json!({"trigger": "manual"})),
    ];
    for (event, data, want) in &cases {
        let detail = extract_detail(event, data);
        let got = match &detail {
            HookEventDetail::Notification(d) => serde_json::to_value(d),
            HookEventDetail::SubagentStart(d) => serde_json::to_value(d),
            HookEventDetail::SubagentStop(d) => serde_json::to_value(d),
            HookEventDetail::PreCompact(d) => serde_json::to_value(d),
            HookEventDetail::PostCompact(d) => serde_json::to_value(d),
            _ => panic!("input {:?} {:?}: unexpected variant {:?}", event, data, detail),
        }
        .unwrap();
        assert_eq!(got, *want, "input {:?} {:?}", event, data);
    }
}

// 未知事件名返回 Unknown 变体保留原始 JSON
#[test]
fn ExtractDetail_Unknown_001() {
    let data = json!({"foo": "bar", "num": 42});
    let detail = extract_detail("CustomEvent", &data);
    match detail {
        HookEventDetail::Unknown(v) => {
            assert_eq!(v["foo"], "bar");
            assert_eq!(v["num"], 42);
        }
        _ => panic!("Expected Unknown variant"),
    }
}

// ---- HookPayload::from_raw 测试 ----

// 从原始 JSON 组装 payload：pty_id 透传，hook_event_name / session_id 取自同名键，
// state 由事件名推导；缺 hook_event_name 时事件名与状态均为 unknown（真值：from_raw 的输入契约）
#[test]
fn FromRaw_Fields_001() {
    let cases: Vec<(Option<&str>, serde_json::Value, Option<&str>, &str, Option<&str>, &str)> = vec![
        (None, json!({"hook_event_name": "PreToolUse"}), None, "PreToolUse", None, "tool_executing"),
        (
            Some("pty-1"),
            json!({"hook_event_name": "Stop", "session_id": "sess-abc123"}),
            Some("pty-1"),
            "Stop",
            Some("sess-abc123"),
            "idle",
        ),
        (
            None,
            json!({"session_id": "sess-xyz"}),
            None,
            "unknown",
            Some("sess-xyz"),
            "unknown",
        ),
    ];
    for (pty_id, data, want_pty, want_event, want_session, want_state) in cases {
        let payload = HookPayload::from_raw(pty_id.map(|s| s.to_string()), data.clone());
        assert_eq!(payload.pty_id.as_deref(), want_pty, "input {:?}", data);
        assert_eq!(payload.event_name, want_event, "input {:?}", data);
        assert_eq!(payload.session_id.as_deref(), want_session, "input {:?}", data);
        assert_eq!(payload.state, want_state, "input {:?}", data);
    }
}
