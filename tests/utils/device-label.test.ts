import { describe, it, expect } from 'vitest'
import { deviceLabelFromUa, pairedDeviceDisplayNames, namesToMaterializeOnRemove } from '@/utils/device-label'

describe('deviceLabelFromUa', () => {
  // iPhone Safari：含 Chrome 类浏览器没有的 Version/Mobile 段
  it('DeviceLabel_IPhoneSafari_001', () => {
    expect(
      deviceLabelFromUa(
        'Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1',
      ),
    ).toBe('iPhone · Safari')
  })

  // Android Chrome：UA 同时含 Chrome 与 Safari，应取 Chrome
  it('DeviceLabel_AndroidChrome_002', () => {
    expect(
      deviceLabelFromUa(
        'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Mobile Safari/537.36',
      ),
    ).toBe('Android · Chrome')
  })

  // Windows Edge：UA 同时含 Chrome/Safari/Edg，应取 Edge
  it('DeviceLabel_WindowsEdge_003', () => {
    expect(
      deviceLabelFromUa(
        'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36 Edg/126.0.0.0',
      ),
    ).toBe('Windows · Edge')
  })

  // 微信内置浏览器优先于 Chrome（UA 同时含 MicroMessenger 与 Chrome）
  it('DeviceLabel_WeChat_004', () => {
    expect(
      deviceLabelFromUa(
        'Mozilla/5.0 (Linux; Android 13; 2211133C) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/116.0.0.0 Mobile Safari/537.36 XWEB/1160065 MMWEBSDK/20231202 MMWEBID/1234 MicroMessenger/8.0.47',
      ),
    ).toBe('Android · WeChat')
  })

  // iOS 上的 Chrome（CriOS）与 Mac Safari
  it('DeviceLabel_CriOSAndMac_005', () => {
    expect(deviceLabelFromUa('Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 CriOS/126.0 Mobile/15E148 Safari/604.1')).toBe('iPhone · Chrome')
    expect(deviceLabelFromUa('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Safari/605.1.15')).toBe('Mac · Safari')
  })

  // 未知/空 UA：不崩溃，给通用兜底
  it('DeviceLabel_Unknown_006', () => {
    expect(deviceLabelFromUa('')).toBe('Browser')
    expect(deviceLabelFromUa('curl/8.4.0')).toBe('Browser')
  })
})

describe('pairedDeviceDisplayNames', () => {
  const fallback = (i: number) => `设备 ${i}`

  // 优先级：手动名字 > 自动标签 > 兜底
  it('DeviceNames_Precedence_001', () => {
    expect(
      pairedDeviceDisplayNames(
        [
          { name: '我的手机', autoLabel: 'iPhone · Safari' },
          { name: null, autoLabel: 'Android · Chrome' },
          { name: '  ', autoLabel: null },
        ],
        fallback,
      ),
    ).toEqual(['我的手机', 'Android · Chrome', '设备 3'])
  })

  // 自动标签重名：追加序号；唯一的不加；手动名字不参与
  it('DeviceNames_DedupeAutoLabel_002', () => {
    expect(
      pairedDeviceDisplayNames(
        [
          { name: null, autoLabel: 'iPhone · Safari' },
          { name: null, autoLabel: 'iPhone · Safari' },
          { name: null, autoLabel: 'iPhone · Safari' },
          { name: null, autoLabel: 'Android · Chrome' },
          { name: 'iPhone · Safari', autoLabel: null },
        ],
        fallback,
      ),
    ).toEqual(['iPhone · Safari', 'iPhone · Safari 2', 'iPhone · Safari 3', 'Android · Chrome', 'iPhone · Safari'])
  })
})

describe('namesToMaterializeOnRemove', () => {
  const fallback = (i: number) => `设备 ${i}`

  // 优先级：手动名不动（null）；自动标签、重名后缀、占位名各取其显示名固化
  it('Materialize_Precedence_001', () => {
    const devices = [
      { name: '我的手机', autoLabel: 'iPhone · Safari' },
      { name: null, autoLabel: 'Android · Chrome' },
      { name: '  ', autoLabel: null },
    ]
    expect(namesToMaterializeOnRemove(devices, pairedDeviceDisplayNames(devices, fallback))).toEqual([
      null,
      'Android · Chrome',
      '设备 3',
    ])
  })

  // 删除重名组的第一个后，其余设备的名字仍与删除前显示一致（后缀/序号不消失）：
  // 物化名单在删除前按当前列表算，删除后 [Safari 2, 设备 3] 以手动名显示，不再漂移
  it('Materialize_StableAfterRemove_002', () => {
    const devices = [
      { name: null, autoLabel: 'iPhone · Safari' },
      { name: null, autoLabel: 'iPhone · Safari' },
      { name: null, autoLabel: null },
    ]
    const names = namesToMaterializeOnRemove(devices, pairedDeviceDisplayNames(devices, fallback))
    // 模拟删除第一台：剩余设备用物化名当手动名 → 显示名与删除前一致
    const remaining = devices.slice(1).map((d, i) => ({ ...d, name: names[i + 1] ?? d.name }))
    expect(pairedDeviceDisplayNames(remaining, fallback)).toEqual(['iPhone · Safari 2', '设备 3'])
  })

  // 空白显示名（对齐缺失）防回退为 null，不固化 undefined
  it('Materialize_MissingDisplayName_003', () => {
    const devices = [{ name: null, autoLabel: 'iPhone · Safari' }, { name: null, autoLabel: null }]
    expect(namesToMaterializeOnRemove(devices, ['iPhone · Safari'])).toEqual(['iPhone · Safari', null])
  })
})
