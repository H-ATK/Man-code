# 主线 B9 40 轮台账（2026-12-26 起；用户 21:0x「重新开40轮…重新从第一轮开始跑。跑40轮。继续」）

> **D234**：B8 归档于 29/40（R1–R29 收口；R30–R40 未跑；R29 已复核 P32g `3fc06e4c`；R29 verify 待补；P32 终稿待 R29–R31）；**B9 R1–R40 从第一轮开始**；基线=B8 R29 收口 `00fd1cdf`（v49 79/OPEN 7；IR-78/IR-79 CLOSED_BY_REVIEW；borrow 129；测试 1861；array X3/X4 仍 FP；P32=B8 R22–R31）。scheduled tasks 0；无运行中作业；旧 B8 goal paused（模型无 resume 权限；自动续跑待用户恢复 goal）。规则同 B8（GAP-03 主线；每轮增量/测试/证据/文档/状态/HANDOFF/提交推送/CI/回填/孤儿清理；不新增 Gate/语法；P0 不 waiver；L2；Gate-L 未过/1.0 未完成；无发布；C+4 冻结/C+5=A；不碰他人 WIP）。**B9 40 轮跑完自停并写摘要。**

| 轮次 | 日期 | 内容 | 测试/证据 | 门 | CI | 状态 |
|---|---|---|---|---|---|---|
| B9-R1 | 2026-12-26 | **重借用局部跨根祖先事实（R29 边界 FP 修复）**：S4 `r.b+q.b`/S5 `f(r.b,q.b)`/S6 `(r.b,q.b)` 旧拒（FP；rustc 允）→ 祖先 w 不再用时剥离其**全部**根事实（p/q）；T1/T2/T3/T4/T5 拒；S1/S2/S3/S8/S9 允；S7 嵌套重借用 + array X3/X4 仍 FP→B9-R2+；borrow 129→**130**；测试 1862；**门/CI 待回填** | 见证据；全量门（回填） | ⏳ 门中/待回填 | 待提交 |
| B9-R2–R40 | — | 待续（D234；自动续跑待 goal 恢复） | — | — | — | — |

## B9-R1（2026-12-26，B9 第一轮）— 重借用局部跨根祖先事实（R29 边界 FP 修复；S7 嵌套重借用 + array X3/X4 仍 FP→B9-R2+）
- **触发**：基线 B8 R29 `00fd1cdf`；S4 `let r=&mut *w.r; r.b+q.b`、S5 `f(r.b,q.b)`、S6 `(r.b,q.b)` 旧拒（`无法读取 q.b`；rustc 允：r.b 最后使用，w 之后不用）；根因 R29 剥离祖先事实只剥与 r 同根（p）的 w 事实，w 的 root q 事实（w.s）仍在。
- **修**：R22/R8/R12 祖先 a 不再用 → 剥离其**全部**根事实（`holder==a`；不再限同根）；S4/S5/S6 允。
- **保持拒（rustc 拒）**：T1 `...; w.s.b`、T2 `...; w.r.a`、T4/T5 后 `w.s.b`（w 后续仍用；E0503）；T3 `q.b+r.b`（根在前；E0503）；**S7 嵌套重借用 `r=&mut *w.r; r2=&mut *r; r2.b+p.b` 仍 FP→B9-R2+**；**array X3/X4 仍 FP→B9-R2+**；S1 `w.r.bump(w.s.b+1)`/S2 `w.r.add_mut(&mut *w.s)`/S3 `r.b+w.s.b`/S8/S9 保持允。
- **验证**：新测试 `reborrow_local_other_root_ancestor_allowed`（5 允+5 拒：S4/S5/S6/S8/S9；T1/T2/T3/T4/T5）；`borrow_soundness` **130/130**（129→130）；`l-mir` 53/0；`nll` 2/2；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `29479F5B…`）；示例 19 正确；总测试 **1862**；checks 406 不变；clippy 通过；evidence OK（B2 130/checks 406）。
- **状态**：**B9-R1 为重借用局部跨根祖先事实 FP 修复**；**IR-78/IR-79 CLOSED_BY_REVIEW（不重开）**；**S7 嵌套重借用 + array X3/X4 仍 FP→B9-R2+**；**Z3/Z4 已允；Vec X3/X4 非 FP**；**v49 79/OPEN 7（P0 3；P2 4）；CLOSED_BY_REVIEW 63；closed 64；P0 41/38 闭**；**P32 = B8 R22–R31（R22–R29 已复核 P32g `3fc06e4c`；R29 verify 待补；R30–R31 未跑；P32 终稿待；不预判 v50）**；B8 归档 29/40；B7 归档 29/40；B9 1/40；D178 C+4 冻结；C+3/C+2 未动；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；P0 不 waiver；L2；B9-R1 未独立复核；**旧 B8 goal paused；自动续跑待用户恢复 goal**。
- **文档/证据**：`b9-r1-reborrow-ancestor-other-root-2026-12-26.md`、P-253、P-252/P-251 交叉、21 §488、B9 台账 R1、17/三环 B9-R1、HANDOFF、manifest、B2 同步。
- **全量门/CI**：（回填）。
