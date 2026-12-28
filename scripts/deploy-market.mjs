// ccbox-market 发布到 OSS：把市场仓库的相对路径条目改写成 archive 源
// （逐插件 zip + marketplace.json），上传后 Claude CLI 注册/安装全程走 HTTPS，
// 不再需要 git，也就不会撞上 Gitee 对部分网络要求登录的问题。
//
// 用法：
//   npm run deploy:market -- --market <市场仓库路径>              # 构建 + 上传 + 公网校验
//   npm run deploy:market -- --market <市场仓库路径> --build-only # 只构建（不需要 OSS 凭据）
//
// 产物：<市场仓库>/dist/market/
//   marketplace.json        每个条目的 source 换成 { source: "archive", url, sha256 }
//   plugins/<name>/<sha256>.zip   内容寻址：内容不变则文件名不变，旧包永不下线
//
// 上传目标 oss://<bucket>/market/，与 data/、cc-box/、deps/、官网根路径互不相干。
// 顺序固定：先传全部 zip，最后传 marketplace.json——清单引用的包一定先就位。
//
// ⚠️ 安全红线：不得对 oss://<bucket>/ 或 cc-box/、deps/、data/ 执行 rm；
//    market/plugins/ 下的历史 zip 也不删（已安装用户仍可能按旧清单下载）。

import { execSync } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { crc32, deflateRawSync } from 'node:zlib'

const PROJECT_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const OSS_CONFIG_PATH = path.join(PROJECT_ROOT, 'scripts/oss-config.json')
const OSS_PREFIX = 'market'
const PUBLIC_BASE = 'https://ccbox.orczh.top'
const NULL_DEVICE = process.platform === 'win32' ? 'NUL' : '/dev/null'

// Claude Code 对 archive 插件源的限制（plugins/host-marketplace「保持在托管文件的下载限制内」）
const LIMITS = {
  zipBytes: 256 * 1024 * 1024,
  fileBytes: 512 * 1024 * 1024,
  totalBytes: 1024 * 1024 * 1024,
  entries: 100000,
  ratio: 50,
}

// 与市场仓库 .gitignore 一致的排除项：zip 内容 = git 会收录的内容
const EXCLUDE_DIRS = new Set(['node_modules', '.git', '.idea', '.vscode'])
const EXCLUDE_FILES = new Set(['.DS_Store', 'Thumbs.db'])
const EXCLUDE_EXTS = new Set(['.swp'])

const logStep = (m) => console.log(`\n\x1b[36m==> ${m}\x1b[0m`)
const logOk = (m) => console.log(`\x1b[32m✓ ${m}\x1b[0m`)
const logErr = (m) => console.log(`\x1b[31m✗ ${m}\x1b[0m`)
const logWarn = (m) => console.log(`\x1b[33m! ${m}\x1b[0m`)
const logInfo = (m) => console.log(m)

const fmtSize = (n) => (n >= 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)}M` : `${(n / 1024).toFixed(0)}K`)

// ---------- zip（最小实现：固定时间戳 + 固定压缩级别 → 同内容同字节，sha256 可复现） ----------

// 1980-01-01 00:00:00（DOS 时间格式的最早值）
const DOS_TIME = 0
const DOS_DATE = (0 << 9) | (1 << 5) | 1
const UNIX_FILE_MODE = 0o100644

/** files: [{ name: 正斜杠相对路径, data: Buffer }] → zip Buffer */
function buildZip(files) {
  const local = []
  const central = []
  let offset = 0
  for (const f of files) {
    const name = Buffer.from(f.name, 'utf8')
    const crc = crc32(f.data) >>> 0 // 返回有符号 int32，zip 要无符号
    const deflated = f.data.length >= 64 ? deflateRawSync(f.data, { level: 9 }) : f.data
    const method = deflated.length < f.data.length ? 8 : 0
    const body = method === 8 ? deflated : f.data

    const lh = Buffer.alloc(30)
    lh.writeUInt32LE(0x04034b50, 0)
    lh.writeUInt16LE(20, 4)
    lh.writeUInt16LE(0x0800, 6) // bit 11：文件名 UTF-8
    lh.writeUInt16LE(method, 8)
    lh.writeUInt16LE(DOS_TIME, 10)
    lh.writeUInt16LE(DOS_DATE, 12)
    lh.writeUInt32LE(crc, 14)
    lh.writeUInt32LE(body.length, 18)
    lh.writeUInt32LE(f.data.length, 22)
    lh.writeUInt16LE(name.length, 26)
    local.push(lh, name, body)

    const ch = Buffer.alloc(46)
    ch.writeUInt32LE(0x02014b50, 0)
    ch.writeUInt16LE((3 << 8) | 20, 4) // made by：unix，让解压方沿用下面的权限位
    ch.writeUInt16LE(20, 6)
    ch.writeUInt16LE(0x0800, 8)
    ch.writeUInt16LE(method, 10)
    ch.writeUInt16LE(DOS_TIME, 12)
    ch.writeUInt16LE(DOS_DATE, 14)
    ch.writeUInt32LE(crc, 16)
    ch.writeUInt32LE(body.length, 20)
    ch.writeUInt32LE(f.data.length, 24)
    ch.writeUInt16LE(name.length, 28)
    ch.writeUInt32LE((UNIX_FILE_MODE << 16) >>> 0, 38)
    ch.writeUInt32LE(offset, 42)
    central.push(ch, name)

    offset += 30 + name.length + body.length
  }
  const cdSize = central.reduce((n, b) => n + b.length, 0)
  const eocd = Buffer.alloc(22)
  eocd.writeUInt32LE(0x06054b50, 0)
  eocd.writeUInt16LE(files.length, 8)
  eocd.writeUInt16LE(files.length, 10)
  eocd.writeUInt32LE(cdSize, 12)
  eocd.writeUInt32LE(offset, 16)
  return Buffer.concat([...local, ...central, eocd])
}

/** 目录 → [{ name, data }]，按路径排序；跳过空目录与排除项；符号链接报错（git 托管同样不保证可用） */
function collectFiles(dir) {
  const out = []
  const walk = (cur, rel) => {
    for (const ent of fs.readdirSync(cur, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name, 'en'))) {
      if (ent.isSymbolicLink()) throw new Error(`符号链接不打包: ${path.join(cur, ent.name)}`)
      const r = rel ? `${rel}/${ent.name}` : ent.name
      if (ent.isDirectory()) {
        if (EXCLUDE_DIRS.has(ent.name)) continue
        walk(path.join(cur, ent.name), r)
      } else if (ent.isFile()) {
        if (EXCLUDE_FILES.has(ent.name) || EXCLUDE_EXTS.has(path.extname(ent.name))) continue
        out.push({ name: r, data: fs.readFileSync(path.join(cur, ent.name)) })
      }
    }
  }
  walk(dir, '')
  return out
}

function readPluginVersion(pluginDir) {
  for (const p of ['.claude-plugin/plugin.json', 'plugin.json']) {
    const file = path.join(pluginDir, p)
    const json = readJson(file)
    if (json && typeof json.version === 'string') return json.version
  }
  return null
}

// ---------- 组件摘要（条目的 ccbox.components） ----------
// CC-Box 市场详情「包含内容」靠扫市场仓库里的插件源码目录；archive 源的插件安装前
// 没有本地源码，只能看这里写好的摘要（CC-Box 侧 store.rs::parse_components 在
// 无可扫内容时回退读它；有本地源码一律实扫）。规则与那边的目录自动发现对应：
// commands/agents 单层 *.md、skills 单层含 SKILL.md 的子目录、hooks/mcp 取事件名/
// 服务器名；plugin.json 的路径声明优先。Claude 忽略 ccbox 字段。

// 与 CC-Box 的 MAX_COMPONENT_NAMES 一致：单类超过只留前 40 个
const MAX_COMPONENT_NAMES = 40

/** 读 JSON 文件：去 UTF-8 BOM（市场仓库曾因 BOM 让 CLI 报 Unrecognized token）；失败返回 null */
function readJson(file) {
  try {
    const text = fs.readFileSync(file, 'utf8')
    return JSON.parse(text.charCodeAt(0) === 0xfeff ? text.slice(1) : text)
  } catch {
    return null
  }
}

/** declared：plugin.json 里某键的字符串 / 字符串或 {name} 数组 / 对象键 → 原始声明列表 */
function declaredList(value) {
  if (typeof value === 'string') return [value]
  if (Array.isArray(value)) return value.map((v) => (typeof v === 'string' ? v : v && v.name)).filter((v) => typeof v === 'string')
  if (value && typeof value === 'object') return Object.keys(value)
  return []
}

/** 声明的原始值在插件目录里落成什么：目录/文件按类型扫，否则取名字（对应 expand_declared） */
function expandDeclared(raws, dir, names, kind) {
  const out = []
  const scanDir = (d, md) => {
    const prefix = d.endsWith('/') ? d : `${d}/`
    for (const n of names) {
      if (!n.startsWith(prefix)) continue
      const rest = n.slice(prefix.length)
      if (md) {
        if (!rest.includes('/') && rest.endsWith('.md')) out.push(rest.slice(0, -3))
      } else if (rest.split('/').length === 2 && rest.endsWith('/SKILL.md')) {
        out.push(rest.split('/')[0])
      }
    }
  }
  for (const raw of raws) {
    const rel = raw.replace(/^\.\//, '').replace(/\\/g, '/').replace(/\/+$/, '')
    if (rel && names.some((n) => n === rel || n.startsWith(`${rel}/`))) {
      scanDir(rel, kind === 'md')
      continue
    }
    const seg = rel.split('/').pop().replace(/\.(md|json)$/, '').trim()
    if (seg) out.push(seg)
  }
  return out
}

/** 文件 → 对象键（兼容 { <wrapper>: {...} } 与直接 {...}；hooks 只取值为数组的键） */
function mapKeys(dir, rel, wrapper, arraysOnly) {
  const v = readJson(path.join(dir, rel))
  if (!v || typeof v !== 'object') return []
  const m = v[wrapper] && typeof v[wrapper] === 'object' && !Array.isArray(v[wrapper]) ? v[wrapper] : v
  return Object.keys(m).filter((k) => !arraysOnly || Array.isArray(m[k]))
}

function finish(list) {
  return [...new Set(list)].sort().slice(0, MAX_COMPONENT_NAMES)
}

function summarizeComponents(dir, files) {
  const names = files.map((f) => f.name)
  const pj = readJson(path.join(dir, '.claude-plugin', 'plugin.json')) || readJson(path.join(dir, 'plugin.json')) || {}
  const dirMd = (d) => names.filter((n) => n.startsWith(`${d}/`) && !n.slice(d.length + 1).includes('/') && n.endsWith('.md'))
  const dirSkills = (d) => names.filter((n) => n.startsWith(`${d}/`) && n.slice(d.length + 1).split('/').length === 2 && n.endsWith('/SKILL.md'))

  const categories = {
    commands: expandDeclared(declaredList(pj.commands), dir, names, 'md'),
    agents: expandDeclared(declaredList(pj.agents), dir, names, 'md'),
    skills: expandDeclared(declaredList(pj.skills), dir, names, 'skills'),
    hooks: [...declaredList(pj.hooks)],
    mcpServers: [...declaredList(pj.mcpServers)],
    lspServers: [...declaredList(pj.lspServers)],
  }
  if (categories.commands.length === 0) categories.commands = dirMd('commands').map((n) => n.slice(9, -3))
  if (categories.agents.length === 0) categories.agents = dirMd('agents').map((n) => n.slice(7, -3))
  if (categories.skills.length === 0) categories.skills = dirSkills('skills').map((n) => n.slice(7).split('/')[0])
  if (categories.hooks.length === 0) categories.hooks = [...mapKeys(dir, 'hooks/hooks.json', 'hooks', true), ...mapKeys(dir, 'hooks.json', 'hooks', true)]
  if (categories.mcpServers.length === 0) categories.mcpServers = [...mapKeys(dir, '.mcp.json', 'mcpServers'), ...mapKeys(dir, 'mcp.json', 'mcpServers')]
  if (categories.lspServers.length === 0) categories.lspServers = mapKeys(dir, '.lsp.json', 'mcpServers')

  const out = {}
  for (const [k, v] of Object.entries(categories)) {
    const list = finish(v)
    if (list.length > 0) out[k] = list
  }
  return Object.keys(out).length > 0 ? out : null
}

// ---------- 构建 ----------

function build(marketRepo) {
  const manifestPath = path.join(marketRepo, '.claude-plugin', 'marketplace.json')
  if (!fs.existsSync(manifestPath)) throw new Error(`不是市场仓库（缺 .claude-plugin/marketplace.json）: ${marketRepo}`)
  const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'))
  if (!Array.isArray(manifest.plugins) || manifest.plugins.length === 0) throw new Error('marketplace.json 没有 plugins')

  const outDir = path.join(marketRepo, 'dist', 'market')
  fs.rmSync(outDir, { recursive: true, force: true })
  fs.mkdirSync(path.join(outDir, 'plugins'), { recursive: true })

  const dirty = sh(`git status --porcelain -- plugins .claude-plugin`, { cwd: marketRepo, allowFail: true, silent: true })
  if (dirty && dirty.trim()) logWarn('市场仓库有未提交改动，发布的是工作区内容（记得提交，保持 Gitee 镜像与 OSS 一致）')

  const rows = []
  let totalRaw = 0
  let totalZip = 0
  const plugins = manifest.plugins.map((entry) => {
    if (typeof entry.name !== 'string' || !entry.name) throw new Error(`条目缺 name: ${JSON.stringify(entry).slice(0, 80)}`)
    const src = entry.source
    if (typeof src !== 'string' || !src.startsWith('./') || src.includes('..')) {
      throw new Error(`条目 ${entry.name} 的 source 必须是 ./ 开头的相对路径，现为 ${JSON.stringify(src)}`)
    }
    const pluginDir = path.join(marketRepo, src)
    if (!fs.statSync(pluginDir).isDirectory()) throw new Error(`条目 ${entry.name} 的目录不存在: ${pluginDir}`)

    const files = collectFiles(pluginDir)
    if (files.length === 0) throw new Error(`插件 ${entry.name} 没有可打包的文件: ${pluginDir}`)
    const rawBytes = files.reduce((n, f) => n + f.data.length, 0)
    if (files.length > LIMITS.entries) throw new Error(`插件 ${entry.name} 文件数 ${files.length} 超过 ${LIMITS.entries}`)
    if (files.some((f) => f.data.length > LIMITS.fileBytes)) throw new Error(`插件 ${entry.name} 有单文件超过 512M`)
    if (rawBytes > LIMITS.totalBytes) throw new Error(`插件 ${entry.name} 解压后超过 1G`)

    const zip = buildZip(files)
    const sha256 = crypto.createHash('sha256').update(zip).digest('hex')
    if (zip.length > LIMITS.zipBytes) throw new Error(`插件 ${entry.name} 的 zip 超过 256M`)
    const ratio = rawBytes / zip.length
    if (ratio > LIMITS.ratio) throw new Error(`插件 ${entry.name} 压缩比 ${ratio.toFixed(1)} 超过 ${LIMITS.ratio}，Claude Code 会拒绝解压`)

    const zipRel = `plugins/${entry.name}/${sha256}.zip`
    fs.mkdirSync(path.join(outDir, 'plugins', entry.name), { recursive: true })
    fs.writeFileSync(path.join(outDir, zipRel), zip)
    totalRaw += rawBytes
    totalZip += zip.length
    rows.push({ name: entry.name, files: files.length, rawBytes, zipBytes: zip.length, ratio })

    // 版本：CLI 的优先级是 plugin.json.version > 条目 version > archive sha256。
    // archive 源安装前读不到 zip 里的 plugin.json，所以有版本的一律写进条目；
    // 没有的不写，CLI 按 sha256 计算版本，内容一变就视为新版本。
    const pluginVersion = readPluginVersion(pluginDir)
    if (entry.version && pluginVersion && entry.version !== pluginVersion) {
      throw new Error(`插件 ${entry.name} 条目 version=${entry.version} 与 plugin.json version=${pluginVersion} 不一致`)
    }
    const version = entry.version || pluginVersion
    const ccbox = entry.ccbox && typeof entry.ccbox === 'object' ? entry.ccbox : {}
    const components = summarizeComponents(pluginDir, files)
    return {
      ...entry,
      ...(version ? { version } : {}),
      // 保留精选字段，追加组件摘要（无内容就不写，避免清单里堆空段）
      ...(components || Object.keys(ccbox).length ? { ccbox: { ...ccbox, ...(components ? { components } : {}) } } : {}),
      source: { source: 'archive', url: `${PUBLIC_BASE}/${OSS_PREFIX}/${zipRel}`, sha256 },
    }
  })

  // 顶层原样保留（name / owner / metadata），只换条目
  const out = { ...manifest, plugins }
  fs.writeFileSync(path.join(outDir, 'marketplace.json'), JSON.stringify(out, null, 2) + '\n')

  logStep('[1/3] 构建')
  for (const r of rows) {
    logInfo(`  ${r.name.padEnd(32)} ${String(r.files).padStart(5)} 文件  ${fmtSize(r.rawBytes).padStart(7)} → ${fmtSize(r.zipBytes).padStart(7)}`)
  }
  logOk(`${rows.length} 个插件，${fmtSize(totalRaw)} → ${fmtSize(totalZip)}（压缩比 ${(totalRaw / totalZip).toFixed(1)}）`)
  logOk(`产物: ${outDir}`)
  return outDir
}

// ---------- 上传 ----------

// 阿里云直连：清空代理 env（本地代理会污染 ossutil/阿里云请求）
function sh(cmd, { cwd = PROJECT_ROOT, silent = false, allowFail = false } = {}) {
  const env = { ...process.env }
  for (const v of ['HTTP_PROXY', 'HTTPS_PROXY', 'http_proxy', 'https_proxy']) delete env[v]
  try {
    return execSync(cmd, { encoding: 'utf-8', stdio: silent ? 'pipe' : 'inherit', env, cwd })
  } catch (e) {
    if (allowFail) return null
    logErr(`命令失败: ${cmd}`)
    if (String(e.stderr || '').trim()) logInfo(String(e.stderr).trim().split('\n').slice(-3).join('\n'))
    process.exit(1)
  }
}

function loadOssConfig() {
  if (!fs.existsSync(OSS_CONFIG_PATH)) {
    logErr(`OSS 配置文件不存在: ${OSS_CONFIG_PATH}`)
    process.exit(1)
  }
  const config = JSON.parse(fs.readFileSync(OSS_CONFIG_PATH, 'utf-8'))
  if (!config.bucketName || !config.region || !config.accessKeyId || !config.accessKeySecret) {
    logErr('OSS 配置缺失,请检查 scripts/oss-config.json')
    process.exit(1)
  }
  return config
}

function ensureOssutil() {
  const name = process.platform === 'win32' ? 'ossutil64.exe' : process.platform === 'darwin' ? 'ossutilmac64' : 'ossutil64'
  const ossUtilPath = path.join(PROJECT_ROOT, name)
  if (!fs.existsSync(ossUtilPath)) {
    logInfo(`下载 ossutil (${name})...`)
    sh(
      `node -e "const https=require('https'),fs=require('fs');const ws=fs.createWriteStream(process.argv[1]);https.get(process.argv[2],r=>r.pipe(ws));" "${ossUtilPath}" "https://gosspublic.alicdn.com/ossutil/1.7.14/${name}"`,
    )
    if (process.platform !== 'win32') fs.chmodSync(ossUtilPath, 0o755)
  }
  return ossUtilPath
}

/** HTTP 状态码；HEAD 非 200 时退回 GET 再取一次（OSS 个别路径对 HEAD 返回 403 属已知怪癖） */
function httpStatus(url, head = false) {
  const probe = (h) =>
    (sh(`curl -s -o ${NULL_DEVICE} -w "%{http_code}" ${h ? '-I ' : ''}--max-time 10 "${url}"`, { silent: true, allowFail: true }) || '').trim()
  const status = probe(head)
  return head && status !== '200' ? probe(false) : status
}

function upload(outDir) {
  logStep('[2/3] 上传到 OSS')
  const { bucketName, region, accessKeyId, accessKeySecret } = loadOssConfig()
  const ossutil = ensureOssutil()
  sh(`"${ossutil}" config -e ${region}.aliyuncs.com -i ${accessKeyId} -k ${accessKeySecret} -L CH`)
  // 先包后清单；只覆盖上传，不删除远端任何对象。
  // ossutil 1.x 的 `cp -r <dir> oss://bucket/<非空前缀>/` 传的是 <dir> 的内容（不含目录名）
  // ——实测传到 market/ 会落成 market/<插件名>/；根前缀 oss://bucket/ 才保留目录名
  // （deploy-site 的 assets 即此情形）。所以目标必须写全到 plugins/
  sh(`"${ossutil}" cp -r "${path.join(outDir, 'plugins')}" "oss://${bucketName}/${OSS_PREFIX}/plugins/" -f`)
  sh(`"${ossutil}" cp "${path.join(outDir, 'marketplace.json')}" "oss://${bucketName}/${OSS_PREFIX}/marketplace.json" -f --meta Cache-Control:no-cache`)
  // zip 文件名即内容哈希，永不改变 → 长缓存；cp -r 的 --meta 递归时不落，用 set-meta 统一补
  sh(
    `"${ossutil}" set-meta "oss://${bucketName}/${OSS_PREFIX}/plugins/" "Cache-Control:max-age=31536000,immutable" -r -f --update`,
  )
  logOk(`oss://${bucketName}/${OSS_PREFIX}/`)

  logStep('[3/3] 公网校验')
  const manifestUrl = `${PUBLIC_BASE}/${OSS_PREFIX}/marketplace.json`
  let failed = false
  const manifestStatus = httpStatus(manifestUrl)
  if (manifestStatus === '200') logOk(`200 ${manifestUrl}`)
  else {
    logErr(`校验失败(非 200): ${manifestUrl}`)
    failed = true
  }
  const manifest = JSON.parse(fs.readFileSync(path.join(outDir, 'marketplace.json'), 'utf8'))
  for (const p of manifest.plugins) {
    const status = httpStatus(p.source.url, true)
    if (status !== '200') {
      logErr(`校验失败(HTTP ${status || '无响应'}): ${p.source.url}`)
      failed = true
    }
  }
  if (failed) process.exit(1)
  logOk(`${manifest.plugins.length} 个 zip 全部可达`)
  logOk(`ccbox-market 发布完成：${manifestUrl}`)
}

function parseArgs() {
  const args = process.argv.slice(2)
  const get = (flag) => {
    const i = args.indexOf(flag)
    return i >= 0 ? args[i + 1] : undefined
  }
  return {
    market: get('--market'),
    buildOnly: args.includes('--build-only'),
  }
}

function main() {
  const { market, buildOnly } = parseArgs()
  if (!market) {
    logErr('用法: npm run deploy:market -- --market <市场仓库路径> [--build-only]')
    process.exit(1)
  }
  const outDir = build(path.resolve(market))
  if (buildOnly) {
    logInfo('\n--build-only：未上传。')
    return
  }
  upload(outDir)
}

main()
