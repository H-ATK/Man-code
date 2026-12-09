# L4 LLVM 代码生成设计

> 规划 §8.2：**文本 IR + clang 驱动**（选项 B），不用 inkwell/llvm-c。
> L4 是拐点：**不链接 libc、不依赖 CRT、能产裸机镜像**。

---

## 1. 目标与验收

| 项 | 判据 |
|---|---|
| MIR → IR | `--emit=ir` 输出 |
| 语法合法 | `llvm-as` 通过 |
| 真能跑 | 宿主上跑出正确 stdout |
| 裸机 | QEMU 启动，串口输出 `M` |
| 无 libc | 产物里没有 `printf`/`__libc_start_main` |
| 入口 | `readelf -h` 的 entry == 链接脚本 `ENTRY` |
| 优化一致 | `-O0` 与 `-O2` 行为相同 |

**没有 `llvm-as` 通过 + 真跑对，不算完成。**

---

## 2. 类型映射（唯一来源：`layout_of`）

| L 类型 | LLVM 类型 | 说明 |
|---|---|---|
| `i8`/`u8`/`bool` | `i8` | `bool` 值域 0/1 |
| `i16`/`u16` | `i16` | |
| `i32`/`u32` | `i32` | |
| `i64`/`u64`/`isize`/`usize` | `i64` | Tier 1 是 64 位 |
| `char` | `i32` | Unicode 标量 |
| `f32`/`f64` | `float`/`double` | |
| `*T` / `&T` / `Cap<T>` | `ptr`（不透明指针） | LLVM 15+ 的 opaque pointer |
| `[T; N]` | `[N x T]` | |
| struct | **优先用 LLVM struct 类型**，与 `layout_of` 交叉验证 | |
| enum | `{ i32, [N x i8] }` | tag + payload，N = size - 4 |
| `()` | `void`（返回位置）/ 不占空间（字段位置） | |

**硬规则**：类型到 LLVM 的映射只写一次（`llvm_ty(TyId)`），
**不许在 codegen 各处重新判断宽度**。

---

## 3. 值模型

**v1：不把窄标量提升到 i64。**

Man 的教训是把所有值当 i64、在边界上截断/扩展，结果宽度处处要记。
L 的做法：**每个值就是它自己的类型**，指令按类型选。

- `u8 + u8` → `add i8`
- 需要 i64 时显式 `zext`

**代价**：LLVM 对 i8/i16 的算术会先提升到 i32 再截回（后端处理），
但 IR 层面保持窄——语义清楚。

---

## 4. Place 与投影

```
Place { local, projections }
```

| 投影 | 生成 |
|---|---|
| `Field{offset}` | `getelementptr i8, ptr %base, i64 offset`（**按字节偏移**） |
| `Index{stride}` | `getelementptr i8, ptr %base, i64 (idx * stride)` |
| `Deref` | 直接用指针 |

**用字节 GEP 而不是字段 GEP**：我们的 MIR 已经带了算好的 offset，
用字节 GEP 就不依赖 LLVM 对 struct 布局的理解——**布局只有一个源**。

**绝不加 `inbounds`**：MMIO / 裸机指针可能越界是合法的（规划 §5.4）。

---

## 5. 指令选择（按类型，不猜）

| 运算 | 有符号 | 无符号 |
|---|---|---|
| `<` `<=` `>` `>=` | `icmp slt` 等 | `icmp ult` 等 |
| `/` `%` | `sdiv` `srem` | `udiv` `urem` |
| `>>` | `ashr` | `lshr` |
| 加/减/乘 | `add` `sub` `mul` | 同 |
| 浮点比较 | `fcmp olt` 等 | — |

**符号性从 `types.signedness(TyId)` 查**——这是 Man 那个 bug 的直接解药。

---

## 6. 溢出与 trap（对齐 §5.9）

| 场景 | debug | release |
|---|---|---|
| 整数溢出 | `llvm.sadd.with.overflow` → 检查 → trap | 回绕（`add`） |
| 除零 | **永远**插检查 | 同 |
| `MIN / -1` | **永远**插检查 | 同 |
| 移位越界 | **永远**插检查 | 同 |

`trap` 的实现：调 `@llvm.trap()`（freestanding 下由 `#[panic_handler]` 接管）。

**MIR 只记"普通加法"**（设计 §5.5），profile 在 codegen 决定。

---

## 7. 控制流

| MIR | IR |
|---|---|
| `Goto` | `br label %bb` |
| `SwitchInt` | `switch i64 %x, label %otherwise [ i64 v, label %t ]` |
| `Return{Some}` | `ret` |
| `Return{None}` | `ret void` |
| `Unreachable` | `unreachable` |

**块名**：`bb0`、`bb1`…与 MIR 对应，便于对照阅读。

---

## 8. 函数与调用约定

- 内部函数：LLVM 默认 C 约定（Tier 1 够用）
- `extern "C"`：`declare` + C 约定
- `#[naked]`：`naked` 属性 + 只允许 `asm`
- `#[entry]`：加 `global` 符号名 `_start`（由链接脚本 ENTRY 指定）

**不生成** `main`。入口由 `#[entry]` 决定。

---

## 9. 运行时与 freestanding

裸机产物**只有这些**：

```
+ 用户代码
+ #[panic_handler]  （用户提供）
+ @llvm.trap / @llvm.memcpy 等 intrinsics（clang 内建）
- 没有 libc、没有 CRT、没有 __libc_start_main
```

`--freestanding`（默认给 `*-none` 目标）：

- 不链接 crt1.o / libc
- `-nostdlib -static -ffreestanding`
- 用用户给的链接脚本

---

## 10. `asm!`

MIR 的 `Rvalue::Asm { template }` → LLVM 的 `call void asm sideeffect "..."`。

**模板里的 `$N` 是 LLVM 的 `$N`**，所以直接透传；
操作数用 `in(reg)` 映射到 `"r"` 约束。v1 只支持 `reg` 类。

---

## 11. 验证顺序（每步都要过）

```text
1. MIR 验证器     ← 已有
2. 生成 IR 文本
3. llvm-as 校验   ← 语法必须合法
4. clang 编译     ← -O0 与 -O2
5. 运行 / QEMU    ← 行为正确
6. readelf 检查   ← 入口、段、无动态链接
```

**第 3 步是硬门**：任何 IR 语法错误都算 bug，不允许"人工修一下"。

---

## 12. 实现顺序

1. `llvm_ty` 映射 + 测试（对照 `layout_of`）
2. 模块骨架：`target datalayout`、`target triple`、函数声明
3. 语句/终结符生成（直线代码）
4. 算术/比较（符号性正确）
5. `llvm-as` 校验测试
6. 入口与 `--freestanding` 链接
7. QEMU 冒烟

---

## 13. 已知风险

| 风险 | 应对 |
|---|---|
| opaque pointer 的 GEP 写法 | 统一用 `ptr` + 字节偏移 |
| `llvm-as` 版本差异 | 锁定 LLVM 23，CI 校验版本 |
| 对齐 | 不手写 align 属性，除非 `repr(align)` |
| 死代码块 | MIR 验证器已保证有终结符 |
