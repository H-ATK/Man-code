//! G8-1 `Path` 契约测试：显式 UTF-8 转换、非 Unicode 不替换/不截断。

use man_std::path::{OsString, Path};

#[test]
fn path_to_str_is_explicit_for_non_unicode() {
    let ok = Path::new("子目录/ok.txt").unwrap();
    assert_eq!(ok.to_str().unwrap(), "子目录/ok.txt");
    assert_eq!(ok.as_os_str().to_string_lossy(), "子目录/ok.txt");
    assert!(Path::new("").is_err());
    assert!(Path::new("a\0b").is_err());
    let from_os = Path::from_os_string(OsString::from("from-os"));
    assert_eq!(from_os.to_str().unwrap(), "from-os");

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        // 非 UTF-8 字节路径：合法 OS 字符串，但 to_str 必须显式 Err（不替换）。
        let bad = Path::from_os_string(OsString::from_vec(vec![b'f', 0x80]));
        let err = bad.to_str().unwrap_err();
        assert_eq!(err.valid_up_to(), 1);
        assert_eq!(err.error_len(), Some(1));
        assert!(err.to_string().contains("invalid UTF-8"));
        assert!(!bad.as_os_str().is_empty());
    }

    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        // 未配对 UTF-16 代理：非 Unicode OS 字符串；无字节偏移，返回哨兵错误。
        let bad = Path::from_os_string(OsString::from_wide(&[0x66, 0xD800]));
        let err = bad.to_str().unwrap_err();
        assert_eq!(err.valid_up_to(), 0);
        assert_eq!(err.error_len(), None);
        assert!(!bad.as_os_str().is_empty());
    }
}
