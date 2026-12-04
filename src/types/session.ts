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

/** transcript 消息内的一个块（阅读器「原文」模式） */
export interface TranscriptBlock {
  /** text | thinking | tools | system（CLI 内部内容）| other（形态不认识的新块）| result（仅孤儿输出）
   *  | error（API 错误正文）| interrupt（用户中断）| boundary（压缩边界）| duration（轮次耗时，text = 毫秒）
   *  | api_error（system 行的 API 错误，text = 错误文本） */
  kind: string
  /** 展示标题（正文块为空；tools 块为调用个数；system 块为 system | compact；other 块为原始 type 名） */
  title: string
  /** text 为 markdown 源码 */
  text: string
  lang: string | null
  /** tools 块：读 / 搜索类调用相邻时并成的一组（其他工具各自成块，只有一个调用） */
  children?: TranscriptTool[]
}

/** 一次工具调用及其输出 */
export interface TranscriptTool {
  title: string
  /** 工具名（原样）：调用行与结果行的文案由它和入参生成 */
  name: string
  /** tool（入参 JSON）| diff | code | result（孤儿输出） */
  kind: string
  text: string
  lang: string | null
  /** 入参（Write 的正文不重复下发，已在 text 里） */
  input?: Record<string, unknown>
  /** 输出所在行带的 toolUseResult：只留摘要用得上的短字段；Edit / Write 更新带 additions / removals */
  toolUseResult?: Record<string, unknown>
  result?: string
  /** 输出是错误 */
  isError?: boolean
}

/** 会话文件的大小与修改时间（阅读器自动跟随时轮询比对） */
export interface SessionFileStamp {
  size: number
  /** 修改时间（Unix 毫秒） */
  mtime: number
}

/** 合并设置里的模型与 effort（阅读器欢迎卡片用；会话里 /model、/effort 的临时切换读不到） */
export interface ModelEffort {
  model: string | null
  effort: string | null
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
  /** 行上的时间（ISO 8601，旧文件可能没有） */
  timestamp?: string
}
