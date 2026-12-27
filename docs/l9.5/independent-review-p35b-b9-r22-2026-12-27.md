# 独立评审 P35b：B9-R22 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；裸局部 W2/Wn 移出后源再用收口；**另实际修复裸局部→字段/元素目标（报告残留②过保守）**；**P35b 新发现 FN：调用实参移动未跟踪、条件/循环重初始化清 moved 过宽**；分支/循环路径不敏感 FP（报告已列）；R22 未 clean/verify 待；B9 22/40；R23 WIP；v56（不预判 v57）（2026-12-27 08:3x–09:1x；D281–D285）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R22 `57d4ac22`/回填 `9bc74c9f`（AGENTS hash fix `f6ce4a83`；门尝试1 850.7s/1884/0/6/146+QEMU 8/8 PASSED；CI `52032601148` success 4/4 attempt1；borrow 152；测试 1884；B9 22/40；R23 WIP）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35b；IR-83 保持 OPEN）**：
> - **B9-R22 保守部分收口通过（pass as conservative partial）**：`57d4ac22`（crates：`l-borrow/src/check.rs` +146 新 `check_aggregate_move_uses`；`l-mir/src/verify.rs` +4 公开 `rvalue_used_locals`；`l-mir/src/lib.rs` +2/-1 re-export；`lanc/tests/borrow_soundness.rs` +43；fix 13 文件；回填 `9bc74c9f` docs-only 9 文件）：**裸局部含 `&mut` 聚合（W2/Wn）移出后源再用 → 拒**（`let h: W2=w2; h...; w2...`、`O2(w2)`、`(w2,1)`、读/写已移动字段、`return w2`、移动链源再用、二次移出、循环移出后使用、移出后 if 内使用 → R21 0→R22 1；Rust E0382）；**合法移动/移动链/闭包 env 保持允**；R22 gate 10 探针 = **7 拒+3 允**（R21→R22 7 变化）；b9r22-probe 12：9 变化（0→1）；R21 13/R20 19/R19 12 探针 0 diff；R-12 11/11；borrow 152/152；测试 1884；evidence 1888/1884/6/1882；门 850.7s/1884；CI `52032601148` success 4/4 attempt1；contract-all warn=1（0 fail；非 R22 变更，未细列）。
> - **R22 报告残留②过保守（更正）**：R22 报告 §4 仍列「② 字段目标 ← 裸局部 `o.w = w`（源再用 E0382）」为残留；**实测 R22 已拒**：`sa.w = w`（W2）、`sa.arr[0] = w`、`sa.w.inner = w`（Wn）在源再用时 R21 0→R22 1（Rust E0382）——move 跟踪对 `Use` 源生效（与目标是否投影无关），故 ② 实际已收口；R22 报告应按实测更正（①③元素来源→字段/元素目标仍残留）。
> - **仍残留（IR-83）**：**元素来源 → 字段/元素目标**（`sa.w = sa.arr[0]`、`sa.arr[0] = sa.arr[1]`、跨局部 `sa.w = sb.arr[0]`/`sa.arr[0] = sb.arr[1]`；Rust **E0508**；R20/R21/R22 均 0）——报告 ①③ 同族；R21 4 保守 FP 保持（→R23+）。
> - **P35b 新发现 FN（报告未列；IR-83 同族；R22 仍允；Rust 拒；不自行登记/不新开 IR；→R23+）**：
>   - **A. 调用实参移动未跟踪**：`take_w2(w2); w2.inner.r.bump(1)`、`let z=take_w2(w2); w2.inner.r.a`、`take_w2(w2); let h: W2 = w2` → R22 均 0（Rust E0382）。归因：`check_aggregate_move_uses` 仅从 `Rvalue::Use`/`Rvalue::Aggregate` 字段记录 moved；`Rvalue::Call` 实参只在「使用」侧经 `rvalue_used_locals` 检查，未作为移动记入。
>   - **B. 条件/循环重初始化清 moved 过宽**：`let mut w2=…; let h: W2=w2; if c==1 { w2=W2(…) } w2.inner.r.bump(1)`、`while c==1 { w2=W2(…); c=0 } w2.inner.r.bump(1)` → R22 均 0（Rust E0382；if/while 可能不执行，w2 仍为已移动）。归因：线性扫描对任何 `tgt_bare` 重初始化 `moved.remove(&tgt)`，无路径敏感/循环可达判断。
> - **FP（报告已列路径不敏感；P35b  concretize）**：`if c { let h=w2; z=h.inner.r.a } else { z=w2.inner.r.bump(1) }` → R22 **拒**、Rust **允**（互斥路径；报告 §4 已列「分支移出/另一分支使用可能拒」）；`if c { use } else { let h=w2 }` 视块序可允/可拒（R22 本次 0）；→R23+；非新问题。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 22/40**（R1–R22）；R22 未 clean；verify R22 待；R23 WIP；R24–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D285 仅记录；教程 v0.3.2；verify task-100/101（R22 待）；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R22）

| 项 | 结果 |
|---|---|
| 范围 | fix `57d4ac22` 13 文件：`l-borrow/src/check.rs`+146、`l-mir/src/verify.rs`+4、`l-mir/src/lib.rs`+2/-1、`lanc/tests/borrow_soundness.rs`+43 + docs/台账/证据/manifest/Gate；回填 `9bc74c9f` docs-only 9（0 crates）；AGENTS fix `f6ce4a83` |
| 门/CI/回填 | 门尝试1 850.7s/1884/0/6/146+QEMU 8/8 PASSED；CI `52032601148` success 4/4 attempt1；回填 `9bc74c9f`；contract-all warn=1（0 fail） |
| 测试/borrow | 1884（`aggregate_move_use_after_move_rejected_r22` 3 允+7 拒）；borrow 152/152；`checks` 406；bins 129；诊断码 102；R-12 11/11；evidence 1888/1884/6/1882 |
| 探针 | R22 gate 10=7 拒+3 允（R21→R22 7 变化）；b9r22-probe 12：9 变化 0→1；R21 13/R20 19/R19 12 探针 0 diff |
| Rust 对照 | 移出后源再用（let/O2/tuple/读/写/return/链/二次/循环/if）E0382；合法移动/链/闭包 0；调用实参移出后源再用 E0382；条件/循环重初始化后使用 E0382；分支互斥移动/使用 0；`sa.w=t.0` 非 FP（P35a 2A 保持） |

## 2. 行为明细（P35b）

- **收口（R21→R22；Rust E0382）**：`let h: W2 = w2; h…; w2…`；`let o=O2(w2); …; w2…`；`let t=(w2,1); …; w2…`；`w2.inner.r.a` 读 / `=9` 写；`return w2…`；`a=b` 后 `b` 再用；`let h=w2; let o=O2(w2)`（二次移出）；`while c { let h=w2; … } w2…`；`let h=w2; if c { w2… }`；Wn 同类。
- **合法保持（Rust 允）**：`let h=w2; h…`；`O2(w2); o.w…`；`let w: Wn=..; let h=w; h…`；移动链 `a=b; c=a; *c.a=9`；闭包 env 捕获/值；字段到字段移动；无条件重初始化后使用；双分支均重初始化后使用；移动链目标重初始化。
- **R22 实际已修但报告列为残留（②）**：`sa.w=w`、`sa.arr[0]=w`、`sa.w.inner=w`（裸局部→字段/元素目标，源再用）R21 0→R22 1（Rust E0382）；源不用时 Rust 0/R22 0（合法移动）。
- **仍残留**：元素来源→字段/元素目标（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、跨局部）R20/R21/R22 0 vs Rust E0508；R21 4 FP 保持；R21 保守 FP 未变。
- **新 FN**：A 调用实参移动（`take_w2(w2); w2…` 等）R22 0 vs Rust E0382；B 条件/循环重初始化（`if c { w2=… } w2…`、`while c { w2=… } w2…`）R22 0 vs Rust E0382。
- **FP**：分支互斥（then 移出/else 使用）R22 1 vs Rust 0（报告已列路径不敏感 FP）。

## 3. 判定 / 状态 / 待办

- **B9-R22 保守部分收口通过**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；①③ 元素来源残留 + P35b 新 FN A/B + 分支 FP + R21 4 FP → R23+；② 报告更正（已修）；R22 未 clean；verify R22 待；R23 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 22/40；R22 未 clean；R23 WIP；R24–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D285 仅记录；教程 v0.3.2；verify task-100/101（R22 待）；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：verify R22 到齐后交叉；R23 收口后 P35c 复核（含 IR-83 残留 A/B/①③、move/路径、FP、R-12/回归/范围/门/CI/回填）；P35 终稿（R21–R30 到齐）；不预判 v57；WIP/锁不碰。

## 3A. 补记（2026-12-27 09:0x；verify R22 `9b5dc63a`）

- **verify R22（`9b5dc63a`；task-107；`verify-b9-r22-2026-12-27.*`）**：29 探针 × R21/R22 = **58/58**；Rust 29=20 拒+9 允；**11 收口/更正**（R21 允→R22 拒；Rust E0382）：裸局部 W2/Wn 移出后源再用、`O113`/元组移出后源再用、读写已移动字段、二次移出、**`sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w`（P35b 更正：R22 报告残留②过保守，实已修）**、`a=b` 后源再用；6 合法移动保持允（含源不用 `sa.w=w`/`sa.w.inner=w`）；**残留 ①③ 4 例确认**（R21/R22 仍允；Rust E0508）：`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、`o.w=sa.arr[0].inner`、`a[0]=sa.arr[0].inner`；**P35b 新 FN A 3 例**（`take_w2(w2)` 后源再用/移出/读；R22 允；Rust E0382）；**P35b 新 FN B 2 例**（if/while 重初始化后 `w2` 用；R22 允；Rust E0382）；路径不敏感 FP（if 移出/else 用；R22 拒/Rust 允）+ R21 4 FP 保持；**回归 R21 3 diff 预期**（R21 残留 W2/Wn/bare→field 已修）；R20 19/R19 12/…/R1+B8 171+B7 55/54/66 全 0 diff；borrow 152/152；R-12 11/11；**IR-83 保持 OPEN；A/B+①③+路径敏感→R23+**；R22 未 clean（P35b/Lead）；R23 WIP 未碰。
- **P35b 与 verify 一致**：P35b 的 ②实际已修、①③残留、A/B 新 FN、分支 FP、R21 4 FP 全部经 verify 独立确认；P35b 无需更正。R23 WIP（`check.rs`+`borrow_soundness.rs`；lock 08:26:52）未碰；R23 收口后按 P35c 复核。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35b；task-106）：B9-R22 保守部分收口通过；**IR-83 保持 OPEN [P0]**；裸局部移出后源再用收口；②实际已修（报告过保守）；①③元素来源残留；P35b 新 FN A/B；分支 FP；R22 未 clean/verify 待；v56 83/OPEN 8；B9 22/40；R23 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D285 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R23 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
