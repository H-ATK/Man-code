# B14-R31（B14 第三十一轮；task-147 GL-04c M1 第十五刀）——**SL-3 收紧：禁 `&*g` / `&mut *g`（guard 引用/指针逃逸）**；早返回 guard drop→release 验证；附 **M1 验收状态矩阵 v2（SL-1..9 / OC-1..7）**；B14 31/40——2026-12-28

> **状态（B14-R31，2026-12-29 03:2x）**：**B14 第三十一轮**（D413 连续制；goal active）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R31）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第十五刀：SL-3 引用逃逸禁 + 早返回验证）
- **`&*g` / `&mut *g` 禁**（`crates/l-hir/src/check.rs` `UnOp::Ref | UnOp::RefMut` arm）：`*g` 的基为 `SpinGuard` 本地（或已定型 SpinGuard）→ **`E-UNSUPPORTED`「SL-3：不允许 `&*g` / `&mut *g`（SpinGuard 内仅 `*g` copy 读写；无引用/指针逃逸）」** + help。
  - **发现来源（R31 自查）**：R31 前 `let r: &u64 = &*g`、`let r: &mut u64 = &mut *g` 均 `--check` 通过（SL-3「无 `&*g`/`&mut *g`、无引用/指针逃逸」未强制）→ 本轮修复。
  - 仍记录：`fn peek(g: &SpinGuard<u64>)` 参数 → 既有 `E-UNSUPPORTED`「泛型类型 `SpinGuard<...>` 还没实现（L8c 目前只有 Result/Option）」→ guard 不能按引用传参（既有泛型限制；非专门规则）；`drop(g)` 在 guard 存活期 → 被 SL-3（guard 内禁调用）拒（保守）。
- **早返回 guard drop→release 验证**：`fn hold() i64 { let g = spin_lock(&*L); let v: u64 = *g; if v == 0u64 { return 0i64 } return 1i64 }` 连续两次 → 早返回路径 guard drop→release，**不死锁**、`--run` exit 0（4 O 级由 probes/CI 覆盖）。
- **测试**：新 `const_static::gl04c_m1_sl3_guard_ref_escape_and_early_return`（3 负例：`&*g` / `&mut *g` / `drop(g)`；1 正例：早返回两次获取）；`const_static` **21 passed**（15 个 M1 测试）；clippy **0**；contract-bi **PASS**（sha `ac14aa5f…` 未变）；tests 1985→**1986**；evidence OK（**129/1990/6/1984/1986**）。

## 2. M1 验收状态（R31 盘点；详见 `gl-04c-m1-acceptance-status-2026-12-29.md`）
- **已落**：SL-1（构造/非 Copy/move/T 白名单）、SL-3（*g copy 读写、`let mut g` 写、**&*g/&mut*g 禁**、guard 内禁调用/分配/嵌套/CS）、SL-4（drop/作用域/循环/早返回→release；guard !Copy !Send !Sync 类型级）、SL-5（ISR 禁 spin_lock/call_once→E-ISR-BLOCKING）、SL-6（guard 内禁任何 spin_lock/CS；CS↔SpinLock 不嵌套）、SL-7（T 白名单/隐藏布局/无地址暴露）、SL-8（Send/Sync 类型级）、SL-9（无隐藏锁/分配/调度）、OC-1、OC-2（状态机/CAS 赢家/InProgress/输家自旋/release·acquire）、OC-3（直接函数项+extern/#[blocking]+调用图效果）、OC-4（call_once ISR 禁）、OC-6、OC-7（设计）。
- **未落/部分**：**OC-2 `once_get`（Option 缺）**；**OC-4 ISR 仅 once_get 允许（无 once_get）**；OC-5（panic→InProgress fail-stop 未测）；SL-2 一般 borrow 边界（P-384；本地 lock 已强制 R23）；SL-3 引用逃逸本轮已收紧；**真竞争/多核/QEMU 实测未做**；CS 内 alloc/blocking 既有 CS 效果；SL-8 Send 强制 type-level（无线程 API）；性能数字（OC-7/SL-9）未做；**全量门未跑（锁 busy）→ clean 0/31**；独立 verify/task-147 验收待 Lead。
- 结论：**M1 非竞争/单线程/x86_64 切片基本就位（除 once_get/Option）**；**不关闭 GL-04c；不称 M1 完成/安全/多核**；`once_get`、多核实测、OC-5/6/7 测试、SL-2 一般修复仍待 Lead 决策/R32+。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、**R15–R26 → success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；**R27 `cd032b6d`、R28 `089d5516`、R29 `207cfcb8`、R30 `7508f62e` in_progress（Windows runner 慢）**；R31 本轮 push 触发；R5–R7、R22 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R31 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-hir/src/check.rs`（UnOp Ref/RefMut 的 `&*g`/`&mut *g` 拒）、`crates/lanc/tests/const_static.rs`（新 SL-3 escape/early-return 测试）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R32+）**：回填 R27–R31 CI；`once_get`/Option 决策；多核/QEMU 真竞争验证（如可行）；OC-5/6/7 单测；`fn peek(g: &SpinGuard<T>)` 泛型限制记录；锁窗口全量门；交 Lead 独立 verify。
