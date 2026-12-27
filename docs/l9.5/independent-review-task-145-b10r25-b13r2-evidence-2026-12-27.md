# 独立评审 task-145：B10 R25–R28 / B11 R1–R6 / B12 R1 / B13 R1–R2 提交·测试·矩阵·CI·证据一致性 + A59–A64 裁定/修复过度声明审计（只读；夜间窗口；2026-12-27 21:5x–22:3x）

> 角色：独立评审 AI `independent-review`（task-145；L2 只读；只写 `docs/l9.5/independent-review-*`）。**只读独立审计；不抢 B13 门；不依赖用户；无付费（$0）**；不代签/不关 IR/不发布/P0 不 waiver/L2/不预判 v57。
> **快照**：HEAD `b093ff8c`（D390；审计期间 B13 从 2/40 → **4/40**：R3 GL-04c 评估 docs-only（`b0e8d4f5`/`66…` + task-146 设计草案 `fad8b2ea`，未实现/不关闭 GL-04c）→ R4 GAP-25 批 17（`11062e0f`，**范围外/未审计**，CI `52119189474` in_progress）→ **交付时 B13 已到 5/40（R5 GAP-03 A65 if/while 条件 Never 修复；`b13-r5` 报告/矩阵 126/FIXED 24/miscompile 29/29/tests 1936；R5 提交/CI 尚待；范围外/未审计）**）；**B10 28/40 停、B11 6/40 停、B12 1/40 停、B13 5/40 进行中（本审计范围止于 R1–R2）**（B13 非 B12/B11/B10/B9；均非 B9；B9 clean 36/40 不变）；**GL-07 CLOSED（D385/D386；F1 限定；整体 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；外部人工审计待）**；IR-83 [P0] OPEN；无发布/P0 不 waiver/L2。
> **结论（lead 要的 3 项）**：
> 1. **一致性**：本批 13 个代码/测试轮（B10 R25–R28、B11 R1–R6、B12 R1、B13 R1–R2）**提交—报告—矩阵—测试计数互相一致**（矩阵 125 行：CLOSED 91/FIXED 23/FP 2/FP-STRUCT 1/N/A 2/UNVERIFIED 1/GAP-03 2/FN-DIFF 3；miscompile 18→27→28/28；borrow 179；总测试 1925→1931→1932→1934（B13-R2）→1935（B13-R4））；**我重建 5 个临时 worktree 独立重跑 A59–A64/批量探针：全部吻合报告期望（0 mismatch）**。**但发现 7 项风险/缺口（R1–R7，见 §4；非 FN/P0，不改变 0 安全结论）**。
> 2. **A59–A64 裁定/修复声明不过度**：**0 项正向过度声明**（“已安全/已验证安全/clean/IR-83 关闭”均为“不写成/待 verify/未关闭”否定；**IR-83 OPEN**；**非 B9**；各报告均“FIXED、待 verify/独立复核、不写成已验证/通用安全”；无 B10/B11/B12/B13 clean 声明）。**但裁定记录链有缺口**：A59（Lead D382）、A60（Lead D387）有显式裁定；**A61 与 A62–A64 在 19 中无显式 Lead 裁定条目**（仅 Lead-owned AGENTS/manifest + 主线报告自述；A61=GAP-03 家族、A62–A64=GL-04a FP 收窄）；**建议 Lead 补一条确认（非新 IR/P0、FP 收窄/范围、待 verify）后再进 verify/clean**。矩阵 “FIXED” 仅指代码已改；**verify 未做前不得读成 verified/安全**。
> 3. **可进入 verify 清单**：**本批 13 轮全部可进入 verify（现均 CI 4/4 success）**——优先级：①A59/A60/A61（B10-R25、R27、R28；R26 为 A60 发现+批 10）；②A62–A64（B11-R2/R3/R4）及 drop 批（B11-R5/R6）；③GAP-25 批 11–16（B11-R1/R5/R6、B12-R1、B13-R1/R2）。**B13-R3** 为 GL-04c 评估/设计（docs-only；不实现、不关闭 GL-04c）**非代码 verify**；**B13-R4 为审计期间新增/范围外**（未审计；CI in_progress；不写入本批结论）。**尚未有 verify 报告覆盖上述新轮次**（task-143 是 GL-01/CI/Linux 等，非这些轮次）；**无全量门**（`ai-write.lock` busy）→ **无 B10/B11/B12/B13 clean**。
> **风险/缺口（R1–R7，详见 §4）**：R1 A61/A62–A64 裁定记录缺；R2 `evidence-counts.json` 的 `commit`/`generated_at` 未对齐轮次（B13-R2: commit=34efe10e/R1；当前: commit=73a93a51/D389 vs B13-R4 11062e0f；totals 正确）；R3 CI 回填台账滞后（R28、B11 R4–R6、B12 R1、B13 R1/R2 已 success，台账仍 pending/in_progress）；R4 `241cd7dd`（非主线 docs 提交）Windows DAP 3 tests failure 需 triage（保留失败记录；疑 flaky）；R5 无全量门/无 clean；R6 无 verify（FIXED 待 verify）；R7 A64 Copy 内型被 E-DROP-COPY 拒（Rust 允；保守，非不安全）+ 旧 `b11r2/R3_drop_box_field_reject` 现按 A63 允许（README 已注“后续”）。

## 1. 提交 / CI / 计数（独立 API 实查；快照 22:0x）

| 批-轮 | 提交 | 主题 | CI run（head） | 状态（实查） |
|---|---|---|---|---|
| B10-R25 | `0813ca2e` | A59 never-call `store void` 修复（GAP-25/GL-11j P1；D382） | `52108271014` | **4/4 success** |
| B10-R26 | `603cc8f8` | GAP-25 批 10 Never 边界；发现 A60 | `52108659793` | **4/4 success** |
| B10-R27 | `50490f00` | A60 Never 强制转换修复（GAP-03；D387） | `52109900102` | **4/4 success** |
| B10-R28 | `f2d7ec00` | A61 `&&`/`||` Never 修复（GAP-03） | `52112922972` | **4/4 success** |
| B11-R1 | `85f11386` | GAP-25 批 11 Never 控制流/短路 | `52113378674` | **4/4 success** |
| B11-R2 | `be17b7d6` | A62 GL-04a 临时值/字段 drop 收窄 | `52114713200` | **4/4 success** |
| B11-R3 | `5b44e3d4` | A63 GL-04a 经 Box 字段 drop 收窄 | `52115801464` | **4/4 success** |
| B11-R4 | `b580d0c9` | A64 GL-04a Box 解引用 drop 收窄 | `52116838387` | **4/4 success** |
| B11-R5 | `7603e24f` | GAP-25 批 12 drop 收窄 13 形状 | `52117233111` | **4/4 success** |
| B11-R6 | `24824720` | GAP-25 批 13 嵌套 Box drop + MIR free | `52117580301` | **4/4 success** |
| B12-R1 | `2e43089e` | GAP-25 批 14 mem_replace/mem_swap | `52117938972` | **4/4 success** |
| B13-R1 | `34efe10e` | GAP-25 批 15 嵌套字段链 drop | `52118309588` | **4/4 success** |
| B13-R2 | `8653e167` | GAP-25 批 16 R46 drop 字段 4 O 级 | `52118586908` | **4/4 success** |
| B13-R3 | `b0e8d4f5`（+`26ddcebd` handoff） | GL-04c 语言层评估（docs-only；不改实现；不关闭 GL-04c） | — | `[skip ci]`（无 run） |
| B13-R4（范围外） | `11062e0f` | GAP-25 批 17 Box 根字段链 drop；miscompile 28/28；tests 1935 | `52119189474` | **in_progress**（不写入本批结论） |
| B13-R5（范围外；交付时出现） | R5 待推/未验（报告 `b13-r5-never-if-while-cond-2026-12-27.md` 已见） | GAP-03 A65 if/while 条件 Never→Unreachable；矩阵 126/FIXED 24；miscompile 29/29；tests 1936 | —（待） | 未审计（范围外；不写入本批结论） |

- **失败记录**：`241cd7dd`（task-139 独立评审提交；非主线 docs 提交）run **`52107148295` failure**：`linux-full`/ubuntu/ubuntu-arm success；**Windows `Tests` step failed**——`dap.rs` 3 tests：`dap_disconnect_keep_debuggee_from_breakpoint_in_callee_runs_free`（:12659）、`...after_pause_during_step_out_runs_free`（:12463）、`...after_pause_during_next_runs_free`（:12237）；104 passed/3 failed；**同日主线 R25–R28/B11 R1–R6/B12 R1/B13 R1–R2 全 4/4 success**；DAP `dap_disconnect_keep_debuggee_*_runs_free` 有历史 Windows 时序 flaky 记录（313 等）。**判定：非本批代码回归证据；疑 Windows DAP 时序 flaky；失败记录保留，建议 verify/task-143 triage 或（免费公开）同 head 重跑确认；`241cd7dd` 不称 clean**。
- **CI 回填/待补**：实际（22:0x）R28/B11-R4/R5/R6/B12-R1/B13-R1/R2 已 success；而台账/报告仍写 R28 待、B11-R4–R6 in_progress、B12-R1/B13-R1/R2 in_progress → **回填滞后（R3）**；**B13-R4 in_progress**；B13-R3 `[skip ci]`；**无 B13 clean**。
- **计数（审计范围 R1–R2 时点）**：`miscompile_probes` **27 tests**（B10 R25 18 → R26 19 → R27 20 → R28 21 → B11 R1 22 → B11 R5 23 → R6 24 → B12 R1 25 → B13 R1 26 → R2 27；**范围外：R4 28、R5 29**）；`borrow_soundness` **179**；总测试 1925（R28）→1931（B11-R6）→1932（B12-R1）→1934（B13-R2）→1935（B13-R4，current evidence 1939/6/1933/1935）；矩阵 **125 行（范围时点；交付时含范围外 R5 已 126 行/FIXED 24）**；`FIXED 23`；`GAP-03 2`（E5/E6 未变）；`FP 2`（B6/B13）+`FP-STRUCT 1`（B14）；`FN-DIFF 3`（C23/C23b/A32）；A59–A64 行：`FIXED B10-R25 (A59)`、`FIXED B10-R27 (A60)`、`FIXED B10-R28 (A61)`、`FIXED B11-R2 (A62)`、`FIXED B11-R3 (A63)`、`FIXED B11-R4 (A64)`。
- **未发生轮次**：未发现 B10-R29+/B11-R7+/B12-R2+/B13-R4+ 的**结果性**声明（只作“后续”计划；“B11-R7”“B12-R2”“B13-R4”命中为后续计划/范围外新轮）；B10/B11/B12 已停、B13 进行中；B13-R4 为审计期间新增（未审计）。

## 2. 独立复测（临时 worktree，不抢 B13 门；不改仓库）

在 `%TEMP%\ir-p34-t145-{b10r28@f2d7ec00,b11r4@b580d0c9,b11r6@24824720,b12r1@2e43089e,b13r2@8653e167}` 重建，重跑探针：

| 项 | 独立复测结果 | 与报告 |
|---|---|---|
| A59（B10-R28 构建；`b10r24` A17mut ×3 + `b10r26` 7 探针） | `--emit-ir` 全 rc0；**无 `store void`/`load void`**；`--check` rc0 | 吻合（store void 不再出现） |
| A60（`b10r27` T1–T3） | `--run` **5 / 7 / 5** | 吻合 |
| A61（`b10r28` X1/X2；X3/X4） | X1=**1**、X2=**2**；X3/X4 `--emit-ir` rc0、**含 `unreachable`**、无 `load/store void` | 吻合（短路保留） |
| A62（`b11r2` T1–T4） | run **1 / 2 / 3 / 0**（T4=0） | 吻合 |
| A63（`b11r3` Q1/Q5/S1–S3/S6；S4/S5；Q2） | **1 / 2 / 3 / 4 / 5 / 5**；S4/S5=拒 E-USE-AFTER-MOVE；Q2（`drop(*b)`）B11-R4 现允 run=0 | 吻合 |
| A64（`b11r4` D1–D6） | D1=**1**、D2=**2**、D3=**4**；D4/D5=拒 E-DROP-REF；D6=拒 E-USE-AFTER-MOVE | 吻合 |
| B11-R6（P1–P4/P6/N1；P5） | **1 / 7 / 2 / 3 / 5 / 7**；P5 拒 E-USE-AFTER-MOVE | 吻合 |
| B12-R1（M1–M8；M9） | **6 / 6 / 7 / 6 / 8 / 8 / 4 / 8**；M9 拒 E-BORROW-CONFLICT | 吻合 |
| B13-R1（O1–O3；O4/O5–O7） | **3 / 5 / 3**；O4 E-TYPE-MISMATCH；O5/O6 E-USE-AFTER-MOVE；O7 E-DROP-REF | 吻合 |
| B13-R2（F1–F4） | **1 / 2 / 7 / 7** | 吻合 |
| A64 边界探针（我加：`Box<i64>` `drop(*b); *b`） | **Man:E-DROP-COPY 拒**（“Copy/无堆资源不能 drop”）；Rust 允（copy；box 仍可用）→ **保守差异、非不安全** | 记录（R7） |
| 旧 `b11r2/R3_drop_box_field_reject` | B11-R4 下 **check=0/run=0**（A63 后允许）；b11r2 README 已注“Rust 允；Man 仍保守 → 后续” | 历史预期漂移，已注明（R7） |

- **未复测**：B11-R1（Never 控制流，含发散不运行）、B11-R5（13 形状在 tests 内，无独立探针目录）、A60 U1–U3（部分发散）——仅文档/测试计数核对；**verify 应覆盖**。
- **方法/限制**：临时 worktree + 独立 target；未动主工作树/WIP/锁；未抢 B13 门/未跑全量门/未触发 CI；仅本地探针；不替代 verify。

## 3. A59–A64 裁定 / 修复声明过度审计

| 项 | 分类/裁定 | 声明 | 独立判断 |
|---|---|---|---|
| **A59** | GAP-25/GL-11j **P1 codegen**；**Lead D382**：非新 P0/IR；B10-R25 `0813ca2e` | “FIXED B10-R25”；报告“不写成已验证/通用安全（待 verify/独立复核）；IR-83 OPEN；非 B9” | **裁定链完整（D382）**；修复可复现；**待 verify**；无过度声明 |
| **A60** | **GAP-03**（Never 强制转换）；R26 发现、R27 修；**Lead D387**：非新 P0/IR/非静默；GAP-03 仍 2 | “FIXED B10-R27”；同上边界 | **裁定完整（D387）**；可复现；GAP-03 未关；待 verify；无过度声明 |
| **A61** | GAP-03（`&&`/`||` Never）；R68/B10-R28；报告“FP 收窄；非新 IR/P0 族” | “FIXED B10-R28”；同上边界 | **修复可复现；但 19 无显式 Lead 裁定/D 条目（仅 AGENTS/manifest/主线自述）→ 建议 Lead 补确认（R1）**；无安全/clean 声明 |
| **A62** | GL-04a 收窄（临时值/字段 drop；R70/B11-R2）；“FP 收窄；非新 IR/P0 族” | “FIXED B11-R2”；同上边界 | **FP 收窄（非 FN）；探针吻合；19 无显式 Lead 裁定 → 建议补（R1）**；待 verify |
| **A63** | GL-04a 收窄（经 Box 字段 drop；R71/B11-R3） | “FIXED B11-R3”；同上 | 同上；**旧 R3 探针预期漂移已注**（R7）；待 verify |
| **A64** | GL-04a 收窄（Box 解引用 drop；R72/B11-R4） | “FIXED B11-R4”；同上 | 探针吻合；**Copy 内型 E-DROP-COPY 保守（Rust 允）**；待 verify；**19 无显式 Lead 裁定 → 建议补（R1）** |

- **过度声明扫描**：对 B10 R25–R28、B11 R1–R6、B12 R1、B13 R1–R2 报告逐文扫描 `已安全/已验证安全/通用安全/已关闭/IR-83 关闭/clean`：**positive overclaim = 0**（命中均为“不写成已验证/通用安全/待 verify/基线 B9 clean/不 clean/未关闭”）；**IR-83 OPEN；非 B9；无 clean 声明；无新 P0/IR 声明**。
- **结论**：**A59–A64 修复声明不过度（限定“FIXED、待 verify/独立复核、不写成安全/通用安全”；IR-83 OPEN；非 B9）**；唯一缺口是 **A61/A62–A64 的 Lead 裁定记录**（R1）；矩阵/AGENTS 的 “FIXED” 应在 verify 前继续按“未验证”读；**不得**将其写成“已验证/安全/clean”。

## 4. 风险 / 缺口（R1–R7；均非新 FN/P0；不改变安全结论；建议在 verify/clean 前处理）

- **R1（裁定记录缺口，中）**：19 仅有 A59（D382）、A60（D387）显式 Lead 裁定；**A61/A62–A64 无显式 D/Lead 裁定条目**（AGENTS/manifest 有“A61 GAP-03 修复”“A62–A64 GL-04a 收窄”，主线报告自述 FP 收窄/非新 IR/P0）；建议 Lead 补 1 条 D：确认 A61=GAP-03 家族（非新 P0/IR）、A62–A64=GL-04a FP 收窄（非 FN、非新 IR/P0）、范围与待 verify。
- **R2（evidence 元数据陈旧，低）**：`docs/l9.5/evidence-counts.json` 在 B13-R2 时 `commit=34efe10e`（B13-R1）/`generated_at=21:52:37` 而 totals=1934（B13-R2；R2 diff 只改 totals）；R4 后 `commit=73a93a51`（D389 docs）/`generated_at=21:57:46` 而 totals=1935；**交付时 `commit=b093ff8c`（D390 docs）/`generated_at=22:08:35`，totals=1940/6/1934/1936（B13-R5；R5 提交/CI 尚待）**。**totals 与报告一致；commit/generated_at 未对齐轮次** → 建议主线下轮更新（避免 verify/证据链误指）。
- **R3（CI 回填滞后，低）**：实查 R28、B11-R4/R5/R6、B12-R1、B13-R1/R2 均已 4/4 success；台账/报告仍写 pending/in_progress（B11-R4/R5/R6、B12-R1、B13-R1/R2、R28 待）；建议回填；**B13-R4 in_progress**；`241cd7dd` failure 已在案。
- **R4（`241cd7dd` Windows DAP 失败，中）**：3 DAP tests failed（`dap.rs` lines 12659/12463/12237；104 passed）；head 是非主线 docs 提交（仅 docs 改动；在 B10-R23/R24 树之上）；其他 3 job success；同日主线全 4/4；DAP 家族有历史时序 flaky。**保留失败记录、不称 clean**；建议 verify/task-143 或免费公开仓重跑 triage；若复现则另立 DAP 问题（非 A59–A64 直接证据）。
- **R5（无全量门/无 clean，中）**：各轮均因 `ai-write.lock` 未跑 `scripts\check.cmd`；只做定向测试+CI；**B10/B11/B12/B13 均无 clean**；B9 clean 36/40 不变；verify 后仍需全量门+CI+verify 才谈 clean（不预判）。
- **R6（verify 未做，中）**：A59–A64 及批 10–16 无 verify 报告；矩阵 `FIXED` 仅代码修复；**待 verify/独立复核**；task-143 是 GL-01/CI/Linux 等，不覆盖；见 §5 可 verify 清单。
- **R7（边界/预期漂移，低）**：**A64** `drop(*b)` 对 `Box<Copy>`：Rust 复制并保留 Box；Man 直接 **E-DROP-COPY 拒**（保守、非不安全；未在 b11r4 探针；verify 可增补边界记录）；**旧 `b11r2/R3_drop_box_field_reject` 在 B11-R4 现允许**（A63 后；README 已标“后续”）；verify 应以 README/b11r3/b11r4 现行预期为准，不把旧探针当失败。
- **计数一致性**：矩阵 125 行/8 类计数、miscompile 27/27、borrow 179、A59–A64 行、evidence totals 1934/1935 均与报告一致；**无未发生轮次结果声明**；B13-R3 docs-only/GL-04c 未关闭；B13-R4/R5 范围外（未审计；R4 CI in_progress；R5 待推/待 CI；不写入本批结论）。

## 5. 可进入 verify 清单（按优先；均 CI 4/4；无 verify 报告；不代签）

1. **P1 — A59/A60/A61（GAP-03/GAP-25 codegen；最高优先）**：B10-R25（A59；`b10r24` A17mut + `b10r26`；emit-ir 无 store/load void；clang 编译）、B10-R27（A60；`b10r27` T1–T3 + U1–U3；GAP-03 残留）、B10-R28（A61；`b10r28` X1–X4；短路/unreachable）；B10-R26（批 10 + A60 发现）。
2. **P2 — A62–A64 / GL-04a drop 收窄**：B11-R2（A62）、B11-R3（A63）、B11-R4（A64；含 Copy/E-DROP-COPY 边界、旧 R3 预期漂移）；B11-R5（13 形状）、B11-R6（嵌套 Box drop + MIR free）。
3. **P3 — GAP-25 批 11–16**：B11-R1（Never 控制流/短路；含发散仅 emit）；B12-R1（mem_replace/swap 8 形 + 自别名拒）；B13-R1（嵌套字段链 drop）；B13-R2（R46 drop 字段 4 形）。
4. **非代码 verify**：**B13-R3**（GL-04c 评估/设计草案；docs-only；**不实现、不关闭 GL-04c**；GL-04c 待 Lead 设计/后续）；**B13-R4/R5 范围外/未审计**（R4 CI in_progress；R5 提交/CI 尚待；待纳入下一审计/verify；A65 不进本批结论）。
5. **verify 前置建议**：补 R1 裁定记录；修 R2/R3；对 R4 做 triage；verify 批次后仍需全量门+CI+verify 才可谈 clean（不预判）；**IR-83 OPEN；不写成安全；非 B9**。

## 6. 状态/边界

- **当前**：GL-07 CLOSED（D385/D386；F1 限定；**整体 1/3；GL-05/06 0/2**；Gate-L **NOT_PASSED**；1.0 未完成；外部人工审计待）；**B10 28/40、B11 6/40、B12 1/40 停；B13 4/40（R1–R2 在范围；R3 docs；R4 范围外）**；**IR-83 OPEN**；**B9 clean 36/40 不变**；**无 B10/B11/B12/B13 clean**；无发布/P0 不 waiver/L2；不预判 v57。
- **本报告**：task-145 只读独立审计（L2）；只写 `docs/l9.5/independent-review-*`；**无付费（$0）**：本地临时 worktree+探针+API 只读；未触发 CI/VM/全量门/锁；未改被审/WIP；不代签/不关 IR/不发布；**非 formal verify**。
- **证据**：报告/台账/矩阵/证据 JSON；GitHub API（CI runs）；独立探针输出（§2）；临时 worktree 快照 `f2d7ec00`/`b580d0c9`/`24824720`/`2e43089e`/`8653e167`；审计快照时间 22:0x–22:2x（B13-R4/R5 于期间出现，范围外；交付时 B13 5/40、矩阵 126、tests 1936）。
