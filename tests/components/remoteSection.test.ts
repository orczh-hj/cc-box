import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { mockIPC } from '@tauri-apps/api/mocks'

// t 直接回 key，便于断言文案节点
const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT, locale: { value: 'zh' } }),
}))

// QR 生成与断言无关（jsdom 无 canvas），mock 掉
vi.mock('qrcode', () => ({
  default: { toDataURL: vi.fn(async () => 'data:image/png;base64,mock') },
}))

// 二次确认结果按用例切换（vi.mock 工厂不能引用普通外部变量）
const confirmMock = vi.hoisted(() => ({ ok: true, calls: [] as unknown[] }))
vi.mock('@/composables/useConfirm', () => ({
  uiConfirm: (...a: unknown[]) => {
    confirmMock.calls.push(a)
    return Promise.resolve(confirmMock.ok)
  },
}))

import RemoteSection from '@/components/settings/sections/RemoteSection.vue'

/** 远程未开启：面板显示「开启远程访问」按钮 */
const DISABLED_STATUS = {
  enabled: false,
  port: 8747,
  token: '',
  url: '',
  relayEnabled: true,
  relayConnected: true,
  relayPairUrl: '',
  relayPairCode: '',
  brokerConnected: true,
  legacyOwned: false,
  lanRunning: false,
  autostart: false,
}

/** 两台已配对设备：自动标签相同（验证重名加序号），第一台在线 */
const TWO_DEVICES = [
  { secret: 'a'.repeat(32), pairedAt: 1767225600000, lastSeenAt: 1767312000000, autoLabel: 'iPhone · Safari', name: null, online: true },
  { secret: 'b'.repeat(32), pairedAt: 1767225600000, lastSeenAt: null, autoLabel: 'iPhone · Safari', name: null, online: false },
]

const RENAMED = [{ ...TWO_DEVICES[0], name: '我的手机' }, TWO_DEVICES[1]]

const REMAINING = [TWO_DEVICES[1]]

describe('RemoteSection（设置-远程：总开关 + 已配对设备列表）', () => {
  function mountSection() {
    return mount(RemoteSection, { attachTo: document.body })
  }

  function buttons(): HTMLButtonElement[] {
    return [...document.body.querySelectorAll('button')]
  }

  beforeEach(() => {
    mockT.mockClear()
    document.body.innerHTML = ''
    confirmMock.ok = true
    confirmMock.calls = []
  })

  // 开启远程成功 → 列表重新拉取；失败时开关回弹为未勾选
  it('RemoteSection_EnableReloadsDevices_001', async () => {
    let listCalls = 0
    let enableCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'list_paired_devices') {
        listCalls++
        return TWO_DEVICES
      }
      if (cmd === 'set_remote_enabled') {
        enableCalls++
        return DISABLED_STATUS
      }
      if (cmd === 'get_remote_status') return DISABLED_STATUS
      return null
    })

    const wrapper = mountSection()
    await flushPromises()
    expect(listCalls).toBe(1)

    // 开启 = 勾选总开关
    const toggle = document.body.querySelector('input[type="checkbox"]') as HTMLInputElement
    expect(toggle.checked).toBe(false)
    toggle.checked = true
    toggle.dispatchEvent(new Event('change'))
    await flushPromises()

    expect(enableCalls).toBe(1)
    expect(listCalls).toBe(2)
    // 后端返回仍是未开启 → 开关回弹
    expect((document.body.querySelector('input[type="checkbox"]') as HTMLInputElement).checked).toBe(false)
    wrapper.unmount()
  })

  // 移除设备：确认 → remove_paired_device(secret) → 列表替换为返回值，页面不关闭；
  // 其余无手动名设备的当前显示名固化为手动名（物化），删除后名字不漂移
  it('RemoteSection_RemoveDeviceUpdatesList_002', async () => {
    let removedSecret = ''
    const renameCalls: { secret?: unknown; name?: unknown }[] = []
    // 删除第一台后剩余设备 b：物化名 = 删除前显示名「iPhone · Safari 2」
    const MATERIALIZED = [{ ...TWO_DEVICES[1], name: 'iPhone · Safari 2' }]
    mockIPC((cmd, args) => {
      if (cmd === 'list_paired_devices') return TWO_DEVICES
      if (cmd === 'remove_paired_device') {
        removedSecret = String((args as { secret?: unknown } | undefined)?.secret)
        return REMAINING
      }
      if (cmd === 'rename_paired_device') {
        renameCalls.push(args as { secret?: unknown; name?: unknown })
        return MATERIALIZED
      }
      if (cmd === 'get_remote_status') return DISABLED_STATUS
      return null
    })

    const wrapper = mountSection()
    await flushPromises()
    expect(document.body.textContent).toContain('remoteDeviceOnline')

    const removeBtn = buttons().find(b => b.textContent?.includes('remoteDeviceRemove')) as HTMLButtonElement
    removeBtn.click()
    await flushPromises()

    expect(removedSecret).toBe('a'.repeat(32))
    // 物化：删除前显示名「iPhone · Safari 2」固化为设备 b 的手动名；被删设备不物化
    expect(renameCalls).toEqual([{ secret: 'b'.repeat(32), name: 'iPhone · Safari 2' }])
    expect(document.body.textContent).not.toContain('remoteDeviceOnline')
    expect(buttons().some(b => b.textContent?.includes('remoteDeviceRemove'))).toBe(true)
    // 删除后剩余设备仍显示「iPhone · Safari 2」（不因重名消失而丢后缀）
    expect(buttons().filter(b => b.classList.contains('device-name')).map(b => b.textContent?.trim()))
      .toEqual(['iPhone · Safari 2'])
    // 破坏性操作：经统一确认框，且标为 danger
    expect(confirmMock.calls).toEqual([['remoteDeviceRemoveConfirm', { danger: true }]])
    wrapper.unmount()
  })

  // 移除设备：二次确认框里取消 → 不调 remove_paired_device，设备原样保留
  it('RemoteSection_RemoveCancelKeepsDevice_005', async () => {
    confirmMock.ok = false
    let removeCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'list_paired_devices') return TWO_DEVICES
      if (cmd === 'remove_paired_device') {
        removeCalls++
        return REMAINING
      }
      if (cmd === 'get_remote_status') return DISABLED_STATUS
      return null
    })

    const wrapper = mountSection()
    await flushPromises()

    const removeBtn = buttons().find(b => b.textContent?.includes('remoteDeviceRemove')) as HTMLButtonElement
    removeBtn.click()
    await flushPromises()

    expect(confirmMock.calls).toHaveLength(1)
    expect(removeCalls).toBe(0)
    expect(buttons().filter(b => b.classList.contains('device-name'))).toHaveLength(2)
    wrapper.unmount()
  })

  // 自动标签重名加序号；点设备名就地改名为「我的手机」→ rename_paired_device → 列表替换；
  // 另一台的当前显示名「iPhone · Safari 2」固化为手动名（改名后不漂移）
  it('RemoteSection_RenameDevice_003', async () => {
    const renameCalls: { secret?: unknown; name?: unknown }[] = []
    let renameCount = 0
    mockIPC((cmd, args) => {
      if (cmd === 'list_paired_devices') return TWO_DEVICES
      if (cmd === 'rename_paired_device') {
        renameCalls.push(args as { secret?: unknown; name?: unknown })
        renameCount++
        // 第一次是用户改名，第二次是物化设备 b（后端返回完整列表）
        return renameCount === 1 ? RENAMED : [RENAMED[0], { ...TWO_DEVICES[1], name: 'iPhone · Safari 2' }]
      }
      if (cmd === 'get_remote_status') return DISABLED_STATUS
      return null
    })

    const wrapper = mountSection()
    await flushPromises()
    const nameBtns = buttons().filter(b => b.classList.contains('device-name'))
    expect(nameBtns.map(b => b.textContent?.trim())).toEqual(['iPhone · Safari', 'iPhone · Safari 2'])

    nameBtns[0].click()
    await flushPromises()
    const input = document.body.querySelector('input.name-input') as HTMLInputElement
    expect(input).toBeTruthy()
    // 进入编辑即聚焦并全选（v-for 内须用函数 ref，字符串 ref 会拿到数组导致不聚焦）
    expect(document.activeElement).toBe(input)
    expect(input.selectionStart).toBe(0)
    expect(input.selectionEnd).toBe('iPhone · Safari'.length)
    // 预填的是当前显示名
    expect(input.value).toBe('iPhone · Safari')

    input.value = '  我的手机 '
    input.dispatchEvent(new Event('input'))
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }))
    await flushPromises()

    // 第一次：用户改名；第二次：物化另一台为改名前的显示名
    expect(renameCalls).toEqual([
      { secret: 'a'.repeat(32), name: '我的手机' },
      { secret: 'b'.repeat(32), name: 'iPhone · Safari 2' },
    ])
    expect(document.body.querySelector('input.name-input')).toBeNull()
    const after = buttons().filter(b => b.classList.contains('device-name'))
    // 手动名字优先；另一台保持改名前显示的「iPhone · Safari 2」，不因重名消失丢后缀
    expect(after.map(b => b.textContent?.trim())).toEqual(['我的手机', 'iPhone · Safari 2'])
    wrapper.unmount()
  })

  // 拉取在途时又来了刷新请求（设备上线事件）：不被吞掉，在途结束后补拉一次，
  // 拿到最新的在线状态
  it('RemoteSection_LoadInFlightThenReload_004', async () => {
    let resolveFirst: (v: unknown) => void = () => {}
    let listCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'list_paired_devices') {
        listCalls++
        // 第一次挂起，模拟在途
        if (listCalls === 1) return new Promise(resolve => { resolveFirst = resolve })
        return RENAMED
      }
      if (cmd === 'get_remote_status') return DISABLED_STATUS
      return null
    })

    const wrapper = mountSection()
    await flushPromises()
    expect(listCalls).toBe(1)

    // 在途期间触发一次刷新（走开关开启 → changed 回调）
    const toggle = document.body.querySelector('input[type="checkbox"]') as HTMLInputElement
    mockIPC((cmd) => {
      if (cmd === 'list_paired_devices') {
        listCalls++
        if (listCalls === 1) return new Promise(resolve => { resolveFirst = resolve })
        return RENAMED
      }
      if (cmd === 'set_remote_enabled') return DISABLED_STATUS
      if (cmd === 'get_remote_status') return DISABLED_STATUS
      return null
    })
    toggle.checked = true
    toggle.dispatchEvent(new Event('change'))
    await flushPromises()
    // 被标记为待补拉，尚未发起第二次
    expect(listCalls).toBe(1)

    resolveFirst(TWO_DEVICES)
    await flushPromises()
    expect(listCalls).toBe(2)
    expect(buttons().filter(b => b.classList.contains('device-name')).map(b => b.textContent?.trim()))
      .toEqual(['我的手机', 'iPhone · Safari'])
    wrapper.unmount()
  })
})
