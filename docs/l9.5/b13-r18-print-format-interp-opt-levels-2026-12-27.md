# B13-R18（B13 第十八轮；GAP-25/GL-11j 批 23）——`print` / `format` 插值 4 O 级：int/bool/&str 插值输出、format 结果 string_eq+len、负数/表达式、format len：4 形状 × 4 O 级；B13 18/40；**并回填 B13-R9 att2 success（P-18 偶发确认；att1 保留）、B13-R13 4/4 success**——2026-12-27

> **状态（B13-R18，2026-12-27 23:5x）**：B13 第十八轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 23：print/format 插值 4 O 级；R93）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r15_print_format_interp_opt_levels`；归档 `b13r14/` I1–I4 + README；I1/I3 直接捕获 stdout，I2/I4 以 format 校验 + `string_len` 作 exit 值）：
  - I1 `print("@{n} @{t} @{s}")`（n=42, t=true, s="hi"）→ stdout `42 true hi`、exit 0；
  - I2 `format("@{n}/@{t}/@{s}")` == `"7/false/xy"`（`string_eq_str`）→ `string_len` = **10**；
  - I3 `a = 0-5; b = 2+3; print("@{a} @{b}")` → stdout `-5 5`、exit 0；
  - I4 `format("v=@{n}!")` == `"v=12345!"` → `string_len` = **8**；
  - **4 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 16 运行、stdout/exit 全部正确、stderr 空**。
- **记录（非缺口）**：`@{...}` 仅支持 整数 / 浮点 / `str` / `&str` / `bool`——`@{String}` → E-FORMAT-TYPE（I5 探针；不归档）；字符串字面量类型为 `&str`——`let s: str = "hi"` → E-TYPE-MISMATCH（用 `let s = "hi"`）。
- 结果：`miscompile_probes` 38→**39/39**；探针 `b13r14/`；矩阵 129 行不变；`summary.r93`；矩阵 MD 批 23 记录。

## 2. 验证（B13-R18；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **39/39**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1945→**1946**；evidence OK（129/1950/6/1944/1946；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R9 `5cb876a2` att2 success**（att1 failure 为 linux-full manc audit u64 已知 P-18 偶发；att1 保留；免费 rerun 一次 → att2 4/4 → **P-18 偶发确认**；不改 manc）；**B13-R13 `7c38edae` 4/4 success**；B13-R12 `f40470cb` 4/4；B13-R10 `a1219a36` 4/4；**B13-R14 `baaca54b`、B13-R15 `884cf2f1`、B13-R16 `9eedeb26`、B13-R17 `168f1dce` in_progress**；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R18 本轮 push 触发（下轮回填）；`241cd7dd`/att1 failures 如实保留；`86c22712` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r93`；探针 `p36-rust-diff-probes/b13r14/`；矩阵 MD 批 23 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R18**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 4 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 18/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R18 哈希与 CI。
- **后续（B13-R19+）**：GL-11j 批 24（如 `for` 迭代/聚合 drop、`Option`/数组/切片操作 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R14/R15/R16/R17/R18。
