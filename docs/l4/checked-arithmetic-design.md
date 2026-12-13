# L4 收尾：检查算术与 panic 设计

> 规划 §0.4 的交接项。**先定形状，再动代码。**
>
> 三个 P0 要先认清：
> 1. `codegen` 里 `Statement::Assert` 是**空实现**——断言被静默丢弃
> 2. `lower` 的 `Div/Rem/Shl/Shr` 没有任何检查
> 3. profile（debug/release）在 MIR 里看不见

---

## 1. 为什么 `Assert` 不能是块中间的语句

MIR 的不变量：**每个基本块有且仅有一个终结符**。

`Assert` 若作为语句插在块中间，codegen 只能就地插 `br`，等于把块劈开——
后半段语句失去归属，或者被迫补一个隐式块。两种都会破坏不变量。

**结论**：检查必须是**控制流**，由 lowering 切成块：

```
bb0:
    %ne = icmp ne i32 %b, 0
    switch i1 %ne, label %trap [ i1 1, label %bb1 ]
bb1:
    %r = sdiv i32 %a, %b
    ...
trap:
    call void @l.panic()
    unreachable
```

`--emit=mir` 里能直接看到这三个块——**语义在 MIR 可见**，而不是藏在 codegen 里。

---

## 2. 降级器要能中途切块

现在的 `FnBuilder` 只顺序追加语句。需要两个原语：

```rust
/// 在当前流位置插入一个条件分支，返回 "条件成立" 的新块。
/// 条件不成立时跳到 `fail` 块。
fn branch_on(&mut self, cond: Operand, fail: BlockId) -> BlockId;

/// 新建失败块（收集到函数的 trap 列表里），返回块号。
fn trap_block(&mut self) -> BlockId;
```

所有失败块在收尾时统一填：`call void @l.panic(); unreachable`。

**同一条检查只建一个失败块**（函数级复用），避免块爆炸。

---

## 3. 各项检查的形状

| 运算 | 检查 | 何时 |
|---|---|---|
| `a / b`、`a % b` | `b != 0` | **永远** |
| `a / -1`（有符号，`a == MIN`） | `!(a == MIN && b == -1)` | **永远** |
| `a << b`、`a >> b` | `b < 位宽` | **永远** |
| `a + b`、`a - b` | 溢出 | **所有 -O 级别检查**（D70）；`unchecked` 假设不溢出；`Wrapping<T>` 回绕 |
| `a * b` | 溢出 | **v1 未实现**（见 §8 已知不足） |

**为什么除零/移位永远检查**：LLVM 里除零、`sdiv` 溢出、移位越界都是 **UB**，
没有「回绕」这种有定义的行为可选。要么检查，要么 UB（违反 §5.9）。

**为什么溢出可以 debug 才查**：回绕是**有定义**的模运算，不是 UB。
debug 查是为了抓 bug，release 不查是为了性能——两者都合规范。

---

## 4. profile 在 lowering 决定，不在 codegen

MIR 的 `BinOp` 已有 `CheckedAdd` / `WrappingAdd` 等变体。
**lowering 按 profile 选择具体变体**：

```
debug:   a + b  →  BinOp::CheckedAdd   →  生成 overflow 检查
release: a + b  →  BinOp::WrappingAdd  →  直接 add
```

代价：切 profile 要重新降级。收益：**MIR 自解释**，
`--emit=mir` 能看到究竟是 checked 还是 wrapping，codegen 只需翻译。

`lanc` 增加 `--debug-assertions` / 由 `-O0` 隐含开启；
默认 `-O0` 开、`-O2` 关（与 Rust 一致）。

---

## 5. panic handler

### 符号与约定

| 项 | 值 |
|---|---|
| 声明 | `#[panic_handler] fn on_panic() !` |
| LLVM 符号 | `l.panic`（固定名，不加后缀） |
| 调用约定 | C 约定、无参数、`noreturn` |
| 缺失时 | **编译期报错**，不能静默用 `llvm.trap` 顶替 |

### 生成

```llvm
declare void @l.panic() noreturn

trap:
  call void @l.panic()
  unreachable
```

`@llvm.trap` **只作最后兜底**：当 `#[panic_handler]` 不存在且用户明确要求
`--freestanding` 时，报错而不是悄悄 link trap。

### 为什么必须报错

用 `@llvm.trap` 顶替 panic handler，等于把「用户定义的失败行为」换成
「CPU 异常」——在裸机上就是三重故障重启，**没有任何可诊断信息**。
这和 L0 失败模型里「失败必须可行动」直接冲突。

---

## 6. 验收

| 测试 | 判据 |
|---|---|
| `--emit=mir` | 除零检查以 `switch`/`br` 出现在 MIR 里 |
| MIR 验证器 | 失败块有终结符；trap 块 `unreachable` |
| QEMU：除零 | 内核调用 panic handler（写串口标记后停机），不是三重故障 |
| QEMU：`MIN / -1` | 同上 |
| QEMU：移位越界 | 同上 |
| 溢出 debug | `-O0` 下 `127i8 + 1i8` 走 panic |
| 溢出（旧 release） | 历史：`-O2` 回绕；**D70 已撤销**，默认 panic；显式 `--overflow-checks=off` 才回绕 |
| O0/O2 一致 | 非溢出路径行为相同 |
| 无 panic handler | 编译报错，错误码 `E-NO-PANIC-HANDLER` |

**没有这几条，不许标 L4 完成。**

---

## 7. 实施顺序

1. `FnBuilder` 加 `branch_on` / `trap_block`（先写单测：切出来的块有终结符）
2. lowering：`Div`/`Rem` 生成检查
3. lowering：`Shl`/`Shr` 生成检查（位宽从 `TyId` 查）
4. lowering：溢出按 profile 选 `Checked*` / `Wrapping*`
5. MIR：删掉块中间的 `Statement::Assert`（或改成只作调试标注）
6. codegen：失败块调 `@l.panic`；`CheckedAdd` 用 `llvm.sadd.with.overflow`
7. 诊断：`E-NO-PANIC-HANDLER`
8. 测试：上表逐条

---

## 8. 已知不足（v1）

**乘法溢出未检查。** 加减可以用位技巧判定：

```
有符号 a+b: ((a ^ t) & (b ^ t)) < 0
有符号 a-b: ((a ^ t) & (a ^ b)) < 0
无符号 a+b: t < a
无符号 a-b: a < b
```

乘法没有等价技巧，需要 `t / a != b`（并处理 `a == 0`）。
在补上之前，**debug 构建下乘法溢出是静默回绕**——
D70 已把默认改为所有级别检查；本段是旧 F-4 历史，不是现行语义。

## 9. 实施结果（2026-12-09）

| 项 | 状态 |
|---|---|
| 除零 / 取余零 | ✅ CFG 检查，QEMU 实测走 panic |
| 移位越界 | ✅ |
| `MIN / -1` | ✅ |
| 加减溢出（debug） | ✅ QEMU 实测：`MAX+1` → panic |
| 加减回绕（release） | ✅ QEMU 实测：`MAX+1` → 继续执行 |
| 乘法溢出 | ⬜ 已知不足 |
| `#[panic_handler]` | ✅ 符号 `l.panic`，缺失报 `E-NO-PANIC-HANDLER` |

**顺带修掉**：`resolve` 里函数 id 用了 `hir.fns.len()`（此时为空），
导致所有函数 FnId 都是 0——跨函数调用会调用错误的函数。