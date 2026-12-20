/**
 * Provider 分类辅助（从 providerPresets.ts 迁出——该文件为同步脚本生成物，
 * 只导出预设数组；本文件承载手写的分类展示逻辑）
 */
import type { ProviderPreset, ProviderCategory } from '@/types/provider'

/**
 * 上游分类明显错位的预设：运行时改类，不动生成物。
 * 国际厂商的官方接口被上游归到「国内官方 / 第三方」，应归「官方」
 */
const CATEGORY_OVERRIDES: Record<string, ProviderCategory> = {
  'OpenAI API': 'official',
  'Mistral AI': 'official',
  Codex: 'official',
  'Gemini Native': 'official',
  'GitHub Copilot': 'official',
  'xAI (Grok)': 'official',
}

/** 「常用」分类的内容与顺序。名称须与预设一致（测试守卫：改名后这里会红） */
export const FEATURED_PRESETS = [
  // 官方
  'Claude Official',
  'OpenAI API',
  'Codex',
  'Gemini Native',
  'GitHub Copilot',
  // 国内官方
  'DeepSeek',
  'Kimi For Coding',
  'Zhipu GLM',
  '千问AI平台 Coding Plan',
  'MiniMax',
  '火山 Coding Plan',
  'Volcengine Doubao',
  // 聚合
  'OpenRouter',
  'SiliconFlow',
  'PackyCode',
  'AiHubMix',
  // 本机
  'Ollama',
  'LM Studio',
]

/** 「常用」分类的筛选值（不是 ProviderCategory，只在面板里用） */
export const FEATURED_CATEGORY = 'featured'

/** 获取分类标签（i18n 之外的兜底，正常展示走 categoryLabelKey） */
export function getCategoryLabel(category?: ProviderCategory): string {
  if (!category) return ''
  const labels: Record<ProviderCategory, string> = {
    official: 'Official',
    cn_official: 'CN',
    cloud_provider: 'Cloud',
    aggregator: 'Aggregator',
    third_party: 'Third-party',
    local: 'Local',
    custom: 'Custom',
    omo: 'OMO',
    'omo-slim': 'OMO Slim',
  }
  return labels[category] || category
}

const LABEL_KEYS: Partial<Record<ProviderCategory, string>> = {
  official: 'categoryOfficial',
  cn_official: 'categoryCn',
  aggregator: 'categoryAggregator',
  cloud_provider: 'categoryCloud',
  third_party: 'categoryThirdParty',
  local: 'categoryLocal',
}

/** 分类对应的 i18n 键；没有对应文案的分类返回空串（不显示标签） */
export function categoryLabelKey(category?: ProviderCategory): string {
  return category ? LABEL_KEYS[category] ?? '' : ''
}

/** 面板里可见的预设：应用分类覆盖，去掉隐藏项与「自定义」（它有独立入口） */
export function displayPresets(presets: ProviderPreset[]): ProviderPreset[] {
  return presets
    .filter(p => !p.hidden && p.category !== 'custom')
    .map(p => {
      const category = CATEGORY_OVERRIDES[p.name]
      return category && category !== p.category ? { ...p, category } : p
    })
}

/** 按分类筛选预设 */
export function filterPresetsByCategory(presets: ProviderPreset[], category?: ProviderCategory): ProviderPreset[] {
  const visible = displayPresets(presets)
  if (!category) return visible
  return visible.filter(p => p.category === category)
}

/** 「常用」预设，按 FEATURED_PRESETS 的顺序；名单里找不到的名称跳过 */
export function featuredPresets(presets: ProviderPreset[]): ProviderPreset[] {
  const byName = new Map(displayPresets(presets).map(p => [p.name, p]))
  return FEATURED_PRESETS.map(name => byName.get(name)).filter((p): p is ProviderPreset => !!p)
}
