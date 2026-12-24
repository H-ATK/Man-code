# 主线 B7 批次：40 轮（2026-12-24 21:5x 重启，B6 中止于 R28/40 历史保留）

> **触发（用户 2026-12-24 21:5x）**：「先清除后台准备好的待发送目标轮次。然后重新开40轮并每轮结束后自动继续下一轮。就是说重新从第一轮开始跑。跑40轮。继续」
> **口径**：① 已清除后台待发送目标（scheduled tasks **0 项**；无运行中/待发送后台 job）；**B6 批次中止于 R28/40**（clean 收口：`110b9d2b` + 回填 `2876e8a7`；门 834.9s/1802/0/6/146+QEMU 8/8；CI `51592276033` success；B6 R29–R40 不再继续；B6 台账/提交/证据/IR-47 待复核历史保留；`docs/l9.5/mainline-40-rounds-2026-12-23-b6.md`）；② **新一批 B7 R1–R40**（**B7 新 goal `goal-02990ad0-05e1-4b34-95b7-762e6b2abd6e`（active；roundsStarted=0；maxGoalRounds=40 → B7-R1 = goal round 1/40）**；旧 B6 goal 已归档 complete）；从当前 main HEAD（`87bd1e6b`）起，每轮一个可验证 Gate-L 主线增量 + 测试/证据/文档/状态/交接/提交推送/孤儿清理；每轮结束自动进入下一轮（共 40 轮）；③ 规则不变：不新增 Gate/语法；P0 不 waiver；L2；发布冻结（D121–D138；`release.yml` 已停 `56b9f52b`；无 Release/dev-latest）；C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；D178 暂不做 C+5）；C+3/C+2 未动；R20 HOLD；D179/D180 范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；更新安装=先卸载再安装；GAP-35 OPEN）；D184–D186 白帽工具为 Pure 可选组件（不列入 1.0/BOMB、不阻塞；未实施）；IR-47 [P0] OPEN/v35（R28 修复待 P26/verify 复核；不自行关闭）；④ 只提交自己文件（`git commit --only`）、共享文件写前抢 `ai-write.lock`、同一时间只一个全量门、轮末清孤儿；⑤ 40 轮跑完自停并写摘要。

## 基线（B7-R0；2026-12-24 21:5x）
- B7 goal：`goal-02990ad0-05e1-4b34-95b7-762e6b2abd6e`（active/armed；roundsStarted=0；maxGoalRounds=40）。
- HEAD `4ce4a39e`（B7 启动文档提交；基于 `87bd1e6b`）；B6 收口 `110b9d2b` + 回填 `2876e8a7`。
- 测试：**1802**（`borrow_soundness` 70；snapshot 1806/6/1800/1802）；`checks` 406；bins 129；诊断码 102；证据 TOTAL 34/34。
- 发现：v35 **47 发现 / CLOSED_BY_REVIEW 30 / OPEN 8**（P0 4：IR-01/02/03/47；P2 4：IR-28/29/35/38）；IR-43/44/45/46 CLOSED_BY_REVIEW。
- 开放：GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；C+4 冻结/C+5=A；29FI 28/1；readiness 4/24。
- 未提交/待跟进：IR-47 的 P26/verify 复核；docs 同步；Lead WIP 不碰。

## 轮次表（B7 R1–R40）
| 轮 | 日期 | 增量（Gate-L） | 证据 | 门 | 提交 |
|---|---|---|---|---|---|
| B7-R1 | 2026-12-24 晚 | 待续（GAP-03 余项/IR-47 待复核后收口 → GL-11c → …） | — | — | — |
| B7-R2–R40 | — | 待续（每轮自动继续） | — | — | — |

## 规则（每轮）
1. 一个可验证 Gate-L 主线增量（P0 优先；或 IR 复核收口/回归）；`crates/l-borrow`/`crates/lanc` 测试；
2. 证据 doc + P-xxx + 21 § + B7 台账 + 17/三环 + HANDOFF + manifest（保留 Lead 字段）；
3. `clippy -D warnings`、全部回归套件、`evidence -Update/-CheckOnly`、全量门（`scripts\check.cmd`；QEMU 8/8）、提交/push、CI（仅 `ci`）等待+回填；
4. 不发布/不改 C+4/C+3/C+2/不恢复优化/不 waive P0；轮末清孤儿、释放锁。
