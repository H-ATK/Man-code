# B18 接棒简报（Lead 准备；B17 40/40 收口后启用）

> **状态**：**已启用（2026-12-29 00:32；D431）**：B17 40/40 终稿 `cfc68bc3` 已验收；Lead 已派 DSH subagent **`b18-mainline`** 开 B18 R1–R40（唯一 core writer；B17 已停手）。

## 交接条件（Lead 先核）
1. B17 到 **40/40** 且终稿（`b17-final-2026-12-29.md` 或等价）/台账/证据齐全；B17 clean 口径如实（未跑全量门/CI 未 4/4 不称 clean）。
2. B17 收口后主线停顿、不自动开 B18（D423；Lead 统一派新 AI）；确认无并行 core writer/锁空闲。
3. Lead 记录 B17 终稿验收/交接决定后，才派新 AI。

## 新 AI 的角色与入口
- 角色：**B18 R1–R40 唯一 core writer**（接 B17/B16 进度；不是原主线会话）。
- 必读：`AGENTS.md`、`HANDOFF.md`、`status/manifest.json`、`设计文档/19` 最近 D 记录、`docs/l9.5/b17-final-*`、`docs/l9.5/mainline-40-rounds-2026-12-29-b17.md`、B16 台账（6/40 暂停）、B15 终稿。
- 起点：**B17 终稿 `cfc68bc3`（`docs/l9.5/b17-final-2026-12-29.md`；B17 40/40；tests 2070；miscompile 144/144；矩阵 129；borrow 179；R-12 11/11；CI 28 success/9 in_progress；clean 0/40）；B18 从 GL-11j/GAP-25 批 128 续**；不得改 B17 已收口证据/历史；不得碰 B17/B16 归档。
- 范围：接续 **GL-11j/GAP-25 批（B17 到批 90+；B18 从下一批继续）** 与 **GL-04c M1 剩余/收口**（B15 终稿：M1 §9-2/§9-4 已关；M1 未达退出标准；SL-2 一般 borrow、性能数字等按 Lead/台账）；不得自行扩大为 GL-04c M2/编辑器等未授权范围；不新开 IR/P0 族（新 P0 候选先报 Lead）。

## 每轮硬规则（沿用 AGENTS/19）
- 单轮单提交+push（每轮一次；code/fix 不 skip CI；docs-only 才 `[skip ci]`）；更新 B18 台账/报告/探针/矩阵/evidence；不称 clean/安全；不预判 v57。
- 每轮保留：测试、定向预检、全量门/CI/回填（锁窗口协调）、R-12/borrow/回归；门/CI 未满足不称 clean；新发现/P0 候选报 Lead；IR-83 同族残留/FP 按授权登记，不自行关闭 IR。
- 无付费（D367；公开仓/本地/$0；任何可能计费先停报）；不发布/不 tag/不改 1.0/BOMB；P0 不 waiver；L2；不切私仓/不外传。
- 工作流同 B17 主线：每轮更新 B18 台账/报告/探针/矩阵/evidence/AGENTS/HANDOFF/manifest（B18 当前态；保留 Lead D423/D428 关键行）；**`设计文档/19` Lead 决策记录由 Lead 追加，不改历史 D**；遇到 Lead 文件冲突以 Lead D 记录为准。
- 不修改 D398/GL-01 当前边界结论（待用户）；GL-04c 不自动关闭；GL-05/06 0/2 不宣称完成。
- 遇到真实阻塞/需要用户决定 → 停报 Lead；**B18 40/40 收口后停手报 Lead（由 Lead 决定下一批，不自行开 B19；用户 21:53 明确每 40 轮由 Lead 重新派 AI 接班）**。

## B17 基线（Lead 在派工时补填）
- B17 终稿 commit：`cfc68bc3`（00:24；`b17-final-2026-12-29.md`）；B17 40/40；**tests 2070、miscompile 144/144、矩阵 129、borrow 179、R-12 11/11；R1–R40（GL-11j 批 90–127；P-462 修复 R35 `c2f4d960`；39 探针目录/349 `.man`）**；**clean 0/40**（全量门未跑：锁 busy；不追溯）；CI：**28 轮 success、9 轮 in_progress（R30/R32–R39）**；P-462 = FIXED-待独立复核（D429 P1；未新开 IR/P0；不关 IR-83）；未回填 CI：B17 R30/R32–R39（B18 可回填）；已知风险：锁旧句柄占用（D407 先例）、B17 R11/R12/R22 att1 failure 保留（att2 success）、B17-R9 P-462 已修待复核；**GL-04c M1 §9-7 verify/independent/全量门/CI 4/4 未完成→M1 未达退出；SL-2 一般 borrow P-384 待 Lead；GL-11j/GAP-25 仍开**。

## 派工方式（Lead）
- 用 DSH `subagent`（deepseek-official；连接器 agents 未安装/未启用；不启用/不付费），prompt=self-contained：角色、B17 终稿/台账路径、范围、每轮规则、报 Lead 机制、B18 台账/报告要求；启动后 Lead 监控/验收/并行 verify；B18 40/40 后按用户连续制/再交接（不因 40 轮停）。
