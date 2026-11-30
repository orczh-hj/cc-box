import { describe, expect, it } from 'vitest'
import { ref, nextTick } from 'vue'
import { useEditorFormSync } from '@/composables/useEditorFormSync'

interface Form {
  title: string
}

function setup(initialMode: 'form' | 'text') {
  const form = ref<Form>({ title: 'a' })
  const text = ref('a')
  const mode = ref<'form' | 'text'>(initialMode)
  const sync = useEditorFormSync({
    form,
    text,
    isFormMode: () => mode.value === 'form',
    build: f => f.title,
    // 空标题视为结构非法
    parse: (t, current) => (t.trim() ? { ...current, title: t } : null),
  })
  return { form, text, mode, ...sync }
}

describe('useEditorFormSync', () => {
  // 表单模式：表单改动实时生成文本
  it('EditorSync_FormRegeneratesText_1', async () => {
    const s = setup('form')
    s.form.value = { title: 'b' }
    await nextTick()
    expect(s.text.value).toBe('b')
  })

  // 文本模式：表单改动不覆盖用户正在编辑的文本
  it('EditorSync_TextModeNoOverwrite_2', async () => {
    const s = setup('text')
    s.form.value = { title: 'b' }
    await nextTick()
    expect(s.text.value).toBe('a')
  })

  // 失焦提交：合法 → 回填表单；非法 → 返回 false 且表单保持不变
  it('EditorSync_CommitValidAndInvalid_3', () => {
    const s = setup('text')
    s.text.value = 'new'
    expect(s.commitFromText()).toBe(true)
    expect(s.form.value.title).toBe('new')

    s.text.value = '   '
    expect(s.commitFromText()).toBe(false)
    expect(s.form.value.title).toBe('new')
  })

  // 表单模式下失焦提交：回填表单触发的 form watcher 不得把用户刚输入的文本
  // 重新生成为规范形式覆盖掉（syncing 守卫）——build 与原文格式不同时才测得出
  it('EditorSync_NoEchoAfterCommit_4', async () => {
    const form = ref<Form>({ title: 'a' })
    const text = ref('a')
    const { commitFromText } = useEditorFormSync({
      form,
      text,
      isFormMode: () => true,
      // 规范形式：去掉首尾空白（与用户输入不同）
      build: f => f.title.trim(),
      parse: (t, current) => (t.trim() ? { ...current, title: t } : null),
    })

    text.value = '  x  '
    expect(commitFromText()).toBe(true)
    expect(form.value.title).toBe('  x  ')
    await nextTick()

    expect(text.value).toBe('  x  ')
  })
})
