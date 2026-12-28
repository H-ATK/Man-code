# task-175：**P-462 修复复核 → FIXED（限定；待独立复核）**；B17 R30/R32–R39 代表探针 **81/81**；CI R30/R32/R33 新 success → B17 **31 success / 6 in_progress**；终稿计数/矩阵/R-12/BI 核对；**B17 clean 0/40 不追溯；不称 clean；不关 IR-83/GL-04c**

> 角色：verify-release（task-175；B17 收口后；空窗；未占锁；B18 未触碰；无付费）。**B17 非 B9；不关 Gate/不代签/不称安全；D398 待用户。**
> **结论**：①**P-462 修复 verify 独立复跑支持 FIXED（限定）**：终稿二进制 `A663570B97F1AF14`（00:04:21；`c2f4d960..HEAD` 非测试源码 diff 空）；**V1–V7 单跑 7/7 + 4 O 级 28/28**（20/20/20/20/99/30/20）；**`cargo test -p l-mir` 全过**（1+21+6+26 passed，0 failed，0.6s）；**目标 test `b17_r35_p462_field_index_regression` 1 passed**（143 filtered，16.36s）；**miscompile list = 144 tests**。**修前缺陷 `b17r9-defect/` 保留（README+V1+V4）且不入套件**（仅 `miscompile_probes.rs:5032` 注释 1 处引用，无测试数据）；当前二进制上 V1/V4 rc=20（已修）。**P-462 仍 FIXED-待独立复核；不关 IR-83、不关 GL-04c、不 waiver。** ②**B17 R30–R34/R36–R39 探针 81/81**（9 目录×9；README 表自动解析）；**CI**：R30 `52329373808`、R32 `52330426802`、R33 `52331057272` **新 completed/success**；R34–R39 仍 in_progress（6）；B17 = **31 success / 6 in_progress**（att1 R11/R12/R22 保留，att2 success）；**B17 CI 未全绿 → 不称 clean**。③终稿核对：tests **2070**、miscompile **144**、矩阵行 **129**、borrow **179**、**R-12 11/11 重跑**（当前二进制）、**BI sha `58cd568f…`**（contract-bi PASS 0 fail/1 warn/2 info）。④**B17 clean 0/40 不追溯；不称 clean；不关 Gate；无付费；未占锁/未动 B18。**

## 1. P-462 修复复核（D429 P1 codegen bug；GAP-25/GL-11j；非新 IR/P0）

- **修复**：B17-R35 `c2f4d960`；`crates/l-mir/src/lower.rs` 读/写两处 `Index` 改用 `lower_array_index`（带投影下标发临时局部）；+14/−8；V1–V7 回归入 `miscompile_probes.rs`（`b17_r35_p462_field_index_regression`）。
- **V1–V7 重跑**（`--run`）：单跑 **7/7**；**4 O 级（-O0/-O2/-O3/-Os）28/28**；期望 V1=20、V2=20、V3=20、V4=20、V5=99、V6=30、V7=20；stderr 空。
- **`cargo test -p l-mir`**：rc=0，0.6s；1+21+6+26 passed（0 failed）。
- **目标 test**：`cargo test -p lanc --test miscompile_probes b17_r35` → **1 passed**；143 filtered；16.36s；**list = 144 tests**。
- **修前缺陷保留**：`docs/l9.5/p36-rust-diff-probes/b17r9-defect/`（README.md、V1、V4）；**不在套件**（唯一引用为 `miscompile_probes.rs:5032` 的 ⚠ 注释）；当前二进制上 V1/V4 rc=20（修前 clang invalid IR 记录见 fix 报告，未本地重建旧二进制）。
- **verify 结论**：**FIXED（限定）**——独立复跑支持修复；**未跑完整 workspace/全量门/CI 4/4**；**仍 FIXED-待独立复核**；**不关 IR-83/GL-04c；不 waiver**。

## 2. B17 代表探针 / CI 回填

- 探针 **81/81**：b17r30（9/9）、b17r31（9/9）、b17r32（9/9）、b17r33（9/9）、b17r34（9/9）、b17r36（9/9）、b17r37（9/9）、b17r38（9/9）、b17r39（9/9）；+ V1–V7 28/28 → 共 **109/109**。
- **CI（00:33 快照）**：R30 `d02539e2` `52329373808` att1 **success**；R32 `e4f2c1e1` `52330426802` att1 **success**；R33 `0b28e5a9` `52331057272` att1 **success**；**R34 `52331586934`、R35 `52333617145`、R36 `52334072503`、R37 `52334621999`、R38 `52335188213`、R39 `52335845231` 均 att1 in_progress**；R40 docs-only；R11/R12/R22 att1 failure 保留（att2 success）。
- B17 = **31 success + 6 in_progress**（终稿口径 28/9 → 新 3 success）；**CI 未全绿 → 不称 clean**。

## 3. 终稿计数/矩阵/BI/R-12 核对

| 项 | 核对 |
|---|---|
| tests | manifest **2070**；evidence gate_expected **2070**（tests 2074、ignored 6、cargo_passed 2068） |
| miscompile | **144**（`--list` 144 tests；evidence `lanc/miscompile_probes=144`） |
| 矩阵 | **129 行**（JSON rows=129；summary 数字键 163/r161–r198；MD 批 110） |
| borrow | **179**（evidence `lanc/borrow_soundness tests=179`） |
| R-12 | **11/11 重跑**（`scripts/verify-r12-ir42-repro.ps1` 当前二进制 `A663570B`；correct=11，mismatch=0，fp=0，fn=0） |
| BI sha | **`58cd568f9d7941095e5550511c79bbdb0454f3003c2e8bc159e159f5a3cf5194`**（contract-bi CheckOnly：single-source PASS；0 fail/1 warn/2 info PASS；warn=source_only_types Once/SpinLock，B14 M1 新类型） |

## 4. 边界 / 残余

1. **B17 clean 0/40 不追溯**（全量门未跑；锁 busy 全期）；**不称 clean**；不关 Gate；不预判 B18。
2. **P-462**：FIXED 待独立复核；未做完整 workspace/全量门；未关闭 IR-83/GL-04c；不 waiver；P-462 归 GAP-25/GL-11j P1 codegen（非新 IR/P0）。
3. CI：R34–R39 仍 in_progress；R35（修复轮）CI 未落；R11/R12/R22 att1 failure 保留。
4. 未重建修前二进制（缺陷基线引 fix 报告）；b17r9-defect 原归档未改。
5. **B18 未触碰**：未占 `ai-write.lock`；探针/测试只读（cargo 运行于 B18 启动前空窗；快照后 B18 有 cargo/rustc 进程，未再 cargo）；无付费。
6. B17 非 B9；B13/B14/B15/B16 各自 clean 口径不变；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 5. 证据

本报告 + `verify-task-175-p462-b17-final-2026-12-29.json`；归档 `Man大文件\task-175-p462-b17-final-2026-12-29\`（`t175-p462-probes.txt`、`t175-b17-r30-r39-probes.txt`、cargo 输出、R-12 结果、SHA256SUMS）。关联：`b17-r35-p462-fix-2026-12-29.md`、`b17-final-2026-12-29.md`、`mainline-40-rounds-2026-12-29-b17.md`。
