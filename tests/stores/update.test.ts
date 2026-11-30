import { describe, it, expect, beforeEach } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'
import { useUpdateStore } from '@/stores/update'

describe('update store', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  describe('historyDownloads', () => {
    // 下载 → 安装：增量更新不丢 savedPath；downloading 阶段的 progress 补丁保留 state
    it('HistoryDownload_DownloadToInstall_001', () => {
      const store = useUpdateStore()
      store.setHistoryDownload('1.0.17', { state: 'downloading', progress: 0, savedPath: '', message: '', error: '' })
      store.setHistoryDownload('1.0.17', { progress: 80, savedPath: 'C:\\Downloads\\c.exe' })
      expect(store.getHistoryDownload('1.0.17')).toMatchObject({ state: 'downloading', progress: 80 })

      store.setHistoryDownload('1.0.17', { state: 'installing', progress: 0, message: '正在安装' })
      expect(store.getHistoryDownload('1.0.17')).toMatchObject({ state: 'installing', savedPath: 'C:\\Downloads\\c.exe' })
    })
  })
})
