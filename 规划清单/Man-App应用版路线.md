# Man App 应用版路线（Pure 系统应用专用；ED-56）

> 位置：`Man语言开发\规划清单\Man-App应用版路线.md`；2026-12-19 用户澄清：“**Man 语言本身只是系统性开发语言。而应用开发那一侧是 Man 语言的另一个版本，专门用于 Pure 系统应用开发。**”
> 关联：**ED-56**、ED-54/ED-55、`BOMB-01全栈首发清单.md`、`全栈炸弹首发与野蛮生长.md`、`docs/strategy/man-language-family-platform-plan.md`（MLF）、Pure 09/10/11、编辑器 26 章 DM-APP。
> 状态：**定位/路线稿，未实现**；Gate-L 仍未过；不写实现。工作名 **Man App / Man 应用版**（正式名/版本号待用户确认；不要与 `Man-ui-application` 应用 UI 库混淆）。

## 0. 一句话

> **Man System（系统版）是 Man 本体，只做系统级开发；Man App（应用版）是 Man 的另一个版本，专用于 Pure 系统应用开发。两者同源、不同版：共享语言核心/编译器前端与 IR，不共享系统原语与 ABI；Man App 不并入 Gate-L，但必须在 BOMB-01 前初具雏形且稳定。**

## 1. 双版本关系（工作定义）

| 维度 | **Man System（系统版）** | **Man App（应用版，Pure 应用）** |
|---|---|---|
| 定位 | Man 语言本体/当前 1.0/Gate-L | Man 的另一个版本/edition，专用于 **Pure 系统应用** |
| 主要用途 | 内核、驱动、裸机、启动、OS 系统服务、系统 UI、嵌入式、驱动库、编辑器宿主/系统工具 | Pure 应用：办公/关键应用、第一方应用、Pure 编辑器（如有）、第三方 Man 应用 |
| 语言核心 | 系统级语言：Cap/MMIO/IRQ/ISR/域/unsafe/FFI/无隐藏成本/RAII/借用/NLL/系统 std/async | **同源**：Man 语法/类型/所有权/借用/安全原则/编译器前端与 IR（不 fork 编译器核心）；应用级 std/SDK/运行时 |
| 系统原语 | 有一等支持（Cap/MMIO/IRQ/ISR/域/raw unsafe/FFI） | **默认不暴露**；不能写内核/驱动/MMIO/ISR；系统能力经 Pure App SDK/能力令牌/受控 API |
| 标准库/运行时 | 系统 std/alloc/async/freestanding/host | 应用标准库/事件循环/异步/任务/存储/网络/UI/权限/IPC/错误/调试/测试 |
| ABI/目标 | 内核/驱动/OS/freestanding/裸机/BSP；受限 | Pure App ABI/沙箱/AppReg/包/签名/升级；不可编译为内核/驱动 |
| 版本/验收 | **Gate-L / Man 1.0** | **独立版本/验收（暂称 Man App 1.0）；不并入 Gate-L**；BOMB-01 前必须稳定；见 BOMB-MA1..7 |
| 第三方 | 驱动/系统组件（受控） | 官方应用语言 = Man App；第三方也可 C ABI/WASM/RZ/VM（D86 保留） |

**三条硬边界**：
1. **Man App 不是 Man System 的“加壳/子集”**：独立应用标准库/SDK/运行时/App ABI/版本；不能因为“系统版能跑”就声称应用版完成；
2. **Man App 不是另起一门无关语法**：共享 Man 核心/前端/IR；不 fork 编译器核心；语法/源级兼容范围待规范确认；
3. **系统语言 = Man System，应用语言 = Man App**：不再用“Man 只做系统语言所以应用语言可选/不考虑”来回避应用侧；也不把应用糖塞回 Man System/1.0。

## 2. 范围

**Man App 包含**：
- 应用语言规范/版本（与 System 共享核心；独立应用标准库/语义边界）；
- Pure App SDK：应用入口/生命周期、AppReg、权限/能力令牌、IPC/服务、文件/网络/存储/UI/输入/通知/设置、事件循环/异步、错误/日志/调试/测试；
- 应用 UI：消费 `Man-ui-application`（应用+编辑器 UI）发布包；系统 UI/桌面由 Pure 系统 UI 提供；不复制 UI 源码；
- 构建/包/签名/注册/安装/卸载/更新/回滚/沙箱；第三方开发文档/示例/模板；
- Man App 工具链/调试/LSP/DAP/测试/包管理/版本迁移；
- 第一方办公/关键应用、Pure 编辑器（如有）、第三方 Man 应用样例。

**Man App 不做**：
- 内核/驱动/MMIO/IRQ/ISR/裸机/启动/Cap 系统原语/系统服务；
- 系统 UI/合成器/OS 内核/驱动宿主（归 Man System + Pure）；
- Windows/Linux 宿主编辑器（归 Man System + host UI；若做 Pure 版编辑器则作为 Man App）；
- 通用宏/L10/WebView/Electron 主模型/游戏引擎（按原边界；后续另议）；
- 不强制第三方全部用 Man App（C ABI/WASM/RZ/VM 保留）。

## 3. 应用开发体验（Man App 必须真好用）

- 开发者只读 Man App 文档/示例写 Pure 应用：不需要读内核/系统源码、不需要碰 Cap/MMIO/raw unsafe；
- 默认安全：内存/越界/溢出/空/错误/权限由语言+SDK+沙箱兜底；系统能力经能力令牌/受控 API；
- 应用标准库/异步/事件循环/UI/存储/网络/权限/更新开箱可用；
- **无账号/遥测/商店锁定**；第三方可开发/分发/自建仓库；
- 错误信息可读、调试/测试/LSP/DAP 完整、包/模板/迁移/文档；
- 应用性能可预测；保持 Man 的“无 GC/不可隐藏分配”原则（默认；是否允许可选 GC/运行时见 §6 待定）。

## 4. 与 Gate / BOMB-01 的关系

- **Gate-L 只验 Man System**（当前 1.0）；Man App **不并入 Gate-L**、不扩大 Gate-L 定义；不新增 D72 开工前置 Gate。
- Man App 依赖 Man System 核心（Gate-L）与 Pure App SDK/AppReg/沙箱（Gate-S/P1–P4），**不早于 Gate-L**；建议在 Gate-E/ Pure 阶段设计、Gate-S 后全栈 BUILD 中实现；**BOMB-01 前必须初具雏形且稳定**。
- 验收通过 **BOMB-MA1..7 / BOMB-CORE-3**（BOMB-01 清单），不另立开工 Gate；若 Man App 未达标，**BOMB-01 不发射**（不带病）。
- 第三方语言路径保留：C ABI/WASM/RZ/VM（D86）；Pure 09/10/11 的 N/MR/CC 轨道按其原边界；官方应用语言改为 **Man App**，第三方“不强制 Man”保留。
- 编辑器 26 章：**DM-APP（应用模式）目标 = Man App + Pure App SDK**；DM-LIB/DM-HUB 可读/管理 Man App 库；DM-DRV/DM-EMB/DM-ISO 用 Man System；软件库/UI 库仍为 Man/可复用库，不改变归属。
- 与 MLF（语言族平台）关系：**Man App 是 Man 语言族的第一个应用版**，优先于其他衍生语言/DSL；MLF 仍为长期母体计划，Gate-L 前不实现语言族/宏/GC/UI 平台；Man App 不改变 MLF 原则，只把“应用语言”收敛为 Man 的专用应用版。

## 5. 工作流（不写工期）

1. **规范/边界**（Gate-L 后、BOMB 前）：Man App 1.0 规范/与 System 共享核心/应用标准库/ABI/SDK/沙箱/权限/IPC/包/版本；确认 §6 待定项；
2. **工具链/IDE**：Man App target/构建/运行/测试/调试/LSP/DAP/包；编辑器 DM-APP 适配；
3. **App SDK/UI/运行时**：UI 发布包、事件/异步/存储/网络/权限/AppReg/包/更新/回滚；
4. **首批应用**：办公/关键应用/Pure 编辑器/第三方样例；端到端；
5. **稳定性/安全**：长稳、沙箱/权限负例、无数据损坏/静默错值、升级回滚；
6. **BOMB-01**：随全栈炸弹一起投放；发射后野蛮生长/第三方应用生态。

## 6. 待确认（不阻塞定位，阻塞规范定稿）

- **正式名**：Man App / Man 应用版？是否要 “Man Application Edition/Man-A” 等；用户确认。
- **同源程度**：语法/类型/所有权/错误处理/泛型/async 与 System 完全一致，还是允许应用版扩展/限制？源级兼容范围？
- **内存模型**：默认继承 Man 的 RAII/无 GC/可预测性能；是否允许可选 GC/应用运行时/托管堆？若允许，是否仍叫 Man App？
- **系统能力边界**：应用版是否允许受控 FFI/C ABI？是否允许 `unsafe`（受限审计）？是否允许原生扩展/插件？只允许 App SDK/能力令牌是默认。
- **UI/SDK**：与 `Man-ui-application`（应用+编辑器 UI）和系统 UI 的消费关系；Pure 编辑器是否用 Man App。
- **第三方**：官方应用语言=Man App；第三方是否允许非 Man（C ABI/WASM/RZ/VM）？当前保留（D86），但“官方 vs 第三方”叙事需统一。
- **版本/兼容**：Man App 1.0 与 Man System 1.0 的 edition/ABI/迁移；是否共享/独立 release train。
- **GC/宏/应用生态**：Man App 是否引入可选 GC、宏/L10、WebView 等（与 Man System 边界分开；不在系统核心）；当前默认：不引入，后续单独裁决。
- **办公/应用范围**：Man App 首发覆盖哪些办公/关键应用；P-O 办公组件与 Man App 的关系（P-O 已降为炸弹内办公套件）。

## 7. 风险

- **双版本复杂度**：同源但独立 std/ABI/SDK，容易变成两套语言/两套编译器；必须共享前端/IR/工具链，避免 fork；
- **“应用版=系统版加壳”**：应用开发者仍要懂系统原语/unsafe → 失败；
- **生态**：Man App 没有第三方库/应用/文档/人才，可能不如 C ABI/WASM/VM 现实；需 App SDK/样例/迁移；
- **定位冲突**：D86 “Man 系统语言、不强制应用”；现改为“Man App 官方应用语言、第三方仍多语言”；Pure 09/10/11/17/19 需同步，避免文档打架；
- **范围膨胀**：Man App 若吞并 UI/编辑器/办公/游戏/WebView/宏/GC → 变成“全应用平台”，拖死 BOMB；必须 scope；
- **BOMB 延期**：Man App 成为 BOMB 的新增硬依赖；若应用版未成熟，BOMB 不发射（ED-55）；需早启动规范/原型，不能到 BOMB 前才做；
- **第三方信心**：官方应用用 Man App vs 第三方用其他语言，叙事需清楚“Man App 是官方/高性能/深集成首选，不是强制”。

## 8. 下一步

1. 用户确认 §6 的正式名/同源程度/内存模型/官方应用边界；
2. 写 **Man App 1.0 规范**（与 System 共享核心、应用 std/SDK/ABI/沙箱/权限/IPC/包/版本）——**Gate-L 后**起草；不塞进 Gate-L；
3. 在 BOMB-01 清单/三环/Pure/编辑器 DM-APP 同步（本次已先落定位）；
4. 选 1 个最小 Pure 应用（非办公大应用）做 Man App 水平切片，验证 SDK/沙箱/UI/包/调试；
5. 再扩展办公/关键应用/第三方样例；BOMB 前纳入 BOMB-MA/STAB。
