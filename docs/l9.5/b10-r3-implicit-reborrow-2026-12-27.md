# B10-R3（R43+；B10 第三轮）——`&mut` 字段/元素隐式重借用（A16/D10 保守 FP 修复；事实层合成等价 `&mut *place`）——2026-12-27

> **状态（B10-R3，2026-12-27 19:0x）**：B10 第三轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**（Lead 决定；留 Gate-L/GAP-03 收口阶段）；用户选 C → **Gate-L 其他关键块**；**D363 Actions 成本红线**：docs/state 不单独触发全量 CI（待用户确认）、合并状态/文档提交、B10 每轮**单次推送**（本轮起：code+docs+state 合 1 commit，不再单独 hash-fix 推送；提交哈希见 `git log`）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A16/D10（`&mut` 字段隐式重借用；R7–R8 起保守拒）
- **旧**：`let g: &mut Pair = sa.w.r`（目标具名 `&mut` 局部 ← 字段/嵌套/数组元素/元组投影 `&mut` 场所）被 R7-R7 按“复制 `&mut` 引用”拒（**A16/D10 保守 FP**）。Rust 语义为**隐式重借用**（`&mut *sa.w.r`），不是复制/移动。
- **修（B10-R3；`crates/l-borrow/src/check.rs`）**：
  1. `check_mut_ref_copy_out` ②：具名 `&mut` 局部目标 ← 投影 `&mut` 来源（`!is_internal_name`）放行（隐式重借用；内部名 `<for-*>` 等保持原拒绝，防 for-each 复制 FN）。
  2. 事实层：主事实构建循环中，对 `Rvalue::Use(projected &mut)` → 具名 `&mut` 局部（`!is_internal_name`）**合成等价 Borrow**（root=来源局部、path=投影+Deref、MUT）；后续字段/路径映射、持有者、NLL 与显式 `&mut *place` 完全一致。
- **效果**：`let g: &mut Pair = sa.w.r`、`sa.w.inner.r`、`sa.arr[0].r`、`t.0`（含闭包内）→ 允；g 存活期间读源/写根/重初始化源仍拒；for-each 内部名仍拒；调用实参/字段赋值隐式重借仍保守（→B10+）。

## 2. 验证（B10-R3 构建；binary sha `D4BBFB8853B3C1FD`）
- **允（Rust 允）**：A1 `sa.w.r`；A2 `sa.w.inner.r`；A6 `sa.arr[0].r`；A7 `t.0`；A3 先用 g 后读源；A4 兄弟读；G3 链后读源；G5 写 g+读兄弟；G6 闭包内隐式重借；G7 f 后读兄弟；B1/B2 显式重借保持允。
- **拒（Rust 拒/同一处多借）**：G1 g 存活期读源（E0505）；G4 g 存活期写根 p6（E0506）；A10 重借后重初始化 `sa.w`（Rust 拒）；A5/A9（探针基数：sa 已持 &mut p1/p5 → E0499）；G8 调用实参 `take(sa.w.r)` 仍按复制拒（→B10+）；G9 字段赋值 `sa.w.s = &mut p6` 拒；H1/H2 显式 `&mut *sa.w.r` 后 `&mut *g` 链既有保守拒。
- **测试更新（语义对齐）**：R7-R7 `mut_ref_copy_out_of_container_rejected` 3 处 needle：DB 两副本仍拒（E0499 冲突）；DC/EC 复制后写根仍拒（无法写入 z1）；BL for-each 仍拒（内部名守卫）；其余 EB/DE/BI/DD/CE 保持；共享 `&` 复制测试不变。
- **测试/计数**：新 `implicit_reborrow_and_mut_field_b10r3`（**10 允+4 拒**）；`borrow_soundness` 170→**171**；总测试 1902→**1903**；`closure_owned_capture` 7/7；`checks ref` 32/0；R-12 **11/11**（sha `D4BBFB8853B3C1FD`）；示例 19 正确；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1907/6/1901/1903）+ `-CheckOnly` OK（B2 171/checks 406）。
- **CI**：B10-R3 head CI run 见回填（本轮单次 push；D363 成本红线）；B10-R1 run `52088269927` 4/4 success；B10-R2 runs `52090083299`/`52090107261`（排队/进行中→见台账）；B9 R32/R36/R40 4/4 绿（D354）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 112 行：`CLOSED 83 / FP 7 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 12`；**A16/D10=FIXED B10-R3**；A51=CLOSED B10-R3；探针 `p36-rust-diff-probes/b10r3/`（A1–A10/B1–B2/G1–G9/H1–H2 + README）。
- 仍未变：FN=2 族 R34/R35/R37/R38/R39 修复；FN-OPEN 0；A40 族 FIXED B10-R1；A47 FIXED B10-R2；A13/A14/A15/A17/A18/B6/B7/B13/B14 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R3**：A16/D10 FP 修复（非 FN/P0 族；不新开 IR）；for-each 内部名保持拒（防复制 FN）；调用实参/字段赋值隐式重借仍保守；显式链既有保守；**B9 clean 36/40 不变**；**B10 3/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363 成本红线执行**：本轮起每轮 **1 次推送**（代码+测试+报告+台账+状态合 1 commit）；不单独推 docs/state/hash-fix；下轮回填本轮哈希。
- **后续（B10-R4+）**：A13/A14/A15/A17/A18；B6/B7/B13/B14；GAP-03 E5/E6；调用实参/字段赋值隐式重借（需调用期事实）；**Gate-L 其他关键块**（P0/GAP-03/07/25 + GL-04c/04d + GL-11 关键缺口，按 task-114/Lead）；CI 每轮（单次推送）；B10 非 B9。
