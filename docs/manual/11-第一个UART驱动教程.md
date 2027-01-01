# 11. 第一个 UART 驱动教程（x86 freestanding / QEMU）

> 状态：🟡 **参考手册草稿 v0.1（2027-01-01；GL-05 未关闭）**。✅/🟡/⬜ 同 `01` 章。教程正文：`00-零基础教程.md` §11（含 11.0 零基础硬件说明、11.3 Cap/MMIO、11.4 下一步）；可运行示例：`examples/qemu/`；自动验证：`scripts/manual-qemu-verify.ps1`（QEMU 8/8；证据 `docs/l9.5/gl-05-qemu-verify-2026-12-22.json`）。**QEMU x86_64 目标机 ≠ 真机/arm64/干净 VM/Linux**；真机/干净 VM 仍未做（ENV_BLOCKED）。

## 11.1 目标与前置

- 目标：不依赖 libc/CRT，在 QEMU（x86_64）里让裸机程序向 COM1（I/O 端口 `0x3F8`）写出 `M`；串口预期 **`BLM`**（`BL` 是 32 位引导加载器输出，`M` 是你的程序）。
- 前置：已构建的 `lanc`（仓库开发版/内部候选；**无正式发布/安装包**）；`qemu-system-x86_64`（本机在 `C:\Program Files\qemu`，路径按机器）；一个空目录/工程。无需真实硬件、无需联网下载。
- 概念：CPU 执行指令；内存是一排格子；MMIO 是设备寄存器；x86 另有 I/O 端口；串口/COM1 是裸机最常用输出；`#[entry]` 指定入口；`#[panic_handler]` 是 panic 链接契约；`asm!` 直接写指令；裸机入口用 `loop { }` 停住（完整零基础解释见教程 §11.0）。

## 11.2 从空目录到串口输出（`lanc new` 流程；已实测 `BLM`）

```text
lanc new qdemo                       # 生成 qdemo/{mans.toml, mans.lock, src/main.man}
# 把 examples/qemu/uart.man 的内容覆盖到 qdemo/src/main.man
cd qdemo
lanc build --freestanding            # 生成 target/qdemo.elf（启动镜像）
qemu-system-x86_64 -kernel target/qdemo.elf -m 128 -serial file:serial.txt -display none -no-reboot
# 串口文件 serial.txt 内容：BLM
```

- `lanc new` 默认生成宿主模板；QEMU 示例需替换 `src/main.man` 为 `#[entry]` freestanding 程序，再用 `lanc build --freestanding`。
- `lanc run` 是“构建并执行宿主产物”，**不用于** `-kernel` 启动；QEMU 用 `-kernel`。
- 也可以单文件直接出镜像（等价路径）：`lanc --boot-image -o uart.elf examples/qemu/uart.man`；再 `qemu-system-x86_64 -kernel uart.elf -serial stdio -display none -no-reboot` → 终端看到 `BLM`。
- 说明：`--kernel-only` 只出内核 ELF（不套加载器，嵌入/检查用）；默认 `--freestanding` 产可启动镜像（含 32 位加载器）；`--image-base` 可改加载地址（按 22 章/实现）。
- 没有 QEMU 时只能编译验证，**不能声称“已启动”**；不同机器 QEMU 路径不同。

## 11.3 代码 `uart.man`（`examples/qemu/uart.man`，与教程 §11.1 一致）

```text
#[entry]
fn _start() ! {
    uart_put()
    loop { }
}

fn uart_put() {
    // COM1 = 0x3F8；端口号超出 imm8，先放进 %dx
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x4D, %al") }   // 0x4D = 'M'
    unsafe { asm!("outb %al, %dx") }
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}
```

逐行解释：

| 行 | 含义 |
|---|---|
| `#[entry]` | 指定镜像入口（链接/加载）；入口由它和链接脚本决定，不是 libc 的 `main` |
| `fn _start() !` | 入口永不返回；`loop { }` 停住 CPU（裸机没有 OS 帮你退出） |
| `uart_put()` | 自定义函数；无返回类型即 `()` |
| `unsafe { asm!("movw $$0x3F8, %dx") }` | `asm!` 必须 `unsafe`；把 16 位端口号 `0x3F8` 放进 `%dx`；`$$` 是内联汇编里字面量 `$`（`$` 本身是操作数占位符） |
| `movb $$0x4D, %al` | 把字符 `'M'`（ASCII 0x4D）放进 `%al` |
| `outb %al, %dx` | x86 端口输出：向 COM1 数据端口写一个字节 |
| `#[panic_handler]` | 裸机/内核 panic 链接契约；失败时停住；不是 C 头文件、不是 import |

- 改输出字符：把 `0x4D` 换成其他 ASCII 码（如 `0x4F`='O'、`0x4B`='K'）；`examples/qemu/asm.man` 演示输出 3 个字符 `ASM`（`BLASM`）。进阶：循环输出字符串用 `while` + `asm!`（注意寄存器/端口约束）。
- 为什么没有 `main`/libc：freestanding 程序不链接 C 运行库；入口由 `#[entry]`/链接脚本决定；QEMU `-kernel` 按约定加载镜像。
- 这条链路已由 `scripts/manual-qemu-verify.ps1` 在 QEMU x86_64 实测（`new_flow` + `uart.man` 等 8/8；见 §11.6）；**本轮 D514 不重跑 QEMU**。

## 11.4 进一步：`Cap<Mmio<u32>>`（QEMU 已实测 `BLBV`）

- 用能力而不是裸地址访问“寄存器”（示例用局部变量地址演示状态机）：`cap_from_mmio(addr)` → `cap_mmio_read`/`cap_mmio_write` → `cap_derive(&parent, true, false, 0usize, 4usize)` 只读子窗 → 子读 → `cap_valid(&child)` → `cap_revoke(parent)` → 子失效；成功输出 `V` → 串口 `BLBV`（失败 `X`）。完整代码在教程 §11.3 / `examples/qemu/cap_mmio.man`；机制与边界见 `07` 章。
- 要点：`cap_from_mmio`/读写/derive/revoke 必须 `unsafe`；`cap_mmio_read/write` 用 place 形式（`cap_mmio_read(parent, 0usize)`，不要 `*cap`）；`cap_valid` 是安全查询；`cap_revoke(parent)` 后访问子 → 运行期 `E-CAP-REVOKED`（有定义失败）；Cap 不可复制/伪造、只能 move。
- 这是**最小状态机演示**（栈变量地址当 MMIO 地址；QEMU x86_64 + `#[entry]`）；真正设备初始化还要 MMIO 映射/页表/IOMMU/中断控制器/驱动宿主——属 Pure/驱动侧，不是语言教程范围，也未完成（GAP-07）。
- 该示例已由 QEMU 验证；宿主 `--check` 也可用于语法检查，但 `0x1000` 不是真实映射，**不要把 `--check` 当硬件访问**。

## 11.5 下一步（进阶，按顺序）

1. 改输出字符/多字符循环（教程 §11.4；`asm.man` 的 `ASM`）。
2. `#[interrupt(N)]` 定时器中断：`examples/qemu/interrupt.man`→`BLSOD`、`timer_irq.man`→`BLSACNRD`、`nested_irq.man`→`BLIOD`（PIT/PIC 异步、irqsave、嵌套 ISR）；先读 `06` 章与 23 章 ISR 规则。
3. `CriticalSection`/`Shared<T>` 在 ISR 与主上下文共享小状态（`07` 章；QEMU `shared.rs` 串口 `BLV`）；不要用非原子 `static mut`。
4. `#[no_alloc]` 确保中断/热路径不分配（`12` 章）。
5. `user_uart.man`→`BLGUTPKUTPK`：ring3 用户态 UART 驱动 + `#[naked]` + TSS I/O 位图 + 越权 `#GP` + 崩溃重启（进阶夹具，不是第一课）；**不是完整用户/内核隔离（GAP-07）**。
6. 读 23 章 ISR 契约、24 章 host std/`PlatformSpec`、Pure 驱动设计；真机/arm64 移植需对应目标支持与环境（当前未做）。

## 11.6 QEMU 验证矩阵（历史证据；`scripts/manual-qemu-verify.ps1`）

| 示例 | 串口预期 | 覆盖点 |
|---|---|---|
| `uart.man` | `BLM` | 入口/panic handler/端口 I/O 输出 `M` |
| `asm.man` | `BLASM` | `asm!` 多字符输出 `ASM` |
| `cap_mmio.man` | `BLBV` | Cap 构造/读写/derive/valid/revoke 生命周期（`07` 章） |
| `interrupt.man` | `BLSOD` | 单核软件中断 + 原子共享 |
| `timer_irq.man` | `BLSACNRD` | PIT 1000Hz / 8259 PIC 异步 IRQ0 + irqsave |
| `nested_irq.man` | `BLIOD` | 嵌套 ISR + f64 现场 |
| `user_uart.man` | `BLGUTPKUTPK` | ring3 驱动 + `#[naked]` + TSS I/O 位图 + `#GP`/重启（进阶夹具） |
| `new_flow` | `BLM` | `lanc new` → 覆盖 `src/main.man` → `lanc build --freestanding` → QEMU |

证据：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（x86_64 TCG；**仅 QEMU 目标机**；脚本已进 CI blocking，历史 B5-R1；本轮 D514 未重跑）。**不是**真机/arm64/干净 VM/Linux 验证；QEMU ≠ 干净 VM（F-04 clean VM 为安装/FI，不可替代 GL-05 教程实跑）。

## 11.7 排错

| 现象 | 原因 | 改法 |
|---|---|---|
| 编译失败缺 `#[panic_handler]`/`#[entry]` | freestanding 需要入口与 panic 契约 | 按 §11.3 写；不要用宿主 `fn main` 代替 |
| 串口没有 `M`/只有 `BL` | 端口/字符/构建模式错；没跑到程序 | 检查 `0x3F8`/`0x4D`；用 `--boot-image` 或 `build --freestanding`；看 qemu stderr |
| `lanc run` 不启动 QEMU | `lanc run` 只跑宿主产物 | 用 QEMU `-kernel`（`11.2`）；`lanc build --freestanding` |
| `asm!` 编译错 | 约束/占位符/`$` 转义错 | `$$` 是字面 `$`；寄存器/端口用 `in(reg)`/`in("dx")`；先读 `examples/qemu/uart.man` |
| 用 `cap_mmio` 示例访问真实设备 | 地址不是真实映射/无页表 | 这是状态机演示；真实设备需映射/驱动（未完成，GAP-07） |
| 以为 QEMU 通过=真机通过 | QEMU 只是模拟目标机 | 如实标注；真机/arm64/干净 VM 未做 |

## 11.8 延伸

- 教程 §11（11.0–11.4）、§9（unsafe/asm/Cap/ISR）；示例 `examples/qemu/`、`docs/manual/examples/qemu/uart.man`；QEMU 证据 `gl-05-qemu-verify-2026-12-22.json`；`15` 不变量；`06`/`07`/`12` 章；`14` §14.6（本机验证覆盖不到的部分）。
