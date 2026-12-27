# 独立评审 P35d：B9-R24 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；**C 元素目标←字段来源收口**；**CFG 路径敏感收窄分支/循环/重初始化 FP**；**P35d 新 FP：字段路径块序线性（分支互斥字段移出/使用、两分支同移、字段重初始化后使用）**；无新 FN；R24 未 clean/verify 待；B9 24/40；R25 WIP；v56（不预判 v57）（2026-12-27 09:4x–10:0x；D289–D290）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R24 `7948b14d`/回填 `425bf856`（AGENTS fix `3521584d`；门尝试1 871.4s/1886/0/6/146+QEMU 8/8 PASS；CI `52039860571` success 4/4 attempt1；borrow 154；测试 1886；B9 24/40；R25 WIP）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35d；IR-83 保持 OPEN）**：
> - **B9-R24 保守部分收口通过**：`7948b14d`（`crates/l-borrow/src/check.rs`：`check_aggregate_move_uses` 重写为 CFG 路径敏感 may-moved + 字段路径跟踪 `agg_block_succs`/`agg_place_key`/`agg_push_op`/`agg_collect_place_paths`；`lanc/tests/borrow_soundness.rs`；fix 12 文件；回填 `425bf856` docs-only 9；AGENTS fix `3521584d`）：**P35c 残留 C 收口**（`sa.arr[0]=sa.w; …; sa.w…` 同局部源再用 R23 0→R24 1；Rust E0382；目标/兄弟字段使用保持允；跨局部源再用拒、源不用允）；**CFG 路径敏感收窄 FP**：双分支重初始化、join 重初始化、`loop { w2=…; break }`、分支互斥移出/使用（含 `take_w2(w2)` call 移动）、`if c { return 1 } else { w2=… } w2…` 均 R23 拒→R24 允（Rust 允）；R24 gate 12=**7 允+5 拒**（8 变化）；b9r24-probe 5 变化；R23 13/R22 10/R21 13/R20 19/R19 12 探针 0 diff；borrow 154/154；R-12 11/11；`real_bench` 定向通过；门 871.4s/1886；CI `52039860571` success 4/4。
> - **无新 FN（P35d 探测）**：CFG 对循环/分支/重初始化的拒绝与 Rust 一致（`while c { let h=w2; c=0 }`、`while c { take_w2(w2); c=0 }`、`loop { if c { break } w2=… }`、分支移出后 join 使用、已移出后单分支重初始化、`if c { take_w2(w2) } w2…`、`loop_move_once_break`〔允〕等）。
> - **P35d 新 FP（保守方向；报告 §4 已列类「字段路径按块序线性/重初始化未建模」；R24 拒；Rust 允；→R25+）**：
>   (a) 字段移出在分支、另一分支使用：`if c { sa.arr[0]=sa.w } else { sa.w.inner.r.bump(1) }` → R24 **拒**；Rust **允**（互斥路径）；
>   (b) 两分支各移一次（无再用）：`if c { sa.arr[0]=sa.w } else { sa.arr[0]=sa.w }` → R24 **拒**；Rust **允**；
>   (c) 重写已移动字段本身后使用：`sa.arr[0]=sa.w; sa.w=W2(…); sa.w.inner.r.bump(1)` → R24 **拒**；Rust **允**（写入允许，但字段路径未在重初始化后清除 → 后续使用误拒；报告 §2「写入恰为已移动字段本身=重初始化允许」只对写入成立）。
>   →R25+；R21 4 FP 保持；`return t.0`/`return w` 保持 FP；容器 API FN（R23 verify 确认）→R25+。
> - **正确拒绝保持**：`sa.w.inner.r.a = 9`（写子字段）、`take_sa(sa)`（整根）、`return sa.w…`、跨局部源再用、分支移出后 join 使用、`while` 允许二次移动、`if c { take_w2(w2) } w2…` 等 → R24 拒；Rust E0382 一致。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 24/40**（R1–R24）；R24 未 clean；verify R24 待；R25 WIP；R26–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D290 仅记录；教程 v0.3.2；verify task-100/101（R24 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R24）

| 项 | 结果 |
|---|---|
| 范围 | `7948b14d` 12 文件（`check.rs` 重写 CFG+字段路径、`borrow_soundness.rs`、docs/台账/证据/manifest/Gate）；回填 `425bf856` docs-only 9；AGENTS fix `3521584d` |
| 门/CI/回填 | 门尝试1 871.4s/1886/0/6/146+QEMU 8/8 PASSED；CI `52039860571` success 4/4 attempt1；回填 `425bf856`；contract-all warn=2（0 fail） |
| 测试/borrow | 1886（新 `aggregate_move_path_sensitive_and_field_source_rejected_r24` 7 允+5 拒）；borrow 154/154；`checks` 406；R-12 11/11；`real_bench` 定向 1 passed；evidence 1890/1886/6/1884 |
| 探针 | R24 gate 12=7 允+5 拒（8 变化）；b9r24-probe 5 变化；R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；旧 R23b→R24 我的 P35a/P35b/P35c 探针：7 变化（C 1→、FP 收窄 6→允） |
| Rust 对照 | C E0382；双分支/join/loop 重初始化 0；分支互斥移动/使用 0；`if c { return 1 } else { reinit } w2…` 0；`while c { let h=w2; c=0 }` E0382；`loop { if c { break } w2=… }` E0382；`loop_move_once_break` 0；字段分支互斥 0；两分支同移 0；字段重初始化后使用 0；写子字段/整根/return/跨局部 E0382 |

## 2. 行为明细（P35d）

- **收口（R23→R24；Rust E0382/允）**：C 同局部元素←字段源再用（0→1）；目标/兄弟字段使用（允）；双分支重初始化（1→0）；join 重初始化（1→0）；`loop { reinit; break }`（1→0）；分支互斥移出/使用两向（1→0）；分支 call 移动/else 使用（1→0）；`if c { return 1 } else { reinit } w2…`（1→0）。
- **保持拒（Rust E0382 一致）**：分支移出后 join 使用；`if c { take_w2(w2) } w2…`；`while c { let h=w2; c=0 }`；`loop { if c { break } w2=… }`；`if c { reinit } w2…`（w2 已移出）；写子字段/整根/return/跨局部源再用。
- **新 FP**：字段路径分支互斥 (a)、两分支同移 (b)、字段重初始化后使用 (c)（Rust 0）；R21 4 FP；`return t.0`/`return w`；容器 API FN→R25+。
- **C 范围**：同局部源再用拒；源不用允；跨局部源再用拒、源不用允；`aw[0]=sa.w.inner` 允（verify R23 澄清）。

## 3. 判定 / 状态 / 待办

- **B9-R24 保守部分收口通过**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；C + CFG FP 收窄收口；字段路径块序线性 3 FP + R21 4 FP + `return` 小 FP + 容器 API FN → R25+；R24 未 clean；verify R24 待；R25 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 24/40；R24 未 clean；R25 WIP；R26–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D290 仅记录；教程 v0.3.2；verify task-100/101（R24 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：verify R24 到齐后交叉；R25 收口后 P35e 复核（字段路径线性 FP、容器 API 移动、R21 FP、`return`、路径敏感 FN、R-12/回归/门/CI/回填）；P35 终稿；不预判 v57；WIP/锁不碰。

## 3A. 补记（2026-12-27 10:0x；verify R24 `3135f624`）

- **verify R24（`3135f624`；task-107；`verify-b9-r24-2026-12-27.*`）**：29 探针 × R23/R24 = **58/58**；Rust 29=11 拒+18 允；**C 收口 5 例**（`sa.arr[0]=sa.w` 后 `sa.w` 再用〔bump/读/目标使用后再用〕、`o.w=sa.w` 后 `sa.w` 再用；R23 允→R24 拒；Rust E0382）；**CFG FP 收窄 6 例**（分支互斥、双分支重初始化、join 重初始化、loop 重初始化、if 分支调用移动/else 用、双分支各自移出；R23 拒→R24 允；Rust 允）；**保持拒 6 例**（单分支重初始化、while 重初始化、分支移出后 join 用、分支调用移出后 join 用、then 重初始化/else 用已移出、跨局部 `sa.arr[0]=sb.w`+源再用〔E-BORROW-CONFLICT 对齐 E0382〕）；**合法保持 9 例**（C 目标使用、C 目标+兄弟、字段目标+兄弟、合法调用移动、入口重初始化、`&mut Vec<i64>` 形参下标〔sort_heap 代理〕、分支无移动、分支移出后不用、`vec_push` 合法+读 `vv[0]`）；**残留 FN：`vec_push(vv,w2); w2` 再用**（R24 仍允；Rust E0382；容器 API→R25+）；R21 FP 抽检 2 保持；回归 R23 5 diff 预期（4 FP 收窄 + C）、R22 1 diff 预期（路径 FP）；R21 21/R20 19/R19 12/R18 13/R17 13/R16 13/R15 22/R14 24/R13 22/R12 20/R11 19/R10..R1+B8 171+B7 55/54/66 全 0 diff；borrow 154/154；R-12 11/11；`real_bench` 定向通过；R24 未 clean；R25 WIP 未碰。
- **P35d 与 verify 一致**：C 收口、CFG FP 收窄、保持拒、合法保持、容器 API FN、R21 FP 保持均一致；P35d 的 3 个字段路径块序线性 FP 未在 verify 摘要中列出（verify 未测/未列），保留为 P35d 独立发现（R24 拒/Rust 允）；verify 的 C 5 例与 R24 报 5 例一致。**R24 未 clean（verify 已到；R25 后 Lead 记）**；R25 WIP 未碰。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35d；task-106）：B9-R24 保守部分收口通过；**IR-83 保持 OPEN [P0]**；C + CFG FP 收窄；字段路径块序线性 3 FP + 容器 API FN + R21/return FP → R25+；无新 FN；R24 未 clean/verify 待；v56 83/OPEN 8；B9 24/40；R25 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D290 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R25 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
