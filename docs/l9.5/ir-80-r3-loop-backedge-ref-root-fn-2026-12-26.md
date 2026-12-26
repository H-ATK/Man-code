# IR-80 [P0] 循环回边字段引用读+根 FN（B9-R3 发现；B9-R2 允；Rust E0503；**CLOSED_BY_REVIEW**（R3 保守收口；P33c；D239））

- **登记**：Lead 2026-12-26 23:0x（D238）；来源：B9-R3 报告 §1/§3、independent P33c 确认；**OPEN/P0；B9-R3 保守收口改拒，未关闭**；v50。
- **现象**：循环回边场景字段引用读 + 根（M4 `for i in 0..3 { s += w.r.b + p.b + i }`；N4 `let x=w.r.b+p.b`；N8 嵌套 if；P1 `f(w.r.b,p.b)`；P2 `(w.r.b,p.b)`；P3 `r=&mut *w.r; for ... { r.b+p.b }`；P4 `w.r.b+q.b`）**B9-R2 均允（FN）**；Rust 实测 E0503（M4/N4/N8/P1/P2/P3 p.b；P4 q.b）；**B9-R3 保守收口改拒**。
- **根因**：`used_later` 线性扫描漏**循环回边**（r.b 最后使用但下一轮再借 w.r）；B9-R3 新增 `loop_uses_any` 可达表（BFS 找 `u→v` 回边/循环块）保守收口：循环内持有者仍用 → 不剥离 → 拒；break 无回边（N2/N7）与 for range preheader（P5）仍允；M3/N9/M1 保持允；N3/N5/N6 保持拒（Rust E0503）。
- **影响/状态**：**OPEN [P0]**；B9-R3 保守收口消 FN（M4/N4/N8/P1/P2/P3/P4 改拒）；R3 无其它新 P0；R4+ 复核/根解析；**array X3/X4 仍 FP→B9-R4+**；Vec X3/X4 非 FP；IR-78/IR-79 保持 CLOSED；P31/v45、P32/B8 归档不变。
- **v50**：80 findings；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/80；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 42/38；不预判 v51；不关闭。
- **证据**：`docs/l9.5/b9-r3-loop-body-field-ref-fn-2026-12-26.md` §1/§3；independent P33c；raw `%TEMP%9r3-probe`（不入库）；Rust E0503；R3 `b127669d`（门运行中）。

## 收口（D239；B9-R3/P33c；verify 6c31c0c9）

- **状态：CLOSED_BY_REVIEW [P0]**；fix B9-R3 `b127669d`/回填 `1c54e2e1`；门 862.9s/1864；CI `51964280244` success；borrow 132；测试 1864；R-12 11/11；范围 check.rs+borrow；B9 3/40。
- **修复**：M4/N4/N8/P1/P2/P3/P4 B9-R2 允→B9-R3 拒（Rust E0503）；保持允 M3/N2/N7/N9/P5/M1；保持拒 N3/N5/N6；`loop_uses_any` 可达表回边/循环块保守收口；R3 无其它新 P0/IR。
- **独立/verify**：verify `6c31c0c9`（R2/R3；IR-80 19 探针×R2/R3=38/38；Rust 19=12 拒+7 允；R1/R2 探针、B8 171、B7 175 0 diff；R-12 11/11；borrow 132/132）；independent P33c `b1ff8601`（B9-R3 通过；IR-80 候选确认；建议收口）。
- **残余**：**array X3/X4 仍拒（保守 FP；Rust 允）→B9-R4+**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；不预判 v52。
- **v51**：80/CLOSED_BY_REVIEW 64/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）；closed 65；P0 42/39；IR-78/IR-79 保持 CLOSED；P31/v45、P32/B8 归档不变；B9 3/40；B9-R4 WIP；P33=R1–R10（R1–R3 复核；R4–R10 待）；无发布/P0 不 waiver/L2。
