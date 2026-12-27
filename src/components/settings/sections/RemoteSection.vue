<template>
  <div class="section-content">
    <!-- 总开关：开启/停止 + 状态（窄宽度时状态整体换行，不与标题重叠） -->
    <div class="setting-card access-card">
      <div class="card-left">
        <input
          type="checkbox"
          class="access-toggle"
          :checked="remoteOn"
          :disabled="toggleDisabled"
          @change="handleToggle"
        />
        <div class="card-info">
          <span class="setting-label">{{ t('remoteAccessDesc') }}</span>
        </div>
      </div>
      <template v-if="needsRetry">
        <button
          class="btn"
          :disabled="rc.starting.value"
          @click="rc.enableRemote()"
        >
          {{ rc.starting.value ? t('loading') : t('remoteBrokerRetry') }}
        </button>
      </template>
      <span v-else-if="stateChip" class="state-chip" :class="stateChip.kind">{{ stateChip.text }}</span>
    </div>
    <p v-if="rc.error.value" class="inline-error">{{ rc.error.value }}</p>

    <!-- 已配对设备：标题行右侧是配对入口（二维码/连接码只在弹窗中展示） -->
    <div class="devices-block">
      <div class="devices-header">
        <div class="devices-title">
          <h2 class="section-heading">{{ t('remoteManageTitle') }}</h2>
          <span v-if="devices.length" class="devices-count">{{ t('remoteDeviceCount', { total: devices.length, online: onlineCount }) }}</span>
        </div>
        <button
          class="btn primary"
          :disabled="!connected || !!status?.legacyOwned"
          @click="openModal"
        >
          {{ t('remoteConnectDevice') }}
        </button>
      </div>
      <p class="section-desc">{{ t('remoteManageDesc') }}</p>

      <p v-if="loading && devices.length === 0" class="state-text">{{ t('remoteManageLoading') }}</p>
      <p v-else-if="error" class="state-text error">{{ error }}</p>
      <p v-else-if="devices.length === 0" class="state-text">{{ t('remoteManageEmpty') }}</p>

      <div v-else class="device-list">
        <div v-for="(device, index) in devices" :key="device.secret" class="setting-card device-card">
          <div class="device-main">
            <div class="device-title-row">
              <!-- 设备名：点击就地编辑（回车保存，Esc 取消，清空回退自动标签） -->
              <input
                v-if="editing === device.secret"
                :ref="setEditInput"
                v-model="editingValue"
                class="name-input"
                maxlength="64"
                spellcheck="false"
                @input="fitNameInput($event.target as HTMLInputElement)"
                @keydown.enter.prevent="commitRename(device)"
                @keydown.esc.prevent="cancelRename"
                @blur="commitRename(device)"
              />
              <button
                v-else
                class="device-name"
                :title="t('remoteRenameHint')"
                :disabled="editing !== null"
                @click="startRename(device, index)"
              >
                {{ displayNames[index] }}
              </button>
              <span class="device-status" :class="device.online ? 'online' : 'offline'">
                {{ device.online ? t('remoteDeviceOnline') : t('remoteDeviceOffline') }}
              </span>
            </div>
            <span class="device-time">
              {{ t('remoteDevicePairedAt', { time: formatTime(device.pairedAt) }) }}
              · {{ t('remoteDeviceLastSeen', { time: formatTime(device.lastSeenAt) }) }}
            </span>
          </div>
          <button
            class="btn danger"
            :disabled="removing !== null || editing !== null"
            @click="handleRemove(device)"
          >
            {{ t('remoteDeviceRemove') }}
          </button>
        </div>
      </div>
    </div>

    <!-- 刷新密钥：全部作废，放在设备列表之后 -->
    <div v-if="canControl" class="setting-card ops-card">
      <div class="card-info">
        <span class="setting-label">{{ t('remoteRotateSecret') }}</span>
        <span class="setting-hint">{{ t('remoteRotateSecretDesc') }}</span>
      </div>
      <button
        class="btn"
        :class="{ armed: rc.rotateArmed.value }"
        :disabled="rc.rotating.value"
        @click="rc.handleRotateSecret()"
      >
        {{ rc.rotating.value ? t('loading') : rc.rotateArmed.value ? t('remoteRotateConfirm') : t('remoteRotateSecret') }}
      </button>
    </div>

    <p class="security-desc">{{ t('remoteSecurityHint') }}</p>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, nextTick, onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import type { PairedDevice } from '@/types'
import { listPairedDevices, removePairedDevice, renamePairedDevice, onPairedDevicesChanged } from '@/api/tauri'
import { uiConfirm } from '@/composables/useConfirm'
import { useRemotePanel } from '@/composables/useRemotePanel'
import { useRemoteControl } from '@/composables/useRemoteControl'
import { pairedDeviceDisplayNames, namesToMaterializeOnRemove } from '@/utils/device-label'

const { t, locale } = useI18n()
const { open: openRemotePanel } = useRemotePanel()

const devices = ref<PairedDevice[]>([])
const loading = ref(false)
/** 拉取在途时又来了刷新请求（设备上线/断开事件）：在途那次可能已返回旧在线态，
 *  结束后补拉一次，不让这次事件被吞掉 */
const dirty = ref(false)
const error = ref('')
/** 正在移除的设备 secret（同一时间只处理一台） */
const removing = ref<string | null>(null)
let pollTimer: number | null = null
let unlistenDevices: (() => void) | null = null

/** 就地重命名：editing = 正在编辑的设备 secret；editingOriginal = 进入编辑时的显示名 */
const editing = ref<string | null>(null)
const editingValue = ref('')
const editingOriginal = ref('')
const editInput = ref<HTMLInputElement | null>(null)
let renameSeq = 0

// 远程开关/操作逻辑与「远程访问」弹窗共用（useRemoteControl）；本页自有一套 UI
const rc = useRemoteControl(() => true, { onChanged: () => { void load() } })

const status = computed(() => rc.status.value)
const connected = computed(() => !!status.value?.enabled && !!status.value?.brokerConnected)
const canControl = computed(() => connected.value && !status.value?.legacyOwned)

/** 开关的显示态：已开启（含 Broker 启动中、旧版占用）为勾选 */
const remoteOn = computed(() => !!status.value?.enabled)
/** 旧版占用 / Broker 启动中：开关锁定，改用旁边的按钮操作 */
const toggleDisabled = computed(() => {
  if (rc.starting.value || rc.stopping.value) return true
  if (!status.value) return true
  if (status.value.legacyOwned) return true
  return status.value.enabled && !status.value.brokerConnected
})
const needsRetry = computed(() => !!status.value?.enabled && !status.value.brokerConnected && !status.value.legacyOwned)

/** 状态徽标：开启后显示中继/局域网连通性 */
const stateChip = computed(() => {
  const s = status.value
  if (!s) return null
  if (!s.enabled) return { kind: 'off', text: t('remoteStateOff') }
  if (s.legacyOwned || !s.brokerConnected) return { kind: 'warn', text: t('remoteStateOn') }
  if (s.relayEnabled && !s.relayConnected) return { kind: 'warn', text: `${t('remoteStateOn')} · ${t('remoteRelayDisconnected')}` }
  const net = s.relayEnabled
    ? (s.lanRunning ? `${t('remoteRelayConnected')} · ${t('remoteLanRunning')}` : t('remoteRelayConnected'))
    : (s.lanRunning ? t('remoteLanRunning') : '')
  return { kind: 'on', text: net ? `${t('remoteStateOn')} · ${net}` : t('remoteStateOn') }
})

const onlineCount = computed(() => devices.value.filter(d => d.online).length)

/** 显示名：手动名字 > 自动标签（重名加序号）> 「设备 N」 */
const displayNames = computed(() =>
  pairedDeviceDisplayNames(devices.value, i => t('remoteDeviceName', { index: i })),
)

function formatTime(ms: number | null): string {
  if (!ms) return t('remoteDeviceUnknownTime')
  return new Date(ms).toLocaleString(locale.value, { dateStyle: 'medium', timeStyle: 'short' })
}

async function load() {
  if (loading.value) {
    dirty.value = true
    return
  }
  loading.value = true
  try {
    devices.value = await listPairedDevices()
    error.value = ''
  } catch (err) {
    error.value = String(err)
  } finally {
    loading.value = false
    if (dirty.value) {
      dirty.value = false
      void load()
    }
  }
}

/** 打开「远程访问」弹窗（与工具栏入口同一个）：二维码/连接码只在那里展示 */
function openModal() {
  openRemotePanel()
}

/** 开关：勾选 = 开启，取消 = 停止（立即断开所有连接，无二次确认，与弹窗一致） */
async function handleToggle(e: Event) {
  const input = e.target as HTMLInputElement
  if (input.checked) await rc.enableRemote()
  else await rc.stopRemote()
  // 失败时回弹到真实状态
  input.checked = !!rc.status.value?.enabled
}

/**
 * 函数 ref：输入框位于 v-for 内，字符串 ref 会被 Vue 收集成数组（取到的是数组而非元素）。
 * 卸载回调（el 为 null）只在当前引用已脱离 DOM 时才清空——切换编辑另一台设备时，
 * 新输入框可能先挂载、旧的后卸载，不能把新的清掉
 */
function setEditInput(el: unknown) {
  if (el) {
    editInput.value = el as HTMLInputElement
  } else if (editInput.value && !editInput.value.isConnected) {
    editInput.value = null
  }
}

/** 进入编辑：输入框预填当前显示名（自动标签/「设备 N」也照原样显示） */
async function startRename(device: PairedDevice, index: number) {
  const seq = ++renameSeq
  editingOriginal.value = displayNames.value[index] ?? ''
  editingValue.value = editingOriginal.value
  editing.value = device.secret
  await nextTick()
  // 快速连点两台设备时，只聚焦最后一次
  if (seq !== renameSeq) return
  const el = editInput.value
  if (!el) return
  fitNameInput(el)
  el.focus()
  el.select()
}

/** 输入框宽度跟随文字：与原文字占位一致，不撑开也不留空白框 */
function fitNameInput(el: HTMLInputElement) {
  el.style.width = '0'
  el.style.width = `${Math.max(el.scrollWidth, 24) + 2}px`
}

function cancelRename() {
  renameSeq++
  editing.value = null
}

/** 回车/失焦退出编辑：内容有变化才保存，没变化直接退出 */
async function commitRename(device: PairedDevice) {
  // enter 提交后 blur 再次触发：editing 已清空，直接返回
  if (editing.value !== device.secret) return
  renameSeq++
  const original = editingOriginal.value
  const next = editingValue.value.trim()
  editing.value = null
  if (next === original) return
  // 物化名单在改名前、按改名前的列表取（改名后重名关系变化，现算会丢后缀）
  const prev = devices.value
  const namesBefore = displayNames.value
  try {
    devices.value = await renamePairedDevice(device.secret, next)
    // 改名同样会让其他自动名漂移（如唯一重名消失 → 后缀消失），同删除一样物化
    await materializeAutoNames(prev, namesBefore, device.secret)
    error.value = ''
  } catch (err) {
    error.value = t('remoteRenameFailed', { error: String(err) })
  }
}

/**
 * 把变更前列表中无手动名设备的旧显示名（自动标签/重名后缀/「设备 N」）固化为手动名，
 * 跳过 skipSecret（刚被删除/刚被手动改名的设备）。删除、改名都会改变其他设备的
 * 自动名（位置前移 / 重名关系变化），变更后其余设备名字不再漂移。
 * 名单必须用变更前的列表与显示名算好再传入——变更后位置前移、重名消失，现算会把
 * 重排后的名字固化进去（设备 3 变设备 2 / 后缀消失正是要避免的）。
 * 单台失败不中断（该设备退回自动名按现状漂移，主操作本身已成功）。
 */
async function materializeAutoNames(prev: PairedDevice[], namesBefore: string[], skipSecret: string) {
  const toMaterialize = namesToMaterializeOnRemove(prev, namesBefore)
  for (let i = 0; i < prev.length; i++) {
    const name = toMaterialize[i]
    if (!name || prev[i].secret === skipSecret) continue
    try {
      devices.value = await renamePairedDevice(prev[i].secret, name)
    } catch { /* 物化失败保持自动名 */ }
  }
}

async function handleRemove(device: PairedDevice) {
  const ok = await uiConfirm(t('remoteDeviceRemoveConfirm'), { danger: true })
  if (!ok) return
  removing.value = device.secret
  error.value = ''
  try {
    const prev = devices.value
    const namesBefore = displayNames.value
    devices.value = await removePairedDevice(device.secret)
    await materializeAutoNames(prev, namesBefore, device.secret)
    error.value = ''
  } catch (err) {
    error.value = t('remoteDeviceRemoveFailed', { error: String(err) })
  } finally {
    removing.value = null
  }
}

onMounted(() => {
  void load()
  // 设备上线/断开由后端推 paired-devices-changed，即时刷新
  void onPairedDevicesChanged(() => { void load() }).then((un) => {
    unlistenDevices = un
  })
  // 低频兜底：状态镜像等慢变量校准（在线状态以即时事件为准）
  pollTimer = window.setInterval(() => {
    void load()
  }, 30_000)
})

onUnmounted(() => {
  if (pollTimer !== null) {
    clearInterval(pollTimer)
    pollTimer = null
  }
  unlistenDevices?.()
  unlistenDevices = null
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

.setting-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.card-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.card-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.setting-label {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
}

.setting-hint {
  font-size: 12px;
  color: var(--text-tertiary);
}

/* 总开关：放不下时状态整体换到下一行右对齐 */
.access-card {
  flex-wrap: wrap;
  row-gap: 8px;
}

.access-toggle {
  width: 16px;
  height: 16px;
  accent-color: var(--accent-color);
  cursor: pointer;
  flex-shrink: 0;
}

.access-toggle:disabled {
  cursor: not-allowed;
  opacity: 0.5;
}

.state-chip {
  font-size: 12px;
  padding: 3px 8px;
  border-radius: 10px;
  white-space: nowrap;
  margin-left: auto;
}

.state-chip.on {
  color: var(--status-success, #4caf50);
  background: rgba(76, 175, 80, 0.1);
}

.state-chip.warn {
  color: #d39e00;
  background: rgba(211, 158, 0, 0.1);
}

.state-chip.off {
  color: var(--text-tertiary);
  background: var(--bg-primary);
}

/* 通用按钮 */
.btn {
  padding: 4px 12px;
  background: transparent;
  color: var(--text-secondary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  font-size: 12px;
  cursor: pointer;
  font-family: var(--font-sans);
  white-space: nowrap;
  flex-shrink: 0;
  transition: all 0.15s;
}

.btn:hover:not(:disabled) {
  background: var(--hover-bg);
  color: var(--text-primary);
}

.btn.primary {
  color: var(--accent-primary);
  border-color: var(--accent-primary);
}

.btn.danger {
  color: var(--status-error);
}

.btn.danger:hover:not(:disabled) {
  background: rgba(196, 92, 74, 0.08);
  color: var(--status-error);
}

.btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

/* 刷新密钥待确认态：转警示色（破坏性操作递进提示，与弹窗一致） */
.btn.armed,
.btn.armed:hover:not(:disabled) {
  border-color: var(--error-color);
  color: var(--error-color);
  background: transparent;
}

.inline-error {
  margin-top: 8px;
  font-size: 12px;
  color: var(--status-error, #d9534f);
  word-break: break-all;
}

/* 已配对设备 */
.devices-block {
  margin-top: 24px;
}

.devices-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px 12px;
}

.devices-title {
  display: flex;
  align-items: baseline;
  gap: 10px;
  flex-wrap: wrap;
}

.devices-header .section-heading {
  margin-bottom: 8px;
}

.devices-count {
  font-size: 12px;
  color: var(--text-tertiary);
  white-space: nowrap;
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
  flex-wrap: wrap;
}

/* 设备名：按钮形态（点击重命名），外观与普通文字一致 */
.device-name {
  padding: 0;
  border: none;
  background: transparent;
  font-family: inherit;
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  cursor: text;
  text-align: left;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  border-bottom: 1px dashed transparent;
}

.device-name:hover:not(:disabled) {
  border-bottom-color: var(--text-tertiary);
}

/* 改名输入框：外观与原文字一致（同字号/字重/颜色、无边框盒子），
   仅以一条细下划线示意可编辑 */
.name-input {
  font: inherit;
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  background: transparent;
  border: none;
  border-bottom: 1px solid var(--accent-color);
  border-radius: 0;
  padding: 0 0 1px;
  margin-bottom: 1px;
  max-width: 100%;
  min-width: 24px;
  outline: none;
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

/* 刷新密钥 */
.ops-card {
  margin-top: 24px;
}

.security-desc {
  margin-top: 16px;
  font-size: 12px;
  color: var(--text-tertiary);
  line-height: 1.6;
}
</style>
