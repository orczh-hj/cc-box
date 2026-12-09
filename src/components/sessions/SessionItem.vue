<template>
  <div
    class="session-item"
    :class="{ active: isActive, stopped: isStopped }"
    @click="handleClick"
  >
    <!-- 运行状态指示器 -->
    <span class="status-dot" :class="dotClass"></span>

    <!-- 会话名称 -->
    <div class="session-name-wrapper">
      <span v-if="!isRenaming" class="session-name">
        <template v-if="nameParts.length > 1">
          <span v-for="(p, i) in nameParts" :key="i" :class="{ 'hit-text': p.hit }">{{ p.text }}</span>
        </template>
        <template v-else>{{ name }}</template>
      </span>
      <input
        v-else
        ref="renameInputRef"
        v-model="newName"
        class="rename-input"
        :style="{ width: inputWidth }"
        @keyup.enter="confirmRename"
        @keyup.escape="cancelRename"
        @blur="confirmRename"
        @click.stop
      />
      <span v-if="snippet" class="session-snippet">
        <span
          v-for="(p, i) in snippetParts"
          :key="i"
          :class="{ 'hit-text': p.hit }"
        >{{ p.text }}</span>
      </span>
    </div>

    <!-- 操作按钮 -->
    <!-- 重启按钮（已停止的 Tab，无 sessionId 时禁用） -->
    <button
      v-if="isStopped"
      class="action-btn restart-btn"
      :disabled="!canResume"
      @click.stop="canResume && $emit('restart', id)"
      :title="canResume ? t('restart') : t('waitingForSessionId')"
    >
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <polyline points="23 4 23 10 17 10"/>
        <path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/>
      </svg>
    </button>
    <!-- 重命名按钮 -->
    <button
      v-if="isActive"
      class="action-btn rename-btn"
      @click.stop="startRename"
      :title="t('rename')"
    >
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>
        <path d="m15 5 4 4"/>
      </svg>
    </button>
    <!-- 关闭按钮 -->
    <button
      v-if="closable"
      class="action-btn close-action-btn"
      @click.stop="$emit('close', id)"
      :title="t('close')"
    >
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <line x1="18" y1="6" x2="6" y2="18"/>
        <line x1="6" y1="6" x2="18" y2="18"/>
      </svg>
    </button>
    <!-- 删除按钮（历史会话）：原地二次确认——首次点击变「确认删除？」，再点才执行 -->
    <button
      v-if="canDelete"
      class="action-btn delete-btn"
      :class="{ confirming: confirmingDelete }"
      @click.stop="onDeleteClick"
      :title="confirmingDelete ? '' : t('delete')"
    >
      <svg v-if="!confirmingDelete" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <polyline points="3 6 5 6 21 6"/>
        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>
      </svg>
      <span v-else class="confirm-text">{{ t('confirmDeleteSession') }}</span>
    </button>

    <!-- 时间信息（删除确认态隐藏：确认按钮展开为文本，避免与时长挤在一起） -->
    <span v-if="showTime && !confirmingDelete" class="time-info">{{ timeAgo }}</span>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, nextTick, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { splitHighlight, searchMatches } from '@/utils/highlight'
import { useNowTick } from '@/composables/useNowTick'

const { t } = useI18n()

const props = defineProps<{
  id: string
  name: string
  isActive: boolean
  isRunning?: boolean
  isStopped?: boolean
  canResume?: boolean
  working?: boolean
  pending?: boolean
  lastActiveAt: number
  closable?: boolean
  snippet?: string
  /** 搜索关键词：名称与片段里命中的部分高亮（不区分大小写）；空则不高亮 */
  highlight?: string
  /** highlight 是否按正则解释 */
  highlightRegex?: boolean
  showTime?: boolean
  /** 历史会话删除按钮开关（手机与桌面一致显示，原地二次确认防误触） */
  canDelete?: boolean
}>()

const dotClass = computed(() => {
  if (props.isStopped && !props.isActive) return 'closed'
  if (props.isStopped) return 'stopped'
  if (props.working) return 'working'
  if (props.pending && !props.isActive) return 'pending'
  if (props.isRunning) return 'running'
  return ''
})

// 搜索命中高亮：片段整段切分；名称只在真有命中时才拆成片段
const snippetParts = computed(() =>
  splitHighlight(props.snippet ?? '', props.highlight ?? '', props.highlightRegex),
)
const nameParts = computed(() => {
  if (!searchMatches(props.name, props.highlight ?? '', props.highlightRegex)) return []
  return splitHighlight(props.name, props.highlight ?? '', props.highlightRegex)
})

const emit = defineEmits<{
  switch: [id: string]
  rename: [id: string, name: string]
  restart: [id: string]
  close: [id: string]
  delete: [id: string]
}>()

const isRenaming = ref(false)
const newName = ref('')
const renameInputRef = ref<HTMLInputElement>()
const inputWidth = ref('auto')

// 删除原地二次确认：首次点击置位（按钮变「确认删除？」），3 秒未确认自动复位
const confirmingDelete = ref(false)
let confirmDeleteTimer: ReturnType<typeof setTimeout> | undefined

function onDeleteClick() {
  if (!confirmingDelete.value) {
    confirmingDelete.value = true
    clearTimeout(confirmDeleteTimer)
    confirmDeleteTimer = setTimeout(() => { confirmingDelete.value = false }, 3000)
    return
  }
  clearTimeout(confirmDeleteTimer)
  confirmingDelete.value = false
  emit('delete', props.id)
}

onUnmounted(() => clearTimeout(confirmDeleteTimer))

// 计算时间差（now 是共享的响应式时钟，否则文字冻结在挂载那一刻）
const now = useNowTick()
const timeAgo = computed(() => {
  const diff = now.value - props.lastActiveAt

  const minutes = Math.floor(diff / 60000)
  const hours = Math.floor(diff / 3600000)
  const days = Math.floor(diff / 86400000)

  if (minutes < 1) return t('justNow')
  if (minutes < 60) return `${minutes}m`
  if (hours < 24) return `${hours}h`
  return `${days}d`
})

function handleClick() {
  if (!isRenaming.value) {
    emit('switch', props.id)
  }
}

function startRename() {
  isRenaming.value = true
  newName.value = props.name

  const nameLen = props.name.length
  inputWidth.value = `${Math.max(50, Math.min(nameLen * 8 + 16, 180))}px`

  nextTick(() => {
    renameInputRef.value?.focus()
    renameInputRef.value?.select()
  })
}

function confirmRename() {
  if (!isRenaming.value) return
  isRenaming.value = false
  if (newName.value.trim() && newName.value !== props.name) {
    emit('rename', props.id, newName.value.trim())
  }
}

function cancelRename() {
  isRenaming.value = false
  newName.value = props.name
}
</script>

<style scoped>
.session-item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 8px 12px;
  border: none;
  background: transparent;
  color: var(--text-primary);
  cursor: pointer;
  border-radius: 6px;
  transition: background 0.15s ease;
  position: relative;
}

.session-item:hover {
  background: var(--hover-bg);
}

.session-item.active {
  background: var(--selected-bg);
}

.session-item.active::before {
  content: '';
  position: absolute;
  left: 0;
  top: 4px;
  bottom: 4px;
  width: 3px;
  background: var(--accent-gold);
  border-radius: 0 2px 2px 0;
}

.session-item.active .session-name {
  color: var(--accent-color);
  font-weight: 600;
}

.session-item.stopped .session-name {
  color: var(--text-secondary);
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  flex-shrink: 0;
  transition: background 0.3s ease;
}

/* 默认（无状态数据） */
.status-dot:not(.working):not(.pending):not(.running):not(.stopped):not(.closed) {
  background: var(--text-tertiary);
}

/* 连接（idle — 绿色静止） */
.status-dot.running {
  background: var(--status-success);
}

/* 工作中（绿色脉冲） */
.status-dot.working {
  background: var(--status-success);
  animation: status-pulse 2.5s ease-in-out infinite;
}

/* 待处理（waiting_permission/idle） */
.status-dot.pending {
  background: var(--accent-gold);
  animation: status-pulse 2s ease-in-out infinite;
}

/* 已停止（当前活跃 tab） */
.status-dot.stopped {
  background: var(--text-tertiary);
  animation: none;
}

/* 已关闭（非当前活跃 tab） */
.status-dot.closed {
  width: 6px;
  height: 6px;
  border: 1.5px solid var(--border-color);
  background: transparent;
  animation: none;
}

@keyframes status-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.6; }
}

.session-name-wrapper {
  flex: 1;
  min-width: 0;
}

.session-name {
  font-size: 13px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  display: block;
}

/* 搜索片段：最多 3 行（超出截断），命中部分高亮 */
.session-snippet {
  font-size: 11px;
  line-height: 1.45;
  color: var(--text-tertiary);
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
  overflow: hidden;
  margin-top: 1px;
  overflow-wrap: anywhere;
}

.hit-text {
  color: var(--accent-color);
  font-weight: 600;
  background: var(--selected-bg);
  border-radius: 2px;
}

.rename-input {
  font-size: 13px;
  font-weight: 500;
  padding: 2px 6px;
  border: 1px solid var(--accent-color);
  border-radius: 3px;
  background: var(--bg-primary);
  color: var(--text-primary);
  outline: none;
}

.action-btn {
  width: 20px;
  height: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: 3px;
  flex-shrink: 0;
}

/* hover 才显示操作按钮——仅精确指针设备（触屏无悬停常显；加 pointer:fine
 * 防部分触屏设备误报 hover:hover 导致按钮在手机上被隐藏、无法触达） */
@media (hover: hover) and (pointer: fine) {
  .session-item:not(:hover) .action-btn {
    opacity: 0;
    visibility: hidden;
    transition: opacity 0.15s ease, visibility 0s 0.15s;
  }

  .session-item:hover .action-btn {
    opacity: 1;
    visibility: visible;
    transition: opacity 0.15s ease, visibility 0s;
  }
}

/* 手机（≤768px）显式常显：触屏无 hover 可言，部分设备 WebView 还会误报
 * hover: hover（连 (hover: none) 分支都不命中），按宽度兜底最稳 */
@media (max-width: 768px) {
  .session-item .action-btn {
    opacity: 1;
    visibility: visible;
  }
}

.action-btn:hover {
  background: var(--hover-bg);
  color: var(--text-primary);
}

.action-btn:disabled {
  cursor: not-allowed;
  opacity: 0.4;
}

/* 二次确认态：按钮展开显示「确认删除？」文本（红色警示，时长文字同步隐藏防重叠）。
 * hover 必须一并显式声明颜色：.action-btn:hover 会以 --text-primary 覆盖
 * （点击必处于 hover 态）；颜色直接用固定值（--danger-color 未定义过） */
.action-btn.delete-btn.confirming,
.action-btn.delete-btn.confirming:hover {
  width: auto;
  padding: 0 4px 0 6px;
  color: #e5484d;
  background: transparent;
  font-size: 11px;
  white-space: nowrap;
}

.time-info {
  font-size: 11px;
  color: var(--text-tertiary);
  flex-shrink: 0;
}
</style>
