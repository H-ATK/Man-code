# L5b 中断与异常设计（x86_64 长模式修正版）

> 目标（规划 §11）：IDT/GDT、`#[interrupt]` 入口桩、异常处理。
> 验收：**除零异常被捕获并打印诊断，而不是三重故障重启。**
> 关键修正：x86_64 的 IDT 门描述符是 **16 字节**，IDTR 是 **10 字节**；不是 32 位模式的 8/6 字节。

---

## 0. 先说清楚：当前最容易错的地方

| 项 | x86_64 正确值 | 常见错误 |
|---|---|---|
| IDT 门描述符 | **16 字节** | 按 32 位写成 8 字节 |
| 256 项 IDT | **4096 字节** | 写成 2048 字节 |
| IDTR | **10 字节**（u16 limit + u64 base） | 写成 6/8 字节 |
| IDT limit | **4095**（256×16-1） | 写成 2047 |
| 保存现场 | 逐寄存器 push/pop | 用 `pusha/popa`（64 位模式无效） |
| 返回 | `iretq` | 用 `iret` |
| #DE | **没有错误码** | 按有错误码弹栈 |
| #DF | 独立门 + 栈 | 没装 #DF → triple fault |

**先修这 8 条，再写代码。**

---

## 1. 前置 1：指针与整数转型

### 指针转换语法

```man
let p: *const u32 = addr as *const u32      // 整数 到 指针
let n: usize = p as usize                    // 指针 到 整数
let v: u64 = x as u64                        // 整数 到 整数
```

### 语义

| 转换 | 行为 |
|---|---|
| 宽 到 窄整数 | 截断；debug/release 都不 trap |
| 窄 到 宽整数 | 按源类型符号/零扩展 |
| 整数 到 指针 | 直接构造，不检查；unsafe 责任 |
| 指针 到 整数 | 取地址值 |
| 指针 到 指针 | 仅同宽；不同宽报错 |

### 实现

- AST/HIR：`Expr::Cast { expr, ty }`。
- MIR：`Rvalue::Cast { from, to }`。
- codegen：`trunc`/`zext`/`sext`/`ptrtoint`/`inttoptr`/`bitcast`。
- 验收：`&x as usize` 回读一致；user 域负例报错。

---

## 2. 前置 2：`static mut` 全局

**规划 §0.5 要求 `static mut`；以规划为准。** 旧版“栈驻留替代”只保留为历史分析。

### `static mut` 语法

```man
#[repr(C, align(16))]
struct Idt {
    bytes: [u8; 4096],
}

static mut IDT: Idt = Idt { bytes: [0u8; 4096] }
```

v1 最小形式：

```man
static mut IDT: [u8; 4096] = [0u8; 4096]
```

### 规则

- 只在模块/文件顶层。
- 初始化器必须是 const；零初始化也要显式写。
- 访问必须在 `unsafe` 内；全局可变是显式共享。
- 默认落 `.bss`（全零）或 `.data`。
- **L5b 先不做 `#[link_section]` / `#[no_mangle]`**：默认 `.bss` + 链接脚本包含 `.bss` 就够；额外 section 反而要求链接脚本同步。
- 符号名稳定/可见，能让 asm 引用；具体 mangling 在 codegen 固定。
- 对齐：IDT 至少 16 字节对齐；用 `repr(align(16))` 或链接脚本 `ALIGN(16)`。

### 实现状态（L5b-2，2026-12-11）

已落地：

| 规则 | 怎么保证的 |
|---|---|
| 顶层 only | parser 只在 item 位置接受 `static`（函数体里写是语法错） |
| 地址必须 `unsafe` | `E-UNSAFE-REQUIRED`：名字解析时按 `unsafe` 嵌套深度判；解析每个表达式只一次，不重复报错 |
| 初始化必须常量 | lowering 只接受 `0`、`[0; N]`、整数、`bool`；其它报 `E-UNSUPPORTED` |
| 零初始化落 `.bss` | LLVM 自己把 `zeroinitializer` 放进 `.bss`（已在 ELF 里核对过） |
| 16 字节对齐 | **`#[repr(align(N))]` 用在 `static` 上**（v1 只支持这一种 repr 形式）：`@IDT = ... , align 16` |
| 对齐值合法性 | `E-ATTR-VALUE`：必须是 1..=4096 的 2 的幂（`align(3)`/`align(0)`/`align(8192)` 都拒） |

**为什么非得有 `repr(align)`**：`[u8; 4096]` 的自然对齐是 1。
之前 IDT 能 16 对齐纯属`.bss` 段恰好 16 对齐、而且它是第一个全局——
前面放一个 `static mut PAD: [u8; 1]` 就会掉到奇数地址（测试 `repr_align_actually_aligns_the_global`
把这两半都钉住了：没有属性时 `% 16 == 1`，有属性时 `% 16 == 0`）。

还没做（不在 L5b-2）：

- `#[link_section]` / `#[no_mangle]`（规划明确说先不做）。
- struct 类型的 static 用结构体字面量初始化（`Idt { bytes: [...] }`）——
  v1 只支持 `[0u8; N]`/标量；上面 §2 的"更好形式"暂时不可用。
- `sidt` 回读（要 `lidt`，属于 L5b-3）。

### 验收

- `nm` 能看到 IDT 符号；`readelf -S` 在 `.bss`。✅（`static_global_lands_in_the_elf_with_its_size`）
- 地址非零、16 对齐。✅（`repr_align_actually_aligns_the_global` + 运行期 `aligned_static_is_aligned_at_runtime`）
- `sidt` 回读 base 等于符号地址。⬜ **L5b-3**（要先 `lidt`）
- 不在 `.text`、不被 DCE。✅（`.bss` + `#[used]` → `@llvm.used`）

---

## 3. 前置 3：asm 引用函数符号

模板能引用函数符号；L5b 用“每类异常一个桩”，避免在 asm 里传参。

```man
#[interrupt(0)]
fn divide_by_zero() {
    uart_puts("EXC 0: divide by zero\n")
    halt()
}
```

编译器生成一个 naked 桩；桩只负责保存现场/对齐栈/调用/停机或 `iretq`。

**#DE 没有错误码**；不要用“统一弹错误码”的桩。

---

## 4. IDT 结构（x86_64）

### 4.1 门描述符：16 字节

```text
偏移  大小  字段
0     2     offset_low    // handler[15:0]
2     2     selector      // 代码段选择子，例如 0x08
4     1     ist           // IST[2:0]，其余保留 0
5     1     flags         // 0x8E = P=1, DPL=0, type=0xE（64 位中断门）
6     2     offset_mid    // handler[31:16]
8     4     offset_high   // handler[63:32]
12    4     reserved      // 0
```

Man 表示：

```man
#[repr(C)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    flags: u8,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}
```

`size_of::<IdtEntry>() == 16`；`[IdtEntry; 256]` = 4096 字节。

### 4.2 填门

- `selector`：bootloader 的 kernel code selector（常见 0x08；必须验证 GDT）。
- `flags`：`0x8E`（present、DPL0、64 位 interrupt gate）。
- `ist`：L5b 先 0；用户态/双重故障需要 IST。
- handler 地址拆成 low/mid/high 三段。

### 4.3 静态断言

- `size_of::<IdtEntry>() == 16`
- `size_of::<[IdtEntry; 256]>() == 4096`
- `align_of::<Idt>() >= 16`
- IDT limit = 4095，不是 2047。

---

## 5. IDTR 与 `lidt`

### 5.1 IDTR：10 字节

```text
u16 limit   // 4095
u64 base    // IDT 虚拟地址
```

Man 表示（必须 packed，避免 padding）：

```man
#[repr(C, packed)]
struct Idtr {
    limit: u16,
    base: u64,
}
```

`size_of::<Idtr>() == 10`。若 packed 访问不便，用 `[u8; 10]` 手工写。

### 5.2 加载

```man
unsafe {
    let idtr = Idtr { limit: 4095, base: &IDT as usize as u64 }
    asm!("lidt ($0)", in(reg) &idtr)
}
```

- `lidt` 的操作数是**内存地址**，用 `($0)`。
- `lidt` 后立刻 `sidt` 回读，校验 base/limit。
- 不要用 `[u32; 2]` 或 6 字节 IDTR。

---

## 6. 入口桩（64 位）

### 6.1 不能用的指令

- `pusha`/`popa`：64 位模式无效（#UD）。
- `iret`：64 位要用 `iretq`。
- 假设“中断一定 16 字节对齐”：不成立；桩里自己对齐。

### 6.2 一个最小桩（概念）

```asm
isr0:
    push rax
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    mov rbp, rsp
    and rsp, -16          ; 调用 Man handler 前 16 字节对齐
    call l.divide_by_zero
    mov rsp, rbp
    pop r11
    pop r10
    pop r9
    pop r8
    pop rbp
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rax
    iretq
```

### 6.3 #DE 的特殊规则

- #DE **没有错误码**；CPU 只压 RIP/CS/RFLAGS（同 CPL）。
- 如果 handler 返回，`iretq` 会回到 `1/0` 再触发 #DE，形成循环。
- L5b 验收：handler **打印诊断后 halt**，不 `iretq`。
- 如果要恢复，必须推进 RIP 或终止任务；不要“原样返回”。

### 6.4 栈对齐

- 中断发生时 RSP 不保证 16 对齐。
- 桩在 `call` 前 `and rsp, -16`；保存原 RSP。
- 内核不依赖 SSE，但 ABI 仍要 16 对齐；不要靠 `-mno-sse` 掩盖。

### 6.5 双重故障

- 安装 #DF（向量 8）门；handler 直接打印/halt。
- 没有 #DF 门时，#DE handler 再 fault → double fault → triple fault。
- 用户态/IST 留到 L5c；L5b 至少保证 #DF 有门。

---

## 7. GDT / TSS / 用户态

- L5b 只测内核态 `1/0`：CPL0，不切栈，不需要 TSS RSP0。
- 但 IDT gate 的 selector 必须指向有效代码段；先验证 bootloader GDT。
- L5c 用户态异常需要：
  - TSS.RSP0（CPL3 到 CPL0 的栈切换）；
  - IST（double fault/NMI）；
  - 用户态指针/栈校验。
- 不要在 L5b 同时做用户态异常；先把内核 #DE 跑通。

---

## 8. 加载顺序

1. 关中断（`cli`）。
2. 验证 GDT/代码 selector。
3. 建 IDT：所有门先填默认 handler；#DE/#DF 必须有效。
4. `lidt`。
5. `sidt` 回读 base/limit。
6. 开中断（如果需要）。
7. 触发 `1/0`；handler 打印并 halt。
8. QEMU 断言：不复位、不 triple fault。

---

## 9. 验收

| 测试 | 判据 |
|---|---|
| `size_of::<IdtEntry>()` | 16 |
| `size_of::<[IdtEntry; 256]>()` | 4096 |
| `size_of::<Idtr>()` | 10 |
| IDT 地址 | 非零、16 对齐、`.bss` |
| `sidt` | base == IDT 符号；limit == 4095 |
| #DE gate | present/DPL0/0x8E/有效 selector |
| `1/0` | UART 打印诊断；QEMU 不复位 |
| #DF | 有门；handler halt |
| `unsafe` | 每块有 reason/契约/测试 |

QEMU：

```text
qemu-system-x86_64 -no-reboot -d int,cpu_reset -D qemu.log ...
```

出现 triple fault 时，`-no-reboot` 让 VM 停住，日志可查。

---

## 10. 不做

- 不做用户态异常/TSS（L5c）。
- 不做中断嵌套/优先级。
- 不做 APIC；异常不需要 PIC。
- 不做 `#[link_section]`/`#[no_mangle]`（先默认 `.bss` + 链接脚本）。
- 不做通用“保存全部寄存器”的复杂框架；先每类异常一个桩。
