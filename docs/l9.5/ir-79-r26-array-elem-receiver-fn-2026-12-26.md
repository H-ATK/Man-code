# IR-79 [P0] 数组元素接收者自动重借用 FN（R26 发现；R25 允；Rust 拒；OPEN，待 R27+ 根解析/复核）

- **登记**：Lead 2026-12-26 19:3x（D228）；来源：R26 报告 §3、independent P32d、R26 `31282152`；**OPEN/P0；R26 保守收口（X1/X2/X5/X6/X7 改拒）但未关闭**；v48。
- **现象**：数组元素 `&mut` 引用字段接收者 `a[0].r.bump(p.b)`（X1/X2/X5/X6/X7）在 R25 仍允（FN），R26 改拒；Rust E0503/E0499；X3 `a[0].r.bump(a[0].r.b+1)`、X4 `add_mut(&mut *a[0].s)` Rust 允但 R26 拒（保守 FP）；Z3/Z4 仍保守 FP；Z1/Z2 零实参允；结构体保持。
- **根因**：R21 lowering 自动重借用事实对**数组元素**（投影 `[Index, Field r]`；R25 只覆盖 Vec `Field "ptr"`）未解析到元素根 p/q → 有实参时漏检；R21 前 copy 会拒（FP），R21+ 变允许（FN）。R26 以「接收者路径含 `Index` + 有实参 → 不自动重借用」保守收口；R27+ 待真正根解析/实参分析。
- **证据**：`docs/l9.5/b8-r26-array-ref-field-ir79-2026-12-26.md` §3；independent P32d；verify R26；raw `%TEMP%8r26-probe`（不入库）；Rust X1/X2/X5/X6/X7 E0503/E0499；X3/X4/Z3/Z4 Rust 0。
- **状态**：**OPEN [P0]**；R26 WIP（`31282152`；门运行中）；v48 79 findings/OPEN 8（P0 4：IR-01/02/03/79；P2 4）；closed 63；P0 41/37；**不预判 v49/不关闭**；R27+ 复核/修复待；R26 无其它新 P0。
