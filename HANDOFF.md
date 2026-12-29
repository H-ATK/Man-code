> **▶ 用户 21:41（D461）：同昨晚——00:00 起每 30 分钟检查（schedule `schedule-d726b8ac…`，至 12-30 15:30，32 次；之前不查）；主线仍在推（B23 R14+ 自动续）→ Lead 不动作；主线退完/停手且无活跃写手 → 核终稿后派新 DSH subagent 开 40 轮自动续，接手主线任务；后续接力 AI 退完同样续派；不称 clean；无付费。**

> **▶ 主线接回（B23 R15 起；D459/D460；2026-12-29）：外部主线 AI 唯一 core writer；**用户指令恢复（“重开40轮然后继续推。每轮结束后自动继续下一轮”）→ R14 起自动续轮**；B23 15/40（R15 批 339 两阶段提交 2PC；tests 2282；miscompile 356/356；探针 95 目录/855 `.man`；矩阵 r410）；B22 40/40 收口 `6303063d`（终稿 `b22-final-2026-12-29.md`）；B21 40/40 收口 `a4bbe524`（终稿 `b21-final-2026-12-29.md`）；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；不称 clean。**

> **▶ D460（12:09）：`b21-mainline` 已停手（B21 15/40；HEAD `1548e3c4`；R15 `67c9ac20`；tests 2202；miscompile 276/276；CI success 14；clean 0/15；无进程）→ 外部主线 AI 接回唯一 core writer；B21 不再接轮/不派 B22；Lead 停止派工；无付费；无双写。**

> **▶ 用户 12:03（D459）：“主线我还是让主线去推。现在推主线的ai让他这轮结束后就不用推了。”** `b21-mainline` 只完成 R15 后停手；不再 R16/批/不开 B22；**外部主线 AI 接回唯一 core writer**（勿双写）；Lead 停止派工；verify/independent inactive；不称 clean；无付费；不发布；P0 不 waiver。
> **▶ 用户 12:00 恢复（D458）**：轻量快跑（5 轮/批等）；实际仅完成 R15 单轮即按 D459 停手。
> **▶ D453（07:53）**：Lead 派 `b21-mainline` 开 B21 R1–R40（GL-11j/GAP-25 批 245+；接 B20 40/40 `c933bed3`）；B20 停手。
> **▶ D447/D431/D429/D428/D423/历史**：见 AGENTS.md 与 设计文档/19。

# HANDOFF — 当前状态（B21 16/40 **主线接回**；D459/D460；2026-12-29）

## 一句话
**用户 12:03（D459）：主线仍由主线 AI 推；`b21-mainline` R15（批 259）收尾即停手。B21 15/40 未完成；不 R16、不自行开 B22、不与外部主线双写。**
**B21 15/40**（Lead D453 派 `b21-mainline`；接 B20 40/40 `c933bed3`）：GL-11j/GAP-25 批 245–259（15 批 135 探针）；tests 2187→2202；miscompile 261→276/276；clean 0/15（锁 busy、全量门未跑；不称 clean）；B20 已收口；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成。

## 当前阶段（B21 停手）
- **停点**：B21 **15/40**（R15 批 259 URL 解析与查询串 收尾即停）；HEAD 本 R15 提交（parent `ad08aa3f`）；未完成、不再接轮次。
- 最新：R15（批 259；URL 解析与查询串）→ `b21-r15-url-parsing-query-string-opt-levels-2026-12-29.md`；`miscompile_probes` →276；tests →2202；矩阵 summary r330/批 259；P-627；21 §863；探针 15 目录/135 `.man`（B18+B19+B20+B21 累计 132 目录/1188 `.man`）。
- **未做**：R16–R40（轻量快跑批 2–6 未开始；R16–R19 仅本地 spec、未入仓）；R20/R30/R40 checkpoint 未做；R15 后未跑全量 checkpoint（最近 R10 271/0/899.52s）；CI R8–R15 待回填；全量门未跑。
- **B20 40/40 收口 `c933bed3`**（D452）；**B19 40/40 收口 `910f778f`**（D446）；**B18 40/40 收口 `4e70c0ec`**（D440）；**B17 40/40 收口 `cfc68bc3`**（D430）。
- **P-462**：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；FIXED（限定；D434）；不关 P-462/IR-83、不 waiver；未新开 IR/P0。
- **GL-04c M1**：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c；SL-2 一般 borrow（P-384）待 Lead；不碰 M2/多核。
- **锁**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/15；不称 clean。
- **CI（读数 local 12:07）**：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；**未全绿 → 不称 clean**。

## 门况（不变）
- Gate-L NOT_PASSED；Gate-E BLOCKED_BY_GATE_L；Gate-S BLOCKED_BY_GATE_E；1.0 未完成；无 Release/tag。
- GL-05/06/07 = 1/3（仅 GL-07 CLOSED F1）；GL-04a/GL-04c 未完成。
- GAP-03 2 / GAP-07 / GAP-25 / FP 2 / FP-STRUCT 1 / FN-DIFF 3 仍开；IR-83 [P0] OPEN；P0 不 waiver；L2；不称安全/多核。
- GL-01 glibc 边界（D398/D402/D403 待用户）：lanc=musl static-pie；完整工具链最低 glibc ≥2.38；Rocky 9.9 整体不通过；Rocky 10.3 当前 bundle PASS；D398 待用户；GL-01 未关；GL-10 未过。
- EFI/UEFI 仅可行性；Windows clean VM/UAC、真机、外部审计、发布、Gitee 付费 = 用户项。

## 下一步（B21 已停手；D459 回主线 AI）
0. **停手**：b21-mainline 不再接轮次；不 R16、不 B22、不新开 CI rerun/全量门/任务/构建；**外部主线 AI 接回唯一 core writer（勿双写）**；等 Lead/用户安排。
1. 外部主线接续：R16（批 260）起；B21 已入仓文件（R1–R15 探针/矩阵/台账/报告/证据）不改；CI R8–R15 回填；R20/R30/R40 全量 checkpoint；锁窗口全量门。
2. P-462 已 FIXED 限定（D434；不关 IR/GL-04c）；§9-7 verify（Lead）；SL-2 待 Lead；不关 GL-04c、不关 IR-83。
3. 新 P0 候选/用户项/真阻塞 → 停报 Lead；不称 clean。

## 成本
- 无付费；公开仓标准 runner / 本地 / $0（D367）；docs/state-only `[skip ci]`；code/fix 不 skip；无 Release/tag；只推 main。
- 历史/决策：`设计文档/19`（Lead 追加；B21 不改）、B20 终稿 `docs/l9.5/b20-final-2026-12-29.md`、B21 台账 `docs/l9.5/mainline-40-rounds-2026-12-29-b21.md`、B19 终稿、B18 终稿、git。
