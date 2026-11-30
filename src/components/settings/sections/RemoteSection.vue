<template>
  <div class="section-content">
    <h2 class="section-heading">{{ t('remoteTitle') }}</h2>

    <!-- 开关 / 二维码 / 更新连接码 / 刷新密钥：与「远程访问」弹窗同一实现 -->
    <div class="panel-card">
      <RemoteControlPanel :active="true" @changed="load" />
    </div>

    <div class="devices-block">
      <h2 class="section-heading">{{ t('remoteManageTitle') }}</h2>
      <p class="section-desc">{{ t('remoteManageDesc') }}</p>

      <p v-if="loading && devices.length === 0" class="state-text">{{ t('remoteManageLoading') }}</p>
      <p v-else-if="error" class="state-text error">{{ t('remoteManageLoadFailed', { error }) }}</p>
      <p v-else-if="devices.length === 0" class="state-text">{{ t('remoteManageEmpty') }}</p>

      <div v-else class="device-list">
        <div v-for="(device, index) in devices" :key="device.secret" class="device-card">
          <div class="device-main">
            <div class="device-title-row">
              <span class="device-name">{{ t('remoteTitle') }} {{ index + 1 }}</span>
              <span class="device-status" :class="device.online ? 'online' : 'offline'">
                {{ device.online ? t('remoteDeviceOnline') : t('remoteDeviceOffline') }}
              </span>
            </div>
            <span class="device-time">{{ t('remoteDevicePairedAt', { time: formatTime(device.pairedAt) }) }}</span>
            <span class="device-time">{{ t('remoteDeviceLastSeen', { time: formatTime(device.lastSeenAt) }) }}</span>
          </div>
          <button
            class="remove-btn"
            :disabled="removing !== null"
            @click="handleRemove(device)"
          >
            {{ t('remoteDeviceRemove') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import type { PairedDevice } from '@/types'
import { listPairedDevices, removePairedDevice } from '@/api/tauri'
import { uiConfirm } from '@/composables/useConfirm'
import RemoteControlPanel from '@/components/RemoteControlPanel.vue'

const { t, locale } = useI18n()

const devices = ref<PairedDevice[]>([])
const loading = ref(false)
const error = ref('')
/** 正在移除的设备 secret（同一时间只处理一台） */
const removing = ref<string | null>(null)
let pollTimer: number | null = null

function formatTime(ms: number | null): string {
  if (!ms) return t('remoteDeviceUnknownTime')
  return new Date(ms).toLocaleString(locale.value, { dateStyle: 'medium', timeStyle: 'short' })
}

async function load() {
  if (loading.value) return
  loading.value = true
  try {
    devices.value = await listPairedDevices()
    error.value = ''
  } catch (err) {
    error.value = String(err)
  } finally {
    loading.value = false
  }
}

async function handleRemove(device: PairedDevice) {
  const ok = await uiConfirm(t('remoteDeviceRemoveConfirm'), { danger: true })
  if (!ok) return
  removing.value = device.secret
  error.value = ''
  try {
    devices.value = await removePairedDevice(device.secret)
  } catch (err) {
    error.value = t('remoteDeviceRemoveFailed', { error: String(err) })
  } finally {
    removing.value = null
  }
}

onMounted(() => {
  void load()
  // 在线状态取自 Broker 状态镜像（随连接变化广播）：面板打开期间周期校准
  pollTimer = window.setInterval(() => {
    void load()
  }, 5000)
})

onUnmounted(() => {
  if (pollTimer !== null) {
    clearInterval(pollTimer)
    pollTimer = null
  }
})
</script>

<style scoped>
.section-content {
  padding: 8px 0;
}

.section-heading {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: 8px;
}

.section-desc {
  font-size: 13px;
  color: var(--text-secondary);
  margin-bottom: 16px;
}

/* 控制面板卡片：与弹窗同宽（360px），桌面端不随内容区拉宽 */
.panel-card {
  max-width: 392px;
  margin-bottom: 32px;
  padding: 14px 16px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.devices-block {
  margin-top: 8px;
}

.state-text {
  font-size: 13px;
  color: var(--text-tertiary);
}

.state-text.error {
  color: var(--status-error, #d9534f);
}

.device-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.device-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.device-main {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.device-title-row {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.device-name {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  white-space: nowrap;
}

.device-status {
  font-size: 12px;
  flex-shrink: 0;
}

.device-status.online {
  color: var(--status-success, #4caf50);
}

.device-status.offline {
  color: var(--text-tertiary);
}

.device-time {
  font-size: 12px;
  color: var(--text-tertiary);
}

.remove-btn {
  padding: 4px 12px;
  background: transparent;
  color: var(--status-error);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  font-size: 12px;
  cursor: pointer;
  font-family: var(--font-sans);
  white-space: nowrap;
  flex-shrink: 0;
  transition: all 0.15s;
}

.remove-btn:hover:not(:disabled) {
  background: rgba(196, 92, 74, 0.08);
}

.remove-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}
</style>
