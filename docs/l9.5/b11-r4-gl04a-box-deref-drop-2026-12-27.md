# B11-R4（B11 第四轮；GL-04a 收窄；R72；FP 收窄；非新 IR/P0 族）——Box 解引用移动 `drop(*b)` → 允（`= drop(Box)`：释放分配 + 析构内部 + 标记已移动；本地/字段/临时 Box）；**A64=FIXED**；B11 4/40——2026-12-27

> **状态（B11-R4，2026-12-27 21:5x）**：B11 第四轮（新批 40 轮）；**B11 非 B10/B9**；**B10 停在 28/40（保留、不续 R29+、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A64（GL-04a 收窄；Box 解引用移动 drop；R72；FP 收窄；非新 IR/P0 族）
- **旧（R46–B11-R3）**：`drop(*b)`（`b: Box<T>`；Rust DerefMove 允）保守拒 `E-DROP-REF`（B11-R3 探针 Q2 记为「保守→后续」）。
- **修（B11-R4；2 处）**：
  1. `crates/l-hir/src/check.rs::is_drop_place`：`Unary Deref` 且被解引用表达式类型为 `Box(_)` 且是合法 drop place → 允许（`&mut`/`&Box` 解引用仍拒，Rust E0507）；
  2. `crates/l-mir/src/lower.rs` Drop 降级：把 `*Box` 归约到 **Box 本身**（`drop(*b)` ≡ `drop(b)`：释放 Box 分配 + 析构内部值 + 标记 Box 已移动；直接 `lower_place(*b)` 只会得 `b.*` → 只析构内部而不释放 Box → 泄漏/重复析构）。
- **效果**：D1 `drop(*b)` local → **1**；D2 `drop(*p.b); p.k` → **2**；D3 `drop(*box_new(Q(..)))` → **4**（4 O 级、stderr 空；MIR：`drop(_1)` / `drop(_1.b)` / `drop(_8)`）；Q2（b11r3）→ 0。
- **仍拒（保持）**：D4 `drop(*r)`（`r: &mut Q`；Rust E0507）→ E-DROP-REF；D5 `drop(*rb)`（`rb: &Box<Q>`；Rust E0507）→ E-DROP-REF；D6 `drop(*b); b.n` → E-USE-AFTER-MOVE（Rust E0382 同）。
- **测试更新**：新 `drop_frontend::drop_box_deref_b11r4`（3 允 + 3 拒）；`drop_temporary_owned_values_b11r2` box_deref 拒→允；`box_field_move` 负例改 `&Box` 解引用（仍拒）；`drop_frontend` 12→**13**；探针 `b11r4/`（D1–D6 + README）；b11r3 README 注记 Q2 现允。

## 2. 验证（B11-R4 构建；binary sha `F06F183293A64A27`）
- `drop_frontend` **13/13**；`box_field_move` 6/6；`field_moves` 3/3；`init_flow` 11/11；`borrow_soundness` **179/0**；`real_bench` 5/5；`checks` **406 passed/1 ignored**；`l-hir`/`l-mir`/`l-codegen-llvm` 测试无失败；`clippy --all-targets -- -D warnings` 0。
- R-12 **11/11**（sha `F06F183293A64A27`）；示例 19 正确；总测试 1928→**1929**；evidence OK（129/1933/6/1927/1929；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00`、B11-R1 `85f11386`、B11-R2 `be17b7d6` 均 4/4 success**；B11-R3 `5b44e3d4` in_progress；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B11（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`；B11 台账）
- **125 行**：`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A64=FIXED B11-R4（R72；GL-04a 收窄）**；FIXED 22→23；`summary.r72`；探针 `p36-rust-diff-probes/b11r4/`；B11 台账 R4 行。
- 未变：A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B11-R4**：GL-04a 收窄（Box 解引用 drop；FP 收窄；非新 IR/P0 族）；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B10 停在 28/40**；**B11 4/40；非 B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B11 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B11-R4 哈希与 CI。
- **后续（B11-R5+）**：GL-04a 剩余边界评估（如 `drop(*r)` 经 `&mut` 字段的 Box 内字段等；Rust 拒的保持拒）；GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权）→ GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。

## 5. R7 文档补注（task-152 O8；D391/D392；不改原报告结论）

- **R7（D391 裁定；D392 接受文档化）**：`Box<i64>`（**Copy 内型**）`drop(*b); *b` → Man **`E-DROP-COPY` 拒**、Rust **允**；**保守 FP（非不安全/非 P0）**；接受文档化；**不新开 IR/P0；不写成已验证/安全**；无代码/探针改动。
- **与本报告边界**：本报告 B11-R4（R72）仅放开 `Box<Q>` **非 Copy 内型** `drop(*b)`（D1–D3 允）；**Copy 内型仍拒 `E-DROP-COPY`**；旧 `b11r2/R3` 按 A63 已允许（README 已注）。
- **文档位置**：`docs/l9.5/p36-rust-diff-probes/b11r4/README.md` 同补；D391 `设计文档/19` 裁定为准；无独立新探针（verify 可另加 `Box<i64>` 用例）；**不改原报告 §1–§4 结论、不改代码/台账/矩阵**。
