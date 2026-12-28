> **▶ Lead D429（00:00）：P-462 定级 = GAP-25/GL-11j P1 codegen bug（必修；非新 IR/P0；不关 IR-83；不 waiver）。** `v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR；目标修 l-mir（B17 R35+ 或 B18 第一优先；带 V1–V7 回归；修前缺陷探针不入套件）。B17 34/40（00:00 检查；未到 40/40→未派新 AI；00:30 再查）；D423/D428 不变。
>
> **▶ 用户 22:07（D428）：“晚上十二点再开始查。主线结束后再派新ai接手继续推。”** `schedule-85a871a4…` **00:00 起**每 30 分钟（COUNT=16，至约 07:30）；22:30–23:30 不查；B17 未 40/40 静默；到 40/40 核终稿后自动派 DSH subagent 接 B18 R1–R40；watcher goal 仍 paused；**无需用户消息**；D423 防双写不变。
>
> **▶ 用户 21:53（D423）：B17 40/40 后主线停手、不自动开 B18；Lead 派新 AI 接 B18 40 轮。** B17 继续推完即可；B16 6/40 暂停；B15 40/40 收口。
>
> **▶ 已恢复（2026-12-28 11:54 用户：“主线ai去跑主线了。能并行的直接开。”；D416）**：解除 09:00 高峰暂停；主线（外部 core writer）已去跑主线（11:54 HEAD 15324e4e；B14 R1 未落）；Lead 并行：task-170 verify（Ubuntu strict air-gap/Debian）、task-171 docs（GL-01 Rocky10 同步）、task-172 independent（D398 证据/选项）；**goal 仍 paused（系统不允许模型自恢复；需用户在 goal 恢复）**；不代写 core；无付费。
> **▶ B15 进行中（2026-12-29；D413 连续制；B14 40/40 已收口 → B15 R1 起；goal active；不自行 complete goal）：** B17 34/40（B16 6/40 暂停；B15 收口）。B15 R1–R40 收口（`b15-final-2026-12-29.md`；tests 2025；探针 31 目录/277 `.man`）；**B16-R1–R6 批 84–89（b16r1–r6/）；B17-R1–R34 批 90–123（b17r1–r34/；139/139）**；M1 未达退出；不关闭 GL-04c；**D423：B17 40/40 后停手、不自动开 B18**；**⚠ 待 Lead：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（b17r9-defect/；P-462；未新开 IR/P0；候选缺陷）**；**CI 补记：B16 6/6 success + B17-R1/R3/R5/R6/R7/R8/R9/R10/R13–R21/R23 success + B17-R11/R12/R22 att2（att1 保留：R11 manc audit P-18；R12 QEMU choco；R22 lanc cli ETXTBSY 测试竞态）B15-R25/R26/R27 att1 Windows QEMU choco failure（`QEMU not found`；non-code；保留）→ rerun att2；B15-R25–R27 att2、R28–R35、R37 success；B17-R22/R24–R33 in_progress；**B14：tests 1992；miscompile 68/68；矩阵 129；BI sha `58cd568f…`；M1 非竞争/单线程/x86_64 切片 SL/OC 全条已落（含 call_once/once_get）；未落：SL-2 一般 borrow、性能数字；**锁 busy → 全量门未跑；不称 clean；B14 0/40、B15 0/40、B16 0/6、B17 0/34**；**CI：R15–R26/R28/R30–R34/R35补/R36/R38/R39/B15-R2–R5/R7–R9/R11–R21/R23–R27/R28–R35/R37/R38 success；R10–R14/R35主/B15-R25/R26 att1 failure 保留；R27 att2、R27/R29/B15-R31–R35/R37 in_progress**；B13 40/40 自停（`5697b1ba`；clean 0/40）；B10 28/B11 6/B12 1 停；B9 clean 36/40；IR-83 OPEN；GL-07 F1；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；无付费。
>
# AGENTS.md — 开工须知（AI 规则唯一入口；2026-12-28 精简版）

> **当前：B13 40/40 完成/自停（`5697b1ba`；非 B9）；B13 clean 0/40（全量门未跑；不称 clean）；B10 28/40、B11 6/40、B12 1/40 保留停；B9 40/40 收口、clean 36/40 不变。** Lead D407：task-163 final `a42244a1` 验收（R28–R36 54/54；累计 84/84）；R35 att1 Windows infra failure（QEMU choco 404；tests skipped；非代码）保留；task-166 `770cf09d` 终稿门/R35 rerun 已验收（D410；R35 att2 success、R34/R36 success；clean 仍 0/40）；task-165 `8c4633a6` 终稿审计已验收（D408）；**B14 已宣告（用户 2026-12-28 08:54 纠正：“我的意思是晚上别停”；不再以 40 轮/批次结束为停点；B14 R1–R40；B14 后自动接下一批/下一 Gate-L 关键块；Lead 连续 goal `goal-522f0f38…` active/armed，不自行 complete）；但 08:55 45s 无 B14 R1——外部主线未自动接，需用户发“重开40轮/继续”启动主线；Lead 不写 Man 代码/不启动第二 core writer。****GL-07 CLOSED（F1；整体 1/3）；GL-05/06 0/2；GL-04a/GL-04c 未完成；GL-04c M1 task-147 已批准（v2 `eefb0cbb`）但未开始（3 spikes 前置）；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；D398 glibc 边界待用户确认；不发布/P0 不 waiver/L2；无付费。** 详情：19 D407、B13 终稿 `docs/l9.5/b13-final-2026-12-27.md`。
>
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI/FSF；排除 Anthropic。见 `LICENSE`。
>
> **B13 终稿**：R1–R40；tests **1932→1963**；miscompile **25→56**；探针 31 目录；矩阵 **129**；borrow 179；R-12 11/11；**A65–A68 FIXED**；**C12 CLOSED/UNVERIFIED 0**；CI：**R1–R33 success**（R9 att2；att1 P-18 仅偶发候选保留）；**R34/R36 att1 success**；**R35 att1 infra failure 保留 + 免费 rerun att2 success**；**终稿全量门 PASS（`770cf09d`；GATE_EXIT=0/901s；跑点 265f0e83=5697b1ba+docs/state；contract-all 0 fail/1 warn binary_stale/5；contract-bi 0/0/2；manual-qemu 8/8）仅终稿门证据**；R37–R40 docs-only 自审/终稿；**B13 clean 仍 0/40**。B13 自停，不再自动开新轮。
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
