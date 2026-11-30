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

vi.mock('@/composables/useConfirm', () => ({
  uiConfirm: vi.fn(async () => true),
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

/** 两台已配对设备：第一台在线 */
const TWO_DEVICES = [
  { secret: 'a'.repeat(32), pairedAt: 1767225600000, lastSeenAt: 1767312000000, online: true },
  { secret: 'b'.repeat(32), pairedAt: 1767225600000, lastSeenAt: null, online: false },
]

const REMAINING = [TWO_DEVICES[1]]

describe('RemoteSection（设置-远程：控制面板 + 已配对设备列表）', () => {
  function mountSection() {
    return mount(RemoteSection, { attachTo: document.body })
  }

  function buttons(): HTMLButtonElement[] {
    return [...document.body.querySelectorAll('button')]
  }

  beforeEach(() => {
    mockT.mockClear()
    document.body.innerHTML = ''
  })

  // 开启远程成功 → 面板发 changed → 设备列表重新拉取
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

    const enableBtn = buttons().find(b => b.textContent?.includes('remoteEnable')) as HTMLButtonElement
    enableBtn.click()
    await flushPromises()

    expect(enableCalls).toBe(1)
    expect(listCalls).toBe(2)
    wrapper.unmount()
  })

  // 移除设备：确认 → remove_paired_device(secret) → 列表替换为返回值，页面不关闭
  it('RemoteSection_RemoveDeviceUpdatesList_002', async () => {
    let removedSecret = ''
    mockIPC((cmd, args) => {
      if (cmd === 'list_paired_devices') return TWO_DEVICES
      if (cmd === 'remove_paired_device') {
        removedSecret = String(args?.secret)
        return REMAINING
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
    expect(document.body.textContent).not.toContain('remoteDeviceOnline')
    expect(buttons().some(b => b.textContent?.includes('remoteDeviceRemove'))).toBe(true)
    wrapper.unmount()
  })
})
