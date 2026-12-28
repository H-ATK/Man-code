# B14-R29（B14 第二十九轮；task-147 GL-04c M1 第十三刀）——**`call_once` OC-2 状态机**：`0=Uninit / 1=InProgress / 2=Done`；state acquire load → Done? 读 payload : state==0 → **CAS(0→1, acq_rel) 唯一赢家** → init → store payload → release Done；输家/InProgress → 回 chk **自旋等 Done**；B14 29/40——2026-12-28

> **状态（B14-R29，2026-12-29 22:1x）**：**B14 第二十九轮**（D413 连续制；goal active）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R29）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第十三刀：`call_once` OC-2 状态机 / CAS 唯一赢家）
- **`crates/l-codegen-llvm/src/emit.rs` `Rvalue::CallOnce`** 重写为完整 OC-2 状态机（**替换 R24 的非竞争 0→2 简化版**）：
  ```
  br label %chk
  chk:   %st = load atomic i32, ptr %p acquire, align 4
         %done = icmp eq i32 %st, 2 ; br i1 %done, label %load, label %try
  try:   %iszero = icmp eq i32 %st, 0 ; br i1 %iszero, label %casblk, label %chk   ; st==1 → 自旋回 chk
  casblk: %cas = cmpxchg ptr %p, i32 0, i32 1 acq_rel acquire, align 4
         %ok = extractvalue { i32, i1 } %cas, 1 ; br i1 %ok, label %init, label %chk  ; 输家回 chk
  init:  %rv = call <T> @init() ; store payload @+8 ; store atomic i32 2, ptr %p release ; br done
  load:  （标量：load atomic <T> acquire；聚合：fence acquire + load <T>） ; br done
  done:  %res = phi <T> [ %rv, %init ], [ %lv, %load ]
  ```
  - **0=Uninit、1=InProgress、2=Done**；**CAS(0→1, acq_rel) 唯一赢家**；**输家 / 见 InProgress(1) → 自旋重读 state 直到 Done(2)**；Done 后读 payload（acquire/等价）；init 完成 → store payload → **release store Done(2)**。S3 序：CAS acq_rel + payload acquire 读 + release 发布。
  - **M1 现为「非竞争验收 + 状态机竞争安全设计」**：单线程行为不变（runs-once 测试仍过）；竞争下由 CAS 保证仅一个 init 赢家（**未做多核/真竞争实测**；QEMU/多核验证仍待）。
- **测试**：`gl04c_m1_call_once` 增 IR 断言 `cmpxchg ptr` + `i32 0, i32 1 acq_rel acquire`（OC-2 状态机）；既有 runs-once（原子计数）、tuple/struct 聚合、IR 断言全部仍过。
- **实测（`%TEMP%\b14r29`；`-O0/-O2/-O3/-Os` exit 0）**：`static O: Once<u64> = once_new()`；`call_once(&*O, init)` 两次 → 7/7；IR：`icmp eq i32 ..., 2` → `load`；`icmp eq i32 ..., 0` → `cmpxchg ptr %t1, i32 0, i32 1 acq_rel acquire` → `call i64 @l.init()` → `store atomic i32 2 ... release` → `phi i64`（每站点完整状态机）。
- **验证**：`const_static` **19 passed**（13 个 M1 测试）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info；sha `ac14aa5f…` 未变）；tests **1984** 不变；evidence OK（**129/1988/6/1982/1984**）；borrow 179；矩阵 129；R-12 11/11（`AADCC60594F1B8FA`）。

## 2. 未做 / 边界（M1 仍进行中；不关闭 GL-04c）
- **真竞争/多核验证**：`call_once` 状态机已按 OC-2 设计（CAS 赢家/InProgress/输家自旋）；**未做多核/多线程/QEMU 真竞争实测**（当前单线程 x86_64 探针；不称多核安全）。init panic → 状态留 InProgress（等待者自旋死锁；OC-5 设计语义）——未单独测。
- **`once_get(&ONCE) -> Option<T>`**：未实现——缺 Option 语言类型（待 Lead/task-147 决策）；OC-4「ISR 仅 once_get 允许」当前无 once_get 可放行。
- **CS↔SpinLock 不嵌套**（SL-6/CS）：未接（无 CS 内建/效果）；`spin_lock` 内 CS 等未实现。
- **OC-3 近似（R27）**：Rvalue allowlist 外一律副作用（保守）；print/format/CS/static mut 单独负例未测（分类在代码）；一般 borrow 边界（P-384）；SL-2 本地 lock 已强制（R23）。
- **OC-6/OC-7**：Send/Sync ⇔ T:Send 已在 R9（无新测）；无分配/无隐藏锁已由 R24–R29 IR 反映（CallOnce 无 alloc；未做性能数字）。
- 不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、**R15–R26 → success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；**R27 `cd032b6d`、R28 `089d5516` in_progress（上轮 push）**；R29 本轮 push 触发；R5–R7、R22 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R29 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-codegen-llvm/src/emit.rs`（CallOnce 状态机：chk/try/casblk/init/load/done + CAS 0→1）、`crates/lanc/tests/const_static.rs`（IR 断言 cmpxchg）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R30+）**：回填 R27–R29 CI；`once_get`/Option 决策；CS↔SpinLock 不嵌套（若 CS 可用）；多核/QEMU 真竞争验证（如可行）；OC-5/6/7 单测；锁窗口全量门。
