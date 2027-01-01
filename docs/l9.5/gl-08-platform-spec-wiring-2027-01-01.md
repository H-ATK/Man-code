# GL-08 核心接入：G8-5a `PlatformSpec` 能力投影 + `use std` 编译期能力门（2027-01-01）

> 日期：2027-01-01（主线 AI / compiler core writer；接手 D523）｜状态：**`PlatformSpec` + `E-PLATFORM-STD-UNAVAILABLE` 已落；GL-08 / GAP-17 / GAP-20 未关闭**
> 写域：`crates/l-types`、`crates/l-hir`、`crates/l-frontend/src/diag.rs`、`crates/lanc`（+ 新增两个测试文件）、`docs/l2/diagnostics.md`、`设计文档/18`、`设计文档/24`、本报告、open-issues ISS-20270101-02 回填；
> **未改** `std/**`（std-host 写域）、根 `Cargo.toml`/`Cargo.lock`、codegen/MIR/borrow、DAP、手册；未跑全量门/CI/探针/性能。
> 遵循 D514：轻量自检（编译 + fmt + 定向测试/相关回归 + diff 自审）→ 提交推送 → 继续；不称 clean、不关 GL/Gate/IR/GAP。

## 1. 范围（为什么是这一刀）

`std-host` 已交独立运行时参考 `std/`（55/55；G8-0/G8-1/G8-5 前置；ISS-20270101-02），但编译器侧完全没有平台能力概念：
`E-PLATFORM-*` 未进 `codes::ALL`、无 `PlatformSpec`、`use std` 编到裸机目标只报 `E-LIB-NOT-FOUND`
（24 章 §6.3 曾列「当前无检查 = 缺口」）。本切片先做**最小可证伪的一门**：
目标能力投影 + `has_os=false` 时 `use std` 编译期拒绝（24 章 §4.7 R-24.7-d 第 1 码）。

**不做（仍 OPEN）**：`std` crate 本身/Man 可见 `std` 模块；`try_*`/`AllocError`/分配器注入；`#[global_allocator]`；
其余 8 个 `E-PLATFORM-*` 计划码；target.json 收窄/源码声明的冲突检测；`lanc env --json` 的 `std` 路径；`std/` 进根工作区/CI；
G8-2（thread/time/stdio）、G8-4（FFI/ABI）。**不登记未发射的码**（`codes::ALL` 只加已发射的 1 个）。

## 2. 交付物

```text
crates/l-types/src/lib.rs            # + PlatformSpec { has_os, has_threads, has_fs, has_alloc, has_stdio, has_time }
                                     #   + HOST / FREESTANDING / UEFI 常量；from_triple(triple, freestanding)；std_available()
crates/l-types/tests/platform.rs     # 7 tests：host/裸机/--freestanding/wasm32/UEFI/能力跟随 has_os/确定性
crates/l-hir/src/resolve.rs          # Resolver.platform；resolve_with_platform(...)；resolve_with_packages 传 HOST（旧行为）
                                     # resolve_use：path[0] == "std" 且 !std_available() → E-PLATFORM-STD-UNAVAILABLE（先于库查找/use 形状检查）
crates/l-hir/src/lib.rs              # 导出 resolve_with_platform
crates/l-frontend/src/diag.rs        # + PLATFORM_STD_UNAVAILABLE（E-PLATFORM-STD-UNAVAILABLE）；codes::ALL 104→105
crates/lanc/src/main.rs              # platform = PlatformSpec::from_triple(&chosen, freestanding || boot_image)；传 resolve_with_platform
crates/lanc/tests/platform.rs        # 8 tests（见 §4）
docs/l2/diagnostics.md               # 码表 + 触发说明（contract 测试双向一致）
设计文档/18                          # §3.0 重新生成（104→105）；计数/§4.1/§4.3/§4.4/AT-13 回填（E-ITEM-INTERNAL 已发射等漂移）
设计文档/24                          # R-24.7-d（1/9 已接）、§5.2 现状列、§6.3 反例行
docs/l9.5/open-issues-2027-01-01.md  # ISS-20270101-02 回填（G8-5a 已落；余项保留 OPEN）
```

规则（有界 v1）：
- `PlatformSpec` 由**有效目标**（`--target` 或 `--freestanding`/`--boot-image` 推导的 triple）+ freestanding 标志决定，**源码不可覆盖**（无属性/声明入口）；
  映射：含 `uefi` → UEFI（os/threads 假，fs/alloc/stdio/time 真）；`--freestanding` 或 triple 含 `none`/以 `wasm` 开头 → 六项全假；
  其余 OS triple（windows/linux/darwin…）→ 六项全真。`std` 可用性只跟 `has_os` 走（24 章 §4.7/§5.2）。
- `use std` / `use std::fs::read` / `use std::env::var` … 在 `has_os=false` 目标 → `E-PLATFORM-STD-UNAVAILABLE`（span 指 `use`；help 指向 24 章）；
  **先于** `E-RESOLVE-USE`（`use std` 裸形式）/`E-LIB-NOT-FOUND`（库查找）。
- host 目标**不**报能力码：`std` crate 尚未实现，`use std::...` 仍 `E-LIB-NOT-FOUND`（不假称 `std` 已可用）。
- 能力门只针对库名 `std`（`use stdf::x` 等仍走普通库查找）。

## 3. 偏差 / 边界（不称已实现 PlatformSpec/std）

1. **只接 1 个计划码**：`E-PLATFORM-STD-UNAVAILABLE`。`NO-THREADS/NO-FS/NO-ALLOC/NO-STDIO/NO-TIME/ALLOC-NOT-INJECTED/SPEC-CONFLICT/DEP-DIRECTION`
   仍未注册、未发射——`codes::ALL` 不登记未发射的码；随 std 模块/目标收窄/注入落地再加。
2. **只接 `use std` 形式**：全限定 `std::fs::read(...)` 调用当前 parser/解析器本就报 `E-TYPE-UNKNOWN`（07 章 P0-22 遗留，全限定路径未实现），
   本切片未为它加平台门（不是已覆盖）；`use std::*` 之外的 `fs::*` 直接模块名不在 v1 平台门范围（无 std 模块命名空间）。
3. **UEFI 能力矩阵**取 24 章 §5.2 设计值（fs/alloc/stdio/time 真），不等于 UEFI 运行能力已就绪；v1 `use std` 仍拒。
4. **无注入/无收窄**：`--freestanding` 恒 `has_alloc=false`；freestanding 下 `String`/`Vec` 已由类型层拒绝（`E-TYPE-UNKNOWN`），
   故 `ALLOC-NOT-INJECTED` 暂无发射点；无 target.json 收窄与源码声明入口，`SPEC-CONFLICT` 无发射点。
5. **`std/` 仍是独立 Rust 工作区参考**（55/55；未进根 `Cargo.toml`/CI）；Man 端到端 host std 未做。
6. **不关 GL-08 / GAP-17 / GAP-20 / GAP-07**；不称 clean/1.0；`tests` 基线 2917（B39-R10）未重算，本切片新增定向测试见 §4（不追加大批探针/全量门）。

## 4. 验证（本次实跑；轻量）

```text
cargo test -p l-types --test platform            → 7 passed / 0 failed
cargo test -p lanc --test platform               → 8 passed / 0 failed
cargo test -p l-frontend --test contract         → 6 passed / 0 failed（码表 ↔ docs/l2 双向一致）
cargo test -p l-hir                              → 全绿（含 visibility 13；resolve 改动回归）
cargo test -p l-types                            → 全绿（layout 37 / matrix 10 / send_sync 2 / platform 7 等）
cargo test -p l-frontend                         → 全绿（contract 6 / lexer 23 / parser 31 等）
cargo test -p lanc --test mans_lib               → 4 passed / 0 failed
cargo test -p lanc --test package_visibility     → 14 passed / 0 failed
cargo test -p lanc --test cli                    → 65 passed / 0 failed
cargo fmt --check                                → 0
```

| 计划测试（gl-08-platform-contract-plan G8-5） | 本片证据 | 状态 |
|---|---|---|
| `platform_spec_from_target` | `l-types/tests/platform.rs`（`from_triple` 投影；triple 级别，非 target.json） | 🟡 部分（内置 triple 表） |
| `platform_spec_cannot_be_overridden` | `projection_is_deterministic_and_source_cannot_override`（无源码入口；target.json 收窄未做） | 🟡 部分 |
| `none_target_use_std_rejected` | `lanc/tests/platform.rs::none_target_use_std_rejected` / `none_target_bare_use_std_rejected` / `bare_triple_use_std_rejected_without_freestanding_flag` | ✅ 编译器端到端 |
| `none_target_fs_rejected` | 未做（v1 无 has_os=true & has_fs=false 目标；`NO-FS` 未注册） | ⬜ |
| `editor_host_fixture_runs` / 诊断生成表 | 未做（无 std crate/编辑器 host fixture） | ⬜ |

`lanc/tests/platform.rs` 8 tests：`none_target_use_std_rejected`、`none_target_bare_use_std_rejected`、
`bare_triple_use_std_rejected_without_freestanding_flag`、`wasm_target_use_std_rejected`、`uefi_target_use_std_rejected`、
`host_use_std_still_reports_lib_not_found`（对照：不假称 std 可用）、`gate_applies_only_to_std_lib`、
`freestanding_program_without_std_still_checks`（回归）。

## 5. 下一步（不关闭 GL-08）

1. **继续 G8-5 编译器侧**：Man 可见 `std` 模块 + `use std::*` 真实解析（需先定 std crate 形态/包声明 `std = true`、全限定路径 07 章）；其余 `E-PLATFORM-*` 随 std 模块/能力门逐个接入（届时每码带负例）；target.json 收窄/冲突；`lanc env --json` 的 `std` 路径；`lanc doctor` D3。
2. **G8-0 余项**：`try_*`/`AllocError`/OOM 注入接线、`#[global_allocator]`/freestanding 分配器注入（当前 freestanding 无堆类型可用）。
3. **`std/` 进根工作区/CI**：已记录 ISS-20270101-02 待决（可保持独立 job；不抢写 std-host 写域）。
4. **G8-2**（thread/time/stdio）等 GL-04b/c；**G8-4** FFI/ABI 未做。
5. 其他未收口：GL-04f 语法人体工程学余项（`if let`/`while let`/`let else`/guard 未设计——GAP-19；fmt 折行/语法糖清单/风格规范）、GL-04a/c/d、GL-11a–k 剩余、GL-05/06/07、OQ-U-08/09、GAP-03 等按清单。

> 证据/口径：本报告只记本切片；GL-08/GAP-17/GAP-20 仍 OPEN；Gate-L NOT_PASSED；1.0 未完成；不称 clean；无新 IR/P0。
