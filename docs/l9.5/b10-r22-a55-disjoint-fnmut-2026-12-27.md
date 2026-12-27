# B10-R22（B10 第二十二轮；A55 收窄；IR-83 同族）——FnMut 闭包存活期外部访问不相交字段 → 允（对齐 Rust 2021 不相交捕获）；B10 22/40；**用户暂停令（D379）：R22 后暂停，不开始 R23+**——2026-12-27

> **状态（B10-R22，2026-12-27 19:5x）**：B10 第二十二轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**用户 19:51 暂停令（D379 / `status/PAUSE.md`）：所有 AI 本轮结束后暂停；R22 跑完后停，不开始 R23+；恢复仅等用户指令**；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**A57/R14 verify PASS（task-133：行为 FIXED、非通用安全）**；用户选 C → **Gate-L 其他关键块**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A55（FnMut 闭包存活期外部访问不相交字段：保守拒 → 允；对齐 Rust 2021 不相交捕获；IR-83 同族）
- **旧**：`let mut f = || { sa.arr[0].inner.r.a = 9; ... }; let w = sa.w; f()`、外部读 `sa.w…`、外部写 `sa.w…`（闭包只写 `sa.arr…`）→ 拒（A55；R49 起保守；Rust 2021 不相交捕获 **允**）。根因：FnMut 写 env 时 env 捕获源为临时 `&mut sa`；① closure_capture_paths 未记录写路径（`cap_local` 子字段写被跳过）；② 捕获窗口 cap_paths 以 temp 为键、映射后 q=sa 取不到 → 退化为整根；③ env 捕获的 `&mut sa` 临时引用经传递得到整根 `&mut sa` 事实，阻断 `sa.w` 的移出/读/写。
- **修（B10-R22；`crates/l-borrow/src/check.rs`）**：
  1. `closure_capture_paths` / `closure_capture_paths_deep`：记录 FnMut 对 cap 子字段的**写路径**（`_1.*.arr[0]… = 9` 跳过 Deref 取字段前缀，Index 处截断）；
  2. 捕获窗口：`cap_paths` 接受「`ref_root` 指向具名聚合 q 的临时 `&mut` 条目」（R14 映射的同一规则）；
  3. 事实：跳过「闭包 env 捕获的 `&mut` 聚合临时引用」的整根 `&mut sa` 事实（`env_capture_temps`）——捕获窗口由路径规则、根访问（p1..p6）由根规则覆盖。
- **效果**：A55a 移出 `sa.w`→**30**；A55b 读 `sa.w`→**30**；A55c 写 `sa.w` 时外部读 `sa.arr`→**30**；A15_6/A15_7/B2/B6 归档由拒→允（30/30/16/16）；**同路径仍拒**：A55d 读同路径（Rust E0503）、A55e 写同路径（E0506）；A18d/A18h（写根/借 `&mut p5`）、B1/B3/B4/B5（根访问）仍拒。

## 2. 验证（B10-R22 构建；binary sha `06FA7FE956B3A8E9`）
- **Rust 对照（1.100.1，edition 2021）**：A55a/b/c、A15_6/A15_7、B2、B6 均 **OK**；A55d **E0503**；A55e **E0506** → Man 对齐。
- **运行值（4 O 级）**：A15_6=30、A15_7=30、B2=16、B6=16 全部相符、stderr 空。
- **测试/计数**：新 `borrow_soundness::fmut_disjoint_capture_a55_b10r22`（3 允+2 拒）；`fmut_env_write_b10r9` +4 允（A55 收窄）；`b10_probe_archive_reject_side_batch7` 更新（拒绝侧 27 + 允许侧 12）；`borrow_soundness` 178→**179**；总测试 1918→**1919**；R-12 **11/11**（sha `06FA7FE956B3A8E9`）；示例 19 正确；`closure_owned_capture`/`drop_frontend`/`field_moves`/`init_flow`/`real_bench`/`enum_drop`/`miscompile_probes`（15/15）/`checks` 无失败；`clippy --all-targets -- -D warnings` 0；`evidence -Update` OK（129/1923/6/1917/1919；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：R1–R13 4/4；R15 `f6c58dfa`、R16 `eedf3010` 4/4 success；R17 `ecd2c9e7`、R18 `53b16cb4`、R19 `00e51043`、R21 `0b1b329e` in_progress；R20 docs-only `[skip ci]`；R22 本轮 push 触发（**暂停令下不再跟查/补推**；下轮/恢复时回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 119 行：`CLOSED 91 / FIXED 17 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A55=FIXED B10-R22（R62；对齐 Rust 2021 不相交捕获）**；**A58 更新**（B2/B6 现允；B1/B3/B4/B5 仍拒）；探针 `p36-rust-diff-probes/b10r22/`（A55a–e + README）；b10r9/b10r15 README 注记。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A17 FIXED B10-R11+R15；A57 FIXED B10-R14（verify PASS task-133）；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A18 CLOSED B10-R12；A53 drop(field) CLOSED B10-R6；A58 CLOSED B10-R15；R-03 resolved B10-R13；**FP 2（B6/B13）+FP-STRUCT 1（B14）**；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R22**：A55 收窄（IR-83 同族；非新 IR/P0 族）；同路径/根访问仍拒；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B9 clean 36/40 不变**；**B10 22/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **暂停令（D379 / `status/PAUSE.md`，用户 19:51）**：R22 为本轮最后工作；**不开始 R23+、不开新任务/新 CI/新 VM/新复审/新构建**；恢复仅等用户指令；R22 的本轮单次 push 为收口动作（其触发的 CI 不再跟查/补推）。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）→ 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 结论待全量门+CI+verify（暂停期间不跑）。
- **待恢复后（R23+，按 D364）**：GAP-03（A17 经函数改捕获值评估；B6/B13/B14 仅 Lead 授权排期）→ GAP-07/GL-04d → GL-04c → GL-11j；全量门锁空闲窗口补跑；CI 回填 R17–R19/R21/R22；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
