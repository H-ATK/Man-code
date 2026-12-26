# IR-78 [P0] Vec 元素接收者自动重借用 FN（R24 发现；R21–R24 允；Rust 拒；OPEN，待 R25+ 修）

- **登记**：Lead 2026-12-26 18:3x（D224）；来源：R24 报告 §3、independent P32c、R24 `61d953a9`；**OPEN/P0；未修复/未关闭**；v46。
- **现象**：`v: Vec<&mut T>` 元素字段接收者 `v[0].r.bump(p.b)`（X1–X7 同类）在 R21–R24 均**允**，但 Rust `E0503/E0502/E0499` 拒：`v[0].r` 与 `p.b` 的 `&mut` 别名冲突应报；Man 漏报（FN）。X8（`v[0].r.bump(p.b); let y=v[0].s.b`）拒（一致）。
- **根因**：R21 lowering 自动重借用事实对 **Vec 元素字段**未解析到元素根 p/q；R21 前 copy 会拒（FP），R21+ 变 allow（FN）；**P31 复核未覆盖 Vec 元素接收者**（范围 R1–R21；候选 R21–R24 均允）。
- **影响**：P0 借用 soundness FN；R25 预期修（同时处理 R24 循环体读根 W1/W2/B4/D5 残留）；修复后 P32 复核/verify；**P31/v45 不变**（IR-78 为新候选，不追改已收口 P31 结论；覆盖缺口记录）。
- **证据**：`docs/l9.5/b8-r24-vec-elem-ref-field-read-2026-12-26.md` §3；independent P32c；raw `%TEMP%8r24-probe` X1–X8（不入库）；Rust 对照 E0503/E0502/E0499。
- **状态**：**OPEN [P0]**；v46 78 findings/OPEN 8（P0 4：IR-01/02/03/78；P2 4）；closed 62；P0 40/36；**不预判 v47/不关闭**；无 P0 waiver；B8 23/40（R24 WIP）；R25 修复待。
