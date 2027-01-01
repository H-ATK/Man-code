# Man 嵌入式通用内核（方向已定，D501/D503/D505）

> **状态**：方向与首期口径已定（D501 提出、D503 批准方向/路线、**D505 用户 12:05 授权 Lead 定稿**）；K0 阶段再细化 API/ABI 等设计细节。**未开始实现、未建仓、未进入当前 Gate-L/1.0 语言设计清单**；不写代码、不改变当前 Gate-L 主环。**计划仓库 `Man-embedded-kernel`、本地目录 `Man嵌入式内核`（K0 时建仓，不早于四驱动库完成）**。
>
> **用户想法（D501）**：等语言、编辑器、驱动库弄完后，先写一个**嵌入式通用内核**，并**开源**，以吸引嵌入式圈子的人愿意尝试 Man 语言。
>
> **关联**：语言 19 §5.329（D505）/§5.327（D503）/§5.325（D501）、D497（语言→编辑器→驱动库）、D500（Gate-E 两级验收/GE-04 改库 dogfood）、D58（x86 QEMU → Cortex-M → SBC）、D94（兼容批次）、D108/D109（嵌入式/独立生态）、驱动库规划 `驱动核心库/docs/驱动库-开发规划清单.md`、嵌入式 UI `embedded系统ui库`。

## 0. 已定口径（D501/D503/D505/D507）

1. **顺序**：语言（Gate-L）→ 编辑器（Gate-E）→ 四驱动库 → **嵌入式通用内核（K0–K3）** → **Pure（最后阶段，当前搁置）**；**Man-App 暂搁置**；BOMB-01 在 Pure 完成后；**不新增 Gate**。
2. **名称/仓库**：**Man 嵌入式通用内核（Man Embedded Kernel）**；计划仓库 `Man-embedded-kernel`、本地目录 `Man嵌入式内核`；**K0 时才建仓**（不早于四驱动库完成）；当前不建仓、不写实现。
3. **仓库可见性（D507）**：内核属非 Pure，**建仓时即公开**（MITNC-1.0，可商用+公开源码；反 Anthropic/Claude；非 OSI）；当前未建仓。
4. **里程碑**：**K0–K3 为嵌入式通用内核里程碑（不是 Gate）**，正式登记在语言 17 路线图/Gate 清单；K0 只做设计，K1 才做最小实现。
5. **首期目标**：**K1 = QEMU riscv32 virt + STM32F407G-DISC1（Cortex-M4F，thumbv7em，板载 ST-LINK）**；**K2 = ESP32-C6-DevKitC-1（RISC-V RV32IMAC）+ I2C/SPI 等外设扩展**；Xtensa（ESP32/S2/S3）仍 Tier 3 后置。不做 POSIX/Linux、网络栈、完整文件系统、桌面、完整 MMU 微内核。
6. **许可（D505）**：**除 Pure 外全部 MITNC-1.0**——内核/示例/工具沿用 **MITNC-1.0（MIT + NO CLAUDE；可商用、公开源码；排除 Anthropic/Claude 及其关联方与 AI；source-available，非 OSI）**。**Man-App 也 MITNC-1.0**。**Pure 恢复时源码公开但禁止商用**，计划 **PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款**的单独许可（具体文本恢复前定稿；当前不改 Pure LICENSE）；对外不要称 OSI 开源。
7. **开源/发布时点**：**K1 后公开源码、示例、移植指南（MITNC-1.0）**；**二进制/alpha/正式 Release 仍不发布**，直到 1.0 全清单 + 全部门/全测试验收通过 + 用户明确批准（当前“不发布”红线不变）。
8. **1.0/BOMB 归属**：作为 **1.0/BOMB 嵌入式主产品线之一**，不新增 Gate；BOMB-01 仍在 Pure 完成后。
9. **与 Pure/Man-App 边界**：独立嵌入式产品线、非 Pure 克隆；复用 `Man-driver-common`/`Man-driver-embedded`、PlatformSpec、C ABI、可选嵌入式 UI；不做 Pure 内核/syscall/MMU/FS；Pure 恢复时再由用户决定是否复用内核便携组件；当前不写实现、不改 Pure/Man-App 设计范围。

## 1. 一句话

做一个**小而完整、可跑在真实板卡上、公开源码、能被嵌入式开发者一天内跑通**的 Man 嵌入式通用内核；它是 Man 进入嵌入式圈子的**产品楔子**，不是又一个庞大的 Pure 桌面系统。

## 2. 定位与边界

- **独立嵌入式产品线**：不并入 Pure 桌面微内核，不复制 Pure；复用四驱动库（以 `Man-driver-common`/`Man-driver-embedded` 为主）、PlatformSpec、C ABI、可选嵌入式 UI、D95 烧录链。
- **首期是“内核 + BSP + 驱动 + 示例 + 文档”**，不是“半个 Linux”：不做 POSIX/Linux 兼容、网络栈、完整文件系统、桌面、动态加载、完整 MMU 微内核、应用商店。
- **必须由 Man 写核心**；允许 C/asm 只留在 BSP/启动/厂商 SDK 边界（与全项目规则一致）。
- **与 Pure 的关系（D505）**：嵌入式独立轨道，**先于 Pure**（Pure 最后阶段、当前搁置）；Man-App 暂搁置；不改 Pure 设计内容，不写 Pure/Man-App 实现。
- **纳入 1.0/BOMB-01**：作为 1.0/BOMB 嵌入式主产品线之一，K0–K3 为里程碑；BOMB-01 位于 Pure 完成后；不破坏“不发布/不带病”红线。

## 3. 首期（MVP）范围

1. **K1 目标**：QEMU **riscv32 virt**（CI/仿真）+ **STM32F407G-DISC1**（Cortex-M4F、1MB Flash/192KB RAM、板载 ST-LINK）最小闭环；K2 增加 **ESP32-C6-DevKitC-1**（RISC-V RV32IMAC）与 I2C/SPI 等；不同时铺 Xtensa、多个 SBC、全部外设。
2. **内核能力（最小闭环）**：可抢占优先级调度（含空闲任务）、tickless/时间、中断与临界区、任务/信号量/互斥量/消息队列/事件、软件定时器、静态内存/无隐藏分配、确定性延迟、可配置栈/溢出检测；MPU/栈保护作为后续安全项，不首期承诺。
3. **驱动与硬件**：复用四驱动库 portable core/common；先做 UART/GPIO/定时器/中断/时钟，再 I2C/SPI/PWM/ADC；BSP/板级初始化不塞进驱动库；启动必需驱动按 iso/embedded 归属处理。
4. **C ABI 与生态**：给 C 调用/被 C 调用留清晰 ABI；提供 C 驱动/既有项目的接入口；避免要求用户重写所有 BSP。
5. **工具链体验**：Man 编辑器模板 + 一条命令构建/QEMU 运行/烧录；提供 Man 工程模板、示例、移植指南、错误诊断；支持离线/可复现安装。
6. **安全/可预测**：无 GC、无异常/RTTI、无隐藏分配；显式 `unsafe`/MMIO/Cap 边界；ISR 规则；不夸大“绝对安全”；给出内存/中断延迟数据。

## 4. 开源与吸引力

- **先有可跑 demo，再谈社区**：跑马灯、串口 shell/日志、任务调度、定时器、I2C 传感器、QEMU 演示；每个 demo 一条命令可复现。
- **示例和文档与内核同等重要**：中文 + 英文 README、5 分钟上手、移植到新板指南、从 FreeRTOS/裸机迁移说明、已知限制、路线图。
- **不要先做“大而全的 RTOS”**：对标 Zephyr/FreeRTOS 的功能数量会输；以 **Man 语言的安全性/可预测性 + 编辑器一键体验 + 驱动库复用** 为差异点。
- **社区入口**：公开仓库、Issue/Discussion、贡献指南、可复现 CI、演示视频/GIF；K1 后公开源码/示例/移植指南，**不发布二进制/alpha/正式 Release**（直到 1.0 全清单+全门+用户明确批准）。
- **许可证（D505 已定）**：内核/示例/工具沿用 **MITNC-1.0**（可商用、公开源码；排除 Anthropic/Claude；source-available、非 OSI）。对外表述用“公开源码、可商用（MITNC-1.0，反 Anthropic/Claude）”，不要称 OSI 开源；若未来要 OSI 开源，必须去掉反 Anthropic 条款，需用户另定。**Pure 恢复时源码公开但禁止商用**，不得沿用 MITNC，单独许可计划见 §0.5；**Man-App 为 MITNC-1.0**。

## 5. 里程碑（K0–K3；已登记，不设新 Gate）

- **K0（方向/契约；四驱动库完成后才启动）**：建仓 `Man-embedded-kernel`、冻结命名/首期板卡、许可与贡献流程、内核 API/ABI 草案、移植指南、示例清单、驱动复用矩阵；**只做设计，不写实现**。
- **K1（QEMU riscv32 virt + STM32F407G-DISC1 最小闭环）**：调度/中断/时间/同步/静态内存、UART/GPIO/定时器、示例、QEMU 测试、基础足迹/延迟数据；编辑器/驱动库集成验证；**K1 后公开源码/示例/移植指南**。
- **K2（ESP32-C6-DevKitC-1 + 外设扩展）**：第二目标/板卡、I2C/SPI 等、更多 BSP；文档/CI/公开 demo；再评估发布节奏（仍不自行发布）。
- **K3（社区/生态）**：贡献流程、教程、社区板卡；版本节奏由用户决定。

> K0–K3 不是新 Gate；已作为 1.0/BOMB 嵌入式主产品线里程碑登记（语言 17 / Gate 清单 / 本文件）；不改变 Gate-L→Gate-E→四驱动库→嵌入式内核→Pure 主顺序。

## 6. K0 阶段设计待办（不改变已定项）

1. 内核 API/ABI、内存/ISR 规则、栈溢出/MPU 是否纳入 K1 后安全项。
2. 与四驱动库/PlatformSpec/可选嵌入式 UI 的接口和测试分工；BSP/板级模板。
3. K1/K2 具体 demo、CI 矩阵、足迹/延迟预算与可复现脚本。
4. 贡献指南/社区治理/中英文文档结构。
5. Pure 非商用许可具体文本（Pure 恢复前定稿并替换 LICENSE；当前不改 Pure LICENSE）。
6. 二进制/alpha/正式 Release 的时点（默认仍不发布；需用户明确批准才可破例）。

> 本文件的方向/首期板卡/名称/许可/时点已由 D505 定稿；未开始实现、未建仓，不改变当前 Gate-L/1.0；K0 设计细节可在四驱动库完成后细化。
