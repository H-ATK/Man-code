# B9 R20–R40 续跑与 R20 恢复预案（Lead 计划；2026-12-27 06:4x）

> 状态：**计划稿**；不是收口/验收证据。当前 **B9 19/40**（R1–R19 收口；R11–R19 复核+verify 已核）；**B9-R20 WIP 未收口/疑似停顿**；P34 interim 2A `10f41ab7`（R11–R19，9/10，非终稿）；P34 终稿（10/10）只待 R20；v55 不变；GAP-35 OPEN；不预判 v56；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。

## 1. 当前事实（截至 2026-12-27 06:39）
- R20 最后产物：`%TEMP%\b9r20-r12.json`（05:53:43）；`crates/lanc/tests/borrow_soundness.rs` WIP（mtime 05:52:56）；lock `ai-write.lock` mtime 05:51:37（owner `mainline B9-R20 write sibling`）；06:22–06:39 多次核查无 cargo/rustc/qemu/lanc/check 进程；无 R20 fix/报告/回填/CI/门产物；HEAD `ad27129a`。
- **R20 WIP 观察（只读 diff；未触碰）**：工作树仅 `crates/lanc/tests/borrow_soundness.rs` +85 行——新增 `nested_sibling_probe_bank_r20` 测试（测试库/边界矩阵；注释称“无代码改动；rustc 对照全部一致”）：深读/自读/跨元素/跨数组/w×arr + 写兄弟区；同叶写/跨元素同叶写保持拒（Rust E0506）；**本轮未发现新 FP**。该测试未提交；R20 尚未收口/门/CI/回填/复核；恢复后主线需按实际提交测试并完成门/CI/回填（若仅测试矩阵锁定，不得写成新行为修复）。
- 已入库证据：R16–R19 verify `3bb9b12a`（26/26、26/26、26/26、24/24；borrow 146–149；R-12 11/11；无新 IR/FN）；R17 过宽更正（D274）；P34g 2A `686afbcb`；P34 interim 2A `10f41ab7`；docs interim `8240b81c`；task-105 hold；P34a–P34i 入库。
- **R20 未收口/未复核；不写 R20 结果**。

## 2. 恢复前置（用户/主线）
- 需用户**重启/催 external 主线**（Lead 不写 Man 代码、不抢门、不能驱动 external 主线）；或用户明确暂停 B9。
- 主线恢复后先做 R20 收口：确认 WIP `borrow_soundness.rs` 与 `lower.rs`/borrow 的最终范围 → 补 R20 测试 → `scripts\check.cmd` → CI → 回填 → 报告；新 P0 候选先报 Lead 登记，不自行关闭。

## 3. R20 收口检查表（恢复后）
1. **范围**：`l-mir/src/lower.rs`+borrow（以实际为准）；R20 修复点/保持拒项/探针更正写明；无新 FN/IR（若有候选先报 Lead）。
2. **测试/证据**：新增测试计数；`borrow_soundness` 总数；R-12 11/11；borrow 计数；`scripts\check.cmd` 门结果（时间/计数/QEMU）。
3. **CI/回填**：CI success 4/4（记录 run id/attempt）；回填 docs-only；AGENTS 回填哈希修正；B9 台账 20/40。
4. **review/verify**：independent P34j（R20 复核）；verify R20（P34 verify 批次续；R16–R19 已核）。
5. **P34 收口**：R20+verify 齐后 independent 出 **P34 终稿（R11–R20，10/10）**；Lead 登记 D-decision、更新 manifest/AGENTS/HANDOFF/台账；P34 收口后才进入 P35。
6. **docs**：task-105 同任务补 R20 收口/P34j/verify R20/P34 终稿；不写未到事实。
7. **R21 启动**：R20 收口+review/verify 齐后，主线继续 R21（P35=B9 R21–R30 首轮）。

## 4. 批次计划（待 R20 收口后按实际调整）
| 批次 | 轮次 | 复核/verify | docs | 备注 |
|---|---|---|---|---|
| P34 | B9 R11–R20 | R11–R19 已核；R20 待 | task-105 续 | R20 收口+P34 终稿（10/10）后归档 |
| P35 | B9 R21–R30（10 轮） | 每 5–10 轮或批；independent/verify 分轮+批次 | 新 docs task（待建） | R20 收口后启动；不预判新 IR/FN |
| P36 | B9 R31–R40（10 轮） | 同上 | 同上 | 至 B9 40/40；仍非 Gate-L/1.0 完成 |

- 每轮：fix + tests + 门 + CI + 回填 + 报告；新 P0 候选先报 Lead 登记；mainline 唯一 core writer。
- 复核/verify 按批（每 5–10 轮或批次）；docs 按批；不逐轮重建状态。
- 边界：不发布/P0 不 waiver/L2；C+4 冻结/C+5=A；GAP-35 OPEN；B8 归档 29/40；B7 29/40；Gate-L NOT PASSED；1.0 未完成。

## 5. 阻塞/停止条件
- R20 长期无 fix/报告/回填/门产物且无主线进程/锁未释放 → Lead 在 goal 连续 3 轮后标 **blocked**（本轮为第 1 轮；已通知用户重启/催主线）。
- 用户决定/真实阻塞/证据或门失败 → 停止并报告；不代签、不发布、不 waiver。
- R20 恢复后按 §3–§4 自动继续 R21–R40；到 B9 40/40 仍需 Gate-L/1.0 其他门与用户决定，**不将 B9 40/40 写成 Gate-L/1.0 完成**。

## 6. 联系/入口
- 台账：`docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；决策：`设计文档/19`（D267–D277）；P34 interim：`docs/l9.5/independent-review-p34-interim-r11-r19-2026-12-27.md`；verify 批次：`docs/l9.5/verify-b9-r16-r19-2026-12-27.md`；R20 报告（待）：`docs/l9.5/b9-r20-*.md`。
