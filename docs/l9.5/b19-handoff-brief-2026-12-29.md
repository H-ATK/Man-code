# B19 接棒简报（Lead 准备；B18 40/40 后启用）

> **状态**：**已启用（03:20；D441）**：B18 40/40 已收口 `4e70c0ec`（`docs/l9.5/b18-final-2026-12-29.md`）；原 B18 AI `b18-mainline` 停手；Lead 已派 DSH subagent **`b19-mainline`** 接续（GL-11j/GAP-25 批 167+）。

## 必读
`AGENTS.md`、`HANDOFF.md`、`status/manifest.json`、`设计文档/19` D431/D434/D438/D439/D440、`docs/l9.5/b18-final-2026-12-29.md`、`docs/l9.5/mainline-40-rounds-2026-12-29-b18.md`、`b18-handoff-brief-2026-12-29.md`（规则同）。

## B18 基线
- B18 40/40：R1–R39 批 128–166（39 目录/351 `.man`）；R40 终稿；`b18r1–b18r39/`；tests **2109**；miscompile **183/183**（R40 全量 183 passed/0 failed 565.69s）；矩阵 r237/批 166；P-493–P-532；GL-11j/GAP-25 仍开。
- **B18 clean 0/40**（全量门未跑：锁旧句柄；不追溯）；CI **26 success / 9 in_progress**（R27 att2、R32–R39）；R1–R4 Format failure 保留；R24 att2 success；R27 att2 in_progress；B17 37/37 runs 全绿（clean 0/40）。
- 行为 limits（非错编译）：`-1i64 as usize + 1` overflow trap = checked-overflow defined failure；`hashmap_get` 缺键 panic；`HashMap` 仅 i64/i64；char 键 E-UNSUPPORTED；`ops[i](x)` 需先绑定 fn 指针；嵌套 Result/Option 需显式类型；4 O 级一致。
- GL-04c M1 §9-7 未完成→未达退出；SL-2 一般 borrow P-384 待 Lead；GAP-07/GL-04d、GAP-03、GL-04a 未动；P-462 FIXED 限定（D434；不关 IR-83）；D398 待用户。

## B19 任务
- **B19 R1–R40**：从 **GL-11j/GAP-25 批 167+** 接续（B18 已到批 166）；同 B18 每轮工作流：9 形×4 O 级探针 `b19rN/`、新 `miscompile_probes::b19_rN_*`、矩阵/evidence/台账 `docs/l9.5/mainline-40-rounds-2026-12-29-b19.md`/报告；每轮单提交+push（含测试；docs-only 才 `[skip ci]`；code/fix 绝不 skip）；**push 前 `cargo fmt --check` + 定向测试**；CI 回填；锁窗口才 `scripts\check.cmd`；**R40 全量 checkpoint 后停手报 Lead（不自行开 B20）**。
- 不改 B18/B17 已收口历史；`设计文档/19` 不改（Lead 追加 D）；不关 GL-04c/IR-83/Gate-L；不碰 GL-04c M2/SL-2（待 Lead）；不写编辑器/UI/驱动/Pure；不发布/tag；无付费（公开仓标准 runner；不启用付费/未安装 connector）；不新开 IR/P0（新 P0 候选/真阻塞停报 Lead；IR-83 同族按规则，不自行关 IR）；不称 clean/安全/多核/M1 完成；不预判 v57。
- 状态维护：可更新 B19 台账/报告/探针/矩阵/evidence/AGENTS/HANDOFF/manifest（B19 当前态；保留 Lead D 关键行）；尺寸限制 AGENTS≤14KB、HANDOFF≤8KB、manifest≤30KB；只 add 自己文件、`git commit --only -- <显式列表>`、只推 main；不 force/reset/clean；不抢他人 WIP。
- 用户睡眠，无需等用户消息；Lead 不逐轮盯；B19 40/40 报 Lead（含 HEAD/轮次/tests/miscompile/探针/矩阵/CI/clean 口径/风险/下一步）。
