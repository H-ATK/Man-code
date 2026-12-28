# B14-R9（B14 第九轮；task-147 GL-04c M1 第一刀）——`SpinLock<T>` / `Once<T>` 类型骨架：内置泛型类型 + 隐藏布局 + R16∧Copy∧Send 白名单 + Send/Sync/非 Copy/move 分类 + 类型名解析/显示 + 矩阵/布局测试；B14 9/40——2026-12-28

> **状态（B14-R9，2026-12-28 13:0x）**：**B14 第九轮**（D413 连续制；不因 40 轮停）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；S1–S3 前置完成；本轮第一刀）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第一刀：类型与常量/布局/白名单骨架；**不是完整 M1**）
按 v2 规格（`gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md`）与 S1–S3 结论，落 **内置泛型类型**：
- **`l-types`**：`TyData::SpinLock(TyId)` / `TyData::Once(TyId)`；`TyKind::SpinLock`/`Once`（`ALL` 同步）；`kind()`；`spinlock_ty`/`once_ty`。
  - **隐藏布局**（`layout_of`）：`8B 头（锁字/状态字；i32+填充）+ payload T（偏移 8）`，size = `(8 + size_of(T)).div_ceil(align)`×align，align = `max(8, align_of(T))`；例 `SpinLock<u64>`/`Once<u64>` = **16B/8 对齐**；`u32`→16/8；`(i64,i64)`/`Pt{x:i64,y:i64}`→**24/8**；无用户可见字段/ABI（隐藏布局）。
  - **分类**：非 Copy（`is_copy=false`）；`needs_drop=true`（move 追踪；析构 glue 同 Shared 空操作——真实值析构路径待构造器落地后验证）；**Send+Sync**（同 Shared：`T` 须 Send；静态 `static` 的 E-STATIC-NOT-SYNC 检查可通过）。
- **`l-hir` 类型解析**（`resolve.rs`）：`SpinLock<T>`/`Once<T>` 作为内置泛型（1 实参；实参个数错 `E-TYPE-MISMATCH`）；**T 白名单 §4.1 强制**：`is_copy(T) ∧ is_send(T) ∧ shared_value_ok(T)`（Shared R16 纯数据白名单；`shared_value_ok` 提为 `pub(crate)`）；违约 `E-UNSUPPORTED`「`SpinLock<T>` 的 T 必须是 Shared R16 纯数据白名单 ∧ Copy ∧ Send；`…` 不允许」。
- **显示/IR**：`display_type`/`ty_name` 输出 `SpinLock<T>`/`Once<T>`；`llvm_ty` = `{ i64, <T> }`（与 8B 头+payload 布局一致）；`is_aggregate=true`（16B/24B 聚合按聚合 ABI）。
- **测试**：
  - `crates/l-types/tests/matrix.rs`：`EXPECTED` + `sample` 新增 `SpinLock`/`Once`（非 Copy、needs_drop、有布局、Send+Sync）；
  - `crates/l-types/tests/layout.rs`：`SpinLock<u64>`/`Once<u64>` = 16B/8；变体清单含 `SpinLock`/`Once`；
  - `crates/lanc/tests/const_static.rs::gl04c_m1_spinlock_once_type_skeleton`（新）：`SpinLock<u64>`/`Once<u64>` = 16/8；`SpinLock<(i64,i64)>`/`Once<Pt>` = 24/8；`SpinLock<u32>` = 16/8；诊断显示 `SpinLock<u64>`；`SpinLock<u64,u64>` 实参个数错；`static L: SpinLock<u64> = 0u64` 类型不匹配；白名单负例 `SpinLock<String>`/`SpinLock<&i64>`/`Once<fn(i64) -> i64>`/`SpinLock<(i64, &i64)>`/`Once<Vec<i64>>`/`SpinLock<*mut u8>` → E-UNSUPPORTED。
- **结果**：l-types tests **50 passed**（2+37+1+10 等汇总）；const_static **7 passed**（含新 1）；clippy **0**；总测试 1968→**1969**；evidence OK（**129/1973/6/1967/1969**）。

## 2. 本轮**未做**（M1 仍进行中；不关闭 GL-04c）
- **构造器**：`spin_new(v)` / `once_new()` 尚未实现（无 MIR Rvalue/静态初始化/lowering）；`static L: SpinLock<u64> = …` 目前只能类型不匹配（测试断言）。
- **操作/guard**：`spin_lock(&lock) -> SpinGuard<T>`、`*g` copy 读写、RAII release、`call_once(&ONCE, fn->T)`、`once_get(&ONCE) -> Option<T>`、SL-1..9/OC-1..7、guard 内禁调用/分配/嵌套、ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截、IR/asm/QEMU 证据——**均未实现**。
- **drop glue**：`needs_drop=true` 的 move 追踪已设；SpinLock/Once 值构造/析构路径未验证（无构造器）。
- **规范歧义（交 Lead/task-147；非 P0、不新开 IR）**：v2 §4.1「允许纯数据枚举」与强制谓词「`is_copy(T)`」不一致——Man 枚举非 Copy（`is_copy(Enum)=false`），故本轮白名单按谓词拒绝 `Once<Color>`（探针：E-UNSUPPORTED）。是否对纯数据枚举放宽 `is_copy`（R16 整值 load/store）待 task-147/Lead 决定；本轮不擅自放宽。
- 不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. 验证/CI/门
- 本地：`cargo test -p l-types`（50 passed）；`cargo test -p lanc --test const_static`（7 passed）；`cargo clippy --all-targets -- -D warnings` 0；`cargo build -p lanc` OK；探针（`%TEMP%\b14r9`）：T1 size/align run 0；T2 显示；P1 tuple 24、P2 struct 24/8、P4 u32 16；N1–N5 拒绝；`Color` 枚举被 is_copy 拒（见上）。
- **CI 回填（上轮/本轮）**：B14-R1 `ac5ed915` 4/4 success；R2 `bb44c460` 4/4 success；**R3 `0388b557` 4/4 success**；R4 `98671d47` in_progress（上轮查询）；R8 `5a86e690` queued（上轮）；本轮 R9 push 触发新 run（下轮回填）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 task-170 verify 占锁）→ **全量门未跑；B14-R9 不称 clean**；锁窗口待补跑。
- B13 终稿产品轮 32/32 success（R9/R35 att2；R35 att1 infra 保留；R9 att1 P-18 候选）；B13 clean 0/40 不变。

## 4. 边界/记录
- 本轮为 **代码轮**（非 docs-only）：改动 `l-types`、`l-hir`、`l-mir`、`l-codegen-llvm`、`l-types` 测试、`lanc` `const_static` 测试；**单次推送（含测试）**；D363/D365（code 不 skip）；D367 public 免费、无计费。
- **不动**：IR-83（OPEN）；GL-04c 状态（未完成）；矩阵 129 行（Rust 差分矩阵不变）；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用，无编译器语义改动，仅类型新变体）；GAP-25 61/61 未变（未跑重；test 文件未改）。
- **下一步（B14-R10+，连续制）**：`spin_new`/`once_new` 常量构造器（MIR Rvalue + 隐藏布局初始化 + static init/const eval 路径 + IR 证据）→ `spin_lock`/guard（含 `*g` 读写/RAII release）→ `call_once`/`once_get`（HIR `FnRef`+`!is_decl` 检查、release/acquire、payload atomic acquire 读）→ SL/OC/ISR/CS 检查与测试 → 完整后交 verify；锁窗口全量门；CI 回填 R4/R8/R9；枚举白名单问题报 Lead/task-147。
