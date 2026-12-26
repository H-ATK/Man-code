# GL-05 文档同步：B9-R7 收口（B9 7/40；array X3/X4 FP 收口；无新 IR）；RB4 动态下标→B9-R8+；B9-R8 WIP；P33 R1–R7 复核/verify；v55 保持（task-97；2026-12-27；不预判 v56）

> **D249 更新**：B9-R8 收口（B9 8/40；`e14aa219`；门 773.0s/1869；CI `51977521469` success；borrow 137；verify `1711b54c` 38/38；P33h `a3b1eb37`）；RB4 动态下标 FP 收口；D13 字段读下标→B9-R9+；R7 RB4 探针更正；B9-R9 WIP；见本文件 §3。
>
> **D251 更新**：B9-R9 收口（B9 9/40；`9c3a72df`；门 781.0s/1870；CI `51981052868` success；borrow 138；verify `85e8d379` 44/44；P33i `099a12b6`）；字段读下标无关根 G2/G3/G6；D13 更正非 FP；P-261 回退；B9-R10 WIP；见 `gl-05-b9-r9-field-index-d13-docs-sync-2026-12-27.md`；下文本节保留 D248–D249 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-97）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R8+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D248 `e72069c0`；B9-R7 `91b62647`/回填 `4f240ea0`；verify `44316d4b`；P33g `7b114354`；`b9-r7-array-elem-same-element-args-2026-12-27.md`；B9 台账 `mainline-40-rounds-2026-12-26-b9.md`；Lead task-97。**B9-R8 WIP（不写结果）；R9–R40 待；P33 未收口**：不写 B9 R8+ 结果/v56；提交前报窗口。

## 1. B9-R7 收口（B9 7/40）/ array X3/X4 FP 收口 / P33g / B9-R8 WIP

- **B9-R7 收口（B9 7/40=17.5%）**：`91b62647`/回填 `4f240ea0`；门 **786.4s/1868/0/6/146+QEMU 8/8**；CI **`51975097287` success**；borrow 135→**136**；测试 1868；R-12 11/11；B9-R7=**array X3/X4 FP 收口：数组元素接收者同元素/同字段实参允许**：X3/X4/AR4/AR5/AR9/AR10/AR16 允；AR3/AR15/RB1/RB2/X1/X2/X5/X6/X7/Vec X3/X4 拒；空/动态下标 **RB4 仍 FP→B9-R8+**；`l-mir lower.rs`；**R7 无新 IR**；B9-R8 WIP；R9–R40 待；B7 归档 29/40。
- **verify `44316d4b` / P33g `7b114354`**：B9-R7 独立 verify 40/40（20 探针×B9R6/R7）；**array X3/X4 FP 收口：X3/X4/AR4/AR5/AR9/AR10/AR16 R6 拒→R7 允（Rust 允；同元素/同字段实参）**；AR3/AR15（同字段 &mut，Rust E0499）、X1/X5 保持拒；**RB4 动态下标（fn 参数）仍拒 FP→R8+**；Vec X3/X4 非 FP 拒；H1（IR-82）/E2（IR-81）/M4（IR-80）拒；H6/D2/A1 允；Rust 20=9 拒+11 允；**R1–R6 各 2 diff（均 array X3/X4 拒→允；预期 FP 修复；共 12）**；B8 171、B7 old55/54/66 全 0 diff；**B7 66 R7 0 diff**；R7 无新 IR；**array X3/X4 FP→B9-R7+ 已收口；R8+ 余 RB4 FP**；P33g 复核通过（array X3/X4 FP 收口；无新 IR；RB4 动态下标→B9-R8+；B9 7/40；R8 WIP；v55）；**P33g 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify `44316d4b` 覆盖**。
- **B9-R8 WIP（不写结果）**：R8 构建中；**未收口/未复核；不写 R8 结果/门/CI/回填/borrow/测试**；B9 7/40；R9–R40 待；**RB4 动态下标仍 FP→B9-R8+**；Vec X3/X4 仍拒（非 FP）。
- **P33 = B9 R1–R10**：R1 复核/verify（P33a `b0933123`/verify `680605c7`；44/44）；R2 复核/verify（P33b `36116c04`；verify `6c31c0c9`：32/32）；R3 复核/verify（P33c `b1ff8601`；verify `6c31c0c9`：38/38）；R4 复核/verify（P33d `f2c34043`/verify `67f53b0e`：38/38）；R5 复核/verify（P33e `a9aada7b`/verify `33b3cd11`）；R6 复核/verify（P33f `9376e426`/verify `bdf438a5`：48/48）；**R7 复核/verify（P33g `7b114354`/verify `44316d4b`：40/40；array X3/X4 FP 收口；无新 IR；诚实边界）**；**R8–R10 待**；P33 终稿待 R1–R10；**不预判 v56**。
- **v55 保持**：**82 findings / CLOSED_BY_REVIEW 66 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67（66+CWL 1）；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW；**不预判 v56**；无 P0 waiver。

## 2. B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.22 + §43（§42 标注 D248/R7 收口/array X3/X4 收口见 §43）；第 18 章 v55/B9-R7/B9-R8 行 + §18.40；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-b9-r7-array-x3x4-closed-docs-sync-2026-12-27.md`；上一批记录加 D248 注；c4 §42、requests、plan §59、b6 §48、gl-06/dogfood、gl-07 §0.41、correction §42、archive §50。
- **保留**：D215–D248、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED、v47/v48/v49/v50/v51/v52/v53/v54 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R8+ 结果（B9-R8 WIP 未审；R9–R40 待；P33 未收口）；RB4 已修；v56；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：B9-R8 收口/回填/CI/复核（P33h 到齐后写）；B9-R9–R40；P33（B9 R1–R10；R8–R10 待）；RB4 动态下标 FP；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。

## 3. D249 追加：B9-R8 收口（B9 8/40；RB4 动态下标 FP 收口；无新 IR）；D13 字段读下标→B9-R9+；R7 RB4 探针更正；B9-R9 WIP；P33h

- **B9-R8 收口（B9 8/40=20%）**：`7910c7d4`/回填 `e14aa219`；门 **773.0s/1869/0/6/146+QEMU 8/8**；CI **`51977521469` success**；borrow 136→**137**；测试 1869；R-12 11/11；B9-R8=**动态下标数组元素实参允许：RB4 等 FP 收口**：D1/D2/D3/D4/D6/D8/D9/D12 允；D5/D10/D11 拒；**D13 `a[p.a].r.b` 字段读下标仍拒（FP→B9-R9+）**；字段下标/调用仍 FP→B9-R9+；`l-mir lower.rs`；**R8 无新 IR**；B9-R9 WIP；R10–R40 待。
- **verify `1711b54c` / P33h `a3b1eb37`**：B9-R8 独立 verify 38/38；**RB4/动态下标实参 FP 收口：D1/D2/D3/D6/D8/D12 R7 拒→R8 允（Rust 允）**；D5/D10 同字段动态 `&mut`（Rust E0499）、D11 根 p（E0503）保持拒；**D13 字段读下标仍拒（FP→R9+；Rust 需 usize）**；R7 X3/AR3/X1、Vec X3/X4、H1（IR-82）/E2（IR-81）/M4（IR-80）保持；H6/D2/A1 允；Rust 18=10 拒+8 允（D13 未编译）；**更正：R7 的 RB4 用 `&[W24;2]` 切片参数探针无效（Man E-TYPE-MISMATCH；R7 报告 RB4 注记更正）；实际 RB4=D1 动态下标实参，R7 拒→R8 允已实测**；R7/R6/R5/R4/R3/R2/R1 探针、B8 171、B7 old55/54/66 全 0 diff；R8 无新 IR；P33h 复核通过（RB4 动态下标 FP 收口；无新 IR；D13 字段下标→B9-R9+；B9 8/40；R9 WIP；v55）；**P33h 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify `1711b54c` 覆盖**。
- **B9-R9 WIP（不写结果）**：R9 构建中；未收口/未复核；**不写 R9 结果/门/CI/回填/borrow/测试**；B9 8/40；R10–R40 待；D13 字段读下标仍 FP→B9-R9+；Vec X3/X4 仍拒（非 FP）。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。
- **P33 = B9 R1–R10**：R1–R7 复核/verify；**R8 复核/verify（P33h `a3b1eb37`/verify `1711b54c`：38/38；RB4 动态下标 FP 收口；D13→R9+；R7 RB4 探针更正；诚实边界）**；**R9–R10 待**；P33 终稿待 R1–R10。
