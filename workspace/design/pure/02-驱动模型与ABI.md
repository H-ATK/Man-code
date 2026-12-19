# Pure 02 驱动模型与 ABI（R3 拆分章 · v2）

> **2026-12-14 v2 收口**：按 `pure-v2-决定书.md` §4 把 DriverOps 改为**语言可实现的 v1 形态**（`#[repr(C)]` 版本化函数表 + 枚举分派 + arena/槽位；`&mut dyn` 只做临时借用）；Cap 类型逐个列；新增 W 轨边界；验收带命令/证据；不写工期。
> 状态：D72 严格串行。Gate-L **未过** → Gate-E 阻塞 → **Gate-S 未开始**；本文件定义驱动 ABI 目标，不写实现。
> 上级：`系统设计路径.md` 总纲（驱动模型/W 轨）；Gate 清单：`Man三环Gate清单.md` GS-02。
> 语言基线：**不假设** trait 签名 `Self` 返回、`Box<dyn Trait>`、用户泛型（01 §3）；接口按“当前可表达（✅）/ 需要 Gate-L 项（🟡/⬜）”标注。事实源：`status/manifest.json` + `Man语言设计文档\`（10/12/23/24 章、22 章 GAP）。

## 1. 边界

- 驱动 = Man `.man`/`.mans` 源码；2026-12-19 用户决定直接拆到四个驱动库仓：`Man-driver-core`（HAL/核心）、`Man-driver-common`（便携外设）、`Man-driver-iso`（ISO/Pure 系统驱动，**含 Pure 专用/启动必需驱动**）、`Man-driver-embedded`（嵌入式）；不在语言/UI/应用仓库（ED-51 提前 D57）。
- **Pure 仓库不再拥有驱动实现**：本仓库只保留驱动宿主/DriverOps/ABI 胶水/系统集成/镜像打包；Pure 消费 `Man-driver-iso`（+ common）；BSP 留 ISO/嵌入式/板级项目；不做一驱动一仓库；不建 `Man-driver-pure`。
- 启动必需驱动（console/定时器/中断控制器/早期 UART）留系统树。
- 用户态驱动优先；内核只保留机制（IRQ 路由、DMA 窗口、能力传递）。
- **不承诺内核态厂商驱动**；W 轨通过 VM/直通复用 guest 驱动（§5）。

## 2. DriverOps v1：语言可实现的形态

### 2.1 为什么不是 Rust 式 trait

Rust 式 `trait Driver { fn probe(ctx: &DriverCtx) -> Result<Self, DriverError>; ... }` 依赖三件**未验收**能力：
trait 签名返回 `Self`（⬜）、owned trait object `Box<dyn Driver>`（无 `Box`，⬜）、用户泛型（GL-04b ⬜）。
把这些写进驱动 ABI，等于把 Gate-L 未关闭项变成 Pure 的前置，因此 v1 不使用。

### 2.2 v1 形态：函数表 + 枚举分派 + arena/槽位

- **跨边界数据**：`#[repr(C)]` 版本化结构（§2.3）；字段只用标量/枚举/函数指针/`Cap`——都是语言当前可表达的（函数指针 `fn(T) U` ✅ L9a；`repr(C)` ✅ 默认布局；枚举 ✅）。
- **分派**：枚举 `DriverOp` + `match` 枚举分派（✅），再调用函数表槽（函数指针间接调用 ✅）。
- **实例管理**：固定容量 **arena/槽位**（`DriverTable`），句柄 = `(slot, generation)`；**不使用 `Box` / trait object 所有权**。
- **`&mut dyn Trait`**：只允许**同一地址空间内的临时借用**（调用期借用；不存储、不进 IPC、不跨重启、不跨任务）；语言支持 ✅（D67），但**不进入冻结 ABI**。
- **地址空间边界**：函数表只在**同一地址空间**的“驱动核心 ↔ OS 胶水”之间使用；跨进程/跨任务走 IPC（05 章）+ 能力传递，**不传函数指针**。
- **no-alloc**：probe/start/stop 的分配点必须显式（`Region::try_alloc` 目标 / `#[no_alloc]` 路径）；`handle_irq` 不分配、不阻塞、不 panic；重活丢给用户态 worker。

### 2.3 目标冻结形态（⬜ Gate-S 后按 Gate-L 能力定稿；**不是已实现代码**）

```man
// 目标文件（示例；驱动 ABI/宿主胶水留 Pure）：Pure系统开发/driver-host/abi/driver_abi.man
const DRIVER_ABI_VERSION: u32 = 1;

#[repr(C)]
enum DriverStatus { Ok, NotSupported, Busy, Io, Invalid }

#[repr(C)]
enum DriverOp { Probe, Start, HandleIrq, Stop }

#[repr(C)]
enum IrqResult { Handled, NotMine }

// 驱动实例 = 槽位；由用户态驱动宿主持有（Region/固定池，目标），不分配在内核堆。
#[repr(C)]
struct DriverSlot {
    abi_version: u32,   // 必须 == DRIVER_ABI_VERSION，否则拒载
    struct_size: u32,   // DriverOps 字节数，用于尾部扩展的向后兼容
    generation: u32,    // 槽位复用代际；旧句柄失效
    state: u32,         // DriverState 的数值（枚举值写死）
}

#[repr(C)]
struct DriverOps {
    probe: fn(*mut DriverCtx) DriverStatus,
    start: fn(*mut DriverCtx) DriverStatus,
    handle_irq: fn(*mut DriverCtx, u32) IrqResult,
    stop: fn(*mut DriverCtx) DriverStatus,
}

struct DriverTable {
    // arena 由用户态宿主持有：目标 = Region::try_alloc（GL-08）；
    // 当前 static 只支持 [0u8; N]/整数/bool，所以不要静态结构体数组。
    slots: *mut DriverSlot,
    cap: usize,
    generation: u32,
}
```

规则（含依赖状态）：

| 规则 | 依赖 | 状态 |
|---|---|---|
| 冻结 ABI 结构只允许标量/枚举/`repr(C)` 结构/函数指针/`Cap`；禁止引用/切片/`String`/`Vec`/trait object | GAP-10（FFI/ABI 版本化）、GAP-04 | ⬜ |
| `abi_version` 精确匹配；`struct_size` 允许尾部扩展（只读已知前缀，未知尾部忽略，不猜） | GAP-10 | ⬜ |
| 枚举判别值写死，不依赖声明顺序（C 侧一致需双向互测） | GAP-10 | ⬜ |
| 失败用 `DriverStatus`/`IrqResult` 返回，不 panic；驱动 panic = 进程 abort → 宿主重启 | GAP-06/18 | 🟡（规则已定，重启仅 L5c 演示） |
| `repr(C)` 是默认布局（不是可选属性）；布局唯一源 = `layout_of` | 12 §12.3.4-d | ✅ |
| 版本化结构/回调 ABI 关闭前**不得宣称“驱动 ABI 稳定”** | GAP-10 | ⬜ |

## 3. 能力类型逐个列（Cap / UserPtr）

| 能力 | 语义 | 授予者 / 时机 | 撤销 / 解映射 | 状态 | 依据 |
|---|---|---|---|---|---|
| `Cap<Mmio<T>>` | 一个 MMIO 窗口（地址+长度）；volatile 访问；不可复制/不可伪造 | 设备管理器在 probe 时从平台信息构造 | 撤销即解映射；撤销后访问 = trap/fault（不得 UB） | 🟡 类型 + `cap_mmio_read/write` 已可用；撤销契约未实现 | 10 章、24 §4.4-f；21 章 §78（D57） |
| `Cap<Irq>` | 绑定向量/触发方式/优先级；只收授权中断，不转发未授权中断 | 驱动宿主在 probe 时按设备分配 | 撤销后 handler 不再派发；旧能力使用 = 错误 | ⬜ 目标 | GL-04d / GAP-07 |
| `Cap<DmaWindow>` | 物理连续或 IOMMU 域内的 DMA 窗口；生命周期受驱动 | 宿主按设备 DMA 域分配 | 撤销前必须等在途 DMA 静默（epoch/代际）；在途 DMA = 关闭条件 | ⬜ 目标 | GAP-07；IOMMU 属 Pure 实现 |
| `Cap<PortRange>` | x86 I/O 端口范围；I/O 位图授权 | 宿主/平台在 probe 时授权 | 撤销后端口访问 = #GP | ⬜ 目标（L5c-3 有 I/O 位图机制，但无 `Cap` 类型） | `usermode.rs` |
| `UserPtr<T>` / `UserSlice<T>` | 内核持有的用户地址空间指针；**不可直接解引用**，只能经“校验长度/可访问性 → 拷贝”安全 API | syscall 边界产生 | 任务退出/撤销后使用 = trap/fault | ⬜ 目标（全仓不存在） | GL-04d / GAP-07；24 §4.8-c |
| `Cap<Region>` / 物理页 | 分配器/内存区域能力 | 内核/宿主 | 撤销/回收；`reset` 不返还 OS（Region 语义） | ⬜ 目标 | GL-08 / GAP-20；24 §4.2-g |
| `DeviceInfo`（ACPI/DT） | 只读设备元数据；不直接暴露物理地址 | 平台枚举 | 生命周期 = 设备 | ⬜ 目标 | — |

规则：

- `Cap` **不可复制/不可构造**（`E-CAP-COPY` 有发射点）；构造点（如 `cap_from_mmio`）必须全部进规范与审计（GAP-07）。
- `Cap` 跨上下文默认**既非 `Send` 也非 `Sync`**（23 章 SS-5）；驱动宿主不得把能力共享给别的线程，转移走显式能力转移 API（`Endpoint`，1.x 目标）。
- 撤销语义按 **GL-04d/GAP-07**：撤销 = 取消映射/停止派发 + 旧句柄失效；**撤销后使用 = trap/fault，绝不 UB**。
- IRQ 能力与 DMA 窗口是独立能力，不隐含在 MMIO 能力里。
- 不把 `Cap<Mmio<T>>` 复制/序列化；驱动只拿到授权窗口。

## 4. 生命周期、热插拔、崩溃恢复、版本化

状态机（目标，⬜ Gate-S GS-M3）：

```text
enumerate → probe → start → (irq/dma) → stop → quiesce → revoke → unload
```

| 规则 | 要求 | 状态 / 证据 |
|---|---|---|
| 失败回滚 | probe 失败不得留下映射/IRQ/槽位；每一步失败 = 显式 `DriverStatus`，不 panic | ⬜ |
| 热插拔 | 先停新请求 → 撤销能力 → 等在途 IRQ/DMA 静默（epoch/代际）→ 释放槽位 | ⬜ |
| 崩溃恢复 | 驱动任务崩溃 → 宿主回收槽位/能力 → 重新 probe；内核保留最小设备状态快照；**内核不因单个驱动崩溃而崩** | 🟡 语言侧有“用户任务崩溃 → 内核继续/重启”演示（`user_mode_uart_driver_gets_a_port_capability_and_restarts`）；独立页表/Gate-S 版本 ⬜ |
| 版本化 | `DRIVER_ABI_VERSION` 精确匹配 + `struct_size` 尾部扩展；不匹配 → 显式拒载（目标诊断码 `E-DRIVER-ABI`，未注册，按 18 章流程登记） | ⬜ 依赖 GAP-10 + GAP-09 |
| 槽位复用 | `(slot, generation)` 句柄；代际不匹配 = 旧句柄失效（防 use-after-unload） | ⬜ |
| 错误 vs panic | 驱动返回错误码，不 `panic`；`panic` = 进程 abort → 宿主重启；`handle_irq` 不分配/不阻塞/不 panic | 🟡 规则已定；ISR 语义检查 = GAP-03 ⬜ |

## 5. W 轨边界（Windows 应用兼容）

> W 轨是 Pure **产品目标**（P1–P3，Gate-S 之后），**不是驱动宿主 ABI 的一部分**；定位见 `系统设计路径.md` 总纲与 07 章。

| W 阶段 | 内容 | 与 DriverOps/能力的关系 | 状态 |
|---|---|---|---|
| W0 | Windows VM 安装/启动/常用应用 | VMM = 用户态服务；虚拟设备（VirtIO 等）由 VMM 的用户态设备模型实现（DriverOps 的普通消费者），走 MMIO/IRQ 能力 | ⬜ P1 |
| W1 | 无缝窗口/输入/剪贴板/任务栏集成 | 属 UI/合成器与服务层，**不在驱动 ABI**；不新增 Windows 专有能力 | ⬜ P2 |
| W2 | GPU 直通 + 低延迟显示 | 需要 `Cap<DmaWindow>`/IOMMU 域（GL-04d/GAP-07）+ 设备隔离（ACS）+ GPU reset 质量；3D/游戏走 guest | ⬜ P3 |
| W3（可选） | 用户态 Win32 子集 | 用户态兼容层；**不跑内核态 Windows 驱动（WDM）** | ⬜ P5 |

边界：

- **不承诺**所有 Windows 软件/游戏、原生 3D、WDM、注册表、COM；不承诺反作弊/DRM。
- Pure 不为 W 轨加“Windows 专有”驱动 ABI；W 轨只消费通用能力（MMIO/IRQ/DMA/UserPtr）。
- guest 内驱动由 Windows 自带；Pure 不需要实现厂商内核驱动。

## 6. 覆盖顺序（D58）

P0 GPIO/UART/定时器/中断/I2C/SPI/PWM/ADC → P1 DMA/MMIO/PCI/framebuffer/block/input/network → P2 USB/audio/RTC；P3 WiFi/GPU/camera 不承诺。平台先 x86 QEMU/UEFI，再一个 Cortex-M、一个 SBC。

## 7. 验收（命令 / 产物 / 证据）

| # | 验收项 | 命令 / 产物 | 证据 / 状态 |
|---|---|---|---|
| 1 | 用户态 UART 驱动拿到 **`Cap<Mmio>`** 并输出 | `lanc --boot-image -o boot.img uart.man` + `qemu-system-x86_64 -kernel boot.img -serial stdio` → 串口字节 | ⬜ 目标（L5c-3 是 **I/O 位图端口授权** + ring3 `outb`，**不是** `Cap<Mmio>`；`user_mode_uart_driver_gets_a_port_capability_and_restarts`） |
| 2 | 未授权 MMIO/IRQ 被拒绝（负例） | QEMU 串口断言 + 拒绝路径 | 🟡 未授权端口（COM2）→ #GP → 重启 ✅（`usermode.rs`）；MMIO/IRQ 负例 ⬜ |
| 3 | 驱动崩溃后重启，内核存活 | QEMU 串口标记序列 | 🟡 `user_killed` 五轮演示（同地址空间）；Gate-S 独立页表 ⬜ |
| 4 | 能力撤销后旧句柄失效（`E-CAP-REVOKED`） | 编译期/运行期负例 | ⬜ GL-04d/GAP-07 |
| 5 | DriverOps 版本化拒载 | 构造旧 `abi_version` → 显式错误；负例测试 | ⬜ GAP-10 |
| 6 | IRQ 路径无分配 | `#[no_alloc]` 调用图检查 + `lanc audit unsafe` | 🟡 `#[no_alloc]` ✅（`no_alloc_attribute_is_enforced`）；ISR 语义 ⬜ GAP-03 |
| 7 | 热插拔：设备移除 → 能力撤销 → 槽位释放 | QEMU device hotplug + 串口断言 | ⬜ |
| 8 | （P 门，不在 Gate-S）W0：Windows VM 安装/启动 | VMM + Windows 镜像，可复现验收 + 支持列表 | ⬜ P1 |

> 验收口径：**缺命令/产物/证据的项不得标过**；语言能力未关闭时，相关项只能停在 ⬜/🟡（如撤销、UserPtr、`Send`/`Sync`）。
