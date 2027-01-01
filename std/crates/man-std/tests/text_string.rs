//! G8-1 文本/owned `String` 定向测试（`String::from_utf8` / `push_char`）。

use man_std::text::{get_range, is_char_boundary, String};

#[test]
fn from_utf8_invalid_is_err() {
    let ok = String::from_utf8("aé中🙂".as_bytes().to_vec()).unwrap();
    assert_eq!(ok.as_str(), "aé中🙂");
    assert_eq!(ok.len(), 10);
    assert_eq!(String::from_utf8(Vec::new()).unwrap().as_str(), "");

    // 非法字节：显式 Err(Utf8Error)，不替换/不截断。
    let err = String::from_utf8(vec![b'f', 0xFF]).unwrap_err();
    assert_eq!(err.valid_up_to(), 1);
    assert_eq!(err.error_len(), Some(1));
    let err = String::from_utf8(vec![0xE2, 0x82]).unwrap_err();
    assert_eq!(err.valid_up_to(), 0);
    assert_eq!(err.error_len(), None);
    assert!(String::from_utf8(vec![0xED, 0xA0, 0x80]).is_err());
}

#[test]
fn string_push_char_utf8_and_growth() {
    let mut s = String::new();
    assert!(s.is_empty());
    assert_eq!(s.len(), 0);
    for c in ['a', 'é', '中', '🙂'] {
        s.push_char(c).unwrap();
    }
    assert_eq!(s.as_str(), "aé中🙂");
    assert_eq!(s.len(), 10);
    assert_eq!(s.as_bytes(), "aé中🙂".as_bytes());
    assert!(!s.is_empty());
    assert!(s.capacity() >= s.len());
    for _ in 0..1000 {
        s.push_char('x').unwrap();
    }
    assert_eq!(s.len(), 1010);
    assert!(man_std::text::from_utf8(s.as_bytes()).is_ok());
    assert!(s.as_str().starts_with("aé中🙂"));
    assert!(s.as_str().ends_with("xxxx"));
    assert_eq!(s.as_str().chars().count(), 1004);

    // core 文本原语经 man-std::text 重导出可用。
    assert!(is_char_boundary("é", 0));
    assert!(!is_char_boundary("é", 1));
    assert_eq!(get_range("é", 0, 1), None);
    assert_eq!(get_range("é", 0, 2), Some("é"));
}
