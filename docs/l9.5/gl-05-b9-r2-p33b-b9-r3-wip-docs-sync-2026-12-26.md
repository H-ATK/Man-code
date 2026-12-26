# GL-05 文档同步：B9-R2 收口（B9 2/40；P33b）；S7 已收口；array X3/X4 FP→B9-R3+；B9-R3 WIP；P33 进度（task-95；2026-12-26 22:5x；不预判 v50）

> **D238 更新**：IR-80 [P0] OPEN / v50（80/OPEN 8；P0 4；closed 64；P0 42/38）；B9-R3 收口（B9 3/40；`1c54e2e1`；门 862.9s/1864；CI `51964280244` success；borrow 132）；array X3/X4→B9-R4+；B9-R4 WIP；见 `gl-05-ir80-v50-b9-r3-closed-docs-sync-2026-12-26.md`；下文本节保留 D237/R3 WIP 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-95）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R3+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：B9-R2 `7fa90759`/回填 `e958ce17`；P33b `36116c04`；B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；`b9-r2-nested-reborrow-field-2026-12-26.md`；`independent-review-p33b-b9-r2-2026-12-26.md`；Lead task-95。**B9-R3 WIP（不写结果）；R4–R40 待；P33 未收口**：不写 B9 R3+ 结果/array X3/X4 已修/v50；提交前报窗口。

## 1. B9-R2 收口 / P33b / B9 2/40（D237）

- **B9-R2 收口（B9 2/40=5%）**：`7fa90759`/回填 `e958ce17`；门 **827.5s/1863/0/6/146+QEMU 8/8**；CI **`51961728155` success**；borrow 130→**131**；测试 1863；R-12 11/11；B9-R2=嵌套重借用 `r2=&mut *r`（B7-R3 字段续借豁免；B9-R1 边界 FP 修复）：S7/S7b/S7c/S7e/S7f 允；S7d/S7g 拒；B7-R3 容器整体借用保持拒；array X3/X4 仍 FP→B9-R3+；Vec X3/X4 非 FP；`check.rs` B7-R3 `field_reborrow`；**B9-R2 无新 IR**；**S7 已收口**（B9-R1 遗留）；B9-R3 WIP；R4–R40 待。
- **P33b `36116c04`**：independent P33b——B9-R2 复核通过（嵌套重借用字段续借 FP；无新 IR；**S7e/S7f 更正**（R1 已允；R2 报告更正））；array X3/X4→B9-R3+；B9 2/40；R3 WIP；v49 不变（不预判 v50）。
- **P33 = B9 R1–R10 进度**：**R1 已复核/verify**（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；S4/S5/S6 修；S7+array X3/X4→B9-R2+；无新 IR）；**R2 已复核**（P33b `36116c04`）；**R2 verify 待（按实际；task-93）**；R3–R10 待；P33 终稿待 R1–R10；**不预判 v50**。
- **B9-R3 WIP（不写结果）**：lock `mainline B9-R3`；array X3/X4 等待 R3+；**未收口/未复核；不写 B9 R3+ 结果**；B9-R4–R40 待。

## 2. v49 / B8-P32 归档 / task-89 / 教程 / 不写（保留）

- **v49 不变**：**79 findings；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64（63+CWL 1）；P0 41/38 闭**；IR-78/IR-79 CLOSED_BY_REVIEW；**不预判 v50**；无 P0 waiver。
- **B8/P32 归档**：B8 归档 29/40（R1–R29；R30–R40 未跑）；P32 归档完成（R22–R29；R29 verify `f1df908c`；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.13 + §36（§35 标注 D237/最新 B9-R2 见 §36）；第 18 章 B9-R2 行 + §18.31；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-b9-r2-p33b-b9-r3-wip-docs-sync-2026-12-26.md`；上一批记录加 D237 注；c4 §34、requests、plan §51、b6 §40、gl-06/dogfood、gl-07 §0.33、correction §34、archive §42。
- **保留**：D215–D237、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79 CLOSED、v47/v48/v49 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R3+ 结果（B9-R3 WIP 未审；R4–R40 待；P33 未收口）；array X3/X4 已修；v50；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：B9-R3 收口/回填/CI/复核；B9-R4–R40；P33（B9 R1–R10；R2 verify）；array X3/X4 保守 FP；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
