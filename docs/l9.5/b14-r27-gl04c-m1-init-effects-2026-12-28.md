# B14-R27（B14 第二十七轮；task-147 GL-04c M1 第十一刀）——**`call_once` init 调用图效果（OC-2/OC-3）**：复用 ISR 效果事实；init 直接调用图禁 `spin_lock`/`call_once`/print/format/分配内建/alloc/Drop 堆/`#[blocking]`/CS/间接/外部/`static mut`；纯 helper/原子允许；`drop_glue_allocs` 视 SpinLock/Once/SpinGuard 不分配；R24 runs-once 测试改原子计数；B14 27/40——2026-12-28

> **状态（B14-R27，2026-12-29 23:0x）**：**B14 第二十七轮**（D413 连续制；R26 后曾按用户「本轮结束后先暂停」暂停；**goal 已恢复 active/armed（round 25）→ 继续 R27**）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R27）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第十一刀：`call_once` init 调用图效果 OC-2/OC-3）
- **`crates/l-mir/src/verify.rs`** 新增（在 `verify_after_dce` 中仅当存在 `Rvalue::CallOnce` 站点时运行；普通程序零开销）：
  - `call_once_forbidden_usage(mir)`：Rvalue **allowlist**（纯计算/读/原子/聚合/Ref/MakeHidden/部分 Vec/Str 只读内建/`Call`（分类）…）；**allowlist 外一律视为副作用/分配/未分类操作**；`Rvalue::Call` 的 callee：`Fn(id)` → 记录直接调用边（沿调用图传播），`Lib`/`Indirect`/`Dyn`/`Closure` → 间接/外部；`SpinAcquire`/`CallOnce` 不在 allowlist → 禁用；不动点传播（init → helper → helper2 传递）。
  - `check_call_once_init_effects`：对每个 `Rvalue::CallOnce{init}` 站点，复用现有 ISR 效果事实检查 init 调用图：`forbidden`（spin_lock/call_once/print/format/分配内建/未分类）、`alloc_usage`、`blocking_usage`、`critical_section_usage`、`indirect_usage`、`unknown_external_usage`、`isr_static_usage(only_non_atomic=true, honor_waiver=false)`（static mut/非原子可变静态）；任一命中 → **`E-UNSUPPORTED`「`call_once` 的 init `NAME` 违反 OC-2/OC-3 效果约束：…」** + help（init 调用图只能纯计算/直接纯 helper/原子/只读 immutable static）。
  - **`drop_glue_allocs`**：`SpinLock`/`Once`/`SpinGuard` 归为**不分配**（drop 为空/release store；不再被 alloc_usage 误当 alloc 效果）。
- **实测（`%TEMP%\b14r27`）**：
  - **正例**：`init → helper → helper2`（纯计算）→ `call_once` 得 7、`--run` exit 0；`init` 用 `static mut CALLS: AtomicU64` + `atomic_fetch_add_u64/atomic_load_u64` 计数（原子允许）→ 4 O 级 exit 0；
  - **负例（均 E-UNSUPPORTED OC-2/OC-3）**：helper 内 `spin_lock`；helper 内 `box_new`（alloc）；helper 为 `#[blocking]`；`init→helper→helper2`（**传递** spin_lock）；helper 内 `call_once`（重入禁）。
- **测试**：新 `const_static::gl04c_m1_call_once_init_effects`（1 正例 + 5 负例）；**`gl04c_m1_call_once`（R24）runs-once 改原子计数**（原 `init` 用 spin_lock → R27 起被 OC-2/3 拒；改用 `static mut CALLS: AtomicU64 = 0` + `atomic_fetch_add_u64` → a=1/b=1/read_calls()=1，仍证 init 仅跑一次；4 O 级 exit 0）；`const_static` **18 passed**（12 个 M1 测试）；`l-hir`/`l-borrow`/`l-mir`/`l-types` 测试全过；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info；block sha `ac14aa5f…` 未变）；tests 1982→**1983**；evidence OK（**129/1987/6/1981/1983**）。

## 2. 未做 / 边界（M1 仍进行中；不关闭 GL-04c）
- **`once_get(&ONCE) -> Option<T>`**：未实现——**缺 Option 语言类型**（待 Lead/task-147 决策）。
- **OC-1..7 完整**：OC-2/3 第一版已落（调用图效果，复用 ISR 事实）；OC-4（ISR 禁 call_once/once_get 允许）、OC-5（panic 失败语义已按设计，未测）、OC-6/7 等未逐条实现/测试；ISR/CS 交互、`#[no_alloc]` 拦截未实现（无 CS/ISR 内建）。
- **OC-2/3 近似**：Rvalue allowlist 外一律视为副作用（保守：可能把未列出的纯操作误拒）；`print`/`format`/CS/`static mut` 的**单独负例未加测试**（分类已在代码/allowlist 中）；间接调用/闭包/fn 指针负例未单测（`indirect_usage` 已接）；extern/库函数 init 已拒（R25）+ 调用图外部经 `unknown_external_usage`。
- 一般 borrow「借用后移动整本地」（String/Vec 等）仍不拦（v1 边界；P-384）；SL-2 本地 lock 已强制（R23）。
- 单线程 x86_64；无 contention/多核/ARM；`fence acquire` 聚合路径（R26）未多核实测；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填（暂停期间队列已清）**：B14-R1–R4、R8、R9、**R15–R26 → 全部 success**（R20–R26 新确认 success；R16–R26 除 R22 docs-only 外全绿）；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；R27 本轮 push 触发；R5–R7、R22 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R27 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-mir/src/verify.rs`（call_once_forbidden_usage + check_call_once_init_effects + drop_glue_allocs SpinLock/Once/Guard 不分配 + verify_after_dce hook）、`crates/lanc/tests/const_static.rs`（新 OC-2/3 测试；R24 runs-once 改原子计数）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R28+）**：回填 R27 CI；`once_get`/Option 决策；OC-4..7/ISR/CS；聚合 `fence acquire` 多核验证（可选）；锁窗口全量门。
