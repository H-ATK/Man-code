# GL-04c M1 退出标准对照审计（v2 §9；B15-R6 mainline 自审，非验收）——**8 项逐条：多数实现/测试已落；❌ QEMU 单核 4 O 运行未做、asm 断言未做、verify/independent/全量门/CI 4/4 未完成 → 不能称 M1 完成/关闭 GL-04c**

> **性质**：mainline 自审（B15-R6，2026-12-29）；**不是验收/不代签**；最终以 Lead/task-147 独立 verify 为准。依据：`gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md`（v2）§9「M1 退出标准」8 项；状态矩阵 v3 + B15-R1 OC-5 更新；B14 终稿。**当前 B15 6/40；tests 1996；miscompile 72/72；矩阵 129；borrow 179；R-12 11/11；clean 0/40（B14）、B15 0/5；CI 未全绿；IR-83 OPEN；GL-04c 🟡 不关闭。**

## 1. §9 八项逐条（✅ 已满足 / ⚠ 部分 / ❌ 未满足）
| # | v2 §9 要求（摘要） | 状态 | 证据 / 缺口 |
|---|---|---|---|
| 1 | **O6 spikes S1/S2/S3 通过**（证据入 task-147 报告；失败停报） | ✅（mainline 自评） | `gl-04c-m1-spike-s1-fn-item-2026-12-28.md`、`-s2-static-const-`、`-s3-llvm-atomic-`（R5–R7；三项结论“前置完成；条件均通过”）；**入 task-147 报告/Lead 验收** 待做（非本线） |
| 2 | **API/RAII/非竞争行为**：`SpinLock`（spin_new/spin_lock/*g copy 读写/drop/早返回/static）与 `Once`（once_new/call_once/once_get）；无 spin_try_lock/once_is_done；白名单 T；**4 O 级 x86_64 QEMU 单核非竞争运行值一致**；不宣称互斥/HB/多核 | ⚠ | API/RAII/非竞争：**已落且 host `--run` 4 O 一致**（const_static 23 passed；探针 R18–R34）；`once_get` R33/R34；无 spin_try_lock/once_is_done（按 v2 删）；白名单 ✓（`gl04c_m1_type_skeleton` 负例）。**❌ 缺口：QEMU 单核 4 O 运行未做**——所有 M1 运行证据均为 **host（Windows x86_64）`lanc --run`**；`scripts\manual-qemu-verify.ps1` 存在但 **M1 示例未接入 QEMU guest**；需 Lead 定 harness（M1 要求 QEMU 单核非竞争；多核/SMP 属 M2+） |
| 3 | **静态契约全部有测试**：SL-1..9/OC-1..7；白名单正负例（`&i64`/`&'static`/`fn()`/带引用元组等）；guard !Copy/!Send/!Sync；static Sync；借用/移动/RAII/早返回；SL-6 强制静态重入/嵌套；guard 内禁任何调用/分配/嵌套/CS（O3，无纯 helper 例外）；ISR 禁 spin_lock/call_once、仅 once_get；init 直接函数项/效果/不可重入；CS 不嵌套；**负例证明拒绝而非挂起** | ⚠→✅（近似） | 17 个 `gl04c_m1_*` 测试：白名单（`type_skeleton`：String/ref/fn/带引用元组等拒；`constructors`：`&i64`/`*mut u8` 拒）；guard !Copy/!Send/!Sync（l-types 类型矩阵 ALL_KINDS / `send_sync`；`move_borrow`）；SL-6（R19/R20/R30）；guard 内禁调用/分配/嵌套/CS（R19 SL-3，含 helper/print/assert 类拒；无纯 helper 例外；`sl3_guard_no_call`）；ISR（R28 + R33 once_get）；init（R24/R25/R27/R32/R33）；CS（R30）；负例皆 `--check` 拒绝（不挂起）。**缺口/近似**：`E-STATIC-NOT-SYNC` 因 T 白名单要求 Send 不可达（无专门负例）；static Sync 由既有 static 检查+白名单覆盖（未专门负例）；guard 内纯 helper/分配逐项负例未逐一列举（R19 已含调用/分配/嵌套/CS 类）；`&*g`/`&mut *g` 禁（R31） |
| 4 | **IR/代码生成**：S3 CAS 序/payload 非投机读/不优化原子证据；`--emit-ir`/**asm 断言（x86_64）**；不引入 malloc/隐藏锁/隐藏分配 | ⚠ | **IR 断言有**：R24 `cmpxchg ptr … acq_rel acquire`/`phi`；R26 聚合 `fence acquire`；R29 状态机 `cmpxchg`/`icmp eq i32 …,2`；R30 guard drop `store atomic i32 0 release`；R33 once_get `icmp eq i32`/`load atomic i64`；R34 `fence acquire`/tag store；R14/17 static `internal global`；无 malloc/隐藏锁（IR/设计）。**❌ 缺口：asm 断言（x86_64）未做**（仅 IR；`lanc` 是否提供 `--emit-asm`/objdump 需确认或由 verify 做） |
| 5 | **回归**：既有 1939 tests / borrow 179 / 矩阵 129 / miscompile 32/32 / R-12 不回归（以实际基线为准）；无新 IR/P0；IR-83 OPEN | ✅（按当时基线） | B13 终 1963 → B14 终 **1992** → B15-R5 **1996**；`const_static` 23；`miscompile_probes` 56→**72/72**（+16）；矩阵 **129** 行（不变；summary r117–r127）；borrow **179**；R-12 **11/11**（`AADCC60594F1B8FA`）；evidence OK（129/2000/6/1994/1996）；**无新 IR/P0 族**；IR-83 OPEN |
| 6 | **文档/BI**：23 章（SYN-4/SYN-6/§9 等）与 03/18/教程/手册按 Lead 批准范围同步（本线不擅改）；v2 与实现一致；R7/O8 已补（§11）；诊断/BI 名称经 Lead/主线确认（不注册） | ⚠ | **本线已做**：`设计文档/18` §7 + `gl-07-bi-index-2026-12-27.json` 已 Sync（R33 once_get；sha **`58cd568f…`**；CheckOnly PASS）；B14 台账/终稿/P-375..P-411/21/17/三环/报告；诊断复用既有码（E-UNSUPPORTED/E-TYPE-MISMATCH/E-BORROW-CONFLICT/E-ISR-BLOCKING/E-ASSIGN-IMMUTABLE/E-USE-AFTER-MOVE/E-CALL-ARITY/E-INFER-AMBIGUOUS），**未注册新诊断/BI 名**。**待 Lead**：23 章/03/教程/手册按批准范围同步（本线不擅改）；v2 与实现一致性复核（含 `&*g` 禁、once_get、CS↔SpinLock、OC-5 口径）由 Lead/独立审阅 |
| 7 | **验收链**：`verify` + `independent` + 全量门 + CI（4/4 success；代码/fix 不 skip）按 B13 口径；clean 以成功 attempt/head 为准；M1 不自动关闭 GL-04c | ❌（未完成） | **全量门未跑**（`ai-write.lock` 句柄被占；B14 clean 0/40；B15 0/5）；**CI 未全绿**：R10–R14 failure（BI 漂移；保留）、**R35 主 `1336f02f` failure（探针缺失；补 `19b3afc2` success 已验证修复）**、R27/R29/R36/R38/R39/B15-R2/R3/R4/R5 仍 in_progress（Windows 排队）；**task-147 verify / independent 未做**（非本线）；`-O0/-O2/-O3/-Os` host 4 O 已测；CI 4/4 待回填 |
| 8 | **明确不能验证/不宣称（O5）**：M1 无竞争路径（单核+无线程+ISR 禁 spin_lock/call_once+SL-6 禁重入）→ **不能验证互斥、HB、自旋竞争、多核/弱序**；锁正确性需 contention harness（M2；`-smp 2`/host 并发，Lead 定）；M1 完成≠锁正确性/安全/GL-04c 关闭 | ✅（声明在案） | 矩阵 v3/v4、B14 终稿、各轮报告均明示“**不称安全/多核/互斥/HB**”；R29 状态机按 OC-2 设计但**未多核实测**（M1 不做）；**OC-5**：R1 探测（init 除零→panic→挂起；非 Ub；非 cargo 测试）；`-smp`/litmus/ARM = M2+（v2 §10） |

## 2. 结论（mainline 自审）
- **已满足（自评）**：§9-1 spikes（待 Lead 验收入报告）、§9-5 回归不回归、§9-8 非宣称边界；§9-3 静态契约**近似满足**（见上缺口）；§9-2 API/非竞争 host 4 O 满足但 **QEMU 单核未做**；§9-4 IR 断言满足但 **asm 未做**；§9-6 本线 BI/18/文档已做、23 章等待 Lead。
- **未满足（M1 退出硬缺口）**：**QEMU 单核 4 O 运行（§9-2）**、**asm 断言（§9-4）**、**verify + independent + 全量门 + CI 4/4（§9-7）**；以及 §9-6 的 Lead 文档同步/复核。
- **因此：M1 尚未达到退出标准；不称 M1 完成；不关闭 GL-04c；不称安全/多核/互斥/HB；不写 1.0 就绪。** `once_get`/OC-4/OC-5 等实现覆盖已大幅推进（矩阵 v3 + R33/R34 + B15-R1），但**验收链与 QEMU/asm 证据仍缺**。

## 3. 建议下一步（B15-R7+ / Lead）
1. **QEMU 单核非竞争 4 O 运行**：把 M1 示例（`spin_lock`/`*g` 读写/`call_once`/`once_get`/聚合 T）接入 `scripts\manual-qemu-verify.ps1` 或专门 harness；4 O 级运行值一致；**不**做 `-smp`/多核（M2+）。
2. **asm 断言（x86_64）**：确认 `lanc` 是否可 `--emit-asm`/对象反汇编；断言 `lock cmpxchg`、`mov` acquire/release、guard drop `mov … 0` 等；或由 verify 独立做。
3. **CI/门**：回填 B15 in_progress；待锁可用跑 `scripts\check.cmd`；确认 `19b3afc2` success（已确认）后 R35 主 failure 保留；目标 CI 4/4 success 以成功 attempt/head 计。
4. **Lead/task-147**：verify + independent 验收；23 章/03/教程/手册同步；M1 结论与是否关闭 GL-04c（仍不自动关）。
5. **OC-5**：R1 探测已录（挂起/fail-stop）；是否需 cargo 化（如超时断言）由 Lead 定（挂起测试不宜入 cargo）。
6. **SL-2 一般 borrow（P-384）**、性能数字、E-STATIC-NOT-SYNC 负例：留 Lead 决策/M2。

## 4. 引用
- `gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md`（v2 §9/§10）；`gl-04c-m1-acceptance-status-v3-2026-12-29.md`（矩阵 v3）+ R33/B15-R1 更新；`b14-final-2026-12-29.md`；B15 台账 R1–R6；`b15-r1-gl04c-m1-oc5-probe-2026-12-29.md`；`KNOWN_PITFALLS.md` P-375..P-412；`设计文档/18` §7 + `gl-07-bi-index-2026-12-27.json`（`58cd568f…`）。

## B15-R7 更新（2026-12-29）——**§9-2 QEMU 单核非竞争 4 O：✅ 已补（缺口关闭）**
- 新测试 `crates/lanc/tests/gl04c_m1_qemu.rs::gl04c_m1_qemu_single_core_4_opt_levels`：`lanc --freestanding` M1 示例内核在 **QEMU x86_64（不传 `-smp` → 单核）** 运行；`-O0/-O2/-O3/-Os` 四档串口 **`BLK`** 一致（7 项断言：once_get 前 None；spin_lock 读 0 写 5 早返回；call_once init=7 标量；once_get Some(7)；call_once 聚合 `(3,4)`；once_get 聚合求和 7；t.0=3/t.1=4）。实跑：`GL04C_M1_QEMU_SINGLE_CORE serial=BLK opt_levels=4`（22.28s）。
- **§9-2 更新为 ✅**（QEMU 单核非竞争 4 O 补上；host 4 O 证据保留）；**§9-4 asm 断言仍 ❌**（`lanc --emit-asm` 可用；未做断言）；**§9-7 verify+independent+全量门+CI 4/4 仍 ❌**；§9-6 Lead 文档同步/复核仍待；其余不变。
- **结论不变：M1 未达退出标准（asm、verify/gate/CI）；不称 M1 完成/安全/多核；不关闭 GL-04c；不写 1.0 就绪。**
- 排障（非编译器缺陷）：动态 `outb %al` 的 inline asm 未声明 clobber（v1 asm 仅 in/out）致 `-O2+` 测试内核活值被破坏/`outb %r9b` 非法 → 改固定立即数 + 内核内比较只输出 `K/F`；**不登记 FN/P0**。详见 `b15-r7-gl04c-m1-qemu-single-core-2026-12-29.md`。

## B15-R8 更新（2026-12-29）——**§9-4 asm 断言（x86_64）：✅ 已补（缺口关闭）**
- 新测试 `crates/lanc/tests/gl04c_m1_asm.rs::gl04c_m1_asm_x86_64_atomic_evidence`：`lanc --target x86_64-unknown-none --emit-asm`（4 O；与宿主架构无关）；断言：`lock cmpxchgl`（L/O/T 三处 CAS）四档皆有；聚合 `#MEMBARRIER` ≥2；无 `lfence`/`sfence`；无 `malloc`/`calloc`/`pthread`；`-O2/-O3/-Os`：`movl $0, L(%rip)`（guard drop release）、`movl $2, O(%rip)`/`T(%rip)`（Done）、`L+8(%rip)`（payload）、`l.init`。
- 实跑：`GL04C_M1_ASM_X86_64 -O0:… -O2:… -O3:… -Os:…`（1 passed；1.43s）。
- **§9-4 → ✅**（IR 断言 + asm 断言齐）；**§9-2 ✅（R7）**；**仅剩 §9-7 verify+independent+全量门+CI 4/4 ❌**；§9-6 Lead 文档同步/复核待。
- **结论不变：M1 未达退出标准（验收链）；不称 M1 完成/安全/多核；不关闭 GL-04c；不写 1.0 就绪。**
