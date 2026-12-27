/**
 * 已保存桌面（设备）列表：localStorage 持久化
 *
 * 多实例远程架构下手机按「设备」保存凭证（一台电脑一条目，实例分组在
 * 会话列表内呈现）。LAN 与中继两种接入形态：
 * - lan：token = 桌面静态 token，origin = `http://ip:port`（切换 = 跳转该
 *   origin 加载页面，WS 同源连对应端口）
 * - relay：token = v2 `<device_id>.<secret>`，页面在 relay 域上（切换 = 同
 *   页面换 token 重连）
 * 去重键 = origin + deviceId（token 前缀；无点格式取整串），同设备重扫覆盖。
 */
import { uuid } from '@/utils/uuid'

const DESKTOPS_KEY = 'ccbox-desktops'
/** 旧单值存储（v0.16.x 及之前）：保留不删，旧版前端回滚仍可读 */
export const LEGACY_TOKEN_KEY = 'ccbox-remote-token'
const MAX_DESKTOPS = 10

export type DesktopKind = 'relay' | 'lan'

export interface StoredDesktop {
  /** 去重键：`${origin}#${deviceId}` */
  id: string
  kind: DesktopKind
  token: string
  /** lan：`http://ip:port`（切换跳转用）；relay：配对时的 relay 页面 origin */
  origin: string
  /** hello.ok deviceName 回填；未连接过时缺失 */
  name?: string
  /** token 被拒（hello.error）标记；重连成功清除。UI 显示「令牌无效」角标 */
  invalid?: boolean
  /** 桌面端持久不变的设备码（hello.ok / 配对应答下发；旧桌面不下发）：刷新密钥后
   *  device_id 会变，但设备码不变——同一台电脑重新配对时据此替换旧条目 */
  deviceCode?: string
  /** 重新配对时被换掉的旧凭证（中继 token 的 secret）：建连时随 hello 上报（replaces），
   *  桌面据此移除旧的已配对条目。留在条目上，页面重开后仍然带着 */
  replaces?: string
  savedAt: number
  lastUsedAt: number
}

function isObject(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v)
}

/** token 中的设备 id：v2 取 `.` 前缀，无点格式（LAN token / v1）取整串 */
export function deviceIdOf(token: string): string {
  const dot = token.indexOf('.')
  return dot > 0 ? token.slice(0, dot) : token
}

/** v2 中继 token：`<device_id>.<secret>` 各 32 hex */
export function isRelayToken(token: string): boolean {
  return /^[0-9a-f]{32}\.[0-9a-f]{32}$/.test(token)
}

export function desktopIdOf(origin: string, token: string): string {
  const o = origin.replace(/\/+$/, '')
  return `${o}#${deviceIdOf(token)}`
}

function parseList(): StoredDesktop[] {
  try {
    const raw = localStorage.getItem(DESKTOPS_KEY)
    if (!raw) return []
    const arr = JSON.parse(raw)
    if (!Array.isArray(arr)) return []
    return arr.filter(
      (d): d is StoredDesktop =>
        isObject(d) &&
        typeof d.id === 'string' &&
        (d.kind === 'relay' || d.kind === 'lan') &&
        typeof d.token === 'string' &&
        typeof d.origin === 'string',
    )
  } catch {
    return []
  }
}

function saveList(list: StoredDesktop[]): void {
  localStorage.setItem(DESKTOPS_KEY, JSON.stringify(list))
}

/** 单调时钟：同毫秒内多次操作也能区分新旧（LRU 淘汰正确性） */
let lastTs = 0
function nextTs(): number {
  lastTs = Math.max(Date.now(), lastTs + 1)
  return lastTs
}

export function listDesktops(): StoredDesktop[] {
  return parseList().sort((a, b) => b.lastUsedAt - a.lastUsedAt)
}

export function getDesktop(id: string): StoredDesktop | undefined {
  return parseList().find(d => d.id === id)
}

/** upsert：已存在（同 id）则更新 token/name 并清 invalid，否则追加；
 * 超上限淘汰 lastUsedAt 最旧。返回落盘后的条目 */
export function addDesktop(d: {
  kind: DesktopKind
  token: string
  origin: string
  name?: string
}): StoredDesktop {
  const now = nextTs()
  const id = desktopIdOf(d.origin, d.token)
  const list = parseList()
  const idx = list.findIndex(x => x.id === id)
  if (idx >= 0) {
    const prev = list[idx]
    // 同一设备换了配对凭证（重新扫码）：记下被换掉的旧 secret，之后每次建连都随
    // hello 上报（桌面删除旧条目是幂等的；LAN 静态 token 不是配对凭证，不参与）
    const rotated = prev.token !== d.token && isRelayToken(prev.token)
    const merged: StoredDesktop = {
      ...prev,
      kind: d.kind,
      token: d.token,
      origin: d.origin.replace(/\/+$/, ''),
      ...(d.name ? { name: d.name } : {}),
      invalid: false,
      ...(rotated ? { replaces: prev.token.slice(prev.token.indexOf('.') + 1) } : {}),
      lastUsedAt: now,
    }
    list[idx] = merged
    saveList(list)
    return merged
  }
  const entry: StoredDesktop = {
    id,
    kind: d.kind,
    token: d.token,
    origin: d.origin.replace(/\/+$/, ''),
    ...(d.name ? { name: d.name } : {}),
    savedAt: now,
    lastUsedAt: now,
  }
  list.push(entry)
  if (list.length > MAX_DESKTOPS) {
    list.sort((a, b) => b.lastUsedAt - a.lastUsedAt)
    list.length = MAX_DESKTOPS
  }
  saveList(list)
  return entry
}

/** 连接使用时更新 lastUsedAt；可选回填 deviceName（hello.ok）与失效标记 */
export function touchDesktop(
  id: string,
  patch?: { name?: string; invalid?: boolean; deviceCode?: string },
): void {
  const list = parseList()
  const idx = list.findIndex(x => x.id === id)
  if (idx < 0) return
  const prev = list[idx]
  list[idx] = {
    ...prev,
    ...(patch?.name ? { name: patch.name } : {}),
    ...(patch && 'invalid' in patch ? { invalid: patch.invalid } : {}),
    ...(patch?.deviceCode ? { deviceCode: patch.deviceCode } : {}),
    lastUsedAt: nextTs(),
  }
  saveList(list)
}

/** 把设备码记到条目上，并移除同 origin 下设备码相同的其他条目（同一台电脑
 *  刷新密钥后重新配对：device_id 变了但设备码没变，旧条目应被新条目取代） */
export function adoptDeviceCode(origin: string, deviceCode: string, keepId: string): void {
  const o = origin.replace(/\/+$/, '')
  if (!parseList().some(x => x.id === keepId)) return
  const norm = (s: string) => s.replace(/\/+$/, '')
  const next = parseList()
    .filter(x => x.id === keepId || x.deviceCode !== deviceCode || norm(x.origin) !== o)
    .map(x => (x.id === keepId ? { ...x, deviceCode } : x))
  saveList(next)
}

export function removeDesktop(id: string): void {
  saveList(parseList().filter(d => d.id !== id))
}

const CLIENT_ID_KEY = 'ccbox-client-id'
const CLIENT_ID_RE = /^[0-9a-f]{32}$/

/** 本次页面会话内已确定的 clientId：存储不可用时（读抛错 / 写失败）每次调用仍返回同一值
 *  ——否则每次 hello 都是新随机数，桌面端每次重连都要写一遍配置 */
let sessionClientId: string | null = null

/**
 * 本机（手机浏览器）稳定身份：生成一次、永不变，随中继 hello 的 `clientId` 上报，桌面据此
 * 在重新配对（新 secret）时把已配对条目合并为一条——不依赖本机还留着旧条目
 * （`replaces` 路径依赖）。只做辨认不做鉴权。
 *
 * 与设备列表分开存：列表被用户删除 / LRU 淘汰不影响身份。不做 localStorage 之外的
 * 多份冗余——同 origin 的各类存储同属一个淘汰桶（Chrome 按 origin 整体清、Safari
 * ITP 一并删），冗余几乎无收益。
 *
 * 在 `ws.onopen` 里同步调用，访问 localStorage 本身可能抛 SecurityError（站点数据被
 * 完全禁用）——必须兜住，否则 hello 永远发不出去、连接卡在 authenticating
 */
export function getClientId(): string {
  if (sessionClientId) return sessionClientId
  let stored: string | null = null
  try {
    stored = localStorage.getItem(CLIENT_ID_KEY)
  } catch {
    /* 存储被禁用：当作没有 */
  }
  if (stored && CLIENT_ID_RE.test(stored)) {
    sessionClientId = stored
    return stored
  }
  // uuid() 内含非安全上下文回退（局域直连 http://IP 下 randomUUID 不可用）
  const id = uuid().replace(/-/g, '')
  sessionClientId = id
  try {
    localStorage.setItem(CLIENT_ID_KEY, id)
  } catch {
    /* 隐私模式 / 存储配额满：落盘失败，本次页面会话内仍返回同一值 */
  }
  return id
}

/**
 * 为凭证所在站点申请持久化存储：浏览器豁免它在空间不足时的站点数据淘汰，
 * 避免「手机存储紧张 → 设备列表被清 → 必须回电脑旁重新扫码」。
 *
 * 适用范围有限，各分支都不能抛错：
 * - 仅安全上下文有 `navigator.storage`：局域直连的 http://IP:端口 页面下不存在 → unsupported
 * - `persist()` 由浏览器按站点使用情况自动判定，Chrome/Edge 不弹窗、Firefox 弹一次授权
 * - Safari 不支持或直接拒绝；用户手动「清除站点数据」、无痕模式不受此保护
 * 个别浏览器 `persist()` 可能永不返回：超时按 denied 处理，不挂起调用方
 */
export type PersistentStorageResult = 'granted' | 'denied' | 'unsupported'

const PERSIST_TIMEOUT_MS = 2000

export async function requestPersistentStorage(): Promise<PersistentStorageResult> {
  const storage = typeof navigator !== 'undefined' ? navigator.storage : undefined
  if (!storage || typeof storage.persist !== 'function') return 'unsupported'
  let timer: ReturnType<typeof setTimeout> | undefined
  try {
    const result = await Promise.race([
      storage.persist().then(ok => (ok ? 'granted' : 'denied')),
      new Promise<PersistentStorageResult>(resolve => {
        timer = setTimeout(() => resolve('denied'), PERSIST_TIMEOUT_MS)
      }),
    ])
    if (result !== 'granted') console.info('[cc-box] persistent storage not granted:', result)
    return result
  } catch {
    console.info('[cc-box] persistent storage request failed')
    return 'denied'
  } finally {
    clearTimeout(timer)
  }
}

/**
 * 旧单值 token 一次性迁移为列表条目（列表为空时执行；旧 key 保留不删，
 * 旧版前端回滚仍可读）。kind 按格式判定：v2 → relay，其余（LAN token）→ lan。
 */
export function migrateLegacyToken(origin: string): StoredDesktop | null {
  const legacy = localStorage.getItem(LEGACY_TOKEN_KEY)
  if (!legacy || parseList().length > 0) return null
  return addDesktop({
    kind: isRelayToken(legacy) ? 'relay' : 'lan',
    token: legacy,
    origin,
  })
}
