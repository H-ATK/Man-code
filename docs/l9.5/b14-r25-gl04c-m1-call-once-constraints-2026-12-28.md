# B14-R25（B14 第二十五轮；task-147 GL-04c M1 第九刀）——`call_once` init 约束补强：**`#[blocking]` init 拒**；extern 声明 init 拒（S1 `!is_decl`，补负例）；guard 存活期 `call_once` 被 SL-3 拒（补负例）；B14 25/40——2026-12-28

> **状态（B14-R25，2026-12-29 23:5x）**：**B14 第二十五轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R25）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第九刀：`call_once` init 约束补强）
- **`#[blocking]` init 拒**（`crates/l-hir/src/check.rs` CallOnce arm）：`fn_flags[id].1`（blocking）→ `E-UNSUPPORTED`「`call_once` 的 init 不能是 `#[blocking]` 函数（init 内不得阻塞/自旋；OC/ISR 口径）」+ help。v2 §OC「init 约束：…无 `#[blocking]`」。
- **补负例（既有实现，之前未测）**：
  - extern 声明 init（S1 `!is_decl`）：`extern "C" fn ext_init() u64` + `call_once(&*O, ext_init)` → `E-UNSUPPORTED`「init 不能是 extern 声明函数」；
  - **guard 存活期 `call_once`** → 被 **SL-3** 拒（`E-UNSUPPORTED` SL-3；Call 禁令覆盖）——`let g = spin_lock(&*L); call_once(&*O, init); …` 实测拒。
- **实测**（`%TEMP%\b14r25` + `const_static`）：`#[blocking] fn init_b() u64` → 拒（E-UNSUPPORTED + `#[blocking]`）；extern → 拒；guard 内 call_once → 拒（SL-3）；既有正例（static/local call_once、runs-once、IR）仍过。
- **测试**：扩展 `const_static::gl04c_m1_call_once`（+3 负例；不新增测试函数）；`const_static` **16 passed**（10 M1）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info；block sha `ac14aa5f…` 未变）；tests **1981** 不变；evidence OK（**129/1985/6/1979/1981**）。

## 2. 未做 / 边界（M1 仍进行中；不关闭 GL-04c）
- **init 调用图效果检查（OC-2/OC-3）**：未实现——v2 要求 init 直接调用图无分配/释放、`print`/`kprint`、`#[blocking]`、`critical_section_enter`/`spin_lock`、`call_once`（防重入）、未知外部/间接调用；可读 immutable static/原子/纯直接 helper。当前仅**直接**检查 init 自身 `#[blocking]`/extern/签名；**未分析 init 内调用的 helper**（`init → spin_lock(...)`/`init → alloc` 等尚未拒）。`#[no_alloc]` 效果检查复用未接。
- **`once_get(&ONCE) -> Option<T>`**：未实现——**缺 Option 语言类型**（待 Lead/task-147 决策）。
- **聚合 T 的 call_once**：`E-UNSUPPORTED`（仅标量 T：Int/Bool/Char）；聚合需非 atomic 读/fence 等处理（下一刀）。
- **ISR/CS 交互、OC-1..7 完整、`#[no_alloc]` 拦截**：未实现（无 CS/ISR 内建可供检查）。
- 一般 borrow「借用后移动整本地」（String/Vec 等）仍不拦（v1 边界；P-384；交 Lead）；SL-2 本地 lock 已强制（R23）。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、R15–R19 → **success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯）**；**R20 `d77c80d6`、R21 `93670eb9`、R23 `26f1eaf2`、R24 `7ec76364` 仍 in_progress（Windows runner 队列慢）**；R25 本轮 push 触发；R22 docs-only skip；R5–R7 skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R25 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-hir/src/check.rs`（CallOnce arm 加 blocking 拒）、`crates/lanc/tests/const_static.rs`（+3 负例）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R26+）**：回填 R20–R25 CI；init 调用图效果检查（OC-2/3；至少直接调用 helper 的 `spin_lock`/alloc/print/`call_once` 拒）或按 Lead 决策 Option/once_get/SL-2；聚合 T call_once；ISR/CS；锁窗口全量门。
