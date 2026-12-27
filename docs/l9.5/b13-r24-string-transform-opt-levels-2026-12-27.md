# B13-R24（B13 第二十四轮；GAP-25/GL-11j 批 28）——String 变换 4 O 级：`string_replace`（&String/字面量/重叠/空 from）、`string_reverse`、`string_eq`：6 形状 × 4 O 级（5 / 6 / 5 / 2 / 1 / 3）；B13 24/40——2026-12-27

> **状态（B13-R24，2026-12-27 23:5x）**：B13 第二十四轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 28：String 变换 4 O 级；R99）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r20_string_transform_opt_levels`；归档 `b13r19/` R1–R6 + README）：
  - R1 `string_replace(&s, "-", "+")`（s="a-b-c"）== `"a+b+c"` → len **5**；
  - R2 `string_replace("banana", "na", "NA")` == `"baNANA"` → len **6**；
  - R3 `string_reverse("abcde")` == `"edcba"` → len **5**；
  - R4 `string_replace("aaaa", "aa", "X")` == `"XX"` → len **2**；
  - R5 `string_eq(string_from("xy"), string_from("xy"))` 真 → return **1**；
  - R6 `string_replace(&s, "", "Z")` == `"abc"`（空 from 原样拷贝）→ len **3**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- **记录（非缺口）**：`string_reverse` 参数需 `&str`（返回 String：`string_reverse("abcde")` → `"edcba"`；与 B13-R17 记录“String 实参 E-TYPE-MISMATCH”一致）；`string_replace` 接受 `&String` 或 `&str` 字面量；`str_eq(&String, "lit")` 可用。
- 结果：`miscompile_probes` 43→**44/44**；探针 `b13r19/`；矩阵 129 行不变；`summary.r99`；矩阵 MD 批 28 记录。

## 2. 验证（B13-R24；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **44/44**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1950→**1951**；evidence OK（129/1955/6/1949/1951；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R19 `ad4cdc2f` 4/4 success**；**B13-R21 `13248261`、B13-R22 `0b259a27`、B13-R23 `10251c33` in_progress**；B13-R18 `174e8985` 4/4；B13-R16/R17 4/4；B13-R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R24 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4；Lead 并行 `193cbc77` in_progress。
- **Lead 并行（上轮已记录）**：task-159 verify B13 R9–R20（`26b895d8`；28/28）；D400/task-156 验收（`e89c100a`；A59 R24→R25；A67 6/6；A68 7/7）。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r99`；探针 `p36-rust-diff-probes/b13r19/`；矩阵 MD 批 28 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R24**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 24/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R24 哈希与 CI。
- **后续（B13-R25+）**：GL-11j 批 29（如 `while` + 聚合/闭包、`format`+replace 组合、`Vec` 排序 `&str` 比较 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R21/R22/R23/R24。
