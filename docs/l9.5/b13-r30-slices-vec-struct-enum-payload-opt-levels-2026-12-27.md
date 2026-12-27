# B13-R30（B13 第三十轮；GAP-25/GL-11j 批 34）——`&[struct]` 切片、`vec_extend` struct 切片、`Vec<struct>` truncate+reverse、while+vec_get、`&mut Vec<i64>` 参数、enum 元组载荷 match：6 形状 × 4 O 级（4/56/34/10/3/91）；B13 30/40——2026-12-27

> **状态（B13-R30，2026-12-27 23:5x）**：B13 第三十轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 34：切片/Vec<struct>/enum 载荷 4 O 级；R105）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r26_slices_vec_struct_enum_payload_opt_levels`；归档 `b13r25/` Y1–Y6 + README）：
  - Y1 `let s: &[In] = &a[0..2]`；`fn sump(ps: &[In])`；`for p in ps { acc += p.x }` → **4**；
  - Y2 `vec_extend(a, &b)`（b: `[In; 2]`）→ len 3；a[2].x*10 + a[2].y → **56**；
  - Y3 `Vec<In>` `vec_truncate(v,2)` + `vec_reverse(v)`；v[0]=(3,4)；x*10+y → **34**；
  - Y4 `while i < vec_len(v) { let p: In = vec_get(v,i); acc += p.x + p.y; i += 1 }` → **10**；
  - Y5 `fn push2(v: &mut Vec<i64>) { vec_push(v, 2i64) }`；1+2 → **3**；
  - Y6 `enum E { N(i64), S(i64,i64), Z }`；`match e {...}`；40+300+7=347 → exit **91**（低 8 位）；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- 结果：`miscompile_probes` 49→**50/50**；探针 `b13r25/`；矩阵 129 行不变；`summary.r105`；矩阵 MD 批 34 记录。

## 2. 验证（B13-R30；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **50/50**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1956→**1957**；evidence OK（129/1961/6/1955/1957；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R25 `a5b76d5a` 4/4 success**；**B13-R26 `611a4daf`、B13-R27 `cfd1cb62`、B13-R28 `8ccec292`、B13-R29 `90ec61fb` in_progress**；B13-R24 `3eaf3014` 4/4；B13-R23 `10251c33` 4/4；B13-R22/R21/R19/R18/R16/R17/R14/R15 4/4；B13-R10/R12/R13 4/4；B13-R9 att2 success（att1=P-18 偶发；att1 保留）；B13-R8 4/4；B13-R6 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs skip；B13-R30 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实；`86c22712` 4/4。
- **更正（R105）**：B13-R29 报告误把 Lead `1a2504f2` 写成「4/4 success」——实为 **in_progress**（`193cbc77` 4/4 success 无误；`a6bc38b7` 为本地 HEAD，D405/task-164 验收）。以本轮查询为准；不预判其结论文本（见 Lead D405 文档）。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r105`；探针 `p36-rust-diff-probes/b13r25/`；矩阵 MD 批 34 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R30**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 30/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R30 哈希与 CI。
- **后续（B13-R31+）**：GL-11j 批 35（如 `match` 嵌套/守卫？、`for` + `match`、`Option` 风格 enum + String 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 R26–R30。
