# 出站网关（对外 HTTP 的唯一出口）

正本：`src-tauri/src/net.rs`。项目里**所有发往非本机地址的 HTTP 请求**都从这里走；要加新的对外请求，不要再建 `reqwest::Client`，调用 `net::global()`。

## 背景

同一类问题在三个模块各犯过一次，每次单修一处：

| 现象 | 当时在哪修的 |
|---|---|
| 开着系统代理的国内机器，代理把国内端点（智谱、阿里云 OSS）路由到坏节点，直连才通 | provider 代理（`forward.rs`）按主机记「上次走得通的路」；`installer.rs` 的 OSS 客户端强制 `no_proxy`；`mcp.rs`、`store.rs` 各写一遍「直连失败再走系统代理」 |
| 被墙的端点（ChatGPT、OpenAI、Gemini）直连不通，必须走代理 | `codex_oauth` 把 `auth.openai.com` 固定当「走代理」 |
| 系统代理设置只在客户端构建时读一次，运行中开关代理、代理换端口后不感知 | `forward.rs` 加「连不上就重建客户端再试」；`codex_oauth/token.rs` 漏改，用户运行中打开代理后对话仍超时一分钟以上 |

三次修完用户要求：不要再出现一个网络代理问题修一次，统一设计。于是收敛成这一个网关。

## 规则

只有一套，对同步、异步、所有调用方相同：

1. **loopback / 私网地址、解析不出主机名** → 直连，不进选路记录
2. **其余公网主机** → 按主机记住上次走得通的路（`Route::Direct` / `Route::Proxy`），先走它，连不上换另一条
3. **没记过的** → 先直连（建连 6 秒不通就换），所以默认按「国内直连」处理；「必须走代理」清单里的主机没记过时**只走代理**，不用先等直连超时
4. **经代理那条连不上** → 重读系统代理、重建「代理」客户端，只用它再试一次（2 秒节流）
5. **「连不上」只认建连被拒与超时**。请求已经发出去才失败的错误（TLS 握手完成后的、HTTP 状态、读响应体）原样返回，**不换路重发**——对话请求重发会重复计费

「必须走代理」清单是代码里的常量 `ALWAYS_PROXY_HOSTS`：`chatgpt.com`、`auth.openai.com`、`api.openai.com`、`generativelanguage.googleapis.com`。没有设置项；加新域名改这个数组。系统代理没配时「代理」那条路本身就是直连（TUN 模式、海外网络），照样能通。

选路记录落在配置目录的 `net_routes.json`（`{ "主机": "direct" | "proxy" }`），跨重启保留。GUI 进程和 Broker 进程各有一份内存表、写同一个文件，互相覆盖只会丢掉记录（多探测一次），不影响正确性。旧的 `provider_proxy_routes.json` 不再读，首次建网关时顺手删除。

## 调用方式

```rust
// 异步（tokio 上下文）
net::global().send(url, |client| client.post(url).timeout(t).json(&body)).await?;

// 同步（非 async 上下文：依赖安装、推荐市场列表）
net::global().send_blocking(url, |client| client.get(url).timeout(t))?;
```

- `build` 闭包拿到客户端后构造请求，**超时在闭包里设**（每条路各调一次）
- 网关已统一：不跟随重定向；建连超时（直连 6 秒、代理 10 秒）
- `send_blocking` 内部 `block_on`，不能在 tokio 运行时里调用（和原来的 `reqwest::blocking` 一样）；响应体也在它的返回值上同步读

现有调用方：

| 调用方 | 入口 |
|---|---|
| Provider 对话转发、拉模型、测连接 | `provider_proxy::forward::UpstreamClients`（薄包装，只多一个测试用的 Codex 后端改指向） |
| ChatGPT 登录 / 刷新令牌 | `codex_oauth::token::HttpClients` |
| MCP HTTP 服务器详情 | `mcp.rs` 的 `send_request` / `send_notification` |
| marketplace.json、推荐市场列表 | `store.rs` 的 `http_get_market_json` / `fetch_and_cache_presets`（`send_blocking`） |
| 依赖安装（Claude / Git 版本信息、下载） | `installer.rs` 的 `oss_get`（`send_blocking`） |

## 不经网关的连接（各有原因，改动时一并核对）

- 自动更新：tauri-plugin-updater 内部实现
- 中继的 WebSocket：`remote_client.rs`，直连可达且不是 HTTP
- `git clone`：子进程，走 git 自己的代理配置
- 测试里直连 127.0.0.1 的 mock 客户端

## 踩坑

- **同步客户端不能放进会在异步上下文析构的结构体**：每个 `reqwest::blocking::Client` 各带一个 tokio 运行时，在 `#[tokio::test]` 里析构会 panic（`Cannot drop a runtime in a context where blocking is not allowed`）。所以同步客户端放在进程级静态量 `BLOCKING` 里，只建一次、永不析构；网关本身随时可以建、可以扔
- **`build` 闭包在 `async move` 块里用会被当成 move**：先 `let request = build(&client);` 再 `async move { request.send().await }`
- 排查时看 `[net]` 日志：每次换路、回退、重建都有一行（主机、哪条路、错误）。没有任何 `[net]` 日志却连不上，说明错误不是建连阶段的，按「不换路重发」的规则原样返回了

## 测试

`src-tauri/src/tests/net.rs`（`cargo test --lib tests::net`）：选路顺序、记录落盘与损坏文件、私网直连、必须走代理清单、重建节流、连不上重建再试、换另一条路、同步入口、全局单例。真机才能验的（系统代理开关、真实上游）见 [manual-test-cases.md](manual-test-cases.md)「出站网关」。
