//! Broker 侧更新流水线决策测试。

use std::sync::atomic::Ordering;

use crate::broker::update::{
    decide, resolve_auto_update, should_install_after_download, Decision, InstallGuard,
    INSTALLING,
};

/// 自动更新开关缺字段（旧版本 config）时默认开启
#[test]
fn Update_AutoUpdateDefaultOn_1() {
    // 旧 config / 字段缺失 = 默认开启
    assert!(resolve_auto_update(None));
    assert!(resolve_auto_update(Some(true)));
    assert!(!resolve_auto_update(Some(false)));
}

/// 有新版本一律下载；仅「已下载当前版本 + 开关开 + 零窗口 + 未安装中」才安装
#[test]
fn Update_DownloadThenInstall_2() {
    // 有新版本且未下载：无论开关/窗口数都先下载，不安装
    assert_eq!(decide(Some("1.0"), None, false, 3, false), Decision::Download);
    assert_eq!(decide(Some("1.0"), None, true, 3, false), Decision::Download);
    assert_eq!(decide(Some("1.0"), None, true, 0, false), Decision::Download);
    // 已下载：零窗口 + 开关开 → 安装
    assert_eq!(decide(Some("1.0"), Some("1.0"), true, 0, false), Decision::Install);
    // 有窗口等下次
    assert_eq!(decide(Some("1.0"), Some("1.0"), true, 2, false), Decision::None);
    // 开关关不自动装
    assert_eq!(decide(Some("1.0"), Some("1.0"), false, 0, false), Decision::None);
    // 安装中不重入
    assert_eq!(decide(Some("1.0"), Some("1.0"), true, 0, true), Decision::None);
    // 无更新无事可做
    assert_eq!(decide(None, None, true, 0, false), Decision::None);
}

/// 线上版本换代后重新下载，不得安装旧包
#[test]
fn Update_VersionSwap_3() {
    // 已下载 0.9、线上已是 1.0：需重新下载，不得安装旧版
    assert_eq!(decide(Some("1.0"), Some("0.9"), true, 0, false), Decision::Download);
}

/// 安装互斥：持用期间第二次获取被拒，Drop 后复位可再取
#[test]
fn Update_InstallGuardMutex_4() {
    // 写侧互斥：第一次获取成功，持用期间第二次被拒；Drop 后复位可再取
    let _g1 = InstallGuard::acquire();
    assert!(_g1.is_some(), "first acquire must succeed");
    assert!(INSTALLING.load(Ordering::SeqCst));
    assert!(InstallGuard::acquire().is_none(), "second acquire must be rejected");
    drop(_g1);
    assert!(!INSTALLING.load(Ordering::SeqCst), "drop must reset the flag");
    assert!(InstallGuard::acquire().is_some(), "re-acquire after drop must succeed");
}

/// 下载完成即刻评估：零窗口且开关开 → 立即安装（不等下次周期检查）
#[test]
fn Update_InstallImmediatelyAfterDownload_5() {
    assert!(should_install_after_download(true, 0, false));
    // 有窗口 → 等下次检查
    assert!(!should_install_after_download(true, 2, false));
    // 开关关 → 不自动装
    assert!(!should_install_after_download(false, 0, false));
    // 安装中 → 不重入
    assert!(!should_install_after_download(true, 0, true));
}
