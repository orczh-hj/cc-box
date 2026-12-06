import { describe, it, expect } from 'vitest'
import { turnStartMs } from '@/utils/turnProgress'
import type { TranscriptBlock, TranscriptMessage } from '@/types'

/** 最小的一条消息：只填用例关心的字段 */
const msg = (t: Partial<TranscriptMessage> & { id: string }): TranscriptMessage => ({ role: 'user', blocks: [], ...t })

const text = (s: string): TranscriptBlock => ({ kind: 'text', title: '', text: s, lang: null })

/** 用户发言 */
const speech = (id: string, timestamp?: string) =>
  msg({ id, role: 'user', blocks: [text(`prompt ${id}`)], timestamp })

/** 工具结果行：role 也是 user，但没有正文块 */
const toolResult = (id: string) =>
  msg({ id, role: 'user', blocks: [{ kind: 'tools', title: '', text: '', lang: null }] })

const reply = (id: string) => msg({ id, role: 'assistant', blocks: [text('ok')] })

// 期望值按时间分量构造（实现走 ISO 字符串解析），两边不同构
const T0 = Date.UTC(2026, 11, 7, 1, 0) // 2026-12-07T01:00:00.000Z
const T1 = Date.UTC(2026, 11, 7, 1, 2, 3) // 2026-12-07T01:02:03.000Z
const NOW = Date.UTC(2026, 11, 7, 1, 2, 40)

describe('turnStartMs', () => {
  it('TurnStartMs_取最后一条用户发言的落盘时间_001', () => {
    expect(
      turnStartMs(
        [speech('a', '2026-12-07T01:00:00.000Z'), reply('b'), speech('c', '2026-12-07T01:02:03.000Z'), reply('d')],
        NOW,
      ),
    ).toBe(T1)
  })

  it('TurnStartMs_工具结果行不算发言_002', () => {
    // 回合进行中，工具结果（user 行）排在发言之后：起点仍是那条发言
    expect(turnStartMs([speech('a', '2026-12-07T01:00:00.000Z'), reply('b'), toolResult('c'), reply('d')], NOW)).toBe(T0)
  })

  it('TurnStartMs_没有发言或发言没有可用时间_003', () => {
    expect(turnStartMs(null, NOW)).toBeNull()
    expect(turnStartMs([], NOW)).toBeNull()
    expect(turnStartMs([reply('a')], NOW)).toBeNull()
    // 旧文件没有 timestamp；时间解析不了
    expect(turnStartMs([speech('a')], NOW)).toBeNull()
    expect(turnStartMs([speech('a', 'not-a-date')], NOW)).toBeNull()
  })

  it('TurnStartMs_落盘时间晚于当前时钟_004', () => {
    // 手机远程：手机时钟比电脑慢时，发言的落盘时间落在「未来」——不拿它当起点（否则秒数一直是负的）
    expect(turnStartMs([speech('a', '2026-12-07T01:02:03.000Z')], T1 - 1000)).toBeNull()
  })
})
