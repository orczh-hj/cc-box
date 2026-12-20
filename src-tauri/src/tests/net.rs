//! 出站网关 `crate::net`：选路顺序、记录落盘、系统代理客户端重建、同步 / 异步两个入口。
//! 选路规则的正本在 `src-tauri/src/net.rs` 的模块注释里

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::net::{plan_routes, route_order, test_support::known_route, Gateway, ProxyClientPool, Route, RouteMemory};

/// 起一个什么路径都接、一律回 200 `ok` 的 mock 上游，返回它收到的请求数
async fn spawn_upstream() -> (u16, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    let router = axum::Router::new().fallback(move || {
        let counter = Arc::clone(&counter);
        async move {
            counter.fetch_add(1, Ordering::SeqCst);
            "ok"
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (port, hits)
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
    let gateway = Gateway::new(Some(path.clone()), None);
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
    let gateway = Gateway::new(
        Some(routes_path),
        Some(Arc::new(move || {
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
        })),
    );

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
    let gateway = Gateway::new(
        Some(routes_path.clone()),
        Some(Arc::new(move || {
            reqwest::Client::builder()
                .no_proxy()
                .resolve("upstream.example", format!("127.0.0.1:{live_port}").parse().unwrap())
                .build()
                .unwrap()
        })),
    );

    let url = format!("http://upstream.example:{live_port}/v1/models");
    let response = gateway.send(&url, |client| client.get(&url)).await.expect("the other route reaches the upstream");
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "the request is delivered exactly once");
    assert_eq!(known_route(&gateway, "upstream.example"), Some(Route::Proxy));
    let saved: std::collections::HashMap<String, Route> = serde_json::from_slice(&std::fs::read(routes_path).unwrap()).unwrap();
    assert_eq!(saved.get("upstream.example"), Some(&Route::Proxy), "the working route is written to disk");
}

// 同步入口（依赖安装、市场列表用）：loopback 上游同样直连送达、不进选路记录
#[test]
fn Net_Gateway_SendBlocking_009() {
    use std::io::Write;

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buffer = [0u8; 4096];
        let _ = std::io::Read::read(&mut stream, &mut buffer);
        let body = "ok";
        let _ = stream.write_all(
            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes(),
        );
    });

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routes.json");
    let gateway = Gateway::new(Some(path.clone()), None);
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
