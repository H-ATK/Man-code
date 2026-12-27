# B10-R19（B10 第十九轮；GAP-25/GL-11j 错编译检测体系化·批 6）——B10-R6–R15 其余允许形状 8 形状 × 4 O 级运行值探针；B10 19/40——2026-12-27

> **状态（B10-R19，2026-12-27 20:0x）**：B10 第十九轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**Lead D372：A57 判 FN → B10-R14 已收紧修复**；用户选 C → **Gate-L 其他关键块**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 错编译检测体系化·批 6；补充覆盖；R59）
- **背景**：批 3 覆盖 B10-R8–R15、批 4 所有权/析构、批 5 B10-R1–R4；本轮补**其余未覆盖的 B10 允许形状**（B10-R1 C2/C7 提前返回/两分支 return；B10-R3 A6 数组元素隐式重借；B10-R2 A47 链+数组；B10-R9/A15；B10-R8/A14 N1；B10-R12/A18j/A18f）。
- **新探针**（`crates/lanc/tests/miscompile_probes.rs::b10_late_closure_probes_batch6_across_opt_levels`）：8 形状 × `-O0/-O2/-O3/-Os`：
  - r1_early_return → **21**；r1_both_return（helper `g7`）→ **21**；r3_array_elem → **7**；r2_chain_arr → **2**；a15_fmut_env → **18**；a14_n1_move_w → **23**；a18j → **16**；a18f → **42**。
  - 结果：**8 形状 × 4 O 级全部相符、stderr 空**；`miscompile_probes` 13→**14/14**。
- **边界记录**：helper 两分支都 `return` 时 Man 语法仍要求尾随 `return`（`E-MISSING-RETURN`；`g7` 加尾随 `return 0i64`）——语法规则、非错编译。

## 2. 验证（B10-R19 构建；binary sha `D7332DD52F5E0894` 不变）
- `cargo test -p lanc --test miscompile_probes` → **14/14 passed**（b10 批 6 1/1）。
- `clippy --all-targets -- -D warnings` 0；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；borrow 178 不变；总测试 1916→**1917**；evidence OK（129/1921/6/1915/1917；B2 178/checks 406）。
- **CI 回填**：B10-R15 `f6c58dfa`、R16 `eedf3010`、R17 `ecd2c9e7`、R18 `53b16cb4` 状态见回填（本轮前：R15–R18 in_progress）；R1/R3–R14 4/4（R2 hash-fix windows audit flake 如实）；R19 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10
- 矩阵行数不变（119）：`CLOSED 91 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 16`；探针 `p36-rust-diff-probes/b10r19/`（9 文件）；`summary.r59` 记录批 6。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A17 FIXED B10-R11+R15；A57 FIXED B10-R14；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A18 CLOSED B10-R12；A53 drop(field) CLOSED B10-R6；A58 CLOSED B10-R15；R-03 resolved B10-R13；B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R19**：只增运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 8 形状 × 4 O 级，非穷尽）；**B9 clean 36/40 不变**；**B10 19/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R20+）**：按 D364：GAP-03（B6 值传递 `Vec` `extend` 移动语义评估；B13 `&mut *vec_get` 引用语义；B14；A17 经函数改捕获值）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约）→ GL-11j（错编译检测批 7 / 或错误路径探针）；GL-04a 续；18 §8.1/§8.2/§10 文字待 docs/Lead 同步（R-03）；每轮单次推送+CI。
