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
  /** text | thinking | tools | system（CLI 内部内容）| other（形态不认识的新块）| result（仅孤儿输出） */
  kind: string
  /** 展示标题（正文块为空；tools 块为调用个数；system 块为 system | compact；other 块为原始 type 名） */
  title: string
  /** text 为 markdown 源码 */
  text: string
  lang: string | null
  /** tools 块：连续的工具调用 */
  children?: TranscriptTool[]
}

/** 一次工具调用及其输出 */
export interface TranscriptTool {
  title: string
  /** tool（入参 JSON）| diff | code | result（孤儿输出） */
  kind: string
  text: string
  lang: string | null
  result?: string
  /** 输出是错误 */
  isError?: boolean
}

/** transcript 的一页消息 + 更早的是否还有（由后端判定） */
export interface SessionMessages {
  messages: TranscriptMessage[]
  hasMore: boolean
}

/** transcript 的一条消息（同一 message.id 的块归为一组） */
export interface TranscriptMessage {
  id: string
  /** user | assistant | system（不显示角色头）| tool_result（仅孤儿工具输出，不显示角色头） */
  role: string
  blocks: TranscriptBlock[]
}
