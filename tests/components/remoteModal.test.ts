import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { mockIPC } from '@tauri-apps/api/mocks'

// t 直接回 key，便于断言文案节点
const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT }),
}))

// QR 生成与断言无关（jsdom 无 canvas），mock 掉
vi.mock('qrcode', () => ({
  default: { toDataURL: vi.fn(async () => 'data:image/png;base64,mock') },
}))

import RemoteModal from '@/components/RemoteModal.vue'

/** 直连已启用、中继未配置的典型初始状态 */
const LAN_STATUS = {
  enabled: true,
  port: 8747,
  token: 'abc',
  url: 'http://192.168.1.2:8747/#token=abc',
  relayEnabled: false,
  relayConnected: false,
  relayPairUrl: '',
  relayPairCode: '',
  brokerConnected: true,
  legacyOwned: false,
  lanRunning: true,
  autostart: false,
}

/** 中继已启用、配对码未就绪的状态 */
const RELAY_PENDING = {
  ...LAN_STATUS,
  relayEnabled: true,
  relayConnected: false,
}

/** 中继已就绪（配对码生成） */
const RELAY_READY = {
  ...LAN_STATUS,
  relayEnabled: true,
  relayConnected: true,
  relayPairUrl: 'https://cc.orczh.top/#pair=584744A5',
  relayPairCode: '584744A5',
}

describe('RemoteModal（统一扫码：默认公网中继 + 局域访问复选框）', () => {
  /** 内容经 Teleport 渲染到 body：attachTo + 读 document.body */
  function mountModal() {
    return mount(RemoteModal, {
      props: { visible: true },
      attachTo: document.body,
    })
  }

  function bodyText() {
    return document.body.textContent ?? ''
  }

  beforeEach(() => {
    mockT.mockClear()
    document.body.innerHTML = ''
  })

  // 中继未启用（无环境变量/config）→ 默认即局域直连视图
  it('RemoteModal_NoRelayFallbackLan_001', async () => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return LAN_STATUS
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    const text = bodyText()
    expect(text).toContain('192.168.1.2')
    expect(text).toContain('remoteQrHint')
    wrapper.unmount()
  })

  // 中继已就绪：默认视图显示配对提示与中继 URL
  it('RemoteModal_RelayReadyDefaultView_002', async () => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return RELAY_READY
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    // 默认公网中继视图：配对提示 + 中继配对 URL 可见；局域 URL 不显示
    const text = bodyText()
    expect(text).toContain('remoteRelayPairHint')
    expect(text).toContain('https://cc.orczh.top/#pair=584744A5')
    expect(text).not.toContain('192.168.1.2')
    // 「更新连接码」与「刷新密钥」按钮可见
    expect(text).toContain('remoteRefreshPair')
    expect(text).toContain('remoteRotateSecret')
    wrapper.unmount()
  })

  // 勾选"局域访问" → 切换为局域直连 URL 与 Wi-Fi 提示
  it('RemoteModal_LanToggle_003', async () => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return RELAY_READY
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    expect(bodyText()).toContain('cc.orczh.top')

    const checkbox = document.body.querySelector('.lan-toggle input[type="checkbox"]') as HTMLInputElement
    expect(checkbox.checked).toBe(false)
    checkbox.click()
    await flushPromises()

    const text = bodyText()
    expect(text).toContain('192.168.1.2')
    expect(text).toContain('remoteQrHint')
    expect(text).not.toContain('cc.orczh.top/#pair')
    wrapper.unmount()
  })

  // relay 已启用但配对码为空/过期：切到中继视图后仍可点“更新连接码”
  it('RemoteModal_RelayEnabledNoCode_CanRefresh_017', async () => {
    let refreshCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') {
        return { ...LAN_STATUS, relayEnabled: true, relayPairUrl: '', relayPairCode: '' }
      }
      if (cmd === 'refresh_relay_pair_code') {
        refreshCalls++
        return RELAY_READY
      }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    // 默认即中继视图（无中继码也保底）："更新连接码"按钮可用，点击即向后端申请新码
    const btn = [...document.body.querySelectorAll('button')]
      .find(b => b.textContent?.includes('remoteRefreshPair')) as HTMLButtonElement
    expect(btn).toBeTruthy()
    expect(btn.disabled).toBe(false)
    btn.click()
    await flushPromises()

    expect(refreshCalls).toBe(1)
    // 返回的新配对码上屏
    expect(bodyText()).toContain('https://cc.orczh.top/#pair=584744A5')
    wrapper.unmount()
  })

  // 旧版占用入口：明确警告，隐藏二维码/更新/轮换，保留停止
  it('RemoteModal_LegacyOwned_015', async () => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') {
        return { ...LAN_STATUS, legacyOwned: true, url: '', lanRunning: false }
      }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    const text = bodyText()
    expect(text).toContain('remoteLegacyOwned')
    expect(text).not.toContain('192.168.1.2')
    expect(text).not.toContain('remoteRefreshPair')
    expect(text).not.toContain('remoteRotateSecret')
    expect(text).toContain('remoteStop')
    wrapper.unmount()
  })

  // 已开启但 Broker 尚未连上：显示启动中与重试
  it('RemoteModal_BrokerStarting_016', async () => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') {
        return { ...LAN_STATUS, brokerConnected: false, role: 'starting', running: false }
      }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    const text = bodyText()
    expect(text).toContain('remoteBrokerStarting')
    expect(text).toContain('remoteBrokerRetry')
    wrapper.unmount()
  })

  // 显式开启：面板打开只查状态不自动启动（安全阻断）；点开启按钮才调
  // set_remote_enabled 并显示二维码
  it('RemoteModal_ExplicitEnable_006', async () => {
    let enableCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') {
        // 首次查询未开启；开启后返回运行态
        return enableCalls === 0
          ? { ...LAN_STATUS, enabled: false, running: false }
          : LAN_STATUS
      }
      if (cmd === 'set_remote_enabled') { enableCalls++; return LAN_STATUS }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    // 打开面板：未自动开启，显示提示与开启按钮
    expect(enableCalls).toBe(0)
    let text = bodyText()
    expect(text).toContain('remoteEnableHint')
    expect(text).not.toContain('192.168.1.2')

    const btn = document.body.querySelector('.enable-btn') as HTMLButtonElement
    btn.click()
    await flushPromises()

    expect(enableCalls).toBe(1)
    text = bodyText()
    expect(text).toContain('192.168.1.2')
    expect(text).toContain('remoteStop')
    wrapper.unmount()
  })

  // 停止远程：点击停止 → set_remote_enabled(false) → 面板关闭（安全阻断闭环，
  // 后端联动断开中继连接）
  it('RemoteModal_StopRemote_007', async () => {
    let stopCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return LAN_STATUS
      if (cmd === 'set_remote_enabled') {
        stopCalls++
        return { ...LAN_STATUS, running: false }
      }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    const stopBtn = [...document.body.querySelectorAll('button')]
      .find(b => b.textContent?.includes('remoteStop')) as HTMLButtonElement
    stopBtn.click()
    await flushPromises()

    expect(stopCalls).toBe(1)
    expect(wrapper.emitted('close')).toBeTruthy()
    wrapper.unmount()
  })

  // 配对码一次性：设备 A 消费后，手动「更新连接码」为设备 B 重申新码——
  // 点击按钮 → refresh_relay_pair_code → 新码 URL/二维码替换旧码
  it('RemoteModal_RefreshPairCode_008', async () => {
    const RELAY_READY_B = {
      ...RELAY_READY,
      relayPairUrl: 'https://cc.orczh.top/#pair=99AABBCC',
      relayPairCode: '99AABBCC',
    }
    let refreshCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return RELAY_READY
      if (cmd === 'refresh_relay_pair_code') {
        refreshCalls++
        return RELAY_READY_B
      }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    expect(bodyText()).toContain('584744A5')
    const btn = [...document.body.querySelectorAll('button')]
      .find(b => b.textContent?.includes('remoteRefreshPair')) as HTMLButtonElement
    expect(btn).toBeTruthy()

    btn.click()
    await flushPromises()

    expect(refreshCalls).toBe(1)
    const text = bodyText()
    expect(text).toContain('99AABBCC')
    expect(text).not.toContain('584744A5')
    wrapper.unmount()
  })

  // 更新失败（中继未连接/超时）→ 显示错误，不更新已展示的码
  it('RemoteModal_RefreshPairCodeError_009', async () => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return RELAY_READY
      if (cmd === 'refresh_relay_pair_code') {
        throw new Error('relay not connected')
      }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    const btn = [...document.body.querySelectorAll('button')]
      .find(b => b.textContent?.includes('remoteRefreshPair')) as HTMLButtonElement
    btn.click()
    await flushPromises()

    const text = bodyText()
    expect(text).toContain('relay not connected')
    // 旧码保持展示（未被清空）
    expect(text).toContain('584744A5')
    wrapper.unmount()
  })

  // 中继启用但配对码未就绪：无论局域服务是否在跑，默认都必须停在中继视图，
  // 不得因为中继未就绪就保底展示局域访问码
  it.each([
    ['lanRunning', RELAY_PENDING, 'remoteRelayConnecting'],
    ['lanDown', { ...RELAY_PENDING, lanRunning: false, url: '' }, 'remoteRelayPairHint'],
  ])('RemoteModal_RelayPendingStaysRelay_%s', async (_name, status, relayText) => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return status
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    const text = bodyText()
    expect(text).toContain(relayText)
    expect(text).not.toContain('192.168.1.2')
    expect(text).not.toContain('remoteQrHint')
    wrapper.unmount()
  })

  // 待就绪态（中继启用、码未出）但局域服务在跑：勾选「局域访问」后切到局域视图
  it('RemoteModal_RelayPendingLanToggle_005', async () => {
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return RELAY_PENDING
      return null
    })

    const wrapper = mountModal()
    await flushPromises()
    expect(bodyText()).toContain('remoteRelayConnecting')

    const checkbox = document.body.querySelector('.lan-toggle input[type="checkbox"]') as HTMLInputElement
    expect(checkbox.disabled).toBe(false)
    checkbox.click()
    await flushPromises()

    const text = bodyText()
    expect(text).toContain('192.168.1.2')
    expect(text).toContain('remoteQrHint')
    expect(text).not.toContain('remoteRelayConnecting')
    wrapper.unmount()
  })

  // 刷新密钥两段式：首次点击仅进入待确认（不调后端、按钮转确认文案），
  // 再次点击才调 rotate_remote_secret 并以返回状态刷新面板
  it('RemoteModal_RotateSecretTwoStep_011', async () => {
    const ROTATED = {
      ...RELAY_READY,
      relayPairUrl: 'https://cc.orczh.top/#pair=NEWCODE1',
      relayPairCode: 'NEWCODE1',
    }
    let rotateCalls = 0
    mockIPC((cmd) => {
      if (cmd === 'get_remote_status') return RELAY_READY
      if (cmd === 'rotate_remote_secret') {
        rotateCalls++
        return ROTATED
      }
      return null
    })

    const wrapper = mountModal()
    await flushPromises()

    const btn = [...document.body.querySelectorAll('button')]
      .find(b => b.textContent?.includes('remoteRotateSecret')) as HTMLButtonElement
    expect(btn).toBeTruthy()

    // 第一次点击：仅待确认，后端未被调用
    btn.click()
    await flushPromises()
    expect(rotateCalls).toBe(0)
    expect(bodyText()).toContain('remoteRotateConfirm')

    // 第二次点击：执行轮换，面板展示新配对码
    btn.click()
    await flushPromises()
    expect(rotateCalls).toBe(1)
    expect(bodyText()).toContain('NEWCODE1')
    expect(bodyText()).not.toContain('584744A5')
    wrapper.unmount()
  })
})
