//! `Path`/`OsStr`：平台原生路径与 OS 字符串（24 章 §4.6-e；G8-1）。
//!
//! Windows 路径底层是 UTF-16、Linux 是字节串；`Path` 是不透明所有权类型，不隐式转 UTF-8、
//! 不替换/截断非法编码。`to_str()` 显式转换，失败返回 `Utf8Error`（`Result` 可处理）。
//! 安全 API 在进入 OS 前统一校验路径：空路径 / NUL → `Err(InvalidInput)`，不 UB。

pub use std::ffi::{OsStr, OsString};

use crate::io::{Error, ErrorKind};
use crate::text::Utf8Error;

/// 平台原生路径（不透明所有权类型；不隐式 UTF-8、不替换/截断非法编码）。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Path {
    inner: std::path::PathBuf,
}

impl Path {
    /// 从 UTF-8 `&str` 构造；空串 / 含 NUL → `Err(InvalidInput)`。
    pub fn new(text: &str) -> Result<Path, Error> {
        if text.is_empty() || text.contains('\0') {
            return Err(Error::new(ErrorKind::InvalidInput, 0));
        }
        Ok(Path {
            inner: std::path::PathBuf::from(text),
        })
    }

    /// 从 OS 原生字符串构造（可为非 UTF-8 / 未配对 UTF-16 代理，不替换/不截断）。
    ///
    /// 构造不做合法性校验；`fs::*`/`open` 入口统一校验并返回 `Err(InvalidInput)`。
    pub fn from_os_string(os: OsString) -> Path {
        Path {
            inner: std::path::PathBuf::from(os),
        }
    }

    /// 借用 OS 原生字符串。
    #[must_use]
    pub fn as_os_str(&self) -> &OsStr {
        self.inner.as_os_str()
    }

    /// 显式转 UTF-8；非法编码 → `Err(Utf8Error)`（不替换、不截断）。
    ///
    /// Unix 保留字节级 `valid_up_to`/`error_len`；Windows 非 Unicode（未配对 UTF-16 代理）失败
    /// 没有字节偏移，返回 `Utf8Error::os_string_not_unicode()` 哨兵。
    pub fn to_str(&self) -> Result<&str, Utf8Error> {
        match self.inner.to_str() {
            Some(s) => Ok(s),
            None => Err(self.utf8_error()),
        }
    }

    #[cfg(unix)]
    fn utf8_error(&self) -> Utf8Error {
        use std::os::unix::ffi::OsStrExt;
        match man_core::text::from_utf8(self.inner.as_os_str().as_bytes()) {
            Ok(_) => Utf8Error::os_string_not_unicode(),
            Err(err) => err,
        }
    }

    #[cfg(not(unix))]
    fn utf8_error(&self) -> Utf8Error {
        Utf8Error::os_string_not_unicode()
    }

    pub(crate) fn as_std(&self) -> &std::path::Path {
        &self.inner
    }

    pub(crate) fn validate(&self) -> Result<(), Error> {
        validate_path(self)
    }
}

/// 路径入口校验：空路径或含 NUL → `Err(InvalidInput)`（24 章 C-24-4）。
pub(crate) fn validate_path(path: &Path) -> Result<(), Error> {
    if path.inner.as_os_str().is_empty() || contains_nul(path.inner.as_os_str()) {
        return Err(Error::new(ErrorKind::InvalidInput, 0));
    }
    Ok(())
}

#[cfg(unix)]
fn contains_nul(os: &OsStr) -> bool {
    use std::os::unix::ffi::OsStrExt;
    os.as_bytes().contains(&0)
}

#[cfg(windows)]
fn contains_nul(os: &OsStr) -> bool {
    use std::os::windows::ffi::OsStrExt;
    os.encode_wide().any(|unit| unit == 0)
}

#[cfg(not(any(unix, windows)))]
fn contains_nul(os: &OsStr) -> bool {
    os.to_str().is_some_and(|s| s.contains('\0'))
}
