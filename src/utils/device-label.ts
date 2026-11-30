/**
 * 设备自动标签：由浏览器 userAgent 推导「设备类别 · 浏览器」（如 `iPhone · Safari`）。
 *
 * 浏览器不暴露主机名与精确机型（iPhone 全系 UA 只写 iPhone，Android 在逐步移除机型），
 * 所以标签只到这个粒度；作为已配对设备的默认显示名，用户可在桌面手动重命名。
 * 纯函数：只依赖传入的 UA 字符串，便于测试。
 */
export function deviceLabelFromUa(ua: string): string {
  const u = ua || ''
  let os = ''
  if (/iPhone|iPod/i.test(u)) os = 'iPhone'
  else if (/iPad/i.test(u)) os = 'iPad'
  else if (/Android/i.test(u)) os = 'Android'
  else if (/Windows/i.test(u)) os = 'Windows'
  else if (/Mac OS X|Macintosh/i.test(u)) os = 'Mac'
  else if (/CrOS/i.test(u)) os = 'ChromeOS'
  else if (/Linux/i.test(u)) os = 'Linux'

  // 顺序有意义：国产浏览器/壳内浏览器的 UA 大多同时含 Chrome 与 Safari
  let browser = ''
  if (/MicroMessenger/i.test(u)) browser = 'WeChat'
  else if (/Edg\//i.test(u)) browser = 'Edge'
  else if (/QQBrowser/i.test(u)) browser = 'QQBrowser'
  else if (/UCBrowser/i.test(u)) browser = 'UC'
  else if (/HuaweiBrowser/i.test(u)) browser = 'Huawei'
  else if (/MiuiBrowser|XiaoMi/i.test(u)) browser = 'Mi'
  else if (/Firefox|FxiOS/i.test(u)) browser = 'Firefox'
  else if (/CriOS/i.test(u)) browser = 'Chrome'
  else if (/Chrome/i.test(u)) browser = 'Chrome'
  else if (/Safari/i.test(u)) browser = 'Safari'
  else if (/MSIE|Trident/i.test(u)) browser = 'IE'

  return [os, browser].filter(Boolean).join(' · ') || 'Browser'
}

/**
 * 已配对设备的显示名列表：手动名字 > 自动标签 > 「设备 N」；
 * 自动标签重名时追加序号（`iPhone · Safari`、`iPhone · Safari 2`），
 * 手动名字不处理（由用户自己区分）。
 */
export function pairedDeviceDisplayNames(
  devices: { name: string | null; autoLabel: string | null }[],
  fallback: (index: number) => string,
): string[] {
  const base = devices.map((d, i) => d.name?.trim() || d.autoLabel?.trim() || fallback(i + 1))
  const seen = new Map<string, number>()
  const total = new Map<string, number>()
  devices.forEach((d, i) => {
    if (!d.name?.trim() && d.autoLabel?.trim()) total.set(base[i], (total.get(base[i]) ?? 0) + 1)
  })
  // 同名条目：第一个不带序号，其后依次 2、3…
  return devices.map((d, i) => {
    const name = base[i]
    if (!(!d.name?.trim() && d.autoLabel?.trim())) return name
    const n = (seen.get(name) ?? 0) + 1
    seen.set(name, n)
    return (total.get(name) ?? 0) > 1 && n > 1 ? `${name} ${n}` : name
  })
}
