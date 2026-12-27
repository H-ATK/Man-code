# B13-R31（B13 第三十一轮；GAP-25/GL-11j 批 35）——while+match enum、嵌套 match、字面量 match、str 条件链、format 浮点/bool/int、match on `str==`：6 形状 × 4 O 级（28/10/165/1/10/1）；B13 31/40——2026-12-27

> **状态（B13-R31，2026-12-27 23:5x）**：B13 第三十一轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 35：match/enum/format 4 O 级；R106）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r27_match_enum_format_opt_levels`；归档 `b13r26/` Z1–Z6 + README）：
  - Z1 `while i<4 { let e: E = match i%2 { 0 => E::A(i), _ => E::B(i) }; acc += match e { E::A(x)=>x*2, E::B(x)=>x+10 }; i+=1 }` → **28**；
  - Z2 嵌套 match（外层 `match E::A(1)`，arm 内 `match x==1 { true=>10, _=>20 }`）→ **10**；
  - Z3 字面量 match `match n { 1=>11, 2=>22, 3=>33, _=>99 }`；f(1)+f(2)+f(3)+f(7) → **165**；
  - Z4 `if a=="x" && b=="y"` 真（`||` 分支）→ **1**；
  - Z5 `format("@{x} @{b} @{n}")`（x=1.5, b=true, n=7）== `"1.5 true 7"`；len → **10**；
  - Z6 `match s == "yes" { true=>1, _=>2 }` → **1**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- **记录（非缺口；v1 边界）**：`print` 参数必须是带 `@` 的格式字面量（`print("MISMATCH")` → E-FORMAT-MISUSE）；`@{String}` → E-FORMAT-TYPE（B13-R18 已记）；`@{1.5}` 字面量浮点 → E-FORMAT-TYPE，**浮点/bool/int 变量**可（`format("@{x} @{b} @{n}")` → `"1.5 true 7"`）。
- 结果：`miscompile_probes` 50→**51/51**；探针 `b13r26/`；矩阵 129 行不变；`summary.r106`；矩阵 MD 批 35 记录。

## 2. 验证（B13-R31；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **51/51**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1957→**1958**；evidence OK（129/1962/6/1956/1958；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R26 `611a4daf` 4/4 success**；**B13-R27 `cfd1cb62`、B13-R28 `8ccec292`、B13-R29 `90ec61fb`、B13-R30 `39e05846` in_progress**；B13-R25 `a5b76d5a` 4/4；B13-R24 `3eaf3014` 4/4；B13-R23 `10251c33` 4/4；B13-R22/R21/R19/R18/R16/R17/R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R31 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4；Lead `1a2504f2` 仍 in_progress；`193cbc77` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r106`；探针 `p36-rust-diff-probes/b13r26/`；矩阵 MD 批 35 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R31**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 31/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R31 哈希与 CI。
- **后续（B13-R32+）**：GL-11j 批 36（如 `while`+`Vec` 排序/查找组合、`if`/`while` 条件中的 `match`？、`drop`/移动 + 循环 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R27–R31。
