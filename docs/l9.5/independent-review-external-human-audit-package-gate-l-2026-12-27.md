# Gate-L 外部人类独立审计材料包/索引（task-121；D361；2026-12-27）

> **角色/性质**：独立评审 AI `independent-review`（L2 只读；只写 `docs/l9.5/independent-review-*`）为**用户安排的外部人类审计员**准备的**材料索引与审计入口**；**本文件不是审计、不是签核、不是 Gate-L 通过、不是 clean 声明、不是 IR 关闭、不是发布**。**外部人类审计员由用户安排**；AI（Lead/主线/verify/independent）的 L2/L3 审计**不等于外部人类审计**。
> **基线（快照）**：`2026-12-27` 18:0x；仓库 `H-ATK/Man-code`（**public**，D353）；`main` HEAD 以 `git rev-parse HEAD` 为准（本包撰写时 `0d59e191`；此前 `0e51e073` D361）；B9 40/40 收口、clean 36/40；B10 2/40（非 B9）；**Gate-L NOT_PASSED**；**IR-83 [P0] OPEN**；v56；**GitHub releases=0/远端 tags=0（公开仓无发布/tag；本地 clone 有旧 tag `dev-latest`/v0.1.0–v0.5.0，未推远端；不构成发布）**；`release.yml` disabled；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **用户决定/边界（D361，`0e51e073`）**：core-first 确认；UEFI 默认 = EFI stub + QEMU-OVMF 工作项（task-122；物理 UEFI 真机 ENV_BLOCKED）；clean VM **Linux 先**（task-120 verify；Windows 后、需用户窗口/UAC）；**外部人类审计材料包（task-121，本文件）**；**GL-10 按现政策不发布/发布与回滚政策另行明确**；COMMON-01 外部用户实际使用仍开放；B10 2/40（R1 A40 FIXED；R2 A47 FIXED；R1 CI 4/4；R2 CI 进行中）；不扩大授权；不把“确认”当作发布/waiver/通过授权。

## 0. 给外部审计员的一页摘要（先读）

1. **审计对象**：Man 语言 Gate-L（1.0 语言环）就绪度与证据；仓库 `H-ATK/Man-code`（public）；范围含 GL-01、GL-04a–f、GL-05、GL-06、GL-07、GL-08、GL-09、GL-10、GL-11a–k、COMMON-01、P0 GAP-03/07/25、P1 GAP-28–31、GAP-35；以及 B9/B10 clean 声明、IR-83、FP/FN-DIFF/GAP 分类与 ENV/NEEDS_USER/BLOCKED。
2. **当前独立评审结论（仅材料，不是审计）**：**Gate-L NOT_PASSED；0 项可签核**；**P0 GAP-03/07/25 OPEN（不 waiver）**；GL-09/GL-10 未过；GL-04b/e/GL-08/GL-11d/e/f/h/k/GL-06/COMMON-01 未做；B9 40/40 收口、**clean 36/40**（R1–R32、R37–R40；**R33–R36 不 clean**；P36a clean/P36b 不 clean/P36c clean/P36 不 clean；40/40 clean 不成立）；B10 2/40（非 B9）；**IR-83 OPEN**（关闭留 Gate-L/GAP-03 阶段，P0 不 waiver）。
3. **外部审计要独立做的事（不是复述 AI 报告）**：核对基线/哈希/公开 CI；抽查或重跑门/测试/探针；独立采样验证 Gate-L 各清单项与 B9/B10 clean 判定；检查 P0/IR-83 与 FP/FN-DIFF/GAP 分类是否诚实；核对 ENV/NEEDS_USER/BLOCKED 与未做项；核对是否无发布/P0 waiver/无越界；对关键源码（借用/闭包/移动检查）做独立代码审查；出具**自己的**审计范围/抽样/发现（按严重度）/未验证/结论。
4. **独立性**：主链、verify、independent、Lead 均为 AI 且同仓协作；**AI 的“独立评审/verify”是项目内 L2/L3 证据等级，不是外部人审**；外部审计员应保持独立（未参与构建/验收/修复），不以任何 AI 报告替代自身判断；AI 不代签、不预设外部审计结论。
5. **证据可达性**：仓库内报告/JSON/探针/矩阵/CI 公开可查；**本地 raw 证据**（`Man大文件` 下的部分 raw、VM 镜像、门日志、真实硬件/开发板）**不在公开仓库**，需用户/Lead 决定是否提供或由审计员重跑；不可达项应按“未验证/受限”如实记录，不得以 AI 报告替代。

## 1. 材料包结构/读法

- **本文件**（入口/索引/边界/审计协议）；机器可读索引：`docs/l9.5/independent-review-external-human-audit-index-2026-12-27.json`（状态、开放项、FP/GAP、关键证据路径+SHA-256、CI/commit、ENV/NEEDS_USER/BLOCKED、审计问题清单）。
- **状态口径**：当前值以 `status/manifest.json` + `HANDOFF.md` 为准；本包为 2026-12-27 18:0x 快照，B10 正在运行、状态会移动；审计应**固定基线 commit**（本包基线 `0d59e191`；B9 终稿 `51cf74d2`/`5ab25f26`，P36 终稿 `9b03b5a3`；B10-R1 `d1ba3023`/回填 `72248415`；B10-R2 `4c3b5cb6`/回填 `ca25ee99`）并记录任何更新。
- **工作树注意**：本包撰写时工作树有**未提交 B10-R3 WIP**（`crates/l-borrow/src/check.rs`、`crates/lanc/tests/borrow_soundness.rs` 修改）与其他未提交 docs/杂项；**基线以提交/CI 为准，WIP 不作为证据**；外部审计请 `git status` 核对并只审固定 commit（或 Lead 指定的新基线）。

## 2. Gate-L 清单项状态（材料索引；详见任务 114 矩阵/任务 115/116）

**状态词**：🟡 部分/未完成；⬜ 未做/未启动；ENV=ENV_BLOCKED；NEEDS=NEEDS_USER。**全项当前均不可签核**；验收=清单全项落地+证据可复核+独立/verify+门/CI（适用时）+P0 处置，不把 GAP/FP 写成已验证。

| 项 | 状态 | 已有证据（入口） | 主要缺口 | 阻塞/依赖 | 谁 |
|---|---|---|---|---|---|
| GL-01 1.0 门 | 🟡 未过 | CI 4/4（R31 `52069690900`、R32 `52073235904`、R36 `52080147547`、R40 `52083678580`）；Linux full 绿；QEMU 8/8；安装/更新 fixture（D180 157/0、25/0、19/0、手工 5/5）；C3/C4 旧 clean VM；conformance/real_bench/H3/独立评审 | 完整真实负载性能门（D73/GAP-13；多机/RSS）；当前树干净 Windows/Linux VM；Fedora/RHEL/arm64/离线/回滚；**P0 GAP-03/07/25 未关**；Tier 1；外部审计 | P0；clean VM 窗口（Linux task-120 进行中；Windows 需用户 UAC）；真机/多机 ENV；GAP-35 OPEN；GL-05/06/07；GL-10 | verify+repair+用户+主线 |
| GL-04a RAII/Drop | 🟡 | drop/use-after/double-drop；字段级/整根/Box drop 标志（B2-R4/R9/R10）；字段级部分移动/for 借用/替换析构；borrow_soundness 170；`init_flow`/`replace_drop`/`for_borrow`/`box_*` | **Drop trait、pattern binding、泛型 move、panic=abort 规则**；字段级/复杂重初始化残余 | GAP-03 残余/GL-11i/panic=abort 语言规则 | 主线 B10 |
| GL-04b 用户泛型 | ⬜ | 内建泛型 Option/Result/Vec/Box/HashMap 部分 | 单态化、mangling、预算、去重；用户泛型整体 | 设计/GL-11a/GL-04e | 主线 B10+Lead |
| GL-04c 并发/内存模型 | 🟡 | ISR/原子序/Send-Sync/CriticalSection/Shared/owned enum 部分（R142–156 等）；`atomics`/`isr_*`/`shared*`；23 章部分 | 线程模型、数据竞争、SMP/内存模型、23 章完整；真机/QEMU SMP/DMA/IOMMU；litmus | GAP-03/23；GL-11f 硬件；GL-09 | 主线 B10+用户硬件 |
| GL-04d Cap 撤销/UserPtr | 🟡 | Cap 构造/审计/反伪造；UserPtr/UserSlice/copy in-out/range/fail-closed（R27–R29）；`user_*`/`cap_lifecycle` | **Cap 派生/撤销/epoch、独立页表/CR3、syscall copy/validate、ABI 版本、共享/设备能力**；GAP-07 | **GAP-07 P0**；GL-11g；用户/内核环境 | 主线 B10+verify |
| GL-04e 包可见性 | ⬜ | 单包 `#[internal]` | 跨包 `#[internal]` 发射点+负例；包验证 | GL-04b/包模型 GAP-22/11；D98/D99 无 | 主线 B10 |
| GL-04f 语法人体工程学 | 🟡 | 元组/单元素元组/for 解构/`@` 部分/表达式导向/fmt 基础（B2-R5 等） | `@`/模式糖/fmt 折行完整；GAP-19 | 设计；不新增语法红线 | 主线 B10+Lead |
| GL-05 参考手册/清单/教程 | 🟡 | 教程 v0.3.2/HTML 254,082 冻结；manual-verify 26/26；blocks 34/34；完整块 11/11；片段 39（28/28）；QEMU 8/8；参考手册 14/15/16/17 已同步 B9 R21–R40（task-117 `ebd1f6fc`，B2）；contract-all/manual 检查入 check/ci | 完整清单/单一源/生成式对照；教程覆盖（UART 驱动等）；“只读能写代码”未达；真机/arm64/干净 VM/Linux ENV；GL-05 未关闭 | docs task-116/117（已验收）/118（已验收）/119；**B5 HTML 未授权**；B6 后做；教程冻结 | docs-delivery |
| GL-06 Dogfood 预演 | ⬜ 未完成 | D0–D0.8：18 模块/91 tests/5,355 行（测试 2,667+代码注释≈2,359+空行 329；证据 2026-12-24，此后未重跑）；D1–D4 等 GL-08；文件 I/O/LSP stdio/双端/性能未做 | **≥5k 行非平凡程序（建议编辑器核心）**；Windows/Linux 上 `lanc`+LSP/DAP/fmt/pkg；借用误报/千行/缺库/卡点/性能记录；**D1–D4 依赖 GL-08**；**D0 行数含测试/注释≠达标**；非 UI 范围与 Gate-E 边界需 Lead 决定 | GL-08；GL-11e；Gate-E（D326 首期 EMB/DRV/LIB；不提前 UI）；**B3 task-119 等 B10 R3 空窗**；**最长筹备项** | Lead 决策+docs/主线 |
| GL-07 契约生成化 | 🟡 | 诊断码 `codes::ALL`→18 章生成；关键字契约；attrs/CLI/diag contract-all PASS（fail=0 warn=1 info=5）；task-118 B4：R-11（18 §7 补 BI-30 hashmap_entries）、BI-30 状态格、contract-bi **0 fail/0 warn/2 info**、9 source-missing 归类 planned/未实现、证据归档 `gl-07-contract-all-2026-12-27.*`/`gl-07-bi-contract-2026-12-27.*`/`gl-07-b4-r11-bi30-classification-2026-12-27.md`；CI 接入 | 生成式对照（属性/CLI/BI）；CI `git diff --exit-code` 实跑；JSON 归档时效；GL-07 未关闭 | docs task-118 已验收；B4 完成；B5 未授权；B6 后；CI | docs+Lead |
| GL-08 平台契约/host std | ⬜ | 规范 24 章；仅 G8-0（OOM→panic）、G8-3（启动契约/GAP-18 关闭） | core/alloc/std 分层、allocator/Region/OOM（GAP-17）、host std 最小 API、freestanding 契约、PlatformSpec/E-PLATFORM-*、FFI/原生链接（GAP-10/20）、host 侧验收 | GAP-17/10/20；GAP-35；GL-11c/h；GL-09 生命周期/ABI；GL-11d | 主线 B10+verify |
| GL-09 地基硬化门 | ⬜ 未过 | 借用 soundness 170；B9 FN 修复/clean 36/40；ISR/原子/Send-Sync/Shared 部分；conformance/diff/QEMU/real_bench/H3；Linux full；AI 独立评审；矩阵 2A–2G；GAP-25/L-01 Linux 子项关闭 | 语义/借用/并发完整（GAP-03；GL-04c；SMP）；能力/地址空间（GAP-07/GL-04d）；生命周期/分配（GL-04a+GL-08）；ABI/FFI；工程模型；调试；编译器正确性（GAP-25）；GL-05/06/07；**外部人类审计**；P0 三族未关 | P0 GAP-03/07/25；GL-04a/c/d；GL-08；GL-11e/f/j；GL-05/06/07；真机/外部审计 ENV/NEEDS | 主线+verify+docs+Lead+**用户外部审计** |
| GL-10 稳定性门 | ⬜ 未过 | O 级/差分/五档/H2/real_bench/H3；Linux full CI；可复现/哈希/SBOM 部分；无自动更新/遥测；C+4 冻结 | 语义/版本稳定（GAP-09 edition/弃用/迁移）；ABI/布局（GAP-10/20）；编译器行为（GAP-25）；**发布/更新/回滚（GAP-12：可复现独立核、哈希/SBOM、回滚、离线、工具链固定）**；数据损坏 P0 演练；升级/降级/回滚 smoke+ABI/布局回归+全 O/多目标一致+签核 | **用户发布/回滚政策（release.yml disabled D121–D125；GL-10 不发布）**；GAP-25/09/10/20；干净 VM/离线（NEEDS）；GL-11k；当前树 clean VM 缺 | Lead+用户+verify+主线 |
| GL-11a 编译期/静态（GAP-28） | 🟡 | const 标量/运算/转换、数组长度、嵌套聚合、enum、const fn（循环/有界递归）、assert、size/align/offset、static 字符串/指针/函数指针/前向/别名链（R1–R19 等；18 套 const 测试） | **const 泛型、完整 const eval、位域/寄存器布局（OQ-U-05/06）、受限代码生成、体积/编译时间预算**；GAP-28 未关 | 设计；GL-04b/泛型；GL-10 | 主线 B10+Lead |
| GL-11b NLL（GAP-29） | 🟡 | MIR 后向 may-活跃性、NLL/驱动回归、诊断（R23–R24 等；`nll`/`nll_driver`） | 真实驱动/内核借用回归全量；边界；GAP-29 未关；真实代码（Gate-E/S 后） | GAP-03；真实驱动证据后置 | 主线 B10+verify |
| GL-11c 系统服务 std（GAP-30） | 🟡 | Box（多级/自动解引用/for-each/owned）、HashMap 第三刀、String/Vec 部分、vec_*/string_* 扩展（R25–R26 等） | host std/allocator/TLS/threads；std 系统服务；async/事件循环；`no_std`/`#[no_alloc]` 保持；HashMap 聚合值；GAP-30 未关 | **GL-08**；GAP-17/10；GL-11h | 主线 B10+verify |
| GL-11d 真机/性能/独立验证（GAP-31） | ⬜/ENV | QEMU 五档、real_bench 单机、C 基线/校验和；AI 独立评审；无真机 | x86_64 真机+UEFI、Cortex-M/SBC、SMP/中断/DMA/IOMMU 真机、真实驱动/内核/Pure dogfood、真实负载性能（多机/RSS/真机）、外部人类审计；**EFI stub+QEMU-OVMF 工作项 pending（task-122）**；UEFI stub 尚无 | **物理 UEFI/开发板/串口/arm-none-eabi ENV_BLOCKED**；Pure/驱动 BLOCKED 门序；**外部人类审计由用户安排**；性能协议/多机待定 | verify+用户+后续 |
| GL-11e 调试/测试/工具链 | ⬜/🟡 | DAP 107、lanc test 26、CI/Linux、conformance 工件、安装/更新 fixture、QEMU 8/8、旧 clean VM | DAP 多帧/CFI/完整变量/panic 帧；lanc test 完善；当前树干净 Windows+Linux VM；证据脚本化 | clean VM 窗口（task-120 Linux 进行中；Windows 需 UAC）；GAP-24；GL-01/10；GAP-35 | verify+repair+用户 |
| GL-11f SMP/内存模型/ISR/DMA/IOMMU | ⬜ | 语言级 ISR/原子/Send-Sync/CriticalSection/Shared 部分；无 SMP/真机 | SMP 锁/优先级反转/弱内存/litmus/超时取消；DMA/IOMMU/真机中断 | **ENV_BLOCKED**（硬件/多核）；GAP-03/23；GL-04c | 主线+用户硬件 |
| GL-11g Cap/UserPtr/地址空间 | 🟡 | Cap 构造/审计/反伪造；UserPtr/UserSlice/copy/range（R27–R29）；GL-04d 部分 | Cap 派生/撤销/epoch、页表/CR3、syscall copy/validate、共享/设备能力、ABI 版本 | **GAP-07 P0**；GL-04d；内核/用户态环境 | 主线+verify |
| GL-11h FFI/ABI/host std/PlatformSpec/allocator | ⬜ | 32 位 malloc ABI/堆容器、FFI 基础部分；TLS/线程未做；GL-08 仅 G8-0/G8-3 | C ABI 稳定、回调/varargs/unwind、TLS/线程、allocator/Region、PlatformSpec、C 库/固件链接（GAP-10/20）；GL-08 全量 | GAP-10/20；GL-08；GL-11c；GAP-35；真机/固件链接 | 主线+verify |
| GL-11i Drop/RAII/panic=abort | 🟡 | 混合路径 drop 标志、字段级/Box 路径（B2-R4/R9/R10）；GL-04a 部分 | Drop trait、泛型 move、pattern binding、panic=abort 清理；复杂重初始化残余 | GL-04a；GAP-03；panic=abort 规则 | 主线 |
| GL-11j 编译器正确性 | 🟡 | conformance 15、Man↔C/exit diff 12、O1/O3 10 路、-Os 6 路、QEMU 五档、H2 8、R-12 11/11、Linux full CI、miscompile probes 8、H3、elf-repro/provenance（非签名） | **GAP-25 整体未关**：错编译检测体系化、多目标/多架构矩阵、全 O/目标 CI、可复现独立核、独立验证/证据脚本化、外部审计；GL-11j 收口 | **GAP-25 P0**；multi-target/真机；CI 长期；GL-09/10；外部审计 | 主线+verify+用户 |
| GL-11k 稳定/ABI/edition | ⬜/🟡 | C+4 冻结（DEFERRED）；edition 声明；无自动更新/遥测；MITNC | ABI/驱动/内核 ABI 稳定、edition/弃用/迁移/回滚、GL-10、发布/更新纪律（GAP-09/12） | **GL-10**；GAP-09/10/12/20；**用户发布决策**（不发布） | Lead+用户+主线 |
| COMMON-01 开源/可信/实际使用 | ⬜ 未签核 | MITNC-1.0（10 仓一致）；无收费墙/账号/遥测/广告；可复现/哈希/SBOM 部分；Man-code 长期公开；Gitee 私有镜像；GitHub releases=0/远端 tags=0（本地旧 tag 未推） | **实际使用证据链（市场用户按文档可复现/可用；内部 dogfood 不算）**；可复现独立核/SBOM 完整；离线/回滚；逐项诚实签核（各仓）；外部审计 | **实际使用需外部用户（NEEDS_USER，不能伪造）**；GL-05/06；GL-10；用户决定 | Lead+用户+docs+verify |
| GAP-03（P0） | **OPEN** | B9 FN=2 族 R34–R39 修复+verify；FN-OPEN 0；A40 B10-R1；A47 B10-R2；FN-DIFF C23/C23b/A32；E5/E6；HashMap N/A；IR-83 OPEN；borrow 170 | E5/E6 return-ref；HashMap agg/容器；Vec-of-agg/VecExtend/VecGet 残余；复杂/循环重初始化；形参闭包/跨函数；A13–A18/B6/B7/B13/B14/A16-D10 冻结 FP；结构边界；**IR-83 关闭（Gate-L/GAP-03 阶段）** | B10 R3+；verify；Lead/independent；P0 不 waiver；B10 非 B9 | 主线+verify+Lead/independent |
| GAP-07（P0） | **OPEN** | Cap 构造/审计；UserPtr/UserSlice/copy/range；32 位用户地址边界；user_*/cap_lifecycle | Cap 派生/撤销/epoch、独立页表/CR3、syscall copy/validate、共享/设备能力、ABI 版本；GL-04d/11g 全链；用户/内核环境证据 | GL-04d/11g；内核/用户态环境；P0 不 waiver | 主线+verify |
| GAP-25（P0） | **OPEN** | Linux full CI 绿（GAP-25/L-01 子项）；conformance、diff 12、O1/O3 10 路、-Os 6 路、QEMU 五档、H2 8、miscompile 8、R-12、H3、real_bench、elf-repro、AI 独立评审 | **GAP-25 整体**：错编译检测体系化、多目标/多架构矩阵、全 O/目标 CI、可复现独立核、独立验证/脚本化、外部审计；GL-11j；GL-09/10 | multi-target/真机 ENV；GL-11d；CI 长期；外部审计；GL-10 | 主线+verify+用户 |
| GAP-28/29/30（P1） | 部分/OPEN | GL-11a/b/c 部分（见上） | const 泛型/位域；NLL 真实驱动；std/async/TLS/threads；各自收口 | GL-04b/GL-08/GL-11c；真实代码；设计 | 主线+Lead |
| GAP-31（P1） | OPEN/ENV | QEMU/real_bench/AI 独立评审；无真机 | 真机/UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、真实驱动/内核/Pure dogfood、真实负载、外部审计；**GAP-31 未关** | **ENV_BLOCKED/NEEDS_USER**；EFI stub 工作项（task-122）；硬件/串口/工具链；Pure/驱动门序；外部审计 | 用户+verify+后续 |
| GAP-35（安装/更新） | **OPEN** | D180 先卸载旧版再安装新版；安装/升级 fixture 157/0、25/0、19/0、手工 5/5；portable/snapshot；clean-env 12-25 ENV_BLOCKED | 当前树干净 Windows/Linux VM 安装/卸载/零残留/回滚/离线；Fedora/RHEL/arm64；升级/降级；repair task-62 | **用户 clean-VM 窗口/UAC（task-120 Linux 进行中；Windows 后）**；GL-01/10/11e | repair+verify+用户 |
| 其他 GAP-09/10/12/17/20/22/11/24/13/19/26 | 视项 | 部分证据（checklist） | edition/弃用迁移；ABI/布局；发布/回滚；allocator/OOM；PlatformSpec/FFI；工程模型；调试；性能门；ergonomics；GAP-26 不进 GL-09 | 随对应 GL 项/GL-08/GL-10/GL-04d/04f/11e；P1 waiver 需影响+补救（不建议） | 主线/verify/docs/Lead |

*交叉核对*：verify task-115 `verify-gate-l-other-key-blocks-t115-2026-12-27.{md,json}`（36 项；GL-09/10 PARTIAL/GAP；GL-11d/GL-01 缺口；UEFI/clean-VM/真机 ENV/NEEDS）；docs task-116/117/118（GL-05/06/07 证据、B2 手册同步、B4 R-11/BI-30/9 归类）；独立 task-114 矩阵 `independent-review-gate-l-other-key-blocks-readiness-2026-12-27.md`（本表来源/更新）；B10-R1 复核 `independent-review-b10-r1-2026-12-27.md`；B10-R2 尚无独立复核/verify（见 §4）。

## 3. P0/IR/FP/FN-DIFF/GAP/未验证（必须如实呈现）

- **P0 IR（v56 不变）**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8：P0 4（IR-01/02/03/**IR-83**）、P2 4（IR-28/29/35/38）；P1 0**；closed 67；P0 45/41；**P0 不 waiver**；不新开 IR/P0 族；**不预判 v57**。
- **IR-83 [P0] OPEN**：`&mut` 聚合/闭包 env 别名族。**已修+verify**：A26 R34、A29 R35、A34/A35/A39 R37、A43 R38、A45/A46 R39；**FN-OPEN 0**（按 R37–R39 verify + 独立探针；R40 verify 齐）；A40 族 B10-R1、A47 B10-R2（**B10 非 B9**）；B9/P36 时点 A40/A47 记录为 FP（冻结）。**关闭前提/时机**（Lead D355/D361 决定）：保持 OPEN，**留到 Gate-L/GAP-03 收口阶段**；关闭须：①FN-OPEN 0 且 FN=2 族（含嵌套/别名链）修复经独立/verify；②范围/残留清单（FP/FN-DIFF/GAP/未验证）明确、不 waiver、不写成已验证、不称 Rust 全等价；③P0 不 waiver；④B9 clean 36/40、P36b 不 clean、B10 非 B9 等事实如实脚注；⑤由 Lead/independent 依证据决定，**AI 不自行关闭**。**外部审计员可独立评估 IR-83 是否满足关闭条件**（当前材料意见：安全 FN 证据满足；但 Lead 保留至 Gate-L/GAP-03 阶段）。
- **FP（B9 时点冻结；→B10+；不写成已验证）**：A13/A14/A15/**A16-D10**/A17/A18/B6/B7/B13/B14（+复杂重初始化、形参闭包/跨函数、Vec-of-agg/Rvalue 残余未验证）；**A40 族（B10-R1 FIXED）、A47（B10-R2 FIXED）**——B10 非 B9，B9 P36 时点仍记 FP；当前矩阵 111 行 `CLOSED 82 / FP 9 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 10`（A40/A47 FIXED、A49/A50 CLOSED）。
- **FN-DIFF（rustc 保守；运行时安全；非 P0；D329/D330 接受文档化不修）**：C23/C23b（循环内字段重借用；Rust E0499）、A32/H7/H8（闭包移出字段后重初始化；Rust E0499）；独立复核未见真实别名。
- **GAP**：GAP-03 E5/E6（`return t.0`/`return w`/返回引用；v1 无生命周期）；HashMap B18/B19=N/A（仅 `HashMap<i64,i64>`；值聚合 E-UNSUPPORTED）；Vec-of-agg/VecExtend/VecGet 残余；复杂重初始化；形参闭包/跨函数；GAP-19/GL-04f；GAP-17/GL-08；GAP-10/ABI；GAP-24/调试；GAP-26 不进 GL-09。
- **未验证/不宣称**：Rust 全等价；Gate-L/1.0 完成；P36/B9 clean 40/40；P36b clean；IR-83 关闭；发布；真实硬件/UEFI/干净 VM/SMP/外部人类审计/COMMON-01 实际使用。
- **B9/B10 clean 事实**：B9 = 40/40 收口；**clean 36/40（R1–R32、R37–R40）**；R33–R36 未 clean；P36a clean（R31–R32）；**P36b 不 clean**（R36 树=R35 含 FN-2 OPEN；R35 `--run` `a0=33 a1=33 b1=99`；R37 修复不追溯；CI/verify 转绿不消除 R36 树缺陷）；P36c clean（R37–R40）；P36 不 clean（6/10 clean）；clean 40/40 不成立；B8 归档 29/40；B7 归档 29/40。**B10 = 2/40 非 B9、不混入 B9 clean**：R1 `d1ba3023`/回填 `72248415`（A40 FIXED；独立复核 `b553ead0`；CI `52088269927` 4/4）；R2 `4c3b5cb6`/回填 `ca25ee99`（A47 FIXED；CI `52090083299`/`52090107261` 进行中；verify 待；**无 B10 clean**；B10-R3 WIP 未提交不纳入）。

## 4. 证据位置索引（仓库内；关键文件 SHA-256 见 JSON）

- **门/CI**：`scripts\check.cmd`（全量门；R40 765s PASS、R36 758s、R32 853.4s）；报告 `docs/l9.5/b9-r40-p36-final-2026-12-27.md`、`b9-r36-p36b-wave-close-2026-12-27.md`、`b9-r32-closure-capture-path-precise-2026-12-27.md`；CI（public）：R31 `52069690900`、R32 `52073235904` att3、R36 `52080147547` att2、R40 `52083678580` att2（4/4）；B10-R1 `52088269927` 4/4；B10-R2 `52090083299`/`52090107261` 进行中；URL `https://github.com/H-ATK/Man-code/actions/runs/<id>`；失败 attempts 保留（R32 att1/2、R36 att1、R40 att1、R37–R39 单轮、R40 回填 docs-only 等账单失败记录）。
- **verify**：`verify-b9-r37-2026-12-27.md`（`014574e8`）、`verify-b9-r38-r39-2026-12-27.md`（`27c82fc2`）、`verify-b9-r40-p36c-final-2026-12-27.md`（`d2f5814e`）、`verify-b9-r32-2026-12-27.*`（`fcb84d8b`）、`verify-b9-r35-r36-*`（`498e5196`）、`verify-b9-r31-*`（`50571964`）；clean 复核 `cfebe195`；Gate-L 其他块 `verify-gate-l-other-key-blocks-t115-2026-12-27.{md,json}`（`734bc9e1`）；环境 `verify-vm-env-audit-2026-12-27.json`；历史 clean VM/安装证据（`verify-f04-*`、`verify-c3/c4-*`）。
- **独立评审**：P36 终稿 `independent-review-p36-final-2026-12-27.md`（`9b03b5a3`）；clean 判定 `independent-review-d353-clean-r32-r36-r40-2026-12-27.md`（`fded4637`）；B10-R1 `independent-review-b10-r1-2026-12-27.md`（`b553ead0`）；Gate-L readiness `independent-review-gate-l-other-key-blocks-readiness-2026-12-27.md`（`b553ead0`）；P36b `independent-review-p36b-b9-r33-r36-2026-12-27.md`（`dd83f02f`）；P35 终稿 `independent-review-p35-final-2026-12-27.md`（`e5dcab73`）；P34 终稿/各轮；矩阵 2A–2G；状态 `independent-review-response-status-2026-12-22.json` 等 4 文件。
- **矩阵/探针/台账**：`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`（111 行；B9 终 109 行）；`p36-rust-diff-probes/`（`r34/r35/r37/r38/r39/b10r1/b10r2/d325` + H33）；`mainline-40-rounds-2026-12-26-b9.md`、`mainline-40-rounds-2026-12-27-b10.md`；`evidence-counts.json`（129/1906/6/1900/1902；B2 170/checks 406；R-12 11/11 `9C0F06712078DD95` 为 R2 报告值）。
- **docs（GL-05/06/07）**：`docs/manual/**`；教程 v0.3.2 冻结（`docs/manual/00-零基础教程.md`、桌面 HTML 254,082）；`gl-05-06-07-evidence-gaps-next-batch-2026-12-27.md`（task-116）；task-117 B2 手册同步（`ebd1f6fc`）；task-118 B4：`gl-07-contract-all-2026-12-27.*`、`gl-07-bi-contract-2026-12-27.*`、`gl-07-b4-r11-bi30-classification-2026-12-27.md`；GL-06 D0 证据 `gl-06-dogfood-d0-*.{md,json}`；`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md`。
- **决策/状态**：`设计文档/19-风险登记册与决策记录.md`（D1–D362；本包快照含 D355/D357/D359/D360/D361/D362）；`status/manifest.json`、`HANDOFF.md`、`AGENTS.md`；`规划清单/Man三环Gate清单.md`、`规划清单/Man语言-待修清单.md`；`docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`。
- **本地 raw/受限**：`Man大文件\b9-ci-restored-clean-review-2026-12-27\`（B9 clean 原始）、`Man大文件\b9-r*-verify-*\`、VM 镜像（`Man大文件`：Ubuntu/Debian/Fedora/Rocky/win11 等）；门日志（如 `%TEMP%\b9r40-gate.log`）**未入库/可能已清理**；探针构建与临时 Rust 对照在 `%TEMP%`（不入库）；真实硬件/开发板/串口不在本机；这些**需用户/Lead 决定是否提供，或由审计员重跑**（不可达应记“未验证/受限”，不得以报告代证）。

## 5. ENV / NEEDS_USER / BLOCKED（审计时应单列，不得当已满足）

- **物理真机/硬件**（ENV_BLOCKED）：x86_64 物理+UEFI（本机无物理机；QEMU 走 BIOS `-kernel`；**EFI stub+QEMU-OVMF 为 task-122 工作项，尚未实现**）；Cortex-M/SBC（无板卡/串口/arm-none-eabi）；SMP/DMA/IOMMU 真机；GL-11d/GL-11f/GAP-31 真机证据。
- **clean VM**：Linux 先（task-120 verify，进行中；QEMU qcow2；安静窗口/抢锁；若需 UAC 先报）；Windows 后（win11 vhdx/Hyper-V，需用户 UAC/窗口）；当前树 clean VM + 离线/回滚 + Fedora/RHEL/arm64 未跑；GAP-35 仍 OPEN。
- **发布/回滚**：**GitHub releases=0、远端 tags=0（公开仓无发布/tag）**；**本地 clone 有 6 个旧 tag（`dev-latest`、v0.1.0–v0.5.0，2026-12-08–12；`git ls-remote --tags origin` 为空、API releases/tags=0；未推远端，不构成发布）**；`release.yml` disabled（D121–D125）；GL-10 发布/更新/回滚政策**待用户另行明确**；本次“确认”不是发布授权；GL-10 未过。
- **COMMON-01 实际使用**：外部用户/市场按文档可用证据**开放/需用户**；内部 dogfood 不算；不得写成已满足。
- **外部人类审计**：**审计员仍需用户安排**；本材料包不等于审计；AI L2/L3 ≠ 外部审计。
- **GL-06**：B3 task-119 等 B10 R3 空窗；D0–D0.8 刷新由 docs；D1–D4 等 GL-08；≥5k 非平凡程序/Windows+Linux 工具链未达；范围/owner 由 Lead（D360：D0 归 docs）。
- **其他 NEES_USER**：GL-01 性能门多机/真实负载协议（D73）；外部人类审计/外部使用；C+4/C+5 后续；GAP-35 修复窗口；GL-11d 硬件/scope；GL-11f 硬件；release 政策；GL-06 范围；B10 R3+ 计划/IR-83 关闭时机。

## 6. 外部人类审计边界与协议（②）

### 6.1 边界：什么算/不算外部审计
- **算**：由**用户安排**的独立人类/团队（未参与本仓构建、修复、验收、AI 编排），具备语言/编译器/借用检查/系统安全等相关专长，基于公开仓库+CI+（经用户/Lead 授权的）raw 证据/硬件环境，**独立**做抽样、复跑、代码审查、证据核对与判断，出具**自己的**范围/方法/发现（严重度）/未验证项/限制/结论。
- **不算外部审计**：项目内 AI 的“独立评审”（`independent-review` L2）、`verify-release`、Lead/主线/其他 AI 的复核、CI 绿色、门 PASS、矩阵、报告自述、内部 dogfood、Demo/跑分、用户口头“确认”、本材料包本身；均**不替代**外部人类审计，也不构成 Gate-L/1.0/发布/IR-83 关闭的签核。
- **独立性/冲突**：所有 AI 同仓、同 harness、同 Lead 协调；`independent-review` 是只读 AI 子代理（受 Lead 委托），`verify-release` 是另一 AI；二者虽与主线分离，但**不是人类/外部**；外部审计员应不依赖其结论，不把“L2/L3”当外部等级；审计员应与构建/验收无利益关系；如有受限访问/利益冲突应声明。
- **权限/范围**：审计对象为 Gate-L（语言环）与 `H-ATK/Man-code`；编辑器/Gate-E、Gate-S/Pure 及其它私有仓不在本次 Gate-L 审计范围（除非用户另授权）；外部审计不构成发布/waiver/关闭 IR 的授权；P0 不 waiver；GitHub releases=0/远端 tags=0（本地旧 tag 未推，不构成发布）。
- **可达性**：public repo + public CI + 报告/JSON/探针/矩阵可查；本地 raw/VM/硬件/外部用户证据需用户/Lead 提供或重跑；**不可达=未验证**，不得以 AI 报告替代；审计员应列“已查/未查/受限”。

### 6.2 建议审计问题（外部审计员可增删；完整版见 JSON）
**A. 基线与证据真实性**：HEAD commit/哈希与报告一致？CI run/attempt/job 与 head 一致？报告/JSON 是否与提交同步、有无后补/篡改？证据链（输入→运行→输出→计数→提交）可复核？公开仓与本地证据是否一致？时间戳/日期一致性？有无 token/秘密泄漏？
**B. Gate-L 清单**：GL-04a–f/GL-08/GL-09/GL-10/GL-11a–k/GL-05/06/07/GL-01/COMMON-01 状态是否如实（0 可签核）？P0 GAP-03/07/25 是否仍 OPEN、是否被写成就绪？GAP-28–31/GAP-35 状态？GL-06 dogfood 是否达到 ≥5k 非平凡/Windows+Linux 工具链？GL-07 生成式对照/CI 是否真做？GL-10 发布/回滚是否缺？COMMON-01 实际使用是否缺？ENV/NEEDS/BLOCKED 分类是否诚实？有无把演示/微基准/单机充当性能门？
**C. B9/B10 clean**：B9 40/40 收口、clean 36/40、P36a clean、**P36b 不 clean**（R36 树 FN-2 OPEN；R37 修复不追溯）、P36c clean、P36 不 clean、clean 40/40 不成立——证据是否支持？CI 4/4+门+verify+回填是否满足 D320/D322/D346 先例？B10 2/40 非 B9、未混入 B9 clean？B10-R1/R2 的 A40/A47 修复、R2 CI/verify 状态是否如实（R2 CI 进行中、无 B10 clean）？
**D. P0/IR/FP**：IR-83 [P0] OPEN 范围/关闭前提/残留清单是否清楚？P0 不 waiver？IR-01/02/03/83、P2 4 状态？FN=2 族（A26/A29/A34/A35/A39/A43/A45/A46）修复与独立核是否真实？A40/A47 B10 修复是否只在 B10（非 B9）？A13–A18/B6/B7/B13/B14/A16-D10 冻结 FP、C23/C23b/A32 FN-DIFF、GAP-03 E5/E6、HashMap N/A、形参闭包/跨函数/复杂重初始化是否被误写为已验证？有无新 FN/P0 族被漏报？
**E. 源码/技术**：`crates/l-borrow/src/check.rs` 的 `check_closure_consumption`（CFG may-count/B10-R1；`closure_consumption_inherited`/B10-R2）、`closure_capture_moves`、`closure_body_uses_caps`、`check_aggregate_move_uses`、move/drop 检查；抽样 Rust 对照验证 FP/FN-DIFF/FN 分类；测试是否覆盖关键回归；是否有测试盲区/过拟合；B10-R3 WIP 未提交是否被误当证据；安全结论（noalias/别名/悬垂/OOM/drop/重初始化）是否有反例？
**F. 环境/边界**：真机/UEFI/EFI stub（task-122 未做）/SMP/DMA/IOMMU/干净 VM（Linux task-120 进行中；Windows 需用户）/发布回滚/外部用户实际使用/外部审计安排，是否被诚实列为 ENV/NEEDS/BLOCKED？UEFI 默认工作项未被写成已完成？GL-10 不发布是否遵守（无 Release/tag/release.yml）？C+4 冻结/C+5=A/GAP-35 是否被改动？
**G. 独立性/治理**：AI 自审/互审边界是否清楚？是否有 AI 代签/越权宣称（Gate-L/1.0/发布/IR 关闭/clean 40/40）？用户决定（D353/D361）是否被遵守/扩权？证据保留（失败 attempts、旧报告、更正）是否完整？外部审计员是否被要求复核 AI 报告本身而非独立判断？
**H. 总体**：如果你（外部审计员）来判，Gate-L 是否通过？距离通过的最短真实路径/硬缺口？B9/B10 的 clean 声明是否可信？哪些“已完成/已验证”你不接受？哪些证据不可达/需重跑？需用户/Lead 提供什么？

### 6.3 建议抽样/复跑（不限定；审计员自主决定）
- 基线：`git clone https://github.com/H-ATK/Man-code`；`git checkout <commit>`；`git rev-parse HEAD`；核对本包/JSON 哈希；查看 `git log`。
- 门/测试：`scripts\check.cmd`（Windows；含 cargo/QEMU/证据计数；~13–15 分钟；需 Rust 1.100.1/LLVM 23.1.7/QEMU/OVMF）；`cargo test -p lanc --test borrow_soundness`（170）；`cargo test --workspace --no-fail-fast`（1902 预期/1900 cargo-passed+2 ignored 重跑，以 `evidence-counts.json` 为准）；`lanc --check/--run` 抽样探针；`scripts/contract-all.ps1 -CheckOnly`；`scripts/evidence-counts.ps1 -CheckOnly`。
- CI：GitHub Actions 公开页/API 复核 R31/R32/R36/R40 与 B10-R1/R2（head、attempt、4 jobs）；核对失败 attempts 保留。
- 抽样：建议跨 Gate-L 项与 B9/B10 声明抽样（不预设数量；覆盖 BLOCKED/ENV、P0、IR-83、FP/FN-DIFF/FN、B9 clean 36/40、P36b、B10 非 B9、GL-06/GL-07/GL-04d/GL-08/GL-09/GL-10 等）；用自写独立探针/Rust 对照检验声明；检查测试是否真覆盖、是否过拟合。
- 独立结论：按严重度列发现（P0/P1/P2/观察）；列已复核/未复核/受限；对 Gate-L、B9/B10 clean、IR-83、FP/GAP 分类、发布/COMMON-01 给独立意见；**不代签、不代表项目**。
- 输出归属：外部审计员报告由用户/审计员所有；本包/项目 AI 不预设其结论、不代其签核；审计结论可要求 Lead/主线整改并复测；不因审计而 waiver P0。

### 6.4 L2/L3 AI 与外部审计的区别（明确）
- **L2**（本仓语境）：项目内独立评审 AI（`independent-review`）对 Gate-L/1.0 证据的只读审计/复核（如本包、P36 终稿、clean 裁定、B10-R1 复核、task-114 矩阵）；**L3**：verify/独立复核与门/CI/证据交叉核（含 verify-release）；二者均由 AI 执行、受 Lead/用户编排；**不是外部人类审计**，也不是 Gate-L 签核。
- **外部人类审计**：独立人类/团队（用户安排）自行选择范围/抽样/复跑/代码审查/访谈（如需要）并出报告；可用于补充保证/发现盲区；**不自动等于 Gate-L 通过**（Gate-L 仍需清单全项+证据+独立/verify+门/CI+无 P0 waiver）；**不可被 AI 报告替代**；本包不构成外部审计意见。
- **当前是否已有外部审计**：**没有**（截至 2026-12-27 18:0x；材料包刚备；审计员由用户安排）；不得在任何状态文件/发布物写“外部审计通过”。

## 7. 审计产出建议与限制

- **建议外部审计交付**：①范围/基线 commit/访问与限制；②方法（抽样/复跑/源码审阅/Rust 对照/访谈）；③逐项/逐声明发现（严重度+证据路径+SHA/CI run）；④对 Gate-L 就绪度、B9 36/40、P36b、B10 非 B9、IR-83、FP/FN-DIFF/GAP/ENV 的独立判断；⑤未验证/不可达清单；⑥需 Lead/主线/用户行动项；⑦审计员独立性/利益冲突声明。**报告所有权归审计员/用户**；AI 不代签、不改写审计结论。
- **本包限制**：只读整理；未运行门/CI/VM/真机/dogfood/HTML、未重跑 B10-R2/B10-R3、未独立复核 B10-R2（A47 修复为 R2 报告声明；R2 CI 进行中、verify 待）；未验证 `Man大文件` raw/VM/硬件；状态为 2026-12-27 18:0x 快照（B10 进行中、task-120 进行中、task-122 pending、task-118 已验收、D362）；外部审计员应固定 commit 并复核更新；不代签/不关 IR/不发布/P0 不 waiver；不预判 v57；不宣称 Gate-L/1.0/clean 40/40/外部审计通过。
- **证据索引/哈希**：见 `docs/l9.5/independent-review-external-human-audit-index-2026-12-27.json`（关键文件 SHA-256；CI/commit；状态；问题；边界）。固定 commit 后可用 `git show <commit>:<path>` 对照。
- **本包为 task-121 交付（独立评审 L2 只读）**：仅 `docs/l9.5/independent-review-*`；不实现/不改被审/WIP/锁；不把材料包当审计；外部审计员由用户安排；**AI L2/L3 ≠ 外部审计**；**IR-83 OPEN**；**Gate-L NOT_PASSED**；1.0 未完成；不发布；P0 不 waiver；v56；不预判 v57。
