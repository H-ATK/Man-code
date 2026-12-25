# HANDOFF — 当前状态（2026-12-25 23:0x；B8 R1–R40 重启）

> **用户指示（本轮）**：「先清除后台准备好的待发送目标轮次。然后重新开40轮并每轮结束后自动继续下一轮。就是说重新从第一轮开始跑。跑40轮。继续」→ **B7 归档（R1–R29 收口，29/40；R30–R40 未跑）**；**B8 R1–R40 从第一轮开始、每轮自动继续**；scheduled tasks 0（已核）；**用户 22:4x 暂停令解除（B8 恢复；Lead 记录 D 决策）**；B8 台账 `docs/l9.5/mainline-40-rounds-2026-12-25-b8.md`。

## B8 当前
- **B8 1/40=2.5%（R1 自测完成；门/CI 待回填）**（起始 HEAD `2acacf4b`）；R1：**新 P0 候选 IR-73——`&mut` 引用参数多实参别名未检**（R1 `two(a,a)`、P16 `apply_mut` 内 `f(a,a)`；旧允 FN；rustc E0499）；修：`facts.is_empty()` 早退放宽到无 Ref/Fn/Closure 局部/参数 + Call 参数 direct/read（直接引用参数合成条目、`*a` 读、direct+读两阶段豁免）；R1/P16 拒；T2/T3/T4 拒；R3 `take(a,*a)`、T1 `sh2(a,*a)`（旧 FP）、R4 `sh(a,a)`、R10 `two(a,b)`、P15 `apply_sh` 内 `f(r,r)` 允；新测试 `ref_param_call_alias_rejected`（4 拒+4 允）；`borrow_soundness` 100；总测试 1832；R-12 11/11；示例 19 正确；17 套件全绿；checks 406 不变；clippy 通过；**IR-73 候选（`d8227738` 门 937.3s/1832/CI `51802269662` success + `99f4a573` 回填 CI `51804273604` success；待 Lead 登记/P30）**；**R29 残留已收**；**门尝试1 通过 `22:49:05–23:04:50`（937.3s；1832/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `d8227738`；窗内无提交）**；**B8-R1 CI `51802269662` success（4/4）+ 回填 `99f4a573` CI `51804273604` success（4/4）；B8-R1 CI/回填完成**；**B8-R1 未 clean/未独立复核**；R2 待。
- 状态：**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）候选**；IR-73 候选（B8-R1）待 Lead 登记/P30；R24–R28 批待 P30；不预判 v44；无发布/P0 不 waiver/L2；Gate-L 未过；1.0 未完成。
- **B7 归档**：R1–R29 收口；R29 `8275d8d7`+回填 `2acacf4b`（R27 近似修正）；R28 `16162997`+`5e81e9d2`；R27 `3ac30fc1`+`ca367533`；R26 `f2c2bc48`+`7a6c7436`；R25 `d8245cf9`+`599c05a4`；R24 `b5a4e039`+`ecf36a01`+`d3a95651`；R20–R23 见 B7 台账；R24–R28 批待 P30（task-82/83/84）；B7 未 clean/未独立复核；R30–R40 未跑。
- 其他线：P29 `bfd6d234` 落库（D214；R19–R23 收口）；verify task-78 R19–R23 已核；docs task-84 R23 批 `a4a82100`/`fa028816`；repair task-63 `202c1efe`；设计 26/27 v0.1；C+4 冻结/C+5=A；D180/GAP-35；D185/D186；无发布/P0 不 waiver/L2；Gate-L 未过；1.0 未完成。

- **Goal 状态（需用户）**：旧 goal `goal-02990ad0…` 在 22:4x 暂停；本轮已按用户指令 edit 为 B8（maxGoalRounds 68；roundsStarted 28→预算 40 轮），但 `update_goal resume` 被系统拒绝（**模型不能 resume paused goal；需用户在 GUI 点恢复/恢复 continue**）；B8-R1 已完成；恢复后自动进入 R2–R40；若 GUI 不恢复，用户再发「继续」即可。
## 恢复任务
1. **mainline**：**B8 R1–R40**（本轮从 R1 重新开始、每轮自动继续）；B8-R1 进行中；新 P0 候选报 Lead 登记；R24–R28 批 P30 待派；不预判 v44。
2. docs/verify/independent/repair：按 Lead 批次（R24–R28 P30、docs R24 批等）；不代签/不关单。

> 旧 B7 逐轮细节见 `docs/l9.5/mainline-40-rounds-2026-12-24-b7.md` 与 git 历史；本文件只留当前 B8 状态。
