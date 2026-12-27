# B10-R1（R41+；B10 首轮）——FnOnce 闭包消费路径敏感计数（A40 族保守 FP 收窄）；R32/R36/R40 CI 重跑 4/4 绿（D354，clean 待复核）——2026-12-27

> **状态（B10-R1，2026-12-27 18:0x）**：B10 40 轮启动（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10-R1 = 原 R41+（IR-83 冻结 FP 收窄；非 FN/P0 族修复）**；**D350**（B10-R1 WIP：路径敏感消费计数）；**D352**（用户选 B 临时公开 Man-code；重跑 R32/R36/R40）；**D353**（用户决定 Man-code 保持公开、不转私有）；**D354**（CI 全绿：R32 `52073235904` att3、R36 `52080147547` att2、R40 `52083678580` att2 均 **success 4/4**；**clean 31/40；P36/B9 clean 待 independent/verify 复核（P36b FN-2 时机）；不预判 40/40 clean**）；**B10 非 B9（B9 状态不被 B10 改动）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A40 族（D340 冻结保守 FP）→ 路径敏感计数
- **旧（R37–R40）**：`check_closure_consumption` 按“出现次数”扁平计数（`us.len() > 1 || looped`）；`if c { f() } else { f() }`（两分支各一次）、`if c { return f() } f()`（提前返回守卫）、`if c { return f() } else { return f() }`、分支内 `let g=f; g()` 各一次 → 计 2 次 → 拒（**A40 族保守 FP；D340 冻结；Rust 允**；R37 probe L7 / R39 probe M7 记录）。
- **新（B10-R1）**：`crates/l-borrow/src/check.rs` `check_closure_consumption`：按 CFG **前向 may-count**（`in_max[b][local]` = 任一到达 b 的路径上已用次数最大值，cap 2；块内次数累加；循环块 use 仍标 `looped`）。仅当某路径总使用 ≥2 或使用位于可回边循环块才拒。
  - 分支互斥各一次：then=1、else=1 → join=max(1,1)=1 → **允**；
  - 提前返回：then 使用 1 且 Return（无后继）；else 路径使用 1 → max 1 → **允**；
  - 顺序两次/先用后分支再用/分支后 join 再用/同分支两次 → 某路径 ≥2 → **拒**；
  - 循环块使用（可回边）→ `looped` → **拒**；`while i<1 { return f() }` 的 return 块无回边 → 非循环块（P4 保持允）。
- **边界（保守）**：may-count 不做“路径是否已移动”的精确状态；`f(); if c { f() }`、`if c { f() } f()` 等仍拒；**A47 只读内层两次**（Rust 允）仍保守拒（→B10+）；R37–R39 的 FN-2 例（FnA/FnB/嵌套/别名链/内层两次/循环）全部保持拒。

## 2. 验证（R41/B10-R1 构建；binary sha `FE522860B20647BC`）
- **允（Rust 允）**：C1 `if c { r=f() } else { r=f() }`；C2 `if c { return f() } return f()`；C7 `if c { return f() } else { return f() }`；C3 分支内 `let g=f; g()` 各一次。
- **拒（Rust E0382）**：C4 顺序两次；C5/C10 分支后 join 再用；C6 先用后分支再用；C8 `while i<2 { f() }`；C9 alias 分支各一次后再用；C11 同分支两次；C12 分支内 alias 两次。
- **回归**：r37 25 例、r38 13 例、r39 25 例全部保持预期（仅 L7/M7 = A40 由拒→允，即本轮修复；P7 仍拒 = A47）；`borrow_soundness` **169/169**（新 `fn_once_path_sensitive_consumption_b10r1` 4 允+7 拒）；`closure_owned_capture` 7/7；`checks ref` 32/0；R-12 **11/11**（sha `FE522860B20647BC`）；示例 19 正确；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1905/6/1899/1901）+ `-CheckOnly` OK（B2 169/checks 406）。
- **CI 重跑（D354；Man-code 公开 D353）**：R32 `52073235904` att3 success 4/4（`test ubuntu/windows/arm` + `linux-full`）；R36 `52080147547` att2 success 4/4；R40 `52083678580` att2 success 4/4；**B10-R1 自身 head CI**：本轮 push 后 run 见回填（若失败保留、按 D352 处理）。
- **clean 口径**：D354 明确 **clean 仍 31/40；P36/B9 clean 待 independent/verify 复核（P36b FN-2 时机）；不预判 40/40 clean**；本报告不自行宣告 clean；B10-R1 非 B9、不入 B9 clean。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 110 行：`CLOSED 81 / FP 10 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 9`；**A40 族=FIXED B10-R1**；A47=FP（R41 仍保守拒）；A49=CLOSED B10-R1（非法形状仍拒）；探针 `p36-rust-diff-probes/b10r1/`（C1–C12 + README）。
- 仍未变：FN=2 族（含嵌套/别名链）R34/R35/R37/R38/R39 修复；FN-OPEN 0；A40 族已修复；A47/A13–A18/B6/B7/B13/B14 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R1**：A40 族 FP 收窄（非 FN/P0 族；不新开 IR）；R41 起 A40 族 `FIXED`；A47 仍 FP；R37–R39 全部 FN-2 例回归保持拒；**不宣称 P36/B9 clean**（待 independent/verify 复核）；**不预判 v57**；不关闭 IR-83；**不改 B9 40/40 收口/clean 31/40 状态**；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **后续（B10-R2+）**：A47 只读内层两次（需区分只读/可消费捕获闭包）；A16/D10 `&mut` 字段隐式重借用（Rust 实为 reborrow）；A13/A14/A15/A17/A18；B6/B7/B13/B14；GAP-03 E5/E6；Gate-L 其他关键块（GL-11 其余、GL-04、GL-08/09/10）按 Lead/清单；CI 恢复后 R32–R40 clean 复核由 Lead/independent/verify 主导。
