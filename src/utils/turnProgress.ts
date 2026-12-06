/**
 * 阅读器的进行中提示（原版 spinner 行的对应物）：回合从哪条消息算起。
 * 进行中状态来自 hook（Tab.working），起点取 transcript——不另存状态，
 * 工作到一半才打开阅读器、页面重连后也算得准。
 */
import type { TranscriptMessage } from '@/types'

/** 用户发言：role = user 且带正文块（工具结果也是 user 行，不算） */
export function isUserSpeech(m: TranscriptMessage): boolean {
  return m.role === 'user' && m.blocks.some(b => b.kind === 'text')
}

/** 消息流里最后一条用户发言（本回合的发言）；没有为 null */
export function lastUserSpeech(messages: TranscriptMessage[] | null | undefined): TranscriptMessage | null {
  if (!messages) return null
  for (let i = messages.length - 1; i >= 0; i--) {
    if (isUserSpeech(messages[i])) return messages[i]
  }
  return null
}

/**
 * 本回合的起点（毫秒时间戳）：最后一条用户发言的落盘时间。
 * 没有发言 / 旧文件没有时间 / 时间还没到（手机与电脑时钟不同步）→ null，
 * 由调用方从当前时刻起算
 */
export function turnStartMs(messages: TranscriptMessage[] | null | undefined, now: number): number | null {
  const ts = new Date(lastUserSpeech(messages)?.timestamp ?? '').getTime()
  return Number.isNaN(ts) || ts > now ? null : ts
}
