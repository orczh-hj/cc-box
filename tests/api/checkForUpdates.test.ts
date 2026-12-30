import { describe, it, expect, vi, beforeEach } from 'vitest'

// Mock @tauri-apps/plugin-updater 的 check 函数
const mockCheck = vi.fn()
vi.mock('@tauri-apps/plugin-updater', () => ({
  check: (...args: unknown[]) => mockCheck(...args),
}))

// 模拟 __APP_VERSION__
vi.stubGlobal('__APP_VERSION__', '0.17.30')

import { checkForUpdates } from '@/api/tauri'

// fetch mock:按 URL 路径里的版本号返回 notes;未登记的版本 → 404(跳号)。返回 spy 供断言调用次数
function mockNotesFiles(table: Record<string, string>) {
  const spy = vi.fn(async (url: string) => {
    const m = /notes\/([\d.]+)\.json$/.exec(String(url))
    if (!m || !(m[1] in table)) return { ok: false, status: 404, text: async () => '' }
    return { ok: true, status: 200, text: async () => table[m[1]] }
  })
  vi.stubGlobal('fetch', spy)
  return spy
}

describe('checkForUpdates 返回值', () => {
  beforeEach(() => {
    mockCheck.mockReset()
    vi.unstubAllGlobals()
    vi.stubGlobal('__APP_VERSION__', '0.17.30')
  })

  // update.body 为 undefined 时,releaseNotes 降级为空字符串
  it('CheckForUpdates_NoBody_001', async () => {
    mockCheck.mockResolvedValue({ version: '1.0.0', body: undefined, currentVersion: '0.17.30' })
    const result = await checkForUpdates()
    expect(result.hasUpdate).toBe(true)
    expect(result.releaseNotes).toBe('')
  })

  // 没有更新:不发任何 notes 请求,releaseNotes 为空
  it('CheckForUpdates_NoUpdate_002', async () => {
    const f = vi.fn()
    vi.stubGlobal('fetch', f)
    mockCheck.mockResolvedValue(null)
    const result = await checkForUpdates()
    expect(result.hasUpdate).toBe(false)
    expect(result.releaseNotes).toBe('')
    expect(f).not.toHaveBeenCalled()
  })

  // 累加 note:用户在 0.17.30、最新 0.17.32 → 拉 0.17.31/0.17.32 两文件,最新在前,各带版本标题
  it('CheckForUpdates_Accumulated_003', async () => {
    const f = mockNotesFiles({ '0.17.31': '- 修好 B', '0.17.32': '- 修好 A' })
    mockCheck.mockResolvedValue({ version: '0.17.32', body: '- 修好 A', currentVersion: '0.17.30' })
    const result = await checkForUpdates()
    expect(result.releaseNotes).toBe('### 0.17.32\n\n- 修好 A\n\n### 0.17.31\n\n- 修好 B')
    expect(f).toHaveBeenCalledTimes(2)
  })

  // 跳号:0.17.32 文件不存在(404)→ 跳过,只用拉到的那段;全部 404 → 回退 body
  it('CheckForUpdates_AccumulatedSkip404_004', async () => {
    mockNotesFiles({ '0.17.31': '- 修好 B' })
    mockCheck.mockResolvedValue({ version: '0.17.32', body: '- 最新 body', currentVersion: '0.17.30' })
    expect((await checkForUpdates()).releaseNotes).toBe('### 0.17.31\n\n- 修好 B')

    mockNotesFiles({})
    expect((await checkForUpdates()).releaseNotes).toBe('- 最新 body')
  })

  // fetch 整体不可用(抛错)→ 回退 body,检查更新本身不失败
  it('CheckForUpdates_AccumulatedFetchThrows_005', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('network') }))
    mockCheck.mockResolvedValue({ version: '0.17.32', body: '- 最新 body', currentVersion: '0.17.30' })
    const result = await checkForUpdates()
    expect(result.hasUpdate).toBe(true)
    expect(result.releaseNotes).toBe('- 最新 body')
  })
})
