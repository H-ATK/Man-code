# B13-R17（B13 第十七轮；GAP-25/GL-11j 批 22）——Vec/String 变更操作 4 O 级：push/get/set/len、insert/remove、truncate/pop、string_push_str、string_insert/truncate、string_pop/remove：6 形状 × 4 O 级运行值（50/33/12/5/3/2）；B13 17/40——2026-12-27

> **状态（B13-R17，2026-12-27 23:5x）**：B13 第十七轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 22：Vec/String 变更操作 4 O 级；R92）
- **背景**：Vec/String 变更是标准库手写码生成的高频路径（push/get/set/insert/remove/truncate/pop 等），本轮把值语义锁定到 4 O 级（防优化级错编译）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r14_vec_string_ops_opt_levels`；归档 `b13r13/` H1–H6 + README）：
  - H1 `vec_push`×3 + `vec_set(v,1,20)` + `vec_get(v,1)` + `vec_len` → 20 + 3×10 = **50**；
  - H2 [1,3] → `vec_insert(v,1,2)` → `vec_remove(v,0)`=1；get(0)=2、get(1)=3 → 1+2+3×10 = **33**；
  - H3 [1,2,3,4] → `vec_truncate(v,2)` → `vec_pop(v)`=2；len=1 → 2+10 = **12**；
  - H4 `string_from("ab")` + `string_push_str(s,"cde")` → len **5**；
  - H5 `string_insert(s,1,'x')` len==4；`string_truncate(s,3)` → len **3**；
  - H6 `string_pop(s)`='d'、`string_remove(s,0)`='a'（char 断言）→ len **2**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- **记录（非缺口）**：`string_reverse` 参数需 `&str`（String 实参 → E-TYPE-MISMATCH）；丢弃有返回值调用 → E-UNUSED-RESULT（H6 绑定并使用 char）。
- 结果：`miscompile_probes` 37→**38/38**；探针 `b13r13/`；矩阵 129 行不变；`summary.r92`；矩阵 MD 批 22 记录。

## 2. 验证（B13-R17；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **38/38**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1944→**1945**；evidence OK（129/1949/6/1943/1945；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R12 `f40470cb` 4/4 success**；**B13-R9 `5cb876a2` att2 in_progress**（att1 failure = linux-full manc audit u64 已知 P-18 偶发；att1 保留）；B13-R13 `7c38edae`、B13-R14 `baaca54b`、B13-R15 `884cf2f1`、B13-R16 `9eedeb26` in_progress；B13-R10 4/4；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R17 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r92`；探针 `p36-rust-diff-probes/b13r13/`；矩阵 MD 批 22 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R17**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 17/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R17 哈希与 CI。
- **后续（B13-R18+）**：GL-11j 批 23（如 `Vec`/`String` 分配/克隆/format 运行值，或 `for` 迭代 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 B13-R9 att2/R13/R14/R15/R16/R17。
