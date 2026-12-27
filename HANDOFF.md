# HANDOFF — 当前状态/下一步/待用户决定（2026-12-27 18:5x；主线 B10-R2 收口；D355/D360 后）

> 当前值只认 `status/manifest.json` + 本文件；历史/决策全文见 `设计文档/19`、B9/B10 台账、`docs/l9.5`、git。许可证 MITNC-1.0；Gate-L **NOT_PASSED**；1.0 未完成；无发布；P0 不 waiver；L2；C+4 冻结/C+5=A；GAP-35 OPEN。

## 当前状态
- **⏸ D379 用户暂停令（19:51）**：所有 AI 本轮结束后暂停；goal paused；B10 R22 本轮收尾后停、不开始 R23+；verify task-135/independent task-136 当前轮收尾；docs/repair 不唤醒；task-134/24/62/73/115/122 暂停；不发布/不关 IR/P0 不 waiver/无付费；恢复仅等用户指令；见 `status/PAUSE.md`。
- **D378 task-132 `fae1046c` 验收**：**R-04 BI 单一源/生成化实现**（03 §5→18 §7 BI-INDEX+JSON；`-Sync`/`-CheckOnly`/`-VerifyDrift`；0/0/2 PASS；漂移负向；9 source-missing planned；`[skip ci]`/无付费）；**待 verify task-135 + independent task-136**；**GL-07 未关闭**（生成化仅 BI；属性/CLI/诊断码只读；p36 矩阵 A57 行 task-134 待主线；external audit）；GL-05/06/07 仍 0/3；B10 21/40（R22 构建中）；无付费；不发布/P0 不 waiver/L2。
- **D377 A57/B10-R14 verify PASS（task-133 `980ec4d0`）**：A18d/A18h 现拒；A18b/A18f/A18j/R2/R4/A15_1–4 允许不变；R-12 11/11；borrow 177/0；R14 CI `52099632481` 4/4；**行为 FIXED、限定形状、非通用安全证明；IR-83 OPEN；不写成安全**；task-129/133 complete；p36 矩阵 A57 行待 task-134；**GL-05/06/07 仍 0/3 未关闭**（GL-07 还差 R-04 task-132 + 终核）；B10 21/40 非 B9；无付费；不发布/P0 不 waiver/L2。
- **D376 task-127 `83baca1a` + task-131 `df573923` 验收**：**R-03 verified**（termcheck help/extra exit2；contract-cli 0/0/1；**fresh contract-all 0/0/5 归档**；旧 0/1/5 历史；非 B9/非门）；**task-125/127 complete**；O1–O7 修订完成（A57 状态词待 verify task-129/133/不写成安全；B6 v0.3.3；B10 21/40；R-04 不 waiver→task-132；GL-06 D0 口径）；p36 矩阵 A57 行待主线同步 task-134；**GL-07 仍未关闭**（R-04/A57 verify/终核）；B10 21/40 非 B9；无付费；不发布/P0 不 waiver/L2。
- **D375 independent task-130 `98865fd0` 验收**：**0/3、GL-05/06/07 未关闭**；B5 实查通过；R-03 独立确认（contract-all 0/0/5；旧归档 0/1/5→O4）；A57 R14 拒方向确认；O1–O7 文档/证据小问题（非安全；不改 0/3）；**R-04 Lead 决定不 waiver→task-132 单源/生成化**；task-131 O1–O7（待 task-127）；task-133 verify A57/R14；B10 **21/40**（R20 半程审计 `1ab87a9b`；R21 `0b1b329e`；R15–R19 CI 待；R22+ GAP-03；非 B9）；无付费；不发布/P0 不 waiver/L2。
- **D374 task-128 `7a03aedc` 验收**：GL-07 状态/18 历史注/B6 矩阵更新；R-03 已修（B10-R13；**verify task-127 待**）；contract-bi CI 4/4；BI 9 planned；A57=B10 FN/R14 收紧；B10 **18/40** 非 B9；**GL-05/06/07 仍未关闭、0/3**；**task-130 independent** 启动（只读审计，不代签）；task-127 verify R-03；task-122 EFI/UEFI；无付费/`[skip ci]`；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D373 B5/task-126 `35a24e0c` 验收**：教程 **v0.3.3**（113,419B；12A B9 R21–R40+B10 非 B9 短注）；HTML **263,565B/`ae773781…`**；旧 v0.3.2 保留；归档 **28/28 MATCH**；manual-verify 34/34、tutorial 11/11、fragments 28/28；`[skip ci]`/无付费；**GL-05 未关闭**（clean VM/真机/P0/GL-04/08/11）；contract-all 复核 WARN=`binary_stale`（B10 WIP，非 R-03）；**task-128** 交 docs 更新 GL-07/18/B6；**B10 17/40**（R14 A57 收紧、R15 A17、R16/R17 GAP-25；R18+ GAP-03；非 B9）；task-127 verify R-03 待；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D372 A57 Lead 判 FN（非 FN-DIFF）**：A18d/A18h FnMut env 持 `&mut p5` 外部又写根；Man 允/Rust E0506；**按 FN 处理；IR-83 同族；不新开 IR/P0；IR-83 OPEN；P0 不 waiver；B10-R14 优先修/收紧或证明后由 independent/verify 再议；不写成安全；B10 非 B9；B9 clean 36/40 不变；task-129**；**task-124 验收**（`b8fed8d6`+`8ca2c3e2`；CI `52097317089` 4/4；BI 0 fail/0 warn/2 info；$0/公开免费；GL-07 未关闭）；**R-03 B10-R13 `d145d184` 已修**（contract-all 0 warn；verify task-127 待）；docs task-128 待 task-126；B10 **13/40** 非 B9；无付费；不发布/P0 不 waiver/L2。
- **D371 用户授权 B5 + 教程解冻**：教程升 **v0.3.3** 补 B9 R21–R40 章（+B10 非 B9 说明）；HTML 重建/归档/27 MATCH；**不发布/不 tag/不宣称 GL-05 关闭**；**task-126 docs**（[skip ci]/安静窗口/本地无付费）；B6 矩阵同步；B10 **11/40**（R11 `86e9e314` A17 FIXED；R12+ core-first；非 B9）；task-124 `b8fed8d6` contract-bi CI 待 verify；task-125 R-03 修待 core；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D370 B10 10/40**：R10 `dc23818a`（GAP-03 矩阵复核：B7 vec_extend(vv,&[i64]) 已允→CLOSED；borrow 175/测试 1910/矩阵 116）；R11+ GAP-03→GAP-07/GL-04d→GL-04c→GL-11j；B10 非 B9、无 B10 clean；**task-124 contract-bi 进 CI（verify；公开免费/$0）**、**task-125 R-03 修（core writer；不 waiver）**；B5/教程解冻待用户；IR-83 OPEN；不发布/P0 不 waiver/L2；无付费动作。
- **D369 docs task-123 `de8c5a45` 验收（B6）**：GL-05/06/07 **0/3 可签核、均未关闭**（B6 证据矩阵；`[skip ci]`；残余 0）；Lead 决策：**R-03 修（task-125，不 waiver）**、**contract-bi 进 CI（task-124 verify；公开免费/$0）**、BI 单一源 R-04 留 GL-07 缺口/backlog、**B5 HTML/教程解冻待用户**、clean VM/UEFI 待用户、Gate 清单旧文不改、IR-83 OPEN；B10 9/40（R10 构建中；非 B9）；无付费动作/成本预审批；不发布/P0 不 waiver/L2。
- **D368 docs task-119 `e8d4dd6f` 验收（B3）**：GL-06 D0 空窗刷新 **PASS**（18 模块/91 tests/5,355 行；41.94s；`[skip ci]`；未改实现/未堆行；GL-06 仍未完成：D1–D4 等 GL-08）；B2/B3/B4 三批齐；**task-123 B6 就绪矩阵**交 docs；B5 HTML 不授权；**B10 9/40**（R9 A15 矩阵更正；R10 构建中；非 B9）；成本预审批/无付费动作；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D367 成本预审批红线（用户 18:41）**：任何可能计费动作**先报用户并获明确同意**；报告免费额度/公开仓/预估费用/硬上限/免费替代；默认公开仓+本地+无支付+$0 预算；**私仓 Actions 收费须提前说明**；当前无欠款（included $319.75≥metered $319.63；Next payment due —；5 预算 $0；无支付方式）；不代付/不把估算当发票；详见 incident §8；对全 agent 生效。
- **D366 账单核对结论（用户 mm.pdf）**：51 行 usage report：**gross $318.79 / discount $318.79 / net $0.00（51/51 行 net=0）**；付款历史空/无支付方式/无订阅 → **不欠 $300；不要付款/绑卡/加支付方式**；$300+ 是 gross 使用量不是债务；Actions 被停=无支付方式/spending limit；Man-code 公开→免费；无需 Support（除非概览显示 Overdue）；成本纪律不变（`[skip ci]`/单推/不私仓无限量）；**B10 7/40**（R6 GL-04a、R7 GAP-25；R8+ core-first）；B3 等空窗；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D365 task-120 Linux clean-VM 验收**：`582c44af`（5 文件 docs/scripts；Ubuntu 24.04 QEMU TCG **50 PASS/0 FAIL/1 ENV**；构建 `1958cdb6`；D180 升级/回滚/零残留；Windows clean VM 需 UAC/窗口；deb/rpm/Fedora/Rocky/air-gap/物理机缺；GAP-35 OPEN；GL-01/10/Gate-L 未过）；**B10 5/40**（R4 A13 FIXED；**R5 core-first GAP-25/GL-11j**；R6 门运行中；非 B9）；**B3 等 B10 R6 空窗**（lock 已释放）；**成本红线：docs/state-only 提交用 `[skip ci]`/合并，代码绝不 skip**；**账单截图：总金额 ~$330 vs 账单金额 $0.00（12/12–14）→ 用户先看账单金额/Invoices；若 Invoice $300+ 走 Support 减免**；不代付/不保证；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D364 B3 延后 + B10-R3**：task-119 B3 因 `ai-write.lock` 被 verify task-120 clean-VM 持有（17:57:37）+ B10-R3 门运行中，docs 未抢锁/未跑；等空窗；GL-06 未完成；**B10 3/40**（R3 `e0932e40` A16/D10 FIXED；gate 进行中；R1–R3 FP 系列；R4+ 应 core-first）；**D363 成本红线：Lead 停逐个 D 推送，状态合并下批（D364 本地未推）**；账单明细/Support/spending limit/paths-ignore 仍待用户；task-121 已验收；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D363 GitHub Actions 账单事件**：用户报告欠 $300+；实查 Man-code 12 月 **2,500 runs**（抽样 800：678 success/108 failure/14 其他；均墙钟 13.6m；4 jobs 含 Windows 2×）；其他 10 私有仓 0 runs；**很可能是我们高频 docs/state 提交触发完整 CI 的超额**；Lead 流程责任；token 无 billing 权限；详见 `docs/l9.5/github-actions-usage-incident-2026-12-27.md`（事实/估算/Support 草稿）；**Man-code 已公开→后续标准 runner 免费；历史账单需用户核对/处理**；建议 spending limit $0、Support 申请一次性调整；**待用户确认**：取消排队 docs CI + paths-ignore + 合并提交；不把估计当发票；不代付。task-121 `dac18edb` 外部审计材料包已验收（审计员仍用户安排）；B10 2/40 非 B9；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D362 docs task-118 `40f16c61` 验收**（B4：R-11 18 §7 补 hashmap_entries、BI-30 状态格、contract-bi 0 fail/0 warn/2 info、9 source-missing 归类 planned/未实现不补 BI、contract JSON 归档；8 文件；GL-07 未关闭；B5 不授权）；**B3 task-119 已 claim，等 B10-R3 构建空窗跑 GL-06 verify.ps1**；B10 2/40（R2 A47 FIXED；R2 CI 进行中；R1 CI 4/4）；task-120 clean VM/task-121 外部审计材料包进行中；task-122 EFI stub+QEMU-OVMF pending；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D361 用户“确认”**：core-first 确认；**UEFI 默认 EFI stub+QEMU-OVMF（task-122；物理真机 ENV）**；**clean VM Linux 先（task-120 verify；Windows 后/UAC）**；**外部审计材料包（task-121 independent；人类审计员仍需用户）**；**GL-10 不发布/政策另定**；COMMON-01 外部使用仍开放；**B10 2/40**（R1 A40 FIXED；R2 A47 FIXED；R1 CI `52088269927` 4/4；R2 CI `52090083299`/`52090107261` 进行中；B10 非 B9、无 B10 clean）；docs task-118 报告已出现待验收；IR-83 OPEN；Gate-L NOT_PASSED；不发布/P0 不 waiver/L2。

- **B10-R2 收口（R42+；B10 第二轮；非 B9）**：**A47 只读内层闭包两次 FP 修复**——`crates/l-borrow/src/check.rs` 新增 `closure_consumption_inherited`（全局不动点：闭包体继承的可消费 cap 集合；只读捕获闭包不传播）+ `check_closure_consumption` 闭包体 seed 仅取 `inherited_caps`；`f=|| sa.w.inner.r.a; g=|| { f(); f() }; g()` → **允**（Rust 允；R39–R41 拒）；Q1–Q4 允；Q5–Q10 可消费内层两次/循环/alias/嵌套/别名链/外层两次 → **仍拒**（E0382）；r37/r38/r39/b10r1 探针回归保持；新 `readonly_nested_closure_twice_b10r2`（4 允+6 拒）；borrow 169→**170**；总测试 **1902**；R-12 11/11（sha `9C0F06712078DD95`）；矩阵 111 行（A47=FIXED B10-R2；A50=CLOSED；`CLOSED 82 / FP 9 / FIXED 10`）；探针 `p36-rust-diff-probes/b10r2/`；**B10 2/40；非 B9；不混入 B9 clean**；`4c3b5cb6`。
- **B10-R1 收口（R41+；B10 首轮；非 B9）**：**A40 族保守 FP 修复**（`check_closure_consumption` 扁平计数→CFG 前向 may-count；`if/else 各一次`、提前返回守卫、`if/else 各 return`、分支 alias 各一次 → 允；顺序/join/循环/同分支两次/alias 后复用 → 拒）；A47 原仍 FP（R2 已修）；borrow 169；测试 1901；矩阵 110→111 行；探针 `b10r1/`；`d1ba3023`/回填 `72248415`。
- **D360 independent task-114 `b553ead0` 验收**：Gate-L 其他块 readiness 矩阵（**NOT_PASSED；0 项可签核**；P0/GAP-03/07/25 未闭合；GL-04c/04d/GL-11a–k 未完成；GL-08/09/10 未过；给出最优先下一批）；B10-R1 独立复核；B10-R2 待复核；IR-83 OPEN；不发布/P0 不 waiver/L2。
- **D359 docs task-117 `ebd1f6fc` 验收**（B2 手册 14/15/16/17+README；5 文件 docs-only；B9 R21–R40 语义；不重写教程/HTML；残留 0）；**D358 verify task-115 `734bc9e1` 验收**（Gate-L 其他块 36 项矩阵；GL-09/10 PARTIAL/GAP；GL-11d 真机/UEFI/GL-01 缺口；clean VM 需用户；B10 CI 跟踪）。
- **D357 Lead 决策**：R-11 add hashmap_entries to 18 §7；BI-30 missing status cell；9 source-missing classify planned/unimplemented/extraction（不写成 supported）；B2 批准（手册 14/15/16/17；不重写教程/HTML；≤5 文件）；B3 批准 quiet window；B4 批准；**B5 HTML 未授权**；B6 后续；tasks 117/118 进行中/119 待。
- **D355 clean 复核采纳（independent `fded4637` + verify `cfebe195`；用户选 C → Gate-L 其他关键块）**：**P36a（R31–R32）CLEAN 2/2**；**P36b（R33–R36）不 CLEAN**（R36 树=R35，FN-2 OPEN；R35 `--run` `a0=33 a1=33 b1=99`；R37 才修；CI/verify 转绿不消除 R36 树缺陷；R37 修复不追溯）；**P36c（R37–R40）CLEAN 4/4**；**P36 = 6/10 clean，不 clean**；**B9 40/40 收口；clean 36/40（R1–R32、R37–R40）；未 clean 4/40（R33–R36）；clean 40/40 不成立**；CI：R32 run `52073235904` att3、R36 `52080147547` att2、R40 `52083678580` att2 均 **4/4 success**（D354）；**IR-83 保持 OPEN**（Lead 决定；技术前提满足但留到 Gate-L/GAP-03 收口阶段；须列明 scope/caveats/残留；不 waiver、不写成已验证、不自行关）；B10 1/40→2/40 非 B9。
- **D353 Man-code 保持公开（用户 17:26 决定，不转私有）**；**D352 用户选 B 临时公开 → 重跑 R32/R36/R40**（D354 全绿）；其他仓库/Gitee 不变；公开标准 runner 免费。
- **D350/D346**：B10-R1 WIP 记录（现 R1 已收口）；P36 终稿 `9b03b5a3` + verify `d2f5814e` 验收；R40 门 765s/1904 PASS；R40 回填 docs-only 账单 failure 保留；R37–R39 单轮 CI 账单 failure 记录保留（D320 波次制以 R40 head 覆盖 R39 树）。
- **用户选 C → Gate-L 其他关键块**：计划 `docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`；B10 R2+ 建议优先 **P0/GAP-03/07/25 + GL-04c/04d + GL-11 关键缺口**；并行 GL-05/06/07、GL-01/CI/Linux、COMMON-01、GL-09/10/11d 证据（tasks 113–119）。**B9 goal completed；新 Gate-L goal active**（另一 goal；本会话 B10 goal active）。
- **P35**=B9 R21–R30 完成/clean 10/10（终稿 `e5dcab73` 验收 D317；verify 10/10）；**P34**=B9 R11–R20 10/10（`c2c632e2`；verify 354 checks）；**P33**=B9 R1–R10 归档 10/10 PASS；B8/B7 归档 29/40；IR-78..82 CLOSED_BY_REVIEW；B9 40/40 收口（clean 36/40）；B10 2/40。
- **IR-83 [P0] OPEN**（v56 不变：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；A26 R34/A29 R35；A34/A35/A39 R37；A43 R38；A45/A46 R39 已修+verify；A40 族 B10-R1、A47 B10-R2 已修（B10）；C23/C23b/A32 FN-DIFF；A13–A18/B6/B7/B13/B14/A16-D10 冻结 FP→B10+；不新开 IR/P0 族、不关闭。
- **Gate-L NOT_PASSED**：GL-04a 部分/GL-04b–f 未做；GL-08 仅 G8-0/G8-3；GL-09/GL-10 未过；GL-11 a–k 未完成；GL-05/06/07、GL-01、COMMON-01 未完成；spec_gaps 31/3；P0 GAP-03/07/25 未关闭；GAP-28–31 待做；Gate-E `BLOCKED_BY_GATE_L`；Gate-S `BLOCKED_BY_GATE_E`。
- **Gitee**：`CopperCoin/man-lang` 私有（仅 main；SHA-1；HEAD `33ee2db7`；快照 `7e682e8f`；origin GitHub 不变）；GitHub H-ATK 11 非 fork 私有 + `dsh-usage`/fork 公开（D302/D303）；Man-code 公开（D353）。

## 活跃线 / 任务

- **mainline**：**B10 2/40**（R2 A47、R1 A40 族 FIXED；borrow 170/测试 1902；B10 非 B9）；R3+：A16/D10、A13–A18/B6/B7/B13/B14、GAP-03、GL-04c/04d/GL-11 关键缺口（按 task-114/Lead）；CI 每轮；不摸 WIP。
- **independent**：task-114 已交（`b553ead0`；Gate-L 其他块 readiness；B10-R1 复核）；B10-R2 复核待；只读/只写 `independent-review-*`；不代签/不关 IR。
- **verify**：task-115 已交（`734bc9e1`；GL-09/10/11d、GL-01/CI/Linux、B10 CI 跟踪）；后续按批；不代签。
- **docs-delivery**：task-113/116/117 已验收；B2 手册 14/15/16/17 已同步；task-118/119 进行中/待；不重写教程/HTML（B5 未授权）；每批 ≤5 文件。
- **repair**：待命；GAP-35 OPEN；task-62 待窗口；不碰核心/WIP。

## 下一步

1. **B10 R3+（主线）**：A16/D10 `&mut` 字段隐式重借用（Rust 实为 reborrow）；A13/A14/A15/A17/A18；B6/B7/B13/B14；GAP-03 E5/E6；**Gate-L 其他关键块**（按 Lead 计划与 task-114：P0/GAP-03/07/25 收口 + GL-04c 并发/GL-04d Cap/UserPtr + GL-11 关键缺口；首批可行增量）；每轮定向预检+CI/回填；B10 40 轮后自停写摘要；B10 非 B9。
2. **clean 复核收尾（Lead/independent/verify）**：D355 已采纳 P36a/P36c clean、P36b/P36 不 clean、B9 clean 36/40；B10-R2 复核待；IR-83 关闭留 Gate-L/GAP-03 收口阶段（列明 scope/caveats；不 waiver）。
3. **Gate-L 其他块**：GL-05/06/07（docs/证据）；GL-01/CI/Linux；COMMON-01；GL-09/10/11d 证据；**clean VM 需用户**；**UEFI 无 EFI stub 范围待用户**；GAP-28–31 待做。
4. **Gitee 镜像**：后续同步按用户节奏；当前快照 `7e682e8f`；HTTPS/SSH 已通；不推 tag/candidate/WIP。
5. 节奏（D293）：D 每 2–3 轮/批一条；AGENTS/HANDOFF 每 5 轮/里程碑；manifest 仅当前字段；Agent 报告 ≤12 行；docs 每 5–10 轮小批。

## 待用户决定（未明确同意前不做）

- **clean VM**（干净虚拟机安装/卸载验证）与 **UEFI 无 EFI stub 范围**（GL-11d/GL-01 缺口；需用户提供环境或决定范围）。
- Gitee 后续同步节奏/是否公开；C+4/C+5/下一候选；正式发布；编辑器提前；白帽启动；Pure 范围调整；任何 waiver/范围变更。
- 无用户明确同意：不发布/不 waiver/不改 1.0/BOMB 全清单。

## 红线 / 口径

- P0 不 waiver；L2；全量门/CI/独立复核/verify 不可省；不删证据/失败记录；不宣称 Gate-L/1.0 完成；发布冻结 D121–D125（无 Release/tag/dev-latest；`release.yml` disabled）；C+4 冻结/C+5=A；GAP-35 OPEN；不新增 Gate/语法/第六模式/方言；BOMB/1.0 清单不改；不写成已验证（FP/FN-DIFF/GAP 如实）；B10 非 B9（不混入 B9 clean；B9 clean 36/40 不改为 40/40）。
