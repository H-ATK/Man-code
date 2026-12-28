# B15-R8（B15 第八轮；**GL-04c M1 §9-4：x86_64 asm 断言**——新测试 `gl04c_m1_asm`）——`lock cmpxchgl` CAS（L/O/T 三处）、guard drop `movl $0, L(%rip)` release store、`movl $2, O/T(%rip)` state=Done、`L+8(%rip)` payload、聚合 fence `#MEMBARRIER`（≥2）、无 `lfence`/`sfence`/`malloc`/`pthread`；`-O0/-O2/-O3/-Os` 四档；tests **1998**（evidence 2002）；**§9-4 asm 缺口关闭**；**仅剩 verify+independent+全量门+CI 4/4 → M1 未达退出标准**；不关闭 GL-04c——2026-12-29

> **状态（B15-R8，2026-12-29 19:3x 起）**：**B15 第八轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；审计 R6）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 §9-4：x86_64 asm 断言；§9-4 缺口）
- **新测试文件 `crates/lanc/tests/gl04c_m1_asm.rs`**（`gl04c_m1_asm_x86_64_atomic_evidence`）：对 M1 示例（`spin_lock` 读/写/早返回 + `call_once` 标量 + `once_get` 标量 + `call_once` 聚合 `(i64,i64)` + `once_get` 聚合 + init）用 **`lanc --target x86_64-unknown-none --emit-asm`** 产 asm（与宿主架构无关；ARM CI 也测同一 x86_64 目标）；`-O0/-O2/-O3/-Os` 四档。
- **断言（x86_64 指令落地证据）**：
  1. **原子 CAS**：`lock cmpxchgl`（`spin_lock` 取锁；`call_once` 状态机）四档皆有；
  2. **聚合 fence**：`#MEMBARRIER`（LLVM x86 的 fence 记号）**≥2** 处（聚合 `once_get` + 聚合 `call_once`）；四档皆 2；
  3. **TSO 正确性**：**不得出现 `lfence`/`sfence`**（13 章旧表错误；同 `atomics.rs`）；
  4. **无隐藏分配/隐藏锁**：asm 无 `malloc`/`calloc`/`pthread`；
  5. init 被引用（`l.init`）；
  6. `-O2/-O3/-Os` 符号级落点：**guard drop → `movl $0, L(%rip)`**（release store；TSO 下普通 mov）；**`call_once` 完成 → `movl $2, O(%rip)` / `T(%rip)`**；**payload → `L+8(%rip)`**；**CAS → `L(%rip)`/`O(%rip)`/`T(%rip)` 三处**。
- **实跑**（`--nocapture`）：`GL04C_M1_ASM_X86_64 -O0:lock_cmpxchg=Y,fence=2,lfence=0,sym=false -O2:…sym=true -O3:… -Os:…`；`test result: ok. 1 passed; … finished in 1.43s`。
- **边界**：x86_64 指令落地（不是弱序/多核证据）；**不验证互斥/HB/竞争/多核/弱序**；`-O0` 走 GOT/符号引用，符号级 RIP 断言仅 `-O2/-O3/-Os`；**不称安全/多核/GL-04c 关闭**。
- 计数：tests 1997→**1998**（新测试 1）；evidence OK（bins **131**；快照 tests=2002 ignored=6 cargo-passed=1996 门预期=1998）；clippy **0**；contract-bi **PASS**；miscompile 72/72；矩阵 129；borrow 179；R-12 11/11 不变。

## 2. M1 退出标准审计更新（§9；audit/matrix v3 追加 R8 更新）
- **§9-4 asm 断言：✅ 已补（本轮）**——此前缺口关闭（IR 断言 + asm 断言齐）。
- **§9-2 QEMU 单核 4 O：✅（R7）**；**§9-3 静态契约近似**；**§9-5 回归 ✅**；**§9-8 O5 ✅**；**§9-6 本线 BI/18 Sync；23 章/03/教程/手册待 Lead**。
- **仅剩硬缺口：§9-7 verify + independent + 全量门 + CI 4/4 未完成**（全量门未跑锁被占；CI：R10–R14 failure、R35 主 1336f02f failure 保留；R27/R29/R38/B15-R2–R5/R7 in_progress；task-147 verify/independent 未做）。
- **结论：M1 仍未达退出标准（验收链）；不称 M1 完成/安全/多核；不关闭 GL-04c；不写 1.0 就绪。** 下一步：回填 CI；锁窗口全量门；Lead/task-147 verify/independent；23 章/文档同步。

## 3. CI / 门 / 锁（本轮查询）
- **新确认 success：R39 `bc359746`**；success 合计：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R39 `bc359746`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；已由补提交 success 验证修复；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、R38 `9bd2a952`、B15-R2 `a80b29cb`、B15-R3 `19b0e8d7`、B15-R4 `a5f44d70`、B15-R5 `2c1159d0`、B15-R7 `460a9739`；R37/R40/B15-R1/R6 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 0/8；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮改动：`crates/lanc/tests/gl04c_m1_asm.rs`（新，1 测试）、`docs/l9.5/evidence-counts.json`、报告/审计更新/B15 台账 R8/P-414/21 §650/17/三环/AGENTS/HANDOFF/manifest；单次推送（含测试）；D363/D365；D367 public 免费。
- 不动 IR-83（OPEN）；不新开 IR/P0；不关闭 GL-04c；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA`）。
- **下一步（B15-R9+）**：回填 CI（R27/R29/R38/B15-R2–R5/R7 in_progress）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 57+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
