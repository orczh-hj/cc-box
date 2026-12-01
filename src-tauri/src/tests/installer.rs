use crate::installer::{
    cancel_all_auto_installs, clean_and_prepend_path, clean_rc_content,
    configure_credential_helper, decide_download_action, extract_semver, is_newer_version,
    parse_version_output, register_auto_install, release_auto_install, ClaudeVersionEntry,
    DownloadAction,
};

// 版本解析：CLI 输出按空白分词取第一个 x.y.z，四段只取前三段，容忍 \r\n；
// extract_semver 要求至少三段数字，纯文本/两段返回 None（真值为 semver 格式约定）
#[test]
fn ParseVersion_ExtractTable_001() {
    let cases = [
        ("1.0.33", Some("1.0.33")),
        ("claude 1.0.33", Some("1.0.33")),
        ("@anthropic-ai/claude-code 1.0.33", Some("1.0.33")),
        ("", None),
        ("no version here", None),
        ("1.0.33.1", Some("1.0.33")),
        ("claude 1.0.33\r\n", Some("1.0.33")),
    ];
    for (input, want) in cases {
        assert_eq!(
            parse_version_output(input),
            want.map(|s| s.to_string()),
            "parse_version_output input {:?}",
            input
        );
    }

    let semver_cases = [
        ("1.2.3", Some("1.2.3")),
        ("v1.2.3-beta", Some("1.2.3")),
        ("hello", None),
        ("1.2", None),
    ];
    for (input, want) in semver_cases {
        assert_eq!(
            extract_semver(input),
            want.map(|s| s.to_string()),
            "extract_semver input {:?}",
            input
        );
    }
}

// 版本比较按数值逐段比较（不是字符串比较），缺段按 0 补齐：相同→false、更旧→false
#[test]
fn IsNewer_CompareTable_001() {
    let cases = [
        ("1.0.33", "1.0.30", true),
        ("1.1.0", "1.0.33", true),
        ("2.0.0", "1.9.9", true),
        ("1.0.33", "1.0.33", false),
        ("1.0.30", "1.0.33", false),
        ("v1.0.33", "v1.0.30", true),
        ("1.0.33", "1.0", true),
    ];
    for (latest, current, want) in cases {
        assert_eq!(
            is_newer_version(latest, current),
            want,
            "latest {:?} current {:?}",
            latest,
            current
        );
    }
}

// PATH 前置：目标目录（大小写不敏感）的所有旧条目移除后置于最前，其余保持顺序
#[test]
fn CleanPrepend_PathTable_001() {
    let cases = [
        ("", "/usr/bin", ':', "/usr/bin"),
        (
            "/usr/bin:/usr/local/bin",
            "/home/user/.local/bin",
            ':',
            "/home/user/.local/bin:/usr/bin:/usr/local/bin",
        ),
        (
            "/usr/bin:/HOME/USER/.local/bin:/usr/local/bin",
            "/home/user/.local/bin",
            ':',
            "/home/user/.local/bin:/usr/bin:/usr/local/bin",
        ),
        (
            "/usr/bin:/usr/local/bin",
            "/usr/bin",
            ':',
            "/usr/bin:/usr/local/bin",
        ),
        (
            "C:\\Windows;C:\\System32",
            "C:\\Users\\test\\.local\\bin",
            ';',
            "C:\\Users\\test\\.local\\bin;C:\\Windows;C:\\System32",
        ),
        (
            "C:\\Windows;C:\\USERS\\TEST\\.LOCAL\\BIN;C:\\System32",
            "c:\\users\\test\\.local\\bin",
            ';',
            "c:\\users\\test\\.local\\bin;C:\\Windows;C:\\System32",
        ),
        // 尾部分隔符切出的空条目原样保留在末尾（不影响功能，但不应被丢到别处）
        (
            "/usr/bin:",
            "/home/user/.local/bin",
            ':',
            "/home/user/.local/bin:/usr/bin:",
        ),
        (
            "/usr/bin:/home/user/.local/bin:/usr/local/bin:/home/user/.local/bin",
            "/home/user/.local/bin",
            ':',
            "/home/user/.local/bin:/usr/bin:/usr/local/bin",
        ),
    ];
    for (path, dir, sep, want) in cases {
        assert_eq!(
            clean_and_prepend_path(path, dir, sep),
            want,
            "path {:?} dir {:?}",
            path,
            dir
        );
    }
}

// rc 清理：含 marker 的行（大小写不敏感、两种格式）全部移除，其他行保留，
// 缺尾换行时补上，export 行始终以换行结尾
#[test]
fn CleanRcContent_Table_001() {
    let markers = ["/home/user/.local/bin", "$HOME/.local/bin"];
    let export_line = "export PATH=\"$HOME/.local/bin:$PATH\"";
    // (原内容, 结果中含 .local/bin 的行数, 必须保留的片段)
    let cases = [
        ("", 1, vec![]),
        (
            "export PATH=\"/usr/bin:$PATH\"\nalias ll='ls -la'\n",
            1,
            vec!["alias ll='ls -la'"],
        ),
        (
            "export PATH=\"/usr/bin:$PATH\"\nexport PATH=\"$HOME/.local/bin:$PATH\"\nalias ll='ls -la'\n",
            1,
            vec!["alias ll='ls -la'"],
        ),
        ("export PATH=\"/HOME/USER/.LOCAL/BIN:$PATH\"\n", 1, vec![]),
        ("alias ll='ls -la'", 1, vec!["alias ll='ls -la'\n"]),
        (
            "export PATH=\"$HOME/.local/bin:$PATH\"\nexport PATH=\"/usr/bin:$PATH\"\nexport PATH=\"/home/user/.local/bin:$PATH\"\n",
            1,
            vec!["export PATH=\"/usr/bin:$PATH\""],
        ),
    ];
    for (content, want_count, keep) in cases {
        let result = clean_rc_content(content, &markers, export_line);
        let lines: Vec<&str> = result.lines().collect();
        let count = lines.iter().filter(|l| l.contains(".local/bin")).count();
        assert_eq!(count, want_count, "input {:?}", content);
        for fragment in keep {
            assert!(result.contains(fragment), "input {:?} 缺少 {:?}", content, fragment);
        }
        assert!(
            result.ends_with(&format!("{}\n", export_line)),
            "input {:?} export 行应在末尾，实际 {:?}",
            content,
            result
        );
    }
}

// 版本条目缺 platforms 字段时反序列化失败（强约束）
#[test]
fn ClaudeVersionEntry_MissingPlatforms_001() {
    let json = r#"{ "version": "1.0.0", "release_date": "2026-01-01" }"#;
    let result: Result<ClaudeVersionEntry, _> = serde_json::from_str(json);
    assert!(result.is_err());
}

// 下载决策真值表：取消优先于一切；未取消时缓存存在且 size 相等才复用
#[test]
fn DecideDownload_TruthTable_001() {
    // (cache_exists, cache_size, expected_size, cancelled, 期望)
    let cases = [
        (false, 0, 100, false, DownloadAction::Download),
        (true, 50, 100, false, DownloadAction::Download),
        (true, 100, 100, false, DownloadAction::ReuseCache),
        (true, 100, 100, true, DownloadAction::Cancelled),
        (false, 0, 100, true, DownloadAction::Cancelled),
        // 空文件对 0 期望：等值匹配 → 复用
        (true, 0, 0, false, DownloadAction::ReuseCache),
    ];
    for (cache_exists, cache_size, expected_size, cancelled, want) in cases {
        assert_eq!(
            decide_download_action(cache_exists, cache_size, expected_size, cancelled),
            want,
            "cache_exists {:?} cache_size {} expected {} cancelled {:?}",
            cache_exists,
            cache_size,
            expected_size,
            cancelled
        );
    }
}

// ============================================
// 自动安装 in-flight 互斥测试
// （bug 复现背景：同一依赖可并发跑两路安装，旧下载持续发进度事件，
//  新一轮进度条被两路事件来回改写；且固定归档路径被下一轮截断互相拆台）
// ============================================

// 全局 map 是共享状态，cargo test 默认并行——三个测试共用一把锁串行，
// 否则 CancelAll 的「无活动任务」断言会撞上其他测试持有的注册
static GATE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

// 同一 item 二次注册被拒绝（互斥）；释放后可重新注册
#[test]
fn AutoInstallGate_SameItemMutex_001() {
    let _guard = GATE_TEST_LOCK.lock().unwrap();
    let item = "test-mutex-a";
    let first = register_auto_install(item);
    assert!(first.is_some(), "首次注册应成功");
    // 互斥：活动任务存在期间，同 item 的再次注册必须被拒绝
    let second = register_auto_install(item);
    assert!(second.is_none(), "同 item 并发注册应被拒绝");
    // 释放后可重新注册
    release_auto_install(item);
    let third = register_auto_install(item);
    assert!(third.is_some(), "释放后应允许重新注册");
    release_auto_install(item);
}

// 不同 item 可并存（Claude 与 Git 并发安装是正常路径）
#[test]
fn AutoInstallGate_DifferentItemsCoexist_001() {
    let _guard = GATE_TEST_LOCK.lock().unwrap();
    let a = register_auto_install("test-coexist-a");
    let b = register_auto_install("test-coexist-b");
    assert!(a.is_some() && b.is_some(), "不同 item 应可并发注册");
    // 任一完成释放不得清掉另一 item 的标志（旧单槽位实现会互相覆盖）
    release_auto_install("test-coexist-a");
    let b_again = register_auto_install("test-coexist-b");
    assert!(b_again.is_none(), "释放 a 不应影响 b 的互斥");
    release_auto_install("test-coexist-b");
}

// cancel_all_auto_installs 只影响当前活动标志，且释放后无活动可取消
#[test]
fn AutoInstallGate_CancelAll_001() {
    use std::sync::atomic::Ordering;
    let _guard = GATE_TEST_LOCK.lock().unwrap();
    let item = "test-cancel-a";
    assert!(!cancel_all_auto_installs(), "无活动任务时应返回 false");
    let flag = register_auto_install(item).expect("注册失败");
    assert!(cancel_all_auto_installs(), "有活动任务时应返回 true");
    assert!(flag.load(Ordering::SeqCst), "取消后标志应为 true");
    release_auto_install(item);
}

// ============================================
// 便携版 Git 凭据助手
// （bug 复现背景：包内系统配置的 credential.helper 是 Git for Windows 的
//  `helper-selector`——首次需要凭据时弹 GUI 选择框等用户点选。静默解压后
//  原样保留：CC-Box 后台执行 git 时窗口无人点击，进程挂到 120s 超时；
//  用户在终端里也只看到一个英文选择框）
// ============================================

#[cfg(target_os = "windows")]
mod credential_helper {
    use super::configure_credential_helper;
    use std::path::Path;

    /// 包内 etc/gitconfig 的 credential 段默认值
    const PACKAGED_GITCONFIG: &str =
        "[core]\n\tautocrlf = true\n[credential]\n\thelper = helper-selector\n";

    fn git_exe() -> String {
        crate::platform::find_executable("git").expect("测试需要 PATH 中有 git")
    }

    /// 用 git 自己读回配置文件里某个键的全部值
    fn config_get_all(git: &str, config_file: &Path, key: &str) -> Vec<String> {
        let out = crate::platform::new_command(git)
            .args(["config", "--file", &config_file.to_string_lossy(), "--get-all", key])
            .output()
            .expect("spawn git");
        assert!(
            out.status.success(),
            "git config 读取 {} 失败: {}",
            key,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .collect()
    }

    /// helper 须是 `!"<路径>"`：引号内的路径用正斜杠（gitconfig 里反斜杠是
    /// 转义符，会改写路径甚至让整个文件报 bad config line）且就是传入的 GCM 文件
    fn assert_gcm_command(value: &str, gcm_exe: &Path) {
        let path = value
            .strip_prefix("!\"")
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or_else(|| panic!("credential.helper 应为 !\"<路径>\" 形式，实际 {:?}", value));
        assert!(!path.contains('\\'), "路径应使用正斜杠，实际 {:?}", value);
        assert!(
            std::fs::canonicalize(path).ok() == std::fs::canonicalize(gcm_exe).ok(),
            "helper 应指向传入的 GCM {:?}，实际 {:?}",
            gcm_exe,
            path
        );
    }

    // 包内默认的 helper-selector 被换成 GCM 命令，同文件其他配置原样保留
    #[test]
    fn Installer_CredHelper_ReplacesDefault_001() {
        let git = git_exe();
        let dir = tempfile::tempdir().expect("临时目录");
        let config_file = dir.path().join("gitconfig");
        std::fs::write(&config_file, PACKAGED_GITCONFIG).expect("写入包内默认配置");
        let gcm_exe = dir.path().join("mingw64").join("bin").join("git-credential-manager.exe");
        std::fs::create_dir_all(gcm_exe.parent().unwrap()).expect("创建占位目录");
        std::fs::write(&gcm_exe, b"").expect("创建占位文件");

        configure_credential_helper(Path::new(&git), &config_file, &gcm_exe).expect("配置凭据助手");

        let values = config_get_all(&git, &config_file, "credential.helper");
        assert_eq!(values.len(), 1, "credential.helper 应只剩一个值，实际 {:?}", values);
        assert_gcm_command(&values[0], &gcm_exe);
        assert_eq!(
            config_get_all(&git, &config_file, "core.autocrlf"),
            vec!["true".to_string()],
            "同文件的其他配置项应原样保留"
        );
    }

    // 安装目录含空格时 helper 命令仍带引号（不加引号会被 shell 按空格拆开）
    #[test]
    fn Installer_CredHelper_PathWithSpaces_002() {
        let git = git_exe();
        let dir = tempfile::tempdir().expect("临时目录");
        let config_file = dir.path().join("gitconfig");
        std::fs::write(&config_file, PACKAGED_GITCONFIG).expect("写入包内默认配置");
        let gcm_exe = dir
            .path()
            .join("Portable Git")
            .join("mingw64")
            .join("bin")
            .join("git-credential-manager.exe");
        std::fs::create_dir_all(gcm_exe.parent().unwrap()).expect("创建占位目录");
        std::fs::write(&gcm_exe, b"").expect("创建占位文件");

        configure_credential_helper(Path::new(&git), &config_file, &gcm_exe).expect("配置凭据助手");

        let values = config_get_all(&git, &config_file, "credential.helper");
        assert_eq!(values.len(), 1, "credential.helper 应只剩一个值，实际 {:?}", values);
        assert_gcm_command(&values[0], &gcm_exe);
    }
}
