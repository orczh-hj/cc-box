// ===================== 启动期输出缓存与 ANSI 清理 =====================
// PTY 输出解码（decode_output，v0.12.2 GBK 乱码回归）的用例在 tests/platform.rs，
// 跨 read 边界行为在 tests/pty_decoder.rs。

// 秒退检测（startup_check）的错误信息携带 PTY 尾部输出：claude 自身的
// 报错文本不再随「前端终端尚未建立」丢失（Mac native claude 秒退白屏）。

use crate::pty::{StartupBuf, STARTUP_BUF_MAX};

// active=false 后不再收集（spawn 已收尾，缓存退役）
#[test]
fn StartupBuf_InactiveStopsCollecting_001() {
    let mut buf = StartupBuf {
        active: false,
        data: Vec::new(),
    };
    buf.append(b"late output");
    assert!(buf.data.is_empty());
}

// 超出上限丢弃头部、保留尾部（报错通常在最后）。
// 真值：输入第 i 字节 = i % 251（互不相同，丢头/丢尾/丢错长度都能区分）；
// 实现上限 4096，输入 4196 字节 → 保留 i ∈ [100, 4196) 共 4096 字节
#[test]
fn StartupBuf_CapsAtLimit_002() {
    let mut buf = StartupBuf {
        active: true,
        data: Vec::new(),
    };
    let big: Vec<u8> = (0..STARTUP_BUF_MAX + 100).map(|i| (i % 251) as u8).collect();
    buf.append(&big);

    assert_eq!(buf.data.len(), 4096);
    // 手算：首字节 100 % 251 = 100；末字节 4195 % 251 = 179
    assert_eq!(&buf.data[..3], &[100, 101, 102]);
    assert_eq!(buf.data[4095], 179);
    // 全量：保留的是输入的末尾 4096 字节（第 j 字节 = (j + 100) % 251）
    let expect: Vec<u8> = (0..4096).map(|j| ((j + 100) % 251) as u8).collect();
    assert_eq!(buf.data, expect);
}

// SGR 颜色序列被移除，文本保留；无序列的纯文本（含中文、制表符）原样通过。
// 真值：ANSI ESC 序列手算
#[test]
fn StripAnsi_RemovesSgr_001() {
    let cases = [
        ("\x1b[31merror\x1b[0m: bad args", "error: bad args"),
        ("你好 world\ttab", "你好 world\ttab"),
    ];
    for (input, want) in cases {
        assert_eq!(crate::pty::strip_ansi(input), want, "input {:?}", input);
    }
}

// 光标移动等多参数 CSI 与 OSC（标题）序列同样移除
#[test]
fn StripAnsi_RemovesCsiAndOsc_002() {
    assert_eq!(crate::pty::strip_ansi("\x1b[2J\x1b[Hhi\x1b]0;title\x07end"), "hiend");
}
