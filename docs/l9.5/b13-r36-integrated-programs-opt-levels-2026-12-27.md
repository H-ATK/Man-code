# B13-R36（B13 第三十六轮；GAP-25/GL-11j 批 40）——综合程序 4 O 级：排序+二分+求和、`Vec<struct>` 乘积和、String replace+reverse、enum+match 循环、闭包平方 for、Box 结构体循环：6 形状 × 4 O 级（45/44/5/28/14/108）；B13 36/40——2026-12-27

> **状态（B13-R36，2026-12-27 23:5x）**：B13 第三十六轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 40：综合程序 4 O 级；R111）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r32_integrated_programs_opt_levels`；归档 `b13r31/` Z1–Z6 + README）：
  - Z1 [5,3,1,4,2] `vec_sort`；`vec_binary_search(v,4)`=3；索引循环求和 15；3*10+15 → **45**；
  - Z2 `Vec<P>` (1,2),(3,4),(5,6)；`for p in v`；∑p.a*p.b=2+12+30 → **44**；
  - Z3 `string_replace("a-b-c","-","+")` → "a+b+c"；`string_reverse` → "c+b+a"；len → **5**；
  - Z4 while i<4：match i%2 造 E；match E 累加 0+11+4+13 → **28**；
  - Z5 闭包 f(x)=x*x；`for i in 0..4`；0+1+4+9 → **14**；
  - Z6 `Box<P>` 循环改 a+=1,b+=2；累加 a*10+b：24+36+48 → **108**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- 结果：`miscompile_probes` 55→**56/56**；探针 `b13r31/`；矩阵 129 行不变；`summary.r111`；矩阵 MD 批 40 记录。

## 2. 验证（B13-R36；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **56/56**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1962→**1963**；evidence OK（129/1967/6/1961/1963；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R31 `de021a99`、B13-R32 `ddf89416`、B13-R33 `0ecdd89d`、B13-R34 `1ab156fb`、B13-R35 `62b64c5a` in_progress**（公开仓队列延迟）；B13-R30 `39e05846` 4/4（上轮）；B13-R29 `90ec61fb` 4/4；B13-R28 `8ccec292` 4/4；B13-R27 `cfd1cb62` 4/4；B13-R26 `611a4daf` 4/4；B13-R25 `a5b76d5a`/R24 `3eaf3014`/R23 `10251c33` 4/4；B13-R22/R21/R19/R18/R16/R17/R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R36 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4；Lead `1a2504f2` 4/4；`193cbc77` 4/4。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r111`；探针 `p36-rust-diff-probes/b13r31/`；矩阵 MD 批 40 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R36**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 36/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R36 哈希与 CI。
- **后续（B13-R37–R40，剩 4 轮）**：R37–R39 B13 收尾审计（R1–R36 汇总：probe/测试/CI/门/证据；CI 回填推进；锁窗口检查；残余与诚实边界；B13 终稿候选）；R40 B13 终稿/自停（不预设 clean；不预设 v57）。
