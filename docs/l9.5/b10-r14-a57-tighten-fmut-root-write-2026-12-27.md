# B10-R14（B10 第十四轮；A57 收紧；IR-83 同族）——FnMut 闭包存活期外部写根 → 拒（对齐 Rust E0506）；B10 14/40——2026-12-27

> **状态（B10-R14，2026-12-27 20:0x）**：B10 第十四轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**B10-R12 新发现 A57（FN-DIFF 候选；报 Lead 判）→ 本轮主动收紧修复（无需新 IR/P0 族）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A57（FnMut 闭包存活期外部写根：Man 允 → 拒；对齐 Rust E0506；IR-83 同族）
- **R52 发现**：A18d `let mut f = || { sa.arr[0].inner.r.a = 9; ... }; p5.a = 7; f()` 与 A18h `let mut f = || { sa.w.inner.r.a = 9; ... }; p5.a = 7; f()` → Man 允（run=9/18）、Rust E0506（`cannot assign to p5.a because it is borrowed`）。当时按“FN-DIFF 候选；报 Lead 判；不写成安全”登记；**本轮主动收紧**（对齐 Rust；无需 Lead 另行裁决即消除该 Man-允/Rust-拒 差异）。
- **根因**：FnMut 闭包写 env 字段时 lowering 把捕获源降低为临时 `&mut` 引用（`_t = ref mut sa`；env 字段 `_t`）；旧 `env_of` caps 检测因 `_t` 是内部名而跳过 → `captured` 不登记聚合 `sa` → 捕获窗口/根规则不覆盖 `sa` 的 `&mut` 字段根（p1..p6）→ 外部写根 `p5.a` 漏检；只读闭包直接捕获整根 `sa`（A18a 已拒）。
- **修（B10-R14；`crates/l-borrow/src/check.rs`）**：
  1. `env_of` caps：内部名临时 `&mut` 引用（`_t = ref mut <具名聚合>`）解析回其**具名聚合目标**（`sa`）并登记为捕获源；
  2. 根规则：若捕获 q 是 ref→聚合（`ref_root`+`agg_roots`），根集合取该聚合的 `&mut` 字段根（p1..p6）——闭包存活窗口内写/读这些根 → 拒；
  3. 只读闭包（捕获整根 `sa`）路径不变（roots_of(sa)=p1..p6）。
- **效果**：A18d/A18h **现拒**（E-BORROW-CONFLICT「闭包捕获了 sa（含 &mut…根 p1..p6）…又被写/读 p5」）；A18a/c/e/g/i 仍拒；A18b/A18j/A18f 仍允（闭包死后写/读，Rust OK）；R2→30、R4→23、N1–N3→23、Q1–Q3 拒、A15_1–4 允、A15_5–7 拒 **全部保持**。

## 2. 验证（B10-R14 构建；binary sha `981F691B917D620D`）
- **A57 修复**：A18d、A18h → REJ（E-BORROW-CONFLICT，根规则）；Rust 对照 E0506。
- **回归保持**：A18b→21、A18j→16、A18f→42 允；A18a/A18c/A18e/A18g/A18i 拒；R1 拒；R2→30、R4→23 允；N1/N2/N3→23 允；Q1/Q2/Q3 拒；A15_1→9、A15_2→9、A15_3→5、A15_4→18 允；A15_5/A15_6/A15_7 拒。
- **测试/计数**：`root_write_after_capture_b10r12` 增 A18d/A18h 拒（**3+2 拒、3 允**；测试数不变）；`borrow_soundness` **177/0**；总测试 **1912 不变**；R-12 **11/11**（sha `981F691B917D620D`）；示例 19 正确；`closure_owned_capture`/`drop_frontend`/`field_moves`/`init_flow`/`real_bench`/`miscompile_probes`（10/10）/`checks` 无失败；`clippy --all-targets -- -D warnings` 0；`evidence -Update` OK（129/1916/6/1910/1912）。
- **CI 回填**：B10-R10 `dc23818a`、R11 `86e9e314`、R12 `628da363`、R13 `d145d184` 状态见回填（本轮前：R10/R11/R12 in_progress；R13 待）；R1/R3–R9 4/4；R2 hash-fix windows audit flake 如实；R14 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 118 行：`CLOSED 90 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 16`；**A57=FIXED B10-R14（R54；Man 允→拒；对齐 Rust E0506；IR-83 同族）**；探针 `p36-rust-diff-probes/b10r14/`（A18a–j/R1–R4/A15_1–7 + README）。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A17 FIXED B10-R11；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A18 CLOSED B10-R12；A53 drop(field) CLOSED B10-R6；R-03 resolved B10-R13；B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R14**：A57 收紧（IR-83 同族；Man 允→拒，对齐 Rust E0506）；**非新 IR/P0 族**；A18b/A18j/A18f（死后写/读）与 R2/A15_1–4/A13/A14 不回归；**不写成“已验证”**（待 verify/独立复核）；**B9 clean 36/40 不变**；**B10 14/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R15+）**：按 D364：GAP-03（A17 经函数改捕获值/嵌套组合；B6 值传递 `Vec` `extend` 移动语义；B13 `&mut *vec_get` 引用语义评估）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约）→ GL-11j；GL-04a 续；18 §8.1/§8.2/§10 文字待 docs/Lead 同步（R-03）；每轮单次推送+CI。
