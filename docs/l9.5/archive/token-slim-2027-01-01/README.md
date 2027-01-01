# Archive — README.md（D508 瘦身前原文）

> 来源：`设计文档/README.md`（D508 token 瘦身；完整原文移入 archive，未删改）。
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/设计文档/README.md`。
> 说明：2027-01-01 之前的 README 全文（42KB，含 D497–D505 长状态/历史版本表），正文已重写为 ≤12KB 入口；当前口径见 19 D505/D507/D508。

---

> **2027-01-01 D497–D505 当前（D495–D505；语言设计文档审阅修复 + A5/A6/D500/D501/D503/D505 落文）**：**只做文档/契约/计划；Gate-L NOT_PASSED；Gate-E BLOCKED_BY_GATE_L；Gate-S（Pure，最后阶段、当前搁置）未开始；1.0 未完成；不发布；P0 不 waiver；L2**。**D503/D505 路线**：**语言（Gate-L）→ 编辑器（Gate-E）→ 四驱动库 → Man 嵌入式通用内核（Man Embedded Kernel；K0–K3；计划仓库 `Man-embedded-kernel`）→ Pure（最后阶段，Gate-S；当前搁置、非当前主环）**；**Man-App 当前搁置（范围保留、不删除；许可 MITNC-1.0）**；**BOMB-01 在 Pure 完成后**；不新增 Gate。**D497 范围**：语言设计清单全量（不删/不降/不后置；1.0 = Gate-L + 全部语言设计清单项，D103/D171）；编辑器每路径页面独立重写（非统一界面；仅真可复用组件复用；不该出现功能必须不存在）；**函数定位条每编辑器页面必备**；首期 EMB/DRV/LIB+项目中心，ISO/APP 设计保留、首期不展示入口（D326/D500）；Gate-L 未过不写编辑器/UI/驱动/嵌入式内核/Pure 实现（D72）。**D500/A5/A6（保留）**：**Gate-E 两级验收** = 编辑器核心 + 项目中心 + EMB/DRV/LIB 页面级交付（页面独立、定位条、功能隔离、基础编辑/导航/诊断；DM-EMB/DM-DRV 完整运行/调试/打包在依赖就绪后验收，不阻塞 Gate-E）；**D95 可选 post-Gate-E**；**GE-04 改库项目 dogfood，R3 内核/QEMU/panic/串口随 ISO 恢复验收**；**GAP-21/22 为 Gate-E 入口硬条件（语言阶段关闭、无通用 waiver）**；**GAP-11 仅 E0–E1 限时 waiver（全量同步达性能门）、E2 前必须关闭**；**D94 不阻塞 Gate-L/Gate-E，Gate-E 后与四驱动库/嵌入式通用内核并行（Pure 最后且搁置），BOMB-01 前完成**；均不改变 Gate-L 清单/定义。**D505 许可终稿**：**除 Pure 外全部 MITNC-1.0（MIT+NO CLAUDE）**，**允许商用+公开源码**，排除 **Anthropic/Claude** 及关联方与 AI；**source-available，非 OSI/FSF 开源，对外不称 OSI 开源**；**Pure** 最后恢复时**源码公开但禁止商用**（计划 **PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款**；具体文本恢复前定稿；当前 Pure 搁置不改 LICENSE；非 OSI）；**Man-App 许可 = MITNC-1.0**（仍暂搁置，不再“随恢复再定”）。**D505 内核定稿**：Man 嵌入式通用内核（Man Embedded Kernel，名称暂定；计划仓库 `Man-embedded-kernel`、本地 `Man嵌入式内核`，K0 时才建仓，不早于四驱动库完成）；在四驱动库后、Pure 前；K0–K3 正式里程碑（非 Gate、不新增 Gate）；K1 = QEMU riscv32 virt + STM32F407G-DISC1（Cortex-M4F，thumbv7em，板载 ST-LINK）；K2 = ESP32-C6-DevKitC-1（RISC-V RV32IMAC）+ I2C/SPI 等外设扩展；独立小内核、非 Pure 克隆，复用 `Man-driver-common/embedded`/PlatformSpec/C ABI/可选嵌入式 UI；K1 后公开源码/示例/移植指南（MITNC-1.0），二进制/alpha/正式 Release 仍不发布；不写实现；**D501“OSI MIT/许可待定”已由 D503/D505 覆盖**。**当前门况/计数/CI 只认 `status/manifest.json` + `HANDOFF.md`**；**GL-05/06 未关、GL-07 CLOSED F1（整体 1/3）**。旧 D176/IR-43/IR-44/C+4 等历史状态见 §8 与 19（IR-43/IR-44 已关）。

# Man 语言设计文档（01–25）

> **本目录是什么**：Man 语言的设计规范正文（01–19、23 并发/内存模型、24 平台契约/host std、25 NPU/GPU/加速器补充设计）、规范缺口台账（22）、工程台账（20/21）与索引（本文件）。**不是宣传材料，不是语言参考手册，不是发布说明。**
> **2026-12-19 UI 库拆分（用户决定；优先于本目录旧 UI 表述）**：`Man-ui-application`（本地 `Man应用ui库`）= **应用开发 UI 库**（编辑器/应用用）；`Man-ui-pure-system`（本地 `pure系统ui库`）= **系统 UI 库**（Pure 系统 UI/桌面壳/合成器/U3/U4）；`Man-ui-embedded`（本地 `embedded系统ui库`，2026-12-19 建）= **嵌入式 UI 库**（嵌入式显示/HMI）。三库分仓、不互相复制源码；旧文 `man-ui` 按使用方归属；旧“Pure/编辑器共用同一 core”等表述作废，是否共享底层 core 待系统 UI 仓库另定。**2027-01-01（D495/D497/D500/D503）**：四驱动库 core/common/iso/embedded **post-Gate-E**（先于嵌入式通用内核 K0–K3；BSP 不进驱动库）；**Pure 最后阶段、当前搁置**；**Man-App 当前暂搁置（范围保留；许可 MITNC-1.0）**；编辑器首期 EMB/DRV/LIB+项目中心、ISO/APP 设计保留、首期不展示入口（D326/D500）；Gate-E 两级验收/GE-04 改库 dogfood 详见 17 §3.4.3/§3.4.4、02 §7.1、25 章。
> **当前状态（唯一来源）**：`C:\Users\20823\Desktop\Man语言开发\status\manifest.json` + `HANDOFF.md`。本文校准日 **2027-01-01**（D497–D505 语言设计文档审阅修复；A5/A6/D500/D501/D503/D505 落文；范围/决策按 D497/D500/D503/D505/D495–D496/D326/D103/D171）；**尚无任何已发布版本**；当前开发主线就是**未来的 1.0 本体**；Gate-L **未通过**（Gate-E BLOCKED_BY_GATE_L；Gate-S **未开始**——Pure 最后阶段、当前搁置、非当前主环），语言仍处开发阶段。
> **发布冻结（D124/D125；用户 2026-12-23）**：**Man 语言彻底弄完（1.0 全部设计清单+全部门+全部测试/验收+用户明确同意）之前不上传任何 Release 包**（不建/不更新 GitHub Release/dev-latest/pre-release/Assets）；内部测试包仅本地；其他 GitHub 正常；发布由用户。
>
> **对外状态（2027-01-01 复核，必须明确）**：语言**尚未对外公布、尚无公开版本、尚无公开用户**。当前**没有任何已发布版本**；正在开发的当前进度就是**未来的 1.0 本体**。本目录里的 **“1.0” 是未来目标版本 / 内部验收名**（**Gate-L = 语言阶段出口；1.0 语言本体 = Gate-L 全部内容；1.0 完整交付 = Gate-L + 全部设计清单项，D103/D171/D497**），**不是已存在或已发布的版本**；对外材料不得写“1.0 已发布/可用/已采用”。真正对外发布是 Gate-L 之后、由用户单独决定的事；**不是另起炉灶再写一个 1.0**。
> **1.0 范围（D82/D88；D103/D171/D326/D497/D500/D503/D505 校准，D108/D109/D112 修正）**：**当前开发即 1.0；不另设“冻结 1.0/1.0 后版本”**。**1.0 语言本体 = Gate-L 全部内容**（1.0 验收门 + L8/L9/L9.5 全量 + GL-01 + GL-04a..f + GL-05/06/07 + GL-08/09/10 + GL-11(a–k) + COMMON-01；唯一清单见 17 §3.7.2；**不是可选/非目标**）。**Man System（系统版）只走系统级语言方向**（内核/驱动/裸机 + OS 用户态系统服务）；**应用侧 = Man-App（应用版，专用于 Pure 系统应用；ED-56/D89；独立版本，不并入 Gate-L）**。**D88**：NLL、`Box`/`HashMap`/完整 std 系统子集、async/事件循环库、编译期/静态/位域/const 泛型、真机/性能/独立验证、调试/测试/工具链等直接进当前 1.0（GL-11(a–k)；GAP-28..31）。**D103/D108/D109/D112/D171/D326/D495–D497/D500/D503/D505（最高优先）**：1.0 完整交付 = Gate-L 语言核心 + 其余全部设计清单项（含编辑器、UI 三库、四驱动库、嵌入式、宏/L10、应用/UI 等）；**服务器线已删除（D108）→ 服务器除外、其余无排除项**；**Xtensa Tier3 不入 1.0 must（D109）**；**D112 默认应用（Firefox 隔离 Linux VM/PCK 非原生、图片查看/编辑、视频）与目录/构建白名单入 1.0**；**自研浏览器/原生 Firefox/DRM/专业剪辑/高级修图等属后续新项，不属既有清单排除**；**D71 不承诺 ≠ 1.0 不交付**；**顺序（D503/D505）= 语言（Gate-L）→ 编辑器（Gate-E）→ 四驱动库 → Man 嵌入式通用内核（Man Embedded Kernel；K0–K3；计划仓库 `Man-embedded-kernel`、本地 `Man嵌入式内核`，K0 时才建仓）→ Pure（最后阶段、Gate-S、当前搁置；非当前主环）；Man-App 当前搁置（范围保留、不删除；许可 MITNC-1.0）；BOMB-01 在 Pure 后；不新增 Gate；编辑器首期 EMB/DRV/LIB+项目中心、ISO/APP 设计保留/首期不展示入口（D326/D500）；Gate-E 两级验收、GE-04 改库 dogfood 见 17 §3.4.3（D500）；GAP-21/22 为 Gate-E 入口硬条件、GAP-11 仅 E0–E1 限时 waiver（A5）；D94 不阻塞 Gate-L/Gate-E、Gate-E 后与四驱动库/嵌入式通用内核并行（A6；D503/D505）**；**D500/D501/D503/D505 不改语言设计清单/Gate-L 定义；D503/D505 内核作为 1.0/BOMB 嵌入式主产品线；Pure/Man-App 范围保留（搁置≠删除）**；**许可（D505）：除 Pure 外全部 MITNC-1.0（可商用+公开源码；反 Anthropic/Claude；source-available 非 OSI）；Man-App 许可 MITNC-1.0（仍暂搁置）；Pure 最后恢复时源码公开但禁商用（计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款；具体文本恢复前定稿；当前搁置不改 LICENSE；非 OSI）**；全文范围/决策以 `19` 最新 D（D108–D112、D326、D495–D505 等）为准，本页只做索引。
> **本次大改（2026-12-14）**：删除自评与"完成度终审"、清除手写当前数字（改为引用状态源）、按实现真值修正矛盾（D70/关键字/属性/诊断码/优先级/`;`/括号换行/嵌套泛型/repr/CLI/target）、新增 **22 章《规范缺口与冻结条件》**，并按用户要求新增 **23 章（并发/内存模型/ISR）** 与 **24 章（平台契约/host std）**。设计正文 01–19 的语义未改。

> **四条要求（用户 2026-12-14 澄清，见 01 章 §4.3 / 19 章 D73–D75）**：
> **极致性能** = 可预测性能（零隐藏成本、与 C/Rust 同量级、热路径经审计可追平/超过 C；不承诺全面超越 C）；
> **安全** = 默认安全、用户放心写（越界/整数溢出/未初始化/UAF/数据竞争 = 报错或有定义失败，无静默错值）；
> **简洁** = 语法短、概念少（27 关键字、冻结参考 ≤100 页、概念 ≤12；**不是功能少**）；
> **易用** = 表层语法人体工程学（`@` 插值、表达式导向、模式糖、`fmt` 稳定）+ 编译器代管内存（RAII，不用手动 `malloc`/`free`），**不是傻瓜化/一行流/隐藏魔法**。
> **主目标：安全 + 性能；简洁/易用是约束。** 对应缺口：GAP-06/17/19/20。
>
> **开放与护城河（用户 2026-12-14 澄清；D92/D503/D505 校准；2027-01-01 复核）**：**D505 许可终稿**：**除 Pure 外全部**（语言/编辑器/三 UI 仓/四驱动库/**Man 嵌入式通用内核**/**Man-App**/工具/文档/示例等）继续 **MITNC-1.0（MIT + NO CLAUDE；除 Anthropic/Claude 及其关联方与 AI 外 MIT 风格；允许使用/复制/修改/合并/发布/分发/再许可/销售；可商用+公开源码）**；**source-available，不是 OSI 开源许可证、也不是 FSF 自由软件**；对外不称 OSI 开源。**Pure** 最后阶段恢复时采用**源码公开但禁止商用**的单独许可（计划 **PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款**；具体文本 Pure 恢复前定稿并替换 LICENSE；**当前 Pure 搁置、不改其 LICENSE**；仍非 OSI 开源）；**Man-App** 当前暂搁置、**许可 = MITNC-1.0**（不再“随恢复再定”；待 Pure 恢复时/后按其定位恢复，与 Pure 结合使用时遵守 Pure 非商用条款）。**10 仓 LICENSE 已一致（D92；发布前最终确认）**；**不圈钱、不做封闭生态/许可锁定/账号遥测锁定**。护城河 = **Man 语言设计深度（能力安全/可预测性能/简洁/易用）+ 全栈垂直整合 + 开源可自持/可验证**；不是私有扩展或收费墙。**2026-12-19 ED-54 校准**：全栈自持+开源开放 → **BOMB-01 全栈炸弹** → 野蛮生长；**不再“先自用再市场”**、不再办公优先/P-O 优先门；不圈钱/不锁定保留；Windows 兼容走 VM/桥接；不以"替代 Windows/macOS"为定位，也不指望应用厂商反向适配；详见 `规划清单\全栈炸弹首发与野蛮生长.md`、22 章 ED-54。

---

## 1. 文档分层（先读这一节）

| 层 | 文件 | 性质 | 是否规范 |
|---|---|---|---|
| **规范正文** | 01–19 章 + **23 章（并发/内存模型/ISR）** + **24 章（平台契约/host std）** + **25 章（NPU/GPU/加速器补充设计）** | 语言定义、类型/语义/语法、MIR、安全模型、代码生成、工具链、测试门、路线图、诊断码附录、决策/风险台账；并发/平台契约/加速器设计 | ✅ 是（冲突时以本节权威顺序判定） |
| **规范治理** | 22 章 | 规范缺口（GAP-01..33 + GAP-35；GAP-34 已撤销、GAP-27 已删除）、关闭条件、对外承诺的前置 | ✅ 规范侧出口条件（不新增语言语义） |
| **索引** | `README.md`（本文件） | 分层、阅读路径、写作规则、版本 | ❌ 非规范 |
| **工程台账** | 20 章（决策/TODO 收口）、21 章（历史实测记录） | 过程记录与证据，数字绑定当日/commit | ❌ 非规范；**不是当前状态** |

> **规则**：20/21 章与规范正文冲突时，以 01–19 + 22 章 + 23/24/25 章为准；**任何"当前测试数/诊断码数/阶段/门禁"不得从本目录手写值推断**，只看 status。

---


## 2. 文件清单（26 个文件：README + 01–25 章）

| 章 | 文件 | 内容 | 备注 |
|---|---|---|---|
| — | `README.md` | 索引、分层、阅读路径、写作规则 | 非规范 |
| 01 | `01-定位、目标与设计公理.md` | 定位/成功标准/非目标/十条不变量/失败三分类/公理/术语 | 规范 |
| 02 | `02-语言总览与执行模型.md` | 程序模型/编译管线/执行模型/安全分层/Tier/最小切片 | 规范 |
| 03 | `03-关键词、属性、内建名与语法总表.md` | 27 关键字、属性、内建名、运算符优先级、实现落点 | 规范 |
| 04 | `04-词法与源码格式.md` | 编码/BOM/注释/标识符/字面量/Token/词法诊断 | 规范 |
| 05 | `05-语法完整文法.md` | EBNF、优先级、换行规则、歧义、AST、错误恢复 | 规范 |
| 06 | `06-类型系统与数据布局.md` | 类型总表/`layout_of`/泛型单态化/推断/`as` 矩阵 | 规范 |
| 07 | `07-名字解析、模块、包与工作区.md` | `.man`/`.mans`/mod/use/可见性/包/工作区/惰性编译 | 规范 |
| 08 | `08-HIR与类型检查.md` | HIR 节点/Place/TyId/类型规则/穷尽性/属性校验/const eval | 规范 |
| 09 | `09-MIR、CFG与验证器.md` | MIR 指令集/CFG/verifier/DCE/降级/文本格式 | 规范 |
| 10 | `10-借用、能力与域.md` | 借用/冲突矩阵/`Cap`/域/unsafe 账本/中断并发 | 规范 |
| 11 | `11-失败语义与错误处理.md` | 失败矩阵/panic/检查算术/三层测试 | 规范 |
| 12 | `12-代码生成、ABI、目标与引导.md` | TyId→LLVM/ABI/asm/入口/引导 M1–M5/调试信息 | 规范 |
| 13 | `13-运行时、core与标准库.md` | core/alloc/std 分层/内存/panic/格式化/L8–L10 契约 | 规范 |
| 14 | `14-工具链与发布安装.md` | `lanc` 命令/诊断格式/LSP/fmt/pkg/doc/dap/安装/CI | 规范 |
| 15 | `15-测试策略、质量门与性能门.md` | 四层验证/矩阵/差分/fuzz/契约/基准/DoD | 规范 |
| 16 | `16-实现落点：crate映射与关键数据结构.md` | 12 crate/依赖图/关键类型/不变量落点 | 信息性实现映射 |
| 17 | `17-路线图、里程碑与验收.md` | L0–L11/里程碑/Gate-L·E·S/1.0 门（§3.6.2 唯一权威）/L11 规则 | 规范（状态部分为信息性） |
| 18 | `18-附录：诊断码、属性、关键字、CLI总表.md` | 诊断码（源码 `codes::ALL`，当前 102；以 `diag.rs`/status 为准）/属性/关键字/内建名/CLI 索引/契约测试 | 规范附录 |
| 19 | `19-风险登记册与决策记录.md` | D1–D505/OQ 索引/R-01..R-26/P0 复核 | 规范（治理记录） |
| 20 | `20-决策裁决与章内TODO收口.md` | 决策回写、章内 TODO 处置、OQ 体检 | 工程台账（非规范） |
| 21 | `21-实测记录（第5轮）.md` | 历史实测证据（数字绑定日期/commit） | 历史证据（非规范） |
| 22 | `22-规范缺口与冻结条件.md` | GAP-01..33、GAP-35 + 关闭条件 + 对外承诺前置 | 规范治理 |
| 23 | `23-并发、内存模型与ISR契约.md` | 执行上下文/数据竞争/happens-before/原子序/Send-Sync/ISR/同步原语/启动内存序 | 规范 |
| 24 | `24-平台契约与host std.md` | core/alloc/std 分层、allocator/Region/OOM、host std 最小 API、freestanding、FFI/ABI、PlatformSpec | 规范 |
| 25 | `25-NPU、GPU与加速器设计.md` | D104 最小设计：NPU/GPU/加速器分层、C ABI/FFI、模型/算子、Cap/DMA/IOMMU/安全、性能/支持矩阵、GAP-32（阶段后置；无硬件/实现未验） | 规范（补充设计） |

> 行数/大小不写在本索引里（会漂移）；需要时直接看磁盘。文件数从 23 变为 25 是因为新增 23/24 章（2026-12-14，用户要求：为编辑器/Pure 铺垫并发与平台契约）；后又新增 25 章（D104，NPU/GPU/加速器补充设计）→ 现为 **26 个 `.md`**（README + 01–25）；01–22 的编号与文件名未动。
> **服务器线路（D108，2026-12-23 用户）**：服务器产品线/完整栈 GAP-27/服务器 profile 已从设计文档、1.0 与路线图**删除**；只保留 std/Pure 内部必需系统基础；聚焦**嵌入式（32/64；仍不支持 8/16；XT/AT 硬边界；Xtensa 由 D109 列入 Tier 3 规划）+ 独立生态（Pure/Man-App/编辑器/UI/驱动/工具链/包）**；历史见 19 D108 与 git。

---

## 3. 权威顺序与状态源

```text
仓库真实行为 + 实测证据（status/manifest.json、HANDOFF.md、测试/代码）
  > 本目录 01–19 规范正文 + 23/24 章（并发/平台契约）+ 25 章（加速器补充设计）+ 22 章规范治理
  > 20/21 工程台账（历史，不具规范效力）
  > 旧单文件（《新语言设计路径》，2026-12-11 已删除，仅作历史脉络）
```

- **当前值唯一来源**：`status/manifest.json` + `HANDOFF.md`。文档正文不引用绝对数，只写"以 status 为准"；**不要**在 README/各章手写测试数或诊断码（D69）。当前 state 直接读 `status/manifest.json`。
- **1.0 门**：唯一权威是 **17 章 §3.6.2**；14/15/README 只引用，不另立清单。
- **规范缺口**：唯一登记处是 **22 章**（GAP-01..33 + GAP-35；GAP-34 已撤销、GAP-27 已删除）。任何"安全子集无 UB / 能力安全 / 可生产 / 有竞争力 / 可写编辑器"的对外表述，先看 22 章 §1 的承诺-前置表。
- **证据等级**：L1 实测（跑编译器/工具）> L2 源码审读（带文件:行）> L3 规范/目标形态（未核实）。"已实现"至少 L2；关键行为要 L1。

---

## 4. 当前事实校准（2027-01-01 复核；旧轮次为历史背景；GAP/门状态以 22 章 + `status` 为准）

| 项 | 事实 | 详见 |
|---|---|---|
| 1.0 关键字 | **27**（`self`/`Self` 不是关键字，D46 推迟到 L9；29 是 L9 目标） | 03/04/17 |
| 诊断码 | **102**（源码 `codes::ALL`，E- 99 + W- 3；`diag_codes` 以 `status/manifest.json` 为准） | 18 |
| 溢出语义 | **D70**：所有 `-O` 级别整数 `+ - *` 溢出 panic；`unchecked{}`=UB 承诺；`Wrapping<T>`=显式回绕（**规划中，未实现**；D103 纳入 1.0）；`--overflow-checks=off` 仅显式逃逸 | 01/09/11/12 |
| 安全子集 | **（历史轮次摘要；最新 GAP 状态以 22 章/status 为准）** **GAP-01 已修（第 133 轮：返回引用/引用算术/负移位/返回型 panic handler）**；**GAP-01/GAP-02/GAP-18 均已关闭（第 133/138/141 轮）**；GAP-03 部分（第 142–158 轮：ISR-1/2/3/4/5/6/7/8/9 检查 `E-ISR-*` + `#[unsafe(reason)]` 豁免/理由 + 原子序/对齐证据 + QEMU ISR 共享/异步 PIT/嵌套测试 + 15 条并发负例 + asm 内存 clobber + `Send`/`Sync` 自动推导 + 不可变 static 必须 Sync + ISR 仅 x86 目标 + `CriticalSection` 令牌/RAII + 临界区内效果检查 `E-CS-EFFECT` + `#[blocking]`/ISR-4/ISR-8 静态检查 + ISR 内间接调用拒绝 `E-ISR-INDIRECT` + ISR/`#[no_alloc]` 外部调用拒绝 `E-ISR-EXTERN`（第 158 轮）+ `Shared<T>` 令牌门控（Copy 纯数据 T）+ 令牌类型可命名/防伪造 + 聚合/容器 move 补齐）；**GAP-07 部分（第 157 轮：Cap 构造点进表 BI-25 + `lanc audit unsafe` 审计 Cap 构造/`unsafe fn` + 反伪造/反复制；仍缺撤销/派生/UserPtr/解映射/跨包域）**；参数属性仍默认关（GAP-02 余项，等独立复核）；**GAP-25 部分（第 159–172 轮）**：conformance 正例 100 例 × 五优化级 + 负例 111 例 + Man↔C 差分 smoke 6 例退出码 + 2 例 stdout + IR/MIR 确定性 + 宿主 exe 可复现（`/Brepro`；`-g` 第 165 轮修复）+ freestanding ELF 可复现 + 7 target × 五档 IR smoke + **QEMU 目标机运行（3 target × `-O0/-O2`，第 167 轮；`target_runs=6`）** + **失败最小化归档（10 例，第 168 轮；探针 8 测试）** + **机器可读文法/判定规则（64 规则 / 12 决策 / 11 优先级；契约测试 2 个，第 169 轮）** + **parser 代表样本 26 条 + 05 §4.1.1 回填 + extern 声明返回类型修复（契约测试 4 个，第 170 轮）** + **conformance 系统分组（9 类 / 211 例 / min_total 全过，第 171 轮）** + **Linux/ELF 目标产物（musl 交叉构建）两次 clean rebuild 哈希一致 + Alpine quick smoke（第 172 轮）** + 错编译探针集 8 测试（P0-20/21 已补；P0-24 由 l-mir 回归覆盖）；**第 164 轮修 2 个 P0**：f32↔f64 `as` 非法 bitcast（改 fpext/fptrunc）、重复结构体字段未拒绝（`E-RESOLVE-DUPLICATE`）；**第 165 轮修 Windows 宿主 `-g` 可复现**（`/debug:none` + `/debug:dwarf`，不产 PDB、保留 DWARF）；**第 166 轮**：证据脚本 + 报告（12 tests / 100 正 + 111 负 / 探针 7）、H2 stdout 差分、跨目标五档；**第 167 轮**：QEMU 目标机运行（aarch64/riscv64/riscv32 × `-O0/-O2`，6 次串口计算断言；13 tests）；**第 168 轮**：失败最小化归档（`tests/regressions/` 10 例 + 归档测试；`regression_cases=10`）；**第 169 轮**：机器可读文法 + 判定规则 + 契约测试 2 个；**第 170 轮**：26 条 parser 代表样本 + 05 §4.1.1 回填 + extern 声明返回类型修复 + 契约测试 4 个；**第 171 轮**：conformance 系统分组（9 类 / 211 例 / min_total 全过）；**第 172 轮**：Linux/ELF 目标产物 clean rebuild 哈希一致 + Alpine quick smoke；仍缺 parser 完整等价性、Linux 宿主原生全量构建/测试、真机运行、CI 实跑、证据进 CI；**GAP-24 部分（第 162 轮：`lanc dap` 标量局部变量/参数——`-g` `DILocalVariable`+`dbg.declare` → `DW_OP_fbreg`，DAP Locals；聚合/指针/字符串变量、`evaluate`、词法块隐藏、`pause`、多帧/CFI、跨平台/裸机仍缺；`docs/l6/dap-locals-2026-12-15.md`）**；**L7d/打包**：aarch64/riscv QEMU、thumbv8m/wasm32、UEFI OVMF、Linux 宿主+安装 31 断言+`package.sh` 28 断言已验（`docs/l7/linux-package-sh-smoke-2026-12-15.md`）；Linux 全量测试/构建未验；GAP-18：cld/red zone/ISR 保存 x87+XMM + QEMU 浮点往返（`fp_context.rs`）；**第 163 轮**：GAP-25 conformance 39 正例+34 负例、错编译探针集、freestanding ELF 可复现、`-g` 不可复现已定位；GAP-03 aarch64/riscv 原子序指令证据；2 个 P0 修复（带参方法类型、bool 变量插值；21 §148）；GAP-25 仍缺机器可读文法/判定规则、失败最小化归档、CI/Linux 产物哈希、`-g` 可复现、证据脚本化 | 01/10/11/22 |
| Drop/泛型/并发 | `drop(v)`/move 检查/隐式 Drop 已落地；`Send`/`Sync` 自动推导 + 不可变 static 必须 Sync 已落地；GL-04c 🟡 部分（ISR 检查/原子序/`CriticalSection`/`Shared<T>` 已落；线程/锁/SMP/litmus 仍缺）；Drop trait、用户泛型（GL-04b）未实现（23 章为目标形态） | 02/09/17/22/23 |
| 平台契约 | 无 `core`/`alloc`/`std` crate；无文件/进程/线程/时间 API；OOM→panic 第一刀已落（G8-0，第 130 轮；`try_*`/allocator 注入未做，GAP-17）；**GL-08 未过**（G8-1..G8-5 ⬜；host std 缺失阻塞编辑器/dogfood D1/D4）；24 章为目标形态 | 13/14/24 |
| 编辑器/驱动库/嵌入式内核/Pure 前置 | 用户泛型、RAII 全语义、并发/内存模型、host std 均未落地；**Gate-L 未过不得开工编辑器/驱动库/嵌入式通用内核/Pure 实现**（含 GL-08/GL-09/GL-10；GL-11/GL-01/COMMON-01 等 Gate-L 唯一清单见 17 §3.7.2）；编辑器首期 EMB/DRV/LIB+项目中心、ISO/APP 设计保留/首期不展示入口（D326/D500）；**Gate-E 入口：GAP-21/22 硬条件（语言阶段关闭、无通用 waiver）；GAP-11 仅 E0–E1 限时 waiver、E2 前必须关闭（A5/D500）**；**Gate-E 两级验收、GE-04 改库 dogfood 见 17 §3.4.3**；四驱动库 post-Gate-E → Man 嵌入式通用内核（Man Embedded Kernel；K0–K3；D505）→ Pure（最后阶段、当前搁置、非当前主环；D503/D505）；**Man-App 暂搁置（范围保留；许可 MITNC-1.0，D505）；BOMB-01 在 Pure 后**；**D94 不阻塞 Gate-L/Gate-E，Gate-E 后与四驱动库/嵌入式通用内核并行，BOMB-01 前完成（A6/D500）** | 17/22/23/24/25 |
| 性能 | 22 个微基准为历史（D73/GAP-13：微基准/waiver 不算证据）；**GAP-13 真实负载基准已落地**（`bench/real/` 6 负载，Man vs C 同算法/同数据/同校验；报告 `docs/l9.5/real-bench-report*.json`；单机 Windows；**不宣称全面超越 C/竞争力结论**）；多机/RSS/独立评审等仍按 GAP-25/31 | 15/17/22 |
| CLI | 无 `--emit` 聚合（只有 `--emit-ir/--emit-mir/--emit-asm`）；**未知 flag 已报错 exit 2（2026-12-23 复核）**；未知 `--target` 仍静默接受；`--help` 已改 D70/F-4 已撤销；`DATALAYOUT` 硬编码、本地 `commit unknown` 仍在（GAP-16） | 14/18/22 |
| 安装/CI | **尚无任何已发布版本**（当前主线=未来 1.0 本体）；CI 已实跑（各轮状态见 HANDOFF/status）；安装/升级/回滚/离线/干净 VM 证据与缺口以 14/15/18、`docs/l9.5`、status 为准（GL-01 未关、D398 待用户；签名按 D48 不做）；full 自包含发布流程已补（`docs/l7/acceptance-18.8.md` §0.3；最新以发布线/verify 线为准） | 14/17 |
| 参考手册 | `docs/manual/`：历史为教程/示例/D0 证据（以 `docs/l9.5/gl-05-*` 为准）；**GL-05 未达标/未关闭**（当前状态以 status/关闭记录为准；不写成完成） | 17/22 |
| 契约生成（GL-07） | **GL-07 CLOSED（F1 限定；D385/D386，2026-12-27）**：BI 生成化（03 §5→18 §7 BI-INDEX+JSON）+ attrs/CLI/诊断码/关键字只读对照 + CI；`contract-all`/`contract-bi` 0 fail；9 planned/83 source-only 等残余见关闭记录；**GL-07 关闭 ≠ Gate-L 通过**；整体 GL-05/06/07 = 1/3（GL-05/06 未关） | 18 / `docs/l9.5/gl-07-*` / 19 D385–D386 |
| Dogfood（GL-06） | D0 纯内存核心证据为历史（`docs/l9.5/gl-06-dogfood-d0-*`）；≥5k 行/文件 I/O/LSP stdio/Win-Linux 闭环/报告未做（GL-08 阻塞）；**GL-06 未完成/未关闭**；当前状态以 status 为准 | 17 / `docs/l7/dogfood-plan.md` |
| 20/21 章 | 工程台账/历史证据，**不是当前状态** | 20/21 |

---

## 5. 阅读路径

| 角色 | 建议顺序 |
|---|---|
| 新人/评审 | README → 01 → 02 → 22（缺口） → 17（门） → 11（失败语义） |
| 前端实现者 | 03 → 04 → 05 → 07 → 08 |
| 语义/MIR 实现者 | 06 → 08 → 09 → 10 → 11 → 23（并发/内存模型） |
| 后端/系统实现者 | 09 → 12 → 13 → 23（ISR/原子序） → 24（freestanding/allocator） → 02（引导） → 22（GAP-01/03/07/10） |
| 工具链实现者 | 07 → 14 → 15 → 24（host std 边界） → 22（GAP-08/09/11/12/16/20） |
| 编辑器/Pure 前置评估 | 17（Gate-L/GL-08） → 23（并发） → 24（平台契约） → 22（GAP-05/06/20） |
| 方案决策者 | 01 → 17 → 19 → 22 → 21（历史证据） |
| 附录/对表 | 18（诊断码/属性/关键字/CLI） |

---

## 6. 写作与改稿规则（所有修改必须遵守）

1. **不写自评**："产品级/不是玩具/v1 完成/完成度终审全过"这类句子禁止；用可验证陈述（命令、测试名、证据行）。
2. **数字单一源**：当前测试数/诊断码/阶段/门禁只引用 status；历史数字必须带日期+commit。规范常量（27 关键字、BI-01..32、诊断码表）只在 03/18 章写，其他章引用。
3. **不把目标写成实现**：每条规则必须能回答"报错/有定义/错值/UB"；状态列 ✅ 只在有测试/证据时使用；未实现写 ⬜/🟡 并给章内缺口或 22 章 GAP 编号。
4. **不新增语义**：本目录改稿只做"对齐事实、删除矛盾、标注缺口"；新增语言特性必须先走 19 章决策登记。
5. **缺口集中登记**：发现规范缺口先写 22 章 GAP-xx，再在各章交叉引用，不每章各写一套。
6. **每个特性 DoD**：语法/语义/MIR/IR/布局/失败语义/性能/unsafe/测试/文档/状态源十项，见 15 章 §4.11。
7. **格式**：每章文件头 3 行（性质/状态源/本次大改）；"原文档 §x"只在历史沿革中保留。

---

## 7. 与产品/仓库、历史的关系

- **产品/仓库边界**：语言=`Man语言开发`；编辑器=`Man编辑器开发`；应用 UI 库=`Man-ui-application`（本地 `Man应用ui库`）；系统 UI 库=`Man-ui-pure-system`（本地 `pure系统ui库`）；嵌入式 UI 库=`Man-ui-embedded`（本地 `embedded系统ui库`）；**四驱动库=`Man-driver-core/common/iso/embedded`（post-Gate-E；先于嵌入式通用内核 K0–K3；BSP 不进驱动库）**；**Man 嵌入式通用内核（Man Embedded Kernel；名称暂定；D501/D503/D505；K0–K3 正式里程碑、非 Gate；计划仓库 `Man-embedded-kernel`、本地 `Man嵌入式内核`，K0 时才建仓，不早于四驱动库完成；K1=QEMU riscv32 virt + STM32F407G-DISC1；K2=ESP32-C6-DevKitC-1 + I2C/SPI；MITNC-1.0 可商用/公开源码；K1 后公开源码/示例/移植指南；二进制/Release 不发布；不写实现）**；系统=`Pure系统开发`（BSP/板级启动必需驱动留此/ISO 板级；**Pure 最后阶段、当前搁置（D503/D505）；恢复时源码公开但禁商用，计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款，具体文本恢复前定稿，当前不改 LICENSE**）；**Man-App 当前暂搁置（范围保留、不删除；许可 MITNC-1.0）**。源码不混放、不复制、不用路径依赖互相编译（01 章 C-06 / 02 章 §7.1 / 25 章）。
- **顺序（D72/D497/D500/D503/D505）**：**语言（Gate-L；L8/L9/L9.5 全量 + GL-01 + GL-04a..f + GL-05/06/07 + GL-08/09/10 + GL-11(a–k) + COMMON-01；唯一清单见 17 §3.7.2；GAP-21/22 为 Gate-E 入口硬条件、GAP-11 仅 E0–E1 限时 waiver，均不改变 Gate-L 清单/定义）→ 编辑器（Gate-E；**两级验收：编辑器核心+项目中心+EMB/DRV/LIB 页面级交付；DM-EMB/DM-DRV 完整运行/调试/打包依赖就绪后验收、不阻塞 Gate-E；ISO/APP 设计保留、首期不展示入口；D95 可选 post-Gate-E；GE-04 改库项目 dogfood、R3 内核/QEMU/panic/串口随 ISO 恢复验收**；页面独立、仅真可复用组件复用、禁止功能不存在、函数定位条每页必备；D326/D497/D500；详见 17 §3.4.3）→ 四驱动库（post-Gate-E；core/common/iso/embedded；先于嵌入式通用内核；BSP 不进驱动库）→ **Man 嵌入式通用内核（Man Embedded Kernel；名称暂定；K0–K3；D501/D503/D505；正式里程碑非 Gate；计划仓库 `Man-embedded-kernel`、本地 `Man嵌入式内核`，K0 时才建仓；K1=QEMU riscv32 virt + STM32F407G-DISC1（Cortex-M4F，thumbv7em，板载 ST-LINK）；K2=ESP32-C6-DevKitC-1（RISC-V RV32IMAC）+ I2C/SPI；K1 后公开源码/示例/移植指南；二进制/Release 不发布；不写实现）** → **Pure（最后阶段，Gate-S；当前搁置、非当前主环；恢复时源码公开但禁商用，计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款，具体文本恢复前定稿，当前不改 LICENSE）**；**Man-App 当前搁置（范围保留、不删除；许可 MITNC-1.0；待 Pure 恢复时/后按其定位恢复，与 Pure 结合使用时遵守 Pure 非商用条款）**；**BOMB-01 在 Pure 完成后**；不新增 Gate**；D94 不阻塞 Gate-L/Gate-E，Gate-E 后与四驱动库/嵌入式通用内核并行、BOMB-01 前完成（A6/D500；D503/D505）；上一环 Gate 未过不开始下一环代码；Gate-L 未过不写编辑器/UI/驱动/嵌入式内核/Pure 实现（D503/D505）。**GL-08（24 章）是编辑器/Pure 的共同前置**：host std 未落地，编辑器无法开工（缺文件/线程/分配器）。
- **旧单文件**：`新语言设计路径.md` 已于 2026-12-11 删除（D28），本目录是唯一基线；文中"原文档 §x"仅历史脉络。
- **21 章**：历史实测证据，用于复现，不是当前状态；需要查证时按章节索引跳读，不要整章当现状引用。

---

## 8. 文档版本（只记结构/治理级变更）

| 日期 | 变更 |
|---|---|
| 2026-12-11 | 建立本目录：01–17、19 落盘；后续补 18/20/21；旧单文件删除（D28） |
| 2026-12-13 | D70 默认全检查、D71 1.0 定位收窄、D72 三阶段严格串行；D69 状态单一源 |
| 2026-12-14 | **大改**：删除自评与手写当前数字；按实现真值修正 D70/关键字/属性/诊断码/优先级/`;`/括号换行/嵌套泛型/repr/CLI/target；新增 22 章 GAP 台账；20/21 明确为非规范 |
| 2026-12-14 | **需求澄清（D73–D75）**：写入四条要求定义（性能=可预测/安全=默认安全放心写/简洁=语法短/易用=语法人体工程学+编译器代管内存）；新增 GAP-19（`@`/表达式/模式糖/`fmt` 折行/糖清单）；17 章新增 GL-04f |
| 2026-12-14 | **新增 23/24 章（D76/D77）**：23 并发/内存模型/ISR 契约（GAP-03）；24 平台契约/host std（GAP-20）；17 章新增 **GL-08 平台契约**；22 章 GAP 当日扩到 20 条（后续到 27 条，以 22 章为准） |
| 2026-12-23 | **R-08 旧状态/计数对齐**（并行 AI-1 `docs-delivery` 起草、Lead 评审）：诊断码 102、参考手册/GL-05、CLI/GAP-16、CI/安装、GL-06 D0、GL-07 契约、D103 指针、1.x 旧计数；**范围/决策未改** |
| 2027-01-01 | **D497 语言设计文档审阅修复**：L10 宏/应用/UI 旧“非目标/可选/延期”口径清除；顺序补“驱动库”（四驱动库 post-Gate-E）；编辑器补 D326/D497（首期三界面+项目中心、ISO/APP 设计保留/首期不展示入口、独立页面、功能边界、函数定位条）；Gate-L 唯一清单补 GL-11(a–k)/GL-01/COMMON-01；D94 兼容口径；README 当前状态/校准日/计数/D-GAP 范围/25 章权威顺序修正；**范围/决策未改，仅对齐 D103/D171/D497 等现行决定** |
| 2027-01-01 | **D500/A5/A6 落文**：Gate-E 两级验收（编辑器核心+项目中心+EMB/DRV/LIB 页面级；DM-EMB/DM-DRV 完整运行/调试/打包依赖就绪后验收、不阻塞）；ISO/APP 首期不展示入口、设计保留；D95 可选 post-Gate-E；GE-04 改库项目 dogfood、R3 内核/QEMU/panic/串口随 ISO 恢复验收；GAP-21/22 为 Gate-E 入口硬条件（语言阶段关闭、无通用 waiver）；GAP-11 仅 E0–E1 限时 waiver、E2 前必须关闭；D94 不阻塞 Gate-L/Gate-E、Gate-E 后与驱动库/Pure 并行、BOMB-01 前完成；**不改 Gate-L 清单/定义/1.0 语言清单**；**D501** 方向已由 D505 定稿（Man 嵌入式通用内核；K0–K3；不写实现、不改 1.0/不新增 Gate） |
| 2027-01-01 | **D503 路线/许可落文**：路线 **语言（Gate-L）→ 编辑器（Gate-E）→ 四驱动库 → 嵌入式通用内核（K0–K3）→ Pure（最后阶段、Gate-S、当前搁置）**；**Man-App 当前暂搁置（范围保留；许可 MITNC-1.0）**；**BOMB-01 在 Pure 后**；不新增 Gate；Pure 非当前主环；D501 方向更新为内核在四驱动库后、Pure 前，K0–K3，独立小内核、复用 `Man-driver-common/embedded`/PlatformSpec/C ABI/可选嵌入式 UI、首期 K1=QEMU riscv32 virt + STM32F407G-DISC1、K2=ESP32-C6-DevKitC-1 + I2C/SPI（不写实现）。**许可**：除 Pure 外全部继续 **MITNC-1.0（MIT+NO CLAUDE）**，**允许商用+公开源码**，排除 **Anthropic/Claude** 及关联方与 AI；**source-available，非 OSI/FSF 开源**；**Pure 最后恢复时源码公开但禁止商用**（D505：计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款；具体文本恢复前定稿，当前搁置不改 LICENSE）；Man-App 许可 MITNC-1.0（D505）；**D503 覆盖 D495–D501 的“Pure/Gate-S 未改/并行”与 D501“OSI MIT”建议**；**D500 A5/A6 保留**；不改语言设计清单/Gate-L；**内核作为 1.0/BOMB 嵌入式主产品线**；Pure/Man-App 范围保留（搁置≠删除）；不写实现 |
| 2027-01-01 | **D505 许可/内核终稿**：**除 Pure 外全部 MITNC-1.0**（语言/编辑器/三 UI/四驱动/Man 嵌入式通用内核/工具文档示例/**Man-App**；可商用+公开源码；反 Anthropic/Claude；source-available 非 OSI）；**Man-App 许可 = MITNC-1.0**（仍暂搁置；待 Pure 恢复时/后按其定位恢复；与 Pure 结合使用时遵守 Pure 非商用条款）；**Pure** 最后恢复时源码公开但禁商用，计划 **PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款**单独许可（具体文本恢复前定稿；当前不改 LICENSE；非 OSI）。**内核定稿**：Man 嵌入式通用内核（Man Embedded Kernel，名称暂定）；计划仓库 `Man-embedded-kernel`、本地目录 `Man嵌入式内核`（K0 时才建仓，不早于四驱动库完成；当前不建仓/不写实现）；**K0–K3 正式里程碑（非 Gate、不新增 Gate）**，四驱动库后、Pure 前，作为 1.0/BOMB 嵌入式主产品线；**K1 = QEMU riscv32 virt + STM32F407G-DISC1（Cortex-M4F，thumbv7em，板载 ST-LINK）**；**K2 = ESP32-C6-DevKitC-1（RISC-V RV32IMAC）+ I2C/SPI 等外设扩展**；Xtensa ESP32/S2/S3 仍 Tier3 后置；不做 POSIX/Linux/网络/完整 FS/桌面/完整 MMU；**K1 后公开源码/示例/移植指南（MITNC-1.0）**；二进制/alpha/正式 Release 仍不发布，直到 1.0 全清单+全门+用户明确批准；独立嵌入式产品线、非 Pure 克隆；复用 `Man-driver-common/embedded`/PlatformSpec/C ABI/可选嵌入式 UI；不做 Pure 内核/系统调用/MMU/FS；Pure 恢复时可由用户再定复用。D501 板卡/仓库名/名称/许可/发布时点“待用户”项已定；**A5/A6/D500 保留**；不改语言设计清单/Gate-L/1.0 语言清单；不写实现 |

> **历史状态注**：2026-12-24 的 D176/IR-43/IR-44/C+4/“BI 1 fail/CI 未接”等为当时状态，已历史化；IR-43/IR-44 已关、GL-07 CLOSED（F1；1/3）见 19 D177/D385–D386 与 18 §10；当前值只看 status/manifest + HANDOFF。

---

## 9. 交叉引用

- 状态源：`Man语言开发\status\manifest.json`、`HANDOFF.md`、`KNOWN_PITFALLS.md`。
- 门/路线：17 章 §3.6.2（1.0 门）、§3.2.16（Gate-L）；三环清单 `C:\Users\20823\Desktop\Man语言开发\规划清单\Man三环Gate清单.md`。
- 决策/风险：19 章（D1–D505、R-01..R-26；D500–D505 见 19，D505 已定）；P0 台账：19 章 §4。
- 规范缺口：22 章（GAP-01..33 + GAP-35；GAP-34 已撤销、GAP-27 已删除）。
- 并发/内存模型：23 章；平台契约/host std：24 章；加速器设计：25 章；**Gate-L 唯一清单：17 章 §3.7.2**（L8/L9/L9.5 全量、GL-01、GL-04a..f、GL-05/06/07、GL-08、GL-09 地基、GL-10 稳定性、GL-11(a–k)、COMMON-01）。
- 手册：`Man语言开发\docs\manual\README.md`（v0.2.2 草稿：00 教程 + 14 示例集 + 15 不变量清单；01–13 仅骨架；**GL-05 未达标**；证据 `docs/l9.5/gl-05-*`）。

> **D501/D503/D505 嵌入式通用内核定稿（2027-01-01）**：路线为 **语言（Gate-L）→ 编辑器（Gate-E）→ 四驱动库 → Man 嵌入式通用内核（Man Embedded Kernel；名称暂定）→ Pure（最后阶段，Gate-S，当前搁置）**；内核在**四驱动库之后、Pure 之前**，作为 **1.0/BOMB 嵌入式主产品线**与吸引嵌入式圈子的采用楔子；**计划仓库 `Man-embedded-kernel`、本地目录 `Man嵌入式内核`（K0 时才建仓，不早于四驱动库完成；当前不建仓/不写实现）**；**K0–K3 正式登记为嵌入式通用内核里程碑（不是 Gate、不新增 Gate）**；**独立小内核（非 Pure 克隆）**，复用 `Man-driver-common/embedded`、PlatformSpec、C ABI、可选嵌入式 UI；不做 Pure 内核/系统调用/MMU/FS；不做 POSIX/Linux/网络/完整 FS/桌面/完整 MMU；首期 **K1 = QEMU riscv32 virt + STM32F407G-DISC1（Cortex-M4F，thumbv7em，板载 ST-LINK）**；**K2 = ESP32-C6-DevKitC-1（RISC-V RV32IMAC）+ I2C/SPI 等外设扩展**；Xtensa ESP32/S2/S3 仍 Tier3 后置；**许可 MITNC-1.0（可商用、公开源码；反 Anthropic/Claude；不是 OSI MIT）**；**源码公开时点：K1 后公开源码/示例/移植指南（MITNC-1.0）；二进制/alpha/正式 Release 仍不发布，直到 1.0 全清单+全门+用户明确批准**；**不写实现、不新增 Gate、不改 Gate-L/1.0 语言清单**；Pure 恢复时可由用户再定内核复用边界，当前不写实现。**Man-App 仍暂搁置（范围保留）；许可 MITNC-1.0；待 Pure 恢复时/后按其定位恢复，与 Pure 结合使用时遵守 Pure 非商用条款**；**BOMB-01 在 Pure 后**；Pure 单独许可具体文本（PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款）Pure 恢复前定稿（详见 19 D501/D503/D505）。
