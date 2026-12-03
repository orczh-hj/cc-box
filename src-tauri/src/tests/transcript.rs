use crate::transcript::{clamp_limit, line_diff, messages_before, page_before, parse_messages};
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
        // slash 命令回显 → CLI 内部内容，折叠成 system 消息（不带角色头）
        line("u4", "user", "<command-name>/help</command-name>"),
    ]
    .join("\n");

    let msgs = parse_messages(&text, 40);
    let roles: Vec<&str> = msgs.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, vec!["user", "assistant", "tool_result", "system"]);
    assert_eq!(msgs[3].blocks[0].kind, "system");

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

/// 字段形态识别：非 tool_use 的调用/输出类型（server_tool_use / mcp_tool_use /
/// mcp_tool_result、助手消息里直接带的 tool_result）照样配对；is_error 落到调用上
#[test]
fn Transcript_ParseMessages_形态识别_006() {
    let text = [
        line("a1", "assistant", json!([
            { "type": "server_tool_use", "id": "s1", "name": "analyze_image", "input": { "url": "x.png" } },
            { "type": "mcp_tool_use", "id": "s2", "server_name": "srv", "name": "lookup", "input": { "url": "http://x" } },
            { "type": "mcp_tool_result", "tool_use_id": "s2", "content": "bad", "is_error": true }
        ])),
        line("u1", "user", json!([
            { "type": "tool_result", "tool_use_id": "s1", "content": "ok" }
        ])),
    ]
    .join("\n");
    let msgs = parse_messages(&text, 40);
    assert_eq!(msgs.len(), 1);
    let tools = msgs[0].blocks[0].children.as_ref().unwrap();
    assert_eq!(msgs[0].blocks[0].title, "2");
    assert_eq!(tools[0].title, "analyze_image  x.png");
    assert_eq!(tools[0].result.as_deref(), Some("ok"));
    assert_eq!(tools[0].is_error, false);
    assert_eq!(tools[1].title, "srv.lookup  http://x");
    assert_eq!(tools[1].result.as_deref(), Some("bad"));
    assert_eq!(tools[1].is_error, true);
}

/// 形态不认识的新块不丢弃（折叠为 other，保留原始 JSON）；二进制附件跳过
#[test]
fn Transcript_ParseMessages_未知块保留_007() {
    let text = line(
        "a1",
        "assistant",
        json!([
            { "type": "some_future_block", "foo": { "a": 1 }, "bar": [1, 2] },
            { "type": "image", "source": { "data": "AAAA" } }
        ]),
    );
    let msgs = parse_messages(&text, 40);
    let blocks = &msgs[0].blocks;
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].kind, "other");
    assert_eq!(blocks[0].title, "some_future_block");
    assert!(blocks[0].text.contains("\"bar\""));
}

/// CLI 写进 user 消息的内部内容折叠成 system（不带角色头）：压缩摘要、
/// 标签开头的通知；真实用户消息仍是 user
#[test]
fn Transcript_ParseMessages_系统内容折叠_008() {
    let text = [
        json!({ "type": "user", "isCompactSummary": true, "message": { "id": "c1", "role": "user", "content": "This session is being continued from a previous conversation" } }).to_string(),
        line("n1", "user", "<task-notification>\n<task-id>5</task-id>\n</task-notification>"),
        line("u1", "user", "真实问题"),
    ]
    .join("\n");
    let msgs = parse_messages(&text, 40);
    let roles: Vec<&str> = msgs.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, vec!["system", "system", "user"]);
    assert_eq!(msgs[0].blocks[0].title, "compact");
    assert_eq!(msgs[1].blocks[0].title, "system");
    assert!(msgs[1].blocks[0].text.starts_with("<task-notification>"));
    assert_eq!(msgs[2].blocks[0].kind, "text");
}

/// 同 message.id 的续接规则：中间只有工具输出行 → 并入同一条；中间有真实用户
/// 消息 → 各自成条，保持时间顺序
#[test]
fn Transcript_ParseMessages_续接链_009() {
    let tool = |id: &str, name: &str| json!({ "type": "tool_use", "id": id, "name": name, "input": { "command": "ls" } });
    // A1 → 工具输出 → A2（同 id）：一条消息，两次调用成一组
    let merged = [
        line("a1", "assistant", json!([tool("t1", "Bash")])),
        line("u1", "user", json!([{ "type": "tool_result", "tool_use_id": "t1", "content": "r1" }])),
        line("a1", "assistant", json!([tool("t2", "Read")])),
    ]
    .join("\n");
    let msgs = parse_messages(&merged, 40);
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0].blocks[0].title, "2");

    // A1 → 真实用户消息 → A2（同 id）：两条消息，A2 在用户消息之后
    let split = [
        line("a1", "assistant", json!([tool("t1", "Bash")])),
        line("u9", "user", "等一下，先别继续"),
        line("a1", "assistant", json!([{ "type": "text", "text": "后半段" }])),
    ]
    .join("\n");
    let msgs = parse_messages(&split, 40);
    let roles: Vec<&str> = msgs.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, vec!["assistant", "user", "assistant"]);
    assert_eq!(msgs[2].blocks[0].text, "后半段");
}

/// 向上翻页：以消息 id 为锚点取之前的若干条；锚点不在列表里 = 已到最前
#[test]
fn Transcript_MessagesBefore_锚点翻页_010() {
    let text: Vec<String> = (0..10).map(|i| line(&format!("m{i}"), "user", format!("消息{i}"))).collect();
    let msgs = parse_messages(&text.join("\n"), usize::MAX);
    let page = messages_before(&msgs, 4, "m3");
    let ids: Vec<&str> = page.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["m0", "m1", "m2"]);
    // 不足一页 → 有多少给多少
    let big = messages_before(&msgs, 100, "m5");
    let ids: Vec<&str> = big.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["m0", "m1", "m2", "m3", "m4"]);
    // 锚点是第一条 / 不存在 → 空
    assert!(messages_before(&msgs, 4, "m0").is_empty());
    assert!(messages_before(&msgs, 4, "nope").is_empty());
}

/// hasMore 由后端判定：这页之前还有消息才算有。历史 bug：前端按「拿满一页」猜，
/// 尾部窗口不足一页时被判成没有更多，更早的消息加载不出来
#[test]
fn Transcript_PageBefore_hasMore_014() {
    let text: Vec<String> = (0..6).map(|i| line(&format!("m{i}"), "user", format!("消息{i}"))).collect();
    let msgs = parse_messages(&text.join("\n"), usize::MAX);
    // 整页且前面还有 / 前面正好没有了 / 不足一页 / 锚点是第一条 / 锚点不存在
    let has = |limit: usize, before: &str| page_before(&msgs, limit, before).1;
    assert!(has(2, "m5"));
    assert!(!has(2, "m2"));
    assert!(!has(4, "m3"));
    assert!(!has(4, "m0"));
    assert!(!has(4, "nope"));
}

/// 翻页锚点在「尾部窗口」和「整文件」里必须指向同一条消息：user 行没有
/// message.id，id 退到该行的 uuid（历史 bug：退到行号，两边行号不同，翻页跳到开头）
#[test]
fn Transcript_ParseMessages_锚点id跨窗口一致_011() {
    let full = [
        line("a1", "assistant", json!("早先的回复")),
        json!({ "type": "user", "uuid": "u-9", "message": { "role": "user", "content": "问题" } }).to_string(),
        line("a2", "assistant", json!("后来的回复")),
    ]
    .join("\n");
    // 模拟「只读文件尾部」：切掉第一行
    let tail = full.split_once('\n').unwrap().1.to_owned();
    let all = parse_messages(&full, usize::MAX);
    let recent = parse_messages(&tail, usize::MAX);
    assert_eq!(recent[0].id, "u-9");
    assert_eq!(all[1].id, "u-9");
    // 用尾部窗口拿到的锚点去整文件里翻页 → 得到它之前的那一条，不是文件开头之外的空
    let prev = messages_before(&all, 40, &recent[0].id);
    let ids: Vec<&str> = prev.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["a1"]);
}

/// 单次条数上限：0 取默认，超大值封顶（远程端可传任意值）
#[test]
fn Transcript_ClampLimit_012() {
    assert_eq!(clamp_limit(0), 40);
    assert_eq!(clamp_limit(50), 50);
    assert_eq!(clamp_limit(usize::MAX), 200);
}

/// 孤儿输出自成一块，不吸收后面的完整调用；未闭合的 system-reminder 不吞正文；
/// 贴 HTML 的用户消息不折叠；系统内容去掉 ANSI 颜色码
#[test]
fn Transcript_ParseMessages_审核修正_013() {
    let text = [
        line("u0", "user", json!([{ "type": "tool_result", "tool_use_id": "cut", "content": "孤儿" }])),
        line("a1", "assistant", json!([{ "type": "tool_use", "id": "t5", "name": "Bash", "input": { "command": "ls" } }])),
        line("u1", "user", json!([{ "type": "tool_result", "tool_use_id": "t5", "content": "r5" }])),
        line("u2", "user", "<system-reminder>引用了这个标签但没闭合\n后面是我的正文"),
        line("u3", "user", "<div class=\"x\">这段 HTML 是我贴给你看的</div>"),
        json!({ "type": "user", "uuid": "n-1", "message": { "role": "user", "content": "<task-notification>\u{1b}[2m<task-id>5</task-id>\u{1b}[22m</task-notification>" } }).to_string(),
    ]
    .join("\n");
    let msgs = parse_messages(&text, 40);
    let roles: Vec<&str> = msgs.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, vec!["tool_result", "assistant", "user", "user", "system"]);
    // 孤儿一块、完整调用另一块（各自带自己的输出）
    let tools = &msgs[1].blocks[0].children.as_ref().unwrap();
    assert_eq!(msgs[1].blocks[0].title, "1");
    assert_eq!(tools[0].result.as_deref(), Some("r5"));
    assert!(msgs[2].blocks[0].text.contains("后面是我的正文"));
    assert_eq!(msgs[3].blocks[0].kind, "text");
    let note = &msgs[4].blocks[0].text;
    assert!(!note.contains('\u{1b}'));
    assert!(note.contains("<task-id>5</task-id>"));
}
