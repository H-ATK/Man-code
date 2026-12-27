# B13-R16（B13 第十六轮；GAP-25/GL-11j 批 21）——`match` 表达式（值位置）：String / 调用实参 / 元组 / 结构体 / fn 调用臂 / 嵌套 match：6 形状 × 4 O 级运行值（24/2/34/56/4/2）；B13 16/40——2026-12-27

> **状态（B13-R16，2026-12-27 23:5x）**：B13 第十六轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 21：`match` 表达式（值位置）4 O 级；R91）
- **背景**：`match` 可作表达式（值位置）；`if` 非表达式（E-PARSE-EXPR）；`match` 臂为块 `{ … }` 亦不支持表达式位置（E-PARSE-EXPR；记录，不作为缺口）。本轮覆盖值位置的 match 表达式在 4 O 级下的运行值。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r13_match_expr_opt_levels`；归档 `b13r12/` G3/G7–G11 + README）：
  - G3 `let s: String = match n { 0i64 => string_from("aa"), _ => string_from("bbbb") }`；f(0)*10+f(1) → **24**；
  - G7 `string_len(match n { 0i64 => string_from("aa"), _ => string_from("bbbb") })` → **2**；
  - G8 `let t: (i64, i64) = match n { 0i64 => (1i64, 2i64), _ => (3i64, 4i64) }`；`t.0*10+t.1` → **34**；
  - G9 `let s: S = match n { 0i64 => S(5i64, 6i64), _ => S(7i64, 8i64) }`；`s.a*10+s.b` → **56**；
  - G10 `match n { 0i64 => mk(0i64), _ => mk(2i64) }`（臂为 fn 调用；String）→ **4**；
  - G11 嵌套 `match a { 0i64 => match b { 0i64 => string_from("x"), _ => string_from("yy") }, _ => string_from("zzz") }` → **2**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- 结果：`miscompile_probes` 36→**37/37**；探针 `b13r12/`；矩阵 129 行不变；`summary.r91`；矩阵 MD 批 21 记录。

## 2. 验证（B13-R16；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **37/37**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1943→**1944**；evidence OK（129/1948/6/1942/1944；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R10 `a1219a36` 4/4 success**；**B13-R9 `5cb876a2` att2 in_progress**（att1 failure 为已知 P-18 偶发 `manc` audit u64；att1 保留；免费 rerun 一次 → att2；见 P-341）；B13-R12 `f40470cb`、B13-R13 `7c38edae`、B13-R14 `baaca54b`、B13-R15 `884cf2f1` in_progress；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R16 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r91`；探针 `p36-rust-diff-probes/b13r12/`；矩阵 MD 批 21 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R16**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；`if` 非表达式 / match 臂块不支持值位置仅为记录（E-PARSE-EXPR）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 16/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R16 哈希与 CI。
- **后续（B13-R17+）**：GL-11j 批 22（如 `match` 绑定/值 + `Vec`/`String` 操作 4 O 级或 `String`/`format` 运行值）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 B13-R9 att2/R12/R13/R14/R15/R16。
