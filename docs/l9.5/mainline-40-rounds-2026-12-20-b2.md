# 主线新一批（B2）40 轮台账：2026-12-20 起（B2 R1–R40）

> **用户 2026-12-20 约 21:5x 指示**：「先清除后台准备的待发送自动目标。然后重新开40轮并继续。然后每轮结束后自动开始下一轮」。
> 处理：旧批次（台账 `mainline-40-rounds-2026-12-20.md`，R1–R22 完成，R22=`44a02eb`）**在 R22 收口后清除/终止**（旧 goal 已 complete/清除；无定时任务/无后台作业；R23–R40 不再自动推进，旧台账保留为历史）；**重新开新一批 40 轮 B2（R1–R40）**，从 HEAD `44a02eb` 起，新 goal `goal-7e5f6b0a-3701-47cc-99a6-83ca03ac6317`（max 40 轮），新台账即本文件；每轮结束后自动开始下一轮。
> 规则不变：每轮 = 可验证 Gate-L 主线增量 + 实现 + 测试 + 证据/文档 + 状态/交接 + 提交推送 + 孤儿清理；双 AI 简化规则（不碰修复 AI 待修/WIP；共享文件写前抢 `ai-write.lock`；只 `git add` 自己文件；不用 `github-sync`；同一时间只一个全量门）；D90 全部功能 1.0 必做、不后置；D91 质量不降提速（P0/安全/ABI/借用/codegen 轮全量门+完整 conformance；非 P0 轮 precheck+定向、每 2 轮/里程碑全量；门中修复 AI 只读/待命；一轮一次稳定树门）；**Gate-L 未过、无发布**；P0 = GAP-03/07/25 仍 🟡。
> 基线（B2 起点）：HEAD `44a02eb`（R22 收口：GAP-07 32 位固定表示布局一致性）；测试 **1655**；诊断码 **102**；内建名 **32** 行；CI：R22 `44a02eb` ci/release（B2-R1 核对）；修复 AI 窗口 423–462 已收尾（下一窗口 463+ 待启动/观察）；Lead `d144c64`（R20 中位复核）已由 R21 处理并删项。
> 上一批已收口：`mainline-40-rounds-2026-12-19.md`（R1–R40）；旧批次 `mainline-40-rounds-2026-12-20.md`（R1–R22，已终止）。
> 路线（B2 候选，按 D90 全部 1.0 必做）：① GAP-03：混合路径修复（R21 评审首候选：flag-aware move_check/路径敏感 moved；`if c { drop(s) } else { s = new }` 现保守 E-DOUBLE-DROP；`if c { drop(s) }` 可能泄漏）；字段级运行时 drop 标志；FnMut/FnOnce；动态下标元素移出/部分 move（运行时元素 flags）；`*r` 引用 T；自定义迭代器/`while let`；`&mut` 引用写非 Copy 字段；元组源语法；② GAP-07：`validate`/EFAULT、页表/CR3、32 位 `String`/`Vec`/`HashMap` 运行期（32 位堆/宿主）、`cap_revoke_all(domain)`、TOCTOU/DMA/低地址用户内存；③ GAP-25：conformance 报告重生成、自动证据计数脚本、release 编译器基准、更多/多机/RSS 真实负载、H3/连续夜间、Linux 宿主原生全量评估、parser 形式等价；④ GL-11c：HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、std/async/TLS/threads；⑤ GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01。
> **当前轮**：B2-R1 完成（GAP-25 第八刀/GL-11j：证据计数自动核对 + conformance 报告重生成 + release 编译器基准 + CI R22 核对）；**R1 = `4dd21e9`（+状态提交）**；下一轮 **B2-R2 自动开始**。
> **当前 HEAD**：`4dd21e9`（B2-R1 代码/工具提交；状态提交紧随）+ `f0cec6c`（B2 开批 admin）；其前 `44a02eb`（R22 收口 / B2 起点）。

## 轮次表

| 轮 | 日期 | 增量 | 测试/证据 | 状态 | 提交 |
|---|---|---|---|---|---|
| B2-R1 | 2026-12-20 | **GAP-25 第八刀/GL-11j：证据计数自动核对（`evidence-counts.ps1`+快照 123 bins/tests 1659/ignored 6/门预期 1655；`check.ps1` 步骤）+ conformance 报告重生成（commit 4dd21e9；grammar 5/77 样本；groups 226/226）+ release 编译器基准（真中位 0.74；编译吞吐 1.17×）+ CI R22 核对** | 无新 Rust 测试（仍 **1655**）；`evidence-counts -CheckOnly` OK；`grammar_contract` 5/5、`real_bench` 4/4；conformance 报告（15/108+118/226/grammar 5·65·77/miscompile 8）；release 基准 6 项（真中位 0.74，校验和一致）；编译吞吐 1.13–1.27×；快速 precheck 23.1s（musl/clippy/fmt/evcounts 0）；CI：R22 `44a02eb` success；R1 `4dd21e9` 排队 | ✅ 完成 | `4dd21e9` + 状态提交 |
