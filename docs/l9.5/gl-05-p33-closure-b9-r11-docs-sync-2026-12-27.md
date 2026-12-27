# GL-05 文档同步：P33（B9 R1–R10）收口归档 10/10 PASS；IR-80/81/82 CLOSED；无 B9 遗留 OPEN P0；残留 NLL 死亡借用根→R11+；P34=B9 R11–R20 启动；B9-R11 WIP（task-101；2026-12-27；不预判 v56）

> 角色：并行 AI-1 `docs-delivery`（task-101）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R11+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D253 `1b93fa2d`；independent P33j/终稿 `965e2fb8`；verify `6a0d9dcd`；`independent-review-p33j-b9-r10-2026-12-27.md`、`independent-review-p33-final-b9-r1-r10-2026-12-27.md`；`verify-b9-p33-final-2026-12-27.md`；B9 台账 `mainline-40-rounds-2026-12-26-b9.md`；Lead task-101。**B9-R11 WIP（不写结果）；R12–R40 待；P34 未收口**：不写 B9 R11+ 结果/v56；提交前报窗口。

## 1. P33（B9 R1–R10）收口归档 10/10 PASS / P34 启动 / B9-R11 WIP

- **P33 收口归档（D253 `1b93fa2d`）**：**P33（B9 R1–R10）收口归档 10/10 PASS**；independent P33j/终稿 `965e2fb8`；verify 终稿 `6a0d9dcd`；R1–R10 全部通过；**IR-80/IR-81/IR-82 均 CLOSED_BY_REVIEW [P0]**（均保守收口；保持 Rust 拒/允一致边界）；**无 B9 遗留 OPEN P0**；**残留 NLL 死亡借用根 FP→B9-R11+**；**无新 FN 遗留**；**task-92/93 完成**；B7/B8 归档 29/40；B9 10/40；v55 保持；不预判 v56。
- **证据/验证（P33 终稿）**：R1–R10 门 10/10 尝试1 通过（943.3/827.5/862.9/825.4/791.0/810.9/786.4/773.0/781.0/799.3s；1862→1872；QEMU 8/8）；CI 10/10 success 4/4（`51953235872`/`51961728155`/`51964280244`/`51967012510`/`51969817624`/`51972248274`/`51975097287`/`51977521469`/`51981052868`/`51984219172`；按各轮回填）；R1–R10 verify 均独立复核（P33a–P33j）；R10 无新 IR/无新 FN。
- **更正清单（保留）**：R2 S7e/S7f R1 已允（非 R1 拒→R2 允）；R4 B3/B6 R3 已允（非 R4 修）；R21 S4 需 `let mut w` 更正；R6 I2 R5 已拒（非 R6 修）；R7 RB4 切片参数探针无效（实际 RB4=D1；verify `1711b54c`）；R8 D13 分类 FP 误差→R9 更正为非 FP（E0503 对齐）；R9 G7 R8 已允（非 R9 变化）；R9 放宽实参→X1/X2/X5/X6/X7 新 FN 已回退（P-261）。
- **诚实边界**：**independent 全量 B8/B9 gate 探针重扫在 P33 期间未完成（负载下中止；不作 0 diff 声明）**；0 diff 由 verify 逐轮覆盖（R7 报告 R1–R6 各 2 diff；R8 报告 R1–R7 探针 0 diff；R9 报告 R8..R1/B8 171/B7 old55/54/66 0 diff；R10 报告 R8..R1/B8/B7 0 diff；P33 终稿仍以 verify 为准）；**P33j 终稿全量重扫未完成；0 diff=verify**。
- **P34=B9 R11–R20 启动（task-99/100/101）**：P33 收口后新批次；R11–R20 进行中；P34 终稿待 R11–R20 完成；R21–R40 待；**不写 R12+ 结果**。
- **B9-R11 WIP（不写结果）**：R11 构建/门中；**未收口/未复核；不写 R11 结果/门/CI/回填/borrow/测试**；B9 10/40；R12–R40 待；**NLL 死亡借用根 R11 已修；活跃共享借用 FP→R12+**（收口后写门/CI/回填）；B7 归档 29/40。
- **v55 保持**：**82 findings / CLOSED_BY_REVIEW 66 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67（66+CWL 1）；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW；**不预判 v56**；无 P0 waiver。

## 2. B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.26 + §44；第 18 章 P33 收口/P34/B9-R11 行 + §18.44；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-p33-closure-b9-r11-docs-sync-2026-12-27.md`；上一批记录加 D253 注；c4 §46、requests、plan §63、b6 §52、gl-06/dogfood、gl-07 §0.45、correction §46、archive §54。
- **保留**：D215–D253、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED、v47/v48/v49/v50/v51/v52/v53/v54 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R12+ 结果（B9-R12 WIP 未审；R13–R40 待；P34 未收口）；活跃共享借用已修；v56；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：B9-R11 收口/回填/CI/复核（P34a? 按实际）；B9-R12–R40；P34（B9 R11–R20）独立/终稿；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。

## 3. D254–D255 追加：B9-R11 收口（B9 11/40；死亡持有者借用放行；活跃共享借用 FP→R12+）；P34a `987e8848` 入库；探针更正；B9-R12 WIP

- **B9-R11 收口（B9 11/40=27.5%；D254 `ed74315a`）**：`25d6e991`/回填 `59f09965`；门约 **807s/1873/0/6/146+QEMU 8/8**；CI **`51987157446` success**；borrow 140→**141**；测试 1873；R-12 11/11；B9-R11=**P34=B9 R11–R20 首轮；借用持有者 NLL 近似活跃性：死亡持有者借用放行（F_FN2/F_FN3/dead shared/dead method）**；**活跃共享借用仍保守拒 FP→B9-R12+**；owner alive（E0503）/loop（o 循环后仍活 E0503）/活跃共享借用/X1/X5/mix/AR3/D13/Vec X3 保持拒；G1/G8b/R9 G2/R7 X3/A1/loop 无关根 允；`l-mir lower.rs`（`PersistScan`/`borrow_persistent`/`plain_ok` 数组活跃性）；**R11 无新 IR/无新 FN**；B9-R12 WIP；R13–R40 待。
- **verify `930e2388`（38/38）/ P34a `987e8848`**：B9-R11 独立 verify 38/38（19 探针×B9R10/R11）；**死亡持有者借用放行：F_FN2/F_FN3/dead shared/dead method R10 拒→R11 允（NLL 近似活跃性；Rust 允）**；owner alive（E0503）、loop（o 在循环后仍活 E0503）、活跃共享借用（FP→R12+）、X1/X5/mix/AR3/D13/Vec X3 保持拒；G1/G8b/R9 G2/R7 X3/A1/loop 无关根 允；Rust 19=8 拒+11 允；**R10 2 diff 预期（F_FN2/dead shared）**；R9..R1/B8/B7 全 0 diff；**探针更正：初版 loop（o 死亡）Rust/R11 均允非拒，改为 o 循环后仍活复现拒；X1/X5/mix/D13 需 p 被 a 借用**；R11 无新 IR/无新 FN；P34a 复核通过（`987e8848` 已入库；R11 通过；无新 IR；活跃共享借用→R12+；探针更正）；**P34i 待（按 verify 标注）**；B9-R12 WIP（未碰）；R12–R20 待；P34 终稿待 R20。
- **B9-R12 WIP（不写结果）**：R12 构建/门中；未收口/未复核；**不写 R12 结果/门/CI/回填/borrow/测试**；B9 11/40；R13–R40 待；活跃共享借用仍 FP→B9-R12+；Vec X3/X4 仍拒（非 FP）。
- **P34=B9 R11–R20（task-99/100/101）**：R11 收口 11/40 / P34a 入库；R12–R20 进行中；P34 终稿待 R20；**不写 R12+ 结果**。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 4. D256–D257 追加：B9-R12 收口（B9 12/40；活跃共享借用+只读放行；Vec 共享+读/循环持有者→R13+）；P34b `ff611084` 入库；Rust base 更正；B9-R13 WIP

- **B9-R12 收口（B9 12/40=30%；D256 `d3a53b5a`）**：`f0b5d74c`/回填 `05202acf`；门 **825.2s/1874/0/6/146+QEMU 8/8**；CI **`51991914221` success**；borrow 141→**142**；测试 1874；R-12 11/11；B9-R12=**借用种类区分：活跃共享借用+只读访问放行（`let x=&o; a[0].r.bump(o.i); let y=x.i` 等）；活跃可变/共享+`&mut` 仍拒；Vec 共享+读/循环持有者 FP→B9-R13+**；`PersistScan` 借用种类/`plain_ok(x,need_mut)`/`arg_same_element`/`vec_plain_arg`；R11 共享活跃 FP→允；R11 测试恢复；`l-mir lower.rs`；**R12 无新 IR/无新 FN**；B9-R13 WIP；R14–R40 待。
- **verify `ded1f5f6`（40/40）/ P34b `ff611084`**：活跃共享借用+只读 R11 拒→R12 允（借用种类区分；Rust 允）；活跃可变借用+读（E0503）、共享+`&mut` 实参（E0502）、共享无关+读被 a 借用根（E0503）、owner alive、X1/X5/AR3/D13 保持拒；**Vec 共享+读仍拒 FP→R13+**；**R11 1 diff 预期（active shared holder 拒→允）**；R10..R1/B8/B7 全 0 diff；Rust 20=8 拒+12 允；**Rust base 更正 p3/q3**；R12 无新 IR/无新 FN；P34b 复核通过（`ff611084` 已入库；无新 IR；Vec 共享+读/循环持有者→R13+；**P34b 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；P34i 待（按 verify 标注）；B9-R13 WIP（未碰）；R13–R20 待；P34 终稿待 R20。
- **B9-R13 WIP（不写结果）**：R13 构建/门中；未收口/未复核；**不写 R13 结果/门/CI/回填/borrow/测试**；B9 12/40；R14–R40 待；Vec 共享+读/循环持有者仍 FP→B9-R13+；Vec X3/X4 仍拒（非 FP）。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 5. B9-R13 收口（回填 `7e1d62b9`；CI 重跑待）：B9 13/40；Vec 共享借用+只读访问放行；Vec 死亡可变持有者/循环可变持有者→B9-R14+；B9-R14 WIP；v55 保持

- **B9-R13 收口（B9 13/40=32.5%；回填 `7e1d62b9`；CI 重跑待）**：`af95bbff`/回填 `7e1d62b9`；门尝试1 通过 **808.3s/1875/0/6/146+QEMU 8/8**；**CI attempt1 `51994532518` failure（Windows DAP 偶发 `dap_pause_during_step_in_into_long_call_then_continue`；本地 dap 107/107；非 R13 回归）→ 重跑待**；borrow 142→**143**；测试 1875；B9-R13=**Vec 共享借用+只读访问放行（`let x=&o; v[0].r.bump(o.i); let y=x.i` 等 FP 收口）**；可变借用仍 R10 上界；**Vec 死亡可变持有者/循环可变持有者 FP→B9-R14+**；`borrow_all_mut_counts`/Vec 分支/`borrow_all_counts` 移除；`l-mir lower.rs`；**R13 无新 IR**；**未 clean/未独立复核（P34c 待）**；B9-R14 WIP；R15–R40 待。
- **B9-R14 WIP（不写结果）**：R14 构建/门中；未收口/未复核；**不写 R14 结果/门/CI/回填/borrow/测试**；B9 13/40；R15–R40 待；Vec 死亡可变持有者/循环可变持有者仍 FP→B9-R14+；Vec X3/X4 仍拒（非 FP）。
- **P34=B9 R11–R20**：R11–R13 收口；P34a/P34b 入库；P34c 待；R14–R20 进行中；P34 终稿待 R20；**不写 R14+ 结果**。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 6. B9-R13 clean（D261）：CI 重跑 `51996376635` success 4/4；回填 `e512e303`/台账 `b0ab2876`；verify `9b46b21c`；P34c `f15168af`/1A `983b508e`；B9 13/40；B9-R14 WIP；v55 保持

- **B9-R13 clean（D261 `8516efa7`）**：门尝试1 通过 **808.3s/1875/0/6/146+QEMU 8/8**；**CI attempt1 `51994532518` failure 仅 windows-latest DAP 偶发 `dap_pause_during_step_in_into_long_call_then_continue`（linux success；本地 dap 107/107；非 R13 回归）→ 重跑 `51996376635` success 4/4（head `7e1d62b9`；11m22s）**；**回填 `e512e303`/台账 `b0ab2876`；R13 clean**；borrow 143；测试 1875；**Vec 共享借用+只读访问放行**；Vec 死亡可变持有者/循环可变持有者 FP→B9-R14+；无新 IR；**B9 13/40=32.5%**；B9-R14 WIP；R15–R40 待。
- **verify `9b46b21c`（44/44）/ P34c `f15168af`/1A `983b508e`**：B9-R13 独立 verify 44/44（22 探针×B9R12/R13）；Vec 共享借用+只读 R12 拒→R13 允（Rust 允）；Vec 共享+`&mut`（E0502）、活跃可变+读（E0503）、owner alive（E0503）、Vec X1/X5/VX3/VX4、AR3、array X1 保持拒；**Vec 死亡可变持有者/循环可变持有者仍拒 FP→R14+**；**R12 1 diff 预期（Vec live shared read 拒→允）**；R11..R1/B8/B7 全 0 diff；Rust 22=9 拒+13 允；R13 无新 IR/无新 FN；P34c 复核通过（`f15168af`；1A 补记 `983b508e`；行为通过；无新 IR/FN；**P34c 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；P34c 已入库；R14–R20 待；P34 终稿待 R20。
- **B9-R14 WIP（不写结果）**：R14 构建/门中；未收口/未复核；**不写 R14 结果/门/CI/回填/borrow/测试**；B9 13/40；R15–R40 待；Vec 死亡可变持有者/循环可变持有者仍 FP→B9-R14+；Vec X3/X4 仍拒（非 FP）。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 7. B9-R14 收口（D262）：`6d6c3e4a`/回填 `e8efee58`；门 828.0s/1876；CI `51999215688` success 4/4；borrow 144；verify `5aac0be2` 48/48；P34d `812c0ce1`；结构兄弟字段互斥借用放行；B9 14/40；B9-R15 WIP；v55 保持

- **B9-R14 收口（B9 14/40=35%；D262 `e6bd8450`）**：`6d6c3e4a`/回填 `e8efee58`；门尝试1 通过 **828.0s/1876/0/6/146+QEMU 8/8**；CI **`51999215688` success 4/4（attempt1）**；borrow 144；测试 1876；**结构字段兄弟区互斥借用放行**：`sa.arr[0].r` 与 `sa.w.r`（`sa.arr[0].r.bump(sa.w.r.b)`/`add_mut(&mut *sa.w.r)` 等）；同元素/借根仍拒；**w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者 FP→R15+**；`place_segments`/`arg_same_element` sibling/`recv_first`；`l-mir lower.rs`；**R14 无新 IR/无新 FN**；B9-R15 WIP；R16–R40 待。
- **verify `5aac0be2`（48/48）/ P34d `812c0ce1`**：结构兄弟字段互斥借用 R13 拒→R14 允（Rust 允）；同元素/同字段跨索引 `&mut`、借根 p/p3、w 根读、数组跨索引 `&mut` 保持拒；**FP→R15+：`sa.w.r.add_mut(&mut *sa.arr[0].r)`、`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`、Vec 死亡/循环可变持有者**；**R13 22/R12..R1 探针、B8 171、B7 old55/54/66 全 0 diff**；Rust 24=7 拒+17 允；R14 无新 IR/无新 FN；探针 vbase 初版漏 `}` 已修正；P34d 复核通过（`812c0ce1` 已入库；D263 `1467738c`；无新 IR；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者→R15+；**P34d 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；P34i 待（按 verify 标注）；B9-R15 WIP（未碰）；R15–R20 待；P34 终稿待 R20。
- **B9-R15 WIP（不写结果）**：R15 构建/门中；未收口/未复核；**不写 R15 结果/门/CI/回填/borrow/测试**；B9 14/40；R16–R40 待；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者仍 FP→B9-R15+；Vec X3/X4 仍拒（非 FP）。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 8. B9-R15 收口（D264）：`f2757418`/回填 `fce62e43`；门 809.0s/1877；CI `52001846488` success 4/4；borrow 145；verify `2f67a01a` 44/44；P34e `9ad29c0b`/2A `639981b8`；同字段名跨数组字段互斥借用放行；B9 15/40；B9-R16 WIP；v55 保持

- **B9-R15 收口（B9 15/40=37.5%；D264 `b11891cd`）**：`f2757418`/回填 `fce62e43`；门尝试1 通过 **809.0s/1877/0/6/146+QEMU 8/8**；CI **`52001846488` success 4/4（attempt1）**；borrow 145；测试 1877；**同字段名跨数组字段互斥借用放行**：`sa.arr[0].r` 与 `sa.arr2[0].r`；同元素/跨索引同字段/借根仍拒；**w→arr &mut、Vec 死亡/循环可变持有者 FP→B9-R16+**；`recv_prefix`/`same_place` 前缀；`l-mir lower.rs`；**R15 无新 IR/无新 FN**；**R15 收口（门/CI/verify 齐；D266 记 R15 clean 确认）**；B9-R16 WIP；R17–R40 待。
- **verify `2f67a01a`（44/44）/ P34e `9ad29c0b`/2A `639981b8`**：同字段名跨数组字段互斥借用 R14 拒→R15 允（Rust 允）；同元素/跨索引同字段/借根 w 根读保持拒；w→arr &mut、Vec 死亡/循环可变持有者仍拒 FP→R16+；**R14 1 diff 预期（arr→arr2[0].s R14 已允；探针更正）**；**R13–R1/B8/B7 全 0 diff**；Rust 22=7 拒+15 允；R15 无新 IR/无新 FN；P34e 复核通过（`9ad29c0b`（D265 `d2b98c19`）/2A `639981b8`（D266 `e8fbafd3`）；无新 IR；**P34e 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；P34i 待（按 verify 标注）；B9-R16 WIP（未碰）；R16–R20 待；P34 终稿待 R20。
- **B9-R16 WIP（不写结果）**：R16 构建/门中；未收口/未复核；**不写 R16 结果/门/CI/回填/borrow/测试**；B9 15/40；R17–R40 待；w→arr &mut、Vec 死亡/循环可变持有者仍 FP→B9-R16+；Vec X3/X4 仍拒（非 FP）。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 9. B9-R16 收口（D267）：`8abe93ea`/回填 `d7e364e7`；门 779.8s/1878；CI `52004571143` success 4/4；borrow 146；P34f `4e0f1542`；Vec 死亡可变持有者放行；w→arr `&mut`→B9-R17+；B9 16/40；B9-R17 WIP；v55 保持（verify R16 待）

- **B9-R16 收口（B9 16/40=40%；D267 `c1a872e9`）**：`8abe93ea`/回填 `d7e364e7`；门尝试1 通过 **779.8s/1878/0/6/146+QEMU 8/8**；CI **`52004571143` success 4/4（attempt1）**；borrow 146；测试 1878；**Vec 死亡可变持有者放行**：`o=W(&mut p,…)` 未用后 `v[0].r.bump(p.b)`/`add_mut(&mut p)` 等；逃逸/被借/后续使用/容器别名仍拒；**w→arr `&mut` FP→B9-R17+**；`PersistScan.escaped`/`ps_expr in_place`；数组/Vec 统一持久持有者活跃性；新测试（5 允+7 拒）；`l-mir lower.rs`；**R16 无新 IR/无新 FN**；**P34f `4e0f1542` 已入库**（D267；复核通过；无新 IR；Vec 死亡可变持有者→R17+；**P34f 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；**verify R16 待（不写已 verify）**；B9-R17 WIP；R18–R40 待。
- **B9-R17 WIP（不写结果）**：`l-borrow/src/check.rs`；未收口/未复核；**不写 R17 结果/门/CI/回填/borrow/测试**；B9 16/40；R18–R40 待；w→arr `&mut` 仍 FP→B9-R17+；Vec X3/X4 仍拒（非 FP）。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 10. B9-R17 收口（D268）：`7b9c9458`/回填 `525485c7`；门 771.4s/1879；CI `52007057496` success 4/4；borrow 147；P34g `5a9f3712`；字段引用链兄弟区 `&mut` 放行；本轮未发现新 FP；B9 17/40；B9-R18 WIP；v55 保持（verify R16/R17 待）

- **B9-R17 收口（B9 17/40=42.5%；D268 `3a3a2e4e`）**：`7b9c9458`/回填 `525485c7`；门尝试1 通过 **771.4s/1879/0/6/146+QEMU 8/8**；CI **`52007057496` success 4/4（attempt1）**；borrow 147；测试 1879；**字段引用链兄弟区 `&mut` 放行**：`sa.w.r.add_mut(&mut *sa.arr[0].r)` 与反向/`w.s`/`arr[0].s`；同字段/同元素/跨索引/借根仍拒；**B7-R3 容器整体借用保持**；**本轮未发现新 FP**；`Borrow.origin` + B7-R3 `origin_disjoint`；新测试（9 允+6 拒）；`l-borrow lib/check`；**R17 无新 IR/无新 FN**；contract-all warn=2（0 fail；非 R17 代码）；**P34g `5a9f3712` 已入库**（D268；复核通过；无新 IR；全量重扫边界；0 diff=verify）；**verify R16/R17 待（不写已 verify）**；B9-R18 WIP（deep sibling）；R19–R40 待。
- **B9-R18 WIP（不写结果）**：未收口/未复核；**不写 R18 结果/门/CI/回填/borrow/测试**；B9 17/40；R19–R40 待。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 11. B9-R18 收口（D269）：`a4a37aea`/回填 `ae57ff22`；门 800.9s/1880；CI `52009625686` success 4/4；borrow 148；P34h `a220f38e`；嵌套结构兄弟字段放行；本轮未发现新 FP；B9 18/40；B9-R19 WIP；v55 保持（verify R16/R17/R18 待）

- **B9-R18 收口（B9 18/40=45%；D269 `56c2a290`）**：`a4a37aea`/回填 `ae57ff22`；门尝试1 通过 **800.9s/1880/0/6/146+QEMU 8/8**；CI **`52009625686` success 4/4（attempt1）**；borrow 148；测试 1880；**嵌套结构兄弟字段放行**：`sa.inner.arr[0].r` 与 `sa.inner.w.r` 读写/`&mut`；同字段/同元素/跨索引/借根仍拒；**B7-R3 容器整体借用保持**；**本轮未发现新 FP**；`recv_segs`/`sibling` 逐段 + `origin_disjoint` 逐段；新测试（7 允+5 拒）；`l-mir lower.rs`/`l-borrow check.rs`；**R18 无新 IR/无新 FN**；contract-all warn=2（0 fail；非 R18 代码）；**Rust 对照探针初版 p3 复用致 E0499 已更正**；**P34h `a220f38e` 已入库**（D269；复核通过；无新 IR；嵌套结构兄弟字段→R19+；**P34h 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；**verify R16/R17/R18 待（不写已 verify）**；B9-R19 WIP（post-index sibling）；R20–R40 待。
- **B9-R19 WIP（不写结果）**：未收口/未复核；**不写 R19 结果/门/CI/回填/borrow/测试**；B9 18/40；R20–R40 待。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 12. B9-R19 收口（D270）：`3686ad55`/回填 `838578dc`；门 789.4s/1881；CI `52012068123` success 4/4；borrow 149；P34i `ba16b2ed`；下标后嵌套兄弟字段 `&mut` 放行；本轮未发现新 FP；B9 19/40；B9-R20 WIP；v55 保持（verify R16–R19 待）

- **B9-R19 收口（B9 19/40=47.5%；D270 `9dbe404f`）**：`3686ad55`/回填 `838578dc`；门尝试1 通过 **789.4s/1881/0/6/146+QEMU 8/8**；CI **`52012068123` success 4/4（attempt1）**；borrow 149；测试 1881；**下标后嵌套兄弟字段 `&mut` 放行**：`sa.arr[0].inner.r` 与 `sa.arr[0].inner.s`/`sa.arr[1].inner.s` 等；同叶/跨索引同叶/借根仍拒；**B7-R3 容器整体借用保持**；**本轮未发现新 FP**；`recv_post` 完整下标后字段序列逐段；新测试（7 允+5 拒）；`l-mir lower.rs`；**R19 无新 IR/无新 FN**；contract-all warn=2（0 fail；非 R19 代码）；**P34i `ba16b2ed` 已入库**（D270；复核通过；无新 IR；下标后嵌套兄弟字段→R20+；**P34i 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；**verify R16–R19 待（不写已 verify）**；B9-R20 WIP（write sibling）；R21–R40 待。
- **B9-R20 WIP（不写结果）**：未收口/未复核；**不写 R20 结果/门/CI/回填/borrow/测试**；B9 19/40；R21–R40 待。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 13. D271–D274：verify R16–R19 `3bb9b12a`；R17 过宽更正；P34 interim `b0f8b535`/2A `10f41ab7`；R20 停顿（未收口；不写结果）；B9 19/40；v55 保持（task-105；不预判 v56）

- **verify R16–R19 `3bb9b12a`（D274 `ef49b57a`）**：R16 26/26、R17 26/26、R18 26/26、R19 24/24；borrow 146–149；R-12 11/11；**无新 IR/FN**；**R20 未收口未写结果**；R18/R19 Rust 探针 p3 复用/重复定义已改为独立根（不据探针 bug 推 FP）。
- **R17 过宽更正（D274）**：R17 文档/D268 将 `arr→w`/`w→w.s`/`arr→arr.s` 列为“R16 拒→R17 允”**过宽**；R16 实测已允 `arr→w`/`w→w.s`/`arr→arr.s`；**R17 实际仅 `w→arr`、`w→arr.s`**；其余 R17 `&mut` 兄弟区放行不变；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP；§10/§11 历史表述按此更正。
- **P34 interim `b0f8b535` / 2A `10f41ab7`（D273/D275 `43ce5bec`，非终稿）**：B9 R11–R19（9/10）逐轮复核通过；**R20 未收口/未复核**；verify R16–R19 已核（`3bb9b12a`）；R17 过宽更正已纳入；**非 P34 收口/非终稿**；P34 终稿口径（D272）：等 R20+verify（10/10）；**P34 终稿未出**。
- **R20 停顿（D271/D273；不写结果）**：R20 自 `05:53:43` 后无 fix/报告/回填/门产物；lock `05:51:37` 无进程；**R20 未收口；B9 保持 19/40**；`crates/lanc/tests/borrow_soundness.rs` 仍 WIP（未提交）；**不写 R20 门/CI/回填/borrow/测试/结论**；R21–R40 待。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 14. B9-R20 收口（D280）：`76c4cb33`/回填 `ee41d1e5`；AGENTS fix `0d66d3e2`；门 814.9s/1882/0/6/146+QEMU 8/8 PASS；CI `52026559901` success 4/4 attempt1；borrow 150；仅测试/无代码改动（17 允+2 拒）；无新 FP/FN/IR；R20 未 clean；P34 R11–R20 全 20 轮收口；P34j/verify R20 待；B9 20/40；B9-R21 WIP；v55 保持（task-105；不预判 v56）

- **B9-R20 收口（B9 20/40=50%；D280 `3d4b2699`）**：`76c4cb33`/回填 `ee41d1e5`（AGENTS fix `0d66d3e2`）；门尝试1 通过 **814.9s/1882/0/6/146+QEMU 8/8 PASS**；CI **`52026559901` success 4/4（attempt1）**；borrow 150；测试 1882；**仅测试/无代码改动**：`nested_sibling_probe_bank_r20`（+85 行）17 允+2 拒；深层兄弟/写兄弟矩阵锁定；同叶/跨元素同叶写仍拒；**无新 FP/FN/IR**；R20 曾停顿后恢复；**R20 未 clean/未独立复核**；**P34j/verify R20 待**；B9-R21 WIP；R22–R40 待。
- **P34 进度**：**P34 R11–R20 全 20 轮收口**；P34a–P34i 入库；P34 interim `b0f8b535`/2A `10f41ab7`（R11–R19 9/10；非终稿）；verify R16–R19 已核（`3bb9b12a`）；**P34 终稿（10/10）待 verify R20 后再写**；**P34 终稿未出**。
- **B9-R21 WIP（不写结果）**：未收口/未复核；**不写 R21 结果/门/CI/回填/borrow/测试**；B9 20/40；R22–R40 待。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 15. P34 收口（D281 `8e0b9fb1`）：B9 R11–R20 10/10；终稿 `c2c632e2`；verify R11–R20 10/10（354 checks）；R20 clean 由 Lead 记；P35=B9 R21–R30；B9 20/40；B9-R21 WIP；v55 保持（task-105；不预判 v56）

- **P34 收口（B9 R11–R20 10/10；D281 `8e0b9fb1`）**：**P34 终稿 `c2c632e2`**：R11–R20 全 20 轮复核通过 + verify R11–R20 **10/10**；**354 checks**；R16–R19 `3bb9b12a`、R20 `28b211a5`；P34a–P34j 入库；R17 过宽更正保持；**无新 IR/FN**；**P34 已收口归档（P33 10/10 + P34 10/10）**；task-99/100 完成。
- **R20 clean 由 Lead 记（D281）**：门 814.9s/1882 PASS；CI `52026559901` success 4/4 attempt1；回填 `ee41d1e5`；P34j `04cba34e`；verify R20 `28b211a5`（borrow 150/150；19 探针 38/38；Rust 17 允+2 E0506；回归 0 diff）；**R20 clean（Lead 记录）**。
- **B9 20/40=50%**；**B9-R21 WIP（不写结果；R21 及之后不属本批）**；R22–R40 待；**P35=B9 R21–R30（task-106/107）**；本批只到 D281（P34 收口/verify 10/10/R20 clean）；D282+ 见下一批；不预判 v57。
- **v55 保持**：82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67；P0 44/41）；**不预判 v56**。

## 16. P35 批次（D282–D288）：B9-R21/R22/R23 收口；P35a–P35c；verify R21 `8532d40b`/R22 `9b5dc63a`；IR-83 [P0] OPEN（v56）；R24 收口（P35d/verify R24 `3135f624`（58/58））；不预判 v57

- **v56（D282）**：83 findings / CLOSED_BY_REVIEW 66 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）；closed 67（66+CWL 1）；P0 45/41 闭；IR-48..62 CLOSED；IR-63..82 CLOSED_BY_REVIEW；**IR-83 [P0] OPEN**；**不预判 v57**。
- **B9-R21 收口 21/40（D283；R21 clean 由 Lead 记 D284）**：`968b7b7c`/回填 `70a53ce5`；门 905.3s/1883 PASS；CI `52029651798` success 4/4 attempt1；borrow 151；测试 1883；IR-83 保守部分收口；P35a `9e5fe4c9`/2A `35facf16`（6 真 FN 收口；4 FP：`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`→R22+；5 残留→R22+；更正 `sa.w=t.0` 非 FP）；verify R21 `8532d40b`；**R21 clean（Lead 记）**。
- **B9-R22 收口 22/40（D285；R22 clean 由 Lead 记 D286）**：`57d4ac22`/回填 `9bc74c9f`；门 850.7s/1884 PASS；CI `52032601148` success 4/4 attempt1；borrow 152；测试 1884；IR-83 残留 2/5 + `sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w` 已修；更正 R22 残留②；P35b `ebe12520`/2A `f771757f`；P35b 新 FN A/B→R23+；verify R22 `9b5dc63a`（29 探针 58/58；Rust 29=20+9；11 收口/更正；残留①③ 4+A 3+B 2→R23+；路径 FP；R-12 11/11；borrow 152/152；0 diff）；**R22 clean（Lead 记）**。
- **B9-R23 收口 23/40（D287；未 clean）**：`650a1863`→门尝试1 失败 `sort_heap`→`622dd121` 修（`place_ty_of`/`is_agg_val`；`v[i]` 标量读写允许）→门尝试2 905.1s/1885 PASS；CI 尝试1 `52035541707` 失败→`52037024022` success 4/4 attempt1；回填 `6c0454e1`（AGENTS fix `7766f340`）；borrow 153；测试 1885；①③+A/B 收口；**P35c 新残留 FN C→R24（D290 已收口；R24 clean 由 Lead 记（D292））；残留 5/5→6/6**；FP→R25+；P35c `107cb6fc`；**R23 clean 由 Lead 记（D289）；verify R23 `18a2c67c`（56/56；R23 clean 由 Lead 记 D289）**；R24 收口（P35d `7e682e8f`；verify R24 `3135f624`（58/58）；R24 clean 由 Lead 记（D292））。
- **B9-R24 收口 24/40（D290）：`7948b14d`/回填 `425bf856`；门尝试1 通过 **871.4s/1886/0/6/146+QEMU 8/8 PASS**（`09:44:54–09:59:29`）；CI **`52039860571` success 4/4（attempt1）**；borrow 153→**154**；测试 1886；**IR-83 残留 C 收口（元素目标←字段来源源再用）+ CFG 路径敏感 may-moved（分支/循环/重初始化 FP 收窄）**：`check_aggregate_move_uses` 重写 + 字段路径跟踪；新测试（7 允+5 拒）；**P35d `7e682e8f`**（保守部分收口通过；IR-83 仍 OPEN/不关闭；C 收口；CFG 路径敏感 FP 收窄；仍 FP/容器 API→R25+）；**verify R24 `3135f624`（58/58；Rust 29=11+18；C 5 + CFG 6）**；**R24 clean 由 Lead 记（D292）**；**R25 收口 25/40**（`c91b5f27`/回填 `5325e630`；门 820.3s/1887 PASS；CI `52043234024` success 4/4 attempt1；borrow 155；R21 4 FP 修复 + P35d 容器 API 移动 + P35d a/b/c 字段路径 CFG 敏感；P35e `91a797bd`；新残留 FN A–E→R26+；verify R25–R26 `7fecac60`（R25 30 探针 60/60；R26 30 探针 60/60；Rust 12+；P35e `91a797bd`/P35f `5c4ea5c7`/2A `407eac1a`）；**R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R21–R26 clean**（待 verify+Lead 记）；R27 WIP）；**不写 R25 结果/门/CI/回填/borrow/测试**；B9 26/40；R26 收口 26/40（`58bb550b`/回填 `0dbc5d5b`；门 796.1s/1888；CI `52045956329` 4/4；borrow 156；P35e A–E + R21 ① 收口；P35f `5c4ea5c7`；verify R25–R26 `7fecac60`（R25 30 探针 60/60；R26 30 探针 60/60；Rust 12+；P35e `91a797bd`/P35f `5c4ea5c7`/2A `407eac1a`）；**R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R21–R26 clean**；R27 WIP）；R28–R40 待；**verify R24 `3135f624`（58/58；Rust 29=11+18；C 5 + CFG 6）**。
- **IR-83 [P0] OPEN（不新开 IR、不关闭）**：C 已随 R24 收口（R24 clean 由 Lead 记（D292））；路径敏感/入口块外重初始化/容器 API/FP→R25+；**v56 保持；不预判 v57**。

## 17. B9-R25 收口（D295/D296）：`c91b5f27`/回填 `5325e630`；门 820.3s/1887 PASS；CI `52043234024` success 4/4 attempt1；borrow 155；R21 4 FP 修复 + P35d 容器 API 移动 + P35d a/b/c 字段路径 CFG 敏感；P35e `91a797bd`（新残留 FN A–E→R26+）；verify R25–R26 `7fecac60`（R25 30 探针 60/60；R26 30 探针 60/60；Rust 12+；P35e `91a797bd`/P35f `5c4ea5c7`/2A `407eac1a`）；**R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R21–R26 clean**（待 verify+Lead 记）；R27 WIP；B9 26/40；IR-83 保持 OPEN（v56）；不预判 v57

- **B9-R25 收口 25/40（D295/D296）**：`c91b5f27`/回填 `5325e630`；门尝试1 通过 **820.3s/1887/0/6/146+QEMU 8/8 PASS**（`10:17:00–10:30:44`）；CI **`52043234024` success 4/4（attempt1）**；borrow 155；测试 1887；**R21 4 FP 修复（字段/元组部分移动）+ P35d 容器 API 移动 + P35d a/b/c 字段路径 CFG 敏感**：移除 R21 ②；`check_aggregate_move_uses` 容器/Deref/字段 CFG；R21 测试更新 + 新 R25 测试（10 允+10 拒）；**P35e `91a797bd`**（里程碑复核：保守部分收口通过；IR-83 仍 OPEN/不关闭；R21 4 FP 收口；**新残留 FN A–E：容器 API 字段/元素来源实参→R26+**）；**verify R25–R26 `7fecac60`（R25 60/60；R26 60/60；P35e/P35f 2A `407eac1a`）（无最终报告；不写已 verify）**；**R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R21–R26 clean**；R26 收口 26/40（`58bb550b`/回填 `0dbc5d5b`；门 796.1s/1888；CI `52045956329` 4/4；borrow 156；P35e A–E + R21 ① 收口；P35f `5c4ea5c7`；verify R25–R26 `7fecac60`（R25 30 探针 60/60；R26 30 探针 60/60；Rust 12+；P35e `91a797bd`/P35f `5c4ea5c7`/2A `407eac1a`）；**R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R21–R26 clean**；R27 WIP）；R28–R40 待。
- **IR-83 保持 OPEN（v56 不变；不新开 IR、不关闭）**：P35e 新残留 FN A–E（容器 API 字段/元素来源实参）→R26+；FP→R26+；**不预判 v57**。
- **不写**：R27+ 结果/门/CI/回填/borrow/测试；verify R25–R26 已核（`7fecac60`）；R25/R26 clean 由 Lead 记（D301）；R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R27 WIP 结果；R27 WIP 结果；v57；B8 R30–R40（未跑）；B9 收口/clean（整体）；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
