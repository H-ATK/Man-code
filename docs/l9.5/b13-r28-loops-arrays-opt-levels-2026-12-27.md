# B13-R28（B13 第二十八轮；GAP-25/GL-11j 批 32）——循环/数组 4 O 级：for break/continue、for 遍历数组、嵌套数组索引、while 求和、数组逆序循环、loop break：6 形状 × 4 O 级（4 / 10 / 35 / 10 / 225 / 6）；B13 28/40——2026-12-27

> **状态（B13-R28，2026-12-27 23:5x）**：B13 第二十八轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 32：循环/数组 4 O 级；R103）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r24_loops_arrays_opt_levels`；归档 `b13r23/` W1–W6 + README）：
  - W1 `for i in 0..6 { if i == 4 { break }; if i == 2 { continue }; acc = acc + i as i64 }` → **4**（0+1+3）；
  - W2 `for x in a`（`[i64; 4]` = [1,2,3,4]）求和 → **10**；
  - W3 `let a: [[i64; 2]; 2] = [[1,2],[3,4]]`；`a[0][0] + a[1][0]*10 + a[1][1]` → **35**；
  - W4 `while i < 5 { acc = acc + i; i = i + 1 }` → **10**；
  - W5 逆序拼数 `a[3 - i]` = 4321 → exit **225**（低 8 位）；
  - W6 `loop { i = i + 1; if i > 3 { break }; acc = acc + i }` → **6**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- **记录（非本轮 batch；已知 v1 边界，不写成已支持）**：`Vec<String>` 的 `vec_get` / `for x in v` → **E-UNSUPPORTED**（「`Vec<String>` 的元素不是 Copy…`vec_get` 会复制 owned 元素（双 free）」）；`vec_truncate(v,2)` 可（len→2）。属既有 `Vec<own>` 保守边界（另记；不新开 IR/P0 族）。
- 结果：`miscompile_probes` 47→**48/48**；探针 `b13r23/`；矩阵 129 行不变；`summary.r103`；矩阵 MD 批 32 记录。

## 2. 验证（B13-R28；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **48/48**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1954→**1955**；evidence OK（129/1959/6/1953/1955；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R23 `10251c33`、B13-R24 `3eaf3014`、B13-R25 `a5b76d5a`、B13-R26 `611a4daf`、B13-R27 `cfd1cb62` in_progress**；B13-R22 `0b259a27` 4/4；B13-R21 `13248261` 4/4；B13-R19/R18/R16/R17/R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R28 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4；Lead 并行 `193cbc77` in_progress。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r103`；探针 `p36-rust-diff-probes/b13r23/`；矩阵 MD 批 32 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R28**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 28/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R28 哈希与 CI。
- **后续（B13-R29+）**：GL-11j 批 33（如 `Vec<&str>`/纯数据 Vec 迭代、`while` + drop/String 循环、`match` + 循环等）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R23–R28。
