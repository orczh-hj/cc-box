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
//! 「连不上」只认建连阶段的失败（域名解析不了、连接被拒、建连超时）：请求已经发出去才失败的错误
//! 原样返回，不重发——对话请求重发会重复计费。
//!
//! 调用方只管地址、请求头、超时，发送一律经 [`Gateway::send`] / [`Gateway::send_following`]（异步）
//! 或 [`Gateway::send_blocking`]（同步）。选路变化、回退、重建都记一条 `[net]` 日志。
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
/// 选路记录在统一网关之前的位置（provider 代理单独记的）。格式相同，同目录下见到它就改名成 `ROUTES_FILE`，
/// 已经学到的「哪个主机走得通哪条路」不丢
const LEGACY_ROUTES_FILE: &str = "provider_proxy_routes.json";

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

/// 从地址里取主机名；IPv6 字面量去掉方括号（`http://[::1]:80/` 的主机是 `::1`，不是公网主机）
fn host_of(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .map(|host| host.trim_start_matches('[').trim_end_matches(']').to_string())
        .unwrap_or_default()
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
        let path = path.map(|path| {
            let legacy = path.with_file_name(LEGACY_ROUTES_FILE);
            if !path.exists() && legacy.exists() {
                // 改名失败说明另一个进程已经改过，读新文件即可
                let _ = std::fs::rename(&legacy, &path);
            }
            path
        });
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

/// 是否跟随重定向。对话转发与 token 端点不跟（跟随会把带着凭据的请求发到别的地址，`ProxyServer_NoRedirect_008` 守着）；
/// 市场、MCP、依赖安装的客户端原来就是 reqwest 默认的跟随（GitHub raw 这类地址靠 302 给出真文件）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Redirect {
    None,
    Follow,
}

/// 「经系统代理」那一组客户端的构建办法：每次（重）建都调一次 `reader` 拿代理地址。
/// 生产传 [`read_proxy_address`]；测试注入自己的办法（`Net_ProxyClient_FollowsSystemProxyAfterItTurnsOn_013`）
///
/// **不能让 reqwest 自己读系统代理**：它把环境变量与系统设置一起读进进程级 `Lazy` 静态量
/// （reqwest 0.11 `proxy.rs` 的 `SYS_PROXIES`），整个进程只读一次。Broker 启动时代理关着，之后用户
/// 打开代理，重建出来的客户端拿到的还是「没有代理」——ChatGPT 登录时授权码换 token 直连超时，
/// 界面只看到「已收到授权」却登录不上。所以地址由我们读，重建就重读；读到地址才显式走代理，
/// 读不到就显式直连（两种情况都不让 reqwest 再去碰那份缓存）
fn proxy_factories(
    reader: Arc<dyn Fn() -> Option<String> + Send + Sync>,
) -> Arc<dyn Fn(Redirect) -> ClientFactory + Send + Sync> {
    Arc::new(move |redirect: Redirect| {
        let proxy_setting = ProxySetting::Read(Arc::clone(&reader));
        Arc::new(move || build_client(proxy_setting.clone(), redirect, PROXY_CONNECT_TIMEOUT)) as ClientFactory
    })
}

/// 客户端的代理从哪来：`Off` = 显式直连；`Read` = 每次构建时问一次 `reader`
#[derive(Clone)]
enum ProxySetting {
    Off,
    Read(Arc<dyn Fn() -> Option<String> + Send + Sync>),
}

/// 代理地址，优先级与 reqwest 自己读时一致：环境变量（`HTTPS_PROXY` / `https_proxy`，其次 `ALL_PROXY`）优先，
/// 其次系统代理设置。只认 https 那一组：这个客户端只用于对外 https 请求
pub(crate) fn read_proxy_address() -> Option<String> {
    ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.trim().is_empty()))
        .or_else(read_system_proxy_setting)
}

/// 系统代理设置里的 https 代理地址。没开、读不到、PAC 脚本（地址不固定）都返回 `None`
pub(crate) fn read_system_proxy_setting() -> Option<String> {
    crate::platform::read_https_proxy().map(|address| {
        if address.contains("://") {
            address
        } else {
            format!("http://{address}")
        }
    })
}

/// 把代理设置应用到客户端构建器上：直连 / 显式代理 / 地址非法按直连
fn apply_proxy_setting(builder: reqwest::ClientBuilder, proxy: ProxySetting) -> reqwest::ClientBuilder {
    let address = match proxy {
        ProxySetting::Off => None,
        ProxySetting::Read(reader) => reader(),
    };
    match address {
        None => builder.no_proxy(),
        // 读到了地址但不是合法代理（设置被写坏）：当没有代理
        Some(address) => match reqwest::Proxy::all(&address) {
            Ok(proxy) => builder.proxy(proxy),
            Err(e) => {
                log::warn!("[net] ignoring invalid proxy address: {e}");
                builder.no_proxy()
            }
        },
    }
}

fn build_client(proxy: ProxySetting, redirect: Redirect, connect_timeout: Duration) -> reqwest::Client {
    let policy = match redirect {
        Redirect::None => reqwest::redirect::Policy::none(),
        Redirect::Follow => reqwest::redirect::Policy::default(),
    };
    let builder = reqwest::Client::builder().redirect(policy).connect_timeout(connect_timeout);
    apply_proxy_setting(builder, proxy).build().expect("build an HTTP client")
}

fn build_blocking_client(proxy: ProxySetting, connect_timeout: Duration) -> reqwest::blocking::Client {
    let mut builder = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::default())
        .connect_timeout(connect_timeout);
    // 与 `apply_proxy_setting` 同规则；`blocking::ClientBuilder` 是另一个类型，无法共用那个函数
    let address = match proxy {
        ProxySetting::Off => None,
        ProxySetting::Read(reader) => reader(),
    };
    builder = match address {
        None => builder.no_proxy(),
        Some(address) => match reqwest::Proxy::all(&address) {
            Ok(proxy) => builder.proxy(proxy),
            Err(_) => builder.no_proxy(),
        },
    };
    builder.build().expect("build a blocking HTTP client")
}

type ClientFactory = Arc<dyn Fn() -> reqwest::Client + Send + Sync>;

/// 同一重定向策略的一对客户端：直连 + 经系统代理（可重建）
struct Clients {
    direct: reqwest::Client,
    proxy: Mutex<ProxyClientPool<reqwest::Client>>,
}

impl Clients {
    fn new(redirect: Redirect, proxy_factory: ClientFactory) -> Self {
        Self {
            direct: build_client(ProxySetting::Off, redirect, DIRECT_CONNECT_TIMEOUT),
            proxy: Mutex::new(ProxyClientPool::new(move || proxy_factory())),
        }
    }

    fn client(&self, route: Route) -> reqwest::Client {
        match route {
            Route::Direct => self.direct.clone(),
            // 锁中毒时退化为直连：仍然能发，只是不走代理
            Route::Proxy => self.proxy.lock().map(|pool| pool.get()).unwrap_or_else(|_| self.direct.clone()),
        }
    }

    fn rebuild_proxy(&self) -> bool {
        self.proxy.lock().map(|mut pool| pool.rebuild()).unwrap_or(false)
    }
}

/// 出站网关。生产代码用 [`global()`]（配置目录下的记录文件）；测试用 [`Gateway::with_proxy_factory`]
/// 指定记录文件与代理客户端的构建办法
pub struct Gateway {
    /// 不跟随重定向（对话转发、token 端点）
    strict: Clients,
    /// 跟随重定向（市场、MCP）；第一次用到才建
    following: OnceLock<Clients>,
    following_proxy_factory: ClientFactory,
    routes: Mutex<RouteMemory>,
}

static GLOBAL: OnceLock<Arc<Gateway>> = OnceLock::new();

/// 全局网关：第一次用到时建好，记录落在配置目录下。项目里的对外 HTTP 都从这一个出口走
pub fn global() -> Arc<Gateway> {
    GLOBAL
        .get_or_init(|| Arc::new(Gateway::new(crate::store::get_gui_config_dir().ok().map(|dir| dir.join(ROUTES_FILE)))))
        .clone()
}

/// 同步客户端不放进网关：每个同步客户端各带一个 tokio 运行时，在异步上下文里构建、调用、析构都会 panic
/// （网关本身可能在 `#[tokio::test]` 里建、在里面析构）。进程级只建这一份、永不析构。
/// 同步调用方（市场、依赖安装）原来都是跟随重定向的，这里也跟随
static BLOCKING: LazyLock<(reqwest::blocking::Client, Mutex<ProxyClientPool<reqwest::blocking::Client>>)> = LazyLock::new(|| {
    (
        build_blocking_client(ProxySetting::Off, DIRECT_CONNECT_TIMEOUT),
        Mutex::new(ProxyClientPool::new(|| {
            build_blocking_client(ProxySetting::Read(Arc::new(read_proxy_address)), PROXY_CONNECT_TIMEOUT)
        })),
    )
});

impl Gateway {
    pub(crate) fn new(routes_path: Option<PathBuf>) -> Self {
        Self::build(routes_path, proxy_factories(Arc::new(read_proxy_address)))
    }

    /// 测试用：`proxy_factory` 按「是否跟随重定向」给出「经系统代理」客户端的构建办法，每次重建都会重新调用
    #[cfg(test)]
    pub(crate) fn with_proxy_factory(
        routes_path: Option<PathBuf>,
        proxy_factory: impl Fn() -> reqwest::Client + Send + Sync + 'static,
    ) -> Self {
        let proxy_factory: ClientFactory = Arc::new(proxy_factory);
        Self::build(
            routes_path,
            Arc::new(move |_redirect: Redirect| Arc::clone(&proxy_factory) as ClientFactory),
        )
    }

    /// 测试用：与生产完全相同的客户端构建，只把「读代理地址」换成 `reader`（生产是 `read_proxy_address`）
    #[cfg(test)]
    pub(crate) fn with_proxy_reader(
        routes_path: Option<PathBuf>,
        reader: impl Fn() -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        Self::build(routes_path, proxy_factories(Arc::new(reader)))
    }

    /// 测试用：重建「跟随重定向」那一组的系统代理客户端（`send_following` 的路径）。返回是否真的重建了
    #[cfg(test)]
    pub(crate) fn rebuild_following_proxy(&self) -> bool {
        self.following().rebuild_proxy()
    }

    fn build(
        routes_path: Option<PathBuf>,
        proxy_factory: Arc<dyn Fn(Redirect) -> ClientFactory + Send + Sync>,
    ) -> Self {
        Self {
            strict: Clients::new(Redirect::None, proxy_factory(Redirect::None)),
            following: OnceLock::new(),
            following_proxy_factory: proxy_factory(Redirect::Follow),
            routes: Mutex::new(RouteMemory::load(routes_path)),
        }
    }

    fn following(&self) -> &Clients {
        self.following
            .get_or_init(|| Clients::new(Redirect::Follow, Arc::clone(&self.following_proxy_factory)))
    }

    fn remember(&self, host: &str, route: Route) {
        if let Ok(mut routes) = self.routes.lock() {
            routes.remember(host, route);
        }
    }

    /// 选路与重试只有这一份：`attempt` 负责用某条路的客户端发一次请求。
    /// 同步调用方把自己的发送包成立即完成的 future，经 `futures_executor::block_on` 走同一个函数
    async fn dispatch<C, T, F, Fut>(&self, clients: &C, url: &str, attempt: F) -> Result<T, reqwest::Error>
    where
        C: RouteClients,
        F: Fn(Route) -> Fut,
        Fut: std::future::Future<Output = Result<T, reqwest::Error>>,
    {
        let host = host_of(url);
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
                    // 只认建连阶段的失败。请求已经发出去才失败的（超时、对端断开、HTTP 状态）原样返回，不换路重发
                    if !e.is_connect() {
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
            let rebuilt = clients.rebuild_proxy();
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

    /// 发一个异步请求，不跟随重定向（对话转发、token 端点）。`build` 拿到客户端后构造请求，每条路各调一次；
    /// 超时在 `build` 里设，每条路各算一次
    pub async fn send(
        &self,
        url: &str,
        build: impl Fn(&reqwest::Client) -> reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, reqwest::Error> {
        self.dispatch(&self.strict, url, |route| {
            let request = build(&self.strict.client(route));
            async move { request.send().await }
        })
        .await
    }

    /// 同 [`send`](Self::send)，但跟随重定向（市场、MCP 这类地址靠 302 给出真文件）
    pub async fn send_following(
        &self,
        url: &str,
        build: impl Fn(&reqwest::Client) -> reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, reqwest::Error> {
        let following = self.following();
        self.dispatch(following, url, |route| {
            let request = build(&following.client(route));
            async move { request.send().await }
        })
        .await
    }

    /// 发一个同步请求（非 async 上下文用，例如依赖安装、市场列表），跟随重定向。选路与重试和异步版完全相同
    pub fn send_blocking(
        &self,
        url: &str,
        build: impl Fn(&reqwest::blocking::Client) -> reqwest::blocking::RequestBuilder,
    ) -> Result<reqwest::blocking::Response, reqwest::Error> {
        // 只能在同步上下文调用：内部要 block_on，读响应体也在这个客户端的运行时上完成
        futures_executor::block_on(self.dispatch(&BlockingClients, url, |route| {
            let request = build(&BlockingClients.client(route));
            // 同步发送：这个 future 第一次轮询就完成
            let response = request.send();
            async move { response }
        }))
    }
}

/// 选路要用到的「一组客户端」：按路取一个，经代理那条连不上时重建。异步、同步各一份实现，`dispatch` 不区分
trait RouteClients: std::marker::Sync {
    type Client;

    fn client(&self, route: Route) -> Self::Client;

    fn rebuild_proxy(&self) -> bool;
}

impl RouteClients for Clients {
    type Client = reqwest::Client;

    fn client(&self, route: Route) -> reqwest::Client {
        Clients::client(self, route)
    }

    fn rebuild_proxy(&self) -> bool {
        Clients::rebuild_proxy(self)
    }
}

/// 同步那一组：客户端在进程级静态量里
struct BlockingClients;

impl RouteClients for BlockingClients {
    type Client = reqwest::blocking::Client;

    fn client(&self, route: Route) -> reqwest::blocking::Client {
        let (direct, proxy) = &*BLOCKING;
        match route {
            Route::Direct => direct.clone(),
            // 锁中毒时退化为直连：仍然能发，只是不走代理
            Route::Proxy => proxy.lock().map(|pool| pool.get()).unwrap_or_else(|_| direct.clone()),
        }
    }

    fn rebuild_proxy(&self) -> bool {
        BLOCKING.1.lock().map(|mut pool| pool.rebuild()).unwrap_or(false)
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
