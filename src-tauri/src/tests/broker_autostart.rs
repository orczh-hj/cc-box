//! 开机自启动条目内容生成测试。

use std::path::Path;

use crate::broker::autostart::{launch_agent_plist, windows_run_value, xdg_desktop_entry};

/// Windows Run 值 / macOS plist / Linux desktop 均指向 --broker 且不带旧版 --autostart
#[test]
fn Autostart_ContentBuilders_1() {
    let exe = Path::new("/tmp/CC Box/cc-box");
    assert_eq!(
        windows_run_value(exe),
        "\"/tmp/CC Box/cc-box\" --broker"
    );
    let plist = launch_agent_plist(exe);
    assert!(plist.contains("<key>RunAtLoad</key>"));
    assert!(plist.contains("<string>--broker</string>"));
    assert!(!plist.contains("--autostart"));
    let desktop = xdg_desktop_entry(exe);
    assert!(desktop.contains("Exec=\"/tmp/CC Box/cc-box\" --broker"));
    assert!(desktop.contains("X-GNOME-Autostart-enabled=true"));
}

/// 路径中的 XML 特殊字符在 plist 中被转义
#[test]
fn Autostart_XmlEscape_2() {
    let plist = launch_agent_plist(Path::new("/tmp/A&B<C>\"D\".app"));
    assert!(plist.contains("A&amp;B&lt;C&gt;&quot;D&quot;.app"));
}

/// Desktop Entry Exec 对引号、反斜杠、$、字段码 % 做转义
#[test]
fn Autostart_DesktopExecEscape_3() {
    let desktop = xdg_desktop_entry(Path::new("/tmp/A B/\\$X%Y\"Z"));
    assert!(
        desktop.contains(r#"Exec="/tmp/A B/\\\$X%%Y\"Z" --broker"#),
        "unexpected desktop entry: {}",
        desktop
    );
}
