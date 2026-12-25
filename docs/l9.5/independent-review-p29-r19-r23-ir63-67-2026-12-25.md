# 独立评审 P29：B7 R19 YD 复检 + R20–R23/IR-63..67 批次复核——**IR-63/64/65/66/67 → CLOSED_BY_REVIEW**；v43 67/OPEN 7（P0 3；P2 4）（2026-12-25 17:4x–18:3x）

> 角色：独立评审 AI `independent-review`（task-77；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D206 恢复；D212 Lead 决策 **P29 按 R19–R23 五轮批收口（不等 R24；R24–R28 另派 P30）**；R19 YD 复检 + R20/IR-64 + R21/IR-65 + R22/IR-66 + R23/IR-67 复核均通过；R22 CI 最终（attempt1 P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success 4/4；回填 `97328c74`）；R23 CI `51768314744` success/回填 `1866879a`；R23 门 969.2s/1825。
> **结论（P29；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-63/IR-64/IR-65/IR-66/IR-67 → CLOSED_BY_REVIEW [P0]**；**v43：67 发现；CLOSED_BY_REVIEW 51；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 52（51+1 CWL）；**P0 总 29（26 闭：IR-31/42/43/45/46/47 + IR-48..62 + IR-63..67；3 开）**；P1 12；P2 26（17/2/3/4）；51+1+4+4+7=67；**B7 23/40=57.5%**；R24 仅 check.rs WIP（未提交/无报告/未审；**不属 P29**）；R24–R28 → P30；不预判 v44。
> - **R19 YD 复检（R18→R19→R20）**：YD（`idx` 条件恒 0；非直线块；`q=&mut *vec_get(sv.v,idx); z2=6; *q=7`）R18=0、R19=0（FN）→ **R20=1 拒**；`b7r20_yd_straight_const0` R19=0→R20=1；`cond0_nonstraight`/`nonstraight_const0` R19=1→R20=1；R19 残留 `other_elem_write` R19=0→R20=1；**R1 K4/YC R20=1**；YD×3 均拒；YL/YM/YN 允；**Rust E0506**；R19 报告/verify `allow4` 口径更正（P28/D198/D200/D202）；IR-63（R19 部分修复 + R20 补 YD）通过。
> - **R20/IR-64**：F1/F3/F4/G4/G6/G8 R19=0→R20=1（Rust E0506/E0499）；**G7 补测 R19=0→R20=1（Rust E0499）**；**G5 R18/R19/R20 均拒 → 回归非新 FN**；allow G1/G2/G3/H1/H3 允；R19 YD 已修；测试 **实际 10 拒+5 允**（非 9+5；含 G5+YD×3；G7 不在测试）；borrow 90/总 1822；R1–R18 152 探针 R19→R20 0 diff；R-12 11/11；门 991.7s/1822；CI `51723172241` success；回填 `cfa85843`；IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8。
> - **R21/IR-65**：N3/M1/M4/M3 R20=0→R21=1（Rust E0506/E0499）；N6/N7 同修（verify 补测；未入测试）；N5 R20/R21 拒；M5/M7/M10/M11 允（**M5 Rust E0502**，Man 只读元数据；M7/M10/M11 Rust 允）；测试 4+4；borrow 91/总 1823；R20/R1–R18 探针 R20→R21 0 diff；R-12 11/11；门 902.3s/1823；CI `51727863991` success；回填并入 R22/`78ec2668`；IR-65 真新 FN=N3/M1/M4/M3（+N6/N7）。
> - **R22/IR-66**：Q2g/Q2k R21=0→R22=1（Rust E0506）；Q2b/Q2o 回归（R21/R22 均拒）；Q2e/Q2p/Q2n/Q2 允；测试 4+4（2 新 FN+2 回归）；borrow 92/总 1824；R21 探针 R21→R22 0 diff；`r22_direct_*` 6 探针 R20/R21/R22 行为一致（无新残留）；R-12 11/11；R23–R28 回归；门 1088.0s/1824；**CI attempt1 `51735550568` failure = P-18 偶发（`manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`；R20/R21 同测试绿；R22 仅 l-borrow+borrow_soundness；非 R22 回归证据）**；**重跑 `78ec2668` run `51736958315` success 4/4（linux-full 绿；仅 ci）**；回填 `97328c74` docs-only 8 文件；R22 CI/回填完成；IR-66 真新 FN=Q2g/Q2k（Q2b/Q2o 回归；Q2j or-pattern 解析不支持；Q2o Rust E0506 非 E0502）。
> - **R23/IR-67**：R1f/R2c/R2d R22=0→R23=1（Rust E0506）；R2b 回归（E0499）；R1b/R2e/R2f/R7 允（Rust 0）；R9/R10 保守拒（R10 Rust rc0 隐式重借用；Man 保守；verify 记）；测试 4+4（3 新 FN+1 回归）；borrow 93/总 1825；R22/R21/R1–R18 探针 R22→R23 0 diff；`r23_cond_*` 9 探针 R22/R23 一致（无新残留）；R-12 11/11；R23–R28 回归；门 969.2s/1825；CI `51768314744` success 4/4；回填 `1866879a`；IR-67 真新 FN=R1f/R2c/R2d。
> - **R24–R28 不属 P29**：R24 仅 check.rs WIP（锁 18:25:35；未提交/无报告/未审；未触碰）；R24–R28 → P30；不预判 v44；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R23**）；C+5=A；C+3/C+2 不动；D193–D212 仅记录；设计 26/27 不在本任务；verify task-78 对齐（R19 YD/R20–R23；R24 待；不代签）；docs R23 批 `fa028816`/v42 快照；R24 批更新 v43；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。

## 1. R19 YD 复检（R18→R19→R20）

| 用例 | 场景 | R18 | R19 | R20 | Rust 1.100.1 |
|---|---|---|---|---|---|
| YD（P28 残留） | idx 条件恒 0（非直线块）→ q 后写兄弟根 z2 | 允 | 允（FN） | **拒** | E0506（z2） |
| `b7r20_yd_straight_const0` | 直线 const0 写 z2 | 允 | 允（FN） | **拒** | E0506 |
| `b7r20_yd_cond0_nonstraight` | 条件恒 0（非直线块） | 允 | 拒 | **拒** | E0506 |
| `b7r20_yd_nonstraight_const0` | 非直线 const0 | 允 | 拒 | **拒** | E0506 |
| `b7r19_dyn_vec_get_reborrow_other_elem_write`（R19 残留） | idx 条件恒 0 写 z2 | 允 | 允（FN） | **拒** | E0506 |
| R1 K4 | 直接 `&mut *sv.v[0]` 写 z2 | 拒 | 拒 | **拒** | E0506 |
| YC | idx 恒 1 写 z2 | 允 | 拒 | **拒** | E0506 |
| YL/YM/YN | 正常读写/其它 Vec/q 死后 push | 允 | 允 | **允** | 允 |
| R1–R18 152 / R19 探针 | 回归 | — | — | **0 diff（R19→R20）** | — |
- **R19 报告/verify `allow4` 更正**：P28（`92502d10`/D198）已指出 YD 应拒而非“安全顺序写”；R20 必做 YD；D202/verify 修正；R19 报告已更新；R20 报告 §3/§4 与 R20 实测一致（YD×3 拒）；R19 部分修复→R20 完成；**IR-63 YD 残留关闭**。
- R20 新测试 `mut_ref_param_container_element_borrow_rejected` 实际 **10 拒+5 允**（含 G5 回归+YD×3；≠9+5）；G7 不在测试（补测拒）；R20 报告 §4“9+5”计数误、§1 把 G5 列入旧 exit0 不准确（R18/R19 已拒）；D200/D202/docs 已更正。
- R20 报告 §3/§4 与 D200 更正：G5 回归；G7 补测；R20 真新 FN 7=F1/F3/F4/G4/G6/G7/G8；YD 属 IR-63。

## 2. R19–R23 范围/门/CI/回填/测试（总表）

| 轮 | fix commit | 范围（fix） | borrow/总测试 | 门 | CI | 回填 | 测试/新 FN/更正 |
|---|---|---|---|---|---|---|---|
| R19 | `aa2cdc55` | check.rs+borrow_soundness | 89/1821 | 1144.4s/1821/0/6/146+QEMU 8/8 | `51700005618` success | `6ae72c4c` docs-only | YD 残留在 R20；R19 部分 |
| R20 | `e59bfca9` | 同上（+208/-26） | 90/1822 | 991.7s/1822/0/6/146+QEMU 8/8 | `51723172241` success | `cfa85843` docs-only 8 文件 | **10+5**；YD×3；G5 回归；G7 补测；IR-63 完成/IR-64 |
| R21 | `52274c2c` | 同上（+51 check/+78 test） | 91/1823 | 902.3s/1823+QEMU 8/8 | `51727863991` success（4/4） | 并入 R22/`78ec2668` | 4+4；N6/N7 同修（未入测试）；M5 Rust E0502 |
| R22 | `f5dea3b0` | 同上 | 92/1824 | 1088.0s/1824+QEMU 8/8 | **attempt1 `51735550568` failure（P-18 偶发 manc audit）→ 重跑 `78ec2668` run `51736958315` success 4/4** | `97328c74` docs-only 8 文件 | 4+4（Q2g/Q2k 新；Q2b/Q2o 回归）；Q2j 解析不支持；Q2o Rust E0506 |
| R23 | `2f5aae87` | 同上（+254/-0） | 93/1825 | 969.2s/1825+QEMU 8/8 | `51768314744` success 4/4 | `1866879a` docs-only | 4+4（R1f/R2c/R2d 新；R2b 回归）；R9/R10 保守 |
- **范围**：R19–R23 fix 均仅 `crates/l-borrow/src/check.rs`+`crates/lanc/tests/borrow_soundness.rs`（R22 兼含 R21 CI 回填；R23 文档）；无其它 crates/诊断码/语法/C+4/C+3/C+2/优化；R24 WIP 未触碰。
- **CI 总**：R19–R23 均仅 `ci`（release 未触发；无 Release/dev-latest）；R22 attempt1 P-18 偶发（`manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`；R20/R21 绿；R22 只改 l-borrow+borrow_soundness）；重跑 `78ec2668` success 4/4；R23 CI success 4/4；R22 CI/回填完成。
- **测试/证据**：borrow 88→89→90→91→92→93；总 1820→1821→1822→1823→1824→1825；checks 406；bins 129；诊断码 102；R19–R23 回归/clippy/R-12/示例 19 通过；R20 10+5、R21/R22/R23 4+4；R21 N6/N7 额外变体同修；R22 `r22_direct_*`、R23 `r23_cond_*` 无新残留。
- **R-12**：R19 11/11、R20 11/11、R21 11/11、R22 11/11、R23 11/11（P29 复跑及各报告/verify 一致）。
- **回归**：R19–R23 报告/verify 回归全绿；P29 独立：R19→R20 0 diff（R1–R18 152+R19 探针）；R20→R21 0 diff；R21→R22 0 diff；R22→R23 0 diff；R23–R28 回归保持；R-12 11/11；B7 54/54（verify）；矩阵 45×R18–R22=225/225、55×R18–R23=330/330（verify）。

## 3. 更正/保守项（如实；不新开 IR）

- **R19**：YD 旧“安全顺序写”不成立（P28）；YD 应在 R20 拒；R19 `allow4` 更正；R19 测试 3+3 未含 YD（YD 属残留，不是测试通过）；R19 部分/未 clean → R20 补。
- **R20**：测试实际 10+5（非 9+5）；G5 回归（R18/R19/R20 均拒；非新 FN）；G7 不在测试（补测 R19=0→R20=1）；IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8；R20 报告 §1 把 G5 列入旧 exit0 不准确（§3 表正确）；YD 属 IR-63。
- **R21**：真新 FN 4=N3/M1/M4/M3；N6/N7 额外变体同修（未入测试；verify 补测）；N5 R20/R21 拒；**M5 Rust E0502**（Man 允许只读元数据；报告“rustc 允”更正；安全方向）；M7/M11 需 q 未用（Rust 允）；R21 测试 4+4；R22 报告/verify 对齐。
- **R22**：真新 FN 2=Q2g/Q2k；Q2b/Q2o 回归（非新 FN）；**Q2j or-pattern Man 解析不支持（E-PARSE-TOKEN 于 `|`）**；**Q2o Rust E0506**（报告写 E0502 更正）；测试 4+4；`r22_direct_*` 6 探针无新残留；CI P-18 偶发（attempt1 failure；重跑 success；非 R22 回归证据）。
- **R23**：真新 FN 3=R1f/R2c/R2d；R2b 回归（R22/R23 拒；E0499）；R9/R10 保持拒（R10 Rust rc0 隐式重借用；Man 保守）；测试 4+4；`r23_cond_*` 9 探针 R22/R23 一致；R23 报告“R1f/R2c/R2d 旧 FN + R2b 保持”与测试一致；R2b 非新 FN；R9/R10 保守非新 FN。
- **不新开 IR**：R19–R23 残留/保守均在既有 IR/报告/verify 范围；无未登记 P0；R19 YD 由 R20 关闭；IR-63/64/65/66/67 证据链完整。

## 4. 判定 / 状态 / 待办

- **IR-63 → CLOSED_BY_REVIEW**：R19 部分修复（YA/YB/YC；YL/YM/YN；R18 常量；R-12/回归；CI `51700005618`/回填 `6ae72c4c`）+ R20 补 YD（YD×3；R19 残留 YD；R1 K4/YC；Rust E0506；R20 测试 10+5；CI `51723172241`/回填 `cfa85843`）；R19 报告/allow4 更正；R19 部分→R20 完成。
- **IR-64 → CLOSED_BY_REVIEW**：R20 F1/F3/F4/G4/G6/G7/G8（G7 补测）；G5 回归；allow G1/G2/G3/H1/H3；Rust；测试 10+5；borrow 90/1822；R-12；回归；门/CI/回填；R20 更正（10+5/G5/G7）。
- **IR-65 → CLOSED_BY_REVIEW**：R21 N3/M1/M4/M3（+N6/N7）；N5；M5/M7/M10/M11 允；Rust（M5 E0502 更正）；测试 4+4；borrow 91/1823；R-12；回归；门/CI/回填（`78ec2668`）。
- **IR-66 → CLOSED_BY_REVIEW**：R22 Q2g/Q2k；Q2b/Q2o 回归；Q2j 解析不支持；Q2o Rust E0506；测试 4+4；borrow 92/1824；R-12；回归；门；CI 重跑 success（`51736958315`）/回填 `97328c74`。
- **IR-67 → CLOSED_BY_REVIEW**：R23 R1f/R2c/R2d；R2b 回归；R9/R10 保守；测试 4+4；borrow 93/1825；R-12；回归；门 969.2s；CI `51768314744` success/回填 `1866879a`。
- **v43**：**67 发现；CLOSED_BY_REVIEW 51；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 52（51+1）；P0 29（26 闭：IR-31/42/43/45/46/47 + IR-48..62 + IR-63..67；3 开）；P1 12；P2 26（17/2/3/4）；51+1+4+4+7=67；29FI 28/1；readiness 4/24；C+4 独立 4/24；B7 23/40=57.5%；R19–R23 收口；R24 WIP（未审）；R24–R28 → P30；C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R23）；C+5=A；C+3/C+2 不动；D193–D212 仅记录；设计 26/27 不在本任务；R20 HOLD；GAP-03/GL-11c/GAP-07/25 OPEN；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
- **verify task-78 对齐**：R19 YD/R20–R23（e7b5dd40/ab50b797/2a6682b5；D206–D210）；矩阵 330/330；R-12；B7 54/54；R24 待；不代签/不关闭；docs R23 批 `fa028816`（v42 快照）；R24 批更新 v43；docs 待 R24+；P30（R24–R28）新任务。
- **待 Lead**：v43 同步（CLOSED_BY_REVIEW 51；IR-63..67 CLOSED；P0 29/26；`independent_commit`=P29；R19–R23 收口；R24 WIP 未审；P30）；docs R24 批更新 v43；verify task-78 R24；R24–R28 P30 另派；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。

## 5. 签署与限制

- 本意见为独立评审 L2 只读复核（P29；task-77）：R19 YD 复检 + R20–R23/IR-63..67 批次复核；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW [P0]**；**v43 67/CLOSED 51+CWL1/FIXED4/PARTIAL4/OPEN 7（P0 3：IR-01/02/03；P2 4）；closed 52；P0 29/26 闭；B7 23/40=57.5%**；R19–R23 收口；R24 WIP 未审/未触碰（不属 P29）；R24–R28 → P30；不预判 v44；C+4 冻结/D178（不含 R23–R28/B7 R1–R23）；C+5=A；D193–D212 仅记录；设计 26/27 不在本任务；verify task-78 对齐（不代签）；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L 未通过；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/R24 WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R19–R23 独立 worktree/`%TEMP%`；R22 CI/重跑/回填以 GitHub/台账只读核验）；R24 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
