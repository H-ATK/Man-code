# B10-R6（B10 第六轮；core-first）——GL-04a Drop 全语义：`drop(p.s)` 自有聚合字段显式析构（可运行 + 安全边界）；B10 6/40——2026-12-27

> **状态（B10-R6，2026-12-27 20:0x）**：B10 第六轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R1–R3 FP 系列、R4=A13 FP（如实）、R5 core-first（GAP-25）、**R6 core-first：GL-04a（Drop 全语义）**；**D363/D365 成本红线**：每轮**单次推送**（code+docs+state 合 1 commit；不单独 docs/state/hash-fix 推送）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 功能：`drop(p.s)` 自有聚合字段显式析构（GL-04a；R7 起 E-DROP-REF）
- **旧**：`drop(v)` 只允许**直接局部变量**；`drop(p.s)`（字段）一律 `E-DROP-REF`「必须是直接局部变量（v1 不支持临时/字段）」（GL-04a 剩余边界；Rust 允）。
- **修（B10-R6；`crates/l-hir/src/check.rs`）**：新增 `is_drop_place`——drop 实参可为**直接局部**或**自有聚合（Struct/Tuple）字段链**（`p.s`、`o.p.s`、`v.v`）；仍拒临时字段 `drop(P(..).s)`、下标 `drop(a[0].s)`、解引用 `drop(*r)`、经引用 `&mut`/`&` 或 Box 的字段 `drop(r.s)`/`drop(b.s)`。
- **既有机制复用**：l-mir lowering 已支持字段 place（`lower_place` + `is_initialized` + `mark_place_moved` + `Statement::Drop{place}`；作用域末只析构**剩余字段**，R14/R25 部分移动）；l-borrow `check_drop`（借冲突）、move_check（重复 drop/移动）、l-mir verify、codegen drop glue 均按 place 工作。
- **效果**：`drop(p.s)` → 允；`p.k` 仍可读；`drop(p.s); drop(p)` / 再用 `p.s` → E-USE-AFTER-MOVE（Rust E0382）；重复 drop → E-DOUBLE-DROP；借字段/借整根后 drop → E-BORROW-CONFLICT；Copy 字段 → E-DROP-COPY；经 `&mut`/下标/临时 → E-DROP-REF。

## 2. 验证（B10-R6 构建；binary sha `2C126DB76A6A847A`）
- **允（Rust 允；`--run` 运行值）**：D1 `drop(p.s); return p.k` → **1**；E8 嵌套 `drop(o.p.s); string_len(o.z)` → **2**；E9 条件 `if c { drop(p.s) }; return p.k` → **7**；Vec 字段 `drop(v.v); return v.k` → **7**；`emit-mir` D1：`drop(_1.s)`（整根不 drop；无重复析构）。
- **拒（Rust 拒/既有规则）**：D2 `drop(p.s); drop(p)`（Rust E0382；E-USE-AFTER-MOVE）；D3 `drop(p.s); string_len(p.s)`（E-USE-AFTER-MOVE）；E1 重复 drop（E-DOUBLE-DROP）；E2 借字段后 drop / E3 借整根后 drop（E-BORROW-CONFLICT）；E4 Copy 字段（E-DROP-COPY）；E5 `drop(r.s)` 经 `&mut`（Rust E0507；E-DROP-REF）；E6 `drop(a[0].s)`（Rust E0508；E-DROP-REF）；E7 临时字段（Rust 允；Man 保守拒 → 后续）。
- **Rust 对照**（rustc 1.100.1）：R1 `drop(p.s)` 允；R2 `drop(p.s); drop(p)` E0382；R3 临时字段允；R4 `drop(p.b)`（Box 字段）允；R5 `drop(p.b.s)` 允；R6 嵌套允。→ Man 对齐 R1/R2/R4/R6；R3/R5 为**保守差异**（非 FN；文档化→后续）。
- **测试/计数**：新 `drop_frontend::drop_owned_field_moves_out_b10r6`（**4 允+9 拒**）；旧限制测试按新语义更新：`field_moves`（临时字段负例）、`init_flow` 负例 4（临时字段）、`box_field_move`（`drop(p.b.s)` 负例）、`dap` 注释；`drop_frontend` 9→**10**；总测试 1905→**1906**；borrow 172 不变；R-12 **11/11**（sha `2C126DB76A6A847A`）；`miscompile_probes` 9/9；示例 19 正确；`field_moves`/`init_flow`/`box_field_move`/`borrow_soundness`/`real_bench` 无失败；`l-hir`/`l-mir` 测试通过；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1910/6/1904/1906）+ `-CheckOnly` OK（B2 172/checks 406）。
- **CI**：B10-R5 `cdcebc93` CI run 见下轮回填；B10-R4 `8b8e4d85` run `52092558692` 结果见台账；B10-R6 本轮单次 push 触发（下轮回填）；B10-R2 hash-fix windows audit flake 已如实登记（B10-R5 报告）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 114 行：`CLOSED 85 / FP 6 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 13`；**A53=CLOSED B10-R6**（`drop(p.s)` 字段析构）；探针 `p36-rust-diff-probes/b10r6/`（D1–D4/E1–E9 + README）。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A51/A52 CLOSED；A14/A15/A17/A18/B6/B7/B13/B14 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R6**：GL-04a 字段级显式析构（core-first；新增能力，非 FP）；临时字段/经 Box 字段保守拒（Rust 允；→后续）；`drop(*r)`/下标保持拒（Rust E0507/E0508）；不新开 IR/P0 族；**B9 clean 36/40 不变**；**B10 6/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365**：本轮 1 次推送；下轮回填本轮哈希与 CI。
- **后续（B10-R7+）**：按 D364：GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j；GL-04a 继续可做：临时字段 `drop(P(..).s)`、经 Box 字段 `drop(p.b.s)`（需 Box 字段 move 语义）、`drop(*r)` 边界、多 owned 字段部分绑定细化；GL-04c 并发（`SpinLock`/`Once`/线程/litmus，需多 crate 设计）；GAP-07/GL-04d 语言层可行项（ABI 版本等；页表/CR3/EFAULT/TOCTOU/DMA 属硬件/内核 ENV）；GAP-25 进一步（多目标/错编译探针扩展/可复现）。
