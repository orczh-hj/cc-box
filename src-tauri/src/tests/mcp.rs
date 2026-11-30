use crate::mcp::{
    parse_capabilities, parse_prompts, parse_resources, parse_server_info, parse_sse_response,
    parse_tools,
};
use serde_json::json;

// ==================== parse_sse_response ====================

// SSE 的 data 行（冒号后带不带空格都一样）被解析为 JSON-RPC 响应，id 与 result 取自该行 JSON；
// 真值：SSE 行格式 "data:<json>" + MCP JSON-RPC 响应结构
#[test]
fn ParseSse_ValidData_001() {
    let cases = [
        (
            r#"data:{"jsonrpc":"2.0","id":1,"result":{"tools":[]}}"#,
            1u64,
            Some(json!({"tools": []})),
        ),
        (r#"data: {"jsonrpc":"2.0","id":3,"result":{}}"#, 3, None),
    ];
    for (body, want_id, want_result) in cases {
        let response = parse_sse_response(body)
            .unwrap_or_else(|e| panic!("input {:?}: {:?}", body, e));
        assert_eq!(response.id, want_id, "input {:?}", body);
        if let Some(want) = want_result {
            assert_eq!(response.result, Some(want), "input {:?}", body);
        }
    }
}

// data 中包含 error 对象时返回 Err
#[test]
fn ParseSse_RpcError_001() {
    let body = r#"data:{"jsonrpc":"2.0","id":2,"error":{"code":-32600,"message":"Invalid Request"}}"#;
    let result = parse_sse_response(body);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("RPC error"));
}

// 无 data: 前缀的输入返回 Err
#[test]
fn ParseSse_NoDataLine_001() {
    let body = r#"event:message
id:1
{"jsonrpc":"2.0","id":1,"result":{}}"#;
    let result = parse_sse_response(body);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("No data line"));
}

// 多行 SSE 中正确找到 data 行
#[test]
fn ParseSse_MultiLine_001() {
    let body = "id:1\nevent:message\ndata:{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"status\":\"ok\"}}\n\n";
    let response = parse_sse_response(body).unwrap();
    assert_eq!(response.id, 1);
    assert_eq!(response.result.unwrap()["status"], "ok");
}

// ==================== parse_server_info ====================

// initialize 结果里的 serverInfo：name/version 取自同名键，缺 version 补空串，整个 serverInfo 缺失返回 None；
// 真值：MCP initializeResult.serverInfo { name, version }
#[test]
fn ParseServerInfo_Fields_001() {
    let cases = [
        (
            json!({"serverInfo": {"name": "test", "version": "1.0"}}),
            Some(("test", "1.0")),
        ),
        (json!({"capabilities": {}}), None),
        (json!({"serverInfo": {"name": "partial"}}), Some(("partial", ""))),
    ];
    for (result, want) in cases {
        let got = parse_server_info(&result).map(|i| (i.name, i.version));
        assert_eq!(
            got,
            want.map(|(n, v)| (n.to_string(), v.to_string())),
            "input {:?}",
            result
        );
    }
}

// ==================== parse_capabilities ====================

// initialize 结果里的 capabilities：三个能力位只看对应键是否存在，其它位不受影响；
// 真值：MCP capabilities.tools / prompts / resources
#[test]
fn ParseCap_Fields_001() {
    let cases = [
        (json!({"capabilities": {"tools": {}}}), (true, false, false)),
        (json!({"capabilities": {"prompts": {}}}), (false, true, false)),
        (json!({"capabilities": {"resources": {}}}), (false, false, true)),
        (json!({}), (false, false, false)),
    ];
    for (result, want) in cases {
        let caps = parse_capabilities(&result);
        assert_eq!(
            (caps.tools, caps.prompts, caps.resources),
            want,
            "input {:?}",
            result
        );
    }
}

// ==================== parse_tools ====================

// tools/list 结果：name 必取，description 缺则为 None，inputSchema 缺则为 None，无 tools 键得空列表；
// 真值：MCP tools/list 的 Tool { name, description?, inputSchema }
#[test]
fn ParseTools_Fields_001() {
    let cases: Vec<(serde_json::Value, Vec<(&str, Option<&str>, bool)>)> = vec![
        (
            json!({
                "tools": [
                    {"name": "read_file", "description": "Read a file"},
                    {"name": "write_file", "description": "Write a file"}
                ]
            }),
            vec![
                ("read_file", Some("Read a file"), false),
                ("write_file", Some("Write a file"), false),
            ],
        ),
        (json!({"tools": [{"name": "tool_a"}]}), vec![("tool_a", None, false)]),
        (
            json!({"tools": [{"name": "tool_b", "description": "desc"}]}),
            vec![("tool_b", Some("desc"), false)],
        ),
        (json!({}), vec![]),
    ];
    for (result, want) in &cases {
        let response = serde_json::from_value(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": result
        }))
        .unwrap();
        let tools = parse_tools(&response);
        assert_eq!(tools.len(), want.len(), "input {:?}", result);
        for (tool, (name, description, has_schema)) in tools.iter().zip(want) {
            assert_eq!(tool.name, *name, "input {:?}", result);
            assert_eq!(tool.description.as_deref(), *description, "input {:?}", result);
            assert_eq!(tool.input_schema.is_some(), *has_schema, "input {:?}", result);
        }
    }
}

// ==================== parse_prompts ====================

// prompts/list 结果：arguments 缺则为 None，argument 的 required 缺省为 false、显式 true/false 照取；
// 真值：MCP prompts/list 的 Prompt { name, description?, arguments? } 与 PromptArgument { name, description?, required? }
#[test]
fn ParsePrompts_Fields_001() {
    type Arg<'a> = (&'a str, Option<&'a str>, bool);
    let cases: Vec<(serde_json::Value, Option<Vec<(&str, Option<&str>, Option<Vec<Arg>>)>>)> = vec![
        (
            json!({
                "prompts": [{
                    "name": "greet",
                    "description": "Greet someone",
                    "arguments": [
                        {"name": "target", "description": "Who to greet", "required": true}
                    ]
                }]
            }),
            Some(vec![("greet", Some("Greet someone"), Some(vec![("target", Some("Who to greet"), true)]))]),
        ),
        (
            json!({"prompts": [{"name": "simple_prompt", "description": "No args"}]}),
            Some(vec![("simple_prompt", Some("No args"), None)]),
        ),
        (
            json!({
                "prompts": [{
                    "name": "p",
                    "arguments": [
                        {"name": "opt_arg", "required": false},
                        {"name": "req_arg", "required": true},
                        {"name": "no_req"}
                    ]
                }]
            }),
            Some(vec![("p", None, Some(vec![
                ("opt_arg", None, false),
                ("req_arg", None, true),
                ("no_req", None, false),
            ]))]),
        ),
    ];
    for (result, want) in &cases {
        let response = serde_json::from_value(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": result
        }))
        .unwrap();
        let prompts = parse_prompts(&response);
        let want_prompts = want.as_ref().map(|v| v.as_slice()).unwrap_or(&[]);
        assert_eq!(prompts.len(), want_prompts.len(), "input {:?}", result);
        for (p, (name, description, args)) in prompts.iter().zip(want_prompts) {
            assert_eq!(p.name, *name, "input {:?}", result);
            assert_eq!(p.description.as_deref(), *description, "input {:?}", result);
            assert_eq!(p.arguments.is_some(), args.is_some(), "input {:?}", result);
            let want_args = args.as_ref().map(|v| v.as_slice()).unwrap_or(&[]);
            let got_args = p.arguments.as_deref().unwrap_or(&[]);
            assert_eq!(got_args.len(), want_args.len(), "input {:?}", result);
            for (a, (aname, adesc, required)) in got_args.iter().zip(want_args) {
                assert_eq!(a.name, *aname, "input {:?}", result);
                assert_eq!(a.description.as_deref(), *adesc, "input {:?}", result);
                assert_eq!(a.required, *required, "input {:?}", result);
            }
        }
    }
}

// ==================== parse_resources ====================

// resources/list 结果：uri/name 取自同名键，mimeType 缺则为 None，无 resources 键得空列表；
// 真值：MCP resources/list 的 Resource { uri, name, mimeType? }
#[test]
fn ParseRes_Fields_001() {
    let cases: Vec<(serde_json::Value, Vec<(&str, &str, Option<&str>)>)> = vec![
        (
            json!({
                "resources": [
                    {"uri": "file:///a.txt", "name": "a", "mimeType": "text/plain"},
                    {"uri": "file:///b.json", "name": "b", "mimeType": "application/json"}
                ]
            }),
            vec![
                ("file:///a.txt", "a", Some("text/plain")),
                ("file:///b.json", "b", Some("application/json")),
            ],
        ),
        (
            json!({"resources": [{"uri": "file:///c.txt", "name": "c"}]}),
            vec![("file:///c.txt", "c", None)],
        ),
        (json!({}), vec![]),
    ];
    for (result, want) in &cases {
        let response = serde_json::from_value(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": result
        }))
        .unwrap();
        let resources = parse_resources(&response);
        assert_eq!(resources.len(), want.len(), "input {:?}", result);
        for (r, (uri, name, mime)) in resources.iter().zip(want) {
            assert_eq!(r.uri, *uri, "input {:?}", result);
            assert_eq!(r.name, *name, "input {:?}", result);
            assert_eq!(r.mime_type.as_deref(), *mime, "input {:?}", result);
        }
    }
}

/// Windows `cmd /S /C` 命令行拼装：含空格的命令/参数必须加引号——
/// 曾经 `C:/Program Files (x86)/.../msedge.exe` 被按空格拆成多个参数
/// （cmd 报 "too many arguments"，playwright 详情获取失败）
#[cfg(target_os = "windows")]
#[test]
fn WindowsCmdLine_含空格token加引号() {
    use crate::mcp::windows_cmd_line;

    // 手算真值：空格 token 加引号，无空格原样
    let line = windows_cmd_line(
        "cmd",
        &["/c".to_string(), "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe".to_string()],
    );
    assert_eq!(
        line,
        "cmd /c \"C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe\""
    );

    // 全部无空格：原样拼装
    assert_eq!(
        windows_cmd_line("npx", &["-y".to_string(), "@playwright/mcp@latest".to_string()]),
        "npx -y @playwright/mcp@latest"
    );

    // 空参数：引号包裹
    assert_eq!(windows_cmd_line("node", &[String::new()]), "node \"\"");
}

/// cmd 元字符转义：无空格但含 &|" 的 token 也必须加引号/转义，
/// 否则 `a&b` 会被 cmd 当命令分隔执行（命令注入面，来源含项目级 .mcp.json）
#[cfg(target_os = "windows")]
#[test]
fn WindowsCmdLine_元字符token转义() {
    use crate::mcp::windows_cmd_line;

    // 手算真值：& 触发加引号；内层 " 转义为 \"
    assert_eq!(
        windows_cmd_line("node", &["a&b".to_string(), "echo".to_string()]),
        "node \"a&b\" echo"
    );
    assert_eq!(
        windows_cmd_line("node", &["he\"llo|x".to_string()]),
        "node \"he\\\"llo|x\""
    );
    // 纯净 token 原样
    assert_eq!(windows_cmd_line("npx", &["-y".to_string()]), "npx -y");
}
