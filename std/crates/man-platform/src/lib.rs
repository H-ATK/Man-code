//! `man-platform`：`PlatformSpec` 能力声明与 `E-PLATFORM-*` 计划码的独立运行时参考（GL-08 / G8-5 前置；
//! 24 章 §4.7、§5.2）。
//!
//! 边界：**不是**编译器目标解析/诊断实现——`codes::ALL`、target JSON/`--target` 解析、`use std` 编译期拒绝、
//! `E-PLATFORM-*` 发射均未接入（属 compiler core / G8-5）；本 crate 只把 §4.7 的布尔能力投影、§5.2 的
//! 能力矩阵和计划码字符串落成可独立测试的纯数据/门逻辑，供后续 compiler 接入与对照。
//!
//! 本 crate 无依赖、无 OS、无分配（`no_std` + `forbid(unsafe_code)`）；错误类型零堆。
//! `PlatformSpec` 的来源在目标侧：源码不得声明/覆盖（`reject_source_override` 恒冲突），target 包只能更窄
//! （`apply_target_narrowing` 只允许子集）。这些是运行时规则参考，编译器侧强制仍待实现。

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core::fmt;

/// 平台能力（24 章 §4.7-a 最小集）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Capability {
    /// `use std` / std 层（要求 `has_os`；假 → `E-PLATFORM-STD-UNAVAILABLE`）。
    Std,
    /// 线程创建（`thread::spawn`；假 → `E-PLATFORM-NO-THREADS`）。
    Threads,
    /// 文件系统（`fs::*`；假 → `E-PLATFORM-NO-FS`）。
    Fs,
    /// 分配器（分配 API；假 → `E-PLATFORM-NO-ALLOC`）。
    Alloc,
    /// 标准输出/错误（`io::stdout`/`stderr`；假 → `E-PLATFORM-NO-STDIO`）。
    Stdio,
    /// 单调时钟/睡眠（`Instant`/`sleep`；假 → `E-PLATFORM-NO-TIME`）。
    Time,
}

impl Capability {
    /// 能力名（诊断/测试用；不是诊断码）。
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Capability::Std => "std",
            Capability::Threads => "threads",
            Capability::Fs => "fs",
            Capability::Alloc => "alloc",
            Capability::Stdio => "stdio",
            Capability::Time => "time",
        }
    }
}

/// `E-PLATFORM-*` 计划码（24 章 §4.7-d；**尚未进 compiler `codes::ALL`**，仅为运行时参考字符串）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlatformError {
    /// `has_os=false` 时使用 `std`（`E-PLATFORM-STD-UNAVAILABLE`）。
    StdUnavailable,
    /// 目标无 `has_threads` 时使用线程 API（`E-PLATFORM-NO-THREADS`）。
    NoThreads,
    /// 目标无 `has_fs` 时使用 `fs::*`（`E-PLATFORM-NO-FS`）。
    NoFs,
    /// 目标无可用分配器（`E-PLATFORM-NO-ALLOC`）。
    NoAlloc,
    /// 目标无 `has_stdio` 时使用 `stdout`/`stderr`（`E-PLATFORM-NO-STDIO`）。
    NoStdio,
    /// 目标无 `has_time` 时使用 `Instant`/`sleep`（`E-PLATFORM-NO-TIME`）。
    NoTime,
    /// freestanding 有分配点但未注入分配器（`E-PLATFORM-ALLOC-NOT-INJECTED`）。
    AllocNotInjected,
    /// 源码声明/覆盖与目标能力来源冲突（`E-PLATFORM-SPEC-CONFLICT`）。
    SpecConflict,
    /// 分层依赖倒置（`E-PLATFORM-DEP-DIRECTION`；包依赖检查属 compiler/包管理层，本 crate 仅给码）。
    DepDirection,
}

impl PlatformError {
    /// 计划诊断码字符串（24 章 §4.7-d；**未进 `codes::ALL`**，仅供对照/测试）。
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            PlatformError::StdUnavailable => "E-PLATFORM-STD-UNAVAILABLE",
            PlatformError::NoThreads => "E-PLATFORM-NO-THREADS",
            PlatformError::NoFs => "E-PLATFORM-NO-FS",
            PlatformError::NoAlloc => "E-PLATFORM-NO-ALLOC",
            PlatformError::NoStdio => "E-PLATFORM-NO-STDIO",
            PlatformError::NoTime => "E-PLATFORM-NO-TIME",
            PlatformError::AllocNotInjected => "E-PLATFORM-ALLOC-NOT-INJECTED",
            PlatformError::SpecConflict => "E-PLATFORM-SPEC-CONFLICT",
            PlatformError::DepDirection => "E-PLATFORM-DEP-DIRECTION",
        }
    }
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// 目标能力 profile（§5.2 矩阵的运行时参考；真实 triple/`TargetSpec` 解析属 compiler 12/14 章）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Profile {
    /// host：Windows x64 / Linux x64（§5.2 第一行；全部能力为真）。
    HostX64,
    /// freestanding 族（x86_64/aarch64/riscv64；无 OS/线程/fs/stdio/time；分配器仅注入后为真）。
    Freestanding,
    /// UEFI（无 OS/线程；fs/alloc/stdio/time 为真（目标）；v1 不允许 `use std`）。
    Uefi,
    /// wasm32（无 OS/线程/fs/stdio/time；分配器仅注入后为真）。
    Wasm32,
    /// thumbv8m（无 OS/线程/fs/stdio/time；分配器仅注入后为真）。
    ThumbV8m,
}

impl Profile {
    /// profile 标识（运行时参考；不是 CLI `--target` 语法）。
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Profile::HostX64 => "host-x64",
            Profile::Freestanding => "freestanding",
            Profile::Uefi => "uefi",
            Profile::Wasm32 => "wasm32",
            Profile::ThumbV8m => "thumbv8m",
        }
    }

    /// 该 profile 的目标能力投影（§5.2 默认列；freestanding 注入分配器后调用 `with_alloc_injected`）。
    #[must_use]
    pub const fn platform_spec(self) -> PlatformSpec {
        PlatformSpec::from_profile(self)
    }
}

/// `PlatformSpec`：目标能力的布尔投影（24 章 §4.7-a；由构建目标决定，源码不得声明/覆盖）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformSpec {
    /// 有进程/文件/时间等 OS 抽象；为假时 `use std` → `E-PLATFORM-STD-UNAVAILABLE`。
    pub has_os: bool,
    /// 可创建线程；为假时 `thread::spawn` → `E-PLATFORM-NO-THREADS`。
    pub has_threads: bool,
    /// 有文件系统；为假时 `fs::*` → `E-PLATFORM-NO-FS`。
    pub has_fs: bool,
    /// 有可用分配器（host 默认真；freestanding 注入后真）；为假时分配 API → `E-PLATFORM-NO-ALLOC`。
    pub has_alloc: bool,
    /// 有标准输出/错误；为假时 `stdout`/`stderr` → `E-PLATFORM-NO-STDIO`。
    pub has_stdio: bool,
    /// 有单调时钟/睡眠；为假时 `Instant`/`sleep` → `E-PLATFORM-NO-TIME`。
    pub has_time: bool,
}

impl PlatformSpec {
    /// host：Windows x64 / Linux x64（全部能力为真）。
    pub const HOST: PlatformSpec = PlatformSpec::new(true, true, true, true, true, true);

    /// freestanding 默认（全部为假；分配器需显式注入，见 `with_alloc_injected`）。
    pub const FREESTANDING: PlatformSpec =
        PlatformSpec::new(false, false, false, false, false, false);

    /// UEFI（无 OS/线程；fs/alloc/stdio/time 按 §5.2 目标为真；v1 `use std` 仍不可用）。
    pub const UEFI: PlatformSpec = PlatformSpec::new(false, false, true, true, true, true);

    /// wasm32（全部为假；分配器仅注入后为真；v1 `use std` 不可用）。
    pub const WASM32: PlatformSpec = PlatformSpec::new(false, false, false, false, false, false);

    /// thumbv8m（全部为假；分配器仅注入后为真；v1 `use std` 不可用）。
    pub const THUMB_V8M: PlatformSpec = PlatformSpec::new(false, false, false, false, false, false);

    /// 显式构造能力投影（供目标表/测试使用；源码不得用它声明能力）。
    #[must_use]
    pub const fn new(
        has_os: bool,
        has_threads: bool,
        has_fs: bool,
        has_alloc: bool,
        has_stdio: bool,
        has_time: bool,
    ) -> PlatformSpec {
        PlatformSpec {
            has_os,
            has_threads,
            has_fs,
            has_alloc,
            has_stdio,
            has_time,
        }
    }

    /// 由目标 profile 得到能力投影（§5.2；freestanding 注入后另调 `with_alloc_injected`）。
    #[must_use]
    pub const fn from_profile(profile: Profile) -> PlatformSpec {
        match profile {
            Profile::HostX64 => PlatformSpec::HOST,
            Profile::Freestanding => PlatformSpec::FREESTANDING,
            Profile::Uefi => PlatformSpec::UEFI,
            Profile::Wasm32 => PlatformSpec::WASM32,
            Profile::ThumbV8m => PlatformSpec::THUMB_V8M,
        }
    }

    /// 注入分配器后置 `has_alloc = true`（freestanding/wasm/thumb 的“仅注入后为真”）。
    #[must_use]
    pub const fn with_alloc_injected(mut self) -> PlatformSpec {
        self.has_alloc = true;
        self
    }

    /// 该能力是否允许；不允许时返回对应 `E-PLATFORM-*` 计划码（`Std` 只要求 `has_os`）。
    pub const fn allows(self, capability: Capability) -> Result<(), PlatformError> {
        match capability {
            Capability::Std => {
                if self.has_os {
                    Ok(())
                } else {
                    Err(PlatformError::StdUnavailable)
                }
            }
            Capability::Threads => {
                if self.has_threads {
                    Ok(())
                } else {
                    Err(PlatformError::NoThreads)
                }
            }
            Capability::Fs => {
                if self.has_fs {
                    Ok(())
                } else {
                    Err(PlatformError::NoFs)
                }
            }
            Capability::Alloc => {
                if self.has_alloc {
                    Ok(())
                } else {
                    Err(PlatformError::NoAlloc)
                }
            }
            Capability::Stdio => {
                if self.has_stdio {
                    Ok(())
                } else {
                    Err(PlatformError::NoStdio)
                }
            }
            Capability::Time => {
                if self.has_time {
                    Ok(())
                } else {
                    Err(PlatformError::NoTime)
                }
            }
        }
    }

    /// 使用前的分配能力门：有分配点且是 freestanding 族（`!has_os`）未注入 → `AllocNotInjected`；
    /// 否则按 `allows(Alloc)`（`E-PLATFORM-NO-ALLOC`）；无分配点则通过。
    pub const fn require_allocation(
        self,
        has_allocation_points: bool,
    ) -> Result<(), PlatformError> {
        if !has_allocation_points {
            return Ok(());
        }
        if !self.has_alloc && !self.has_os {
            return Err(PlatformError::AllocNotInjected);
        }
        self.allows(Capability::Alloc)
    }

    /// target 包只能提供**更窄**声明（R-24.7-b）：请求能力必须是目标能力的子集，否则 `SpecConflict`。
    pub const fn apply_target_narrowing(
        self,
        requested: PlatformSpec,
    ) -> Result<PlatformSpec, PlatformError> {
        if (requested.has_os && !self.has_os)
            || (requested.has_threads && !self.has_threads)
            || (requested.has_fs && !self.has_fs)
            || (requested.has_alloc && !self.has_alloc)
            || (requested.has_stdio && !self.has_stdio)
            || (requested.has_time && !self.has_time)
        {
            Err(PlatformError::SpecConflict)
        } else {
            Ok(requested)
        }
    }

    /// 源码不得声明/覆盖 `PlatformSpec`（R-24.7-b）：任何源码声明都按 `SpecConflict` 拒绝。
    pub const fn reject_source_override(&self) -> Result<(), PlatformError> {
        Err(PlatformError::SpecConflict)
    }
}
