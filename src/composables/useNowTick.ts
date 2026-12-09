import { ref, getCurrentScope, onScopeDispose } from 'vue'

/**
 * 共享的"当前时间"，每 30 秒走一步，供分钟粒度的相对时间做响应式依赖。
 *
 * `Date.now()` 不是响应式的：直接写进 computed 只在首次求值时取一次，之后文字
 * 冻结在组件挂载那一刻（历史列表里后加入的条目一直显示"刚刚"）。
 * 全部使用者共享同一个 ref 和一个定时器，最后一个使用者所在作用域销毁时停表。
 */
const TICK_MS = 30_000

const now = ref(Date.now())
let timer: ReturnType<typeof setInterval> | undefined
let users = 0

function release() {
  users--
  if (users > 0 || timer === undefined) return
  clearInterval(timer)
  timer = undefined
}

export function useNowTick() {
  // 定时器可能停过（停表期间时间照走），每次订阅先校准
  now.value = Date.now()
  users++
  if (timer === undefined) {
    timer = setInterval(() => (now.value = Date.now()), TICK_MS)
  }
  if (getCurrentScope()) onScopeDispose(release)
  return now
}
