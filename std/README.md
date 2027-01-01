# `std/` — Man host std 独立运行时基础（GL-08 并行车道）

> 状态：**仅 G8-0 独立基础分片 1 已落**（新文件、独立 Cargo 工作区）；**不是**已实现 host std，
> **未接入 `lanc`**，Man 源码当前**不能** `use std`；GL-08 / GAP-17 / GAP-20 **不因此关闭**。
> 规范：`设计文档/24-平台契约与host std.md` §4.1/§4.2/§4.6/§5.3；计划：`docs/l9.5/gl-08-platform-contract-plan.md`。
> 实施记录与验证：`docs/l9.5/gl-08-host-std-slice1-2027-01-01.md`。

## 1. 这是什么 / 不是什么

**是**：一套可独立离线构建、独立测试的 Rust 参考运行时基础，把 24 章 G8-0 的契约先落成代码：
`Layout`（size 向上取整到 align、非法对齐/溢出报错）、`Allocator` 原语（全部可失败）、
`Region` 固定内存 bump 分配器、`AllocError`、显式可恢复 `try_*`、写死的默认 OOM 策略、
确定性失败注入器，以及 `core` 层 Unicode 文本原语（chars/bytes/char_indices/边界/get/from_utf8）。
它是后续把 `core`/`alloc`/`std` 接进编译器和 host std 的**独立地基**。

**不是**：
- 不是 Man 编译器可见的 `core`/`alloc`/`std` 模块；`use std`、`std::fs`、`lanc env --json` 的
  `std` 路径、`PlatformSpec`/`E-PLATFORM-*`、`#[global_allocator]`、freestanding 分配器注入均未实现；
- 不是 `String`/`Vec`/`Box` 的替代实现（它们仍是编译器内建；`try_*` 接入内建 helper 属 compiler core）；
- 不是 GL-08/Gate-L 的关闭证据；本工作区未改根 `Cargo.toml`/`Cargo.lock`，也未被根工作区/CI 纳入。

## 2. 分层与依赖方向（C-24-1）

```text
man-std（host：仅 std::alloc::System 宿主适配 + 重导出）
   └─ man-alloc（no_std：Layout / Allocator / Region / AllocError / OOM / 注入）
        └─ man-core（no_std + forbid(unsafe_code)：只有 Unicode 文本原语；无 OS/无 I/O/无分配）
```

三个 crate 无外部依赖（无 crates.io 拉取、可离线构建）。`man-core`/`man-alloc` 带
`#![cfg_attr(not(test), no_std)]`；`tests/layering.rs` 自检依赖方向、`no_std` 与重导出。

## 3. OOM 策略（写死；24 章 §4.2-c/§5.3）

| 路径 | 契约 | 本工作区落点 |
|---|---|---|
| 默认不可恢复（未来 `Box::new`/`Vec::push`/`String::push_str` 等） | 分配失败 → **panic**；Man `panic=abort` 下即 abort；绝不返回 null/空串/部分写 | `man_alloc::{alloc_or_oom, alloc_zeroed_or_oom, realloc_or_oom}`；`DEFAULT_OOM_POLICY = OomPolicy::Panic`；`oom()` 永不返回 |
| 显式可恢复 `try_*` | 返回 `Err(AllocError::OutOfMemory)`，不 abort | `man_alloc::{try_alloc, try_alloc_zeroed, try_realloc}` |
| 编译期禁止（`#[no_alloc]`） | 调用链内出现分配 = 编译错误 | 属编译器；本工作区不涉及（既有 `no_alloc` 测试未动） |

不存在“默认路径返回 Err/null”或“`try_*` abort”的第二种模式；策略不是运行时可配置项。
Rust 宿主测试中 panic 可被测试框架捕获；接进 Man 后 `panic=abort` 把它变成有定义 abort——两者都是
有定义失败，不改变策略。`Region::try_alloc` 只有可失败版，空间不足 → `Err(OutOfMemory)`。

## 4. 已完成 / 未完成（G8-0 口径）

| 计划交付/测试 | 状态 | 本工作区证据 |
|---|---|---|
| `core`/`alloc`/`std` crate 骨架与向下依赖 | 🟡 独立 Rust 工作区已落（未接入编译器/根工作区） | `crates/man-{core,alloc,std}`；`layer_dependency_direction_is_downward` |
| `Layout`/`Allocator`/`try_*`/`AllocError`/`Region` | ✅ 运行时层已落 | `layout_rounds_size_up_to_align_and_rejects_invalid`、`try_alloc_returns_err_not_null`、`freestanding_region_try_alloc_budget` 等 |
| OOM 策略写死 + 负例（失败注入） | ✅ 运行时层已落 | `alloc_failure_is_defined`、`alloc_or_oom_panics_instead_of_returning_null`、`DEFAULT_OOM_POLICY == OomPolicy::Panic` |
| `realloc` 失败旧块保持有效、内容不变 | ✅ 运行时层已落 | `realloc_failure_preserves_old_block`、`realloc_failure_keeps_old_block_valid` |
| `freestanding_region_try_alloc_budget` | ✅ 运行时层已落（栈上固定 Region、no_std、无全局分配器） | `region_contract.rs` |
| `freestanding_without_alloc_rejects_allocation` | ⬜ 编译期 | 需 `lanc --freestanding` + 分配点/分配器注入检查（compiler core） |
| `no_alloc_still_enforced` | ⬜ 未动/回归待最终验证阶段 | 既有编译器测试；本工作区不改 |
| `String`/`Vec`/`Box` 的 `try_*`、`AllocError`、默认 OOM 接线 | ⬜ 未做 | `crates/l-codegen-llvm` 仍直连 `malloc`+`l.panic`；属 b29 写域 |
| `#[global_allocator]` / freestanding 分配器注入 | ⬜ 未做 | 编译器/链接契约；本工作区只提供 `Region`/原语 |
| `Pool<T,N>` | ⬜ 未做 | 依赖泛型/GL-04b；留给后续切片 |
| G8-1 host std（fs/process/env/thread/time/stdio） | ⬜ 未做（见后续切片） | 本 README 只描述分片 1 |

## 5. `unsafe` 账本（R-24.8-e）

| 位置 | unsafe 操作 | 前置/后置条件与测试 |
|---|---|---|
| `man-core` | 无 | `#![forbid(unsafe_code)]` |
| `man-alloc::Allocator::alloc_zeroed`（默认） | `write_bytes` 清零 | 仅对 `alloc` 成功返回的 `size` 字节块写入；`alloc_zeroed_returns_zeroed_memory_while_alloc_is_uninitialized` |
| `man-alloc::Allocator::realloc`（默认） | 拷贝 `min(old,new)` + 释放旧块；失败时旧块不动 | 调用方保证 old 有效；`realloc_failure_preserves_old_block`、`realloc_success_preserves_prefix_and_aligns_to_new_layout` |
| `man-alloc::try_realloc` / `dealloc` | 转发给分配器 | 调用方满足对应 trait 前置条件；测试中按契约调用 |
| `man-alloc::Region::from_raw_parts` | 保存裸基址/长度 | `base` 非空、`[base,base+len)` 独占可写且生命周期覆盖 Region；空基址断言；`region_*` 测试 |
| `man-alloc::Region::try_alloc` | `base+cursor` 对齐/边界算术（`checked_*`） | 不 overcommit、不部分提交；成功指针落在区域内；`region_overcommit_is_err_and_keeps_cursor`、`region_try_alloc_honours_layout_alignment_with_unaligned_base` |
| `man-alloc::injection::FailureInjector::dealloc` | 转发内层 `dealloc` | 仅零大小之外、调用方满足契约；测试经注入器释放成功块 |
| `man-std::sys::SystemAllocator::alloc`/`dealloc` | 调用 `std::alloc::System` | 构造自校验 `Layout`（非零、2 的幂）；`dealloc` 须同分配器/同布局/未释放；`system_allocator_roundtrip_and_zeroed`、`try_alloc_returns_err_not_null` |

`man-alloc` 启用 `#![deny(unsafe_op_in_unsafe_fn)]` 且每处 `unsafe` 带 `SAFETY:` 说明。

## 6. 本地命令（轻量；不跑根全量门/CI）

```powershell
cargo fmt --manifest-path std/Cargo.toml --all -- --check
cargo test --manifest-path std/Cargo.toml            # 26 tests（G8-0 分片 1）
cargo clippy --manifest-path std/Cargo.toml --all-targets -- -D warnings
```

## 7. 接入待办（需 compiler core / 根 Cargo；已报 Lead）

见 `docs/l9.5/open-issues-2027-01-01.md` 的 ISS-20270101-02：`std/` 尚未进根工作区/CI；Man 可见
`std` 模块、`PlatformSpec`/`E-PLATFORM-*`、`try_*`/`AllocError` 接入内建 helper、
`#[global_allocator]`/freestanding 注入都需 compiler core（b29 写域）或 Lead 排期。本工作区不改
`crates/**`、根 `Cargo.toml`/`Cargo.lock`。
