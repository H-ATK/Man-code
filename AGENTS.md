> **▶ 用户 09:50（D494）：“继续。npm已批”**——`b29-takeover` 已恢复，唯一 core writer；从 **B38-R11（批 935）** 续，B38 40/40 → B39 R1–R40 → 每 40 轮自动续不停；**schedule 仍 0 项**（不检查；仅无法自动续才派新 AI 接力）；dsh-usage **1.15.10 npm 已上线**（gitHead 5637dad）；无付费；不称 clean。
>
> **⏸ D493（01-01 09:45）：B38-R10 收尾（checkpoint 951/0；1830s）；`06a9a5aec`；B38 10/40 暂停；tests 2877；miscompile 951/951；探针 690/6210；矩阵 r1005；全部 AI inactive（running=0）；schedule 0；不 R11/B39；不自动恢复；无付费/不称 clean。**
>
> **⏸ 用户 09:44（D492）：“那就让所有ai本轮结束后先暂停。”** `b29-takeover` **只完成当前 B38-R10（含 R10 checkpoint）即停**；不开始 R11/B39；不新开 CI/门/任务；不自行恢复；schedule 0 项；全部 AI 暂停；等用户明确“继续/恢复”；无付费；不称 clean。
>
> **▶ 用户 08:4x（D490）：“那就不用检查了。等他全部跑完无法自动下一轮的情况下再派新的ai接力就行。”** 已删 schedule（0 项；不再定时核查，09:00 最后一次取消）；**`b29-takeover` 不暂停**，继续自动下一轮/40/40 自动下一批；**只有它确实无法自动下一轮/会话到极限发停点（或用户明确告知）→ Lead 核终稿后派新 DSH subagent 接力**；不主动派 AI/不检查；无付费；不称 clean。
>
> **🌙 用户 22:25（D485）回“设”**：已建**接力检查 schedule** `schedule-af161231-49de-406a-8230-4260f0cbe3d0`（**01-01 00:00–09:00 每 30 分，19 次**）：在推→不动；**停/退完→派新 DSH subagent（无付费）接棒并 40 轮自动续 until 09:00**；不唤醒 b25-takeover；09:00 后不续建；无付费/不称 clean。当前 B33 40/40（R40 checkpoint）→自动 B34。
>
> **▶ 用户 18:03（D483）：“继续”**——`b29-takeover` 已恢复，唯一 core writer；从 **B32-R21（批 705）** 续，B32 40/40 → B33 R1–R40 → 每 40 轮自动续不停；**schedule 仍 0 项**；无付费；不称 clean。
>
> **▶ 用户 11:55（D479）：“继续”**——`b29-takeover` 已恢复，唯一 core writer；从 **B31-R31（批 675）** 续，B31 40/40 → B32 R1–R40 → 每 40 轮自动续不停；**schedule 仍 0 项**；无付费；不称 clean。
>
> **▶ D473（12-31 00:00）：外部主线在 B28 40/40 终稿 `0f0e1d30`（22:32）后 ~1.5h 无提交/无进程/无 B29 → Lead 派新 DSH subagent `b29-takeover` 为唯一 core writer；从 B29-R1（批 565；tests 2508；miscompile 582/582；矩阵 r636）起，B29 40/40→B30 40 轮自动续；旧主线不得再写；b25-takeover 仍暂停；29 WIP 不动；无付费；不称 clean。**
>
> **▶ 接管（B38 R10；D473；⏸ 暂停 D492）：b29-takeover 唯一 core writer（旧主线停手不写；b25-takeover 暂停）；B38 10/40（暂停，恢复等用户）；HEAD R10 `dc57555d6`（+ Lead D492 `4275e0c50`）；tests 2877；miscompile 951/951；探针 690/6210；R10 全量 checkpoint 951/0（1830s）；不称 clean。**
>
> **▶ B37 40/40 收口（2026-12-31）：B37 R1–R40 完成（b29-takeover，D473）；tests 2867；miscompile 941/941；探针 680/6120；矩阵 r995；B37 clean 0/40；R10/R20/R30/R40 全量 checkpoint 全过（911/921/931/941）；不停，自动开 B38 R1。**
>
> **▶ B36 40/40 收口（2026-12-31）：B36 R1–R40 完成（b29-takeover，D473）；tests 2827；miscompile 901/901；探针 640/5760；矩阵 r955；B36 clean 0/40；R10/R20/R30/R40 全量 checkpoint 全过（871/881/891/901）；不停，自动开 B37 R1。**
>
> **▶ B35 40/40 收口（2026-12-31）：B35 R1–R40 完成（b29-takeover，D473）；tests 2787；miscompile 861/861；探针 600/5400；矩阵 r915；B35 clean 0/40；R10/R20/R30/R40 全量 checkpoint 全过（831/841/851/861）；不停，自动开 B36 R1。**
>
> **▶ B34 40/40 收口（2026-12-31）：B34 R1–R40 完成（b29-takeover，D473）；tests 2747；miscompile 821/821；探针 560/5040；矩阵 r875；B34 clean 0/40；R10/R20/R30/R40 全量 checkpoint 全过（791/801/811/821）；不停，自动开 B35 R1。**
>
> **▶ 历史检查点：B37 R10 911/0、R20 921/0、R30 931/0、R40 941/0；B36 R10 871/0、R20 881/0、R30 891/0、R40 901/0；B35 R10 831/0、R20 841/0、R30 851/0、R40 861/0；B34 R10 791/0、R20 801/0、R30 811/0、R40 821/0；B33 R10 751/0、R20 761/0、R30 771/0、R40 781/0；B32 R10 711/0、R20 721/0、R30 731/0、R40 741/0；B29 R10 591/0、R20 601/0、R30 611/0、R40 621/0；B28–B25 检查点见台账/git。**
>

# AGENTS.md — 开工须知（AI 规则唯一入口；2026-12-28 精简版）

> **当前：B13 40/40 自停（`5697b1ba`；非 B9）；B13 clean 0/40（全量门未跑；不称 clean）；B10 28/40、B11 6/40、B12 1/40 保留停；B9 40/40、clean 36/40 不变。** Lead D407：task-163 final `a42244a1` 验收（84/84）；**GL-07 CLOSED（F1；1/3）；GL-05/06 0/2；GL-04a/GL-04c 未完成；GL-04c M1 task-147 已批准（v2 `eefb0cbb`）；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；D398 待用户；不发布/P0 不 waiver/L2；无付费。** 详情：19、`docs/l9.5/b13-final-2026-12-27.md`。
>
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI/FSF；排除 Anthropic。见 `LICENSE`。
>
> **B13 终稿**：R1–R40；tests 1932→1963；miscompile 25→56；矩阵 129；borrow 179；R-12 11/11；CI R1–R33 success + R34/R36 + R35 att2 success（att1 failure 保留）；终稿全量门 PASS（`770cf09d`；GATE_EXIT=0/901s；contract-all 0 fail/1 warn；contract-bi 0/0/2；manual-qemu 8/8）仅终稿门证据；**B13 clean 仍 0/40**；B13 自停。
>
> 历史/决策全文：`设计文档/19`、B9 台账、`docs/l9.5`、git。本文件只留规则/当前阶段。

## 0. 先读什么
1. `HANDOFF.md`（当前状态/下一步/待用户决定）
2. `status/manifest.json`（当前值；≤30KB）
3. 本文件
4. `规划清单/Man三环Gate清单.md`、`规划清单/Man语言-待修清单.md`
5. `设计文档/19`（按 § 查，不整篇读）
- 当前值只认 `manifest.json` + `HANDOFF.md`；21/`docs/l6`/`docs/l7`/`docs/l9.5` 是历史/证据，不从历史数字猜。

## 1. 当前口径
- **1.0 = Gate-L + 其余全部设计清单项**（D103/D171）；缺一项不算 1.0；**不发布**；发布仅用户决定（D121–D125；无 Release/dev-latest；`release.yml` disabled）。
- **顺序**：Gate-L → Gate-E → Gate-S；Gate-L 未过不写编辑器/UI/驱动/Pure 实现；不新增 Gate/语法/第六模式/方言；BOMB Must 不删/不静默加。
- **边界**：C+4 冻结/D178；C+5=A；C+3/C+2 不动；GAP-35 OPEN（D180 先卸载旧版再装新版）；D196/D108/D109/D112/D113/D185/D186/D193 照旧（详见 19）。
- **红线**：P0 不 waiver；L2；独立复核/verify 不可省；不把 GAP 写成已实现；不宣称 Gate-L/1.0/clean 未证；安全>性能>简洁>易用；不删证据。
- **当前门况**：Gate-L **NOT_PASSED**；Gate-E BLOCKED_BY_GATE_L；Gate-S BLOCKED_BY_GATE_E；1.0 未完成；**GL-05/06/07=1/3（仅 GL-07 CLOSED F1）**；GAP-03 2/GAP-07/GAP-25/FP 2/FP-STRUCT 1/FN-DIFF 3 仍开；IR-83 **OPEN**；D398 待用户确认；外部人工审计待。

## 2. 角色与写入规则
- **Lead**：计划/评审/验收/文档/状态；**不写 Man 代码**；只写 Lead 文件（19/AGENTS/HANDOFF/manifest/Gate/BOMB/README/docs 索引）；不代签、不发布。
- **主线 AI**：唯一 core writer（l-borrow 热区）；B9 R1–R40、B13 R1–R40 已收口；新 P0 候选先报 Lead（**IR-83 同族残留/FP 例外**：可直接写入 IR-83/台账并带入下一轮，不自行关闭 IR；新 IR/新 P0 族仍报 Lead）。**B13 自停；B14 已宣告、待主线 R1（用户 08:54 纠正后；需用户发“重开40轮/继续”启动外部主线；不再因 40/40 或批次结束停）。**
- **docs-delivery**：GL-05/06/07 + 手册/交付；只写自己范围；每 5–10 轮/里程碑一批；教程 v0.3.2/HTML 254,082 冻结（未指令不改）。
- **verify-release**：GL-09/10/11d + 安装/CI/Linux/真机；独立复现；只写自己 docs/scripts；不代签/不关闭。
- **independent-review**：Gate-L/1.0 就绪度/证据 L2/L3 独立审计；只读；只写 `docs/l9.5/independent-review-*`；不实现/不代签/不关闭。
- **repair**：只修；task-62/GAP-35 待窗口；不碰核心/WIP/候选树。
- **锁**：共享文件/提交/全量门前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；门中只读、不跑 cargo/check.cmd、不抢全量门；只清自己启动的进程，禁止全局按名杀。D407：过期锁（mtime 23:11、1B、无进程）Lead 核后已回收供 task-166。
- **提交**：只 add 自己文件；禁止 `git add -A`/`git add .`；不 force/reset/clean；push 只推 main；不改 remote；失败停报。Gitee 镜像为用户授权例外（D291），GitHub origin 不变。
- Agent 报告 **≤12 行**（commit/门/CI/计数/风险/更正/待办/路径），长内容只放文件。

## 3. 门/流程 + 加速规则（D293）
- **每轮保留**：全量门 `scripts\check.cmd`、CI、回填、回归/R-12/borrow、独立复核/verify、L2；**P0 不 waiver**。
- **加速**：①门前定向预检（`real_bench` 含 `sort_heap --check`、`borrow_soundness`、l-borrow/l-mir/l-hir、clippy）；②门/CI 并行，均成功才算 clean；③复核/verify 批次化；④IR-83 同族授权；⑤并行（门/CI 期间 docs/verify/independent 只读/探针；不重复重建）。
- **节奏**：D 每 2–3 轮/批次（≤10 行）；AGENTS/HANDOFF 每 5 轮/里程碑或重大事件；manifest 只当前字段（≤30KB）；docs 每 5–10 轮。
- **D325–D355**：B9 40/40 收口；clean 36/40（R1–R32、R37–R40；P36a/P36c clean；P36b/P36 不 clean；FN-OPEN 0；IR-83 OPEN）；详见 19/台账。
- **D363/D365 成本**：Man-code 长期公开（标准 runner 免费）；docs/state-only `[skip ci]`/合并；**code/fix 绝不 skip**；每轮单次推送；不恢复私有 CI 不限额；不把估计当发票；不代付。
- **D367 预审批**：任何可能计费动作先报用户并获明确同意；默认公开仓+本地+无支付方式+$0 预算；**当前无欠款**；无同意不做。**当前无付费。**
- **B13 加速/自停**：每轮单次推送；B13 R37–R40 收尾 docs-only；**B13 clean 0/40**（锁 busy、全量门未跑；不追溯）；终稿门仅作终稿证据。**D413/D414：B14 已宣告但待主线 R1（外部未自动接；需用户启动）；连续制：不再因 40 轮/批次结束停，Lead goal 不自行 complete。**

## 4. 四条要求（D73–D75/D90）
1. **性能=可预测**：无 GC/异常/RTTI/隐藏分配；与 C/Rust 同量级；真实负载证据。
2. **安全=默认安全**：越界/溢出/未初始化/悬垂/数据竞争=编译错或有定义失败；性能出口显式 `unchecked`/`unsafe`+理由+审计。
3. **简洁**：27 关键字；无分号/`->`/`pub`/宏(v1)/隐式转换；缺能力登记 GAP；L10 宏 1.0 交付但不塞核心。
4. **易用**：`@`、表达式导向、模式糖、强诊断；RAII；糖编译期去糖、零成本、无隐藏分配；每 edition 新糖 ≤5。

## 5. 工程/构建/发布
- 规范 01–25；权威=真实行为+实测 > 规范 > 20/21；当前值只认 manifest+HANDOFF。
- 工具链：D53 full 自包含；D61 零残留；D54 产物/大文件不入库（`Man大文件`）；D55 官方=stage0。
- 开发期：不 tag/不发 Release/不 bump；产物仅本地/内部；不提交 target/dist/out/日志/临时/密钥；CI/源码/提交正常。
- 测试：`scripts\check.cmd` 绿；H0 smoke；QEMU/孤儿清理；证据计数与 manifest.tests 对齐；H0–H3 按门。
- 发布红线 D121–D125；`release.yml` 停用；正式发布仅全清单+全门+全测试/验收+用户同意。
- **Gitee**：`CopperCoin/man-lang`（私有；仅 main；SHA-1；HEAD 33ee2db7 历史）；origin GitHub 不变；后续同步需转换；PAT 已撤销；用户授权例外（D291）。
- **GL-01 glibc 边界（D398/D402/D403，待用户）**：**lanc 本体=musl static-pie，无 glibc 动态依赖**；**完整工具链最低 glibc ≥2.38**（libstdc++.so.6 2.38/2.36、libgcc_s 2.35）；**Rocky 9.9：lanc/安装/rpm/回滚可运行；完整工具链不支持；整体不通过**；**Rocky 10.3 当前 bundle 复测 PASS（task-168；strict air-gap 62/0/3；doctor 0/0；tar/rpm/D180 通过；--run ENV；deb 未测）**；Ubuntu 24.04/Fedora 43 通过；旧 F-04 33/0/1 保留；Debian 12 镜像占位；Ubuntu strict air-gap 未做；旧 lanc≥2.39 历史化；**D398 仍待用户；GL-01 未关；GL-10 未过**。

## 6. 仓库/平台边界（摘要）
- UI 三仓：应用+编辑器=`Man应用ui库`（Gate-E）；系统=`pure系统ui库`（Gate-S 后）；嵌入式=`embedded系统ui库`（post-Gate-E）；不混用/不复制。
- 四驱动库：core/common/iso/embedded（post-Gate-E；BSP 不进库；不按驱动改语言）。
- 编辑器：Gate-E；首期只做嵌入式/驱动/库三界面 + 项目中心（D326）；ISO/应用暂缓（设计保留、不删除、不标可选）；现在不写编辑器；E0 起全 Man；无 Android/JNI/NDK/`.so`/`cdylib`。
- Pure：Gate-S；PC/桌面；`.pck`/`.gm` 非库；安全/可追踪硬 NFR，不夸大绝对安全；白帽可选组件。
- 库/驱动/UI 发布：D98 `.manpkg`/D99 整包验证；当前无 `.manpkg`/验证器/registry。
- 兼容：D93 隔离/可选/非 TCB/可卸载；D94 AOT/胖包；不新增语法/设备特判。
- **命名（D310）**：`ManTerm`/`manterm`、`ManShell`/`mansh`；`CLI` 仅通用术语；未实现/未冻结（Pure/Gate-S 后；Gate-L/Gate-E 未过，不写实现）。

## 7. 文档/状态维护
- 状态：`HANDOFF.md`、`status/manifest.json`、`19`、`规划清单/Man三环Gate清单.md`；B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；B13 台账 `docs/l9.5/mainline-40-rounds-2026-12-27-b13.md`。
- 历史：19/台账/`docs/l9.5`/git；瘦身副本 `Man大文件\token-slim-2026-12-27\`；**不得为省 token 删证据/降质量/P0 waiver**。
- 体量：AGENTS ≤14KB、HANDOFF ≤8KB、manifest ≤30KB；长内容只写报告/19。
- **当前归档**：B9 40/40 收口、clean 36/40；B13 40/40 自停、clean 0/40；B10 28/B11 6/B12 1 停；P36a clean/P36b 不 clean/P36c clean/P36 不 clean；IR-83 OPEN；**GL-04c M1 设计 v2 `eefb0cbb` 已批准（task-147 未开始；3 spikes 前置；M1 仅非竞争验收；不关闭/不新开 IR/P0/不称安全）**；D398 待用户；外部审计待。
- 待用户决定：D398 glibc 边界（最低 glibc/是否做旧 glibc LLVM）；是否/何时开 B14（B13 已自停）；发布/编辑器提前/白帽启动/Pure 范围/任何 waiver/范围变更；无明确同意不发布/不 waiver/不改 1.0/BOMB。
