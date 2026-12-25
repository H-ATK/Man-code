# GL-05 文档同步：D200/P29 更正——R20 测试 10 拒+5 允；G5 回归；G7 补测；IR-64 真新 FN；R20 CI `51723172241` success（task-80；2026-12-25 12:3x）

> 角色：并行 AI-1 `docs-delivery`（task-80）｜范围：只 docs（manual/README/HTML、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改**设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D200 `6a270f3a`/`c58c3451`；P29 进展/更正；19 §5.23；HANDOFF；Lead task-80；task-79 已收 `56a2d98c`。

## 1. D200 / P29 更正（R20；不写关闭/v42/R21+）

- **R20 测试实际 10 拒+5 允**（**非 9+5**；含 **G5+YD×3**；**G7 补测拒、不在测试**）；R20 报告 §4“9+5”计数误；§1 把 G5 列入“旧 exit0”不准确（R18/R19 已拒）。
- **G5 回归非新 FN**：G5 `*sv=SV(nv)` R18/R19/R20 均拒（回归）；**IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8**（F1/F3/F4/G4/G6/G8 R19=0→R20=1，Rust E0506/E0499；**G7 补测 R19=0→R20=1，Rust E0499，且不在测试**）；**YD 属 IR-63**（R19=0→R20=1；straight/cond/nonstraight/other_elem_write；R1 K4/YC R20=1；YL/YM/YN 允；与 R1 K4/Rust E0506/YC 对齐）。
- **P29（未 commit；待 R20 backfill + R21–R24 到齐加入批次）**：R19 YD 复检 + R20/IR-64 独立复核**通过**（**IR-64 未关闭**）；**IR-63/IR-64/IR-65/IR-66/IR-67 保持 OPEN；不预判 v42**；**通过才关闭 IR-63/IR-64 → 按实际 v42**。
- **R20 CI**：**`51723172241` success（12:28；4 job 全绿；仅 ci）**；**R20 backfill `cfa85843` 已落；R21–R24 待**；P29 批次未提交；R21+ WIP 未触碰；**R20 未 clean/未复核关闭**；**R21–R24 未到齐（不写 R21+）**。
- **v42 不变**：67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P1 0；P0 29/21 闭）；B7 **20/40=50%**；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；29FI 28/1；readiness 4/24；C+4 独立 4/24；GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成；Gate-L NOT PASSED；1.0 未完成。

## 2. R20 报告/verify/docs 更正引用

- **R20 报告**（`ir-64-r20-mut-ref-param-container-and-yd-2026-12-25.md`）：§4 9+5 → **10+5**；§1 G5 不应列“旧 exit0”（R18/R19 已拒；回归）；G7 补测拒、不在测试；真新 FN=F1/F3/F4/G4/G6/G7/G8；YD 属 IR-63；R19 YD 已修。
- **verify task-78 部分 `dd16cf05`/`a47c2916`/`e7b5dd40`（P29/D200 对齐）**：**verify task-78 部分 `dd16cf05`/`a47c2916`/`e7b5dd40`/`e7b5dd40`（P29/D200/D202 对齐；R19 YD+R20–R22；矩阵 45 探针×R18–R22=225/225；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）加入）**：R19 YD/R20 复核通过（**IR-63/IR-64/IR-65/IR-66/IR-67 仍 OPEN；不预判 v42；verify 不代签/不关闭**）；R18/R19/R20 临时构建（未用 target/debug；R21+ WIP 未触碰）；R19 YD：R18/R19 允（直 const0 残留）→ R20 拒（YD1/YD2/YD3 全拒；R1 K4/YC 拒；Rust E0506）；IR-64 真新 FN 7=F1/F3/F4/G4/G6/G7/G8（R19→R20 修）；G5 回归（R18/R19/R20 拒，非新 FN）；G7 补测（不在测试）；R20 测试实际 10 拒+5 允（含 G5+YD×3；非 9+5）；allow G1/G2/G3/H1/H2/H3/YL 保持；Rust IR-64 8 拒+7 允、YD×3/K4/YC E0506；R-12 11/11；R23–R28 回归；B7 54/54 on R20；verify 矩阵 75/75；R20 borrow 90/90（总 1822）；R20 门 991.7s/1822/0/6/146+QEMU 8/8；CI `51723172241` success+回填 `cfa85843` docs-only；**R20 范围 2 文件（`check.rs`+`borrow_soundness.rs`；+208/-26）**；P29 未 commit；**R20 未 clean/未复核收口**；R21–R24 待（不写 R21+）；C+4 不含 R23–R28/B7 R1–R20、冻结/deferred；C+5=A；D193–D200 仅记录；不发布/P0 不 waiver/L2。
- **verify / P29 原述**：R20 CI `51723172241` success；R20 报告/verify 需更正 10+5/G5/G7（D200/P29；**docs 已更正**）；R20 backfill `cfa85843` 已落；R21–R24 待；IR-63/IR-64/IR-65/IR-66/IR-67 OPEN；不预判 v42。
- **D199/task-62 保留**：R20 `e59bfca9`/门 991.7s/1822/0/6/146+QEMU 8/8；D180 `1f793719`（Inno 105P/0F；tar 57/0·91/0；deb/rpm 53/0；GAP-35 OPEN；clean VM 未跑；便携 zip 未改；语言侧 `1f793719` 已实现（D209）；clean VM/便携 zip/编辑器/独立复核未完成；GAP-35 OPEN；不写已验收/已支持/已发布）；D193–D198 保留（设计 26/27 v0.1 未实现/未冻结）；C+4 冻结（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；D178 C+5=A）；D185/D186、D183/D184r、D179/D180 保留；C+3/C+2 不动。
- **R21–R24**：未到齐（不写 R21+）；到齐后另批；不写 R25+。

## 3. 文档 / HTML / 证据

- 文档同步：README v0.4.0+§22/§24（D200/P29 更正）；第 18 章 §18.18；第 15 章 §15.3；第 14/16/17 章；教程 §7.2+维护注；新 `gl-05-d200-r20-correction-docs-sync-2026-12-25.md`；r20 同步记录、c4 sync §18/19、requests、plan §35、b6 §24、gl-06/dogfood、gl-07 §0.17、correction §18、archive §18/19。
- **当前 HTML 339,516 B / SHA256 `781bc71dbb0bbc7ea6608fb84a0e9c6c55efb30f6f58f8a88772d7382c1b769c` @2026-12-25 12:31:39**（md 160,643 B@12:31:38）；归档 19 份 HTML + README/SHA256SUMS（19/19 MATCH）；`-d200` 仅快照：示例 34/34、教程 19/19、片段 33/33；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写**：IR-63/IR-64 已复核/已关闭；v42；R21+ 结果；R19/R20 已 clean/已复核关闭；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已实现/已验收/已支持；29/29；GAP-03 关闭；D193–D196 已实现/已支持/已冻结；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：R20 backfill；P29 commit（R20 backfill + R21–R24 到齐）；R21–R24（未到齐；不写 R21+）；task-62 clean VM（GAP-35 OPEN）；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
