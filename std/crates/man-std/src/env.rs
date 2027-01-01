//! 进程环境变量最小 API（24 章 R-24.3-b；G8-1 运行时参考）。
//!
//! - env 字符串是 OS 字符串；`var`/`vars` 显式转 UTF-8，非 Unicode → `NotUnicode`（不替换/不截断）；
//!   错误类型 `env::Error` 无堆、可比较；
//! - 名称/值有定义校验：空名、名含 `=`、名或值含 NUL → `InvalidName`（不 panic、不传坏串进 OS）；
//! - `set_var` 是进程全局副作用：目标形态只允许**单线程启动期**调用（23 章线程模型）；本 shim
//!   不做线程同步保证（Rust 2024 起 `std::env::set_var` 为 unsafe），调用方须保证启动期单线程；
//! - 与目标形态的偏差：`var` 返回 owned `String`、`vars` 逐项 owned 字符串（目标“借用启动块、
//!   不隐式分配”）；这是 Rust host 适配的显式分配，后续 Man 运行时改为借用启动块。

use std::ffi::OsString;
use std::fmt;

use crate::text::String;

/// 环境变量错误（无堆、可比较）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// 变量不存在。
    NotPresent,
    /// 变量名或值不是合法 Unicode（不能作为 UTF-8 文本表示）。
    NotUnicode,
    /// 名称非法（空名、含 `=`、含 NUL）或值含 NUL。
    InvalidName,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotPresent => f.write_str("environment variable not present"),
            Error::NotUnicode => f.write_str("environment variable is not valid unicode"),
            Error::InvalidName => f.write_str("invalid environment variable name or value"),
        }
    }
}

impl std::error::Error for Error {}

fn validate_name(name: &str) -> Result<(), Error> {
    if name.is_empty() || name.contains('=') || name.contains('\0') {
        return Err(Error::InvalidName);
    }
    Ok(())
}

fn validate_value(value: &str) -> Result<(), Error> {
    if value.contains('\0') {
        return Err(Error::InvalidName);
    }
    Ok(())
}

fn into_man_string(value: OsString) -> Result<String, Error> {
    let rust = value.into_string().map_err(|_| Error::NotUnicode)?;
    String::from_utf8(rust.into_bytes()).map_err(|_| Error::NotUnicode)
}

/// 读取环境变量为 UTF-8 字符串；缺失 → `NotPresent`，非 Unicode → `NotUnicode`，非法名 → `InvalidName`。
pub fn var(name: &str) -> Result<String, Error> {
    validate_name(name)?;
    match std::env::var_os(name) {
        None => Err(Error::NotPresent),
        Some(value) => into_man_string(value),
    }
}

/// 枚举环境变量（owned 字符串；逐项转换失败 → `Err(NotUnicode)`，不 panic）。
///
/// 目标形态“借用启动块、不隐式分配”尚未达成；本 shim 由 Rust `std` 提供 OS 快照并按需 owned 物化。
#[must_use]
pub fn vars() -> Vars {
    Vars {
        inner: std::env::vars_os(),
    }
}

/// 环境变量迭代器（`(名, 值)`，均为 UTF-8 `String`；非 Unicode 项以 `Err(NotUnicode)` 返回）。
pub struct Vars {
    inner: std::env::VarsOs,
}

impl Iterator for Vars {
    type Item = Result<(String, String), Error>;

    fn next(&mut self) -> Option<Self::Item> {
        let (name, value) = self.inner.next()?;
        Some(match (into_man_string(name), into_man_string(value)) {
            (Ok(name), Ok(value)) => Ok((name, value)),
            _ => Err(Error::NotUnicode),
        })
    }
}

/// 设置/覆盖环境变量（进程全局副作用；仅允许**单线程启动期**调用；见模块说明）。
///
/// 空名、名含 `=`、名或值含 NUL → `Err(InvalidName)`（在任何 OS 调用之前拒绝，避免 panic）。
pub fn set_var(name: &str, value: &str) -> Result<(), Error> {
    validate_name(name)?;
    validate_value(value)?;
    std::env::set_var(name, value);
    Ok(())
}
