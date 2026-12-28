# B20 接棒简报（Lead 准备；B19 40/40 后启用）

> **状态**：B19 40/40 已收口 `910f778f`（`docs/l9.5/b19-final-2026-12-29.md`）；B19 AI `b19-mainline` 停手；B20 由 Lead 另派 DSH subagent `b20-mainline` 接续（GL-11j/GAP-25 批 206+）。

## 必读
`AGENTS.md`、`HANDOFF.md`、`status/manifest.json`、`设计文档/19` D431/D434/D438/D440/D441/D444/D445/D446、`docs/l9.5/b19-final-2026-12-29.md`、`docs/l9.5/mainline-40-rounds-2026-12-29-b19.md`。

## B19 基线
- B19 40/40：R1–R39 批 167–205（39 目录/351 `.man`）；R40 终稿；`b19r1–b19r39/`；tests **2148**；miscompile **222/222**（R10/R20/R30/R40 全量 193/203/213/222 passed；R40 706.63s）；矩阵 r276/批 205；P-533–P-572；全仓入套件 B18+B19 78 目录/702 例；GL-11j/GAP-25 仍开。
- **B19 clean 0/40**（全量门未跑：锁旧句柄；不追溯）；CI **29 success / 8 in_progress / 2 queued**（R1–R29；R7 att2 success、att1 保留；R30–R37 in_progress；R38–R39 queued；R40 skip）；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿（clean 0/40）。
- limits（非错编译）：R23 `i64 as char` E-CAST-INVALID；`Vec<含 String 枚举>` for-in E-UNSUPPORTED；match 块臂 E-PARSE-EXPR；R24 `&[[i64;3];3]` 不可下标；R27 返回 `&dyn` E-BORROW-ESCAPE；R34 `let x = if …` E-PARSE-EXPR；R35 参数不可重赋值、裸 bool 返回 E-UNUSED-RESULT；R38 `string_push_str` 需 `&str`；无新 IR/P0。
- M1 §9-7 未完成→不关 GL-04c；SL-2 P-384 待 Lead；GAP-07/GL-04d、GAP-03、GL-04a 未动；P-462 FIXED 限定（D434；不关 IR-83）；D398 待用户。

## B20 任务
- **B20 R1–R40**：从 **GL-11j/GAP-25 批 206+** 接续（B19 到批 205）；同 B18/B19 每轮工作流：9 形×4 O 级 `b20rN/` 探针、新 `miscompile_probes::b20_rN_*`、矩阵/evidence/台账 `docs/l9.5/mainline-40-rounds-2026-12-29-b20.md`/报告；每轮单提交+push（含测试；docs-only 才 `[skip ci]`；code/fix 绝不 skip）；**push 前 `cargo fmt --check` + 定向测试**；CI 回填；锁窗口才 `scripts\check.cmd`；R10/R20/R30/R40 全量 checkpoint；**B20 40/40 收口后停手报 Lead（不自行开 B21）**。
- 不改 B17/B18/B19 已收口历史；`设计文档/19` 不改（Lead 追加 D）；不关 GL-04c/IR-83/Gate-L；不碰 GL-04c M2/SL-2（待 Lead）；不写编辑器/UI/驱动/Pure；不发布/tag；无付费（公开仓标准 runner；不启用付费/未安装 connector）；不新开 IR/P0（新 P0 候选/真阻塞停报 Lead；IR-83 同族按规则，不自行关 IR）；不称 clean/安全/多核/M1 完成；不预判 v57。
- 状态维护：可更新 B20 台账/报告/探针/矩阵/evidence/AGENTS/HANDOFF/manifest（B20 当前态；保留 Lead D 关键行）；尺寸限制 AGENTS≤14KB、HANDOFF≤8KB、manifest≤30KB；只 add 自己文件、`git commit --only -- <显式列表>`、只推 main；不 force/reset/clean；不抢他人 WIP。
- 用户睡眠，无需等用户消息；Lead 不逐轮盯；B20 40/40 报 Lead（HEAD/轮次/tests/miscompile/探针/矩阵/CI/clean 口径/风险/下一步）。
