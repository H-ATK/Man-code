# IR-79 [P0] 数组元素接收者自动重借用 FN（R26 发现；R25 允；Rust 拒；**CLOSED_BY_REVIEW**（R26 保守收口；P32d；D230））

- **登记**：Lead 2026-12-26 19:3x（D228）；来源：R26 报告 §3、independent P32d、R26 `31282152`；**OPEN/P0；R26 保守收口（X1/X2/X5/X6/X7 改拒）但未关闭**；v48。
- **现象**：数组元素 `&mut` 引用字段接收者 `a[0].r.bump(p.b)`（X1/X2/X5/X6/X7）在 R25 仍允（FN），R26 改拒；Rust E0503/E0499；X3 `a[0].r.bump(a[0].r.b+1)`、X4 `add_mut(&mut *a[0].s)` Rust 允但 R26 拒（保守 FP）；Z3/Z4 仍保守 FP；Z1/Z2 零实参允；结构体保持。
- **根因**：R21 lowering 自动重借用事实对**数组元素**（投影 `[Index, Field r]`；R25 只覆盖 Vec `Field "ptr"`）未解析到元素根 p/q → 有实参时漏检；R21 前 copy 会拒（FP），R21+ 变允许（FN）。R26 以「接收者路径含 `Index` + 有实参 → 不自动重借用」保守收口；R27+ 待真正根解析/实参分析。
- **证据**：`docs/l9.5/b8-r26-array-ref-field-ir79-2026-12-26.md` §3；independent P32d；verify R26；raw `%TEMP%8r26-probe`（不入库）；Rust X1/X2/X5/X6/X7 E0503/E0499；X3/X4/Z3/Z4 Rust 0。
- **状态**：**OPEN [P0]**；R26 WIP（`31282152`；门运行中）；v48 79 findings/OPEN 8（P0 4：IR-01/02/03/79；P2 4）；closed 63；P0 41/37；**不预判 v49/不关闭**；R27+ 复核/修复待；R26 无其它新 P0。

## 收口（D230；R26/P32d）

- **状态：CLOSED_BY_REVIEW [P0]**；fix R26 `31282152`/回填 `1976aece`；门 1010.6s/1858；CI `51941099709` success；borrow 126；test 1858；范围 check.rs+lower.rs+borrow。
- **修复**：X1/X2/X5/X6/X7 R25 允→R26 拒（Rust E0503/E0499）；X8/Z6 保持拒；Z1/Z2/Z5 允；结构体保持；R26 无其它新 P0；A 组 A1–A4/A10b R25 拒→R26 允；A8/A9/A11 拒。
- **独立/verify**：verify `28220d81`（25 探针×R25/R26=50/50；Rust 25=9 拒+16 允；R25→R26 0 diff；B8 171 0 diff；B7 175 0 diff；R-12 11/11）；independent P32d `4bafb40d`（R26 通过；IR-79 → CLOSED_BY_REVIEW；v49）。
- **更正**：R26 报告 A10（if 条件）R25/R26 已允（0→0）；实际变化 A1–A4/A10b（D230；R26 报告已加 Lead correction）；A10b 属数组普通字段读。
- **残余**：**X3/X4/Z3/Z4 保守 FP**（Rust 允、R26 拒）→ R27+ 真根解析/实参分析候选；非 P0/不属 IR-79；不预判 v50。
- **v49**：79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）；closed 64；P0 41/38；IR-78 CLOSED；P31/v45、P32c/v47 不变；B8 26/40；R27 WIP；P32 终稿待 R27–R31；无发布/P0 不 waiver/L2。
