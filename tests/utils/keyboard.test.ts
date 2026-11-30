import { describe, it, expect } from 'vitest'
import { isUndoShortcut, READLINE_UNDO } from '@/utils/keyboard'

function mk(partial: Partial<KeyboardEvent>): KeyboardEvent {
  return {
    key: 'z',
    shiftKey: false,
    altKey: false,
    ctrlKey: false,
    metaKey: false,
    ...partial,
  } as KeyboardEvent
}

describe('isUndoShortcut', () => {
  // macOS: Cmd+Z 命中
  it('IsUndoShortcut_Mac_CmdZ_001', () => {
    expect(isUndoShortcut(mk({ metaKey: true }), true)).toBe(true)
  })

  // macOS: Cmd+Shift+Z 不命中（预留给 redo）
  it('IsUndoShortcut_Mac_CmdShiftZ_NotMatch_001', () => {
    expect(isUndoShortcut(mk({ metaKey: true, shiftKey: true }), true)).toBe(false)
  })

  // Windows: Ctrl+Z 命中
  it('IsUndoShortcut_Win_CtrlZ_001', () => {
    expect(isUndoShortcut(mk({ ctrlKey: true }), false)).toBe(true)
  })

  // 带多余修饰键或非 Z 键时不命中
  it.each([
    ['macOS Ctrl+Z（保留终端 SIGTSTP 行为）', { ctrlKey: true }, true],
    ['Windows Ctrl+Shift+Z', { ctrlKey: true, shiftKey: true }, false],
    ['Windows Ctrl+Alt+Z', { ctrlKey: true, altKey: true }, false],
    ['Windows Ctrl+A（非 Z 键）', { ctrlKey: true, key: 'a' }, false],
  ])('IsUndoShortcut_NotMatch_001 %s', (_, partial, isMac) => {
    expect(isUndoShortcut(mk(partial), isMac)).toBe(false)
  })

  // CapsLock 开启时 key='Z' 但 shiftKey=false，应正常命中（用户仍想触发 undo）
  it('IsUndoShortcut_Win_CapsLockZ_001', () => {
    expect(isUndoShortcut(mk({ ctrlKey: true, key: 'Z' }), false)).toBe(true)
  })

  // readline undo 字节为 0x1F
  it('ReadlineUndo_Byte_001', () => {
    expect(READLINE_UNDO).toBe('\x1f')
    expect(READLINE_UNDO.charCodeAt(0)).toBe(0x1f)
  })
})
