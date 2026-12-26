# GL-05 文档同步：B9-R9 收口（B9 9/40；字段读下标无关根 G2/G3/G6；D13 更正非 FP；P-261 回退）；G1/G4/G5/G8b/G9b FP→B9-R10+；B9-R10 WIP；P33 R1–R9（task-98；2026-12-27；不预判 v56）

> **D252 更新**：B9-R10 收口（B9 10/40；`50c6e1aa`；门 799.3s/1872；CI `51984219172` success；borrow 140；verify `6a0d9dcd` R10 44/44 + P33 终稿 10/10 PASS；P33j 待）；B9-R11 WIP；见 `gl-05-b9-r10-p33-final-docs-sync-2026-12-27.md`；下文本节保留 D251 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-98）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R10+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D251 `347e10a9`；B9-R9 `034556fa`/回填 `9c3a72df`；verify `85e8d379`；P33i `099a12b6`；`b9-r9-field-index-unrelated-root-2026-12-27.md`；B9 台账 `mainline-40-rounds-2026-12-26-b9.md`；Lead task-98。**B9-R10 WIP（不写结果）；R11–R40 待；P33 未收口**：不写 B9 R10+ 结果/v56；提交前报窗口。

## 1. B9-R9 收口（B9 9/40）/ D13 更正 / P-261 / P33i / B9-R10 WIP

- **B9-R9 收口（B9 9/40=22.5%）**：`034556fa`/回填 `9c3a72df`；门 **781.0s/1870/0/6/146+QEMU 8/8**；CI **`51981052868` success**；borrow 137→**138**；测试 1870；R-12 11/11；B9-R9=**字段读下标：无关根 `a[o.i]` 放行（G2/G3/G6 允）；被借用根 `a[p.a]` 拒=E0503（D13 更正非 FP；R8/D249 FP 标注更正；G7 更正：R8 已允；非 R9 变化）；无关根实参 G1/G4/G5/G8b/G9b 仍 FP→B9-R10+**；**R9 曾放宽实参→X1/X2/X5/X6/X7 变允（新 FN）已回退（P-261）；最终 R9 无新 FN**；`l-mir lower.rs`；**R9 无新 IR**；B9-R10 WIP；R11–R40 待；B7 归档 29/40。
- **verify `85e8d379` / P33i `099a12b6`**：B9-R9 独立 verify 44/44（22 探针×B9R8/R9）；**G2 `a[o.i].r.bump(a[0].r.b+1)`、G3 `a[o.i].r.add_mut(&mut *a[0].s)`、G6 `a[0].r.bump(a[o.i].r.b+1)` R8 拒→R9 允（Rust 允）**；G7 已允；**D13/X1s/X2i 被借用根字段读拒=E0503 对齐（D13 分类更正非 FP；R8/D249 FP 标注更正）**；**无关根实参 G1 `a[0].r.bump(o.i)`/G4/G5/G8b/G9b 仍拒 FP→R10+**；X1/X5/AR3/Vec X3/H1（IR-82）/E2（IR-81）/M4（IR-80）保持拒；R8 D1/R7 X3/A1 允；Rust 22=10 拒+12 允（D13 用 p.a as usize 类比 E0503）；R8/R7/R6/R5/R4/R3/R2/R1 探针、B8 171、B7 old55/54/66 全 0 diff；**R9 曾放宽实参→X1/X2/X5/X6/X7 变允（新 FN）已回退；最终 R9 无新 FN；P-261**；R9 无新 IR/候选；P33i 复核通过（字段读下标无关根放行；D13 更正非 FP=E0503 对齐；G7 更正；无新 IR；无关根实参→B9-R10+；B9 9/40；R10 WIP；v55）；**P33i 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify `85e8d379` 覆盖**。
- **B9-R10 WIP（不写结果）**：R10 构建中；**未收口/未复核；不写 R10 结果/门/CI/回填/borrow/测试**；B9 9/40；R11–R40 待；**G1/G4/G5/G8b/G9b 无关根实参仍 FP→B9-R10+**；Vec X3/X4 仍拒（非 FP）。
- **P33 = B9 R1–R10**：R1–R8 复核/verify（P33a–P33h）；**R9 复核/verify（P33i `099a12b6`/verify `85e8d379`：44/44；字段读下标无关根 G2/G3/G6；D13 更正非 FP=E0503；G7 更正；G1/G4/G5/G8b/G9b→R10+；P-261 回退；无新 IR；0 diff；诚实边界）**；**R10 + P33 终稿待**；**不预判 v56**。
- **v55 保持**：**82 findings / CLOSED_BY_REVIEW 66 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67（66+CWL 1）；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW；**不预判 v56**；无 P0 waiver。

## 2. B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.24 + §43（§42 标注 D251/R9 收口见 §43）；第 18 章 v55/B9-R9/B9-R10 行 + §18.42；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-b9-r9-field-index-d13-docs-sync-2026-12-27.md`；上一批记录加 D251 注；c4 §44、requests、plan §61、b6 §50、gl-06/dogfood、gl-07 §0.43、correction §44、archive §52。
- **保留**：D215–D251、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED、v47/v48/v49/v50/v51/v52/v53/v54 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R10+ 结果（B9-R10 WIP 未审；R11–R40 待；P33 未收口）；G1/G4/G5/G8b/G9b 已修；v56；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：B9-R10 收口/回填/CI/复核（P33j 到齐后写）；B9-R11–R40；P33（B9 R1–R10；R10 + 终稿待）；G1/G4/G5/G8b/G9b 无关根实参 FP；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
