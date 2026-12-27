# B10-R21（B10 第二十一轮；GAP-25/GL-11j 错编译检测体系化·批 7）——B10 探针归档「拒绝侧」CLI 回归（31 例 exit 1 + E-BORROW-CONFLICT；8 例允许侧）+ 修 C10 归档缺陷；B10 21/40——2026-12-27

> **状态（B10-R21，2026-12-27 20:0x）**：B10 第二十一轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**Lead D372：A57 判 FN → B10-R14 已收紧修复（待 verify）**；用户选 C → **Gate-L 其他关键块**；**D363/D365**：每轮**单次推送**；docs/state-only `[skip ci]`；code/test 绝不 skip；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 错编译检测体系化·批 7；拒绝侧/错误路径；R61）
- **背景**：批 3–6 只覆盖「允许形状的运行值」；本轮以 **B10 探针归档**（`docs/l9.5/p36-rust-diff-probes/b10r*/`）为输入，验证**拒绝侧**在 CLI 层的诊断契约，并抽查允许侧归档回归（防探针/实现漂移）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b10_probe_archive_reject_side_batch7`）：
  - **拒绝侧 31 例**：b10r14 A18d/A18h/A18g/A18i；b10r15 C2/C3/B1/B2/B4/B6；b10r12 A18a/A18c/A18e；b10r11 A17b/A17c；b10r8 R1/Q1/Q2/Q3/R3；b10r9 A15_5/A15_6/A15_7；b10r1 C4/C5/C6/C8/C9/C10/C11/C12 → `--check` 与 `--run` 均 **exit 1** 且 stderr 含 **`error[E-BORROW-CONFLICT]`**；
  - **允许侧 8 例**：b10r11 A17a；b10r15 C1；b10r8 R2；b10r9 A15_1；b10r12 A18b；b10r3 A1；b10r4 K3；b10r1 C1 → `--check` **exit 0**。
  - 结果：**全部通过**；`miscompile_probes` 14→**15/15**。
- **发现并修复归档缺陷（诚实记录）**：`b10r1/C10_if_then_else_use_reject.man` 缺 `take_w2` 辅助函数 → 原 `--check` 报 `E-RESOLVE-UNDEFINED`（不是本意的 borrow 拒绝，归档探针在 R1 时未独立 `--check` 验证）。本轮补 `fn take_w2(x: W2) i64` 后：`--check`/`--run` 均 exit 1 + `E-BORROW-CONFLICT`（FnOnce 闭包重复消费）；`b10r1/README.md` 加 B10-R21 归档修复注记。

## 2. 验证（B10-R21 构建；binary sha `D7332DD52F5E0894` 不变）
- `cargo test -p lanc --test miscompile_probes` → **15/15 passed**（b10 批 7 1/1）。
- `clippy --all-targets -- -D warnings` 0；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；borrow 178 不变；总测试 1917→**1918**；evidence OK（129/1922/6/1916/1918；B2 178/checks 406）。
- **CI 回填**：B10-R15 `f6c58dfa` 本轮前查询已 **completed/success（4/4）**；R16 `eedf3010`、R17 `ecd2c9e7`、R18 `53b16cb4`、R19 `00e51043` 仍 in_progress；R1–R15 4/4（R2 hash-fix windows audit flake 如实单列）；R20 docs-only `[skip ci]`；R21 本轮 push 触发（下轮回填）。

## 3. 矩阵/B10
- 矩阵行数不变（119）：`CLOSED 91 / FIXED 16 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；`summary.r61` 记录批 7；探针归档沿用 `b10r*/`（本轮修 C10 + 注记）。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A17 FIXED B10-R11+R15；A57 FIXED B10-R14；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A18 CLOSED B10-R12；A53 drop(field) CLOSED B10-R6；A58 CLOSED B10-R15；R-03 resolved B10-R13；B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R21**：增 CLI 拒绝侧/允许侧归档回归 + 修归档 C10；**不写成“已验证/无错编译保证”**；**B9 clean 36/40 不变**；**B10 21/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）→ 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 结论待全量门+CI+verify。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R22+）**：按 D364：GAP-03（A17 经函数改捕获值评估；B6/B13/B14 仅 Lead 授权排期）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约评估）→ GL-11j（错编译批 8 / 或收尾）；GL-04a 续；18 §8.1/§8.2/§10 文字已由 task-128 更新（R-03 修待 verify task-127）；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
