/**
 * WebUI 自更新检测（仅浏览器远程模式）。
 *
 * relay 对 index.html 发 no-cache，但协商只在页面重新加载时发生；手机浏览器
 * （尤其微信内置）从后台恢复不会重载，旧 bundle 会一直跑到用户手动刷新——
 * 表现为「WebUI 已部署但手机看不到新功能」。回前台时拉一次 index.html，
 * 比对入口 bundle 的内容哈希（Vite 产物，部署后必变），不一致就整页 reload。
 * 终端与输入行都在桌面端 PTY 里，整页重置不影响会话。
 * 桌面 Tauri 内嵌 UI 随安装包更新，不走这里。
 */

/** 两次检测的最小间隔：回前台可能 visibilitychange / focus 连发，且避免频繁切后台空转 */
const CHECK_INTERVAL_MS = 60_000
const BUNDLE_RE = /assets\/index-[A-Za-z0-9_-]+\.js/

/** 当前页面已加载的入口 bundle（index.html 的 `<script type="module" src>`） */
export function loadedBundle(): string | null {
  const src = document.querySelector<HTMLScriptElement>('script[type="module"][src*="/assets/index-"]')?.src
  return src?.match(BUNDLE_RE)?.[0] ?? null
}

/** 服务端 index.html 是否指向与当前页面不同的 bundle。
 *  任一侧取不到 hash（非 Vite 产物 / 响应异常）一律视为未变化，不 reload */
export function bundleChanged(indexHtml: string, loaded: string | null): boolean {
  const latest = indexHtml.match(BUNDLE_RE)?.[0]
  return !!loaded && !!latest && latest !== loaded
}

/** 注册回前台检测，返回清理函数。fetch 失败静默（离线/网络抖动），下次回前台再查 */
export function setupWebUpdateCheck(): () => void {
  let lastCheckAt = 0
  const loaded = loadedBundle()

  async function check() {
    const now = Date.now()
    if (now - lastCheckAt < CHECK_INTERVAL_MS) return
    lastCheckAt = now
    try {
      // 只取 pathname：配对凭据在 fragment / query，不带进请求
      const resp = await fetch(location.pathname, { cache: 'no-cache' })
      if (!resp.ok) return
      const html = await resp.text()
      if (bundleChanged(html, loaded)) location.reload()
    } catch {
      // 离线 / 网络抖动
    }
  }

  const onVisible = () => {
    if (document.visibilityState === 'visible') void check()
  }
  document.addEventListener('visibilitychange', onVisible)
  return () => document.removeEventListener('visibilitychange', onVisible)
}
