<template>
  <div class="provider-card" :class="{ active: isActive }">
    <span class="drag-handle" :title="t('dragToSort')">⋮⋮</span>
    <div class="provider-icon" :style="{ color: provider.iconColor || 'var(--accent-primary)' }">
      <ProviderIcon :icon="provider.icon" />
    </div>
    <div class="provider-info">
      <div class="provider-title-row">
        <span class="provider-name">{{ provider.name }}</span>
        <span class="active-badge" v-if="isActive">{{ t('activeBadge') }}</span>
        <!-- 非 anthropic 协议：标出协议（请求经 CC-Box 本地代理转换） -->
        <span
          v-if="protocol !== 'anthropic'"
          class="protocol-badge"
          :title="t('apiFormatHintProxy')"
        >{{ t('apiFormat_' + protocol) }}</span>
      </div>
      <span class="provider-notes" v-if="provider.notes">{{ provider.notes }}</span>
      <!-- ChatGPT 订阅：登录状态（不是 API Key） -->
      <span v-if="codexStatusText" class="provider-notes codex-status">{{ codexStatusText }}</span>
    </div>
    <div class="card-actions">
      <button
        class="action-btn primary"
        @click.stop="$emit('activate')"
        :title="isActive ? t('reactivateBtn') : t('useBtn')"
      >
        {{ isActive ? t('reactivateBtn') : t('useBtn') }}
      </button>
      <button class="action-btn" @click.stop="$emit('edit')">{{ t('editBtn') }}</button>
      <button class="action-btn" @click.stop="$emit('test')" :disabled="isTesting">
        {{ isTesting ? t('testingBtn') : t('testBtn') }}
      </button>
      <button class="action-btn danger" @click.stop="$emit('delete')">{{ t('deleteBtn') }}</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Provider } from '@/types/provider'
import { normalizeApiFormat } from '@/config/providerApiFormats'
import { useCodexOauthStore } from '@/stores/codex-oauth'
import ProviderIcon from './ProviderIcon.vue'

const { t } = useI18n()

const props = defineProps<{
  provider: Provider
  isActive: boolean
  isTesting: boolean
}>()

defineEmits<{
  activate: []
  edit: []
  test: []
  delete: []
}>()

const protocol = computed(() => normalizeApiFormat(props.provider.meta?.apiFormat))
const isCodex = computed(() => props.provider.meta?.providerType === 'codex_oauth')

/** ChatGPT 订阅的登录状态文字；其他 Provider 为空（不碰登录 store） */
const codexStatusText = computed(() => {
  if (!isCodex.value) return ''
  const status = useCodexOauthStore().status
  if (status.needsRelogin) return t('codexOauthNeedsRelogin')
  if (status.loggedIn) return status.email || t('codexOauthLoggedIn')
  return t('codexOauthNotLoggedIn')
})
</script>

<style scoped>
.provider-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  background: var(--bg-primary);
  border: 1px solid var(--border-light);
  border-radius: var(--radius-lg);
  transition: border-color 0.15s;
}

.provider-card:hover {
  border-color: var(--border-color);
}

.provider-card.active {
  border-color: var(--accent-gold);
  border-width: 1.5px;
  background: var(--selected-bg);
}
</style>

<!-- 非 scoped：让 SortableJS 通过类名找到 handle -->
<style>
.drag-handle {
  color: var(--text-tertiary);
  font-size: 14px;
  cursor: grab;
  user-select: none;
  flex-shrink: 0;
  letter-spacing: -2px;
  opacity: 0.3;
  transition: opacity 0.15s;
}
.drag-handle:active { cursor: grabbing; }
.provider-card:hover .drag-handle { opacity: 0.7; }

.provider-icon {
  width: 34px;
  height: 34px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 15px;
  font-weight: 700;
  background: var(--bg-secondary);
  border-radius: var(--radius-md);
  flex-shrink: 0;
}

.provider-info {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.provider-title-row {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.provider-name {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
}

.provider-notes {
  font-size: 12px;
  color: var(--text-tertiary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* hover 才显示操作——仅指针设备（触屏 hover:none 常显，否则操作按钮无法触达） */
@media (hover: hover) {
  .card-actions {
    opacity: 0;
    transition: opacity 0.15s;
  }
  .provider-card:hover .card-actions,
  .provider-card.active .card-actions {
    opacity: 1;
  }
}

.card-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

/* 按钮文字不断行：窄屏放不下时整颗按钮换行 */
.action-btn {
  white-space: nowrap;
  padding: 4px 12px;
  background: transparent;
  color: var(--text-secondary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-sm);
  font-size: 12px;
  cursor: pointer;
  font-family: var(--font-sans);
  transition: all 0.15s;
}
.action-btn:hover {
  background: var(--hover-bg);
}

.action-btn.primary {
  color: var(--accent-primary);
  border-color: var(--accent-primary);
}
.action-btn.primary:hover {
  background: var(--accent-primary);
  color: #fff;
}

.action-btn.danger {
  color: var(--status-error);
}
.action-btn.danger:hover {
  background: rgba(196, 92, 74, 0.08);
}

.active-badge {
  font-size: 12px;
  color: var(--accent-gold-dark);
  font-weight: 600;
  flex-shrink: 0;
}

.protocol-badge {
  font-size: 11px;
  padding: 1px 6px;
  border-radius: 999px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-light);
  color: var(--text-secondary);
  flex-shrink: 0;
  white-space: nowrap;
}

.codex-status {
  color: var(--text-tertiary);
}

/* 窄屏内容自适应（与设备能力无关，桌面窄窗同样适用）：
   单行放不下 4 按钮 → 操作组换到第二行右对齐；触屏无 hover 常显 */
@media (max-width: 768px) {
  .provider-card {
    flex-wrap: wrap;
  }

  .card-actions {
    opacity: 1;
    flex-basis: 100%;
    justify-content: flex-end;
    flex-wrap: wrap;
  }
}
</style>
