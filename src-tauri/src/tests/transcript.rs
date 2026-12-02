use crate::transcript::{line_diff, parse_messages};
use serde_json::json;

/// transcript 行构造助手：role + content 块数组
fn line(id: &str, role: &str, content: impl Into<serde_json::Value>) -> String {
    json!({ "type": role, "message": { "id": id, "content": content.into() } }).to_string()
}

/// 正文与工具块提取：表格原样保留、Edit 合成 diff、连续工具调用合成一组并按
/// tool_use_id 带上各自输出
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
                { "type": "tool_use", "id": "t1", "name": "Edit", "input": {
                    "file_path": "/proj/src/main.rs",
                    "old_string": "fn a() {\n    1\n    2\n    3\n}",
                    "new_string": "fn a() {\n    1\n    9\n    3\n}"
                } },
                { "type": "tool_use", "id": "t2", "name": "Write", "input": {
                    "file_path": "/proj/notes.md", "content": "# hi\n" } }
            ])
        ),
        // 工具结果行：自己的 message.id，按 tool_use_id 回挂到对应调用
        line("u2", "user", json!([{ "type": "tool_result", "tool_use_id": "t1", "content": "ok" }])),
        // 同一消息的后续正文（流式拆分）→ 追加到 a1
        line("a1", "assistant", json!([{ "type": "text", "text": "后续说明" }])),
        // 找不到对应调用的输出（读取窗口截掉调用行）→ 自成一组、只含输出
        line("u3", "user", json!([{ "type": "tool_result", "tool_use_id": "gone", "content": "孤儿" }])),
        // slash 命令回显 → 跳过
        line("u4", "user", "<command-name>/help</command-name>"),
    ]
    .join("\n");

    let msgs = parse_messages(&text, 40);
    let roles: Vec<&str> = msgs.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, vec!["user", "assistant", "tool_result"]);

    // 表格 markdown 原样（不经终端折行）
    assert_eq!(msgs[0].blocks[0].text, "帮我改一下");
    let a = &msgs[1].blocks;
    let kinds: Vec<&str> = a.iter().map(|b| b.kind).collect();
    assert_eq!(kinds, vec!["thinking", "text", "tools", "text"]);
    assert_eq!(a[1].text, "| a | b |\n|---|---|\n| 1 | 2 |");
    // 两次连续调用合成一组，title = 个数
    let tools = a[2].children.as_ref().unwrap();
    assert_eq!(a[2].title, "2");
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0].title, "main.rs");
    assert_eq!(tools[0].kind, "diff");
    // 只改动的那行进出 diff，公共前后缀原样保留
    assert_eq!(tools[0].text, " fn a() {\n     1\n-    2\n+    9\n     3\n }");
    assert_eq!(tools[0].result.as_deref(), Some("ok"));
    assert_eq!(tools[1].title, "notes.md");
    assert_eq!(tools[1].text, "# hi\n");
    assert_eq!(tools[1].result, None);
    assert_eq!(a[3].text, "后续说明");
    let orphan = &msgs[2].blocks[0];
    assert_eq!(orphan.kind, "tools");
    assert_eq!(orphan.children.as_ref().unwrap()[0].result.as_deref(), Some("孤儿"));
}

/// 工具调用与输出被正文隔开时不成一组；输出全部被吸收的空消息不产出
#[test]
fn Transcript_ParseMessages_工具分组边界_005() {
    let text = [
        line("a1", "assistant", json!([{ "type": "tool_use", "id": "t1", "name": "Bash", "input": { "command": "ls" } }])),
        line("a1", "assistant", json!([{ "type": "text", "text": "中间说明" }])),
        line("a2", "assistant", json!([{ "type": "tool_use", "id": "t2", "name": "Read", "input": { "file_path": "/p/a.txt" } }])),
        line("u1", "user", json!([
            { "type": "tool_result", "tool_use_id": "t1", "content": "r1" },
            { "type": "tool_result", "tool_use_id": "t2", "content": "r2" }
        ])),
    ]
    .join("\n");
    let msgs = parse_messages(&text, 40);
    // u1 的两个输出都被吸收 → 不产出；a1、a2 各留一组
    assert_eq!(msgs.len(), 2);
    let a = &msgs[0].blocks;
    let kinds: Vec<&str> = a.iter().map(|b| b.kind).collect();
    assert_eq!(kinds, vec!["tools", "text"]);
    assert_eq!(a[0].title, "1");
    assert_eq!(a[0].children.as_ref().unwrap()[0].title, "Bash  ls");
    assert_eq!(a[0].children.as_ref().unwrap()[0].result.as_deref(), Some("r1"));
    assert_eq!(a[1].text, "中间说明");
    let b = &msgs[1].blocks[0];
    assert_eq!(b.kind, "tools");
    // 一般工具：标题 = 工具名 + 文件名（不带目录）
    assert_eq!(b.children.as_ref().unwrap()[0].title, "Read  a.txt");
    assert_eq!(b.children.as_ref().unwrap()[0].result.as_deref(), Some("r2"));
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
