# B13-R32（B13 第三十二轮；GAP-25/GL-11j 批 36）——`let` 元组解构 4 O 级：直接解构、函数返回元组、嵌套解构、if 分支赋元组、通配解构、while 内解构：6 形状 × 4 O 级（56/34/123/12/7/13）；B13 32/40——2026-12-27

> **状态（B13-R32，2026-12-27 23:5x）**：B13 第三十二轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 36：`let` 元组解构 4 O 级；R107）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r28_tuple_destructure_opt_levels`；归档 `b13r27/` D1–D6 + README）：
  - D1 `let (x, y): (i64,i64) = (5,6)`；x*10+y → **56**；
  - D2 `fn pair() (i64,i64)`；`let (a,b) = pair()`；a*10+b → **34**；
  - D3 `let ((a,b),c): ((i64,i64),i64) = ((1,2),3)`；a*100+b*10+c → **123**；
  - D4 `if c { t=(1,2) } else { t=(3,4) }`；解构 t；x*10+y → **12**；
  - D5 `let (a, _): (i64,i64) = (7,8)`；return a → **7**；
  - D6 `while i<2 { let (a,b)=(i,i+1); acc += a*10+b; i+=1 }` → **13**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- **记录（v1 语法边界；E-PARSE-*；不写成已支持）**：
  - **match 不支持元组/结构体模式**：`match t { (a,b) => ... }` → E-PARSE-TOKEN「需要模式，却看到 `(`」；`P { a, b } =>` → E-PARSE-TOKEN「需要 `=>` 却看到 `{`」；嵌套 `((a,b),c)` 同；
  - **match 块 arm 语句位** `match n { 1 => { acc = acc + 1 }, _ => {...} }` → E-PARSE-EXPR「需要表达式却看到 `{`」；
  - **结构体解构 let** `let P { a, b } = p` → E-PARSE-EXPR；**match 字符串字面量模式** `match s { "aa" => ..., _ => ... }` → E-PARSE-TOKEN；
  - 另：`let (a,b) = vec_get(v,1)`（`Vec<(i64,i64)>`）可（BB10 探针，34，未归档）。
- 结果：`miscompile_probes` 51→**52/52**；探针 `b13r27/`；矩阵 129 行不变；`summary.r107`；矩阵 MD 批 36 记录。

## 2. 验证（B13-R32；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **52/52**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1958→**1959**；evidence OK（129/1963/6/1957/1959；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R27 `cfd1cb62` in_progress**（Windows job 15:32Z 起跑、其余 3 job success；队列延迟）；**B13-R28 `8ccec292`、B13-R29 `90ec61fb`、B13-R30 `39e05846`、B13-R31 `de021a99` in_progress**；B13-R26 `611a4daf` 4/4（上轮）；B13-R25 `a5b76d5a` 4/4；B13-R24 `3eaf3014` 4/4；B13-R23 `10251c33` 4/4；B13-R22/R21/R19/R18/R16/R17/R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R32 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4；Lead `1a2504f2` 仍 in_progress；`193cbc77` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r107`；探针 `p36-rust-diff-probes/b13r27/`；矩阵 MD 批 36 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R32**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 32/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R32 哈希与 CI。
- **后续（B13-R33+）**：GL-11j 批 37（如 `break` 带值？不支持；`while`+`Vec`+String 组合、`match` on `str==`/bool 组合 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R27–R32。
