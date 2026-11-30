<template>
  <Teleport to="body">
    <Transition name="modal">
      <div v-if="visible" class="modal-overlay" @click.self="$emit('close')">
        <div class="remote-modal">
          <header class="modal-header">
            <h2>{{ t('remoteTitle') }}</h2>
            <button class="close-btn" @click="$emit('close')">
              <img src="@/assets/icons/close.svg" :alt="t('close')" />
            </button>
          </header>

          <div class="modal-body">
            <p v-if="loading" class="hint">{{ t('loading') }}</p>

            <!-- 旧版 CC-Box 占用设备入口：设备级多实例控制暂不可用 -->
            <template v-else-if="status?.legacyOwned">
              <p class="hint role-hint legacy-hint">{{ t('remoteLegacyOwned') }}</p>
              <p class="hint security-hint">{{ t('remoteSecurityHint') }}</p>
              <button class="stop-btn" :disabled="stopping" @click="stopRemote">
                {{ t('remoteStop') }}
              </button>
            </template>

            <template v-else-if="status?.enabled && status?.brokerConnected">
              <!-- 安全逻辑说明（顶部）：令牌认证 / 停止即断 / 刷新密钥作废全部设备 -->
              <p class="hint security-hint">{{ t('remoteSecurityHint') }}</p>

              <!-- 所有窗口内容一致：设备级状态由 Broker 镜像下发，不展示宿主/数量 -->
              <p v-if="status.lanError" class="hint warn-hint">
                {{ t('remoteLanUnavailable', { error: status.lanError }) }}
              </p>
              <p v-else-if="status.relayEnabled && !status.relayConnected" class="hint warn-hint">
                {{ t('remoteRelayDisconnected') }}
              </p>

              <!-- 模式切换：默认公网中继，勾选切局域直连。所有实例都可选——
                   中继状态（含配对码）由 Gateway 镜像同步，成员面板同样可扫 -->
              <label class="lan-toggle">
                <input type="checkbox" v-model="lanOnly" />
                <span>{{ t('remoteLanOnly') }}</span>
              </label>

              <!-- 局域直连 -->
              <template v-if="lanOnly">
                <p class="hint">{{ t('remoteQrHint') }}</p>
                <div class="qr-wrap">
                  <img v-if="qrDataUrl" :src="qrDataUrl" alt="QR" />
                </div>
                <div class="url-row">
                  <code class="url-text">{{ status.url }}</code>
                  <button class="copy-btn" @click="copyUrl">
                    {{ copied ? t('remoteCopied') : t('remoteCopyUrl') }}
                  </button>
                </div>
              </template>

              <!-- 公网中继（默认） -->
              <template v-else>
                <p class="hint">{{ t('remoteRelayPairHint') }}</p>
                <template v-if="status.relayPairUrl">
                  <div class="qr-wrap">
                    <img v-if="relayQrDataUrl" :src="relayQrDataUrl" alt="QR" />
                  </div>
                  <div class="url-row">
                    <code class="url-text">{{ status.relayPairUrl }}</code>
                    <button class="copy-btn" @click="copyRelayUrl">
                      {{ copiedRelay ? t('remoteCopied') : t('remoteCopyUrl') }}
                    </button>
                  </div>
                </template>
                <!-- 未配置中继地址：提示去启动面板配置 -->
                <p v-else-if="!status.relayEnabled" class="hint">{{ t('remoteRelayNotConfigured') }}</p>
                <div v-else class="relay-status">
                  <span class="dot pulsing"></span>
                  <span>{{ t('remoteRelayConnecting') }}</span>
                </div>
              </template>

              <!-- 操作行：所有实例一致（更新连接码 / 刷新密钥 / 停止远程） -->
              <div class="action-row">
                <button
                  v-if="!lanOnly && status.relayEnabled"
                  class="refresh-btn"
                  :disabled="refreshingPair || rotating || stopping"
                  @click="refreshPairCode"
                >
                  {{ refreshingPair ? t('loading') : t('remoteRefreshPair') }}
                </button>
                <button
                  class="refresh-btn rotate-btn"
                  :class="{ armed: rotateArmed }"
                  :disabled="rotating || stopping || refreshingPair"
                  @click="handleRotateSecret"
                >
                  {{ rotating ? t('loading') : rotateArmed ? t('remoteRotateConfirm') : t('remoteRotateSecret') }}
                </button>
              </div>
              <button
                class="stop-btn"
                :disabled="stopping || rotating"
                @click="stopRemote"
              >
                {{ t('remoteStop') }}
              </button>
            </template>

            <!-- 已开启但 Broker 尚未连上：显示启动中并提供重试 -->
            <div v-else-if="status?.enabled" class="enable-block">
              <p class="hint">{{ t('remoteBrokerStarting') }}</p>
              <button class="enable-btn" :disabled="starting" @click="enableRemote">
                {{ starting ? t('loading') : t('remoteBrokerRetry') }}
              </button>
            </div>

            <!-- 未开启：不自动启动（安全阻断由用户显式操作），点按钮开启 -->
            <div v-else-if="!error" class="enable-block">
              <p class="hint">{{ t('remoteEnableHint') }}</p>
              <button class="enable-btn" :disabled="starting" @click="enableRemote">
                {{ starting ? t('loading') : t('remoteEnable') }}
              </button>
            </div>

            <p v-if="error" class="error-text">{{ error }}</p>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useRemoteControl } from '@/composables/useRemoteControl'

const props = defineProps<{ visible: boolean }>()
const emit = defineEmits<{ close: [] }>()

const { t } = useI18n()

// 逻辑与「设置-远程」共用（useRemoteControl）；弹窗只负责展示二维码/连接码
const {
  status, qrDataUrl, relayQrDataUrl,
  loading, starting, stopping, error,
  copied, copiedRelay,
  refreshingPair, rotateArmed, rotating,
  lanOnly,
  enableRemote, stopRemote, refreshPairCode, handleRotateSecret,
  copyUrl, copyRelayUrl,
} = useRemoteControl(
  () => props.visible,
  { onStopped: () => emit('close') },
)
</script>

<style scoped>
.modal-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.45);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.remote-modal {
  width: 360px;
  max-width: calc(100vw - 48px);
  background: var(--bg-primary);
  border: 1px solid var(--border-color);
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.25);
  overflow: hidden;
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 18px;
  border-bottom: 1px solid var(--border-color);
}

.modal-header h2 {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}

.close-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border: none;
  background: transparent;
  cursor: pointer;
  border-radius: 4px;
}

.close-btn img {
  width: 16px;
  height: 16px;
}

.close-btn:hover {
  background: var(--hover-bg);
}

.modal-body {
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
}

.hint {
  font-size: 13px;
  color: var(--text-secondary);
  text-align: center;
}

.qr-wrap {
  background: #fff;
  padding: 6px;
  border-radius: 8px;
}

.qr-wrap img {
  display: block;
  width: 180px;
  height: 180px;
}

.url-row {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
}

.url-text {
  flex: 1;
  min-width: 0;
  font-size: 11px;
  color: var(--text-secondary);
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  padding: 7px 10px;
  word-break: break-all;
  user-select: all;
}

.copy-btn {
  flex-shrink: 0;
  padding: 7px 12px;
  border: none;
  border-radius: 6px;
  background: var(--accent-color);
  color: #fff;
  font-size: 12px;
  cursor: pointer;
}

.copy-btn:hover {
  opacity: 0.9;
}

/* 更新一次性连接码（次级按钮：不同于复制的主色动作） */
.refresh-btn {
  padding: 7px 12px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
}

.refresh-btn:hover {
  background: var(--hover-bg);
  color: var(--text-primary);
}

.refresh-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.stop-btn {
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--error-color);
  font-size: 12px;
  cursor: pointer;
  padding: 6px 10px;
}

.stop-btn:hover {
  background: var(--hover-bg);
}

.stop-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

/* 刷新密钥：常态沿用次级样式；待确认态转警示色（破坏性操作递进提示） */
.rotate-btn.armed {
  border-color: var(--error-color);
  color: var(--error-color);
}

.rotate-btn.armed:hover {
  background: var(--hover-bg);
  color: var(--error-color);
}

/* 操作行：连接码更新/刷新密钥/停止横排省纵向高度，窄屏自动换行 */
.action-row {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 6px;
  width: 100%;
}

/* 安全逻辑说明（顶部）：小一号弱化，不与主流程争夺注意力 */
.security-hint {
  font-size: 11px;
  line-height: 1.6;
  opacity: 0.85;
  max-width: 320px;
  margin-bottom: 2px;
}

.warn-hint {
  color: #d39e00;
  font-size: 11px;
  line-height: 1.6;
  max-width: 320px;
}

.legacy-hint {
  color: #d39e00;
  font-size: 12px;
  line-height: 1.7;
  max-width: 320px;
}

/* 未开启状态：显式开启入口（安全阻断——远程默认不通） */
.enable-block {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 14px;
  padding: 8px 0;
}

.enable-btn {
  padding: 10px 28px;
  border: none;
  border-radius: 6px;
  background: var(--accent-color);
  color: #fff;
  font-size: 13px;
  cursor: pointer;
}

.enable-btn:hover {
  opacity: 0.9;
}

.enable-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.error-text {
  font-size: 12px;
  color: var(--error-color);
  text-align: center;
  word-break: break-all;
}

/* 模式切换（默认公网中继 ↔ 局域直连） */
.lan-toggle {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: var(--text-secondary);
  cursor: pointer;
  user-select: none;
}

.lan-toggle input {
  width: 14px;
  height: 14px;
  accent-color: var(--accent-color);
  cursor: pointer;
}

/* 中继连接中状态 */
.relay-status {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: var(--text-secondary);
  padding: 8px 0;
}

.relay-status .dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.relay-status .dot.pulsing {
  background: #f0b460;
  animation: relay-pulse 1.5s ease-in-out infinite;
}

@keyframes relay-pulse {
  50% { opacity: 0.4; }
}

.modal-enter-active,
.modal-leave-active {
  transition: opacity 0.15s ease;
}

.modal-enter-from,
.modal-leave-to {
  opacity: 0;
}
</style>
