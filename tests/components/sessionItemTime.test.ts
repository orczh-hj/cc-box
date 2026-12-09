/**
 * SessionItem 相对时间随时间推进
 *
 * 历史列表的"刚刚 / Nm / Nh"按分钟粒度显示。`Date.now()` 不是响应式的，直接写进
 * computed 只在首次求值时取一次，之后条目一直停在挂载那一刻的文字（列表按时间
 * 降序是对的，文字却新旧条目各说各的）。
 */
import { describe, it, expect, vi, afterEach } from 'vitest'
import { mount, type VueWrapper } from '@vue/test-utils'
import { nextTick } from 'vue'

const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT }),
}))

import SessionList from '@/components/sessions/SessionList.vue'
import type { HistorySession } from '@/stores/session'

const T0 = 1_700_000_000_000

function history(lastActiveAt: number): HistorySession {
  return { sessionId: `sess-${lastActiveAt}`, name: '历史会话', projectPath: '/p', lastActiveAt }
}

let wrapper: VueWrapper | undefined

afterEach(() => {
  wrapper?.unmount()
  wrapper = undefined
  vi.useRealTimers()
})

describe('SessionItem 相对时间随时间推进', () => {
  it('SessionItem_TimeAgo_AdvancesWithClock_挂载后越过分钟边界文字跟着变_001', async () => {
    vi.useFakeTimers()
    vi.setSystemTime(T0)

    wrapper = mount(SessionList, {
      props: { history: [history(T0 - 30_000)], activeId: null },
    })
    expect(wrapper.find('.time-info').text()).toBe('justNow')

    // 拨快 60 秒（越过 1 分钟边界）：30 秒前活跃 → 已过 90 秒
    vi.advanceTimersByTime(60_000)
    await nextTick()
    expect(wrapper.find('.time-info').text()).toBe('1m')
  })

  it('SessionItem_TimeAgo_ResyncOnRemount_停表期间经过的时间要算进去_002', async () => {
    vi.useFakeTimers()
    vi.setSystemTime(T0)
    const first = mount(SessionList, {
      props: { history: [history(T0 - 30_000)], activeId: null },
    })
    expect(first.find('.time-info').text()).toBe('justNow')
    // 最后一个使用者卸载 → 定时器停；期间时间照走
    first.unmount()

    vi.setSystemTime(T0 + 2 * 3600_000)
    wrapper = mount(SessionList, {
      props: { history: [history(T0 - 30_000)], activeId: null },
    })
    await nextTick()
    expect(wrapper.find('.time-info').text()).toBe('2h')
  })
})
