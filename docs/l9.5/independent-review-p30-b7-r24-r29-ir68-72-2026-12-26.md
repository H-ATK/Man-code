# 独立评审 P30：B7 R24–R29 / IR-68..72 候选批次复核——**复核通过；候选有效；IR-68..72 待 Lead 登记/收口；v43 不变（不预判 v44）**（2026-12-26 16:0x–16:2x；D215/D216）

> 角色：独立评审 AI `independent-review`（task-82；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D215 并行 P30（B7 R24–R29；B8 主线并行）；D216 用户 16:16 暂停令——**完成当前 P30 复核单元后暂停；不关闭 IR-68..72/v44 直到 Lead 登记/收口**；B8 R21 WIP 不碰；恢复需用户明确指令。B7 已归档 29/40（R30–R40 未跑）；B8 20/40 已收口、R21 WIP（不属 P30）。
> **结论（P30；不代签/不发布/P0 不 waiver/L2）**：
> - **P30 复核通过**：R24 `b5a4e039`（IR-68）、R25 `d8245cf9`（IR-69）、R26 `f2c2bc48`（IR-70）、R27 `3ac30fc1`（IR-71）、R28 `16162997`（IR-72）、R29 `8275d8d7`（R27/IR-71 近似 FP 修复；无新 IR）——6 轮均核验：新 FN/FP 修复、Rust 对照、R-12 11/11、B7 探针/回归、borrow 94–99/总测试 1826–1831、门/CI/回填/范围；**IR-68..72 五个候选均有效（P0）**；**R29 FP 修复有效**。
> - **不关闭/不 v44（按 D216）**：IR-68..72 尚未由 Lead 登记；本次仅提交 P30 复核报告/证据；**v43 保持 67/CLOSED_BY_REVIEW 51/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 52；P0 29/26 闭**；**不预判 v44**；待 Lead 登记 IR-68..72 后按实际关闭（另次/恢复后）；IR-68..72 仍为候选、未计入 v43。
> - **R24–R28 复核通过**（IR-68..72 各自缺陷已修；回归/边界诚实）；**R29 复核通过**：R27 间接/闭包形参种类 FP（P1/P3/P9/P13/P15）R28 拒→R29 允；P2/P4/P5/P11/P14 保持拒；P12 允；**R29 残留 R1/P16（`&mut` 引用参数多实参别名）→ B8-R1 已修（IR-73 候选；B8 范围；不属 P30、不关闭）**；R29 未 clean/未收口（待 P30 关单）；R24–R29 正式 clean/关闭待 Lead 登记/收口。
> - **B7 归档 29/40**（R30–R40 未跑）；**B8 20/40 已收口**（R1–R20；R20 `cb156138` 门 938.0s/1851/CI `51918663137` success/回填 `c0b10536`；R21 WIP：`l-mir/src/lower.rs`+`borrow_soundness.rs`；锁 16:16:25；**未触碰/未审**；R22–R40 暂停）；B8 R1–R5 候选 IR-73..77 不属 P30；B8 R20/R21 不属 P30。
> - **C+4 冻结/D178**（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29**）；C+5=A；C+3/C+2 不动；D193–D216 仅记录；设计 26/27 不在本任务；教程 v0.3.0 `b9be414f`/HTML 286,081/`acd5a06f` 不审旧 346,974、不在 P30；verify task-83/docs task-84 WIP（暂停；不代签）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。

## 1. R24–R29 逐轮复核

| 轮 | fix commit | 候选/性质 | 新 FN/FP（基线→本轮） | 测试（拒+允）/borrow/总 | R-12 | 门/CI/回填 | 备注/更正 |
|---|---|---|---|---|---|---|---|
| R24 | `b5a4e039` | **IR-68 候选**：聚合构造搬入（`O(w)`/`(w,1)`）+ 嵌套 `WRV` `vec_get` 事实丢失 | S6/S6c/S6d/S3b R23=0→R24=1（4 新 FN）；4 允 | 4+4；94/1826 | 11/11 | 982.7s/1826；CI `51773760666` success 4/4；回填含于 fix | **残留 S2b**（`vec_get` 元素借用+写兄弟根）R24 允 → R25 修；S6f/S6g/S4/S6b/S6e/S8 保持允/拒 |
| R25 | `d8245cf9` | **IR-69 候选**：枚举 payload 派生嵌套 `WRV` + `vec_get` 元素代理（修 R24 残留 S2b） | Q1/Q2/Q7 R24=0→R25=1（3 新 FN）；Q11 保持拒；4 允 | 4+4；95/1827 | 11/11 | 819.1s/1827；CI `51778422827` success 4/4；回填 `599c05a4` | Q11 额外 `&mut y` 自冲突诊断（保守；不宣称精简）；Q6/Q10/Q9/Q13/S4 允 |
| R26 | `f2c2bc48` | **IR-70 候选**：`vec_push(p, v)` 搬入含 `&mut` 聚合/嵌套 Vec 事实未重挂 | C1/C3 R25=0→R26=1（2 新 FN）；C4/B3 保持拒；4 允 | 4+4；96/1828 | 11/11 | 865.8s/1828；CI `51782728167` success 4/4；回填 `7a6c7436` | A2/C7/D1/D2/A4/B7 允；C6 `vec_get(p,0)` 元素非 Copy 不支持（记录） |
| R27 | `3ac30fc1` | **IR-71 候选**：同一调用多实参别名（`two(&mut z1,&mut z1)` 等） | G1/G3/G5/G6/G7/G8 R26=0→R27=1（4 新 FN：two_mut_same_root/two_reborrow/mut_and_read/field_two_same_w）；4 允 | 4+4；97/1829 | 11/11 | 974.5s/1829；CI `51788558705` success 4/4；回填 `ca367533` | 保留：G2/G9；允：G4/两次共享/read2+C::sum/p.bump(p.b)/H4；边界：H6 数组元素保守拒、H9 允、间接/UFCS 近似（R29 修间接/闭包 FP） |
| R28 | `16162997` | **IR-72 候选**：闭包捕获 `&mut` 引用局部后写/读被借根未检 | N1/N2/N14/N17/N18 R27=0→R28=1（4 新 FN：write_before_call/env_dup/two_level/write_before_capture）；N6/N7/N10/N13 保持拒；4 允 | 4+4；98/1830 | 11/11 | 939.2s/1830；CI `51794124338` success 4/4；回填 `5e81e9d2` | 允：N5/N9/N8/N12；捕获含 &mut 聚合根写未追/逃逸窗口近似（记录） |
| R29 | `8275d8d7` | **R27/IR-71 近似修正（FP；无新 IR）**：间接 fn 指针/闭包调用形参种类；闭包 env arg 偏移 1 | **FP 修复**：P1/P3/P9/P13/P15 R28=1→R29=0（4 允）；P2/P4/P5/P11/P14 保持拒；P12 允 | 4+4；99/1831 | 11/11 | 906.3s/1831；CI `51799130362` success 4/4；回填 `2acacf4b` | **残留 R1/P16（`&mut` 引用参数多实参别名）R29 仍允 → B8-R1 已修（IR-73 候选；B8 范围，不属 P30）**；R29 不新增 P0 |
- **测试/计数**：borrow 93→94–99；总 1825→1826–1831；`checks` 406；bins 129；诊断码 102；evidence-counts（gate_expected 1826–1831；tests 1830–1835；ignored 6；cargo_passed 1824–1829）与报告一致；R24–R29 各 4 拒+4 允（R24 测试不含 S2b；R25 修 S2b；R29 4 拒+4 允）。
- **范围**：R24–R29 fix 均仅 `crates/l-borrow/src/check.rs`+`crates/lanc/tests/borrow_soundness.rs`；回填均 docs-only（R24 含于 fix；R25–R29 backfill commits `599c05a4`/`7a6c7436`/`ca367533`/`5e81e9d2`/`2acacf4b`，crates=[]）；无其它 crates/诊断码/语法/C+4/C+3/C+2/优化；B8 WIP 未触碰。
- **CI/回填核验（独立 API）**：R24 `51773760666`、R25 `51778422827`、R26 `51782728167`、R27 `51788558705`、R28 `51794124338`、R29 `51799130362` 均 **completed/success；4 job 全绿**（linux-full、windows-latest、ubuntu-latest、ubuntu-24.04-arm；仅 ci；release 未触发）；与报告/回填一致；B7 无 Release。
- **门**：R24 982.7s、R25 819.1s、R26 865.8s、R27 974.5s、R28 939.2s、R29 906.3s；均 1826–1831/0/6/146+QEMU 8/8、TOTAL 34/0、PASSED、evidence OK（报告；未重跑）。

## 2. 独立证据（P30）

- **构建**：R23 `2f5aae87` 基线（EDDE0ED1…）+ R24–R29 独立临时构建（`%TEMP%\ir-p30-r24..r29-target`；对应 `b5a4e039`/`d8245cf9`/`f2c2bc48`/`3ac30fc1`/`16162997`/`8275d8d7`；未用 target/debug；B8 WIP 未触碰）。
- **探针（48；来自 R24–R29 探针集）**：R23→R24：4 拒（struct_move_root_write/struct_move_q_live/tuple_move/nested_wrv_vecget_push_while_q 0→1），4 允；R24→R25：Q1/Q2/Q7 0→1、Q11 1→1；R25→R26：C1/C3 0→1、C4/B3 1→1；R26→R27：two_mut/two_reborrow/mut_and_read/field_two_same_w 0→1；R27→R28：4 拒 0→1、4 允；R28→R29：**4 FP 1→0（closure/fnptr shared_reborrow_twice、fnptr_param_shared_twice、fnptr_shared_and_read）** + 4 拒 1→1。R23→R29 汇总：R24–R28 各 4/3/2/4/4 拒 0→1；R29 4 拒 0→1（经 R27/R28 链）、4 FP 0→0（R28 误报已复原）。
- **回归**：R1–R23+old10 216 探针 R23→R24..R29 **逐轮 0 diff**（每轮 R24–R29 均 0）；R23–R28 回归集（ir43 9；R24/R25 23；N5 4；R27 22；R28 20）在 R29 全部保持（4/5、16/7、4/4、12/10、12/8）；R-12 R24–R29 全部 **11/11**；B7 探针 48 见上；无意外回归。
- **Rust 1.100.1 对照**：R24 S6/S6d E0506、S3b E0499；R25 Q1 E0506；R26 C1 E0506；R27 two alias E0499、take mut+read E0503、two diff 0、read2(r,1,r) 0；R28 N1 E0506、N2 E0499、N5 0；R29 P1/P3/P12 0、P2 E0499、P5 E0503；R1/P16（`&mut` ref param alias）E0499（R29 残留；B8-R1 拒）。与报告/verify 方向一致。
- **R29 FP 细节**：R27 只对直接 `Callee::Fn` 查形参种类；R29 扩到 `Callee::Indirect`（fn 指针）与 `Callee::Closure`（env arg 偏移 1），`&mut` 实参→`&` 形参按共享重借用，消除 R28 的 4 个 FP（P1/P3/P9/P13/P15），保持 P2/P4/P5/P11/P14 拒与 P12 允；R1/P16 残留由 B8-R1 处理（不在 P30）。
- **更正/边界（不新开 IR）**：R24 残留 S2b 不纳入测试（R25 修）；R25 Q11 多一条 `&mut y` 自冲突诊断（保守；提示质量）；R26 C6 不支持；R27 H6/H9/UFCS/间接近似（间接/闭包 FP 由 R29 修）；R28 捕获含 &mut 聚合根写未追/逃逸窗口近似；R29 残余 R1/P16 → B8-R1（IR-73 候选）；R24–R28 报告“S2b/Q11 等”与测试/行为一致；R29 报告列 P13 允（测试 4+4 仅 P1/P3/P9/P15；P13 在探针中 R28=1→R29=0 已复跑确认）。

## 3. 判定 / 状态 / 待办

- **P30 复核通过**：R24–R29 六轮 + IR-68..72 五候选有效；R29 FP 修复有效；R-12/回归/CI/回填/范围核验通过；无新 P0 候选（除 R29 残留 R1/P16→B8-R1/IR-73，属 B8/非 P30）；**IR-68..72 有效（P0 候选）**；**R24–R28 复核通过**；**R29 复核通过（FP）**；R29 残留 R1/P16 已由 B8-R1 处理（IR-73 候选）；R24–R29 正式 clean/关闭待 Lead 登记/收口。
- **不关闭/不 v44（D216）**：**v43 保持 67 发现；CLOSED_BY_REVIEW 51；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 52；P0 29/26 闭；P1 12；P2 26（17/2/3/4）；IR-68..72 为候选（未登记、未计入）；**不预判 v44**；IR-68..72 关闭后预计计数以 Lead 登记后实际为准。
- **B7/B8/并行**：**B7 归档 29/40**（R30–R40 未跑）；**B8 20/40 已收口**（R1–R20；R20 `cb156138` 门 938.0s/1851/CI `51918663137` success/回填 `c0b10536`；R21 WIP：`l-mir/src/lower.rs`+`borrow_soundness.rs`；lock 16:16:25；**未触碰/未审**；R22–R40 暂停）；B8 R1–R5 候选 IR-73..77 不属 P30；R24–R29 与 B8 无重叠；R30–R40 未跑（不以 B8 补算）。
- **C+4/D193–D216/verify/docs**：C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29**）；C+5=A；C+3/C+2 不动；D193–D216 仅记录；设计 26/27 不在本任务；教程 v0.3.0 `b9be414f`/桌面 HTML 286,081/`acd5a06f`（不审旧 346,974；不在 P30）；verify task-83 WIP（未收尾；不代签）；docs task-84 WIP（未提交；R24–R29 批待）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **暂停/待办**：按 D216 **本单元收尾后暂停**；不启动新批/P31；不关闭 IR-68..72/v44；B8 R21 WIP 不碰；恢复需用户明确指令；恢复后 Lead 登记 IR-68..72 → P30 关闭/按实际 v44+；verify task-83/docs task-84 收尾；B8 R21 收尾；C+4 冻结/C+5=A；不代签/不发布/P0 不 waiver/L2。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P30；task-82）：R24–R29/IR-68..72 候选复核**通过**；R29 FP 有效；R29 残余 R1/P16→B8-R1/IR-73（非 P30）；**IR-68..72 待 Lead 登记/收口；不关闭；不预判 v44；v43 不变**；B7 归档 29/40；B8 20/40（R21 WIP 未触碰）；C+4 冻结/D178（不含 R23–R28/B7 R1–R29）；C+5=A；D193–D216 仅记录；设计 26/27 不在本任务；verify task-83/docs task-84 WIP（不代签）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38 或 IR-68..72。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R24–R29 独立 worktree/`%TEMP%`；CI 以 GitHub API 只读核验）；B8 R21 WIP/锁未触碰；docs WIP 未触碰；不代签/不发布/P0 不 waiver/L2。
