//! 对外 HTTP 的唯一出口：项目里所有发往非本机地址的请求都从这里走。
//!
//! 要解决的是同一类问题的三个面（历史上在不同模块各犯过一次）：
//! - 开着系统代理的国内机器，代理常把国内端点（智谱、阿里云 OSS 等）路由到坏节点，直连才通；
//! - 被墙的端点（ChatGPT、OpenAI、Gemini）直连不通，必须走代理；
//! - 系统代理设置只在客户端构建时读一次（reqwest 的行为），运行中开关代理、代理换端口后不感知。
//!
//! 规则只有一套：
//! - loopback / 私网地址直连；
//! - 其余按主机记住上次走得通的路（落到配置目录的 `net_routes.json`，跨重启保留）；
//! - 没记过的先直连，连不上换系统代理；「必须走代理」清单里的主机先走代理；
//! - 经代理连不上就重读系统代理、重建客户端再试一次（2 秒节流）。
//! 「连不上」只认建连被拒与超时：请求已经发出去才失败的错误原样返回，不重发。
//!
//! 调用方只管地址、请求头、超时，发送一律经 [`Gateway::send`]（异步）或 [`Gateway::send_blocking`]。
//! 选路变化、回退、重建都记一条 `[net]` 日志。
//!
//! 不经网关的对外连接（各有原因，改动时一并核对）：自动更新（插件内部实现）、
//! 中继的 WebSocket（直连可达，且不是 HTTP）、`git clone`（子进程，走 git 自己的配置）。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// 一条路走不通时换另一条；经系统代理那条不通时，重建客户端后只用它再试（直连的结果不会因此改变）
const DIRECT_CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
/// 经系统代理那条路的建连上限。系统代理没生效时（客户端是按当时的设置建的）会卡到这个上限才触发重建，
/// 所以不宜太长；代理本机建连很快，10 秒足够
const PROXY_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// 两次重建之间至少隔这么久：同时失败的一批请求只触发一次重建
const REBUILD_INTERVAL: Duration = Duration::from_secs(2);
/// 选路记录的文件名（在配置目录下）
pub const ROUTES_FILE: &str = "net_routes.json";

/// 国内直连不通、必须走代理的主机：没记过时只走代理，不用先等直连超时。
/// 系统代理没配时这条「代理」路本身就是直连，照样能通（TUN 模式、海外网络）
const ALWAYS_PROXY_HOSTS: [&str; 4] = [
    "chatgpt.com",
    "auth.openai.com",
    "api.openai.com",
    "generativelanguage.googleapis.com",
];

/// 一个上游主机走哪条路出去
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Route {
    /// 不经任何代理直连
    Direct,
    /// 经系统代理（系统设置或 `HTTPS_PROXY` 一类环境变量）
    Proxy,
}

fn is_always_proxy(host: &str) -> bool {
    ALWAYS_PROXY_HOSTS.iter().any(|known| host.eq_ignore_ascii_case(known))
}

fn is_private_host(host: &str) -> bool {
    if host.is_empty() || host.eq_ignore_ascii_case("localhost") || host.ends_with(".localhost") || host.ends_with(".local") {
        return true;
    }
    host.parse::<std::net::IpAddr>().is_ok_and(|ip| match ip {
        std::net::IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified(),
        std::net::IpAddr::V6(v6) => {
            v6.is_loopback() || v6.is_unspecified() || v6.is_unicast_link_local() || (v6.segments()[0] & 0xfe00) == 0xfc00
        }
    })
}

/// 一条路走不通后换另一条
pub(crate) fn route_order(known: Option<Route>) -> [Route; 2] {
    match known {
        Some(Route::Proxy) => [Route::Proxy, Route::Direct],
        Some(Route::Direct) | None => [Route::Direct, Route::Proxy],
    }
}

/// 一个公网主机的尝试顺序：先走上次走得通的那条、另一条留作回退；没记过的先直连，
/// 必须走代理的主机没记过时只走代理
pub(crate) fn plan_routes(known: Option<Route>, host: &str) -> Vec<Route> {
    match known {
        Some(route) => route_order(Some(route)).to_vec(),
        None if is_always_proxy(host) => vec![Route::Proxy],
        None => route_order(None).to_vec(),
    }
}

/// 每个主机上次走得通的路，落在配置目录里跨重启保留。
/// GUI 进程和 Broker 进程各有一份内存表、写同一个文件，互相覆盖只会丢掉记录（多探测一次），不影响正确性
#[derive(Debug, Default)]
pub(crate) struct RouteMemory {
    known: HashMap<String, Route>,
    path: Option<PathBuf>,
}

impl RouteMemory {
    pub(crate) fn load(path: Option<PathBuf>) -> Self {
        let known = path
            .as_ref()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<HashMap<String, Route>>(&bytes).ok())
            .unwrap_or_default();
        Self { known, path }
    }

    pub(crate) fn get(&self, host: &str) -> Option<Route> {
        self.known.get(host).copied()
    }

    /// 记住一条走得通的路；与已记的不同才落盘（best effort，写不了也只用内存）
    pub(crate) fn remember(&mut self, host: &str, route: Route) {
        if self.known.get(host) == Some(&route) {
            return;
        }
        self.known.insert(host.to_string(), route);
        let Some(path) = &self.path else { return };
        let body = match serde_json::to_vec_pretty(&self.known) {
            Ok(body) => body,
            Err(_) => return,
        };
        if let Err(e) = std::fs::write(path, body) {
            log::warn!("[net] could not save routes to {}: {e}", path.display());
        }
    }
}

/// 「经系统代理」的客户端。系统代理设置只在构建时读一次，设置变了之后旧客户端还会往旧端口连；
/// 连不上时 [`ProxyClientPool::rebuild`] 重建一个，让它重读当前设置。异步、同步客户端共用这一份实现
pub(crate) struct ProxyClientPool<T: Clone> {
    client: T,
    rebuilt_at: Option<Instant>,
    rebuild: Box<dyn Fn() -> T + Send>,
}

impl<T: Clone> ProxyClientPool<T> {
    pub(crate) fn new(rebuild: impl Fn() -> T + Send + 'static) -> Self {
        Self {
            client: rebuild(),
            rebuilt_at: None,
            rebuild: Box::new(rebuild),
        }
    }

    fn get(&self) -> T {
        self.client.clone()
    }

    /// 重建客户端；刚重建过（节流窗口内）不重复。返回是否真的重建了
    pub(crate) fn rebuild(&mut self) -> bool {
        if self.rebuilt_at.is_some_and(|at| at.elapsed() < REBUILD_INTERVAL) {
            return false;
        }
        self.client = (self.rebuild)();
        self.rebuilt_at = Some(Instant::now());
        true
    }
}

/// 出站网关。生产代码用 [`global()`]（配置目录下的记录文件）；测试用 [`Gateway::new`] 指定记录文件与代理客户端的构建办法
pub struct Gateway {
    direct: reqwest::Client,
    proxy: Mutex<ProxyClientPool<reqwest::Client>>,
    routes: Mutex<RouteMemory>,
}

/// 同步客户端不放进网关：每个同步客户端各带一个 tokio 运行时，在异步上下文里析构会 panic
/// （网关本身可能在 `#[tokio::test]` 里建、在里面析构）。进程级只建这一份、永不析构
static BLOCKING: LazyLock<(reqwest::blocking::Client, Mutex<ProxyClientPool<reqwest::blocking::Client>>)> =
    LazyLock::new(|| (build_blocking_client(false), Mutex::new(ProxyClientPool::new(|| build_blocking_client(true)))));

static GLOBAL: OnceLock<Arc<Gateway>> = OnceLock::new();

/// 全局网关：第一次用到时建好，记录落在配置目录下。项目里的对外 HTTP 都从这一个出口走
pub fn global() -> Arc<Gateway> {
    GLOBAL
        .get_or_init(|| {
            let routes_path = crate::store::get_gui_config_dir().ok().map(|dir| {
                // 选路记录以前由 provider 代理单独记在另一个文件里；统一网关后不再读它，顺手清掉
                let _ = std::fs::remove_file(dir.join("provider_proxy_routes.json"));
                dir.join(ROUTES_FILE)
            });
            Arc::new(Gateway::new(routes_path, None))
        })
        .clone()
}

fn build_client(proxy: bool, connect_timeout: Duration) -> reqwest::Client {
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(connect_timeout);
    if !proxy {
        builder = builder.no_proxy();
    }
    builder.build().unwrap_or_else(|_| reqwest::Client::new())
}

fn build_blocking_client(proxy: bool) -> reqwest::blocking::Client {
    let mut builder = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(PROXY_CONNECT_TIMEOUT);
    if !proxy {
        builder = builder.no_proxy();
    }
    builder.build().unwrap_or_else(|_| reqwest::blocking::Client::new())
}

impl Gateway {
    /// `proxy_factory`：构建「经系统代理」客户端的办法；每次重建都重新调用，让它重读当前系统代理设置。
    /// 传 `None` 用生产实现
    pub(crate) fn new(
        routes_path: Option<PathBuf>,
        proxy_factory: Option<Arc<dyn Fn() -> reqwest::Client + Send + Sync>>,
    ) -> Self {
        let proxy_factory = proxy_factory.unwrap_or_else(|| Arc::new(|| build_client(true, PROXY_CONNECT_TIMEOUT)));
        let factory = Arc::clone(&proxy_factory);
        Self {
            direct: build_client(false, DIRECT_CONNECT_TIMEOUT),
            proxy: Mutex::new(ProxyClientPool::new(move || factory())),
            routes: Mutex::new(RouteMemory::load(routes_path)),
        }
    }

    fn remember(&self, host: &str, route: Route) {
        if let Ok(mut routes) = self.routes.lock() {
            routes.remember(host, route);
        }
    }

    /// 选路与重试只有这一份：`attempt` 负责用某条路的客户端发一次请求。
    /// 同步调用方把自己的发送包成立即完成的 future，经 `futures_executor::block_on` 走同一个函数
    async fn dispatch<T, F, Fut>(
        &self,
        url: &str,
        attempt: F,
        rebuild_proxy: impl Fn() -> bool,
    ) -> Result<T, reqwest::Error>
    where
        F: Fn(Route) -> Fut,
        Fut: std::future::Future<Output = Result<T, reqwest::Error>>,
    {
        let host = reqwest::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_default();
        if is_private_host(&host) {
            // 解析不出主机名也按私网处理：只有直连这一条路可走，不去猜代理
            return attempt(Route::Direct).await;
        }
        let known = self.routes.lock().ok().and_then(|routes| routes.get(&host));
        let order = plan_routes(known, &host);
        let mut last_error = None;
        let mut proxy_failed = false;
        for (index, route) in order.iter().enumerate() {
            match attempt(*route).await {
                Ok(value) => {
                    self.remember(&host, *route);
                    return Ok(value);
                }
                Err(e) => {
                    if !(e.is_connect() || e.is_timeout()) {
                        return Err(e);
                    }
                    log::info!("[net] {host}: {route:?} unreachable ({e})");
                    if *route == Route::Proxy {
                        proxy_failed = true;
                    }
                    last_error = Some(e);
                    if index == order.len() - 1 {
                        break;
                    }
                }
            }
        }
        // 系统代理设置可能变了（开关、换端口）：重读一次、重建客户端，只用它再试
        if proxy_failed {
            let rebuilt = rebuild_proxy();
            log::info!("[net] {host}: retrying via system proxy after a rebuild (rebuilt={rebuilt})");
            match attempt(Route::Proxy).await {
                Ok(value) => {
                    self.remember(&host, Route::Proxy);
                    return Ok(value);
                }
                Err(e) => last_error = Some(e),
            }
        }
        Err(last_error.expect("every failed attempt records its error"))
    }

    /// 发一个异步请求。`build` 拿到客户端后构造请求，每条路各调一次；超时由 `build` 里设
    pub async fn send(
        &self,
        url: &str,
        build: impl Fn(&reqwest::Client) -> reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, reqwest::Error> {
        self.dispatch(
            url,
            |route| {
                let client = match route {
                    Route::Direct => self.direct.clone(),
                    Route::Proxy => self.proxy.lock().map(|pool| pool.get()).unwrap_or_else(|_| self.direct.clone()),
                };
                let request = build(&client);
                async move { request.send().await }
            },
            || self.proxy.lock().map(|mut pool| pool.rebuild()).unwrap_or(false),
        )
        .await
    }

    /// 发一个同步请求（非 async 上下文用，例如依赖安装、市场列表）。选路与重试和异步版完全相同
    pub fn send_blocking(
        &self,
        url: &str,
        build: impl Fn(&reqwest::blocking::Client) -> reqwest::blocking::RequestBuilder,
    ) -> Result<reqwest::blocking::Response, reqwest::Error> {
        // 只能在同步上下文调用：内部要 block_on，读响应体也在这个客户端的运行时上完成
        let (blocking_direct, blocking_proxy) = &*BLOCKING;
        futures_executor::block_on(self.dispatch(
            url,
            |route| {
                let client = match route {
                    Route::Direct => blocking_direct.clone(),
                    Route::Proxy => blocking_proxy.lock().map(|pool| pool.get()).unwrap_or_else(|_| blocking_direct.clone()),
                };
                // 同步发送：这个 future 第一次轮询就完成
                let response = build(&client).send();
                async move { response }
            },
            || blocking_proxy.lock().map(|mut pool| pool.rebuild()).unwrap_or(false),
        ))
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    /// 测试用：看网关当前记了什么
    pub(crate) fn known_route(gateway: &Gateway, host: &str) -> Option<Route> {
        gateway.routes.lock().ok().and_then(|routes| routes.get(host))
    }
}
