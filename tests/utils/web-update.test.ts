import { describe, expect, it } from 'vitest'
import { bundleChanged, loadedBundle } from '@/utils/web-update'

// 入口 bundle 是 Vite 内容哈希：部署后文件名必变。真值 = 哈希相同即同一构建，
// 不同即新部署；任一侧取不到 hash 不能 reload（否则非 Vite 产物 / 错误会刷屏重载）
describe('WebUpdate_BundleChanged', () => {
  it.each([
    ['same hash', '<script type="module" src="/assets/index-D1fapzNm.js"></script>', 'assets/index-D1fapzNm.js', false],
    ['new deploy', '<script type="module" src="/assets/index-Abc123_x.js"></script>', 'assets/index-D1fapzNm.js', true],
    ['html without bundle', '<html><body>not found</body></html>', 'assets/index-D1fapzNm.js', false],
    ['page without loaded hash', '<script type="module" src="/assets/index-Abc123_x.js"></script>', null, false],
  ])('WebUpdate_BundleChanged_%s', (_label, html, loaded, expected) => {
    expect(bundleChanged(html, loaded)).toBe(expected)
  })
})

// 从当前页面 <script type="module"> 提取已加载的入口 bundle
describe('WebUpdate_LoadedBundle', () => {
  it('WebUpdate_LoadedBundle_FromScript_1', () => {
    const s = document.createElement('script')
    s.type = 'module'
    s.src = '/assets/index-RHgeb6fg.js'
    document.head.appendChild(s)
    try {
      expect(loadedBundle()).toBe('assets/index-RHgeb6fg.js')
    } finally {
      s.remove()
    }
  })

  it('WebUpdate_LoadedBundle_Missing_2', () => {
    expect(loadedBundle()).toBeNull()
  })
})
