# 独立评审 P32c：B8 R24–R25 / IR-78 收口复核——**R24 通过（V FP；IR-78 候选）；R25 通过（IR-78 保守收口；D226 更正）；IR-78 → CLOSED_BY_REVIEW；v47 78/CLOSED 62/OPEN 7（P0 3；P2 4；closed 63；P0 40/37）**；R25 新保守 FP Z3/Z4 候选 R26+；R26–R31 待（不预判 v48）（2026-12-26 18:3x–19:2x；D219–D227）

> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D224 IR-78 [P0] OPEN（v46 78/OPEN 8；P0 4：IR-01/02/03/78；closed 62；P0 40/36）；D225 R24 收口（`61d953a9`/回填 `d66a1d90`；门 975.6s/1855；CI `51935210961` success；borrow 123；B8 24/40=60%）；D226 更正 W1/W2/B4 为 Rust E0503 拒（R24 §4“rustc 允”不成立；R25 不得改允；D5 待 R25）；R25 `bfcb0c29`/回填 `78a162c4`（门 1059.0s/1856；CI `51937899340` success；borrow 124；B8 25/40=62.5%）；P32 = B8 R22–R31（R22/R23 已复核 P32a/P32b；R24–R25 本单元；R26–R31 待；R32–R40 下一批）；不预判 v48；不碰 R26+ WIP/锁。
> **结论（P32c；不代签/不发布/P0 不 waiver/L2）**：
> - **R24 复核通过（但含 IR-78 候选）**：`61d953a9`（Vec 元素字段引用读 FP 修复；发现 IR-78；R25 残留）；V1/V2/V6/V7/V18/Y1 R23 拒→R24 允（6 FP）；V4/V8/V10/V12/Y6 保持拒；**IR-78 候选独立确认**（X1–X7 R21–R24 允；X8 拒；Rust E0503/E0502/E0499）；**W1/W2/B4/D5 不是 FP（D226）**：R24 报告 §4“rustc 允”源于 `let _ = p.b`（不构成读）；真实 `let x=p.b` Rust **E0503 拒**；Man R21–R24 拒与 Rust 一致；R25 不改允；测试 6+5；borrow 123/1855；R-12 11/11；B8 R1–R23 探针 6 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 `d66a1d90` docs-only；CI `51935210961` success 4/4；门 975.6s/1855+QEMU 8/8；无其它新 IR。
> - **R25 复核通过（IR-78 保守收口；D226 更正）**：`bfcb0c29`（Vec 元素 `&mut` 引用字段接收者 + 实参保守拒；lowering；不改 check.rs/W）；**X1–X7 R24 允→R25 拒**（Rust 拒）；X8 保持拒；Z11 嵌套 0→1；**Z3 `bump(1)`/Z4 `bump(z1)` R24 允→R25 拒（新保守 FP；Rust 0；候选 R26+；代价记录）**；zero-arg Z1/Z2/Z7/Z8/Z9/Z10/Z12 允；结构体 Z5 允/Z6 拒；**W1/W2/B4/D5 仍拒且 Rust E0503（非 FP；D226 成立；R25 Rust 实测 full_w1_let/full_w2_let/full_b4_let/full_d5 E0503；full_w1_underscore 0 解释 R24 误判）**；测试 7 允+12 拒；borrow 124/1856；R-12 11/11；B8 R1–R24 gate 探针 0 diff；B7 255 探针 0 diff；范围 `l-mir/lower.rs`+borrow；回填 `78a162c4` docs-only；CI `51937899340` success 4/4；门 1059.0s/1856+QEMU 8/8。
> - **IR-78 → CLOSED_BY_REVIEW [P0]（D224 登记；R25 修复；P32c 复核；D226 更正）**：X1–X7/Z11 FN 已消；X8 保持；无新 FN；P31 覆盖缺口（Vec 元素接收者）已记录、P31/v45 结论不变；**R25 残余 Z3/Z4 为已知保守 FP（Rust 允、Man 拒；非 P0；候选 R26+，不属 IR-78；报 Lead）**；R24–R25 无其它新 IR；**v47：78 发现；CLOSED_BY_REVIEW 62；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 63；P0 40/37 闭；P1 12；P2 26（17/2/3/4）；62+1+4+4+7=78**；**不预判 v48**；B8 25/40=62.5%；B7 归档 29/40；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R25**）；C+5=A；D193–D227 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91（R23/R24/IR-78；`06c64e2c`；R25/D5 待补）；verify task-89（repair zip；GAP-35 OPEN；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：R26–R31 到齐/收口后加入 P32 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选逐项复核；通过且 Lead 登记后按实际关闭/v48+；不预判）；R25 残余 Z3/Z4 保守 FP → R26+（报 Lead）；R26+ WIP/锁不碰；verify（R25/IR-78 关闭）、docs 对齐。

## 1. R24 独立复核

| 用例 | R23 | R24 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| V1 `v[0].r.b+p.b`；V2 `+q.b`；V6 `f(v[0].r.b,p.b)`；V7 `(v[0].r.b,p.b)`；V18 `v[0].s.b+q.b`；Y1 `v[0].k+p.b` | 拒（FP） | **允** | 0 | R24 修 |
| V4/V8/V10/V12/Y6 | 拒 | 拒 | E0503 | 保持 |
| **X1–X7 Vec 接收者** | 允（FN） | 允（**FN；IR-78**） | E0503/E0502/E0499 | **IR-78 候选** |
| X8 `...; v[0].s.b` | 拒 | 拒 | E0503 | 一致 |
| W1/W2/B4/D5（`let x=p.b` 真实读） | 拒 | 拒 | **E0503（D226）** | 非 FP；不改允（R24 §4 更正） |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R24 gate 11 探针 R23→R24 6 变化（V1/V2/V6/V7/V18/Y1 1→0）；B8 R1–R23 探针 6 diff；B7 255 探针 0 diff；X1–X7 在 R21/R22/R23/R24 均 0（FN 窗口）；X8 1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 975.6s/1855/0/6/146+QEMU 8/8；CI `51935210961` success 4/4（API 核验）；回填 `d66a1d90` docs-only；borrow 123；测试 1855（1859/6/1853/1855）；范围 check.rs+borrow；无其它 crates/C+4/C+3/C+2。
- 更正：R24 报告 §4 将 W1/W2/B4/D5 列为 FP（“rustc 允”）不成立——真实读 `let x=p.b` Rust E0503；`let _ = p.b` 不构成读；Man 拒一致；D226 更正；R25 不改允。

## 2. R25 独立复核

| 用例 | R24 | R25 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| X1–X7 `v[0].r.bump(p.b)`/`q.b`/`v[0].r.b+1`/`add_mut(&mut *v[0].s)`/`&mut p`/`&mut q`/`p.a` | 允（FN） | **拒** | E0503/E0502/E0499 | **IR-78 修** |
| Z11 嵌套 `vv[0][0]...` 带实参 | 允 | **拒** | E0503 | 修（保守） |
| Z3 `v[0].r.bump(1)`；Z4 `bump(z1)` | 允 | **拒（新保守 FP）** | 0 | **候选 R26+** |
| X8；Z6 `w.r.bump(p.b)` | 拒 | 拒 | E0503 | 保持 |
| Z1 `bump0()`；Z2 `bump0(); p.b`；Z7/Z8 `bump0(); v[0].s.b`/`p.b=5`；Z9 `bump0()+p.b`；Z10 `+q.b`；Z12 嵌套零实参 | 允 | 允 | 0 | 保持 |
| Z5 `w.r.bump(1)` | 允 | 允 | 0 | 结构体保持 |
| W1/W2/B4/D5（`let x=p.b`） | 拒 | 拒 | **E0503** | 非 FP；D226 成立（R25 Rust 实测：full_w1_let/full_w2_let/full_b4_let/full_d5 E0503；full_w1_underscore 0） |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R25 gate 19 探针 R24→R25：X1–X7、Z11、Z3、Z4 0→1；X8、Z6 1→1；zero-arg/struct 允保持；B8 R1–R24 gate 探针 R24→R25 **0 diff**；B7 255 探针 0 diff；`%TEMP%\b8r25-probe` X/Z 独立复跑一致；R-12 11/11。
- 门/CI/回填/范围：门尝试1 1059.0s/1856/0/6/146+QEMU 8/8；CI `51937899340` success 4/4（API 核验）；回填 `78a162c4` docs-only；borrow 124；测试 1856（1860/6/1854/1856）；范围 `l-mir/lower.rs`+borrow；无其它 crates/C+4/C+3/C+2。
- 边界：R25 以保守拒消 IR-78 FN：Vec 元素 `&mut` 引用字段接收者**有实参**一律不自动重借用→拒；零实参仍允；结构体接收者不变；代价 Z3/Z4 保守 FP（候选 R26+）；W/D5 非 FP（D226）；无新 P0/IR。

## 3. 判定 / IR-78 / 状态

- **IR-78 → CLOSED_BY_REVIEW [P0]**（D224 登记；R25 `bfcb0c29` 保守收口；P32c 复核；D226 更正）：X1–X7/Z11 FN 已消；X8/Z6 保持；无新 FN；P31 覆盖缺口记录（Vec 元素接收者；P31/v45 结论不变）；**R25 残余 Z3/Z4 为已知保守 FP（Rust 0；Man 拒；候选 R26+；非 P0；不属 IR-78）**。
- **v47**：**78 发现；CLOSED_BY_REVIEW 62；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 63；P0 40/37 闭；P1 12；P2 26（17/2/3/4）；62+1+4+4+7=78；IR-73..77 CLOSED（D221）；IR-78 CLOSED（P32c；fix R25）；R24–R25 无其它新 IR；**不预判 v48**；B8 25/40=62.5%；B7 归档 29/40。
- **C+4/D219–D227/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R25）；C+5=A；C+3/C+2 不动；D193–D227 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91（P32 R23/R24/IR-78 `06c64e2c`；R25/IR-78 关闭待补；R26–R31 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：R26–R31 到齐/收口 → P32 批次复核（新 P0 候选逐项；通过且 Lead 登记后按实际关闭/v48+；不预判）；R25 残余 Z3/Z4（FP）→ R26+（报 Lead）；R26+ WIP/锁不碰；verify/docs 对齐。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P32c；task-90）：B8 R24 复核**通过**（V FP；IR-78 候选）；R25 复核**通过**（IR-78 保守收口；D226 更正）；**IR-78 → CLOSED_BY_REVIEW [P0]**；v47 78/CLOSED 62/OPEN 7（P0 3；P2 4；closed 63；P0 40/37）；R25 残余 Z3/Z4 FP 候选 R26+；R24–R25 无其它新 IR；R26–R31 未到/未审；不预判 v48；B8 25/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D227 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38 或 IR-73..77。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R24/R25 独立 worktree/`%TEMP%`；CI 只读 API）；B8 R26+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
