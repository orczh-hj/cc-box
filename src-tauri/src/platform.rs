//! 跨平台工具模块
//!
//! 统一管理所有平台特定代码，消除跨模块重复。
//! 包含：命令执行、可执行文件查找、输出解码、文件管理器、进程管理、架构检测、Shell 选择、PATH 刷新。

use std::path::Path;
use std::process::Command;
use std::time::Duration;

// ---- 1. Command 装饰 ----

/// Windows 子进程标志：禁止创建控制台窗口
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// 为 Command 设置平台特定的创建标志
///
/// Windows 上调用 `.creation_flags(CREATE_NO_WINDOW)` 抑制子进程控制台窗口。
/// Unix 上无操作。
/// **契约**：`creation_flags` 是整体覆盖语义——需要叠加其他 flag 的调用方
/// （如 broker_client 的进程组隔离）必须在 configure **之后**重设，且重设值
/// 必须包含 CREATE_NO_WINDOW（参见守卫测试 tests/process_spawn_guard.rs）。
pub(crate) fn configure_command(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

/// 创建一个已应用平台默认配置的 Command
pub(crate) fn new_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    configure_command(&mut cmd);
    cmd
}

// ---- 2. 可执行文件查找 ----

/// 判断路径是否可作为 CLI 启动目标。
///
/// `Path::exists()` 对目录同样返回 true，而 which 也可能把目录判为 X_OK；
/// 这类路径直到 execve 才报 EACCES（Mac 上表现为点击会话后终端白屏）。
/// Unix 要求普通文件 + 执行位；Windows 要求 PATHEXT 内的可执行扩展名
/// （无扩展名视为 Git Bash shim，其可执行性交给 shell 判定）。
pub(crate) fn is_runnable_cli(path: &str) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(windows)]
    {
        match Path::new(path).extension().and_then(|e| e.to_str()) {
            None => true,
            Some(ext) => {
                let ext = ext.to_ascii_lowercase();
                matches!(ext.as_str(), "exe" | "cmd" | "bat" | "com")
            }
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        true
    }
}

/// 一次执行的目标选择：显式配置可用，或交给平台按 PATH 查找。
pub(crate) enum CliTarget {
    /// 用户显式配置且校验通过——直接使用该路径
    Explicit(String),
    /// 未配置或配置失效——Unix 按 PATH 解析出可运行文件，Windows 交给 shell 查找
    PathLookup,
}

/// 解析执行目标的唯一入口（检查与 spawn 共用）。
///
/// 只判断“显式配置是否可信”，不枚举 PATH——PATH 查找由执行层按平台规则完成
/// （Unix 复用 `find_executable`，Windows 交给 shell），保持与终端一致的过滤语义。
pub(crate) fn cli_target(configured: Option<&str>) -> CliTarget {
    match configured {
        Some(path) if is_runnable_cli(path) => CliTarget::Explicit(path.to_string()),
        Some(path) => {
            log::warn!(
                "[Platform] Configured Claude path is not runnable: {}, falling back to PATH lookup",
                path
            );
            CliTarget::PathLookup
        }
        None => CliTarget::PathLookup,
    }
}

/// 探测 PATH 中会命中的 claude（仅用于检查展示，不参与执行决策）。
pub(crate) fn probe_cli() -> Option<String> {
    find_executable("claude")
}

/// 用 where (Windows) / which (Unix) 查找可执行文件，返回第一个匹配
pub(crate) fn find_executable(name: &str) -> Option<String> {
    let output = run_locate(name)?;

    if !output.status.success() {
        return None;
    }

    decode_output(&output.stdout)
        .lines()
        .map(|s| s.trim().to_string())
        .find(|s| !s.is_empty() && is_runnable_cli(s))
}

/// 用 where (Windows) / which (Unix) 查找可执行文件，返回所有匹配
pub(crate) fn find_all_executables(name: &str) -> Vec<String> {
    let output = match run_locate(name) {
        Some(o) => o,
        None => {
            log::warn!("[Platform] Failed to run locate for '{}'", name);
            return Vec::new();
        }
    };

    if !output.status.success() {
        log::warn!(
            "[Platform] locate '{}' exited with status: {}",
            name,
            output.status
        );
        let stderr = decode_output(&output.stderr);
        if !stderr.trim().is_empty() {
            log::warn!("[Platform] stderr: {}", stderr.trim());
        }
        log::debug!(
            "[Platform] Current PATH: {}",
            std::env::var("PATH").unwrap_or_default()
        );
        return Vec::new();
    }

    let results: Vec<String> = decode_output(&output.stdout)
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && is_runnable_cli(s))
        .collect();

    log::debug!(
        "[Platform] locate '{}' found {} result(s): {:?}",
        name,
        results.len(),
        results
    );
    results
}

#[cfg(target_os = "windows")]
fn run_locate(name: &str) -> Option<std::process::Output> {
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", "where", name]);
    configure_command(&mut cmd);
    cmd.output().ok()
}

#[cfg(not(target_os = "windows"))]
fn run_locate(name: &str) -> Option<std::process::Output> {
    Command::new("which").arg(name).output().ok()
}

// ---- 3. 输出解码 ----

/// 解码子进程输出为 UTF-8 字符串
///
/// 贪心扫描：每个位置优先尝试 UTF-8 多字节序列，失败再尝试 GBK 双字节，
/// 都不合法才用 U+FFFD 替换。这样 UTF-8 与 GBK 混合输出（如 Claude CLI
/// UTF-8 + Windows cmd.exe GBK）能各自正确解码，互不污染。
/// 全平台统一实现（GBK 在 Unix 也无害，UTF-8 字节流不会被误判）。
pub(crate) fn decode_output(bytes: &[u8]) -> String {
    let mut result = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];

        // ASCII 快速路径
        if b < 0x80 {
            result.push(b as char);
            i += 1;
            continue;
        }

        // 多字节 UTF-8 前导？尝试按 UTF-8 解码
        let utf8_len = utf8_expected_len(b);
        if utf8_len >= 2
            && i + utf8_len <= bytes.len()
            && std::str::from_utf8(&bytes[i..i + utf8_len]).is_ok()
        {
            // SAFETY: 已通过 from_utf8 校验
            let s = std::str::from_utf8(&bytes[i..i + utf8_len]).unwrap();
            result.push_str(s);
            i += utf8_len;
            continue;
        }

        // UTF-8 不合法，尝试 GBK 双字节
        if i + 2 <= bytes.len() && is_gbk_lead(b) && is_gbk_trail(bytes[i + 1]) {
            let (cow, _, _) = encoding_rs::GBK.decode(&bytes[i..i + 2]);
            result.push_str(&cow);
            i += 2;
            continue;
        }

        // 兜底：单字节替换为 U+FFFD
        result.push('\u{FFFD}');
        i += 1;
    }
    result
}

/// 根据 UTF-8 前导字节判断序列期望长度（0 表示非前导：续字节或非法字节）
pub(crate) fn utf8_expected_len(byte: u8) -> usize {
    if byte & 0xE0 == 0xC0 {
        2
    } else if byte & 0xF0 == 0xE0 {
        3
    } else if byte & 0xF8 == 0xF0 {
        4
    } else {
        0
    }
}

/// GBK 双字节字符的首字节范围
pub(crate) fn is_gbk_lead(b: u8) -> bool {
    (0x81..=0xFE).contains(&b)
}

/// GBK 双字节字符的次字节范围
pub(crate) fn is_gbk_trail(b: u8) -> bool {
    (0x40..=0x7E).contains(&b) || (0x80..=0xFE).contains(&b)
}

// ---- 4. 文件管理器 ----

/// 在系统文件管理器中打开指定路径
pub(crate) fn open_in_file_manager(path: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = new_command("explorer");
        cmd.arg(path);
        cmd.spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// 在系统文件管理器中打开所在目录并选中该文件
/// （Windows `explorer /select,` / macOS `open -R` / Linux 打开父目录）
pub(crate) fn reveal_in_file_manager(path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    if !p.exists() {
        return Err(format!("Path not found: {}", path));
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // explorer 的 /select, 与路径必须是同一个参数；explorer 成功时也可能返回非 0，忽略退出码
        new_command("explorer")
            .arg(format!("/select,{}", path))
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .spawn()
            .map_err(|e| format!("Failed to reveal {}: {}", path, e))?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R", path])
            .spawn()
            .map_err(|e| format!("Failed to reveal {}: {}", path, e))?;
    }
    #[cfg(target_os = "linux")]
    {
        // 多数文件管理器不支持"选中"参数，退化为打开父目录
        let dir = p.parent().unwrap_or(p);
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to reveal {}: {}", path, e))?;
    }
    Ok(())
}

// ---- 5. 进程管理 ----

/// 杀死指定名称的所有进程
///
/// Windows: `taskkill /F /IM <name>`，Unix: `pkill -x <name>`。
pub(crate) fn kill_processes_by_name(name: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = new_command("taskkill");
        cmd.args(["/F", "/IM", name]);
        let output = cmd
            .output()
            .map_err(|e| format!("Failed to run taskkill: {}", e))?;
        if !output.status.success() {
            let stderr = decode_output(&output.stderr);
            if !stderr.contains("not found") && !stderr.is_empty() {
                log::warn!("[Platform] kill_processes_by_name stderr: {}", stderr);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let status = Command::new("pkill")
            .args(["-x", name])
            .status()
            .map_err(|e| format!("Failed to run pkill: {}", e))?;
        if !status.success() {
            log::warn!(
                "[Platform] pkill exited non-zero (may be no processes)"
            );
        }
    }
    Ok(())
}

/// 检查指定名称的进程是否存在
pub(crate) fn is_process_running(name: &str) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = new_command("tasklist");
        cmd.args(["/FI", &format!("IMAGENAME eq {}", name), "/NH"]);
        let output = cmd
            .output()
            .map_err(|e| format!("Failed to run tasklist: {}", e))?;
        let stdout = decode_output(&output.stdout);
        Ok(stdout.contains(name))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let status = Command::new("pgrep")
            .args(["-x", name])
            .status()
            .map_err(|e| format!("Failed to run pgrep: {}", e))?;
        Ok(status.success())
    }
}

/// 指定 PID 是否仍存活。0 视为无效/已退出。
pub(crate) fn is_pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        // STILL_ACTIVE 是 Win32 宏，windows-sys 未导出
        const STILL_ACTIVE: u32 = 259;
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return false;
        }
        let mut code = 0u32;
        let ok = unsafe { GetExitCodeProcess(handle, &mut code) } != 0;
        unsafe {
            let _ = CloseHandle(handle);
        }
        ok && code == STILL_ACTIVE
    }
    #[cfg(unix)]
    {
        let rc = unsafe { libc::kill(pid as i32, 0) };
        rc == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }
}

/// 终止指定 PID。`force=true` 时 Unix 用 SIGKILL；Windows 始终是 TerminateProcess。
/// 拒绝终止当前进程（防止误杀 Broker/GUI 自身）。
pub(crate) fn terminate_pid(pid: u32, force: bool) -> Result<(), String> {
    if pid == 0 {
        return Err("invalid pid".to_string());
    }
    if pid == std::process::id() {
        return Err("refuse to terminate current process".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, TerminateProcess, PROCESS_TERMINATE,
        };
        let _ = force;
        let handle = unsafe { OpenProcess(PROCESS_TERMINATE, 0, pid) };
        if handle.is_null() {
            return Err(format!(
                "OpenProcess failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        let ok = unsafe { TerminateProcess(handle, 1) } != 0;
        unsafe {
            let _ = CloseHandle(handle);
        }
        if ok {
            Ok(())
        } else {
            Err(format!(
                "TerminateProcess failed: {}",
                std::io::Error::last_os_error()
            ))
        }
    }
    #[cfg(unix)]
    {
        let sig = if force { libc::SIGKILL } else { libc::SIGTERM };
        let rc = unsafe { libc::kill(pid as i32, sig) };
        if rc == 0 {
            Ok(())
        } else {
            Err(format!(
                "kill({}) failed: {}",
                pid,
                std::io::Error::last_os_error()
            ))
        }
    }
}

// ---- 6. 架构检测 ----

/// 获取当前平台标识字符串
///
/// Windows: "win32-x64" 或 "win32-arm64"
/// macOS: "darwin-arm64" 或 "darwin-x64"
/// Linux: "linux-x64" / "linux-x64-musl" / "linux-arm64" / "linux-arm64-musl"
pub(crate) fn get_platform_id() -> String {
    #[cfg(target_os = "windows")]
    {
        if std::env::var("PROCESSOR_ARCHITECTURE")
            .unwrap_or_default()
            .contains("ARM64")
        {
            "win32-arm64".to_string()
        } else {
            "win32-x64".to_string()
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = Command::new("sysctl")
            .args(["-n", "hw.optional.arm64"])
            .output()
        {
            if output.status.success() {
                let val = String::from_utf8_lossy(&output.stdout);
                if val.trim() == "1" {
                    return "darwin-arm64".to_string();
                }
            }
        }
        "darwin-x64".to_string()
    }
    #[cfg(target_os = "linux")]
    {
        let arch = Command::new("uname")
            .arg("-m")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();

        if arch.contains("aarch64") || arch.contains("arm64") {
            if std::path::Path::new("/lib/libc.musl-aarch64.so.1").exists() {
                "linux-arm64-musl".to_string()
            } else {
                "linux-arm64".to_string()
            }
        } else if std::path::Path::new("/lib/libc.musl-x86_64.so.1").exists() {
            "linux-x64-musl".to_string()
        } else {
            "linux-x64".to_string()
        }
    }
}

// ---- 7. Shell 选择 ----

/// 获取启动 Claude CLI 的 shell 程序和参数（仅 Windows 使用）
///
/// `git_bash_path` 传入检测到的 Git Bash 路径，为 None 时回退到
/// PowerShell。Unix 不经 shell 中转（pty.rs 直接 exec claude 完整路径），
/// 保留签名仅供跨平台编译与测试引用。
pub(crate) fn get_claude_shell(
    claude_cmd: &str,
    git_bash_path: Option<&str>,
) -> (String, Vec<String>) {
    #[cfg(target_os = "windows")]
    {
        if let Some(git_bash) = git_bash_path {
            (
                git_bash.to_string(),
                vec!["-c".to_string(), claude_cmd.to_string()],
            )
        } else {
            (
                "powershell.exe".to_string(),
                vec![
                    "-NoLogo".to_string(),
                    "-Command".to_string(),
                    claude_cmd.to_string(),
                ],
            )
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (claude_cmd, git_bash_path);
        (String::new(), Vec::new())
    }
}

/// 获取 PTY 默认 shell
pub(crate) fn get_default_shell() -> (&'static str, Vec<&'static str>) {
    #[cfg(target_os = "windows")]
    {
        ("cmd.exe", vec![])
    }
    #[cfg(not(target_os = "windows"))]
    {
        ("/bin/bash", vec!["-i"])
    }
}

// ---- 8. PATH 刷新 ----

/// 刷新进程 PATH 环境变量（修复 GUI 应用继承问题）
///
/// Windows: 添加便携版安装目录到 PATH。
/// Unix: 从登录 shell 获取完整 PATH。
pub(crate) fn refresh_path() {
    #[cfg(target_os = "windows")]
    {
        refresh_path_windows();
    }
    #[cfg(unix)]
    {
        refresh_path_unix();
    }
}

#[cfg(target_os = "windows")]
fn refresh_path_windows() {
    let mut path = std::env::var("PATH").unwrap_or_default();

    let user_profile = std::env::var("USERPROFILE").unwrap_or_else(|_| {
        format!(
            "C:\\Users\\{}",
            std::env::var("USERNAME").unwrap_or_default()
        )
    });

    let local_app_data = std::env::var("LOCALAPPDATA")
        .unwrap_or_else(|_| format!("{}\\AppData\\Local", user_profile));

    // 注册表 PATH 合并：Broker/托盘拉起的窗口继承父进程创建时的 PATH 快照，
    // 用户在此期间新装的软件（写入注册表）不在快照里——`where git` 等探测
    // 全部失败。把注册表用户/系统 PATH 中进程缺失的条目补进进程 PATH。
    for extra in read_registry_path_extras(&path) {
        log::info!("[Platform] Merged registry PATH entry missing from process: {}", extra);
        path = format!("{};{}", path, extra);
    }

    // Claude: %USERPROFILE%\.local\bin
    let claude_dir = format!("{}\\.local\\bin", user_profile);
    if Path::new(&claude_dir).exists() {
        let lower_path = path.to_lowercase();
        if !lower_path.contains(&claude_dir.to_lowercase()) {
            path = format!("{};{}", claude_dir, path);
            log::info!("[Platform] Added Claude to PATH: {}", claude_dir);
        }
    }

    // Git 便携版: %LOCALAPPDATA%\PortableGit\bin
    let git_bin = format!("{}\\PortableGit\\bin", local_app_data);
    if Path::new(&git_bin).exists() {
        let lower_path = path.to_lowercase();
        if !lower_path.contains(&git_bin.to_lowercase()) {
            path = format!("{};{}", git_bin, path);
            log::info!("[Platform] Added PortableGit to PATH: {}", git_bin);
        }
    }

    std::env::set_var("PATH", &path);
    log::debug!("[Platform] Windows PATH refreshed");
}

/// 解析 `reg query` PATH 输出中的条目，返回 (注册表条目列表)
///
/// 输出形如 `    Path    REG_EXPAND_SZ    C:\a;C:\b`；含 `%VAR%` 未展开形式的
/// 条目跳过（reg query 不展开 REG_EXPAND_SZ，误并入 PATH 会产生无效条目）。
#[cfg(target_os = "windows")]
pub(crate) fn parse_registry_path_output(stdout: &str) -> Vec<String> {
    let mut entries = Vec::new();
    for line in stdout.lines() {
        // 值行：缩进 + 名称 + 类型 + 数据
        if let Some(pos) = line.find("REG_EXPAND_SZ") {
            let data = &line[pos + "REG_EXPAND_SZ".len()..];
            push_path_entries(&mut entries, data);
        } else if let Some(pos) = line.find("REG_SZ") {
            let data = &line[pos + "REG_SZ".len()..];
            push_path_entries(&mut entries, data);
        }
    }
    entries
}

/// 拆分 PATH 数据并过滤（纯函数，可单测）
#[cfg(target_os = "windows")]
pub(crate) fn push_path_entries(out: &mut Vec<String>, data: &str) {
    for entry in data.split(';') {
        let entry = entry.trim();
        if entry.is_empty() || entry.contains('%') {
            continue;
        }
        out.push(entry.to_string());
    }
}

/// 读注册表（HKCU + HKLM）PATH，返回进程 PATH 中缺失的条目
#[cfg(target_os = "windows")]
fn read_registry_path_extras(current_path: &str) -> Vec<String> {
    let current: std::collections::HashSet<String> = current_path
        .split(';')
        .map(|e| e.trim().to_lowercase())
        .filter(|e| !e.is_empty())
        .collect();

    let mut extras = Vec::new();
    for key in [
        r"HKCU\Environment",
        r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
    ] {
        let mut cmd = new_command("reg");
        cmd.args(["query", key, "/v", "Path"]);
        if let Ok(output) = cmd.output() {
            if output.status.success() {
                for entry in parse_registry_path_output(&String::from_utf8_lossy(&output.stdout)) {
                    if !current.contains(&entry.to_lowercase()) {
                        extras.push(entry);
                    }
                }
            }
        }
    }
    extras
}

// ---- 系统代理设置 ----

/// 系统代理里的 https 代理地址（带协议前缀）。没开、读不到、PAC 脚本都返回 `None`。
///
/// 给出站网关用（`net::read_system_proxy_setting`）：reqwest 自己读系统代理会读进进程级缓存，
/// Broker 启动后才打开的代理它看不见，所以由这里每次现读。
/// Windows 直接读注册表而不起 `reg query` 子进程：调用方在 tokio 异步上下文里，`Command::output()` 会阻塞 worker
#[cfg(target_os = "windows")]
pub(crate) fn read_https_proxy() -> Option<String> {
    const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings";
    let enabled = read_internet_setting_u32(KEY, "ProxyEnable") == Some(1);
    let pac = read_internet_setting_string(KEY, "AutoConfigURL").is_some_and(|url| !url.trim().is_empty());
    let server = read_internet_setting_string(KEY, "ProxyServer");
    parse_windows_proxy_server(enabled, pac, server.as_deref())
}

/// `RegGetValueW`：直接按子键路径读一个值，不用 open / close。类型不对、不存在都返回 `None`
#[cfg(target_os = "windows")]
fn read_internet_setting_raw(key: &str, name: &str, expected_type: u32) -> Option<Vec<u8>> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER};
    let subkey: Vec<u16> = key.encode_utf16().chain(std::iter::once(0)).collect();
    let value: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut size: u32 = 0;
    // 第一次只问长度
    let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, subkey.as_ptr(), value.as_ptr(), expected_type, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) };
    if status != 0 || size == 0 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, subkey.as_ptr(), value.as_ptr(), expected_type, std::ptr::null_mut(), buffer.as_mut_ptr().cast(), &mut size) };
    (status == 0).then_some(buffer)
}

#[cfg(target_os = "windows")]
fn read_internet_setting_u32(key: &str, name: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::RRF_RT_REG_DWORD;
    let bytes = read_internet_setting_raw(key, name, RRF_RT_REG_DWORD)?;
    Some(u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?))
}

#[cfg(target_os = "windows")]
fn read_internet_setting_string(key: &str, name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::RRF_RT_REG_SZ;
    let bytes = read_internet_setting_raw(key, name, RRF_RT_REG_SZ)?;
    let units: Vec<u16> = bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
    let text = String::from_utf16_lossy(&units);
    Some(text.trim_end_matches('\0').trim().to_string()).filter(|s| !s.is_empty())
}

/// 非 Windows：读系统代理设置（mac 走 `scutil --proxy`）
#[cfg(not(target_os = "windows"))]
pub(crate) fn read_https_proxy() -> Option<String> {
    read_https_proxy_unix()
}

/// `Internet Settings` 里的三个值 → https 代理地址。
/// `ProxyServer` 两种写法：`host:port`（所有协议同一个代理）；`http=a:1;https=b:2`（按协议，取 `https`，
/// 没有就用 `http`）。开了 PAC（`AutoConfigURL`）时代理地址不固定，不猜；PAC 与手动代理同时开时系统以 PAC 为准
pub(crate) fn parse_windows_proxy_server(enabled: bool, pac: bool, server: Option<&str>) -> Option<String> {
    if !enabled || pac {
        return None;
    }
    let server = server?.trim();
    if server.is_empty() {
        return None;
    }
    if !server.contains('=') {
        return Some(format!("http://{server}"));
    }
    let entry = |scheme: &str| {
        server.split(';').find_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            (key.trim().eq_ignore_ascii_case(scheme)).then(|| value.trim().to_string()).filter(|v| !v.is_empty())
        })
    };
    let address = entry("https").or_else(|| entry("http"))?;
    if address.contains("://") {
        Some(address)
    } else {
        Some(format!("http://{address}"))
    }
}

/// mac：`scutil --proxy` 输出里的 `HTTPSProxy` + `HTTPSPort`（键名就是这两个，别凭印象写）。
/// `HTTPSEnable` 为 0、没有 HTTPSProxy、没有端口、输出形状不认识都返回 `None`——
/// 没有端口的地址会连到 80 被拒，不如不走代理
pub(crate) fn parse_scutil_proxy(stdout: &str) -> Option<String> {
    let value = |key: &str| -> Option<String> {
        let line = stdout.lines().find(|l| l.trim_start().starts_with(&format!("{key} : ")))?;
        line.trim_start().strip_prefix(&format!("{key} : ")).map(|v| v.trim().trim_matches('"').to_string())
    };
    if value("HTTPSEnable").as_deref() == Some("0") {
        return None;
    }
    let host = value("HTTPSProxy").filter(|host| !host.is_empty())?;
    let port = value("HTTPSPort").filter(|port| !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()))?;
    Some(format!("http://{host}:{port}"))
}

#[cfg(unix)]
fn read_https_proxy_unix() -> Option<String> {
    // 在独立线程里跑并限时：调用方在 tokio worker 上（客户端构建闭包是同步的），
    // scutil 挂住时不能把 Broker 的运行时一起拖住。本机调用通常几十毫秒
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut cmd = new_command("scutil");
        cmd.args(["--proxy"]);
        let parsed = cmd
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| parse_scutil_proxy(&String::from_utf8_lossy(&output.stdout)));
        let _ = tx.send(parsed);
    });
    match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(parsed) => parsed.flatten(),
        Err(_) => {
            log::warn!("[net] scutil --proxy did not answer in time; treating the system proxy as off");
            None
        }
    }
}

#[cfg(unix)]
fn refresh_path_unix() {
    let shell =
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    log::info!(
        "[Platform] Refreshing PATH via: {} -l -c 'printenv PATH'",
        shell
    );
    log::debug!(
        "[Platform] Original PATH: {}",
        std::env::var("PATH").unwrap_or_default()
    );

    let output = Command::new(&shell)
        .args(["-l", "-c", "printenv PATH"])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            let login_path =
                String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !login_path.is_empty() {
                log::info!(
                    "[Platform] PATH refreshed from login shell ({} entries)",
                    login_path.split(':').count()
                );
                log::debug!("[Platform] Refreshed PATH: {}", login_path);
                std::env::set_var("PATH", &login_path);
            } else {
                log::warn!(
                    "[Platform] Login shell returned empty PATH, keeping default"
                );
            }
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            log::warn!(
                "[Platform] Login shell failed (exit {}): {}",
                output.status,
                stderr.trim()
            );
        }
        Err(e) => {
            log::warn!("[Platform] Failed to run '{}': {}", shell, e);
        }
    }
}
