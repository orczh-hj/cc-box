import { ref, watch, onUnmounted } from 'vue'
import QRCode from 'qrcode'
import { copyText } from '@/api/platform'
import { getRemoteStatus, setRemoteEnabled, refreshRelayPairCode, rotateRemoteSecret } from '@/api/tauri'
import type { RemoteStatus } from '@/types'

/**
 * 远程访问控制逻辑（单一实现）：「远程访问」弹窗与「设置-远程」共用，
 * 两处各用各的 UI。
 *
 * @param active 返回面板是否可见；为 true 期间打开并轮询状态，置 false 停止轮询、
 *              复位刷新密钥的待确认态
 * @param hooks.onStopped 用户停止远程成功后调用（弹窗据此关闭）
 * @param hooks.onChanged  开启/停止/刷新密钥成功后调用（已配对设备列表据此刷新）
 */
export function useRemoteControl(
  active: () => boolean,
  hooks: { onStopped?: () => void; onChanged?: () => void } = {},
) {
  const status = ref<RemoteStatus | null>(null)
  const qrDataUrl = ref('')
  const relayQrDataUrl = ref('')
  const loading = ref(false)
  const starting = ref(false)
  const stopping = ref(false)
  const copied = ref(false)
  const copiedRelay = ref(false)
  const error = ref('')
  /** 连接码手动更新中（等待 relay 往返新码） */
  const refreshingPair = ref(false)
  /** 刷新密钥：两段式确认（arm → 4s 内再点执行）与执行中状态 */
  const rotateArmed = ref(false)
  const rotating = ref(false)
  let rotateArmTimer: number | null = null
  /** 局域直连模式（默认公网中继） */
  const lanOnly = ref(false)
  /** 中继状态轮询（连接/配对码异步就绪） */
  let relayPollTimer: number | null = null

  watch(active, (v) => {
    if (v) void open()
    else {
      stopRelayPoll()
      resetRotateArm()
    }
  }, { immediate: true })

  // 组件卸载兜底清轮询与待确认定时器（watch 之外的最后一道清理）
  onUnmounted(() => {
    stopRelayPoll()
    resetRotateArm()
  })

  function stopRelayPoll() {
    if (relayPollTimer !== null) {
      clearInterval(relayPollTimer)
      relayPollTimer = null
    }
  }

  async function refreshRelayQr() {
    if (!status.value?.relayPairUrl) return
    relayQrDataUrl.value = await QRCode.toDataURL(status.value.relayPairUrl, {
      width: 220,
      margin: 1,
      color: { dark: '#1e1e1e', light: '#ffffff' },
    })
  }

  function startRelayPoll() {
    stopRelayPoll()
    // 关闭面板后不再启动新轮询（open/rotate 等 await 返回时可能已关闭）
    if (!active()) return
    // 面板打开期间持续轮询（get_remote_status 轻量）：既等配对码就绪，
    // 也在码过期后触发按需重申（pair.created 到达即刷新二维码）
    relayPollTimer = window.setInterval(async () => {
      if (!active()) {
        stopRelayPoll()
        return
      }
      // 不提前退出：Broker 可能从启动中转为在线，或从 legacy 接管完成
      try {
        const s = await getRemoteStatus()
        const prev = status.value
        status.value = s
        // 首次连上 Broker：按真实能力选择默认视图（之后尊重用户手动切换）。
        // 与 applyStatus 同一规则：中继未就绪不保底切局域
        if (!prev?.brokerConnected && s.brokerConnected) {
          lanOnly.value = s.lanRunning && !s.relayEnabled
        }
        if (s.url && s.url !== prev?.url) {
          qrDataUrl.value = await QRCode.toDataURL(s.url, {
            width: 220,
            margin: 1,
            color: { dark: '#1e1e1e', light: '#ffffff' },
          })
        }
        if (s.relayPairUrl && s.relayPairUrl !== prev?.relayPairUrl) {
          await refreshRelayQr()
        }
      } catch {
        // 忽略轮询失败
      }
    }, 2000)
  }

  /** 依据状态生成二维码并启动中继轮询（open 与 enableRemote 共用） */
  async function applyStatus(s: RemoteStatus) {
    status.value = s
    // 默认公网中继视图；只有中继未配置且局域网可用时才默认局域视图。
    // 中继「已配置但未连上/配对码未出」不保底切局域——新用户刚开启远程时
    // 中继总晚几秒就绪，保底会把局域访问码当成默认入口展示
    lanOnly.value = s.lanRunning && !s.relayEnabled
    if (s.url) {
      qrDataUrl.value = await QRCode.toDataURL(s.url, {
        width: 220,
        margin: 1,
        color: { dark: '#1e1e1e', light: '#ffffff' },
      })
    }
    if (s.relayPairUrl) {
      await refreshRelayQr()
    }
    // 面板打开期间持续轮询：等 Broker 上线 / legacy 接管 / 配对码就绪
    startRelayPoll()
  }

  /** 打开面板只查状态——不自动开启（远程通断由用户显式控制，安全可控） */
  async function open() {
    loading.value = true
    error.value = ''
    qrDataUrl.value = ''
    relayQrDataUrl.value = ''
    try {
      const s = await getRemoteStatus()
      await applyStatus(s)
    } catch (e) {
      error.value = String(e)
    } finally {
      loading.value = false
    }
  }

  /** 显式开启远程（生成 token 并启动服务器） */
  async function enableRemote() {
    if (starting.value) return
    starting.value = true
    error.value = ''
    try {
      const s = await setRemoteEnabled(true)
      await applyStatus(s)
      hooks.onChanged?.()
    } catch (e) {
      error.value = String(e)
    } finally {
      starting.value = false
    }
  }

  async function copyRelayUrl() {
    if (!status.value?.relayPairUrl) return
    try {
      await copyText(status.value.relayPairUrl)
      copiedRelay.value = true
      setTimeout(() => { copiedRelay.value = false }, 2000)
    } catch {
      // 忽略复制失败
    }
  }

  /** 手动更新一次性连接码：等后端拿到新码（含 relay 往返），成功后原位刷新
   *  URL 与二维码——不走 applyStatus（其中继保底逻辑会在码暂空时误切局域视图）。
   *  返回是否成功（设置页据此提示去弹窗扫码） */
  async function refreshPairCode(): Promise<boolean> {
    if (refreshingPair.value) return false
    refreshingPair.value = true
    error.value = ''
    let ok = false
    try {
      const s = await refreshRelayPairCode()
      status.value = s
      if (s.relayPairUrl) {
        await refreshRelayQr()
      }
      ok = true
    } catch (e) {
      error.value = String(e)
    } finally {
      refreshingPair.value = false
    }
    return ok
  }

  async function stopRemote() {
    if (stopping.value) return
    stopping.value = true
    try {
      await setRemoteEnabled(false)
      hooks.onStopped?.()
      hooks.onChanged?.()
    } catch (e) {
      error.value = String(e)
    } finally {
      stopping.value = false
    }
  }

  /** 刷新密钥两段式：首次点击进入待确认（4s 未确认自动复位），再点执行 */
  function handleRotateSecret() {
    if (rotating.value) return
    if (!rotateArmed.value) {
      rotateArmed.value = true
      if (rotateArmTimer !== null) window.clearTimeout(rotateArmTimer)
      rotateArmTimer = window.setTimeout(() => { rotateArmed.value = false }, 4000)
      return
    }
    void doRotate()
  }

  async function doRotate() {
    rotating.value = true
    resetRotateArm()
    error.value = ''
    try {
      // 轮换 + 重启服务 + 中继重连完成后返回最新状态：旧二维码/连接码全部
      // 失效，新配对码经轮询（pair.created）到位后原位刷新
      const s = await rotateRemoteSecret()
      await applyStatus(s)
      hooks.onChanged?.()
    } catch (e) {
      error.value = String(e)
    } finally {
      rotating.value = false
    }
  }

  function resetRotateArm() {
    rotateArmed.value = false
    if (rotateArmTimer !== null) {
      window.clearTimeout(rotateArmTimer)
      rotateArmTimer = null
    }
  }

  async function copyUrl() {
    if (!status.value?.url) return
    try {
      await copyText(status.value.url)
      copied.value = true
      setTimeout(() => { copied.value = false }, 2000)
    } catch {
      // 忽略复制失败
    }
  }

  return {
    status, qrDataUrl, relayQrDataUrl,
    loading, starting, stopping, error,
    copied, copiedRelay,
    refreshingPair, rotateArmed, rotating,
    lanOnly,
    enableRemote, stopRemote, refreshPairCode, handleRotateSecret,
    copyUrl, copyRelayUrl,
  }
}
