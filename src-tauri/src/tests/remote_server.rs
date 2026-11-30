//! 远程访问服务器（局域网直连）测试：票据直链 Range 与文件名。

use axum::http::{header, HeaderMap};

use crate::remote_server::{content_disposition, parse_range, RangeSpec};

fn range_header(v: &str) -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert(header::RANGE, v.parse().unwrap());
    h
}

/// 单区间 Range 解析真值表：区间内 / 开区间 / 末端截断 / 起点越界 → 416
#[test]
fn RemoteServer_Range_Parse_1() {
    assert!(matches!(
        parse_range(&range_header("bytes=10-19"), 100),
        RangeSpec::Partial(10, 19)
    ));
    assert!(matches!(
        parse_range(&range_header("bytes=10-"), 100),
        RangeSpec::Partial(10, 99)
    ));
    // 末端超出文件长度：截断到 size-1
    assert!(matches!(
        parse_range(&range_header("bytes=90-200"), 100),
        RangeSpec::Partial(90, 99)
    ));
    // 起点越界 → 416
    assert!(matches!(
        parse_range(&range_header("bytes=100-"), 100),
        RangeSpec::Unsatisfiable
    ));
    assert!(matches!(
        parse_range(&range_header("bytes=1000-1200"), 100),
        RangeSpec::Unsatisfiable
    ));
}

/// 不支持的 Range 形态（多区间 / 尾部 / 反向 / 无 Range / 空文件）回退全量 200
#[test]
fn RemoteServer_Range_UnsupportedFull_2() {
    // 多区间 / 尾部范围 / 反向 / 无 Range / 空文件 → 全量 200
    assert!(matches!(
        parse_range(&range_header("bytes=0-1,5-6"), 100),
        RangeSpec::Full
    ));
    assert!(matches!(
        parse_range(&range_header("bytes=-10"), 100),
        RangeSpec::Full
    ));
    assert!(matches!(
        parse_range(&range_header("bytes=10-5"), 100),
        RangeSpec::Full
    ));
    assert!(matches!(parse_range(&HeaderMap::new(), 100), RangeSpec::Full));
    assert!(matches!(
        parse_range(&range_header("bytes=0-"), 0),
        RangeSpec::Full
    ));
}

/// Content-Disposition 含 ASCII fallback 文件名与 RFC 5987 百分号编码的中文名
#[test]
fn RemoteServer_ContentDisposition_3() {
    let cd = content_disposition("报告 2024.pdf");
    assert!(cd.starts_with("attachment; "));
    assert!(cd.contains("filename*=UTF-8''"));
    // 中文百分号编码（报 = E6 8A A5）
    assert!(cd.contains("%E6%8A%A5%E5%91%8A"));
    assert!(cd.contains("filename=\""));
}
