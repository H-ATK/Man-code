# GL-08 host std 并行基础：分片 3（G8-5 前置：PlatformSpec 能力矩阵 / E-PLATFORM-* 计划码 / 能力门）

> 日期：2027-01-01（D515 并行车道 std-host；Lead 已确认切片 3 方向）｜状态：**G8-5 运行时参考已落；GL-08 未关闭**
> 写域：仅 `std/**`（新增 `man-platform` + man-std 重导出/自检）+ 本报告 + `open-issues` ISS-20270101-02 回填；
> **未改** `crates/**`、编译器 `codes::ALL`、根 `Cargo.toml`/`Cargo.lock`、设计文档/状态/共享文件；未跑全量门/CI/探针/性能。
> 遵照 Lead：thread/time/stdio（G8-2）仍等 GL-04b/c，**不做半成品**；本片不含线程/时间/stdio API。

## 1. 范围与可独立边界

G8-5 交付（24 章 §4.7、§5.2；计划 `gl-08-platform-contract-plan.md` §G8-5）：`PlatformSpec`
（`has_os/has_threads/has_fs/has_alloc/has_stdio/has_time`）、目标能力矩阵、`E-PLATFORM-*` 计划码、
能力门、来源规则（源码不得声明/覆盖；target 只能更窄）。

**可独立部分**：能力投影/矩阵/门/计划码字符串/来源规则作为纯数据与纯函数参考，在独立 crate 内自测；
**不可独立部分**：真实 `--target`/target JSON/`TargetSpec` 解析、`use std`/`fs` 等编译期拒绝与诊断发射、
`codes::ALL` 注册、`lanc env --json` 的 `std` 路径、包依赖检查（`E-PLATFORM-DEP-DIRECTION`）——
均属 compiler core / 包管理层（G8-5 后续，与 b29/core writer 协调；本线不抢写）。

## 2. 交付物

```text
std/crates/man-platform/Cargo.toml        # 新 crate：无依赖、no_std、forbid(unsafe_code)
std/crates/man-platform/src/lib.rs        # Capability / PlatformError / Profile / PlatformSpec
std/crates/man-platform/tests/platform_contract.rs  # 7 tests
std/Cargo.toml                            # members += crates/man-platform（自有工作区）
std/crates/man-std/Cargo.toml             # += man-platform（向下依赖目标能力层）
std/crates/man-std/src/lib.rs             # pub use man_platform as platform
std/crates/man-std/tests/layering.rs      # 更新依赖方向/自检：+ 1 test；platform no_std/forbid(unsafe_code)
std/README.md                             # 分片 3 状态/矩阵/偏差/命令更新
```

要点：
- `PlatformSpec`：`HOST`（全真）、`FREESTANDING`（全假，`with_alloc_injected()` 后 `has_alloc=true`）、
  `UEFI`（os/threads 假；fs/alloc/stdio/time 真；v1 `use std` 仍不可用）、`WASM32`/`THUMB_V8M`（全假，仅注入后 alloc）。
  `Profile` 是 §5.2 目标族的运行时参考 profile（`HostX64`/`Freestanding`/`Uefi`/`Wasm32`/`ThumbV8m`），
  **不是** `--target` 语法，也不替代 12/14 章 `TargetSpec` 解析。
- `PlatformError` + `code()`：24 章 §4.7-d 全部 9 个计划码（`E-PLATFORM-STD-UNAVAILABLE`、`NO-THREADS`、`NO-FS`、
  `NO-ALLOC`、`NO-STDIO`、`NO-TIME`、`ALLOC-NOT-INJECTED`、`SPEC-CONFLICT`、`DEP-DIRECTION`）；
  **未进 compiler `codes::ALL`**，仅字符串参考（报告/测试/文档对照）。
- 能力门：`allows(Capability)`（`Std` 只要求 `has_os`；其余按字段，失败返回对应计划码）；
  `require_allocation(has_allocation_points)`（无分配点通过；有分配点且 freestanding 族未注入 → `AllocNotInjected`；
  否则 `allows(Alloc)`）；`apply_target_narrowing(requested)`（target 只能更窄：请求能力须为目标子集，否则 `SpecConflict`）；
  `reject_source_override()`（源码任何声明/覆盖 → `SpecConflict`）。
- 能力矩阵与 24 章 §5.2 逐格对照：host 全真；freestanding 全假（注入后仅 alloc 真）；UEFI 无 os/threads、
  fs/alloc/stdio/time 真（`use std` 仍 `StdUnavailable`）；wasm32/thumbv8m 全假（注入后仅 alloc 真）。

## 3. 偏差 / 边界（不称已实现 PlatformSpec）

1. **非编译器诊断**：`E-PLATFORM-*` 未进 `codes::ALL`/18 章生成表，无 `use std` 编译期拒绝、无 `lanc` 行为变化；
   本片只是运行时参考逻辑与计划码字符串。
2. **来源模型简化**：`Profile`/`PlatformSpec` 为内置能力表；target JSON 只能更窄、源码不得覆盖的**规则**已编码，
   但真实目标解析/冲突检测在 compiler（12/14 章）。
3. **`E-PLATFORM-DEP-DIRECTION`** 仅提供计划码常量；包依赖检查未实现。
4. **UEFI `has_fs`/`has_stdio` 等** 按 §5.2“目标”列取真（当前均未实现/未验收）；本表不表示 UEFI 运行能力已就绪。
5. **G8-2**（thread/time/stdio）未做；本片只提供对应能力门/计划码，不提供半成品 API。

## 4. 验证（本次实跑；轻量）

```text
cargo fmt --manifest-path std/Cargo.toml --all -- --check                 → exit 0
cargo test --manifest-path std/Cargo.toml                                 → exit 0；50 tests passed / 0 failed
  G8-0 分片1：man-alloc 14 + man-core 3 + man-std(lib/oom/layering 基础) 9 = 26
  G8-1 分片2：env 1 + fs 3 + path 1 + process_env 4 + string_alloc 1 + text_string 2 + io unit 3 + layering g81 1 = 16
  G8-5 分片3：man-platform 7 + layering g85 1 = 8
  （`process_env` 内部 spawn 子进程重跑 `args_env_child` 的 1 条为子进程输出，不重复计入 50）
cargo clippy --manifest-path std/Cargo.toml --all-targets -- -D warnings   → exit 0
cargo check --manifest-path std/Cargo.toml --target x86_64-unknown-linux-musl --all-targets → exit 0（仅编译，未运行）
```

映射 G8-5 计划测试（**运行时参考层**，非编译器端到端验收）：

| 计划测试 | 本片证据（`man-platform/tests/platform_contract.rs`） | 状态 |
|---|---|---|
| `platform_spec_from_target` | `platform_spec_from_target`（profile→能力投影、profile id；非真实 triple 解析） | 🟡 运行时参考过 |
| `platform_spec_cannot_be_overridden` | `platform_spec_cannot_be_overridden`（源码声明恒 `SpecConflict`；target 只能更窄） | 🟡 运行时参考过 |
| `none_target_use_std_rejected` | `none_target_use_std_rejected`（freestanding/UEFI/wasm32/thumbv8m → `StdUnavailable`；UEFI 有 fs 仍不可用 std） | 🟡 运行时参考过 |
| `none_target_fs_rejected` | `none_target_fs_rejected`（freestanding/wasm32/thumbv8m → `NoFs`） | 🟡 运行时参考过 |
| 能力矩阵 / 分配注入 / 计划码 | `platform_capability_matrix_matches_24_5_2`、`freestanding_alloc_requires_injection`、`platform_error_codes_are_planned` | 🟡 运行时参考过 |
| `editor_host_fixture_runs` / 编译器诊断/生成表 | — | ⬜ 未做（G8-5 后续/compiler） |

## 5. 剩余 / 阻塞 / 需协调（不关闭 GL-08 / GAP-17 / GAP-20）

1. **compiler core 接入（b29 写域，待 Lead 排期；ISS-20270101-02）**：`PlatformSpec` 进 `TargetSpec`/目标解析；
   `E-PLATFORM-*` 进 `codes::ALL` + 18 章生成表；`use std`/`fs`/`thread` 等编译期拒绝；`lanc env --json` 的 `std` 路径；
   内建 `String`/`Vec` 的 `try_*`/`AllocError`/OOM 注入；`#[global_allocator]`/freestanding 注入；`std/` 进根工作区/CI。
   Lead 已记录：等 b29 GL-04b 稳定后由 core writer 接 `std/` 进 `lanc`/根工作区；本线不抢写。
2. **G8-2**：thread（依赖 GL-04b/c）/time/stdio 仍等待；本片未做，不提供半成品。
3. **G8-4**：FFI/ABI（回调/版本化结构体/双向互测）未做。
4. **Linux 实跑**：Linux musl 目标仅编译检查通过；未在 Linux 主机/CI 运行（不称双宿主验收）。
5. **Man 端到端**：全部为独立 Rust 运行时参考证据；GL-08/GAP-17/GAP-20 仍未关闭；不称 clean/1.0/已实现 host std。
