/**
 * 持久化存储申请（requestPersistentStorage）测试
 *
 * 凭证存在浏览器 localStorage，浏览器在空间不足时会淘汰站点数据。认证成功后
 * 为站点申请持久化存储（navigator.storage.persist），每次页面加载只申请一次。
 *
 * 真值来源：Storage API 约定——persist() resolve true 表示已授予、false 表示未授予；
 * 非安全上下文（局域直连 http://IP:端口）下 navigator.storage 不存在。
 * 实现用 2s 超时兜底不返回的浏览器，测试用假时钟推进。
 */
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'

class FakeWebSocket {
  static instances: FakeWebSocket[] = []
  static readonly CONNECTING = 0
  static readonly OPEN = 1
  static readonly CLOSING = 2
  static readonly CLOSED = 3
  readyState = 0
  onopen: (() => void) | null = null
  onmessage: ((ev: { data: string }) => void) | null = null
  onclose: (() => void) | null = null
  onerror: (() => void) | null = null
  constructor() {
    FakeWebSocket.instances.push(this)
  }
  send() {}
  close() {
    this.readyState = 3
    queueMicrotask(() => this.onclose?.())
  }
  serverSend(msg: Record<string, unknown>) {
    this.onmessage?.({ data: JSON.stringify(msg) })
  }
  serverOpen() {
    this.readyState = 1
    this.onopen?.()
  }
}

vi.stubGlobal('WebSocket', FakeWebSocket as unknown as typeof WebSocket)
const store = new Map<string, string>()
vi.stubGlobal('localStorage', {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => void store.set(k, v),
  removeItem: (k: string) => void store.delete(k),
})

const { remoteTransport } = await import('../../src/api/remote-transport')
const { requestPersistentStorage } = await import('../../src/api/remote-desktops')

/** 替换 navigator.storage（jsdom 可能没有；记录原描述符以便还原） */
const storageDesc = Object.getOwnPropertyDescriptor(navigator, 'storage')
function stubStorage(value: unknown): void {
  Object.defineProperty(navigator, 'storage', { configurable: true, get: () => value })
}
function restoreStorage(): void {
  if (storageDesc) Object.defineProperty(navigator, 'storage', storageDesc)
  else delete (navigator as { storage?: unknown }).storage
}

const TOKEN = `${'a'.repeat(32)}.${'b'.repeat(32)}`

/** 以 token 建连并完成握手（hello.ok） */
function connect(): FakeWebSocket {
  remoteTransport.connectWithToken(TOKEN)
  const ws = FakeWebSocket.instances[FakeWebSocket.instances.length - 1]
  ws.serverOpen()
  ws.serverSend({ type: 'hello.ok', ver: 1, deviceName: 'D', connId: 1, revision: 0 })
  return ws
}

describe('requestPersistentStorage 持久化存储申请', () => {
  beforeEach(() => {
    restoreStorage()
    vi.useRealTimers()
  })
  afterEach(() => {
    restoreStorage()
    vi.useRealTimers()
  })

  it('PersistentStorage_NoApiUnsupported_001', async () => {
    // 局域直连 http 页面：navigator.storage 不存在
    stubStorage(undefined)
    expect(await requestPersistentStorage()).toBe('unsupported')
  })

  it('PersistentStorage_GrantedAndDenied_002', async () => {
    stubStorage({ persist: () => Promise.resolve(true) })
    expect(await requestPersistentStorage()).toBe('granted')
    stubStorage({ persist: () => Promise.resolve(false) })
    expect(await requestPersistentStorage()).toBe('denied')
  })

  it('PersistentStorage_RejectIsDenied_003', async () => {
    stubStorage({ persist: () => Promise.reject(new Error('SecurityError')) })
    expect(await requestPersistentStorage()).toBe('denied')
  })

  // 个别浏览器 persist() 永不返回：2s 后按未授予结束，不挂起调用方
  it('PersistentStorage_TimeoutIsDenied_004', async () => {
    vi.useFakeTimers()
    stubStorage({ persist: () => new Promise<boolean>(() => {}) })
    const p = requestPersistentStorage()
    await vi.advanceTimersByTimeAsync(1999)
    let settled: string | undefined
    void p.then(r => (settled = r))
    await Promise.resolve()
    expect(settled).toBeUndefined()
    await vi.advanceTimersByTimeAsync(1)
    expect(await p).toBe('denied')
  })
})

describe('remote-transport 认证成功后申请持久化存储', () => {
  beforeEach(() => {
    FakeWebSocket.instances = []
    store.clear()
    restoreStorage()
    history.replaceState(null, '', '/')
    remoteTransport.close()
  })
  afterEach(() => {
    restoreStorage()
  })

  // 每次页面加载只申请一次：断线重连的 hello.ok 不重复调用
  it('RemoteTransport_PersistOncePerPageLoad_001', async () => {
    const persist = vi.fn(() => Promise.resolve(true))
    stubStorage({ persist })
    connect()
    connect()
    connect()
    await new Promise(r => setTimeout(r, 0))
    expect(persist).toHaveBeenCalledTimes(1)
  })

  // 下载票据页是受限会话、不存凭证：不申请
  it('RemoteTransport_SkipPersistForDownloadTicket_002', async () => {
    vi.resetModules()
    history.replaceState(null, '', `/?dl=${'a'.repeat(32)}.${'b'.repeat(32)}`)
    const persist = vi.fn(() => Promise.resolve(true))
    stubStorage({ persist })
    const { remoteTransport: ticketTransport } = await import('../../src/api/remote-transport')
    await ticketTransport.boot()
    const ws = FakeWebSocket.instances[FakeWebSocket.instances.length - 1]
    ws.serverOpen()
    ws.serverSend({ type: 'hello.ok', ver: 1, deviceName: 'D', connId: 1, revision: 0 })
    await new Promise(r => setTimeout(r, 0))
    expect(persist).not.toHaveBeenCalled()
  })
})
