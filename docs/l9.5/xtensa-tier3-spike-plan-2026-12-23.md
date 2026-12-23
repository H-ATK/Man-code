# Xtensa Tier 3 规划与可行性 Spike（D109；2026-12-23）

> **决定（D109）**：Xtensa **纳入规划**，定位 **Tier 3 / 厂商工具链 / 嵌入式-only**，先做可行性 spike；**语言核心零改动；不入 Gate-L/1.0 must；不承诺全部 Xtensa/ESP32**；XT/AT/8/16 仍硬边界。**工程未开始实现**；本文是规划/spike 范围，不宣称支持。

## 1. 为何可纳入（语言层面无冲突）

- Man 核心 target-agnostic：无设备特例/架构关键字/方言；`TargetSpec`+BSP/`compat`；Xtensa 是 **32 位**，与“不支持 8/16、32/64 为主”一致；borrow/Cap/域/ISR/MMIO/no_alloc/RAII 语义不依赖 Xtensa；无 MMU 仅限制其不能做 Pure/完整进程隔离，不是语言冲突。
- D94 已规划 **MIR→C + 厂商 C 工具链** 路径（12 §12.4.4）；Xtensa/ESP32 是 D94 明示的典型候选之一；D109 将其从“默认不做”调整为 **Tier 3 规划/spike**。

## 2. 主要风险/成本（非语言）

1. **LLVM 缺口**：Man 私有 LLVM 23.1.7 无成熟 Xtensa 后端；ESP-IDF 主路径为 Xtensa GCC。**首选路线：MIR→C + 厂商 Xtensa GCC**；备选 LLVM fork（工作量大，不推荐先走）。
2. **C 后端进 TCB**：必须保证 Man 语义不被 C/编译器破坏：溢出/边界检查、`noalias`/借用健全、Drop/RAII、Cap/域检查、ISR/临界区、atomics/fence、`#[no_alloc]`、UB-free 生成 C；需 conformance/差分/负例与审计；性能需逐目标实测，不承诺同 LLVM。
3. **ABI/硬件**：windowed/register-window ABI、寄存器窗口溢出、异常/中断向量、双核、原子指令（如 S32C1I/CAS）、FPU 变体（ESP32/S2/S3/ESP8266 差异）、Flash/PSRAM/ROM 启动、链接脚本、`#[entry]`/`#[naked]`/`#[interrupt]`、`usize=32`/对齐/浮点；C ABI 对接 ESP-IDF/厂商 HAL。
4. **无 MMU/Pure 不适用**：仅嵌入式/MCU/bare-metal 或 RTOS；不做 Pure/页表隔离/动态加载/C++ ABI。
5. **工具链/包**：D53 全自包含 LLVM 在 Xtensa 上可能要改成“Tier 3 用厂商工具链（外部依赖/包更大）”；可复现/离线/版本固定需明确；不假装 Tier 1 自包含。
6. **板卡差异**：ESP32/S2/S3/ESP8266 各不相同；先选 1–2 个，不承诺全部。

## 3. Spike 范围（先做，不先承诺）

- **首选目标**：**ESP32-S3**（Xtensa LX7，双核，USB/GPIO/Wi-Fi；资料多）或 **ESP32**（classic）；后续 S2/ESP8266 另列。**不承诺**所有 Xtensa/ESP32。
- **路线**：复用 D94 **MIR→C**；用 Espressif/xtensa GCC 工具链构建 ELF；`lanc` 驱动生成 C、调用厂商 GCC、链接/烧录；`compat/`/BSP 提供 startup/linker/RTOS/寄存器；不改语言/核心。
- **最小验证（退出条件）**：
  1. **hello/串口输出**（裸机或 ESP-IDF FreeRTOS 任务）——`--run`/QEMU 不适用，真机/串口；
  2. **GPIO/MMIO**：`Cap<Mmio<T>>`、volatile 读写、寄存器映射；
  3. **中断/ISR**：`#[interrupt(N)]` 向量、CriticalSection/共享、无隐藏分配；
  4. **原子/并发**：至少 1 个 atomic/fence/CS 用例（SMP 目标形态按能力）；
  5. **`#[no_alloc]`**、**Drop/RAII**、**溢出/边界检查**在 C 后端保留（负例/反汇编/串口）；
  6. **C ABI/ESP-IDF**：Man 调 C HAL（GPIO/日志等）/C 调 Man；`repr(C)`/`extern "C"`；
  7. **烧录/调试/镜像**：flash/ELF/串口/错误复位；D95 烧录助手可选；
  8. **性能/大小**：hello/GPIO/ISR 的 flash/RAM/耗时对比（vs C），不承诺超越；
  9. **安全/审计**：C 后端生成物/依赖/工具链版本固定；unsafe/MMIO/ISR 审计保留；C 后端 TCB/限制如实记录。
- **退出**：spike 通过 → 提交 D109 后续（是否升级为正式 Tier 3 支持、板卡/工具链清单/验收）；失败/成本过高 → 保持“规划/不承诺”或撤回，不阻塞 1.0/Gate-L。

## 4. 非目标（D109）

- 不是 Gate-L/1.0 must；不因 Xtensa 改语言核心/加关键字/设备特例；不承诺所有 ESP32/ESP8266/Arduino；不承诺 Tier 1/自包含 LLVM；不承诺 LLVM 同性能/同安全（需证据）；不做 Pure/内核页表隔离；不做 8/16。
- 不抢主线/嵌入式先便宜 32 位（Cortex-M0+/M3/M4/M7/M33 + RV32/RV64）资源；spike 排期由用户/主线确认。

## 5. 下一步

- 待用户确认预算/板卡/工具链（ESP-IDF/xtensa GCC 版本、USB/串口、开发板）与排期；**先 spike，后决定支持等级**；结果入 `docs/l9.5/` + 待修/计划；不写“已支持 Xtensa/ESP32”。
