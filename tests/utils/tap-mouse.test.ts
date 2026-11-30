import { describe, it, expect } from 'vitest'
import { buildTapMouseInit } from '@/utils/tap-mouse'

// tap → 合成 MouseEvent 参数换算（手机端点击切光标补齐路径的纯函数部分）
describe('buildTapMouseInit', () => {
  // 页面坐标扣掉滚动偏移后作为 client 坐标；固定为左键、冒泡、可取消
  it('TapMouseInit_ConvertsPageToClientCoords_1', () => {
    const noScroll = buildTapMouseInit(120, 80, 1, 0, 0)
    expect(noScroll!.clientX).toBe(120)
    expect(noScroll!.clientY).toBe(80)

    // 页面有滚动偏移时扣除 scrollX/scrollY
    const scrolled = buildTapMouseInit(320, 240, 1, 20, 40)
    expect(scrolled!.clientX).toBe(300)
    expect(scrolled!.clientY).toBe(200)

    expect(scrolled!.button).toBe(0)
    expect(scrolled!.bubbles).toBe(true)
    expect(scrolled!.cancelable).toBe(true)
  })

  // 坐标缺失或为 NaN/Infinity（惯性等派生的手势事件）时跳过合成
  it('TapMouseInit_RejectsInvalidCoords_1', () => {
    expect(buildTapMouseInit(undefined, 80, 1, 0, 0)).toBeNull()
    expect(buildTapMouseInit(120, undefined, 1, 0, 0)).toBeNull()
    expect(buildTapMouseInit(NaN, 80, 1, 0, 0)).toBeNull()
    expect(buildTapMouseInit(120, Infinity, 1, 0, 0)).toBeNull()
  })

  // 单击 detail=1、双击 detail=2，与浏览器原生事件语义一致
  it('TapMouseInit_MapsTapCountToDetail_1', () => {
    expect(buildTapMouseInit(0, 0, 1, 0, 0)!.detail).toBe(1)
    expect(buildTapMouseInit(0, 0, 2, 0, 0)!.detail).toBe(2)
    // tapCount 缺失按单击处理
    expect(buildTapMouseInit(0, 0, undefined, 0, 0)!.detail).toBe(1)
  })
})
