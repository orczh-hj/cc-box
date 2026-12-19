//! 第三方许可声明守卫：许可文本随二进制分发，且声明里列出的对应关系与源码一致。

use crate::third_party_notices::TEXT;

// 嵌入的文本带上游的版权行与 MIT 许可全文（MIT 的合规要求：副本必须保留这两样）
#[test]
fn ThirdPartyNotices_Embedded_001() {
    assert!(TEXT.contains("Copyright (c) 2025 Jason Young"), "upstream copyright line must be kept");
    assert!(TEXT.contains("MIT License"));
    assert!(TEXT.contains("Permission is hereby granted, free of charge"));
    assert!(TEXT.contains("THE SOFTWARE IS PROVIDED \"AS IS\""));
}

// NOTICE 里列的「上游文件 → CC-Box 文件」对应关系：CC-Box 一侧的文件必须真实存在，
// 且文件头注明来源（新增 / 改名转换文件时提醒同步 NOTICE）
#[test]
fn ThirdPartyNotices_MappedSourcesExist_001() {
    let transform = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/provider_proxy/transform");
    for file in [
        "responses.rs",
        "responses_stream.rs",
        "reasoning_bridge.rs",
        "chat.rs",
        "gemini.rs",
        "mod.rs",
    ] {
        let path = transform.join(file);
        let content = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(content.contains("cc-switch"), "{file} must state its upstream origin (cc-switch) in the header");
    }
}
