//! Broker 生命周期标记与单实例锁测试。

use crate::broker::lifecycle::{self, classify, LifecycleState, Suppression};

#[test]
fn Lifecycle_UserQuitSuppressesUntilExplicitClear_1() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = super::TestConfigDirGuard::new("lifecycle-user-quit");

    lifecycle::write(LifecycleState::UserQuit, None).unwrap();
    assert!(!lifecycle::should_autostart(), "user_quit 必须抑制自动拉起");

    lifecycle::clear_user_quit();
    assert!(lifecycle::should_autostart(), "显式清除后允许拉起");
    let _ = lifecycle::clear();
}

#[test]
fn Lifecycle_UpdateInProgressVersionGate_2() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = super::TestConfigDirGuard::new("lifecycle-update");

    // 同版本 + 新鲜标记 → 抑制（更新尚未完成）
    lifecycle::write(
        LifecycleState::UpdateInProgress,
        Some(env!("APP_VERSION").to_string()),
    )
    .unwrap();
    assert!(!lifecycle::should_autostart());

    // 版本已变化 → 视为更新完成，清除并允许
    lifecycle::write(LifecycleState::UpdateInProgress, Some("0.0.0".to_string())).unwrap();
    assert!(lifecycle::should_autostart());
    assert!(lifecycle::read().is_none(), "版本变化应清除标记");
    let _ = lifecycle::clear();
}

#[test]
fn Lifecycle_RunningAndIdleAllowAutostart_3() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = super::TestConfigDirGuard::new("lifecycle-running");

    lifecycle::write(LifecycleState::Running, None).unwrap();
    assert!(lifecycle::should_autostart());

    lifecycle::write(LifecycleState::IdleExit, None).unwrap();
    assert!(lifecycle::should_autostart(), "空闲回收不抑制下次启动");
    let _ = lifecycle::clear();
}

#[test]
fn BrokerInstanceLock_SecondAcquireFails_4() {
    let _cfg_lock = super::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = super::TestConfigDirGuard::new("broker-single-instance");

    let first = crate::broker::ownership::BrokerInstanceGuard::acquire().unwrap();
    assert!(
        crate::broker::ownership::BrokerInstanceGuard::acquire().is_err(),
        "同一配置目录只允许一个 Broker"
    );
    drop(first);
    assert!(
        crate::broker::ownership::BrokerInstanceGuard::acquire().is_ok(),
        "释放后可重新获取"
    );
}

/// user_quit 标记始终产生持久抑制
#[test]
fn Lifecycle_ClassifyUserQuit_5() {
    assert_eq!(
        classify(LifecycleState::UserQuit, None, 0, "1.0.0"),
        Suppression::UserQuit
    );
}

/// update_in_progress 仅在同版本且 5 分钟窗口内才抑制
#[test]
fn Lifecycle_ClassifyUpdateWindow_6() {
    // 同版本 + 窗口内：安装器可能仍在替换文件 → 瞬态抑制
    assert_eq!(
        classify(LifecycleState::UpdateInProgress, Some("1.0.0"), 1000, "1.0.0"),
        Suppression::UpdateInProgress
    );
    // 版本已变（新版本已在运行）：标记过期，可启动
    assert_eq!(
        classify(LifecycleState::UpdateInProgress, Some("0.9.0"), 1000, "1.0.0"),
        Suppression::None
    );
    // 超过 5 分钟窗口：即使版本相同也放行，避免安装失败导致永久不可用
    assert_eq!(
        classify(LifecycleState::UpdateInProgress, Some("1.0.0"), 5 * 60 * 1000, "1.0.0"),
        Suppression::None
    );
}

/// running 与旧版 idle_exit 标记都不抑制启动
#[test]
fn Lifecycle_ClassifyRunning_7() {
    assert_eq!(
        classify(LifecycleState::Running, None, 0, "1.0.0"),
        Suppression::None
    );
    assert_eq!(
        classify(LifecycleState::IdleExit, None, 0, "1.0.0"),
        Suppression::None
    );
}

/// 仅中继已连且配对码为空（过期被过滤）时才重申配对码
#[test]
fn Broker_PairCodeRefreshPredicate_8() {
    use crate::broker::pair_code_needs_refresh;
    assert!(pair_code_needs_refresh(true, ""));
    assert!(!pair_code_needs_refresh(false, ""));
    assert!(!pair_code_needs_refresh(true, "ABCD"));
}
