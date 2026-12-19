<template>
  <div class="providers-section">
    <div class="section-header">
      <h2 class="section-title">{{ t('apiProviders') }}</h2>
      <p class="section-desc">{{ t('providersDesc') }}</p>
    </div>

    <div class="toolbar">
      <button class="btn-primary" @click="showPresetPanel = true">
        <span class="btn-icon">+</span>
        {{ t('addProvider') }}
      </button>
      <button class="btn-secondary" @click="showCommonPanel = true">
        {{ t('editCommonConfig') }}
      </button>
      <button
        v-if="isTauriEnv"
        class="btn-secondary"
        :disabled="openingUserConfig"
        @click="handleOpenUserConfig"
      >
        {{ t('openUserConfig') }}
      </button>
      <button
        v-if="providersStore.hasCcSwitchDb"
        class="btn-secondary"
        @click="handleImportCcSwitch"
      >
        {{ t('importFromCcSwitch') }}
      </button>
    </div>

    <div v-if="providersStore.isLoading" class="loading-state">
      {{ t('loading') }}
    </div>

    <div v-else-if="providersStore.providers.length === 0" class="empty-state">
      <p>{{ t('noProviders') }}</p>
      <p class="empty-hint">{{ t('noProvidersHint') }}</p>
    </div>

    <ProviderList
      v-else
      :providers="providersStore.providers"
      :active-id="providersStore.activeProviderId"
      :testing-id="testingId"
      @activate="handleActivate"
      @edit="handleEdit"
      @test="handleTest"
      @delete="handleDelete"
      @reorder="handleReorder"
    />

    <!-- 预设选择面板 -->
    <ProviderPresetPanel
      v-if="showPresetPanel"
      @close="showPresetPanel = false"
      @select="handleSelectPreset"
    />

    <!-- 通用配置面板 -->
    <CommonConfigPanel
      v-if="showCommonPanel"
      :config="providersStore.commonConfig"
      :initial-settings="commonPanelInitialSettings"
      :source-json="providerSourceJson"
      @close="handleCloseCommonPanel"
      @save="handleSaveCommon"
    />

    <!-- 编辑面板 -->
    <ProviderEditPanel
      v-if="editingProvider"
      :key="editingProvider.id"
      :provider="editingProvider"
      :saved="!isNewProvider"
      :common-config="providersStore.commonConfig"
      @close="handleEditClose"
      @save="handleSaveProvider"
      @open-common-config="handleOpenCommonConfig"
    />

    <!-- 测试结果对话框 -->
    <div v-if="testResult" class="confirm-overlay" @click.self="testResult = null">
      <div class="confirm-dialog">
        <p class="confirm-text">
          <span :class="testResult.success ? 'test-success' : 'test-fail'">
            {{ testResult.success ? t('connectionSuccess') : t('connectionFailed') }}
          </span>
        </p>
        <p class="confirm-hint">{{ testResultText }}</p>
        <p v-if="testResult.latencyMs != null" class="confirm-hint">
          {{ t('latency', { ms: testResult.latencyMs }) }}
        </p>
        <div class="confirm-actions">
          <button class="btn-cancel" @click="testResult = null">{{ t('close') }}</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useProvidersStore } from '@/stores/providers'
import { useCodexOauthStore } from '@/stores/codex-oauth'
import { providerErrorCode, providerErrorDetail, providerErrorKey, providerErrorText } from '@/utils/provider-errors'
import ProviderList from '../providers/ProviderList.vue'
import ProviderPresetPanel from '../providers/ProviderPresetPanel.vue'
import CommonConfigPanel from '../providers/CommonConfigPanel.vue'
import ProviderEditPanel from '../providers/ProviderEditPanel.vue'
import type { Provider, ProviderPreset } from '@/types/provider'
import { useToast } from '@/composables/useToast'
import { uiConfirm } from '@/composables/useConfirm'
import { openClaudeUserSettings } from '@/api/provider'
import { isTauriEnv } from '@/api/platform'

const { t, te } = useI18n()
const providersStore = useProvidersStore()

const hasMessage = (key: string) => typeof te === 'function' && te(key)
/** 后端错误（`code: detail`）→ 按 locale 渲染；没有文案的显示原文 */
function providerFailureText(err: unknown): string {
  return providerErrorText(t, hasMessage, err)
}

const showPresetPanel = ref(false)
const showCommonPanel = ref(false)
const editingProvider = ref<Provider | null>(null)

// 全局通知（ToastHost 渲染，自动消失、可点击关闭）
const toast = useToast()
const isNewProvider = ref(false)
const commonPanelInitialSettings = ref<Record<string, any> | null>(null)
const providerSourceJson = ref<Record<string, any> | null>(null)
const testingId = ref<string | null>(null)
const testResult = ref<{ success: boolean; message: string; code?: string; latencyMs: number | null } | null>(null)
const openingUserConfig = ref(false)

/** 测试结果弹层文字：成功用后端的成功文案；失败按稳定错误码渲染（旧后端的自由文本原样显示） */
const testResultText = computed(() => {
  const result = testResult.value
  if (!result) return ''
  if (result.success) return result.message || t('connectionSuccess')
  const code = result.code || providerErrorCode(result.message)
  const key = providerErrorKey(code)
  if (code && hasMessage(key)) return t(key, { detail: providerErrorDetail(result.message) })
  return result.message || t('connectionFailed')
})

onMounted(() => {
  providersStore.loadProvidersConfig()
  // ChatGPT 订阅的登录状态（卡片与编辑面板展示；失败不打扰 Provider 列表）
  void useCodexOauthStore().load()
})

/** 在文件管理器中打开用户级 Claude 配置所在目录并选中文件（~/.claude/settings.json 或 CLAUDE_CONFIG_DIR 下） */
async function handleOpenUserConfig() {
  if (openingUserConfig.value) return
  openingUserConfig.value = true
  try {
    await openClaudeUserSettings()
  } catch (err) {
    console.error('Open user config failed:', err)
    toast.error(t('openUserConfigFailed', { error: String(err) }), 5000)
  } finally {
    openingUserConfig.value = false
  }
}

async function handleActivate(id: string) {
  // 激活（含重复激活同一 Provider）必须有可见反馈：此前静默成功，用户无法确认已生效
  try {
    await providersStore.activate(id)
    const name = providersStore.providers.find(p => p.id === id)?.name
    toast.success(t('providerActivated', { name: name ?? id }), 5000)
  } catch (err) {
    console.error('Activate failed:', err)
    toast.error(t('providerActivateFailed', { error: providerFailureText(err) }), 6000)
  }
}

function handleEdit(provider: Provider) {
  editingProvider.value = provider
  isNewProvider.value = false
}

/** 删除 Provider：破坏性操作，先经项目统一确认框（uiConfirm，红色确认键），取消不删 */
async function handleDelete(id: string) {
  const provider = providersStore.providers.find(p => p.id === id)
  if (!provider) return
  const ok = await uiConfirm(`${t('confirmDeleteProvider', { name: provider.name })}\n${t('irreversible')}`, {
    danger: true,
    okText: t('delete'),
  })
  if (!ok) return
  try {
    await providersStore.remove(id)
  } catch (err) {
    console.error('Delete failed:', err)
  }
}

function handleTest(provider: Provider) {
  testingId.value = provider.id
  testResult.value = null
  providersStore.testConnection(provider.id)
    .then(result => {
      testResult.value = result
    })
    .catch(err => {
      testResult.value = { success: false, code: providerErrorCode(err), message: t('testFailed', { error: providerFailureText(err) }), latencyMs: null }
    })
    .finally(() => {
      testingId.value = null
    })
}

async function handleReorder(newOrder: string[]) {
  await providersStore.reorder(newOrder)
}

async function handleSelectPreset(preset: ProviderPreset) {
  showPresetPanel.value = false
  editingProvider.value = providersStore.createLocalFromPreset(preset)
  isNewProvider.value = true
}

async function handleSaveCommon(settings: Record<string, any>) {
  try {
    await providersStore.updateCommon(settings)
    showCommonPanel.value = false
    commonPanelInitialSettings.value = null
  } catch (err) {
    console.error('Save common config failed:', err)
  }
}

function handleCloseCommonPanel() {
  showCommonPanel.value = false
  commonPanelInitialSettings.value = null
  providerSourceJson.value = null
}

function handleOpenCommonConfig(currentJson: Record<string, any>) {
  commonPanelInitialSettings.value = null
  providerSourceJson.value = currentJson
  showCommonPanel.value = true
}

function handleEditClose() {
  editingProvider.value = null
  isNewProvider.value = false
}

async function handleSaveProvider(provider: Provider) {
  try {
    if (isNewProvider.value) {
      await providersStore.create(provider)
    } else {
      await providersStore.update(provider.id, {
        name: provider.name,
        settingsConfig: provider.settingsConfig,
        notes: provider.notes,
        meta: provider.meta
      })
    }
    editingProvider.value = null
    isNewProvider.value = false
    // 保存只写 providers.json；需用户显式激活才会写入 ~/.claude/settings.json
    toast.success(t('providerSavedNeedActivate'), 5000)
  } catch (err) {
    console.error('Save provider failed:', err)
    toast.error(t('providerSaveFailed'), 6000)
  }
}

async function handleImportCcSwitch() {
  try {
    const result = await providersStore.importCcSwitch()
    if (result.count > 0) {
      const parts = [t('importSuccess', { count: result.count })]
      if (result.importedCommonConfig) parts.push(t('commonConfigImported'))
      if (result.activeProviderName) parts.push(t('activeProvider', { name: result.activeProviderName }))
      toast.success(parts.join(' · '), 5000)
    } else {
      toast.info(t('noProvidersToImport'))
    }
  } catch (err) {
    console.error('Import failed:', err)
    toast.error(t('importFailed'), 6000)
  }
}
</script>

<style scoped>
.providers-section {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.section-header {
  margin-bottom: 8px;
}

.section-title {
  font-size: 18px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0 0 8px 0;
}

.section-desc {
  font-size: 13px;
  color: var(--text-secondary);
  margin: 0;
}

.toolbar {
  display: flex;
  gap: 12px;
}

.btn-primary {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 16px;
  background: var(--accent-color);
  color: white;
  border: none;
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
  transition: opacity 0.15s;
}

.btn-primary:hover {
  opacity: 0.9;
}

.btn-icon {
  font-size: 16px;
}

.btn-secondary {
  padding: 8px 16px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
  transition: background 0.15s;
}

.btn-secondary:hover {
  background: var(--hover-bg);
}

.loading-state,
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 60px 20px;
  color: var(--text-secondary);
  font-size: 14px;
}

.empty-hint {
  font-size: 12px;
  margin-top: 8px;
}

.confirm-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.3);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 300;
}

.confirm-dialog {
  background: var(--bg-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-lg);
  padding: 24px;
  /* 手机视口内收缩（100vw - 弹窗 padding - 视口边距） */
  min-width: min(320px, calc(100vw - 64px));
  box-shadow: var(--shadow-xl);
}

.confirm-text {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  margin: 0 0 6px 0;
}

.confirm-hint {
  font-size: 12px;
  color: var(--text-tertiary);
  margin: 0 0 20px 0;
}

.confirm-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}

.confirm-actions .btn-cancel {
  padding: 7px 18px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-md);
  font-size: 13px;
  cursor: pointer;
  font-family: var(--font-sans);
}
.confirm-actions .btn-cancel:hover { background: var(--hover-bg); }

.test-success { color: var(--status-success, #22c55e); }
.test-fail { color: var(--status-error, #ef4444); }
</style>
