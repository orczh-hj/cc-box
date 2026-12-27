//! 中继出站客户端测试：配对码重申、token v2 校验、已配对设备、kick 帧。

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use tokio::sync::mpsc;

use crate::remote_client::{
    adopt_client_id, judge_relay_token, kick_relay_client, new_pending_secret,
    paired_secrets_from_config, persist_granted_secret, record_paired_device_label,
    refresh_pair_code, remove_paired_device, replace_paired_device, rename_paired_device,
    rotate_identity, sanitize_auto_label, verify_relay_token, verify_relay_token_detail,
    verify_relay_token_secret,
    BRIDGED_CONNS, DEVICE_TX, MAX_PAIRED_SECRETS, PENDING_SECRETS, PENDING_SECRET_TTL, RELAY,
    TokenVerdict,
};

/// DEVICE_TX/RELAY 全局单例：测试必须串行（并行时挂载/清空互相踩踏）
static TEST_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

/// 测试后恢复全局态，勿污染其他测试
fn reset_globals() {
    *DEVICE_TX.lock() = None;
    let mut st = RELAY.lock();
    st.pair_code.clear();
    st.pair_code_at = None;
}

/// 中继未连接（DEVICE_TX 未挂载）→ 立即报错，不进等待循环
#[tokio::test]
async fn RefreshPairCode_NotConnectedErrors_1() {
    let _g = TEST_LOCK.lock();
    reset_globals();
    let err = refresh_pair_code().await.unwrap_err();
    assert_eq!(err, "relay not connected");
    reset_globals();
}

/// 设备 A 消费一次性配对码后手动重申：模拟 relay 往返（接收端收到
/// pair.create 后延迟写入 pair.created 新码）→ 等待逻辑返回新码
#[tokio::test]
async fn RefreshPairCode_NewCodeArrives_2() {
    let _g = TEST_LOCK.lock();
    reset_globals();
    // 旧码已被设备 A 消费，但本地状态仍保留（本 bug 的卡死状态）
    {
        let mut st = RELAY.lock();
        st.pair_code = "OLDCODE1".into();
        st.pair_code_at = Some(Instant::now());
    }
    // 模拟 run_once 接收循环：DEVICE_TX 挂载，收到 pair.create 后写新码
    let (tx, mut rx) = mpsc::channel::<String>(8);
    *DEVICE_TX.lock() = Some(tx);
    tokio::spawn(async move {
        let _ = rx.recv().await; // pair.create 到达
        tokio::time::sleep(Duration::from_millis(100)).await;
        let mut st = RELAY.lock();
        st.pair_code = "NEWCODE99".into();
        st.pair_code_at = Some(Instant::now());
    });

    let code = refresh_pair_code().await.expect("new pair code");
    assert_eq!(code, "NEWCODE99");
    reset_globals();
}

// ==================== token v2 校验（secret 生成/校验/固化） ====================

/// 测试固定身份（32 hex）
const TEST_DEVICE_ID: &str = "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6";
const TEST_DEVICE_KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const TEST_SECRET: &str = "0123456789abcdef0123456789abcdef";

/// v1 token（无点）放行：兼容「新桌面 + 旧 relay」过渡窗口
///（旧 relay 内存表已完成校验；新 relay 对无点 token 一律拒绝）
#[test]
fn RelayToken_V1_Passthrough_1() {
    assert!(matches!(
        judge_relay_token("deadbeefcafe", TEST_DEVICE_ID, &[], &[]),
        TokenVerdict::Pass
    ));
}

/// v2 命中 pending → Persist；固化后（在持久列表）再判 → Pass
#[test]
fn RelayToken_V2Pending_HitAndPersist_2() {
    let pending = vec![TEST_SECRET.to_string()];
    assert!(matches!(
        judge_relay_token(
            &format!("{}.{}", TEST_DEVICE_ID, TEST_SECRET),
            TEST_DEVICE_ID,
            &[],
            &pending
        ),
        TokenVerdict::Persist(s) if s == TEST_SECRET
    ));
    let persisted = vec![TEST_SECRET.to_string()];
    assert!(matches!(
        judge_relay_token(
            &format!("{}.{}", TEST_DEVICE_ID, TEST_SECRET),
            TEST_DEVICE_ID,
            &persisted,
            &[]
        ),
        TokenVerdict::Pass
    ));
}

/// 非法 token 全部拒绝：未知 secret / 前缀非本机 / 多点 / 段长错
#[test]
fn RelayToken_V2Unknown_Rejected_3() {
    let bad_tokens = [
        // 未知 secret
        format!("{}.ffffffffffffffffffffffffffffffff", TEST_DEVICE_ID),
        // 前缀是别的设备
        format!("b1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6.{}", TEST_SECRET),
        // 多点
        format!("{}.{}.extra", TEST_DEVICE_ID, TEST_SECRET),
        // 前缀段长错
        format!("short.{}", TEST_SECRET),
        // secret 段长错
        format!("{}.shortsecret", TEST_DEVICE_ID),
        // secret 非 hex
        format!("{}.zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz", TEST_DEVICE_ID),
    ];
    for t in &bad_tokens {
        assert!(
            matches!(
                judge_relay_token(t, TEST_DEVICE_ID, &[TEST_SECRET.to_string()], &[]),
                TokenVerdict::Fail
            ),
            "应拒绝: {}",
            t
        );
    }
}

/// verify_relay_token 全链路（隔离 config）：pending 命中 → true 且固化落盘、
/// pending 项被移除；二次校验走持久列表
#[test]
fn RelayToken_VerifyPersists_4() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("relay-verify");
    PENDING_SECRETS.lock().clear();
    crate::remote_server::save_relay_config(None, Some((TEST_DEVICE_ID, TEST_DEVICE_KEY)))
        .unwrap();
    PENDING_SECRETS
        .lock()
        .push((TEST_SECRET.to_string(), Instant::now()));

    let token = format!("{}.{}", TEST_DEVICE_ID, TEST_SECRET);
    assert!(verify_relay_token(&token), "pending 命中应通过");
    // 固化落盘
    let persisted = paired_secrets_from_config();
    assert_eq!(persisted, vec![TEST_SECRET.to_string()]);
    // pending 项已被移除
    assert!(PENDING_SECRETS.lock().is_empty());
    // 二次校验走持久列表依然通过
    assert!(verify_relay_token(&token));
    PENDING_SECRETS.lock().clear();
}

/// 旧配置（只有 pairedSecrets、无 pairedDevices）读取时迁移：条目可校验、
/// 配对时间未知；连接后记最近连接时间，且两个字段同次写回（旧版仍可读）
#[test]
fn PairedDevice_LegacyMigration_7() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("paired-legacy");
    PENDING_SECRETS.lock().clear();
    crate::store::update_app_config(serde_json::json!({
        "remote": {
            "deviceId": TEST_DEVICE_ID,
            "pairedSecrets": [TEST_SECRET],
        }
    }))
    .unwrap();

    let devices = crate::remote_server::load_paired_devices();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].secret, TEST_SECRET);
    assert_eq!(devices[0].paired_at, None, "旧条目无配对时间");
    assert_eq!(devices[0].last_seen_at, None);

    let token = format!("{}.{}", TEST_DEVICE_ID, TEST_SECRET);
    assert_eq!(
        verify_relay_token_secret(&token).as_deref(),
        Some(TEST_SECRET),
        "迁移后的条目应通过校验"
    );
    // 2026-01-01 00:00:00 UTC = 1767225600000 ms；最近连接时间应晚于它
    let seen = crate::remote_server::load_paired_devices()[0].last_seen_at;
    assert!(seen.unwrap() > 1_767_225_600_000, "连接后应记录最近连接时间");

    let raw = crate::store::get_app_config().unwrap().remote.unwrap();
    assert_eq!(raw.paired_secrets, Some(vec![TEST_SECRET.to_string()]), "secret 投影同步写回");
}

/// 移除设备：凭证删除、该设备的在线连接被标记清除、其他设备不受影响
#[tokio::test]
async fn RemovePairedDevice_DropsItsConns_8() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    // 断连会经 gateway 向成员扇出 ConnDrop：与 gateway 测试共用同一把锁，
    // 避免并发时把 ConnDrop 送进别的测试注册的 mock 成员
    let _gw_lock = crate::tests::REMOTE_SERVER_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("paired-remove");
    PENDING_SECRETS.lock().clear();
    crate::remote_server::save_relay_config(None, Some((TEST_DEVICE_ID, TEST_DEVICE_KEY)))
        .unwrap();
    let other = "fedcba9876543210fedcba9876543210";
    persist_granted_secret(TEST_SECRET);
    persist_granted_secret(other);

    let state = &*crate::remote_state::REMOTE_STATE;
    let conn_a = crate::remote_state::next_conn_id();
    let conn_b = crate::remote_state::next_conn_id();
    let (tx_a, _ra) = mpsc::channel::<cc_box_remote_protocol::ServerMessage>(8);
    let (tx_b, _rb) = mpsc::channel::<cc_box_remote_protocol::ServerMessage>(8);
    state.add_conn(conn_a, tx_a, true);
    state.add_conn(conn_b, tx_b, true);
    state.handle_client_message(
        conn_a,
        &cc_box_remote_protocol::ClientMessage::Hello {
            name: None,
            replaces: None,
            client_id: None,
            ver: 1,
            client: "web".into(),
            token: format!("{}.{}", TEST_DEVICE_ID, TEST_SECRET),
        },
    );
    state.handle_client_message(
        conn_b,
        &cc_box_remote_protocol::ClientMessage::Hello {
            name: None,
            replaces: None,
            client_id: None,
            ver: 1,
            client: "web".into(),
            token: format!("{}.{}", TEST_DEVICE_ID, other),
        },
    );
    let mut online = state.online_paired_secrets();
    online.sort();
    assert_eq!(online, vec![TEST_SECRET.to_string(), other.to_string()]);

    remove_paired_device(TEST_SECRET);

    assert!(state.conns_using_secret(TEST_SECRET).is_empty(), "被移除设备的连接应清除");
    assert_eq!(state.conns_using_secret(other), vec![conn_b], "其他设备连接保留");
    assert_eq!(
        paired_secrets_from_config(),
        vec![other.to_string()],
        "仅删除目标凭证"
    );
    state.remove_conn(conn_b);
}

/// 自动标签清洗：控制字符转空格、折叠空白、截断到 64 字符、空串丢弃
#[test]
fn AutoLabel_Sanitize_9() {
    assert_eq!(sanitize_auto_label("  iPhone \u{1}·\n Safari  "), Some("iPhone · Safari".into()));
    assert_eq!(sanitize_auto_label("\u{7}\t "), None);
    // bidi 覆盖/零宽等格式字符直接剔除，不占位
    assert_eq!(sanitize_auto_label("iPh\u{200B}one\u{202E}"), Some("iPhone".into()));
    let long = "a".repeat(70);
    assert_eq!(sanitize_auto_label(&long).map(|s| s.chars().count()), Some(64));
}

/// 设备标签与重命名：首个上报的标签记为自动标签、之后不被覆盖；
/// 手动名字优先且不受标签影响，清空后回退
#[test]
fn PairedDevice_LabelAndRename_10() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("paired-label");
    PENDING_SECRETS.lock().clear();
    persist_granted_secret(TEST_SECRET);

    record_paired_device_label(TEST_SECRET, Some("iPhone · Safari"));
    record_paired_device_label(TEST_SECRET, Some("Android · Chrome"));
    let d = &crate::remote_server::load_paired_devices()[0];
    assert_eq!(d.auto_label.as_deref(), Some("iPhone · Safari"), "已有标签不覆盖");
    assert_eq!(d.name, None);

    rename_paired_device(TEST_SECRET, "  我的\u{0}手机 ");
    let d = &crate::remote_server::load_paired_devices()[0];
    assert_eq!(d.name.as_deref(), Some("我的 手机"));
    assert_eq!(d.auto_label.as_deref(), Some("iPhone · Safari"), "重命名不动自动标签");

    rename_paired_device(TEST_SECRET, "");
    let d = &crate::remote_server::load_paired_devices()[0];
    assert_eq!(d.name, None, "空串清除名字");

    // 未配对的 secret：no-op，不新增条目
    record_paired_device_label("ffffffffffffffffffffffffffffffff", Some("X"));
    rename_paired_device("ffffffffffffffffffffffffffffffff", "X");
    assert_eq!(crate::remote_server::load_paired_devices().len(), 1);
}

/// 已配对设备上线/断开 → 仅桌面事件 `paired-devices-changed`（设置-远程据此即时
/// 刷新）；上线时记下 hello 上报的标签；LAN 直连连接断开不发该事件
#[tokio::test]
async fn PairedDevice_ChangeEvent_11() {
    let _hook_lock = crate::tests::HOOK_TEST_LOCK.lock();
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("paired-event");
    PENDING_SECRETS.lock().clear();
    crate::remote_server::save_relay_config(None, Some((TEST_DEVICE_ID, TEST_DEVICE_KEY)))
        .unwrap();
    persist_granted_secret(TEST_SECRET);

    use std::sync::{Arc, Mutex as StdMutex};
    let received: Arc<StdMutex<Vec<String>>> = Arc::new(StdMutex::new(Vec::new()));
    let sink = received.clone();
    crate::remote_state::set_event_hook(Box::new(move |name, _id, _data| {
        sink.lock().unwrap().push(name.to_string());
    }));
    struct HookGuard;
    impl Drop for HookGuard {
        fn drop(&mut self) {
            crate::remote_state::clear_event_hook();
        }
    }
    let _guard = HookGuard;

    let state = crate::remote_state::RemoteState::new();
    let conn_relay = crate::remote_state::next_conn_id();
    let (tx_r, _rr) = mpsc::channel::<cc_box_remote_protocol::ServerMessage>(8);
    state.add_conn(conn_relay, tx_r, true);
    state.handle_client_message(
        conn_relay,
        &cc_box_remote_protocol::ClientMessage::Hello {
            name: Some("iPhone · Safari".into()),
            replaces: None,
            client_id: None,
            ver: 1,
            client: "web".into(),
            token: format!("{}.{}", TEST_DEVICE_ID, TEST_SECRET),
        },
    );
    let got = received.lock().unwrap().clone();
    assert_eq!(
        got.iter().filter(|n| n.as_str() == crate::events::names::PAIRED_DEVICES_CHANGED).count(),
        1,
        "上线应发一次事件，实际: {:?}",
        got
    );
    assert_eq!(
        crate::remote_server::load_paired_devices()[0].auto_label.as_deref(),
        Some("iPhone · Safari"),
        "hello 上报的标签应记入该设备"
    );

    // 断开 → 再发一次
    received.lock().unwrap().clear();
    state.remove_conn(conn_relay);
    assert_eq!(received.lock().unwrap().as_slice(), [crate::events::names::PAIRED_DEVICES_CHANGED]);

    // LAN 直连连接（无配对 secret）断开 → 不发
    received.lock().unwrap().clear();
    let conn_lan = crate::remote_state::next_conn_id();
    let (tx_l, _rl) = mpsc::channel::<cc_box_remote_protocol::ServerMessage>(8);
    state.add_conn(conn_lan, tx_l, false);
    state.remove_conn(conn_lan);
    assert!(received.lock().unwrap().is_empty());
}

/// LRU 上限：固化超过 MAX_PAIRED_SECRETS 后保留最新 16 条（最旧淘汰）
#[test]
fn RelaySecret_Lru_Cap16_5() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("relay-lru");
    PENDING_SECRETS.lock().clear();

    for i in 0..=MAX_PAIRED_SECRETS {
        persist_granted_secret(&format!("{:032x}", i));
    }
    let persisted = paired_secrets_from_config();
    assert_eq!(persisted.len(), MAX_PAIRED_SECRETS, "应淘汰到上限");
    // 最旧的（i=0）被淘汰，最新的（i=16）保留
    assert!(!persisted.iter().any(|s| s == &format!("{:032x}", 0)));
    assert!(persisted.iter().any(|s| s == &format!("{:032x}", MAX_PAIRED_SECRETS)));
    PENDING_SECRETS.lock().clear();
}

/// rotate_identity 清空持久列表与 pending（安全阻断语义：配对凭证全部作废）
#[test]
fn RelaySecret_RotateIdentity_Clears_6() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("relay-rotate");
    PENDING_SECRETS.lock().clear();
    crate::remote_server::save_relay_config(None, Some((TEST_DEVICE_ID, TEST_DEVICE_KEY)))
        .unwrap();
    persist_granted_secret(TEST_SECRET);
    PENDING_SECRETS
        .lock()
        .push(("ffffffffffffffffffffffffffffffff".to_string(), Instant::now()));

    rotate_identity();

    assert!(paired_secrets_from_config().is_empty(), "持久列表应清空");
    assert!(PENDING_SECRETS.lock().is_empty(), "pending 应清空");
}

/// 过期 pending 在下次 new_pending_secret 时被懒清理
#[test]
fn RelaySecret_PendingTtl_Expired_7() {
    let _g = TEST_LOCK.lock();
    PENDING_SECRETS.lock().clear();
    // 塞入一个已过期的项（TTL 之前的时间点）
    PENDING_SECRETS.lock().push((
        "ffffffffffffffffffffffffffffffff".to_string(),
        Instant::now() - PENDING_SECRET_TTL - Duration::from_secs(1),
    ));

    let fresh = new_pending_secret();
    let pending = PENDING_SECRETS.lock();
    assert_eq!(pending.len(), 1, "过期项应被清理");
    assert_eq!(pending[0].0, fresh);
    drop(pending);
    PENDING_SECRETS.lock().clear();
}

/// persist_granted_secret 幂等：重复固化同一 secret 列表不膨胀
#[test]
fn RelaySecret_Granted_PersistIdempotent_8() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("relay-granted");
    PENDING_SECRETS.lock().clear();

    persist_granted_secret(TEST_SECRET);
    persist_granted_secret(TEST_SECRET);
    assert_eq!(paired_secrets_from_config(), vec![TEST_SECRET.to_string()]);
    PENDING_SECRETS.lock().clear();
}

/// LRU 超限时淘汰最久未连接的，不按插入序：最早配对、一直在用的设备不该被
/// 后来重扫产生、从未上线的条目挤掉（按插入序淘汰时它排最前）
#[test]
fn RelaySecret_Lru_DropsLeastRecentlySeen_9() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("relay-lru-seen");
    PENDING_SECRETS.lock().clear();

    let oldest_in_use = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let dead = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    persist_granted_secret(oldest_in_use);
    persist_granted_secret(dead);
    // 最早配对的那台最近连过；另一台是重扫留下的、从未上线
    crate::remote_server::mutate_paired_devices(|devices| {
        devices[0].last_seen_at = Some(1_767_225_600_000);
    })
    .unwrap();
    for i in 0..(MAX_PAIRED_SECRETS - 1) {
        persist_granted_secret(&format!("{:032x}", i));
    }

    let persisted = paired_secrets_from_config();
    assert_eq!(persisted.len(), MAX_PAIRED_SECRETS, "应淘汰到上限");
    assert!(
        persisted.contains(&oldest_in_use.to_string()),
        "最早配对、最近连过的设备保留"
    );
    assert!(!persisted.contains(&dead.to_string()), "从未上线的条目淘汰");
    PENDING_SECRETS.lock().clear();
}

/// 同一浏览器重新配对（hello.replaces 声明旧凭证）：旧条目移除、列表不再重复，
/// 新条目沿用旧条目的名字 / 标签 / 配对时间；旧条目不存在或指向自己时不动
#[test]
fn PairedDevice_Replace_MergesIntoNew_10() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("paired-replace");
    PENDING_SECRETS.lock().clear();

    let old = "cccccccccccccccccccccccccccccccc";
    persist_granted_secret(old);
    persist_granted_secret(TEST_SECRET);
    crate::remote_server::mutate_paired_devices(|devices| {
        devices[0].name = Some("我的手机".into());
        devices[0].paired_at = Some(1_700_000_000_000);
        devices[0].auto_label = Some("Android · WeChat".into());
    })
    .unwrap();

    replace_paired_device(old, TEST_SECRET);
    let devices = crate::remote_server::load_paired_devices();
    assert_eq!(devices.len(), 1, "旧条目移除，列表不再重复");
    assert_eq!(devices[0].secret, TEST_SECRET);
    assert_eq!(devices[0].name.as_deref(), Some("我的手机"), "手动名字沿用");
    assert_eq!(devices[0].paired_at, Some(1_700_000_000_000), "配对时间沿用");
    assert_eq!(devices[0].auto_label.as_deref(), Some("Android · WeChat"));

    // 旧条目已不存在 / 指向自己：不动
    replace_paired_device(old, TEST_SECRET);
    replace_paired_device(TEST_SECRET, TEST_SECRET);
    assert_eq!(crate::remote_server::load_paired_devices().len(), 1);
    PENDING_SECRETS.lock().clear();
}

/// 手机端稳定身份：手机丢了旧条目（说不出来旧 secret，无 replaces）但还留着 clientId
/// → 扫码后首次 hello，桌面按 clientId 把旧条目并入新条目（名字 / 配对时间沿用），列表不重复
#[test]
fn PairedDevice_AdoptClientId_MergesOldEntry_11() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("paired-client-id");
    PENDING_SECRETS.lock().clear();

    let client = "89abcdef0123456789abcdef01234567";
    let old = "cccccccccccccccccccccccccccccccc";
    let new = "dddddddddddddddddddddddddddddddd";
    persist_granted_secret(old);
    persist_granted_secret(new);
    crate::remote_server::mutate_paired_devices(|devices| {
        devices[0].name = Some("我的手机".into());
        devices[0].paired_at = Some(1_700_000_000_000);
        devices[0].client_id = Some(client.into());
        // 新条目尚未记 clientId（扫码后首次 hello 之前的状态）
        assert_eq!(devices[1].client_id, None);
    })
    .unwrap();

    adopt_client_id(client, new, true);
    let devices = crate::remote_server::load_paired_devices();
    assert_eq!(devices.len(), 1, "旧条目并入新条目，列表不再重复");
    assert_eq!(devices[0].secret, new);
    assert_eq!(devices[0].client_id.as_deref(), Some(client));
    assert_eq!(devices[0].name.as_deref(), Some("我的手机"), "手动名字沿用");
    assert_eq!(devices[0].paired_at, Some(1_700_000_000_000), "配对时间沿用");

    // 回填：已配对的旧条目（无 clientId）首次带 clientId 上线 → 只记身份，条目数不变
    let other_phone = "0123456789abcdef0123456789abcdef";
    let legacy = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    persist_granted_secret(legacy);
    adopt_client_id(other_phone, legacy, false);
    let devices = crate::remote_server::load_paired_devices();
    assert_eq!(devices.len(), 2, "回填只记身份，不新增也不合并");
    let legacy_entry = devices.iter().find(|d| d.secret == legacy).unwrap();
    assert_eq!(legacy_entry.client_id.as_deref(), Some(other_phone));

    // 重复上报同一 clientId：幂等
    adopt_client_id(other_phone, legacy, false);
    assert_eq!(crate::remote_server::load_paired_devices(), devices);

    // 已配对设备报别人的 clientId（不是扫码后的首次连接）：对方的条目必须原样保留
    // ——clientId 不做鉴权，若在这里允许合并，任何一台已配对设备都能把别人永久踢出
    // 配对名单；自己的条目也不被改写
    let intruder = "ffffffffffffffffffffffffffffffff";
    persist_granted_secret(intruder);
    let before = crate::remote_server::load_paired_devices();
    adopt_client_id(client, intruder, false);
    assert_eq!(crate::remote_server::load_paired_devices(), before, "非首次连接不得凭 clientId 动任何条目");
    let victim = crate::remote_server::load_paired_devices()
        .into_iter()
        .find(|d| d.client_id.as_deref() == Some(client))
        .expect("被冒充的设备仍在配对名单里");
    assert_eq!(victim.secret, new);

    // 形态不合法的 clientId：对存在的条目传非法 id，条目不被改
    adopt_client_id("not-hex", new, true);
    assert_eq!(crate::remote_server::load_paired_devices(), before);

    // 未配对的 secret：no-op
    adopt_client_id(client, "ababababababababababababababababab", true);
    assert_eq!(crate::remote_server::load_paired_devices(), before);
    PENDING_SECRETS.lock().clear();
}

/// hello 校验同时判定「是否需要写 clientId」：扫码后首次连接总是需要；已配对条目
/// 已记同一 clientId → 不需要（hello 热路径不进写锁）；未记 → 需要。
/// clientId 不参与放行判定：形态非法只是不写，token 照常通过
#[test]
fn RelayToken_DetailAdoptFlag_12() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("relay-detail-adopt");
    PENDING_SECRETS.lock().clear();
    let client = "89abcdef0123456789abcdef01234567";

    crate::remote_server::save_relay_config(None, Some((TEST_DEVICE_ID, TEST_DEVICE_KEY)))
        .unwrap();
    let with_id = "cccccccccccccccccccccccccccccccc";
    let without_id = "dddddddddddddddddddddddddddddddd";
    let fresh = new_pending_secret();
    crate::remote_server::save_paired_secrets(&[with_id.into(), without_id.into()]).unwrap();
    crate::remote_server::mutate_paired_devices(|devices| {
        devices[0].client_id = Some(client.into());
    })
    .unwrap();
    let token = |s: &str| format!("{}.{}", TEST_DEVICE_ID, s);

    let v = verify_relay_token_detail(&token(with_id), Some(client)).unwrap();
    assert_eq!((v.secret.as_str(), v.fresh, v.adopt_client_id), (with_id, false, false));
    let v = verify_relay_token_detail(&token(with_id), None).unwrap();
    assert!(!v.adopt_client_id);
    let v = verify_relay_token_detail(&token(without_id), Some(client)).unwrap();
    assert_eq!((v.secret.as_str(), v.fresh, v.adopt_client_id), (without_id, false, true));

    let v = verify_relay_token_detail(&token(&fresh), Some(client)).unwrap();
    assert_eq!((v.secret.as_str(), v.fresh, v.adopt_client_id), (fresh.as_str(), true, true));
    // 首次连接顺带固化：pending 摘除、条目落盘（尚无 clientId，由 adopt 写）
    let v = verify_relay_token_detail(&token("ababababababababababababababababab"), Some(client));
    assert!(v.is_none(), "未配对的 secret 仍被拒：clientId 不影响放行");
    let next = new_pending_secret();
    let v = verify_relay_token_detail(&token(&next), Some("not-hex")).unwrap();
    assert_eq!((v.fresh, v.adopt_client_id), (true, false), "形态非法的 clientId 不写");
    assert!(PENDING_SECRETS.lock().is_empty());
    PENDING_SECRETS.lock().clear();
}

// ==================== client.kick（校验失败踢连接） ====================

/// kick 帧：本地 conn_id 经 BRIDGED_CONNS 反查 relay conn_id，
/// 组出 client.kick 帧发送；未挂载/无映射时静默 no-op
#[tokio::test]
async fn KickRelayClient_FrameAndSilentNoop_1() {
    let _g = TEST_LOCK.lock();
    reset_globals();

    // 无映射 → no-op（不 panic、不发送）
    let (tx, mut rx) = mpsc::channel::<String>(8);
    *DEVICE_TX.lock() = Some(tx);
    kick_relay_client(424242, "invalid token");
    assert!(rx.try_recv().is_err(), "未知连接不应发送 kick 帧");

    // 有映射 → 发送 client.kick（relay conn_id 正确回填）
    BRIDGED_CONNS.lock().insert(7, 424242);
    kick_relay_client(424242, "invalid token");
    let frame = rx.try_recv().expect("kick frame");
    let v: serde_json::Value = serde_json::from_str(&frame).unwrap();
    assert_eq!(v["type"], "client.kick");
    assert_eq!(v["conn"].as_u64(), Some(7));
    assert_eq!(v["reason"], "invalid token");
    BRIDGED_CONNS.lock().remove(&7);

    // DEVICE_TX 未挂载 → no-op
    *DEVICE_TX.lock() = None;
    kick_relay_client(424242, "invalid token");
    reset_globals();
}

/// Hello 校验失败分支 → kick 帧（组合链路）：注入桥接映射与 DEVICE_TX，
/// 经 RemoteState Hello 分支触发，断言 relay 收到 client.kick（relay 侧
/// 下发 hello.error 并断连由 relay 集成测试 RelayClient_KickOnVerifyFail
/// 覆盖）
#[tokio::test]
async fn HelloVerifyFail_SendsKickFrame_1() {
    let _g = TEST_LOCK.lock();
    let _cfg_lock = crate::tests::CONFIG_DIR_TEST_LOCK.lock();
    let _cfg = crate::tests::TestConfigDirGuard::new("hello-kick-frame");
    reset_globals();
    crate::remote_server::save_paired_secrets(&[TEST_SECRET.to_string()]).unwrap();
    crate::remote_server::save_relay_config(
        None,
        Some((TEST_DEVICE_ID, TEST_DEVICE_KEY)),
    )
    .unwrap();

    let (tx, mut kick_rx) = mpsc::channel::<String>(8);
    *DEVICE_TX.lock() = Some(tx);
    let state = crate::remote_state::RemoteState::new();
    let conn = crate::remote_state::next_conn_id();
    let (bridge_tx, _bridge_rx) =
        mpsc::channel::<cc_box_remote_protocol::ServerMessage>(8);
    state.add_conn(conn, bridge_tx, true);
    BRIDGED_CONNS.lock().insert(7, conn);

    state.handle_client_message(
        conn,
        &cc_box_remote_protocol::ClientMessage::Hello {
            name: None,
            replaces: None,
            client_id: None,
            ver: 1,
            client: "web".into(),
            // 前缀正确但 secret 未配对（伪造）
            token: format!("{}.ffffffffffffffffffffffffffffffff", TEST_DEVICE_ID),
        },
    );

    let frame = tokio::time::timeout(Duration::from_secs(3), kick_rx.recv())
        .await
        .expect("kick frame timeout")
        .expect("channel closed");
    let v: serde_json::Value = serde_json::from_str(&frame).unwrap();
    assert_eq!(v["type"], "client.kick");
    assert_eq!(v["conn"].as_u64(), Some(7));
    assert_eq!(v["reason"], "invalid token");

    BRIDGED_CONNS.lock().remove(&7);
    reset_globals();
}

/// 对端只 accept 不应答（TCP 已建立、握手永不完成）→ 连接限时返回 TimedOut，
/// 不得永久挂起（2026-12-18 现场：DNS 抖动后 TCP 建立而 TLS 握手无响应，
/// run_loop 卡死在 connect_async，relay 断开后再也不重连）
#[tokio::test]
async fn RelayConnect_HandshakeHang_TimesOut_1() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // 收下连接后攥着不读写：TCP 保持建立，握手永无响应
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((stream, _)) = listener.accept().await {
            held.push(stream);
        }
    });
    let url = format!("ws://{addr}/ws/device");

    let started = Instant::now();
    // 外层 5s 只是让失败可见：无超时时这里先挂住，测试判红
    let res = tokio::time::timeout(
        Duration::from_secs(5),
        crate::remote_client::connect_relay(&url, Duration::from_millis(500)),
    )
    .await
    .expect("connect_relay 永久挂起：连接没有整体超时");
    let err = res.expect_err("对端从未应答握手，不应连接成功");

    match err {
        tokio_tungstenite::tungstenite::Error::Io(e) => {
            assert_eq!(e.kind(), std::io::ErrorKind::TimedOut);
        }
        other => panic!("expected io TimedOut, got {other}"),
    }
    assert!(started.elapsed() < Duration::from_secs(5));
}

/// 正常握手不受限时影响：对端完成 WS 握手 → 连接成功
#[tokio::test]
async fn RelayConnect_NormalHandshake_Ok_2() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            // 完成握手后持有连接，等客户端断开
            let _ = tokio_tungstenite::accept_async(stream).await;
        }
    });
    let url = format!("ws://{addr}/ws/device");

    let ws = tokio::time::timeout(
        Duration::from_secs(5),
        crate::remote_client::connect_relay(&url, Duration::from_secs(30)),
    )
    .await
    .expect("connect_relay hung")
    .expect("normal handshake should succeed");
    drop(ws);
}
