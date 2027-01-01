# GL-08 host std 并行基础：分片 1（G8-0 alloc/core 分层 + Region + OOM 策略）

> 日期：2027-01-01（D515 并行车道 std-host）｜状态：**独立运行时基础分片 1 已落；GL-08 未关闭**
> 写域：仅新目录 `std/**` + 本报告 + `docs/l9.5/open-issues-2027-01-01.md` 追加入口；
> **未改** `crates/**`、根 `Cargo.toml`/`Cargo.lock`、设计文档/状态/共享文件；未跑全量门/CI/探针/性能。

## 1. 盘点（2026-12-14 计划 vs 2027-01-01 实际）

| 项 | 盘点结论（代码/文档证据） | 本切片处置 |
|---|---|---|
| OOM 第一刀 | `crates/l-codegen-llvm/src/emit.rs` 的 `__man_string_from`/`__man_string_push_str`/`__man_vec_push_*`/`__man_alloc_checked` 失败均 `l.panic`（`docs/l8/oom-policy.md`）；`tests/oom.rs` 4 条 IR 测试 | 不改（b29 写域）；作为“默认=panic”口径依据 |
| `core`/`alloc`/`std` 分层 | 无任何 Man std crate；`man-*` 是旧编译器 crate，`l-*` 是现编译器 crate | 新建独立 Rust 工作区 `std/`（`man-core`→`man-alloc`→`man-std`），未接根工作区 |
| `try_*`/`AllocError`/`Allocator`/`Region` | 全无 | 落运行时原语 + 测试（见 §3） |
| `#[global_allocator]`/freestanding 注入 | 未实现（13 章 §13.2.3；`--freestanding` 只有启动/符号契约） | 未做；`Region` 提供固定内存运行时基础；编译器接入入 open-issues |
| `PlatformSpec`/`E-PLATFORM-*` | 无；计划码未进 `codes::ALL`（24 章 §4.7-d） | 未做；属 compiler core/后续 G8-5 |
| host std 最小 API | 无（`fs`/`process`/`env`/`io`/`thread`/`time`）；`String`/`Vec` 仅内建子集 | 本切片只落 core 文本原语；host API 留分片 2（G8-1） |
| `std` 在 `lanc`/根工作区 | `lanc env --json` 无有效 `std` 路径；根 `Cargo.toml` members 不含 std | 不改根；独立工作区自测 |
| FFI/ABI | `extern "C"` 最小可用；无回调/版本化/双向互测 | 不在本切片；未做 |

可独立落地边界：**运行时不变量/分配器/OOM/Region/文本边界**可在不碰编译器、不改根 Cargo 的独立工程内编译+测试；
**Man 源码可见 API、PlatformSpec、诊断码、内建 helper 接线、freestanding 拒绝分配**必须改 compiler core / 根工作区。

## 2. 交付物（新文件）

```text
std/
  Cargo.toml / Cargo.lock / .gitignore / README.md
  crates/man-core/{Cargo.toml,src/lib.rs,tests/text_contract.rs}
  crates/man-alloc/{Cargo.toml,src/{lib,layout,allocator,region,oom,injection}.rs,
                    tests/{alloc_contract,region_contract}.rs, tests/support/mod.rs}
  crates/man-std/{Cargo.toml,src/{lib,sys}.rs,tests/{oom_policy,layering}.rs}
```

- 分层：`man-std → man-alloc → man-core`；无外部依赖；`man-core` `forbid(unsafe_code)`；`man-core`/`man-alloc` `no_std`（非测试）。
- `man-alloc`：`Layout`（size 取整到 align、align 2 的幂、溢出/非法对齐 `LayoutError`）、`Allocator`（`alloc`/`alloc_zeroed`/`dealloc`/`realloc` 默认实现；零大小 → 对齐非空悬挂指针且不分配）、`AllocError::OutOfMemory`、`Region`（bump、`try_alloc`、`reset`、不 overcommit、无 `GlobalAlloc`/通用 `Allocator` 实现）、`try_alloc`/`try_alloc_zeroed`/`try_realloc`/`dealloc`、`alloc_or_oom`/`alloc_zeroed_or_oom`/`realloc_or_oom`、`FailureInjector`。
- `man-std`：`sys::SystemAllocator`（Rust `std::alloc::System` 适配，null→Err）、层重导出；OOM 策略常量。
- `man-core::text`：`from_utf8`、`is_char_boundary`、`get_range`（非边界/越界/反向 → `None`）、`chars`/`bytes`/`char_indices`（借用、`no_std` 结构上不可分配）。

## 3. OOM 策略（写死一种）

24 章 §4.2-c/§5.3 与既有 `l.panic` 口径一致：**默认不可恢复 API → panic（Man `panic=abort` 下即 abort）；
显式 `try_*` → `Err(AllocError::OutOfMemory)`**。`DEFAULT_OOM_POLICY = OomPolicy::Panic`（唯一取值），
`oom()` 永不返回；不存在返回 null/空串/部分写或运行时可切换模式。
`Region::try_alloc` 无不可恢复版；空间不足 `Err`，失败不提交部分预算。`realloc` 失败旧块保持有效、内容不变。

## 4. 验证（本次实跑；轻量）

```text
cargo fmt --manifest-path std/Cargo.toml --all -- --check   → exit 0
cargo test --manifest-path std/Cargo.toml                   → exit 0；26 passed / 0 failed
  man-core  text_contract        3 passed
  man-alloc alloc_contract      10 passed
  man-alloc region_contract      4 passed
  man-std   layering             3 passed
  man-std   oom_policy           6 passed
cargo clippy --manifest-path std/Cargo.toml --all-targets -- -D warnings → exit 0
```

映射计划测试（运行时层；均不等于编译器端到端验收）：

| 计划测试 | 本切片证据（文件::测试） | 状态 |
|---|---|---|
| `alloc_failure_is_defined` | `man-std/tests/oom_policy.rs::alloc_failure_is_defined`；`man-alloc/tests/alloc_contract.rs::alloc_or_oom_panics_instead_of_returning_null` 等 | 🟡 运行时层过；Man 端到端未做 |
| `try_alloc_returns_err_not_null` | `man-alloc/tests/alloc_contract.rs`、`man-std/tests/oom_policy.rs` 同名测试 | 🟡 运行时层过 |
| `freestanding_region_try_alloc_budget` | `man-alloc/tests/region_contract.rs::freestanding_region_try_alloc_budget` + 对齐/越界/零大小/reset | 🟡 运行时层过（栈上 Region、no_std） |
| `freestanding_without_alloc_rejects_allocation` | — | ⬜ 需 `lanc` 编译期检查（compiler core） |
| `no_alloc_still_enforced` | — | ⬜ 既有编译器测试；未改、未跑（D514 不跑全量） |
| `unicode_boundary_get_none` / `from_utf8_invalid_is_err` | `man-core/tests/text_contract.rs` 同名/同类测试 | 🟡 core 层过；`String::from_utf8`/`push_char` 未做 |
| `string_push_char_alloc_error_defined` | — | ⬜ 需 `String` 层与内建 helper 接入 |
| `fs_*` / `args_env_roundtrip` / `file_short_write_not_silent_success` | — | ⬜ G8-1 后续切片 |

## 5. 未做 / 阻塞 / 需协调（不关闭 GL-08 / GAP-17 / GAP-20）

1. **编译器接入（b29 写域）**：Man 可见 `std`/`use std`/`::` 路径、`String`/`Vec` 的 `try_*` 与 `AllocError`、内建 `alloc` 走 allocator 抽象、`#[global_allocator]`/freestanding 分配器注入、`PlatformSpec` 与 `E-PLATFORM-*` 进 `codes::ALL`。已记 `open-issues` ISS-20270101-02，待 Lead 排期；本线不抢写。
2. **根工作区/CI**：`std/` 未进根 `Cargo.toml`/CI；本线未改以免与 b29 抢写，待 Lead 决定接入方式（独立 CI job 或根 workspace member）。
3. **后续独立切片**：G8-1 host API 参考实现（`fs::read/write/open`、`File::read/write`、`io::Error{kind,code}`、`process::args/exit`、`env::var/vars/set_var`、`Path`/`OsStr` 边界、`String::from_utf8/push_char` 的 `Utf8Error`/`AllocError`）→ 可继续在 `std/` 独立落地运行时层；Man 端到端仍需 compiler core。
4. **`Pool<T,N>`/泛型依赖**：等 GL-04b 用户泛型推进后再评估；本切片不提供半成品。
5. **不称 clean/1.0/已实现 host std**；未跑全量门/完整 conformance/QEMU/CI；`tests` 计数/manifest 未改（由 Lead 统一）。
