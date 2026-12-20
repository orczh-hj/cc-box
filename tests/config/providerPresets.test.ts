import { describe, it, expect } from 'vitest'
import { providerPresets } from '@/config/providerPresets'
import {
  FEATURED_PRESETS,
  categoryLabelKey,
  featuredPresets,
  filterPresetsByCategory,
  getCategoryLabel,
} from '@/config/providerCategories'
import type { ProviderPreset, ProviderCategory } from '@/types/provider'

describe('getCategoryLabel', () => {
  // 未知分类字符串 "future_type" 原样返回
  it('CategoryLabel_Unknown_001', () => {
    expect(getCategoryLabel('future_type' as ProviderCategory)).toBe('future_type')
  })
})

describe('filterPresetsByCategory', () => {
  // 设置 category="official" 时只返回 official 预设
  it('FilterPresets_ByCategory_001', () => {
    const result = filterPresetsByCategory(providerPresets, 'official')
    expect(result.length).toBeGreaterThan(0)
    expect(result.every(p => p.category === 'official')).toBe(true)
  })

  // hidden=true 的预设被排除
  it('FilterPresets_ExcludeHidden_001', () => {
    const presetsWithHidden: ProviderPreset[] = [
      { name: 'Visible', websiteUrl: '', settingsConfig: { env: {} }, category: 'official' },
      { name: 'Hidden', websiteUrl: '', settingsConfig: { env: {} }, category: 'official', hidden: true },
    ]
    const result = filterPresetsByCategory(presetsWithHidden, 'official')
    expect(result).toHaveLength(1)
    expect(result[0].name).toBe('Visible')
  })

  // 设置无匹配的 category "omo" 时返回空数组
  it('FilterPresets_NoMatch_001', () => {
    const result = filterPresetsByCategory(providerPresets, 'omo')
    expect(result).toEqual([])
  })

  // 「自定义」有独立入口，不进分类列表；不传分类即「全部」，同样不含它
  it('FilterPresets_All_ExcludeCustom_002', () => {
    expect(filterPresetsByCategory(providerPresets).some(p => p.category === 'custom')).toBe(false)
    expect(filterPresetsByCategory(providerPresets, 'local').length).toBeGreaterThan(0)
  })

  // 上游把国际厂商的官方接口归错了类：OpenAI API / Gemini Native / GitHub Copilot / Codex / xAI / Mistral
  // 应出现在「官方」，不再出现在「国内」「第三方」
  it('FilterPresets_OfficialOverride_003', () => {
    const official = filterPresetsByCategory(providerPresets, 'official').map(p => p.name)
    for (const name of ['Claude Official', 'OpenAI API', 'Mistral AI', 'Codex', 'Gemini Native', 'GitHub Copilot', 'xAI (Grok)']) {
      expect(official, name).toContain(name)
    }
    const cn = filterPresetsByCategory(providerPresets, 'cn_official').map(p => p.name)
    expect(cn).not.toContain('OpenAI API')
    expect(cn).not.toContain('Mistral AI')
    const third = filterPresetsByCategory(providerPresets, 'third_party').map(p => p.name)
    expect(third).not.toContain('Gemini Native')
    expect(third).not.toContain('GitHub Copilot')
  })
})

describe('常用预设', () => {
  // 名单里的名称都必须对得上真实预设：上游改名 / 下架后这里会红，而不是让条目悄悄从「常用」里消失
  it('Featured_AllNamesExist_001', () => {
    expect(featuredPresets(providerPresets).map(p => p.name)).toEqual(FEATURED_PRESETS)
  })

  // 「常用」顺序 = 名单顺序（先官方、再国内、聚合、本机），不是拼音序
  it('Featured_Order_002', () => {
    const names = featuredPresets(providerPresets).map(p => p.name)
    expect(names.slice(0, 3)).toEqual(['Claude Official', 'OpenAI API', 'Codex'])
    expect(names.slice(-2)).toEqual(['Ollama', 'LM Studio'])
  })

  // 面板上的分类小字走 i18n：每个可见分类都有文案键
  it('CategoryLabelKey_AllVisible_001', () => {
    const visibleCategories = new Set(filterPresetsByCategory(providerPresets).map(p => p.category))
    for (const category of visibleCategories) {
      expect(categoryLabelKey(category), category).not.toBe('')
    }
  })
})
