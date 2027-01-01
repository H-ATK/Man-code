# GL-08 host std 并行基础：分片 4（G8-0 余项：`Pool<T,N>` / `Slot<T>` 固定池运行时参考）

> 日期：2027-01-01（D515 并行车道 std-host；Lead 已确认切片 4 方向）｜状态：**`Pool` 运行时参考已落；GL-08 未关闭**
> 写域：仅 `std/**`（`man-alloc` 新增 `pool.rs` + 2 个测试文件 + 重导出/README）+ 本报告 + `open-issues` ISS-20270101-02 回填；
> **未改** `crates/**`、根 `Cargo.toml`/`Cargo.lock`、编译器/状态/共享文件；未跑全量门/CI/探针/性能。
> 遵照 Lead：thread/time/stdio（G8-2）等 GL-04b/c 未做半成品；本片不含编译器/Man 可见 API 改动。

## 1. 范围与可独立边界

24 章 R-24.2-g / 13 章 §13.4.5 / GAP-17 的 `Pool<T,N>` 契约：定长槽 + 空闲表，`alloc() -> Option<Slot<T>>`、
池空 → `None`（不是 panic）、`Slot` RAII 归还、不实现通用 `Allocator`/`GlobalAlloc`、不 overcommit。
**可独立部分**：在 `man-alloc`（no_std、无 OS）里以 Rust 泛型/const 泛型把容量/空闲表/Option/Drop 语义与
“零堆分配”落成可测运行时参考；**不可独立部分**：Man 可见 `Pool<T,N>`/`Slot<T>`（依赖 GL-04b 用户泛型 + RAII/Drop
的 compiler 层）、`Cap<Region>` 能力约束（GAP-07）、ISR 重入/线程模型（23 章）、`#[no_alloc]` 覆盖——均未做。

## 2. 交付物

```text
std/crates/man-alloc/src/pool.rs          # Pool<T, const N: usize> + Slot<'a, T>；零 unsafe
std/crates/man-alloc/src/lib.rs           # pub use pool::{Pool, Slot}
std/crates/man-alloc/tests/pool_contract.rs    # 4 tests：容量/耗尽 None/复用/Drop 归还/零容量/可变访问
std/crates/man-alloc/tests/pool_no_alloc.rs    # 1 test：计数全局分配器证明操作零堆分配（单测试二进制）
std/crates/man-std/src/lib.rs             # 重导出 Pool/Slot 供 host 层使用
std/README.md                             # 状态/语义/偏差/unsafe 账本/命令更新
```

语义（运行时参考）：
- `Pool<T, N>::new()`：N 槽空闲；`capacity()`、`used()`、`available()`、`is_empty()`、`is_full()`；
- `Pool::alloc(&self, value: T) -> Option<Slot<'_, T>>`：找到空闲槽 → 占用并返回 `Slot`；池满/容量 0 → `None`
  （不 panic、不等待、不 overcommit）；**所有权语义**：池满时传入的 `value` 随调用被丢弃；
- `Slot<'a, T>`：`get`/`get_mut`/`Deref`/`DerefMut` 访问值；`Drop` 时**先归还槽位/账本**再析构值（即使值析构发生
  恐慌，容量账本仍一致）；同时存活 `Slot` 数 ≤ N 由借用检查器保证；
- `Pool` 不实现通用 `Allocator`/`GlobalAlloc`（无任意 `dealloc`/`realloc`）；不分配堆内存（空闲表在 `Pool` 内，
  扫描 O(N)）；内部 `Cell` → `Pool` 为 `!Sync`（单线程/ISR 预分配用途）。

## 3. 偏差（诚实口径）

1. **值存储位置**：本 shim 的 `Slot<T>` 直接拥有值 `T`（不在 `Pool` 内联存储、无 `MaybeUninit`/未初始化槽 API）；
   固定容量/空闲表/`Option`/Drop 归还语义与目标一致，但**不是**池内固定地址存储布局。
2. **Man 可见 API 未做**：`Pool<T,N>`/`Slot<T>` 仍只是 Rust 运行时参考；Man 泛型/RAII 可见形态与 `#[no_alloc]`
   覆盖依赖 GL-04b/compiler（未接入 `lanc`）。
3. **`Cap<Region>`**（GAP-07）未建模；无 ISR 重入/中断安全断言；`Pool` 为 `!Sync`，跨线程同步归 23 章。
4. **`Slot` 归还与值析构顺序**：先归还槽位再析构值（保证账本）；若值析构重入池可能复用刚归还槽——这是本 shim
   的明确顺序，不是目标规范冻结行为；Man 层需在 GL-04b/RAII 设计时定稿。
5. 全部为运行时参考证据；不称已实现 `Pool` 的 Man 语义/GL-08 关闭。

## 4. 验证（本次实跑；轻量）

```text
cargo fmt --manifest-path std/Cargo.toml --all -- --check                 → exit 0
cargo test --manifest-path std/Cargo.toml                                 → exit 0；55 tests passed / 0 failed
  分片 1（G8-0）：26；分片 2（G8-1）：16；分片 3（G8-5 前置）：8；分片 4（Pool）：5（pool_contract 4 + pool_no_alloc 1）
  （`process_env` 内部 spawn 子进程重跑 `args_env_child` 的 1 条为子进程输出，不重复计入 55）
cargo clippy --manifest-path std/Cargo.toml --all-targets -- -D warnings   → exit 0
cargo check --manifest-path std/Cargo.toml --target x86_64-unknown-linux-musl --all-targets → exit 0（仅编译，未运行）
```

| 证据 | 内容 | 状态 |
|---|---|---|
| `pool_contract.rs::pool_alloc_exhaustion_returns_none` | 容量 2：借满 → 第 3 次 `None`（不 panic）；Drop 后复用；账本恢复 | ✅ 本机 Windows 实跑 |
| `pool_contract.rs::pool_slot_deref_mut_and_drop_returns_slot` | `DerefMut`/`get_mut` 可变访问；Drop 归还槽 | ✅ |
| `pool_contract.rs::pool_drop_releases_values_and_slots` | 满池传值被丢弃；Slot Drop 释放值（计数恰好一次）且归还槽 | ✅ |
| `pool_contract.rs::pool_zero_capacity_returns_none_and_many_slots_reuse` | N=0：capacity/used/available=0、`None`；N=4 中间槽释放后复用 | ✅ |
| `pool_no_alloc.rs::pool_operations_do_not_allocate` | 计数全局分配器：alloc/满池 None/Drop 窗口堆分配数 = 0 | ✅ 本机 Windows 实跑 |

## 5. 剩余 / 阻塞 / 需协调（不关闭 GL-08 / GAP-17 / GAP-20）

1. **compiler core 接入（b29 写域，待 Lead 排期；ISS-20270101-02）**：`std/` 进 `lanc`/根工作区；Man 可见
   `core`/`alloc`/`std` 模块、内建 `String`/`Vec`/`Box` 与 `Pool<T,N>` 的接线、`try_*`/`AllocError`/OOM 注入、
   `#[global_allocator]`/freestanding 注入、`PlatformSpec` 进 TargetSpec、`E-PLATFORM-*` 进 `codes::ALL`/18 章表、
   编译期拒绝与 `lanc env --json` 的 `std` 路径。Lead 已记录：等 b29 GL-04b 稳定后由 core writer 接入；本线不抢写。
2. **G8-2**：`thread`（依赖 GL-04b/c）/`Instant`/`sleep`/`io::stdout`/`stderr` 仍等待，未做。
3. **G8-4**：FFI/ABI（回调/版本化结构体/双向 C 互测）需 compiler 支持，未做。
4. **Linux 实跑**：Linux musl 目标仅编译检查通过；未在 Linux 主机/CI 运行（不称双宿主验收）。
5. **本线独立运行时切片（G8-0/G8-1/G8-5 前置，55 tests）已告一段落**；无更多不依赖 compiler 的独立运行时项，
   按 Lead 指示停在此处等 ISS-20270101-02 接入，不空转。GL-08/GAP-17/GAP-20 仍未关闭；不称 clean/1.0/已实现 host std。
