# 海思 Hi3322V（HiDiTing/Hi3322V100）Man 语言支持可行性调研（2027-01-01）

> 用户提问：“有个叫海思的芯片商要出一个新的芯片，会把 GPU、NPU 等集成到一个嵌入式芯片。查一下 Man 语言能不能支持。”
> 假设：指的是 **2026-12-26 上海海思开发者大会发布的 Hi3322V / Hi3322V100**（SDK/模组文档称 Hi3322；配套 HiDiTing/谛听平台）。若不是这款，请给型号/链接再核。
> 性质：只做资料核实与可行性评估；**不改变 Gate-L / 1.0 / 嵌入式通用内核 K0–K3 现行范围**，不写实现、不新增 Gate。
> **状态（D511，2027-01-01 13:0x）**：用户决定“先不管，先把 1.0 做出来再说”——**Hi3322V 搁置为参考资料，不排期、不投入、不联系厂商、不做 BSP/目标/实现**；待 1.0 完成后再由用户决定是否重启评估。

## 0. 结论（先看）

| 层次 | 现在能否支持 | 判断 |
|---|---|---|
| Man 语言本身（语法/类型/无 GC/RAII/C ABI/裸机模型） | 架构中立，原则上适配 | 不需要为这颗芯片改语言核心；但需要目标 profile/BSP/运行时与驱动适配 |
| Hi3322V MCPU（RISC-V 32 位裸机/RTOS） | **当前不能直接用；可从零做移植** | MCPU 是 rv32imfdc + 自定义扩展 + ilp32d、无 A；Man 目前只有 `riscv32imac` Tier-2（仅 QEMU smoke），缺目标/ABI/BSP/工具链验证 |
| GPU（自研 2.5D 图形引擎） | **当前不支持原生编程** | 厂商闭源图形库/UIKit；无公开通用 GPU 编程/驱动接口；Man 嵌入式 UI 尚未实现，只能后续经厂商 C ABI 调用 |
| NPU（达芬奇 Nano，50 GOPS INT8） | **当前不支持原生编程/模型部署** | 厂商闭源 AscendCL 风格 7 库 + CANN/HiSpark.AI 工具链；Man 无 NPU runtime/模型 IR；Pure 的 NPU/GPU 设计不适用于这颗嵌入式芯片且 Pure 已搁置 |
| 音频 DSP / 星闪 2.0 / 蓝牙 6.0 / Cat1 / GNSS | **当前不支持原生实现** | 协议栈/音频 DSP 以闭源 `.a` 与 BCPU/DSP 固件交付；只能走厂商 SDK C API，或等未来单独适配 |
| 作为 Man 应用层跑在厂商 LiteOS/OpenHarmony 上 | 理论可行，**未实现/未验证** | Man 编成 C ABI 静态库/对象，嵌入厂商原生工程；但依赖 Man C ABI/FFI 成熟、目标 ABI 对齐、厂商 SDK 许可与支持；当前 Gate-L 未过 |
| 取代厂商 LiteOS/OpenHarmony 跑 Man 嵌入式内核 | 远期候选，**不建议首期** | SDK 有 non_os/裸机线，但 GPU/NPU/无线等中间件依赖厂商 OS；裸机下这些卖点能力基本不可用；需厂商支持 |

**一句话**：**Hi3322V 可以做 Man 的“CPU 基础支持 + 厂商 GPU/NPU/无线适配”候选平台，但不是靠 Man 语言本身就能自动支持；GPU/NPU 的卖点不是 Man 原生能力，而是厂商闭源 IP + SDK。当前不建议把它塞进 K1/K2。**

## 1. Hi3322V 事实核实（2026-12-26 发布）

### 1.1 芯片与模组
- 上海海思在 2026 上海海思开发者大会（武汉）发布 **Hi3322V / Hi3322V100**，面向轻智能终端；价格 **不到 2 美元**（约 13.4 元）；目标：智能手表、带屏 AI 音箱、桌面日历屏、家电小屏、两轮车中控。
- CPU：**RISC-V LINX 双核**——MCPU 266MHz（应用/主业务）+ BCPU 64MHz（连接/低功耗待机）；MCPU 可深度休眠，BCPU 维持无线连接。
- GPU：自研仿 3D/2.5D 图形引擎，矢量绘制、8× 抗锯齿、多图层合成、高斯模糊、JPEG/H.264 解码、60fps 动效；显示 MIPI-DSI/QSPI，最高约 600×600 / 640×480。
- NPU：达芬奇 Nano 架构，200MHz，**INT8 50 GOPS**；关键词检测 1.1ms；已适配图像/关键词/声纹等 8 类 26 款模型，接入昇腾 CANN 生态。
- 音频：HiFi3 DSP、Audio ADC/DAC、降噪/回声消除/多路拾音、硬件语音唤醒；支持 MP3/AAC/FLAC/Opus 等。
- 无线/定位：星闪 2.0（SLE，16Mbps 双向、测距）、蓝牙 6.0 双模；HiDiTing 模组另配 Hi2131 Cat1（LTE Cat1）与 GNSS（Hi2827，媒体/官网有 Hi2871 系列口径差异）。
- 存储：**SRAM 2.3MB**（显示/DSP/APP 灵活分配）+ **PSRAM 16MB OPIx16 @200MHz**；支持 Nor/Nand Flash、eMMC、SDIO。
- 外围：GPIO 70、UART×2、I2C×4、SPI、I2S/TDM、USB2.0、CAN、ADC/DAC、PWM、DVP 摄像头等；封装 5.9×7.4mm TFBGA（另有模组 23×18.3×2mm）。
- 安全：TEE（SeLiteOS）、安全启动/升级/存储、AES/SM4/RSA/ECC/SM2/SHA2/SM3、真随机数。

### 1.2 软件与工具链（官方 SDK + 社区核实）
- 系统：默认 **LiteOS**，支持 **OpenHarmony**；官方规格写多内核（LiteOS/FreeRTOS/RT-Thread/裸机），但社区对 `HiSpark/hs-fbb` 的目录/Kconfig/构建目标核查发现：SDK **实际只有 LiteOS / SeLiteOS(TEE) / non_os(裸机)**；FreeRTOS/RT-Thread 无落地代码。
- SDK：**HiSpark/hs-fbb**（GitCode，2026-08 首个正式 tag `tag_V26.08.1`，含社区固件、文档、示例、工具）；提供 Native C/C++ 与 OpenHarmony JS 双通道；配套开发板 **Sunniwell HiDiTing DevBoard V1.1**（1.43" QSPI 圆屏或 5" MIPI 方屏，可选 USB 摄像头）。
- 构建：`fbb` CLI（开源 Apache-2.0）封装 CMake+Ninja+Kconfig；可脱离 fbb 用 `python3 build.py <target>` 直驱。
- 编译器：**毕昇 LLVM 15.0.4 fork**（二进制分发；许可 Apache-2.0 WITH LLVM-exception；无源码）；MCPU 统一 `-march=rv32imfdcb0p92xlinxma_xlinxmb_xlinxmc_xlinxmd -mabi=ilp32d`；BCPU/DSP 固件不在社区 SDK 构建。
- 头文件：外设/OSAL/中间件 C 头完整随 SDK 分发（含 NPU/GPU/蓝牙/星闪/图形等公开头）；**绑定了闭源 `.a`**。
- 闭源边界（社区枚举）：无线宿主栈（蓝牙 10 库+星闪等）、NPU（AscendCL 风格 7 库）、音视频/GPU（libvdec/libvenc/libgfx_rm 等）、IMS/VoLTE/msg_center 基础库、BCPU/DSP 固件；开源侧包括外设驱动、内核/OSAL、OH 适配、UIKit 主体、媒体框架大部分等。`src/` 下 12 个目录按 Apache-2.0；docs/samples/vendor 是否在许可枚举内存在灰区，闭源 `.a` 的再分发/商务条款需向海思确认。

## 2. Man 当前相关能力（本地事实）

- **目标矩阵**：Tier 1 x86_64/aarch64/riscv64；Tier 2 含 `riscv32imac-unknown-none-elf`、thumbv8m、UEFI、wasm32。**riscv32 现状仅交叉 QEMU 实跑 smoke，无性能门/完整验收**；CLI 无 target 白名单、`DATALAYOUT` 硬编码 x86_64（GAP-16）——目标/ABI 本身还有欠账（`设计文档/02`、`12`、`docs/l0/04-target-abi.md`、`22` GAP-16）。
- **C ABI/FFI**：`extern "C"`/`repr(C)` 已实现，但定位是“只做最小互操作，复杂 C 库写 wrapper；不做 C++ ABI”；BSP/固件/厂商 SDK 明确用 C 语言、以 C ABI 包一层（`02` §6.3）。这为将来调厂商 SDK 留了制度接口，但目前未验证 Hi3322/Bisheng/ilp32d。
- **嵌入式内核 K0–K3**：目前只是方向定稿，**未建仓、未实现**；K1 = QEMU riscv32 virt + STM32F407G-DISC1；K2 = ESP32-C6-DevKitC-1（RV32IMAC）+ I2C/SPI；范围是调度/中断/同步/时间/静态内存/UART/GPIO/定时器（K2 加 I2C/SPI），**不含 GPU/NPU/音频 DSP/无线/显示/OpenHarmony**；四驱动库、嵌入式 UI 都在 Gate-E 之后，未实现。
- **Pure 的 NPU/GPU 设计**（`25-NPU、GPU与加速器设计.md`）面向 Pure 用户态/PCIe 加速卡（如 Atlas 300I），且 Pure 最后阶段/已搁置；**不能拿来声称支持 Hi3322V 的集成 GPU/NPU**。
- **当前门况**：Gate-L NOT_PASSED；1.0 未完成；编辑器/驱动/嵌入式内核均未开工。按 D505 顺序须先语言→编辑器→四驱动库→嵌入式内核→Pure；**现在不具备给 Hi3322V 做正式支持的前置条件**。

## 3. 逐项可行性

### 3.1 MCPU（Man 在 Hi3322V 上运行）— 可做，但需新增目标档与 BSP
需要（按工作量）：
1. **新目标/ABI档**：`rv32imfdc` + `ilp32d`（硬双精度浮点 ABI），**不生成 A 扩展（AMO）**，不支持/不使用 `b0p92` 与 `xlinxm*` 自定义扩展；现 Man 的 `riscv32imac-unknown-none-elf` 是带 A 的档，不能直接假定兼容。需核对 Man 的 LLVM 后端/ABI（data layout、F/D 传参、结构体/回调/对齐）并按 Hi3322 做 ABI 测试。
2. **无 A 单核并发模型**：公开证据（编译 march 无 A、毕昇 multilib 无 A、闭源 `.a` 零 AMO、LiteOS 关中断原子、单核非 SMP）指向 MCPU **无 A 扩展**；Man 的原子/`Arc`/并发原语若依赖 AMO，在 Hi3322 上必须降级为单核关中断/软件原子，或在嵌入式内核里规定单核模型；这部分与 Man 23 章/GL-04c 的并发模型要对齐（嵌入式内核不是 SMP）。
3. **工具链/链接**：毕昇 LLVM 15 fork 与 Man 编译器所用 LLVM 版本可能不同；跨工具链链接可能与社区 Rust 调研遇到的 `.riscv.attributes` 版本号/重定位不兼容类似，需要 proto 验证（可参考 D94 MIR→C 路径，用毕昇编译 C，但需验证安全属性/TB 与性能）。vendor `.a` 的 C ABI 对齐、ilp32d 浮点边界必须实测。
4. **BSP/启动/驱动**：内存 map（2.3MB SRAM/16MB PSRAM）、启动/签名/安全启动、时钟/PMU/低功耗、UART/I2C/SPI/GPIO/定时器/中断、Flash/eMMC、MIPI/QSPI 屏、probe/烧录（D95）；厂商 SDK 的 `non_os` 线是否允许/支持第三方 RTOS/裸机、是否需签名/授权，需向海思确认。
5. **内存/运行时**：2.3MB SRAM 对 Man 的 freestanding/runtime 是可行级别（无 GC/RTTI），但需实测定足迹、栈、静态内存；不会把 Pure 的组件搬上去。
6. **系统路线选择**：如果由 Man 嵌入式内核算 OS，GPU/NPU/无线等中间件在裸机下基本用不了；若只为 CPU 控制/小屏基础显示，可做 CPU-only 移植。要完整发挥 Hi3322V 卖点，现实是走“厂商 LiteOS/OpenHarmony + Man C ABI 库”的路线。

### 3.2 GPU/NPU/音频/无线 — Man 原生不支持，只能厂商 SDK 适配
- **GPU**：2.5D 图形引擎是厂商私有 IP；有 UIKit/MinUI/图形工具，**没有公开的通用 GPU 编程接口/驱动源码**；Man 没有图形/UI 后端与嵌入式 UI 实现（仅设计），也没有 2.5D 图形 API。Man 只能把绘图/动效交给厂商 UIKit/C API，或由厂商提供 C 接口后做适配层；不可能用 Man 直接写“GPU 内核/驱动”。
- **NPU**：AscendCL 风格闭源 7 库 + CANN/昇腾工具链；Man 无 NPU runtime、模型 IR、量化/转换/部署工具；要跑模型只能由厂商工具转换并用 C API 调用（或未来做 FFI 包装）；这等于“Man 调厂商 NPU”，不是“Man 支持 NPU”。Pure 的 NPU/GPU 设计/轨道不解决此问题（且搁置）。
- **音频 DSP**：HiFi3 DSP 固件闭源；Man 只能调用厂商音频/算法 API；不能编写 DSP 固件或替代 3A/唤醒算法。
- **无线/蜂窝/GNSS**：星闪/BT 协议栈闭源 `.a`，Cat1/GNSS 在模组套片；Man 不实现这些协议栈，也不在 K1–K3 计划；只能调用厂商 SDK。
- **UI**：Man 嵌入式 UI 库目前仅设计（post-Gate-E），且以 Canvas/DisplayList 为抽象；想用 Hi3322V 2.5D GPU，必须对接厂商图形/UIKit 后端，属于额外适配，不在当前范围。
- **许可/闭源**：厂商闭源 `.a` 与固件不受 Man MITNC 覆盖，再分发/商用需海思许可；Man 的开源承诺不能延伸为“Hi3322V GPU/NPU 驱动开源”；对外要如实写“通过厂商 SDK 有限集成”。

## 4. 推荐做法（不改现有路线）
1. **现在**：只登记为**候选评估平台**；不改 Gate-L/1.0/K1/K2/四驱动库/嵌入式内核范围；不写实现、不宣称支持。可购买 HiDiTing 开发板/申请 SDK，先做 1–2 天纸面/工具链验证（不需要代码进入主仓）。
2. **优先级**：仍按现行路线 Gate-L → Gate-E → 四驱动库 → 嵌入式内核 K0–K3；**K2 的 ESP32-C6（RV32IMAC）先跑通**，它是 Man 现有 RISC-V 目标的自然延伸；Hi3322V 最早作为 **K3/社区候选板卡**或 **独立 vendor-SDK 试点**，需用户明确批准后才改 K0–K3 计划。
3. **分阶段试点（若做）**：
   - **阶段 A（CPU-only）**：新 `riscv32imfdc/ilp32d` 目标档 + 无 A 单核原子策略 + 最小 BSP（启动/串口/GPIO/I2C/SPI/定时器）；跑通 Man “Hello/GPIO/UART/调度” demo；不碰 GPU/NPU。
   - **阶段 B（厂商 SDK C ABI 适配）**：在厂商 LiteOS/OpenHarmony 工程中，把 Man 编译产物作为 C ABI 静态库/对象接入；调厂商 C API 做显示、GPU、NPU、音频、无线；用厂商 CANN/HiSpark.AI 做模型转换；Man 只负责安全应用逻辑/控制/驱动胶水；明确“厂商闭源不进 Man 开源仓/TB 边界”。
   - **阶段 C（可选）**：Man 嵌入式 UI 的显示/图形 backend 对接厂商 UIKit/2.5D GPU；若厂商不开放低层接口，只能停在厂商控件/API 层。
4. **不要做的事**：不从零写 GPU/NPU/无线驱动或固件；不承诺 GPU/NPU 开源；不把 Hi3322V 塞进 K1/K2；不为它改语言核心/语法；不在 Gate-L 未过时开实现；不把它当 Pure 目标（Pure 最后/搁置，且不是 PC 平台）。

## 5. 向海思/官方需确认的问题
1. MCPU 是否确认无 A 扩展、单核；硬浮点 ilp32d ABI 与 `b0p92`/`xlinxm*` 是否必须（Man 可不用自定义扩展）；BCPU/DSP 固件接口/文档是否向第三方开放。
2. 是否允许/支持第三方裸机/RTOS（`non_os` 目标是否正式可交付）；是否必须 OpenHarmony/LiteOS；安全启动/签名是否限制自制固件；开发板/SDK/量产与商务条件。
3. GPU/NPU/音频/无线 C API 头文件、闭源 `.a` 的许可与再分发条款；CANN/HiSpark.AI 模型工具与 NPU runtime 的授权；GPU 是否有低层图形/显示接口，是否只能 UIKit。
4. SDK 中对第三方语言（Rust/Man 等）的官方态度；是否允许将闭源库链接进第三方工具链产物；是否有 C ABI 兼容性/ABI 版本承诺。
5. 价格/交期/开发板渠道；Hi3322V 与 HI3322V100/HiDiTing V100/W620 的正式对应关系（媒体与官网命名有差异）。

## 6. 来源
- 官方 SDK/规格：HiSpark/hs-fbb HiDiTingV100 Overview（主要规格/软件平台）：https://raw.gitcode.com/HiSpark/hs-fbb/raw/master/docs/zh-CN/HiDiTingV100/overview/README.md
- 官方文档：HiDiTing 架构说明：http://docs.hisilicon.com/projects/hs-fbb/master/HiDiTingV100/overall-architecture/%E4%BB%A3%E7%A0%81%E6%A1%86%E6%9E%B6%E8%AF%B4%E6%98%8E.html
- 官方产品页（转引）：https://www.hisilicon.com/cn/products/connectivity/smartphone-wearable/smartwatch/hi3322v100
- 发布会/规格报道：IT168 https://m.it168.com/article_6968811.html ；快科技/网易 https://www.163.com/dy/article/LF3UO4JC0511CPVM.html ；智东西 https://zhidx.com/p/624355.html ；IT时代网 https://www.itsdw.cn/news/65451.html
- 技术分析（第三方，供参考）：RISC-V Linux Review https://riscvlinux.com/hisilicon-hi3322v100-risc-v-wearables-zh/ ；社区 hiditing-rs 调研 https://raw.gitcode.com/liuxuezhi/hiditing-rs/raw/main/docs/research/hiditing-solution.md 、comparison.md 、p1-std-feasibility.md （2026-08-29；含 ISA/ABI、闭源边界、工具链、Rust 链接实验；非海思官方）
- 本次假设为 Hi3322V；若用户指其他海思新芯片，以型号/官方页为准重新评估。
