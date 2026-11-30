import { describe, it, expect, vi, beforeEach } from 'vitest'

describe('detectPlatform', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  // 按 UA 识别平台；Mac / Windows 同时置位对应的布尔标记
  it.each([
    ['Macintosh', 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', 'macos', 'isMac'],
    ['Windows', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 'windows', 'isWindows'],
    ['Linux', 'Mozilla/5.0 (X11; Linux x86_64)', 'linux', null],
    ['未知 UA', 'UnknownBrowser', 'unknown', null],
  ])('DetectPlatform_ByUA_001 %s', async (_, userAgent, expectedPlatform, flag) => {
    vi.stubGlobal('navigator', { userAgent })
    vi.resetModules()
    const mod = await import('@/utils/platform')
    expect(mod.platform).toBe(expectedPlatform)
    if (flag) expect(mod[flag]).toBe(true)
  })
})
