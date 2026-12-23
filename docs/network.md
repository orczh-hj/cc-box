# 出站网关（对外 HTTP 的唯一出口）

正本：`src-tauri/src/net.rs`。项目里**所有发往非本机地址的 HTTP 请求**都从这里走；要加新的对外请求，不要再建 `reqwest::Client`，调用 `net::global()`。

## 背景

同一类问题在三个模块各犯过一次，每次单修一处：

| 现象 | 当时在哪修的 |
|---|---|
| 开着系统代理的国内机器，代理把国内端点（智谱、阿里云 OSS）路由到坏节点，直连才通 | provider 代理（`forward.rs`）按主机记「上次走得通的路」；`installer.rs` 的 OSS 客户端强制 `no_proxy`；`mcp.rs`、`store.rs` 各写一遍「直连失败再走系统代理」 |
| 被墙的端点（ChatGPT、OpenAI、Gemini）直连不通，必须走代理 | `codex_oauth` 把 `auth.openai.com` 固定当「走代理」 |
| 系统代理设置只在客户端构建时读一次，运行中开关代理、代理换端口后不感知 | `forward.rs` 加「连不上就重建客户端再试」；`codex_oauth/token.rs` 漏改，用户运行中打开代理后对话仍超时一分钟以上 |
| 重建了客户端、重试还是直连超时（Broker 启动时代理关着，之后才打开；ChatGPT 登录「已收到授权」却登录不上） | reqwest 把系统代理读进**进程级** `Lazy` 静态量（0.11 `proxy.rs` 的 `SYS_PROXIES`，环境变量和系统设置都进这一份），重建多少次拿到的都是启动时那份。网关改成自己读地址（`read_proxy_address`）、显式 `.proxy()` / `.no_proxy()`，不再让 reqwest 读 |

三次修完用户要求：不要再出现一个网络代理问题修一次，统一设计。于是收敛成这一个网关。

## 规则

只有一套，对同步、异步、所有调用方相同：

1. **loopback / 私网地址、解析不出主机名** → 直连，不进选路记录
2. **其余公网主机** → 按主机记住上次走得通的路（`Route::Direct` / `Route::Proxy`），先走它，连不上换另一条
3. **没记过的** → 先直连（建连 6 秒不通就换），所以默认按「国内直连」处理；「必须走代理」清单里的主机没记过时**只走代理**，不用先等直连超时
4. **经代理那条连不上** → 重读系统代理、重建「代理」客户端，只用它再试一次（2 秒节流）

「经系统代理」的地址由网关**自己读**（`read_proxy_address`，每次建客户端都读）：先环境变量（`HTTPS_PROXY` / `https_proxy`，其次 `ALL_PROXY`），再系统代理设置（Windows 读注册表 `Internet Settings`、mac 跑 `scutil --proxy`，`platform::read_https_proxy`）；读到就显式 `.proxy()`，读不到就显式 `.no_proxy()`。**不要让 reqwest 自己读系统代理**：它把结果缓存在进程级静态量里，整个进程只读一次，重建客户端也不会重读（踩坑见上表）。开了 PAC 的系统代理地址不固定，按「没有代理」处理。mac 的 `scutil --proxy` 里 HTTPS 代理的端口键名是 `HTTPSPort`（不是 `HTTPSProxyPort`）；读出来缺主机或端口不是数字一律按「没有代理」，不拼半截地址。`scutil` 在子线程里跑、2 秒超时，卡住不影响建客户端。守卫测试 `Net_ProxyClient_FollowsSystemProxyAfterItTurnsOn_013` / `Net_ParseWindowsProxyServer_015` / `Net_ParseScutilProxy_016`（夹具是 mac 真实输出）。
5. **「连不上」只认建连阶段的失败**：域名解析不了、连接被拒、建连超时（直连 6 秒、代理 10 秒）。请求已经发出去才失败的错误（调用方设的总超时、对端断开、HTTP 状态、读响应体）原样返回，**不换路重发**——对话请求重发会重复计费。守卫测试 `Net_Gateway_NoResendAfterRequestSent_011`

「必须走代理」清单是代码里的常量 `ALWAYS_PROXY_HOSTS`：`chatgpt.com`、`auth.openai.com`、`api.openai.com`、`generativelanguage.googleapis.com`。没有设置项；加新域名改这个数组。系统代理没配时「代理」那条路本身就是直连（TUN 模式、海外网络），照样能通。注意代价：环境里残留一个已死的系统代理、而这些主机其实能直连时（海外网络），没记录的主机每笔都失败、不回退直连。

选路记录落在配置目录的 `net_routes.json`（`{ "主机": "direct" | "proxy" }`），跨重启保留。GUI 进程和 Broker 进程各有一份内存表、写同一个文件，互相覆盖只会丢掉记录（多探测一次），不影响正确性。统一网关之前的 `provider_proxy_routes.json` 格式相同，加载时改名沿用，已经学到的记录不丢。

## 调用方式

```rust
// 异步（tokio 上下文），不跟随重定向：对话转发、token 端点
net::global().send(url, |client| client.post(url).timeout(t).json(&body)).await?;

// 异步，跟随重定向：地址可能被服务端 302 / 301 的（市场、MCP）
net::global().send_following(url, |client| client.get(url).timeout(t)).await?;

// 同步（非 async 上下文：依赖安装、推荐市场列表），跟随重定向
net::global().send_blocking(url, |client| client.get(url).timeout(t))?;
```

- `build` 闭包拿到客户端后构造请求，**超时在闭包里设**（每条路各调一次，只在建连失败时才会走第二条路）
- 重定向策略是客户端级的，所以网关里有两组客户端：`send` 不跟（跟随会把带着凭据的请求发到别的地址，守卫测试 `ProxyServer_NoRedirect_008`），`send_following` / `send_blocking` 跟（reqwest 默认，市场 / MCP / 依赖安装原来就是这样）。**新加调用方时按它原来的行为选入口**，不要默认挑 `send`
- `send_blocking` 内部 `block_on`，不能在 tokio 运行时里调用（和原来的 `reqwest::blocking` 一样）；响应体也在它的返回值上同步读

现有调用方：

| 调用方 | 入口 |
|---|---|
| Provider 对话转发、拉模型、测连接 | `provider_proxy::forward::UpstreamClients`（薄包装，只多一个测试用的 Codex 后端改指向）→ `send` |
| ChatGPT 登录 / 刷新令牌 | `codex_oauth::token::HttpClients` → `send` |
| MCP HTTP 服务器详情 | `mcp.rs` 的 `send_request` / `send_notification` → `send_following` |
| marketplace.json、推荐市场列表 | `store.rs` 的 `http_get_market_json` / `fetch_and_cache_presets`（`send_blocking`） |
| 依赖安装（Claude / Git 版本信息、下载） | `installer.rs` 的 `oss_get`（`send_blocking`） |

## 不经网关的连接（各有原因，改动时一并核对）

- 自动更新：tauri-plugin-updater 内部实现
- 中继的 WebSocket：`remote_client.rs`，直连可达且不是 HTTP
- `git clone`：子进程，走 git 自己的代理配置
- 测试里直连 127.0.0.1 的 mock 客户端

## 踩坑

- **收敛成统一出口时，逐个核对各调用方原来的默认行为**：第一版把重定向统一成了「不跟随」，可市场、MCP、依赖安装原来都是 reqwest 默认的跟随，GitHub raw 的 marketplace 地址（靠 302 给真文件）直接报 `HTTP 302`。reqwest 的重定向、超时、代理都是客户端级的，各调用方原来的客户端配置不一样，统一后就得把这些差异做成网关的显式入口
- **同步客户端不能放进会在异步上下文里建、扔的结构体**：每个 `reqwest::blocking::Client` 各带一个 tokio 运行时，在异步上下文里构建、调用、析构都会 panic（`Cannot drop a runtime in a context where blocking is not allowed`）。所以同步客户端放在进程级静态量 `BLOCKING` 里，只建一次、永不析构；网关本身随时可以建、可以扔
- **`build` 闭包在 `async move` 块里用会被当成 move**：先 `let request = build(&client);` 再 `async move { request.send().await }`
- **url 库对 IPv6 字面量给出带方括号的主机名**（`http://[::1]:80/` → `"[::1]"`），不去括号解析不成 IP，回环地址会被当成公网主机进选路
- **重定向只在 307 / 308 下对 POST 有意义**：301 / 302 跟随后 POST 变 GET（fetch 规范），MCP 这类 JSON-RPC 端点会报 Parse error——跟不跟随都不可能成功，实测 `http://mcp.exa.ai/mcp`（301）就是如此；`http://mcp.firecrawl.dev/mcp`（308）能完成握手。另外跨 scheme / 跨主机跟随时 reqwest 会去掉 `Authorization` / `Cookie`，依赖这些头的地址别指望靠重定向
- **测试不要依赖真实 DNS**：`upstream.example` 在开发机上并不是「解析失败」，而是被解析到某个地址后连接挂起。要让某条路确定地连到 mock，就把这条路的客户端用 `resolve` 指过去，并让路由记录先走它
- 排查时看 `[net]` 日志：每次换路、回退、重建都有一行（主机、哪条路、错误）。没有任何 `[net]` 日志却连不上，说明错误不是建连阶段的，按「不换路重发」的规则原样返回了

## 测试

`src-tauri/src/tests/net.rs`（`cargo test --lib tests::net`）：选路顺序、记录落盘与损坏文件、旧记录改名沿用、私网与 IPv6 回环直连、必须走代理清单、重建节流、连不上重建再试、换另一条路、总超时不重发、重定向（`send` / `send_following` / `send_blocking`）、同步入口、全局单例。真机才能验的（系统代理开关、真实上游）见 [manual-test-cases.md](manual-test-cases.md)「出站网关」。
