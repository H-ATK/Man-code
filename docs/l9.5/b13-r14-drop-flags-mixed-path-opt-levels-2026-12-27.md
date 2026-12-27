# B13-R14（B13 第十四轮；GAP-25/GL-11j 批 19）——drop-flag 混合路径（条件 drop+else 重赋值 / 未初始化声明 / 仅条件 drop / 条件整根 move / 循环 drop+重赋值 / for·while 覆盖旧值）：7 形状 × 4 O 级运行值 0；B13 14/40——2026-12-27

> **状态（B13-R14，2026-12-27 23:5x）**：B13 第十四轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 19：drop-flag 混合路径 4 O 级；R89）
- **背景**：B2-R4/R19 混合路径（运行时 drop 标志 `<drop-flag:#根:名>`）已有 init_flow 测试（默认 `--run` 一次）；本轮把 running-level 形状锁定到 **4 O 级**（防 drop-flag 代码生成在优化级出错 → 双 free/漏析构/崩）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r11_drop_flags_mixed_path_opt_levels`；归档 `b13r10/` F1–F7 + README）：
  - F1 `if c { drop(s) } else { s = string_from("bb") }`（f(true)+f(false)）→ **0**；
  - F2 `let mut s: String` 未初始化 + then 初始化+drop / else 初始化 → 0；
  - F3 仅 `if c { drop(s) }`（false 路径作用域末 flag 守卫补析构）→ 0；
  - F4 `if c { let t: String = s; if string_len(t) != 2 { return 1 } }`（条件整根 move；else 保留 s）→ 0；
  - F5 `while i<3 { drop(s); s = string_from("bb"); i+=1 }` 后 `len(s)==2` → 0；
  - F6 `let mut s = string_from("zz")`；`for i in 0..3 { if i == 1 { s="aaa" } else { s="aa" } }`；`len(s)==2` → 0（循环覆盖旧值先按 flag 析构）；
  - F7 `let mut s = string_from("zz")`；`while i<4 { if i == 2 { s="aaa" } else { s="bb" }; i+=1 }`；`len(s)==2` → 0；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0、stderr 空**。
- 结果：`miscompile_probes` 34→**35/35**；探针 `b13r10/`；矩阵 129 行不变；`summary.r89`；矩阵 MD 批 19 记录。

## 2. 验证（B13-R14；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **35/35**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1941→**1942**；evidence OK（129/1946/6/1940/1942；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R8 `ff669477` 4/4 success**；**B13-R9 `5cb876a2`、B13-R10 `a1219a36`、B13-R12 `f40470cb`、B13-R13 `7c38edae` in_progress**；B13-R6 `aea72f2a` 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs-only skip；B13-R14 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r89`；探针 `p36-rust-diff-probes/b13r10/`；矩阵 MD 批 19 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R14**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽；drop-flag 正确性无法仅靠 exit code 观察内存泄漏，仅覆盖「不双 free/不崩/值正确」）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 14/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R14 哈希与 CI。
- **后续（B13-R15+）**：GL-11j 批 20（如 `match` 臂 drop/移动值 4 O 级或 `Box` drop 路径）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；3 spikes；待排期）→ GL-11j；全量门锁窗口；CI 回填 B13-R9/R10/R12/R13/R14。
