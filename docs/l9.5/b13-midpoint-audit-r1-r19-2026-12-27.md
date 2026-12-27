# B13 半程审计（R1–R19；B13-R20）——20/40 里程碑：计数/矩阵/CI/声明一致性与残余风险；**B13 19/40 完成轮次，无 clean（全量门未跑 + R14–R19 CI 待）**——2026-12-27

> **角色/性质**：主线自审（docs/audit only；不改代码/测试；不关闭任何 IR/Gate；**不称 clean**；不代签、不发布；**D363 docs/state-only → `[skip ci]`**；无计费动作）。
> **状态**：**B13 20/40 轮次（R1–R19 已收口）**；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40 保留**；**B9 40/40 收口、clean 36/40（D355）**不变；**IR-83 [P0] OPEN**；**GL-04a/GL-04c 🟡 未完成**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；1.0 未完成；不预判 v57；P0 不 waiver；L2。

## 1. 轮次清单（R1–R19；每轮一个增量；git log 可核）
| 轮 | 类型 | 内容 | 状态 |
|---|---|---|---|
| R1 | GAP-25 批 15 | 嵌套字段链 drop 4 O 级 | OK（CI 4/4） |
| R2 | GAP-25 批 16 | `drop(p.s)` 4 O 级 | OK（CI 4/4） |
| R3 | docs | GL-04c 语言层评估（+ HANDOFF fix） | docs-only（[skip ci]） |
| R4 | GAP-25 批 17 | Box 根字段链 drop 4 O 级 | OK（CI 4/4） |
| R5 | GAP-03 A65 修复 | `if`/`while` 条件 Never → `Terminator::Unreachable`（A65=FIXED；矩阵 126/FIXED 24） | OK（CI 4/4） |
| R6 | GAP-03 A66 修复 | 元组元素 Never → 期望类型（A66=FIXED；矩阵 127/FIXED 25） | OK（CI 4/4） |
| R7 | docs | 记录对齐（evidence/CI/accept 标注/DAP note） | docs-only（[skip ci]） |
| R8 | GAP-03 A67 修复 | `match` 对象 Never → 允（`_` 臂；Unreachable）（A67=FIXED；矩阵 128/FIXED 26） | OK（CI 4/4） |
| R9 | GAP-03 A68 修复 | `drop(dive())` 实参 Never → 只求值不产生 Drop（A68=FIXED；矩阵 129/FIXED 27） | **CI att1 failure（P-18 偶发）→ att2 4/4 success；att1 保留** |
| R10 | test-only | task-153 DAP 3 `runs_free` 测试加固（轮询 + proc_cpu Err 细节；3 测试本机 PASS） | OK（CI 4/4） |
| R11 | docs | GL-04a / GL-11i Drop・RAII 收尾评估（已落 vs 未落；不关闭） | docs-only（[skip ci]） |
| R12 | 记录更正 + 抽验 | C12 循环/分支重初始化 → CLOSED（D330 对齐；Rust E0499/E0382）；K1–K6 抽验；CLOSED 92/UNVERIFIED 0 | OK（CI 4/4） |
| R13 | GAP-25 批 18 | `mem_replace`/`mem_swap` 经 Box 解引用/混合目标 4 O 级 | OK（CI 4/4） |
| R14 | GAP-25 批 19 | drop-flag 混合路径 7 形状×4 O 级 | CI in_progress |
| R15 | GAP-25 批 20 | owned enum match/drop 4 O 级 | CI in_progress |
| R16 | GAP-25 批 21 | `match` 表达式值位置 6 形状×4 O 级 | CI in_progress |
| R17 | GAP-25 批 22 | Vec/String 变更操作 6 形状×4 O 级 | CI in_progress |
| R18 | GAP-25 批 23 | print/format 插值 4 形状×4 O 级 | CI in_progress |
| R19 | GAP-25 批 24 | for/数组/闭包/嵌套循环 6 形状×4 O 级 | CI in_progress |

## 2. 计数核对（与 manifest/evidence/matrix 一致）
- **tests**：B13 基线 1932 → **1947**（+15）；evidence：**实际 1951 / ignored 6 / cargo-passed 1945 / gate-expected 1947**（+2 显式 ignored 重跑；`evidence-counts` OK；`commit=174e8985…`、`generated_at=2026-12-27T23:08:55+08:00`）。
- **miscompile_probes**：25 → **40/40**（文件内 `#[test]` 计数 = 40，与声明一致；新增 b13_r1–b13_r16 系列 15 个）。
- **矩阵**：125 → **129 行**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；JSON 行数 129、id 唯一 129；MD 计数表 `CLOSED | 92`、`FIXED | 27`、`合计 129` 均一致）；`summary.r95`（本轮）；matrix MD 计数/结论/探针/证据同步至 R95。
- **探针**：`b13r1/`–`b13r15/`（15 目录）；**borrow 179** 不变；**R-12 11/11**（sha `AADCC60594F1B8FA` 沿用，B13 仅 A65–A68 改编译器，其后再无编译器改动）；示例 19 正确。
- **FIXED 增量（B13）**：**A65 R5、A66 R6、A67 R8、A68 R9** 共 4 项 → FIXED 23→27；**CLOSED +1**（C12 记录更正 R12）；UNVERIFIED 1→0；行数 +4（A65–A68）。
- **编译器改动仅 R5/R6/R8/R9**（`l-hir/src/check.rs`、`l-mir/src/lower.rs`）；其余为测试/文档/记录/评估（不改产品语义）。

## 3. CI 核对（GitHub Actions；public 免费；本轮前查询）
- **产品轮 10 轮 4/4 success**：R1 `34efe10e`（52118309588）、R2 `8653e167`、R4 `11062e0f`、R5 `009ee1ce`、R6 `aea72f2a`、R8 `ff669477`、R9 `5cb876a2` **att2 success**（att1 failure 保留）、R10 `a1219a36`、R12 `f40470cb`、R13 `7c38edae`。
- **待回填 6 轮 in_progress**：R14 `baaca54b`（52125821254）、R15 `884cf2f1`、R16 `9eedeb26`、R17 `168f1dce`、R18 `174e8985`、R19 `ad4cdc2f`（均为 att1，排队/运行中；不预判）。
- **docs-only 3 轮 `[skip ci]`**：R3、R7、R11（不触发 4-job；D363）。
- **R9 att1 failure**：仅 linux-full；`crates/manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`（`manc` 旧编译器；35 passed/1 failed）；已知 **P-18 偶发族**（D204）；R9 改动面仅 `l-hir`/`l-mir`/测试（manc 独立前端/后端）；免费 rerun failed job 一次 → att2 4/4 → 偶发确认；**att1 保留**；不改 manc。
- **clean**：**B13 0 clean**（全量门 `scripts\check.cmd` 未跑——`ai-write.lock` 一直被其他 agent 持有；R14–R19 CI 未回填）；**不称 clean**。

## 4. 声明一致性抽查（未发现 overclaim）
- 抽查轮报告/台账/AGENTS/HANDOFF/manifest 的「B13 N/40」「miscompile X/40」「tests N」「矩阵行/FIXED/CLOSED」「sha」「CI 状态」——与 manifest/evidence/matrix/API 查询一致。
- 记录型表述均已带边界：「不写成已验证/无错编译保证」「exit code=返回值低 8 位（仅覆盖不崩/值正确/无警告，不观察内存泄漏）」「B13 非 B12/B11/B10/B9」「att1 failure 保留」「不称 clean」「不新开 IR/P0」「IR-83 OPEN」「不关闭 GL-04a/GL-04c」「不预判 v57」。
- 矩阵 C12 行已由 UNVERIFIED 更正为 CLOSED（D330 对齐；非 FP）；新增 A65–A68 行均带测试/探针/证据；`summary.r95` 对应本轮（审计；无新增矩阵行）。

## 5. 发现与残余风险（如实）
1. **CI 回填缺口**：R14–R19 6 轮 in_progress（队列慢）；B13 后段需回填；不预判结果。
2. **全量门未跑**：`ai-write.lock` busy 整段 B13；B13 无 clean；需在锁窗口补跑 `scripts\check.cmd`（并在之后回填）。
3. **文档体量**：HANDOFF 43,459B（>8KB 规则；并行累积；D293 目标）；manifest 29,724B（≤30KB，已周期 trim：移除 d389–d395、d397 旧项/压缩 stage）；AGENTS 已精简到当前口径；建议后续由 Lead/主线做一次 HANDOFF 瘦身（本轮不改规则/不删证据）。
4. **未落范围（非 B13 单轮可解）**：GL-04a/GL-11i — 用户自定义 `Drop` trait、panic=abort 清理规则、泛型 move（GL-04b）、pattern binding 广义规则（B13-R11 评估；需 Lead 设计）；GL-04c M1（task-147；spec v2 `eefb0cbb`；3 spikes；待排期）；GAP-07/GL-04d 硬件/页表/validate 项（GL-09/10）；GAP-03 E5/E6；B6/B13/B14 冻结 FP；C23/C23b/A32 FN-DIFF；literal Never 保守。
5. **记录观察（非缺口）**：`for i in 0..5` 变量类型 **i32**；`--run` exit code = 返回值低 8 位；`@{String}` E-FORMAT-TYPE（仅 int/float/str/&str/bool）；`string_reverse` 需 `&str`；`let s: str = "hi"` E-TYPE-MISMATCH（字面量 `&str`）；`if` 非表达式、match 臂块 `{…}` 非值位置（E-PARSE-EXPR）。
6. **P-18 偶发族**：B13-R9 att1 linux-full `manc` audit u64 偶发（att2 绿）；非 R9 回归；保留 evidence；如再现按 D204 流程。

## 6. 后半程（R21–R40）建议（供 Lead；非承诺）
- 继续 **GL-11j/GAP-25 批 25+** 4 O 级/差分抽验（保持每轮一个可验证增量）与 CI 回填（R14–R19 及后续）。
- 全量门锁窗口：跑 `scripts\check.cmd`；若锁持续占用，继续文档化「未跑」不称 clean。
- Lead 任务：task-147 GL-04c M1（3 spikes；多 crate）；task-154/156 verify；GL-04a 设计项（Drop trait/panic=abort）待裁定；任何新设计不在本审计自行开启。
- 每轮：单次推送（docs-only `[skip ci]`）、evidence 对齐、matrix summary 递增、19/21/17/三环/HANDOFF/AGENTS/manifest 同步；R40 写 B13 总结（自停；B13 非 B12/B11/B10/B9）。

## 7. 边界
- 本审计为**自审**（非独立复核/非 verify）；不替代 L2/verify；**不关闭 IR-83/GL-04a/GL-04c**；不新开 IR/P0 族；不发布/P0 不 waiver/L2；不预判 v57；不改代码；无计费动作（docs/state-only → `[skip ci]`）。
