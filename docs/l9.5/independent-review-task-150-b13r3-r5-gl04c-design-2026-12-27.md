# 独立评审 task-150：B13 R3–R5 续审 + task-146 GL-04c M1 设计草案 + Lead D390 Q1–Q9 自洽/过度/遗漏 + D391 A61–A65 + R7（只读；2026-12-27 22:0x–22:3x）

> 角色：独立评审 AI `independent-review`（task-150；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭/不发布/P0 不 waiver/L2/不预判 v57；无付费（$0）**；不抢 B13 门；未跑全量门/未触发 CI。
> **快照**：HEAD `d610e041`（D391；origin 同）；**B13 5/40**（R3 GL-04c 评估 docs-only `b0e8d4f5`；R4 `11062e0f`；R5 `009ee1ce`；**B13 R6+ 不在范围、未写/未审**）；B10 28/40、B11 6/40、B12 1/40 停（非 B9；B9 clean 36/40 不变）；**GL-07 CLOSED（D385/D386；F1；整体 1/3；GL-05/06 0/2）**；**Gate-L NOT_PASSED；1.0 未完成；外部人工审计待**；**GL-04c 🟡 未完成、不关闭**；IR-83 OPEN。
> **结论（Lead 要的 3 项）**：
> 1. **B13 R3–R5**：**一致、无过度声明**。R3 评估（docs/research only；GL-04c 未完成/不关闭）；R4 GAP-25 批 17（Box 根字段链 drop；`miscompile 28/28`；tests 1935；矩阵 125 不变）；R5 **A65**（if/while 条件 Never→Unreachable；`miscompile 29/29`；tests 1936；矩阵 126/FIXED 24）；**我重建 R5（`009ee1ce`）独立重跑 R4/R5 探针全吻合**（G1–G4=2/3/2/5、G5 拒；N1/N2 emit-ir 含 `unreachable`、无 `load/store void`；R1=5、R2=6、R3=7）。**CI**：R3 `[skip ci]`；**R4 `52119189474` 已 success（4/4）**；**R5 `52120626222` in_progress**（快照；未绿不称 clean）；未跑全量门；**无 B13 clean**；**verify task-149 待**。
> 2. **task-146 设计草案 + D390 Q1–Q9**：**主体自洽、边界诚实（不实现/不关闭/不称安全/多核）；D390 的 Q1–Q9 与草案方向自洽**；**但 D390 决议尚未回写进草案（草案仍是“请 Lead 决策”稿）→ 实现前需 v2 实施规格**；并发现 **O1–O10 缺口**（见 §4）：**O1** `once_is_done`/`spin_try_lock` 仍在草案 M1 API/测试/OC-4，而 D390 Q4 明确→M2；**O2** Q2/SL-6：D390 已定“强制 SL-6 静态同上下文重入禁令”，草案 §2.1 仍写“可用 SL-6 规避/运行时死锁”，须改为强制；**O3** D390 Q6 写“guard 内禁调用”，草案 SL-6 允许“纯直接 helper”——口径需统一；**O4** “纯数据”须明确=Shared R16 纯数据集合（不能只 `T: Send+Copy`；`&T` 也是 Copy）；**O5** M1 **无竞争/并发路径**（单核 QEMU + 无线程 + ISR 禁 spin_lock/call_once + SL-6 禁同上下文重入）→ 只能验证 API/RAII/效果/IR/非竞争路径，**不能验证互斥/HB**（必须写入 M1 验收；如需“锁可用”证据应另设 contention harness 或留 M2）；**O6** 三项可行性 spike（`fn()->T` 直接函数项 vs fn 指针@23 SS-8；`spin_new(const)`/`once_new()` 静态常量求值/隐藏布局；LLVM Lowering 的 CAS success/failure 序、payload 非投机读、不得优化掉状态）；**O7** 无显式 M1 退出/验收清单（测试清单有；基线 1935/125 已过时）；**O8** R7 仅在 D391；b11r4 README/report 未写 Copy 内型 E-DROP-COPY；**O9** R5 CI in_progress / task-149 verify 待；**O10** 小文本不一致（§2.1 与 SL-2/SL-6；Q2/Q4/Q6 开放问仍留）。
> 3. **是否足以进 M1 实现（task-147；不代签）**：**可以进入 M1 实现作为实现基础（有条件/前置小修；不阻塞排期启动；非签核）**——D390 Q1–Q9 已定范围（Copy-only SpinLock/Once；SL-6；仅 `*g` copy；ISR 仅 once_get；blocking-effect；static const；不新开 IR/P0；no preempt B13 当前序列；task-147/多 crate）；**实现前/同时须**：①把 D390 回写为 v2 实施规格（O1–O4/O10）；②三项 spike（O6）；③补 M1 退出验收+竞争范围声明（O5/O7）；④R7 文档补（O8）；⑤verify/独立/门/CI 后仍不自动关闭 GL-04c。**M1 不是 GL-04c 关闭/安全/多核可用**；IR-83 OPEN；A61–A65 均已 D391 记录、verify pending、不写成安全/clean。
> **A61–A65/D391**：**D391（`d610e041`）已补 A61、A62–A64、A65 裁定**（GAP-03 / GL-04a FP 收窄；非新 IR/P0；不写成安全；verify pending）；A59=D382、A60=D387；**A61–A65 记录链已补全**；A65 独立复测吻合；**R7** D391 接受“保守 FP、非不安全/非 P0、接受文档化”；**技术文档仅 D391（b11r4 README/report 未写 Copy 边界）→ O8**；IR-83 OPEN；非 B9。

## 1. B13 R3–R5 核对（提交/报告/矩阵/测试/CI/独立复测）

| 项 | R3 | R4 | R5 |
|---|---|---|---|
| 提交 | `b0e8d4f5`（+`26ddcebd` handoff；docs-only） | `11062e0f` | `009ee1ce` |
| 内容 | GL-04c 语言层评估（`gl-04c-language-layer-assessment-2026-12-27.md`；未落差距/可行性分级；**不关闭 GL-04c**） | GAP-25 批 17：Box 根字段链 drop 4 形状×4 O + 1 拒；探针 `b13r3/` | **A65**：if/while 条件 Never→Unreachable（`crates/l-mir/src/lower.rs`；R80）；探针 `b13r4/` |
| 计数 | tests 1934 不变；miscompile 27/27；矩阵 125 不变；R-12 沿用；无探针 | miscompile **28/28**；tests **1935**；矩阵 **125** 不变；R-12 沿用 `F06F…` | miscompile **29/29**；tests **1936**；矩阵 **126/FIXED 24**；R-12 sha `14819B56153EBBD6`；抱 179；checks 406/1 ignored |
| CI | `[skip ci]`（无 run） | run **`52119189474` → success 4/4**（快照 22:14 实查） | run **`52120626222` → in_progress**（快照；未绿） |
| 报告边界 | “不关闭/不新开 IR/P0；no build；GL-04c 未完成” | “只增探针；不写成已验证/无错编译保证；非 B9；无 clean” | “GAP-03 FP 收窄；非新 IR/P0；不写成已验证/通用安全；待 verify；无 clean” |

- **独立复测（temp worktree `%TEMP%\ir-p34-t150-b13r5` @`009ee1ce`；不改仓库/不抢门）**：
  - R4 探针 `b13r3`：G1=**2**、G2=**3**、G3=**2**、G4=**5**；G5 拒 `E-USE-AFTER-MOVE` — 与报告一致。
  - R5 探针 `b13r4`：R1=**5**、R2=**6**、R3=**7**；N1/N2 `--emit-ir` rc0、**含 `unreachable`**、无 `load void`/`store void` — 与报告一致。
  - 未复测：if/while 的 else/嵌套/发散分支边界（报告未覆盖的扩展形状）；verify 应补。
- **一致性**：R4 报告（matrix 125/miscompile 28/tests 1935）→ R5 报告（matrix 126/FIXED 24/miscompile 29/tests 1936）与矩阵 JSON（126 行；A65=FIXED B13-R5）一致；GAP-03 仍 2（E5/E6 未变）；无新 IR/P0 声明；IR-83 OPEN；非 B9；**无未发生轮次结果**（B13-R6+ 仅见“后续”计划；本报告不写 R6+）。
- **R4/R5 CI**：R4 已绿；**R5 in_progress**（未绿，`task-151` 回填/`task-149` verify 排期）；无全量门（`ai-write.lock` busy）→ **无 B13 clean**。

## 2. A61–A65 / D391 / R7 裁定核对

- **D391（`d610e041`）已记录**：**A61**（B10-R28；GAP-03 FP 收窄/类型缺口修复；非新 P0/IR/非静默；不写成安全；verify pending）；**A62–A64**（B11-R2–R4；GL-04a FP 收窄；非新 IR/P0；不写成安全；verify pending）；**A65**（B13-R5；if/while 条件 Never→Unreachable；GAP-03 FP 收窄/类型缺口修复；非新 IR/P0；不写成安全；verify pending）；**R7**（A64 Copy 内型 `Box<i64>` `drop(*b); *b` → Man E-DROP-COPY 拒/Rust 允；**保守 FP，非不安全/非 P0，接受文档化**；旧 b11r2/R3 按 A63 改变已注）。
- **记录链**：A59=D382、A60=D387、**A61/A62–A64/A65=D391** → **已补全**；A61–A65 均 verify pending；**不写成安全/已验证/clean**；IR-83 OPEN；非 B9 — 与 task-145 R1 建议一致。
- **R7 文档缺口（O8）**：D391 已接受“文档化”，但 **b11r4 README/report 仍无 Copy 内型 / E-DROP-COPY 条目**（我 verifier 扫描：`E-DROP-COPY` 未在 b11r4 README/report；b11r2 报告只泛提“Copy 类型 E-DROP-COPY”）；建议 **task-151/verify 前补** b11r4 README（“Copy 内型 `Box<Copy>`：Man E-DROP-COPY 保守拒；Rust 复制并保留 Box；非不安全；verify 应记录”），并在 task-149 verify 的 A64 检查单加入该边界。**不阻塞 M1**；不影响 R7 裁定（已接受保守 FP）。
- **A65 独立复测**：见 §1（R5 值 5/6/7、N1/N2 unreachable）；报告“边界另记（drop(dive())→E-DROP-COPY、match dive()→E-TYPE-MISMATCH、元组 Never→E-TYPE-MISMATCH、loop/if 表达式 parse）”未在 R5 修复范围；**GAP-03 余项仍在**（D391：B13-R6+ GAP-03 Never 边界余项；不预判）。

## 3. task-146 设计草案 × D390 Q1–Q9（自洽/过度/遗漏）

| Q | D390 Lead 决定 | 草案对应 | 判断 |
|---|---|---|---|
| Q1 | 是：M1 仅 `T: Send+Copy` 纯数据；非 Copy/生命周期/MaybeUninit→M2 | §0/§2/§3/§8 Q1 一致 | **✓**（“纯数据”须按 Shared R16 集合硬约束，见 O4） |
| Q2 | 是：`spin_lock(&lock)` 共享借用+借用效应；**采用 SL-6 静态同上下文重入禁令**（不只运行时死锁；owner 检测不做） | §2.1 仍写“再次 spin_lock 允许通过借用检查…运行时死锁…**可用** SL-6 规避”；§8 Q2 仍开放；SL-6 行已写“静态禁止” | **需回写（O2）**：D390 已选强制 SL-6；§2.1/§8 Q2 改为“强制”；明确“静态拒绝先于运行时死锁；UNSAFE/间接绕过仍可能死锁” |
| Q3 | 是：仅 `*g` copy 读写；无 `&*g`/`&mut *g`（M2 再议） | §2.1/§3 SL-3/§8 Q3 一致 | **✓** |
| Q4 | 是：Once Copy-only；`call_once` 返 T 拷贝；`once_get` Option；**`once_is_done`/`spin_try_lock`→M2** | 草案 §2.2 API 含“可选 once_is_done”、§2.1 “可选 spin_try_lock”、§6 测试含 once_is_done、OC-4 允许 ISR once_is_done | **需回写（O1）**：M1 移除/推迟 `once_is_done`、`spin_try_lock`；OC-4 仅 once_get 可 ISR；测试清单同步删 |
| Q5 | 是：ISR 禁 `spin_lock`/`call_once`，仅 `once_get` 可 ISR；`lock_irqsave`/ISR 共享→M2 | §3 SL-5/OC-4、§4 一致（除 once_is_done O1） | **✓（连同 O1）** |
| Q6 | 是：`spin_lock`/`call_once` 按 blocking-effect 复用 ISR/CS 检查；**guard 内禁调用/分配/嵌套**；CS 不与 SpinLock 嵌套；新诊断名留实现阶段、不注册、不新开 IR/P0 | §3 SL-6：guard 内禁 spin_lock/alloc/print/blocking/CS/未知外部/间接/闭包；“**可 copy 读写/局部标量/纯直接 helper**”；§4/§8 Q6 | **口径需统一（O3）**：D390 版“禁调用” vs 草案“纯直接 helper 可”；建议明确“禁任何有副作用/可能阻塞/间接调用；纯直接 helper 仅当效果清洁可允许”或按 D390 全禁——**写入 v2 规格**，verify 用例据此 |
| Q7 | 是：static `SpinLock<Copy>=spin_new(const)`/`Once<T>=once_new()`；无需 static mut/unsafe；非 Copy 静态→M2 | §2.1/§2.2/§5.4/§7 一致 | **✓**（const 求值可行性 spike，O6） |
| Q8 | 排期：不抢占 B13 当前序列；M1=task-147（B13 余轮或 B14）；多 crate；实现时同步 23/03/18（经 Lead 批准范围）+ 测试 O0/O2/O3/Os + x86_64 单核 QEMU + IR/负例 + verify/independent/门/CI；不自动关闭 GL-04c | §6 测试（4 O 级+单核 QEMU+IR/负例）；§7 Phase 1；§8 Q8 开放；§5.6 同步 23/03/18 | **✓（排期由 D390 定；草案无需自定）**；补 M1 验收清单/基线（O7/O10） |
| Q9 | 是：不新开 IR/P0、不宣称安全/多核可用；GL-04c 关闭仍按 23 §8.5+外部审计/verify/Lead；当前未关闭 | §0/§7/§9/§8 Q9 一致（多处明确不关闭/不称安全） | **✓**；D390 “批准设计”≠实现/关闭，无过度声明 |

**自洽性/过度声明核**：
- **无正向过度声明**：R3/R4/R5/设计/D390/D391 报告扫描“已安全/已验证/通用安全/多核可用/已关闭/已通过”命中均为“不宣称/不写成/未做/不关闭/待 verify”语境；草案 3 次“已通过”为“不写‘已通过’”；无“M1 已完成/GL-04c 关闭/安全”声明；**0 positive**。
- **自洽但需回写**：D390 决议方向与草案一致；**草案仍是 pre-decision 稿（Q1–Q9 仍列“请 Lead 决策”）**，与 D390 已决不一致的是 **O1（once_is_done/try_lock）、O2（SL-6 强制 vs 可用）、O3（guard 纯 helper）、§2.1 与 SL-2/SL-6 措辞**；这些是“决议已下、文档待回写”，不是 D390 内部矛盾。
- **D390 内部一致性**：Q1 Copy-only ↔ Q3 *g copy ↔ Q4 Once copy；Q5 ISR 边界 ↔ Q6 blocking-effect；Q7 static ↔ Q8 测试；Q9 不关闭 — 无逻辑冲突；Q8 排期不与 Q1–Q7 冲突。
- **遗漏/缺口（O4–O7；详见 §4）**：纯数据谓词精确化；**无竞争路径**；三项可行性风险；无 M1 退出验收；基线过时。

## 4. 风险/缺口（O1–O10；非 FN/P0；不改变安全/关闭结论）

- **O1（中；范围）**：`once_is_done`/`spin_try_lock` 仍出现在 M1 API/§6 测试/OC-4；D390 Q4 已定→M2。回写 v2 并确保 task-147 不实现。
- **O2（中；SL-6 强制）**：D390 Q2 选强制 SL-6；草案 §2.1 仍“可用 SL-6 规避/运行时自旋死锁”，§8 Q2 仍开放；须改为“SL-6 强制静态拒绝同上下文重入（任何 lock；owner 检测不做）；unsafe/间接绕过仍可能死锁（定义失败）”。
- **O3（中；guard 调用口径）**：D390 Q6 “guard 内禁调用” vs 草案 SL-6 “纯直接 helper 可”；建议 v2 明确：guard 内禁止任何副作用/可能阻塞/间接/外部调用；纯直接 helper 仅当效果清洁允许（与 CS/ISR 效果不动点一致）——否则全部禁调用。verify 按最终口径写负例。
- **O4（中；纯数据谓词）**：`T: Send+Copy` 本身不足（`&T` 为 Copy；`&T` Send 需 T Sync 等）；草案以“≈Shared R16 纯数据”描述；v2 须写死谓词（标量/Copy 聚合/纯数据枚举；**排除引用、String、Vec、Atomic、令牌、裸指针、Cell/RefCell 等**；与 Shared 同构），负例含 `&i64`、`&'static T`、函数指针、带引用元组等。Copy+Send 检查之外还要纯数据白名单。
- **O5（高；M1 无竞争路径）**：单核 x86_64 TCG、无线程 API、ISR 禁 `spin_lock`/`call_once`、SL-6 禁同上下文重入 → **M1 无法实际制造锁竞争/Once 竞争，也无法验证互斥/HB/自旋路径**；只能验证 API/RAII/效果/IR/非竞争运行值。**M1 验收/文档必须写明“仅语言面+单线程语义+IR/效果；不含竞争/多核/弱序/HB”**；若要在 M1 声称“SpinLock 可用”，需另设受控 contention harness（如 x86_64 `-smp 2`/host 并发/专用测试，需 Lead 定；M1 当前未含）；否则把功能正确性留 M2，M1 不称锁正确性。**建议 Lead 在 task-147 范围明确此点（不阻塞启动，但影响 M1 验收口径）。**
- **O6（中高；可行性 spike，实现前/首步）**：①`init: fn() -> T` 直接函数项：语言有 fn 指针（23 SS-8 无捕获函数指针 Send+Sync；间接调用 E-ISR-INDIRECT）；草案同时要求“直接函数项、不接受 fn 指针”，需 HIR 区分直接函数项 vs fn 指针（如 `let f: fn()->T = init; call_once(&ONCE, f)` 必须拒）；②`spin_new(const)`/`once_new()` 静态常量求值 + 隐藏布局/payload 零初始化；③LLVM lowering：SpinLock CAS success/failure 序（现有 cmpxchg 单序→LLVM 双序；失败须 Acquire/不弱于需求）、Once 状态/store 顺序、**不得投机/提前读未初始化 payload**、不得优化掉原子状态；需 spike/IR 断言（design 已列为风险，但无 spike 任务；建议 task-147 首步做，再展开）。
- **O7（中；M1 验收/基线）**：草案有测试清单但**无明确 M1 exit criteria**（哪些测试/IR/负例/CLI/门/verify/independent 通过才算 M1 完成）；建议 v2 加 checklist：O0/O2/O3/Os + x86_64 QEMU 单核 + IR/指令断言 + 负例（Send/Sync/pure-data/borrow/RAII/effects/ISR/CS/init/nesting）+ 回归（1936 tests/borrow 179/matrix 126 现基线，草案仍写 1935/125）+ verify/independent/门/CI；**完成不自动关闭 GL-04c**（D390 Q9）。
- **O8（低;R7 文档）**：D391 接受 R7；b11r4 README/report 未写 Copy 内型 E-DROP-COPY（仅 D391）；task-151/verify 补（不阻塞 M1）。
- **O9（低；CI/verify 待）**：R4 CI success；R5 CI in_progress；R3 skip；task-149 verify（A59–A65/B10 R25–R28/B11/B12/B13 R1–R5）待；task-151 evidence/回填待；无全量门/无 clean；R7 已由 D391 裁定；不称 verified。
- **O10（低；文本一致）**：草案 §2.1 与 §2.2/§3 SL-2/SL-6 的“同上下文重入”“once_is_done”表述不一致；§8 Q2/Q4/Q6 仍开；基线 1935/125 过时；R5 报告时间“24:0x”笔误；建议 v2 清理。

## 5. 是否足以进 M1 实现（不代签）

- **可以进入 M1 实现（task-147）作为实现基础——有条件，不阻塞排期启动；不是签核**：D390 已定 Q1–Q9（Copy-only；SL-6 强制；*g copy；ISR 仅 once_get；blocking-effect；static const；不新开 IR/P0；不抢占 B13；task-147/多 crate；不自动关闭）；草案 API/SL/OC/ISR/CS/降级/测试/风险结构完整、边界诚实。
- **实现前/首步须**：①回写 v2 实施规格（O1/O2/O3/O4/O10；D390 为准）；②三项 spike（O6）；③M1 验收清单+竞争范围声明（O5/O7）；④R7 文档（O8，verify 前）；⑤task-149 verify / task-151 记录（O9）；**之后按 D390 Q8 排期**。
- **不得**：把 D390 “批准 M1 设计”写成“M1 已实现/GL-04c 可关闭/安全/多核可用”；GL-04c 仍 🟡 未完成；GL-07 CLOSED 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；P0 不 waiver；L2；不预判 v57。
- **A61–A65**：D391 已裁定并记录；verify pending；A65 独立复测通过；不写成安全/clean；R7 保守已接受（文档待补）。

## 6. 证据/限制

- 独立复测：临时 worktree `%TEMP%\ir-p34-t150-b13r5`（`009ee1ce`）构建 + b13r3/b13r4 探针；R5/R4 结果见 §1；未动主工作树/WIP/锁；未跑全量门/CI/VM；无付费（$0）。
- 读取：B13-R3 评估、task-146 草案、19 D390/D391、b13-r4/r5 报告、矩阵、探针 README、23 章相关段、D391；CI API（R4 `52119189474` success；R5 `52120626222` in_progress；R3 skip）。
- 限制：非 formal verify；task-149 verify / task-151 记录另办；M1 实现未开始/未审；R6+ 未写/未审；D390 Q8 排期以 Lead 为准；外部审计待；GL-04c 未关。
- 本报告为 task-150 独立评审 L2 只读交付：**B13 R3–R5 一致、无过度声明；D390 Q1–Q9 自洽但需回写 v2（O1–O4）；M1 可进入实现（有条件/前置 spike；不代签）；R7 仅 D391（O8）；O1–O10；IR-83 OPEN；无付费；不发布/P0 不 waiver/L2；不预判 v57。**
