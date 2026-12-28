# B15-R36（B15 第三十六轮；docs-only 更正）——**CI 观察更正：R35 所记「Windows Tests 挂起 >2.5h」系时间基准误读；实际为正常 in_progress**（run 启动 12:42–13:12Z = 20:42–21:12 本地；查询 13:13Z = 21:13 本地，仅 1–31 分钟；基线 20–27min）；**无挂起证据；不称挂起/不称成功**；att1 failures 保留；B15 36/40——2026-12-29

> **状态（B15-R36，2026-12-29）**：**B15 第三十六轮**（docs-only 更正；B14 40/40 收口后 D413 连续制；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**GL-04c M1：§9-2 ✅ R7；§9-4 ✅ R8；仅剩 §9-7 verify+independent+全量门+CI 4/4**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 更正内容（撤回 R35 的「CI 挂起」判断）
- **R35（`docs/l9.5/b15-r35-loop-match-opt-levels-2026-12-29.md` §2、P-442、21 §677、R35 台账/17/三环/AGENTS/HANDOFF/manifest）曾记**：「Windows job `Tests` 步骤 >2.5h 未完成（挂起）；疑似 GitHub Windows runner 环境退化」。
- **更正**：该判断**错误**，根因是**时间基准误读**——把当时实际时钟（Asia/Shanghai **21:03–21:13**，UTC **13:03–13:13**）误当成 23:50–00:00；于是把「12:52Z 启动的 run」误算成 >2.5h。**实际**：
  - B15-R28 `83a5691f`：run/job 启动约 **12:42Z（20:42 本地）**；B15-R30 `1ac59bde`：12:52Z（20:52）；B15-R35 `69cf325b`：13:12Z（21:12）。
  - 查询时刻：**13:13:20Z = 21:13:20 本地**（python `datetime.now()` 实测）。
  - 因此各 run 启动仅 **1–31 分钟**；**基线 B15-R20–R24 Windows job 20–27 分钟（R24：QEMU 步 7min、Tests 9min、整 job 22min）**→ **完全在正常 in_progress 范围**。**无挂起证据。**
  - B15-R27 att2 QEMU 安装步骤 13:07:44Z（21:07:44 本地）起 → 查询时仅 ~6 分钟，**正常**。
- **仍然成立的部分**：B15-R25/R26/R27 **att1** failure 的 annotation 为 `QEMU not found at C:\Program Files\qemu after choco install`（Windows job；三 Linux job success；**非代码**）；已 `rerun-failed-jobs` → att2；**att1 failure 保留、不追溯、不称成功**；B15-R20 `d05d3c55` success（早前已确认）；R23/R24 success。
- **不成立的表述（撤回）**：「>2.5h 挂起」「Windows runner 环境退化」「Tests 卡死」「建议 timeout-minutes 为挂起应对」——**timout-minutes 建议仅作为一般性 CI 加固备选（不作为本轮挂起证据）**；本轮**未改 CI 工作流**（仍无 timeout）。
- **本轮无 CI 新回填**：R25/R26/R27 att2、R27/R29、B15-R28–R35 仍 in_progress（正常等待）；**不称成功**。

## 2. 记录/流程（避免再犯）
- **时间读数规则（新增）**：CI 判断前必须打印本地+UTC 时间并把 run 的 `created_at/started_at/updated_at` 与「当前时间」**同基准比较**；引用北京时间写「本地」；不得凭对话历史/系统时间假设推断当前时刻。
- **同轮系统 Time sampled**：`2026-12-28T21:13:23+08:00`（Asia/Shanghai）与 UTC 13:13 对照一致。
- **证据**：GitHub API `actions/runs`（`updated_at`）、`jobs`（`started_at`、steps `started_at`）、本机 `datetime.now()` 输出。
- **不登记 FN/P0**；IR-83 OPEN；不判 miscompile；不称 clean。

## 3. 数值（不变）
- tests **2023**；miscompile **97/97**；matrix **129 行**（summary r124–r152；MD 批 53–81）；const_static 23；borrow 179；R-12 11/11；evidence OK（**131/2027/6/2021/2023**）；BI `58cd568f…`；clippy 0；B15 探针目录 30 个（b15r2,3,4,5,9,11–35）共 **252 `.man`**（b15r4、b15r5 各 8，其余各 9；各带 README）。
- **tests → 2023**（R35 加 `b15_r35_loop_match_opt_levels` 1 个）；B14 终 1992 → +31。

## 4. 边界/下一步（B15-R37+）
- 回填 CI：R25/R26/R27 att2、R27/R29、R28–R35（等待完成；不轮询式忙等）。
- 锁窗口全量门（`scripts\check.cmd`；锁 busy → 未跑）；GL-11j 批 82+；SL-2 一般 borrow（待 Lead）；Lead/task-147 verify（§9-7）；23 章/文档同步；D398 待用户。
- 不称 M1 完成/安全/多核/clean；不关闭 GL-04c；不新开 IR/P0；不发布；不预判 v57。
