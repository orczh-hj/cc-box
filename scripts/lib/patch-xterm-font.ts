import type { Plugin } from 'vite'

/**
 * 去掉 xterm 字体串的前导空格（微信安卓内置浏览器终端字形缩成 10px 的根因）。
 *
 * 背景（2026-12-15，WebUI 在微信里「格子正常、字形极小」，其他浏览器正常）：
 * @xterm/addon-webgl 设 canvas 字体串的写法是
 *   `${fontStyle} ${fontWeight} ${fontSize * dpr}px ${fontFamily}`
 * 非斜体时 fontStyle 是空串，整个字符串以空格开头。微信 XWeb 内核
 * （UA Chrome/156，当天热更后出现）对以空白开头的 ctx.font 赋值**静默拒绝**，
 * 上下文停在默认的 `10px sans-serif`——字形图集里的字全被画成 10px 系统字体，
 * 而格子尺寸走 measureText 不受影响，于是每个格子是正常大小、里面的字却极小。
 * Chromium 144/159 及 XWeb 旧版都接受该写法，所以只在微信出现、且当天热更后才出现。
 *
 * 真机取数（?termdiag 已移除）：去掉前导空格后同一字符串被接受；小数、normal、
 * 字体族列表均非原因。xterm 核心包 WidthCache 对同一模板串本就 `.trim()`，
 * addon-webgl 漏了——本补丁补上等价的 `.trim()`，对接受的内核是纯等价改写。
 *
 * 命中两处：图集栅格化（TextureAtlas）与真彩色单元格填充（BaseRenderLayer._getFont）。
 * xterm 升级后是否仍需要，由 tests/scripts/xterm-font-leading-space.test.ts 守护。
 */

/** `${样式} ${字重} ${尺寸}px ${字体族}` 且其后未跟 `.trim()`。
 *  样式段在压缩产物里可能是标识符（`X`）也可能是条件表达式（`c?"italic":""`），
 *  故按「不含花括号/反引号的表达式」匹配 */
const LEADING_SPACE_FONT_RE = /`\$\{([^`{}]+)\} \$\{([\w$]+)\} (\$\{[^`{}]*\}px \$\{[^`{}]*\})`(?!\.trim\(\))/g

export function patchXtermFontLeadingSpace(code: string): { code: string; count: number } {
  let count = 0
  const patched = code.replace(LEADING_SPACE_FONT_RE, (_match: string, style: string, weight: string, rest: string) => {
    count += 1
    // rest 形如 `${…}px ${…}`，自带花括号，不能再包一层
    return '`${' + style + '} ${' + weight + '} ' + rest + '`.trim()'
  })
  return { code: patched, count }
}

export function patchXtermFontLeadingSpacePlugin(): Plugin {
  let totalPatched = 0

  return {
    name: 'cc-box:patch-xterm-font-leading-space',
    apply: 'build',
    enforce: 'pre',
    transform(code, id) {
      const cleanId = id.split('?')[0]
      if (!/@xterm\/[^/]+\/lib\/[^/]+\.mjs$/.test(cleanId)) return null

      const { code: patched, count } = patchXtermFontLeadingSpace(code)
      if (count === 0) return null
      totalPatched += count
      this.info(`[cc-box] trimmed ${count} leading-space font string(s) in ${cleanId}`)
      return { code: patched, map: null }
    },
    buildEnd() {
      if (totalPatched === 0) {
        this.warn(
          '[cc-box] xterm font leading-space workaround matched nothing in this build; ' +
            'upstream may have fixed it — review scripts/lib/patch-xterm-font.ts'
        )
      }
    },
  }
}
