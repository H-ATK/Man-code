# 主线新一批（B3）40 轮台账：2026-12-21 起（B3 R1–R40）

> **用户 2026-12-21 约 22:0x 指示**：「先清除后台准备的待发送自动目标。然后重新开40轮并继续。然后每轮结束后自动开始下一轮」。
> 处理：后台待发送自动目标**已清除**（`schedule_list` 空/无定时任务；无后台作业）；**旧 goal（B2，`goal-7e5f6b0a-3701-47cc-99a6-83ca03ac6317`，已按用户 21:1x 指示暂停在 30/40）终止/清除**（complete/disarmed）；**旧批次 B2 在 R30 收口（`1756b0e5`，30/40）后终止**（R31–R40 不再自动推进）；**从 HEAD `1756b0e5` 起重新开新一批 40 轮（B3 R1–R40）**，新 goal `goal-e5e84fad-6d79-46db-afea-1a156c94e50b`（max 40、active/armed；**每轮结束后自动开始下一轮，B3-R40 后收口**）。旧台账 `mainline-40-rounds-2026-12-20-b2.md`（B2 R1–R30）保留为历史。
> 规则不变：每轮 = 可验证 Gate-L 主线增量 + 实现 + 测试 + 证据/文档 + 状态/交接 + 提交推送 + 孤儿清理；双 AI 简化规则（不碰修复 AI 待修/WIP；共享文件写前抢 `ai-write.lock`；只 `git add` 自己文件；不用 `github-sync`；同一时间只一个全量门）；D90 全部 1.0 必做、不后置；D91 质量不降提速（P0/安全/ABI/借用/codegen 轮全量门+完整 conformance；非 P0 快速门，每 2 轮/里程碑全量）；Gate-L 未过前不得宣称完成/发布；主线自己继续的留在 evidence，需修复项写 `待修清单`（修复即删）。
> 基线（B3 起点）：HEAD `1756b0e5`（B2-R30 收口：GAP-03 `&mut` 基可变性）；测试 **1709**（快照 1713 / ignored 6 / cargo-passed 1707 / 门预期 1709）；诊断码 **102**；内建名 **32 行**；文法 **69 规则/95 样本/17 决策**；bins **128**；CI：R29 `2365608c` ci+release success；R30 `1756b0e5`/`4e1e8124` 刚推送 pending（B3 回填）；修复 AI 窗口 423–462 已收尾（`4e49f4b` 待修清单维护并入 R27 基线；待命）；`待修清单` §3.2 登记 DAP 测试超时 flake（修复 AI 范围；R26/R27/R29 各 1 次）。
> 历史批次：`mainline-40-rounds-2026-12-19.md`（R1–R40 收口）+ `mainline-40-rounds-final-audit-2026-12-20.md`；`mainline-40-rounds-2026-12-20.md`（R1–R22，按用户 21:5x 指示终止）；`mainline-40-rounds-2026-12-20-b2.md`（B2 R1–R30，按用户 22:0x 指示终止）。
> 路线（B3 候选，按 D90 全部 1.0 必做；优先级 P0 GAP-03/07/25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约）：
> ① **GAP-03 余项（P0）**：FnMut/FnOnce、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；
> ② **GAP-07 余项（P0）**：`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆（GL-08）、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`（OQ-U-10 标可后置）、TOCTOU/DMA；
> ③ **GAP-25 余项（P0）**：夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量（测试驱动参数化/CI Linux 全量 job）、多机/RSS 负载、parser 形式等价、`entry_alloca` 全槽类循环覆盖、liveness worklist/逆后序（readall 40k 14.9s）；
> ④ **GL-11c 余项**：HashMap 其他键值（String/owned 值）/`Entry`/`for` 迭代/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec；
> ⑤ **GAP-28 余项**：位域/寄存器布局（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置、`static` 前向引用、枚举内指针、闭包/条件函数指针初值、const 指针/函数指针聚合、`const fn` 内 const 指针、两层以上常量别名；
> ⑥ **GL-04f/GAP-19 余项**：`if let`/`while let`/`let ... else`、块表达式/元组·结构体模式 `match`、模式糖、`fmt` 折行细化；
> ⑦ **GL-11a/b/d/f–k**、GL-08/09/10、OQ-U-05..09、手册/dogfood/契约/COMMON-01。
> **当前轮**：B3-R1 进行中（候选：P0 优先——GAP-03 余项（FnMut/FnOnce 或 `*r`/自别名/自定义迭代器）、GAP-07（`validate`/EFAULT 等）、GAP-25（soak/Linux 宿主/性能/Linux CI job）；或 GL-11c 余项；按 B2 收口边界选可验证增量）。
> **当前 HEAD**：`1756b0e5`（B2-R30 收口；B3 基于此；**B2 终止于 R30（30/40），旧 goal 清除/终止；新 goal `goal-e5e84fad` max 40 已 armed**）。

## 轮次表

| 轮 | 日期 | 增量 | 测试/证据 | 状态 | 提交 |
|---|---|---|---|---|---|
