pub mod cli;
mod transcript;
mod pty;
mod pty_decoder;
mod commands;
mod codex_oauth;
mod store;
mod store_edit;
mod checks;
mod mcp;
mod logger;
mod hook_events;
mod hook_server;
mod hook_config;
mod installer;
mod providers;
mod provider_protocol;
mod provider_usage;
mod provider_proxy;
mod net;
mod platform;
mod file_lock;
mod remote_state;
mod remote_server;
mod remote_client;
mod gateway;
mod gateway_proto;
mod broker;
mod broker_client;
mod file_transfer;
mod rpc_dispatch;
mod stats;
mod events;
mod third_party_notices;
#[cfg(test)]
mod tests;

use tauri::Manager;
use tauri::Emitter;

/// 全局缓存环境检查结果（setup 前执行，仅一次）
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

/// GUI 主进程句柄：Broker 要求关闭/重启窗口时由 broker_client 调用。
static GUI_APP_HANDLE: OnceLock<tauri::AppHandle> = OnceLock::new();

/// 全局句柄只读访问（无窗口的测试环境为 None）：后台任务（如插件市场
/// CLI 流式输出）emit 桌面事件时使用，免得命令签名处处携带 AppHandle
pub(crate) fn gui_app_handle() -> Option<&'static tauri::AppHandle> {
    GUI_APP_HANDLE.get()
}
/// 新建窗口注册后 Broker 很快下发 openRemote；前端可能尚未挂载监听。
/// 记录最近一次请求，前端启动时取走（5s 内有效）。
static PENDING_OPEN_REMOTE_MS: AtomicU64 = AtomicU64::new(0);
/// 托盘「更新到新版本」请求（与 openRemote 同机制：前端尚未挂载时暂存 5s）
static PENDING_OPEN_UPDATE_MS: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 结束本 GUI：先杀掉全部 PTY，再退出 Tauri 事件循环。
/// Broker 下发的 `WindowCommand::Close` 走这里（测试环境无窗口句柄时安全返回）。
pub(crate) fn request_gui_exit() {
    if let Some(manager) = pty::get_pty_manager() {
        manager.kill_all();
    }
    match GUI_APP_HANDLE.get() {
        Some(handle) => {
            log::info!("[gui] exit requested by broker");
            handle.exit(0);
        }
        None => log::warn!("[gui] exit requested before app handle init; ignored"),
    }
}

/// 当前 GUI 窗口标题（注册时上报给 Broker，供托盘窗口列表展示）。
pub(crate) fn gui_window_title() -> Option<String> {
    let handle = GUI_APP_HANDLE.get()?;
    let window = handle.get_webview_window("main")?;
    window
        .title()
        .ok()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

/// 还原、显示并聚焦本窗口（托盘“显示”）。
pub(crate) fn request_gui_show() {
    if let Some(handle) = GUI_APP_HANDLE.get() {
        if let Some(window) = handle.get_webview_window("main") {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }
}

/// 请求前端打开远程连接面板（托盘“远程连接”）。
pub(crate) fn request_gui_open_remote() {
    PENDING_OPEN_REMOTE_MS.store(now_ms(), Ordering::SeqCst);
    if let Some(handle) = GUI_APP_HANDLE.get() {
        let _ = handle.emit("open-remote-panel", ());
    }
}

/// 前端启动时领取尚未消费的 openRemote 请求（5s 内有效）。
pub(crate) fn take_pending_open_remote() -> bool {
    let ts = PENDING_OPEN_REMOTE_MS.swap(0, Ordering::SeqCst);
    ts != 0 && now_ms().saturating_sub(ts) < 5_000
}

/// 请求前端打开设置 → 更新（托盘「更新到新版本」）。
pub(crate) fn request_gui_open_update() {
    PENDING_OPEN_UPDATE_MS.store(now_ms(), Ordering::SeqCst);
    if let Some(handle) = GUI_APP_HANDLE.get() {
        let _ = handle.emit("open-update", ());
    }
}

/// 前端启动时领取尚未消费的 openUpdate 请求（5s 内有效）。
pub(crate) fn take_pending_open_update() -> bool {
    let ts = PENDING_OPEN_UPDATE_MS.swap(0, Ordering::SeqCst);
    ts != 0 && now_ms().saturating_sub(ts) < 5_000
}
static CHECK_RESULTS: LazyLock<Mutex<Vec<checks::CheckResult>>> = LazyLock::new(|| {
    let result = checks::run_checks();
    for failed in result.failed_checks() {
        log::error!("[Check Failed] {}: {}", failed.name, failed.message);
    }
    if result.all_passed() {
        log::info!("Environment checks passed");
    }
    Mutex::new(result.checks)
});

/// 获取缓存的检查结果
pub fn get_check_results() -> Vec<checks::CheckResult> {
    CHECK_RESULTS.lock().unwrap().clone()
}

/// 重新运行检查并更新缓存
pub fn rerun_checks() -> Vec<checks::CheckResult> {
    let result = checks::run_checks();
    for failed in result.failed_checks() {
        log::error!("[Check Failed] {}: {}", failed.name, failed.message);
    }
    if result.all_passed() {
        log::info!("Environment checks passed");
    }
    let mut cache = CHECK_RESULTS.lock().unwrap();
    *cache = result.checks.clone();
    result.checks
}

/// Broker 模式：纯 tokio 无头进程（无 Tauri 窗口/托盘初始化）。
pub fn run_broker_headless() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to build broker runtime");
    rt.block_on(broker::run_headless());
}

/// Broker 模式入口：Windows/macOS 带托盘，Linux 无头（托盘缺失时优雅降级）。
pub fn run_broker() {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        run_broker_with_tray();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        run_broker_headless();
    }
}

/// `--quit-broker`：无托盘/无窗口场景下发送退出请求（会关闭所有窗口）。
pub fn quit_broker_blocking() -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(broker_client::control_direct(
        gateway_proto::BrokerOp::Quit,
    ))
    .map(|_| ())
}

/// 统一构造 Tauri Context（Broker 托盘 / GUI 共用）。
///
/// macOS 上 `generate_context!()` 会经 embed_plist 生成
/// `#[no_mangle] static _EMBED_INFO_PLIST`，同一二进制重复展开即重复符号。
/// 因此宏只能在单一位置展开，两种启动模式复用同一构造函数。
fn app_context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn run_broker_with_tray() {
    tauri::Builder::default()
        // 托盘破坏性操作的原生确认对话框
        .plugin(tauri_plugin_dialog::init())
        // 托盘更新提示：Broker 常驻期间定期检查新版本
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();
            // 托盘不在这里装：必须等 broker 线程拿到单实例锁且 IPC 入口就绪后
            // 再装（run_headless_with 的 on_ready）。否则竞态拉起的第二个 broker
            // 进程会先装图标再因锁失败退出，Windows 上留下僵尸托盘图标
            // （macOS 表现为菜单栏图标闪烁）。
            // 托盘更新红点：Broker 常驻期间定期检查新版本
            broker::update::spawn_checker(handle.clone());

            // Broker 服务跑在独立 tokio 线程；Tauri 事件循环只负责托盘
            let tray_handle = handle.clone();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                    .expect("failed to build broker runtime");
                rt.block_on(async move {
                    broker::run_headless_with(Some(Box::new(move || {
                        let install_handle = tray_handle.clone();
                        // 托盘须在主线程安装；退出竞态时调用失败仅记日志
                        if let Err(e) =
                            tray_handle.run_on_main_thread(move || {
                                if let Err(e) = broker::tray::install(&install_handle) {
                                    log::warn!("[broker] tray unavailable: {}", e);
                                }
                            })
                        {
                            log::warn!("[broker] tray install dispatch failed: {}", e);
                        }
                    })))
                    .await;
                    handle.exit(0);
                });
            });
            Ok(())
        })
        .build(app_context())
        .expect("error while building broker application")
        .run(|_app, event| {
            // 只有外部事件导致的 ExitRequested（code=None）才阻止；
            // app.exit(0) 必须能真正退出
            if let tauri::RunEvent::ExitRequested { code: None, ref api, .. } = event {
                api.prevent_exit();
            }
            // 显式清托盘：进程退出不保证托盘 Drop（Windows 上沉淀僵尸图标）
            if let tauri::RunEvent::Exit = event {
                if let Some(tray) = _app.tray_by_id(broker::tray::TRAY_ID) {
                    let _ = tray.set_visible(false);
                }
            }
        });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run(initial_dir: Option<String>, new_window: bool) {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .on_window_event(|_window, event| {
            match event {
                tauri::WindowEvent::CloseRequested { .. } => {
                    log::info!("Window close requested, cleaning up PTYs...");
                    if let Some(manager) = pty::get_pty_manager() {
                        manager.kill_all();
                    }
                }
                _ => {}
            }
        })
        .setup(move |app| {
            logger::init();

            // 主窗口由代码创建（tauri.conf.json 的 windows 为空，供 Broker
            // 模式复用同一 Tauri 上下文但不弹窗）
            let window_builder = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("CC-Box")
            .inner_size(800.0, 600.0)
            .min_inner_size(500.0, 400.0)
            .resizable(true);
            #[cfg(target_os = "macos")]
            let window_builder =
                window_builder.title_bar_style(tauri::TitleBarStyle::Overlay);
            if let Err(e) = window_builder.build() {
                log::error!("Failed to create main window: {}", e);
                return Err(e.into());
            }
            let _ = GUI_APP_HANDLE.set(app.handle().clone());

            // Provider 配置一次性迁移（schema v1 → v2）。
            // 放在启动阶段，保证读命令（含远程只读 RPC）不产生隐式写盘。
            if let Err(e) = providers::ensure_providers_schema() {
                log::error!("[providers] schema migration failed: {}", e);
            }

            pty::init_pty_manager(app.handle().clone());
            // 远程事件转发到桌面前端（session-taken-over / session-reclaimed /
            // remote-session-created）。测试构建排除：emit 闭包会拉入 comctl32 v6
            // (SetWindowSubclass) 导入，测试 exe 无 side-by-side manifest 导致
            // 加载失败 (STATUS_ENTRYPOINT_NOT_FOUND)
            #[cfg(not(test))]
            {
                let handle = app.handle().clone();
                remote_state::set_event_hook(Box::new(move |name, id, data| {
                    // 桌面通知（远程广播由 remote_state::emit_event* 系列按受众精准分发）
                    use tauri::Emitter;
                    let _ = handle.emit(name, serde_json::json!({ "id": id, "data": data }));
                }));
            }
            log::info!("PTY manager initialized");

            // Windows: 移除原生标题栏（UI 相关，尽早执行）
            #[cfg(target_os = "windows")]
            {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.set_decorations(false);
                }
            }

            // Windows: 禁用 WebView2 浏览器加速键（Ctrl+L/D 等不再被 WebView2 拦截）
            #[cfg(target_os = "windows")]
            {
                if let Some(ww) = app.get_webview_window("main") {
                    let _ = ww.with_webview(|webview| {
                        use windows_core::Interface;
                        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3;
                        let controller = webview.controller();
                        if let Ok(core_wv) = unsafe { controller.CoreWebView2() } {
                            if let Ok(settings) = unsafe { core_wv.Settings() } {
                                if let Ok(settings3) = settings.cast::<ICoreWebView2Settings3>() {
                                    if let Err(e) = unsafe { settings3.SetAreBrowserAcceleratorKeysEnabled(false) } {
                                        log::warn!("Failed to disable browser accelerator keys: {}", e);
                                    } else {
                                        log::info!("WebView2 browser accelerator keys disabled");
                                    }
                                }
                            }
                        }
                    });
                }
            }

            // 异步执行非关键初始化（不阻塞 UI 显示）。同步 fs IO 一律
            // spawn_blocking：避免占用 async worker，也不互相推迟
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // Plugin 文件部署（版本匹配时跳过）——同步 fs，放阻塞线程池；
                // 完成后才起 Hook 服务器（CLI 启动即上报，越早可用越好）
                match tauri::async_runtime::spawn_blocking(hook_config::ensure_plugin_files).await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => log::warn!("Failed to create plugin files: {}. Hook monitoring may not work.", e),
                    Err(e) => log::warn!("Plugin deploy task join failed: {}", e),
                }
                // Hook HTTP 服务器
                hook_server::init(handle.clone()).await;

                // 手动启动 GUI = 重新打开 CC-Box：清除上次“退出 CC-Box”的
                // 持久抑制，恢复 Broker（托盘退出后没有 GUI 会再拉起它）。
                // 同步读写盘，放阻塞线程池；完成后再连 Broker（顺序语义）
                let _ = tauri::async_runtime::spawn_blocking(broker::lifecycle::clear_user_quit).await;
                // GUI 不再直接持有 LAN/relay：连接/拉起本机 Broker，注册为成员。
                // 即使远程开关为关也保持 Broker 在线（托盘可再次开启远程）。
                broker_client::spawn_connect_loop();

                // 文件传输清理：启动扫一次（删崩溃遗留的上传临时文件）。
                // canonicalize + 扫全部已知项目目录，是启动期最重的同步 IO
                tauri::async_runtime::spawn_blocking(file_transfer::startup_cleanup);
                // 历史会话回收站清理：超过 30 天的 transcript 彻底删除
                tauri::async_runtime::spawn_blocking(crate::store::sweep_trash);
                // 插件市场清单预检查（自带后台线程，不阻塞启动）：未注册市场
                // 只拉 raw marketplace.json 比对，有更新才重拉缓存并广播
                // market-updated——用户打开市场面板即可见最新条目
                crate::store::startup_market_version_check();
                // 定时 TTL sweep（惰性清理的兜底：连接断开后再无 file_ 命令触发；
                // 内存 retain + 少量删文件，开销可忽略，直接在 async 上下文跑）
                tauri::async_runtime::spawn(async move {
                    let mut interval =
                        tokio::time::interval(std::time::Duration::from_secs(600));
                    interval
                        .set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                    loop {
                        interval.tick().await;
                        file_transfer::sweep_stale();
                    }
                });

                // 启动模式事件：右键目录打开 / 新建窗口（新建窗口停留在项目页，
                // 不自动进入终端）
                if initial_dir.is_some() || new_window {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    if let Some(dir) = initial_dir {
                        let _ = handle.emit("open-directory", dir);
                    }
                    if new_window {
                        let _ = handle.emit(
                            "launch-mode",
                            serde_json::json!({ "newWindow": true }),
                        );
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_home_data,
            commands::get_check_results,
            commands::run_checks,
            commands::pty_spawn,
            commands::pty_input,
            commands::pty_resize,
            commands::pty_kill,
            commands::pty_kill_all,
            commands::pty_claim,
            commands::rename_session,
            commands::mark_session_viewed,
            commands::get_projects,
            commands::hide_project,
            commands::unhide_project,
            commands::authorize_project,
            commands::list_directories,
            commands::get_project_info,
            commands::get_sessions,
            commands::get_session_count,
            commands::get_all_recent_sessions,
            commands::get_session_details,
            commands::search_session_messages,
            commands::get_session_messages,
            commands::get_session_file_stamp,
            commands::get_model_effort,
            commands::delete_history_session,
            commands::get_app_config,
            commands::update_app_config,
            commands::get_system_locale,
            commands::get_default_claude_options,
            commands::save_default_claude_options,
            commands::save_last_project,
            commands::open_in_file_manager,
            commands::get_project_config,
            commands::get_all_agents,
            commands::get_all_skills,
            commands::get_all_mcp_servers,
            commands::get_all_plugins,
            commands::set_skill_enabled,
            commands::set_agent_enabled,
            commands::set_mcp_server_enabled,
            commands::set_plugin_enabled,
            commands::get_plugin_marketplaces,
            commands::get_market_presets,
            commands::add_plugin_marketplace,
            commands::remove_plugin_marketplace,
            commands::refresh_plugin_marketplace,
            commands::register_plugin_marketplace,
            commands::install_plugin,
            commands::uninstall_plugin,
            commands::update_plugin,
            commands::save_mcp_server,
            commands::delete_mcp_server,
            commands::save_skill,
            commands::delete_skill,
            commands::get_skill_source,
            commands::save_agent,
            commands::delete_agent,
            commands::get_agent_source,
            commands::get_hook_list,
            commands::save_hook,
            commands::delete_hook,
            commands::set_hook_enabled,
            commands::reveal_in_file_manager,
            commands::get_mcp_server_detail,
            commands::test_communication,
            commands::get_app_path,
            commands::update_window_title,
            commands::take_pending_open_remote,
            commands::take_pending_open_update,
            commands::resume_broker_connection,
            commands::spawn_new_instance,
            commands::close_instance,
            commands::set_native_edit_menu,
            commands::log_message,
            installer::get_latest_versions,
            installer::check_installed_versions,
            installer::check_claude_cli_update,
            installer::check_claude_running,
            installer::kill_claude_processes,
            installer::download_and_install_claude,
            installer::cancel_auto_install,
            // 本地只读版本查询经 commands.rs 统一入口（远程 RPC 白名单同源）
            commands::get_installed_claude_version,
            commands::get_claude_config_dir,
            commands::get_usage_stats,
            installer::list_claude_versions,
            installer::download_claude_version,
            installer::cancel_claude_download,
            installer::install_claude_version,
            #[cfg(target_os = "windows")]
            installer::download_and_install_git,
            // Provider Commands
            commands::get_providers_config,
            commands::open_claude_user_settings,
            commands::save_providers_config,
            commands::activate_provider,
            commands::create_provider,
            commands::update_provider,
            commands::delete_provider,
            commands::update_provider_sort_order,
            commands::update_common_config,
            commands::check_cc_switch_db_exists,
            commands::import_from_cc_switch,
            commands::test_provider_connection,
            commands::fetch_provider_models,
            commands::query_provider_usage,
            commands::codex_oauth_get_status,
            commands::codex_oauth_start,
            commands::codex_oauth_poll,
            commands::codex_oauth_cancel,
            commands::codex_oauth_logout,
            commands::get_third_party_notices,
            // Remote Commands
            commands::get_remote_status,
            commands::set_remote_enabled,
            commands::set_relay_url,
            commands::set_broker_autostart,
            commands::refresh_relay_pair_code,
            commands::rotate_remote_secret,
            commands::list_paired_devices,
            commands::remove_paired_device,
            commands::rename_paired_device,
            commands::prepare_for_update,
            // File Transfer Commands（远程浏览器模式；桌面 invoke 走 conn_id=None 拒绝上传/下载）
            commands::file_transfer_limits,
            commands::file_list,
            commands::file_upload_begin,
            commands::file_upload_chunk,
            commands::file_upload_finish,
            commands::file_upload_abort,
            commands::file_download_begin,
            commands::file_download_chunk,
            commands::file_download_ticket,
            commands::file_download_ticket_chunk,
        ])
        .run(app_context())
        .expect("error while running tauri application");
}
