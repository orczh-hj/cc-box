//! Broker 托盘菜单模型测试。

use crate::broker::tray::{build_model, window_signature};
use crate::gateway::WindowInfo;
use crate::gateway_proto::BrokerStatus;

fn status(enabled: bool, legacy: bool) -> BrokerStatus {
    BrokerStatus {
        enabled,
        lan_running: !legacy,
        lan_error: None,
        legacy_owned: legacy,
        instance_count: 2,
        port: 8747,
        relay_enabled: true,
        relay_connected: true,
        relay_url: "wss://example".to_string(),
        relay_pair_code: String::new(),
        revision: 0,
        app_version: "test".to_string(),
        broker_pid: 1,
        autostart: false,
        online_secrets: Vec::new(),
    }
}

fn window(id: &str, title: &str, closable: bool) -> WindowInfo {
    WindowInfo {
        id: id.to_string(),
        name: format!("name-{id}"),
        title: title.to_string(),
        pid: if closable { 42 } else { 0 },
        proto_ver: if closable { 2 } else { 1 },
        session_count: 1,
        closable,
    }
}

/// 窗口是一级菜单项：同名追加序号，show_id 按 id 生成，旧版窗口不可控
#[test]
fn Tray_WindowFirstLevelItems_1() {
    let windows = vec![
        window("a", "project-a", true),
        window("b", "project-a", true),
        window("c", "legacy", false),
    ];
    let model = build_model(Some(&status(true, false)), &windows, true, None, true);
    assert_eq!(model.windows[0].label, "project-a");
    assert_eq!(model.windows[1].label, "project-a (2)");
    assert_eq!(model.windows[0].show_id, "win:a:show");
    assert!(model.windows[0].enabled);
    assert!(model.windows[1].enabled);
    assert!(!model.windows[2].enabled);
    assert!(model.windows[2].label.contains("旧版"));
}

/// 旧版实例占用设备时禁用「刷新远程密钥」
#[test]
fn Tray_RotateAndLegacy_2() {
    let model = build_model(Some(&status(true, false)), &[], false, None, true);
    assert!(model.rotate_enabled);
    let legacy = build_model(Some(&status(true, true)), &[], false, None, true);
    assert!(!legacy.rotate_enabled);
}

/// 有新版本：更新项进入签名（触发菜单重建）；无更新时不存在
#[test]
fn Tray_UpdateItem_3() {
    let none = build_model(Some(&status(true, false)), &[], false, None, true);
    assert!(none.update.is_none());
    assert_eq!(window_signature(&none), "#");

    let some = build_model(Some(&status(true, false)), &[], false, Some("0.17.0"), true);
    assert_eq!(some.update.as_deref(), Some("更新到 v0.17.0"));
    assert_eq!(window_signature(&some), "#更新到 v0.17.0");

    let en = build_model(Some(&status(true, false)), &[], false, Some("0.17.0"), false);
    assert_eq!(en.update.as_deref(), Some("Update to v0.17.0"));
}
