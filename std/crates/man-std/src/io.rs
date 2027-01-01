//! I/O 错误与 `Write` 契约（24 章 R-24.3-e、§6.2；G8-1 基础 / G8-2 stdio 前置）。
//!
//! - `io::Error { kind: ErrorKind, code: u32 }`：无堆、可比较；`code` 为 OS 原始错误码
//!   （本层自行校验产生的错误 `code == 0`）。
//! - `io::Write::write_all`：短写继续循环；`Ok(0)` 无进展 → `Err(WriteZero)`；`Interrupted` 重试；
//!   其他错误返回 `Err`——**禁止**短写静默当成功。
//! - 本模块**不**提供 `stdout`/`stderr`（属 G8-2）。`print`/`kprint` 是编译器平台门面（不建中间
//!   `String`、失败 abort/panic），`io::stdout`/`stderr` 是显式句柄（写失败返回 `Err`）；
//!   内核无 `stdout`，只有 `kprint`/UART sink（24 章 R-24.3-e）。

use core::fmt;

/// I/O 错误类别（无堆；稳定子集，未知 OS 错误落 `Other` 并保留原始 `code`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// 路径/资源不存在。
    NotFound,
    /// 权限不足。
    PermissionDenied,
    /// 目标已存在。
    AlreadyExists,
    /// 入参非法（空路径、NUL、非法名称等）。
    InvalidInput,
    /// 数据非法（含读取到的数据不符合预期格式）。
    InvalidData,
    /// 操作超时。
    TimedOut,
    /// 被信号/中断打断（调用方/上层可重试）。
    Interrupted,
    /// 意外到达输入末尾。
    UnexpectedEof,
    /// 写入零进展（短写循环的安全失败）。
    WriteZero,
    /// 当前平台/目标不支持该操作。
    Unsupported,
    /// 内存/资源不足（OS 报告）。
    OutOfMemory,
    /// 其他 OS 错误（用 `code()` 区分；不丢失原始错误码）。
    Other,
}

/// `io::Error = { kind, code }`：无堆字符串、可比较。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    code: u32,
}

impl Error {
    pub(crate) const fn new(kind: ErrorKind, code: u32) -> Error {
        Error { kind, code }
    }

    pub(crate) fn from_std(err: &std::io::Error) -> Error {
        let kind = match err.kind() {
            std::io::ErrorKind::NotFound => ErrorKind::NotFound,
            std::io::ErrorKind::PermissionDenied => ErrorKind::PermissionDenied,
            std::io::ErrorKind::AlreadyExists => ErrorKind::AlreadyExists,
            std::io::ErrorKind::InvalidInput => ErrorKind::InvalidInput,
            std::io::ErrorKind::InvalidData => ErrorKind::InvalidData,
            std::io::ErrorKind::TimedOut => ErrorKind::TimedOut,
            std::io::ErrorKind::Interrupted => ErrorKind::Interrupted,
            std::io::ErrorKind::UnexpectedEof => ErrorKind::UnexpectedEof,
            std::io::ErrorKind::WriteZero => ErrorKind::WriteZero,
            std::io::ErrorKind::Unsupported => ErrorKind::Unsupported,
            std::io::ErrorKind::OutOfMemory => ErrorKind::OutOfMemory,
            _ => ErrorKind::Other,
        };
        Error {
            kind,
            code: err.raw_os_error().map(|c| c as u32).unwrap_or(0),
        }
    }

    /// 错误类别。
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// OS 原始错误码；本层自行校验产生的错误（如空路径/NUL）为 `0`。
    #[must_use]
    pub fn code(&self) -> u32 {
        self.code
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "io error ({:?}, code {})", self.kind, self.code)
    }
}

impl std::error::Error for Error {}

/// 可写端（24 章 R-24.3-e）：`write_all` 必须处理短写与 `Interrupted` 重试，零进展报 `WriteZero`。
pub trait Write {
    /// 写完全部字节；失败返回 `Err`，不得把短写当成功。
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error>;
}

/// 短写循环实现：短写继续、`Interrupted` 重试、`Ok(0)` → `WriteZero`、非法的“写超量” → `InvalidData`。
pub(crate) fn write_all_loop<F>(mut write: F, mut bytes: &[u8]) -> Result<(), Error>
where
    F: FnMut(&[u8]) -> Result<usize, Error>,
{
    while !bytes.is_empty() {
        match write(bytes) {
            Ok(0) => return Err(Error::new(ErrorKind::WriteZero, 0)),
            Ok(n) if n > bytes.len() => return Err(Error::new(ErrorKind::InvalidData, 0)),
            Ok(n) => bytes = &bytes[n..],
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_all_loops_on_short_writes_and_retries_interrupted() {
        let data = b"abcdefghij";
        let mut sink: Vec<u8> = Vec::new();
        let mut calls = 0usize;
        let mut interrupted = false;
        let result = write_all_loop(
            |chunk| {
                calls += 1;
                if !interrupted {
                    interrupted = true;
                    return Err(Error::new(ErrorKind::Interrupted, 4));
                }
                let n = chunk.len().min(3);
                sink.extend_from_slice(&chunk[..n]);
                Ok(n)
            },
            data,
        );
        result.unwrap();
        assert_eq!(sink, data);
        assert!(calls > 3, "must loop on short writes and retry Interrupted");
    }

    #[test]
    fn write_all_rejects_zero_progress() {
        let mut first = true;
        let mut written: Vec<u8> = Vec::new();
        let err = write_all_loop(
            |chunk| {
                if first {
                    first = false;
                    let n = chunk.len().min(2);
                    written.extend_from_slice(&chunk[..n]);
                    Ok(n)
                } else {
                    Ok(0)
                }
            },
            b"abcd",
        )
        .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::WriteZero);
        assert_eq!(
            written, b"ab",
            "zero progress after a partial write is an error, not success"
        );
    }

    #[test]
    fn write_all_propagates_non_interrupted_errors() {
        let err = write_all_loop(|_| Err(Error::new(ErrorKind::PermissionDenied, 5)), b"abc")
            .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::PermissionDenied);
        assert_eq!(err.code(), 5);
    }
}
