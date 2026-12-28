# B14-R30（B14 第三十轮；task-147 GL-04c M1 第十四刀）——**CriticalSection ↔ SpinLock 不嵌套（SL-6 / OC-4）**：CS 令牌存活期禁 `spin_lock`/`call_once`（`cs_depth` → `E-UNSUPPORTED`）；guard 存活期禁 `critical_section_enter` 已由 SL-3 拒；B14 30/40——2026-12-28

> **状态（B14-R30，2026-12-29 00:3x）**：**B14 第三十轮**（D413 连续制；goal active）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R30）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第十四刀：CS↔SpinLock 不嵌套）
- **checker（`crates/l-hir/src/check.rs`）**：
  - 新字段 `Checker.cs_depth: usize`；`check_block` 保存/恢复；`check_fn` 重置；`HirStmt::Let`：`contains_critical_section(final_ty)` → `cs_depth += 1`（`let cs: CriticalSection = critical_section_enter()` → CS 令牌存活到本块结束）。
  - `HirExprKind::Call` 顶部（guard SL-3 检查之后）：`cs_depth > 0 && matches!(callee, Callee::SpinLock | Callee::CallOnce)` → **`E-UNSUPPORTED`「CriticalSection 令牌存活期间禁止 `spin_lock`/`call_once`（CS↔SpinLock 不嵌套；SL-6/OC-4）」** + help。
  - 反方向：guard 存活期 `critical_section_enter()` → 已被 SL-3（guard 内禁调用）拒（R19/R30 实测）。
- **实测（`%TEMP%\b14r30`）**：
  - 负例：`let cs = critical_section_enter(); spin_lock(&*L)` → 拒（CS/SL-6/OC-4）；CS 内 `call_once(&*O, init)` → 拒；guard 后 `critical_section_enter()` → 拒（SL-3）；
  - 正例：CS 单独（`let cs; let _ = cs`）→ `--check` 过；`if` 块内 CS（块结束 `cs_depth` 恢复）后 `spin_lock(&*L)` → `--check` 过（注：`critical_section_enter()` 在 host `--run` 会执行 `cli`/恢复 IF——内核/中断特性，host 运行不适用；故仅 `--check`）。
- **测试**：新 `const_static::gl04c_m1_cs_spinlock_nesting`（3 负例 + 1 正例）；`const_static` **20 passed**（14 个 M1 测试）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info；sha `ac14aa5f…` 未变）；tests 1984→**1985**；evidence OK（**129/1989/6/1983/1985**）。

## 2. 未做 / 边界（M1 仍进行中；不关闭 GL-04c）
- **`once_get(&ONCE) -> Option<T>`**：未实现——缺 Option 语言类型（待 Lead/task-147 决策）；OC-4「ISR 仅 once_get 允许」当前无 once_get 可放行。
- **CS↔SpinLock 近似**：`cs_depth` 只按 `let` 绑定作用域计（CS 令牌 move/转交 helper 期间保守按原块）；CS 内 alloc/blocking/间接由既有 `critical_section_effects`（SYN-2）管；ISR 内 CS 由既有 `E-ISR-CS` 管；`spin_new`/`once_new` 不属 blocking（CS 内构造锁未禁）。
- **真竞争/多核/QEMU 实测**：`call_once` OC-2 状态机（R29）已按设计实现，未做多核/QEMU 真竞争实测；不称多核安全；init panic→InProgress 自旋（OC-5 设计；未测）。
- **OC-3 近似（R27）**：Rvalue allowlist 外一律副作用（保守）；print/format/CS/static mut 单独负例未测（分类在代码）；一般 borrow 边界（P-384）；SL-2 本地 lock 已强制（R23）；OC-6/7 单测未加。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、**R15–R26 → success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；**R27 `cd032b6d`、R28 `089d5516`、R29 `207cfcb8` in_progress（上轮 push；Windows runner 慢）**；R30 本轮 push 触发；R5–R7、R22 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R30 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-hir/src/check.rs`（cs_depth + CS 期间禁 spin_lock/call_once + Let 记录 + 块保存/恢复）、`crates/lanc/tests/const_static.rs`（新 CS↔SpinLock 测试）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R31+）**：回填 R27–R30 CI；`once_get`/Option 决策；多核/QEMU 真竞争验证（如可行）；OC-5/6/7 单测；锁窗口全量门。
