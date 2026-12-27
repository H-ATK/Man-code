# B11-R6（B11 第六轮；GAP-25/GL-11j 错编译检测体系化·批 13）——嵌套 Box 解引用 drop（`drop(*b)`/`drop(**b)` on `Box<Box<Q>>`）与 Box 元组字段 drop：6 形状 × 4 O 级 + MIR free 验证；**本轮后暂停（用户指令）**；B11 6/40——2026-12-27

> **状态（B11-R6，2026-12-27 22:1x）**：B11 第六轮（新批 40 轮）；**用户 22:1x 指令“本轮结束后先暂停”：R6 为暂停前最后一轮；不开始 R7+；恢复仅等用户指令**；**B11 非 B10/B9**；**B10 停在 28/40（保留、不续 R29+、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 13；嵌套 Box drop；R74）
- **背景**：R72（A64）把 `drop(*Box)` 归约到 Box 本身；本轮验证其在**嵌套 Box**（`Box<Box<Q>>`）与 **Box 元组字段**（`Box<(String,i64)>`）上的泛化（6 形状 × 4 O 级运行值 + MIR free/无重复析构）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b11_r6_nested_box_drop`；归档 `b11r6/`）：
  - P1 `let b: Box<Box<Q>>; drop(*b)` → **1**（丢外层+内层 Box+Q）；
  - P2 `drop(**b)` → **7**（丢内层 Box+Q；外层 free）；N1 同 P2 → 7；
  - P3 `let p: P{b: Box<Box<Q>>,k}; drop(*p.b); p.k` → **2**；P4 `drop(**p.b); p.k + 1` → **3**；
  - P6 `let b: Box<(String, i64)>; drop(b.0); b.1` → **5**；
  - P5 `drop(**b); b.n` → **E-USE-AFTER-MOVE**（Rust E0382 同）。
- **MIR 验证（无泄漏/无重复析构）**：P2 `drop(_1.*)`（内层 Box drop glue：析构 Q + free 内层）+ `free(copy _1)`（free 外层）；P1 `drop(_1)`（外层 Box glue 递归 free/析构）；P3 `drop(_1.b)`；P4 `drop(_1.b.*)` + `free(copy _1.b)`。
- **词法边界（记录）**：`p.b.*.s` 字段语法不合法（E-PARSE-TOKEN；Man 字段须字段名）；`*p.b` / `**p.b` 可。

## 2. 验证（B11-R6；binary sha `F06F183293A64A27` 不变——本轮无编译器改动）
- `miscompile_probes` 23→**24/24**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 **11/11**（sha `F06F183293A64A27`）；示例 19 正确；总测试 1930→**1931**；evidence OK（129/1935/6/1929/1931；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00`、B11-R1 `85f11386`、B11-R2 `be17b7d6`、B11-R3 `5b44e3d4` 4/4 success**；**B11-R4 `b580d0c9`、B11-R5 `7603e24f` in_progress**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B11-R6 本轮 push 触发（**暂停期间不跟查/不补推**）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B11
- 矩阵 **125 行不变**（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r74`；探针 `p36-rust-diff-probes/b11r6/`（N1/P1–P6 + README）。
- 未变：A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）+ 暂停
- **B11-R6**：只增嵌套 Box 4 O 级/MIR 验证（不改编译器语义）；**不写成“已验证/无错编译保证”**；**B10 停在 28/40**；**B11 6/40；非 B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B11 clean 待全量门+CI+verify（暂停期间不跑）。
- **⏸ 暂停（用户 22:1x“本轮结束后先暂停”）**：R6 为暂停前最后一轮；**不开始 R7+；不开新任务/新 CI/新 VM/新复审/新构建；恢复仅等用户指令**；R6 本轮单次 push 为收口动作（其触发的 CI 不再跟查/补推）。
- **恢复后（B11-R7+）**：GL-04a 剩余边界评估 → GAP-03 → GAP-07/GL-04d → GL-04c（评估）→ GL-11j；全量门锁窗口补跑；CI 回填 B11-R4/R5/R6；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
