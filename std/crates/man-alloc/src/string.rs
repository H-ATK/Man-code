//! owned UTF-8 `String` 的 alloc 层参照实现（G8-1：`from_utf8` / `push_char` 最小面）。
//!
//! 说明：
//! - Man 的 `String` 目前是编译器内建（`crates/l-codegen-llvm` 的 `malloc/free` helper）；本类型是
//!   alloc 层独立运行时参照，**未接入编译器**，不替换内建；
//! - 底层使用 Rust `alloc::string::String`（`no_std` + `alloc` crate；最终二进制需要全局分配器：
//!   host 下由 Rust `std` 提供；freestanding 的分配器注入待 `#[global_allocator]`/注入实现）；
//! - 错误类型无堆：`from_utf8` 非法 UTF-8 → `Err(Utf8Error)`（不替换/不截断）；`push_char`
//!   分配失败 → `Err(AllocError::OutOfMemory)`（不 panic、不静默丢字符，原内容不变）；
//!   其他默认安全 API 的不可恢复 OOM 策略仍是 panic/abort（本切片未提供其他 String 构造）。

use alloc::string::String as StdString;
use alloc::vec::Vec;

use man_core::text::Utf8Error;

use crate::allocator::AllocError;

/// owned UTF-8 字符串（最小面：`new`/`from_utf8`/`push_char`/只读访问）。
///
/// 类型不变量：内容始终是合法 UTF-8（由 `from_utf8` 校验与 `push_char` 追加单个标量值维护）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct String {
    inner: StdString,
}

impl String {
    /// 空字符串（不分配）。
    #[must_use]
    pub const fn new() -> String {
        String {
            inner: StdString::new(),
        }
    }

    /// 显式校验 `bytes` 为 UTF-8 并转成 owned 字符串；非法返回 `Utf8Error`（不替换、不截断）。
    ///
    /// `Vec<u8>` 在本 shim 中是 Rust host `Vec`（Man 内建 `Vec` 仍由编译器提供）；校验成功后
    /// 复用同一缓冲区，不额外分配/复制。
    pub fn from_utf8(bytes: Vec<u8>) -> Result<String, Utf8Error> {
        StdString::from_utf8(bytes)
            .map(|inner| String { inner })
            .map_err(|err| Utf8Error::from(err.utf8_error()))
    }

    /// 追加一个 Unicode 标量值。
    ///
    /// 分配失败返回 `Err(AllocError::OutOfMemory)`；失败时字符串长度与内容保持不变（不 panic、
    /// 不静默丢字符）。分配成功时内容保持合法 UTF-8。
    pub fn push_char(&mut self, c: char) -> Result<(), AllocError> {
        let mut buf = [0u8; 4];
        let encoded = c.encode_utf8(&mut buf);
        self.inner
            .try_reserve(encoded.len())
            .map_err(|_| AllocError::OutOfMemory)?;
        self.inner.push_str(encoded);
        Ok(())
    }

    /// 以 `&str` 借用内容。
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.inner
    }

    /// 以 UTF-8 字节借用内容。
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.inner.as_bytes()
    }

    /// 当前 UTF-8 字节长度（不是字符数）。
    #[must_use]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// 是否为空字符串。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// 当前已分配容量（字节；仅供测试/诊断与增长验证）。
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }
}
