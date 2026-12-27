# B13-R21（B13 第二十一轮；GAP-25/GL-11j 批 25）——数值运算 4 O 级：算术优先级、div/mod、位运算/移位、casts（i32/u32→i64）、f64 算术、bool 逻辑：6 形状 × 4 O 级运行值（140/34/29/70/3/1）；B13 21/40——2026-12-27

> **状态（B13-R21，2026-12-27 23:5x）**：B13 第二十一轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 25：数值运算 4 O 级；R96）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r17_numeric_ops_opt_levels`；归档 `b13r16/` N1–N6 + README）：
  - N1 `7i64*6i64 + 100i64 - 2i64` → **140**；
  - N2 `100/7`=14、`100%7`=2；q + r*10 → **34**；
  - N3 `(1i64<<4i64)|3i64`=19；`(x&15i64)^2i64`=1；x + y*10 → **29**；
  - N4 `30i32 as i64` + `40u32 as i64` → **70**；
  - N5 `1.5*2.0 + 0.25`=3.25 → `as i64` → **3**；
  - N6 `(5<7)&&(7!=0)` 真、`(5>7)||(5==0)` 假 → **1**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**（exit code = 返回值低 8 位；值均 <256）。
- 结果：`miscompile_probes` 40→**41/41**；探针 `b13r16/`；矩阵 129 行不变；`summary.r96`；矩阵 MD 批 25 记录。

## 2. 验证（B13-R21；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **41/41**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1947→**1948**；evidence OK（129/1952/6/1946/1948；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R14 `baaca54b` 4/4 success**；**B13-R15 `884cf2f1` 4/4 success**；**B13-R16 `9eedeb26`、B13-R17 `168f1dce`、B13-R18 `174e8985`、B13-R19 `ad4cdc2f` in_progress**；B13-R10 `a1219a36` 4/4；B13-R12 `f40470cb` 4/4；B13-R13 `7c38edae` 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R21 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r96`；探针 `p36-rust-diff-probes/b13r16/`；矩阵 MD 批 25 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R21**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽；exit code 仅低 8 位）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 21/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R21 哈希与 CI。
- **后续（B13-R22+）**：GL-11j 批 26（如 `str`/切片比较与索引、字符串查找 4 O 级，或 `Option`/`Result` 值 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R16–R21。
