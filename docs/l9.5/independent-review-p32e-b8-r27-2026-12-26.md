# 独立评审 P32e：B8 R27 单元复核——**R27 通过（结构体/元组字段 Vec 元素字段引用读 FP；无新 IR；A10 更正对照）**；X3/X4/Z3/Z4 保守 FP→R28+；R28–R31 待；v49 不变（不预判 v50）（2026-12-26 19:5x–20:2x；D219–D230）

> **Lead clarification（D231，2026-12-26 20:2x）**：P32e 的 **X3/X4 指 R26 array X3/X4**（`a[0].r.bump(a[0].r.b+1)` / `add_mut(&mut *a[0].s)`；保守 FP；Rust 数组允）；**Vec X3/X4**（`v[0].r.bump(v[0].r.b+1)` / `add_mut(&mut *v[0].s)`）R25–R27 拒、Rust E0502/E0499 拒（一致；**非 FP**，verify `ac7b6276` 区分）；Z3/Z4（Vec 字面量/无关标量实参）保守 FP；以上 array X3/X4 与 Z3/Z4 留 R28+；IR-79 不重开；v49 不变；不预判 v50。


> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D230 IR-79 CLOSED/v49（79/OPEN 7；B8 26/40）；R27 `eae13d3c`/回填 `cccdeabd`（门 1110.5s/1859/0/6/146+QEMU 8/8；CI `51944234368` success 4/4；B8 27/40=67.5%）；P32 = B8 R22–R31（R22–R26 已复核 P32a–P32d；R27 本单元；R28–R31 待）；不预判 v50；不碰 R28+ WIP/锁。
> **结论（P32e；不代签/不发布/P0 不 waiver/L2）**：
> - **R27 复核通过**：`eae13d3c`（结构体/元组字段里的 Vec 元素 `&mut` 引用字段读后读根 FP 修复；A10 更正对照；X3/X4/Z3/Z4 保守 FP 留 R28+；**无新 P0/IR**）；**P1–P4/P6/P8/P9 R26 拒→R27 允**（7 允；Rust P1–P4/P6/P8/P9 = 0）；P5/P7 保持拒（Rust E0503）；O5–O9 根/接收者冲突保持拒；A10 按 D230 更正（R25/R26 均允；R27 保持）；测试 7 允+2 拒；borrow 127/1859；R-12 11/11；B8 R1–R26 gate 探针 0 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51944234368` success 4/4；门 1110.5s/1859+QEMU 8/8；evidence 1863/1859/6/1857。
> - **无新 IR/残留**：X3/X4/Z3/Z4 仍为已知保守 FP（Rust 允、Man 拒；非 P0；IR-79 不重开；**候选 R28+**）；R27 无其它新 P0；IR-78/IR-79 保持 CLOSED；**v49 保持：79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 41/38 闭**；B8 27/40=67.5%；B7 归档 29/40；R28 WIP；R29–R31 待；不预判 v50；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R27**）；C+5=A；D193–D230 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91（R27 待补）；verify task-89（repair zip；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：R28–R31 到齐/收口后加入 P32 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选逐项；通过且 Lead 登记后按实际关闭/v50+；不预判）；X3/X4/Z3/Z4 保守 FP→R28+；R28+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 1. R27 独立复核

| 用例 | R26 | R27 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| P1 `o.v[0].r.b+p.b`；P2 `+q.b`；P3 `f(o.v[0].r.b,p.b)`；P4 `(o.v[0].r.b,p.b)`；P6 普通字段；P8 `t.0.v[0].r.b+p.b`；P9 `o.inner.v[0].r.b+p.b` | 拒（FP） | **允** | 0 | R27 修 |
| P5 `...; o.v[0].s.b`；P7 `p.b+o.v[0].r.b` | 拒 | 拒 | E0503 | 保持 |
| O5 `p.bump(v[0].r.b)`；O6 `p.bump(a[0].r.b)`；O7 `p.bump(w.r.b)`；O8 `v[0].r.bump(w.s.b+1)`；O9 `w.r.bump(v[0].s.b+1)` | 拒 | 拒 | E0499/E0503 | 保持 |
| A10 if 条件分支 | 允 | 允 | 0 | 已允（D230 更正；非 R26 变化） |
| X3/X4/Z3/Z4 保守 FP | 拒 | 拒 | 0 | **FP 留 R28+**；不重开 IR-79 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R27 gate 9 探针 R26→R27：P1–P4、P6、P8、P9（`struct_vec_*`/`nested_struct_vec`/`tuple_vec`）1→0；P5/P7 1→1；`%TEMP%\b8r27-probe` P1–P4/P6/P8/P9 1→0、P5/P7 1→1、O1 1→0、O2–O4 0→0、O5–O9 1→1；B8 R1–R26 gate 探针 0 diff；B7 255 探针 0 diff；R-12 11/11。
- 门/CI/回填/范围：门尝试1 1110.5s/1859/0/6/146+QEMU 8/8；CI `51944234368` success 4/4（API 核验）；回填 `cccdeabd` docs-only；borrow 127；测试 1859（7+2 `struct_field_vec_ref_field_read_allowed`）；范围仅 check.rs+borrow；无其它 crates/C+4/C+3/C+2。
- 边界：Vec 元素前缀扩展为「以 `Field "ptr"` 结尾 + holder_path==[]」（结构体/元组/嵌套里的 Vec 字段）；`o` 后续仍用不剥离；根在前仍拒；动态下标保守；静态数组按数组规则；O5–O9 根/接收者冲突保持；X3/X4/Z3/Z4 保守 FP 留 R28+；IR-78/IR-79 保持 CLOSED；A10 更正对照；R21–R26 保持。

## 2. 判定 / 状态 / 待办

- **R27 复核通过**（FP 修复；无新 P0/IR）；X3/X4/Z3/Z4 保守 FP→R28+；R28 未审/未触碰；R29–R31 待；v49 不变；不预判 v50。
- **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；B8 27/40；B7 归档 29/40；R28 WIP；R29–R31 待。
- **C+4/D219–D230/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R27）；C+5=A；C+3/C+2 不动；D193–D230 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91（R27 待补；R28–R31 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：R28–R31 到齐/收口 → P32 批次复核；X3/X4/Z3/Z4 保守 FP→R28+；新 P0 候选逐项（待 Lead 登记后按实际关闭/v50+；不预判）；R28+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P32e；task-90）：B8 R27 复核**通过**；无新 P0/IR；X3/X4/Z3/Z4 保守 FP 候选 R28+；v49 不变；不预判 v50；B8 27/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D230 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R27 独立 worktree/`%TEMP%`；CI 只读 API）；B8 R28+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
