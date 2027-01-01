//! `man-core` 文本契约定向测试（24 章 T-24-TXT-01 的 core 层部分；G8-1 运行时基础）。

use man_core::text::{bytes, char_indices, chars, from_utf8, get_range, is_char_boundary};

const SAMPLE: &str = "aé中🙂";

#[test]
fn from_utf8_invalid_is_err() {
    // 合法：借用原切片，不替换/不复制。
    let ok = from_utf8(SAMPLE.as_bytes()).expect("valid UTF-8");
    assert_eq!(ok, SAMPLE);
    assert_eq!(from_utf8(&[]).unwrap(), "");

    // 0xFF 永不合法；valid_up_to 指出首个非法字节前的合法前缀长度。
    let err = from_utf8(&[0xFF]).unwrap_err();
    assert_eq!(err.valid_up_to(), 0);
    assert_eq!(err.error_len(), Some(1));

    let err = from_utf8(b"ok\xFFtail").unwrap_err();
    assert_eq!(err.valid_up_to(), 2);
    assert_eq!(err.error_len(), Some(1));

    // 截断的多字节序列：error_len() == None（输入在字符中间结束）。
    let err = from_utf8(&[0xE2, 0x82]).unwrap_err();
    assert_eq!(err.valid_up_to(), 0);
    assert_eq!(err.error_len(), None);

    // 代理区码点（UTF-8 非法）必须报错，不得替换或截断。
    assert!(from_utf8(&[0xED, 0xA0, 0x80]).is_err());
    // 过长编码（overlong）必须报错。
    assert!(from_utf8(&[0xC0, 0xAF]).is_err());
}

#[test]
fn unicode_boundary_get_none() {
    // 字节布局：a(0..1) é(1..3) 中(3..6) 🙂(6..10)。
    assert_eq!(SAMPLE.len(), 10);
    for b in [0usize, 1, 3, 6, 10] {
        assert!(is_char_boundary(SAMPLE, b), "expected boundary at {b}");
        assert_eq!(get_range(SAMPLE, b, b), Some(""));
    }
    for b in [2usize, 4, 5, 7, 8, 9, 11, usize::MAX] {
        assert!(!is_char_boundary(SAMPLE, b), "index {b} is not a boundary");
    }

    // 非边界端点必须返回 None（不是 panic、不是替换字符）。
    assert_eq!(get_range(SAMPLE, 1, 2), None);
    assert_eq!(get_range(SAMPLE, 2, 3), None);
    assert_eq!(get_range(SAMPLE, 0, 2), None);
    assert_eq!(get_range(SAMPLE, 4, 6), None);
    assert_eq!(get_range(SAMPLE, 7, 10), None);
    assert_eq!(get_range(SAMPLE, 2, 2), None);

    // 越界 / 反向区间 → None。
    assert_eq!(get_range(SAMPLE, 0, 11), None);
    assert_eq!(get_range(SAMPLE, 11, 11), None);
    assert_eq!(get_range(SAMPLE, 3, 1), None);
    assert_eq!(get_range("", 0, 1), None);

    // 合法边界区间借用原切片。
    assert_eq!(get_range(SAMPLE, 1, 3), Some("é"));
    assert_eq!(get_range(SAMPLE, 3, 6), Some("中"));
    assert_eq!(get_range(SAMPLE, 6, 10), Some("🙂"));
    assert_eq!(get_range(SAMPLE, 0, 10), Some(SAMPLE));
}

#[test]
fn text_iterators_follow_utf8_layout() {
    let scalars: Vec<char> = chars(SAMPLE).collect();
    assert_eq!(scalars, vec!['a', 'é', '中', '🙂']);
    assert_eq!(scalars[3] as u32, 0x1F642);

    let raw: Vec<u8> = bytes(SAMPLE).collect();
    assert_eq!(raw, SAMPLE.as_bytes());
    assert_eq!(raw.len(), 10);

    let indexed: Vec<(usize, char)> = char_indices(SAMPLE).collect();
    assert_eq!(indexed, vec![(0, 'a'), (1, 'é'), (3, '中'), (6, '🙂')]);
}
