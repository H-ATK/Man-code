# B10-R23（B10 第二十三轮；GAP-25/GL-11j 错编译检测体系化·批 8）——A55 允许形状归档 7 形状 × 4 O 级运行值 + batch7 拒绝侧增补；**D380 恢复后首轮**；B10 23/40——2026-12-27

> **状态（B10-R23，2026-12-27 20:0x）**：B10 第二十三轮；**用户 20:01“继续”→ D380 恢复（暂停令解除）**；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**A57/R14 verify PASS（task-133）**；用户选 C → **Gate-L 其他关键块**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 错编译检测体系化·批 8；A55 运行值；R63）
- **背景**：R22（A55 收窄）已有编译期/单点运行值；本轮把 A55 允许形状固化为**全 O 级运行值**探针，并把 b10r22 归档纳入 batch7（拒绝侧/允许侧）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b10_a55_disjoint_probes_batch8_across_opt_levels`）：以归档（b10r22/b10r9/b10r15）为输入，`-O0/-O2/-O3/-Os`：
  - A55a 移出 `sa.w` → **30**；A55b 读 `sa.w` → **30**；A55c 写 `sa.w` 时读 `sa.arr` → **10**（9+1）；A15_6 → **30**；A15_7 → **30**；B2 → **16**；B6 → **16**；**全部相符、stderr 空**。
- **batch7 增补**：拒绝侧 +4（b10r22 A55d/A55e、b10r15 B3/B5 → exit 1 + `error[E-BORROW-CONFLICT]`）；允许侧 +3（b10r22 A55a/b/c → `--check` exit 0）→ 拒绝侧 **31**、允许侧 **15**。
- **结果**：`miscompile_probes` 15→**16/16**。

## 2. 验证（B10-R23 构建；binary sha `06FA7FE956B3A8E9` 不变）
- `cargo test -p lanc --test miscompile_probes` → **16/16 passed**。
- `clippy --all-targets -- -D warnings` 0；R-12 11/11（sha `06FA7FE956B3A8E9`）；示例 19 正确；borrow 179 不变；总测试 1919→**1920**；evidence OK（129/1924/6/1918/1920；B2 179/checks 406）。
- **CI 回填（D380 恢复后查询）**：**R1–R19、R21 全部 completed/success（4/4）**（R17 `ecd2c9e7`、R18 `53b16cb4`、R19 `00e51043`、R21 `0b1b329e` 均 success）；R20 docs-only `[skip ci]`；**R22 `a011e36f` in_progress**；R23 本轮 push 触发（下轮回填）。

## 3. 矩阵/B10
- 矩阵行数不变（119）：`CLOSED 91 / FIXED 17 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；`summary.r63` 记录批 8；b10r22 README 加运行值/批次注记。
- 未变：A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED（B2/B6 允；B1/B3/B4/B5 拒）；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R23**：只增运行/归档回归探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B9 clean 36/40 不变**；**B10 23/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）→ 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 结论待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R24+）**：按 D364：GAP-03（A17 经函数改捕获值评估；B6/B13/B14 仅 Lead 授权排期）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约评估）→ GL-11j（错编译批 9 / 收尾）；GL-04a 续；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
