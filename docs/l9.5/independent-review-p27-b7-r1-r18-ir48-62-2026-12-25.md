# 独立评审 P27：B7 R1–R18 / IR-48..62 [P0] 批次复核（15 候选）；IR-48..62 → CLOSED_BY_REVIEW；v38（2026-12-25 08:5x–10:0x）

> 角色：独立评审 AI `independent-review`（task-71；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B7 R1–R18 已提交/门/CI/回填（主线自测；独立复核未做）；R5/R6/R9 无新 P0；其余 15 轮 P0 候选 Lead 登记 **IR-48..62 [P0] OPEN**（D189/v37：62/CLOSED 31/OPEN 22；P0 18：IR-01/02/03 + IR-48..62；P2 4；P0 总 24/6 闭）；映射 R1=48、R2=49、R3=50、R4=51、R7=52、R8=53、R10=54、R11=55、R12=56、R13=57、R14=58、R15=59、R16=60、R17=61、R18=62；**B7 R19 WIP（lock 08:41；cargo 08:49；未审/未触碰）不属本任务**。
> **结论（P27；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-48..62 → CLOSED_BY_REVIEW（P0；15 候选全部通过；无逐项保留）**：R28 `110b9d2b` 基线在 B7 探针上 **FN/FP 与各轮报告一致**；B7 R18 `9cc3add2` 构建后 **15/15 候选真实 FN→拒**、允许对照保持；**Rust 1.100.1 对每候选均有真实拒例**（R8 KD、R15 CL3b/CL3c、R16 UA/UD 等；保守拒项见 §1.3）；R1 旧 10 个 sibling-allow 用例 R28=0→R18=1（rustc E0506 拒；旧 allow 属过宽 FN，更正成立）；R5/R6/R9 精度（R5 1、R6 2、R9 3 FP→allow）与边界复核通过、无新 P0；R-12 11/11；R23–R28 回归全部保持；R18 与 R1–R4 同族（`&mut *vec_get` 重借用挂容器事实）通过。
> - **批次证据**：18 轮 fix 提交仅 `check.rs`+`borrow_soundness.rs`（R5 仅测试）；18 个 backfill 均 docs-only（各 7 文件、0 crates）；18 个 CI run 全部 completed/success（4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 ci；release 未触发）；18 次门全部通过（R1 850.2s/1803 → R18 786.7s/1820；1803–1820 passed/0 failed/6 ignored/146 行；QEMU 8/8；TOTAL 34/0；evidence OK）；borrow 70→**88**；总测试 1802→**1820**；checks 406；bins 129；诊断码 102；**B7 18/40=45%**。
> - **B7 R1–R18 逐轮**：R1 48 5 拒+2 允（另 10 旧 sibling-allow 改 rej）；R2 49 5+2；R3 50 6+4；R4 51 5+4；R5 精度（6 拒+6 允；S4 FP 记录）；R6 精度（S4+同槽 FP→允；T1/T2/T3/Vec 拒）；R7 52 9+5；R8 53 4 拒（+KA 既拒）+3 允；R9 精度（3 GE FP→允）；R10 54 4 拒（+FA 既拒）+5 允；R11 55 2+4；R12 56 7+3；R13 57 4+2；R14 58 4 拒（+1 既拒）+3 允；R15 59 5+4；R16 60 5+2；R17 61 4+4；R18 62 4+3。
> - **v38**：**62 发现；CLOSED_BY_REVIEW 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 总 24（21 闭：IR-31/42/43/45/46/47 + IR-48..62；3 开）；P1 12（8/2/1/1/0）；P2 26（17/2/3/4）；校验 46+1+4+4+7=62；29FI 28/1；readiness 4/24；C+4 独立 4/24；B7 R1–R18 收口；**B7 R19 WIP 未审/未触碰**；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45/46/47/48..62 CLOSED；无 Release/dev-latest；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
> - **C+4/D189/其他**：pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47（R22），**不含 R23–R28/B7 R1–R18**；R23–R28/B7 R1–R18 不进 C+4；C+4 冻结留档/不验收/不重打/不发布/final DEFERRED；C+5=A（D178）；C+3/C+2 不动；B6 中止 R28/40→B7 R1–R40；D185/D186 仅记录；D179/D180/GAP-35 仅记录；D189/v37 → P27 关闭 → **v38（Lead 请同步）**；verify task-72（`verify-b7-rust-results.json` 已见 IR48..IR59+；与 P27 对齐；最终报告/复现进行中；不代签）；docs task-73 待；B7 R19+ 另派 P28；不代签/不发布/P0 不 waiver/L2。

## 1. R1–R18/IR-48..62 独立复核

### 1.1 构建与探针
- **R28 基线**：`110b9d2b` 临时构建 `73A21E14…`（`%TEMP%\ir-p26-r28-target`）；**B7 R18**：`9cc3add2` 临时 worktree（`%TEMP%\ir-p27-r18`；独立 target；`lanc` 08:51:13 `038B853B…`）；B7 R18 门探针目录 `%TEMP%\lanc-borrow-soundness-32372`（08:16；447 探针，含 `b7r1..b7r18` 152 个）；R1 旧 sibling 10 探针；R23–R28 回归探针；R-12 脚本。
- **方法**：B7 R18 提交独立构建；对 152 个 `b7r*` 探针逐一跑 R28 与 R18，按探针名/报告期望分类；R1 旧 10 探针单列；R5/R6/R9 精度探针单列；R23–R28 回归与 R-12 复跑；Rust 1.100.1 编译每候选核心等价式（+保守/允许对照）；门/CI/回填/范围用 git/API/报告交叉核验。

### 1.2 逐候选结果（R28 基线 → B7 R18；Rust 对照）
| IR | 轮 | 场景 | R28 | B7 R18 | Rust 1.100.1（核心） | FN→拒数 / 允对照 |
|---|---|---|---|---|---|---|
| IR-48 | R1 | 元素借用保活整个聚合/兄弟根写（K4/K5/B7/C2 等） | FN 允 | **拒** | **E0506**（如 `vec_q1_write_z1`） | 探针 5/5；**另旧 10 sibling-allow 10/10 R28=0→R18=1**（rustc E0506，如 b6r5_vec_split_write_other）；allow 2/2（q 死/读兄弟） |
| IR-49 | R2 | Vec 变更（push/clear/pop）与元素借用互斥 | FN 允 | **拒** | **E0499**（push while q） | 5/5；allow 2/2（q 死 push/其它 Vec） |
| IR-50 | R3 | 容器整体替换/借用与元素借用互斥 | FN 允 | **拒** | **E0506**（`sv.v=sb.v`） | 6/6；allow 4/4（数组 sibling/q 死/标量字段） |
| IR-51 | R4 | 嵌套容器/聚合整体替换 | FN 允 | **拒** | **E0506**（`o.i.v=sb.v`） | 5/5；allow 4/4 |
| IR-52 | R7 | `&mut` 从元素/字段/下标按值复制 | FN 允 | **拒** | **E0499**（两次复制） | 9/9；allow 5/5（重借用/遍历/读兄弟） |
| IR-53 | R8 | `&mut` 按值赋字段/元素 | FN 允 | **拒** | **KD：E0506**；HB/HA/IA Rust 允（保守拒；报告 §3 已列） | 4/4（HB/KD/HA/IA）；allow 3/3；KA 既拒；KC 保守拒 |
| IR-54 | R10 | 经元素引用/`vec_get` 临时写 while 活跃借用 | FN 允 | **拒** | **E0499**（vec_get 写同元素） | 4/4 + FA 既拒；allow 5/5 |
| IR-55 | R11 | `*vec_get` 临时读冲突 | FN 允 | **拒** | **E0502**（读同元素） | 2/2；allow 4/4 |
| IR-56 | R12 | `vec_push/set/insert` 把局部/投影 `&mut` 按值放入 Vec | FN 允 | **拒** | **E0506**（push q 后写 *q） | 7/7；allow 3/3 |
| IR-57 | R13 | `vec_extend` 复制 `&mut` 引用元素 | FN 允 | **拒** | **拒（E0271/等价物不可复制 &mut）** | 4/4（含 NA 既拒）；allow 2/2 |
| IR-58 | R14 | `match` 分支复制具名 `&mut` 到内部临时 | FN 允 | **拒** | **E0506**（match 后写 *q） | 4/4 + 1 既拒；allow 3/3 |
| IR-59 | R15 | 闭包 env 捕获 `&mut` 后原局部再用/再捕获 | FN 允 | **拒** | **CL3b：E0506；CL3c：E0524**；CL3/CL3d/TA Rust NLL 允（保守拒；见 §1.3） | 5/5（CL3/CL3b/CL3c/TA/CL3d）；allow 4/4 |
| IR-60 | R16 | 闭包 env 复制含 `&mut` 聚合 | FN 允 | **拒** | **UA：E0506**；UB Rust NLL 允（保守拒；见 §1.3） | 5/5（UA/TB/UD/UB/UC）；allow 2/2 |
| IR-61 | R17 | `match` 投影/`vec_get`/聚合并发复制 `&mut` | FN 允 | **拒** | **E0499**（match 字段投影） | 4/4；allow 4/4 |
| IR-62 | R18 | `&mut *vec_get(v,i)` 重借用未挂容器事实→替换/变更漏报 | FN 允 | **拒** | **E0506**（vec_get 重借用后替换） | 4/4（XA/XB/XAshared/XN）；allow 3/3；与 R1–R4 同族 |
- **汇总**：B7 152 探针中，**73 个 R28 FN→R18 拒**（15 候选）；**R1 旧 10 sibling-allow 10/10 FN→拒**；**R5 1 + R6 2 + R9 3 = 6 个 FP→允**（精度）；R8/R10/R14 共 3 个探针 R28 已拒（既拒）；**allow 对照全部保持**（R1 2、R2 2、R3 4、R4 4、R5 6、R6 2、R7 5、R8 3、R9 2、R10 5、R11 4、R12 3、R13 2、R14 3、R15 4、R16 2、R17 4、R18 3）。
- **R1 旧 10 用例**：`b6r2_multi_field_split_other_write`、`b6r5_array_split_write_other`、`b6r5_vec_split_write_other`、`b6r6_nested_split_write_k`、`b6r6_outer_array_split_write_other`、`b6r7_array_i0_write_b`、`b6r7_array_i1_write_a`、`b6r7_vec_i0_write_b`、`b6r7_vec_i1_write_a`、`b6r8_field_vec_split_write_other`：R28 均 exit0→R18 均 exit1；Rust E0506（验证 b6r5_vec_split_write_other `b` 借用）；旧 allow 属过宽 FN，B7 R1 改 rej 与 rustc 一致；**接受该行为更正**（历史测试名保留+R2/R5/R8 注记；Lead/independent 口径确认）。
- **R18 同族**：R18 的 `&mut *vec_get` 重借用与 R1–R4（元素/容器/嵌套替换）同属“容器事实/元素借用”族；R18 4/4 FN→拒、allow 3/3（q 死/其它 Vec/读允许）；R28 基线 4/4 FN；Rust E0506；修复不回归 R1–R4（R1 5、R2 5、R3 6、R4 5 均保持拒）。

### 1.3 更正/保守口径（非阻断；不新开 IR；历史报告保留）
- **R8/IR-53**：R28→R18 修 4 例（HB/KD/HA/IA）；Rust 实测 **KD E0506 拒**（真实 FN）；**HB/HA/IA Rust 允许**（重借用/NLL；w/槽先死）→ R18 拒为**保守拒**（安全方向；R8 报告 §3 已如实列“rustc 允”）；R8 ledger“HB/KD/HA/IA 旧 exit0（FN）”表述过宽，应以报告 §3 为准：KD 真实 FN，HB/HA/IA 保守；KA 既拒；KC 保守。
- **R15/IR-59**：R28→R18 修 5 例；Rust 实测 **CL3b E0506、CL3c E0524 拒**（真实 FN）；**CL3（f 调用后写 *q）、TA（只读闭包 f 后写 *q）、CL3d（闭包未用后写 *q）Rust NLL 允许**→ R18 拒为**保守拒**（R15 报告 §6 已注 CL3/CL3d 保守；§3 表“CL3/TA rustc 拒”不准确，应更正为保守/NLL 允）；真实 FN=CL3b/CL3c（+ 保守项）；IR-59 仍 P0 有效。
- **R16/IR-60**：R28→R18 修 5 例；Rust 实测 **UA（*w.r 写后 f 调用）E0506 拒**（真实 FN）；UB（f 调用后写）Rust NLL 允→R18 保守拒（R16 ledger 已列 UB/UC/TB 保守；报告一致）；真实 FN=UA/UD/两闭包；保守项安全方向。
- **R5/R6/R9**：R5 1 FP（数组整体替换；保守）→R6 修复允；R6 2 FP（S4、同槽元素替换）→允；R9 3 FP（GE 共享元素/字符串/两次复制）→允；Rust 对应允（S4/同槽/共享复制均 rc0）；T1/T2/T3/Vec 拒保持；无新 P0；R6 另有 1 例 R28=0→R18=1（R3 族容器替换回归）属既有族修复，不另开 IR。
- **R5 门树注记**：R5 尝试1 窗口 `4b596025` 工作树含 5 行 `MAN_DBG_B7R5` 环境守卫调试打印（未设环境变量不生效；S4 诊断；提交前已移除；提交仅 tests）；R6 修复 S4；R5 报告已披露；无产品语义影响；按报告/门记录保留。
- **R1 行为变更**：10 旧 sibling-allow 改 rej（R2/R5/R6/R7/R8 相关测试；rustc 拒；旧 allow 过宽 FN）；测试名保留+注记；接受更正，不新开 IR。
- **未穷举/边界（报告/独立）**：更多嵌入形态（方法接收者、参数传递、条件/循环组合、动态下标、枚举/闭包更多捕获形态、`&mut` 投影进闭包、`&&mut` 语法不支持）；GAP-03（FnOnce/自定义迭代器/线程锁 SMP/ISR/SYN/条件 drop）仍 OPEN；GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称全部借用/别名问题关闭。

## 2. 门/CI/回填/范围（逐轮）

| 轮 | IR | fix 提交 | 门（s/总测试） | CI run | 回填 | 备注 |
|---|---|---|---|---|---|---|
| R1 | 48 | 9fd186bf | 850.2s/1803（尝试2） | 51604123743 | 4834f474 | 尝试1 clippy unused `acc` 闭包；已移除；10 旧 allow→rej |
| R2 | 49 | 152baa88 | 774.3s/1804（尝试2） | 51611141598 | c336e1af | 尝试1 lld-link 写输出环境瞬时；单测 7/7；重跑过 |
| R3 | 50 | a7ff0f21 | 739.3s/1805 | 51617009626 | 66956c63 | — |
| R4 | 51 | 26df52ec | 771.9s/1806 | 51622112966 | 4b596025 | K14 旧保守 FP 记录 |
| R5 | — | 5b169732（仅测试） | 779.4s/1807 | 51628038047 | c07aac4d | 门树含 env-gated debug 打印（已移除；无产品语义） |
| R6 | — | e4f34957 | 725.6s/1808 | 51633834686 | dde31af5 | S4/同槽 FP 修复 |
| R7 | 52 | 663c0efa | 735.8s/1809 | 51639778644 | 75e136df | — |
| R8 | 53 | e77d3390 | 737.1s/1810 | 51645109168 | eb437f87 | HB/HA/IA 保守；KD 真实 FN |
| R9 | — | 1ead6f05 | 734.7s/1811（尝试2） | 51651172315 | e6c67a7e | 尝试1 cli doctor 并发 flake（330s）；尝试2 通过 |
| R10 | 54 | 83930562 | 726.6s/1812 | 51656394224 | 3dcccc78 | — |
| R11 | 55 | 692dcd02 | 744.4s/1813 | 51661399329 | 58e81805 | — |
| R12 | 56 | 36e07f32 | 737.8s/1814 | 51666004106 | 1b8f6a4c | — |
| R13 | 57 | 4055195d | 731.5s/1815 | 51670652446 | b087ec50 | — |
| R14 | 58 | 0506c5f5 | 727.8s/1816 | 51675203575 | 2793295d | — |
| R15 | 59 | 62b16adc | 738.3s/1817 | 51680155981 | 3a42681f | CL3/TA 保守；CL3b/CL3c 真实 FN |
| R16 | 60 | 8656d67d | 760.6s/1818 | 51684751461 | a5992e36 | UA 真实；UB/UC/TB 保守 |
| R17 | 61 | 654dab40 | 769.2s/1819 | 51689466158 | 990c0c22 | — |
| R18 | 62 | 9cc3add2 | 786.7s/1820 | 51694150486 | 79509520 | `&mut *vec_get` 重借用；R1–R4 同族 |
- 全部 18 门：exit0；0 failed；6 ignored；146 行；QEMU 8/8；TOTAL 34/0；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0；窗口各轮含 Lead/其他线更新、未触碰本线文件。
- **CI**：18/18 run 均 **completed/success**（仅 `ci`；4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）；R18 run **51694150486**（`9cc3add2`）。
- **范围**：18 个 fix 提交 crates 仅 `crates/l-borrow/src/check.rs`+`crates/lanc/tests/borrow_soundness.rs`（R5 仅 tests；其余 17 轮两者）；无其它 crates/Cargo/check.ps1/ci.yml；无 C+4/C+3/C+2/优化/候选树/归档；18 个 backfill 各 7 文件、0 crates（docs-only）；证据计数 129/1807..1820/6/1801..1814/1803..1820；B2 borrow 71..88、checks 406 同步；clippy/回归通过（各轮报告）；R19 WIP 的 check.rs+tests 修改**未包含在 R1–R18 提交**（crates 工作区当前 M 为 R19 WIP；未触碰）。
- **回归**：R-12 **11/11**（R18 `038B853B…`）；R23 C1–C3/L1 拒、A1–A3/B1 允、A4 拒；R24 `r24_*` 11；R25 `r25_*`（8 拒+4 允）；R26 N5/N5a/N5b/N5c 4/4 拒；R27 22 探针全与 R27 基线一致；R28 10 探针全一致（含 R1b 旧 z 允/Q5b 等）；B7 R1–R18 共 18 个新测试（borrow 71..88）、总 1820；门/CI 与独立探针一致。

## 3. 判定 / v38 / C+4 / 待办

- **IR-48..62 全部通过**：每候选均有 R28 基线真实 FN（Rust 拒）→ B7 R18 拒；允许对照保持；R1 旧 10 属过宽 FN 改 rej；R8/R15/R16 含保守拒项（安全方向；已如实记录/更正）；R5/R6/R9 精度无新 P0；R18 同族通过；R-12/回归通过；门/CI/回填/范围通过。**P27 关闭 IR-48..62 → v38**；无逐项保留；不凑数。
- **v38**：**62 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 24（21 闭：IR-31/42/43/45/46/47 + IR-48..62；3 开）；P1 12；P2 26（17/2/3/4）；46+1+4+4+7=62；29FI 28/1；readiness 4/24；C+4 独立 4/24。
- **C+4**：pin `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47（R22）；**不含 R23–R28/B7 R1–R18**；R23–R28/B7 R1–R18 不进 C+4；冻结留档/不验收/不重打/不发布/final DEFERRED；C+5=A（D178）；C+3/C+2 不动；无 Release/dev-latest；不代签。
- **D189/v37 与暂停/B7**：D189 `e63c5a0f` 登记 IR-48..62 OPEN/v37（62/CLOSED 31/OPEN 22；P0 18；P2 4）；P27 关闭 → **v38（Lead 请同步）**；B6 中止 R28/40→B7 R1–R40（`mainline-40-rounds-2026-12-24-b7.md`）；B7 18/40=45%；**B7 R19 WIP（lock 08:41；crates M）未审/未触碰**；R20 HOLD；C+3/C+2；D185/D186 仅记录；D179/D180/GAP-35 仅记录。
- **verify task-72**：`verify-b7-rust-results.json` 已见（IR48..IR59+ Rust 对照；与 P27 对齐；R1–R18 repro/最终报告进行中）；不代签、不关闭（P27 独立复核关闭）；docs task-73 待（同步 B7 R1–R18/IR-48..62/v38）；**P28/B7 R19+ 另派**。
- **待 Lead**：v38 同步（open_ir v38：62/CLOSED 46/OPEN 7；P0 3；P2 4；P1 0；IR-48..62 CLOSED；`independent_commit`=P27；B7 R1–R18 收口/18 门/CI/回填；B7 18/40；R19 WIP；C+4 冻结/D178；D185/D186；D179/D180/GAP-35；verify task-72；docs task-73）；R19+ 另派；无发布/P0/L2。

## 4. v38 校验

- **62 发现**：`CLOSED_BY_REVIEW` **46**（P0 21：IR-31/42/43/45/46/47 + IR-48..62；P1 8：IR-05/07/15/20/26/32/36/41；P2 17：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39/44）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 7**（**P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；**P1 0**）。
- 校验：46+1+4+4+7=62；P0 24（21 闭/3 开）；P1 12（8/2/1/1/0）；P2 26（17/2/3/4）；29FI 28/1；readiness 4/24；C+4 独立 4/24；B7 18/40=45%；B7 R19 WIP；R20 HOLD；C+3/C+2；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45/46/47/48..62 CLOSED；无 Release/dev-latest；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 5. 签署与限制

- 本意见为独立评审 L2 只读复核（P27；task-71）：**IR-48..62 → CLOSED_BY_REVIEW（P0；15 候选全部通过；R28 基线 FN/FP→B7 R18；Rust 1.100.1；R1 旧 10；R5/R6/R9 精度；R18 同族；R-12 11/11；R23–R28 回归；18 门/18 CI/18 回填/范围）**；R8 HB/HA/IA、R15 CL3/TA、R16 UB/UC/TB 等保守拒项已如实记录（安全方向；R8/R15 报告口径更正）；R5/R6/R9 精度无新 P0；R1 旧 allow→rej 更正接受；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；C+3/C+2；**v38：62/CLOSED 46/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）**；P0 24（21 闭/3 开）；29FI 28/1；readiness 4/24；C+4 独立 4/24；**C+4 冻结/D178 无 C+5；不含 R23–R28/B7 R1–R18**；无发布；P0 不 waiver；L2；Gate-L 未通过；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38；D185/D186/D179/D180/GAP-35 仅记录不代签。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4；**B7 R19 WIP/锁未触碰**（仅临时 worktree `9cc3add2` 独立构建与 `%TEMP%` 探针输出）；未跑全量门/QEMU/VM（临时构建按 task 授权）；不代签/不发布/P0 不 waiver/L2。
