import { describe, it, expect } from 'vitest'
import { isWeChat } from '@/utils/ua'

describe('UA 检测', () => {
  // UA 含 MicroMessenger 即为微信内置浏览器，普通浏览器不是
  it.each([
    ['微信 Android', 'Mozilla/5.0 (Linux; Android 13) AppleWebKit/537.36 MicroMessenger/8.0.44', true],
    ['微信 iOS', 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) MicroMessenger/8.0.42', true],
    ['普通浏览器', 'Mozilla/5.0 (Linux; Android 13) AppleWebKit/537.36 Chrome/120.0 Mobile Safari/537.36', false],
  ])('Ua_IsWeChat_1 %s', (_, ua, expected) => {
    expect(isWeChat(ua)).toBe(expected)
  })
})
