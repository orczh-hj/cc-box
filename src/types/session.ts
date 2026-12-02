// Session 相关类型定义

export interface SessionInfo {
  sessionId: string
  name: string
  projectPath: string
  lastActiveAt: number
  /** 来自运行中 tab 的工作状态 */
  working?: boolean
  /** 来自运行中 tab 的待处理状态 */
  pending?: boolean
}

export interface SessionDetails {
  sessionId: string
  name: string
  messageCount: number
  totalTokens?: number
  totalCost?: number
  createdAt?: number
  lastActiveAt: number
}

export interface SessionSearchResult {
  sessionId: string
  name: string
  projectPath: string
  lastActiveAt: number
  snippet: string
}

/** transcript 消息内的一个块（复制阅读器「原文」模式） */
export interface TranscriptBlock {
  /** text | thinking | tool | diff | code | result */
  kind: string
  /** 展示标题（工具名 + 目标；正文块为空） */
  title: string
  /** text 为 markdown 源码；diff/code 为代码本身；tool 为入参 JSON */
  text: string
  /** diff/code 块的语言（高亮用） */
  lang: string | null
}

/** transcript 的一条消息（同一 message.id 的块归为一组） */
export interface TranscriptMessage {
  id: string
  /** user | assistant | tool_result（仅含工具结果，不显示角色头） */
  role: string
  blocks: TranscriptBlock[]
}