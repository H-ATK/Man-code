# B11-R3（B11 第三轮；GL-04a 收窄；R71；FP 收窄；非新 IR/P0 族）——经 Box 字段可 `drop`（`drop(p.b.s)` / `drop(b.s)` / 临时 Box 字段 / 嵌套）；**A63=FIXED**；B11 3/40——2026-12-27

> **状态（B11-R3，2026-12-27 21:4x）**：B11 第三轮（新批 40 轮）；**B11 非 B10/B9**；**B10 停在 28/40（保留、不续 R29+、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A63（GL-04a 收窄；经 Box 字段 drop；R71；FP 收窄；非新 IR/P0 族）
- **旧（R46/B10-R6 起）**：经 Box 字段 `drop(p.b.s)` / `drop(b.s)` / `drop(box_new(P(..)).s)` / `drop(o.p.b.s)` → `E-DROP-REF`（保守；Rust 允——Box 解引用可移出字段）。R11-R2 探针 R3 仍记「Rust 允；Man 仍保守 → 后续」。
- **修（B11-R3；`crates/l-hir/src/check.rs::is_drop_place`）**：`Field` 基允许 `Box(inner)`（inner 为 `Struct`/`Tuple`）且 base 为合法 drop place（直接局部 / 自有字段 / 临时 Box 表达式）→ 允许；lowering 的 Box 字段移出/部分移动已支持（R6 后 `let s: String = p.b.s` 可运行）；无 MIR/codegen 改动。
- **效果**：Q5 `drop(p.b.s); p.k` → **2**；S1 `drop(b.s); b.k` → **3**；S2 `drop(box_new(P(..)).s)` → **4**；S3 `drop(p.b.s); p.b.k + p.k` → **5**；S6 `drop(o.p.b.s); o.p.k + o.p.b.k` → **5**（4 O 级、stderr 空）；Q1 tuple field drop 仍 1。
- **仍拒（保持）**：S4 `drop(p.b.s); drop(p.b)` / S5 `drop(p.b.s); drop(p)` → `E-USE-AFTER-MOVE`（Rust E0382 同：部分移出后整 Box/整根不可再用）；`drop(*b)`（Box 解引用移动；Rust 允）→ `E-DROP-REF`（保守→后续）；下标字段/经 `&mut` 字段仍拒（E0508/E0507）。
- **测试更新**：新 `drop_frontend::drop_box_field_b11r3`（6 允 + 3 拒）；`drop_temporary_owned_values_b11r2` box_field 由拒→允；`box_field_move` 负例 `drop(p.b.s)` 改为 `drop(*b)`（仍拒）；`drop_frontend` 11→**12**；探针 `b11r3/`（Q5/S1/S2/S3/S6 + S4/S5/Q2 + README）；b11r2 README 注记 R3 现允。

## 2. 验证（B11-R3 构建；binary sha `F45560919FBBB60F`）
- `drop_frontend` **12/12**；`box_field_move` 6/6；`field_moves` 3/3；`init_flow` 11/11；`borrow_soundness` **179/0**；`real_bench` 5/5；`checks` **406 passed/1 ignored**；`l-hir`/`l-mir`/`l-codegen-llvm` 测试无失败；`clippy --all-targets -- -D warnings` 0。
- R-12 **11/11**（sha `F45560919FBBB60F`）；示例 19 正确；总测试 1927→**1928**；evidence OK（129/1932/6/1926/1928；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00` 4/4 success；B11-R1 `85f11386` 4/4 success**；B11-R2 `be17b7d6` in_progress；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B11（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`；B11 台账）
- **124 行**：`CLOSED 91 / FIXED 22 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A63=FIXED B11-R3（R71；GL-04a 收窄）**；FIXED 21→22；`summary.r71`；探针 `p36-rust-diff-probes/b11r3/`；B11 台账 R3 行。
- 未变：A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B11-R3**：GL-04a 收窄（经 Box 字段 drop；FP 收窄；非新 IR/P0 族）；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B10 停在 28/40**；**B11 3/40；非 B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B11 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B11-R3 哈希与 CI。
- **后续（B11-R4+）**：GL-04a 可续 `drop(*b)`（Box 解引用移动；Rust 允；保守 E-DROP-REF）评估；GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权）→ GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
