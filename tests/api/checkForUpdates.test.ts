import { describe, it, expect, vi, beforeEach } from 'vitest'

// Mock @tauri-apps/plugin-updater 的 check 函数
const mockCheck = vi.fn()
vi.mock('@tauri-apps/plugin-updater', () => ({
  check: (...args: unknown[]) => mockCheck(...args),
}))

// 模拟 __APP_VERSION__
vi.stubGlobal('__APP_VERSION__', '0.8.0')

import { checkForUpdates } from '@/api/tauri'

describe('checkForUpdates 返回值', () => {
  beforeEach(() => {
    mockCheck.mockReset()
  })

  // update.body 为 undefined 时，releaseNotes 降级为空字符串
  it('CheckForUpdates_NoBody_001', async () => {
    mockCheck.mockResolvedValue({
      version: '1.0.0',
      body: undefined,
      currentVersion: '0.8.0',
    })
    const result = await checkForUpdates()
    expect(result.hasUpdate).toBe(true)
    expect(result.releaseNotes).toBe('')
  })
})
