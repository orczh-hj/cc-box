<template>
  <div ref="listRef" class="provider-list">
    <ProviderCard
      v-for="provider in localProviders"
      :key="provider.id"
      :provider="provider"
      :is-active="provider.id === activeId"
      :is-testing="provider.id === testingId"
      :usage="providersStore.usage[provider.id]"
      @activate="$emit('activate', provider.id)"
      @edit="$emit('edit', provider)"
      @test="$emit('test', provider)"
      @delete="$emit('delete', provider.id)"
      @refresh-usage="id => void providersStore.refreshUsage(id)"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import { useDraggable } from 'vue-draggable-plus'
import ProviderCard from './ProviderCard.vue'
import type { Provider } from '@/types/provider'
import { useProvidersStore } from '@/stores/providers'

const props = defineProps<{
  providers: Provider[]
  activeId: string | null
  testingId: string | null
}>()

const emit = defineEmits<{
  activate: [id: string]
  edit: [provider: Provider]
  test: [provider: Provider]
  delete: [id: string]
  reorder: [ids: string[]]
}>()

const listRef = ref<HTMLElement | null>(null)
const localProviders = ref<Provider[]>([...props.providers])
const providersStore = useProvidersStore()

watch(() => props.providers, (val) => {
  localProviders.value = [...val]
}, { deep: true })

// 额度查询的触发点放列表层：面板挂载时配置还没加载完（列表为空），卡片自己的
// onMounted 会拿到空列表、永远不查；列表到位（含重载、新增）后对每张卡触发一次。
// ensureUsage 自己按缓存去重（5 分钟内、不支持的厂商、没填 Key 的都不查）
watch(
  () => props.providers.map(p => p.id),
  ids => {
    for (const id of ids) void providersStore.ensureUsage(id)
  },
  { immediate: true },
)

useDraggable(listRef, localProviders, {
  animation: 150,
  handle: '.drag-handle',
  forceFallback: true,
  onUpdate() {
    emit('reorder', localProviders.value.map(p => p.id))
  }
})
</script>

<style scoped>
.provider-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
</style>
