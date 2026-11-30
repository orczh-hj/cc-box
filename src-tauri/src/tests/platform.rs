use crate::platform::*;

// ---- decode_output ----

// 有效 UTF-8（ASCII / 中文 / 混合 / 空）原样解码为对应字符串；真值：UTF-8 码表
#[test]
fn DecodeOutput_Utf8_001() {
    let cases: Vec<(Vec<u8>, &str)> = vec![
        (b"hello world".to_vec(), "hello world"),
        ("你好世界".as_bytes().to_vec(), "你好世界"),
        (Vec::new(), ""),
        (
            "hello 你好 world 世界".as_bytes().to_vec(),
            "hello 你好 world 世界",
        ),
    ];
    for (input, want) in cases {
        assert_eq!(decode_output(&input), want, "input {:02x?}", input);
    }
}

// UTF-8 中文 + GBK 中文混合：两段各自正确解码（核心新场景，防止整体 GBK 回退污染）
#[test]
fn DecodeOutput_MixedUtf8Gbk_001() {
    let mut bytes = "前".as_bytes().to_vec(); // UTF-8: E5 89 8D
    let (gbk_cow, _, _) = encoding_rs::GBK.encode("后");
    bytes.extend_from_slice(&gbk_cow); // GBK: BA F3
    let result = decode_output(&bytes);
    assert_eq!(result, "前后");
}

// v0.12.2 GBK 乱码回归：PTY reader 曾用 String::from_utf8_lossy 把非 UTF-8 字节
// （Windows cmd.exe / 某些 git 输出的 GBK 字节）替换为 U+FFFD，终端出现黑色方块乱码；
// 修复后改用 decode_output（UTF-8 优先 + GBK 双字节兜底）。
// GBK 编码字节全平台正确解码（不再限定 Windows，新实现统一处理）
#[test]
fn DecodeOutput_Gbk_AnyPlatform_001() {
    let (cow, _, _) = encoding_rs::GBK.encode("你好");
    let gbk_bytes = cow.into_owned();
    let result = decode_output(&gbk_bytes);
    assert_eq!(result, "你好");
}

#[test]
fn Platform_PidAliveAndSelfTerminate_001() {
    assert!(is_pid_alive(std::process::id()));
    assert!(!is_pid_alive(0));
    assert!(terminate_pid(std::process::id(), true).is_err());
}

// 孤立非法字节（0x80）被 U+FFFD 替换，前后 ASCII 不被 GBK 污染
#[test]
fn DecodeOutput_IsolatedInvalid_001() {
    let bytes = [b'A', 0x80, b'B'];
    let result = decode_output(&bytes);
    assert_eq!(result, "A\u{FFFD}B");
}

// 4 字节 UTF-8 emoji 正确解码（验证多字节 UTF-8 路径）
#[test]
fn DecodeOutput_FourByteUtf8_001() {
    let bytes = "🎉".as_bytes();
    let result = decode_output(bytes);
    assert_eq!(result, "🎉");
}

// ---- is_runnable_cli ----

// 可运行判定：存在的普通文件（当前测试二进制）为 true，目录（execve 会返回 EACCES）、
// 不存在的路径为 false
#[test]
fn IsRunnableCli_CurrentExe_001() {
    let exe = std::env::current_exe().expect("current_exe").to_string_lossy().to_string();
    let dir = std::env::temp_dir().to_string_lossy().to_string();
    let missing = if cfg!(windows) {
        "C:\\nonexistent\\claude-xyz"
    } else {
        "/nonexistent/claude-xyz"
    };
    let cases = [
        (exe.as_str(), true),
        (dir.as_str(), false),
        (missing, false),
    ];
    for (path, want) in cases {
        assert_eq!(is_runnable_cli(path), want, "input {:?}", path);
    }
}

// Unix：普通文件缺少执行位时不可运行（Mac 事故场景：被复制后权限丢失）
#[cfg(unix)]
#[test]
fn IsRunnableCli_NoExecBit_001() {
    use std::os::unix::fs::PermissionsExt;

    let path = std::env::temp_dir().join(format!(
        "cc-box-noexec-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::write(&path, b"#!/bin/sh\necho hi\n").expect("write temp file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
        .expect("set permissions");

    assert!(!is_runnable_cli(&path.to_string_lossy()));
    let _ = std::fs::remove_file(&path);
}

// Windows：PATHEXT 之外的文件不视为可运行
#[cfg(windows)]
#[test]
fn IsRunnableCli_WindowsExtension_001() {
    let path = std::env::temp_dir().join(format!("cc-box-cli-{}.txt", std::process::id()));
    std::fs::write(&path, b"not an executable").expect("write temp file");
    assert!(!is_runnable_cli(&path.to_string_lossy()));
    let _ = std::fs::remove_file(&path);
}

// ---- cli_target ----

// 配置有效 → Explicit（用户显式指定的路径被尊重）；配置失效（不存在 / 目录）或未配置
// → PathLookup，绝不返回坏路径
#[test]
fn CliTarget_BrokenConfig_FallsBackToPathLookup_002() {
    let exe = std::env::current_exe()
        .expect("current_exe")
        .to_string_lossy()
        .to_string();
    let dir = std::env::temp_dir().to_string_lossy().to_string();
    let missing = if cfg!(windows) {
        "C:\\nonexistent\\claude-xyz"
    } else {
        "/nonexistent/claude-xyz"
    };
    let cases: [(Option<String>, Option<&str>); 4] = [
        (Some(exe.clone()), Some(exe.as_str())),
        (Some(dir), None),
        (Some(missing.to_string()), None),
        (None, None),
    ];
    for (configured, want_explicit) in cases {
        let got = match cli_target(configured.as_deref()) {
            CliTarget::Explicit(path) => Some(path),
            CliTarget::PathLookup => None,
        };
        assert_eq!(
            got.as_deref(),
            want_explicit,
            "input {:?}",
            configured
        );
    }
}

// ---- find_executable ----

// 系统自带命令能在 PATH 上找到且返回存在的路径，不存在的名字返回 None
#[test]
fn FindExe_SystemCmd_001() {
    #[cfg(target_os = "windows")]
    let name = "cmd";
    #[cfg(not(target_os = "windows"))]
    let name = "sh";
    let result = find_executable(name).unwrap_or_else(|| panic!("Should find '{}' on PATH", name));
    assert!(
        std::path::Path::new(&result).exists(),
        "Returned path should exist: {}",
        result
    );
    assert!(find_executable("nonexistent_binary_xyz_12345").is_none());
}

// ---- find_all_executables ----

// 系统命令返回非空列表（且路径存在），不存在的命令返回空列表
#[test]
fn FindAllExe_SystemCmd_001() {
    #[cfg(target_os = "windows")]
    let name = "cmd";
    #[cfg(not(target_os = "windows"))]
    let name = "sh";
    let results = find_all_executables(name);
    assert!(!results.is_empty(), "Should find '{}' on PATH", name);
    assert!(
        results.iter().all(|p| std::path::Path::new(p).exists()),
        "Returned paths should exist: {:?}",
        results
    );
    assert!(find_all_executables("nonexistent_binary_xyz_12345").is_empty());
}

// ---- get_platform_id ----

// 返回的平台字符串包含已知前缀
#[test]
fn GetPlatformId_Prefix_001() {
    let platform = get_platform_id();
    let valid = platform.starts_with("win32-")
        || platform.starts_with("darwin-")
        || platform.starts_with("linux-");
    assert!(
        valid,
        "Platform '{}' should start with known prefix",
        platform
    );
}

// ---- get_claude_shell ----

// 无 git_bash_path 时 Windows 返回 powershell；Unix 不再 shell 中转（空返回）
#[test]
fn GetClaudeShell_NoGitBash_001() {
    let (program, args) = get_claude_shell("claude", None);
    #[cfg(target_os = "windows")]
    {
        assert_eq!(program, "powershell.exe");
        assert!(args.contains(&"-Command".to_string()));
    }
    #[cfg(not(target_os = "windows"))]
    {
        assert_eq!(program, "");
        assert!(args.is_empty());
    }
}

// 有 git_bash_path 时 Windows 返回 bash -c；Unix 同样空返回
#[test]
fn GetClaudeShell_WithGitBash_001() {
    let (program, args) = get_claude_shell("claude --foo", Some("C:\\bash.exe"));
    #[cfg(target_os = "windows")]
    {
        assert_eq!(program, "C:\\bash.exe");
        assert!(args.contains(&"-c".to_string()));
        assert!(args.contains(&"claude --foo".to_string()));
    }
    #[cfg(not(target_os = "windows"))]
    {
        assert_eq!(program, "");
        assert!(args.is_empty());
    }
}

// ==================== 注册表 PATH 解析（陈旧 PATH 合并） ====================

#[cfg(target_os = "windows")]
use crate::platform::{parse_registry_path_output, push_path_entries};

// reg query 标准输出：REG_EXPAND_SZ 与 REG_SZ 两类值行均解析出条目
#[test]
#[cfg(target_os = "windows")]
fn ParseRegistryPath_BothTypes_001() {
    let stdout = "\r\nHKEY_CURRENT_USER\\Environment\r\n    Path    REG_EXPAND_SZ    C:\\Users\\u\\.local\\bin;C:\\Tools\r\n\r\n";
    let entries = parse_registry_path_output(stdout);
    assert_eq!(entries, vec!["C:\\Users\\u\\.local\\bin", "C:\\Tools"]);
}

// 含 %VAR% 的未展开条目被跳过（误并入 PATH 会产生无效路径）
#[test]
#[cfg(target_os = "windows")]
fn ParseRegistryPath_SkipUnexpanded_002() {
    let stdout = "    Path    REG_EXPAND_SZ    %USERPROFILE%\\bin;C:\\Absolute\r\n";
    let entries = parse_registry_path_output(stdout);
    assert_eq!(entries, vec!["C:\\Absolute"]);
}

// 空条目（连续分号/首尾分号）被过滤
#[test]
#[cfg(target_os = "windows")]
fn PushPathEntries_SkipEmpty_003() {
    let mut out = Vec::new();
    push_path_entries(&mut out, ";;C:\\A;;C:\\B;");
    assert_eq!(out, vec!["C:\\A", "C:\\B"]);
}

// reg query 失败输出（值不存在/错误信息行）不产出任何条目
#[test]
#[cfg(target_os = "windows")]
fn ParseRegistryPath_ErrorOutput_004() {
    let stdout = "ERROR: The system was unable to find the specified registry key or value.\r\n";
    assert!(parse_registry_path_output(stdout).is_empty());
}
