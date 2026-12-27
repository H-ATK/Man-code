# B10-R12（B10 第十二轮；GAP-03 矩阵复核 + 边界发现）——A18 捕获后经根 `&mut` 写细化（对齐项）；**新发现 A57（FN-DIFF 候选；IR-83 同族；报 Lead 判）**；B10 12/40——2026-12-27

> **状态（B10-R12，2026-12-27 20:0x）**：B10 第十二轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R12 GAP-03（A18 评估）；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. A18 实测细化（R52；非新修复）
- **原矩阵**：A18「捕获后经根 `&mut`（p1 等）写 → 拒 / FP（保守；冻结候选）；Rust 视别名」。
- **本轮实测（Rust 1.100.1 对照）**：
  - **对齐（Rust 拒；Man 拒）**：A18a 只读闭包存活期写根 `p5.a`（Rust E0506）；A18c 写被捕获路径 `sa.w.inner.r.a`（E0506）；A18e 捕获前已持 `sa.w.inner.r` 的根 `p5` 写（E0506）。
  - **对齐（Rust 允；Man 允）**：A18b 闭包最后使用后写 `p5.a`（Rust OK）；A18j 调用后写 `p5.a`（Rust OK）；A18f 调用后读 `p5.a`（Rust OK）。
  - → 矩阵 `A18` 更正为 **CLOSED B10-R12（对齐项）**。
- **⚠ 新发现 A57（FN-DIFF 候选；IR-83 同族；报 Lead 判；不写成安全）**：
  - A18d `let mut f = || { sa.arr[0].inner.r.a = 9; ... }; p5.a = 7; let z = f()` → **Man 允（run=9）/ Rust E0506**；
  - A18h `let mut f = || { sa.w.inner.r.a = 9; ... }; p5.a = 7; let z = f()` → **Man 允（run=18）/ Rust E0506**；
  - 根因：FnMut 闭包 env 持有 `&mut p5`（`sa.w.inner.r` 等）副本，外部又写根 `p5`；闭包捕获后原 `sa` 的 `&mut p5` 事实在“sa 后续不再使用”时不再阻挡根写；**运行时为同一位置顺序写（run=9/18；未见双重释放/错值；无悬挂）**；
  - 含后续 `sa.w` 读/移（A18g/A18i）→ 仍拒（E-BORROW-CONFLICT）；只读闭包存活期写根 → 拒（对齐）；
  - **分类**：IR-83 同族残留（闭包/`&mut` 别名）；**是否 P0/FN-DIFF 由 Lead 判**；不新开 IR/P0 族；IR-83 保持 OPEN；**不写成安全**；探针 `p36-rust-diff-probes/b10r12/`（A18d/A18h run=9/18）。

## 2. 验证（B10-R12 构建；binary sha `0F8CDC9F39FFADBA`）
- 对齐项：拒 A18a/A18c/A18e；允 A18b（→21）、A18j（→16）、A18f（→42）。
- A57：A18d/A18h Man 允（run=9/18）vs Rust E0506；A18g/A18i 拒。
- **测试/计数**：新 `borrow_soundness::root_write_after_capture_b10r12`（**3 拒+3 允；仅对齐项**；A57 不写成断言）；`borrow_soundness` 176→**177**；总测试 1911→**1912**；R-12 **11/11**（sha `0F8CDC9F39FFADBA`）；示例 19 正确；clippy 0；`evidence -Update`（129/1916/6/1910/1912）+ `-CheckOnly` OK（B2 177/checks 406）。
- **CI 回填**：B10-R8 `f8778fc3`、R9 `7d14524a`、R10 `dc23818a` 状态见回填（本轮前查询：in_progress）；R1/R3–R7 4/4；R2 hash-fix windows audit flake 如实；R11 `86e9e314` CI 待回填；R12 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 118 行：`CLOSED 90 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 4 / FIXED 15`；**A18=CLOSED B10-R12**；**A57=FN-DIFF 候选（IR-83 同族；报 Lead 判）**；探针 `p36-rust-diff-probes/b10r12/`（A18a–j + README）。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A17 FIXED B10-R11；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A53 drop(field) CLOSED B10-R6；B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R12**：A18 矩阵细化 + A57 新发现（**报 Lead 判**；不新开 IR/P0 族；不写成安全）；A18 对齐项锁回归（3 拒+3 允）；**B9 clean 36/40 不变**；**B10 12/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R13+）**：**B10-R13 优先：A57 复核/评估**（Man 允/Rust E0506；是否需在 FnMut 捕获后保留根 `&mut` 事实；若收紧须评估现有 A15/R2 等允许形状；Lead 若判 FN-DIFF 可接受则文档化冻结）；其后按 D364：GAP-03（A17 经函数改捕获值/嵌套组合；B6/B13 评估）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock` 类型层或 23 章静态契约）→ GL-11j；GL-04a 续；每轮单次推送+CI。
