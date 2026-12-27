# B13-R22（B13 第二十二轮；GAP-25/GL-11j 批 26）——`&str` 比较/切片/format 4 O 级：字面量比较、`s[1..4]` 打印、`==`、切片 format、变量范围切片、切片比较：6 形状 × 4 O 级（5 / `ell` / 1 / 4 / 2 / 1）；B13 22/40——2026-12-27

> **状态（B13-R22，2026-12-27 23:5x）**：B13 第二十二轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 26：`&str` 比较/切片/format 4 O 级；R97）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r18_str_slice_opt_levels`；归档 `b13r17/` P1–P6 + README；P2 直接捕获 stdout，其余 exit 值）：
  - P1 `let s = "hello"; if s == "hello" { return 5i64 }` → **5**；
  - P2 `let t = "hello"[1..4]; print("@{t}")` → stdout `ell`、exit **0**；
  - P3 `"abc" == "abc"` → return **1**；
  - P4 `let t = s[1..4]; format("@{t}!") == "ell!"`；`string_len(f)` → **4**；
  - P5 `i = 1usize; j = 3usize; let t = s[i..j]; t == "bc"` → return **2**；
  - P6 `s[1..4] == "ell"` → return **1**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、stdout/exit 全部正确、stderr 空**。
- **记录（非缺口）**：`string_len` 参数需要 `String`（`&str` 实参 → E-TYPE-MISMATCH）；`&str` 用 `==` / `s[..]` / `@{t}` / `format` 均可用。
- 结果：`miscompile_probes` 41→**42/42**；探针 `b13r17/`；矩阵 129 行不变；`summary.r97`；矩阵 MD 批 26 记录。

## 2. 验证（B13-R22；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **42/42**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1948→**1949**；evidence OK（129/1953/6/1947/1949；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R16 `9eedeb26` 4/4 success**；**B13-R17 `168f1dce` 4/4 success**；**B13-R18 `174e8985`、B13-R19 `ad4cdc2f`、B13-R21 `13248261` in_progress**；B13-R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R22 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r97`；探针 `p36-rust-diff-probes/b13r17/`；矩阵 MD 批 26 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R22**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 22/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R22 哈希与 CI。
- **后续（B13-R23+）**：GL-11j 批 27（如 `Option`/`Result` 风格枚举值、`while`+String 循环、`vec_sort`/`vec_contains` 等 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R18/R19/R21/R22。
