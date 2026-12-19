//! 第三方许可声明：编译期嵌入二进制，随安装包一起分发。
//!
//! MIT 要求「本软件的所有副本或实质部分」都带上版权与许可声明；应用里通过
//! 设置 → 关于 → 第三方许可 展示（命令 `get_third_party_notices`）。
//! 改动 `THIRD_PARTY_NOTICES.md` 或 `third_party/` 下的许可文件后无需额外步骤，重新编译即生效。

/// 「关于」页展示的完整文本（`concat!` 只接受字面量，`include_str!` 可直接嵌入）
pub const TEXT: &str = concat!(
    include_str!("../../THIRD_PARTY_NOTICES.md"),
    "\n\n---\n\n# cc-switch — MIT License\n\n",
    include_str!("../../third_party/cc-switch/LICENSE"),
);
