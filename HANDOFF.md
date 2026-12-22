# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；MIR 逐字节不变；40k 交错 A/B ≈−4%；测试 1749；全量门 1749/0/6/146 行/913.2s）。**B4-R3 完成**（`66f84b78` + 状态提交；**用户 2026-12-22 14:00 暂停指令：R3 收口后主线停止、不自动开 B4-R4**）：**R-06 最小 CI 接入**（`scripts/check.ps1` 新 Step `docs contracts + manual examples (GL-05/07)` + `ci.yml` Windows step：`contract-all -CheckOnly` 0 fail/1 warn/5 info、`manual-verify` 26/26、`manual-tutorial-check` PASS；blocking）+ **M-02 manifest 刷新**（grammar 69/17/11/tests 5/samples 95=85+10；conformance_groups 226；conformance 108+118=226；报告 commit 标 stale/M-01 待重生成；D103 scope_policy/not_gate_l/delivery_order/stage/mainline_40_rounds）；`crates/**` 零改动；测试数不变 **1749**；全量门（含新步骤）**1749/0/6/146 行/996.5s** 通过 + evidence OK；记录 `docs/l9.5/r06-ci-min-gate-and-manifest-refresh-2026-12-22.md`、P-133、21 §366、17 规范/手册/契约行、三环 CI/GL-07 行。**下一步暂停；晚上等用户恢复**（R4 候选：GAP-25 parse/verify1/moves、GAP-03/GAP-07/GL-11c/GAP-28、R-06 后续 Linux full/可移植性 spike、M-01 证据重生成）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）。**B4-R2 完成**（`a76930d7` + 状态提交）：GAP-25 P0 resolve 作用域/名字解析快路径（`declare` 单次 `entry`、跳过缺省 `local_hints`、`resolve_block` 块级预留、`lookup_scoped`/`lookup` 逆序循环、`resolve_path_ctx` 无闭包快路径）——**MIR 逐字节不变**（readall 4k 72,057 行）；同窗口交错 A/B 15 对：readall 40k 配对中位 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→**1749**；precheck 1 次通过（468.5s）+ 全量门 **1749/0/6/146 行/913.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-resolve-scope-fastpath-2026-12-22.md`、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R3 自动开始**。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R2 已提交/推送）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`docs/l9.5/independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7` 推送后 CI **待回填**（恢复后统一回填；`a76930d7` 推送后 queued）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；不打断 B4-R2 当前轮/门）**：R-06 最小 CI 接入（contract-all/manual-verify/manual-tutorial-check 进 check.ps1/CI）→ Linux full job + 测试可移植性 spike（GAP-25/L-01）→ 证据重生成/manifest 刷新；R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-01..M-10 见请求；按 B4 轮次排。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（B4-R1、B4-R2 完成；**B4-R3 自动开始**；按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略（P0 → 全量门 + 完整 conformance；非 P0 → precheck+定向、每 2 轮/里程碑全量）；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签（真残留 0；14 L790 为 RPM 文件名）、Android/JNI（03/19/compat 已清）、19/AGENTS 状态行；**仅剩 `14` L1057 `android/` 1 行**（Lead 文档，待 Lead/用户处置；主线未改）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新放行状态；主线 B4-R3 期间如遇全量门仍只读。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；测试 1749；全量门 1749/0/6/146 行/913.2s）；**B4-R3 进行中**（主 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`——R-06/CI 相关，勿抢）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：**B4-R1、R2、R3 完成；暂停中**（用户 14:00 暂停指令：不自动开 B4-R4；晚上等用户/Lead 恢复）；R3 = R-06 最小 CI 接入 + M-02 manifest 刷新（crates 零改动；测试 1749；全量门 996.5s 通过）。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R2 已提交/推送）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`docs/l9.5/independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7` 推送后 CI **待回填**（恢复后统一回填；`a76930d7` 推送后 queued）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；不打断 B4-R2 当前轮/门）**：R-06 最小 CI 接入（contract-all/manual-verify/manual-tutorial-check 进 check.ps1/CI）→ Linux full job + 测试可移植性 spike（GAP-25/L-01）→ 证据重生成/manifest 刷新；R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-01..M-10 见请求；按 B4 轮次排。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（B4-R1、B4-R2 完成；**B4-R3 自动开始**；按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略（P0 → 全量门 + 完整 conformance；非 P0 → precheck+定向、每 2 轮/里程碑全量）；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签（真残留 0；14 L790 为 RPM 文件名）、Android/JNI（03/19/compat 已清）、19/AGENTS 状态行；**仅剩 `14` L1057 `android/` 1 行**（Lead 文档，待 Lead/用户处置；主线未改）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新放行状态；主线 B4-R3 期间如遇全量门仍只读。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；测试 1749；全量门 1749/0/6/146 行/913.2s）；**B4-R3 进行中**（主 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`——R-06/CI 相关，勿抢）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）。**B4-R2 完成**（`a76930d7` + 状态提交）：GAP-25 P0 resolve 作用域/名字解析快路径（`declare` 单次 `entry`、跳过缺省 `local_hints`、`resolve_block` 块级预留、`lookup_scoped`/`lookup` 逆序循环、`resolve_path_ctx` 无闭包快路径）——**MIR 逐字节不变**（readall 4k 72,057 行）；同窗口交错 A/B 15 对：readall 40k 配对中位 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→**1749**；precheck 1 次通过（468.5s）+ 全量门 **1749/0/6/146 行/913.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-resolve-scope-fastpath-2026-12-22.md`、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R3 自动开始**。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R3 已提交/推送；**暂停中**；锁已释放）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7` 推送后 CI **待回填**（恢复后统一回填；`a76930d7` 推送后 queued）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；不打断 B4-R2 当前轮/门）**：R-06 最小 CI 接入（contract-all/manual-verify/manual-tutorial-check 进 check.ps1/CI）→ Linux full job + 测试可移植性 spike（GAP-25/L-01）→ 证据重生成/manifest 刷新；R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-01..M-10 见请求；按 B4 轮次排。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（B4-R1、B4-R2 完成；**B4-R3 自动开始**；按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略（P0 → 全量门 + 完整 conformance；非 P0 → precheck+定向、每 2 轮/里程碑全量）；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签（真残留 0；14 L790 为 RPM 文件名）、Android/JNI（03/19/compat 已清）、19/AGENTS 状态行；**仅剩 `14` L1057 `android/` 1 行**（Lead 文档，待 Lead/用户处置；主线未改）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新放行状态；主线 B4-R3 期间如遇全量门仍只读。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；测试 1749；全量门 1749/0/6/146 行/913.2s）；**B4-R3 进行中**（主 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`——R-06/CI 相关，勿抢）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）。**B4-R2 完成**（`a76930d7` + 状态提交）：GAP-25 P0 resolve 作用域/名字解析快路径（`declare` 单次 `entry`、跳过缺省 `local_hints`、`resolve_block` 块级预留、`lookup_scoped`/`lookup` 逆序循环、`resolve_path_ctx` 无闭包快路径）——**MIR 逐字节不变**（readall 4k 72,057 行）；同窗口交错 A/B 15 对：readall 40k 配对中位 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→**1749**；precheck 1 次通过（468.5s）+ 全量门 **1749/0/6/146 行/913.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-resolve-scope-fastpath-2026-12-22.md`、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R3 自动开始**。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R2 已提交/推送）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`docs/l9.5/independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7`+`008a7da8`；B4-R3 `66f84b78` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7`/`008a7da8`/R3 提交 CI **待回填**（恢复后统一回填；**R3 新 `ci.yml` step 需 CI 实跑验证**）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；不打断 B4-R2 当前轮/门）**：R-06 最小 CI 接入（contract-all/manual-verify/manual-tutorial-check 进 check.ps1/CI）→ Linux full job + 测试可移植性 spike（GAP-25/L-01）→ 证据重生成/manifest 刷新；R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-01..M-10 见请求；按 B4 轮次排。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（B4-R1、B4-R2 完成；**B4-R3 自动开始**；按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略（P0 → 全量门 + 完整 conformance；非 P0 → precheck+定向、每 2 轮/里程碑全量）；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签（真残留 0；14 L790 为 RPM 文件名）、Android/JNI（03/19/compat 已清）、19/AGENTS 状态行；**仅剩 `14` L1057 `android/` 1 行**（Lead 文档，待 Lead/用户处置；主线未改）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新放行状态；主线 B4-R3 期间如遇全量门仍只读。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；测试 1749；全量门 1749/0/6/146 行/913.2s）；**B4-R3 进行中**（主 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`——R-06/CI 相关，勿抢）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）。**B4-R2 完成**（`a76930d7` + 状态提交）：GAP-25 P0 resolve 作用域/名字解析快路径（`declare` 单次 `entry`、跳过缺省 `local_hints`、`resolve_block` 块级预留、`lookup_scoped`/`lookup` 逆序循环、`resolve_path_ctx` 无闭包快路径）——**MIR 逐字节不变**（readall 4k 72,057 行）；同窗口交错 A/B 15 对：readall 40k 配对中位 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→**1749**；precheck 1 次通过（468.5s）+ 全量门 **1749/0/6/146 行/913.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-resolve-scope-fastpath-2026-12-22.md`、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R3 自动开始**。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R2 已提交/推送）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`docs/l9.5/independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7` 推送后 CI **待回填**（恢复后统一回填；`a76930d7` 推送后 queued）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；R-06 最小接入已在 B4-R3 完成）**：**R-06 最小 CI 接入已做**（check.ps1/ci.yml：contract-all/manual-verify/manual-tutorial-check；CI 实跑回填待做）→ 后续：Linux full job + 测试可移植性 spike（GAP-25/L-01/M-03；用户已定 GH Actions Linux full）→ M-01 候选 commit 证据重生成 → M-02 manifest 旧措辞（open_* 等）二期 → R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-04..M-06 见请求；按 B4 轮次排（**暂停中，恢复后继续**）。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（B4-R1、B4-R2 完成；**B4-R3 自动开始**；按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略（P0 → 全量门 + 完整 conformance；非 P0 → precheck+定向、每 2 轮/里程碑全量）；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签（真残留 0；14 L790 为 RPM 文件名）、Android/JNI（03/19/compat 已清）、19/AGENTS 状态行；**仅剩 `14` L1057 `android/` 1 行**（Lead 文档，待 Lead/用户处置；主线未改）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新放行状态；主线 B4-R3 期间如遇全量门仍只读。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；测试 1749；全量门 1749/0/6/146 行/913.2s）；**B4-R3 进行中**（主 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`——R-06/CI 相关，勿抢）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）。**B4-R2 完成**（`a76930d7` + 状态提交）：GAP-25 P0 resolve 作用域/名字解析快路径（`declare` 单次 `entry`、跳过缺省 `local_hints`、`resolve_block` 块级预留、`lookup_scoped`/`lookup` 逆序循环、`resolve_path_ctx` 无闭包快路径）——**MIR 逐字节不变**（readall 4k 72,057 行）；同窗口交错 A/B 15 对：readall 40k 配对中位 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→**1749**；precheck 1 次通过（468.5s）+ 全量门 **1749/0/6/146 行/913.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-resolve-scope-fastpath-2026-12-22.md`、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R3 自动开始**。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R2 已提交/推送）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`docs/l9.5/independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7` 推送后 CI **待回填**（恢复后统一回填；`a76930d7` 推送后 queued）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；不打断 B4-R2 当前轮/门）**：R-06 最小 CI 接入（contract-all/manual-verify/manual-tutorial-check 进 check.ps1/CI）→ Linux full job + 测试可移植性 spike（GAP-25/L-01）→ 证据重生成/manifest 刷新；R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-01..M-10 见请求；按 B4 轮次排。

## 2. 下一步

1. **主线**：**B4 R1–R40；暂停中**（B4-R1、B4-R2、B4-R3 完成；**用户 14:00 暂停指令：不自动开 B4-R4；晚上等用户/Lead 恢复**；恢复后按 D93–D103 清单：主线核心先 P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；R4 候选：GAP-25 parse/verify1/moves、GAP-03/GAP-07/GL-11c/GAP-28、R-06 后续 Linux full/可移植性 spike、M-01 证据重生成）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签（真残留 0；14 L790 为 RPM 文件名）、Android/JNI（03/19/compat 已清）、19/AGENTS 状态行；**仅剩 `14` L1057 `android/` 1 行**（Lead 文档，待 Lead/用户处置；主线未改）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新放行状态；主线 B4-R3 期间如遇全量门仍只读。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；测试 1749；全量门 1749/0/6/146 行/913.2s）；**B4-R3 进行中**（主 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`——R-06/CI 相关，勿抢）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）。**B4-R2 完成**（`a76930d7` + 状态提交）：GAP-25 P0 resolve 作用域/名字解析快路径（`declare` 单次 `entry`、跳过缺省 `local_hints`、`resolve_block` 块级预留、`lookup_scoped`/`lookup` 逆序循环、`resolve_path_ctx` 无闭包快路径）——**MIR 逐字节不变**（readall 4k 72,057 行）；同窗口交错 A/B 15 对：readall 40k 配对中位 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→**1749**；precheck 1 次通过（468.5s）+ 全量门 **1749/0/6/146 行/913.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-resolve-scope-fastpath-2026-12-22.md`、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R3 自动开始**。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R2 已提交/推送）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`docs/l9.5/independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7` 推送后 CI **待回填**（恢复后统一回填；`a76930d7` 推送后 queued）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；不打断 B4-R2 当前轮/门）**：R-06 最小 CI 接入（contract-all/manual-verify/manual-tutorial-check 进 check.ps1/CI）→ Linux full job + 测试可移植性 spike（GAP-25/L-01）→ 证据重生成/manifest 刷新；R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-01..M-10 见请求；按 B4 轮次排。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（B4-R1、B4-R2 完成；**B4-R3 自动开始**；按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略（P0 → 全量门 + 完整 conformance；非 P0 → precheck+定向、每 2 轮/里程碑全量）；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签/Android/JNI/19/AGENTS 状态行；**`14` L1057 `android/` 1 行** 仍待 Lead/用户处置（主线未改；恢复后可再核）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新放行状态；主线 B4-R3 期间如遇全量门仍只读。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## ⏸ 用户暂停指令（2026-12-22 约 13:55；14:00 起生效）

> 用户指示：**14:00 时等当前 AI 轮次/任务结束后先暂停，晚上再开始接着干活。** 到点/轮末执行，不自动重启；恢复时间由用户定。
- **主线 AI**：完成当前 **B4-R3 轮**（当前门→提交/状态/证据/孤儿清理）后**停止，不自动开始 B4-R4**；不启动新轮/新门；晚上等用户/Lead 指示恢复。已跑/在途轮次正常收尾，不丢成果。
- **并行/评审/修复 AI**：当前在途的小步做完、提交、释放锁后**停**；不再开新阶段/新任务；未做完的写清交接/请求；晚上等用户恢复。**不要抢新门；门中仍只读。**
- **Lead**：暂停期间只做用户点名的收尾（NPU 设计补全提交）；不再派新任务；晚上恢复后按 B4 台账/待修/请求继续。
- 已完成的提交/证据/门结果保留；恢复不重做已绿门；锁/孤儿按原规则清。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **并行 AI 已派出（用户 2026-12-22 授权）**：`docs-delivery`、`verify-release` 已启动，另派独立评审 `independent-review`（`task-6`）；分工、写范围、锁/提交规则见 `规划清单/Man并行AI分工与协作.md`。二者在主线 B4-R1 全量门/锁期间只读，不跑 cargo/check、不碰核心/主线 WIP/共享文档；只写各自范围。**修复 AI 只负责修**，不接新功能；**主线优先不变**。并行 AI 需要核心/测试/CI 改动 → 写请求给 Lead，由 Lead 转达/安排；不要直接改共享文件。
- **并行 AI-1 二期验收（2026-12-22，`e143a7c4`，25 文件，无核心/CI/共享改动）**：R-01 18 章对齐，`contract-all -CheckOnly` **fail 9→0**（`termcheck` 仍 warn）；GL-06 D0（`dogfood/editor-core`，1,114 行/23 tests，未达 ≥5k、GL-08 阻塞 D1/D4）；GL-05 旧 `print` 27→0、19 个完整代码块 `--check` 19/19、示例 26/26、桌面 HTML 已重建；请求更新。**Lead 评审 18 diff**：主体（属性 27、CLI 15、test/termcheck、§4.5 extras）正确；头部/§1 旧计数已由 Lead 补正（属性 30/27、CLI 15）。R-08 已授权二期收尾 `设计文档/README.md` + `docs/l7/contract-generation-plan.md`；R-03/R-09/R-10 → 主线/Lead；R-06 → CI 待用户；R-05 → 环境待用户；docs-delivery 已接 **task-5 三期**。
- **并行 AI-1 首期验收（2026-12-22，`a8de69bb`，45 文件，无核心/CI/共享改动）**：GL-05 示例集 26/26、教程关键修正（`#`→`//`、`@` 插值、`static` unsafe、`const assert`）；GL-07 只读契约脚本+差异报告（fail=9/warn=1/info=5）；COMMON-01 证据；GL-06 依赖计划（GL-08 host std 阻塞 D1/D4，先 D0）；请求 R-01..R-09。关键：18 §5 属性 26→27（`#[test]` 已可用却标不做）、§8 CLI 14→15（缺 `test`/`termcheck` 等）；**COMMON-01-1 及 01/19/README 的“最终 MIT”已按 D92 统一改为 MITNC-1.0/source-available**。R-01 已授权 docs-delivery 二期修 18 章（仅 18 章，Lead 评审）；GL-06 D0 已授权；R-03/R-04/R-06/R-09 归主线/Lead/用户；R-05 环境待用户；详见 `docs/l9.5/parallel-docs-requests-2026-12-22.md`。docs-delivery 已接 **task-4 二期**。
- **NPU 设计已补（2026-12-22，用户“补设计”；D104）**：新增 `设计文档/25-NPU、GPU与加速器设计.md`（v0.1）+ `19 §4.27 D104` + `22 GAP-32` + 17/24/README/AGENTS/三环指针；设计边界：语言不加 NPU 关键字/张量类型，设备/驱动+用户态运行时+C ABI/FFI+模型/算子，Cap/DMA/IOMMU/签名/隔离，非 TCB、非 Gate-L、阶段后置、BOMB 既有清单不变；**当前仅设计稿，无实现/无真实 NPU 硬件/支持矩阵/性能/认证，GAP-32 开放；不得宣称已支持 NPU**；目标 OQ-NPU-01 待用户/硬件；旧“无专项设计/加速器不做/GPU 不承诺”冲突已清。
- **并行 AI-2 二期验收（2026-12-22，`8951e5c3`，11 文件，无核心/CI）**：发布前检查表（17 §3.6.2 第 4 条未满足）、29 例故障注入全未执行（P0 损失四类无安装级证据）、独立评审 L2/L3 计划、CI 缺口 CI-R1..R11、证据重生成计划（stale 12+missing 2）、F/M/L/E 追踪。新增 **F-05..F-07**（provenance/候选资产审计/发布说明）→ 修复/发布线；**M-07/M-08**（证据绑定候选 commit/Linux 测试 spike）→ 主线；**L-09..L-11** → Lead/用户；**E-13..E-15** → 环境。verify-release 已接 **task-7**（Linux 可移植性 spike 分析）。
- **并行 AI-1 三期验收（2026-12-22，`e83d78a7`，10 文件，无核心/CI）**：R-08 README/契约计划旧状态对齐；R-04 BI 只读对照（**1 fail：18 §1 25→32，Lead 已修**；1 warn 6 个 user_*；无单一源，暂按只读对照+人工维护 03/18）；R-06 CI 最小接入提案+runner（实测约 25.7s；**用户已批准，主线正在落地，见工作树 `.github/ci.yml`/`scripts/check.ps1`**）；R-10 D0 F1–F5 分诊（F1/F2 GAP、F3 设计、F4 GAP、F5 文档）。18 §1 已改 32；contract-bi fail→0（warn 保留）。
- **NPU/GPU 口径清理（2026-12-22 Lead）**：D103 只有“GPU/NPU/加速器 1.0 范围”标签，**无 NPU 专项设计**；已清三环“加速器基础设施不做”、17/19/24/BOMB/Pure 02 旧“GPU 不承诺/可选/后置”、17 旧“宏/L10/…可选非目标”等冲突；17/19/22/24 加 NPU 边界（不得宣称已支持；专项设计/GAP 待补）。用户已问 NPU，答复待其决定是否补设计/GAP-32。
- **用户决定（2026-12-22；Lead 执行）**：① **修复 AI 开工**：F-01 优先（SBOM/许可 MIT→MITNC），F-02/F-03 随后，F-04 环境；门中只读、门后开工；**`待修` 文件当前含主线 B4-R2 WIP，Lead 待主线提交后更新其“待放行”字样；修复 AI 以本 HANDOFF 放行为准**；② **GAP-25 Linux 全量路线**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 10.88.0.1 SSH 需腾讯云微信扫码，非交互不可用；本机 QEMU 在 `C:\Program Files\qemu` 可用于目标机/UEFI 冒烟；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；③ **再派独立评审 AI** `independent-review`（`task-6`，L2/L3，只读，独立于实现/验证）；④ 环境：无外接板卡/干净 VM/Fedora/RHEL/离线/arm64；真机/干净环境继续 **ENV_BLOCKED**，不写通过；⑤ **CI 增项批准**：R-06 最小接入（`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check`）先做；Linux full/nightly/clean Windows/rollback/arm64 分阶段。
- **并行 AI-2 首期验收（2026-12-22，`be3de1cb`，8 文件，无核心/CI/共享改动）**：GL-09/10/11d 矩阵+计划、31 项只读 release readiness 审计、安装产物审计、clean-VM playbook、请求清单已入库。关键发现：**SBOM/许可元数据仍写 MIT（D92 应 MITNC-1.0）**；`dist/out` 与 SHA/commit 不一致；证据元数据漂移/过期；**GAP-25 Linux 全量、独立评审、真机/clean VM 仍缺**；Gate-L 仍 NOT_PASSED。F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E → 环境。详见 `docs/l9.5/parallel-verify-requests-2026-12-22.md`。verify-release 已接 **task-3 二期**（发布前检查表/故障注入/独立评审计划/CI 缺口/证据重生成计划）。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- **修复 AI**：**用户 2026-12-22 已放行开工**；**F-01 优先**（SBOM/许可元数据 MIT→MITNC）、F-02/F-03、F-05..F-07 发布线随后、F-04 干净环境需环境；**B4-R2 已提交、锁空闲；B4-R3 若开 gate 则只读；门后开工**；只修不推新特性。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **主线 B4-R2 完成**（`a76930d7` + `008a7da8`；GAP-25 resolve 快路径；测试 1749；全量门 1749/0/6/146 行/913.2s）；**B4-R3 进行中**（主 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`——R-06/CI 相关，勿抢）。

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）。**B4-R2 完成**（`a76930d7` + 状态提交）：GAP-25 P0 resolve 作用域/名字解析快路径（`declare` 单次 `entry`、跳过缺省 `local_hints`、`resolve_block` 块级预留、`lookup_scoped`/`lookup` 逆序循环、`resolve_path_ctx` 无闭包快路径）——**MIR 逐字节不变**（readall 4k 72,057 行）；同窗口交错 A/B 15 对：readall 40k 配对中位 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→**1749**；precheck 1 次通过（468.5s）+ 全量门 **1749/0/6/146 行/913.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-resolve-scope-fastpath-2026-12-22.md`、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R3 自动开始**。
- **B4-R1 完成**（`0f19c1d7` + 状态提交）：GAP-25 P0 lowering body 临时/分配/快速路径（溢出检查复用同一 bool 临时；容量预留；赋值快速路径）——readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内；**不宣称大幅提速**）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→**1747**；precheck 1 次通过（419.6s）+ 全量门 **1747/0/6/146 行/914.2s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行。**B4-R2 自动开始**（下一轮：GAP-25 resolve/verify1/moves 或功能缺口）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：主线干净（`status/manifest.json` tests=1749；B4-R2 已提交/推送）；`crates`/`scripts`/`Cargo.*` 无主线 WIP。**并行 AI/修复 AI 有自己的 WIP（非主线、未动）**：`docs/manual/**`、`docs/l7/contract-generation-plan.md`、`docs/l9.5/gl-05/06/07/*`、`gl-07-*`、`verify-*`、`ci-*`、`parallel-*`、`docs/l9.5/independent-review-*`、`scripts/contract-*`/`manual-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md` 等——主线不 add、不提交、不回滚。
- **修复 AI**：**已放行开工**（F-01 优先；F-02/F-03 随后；F-04 需环境；门中只读、门后开工；只修不推新特性；见 `待修清单`）。**并行 AI**：docs-delivery / verify-release / independent-review（只写各自范围；门中只读）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理、并行 AI 验收/决策已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **B4 提交/CI**：B4-R1 `0f19c1d7`；B4-R2 `a76930d7` + 状态提交；`27afe491` ci+release **success**；`2e337df0`/`abc64eb6`/`342062b2`/`0f19c1d7`/`10600767`/`30b947d8`/`480a2aec`/`a76930d7` 推送后 CI **待回填**（恢复后统一回填；`a76930d7` 推送后 queued）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

- **主线后续（用户已批准；不打断 B4-R2 当前轮/门）**：R-06 最小 CI 接入（contract-all/manual-verify/manual-tutorial-check 进 check.ps1/CI）→ Linux full job + 测试可移植性 spike（GAP-25/L-01）→ 证据重生成/manifest 刷新；R-03 `termcheck` help、R-10 D0 F1–F5 分诊；M-01..M-10 见请求；按 B4 轮次排。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（B4-R1、B4-R2 完成；**B4-R3 自动开始**；按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略（P0 → 全量门 + 完整 conformance；非 P0 → precheck+定向、每 2 轮/里程碑全量）；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md` + §5 补记）：Lead `342062b2` 已清 1.x 标签（真残留 0；14 L790 为 RPM 文件名）、Android/JNI（03/19/compat 已清）、19/AGENTS 状态行；**仅剩 `14` L1057 `android/` 1 行**（Lead 文档，待 Lead/用户处置；主线未改）。
3. **修复 AI**：用户 2026-12-22 已放行开工（F-01 优先、F-02/F-03、F-05..F-07 随后、F-04 需环境；门中只读、门后开工；只修不推新特性）；`待修` 已更新；**暂停指令：在途小步完成+提交后停，不再开新 F/任务，晚上等恢复**。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。
