import { describe, expect, it } from 'vitest'
import { formatBytes } from '../../website/src/lib/format'

// 期望值全部手算：1024 进制，MB 一位小数
describe('DownloadSection_FormatBytes', () => {
  it('0、负数、NaN、非数字显示 —', () => {
    expect(formatBytes(0)).toBe('—')
    expect(formatBytes(-1024)).toBe('—')
    expect(formatBytes(Number.NaN)).toBe('—')
    expect(formatBytes('8.9 MB')).toBe('—')
  })

  it('500KB（512000 字节）显示 500 KB', () => {
    expect(formatBytes(500 * 1024)).toBe('500 KB')
  })

  // MB/GB 均保留一位小数
  it.each([
    ['915MB（959447040 字节）', 959447040, '915.0 MB'],
    ['90MB（94371840 字节）', 94371840, '90.0 MB'],
    ['2GB（2147483648 字节）', 2147483648, '2.0 GB'],
  ])('%s 显示 %s', (_label, bytes, expected) => {
    expect(formatBytes(bytes)).toBe(expected)
  })

  it('不足 1KB 的值四舍五入为整数 KB', () => {
    expect(formatBytes(512)).toBe('1 KB')
    expect(formatBytes(100)).toBe('0 KB')
  })
})
