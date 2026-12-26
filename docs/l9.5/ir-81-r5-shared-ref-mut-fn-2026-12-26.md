# IR-81 [P0] 经共享引用调 `&mut self`/写 `&mut` 字段仍可变更 FN（B9-R5 发现；B9-R4 允；Rust 拒；**CLOSED_BY_REVIEW**（R5 保守收口；P33e；D243））

- **登记**：Lead 2026-12-26 23:5x（D242）；来源：B9-R5 报告 §1/§3、independent P33e 确认；**OPEN/P0；B9-R5 保守收口改拒，未关闭**；v52。
- **现象**：经共享引用调 `&mut self`/写 `&mut` 字段仍可变更（FN）——D1 `s:&W; s.r.bump(1)`、E1 `rr:&mut &W; rr.r.bump(1)`、E3b `vr:&Vec<W>; vr[0].r.bump(1)`、F6 `fn f(s:&W){s.r.bump(1)}`、F1 `fn f(v:Vec<W>){v[0].r.bump(1)}`、E2/E3 `&mut &W; sr.r.a=9` 在 B9-R4 均允（FN）→B9-R5 改拒；**Rust 实测：D1/F6/F1/E3b E0596；E3 E0594**；保持允 D2–D4/E4–E8；保持拒 B1/B2/C2/E11（E0594/E0596/E0507）。
- **根因**：`recv_ty==m.recv_ty` 捷径 + `place_mutability` 落 Local `&mut` 绕过共享屏障；B9-R5 新增 `behind_shared_ref`/`vec_index_immutable`/`type_behind_shared` 保守收口：共享引用屏障（Local 类型链/Field/Deref/Index 递归 + `type_behind_shared`）拒绝 `&mut self` 方法/`&mut` 字段写；`&mut &W` 内层 `&W` 屏障、`&Vec` 屏障、不可写 Vec 下标方法纳入；`&mut W`/owned/数组/元组/`&mut Vec`/mut v 保持。
- **影响/状态**：**OPEN [P0]**；B9-R5 保守收口消 FN（D1/E1/E3b/F1/F6/E2/E3 改拒）；R5 无其它新 P0；array X3/X4 仍 FP→B9-R6+；Vec X3/X4 非 FP；IR-78/79/80 保持 CLOSED；P31/v45、P32/B8 归档不变。
- **v52**：81 findings；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/81；P2 4：IR-28/29/35/38；P1 0）；closed 65；P0 43/39；不预判 v53；不关闭。
- **证据**：`docs/l9.5/b9-r5-shared-ref-mut-field-2026-12-26.md` §1/§3；independent P33e；raw `%TEMP%9r5-probe`（不入库）；Rust E0596/E0594；R5 `8275f102`（门运行中）。

## 收口（D243；B9-R5/P33e；verify 33b3cd11）

- **状态：CLOSED_BY_REVIEW [P0]**；fix B9-R5 `8275f102`/回填 `33bed442`；门 791.0s/1866；CI `51969817624` success；borrow 134；测试 1866；R-12 11/11；范围 `l-hir/src/check.rs`+borrow；B9 5/40。
- **修复**：D1/E1/E3b/F6/F1（共享引用调 `&mut self`）与 E2/E3（共享引用写 `&mut` 字段）R4 允→R5 拒（Rust E0596/E0594）；保持允 D2–D4/E4–E8、R4 A1、S7；保持拒 B1/E11；`behind_shared_ref`/`type_behind_shared`/`vec_index_immutable` 保守收口；R5 无其它新 P0。
- **独立/verify**：verify `33b3cd11`（23 探针×R4/R5=46/46；Rust 23=11 拒+12 允；R4/R3/R2/R1 探针、B8 171、B7 175 全 0 diff；R-12 11/11；borrow 134/134）；independent P33e `a9aada7b`（B9-R5 通过；IR-81 候选确认；建议收口）。
- **残余**：**array X3/X4 仍 FP→B9-R6+**；Vec X3 非 FP；M4 拒（IR-80 保持）；不预判 v54。
- **v53**：81/CLOSED_BY_REVIEW 65/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）；closed 66；P0 43/40；IR-78/79/80 保持 CLOSED；B9 5/40；B9-R6 WIP；P33=R1–R10；无发布/P0 不 waiver/L2。
