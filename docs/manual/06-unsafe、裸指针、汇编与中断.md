# 06. unsafe、裸指针、汇编与中断

> 状态：🟡 **参考手册草稿 v0.1（2027-01-01；GL-05 未关闭）**。✅/🟡/⬜ 同 `01` 章。规范：05/06/10/23；教程：§9.1–§9.4、§11；示例：`examples/17-unsafe-pointer.man`、`examples/qemu/`；GI/红线性约束见 `15` 不变量。
> **unsafe 不是“关掉所有检查”**：它只把这一小段的不安全证明责任交给你；其他类型/借用/初始化检查照常。能用安全子集就别用 unsafe；必须用时写清 `#[unsafe(reason = "...")]` 并让 `lanc audit unsafe` 可审计。

## 6.1 哪些操作必须 `unsafe`

| 操作 | 说明/错误 |
|---|---|
| 解引用裸指针 `*p`（读/写） | 不在 `unsafe` → `E-UNSAFE-REQUIRED`；读未初始化/越界/悬垂是 UB |
| `asm!` / 内联汇编 | 必须在 `unsafe`；编译期检查约束/占位符（`E-PARSE-ASM-*`/`E-ASM-OPTION`） |
| 访问 `static mut` | 需 `unsafe`，并受并发/ISR 规则约束（23 章；`07`/`12` 章） |
| `cap_from_mmio` / `cap_mmio_read` / `cap_mmio_write` | 能力构造/读写；`cap_derive`/`cap_revoke` 也要 unsafe；`cap_valid` 是安全查询（`07` 章） |
| 用户内存拷贝 `user_copy_in/out`（含 checked） | 必须 unsafe + 审计（`07` 章） |
| FFI/外部函数调用 | 外部调用/不透明 ABI 视为不安全；完整 FFI ABI 属 GAP-10（`12` 章） |
| `extern "C"` 入口/回调等 | 按当前 ABI 子集；不要假设完整 C ABI 稳定 |

- 安全子集里**不需要** unsafe 的：普通引用解引用、`v[i]`、数组迭代、`Box` 解引用（`*b` 读；写 `*b =` 需 `let mut b`）、字符串/切片、`format`/`print`、`CriticalSection` 令牌、`shared_*`（令牌门控）。
- `#[domain(user)]` 的函数/项内**禁止** unsafe/裸指针/asm；违规 → `E-DOMAIN-VIOLATION`（域限制当前是静态检查，不含页表/链接隔离；GAP-07）。

## 6.2 裸指针

```man
#[panic_handler]
fn on_panic() ! { loop { } }

#[unsafe(reason = "演示裸指针写：地址来自本函数局部变量 x，读写都在 x 存活期内")]
fn main() i64 {
    let mut x: i64 = 1
    let p: *mut i64 = (&mut x) as *mut i64
    unsafe {
        *p = 7
    }
    let v = x
    print("x=@v\n")
    return 0
}
```

**预期输出**：`x=7`（与 `examples/17-unsafe-pointer.man` 一致）。审计：`lanc audit unsafe docs/manual/examples/17-unsafe-pointer.man`（exit 0；缺 `#[unsafe(reason=...)]` 报 `E-UNSAFE-REASON`，工具/审计级码见 18 §4.2；示例 `negative/neg-unsafe-reason.man`）。

- 裸指针类型 `*const T`/`*mut T`；从引用/整数**显式 `as`** 得到（`&x as *const T`、`(&mut x) as *mut T`）；`&T ± 整数` 被拒（`E-REF-ARITH`），要算地址先 `as usize` 并自己证明。
- 裸指针**不携带生命周期/别名/边界**：解引用前后必须保证地址有效、对齐、初始化、不越界、不数据竞争；否则 UB。`&` 与裸指针共存时不要通过裸指针写穿共享引用/破坏借用假设。
- **不要**把局部变量地址存起来在作用域外/跨线程/ISR 使用（悬垂）；不要把 `static` 名当值直接用（见 §6.3）。
- 内存分配：`alloc`/`free` 是显式/不安全接口（`alloc` 失败/OOM 语义属 GAP-17）；普通代码优先 `Box`/`Vec`/`String` 的 RAII。

## 6.3 `static` / `static mut`

- 读取不可变 `static` 名得到 `*const T`；解引用需 `unsafe`（示例 `15-const-static.man`：`unsafe { v = *VERSION }`）。不可变 `static` 的类型必须 `Sync`（否则 `E-STATIC-NOT-SYNC`）。
- `static mut`：读写均需 `unsafe`；并行/ISR 场景还受 `E-ISR-STATIC-MUT`、数据竞争规则约束；共享可变状态优先原子（`AtomicU32`/`AtomicU64`/`atomic_*`/`fence`）或 `Shared<T>`+`CriticalSection`（`07` 章）；锁/线程/SMP/litmus 完整实现属 23 章/GL-04c（未完成）。
- `const` 是编译期常量可直接读；`static` 是运行期存储、地址固定；不要把二者混用。

## 6.4 内联汇编 `asm!` 与 `#[naked]`

- `asm!` 是**内建形式**（不是用户宏）；必须在 `unsafe` 里；格式字符串里 `$0`/`$1` 是操作数占位符；`$$` 表示字面量 `$`（教程 §11.1 UART 用 `$$0x3F8`）。
- 操作数：`in(reg) expr`、`in("dx") expr` 等；默认带内存 clobber（`~{memory}`），只有明确 `pure`/`nomem` 选项才移除；写错约束/占位符 → `E-PARSE-ASM-CONSTRAINT`/`E-PARSE-ASM-PLACEHOLDER`/`E-ASM-OPTION`。
- `#[naked]`：无编译器序言/尾声，函数体只能是汇编；用于裸机入口/上下文切换；普通函数不要加。`asm!`/`#[naked]` 的 QEMU 目标机示例：`examples/qemu/asm.man`→`BLASM`、`user_uart.man`→`BLGUTPKUTPK`（`#[naked]` + 驱动）；**QEMU x86_64 目标机 ≠ 真机/arm64/干净 VM**。
- 裸机入口：`#[entry] fn _start() ! { ... loop { } }`；不需要 libc/CRT（`--freestanding`/`--boot-image`）；必须提供 `#[panic_handler]`；完整教程见 `11` 章。
- 中断桩/上下文保存由编译器按目标生成；当前 `#[interrupt]` 主要支持 x86（其他目标 `E-ISR-TARGET`）；不要手写完整 ABI 除非你在做系统移植。

```text
// 教程 §11.1 的 UART 片段（freestanding/QEMU；不是宿主可运行程序）
#[entry]
fn _start() ! {
    uart_put()
    loop { }
}
fn uart_put() {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x4D, %al") }
    unsafe { asm!("outb %al, %dx") }
}
#[panic_handler]
fn on_panic() ! { loop { } }
```
（完整文件 `examples/qemu/uart.man`；构建/QEMU 命令与预期 `BLM` 见 `11` 章。）

## 6.5 中断（`#[interrupt(N)]`）与 ISR 静态规则

- `#[interrupt(N)] fn handler(...) { ... }` 生成中断入口桩；当前 x86 子集（`E-ISR-TARGET`）；handler 只能返回 `()` 或 `!`（`E-ISR-RET`）；签名不得含引用/切片（`E-ISR-REF-SIGNATURE`，stub 只传异常帧指针）；handler 应 `#[unsafe(reason="...")]` 若调用图访问/修改静态状态（`E-ISR-REASON`）。
- ISR 调用图内**静态禁止**（含经调用链）：
  - 阻塞/睡眠（`#[blocking]` 函数）→ `E-ISR-BLOCKING`；
  - 分配/释放/可能分配（`E-ISR-ALLOC`；`format`/`Vec::push`/`Box` 等）；
  - 创建 `CriticalSection` 令牌/嵌套 CS → `E-ISR-CS`；
  - 经函数指针/`dyn`/闭包的间接调用 → `E-ISR-INDIRECT`；
  - 静态不可分析的外部调用 → `E-ISR-EXTERN`；
  - 访问非原子 `static mut` → `E-ISR-STATIC-MUT`。
- 中断与主上下文共享状态：用原子（`AtomicU32`/`AtomicU64`、`atomic_*`、`fence`）、`Shared<T>`+`CriticalSection`、或单核关中断令牌；不要用非原子 `static mut`；内存序/单核 vs SMP 规则以 23 章为准。
- 当前已实测（QEMU x86_64 TCG，8/8 证据）：`interrupt.man`→`BLSOD`（单核软件中断+原子共享）、`timer_irq.man`→`BLSACNRD`（PIT/PIC 异步 IRQ0+irqsave）、`nested_irq.man`→`BLIOD`（嵌套 ISR+f64 现场）；`user_uart.man`→`BLGUTPKUTPK`（ring3 驱动 + `#[naked]` + TSS I/O 位图 + 越权 `#GP` + 崩溃重启）。**不是 SMP/弱序 litmus/真机/干净 VM**；不要据此外推到这些场景。
- `#[no_alloc]` 热路径/ISR 约束：沿调用链禁止分配；禁止间接调用；ISR 调用图自动受分配检查；`format` 会分配，改用 `format_into`（`12` 章）。
- 中断示例是进阶夹具，不是零基础第一课；先跑通 `11` 章 UART，再读 `timer_irq.man`。

## 6.6 FFI / `extern`（当前子集）

- `extern "C"` 声明/定义/块、`#[no_mangle]`、`#[link_section("...")]`、`#[repr(C)]` 已支持基础用法；`#[global_allocator]`/完整回调 ABI/版本化结构体/原生链接/c"..." 等未完成（GAP-10/20；`12` 章）。
- 跨 FFI 的布局必须显式 `#[repr(C)]` 并用 `size_of`/`offset_of` 断言（`03` 章）；不要传含 `String`/`Vec`/`Box`/引用/Cap 的值；用裸指针+长度+手动拷贝（并自己保证有效）。
- 当前**没有**完整 host std/动态库加载/`.so`/JNI/NDK；外部调用经 `extern "C"` 声明且视为 unsafe；链接问题不要归因于语言安全保证。
- Freestanding 无 libc/CRT：不能假设 `malloc`/`printf`/`memcpy` 存在；需要时用 `--freestanding` 契约/自带分配器（`12` 章/GL-08）。`lanc build --freestanding` 用于 QEMU 镜像（`11` 章）。

## 6.7 失败语义

| 场景 | 结果 |
|---|---|
| 裸指针解引用/asm/static mut/Cap 构造缺 `unsafe` | 编译错误 `E-UNSAFE-REQUIRED` |
| user 域使用 unsafe/裸指针/asm | 编译错误 `E-DOMAIN-VIOLATION` |
| `#[unsafe(reason)]` 缺失（审计） | `lanc audit unsafe` 报 `E-UNSAFE-REASON`（审计级） |
| ISR 调用阻塞/分配/间接/外部/非原子 static/CS | 编译错误 `E-ISR-*` |
| unsafe 内悬垂/越界/未初始化/别名/数据竞争 | **UB**（没有保证；必须证明/审计） |
| 中断/中断共享状态违反 23 章 | 编译错误或 UB（按具体规则） |

## 6.8 常见坑

| 现象 | 原因 | 改法 |
|---|---|---|
| `E-UNSAFE-REQUIRED` | 忘了 `unsafe { }` | 加块；写 `#[unsafe(reason="...")]` |
| `lanc audit unsafe` 失败 | 缺理由/理由空泛 | 在函数/项上写清安全论证（地址/范围/生命周期/别名） |
| `E-DOMAIN-VIOLATION` | user 域写了 unsafe/裸指针/asm | 移到 `#[domain(kernel)]` 项/驱动层；读 22 章域规则 |
| `E-ISR-*` | ISR 里打印/分配/间接调用/碰 static mut/嵌套 CS | ISR 只做最小工作；共享队列/原子；工作移到主上下文 |
| `static` 读取当值用 | `static` 名求值为 `*const T` | `unsafe { *STATIC }`（只读）；或改 `const` |
| 裸指针地址来源不可靠 | 局部地址逃逸/越界/别名写 | 不用裸指针或写清证明；优先 `&`/`&mut`/`Box` |
| 以为 QEMU 过了就是真机过 | QEMU 目标机≠真机/干净 VM/SMP | 如实标注；真机/arm64 属 ENV_BLOCKED |

## 6.9 延伸

- 教程：§9.1–§9.4（unsafe/asm/中断/Cap）、§11（UART）、§13.8（为什么还有 unsafe）；示例：`17-unsafe-pointer.man`、`examples/qemu/*.man`；QEMU 证据 `docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（8/8）。
- 规范：06/10/23；`15` 不变量；`19` §5（E-UNSAFE/E-ISR/E-DOMAIN 等码）；`12` 章（系统子集/未完成）。
