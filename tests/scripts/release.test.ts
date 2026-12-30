import { describe, it, expect, afterEach } from 'vitest'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
// release.js 是 CJS,module.exports 经 Vitest 互操作为默认导出
import releaseModule from '../../scripts/release.js'

const { generateLatestJson, changelogHasEntry, bumpVersion, changelogTopVersion, expectedArtifactNames, artifactsPresent, winPathToWsl } = releaseModule as {
  generateLatestJson: (p: Record<string, unknown>) => Record<string, any>
  changelogHasEntry: (content: string, version: string) => boolean
  bumpVersion: (v: string, t: string) => string
  changelogTopVersion: (content: string) => string | null
  expectedArtifactNames: (v: string) => Record<'win' | 'mac' | 'wsl', string[]>
  artifactsPresent: (dir: string, names: string[]) => boolean
  winPathToWsl: (p: string) => string
}

describe('changelogHasEntry（CHANGELOG 幂等查重,格式无 v 前缀）', () => {
  const content = '# Changelog\n\n## [0.16.0] - 2026-10-21\n\n### Features\n- X\n'

  // 已含版本段 → true(断点续跑跳过依据)
  it('ReleaseScript_ChangelogIdempotent_001', () => {
    expect(changelogHasEntry(content, '0.16.0')).toBe(true)
  })

  // 未含版本 → false;带 v 前缀的错误格式不误命中(写入格式无 v)
  it('ReleaseScript_ChangelogIdempotent_002', () => {
    expect(changelogHasEntry(content, '0.17.0')).toBe(false)
    expect(changelogHasEntry('# Changelog\n\n## [v0.16.0] - 2026-10-21\n', '0.16.0')).toBe(false)
  })
})

describe('bumpVersion', () => {
  it('ReleaseScript_BumpVersion_001', () => {
    expect(bumpVersion('0.15.9', 'patch')).toBe('0.15.10')
    expect(bumpVersion('0.15.9', 'minor')).toBe('0.16.0')
    expect(bumpVersion('0.15.9', 'major')).toBe('1.0.0')
  })
})

describe('changelogTopVersion（断点锁定:--bump 重跑不得二次 bump 的依据）', () => {
  // 取顶部第一个版本段——中断重跑时锁定该版本
  it('ReleaseScript_ChangelogTopVersion_001', () => {
    const content = '# Changelog\n\n## [0.16.0] - 2026-10-21\n\n### Features\n- X\n\n## [0.15.1] - 2026-10-20\n'
    expect(changelogTopVersion(content)).toBe('0.16.0')
  })

  // 无版本段 → null;格式带 v 前缀不识别（写入格式无 v）
  it('ReleaseScript_ChangelogTopVersion_002', () => {
    expect(changelogTopVersion('# Changelog\n')).toBeNull()
    expect(changelogTopVersion('# Changelog\n\n## [v0.16.0] - 2026-10-21\n')).toBeNull()
  })
})

describe('generateLatestJson（双格式 updater 清单）', () => {
  const files = [
    { name: 'CC-Box_0.16.0_x64-setup.exe', path: 'a.exe' },
    { name: 'CC-Box_0.16.0_x64-setup.exe.sig', path: 'a.exe.sig' },
    { name: 'CC-Box.app.tar.gz', path: 't.tar.gz' },
    { name: 'CC-Box.app.tar.gz.sig', path: 't.sig' },
    { name: 'CC-Box_0.16.0_aarch64.dmg', path: 'm.dmg' },
    { name: 'CC-Box_0.16.0_amd64.AppImage', path: 'l.AppImage' },
    { name: 'CC-Box_0.16.0_amd64.AppImage.sig', path: 'l.sig' },
  ]
  const json = generateLatestJson({
    version: 'v0.16.0',
    releaseNotes: 'notes here',
    files,
    bucketName: 'cc-box',
    endpoint: 'oss-cn-beijing.aliyuncs.com',
    readFileContent: (p: string) => (p ? `sig(${p})` : ''),
    getFileSize: (p: string) => (p ? 123 : 0),
  })

  // version 字段无 v 前缀（Tauri 官方 updater 格式;OSS 幂等校验依赖此格式）
  it('ReleaseScript_LatestJsonVersion_001', () => {
    expect(json.version).toBe('0.16.0')
    expect(json.notes).toBe('notes here')
  })

  // 下载地址契约：`https://<bucket>.<endpoint>/cc-box/v<版本>/<文件名>`（updater 按此下载，
  // 路径格式错 = 更新 404）；macOS 架构从 dmg 文件名推断
  it('ReleaseScript_LatestJsonPlatforms_002', () => {
    expect(json.platforms['darwin-aarch64'].url).toBe(
      'https://cc-box.oss-cn-beijing.aliyuncs.com/cc-box/v0.16.0/CC-Box.app.tar.gz',
    )
    expect(json.platforms['windows-x86_64'].url).toBe(
      'https://cc-box.oss-cn-beijing.aliyuncs.com/cc-box/v0.16.0/CC-Box_0.16.0_x64-setup.exe',
    )
    expect(json.platforms['linux-x86_64'].signature).toBe('sig(l.sig)')
  })

  // 旧版本点击「查看更新说明」跳转的地址
  it('ReleaseScript_LatestJsonReleaseNotesUrl_004', () => {
    expect(json.release_notes_url).toBe('https://github.com/orczh-hj/cc-box/releases/tag/v0.16.0')
  })

  // 旧版本兼容格式 assets 三平台齐全
  it('ReleaseScript_LatestJsonLegacyAssets_003', () => {
    expect(json.assets.windows.url).toContain('-setup.exe')
    expect(json.assets.macos.url).toContain('.dmg')
    expect(json.assets.linux.size).toBe(123)
  })
})

describe('expectedArtifactNames（--local 三平台产物命名契约,共 7 个）', () => {
  // 真值来源 = Tauri v2 bundle 输出命名(产品_版本_架构),且必须与 release.js 里
  // ossAlreadyDone 的 HEAD 检查名、generateLatestJson 的文件匹配名一致——
  // 三处任何一处漂移,OSS 幂等/updater 清单/产物收集就会错位
  it('ReleaseScript_ArtifactNames_001', () => {
    const n = expectedArtifactNames('0.16.0')
    expect(n.win).toEqual(['CC-Box_0.16.0_x64-setup.exe', 'CC-Box_0.16.0_x64-setup.exe.sig'])
    // mac updater 包是 Tauri createUpdaterArtifacts 的固定命名(无版本/架构后缀),
    // 与本文件 GitHub 资产名、OSS url 用的真名一致
    expect(n.mac).toEqual(['CC-Box_0.16.0_aarch64.dmg', 'CC-Box.app.tar.gz', 'CC-Box.app.tar.gz.sig'])
    expect(n.wsl).toEqual(['CC-Box_0.16.0_amd64.AppImage', 'CC-Box_0.16.0_amd64.AppImage.sig'])
    expect([...n.win, ...n.mac, ...n.wsl]).toHaveLength(7)
  })

  // 带 v 前缀传入归一(--local 传无 v 版本号,--oss-only 传带 v tag,两路共用此函数)
  it('ReleaseScript_ArtifactNames_002', () => {
    expect(expectedArtifactNames('v0.16.0').win).toEqual(expectedArtifactNames('0.16.0').win)
  })

  // 命名与 generateLatestJson 的匹配契约互相咬合:7 个名字喂进去,
  // 三平台 signature/url 全部非空(收集器拼错名字会在这里现形)
  it('ReleaseScript_ArtifactNames_003', () => {
    const v = '0.17.32'
    const all = Object.values(expectedArtifactNames(v)).flat()
    const files = all.map((name) => ({ name, path: `dir/${name}` }))
    const json = generateLatestJson({
      version: `v${v}`,
      releaseNotes: 'n',
      files,
      bucketName: 'cc-box',
      endpoint: 'oss-cn-beijing.aliyuncs.com',
      readFileContent: (p: string) => (p ? 'sig' : ''),
      getFileSize: (p: string) => (p ? 1 : 0),
    })
    expect(json.platforms['windows-x86_64'].signature).toBe('sig')
    expect(json.platforms['darwin-aarch64'].signature).toBe('sig')
    expect(json.platforms['linux-x86_64'].signature).toBe('sig')
    expect(json.assets.macos.size).toBe(1)
  })
})

describe('artifactsPresent（--local 断点续跑的"该机产物已就位"判据）', () => {
  const tmpDirs: string[] = []
  const makeDir = () => {
    const d = fs.mkdtempSync(path.join(os.tmpdir(), 'cc-box-rel-'))
    tmpDirs.push(d)
    return d
  }
  afterEach(() => {
    for (const d of tmpDirs.splice(0)) fs.rmSync(d, { recursive: true, force: true })
  })

  // 全部存在且非空 → true(重跑跳过该机构建)
  it('ReleaseScript_ArtifactsPresent_001', () => {
    const dir = makeDir()
    const names = ['a.exe', 'a.exe.sig']
    for (const n of names) fs.writeFileSync(path.join(dir, n), 'x')
    expect(artifactsPresent(dir, names)).toBe(true)
  })

  // 缺文件或 0 字节(半截 scp/被杀) → false,重跑会补该机
  it('ReleaseScript_ArtifactsPresent_002', () => {
    const dir = makeDir()
    fs.writeFileSync(path.join(dir, 'a.exe'), 'x')
    expect(artifactsPresent(dir, ['a.exe', 'a.exe.sig'])).toBe(false)
    fs.writeFileSync(path.join(dir, 'a.exe.sig'), '')
    expect(artifactsPresent(dir, ['a.exe', 'a.exe.sig'])).toBe(false)
  })
})

describe('winPathToWsl（本机 WSL 产物中转路径换算）', () => {
  // WSL 产物 cp 到 /mnt/c 中转目录,Node 按 C: 路径取回——两侧路径必须指向同一目录,
  // 换算错 = collect 永远找不到文件
  it('ReleaseScript_WinPathToWsl_001', () => {
    expect(winPathToWsl('C:\\Users\\orczh\\cc-box-out')).toBe('/mnt/c/Users/orczh/cc-box-out')
    expect(winPathToWsl('D:\\data\\x')).toBe('/mnt/d/data/x')
  })

  // 非 Windows 盘符路径直接报错(静态断言,比静默拼出坏路径好)
  it('ReleaseScript_WinPathToWsl_002', () => {
    expect(() => winPathToWsl('/usr/local/x')).toThrow()
  })

  // 累加 note 不进 latest.json:notes 字段照旧只有最新一版原文(老客户端零影响);
  // 各版 notes 走独立文件 cc-box/notes/<版本>.json,latest.json 格式不变
  it('ReleaseScript_LatestJsonNoHistory_003', () => {
    const files = Object.values(expectedArtifactNames('0.17.32')).map((name) => ({ name, path: `d/${name}` }))
    const json = generateLatestJson({
      version: 'v0.17.32',
      releaseNotes: '### 修复\n\n- **A**:修好 A',
      files,
      bucketName: 'cc-box',
      endpoint: 'oss-cn-beijing.aliyuncs.com',
      readFileContent: () => '',
      getFileSize: () => 1,
    })
    expect(json.notes).toBe('### 修复\n\n- **A**:修好 A')
    expect(json).not.toHaveProperty('notes_history')
  })
})
