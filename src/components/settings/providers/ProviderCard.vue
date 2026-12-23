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
        <!-- 经 CC-Box 本地代理转换协议的 Provider：只标「代理」，不暴露具体协议 -->
        <span v-if="protocol !== 'anthropic'" class="protocol-badge">{{ t('proxyBadge') }}</span>
      </div>
      <span class="provider-notes" v-if="provider.notes">{{ provider.notes }}</span>
      <!-- ChatGPT 订阅：登录状态（不是 API Key） -->
      <span v-if="codexStatusText" class="provider-notes codex-status">{{ codexStatusText }}</span>
      <!-- 额度（余额 / 令牌额度）：不支持的厂商、还没查过、没填 Key 时不渲染任何 DOM。
           文字区不可点（不做 hover 变化）；刷新是行尾的小图标，点击旋转并刷新，
           刷新单位是 Provider 整体，不做行级重试 -->
      <div v-if="usageRowList.length" class="provider-usage">
        <span
          v-for="(row, index) in usageRowList"
          :key="index"
          class="provider-usage-row"
          :class="{ negative: row.negative, 'usage-failed': row.kind === 'invalid' || row.kind === 'failed' }"
          :title="row.kind === 'amount' ? undefined : row.message || undefined"
        >
          <template v-if="row.kind === 'amount' || row.kind === 'percent'">{{ row.text }}</template>
          <template v-else-if="row.kind === 'querying'">{{ t('providerUsageQuerying') }}</template>
          <template v-else>
            {{ t(row.kind === 'failed' ? 'providerUsageFailed' : 'providerUsageInvalid') }}
            <span v-if="row.message">· {{ row.message }}</span>
          </template>
        </span>
        <button
          class="usage-refresh"
          :class="{ spinning: usage?.state === 'loading' || usage?.refreshing }"
          :title="t('providerUsageRefresh')"
          @click.stop="onUsageClick"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
            <path d="M21 12a9 9 0 1 1-2.64-6.36" />
            <path d="M21 3v6h-6" />
          </svg>
        </button>
      </div>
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
import type { Provider, UsageEntry } from '@/types/provider'
import { normalizeApiFormat } from '@/config/providerApiFormats'
import { useCodexOauthStore } from '@/stores/codex-oauth'
import { usageRows } from '@/utils/provider-usage'
import ProviderIcon from './ProviderIcon.vue'

const { t, locale } = useI18n()

const props = defineProps<{
  provider: Provider
  isActive: boolean
  isTesting: boolean
  /** 额度缓存条目（列表层从 providers store 取了传入；卡片本身不碰 store） */
  usage?: UsageEntry
}>()

const emit = defineEmits<{
  activate: []
  edit: []
  test: []
  delete: []
  refreshUsage: [id: string]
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

/** 额度行：缓存里的条目 → 显示行；unsupported / 无缓存 → 空数组（不渲染） */
/** 配速判定以查询时刻为准：缓存 5 分钟内不会因为时间流逝而变色 */
const usageRowList = computed(() =>
  usageRows(props.usage, t, locale.value, props.usage?.queriedAt ?? Date.now()),
)

function onUsageClick() {
  emit('refreshUsage', props.provider.id)
}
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

/* 额度区：与备注行同款字号；宽度收缩到内容实际宽度（刷新图标贴着最宽一行，不吊在卡片远端），
   窄屏放不下时行文字换行（不省略号截断——重置时间是要读的信息）；右侧留出图标的位置 */
.provider-usage {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
  width: max-content;
  max-width: 100%;
  position: relative;
  padding-right: 20px;
}

.provider-usage-row {
  font-size: 12px;
  color: var(--text-tertiary);
  overflow-wrap: anywhere;
}

/* 行尾刷新图标：额度区唯一的刷新入口，查询进行中旋转；与首行对齐 */
.usage-refresh {
  position: absolute;
  right: 0;
  top: 0;
  width: 18px;
  height: 18px;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--text-tertiary);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  font-family: var(--font-sans);
}

.usage-refresh svg {
  /* 偶数尺寸：flex 居中的偏移是整数像素，避免半像素光栅化让旋转看着略微偏心 */
  width: 12px;
  height: 12px;
}

@media (hover: hover) {
  .usage-refresh:hover {
    color: var(--text-secondary);
  }
}

/* 旋转作用在按钮（普通 HTML 元素，所有引擎都绕自身中心转）而不是 svg：
   Safari/WKWebView 对 svg 的 CSS 旋转默认原点是画布左上角，会偏心摆动 */
.usage-refresh.spinning {
  animation: usage-refresh-spin 0.9s linear infinite;
}

@keyframes usage-refresh-spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

/* 失败 / 失效行：原因要读得到——触屏上 title 不会弹出，所以折行显示（最多 3 行）。
   88API 的开通指引、鉴权失败原因都是用户要照着操作的信息 */
.provider-usage-row.usage-failed {
  white-space: normal;
  overflow-wrap: anywhere;
  line-height: 1.4;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
}

/* 余额用尽：数字醒目（不是 Key 失效，但要看得到） */
.provider-usage-row.negative {
  color: var(--status-error);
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
