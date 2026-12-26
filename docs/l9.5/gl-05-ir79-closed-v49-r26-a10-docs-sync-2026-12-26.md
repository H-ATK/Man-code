# GL-05 文档同步：R26 收口；IR-79 → CLOSED_BY_REVIEW；v49 79/OPEN 7；A10 更正；R27 WIP（task-87 后续；2026-12-26 20:0x；不预判 v50）

> **D231/D232 更新**：R27 收口（B8 27/40）+ X3/X4 更正；R28 收口（B8 28/40）；Z3/Z4 FP 收口；array X3/X4→R29+；R29 WIP；P32e/P32f；v49 不变；见 `gl-05-r27-r28-p32e-p32f-r29-wip-docs-sync-2026-12-26.md`；下文本节保留 D229/D230 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-87 后续）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R27+/R28+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D229 `c3f43b49`；D230 `61fc9b4f`；R26 `31282152`/回填 `1976aece`；verify `28220d81`；independent P32d `4bafb40d`；`docs/l9.5/ir-79-*`、`b8-r26-*`；Lead。**R27 WIP；R28–R31 待；P32 未收口**：不写 X3/X4/Z3/Z4 已修/R27+ 结果/v50；提交前报窗口。

## 1. R26 收口 / IR-79 → CLOSED_BY_REVIEW / v49（D229/D230）

- **R26 收口**：`31282152`/回填 `1976aece`；门 **1010.6s/1858/0/6/146+QEMU 8/8**；CI **`51941099709` success**；borrow 125→**126**；测试 1858；R-12 11/11；**B8 26/40=65%**；R26=数组元素字段引用读 FP 修复（A1–A4/A10b R25 拒→R26 允；A8/A9/A11 保持拒）+ IR-79 保守收口；R26 无其它新 P0；R27 WIP；R28–R31 待；B7 归档 29/40。
- **IR-79 → CLOSED_BY_REVIEW [P0]（D230；P31/v45、P32c/v47 不变）**：R26 保守收口：**X1/X2/X5/X6/X7 R25 允→R26 拒**（Rust E0503/E0499）；X8/Z6 保持拒；Z1/Z2/Z5 允；结构体保持；**X3/X4（Rust 允但 R26 拒）与 Z3/Z4（数组，Rust 允但 R26 拒）保守 FP→R27+**（非 P0/不属 IR-79）；R26 无其它新 P0；**R27+ 根解析/实参分析/复核**。
- **A10 更正（D230）**：R26 报告 §4 把 A10（if 条件分支）列“R25 拒→R26 允”过宽；verify/independent 一致：**A10 R25/R26 均允（0→0）**；实际变化=**A1–A4 + `array_plain_field`（A10b）**；A8/A9/A11 保持拒；R26 报告已加 Lead correction；P32 终稿记录；台账同步更正。
- **verify `28220d81`**：25 探针×R25/R26=**50/50**；IR-79 X1/X2/X5/X6/X7 R25 允→R26 拒；X8/Z6 拒；Z1/Z2/Z5 允；X3/X4 R25 允→R26 拒（保守 FP；Rust 允）；Z3/Z4 数组 R25 允→R26 拒（保守 FP；Rust 允→R27+）；A1–A4/A10b R25 拒→R26 允；A5/A6/A7 允；A10 if 形态 R25/R26 已允（报告 A10 未复现；A10b 为变化）；A8/A9/A11 拒（Rust E0503）；Rust 25=9 拒+16 允；R25 探针/B8 171/B7 175 R25→R26 0 diff；crates `check.rs` +81/-6、`l-mir/lower.rs` +12/-4、`borrow` +174；R26 已收口；R27 WIP。
- **independent P32d `4bafb40d`**：B8 R26/IR-79 复核通过；**IR-79 → CLOSED_BY_REVIEW [P0]**；残余 X3/X4/Z3/Z4 保守 FP→R27+；R27–R31 待；**D230 Lead 登记/收口**。
- **v49**：**79 findings；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64（63+CWL 1）；P0 41/38 闭**；IR-48..62 CLOSED；IR-63..79 CLOSED_BY_REVIEW；**不预判 v50**；无 P0 waiver。
- **P32 = B8 R22–R31**：R22–R26 已复核/verify（P32a–P32d；verify `92ab3b70`/`06c64e2c`/`55b2040d`/`28220d81`）；**R27 WIP（不写结果）；R28–R31 待**；P32 终稿待 R22–R31 齐；**不预判 v50**。

## 2. task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **repair task-88**：`0a999265`+`58256df1`；便携 zip `install.ps1` 先卸后装；10 文件。
- **独立 verify task-89（`d89db2aa`）通过**：新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

## 3. 教程 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.10 + §33（§32 标注 D229/D230 见 §33）；第 18 章 v49/IR-79/R26 行 + §18.28；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-ir79-closed-v49-r26-a10-docs-sync-2026-12-26.md`；上一批记录加 D229/D230 注；c4 §31、requests、plan §48、b6 §37、gl-06/dogfood、gl-07 §0.30、correction §31、archive §39。
- **保留**：D215–D230、R24/R25/R26 收口、IR-78/IR-79 CLOSED、v47/v48 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：X3/X4/Z3/Z4 已修/R27+ 结果（R27 WIP 未审；R28–R31 待；P32 未收口）；v50；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：R27 收口/回填/CI/复核；R28–R31；P32 终稿（R22–R31）；X3/X4/Z3/Z4 保守 FP/R27+ 根解析；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
