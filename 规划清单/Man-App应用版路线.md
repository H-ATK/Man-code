# Man-App 应用版路线（Pure 系统应用专用；ED-56）

> **2026-12-23 16:50 校准（清单整理/HOLD；D108–D112）**：**D108：服务器线已删除；全栈=非服务器产品线**。工程 **HOLD**（只读核对，不开始干活）；聚焦**嵌入式（32/64，无 8/16；Xtensa Tier3 规划）+ 独立生态**（D109）；1.0 = Gate-L + 其余设计清单项（服务器除外，其余无排除项）。**D112：默认 Firefox via 隔离 Linux VM/PCK（非原生；自研浏览器后置/不进 1.0）、图片查看/编辑、视频播放；目录/构建白名单（文件与执行保护，非网络安全组）；**F-04 = CLOSED_WITH_LIMITATIONS（非全过）；F-03/F-02 余项 OPEN；FI-FIND-01 P0/FI-FIND-02 P1（P10 初步）→ C+2 不可 release-ready/C+3 待定；29 FI 15/11/2/1（非 29/29）；H3 未启动；原 22:00 排期取消；待重排；P0 不 waiver；Gate-L NOT PASSED；1.0 未完成；无发布；L2。** 本清单中服务器/发射/旧优先级以 D108/D109 与 `HANDOFF.md`/`Man计划总览-2026-12-23.md` 为准。


> 位置：`Man语言开发\规划清单\Man-App应用版路线.md`；2026-12-19 用户澄清：“**Man 语言本身只是系统性开发语言。而应用开发那一侧是 Man 语言的另一个版本，专门用于 Pure 系统应用开发。**”
> 关联：**ED-56**、ED-54/ED-55、`BOMB-01全栈首发清单.md`、`全栈炸弹首发与野蛮生长.md`、`docs/strategy/man-language-family-platform-plan.md`（MLF）、Pure 09/10/11、编辑器 26 章 DM-APP。
> 状态：**定位/路线稿，未实现**；Gate-L 仍未过；不写实现。正式名 **Man-App / Man 应用版**（2026-12-19 用户确认；不要与 `Man-ui-application` 应用 UI 库混淆）。
>
> **2027-01-01 D503/D505 当前口径（优先）**：**Man-App 暂搁置**（范围保留、不删除、不写实现）；**Pure 为最后阶段、当前搁置**；路线：语言→编辑器→四驱动库→嵌入式通用内核（K0–K3）→Pure→BOMB-01；**Man-App 待 Pure 恢复时/后按其定位恢复**（与 Pure 的具体集成/先后届时明确）；不新增 Gate。**许可（D505）**：**Man-App = MITNC-1.0**（非 Pure；可商用+公开源码；反 Anthropic/Claude；source-available，非 OSI）；与 Pure 结合使用的分发/使用须遵守 Pure 非商用条款（Pure 恢复时源码公开但禁止商用，计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款；当前 LICENSE 不改）。

## 0. 一句话

> **Man System（系统版）是 Man 本体，只做系统级开发；Man-App（应用版）是 Man 的另一个版本，专用于 Pure 系统应用开发。不是完全重写：在 Man 语言写完后，基于完整 Man System 往应用开发方向修改/派生；复用语言核心/编译器前端与 IR，不另造编译器核心；不共享系统原语与 ABI；Man-App 不并入 Gate-L，但必须在 BOMB-01 前初具雏形且稳定。**

## 1. 双版本关系（工作定义）

| 维度 | **Man System（系统版）** | **Man-App（应用版，Pure 应用）** |
|---|---|---|
| 定位 | Man 语言本体/1.0 语言本体（Gate-L 验收对象；Man 1.0 完整交付另含 Man-App 等，D103/D108/D112） | Man 的另一个版本/edition，专用于 **Pure 系统应用** |
| 主要用途 | 内核、驱动、裸机、启动、OS 系统服务、系统 UI、嵌入式、驱动库、编辑器宿主/系统工具 | Pure 应用：办公/关键应用、第一方应用、Pure 编辑器（如有）、第三方 Man 应用 |
| 语言核心 | 系统级语言：Cap/MMIO/IRQ/ISR/域/unsafe/FFI/无隐藏成本/RAII/借用/NLL/系统 std/async | **基于完成后的 Man 修改/派生**：复用 Man 语法/类型/所有权/借用/安全原则/编译器前端与 IR；应用向修改（std/SDK/运行时/限制/API）；不另造编译器核心 |
| 系统原语 | 有一等支持（Cap/MMIO/IRQ/ISR/域/raw unsafe/FFI） | **默认不暴露**；不能写内核/驱动/MMIO/ISR；系统能力经 Pure App SDK/能力令牌/受控 API |
| 标准库/运行时 | 系统 std/alloc/async/freestanding/host | 应用标准库/事件循环/异步/任务/存储/网络/UI/权限/IPC/错误/调试/测试 |
| ABI/目标 | 内核/驱动/OS/freestanding/裸机/BSP；受限 | Pure App ABI/沙箱/AppReg/包/签名/升级；不可编译为内核/驱动 |
| 版本/验收 | **Gate-L / Man 1.0 语言本体** | **独立版本/验收（暂称 Man-App 1.0）；不并入 Gate-L**；BOMB-01 前必须稳定；见 BOMB-MA1..7 |
| 第三方 | 驱动/系统组件（受控） | 官方应用语言 = Man-App；第三方也可 C ABI/WASM/RZ/VM（D86 保留） |

**四条硬边界**：
1. **Man-App 不是完全重写**：基于完成后的 Man System 修改/派生；复用核心/前端/IR；不另造一套编译器核心；能复用则复用，差异全部应用向并版本化；
2. **Man-App 不是 Man System 的“加壳/子集”**：独立应用标准库/SDK/运行时/App ABI/版本；不能因为“系统版能跑”就声称应用版完成；
3. **Man-App 不是另起一门无关语法**：在 Man 基础上往应用开发改；语法/源级兼容范围由规范确认；
4. **系统语言 = Man System，应用语言 = Man-App**：系统糖/系统原语不塞进 Man-App；应用糖不塞回 Man System/1.0。

## 2. 范围

**Man-App 包含**：
- 应用语言规范/版本（与 System 共享核心；独立应用标准库/语义边界）；
- Pure App SDK：应用入口/生命周期、AppReg、权限/能力令牌、IPC/服务、文件/网络/存储/UI/输入/通知/设置、事件循环/异步、错误/日志/调试/测试；
- 应用 UI：消费 `Man-ui-application`（应用+编辑器 UI）发布包；系统 UI/桌面由 Pure 系统 UI 提供；不复制 UI 源码；
- 构建/包/签名/注册/安装/卸载/更新/回滚/沙箱；第三方开发文档/示例/模板；
- Man-App 工具链/调试/LSP/DAP/测试/包管理/版本迁移；
- 第一方办公/关键应用、Pure 编辑器（如有）、第三方 Man 应用样例。

**第三方兼容隔离（ED-57）**：Windows/W0–W1、WASM/RZ/C ABI/VM/兼容层全部作为**独立用户态组件/guest/容器/能力沙箱，可选、可卸载、非 TCB**；Pure 内核/系统服务/系统 UI/AppReg 不依赖兼容层；兼容层崩溃/被移除/被攻破不得影响 Pure 系统本身；Man-App 官方应用不依赖兼容层；第三方可选择 Man-App 或隔离兼容层。

**Man-App 不做**：
- 内核/驱动/MMIO/IRQ/ISR/裸机/启动/Cap 系统原语/系统服务；
- 系统 UI/合成器/OS 内核/驱动宿主（归 Man System + Pure）；
- Windows/Linux 宿主编辑器（归 Man System + host UI；若做 Pure 版编辑器则作为 Man-App）；
- 通用宏/L10/WebView/Electron 主模型/游戏引擎（按原边界；后续另议）；
- 不强制第三方全部用 Man-App（C ABI/WASM/RZ/VM 保留）。

## 3. 应用开发体验（Man-App 必须真好用）

- 开发者只读 Man-App 文档/示例写 Pure 应用：不需要读内核/系统源码、不需要碰 Cap/MMIO/raw unsafe；
- 默认安全：内存/越界/溢出/空/错误/权限由语言+SDK+沙箱兜底；系统能力经能力令牌/受控 API；
- 应用标准库/异步/事件循环/UI/存储/网络/权限/更新开箱可用；
- **无账号/遥测/商店锁定**；第三方可开发/分发/自建仓库；
- 错误信息可读、调试/测试/LSP/DAP 完整、包/模板/迁移/文档；
- 应用性能可预测；**已定：保持 Man 的 RAII/所有权/借用/显式分配器，不引入 tracing GC**（性能与安全优先）；可选 arena/对象池/引用计数由库提供；GC 只允许存在于第三方运行时/WASM/VM 内；不提供隐藏分配/隐藏控制流。

## 4. 与 Gate / BOMB-01 的关系

- **Gate-L 只验 Man System**（1.0 语言本体；Man 1.0 完整交付含 Man-App 等）；Man-App **不并入 Gate-L**、不扩大 Gate-L 定义；不新增 D72 开工前置 Gate。
- Man-App 依赖 Man System 核心（Gate-L）与 Pure App SDK/AppReg/沙箱（Gate-S/P1–P4），**不早于 Gate-L**；建议在 Gate-E/ Pure 阶段设计、Gate-S 后全栈 BUILD 中实现；**BOMB-01 前必须初具雏形且稳定**。
- 验收通过 **BOMB-MA1..7 / BOMB-CORE-3**（BOMB-01 清单），不另立开工 Gate；若 Man-App 未达标，**BOMB-01 不发射**（不带病）。
- 第三方语言路径保留：C ABI/WASM/RZ/VM（D86）；Pure 09/10/11 的 N/MR/CC 轨道按其原边界；官方应用语言改为 **Man-App**，第三方“不强制 Man”保留。
- 编辑器 26 章：**DM-APP（应用模式）目标 = Man-App + Pure App SDK**；DM-LIB/DM-HUB 可读/管理 Man-App 库；DM-DRV/DM-EMB/DM-ISO 用 Man System；软件库/UI 库仍为 Man/可复用库，不改变归属。
- 与 MLF（语言族平台）关系：**Man-App 是 Man 语言族的第一个应用版**，优先于其他衍生语言/DSL；MLF 仍为长期母体计划，Gate-L 前不实现语言族/宏/GC/UI 平台；Man-App 不改变 MLF 原则，只把“应用语言”收敛为 Man 的专用应用版。

## 5. 工作流（不写工期）

1. **规范/边界**（Gate-L 后、BOMB 前）：Man-App 1.0 规范/与 System 共享核心/应用标准库/ABI/SDK/沙箱/权限/IPC/包/版本；确认 §6 待定项；
2. **工具链/IDE**：Man-App target/构建/运行/测试/调试/LSP/DAP/包；编辑器 DM-APP 适配；
3. **App SDK/UI/运行时**：UI 发布包、事件/异步/存储/网络/权限/AppReg/包/更新/回滚；
4. **首批应用**：办公/关键应用/Pure 编辑器/第三方样例；端到端；
5. **稳定性/安全**：长稳、沙箱/权限负例、无数据损坏/静默错值、升级回滚；
6. **BOMB-01**：随全栈炸弹一起投放；发射后野蛮生长/第三方应用生态。

## 6. 待确认（不阻塞定位，阻塞规范定稿）

- **正式名**：Man-App / Man 应用版？是否要 “Man-Application Edition/Man-A” 等；用户确认。
- **修改/派生范围**：基于完成后的 Man 修改（已确认，不重写）；语法/类型/错误/泛型/async 与 System 的差异与源级兼容范围待规范。
- **内存模型**：**已定：RAII/所有权/借用/显式分配器、无 tracing GC（性能/安全优先）；GC 仅允许第三方运行时/WASM/VM**；
- **系统能力边界**：应用版是否允许受控 FFI/C ABI？是否允许 `unsafe`（受限审计）？是否允许原生扩展/插件？只允许 App SDK/能力令牌是默认。
- **UI/SDK**：与 `Man-ui-application`（应用+编辑器 UI）和系统 UI 的消费关系；Pure 编辑器是否用 Man-App。
- **第三方**：**已定：保留第三方兼容（C ABI/WASM/RZ/VM）；兼容层单独隔离、可选、非 TCB、可卸载，不影响 Pure 系统本身（ED-57）**；官方应用=Man-App。
- **版本/兼容**：Man-App 1.0 与 Man System 1.0 的 edition/ABI/迁移；是否共享/独立 release train。
- **GC/宏/应用生态**：Man-App 是否引入可选 GC、宏/L10、WebView 等（与 Man System 边界分开；不在系统核心）；当前默认：不引入，后续单独裁决。
- **办公/应用范围**：Man-App 首发覆盖哪些办公/关键应用；P-O 办公组件与 Man-App 的关系（P-O 已降为炸弹内办公套件）。

## 7. 风险

- **双版本复杂度**：同源但独立 std/ABI/SDK，容易变成两套语言/两套编译器；必须共享前端/IR/工具链，避免 fork；
- **“应用版=系统版加壳”**：应用开发者仍要懂系统原语/unsafe → 失败；
- **生态**：Man-App 没有第三方库/应用/文档/人才，可能不如 C ABI/WASM/VM 现实；需 App SDK/样例/迁移；
- **定位冲突**：D86 “Man 系统语言、不强制应用”；现改为“Man-App 官方应用语言、第三方多语言（隔离兼容层）”；Pure 09/10/11/17/19 已同步；兼容层隔离见 ED-57；
- **范围膨胀**：Man-App 若吞并 UI/编辑器/办公/游戏/WebView/宏/GC → 变成“全应用平台”，拖死 BOMB；必须 scope；
- **BOMB 延期**：Man-App 成为 BOMB 的新增硬依赖；若应用版未成熟，BOMB 不发射（ED-55）；需早启动规范/原型，不能到 BOMB 前才做；
- **第三方信心**：官方应用用 Man-App vs 第三方用其他语言，叙事需清楚“Man-App 是官方/高性能/深集成首选，不是强制”。

## 8. 下一步

1. 用户确认 §6 的正式名/同源程度/内存模型/官方应用边界；
2. 写 **Man-App 1.0 规范**（与 System 共享核心、应用 std/SDK/ABI/沙箱/权限/IPC/包/版本）——**Gate-L 后**起草；不塞进 Gate-L；
3. 在 BOMB-01 清单/三环/Pure/编辑器 DM-APP 同步（本次已先落定位）；
4. 选 1 个最小 Pure 应用（非办公大应用）做 Man-App 水平切片，验证 SDK/沙箱/UI/包/调试；
5. 再扩展办公/关键应用/第三方样例；BOMB 前纳入 BOMB-MA/STAB。
