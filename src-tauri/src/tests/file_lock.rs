//! 跨平台 OS 排他文件锁测试。

use crate::file_lock::FileLock;

/// 同一文件第二次加锁失败，释放后可重新加锁
#[test]
fn FileLock_SecondAcquireFails_1() {
    let dir = std::env::temp_dir().join(format!(
        "cc-box-lock-test-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("test.lock");
    let first = FileLock::try_exclusive(&path).expect("first lock");
    assert!(FileLock::try_exclusive(&path).is_err(), "second must fail");
    drop(first);
    assert!(FileLock::try_exclusive(&path).is_ok(), "released lock reusable");
    let _ = std::fs::remove_dir_all(&dir);
}
