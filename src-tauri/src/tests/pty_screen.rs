//! PTY 屏幕缓冲解析（Ink TUI 转义序列）与 shell 引号包裹测试。

use crate::pty::{run_claude_pty_command, PtyOut, PtyScreen, shell_quote};

/// bash / PowerShell 单引号包裹：内部单引号以 '' 转义（POSIX 与 PowerShell
/// 同语义），包裹后 $、反引号等一律字面处理——注入面收敛点
#[test]
fn ShellQuote_SingleQuoteEscape_001() {
    assert_eq!(shell_quote("abc"), "'abc'");
    assert_eq!(shell_quote("it's"), "'it''s'");
    assert_eq!(shell_quote(""), "''");
    // 含 shell 元字符的来源被完整字面包裹
    assert_eq!(shell_quote("a$(rm -rf)b`c`d e"), "'a$(rm -rf)b`c`d e'");
}

/// ESC[nC（光标右移）在提取时表现为空格——Ink TUI 用它画词间空格（实测根因）
#[test]
fn PtyScreen_CufAsSpace_001() {
    let mut s = PtyScreen::default();
    s.feed("Installed\u{1b}[1Cplugins:\u{1b}[1C2 items");
    assert_eq!(s.dump_lines(), vec!["Installed plugins: 2 items"]);
}

/// CUP 绝对定位写两处，dump 按行还原（跳过中间全空行）
#[test]
fn PtyScreen_CupPosition_002() {
    let mut s = PtyScreen::default();
    s.feed("\u{1b}[3;3H❯\u{1b}[1Cplugin-a\u{1b}[6;5HVersion:\u{1b}[1C1.2.3");
    assert_eq!(s.dump_lines(), vec!["  ❯ plugin-a", "    Version: 1.2.3"]);
}

/// 清屏后重写：旧内容消失，只剩新帧（spinner 重绘的矩阵语义）
#[test]
fn PtyScreen_ClearRedraw_003() {
    let mut s = PtyScreen::default();
    s.feed("\u{1b}[2J\u{1b}[H⠙ Installing\u{1b}[2J\u{1b}[H✔ Done");
    assert_eq!(s.dump_lines(), vec!["✔ Done"]);
}

/// 底部滚动：超出屏高的行顶出首行；结尾 \r\n 在底部同样滚动（真实终端语义）
#[test]
fn PtyScreen_ScrollBottom_004() {
    let mut s = PtyScreen::new(40, 3);
    s.feed("row1\r\nrow2\r\nrow3\r\nrow4\r\n");
    assert_eq!(s.dump_lines(), vec!["row3", "row4"]);
}

/// OSC 标题与 SCS 字符集序列不残留字符（ESC]0;...BEL / ESC(B）
#[test]
fn PtyScreen_OscScsNoResidue_005() {
    let mut s = PtyScreen::default();
    s.feed("\u{1b}]0;window title\u{7}\u{1b}(Bplain");
    assert_eq!(s.dump_lines(), vec!["plain"]);
}

/// 跨 chunk 半序列：CSI 拆在两个 feed 里仍正确解析
#[test]
fn PtyScreen_CrossChunkSeq_006() {
    let mut s = PtyScreen::default();
    s.feed("A\u{1b}[1");
    s.feed("CB");
    assert_eq!(s.dump_lines(), vec!["A B"]);
}

/// 手动诊断探针：真实跑一次 claude CLI 并打印解析结果（需本机 claude CLI，默认忽略）
///
/// 手动实测：cargo test PtyOnce_LivePluginList_007 -- --ignored --nocapture
/// CCBOX_DEBUG_PTY_RAW=1 时额外打印原始 PTY 字节（排查 spinner 序列残留）
#[test]
#[ignore]
fn PtyOnce_LivePluginList_007() {
    // 任意命令可用环境变量注入：CCBOX_PTY_TEST_ARGS="plugin,list"
    let args: Vec<String> = std::env::var("CCBOX_PTY_TEST_ARGS")
        .unwrap_or_else(|_| "plugin,list".into())
        .split(',')
        .map(str::to_string)
        .collect();
    let argrefs: Vec<&str> = args.iter().map(String::as_str).collect();
    let (ok, full) = run_claude_pty_command(
        &argrefs,
        None,
        std::time::Duration::from_secs(120),
        |out| match out {
            PtyOut::Line(l) => println!("LINE: {l:?}"),
            PtyOut::Screen(s) => println!("SCREEN-RESET:\n{s}"),
        },
    )
    .expect("pty run failed");
    println!("success={ok}\n---FULL---\n{}", full);
}
