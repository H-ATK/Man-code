# B21 接棒简报（Lead 准备；B20 40/40 后启用）

> **状态**：B20 40/40 已收口 `c933bed3`（`docs/l9.5/b20-final-2026-12-29.md`）；B20 AI `b20-mainline` 停手；B21 由 Lead 另派 DSH subagent `b21-mainline` 接续（GL-11j/GAP-25 批 245+）。

## 必读
`AGENTS.md`、`HANDOFF.md`、`status/manifest.json`、`设计文档/19` D431/D434/D440/D441/D444/D446/D447/D450/D451/D452、`docs/l9.5/b20-final-2026-12-29.md`、`docs/l9.5/mainline-40-rounds-2026-12-29-b20.md`。

## B20 基线
- B20 40/40：R1–R39 批 206–244（39 目录/351 `.man`）；R40 终稿；`b20r1–b20r39/`；tests **2187**；miscompile **261/261**（R10/R20/R30/R40 全量 232/242/252/261 passed；R40 868.89s）；矩阵 r315/批 244；P-573–P-612；全仓入套件 B18+B19+B20 117 目录/1053 例；GL-11j/GAP-25 仍开。
- **B20 clean 0/40**（全量门未跑：锁旧句柄；不追溯）；CI **29 success（R1–R29；R4 att2）**；**failure R37**（att1 windows DAP 时序 flake `dap_pause_during_step_in_into_long_call_then_continue`；dap.rs:16067；106 passed/1 failed；其余 3 job 绿）；R30–R36、R38–R39 in_progress；R40 skip；**B20-R37 免费 att2 rerun 待 Lead/verify 授权执行**；B19 CI 39 success/0 failure/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿（clean 0/40）。
- **台账重建风险**：B20 自报原 `ledger.json` 丢失，R40 已从 git 历史重建 R1–R40（须 verify/independent 核一致性）；B21 每轮务必保留台账/备份。
- limits（非错编译）：R16 E-MISSING-RETURN；R19 W-UNUSED-VARIABLE；R25 返回类型 `->` E-PARSE-TOKEN；R27 `@` 字面量占位；R31 `&mut [i64]` 游标；R34 CRC32/FNV 模拟；无新 IR/P0。
- M1 §9-7 未完成→不关 GL-04c；SL-2 P-384 待 Lead；GAP-07/GL-04d、GAP-03、GL-04a 未动；P-462 FIXED 限定（D434；不关 IR-83）；D398 待用户。

## B21 任务
- **B21 R1–R40**：从 **GL-11j/GAP-25 批 245+** 接续（B20 到批 244）；同 B18/B19/B20 每轮工作流：9 形×4 O 级 `b21rN/` 探针、新 `miscompile_probes::b21_rN_*`、矩阵/evidence/台账 `docs/l9.5/mainline-40-rounds-2026-12-29-b21.md`/报告；每轮单提交+push（含测试；docs-only 才 `[skip ci]`；code/fix 绝不 skip）；**push 前 `cargo fmt --check` + 定向测试**；CI 回填；锁窗口才 `scripts\check.cmd`；R10/R20/R30/R40 全量 checkpoint；**B21 40/40 收口后停手报 Lead（不自行开 B22）**。
- 不改 B17/B18/B19/B20 已收口历史；`设计文档/19` 不改（Lead 追加 D）；不关 GL-04c/IR-83/Gate-L；不碰 GL-04c M2/SL-2（待 Lead）；不写编辑器/UI/驱动/Pure；不发布/tag；无付费（公开仓标准 runner；不启用付费/未安装 connector）；不新开 IR/P0（新 P0 候选/真阻塞停报 Lead；IR-83 同族按规则，不自行关 IR）；不称 clean/安全/多核/M1 完成；不预判 v57。
- 状态维护：可更新 B21 台账/报告/探针/矩阵/evidence/AGENTS/HANDOFF/manifest（B21 当前态；保留 Lead D 关键行）；尺寸限制 AGENTS≤14KB、HANDOFF≤8KB、manifest≤30KB；只 add 自己文件、`git commit --only -- <显式列表>`、只推 main；不 force/reset/clean；不抢他人 WIP；**台账每轮双写/核验，避免只留当轮**。
- 用户睡眠/晨间，无需等用户消息；Lead 不逐轮盯；B21 40/40 报 Lead（HEAD/轮次/tests/miscompile/探针/矩阵/CI/clean 口径/风险/下一步）。
