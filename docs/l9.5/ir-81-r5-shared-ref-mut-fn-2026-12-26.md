# IR-81 [P0] 经共享引用调 `&mut self`/写 `&mut` 字段仍可变更 FN（B9-R5 发现；B9-R4 允；Rust 拒；OPEN；R5 保守收口）

- **登记**：Lead 2026-12-26 23:5x（D242）；来源：B9-R5 报告 §1/§3、independent P33e 确认；**OPEN/P0；B9-R5 保守收口改拒，未关闭**；v52。
- **现象**：经共享引用调 `&mut self`/写 `&mut` 字段仍可变更（FN）——D1 `s:&W; s.r.bump(1)`、E1 `rr:&mut &W; rr.r.bump(1)`、E3b `vr:&Vec<W>; vr[0].r.bump(1)`、F6 `fn f(s:&W){s.r.bump(1)}`、F1 `fn f(v:Vec<W>){v[0].r.bump(1)}`、E2/E3 `&mut &W; sr.r.a=9` 在 B9-R4 均允（FN）→B9-R5 改拒；**Rust 实测：D1/F6/F1/E3b E0596；E3 E0594**；保持允 D2–D4/E4–E8；保持拒 B1/B2/C2/E11（E0594/E0596/E0507）。
- **根因**：`recv_ty==m.recv_ty` 捷径 + `place_mutability` 落 Local `&mut` 绕过共享屏障；B9-R5 新增 `behind_shared_ref`/`vec_index_immutable`/`type_behind_shared` 保守收口：共享引用屏障（Local 类型链/Field/Deref/Index 递归 + `type_behind_shared`）拒绝 `&mut self` 方法/`&mut` 字段写；`&mut &W` 内层 `&W` 屏障、`&Vec` 屏障、不可写 Vec 下标方法纳入；`&mut W`/owned/数组/元组/`&mut Vec`/mut v 保持。
- **影响/状态**：**OPEN [P0]**；B9-R5 保守收口消 FN（D1/E1/E3b/F1/F6/E2/E3 改拒）；R5 无其它新 P0；array X3/X4 仍 FP→B9-R6+；Vec X3/X4 非 FP；IR-78/79/80 保持 CLOSED；P31/v45、P32/B8 归档不变。
- **v52**：81 findings；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/81；P2 4：IR-28/29/35/38；P1 0）；closed 65；P0 43/39；不预判 v53；不关闭。
- **证据**：`docs/l9.5/b9-r5-shared-ref-mut-field-2026-12-26.md` §1/§3；independent P33e；raw `%TEMP%9r5-probe`（不入库）；Rust E0596/E0594；R5 `8275f102`（门运行中）。
