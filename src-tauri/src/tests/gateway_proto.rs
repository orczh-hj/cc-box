//! Broker ↔ GUI 实例 IPC 协议编解码测试。

use crate::gateway_proto::{
    BrokerAdminRequest, BrokerAdminResponse, BrokerExitReason, BrokerOp, GwDown, GwUp,
    WindowAction, LEGACY_PROTO_VER,
};

/// 从协议文档/样例的真实 JSON 帧解码，各 type tag 落到对应变体
#[test]
fn GatewayProto_DecodeTypeTags_1() {
    // remote/docs/protocol.md：client.msg { connId, viaRelay, msg }，msg 为 samples/client-pty-input.json
    let down: GwDown = serde_json::from_str(
        r#"{"type":"client.msg","connId":7,"viaRelay":true,"msg":{"type":"pty.input","id":"0b6b2d8e-1a2b-4c3d-9e8f-7a6b5c4d3e2f","data":"ls\r"}}"#,
    )
    .unwrap();
    assert!(matches!(
        down,
        GwDown::ClientMsg {
            conn_id: 7,
            via_relay: true,
            ..
        }
    ));

    // remote/docs/protocol.md：to.conn { connId, msg }，msg 为 samples/server-pty-output.json
    let up: GwUp = serde_json::from_str(
        r#"{"type":"to.conn","connId":7,"msg":{"type":"pty.output","id":"0b6b2d8e-1a2b-4c3d-9e8f-7a6b5c4d3e2f","data":"hello","seq":3}}"#,
    )
    .unwrap();
    assert!(matches!(up, GwUp::ToConn { conn_id: 7, .. }));

    // remote/docs/protocol.md：member.hello（v2）{ver:2, instanceId, secret, label, pid, windowTitle, sessions[]}
    let hello: GwUp = serde_json::from_str(
        r#"{"type":"member.hello","ver":2,"instanceId":"i","secret":"s","label":"proj","pid":1234,"windowTitle":"Proj","sessions":[]}"#,
    )
    .unwrap();
    assert!(matches!(hello, GwUp::MemberHello { pid: 1234, .. }));

    // remote/docs/protocol.md：register.ok { instanceName, gatewayId }
    let ok: GwDown = serde_json::from_str(
        r#"{"type":"register.ok","instanceName":"实例 1","gatewayId":"g-1"}"#,
    )
    .unwrap();
    assert!(matches!(
        ok,
        GwDown::RegisterOk {
            instance_name,
            gateway_id
        } if instance_name == "实例 1" && gateway_id == "g-1"
    ));

    // remote/docs/protocol.md：管理请求首帧 type = "admin"
    let req: BrokerAdminRequest = serde_json::from_str(
        r#"{"type":"admin","id":1,"secret":"s","op":{"op":"setEnabled","enabled":true}}"#,
    )
    .unwrap();
    assert!(matches!(
        req,
        BrokerAdminRequest::Admin {
            id: 1,
            op: BrokerOp::SetEnabled { enabled: true },
            ..
        }
    ));

    // remote/docs/protocol.md：管理响应 admin.result
    let resp: BrokerAdminResponse = serde_json::from_str(
        r#"{"type":"admin.result","id":1,"ok":true}"#,
    )
    .unwrap();
    assert!(matches!(
        resp,
        BrokerAdminResponse::Result {
            id: 1,
            ok: true,
            status: None,
            error: None,
            payload: None,
        }
    ));
}

/// v1 成员 hello 不带 label/pid/windowTitle 也能解析
#[test]
fn GatewayProto_LegacyHelloWithoutLabel_2() {
    // v1 成员不带 label：serde default 兼容
    let raw = r#"{"type":"member.hello","ver":1,"instanceId":"i","secret":"s","sessions":[]}"#;
    let hello: GwUp = serde_json::from_str(raw).unwrap();
    match hello {
        GwUp::MemberHello { ver, label, .. } => {
            assert_eq!(ver, LEGACY_PROTO_VER);
            assert_eq!(label, None);
        }
        other => panic!("unexpected {:?}", other),
    }
}

/// 旧 Broker 的 client.msg 帧带 holder 字段：忽略字段，消息本身可解析
#[test]
fn GatewayProto_LegacyClientMsgHolderIgnored_3() {
    // 旧 Broker 的 client.msg 帧（per-session 化之前）携带 holder 字段：
    // 新成员解析时未知字段被忽略（serde 默认），消息本身不受影响
    let raw = r#"{"type":"client.msg","connId":1,"viaRelay":false,"msg":{"type":"ping"},"holder":null}"#;
    let down: GwDown = serde_json::from_str(raw).unwrap();
    assert!(matches!(down, GwDown::ClientMsg { conn_id: 1, .. }));
}

/// v2-only 帧标记为 requires_v2，v1 兼容帧不标记
#[test]
fn GatewayProto_RequiresV2_4() {
    assert!(GwDown::BrokerExit {
        reason: BrokerExitReason::Quit
    }
    .requires_v2());
    assert!(!GwDown::Shutdown.requires_v2());
    assert!(!GwDown::RelayStatus {
        enabled: false,
        connected: false,
        url: String::new(),
        pair_code: String::new()
    }
    .requires_v2());
}

/// 窗口命令四类动作可往返且为 v2-only；成员 hello 的 pid/windowTitle 与旧版缺省
#[test]
fn GatewayProto_WindowCommandAndPid_5() {
    for action in [
        WindowAction::Close,
        WindowAction::Show,
        WindowAction::OpenRemote,
        WindowAction::OpenUpdate,
    ] {
        let cmd = GwDown::WindowCommand { action };
        let json = serde_json::to_string(&cmd).unwrap();
        let back: GwDown = serde_json::from_str(&json).unwrap();
        assert_eq!(cmd, back);
        assert!(cmd.requires_v2());
    }

    let title = GwUp::WindowTitle {
        title: "project".into(),
    };
    let json = serde_json::to_string(&title).unwrap();
    assert_eq!(serde_json::from_str::<GwUp>(&json).unwrap(), title);

    let state = GwUp::StateChanged {
        section: "providers".into(),
    };
    let json = serde_json::to_string(&state).unwrap();
    assert!(json.contains(r#""type":"state.changed""#));
    assert_eq!(serde_json::from_str::<GwUp>(&json).unwrap(), state);

    let with_pid: GwUp = serde_json::from_str(
        r#"{"type":"member.hello","ver":2,"instanceId":"i","secret":"s","label":"p","pid":4321,"windowTitle":"Proj","sessions":[]}"#,
    )
    .unwrap();
    assert!(matches!(
        with_pid,
        GwUp::MemberHello {
            pid: 4321,
            window_title: Some(ref t),
            ..
        } if t == "Proj"
    ));

    let legacy: GwUp = serde_json::from_str(
        r#"{"type":"member.hello","ver":1,"instanceId":"i","secret":"s","sessions":[]}"#,
    )
    .unwrap();
    assert!(matches!(legacy, GwUp::MemberHello { pid: 0, .. }));
}

/// prepareForUpdate 旧 GUI 无 keepInstanceId 的 unit 形态与新形态都兼容；setAutostart 的 op tag
#[test]
fn GatewayProto_PrepareForUpdateCompat_6() {
    // 旧 GUI 发送的 unit 形态（无 keepInstanceId）
    let old: BrokerAdminRequest = serde_json::from_str(
        r#"{"type":"admin","id":1,"secret":"s","op":{"op":"prepareForUpdate"}}"#,
    )
    .unwrap();
    assert!(matches!(
        old,
        BrokerAdminRequest::Admin {
            op: BrokerOp::PrepareForUpdate {
                keep_instance_id: None
            },
            ..
        }
    ));

    let new: BrokerAdminRequest = serde_json::from_str(
        r#"{"type":"admin","id":2,"secret":"s","op":{"op":"prepareForUpdate","keepInstanceId":"abc"}}"#,
    )
    .unwrap();
    assert!(matches!(
        new,
        BrokerAdminRequest::Admin {
            op: BrokerOp::PrepareForUpdate {
                keep_instance_id: Some(ref id)
            },
            ..
        } if id == "abc"
    ));

    let auto = BrokerAdminRequest::Admin {
        id: 3,
        secret: "s".into(),
        op: BrokerOp::SetAutostart { enabled: true },
    };
    let json = serde_json::to_string(&auto).unwrap();
    assert!(json.contains(r#""op":"setAutostart""#));
    assert_eq!(
        serde_json::from_str::<BrokerAdminRequest>(&json).unwrap(),
        auto
    );
}

/// Provider 代理与 ChatGPT 登录的管理操作：op tag（camelCase）与字段名是 Broker IPC 的线上格式
#[test]
fn GatewayProto_ProviderProxyOps_7() {
    use crate::gateway_proto::{BrokerPayload, ProbeKind};
    let cases: Vec<(&str, BrokerOp)> = vec![
        (
            r#"{"op":"providerProxyActivate","providerId":"p1"}"#,
            BrokerOp::ProviderProxyActivate { provider_id: "p1".into() },
        ),
        (
            r#"{"op":"providerProxyRevoke","providerId":"p1"}"#,
            BrokerOp::ProviderProxyRevoke { provider_id: "p1".into() },
        ),
        (
            r#"{"op":"providerProbe","providerId":"p1","kind":"models"}"#,
            BrokerOp::ProviderProbe { provider_id: "p1".into(), kind: ProbeKind::Models },
        ),
        (
            r#"{"op":"providerProbe","providerId":"p1","kind":"testConnection"}"#,
            BrokerOp::ProviderProbe { provider_id: "p1".into(), kind: ProbeKind::TestConnection },
        ),
        (r#"{"op":"codexOauthStatus"}"#, BrokerOp::CodexOauthStatus),
        (
            r#"{"op":"codexOauthStart","riskVersion":1}"#,
            BrokerOp::CodexOauthStart { risk_version: 1 },
        ),
        (
            r#"{"op":"codexOauthPoll","flowId":"f1"}"#,
            BrokerOp::CodexOauthPoll { flow_id: "f1".into() },
        ),
        (
            r#"{"op":"codexOauthCancel","flowId":"f1"}"#,
            BrokerOp::CodexOauthCancel { flow_id: "f1".into() },
        ),
        (r#"{"op":"codexOauthLogout"}"#, BrokerOp::CodexOauthLogout),
        // ChatGPT 订阅额度：access token 只在 Broker，查询必须在 Broker 里做
        (r#"{"op":"codexOauthUsage"}"#, BrokerOp::CodexOauthUsage),
    ];
    for (wire, op) in cases {
        assert_eq!(serde_json::from_str::<BrokerOp>(wire).unwrap(), op, "decode {wire}");
        assert_eq!(serde_json::to_string(&op).unwrap(), wire, "encode {wire}");
    }
}

/// 额度查询的 Broker 返回：与命令 `query_provider_usage` 同一个结构（行按 kind 区分），
/// 不含任何令牌；能在线上格式与结构体之间往返
#[test]
fn GatewayProto_UsagePayload_11() {
    use crate::gateway_proto::BrokerPayload;
    use crate::provider_usage::{UsageItem, UsageResult};

    let payload = BrokerPayload::Usage {
        result: UsageResult {
            success: true,
            items: vec![
                UsageItem::Percent {
                    label: Some("five_hour".into()),
                    utilization: 23.0,
                    resets_at: Some("2023-11-14T22:13:20+00:00".into()),
                    window_seconds: Some(18000),
                    used_amount: None,
                    total_amount: None,
                    amount_unit: None,
                },
                UsageItem::Amount {
                    label: Some("88API".into()),
                    remaining: Some(1.5),
                    total: None,
                    used: None,
                    unit: Some("CNY".into()),
                },
            ],
            code: None,
            message: None,
        },
    };
    assert_eq!(
        serde_json::to_value(&payload).unwrap(),
        serde_json::json!({
            "kind": "usage",
            "result": {
                "success": true,
                "items": [
                    { "kind": "percent", "label": "five_hour", "utilization": 23.0, "resetsAt": "2023-11-14T22:13:20+00:00", "windowSeconds": 18000 },
                    { "kind": "amount", "label": "88API", "remaining": 1.5, "total": null, "used": null, "unit": "CNY" }
                ]
            }
        })
    );
    let wire = serde_json::to_string(&payload).unwrap();
    assert_eq!(serde_json::from_str::<BrokerPayload>(&wire).unwrap(), payload);
}

/// 管理响应可以带 payload（代理路由 / 模型列表 / 连接测试 / ChatGPT 登录）；
/// 旧 Broker 发的、没有 payload 字段的响应照样能解；没有 payload 时不产出该键
#[test]
fn GatewayProto_AdminPayload_8() {
    use crate::gateway_proto::{BrokerPayload, ProbeKind};

    let route = BrokerAdminResponse::Result {
        id: 7,
        ok: true,
        status: None,
        error: None,
        payload: Some(BrokerPayload::ProviderProxyRoute {
            base_url: "http://127.0.0.1:43123/p/abc".into(),
            local_token: "local-tok".into(),
        }),
    };
    assert_eq!(
        serde_json::to_value(&route).unwrap(),
        serde_json::json!({
            "type": "admin.result",
            "id": 7,
            "ok": true,
            "payload": { "kind": "providerProxyRoute", "baseUrl": "http://127.0.0.1:43123/p/abc", "localToken": "local-tok" }
        })
    );

    let probe = BrokerPayload::TestConnection {
        success: false,
        code: "upstream.http_error".into(),
        detail: Some("HTTP 401".into()),
        latency_ms: Some(12),
    };
    assert_eq!(
        serde_json::to_value(&probe).unwrap(),
        serde_json::json!({ "kind": "testConnection", "success": false, "code": "upstream.http_error", "detail": "HTTP 401", "latencyMs": 12 })
    );
    let _ = ProbeKind::Models;

    let old: BrokerAdminResponse =
        serde_json::from_str(r#"{"type":"admin.result","id":1,"ok":false,"error":"invalid secret"}"#).unwrap();
    assert!(matches!(
        old,
        BrokerAdminResponse::Result { id: 1, ok: false, status: None, error: Some(_), payload: None }
    ));
    let plain = BrokerAdminResponse::Result { id: 2, ok: true, status: None, error: None, payload: None };
    assert!(serde_json::to_string(&plain).unwrap().find("payload").is_none(), "no payload key without a payload");
}

/// 旧版 Broker 收到不认识的 op 时就是这一步解码失败，随后直接断开管理连接（不回响应）——
/// 新版 GUI 把「连接被关闭」解释成「后台服务是旧版，需要重启 CC-Box」，绝不回退成直连非 Anthropic 上游
#[test]
fn GatewayProto_UnknownOpUndecodable_9() {
    let req = serde_json::from_str::<BrokerAdminRequest>(
        r#"{"type":"admin","id":1,"secret":"s","op":{"op":"someFutureOp","x":1}}"#,
    );
    assert!(req.is_err(), "an unknown op must not decode into a no-op");
}
