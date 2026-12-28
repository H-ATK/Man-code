# B15-R39（B15 第三十九轮；**B15 末段盘点/核对**）——R1–R38 实绩、探针/测试/矩阵/证据核对、CI 状态、§9 与开放项；B15 39/40——2026-12-29

> **状态（B15-R39，2026-12-29）**：**B15 第三十九轮**（末段盘点；B14 40/40 收口后 D413 连续制；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**GL-04c M1：§9-2 ✅ R7；§9-4 ✅ R8；仅剩 §9-7 verify+independent+全量门+CI 4/4**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. R1–R38 轮次构成（实测核对，非凭记忆）
- **B15 轮次**：R1–R38 已完成（+ 本轮 R39 盘点 → **39/40**；R40 计划：B15 终稿/收口 + 连续制接下一批）。
- **测试批次轮（31 轮）**：R2–R5（批 53–56）、R9（批 57）、R11–R21（批 58–68）、R23–R35（批 69–81）、R37–R38（批 82–83）→ **31 个 b15 测试函数**（R39 脚本核对：`miscompile_probes.rs` `#[test]` 共 **99**，其中 `b15_*` **31**）。
- **其他（8 轮）**：R1 OC-5 探测（`gl-04c-m1-oc5-probe-2026-12-29/`）；R6 M1 退出标准审计（§9）；R7 QEMU 单核 4 O（`gl04c_m1_qemu_single_core_4_opt_levels`；§9-2 ✅）；R8 asm 断言（`gl04c_m1_asm`；§9-4 ✅）；R10 中期盘点；R22 阶段盘点；**R36 CI 观察更正（docs-only；撤回 R35「挂起>2.5h」误判；P-443）**；**R39 本盘点**。
- **探针核对（脚本）**：`docs/l9.5/p36-rust-diff-probes/b15r*` **31 目录**；`.man` **277** 个（`b15r4`、`b15r5` 各 8，其余 29 目录各 9）；**31/31 有 README** ✓。**测试函数 31 = 目录 31** ✓。

## 2. 数值核对（evidence / manifest / 矩阵）
| 项 | B14 终 | B15-R38 后 | 核对 |
|---|---|---|---|
| tests（总） | 1992 | **2025** | 1992 + 31 批测 + R7/R8 两个新测试 = 2025 ✓ |
| `miscompile_probes` | 68/68 | **99/99** | 68 + 31 批测 = 99 ✓ |
| evidence totals | — | **2029 / 6 / 2023 / 2025** | `evidence-counts.json`（commit `2ff46224`；generated 21:20:48；bins 131）✓ |
| 矩阵（MD 合计行） | 129 | **129 不变** | summary 数字键 r35–r154（119 个；r41–r123 历史空缺，未变）；MD 批 53–83 |
| borrow | 179 | 179 | 不变 |
| R-12 | 11/11 | 11/11 | `AADCC60594F1B8FA` 沿用 |
| BI sha | `58cd568f…` | `58cd568f…` | contract-bi PASS（CheckOnly） |
| clippy | 0 | 0 | `--all-targets -- -D warnings` |
| P 记录 | P-406 | **P-445**（R39 加 P-446；共 283） | `KNOWN_PITFALLS.md`（P-163…P-445；282 条） |

## 3. 发现并修正的记录缺口（本轮）
- **B15 台账表缺 `B15-R36` 行**（R36 曾以 `### B15-R36` 章节追加、未在表内）→ **R39 补表行**（`B15-R36 | 2026-12-29 | docs-only 更正…`）；同时统一 R35/R36 的「非挂起」表述。
- **R35 误判已由 R36 更正**：R35 报告 §2、P-442、21 §677、台账/17/三环/AGENTS/HANDOFF/manifest 均已注「已更正：时间基准误读；实际 21:03–21:13 本地 = 1–31 分钟；正常 in_progress」；**P-443 新增读数规则**（CI 时长判断前打印本地+UTC，与 run/job `started_at/updated_at` 同基准）。
- **R25/R26 att2 成功**（21:14–21:16 本地确认）：att1 `QEMU not found` failure 保留；att2 success 记录为 att2（同 B13 R35 先例）；R27 att2 21:07 本地启动（正常等待）；**不追溯、不称成功**。
- **R29/R30 success 已回填**（R38 文档起）；R28 success（R37 起）。
- 提醒：`HANDOFF`/`AGENTS` 的 CI 行每次需与 CI 查询一致（本轮已核）。

## 4. CI 状态（读数 local 21:22:05）
- **B15 已确认 success（25 轮）**：R2–R5、R7–R9、R11–R21、R23–R26（R25/R26 为 **att2**）、R28–R30。
- **failure 保留**：B15-R25 `1b384509` att1、B15-R26 `31711dcc` att1、B15-R27 `6799493c` att1（Windows job `QEMU not found at C:\Program Files\qemu after choco install`；三 Linux job success；**非代码**；各已 rerun att2）；另历史：R10–R14、R35 主 `1336f02f`（不追溯）。
- **in_progress（正常等待）**：**B15-R27 att2**（52296740147 att=2；21:07:44 本地起）、B15-R31 `4269cec7`、R32 `67a57a7b`、R33 `f01cec7e`、R34 `ec65837a`、R35 `69cf325b`、R37 `2ff46224`、R38 `5206020b`；另历史 run R27 `cd032b6d`、R29 `207cfcb8`（非 B15 提交；历史遗留）。
- **skip**：R37/R40（B13 早前）、B15-R1/R6/R10/R22（docs-only，未推 code）/R36（`[skip ci]`）/R39（`[skip ci]`）。
- **B13 终稿产品轮 32/32 success**（R9/R35 att2）；success 合计：R1–R4/R8/R9/R15–R26/R28/R30–R34/R35补/R36/R38/R39 + B15 上述 25 轮。
- **无新失败、无新 FN/P0**；不登记 miscompile。

## 5. §9 与开放项（B15 末段）
- **GL-04c M1 退出标准（§9）**：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**§9-7（verify+independent+全量门+CI 4/4）未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+ 不在 M1 范围。**不关闭 GL-04c；不称 M1 完成/安全/多核。**
- **IR-83 [P0] OPEN**（不关/不新开 IR/P0）；**GAP-25/GL-11j 仍开**（本轮 31 批 277 探针为测试/探针证据，不关闭 GL-11j）；**GAP-07/GL-04d 未开始；GAP-03、GL-04a 剩余边界未动；SL-2 一般 borrow（P-384）待 Lead**。
- **全量门**：`ai-write.lock` 存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **`scripts\check.cmd` 未跑；B14 clean 0/40、B15 0/39；不称 clean**。
- D398 待用户；无付费；不发布；P0 不 waiver；L2。
- **下一轮（R40，B15 终稿）**：B15 终稿/收口文档（R1–R40 实绩、CI 4/4 现状、§9 未达、遗留/后续）；按 D413 连续制**不自停** → 接下一批（B16 R1 起：GL-11j 批 84+ / SL-2 / §9-7 verify / 锁窗口全量门）；不自行 complete goal。

## 6. 证据/位置
- 本轮脚本核对：探针目录/`.man`/README 计数、`miscompile_probes.rs` `#[test]` 计数、matrix summary 键、台账表行、evidence totals、文件字节（AGENTS 14251 / HANDOFF 8181 / manifest 29998）。
- 文档：`docs/l9.5/b15-r39-status-checkpoint-2026-12-29.md`、B15 台账 R39、P-446、21 §680、17/三环 R39、HANDOFF/AGENTS/manifest。
- 不称 clean / M1 完成 / 安全 / 多核；不预判 v57；不发布。
