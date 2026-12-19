// @vitest-environment node
// xterm 字形字体串前导空格补丁：微信 XWeb 内核拒绝以空白开头的 ctx.font（见补丁注释）
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { patchXtermFontLeadingSpace } from '../../scripts/lib/patch-xterm-font'

const ADDON_WEBGL_MJS = resolve('node_modules/@xterm/addon-webgl/lib/addon-webgl.mjs')

/** addon-webgl 上游写法（压缩前后形态一致）：`${fontStyle} ${fontWeight} ${size}px ${family}`，
 *  fontStyle 为空串时整个字符串以空格开头 */
const FIXTURE = 'function f(c,X,Y,F){c.font=`${X} ${Y} ${26}px ${F}`;}'

/** 跑改写后的函数，读实际赋给 ctx.font 的字符串 */
function assignedFont(code: string, style: string, weight: string): string {
  const ctx: { font?: string } = {}
  new Function(`return (${code})`)()(ctx, style, weight, 'monospace')
  return ctx.font ?? ''
}

describe('patchXtermFontLeadingSpace（ctx.font 前导空格）', () => {
  it('XtermFontLeadingSpace_Fixture_001', () => {
    // 守护必要性：上游写法在非斜体时确实产生前导空格
    expect(assignedFont(FIXTURE, '', 'normal')).toBe(' normal 26px monospace')

    const { code, count } = patchXtermFontLeadingSpace(FIXTURE)
    expect(count).toBe(1)
    // CSS font 简写的规范形态：空白分隔、首尾无空白
    expect(assignedFont(code, '', 'normal')).toBe('normal 26px monospace')
    expect(assignedFont(code, '', 'bold')).toBe('bold 26px monospace')
    // 斜体（首段非空）不得被改坏
    expect(assignedFont(code, 'italic', 'normal')).toBe('italic normal 26px monospace')
  })

  it('XtermFontLeadingSpace_Idempotent_001', () => {
    const once = patchXtermFontLeadingSpace(FIXTURE)
    const twice = patchXtermFontLeadingSpace(once.code)
    expect(twice.count).toBe(0)
    expect(twice.code).toBe(once.code)
  })

  it('XtermFontLeadingSpace_NoFalsePositive_001', () => {
    // 首段不是插值（无前导空格可能）的字体串不动
    const safe = 'c.font=`normal ${Y} ${26}px ${F}`;c.font=`${26}px ${F}`;c.font=`${X}px ${F}`'
    expect(patchXtermFontLeadingSpace(safe).count).toBe(0)
  })
})

describe('patchXtermFontLeadingSpace（真实依赖）', () => {
  it('XtermFontLeadingSpace_RealDeps_001', () => {
    const source = readFileSync(ADDON_WEBGL_MJS, 'utf8')
    const { code, count } = patchXtermFontLeadingSpace(source)
    // 当前版本恰有两处：图集栅格化（TextureAtlas，样式段是标识符）与真彩色填充
    // （BaseRenderLayer._getFont，压缩后样式段是条件表达式）。数量变化说明 xterm 升级后
    // 上游形态变了：复核补丁是否完整命中/是否还需要
    expect(count, 'addon-webgl 中带前导空格的字体串应恰为 2 处').toBe(2)
    // 两处都必须被改写（守护「只命中一处」的漏网）
    expect(code.match(/`\.trim\(\)/g)?.length).toBe(2)
    // 改写后不得再有漏网的同形态串（再跑一次应零命中）
    expect(patchXtermFontLeadingSpace(code).count).toBe(0)
  })
})
