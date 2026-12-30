#!/usr/bin/env node

/**
 * CC-Box 自动化发布脚本(两阶段 + 断点续跑版)
 *
 * 设计(2026-10 重构,失败史驱动的修正):
 * - **网络域路由**:每条网络命令显式声明所属域——'github'(注入代理)/
 *   'direct'(清空代理)/'auto'(直连优先失败换代理)。全程开着代理可一次
 *   跑完;阶段二的 ossutil/Gitee 永不受外部代理环境污染。
 * - **断点续跑**:每个阶段幂等(isDone 检查),任何一步失败后**重跑同一命令
 *   自动跳过已完成部分**。失败提示统一打印续跑指引,不再依赖 --exact/
 *   --skip-ci/--oss-only 组合记忆。
 * - **分仓库推送**:origin 配置了 Gitee+GitHub 双 push URL,一条命令跨两域
 *   必挂一半(代理不容 Gitee、直连不通 GitHub)——改为单 URL 显式分推:
 *   GitHub(代理,失败阻断)与 Gitee(直连,失败仅告警可后补)。
 * - **CI 按 tag 匹配**:轮询等待该 tag 的 run 出现再 watch(旧版取 list 第一
 *   条会错拿别的 run);CI 失败立即中止(旧版继续走会卡死在 Release 步骤)。
 *
 * 阶段划分(逻辑分组):
 *   --local(标准,2026-12 本地化):prepare(bump/CHANGELOG/commit,逐项幂等)
 *            → push → 三机并行本地构建(win 本机 / 本机 WSL2 / ssh mac)
 *            → OSS 上传 → GitHub Release 建正 + 产物 best-effort 上传
 *   旧 CI 模式(兜底):prepare → push → CI 监控 → Release(draft 转正)
 *            → 下载产物 → OSS 上传。release.yml 已改 workflow_dispatch 手动触发,
 *            兜底时手动 dispatch(选 tag ref),再以 --exact --skip-ci 收尾
 *
 * 用法:
 *   npm run release -- --local --bump patch --notes "### Fixed\n- Fix issue"
 *   npm run release -- --oss-only v0.16.0   # 补传 OSS(产物完整时免代理)
 *
 * 环境变量:CC_BOX_PROXY 覆盖默认代理地址(127.0.0.1:33210)
 *          CC_BOX_MAC_SSH / CC_BOX_WSL_DISTRO 覆盖构建目标
 */

const fs = require('fs')
const path = require('path')
const os = require('os')
const crypto = require('crypto')
const { execSync, spawn } = require('child_process')

// ============================================
// 配置
// ============================================

const PROJECT_ROOT = path.resolve(__dirname, '..')
const VERSION_FILES = {
  cargoToml: path.join(PROJECT_ROOT, 'src-tauri/Cargo.toml'),
  packageJson: path.join(PROJECT_ROOT, 'package.json'),
  tauriConf: path.join(PROJECT_ROOT, 'src-tauri/tauri.conf.json'),
  changelog: path.join(PROJECT_ROOT, 'CHANGELOG.md'),
}
const OSS_CONFIG_PATH = path.join(PROJECT_ROOT, 'scripts/oss-config.json')
const GITHUB_URL = 'https://github.com/orczh-hj/cc-box.git'
const GITEE_URL = 'https://gitee.com/orczh/cc-box.git'
const MAIN_BRANCH = 'main'
const PROXY = process.env.CC_BOX_PROXY || 'http://127.0.0.1:33210'
const PROXY_VARS = ['HTTP_PROXY', 'HTTPS_PROXY', 'http_proxy', 'https_proxy']
// execSync 在 Windows 经 cmd.exe 执行：`-o /dev/null` 是非法路径（curl 退出码
// 23 写失败，即使状态码已输出）——所有丢弃输出的调用统一用平台空设备
const NULL_DEVICE = process.platform === 'win32' ? 'NUL' : '/dev/null'

// —— 本地化发布:三机构建(--local 模式)——
// 机器事实见 docs/development.md「测试机与环境事实」;一次性准备(签名钥、
// WSL 环境)见 cc-box-release skill「构建拓扑」
const LAN_VARS = [...PROXY_VARS, 'ALL_PROXY', 'all_proxy']
const MAC_SSH = process.env.CC_BOX_MAC_SSH || 'wangdatong@192.168.5.119'
const MAC_HOME = '/Users/wangdatong'
const MAC_REPO = `${MAC_HOME}/Desktop/czh/cc-box`
// Linux x64 构建机 = 本机 WSL2(原生 x64 零模拟):不经 ssh,直接 wsl 调用。
// 发行版名以实际安装为准,默认按推荐安装名,不符时 CC_BOX_WSL_DISTRO 覆盖
const WSL_DISTRO = process.env.CC_BOX_WSL_DISTRO || 'Ubuntu-24.04'
const WSL_REPO = '~/cc-box'
// WSL ext4 文件系统不经 scp:产物先 cp 到 /mnt/c 中转目录,Node 从 C: 路径直接复制
const WSL_OUT_WIN = path.join(os.homedir(), 'cc-box-out')
const WSL_OUT_LINUX = winPathToWsl(WSL_OUT_WIN)
// 单个构建任务上限(首跑含依赖安装;超时后 wsl 内进程可能仍在跑,重跑前先确认已安静)
const BUILD_TIMEOUT_MS = 60 * 60 * 1000

/** Windows 路径 → WSL 侧 /mnt/ 路径(C:\Users\orczh\x → /mnt/c/Users/orczh/x) */
function winPathToWsl(p) {
  const m = p.match(/^([A-Za-z]):[\\/](.*)$/)
  if (!m) throw new Error(`无法转换为 WSL 路径: ${p}`)
  return `/mnt/${m[1].toLowerCase()}/${m[2].replace(/\\/g, '/')}`
}

// ============================================
// 日志与断点提示
// ============================================

function logStep(msg) { console.log(`\n\x1b[36m==> ${msg}\x1b[0m`) }
function logSuccess(msg) { console.log(`\x1b[32m✓ ${msg}\x1b[0m`) }
function logError(msg) { console.log(`\x1b[31m✗ ${msg}\x1b[0m`) }
function logInfo(msg) { console.log(msg) }

function printResumeHint() {
  logInfo('\x1b[33m⟳ 断点续跑:开启代理(如需)后重跑同一命令,已完成的步骤会自动跳过\x1b[0m')
}

// ============================================
// 网络域路由执行器
// ============================================

/**
 * 按命令所属网络域执行:
 * - 'github' 注入代理 env(GitHub 推送/大文件下载,必须代理)
 * - 'direct' 清空代理 env(Gitee/ossutil/阿里云,不容代理污染)
 * - 'lan'    清空代理含 ALL_PROXY(局域网 ssh/scp 到构建机,见 docs/development.md)
 * - 'auto'   直连优先,失败换代理重试(gh api 轻调用,两路都可能通)
 * 失败时:allowFail 返回 null;否则打印断点提示并以非零码退出。
 * git 网络命令统一注入 GIT_TERMINAL_PROMPT=0——凭据缺失时直接失败,
 * 不在 execSync 下挂死等输入。
 */
function run(cmd, domain = 'direct', options = {}) {
  const makeEnv = (withProxy) => {
    const env = { ...process.env }
    if (withProxy) {
      for (const v of PROXY_VARS) env[v] = PROXY
    } else {
      const strip = domain === 'lan' ? LAN_VARS : PROXY_VARS
      for (const v of strip) delete env[v]
    }
    if (/^git /.test(cmd)) env.GIT_TERMINAL_PROMPT = '0'
    return env
  }

  const attempt = (env) =>
    execSync(cmd, {
      encoding: 'utf-8',
      stdio: options.silent ? 'pipe' : 'inherit',
      env,
      ...(options.silent ? { input: undefined } : {}),
    })

  try {
    return attempt(makeEnv(domain === 'github'))
  } catch (e1) {
    // auto:直连失败后换代理重试(带退避,最多 3 次)——gh api 经代理存在
    // 间歇 EOF 抖动(实测约半数请求失败),单次重试不够
    if (domain === 'auto') {
      for (let i = 0; i < 3; i++) {
        try {
          if (i > 0) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 1000)
          return attempt(makeEnv(true))
        } catch {}
      }
    }
    if (options.allowFail) {
      // 失败原因留痕(silent 模式默认吞掉 stderr,排障时无据可查)
      logInfo(`[allowFail] 命令失败(${domain}): ${cmd}`)
      if (String(e1.stderr || '').trim()) logInfo(String(e1.stderr).trim().split('\n').slice(-2).join('\n'))
      return null
    }
    logError(`命令执行失败(${domain}): ${cmd}`)
    if (String(e1.stderr || '').trim()) logInfo(String(e1.stderr).trim().split('\n').slice(-3).join('\n'))
    printResumeHint()
    process.exit(1)
  }
}

const execQuiet = (cmd, domain = 'direct') => run(cmd, domain, { silent: true, allowFail: true })

function askConfirm(question) {
  const readline = require('readline')
  const rl = readline.createInterface({ input: process.stdin, output: process.stdout })
  return new Promise(resolve => {
    rl.question(question, answer => {
      rl.close()
      resolve(answer.toLowerCase() === 'y')
    })
  })
}

// ============================================
// 版本工具
// ============================================

function getCurrentVersion() {
  const pkg = JSON.parse(fs.readFileSync(VERSION_FILES.packageJson, 'utf-8'))
  return pkg.version
}

function bumpVersion(version, bumpType) {
  const parts = version.split('.').map(Number)
  if (bumpType === 'major') { parts[0]++; parts[1] = 0; parts[2] = 0 }
  else if (bumpType === 'minor') { parts[1]++; parts[2] = 0 }
  else { parts[2]++ }
  return parts.join('.')
}

// ============================================
// 阶段一:prepare(逐项幂等)
// ============================================

function versionFilesReady(newVersion) {
  try {
    const pkg = JSON.parse(fs.readFileSync(VERSION_FILES.packageJson, 'utf-8'))
    const conf = JSON.parse(fs.readFileSync(VERSION_FILES.tauriConf, 'utf-8'))
    const cargo = fs.readFileSync(VERSION_FILES.cargoToml, 'utf-8')
    return (
      pkg.version === newVersion &&
      conf.version === newVersion &&
      new RegExp(`^version\\s*=\\s*"${newVersion}"`, 'm').test(cargo)
    )
  } catch {
    return false
  }
}

function updateVersionFiles(newVersion) {
  logStep('更新版本号文件...')
  let cargo = fs.readFileSync(VERSION_FILES.cargoToml, 'utf-8')
  cargo = cargo.replace(/^version\s*=\s*"[^"]*"/m, `version = "${newVersion}"`)
  fs.writeFileSync(VERSION_FILES.cargoToml, cargo)
  logSuccess(`Cargo.toml -> v${newVersion}`)

  const pkg = JSON.parse(fs.readFileSync(VERSION_FILES.packageJson, 'utf-8'))
  pkg.version = newVersion
  fs.writeFileSync(VERSION_FILES.packageJson, JSON.stringify(pkg, null, 2) + '\n')
  logSuccess(`package.json -> v${newVersion}`)

  const conf = JSON.parse(fs.readFileSync(VERSION_FILES.tauriConf, 'utf-8'))
  conf.version = newVersion
  fs.writeFileSync(VERSION_FILES.tauriConf, JSON.stringify(conf, null, 2) + '\n')
  logSuccess(`tauri.conf.json -> v${newVersion}`)
}

/** CHANGELOG 段已存在判断(updateChangelog 写入格式为 `## [x.y.z] - 日期`,无 v 前缀) */
function changelogHasEntry(content, newVersion) {
  return content.includes(`\n## [${newVersion}] - `)
}

function updateChangelog(newVersion, releaseNotes) {
  logStep('更新 CHANGELOG.md...')
  const content = fs.readFileSync(VERSION_FILES.changelog, 'utf-8')
  if (changelogHasEntry(content, newVersion)) {
    logSuccess(`CHANGELOG 已含 [${newVersion}] 段,跳过`)
    return
  }
  const today = new Date().toISOString().split('T')[0]
  const entry = `\n## [${newVersion}] - ${today}\n\n${releaseNotes}\n`
  const match = content.match(/(.*?# Changelog.*?\n)/s)
  if (!match) {
    logError('无法解析 CHANGELOG.md 格式')
    process.exit(1)
  }
  fs.writeFileSync(VERSION_FILES.changelog, match[1] + entry + content.slice(match[1].length))
  logSuccess('CHANGELOG.md 已更新')
}

function hasReleaseCommit(version) {
  return !!execQuiet(`git log --oneline -1 --grep "Release v${version}"`)
}

function gitCommit(version) {
  logStep('Git 提交...')
  const status = execQuiet('git status --porcelain')
  if (!status) {
    if (hasReleaseCommit(version)) {
      logSuccess(`Release v${version} commit 已存在,跳过`)
      return
    }
    logError('工作区无变更且未找到 Release commit——状态异常,请人工检查')
    process.exit(1)
  }
  run('git add -A', 'direct')
  run(`git commit -m "Release v${version}"`, 'direct')
  logSuccess(`提交完成: Release v${version}`)
}

// ============================================
// 阶段一:push(分仓库,幂等)
// ============================================

function localRefSha(ref) {
  return (execQuiet(`git rev-parse ${ref}`) || '').trim()
}

/** 远端是否已有该 ref 且指向给定 sha(网络失败按未同步处理,交给推送重试) */
function remoteHasRef(url, ref, sha, domain) {
  const out = execQuiet(`git ls-remote ${url} ${ref}`, domain)
  if (!out) return false
  return out.trim().split(/\s+/)[0] === sha
}

function pushRefToBoth(refSpec, version, { tag = false } = {}) {
  // GitHub:主通道,失败阻断
  const localSha = localRefSha(tag ? `v${version}` : MAIN_BRANCH)
  if (remoteHasRef(GITHUB_URL, refSpec, localSha, 'github')) {
    logSuccess(`GitHub ${refSpec} 已同步,跳过`)
  } else {
    run(`git push ${GITHUB_URL} ${refSpec}`, 'github')
    logSuccess(`GitHub ${refSpec} 已推送`)
  }
  // Gitee:国内镜像,失败仅告警(release.yml 不再自动同步 Gitee,但镜像晚一点无碍主发布)
  if (remoteHasRef(GITEE_URL, refSpec, localSha, 'direct')) {
    logSuccess(`Gitee ${refSpec} 已同步,跳过`)
  } else {
    const ok = execQuiet(`git push ${GITEE_URL} ${refSpec}`)
    if (ok !== null) {
      logSuccess(`Gitee ${refSpec} 已推送(直连)`)
    } else {
      logError(`Gitee ${refSpec} 推送失败(不阻断发布)——稍后可手动: git push ${GITEE_URL} ${refSpec}`)
    }
  }
}

function pushRelease(version) {
  logStep(`推送 ${MAIN_BRANCH} 与 tag v${version}(分仓库)`)
  pushRefToBoth(MAIN_BRANCH, version)
  if (!execQuiet(`git tag -l v${version}`)) {
    run(`git tag -a v${version} -m "Release v${version}"`, 'direct')
    logSuccess(`tag v${version} 已创建`)
  } else {
    logSuccess(`tag v${version} 已存在,跳过创建`)
  }
  pushRefToBoth(`v${version}`, version, { tag: true })
}

// ============================================
// 阶段一:CI(按 tag 匹配 + 失败中止)
// ============================================

const sleep = (ms) => new Promise(r => setTimeout(r, ms))

async function watchCIBuild(version) {
  logStep(`监控 CI 构建(tag v${version})...`)
  // 轮询等待该 tag 的 run 注册(tag 刚推时 list 可能尚未出现,旧版取
  // list 第一条会错拿别的 run)
  let runId = null
  for (let i = 0; i < 24 && !runId; i++) {
    const json = execQuiet(`gh run list --branch v${version} --limit 3 --json databaseId,status,conclusion,displayTitle`, 'auto')
    if (json) {
      const runs = JSON.parse(json)
      if (runs.length) {
        runId = runs[0].databaseId
        logInfo(`找到 run: ${runs[0].displayTitle} (ID: ${runId})`)
      }
    }
    if (!runId) await sleep(5000)
  }
  if (!runId) {
    logError(`2 分钟内未找到 tag v${version} 的 CI run——请人工检查 Actions 后重跑(将跳过已完成步骤)`)
    printResumeHint()
    process.exit(1)
  }

  // 已完成(断点重跑场景):直接按结论判定
  const viewJson = () => JSON.parse(execQuiet(`gh run view ${runId} --json status,conclusion`, 'auto') || 'null')
  let st = viewJson()
  if (st && st.status === 'completed') {
    if (st.conclusion === 'success') {
      logSuccess('CI 已构建成功(断点跳过)')
      return
    }
    logError(`CI 失败(conclusion: ${st.conclusion}): https://github.com/orczh-hj/cc-box/actions`)
    printResumeHint()
    process.exit(1)
  }

  // watch(--exit-status:失败以非零码退出;此处失败必须中止——继续走会在
  // Release 步骤对不存在的产物卡死)
  run(`gh run watch ${runId} --exit-status --interval 10`, 'github')
  logSuccess('CI 构建成功')
}

// ============================================
// 阶段一:GitHub Release(幂等)
// ============================================

function releaseState(version) {
  const json = execQuiet(`gh release view v${version} --json isDraft,body`, 'github')
  if (!json) return null
  try {
    return JSON.parse(json)
  } catch {
    return null
  }
}

function publishRelease(version, releaseNotes) {
  logStep('发布 GitHub Release...')

  const firstNoteLine = releaseNotes.split('\n').find(l => l.trim())
  const state = releaseState(version)
  if (state && !state.isDraft && state.body && firstNoteLine && state.body.includes(firstNoteLine)) {
    logSuccess(`Release v${version} 已发布且 notes 匹配,跳过`)
    return
  }

  const fullNotes = `## What's Changed\n\n${releaseNotes}`
  const notesFile = path.join(os.tmpdir(), `cc-box-release-notes-${version}.txt`)
  fs.writeFileSync(notesFile, fullNotes)
  try {
    run(`gh release edit v${version} --draft=false --notes-file "${notesFile}"`, 'github')
    logSuccess(`GitHub Release v${version} 已发布!`)
    logInfo(`查看: https://github.com/orczh-hj/cc-box/releases/tag/v${version}`)
  } finally {
    try { fs.unlinkSync(notesFile) } catch {}
  }
}

// ============================================
// 阶段一:产物下载(digest + size 双校验,幂等)
// ============================================

/**
 * 完整性校验:size + sha256 digest 双比对。
 * 历史教训(v0.13.7/8):脚本被杀时 gh download 子进程仍写文件,半截产物
 * 被传 OSS 致用户更新签名校验失败——size 比对拦截半截;digest 比对拦截
 * 「CI re-run 后新旧产物同 size 不同内容」的漂移(签名文件 base64 长度
 * 固定,size 相同内容已换)。gh 无 digest 字段时退化为仅 size。
 */
function expectedAssets(version) {
  // version 约定带 v 前缀（两条调用路径 downloadGitHubRelease 均传 v<tag>）——
  // 历史教训：这里曾拼 `v${version}` 得 "vv0.16.2"，release not found 被误判为
  // 网络失败（重构后 OSS 链路从未跑通过）
  const json = execQuiet(`gh release view ${version} --json assets`, 'auto')
  if (!json) return null
  const table = {}
  for (const a of JSON.parse(json).assets || []) {
    table[a.name] = { size: a.size, digest: typeof a.digest === 'string' ? a.digest.replace(/^sha256:/, '') : null }
  }
  return table
}

function downloadComplete(versionDir, table) {
  if (!table || !fs.existsSync(versionDir)) return false
  const names = Object.keys(table)
  if (names.length === 0) return false
  return names.every((name) => {
    const p = path.join(versionDir, name)
    if (!fs.existsSync(p)) return false
    if (fs.statSync(p).size !== table[name].size) return false
    if (table[name].digest) {
      const local = crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex')
      if (local !== table[name].digest) {
        logInfo(`digest 不匹配: ${name}(内容与官方资产不一致,将重新下载)`)
        return false
      }
    }
    return true
  })
}

function downloadGitHubRelease(version) {
  logStep('下载 GitHub Release 产物...')
  const versionDir = path.join(PROJECT_ROOT, 'releases', version)

  const table = expectedAssets(version)
  if (!table) {
    logError('无法获取 GitHub 资产清单(gh release view 失败)')
    printResumeHint()
    return null
  }
  if (downloadComplete(versionDir, table)) {
    logSuccess(`产物已存在且校验完整(size+digest): ${versionDir}`)
    return { versionDir }
  }

  fs.mkdirSync(versionDir, { recursive: true })
  run(
    `gh release download ${version} --dir "${versionDir}" --pattern "*.exe" --pattern "*.exe.sig" --pattern "*.app.tar.gz" --pattern "*.app.tar.gz.sig" --pattern "*.dmg" --pattern "*.AppImage" --pattern "*.AppImage.sig" --clobber`,
    'github',
    { allowFail: true },
  )
  if (!downloadComplete(versionDir, table)) {
    logError('产物下载失败或不完整(size/digest 与官方资产不一致)')
    printResumeHint()
    logInfo(`稍后可补传: npm run release -- --oss-only ${version}`)
    return null
  }
  logSuccess('产物下载完成且校验完整')
  return { versionDir }
}

// ============================================
// 阶段二:OSS 上传(direct 域,幂等)
// ============================================

function loadOssConfig() {
  if (!fs.existsSync(OSS_CONFIG_PATH)) {
    logError(`OSS 配置文件不存在: ${OSS_CONFIG_PATH}`)
    return null
  }
  const config = JSON.parse(fs.readFileSync(OSS_CONFIG_PATH, 'utf-8'))
  if (!config.bucketName || !config.region || !config.accessKeyId || !config.accessKeySecret) {
    logError('OSS 配置缺失,请检查 scripts/oss-config.json')
    return null
  }
  return config
}

/** OSS 侧幂等:latest.json version 正确且三主产物 HEAD 200 */
function ossAlreadyDone(version, config) {
  const v = version.replace(/^v/, '')
  const base = `https://${config.bucketName}.${config.region}.aliyuncs.com/cc-box`
  const head = (url) => (execQuiet(`curl -s -o ${NULL_DEVICE} -w "%{http_code}" --max-time 10 -I "${url}"`) || '').trim() === '200'
  const latest = execQuiet(`curl -s --max-time 10 "${base}/latest.json"`)
  if (!latest) return false
  try {
    if (JSON.parse(latest).version !== v) return false
  } catch {
    return false
  }
  return (
    head(`${base}/${version}/CC-Box_${v}_x64-setup.exe`) &&
    head(`${base}/${version}/CC-Box_${v}_aarch64.dmg`) &&
    head(`${base}/${version}/CC-Box_${v}_amd64.AppImage`)
  )
}

function uploadToOSS(version, versionDir, releaseNotes) {
  logStep('上传到阿里云 OSS...')
  const config = loadOssConfig()
  if (!config) process.exit(1)

  if (ossAlreadyDone(version, config)) {
    logSuccess(`OSS 已是 ${version}(latest.json + 三产物校验通过),跳过`)
    return
  }

  const { bucketName, region, accessKeyId, accessKeySecret } = config
  const endpoint = `${region}.aliyuncs.com`

  // ossutil:首次使用时下载(阿里云 CDN 直连,无需代理;同步等待完成)
  // 1.7.14 官方产物：Windows=ossutil64.exe / macOS=ossutilmac64 / Linux=ossutil64
  // macOS arm64 无原生 1.7.x 二进制，ossutilmac64 经 Rosetta 运行
  const ossUtilName =
    process.platform === 'win32'
      ? 'ossutil64.exe'
      : process.platform === 'darwin'
        ? 'ossutilmac64'
        : 'ossutil64'
  const ossUtilPath = path.join(PROJECT_ROOT, ossUtilName)
  if (!fs.existsSync(ossUtilPath)) {
    logInfo(`下载 ossutil (${ossUtilName})...`)
    run(
      `node -e "const https=require('https'),fs=require('fs');const ws=fs.createWriteStream(process.argv[1]);https.get(process.argv[2],r=>r.pipe(ws));" "${ossUtilPath}" "https://gosspublic.alicdn.com/ossutil/1.7.14/${ossUtilName}"`,
      'direct',
    )
    if (process.platform !== 'win32') {
      fs.chmodSync(ossUtilPath, 0o755)
    }
  }

  // ossutil 全部 direct 域(阿里云不容代理污染)
  run(`"${ossUtilPath}" config -e ${endpoint} -i ${accessKeyId} -k ${accessKeySecret} -L CH`, 'direct')

  const files = fs.readdirSync(versionDir).map(f => ({ name: f, path: path.join(versionDir, f) }))
  for (const file of files) {
    run(`"${ossUtilPath}" cp "${file.path}" "oss://${bucketName}/cc-box/${version}/" -f`, 'direct')
    logSuccess(`已上传: ${file.name}`)
  }

  // 累加 note:当版 notes 单独一个文件,客户端按用户当前版本区间拉取(最多回溯 10 版)。
  // 文件名 = 无 v 的版本号;内容 = 本版 release notes 原文(与 CHANGELOG 该段一致),不可变,可长缓存。
  // 放临时目录,不进 versionDir(那里只放安装包,--oss-only 的完整性检查按它算)。
  // 目标必须写完整 key:cp 到目录前缀会保留临时文件原名(cc-box-notes-x.y.z.json),
  // 客户端按 notes/<版本>.json 取就 404——v0.17.32 实测,返回官网 HTML
  const versionNoV = version.replace(/^v/, '')
  const notesPath = path.join(os.tmpdir(), `cc-box-notes-${versionNoV}.json`)
  fs.writeFileSync(notesPath, releaseNotes)
  run(`"${ossUtilPath}" cp "${notesPath}" "oss://${bucketName}/cc-box/notes/${versionNoV}.json" -f`, 'direct')
  logSuccess(`已上传: notes/${versionNoV}.json`)

  const readFileContent = (filePath) => {
    if (!filePath || !fs.existsSync(filePath)) return ''
    return fs.readFileSync(filePath, 'utf-8')
  }
  const getFileSize = (filePath) => {
    if (!filePath) return 0
    try { return fs.statSync(filePath).size } catch { return 0 }
  }

  const latestJson = generateLatestJson({ version, releaseNotes, files, bucketName, endpoint, readFileContent, getFileSize })
  const jsonPath = path.join(versionDir, 'latest.json')
  fs.writeFileSync(jsonPath, JSON.stringify(latestJson, null, 2))
  run(`"${ossUtilPath}" cp "${jsonPath}" "oss://${bucketName}/cc-box/latest.json" -f`, 'direct')
  logSuccess('latest.json 已上传(双格式:官方 + 旧版本兼容)')
}

// ============================================
// 本地化发布:三机并行构建(--local 模式)
// ============================================

/**
 * 三平台产物命名契约(version 带/带 v 前缀均可)。
 * 名字不是随意拼的:ossAlreadyDone 的 HEAD 检查、generateLatestJson 的文件
 * 匹配、Tauri bundle 输出名三处必须一致(Tauri v2 命名 = 产品_版本_架构)。
 */
function expectedArtifactNames(version) {
  const v = version.replace(/^v/, '')
  return {
    win: [`CC-Box_${v}_x64-setup.exe`, `CC-Box_${v}_x64-setup.exe.sig`],
    // mac updater 包是 Tauri createUpdaterArtifacts 的固定命名(产品名.app.tar.gz,
    // 无版本/架构后缀),与 GitHub 资产、OSS 历史版本的名字一致——v0.17.32 本地首跑实测
    mac: [`CC-Box_${v}_aarch64.dmg`, 'CC-Box.app.tar.gz', 'CC-Box.app.tar.gz.sig'],
    wsl: [`CC-Box_${v}_amd64.AppImage`, `CC-Box_${v}_amd64.AppImage.sig`],
  }
}

/** 断点续跑的"该机产物已就位"判据:全部存在且非空 */
function artifactsPresent(versionDir, names) {
  return names.every((n) => {
    const p = path.join(versionDir, n)
    try {
      return fs.statSync(p).size > 0
    } catch {
      return false
    }
  })
}

/**
 * 并行构建执行器:子进程输出逐行加 [key] 前缀回显(三机日志交错可辨)。
 * 超时 kill 的是本机 ssh/cmd——远端构建进程可能仍在跑,报错文案里提示。
 */
function spawnLogged(key, cmd, env, cwd) {
  return new Promise((resolve, reject) => {
    logInfo(`[${key}] $ ${cmd}`)
    const child = spawn(cmd, { shell: true, env: env || process.env, cwd: cwd || PROJECT_ROOT })
    const timer = setTimeout(() => {
      try { child.kill() } catch {}
      reject(new Error(`${key} 构建超时(${BUILD_TIMEOUT_MS / 60000} 分钟)——远端进程可能仍在跑,重跑前先确认该机已安静`))
    }, BUILD_TIMEOUT_MS)
    const pipe = (stream) => {
      let buf = ''
      stream.setEncoding('utf-8')
      stream.on('data', (d) => {
        buf += d
        let idx
        while ((idx = buf.indexOf('\n')) >= 0) {
          console.log(`[${key}] ${buf.slice(0, idx)}`)
          buf = buf.slice(idx + 1)
        }
      })
      stream.on('end', () => { if (buf.trim()) console.log(`[${key}] ${buf}`) })
    }
    pipe(child.stdout)
    pipe(child.stderr)
    child.on('error', (e) => { clearTimeout(timer); reject(e) })
    child.on('exit', (code) => {
      clearTimeout(timer)
      if (code === 0) resolve()
      else reject(new Error(`${key} 构建失败(exit ${code})——见上方 [${key}] 日志`))
    })
  })
}

/** win 本机构建 + 收集(签名钥约定路径 ~/.cc-box/release/,与 mac/WSL 一致) */
async function runWinBuild(version, versionDir) {
  const keyDir = path.join(os.homedir(), '.cc-box', 'release')
  const keyPath = path.join(keyDir, 'signing.key')
  const pwdPath = path.join(keyDir, 'signing.pwd')
  if (!fs.existsSync(keyPath) || !fs.existsSync(pwdPath)) {
    throw new Error(`win 签名钥缺失: ${keyDir} 下需 signing.key 与 signing.pwd(准备见 cc-box-release skill「构建拓扑」)`)
  }
  const env = {
    ...process.env,
    TAURI_SIGNING_PRIVATE_KEY: keyPath,
    TAURI_SIGNING_PRIVATE_KEY_PASSWORD: fs.readFileSync(pwdPath, 'utf-8').trim(),
  }
  await spawnLogged(
    'win',
    'npm run tauri:build -- --config scripts/tauri-updater-config.json',
    env,
    PROJECT_ROOT,
  )
  const bundle = path.join(PROJECT_ROOT, 'src-tauri', 'target', 'release', 'bundle', 'nsis')
  const { win } = expectedArtifactNames(version)
  for (const n of win) fs.copyFileSync(path.join(bundle, n), path.join(versionDir, n))
  logSuccess('win 产物已收集(本机 NSIS)')
}

/** 构建机命令:fetch → checkout 到 Release commit（detached）→ runner 校验 SHA → 构建。阻塞执行,输出实时回传。
 *  checkout 放这里而不是 runner 里:构建机跑的是 checkout 后工作树里的 runner,可能是旧版;
 *  构建的是 tag 指向的提交而非 main HEAD,main 后续提交(Cargo.lock 补提交等)不影响发布。
 *  构建机平时处于 detached HEAD,所以用 fetch 而不是 pull */
function remoteBuildCmd(key, sha) {
  if (key === 'mac') {
    return `ssh -o BatchMode=yes -o ConnectTimeout=10 ${MAC_SSH} "cd ${MAC_REPO} && git fetch -q origin && git checkout -q --detach ${sha} && bash scripts/remote-release-build.sh ${sha}"`
  }
  // 本机 WSL:不经 ssh 直接 wsl 调用。整段双引号包住——cmd.exe 对引号内 && 不拆,
  // wsl.exe 剥引号后交 WSL 内 bash;bash -lc(登录 shell)加载 nvm/rust 的 PATH
  return `wsl -d ${WSL_DISTRO} -- bash -lc "cd ${WSL_REPO} && git fetch -q origin && git checkout -q --detach ${sha} && bash scripts/remote-release-build.sh ${sha}"`
}

/** 跨机 scp 产物字节数核对(mac BSD stat)——拦半截传输(v0.13.7 教训);
 * 本机 WSL 走本地复制,不需要(cp 失败即非零退出) */
async function verifyRemoteSizeMac(remotePath, localFile) {
  const cmd = `ssh -o BatchMode=yes -o ConnectTimeout=10 ${MAC_SSH} "stat -f%z '${remotePath}'"`
  const out = String(execQuiet(cmd, 'lan') || '').trim()
  const remoteSize = Number(out.split('\n').pop())
  const localSize = fs.statSync(localFile).size
  if (!Number.isFinite(remoteSize) || remoteSize !== localSize) {
    throw new Error(`mac 产物字节数不一致(远端 ${remoteSize} vs 本地 ${localSize}): ${path.basename(localFile)}——删除后重跑同一命令`)
  }
}

async function collectMacArtifacts(version, versionDir) {
  const bundle = `${MAC_REPO}/src-tauri/target/release/bundle`
  const { mac } = expectedArtifactNames(version)
  // dmg 在 bundle/dmg/,updater 包 CC-Box.app.tar.gz(固定名)与 .sig 在 bundle/macos/
  for (const name of mac) {
    const sub = name.endsWith('.dmg') ? 'dmg' : 'macos'
    const local = path.join(versionDir, name)
    run(`scp -q -o BatchMode=yes "${MAC_SSH}:${bundle}/${sub}/${name}" "${local}"`, 'lan')
    await verifyRemoteSizeMac(`${bundle}/${sub}/${name}`, local)
  }
  logSuccess('mac 产物已收集(scp + 字节数核对)')
}

async function collectWslArtifacts(version, versionDir) {
  const { wsl } = expectedArtifactNames(version)
  // WSL ext4 不走 scp:产物 cp 到 /mnt/c 中转目录(先清旧文件防版本混入),
  // Node 从 C: 路径直接复制——cp 失败即非零退出,本地复制无需再核字节数
  run(
    `wsl -d ${WSL_DISTRO} -- bash -lc "rm -f ${WSL_OUT_LINUX}/CC-Box_*; mkdir -p ${WSL_OUT_LINUX}; cp ${WSL_REPO}/src-tauri/target/release/bundle/appimage/CC-Box_* ${WSL_OUT_LINUX}/"`,
    'lan',
  )
  for (const name of wsl) {
    fs.copyFileSync(path.join(WSL_OUT_WIN, name), path.join(versionDir, name))
  }
  logSuccess('linux 产物已收集(WSL → /mnt/c 中转 → 本地复制)')
}

/**
 * 三机并行构建 + 收集到 releases/<tag>/。每机独立幂等:该机产物已就位则跳过
 * (断点重跑只补缺的机器)。任一失败:打印原因并退出,已完成的产物保留。
 */
async function buildLocalArtifacts(version, sha, tag) {
  const versionDir = path.join(PROJECT_ROOT, 'releases', tag)
  fs.mkdirSync(versionDir, { recursive: true })
  const names = expectedArtifactNames(version)

  logStep(`本地三机构建 v${version}(commit ${sha.slice(0, 8)}):win 本机 / 本机 WSL2 / mac 测试机...`)
  const jobs = []
  if (artifactsPresent(versionDir, names.win)) logSuccess('win 产物已就位,跳过本机构建')
  else jobs.push(runWinBuild(version, versionDir))
  if (artifactsPresent(versionDir, names.mac)) logSuccess('mac 产物已就位,跳过远程构建')
  else jobs.push((async () => {
    await spawnLogged('mac', remoteBuildCmd('mac', sha), lanEnv())
    await collectMacArtifacts(version, versionDir)
  })())
  if (artifactsPresent(versionDir, names.wsl)) logSuccess('linux 产物已就位,跳过本机 WSL 构建')
  else jobs.push((async () => {
    await spawnLogged('wsl', remoteBuildCmd('wsl', sha), lanEnv())
    await collectWslArtifacts(version, versionDir)
  })())

  if (jobs.length === 0) {
    logSuccess('三平台产物齐备(全部断点跳过)')
    return versionDir
  }

  const results = await Promise.allSettled(jobs)
  const failed = results.filter((r) => r.status === 'rejected')
  if (failed.length > 0) {
    for (const f of failed) logError(String(f.reason?.message || f.reason))
    logError('失败的机器可修复后重跑同一命令——已完成的平台产物会自动跳过')
    printResumeHint()
    process.exit(1)
  }

  const all = [...names.win, ...names.mac, ...names.wsl]
  if (!artifactsPresent(versionDir, all)) {
    logError('构建全部成功但产物收集不完整——检查上方日志')
    printResumeHint()
    process.exit(1)
  }
  logSuccess(`三平台 7 个产物齐备: ${versionDir}`)
  return versionDir
}

function lanEnv() {
  const env = { ...process.env }
  for (const v of LAN_VARS) delete env[v]
  return env
}

/**
 * 本地模式的 GitHub Release:直接建正式版(CI 兜底路径产生的 draft 也会在此转正),
 * 之后产物 best-effort 上传——更新通道在 OSS,上传失败仅告警,重跑同一命令会补传。
 */
function publishReleaseLocal(version, releaseNotes, versionDir) {
  logStep('发布 GitHub Release(本地模式)...')

  const firstNoteLine = releaseNotes.split('\n').find((l) => l.trim())
  const state = releaseState(version)
  const alreadyPublished = state && !state.isDraft && state.body && firstNoteLine && state.body.includes(firstNoteLine)
  if (alreadyPublished) {
    logSuccess(`Release v${version} 已发布且 notes 匹配,跳过建/改`)
  } else {
    const fullNotes = `## What's Changed\n\n${releaseNotes}`
    const notesFile = path.join(os.tmpdir(), `cc-box-release-notes-${version}.txt`)
    fs.writeFileSync(notesFile, fullNotes)
    try {
      if (!state) {
        run(`gh release create v${version} --title "v${version}" --notes-file "${notesFile}"`, 'github')
        logSuccess(`GitHub Release v${version} 已创建(正式)`)
      } else {
        run(`gh release edit v${version} --draft=false --notes-file "${notesFile}"`, 'github')
        logSuccess(`GitHub Release v${version} 已转正 + notes 更新`)
      }
    } finally {
      try { fs.unlinkSync(notesFile) } catch {}
    }
  }

  const { win, mac, wsl } = expectedArtifactNames(version)
  const files = [...win, ...mac, ...wsl].map((n) => `"${path.join(versionDir, n)}"`).join(' ')
  const ok = run(`gh release upload v${version} ${files} --clobber`, 'github', { allowFail: true })
  if (ok === null) {
    logError('GitHub 产物上传失败(不阻断——更新通道为 OSS)。重跑同一命令会自动补传')
  } else {
    logSuccess('GitHub Release 产物已上传(7 个)')
  }
}

// ============================================
// 双格式 JSON 生成(可独立测试)
// ============================================

/**
 * 生成双格式 latest.json(同时兼容 Tauri 官方插件和旧版本自定义 updater)。
 * `notes` 只放最新一版,格式与过去完全一致——老客户端原样显示它,零影响。
 * 累加 note 走另一条路:各版 notes 单独存 OSS `cc-box/notes/<版本>.json`,客户端按自己版本拉取。
 */
function generateLatestJson({ version, releaseNotes, files, bucketName, endpoint, readFileContent, getFileSize }) {
  const winFile = files.find(f => /-setup\.exe$/i.test(f.name))
  const winSigFile = files.find(f => /-setup\.exe\.sig$/i.test(f.name))
  const macTarGzFile = files.find(f => /\.app\.tar\.gz$/i.test(f.name))
  const macTarGzSigFile = files.find(f => /\.app\.tar\.gz\.sig$/i.test(f.name))
  const macDmgFile = files.find(f => /\.dmg$/i.test(f.name))
  const linuxFile = files.find(f => /\.AppImage$/i.test(f.name))
  const linuxSigFile = files.find(f => /\.AppImage\.sig$/i.test(f.name))

  const macArch = macDmgFile?.name?.includes('aarch64') ? 'aarch64' : 'x86_64'
  const macPlatformKey = `darwin-${macArch}`

  const versionWithoutV = version.replace(/^v/, '')
  const makeUrl = (file) => `https://${bucketName}.${endpoint}/cc-box/${version}/${file?.name || ''}`

  return {
    version: versionWithoutV,
    notes: releaseNotes || '',
    pub_date: new Date().toISOString(),
    platforms: {
      'windows-x86_64': {
        signature: readFileContent(winSigFile?.path),
        url: makeUrl(winFile),
      },
      [macPlatformKey]: {
        signature: readFileContent(macTarGzSigFile?.path),
        url: makeUrl(macTarGzFile),
      },
      'linux-x86_64': {
        signature: readFileContent(linuxSigFile?.path),
        url: makeUrl(linuxFile),
      },
    },

    release_date: new Date().toISOString().split('T')[0],
    release_notes: releaseNotes || '',
    release_notes_url: `https://github.com/orczh-hj/cc-box/releases/tag/${version}`,
    assets: {
      windows: { url: makeUrl(winFile), size: getFileSize(winFile?.path) },
      macos: { url: makeUrl(macDmgFile), size: getFileSize(macDmgFile?.path) },
      linux: { url: makeUrl(linuxFile), size: getFileSize(linuxFile?.path) },
    },
  }
}

module.exports = { generateLatestJson, changelogHasEntry, bumpVersion, changelogTopVersion, expectedArtifactNames, artifactsPresent, winPathToWsl }

// ============================================
// 独立 OSS 上传命令(断点续跑友好:产物完整时全程免代理)
// ============================================

function ossUploadOnly(version) {
  // 兼容 --oss-only v0.16.2 与 --oss-only 0.16.2 两种传参，统一为带 v 的 tag 名
  version = version.startsWith('v') ? version : `v${version}`
  let result = downloadGitHubRelease(version)
  if (!result) {
    // 本地模式(--local)发布时产物先在本机 releases/<tag>/;GitHub 产物没传齐
    // (best-effort 失败)时,补传 OSS 不应被 GitHub 下载卡死——本机 7 产物齐即用
    const versionDir = path.join(PROJECT_ROOT, 'releases', version)
    const all = Object.values(expectedArtifactNames(version)).flat()
    if (artifactsPresent(versionDir, all)) {
      logInfo(`GitHub 产物不可用,改用本地产物: ${versionDir}`)
      result = { versionDir }
    }
  }
  if (!result) {
    logError('产物下载失败,无法上传 OSS')
    printResumeHint()
    process.exit(1)
  }
  // notes 从 GitHub API 获取(auto:直通常可用,失败换代理)
  const releaseNotes = (execQuiet(`gh release view ${version} --json body --jq .body`, 'auto') || '').trim()
  uploadToOSS(version, result.versionDir, releaseNotes)
  logSuccess(`OSS 上传完成: ${version}`)
}

// ============================================
// 代理预检(信息性,不阻断——失败靠断点续跑兜底)
// ============================================

function reportProxyStatus() {
  const code = execQuiet(`curl -s -o ${NULL_DEVICE} -w "%{http_code}" --max-time 8 -x ${PROXY} https://api.github.com/zen`)
  if ((code || '').trim() === '200') {
    logSuccess(`代理可用(${PROXY})——GitHub 阶段(推送/CI/下载)将走代理,OSS/Gitee 直连不受影响`)
  } else {
    logInfo(`\x1b[33m⚠ 代理(${PROXY})当前不可用:GitHub 推送与产物下载将会失败。\n  失败后开启代理并重跑同一命令即可从断点继续。\x1b[0m`)
  }
}

// ============================================
// 目标版本解析(断点锁定:--bump 重跑不再二次 bump)
// ============================================

/** 解析 CHANGELOG 顶部版本段(updateChangelog 写入格式 `## [x.y.z] - 日期`) */
function changelogTopVersion(content) {
  const m = content.match(/\n## \[(\d+\.\d+\.\d+)\] - /)
  return m ? m[1] : null
}

/**
 * 该版本是否已完整发布:tag 存在 + Release 非 draft + OSS 已是该版本。
 * gh 查询失败按未完整处理——锁定续跑后各阶段幂等跳过,无破坏性动作。
 */
function releaseFullyDone(version) {
  if (!execQuiet(`git tag -l v${version}`)) return false
  const rel = releaseState(version)
  if (!rel || rel.isDraft) return false
  const cfg = loadOssConfig()
  if (cfg && !ossAlreadyDone(`v${version}`, cfg)) return false
  return true
}

/**
 * 解析本次发布的目标版本:
 * - --exact:当前版本
 * - --bump 且存在"在途发布"(版本文件已 bump、CHANGELOG 顶部 == 当前版本,
 *   但该版本未完整发布)→ **锁定该版本续跑**——否则重跑会把已 bump 过的
 *   currentVersion 再 bump 一次(0.16.0 中断后重跑 --bump minor 会跳到 0.17.0)
 * - --bump 且上个版本已完整发布 → 正常计算新版本
 */
function resolveTargetVersion(args) {
  const current = getCurrentVersion()
  if (args.exact) return current

  const top = changelogTopVersion(fs.readFileSync(VERSION_FILES.changelog, 'utf-8'))
  if (top && top === current && !releaseFullyDone(top)) {
    logInfo(`\x1b[33m检测到未完成的发布 v${top}(版本文件与 CHANGELOG 已就绪)——锁定为续跑目标,不再二次 bump\x1b[0m`)
    return top
  }
  return bumpVersion(current, args.bumpType)
}

// ============================================
// 参数解析
// ============================================

function parseArgs() {
  const args = process.argv.slice(2)
  const parsed = { bumpType: null, releaseNotes: null, skipCI: false, ossOnly: null, yes: true, exact: false, local: false }

  for (let i = 0; i < args.length; i++) {
    switch (args[i]) {
      case '--bump':
        parsed.bumpType = args[++i]
        break
      case '--notes':
        parsed.releaseNotes = args[++i]?.replace(/\\n/g, '\n')
        break
      case '--skip-ci':
        parsed.skipCI = true
        break
      case '--local':
        parsed.local = true
        break
      case '--oss-only':
        parsed.ossOnly = args[++i]
        break
      case '--yes':
        parsed.yes = true
        break
      case '--no':
        parsed.yes = false
        break
      case '--exact':
        parsed.exact = true
        break
      case '--help':
      case '-h':
        console.log(`
CC-Box 自动化发布脚本(本地化构建 + 断点续跑)

用法:
  npm run release -- --local --bump <type> --notes "<notes>"   发布新版本(标准:三机本地构建)
  npm run release -- --exact --notes "<notes>" --skip-ci      CI 兜底收尾(先手动 dispatch workflow)
  npm run release -- --oss-only <version>                     仅上传 OSS(产物完整时免代理)

设计:
  - --local:win 本机 / 本机 WSL2(Linux x64) / ssh mac 测试机 三机并行构建,
    不再依赖 GitHub CI 排队;产物收齐后传 OSS,最后建 GitHub Release(产物 best-effort)
  - 每个阶段幂等:任何一步失败后重跑同一命令,自动跳过已完成部分
    (构建按机器粒度跳过:该机产物已就位则不再构建)
  - 网络域路由:GitHub 走代理(默认 ${PROXY},CC_BOX_PROXY 可覆盖),
    Gitee/OSS/阿里云强制直连,局域网 ssh 清代理——全程开着代理可一次跑完
  - 签名私钥:各构建机 ~/.cc-box/release/signing.key + signing.pwd,
    绝不入仓库(准备见 cc-box-release skill「构建拓扑」)

参数:
  --local            本地三机构建(标准路径,不再触发/等待 GitHub CI)
  --bump <type>      版本类型: major / minor / patch(与 --exact 二选一)
  --exact            使用当前版本发布,不 bump 版本号
  --notes "<notes>"  Release notes,用 \\n 表示换行(必填)
  --skip-ci          跳过 CI 监控(CI 兜底路径收尾时使用)
  --oss-only <ver>   仅处理指定版本的 OSS(如 --oss-only v0.16.0;产物完整时免代理)
  --yes              自动确认(默认)
  --no               显示确认提示(人工执行时使用)

示例:
  npm run release -- --local --bump patch --notes "### Fixed\\n- Fix copy issue"
  npm run release -- --oss-only v0.16.0
`)
        process.exit(0)
    }
  }
  return parsed
}

// ============================================
// 主流程
// ============================================

async function main() {
  const args = parseArgs()

  // 独立 OSS 上传模式
  if (args.ossOnly) {
    ossUploadOnly(args.ossOnly)
    return
  }

  if (!args.exact && !args.bumpType) {
    logError('需要指定 --bump <type> 或 --exact')
    process.exit(1)
  }
  if (args.bumpType && !['major', 'minor', 'patch'].includes(args.bumpType)) {
    logError(`无效的 bump 类型: ${args.bumpType}`)
    process.exit(1)
  }
  if (!args.releaseNotes) {
    logError('缺少必填参数 --notes')
    process.exit(1)
  }

  console.log('\x1b[35m======================================')
  console.log('     CC-Box 自动化发布脚本(断点续跑版)')
  console.log('======================================\x1b[0m')

  const currentVersion = getCurrentVersion()
  const newVersion = resolveTargetVersion(args)
  console.log(
    args.exact || newVersion === currentVersion
      ? `\n\x1b[33m目标版本: v${newVersion}\x1b[0m`
      : `\n\x1b[33m版本更新: v${currentVersion} -> v${newVersion}(${args.bumpType})\x1b[0m`,
  )

  console.log('\nRelease Notes 预览:')
  console.log(args.releaseNotes)

  reportProxyStatus()

  if (!args.yes) {
    const confirmed = await askConfirm('\n是否继续?(y/n) ')
    if (!confirmed) {
      logInfo('已取消发布')
      process.exit(0)
    }
  }

  // ===== 阶段一:prepare + 分仓库推送(两种模式共用) =====
  logStep('\n—— 阶段一:prepare 与推送(GitHub 走代理 / Gitee 直连)——')
  if (!args.exact && !versionFilesReady(newVersion)) {
    updateVersionFiles(newVersion)
  } else if (versionFilesReady(newVersion)) {
    logSuccess(`版本文件已是 v${newVersion},跳过 bump`)
  }
  updateChangelog(newVersion, args.releaseNotes)
  gitCommit(newVersion)
  pushRelease(newVersion)

  let ossOk = false
  if (args.local) {
    // ===== 本地模式(标准):三机并行构建 → OSS → GitHub Release =====
    const tag = `v${newVersion}`
    // 取 tag 指向的 commit(不是 annotated tag 对象本身):构建机 rev-parse HEAD 得到的是
    // commit SHA,拿 tag 对象 SHA 比对永远不等——2026-12-30 v0.17.32 首跑实测被拦。
    // 必须带引号:Windows 下 execSync 走 cmd.exe,裸的 ^ 是 cmd 转义符会被吃掉
    const sha = localRefSha(`"${tag}^{commit}"`)
    if (!sha) {
      logError(`tag ${tag} 不存在——推送阶段异常,请人工检查`)
      process.exit(1)
    }
    const versionDir = await buildLocalArtifacts(newVersion, sha, tag)

    logStep('\n—— OSS 上传(直连,不受代理影响)——')
    uploadToOSS(tag, versionDir, args.releaseNotes)
    ossOk = true

    publishReleaseLocal(newVersion, args.releaseNotes, versionDir)
  } else {
    // ===== CI 兜底模式(旧链路;release.yml 已改手动 dispatch,见文档「CI 兜底」) =====
    if (!args.skipCI) {
      await watchCIBuild(newVersion)
    } else {
      logInfo('--skip-ci:跳过 CI 监控')
    }

    publishRelease(newVersion, args.releaseNotes)

    const downloaded = downloadGitHubRelease(`v${newVersion}`)

    logStep('\n—— OSS 上传(直连,不受代理影响)——')
    if (downloaded) {
      uploadToOSS(`v${newVersion}`, downloaded.versionDir, args.releaseNotes)
      ossOk = true
    }
  }

  console.log(`\n\x1b[32m======================================`)
  console.log(`     发布完成!v${newVersion}`)
  console.log('======================================\x1b[0m')
  if (!ossOk) {
    console.log('\n\x1b[33m⚠ OSS 未上传,发布不完整——代理开启后补传:\x1b[0m')
    console.log(`  npm run release -- --oss-only v${newVersion}`)
  }
  logInfo('前端改动: npm run build + scp -r dist/* root@orczh.top:/opt/cc-box/web/')
  logInfo('relay 二进制改动: npm run deploy:relay')
}

// 只在直接运行时执行主流程(被 require 时不执行)
if (require.main === module) {
  main().catch(e => {
    logError(e.message)
    printResumeHint()
    process.exit(1)
  })
}
