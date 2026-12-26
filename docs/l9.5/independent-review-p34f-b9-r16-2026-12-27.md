# 独立评审 P34f：B9-R16 单元复核——**B9-R16 通过（Vec 死亡可变持有者：`o=W(&mut p,…)` 未用后 `v[0].r.bump(p.b)`/`add_mut(&mut p)` 放行；逃逸/被借/后续使用/容器别名仍拒；w→arr &mut FP→B9-R17+；无新 IR）**；B9 16/40；R17 WIP；v55（不预判 v56）（2026-12-27 04:4x–04:5x；D234–D266）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R16 `8abe93ea`/回填 `d7e364e7`**（门尝试1 779.8s/1878/0/6/146+QEMU 8/8 PASSED；CI `52004571143` success 4/4 attempt1；borrow 146；B9 16/40；**R17 WIP**）；R16 本单元；R17–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34f；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R16 复核通过（Vec 死亡可变持有者 FP 收口；无新 P0/IR）**：`8abe93ea`（`crates/l-mir/src/lower.rs`+borrow；`PersistScan` 增 `escaped`（裸局部出现于实参/`&`/`&mut` 操作数/返回/数组·元组元素/赋值目标根 → 逃逸恒活跃）；去掉 Vec 的 `borrow_all_mut_counts`，数组/Vec 统一 `plain_ok`：`live(h)=h==接收者根||escaped(h)||loop_used(h)||last_use(h)>call_pos`；`&mut` 访问与任何活跃借用冲突、只读只与活跃可变冲突（R12 语义保持））：**Vec 死亡可变持有者 R15 拒（FP）→R16 允**：`o=W(&mut p,&mut q)` 未用后 `v[0].r.bump(p.b)`、`p.b+q.b`、`add_mut(&mut p)`、调用前读 `o.s.a`、循环内调用且 `o` 未用（5 gate 探针 1→0；Rust 0）；**保持拒**：`vec_push(v,o)` 移动（E0503）、`let x=&o; … x.s.a` 借出（E0503）、`o.s.a` 调用后读（E0503）、循环后读 `o.s.a`（E0503）、`mr=&mut v` 容器别名、`vec_push(v,W(&mut p,…))` 后 `v[0].r.bump(p.b)` 容器借入（E0503）、自读 `v[0].r.bump(v[0].r.b)`；**保守 FP→B9-R17+**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 0；Man 根 sa 借用检查→拒）；无新 FN（escaped 保守放大活跃；R11–R15 全部测试+mr/Z11 回归通过）；测试 5 允+7 拒；borrow 146/1878；R-12 11/11；R16 gate 12 探针（5 变化）+`%TEMP%` b9r16-probe+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `52004571143` success 4/4 attempt1；门 779.8s/1878+QEMU 8/8；evidence 1882/1878/6/1876。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 16/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R17 WIP；R18–R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R16**）；C+5=A；D193–D266 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R16 verify 待）；docs task-102；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R16 到齐后交叉；R17–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；w→arr `&mut` FP→B9-R17+；P34 终稿待 R20。

## 1. B9-R16 独立复核

| 用例 | B9-R15 | B9-R16 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| `o=W(&mut p,&mut q)` 未用；`v[0].r.bump(p.b)`/`p.b+q.b`/`add_mut(&mut p)`；调用前读 `o.s.a`；循环内且 `o` 未用 | 拒（FP） | **允** | 0 | **Vec 死亡可变持有者放行** |
| `vec_push(v,o)` 移动；`let x=&o; … x.s.a` 借出；`o.s.a` 调用后读；循环后读 `o.s.a`；`mr=&mut v`；容器借入根；自读 | 拒 | 拒 | E0503/E0502 | 保持 |
| R7–R15（数组/Vec/结构兄弟/跨数组字段） | 允/拒 | 保持 | 一致 | 保持 |
| **w→arr `&mut`（`sa.w.r.add_mut(&mut *sa.arr[0].r)`）** | 拒 | 拒（**FP**） | 0 | **→B9-R17+** |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R16 gate 12 探针 R15→R16：`vec_dead_owner_binary`、`vec_dead_owner_mut`、`vec_dead_owner_read`、`vec_loop_owner_unused`、`vec_owner_read_before` 1→0（5）；`vec_borrowed_owner`、`vec_escaped_move`、`vec_loop_owner_alive`、`vec_mr_alias`、`vec_owner_alive`、`vec_root_borrowed`、`vec_self_read` 1→1；`%TEMP%\b9r16-probe`：A16_vec_dead_owner/_i2/_mut 1→0；R16_vec_loop_owner/R16_vec_owner_read_before 1→0；R16_vec_borrowed_owner/dead_owner_self/escaped_move/loop_escaped/mr_regress/owner_alive 1→1；`w_mut_arr` 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 779.8s/1878/0/6/146+QEMU 8/8 PASSED；CI `52004571143` success 4/4 attempt1（API 核验）；回填 `d7e364e7` docs-only；borrow 146；测试 1878；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：死亡持有者放行；移动/借出/后续使用/循环后读/容器别名/容器借入/自读保持拒（Rust E0503 对齐）；w→arr `&mut` 仍 FP→B9-R17+；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R16 gate 1878/1878 含 borrow 146；verify 待）**；B7 66 诊断变化（D245/D246；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R16 复核通过**；Vec 死亡可变持有者 FP 收口；w→arr `&mut` FP→B9-R17+；R17 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 16/40；B8 归档 29/40；B7 归档 29/40；R17 WIP；R18–R20 待。
- **C+4/D193–D266/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R16）；C+5=A；C+3/C+2 不动；D193–D266 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R16 verify 待）；docs task-102；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R16；R17–R20 到齐/收口 → P34 批次复核；w→arr `&mut` FP→B9-R17+；新 P0 候选逐项（先报 Lead、不自行关闭）；R17+ WIP/锁不碰；P34 终稿待 R20。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34f；task-99）：B9-R16 复核**通过**；Vec 死亡可变持有者 FP 收口；w→arr `&mut` FP→B9-R17+；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 16/40；B8 归档 29/40；B7 归档 29/40；R17 WIP；R18–R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D266 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R17+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
