# 独立评审 P32d：B8 R26 / IR-79 收口复核——**R26 通过（数组字段读 FP；IR-79 保守收口）；IR-79 → CLOSED_BY_REVIEW [P0]；v49 79/CLOSED 63/OPEN 7（P0 3；P2 4；closed 64；P0 41/38）**；残余 X3/X4/Z3/Z4 保守 FP→R27+；R27–R31 待（不预判 v50）（2026-12-26 19:2x–19:5x；D219–D229）

> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D227 IR-78 CLOSED/v47；D228 IR-79 [P0] OPEN（v48 79/OPEN 8；P0 4：IR-01/02/03/79；P2 4；closed 63；P0 41/37；`241abab6`）；R26 `31282152`/回填 `1976aece`（门尝试1 1010.6s/1858/0/6/146+QEMU 8/8；CI `51941099709` success 4/4；B8 26/40=65%）；P32 = B8 R22–R31（R22–R25 已复核 P32a–P32c；R26 本单元；R27–R31 待；R32–R40 下一批）；不预判 v50；不碰 R27+ WIP/锁。
> **结论（P32d；不代签/不发布/P0 不 waiver/L2）**：
> - **R26 复核通过**：`31282152`（数组元素字段引用读 FP 修复；发现 IR-79 并保守收口；Z3/Z4 仍 FP）；**A1–A4 + 普通字段 A10 R25 拒→R26 允**（Rust A1–A4/A10 = 0）；A8/A9/A11 保持拒（Rust E0503）；A5/A6/A7 允；**IR-79 候选独立确认**：X1/X2/X5/X6/X7 **R25 允→R26 拒**（Rust X1 E0503、X2 E0503、X5 E0499、X6 E0499、X7 E0503）；X3/X4 **Rust 允但 R26 拒（保守 FP）**；Z3/Z4 **Rust 允、R26 拒（保守 FP）**；Z1/Z2 允；Z5 允/Z6 拒；R27–R31 待；R26 无其它新 P0。
> - **IR-79 → CLOSED_BY_REVIEW [P0]**（D228 登记；R26 `31282152` 保守收口；P32d 复核）：X1/X2/X5/X6/X7 FN 已消；X3/X4 保守 FP；Z3/Z4 保守 FP；无新 FN；R26 残余 **X3/X4/Z3/Z4 为已知保守 FP（Rust 允、Man 拒；非 P0；不属 IR-79；候选 R27+，R27+ 根解析）**；P31 覆盖缺口（Vec 元素）记录不变；IR-78 保持 CLOSED。
> - **独立证据**：R25 基线 + R26 独立构建；R26 gate 25 探针 R25→R26：5 处 FP 修复（A1–A4、`array_plain_field`/A10 1→0）+ 9 处新拒（IR-79 X1–X7、Z3/Z4 0→1）；A8/A9/A11 保持；B8 R1–R25 gate 探针 R25→R26 **0 diff**；B7 255 探针 **0 diff**；R-12 **11/11**；Rust A1–A4/A10 0、A8/A9/A11 E0503、X1/X2/X5/X6/X7 E0503/E0499、X3/X4 0、Z3/Z4 0；测试 **1858**（9+3 + 3+10；borrow 126）；`checks` 406；bins 129；诊断码 102；范围 `check.rs`+`l-mir/lower.rs`+`borrow_soundness.rs`；回填 `1976aece` docs-only；**CI `51941099709` success 4/4**（API 核验）；门尝试1 1010.6s/1858/0/6/146+QEMU 8/8；evidence tests 1862/gate 1858/ignored 6/cargo_passed 1856。
> - **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；63+1+4+4+7=79**；IR-73..78 CLOSED；**IR-79 CLOSED_BY_REVIEW**；R26 残余 X3/X4/Z3/Z4 保守 FP → R27+（报 Lead）；**不预判 v50**；B8 26/40=65%；B7 归档 29/40；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R26**）；C+5=A；D193–D229 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91（R26/IR-79 待补）；verify task-89（repair zip；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：R27–R31 到齐/收口后加入 P32 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选逐项；通过且 Lead 登记后按实际关闭/v50+；不预判）；R26 残余 X3/X4/Z3/Z4 保守 FP → R27+；R27+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 1. R26 独立复核

| 用例 | R25 | R26 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| A1 `a[0].r.b+p.b`；A2 `+q.b`；A3 `f(a[0].r.b,p.b)`；A4 `(a[0].r.b,p.b)`；A10 条件分支；`array_plain_field` | 拒（FP） | **允** | 0 | R26 修 |
| A8 `a[0].r.b; p.b; a[0].s.b`；A9 `p.b+a[0].r.b`；A11 while 体真实读 | 拒 | 拒 | E0503 | 保持 |
| A5/A6/A7 | 允 | 允 | 0 | 保持 |
| **X1/X2/X5/X6/X7 数组接收者** | 允（FN） | **拒** | E0503/E0499 | **IR-79 修** |
| X3 `bump(a[0].r.b+1)`；X4 `add_mut(&mut *a[0].s)` | 允 | 拒（**保守 FP**） | 0 | 候选 R27+ |
| Z3 字面量实参；Z4 无关标量实参 | 允 | 拒（**保守 FP**） | 0 | 候选 R27+ |
| Z1/Z2 零实参；Z5 结构体允；Z6 结构体根实参拒 | 允/允/允/拒 | 允/允/允/拒 | 0/0/0/E0503 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R26 gate 25 探针 R25→R26：A1/A2/A3/A4/`array_plain_field` 1→0；X1–X7、Z3、Z4 0→1；A8/A9/A11/Z6 1→1；A5/A6/A7、Z1/Z2、结构体允保持；B8 R1–R25 gate 探针 0 diff；B7 255 探针 0 diff；R-12 11/11。
- 门/CI/回填/范围：门尝试1 1010.6s/1858/0/6/146+QEMU 8/8；CI `51941099709` success 4/4（API 核验）；回填 `1976aece` docs-only；borrow 126；测试 1858（9+3 `array_ref_field_read_allowed` + 3+10 `array_elem_receiver_ir79_conservative`）；范围 check.rs+lower.rs+borrow；无其它 crates/C+4/C+3/C+2。
- 边界：R26 数组元素字段引用读（二元/实参/聚合/普通字段/条件分支）；动态下标不匹配（保守）；a 后续仍用不剥离；根在前仍拒；数组接收者 IR-79 保守拒（有实参）；零实参/结构体保持；X3/X4/Z3/Z4 保守 FP（Rust 允）；Vec/结构体接收者保持（R24/R25 回归）；IR-78 保持 CLOSED（不重开）。

## 2. 判定 / IR-79 / 状态

- **IR-79 → CLOSED_BY_REVIEW [P0]**（D228 登记；R26 `31282152` 保守收口；P32d 复核）：X1/X2/X5/X6/X7 FN 已消；X3/X4/Z3/Z4 保守 FP；Z1/Z2/结构体保持；无新 FN；**残余 X3/X4/Z3/Z4 已知保守 FP（Rust 允、Man 拒；非 P0；不属 IR-79；候选 R27+；R27+ 根解析）**；P31 覆盖缺口记录不变；IR-78 保持 CLOSED_BY_REVIEW。
- **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；63+1+4+4+7=79；IR-79 CLOSED（P32d；fix R26）；R26 无其它新 IR；**不预判 v50**；B8 26/40=65%；B7 归档 29/40；R27 WIP；R28–R31 待。
- **C+4/D219–D229/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R26）；C+5=A；C+3/C+2 不动；D193–D229 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91（R26/IR-79 关闭待补；R27–R31 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：R27–R31 到齐/收口 → P32 批次复核（新 P0 候选逐项；通过且 Lead 登记后按实际关闭/v50+；不预判）；R26 残余 X3/X4/Z3/Z4（FP）→ R27+；R27+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P32d；task-90）：B8 R26 复核**通过**；IR-79 → CLOSED_BY_REVIEW [P0]；v49 79/CLOSED 63/OPEN 7（P0 3；P2 4；closed 64；P0 41/38）；R26 残余 X3/X4/Z3/Z4 保守 FP 候选 R27+；R26 无其它新 IR；R27–R31 未到/未审；不预判 v50；B8 26/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D229 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R26 独立 worktree/`%TEMP%`；CI 只读 API）；B8 R27+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
