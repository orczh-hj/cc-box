use crate::transcript::{line_diff, parse_messages};
use serde_json::json;

/// transcript 行构造助手：role + content 块数组
fn line(id: &str, role: &str, content: impl Into<serde_json::Value>) -> String {
    json!({ "type": role, "message": { "id": id, "content": content.into() } }).to_string()
}

/// 正文与工具块提取：表格原样保留、Edit 合成 diff、工具结果归独立分组
#[test]
fn Transcript_ParseMessages_块提取_001() {
    let text = [
        // 噪声行：sidechain / 非 user-assistant 类型 / 非法 JSON
        json!({ "type": "assistant", "isSidechain": true, "message": { "id": "s1", "content": "side" } }).to_string(),
        json!({ "type": "file-history-snapshot", "message": {} }).to_string(),
        "not json".to_owned(),
        line("u1", "user", json!("帮我改一下")),
        line(
            "a1",
            "assistant",
            json!([
                { "type": "thinking", "thinking": "想一想" },
                { "type": "text", "text": "| a | b |\n|---|---|\n| 1 | 2 |" },
                { "type": "tool_use", "name": "Edit", "input": {
                    "file_path": "/proj/src/main.rs",
                    "old_string": "fn a() {\n    1\n    2\n    3\n}",
                    "new_string": "fn a() {\n    1\n    9\n    3\n}"
                } },
                { "type": "tool_use", "name": "Write", "input": {
                    "file_path": "/proj/notes.md", "content": "# hi\n" } }
            ])
        ),
        // 工具结果行：自己的 message.id
        line("u2", "user", json!([{ "type": "tool_result", "content": "ok" }])),
        // 同一消息的后续正文（流式拆分）→ 追加到 a1
        line("a1", "assistant", json!([{ "type": "text", "text": "后续说明" }])),
        // slash 命令回显 → 跳过
        line("u3", "user", "<command-name>/help</command-name>"),
    ]
    .join("\n");

    let msgs = parse_messages(&text, 40);
    let roles: Vec<&str> = msgs.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, vec!["user", "assistant", "tool_result"]);

    // 表格 markdown 原样（不经终端折行）
    assert_eq!(msgs[0].blocks[0].text, "帮我改一下");
    let a = &msgs[1].blocks;
    let kinds: Vec<&str> = a.iter().map(|b| b.kind).collect();
    assert_eq!(kinds, vec!["thinking", "text", "diff", "code", "text"]);
    assert_eq!(a[1].text, "| a | b |\n|---|---|\n| 1 | 2 |");
    assert_eq!(a[2].title, "main.rs");
    assert_eq!(a[2].lang.as_deref(), Some("diff"));
    // 只改动的那行进出 diff，公共前后缀原样保留
    assert_eq!(a[2].text, " fn a() {\n     1\n-    2\n+    9\n     3\n }");
    assert_eq!(a[3].title, "notes.md");
    assert_eq!(a[3].text, "# hi\n");
    assert_eq!(a[4].text, "后续说明");
    assert_eq!(msgs[2].blocks[0].kind, "result");
}

/// 取最近 N 条：保持时间顺序，丢弃较早的
#[test]
fn Transcript_ParseMessages_条数上限_002() {
    let text: Vec<String> = (0..5)
        .map(|i| line(&format!("m{i}"), "user", format!("消息{i}")))
        .collect();
    let msgs = parse_messages(&text.join("\n"), 2);
    let ids: Vec<&str> = msgs.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["m3", "m4"]);
    assert_eq!(msgs[1].blocks[0].text, "消息4");
}

/// system-reminder 注入剥离；Edit 无实际改动、空内容 Write 不产出块
#[test]
fn Transcript_ParseMessages_剥离与空块_003() {
    let text = [
        line("u1", "user", "<system-reminder>内部提示</system-reminder>真正的问题"),
        line(
            "a1",
            "assistant",
            json!([
                { "type": "tool_use", "name": "Edit", "input": { "old_string": "same", "new_string": "same" } },
                { "type": "tool_use", "name": "Write", "input": { "content": "  \n" } },
                { "type": "text", "text": "<system-reminder>x</system-reminder>" }
            ])
        ),
    ]
    .join("\n");
    let msgs = parse_messages(&text, 40);
    assert_eq!(msgs[0].blocks[0].text, "真正的问题");
    // 正文剥离后为空、工具块为空 → 整条消息不产出
    assert_eq!(msgs.len(), 1);
}

/// 行级 diff 手算真值：插入、删除、公共前后缀
#[test]
fn Transcript_LineDiff_手算_004() {
    // 中间替换
    assert_eq!(
        line_diff(&["a", "b", "c"], &["a", "x", "c"]),
        " a\n-b\n+x\n c"
    );
    // 纯插入（old 为空）
    assert_eq!(line_diff(&[], &["n"]), "+n");
    // 纯删除
    assert_eq!(line_diff(&["o"], &[]), "-o");
    // 相同 → 空
    assert_eq!(line_diff(&["a"], &["a"]), "");
    // 乱序交换：两行互换
    assert_eq!(
        line_diff(&["1", "2"], &["2", "1"]),
        "-1\n 2\n+1"
    );
}
