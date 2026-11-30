//! 命令行入口解析测试。

use crate::cli::{parse, Invocation};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// 帮助与版本优先于其他启动角色
#[test]
fn Cli_HelpAndVersion_1() {
    assert_eq!(parse(&args(&["-h"])), Invocation::Help);
    assert_eq!(parse(&args(&["--help"])), Invocation::Help);
    assert_eq!(parse(&args(&["-V"])), Invocation::Version);
    assert_eq!(parse(&args(&["--version"])), Invocation::Version);
    // 帮助优先于其他角色
    assert_eq!(parse(&args(&["--broker", "-h"])), Invocation::Help);
}

/// Broker 两种模式：未知参数（旧版 --autostart）忽略
#[test]
fn Cli_BrokerModes_2() {
    assert_eq!(parse(&args(&["--broker"])), Invocation::Broker);
    // 旧版注册的登录项仍带 --autostart：未知参数忽略，行为不变
    assert_eq!(
        parse(&args(&["--broker", "--autostart"])),
        Invocation::Broker
    );
    assert_eq!(parse(&args(&["--quit-broker"])), Invocation::QuitBroker);
}

/// GUI 模式：仅存在的目录作为初始项目，未知选项忽略
#[test]
fn Cli_GuiArgs_3() {
    assert_eq!(
        parse(&args(&["--new-window"])),
        Invocation::Gui { initial_dir: None, new_window: true }
    );
    // 未知选项忽略
    assert_eq!(
        parse(&args(&["--unknown"])),
        Invocation::Gui { initial_dir: None, new_window: false }
    );
    // 仅存在的目录作为初始项目；文件/不存在路径忽略
    let dir = std::env::temp_dir();
    let dir_str = dir.to_string_lossy().to_string();
    assert_eq!(
        parse(&args(&[&dir_str])),
        Invocation::Gui { initial_dir: Some(dir_str), new_window: false }
    );
    assert_eq!(
        parse(&args(&["Z:/__no_such_dir__"])),
        Invocation::Gui { initial_dir: None, new_window: false }
    );
}
