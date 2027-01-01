>
> **▶ 用户 2027-01-01（D499–D509）**：b29 已从 B38-R31 续至 **B38 40/40**（现 B39）。**D500** 已落（Gate-E 两级验收、无模式文档页、GE-04 库 dogfood、定位条默认、GAP-21/22 前置、GAP-11 限时 waiver、D94 后置）。**D501/D503/D505**：语言→编辑器→四驱动库→嵌入式通用内核（K0–K3，非 Gate）→Pure（最后阶段、当前搁置）；Man-App 暂搁置；BOMB 在 Pure 后。**许可终稿（D505）**：**除 Pure 外全部 MITNC-1.0**（含三 UI/四驱动/内核/Man-App；可商用+公开源码；反 Anthropic/Claude；source-available 非 OSI）；**Pure 恢复时源码公开但禁止商用**（计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude；恢复前定稿；当前 LICENSE 不改；非 OSI）。**内核定稿**：Man 嵌入式通用内核（Man Embedded Kernel；计划仓库 `Man-embedded-kernel`，K0 才建仓）；K1 = QEMU riscv32 virt + STM32F407G-DISC1，K2 = ESP32-C6-DevKitC-1 + I2C/SPI；K1 后公开源码/示例/移植指南，二进制/Release 仍不发布；不写实现。**D507**：编辑器、三 UI、四驱动 8 仓已公开；**Pure 系统、Man-App 保持私有**；Man-code 原本公开。**D508**：文档 token 瘦身，历史归档 `docs/l9.5/archive/token-slim-2027-01-01/`、备份 `Man大文件\token-slim-2027-01-01\`；不删证据。无付费/不称 clean。
>
> **🧭 用户 10:42–10:58（D495–D498）**：①语言清单全量（1.0=Gate-L+全部语言清单项）；顺序 **语言→编辑器→驱动库**（四驱动库 post-Gate-E；D503：Pure 最后且暂搁置）；Gate-L NOT_PASSED 仍不可开实现。②编辑器**各路径页面独立重写**（非统一界面，仅真可复用组件复用）；模式外功能不存在；**函数定位条每页必备**；首期 EMB/DRV/LIB+项目中心（ISO/APP 设计保留、首期不展示入口）。③全设计文档审阅完成（D498）；④UI/驱动仓只做文档级修订（HOLD 对实现仍有效）；无付费/不称 clean。
>
> **▶ 接管（B39 R10；D473/D513/D514）：b29-takeover 唯一 core writer（旧主线停手不写；b25-takeover 暂停）；B39 已停于 R10/40（R11–R40 不跑）；当前主线 Gate-L 清单优先（b29 写 GL-04b；逐项自检续写；问题交 fixer）；tests 2917；miscompile 991/991；探针 730/6570；不称 clean。**
>
> **▶ B39 检查点：R10 991/991（2010.83s）全量 `miscompile_probes` 全过；HEAD 47cbfcc77；B39 clean 0/10；不称 clean。**
>
> **▶ B38 40/40 收口（2026-12-31）：R1–R40 完成（b29-takeover，D473）；tests 2907；miscompile 981/981；探针 720/6480；矩阵 r1035；B38 clean 0/40；checkpoint 951/961/971/981 全过；B39 待 Lead 通知（不自动开）。**
>

# AGENTS.md — 开工须知（AI 规则唯一入口；2027-01-01 D515 精简版）

> **▶ D514/D515（用户 2027-01-01 ~13:50/13:57）：清单优先 + 能并行全部并行**：停止无限探针/中期大检查；逐项写完整 Gate-L 清单（首项 GL-04b）→轻量自检→无问题直接继续；问题入 open-issues 交 fixer AI；并行车道：b29 核心 GL-04b、manual-writer GL-05 文档、dap-debug GL-11e DAP、std-host GL-08 新文件；共享核心文件不并写；省 token：小读集/grep/无全量门-probes/短报告/写域隔离；全清单写完后统一全量检查/性能/优化/审计/Gate 收口（D91 最终验证阶段恢复）；计划 `docs/l9.5/gate-l-closure-mainline-plan-2027-01-01.md`；19 D514/D515。**

> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI/FSF；排除 Anthropic。见 `LICENSE`。D505：除 Pure 外全部 MITNC；Pure 非商用计划见 §1。
>
> 历史/决策全文：`设计文档/19`、`docs/l9.5/archive/token-slim-2027-01-01/`、`docs/l9.5`、git。本文件只留规则/当前阶段。

## 0. 先读什么（省 token）
1. 本文件 + `HANDOFF.md` + `status/manifest.json` + 当前任务直接相关文件。
2. 查决策：先读 `设计文档/19-当前有效决策速查.md`（约 5.5KB）；完整条文再 grep `设计文档/19`（不整读）；文档地图见 `设计文档/AI-INDEX.md`；查历史/测试：`21`、`KNOWN_PITFALLS`、`17`、`Gate` 只读摘要或 grep；归档默认不读。
3. 当前值只认 `manifest.json` + `HANDOFF.md`；历史数字、21、归档不作当前状态。
4. 体量：AGENTS≤14KB（目标≤10KB）、HANDOFF≤8KB、manifest≤30KB；长内容写 19/docs/l9.5/archive，不堆入口文件。

## 1. 当前口径
- **1.0 = Gate-L + 其余全部设计清单项**（D103/D171）；缺一项不算 1.0；**不发布**；发布仅用户决定（D121–D125）。
- **顺序（D503/D505）**：Gate-L → Gate-E → 四驱动库 → **嵌入式通用内核（K0–K3 里程碑，非 Gate）** → **Pure（最后阶段，当前搁置）**；Man-App 暂搁置；BOMB 在 Pure 后；Gate-L 未过不写实现；不新增 Gate/语法/第六模式/方言；BOMB Must 不删/不静默加。
- **D495–D497/D500**：语言设计清单全量不缩减；编辑器各路径页面独立重写、模式外功能不存在、函数定位条每页必备；Gate-E 两级验收（EMB/DRV/LIB 页面级；DM-EMB/DM-DRV 完整验收后置；GE-04 库 dogfood）；无模式文档页；GAP-21/22 入口硬条件、GAP-11 仅 E0–E1 限时 waiver、E2 前关闭；D94 后置；首期 EMB/DRV/LIB+项目中心（ISO/APP 不展示入口、设计保留）。
- **D505 许可/内核**：**除 Pure 外全部 MITNC-1.0**（语言/编辑器/三 UI/四驱动/内核/Man-App/工具文档示例；可商用+公开源码；排除 Anthropic/Claude；source-available 非 OSI）。**Pure** 恢复时源码公开但禁止商用（计划 **PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款**；恢复前定稿；当前 LICENSE 不改；非 OSI）；Man-App 暂搁置、MITNC。内核：Man 嵌入式通用内核（Man Embedded Kernel，工作名）；计划仓库 `Man-embedded-kernel`、本地 `Man嵌入式内核`（K0 才建仓，不早于四驱动库）；K1 = QEMU riscv32 virt + STM32F407G-DISC1；K2 = ESP32-C6-DevKitC-1 + I2C/SPI；K1 后公开源码/示例/移植指南；二进制/alpha/Release 仍不发布（1.0 全清单+全门+用户明确批准才可破例）；独立产品线、非 Pure 克隆。
- **D507 仓库公开**：公开——Man-code、Man-code-editor、Man-ui-application、Man-ui-pure-system、Man-ui-embedded、Man-driver-core、Man-driver-common、Man-driver-iso、Man-driver-embedded；私有——**Man-pure-system**、**Man-App（未建仓）**；LICENSE 均未改。
- **D508 token 瘦身**：历史归档到 `docs/l9.5/archive/token-slim-2027-01-01/`；备份 `C:\Users\20823\Desktop\Man大文件\token-slim-2027-01-01\`；不删证据、不降质量、不 P0 waiver。
- **边界**：C+4 冻结/D178；C+5=A；C+3/C+2 不动；GAP-35 OPEN（D180 先卸载旧版再装新版）；D196/D108/D109/D112/D113/D185/D186/D193 照旧（详见 19）。
- **红线**：P0 不 waiver；L2；独立复核/verify 不可省；不把 GAP 写成已实现；不宣称未证；安全>性能>简洁>易用；不删证据。
- **当前门况**：Gate-L **NOT_PASSED**；Gate-E BLOCKED_BY_GATE_L；Gate-S（Pure 最后阶段、当前搁置）未开始；1.0 未完成；**GL-05/06/07=1/3（仅 GL-07 CLOSED F1）**；GL-04a/04c 未完成；GAP-03/07/25/FP 2/FP-STRUCT 1/FN-DIFF 3 仍开；IR-83 **OPEN**；D398 待用户；外部人工审计待。

## 2. 角色与写入规则
- **Lead**：计划/评审/验收/文档/状态；**不写 Man 代码**；只写 Lead 文件（19/AGENTS/HANDOFF/manifest/Gate/BOMB/README/规划清单/archive）；不代签、不发布。
- **主线 AI（b29）**：唯一 compiler core writer；新 P0 候选先报 Lead；**D514：逐项写清单→轻量自检→问题入 open-issues 交 fixer→继续；不等 Lead；不刷探针、不跑中期大检查**。**D515 并行**：manual-writer=GL-05 文档、dap-debug=GL-11e DAP、std-host=GL-08 新文件；共享核心文件只 b29 写；各写域见 19 D515/HANDOFF。
- **docs-delivery / verify-release / independent-review / repair**：只写各自范围；不代签、不关 IR/Gate；独立复核/verify 不可省。
- **锁**：共享文件/提交/全量门前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；门中只读、不跑 cargo/check.cmd、不抢全量门；只清自己进程，禁止全局按名杀。
- **提交**：只 add 自己文件；禁止 `git add -A`/`git add .`；不 force/reset/clean；只推 main；不改 remote；失败停报；docs-only 可 `[skip ci]`，code/fix 绝不 skip；每轮单次推送。
- Agent 报告 **≤12 行**（commit/门/CI/计数/风险/更正/待办/路径），长内容只放文件。

## 3. 门/流程 + 加速规则
- **D514 清单优先阶段**：不跑全量门/完整 conformance/全量 QEMU/CI 等待/性能/优化；每项保留编译+fmt+定向测试+diff 自审；既有问题入 `docs/l9.5/open-issues-2027-01-01.md` 交 fixer AI；**全清单写完后进入最终验证阶段，恢复 D91 全量门/完整 conformance/独立复核/verify/L2**；期间不称 clean/不关 Gate/IR；P0 不 waiver。
- **加速（D293）**：门前定向预检；门/CI 并行；复核/verify 批次化；IR-83 同族授权；门/CI 期间 docs/verify/independent 只读/探针。
- **节奏**：D 每 2–3 轮/批次（≤10 行）；AGENTS/HANDOFF 每 5 轮/里程碑或重大事件；manifest 只当前字段；docs 每 5–10 轮；大段历史进 archive/19，不堆入口。
- **成本（D363/D365/D367）**：公开仓标准 runner 免费；当前 $0/无付费；任何可能计费动作先报用户并获明确同意；code/fix 不 skip；不把估计当发票。
- **连续制/自停**：每切片/轮单提交+push；不称 clean；不关 GL/Gate/IR-83；不新开 IR/P0；不预判。

## 4. 四条要求
1. **性能=可预测**：无 GC/异常/RTTI/隐藏分配；与 C/Rust 同量级；真实负载证据。
2. **安全=默认安全**：越界/溢出/未初始化/悬垂/数据竞争=编译错或有定义失败；性能出口显式 `unchecked`/`unsafe`+理由+审计。
3. **简洁**：27 关键字；无分号/`->`/`pub`/宏(v1)/隐式转换；缺能力登记 GAP；L10 宏 1.0 交付但不塞核心。
4. **易用**：`@`、表达式导向、模式糖、强诊断；RAII；糖零成本、无隐藏分配；每 edition 新糖 ≤5。

## 5. 工程/构建/发布
- 规范 01–25；权威=真实行为+实测 > 规范 > 20/21；当前值只认 manifest+HANDOFF。
- 工具链：D53 full 自包含；D61 零残留；D54 产物/大文件不入库（`Man大文件`）；D55 官方=stage0。
- 开发期：不 tag/不发 Release/不 bump；产物仅本地/内部；不提交 target/dist/out/日志/临时/密钥；CI/源码/提交正常。
- 测试：`scripts\check.cmd` 绿；H0 smoke；QEMU/孤儿清理；证据计数与 manifest.tests 对齐；H0–H3 按门。
- 发布红线 D121–D125；`release.yml` 停用；正式发布仅全清单+全门+全测试/验收+用户同意。
- GL-01 glibc 边界（D398 待用户；GL-01/GL-10 未过）：lanc=musl static-pie；完整工具链最低 glibc≥2.38；Rocky 9.9 整体不通过；Rocky 10.3 当前 bundle 复测 PASS；Ubuntu 24.04/Fedora 43 通过；Debian 12 占位；详见 19/21 归档。
- Gitee 镜像私有（CopperCoin/man-lang；PAT 已撤销、SSH only、仅 main）；origin GitHub 不变；详见 19。

## 6. 仓库/平台边界
- UI 三仓：应用+编辑器=`Man应用ui库`（Gate-E）；系统=`pure系统ui库`（Gate-S 后）；嵌入式=`embedded系统ui库`（post-Gate-E）；不混用/不复制。
- 四驱动库：core/common/iso/embedded（post-Gate-E；BSP 不进库；不按驱动改语言）。
- 编辑器：Gate-E；首期只做嵌入式/驱动/库三界面 + 项目中心（D326）；ISO/应用暂缓（设计保留、不删除、不标可选）；现在不写编辑器；E0 起全 Man；无 Android/JNI/NDK/`.so`/`cdylib`。
- 嵌入式通用内核：K0–K3（非 Gate）；K0 才建仓；K1/K2 见 §1；当前不写实现、不新增 Gate。
- Pure：最后阶段（Gate-S；当前搁置）；恢复时源码公开但禁止商用（计划 PolyForm NC+反 Claude；当前 LICENSE 不改；非 OSI）；PC/桌面；`.pck`/`.gm` 非库；安全/可追踪硬 NFR，不夸大绝对安全；白帽可选组件。
- Man-App：暂搁置；许可 MITNC-1.0；待 Pure 恢复时/后按其定位恢复；与 Pure 结合遵守非商用。
- 库/驱动/UI 发布：D98 `.manpkg`/D99 整包验证；当前无 `.manpkg`/验证器/registry。
- 许可：非 Pure 全部 MITNC-1.0（可商用+公开源码、反 Anthropic/Claude、非 OSI）；Pure 恢复时源码公开禁商用（计划 PolyForm NC 1.0.0+反 Claude；非 OSI）；对外不称 OSI 开源。
- 兼容：D93 隔离/可选/非 TCB/可卸载；D94 AOT/胖包；不新增语法/设备特判。命名（D310）：`ManTerm`/`manterm`、`ManShell`/`mansh`；CLI 仅通用术语；未实现/未冻结。

## 7. 文档/状态维护
- 状态：`HANDOFF.md`、`status/manifest.json`、`19`、`规划清单/Man三环Gate清单.md`；B9/B13 等历史台账保留在 docs/l9.5。
- 历史/证据：19、docs/l9.5、archive、git；**不删证据/不降质量/P0 waiver**。
- 体量：AGENTS≤14KB、HANDOFF≤8KB、manifest≤30KB；长内容只写报告/19/archive；入口文件保持精简。
- **防膨胀（D509，自动）**：入口只放当前状态+指针；逐轮细节只进轮报告/台账；17/Gate 留最近 20 条 bullet、21 留最近 10 节、KP 留 P-01..P-24 摘要+最近 10 条 P；超窗自动归档 `docs/l9.5/archive/round-logs/`（`python scripts/trim_docs.py`，幂等）；提交前必须 `python scripts/doc_budget.py` 通过（`--all` 查全仓；超硬上限禁止提交）；硬上限/窗口见 `docs/l9.5/doc-growth-policy.md`；归档是证据不删；不再依赖人工周期清理。
- **省 token**：默认最小读集；17/19/21/KNOWN_PITFALLS/Gate/archive 不整读；历史归档 `docs/l9.5/archive/token-slim-2027-01-01/`；备份 `Man大文件\token-slim-2027-01-01\`。
- 待用户决定：D398 glibc 边界；外部人工审计；白帽启动/Pure 范围/任何 waiver/范围变更；发布与二进制 alpha 需明确批准；Pure 非商用许可文本（恢复前定稿）。
