# GL-05 文档同步：IR-80 → CLOSED_BY_REVIEW；v51 80/OPEN 7（closed 65；P0 42/39）；B9-R3 收口（B9 3/40）；array X3/X4→B9-R5+；B9-R4 WIP；P33 R1–R3 复核/verify（task-95；2026-12-26 23:2x；不预判 v52）

> **D240 更新**：B9-R4 收口（B9 4/40；`14d14947`；门 825.4s/1865；CI `51967012510` success；borrow 133）；P33d `f2c34043`/verify `67f53b0e`（38/38；B3/B6 R3 已允）；array X3/X4→B9-R5+；B9-R5 WIP；v51 保持；见 `gl-05-b9-r4-closed-r5-wip-docs-sync-2026-12-26.md`；下文本节保留 D239 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-95）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R4+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D239 `02071689`；`d49d821b`/`6a9bebe5`；verify `6c31c0c9`；independent P33c `b1ff8601`；B9-R3 `b127669d`/回填 `1c54e2e1`；B9-R4 `22bf0702`；`ir-80-r3-loop-backedge-ref-root-fn-2026-12-26.md`；`independent-review-p33c-b9-r3-ir80-2026-12-26.md`；`b9-r4-ref-field-assign-mut-2026-12-26.md`；Lead task-95。**B9-R4 WIP（不写结果）；R5–R40 待；P33 未收口**：不写 B9 R4+ 结果/v52；提交前报窗口。

## 1. IR-80 → CLOSED_BY_REVIEW / v51（D239）

- **IR-80 → CLOSED_BY_REVIEW [P0]（D239）**：B9-R3 `b127669d`/回填 `1c54e2e1` 保守收口；verify `6c31c0c9`；independent P33c `b1ff8601` 复核通过；M4/N4/N8/P1/P2/P3/P4 B9-R2 允→R3 拒（Rust E0503）；`loop_uses_any` 可达表保守收口；N2/N7/M3/N9/P5/M1 保持允；N3/N5/N6 保持拒；**array X3/X4 仍 FP→B9-R5+**；Vec X3/X4 非 FP；**B9-R3 无其它新 P0**；R4+ 根解析；IR-78/IR-79 保持 CLOSED_BY_REVIEW。
- **v51**：**80 findings；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 65（64+CWL 1）；P0 42/39 闭**（计数更正 `6a9bebe5`：closed_total 65；`d49d821b` 补记）；**不预判 v52**；无 P0 waiver；IR-48..62 CLOSED；IR-63..80 CLOSED_BY_REVIEW。
- **B9-R3 收口（B9 3/40=7.5%）**：`b127669d`/回填 `1c54e2e1`；门 **862.9s/1864/0/6/146+QEMU 8/8**；CI **`51964280244` success**；borrow 131→**132**；测试 1864；R-12 11/11；B9-R3=循环回边字段引用读+根 FN；B9-R4 WIP；R5–R40 待；B7 归档 29/40。

## 2. B9-R4 WIP（不写结果）/ P33 R1–R3 复核/verify

- **B9-R4 WIP（不写结果）**：`22bf0702`；经 `&mut` 引用字段赋值（`w.r.a = 9`/`+=`）不再要求 `let mut w`（FP 修复；R21 S4 报告更正；`l-hir check.rs` `behind_shared` + Field/Index mutability）；**门/CI 待回填；未收口/未复核**；**不写 R4 结果/borrow/测试/门/CI**；B9 3/40；R5–R40 待；array X3/X4 仍 FP→B9-R5+。
- **P33 = B9 R1–R10**：**R1 复核/verify**（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允）；**R2 复核/verify**（P33b `36116c04`；verify `6c31c0c9`：16 探针×B9R1/R2=32/32；S7/S7b/S7c R1 拒→R2 允；S7e/S7f R1 已允（报告更正）；S7d/S7g 拒；Rust 16=5 拒+11 允）；**R3 复核/verify**（P33c `b1ff8601`；verify `6c31c0c9`：19 探针×B9R2/R3=38/38；IR-80 M4/N4/N8/P1/P2/P3/P4 R2 允→R3 拒；Rust 19=12 拒+7 允；R2/R1 探针、B8 171、B7 175 0 diff）；**R4–R10 待**；P33 终稿待 R1–R10；**不预判 v52**。
- **B9-R3 收口（保留）**：`b127669d`/回填 `1c54e2e1`；门 862.9s/1864；CI `51964280244` success；borrow 132；R3 无其它新 P0；IR-80 → CLOSED_BY_REVIEW；array X3/X4→B9-R5+；Vec X3/X4 非 FP。

## 3. B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.15 + §38（§37 标注 D239/IR-80 收口/v51 见 §38）；第 18 章 v51/IR-80/B9-R3/R4 行 + §18.33；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-ir80-closed-v51-b9-r3-r4-docs-sync-2026-12-26.md`；上一批记录加 D239 注；c4 §36、requests、plan §53、b6 §42、gl-06/dogfood、gl-07 §0.35、correction §36、archive §44。
- **保留**：D215–D239、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80 CLOSED、v47/v48/v49/v50 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R4+ 结果（B9-R4 WIP 未审；R5–R40 待；P33 未收口）；array X3/X4 已修；v52；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：B9-R4 收口/回填/CI/复核；B9-R5–R40；P33（B9 R1–R10；R4 待）；array X3/X4 保守 FP；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
