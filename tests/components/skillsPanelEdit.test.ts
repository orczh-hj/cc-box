import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { setActivePinia, createPinia } from 'pinia'

const mockT = vi.fn((key: string) => key)
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: mockT }),
  createI18n: () => ({ global: { locale: { value: 'en' } } }),
}))

vi.mock('@/api/tauri', () => ({
  getAllSkills: vi.fn().mockResolvedValue([]),
  getAllAgents: vi.fn().mockResolvedValue([]),
  getAllMcpServers: vi.fn().mockResolvedValue([]),
  getAllPlugins: vi.fn().mockResolvedValue([]),
  getHookList: vi.fn().mockResolvedValue([]),
  setSkillEnabled: vi.fn().mockResolvedValue([]),
  setAgentEnabled: vi.fn().mockResolvedValue([]),
  setMcpServerEnabled: vi.fn().mockResolvedValue([]),
  setPluginEnabled: vi.fn().mockResolvedValue([]),
  setHookEnabled: vi.fn().mockResolvedValue([]),
  getSkillSource: vi.fn().mockResolvedValue(['---\nname: demo\ndescription: "d"\n---\n\nbody', 'C:/x/SKILL.md']),
  saveSkill: vi.fn().mockResolvedValue(undefined),
  deleteSkill: vi.fn().mockResolvedValue(undefined),
  openInFileManager: vi.fn().mockResolvedValue(undefined),
  checkSkills: vi.fn().mockResolvedValue([]),
}))

vi.mock('@/api/transport', () => ({
  transport: { listen: vi.fn().mockResolvedValue(() => {}) },
}))

vi.mock('@/api/platform', () => ({
  isTauriEnv: false,
  copyText: vi.fn().mockResolvedValue(undefined),
}))

vi.mock('@/composables/useDocsHelp', () => ({
  useDocsHelp: () => ({ open: vi.fn() }),
}))

import SkillsPanel from '@/components/skills/SkillsPanel.vue'
import { useSidebarStore } from '@/stores/sidebar'

describe('SkillsPanel 点击编辑打开弹窗', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  // 行内「编辑」点击 → 编辑弹窗出现（回归：点击无响应）
  it('SkillsPanel_EditClickOpensEditor_1', async () => {
    const sidebar = useSidebarStore()
    sidebar.skills = [
      { name: 'demo', description: 'd', sourceType: 'user', enabled: true },
    ] as never
    const w = mount(SkillsPanel, {
      global: { stubs: { Teleport: true, Transition: false } },
    })
    await flushPromises()
    // 行卡片上的编辑按钮 → 编辑弹窗 visible 置真，且带入被点的 skill
    const editBtn = w.find('.edit-btn')
    expect(editBtn.exists()).toBe(true)
    const editorBefore = w.findComponent({ name: 'SkillEditor' })
    expect(editorBefore.props('visible')).toBe(false)

    await editBtn.trigger('click')
    await flushPromises()
    const editor = w.findComponent({ name: 'SkillEditor' })
    expect(editor.props('visible')).toBe(true)
    expect(editor.props('skill')).toMatchObject({ name: 'demo' })
  })
})
