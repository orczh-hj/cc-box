<template>
  <div class="tv" @click="onClick">
    <!-- 一节 = 连续的用户消息，或连续的 Claude 回复（夹在中间的系统内容 / 孤儿工具输出
         归入 Claude 这一节）：标签只在节首出现一次，各块相邻 -->
    <section v-for="g in groups" :key="g.key" class="tv-msg" :class="g.role">
      <header class="tv-head" data-nosel>
        <span class="tv-role">{{ g.role === 'user' ? t('copyReaderYou') : 'Claude' }}</span>
      </header>

      <template v-for="it in g.items" :key="it.m.id">
        <template v-for="(b, i) in it.m.blocks" :key="i">
          <!-- 正文块：右上角复制键（复制这一块的 markdown 源码） -->
          <div v-if="b.kind === 'text'" class="tv-text">
            <button
              class="tv-btn"
              data-nosel
              :aria-label="t('selectModeCopy')"
              @click.stop="flashCopy(b.text, key(it.m, i))"
            >
              <svg v-if="copiedKey === key(it.m, i)" viewBox="0 0 16 16" width="15" height="15"><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M3 8.5l3.2 3.2L13 5"/></svg>
              <svg v-else viewBox="0 0 16 16" width="15" height="15"><path fill="none" stroke="currentColor" stroke-width="1.4" d="M5.5 5.5V3.2c0-.7.5-1.2 1.2-1.2h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2h-2.3M3.2 5.5h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2V6.7c0-.7.5-1.2 1.2-1.2z"/></svg>
            </button>
            <div class="md-body" :data-bi="key(it.m, i)" v-html="rendered[key(it.m, i)]?.html"></div>
          </div>
          <details v-else-if="b.kind === 'thinking'" class="tv-fold">
            <summary data-nosel>{{ t('copyReaderThinking') }}</summary>
            <pre class="tv-plain">{{ b.text }}</pre>
          </details>
          <!-- 其余一律折叠、按需展开：CLI 系统内容、形态不认识的新块（原始 JSON） -->
          <details v-else-if="b.kind !== 'tools'" class="tv-fold">
            <summary data-nosel>{{ foldTitle(b) }}</summary>
            <pre class="tv-plain">{{ b.text }}</pre>
          </details>
          <!-- 工具组：连续调用合成一块（「N 个工具调用」），展开后每次调用带自己的输出 -->
          <details v-else class="tv-fold">
            <summary data-nosel>{{ toolsTitle(b) }}</summary>
            <TranscriptToolCall
              v-for="(c, ci) in b.children ?? []"
              :key="ci"
              :call="c"
              :html="rendered[cKey(it.m, i, ci)]?.html"
              :bi="cKey(it.m, i, ci)"
              :titled="(b.children?.length ?? 0) > 1"
            />
          </details>
        </template>
      </template>
    </section>
  </div>
</template>

<script setup lang="ts">
/**
 * transcript 消息视图（复制阅读器「原文」模式）：
 * - 正文按 markdown 渲染（表格 / 公式 / 高亮），长按选择复制的是看到的文字
 * - 正文块的复制键 → 这一块的 markdown 源码；代码块（含 diff、Write 整文件）的复制键 → 代码本身
 * - 连续的 Claude 回复归成一节，只在节首带一次「Claude」标签
 * - thinking 默认折叠；工具调用按 tool_use_id 带上输出，连续调用合成「N 个工具调用」一块
 * - CLI 系统内容（通知、压缩摘要、命令回显）与形态不认识的新块一律折叠，按需展开
 */
import { ref, shallowRef, computed, watch, nextTick } from 'vue'
import { useI18n } from 'vue-i18n'
import { copyText as copyToClipboard } from '@/api/platform'
import type { TranscriptBlock, TranscriptMessage } from '@/types'
import type { RenderedMarkdown } from '@/utils/markdown-render'
import TranscriptToolCall from './TranscriptToolCall.vue'

const props = defineProps<{ messages: TranscriptMessage[] }>()
/** 内容渲染完（高度已定）——阅读器据此滚到底部 */
const emit = defineEmits<{ rendered: [] }>()
const { t } = useI18n()

const rendered = shallowRef<Record<string, RenderedMarkdown>>({})
const copiedKey = ref('')
let copiedTimer: number | null = null

const key = (m: TranscriptMessage, i: number) => `${m.id}:${i}`
const cKey = (m: TranscriptMessage, i: number, ci: number) => `${m.id}:${i}.${ci}`

/** 一节：连续的用户消息，或连续的 Claude 回复（系统内容 / 孤儿工具输出夹在
 *  中间不打断）。key 取节首消息 id——向上翻页只在前面插消息，已有节的 key 不变 */
interface Group {
  key: string
  role: 'user' | 'assistant'
  items: { m: TranscriptMessage }[]
}

const groups = computed<Group[]>(() => {
  const out: Group[] = []
  for (const m of props.messages) {
    const role: Group['role'] = m.role === 'user' ? 'user' : 'assistant'
    const last = out[out.length - 1]
    if (last && last.role === role) last.items.push({ m })
    else out.push({ key: m.id, role, items: [{ m }] })
  }
  return out
})

/** 折叠块标题：系统内容 / 压缩摘要 / 其他内容（带原始类型名），未知的块类型显示类型名 */
function foldTitle(b: TranscriptBlock): string {
  if (b.kind === 'system') return b.title === 'compact' ? t('copyReaderCompact') : t('copyReaderSystem')
  if (b.kind === 'other') return b.title ? `${t('copyReaderOther')} · ${b.title}` : t('copyReaderOther')
  return b.title || b.kind
}

/** 工具组标题：单个调用直接用它的标题；多个 → 「N 个工具调用」 */
function toolsTitle(b: TranscriptBlock): string {
  const children = b.children ?? []
  if (children.length === 1) {
    const c = children[0]
    if (c.kind === 'diff') return `Edit ${c.title}`
    return c.title || t('copyReaderResult')
  }
  return t('copyReaderTools', { n: children.length })
}

/** 渲染依赖较重，按需加载后再建 HTML。只渲染新出现的块（向上翻页不断在前面
 *  插入消息，已渲染的不重算） */
watch(
  () => props.messages,
  async msgs => {
    const { renderMarkdown, renderCodeBlock, langFromFilename } = await import('@/utils/markdown-render')
    const out: Record<string, RenderedMarkdown> = { ...rendered.value }
    for (const m of msgs) {
      m.blocks.forEach((b: TranscriptBlock, i: number) => {
        if (b.kind === 'text') {
          if (!(key(m, i) in out)) out[key(m, i)] = renderMarkdown(b.text)
        } else if (b.kind === 'tools') {
          (b.children ?? []).forEach((c, ci) => {
            if ((c.kind === 'diff' || c.kind === 'code') && !(cKey(m, i, ci) in out)) {
              out[cKey(m, i, ci)] = renderCodeBlock(c.text, c.lang ?? langFromFilename(c.title) ?? '')
            }
          })
        }
      })
    }
    rendered.value = out
    await nextTick()
    emit('rendered')
  },
  { immediate: true }
)

async function flashCopy(text: string, k: string) {
  await copyToClipboard(text)
  copiedKey.value = k
  if (copiedTimer) window.clearTimeout(copiedTimer)
  copiedTimer = window.setTimeout(() => (copiedKey.value = ''), 1500)
}
/** 代码块复制键（v-html 内的按钮，事件委托到根）。按钮是 v-html 生成的不受响应式
 *  管辖，复制反馈直接改它的 data-copied 属性（样式换成打勾） */
function onClick(e: MouseEvent) {
  const btn = (e.target as HTMLElement).closest<HTMLElement>('[data-copy]')
  if (!btn) return
  const bi = btn.closest<HTMLElement>('[data-bi]')?.dataset.bi
  const code = bi ? rendered.value[bi]?.codes[Number(btn.dataset.copy)] : undefined
  if (code === undefined) return
  btn.setAttribute('data-copied', '1')
  window.setTimeout(() => btn.removeAttribute('data-copied'), 1500)
  void copyToClipboard(code)
}
</script>

<style scoped>
.tv {
  padding-bottom: 24px;
}

.tv-msg {
  padding: 10px 0 14px;
  border-bottom: 1px solid var(--border-light);
}

.tv-msg.user .md-body {
  color: var(--text-secondary);
}

.tv-head {
  display: flex;
  align-items: center;
  min-height: 28px;
  margin-bottom: 4px;
}

.tv-role {
  font-size: 12px;
  font-weight: 600;
  color: var(--accent-secondary);
}

/* 正文块：复制键浮在右上角；首段右侧留出按钮的位置，文字不从按钮底下穿过 */
.tv-text {
  position: relative;
}

.tv-msg :deep(.tv-text .md-body > :first-child:not(.md-code)) {
  padding-right: 40px;
}

.tv-btn {
  position: absolute;
  top: 0;
  right: 0;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0;
  width: 32px;
  height: 28px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
}

/* 触屏点击区域扩到约 44px（视觉大小不变） */
.tv-btn::after,
.tv-msg :deep(.md-copy)::after {
  content: '';
  position: absolute;
  inset: -8px;
}

.tv-btn:active {
  background: var(--hover-bg);
}

.tv-fold {
  margin: 6px 0;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-secondary);
}

.tv-fold summary {
  padding: 9px 10px;
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, monospace;
  font-size: 12px;
  color: var(--text-secondary);
  overflow-wrap: anywhere;
}

.tv-plain {
  margin: 0;
  padding: 4px 10px 10px;
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, monospace;
  font-size: 12px;
  line-height: 1.45;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--text-secondary);
}

/* ===== markdown 正文 ===== */
.tv-msg :deep(.md-body) {
  font-size: 15px;
  line-height: 1.65;
  overflow-wrap: anywhere;
}

.tv-msg :deep(.md-body > :first-child) {
  margin-top: 0;
}

.tv-msg :deep(.md-body p),
.tv-msg :deep(.md-body ul),
.tv-msg :deep(.md-body ol),
.tv-msg :deep(.md-body blockquote),
.tv-msg :deep(.md-body pre),
.tv-msg :deep(.md-body .katex-display) {
  margin: 0 0 10px;
}

.tv-msg :deep(.md-body ul),
.tv-msg :deep(.md-body ol) {
  padding-left: 22px;
}

.tv-msg :deep(.md-body li) {
  margin: 2px 0;
}

.tv-msg :deep(.md-body li > p) {
  margin: 0;
}

.tv-msg :deep(.md-body h1),
.tv-msg :deep(.md-body h2),
.tv-msg :deep(.md-body h3),
.tv-msg :deep(.md-body h4) {
  margin: 14px 0 8px;
  font-size: 16px;
  font-weight: 600;
  line-height: 1.4;
}

.tv-msg :deep(.md-body blockquote) {
  padding-left: 10px;
  border-left: 3px solid var(--border-color);
  color: var(--text-secondary);
}

.tv-msg :deep(.md-body a) {
  color: var(--accent-secondary);
}

.tv-msg :deep(.md-body code:not(.hljs)) {
  padding: 1px 5px;
  border-radius: 4px;
  background: var(--bg-secondary);
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, monospace;
  font-size: 0.88em;
}

.tv-msg :deep(.md-body hr) {
  margin: 12px 0;
  border: none;
  border-top: 1px solid var(--border-color);
}

/* 表格：块内横向滚动，不撑破窄屏 */
.tv-msg :deep(.md-body table) {
  display: block;
  max-width: 100%;
  margin: 0 0 10px;
  overflow-x: auto;
  border-collapse: collapse;
  font-size: 13.5px;
}

.tv-msg :deep(.md-body th),
.tv-msg :deep(.md-body td) {
  padding: 5px 10px;
  border: 1px solid var(--border-color);
  white-space: nowrap;
}

.tv-msg :deep(.md-body th) {
  background: var(--bg-secondary);
  font-weight: 600;
}

.tv-msg :deep(.md-body img) {
  max-width: 100%;
}

/* 代码块：标题栏（语言 + 复制键）不参与选择，正文横向滚动 */
.tv-msg :deep(.md-code) {
  margin: 0 0 10px;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-secondary);
  overflow: hidden;
}

.tv-msg :deep(.md-code-head) {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 30px;
  padding-left: 10px;
  border-bottom: 1px solid var(--border-light);
}

.tv-msg :deep(.md-code-lang) {
  font-size: 11px;
  color: var(--text-tertiary);
}

.tv-msg :deep(.md-copy) {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 30px;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
}

.tv-msg :deep(.md-copy::before) {
  content: '';
  width: 14px;
  height: 14px;
  background: currentColor;
  -webkit-mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='1.4' d='M5.5 5.5V3.2c0-.7.5-1.2 1.2-1.2h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2h-2.3M3.2 5.5h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2V6.7c0-.7.5-1.2 1.2-1.2z'/%3E%3C/svg%3E") center / contain no-repeat;
  mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='1.4' d='M5.5 5.5V3.2c0-.7.5-1.2 1.2-1.2h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2h-2.3M3.2 5.5h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2V6.7c0-.7.5-1.2 1.2-1.2z'/%3E%3C/svg%3E") center / contain no-repeat;
}

/* 代码块复制成功：图标换成打勾（脚本在按钮上设 data-copied，1.5 秒后移除） */
.tv-msg :deep(.md-copy[data-copied="1"]) {
  color: var(--status-success);
}

.tv-msg :deep(.md-copy[data-copied="1"]::before) {
  -webkit-mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round' d='M3 8.5l3.2 3.2L13 5'/%3E%3C/svg%3E") center / contain no-repeat;
  mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round' d='M3 8.5l3.2 3.2L13 5'/%3E%3C/svg%3E") center / contain no-repeat;
}

/* diff 行首标记：只是标记，选中时跳过（data-nosel） */
.tv-msg :deep(.diff-sign.add) {
  color: var(--status-success);
}

.tv-msg :deep(.diff-sign.del) {
  color: var(--status-error);
}

.tv-msg :deep(.diff-sign.ctx) {
  opacity: 0.45;
}

.tv-msg :deep(.md-code pre) {
  margin: 0;
  padding: 8px 10px;
  overflow-x: auto;
  -webkit-overflow-scrolling: touch;
}

.tv-msg :deep(.md-code code) {
  display: block;
  min-width: max-content;
  padding: 0;
  background: transparent;
  font-family: 'Cascadia Code', 'Cascadia Mono', Consolas, monospace;
  font-size: 12.5px;
  line-height: 1.5;
  white-space: pre;
  color: var(--text-primary);
}

/* ===== 高亮配色（跟随主题变量） ===== */
.tv-msg :deep(.hljs-comment),
.tv-msg :deep(.hljs-quote) {
  color: var(--text-tertiary);
  font-style: italic;
}

.tv-msg :deep(.hljs-keyword),
.tv-msg :deep(.hljs-selector-tag),
.tv-msg :deep(.hljs-meta) {
  color: var(--accent-secondary);
}

.tv-msg :deep(.hljs-string),
.tv-msg :deep(.hljs-regexp),
.tv-msg :deep(.hljs-addition) {
  color: var(--status-success);
}

.tv-msg :deep(.hljs-number),
.tv-msg :deep(.hljs-literal),
.tv-msg :deep(.hljs-symbol) {
  color: var(--status-warning);
}

.tv-msg :deep(.hljs-title),
.tv-msg :deep(.hljs-section),
.tv-msg :deep(.hljs-name),
.tv-msg :deep(.hljs-selector-id),
.tv-msg :deep(.hljs-selector-class) {
  color: var(--accent-primary);
  font-weight: 600;
}

.tv-msg :deep(.hljs-attr),
.tv-msg :deep(.hljs-attribute),
.tv-msg :deep(.hljs-variable),
.tv-msg :deep(.hljs-template-variable),
.tv-msg :deep(.hljs-type),
.tv-msg :deep(.hljs-built_in),
.tv-msg :deep(.hljs-builtin-name) {
  color: var(--accent-gold-dark);
}

.tv-msg :deep(.hljs-deletion) {
  color: var(--status-error);
}
</style>
