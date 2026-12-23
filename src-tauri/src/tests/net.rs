//! 出站网关 `crate::net`：选路顺序、记录落盘、系统代理客户端重建、重定向、不重发、同步 / 异步两个入口。
//! 选路规则的正本在 `src-tauri/src/net.rs` 的模块注释里

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::net::{plan_routes, route_order, test_support::known_route, Gateway, ProxyClientPool, Route, RouteMemory};

/// 起一个什么路径都接、一律回 200 `ok` 的 mock 上游，返回它收到的请求数
async fn spawn_upstream() -> (u16, Arc<AtomicUsize>) {
    spawn_upstream_on("127.0.0.1:0").await
}

async fn spawn_upstream_on(bind: &str) -> (u16, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    let router = axum::Router::new().fallback(move || {
        let counter = Arc::clone(&counter);
        async move {
            counter.fetch_add(1, Ordering::SeqCst);
            "ok"
        }
    });
    let listener = tokio::net::TcpListener::bind(bind).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (port, hits)
}

/// 收下连接、读走请求、然后一直不回的上游：相当于「请求已经发出去、对端不回」。返回端口与收到的连接数
async fn spawn_hanging_upstream() -> (u16, Arc<AtomicUsize>) {
    use tokio::io::AsyncReadExt;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let accepted = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&accepted);
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else { break };
            counter.fetch_add(1, Ordering::SeqCst);
            tokio::spawn(async move {
                let mut buffer = [0u8; 2048];
                let _ = stream.read(&mut buffer).await;
                std::future::pending::<()>().await;
            });
        }
    });
    (port, accepted)
}

// 没记过的先直连；记过就先走记住的那条，另一条留作回退
#[test]
fn Net_Route_Order_001() {
    assert_eq!(route_order(None), [Route::Direct, Route::Proxy]);
    assert_eq!(route_order(Some(Route::Direct)), [Route::Direct, Route::Proxy]);
    assert_eq!(route_order(Some(Route::Proxy)), [Route::Proxy, Route::Direct]);
    assert_eq!(plan_routes(None, "open.bigmodel.cn"), vec![Route::Direct, Route::Proxy]);
    assert_eq!(plan_routes(Some(Route::Proxy), "open.bigmodel.cn"), vec![Route::Proxy, Route::Direct]);
}

// 记下来的路要跨重启保留：落盘后重新加载能读回；没给落盘位置时只在内存里
#[test]
fn Net_Route_Persist_002() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    let mut memory = RouteMemory::load(Some(path.clone()));
    assert_eq!(memory.get("open.bigmodel.cn"), None);
    memory.remember("open.bigmodel.cn", Route::Direct);
    memory.remember("chatgpt.com", Route::Proxy);

    let reloaded = RouteMemory::load(Some(path));
    assert_eq!(reloaded.get("open.bigmodel.cn"), Some(Route::Direct));
    assert_eq!(reloaded.get("chatgpt.com"), Some(Route::Proxy));
    assert_eq!(reloaded.get("api.openai.com"), None);

    let mut volatile = RouteMemory::load(None);
    volatile.remember("api.deepseek.com", Route::Direct);
    assert_eq!(volatile.get("api.deepseek.com"), Some(Route::Direct));
}

// 落盘文件坏了不能让网关起不来：当成没有记录
#[test]
fn Net_Route_CorruptFile_003() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    std::fs::write(&path, "{ not json").unwrap();
    assert_eq!(RouteMemory::load(Some(path)).get("chatgpt.com"), None);
    assert_eq!(plan_routes(None, "open.bigmodel.cn"), vec![Route::Direct, Route::Proxy]);
}

// 私网 / loopback 地址永远直连，不进选路记录
#[tokio::test]
async fn Net_Gateway_PrivateAlwaysDirect_004() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    let (port, _) = spawn_upstream().await;
    let gateway = Gateway::new(Some(path.clone()));
    let url = format!("http://127.0.0.1:{port}/v1/chat/completions");
    let response = gateway.send(&url, |client| client.get(&url)).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert!(!path.exists(), "a loopback upstream is never written to the route file");
}

// 必须走代理的主机（ChatGPT 后端、OpenAI、Gemini）没记过时只走代理：
// 不用先等直连超时；记过则仍以记录为准；其他主机没记过仍先直连
#[test]
fn Net_Route_AlwaysProxy_005() {
    assert_eq!(plan_routes(None, "chatgpt.com"), vec![Route::Proxy]);
    assert_eq!(plan_routes(None, "CHATGPT.COM"), vec![Route::Proxy]);
    assert_eq!(plan_routes(None, "auth.openai.com"), vec![Route::Proxy]);
    assert_eq!(plan_routes(None, "api.openai.com"), vec![Route::Proxy]);
    assert_eq!(plan_routes(None, "generativelanguage.googleapis.com"), vec![Route::Proxy]);
    assert_eq!(plan_routes(Some(Route::Direct), "chatgpt.com"), vec![Route::Direct, Route::Proxy]);
    assert_eq!(plan_routes(Some(Route::Proxy), "chatgpt.com"), vec![Route::Proxy, Route::Direct]);
    assert_eq!(plan_routes(None, "open.bigmodel.cn"), vec![Route::Direct, Route::Proxy]);
    assert_eq!(plan_routes(None, "cc-box.oss-cn-beijing.aliyuncs.com"), vec![Route::Direct, Route::Proxy]);
}

// 系统代理客户端只在构建时读一次设置：重建会重新调用构建办法；节流窗口内不重复重建
#[test]
fn Net_ProxyPoolRebuild_006() {
    let builds = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&builds);
    let mut pool = ProxyClientPool::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
        reqwest::Client::new()
    });
    assert_eq!(builds.load(Ordering::SeqCst), 1, "constructing the pool builds the client once");
    assert!(pool.rebuild(), "the first rebuild goes through");
    assert_eq!(builds.load(Ordering::SeqCst), 2);
    assert!(!pool.rebuild(), "a second rebuild inside the throttle window is skipped");
    assert_eq!(builds.load(Ordering::SeqCst), 2);
}

// 经系统代理那条路连不上（开关系统代理、代理换端口后旧客户端指向旧端口）：
// 重建一次系统代理客户端再试，成功了就走得通，不用重启 CC-Box。
// 历史 bug：系统代理关掉后 CC-Box 仍连旧代理端口，国内接口拉模型一律 connection failed，重启才好
#[tokio::test]
async fn Net_Gateway_RebuildProxyClientAndRetry_007() {
    // 一个已经关掉的本地端口：往它发的连接立刻被拒，相当于「代理软件换了端口」
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = closed.local_addr().unwrap().port();
    drop(closed);
    // 真正的上游；重建后的「代理」客户端把主机名解析到它
    let (live_port, hits) = spawn_upstream().await;

    let dir = tempfile::tempdir().unwrap();
    let routes_path = dir.path().join("routes.json");
    // 这台主机之前一直经代理可用：先走代理
    std::fs::write(&routes_path, br#"{"upstream.example":"proxy"}"#).unwrap();

    let builds = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&builds);
    let gateway = Gateway::with_proxy_factory(Some(routes_path), move || {
        let first = counter.fetch_add(1, Ordering::SeqCst) == 0;
        if first {
            reqwest::Client::builder()
                .proxy(reqwest::Proxy::all(format!("http://127.0.0.1:{dead_port}")).unwrap())
                .build()
                .unwrap()
        } else {
            reqwest::Client::builder()
                .no_proxy()
                .resolve("upstream.example", format!("127.0.0.1:{live_port}").parse().unwrap())
                .build()
                .unwrap()
        }
    });

    // 主机名不是私网地址，所以会进选路
    let url = format!("http://upstream.example:{live_port}/v1/chat/completions");
    let response = gateway.send(&url, |client| client.get(&url)).await.expect("the rebuilt proxy client reaches the upstream");
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "the request is delivered exactly once");
    assert_eq!(builds.load(Ordering::SeqCst), 2, "the proxy client was rebuilt exactly once");
    assert_eq!(known_route(&gateway, "upstream.example"), Some(Route::Proxy));
}

// 一条路连不上就换另一条，走得通的记下来：
// 这台主机之前一直直连可用，现在直连连不上（域名解析不到），换系统代理那条路发成功
#[tokio::test]
async fn Net_Gateway_FallbackToOtherRoute_008() {
    let (live_port, hits) = spawn_upstream().await;
    let dir = tempfile::tempdir().unwrap();
    let routes_path = dir.path().join("routes.json");
    std::fs::write(&routes_path, br#"{"upstream.example":"direct"}"#).unwrap();

    // 「系统代理」客户端：不经代理、把主机名解析到 mock 上游
    let gateway = Gateway::with_proxy_factory(Some(routes_path.clone()), move || {
        reqwest::Client::builder()
            .no_proxy()
            .resolve("upstream.example", format!("127.0.0.1:{live_port}").parse().unwrap())
            .build()
            .unwrap()
    });

    let url = format!("http://upstream.example:{live_port}/v1/models");
    let response = gateway.send(&url, |client| client.get(&url)).await.expect("the other route reaches the upstream");
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "the request is delivered exactly once");
    assert_eq!(known_route(&gateway, "upstream.example"), Some(Route::Proxy));
    let saved: std::collections::HashMap<String, Route> =
        serde_json::from_slice(&std::fs::read(routes_path).unwrap()).unwrap();
    assert_eq!(saved.get("upstream.example"), Some(&Route::Proxy), "the working route is written to disk");
}

// 同步入口（依赖安装、市场列表用）：loopback 上游同样直连送达、不进选路记录
#[test]
fn Net_Gateway_SendBlocking_009() {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buffer = [0u8; 4096];
        let _ = stream.read(&mut buffer);
        let body = "ok";
        let _ = stream.write_all(
            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes(),
        );
    });

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    let gateway = Gateway::new(Some(path.clone()));
    let url = format!("http://127.0.0.1:{port}/deps/git/latest.json");
    let response = gateway.send_blocking(&url, |client| client.get(&url)).unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(response.text().unwrap(), "ok");
    assert!(!path.exists(), "a loopback upstream is never written to the route file");
}

// 全局网关只有一份：各调用方（provider 代理、刷新令牌、MCP、市场列表、依赖安装）共用它的选路记录
#[tokio::test]
async fn Net_Gateway_GlobalIsSingleton_010() {
    let (port, hits) = spawn_upstream().await;
    let first = crate::net::global();
    let second = crate::net::global();
    assert!(Arc::ptr_eq(&first, &second), "Gateway::global() must hand out the same gateway");
    let url = format!("http://127.0.0.1:{port}/v1/models");
    let response = first.send(&url, |client| client.get(&url)).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

// 请求已经发出去才失败（对端收下连接后不回，等过了调用方的超时）：原样返回，不换另一条路重发。
// 重发会让对话请求重复计费；「连不上」只认建连阶段的失败。
// 不依赖真实 DNS：让「系统代理」那条路连到不回包的服务器，路由记录也让它先走代理
#[tokio::test]
async fn Net_Gateway_NoResendAfterRequestSent_011() {
    let (hang_port, accepted) = spawn_hanging_upstream().await;
    let dir = tempfile::tempdir().unwrap();
    let routes_path = dir.path().join("routes.json");
    std::fs::write(&routes_path, br#"{"upstream.example":"proxy"}"#).unwrap();
    let gateway = Gateway::with_proxy_factory(Some(routes_path), move || {
        reqwest::Client::builder()
            .no_proxy()
            .resolve("upstream.example", format!("127.0.0.1:{hang_port}").parse().unwrap())
            .build()
            .unwrap()
    });

    let url = format!("http://upstream.example:{hang_port}/v1/messages");
    let error = gateway
        .send(&url, |client| client.post(&url).timeout(Duration::from_millis(800)).body("{}"))
        .await
        .expect_err("the upstream never answers");
    assert!(error.is_timeout(), "the caller sees its own timeout, got: {error}");
    // 换路或重建再试都会再连一次这个服务器
    assert_eq!(accepted.load(Ordering::SeqCst), 1, "the request was sent exactly once");
    assert_eq!(known_route(&gateway, "upstream.example"), Some(Route::Proxy), "a delivered-but-unanswered request changes nothing");
}

// IPv6 回环地址是私网：直连、不进选路记录（url 库对 IPv6 字面量给出带方括号的主机名，不去括号会被当成公网主机）
#[tokio::test]
async fn Net_Gateway_Ipv6LoopbackIsPrivate_012() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    let (port, hits) = spawn_upstream_on("[::1]:0").await;
    let gateway = Gateway::new(Some(path.clone()));
    let url = format!("http://[::1]:{port}/v1/models");
    let response = gateway.send(&url, |client| client.get(&url)).await.expect("IPv6 loopback is reached directly");
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    assert!(!path.exists(), "an IPv6 loopback upstream is never written to the route file");
}

// 重定向：对话转发用的 `send` 不跟随（带着凭据的请求不能被发到别处）；
// 市场 / MCP 用的 `send_following` 与同步入口跟随（GitHub raw 这类地址靠 302 给出真文件）
#[tokio::test]
async fn Net_Gateway_Redirects_013() {
    use axum::http::StatusCode;
    use axum::routing::get;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let router = axum::Router::new()
        .route(
            "/start",
            get(move || async move { (StatusCode::FOUND, [("location", format!("http://127.0.0.1:{port}/final"))]) }),
        )
        .route("/final", get(|| async { "ok" }));
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });

    let gateway = Gateway::new(None);
    let start = format!("http://127.0.0.1:{port}/start");

    let strict = gateway.send(&start, |client| client.get(&start)).await.unwrap();
    assert_eq!(strict.status().as_u16(), 302, "send() hands the redirect back to the caller");

    let following = gateway.send_following(&start, |client| client.get(&start)).await.unwrap();
    assert_eq!(following.status().as_u16(), 200);
    assert_eq!(following.text().await.unwrap(), "ok", "send_following() follows the redirect");
}

// 同步入口（市场、依赖安装）也跟随重定向
#[test]
fn Net_Gateway_SendBlockingFollowsRedirects_015() {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for _ in 0..2 {
            let Ok((mut stream, _)) = listener.accept() else { break };
            let mut buffer = [0u8; 4096];
            let _ = stream.read(&mut buffer);
            let request = String::from_utf8_lossy(&buffer);
            let response = if request.starts_with("GET /start ") {
                format!("HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{port}/final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            } else {
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_string()
            };
            let _ = stream.write_all(response.as_bytes());
        }
    });

    let gateway = Gateway::new(None);
    let start = format!("http://127.0.0.1:{port}/start");
    let response = gateway.send_blocking(&start, |client| client.get(&start)).unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(response.text().unwrap(), "ok", "the blocking entry follows redirects");
}

// 升级不丢掉已经学到的选路：统一网关之前记录落在另一个文件名下，格式相同，加载时改名沿用
#[test]
fn Net_Route_LegacyFileIsKept_014() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("net_routes.json");
    let legacy = dir.path().join("provider_proxy_routes.json");
    std::fs::write(&legacy, br#"{"api.anthropic.com":"proxy"}"#).unwrap();

    let gateway = Gateway::new(Some(path.clone()));
    assert_eq!(known_route(&gateway, "api.anthropic.com"), Some(Route::Proxy), "routes learned before the rename are kept");
    assert!(path.exists(), "the record now lives under the new file name");
    assert!(!legacy.exists(), "the old file is renamed, not left behind");
}

// ---------- 「经系统代理」的客户端必须真的经系统代理 ----------

/// 起一个最小 HTTP 代理桩：收到 `CONNECT host:port` 就记一次命中并断开。
/// 「经代理」的客户端会让计数 +1 并拿到建连类错误；「直连」的客户端对假域名解析不到，碰不到它
async fn spawn_connect_counter() -> (u16, Arc<AtomicUsize>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else { break };
            let counter = Arc::clone(&counter);
            tokio::spawn(async move {
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf).await;
                counter.fetch_add(1, Ordering::SeqCst);
                let _ = stream.shutdown().await;
            });
        }
    });
    (port, hits)
}

/// 「系统代理开关」桩：`address` 是当前代理地址（`None` = 关着），测试中途可以改——模拟用户打开代理。
/// 每读一次计数 +1，用来断言「重建时重读」而不是读进程级缓存
#[derive(Clone, Default)]
struct ProxySwitch {
    reads: Arc<AtomicUsize>,
    address: Arc<std::sync::Mutex<Option<String>>>,
}

impl ProxySwitch {
    fn new() -> Self {
        Self::default()
    }
    fn reader(&self) -> impl Fn() -> Option<String> + Send + Sync + 'static {
        let reads = Arc::clone(&self.reads);
        let address = Arc::clone(&self.address);
        move || {
            reads.fetch_add(1, Ordering::SeqCst);
            address.lock().unwrap().clone()
        }
    }
    fn turn_on(&self, address: impl Into<String>) {
        *self.address.lock().unwrap() = Some(address.into());
    }
    fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

// 历史 bug（2026-12，ChatGPT 登录「已收到授权」却登录不上）：Broker 启动时系统代理是关的，
// 之后用户打开代理再登录——授权码换 token 仍直连超时。根因：reqwest 把系统代理读进进程级
// `Lazy` 静态量（`proxy.rs` 的 `SYS_PROXIES`），重建客户端拿到的还是启动时那份「没有代理」。
// 「经系统代理」的客户端必须由我们自己读设置：读到地址就显式 `.proxy()`，读不到才 `.no_proxy()`。
// 场景：启动时读不到代理；用户打开代理后的第一次请求，网关自己重建并重试，重试那一次必须经过代理
#[tokio::test]
async fn Net_ProxyClient_FollowsSystemProxyAfterItTurnsOn_013() {
    let (proxy_port, hits) = spawn_connect_counter().await;
    let switch = ProxySwitch::new();
    // Broker 启动：系统代理关着
    let gateway = Gateway::with_proxy_reader(None, switch.reader());

    // 用户打开代理，然后登录
    switch.turn_on(format!("http://127.0.0.1:{proxy_port}"));
    let url = "https://auth.openai.com/oauth/token";
    gateway.send(url, |client| client.post(url)).await.unwrap_err();
    assert_eq!(hits.load(Ordering::SeqCst), 1, "after the proxy turns on, the retry after the rebuild goes through it");
    assert!(switch.reads() >= 2, "the proxy address is read again on rebuild, not cached for the process (reads={})", switch.reads());
}

// 跟随重定向那一组（市场、MCP）走同一个构建办法：系统代理开了之后重建，同样真的经过代理
#[tokio::test]
async fn Net_ProxyClient_FollowingGroupFollowsSystemProxy_014() {
    let (proxy_port, hits) = spawn_connect_counter().await;
    let switch = ProxySwitch::new();
    let gateway = Gateway::with_proxy_reader(None, switch.reader());

    // 代理关着时先发一次：这一组的客户端在这里建立，读到的是「没有代理」
    let url = "https://api.openai.com/v1/models";
    gateway.send_following(url, |client| client.get(url)).await.unwrap_err();
    assert_eq!(hits.load(Ordering::SeqCst), 0, "with the proxy off nothing reaches the proxy stub");
    let reads_before = switch.reads();

    switch.turn_on(format!("http://127.0.0.1:{proxy_port}"));
    gateway.send_following(url, |client| client.get(url)).await.unwrap_err();
    assert_eq!(hits.load(Ordering::SeqCst), 1, "the rebuilt following client goes through the proxy");
    assert!(switch.reads() > reads_before, "the following group re-reads the setting on rebuild");
}

// 系统代理设置（Windows 注册表三个值）→ https 代理地址
#[test]
fn Net_ParseWindowsProxyServer_015() {
    use crate::platform::parse_windows_proxy_server as parse;
    // 没开 / 开了 PAC（地址不固定）/ 没填地址：都没有可用代理
    assert_eq!(parse(false, false, Some("127.0.0.1:7890")), None);
    assert_eq!(parse(true, true, Some("127.0.0.1:7890")), None, "PAC wins over a manual proxy");
    assert_eq!(parse(true, false, Some("  ")), None);
    assert_eq!(parse(true, false, None), None);
    // 所有协议同一个代理
    assert_eq!(parse(true, false, Some("127.0.0.1:33210")).as_deref(), Some("http://127.0.0.1:33210"));
    // 按协议分开写：https 优先，没有 https 用 http；`socks=` 不当成 http 代理
    assert_eq!(parse(true, false, Some("http=10.0.0.1:80;https=10.0.0.2:443")).as_deref(), Some("http://10.0.0.2:443"));
    assert_eq!(parse(true, false, Some("http=10.0.0.1:80;socks=10.0.0.3:1080")).as_deref(), Some("http://10.0.0.1:80"));
    assert_eq!(parse(true, false, Some("ftp=10.0.0.9:21")).as_deref(), None);
    // 已带协议前缀的原样保留
    assert_eq!(parse(true, false, Some("https=socks5://10.0.0.2:1080")).as_deref(), Some("socks5://10.0.0.2:1080"));
}

// mac `scutil --proxy` 输出 → https 代理地址。样例是 mac 测试机（Clash Verge）的**原样输出**：
// 端口的键名是 `HTTPSPort`（不是 `HTTPSProxyPort`——曾凭印象写错，解析出没有端口的地址，
// 连到 80 端口被拒，ChatGPT 登录一直停在「正在连接」）
#[test]
fn Net_ParseScutilProxy_016() {
    use crate::platform::parse_scutil_proxy as parse;
    let real = "<dictionary> {\n  ExceptionsList : <array> {\n    0 : 127.0.0.1\n    1 : 192.168.0.0/16\n    2 : localhost\n    3 : *.local\n    4 : <local>\n  }\n  HTTPEnable : 1\n  HTTPPort : 33210\n  HTTPProxy : 127.0.0.1\n  HTTPSEnable : 1\n  HTTPSPort : 33210\n  HTTPSProxy : 127.0.0.1\n  ProxyAutoConfigEnable : 0\n  SOCKSEnable : 1\n  SOCKSPort : 33210\n  SOCKSProxy : 127.0.0.1\n}";
    assert_eq!(parse(real).as_deref(), Some("http://127.0.0.1:33210"));
    // 没开 https 代理 / 没有输出 / 只开了 http
    assert_eq!(parse("<dictionary> {\n  HTTPSEnable : 0\n  HTTPSProxy : 127.0.0.1\n  HTTPSPort : 7890\n}"), None);
    assert_eq!(parse(""), None);
    assert_eq!(parse("<dictionary> {\n  HTTPEnable : 1\n  HTTPProxy : 127.0.0.1\n  HTTPPort : 7890\n}"), None);
    // 有主机没有端口：拼不出可用地址，宁可不走代理（不是连到 80）
    assert_eq!(parse("<dictionary> {\n  HTTPSEnable : 1\n  HTTPSProxy : 127.0.0.1\n}"), None);
}
