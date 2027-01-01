//! 进程参数/退出最小 API（24 章 R-24.3-b；G8-1 运行时参考）。
//!
//! - `args()` 返回 OS 字符串迭代器；目标形态“借用启动块、不隐式分配”，本 shim 用 Rust `std` 的
//!   `args_os`（每项 owned `OsString`；只做 OS 边界物化、不转 UTF-8、不加额外 String）；
//! - `exit(code: u8) -> !`：0–255（`u8` 在类型层排除越界）；不返回、不保证 `Drop`（11 章）。

use std::ffi::OsString;

/// 进程参数迭代器（元素为 OS 原生字符串；非 Unicode 参数不丢失/不替换）。
pub struct Args {
    inner: std::env::ArgsOs,
}

impl Iterator for Args {
    type Item = OsString;

    fn next(&mut self) -> Option<OsString> {
        self.inner.next()
    }
}

/// 进程参数（首个元素为程序名；元素为 OS 字符串）。
#[must_use]
pub fn args() -> Args {
    Args {
        inner: std::env::args_os(),
    }
}

/// 以 `code` 退出进程：0–255；不返回、不保证析构（`Drop`）运行。
pub fn exit(code: u8) -> ! {
    std::process::exit(i32::from(code))
}
