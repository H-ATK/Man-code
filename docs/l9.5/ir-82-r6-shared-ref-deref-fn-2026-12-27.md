# IR-82 [P0] 经共享引用字段显式 `&mut *s.r`/`*s.r = …` 仍可变更 FN（B9-R6 发现；B9-R5 允；Rust 拒；OPEN；R6 保守收口）

- **登记**：Lead 2026-12-27 00:1x（D244）；来源：B9-R6 报告 §1/§3、independent P33f 确认；**OPEN/P0；B9-R6 保守收口改拒，未关闭**；v54。
- **现象**：显式 `&mut *s.r`/`*s.r = …` 经共享引用字段仍可变更（FN）——H1 `s:&W; &mut *s.r`、H2 `fn f(s:&W)`、H3 `rr:&mut &W; &mut *rr.r`、H5 `fn f(v:Vec<W>)`、H11 `*s.r=…`、I6 `&mut *(*s).r`（+G1/G4）在 B9-R5 均允（FN）→B9-R6 改拒；**Rust 实测：H1/H2/H5/I6 E0596；H11 E0594；I2 E0596**；保持允 H6–H10/I1/I3/I5（`&mut *` owned/`&mut W`/数组/元组/`mut v` 等）；保持拒 G10/G6/G7/G8/G2/G3。
- **更正**：**I2 `&mut s.r`（s:&W）在 B9-R5 已拒（1→1）**；R6 报告把 I2 列为 R5 允→R6 拒过宽；实际 R6 变化 H1/H2/H3/H5/H11/I6+G1/G4；R6 报告已加 Lead correction。
- **根因/收口**：`place_mutability` 的 `Unary Deref`（inner 类型 `&mut T`/`*mut T`）只看 `inner.ty=&mut T` 绕过共享屏障；B9-R6 新增 `deref_behind_shared(inner)`（`!matches!(inner.kind, Local)` 且 `behind_shared_ref(inner)`）→ 拒「不能通过 &T 写」；`vec_index_immutable` → 拒；本地 `sr: &mut &Pair` 写引用槽保持允。
- **影响/状态**：**OPEN [P0]**；B9-R6 保守收口消 FN（H1/H2/H3/H5/H11/I6 改拒）；R6 无其它新 P0；array X3/X4 仍 FP→B9-R7+；Vec X3/X4 非 FP；IR-78/79/80/81 保持 CLOSED；P31/v45、P32/B8 归档不变。
- **v54**：82 findings；CLOSED_BY_REVIEW 65；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/82；P2 4：IR-28/29/35/38；P1 0）；closed 66；P0 44/40；不预判 v55；不关闭。
- **证据**：`docs/l9.5/b9-r6-shared-ref-deref-borrow-2026-12-27.md`；independent P33f；raw `%TEMP%9r6-probe`（不入库）；Rust E0596/E0594；R6 `0ca19b69`（门运行中）。
