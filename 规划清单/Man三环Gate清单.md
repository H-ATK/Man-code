# Man 三环 Gate 清单（D72 权威交接，v2）

> **位置（2026-12-19）**：本清单已迁入 `Man语言开发\规划清单\Man三环Gate清单.md`；旧 Desktop 根路径与 `workspace/gates` 镜像已失效。所有 AI 以本路径为准；设计文档/其他清单见 `Man语言开发\AGENTS.md` 顶部迁移公告。

> **2026-12-19 UI 库拆分 + 编辑器 UI 合并（用户决定；三 UI 仓）**：应用 UI=`Man-ui-application`（本地 `Man应用ui库`；**含编辑器 UI，编辑器 UI 库已合并入此仓，ED-52**）；系统 UI=`Man-ui-pure-system`（本地 `pure系统ui库`）；嵌入式 UI=`Man-ui-embedded`（本地 `embedded系统ui库`，2026-12-19 建）。Gate-E 的 U0–U2 归应用 UI；U3/U4/系统 UI 归系统 UI 另仓（Pure 阶段）；嵌入式 UI 归嵌入式阶段；三仓不混用/不复制；不建 Man-ui-library，不预建 core。
> **2026-12-19 项目中心与五模式（ED-48，必做）**：编辑器必须有项目中心/主窗口 + 五种项目模式（ISO/应用/嵌入式/**驱动**/库），五者全部必做（ISO=ISO/系统镜像，非 iOS）；driver 模式无 UI、库模式不生成 driver；Gate-E 仍按 GE-01..04 判定，不提前纳入 ISO/嵌入式/驱动/应用原生；DM-*（含 DM-DRV）按 26 章分阶段；Gate-E 通过 ≠ 五模式完成；不得可选/实验/伪造。

> 用途：三环（语言 → 编辑器 → Pure）只认这一张清单判断"能不能进下一环"。
> **当前值只认各仓库 `HANDOFF.md` + `status/manifest.json`**；本清单记录 **Gate 定义、共同门、缺口**，不替代状态源，**不手写测试数/诊断码/HEAD**。
> 更新：**2026-12-15 校准**（补三环总图/状态源分工；GL-09/GL-10 进结论；GAP-01/02/18 关闭、GAP-03 部分；对齐语言 17/22 章、编辑器 24 章、Pure 04/07 章；**补 N/MR/CC/UX 轨道（Pure 09–12；UX0/UX1 纳入 P4 基线）**；**D88：GL-11 系统级语言补齐（GAP-28..31）进当前 1.0、不另设冻结/1.0 后版本**；不写工期）。  
> **2026-12-17 补**：Pure 设计补 `13-文件系统与存储`、`14-系统CLI与救援控制台`、`15-L0L1冻结与只读映射表`、`16-应用登记表`、`17-进程管理器与任务管理器`；**L0/L1 不可被任何人/任何权限修改（仅签名 A/B 替换；RO-MAP 只读；不可 waiver）；官方 L0/L1 运行期封闭，用户自行改源码/构建属非官方分支（15 章 §6A）；用户 2026-12-17 确认方案 A：保留唯一签名整镜像 A/B 更新通道，方案 B 完全禁止更新不采用**；**CLI 保命路径（普通 CLI 登录/权限；Rescue CLI 独立、应用/OOM/桌面/服务故障仍可用；P1 最小救援、P4 完整）；Task Manager（P1 最小 TUI、P4 完整；TUI/Rescue 保命；GUI 依赖显示/合成器）；AppReg（安装/启动/卸载/受控命令入口/PATH；不是注册表/配置库；P4 基础）**；FS/用户凭据/权限执行/W 桥接/包标记补入 P4；Gate-S 增补 GS-M2-08..11/GS-M3-11..12。
>

> **2026-12-19 战略转向（ED-54，用户“改主意”+四问确认）**：**全栈自持+开源开放 → BOMB-01 全栈炸弹 → 野蛮生长**。**取消** 2026-12-18 办公优先/P-O 优先门、先自用再市场、稳定/证据优先作为发射排序/前置、P-O→P1–P5 发射前串行；**P-O 降为炸弹内办公套件**（Pure 18/19 保留为办公组件/验收参考）。**保留** MIT/不圈钱/不锁定、**Gate-L→Gate-E→Gate-S 开工前置（压缩 Gate：must-pass/自动证据/不增 Gate/不扩面）**、ED-53 跨轨道顺序/E5 最小 a11y、安全红线（不静默错值/数据损坏/可回滚）；**BOMB-01 = Gate-S + 全栈 MVP 后的唯一市场发射门**；P1–P5 发射后/并行增长。详见 `Man语言开发\规划清单\全栈炸弹首发与野蛮生长.md`、22 章 ED-54。

> **2026-12-19 发射前置澄清（ED-55，用户“全部开发完。初具雏形且稳定后再投出去”）**：BOMB-01 **不是带缺口/粗糙早投、不是先公开 beta**；必须**全栈产品线全部到位、每条线初具雏形并集成、整体稳定**后才投放；发射阻断 P0=0/核心回归/长稳/安装升级回滚/真实办公 dogfood；**不带病发射**；**Gate 压缩只适用于开工前置，不适用于 BOMB-01 完整/稳定门**；BOMB-01 清单见 `规划清单/BOMB-01全栈首发清单.md`。P-O/办公仍在炸弹套件内；P1–P4 核心/办公/W0–W1 纳入 BOMB-01，W2/P5/完整 U5/长尾后置。

> **2026-12-19 语言双版本（ED-56，用户澄清）**：**Man System（系统版）** = 当前 1.0/Gate-L，只做系统级；**Man-App（应用版）** = Man 的另一个版本，专用于 **Pure 系统应用**；同源 edition、独立应用 std/SDK/运行时/验收，**不并入 Gate-L**；官方应用语言=Man-App；第三方仍可 C ABI/WASM/RZ/VM；BOMB-01 前 Man-App 必须初具雏形且稳定（BOMB-MA1..7/BOMB-CORE-3）；详见 `规划清单/Man-App应用版路线.md`、`BOMB-01全栈首发清单.md` 3.11/3.12。

> **2026-12-20 D90 功能完整性裁决（用户/Lead）**：**1.0/Gate-L 全部功能必须写出，不做功能后置/后续版本边界**；OQ-U-05 位域、OQ-U-06 const 泛型、GL-04b 用户泛型、OQ-U-07 `Shared<&T>`、OQ-U-08 线程/锁/SMP/litmus/HB、OQ-U-09 `Vec` owned move/消费式 for-each/流敏感 move、UEFI 服务表/驱动、GL-11a–k、GL-08/09/10、手册/dogfood/契约/COMMON-01 全部纳入；GAP-03/07/25 未清零不通过；不改变 D72 与 BOMB-01/W2/P5/完整 U5/长尾后置口径；详见 19 §4.13。

> **2026-12-20 D91 质量不降提速流程（用户批准）**：**只减重复门/等待/双 AI 并发干扰，不降 P0/Gate-L/BOMB-01 质量与覆盖**；P0/安全/ABI/借用/codegen 轮仍本地全量门+完整 conformance；非 P0 轮 precheck+定向、每 2 轮/里程碑全量；完整 conformance CI 每次 push + 里程碑/Gate 强制；**主线门中修复 AI 只读/待命，不跑 Cargo、不提交、不改共享文件**；CI/release 异步不逐轮等；详见 19 §4.14。

## 0. 先拆词（防止 AI 误读）

| 词 | 含义 | 当前 |
|---|---|---|
| **1.0 语义基线（带 waiver；当前开发即 1.0，不另设冻结门）** | 语法/类型/布局/诊断/CLI 不再破坏性变更；**L8/L9/L9.5/GL-11 属当前 1.0 本体（Gate-L 必选，不是 1.x 可选）** | **当前没有任何已发布版本**；1.0 是当前开发/内部验收名（Gate-L 验收对象）；有 waiver 的语义基线；安装/CI/Linux 门未绿，**不等于语言环完成** |
| **Gate-L（语言环出口）** | 1.0 门 + L8 核心 + L9 核心 + **L9.5（GL-04a..f）** + **GL-08 平台契约** + **GL-09 地基硬化** + **GL-10 稳定性** + **GL-11 系统级语言补齐（D88，当前 1.0）** + 参考手册 + dogfood 预演 + 契约生成 | **未过**（以 `status/manifest.json` 为准） |
| **Gate-E（编辑器环出口）** | 应用+编辑器 UI U0–U2 + E0–E5 可用 + ET-20 + 用 R2 开发 R3 的证据 | **未开始（被 Gate-L 阻塞）** |
| **Gate-S（Pure 内核要塞出口）** | GS-M1..M4（引导/用户态/能力与驱动/R2 闭环） | **未开始（被 Gate-E 阻塞）** |
| **BOMB-01（全栈炸弹首发，发射门）** | **全栈产品线全部开发完、初具雏形且稳定后**一次投放：语言+编辑器五模式+三 UI+四驱动+Pure OS+系统UI/桌面/安装器+办公/关键应用+SDK+Windows 兼容核心 W0/W1+嵌入式/文档；**发射阻断 P0=0/核心回归/长稳/安装升级回滚/真实办公 dogfood**；**不带病/不早投/不公开 beta**；P-O 并入套件 | **未开始（Gate-S 后；唯一市场发射门；清单 `BOMB-01全栈首发清单.md`）** |
| **P1–P5（BOMB-01 范围 + 发射后增长）** | **P1–P4 核心（W0/W1、日常服务、安装/更新/AppReg/CLI/Task Manager/FS、办公）纳入 BOMB-01**；P5/W3、W2/GPU(P3)、完整 U5、长尾硬件/全 Windows 软件发射后野蛮生长；**不再 P-O 优先串行** | **未开始** |

**规则**：不能用“1.0 语义基线已稳定/当前开发即 1.0”替代“Gate-L 已过”；Gate-S ≠ Windows 可用；BOMB-01/P 门不是 Gate-S 的一部分；**Gate 开工前置保留但压缩执行（ED-54）**。

**版本口径（2026-12-15 写死）**：当前**没有任何已发布版本**；**当前开发即 1.0 本体**；**不另设冻结/1.0 后版本**；“1.0”是**内部验收名**（Gate-L 的验收对象），不是已存在或已发布版本；Gate-L 通过后由用户决定是否/何时发布；**不是另起炉灶再写一个 1.0**。

**1.0 范围（D82/D88）**：**当前开发即 1.0；不另设冻结/1.0 后版本**；**1.0 语言本体 = Gate-L 全部内容**（含 L8/L9/L9.5/GL-08/09/10/**GL-11**；不是 1.x 可选）。**Man System（系统版）只走系统级语言方向**（内核/驱动/裸机 + OS 用户态系统服务）；**1.0 采用承诺**仍只覆盖内核/驱动/裸机；**应用侧 = Man-App（应用版，专用于 Pure 系统应用；ED-56；独立版本，不并入 Gate-L）**；**D88：NLL、Box/HashMap/完整 std 系统子集、async/事件循环、编译期/静态/位域/const 泛型、真机/性能/独立验证、调试/测试/工具链直接进当前 1.0（GL-11；GAP-28..31）**；宏/L10、应用/UI、服务器、本地 AI、GPU/加速器、认证 = **非当前/可选或非目标**。**能补的直接一次性补进当前 1.0**；详见语言 17 章 §3.7.2、19 D88。

### 0.2 三环总图与状态源分工

| 环 | 入口 | 出口（=下一环入口） | 交付物 | 状态源 |
|---|---|---|---|---|
| **R1 语言** | L0 文档冻结 | **Gate-L**：1.0 门 + L8/L9/L9.5 + GL-08/09/10/**GL-11** + 手册 + dogfood + 契约生成 | `lanc`、语言参考、core/std 子集、LSP/DAP、包管理 | `Man语言开发/status/manifest.json` + `HANDOFF.md` + 语言 17/22/24 |
| **R2 编辑器** | Gate-L 通过 | **Gate-E**：应用+编辑器 UI U0–U2 + E0–E5 + GE-01..04 + 用 R2 开发 R3 的证据 | 编辑器产品、应用 UI 发布物 | 编辑器 24 章 + 20/21 章；**编辑器仓库当前无独立 status/manifest**（开仓后补） |
| **R3 系统** | Gate-E 通过 | **Gate-S**：GS-M1..M4 + R2 闭环；之后 **全栈开发完/初具雏形且稳定 → BOMB-01 全栈炸弹 → 野蛮生长/P1–P5**（P-O 并入套件，不再优先） | Pure 内核/驱动/安装器/桌面/办公/全栈产品线 | Pure 04 章 + 07 章 + 18 章；**Pure 仓库当前无独立 status/manifest**（开仓后补） |

> **规则**：R2/R3 尚无独立 `status/manifest.json` 时，以本清单 + 24/04 章为门状态源；**开仓/写代码前必须补**（不得用“没有 manifest”当作状态不明或默认通过）。三环总图以本表为准；语言 17、编辑器 24、Pure 04 均引用本清单。

### 0.3 跨轨道开发顺序（2026-12-19 用户要求审查；补全 D72 口径，**不改变主环/Gate-E 定义**）

| 阶段 | 主环 | 可写实现 | 不可提前 / 说明 |
|---|---|---|---|
| 现在 → Gate-L | 语言 | 语言 1.0/L8/L9/L9.5/GL-11；各轨道设计/契约/计划 | **不写编辑器/UI/驱动/Pure 实现**（文档、契约、计划可） |
| Gate-L → Gate-E | 编辑器 | **应用+编辑器 UI U0–U2** + 编辑器 E0–E5；Gate-E 内 U0→U1→U2→E0；U2 含 E0 所需 P0 MU-REQ；E1/E3/E5 的 P1/P2 MU-REQ 随阶段补齐 | **不写驱动库/嵌入式 UI/系统 UI/Pure/ISO B0 实现**；DM-HUB/DM-LIB 随 Gate-E；DM-APP/DM-EMB/DM-DRV/DM-ISO 后置 |
| Gate-E → Gate-S（Pure 主环） | Pure | Gate-S 入口 E1–E7 后：S0/M1 含 **B0 启动必需驱动（`Man-driver-iso`）+ Pure 引导链**；GS-M3 宿主/DriverOps 在 B0 后；P1 运行时驱动在宿主后 | **B0 不是 Gate-S 入口前置**（避免循环）；B0 是 S0/M1 交付/Gate-S 退出前提；**Gate-E 前不写 B0/Pure 实现** |
| Gate-E 后（非阻塞并行轨道） | —（不阻塞 Pure） | **嵌入式 UI（EM）**：Gate-E 后 EM-0→EM-4；**embedded 驱动**：post-Gate-E，目标/BSP 后；**驱动 core/common**：post-Gate-E，与 B0 可并行；**B1 ACPI/PCI**：B0 后 | 不依赖 Pure、不阻塞 Gate-S；按 D58 x86 QEMU → Cortex-M → SBC；未就绪不得伪装可用；**不得在 Gate-E 前开工** |
| Gate-S 后（全栈 BUILD→INTEGRATE→STABILIZE→BOMB-01→野蛮生长） | Pure/生态 | 全栈产品线补齐（系统 UI/桌面/安装器/办公/关键应用/驱动/Windows 兼容/嵌入式/SDK/五模式）→ 集成/稳定（P0=0/长稳/回滚/真实办公）→ **BOMB-01 一次投放** → 野蛮生长/P1–P5 余项 | **不早投/不公开 beta/不带病**；不再 P-O 优先门/P-O→P1–P5 发射前串行；BOMB-01 在 Gate-S 后；安全红线保留；**ED-55 清单** |

- **Gate-E 内顺序**：`U0 → U1 → U2（含 E0 P0 MU-REQ）→ E0`；E0 起跑线 = Gate-L + U0–U2 + P0 MU-REQ + GL-08；编辑器 UI 需求单一来源 `Man应用ui库\docs\editor-ui-requirements.md`；Gate-E 的 U0–U2 必须覆盖编辑器 E0–E5 必需控件（P0 在 U2；P1/P2 随 E1/E3/E5）。
- ✅ **已定案（2026-12-19 用户“按你的建议来”，ED-53；E5 无障碍 vs U5）**：**Gate-E 的 E5 只验 U2 最小 a11y**（role/name/键盘可达/焦点可见）；**完整 U5 无障碍后置 Gate-E 之后**（U5 依赖 U3/系统侧、Gate-S 后；**不作为 Gate-E 前置**）；E5 不得以完整 U5 为前置/不得写成完整无障碍通过；见编辑器 06 §4.3 / EOQ-06-05 / 22 章 ED-53。跨轨道顺序同 ED-53（B0=S0/M1 非入口；驱动/嵌入式 UI 非阻塞并行；Gate-E 前不写实现）。
- **驱动库顺序**：Gate-E 后 core/mock →（common P0 与 B0 可并行）→ B0（S0/M1；Gate-S 退出前必须；B0 不要求 common P0 全量）→ host/DriverOps + B1（Gate-S/M3）→ P1 运行时（宿主后）；embedded 驱动与 Pure 并行；**不改变 D72 主环**。

### 0.4 战略转向：全栈炸弹 + Gate 压缩（2026-12-19 ED-54，用户“改主意”）

- **方向**：**全栈自持 + 开源开放 → BOMB-01 全栈炸弹 → 野蛮生长**；MIT/不圈钱/不锁定保留；第三方可接入/分支；Windows 兼容 VM/桥接；不靠封闭生态。
- **保留**：**Gate-L→Gate-E→Gate-S 开工前置**（D72/ED-53；产品代码仍按 Gate 放行）；安全红线（不静默错值/数据损坏/可回滚）；ED-53 跨轨道顺序与 E5 仅 U2 最小 a11y。
- **取消**：办公优先/P-O 优先门；先自用再市场；稳定/证据优先（作为发射排序/前置）；现有 Gate 完备证据/签核体系；P-O→P1–P5 发射前串行。**D81/GL-10 仍属 Gate-L must-pass 与安全底线**，但不是发射后的额外稳定性/完备证据门槛。
- **压缩 Gate**：Gate 只留开工 must-pass + 自动证据；**不新增 Gate/子门、不扩面**；**压缩只适用于开工前置**；不得以完备证据/完美稳定拖住**开工 Gate**；**BOMB-01 另按 ED-55 的完整+稳定硬门：核心/安全/稳定缺口不带病发射**；**压缩不取消开工前置**。
- **闸门（ED-55 修正）**：Gate-L/E/S 仍是开工前置；P-O 并入炸弹；**BOMB-01 = 全栈产品线全部开发完、初具雏形且稳定后的唯一市场发射门**；**不带核心/安全缺口、不早投、不公开 beta**；**Gate 压缩只适用开工前置，不适用发射门**；P1–P4 核心/办公/W0–W1 纳入 BOMB-01，P5/W2/完整 U5/长尾发射后；不写工期；清单 `BOMB-01全栈首发清单.md`。
- **BOMB-01 全栈范围**：语言/编辑器五模式/三 UI/四驱动/Pure OS/系统UI/桌面/安装器/办公/关键应用/SDK/应用模型/Windows 兼容核心/嵌入式/系统 UI/文档；全部产品线到位、初具雏形、稳定后投放。
- 详见 `规划清单/全栈炸弹首发与野蛮生长.md`、`规划清单/BOMB-01全栈首发清单.md`、22 章 ED-54/ED-55、Pure 18/19（已降为办公组件）。

## 0.1 共同门 COMMON-01（开源/可信/实际使用；三环都必须满足）

> 用户 2026-12-14 澄清：四产品**全部开源、不圈钱、不做封闭生态**；护城河来自 Man 语言根基 + 垂直整合 + 开源可自持，不来自许可/账号/遥测锁定。

- [ ] **COMMON-01-1 开源许可证**：语言/编辑器/应用 UI/系统 UI/嵌入式 UI/Pure 仓库都有 LICENSE（最终 MIT；发布前落地）；源码可构建、可分支。
- [ ] **COMMON-01-2 不圈钱/不锁定**：无收费墙、无应用商店抽成、无强制账号、无遥测、无广告/捆绑；不靠用户数据变现。
- [ ] **COMMON-01-3 可自持/可复现**：离线可用（除显式更新检查）、构建可复现、发布物有 SHA256/SBOM（按 D48 签名策略如实标注）。
- [ ] **COMMON-01-4 实际使用**：至少有"市场用户按文档可复现/可用"的证据链（内部 dogfood 不是发射前置）；不以 Demo/跑分替代。
- [ ] **COMMON-01-5 诚实状态**：文档/发布说明区分目标/现状/缺口；不得把 GAP 写成已实现；不设工期，只写门/依赖/证据。

状态：⬜ 未逐项签核；随三环 Gate 一起验收（各仓库分别记录证据）。

## 1. Gate-L（语言环）

### GL-01 1.0 门

- [ ] 性能门（**真实负载；D73/GAP-13：微基准/waiver/改基准不算证据**；D70 后需复采）、安装验收、无 P0（P0-* 队列 + GAP P0）、文档/诊断/CLI 一致、Tier 1
- [ ] 安装：干净 Windows VM、Linux 全量测试、§18.8
- [ ] CI 实跑（不是只有 workflow 文本）
- 状态：以 `status/manifest.json` + 语言 17 章为准；**未过**。

### GL-02 L8 核心

- [x] String/Vec/Result/Option/`?`/切片/原子/分配器/`#[no_alloc]`
- [ ] **Box/HashMap/完整 std 系统子集（当前 1.0：GL-11c/GAP-30；D88；不再是非硬阻塞/1.x）**；应用框架/UI 不做（🟡 R25 第一刀 + R26 收尾：`Box<T>`——`box_new`/`Box::new`/`box_take`；`*b` 读写/`&*b`/`&mut *b`；`b.field` 自动解引用（Copy/纯数据字段）；`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/含堆聚合（move 进堆 + 元素 drop glue + 外壳 free）；struct 字段/数组/参数/返回；BI-29；仍缺 `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构；**R36（2026-12-19）`HashMap<i64,i64>` 第一刀**（类型/开放寻址/7 内建/自动 Drop/no_alloc/缺键 panic；BI-30；`tests/hashmap.rs` 3 项；仍缺其他键值/`Entry`/`for` 迭代/`try_reserve`/`shrink_to_fit`；**R38（2026-12-19）HashMap 第二刀**：`hashmap_with_capacity`/`hashmap_capacity`/`hashmap_reserve` + `hashmap_keys`/`hashmap_values` → `Vec<i64>` 快照（顺序未定义）；新分配点计 no_alloc/ISR/CS；`capacity` 只读不分配（no_alloc 允许）；`tests/hashmap.rs` 4 项）、完整 std、async/事件循环、TLS/threads）；**B2-R2（2026-12-20）**：**HashMap 第三刀**——`hashmap_get_or_insert(m, key, default)`（Entry-lite：存在返回旧值不覆盖/缺键插入 default）、`hashmap_shrink_to_fit(m)`（缩到最小 2 的幂；空表 free+cap=0；数据完整；缩后可再增长）、`hashmap_try_reserve(m, additional)->bool`（不 panic：过大/失败 false 表不变）；HIR/check/MIR/lower/borrow/move/effects/codegen + 3 个 `@__man_hashmap_*` helper；`hashmap.rs` 4→5（运行 + 2 静态负例）；测试 1655→1656；仍仅 `HashMap<i64,i64>`、无 Entry 枚举/`or_insert_with`/`for`/`try_with_capacity`/其他键值
- 状态：核心 v1 完成（以 status 为准）。

### GL-03 L9 核心

- [x] trait/impl 静态分派、`dyn Trait`、`dyn Fn`、捕获闭包、函数指针
- [ ] edition/API 稳定（当前 1.0：GL-11k/GL-10；D88）
- 状态：核心已收口（以 status 为准）。

### GL-04 L9.5 系统/编辑器原语（GL-04a..f）

> 执行计划：`Man语言开发/docs/l9.5/implementation-plan.md`；规范正文：语言 09/13/23/24 章。

- 🟡 **GL-04a RAII/Drop**：显式 `drop(v)` + move/use-after/double-drop 已落地；**缺** `Drop` trait、pattern binding、泛型 move、`panic=abort` 规则；**R17（2026-12-20）**：for 借用遍历（`&Vec`/`&mut Vec`/`&arr`/`&mut arr` 元素引用；非 Copy 可读/可改；`<for-iter>` 借用活到循环出口；改/移容器与 `&mut` 下读容器 → 冲突；Copy 兼容旧复制；`for_borrow.rs` 2 项）；**R18（2026-12-20）**：`Box<T>` 非 Copy 字段访问与部分移动（`b.s` 读/借用；`let s = b.s` 字段级移出；`b.s = new` 覆盖；剩余字段析构 + 外壳 Free；`*b=H(..)` 部分移出后剩余析构；`&b.s`/`&*b` 借用期间移出/覆盖冲突；整 `*b` 移出仍拒；`box_field_move.rs` 2 项；`box_heap.rs` 2 负例转正例）；**R19（2026-12-20）**：初始化 drop 标志（`let mut s: T` → `<init-flag:s>` bool；`if`/循环携带首次整体初始化允许；覆盖先按 flag 析构；作用域末/return 按 flag 守卫析构；显式 drop 后清 false；修复 `if` 条件初始化泄漏；字段级循环携带仍拒；may-init 读/显式 drop 仍 E-UNINIT-USE；`init_flow.rs` 3 项；仍缺字段级运行时标志）；**B2-R4（2026-12-20）**：**混合路径（R21 评审首候选）修复**——整根条件消费的运行时「值存在」drop 标志（`<drop-flag:#根:名>`；候选预扫描：已初始化 owned 根、条件/循环内整根 drop 或值使用、全函数无字段/下标/解引用使用）；`if c { drop(s) } else { s = new }` 不再误报 E-DOUBLE-DROP；仅条件 drop 的未走路径由 flag 守卫补析构（修泄漏）；条件整根 move/循环 drop+重赋值/嵌套 if/参数根同规则；flag-aware move_check（flag=true 守卫块入口清根 moved 项）；R19 标志改名 `<init-flag:#根:名>`；`flag_def_false` 顶层清标志后免死守卫；`init_flow.rs` 5→6（2 新混合测试：运行 c=true/false + MIR 守卫证据 + use-after-move 仍拒）；测试 1658→1659；**仅整根语义**：字段级混合路径/字段级运行时 drop 标志、静态 moved 非路径敏感（条件 drop 后使用仍 E-USE-AFTER-MOVE）、`drop(p.s)` 仍 E-DROP-REF 留后续；**B2-R9（2026-12-20/21）**：**GAP-03 字段级混合路径——字段级运行时 drop 标志**（`<fflag:#根:名.路径>`）：`if c { let x = p.s }` 在 c=false 路径**不再泄漏 p.s**（作用域末/覆盖旧值按 flag 递归守卫析构字段子树；c=true 由 x 接管、守卫跳过不双 free）；条件字段 move 清 flag、字段/整根赋值置 true；覆盖 `p.s = new`/嵌套 `p.q.a = new`/整根 `p = P(..)` 旧值按 flag 守卫防双 free；`match` arm/早返回/参数根/互斥分支/嵌套 `p.q.a`/元组 `t.1.0`/仅条件读 均验证（两路 run 0 + MIR 守卫形状）；move_check 识别 `<fflag>` flag=true 分支清路径/后代 may-moved（守卫 `drop(p.s)` 不误报 E-DOUBLE-DROP；分支汇合后使用仍保守 E-USE-AFTER-MOVE）；**边界（如实）**：Box/Ref 字段路径（`p.b.s`、Box 根）与「整根条件消费+字段使用」「未初始化声明根」「数组元素条件 move」不做字段 flag（旧行为：c=false 可能泄漏、不双 free）；`drop(p.s)` 仍 E-DROP-REF；循环携带/混合分支后继续使用 → E-USE-AFTER-MOVE；`init_flow.rs` 6→8；测试 1665→1667；H3 仍过（100k 行 1.89s）；诊断码 102；**B2-R10（2026-12-20/21）**：**GAP-03 字段级混合路径扩展——Box `*` 路径**：`field_chain_mir_path` 把 HIR 字段链归一化为 MIR 路径（Box 插入 `*`：`p.b.s`→`["b","*","s"]`、Box 根 `b.s`→`["*","s"]`、`p.b`→`["b"]`），`<fflag>` 候选/守卫推广到 Box 内层与 Box 根；守卫递归 Box 分支：`*` 子节点（place+Deref）按候选/静态 moved 处理 + 内层剩余字段析构后 `free(copy box)` 释放外壳（无候选/无 moved → 整棵 Drop）；`p.b.s`/`b.s`/`w.p.b.s` 条件 move 两路 run 0 + MIR `drop(_2.b.*.s)`/`free(copy _2.b)`/`drop(_2.b)`（整 Box）形状；条件 move 后 `p.b.s = new`/`p.b = box_new(..)`/`b = box_new(..)` 旧值按 flag 守卫防双 free；`p.b.t` 兄弟 owned 字段照常析构；整 Box 条件 move 守卫整棵 Drop；move_check 零改动（`<fflag>` 路径含 `*` 自然匹配；`Free` 分支按 `place_key` 不误报）；边界：`&`/`&mut` 借用路径仍不做候选（归一化 None）、未初始化根/数组元素/整根+字段混合仍旧行为；`drop(p.b)` 仍 E-DROP-REF；条件 move 后读/整 Box 移出后读/drop(b) → E-USE-AFTER-MOVE；`Box<Box<Q>>` 多级 `*` 未单独测；`box_field_move.rs` 2→4；测试 1667→1669；H3 仍过（100k 行 1.96s）；诊断码 102；**B2-R11（2026-12-20/21）**：**GAP-03 字段级混合路径扩展——常量下标数组元素 `#i`**：`field_chain_path` 增 `Index`（`HirExprKind::Int` 字面量 → `#i` 段；动态下标/切片/解引用仍 None）；`field_chain_mir_path` 增 `#i` 段（当前类型 Array{elem,len} 且 i<len）；`note_field_cf` 在 Index 扫描分支记录外层元素路径；候选=`["arr","#0"]` + 祖先 `["arr"]`（根数组 `["#0"]`）；守卫/清置/`<fflag>` 名称 `p.arr.#0` 复用 R9/R10，`emit_guarded_children` Array 分支（`#i`/`array_elem_place` 常量下标临时）直接生效；move_check 零改动（Index const → `#i`；`<fflag>` 含 `#0` 自然匹配）；`p.arr[0]`/`a[1]`/`w.qs[0].s` 条件 move 两路 run 0 + MIR 元素守卫（`drop(_2.arr[_15 x 24])`/`drop(_2.qs[_20 x 32])` 等）；覆盖 `p.arr[0]=new`/`a[1]=new`/`w.qs[0]=Q(..)` 按 flag 防双 free；条件 move 后读**兄弟元素**允许（R12 元素级路径）；整数组字段/根条件 move 守卫整棵；负例：条件 move 后读同元素/整数组移出后读元素/条件 move 后动态下标读 → E-USE-AFTER-MOVE；**边界**：动态下标 `a[i]` 元素级 flag 未做（move 记整根：c=false 整数组泄漏、c=true 其余元素泄漏、不双 free；无元素 flag）；&/&mut 借用路径、未初始化根、整根+元素混合不做 flag；`drop(a[0])` 仍 E-DROP-REF；`array_elem_flags.rs` 新 2；测试 1669→1671；H3 仍过（100k 行 1.92s）；诊断码 102；**B2-R12（2026-12-20/21）**：**GAP-03 字段级混合路径扩展——未初始化声明根（`let mut p: P`）全叶 drop 标志**：`owned_leaf_paths`（Struct/Tuple/Array `#i` 递归；Box/Ref → None）+ `leaf_flag_candidates`（未初始化 owned 根 + 条件字段/元素使用；无整根条件消费）；`<fflag:#根:名.叶路径>` 初值 **false**；字段/整根初始化置 true、move 清 false；`leaf_may`（if 落空分支并集）只对可能初始化叶发守卫/旧值守卫（`array_init` 16/17 MIR/IR 计数不变）；`leaf_whole_safe`（静态全字段初始化且无字段 move → 回落 R19 整根 Drop，`partial_init` 13/14 形状不变）；`emit_leaf_guarded_drops` 叶守卫（`switch flag → drop(leaf)`，无静态 Drop）；释放/覆盖旧值绕过 R19 根 flag 分支；条件字段 move/条件（部分）字段初始化/数组元素初始化+条件 move/循环整根重赋值不再泄漏（c=false 按叶守卫；c=true 接管/跳过），两路 run 0；负例：条件 move 后读/整根 drop → E-USE-AFTER-MOVE、部分初始化 drop(p) → E-UNINIT-USE；边界：Box/Ref in uninit、整根条件消费（R19 旧路径）、动态下标元素、循环字段首次初始化（E-UNSUPPORTED）；`init_flow.rs` 8→10；测试 1671→1673；H3 仍过（100k 行 2.16s）；诊断码 102；**B2-R14（2026-12-20/21）**：**GL-11c/GAP-03 深路径扩展——多级 `Box` 自动解引用 + `Box` 内数组/元组字段与条件 move**：parser 嵌套泛型闭合修复（`parse_type` 实参循环在 `pending_gt>0` 即 `break`：`struct P { b: Box<Box<Q>>, k: i64 }` 的 `>>,` 不再把字段逗号当泛型实参分隔）；checker 字段访问任意层 Ref/Box 自动解引用链（终点 Tuple/Struct；`Box<Box<Q>>.s`、`Box<(T,U)>.0`、`&Box<Box<Q>>.s`）；checker 下标先剥 Box 链（`Box<[T;N]>`/`Box<Vec<T>>`）；lower 字段读/地点与下标读/地点同样构造 `deref_tys`/`box_derefs` 逐层 `Deref`；R10/R11/R12 机制自动衔接（`move_key`/`place_key` 多层 `*`、`field_chain_mir_path` 多层 Box+`#i`、`emit_guarded_children` Box 递归 + 内层/外层 `free`、`#i` 元素守卫/覆盖/兄弟读）；`p.b.s`/`p.b.s=new`/整 `p.b` move、`Box<Box<(String,i64)>>.0`、`p.arr[0]` 条件 move/覆盖/兄弟读/整 `Box<[String;2]>` move 两路 run 0 + MIR（`drop(_2.b.*.*.s)`、`free(copy _2.b.*)`+`free(copy _2.b)`、`drop(_2.arr.*[#..])`、`free(copy _2.arr)`）；负例：未知字段 Box/Ref → E-FIELD-UNKNOWN、Box 数组常量越界 → E-INDEX-OOB、条件 move 后读 → E-USE-AFTER-MOVE；边界：`Box<[T;N]>` 动态下标仍保守整根（之后用 p → E-USE-AFTER-MOVE；不用 p 时两路 run 0 不双 free 可能泄漏）、`Box<Vec<T>>` 下标未纳入、多级 Box 方法自动解引用未扩；`box_field_move.rs` 4→6；测试 1675→1677；H3 仍过（100k 行 1.96s）；诊断码 102；**B2-R16（2026-12-20/21）**：**GAP-03 动态下标数组元素移出/覆盖——根数组元素级运行时 drop 标志**：`dynamic_elem_roots` 检测已初始化 owned 根数组含动态下标 `a[i]`（跳过 R4 整根条件消费/R12 未初始化根；只收根数组）；`install_dynamic_elem_flags` 为全部元素装 `<fflag:#root:名.#k>`（初值 true，并入 R11 候选）；`mark_place_moved` 特判动态元素 → 运行时 `for k: if i==k flag_k=false` 清实际元素 + 静态通配 moved `["#*"]`；释放走 R9/R11 元素守卫（`switch flag_k → drop(a[#k])`），**c=false 不再泄漏整数组、c=true 不双 free**；`a[i] = new`：`drop_old_for_assign` 按元素 flag 守卫旧值（动态下标 Drop 只验不标 moved）→ 赋值 → `mark_place_initialized` 只置实际元素 flag；`unmark_place` 保留通配；`same_place` 动态地点禁用；`move_check`：`place_key` 根动态 Index → `#*`、`paths_overlap` 通配（`#*` 与任意 `#i` 相交）、`unmark_place` 含 `#*` 不清、Drop 动态下标豁免等长通配祖先；`let x=a[i]`/`if c`/`return a[i]`/`take(a[i])`/参数数组/`a[i]=new`/连续覆盖/动态 move 后覆盖/条件赋值两路 run 0；只读/Copy 数组/动态读后 const move 不变；负例：动态 move 后读/再次动态 move/整根 move/循环内动态 move/自赋值 `a[i]=a[i]`/互赋 `a[j]=a[i]`/字段数组 `p.a[i]` → E-USE-AFTER-MOVE（保守）；`array_elem_flags.rs` 2→4；测试 1678→1680；H3 仍过（100k 行 2.16s）；诊断码 102；**B2-R17（2026-12-20/21）**：**GAP-03 字段数组动态下标**：`dynamic_elem_bases` 检测已初始化 owned 根（根数组或纯字段链字段数组 `p.a[i]`/`q.p.a[i]`；Box 内数组/常量下标链/未初始化根/R4 整根条件消费根跳过）；`install_dynamic_elem_bases` 为 `基路径+["#k"]` 装元素 `<fflag>`（初值 true）；`dyn_elem_index` 识别 `[Field*]+[Index{None}]` → (root, idx, base)；动态 move 运行时清 `["a","#k"]` flag + 静态通配 `["a","#*"]`；释放按元素守卫（其余元素照常析构）；**兄弟字段 `p.k`/`q.z`/`q.p.k` 动态 move 后仍可用**；`p.a[i]=new` 按 flag 守卫旧值并只置实际元素（动态 Drop 含字段前缀）；整数组 `let y = p.a` 正常；`move_check` 动态 Index 一律追加 `#*`（`["a","#*"]`），读 `p.a[0]`/整数组 `p.a`/整根 `p`/再次 move → E-USE-AFTER-MOVE，`p.k` 允许；`p.a[i]`/`q.p.a[i]`/参数根/整数组移出/赋值/覆盖/条件两路 run 0；负例 6 类；Box 内数组 `p.arr[i]` 仍边界；`array_elem_flags.rs` 4→6；测试 1680→1682；H3 仍过（100k 行 2.18s）；诊断码 102；**B2-R18（2026-12-20/21）**：**GAP-03 Box 内数组动态下标**：`dyn_base_mir_path` 沿 HIR 字段链走 `root_ty`、每段/末尾剥离 Box 链（`*` 段）→ 基路径 `[]`/`["a"]`/`["arr","*"]`/`["arr","*","*"]`/`["*"]`/`["*","a"]`/`["inner","*","a"]`（`walk_field_chain` 支持 `*` 段）；`install_dynamic_elem_bases` 装 `基路径+["#k"]` 元素 `<fflag>`；`dyn_elem_index` 允许基投影 `Field`/`Deref`（`*`）；动态 move 清 `["arr","*","#k"]` + 静态通配 `["arr","*","#*"]`；`emit_dyn_guarded_old_drop` 沿 base 构造 `Field`/`Deref` 前缀 + 动态 Index；释放复用 R9/R11/R14 Box 守卫（元素 Drop + Box `Free`，`Box<Box<[T;2]>>` 两层 Free）；**兄弟字段 `p.k`/`b.k`/`p.inner.z` 可用**；`p.arr[i]`/`cond`/`assign`/`assign_after_move`/`Box<Box<[T;2]>>`/Box 根数组 `b[i]`/Box 根结构体 `b.a[i]`/`Box<Inner>` 字段数组/两路 run 0；负例 6 类（读/整数组/整根/再次 move/自赋值/互赋 → E-USE-AFTER-MOVE）；常量下标链 `p.qs[0].a[i]`、嵌套数组 `p.m[i][j]` 仍边界；`array_elem_flags.rs` 6→8；测试 1682→1684；R14 `box_field_move` 动态边界用例保留（现走元素 flag）；H3 仍过（100k 行 2.18s）；诊断码 102；**B2-R20（2026-12-20/21）**：**GAP-03 静态常量下标链/嵌套数组（外层维静态）动态下标**：`walk_field_chain`/`dyn_base_mir_path` 支持 `#i` 段（剥离 Box 链 → Array 越界检查 → `#i`）；`dyn_elem_index` 基投影允许 `Field`/`Deref`/`Index{Some}`；`emit_dyn_guarded_old_drop` 沿 base 构造 `#i` 常量下标临时 + `Index` 投影；`p.qs[0].a[i]`（`["qs","#0","a"]`）/`p.qs[1].a[i]`/`p.m[0][j]`/`m[0][j]`（`["m","#0"]`/`["#0"]`）/`p.arr[0][j]`（`["arr","*","#0"]`）：动态 move 清 `P+["#k"]` + 静态通配 `P+["#*"]`；释放按元素守卫（嵌套两维递归）；**兄弟行 `p.qs[1].a[0]`/兄弟字段 `p.qs[0].k`/`p.k` 可用**；`p.qs[0].a[i]=new`/`m[1][j]=new` 按 flag 守卫旧值并只置实际元素；`m[0][j]` 后再读 `m[1][0]` 允许；负例：同元素/整 `a`/整行 `qs`/同子数组 `m[0][0]`/外层动态 `m[i][j]` 后读 → E-USE-AFTER-MOVE（保守）；**外层动态 `m[i][j]`/`p.qs[i].a[j]` 仍边界**（不进 flags，整根保守/可能泄漏不双 free）；`array_elem_flags.rs` 8→10；测试 1684→1686；H3 仍过；诊断码 102；**用户 2026-12-21 08:1x 指示本轮结束后先暂停 → R20 收口后暂停**；**B2-R21（2026-12-20/21）**：**GAP-03 动态外层/行/子数组/2D 动态单元**——统一 `DynShape` 形状（`prefix` + 动态维 + 1D 尾静态/2D 间静态+第二动态维；`suffixes`=owned 叶路径）；`dynamic_shapes` 对每个地点形态表达式求链分类（1D 单元/行/子数组、2D 动态单元；≥3 维/动态+静态+动态+静态等跳过边界）；`install_dynamic_shapes` 装全部叶子 `<fflag>`；`dyn_match` 按 `prefix/mid/second` 匹配；`emit_dyn_set` 按实际行/单元清置叶子；`emit_dyn_guard_old` 旧叶子守卫（动态 Drop 地点 → `is_dyn_drop` 只验不标）；`m[i]`/`p.qs[i]`/`p.qs[i].a`/`p.arr[i]`/`m[i][j]`/`p.qs[i].a[j]`/`p.arr[i][j]` 动态 move 释放按叶子守卫（嵌套两维）；`m[i][j]=new`/`m[i]=row`/`p.qs[i]=A(..)`/`p.qs[i].a=[..]` 按 flag 守卫旧叶子并只置实际叶子；动态 move 后读任一行/列/单元/整数组保守 E-USE-AFTER-MOVE，兄弟字段 `p.k`/`p.qs[r].k` 仍可用；`array_elem_flags.rs` 10→12；测试 1686→1688；H3 仍过（100k 行 2.25s）；诊断码 102；**B2-R23（2026-12-20/21）**：**GAP-03 动态下标形状推广——任意动态维 + 动态间/尾静态段**（`DynShape` 推广为 `prefix + (Dyn + mids[i])*`；`mids[i]`=第 i 动态维后静态段，末段=尾静态；`lens` 每维长度）；`classify_chain` 支持任意 ≥1 动态维（3D 动态单元 `m[i][j][k]`、2D 动态单元+尾字段 `p.a[i][j].s`、2D 整单元 `p.a[i][j]`、整行 `p.a[i]`/整面 `m[i]`/内行 `m[i][j]`、Box 3D `p.arr[i][j][k]`）；`emit_dyn_set`/`emit_dyn_guard_old` 递归嵌套索引循环；`build_dyn_leaf_place` 按 `prefix+(Dyn+mids[i])*+lp` 构造；静态通配 `prefix+(#*+mids[i])*`（3D → `#* #* #*`；2D+尾字段 → `a #* #* s`；整单元 → `a #* #*`；整行 → `a #*`）；动态 move 清实际命中叶子；`m[i][j][k]` 后读任一行/面/单元保守 E-USE；`p.a[i][j].s` 后兄弟 `p.a[1][0].n` 允许、同字段/整单元 E-USE；整单元 `p.a[i][j]` 后读 `p.a[1][0].n` E-USE；动态外层+静态内层 `m[i][0][0]` 后读 `m[1][1][1]` 允许（通配 `#* #0 #0` 精确）；`array_elem_flags.rs` 12→14；测试 1690→1692；H3 仍过（100k 行 2.30s/251.6MB）；诊断码 102
- [ ] **GL-04b 用户泛型**：单态化、mangling、预算、去重
- [ ] **GL-04c 并发/内存模型**：`Send`/`Sync`、线程模型、数据竞争、`Shared<T>`/`CriticalSection`；规范正文 **23 章**（GAP-03）；🟡 第 142–156 轮已落 ISR 检查/原子序/Send-Sync/CriticalSection/Shared；R31 补 owned enum needs_drop/move/drop（所有权/析构侧）；**新一批 R1（2026-12-20）** owned enum `match` 静态 move 追踪 + 未绑定 owned 载荷析构（修 double-free；`tests/enum_drop.rs` 3 项）；**新批 R4（2026-12-20）引用/解引用后移出 owned 拒绝（`E-MOVE-OUT-OF-REF`，诊断码 101；`*r`/`h.s` 经 `&`/`&mut`/`match *e`/`vec_push(v, r.s)`/`string_free(r.s)` 等；旧代码 `--run` exit 116 双 free/UAF；`tests/move_out_of_ref.rs` 2 项）**；**新批 R10（2026-12-20）`mem_replace`/`mem_swap` 不析构替换/交换原语（BI-31/BI-32；旧值移出到结果、新值 move 进 `*place`；目标局部/字段/`arr[i]`/`*r`；`T` 不含引用；owned 自别名 `mem_replace(&mut x, x)`/`mem_swap(&mut x, &mut x)` → `E-BORROW-CONFLICT`；`tests/replace_swap.rs` 2 项；R7「`*r` replace/swap」边界收口）**；**新批 R5（2026-12-20）闭包捕获 owned 值（move 进 env + 体只读 `&T` + env 析构；非 Copy 闭包地点调用借用 = Fn 可重复；`&dyn Fn` 可用；`tests/closure_owned_capture.rs` 2 项）**；**R5 第二半：`&dyn Fn`/`&dyn Trait` 胖指针 data 借用跟踪（悬垂修复；`drop(x); d.m()`/`let g=f; d()` → `E-BORROW-CONFLICT`；NLL 放行；`closure_owned_capture.rs` 3 项）**；**R6（GAP-03 第四刀）：引用装进聚合/容器后的借用跟踪（瘦引用/`&mut`/`&str`/`&dyn`；`let w=R(&s); drop(s); w.r`、`let h=H2(&s as &str,..); drop(s); str_eq`、`let w=Rm(&mut s); s=..; w.r` 等旧 `--check` 0 → `E-BORROW-CONFLICT`；NLL：drop 不计 use + 提前返回 pending 释放；返回含引用聚合 `E-BORROW-ESCAPE`；`tests/ref_container_borrow.rs` 2 项；普通瘦引用局部拷贝/`for` 借用未做）**；**R7（GAP-03 第五刀/GL-04a）：赋值/替换旧值析构（`s=new`/`h=H(..)`/`h.s=new`/`r.s=new`/`*r=new`/`*b=new` 非 Copy 写回；旧值先 drop、RHS 先求值、`let mut s: T` 首次不 drop、move 后整根重初始化；旧 MIR 无 drop → 泄漏；新码 `E-UNINIT-USE`=102 拒绝未初始化 `&x`/`&mut x`/`*p`；`tests/replace_drop.rs` 2 项；`Vec<String>` 下标写/部分初始化聚合/未初始化读取/方法接收者/`for` 变量借用/raw 指针仍缺）；**R8（GAP-03 第六刀/GL-04a+GL-10）：初始化分析第二刀——跨分支/循环 may-init 保守化（`if` 落空分支交集、`else` 块线性、循环后恢复 before）+ 循环内首次初始化 owned `E-UNSUPPORTED` + 未初始化读取/方法接收者/字段/下标/match/for-each/`drop`/自赋值/返回一律 `E-UNINIT-USE`（R7 旧 `if c { s = .. }` 后 `&mut s; *r = new` run 116；读未初始化 run 248/249；`tests/init_flow.rs` 2 项）**；**R9（GAP-03 第七刀/GL-04a+GL-10）：字段级部分初始化跟踪（`h.s=a` 后读/借用/移出/重赋值/只 drop 已初始化字段/全字段齐升级整根/嵌套 `o.i` 升级；`h=H2(..)` 只 drop 旧已初始化字段）+ 条件 `return` live/moved 快照恢复（落空路径不再漏 Drop）+ match arm 作用域收口（bindings/`unbound`/`unbound_enum` arm 结束即 Drop；修早期 return 后暴露的未执行 arm 隐藏局部未初始化 Drop/双 free；R1 边界收口）；`tests/partial_init.rs` 2 项；诊断码仍 102**；**缺**线程/其余锁/SMP/litmus/happens-before 借用；**B2-R4（2026-12-20）**：**混合路径（R21 评审首候选）修复**——整根条件消费的运行时「值存在」drop 标志（`<drop-flag:#根:名>`；候选预扫描：已初始化 owned 根、条件/循环内整根 drop 或值使用、全函数无字段/下标/解引用使用）；`if c { drop(s) } else { s = new }` 不再误报 E-DOUBLE-DROP；仅条件 drop 的未走路径由 flag 守卫补析构（修泄漏）；条件整根 move/循环 drop+重赋值/嵌套 if/参数根同规则；flag-aware move_check（flag=true 守卫块入口清根 moved 项）；R19 标志改名 `<init-flag:#根:名>`；`flag_def_false` 顶层清标志后免死守卫；`init_flow.rs` 5→6（2 新混合测试：运行 c=true/false + MIR 守卫证据 + use-after-move 仍拒）；测试 1658→1659；**仅整根语义**：字段级混合路径/字段级运行时 drop 标志、静态 moved 非路径敏感（条件 drop 后使用仍 E-USE-AFTER-MOVE）、`drop(p.s)` 仍 E-DROP-REF 留后续；**B2-R30（2026-12-20/21）**：**GAP-03 `&mut` 借用的基必须是可写地点**——`let x: i64 = 5; let p: &mut i64 = &mut x; *p = 9` 不再静默改写不可变绑定（此前放行且 `x` 变 9）；`let mut` 局部/字段/下标、`&mut *p` 仍可；不可变局部/参数/`for` 变量/不可变字段/数组元素、`&T`·`*const T` 解引用 → `E-ASSIGN-IMMUTABLE`；`static mut` 的 `&mut (*X)` 在 `unsafe` 内允许（不可变 static 根 R29 起拒）；`for_borrow::string_boxes`、`move_borrow::move_while_mut_borrowed` 补 `let mut`（行为收紧，D81）；`borrow_soundness.rs` 42→44；测试 1707→1709；H3 仍；**B3-R2（2026-12-21）**：**GAP-03 `mem_replace`/`mem_swap` 的 `T` 可为 `&T`/`&mut T`**（引用是 Copy：旧引用返回、新引用写入；无析构）——`mem_swap(&mut r, &mut q)`（`&String`/`&mut String`）、`mem_replace(&mut r, &b)`、`&i64` 交换端到端可用；**含引用聚合**（元组/数组/切片 `(&String,i64)`/`[&String;2]`）仍 `E-UNSUPPORTED`；`&T` vs `&mut T` 不混 `E-TYPE-MISMATCH`；仅改 checker 引用-T 拦截（lower/emit/borrow 通用）；`replace_swap.rs` 2→4（`mem_replace_and_swap_reference_values`、`mem_replace_and_swap_reference_aggregate_boundaries`；n8/n9 改引用 T 类型不符负例）；测试 1712→1714；H3 仍过；诊断码 102 过
- 🟡 **GL-04d Cap 撤销/UserPtr**：第 157 轮 Cap 构造点/审计/反伪造加固已落；**R27（2026-12-19）`UserPtr<T>`/`UserSlice<T>` 类型层第一刀**（`{ptr}`/`{ptr,len}`；`user_ptr_from`/`user_ptr_addr`/`user_slice_from`；不能解引用/索引/取字段/遍历/隐式转换/`as`；`Box<UserPtr>` 拒；`tests/user_ptr.rs` 3 项）；**R28（2026-12-19）`user_copy_in`/`user_copy_out` 显式安全拷贝边界**（内核 `[T]` ↔ 用户内存、`min` 夹取、可复制纯数据元素、必须 `unsafe`、`@__man_user_copy`；`tests/user_copy.rs` 2 项）；**R29（2026-12-19）范围算术校验 + copy fail-closed**（`user_ptr_in_range`/`user_slice_in_range`：非空/不溢出/不回绕/≤ `USER_ADDR_LIMIT`；空/零大小恒真；`user_copy_in/out` 非法范围 → 0 且不触碰内存；`tests/user_range.rs` 2 项）；**缺**同步撤销、派生失效、MMIO 解映射、`E-CAP-REVOKED`、`validate`/映射校验、页表隔离、故障处理、在途 DMA；**R32（2026-12-19）`lanc audit unsafe` 账本补用户地址（`user_ptr_from`/`user_slice_from`，安全构造记入）/用户拷贝边界（`user_copy_in/out`，与 unsafe 块·`unsafe fn`·Cap 构造同级要求理由）；`tests/audit_cap.rs` 2 项；OQ-U-10 Cap 撤销/派生/epoch 设计稿（19 §4.12，**已裁决：最小但完整；待实现；其他 GAP-07 项仍在 Gate-L P0**）**；**R34（2026-12-19）Cap 生命周期“最小但完整”已落（OQ-U-10 裁决）**：`cap_derive(&parent, read, write, off, len)`（权限/范围 ⊆ 父）、`cap_revoke(cap)`（自身+全部派生子树失效；无效 no-op）、**作用域退出自动撤销**（Cap Drop glue；无任务原语前为“任务退出自动撤销”的当前载体）、epoch 句柄（i64 slot+epoch；布局 8 字节不变）+ `cap_mmio_read/write` 访问前校验 → **有定义失败（运行期 `E-CAP-REVOKED`，18 §4.4 登记，`codes::ALL` 仍 100）**、`cap_valid(&cap)` 安全查询、`cap_derive`/`cap_revoke` 必须 unsafe + `lanc audit unsafe` 计入 Cap 账本要求理由；`tests/cap_lifecycle.rs` 3 项（7 运行期 exit 9 + 9 静态负例 + audit + IR/MIR/no_alloc）+ `tests/cap_qemu.rs` 1 项（x86_64 freestanding QEMU `BLBV`）；**仍缺**：页表/CR3/映射权限、`validate`/EFAULT、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`cap_revoke_all(domain)`、32 位/重叠检测；**R37（2026-12-19）`user_copy_in_checked`/`user_copy_out_checked`（i64：`-1`=算术 EFAULT/空指针、`>=0`=元素数；`0`=空拷贝；旧 in/out fail-closed 0 不变；`unsafe`+审计；`tests/user_copy.rs` 3 项；仍无页表/硬件故障/validate）**；**新批 R2（2026-12-20）`user_read_checked`/`user_write_checked`**（单元素 checked 读/写；`0`=成功/`-1`=算术非法/空指针/`index>=len` 越界；失败不触碰内存；元素纯数据非零大小含聚合；`unsafe`+审计；`tests/user_rw_checked.rs` 2 项；仍无页表/硬件故障/validate）（GAP-07 仍 🟡）；**R13（2026-12-20）**：`user_slice_addr` + copy 重叠检测 + 目标位宽感知 USER 上限（32 位 2^31 / 64 位 2^47；含 cap_from_mmio）；`tests/user_overlap_addr.rs` 2 项；**R14（2026-12-20）**：字节级严格批量 checked 读写（`user_read_bytes_checked`/`user_write_bytes_checked`：严格 offset+len、重叠拒绝、`#[no_alloc]`、audit 账本）；`tests/user_bytes_checked.rs` 2 项；**R15（2026-12-20）**：32 位目标 riscv32 QEMU 运行期验证 2^31 上限（UserPtr + Cap 五档）+ 修 cap helper 32 位链接 + 32 位切片胖指针缺陷钉住（R16 修）；`tests/user_addr_limit_32.rs` 3 项；**R16（2026-12-20）**：32 位切片胖指针修复（Aggregate 16B 槽 + zext；riscv32 QEMU 扩 UserSlice/字节级五档；pin 翻转；仍缺 32 位 String/Vec/HashMap/含胖字段聚合）；**R22（2026-12-20）**：32 位固定表示布局一致性（`String`/`Vec`/`HashMap` 24B、`str`/`&str`/`&[T]`/`UserSlice` 16B、`Cap` 8B(i64) 与 LLVM 一致；含这些字段的结构体/数组 32 位偏移/`size_of` 修正；debug 24/16；`target32_layout.rs` 3 项（riscv32 QEMU 五档胖字段结构体、riscv32 IR、宿主运行）+ `l-types` Cap 测试；仍缺 32 位 String/Vec/HashMap 运行期（无 malloc）、32 位堆/宿主、页表/CR3/validate/EFAULT/TOCTOU/DMA/cap_revoke_all(domain)）；**B2-R3（2026-12-20）**：**32 位 `malloc` ABI 对齐 + 32 位堆容器运行期**——32 位 `declare ptr @malloc(i32)`，所有 `@malloc(i64 X)` 经 `@__man_alloc_bytes`（`X>4GiB-1` panic、否则 `trunc` 到 i32；64 位保持 `@malloc(i64)` 不变）；用户 `#[no_mangle] extern "C" fn malloc/free` 自带分配器时省 `declare`（clang `.ll` declare+define 同名 libc 报 invalid redefinition）；Vec 下标读/写 len 偏移固定 **8**（旧 `pointer_bytes`=4 on 32-bit → `v[i]` 误 panic）；`@__man_string_from`/`@__man_alloc_checked` 排到用户函数后（freestanding `_start`=镜像基址；旧发在开头 → 用 `String::from`/`alloc` 即链接失败）；`target32_heap.rs` 2 项（riscv32 QEMU 五档 测试内 C ABI bump 分配器下 String/Vec/HashMap/struct/drop + IR ABI）；测试 1656→1658；分配器为测试内 bump（非 32 位 libc/内核堆；OOM 路径未验）
- [ ] **GL-04e 包可见性**：跨包 `#[internal]` 发射点 + 负例
- [ ] **GL-04f 语法人体工程学**：`@`/表达式导向/模式糖/`fmt` 折行；GAP-19；**B2-R5（2026-12-20）**：**元组源语法第一刀**——元组字面量 `(a, b)`（≥2 项/尾逗号；`(e,)` 报 E-PARSE-TOKEN）、字段 `t.0`/`t.1`（含嵌套 `n.0.1`/`n.0.10`：`.` 后数字按整数字段切分、不词法成浮点，D-G-13）、元组类型/参数/返回/结构体字段/数组/Vec（Copy）/`&`·`&mut`·`Box` 元组自动解引用、owned 字段 move/覆盖（`emit_field_drops` Tuple 分支）；checker `tuple_field_access`（越界/非数字/元数/元素类型诊断）；文法 66 规则 + 样本 81 + D-G-13；`tuple_syntax.rs` 新 2 测试；测试 1659→1661；**边界**：单元素元组 `(e,)`/解构 `let (a,b)`/元组模式/元组字段部分初始化/元组结构体 `struct S(u8)` 仍未做；`Vec<(String,i64)>` 下标仍既有 Vec 边界；**B2-R6（2026-12-20）**：**元组解构 `let (a, b) = e`**——≥2 项、元素 ident/`_`/`mut`/嵌套元组模式；`let (a,b): (T,U) = e`；`let mut (a,b)` 全部绑定可变；resolve 去糖为合成临时 `__man_tup$<id>_<arity>` + 逐字段 `let`（临时含 `$` 不可拼写、自动 drop、不报未使用；嵌套再建子临时；`_` 字段随临时作用域末析构）；checker 在合成临时上校验「模式元数 == 元组元数」（`E-TYPE-MISMATCH`「元组模式有 N 项，却匹配…」/非元组「需要元组值（或 `&`/`Box` 元组）」；`&`/`Box` 元组按一层自动解引用；owned 引用移出仍 `E-MOVE-OUT-OF-REF`）；文法 66→68 规则（`LetPat`/`TuplePat`/`TupleElem`）+ 样本 81→85 + D-G-14；`tuple_syntax.rs` 2→3 测试；测试 1661→1662；**边界**：`if let`/`while let`/`let ... else`、`for (a,b)`、元组模式 match、单元素 `(a,)`、元组结构体、同作用域遮蔽（E-RESOLVE-DUPLICATE）、`_` 字段作用域末析构（非立即）、合成临时名可能出现在个别诊断仍留；**B2-R8（2026-12-20）**：**元组结构体 `struct Pair(T1, T2)`**——按位置字段名自动 `"0"`/`"1"`…（≥1 项/尾逗号；`struct S()` 零字段 → E-PARSE-TOKEN）；`Pair(a,b)` 构造、`p.0` 读写/借用/`&`·`&mut`·`Box` 自动解引用/嵌套 `w.0.1`/`self.0`/数组/Vec(Copy)；`let (a,b) = p` 按位置解构（checker `tuple_like_items` 认「字段名恰为 0..n-1 的结构体」+ 一层 `&`/`Box`；命名结构体仍拒绝；元数/类型错 E-TYPE-MISMATCH）；构造/字段/布局/move/drop 全部走既有结构体路径（lower/MIR/borrow 零改动；无新 AST/HIR/MIR 形状）；`S(a,b)` 模式/结构体模式 match 仍不支持、`offset_of(S,0)` 数字字段名不支持；文法 68 规则（`StructItem` 扩展）+ 样本 85→88 + D-G-15；`tuple_struct.rs` 新 2 测试；测试 1663→1665；**B2-R13（2026-12-20/21）**：**GL-04f `for (a, b) in xs` 元组解构遍历**（parser 解析元组目标；`for (a,b) in a..b` 语法拒绝；ForEach 体首插入 `let (a,b) = __man_for$<file>_<start>_<end>` 复用 R6 解构去糖；`&v`/`&mut v`/`&arr`/切片/数组/`Pair` 元组结构体 Copy 元素均可用；`continue`/`break`/`_`/`mut`/嵌套）；8 负例（范围/单项/空 → E-PARSE-TOKEN；元数/非元组 → E-TYPE-MISMATCH；非迭代源/owned 值 → E-UNSUPPORTED；owned `&v` → E-MOVE-OUT-OF-REF 边界）；文法 68→69 规则（`ForBind`）+ 样本 88→91（G-S-89/90/91）+ 决策 15→16（D-G-16）+ 05 同步；`tuple_syntax.rs` 3→5；测试 1673→1675；H3 仍过；诊断码 102；**B2-R15（2026-12-20/21）**：**GL-04f 单元素真元组 `(e,)`/`(T,)`/`(a,)`**：parser 类型 `(T,)`→Tuple([T])（`(T)` 仍括号）；表达式 `(e,)`→Tuple([e])（`(e)` 仍括号）；模式 `(a,)`（尾逗号）合法、`(a)` 仍 E-PARSE-TOKEN；`for (a,) in xs` 合法、`for ()` 文案改「至少需要 1 项」`for (a,)`/`for (a, b)`、`for (a,b) in 0..3` 仍拒绝；dump/checker display/MIR 类型打印 `(T,)`；复用 R6 解构 `__man_tup$N_1`、checker `tuple_like_items` 1 项、for-each、R9 元组字段守卫；字面量/类型/字段 `.0`/参数返回、owned `(String,)` 移出/`_`/`mut`、1 字段元组结构体 `W(i64)`、数组/Vec `for (a,)`、嵌套 `((a,), b)`/`((c,),)`、条件 move `t.0` 两路 run 0；8 负例（`(a)` 语法、元数、非元组、`t.1`、类型元数、显示、for 范围/空）；文法 `TuplePat`/`TupleExpr` 重写（规则仍 69）+ 样本 91→95（G-S-81/85 转 accept、+G-S-92..95）+ 决策 16→17（D-G-17）+ 05 同步；`tuple_syntax.rs` 5→6；测试 1677→1678；H3 仍过（100k 行 2.19s）；诊断码 102
- 状态：**未过**；GL-04a/c/d 部分，GL-04b/e/f 未完成。；**B2-R4（2026-12-20）**：**混合路径（R21 评审首候选）修复**——整根条件消费的运行时「值存在」drop 标志（`<drop-flag:#根:名>`；候选预扫描：已初始化 owned 根、条件/循环内整根 drop 或值使用、全函数无字段/下标/解引用使用）；`if c { drop(s) } else { s = new }` 不再误报 E-DOUBLE-DROP；仅条件 drop 的未走路径由 flag 守卫补析构（修泄漏）；条件整根 move/循环 drop+重赋值/嵌套 if/参数根同规则；flag-aware move_check（flag=true 守卫块入口清根 moved 项）；R19 标志改名 `<init-flag:#根:名>`；`flag_def_false` 顶层清标志后免死守卫；`init_flow.rs` 5→6（2 新混合测试：运行 c=true/false + MIR 守卫证据 + use-after-move 仍拒）；测试 1658→1659；**仅整根语义**：字段级混合路径/字段级运行时 drop 标志、静态 moved 非路径敏感（条件 drop 后使用仍 E-USE-AFTER-MOVE）、`drop(p.s)` 仍 E-DROP-REF 留后续

### GL-05 语言参考手册 + 完整清单 + 零基础教程

- [ ] 只读文档能写代码：语法/类型/布局/失败语义/unsafe/能力/工具链
- [ ] **完整清单**：27 关键字、属性（AT）、内建类型/函数（BI-01..25）、概念/术语、工具命令、诊断码索引；与源码 `KEYWORDS`/`KNOWN_ATTRS`/BI 表/`codes::ALL` 对照，不手写第二份
- [ ] **零基础教程**（桌面只保留 HTML `C:\Users\20823\Desktop\Man语言-零基础教程.html`；维护源 `docs/manual/00-零基础教程.md`；生成 `docs/manual/build_html.py`）：从安装/第一行到 UART；每节“概念→例子→预期输出/错误→常见坑”；每例标 ✅ 当前可用 / ⬜ 1.0 规划中；例子可校验
- [ ] 教程覆盖：变量/类型/表达式/控制流/函数/结构体/枚举/match/数组/切片/字符串/Vec/Option/Result/所有权/借用/unsafe/asm/Cap/MMIO/中断/包/工具链/UART
- [ ] 每个关键词/内建/概念在教程或附录清单中至少一个解释 + 例子
- [ ] 第一个 UART 驱动教程（x86 freestanding/QEMU；从空目录到串口输出）
- [ ] 不变量清单
- 状态：**v0.2.1 草稿已起**（维护源 `docs/manual/00-零基础教程.md`；桌面只保留 HTML `C:\Users\20823\Desktop\Man语言-零基础教程.html`；含预备课、完整类型表、String 专章、FAQ、术语表；13 章手册骨架仍在 `docs/manual/README.md`）；未达“只读能写代码”，未逐例 CI 验证。

### GL-06 Dogfood 预演

> 执行计划：`Man语言开发/docs/l7/dogfood-plan.md`。

- [ ] 用 Man 写 ≥5k 行非平凡程序（建议编辑器核心：文本缓冲 + 高亮 + 文件树 + LSP 客户端）
- [ ] Windows/Linux 上跑通 `lanc` + LSP/DAP + fmt + pkg
- [ ] 记录借用误报/千行、缺库、工具链卡点、性能瓶颈
- 状态：未做；没有这条，Gate-L 是假过。

### GL-07 契约生成化

- [x] `diag.rs::codes::ALL` → 18 章全量清单（脚本）
- [ ] `KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` → 属性表
- [ ] `--help` → CLI 表
- [ ] CI `git diff --exit-code`
- 状态：诊断码表已生成；关键字契约测试已锁；属性/CLI/生成式对照/CI 未做。

### GL-08 平台契约 / host std（GAP-20，语言 24 章）

- [ ] core/alloc/std 分层、allocator/`Region`/OOM（GAP-17）、host std 最小 API（文件/进程/线程/时间/Unicode）
- [ ] freestanding 契约、`PlatformSpec`/`E-PLATFORM-*`、FFI/原生链接（GAP-10/20）
- [ ] 编辑器/UI/Pure 的 host 侧验收（file/thread/string 可用）
- 状态：规范 24 章已写；仅 G8-0（OOM→panic）与 G8-3（启动契约/GAP-18，已关闭）落地，host std/allocator/`PlatformSpec` 仍 ⬜。

### GL-09 地基硬化门（2026-12-14 新增；语言/编译器可信，不替代 GL-01..08）

> 用户要求"先让地基足够强大"；详细清单与"不属于地基"的边界见语言 22 章 §4.0、17 章 §3.2.16.1。

- [ ] 语义健全性：GAP-01/02（已关闭）/04/08（安全子集无 UB、借用 vs `noalias`、provenance/未初始化/部分 move、唯一文法/一致性）
- [ ] 并发/ISR：GL-04c + 23 章 + GAP-03/18（18 已关闭；Send/Sync、内存序、ISR 借用、SMP 启动）
- [ ] 借用/所有权健全性：GAP-02 补漏（R30 2026-12-19 移动即写：调用实参/聚合/`box_new`/`vec_push`·`vec_set`·`vec_insert` 的 owned value/`return` 与活跃借用冲突，`tests/move_borrow.rs` 2 项）；**R31（2026-12-19）含堆载荷 enum 的 needs_drop/move/drop**（`Msg::Text(String)` 类；按 tag 析构当前变体；`match` 绑定 owned 载荷；`tests/enum_drop.rs` 2 项）；剩余边界：多 owned 字段部分绑定泄漏细化、`*r` 移动、闭包捕获 owned、线程/锁/SMP/litmus
- [ ] 能力/地址空间：GL-04d + GAP-07/23（Cap 撤销/UserPtr、独立页表/CR3、syscall copy/validate、ABI 版本）；**B2-R3（2026-12-20）**：**32 位 `malloc` ABI 对齐 + 32 位堆容器运行期**——32 位 `declare ptr @malloc(i32)`，所有 `@malloc(i64 X)` 经 `@__man_alloc_bytes`（`X>4GiB-1` panic、否则 `trunc` 到 i32；64 位保持 `@malloc(i64)` 不变）；用户 `#[no_mangle] extern "C" fn malloc/free` 自带分配器时省 `declare`（clang `.ll` declare+define 同名 libc 报 invalid redefinition）；Vec 下标读/写 len 偏移固定 **8**（旧 `pointer_bytes`=4 on 32-bit → `v[i]` 误 panic）；`@__man_string_from`/`@__man_alloc_checked` 排到用户函数后（freestanding `_start`=镜像基址；旧发在开头 → 用 `String::from`/`alloc` 即链接失败）；`target32_heap.rs` 2 项（riscv32 QEMU 五档 测试内 C ABI bump 分配器下 String/Vec/HashMap/struct/drop + IR ABI）；测试 1656→1658；分配器为测试内 bump（非 32 位 libc/内核堆；OOM 路径未验）
- [ ] 生命周期/分配：GL-04a 剩余 + GL-08 + GAP-06/17/20（Drop 全语义、allocator/Region/OOM/PlatformSpec）；**B2-R4（2026-12-20）**：**混合路径（R21 评审首候选）修复**——整根条件消费的运行时「值存在」drop 标志（`<drop-flag:#根:名>`；候选预扫描：已初始化 owned 根、条件/循环内整根 drop 或值使用、全函数无字段/下标/解引用使用）；`if c { drop(s) } else { s = new }` 不再误报 E-DOUBLE-DROP；仅条件 drop 的未走路径由 flag 守卫补析构（修泄漏）；条件整根 move/循环 drop+重赋值/嵌套 if/参数根同规则；flag-aware move_check（flag=true 守卫块入口清根 moved 项）；R19 标志改名 `<init-flag:#根:名>`；`flag_def_false` 顶层清标志后免死守卫；`init_flow.rs` 5→6（2 新混合测试：运行 c=true/false + MIR 守卫证据 + use-after-move 仍拒）；测试 1658→1659；**仅整根语义**：字段级混合路径/字段级运行时 drop 标志、静态 moved 非路径敏感（条件 drop 后使用仍 E-USE-AFTER-MOVE）、`drop(p.s)` 仍 E-DROP-REF 留后续
- [ ] ABI/FFI：GAP-10（C ABI、版本化结构体、回调 ABI、对齐/packed、原生链接）
- [ ] 工程模型：GAP-22/11（多包 workspace/`#[cfg]`/目标选择/确定性构建/增量）
- [ ] 调试/可观测：GAP-24（DWARF 变量/CFI/多帧/跨平台 DAP、panic/串口帧）
- [ ] 编译器正确性：GAP-25（conformance、Man↔C 差分、错编译检测、多目标/多 O 级 CI、可复现构建）；**R40 收口（2026-12-20）**：最终审计 `docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`；R39 CI 工件实跑通过（`conformance-report-windows` 已产出）；tests 1497、诊断码 100；**Gate-L 未过、无发布**；**R35（2026-12-19）退出码差分 6→12 + H2 生成式差分常驻 6 seeds**（四路 Man `-O0/-O2` vs clang `-O0/-O2`；报告 `h2_diff_exit_cases=12`/`h2_generated_diff_cases=6`；conformance 14/14）；**R33（2026-12-19）H2 stdout 差分 2→8 例**（`tests/conformance.rs`；报告 `h2_stdout_diff_cases=8`；实测 108 正/118 负、226 组、文法 65 规则/38 样本）；**R39（2026-12-19）差分扩到 `-O0/-O2/-Os` 六路 + `h2_diff_opt_levels=3` + CI 工件步骤（`scripts\conformance-report.ps1` → `conformance-report-windows` artifact；R39/R40 实跑通过）**；**新批 R3（2026-12-20）三套差分扩 `-O0/-O1/-O2/-O3/-Os` 十路 + `h2_diff_opt_levels=5`**（`-O1/-O3` 进 H2 差分；无新测试函数；QEMU 目标机仍 `-O0/-O2`）；**R11**：QEMU 五档 15 次 + H2 随机种子常驻 4 seeds × 十路 + 夜间随机种子基（修 `fuzz-long.ps1` H2 段）；**B2-R19（2026-12-20/21）**：**GAP-25 H3 连续/夜间 soak**：`scripts\stress-h3-soak.ps1`（`-Iterations`/`-Scale`/`-Hours`/`-MaxIterations`/`-FailFast`/`-OutJson`/`-Label`）重复跑 `stress-h3.ps1`，解析每例耗时/峰值工作集，汇总 min/median/max/漂移并写 JSON（`man-h3-soak/1`）；本轮实跑 **scale1 ×5（5/5，32.14s；100k 行中位 2.17s/2.15–2.18/漂移 +0.03s/RSS 中位 251.0MB；10k 函数 1.93s；many-blocks-4k 0.73s）+ scale2 ×3（3/3，33.29s；100k 行中位 3.91s；10k 函数 4.08s；RSS 522.1MB）**，0 失败、无漂移/泄漏迹象；报告 `docs/l9.5/h3-soak-report.json`/`h3-soak-report-scale2.json`；**真正过夜（`-Hours 8`）未在本轮执行**（留夜间/发布前窗口）、多机/RSS/Linux 宿主全量/parser 形式等价/liveness worklist 仍余；测试仍 1684；诊断码 10；**B3-R1（2026-12-21）**：**GAP-25 P0 MIR 验证器活跃性 worklist + 共享位集 + 稀疏覆盖表**——`liveness` 改 worklist（`live_in`/`out` 变化才传播）+ `Rc<Vec<u64>>` 共享（链上后继 O(1) 共享前驱 `out`；空集/不可达 `global`/净变化 0 的块直接共享）+ `HashMap` 净操作（末次生效；修入口块数万 StorageLive 的 O(n²)）+ 子集/超集快速判定（`live⊆out` 换共享不 clone；`out⊆live` 跳过）+ 无后继块不缓存/传播；验证循环改 `base` 只读 + 稀疏覆盖表 `over: HashMap`（不再每块 clone 位集）；语义不变（may-live、入口 ⊥、不可达 `global` 打底）；`lanc` 加 `MAN_PHASE_TIME=1` 阶段耗时（stderr，默认关）；`l-mir/tests/verify.rs` 14→17（回边+join、kill 链、不可达 global）；**readall 40k `--check` 18.95s→10.4–10.9s（≈1.8×）**、readall 4k 0.62→0.53–0.55s、H3 many-blocks-4k 1.17→0.90s；测试 1709→1712；H3 仍过；诊断码 102 2
- [ ] 规范/手册/契约：GL-05/06/07
- [ ] **剩余 P0（GAP-03/07/25）不得 waiver**；GAP-01/02/18 已关闭；P1 项 waiver 必须写影响面+补救；GAP-26（形式化/认证）不进入 GL-09；不写工期。

状态：⬜ **未过**；这是 Gate-L 的补充门，和 GL-01..08（及 GL-10 稳定性门）一起判。

### GL-10 稳定性门（2026-12-14 新增，D81；横切硬约束，不替代 GL-01..09）

> 用户要求："不能因为一次更新或是别的什么原因因为 Man 语言本身的缺陷而带来损失。" 稳定性 = 发布/维护纪律；任何新功能不得以稳定性为代价。

- [ ] 语义/版本稳定：破坏性变更只进 edition；补丁/小版本不改语义；deprecation/迁移工具/说明（GAP-09）
- [ ] ABI/布局稳定：`repr(C)`/`layout_of`/std/`PlatformSpec` 兼容承诺；布局变更走版本化（GAP-10/20）
- [ ] 编译器行为稳定：所有 `-O` 语义一致；conformance + Man↔C 差分 + 错编译检测；修复不得静默改行为（GAP-25）；R35 退出码差分 6→12 + 生成式差分常驻 6 seeds；R33 H2 stdout 差分 2→8 例；R39 `-Os` 六路差分 + CI 工件；R3 `-O1/-O3` 十路差分 + `h2_diff_opt_levels=5`；**R11**：QEMU 五档 15 次 + H2 随机种子常驻 4 seeds × 十路 + `MAN_H2_SEED_BASE`；**R12**：数组元素级部分初始化/元素级 move-drop（修旧双 free；`assignop` 未初始化拒绝）
- [ ] 发布/更新稳定：可复现构建、哈希/SBOM、可回滚、离线、工具链可固定、无强制自动更新/遥测（GAP-12）
- [ ] 损失定义：**数据损坏/静默错值/无法启动/无法回滚 = P0**，阻断发布、不得 waiver
- [ ] 证据：升级/降级/回滚 smoke + ABI/布局回归 + 全 O 级/多目标语义一致 + 签核

状态：⬜ **未过**；与 GL-09 一起作为 Gate-L 的补充门。

### GL-11 系统级语言 1.0 补齐（2026-12-15 用户要求；当前开发即 1.0；不另设冻结/1.0 后版本）

> 用户 2026-12-19 澄清（ED-56）：**Man System 只走系统级；Man-App 应用版专用于 Pure 系统应用；Gate-L 不含 Man-App**；能补的直接一次性补进当前 1.0；**不新建文件**；**不把系统能力推到 1.x**；**通用宏/L10/应用/UI 不纳入**（编译期/const/位域/受限代码生成替代）。对应 GAP-28..31（P1，1.0 必过）+ 现有 GAP-03/07/10/24/25、GL-04a..f、GL-08/09/10。详见 `Man语言开发\规划清单\Man语言-待修清单.md` §0.0。

- [ ] **GL-11a 编译期/静态能力（GAP-28）**：const 泛型 + 完整 const eval + 静态聚合初始化 + 位域/寄存器布局 + 编译期断言 + 受限编译期代码生成；`static`/`const` 支持结构体/数组/设备表；代码体积/编译时间预算（🟡 2026-12-19 主线首刀：`const` 标量/单层聚合读 + `static` 聚合初始化 + `static` 初值类型检查；**R1+R2（2026-12-19）**：整数/bool/char 常量运算 + 浮点常量运算/比较/一元负号 + `as` 常量转换（含 float→int 截断、NaN/越界报错）；**R3+R4（2026-12-19）**：`const` 作数组长度 `[T; N]` 与重复次数 `[v; N]`（R3 顶层 const 名；R4 任意常量表达式）；**R5（2026-12-19）**：嵌套聚合 `const` 读（数组/结构体任意嵌套；索引/字段/传参/返回/`static` 初值）；**R6（2026-12-19）**：枚举值 `const`/`static` 初值与读取（unit/载荷/嵌套/Option·Result；`match`；枚举 LLVM 类型与布局对齐修复）；**R7（2026-12-19）**：编译期断言 `const _: () = assert(cond)`（`E-ASSERT-FAILED`；诊断码 100）；**R8（2026-12-19）**：布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`（BI-12/13/14；`assert(size_of::<S>() == N)` 可写）；**R9（2026-12-19）**：布局内建进数组长度/长度上下文（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]`；前向引用可用；自引用/循环 → `E-UNSUPPORTED`「无法确定」；寄存器布局 `#[repr(C)]`/packed/align 偏移断言）；**R10（2026-12-19）**：内建泛型 `Option`/`Result`/`Vec` 布局进长度上下文（`Option<After>` 前向、枚举载荷、重复次数、`const` 前向；内建泛型实例纳入 refresh）；**GAP-28 审计**：位域 → OQ-U-05、const 泛型 → OQ-U-06 待设计；**R11（2026-12-19）**：`const fn` 最小可用（`let`/`return`/`if`/`assert` + 嵌套调用 + 读 const；非 const 调用/递归显式报错；fuel=1024、嵌套≤32；运行期仍普通函数）；**R12（2026-12-19）**：`const fn` 循环/赋值（`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）；**R13（2026-12-19）**：修复 277 交主线缺口①②——`&dyn Trait` 字段/枚举 payload 可用（trait 声明可后置）、`Vec<&dyn Trait>` 元素方法调用不再误报 `E-DOUBLE-DROP`（`&dyn Fn` 字段/索引调用仍先 `let cb = …`，语法边界）；**R14（2026-12-19）P0 GAP-03 第一刀——字段级/部分 move**（`let a = p.s`/`take(p.s)`/`return p.s` 只移走字段；剩余字段仍 RAII Drop（逆声明序、嵌套递归）；字段可重初始化；move 检查路径感知；`drop(p.s)` 仍 `E-DROP-REF` 边界；无新诊断码）；**R15（2026-12-19）P0 GAP-03 第二刀——for-each 元素所有权收口**（`for x in xs` 仅 Copy 元素；非 Copy → `E-UNSUPPORTED` + 替代方案；修复数组/切片只读 `tmp`/`<for-iter>` 假阳性与参数数组 `E-DOUBLE-DROP` 假阳性；Copy 形态含 `Vec<&str>`/`Vec<&dyn Trait>` 全保留；owned 用 `for i` + `vec_pop`/`vec_remove`）；**R16（2026-12-19）P0 GAP-03 第三刀——`Shared<T>` 纯数据枚举**（`Color`/`Msg(i64)`/`Option<i64>`/`Result<i64,u8>`/嵌套枚举/结构体含枚举+数组/枚举数组；整值 volatile load/store `%enum.N`；含引用/String/Vec/Atomic/令牌载荷仍 `E-UNSUPPORTED`；QEMU 令牌内读写一致 `BLE`）；**R17（2026-12-19）P0 GAP-03 第四刀——纯数据枚举/结构体的元素复制语义**（`element_copyable`=Copy 或纯数据聚合；for-each/`Vec` 下标读写/`v[a..b]`/`vec_get` 放行 `Color`/`Msg`/`Option`/`Wrap` 等；含所有权仍 `E-UNSUPPORTED`；`vec_retain`/`vec_sort`/`vec_contains` 白名单不扩；`is_copy(Enum)` 仍 false；无新诊断码）；**R18（2026-12-19）`vec_retain` 纯数据元素放行 + GAP-03 剩余 OQ/关闭口径评审**（`vec_retain` 用 `element_copyable`（`Vec<Color>`/`Vec<Wrap>`/`Vec<Msg>` 通过；`Vec<String>`/`Vec<Bad>` 仍拒）；登记 **OQ-U-07/08/09**（`Shared<&T>`/生命周期；线程/SpinLock/Mutex/Once/SMP/litmus/HB/优先级/锁序（前置 GL-04b）；`Vec` owned move/消费式 for-each/条件分支流敏感（drop flags+路径敏感））；GAP-03 关闭口径→仍 🟡；无新诊断码）；**R19（2026-12-19）`const fn` 有界递归**（移除「递归显式拒绝」；深度 ≤32 层 + 调用预算 1024 次封顶；fact/fib/互递归可编译期求值；死递归/超深 →「嵌套过深」；递归调用计入 fuel；`for-each` 仍拒；无新诊断码）；**R20（2026-12-19）`const fn` 局部/`const` 数组下标读 + 数组 `for-each`**（`a[i]`/`A[i]` 常量下标、越界 →「const fn 的下标越界」；数组 for-each 含嵌套/全零数组/`break`/`continue`；`[0;N]` 元素按类型还原零值；切片/Vec for-each/下标赋值仍拒；无新诊断码）；**R21（2026-12-19）`const fn`/`const` 结构体字段读**（`P.a`/`L.p.b`/`W.k[1]`/`PS[1].a`/`mk().a`/局部与参数结构体；`Zero` 结构体字段按类型还原零值；引用基字段读仍拒；无新诊断码）；**R22（2026-12-19）`match` 表达式进常量求值**（枚举/`Option`/`Result` 变体 + 载荷绑定、整数/bool/char 字面量、`_` 兜底；`const`/`static` 初值与 `const fn` 内；arm 读外层 `let`/参数；可返回枚举；零枚举 tag 0；枚举 `==` 仍 checker 拒；无新诊断码）；仍缺位域、const 泛型、`const fn` 长度位置、字符串/非零指针静态初值；GAP-28 未关闭）；**B2-R22（2026-12-20/21）**：**GAP-28/GL-11a 字符串常量/静态初值**——`const S: &str = "…"`（读取 → `Rvalue::StrLit`，字节进 `Mir.strings`）、`static S: &str`（全局 `{ ptr @.str.N, i64 len }`）、含 `&str` 的常量/静态聚合（`[&str; N]`、结构体字段、`[S; N]` 重复、const 链/转义/空串）；`GlobalInit::Str(String)`；`eval_const_expr` 仅接受 `&str`/`str` 期望的 `StrLit`（插值串仍拒）；`eval_const_enum_variant` 拒绝枚举载荷字符串（`E-UNSUPPORTED`）；`intern_global_strings` 登记 `Mir.strings`；`const_value_rvalue`/`const_field_operand` 支持 `&str`；`global_init_text` `Str` → `{ ptr @.str.N, i64 len }`（`init_const_bytes` 不可达）；`const_strings.rs` 新 2（`const_and_static_string_initializers`、`const_string_boundaries`）；bins 127→128；测试 1688→1690；H3 仍过（100k 行 2.58s/273.8MB）；诊断码 102；**用户 2026-12-21 约 09:0x 指示本轮结束后先暂停 → R22 收口后暂停，B2-R23 待恢复*；**B2-R25（2026-12-20/21）**：**GAP-28/GL-11a 非零指针静态初值**——`static mut P: *const T = N`（整取不可变 static 地址）/ `= &(*B)[i]` / `= &(*X).a` / `= &(*M)[1][0]` / `= &(*W)`（静态内常量字节偏移；checker 仅 static 初值放行 `&T → *const T`）；`GlobalInit::PtrToGlobal { name, offset }` → codegen `ptr @N`（偏移 0）/ `ptr getelementptr inbounds (i8, ptr @N, i64 off)`（偏移 >0）；运行期 `**P` 读；`static mut` 目标/`*mut` 非零/`&N`/指针数组初值/类型不符/越界各报既有诊断（`E-STATIC-NOT-SYNC` 不可变 raw-ptr 仍保持、`const` 引用 static 仍拒、`E-UNSAFE-REQUIRED`、`E-INDEX-OOB`）；`const_strings.rs` 2→4（`static_pointer_initializers`、`static_pointer_boundaries` 11 负例）；测试 1694→1696；H3 仍过（100k 行 2.30s/250.7MB）；诊断码 102；**B2-R26（2026-12-20/21）**：**GAP-28/GL-11a 函数指针静态初值 + 指针/函数指针聚合初值**——`static P: fn(..) -> R = f`（含 `static mut`）、`[fn(..) -> R; N] = [f, g]`/`[f; N]`、结构体函数指针字段、嵌套二维函数指针表；`static mut PS: [*const T; N] = [N1, N2]`/`[&(*B)[i], …]`/`[N; N]`、结构体指针字段（含嵌套）与二维表；`GlobalInit::FnPtr { fn_id }` + `eval_static_init` 递归（指针→PtrToGlobal；函数指针→FnPtr；数组/重复/结构体→Aggregate；其余 eval_const_expr）；checker 在 static 初值（含元素/字段）期间放行 `&T → *const T`；codegen 函数指针 `fn_symbol` → `@l.<name>`；`const_strings.rs` 4→7（`static_fn_pointer_tables`、`static_pointer_aggregates`、`static_pointer_and_fn_aggregate_boundaries` 9 负例；R25 `n7` 改枚举载荷指针）；测试 1696→1699；H3 仍过（100k 行 2.22s/250.6MB）；诊断码 102；**B2-R27（2026-12-20/21）**：**GAP-28/GL-11a `const` 指针常量**——`const P: *const T = N`（整取 static 地址）/ `= &(*B)[i]` / `= &(*X).a` / `= &(*M)[1][0]` / `= &(*N)`（静态内常量偏移；const 初值放行 `&T → *const T`）；读取作运行期指针（`Rvalue::GlobalAddr { name, offset }`：offset 0 → `ptr @N`；>0 → `getelementptr inbounds i8, ptr @N, i64 off` 指令）；`const` 指针可作 static 初值（`static mut SP: *const T = P`）/指针数组元素（`[P, Q]` → `Aggregate` 重定位）/别名（`const Q: *const T = P`）；`const_strings.rs` 7→10（`const_pointer_constants`、`const_pointer_in_static_initializers`、`const_pointer_boundaries` 9 负例）；测试 1699→1702；H3 仍过；诊断码 102；**B2-R28（2026-12-20/21）**：**GAP-28/GL-11a `const` 函数指针常量 + 零指针常量读取**——`const F: fn(..) -> R = inc`（含一层别名 `const G = F`、非捕获闭包 `|x；**B2-R29（2026-12-20/21）**：**GAP-28/GL-11a `*mut` 非零静态初值**——`static mut P: *mut T = X`（X 为 `static mut`）/ `= &mut (*X)` / `= &mut (*B)[i]` / `= &mut (*SX).b` / `= &mut (*M)[1][0]` / `[*mut T; N] = [X, Y]` / `[&mut (*B)[i], …]` / `= B`；`&(*X)` → `*const T`；resolve static 初值里取 `static mut` 地址放行（`in_static_init`；读值仍拒）；checker static 初值聚合内 `&mut T → *mut T`；**并拒绝不可变 `static` 取 `&mut`**（`E-ASSIGN-IMMUTABLE`，修只读全局静默丢写/UB；初值与函数内、整体/字段/下标根）；`const_strings.rs` 13→15（`static_mut_pointer_initializers` 12 路 + 9 条 IR 断言、`static_mut_pointer_and_immut_boundaries` 9 负例）；测试 1705→1707；H3 仍过；诊断码 102；**B3-R3（2026-12-21）**：**GAP-28/GL-11a `static` 前向引用**——初值可引用源码里更晚出现的 static（取地址/重定位）；`static mut P_X: *mut i64 = X`（X 在后）、`= &mut (*Y)`、`[*mut i64; 2] = [X, Y]`、`&mut (*SX).b`（SX 在后）端到端可用（`--run` 读写回 0；IR 前向 `ptr @X`/`[ptr @X, ptr @Y]`/GEP @SX+8 在目标全局之前）；resolve 改**两遍**（先登记全部 static 名字/类型/index 并做属性/CS/Cap/对齐/Sync 检查；再按源码顺序解析初值并 push `HirStatic`，index=登记顺序）；`const` 早已预登记（const 链前向可用）；边界：前向读值仍 `E-UNSUPPORTED`；前向 `&mut` 不可变目标 `E-ASSIGN-IMMUTABLE`；不可变 raw-ptr static `E-STATIC-NOT-SYNC`（前向指针静态须 `static mut`）；`const_strings.rs` 15→17；测试 1714→1716；H3 仍过；诊断码 102 | ..`、`static mut SF = F`、`[F, dec]` 数组元素、函数实参 `apply(F, 41)`；读作 `Rvalue::FnAddr` → `@l.<name>`）；`const Z: *const T = 0i64 as *const T` 读取 → `Rvalue::NullPtr`（codegen `null`；可比较/传参）；负例：签名/初值类型不符 `E-TYPE-MISMATCH`、两层以上别名 `E-UNSUPPORTED`、`*mut` 零指针常量读取 `E-UNSUPPORTED`、`= 0i64` 非指针 `E-TYPE-MISMATCH`；`const_strings.rs` 10→13（`const_fn_pointer_constants`、`const_null_pointer_reads`、`const_fn_pointer_and_null_boundaries` 8 负例）；测试 1702→1705；H3 仍过；诊断码 102 *
- [ ] **GL-11b NLL/借用精度（GAP-29）**：NLL 进当前 1.0；真实驱动/内核借用模式回归；诊断解释；不再写“1.x 后可选”（🟡 R23 第一刀：MIR 后向 may-活跃性，借用活到持有者最后一次使用；共享/可变/切片/Vec 切片/`&str`/`&mut str`/循环局部/`match` 最后使用后可写；冲突仍报；`tests/nll.rs` 2 项 + `checks.rs` 12 处用例改「写后仍用」；help 改 NLL；R24 收尾：驱动风格回归 `tests/nll_driver.rs` 3 项（字段拆分/方法/`&mut [i64]` 缓冲区/切片/循环/早返回/引用重绑定）+ 修 `let mut r: &T; r = &y` 误报（`assign_target_mutability`）；两阶段接收者已可用、不做通用两阶段；仍缺返回借用传播/Index·Deref 精确路径/真实内核硬件跑测/GL-11d）；**R17（2026-12-20）**：for 借用遍历（`&Vec`/`&mut Vec`/`&arr`/`&mut arr`/`&[T]`/`&mut [T]` 元素引用；迭代器临时 `<for-iter>` 非 `tmp`（否则按语句释放漏报）+ 循环出口 StorageDead；`&mut` 下读容器/嵌套 `&mut`+`&` 冲突；`for_borrow.rs` 2 项）
- [ ] **GL-11c 系统服务标准库（GAP-30）**：host std/allocator/TLS/threads + `Box`/`HashMap`/完整 std 系统服务子集 + async/事件循环库；`no_std`/`#[no_alloc]` 保持；不做应用/UI 框架（🟡 R25 第一刀 + R26 收尾：`Box<T>`——`box_new`/`Box::new`/`box_take`；`*b` 读写/`&*b`/`&mut *b`；`b.field` 自动解引用（Copy/纯数据字段）；`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/含堆聚合（move 进堆 + 元素 drop glue + 外壳 free）；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配；`tests/box_heap.rs` 5 项；**R36+R38 `HashMap<i64,i64>` 第一/二刀（7+5 内建：new/insert/get/contains/remove/len/clear + with_capacity/capacity/reserve/keys/values；`tests/hashmap.rs` 4 项）**；仍缺 `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、HashMap 其他键值/`Entry`/`for` 迭代/`try_reserve`/`shrink_to_fit`、完整 std、async/事件循环、TLS/threads、core/alloc/std crate）；**R18（2026-12-20）**：`Box<T>` 非 Copy 字段访问与部分移动（`b.s` 读/移出/覆盖；剩余字段析构 + 外壳 Free；`*b=H(..)` 部分移出后剩余析构；借用冲突；`box_field_move.rs` 2 项；`box_heap.rs` 2 旧负例转正例）；**B2-R2（2026-12-20）**：**HashMap 第三刀**——`hashmap_get_or_insert(m, key, default)`（Entry-lite：存在返回旧值不覆盖/缺键插入 default）、`hashmap_shrink_to_fit(m)`（缩到最小 2 的幂；空表 free+cap=0；数据完整；缩后可再增长）、`hashmap_try_reserve(m, additional)->bool`（不 panic：过大/失败 false 表不变）；HIR/check/MIR/lower/borrow/move/effects/codegen + 3 个 `@__man_hashmap_*` helper；`hashmap.rs` 4→5（运行 + 2 静态负例）；测试 1655→1656；仍仅 `HashMap<i64,i64>`、无 Entry 枚举/`or_insert_with`/`for`/`try_with_capacity`/其他键值；**B2-R24（2026-12-20/21）**：**GL-11c Box 链自动解引用 for-each**——`for x in b`（b: `Box<Vec<T>>`/`Box<[T;N]>`/`Box<Box<...>>`，元素复制、仅 Copy、**不消费 Box**）、`for x in &b`/`&mut b`（`&Box<Vec<T>>` → x: `&T`/`&mut T`；`&Box<[T;N]>` Copy → 复制（兼容），非 Copy → `&T`/`&mut T`）、`for (a,b) in b` 元组解构；checker 剥 Box 链（值/引用内）+ lower `for_each_unwrap_box`/`derefs`（Box Deref → 可选 Ref → 引用内 Box Deref → Vec/Array；`vec_place`/`elem_place` 沿 derefs；值遍历不消费、循环出口释放 `<for-iter>` 借用）；`&b`/`&mut b` 期间写 `*b`/移 `b` → `E-BORROW-CONFLICT`；显式 `*b`/`&*b` 保持原语义；`for_borrow.rs` 2→4（`box_chain_for_each_value_and_borrow`、`box_chain_for_each_boundaries` 8 负例）；测试 1692→1694；H3 仍过（100k 行 2.17s/252.0MB）；诊断码 102
- [ ] **GL-11d 真实硬件/性能/独立验证（GAP-31）**：x86_64 真机+UEFI、Cortex-M/SBC；SMP/中断/DMA/IOMMU；真实驱动/内核/Pure 服务 dogfood；真实负载性能；独立评审
- [ ] **GL-11e 调试/测试/工具链**：DAP 多帧/CFI/完整变量/panic 故障帧；`lanc test`；CI/Linux 全量；full 安装包/干净 VM；证据脚本（GAP-24/GL-01/GL-10）
- [ ] **GL-11f SMP/内存模型/ISR/DMA/IOMMU**：SMP 锁/优先级反转/弱内存/litmus/超时取消（GAP-03/23）
- [ ] **GL-11g Cap/UserPtr/撤销/地址空间**：Cap 派生/撤销/epoch、UserPtr/UserSlice、syscall copy/validate、共享内存/设备能力（GAP-07/GL-04d）（🟡 R27 部分：`UserPtr<T>`/`UserSlice<T>` 类型层第一刀（不可解引用/索引/隐式转换）；R28：`user_copy_in`/`user_copy_out` 显式拷贝边界（`min` 夹取/纯数据/`unsafe`）；R29：`user_ptr_in_range`/`user_slice_in_range` 范围算术 + copy fail-closed；validate/映射校验/页表/撤销/派生仍缺）；**R34：Cap 生命周期最小但完整（derive/revoke 子树/自动撤销/epoch/访问校验/运行期 E-CAP-REVOKED/cap_valid/audit；QEMU BLBV）**；；**R37：`user_copy_*_checked` EFAULT 可区分（i64 -1/计数）**；仍缺页表/映射/validate/在途 DMA/解映射/任务重启；**R13（2026-12-20）**：`user_slice_addr` + copy 重叠检测 + 32 位目标上限（2^31；IR 核验）；**R14（2026-12-20）**：字节级严格批量 checked 读写（`user_read_bytes_checked`/`user_write_bytes_checked`）+ audit 账本；**R15（2026-12-20）**：32 位目标 riscv32 QEMU 运行期 2^31 验证 + cap 32 位链接修复；32 位切片胖指针缺陷 → R16；**R16（2026-12-20）**：32 位切片胖指针修复（riscv32 切片/缓冲/字节级可用；仍缺 32 位 String/Vec/HashMap/含胖字段聚合）；**B2-R3（2026-12-20）**：**32 位 `malloc` ABI 对齐 + 32 位堆容器运行期**——32 位 `declare ptr @malloc(i32)`，所有 `@malloc(i64 X)` 经 `@__man_alloc_bytes`（`X>4GiB-1` panic、否则 `trunc` 到 i32；64 位保持 `@malloc(i64)` 不变）；用户 `#[no_mangle] extern "C" fn malloc/free` 自带分配器时省 `declare`（clang `.ll` declare+define 同名 libc 报 invalid redefinition）；Vec 下标读/写 len 偏移固定 **8**（旧 `pointer_bytes`=4 on 32-bit → `v[i]` 误 panic）；`@__man_string_from`/`@__man_alloc_checked` 排到用户函数后（freestanding `_start`=镜像基址；旧发在开头 → 用 `String::from`/`alloc` 即链接失败）；`target32_heap.rs` 2 项（riscv32 QEMU 五档 测试内 C ABI bump 分配器下 String/Vec/HashMap/struct/drop + IR ABI）；测试 1656→1658；分配器为测试内 bump（非 32 位 libc/内核堆；OOM 路径未验）
- [ ] **GL-11h FFI/ABI/host std/PlatformSpec/allocator**：C ABI 稳定、回调/varargs/unwind、TLS/线程、allocator/Region、PlatformSpec、C 库/固件链接（GL-08/GAP-10）
- [ ] **GL-11i Drop/RAII/panic=abort**：Drop trait、泛型 move、pattern binding、panic=abort 清理规则（GL-04a）；**B2-R4（2026-12-20）**：**混合路径（R21 评审首候选）修复**——整根条件消费的运行时「值存在」drop 标志（`<drop-flag:#根:名>`；候选预扫描：已初始化 owned 根、条件/循环内整根 drop 或值使用、全函数无字段/下标/解引用使用）；`if c { drop(s) } else { s = new }` 不再误报 E-DOUBLE-DROP；仅条件 drop 的未走路径由 flag 守卫补析构（修泄漏）；条件整根 move/循环 drop+重赋值/嵌套 if/参数根同规则；flag-aware move_check（flag=true 守卫块入口清根 moved 项）；R19 标志改名 `<init-flag:#根:名>`；`flag_def_false` 顶层清标志后免死守卫；`init_flow.rs` 5→6（2 新混合测试：运行 c=true/false + MIR 守卫证据 + use-after-move 仍拒）；测试 1658→1659；**仅整根语义**：字段级混合路径/字段级运行时 drop 标志、静态 moved 非路径敏感（条件 drop 后使用仍 E-USE-AFTER-MOVE）、`drop(p.s)` 仍 E-DROP-REF 留后续
- [ ] **GL-11j 编译器正确性**：GAP-25 收口（conformance/探针/差分/跨目标/真实目标/独立评审/证据脚本化）；🟡 R35：退出码差分 12 例 + stdout 8 例 + 生成式 6 seeds + 报告；**R39（2026-12-19）差分扩到 `-O0/-O2/-Os` 六路 + `h2_diff_opt_levels=3` + CI 工件步骤（conformance-report → artifact；待 CI 实跑）**；**新批 R3（2026-12-20）差分扩 `-O0/-O1/-O2/-O3/-Os` 十路 + `h2_diff_opt_levels=5`**；仍缺 H2 全量随机常驻、QEMU 目标机五档、R3 新工件核验、独立评审、真机、Linux 宿主原生全量、真实负载基准；🟡 R33：H2 stdout 差分 2→8 例 + 报告 `h2_stdout_diff_cases`；**R11（2026-12-20）**：QEMU 五档 15 次 + H2 随机种子常驻（4 随机 seeds × 十路）+ `MAN_H2_SEED_BASE`（夜间 `fuzz-long.ps1` 默认随机基；修 H2 段脚本损坏）；**R12（2026-12-20）**：数组元素级部分初始化 + 元素级 move/drop（修旧 `arr[0]` move 后整根 Drop 双 free；`assignop` 未初始化守卫；`tests/array_init.rs` 2 项）；**R20（2026-12-20）**：**GAP-13 真实负载基准**——`bench/real/` 6 负载（排序/HashMap/字节解析/文本构建/矩阵乘/分配 churn）Man vs C 同算法同数据同校验和（逐位一致），报告 `docs/l9.5/real-bench-report.json`（中位 C/Man 0.88；0.64–1.05× C；同量级、不宣称全面超越）+ `scripts/real-bench.ps1` + `real_bench.rs` 3 项；**并修 P0**：循环内联 alloca 栈泄漏（`format` 4 万行 ~1MB 栈溢出 `0xC00000FD`）→ 11 处内联 alloca（format/print/kprint/数组/聚合/切片/StrToOwned）提升到函数入口块（IR 证据 + 6 万轮运行）；诊断码仍 102；仍缺 H2 夜间全量/独立评审/Linux 宿主原生全量/parser 等价/更多真实负载与内存峰值；**R21（2026-12-20）**：独立评审（R1–R20；`independent-review-2026-12-20.md`）+ P1 修复（R19 循环覆盖旧值不析构 → 无条件 flag 守卫；drop 次数/顺序断言）+ alloca 4KB 上限 + 基准真中位 0.75/原始样本/来源 + **H2 夜间全量 30 例**（新种子基 2026122001；H1 2000 + smoke 80k；642.3s 全过）+ **EBNF 65/65 规则样本**（77 例；grammar_contract 5/5）+ 计数勘误；测试 1648→1652；仍缺独立评审非审计级/Linux 宿主原生全量/parser 形式等价/混合路径修复/更大真实负载/自动计数脚本；**B2-R1（2026-12-20）**：证据计数自动核对（`scripts/evidence-counts.ps1`：123 bins/tests 1659/ignored 6/cargo-passed 1653/门预期 1655；快照 `docs/l9.5/evidence-counts.json`；`check.ps1` 加 `-CheckOnly` 步骤）+ conformance 报告重生成（`conformance-report.json`：commit 4dd21e9；15 passed/108 正/118 负/target_runs 15/groups 226/226/grammar 5·65 规则·77 样本/miscompile 8）+ release 编译器真实负载基准（`real-bench-report-release.json` 真中位 0.74；编译吞吐 1.13–1.27× 中位 1.17×）+ CI R22 核对；测试仍 1655（无新 Rust 测试）；**B2-R7（2026-12-20/21）**：**GAP-25 第九刀——H3 压测抓到两处 O(n²) 回归并修复**：① `l-mir/src/lower.rs::is_drop_flag_local` 的 `init_flags.contains(&Some(id))` 每局部线性扫描（R19 引入；release_* → O(locals²)）→ 并行位图 `drop_flag_locals` O(1)；② `l-borrow/src/check.rs` 无借用事实仍算 may-def 不动点 + NLL → 事实为空早退 + `need_maydef` 门控；③ `l-mir/src/verify.rs` 稠密活跃性 O(blocks×locals) → 位集 `Vec<u64>` + 块内 `HashSet`。H3 scale1：100k 行函数 **42.51s→2.05s**（20.7×；预算 10s）、10k 函数 2.80→2.08s、新增 many-blocks-4k 0.76s；**H3 预算 scale=1.0 改硬红线**（旧只打印 OVER-BUDGET 让回归漏过）；scale2（20k 函数/200k 行/8k 块）3.7–4.2s 通过；`readall 40k` 14.9s（曾 >600s）仍超线性=边界。真实负载**峰值 RSS** 采集（Start-Process+PeakWorkingSet64；debug/release 报告重采；Man 3.5–12.7MB、C 3.5–16.0MB；口径变化与 R1 不可直接比；中位 0.97/1.007）；`real_bench.rs` 4→5（RSS 契约）；**Linux 宿主全量测试审计**（`scripts/linux-host-audit.ps1` + `linux-host-audit.json`：rs 176/test 117/cfg(windows)=85/cfg(unix)=2/#[test]=1778；CI 全量=Windows oracle、Linux job=fmt+build+CLI/install smoke；本机 WSL/Docker 不可用 → **Linux 全量未执行、不声称绿**）；测试 1662→1663；诊断码 102
- [ ] **GL-11k 稳定/ABI/edition**：GL-10；C ABI/驱动/内核 ABI；edition/弃用/迁移/回滚；不另设冻结门
- **非目标（Gate-L/Man System）**：通用应用语言/Man-App/应用 SDK（Man-App 独立，ED-56）、UI/L10/WebView/Electron、通用宏、C++ ABI、动态加载、形式化/认证（GAP-26 可选）、服务器/AI/GPU/W3/PCK/UX（按原边界）

状态：⬜ **未过**；GL-11 与 GL-01..10 合并为当前 1.0 的 Gate-L 验收，不新增版本/冻结门；当前 P0 仍 GAP-03/07/25，GAP-28..31 为 P1（1.0 必过）。

**Gate-L 结论：未过**（GL-04a/c/d 部分；GL-04b/e/f、GL-05/06/07/08/09/10、**GL-11** 未完成；GL-01 部分红；剩余 P0 GAP-03/07/25 未关闭；GAP-28..31 待做）。以 `status/manifest.json` 为准。

## 2. Gate-E（编辑器环）

> 可判定细则：`Man编辑器开发\设计文档\24-Gate-E验收清单.md`；路线：Gate-L 后 E0 起全 Man，bootstrap 仅 mock/probe/夹具/benchmark。

- [ ] **GE-01 应用+编辑器 UI 库 U0–U2**：契约/骨架/headless harness、核心原语、文本/主题/IME/CJK/damage、host backend（Windows/Linux）、发布包消费；**U2 须含 E0 所需 P0 MU-REQ（编辑器 UI 需求单一来源 `Man应用ui库\docs\editor-ui-requirements.md`）；P1/P2 MU-REQ 随 E1/E3/E5；完整 U5 后置 Gate-E 后（ED-53；见 §0.3）**；**入口需 GL-08**
- [ ] **GE-02 编辑器 E0–E5**：E0 起全 Man；bootstrap 产品代码=失败；E5 `bootstrap/` 为空/无 Rust/TS/WebView 核心；**E5 最小 a11y（ED-53）：U2 的 role/name/键盘可达/焦点可见必须通过；完整 U5 后置 Gate-E 后（不作为 Gate-E 前置）**
- [ ] **GE-03 ET-20 + 信任门**：LSP/DAP/构建/运行/调试闭环；DAP 边界如实（Windows x64 行断点/单帧/寄存器 + 标量局部变量/`evaluate` 部分/`stopOnEntry` prologue 后第一语句；聚合/多帧/CFI 仍未做）；19 章发布门（签名或 D48 waiver、SHA256/SBOM、0 外连）；**COMMON-01 开源门**
- [ ] **GE-04 编辑器 dogfood**：用 R2 编辑器开发 R3 第一个内核模块；记录缺口
- 状态：未开始；Gate-L 未过，不写代码；**Gate-E 前也不写驱动库/嵌入式 UI/Pure/ISO B0 实现**（见 §0.3）。

## 3. Gate-S（Pure 环）

> 可判定细则：`Pure系统开发\设计文档\04-Gate-S验收与三环出口.md`；定位：`07-最小内核要塞、个人可用路线与退出策略.md`。

### 3.1 Gate-S 内核要塞（只做 GS-M1..M4）

> **B0 启动必需驱动（顺序）**：`Man-driver-iso` 的 B0（early console/timer/APIC/IOAPIC）与 Pure 引导链同属 **Pure S0/M1 交付**，在 Gate-S 入口 E1–E7 之后、**GS-M3 宿主/DriverOps 之前**完成；**不是 Gate-S 入口前置**（避免循环）；**Gate-E 前不写 Pure/ISO B0 实现**；证据为 QEMU（console/timer/IRQ）；**common P0 全量不是 B0/Gate-S 前提**（core/mock + BSP/镜像必要）。见 `iso驱动库\docs\boot-required-drivers-spec.md`、`pure-driver-host-boundary.md`。

- [ ] **入口**：Gate-L + Gate-E 已过；GL-04c/GL-04d、GAP-03/07/17/20/22 关闭或 waiver（GAP-18 已关闭）；R2 可构建/调试；**B2-R3（2026-12-20）**：**32 位 `malloc` ABI 对齐 + 32 位堆容器运行期**——32 位 `declare ptr @malloc(i32)`，所有 `@malloc(i64 X)` 经 `@__man_alloc_bytes`（`X>4GiB-1` panic、否则 `trunc` 到 i32；64 位保持 `@malloc(i64)` 不变）；用户 `#[no_mangle] extern "C" fn malloc/free` 自带分配器时省 `declare`（clang `.ll` declare+define 同名 libc 报 invalid redefinition）；Vec 下标读/写 len 偏移固定 **8**（旧 `pointer_bytes`=4 on 32-bit → `v[i]` 误 panic）；`@__man_string_from`/`@__man_alloc_checked` 排到用户函数后（freestanding `_start`=镜像基址；旧发在开头 → 用 `String::from`/`alloc` 即链接失败）；`target32_heap.rs` 2 项（riscv32 QEMU 五档 测试内 C ABI bump 分配器下 String/Vec/HashMap/struct/drop + IR ABI）；测试 1656→1658；分配器为测试内 bump（非 32 位 libc/内核堆；OOM 路径未验）
- [ ] **GS-M1**：QEMU x86_64 引导 + UART + 定时器 + 中断/IDT + panic 帧
- [ ] **GS-M2**：用户态 + 独立页表/CR3 + syscall copy/validate + W^X/NX/guard；**L0/L1 冻结（内核代码/rodata 只读、无模块/热补丁/调试写/自修改）；RO-MAP 只读；VT/串口/保留内存/CPU/受保护救援启动基元；进程统计/受保护组件/可信热键基元**
- [ ] **GS-M3**：对象/能力（派生树/epoch/撤销）+ IPC 两任务 + 用户态驱动（MMIO/IRQ 能力）+ 驱动崩溃重启；**RO-MAP 能力过滤/只读；应用不可杀/注入 CLI/救援/受保护组件基元；进程结束/挂起/优先级/服务操作机制**
- [ ] **GS-M4**：R2 编辑器打开工程 → 构建 → QEMU 启动 → 行断点/寄存器 → 串口/panic 帧闭环
- [ ] **L0/L1 冻结 + RO-MAP（2026-12-17 硬规则；15 章；不可 waiver）**：任何人/任何权限不能修改 L0/L1；唯一变更签名整镜像 A/B；只读映射表；**Gate-S 增补 GS-M2-08..10 / GS-M3-11**
- [ ] **COMMON-01 开源门**：MIT/LICENSE、可复现、无账号/遥测/商店锁定
- 状态：未开始；**Gate-S 不含 FS/网络/VM/安装器/普通 CLI/完整救援 CLI**；只含控制台/保留资源/救援启动等内核机制（14 章）。
- **2026-12-19 战略转向（ED-54/ED-55）**：Gate-S 通过后不再先走 P-O；进入**全栈 BUILD→INTEGRATE→STABILIZE（全部开发完/初具雏形/稳定）→ BOMB-01 全栈炸弹 → 野蛮生长/P1–P5**（P-O 办公套件并入炸弹；**不早投/不带病/不公开 beta**）；Gate-E 前置与 D72 开工顺序不变（压缩 Gate）；详见 `全栈炸弹首发与野蛮生长.md`、`Pure系统开发\设计文档\18-办公优先产品路线.md`（已降为办公组件）。

### 3.2 BOMB-01 全栈炸弹首发 + P1–P5（Gate-S 之后；**不再 P-O 优先/不再 P-O→P1–P5 发射前串行**）

- [ ] **BOMB-01（全栈炸弹，唯一市场发射门；ED-55/ED-56）**：**用户再次确认：全栈产品线全部到位且稳定，不做产品线裁剪、一个不能少；W2/P5/完整 U5/长尾仍放发射后**；**全栈产品线全部开发完、初具雏形且稳定后**一次投放（**Man System + Man-App**；语言/编辑器五模式/三UI/四驱动/Pure OS+系统UI/桌面/安装器+办公/关键应用+SDK/应用模型+Windows 兼容核心 W0/W1+嵌入式/文档）；**发射阻断 P0=0/核心回归/长稳/安装升级回滚/真实办公 dogfood**；开源 MIT/不锁定；安全红线；**不带病/不早投/不公开 beta**；验收/范围见 `BOMB-01全栈首发清单.md`、`全栈炸弹首发与野蛮生长.md`。
- [ ] **办公/关键应用（炸弹套件，非优先门）**：M0 个人/家庭办公 + 小微企业；桌面/中文输入/文件/打印扫描/USB/U 盾/多屏；W0/W1 Windows 办公兼容（Office/WPS/微信/QQ/钉钉/飞书/会议等，BYOL）；更新/回滚/救援/备份；**W2/GPU/游戏与原生 Vulkan/3D 后置**；验收参考 `Pure系统开发\设计文档\18-办公优先产品路线.md` + `19-办公预览验收矩阵.md`（已降为组件）。
- [ ] **P1（W0）**：Windows VM（UEFI/ACPI/VirtIO/CPU 虚拟化）安装/启动/常用应用；**最小救援 CLI（Owner 恢复认证 + 诊断/重启/关机/RO-MAP；14 章）**；**TUI Task Manager（进程/结束自有进程/服务/RO-MAP；17 章）**
- [ ] **P2（W1）**：无缝窗口/输入/剪贴板/任务栏；**W 桥接/guest 身份隔离/包标记（11 章 §3A）**
- [ ] **P3（W2）**：GPU 直通（IOMMU/ACS/GPU reset）+ 低延迟显示
- [ ] **P4**：日常服务（FS/网络/音频/显示/输入/安装/更新/A-B/恢复）；**普通 CLI（登录/权限/UAC-like/多 VT/串口）+ 完整救援 CLI（14 章）**；**procman + Task Manager GUI/TUI（17 章）**；**AppReg 应用登记表（16 章）**；**FS/存储（13 章）**；**用户凭据/权限执行/UX0/UX1（12 章 §9A）**；**W 桥接/包标记（11 章）**
- [ ] **P5（W3，可选）**：用户态 Win32 子集（轻量应用；不跑内核驱动；经 Pure session/能力；不冒充原生）
- [ ] **发射后/并行增长**：P1–P5 余项、完整办公、完整 Windows 兼容、更多硬件/嵌入式、性能/稳定/无障碍完善；**野蛮生长**（开放贡献/第三方/快速迭代）；不再设发射前串行门。
- 支持列表/已知限制必须随 P 门发布；不承诺所有 Windows 软件/游戏/反作弊/外设；**W 平面不进 TCB、原生应用不依赖它**；**L0/L1 冻结不可 waiver**。

> **原生应用/`.gm`（ED-59；`.gm`/Loader/AppReg/签名/能力、Man-App/C ABI/WASM/RZ 打包、Office/关键应用 `.gm` 样例 = BOMB 应用平台必须）**：`.gm` = Pure 原生可执行文件（应用/游戏；非 PE/非启动镜像）；软件厂商 Man-App/C ABI/WASM/RZ；游戏厂商 Native Game SDK/Protected Session；W0/W1 仅旧 `.exe`/办公/非竞技；Windows 内核 AC 不支持；原生游戏/W2/GPU/反作弊 P3/发射后；详见 Pure 21 章、编辑器 ED-59。
>
> **受保护会话/厂商反作弊（ED-58，P3/W2/游戏轨道；不改变 BOMB-01 must）**：不做内核反作弊/厂商内核驱动；厂商适配 Pure（Pure Guard SDK/用户态 Guard/服务器权威）；TPM 度量/远程证明+受保护显示/输入+IOMMU+签名模块；排位需 Pure 原生受保护会话，W0/W1 仅办公/非竞技；W2/GPU/游戏按 P3/发射后；详见 Pure 20 章、编辑器 ED-58。

### 3.3 A 轨道：本地 AI 小模型与事件代理（可选；非 P 门底线）

> 用户 2026-12-15 想法：Pure 集成**本地小模型**，在特定路径的新图片/文档变动时识别/分类/打标；**路径限定、事件驱动、低资源、默认关、不联网、不进 TCB**。详规：`Pure系统开发\设计文档\08-本地AI小模型与事件代理.md`。
>
> **双层模型 + 模型槽**：A1a 默认小任务模型（CPU）；A1b 4B/8B 可选增强（**默认关、按 S/M/L 硬件档，不承诺所有设备低占用**）；A1c 模型槽（用户导入/选择/校验/回滚）；**开源=可审计≠绝对安全**；4B/8B 峰值资源单列。

- [ ] **A0 开关/卷/路径/模型槽管理**：默认关；授权路径；条件/配额；模型槽导入/校验/激活/回滚；关闭时无 watcher/无模型
- [ ] **A1a 默认小任务模型（CPU）**：图片/文档分类；低置信人工；无网络；**4B/8B 不默认**
- [ ] **A1b 4B/8B 增强（可选）**：低置信度/语义兜底/整理建议；按硬件档；文本/视觉分开；空载卸载
- [ ] **A1c 模型槽契约**：manifest/算子白名单/资源档/许可/hash/版本；未签名警告；禁止模型代码/插件；回退/回滚
- [ ] **A2 事件与低资源**：FS 事件/去抖/队列/空闲卸载/暂停/条件（电量/全屏/热）；**空闲/事件/峰值/长期平均四口径**
- [ ] **A3 GPU（可选）**：guest/直通或后续 FFI；不承诺原生 CUDA；不阻塞 A0–A2
- [ ] **A4 整理/撤销（可选，默认关）**：建议→确认→move/rename→撤销；**不删除**
- **安全/资源口径**：不宣称“绝对安全/100% 准确”；安全关键用途不以 AI 结果为唯一决策；4B/8B 峰值/首次加载单独报告；发布说明披露残余风险。
- **边界**：A 轨道可选、默认关；**不是 Gate-S/P1–P5 的必需项，不阻塞个人可用底线**；A0–A2 可在 P4 后按产品优先级做，A3 依赖 P3/GPU 或后续 FFI；AI 全用户态、不进 TCB；不改语言核心。

### 3.4 N 轨道：原生应用策略（可选；P4 后产品/1.x 生态；不进 P 底线）

> 详规：`Pure系统开发\设计文档\09-原生应用策略.md`。目标：**原生应用直接跑 Pure、不依赖 VM**；**官方应用语言 = Man-App（ED-56）；第三方仍可 C ABI/WASM/RZ/VM（不强制第三方用 Man）；Man System 是系统语言**；VM/Windows 兼容是可选旁路。**不是 Gate-S/P1–P4 必需项，不阻塞 P1–P5**；**VM 未安装/已移除时 N 门必须能通过**。

- [ ] **N0 SDK/打包**：App ABI/manifest/能力/签名包/模板/hello world（Man/C ABI/WASM/RZ）；至少一条非 Man 路径；不装 VM
- [ ] **N1 第一方应用**：编辑器 + 文件/终端/设置/图片/笔记/包管理；每日用；VM 卸载后核心流程可用
- [ ] **N2 外部开发者**：公开 SDK/文档/示例/C ABI/WASM/RZ 绑定；3+ 第三方原生应用（可不使用 Man）；无账号/抽成/遥测
- [ ] **N3 日常原生**：原生应用覆盖日常主流程；VM 可选；性能/沙箱/更新/回滚
- [ ] **N4 原生平台稳定**：SDK 版本化/弃用/迁移；多语言 SDK；应用库/社区；第三方可长期维护
- **边界**：原生应用 = Pure ABI/Host API/应用 UI（`Man-ui-application`）/能力沙箱、**不依赖 VM**；**Man 不强制应用**；不做 WebView/Electron 主模型；不让原生依赖 Windows/VM；不把应用框架/注册表/COM 塞核心（D83）；不承诺原生浏览器/Office/AAA 游戏；第一方保底 + VM 可选兜底；失败可回退。

### 3.5 MR 轨道：多语言运行时区（可选；P4 后/1.x 生态；不进 P 底线）

> 详规：`Pure系统开发\设计文档\10-多语言运行时区.md`；决策：19 D85。**Man 语言核心不内置其他语言**；运行时区 = 用户态 Host API + Provider 契约 + hosted/embedded/WASM/VM-backed；**VM 提供者显式 `vm-backed`**；**不是 Gate-S/P1–P4 必需项，不阻塞 P1–P5**；运行时区不进 TCB、无全局 PATH/注册表/COM、可删除。

- [ ] **MR0 Host API/契约**：Host API v0、Provider 契约、manifest、runtimemgr 骨架、WASM provider；**不装 VM**
- [ ] **MR1 Hosted 运行时**：Lua/QuickJS 或选定运行时 installed/updated/rollback；应用 manifest/能力；无全局 PATH/注册表
- [ ] **MR2 VM 提供者**：Linux/Windows VM 提供者；显示/输入/GPU 直通；显式 `vm-backed`；不冒充原生
- [ ] **MR3 Embedded/游戏**：原生引擎/游戏嵌 Lua/WASM/C# 脚本；C ABI/共享内存；性能预算；反作弊/DRM 不承诺
- [ ] **MR4 生态**：3+ provider、外部开发者、SDK/文档/示例、安全/更新；不承诺全语言/现有应用
- **边界**：Man 语言核心不加其他语言语义/关键字；不做万能语言 ABI；不把 POSIX/Win32/COM/注册表/WDM 放进语言/内核；不承诺现有 Linux/Windows 应用/游戏/反作弊/DRM 原生；MR0–MR1/MR3 不依赖 VM；MR2 才需要 VM；不做“大 RZ/全语言移植”以免变成新 Windows。

### 3.6 CC 轨道：第三方兼容与移植（可选；P4 后/1.x 生态；不进 P 底线）

> 详规：`Pure系统开发\设计文档\11-第三方兼容与移植策略.md`；决策：19 D86。**官方应用语言 = Man-App（ED-56）；第三方仍可 C ABI/WASM/RZ/VM；不强制第三方用 Man**；不复制注册表/COM/PATH；兼容等级 **Pure VM / Pure WASM / Pure Runtime / Pure Native**；**VM 不冒充原生**；PCK=SDK/映射/示例/测试/标签/VM 集成；**不是 Gate-S/P1–P4 必需项，不阻塞 P1–P5**。

- [ ] **CC0 PCK 基线**：Host API/C ABI 绑定、manifest/包/能力规范、移植映射表、VM 集成包、测试/标签规范；至少 1 个示例移植
- [ ] **CC1 可移植等级**：WASM + RZ Runtime 可用；3+ 第三方应用/插件；无 VM/WASM/Runtime；无需 Man
- [ ] **CC2 原生等级**：C ABI/Man/AOT 原生；3+ Pure Native 应用（非 Man ≥1）；VM 未安装可运行；性能/安全/更新测试
- [ ] **CC3 生态**：外部开发者/厂商、PCK 维护、多语言/多等级、标签/已知限制；无抽成/账号/遥测；不承诺全量
- **边界**：不强制 Man；不复制注册表/COM/PATH/全局对象表；不把 Win32/POSIX/驱动/反作弊/DRM 迁入原生基线；VM 不冒充原生；允许闭源；无商店抽成/强制账号/遥测；不承诺所有应用/游戏/UI 工具包/外设；兼容层/移植库/VM/RZ 全在用户态独立区、不进 TCB；不把 CC 当系统可用前提。

### 3.7 UX 轨道：用户/会话/权限/Windows-like 桌面（UX0/UX1 纳入 P4；UX2/UX3 后置；完全本地、无云）

> 详规：`Pure系统开发\设计文档\12-用户、会话、权限与桌面.md`；决策：19 D87。**完全本地、无云账号/云同步/在线身份/遥测**；安装时创建 **Owner（最高权限；唯一）**；Administrator/Standard/Guest/Custom/Service；**创建用户可指定权限**；本地登录/锁屏/切换/注销；UAC-like 提权；**桌面默认 Windows-like、高度可定制**；不进内核/TCB；**不阻塞 Gate-L/Gate-S**；**不是 Win32/注册表/COM 兼容**；**VM 未安装时 UX0/UX1 必须可运行**。

- [ ] **UX0 本地用户/权限基础**：安装创建 Owner；分级+可指定权限；本地凭据/登录/锁屏/切换/注销；应用能力授权；UAC-like；本地审计/恢复；无云/无网络依赖
- [ ] **UX1 Windows-like 桌面基线**：桌面/任务栏/开始/托盘/搜索/文件管理器/设置/任务管理器；窗口/Snap/Alt+Tab/虚拟桌面；用户文件夹；账户/UAC-like UI；每用户桌面/设置
- [ ] **UX2 高度定制（P4 后/1.x）**：主题/图标/光标/字体/声音/布局/小组件/预设/导入导出/安全模式/回滚；每用户隔离；性能/沙箱测试
- [ ] **UX3 第三方桌面扩展/替代 shell（1.x 可选）**：沙箱小组件/面板/搜索提供者/第三方式 shell；能力/审计/安全模式；不进 TCB；不承诺所有扩展
- **边界**：Owner 最高且不能被 Admin 修改/删除/授出；Admin 不能授出超过自身权限；Standard 不能静默提权；应用不能继承管理员凭据；账号/权限/桌面不进内核/合成器 TCB；无注册表/COM/SID/NT ACL/UAC 注册表；**无云/无强制账号/无遥测/无厂商远程后门**；高风险操作仍需确认/审计/本地恢复；UX2/UX3 不进 P4 底线。


## 4. 当前结论

```text
Gate-L = NOT PASSED（GL-04a/c/d 部分；GL-04b/e/f、GL-05/06/07/08/09/10、GL-11 未完成；GL-01 部分红；P0 GAP-03/07/25 未关闭；GAP-28..31 待做）
Gate-E = BLOCKED BY Gate-L
Gate-S = BLOCKED BY Gate-E
BOMB-01 = 全栈产品线全部开发完、初具雏形且稳定后的唯一市场发射门（全栈炸弹；P-O 并入套件；不带病/不早投；ED-55）
P 门   = BOMB-01 前后/发射后的 P1–P5 余项与增长（Windows 兼容是产品目标，不是 Gate-S 验收）
战略   = ED-54：全栈自持+开源开放 → BOMB-01 → 野蛮生长；保留开工前置/Gate 压缩；撤销办公优先/先自用/完备证据前置
A 轨道 = 本地 AI 小模型/事件代理（可选、默认关；A1a 默认小任务 + A1b 4B/8B 可选增强 + A1c 模型槽；非 Gate-S/P1–P5 底线；A0–A4 见 Pure 08）
N 轨道 = 原生应用策略（N0–N4；P4 后产品/1.x 生态；原生应用不依赖 VM；**语言中立；Man 不强制应用**；VM 可选旁路；非 Gate-S/P1–P4 底线；见 Pure 09、D84/D86）
MR 轨道 = 多语言运行时区（MR0–MR4；P4 后/1.x 可选；Host API+Provider；hosted/embedded/WASM/VM-backed；Man 语言核心不内置其他语言；VM 提供者显式标注；非 Gate-S/P1–P4 底线；见 Pure 10、D85）
CC 轨道 = 第三方兼容与移植（CC0–CC3；P4 后/1.x 可选；Pure VM/WASM/Runtime/Native 等级；PCK；不强制 Man；不复制注册表/COM/PATH；VM 不冒充原生；非 Gate-S/P1–P4 底线；见 Pure 11、D86）
UX 轨道 = 用户/会话/权限/Windows-like 桌面（完全本地、无云；Owner 安装创建/最高权限；分级+可指定权限；UAC-like；UX0/UX1 纳入 P4 基线；UX2/UX3 P4 后/1.x 可选；非 Gate-S；不进 TCB；见 Pure 12、D87）
```

> **AI 铺路/加速器基础设施（2026-12-15 用户决定）**：当前不做；不纳入三环/1.0/语言设计；原 AI 铺路方向与调研设计已移除。未来若需要，**单独立项、独立仓库，在完整 Man 上改**，不进本语言仓库/1.0。

下一步（按依赖顺序，不写工期）：

1. 语言环：**GL-04c（23 章并发）→ GL-04d（Cap 撤销/UserPtr）→ GL-04a/b/e/f → GL-08（24 章 host std）**；
2. **GL-11 系统级语言补齐（当前 1.0，D88）**：GL-11a 编译期/静态/位域/const 泛型（GAP-28）→ GL-11b NLL（GAP-29）→ GL-11c 系统服务 std/async（GAP-30）→ GL-11d 真机/性能/独立验证（GAP-31）→ GL-11e 调试/测试/工具链；同时收口 GL-04a..f / GL-08/09/10 / GAP-03/07/25；
3. GL-05 参考手册 + GL-06 dogfood + GL-07 契约生成 + GL-01 安装/CI/Linux；
4. Gate-E（U0–U2 + E0–E5）；
5. Gate-S（GS-M1..M4）；
6. 全栈 BUILD→INTEGRATE→STABILIZE（全部产品线/初具雏形/稳定）→ **BOMB-01 全栈炸弹** → 野蛮生长/P1–P5 余项（P1–P4 核心/办公/W0–W1 纳入；P-O 并入套件；不早投/不带病）；
7. N 轨道（原生应用 N0–N4；P4 后产品/1.x 生态；原生应用不依赖 VM；见 Pure 09、D84）；
8. MR 轨道（多语言运行时区 MR0–MR4；P4 后/1.x 可选；Man 语言核心不内置其他语言；见 Pure 10、D85）；
9. CC 轨道（第三方兼容与移植 CC0–CC3；P4 后/1.x 可选；PCK/兼容等级；不强制 Man；见 Pure 11、D86）；
10. UX 轨道（用户/权限/Windows-like 桌面；UX0/UX1 纳入 P4 基线；UX2/UX3 P4 后/1.x 可选；完全本地无云；见 Pure 12、D87）。

> 每环缺能力回上一环补；不得用 Rust/C/脚本绕过；不得把 demo 当 Gate 通过；不设工期，只认证据。
