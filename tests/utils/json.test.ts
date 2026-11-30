import { describe, it, expect } from 'vitest'
import { deepMergeSettings, replaceInSettings } from '@/utils/json'

describe('deepMergeSettings', () => {
  // 顶层覆盖/新增/空对象：叶值覆盖、新 key 添加、null 覆盖、空 source/target 原样
  it.each([
    ['source 覆盖同名叶值', { a: 1 }, { a: 2 }, { a: 2 }],
    ['source 新 key 被添加', { a: 1 }, { b: 2 }, { a: 1, b: 2 }],
    ['source null 值覆盖 target', { a: 1 }, { a: null }, { a: null }],
    ['空 source 返回 target 不变', { a: 1 }, {}, { a: 1 }],
    ['空 target 返回 source', {}, { a: 1 }, { a: 1 }],
  ])('DeepMerge_TopLevel_001 %s', (_, target, source, expected) => {
    expect(deepMergeSettings(target, source)).toEqual(expected)
  })

  // 嵌套对象递归合并而非整体替换
  it('DeepMerge_Nested_001', () => {
    const target = { a: { x: 1 } }
    const source = { a: { y: 2 } }
    const result = deepMergeSettings(target, source)
    expect(result).toEqual({ a: { x: 1, y: 2 } })
  })

  // 数组在 source 中直接替换 target 数组
  it('DeepMerge_Array_001', () => {
    const target = { a: [1] }
    const source = { a: [2] }
    const result = deepMergeSettings(target, source)
    expect(result).toEqual({ a: [2] })
  })

  // source 为非对象类型时替换整个 target
  it('DeepMerge_SourcePrimitive_001', () => {
    const target = { a: 1 }
    const source = 'str'
    const result = deepMergeSettings(target, source)
    expect(result).toBe('str')
  })
})

describe('replaceInSettings', () => {
  // 顶层字符串 / 数组元素中的 ${TOKEN} 被替换；不含占位符的值不修改
  it.each([
    ['顶层字符串值', { url: 'https://api.example.com/${TOKEN}' }, { url: 'https://api.example.com/abc123' }],
    ['数组元素', { items: ['${TOKEN}', 'static'] }, { items: ['abc123', 'static'] }],
    ['不含占位符', { key: 'no placeholder here' }, { key: 'no placeholder here' }],
  ])('ReplaceInSettings_Flat_001 %s', (_, obj, expected) => {
    expect(replaceInSettings(obj, '${TOKEN}', 'abc123')).toEqual(expected)
  })

  // 替换嵌套对象中的 ${TOKEN} 占位符
  it('ReplaceInSettings_Nested_001', () => {
    const obj = { config: { endpoint: 'https://${TOKEN}/v1' } }
    const result = replaceInSettings(obj, '${TOKEN}', 'myhost')
    expect(result).toEqual({ config: { endpoint: 'https://myhost/v1' } })
  })

  // 同一字符串中 ${TOKEN} 出现两次时全部替换
  it('ReplaceInSettings_MultipleOccur_001', () => {
    const obj = { path: '${TOKEN}/api/${TOKEN}' }
    const result = replaceInSettings(obj, '${TOKEN}', 'demo')
    expect(result).toEqual({ path: 'demo/api/demo' })
  })
})
