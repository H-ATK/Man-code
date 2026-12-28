# 独立评审 task-174：B14 R1–R8（HashMap 批 41–44；GL-04c M1 spikes S1–S3；R8 原子内建）+ M1“可进入”就绪边界（只读；无付费；2026-12-28 12:3x）

> 角色：独立评审 AI `independent-review`（task-174；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭/不发布/P0 不 waiver/L2/不预判 clean/v57；无付费（$0）**；不抢 B14 门；未跑全量门/未触发 CI。**R9+ 不写/不审**（B14 8/40 快照；R9+ 不在本报告）。
> **快照**：HEAD `bc9f0ef6`（D420）；**B14 8/40**（R1–R4 HashMaps；R5–R7 spikes；R8 atomics）；B14 非 B13/B12/B11/B10/B9；B13 40/40 自停、clean 0/40；B9 clean 36/40；GL-07 CLOSED（F1；1/3）；GL-05/06 0/2；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；D398 待用户。
> **结论（要点）**：
> 1. **B14 R1–R8 一致、计数/探针吻合；无新 FN/P0/新 IR；0 正向过度声明**。R1 `ac5ed915`（HashMap 基础；57/57；1964）；R2 `bb44c460`（进阶 7 形；58/58；1965）；R3 `0388b557`（综合/边界 7 形；59/59；1966）；R4 `98671d47`（收尾/边界 7 形；60/60；1967）；R5 `1cfb1317` 仅 S1、R6 `6ea58848` 仅 S2、R7 `683378e5` 仅 S3（docs-only；各条件通过；未实现 SpinLock/Once）；R8 `5a86e690`（批 45 原子内建 7 形×4 O；**61/61**；tests **1968**；evidence 129/1972/6/1966/1968；矩阵 129 不变；borrow 179；R-12 `AADCC60594F1B8FA`；binary 未变）。**我独立重跑 b14r1–b14r4 + b14r8 共 34 探针全部 rc0 且值与报告一致**；R8 树 `miscompile_probes` `#[test]`=**61**；`git diff 5697b1ba..5a86e690 -- crates/ ':!crates/lanc/tests'` 空（R1–R8 无编译器改动）。
> 2. **“S1–S3 前置完成 → task-147 M1 实现可进入”**：**作为“M1 实现可启动”成立（有明确限度）**——三项 spike 均**条件通过**，回答了 v2 §6 的 S1/S2/S3 先决问题；**不等于 M1 通过/可验收/已验证/安全证明**：**SpinLock/Once 尚未实现**（R8 原子内建只是既有内建的测试基线，非实现）；**M1 仅非竞争验收**（无竞争/无并发；互斥/HB/多核/弱序/contention→M2）；**S1 的 FnRef 路径未穷尽、S2 需内置泛型+Sync+零初始化状态门控、S3 实现期必须 atomic acquire/volatile 读 payload**；**条件未落实现即不能称完成**；**task-147 M1 退出条件远未满足**；**GL-04c 未关闭**。
> 3. **CI**：R1 `52221082227`、R2 `52221843220`、R3 `52222544493`、**R4 `52223316315` 均 att1 success 4/4**（R4 已由 in_progress→success 确认）；**R8 `52224897189` att1 in_progress**（待回填）；R5–R7 docs-only skip；**B14 clean 0/8 未证**（全量门未跑；R8 时锁 busy task-170；D420 锁已释放但 **B14 全量门仍未跑**）；**不称 clean**。
> 4. **残余 O1–O8**：B14 clean 0/8/无全量门/task-173 verify 待；M1 条件通过≠证明（S1/S2/S3 条件+未实现）；R9+ 不写；evidence commit `683378e5`（R7）而 totals 1968（R8）→ 记录滞后；R8 CI in_progress；残余 GAP-03 2/GAP-07/GAP-25/FP 2/FP-STRUCT 1/FN-DIFF 3、IR-83 OPEN、GL-04a/GL-04c、GL-04c M1 task-147 未完成（R9+ 不写）、GL-11j→GAP-07/GL-04d→GL-04c M1、GL-05/06 0/2、Gate-L NOT_PASSED、1.0 未完成、D398 待用户；HashMap 仅 i64/i64、atomics 单线程；D420：Ubuntu strict air-gap ENV/未完成、Debian ENV。

## 1. B14 R1–R8 核对表

| 轮 | 提交 | 内容/计数 | tests | CI（实查 12:3x） | 探针 |
|---|---|---|---|---|---|
| R1 | `ac5ed915` | HashMap 基础 6 形×4 O；57/57；values 130/31/30/200/60/170 | 1964 | `52221082227` **4/4 success** | `b14r1` 6/6 |
| R2 | `bb44c460` | HashMap 进阶 7 形×4 O；58/58；66/75/70/200/110/30/62 | 1965 | `52221843220` **4/4 success** | `b14r2` 7/7 |
| R3 | `0388b557` | HashMap 综合/边界 7 形×4 O；59/59；44/4/90/31/7/44/200 | 1966 | `52222544493` **4/4 success** | `b14r3` 7/7 |
| R4 | `98671d47` | HashMap 收尾/边界 7 形×4 O；60/60；160/250/59/10/135/120/44 | 1967 | `52223316315` **4/4 success**（已落） | `b14r4` 7/7 |
| R5 | `1cfb1317` | GL-04c M1 spike **S1**（只读）；条件通过；未实现 | 1967 | docs-only skip | `gl-04c-m1-spike-s1/` |
| R6 | `6ea58848` | GL-04c M1 spike **S2**（只读）；条件通过；未实现 | 1967 | docs-only skip | `gl-04c-m1-spike-s2/` |
| R7 | `683378e5` | GL-04c M1 spike **S3**（只读）；条件通过；未实现；写“前置完成→M1 实现可进入” | 1967 | docs-only skip | `gl-04c-m1-spike-s3/` |
| R8 | `5a86e690` | 批 45 原子内建 7 形×4 O；**61/61**；42/25/16/10/13/77/4；tests **1968**；GL-04c M1 基线 | 1968 | `52224897189` **in_progress** | `b14r8` 7/7 |

- **独立复测**（R27 构建 = R9 二进制 `AADCC60594F1B8FA`；R1–R8 无编译器改动；未改仓库/未抢门）：`b14r1` 130/31/30/200/60/170；`b14r2` 66/75/70/200/110/30/62；`b14r3` 44/4/90/31/7/44/200；`b14r4` 160/250/59/10/135/120/44；`b14r8` 42/25/16/10/13/77/4——**34/34 rc0 全吻合**。
- **计数**：R8 树 `#[test]`=61；tests 1968；evidence **129/1972/6/1966/1968**（`commit=683378e5`/R7；totals 已 R8 → commit 滞后，R8 报告已写 evidence OK）；矩阵 129 不变（无新行/FP/FN）；borrow 179；R-12 `AADCC…`；binary 不变；R1–R8 非测试 diff 空；B14 8/40（非 B13/B12/B11/B10/B9）。
- **HashMap 记录（R1–R4）**：HashMap 仅 `i64` 键/值；缺键 `hashmap_get`=有定义失败/panic（本批不取）；`remove` 返回 bool；`get_or_insert` 不覆盖；`entries` for 解构/`keys`/`values` 可用；HashMap 返回/按值传参/增长/reserve/自动 Drop/负大键均 4 O 级覆盖；**非穷尽**；无新 FP/P0。
- **R8 原子**：现有内建 `atomic_load/store/fetch_add/xchg/cmpxchg_u64/u32`（order 0–4；cmpxchg 返回旧值）；`static mut`+`unsafe`；7 形×4 O；**单线程**；**只是 M1 基线测试**，不改编译器、不是 SpinLock/Once 实现。

## 2. “S1–S3 前置完成 → M1 实现可进入”：成立与限度

**成立的部分（可进入实现）**：v2 规格 §6 要求 S1→S2→S3 作为 M1 实现先决；三报告分别给出**条件通过**的可行性结论，Lead D420 记“条件通过后可进入”；task-147 M1 **实现可以启动**（R9+ 不在本审计范围）：S1 证明 HIR 实参层可区分直接函数项/闭包/extern/间接；S2 证明 const eval/static 聚合/const fn 可支撑常量初始化，且指出必须走内置泛型类型/零初始化+状态门控；S3 证明现有 atomic lowering 的 `cmpxchg order=3 = acq_rel acquire`、acquire load/release store 可发、4 O IR/运行一致、x86_64 `lock cmpxchg` 保留。**作为“可开始实现”的入口条件，成立**。

**限度（不是“M1 完成/通过/已验证/安全证明”）**：
- **均“条件通过”，非无条件通过/非证明**；conditions 必须落进实现/测试/verify，任一不满足→停报（v2 §6；不得静默降级/绕过）：
  - **S1**：只能在 HIR 实参层白名单 `FnRef(FnId)` 且 `!is_decl`（abi 无）；类型层/MIR 不可区分；**未穷尽 FnRef 产出路径**（方法名/关联函数值等需逐路径断言）；**未实现 call_once，未验证负例诊断**。
  - **S2**：`SpinLock<T>`/`Once<T>` 必须是**内置泛型类型**（用户泛型未实现）；需 builtin const 初始化器、`Sync` 分类（static 检查）、隐藏布局（锁字/状态字+payload；无 MaybeUninit/无 static 无初值→零初始化+状态门控）；**未实现隐藏布局/实际 size/align/IR**；Send/Sync 自动分类、guard RAII release、SL-6 重入、no_alloc/ISR/CS 交互均实现期。
  - **S3**：仅**模拟**（现有 `static mut`+`unsafe` 原子内建），**未实现 Once 隐藏布局/真实 payload 读**；**实现期必须用 atomic acquire/volatile 读 payload**（普通 load 可被 LLVM 提升/投机）；CAS failure 序已满足；x86_64 TSO 降级正确；**未做 `-smp 2`/litmus/ARM QEMU**（M2）；不称弱序/多核安全。
- **M1 退出条件未满足**（v2 §9）：需 O6 spikes 通过 + API/RAII/非竞争行为 + 负例/诊断 + 4 O 级运行 + IR/指令等；**目前无任何 SpinLock/Once 实现、无 M1 验收**；**GL-04c 未关闭**；M1 验收**仅非竞争**（无竞争/无并发；互斥/HB/多核/弱序/contention→M2）；**不称安全**。
- **R8 原子基线**：为 M1 提供现有内建 4 O 级运行基线；**不等于** M1 实现/证明；单线程、非竞态。
- **结论**：**“实现可进入”成立；“M1 已就绪/可验收/前置全部验证/安全”不成立**；建议后续措辞统一为“**S1–S3 条件通过；M1 实现可启动（非完成/非验证/非证明）；GL-04c 未关闭**”；不得把 R8 原子内建或 spikes 写成“SpinLock/Once 已实现/已验证”。

## 3. CI / clean / verify / 过度声明

- **CI**：R1–R3 4/4 success；**R4 `52223316315` 已 success 4/4**（R8 报告时 in_progress；现确认）；**R8 `52224897189` in_progress**（未绿）；R5–R7 docs-only skip；No R9+。**R1–R4 4/4；R8 待**。
- **B14 clean 0/8 未证**：R8 时 `ai-write.lock` 被 task-170 占用→全量门未跑；**D420 已释放锁（我查 lock 为空）**，但**B14 全量门仍未跑**；**不称 clean；不预判**；待锁窗口/verify（task-173）。
- **verify**：task-173（B14 R1–R8 批次核验）待；本报告为独立审计（非 verify/非签核）；R5–R7 docs-only self-audit 非 verify；**无 B14 verify/clean**。
- **D420**：task-170 Ubuntu strict air-gap=ENV/未完成、Debian ENV；D398 待用户；与 B14 独立；不关 GL-01/GL-10/Gate-L；不称 clean。
- **过度声明**：我扫描 R1–R8 报告/台账/D420：均“4 O 级；不写成已验证/无错编译保证；单线程；不称安全/多核；不关闭 GL-04c/IR；不称 clean；B14 非 B9”；**0 正向过度声明**。唯一需注意：**“前置完成”是“条件通过后实现可进入”，不是“前置全部验证通过/可验收”**（见 §2；建议措辞收紧）；`evidence OK` 在 commit 滞后下仍是真（文件 totals 已 R8，commit 采 R7）；不构成过度声明但记录待对齐。

## 4. 残余/风险（O1–O8）
- **O1（高；clean/verify）**：B14 clean **0/8 未证**；全量门未跑（R8 时 task-170 占锁；D420 锁已释放，仍无 B14 门）；task-173 verify 待；不称 clean/不预判；B14 8/40（连续制；非 B13/B12/B11/B10/B9）。
- **O2（高；M1 条件/证明）**：S1/S2/S3 **条件通过非证明**；S1 路径未穷尽；S2 内置泛型/布局/Sync/零初始化；S3 payload 必须 atomic acquire/volatile、仅 x86_64 单核；**SpinLock/Once 未实现**；M1 仅非竞争验收；M2 未做；不称安全/多核；GL-04c 未关；**实现期条件必须编码进测试/verify**。
- **O3（中；R9+ 不写）**：本报告仅 R1–R8；**R9+ 不写/不审**；B14 8/40 快照；R9+ 工作树/后续结果不在结论内；不预判。
- **O4（低；evidence 记录）**：evidence `commit=683378e5`（R7）而 totals 1968/1972…（R8）→ commit 滞后；R8 报告写 evidence OK；task-151 式记录对齐待；不称 clean。
- **O5（中；CI）**：R8 `52224897189` in_progress；R1–R4 4/4；R5–R7 skip；**R8 未回填**；不预判；B14 clean 0/8。
- **O6（中；残余范围）**：无新 FN/P0/新 IR；GAP-03 2/GAP-07/GAP-25/FP 2/FP-STRUCT 1/FN-DIFF 3 仍开；IR-83 OPEN；GL-04a/GL-04c 未完成；GL-04c M1 task-147 未完成（S1–S3 条件通过后实现可启动；R9+ 不写）；GL-11j→GAP-07/GL-04d→GL-04c M1；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；task-170 Ubuntu strict air-gap ENV/Debian ENV；外部审计待。
- **O7（低；覆盖边界）**：HashMap 仅 i64/i64；缺键=get 有定义失败；atomics 单线程/`static mut`+unsafe；O 级 4 档非穷尽；`b14r4` 7 形（P5 缺省）；非内存模型/竞态证明。
- **O8（低；成本/范围）**：无付费（$0；本地探针/读档/API；未触发 CI/VM/门/锁）；未抢 B14 门；B14 非 B9；不发布/P0 不 waiver/L2；不预判 clean/v57。

## 5. 状态/限制
- **状态**：B14 8/40（R1–R4 HashMap；R5–R7 spikes 条件通过；R8 atomics 61/61；tests 1968；evidence 129/1972/6/1966/1968；矩阵 129；borrow 179；R-12 AADCC）；B14 clean 0/8 未证；task-173 verify 待；B13 40/40 自停、clean 0/40；B10 28/B11 6/B12 1 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；D398 待用户；无付费；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
- **证据**：B14 R1–R8 报告/台账；GL-04c M1 v2 规格 + S1/S2/S3 报告/探针；D419/D420；R8 树计数/非测试 diff；独立 34 探针复测；CI API；evidence；task-170 报告（D420）。
- **限制**：非 formal verify（task-173 待）；未跑全量门；R9+ 不写/不审；reads-only R1–R8；不预判 clean。
