<template>
  <header class="terminal-header">
    <div class="title-area">
      <!-- 统一只显示会话名：项目名由 document.title 承载（浏览器端标题跟随
           项目，桌面端 Tauri 窗口标题自管），header 不再重复拼接 -->
      <span v-if="sessionName" class="header-title">{{ sessionName }}</span>
    </div>
    <div class="header-right">
      <!-- 阅读器开关（右侧按钮区的第一个）：把会话 transcript 按 Claude Code 终端的方式渲染成网页
           （可渲染公式、手机上可复制）。同一个按钮切过去、切回来；终端在下面照常运行。全端可见 -->
      <button class="header-btn reader-btn" :class="{ active: readerOpen }" @click="$emit('reader')" :title="t('readerMode')">
        <!-- 与其他按钮同一套线性图标；开着时图标实心，不带颜色 -->
        <svg v-if="readerOpen" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="var(--bg-secondary)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <rect x="3" y="3" width="18" height="18" rx="3" fill="currentColor" stroke="none" />
          <line x1="7" y1="8" x2="17" y2="8" />
          <line x1="7" y1="12" x2="17" y2="12" />
          <line x1="7" y1="16" x2="17" y2="16" />
        </svg>
        <svg v-else viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <rect x="3" y="3" width="18" height="18" rx="3" />
          <line x1="7" y1="8" x2="17" y2="8" />
          <line x1="7" y1="12" x2="17" y2="12" />
          <line x1="7" y1="16" x2="17" y2="16" />
        </svg>
      </button>
      <!-- 浏览器远程：连接断开指示（transport 检测到断开即现，恢复自动消失；
           页面级提示由 App.vue 的 ConnHealthOverlay 承担，这里只是轻量角标） -->
      <div
        v-if="!isTauriEnv && connLevel !== 'ok'"
        class="conn-indicator"
        :title="t('connHeaderReconnecting')"
      >
        <span class="mini-spinner" aria-hidden="true"></span>
      </div>
      <!-- 窗口管理按钮（置顶/半屏停靠）：仅桌面 Tauri，浏览器模式（任意宽度）无窗口操作 -->
      <template v-if="isTauriEnv">
        <button class="header-btn window-btn" :class="{ active: appStore.alwaysOnTop }" @click="appStore.toggleAlwaysOnTop()" :title="t('toggleAlwaysOnTop', { key: cmd + '+Shift+T' })">
          <img v-if="appStore.alwaysOnTop" src="@/assets/icons/pin-active.svg" alt="Pin" />
          <img v-else src="@/assets/icons/pin.svg" alt="Pin" />
        </button>
        <button class="header-btn window-btn" @click="snapWindow('left')" :title="t('snapLeft', { key: ctrl + '+Shift+←' })">
          <img src="@/assets/icons/half-left.svg" alt="Snap left" />
        </button>
        <button class="header-btn window-btn" @click="snapWindow('right')" :title="t('snapRight', { key: ctrl + '+Shift+→' })">
          <img src="@/assets/icons/half-right.svg" alt="Snap right" />
        </button>
      </template>
      <button class="header-btn home-btn" @click="$emit('back')" :title="t('backToProjects', { key: ctrl + '+Shift+H' })">
        <img src="@/assets/icons/home.svg" alt="Home" />
      </button>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { snapWindow } from '@/composables/useAppShortcuts'
import { useSessionStore } from '@/stores/session'
import { useAppStore } from '@/stores/app'
import { ctrl, cmd } from '@/utils/platform'
import { isTauriEnv } from '@/api/platform'
import { useConnHealth } from '@/composables/useConnHealth'

const { t } = useI18n()

defineProps<{
  /** 阅读器是否打开（按钮高亮；再点一次收起） */
  readerOpen?: boolean
}>()

defineEmits<{
  back: []
  sidebar: []
  /** 切换阅读器模式 */
  reader: []
}>()

const sessionStore = useSessionStore()
const appStore = useAppStore()

const { level: connLevel } = useConnHealth()

const sessionName = computed(() => sessionStore.activeTab?.name || '')
</script>

<style scoped>
.terminal-header {
  display: flex;
  align-items: center;
  height: 38px;
  padding: 0 12px;
  background: var(--bg-secondary);
  border-bottom: 1px solid var(--border-color);
}

.title-area {
  flex: 1;
  min-width: 0;
  text-align: center;
  padding: 0 8px;
  display: flex;
  align-items: baseline;
  justify-content: center;
  gap: 8px;
}

.header-title {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex-shrink: 1;
  min-width: 0;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 2px;
  flex-shrink: 0;
}

.conn-indicator {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
}

.mini-spinner {
  width: 14px;
  height: 14px;
  border: 2px solid var(--border-color);
  border-top-color: var(--accent-color);
  border-radius: 50%;
  animation: conn-spin 0.9s linear infinite;
}

@keyframes conn-spin {
  to { transform: rotate(360deg); }
}

/* header 里的图标按钮：平时取正文色，悬停加底色。图标是 img 的按钮颜色不随 color 变，
   用 currentColor 的（阅读器）必须跟它们同一个观感——不能用次级色，否则平时显得偏淡 */
.header-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  background: transparent;
  color: var(--text-primary);
  cursor: pointer;
  border-radius: 6px;
  transition: all 0.15s ease;
}

.header-btn img {
  width: 18px;
  height: 18px;
}

.header-btn:hover {
  background: var(--hover-bg);
  color: var(--text-primary);
}

.header-btn.active {
  color: var(--accent-color);
}

/* 阅读器开着：图标实心，填充色是正文色（黑），不走上面的强调色 */
.header-btn.reader-btn.active {
  color: var(--text-primary);
}
</style>
