# B9-R33（P36b 第一轮；D320/P36b 前置）——P36 Rust 差分矩阵（主线）+ HashMap 值聚合 N/A 复核；无运行时改动——2026-12-27

> **状态**：D320 加速波次（用户批准：P36a=R31–R32；P36b=R33–R36；P36c/final=R37–R40；每波一次全量门+CI+独立复核/verify+回填；先交 Rust 差分矩阵；FN/P0/未验证必修；低价值保守 FP 冻结→R41+）；**D322：独立 P36 Rust 差分矩阵 `8b4d800a` 验收；冻结 FP 清单已定；R31 clean（verify `50571964`；CI pre-billing）；R32 未 clean（CI 账单阻塞）；P36a 阻塞；R33 未起；用户 CI 决定待**；**D321：CI 账单阻塞（GitHub Actions job 未启动：`recent account payments have failed or your spending limit needs to be increased`；R31 `4bd0e45c` run `52069690900` 为最后成功）**；**D319：docs task-109 验收 `f17cad11`**；**D317：P35 终稿 `e5dcab73` 验收（R21–R30 10/10；verify 10/10）**；**D316：R30 clean**；**D313：R28/R29 clean**；**D310：ManTerm/ManShell 命名（未实现/未冻结）**；**D308：CI 清盘修复**；**D293：状态瘦身**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 32/40；B9-R33 本轮（P36b 第 1 轮）**；**P36=B9 R31–R40（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40；R31 clean；R32 待 CI；R33 本轮；R34–R40 待；tasks 110–112）**；**R33 无运行时改动（矩阵+探针；L2；不写成已验证）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本报告交付物
1. **主线 P36 Rust 差分矩阵**：`docs/l9.5/p36-rust-diff-matrix-2026-12-27.md` + `.json`——69 行（闭包 A1–A19；容器 B1–B19；部分移动 C1–C13；索引/解引用 D1–D11；分支/循环/返回 E1–E7），分类：`CLOSED 53 / FP 9 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2`；与独立矩阵 `docs/l9.5/independent-review-p36-rust-differential-matrix-2026-12-27.md`（`8b4d800a`）及 verify R31/R32 探针（`50571964`）对齐。
2. **HashMap 值聚合 N/A 复核（R33 新证据；解决两个 P36b 未验证必修项）**：`docs/l9.5/p36-rust-diff-probes/`（H33_* 5 例 + README）——`HashMap<i64,i64>` 基线允（`hashmap_insert`/`hashmap_get`/`hashmap_get_or_insert`）；`HashMap<i64, W2>`/`<i64, Wn>` 在类型层 **`E-UNSUPPORTED`**（仅 `i64/i64`；GL-11c 第一刀）。→ **B18 `HashMapInsert`/`HashMapGetOrInsert` 字段来源 = N/A（当前类型层不可构造；非 FN；R26 代码为防御性，不写成已验证）；B19 `HashMapGet` 聚合路径 = N/A（同上）**；`HashMap<i64,i64>` 无含 `&mut` 聚合，无移动/别名族问题；未来 HashMap 聚合值支持另立 GAP（非 IR-83 关闭条件）。
3. **P36b 必修/冻结/ GAP 分类（与 D322 一致）**：**FN 已确认 = 0**（截至 R32；R33 复核后仍 0）；**必修**中 HashMap 两项已判 N/A；其余未验证/复杂项（部分 Rvalue 变体剩余、复杂/循环重初始化、闭包间接 env/多 cap）**接受并冻结→R41+**（不写成已验证）；**低价值保守 FP 冻结清单**：A13/A14/A15/A16(D10)/A17/A18/B6/B7/B13/B14/C12；**GAP-03**：E5/E6（`return t.0`/`return w`/返回引用；v1 无生命周期；非 FN）；**A16/D10（`&mut` 字段移出到局部）**=保守 FP（Rust 允/Man 拒；既有规则；建议冻结，Lead 决定）。

## 2. R33 定向预检（无运行时改动；复用 R32 构建）
- **H33 探针**（`docs/l9.5/p36-rust-diff-probes/`；`lanc --check`）：`H33_hashmap_i64` exit 0；`H33_hashmap_i64_get_or_insert` exit 0；`H33_hashmap_w2_insert`/`H33_hashmap_wn_insert`/`H33_hashmap_agg_get_or_insert` exit 1 + `E-UNSUPPORTED`。
- `cargo test -p lanc --test checks ref`：32 passed / 0 failed（375 filtered out）。
- `borrow_soundness`：**162 passed / 0 failed**（R32 构建；无代码改动）。
- R-12：`b9r33` **11/11**（sha `D39FA742FBBFEA41`）；示例 19：`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`。
- 测试计数不变：总测试 **1894**（1898/6/1892/1894）；`borrow_soundness` 162；`checks` 406；bins 129；诊断码 102；evidence 无需更新。
- **全量门/CI**：本波（P36b=R33–R36）按 D320 **一次全量门+CI** 于波末（R36）；R33 无代码改动，定向预检通过；**CI 仍受 D321 账单阻塞**（docs 提交亦瞬失败）；不跳 CI、不 waiver；R32 未 clean；P36a/P36b 待用户 CI 决定。

## 3. 边界（诚实）
- R33 **无运行时/规则改动**：不新增测试、不改 `check.rs`；仅主线矩阵（MD+JSON）+探针存档+分类；**不把冻结 FP 写成已验证**；不宣称 HashMap 聚合值已支持（实际为类型层不支持）。
- **IR-83 保持 OPEN（不关闭/不新开）**；**R31 clean（D322；verify `50571964`）**；**R32 未 clean（CI 账单阻塞）**；**P36a 阻塞**；**R33 未 clean**（P36b 波次未结束；波次门/CI/复核/verify 待 R36）；**P36b 待 CI 恢复**；**R34–R40 待**；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；无发布；P0 不 waiver；L2；不预判 v57。
- 证据：`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`、`docs/l9.5/p36-rust-diff-probes/`、独立矩阵 `8b4d800a`、verify `50571964`、R32 门/CI 记录；`%TEMP%\b9r33-r12.json`（清理前）。
