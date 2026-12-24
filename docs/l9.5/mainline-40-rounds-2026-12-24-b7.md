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
| B7-R1 | 2026-12-24 深夜 | **新发现 P0（IR-48 候选，待 Lead/independent 登记）：元素借用保活整个聚合——兄弟元素根写拒**——`vec_push(sv.v,&mut z1); vec_push(sv.v,&mut z2); q=&mut *sv.v[1]; z1=5` 旧 exit 0（FN；rustc 拒）；q 在 [0] 写 z2、共享 q、元素替换后 q(elem1) 写 z1、数组/嵌套/多字段同族；旧 10 个 sibling-allow 测试改 rej；修：祖先链保活（仅活跃命名持有者事实的 ancestors）+ 元素槽按旧基 root 杀旧事实；写兄弟根拒、旧 z 允、读兄弟/q 死后允；`borrow_soundness` 70→**71**（+1 测试 5 拒+2 允）；总测试 1803；**IR-47 CLOSED（P26 80d14220；v36）**；D178 C+4 冻结；D179/D180 范围；B7-R1 不进 C+4；GAP-03 仍 OPEN | 见 `ir-48-r1-sibling-element-borrow-2026-12-24.md`；**全量门尝试1失败（clippy unused `acc`）→ 修复 → 尝试2 通过 `22:09:36–22:23:46`（850.2s；1803/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34）** | ✅ 门绿；B7-R1 CI 待回填 | 本提交 |
| B7-R2–R40 | — | 待续（每轮自动继续） | — | — | — |

## 规则（每轮）
1. 一个可验证 Gate-L 主线增量（P0 优先；或 IR 复核收口/回归）；`crates/l-borrow`/`crates/lanc` 测试；
2. 证据 doc + P-xxx + 21 § + B7 台账 + 17/三环 + HANDOFF + manifest（保留 Lead 字段）；
3. `clippy -D warnings`、全部回归套件、`evidence -Update/-CheckOnly`、全量门（`scripts\check.cmd`；QEMU 8/8）、提交/push、CI（仅 `ci`）等待+回填；
4. 不发布/不改 C+4/C+3/C+2/不恢复优化/不 waive P0；轮末清孤儿、释放锁。

## B7-R1（2026-12-24 深夜）— 新发现 P0（IR-48 候选）：元素借用保活整个聚合——兄弟元素根写拒
- **触发**：B7 首轮边界探测；R28 `110b9d2b` 代码：`vec_push(sv.v,&mut z1); vec_push(sv.v,&mut z2); q=&mut *sv.v[1]; z1=5` exit 0（FN；rustc 拒）；K4/K5/B7/C2、数组/嵌套/多字段同族；旧 10 个 allow 测试（b6r2/5/6/7/8 split_write_other 等）为过宽 FN；IR 编号待 Lead/independent 登记（暂记 IR-48 候选）；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**。
- **修**：① NLL 三处 retain 祖先链保活（`anc_live` = 自身活跃命名持有者事实的 `ancestors`；tmp/pending 不计）；② 扫描期 `slot_old_roots[(bi,si)]` + 运行期槽替换按旧基 root 杀旧事实（旧 z 允；push 事实 holder_path 为空）；③ 10 个 sibling-allow 用例改 rej + R2/R5/R8 文档注记；新测试 5 拒+2 允。
- **验证**：`borrow_soundness` 71/71（70→71）；总测试 1803；R-12 **11/11**（binary sha `6C7C23B0…`）；示例 19 正确；全部回归套件 + `checks vec_` 38 全过；`clippy` 通过；`evidence -Update` 129/1807/6/1801/1803、`-CheckOnly` OK（B2 71/checks 406 同步）。
- **行为变更（诚实）**：R2/R5/R6/R7/R8 的 10 个 sibling-allow 用例由 allow 改 rej（rustc 拒；旧 allow 属过宽 FN）；测试名保留历史并加注；**待 Lead/independent 复核口径**。
- **状态**：**新 P0（IR-48 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；IR-47 CLOSED（P26）；**D178：C+4 冻结留档；暂不做 C+5；R23–R28/B7-R1 不进 C+4**；**D179/D180：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载再安装（GAP-35）**；C+3/C+2 未动；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；L2。
- **文档/证据**：`ir-48-r1-sibling-element-borrow-2026-12-24.md`、P-194、21 §430、B7 台账 R1、17/三环 R1、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**尝试1 失败（工作区 `cargo clippy --all-targets -- -D warnings`：`borrow_soundness.rs` 里 `index_expr_const_propagation_keeps_element_loan` 的 `acc` 闭包在 sibling-allow 用例全部改 rej 后未使用 → `-D unused-variables`；已移除该闭包）**；**尝试2 通过：`22:09:36–22:23:46`（850.2s ≈14.2min；exit 0；1803 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `ca632b11`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R1 只跑 CI。
