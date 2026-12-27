# B13-R33（B13 第三十三轮；GAP-25/GL-11j 批 37）——控制流 4 O 级：函数调用作条件、早返回分级、while 内嵌套 if、for 内早返回、while+continue、布尔取反：6 形状 × 4 O 级（1/65/16/8/12/1）；B13 33/40——2026-12-27

> **状态（B13-R33，2026-12-27 23:5x）**：B13 第三十三轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 37：控制流 4 O 级；R108）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r29_control_flow_opt_levels`；归档 `b13r28/` E1–E6 + README）：
  - E1 `if inc(1)==2 && inc(3)==4 { return 1 }`（inc=x+1）→ **1**；
  - E2 grade(50)=1、grade(70)=2、grade(90)=3（早返回链）；1+20+300 → **65**；
  - E3 while 内偶/奇 + 内层 if；acc：1,2,1,2,10 → **16**；
  - E4 `for i in 0..10 { if i as i64 == n { return i as i64*2 } }; return 0-1`；find(4) → **8**；
  - E5 `while i<6 { i+=1; if i%2==1 { continue }; acc+=i }` → **12**；
  - E6 `if (a<b) && !(a==b)`（a=3,b=7）→ **1**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- **记录（v1 边界）**：**if/else-if/else 各分支均 `return` 仍 E-MISSING-RETURN**（需尾部 `return`）；`if` 不是表达式（早前已记）；`for i in 0..10` 循环变量为 **i32**（与 i64 比较需 `i as i64`，早前已记）；`!(a==b)` 可用。
- 结果：`miscompile_probes` 52→**53/53**；探针 `b13r28/`；矩阵 129 行不变；`summary.r108`；矩阵 MD 批 37 记录。

## 2. 验证（B13-R33；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **53/53**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1959→**1960**；evidence OK（129/1964/6/1958/1960；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R29 `90ec61fb` 4/4 success**；**B13-R30 `39e05846`、B13-R31 `de021a99`、B13-R32 `ddf89416` in_progress**；B13-R28 `8ccec292` 4/4；B13-R27 `cfd1cb62` 4/4；B13-R26 `611a4daf` 4/4；B13-R25 `a5b76d5a`/R24 `3eaf3014`/R23 `10251c33` 4/4；B13-R22/R21/R19/R18/R16/R17/R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R33 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4；**Lead `1a2504f2` 4/4 success（本轮已确认；R29 报告的 in_progress 状态到此更新）**；`193cbc77` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r108`；探针 `p36-rust-diff-probes/b13r28/`；矩阵 MD 批 37 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R33**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 33/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R33 哈希与 CI。
- **后续（B13-R34+）**：GL-11j 批 38（如 `while` + `Vec<&str>` 排序/查找组合、`match` 结果再入循环、`drop`+move 循环 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R30–R33。
