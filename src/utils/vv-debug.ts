/**
 * 远程 UI 调试角标开关：`?vvdebug=1` 或 `#vvdebug=1`（与 ?dl= 票据参数同一套解析习惯）。
 * 用途：手机真机排查软键盘弹出后终端被遮/视口类问题——把 innerHeight、
 * visualViewport、app-root 高度、xterm rows/滚动位置实时画在左上角，截图即可取数。
 * 只在浏览器远程模式渲染（Tauri 桌面端无软键盘问题）。
 *
 * 模块加载时解析一次并缓存：配对链接是同文档导航改写 hash，不影响已生效的开关。
 */
let cached: boolean | undefined

export function isVvDebugEnabled(): boolean {
  if (cached !== undefined) return cached
  if (typeof location === 'undefined') {
    cached = false
    return false
  }
  const fromQuery = new URLSearchParams(location.search).get('vvdebug')
  const fromHash = new URLSearchParams(location.hash.slice(1)).get('vvdebug')
  cached = fromQuery === '1' || fromHash === '1'
  return cached
}

/**
 * 当前显示的 xterm 实例取用：XTermTerminal 在角标开启时注册一次 getter。
 * 调试专用，常规路径不注册、不读取；角标只在 vvdebug 开启时挂载。
 */
let termGetter: (() => unknown) | undefined

export function registerDebugTerm(getter: () => unknown): void {
  termGetter = getter
}

export function getDebugTerm<T>(): T | undefined {
  return termGetter?.() as T | undefined
}
