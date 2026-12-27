//! remote_state 单元测试：working/pending 状态机、tail 截断、订阅广播、消息分发
//!
//! 每个测试使用独立的 RemoteState 实例（避免并行测试共享全局单例互相干扰，
//! 且 recv 均带超时防御，防止挂起）。

use cc_box_remote_protocol::{ClientMessage, ServerMessage};
use tokio::sync::mpsc;

use crate::hook_events::{
    HookEventDetail, HookPayload, NotificationData, PostToolUseData, StopData, UserPromptSubmitData,
};
use crate::remote_state::RemoteState;

use super::TestConfigDirGuard;

/// recv 超时（ms）：任何未到达的消息视为测试失败而非永久挂起
/// 部分回包经 spawn 线程异步发出（如 session.create 白名单拒绝），留足调度余量
const RECV_TIMEOUT_MS: u64 = 3000;

/// 构造最小 HookPayload（detail 类型由调用方给）
fn hook(pty_id: &str, detail: HookEventDetail) -> HookPayload {
    HookPayload {
        pty_id: Some(pty_id.to_string()),
        session_id: None,
        event_name: String::new(),
        state: String::new(),
        timestamp: 0,
        detail,
    }
}

fn user_prompt() -> HookEventDetail {
    HookEventDetail::UserPromptSubmit(UserPromptSubmitData { prompt: None, session_title: None })
}

fn post_tool_use() -> HookEventDetail {
    HookEventDetail::PostToolUse(PostToolUseData { tool_name: None, tool_use_id: None })
}

fn stop() -> HookEventDetail {
    HookEventDetail::Stop(StopData { stop_hook_active: None, last_assistant_message: None })
}

fn notification(ntype: &str) -> HookEventDetail {
    HookEventDetail::Notification(NotificationData {
        notification_type: Some(ntype.to_string()),
        message: None,
        title: None,
    })
}

/// 注册一个测试连接，返回 (conn_id, receiver)
fn setup_conn(state: &RemoteState) -> (u64, mpsc::Receiver<ServerMessage>) {
    let (tx, rx) = mpsc::channel(64);
    let conn_id = crate::remote_state::next_conn_id();
    state.add_conn(conn_id, tx, false);
    (conn_id, rx)
}

async fn recv_timeout(rx: &mut mpsc::Receiver<ServerMessage>) -> ServerMessage {
    match tokio::time::timeout(std::time::Duration::from_millis(RECV_TIMEOUT_MS), rx.recv()).await {
        Ok(Some(msg)) => msg,
        Ok(None) => panic!("channel closed"),
        Err(_) => panic!("recv timeout: expected message never arrived"),
    }
}

/// 读取下一条指定名称的 rpc.event 广播（跳过途中其他帧），返回 payload.id
async fn recv_rpc_event(rx: &mut mpsc::Receiver<ServerMessage>, want: &str) -> String {
    loop {
        match recv_timeout(rx).await {
            ServerMessage::RpcEvent { name, payload } if name == want => {
                return payload["id"].as_str().unwrap_or("").to_string()
            }
            _ => continue,
        }
    }
}

#[test]
fn RemoteState_HookStateMachine_UserPrompt开启working_Stop后pending() {
    let state = RemoteState::new();
    state.register_pty("p1", "claude", "/tmp");

    state.on_hook_payload(&hook("p1", user_prompt()));
    let list = state.session_list();
    assert_eq!(list.len(), 1);
    assert!(list[0].working);
    assert!(!list[0].pending);

    state.on_hook_payload(&hook("p1", stop()));
    let list = state.session_list();
    assert!(!list[0].working);
    assert!(list[0].pending);
}

/// 桌面查看（mark_viewed）清 Rust 侧 pending：历史 bug——只有浏览器 attach 会清，
/// 桌面查看只清前端本地 Tab，Rust 侧持续为 true，之后 recap 的 SubagentStop 等
/// 事件随 hook-status 把旧值再推一次，已读的金黄被冲回
#[test]
fn RemoteState_MarkViewed_清除pending且不被后续hook事件冲回() {
    let state = RemoteState::new();
    state.register_pty("p1", "claude", "/tmp");
    state.on_hook_payload(&hook("p1", user_prompt()));
    state.on_hook_payload(&hook("p1", stop()));
    assert!(state.session_list()[0].pending, "前置：Stop 后 pending 应为 true");

    state.mark_viewed("p1");
    let list = state.session_list();
    assert!(!list[0].pending, "查看后 Rust 侧 pending 应清 false");
    assert!(!list[0].working, "查看只清待关注，不动 working");

    // 查看之后到达的 recap 事件：下发的状态不得把 pending 带回
    let status = state.on_hook_payload(&hook("p1", post_tool_use())).expect("有 pty 必有状态");
    assert!(!status.pending, "已读后 recap 事件的 hook-status 不得再带 pending");

    // 非 pending 时重复查看：无操作，不会误开 pending
    state.mark_viewed("p1");
    assert!(!state.session_list()[0].pending);
}

#[test]
fn RemoteState_HookStateMachine_回合结束后activity不恢复working() {
    let state = RemoteState::new();
    state.register_pty("p2", "claude", "/tmp");

    // prompt → working，stop → 回合结束
    state.on_hook_payload(&hook("p2", user_prompt()));
    state.on_hook_payload(&hook("p2", stop()));
    assert!(!state.session_list()[0].working);

    // 回合结束后的 activity（如 recap 的 PostToolUse）不应恢复 working
    state.on_hook_payload(&hook("p2", post_tool_use()));
    assert!(!state.session_list()[0].working);

    // 新 prompt 重新开启回合
    state.on_hook_payload(&hook("p2", user_prompt()));
    assert!(state.session_list()[0].working);

    // 回合内的 activity 恢复 working 并清 pending
    state.on_hook_payload(&hook("p2", post_tool_use()));
    let list = state.session_list();
    assert!(list[0].working);
    assert!(!list[0].pending);
}

#[test]
fn RemoteState_HookStateMachine_Permission通知进入pending且授权后恢复() {
    let state = RemoteState::new();
    state.register_pty("p3", "claude", "/tmp");

    state.on_hook_payload(&hook("p3", user_prompt()));

    // permission_prompt：working=false + pending=true，回合未结束
    state.on_hook_payload(&hook("p3", notification("permission_prompt")));
    let list = state.session_list();
    assert!(!list[0].working);
    assert!(list[0].pending);

    // 授权后的 activity 恢复 working（回合未结束）
    state.on_hook_payload(&hook("p3", post_tool_use()));
    let list = state.session_list();
    assert!(list[0].working);
    assert!(!list[0].pending);
}

#[test]
fn RemoteState_HookStateMachine_Idle通知结束回合进入pending() {
    let state = RemoteState::new();
    state.register_pty("p4", "claude", "/tmp");

    state.on_hook_payload(&hook("p4", user_prompt()));
    state.on_hook_payload(&hook("p4", notification("idle_prompt")));
    let list = state.session_list();
    assert!(!list[0].working);
    assert!(list[0].pending);

    // 回合已结束，后续 activity 不恢复
    state.on_hook_payload(&hook("p4", post_tool_use()));
    assert!(!state.session_list()[0].working);
}

#[test]
fn RemoteState_HookStateMachine_未注册的pty事件被忽略() {
    let state = RemoteState::new();
    state.on_hook_payload(&hook("ghost", user_prompt()));
    assert!(state.session_list().is_empty());
}

#[tokio::test]
async fn RemoteState_Subscribe_订阅后收到输出与状态推送() {
    // remove_pty 的本地 SessionExit 广播被 !has_uplink() 守卫：与设置全局
    // UPLINK 的测试互斥，否则并行时最后一帧被静默吞掉
    let _uplink_lock = crate::tests::UPLINK_TEST_LOCK.lock();
    let state = RemoteState::new();
    state.register_pty("p5", "claude", "/tmp");
    let (conn, mut rx) = setup_conn(&state);

    // 订阅：先收到 subscribed（tail 为空）
    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "p5".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionSubscribed { id, tail, .. } => {
            assert_eq!(id, "p5");
            assert!(tail.is_empty());
        }
        other => panic!("expected SessionSubscribed, got {:?}", other),
    }

    // 输出 tee → pty.output
    state.push_output("p5", "hello ");
    state.push_output("p5", "world");
    let mut got = String::new();
    for _ in 0..2 {
        match recv_timeout(&mut rx).await {
            ServerMessage::PtyOutput { data, .. } => got.push_str(&data),
            other => panic!("expected PtyOutput, got {:?}", other),
        }
    }
    assert_eq!(got, "hello world");

    // hook 状态变化 → session.status
    state.on_hook_payload(&hook("p5", user_prompt()));
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionStatus { working, pending, .. } => {
            assert!(working);
            assert!(!pending);
        }
        other => panic!("expected SessionStatus, got {:?}", other),
    }

    // PTY 移除 → session.exit
    state.remove_pty("p5");
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionExit { id } => assert_eq!(id, "p5"),
        other => panic!("expected SessionExit, got {:?}", other),
    }
}

#[tokio::test]
async fn RemoteState_Subscribe_订阅不存在的会话收到exit() {
    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn(&state);
    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "nope".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionExit { id } => assert_eq!(id, "nope"),
        other => panic!("expected SessionExit, got {:?}", other),
    }
}

#[tokio::test]
async fn RemoteState_Subscribe_退订后不再收到输出() {
    let state = RemoteState::new();
    state.register_pty("p6", "claude", "/tmp");
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "p6".into() });
    let _ = recv_timeout(&mut rx).await; // subscribed

    state.handle_client_message(conn, &ClientMessage::SessionUnsubscribed { id: "p6".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionUnsubscribed { .. } => {}
        other => panic!("expected SessionUnsubscribed, got {:?}", other),
    }

    state.push_output("p6", "after unsubscribe");
    let res = tokio::time::timeout(std::time::Duration::from_millis(100), rx.recv()).await;
    assert!(res.is_err(), "should not receive output after unsubscribe");
}

#[tokio::test]
async fn RemoteState_Conn_连接断开清理全部订阅() {
    let state = RemoteState::new();
    state.register_pty("p7", "claude", "/tmp");
    state.register_pty("p8", "shell", "/tmp");
    // 测试自己保留 sender 克隆：remove_conn drop 掉状态里的 sender 后通道仍是开的，
    // 这样"收不到输出"只可能来自订阅已清理，而不是通道关闭造成的假阴性
    let (tx, mut rx) = mpsc::channel(64);
    let conn = crate::remote_state::next_conn_id();
    state.add_conn(conn, tx.clone(), false);

    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "p7".into() });
    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "p8".into() });
    let _ = recv_timeout(&mut rx).await;
    let _ = recv_timeout(&mut rx).await;

    state.remove_conn(conn);
    state.push_output("p7", "gone");
    state.push_output("p8", "gone");
    let res = tokio::time::timeout(std::time::Duration::from_millis(200), rx.recv()).await;
    assert!(res.is_err(), "断开的连接不得再收到曾订阅会话的输出，实际收到 {:?}", res);
}

#[tokio::test]
async fn RemoteState_SessionsList_按注册顺序返回() {
    // SessionsList 经 merged_session_list 合并全局 GW_STATE 成员会话：
    // 与 gateway 测试（注册/注销 mock 成员）互斥，否则并行时列表多出成员条目
    let _lock = super::REMOTE_SERVER_TEST_LOCK.lock();
    let state = RemoteState::new();
    state.register_pty("s1", "claude", "/a");
    state.register_pty("s2", "shell", "/b");
    // hook SessionStart 记录 sessionId（重复设置幂等）
    state.set_session_id("s1", "sess-fork-123");
    state.set_session_id("s1", "sess-fork-123");
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(conn, &ClientMessage::SessionsList);
    match recv_timeout(&mut rx).await {
        ServerMessage::Sessions { list, .. } => {
            assert_eq!(list.len(), 2);
            assert_eq!(list[0].id, "s1");
            assert_eq!(list[0].pty_type, "claude");
            assert_eq!(list[1].id, "s2");
            // claude 会话携带 sessionId，shell 会话为 None
            assert_eq!(list[0].session_id.as_deref(), Some("sess-fork-123"));
            assert_eq!(list[1].session_id, None);
        }
        other => panic!("expected Sessions, got {:?}", other),
    }
}

/// 复现「远程首页近期会话名显示为项目名」：sessions.list 的 name 来源是内存
/// 镜像 display_name（仅 CC-Box 内重命名 / hook session_title 才写入），普通
/// 会话恒为 None，手机端采纳 Tab 时回退项目名。名称唯一源 = transcript JSONL，
/// 应答出口须对「有 sessionId、无 display_name」的条目按 transcript 补名
/// （与历史/近期列表的 extract_session_name 同一提取路径）
#[tokio::test]
async fn RemoteState_SessionsList_缺显示名时按Transcript补名() {
    // CLAUDE_CONFIG_DIR 与项目路径映射缓存均为进程级全局：串行 + 临时目录隔离
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let claude_dir = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    let project_path = proj.path().to_str().unwrap().to_string();
    // 会话文件名必须是 UUID（CLI 的会话文件形态，非 UUID 的 .jsonl 不是会话）
    let sid = "11111111-2222-3333-4444-555555555555";
    let transcript_dir = claude_dir.path().join("projects").join("name-repro");
    std::fs::create_dir_all(&transcript_dir).unwrap();
    std::fs::write(
        transcript_dir.join(format!("{}.jsonl", sid)),
        serde_json::json!({
            "type": "user",
            "cwd": project_path,
            "message": { "content": "修复登录 bug" },
            "isMeta": false,
        })
        .to_string(),
    )
    .unwrap();
    std::env::set_var("CLAUDE_CONFIG_DIR", claude_dir.path());
    crate::store::invalidate_project_path_mapping();

    let state = RemoteState::new();
    state.register_pty("p-name", "claude", &project_path);
    state.set_session_id("p-name", sid);
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(conn, &ClientMessage::SessionsList);
    let list = match recv_timeout(&mut rx).await {
        ServerMessage::Sessions { list, .. } => list,
        other => panic!("expected Sessions, got {:?}", other),
    };

    crate::store::invalidate_project_path_mapping();
    std::env::remove_var("CLAUDE_CONFIG_DIR");
    let entry = list.iter().find(|s| s.id == "p-name").expect("registered session listed");
    assert_eq!(entry.name.as_deref(), Some("修复登录 bug"));
}

/// 补名规则的边界：display_name 已有值（用户重命名/官方标题，比 transcript 快照
/// 新）时不被覆盖；transcript 不存在或为空（尚无标题）保持 None，由前端回退
#[tokio::test]
async fn RemoteState_SessionsList_补名不覆盖已有显示名_无名保持None() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let claude_dir = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    let project_path = proj.path().to_str().unwrap().to_string();
    let dir = claude_dir.path().join("projects").join("name-edge");
    std::fs::create_dir_all(&dir).unwrap();
    // 会话文件名必须是 UUID（CLI 的会话文件形态）
    let (sid_renamed, sid_empty, sid_missing) = (
        "11111111-2222-3333-4444-555555555555",
        "22222222-2222-3333-4444-555555555555",
        "33333333-2222-3333-4444-555555555555",
    );
    std::fs::write(
        dir.join(format!("{sid_renamed}.jsonl")),
        serde_json::json!({
            "type": "user",
            "cwd": project_path,
            "message": { "content": "transcript 里的旧名" },
            "isMeta": false,
        })
        .to_string(),
    )
    .unwrap();
    std::fs::write(dir.join(format!("{sid_empty}.jsonl")), "").unwrap();
    std::env::set_var("CLAUDE_CONFIG_DIR", claude_dir.path());
    crate::store::invalidate_project_path_mapping();

    let state = RemoteState::new();
    for (pty, sid) in [
        ("p-renamed", sid_renamed),
        ("p-empty", sid_empty),
        ("p-missing", sid_missing),
    ] {
        state.register_pty(pty, "claude", &project_path);
        state.set_session_id(pty, sid);
    }
    state.set_display_name("p-renamed", "用户改的名");
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(conn, &ClientMessage::SessionsList);
    let list = match recv_timeout(&mut rx).await {
        ServerMessage::Sessions { list, .. } => list,
        other => panic!("expected Sessions, got {:?}", other),
    };

    crate::store::invalidate_project_path_mapping();
    std::env::remove_var("CLAUDE_CONFIG_DIR");
    let name_of = |id: &str| list.iter().find(|s| s.id == id).expect("registered session listed").name.clone();
    assert_eq!(name_of("p-renamed").as_deref(), Some("用户改的名"));
    assert_eq!(name_of("p-empty"), None);
    assert_eq!(name_of("p-missing"), None);
}

/// 复现「手机端新项目历史为空 / 运行会话名缺失」：手机的读请求在 Broker 进程
/// 执行，Broker 不跑终端、收不到 hook SessionStart，项目路径映射缓存自启动后
/// 从不失效——缓存建好之后才出现的项目永远查不到目录。缓存未命中时须自动
/// 重建（节流窗口外），不依赖调用方手动失效
#[tokio::test]
async fn Store_ProjectPathMapping_未命中时自动重建() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let claude_dir = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    let project_path = proj.path().to_str().unwrap().to_string();
    let sid = "11111111-2222-3333-4444-555555555555";
    std::env::set_var("CLAUDE_CONFIG_DIR", claude_dir.path());
    crate::store::invalidate_project_path_mapping();

    // 映射已建好，且不含该项目（Broker 先启动）
    assert_eq!(crate::store::resolve_session_name(&project_path, sid), None);

    // 节流窗口过后项目才出现（CLI 新建会话写入 transcript）
    std::thread::sleep(crate::store::PROJECT_MAPPING_REBUILD_GAP + std::time::Duration::from_millis(100));
    let transcript_dir = claude_dir.path().join("projects").join("late-project");
    std::fs::create_dir_all(&transcript_dir).unwrap();
    std::fs::write(
        transcript_dir.join(format!("{}.jsonl", sid)),
        serde_json::json!({
            "type": "user",
            "cwd": project_path,
            "message": { "content": "后出现的项目" },
            "isMeta": false,
        })
        .to_string(),
    )
    .unwrap();

    // 不手动失效缓存
    let resolved = crate::store::resolve_session_name(&project_path, sid);
    crate::store::invalidate_project_path_mapping();
    std::env::remove_var("CLAUDE_CONFIG_DIR");
    assert_eq!(resolved.as_deref(), Some("后出现的项目"));
}

/// 新出现的项目目录立即可见，且不全量重扫：只读新目录（提取 cwd 要读会话文件
/// 内容，已有目录不重读）。旧契约是「节流窗口内的未命中沿用旧表」——那让新
/// 项目 / 新 worktree 最长 2 秒不可见，命中路径则永不自愈；现在每次调用只花
/// 一次 read_dir 对账，不再靠不可见换性能
#[tokio::test]
async fn Store_ProjectPathMapping_新目录立即可见_不全量重扫() {
    use std::sync::atomic::Ordering;
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let claude_dir = tempfile::tempdir().unwrap();
    let early = tempfile::tempdir().unwrap();
    let late = tempfile::tempdir().unwrap();
    let early_path = early.path().to_str().unwrap().to_string();
    let late_path = late.path().to_str().unwrap().to_string();
    let sid = "11111111-2222-3333-4444-555555555555";
    std::env::set_var("CLAUDE_CONFIG_DIR", claude_dir.path());
    crate::store::invalidate_project_path_mapping();

    let write_transcript = |dir: &str, cwd: &str, content: &str| {
        let d = claude_dir.path().join("projects").join(dir);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join(format!("{sid}.jsonl")),
            serde_json::json!({ "type": "user", "cwd": cwd, "message": { "content": content }, "isMeta": false })
                .to_string(),
        )
        .unwrap();
    };

    // 首次建表：只有 early 目录
    write_transcript("early", &early_path, "已有项目");
    assert_eq!(
        crate::store::resolve_session_name(&early_path, sid).as_deref(),
        Some("已有项目")
    );
    let count_before = crate::store::PROJECT_DIR_EXTRACT_COUNT.load(Ordering::Relaxed);

    // 之后才出现的目录：不等节流窗口、不手动失效
    write_transcript("late", &late_path, "后出现的项目");
    let resolved = crate::store::resolve_session_name(&late_path, sid);
    let extracted = crate::store::PROJECT_DIR_EXTRACT_COUNT.load(Ordering::Relaxed) - count_before;
    crate::store::invalidate_project_path_mapping();
    std::env::remove_var("CLAUDE_CONFIG_DIR");
    assert_eq!(resolved.as_deref(), Some("后出现的项目"), "新目录应立即可见");
    assert_eq!(extracted, 1, "只读新目录，已有目录不重扫");
}

/// worktree 目录的会话并入主仓库项目：历史列表（get_sessions）与首页（近期会话、
/// 项目列表）同源。worktree 在映射缓存建好之后才出现（.git 文件后到）时，
/// 节流窗口后自动并入，不依赖手动失效
#[tokio::test]
async fn Store_ProjectPathMapping_Worktree会话并入主仓库项目() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let claude_dir = tempfile::tempdir().unwrap();
    let main = tempfile::tempdir().unwrap();
    let wt = tempfile::tempdir().unwrap();
    let main_path = main.path().to_str().unwrap().to_string();
    let wt_path = wt.path().to_str().unwrap().to_string();
    // 主仓库：.git 是目录
    std::fs::create_dir_all(main.path().join(".git")).unwrap();

    let (main_sid, wt_sid) = (
        "11111111-2222-3333-4444-555555555555",
        "66666666-7777-8888-9999-000000000000",
    );
    for (dir, sid, cwd, content) in [
        ("p-main", main_sid, &main_path, "主仓库会话"),
        ("p-wt", wt_sid, &wt_path, "worktree 会话"),
    ] {
        let d = claude_dir.path().join("projects").join(dir);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join(format!("{sid}.jsonl")),
            serde_json::json!({ "type": "user", "cwd": cwd, "message": { "content": content }, "isMeta": false })
                .to_string(),
        )
        .unwrap();
    }
    std::env::set_var("CLAUDE_CONFIG_DIR", claude_dir.path());
    crate::store::invalidate_project_path_mapping();

    // .git 还没出现：worktree 路径是个普通项目，不并入
    let home = crate::store::get_home_data(50, 50).unwrap();
    assert!(home.projects.iter().any(|p| p.path == wt_path), "前置：此时 worktree 是独立项目");

    // worktree 建好（.git 文件指向主仓库）
    let main_git = main.path().to_string_lossy().replace('\\', "/");
    std::fs::write(wt.path().join(".git"), format!("gitdir: {main_git}/.git/worktrees/wt\n")).unwrap();
    std::thread::sleep(crate::store::PROJECT_MAPPING_REBUILD_GAP + std::time::Duration::from_millis(100));

    // 不手动失效缓存
    let sessions = crate::store::get_sessions(&main_path, 10, 0).unwrap();
    let home = crate::store::get_home_data(50, 50).unwrap();
    crate::store::invalidate_project_path_mapping();
    std::env::remove_var("CLAUDE_CONFIG_DIR");

    assert!(
        sessions.iter().any(|s| s.session_id == wt_sid),
        "主仓库的历史列表应含 worktree 会话，实际: {:?}",
        sessions.iter().map(|s| s.session_id.as_str()).collect::<Vec<_>>()
    );
    assert!(!home.projects.iter().any(|p| p.path == wt_path), "worktree 不作为独立项目");
    assert!(home.recent_sessions.iter().any(|s| s.session_id == wt_sid), "首页近期会话含 worktree 会话");
    assert_eq!(
        home.recent_sessions.iter().find(|s| s.session_id == wt_sid).unwrap().project_path,
        main_path
    );
}

#[tokio::test]
async fn RemoteState_Tail_订阅时附带最近输出() {
    let state = RemoteState::new();
    state.register_pty("p9", "claude", "/tmp");
    state.push_output("p9", "line1\n");
    state.push_output("p9", "line2\n");

    let (conn, mut rx) = setup_conn(&state);
    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "p9".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionSubscribed { tail, .. } => {
            assert_eq!(tail, "line1\nline2\n");
        }
        other => panic!("expected SessionSubscribed, got {:?}", other),
    }
}

// ==================== R2：attach 独占接管 ====================

#[tokio::test]
async fn RemoteState_Tail_超预算淘汰整块并对齐转义边界() {
    // 复现：TAIL_LIMIT=16KB 时代，attach 运行中会话回放只剩一屏转义序列
    let state = RemoteState::new();
    state.register_pty("t1", "claude", "/tmp");

    // 块 A（130KB）：含 HEAD 标记
    let a = format!("HEAD-AAA\x1b[31m{}", "a".repeat(130 * 1024));
    state.push_output("t1", &a);
    // 块 B（130KB）：以残缺转义延续 "1m" 开头（模拟块边界切在转义中间），
    // 块内含完整 ESC 序列
    let b = format!("1m{}b{}\x1b[32m{}", "b".repeat(97), "b".repeat(102), "b".repeat(130 * 1024 - 200));
    state.push_output("t1", &b);
    // 块 C：结尾标记
    state.push_output("t1", "\x1b[0mTAIL_MARKER");

    let (conn, mut rx) = setup_conn(&state);
    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "t1".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionSubscribed { tail, .. } => {
            // 总量 ~260KB > 256KB 预算：块 A 被淘汰，回放保留约 256KB
            assert!(!tail.contains("HEAD-AAA"), "oldest chunk should be evicted");
            assert!(tail.contains("TAIL_MARKER"));
            // 新头部对齐到 ESC 边界：丢弃块 B 开头的残缺转义延续 "1m"
            assert!(tail.starts_with("\x1b[32m") || tail.starts_with("\x1b[0m"),
                "snapshot head should align to ANSI escape, got: {:?}",
                &tail[..tail.len().min(24)]);
            // UTF-8 边界安全
            assert!(std::str::from_utf8(tail.as_bytes()).is_ok());
            // 256KB 预算下回放应显著大于旧 16KB 行为（保留了大段中段内容）
            assert!(tail.len() > 100 * 1024, "replay should keep ~256KB, got {}", tail.len());
        }
        other => panic!("expected SessionSubscribed, got {:?}", other),
    }
}

#[tokio::test]
async fn RemoteState_Tail_小块并入尾块内容保序() {
    // 逐键回显场景：海量小块（<64B）不积累独立块，snapshot 内容完整有序
    let state = RemoteState::new();
    state.register_pty("t4", "claude", "/tmp");
    for i in 0..5000u32 {
        state.push_output("t4", &format!("k{};", i));
    }
    state.push_output("t4", "\x1b[0mEND");

    let (conn, mut rx) = setup_conn(&state);
    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "t4".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionSubscribed { tail, .. } => {
            assert!(tail.ends_with("\x1b[0mEND"));
            // 顺序完整：首个与最后一个小块都在
            assert!(tail.contains("k0;"));
            assert!(tail.contains("k4999;"));
            assert!(std::str::from_utf8(tail.as_bytes()).is_ok());
        }
        other => panic!("expected SessionSubscribed, got {:?}", other),
    }
}

#[tokio::test]
async fn RemoteState_Tail_单块超预算块内截断保留尾部() {
    let state = RemoteState::new();
    state.register_pty("t2", "claude", "/tmp");

    // 单块 300KB：块内截断保留尾部 ~256KB
    let big = format!("X{}", "x".repeat(300 * 1024));
    state.push_output("t2", &big);
    state.push_output("t2", "TAIL_MARKER");

    let (conn, mut rx) = setup_conn(&state);
    state.handle_client_message(conn, &ClientMessage::SessionSubscribe { id: "t2".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionSubscribed { tail, .. } => {
            assert!(tail.ends_with("TAIL_MARKER"));
            assert!(tail.len() <= 256 * 1024 + "TAIL_MARKER".len() + 8,
                "single-chunk overflow should truncate in-place, got {}", tail.len());
            assert!(!tail.contains(&"X".repeat(50 * 1024)), "head should be truncated");
        }
        other => panic!("expected SessionSubscribed, got {:?}", other),
    }
}

#[tokio::test]
async fn RemoteState_Attach_快照先于增量入队() {
    // 并发守护：attach 期间对端持续 push_output，连接收到的首包必须是
    // SessionAttached（快照），不能是 PtyOutput（旧实现锁外发快照存在
    // 订阅插入后、快照入队前的乱序窗口）
    let state = RemoteState::new();
    state.register_pty("t3", "claude", "/tmp");
    state.push_output("t3", "history\n");

    let push_state = std::sync::Arc::new(state);
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let producer = {
        let s = push_state.clone();
        let stop = stop.clone();
        std::thread::spawn(move || {
            let mut i = 0u64;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                s.push_output("t3", &format!("out{}", i));
                i += 1;
            }
        })
    };

    for _ in 0..20 {
        let (conn, mut rx) = setup_conn(&push_state);
        push_state.handle_client_message(
            conn,
            &ClientMessage::SessionAttach { id: "t3".into(), cols: 80, rows: 24 },
        );
        match recv_timeout(&mut rx).await {
            ServerMessage::SessionAttached { .. } => {}
            other => {
                stop.store(true, std::sync::atomic::Ordering::Relaxed);
                producer.join().unwrap();
                panic!("first message must be SessionAttached snapshot, got {:?}", other);
            }
        }
        push_state.remove_conn(conn);
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    producer.join().unwrap();
}


#[tokio::test]
async fn RemoteState_Attach_接管成功附快照并成为输出订阅者() {
    let state = RemoteState::new();
    state.register_pty("a1", "claude", "/tmp");
    state.push_output("a1", "snapshot content\n");
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(
        conn,
        &ClientMessage::SessionAttach { id: "a1".into(), cols: 80, rows: 24 },
    );
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionAttached { id, cols, rows, tail, .. } => {
            assert_eq!(id, "a1");
            assert_eq!((cols, rows), (80, 24));
            assert_eq!(tail, "snapshot content\n");
        }
        other => panic!("expected SessionAttached, got {:?}", other),
    }

    // attach 后收到输出流
    state.push_output("a1", "live output");
    match recv_timeout(&mut rx).await {
        ServerMessage::PtyOutput { data, .. } => assert_eq!(data, "live output"),
        other => panic!("expected PtyOutput, got {:?}", other),
    }
}

#[tokio::test]
async fn RemoteState_Attach_非持有者输入被忽略不注入() {
    let state = RemoteState::new();
    state.register_pty("a3", "claude", "/tmp");
    let (conn1, mut rx1) = setup_conn(&state);
    let (conn2, mut rx2) = setup_conn(&state);

    state.handle_client_message(
        conn1,
        &ClientMessage::SessionAttach { id: "a3".into(), cols: 80, rows: 24 },
    );
    match recv_timeout(&mut rx1).await {
        ServerMessage::SessionAttached { .. } => {}
        other => panic!("expected SessionAttached, got {:?}", other),
    }

    // 排空 attach 阶段的广播（session-taken-over 发给除接管者外的所有连接），
    // 之后 rx2 再有任何消息都只能来自 conn2 自己的输入/resize
    while tokio::time::timeout(std::time::Duration::from_millis(200), rx2.recv())
        .await
        .map_or(false, |m| m.is_some())
    {}

    // conn2 未持有：input/resize 不得改变任何可观测状态
    state.handle_client_message(
        conn2,
        &ClientMessage::PtyInput { id: "a3".into(), data: "evil".into() },
    );
    state.handle_client_message(
        conn2,
        &ClientMessage::PtyResize { id: "a3".into(), cols: 10, rows: 10 },
    );

    // 被忽略的输入不产生任何回执/事件
    let res = tokio::time::timeout(std::time::Duration::from_millis(200), rx2.recv()).await;
    assert!(res.is_err(), "非持有者的输入不应产生任何服务端消息，实际 {:?}", res);

    // 持有权未被夺取：conn1 仍是持有者（主动 detach 得到 self 回执），
    // 且继续收到输出流
    state.push_output("a3", "still mine");
    match recv_timeout(&mut rx1).await {
        ServerMessage::PtyOutput { data, .. } => assert_eq!(data, "still mine"),
        other => panic!("expected PtyOutput, got {:?}", other),
    }
    state.handle_client_message(conn1, &ClientMessage::SessionDetach { id: "a3".into() });
    match recv_timeout(&mut rx1).await {
        ServerMessage::SessionDetached { reason, .. } => assert_eq!(reason, "self"),
        other => panic!("expected SessionDetached(self), got {:?}", other),
    }

    // 局限：单元测试环境没有 PTY manager，「输入未写入 PTY」本身无法直接观测，
    // 以上是现有公开接口下最强的断言（无副作用 + 持有权不变）。
}

#[tokio::test]
async fn RemoteState_Attach_主动detach归还会话() {
    let state = RemoteState::new();
    state.register_pty("a4", "claude", "/tmp");
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(
        conn,
        &ClientMessage::SessionAttach { id: "a4".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx).await; // attached

    state.handle_client_message(conn, &ClientMessage::SessionDetach { id: "a4".into() });
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionDetached { reason, .. } => assert_eq!(reason, "self"),
        other => panic!("expected SessionDetached, got {:?}", other),
    }

    // detach 后不再是订阅者
    state.push_output("a4", "after detach");
    let res = tokio::time::timeout(std::time::Duration::from_millis(100), rx.recv()).await;
    assert!(res.is_err() || matches!(res, Ok(None)));
}

#[tokio::test]
async fn RemoteState_Attach_会话退出时清理() {
    let state = RemoteState::new();
    state.register_pty("a7", "claude", "/tmp");
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(
        conn,
        &ClientMessage::SessionAttach { id: "a7".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx).await; // attached

    state.remove_pty("a7");
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionExit { id } => assert_eq!(id, "a7"),
        other => panic!("expected SessionExit, got {:?}", other),
    }
}

// ==================== hello 回复与 SessionCreate 防护（审核修复回归） ====================

/// session.create 未知项目被白名单拒绝（防任意目录 spawn Claude 进程）
#[tokio::test]
async fn RemoteState_SessionCreate_未知项目拒绝() {
    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn(&state);

    state.handle_client_message(
        conn,
        &ClientMessage::SessionCreate {
            path: "Z:/__cc_box_nonexistent_dir__".into(),
            session_id: None,
            skip_permissions: None,
            custom_args: None,
            session_name: None,
            instance_id: None,
        },
    );
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionCreateFailed { error } => assert_eq!(error, "unknown project"),
        other => panic!("expected SessionCreateFailed, got {:?}", other),
    }
}

/// session.kill（用户显式关闭）先广播 remote-session-closed 给远程连接：
/// 各端联动删 Tab（"打开的标签页"不残留 stopped 条目）。广播在 kill 之前
/// （无 pty manager 时 kill 失败仅告警，不影响广播发出）。
/// emit_event 固定走全局 REMOTE_STATE（生产语义），连接须注册在全局上
#[tokio::test]
async fn RemoteState_SessionKill_广播closed给远程连接() {
    let state = &crate::remote_state::REMOTE_STATE;
    state.register_pty("pk1", "claude", "/tmp");
    let (tx, mut rx) = mpsc::channel(16);
    let conn = crate::remote_state::next_conn_id();
    state.add_conn(conn, tx, false);

    state.handle_client_message(conn, &ClientMessage::SessionKill { id: "pk1".into(), quiet: None });

    let result = match recv_timeout(&mut rx).await {
        ServerMessage::RpcEvent { name, payload } => {
            assert_eq!(name, "remote-session-closed");
            assert_eq!(payload["id"], "pk1");
            ()
        }
        other => panic!("expected RpcEvent(remote-session-closed), got {:?}", other),
    };

    state.remove_conn(conn);
    result
}

/// session.kill quiet=true（重启场景内部清理）不广播 remote-session-closed：
/// 广播会让各端 closeTab 删 Tab，重启被误判为关闭（Tab 删后 respawn 无处绑回）
#[tokio::test]
async fn RemoteState_SessionKillQuiet_不广播closed() {
    let state = &crate::remote_state::REMOTE_STATE;
    state.register_pty("pkq1", "claude", "/tmp");
    let (tx, mut rx) = mpsc::channel(16);
    let conn = crate::remote_state::next_conn_id();
    state.add_conn(conn, tx, false);

    state.handle_client_message(
        conn,
        &ClientMessage::SessionKill { id: "pkq1".into(), quiet: Some(true) },
    );

    // 观察窗口内不应收到本 pty 的 closed（全局实例上并行测试的无关广播可能
    // 先入队，跳过；无 pty manager 时 kill 仅告警无输出）。窗口 300ms：
    // 覆盖慢环境下 handler spawn 线程的调度延迟，防回归事件晚到漏报
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(300);
    loop {
        let remain = deadline.saturating_duration_since(std::time::Instant::now());
        if remain.is_zero() {
            break;
        }
        match tokio::time::timeout(remain, rx.recv()).await {
            Err(_) => break, // 窗口内无更多消息：quiet 未广播 ✓
            Ok(Some(ServerMessage::RpcEvent { name, payload })) => {
                assert!(
                    !(name == "remote-session-closed" && payload["id"] == "pkq1"),
                    "quiet kill 不应广播本会话 closed"
                );
                // 其他测试的串扰广播，跳过
            }
            // 全局实例上并行 gateway 测试的成员注销会广播 Detached（串扰，跳过）
            Ok(Some(ServerMessage::SessionDetached { .. })) => continue,
            Ok(other) => panic!("unexpected message: {:?}", other),
        }
    }

    state.remove_conn(conn);
}

/// session.create 在途上限：达到上限后立即拒绝（不进线程、不查白名单）
#[tokio::test]
async fn RemoteState_SessionCreate_并发上限拒绝() {
    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn(&state);

    crate::remote_state::REMOTE_SPAWN_INFLIGHT.store(8, std::sync::atomic::Ordering::SeqCst);
    state.handle_client_message(
        conn,
        &ClientMessage::SessionCreate { path: "/any".into(), session_id: None, skip_permissions: None, custom_args: None, session_name: None, instance_id: None },
    );
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionCreateFailed { error } => {
            assert_eq!(error, "too many concurrent requests")
        }
        other => panic!("expected SessionCreateFailed, got {:?}", other),
    }
    crate::remote_state::REMOTE_SPAWN_INFLIGHT.store(0, std::sync::atomic::Ordering::SeqCst);
}

/// 路径等价：canonicalize 消大小写/分隔符差异，fallback 归一化字符串
#[test]
fn RemoteState_PathsEquivalent_归一化比较() {
    use crate::remote_state::paths_equivalent;
    // 双方都存在的路径：canonicalize 后一致（Windows 大小写不敏感）
    let cwd = std::env::current_dir().unwrap();
    let mixed = if cfg!(windows) {
        cwd.to_string_lossy().to_uppercase()
    } else {
        cwd.to_string_lossy().into_owned()
    };
    assert!(paths_equivalent(cwd.to_str().unwrap(), &mixed));
    // 不存在的路径：归一化字符串比较（尾分隔符忽略、大小写折叠）
    assert!(paths_equivalent("Z:/no/such/dir/", "z:/no/such/dir"));
    assert!(!paths_equivalent("Z:/no/such/dir", "Z:/no/such/other"));
}

/// SessionEnd 结束 working 但不设 turnEnded：后续 activity（如新会话的
/// 首个工具调用）可恢复 working——与桌面 useStatusMonitor 语义一致
#[test]
fn RemoteState_HookStateMachine_SessionEnd后activity恢复working() {
    let state = RemoteState::new();
    state.register_pty("p-se", "claude", "/tmp");

    state.on_hook_payload(&hook("p-se", user_prompt()));
    state.on_hook_payload(&hook(
        "p-se",
        HookEventDetail::SessionEnd(crate::hook_events::SessionEndData { reason: None }),
    ));
    assert!(!state.session_list()[0].working);

    // turnEnded 未设：activity 恢复 working（区别于 Stop 后的 recap 防护）
    state.on_hook_payload(&hook("p-se", post_tool_use()));
    assert!(state.session_list()[0].working);
}

/// SessionEnd 解除 pty ↔ Claude 会话关联：/clear、/resume 切换后新 SessionStart
/// 到达前（resume 选择器窗口期可达数十秒），手机端 sessions.list 不应再把
/// 旧会话判为"正运行于此终端"（防重复恢复的关联依据）
#[test]
fn RemoteState_SessionEnd_清除sessionId关联() {
    let state = RemoteState::new();
    state.register_pty("p-see", "claude", "/tmp");
    state.set_session_id("p-see", "sess-old");
    assert_eq!(state.session_list()[0].session_id.as_deref(), Some("sess-old"));

    state.on_hook_payload(&hook(
        "p-see",
        HookEventDetail::SessionEnd(crate::hook_events::SessionEndData {
            reason: Some("clear".into()),
        }),
    ));
    assert_eq!(state.session_list()[0].session_id, None);
}

/// on_hook_payload 返回值 = hook-status 事件载荷：与 SessionStatus 广播同源同值；
/// 会话未注册返回 None（hook_server 据此跳过事件下发）
#[tokio::test]
async fn RemoteState_HookStatus_返回值与SessionStatus广播一致() {
    let state = RemoteState::new();
    state.register_pty("p-hs", "claude", "/tmp");
    let (_conn, mut rx) = setup_conn(&state);

    // 未注册的 pty：None
    let none = state.on_hook_payload(&hook("unknown", user_prompt()));
    assert!(none.is_none());

    // userPromptSubmit：状态变化（false,true → true,false）
    let st = state.on_hook_payload(&hook("p-hs", user_prompt())).unwrap();
    assert_eq!(st.pty_id, "p-hs");
    assert!(st.working);
    assert!(!st.pending);
    // SessionStatus 广播与返回值同值
    match recv_timeout(&mut rx).await {
        ServerMessage::SessionStatus { id, working, pending } => {
            assert_eq!(id, "p-hs");
            assert_eq!(working, st.working);
            assert_eq!(pending, st.pending);
        }
        other => panic!("expected SessionStatus, got {:?}", other),
    }

    // 回合内 activity（working 已 true、pending 已 false）：状态无变化，
    // 无 SessionStatus 广播，但 hook-status 返回值仍给出当前状态（命名 trigger 不丢）
    let st2 = state.on_hook_payload(&hook("p-hs", post_tool_use())).unwrap();
    assert!(st2.working && !st2.pending);
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(200), rx.recv())
            .await
            .is_err(),
        "状态未变化不应广播 SessionStatus"
    );
}

/// rename_session：双端同步的广播中转——经 rpc 分发后以 session-renamed
/// 事件（payload {id, data} 与桌面 Tauri 事件同构）广播给全部远程连接
#[tokio::test]
async fn Rpc_RenameSession_广播sessionRenamed事件() {
    // emit_event 固定走全局单例（生产路径；测试构建无 EVENT_HOOK，仅广播可验）
    let (_conn, mut rx) = setup_conn(&crate::remote_state::REMOTE_STATE);

    let mut args = serde_json::Map::new();
    args.insert("ptyId".to_string(), serde_json::json!("p-rn1"));
    args.insert("name".to_string(), serde_json::json!("新名字"));
    crate::rpc_dispatch::dispatch("rename_session", &args).await.unwrap();

    match recv_timeout(&mut rx).await {
        ServerMessage::RpcEvent { name, payload } => {
            assert_eq!(name, "session-renamed");
            assert_eq!(payload["id"], "p-rn1");
            assert_eq!(payload["data"], "新名字");
        }
        other => panic!("expected RpcEvent, got {:?}", other),
    }
}

/// state-changed 统一广播：写命令落盘后广播 {id: section, data: revision}，
/// revision 随每次广播单调递增（前端过滤旧事件的依据）
#[tokio::test]
async fn RemoteState_StateChanged_广播半链与revision单调递增() {
    // 全局 uplink 互斥：并行的成员模式测试 set_uplink 后，emit_state_changed
    // 走成员分支不再本地广播，本测试 recv_timeout 超时（曾致测试套件间歇红）
    let _uplink_lock = crate::tests::UPLINK_TEST_LOCK.lock();
    let state = RemoteState::new();
    let (_conn, mut rx) = setup_conn(&state);

    state.emit_state_changed(crate::rpc_dispatch::StateSection::Skills);
    let rev1 = match recv_timeout(&mut rx).await {
        ServerMessage::RpcEvent { name, payload } => {
            assert_eq!(name, "state-changed");
            assert_eq!(payload["id"], "skills");
            payload["data"].as_str().unwrap().parse::<u64>().unwrap()
        }
        other => panic!("expected RpcEvent, got {:?}", other),
    };
    assert_eq!(rev1, state.revision());

    state.emit_state_changed(crate::rpc_dispatch::StateSection::Providers);
    let rev2 = match recv_timeout(&mut rx).await {
        ServerMessage::RpcEvent { name, payload } => {
            assert_eq!(name, "state-changed");
            assert_eq!(payload["id"], "providers");
            payload["data"].as_str().unwrap().parse::<u64>().unwrap()
        }
        other => panic!("expected RpcEvent, got {:?}", other),
    };
    assert!(rev2 > rev1, "revision 必须单调递增");
    assert_eq!(state.revision(), rev2);
}

/// 成员模式（uplink 已注册）：state-changed 不再向本实例手机连接广播——
/// Broker 会以设备级 revision 统一扇出。双发会让手机先收成员本地 revision、
/// 再收设备级 revision，跳变触发 state-resync-needed 全量重拉。
#[tokio::test]
async fn RemoteState_StateChanged_成员模式跳过本地手机广播() {
    let _hook_lock = crate::tests::HOOK_TEST_LOCK.lock();
    let _uplink_lock = crate::tests::UPLINK_TEST_LOCK.lock();
    let (up_tx, mut up_rx) = tokio::sync::mpsc::unbounded_channel();
    crate::remote_state::set_uplink(Some(up_tx));

    let state = RemoteState::new();
    let (_conn_id, mut rx) = setup_conn(&state);

    state.emit_state_changed(crate::rpc_dispatch::StateSection::Skills);

    // 本地连接收不到（手机由 Broker 统一扇出）
    match tokio::time::timeout(std::time::Duration::from_millis(150), rx.recv()).await {
        Err(_) | Ok(None) => {}
        Ok(Some(other)) => {
            panic!("成员模式不应向本地连接广播 state-changed: {:?}", other)
        }
    }

    // 上行通道收到 StateChanged（section 原样透传）
    match tokio::time::timeout(std::time::Duration::from_millis(150), up_rx.recv()).await {
        Ok(Some(crate::gateway_proto::GwUp::StateChanged { section })) => {
            assert_eq!(section, "skills");
        }
        other => panic!("expected uplink StateChanged, got {:?}", other),
    }

    crate::remote_state::set_uplink(None);
}

/// rename 桌面半链：EVENT_HOOK（lib.rs 设置为 Tauri app.emit）在 rename_session
/// 分发后必须收到 ("session-renamed", ptyId, name)——与广播半链测试共同覆盖双发。
/// HOOK_TEST_LOCK：与其他整体 set/clear 全局 hook 的测试串行（防并行覆盖竞态）
#[tokio::test]
async fn Rpc_RenameSession_桌面事件半链emitViaHook() {
    use std::sync::{Arc, Mutex as StdMutex};
    let _hook_lock = crate::tests::HOOK_TEST_LOCK.lock();
    let received: Arc<StdMutex<Vec<(String, String, String)>>> = Arc::new(StdMutex::new(Vec::new()));
    let sink = received.clone();
    crate::remote_state::set_event_hook(Box::new(move |name, id, data| {
        sink.lock().unwrap().push((name.to_string(), id.to_string(), data.to_string()));
    }));

    let mut args = serde_json::Map::new();
    args.insert("ptyId".to_string(), serde_json::json!("p-rn2"));
    args.insert("name".to_string(), serde_json::json!("桌面名"));
    crate::rpc_dispatch::dispatch("rename_session", &args).await.unwrap();

    let got = received.lock().unwrap().clone();
    assert!(
        got.iter().any(|(n, i, d)| n == "session-renamed" && i == "p-rn2" && d == "桌面名"),
        "EVENT_HOOK 未收到 session-renamed，实际: {:?}", got
    );

    // 清理 hook，避免影响其他测试
    crate::remote_state::clear_event_hook();
}

// ==================== 会话控制权（per-session active）规则矩阵 ====================

/// attach 即抢占式接管：后 attach 优先，旧持有者收 taken-over 并保留订阅
#[tokio::test]
async fn Controller_Attach即抢占_旧持有者收takenOver() {
    let state = RemoteState::new();
    state.register_pty("pc2", "claude", "/tmp");
    let (conn_a, mut rx_a) = setup_conn(&state);
    let (conn_b, mut rx_b) = setup_conn(&state);

    // A 先 attach（old=Desktop → 旁观者 B 收到 taken-over 广播，先消化）
    state.handle_client_message(
        conn_a,
        &ClientMessage::SessionAttach { id: "pc2".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx_a).await; // SessionAttached
    let _ = recv_rpc_event(&mut rx_b, "session-taken-over").await; // B 旁观帧
    assert!(state.is_remote_active("pc2"));

    // B attach 同一会话：成功（抢占），A 收 taken-over（广播排除接管者 B）
    state.handle_client_message(
        conn_b,
        &ClientMessage::SessionAttach { id: "pc2".into(), cols: 80, rows: 24 },
    );
    match recv_timeout(&mut rx_b).await {
        ServerMessage::SessionAttached { id, .. } => assert_eq!(id, "pc2"),
        other => panic!("expected SessionAttached, got {:?}", other),
    }
    assert_eq!(recv_rpc_event(&mut rx_a, "session-taken-over").await, "pc2");
    assert!(state.is_remote_active("pc2"), "active 仍在远程（现为 B）");

    // 旧持有者 A 保留订阅：被接管 = 暂时不显示，不是断流
    state.push_output("pc2", "live");
    for rx in [&mut rx_b, &mut rx_a] {
        match recv_timeout(rx).await {
            ServerMessage::PtyOutput { data, .. } => assert_eq!(data, "live"),
            other => panic!("expected PtyOutput, got {:?}", other),
        }
    }

    // active 归属精确断言：claim 只通知当前持有者（B）taken-over，A 不再收到任何帧
    state.claim("pc2");
    assert_eq!(recv_rpc_event(&mut rx_b, "session-taken-over").await, "pc2");
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(150), rx_a.recv())
            .await
            .is_err(),
        "A（旧持有者）不应再收到该会话的通知"
    );
}

/// 核心收益场景：两个连接各 attach 不同会话，互不干扰（全局控制权已退役）
#[tokio::test]
async fn Controller_双连接各attach不同会话互不干扰() {
    let state = RemoteState::new();
    state.register_pty("ps1", "claude", "/tmp");
    state.register_pty("ps2", "claude", "/tmp");
    let (conn_a, mut rx_a) = setup_conn(&state);
    let (conn_b, mut rx_b) = setup_conn(&state);

    state.handle_client_message(
        conn_a,
        &ClientMessage::SessionAttach { id: "ps1".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx_a).await; // SessionAttached(ps1)
    let _ = recv_rpc_event(&mut rx_b, "session-taken-over").await; // B 旁观 ps1 被抢
    state.handle_client_message(
        conn_b,
        &ClientMessage::SessionAttach { id: "ps2".into(), cols: 80, rows: 24 },
    );
    match recv_timeout(&mut rx_b).await {
        ServerMessage::SessionAttached { id, .. } => assert_eq!(id, "ps2"),
        other => panic!("expected SessionAttached(ps2), got {:?}", other),
    }
    // old=Desktop 的 attach 广播 taken-over 给除接管者外的全体（A 也会收到 ps2 的，
    // 前端按 ptyId 定位 Tab，A 未打开 ps2 → no-op），消化掉防串扰后续断言
    let _ = recv_rpc_event(&mut rx_a, "session-taken-over").await;

    assert!(state.is_remote_active("ps1"), "B attach ps2 不应影响 A 对 ps1 的持有");
    assert!(state.is_remote_active("ps2"));

    // active 归属精确断言：claim(ps2) 只通知 B（ps2 持有者），A 只在 claim(ps1) 时收到
    state.claim("ps2");
    assert_eq!(recv_rpc_event(&mut rx_b, "session-taken-over").await, "ps2");
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(150), rx_a.recv())
            .await
            .is_err(),
        "claim(ps2) 不应通知 A"
    );
    state.claim("ps1");
    assert_eq!(recv_rpc_event(&mut rx_a, "session-taken-over").await, "ps1");
}

/// 旧版手机缓存 UI 仍会发 controller.takeover：no-op 静默忽略，不改变任何状态
#[tokio::test]
async fn Controller_TakeoverNoOp_不改变任何状态() {
    let state = RemoteState::new();
    state.register_pty("pc3", "claude", "/tmp");
    let (conn_a, mut rx_a) = setup_conn(&state);
    let (conn_b, _rx_b) = setup_conn(&state);

    state.handle_client_message(
        conn_a,
        &ClientMessage::SessionAttach { id: "pc3".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx_a).await; // SessionAttached

    // B 发旧 takeover：A 的 active 不被剥离、无任何广播
    state.handle_client_message(conn_b, &ClientMessage::ControllerTakeover);
    assert!(state.is_remote_active("pc3"), "takeover no-op 不应剥离 A 的终端");
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(150), rx_a.recv())
            .await
            .is_err(),
        "takeover no-op 不应产生任何广播"
    );
}

/// 持有者断连：该连接接管的会话自动归还桌面（active → Desktop）
#[tokio::test]
async fn Controller_持有者断连归还终端() {
    let state = RemoteState::new();
    state.register_pty("pc4", "claude", "/tmp");
    let (conn_a, mut rx_a) = setup_conn(&state);

    state.handle_client_message(
        conn_a,
        &ClientMessage::SessionAttach { id: "pc4".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx_a).await; // SessionAttached
    assert!(state.is_remote_active("pc4"));

    state.remove_conn(conn_a);
    assert!(!state.is_remote_active("pc4"), "断连后终端应归还桌面");

    // 断连后另一端可立即重新 attach 抢回
    let (conn_b, mut rx_b) = setup_conn(&state);
    state.handle_client_message(
        conn_b,
        &ClientMessage::SessionAttach { id: "pc4".into(), cols: 80, rows: 24 },
    );
    match recv_timeout(&mut rx_b).await {
        ServerMessage::SessionAttached { id, .. } => assert_eq!(id, "pc4"),
        other => panic!("expected SessionAttached after reclaim, got {:?}", other),
    }
    assert!(state.is_remote_active("pc4"));
}

/// hello.ok 的 controller 字段恒 null（per-session 化后仅兼容保留，前端弃用）
#[tokio::test]
async fn Controller_HelloOk控制权恒null() {
    let state = RemoteState::new();
    let (conn_a, mut rx_a) = setup_conn(&state);

    state.handle_client_message(conn_a, &ClientMessage::Hello {
        name: None,
        replaces: None,
        client_id: None,
        ver: 1,
        client: "web-test".into(),
        token: "t".into(),
    });
    match recv_timeout(&mut rx_a).await {
        ServerMessage::HelloOk { conn_id, controller, revision, ver, device_name, .. } => {
            assert_eq!(conn_id, conn_a);
            assert_eq!(controller, None, "controller 字段必须恒 null（兼容契约）");
            assert_eq!(revision, 0);
            // 回显协议版本、携带设备名（中继模式依赖此路径，否则手机停在认证中）
            assert_eq!(ver, 1);
            assert!(!device_name.is_empty());
        }
        other => panic!("expected HelloOk, got {:?}", other),
    }
}

// ==================== Hello 分支中继 token v2 校验 ====================

/// token v2 测试身份（32 hex）
const V2_DEVICE_ID: &str = "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6";
const V2_DEVICE_KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const V2_SECRET: &str = "0123456789abcdef0123456789abcdef";

/// 注册指定类型的测试连接（via_relay 区分中继/局域网）
fn setup_conn_via(state: &RemoteState, via_relay: bool) -> (u64, mpsc::Receiver<ServerMessage>) {
    let (tx, rx) = mpsc::channel(64);
    let conn_id = crate::remote_state::next_conn_id();
    state.add_conn(conn_id, tx, via_relay);
    (conn_id, rx)
}

/// 隔离 config 并预置设备身份与已配对 secret（RAII Drop 还原）
fn setup_v2_config() {
    crate::remote_server::save_relay_config(None, Some((V2_DEVICE_ID, V2_DEVICE_KEY))).unwrap();
    crate::remote_server::save_paired_secrets(&[V2_SECRET.to_string()]).unwrap();
}

/// 中继连接 + 伪造/未知 secret → 本地移除连接（relay 只路由不校验，桌面是
/// 校验闭环）。错误帧与断连由 relay 执行（client.kick，帧构造与调用链见
/// remote_client 测试）——本地不再直发 HelloError（防与 kick 双帧乱序）
/// 中继连接 + 已配对 secret → hello.ok（正常路径）
#[tokio::test]
async fn RemoteState_Hello_ViaRelay_已配对secret通过() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = TestConfigDirGuard::new("hello-relay-accept");
    setup_v2_config();

    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn_via(&state, true);
    state.handle_client_message(conn, &ClientMessage::Hello {
        name: None,
        replaces: None,
        client_id: None,
        ver: 1,
        client: "web".into(),
        token: format!("{}.{}", V2_DEVICE_ID, V2_SECRET),
    });
    match recv_timeout(&mut rx).await {
        ServerMessage::HelloOk { .. } => {}
        other => panic!("expected HelloOk, got {:?}", other),
    }
}

/// 同一浏览器重新扫码（新 secret 首次 hello，带 `replaces` 指出被替换的旧凭证）：
/// 旧条目移除，「已配对设备」不因重扫多出一条
#[tokio::test]
async fn RemoteState_Hello_Replaces移除旧配对条目() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = TestConfigDirGuard::new("hello-relay-replaces");
    setup_v2_config();
    let new_secret = "fedcba9876543210fedcba9876543210";
    crate::remote_client::persist_granted_secret(new_secret);

    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn_via(&state, true);
    state.handle_client_message(conn, &ClientMessage::Hello {
        name: None,
        replaces: Some(V2_SECRET.to_string()),
        client_id: None,
        ver: 1,
        client: "web".into(),
        token: format!("{}.{}", V2_DEVICE_ID, new_secret),
    });
    match recv_timeout(&mut rx).await {
        ServerMessage::HelloOk { .. } => {}
        other => panic!("expected HelloOk, got {:?}", other),
    }
    assert_eq!(
        crate::remote_client::paired_secrets_from_config(),
        vec![new_secret.to_string()],
        "旧凭证条目被新配对替换"
    );
}

/// 同一手机丢了旧条目后重扫（新 secret 首次 hello，带 `clientId`、不带 `replaces`）：
/// 桌面按 clientId 把旧条目并入新条目，「已配对设备」不多出一条。
/// 另：已配对旧手机首次带 clientId 上线 → 条目回填 clientId；
/// 已配对设备报别人的 clientId（非首次连接）→ 对方条目原样保留
#[tokio::test]
async fn RemoteState_Hello_ClientId合并旧配对条目() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = TestConfigDirGuard::new("hello-relay-client-id");
    crate::remote_client::PENDING_SECRETS.lock().clear();
    setup_v2_config();
    let client_id = "89abcdef0123456789abcdef01234567";
    crate::remote_server::mutate_paired_devices(|devices| {
        devices[0].client_id = Some(client_id.to_string());
        devices[0].name = Some("我的手机".into());
    })
    .unwrap();
    // 扫码后的首次连接：新 secret 还在 pending，本次 hello 才固化
    let new_secret = "fedcba9876543210fedcba9876543210";
    crate::remote_client::PENDING_SECRETS
        .lock()
        .push((new_secret.to_string(), std::time::Instant::now()));

    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn_via(&state, true);
    state.handle_client_message(conn, &ClientMessage::Hello {
        name: None,
        replaces: None,
        client_id: Some(client_id.to_string()),
        ver: 1,
        client: "web".into(),
        token: format!("{}.{}", V2_DEVICE_ID, new_secret),
    });
    match recv_timeout(&mut rx).await {
        ServerMessage::HelloOk { .. } => {}
        other => panic!("expected HelloOk, got {:?}", other),
    }
    let devices = crate::remote_server::load_paired_devices();
    assert_eq!(devices.len(), 1, "旧条目并入新条目，列表不重复");
    assert_eq!(devices[0].secret, new_secret);
    assert_eq!(devices[0].client_id.as_deref(), Some(client_id));
    assert_eq!(devices[0].name.as_deref(), Some("我的手机"), "手动名字沿用");

    // 回填：另一台已配对的旧手机（条目无 clientId）首次带 clientId 上线 → 记下，条目数不变
    let other_phone = "0123456789abcdef0123456789abcdef";
    let legacy_secret = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    crate::remote_client::persist_granted_secret(legacy_secret);
    let (conn, mut rx) = setup_conn_via(&state, true);
    state.handle_client_message(conn, &ClientMessage::Hello {
        name: None,
        replaces: None,
        client_id: Some(other_phone.to_string()),
        ver: 1,
        client: "web".into(),
        token: format!("{}.{}", V2_DEVICE_ID, legacy_secret),
    });
    match recv_timeout(&mut rx).await {
        ServerMessage::HelloOk { .. } => {}
        other => panic!("expected HelloOk, got {:?}", other),
    }
    let devices = crate::remote_server::load_paired_devices();
    assert_eq!(devices.len(), 2);
    let legacy = devices.iter().find(|d| d.secret == legacy_secret).unwrap();
    assert_eq!(legacy.client_id.as_deref(), Some(other_phone));
    assert_eq!(
        devices.iter().find(|d| d.secret == new_secret).unwrap().client_id.as_deref(),
        Some(client_id),
        "不同手机的身份不串"
    );

    // 已配对设备报别人的 clientId（不是扫码后的首次连接）：对方条目必须原样保留
    let intruder = "ffffffffffffffffffffffffffffffff";
    crate::remote_client::persist_granted_secret(intruder);
    let (conn, mut rx) = setup_conn_via(&state, true);
    state.handle_client_message(conn, &ClientMessage::Hello {
        name: None,
        replaces: None,
        client_id: Some(client_id.to_string()),
        ver: 1,
        client: "web".into(),
        token: format!("{}.{}", V2_DEVICE_ID, intruder),
    });
    match recv_timeout(&mut rx).await {
        ServerMessage::HelloOk { .. } => {}
        other => panic!("expected HelloOk, got {:?}", other),
    }
    let devices = crate::remote_server::load_paired_devices();
    let victim = devices
        .iter()
        .find(|d| d.secret == new_secret)
        .expect("被冒充的设备仍在配对名单里");
    assert_eq!(victim.client_id.as_deref(), Some(client_id));
    assert_eq!(victim.name.as_deref(), Some("我的手机"));
    assert_eq!(devices.len(), 3, "没有条目被并入或删除");
    crate::remote_client::PENDING_SECRETS.lock().clear();
}

/// 局域网连接不触发 v2 校验（token 已在连接层完成等值校验，任意值直接通过）
#[tokio::test]
async fn RemoteState_Hello_Lan_不走v2校验() {
    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn_via(&state, false);
    state.handle_client_message(conn, &ClientMessage::Hello {
        name: None,
        replaces: None,
        client_id: None,
        ver: 1,
        client: "web".into(),
        token: "any-lan-token".into(),
    });
    match recv_timeout(&mut rx).await {
        ServerMessage::HelloOk { .. } => {}
        other => panic!("expected HelloOk, got {:?}", other),
    }
}

/// 认证门闩：中继连接 Hello 校验失败（假 secret）后，同一连接继续发
/// controller.takeover / 任意消息不得生效（恶意客户端可无视 hello.error
/// 继续发消息——校验必须伴随「失败断连 + 未认证忽略」才有真实拦截力）
#[tokio::test]
async fn RemoteState_Hello_ViaRelay_校验失败后拒绝后续消息() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = TestConfigDirGuard::new("hello-relay-gate");
    setup_v2_config();

    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn_via(&state, true);
    // 假 secret 的 v2 token → 连接被移除（错误帧由 relay 经 client.kick 下发）
    state.handle_client_message(conn, &ClientMessage::Hello {
        name: None,
        replaces: None,
        client_id: None,
        ver: 1,
        client: "web".into(),
        token: format!("{}.ffffffffffffffffffffffffffffffff", V2_DEVICE_ID),
    });
    let res = tokio::time::timeout(std::time::Duration::from_millis(300), rx.recv()).await;
    assert!(
        res.is_err() || matches!(res, Ok(None)),
        "校验失败不应本地直发应答，got {:?}",
        res
    );

    // 恶意客户端无视错误继续发消息：认证门闩全部忽略（不产生任何回复）
    state.handle_client_message(conn, &ClientMessage::ControllerTakeover);
    // 后续读类消息同样被忽略（不产生任何回复）
    state.handle_client_message(conn, &ClientMessage::SessionsList);
    let res = tokio::time::timeout(std::time::Duration::from_millis(150), rx.recv()).await;
    assert!(res.is_err() || matches!(res, Ok(None)), "未认证连接的消息不应有任何应答");
}

/// 复现手机端 rpc 超时：get_app_config 全链路（handle_rpc 线程 → dispatch →
///RpcResult 回连接）。页面端该命令 15s 超时，此处验证服务端是否发出应答
#[tokio::test]
async fn Rpc_GetAppConfig_全链路应答() {
    let (_conn, mut rx) = setup_conn(&crate::remote_state::REMOTE_STATE);
    crate::rpc_dispatch::handle_rpc(
        _conn,
        4242,
        "get_app_config",
        &serde_json::json!({}),
    );
    let msg = loop {
        match recv_timeout(&mut rx).await {
            m @ ServerMessage::RpcResult { .. } => break m,
            // 全局实例上并行测试的广播可能先入队，跳过
            ServerMessage::RpcEvent { .. } => continue,
            other => panic!("expected RpcResult, got {:?}", other),
        }
    };
    if let ServerMessage::RpcResult { id, ok, .. } = msg {
        assert_eq!(id, 4242);
        assert!(ok, "get_app_config 应成功");
    }
}

/// update_app_config 写命令全链路（写命令直通，无控制权互斥）。
/// 落盘必须隔离到临时目录：走真实命令链路意味着真实写 ~/.cc-box/config.json
/// （曾把各开发者的 theme 污染成 dark）
#[tokio::test]
async fn Rpc_UpdateAppConfig_写命令全链路直通() {
    // GUI_CONFIG_DIR_OVERRIDE 全局互斥：与其他配置隔离用户并行会互相清除
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    // 真实 ~/.cc-box/config.json 快照：测试结束前后必须字节一致（污染守卫）
    let real_config_path = dirs::home_dir().map(|h| h.join(".cc-box").join("config.json"));
    let real_before = real_config_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok());

    // GUI 配置目录指到独立临时目录（RAII Drop 还原覆盖并清理）
    let _cfg_guard = TestConfigDirGuard::new("update-app-config");

    // dispatch 走全局 REMOTE_STATE 的 broadcast，因此在全局实例上验证
    let (conn, mut rx) = setup_conn(&crate::remote_state::REMOTE_STATE);

    crate::rpc_dispatch::handle_rpc(
        conn,
        4243,
        "update_app_config",
        &serde_json::json!({ "updates": { "theme": "dark" } }),
    );
    // state-changed 广播先于 RpcResult 入队，循环收到为止
    let result = loop {
        match recv_timeout(&mut rx).await {
            ServerMessage::RpcResult { id, ok, error, .. } => {
                assert_eq!(id, 4243);
                assert!(ok, "update_app_config 应成功（写命令直通无控制权）: {:?}", error);
                break;
            }
            ServerMessage::RpcEvent { .. } => continue,
            other => panic!("expected RpcResult, got {:?}", other),
        }
    };
    let _ = result;
    // 命令确实落盘——但落在隔离目录（而非真实 ~/.cc-box）
    let isolated = std::fs::read_to_string(_cfg_guard.0.join("config.json"))
        .expect("隔离 config.json 应已落盘");
    let isolated_json: serde_json::Value = serde_json::from_str(&isolated).unwrap();
    assert_eq!(isolated_json["theme"], "dark", "写命令应真实执行（写到隔离目录）");
    // 真实配置未被污染（修复前此处失败：theme 被写成 dark）
    let real_after = real_config_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok());
    assert_eq!(
        real_before, real_after,
        "rpc 写命令测试不得污染真实 ~/.cc-box/config.json"
    );
    // 还原：移除测试连接（顺带释放其可能持有的 controller），避免污染其他测试
    crate::remote_state::REMOTE_STATE.remove_conn(conn);
}

/// 把 GUI 配置目录临时指到独立临时目录（RAII Drop 还原覆盖并清理）。
/// 全局覆盖与并行测试：当前仅 update_app_config 全链路测试需要写隔离；
/// 并行只读测试（Rpc_GetAppConfig）可能短暂读到隔离目录的默认配置，无害
/// 桌面 claim（终端接管回来）：per-session 抢占——收回该终端并通知旧持有者
#[tokio::test]
async fn Controller_桌面claim收回单终端并通知持有者() {
    let state = RemoteState::new();
    state.register_pty("pd2", "claude", "/tmp");
    state.register_pty("pd3", "claude", "/tmp");
    let (conn_a, mut rx_a) = setup_conn(&state);

    // A 同时持有两个终端（attach 两次）
    state.handle_client_message(
        conn_a,
        &ClientMessage::SessionAttach { id: "pd2".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx_a).await; // attached(pd2)
    state.handle_client_message(
        conn_a,
        &ClientMessage::SessionAttach { id: "pd3".into(), cols: 80, rows: 24 },
    );
    let _ = recv_timeout(&mut rx_a).await; // attached(pd3)

    // claim 单个终端：只收回 pd2，pd3 仍是 A 的（无全局剥离）
    state.claim("pd2");
    assert!(!state.is_remote_active("pd2"));
    assert!(state.is_remote_active("pd3"), "claim 是会话级操作，不应波及其他终端");
    match recv_timeout(&mut rx_a).await {
        ServerMessage::RpcEvent { name, payload } => {
            assert_eq!(name, "session-taken-over");
            assert_eq!(payload["id"], "pd2");
        }
        other => panic!("expected RpcEvent(session-taken-over), got {:?}", other),
    }

    // 遮罩上「接管回来」= 重新 attach，可立即抢回
    state.handle_client_message(
        conn_a,
        &ClientMessage::SessionAttach { id: "pd2".into(), cols: 90, rows: 25 },
    );
    match recv_timeout(&mut rx_a).await {
        ServerMessage::SessionAttached { id, .. } => assert_eq!(id, "pd2"),
        other => panic!("expected SessionAttached after claim back, got {:?}", other),
    }
}

/// revision 取号与广播入队必须同锁窗口（保序）：跨线程并发 emit_state_changed
/// 时，若取号（bump_revision）与入队（broadcast_event）分属两个锁窗口，
/// 后取号的事件可能先入队——浏览器端 filterStaleEvent 按 revision 单调过滤，
/// 低版本后到即被当旧事件丢弃（刷新状态永久丢失）。
/// 回归：两线程交错广播，同一连接到达序的 revision 必须严格递增
#[test]
fn Controller_并发广播到达序revision严格递增() {
    // emit_state_changed 走全局 EVENT_HOOK：与其他设置 hook 的测试串行，
    // 防止本测试的广播帧混入它们的断言（HOOK_TEST_LOCK 全局互斥）
    let _hook_lock = crate::tests::HOOK_TEST_LOCK.lock();
    let state = std::sync::Arc::new(RemoteState::new());
    let (tx, mut rx) = mpsc::channel(8192);
    // 只注册一个接收连接（每帧广播对每个连接各入队一份，双连接会成对到达）
    let conn_a = crate::remote_state::next_conn_id();
    state.add_conn(conn_a, tx, false);

    const N: usize = 2000;
    let s1 = state.clone();
    let writer1 = std::thread::spawn(move || {
        for _ in 0..N {
            s1.emit_state_changed(crate::rpc_dispatch::StateSection::Config);
        }
    });
    let s2 = state.clone();
    let writer2 = std::thread::spawn(move || {
        for _ in 0..N {
            s2.emit_state_changed(crate::rpc_dispatch::StateSection::Providers);
        }
    });

    writer1.join().unwrap();
    writer2.join().unwrap();

    let mut last: u64 = 0;
    let mut count = 0;
    while let Ok(msg) = rx.try_recv() {
        if let ServerMessage::RpcEvent { name, payload } = msg {
            if name == "state-changed" {
                let rev: u64 = payload["data"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);
                assert!(
                    rev > last,
                    "到达序 revision 回退：{}({}) 后于 {}",
                    rev,
                    name,
                    last
                );
                last = rev;
                count += 1;
            }
        }
    }
    // 2N 次广播、容量充足：丢帧容忍，但不应大面积缺失
    assert!(count > N, "广播帧过少：{}", count);
}

/// attach 打开过即已读：pending（等待关注）会话被 attach 后服务端清 false，
/// 其他连接收到 session-viewed 广播（发起端排除，本地 setActiveTab 已清），
/// 发起端自身不收到。防"手机看过又切走 → sessions.list 把金黄冲回"回归。
/// 负向分支：只读订阅（subscribe）与他人持权时 attach 被拒均不清 pending
#[tokio::test]
async fn RemoteState_Attach_清除pending并广播已读() {
    let _hook_lock = crate::tests::HOOK_TEST_LOCK.lock();
    use std::sync::{Arc, Mutex as StdMutex};
    let received: Arc<StdMutex<Vec<(String, String, String)>>> = Arc::new(StdMutex::new(Vec::new()));
    let sink = received.clone();
    crate::remote_state::set_event_hook(Box::new(move |name, id, data| {
        sink.lock().unwrap().push((name.to_string(), id.to_string(), data.to_string()));
    }));
    // 断言失败也清 hook（RAII），防泄漏串扰后续测试
    struct HookGuard;
    impl Drop for HookGuard {
        fn drop(&mut self) {
            crate::remote_state::clear_event_hook();
        }
    }
    let _guard = HookGuard;

    let state = RemoteState::new();
    state.register_pty("t-vw", "claude", "/tmp");
    // 状态机先开回合（working），任务完成通知 → pending=true
    state.on_hook_payload(&hook("t-vw", user_prompt()));
    state.on_hook_payload(&hook(
        "t-vw",
        HookEventDetail::Notification(NotificationData {
            notification_type: Some("idle_prompt".into()),
            message: None,
            title: None,
        }),
    ));
    assert!(
        state.session_list().iter().any(|s| s.id == "t-vw" && s.pending),
        "前置：attach 前 pending 应为 true"
    );

    let (conn1, mut rx1) = setup_conn(&state);
    let (_conn2, mut rx2) = setup_conn(&state);
    state.handle_client_message(
        conn1,
        &ClientMessage::SessionAttach { id: "t-vw".into(), cols: 80, rows: 24 },
    );

    // 服务端权威值已清（sessions.list 刷新不再冲回金黄）
    assert!(
        state.session_list().iter().any(|s| s.id == "t-vw" && !s.pending),
        "attach 后服务端 pending 应清 false"
    );

    // 其他端收到 session-viewed 广播（途中可能伴随其他 RpcEvent，循环找目标）
    let mut viewed = false;
    for _ in 0..4 {
        match recv_timeout(&mut rx2).await {
            ServerMessage::RpcEvent { name, payload } if name == "session-viewed" => {
                assert_eq!(payload["id"].as_str(), Some("t-vw"));
                viewed = true;
                break;
            }
            _ => continue,
        }
    }
    assert!(viewed, "其他连接应收到 session-viewed 广播");

    // 发起端被排除：快照之后不应再收到 session-viewed
    if let ServerMessage::SessionAttached { .. } = recv_timeout(&mut rx1).await {
    } else {
        panic!("发起端首包应为 SessionAttached");
    }
    while let Ok(msg) = rx1.try_recv() {
        assert!(
            !matches!(&msg, ServerMessage::RpcEvent { name, .. } if name == "session-viewed"),
            "发起端不应收到 session-viewed（本地已清）"
        );
    }

    // 桌面半链：EVENT_HOOK 收到 (session-viewed, ptyId, "")
    assert!(
        received
            .lock()
            .unwrap()
            .iter()
            .any(|(n, id, _)| n == "session-viewed" && id == "t-vw"),
        "桌面 EVENT_HOOK 应收到 session-viewed"
    );

    // ---- 负向分支：重新置 pending 后验证两种"非打开"路径不清 ----
    // 会话已归还桌面（attach 者断连/主动归还后 active=Desktop；此处直接重新置
    // pending 验证状态语义即可）
    state.on_hook_payload(&hook("t-vw", user_prompt()));
    state.on_hook_payload(&hook(
        "t-vw",
        HookEventDetail::Notification(NotificationData {
            notification_type: Some("idle_prompt".into()),
            message: None,
            title: None,
        }),
    ));
    assert!(state.session_list().iter().any(|s| s.id == "t-vw" && s.pending));

    // ① 只读订阅（subscribe）不是"打开"：pending 保持
    //（原负向分支 ②「他人持权 attach 被拒」已随全局控制权退役：attach 即抢占即打开）
    state.handle_client_message(_conn2, &ClientMessage::SessionSubscribe { id: "t-vw".into() });
    assert!(
        state.session_list().iter().any(|s| s.id == "t-vw" && s.pending),
        "只读订阅不应清除 pending"
    );
    state.handle_client_message(_conn2, &ClientMessage::SessionUnsubscribed { id: "t-vw".into() });
}

/// 票据受限连接：只放行该文件的下载分块与心跳（Ping→Pong），其余消息全部拒绝
#[tokio::test]
async fn RemoteState_TicketConnAllowlist_1() {
    use crate::remote_state::ticket_conn_allows;

    // Ping → Pong 探活
    let state = RemoteState::new();
    let (conn, mut rx) = setup_conn(&state);
    state.handle_client_message(conn, &ClientMessage::Ping);
    match recv_timeout(&mut rx).await {
        ServerMessage::Pong => {}
        other => panic!("expected Pong, got {:?}", other),
    }

    assert!(ticket_conn_allows(&ClientMessage::Ping));
    assert!(ticket_conn_allows(&ClientMessage::RpcCall {
        id: 1,
        cmd: "file_download_ticket_chunk".into(),
        args: serde_json::json!({ "ticket": "x", "offset": 0 }),
    }));

    assert!(!ticket_conn_allows(&ClientMessage::SessionsList));
    assert!(!ticket_conn_allows(&ClientMessage::ControllerTakeover));
    assert!(!ticket_conn_allows(&ClientMessage::RpcCall {
        id: 2,
        cmd: "file_download_begin".into(),
        args: serde_json::json!({ "path": "x" }),
    }));
    assert!(!ticket_conn_allows(&ClientMessage::SessionAttach {
        id: "x".into(),
        cols: 80,
        rows: 24,
    }));
}

/// 票据受限连接不接收任何广播（会话/项目/配置元数据隔离）
#[tokio::test]
async fn RemoteState_TicketConnNoBroadcast_1() {
    use cc_box_remote_protocol::DownloadScope;

    let state = RemoteState::new();
    let (_normal, mut normal_rx) = setup_conn(&state);
    let (ticket, mut ticket_rx) = setup_conn(&state);
    state.test_mark_download_scope(
        ticket,
        DownloadScope {
            file_name: "a.txt".into(),
            size: 1,
        },
    );

    state.broadcast_event("state-changed", serde_json::json!({ "id": "sessions" }));

    // 普通连接收到
    match recv_timeout(&mut normal_rx).await {
        ServerMessage::RpcEvent { name, .. } => assert_eq!(name, "state-changed"),
        other => panic!("expected RpcEvent, got {:?}", other),
    }
    // 票据连接不应收到
    assert!(ticket_rx.try_recv().is_err(), "受限连接不应收到广播");
}

/// 成员上行投递非阻塞：可靠消息队列满 → 断开该手机；PtyOutput 可丢但保留连接
#[tokio::test]
async fn RemoteState_DeliverToConn_可靠满断开输出可丢_001() {
    let state = RemoteState::new();

    // 可靠消息：容量 1，先填满，再投递 → try_send 失败 → 连接被移除
    let (tx, _rx) = mpsc::channel(1);
    let conn = crate::remote_state::next_conn_id();
    state.add_conn(conn, tx, false);
    state.try_send(conn, ServerMessage::Pong);
    state.deliver_to_conn(conn, ServerMessage::Pong);
    assert!(
        state.conn_via_relay(conn).is_none(),
        "可靠消息入队失败应断开该手机"
    );

    // 输出消息：容量 1，填满后投递 → 丢弃但不移除连接
    let (tx2, _rx2) = mpsc::channel(1);
    let conn2 = crate::remote_state::next_conn_id();
    state.add_conn(conn2, tx2, false);
    state.try_send(conn2, ServerMessage::Pong);
    state.deliver_to_conn(
        conn2,
        ServerMessage::PtyOutput {
            id: "p".into(),
            data: "x".into(),
            seq: 1,
        },
    );
    assert!(
        state.conn_via_relay(conn2).is_some(),
        "PtyOutput 拥塞不应断开手机（由 seq 缺口可见）"
    );
}

// ==================== display_name（会话显示名，RemoteSession.name 来源） ====================

// SessionEnd 清 display_name（对话切换后旧名不残留到新会话的快照）
#[test]
fn RemoteState_DisplayName_ClearedOnSessionEnd_002() {
    let state = RemoteState::new();
    state.register_pty("p-dn2", "claude", "/tmp");
    state.set_display_name("p-dn2", "旧对话名");

    state.on_hook_payload(&hook(
        "p-dn2",
        HookEventDetail::SessionEnd(crate::hook_events::SessionEndData {
            reason: Some("clear".into()),
        }),
    ));

    assert_eq!(state.session_list()[0].name, None);
}

// ==================== 远程项目白名单（新项目授权） ====================

/// 远程打开全新项目（Claude 从未运行过、不在 ~/.claude/projects）：
/// 未授权时白名单拒绝（复现线上 bug 的核心断言），经 authorize_project
/// 登记（打开项目 = 显式授权）后必须通过——否则远程第一次 session.create
/// 必被拒 "unknown project"，而桌面 pty_spawn 无白名单正常（行为不一致）
#[test]
fn IsKnownProject_AuthorizedProject_001() {
    let _lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _guard = TestConfigDirGuard::new("authorize-project");

    let proj = tempfile::tempdir().unwrap();
    let path = proj.path().to_str().unwrap().to_string();

    // 临时目录绝不在 ~/.claude/projects 中（真实 Claude 数据只读无污染）
    assert!(
        !crate::remote_state::is_known_project(&path),
        "未授权的新项目应被白名单拒绝"
    );

    crate::store::authorize_project(&path).unwrap();

    assert!(
        crate::remote_state::is_known_project(&path),
        "授权登记后必须通过白名单（远程新项目可建会话）"
    );

    // 授权路径的分隔符差异不影响判定（DirectoryPicker 混合斜杠场景）
    let mixed = if path.contains('\\') {
        path.replace('\\', "/")
    } else {
        path.replace('/', "\\")
    };
    assert!(
        crate::remote_state::is_known_project(&mixed),
        "分隔符风格不同的授权路径应等价通过"
    );
}

/// projects.list 合并授权项目：授权的新项目出现在远程项目列表（用户在
/// 远程添加后可见）；隐藏后不再列出（与 Claude 已运行项目的隐藏语义一致）
#[test]
fn ProjectsList_AuthorizedMerged_001() {
    let _lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _guard = TestConfigDirGuard::new("authorize-project-list");

    let proj = tempfile::tempdir().unwrap();
    let path = proj.path().to_str().unwrap().to_string();
    let dir_name = proj
        .path()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    crate::store::authorize_project(&path).unwrap();

    let list = crate::remote_state::remote_project_list();
    let hit = list.iter().find(|p| crate::remote_state::paths_equivalent(&p.path, &path));
    assert!(hit.is_some(), "授权项目应合并进 projects.list");
    assert_eq!(hit.unwrap().name.as_deref(), Some(dir_name.as_str()));

    // 隐藏后从列表消失
    crate::store::hide_project(&path).unwrap();
    let list = crate::remote_state::remote_project_list();
    assert!(
        !list.iter().any(|p| crate::remote_state::paths_equivalent(&p.path, &path)),
        "隐藏的授权项目不应出现在 projects.list"
    );
}
