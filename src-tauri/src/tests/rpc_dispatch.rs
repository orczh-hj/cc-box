//! RPC 命令分发测试：注册表差集守卫、白名单、参数提取、文件命令注入。

use serde_json::Map;

use crate::rpc_dispatch::{
    dispatch, inject_file_transfer_args, is_remote_write, snake_to_camel, take_arg, write_section,
    EXCLUDED, RPC_WHITELIST, StateSection,
};

/// 远程「窗口管理」新建/关闭窗口：必须在白名单、可写、不在排除表、无状态分区
#[test]
fn Rpc_WindowCommandsWhitelisted_001() {
    assert!(RPC_WHITELIST.contains(&"spawn_new_instance"));
    assert!(!EXCLUDED.contains(&"spawn_new_instance"));
    assert!(is_remote_write("spawn_new_instance"));
    assert!(write_section("spawn_new_instance").is_none());

    assert!(RPC_WHITELIST.contains(&"close_instance"));
    assert!(!EXCLUDED.contains(&"close_instance"));
    assert!(is_remote_write("close_instance"));
    assert!(write_section("close_instance").is_none());
}

/// 从 lib.rs 源码提取 invoke_handler 注册的命令名：截取 `generate_handler![`
/// 到 `])` 的块，按行取 `module::name` 的 name 段（跳过注释与属性行；
/// 无法识别的非空行直接 panic——静默跳过会让差集守卫对该命令失效）
fn parse_registered_commands(src: &str) -> Vec<String> {
    let start = src
        .find("generate_handler![")
        .expect("lib.rs 必须有 generate_handler!");
    let rest = &src[start + "generate_handler![".len()..];
    // 列表以 "])" 收尾；块内无嵌套 "])" 序列（cfg 属性是 ")]"）
    let end = rest.find("])").expect("generate_handler 列表未闭合");
    rest[..end]
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                return None; // 空行 / cfg 等属性行（作用于下一项，项本身仍解析）
            }
            let Some(name) = line
                .trim_end_matches(',')
                .rsplit("::")
                .next()
                .map(|s| s.trim())
            else {
                panic!("generate_handler 列表存在无法解析的行: '{}'", line);
            };
            if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                panic!("generate_handler 列表项 '{}' 不是合法命令名", name);
            }
            Some(name.to_string())
        })
        .collect()
}

/// 差集守卫：每个注册命令必须在 RPC 白名单或排除表中（防新增命令漏评估）。
/// 注册表直接解析 lib.rs 源码（无人肉镜像，漏登记即测试失败）
#[test]
fn Rpc_RegistryCoversAllCommands_002() {
    let registered = parse_registered_commands(include_str!("../lib.rs"));
    assert!(
        registered.len() >= 50,
        "lib.rs 解析结果异常（{} 条），检查 generate_handler 块格式",
        registered.len()
    );
    for cmd in &registered {
        let listed = RPC_WHITELIST.contains(&cmd.as_str()) || EXCLUDED.contains(&cmd.as_str());
        assert!(
            listed,
            "command '{}' 未在 rpc_dispatch 的 registry!/EXCLUDED 中登记；\
             新增 Tauri command 必须二选一登记（差集守卫）",
            cmd
        );
    }
    // 白名单与排除表无交集
    for cmd in RPC_WHITELIST {
        assert!(!EXCLUDED.contains(cmd), "{} 同时在白名单与排除表", cmd);
    }
    // 白名单内无重复
    let mut sorted = RPC_WHITELIST.to_vec();
    sorted.sort_unstable();
    let len = sorted.len();
    sorted.dedup();
    assert_eq!(sorted.len(), len, "RPC_WHITELIST 存在重复项");
}

/// lib.rs 解析函数自身行为锚定（属性/注释行跳过、name 段提取）
#[test]
fn Rpc_ParseRegisteredCommands_003() {
    let src = r#"
        .invoke_handler(tauri::generate_handler![
            commands::get_home_data,
            // Provider Commands
            #[cfg(target_os = "windows")]
            installer::download_and_install_git,
            commands::update_app_config,
        ])
        .run(tauri::generate_context!())
    "#;
    assert_eq!(
        parse_registered_commands(src),
        vec!["get_home_data", "download_and_install_git", "update_app_config"]
    );
}

/// StateSection 线上格式对拍（协议兼容：前端状态中心消费同一组小写字符串）
#[test]
fn Rpc_SectionStringFormat_004() {
    let all = [
        (StateSection::Skills, "skills"),
        (StateSection::Agents, "agents"),
        (StateSection::Mcp, "mcp"),
        (StateSection::Plugins, "plugins"),
        (StateSection::Providers, "providers"),
        (StateSection::Config, "config"),
        (StateSection::Projects, "projects"),
    ];
    for (sec, s) in all {
        assert_eq!(sec.as_str(), s);
    }
}

/// 未在白名单的命令（含被排除的 installer 命令与不存在的命令）一律 not allowed
#[tokio::test]
async fn Rpc_UnknownCommandRejected_005() {
    let args = Map::new();
    let err = dispatch("download_and_install_claude", &args).await.unwrap_err();
    assert!(err.contains("not allowed"));

    let err = dispatch("nonexistent_cmd", &args).await.unwrap_err();
    assert!(err.contains("not allowed"));
}

/// installer 系统级命令整体排除，但纯本地只读的 get_installed_claude_version
/// 必须放行（手机端 Claude CLI 版本页展示依赖；曾因一刀切排除报 not allowed）
#[tokio::test]
async fn Rpc_InstalledVersionReadonlyAllowed_006() {
    let args = Map::new();
    // 不再被白名单拒绝（调用成功与否取决于本机是否装了 claude，只断言通过白名单）
    let result = dispatch("get_installed_claude_version", &args).await;
    assert!(
        result.is_ok() || !result.unwrap_err().contains("not allowed"),
        "get_installed_claude_version 不应被 not allowed 拒绝"
    );
}

/// 必填参数缺失时返回 missing required arg
#[tokio::test]
async fn Rpc_MissingRequiredArgErrors_007() {
    let args = Map::new();
    let err = dispatch("get_project_info", &args).await.unwrap_err();
    assert!(err.contains("missing required arg"));
}

/// 参数按 camelCase 键提取（Tauri invoke 惯例：Rust snake_case ↔ JS camelCase）
#[tokio::test]
async fn Rpc_CamelCaseArgKeyExtract_008() {
    let mut args = Map::new();
    // Tauri invoke 惯例：Rust snake_case 参数名 ↔ JS camelCase 键
    args.insert("projectPath".to_string(), serde_json::json!("Z:/__no_such__"));
    let v = dispatch("get_session_count", &args).await.unwrap();
    assert_eq!(v, serde_json::json!(0));
}

/// snake_case 转 camelCase 规则
#[test]
fn Rpc_SnakeToCamel_009() {
    assert_eq!(snake_to_camel("project_path"), "projectPath");
    assert_eq!(snake_to_camel("id"), "id");
    assert_eq!(snake_to_camel("provider_ids"), "providerIds");
}

/// 文件传输命令注入覆盖客户端伪造值（安全前提：会话归属/限额选档不可伪造）
#[test]
fn Rpc_FileArgsInjectionOverride_010() {
    // 客户端伪造 camelCase 注入键 → 被覆盖
    let mut args = Map::new();
    args.insert("connId".into(), serde_json::json!(999_999));
    args.insert("viaRelay".into(), serde_json::json!(false));
    inject_file_transfer_args(1001, "file_upload_chunk", &mut args, true);
    assert_eq!(args["connId"], serde_json::json!(1001));
    assert_eq!(args["viaRelay"], serde_json::json!(true));
    // take_arg 优先 camelCase：注入值胜出
    let got: Option<u64> = take_arg(&args, "conn_id").unwrap();
    assert_eq!(got, Some(1001));

    // 客户端 snake_case 变体无法绕过（camelCase 注入优先）
    let mut args = Map::new();
    args.insert("conn_id".into(), serde_json::json!(42));
    args.insert("via_relay".into(), serde_json::json!(false));
    inject_file_transfer_args(1002, "file_download_begin", &mut args, true);
    let got: Option<u64> = take_arg(&args, "conn_id").unwrap();
    assert_eq!(got, Some(1002));

    // 非文件命令不注入
    let mut args = Map::new();
    inject_file_transfer_args(1003, "get_projects", &mut args, false);
    assert!(args.is_empty());
}
