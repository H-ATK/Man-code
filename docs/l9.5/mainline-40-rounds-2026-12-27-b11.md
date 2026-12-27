# 主线 B11 台账（2026-12-27 起；新批 40 轮 B11 R1–R40；用户“继续。先清除后台待发送目标轮次。然后重开40轮。每轮结束后自动下一轮。”）

> **B11 新批**：用户 2026-12-27 21:1x 指令重开 40 轮；旧 B10 goal 已 paused/disarmed、旧待发送轮次已清（scheduled tasks 空；无运行中 job）；**B10 停在 28/40（保留；不续 R29+；不混入）**；B11 非 B10/B9；B9 40/40 收口、clean 36/40（D355）不变；IR-83 [P0] OPEN；GL-07 已 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；D363/D365 每轮单次推送；D366/D367 不欠 $300（net $0）/public 免费/可能计费先报用户；无发布；P0 不 waiver；L2；不预判 v57；不宣称 Gate-L/1.0 完成。**B11-R1 基线**：borrow 179；测试 1925→1926；矩阵 122 行（CLOSED 91 / FIXED 20 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3）；miscompile 21→22/22；binary sha `88C170AAB2199DFB`。

| 轮 | 日期 | 内容 | 验证/计数 | 门/CI | 备注/路径 |
|---|---|---|---|---|---|
| B11-R1 | 2026-12-27 | **GAP-25/GL-11j 批 11（Never 控制流与短路运行值；A61 修复泛化）**：新 `miscompile_probes::b11_r1_never_control_flow_batch11`——Z1 `a=false; a && (b || diverge())`→**2**；Z2 `a=true; a && (true || diverge())`→**1**；Z3 `if c || diverge() {1}`（c=true）→**1**；Z4 `while c { diverge() }`（c=false）→**3**；Z6 闭包体内 `c || diverge()`→**1**；Z7 `match n {1=>true, _=>diverge()}`（n=1）→**1**（6 形状×4 O 级、stderr 空、emit-ir 无 load/store void）；`miscompile_probes` 21→**22/22**；总测试 1925→**1926**；R-12 11/11；clippy 0；evidence OK（129/1930/6/1924/1926）；矩阵 122 行；探针 `b11r1/`；**CI：R28 in_progress**；**D363/D365 单次推送** | miscompile 22/22；R-12 11/11（sha `88C170AAB2199DFB`）；示例 19 正确；clippy 0；evidence OK（129/1930/6/1924/1926）；**CI：R1–R27（R20 skip）4/4；R28 in_progress；B11-R1 待** | 全量门待锁窗口 | 报告 `b11-r1-never-control-flow-batch11-2026-12-27.md`；提交哈希见 git log |
| B11-R2 | 2026-12-27 | **GL-04a 收窄（R70；FP 收窄；非新 IR/P0 族）——临时自有聚合值/字段可 `drop`**：`l-hir/src/check.rs::is_drop_place` 允许临时自有聚合（Call/Tuple/ArrayLit/Repeat/Variant）及字段；T1 `drop(P(..).s)`→**1**、T2 `drop(O(..).p.s)`→**2**、T3 `drop(P(..))`→**3**、T4 `drop(string_from(..))`→**0**（4 O 级、stderr 空；MIR 单次 drop）；仍拒 R1 下标字段（E0508）/R2 经 &mut（E0507）/R3 经 Box（Rust 允；保守→后续）；新 `drop_frontend::drop_temporary_owned_values_b11r2`（4 允+4 拒）；`drop_temporary_is_allowed_b11r2`；`drop_owned_field_moves_out_b10r6` E7 拒→允；`field_moves`/`init_flow` 负例改下标；drop_frontend **11/11**、field_moves 3/3、init_flow 11/11、box_field_move 6/6、borrow **179/0**、real_bench 5/5、checks 406/1 ignored；R-12 11/11（sha `90828DB892B9E539`）；总测试 1926→**1927**；矩阵 **123 行**（A62=FIXED；FIXED 21）；探针 `b11r2/`；**CI：R28/B11-R1 in_progress**；**D363/D365 单次推送** | drop_frontend 11/11；field_moves 3/3；init_flow 11/11；box_field_move 6/6；borrow 179/0；real_bench 5/5；checks 406 passed/1 ignored；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1931/6/1925/1927）；**CI：R28、B11-R1 in_progress；B11-R2 待** | 全量门待锁窗口 | 报告 `b11-r2-gl04a-temp-drop-2026-12-27.md`；探针 `b11r2/`；提交哈希见 git log |

## B11-R1（2026-12-27，B11 新批第一轮；GAP-25/GL-11j 批 11；Never 控制流运行值）
- 新 `b11_r1_never_control_flow_batch11`：6 形状 × 4 O 级运行值（Z1=2/Z2=1/Z3=1/Z4=3/Z6=1/Z7=1）、stderr 空、emit-ir 无 `load void`/`store void`；`miscompile_probes` 21→**22/22**。
- 探针 `p36-rust-diff-probes/b11r1/`（Z1–Z4/Z6/Z7 + README）；不运行会发散的排列。
- 测试/计数：总测试 1925→**1926**；borrow 179 不变；R-12 11/11（sha `88C170AAB2199DFB`）；示例 19 正确；clippy 0；evidence OK（129/1930/6/1924/1926）。
- CI：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R27 4/4 success；**R28 `f2d7ec00` in_progress**；B11-R1 待；`241cd7dd`（非主线）failure 如实。
- 状态：**B10 停在 28/40（暂停保留、不续 R29+；不混入）**；**B11 1/40**；非 B9；B9 clean 36/40（D355）不变；IR-83 OPEN；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
- 全量门：ai-write.lock 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B11/B10 clean 待全量门+CI+verify。
- 后续（B11-R2+）：GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口；每轮单次推送+CI。

## B11-R2（2026-12-27，B11 第二轮；GL-04a 收窄；R70；FP 收窄；非新 IR/P0 族）— 临时自有聚合值/字段可 `drop`
- **旧 → 新**：R46/B10-R6 起临时值/字段 `drop` 一律 E-DROP-REF（Rust 允）；R70：`l-hir/src/check.rs::is_drop_place` 允许临时自有聚合（Call/Tuple/ArrayLit/Repeat/Variant）及字段；lowering 复用 `lower_place` 物化临时 + `Drop{temp}`。
- **验证**：T1 `drop(P(..).s)`→**1**；T2 `drop(O(..).p.s)`→**2**；T3 `drop(P(..))`→**3**；T4 `drop(string_from(..))`→**0**（4 O 级、stderr 空；MIR 单次 drop）；仍拒 R1 下标字段（Rust E0508）/R2 经 `&mut`（E0507）/R3 经 Box（Rust 允；保守→后续）；`drop(p.s); drop(p)` E-USE-AFTER-MOVE。
- **测试**：新 `drop_frontend::drop_temporary_owned_values_b11r2`（4 允+4 拒）；`drop_temporary_is_allowed_b11r2`；`drop_owned_field_moves_out_b10r6` E7 拒→允；`field_moves`/`init_flow` 负例改下标；drop_frontend 10→**11**；总测试 1926→**1927**；borrow **179/0**；real_bench 5/5；checks 406 passed/1 ignored；l-hir/l-mir/l-codegen-llvm 无失败；R-12 11/11（sha `90828DB892B9E539`）；示例 19 正确；clippy 0；evidence OK（129/1931/6/1925/1927）。
- **矩阵**：**123 行**（`CLOSED 91 / FIXED 21 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；**A62=FIXED B11-R2**；FIXED 20→21；`summary.r70`；探针 `b11r2/`（T1–T4/R1–R3 + README）。
- **CI 回填**：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R27 4/4 success；**R28 `f2d7ec00`、B11-R1 `85f11386` in_progress**；B11-R2 待；`241cd7dd`（非主线）failure 如实。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B11 clean 待全量门+CI+verify。
- **状态**：**B10 停在 28/40（保留、不混入）**；**B11 2/40**；非 B9；B9 clean 36/40（D355）不变；IR-83 [P0] OPEN；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
