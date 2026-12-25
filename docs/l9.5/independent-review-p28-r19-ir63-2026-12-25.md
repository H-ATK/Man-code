# 独立评审 P28：B7 R19/IR-63 [P0] 复核——**IR-63 保持 OPEN（R19 部分修复；YD 残留 FN）**；v39 63/CLOSED 46/OPEN 8（2026-12-25 11:4x–12:0x）

> 角色：独立评审 AI `independent-review`（task-74；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D197 恢复；B7 19/40=47.5%；R19 `aa2cdc55` 提交/门 1144.4s/1821/0/6/146+QEMU 8/8；CI `51700005618` success；回填 `6ae72c4c`；**IR-63 OPEN/P0**（Lead D191；v39 63/CLOSED 46/OPEN 8；P0 4：IR-01/02/03/63；P2 4；P0 25/21 闭）；R19 未独立复核；**R20 WIP（check.rs；cargo/lanc 11:45；未审/未触碰）不属本任务**；Lead 请复核，若通过 IR-63 → CLOSED → v40。
> **结论（P28；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-63 保持 OPEN [P0]；不关闭；不给 v40**：R19 修复**部分有效**——**YA/YB/YC 3/3 由 R18 允→R19 拒**；**YL/YM/YN 3/3 允保持**；R18 常量下标 XA/XB/XAshared/XN 保持拒；R-12 11/11；R23–R28 回归保持；R19 范围/门/CI/回填/测试（3 拒+3 允；borrow 89/总 1821）核验通过；**但 R19 对 YD 仍 exit0（FN）**：`idx` 条件置 0（两条路径恒 0）→ `q=&mut *vec_get(sv.v, idx); z2=6; *q=7`；**R18=0、R19=0（允）；Rust 1.100.1 E0506 拒**；**R1/R18 直接元素借用同形 K4（`q=&mut *sv.v[0]; z2=5; *q=6`）R18=1、R19=1 拒**；**R19 自身 YC（idx 恒 1 写 z2）R19=1 拒**；R1 已把 sibling 根写 10 例 old allow 改 rej（旧 allow 属过宽 FN）；**R19 报告把 YD 记作“安全顺序写/Man push 后根写允许”与 R1 K4/YC/Rust 不一致**；YD 不在 R19 测试（3+3）内；verify task-75 亦测 YD Rust **E0506**（`YD_const_idx0_write_z2_allow_manonly.rs`）。**故 YD 为 IR-63 族残留 FN（`&mut *vec_get` 兄弟根写未拒），R19 尚未修完，IR-63 不能关闭。**
> - **R19 报告/verify 口径更正（不新开 IR；历史保留；YD 属 IR-63 族）**：① R19 §3/§6“YD 按 Man push 后根写允许/安全顺序写”**不成立**——同形 R1 K4（直接 `&*v[0]` 写 `z2`）R18/R19 均拒、Rust E0506；R19 YC（idx=1）拒；YD（idx=0）允为**不一致残留**（宽松方向→FN）；② YD 未入 R19 测试 3+3（测试名 3 拒+3 允准确）；③ verify verdict `r19_allow4=true` 反映的是“R19 行为”（YL/YM/YN/YD 均允），不是“Rust 安全”；verify Rust 已显式记 YD E0506；P28 以 Rust/R1 K4 判 YD 为残留 FN；④ R19 报告“YD 记录”不能作为关闭依据；建议 R20 修（让 `&mut *vec_get` 元素借用与 R1 一致地拒绝 sibling 根写；无论 idx 常量/动态/非直线块）；Lead 可并入 IR-63 或另立（独立不新开 IR）。
> - **R19 其他核验**：`aa2cdc55` fix 仅 `check.rs`+`borrow_soundness.rs`（+1 测试；borrow 88→89；总 1820→1821；checks 406）；门 **1144.4s/1821/0/6/146+QEMU 8/8+TOTAL 34/0**（窗口含 Lead/token-slim/docs WIP；非静默记录）；CI **`51700005618` success 4 job**（linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 ci）；回填 **`6ae72c4c`**（docs-only 7 文件/0 crates）；无其它 crates/C+4/C+3/C+2/优化；**R20 WIP 未触碰**；R19 报告边界（YC 保守写任一元素根拒；快照扫描期；match/元组/`&&mut` 不支持；GAP-03 等）已记；YD 残留不在其“边界”内而属应为拒的 FN。
> - **状态**：**v39 保持：63 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/**63**；P2 4：IR-28/29/35/38；P1 0）**；P0 总 25（21 闭：IR-31/42/43/45/46/47 + IR-48..62；4 开）；P1 12；P2 26（17/2/3/4）；46+1+4+4+8=63；B7 19/40=47.5%；R19 部分修复/未 clean；R20 WIP；R20–R40 恢复；C+4 冻结/D178；C+5=A；D193–D197 仅记录；设计 26/27 不在本任务；verify task-75 对齐（不代签）；docs task-76 待；P29（R20–R24 批）待；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待 Lead**：**IR-63 保持 OPEN；v40 暂不成立**（R19 部分；YD 残留 FN）；请安排 R20 补 YD（sibling 根写与 R1 K4 对齐；含常量/动态/非直线块）或明确 YD 口径（若坚持 YD 安全，需解释与 R1 K4/Rust/YC 矛盾，独立不代签）；R19 报告/verify `allow4` 口径更正；v39 状态同步（IR-63 OPEN；63/CLOSED 46/OPEN 8；P0 4；P0 25/21；`independent_commit`=P28）；R20+ P29 另派；R20 WIP 未触碰；不发布/P0 不 waiver/L2。

## 1. R19/IR-63 独立复核（R18 基线 → R19）

### 1.1 构建与探针
- **R18 基线**：`9cc3add2` 临时构建 `038B853B…`（`%TEMP%\ir-p27-r18-target`）；**R19**：`aa2cdc55` 临时 worktree（`%TEMP%\ir-p28-r19`；独立 target；`lanc` 11:48:14 `E68F197D…`）；R19 门探针 `%TEMP%\lanc-borrow-soundness-25572`（08:55；453 探针；含 `b7r19_*` 6 个）；YD 探针 `%TEMP%\lanc-borrow-soundness-30364\b7r19_dyn_vec_get_reborrow_other_elem_write.man`（08:47 探针）；R18 常量 `b7r18_*` 7 探针；R1 K4 `b7r1_vec_q0_write_z2.man`；R23–R28 回归；R-12；Rust 1.100.1。

### 1.2 结果
| 用例 | 场景 | R18 | R19 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| YA | 动态 `idx` q 后 `sv.v=nv`（非直线块 push） | 允（FN） | **拒** | **E0506**（`sv.v`） | R19 修 |
| YB | 动态 `idx` q 后 `vec_push(sv.v,&mut z2)` | 允（FN） | **拒** | **E0499** | R19 修 |
| YC | 动态 `idx`（条件 0/1）q 后写 `z2` | 允（FN） | **拒** | **E0506**（`z2`） | R19 修 |
| YL | 动态 q 正常读写 `*q=7; *q` | 允 | **允** | 允 | 符合 |
| YM | 变更其它 Vec | 允 | **允** | 允 | 符合 |
| YN | q 之后不再用→直接 push | 允 | **允** | 允 | 符合（NLL） |
| **YD** | **idx 条件恒 0（非直线块）→ q 后写兄弟根 `z2`** | **允** | **允（残留 FN）** | **E0506（z2）** | **未修；与 R1 K4/YC 不一致** |
| R1 K4 | 直接 `q=&mut *sv.v[0]`；写 `z2` | 拒 | **拒** | E0506（z2） | R1/R18 既有拒（对照） |
| R1 q1/z1 | 直接 `q=&mut *sv.v[1]`；写 `z1` | 拒 | **拒** | E0506（z1） | 既有拒 |
| XA/XB/XAshared/XN | R18 常量 `&mut *vec_get` | 拒 | **拒** | E0506（P27/verify） | 保持 |
| R18 常量 allow 3 | q 死/其它 Vec/读 | 允 | **允** | 允 | 保持 |
| R-12 | 11 用例 | 11/11 | **11/11** | — | 无回归 |
| R23–R28 | C1–C3/L1/A/B；R24 11；R25 23；R26 N5 4/4；R27 22；R28 10 | 期望 | **全部保持** | — | 无回归 |
| R19 测试 | `dynamic_vec_get_reborrow_container_mutation_rejected` | — | **3 拒+3 允（10 例；准确）** | — | 不含 YD |
- **YD 判定细节**：`if flag { idx = 0usize }`（初始 0、条件只赋 0 → 两路径 idx=0）→ `q=&mut *vec_get(sv.v, idx)` → `z2=6; *q=7`；R18=0、R19=0（均允）；**Rust E0506 z2**（verify task-75 同：`YD_const_idx0_write_z2_allow_manonly.rs` rc=1 E0506）；**R1 K4 同形（直接 v[0]）R18=1/R19=1 拒**；**R19 YC（idx=1）R19=1 拒**；故 YD 为**动态/常量解析路径下 vec_get 元素借用的兄弟根写漏拒**（IR-63 族；R19 报告 §3/§6“安全顺序写”不成立；R1 已更正 sibling 根写旧 allow 为过宽 FN）。YD 未入 R19 测试，故 3+3 通过不覆盖该残留。**IR-63 不关闭**。
- R19 报告其余：YC 保守（写任一元素根拒）；元素基快照扫描期（后续 push 不回溯）；match/元组/结构体解构/`if` 表达式/`&&mut` 不支持；GAP-03 等——已记录；YD 不属“边界保守”，而是应拒未拒。

## 2. 范围/门/CI/回填/测试

| 项 | 核验 | 判定 |
|---|---|---|
| 提交 | `aa2cdc55`（B7-R19/40）；`crates/l-borrow/src/check.rs`+`crates/lanc/tests/borrow_soundness.rs`；无其它 crates/Cargo/check.ps1/ci.yml；无 C+4/C+3/C+2/优化/候选树 | ✓ |
| 测试 | 新增 `dynamic_vec_get_reborrow_container_mutation_rejected`（3 拒+3 允；拒 YA/YB/YC；允 YL/YM/YN）；borrow 88→**89**；总 1820→**1821**；checks 406；bins 129；诊断码 102；evidence OK（129/1825/6/1819/1821）；回归/clippy 通过；**YD 不在测试** | ✓（计数）/ 残留 |
| 门 | **08:54:09–09:13:13**（1144.4s；exit0；1821/0/6/146；QEMU 8/8；TOTAL 34/0；PASSED；evidence OK；docs Step PASS；孤儿 0）；窗口含 Lead/token-slim/docs WIP（非静默；记录） | ✓ |
| CI/回填 | run **`51700005618` success**（4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 ci；release 未触发）；回填 **`6ae72c4c`**（docs-only 7 文件/0 crates） | ✓ |
| 范围/边界 | 仅 R19；不碰 R20 WIP；C+4/C+3/C+2；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD | ✓ |

## 3. 判定 / 状态 / 待办

- **IR-63 保持 OPEN [P0]**：R19 部分修复（YA/YB/YC 3/3 拒；YL/YM/YN 允；R18 常量保持；R-12/回归；门/CI/回填/范围）；**YD 残留 FN**（R18/R19 允；Rust E0506；R1 K4/R19 YC 拒；R19 报告“安全顺序写”不成立）；**不给 v40**；R19 未 clean/待补；YD 属 IR-63 族（不新开 IR；报 Lead）；建议 R20 修（`&mut *vec_get` 兄弟根写与 R1 K4 对齐；常量/动态/非直线块）。
- **v39 保持**：**63 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/63；P2 4：IR-28/29/35/38；P1 0）**；P0 25（21 闭：IR-31/42/43/45/46/47 + IR-48..62；4 开）；P1 12；P2 26（17/2/3/4）；46+1+4+4+8=63；29FI 28/1；readiness 4/24；C+4 独立 4/24；B7 19/40=47.5%；R19 部分修复/未 clean；R20 WIP；R20–R40 恢复。
- **C+4/D193–D197/设计 26/27**：C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R19**）；C+5=A；C+3/C+2 不动；D193–D196 设计口径、D197 恢复仅记录；设计 26/27 不在本任务；不代签。
- **verify task-75**：`verify-b7-r19-ir63-repro-2026-12-25.json`（R18 基线 FN 3、R19 3/3 拒、4 允；`r19_allow4=true` 反映 R19 行为）；`verify-b7-r19-rust-results.json`：YA E0506、YB E0499、YC E0506、**YD E0506**、YL/YM/YN 0；与 P28 数据一致；**verify 未把 YD 判为残留（`allow4`）/未关闭**；P28 以 Rust/R1 K4/YC 判 YD 残留 FN；建议 verify/docs 口径与 P28 对齐；不代签。
- **待 Lead**：IR-63 OPEN（R19 部分；YD 残留）；v40 暂不成立；安排 R20 补 YD（或明确 YD 口径并解释 R1 K4/Rust/YC 矛盾）；R19 报告/verify `allow4` 记录更正；v39 同步（`independent_commit`=P28）；R20+ P29 另派；docs task-76；verify task-75 最终；R20 WIP 未触碰；无发布/P0 不 waiver/L2。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P28；task-74）：**IR-63 保持 OPEN [P0]**（R19 部分修复：YA/YB/YC 拒；YL/YM/YN 允；R18 常量保持；R-12 11/11；R23–R28 回归；门/CI/回填/范围；**YD 残留 FN**：R18/R19 允、Rust E0506、R1 K4/R19 YC 拒；R19 报告“安全顺序写”不成立；YD 不在测试）；**不给 v40**；v39 保持 63/CLOSED 46/OPEN 8（P0 4：IR-01/02/03/63；P2 4；P1 0）；P0 25（21 闭/4 开）；B7 19/40=47.5%；R19 部分修复/未 clean；R20 WIP 未触碰；C+4 冻结/D178（不含 R23–R28/B7 R1–R19）；C+5=A；D193–D197 仅记录；设计 26/27 不在本任务；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L 未通过；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38/63。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4；**R20 WIP/锁未触碰**（仅临时 worktree `aa2cdc55` 独立构建与 `%TEMP%` 探针输出）；未跑全量门/QEMU/VM（临时构建按 task 授权）；不代签/不发布/P0 不 waiver/L2。
