//! 真实跨进程端到端：本测试进程扮演 GUI（走真实的 `broker_client` / Named Pipe），
//! 另起一个真实的 `cc-box --broker` 进程（独立配置目录、远程关闭，不碰正在运行的 CC-Box）。
//!
//! 默认忽略：需要先构建调试二进制，再单独跑——
//! `cargo build && cargo test --lib tests::provider_proxy_e2e -- --ignored --nocapture --test-threads=1`
//!
//! 覆盖其余测试拼不出来的链路：GUI 进程 → 管理 IPC → Broker 里的代理与路由 → 上游，
//! 以及 Broker 进程被杀后重启（端口不变、旧令牌仍可用；配置变了旧路由明确失效）。

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::gateway_proto::{BrokerOp, BrokerPayload, ProbeKind};

const CHAT_SSE: &str = "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hi from upstream\"},\"finish_reason\":null}]}\n\ndata: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":2,\"total_tokens\":7}}\n\ndata: [DONE]\n\n";

/// 进程级环境变量的临时覆盖，Drop 时还原（panic 也不留痕）
struct EnvOverride(Vec<(&'static str, Option<std::ffi::OsString>)>);

impl EnvOverride {
    fn apply(pairs: &[(&'static str, &Path)]) -> Self {
        Self(
            pairs
                .iter()
                .map(|(key, value)| {
                    let previous = std::env::var_os(key);
                    std::env::set_var(key, value);
                    (*key, previous)
                })
                .collect(),
        )
    }
}

impl Drop for EnvOverride {
    fn drop(&mut self) {
        for (key, previous) in &self.0 {
            match previous {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }
}

struct BrokerChild(std::process::Child);

impl BrokerChild {
    fn spawn(config_dir: &Path, claude_dir: &Path) -> Self {
        let exe = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("debug").join("cc-box.exe");
        assert!(exe.exists(), "build the debug binary first: cargo build ({})", exe.display());
        let mut cmd = crate::platform::new_command(&exe.to_string_lossy());
        cmd.arg("--broker")
            .env("CC_BOX_CONFIG_DIR", config_dir)
            .env("CLAUDE_CONFIG_DIR", claude_dir)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        Self(cmd.spawn().expect("spawn cc-box --broker"))
    }

    /// 等 Broker 的 IPC 入口可连
    async fn wait_ready(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Ok(Some(status)) = self.0.try_wait() {
                panic!("broker exited early: {status}");
            }
            if crate::broker::ownership::read_broker_secret().is_some()
                && crate::broker::ipc::connect_client().await.is_ok()
            {
                return;
            }
            assert!(Instant::now() < deadline, "broker did not become ready");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// 模拟 Broker 崩溃：直接杀掉（不写退出标记，下次仍会自动拉起）
    fn kill(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for BrokerChild {
    fn drop(&mut self) {
        self.kill();
    }
}

async fn spawn_upstream() -> (String, std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>) {
    use axum::{body::Bytes, extract::State, http::{HeaderMap, Method, Uri}, routing::post, Router};
    #[derive(Clone, Default)]
    struct Seen(std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>);
    let seen = Seen::default();
    let router = Router::new()
        .route(
            "/v1/chat/completions",
            post(|State(seen): State<Seen>, headers: HeaderMap, body: Bytes| async move {
                let authorization = headers.get("authorization").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
                let model = serde_json::from_slice::<Value>(&body).ok().and_then(|v| v["model"].as_str().map(str::to_string)).unwrap_or_default();
                seen.0.lock().unwrap().push((authorization, model));
                ([( "content-type", "text/event-stream")], CHAT_SSE)
            }),
        )
        .route(
            "/v1/models",
            axum::routing::get(|| async { ([( "content-type", "application/json")], json!({ "data": [ { "id": "gpt-4o" }, { "id": "gpt-4o-mini" } ] }).to_string()) }),
        )
        .fallback(|| async { (axum::http::StatusCode::NOT_FOUND, "") })
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (format!("http://127.0.0.1:{port}"), seen.0)
}

fn write_providers(config_dir: &Path, upstream: &str, api_key: &str) {
    let config = json!({
        "schemaVersion": 2,
        "providers": [ {
            "id": "p1",
            "name": "E2E OpenAI",
            "settingsConfig": { "env": {
                "ANTHROPIC_BASE_URL": upstream,
                "ANTHROPIC_AUTH_TOKEN": api_key,
                "ANTHROPIC_MODEL": "gpt-4o"
            } },
            "meta": { "apiFormat": "openai_chat" },
            "inFailoverQueue": false
        } ],
        "commonConfig": { "enabled": false, "settings": {} },
        "activeProviderId": null
    });
    std::fs::write(config_dir.join("providers.json"), config.to_string()).unwrap();
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(20)).build().unwrap()
}

async fn post_through_proxy(base_url: &str, token: &str) -> (u16, String) {
    let response = http_client()
        .post(format!("{base_url}/v1/messages"))
        .header("x-api-key", token)
        .json(&json!({ "model": "gpt-4o", "max_tokens": 64, "stream": true, "messages": [ { "role": "user", "content": "Hello" } ] }))
        .send()
        .await
        .expect("proxy reachable");
    let status = response.status().as_u16();
    (status, response.text().await.unwrap())
}

#[tokio::test]
#[ignore = "需要先构建调试二进制（cargo build）；会启动真实的 cc-box --broker 进程，必须单独跑"]
async fn ProviderProxyE2E_RealBroker_001() {
    let tmp = tempfile::tempdir().unwrap();
    let config_dir = tmp.path().join("cc-box");
    let claude_dir = tmp.path().join("claude");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&claude_dir).unwrap();
    let _env = EnvOverride::apply(&[
        ("CC_BOX_CONFIG_DIR", config_dir.as_path()),
        ("CLAUDE_CONFIG_DIR", claude_dir.as_path()),
    ]);

    let (upstream, seen) = spawn_upstream().await;
    write_providers(&config_dir, &upstream, "sk-upstream-E2E");

    let mut broker = BrokerChild::spawn(&config_dir, &claude_dir);
    broker.wait_ready().await;

    // GUI 侧激活：真实 broker_client → Named Pipe → Broker 建快照与路由 → 回投影
    let applied = crate::providers::activate_provider("p1").await.expect("activate through the broker");
    assert!(!applied.paths.is_empty());

    let settings: Value = serde_json::from_str(&std::fs::read_to_string(claude_dir.join("settings.json")).unwrap()).unwrap();
    let base_url = settings["env"]["ANTHROPIC_BASE_URL"].as_str().unwrap().to_string();
    let token = settings["env"]["ANTHROPIC_AUTH_TOKEN"].as_str().unwrap().to_string();
    assert!(base_url.starts_with("http://127.0.0.1:") && base_url.contains("/p/"), "{base_url}");
    assert_eq!(token.len(), 64);
    let raw_settings = settings.to_string();
    assert!(!raw_settings.contains("sk-upstream-E2E"), "the real upstream key never reaches settings.json");
    assert!(settings["env"].get("ANTHROPIC_API_KEY").is_none());
    // providers.json 没被改写上游值
    let stored = std::fs::read_to_string(config_dir.join("providers.json")).unwrap();
    assert!(stored.contains("sk-upstream-E2E") && stored.contains(upstream.trim_start_matches("http://")));

    // Claude Code 的请求经代理到上游，回到 Anthropic 事件流
    let (status, text) = post_through_proxy(&base_url, &token).await;
    assert_eq!(status, 200, "{text}");
    for event in ["message_start", "content_block_delta", "content_block_stop", "message_stop"] {
        assert!(text.contains(&format!("event: {event}")), "missing {event}: {text}");
    }
    assert!(text.contains("Hi from upstream"));
    assert_eq!(seen.lock().unwrap().last().unwrap().0, "Bearer sk-upstream-E2E");

    // 令牌不对 → 401，不打到上游
    let hits_before = seen.lock().unwrap().len();
    let (status, _) = post_through_proxy(&base_url, "wrong-token").await;
    assert_eq!(status, 401);
    assert_eq!(seen.lock().unwrap().len(), hits_before);

    // 探测经 Broker：模型列表与测连接
    let models = crate::providers::fetch_provider_models("p1").await.unwrap();
    assert_eq!(models, vec!["gpt-4o", "gpt-4o-mini"]);
    let test = crate::providers::test_provider_connection("p1").await.unwrap();
    assert!(test.success, "{test:?}");
    assert_eq!(test.code.as_deref(), Some("ok"));
    // ChatGPT 登录状态（Broker 里没有登录）
    let payload = crate::provider_proxy::runtime::request_codex(BrokerOp::CodexOauthStatus).await.unwrap();
    assert!(matches!(payload, BrokerPayload::CodexOauth { ref status, .. } if !status.logged_in));

    // Broker 崩溃后重启：端口不变，旧终端里的地址与令牌照常可用
    broker.kill();
    let mut broker = BrokerChild::spawn(&config_dir, &claude_dir);
    broker.wait_ready().await;
    let (status, text) = post_through_proxy(&base_url, &token).await;
    assert_eq!(status, 200, "route survives a broker restart: {text}");
    assert!(text.contains("message_stop"));

    // 重新激活产生新路由；旧路由仍可用（保留最近 3 个版本）
    crate::providers::activate_provider("p1").await.unwrap();
    let (status, _) = post_through_proxy(&base_url, &token).await;
    assert_eq!(status, 200, "the previous activation keeps working for old terminals");

    // Broker 没运行时 Provider 被改了 Key：旧路由明确失效，不悄悄切到新 Key
    broker.kill();
    write_providers(&config_dir, &upstream, "sk-upstream-ROTATED");
    let mut broker = BrokerChild::spawn(&config_dir, &claude_dir);
    broker.wait_ready().await;
    let hits_before = seen.lock().unwrap().len();
    let (status, text) = post_through_proxy(&base_url, &token).await;
    assert_eq!(status, 400, "{text}");
    assert!(text.contains("provider.route_stale"), "{text}");
    assert_eq!(seen.lock().unwrap().len(), hits_before, "a stale route never reaches the upstream");

    // 重新激活后恢复，并且用的是新 Key
    crate::providers::activate_provider("p1").await.unwrap();
    let settings: Value = serde_json::from_str(&std::fs::read_to_string(claude_dir.join("settings.json")).unwrap()).unwrap();
    let new_base = settings["env"]["ANTHROPIC_BASE_URL"].as_str().unwrap().to_string();
    let new_token = settings["env"]["ANTHROPIC_AUTH_TOKEN"].as_str().unwrap().to_string();
    let (status, text) = post_through_proxy(&new_base, &new_token).await;
    assert_eq!(status, 200, "{text}");
    assert_eq!(seen.lock().unwrap().last().unwrap().0, "Bearer sk-upstream-ROTATED");

    broker.kill();
}
