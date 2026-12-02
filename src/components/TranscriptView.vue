<template>
  <div class="tv" @click="onClick">
    <section v-for="m in messages" :key="m.id" class="tv-msg" :class="m.role">
      <!-- 角色头：右侧整条消息的复制键（复制 markdown 源码） -->
      <header v-if="m.role !== 'tool_result'" class="tv-head" data-nosel>
        <span class="tv-role">{{ m.role === 'user' ? t('copyReaderYou') : 'Claude' }}</span>
        <button
          v-if="messageSource(m)"
          class="tv-btn"
          :aria-label="t('selectModeCopy')"
          @click.stop="flashCopy(messageSource(m), m.id)"
        >
          <svg v-if="copiedKey === m.id" viewBox="0 0 16 16" width="15" height="15"><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M3 8.5l3.2 3.2L13 5"/></svg>
          <svg v-else viewBox="0 0 16 16" width="15" height="15"><path fill="none" stroke="currentColor" stroke-width="1.4" d="M5.5 5.5V3.2c0-.7.5-1.2 1.2-1.2h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2h-2.3M3.2 5.5h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2V6.7c0-.7.5-1.2 1.2-1.2z"/></svg>
        </button>
      </header>

      <template v-for="(b, i) in m.blocks" :key="i">
        <div
          v-if="b.kind === 'text'"
          class="md-body"
          :data-bi="key(m, i)"
          v-html="rendered[key(m, i)]?.html"
        ></div>
        <details v-else-if="b.kind === 'thinking'" class="tv-fold">
          <summary data-nosel>{{ t('copyReaderThinking') }}</summary>
          <pre class="tv-plain">{{ b.text }}</pre>
        </details>
        <details v-else-if="b.kind === 'result'" class="tv-fold">
          <summary data-nosel>{{ t('copyReaderResult') }}</summary>
          <pre class="tv-plain">{{ b.text }}</pre>
        </details>
        <details v-else class="tv-fold">
          <summary data-nosel>{{ b.kind === 'diff' ? 'Edit ' + b.title : b.title }}</summary>
          <pre v-if="b.kind === 'tool'" class="tv-plain">{{ b.text }}</pre>
          <div v-else class="md-body" :data-bi="key(m, i)" v-html="rendered[key(m, i)]?.html"></div>
        </details>
      </template>
    </section>
  </div>
</template>

<script setup lang="ts">
/**
 * transcript 消息视图（复制阅读器「原文」模式）：
 * - 正文按 markdown 渲染（表格 / 公式 / 高亮），长按选择复制的是看到的文字
 * - 整条消息的复制键 → markdown 源码；代码块（含 diff、Write 整文件）的复制键 → 代码本身
 * - thinking / 工具调用 / 工具结果默认折叠
 */
import { ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { copyText as copyToClipboard } from '@/api/platform'
import type { TranscriptBlock, TranscriptMessage } from '@/types'
import type { RenderedMarkdown } from '@/utils/markdown-render'

const props = defineProps<{ messages: TranscriptMessage[] }>()
const { t } = useI18n()

const rendered = shallowRef<Record<string, RenderedMarkdown>>({})
const copiedKey = ref('')
let copiedTimer: number | null = null

const key = (m: TranscriptMessage, i: number) => `${m.id}:${i}`

/** 整条消息的源码：正文块按空行拼接（代码块已在源码里） */
function messageSource(m: TranscriptMessage): string {
  return m.blocks
    .filter(b => b.kind === 'text')
    .map(b => b.text)
    .join('\n\n')
}

/** 渲染依赖较重，按需加载后再建 HTML */
watch(
  () => props.messages,
  async msgs => {
    const { renderMarkdown, renderCodeBlock, langFromFilename } = await import('@/utils/markdown-render')
    const out: Record<string, RenderedMarkdown> = {}
    for (const m of msgs) {
      m.blocks.forEach((b: TranscriptBlock, i: number) => {
        if (b.kind === 'text') out[key(m, i)] = renderMarkdown(b.text)
        else if (b.kind === 'diff' || b.kind === 'code') {
          out[key(m, i)] = renderCodeBlock(b.text, b.lang ?? langFromFilename(b.title) ?? '')
        }
      })
    }
    rendered.value = out
  },
  { immediate: true }
)

async function flashCopy(text: string, k: string) {
  await copyToClipboard(text)
  copiedKey.value = k
  if (copiedTimer) window.clearTimeout(copiedTimer)
  copiedTimer = window.setTimeout(() => (copiedKey.value = ''), 1500)
}

/** 代码块复制键（v-html 内的按钮，事件委托到根） */
function onClick(e: MouseEvent) {
  const btn = (e.target as HTMLElement).closest<HTMLElement>('[data-copy]')
  if (!btn) return
  const bi = btn.closest<HTMLElement>('[data-bi]')?.dataset.bi
  const code = bi ? rendered.value[bi]?.codes[Number(btn.dataset.copy)] : undefined
  if (code !== undefined) void flashCopy(code, `${bi}:${btn.dataset.copy}`)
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
  justify-content: space-between;
  min-height: 28px;
  margin-bottom: 4px;
}

.tv-role {
  font-size: 12px;
  font-weight: 600;
  color: var(--accent-secondary);
}

.tv-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 28px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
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
  padding: 6px 10px;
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
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 30px;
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
