# L5b 中断与异常设计

> 目标（规划 §11）：IDT/GDT、`#[interrupt]` 入口桩、异常处理。
> 验收：**除零异常被捕获并打印诊断，而不是三重故障重启。**

---

## 0. 先看清楚：现在缺什么

L5b 需要在机器上做这几件事：

| 要做的事 | 需要的能力 | 现状 |
|---|---|---|
| 建 IDT（256 项 × 8 字节 = 2 KiB） | 静态数组 / 大块内存 | ⚠️ 有局部数组，**没有全局** |
| `lidt [addr]` | 取数组地址 + 传给 asm | ⚠️ `&x` 有，但**转成整数**没有 |
| 入口桩存现场 | `pusha`/`popa` 等 | ✅ `asm!` 够用 |
| 从 asm 跳到 Man 函数 | 符号引用 | ⚠️ 模板里能写 `jmp l.foo`，但**没验证过带参数** |
| 异常后打印 | UART 驱动 | ✅ L5a 已有 |
| 恢复执行 / 停机 | `iret` | ✅ `asm!` 够用 |

**三个前置缺口**，按依赖排序：

1. **指针 ↔ 整数转型**（`&x as usize`、`addr as *const T`）
2. **全局可变数据**（IDT 必须活在整个系统生命周期）
3. **`asm!` 里引用函数符号**（跳转/调用，且要能传参）

---

## 1. 前置 1：指针与整数转型

### 语法

```man
let p: *const u32 = addr as *const u32      // 整数 → 指针
let n: usize = p as usize                    // 指针 → 整数
let v: u64 = x as u64                        // 整数 → 整数（符号/零扩展）
```

### 语义（对照规划 §5.9 的失败语义）

| 转换 | 行为 |
|---|---|
| 宽 → 窄整数 | **截断**（release 与 debug 都是截断，不 trap） |
| 窄 → 宽整数 | 按源类型符号扩展或零扩展 |
| 整数 → 指针 | 直接构造，**不检查**（这是 unsafe 的责任） |
| 指针 → 整数 | 取地址值 |
| 指针 → 指针 | 仅限同宽；不同宽报错 |

**为什么不 trap**：`as` 是**显式**操作，用户已经表明"我知道会截断"。
这与 `+` 的隐式溢出不同——后者才是静默错值。

### 实现

- AST/HIR：`Expr::Cast { expr, ty }`（parser 已有 `as`？需确认）
- check：源类型必须是指针或整数，目标同理；宽度从 `layout_of` 取
- MIR：`Rvalue::Cast { from, to }`（已有 `Cast{from}` 变体）
- codegen：`trunc` / `zext` / `sext` / `ptrtoint` / `inttoptr` / `bitcast`

---

## 2. 前置 2：全局可变数据 —— **L5b 决定不做**

### 为什么原本以为需要

IDT 要在整个系统生命周期存在，看起来必须放全局。

### 为什么其实不需要

`_start` **永不返回**——它 `loop {}` 到底。
那么放在 `_start` 栈帧里的局部数组，生命周期就等于整个系统。

```man
#[entry]
fn _start() {
    // 这个数组活到世界末日，因为 _start 不返回
    let idt: [u64; 256] = [0u64; 256]
    ...
    loop { }
}
```

**这是单任务内核的合理简化**，不是"偷懒"：
- 没有线程切换 → 栈帧不会被回收
- 没有递归 → 栈不会长
- 没有 `main` 返回 → 不存在悬垂

### 什么时候必须引入 `static mut`

等 L5c 做用户态/多任务时，**多个任务要共享同一张 IDT**，那时才需要全局。
到那时再引入 `static mut`，并且**只在那时**——不要为想象中的需求提前加语言特性。

（这与 L5a 里"volatile 不加关键字、先用 asm"是同一个判断。）

---

## 2b. 前置 2（原始分析，保留备查）

### 为什么驱动需要

IDT 必须在整个系统生命周期存在，而且要能被 CPU 硬件读取。
放局部变量不行（函数返回就没了）。

### 语法

```man
#[no_mangle]
static mut IDT: [IdtEntry; 256] = [IdtEntry::zero(); 256]
```

v1 **只支持最简单的形式**：

```man
static mut IDT: [u8; 2048] = [0u8; 2048]
```

- `static mut`：全局可变
- 必须在初始化器里给初值（零初始化也要显式写）
- 名字固定（`#[no_mangle]` 或固定 mangling）——**中断入口需要知道它的符号**

### 语义

- 放在 `.bss`（全零）或 `.data`
- **访问必须在 `unsafe` 里**（全局可变是无处不在的别名）
- 不参与借用检查（全局没有生命周期）

### 实现

- AST：`Item::Static { name, ty, init, mutable }`
- 类型检查：初始化器类型必须匹配
- MIR：不产生指令；codegen 转成 LLVM 的 `@name = global ...`
- 访问：`HirExprKind::StaticRef` → `Rvalue::Global(name)` 取地址

---

## 3. 前置 3：asm 里引用函数符号

### 现状

模板里能写 `jmp l._start`（引导桩就是这么做的），已验证。

### L5b 需要

```man
asm!("pusha; call l.exception_handler; popa; iret")
```

**问题**：`call` 之后要能传参（异常号）。

### v1 方案：不传参

异常桩**不传参**，用「每个异常一个桩」解决：

```man
#[interrupt(0)]
fn divide_by_zero() {
    uart_puts("EXC 0: divide by zero")
    loop { }
}
```

编译器为每个 `#[interrupt(n)]` 生成：

```llvm
define void @isr_0() naked {
  call void asm sideeffect "pusha; call l.divide_by_zero; popa; iret", ""()
  unreachable
}
```

**优点**：零参数，避免在汇编里传参的复杂性。
**代价**：每类异常一个函数（可接受，异常就那几种）。

---

## 4. IDT 结构

```
IdtEntry: 8 字节
  u16 offset_low     // 处理函数地址低 16 位
  u16 selector       // 代码段选择子（0x08）
  u8  zero
  u8  flags          // 0x8E = 存在|ring0|32位中断门
  u16 offset_high
```

用 `[u64; 256]` 表示，每项按位拼：

```man
fn idt_set(i: usize, handler: usize) {
    let entry: u64 = 0
    // offset_low | selector<<16 | 0<<32 | 0x8E<<40 | offset_high<<48
}
```

**用位运算拼**——我们有 `<<`/`|`，够用。

---

## 5. 加载 IDT

```
lidt [idtr]
idtr: u16 limit, u32 base   （6 字节）
```

需要一个 6 字节的局部结构 + 它的地址：

```man
unsafe {
    let idtr: [u32; 2] = [0, 0]      // 8 字节够了（limit 用低 16 位）
    // 填 limit=2047, base=IDT 地址
    asm!("lidt ($0)", in(reg) addr)
}
```

`lidt` 的操作数是**内存地址**，所以要用 `($0)` 形式。

---

## 6. 实现顺序

1. **指针 ↔ 整数转型**（前置 1）——最小，先做
2. **`static mut` 全局**（前置 2）
3. **`#[interrupt(n)]`**（前置 3）
4. IDT 构建 + `lidt`
5. 除零异常捕获 → UART 打印
6. 测试

**每一步都能单独验证**，不会一次堆太多。

---

## 7. 验收

| 测试 | 判据 |
|---|---|
| `as` 转型 | IR 里是 trunc/zext/sext/ptrtoint/inttoptr |
| 指针转整数再转回 | 值不变（QEMU 实跑） |
| `static mut` | IR 里是 `@name = global`，`.bss` 有空间 |
| `#[interrupt(0)]` | 生成 naked 桩，符号 `isr_0` |
| **除零异常** | **串口打印诊断，机器不停机** |

最后一条是关键：现在的除零走的是 `#[panic_handler]`（软件检查），
L5b 要验证的是**硬件异常**也能被捕获。

---

## 8. 不做

- 不做 GDT（v1 用 bootloader 给的段，够用）
- 不做中断嵌套/优先级
- 不做 APIC（用 8259A PIC 即可）
- 不做用户态（那是 L5c）
