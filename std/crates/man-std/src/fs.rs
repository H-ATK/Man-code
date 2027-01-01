//! 文件/目录最小 host API（24 章 R-24.3-a；G8-1 运行时参考）。
//!
//! - 错误 `io::Error { kind, code }` 无堆；路径入口先校验（空路径/NUL → `InvalidInput`）；
//! - `read`/`write` 允许部分完成，但**禁止**短写静默当成功：`File::write` 返回实写字节数，
//!   `File::write_all` 循环短写、零进展报 `WriteZero`；
//! - `File` 关闭由 RAII（`Drop` 关闭底层句柄；安全 API 不要求手动 `close`/`free`）；
//! - `metadata` 用 symlink_metadata（`is_symlink` 真实反映链接本身；`is_dir` 对链接为 false）；
//! - `remove` 仅移除文件/符号链接（目录 → `Err`）；`read_dir` 返回迭代器（RAII 句柄）。

use std::ffi::OsStr;
use std::io::{Read as _, Write as _};

use crate::io::{self, Error};
use crate::path::Path;

/// 打开模式（24 章 R-24.3-a 最小集；语义写死）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    /// 只读；文件必须存在。
    Read,
    /// 写、创建（不存在则创建）、截断（存在则清空）。
    Write,
    /// 追加写、创建（不存在则创建）；写入位于末尾。
    Append,
    /// 读写、创建（不截断）；读写位置从文件开头开始。
    ReadWrite,
}

/// 文件元数据最小集（24 章 R-24.3-a）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metadata {
    len: u64,
    is_dir: bool,
    is_symlink: bool,
}

impl Metadata {
    /// 文件字节长度。
    #[must_use]
    pub fn len(&self) -> u64 {
        self.len
    }

    /// 长度是否为 0 字节（空文件/长度 0 的条目）。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 是否为目录（对符号链接本身为 false；见模块说明）。
    #[must_use]
    pub fn is_dir(&self) -> bool {
        self.is_dir
    }

    /// 是否本身是符号链接。
    #[must_use]
    pub fn is_symlink(&self) -> bool {
        self.is_symlink
    }
}

/// 已打开文件句柄（RAII；离开作用域关闭底层 OS 句柄）。
#[derive(Debug)]
pub struct File {
    inner: std::fs::File,
}

impl File {
    /// 读取至多 `buf.len()` 字节；返回实读字节数，`Ok(0)` 表示 EOF（短读合法；`Interrupted` 以
    /// `Err(Interrupted)` 返回，由调用方决定重试）。
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        self.inner.read(buf).map_err(|err| Error::from_std(&err))
    }

    /// 写入至多 `bytes.len()` 字节；返回实写字节数（**可短写**，调用方须循环；本方法把实际字节数
    /// 交给调用方，不把短写当全部成功）。错误（含 `Interrupted`）以 `Err` 返回。
    pub fn write(&mut self, bytes: &[u8]) -> Result<usize, Error> {
        self.inner.write(bytes).map_err(|err| Error::from_std(&err))
    }

    /// 写完全部 `bytes`：短写循环、`Interrupted` 重试、零进展 → `Err(WriteZero)`。
    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error> {
        io::write_all_loop(|chunk| self.write(chunk), bytes)
    }
}

impl io::Write for File {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error> {
        File::write_all(self, bytes)
    }
}

/// 读整个文件为字节（`Vec<u8>` 为 Rust host Vec 占位；Man 内建 Vec 由编译器提供）。
pub fn read(path: &Path) -> Result<Vec<u8>, Error> {
    path.validate()?;
    std::fs::read(path.as_std()).map_err(|err| Error::from_std(&err))
}

/// 覆盖写整个文件（不存在则创建；`std::fs::write` 内部写完全部字节，失败返回 `Err`）。
pub fn write(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    path.validate()?;
    std::fs::write(path.as_std(), bytes).map_err(|err| Error::from_std(&err))
}

/// 按 `mode` 打开文件；路径经统一校验（空/NUL → `Err(InvalidInput)`）。
pub fn open(path: &Path, mode: OpenMode) -> Result<File, Error> {
    path.validate()?;
    let mut options = std::fs::OpenOptions::new();
    match mode {
        OpenMode::Read => {
            options.read(true);
        }
        OpenMode::Write => {
            options.write(true).create(true).truncate(true);
        }
        OpenMode::Append => {
            options.append(true).create(true);
        }
        OpenMode::ReadWrite => {
            options.read(true).write(true).create(true);
        }
    }
    let inner = options
        .open(path.as_std())
        .map_err(|err| Error::from_std(&err))?;
    Ok(File { inner })
}

/// 移除文件或符号链接（目录 → `Err`；不递归删除）。
pub fn remove(path: &Path) -> Result<(), Error> {
    path.validate()?;
    std::fs::remove_file(path.as_std()).map_err(|err| Error::from_std(&err))
}

/// 读取元数据最小集（不跟随符号链接；`is_symlink` 反映链接本身）。
pub fn metadata(path: &Path) -> Result<Metadata, Error> {
    path.validate()?;
    let metadata = std::fs::symlink_metadata(path.as_std()).map_err(|err| Error::from_std(&err))?;
    Ok(Metadata {
        len: metadata.len(),
        is_dir: metadata.is_dir(),
        is_symlink: metadata.file_type().is_symlink(),
    })
}

/// 目录项（`read_dir` 迭代元素）：文件名（OS 字符串）与完整路径。
#[derive(Clone, Debug)]
pub struct DirEntry {
    name: std::ffi::OsString,
    path: Path,
}

impl DirEntry {
    /// 目录项文件名（OS 原生字符串；不隐式转 UTF-8）。
    #[must_use]
    pub fn file_name(&self) -> &OsStr {
        &self.name
    }

    /// 目录项完整路径（平台原生路径）。
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// 目录迭代器（RAII 关闭底层目录句柄）；逐项返回 `Result<DirEntry, io::Error>`。
#[derive(Debug)]
pub struct ReadDir {
    inner: std::fs::ReadDir,
}

impl Iterator for ReadDir {
    type Item = Result<DirEntry, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.inner.next()? {
            Ok(entry) => {
                let name = entry.file_name();
                let path = Path::from_os_string(entry.path().into_os_string());
                Some(Ok(DirEntry { name, path }))
            }
            Err(err) => Some(Err(Error::from_std(&err))),
        }
    }
}

/// 打开目录迭代器（路径经统一校验；条目顺序由 OS 决定，不保证排序）。
pub fn read_dir(path: &Path) -> Result<ReadDir, Error> {
    path.validate()?;
    let inner = std::fs::read_dir(path.as_std()).map_err(|err| Error::from_std(&err))?;
    Ok(ReadDir { inner })
}
