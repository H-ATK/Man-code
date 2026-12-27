# AGENTS.md — 开工须知（AI 规则唯一入口；2026-12-27 精简版）

> **▶ 已恢复（D380）；goal 已更新 rev18 active/armed（D383；20:1x）：**GL-07 已 CLOSED（D385/D386；F1 限定；整体 1/3；GL-05/06 0/2；Gate-L 仍 NOT_PASSED；1.0 未完成）** → B10-R25 never-call store void（task-140）→ GAP-03→GAP-07/GL-04d→GL-04c→GL-11j；并行 GL-05/06、GL-01/CI/Linux、COMMON-01、GL-09/10/11d；P0 不 waiver/不发布/不宣称 Gate-L/1.0；D367 成本红线；无付费；详见 19 D383。**
>
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI/FSF；排除 Anthropic。见 `LICENSE`。
> **当前阶段（2026-12-27 17:3x；D355）**：**工作中；Gate-L 其他关键块（新 goal active）；B9 已完成 40/40 收口**；**B9 40/40 收口（B9 结束/自停；clean 36/40（R1–R32、R37–R40）；未 clean 4/40（R33–R36；P36b 因 R36 树 FN-2 OPEN；D355）；P36a clean/P36b 不 clean/P36c clean/P36 不 clean；R32R36R40 CI 4/4 绿；P36 终稿；FN-OPEN 0；borrow 168；测试 1900；R40 `51cf74d2`）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）——R25 收口 R21 4 FP+a/b/c+裸局部容器 API；R26 收口 P35e A–E 容器 API 字段/元素来源 + R21 ① 实参/聚合字段部分移动；R27 收口 `vec_get` 值聚合元素（E0507）+ Format/Print 字段读取（E0382）；仍 FP/GAP：return-ref 生命周期、未覆盖 Rvalue/VecExtend→R28+；不新开 IR、不关闭**；**Gate-L NOT_PASSED；Gate-E 被 L 阻塞；Gate-S 被 E 阻塞；1.0 未完成**；**GitHub H-ATK：11 非 fork 仓已转私有（仅 `dsh-usage`+fork `awesome-dsh-plugin` 公开；fork 用户决定保留公开 D303；D302）；Gitee 镜像：`CopperCoin/man-lang`（`Man语言`；私有；SHA-1；HEAD `33ee2db7`；仅 main）已建；`CopperCoin/dsh-usage`（**公开**；main `ebb28a0`+6 tags+**6 releases/11 assets**；HTTPS 200；临时 PAT 已撤销；D291/D296–D299）**；**状态文件已瘦身（D293）**。
> **B10（2026-12-27 起；R1–R28 收口；⏸ 暂停：R28 后暂停，用户 21:0x 指令）**：**B10 28/40（⏸ 暂停；不开始 R29+；恢复等用户指令）**；R1 A40 族；R2 A47；R3 A16/D10；R4 A13；R8 A14；R11 A17；R14 A57 收紧（Lead D372 判 FN；task-133 verify PASS）；R15 A17 嵌套；R22 A55 收窄（FIXED）；R6 A53；R9 A15、R10 B7、R12 A18 细化（CLOSED）；R13 task-125/R-03 修复；R16–R20 GAP-25 批 3–6 + 半程审计；R21 批 7；R23 批 8；R24 批 9；R25 GAP-25/GL-11j P1 codegen 修复（Lead D382；task-140；A59）；R26 批 10（Never 边界）；R27 GAP-03 A60 修复（Never 强制转换 → 允：match/return/let/实参/闭包 return）；**R28 GAP-03 A61 修复（R68；`&&`/`||` 操作数 Never → bool；短路保留；HIR And/Or + emit Use-Never 无 `load void`；miscompile 21/21；矩阵 122 行；FIXED 20）**；R5/R7 GAP-25 探针；**FP 2（B6/B13）+FP-STRUCT 1（B14）→B10+/Lead 授权**；borrow 179；测试 1925；矩阵 **122 行**（CLOSED 91；FP 2；FN-DIFF 3；FIXED 20；GAP-03 2）；探针 `b10r1/`–`b10r4/`、`b10r6/`、`b10r8/`–`b10r19/`、`b10r22/`、`b10r24/`、`b10r26/`、`b10r27/`、`b10r28/`；**B10 非 B9、不混入 B9 clean**；**D363/D365：每轮单次推送；docs-only `[skip ci]`；code/fix 绝不 skip**；**D366/D367：不欠 $300（net $0）；public 免费；可能计费动作先报用户**；**⏸ 用户暂停令：R28 后暂停；不开始 R29+；恢复仅等用户指令**；**B9 按 D355：40/40 收口、clean 36/40；P36a/P36c clean、P36b/P36 不 clean；IR-83 OPEN；GL-07 已 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；不发布/P0 不 waiver/L2。
> **B11（2026-12-27 起；新批 40 轮；B11 6/40；⏸ 暂停：R6 后暂停，用户 22:1x 指令；B10 停在 28/40 保留不混入）**：用户 21:1x“重开40轮”→ 旧 B10 goal paused/disarmed、旧待发送轮次已清；**B11 R1–R40**（B11 非 B10/B9；B9 clean 36/40 不变；B10 28/40 保留）；**R1 GAP-25 批 11**；**R2 GL-04a 临时 drop（A62）**；**R3 GL-04a 经 Box 字段 drop（A63）**；**R4 GL-04a Box 解引用 drop（A64）**；**R5 GAP-25 批 12（drop 收窄 13 形状×4 O 级）**；**R6 GAP-25 批 13（嵌套 Box drop 6 形状×4 O 级 + MIR free；miscompile 24/24；矩阵 125 行不变）**；borrow 179；测试 1931；探针 `b11r1/`–`b11r4/`、`b11r6/`；**B11 台账 `docs/l9.5/mainline-40-rounds-2026-12-27-b11.md`**；**⏸ 用户暂停令：R6 后暂停；不开始 R7+；恢复仅等用户指令**；IR-83 OPEN；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；恢复后：GL-04a 剩余边界 → GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j；不发布/P0 不 waiver/L2；不预判 v57。
>
> **B12（2026-12-27 起；新批 40 轮；B12 1/40；B11 停 6/40、B10 停 28/40 保留不混入）**：用户 22:4x“继续。先清除后台待发送目标轮次。然后重开40轮。每轮结束后自动下一轮。”→ 旧 B11 goal paused/disarmed、旧待发送轮次已清（scheduled tasks 空；无运行中 job）；**B12 R1–R40**（B12 非 B11/B10/B9；B9 clean 36/40 不变；B11 6/40、B10 28/40 保留）；**R1 GAP-25/GL-11j 批 14（mem_replace/mem_swap 目标形状 8 允许×4 O 级 + 自别名拒；miscompile 25/25；矩阵 125 行不变）**；borrow 179；测试 1932；探针 `b12r1/`；**B12 台账 `docs/l9.5/mainline-40-rounds-2026-12-27-b12.md`**；D363/D365 每轮单次推送；D366/D367 成本纪律；IR-83 OPEN；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；后续：GAP-25 批 15 / GL-04a 剩余边界 → GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j；不发布/P0 不 waiver/L2；不预判 v57。
>
> **B13（2026-12-27 起；新批 40 轮；B13 39/40；新 goal `goal-822e53f0…` active/armed roundsStarted 38；B12 停 1/40、B11 停 6/40、B10 停 28/40 保留不混入）**：用户 23:0x“继续。然后重开40轮。”→ 旧 B12 goal 已清除；**B13 R1–R40**（B13 非 B12/B11/B10/B9；B9 clean 36/40 不变）；**R1 批 15**；**R2 批 16**；**R3 GL-04c 评估**；**R4 批 17**；**R5 A65**；**R6 A66**；**R7 记录对齐**；**R8 A67**；**R9 A68**；**R10 DAP 加固**；**R11 GL-04a/GL-11i 评估**；**R12 C12 更正+抽验**；**R13 批 18**；**R14 批 19**；**R15 批 20**；**R16 批 21**；**R17 批 22**；**R18 批 23**；**R19 批 24**；**R20 半程审计**；**R21 批 25**；**R22 批 26**；**R23 批 27**；**R24 批 28**；**R25 批 29**；**R26 批 30**；**R27 批 31**；**R28 批 32**；**R29 批 33**；**R30 批 34**；**R31 批 35**；**R32 批 36**；**R33 批 37**；**R34 批 38**；**R35 批 39**；**R36 批 40（综合程序 4 O 级；miscompile 56/56；tests 1963）**；**R37 收尾审计（一）R1–R36（docs-only）**；**R38 收尾审计（二）CI 跟踪（docs-only）**；**R39 收尾审计（三）终稿清单/CI 再查询（docs-only；27 轮 4/4 不变；R32–R34/R36 在跑；⚠R35 att1 Windows infra failure + linux-full 在跑；rerun 403 待 Lead；锁 busy；0 clean；⚠AGENTS 22,997B>14KB/HANDOFF 71,609B>8KB 待 Lead）**；borrow 179；探针 `b13r1/`–`b13r31/`；**B13 台账 `docs/l9.5/mainline-40-rounds-2026-12-27-b13.md`**；D363/D365 每轮单次推送（docs-only `[skip ci]`）；D366/D367 成本纪律；**CI：27 个 B13 轮 4/4（R1–R31；R9 att2=P-18 保留）；R32–R34/R36 in_progress；⚠R35 att1 infra failure（Windows QEMU；tests skipped；att1 保留；rerun 403 待 Lead）**；**Lead 并行：task-159 verify R9–R20（28/28）`26b895d8`；D400 `e89c100a`；`a6bc38b7` D405；`1a2504f2` 4/4（D405/task-164）；`f4403e00` D406/task-163 阶段1 验收；task-163 stage1 `3b779f1b`**；IR-83 OPEN；GL-04a/GL-04c 🟡 未完成；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；后续：R40 终稿/自停（不预设 clean/v57）；不发布/P0 不 waiver/L2。
>
> 历史/决策全文：`设计文档/19`、B9 台账、`docs/l9.5`、git；瘦身前副本：`C:\Users\20823\Desktop\Man大文件\token-slim-2026-12-27\`。本文件只留规则/当前阶段。

## 0. 先读什么
1. `HANDOFF.md`（当前状态/下一步/待用户决定；≤8KB）
2. `status/manifest.json`（当前值；≤30KB；只读需要字段）
3. 本文件
4. `规划清单/Man三环Gate清单.md`（当前相关段）
5. `规划清单/Man语言-待修清单.md`
6. `设计文档/19`（决策；按需查 §，不整篇读）
- 当前值只认 `manifest.json` + `HANDOFF.md`；21/`docs/l6`/`docs/l7`/`docs/l9.5` 是历史/证据，不从历史数字猜。

## 1. 当前口径（摘要；全文 19）
- **1.0 = Gate-L + 其余全部设计清单项**（D103/D171）；**缺一项不算 1.0；不发布**；发布仅用户决定。**D121–D125**：无 GitHub Release/dev-latest；内部测试包仅本地；`release.yml` 保持 disabled；其他 GitHub 源码/提交/CI 正常；正式发布需全清单+全门+全测试/验收+用户明确同意。
- **顺序**：Gate-L → Gate-E → Gate-S；Gate-L 未过不写编辑器/UI/驱动/Pure 实现；Gate-E 未过不写驱动/嵌入式 UI/Pure/ISO B0；不新增 Gate/语法/第六模式/方言；BOMB Must 不删/不静默加。
- **现行边界**：C+4 冻结/D178（`7539ff37` DEFERRED）；**C+5=A**；C+3/C+2 不动；**GAP-35 OPEN**（D180 先卸载旧版再安装新版）；D196 1.0 Must 含 Ethernet/WiFi/蓝牙（有限 HCL）与 2D Canvas/软件基线（GPU U4 可选）；D108/D109 聚焦嵌入式；D112/D113 Pure；D185/D186 白帽=可选组件、不列入 1.0/BOMB、不阻塞；D193 双启动双模式。其余历史决策全文见 19。
- **红线**：P0 不 waiver；L2；独立复核/verify 不可省；不把 GAP 写成已实现；不宣称 Gate-L/1.0 完成；安全 > 性能 > 简洁 > 易用；不删证据。

## 2. 角色与写入规则
- **Lead**：计划/评审/验收/文档/状态；**不写 Man 代码**；只写 Lead 文件（19/AGENTS/HANDOFF/manifest/Gate/BOMB/README/docs 索引）；不代签、不发布。
- **主线 AI**：唯一 core writer（l-borrow 热区）；B9 R1–R40；每轮修复/测试/门/CI/回填；新 P0 候选先报 Lead（**同族 IR-83 残留/FP 例外**：可直接写入 IR-83 报告/台账并纳入下一轮，不自行关闭 IR；**新 IR/新 P0 族仍报 Lead**）。
- **docs-delivery**：GL-05/06/07 + 手册/交付；只写自己范围；**每 5–10 轮/里程碑一批、只改必要文件**；教程 v0.3.2/HTML 254,082 冻结（未指令不改）。
- **verify-release**：GL-09/10/11d + 安装/CI/Linux/真机；独立复现；只写自己 docs/scripts；不代签/不关闭。
- **independent-review**：Gate-L/1.0 就绪度/证据 L2/L3 独立审计；只读；只写 `docs/l9.5/independent-review-*`；不实现/不代签/不关闭。
- **repair**：只修；task-62/GAP-35 待窗口；不碰核心/WIP/候选树。
- **锁**：共享文件/提交/全量门前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；门中只读、不跑 cargo/check.cmd、不抢全量门；只清自己启动的进程，禁止全局按名杀。
- **提交**：只 add 自己文件；禁止 `git add -A`/`git add .`；不 force/reset/clean；push 只推 main；不改 remote；失败停报。Gitee 镜像为用户授权例外（D291），GitHub origin 不变。
- Agent 报告 **≤12 行**（commit/门/CI/计数/风险/更正/待办/路径），长内容只放文件。

## 3. 门/流程 + 2026-12-27 加速规则（D293）
- **每轮保留**：全量门 `scripts\check.cmd`、CI、回填、回归/R-12/borrow、独立复核/verify、L2；**P0 不 waiver**。
- **加速（不降安全）**：
  1. **门前定向预检**：全量门前先跑 `real_bench`（含 `sort_heap --check`）、`borrow_soundness`、l-borrow/l-mir/l-hir 关键测试、clippy；尽早发现回归（R23 `sort_heap` 全量门失败重跑代价约 15 分钟）。
  2. **门/CI 并行**：定向预检通过后先 push 触发 CI，同时本地跑全量门；两者都成功才算 clean；任一失败→修复后重跑对应项；clean 以成功 attempt/head 为准，失败记录保留。
  3. **复核/verify 批次化**：每 2 轮或里程碑一批（P35：R21–R22、R23–R24、R25–R26…）；每轮保留门/CI/回填与轻量冒烟；新 P0/新 FP 即时上报；L2 不降。
  4. **同族授权**：IR-83 同族残留/FP 直接登记进 IR-83/台账并带下一轮，不等 Lead 逐条决策；新 P0 族/新 IR 仍报 Lead。
  5. **并行**：门/CI 期间 docs/verify/independent 做只读/探针/文档；test-only/docs-only 复用已有构建；不重复重建。
- **节奏**：D 记录每 2–3 轮或批次一条（≤10 行）；AGENTS/HANDOFF 每 5 轮/里程碑更新；manifest 仅当前字段（≤30KB）；Lead 事件驱动、约 15 分钟/消息看一次；Agent ≤12 行；docs 每 5–10 轮、减小批次。
- **P36 加速波次（D320，用户批准）**：**P36a=R31–R32；P36b=R33–R36；P36c/final=R37–R40**；每波一次全量门+CI+独立复核/verify+回填；**先交 Rust 差分矩阵**；FN/P0/未验证必修；低价值保守 FP 冻结文档化（不写成已验证）→R41+；IR-83 OPEN；不重写；**全项目顺序：B9→Gate-L 其他关键块→Gate-L→Gate-E→Gate-S**；下游不提前；详见 `docs/l9.5/p36-accelerated-waves-fast-order-2026-12-27.md`。
- **✅ D325 FN 已修（R34；IR-83 同族；必修；非新 P0 族/新 IR）**：闭包体元素来源按值复制/移出（Man 允/Rust E0507/E0508；R24–R32 预存；非 R31/R32 回归）；**R34 修**：`closure_body` 不复用 `facts.is_empty()` 早退 → R21 ① 生效；F1–F8 全拒；回归 2 允+8 拒；**待 verify**；修好+CI 前不 clean；IR-83 OPEN；冻结 FP 不含 FN；P0 不 waiver；**C23 FN-DIFF（循环内字段重借用；Rust E0499 保守；Man 允；运行时安全；非 P0）Lead D329 判为 Rust 保守差异、非 Man FN/P0，接受文档化不修；D330 独立复核确认无真实别名；C23b 同类**。
- **🚨 D332 新确认 FN-2（IR-83 同族；P0 级；必修）**：FnOnce 闭包重复调用/可复制（`let g=f`）→ 同一 `&mut` 聚合重复移出→两独占别名；R35 构建 `--run` 实测；Rust E0382；预存 R24–R35；非 R35 回归；**IR-83 同族、不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver；必修 R36（否则 P36c）；修好+CI 前不 clean**；R34 起 FN=0 更正为 FN=2 族。
- **D367 成本预审批（用户 2026-12-27 18:41）**：**任何可能计费的动作，执行前必须先报用户并获明确同意**（私仓 Actions/付费 runner/Windows·macOS 2×/更大 runner、私有仓存储/LFS/Packages、Codespaces、Copilot/AI credits、云 VM/API、第三方付费、购买/订阅/升级、绑定支付/银行卡/充值）；报告含免费额度/公开仓/预计费用/硬上限/免费替代/不做的后果；无同意不做；默认公开仓+本地+无支付方式+$0 预算；**GitHub 私有仓 Actions 收费必须提前说明**；**当前无欠款（included $319.75 ≥ metered $319.63；Next payment due —；5 预算 $0 被阻止；无支付方式）**；不代付/不把估算当发票；违反=流程红线；详见 `docs/l9.5/github-actions-usage-incident-2026-12-27.md` §8。
- **D363/D365 Actions 账单事件/成本红线**：Man-code 12 月 2,500 runs，高频 docs/state 提交触发完整 4-job CI→私仓超额（用户报 $300+；截图总金额 ~$330 但 12/12–14 账单金额 $0.00；**待用户核对账单金额/Invoices**）；**Man-code 长期公开（标准 runner 免费）；docs/state-only 提交用 `[skip ci]` 或合并提交，不单独触发 4-job；代码/fix 绝不 skip；B10 每轮单次推送；监控分钟/队列；不恢复私有 CI 不限额；不把估计当发票；不代付**；详见 `docs/l9.5/github-actions-usage-incident-2026-12-27.md`。
- **D355 clean 复核采纳（`fded4637`/`cfebe195`）**：P36a/P36c CLEAN；**P36b 不 clean**（R36 树 FN-2；R37 修复不追溯）；P36 不 clean；**B9 40/40 收口、clean 36/40**（R1–R32、R37–R40）；IR-83 OPEN（暂不关）；B10 1/40 非 B9；用户选 C→Gate-L 其他关键块（`docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`；tasks 113–116）；B9 goal completed，新 Gate-L goal active；不发布/P0 不 waiver/L2。
- **D354 CI 全绿**：R32 52073235904 att3、R36 52080147547 att2、R40 52083678580 att2 均 **success 4/4**；Man-code 公开（D353）；clean 31/40；**P36/B9 clean 待 independent/verify 复核（P36b FN-2 时机）**；不预判 40/40 clean；P0 不 waiver；goal active。
- **D353 Man-code 长期公开**：用户决定保持 public、不转私有（其他仓库/Gitee 不变）；R32 CI att3 success；R36/R40 待；clean 待更新；不发布/P0 不 waiver/L2。
- **D346 B9 40/40 收口/P36 终稿验收**：P36 终稿 `9b03b5a3` + verify `d2f5814e`；R40 门 765s/1904 PASS；**B9 40/40；clean 31/40；R32–R40 9 轮未 clean 全因 CI 账单 D321；P36 不 clean；P36a 阻塞；P36b/P36c 不 clean**；FN-OPEN 0；IR-83 OPEN；CI 方案 A/B/C/D 待用户；CI 恢复后重跑再判 clean；之后 Gate-L 其他关键块。
- **🚨 D344 R38 残留 FN（A43；IR-83 同族；真实运行时别名）**：FnA 内层闭包两次/FnB 别名链后嵌套；Rust E0382；R37–R38 预存；**不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver；R39/R40 必修；FN-OPEN 0 更正为 FN-OPEN≥2**；**R39 已修（FnA/FnB 拒；A47 FP；borrow 168/测试 1900；未 clean）**；**R40 收口（P36 终稿；门 765s PASS；CI 阻塞；B9 40/40；FN-OPEN 0 待 verify）**；P36b 不 clean；CI 账单。
- **D343 文件关联定稿**：`.mas`=`mans` 笔误（不新增）；首期 `.man`+`.mans`；所有关联文件图标统一用**编辑器图标**（暂定/占位，最终待用户提供）；双击打开/复用实例/多标签；`.toml` 可选不抢；`.manpkg`/`.gm`/`.pck` 等实现后再注册；仅设计记录、未实现。
- **CI 账单阻塞（D321；D324 用户“继续”）**：GitHub Actions 自 `f17cad11` 起 job 未启动（账单/额度）；最后成功 R31；R32 未 clean；P36a 阻塞；**按 P36b R33–R36 离线推进**（R34 WIP；门/CI/verify 待 CI 恢复）；选项（待用户）：修账单（推荐保持私有）/临时公开 Man-code（需明确授权）/替代 CI；不跳 CI/不 waiver/不伪造。
- **当前门况**：Gate-L **NOT_PASSED**（GL-11 未完成；GL-04a 部分/GL-04b–f 未做；GL-08 仅 G8-0/G8-3；GL-09/GL-10 未过；GL-05/06/07、GL-01、COMMON-01 未完成；spec_gaps 31/3）；Gate-E `BLOCKED_BY_GATE_L`；Gate-S `BLOCKED_BY_GATE_E`（GS-M1..M4 未开始）。B9 40/40 收口、36/40 clean（**P36 终稿；FN=2 族（含嵌套/别名链）R34–R39 修复；FN-OPEN 0；A40 族 B10-R1 修；A47 保守 FP**；**P36a clean；P36b 不 clean（R36 树 FN-2；R37 修复不追溯）；P36c clean；P36 不 clean**；**R33–R36 不 clean；R32、R37–R40 clean**；R31 clean D322；R33 矩阵/HashMap N/A；R34 A26；R35 A29；R36 波末门 758s PASS/CI 阻塞/FN-2 登记（不 clean）；R40 final 门 765s PASS/CI 阻塞（不 clean）；P36c=R37–R40；矩阵 R40 版 109 行；**B9 结束**）；P36 加速波次（D320：P36a R31–R32；P36b R33–R36；P36c R37–R40）；IR-83 OPEN；P35 终稿 e5dcab73 验收；全项目顺序 B9→Gate-L 其他→Gate-E→Gate-S。

## 4. 四条要求与红线（D73–D75/D90）
1. **性能=可预测**：无 GC/异常/RTTI/隐藏分配；与 C/Rust 同量级；真实负载证据。
2. **安全=默认安全**：越界/溢出/未初始化/悬垂/数据竞争=编译错或有定义失败；性能出口显式 `unchecked`/`unsafe`+理由+审计。
3. **简洁**：27 关键字；无分号/`->`/`pub`/宏(v1)/隐式转换；缺能力登记 GAP；L10 宏 1.0 交付但不塞核心。
4. **易用**：`@`、表达式导向、模式糖、强诊断；RAII；糖编译期去糖、零成本、无隐藏分配；每 edition 新糖 ≤5。

## 5. 工程/构建/发布
- 规范 01–25；权威=真实行为+实测 > 规范 > 20/21；当前值只认 manifest+HANDOFF。
- 工具链：D53 full 自包含；D61 零残留；D54 产物/大文件不入库（`Man大文件`）；D55 官方=stage0。
- 开发期：不 tag/不发 Release/不 bump；产物仅本地/内部；不提交 target/dist/out/日志/临时/密钥；CI/源码/提交正常。
- 测试：`scripts\check.cmd` 绿；H0 smoke；QEMU/孤儿清理；证据计数 `evidence-counts` 与 manifest.tests 对齐；H0/H1/H2/H3 按门。
- 发布红线 D121–D125；`release.yml` 停用；正式发布仅全清单+全门+全测试/验收+用户同意。
- **Gitee 镜像**：`CopperCoin/man-lang`（显示名 `Man语言`；私有；仅 main；SHA-256→SHA-1 转换，commit hash 会变；未推 tags/candidate/WIP；origin GitHub 不变；后续同步需重跑转换；PAT 已撤销（仅建仓用；后续 SSH））。

## 6. 仓库/平台边界
- UI 三仓：应用+编辑器 UI=`Man应用ui库`（Gate-E）；系统 UI=`pure系统ui库`（Gate-S 后）；嵌入式 UI=`embedded系统ui库`（post-Gate-E）；不混用/不复制。
- 四驱动库：core/common/iso/embedded（post-Gate-E；BSP 不进库；不按驱动改语言）。
- 编辑器：Gate-E；**首期只做嵌入式/驱动/库三界面 + 项目中心（D326）；ISO/应用暂缓（设计保留、不删除、不标可选）；语言 Gate-L 全量不变；现在不写编辑器**；E0 起全 Man；无 Android/JNI/NDK/`.so`/`cdylib`。
- Pure：Gate-S；PC/桌面；`.pck`/`.gm` 非库；安全/可追踪硬 NFR，不夸大绝对安全；白帽可选组件。
- 库/驱动/UI 发布：D98 `.manpkg`/D99 整包验证；当前无 `.manpkg`/验证器/registry。
- 兼容：D93 隔离/可选/非 TCB/可卸载；D94 AOT/胖包；不新增语法/设备特判。
- **命名（D310）**：终端应用 **`ManTerm`**（`manterm`；可选短别名 `mterm`；中文“Man 终端”）；Shell **`ManShell`**（`mansh`）；**`CLI` 仅通用术语**（Command-Line Interface），不作产品/可执行名；**未实现/未冻结**（Pure/Gate-S 后；Gate-L/Gate-E 未过，不写实现）；不新增 Gate/不改 1.0/BOMB。

## 7. 文档/状态维护
- 状态：`HANDOFF.md`、`status/manifest.json`、`19`、`规划清单/Man三环Gate清单.md`、B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`。
- 历史：19/台账/`docs/l9.5`/git；瘦身副本 `Man大文件\token-slim-2026-12-27\`；**不得为省 token 删证据/降质量/P0 waiver**。
- 体量：AGENTS ≤14KB、HANDOFF ≤8KB、manifest ≤30KB（D293 已瘦身）；新长内容只写报告/19，不塞状态文件。
- 当前归档：P33/P34 10/10（P34 终稿 `c2c632e2`；verify R11–R20 10/10、354 checks）；B8/P32 归档 29/40；B7 29/40；任务 99/100 完成；docs task-105 完成/task-108；P35 task-106/107。
- 待用户决定：C+4/C+5/下一候选、发布、编辑器提前、白帽启动、Pure 范围、任何 waiver/范围变更；无明确同意不发布/不 waiver/不改 1.0/BOMB。
