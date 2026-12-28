use serde_json::json;

use crate::store::{
    expand_env_vars, extract_md_description, extract_session_name, infer_server_type,
    merge_json_values, parse_agents_list_output, parse_mcp_server_entry, parse_skill_description,
    parse_timestamp, search_session_messages_in_dirs, search_session_messages_in_dirs_mode,
    set_agent_enabled_in,
    set_mcp_server_enabled_in, set_skill_enabled_in, AgentInfo,
};

use std::collections::HashMap;

// ==================== merge_json_values ====================

// object 合并：新增 key 保留双方、同 key 被 updates 覆盖、空 updates 原样返回
// 真值来源：JSON merge patch 规则（RFC 7396）的手算字面量
#[test]
fn MergeJson_ObjectCases_001() {
    for (base, updates, want) in [
        (json!({"a": 1}), json!({"b": 2}), json!({"a": 1, "b": 2})),
        (json!({"a": 1}), json!({"a": 2}), json!({"a": 2})),
        (json!({"a": 1}), json!({}), json!({"a": 1})),
    ] {
        let got = merge_json_values(base.clone(), updates.clone());
        assert_eq!(got, want, "base {:?} updates {:?}", base, updates);
    }
}

// null 值 update 删除 base 中对应的 key: merge({"a":1,"b":2}, {"a":null}) → {"b":2}
#[test]
fn MergeJson_NullDelete_001() {
    let base = json!({"a": 1, "b": 2});
    let updates = json!({"a": null});
    let result = merge_json_values(base, updates);
    assert_eq!(result.as_object().unwrap().len(), 1);
    assert_eq!(result["b"], 2);
    assert!(result.get("a").is_none());
}

// 非 object 的 updates 替换整个 base: merge({"a":1}, "text") → "text"
#[test]
fn MergeJson_PrimitiveReplace_001() {
    let base = json!({"a": 1});
    let updates = json!("text");
    let result = merge_json_values(base, updates);
    assert_eq!(result, json!("text"));
}

// ==================== parse_mcp_server_entry ====================

// 解析 stdio server：带 command/args/env
#[test]
fn ParseMcpEntry_StdioServer_001() {
    let config = json!({
        "command": "npx",
        "args": ["-y", "chrome-devtools-mcp@latest"],
        "env": { "CHROME_PATH": "/usr/bin/chrome" }
    });
    let result = parse_mcp_server_entry("chrome-devtools", &config, "user", None);
    assert!(result.is_some());
    let info = result.unwrap();
    assert_eq!(info.name, "chrome-devtools");
    assert_eq!(info.command.as_deref(), Some("npx"));
    assert_eq!(info.args.as_ref().unwrap().len(), 2);
    assert_eq!(info.args.as_ref().unwrap()[0], "-y");
    assert_eq!(info.env.as_ref().unwrap().get("CHROME_PATH").unwrap(), "/usr/bin/chrome");
    assert_eq!(info.server_type.as_deref(), Some("stdio"));
    assert_eq!(info.source_type, "user");
    assert!(info.url.is_none());
}

// 解析 HTTP server：带 url/headers
#[test]
fn ParseMcpEntry_HttpServer_001() {
    let config = json!({
        "type": "http",
        "url": "https://api.example.com/mcp",
        "headers": { "Authorization": "Bearer token123" }
    });
    let result = parse_mcp_server_entry("zread", &config, "user", None);
    assert!(result.is_some());
    let info = result.unwrap();
    assert_eq!(info.name, "zread");
    assert_eq!(info.url.as_deref(), Some("https://api.example.com/mcp"));
    assert_eq!(info.server_type.as_deref(), Some("http"));
    assert_eq!(info.headers.as_ref().unwrap().get("Authorization").unwrap(), "Bearer token123");
    assert!(info.command.is_none());
}

// 解析 SSE server：带 type:"sse"
#[test]
fn ParseMcpEntry_SseServer_001() {
    let config = json!({
        "type": "sse",
        "url": "https://mcp.example.com/sse"
    });
    let result = parse_mcp_server_entry("slack", &config, "project", None);
    assert!(result.is_some());
    let info = result.unwrap();
    assert_eq!(info.server_type.as_deref(), Some("sse"));
    assert_eq!(info.source_type, "project");
}

// 非对象配置返回 None
#[test]
fn ParseMcpEntry_NotObject_001() {
    let config = json!("just a string");
    let result = parse_mcp_server_entry("test", &config, "user", None);
    assert!(result.is_none());
}

// ==================== infer_server_type ====================

// server 类型推断：显式 type 原样透传、有 url 无 type → http、空对象/非对象 → stdio
// 真值来源：Claude Code MCP 配置约定（stdio 用 command，远程用 url + type）
#[test]
fn InferType_Cases_001() {
    for (config, want) in [
        (json!({ "command": "npx", "args": ["-y", "some-package"] }), "stdio"),
        (json!({ "type": "sse", "url": "https://example.com/sse" }), "sse"),
        (json!({ "type": "http", "url": "https://example.com/mcp" }), "http"),
        (json!({ "url": "https://example.com/mcp" }), "http"),
        (json!({}), "stdio"),
        (json!("string"), "stdio"),
    ] {
        let got = infer_server_type(&config);
        assert_eq!(got, want, "input {:?}", config);
    }
}

// ==================== expand_env_vars ====================

// 变量展开：extra_env 中的变量被替换、多个变量同时展开、未定义取 ${VAR:-default}、无变量原样
// 只用 extra_env，不碰进程级环境变量；真值为手算字面量
#[test]
fn ExpandEnvVars_ExtraEnvOnly_001() {
    let mut extra = HashMap::new();
    extra.insert("CLAUDE_PLUGIN_ROOT".to_string(), "C:/plugins/paper".to_string());
    extra.insert("CC_BOX_TEST_A".to_string(), "hello".to_string());
    extra.insert("CC_BOX_TEST_B".to_string(), "world".to_string());

    for (input, env, want) in [
        ("${CLAUDE_PLUGIN_ROOT}/sub", Some(&extra), "C:/plugins/paper/sub"),
        ("${CC_BOX_TEST_A}-${CC_BOX_TEST_B}", Some(&extra), "hello-world"),
        ("${NONEXISTENT_VAR:-fallback}", None, "fallback"),
        ("plain string", None, "plain string"),
    ] {
        let got = expand_env_vars(input, env);
        assert_eq!(got, want, "input {:?}", input);
    }
}

// plugin scope 中 CLAUDE_PLUGIN_ROOT 被展开到 args
#[test]
fn ParseMcpEntry_PluginEnvExpand_001() {
    let config = json!({
        "command": "uv",
        "args": ["run", "--directory", "${CLAUDE_PLUGIN_ROOT}/paper-search", "mcp_server.py"]
    });
    let mut extra = HashMap::new();
    extra.insert("CLAUDE_PLUGIN_ROOT".to_string(), "C:/plugins/paper-tool".to_string());
    let result = parse_mcp_server_entry("plugin:paper-tool:paper", &config, "plugin", Some(&extra));
    assert!(result.is_some());
    let info = result.unwrap();
    let args = info.args.unwrap();
    assert_eq!(args[2], "C:/plugins/paper-tool/paper-search");
}

// ==================== parse_agents_list_output ====================

// 解析 Built-in agents 段，source_type 为 builtin
#[test]
fn ParseAgents_Builtin_001() {
    let input = "Built-in agents:\n  claude-code-guide · haiku\n  Explore · inherit";
    let mut agents: Vec<AgentInfo> = Vec::new();
    parse_agents_list_output(input, &mut agents);
    assert!(!agents.is_empty());
    let builtin_agents: Vec<&AgentInfo> = agents
        .iter()
        .filter(|a| a.source_type == "builtin")
        .collect();
    assert!(builtin_agents.len() >= 2);
    assert_eq!(builtin_agents[0].name, "claude-code-guide");
    assert_eq!(builtin_agents[0].model.as_deref(), Some("haiku"));
}

// 解析 Plugin agents 段，source_type 为 plugin
#[test]
fn ParseAgents_Plugin_001() {
    let input = "Plugin agents:\n  paper-tool:paper-search · inherit";
    let mut agents: Vec<AgentInfo> = Vec::new();
    parse_agents_list_output(input, &mut agents);
    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0].source_type, "plugin");
    assert_eq!(agents[0].name, "paper-tool:paper-search");
}

// ==================== extract_md_description ====================

// YAML frontmatter 中有 description 字段时提取其值
#[test]
fn ExtractMd_Frontmatter_001() {
    let content = "---\ndescription: This is a skill\n---\n# Skill Title\nBody text";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("test.md");
    std::fs::write(&file_path, content).unwrap();
    let result = extract_md_description(&file_path);
    assert!(result.is_some());
    assert_eq!(result.unwrap(), "This is a skill");
}

// 无 frontmatter 时取第一个非空非标题行作为描述
#[test]
fn ExtractMd_BodyFallback_001() {
    let content = "# Title\n\nFirst body line is the description\nMore text";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("test.md");
    std::fs::write(&file_path, content).unwrap();
    let result = extract_md_description(&file_path);
    assert!(result.is_some());
    assert_eq!(result.unwrap(), "First body line is the description");
}

// frontmatter 长描述完整返回，不截断不加省略号
#[test]
fn ExtractMd_FrontmatterLongDesc_001() {
    let long_desc: String = "x".repeat(250);
    let content = format!("---\ndescription: {}\n---\nBody", long_desc);
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("test.md");
    std::fs::write(&file_path, content).unwrap();
    let result = extract_md_description(&file_path).unwrap();
    assert_eq!(result, long_desc);
}

// 空内容返回 "No description"
#[test]
fn ExtractMd_EmptyContent_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("test.md");
    std::fs::write(&file_path, "").unwrap();
    let result = extract_md_description(&file_path);
    assert!(result.is_some());
    assert_eq!(result.unwrap(), "No description");
}

// ==================== parse_skill_description ====================

// frontmatter 中 description 字段完整返回
#[test]
fn ParseSkill_Frontmatter_001() {
    let content = "---\ndescription: Build skill\n---\n# Title\nBody";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("SKILL.md");
    std::fs::write(&file_path, content).unwrap();
    let result = parse_skill_description(&file_path).unwrap();
    assert_eq!(result, "Build skill");
}

// 无 frontmatter 时取正文第一行非空非标题行
#[test]
fn ParseSkill_BodyFallback_001() {
    let content = "# Title\n\nFirst body line\nMore text";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("SKILL.md");
    std::fs::write(&file_path, content).unwrap();
    let result = parse_skill_description(&file_path).unwrap();
    assert_eq!(result, "First body line");
}

// frontmatter 长描述完整返回不截断
#[test]
fn ParseSkill_FrontmatterLongDesc_001() {
    let long_desc: String = "y".repeat(300);
    let content = format!("---\ndescription: {}\n---\nBody", long_desc);
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("SKILL.md");
    std::fs::write(&file_path, content).unwrap();
    let result = parse_skill_description(&file_path).unwrap();
    assert_eq!(result, long_desc);
}

// 折叠块标量 `>-`：多行合并为单行（用户实测 SKILL.md 曾把描述解析成 ">-"）
#[test]
fn ParseSkill_BlockScalarFold_001() {
    let content = "---\nname: nature\ndescription: >-\n  Search academic papers across\n  multiple sources.\nmodel: sonnet\n---\nBody";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("SKILL.md");
    std::fs::write(&file_path, content).unwrap();
    let result = parse_skill_description(&file_path).unwrap();
    assert_eq!(result, "Search academic papers across multiple sources.");
}

// 字面量块标量 `|`：保留行间换行
#[test]
fn ParseSkill_BlockScalarLiteral_001() {
    let content = "---\ndescription: |\n  第一行\n  第二行\n---\nBody";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("SKILL.md");
    std::fs::write(&file_path, content).unwrap();
    let result = parse_skill_description(&file_path).unwrap();
    assert_eq!(result, "第一行\n第二行");
}

// 单/双引号包裹的 descrption 去掉引号
#[test]
fn ParseSkill_QuotedDescription_001() {
    let content = "---\ndescription: \"quoted value\"\n---\nBody";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("SKILL.md");
    std::fs::write(&file_path, content).unwrap();
    let result = parse_skill_description(&file_path).unwrap();
    assert_eq!(result, "quoted value");
}

// extract_md_description 同样支持块标量（plugin 里的 md 共用该解析）
#[test]
fn ExtractMd_BlockScalar_001() {
    let content = "---\ndescription: >-\n  folded line one\n  folded line two\n---\nBody";
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("cmd.md");
    std::fs::write(&file_path, content).unwrap();
    let result = extract_md_description(&file_path).unwrap();
    assert_eq!(result, "folded line one folded line two");
}

// ==================== parse_timestamp ====================

// 有效 ISO 8601 时间戳解析为准确的毫秒值（2024-01-15T10:30:00Z = 1705314600000）
#[test]
fn ParseTimestamp_ValidIso_001() {
    let result = parse_timestamp("2024-01-15T10:30:00Z");
    assert_eq!(result, 1705314600000);
}

// 无法解析的时间戳（非法字符串、空串）返回 0，不 panic
#[test]
fn ParseTimestamp_Invalid_001() {
    for input in ["not-a-date", ""] {
        let got = parse_timestamp(input);
        assert_eq!(got, 0, "input {:?}", input);
    }
}

// ==================== extract_session_name ====================

// 多条用户消息时返回第一条有效消息，而非最后一条
#[test]
fn ExtractSessionName_FirstUserMessage_001() {
    let lines = vec![
        r#"{"type":"user","message":{"content":"First prompt here"},"isMeta":false}"#,
        r#"{"type":"assistant","message":{"content":"response"}}"#,
        r#"{"type":"user","message":{"content":"Second prompt here"},"isMeta":false}"#,
        r#"{"type":"user","message":{"content":"Third prompt here"},"isMeta":false}"#,
    ];
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("session.jsonl");
    std::fs::write(&file_path, lines.join("\n")).unwrap();
    let result = extract_session_name(&file_path);
    assert_eq!(result, "First prompt here");
}

// custom-title 优先级高于用户消息
#[test]
fn ExtractSessionName_CustomTitlePriority_001() {
    let lines = vec![
        r#"{"type":"user","message":{"content":"User message"},"isMeta":false}"#,
        r#"{"type":"custom-title","customTitle":"My Custom Title"}"#,
    ];
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("session.jsonl");
    std::fs::write(&file_path, lines.join("\n")).unwrap();
    let result = extract_session_name(&file_path);
    assert_eq!(result, "My Custom Title");
}

// isMeta=true 的消息被过滤，不作为名称
#[test]
fn ExtractSessionName_SkipMeta_001() {
    let lines = vec![
        r#"{"type":"user","message":{"content":"meta prompt"},"isMeta":true}"#,
        r#"{"type":"user","message":{"content":"real prompt"},"isMeta":false}"#,
    ];
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("session.jsonl");
    std::fs::write(&file_path, lines.join("\n")).unwrap();
    let result = extract_session_name(&file_path);
    assert_eq!(result, "real prompt");
}

// 以 < 开头的系统注入消息被过滤
#[test]
fn ExtractSessionName_SkipSystemInject_001() {
    let lines = vec![
        r#"{"type":"user","message":{"content":"<system-reminder>some system text</system-reminder>"},"isMeta":false}"#,
        r#"{"type":"user","message":{"content":"actual user message"},"isMeta":false}"#,
    ];
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("session.jsonl");
    std::fs::write(&file_path, lines.join("\n")).unwrap();
    let result = extract_session_name(&file_path);
    assert_eq!(result, "actual user message");
}

// 超过 50 字符的消息被截断并加省略号
#[test]
fn ExtractSessionName_TruncateLong_001() {
    let long_msg: String = "a".repeat(260);
    let lines = vec![format!(
        r#"{{"type":"user","message":{{"content":"{}"}},"isMeta":false}}"#,
        long_msg
    )];
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("session.jsonl");
    std::fs::write(&file_path, lines.join("\n")).unwrap();
    let result = extract_session_name(&file_path);
    // CLI 同路径：截断 200 字符 + '…'（extractFirstPromptFromHead）
    assert_eq!(result.chars().count(), 201);
    assert!(result.ends_with('…'));
}

// 无用户消息也无 custom-title 时返回 "Unnamed session"
#[test]
fn ExtractSessionName_NoMessages_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("session.jsonl");
    std::fs::write(&file_path, "").unwrap();
    let result = extract_session_name(&file_path);
    assert_eq!(result, "Unnamed session");
}

// ==================== find_valid_plugin_path / resolve_marketplace_plugin_path ====================
// 全部走临时目录 fixture，不依赖本机 ~/.claude

/// 构造 marketplace fixture，返回 (tempdir, .claude 目录, marketplace installLocation)：
/// root/.claude/plugins/known_marketplaces.json → {"test-mp": {"installLocation": <mp>}}
/// <mp>/.claude-plugin/marketplace.json → local-plugin(字符串 source) + obj-plugin(对象 source)
/// <mp>/plugins/local-plugin、<mp>/plugins/obj-plugin、root/cache-dir/plugin-cache 目录存在
fn build_marketplace_fixture() -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let root = tempfile::tempdir().unwrap();
    let claude_dir = root.path().join(".claude");
    let mp_dir = root.path().join("mp");
    std::fs::create_dir_all(claude_dir.join("plugins")).unwrap();
    std::fs::create_dir_all(mp_dir.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(mp_dir.join("plugins").join("local-plugin")).unwrap();
    std::fs::create_dir_all(mp_dir.join("plugins").join("obj-plugin")).unwrap();
    std::fs::create_dir_all(root.path().join("cache-dir").join("plugin-cache")).unwrap();

    let marketplace_json = serde_json::json!({
        "plugins": [
            { "name": "local-plugin", "source": "./plugins/local-plugin" },
            { "name": "obj-plugin", "source": { "source": "./plugins/obj-plugin" } }
        ]
    });
    std::fs::write(
        mp_dir.join(".claude-plugin").join("marketplace.json"),
        marketplace_json.to_string(),
    )
    .unwrap();

    let known = serde_json::json!({
        "test-mp": { "installLocation": mp_dir.to_string_lossy() }
    });
    std::fs::write(
        claude_dir.join("plugins").join("known_marketplaces.json"),
        known.to_string(),
    )
    .unwrap();

    (root, claude_dir, mp_dir)
}

// Step 1：cache 路径存在时原样返回，不查 marketplace
#[test]
fn FindPlugin_Step1CacheExists_001() {
    let (root, claude_dir, _mp) = build_marketplace_fixture();
    let cache = root.path().join("cache-dir").join("plugin-cache");
    let result =
        crate::store::find_valid_plugin_path_in(cache.to_str().unwrap(), "local-plugin@test-mp", &claude_dir);
    assert_eq!(result.unwrap(), cache.to_string_lossy());
}

// Step 2：cache 不存在时回退 marketplace，source 为字符串形式与对象形式都要解析到真实存在的插件目录
// 期望只看「路径存在 + 末级目录名 = 插件名」（marketplace.json 里写定的目录），不拼路径
#[test]
fn FindPlugin_Step2SourceForms_001() {
    for (cache_suffix, plugin_id) in [
        ("local-plugin", "local-plugin@test-mp"),
        ("obj-plugin", "obj-plugin@test-mp"),
    ] {
        let (_root, claude_dir, _mp) = build_marketplace_fixture();
        let cache = format!("Z:\\nonexistent\\cache\\{}", cache_suffix);
        let got = crate::store::find_valid_plugin_path_in(&cache, plugin_id, &claude_dir)
            .unwrap_or_else(|| panic!("{} → 未解析到插件目录", plugin_id));
        let path = std::path::Path::new(&got);
        assert!(path.exists(), "{} → {:?}", plugin_id, got);
        assert_eq!(
            path.file_name().and_then(|n| n.to_str()),
            Some(cache_suffix),
            "{} → {:?}",
            plugin_id,
            got
        );
    }
}

// cache 不存在且 plugin 不在 marketplace 中时返回 None
#[test]
fn FindPlugin_NoFallback_001() {
    let (_root, claude_dir, _mp) = build_marketplace_fixture();
    let result = crate::store::find_valid_plugin_path_in(
        "Z:\\nonexistent\\cache\\ghost",
        "ghost@test-mp",
        &claude_dir,
    );
    assert!(result.is_none());
}

// plugin_id 无 @ 分隔时返回 None（known_marketplaces.json 存在，真正走到格式校验分支）
#[test]
fn ResolveMarketplace_BadFormat_001() {
    let (_root, claude_dir, _mp) = build_marketplace_fixture();
    let result = crate::store::resolve_marketplace_plugin_path_in(&claude_dir, "no-at-sign");
    assert!(result.is_none());
}

// known_marketplaces.json 缺失时返回 None
#[test]
fn ResolveMarketplace_NoKnownFile_001() {
    let empty = tempfile::tempdir().unwrap();
    let result = crate::store::resolve_marketplace_plugin_path_in(empty.path(), "local-plugin@test-mp");
    assert!(result.is_none());
}

// ==================== search_session_messages_in_dirs ====================

// 构造一行 JSONL 消息（user/assistant，content 为 string）。
// 带上 role：真实 transcript 的消息行一定有它，搜索按它筛消息行
fn build_jsonl_line(msg_type: &str, content: &str) -> String {
    format!(r#"{{"type":"{}","message":{{"role":"{}","content":"{}"}}}}"#, msg_type, msg_type, content)
}

// 构造一行 content 为块数组的消息（助手回复、带 tool_use/tool_result 块的消息都是这种形态）
fn build_jsonl_blocks_line(msg_type: &str, blocks: &serde_json::Value) -> String {
    json!({"type": msg_type, "message": {"role": msg_type, "content": blocks}}).to_string()
}

// 单文件单消息按 query 匹配，返回 snippet
#[test]
fn SearchSession_BasicMatch_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("session-abc.jsonl");
    std::fs::write(
        &file_path,
        format!("{}\n", build_jsonl_line("user", "hello world")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "hello", 10);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].session_id, "session-abc");
    assert!(results[0].snippet.contains("hello"));
}

// 大小写不敏感匹配
#[test]
fn SearchSession_CaseInsensitive_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("s1.jsonl");
    std::fs::write(
        &file_path,
        format!("{}\n", build_jsonl_line("assistant", "Hello WORLD")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "HELLO", 10);
    assert_eq!(results.len(), 1);
    assert!(results[0].snippet.to_lowercase().contains("hello"));
}

// 超过 200 行的文件，老消息（前 200 行之外）也能被匹配
#[test]
fn SearchSession_LongFile_OldMessage_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("long.jsonl");

    // 前 250 行是不匹配的填充，第 1 行（最老）才是目标
    let mut content = String::new();
    content.push_str(&format!("{}\n", build_jsonl_line("user", "TARGET_KEYWORD_HERE")));
    for i in 0..250 {
        content.push_str(&format!("{}\n", build_jsonl_line("assistant", &format!("filler {}", i))));
    }
    std::fs::write(&file_path, content).unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "TARGET_KEYWORD", 10);
    assert_eq!(results.len(), 1, "old message outside newest 200 lines should be matched");
    assert!(results[0].snippet.contains("TARGET_KEYWORD"));
}

// 同一文件多条匹配，snippet 取最新（最末尾的匹配）
#[test]
fn SearchSession_LatestMatchFirst_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("multi.jsonl");
    let mut content = String::new();
    content.push_str(&format!("{}\n", build_jsonl_line("user", "KEYWORD old match")));
    content.push_str(&format!("{}\n", build_jsonl_line("assistant", "no match here")));
    content.push_str(&format!("{}\n", build_jsonl_line("user", "KEYWORD new match")));
    std::fs::write(&file_path, content).unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "KEYWORD", 10);
    assert_eq!(results.len(), 1);
    assert!(results[0].snippet.contains("new match"));
    assert!(!results[0].snippet.contains("old match"));
}

// agent- 开头的文件被跳过
#[test]
fn SearchSession_AgentFilesSkipped_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("agent-sub.jsonl"),
        format!("{}\n", build_jsonl_line("user", "secret keyword")),
    )
    .unwrap();
    std::fs::write(
        dir.path().join("normal.jsonl"),
        format!("{}\n", build_jsonl_line("user", "no match")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "secret", 10);
    assert_eq!(results.len(), 0, "agent-* files must be skipped");
}

// limit 截断生效
#[test]
fn SearchSession_LimitApplied_001() {
    let dir = tempfile::tempdir().unwrap();
    for i in 0..5 {
        std::fs::write(
            dir.path().join(format!("s{}.jsonl", i)),
            format!("{}\n", build_jsonl_line("user", "shared keyword")),
        )
        .unwrap();
    }

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "shared", 3);
    assert_eq!(results.len(), 3);
}

// 非 .jsonl / .txt 文件被忽略
#[test]
fn SearchSession_NonJsonlIgnored_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("notes.md"),
        format!("{}\n", build_jsonl_line("user", "keyword in md")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "keyword", 10);
    assert_eq!(results.len(), 0);
}

// content 为块数组的消息（助手回复一律如此）必须可搜到
#[test]
fn SearchSession_ArrayContentMatched_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("multi-modal.jsonl");
    std::fs::write(
        &file_path,
        format!(
            "{}\n{}\n",
            build_jsonl_blocks_line("user", &json!([{"type": "text", "text": "fix login"}])),
            build_jsonl_blocks_line("assistant", &json!([{"type": "text", "text": "Done, TOKEN_IN_REPLY."}])),
        ),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "token_in_reply", 10);
    assert_eq!(results.len(), 1, "assistant array-content message should match");
    assert!(results[0].snippet.contains("TOKEN_IN_REPLY"));
}

// 关键词只出现在 tool_result / tool_use 里：不算命中（否则搜 Edit 会命中所有会话）
#[test]
fn SearchSession_ToolBlocksNotMatched_001() {
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("tools.jsonl");
    std::fs::write(
        &file_path,
        format!(
            "{}\n{}\n",
            build_jsonl_blocks_line(
                "assistant",
                &json!([{"type": "tool_use", "name": "Edit", "input": {"file_path": "UNIQUE_FILE_X.ts"}}]),
            ),
            build_jsonl_blocks_line(
                "user",
                &json!([{"type": "tool_result", "content": "UNIQUE_FILE_X.ts written"}]),
            ),
        ),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "UNIQUE_FILE_X", 10);
    assert_eq!(results.len(), 0, "tool_use/tool_result blocks must not be searched");
}

// 首行 isSidechain:true 的子代理会话不进结果（与历史列表规则一致）
#[test]
fn SearchSession_SidechainSkipped_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("sub.jsonl"),
        format!(
            r#"{{"parentUuid":null,"isSidechain":true,"type":"user","message":{{"role":"user","content":"sidechain keyword"}}}}"#
        ),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "sidechain", 10);
    assert_eq!(results.len(), 0, "sidechain sessions must be skipped");
}

// .txt 不是 transcript，读了也不会命中，应直接跳过
#[test]
fn SearchSession_TxtSkipped_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("notes.txt"), "keyword in txt").unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "keyword", 10);
    assert_eq!(results.len(), 0, ".txt files must be skipped");
}

// 关键词含非 ASCII 的大小写字母时字节预筛不可靠（to_ascii_lowercase 不处理），须回退到 Unicode 小写比较
#[test]
fn SearchSession_NonAsciiCaseFallback_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("acc.jsonl"),
        format!("{}\n", build_jsonl_line("user", "Voilà le RÉSUMÉ du jour")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "résumé", 10);
    assert_eq!(results.len(), 1, "non-ASCII case-insensitive match should work");
}

// 中文关键词（非 ASCII 但无大小写）照常走预筛并命中
#[test]
fn SearchSession_ChineseKeyword_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("zh.jsonl"),
        format!("{}\n", build_jsonl_line("assistant", "已经修好登录问题")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "登录", 10);
    assert_eq!(results.len(), 1);
    assert!(results[0].snippet.contains("登录"));
}

// 关键词含引号/反斜杠：JSON 原文里被转义，预筛不可靠，须回退且不 panic
#[test]
fn SearchSession_EscapedCharQuery_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("q.jsonl"),
        // 解析后正文为：he said "hi"\n ok
        format!(
            r#"{{"type":"user","message":{{"role":"user","content":"he said \"hi\" ok"}}}}"#
        ),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "\"hi\"", 10);
    assert_eq!(results.len(), 1, "query containing an escaped quote should match after JSON parse");
}

// 有 message 但没有 role 标记的行不是消息行，不参与匹配
#[test]
fn SearchSession_NoRoleLineIgnored_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("norole.jsonl"),
        format!("{}\n", r#"{"type":"summary","summary":"NOROLE_KEYWORD","message":{"content":"x"}}"#),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs(&dirs, "/proj", "NOROLE_KEYWORD", 10);
    assert_eq!(results.len(), 0);
}

// 正则模式：alternation 命中多种写法，不区分大小写；片段为命中处附近文本
#[test]
fn SearchSession_RegexAlternation_001() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("re.jsonl"),
        format!("{}\n", build_jsonl_line("assistant", "switched to ConPTY on windows")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs_mode(&dirs, "/proj", "conpty|winpty", 10, true);
    assert_eq!(results.len(), 1);
    assert!(results[0].snippet.contains("ConPTY"));
}

// 正则模式下字面量关键词里的特殊字符按模式解释：同一关键词，普通模式命中、正则模式不命中
#[test]
fn SearchSession_RegexVsLiteral_002() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("paren.jsonl"),
        format!("{}\n", build_jsonl_line("user", "value is (x) here")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let literal = search_session_messages_in_dirs(&dirs, "/proj", "(x)", 10);
    assert_eq!(literal.len(), 1, "literal mode matches the parentheses verbatim");
    // 正则 (x) 匹配的是 "x"，而正文没有单独的 x
    let regex = search_session_messages_in_dirs_mode(&dirs, "/proj", "y(x)", 10, true);
    assert_eq!(regex.len(), 0, "regex mode interprets parentheses as a group");
}

// 非法正则：返回空结果，不 panic
#[test]
fn SearchSession_RegexInvalid_003() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("bad.jsonl"),
        format!("{}\n", build_jsonl_line("user", "something")),
    )
    .unwrap();

    let dirs = vec![dir.path().to_path_buf()];
    let results = search_session_messages_in_dirs_mode(&dirs, "/proj", "(unclosed", 10, true);
    assert!(results.is_empty());
}

// ==================== set_skill_enabled_in ====================

// 禁用 skill：目录从 active 移到 disabled
#[test]
fn SetSkillEnabled_Disable_MovesDir_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    let skill_dir = active.path().join("deploy");
    std::fs::create_dir(&skill_dir).unwrap();
    std::fs::write(skill_dir.join("SKILL.md"), "---\ndescription: x\n---\n").unwrap();

    set_skill_enabled_in(active.path(), disabled.path(), "deploy", false).unwrap();

    assert!(!skill_dir.exists(), "active skill dir should be gone");
    assert!(
        disabled.path().join("deploy").join("SKILL.md").exists(),
        "disabled backup should exist"
    );
}

// 启用 skill：目录从 disabled 移回 active
#[test]
fn SetSkillEnabled_Enable_MovesBack_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    let backup = disabled.path().join("deploy");
    std::fs::create_dir(&backup).unwrap();
    std::fs::write(backup.join("SKILL.md"), "content").unwrap();

    set_skill_enabled_in(active.path(), disabled.path(), "deploy", true).unwrap();

    assert!(active.path().join("deploy").join("SKILL.md").exists());
    assert!(!backup.exists());
}

// 条目不存在时禁用/启用都 Err（禁用找不到 active 条目；启用找不到 disabled 备份）
#[test]
fn SetSkillEnabled_MissingEntry_Err() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    assert!(set_skill_enabled_in(active.path(), disabled.path(), "ghost", false).is_err());
    assert!(set_skill_enabled_in(active.path(), disabled.path(), "deploy", true).is_err());
}

// 目录被占用判定：Windows ACCESS_DENIED(5)/SHARING_VIOLATION(32) 为占用，
// 其余（跨卷 17/18、不存在等）不算（决定 disable 失败时的提示文案）
#[test]
fn SetSkillEnabled_BusyErrorClass_001() {
    let busy5 = std::io::Error::from_raw_os_error(5);
    let busy32 = std::io::Error::from_raw_os_error(32);
    let crossvol = std::io::Error::from_raw_os_error(17);
    let notfound = std::io::Error::from_raw_os_error(2);
    assert!(crate::store::is_dir_busy_error(&busy5));
    assert!(crate::store::is_dir_busy_error(&busy32));
    assert!(!crate::store::is_dir_busy_error(&crossvol));
    assert!(!crate::store::is_dir_busy_error(&notfound));
}

// rename 失败的错误消息必须带底层 os 原因（disabled 父路径被文件占据 →
// 路径非法）——不带原因时远程端只见 "Failed to disable skill 'x'" 无法排查
#[test]
fn SetSkillEnabled_Disable_ErrorIncludesCause_001() {
    let active = tempfile::tempdir().unwrap();
    // disabled 基路径是一个文件：dst = <file>/deploy 非法 → rename 失败
    let disabled_file = active.path().join("not-a-dir");
    std::fs::write(&disabled_file, "x").unwrap();
    let skill_dir = active.path().join("deploy");
    std::fs::create_dir(&skill_dir).unwrap();

    let err = set_skill_enabled_in(active.path(), &disabled_file, "deploy", false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("deploy"), "消息应含 skill 名: {}", err);
    assert!(err.contains("os error"), "消息应含底层原因: {}", err);
}

// 关闭时备份位已有同名旧备份（历史残留 / 另一处同名的 skill）→ 以用户这次操作为准，
// 旧备份被 active 的内容覆盖，不报错
#[test]
fn SetSkillEnabled_Disable_覆盖同名旧备份_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::fs::create_dir(active.path().join("deploy")).unwrap();
    std::fs::write(active.path().join("deploy").join("SKILL.md"), "new").unwrap();
    std::fs::create_dir(disabled.path().join("deploy")).unwrap();
    std::fs::write(disabled.path().join("deploy").join("SKILL.md"), "old").unwrap();
    // 旧备份里多出来的文件不保留：备份位整体就是 active 那一份
    std::fs::write(disabled.path().join("deploy").join("stale.md"), "stale").unwrap();

    set_skill_enabled_in(active.path(), disabled.path(), "deploy", false).unwrap();

    assert!(!active.path().join("deploy").exists());
    assert_eq!(std::fs::read_to_string(disabled.path().join("deploy").join("SKILL.md")).unwrap(), "new");
    assert!(!disabled.path().join("deploy").join("stale.md").exists());
}

// 启用时 active 已有同名 → 被启用（备份）的那一份覆盖 active，不报错
#[test]
fn SetSkillEnabled_Enable_覆盖active同名_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::fs::create_dir(active.path().join("deploy")).unwrap();
    std::fs::write(active.path().join("deploy").join("SKILL.md"), "old").unwrap();
    std::fs::create_dir(disabled.path().join("deploy")).unwrap();
    std::fs::write(disabled.path().join("deploy").join("SKILL.md"), "new").unwrap();

    set_skill_enabled_in(active.path(), disabled.path(), "deploy", true).unwrap();

    assert!(!disabled.path().join("deploy").exists());
    assert_eq!(std::fs::read_to_string(active.path().join("deploy").join("SKILL.md")).unwrap(), "new");
}

// 路径穿越 → Err
#[test]
fn SetSkillEnabled_PathTraversal_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();

    let r1 = set_skill_enabled_in(active.path(), disabled.path(), "../escape", false);
    let r2 = set_skill_enabled_in(active.path(), disabled.path(), "a/b", false);
    let r3 = set_skill_enabled_in(active.path(), disabled.path(), "a\\b", false);

    assert!(r1.is_err());
    assert!(r2.is_err());
    assert!(r3.is_err());
}

// ==================== set_agent_enabled_in ====================

// 禁用 agent：文件从 active 移到 disabled
#[test]
fn SetAgentEnabled_Disable_MovesFile_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::fs::write(active.path().join("reviewer.md"), "content").unwrap();

    set_agent_enabled_in(active.path(), disabled.path(), "reviewer", false).unwrap();

    assert!(!active.path().join("reviewer.md").exists());
    assert!(disabled.path().join("reviewer.md").exists());
}

// 启用 agent：文件从 disabled 移回 active
#[test]
fn SetAgentEnabled_Enable_MovesBack_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::fs::write(disabled.path().join("reviewer.md"), "content").unwrap();

    set_agent_enabled_in(active.path(), disabled.path(), "reviewer", true).unwrap();

    assert!(active.path().join("reviewer.md").exists());
    assert!(!disabled.path().join("reviewer.md").exists());
}

// 禁用不存在的 agent → Err
#[test]
fn SetAgentEnabled_Disable_NotFound_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    let r = set_agent_enabled_in(active.path(), disabled.path(), "ghost", false);
    assert!(r.is_err());
}

// 重复禁用 → Err
// 关闭时备份位已有同名旧备份 → 覆盖（以用户这次操作为准），不报错
#[test]
fn SetAgentEnabled_Disable_覆盖同名旧备份_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::fs::write(active.path().join("reviewer.md"), "new").unwrap();
    std::fs::write(disabled.path().join("reviewer.md"), "old").unwrap();

    set_agent_enabled_in(active.path(), disabled.path(), "reviewer", false).unwrap();

    assert!(!active.path().join("reviewer.md").exists());
    assert_eq!(std::fs::read_to_string(disabled.path().join("reviewer.md")).unwrap(), "new");
}

// 启用时 active 已有同名 → 被启用的那一份覆盖 active，不报错
#[test]
fn SetAgentEnabled_Enable_覆盖active同名_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::fs::write(active.path().join("reviewer.md"), "old").unwrap();
    std::fs::write(disabled.path().join("reviewer.md"), "new").unwrap();

    set_agent_enabled_in(active.path(), disabled.path(), "reviewer", true).unwrap();

    assert!(!disabled.path().join("reviewer.md").exists());
    assert_eq!(std::fs::read_to_string(active.path().join("reviewer.md")).unwrap(), "new");
}

// 路径穿越 → Err
#[test]
fn SetAgentEnabled_PathTraversal_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();

    let r = set_agent_enabled_in(active.path(), disabled.path(), "../escape", false);
    assert!(r.is_err());
}

// 列表用 frontmatter name，文件名可与它不同：禁用/启用都必须找到真实文件
// 并按原文件名往返（否则报 not found，开关"无效"）
#[test]
fn SetAgentEnabled_FrontmatterNameDiffers_RoundTrip_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::fs::write(
        active.path().join("reviewer.md"),
        "---\nname: code-reviewer\ndescription: x\n---\n",
    )
    .unwrap();

    set_agent_enabled_in(active.path(), disabled.path(), "code-reviewer", false).unwrap();
    assert!(!active.path().join("reviewer.md").exists());
    assert!(
        disabled.path().join("reviewer.md").exists(),
        "禁用后应保留原文件名"
    );

    set_agent_enabled_in(active.path(), disabled.path(), "code-reviewer", true).unwrap();
    assert!(active.path().join("reviewer.md").exists());
    assert!(!disabled.path().join("reviewer.md").exists());
}

// frontmatter 名与别的文件名撞车：必须按 frontmatter 身份移动，不能直查文件名
#[test]
fn SetAgentEnabled_FrontmatterCollision_MovesCorrectFile_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    // foo.md 的 frontmatter name 是 bar；bar.md 的 frontmatter name 是 baz
    std::fs::write(
        active.path().join("foo.md"),
        "---\nname: bar\ndescription: x\n---\n",
    )
    .unwrap();
    std::fs::write(
        active.path().join("bar.md"),
        "---\nname: baz\ndescription: y\n---\n",
    )
    .unwrap();

    set_agent_enabled_in(active.path(), disabled.path(), "bar", false).unwrap();

    assert!(
        disabled.path().join("foo.md").exists(),
        "应移动 frontmatter 名为 bar 的 foo.md"
    );
    assert!(
        active.path().join("bar.md").exists(),
        "frontmatter 名为 baz 的 bar.md 不能被移动"
    );
}

// 多个文件声明同一 frontmatter 名 → 拒绝（不能静默挑一个移动）
#[test]
fn SetAgentEnabled_AmbiguousName_Rejected_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    for file in ["a.md", "b.md"] {
        std::fs::write(
            active.path().join(file),
            "---\nname: dup\ndescription: x\n---\n",
        )
        .unwrap();
    }

    let r = set_agent_enabled_in(active.path(), disabled.path(), "dup", false);
    assert!(r.is_err());
}

// 词法归一化：相对路径的前导 ".." 不能被后续 ".." 误折叠
#[test]
fn NormalizeLexical_RelativeParent_001() {
    use std::path::Path;

    for (input, expected) in [
        ("a/../../..", "../.."),
        ("a/b/../c", "a/c"),
        ("../a/..", ".."),
        ("./a/./b", "a/b"),
        ("/a/b/../../c", "/c"),
    ] {
        assert_eq!(
            crate::store::normalize_lexical(Path::new(input)),
            Path::new(expected),
            "input = {}",
            input
        );
    }
}

// ==================== 符号链接（相对链接）往返 ====================
//
// 回归：`~/.claude/skills/x -> ../../.agents/skills/x` 这类相对链接被 rename
// 搬进 disabled 目录后目标失效，备份既扫不到也恢复不了。

/// 构造 active/disabled 与链接目标：active 下的 `<name>` 是指向 `../../agents/<name>` 的相对链接
#[cfg(unix)]
fn setup_relative_symlink_skill() -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("agents").join("deploy");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("SKILL.md"), "---\ndescription: x\n---\n").unwrap();

    let active = root.path().join("claude").join("skills");
    let disabled = root.path().join("ccbox").join("disabled").join("skills");
    std::fs::create_dir_all(&active).unwrap();
    std::fs::create_dir_all(&disabled).unwrap();
    std::os::unix::fs::symlink("../../agents/deploy", active.join("deploy")).unwrap();
    (root, active, disabled)
}

#[cfg(unix)]
#[test]
fn SetSkillEnabled_SymlinkRelative_RoundTrip_001() {
    let (_root, active, disabled) = setup_relative_symlink_skill();

    set_skill_enabled_in(&active, &disabled, "deploy", false).unwrap();
    let moved = disabled.join("deploy");
    assert!(
        std::fs::symlink_metadata(&moved)
            .unwrap()
            .file_type()
            .is_symlink(),
        "禁用后应仍是符号链接（不能把目标目录整体搬走）"
    );
    assert!(
        moved.join("SKILL.md").exists(),
        "禁用后链接必须仍可解析（相对目标需按新位置重算）"
    );

    set_skill_enabled_in(&active, &disabled, "deploy", true).unwrap();
    assert!(active.join("deploy").join("SKILL.md").exists());
    assert!(!crate::store::path_entry_exists(&moved));
}

// 历史 bug 产物：disabled 里的断链相对链接仍能从 GUI 恢复。
// 链接文本原本相对 active 目录生成 → 恢复时按目标目录解析即修复。
#[cfg(unix)]
#[test]
fn SetSkillEnabled_BrokenBackup_Recoverable_001() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("agents").join("deploy");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("SKILL.md"), "x").unwrap();

    let active = root.path().join("claude").join("skills");
    let disabled = root.path().join("ccbox").join("disabled").join("skills");
    std::fs::create_dir_all(&active).unwrap();
    std::fs::create_dir_all(&disabled).unwrap();
    // 相对文本本应相对 active 解析，被搬进 disabled 后断链
    std::os::unix::fs::symlink("../../agents/deploy", disabled.join("deploy")).unwrap();
    assert!(crate::store::is_broken_symlink(&disabled.join("deploy")));

    set_skill_enabled_in(&active, &disabled, "deploy", true).unwrap();

    assert!(
        active.join("deploy").join("SKILL.md").exists(),
        "断链备份恢复后必须可解析"
    );
}

// 再次禁用时，目标位的断链残留直接覆盖（否则报 already disabled，开关无效）
#[cfg(unix)]
#[test]
fn SetSkillEnabled_Disable_ReplacesBrokenBackup_001() {
    let root = tempfile::tempdir().unwrap();
    let active = root.path().join("claude").join("skills");
    let disabled = root.path().join("ccbox").join("disabled").join("skills");
    std::fs::create_dir_all(active.join("deploy")).unwrap();
    std::fs::write(active.join("deploy").join("SKILL.md"), "x").unwrap();
    std::fs::create_dir_all(&disabled).unwrap();
    std::os::unix::fs::symlink("../../nowhere", disabled.join("deploy")).unwrap();

    set_skill_enabled_in(&active, &disabled, "deploy", false).unwrap();

    assert!(disabled.join("deploy").join("SKILL.md").exists());
}

// 祖先目录本身是符号链接（dotfiles/stow 常见）：相对链接必须按真实目录解析，
// 词法拼接会算出不存在的路径
#[cfg(unix)]
#[test]
fn SetSkillEnabled_SymlinkAncestor_RoundTrip_001() {
    let root = tempfile::tempdir().unwrap();
    // 真实布局：<root>/real/claude/skills + <root>/real/.agents/skills/deploy
    let real_claude = root.path().join("real").join("claude");
    let target = root
        .path()
        .join("real")
        .join(".agents")
        .join("skills")
        .join("deploy");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("SKILL.md"), "---\ndescription: x\n---\n").unwrap();
    std::fs::create_dir_all(real_claude.join("skills")).unwrap();

    // <root>/home/claude -> <root>/real/claude（配置目录本身是链接）
    let home = root.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::os::unix::fs::symlink(&real_claude, home.join("claude")).unwrap();
    let active = home.join("claude").join("skills");
    // 链接文本相对真实目录：real/claude/skills -> ../../.agents/skills/deploy
    std::os::unix::fs::symlink("../../.agents/skills/deploy", active.join("deploy")).unwrap();
    assert!(
        active.join("deploy").join("SKILL.md").exists(),
        "前置：链接应可解析"
    );

    let disabled = root.path().join("ccbox").join("disabled").join("skills");
    std::fs::create_dir_all(&disabled).unwrap();

    set_skill_enabled_in(&active, &disabled, "deploy", false).unwrap();
    assert!(
        disabled.join("deploy").join("SKILL.md").exists(),
        "祖先为符号链接时，禁用后链接仍须可解析"
    );

    set_skill_enabled_in(&active, &disabled, "deploy", true).unwrap();
    assert!(
        active.join("deploy").join("SKILL.md").exists(),
        "恢复后链接仍须可解析"
    );
}

// disabled 侧祖先目录也是符号链接时同样要按真实目录重算（与 src 侧对称）
#[cfg(unix)]
#[test]
fn SetSkillEnabled_SymlinkDstAncestor_RoundTrip_001() {
    let root = tempfile::tempdir().unwrap();
    let real = root.path().join("real");
    let target = real.join(".agents").join("skills").join("deploy");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("SKILL.md"), "x").unwrap();
    let active = real.join("claude").join("skills");
    std::fs::create_dir_all(&active).unwrap();
    std::os::unix::fs::symlink("../../.agents/skills/deploy", active.join("deploy")).unwrap();
    // <root>/ccbox -> <root>/real/ccbox（disabled 侧祖先为链接）
    std::fs::create_dir_all(real.join("ccbox").join("disabled").join("skills")).unwrap();
    std::os::unix::fs::symlink(real.join("ccbox"), root.path().join("ccbox")).unwrap();
    let disabled = root.path().join("ccbox").join("disabled").join("skills");

    set_skill_enabled_in(&active, &disabled, "deploy", false).unwrap();
    assert!(
        disabled.join("deploy").join("SKILL.md").exists(),
        "disabled 侧祖先为符号链接时链接仍须可解析"
    );

    set_skill_enabled_in(&active, &disabled, "deploy", true).unwrap();
    assert!(active.join("deploy").join("SKILL.md").exists());
}

// 启用时允许覆盖 active 侧的断链残留（该残留对列表不可见，否则永久阻塞恢复）
#[cfg(unix)]
#[test]
fn SetSkillEnabled_Enable_ReplacesBrokenActiveLeftover_001() {
    let active = tempfile::tempdir().unwrap();
    let disabled = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("../../nowhere", active.path().join("deploy")).unwrap();
    std::fs::create_dir_all(disabled.path().join("deploy")).unwrap();
    std::fs::write(disabled.path().join("deploy").join("SKILL.md"), "x").unwrap();

    set_skill_enabled_in(active.path(), disabled.path(), "deploy", true).unwrap();

    assert!(active.path().join("deploy").join("SKILL.md").exists());
}

// disabled 扫描必须列出断链（否则从列表消失，无法恢复）；描述为 None
#[cfg(unix)]
#[test]
fn ScanDisabledSkills_BrokenSymlink_Listed_001() {
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("../../nowhere", dir.path().join("deploy")).unwrap();

    let items = crate::store::scan_disabled_skills(dir.path());

    assert_eq!(items.len(), 1, "断链备份必须列出");
    assert_eq!(items[0].0, "deploy");
    assert!(items[0].1.is_none());
}

// active 扫描跳过断链（CLI 也加载不到），但正常相对链接必须可见
#[cfg(unix)]
#[test]
fn ScanActiveSkills_SymlinkVisibility_001() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("agents").join("deploy");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("SKILL.md"), "---\ndescription: ok\n---\n").unwrap();
    let active = root.path().join("claude").join("skills");
    std::fs::create_dir_all(&active).unwrap();
    std::os::unix::fs::symlink("../../agents/deploy", active.join("deploy")).unwrap();
    std::os::unix::fs::symlink("../../nowhere", active.join("broken")).unwrap();

    let items = crate::store::scan_active_skills(&active);

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].0, "deploy");
    assert_eq!(items[0].1.as_deref(), Some("ok"));
}

// ==================== set_mcp_server_enabled_in ====================

// 禁用 MCP：从 ~/.claude.json::mcpServers.<name> 剪切到 backup，其他字段保留
#[test]
fn SetMcpEnabled_Disable_CutsEntry_001() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();
    std::fs::write(
        &claude_json,
        r#"{
            "otherConfig": {"keepMe": true},
            "mcpServers": {
                "zread": {"type":"http","url":"https://x"},
                "other": {"command":"foo"}
            }
        }"#,
    )
    .unwrap();

    set_mcp_server_enabled_in(&claude_json, &disabled_dir, "zread", false).unwrap();

    // backup 文件含单条 server 配置
    let backup = std::fs::read_to_string(disabled_dir.join("zread.json")).unwrap();
    assert!(backup.contains("https://x"), "backup should contain url content");
    assert!(!backup.contains("\"other\""), "backup should only contain zread");

    // 主配置保留其他字段和其他 server
    let main = std::fs::read_to_string(&claude_json).unwrap();
    assert!(main.contains("\"keepMe\""), "other config must be preserved");
    assert!(main.contains("\"other\""), "other server must be preserved");
    assert!(!main.contains("zread"), "zread should be removed from main config");
}

// 启用 MCP：backup 内容贴回 mcpServers，backup 文件删除
#[test]
fn SetMcpEnabled_Enable_PastesBack_001() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();
    std::fs::write(
        &claude_json,
        r#"{"otherConfig":{"keepMe":true},"mcpServers":{"other":{"command":"foo"}}}"#,
    )
    .unwrap();
    std::fs::write(
        disabled_dir.join("zread.json"),
        r#"{"type":"http","url":"https://x"}"#,
    )
    .unwrap();

    set_mcp_server_enabled_in(&claude_json, &disabled_dir, "zread", true).unwrap();

    let main = std::fs::read_to_string(&claude_json).unwrap();
    assert!(main.contains("zread"), "zread should be back in main config");
    assert!(main.contains("https://x"), "zread config content should be intact");
    assert!(main.contains("\"keepMe\""), "other config preserved");
    assert!(main.contains("\"other\""), "other server preserved");
    assert!(!disabled_dir.join("zread.json").exists(), "backup file should be removed");
}

// 条目不存在时禁用/启用都 Err（禁用时主配置无该 server；启用时无备份文件）
#[test]
fn SetMcpEnabled_MissingEntry_Err() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();
    std::fs::write(&claude_json, r#"{"mcpServers":{"other":{"command":"x"}}}"#).unwrap();

    assert!(set_mcp_server_enabled_in(&claude_json, &disabled_dir, "ghost", false).is_err());
    assert!(set_mcp_server_enabled_in(&claude_json, &disabled_dir, "zread", true).is_err());
}

// 关闭时备份位已有同名旧备份 → 覆盖（以用户这次操作为准），不报错
#[test]
fn SetMcpEnabled_Disable_覆盖同名旧备份_001() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();
    std::fs::write(
        &claude_json,
        r#"{"mcpServers":{"zread":{"url":"new"}}}"#,
    )
    .unwrap();
    std::fs::write(disabled_dir.join("zread.json"), r#"{"url":"old"}"#).unwrap();

    set_mcp_server_enabled_in(&claude_json, &disabled_dir, "zread", false).unwrap();

    let root: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&claude_json).unwrap()).unwrap();
    assert!(root["mcpServers"].get("zread").is_none());
    let backup: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(disabled_dir.join("zread.json")).unwrap()).unwrap();
    assert_eq!(backup["url"], "new");
}

// 启用时主配置已有同名 → 被启用的备份覆盖主配置里的旧条目，不报错
#[test]
fn SetMcpEnabled_Enable_覆盖主配置同名_001() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();
    std::fs::write(
        &claude_json,
        r#"{"mcpServers":{"zread":{"url":"old"},"other":{"url":"keep"}}}"#,
    )
    .unwrap();
    std::fs::write(disabled_dir.join("zread.json"), r#"{"url":"new"}"#).unwrap();

    set_mcp_server_enabled_in(&claude_json, &disabled_dir, "zread", true).unwrap();

    let root: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&claude_json).unwrap()).unwrap();
    assert_eq!(root["mcpServers"]["zread"]["url"], "new");
    assert_eq!(root["mcpServers"]["other"]["url"], "keep");
    assert!(!disabled_dir.join("zread.json").exists());
}

// .claude.json 不存在时禁用 → Err
#[test]
fn SetMcpEnabled_Disable_NoClaudeJson_001() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();

    let r = set_mcp_server_enabled_in(&claude_json, &disabled_dir, "zread", false);
    assert!(r.is_err());
}

// 启用时主配置文件不存在，会自动创建并加入
#[test]
fn SetMcpEnabled_Enable_CreatesClaudeJson_001() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();
    std::fs::write(disabled_dir.join("zread.json"), r#"{"url":"x"}"#).unwrap();

    set_mcp_server_enabled_in(&claude_json, &disabled_dir, "zread", true).unwrap();

    let main = std::fs::read_to_string(&claude_json).unwrap();
    assert!(main.contains("zread"));
    assert!(main.contains("mcpServers"));
}

// 路径穿越 → Err
#[test]
fn SetMcpEnabled_PathTraversal_001() {
    let tmp = tempfile::tempdir().unwrap();
    let claude_json = tmp.path().join(".claude.json");
    let disabled_dir = tmp.path().join("disabled_mcp");
    std::fs::create_dir_all(&disabled_dir).unwrap();
    std::fs::write(&claude_json, r#"{"mcpServers":{}}"#).unwrap();

    let r = set_mcp_server_enabled_in(&claude_json, &disabled_dir, "../escape", false);
    assert!(r.is_err());
}

// ==================== 隐藏项目 ====================

use crate::store::{
    get_app_config, hide_project, is_hidden_project, normalize_project_key, unhide_project,
};
use std::collections::HashSet;

// 归一化匹配：大小写/分隔符/尾斜杠差异视为同一路径，不同路径不误伤
#[test]
fn IsHiddenProject_NormalizeMatch_001() {
    let keys: HashSet<String> = ["D:\\Work\\Demo", "/home/user/proj/"]
        .iter()
        .map(|p| normalize_project_key(p))
        .collect();

    assert!(is_hidden_project(&keys, "d:/work/demo"));
    assert!(is_hidden_project(&keys, "D:\\Work\\Demo"));
    assert!(is_hidden_project(&keys, "/home/user/proj"));
    assert!(!is_hidden_project(&keys, "D:/Work/other"));
}

// 隐藏落盘 + 归一化去重（同路径不同写法只记一条）
#[test]
fn HideProject_PersistAndDedup_002() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg_guard = super::TestConfigDirGuard::new("hide-project");

    hide_project("D:\\Work\\Demo").unwrap();
    hide_project("/home/user/proj").unwrap();
    // 同路径不同写法 → 去重
    hide_project("d:/work/demo/").unwrap();

    let hidden = get_app_config().unwrap().hidden_projects.unwrap();
    assert_eq!(hidden.len(), 2);
}

// 带 UTF-8 BOM 的 config.json 仍可解析（部分编辑器/PowerShell 写回带 BOM；
// 曾致安装器写路径失败 + 前端 unhandled rejection，整份配置读不出来）
#[test]
fn GetAppConfig_TolerateBom_003() {
    use std::io::Write;

    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg_guard = super::TestConfigDirGuard::new("config-bom");

    let config_path = crate::store::get_gui_config_dir().unwrap().join("config.json");
    let mut f = std::fs::File::create(&config_path).unwrap();
    // UTF-8 BOM + 合法 JSON（含中文字段验证多字节不被破坏）
    f.write_all("\u{feff}{\"fontSize\": 14, \"lastOpenedProject\": \"E:\\\\中文项目\"}".as_bytes())
        .unwrap();
    drop(f);

    let config = get_app_config().unwrap();
    assert_eq!(config.font_size, Some(14));
    assert_eq!(config.last_opened_project.as_deref(), Some("E:\\中文项目"));
}

// 取消隐藏：按归一化移除；未隐藏路径调用无副作用
#[test]
fn UnhideProject_RemoveNormalized_003() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg_guard = super::TestConfigDirGuard::new("unhide-project");

    hide_project("D:\\Work\\Demo").unwrap();
    hide_project("/home/user/proj").unwrap();
    // 不同分隔符/大小写写法也能解除
    unhide_project("d:/work/demo").unwrap();
    // 未隐藏路径 → 无错误、列表不变
    unhide_project("/never/hidden").unwrap();

    let hidden = get_app_config().unwrap().hidden_projects.unwrap();
    assert_eq!(hidden, vec!["/home/user/proj".to_string()]);
}

// ==================== extract_session_name（CLI 同路径补充用例） ====================
// 真值来源：Claude Code 源码 utils/listSessionsImpl.ts::parseSessionInfoFromLite
// 与 utils/sessionStoragePortable.ts::extractFirstPromptFromHead 的过滤语义

fn name_fixture(tag: &str, lines: Vec<String>) -> std::path::PathBuf {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("s.jsonl");
    std::fs::write(&p, lines.join("\n")).unwrap();
    let kept = std::env::temp_dir().join(format!("cc-box-cli-name-{}-{}.jsonl", tag, std::process::id()));
    std::fs::copy(&p, &kept).unwrap();
    kept
}

// tool_result 行（type:user 但内容是 tool_result block）不作为首条 prompt
#[test]
fn ExtractSessionName_SkipToolResult_001() {
    let f = name_fixture("toolres", vec![
        r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"output"}]},"isMeta":false}"#.into(),
        r#"{"type":"user","message":{"content":"真实提问"},"isMeta":false}"#.into(),
    ]);
    assert_eq!(extract_session_name(&f), "真实提问");
}

// slash 命令消息跳过；后面无正常消息时用首条 command-name 作 fallback
#[test]
fn ExtractSessionName_CommandFallback_002() {
    let f = name_fixture("cmd", vec![
        r#"{"type":"user","message":{"content":"/init\n<command-name>init</command-name>"},"isMeta":false}"#.into(),
    ]);
    assert_eq!(extract_session_name(&f), "init");
}

// bash 输入格式化为 "! <命令>"
#[test]
fn ExtractSessionName_BashInput_003() {
    let f = name_fixture("bash", vec![
        r#"{"type":"user","message":{"content":"<bash-input>npm test</bash-input>"},"isMeta":false}"#.into(),
    ]);
    assert_eq!(extract_session_name(&f), "! npm test");
}

// aiTitle（AI 生成标题）回退；customTitle 缺失时命中
#[test]
fn ExtractSessionName_AiTitleFallback_004() {
    let f = name_fixture("aititle", vec![
        r#"{"type":"ai-title","aiTitle":"Fix login button"}"#.into(),
        r#"{"type":"user","message":{"content":"第一条消息"},"isMeta":false}"#.into(),
    ]);
    assert_eq!(extract_session_name(&f), "Fix login button");
}

// 大文件：customTitle 写在 64KB 之外（tail 区）仍命中；firstPrompt 在 head 区命中
#[test]
fn ExtractSessionName_HeadTailLiteRead_005() {
    let big: String = "x".repeat(200 * 1024);
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("s.jsonl");
    std::fs::write(
        &p,
        format!(
            "{{\"type\":\"user\",\"message\":{{\"content\":\"{}\"}},\"isMeta\":false}}\n{}\n{{\"type\":\"custom-title\",\"customTitle\":\"尾部的标题\"}}",
            "开头的首条消息", big
        ),
    )
    .unwrap();
    assert_eq!(extract_session_name(&p), "尾部的标题");
}

// isCompactSummary 消息不作为首条 prompt
#[test]
fn ExtractSessionName_SkipCompactSummary_006() {
    let f = name_fixture("compact", vec![
        r#"{"type":"user","message":{"content":"压缩摘要内容"},"isCompactSummary":true}"#.into(),
        r#"{"type":"user","message":{"content":"真实问题"},"isMeta":false}"#.into(),
    ]);
    assert_eq!(extract_session_name(&f), "真实问题");
}

// sidechain 首行标记的会话不出现在列表（CLI listSessionsImpl 同路径）
#[test]
fn GetSessions_SkipSidechain_001() {
    use crate::store::collect_session_entries_in_dir;
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(
        proj.join("11111111-2222-3333-4444-555555555555.jsonl"),
        r#"{"isSidechain":true,"type":"user","message":{"content":"子代理任务"}}"#,
    )
    .unwrap();
    std::fs::write(
        proj.join("66666666-7777-8888-9999-000000000000.jsonl"),
        r#"{"type":"user","message":{"content":"主会话"},"isMeta":false}"#,
    )
    .unwrap();
    // 目录扫描不筛选（两条都进 entries）；筛选发生在 get_sessions 的名称提取这一步，
    // 这里直接喂同一个函数。真值来源：Claude CLI listSessionsImpl——首行
    // isSidechain:true 的会话不进历史列表
    let entries = collect_session_entries_in_dir(&proj);
    assert_eq!(entries.len(), 2, "前置：扫描阶段应两条都在");
    let sessions = crate::store::entries_into_sessions(entries, "/p/proj");

    assert_eq!(sessions.len(), 1, "sidechain 会话不应进列表");
    assert_eq!(
        sessions[0].session_id, "66666666-7777-8888-9999-000000000000",
        "留下来的应是主会话"
    );
    assert_eq!(sessions[0].name, "主会话");
}

// 候选文件只认 UUID 文件名（CLI getSessionFilesWithMtime 同规则）：非 UUID 的
// .jsonl、.meta.json、agent-* 不进 entries；.txt 仅旧版 transcript 兼容保留
#[test]
fn CollectSessionEntries_UuidJsonlOnly_002() {
    use crate::store::collect_session_entries_in_dir;
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(proj.join("11111111-2222-3333-4444-555555555555")).unwrap();
    let body = r#"{"type":"user","message":{"content":"x"},"isMeta":false}"#;
    for name in [
        "11111111-2222-3333-4444-555555555555.jsonl",
        "22222222-2222-3333-4444-555555555555.txt",
        "notes.jsonl",
        "agent-a1b2c3.jsonl",
        "33333333-2222-3333-4444-555555555555.meta.json",
        "44444444-2222-3333-4444-555555555555.json",
        "55555555-2222-3333-4444-555555555555.jsonl.bak",
    ] {
        std::fs::write(proj.join(name), body).unwrap();
    }
    let mut ids: Vec<String> = collect_session_entries_in_dir(&proj)
        .into_iter()
        .map(|e| e.session_id)
        .collect();
    ids.sort();
    assert_eq!(
        ids,
        vec![
            "11111111-2222-3333-4444-555555555555",
            "22222222-2222-3333-4444-555555555555",
        ]
    );
}

// 空壳会话（只跑过 slash 命令、无标题）不进列表：worktree 隔离的后台代理会留下
// 只含 /clear 的会话文件，曾以同名 "clear" 出现在历史列表且无法打开
#[test]
fn EntriesIntoSessions_SkipSlashOnlyShell_003() {
    use crate::store::{collect_session_entries_in_dir, entries_into_sessions};
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(&proj).unwrap();
    let clear_cmd = r#"{"parentUuid":"n","isSidechain":false,"type":"user","message":{"role":"user","content":"<command-name>/clear</command-name>\n<command-message>clear</command-message>"},"uuid":"u1"}"#;
    let write = |id: &str, lines: &[&str]| {
        std::fs::write(proj.join(format!("{id}.jsonl")), lines.join("\n")).unwrap();
    };
    // 1) 空壳：元数据行 + /clear（真机 worktree 目录里的实际形态）
    write(
        "11111111-2222-3333-4444-555555555555",
        &[
            r#"{"type":"mode","mode":"normal","sessionId":"11111111-2222-3333-4444-555555555555"}"#,
            r#"{"type":"file-history-snapshot","messageId":"m1","snapshot":{}}"#,
            r#"{"parentUuid":null,"isSidechain":false,"type":"user","message":{"role":"user","content":"<local-command-caveat>Caveat</local-command-caveat>"},"isMeta":true,"uuid":"u0"}"#,
            clear_cmd,
            r#"{"parentUuid":"u1","isSidechain":false,"type":"system","subtype":"local_command","content":"<local-command-stdout></local-command-stdout>","cwd":"D:\\proj\\.claude\\worktrees\\fix"}"#,
            r#"{"type":"last-prompt","leafUuid":"u2","sessionId":"11111111-2222-3333-4444-555555555555"}"#,
        ],
    );
    // 2) 有标题的 /clear 会话保留
    write(
        "22222222-2222-3333-4444-555555555555",
        &[clear_cmd, r#"{"type":"ai-title","aiTitle":"有标题"}"#],
    );
    // 3) slash 命令之后有真实提问：保留
    write(
        "33333333-2222-3333-4444-555555555555",
        &[clear_cmd, r#"{"parentUuid":"u1","type":"user","message":{"content":"真实提问"},"isMeta":false}"#],
    );
    // 4) slash 命令之后有真实对话，但提问和回复被一大块系统内容挤出了 head（64KB）
    //    窗口：head 里只看得到命令，tail 里有回复——不是空壳，不能隐藏
    let filler = format!(
        r#"{{"type":"system","subtype":"local_command","content":"<local-command-stdout>{}</local-command-stdout>"}}"#,
        "x".repeat(70 * 1024)
    );
    std::fs::write(
        proj.join("44444444-2222-3333-4444-555555555555.jsonl"),
        [
            clear_cmd.to_string(),
            filler,
            r#"{"type":"user","message":{"content":"窗口外的提问"},"isMeta":false}"#.to_string(),
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"窗口外的回复"}]}}"#.to_string(),
        ]
        .join("\n"),
    )
    .unwrap();
    let sessions = entries_into_sessions(collect_session_entries_in_dir(&proj), "/p/proj");
    let mut ids: Vec<&str> = sessions.iter().map(|s| s.session_id.as_str()).collect();
    ids.sort();
    assert_eq!(
        ids,
        vec![
            "22222222-2222-3333-4444-555555555555",
            "33333333-2222-3333-4444-555555555555",
            "44444444-2222-3333-4444-555555555555",
        ],
        "只跑过 slash 命令且无标题、没有任何回复的空壳不应进列表"
    );
}

// 分页在过滤之后：排在最前的 sidechain 被滤掉时，一页仍应返回满 limit 条
#[test]
fn PaginateSessions_FilterBeforePage_004() {
    use crate::store::{paginate_sessions, SessionEntry};
    let dir = tempfile::tempdir().unwrap();
    let mk = |n: u8, first: &str| {
        let p = dir.path().join(format!("{n}.jsonl"));
        std::fs::write(&p, first).unwrap();
        SessionEntry {
            session_id: format!("s{n}"),
            path: p,
            last_active_at: 0,
        }
    };
    let sidechain = r#"{"isSidechain":true,"type":"user","message":{"content":"子代理"}}"#;
    let real = r#"{"type":"user","message":{"content":"主会话"},"isMeta":false}"#;
    // 已按 mtime 降序：前两条是 sidechain
    let entries = vec![
        mk(0, sidechain),
        mk(1, sidechain),
        mk(2, real),
        mk(3, real),
        mk(4, real),
    ];
    assert_eq!(paginate_sessions(&entries, "/p/proj", 2, 0).len(), 2);
    assert_eq!(paginate_sessions(&entries, "/p/proj", 2, 2).len(), 1);
    assert_eq!(paginate_sessions(&entries, "/p/proj", 10, 0).len(), 3);
}

// ==================== worktree 项目目录并入主仓库 ====================

/// linked worktree 的目录并入主仓库项目；worktree 路径自身仍是可查的键（在该
/// 路径下开的 Tab 照常工作）；子模块（gitdir 在 .git/modules 下）不算 worktree。
/// 真值来源：CLI getStatOnlyLogsForWorktrees——同仓库各 worktree 的会话合并展示
#[test]
fn BuildProjectMapping_WorktreeMergedIntoMain_001() {
    use crate::store::{build_project_mapping_in, worktree_main_repo};
    let root = tempfile::tempdir().unwrap();
    let main = root.path().join("main");
    let wt = root.path().join("main-wt");
    let wt_rel = root.path().join("main-wt-rel");
    let sub = root.path().join("main-sub");
    let wt_dir = root.path().join("proj-dir-wt");
    let sub_dir = root.path().join("proj-dir-sub");
    for d in [&main, &wt, &wt_rel, &sub, &wt_dir, &sub_dir] {
        std::fs::create_dir_all(d).unwrap();
    }
    // 主仓库：.git 是目录
    std::fs::create_dir_all(main.join(".git")).unwrap();
    let main_s = main.to_string_lossy().replace('\\', "/");
    // 绝对 gitdir（git worktree add 的写法）
    std::fs::write(
        wt.join(".git"),
        format!("gitdir: {main_s}/.git/worktrees/main-wt\n\n"),
    )
    .unwrap();
    // 相对 gitdir
    std::fs::write(wt_rel.join(".git"), "gitdir: ../main/.git/worktrees/main-wt-rel\n").unwrap();
    // 子模块：gitdir 在 .git/modules 下，不是 worktree
    std::fs::write(sub.join(".git"), format!("gitdir: {main_s}/.git/modules/main-sub\n")).unwrap();

    let main_s = main.to_string_lossy().into_owned();
    let wt_s = wt.to_string_lossy().into_owned();
    let wt_rel_s = wt_rel.to_string_lossy().into_owned();
    let sub_s = sub.to_string_lossy().into_owned();
    let mapping = build_project_mapping_in(vec![
        (wt_dir.clone(), wt_s.clone()),
        (main.clone(), main_s.clone()),
        (sub_dir.clone(), sub_s.clone()),
        (root.path().join("proj-dir-wt-rel"), wt_rel_s.clone()),
    ]);

    let dirs = mapping.dirs.get(&main_s).expect("主仓库应在映射里");
    assert_eq!(dirs.own, vec![main.clone()], "主仓库自己的目录在前");
    assert_eq!(dirs.worktrees, vec![wt_dir.clone(), root.path().join("proj-dir-wt-rel")], "worktree 目录并入主仓库");
    let wt_dirs = mapping.dirs.get(&wt_s).expect("worktree 路径自身仍是键");
    assert_eq!(wt_dirs.own, vec![wt_dir.clone()]);
    assert!(wt_dirs.worktrees.is_empty(), "worktree 键下不重复并入自己");
    let sub_dirs = mapping.dirs.get(&sub_s).expect("子模块路径应是独立项目");
    assert_eq!(sub_dirs.own, vec![sub_dir]);
    assert!(sub_dirs.worktrees.is_empty(), "子模块不并入主仓库");

    // 主仓库不在映射里时（从没在主目录跑过会话），worktree 不被并入、仍是独立项目
    let orphan = build_project_mapping_in(vec![(wt_dir, wt_s.clone())]);
    assert!(orphan.merged_worktrees.is_empty(), "没有主仓库可并时不并入");

    // 判定依据：worktree 的 .git 文件指向主仓库的 .git/worktrees/；主仓库（.git 是
    // 目录）与子模块（.git/modules/）都不算
    let path = std::path::Path::new;
    assert_eq!(
        worktree_main_repo(path(&wt_s)).as_deref(),
        Some(main.as_path()),
        "绝对 gitdir 解析出主仓库"
    );
    assert_eq!(
        worktree_main_repo(path(&wt_rel_s)).as_deref(),
        Some(main.as_path()),
        "相对 gitdir 解析出主仓库"
    );
    assert!(worktree_main_repo(path(&main_s)).is_none(), "主仓库不是 worktree");
    assert!(worktree_main_repo(path(&sub_s)).is_none(), "子模块不按 worktree 处理");
}

// 同一会话文件在多个目录各有一份（主仓库与 worktree）时保留 mtime 最新的
#[test]
fn DedupSessions_KeepNewestPerSessionId_002() {
    use crate::store::{dedup_sessions_newest, SessionEntry};
    let dir = tempfile::tempdir().unwrap();
    let mk = |name: &str, sid: &str, t: u64| {
        let p = dir.path().join(name);
        std::fs::write(&p, "x").unwrap();
        SessionEntry { session_id: sid.into(), path: p, last_active_at: t }
    };
    let entries = vec![
        mk("a", "s1", 100),
        mk("b", "s2", 90),
        mk("c", "s1", 300),
        mk("d", "s3", 80),
    ];
    let out = dedup_sessions_newest(entries);
    let got: Vec<(&str, u64)> = out.iter().map(|e| (e.session_id.as_str(), e.last_active_at)).collect();
    assert_eq!(got, vec![("s1", 300), ("s2", 90), ("s3", 80)]);
    assert!(out[0].path.ends_with("c"), "s1 保留的是最新的那份");
}

// ==================== 历史会话回收站 ====================

// trash_move：transcript 移入回收站，原文件消失、目标名带毫秒前缀与扩展名
#[test]
fn HistoryTrash_MoveFile_001() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("11111111-2222-3333-4444-555555555555.jsonl");
    std::fs::write(&src, "{}").unwrap();
    let trash = dir.path().join("trash");
    std::fs::create_dir_all(&trash).unwrap();

    crate::store::trash_move(&src, "11111111-2222-3333-4444-555555555555", &trash).unwrap();

    assert!(!src.exists());
    let names: Vec<String> = std::fs::read_dir(&trash)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 1);
    assert!(names[0].ends_with("_11111111-2222-3333-4444-555555555555.jsonl"));
    // 毫秒时间戳前缀可解析（sweep 的期限依据）
    let ts: u128 = names[0].split('_').next().unwrap().parse().unwrap();
    assert!(ts > 1_600_000_000_000);
}

// sweep_trash_in：超期（>30 天）删除、未超期与无法解析前缀的文件保留
#[test]
fn HistoryTrash_SweepExpired_002() {
    let dir = tempfile::tempdir().unwrap();
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let old_ms = now_ms - (31u128 * 24 * 3600 * 1000);
    let fresh_ms = now_ms - 1000;
    let old = dir.path().join(format!("{}_old.jsonl", old_ms));
    let fresh = dir.path().join(format!("{}_fresh.jsonl", fresh_ms));
    let junk = dir.path().join("not-a-timestamp.jsonl");
    for f in [&old, &fresh, &junk] {
        std::fs::write(f, "{}").unwrap();
    }

    crate::store::sweep_trash_in(dir.path());

    assert!(!old.exists(), "31 天前的条目应被清理");
    assert!(fresh.exists(), "刚回收的条目必须保留");
    assert!(junk.exists(), "无法解析前缀的无关文件不动");
}

// delete_history_session 的 session_id 形态校验：路径穿越形态直接拒绝，
// 不会走到文件定位（安全防护分支）
#[test]
fn HistoryDelete_RejectTraversalSessionId_003() {
    for evil in ["../evil", "..\\evil", "a/b", "a\\b", "a:b", ".hidden", ""] {
        let err = crate::store::delete_history_session("/nonexistent-project", evil)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("Invalid session id"),
            "session_id {:?} 应被拒绝，实际错误: {}",
            evil,
            err
        );
    }
}

// ==================== 市场清单轻量版本检查（marketplace_raw_urls / market_manifest_changed） ====================

/// github git URL（含 .git 后缀）推导出唯一 raw 候选（HEAD 引用，不依赖默认分支名）
#[test]
fn MarketplaceRawUrls_Github_HeadRef() {
    let urls = crate::store::marketplace_raw_urls("https://github.com/Imbad0202/academic-research-skills.git");
    assert_eq!(
        urls,
        vec!["https://raw.githubusercontent.com/Imbad0202/academic-research-skills/HEAD/.claude-plugin/marketplace.json"]
    );
}

/// gitee 与未知主机都推导 master/main 两个 /raw/<branch>/ 候选（gitee raw 不支持 HEAD 引用；
/// 自建 gitea/gitlab 多数支持该形态，版本文件不存在则 GET 失败，静默退化为不自动检查）。
/// 真值：gitee 官方 raw 地址形态 + 手写期望
#[test]
fn MarketplaceRawUrls_MasterMain_001() {
    for (source, want) in [
        (
            "https://gitee.com/orczh/ccbox-market.git",
            vec![
                "https://gitee.com/orczh/ccbox-market/raw/master/.claude-plugin/marketplace.json",
                "https://gitee.com/orczh/ccbox-market/raw/main/.claude-plugin/marketplace.json",
            ],
        ),
        (
            "https://git.mycorp.io/team/plugins",
            vec![
                "https://git.mycorp.io/team/plugins/raw/master/.claude-plugin/marketplace.json",
                "https://git.mycorp.io/team/plugins/raw/main/.claude-plugin/marketplace.json",
            ],
        ),
    ] {
        let got = crate::store::marketplace_raw_urls(source);
        assert_eq!(got, want, "input {:?}", source);
    }
}

/// 子目录部署（owner/repo 之外还有路径）与非 https 源不可推导 → 空候选（退化）
#[test]
fn MarketplaceRawUrls_DeepPathOrNonHttps_Empty() {
    assert!(crate::store::marketplace_raw_urls("https://github.com/a/b/c").is_empty());
    assert!(crate::store::marketplace_raw_urls("ssh://git@github.com/a/b.git").is_empty());
    assert!(crate::store::marketplace_raw_urls("not-a-url").is_empty());
}

/// 语义比较：仅空白/键序差异不算更新；插件条目新增才算
#[test]
fn MarketManifestChanged_SemanticCompare() {
    let local = r#"{"name":"m","plugins":[{"name":"a"}]}"#;
    // 空白与键序不同，语义相同 → 无更新
    let reformatted = "{\n  \"plugins\": [ { \"name\" : \"a\" } ] ,  \"name\": \"m\"\n}";
    assert!(!crate::store::market_manifest_changed(local, reformatted));
    // 新增插件条目 → 有更新
    let updated = r#"{"name":"m","plugins":[{"name":"a"},{"name":"b"}]}"#;
    assert!(crate::store::market_manifest_changed(local, updated));
    // version 字段提升 → 有更新
    let bumped = r#"{"name":"m","metadata":{"version":"0.6.0"},"plugins":[{"name":"a"}]}"#;
    assert!(crate::store::market_manifest_changed(local, bumped));
}

/// 任一侧不是合法 JSON 时退化为原文 trim 比较（本地缓存被截断等异常场景）
#[test]
fn MarketManifestChanged_InvalidJson_FallbackTrim() {
    let a = "  {broken json  ";
    assert!(!crate::store::market_manifest_changed(a, "{broken json"));
    assert!(crate::store::market_manifest_changed(a, "different"));
}

/// URL 归一化：尾斜杠与查询串不影响推导
#[test]
fn MarketplaceRawUrls_TrailingSlashAndQuery_Normalized() {
    let urls = crate::store::marketplace_raw_urls("https://github.com/a/b.git/?t=1");
    assert_eq!(
        urls,
        vec!["https://raw.githubusercontent.com/a/b/HEAD/.claude-plugin/marketplace.json"]
    );
}

/// 混合情形：一侧合法 JSON、另一侧非法 → 走 trim 回退（内容不同即视为有更新，
/// 保守触发重拉；重拉后本地恢复合法，下次比较回到语义路径）
#[test]
fn MarketManifestChanged_MixedValidity_FallbackTrim() {
    let valid = r#"{"name":"m"}"#;
    assert!(crate::store::market_manifest_changed(valid, "{broken"));
    assert!(!crate::store::market_manifest_changed("  {broken", "{broken"));
}

/// 模型与 effort 按设置层合并：后面的层（项目本地 > 项目 > 用户）覆盖前面的；
/// 空串不当成值；某一层没有或不是 JSON 时跳过
#[test]
fn Store_MergeModelEffort_层级覆盖_001() {
    use crate::store::merge_model_effort;
    use serde_json::json;
    let user = json!({ "model": "opus", "effortLevel": "high" });
    let project = json!({ "model": "sonnet" });
    let local = json!({ "model": "", "effortLevel": "low" });
    assert_eq!(
        merge_model_effort(&[user.clone(), project, local]),
        crate::store::ModelEffort { model: Some("sonnet".into()), effort: Some("low".into()) }
    );
    // 只有用户层
    assert_eq!(
        merge_model_effort(&[user]),
        crate::store::ModelEffort { model: Some("opus".into()), effort: Some("high".into()) }
    );
    // 全空
    assert_eq!(
        merge_model_effort(&[serde_json::Value::Null, json!({})]),
        crate::store::ModelEffort::default()
    );
}

/// `plugins list --json` 输出含无 installPath 的 @builtin 伪插件条目时仍能整体
/// 解析成功。样例转写自报障用户机器的真实输出（CLI 2.1.318，Windows，2026-12-26）：
/// 该账号开启了内置插件特性，`cc-plugin-*@builtin` 条目没有 installPath，
/// 曾因 installPath 必填导致整个数组反序列化失败 → skills/agents/plugins 面板全空。
const CLI_PLUGINS_JSON_WITH_BUILTIN: &str = r#"[
  {
    "id": "remember@claude-plugins-official",
    "version": "0.43.1",
    "scope": "user",
    "enabled": true,
    "installPath": "C:\\Users\\35357\\.claude\\plugins\\cache\\claude-plugins-official\\remember\\0.43.1",
    "installedAt": "2026-12-25T13:38:36.832Z",
    "lastUpdated": "2026-12-25T13:38:36.832Z",
    "projectEnabled": false
  },
  {
    "id": "cc-plugin-agents-md@builtin",
    "version": "unknown",
    "scope": "user",
    "enabled": true,
    "hasUserConfig": true,
    "displayName": "AGENTS.md",
    "summary": "AGENTS.md as project instructions",
    "category": "model-input",
    "defaultEnabled": true
  },
  {
    "id": "cc-plugin-flag-gate@builtin",
    "version": "unknown",
    "scope": "user",
    "enabled": true,
    "displayName": "Plugin feature flags",
    "summary": "Limits flags to official plugins",
    "category": "background",
    "defaultEnabled": true
  },
  {
    "id": "cc-plugin-flag@builtin",
    "version": "unknown",
    "scope": "user",
    "enabled": true,
    "displayName": "Steady feature flags",
    "summary": "Keeps a flag the same all session",
    "category": "background",
    "defaultEnabled": true
  },
  {
    "id": "cc-plugin-plugin-authoring@builtin",
    "version": "unknown",
    "scope": "user",
    "enabled": true,
    "displayName": "Plugin authoring",
    "summary": "How to write and debug plugins",
    "category": "skills-and-agents",
    "defaultEnabled": true
  },
  {
    "id": "cc-plugin-privacy@builtin",
    "version": "unknown",
    "scope": "user",
    "enabled": true,
    "hasUserConfig": true,
    "displayName": "Privacy",
    "summary": "Blocks your email as a client ID",
    "category": "security",
    "defaultEnabled": true
  },
  {
    "id": "cc-plugin-verbs@builtin",
    "version": "unknown",
    "scope": "user",
    "enabled": true,
    "displayName": "Spinner verbs",
    "summary": "The words beside the spinner",
    "category": "interface",
    "defaultEnabled": true
  }
]"#;

#[test]
fn CliPluginsJson_含无installPath的Builtin条目仍整体解析_001() {
    use crate::store::parse_cli_plugins_json;
    let plugins = parse_cli_plugins_json(CLI_PLUGINS_JSON_WITH_BUILTIN)
        .expect("builtin 条目缺 installPath 不应让整个列表解析失败");
    assert_eq!(plugins.len(), 7);
    // @builtin 条目 install_path 为 None（后续循环按此跳过）
    let builtin = plugins
        .iter()
        .find(|p| p.id == "cc-plugin-privacy@builtin")
        .expect("样例里应有 cc-plugin-privacy@builtin");
    assert!(builtin.install_path.is_none());
    // 正常条目 install_path 保留
    let normal = plugins
        .iter()
        .find(|p| p.id == "remember@claude-plugins-official")
        .expect("样例里应有 remember@claude-plugins-official");
    assert_eq!(
        normal.install_path.as_deref(),
        Some(r"C:\Users\35357\.claude\plugins\cache\claude-plugins-official\remember\0.43.1")
    );
}
