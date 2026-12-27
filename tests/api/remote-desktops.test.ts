/**
 * 设备列表存储（remote-desktops.ts）单元测试
 *
 * 多实例远程架构：手机按「设备」保存凭证（一台电脑一条目）。
 * 覆盖：token 形态判定、去重键、upsert 更新、失效标记回填、LRU 上限、
 * 旧单值 key 一次性迁移（保留不删，回滚兼容）。
 */
import { describe, it, expect, beforeEach, vi } from 'vitest'
import {
  addDesktop,
  adoptDeviceCode,
  deviceIdOf,
  desktopIdOf,
  getClientId,
  getDesktop,
  isRelayToken,
  listDesktops,
  migrateLegacyToken,
  removeDesktop,
  touchDesktop,
  LEGACY_TOKEN_KEY,
} from '@/api/remote-desktops'

const RELAY_TOKEN = 'f81d4fae7dec11d0a76500a0c91e6bf6.a3bb189e8f14ca27169d9a391f98a3ab'
const LAN_TOKEN = '4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e'

describe('StoredDesktops 设备列表存储', () => {
  beforeEach(() => {
    localStorage.clear()
  })

  // ==================== token 形态判定 ====================

  it('StoredDesktops_RelayToken判定_001', () => {
    // v2 中继 token：两段 32 hex
    expect(isRelayToken(RELAY_TOKEN)).toBe(true)
    // LAN 静态 token（64 hex 无点）/ v1 历史格式 / 任意串
    expect(isRelayToken(LAN_TOKEN)).toBe(false)
    expect(isRelayToken('abc')).toBe(false)
    expect(isRelayToken('x.y')).toBe(false)
  })

  it('StoredDesktops_DeviceId提取_002', () => {
    // v2 取 `.` 前缀；无点格式取整串
    expect(deviceIdOf(RELAY_TOKEN)).toBe('f81d4fae7dec11d0a76500a0c91e6bf6')
    expect(deviceIdOf(LAN_TOKEN)).toBe(LAN_TOKEN)
  })

  it('StoredDesktops_去重键_003', () => {
    // 同设备同端口重扫（secret 轮换）→ 同键（键取 deviceId 前缀）；不同端口 → 不同键
    const rotated = 'f81d4fae7dec11d0a76500a0c91e6bf6.0123456789abcdef0123456789abcdef'
    const a = desktopIdOf('http://192.168.1.5:8747', RELAY_TOKEN)
    const b = desktopIdOf('http://192.168.1.5:8747/', rotated)
    const c = desktopIdOf('http://192.168.1.5:8748', RELAY_TOKEN)
    expect(a).toBe(b)
    expect(a).not.toBe(c)
  })

  // ==================== addDesktop upsert ====================

  it('StoredDesktops_新增与去重更新_004', () => {
    const d1 = addDesktop({ kind: 'relay', token: RELAY_TOKEN, origin: 'https://orczh.top:8800' })
    expect(listDesktops()).toHaveLength(1)
    expect(d1.kind).toBe('relay')

    // 同设备重扫（secret 轮换）：token 更新、条目不重复、invalid 清除
    touchDesktop(d1.id, { invalid: true })
    const newToken = 'f81d4fae7dec11d0a76500a0c91e6bf6.0123456789abcdef0123456789abcdef'
    const d2 = addDesktop({ kind: 'relay', token: newToken, origin: 'https://orczh.top:8800/' })
    expect(d2.id).toBe(d1.id)
    expect(d2.token).toBe(newToken)
    expect(d2.invalid).toBeFalsy()
    expect(listDesktops()).toHaveLength(1)
    // 被换掉的旧凭证记下来：建连时告诉桌面「我替换了它」，桌面移除旧的已配对条目
    // （否则每次重扫，「设置-远程」里就多一条同名的设备）
    expect(d2.replaces).toBe('a3bb189e8f14ca27169d9a391f98a3ab')
  })

  // token 没变（重连 / 重新打开同一凭证）：不产生 replaces
  it('StoredDesktops_同token重存不记replaces_010', () => {
    const d = addDesktop({ kind: 'relay', token: RELAY_TOKEN, origin: 'https://orczh.top:8800' })
    const again = addDesktop({ kind: 'relay', token: RELAY_TOKEN, origin: 'https://orczh.top:8800' })
    expect(again.id).toBe(d.id)
    expect(again.replaces).toBeUndefined()
    // LAN 静态 token 不是配对凭证，不参与
    const lan = addDesktop({ kind: 'lan', token: LAN_TOKEN, origin: 'http://192.168.1.5:8747' })
    addDesktop({ kind: 'lan', token: LAN_TOKEN.slice(0, 62) + 'ff', origin: 'http://192.168.1.5:8747' })
    expect(getDesktop(lan.id)?.replaces).toBeUndefined()
  })

  it('StoredDesktops_hello回填名称与失效标记_005', () => {
    const d = addDesktop({ kind: 'lan', token: LAN_TOKEN, origin: 'http://192.168.1.5:8747' })
    touchDesktop(d.id, { name: 'DESKTOP-ABC' })
    // hello 认证失败 → 列表里标失效（角标依据）
    touchDesktop(d.id, { invalid: true })
    expect(getDesktop(d.id)?.invalid).toBe(true)
    // 重连成功（hello.ok 回填名称）→ 失效角标消失，设备名保留
    touchDesktop(d.id, { name: 'DESKTOP-ABC', invalid: false })
    expect(getDesktop(d.id)?.invalid).toBe(false)
    expect(getDesktop(d.id)?.name).toBe('DESKTOP-ABC')
  })

  it('StoredDesktops_LRU上限淘汰最旧_006', () => {
    for (let i = 0; i < 12; i++) {
      addDesktop({ kind: 'lan', token: `${LAN_TOKEN.slice(0, 60)}${i}`, origin: `http://192.168.1.5:874${i}` })
    }
    expect(listDesktops().length).toBeLessThanOrEqual(10)
    // 最后加入的（最新使用）必然在列
    const ids = listDesktops().map(d => d.id)
    expect(ids).toContain(desktopIdOf('http://192.168.1.5:87411', `${LAN_TOKEN.slice(0, 60)}11`))
  })

  it('StoredDesktops_删除条目_007', () => {
    const d = addDesktop({ kind: 'relay', token: RELAY_TOKEN, origin: 'https://orczh.top:8800' })
    removeDesktop(d.id)
    expect(listDesktops()).toHaveLength(0)
    // 幂等
    removeDesktop(d.id)
  })

  it('StoredDesktops_损坏数据容错_008', () => {
    localStorage.setItem('ccbox-desktops', '{broken json')
    expect(listDesktops()).toEqual([])
    // 容错后可正常写入
    addDesktop({ kind: 'lan', token: LAN_TOKEN, origin: 'http://192.168.1.5:8747' })
    expect(listDesktops()).toHaveLength(1)
  })

  // ==================== 旧单值迁移 ====================

  // 旧单值 key 迁移：按 token 形态判定 relay / lan，origin 取传入值
  it.each([
    ['v2 中继 token → relay', RELAY_TOKEN, 'https://orczh.top:8800', 'relay'],
    ['LAN 静态 token → lan', LAN_TOKEN, 'http://192.168.1.5:8747', 'lan'],
  ])('StoredDesktops_旧token迁移_009（%s）', (_label, token, origin, kind) => {
    localStorage.setItem(LEGACY_TOKEN_KEY, token)
    const d = migrateLegacyToken(origin)
    expect(d?.kind).toBe(kind)
    expect(d?.token).toBe(token)
    expect(d?.origin).toBe(origin)
    // 旧 key 保留不删（回滚兼容：旧版前端仍可读）
    expect(localStorage.getItem(LEGACY_TOKEN_KEY)).toBe(token)
    // 二次迁移不重复（列表非空）
    expect(migrateLegacyToken(origin)).toBeNull()
    expect(listDesktops()).toHaveLength(1)
  })

  // ==================== 设备码（同一台电脑识别） ====================

  // 刷新密钥换了 device_id（条目键变）但设备码不变：同 origin 的旧条目应被新条目取代；
  // 别的 origin 下设备码相同的条目、没有设备码的旧条目不受影响
  it('StoredDesktops_设备码替换同机旧条目_011', () => {
    const code = 'abcdef0123456789abcdef0123456789'
    const oldId = 'a'.repeat(32) + '.' + '1'.repeat(32)
    const newId = 'b'.repeat(32) + '.' + '2'.repeat(32)
    const relay = 'https://orczh.top:8800'
    const a = addDesktop({ kind: 'relay', token: oldId, origin: relay + '/' })
    touchDesktop(a.id, { deviceCode: code })
    const b = addDesktop({ kind: 'relay', token: 'c'.repeat(32) + '.' + '3'.repeat(32), origin: 'https://other.example' })
    touchDesktop(b.id, { deviceCode: code })
    const c = addDesktop({ kind: 'relay', token: 'd'.repeat(32) + '.' + '4'.repeat(32), origin: relay })
    const d = addDesktop({ kind: 'relay', token: newId, origin: relay })

    adoptDeviceCode(relay, code, d.id)

    const ids = listDesktops().map(x => x.id)
    expect(ids).toHaveLength(3)
    expect(ids).not.toContain(a.id)
    expect(ids).toEqual(expect.arrayContaining([b.id, c.id, d.id]))
    expect(getDesktop(d.id)?.deviceCode).toBe(code)
  })

  // ==================== 本机稳定身份 ====================

  // 损坏的值（非 32 hex）不沿用，重新生成并落盘；生成后与设备列表分离：
  // 列表被清空 / 删除后身份仍在（桌面合并重复条目依赖它）
  it('StoredDesktops_本机身份稳定且独立于设备列表_012', () => {
    localStorage.setItem('ccbox-client-id', 'garbage')
    const id = getClientId()
    expect(id).toMatch(/^[0-9a-f]{32}$/)
    expect(localStorage.getItem('ccbox-client-id')).toBe(id)

    const a = addDesktop({ kind: 'relay', token: RELAY_TOKEN, origin: 'https://orczh.top:8800' })
    removeDesktop(a.id)
    expect(listDesktops()).toHaveLength(0)
    expect(getClientId()).toBe(id)
  })

  // 站点数据被浏览器完全禁用：访问 localStorage 本身就抛 SecurityError。getClientId 在
  // ws.onopen 里同步调用，抛错会让 hello 永远发不出去；且本次页面会话内每次调用要返回
  // 同一值——否则每次 hello 都是新随机数，桌面端每次重连都要写一遍配置
  it('StoredDesktops_存储被禁用时不抛错且会话内稳定_013', async () => {
    vi.resetModules()
    const getItem = vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new DOMException('The operation is insecure.', 'SecurityError')
    })
    const setItem = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new DOMException('The operation is insecure.', 'SecurityError')
    })
    try {
      const fresh = await import('@/api/remote-desktops')
      const id = fresh.getClientId()
      expect(id).toMatch(/^[0-9a-f]{32}$/)
      expect(fresh.getClientId()).toBe(id)
    } finally {
      getItem.mockRestore()
      setItem.mockRestore()
    }
  })
})
