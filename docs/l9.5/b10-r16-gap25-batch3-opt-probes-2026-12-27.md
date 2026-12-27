# B10-R16（B10 第十六轮；GAP-25/GL-11j 错编译检测体系化·批 3）——B10-R8–R15 允许形状 9 形状 × 4 O 级运行值探针 + A17 经 `&mut` 函数调用边界 D1–D5；B10 16/40——2026-12-27

> **状态（B10-R16，2026-12-27 20:0x）**：B10 第十六轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**Lead D372：A57 判 FN（非 FN-DIFF；IR-83 同族；R14 必修）→ B10-R14 已收紧修复（A18d/A18h → 拒，对齐 Rust E0506）**；用户选 C → **Gate-L 其他关键块**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 错编译检测体系化·批 3；R56）
- **背景**：B10-R8–R15 的 FP 收窄（A14/A15/A17/A18/A57/B7 等）此前以编译期允许/拒绝 + 少量 `--run` 单点值验证；缺“**多优化级运行值一致**”的错编译检测。
- **新探针**（`crates/lanc/tests/miscompile_probes.rs::b10_closure_probes_batch3_across_opt_levels`）：9 个允许形状 × `-O0/-O2/-O3/-Os` 运行值断言：
  - a17_read → **22**；a17e_read_w → **42**；a14_nested_write → **23**；r2_nested_fmut → **30**；a15_twice → **5**；a18b_after → **30**；c1_nested_indirect → **23**；b7_vec_extend → **2**（独立最小 fixture 免未使用告警）。
  - 结果：**9 形状 × 4 O 级全部相符**；`miscompile_probes` 10→**11/11**。
- **A17 经 `&mut` 函数调用边界（D1–D5；probes `b10r16/`）**：`f=||{wr_sa(&mut sa); 1}` + 外部写 `p5.a`（D1）/`&mut p5` 借用（D2）/写 `sa.w…`（D3）/读 `p5.a`（D4）/移 `sa.w`（D5）→ **全部拒**（Rust E0506/E0505 对齐）；闭包经 `&mut` 函数**改**捕获值不视为纯只读；**无新增 Man-允/Rust-拒 缺口**。

## 2. 验证（B10-R16 构建；binary sha `D7332DD52F5E0894` 不变）
- `cargo test -p lanc --test miscompile_probes` → **11/11 passed**（b10 批 3 1/1）。
- `clippy --all-targets -- -D warnings` 0；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；borrow 178 不变（本轮未改 borrow）；总测试 1913→**1914**；evidence OK（129/1918/6/1912/1914；B2 178/checks 406）。
- **CI 回填**：B10-R14 `38de4f6b`、R15 `f6c58dfa` 状态见回填（本轮前 in_progress）；R1/R3–R13 4/4（R2 hash-fix windows audit flake 如实）；R16 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10
- 矩阵行数不变（119）：`CLOSED 91 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 16`；A17=FIXED B10-R11+R15；A57=FIXED B10-R14；A58=CLOSED B10-R15；探针 `p36-rust-diff-probes/b10r16/`（D1–D5 + README）；`summary.r56` 记录批 3。
- **A57 Lead 判 FN 回应（D372）**：B10-R14 已把 A18d/A18h 由 Man 允（run=9/18）收紧为**拒**（对齐 Rust E0506）；R14 报告/矩阵/FN-DIFF 计数已将 A57 记为 FIXED（FN-DIFF 4→3；FIXED 15→16）；task-129 verify 可据 R14/R15 材料复核。

## 4. 边界（诚实）
- **B10-R16**：只增运行探针与边界探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 9 形状 × 4 O 级，非穷尽）；**B9 clean 36/40 不变**；**B10 16/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R17+）**：按 D364：GAP-03（B6 值传递 `Vec` `extend` 移动语义评估；B13 `&mut *vec_get` 引用语义；A17 经函数改捕获值）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约）→ GL-11j（错编译检测批 4/更多形状）；GL-04a 续；18 §8.1/§8.2/§10 文字待 docs/Lead 同步（R-03）；每轮单次推送+CI。
