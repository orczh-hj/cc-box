import { describe, it, expect } from 'vitest'
import { providerPresets } from '@/config/providerPresets'
import { getCategoryLabel, filterPresetsByCategory } from '@/config/providerCategories'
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
})
