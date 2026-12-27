# B10-R8（B10 第八轮；GAP-03 FP 收窄）——嵌套只读闭包深捕获路径（A14 修复）；B10 8/40——2026-12-27

> **状态（B10-R8，2026-12-27 20:0x）**：B10 第八轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R1–R3 FP、R4 A13 FP、R5 GAP-25、R6 GL-04a、R7 GAP-25 批 2、**R8 GAP-03（A14 嵌套闭包 FP 修复）**；**D363/D365 成本红线**：每轮**单次推送**（code+docs+state 合 1 commit）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A14（嵌套闭包捕获后移出/读不相交 `sa.w` 被误拒；R31–R47 保守 FP）
- **旧**：`f = || { let g = || sa.arr[0].inner.r.a; g() + 1 }`（嵌套闭包）——外层 env 由 lowering 复制整根 `sa`；`closure_capture_paths` 只看到 f 体把 cap 复制进 g 的 env（路径=[]）→ 捕获路径整根；`closure_capture_moves` 把该复制记为移出整根 → 捕获后移出/读**不相交** `sa.w` 被误拒（“已移动的字段/聚合 sa”/“已被闭包捕获”）；Rust 2021 不相交捕获允。
- **修（B10-R8；`crates/l-borrow/src/check.rs`）**：
  1. `closure_capture_paths_deep(body, fns, types, depth)`：递归识别体内内层闭包 env 构造，把内层捕获路径经外层 cap 前缀拼接（`_1.arr...` → `[arr]`）；跳过只喂内层 env 的 cap 复制；**写入捕获路径**也计入（FnMut 写 `sa.w...` → 外部移出/使用 `sa.w` 仍拒）。
  2. `closure_capture_moves_deep(...)`：把“喂内层 env 的复制”替换为内层真正移出（内层只读 → 不记 moved；内层移出 → 前缀拼接后记）。
  3. `closure_paths`（规则 ③）、`env_cap_paths`（R31 读后移）、`env_cap_moves`（B9-R35）三处改用 deep。
- **效果**：嵌套只读闭包 + 移出/读不相交 `sa.w` → 允；写捕获路径、移出捕获路径、FnMut 写 `sa.w`+移 `sa.w`、FnMut 写 `arr[0]`+读 `arr[1]`、直接闭包捕获后移出被捕获字段 → 仍拒。

## 2. 验证（B10-R8 构建；binary sha `F413AD210324015A`）
- **允（Rust 允；`--run` 运行值）**：N1 嵌套只读 + 移出 `sa.w` → 23；N2 调用后读 `sa.w` → 23；N3 调用前读 `sa.w` → 23；R2 嵌套 FnMut 写 `sa.arr[0]` + 移出 `sa.w` → 30；R4 → 23；Q4 闭包未用（NLL）+移 `sa.w`+读 `sa.arr[1]` → 11。
- **拒（Rust 拒）**：Q1 嵌套闭包存活期写捕获路径 `sa.arr[0]`（E0503/E0506）；Q2 移出捕获 `sa.arr[1]`（E0505）；Q3 直接闭包捕获后移出 `sa.w`（R32 回归保持）；R1 嵌套 FnMut 写 `sa.w`+外部移出 `sa.w`（E0505）；R3 FnMut 写 `sa.arr[0]`+外部读 `sa.arr[1]`（E0503）。
- **Rust 对照**（rustc 1.100.1）：R1 E0505；R2 允；R3 E0503；R4 允 → Man 对齐（R2/R4 允、R1/R3 拒）。
- **测试/计数**：新 `borrow_soundness::nested_readonly_closure_capture_b10r8`（**5 允+5 拒**）；`borrow_soundness` 172→**173**；总测试 1907→**1908**；R-12 **11/11**（sha `F413AD210324015A`）；示例 19 正确；`borrow_soundness`/`closure_owned_capture`/`drop_frontend`/`field_moves`/`init_flow`/`real_bench`/`miscompile_probes` 10/10 无失败；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1912/6/1906/1908）+ `-CheckOnly` OK（B2 173/checks 406）。
- **CI 回填**：B10-R6 `633fb3c8` run `52094542777` **4/4 success**；B10-R7 `53ca27c6` run `52095012418`（本轮前 in_progress→下轮/回填）；B10-R1/R3/R4/R5 4/4；R2 hash-fix windows audit flake 如实；R8 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 115 行：`CLOSED 86 / FP 5 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 14`；**A14=FIXED B10-R8**；**A54=CLOSED B10-R8**；探针 `p36-rust-diff-probes/b10r8/`（N1–N3/Q1–Q4/R1–R4 + README）。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A53 drop(field) CLOSED B10-R6；A15（实测已允，待复核）/A17/A18/B6/B7/B13/B14 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R8**：A14 FP 修复（非 FN/P0 族；不新开 IR）；Index 处路径截断（前缀重叠，R3 由前缀判拒，Rust 亦拒）；闭包含调用/间接且路径不可见时整根保守；**B9 clean 36/40 不变**；**B10 8/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365**：本轮 1 次推送；下轮回填本轮哈希与 CI。
- **后续（B10-R9+）**：按 D364：GAP-03（A15 矩阵状态复核/其余 FP；E5/E6 为 GAP 非 FP）→ GAP-07/GL-04d（ENV/GL-08 边界如实；语言层可行项评估）→ GL-04c（首个受限增量：评估 `Once`/`SpinLock` 类型层或 23 章静态契约，多 crate 设计）→ GL-11j；GL-04a 续（临时字段/经 Box 字段保守项）；每轮单次推送+CI。
