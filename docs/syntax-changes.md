# Man 语法变更总表

> 记录**你明确说过/批准过的每一条语法决定**，按时间与主题整理。
> 最后一节是 **L 规划与早期决定的冲突清单**——这些地方以 L 规划为准。

---

## 一、v0.1 基座（最初定的）

| # | 决定 | 说明 |
|---|---|---|
| 1 | **换行断句，不用分号** | `;` 不是语法的一部分 |
| 2 | **`@` 只用于字符串插值** | `"x = @a"`；不用 `$`/`{}` |
| 3 | **`print` 是语句** | 不是函数调用，不需要括号 |
| 4 | **括号只用于分组与精确调用边界** | `f(a, b)` vs `f a, b` |
| 5 | **两种调用形态** | 紧贴 `f(a,b)`；裸调用 `f a, b`（逗号分隔、吃到行尾） |
| 6 | **无隐式转换、无隐式拓宽** | `i32` 赋给 `i64` 报错，必须 `as` |
| 7 | **字面量落位** | `let x: u8 = 3` 合法；超范围报错 |
| 8 | **无隐式真值** | `if 1` 是错误，必须 `if x != 0` |

---

## 二、指针（你一次性批准了五条 + 嵌套规则）

| # | 决定 |
|---|---|
| 9 | **`*T` 单一指针类型，可空**（不引入安全引用） |
| 10 | **`&x` 取地址不需要 `unsafe`** |
| 11 | **`*p` 解引用必须进 `unsafe`** |
| 12 | **`null` 成为关键字** |
| 13 | **指针比较 `==` / `!=` 不需要 `unsafe`**（安全检查不该要特权） |
| 14 | **`int as *T`、`p as i64`、`*T as *U` 必须进 `unsafe`** |
| 15 | **指针算术只做 `p ± n`**；不做 `p - p`、不做大小比较 |
| 16 | **`unsafe { }` 块**；允许嵌套 |
| 17 | **嵌套分级**：低危（`*p` 读写，有运行时检查兜底）允许嵌套；高危（转换、指针算术）必须在**最外层** `unsafe` |
| 18 | **空指针 + 对齐检查默认开**，在 `unsafe` 内也保留 |

---

## 三、结构体与下标

| # | 决定 |
|---|---|
| 19 | **`struct Name { field: Type, ... }`**，字段顺序即布局顺序 |
| 20 | **构造复用调用语法**：`Point(1, 2)`，按位置对应字段（不发明 `Point { x: 1 }`） |
| 21 | **字段访问 `p.x`**；写 `p.x = v` 需要 `let mut` |
| 22 | **`*Point`、`(*p).x`**（显式解引用，不做自动解引用） |
| 23 | **下标 `p[i]` 等价于 `*(p + i)`**，需要 `unsafe`，不做边界检查 |
| 24 | **`size_of(T)` / `offset_of(T, field)`** 编译期常量 |

---

## 四、MMIO 与后续补充

| # | 决定 |
|---|---|
| 25 | **`volatile { }` 块**：块内指针访问是硬件 I/O，不许优化（选块，不选类型限定） |
| 26 | **函数调用可以单独成句**：`poke(p, 7)`（`-> void` 的函数） |
| 27 | **窄标量参数与返回值**：`fn f v: u32 -> u8` |

---

## 五、L 规划带来的语法（**覆盖上面的部分**）

来源：`C:\Users\20823\Desktop\新语言设计路径.md`

### 5.1 函数

```text
fn add(a: i64, b: i64) i64 { a + b }     // 返回类型在参数表后，不用 ->
fn ping() { }                             // 无返回值就省略
fn parse(src: &str) Result<Ast, Error> { ... }
fn(i64, i64) i64                          // 函数类型同样顺序
```

| # | 决定 |
|---|---|
| 28 | **取消 `->`**，返回类型写在参数列表后 |
| 29 | **取消裸调用**，调用必须带括号 `f(a, b)` |
| 30 | 库调用 `lib::func(a)`（规范）；`lib.func()` 只做糖 |
| 31 | 覆写必须写 `#[override]`，否则 `E-SHADOW-WITHOUT-OVERRIDE` |
| 32 | `match` 分支仍用 `=>`（它是分支分隔符，与 `->` 无关） |

### 5.2 关键字（≤40）

```text
let mut fn return if else while for in loop break continue
struct enum match impl trait use mod const static
unsafe extern asm as true false
```

`domain`/`task`/`entry`/`interrupt` 用**属性**，不进关键字。

### 5.3 类型

| # | 决定 |
|---|---|
| 33 | **`*const T` / `*mut T`** 取代单一 `*T`；仅 `unsafe`，可空 |
| 34 | **`&T` / `&mut T`** 安全引用；非空；词法生命周期 |
| 35 | **`[T; N]` 数组**；**`&[T]` 切片**（ptr+len，边界检查） |
| 36 | **`enum`** tagged union + **`match` 穷尽** |
| 37 | **`str` 是 `&str`（ptr+len），不是 NUL 结尾**；C 字符串用 `CStr`/`c"..."`，只在 FFI 边界 |
| 38 | **安全代码没有 `null`**，可空用 `Option<&T>` |
| 39 | `Cap<T>` / `UserPtr<T>` / `UserSlice<T>` 进类型系统 |
| 40 | 默认 `repr(C)` 布局；`#[repr(packed)]` / `#[repr(align(N))]` 显式 |
| 41 | 单态化泛型 + 简单 trait（静态分发）；`dyn` 放 L9 |

### 5.4 语句与表达式

| # | 决定 |
|---|---|
| 42 | **保留 `@` 插值**（§7.7，Kotlin `$` 风格）：只在字符串字面量内；`@name` 与 `@{expr}`；`@@` 转义；含插值的字面量类型是 `Format`，只能给 `print`/`log`/`format` 用 |
| 43 | **`print` 不再是语句**，改成库函数（`core` 无 I/O） |
| 44 | **`loop` 关键字**；带标签的 `break`/`continue` |
| 45 | **`Result<T,E>` + `?`**；无异常、无 unwinding |
| 46 | **不做 `goto`、不做 `defer`**（用 `Drop`/显式作用域） |
| 47 | **`const NAME: Type = expr`** 编译期求值；不能是函数 |
| 48 | **路径统一 `::`**；`.` 只做函数调用糖 |

### 5.5 属性与内建

```text
#[repr(C)] #[repr(packed)] #[repr(align(N))]
#[entry] #[interrupt] #[naked]
#[domain(user)] #[link_section("...")] #[no_mangle]
#[no_alloc] #[alloc]
#[opaque] #[internal] #[override] #[unsafe(reason = "...")]
#[panic_handler] #[global_allocator] #[used]
#[inline] #[cold] #[must_use] #[deprecated]
#[cfg(...)] #[derive(Eq, Ord)]
```

| # | 决定 |
|---|---|
| 49 | **`asm!("...")`** 形式的内联汇编；只在 `unsafe`/`#[naked]`/`#[interrupt]` |
| 50 | `#[naked]` 函数体只允许 asm；`#[interrupt]` 由编译器生成保存/恢复 |
| 51 | `size_of::<T>()` / `align_of::<T>()` / `offset_of(T, f)` 编译期内建 |
| 52 | **入口不硬编码 `main`**，用 `#[entry]` |

### 5.6 模块与库

| # | 决定 |
|---|---|
| 53 | **`.mans` 项目库**：顶层函数/常量/类型**默认公开，不写 `pub`** |
| 54 | **`.man` 文件**：顶层项**文件内有效**，不导出 |
| 55 | **`mod` 只允许 inline**；`mod foo;` v1 报错 |
| 56 | 跨文件共享只能通过 `.mans`；`use math::PI` |
| 57 | `#[internal]` 默认公开、显式内部；跨包访问报 `E-ITEM-INTERNAL` |
| 58 | `#[opaque]` 字段私有，只能由本库构造 |

### 5.7 字符串插值（§7.7，2026-12-09 恢复）

```text
let name = "Man"
print "Hello, @name!"
print "next = @{n + 1}"
print "@@name 原样输出"        // 输出：@name 原样输出
```

| # | 规则 |
|---|---|
| 42a | 只在**字符串字面量**里生效；`@` 出现在字符串外是错误 |
| 42b | `@name` 只接受标识符；字段/下标/调用用 `@{expr}` |
| 42c | `@{expr}` 任意表达式；类型限整数 / `str` / `bool`（浮点以后） |
| 42d | `@@` 转义为字面量 `@` |
| 42e | 含插值的字面量类型是 **`Format`**；`print`/`log` 直接消费，不建中间 `String` |
| 42f | 要保存必须写 `format("x=@x")` 返回 `String`（显式分配）；`let s = "x=@x"` 报 `E-FORMAT-NEEDS-FORMAT` |
| 42g | `Format` 只能传给 `print`/`log`/`format`；不能存储/拼接/返回/当 `str` |
| 42h | 编译期解析格式串，不做运行时解析；类型不符报 `E-FORMAT-TYPE` |
| 42i | `@` **不是关键字**，不增加关键字数量，不改变调用语法 |
| 42j | `print`/`log` 是编译器已知的格式化 API，不是用户重载 |

---

## 六、⚠️ 冲突清单（L 规划覆盖早期决定）

这几条**早期定过、现在被推翻**，以 L 规划为准：

| 早期（v0.1–v0.5） | L 规划 | 影响 |
|---|---|---|
| 裸调用 `f a, b` | **取消**，只许 `f(a, b)` | 解析器简化，去掉"裸调用吃到行尾" |
| ~~`@` 字符串插值~~ | **已恢复**（§7.7），但加了 `Format` 类型约束 | 插值回到词法；`let s = "x=@x"` 报错，要写 `format("x=@x")` |
| `print` 是语句 | **库函数** | 语句表去掉 `print` |
| `->` 返回箭头 | **取消**，`fn f(a) T` | 全部分类函数签名 |
| `*T` 单一可空指针 | `*const T`/`*mut T` + `&T`/`&mut T` | 类型系统重做 |
| `null` 关键字 | 安全代码无 `null`（用 `Option`） | 类型系统重做 |
| `str` = NUL 结尾指针 | `&str` = ptr+len | 字符串模型重做 |
| 无枚举/match | `enum` + `match` 穷尽 | 新增主要特性 |
| 单文件 | `.mans` 模块 | 编译器新增库索引 |
| 无泛型/trait | 单态化泛型 + 简单 trait | 新增 |
| 整数检查默认全开 | 所有 -O 级别检查（D70）+ `unchecked` 性能承诺 / `Wrapping<T>` wrap | 语义改 |
| `unsafe { }` 是声明 | 函数级契约 + 块级理由 `#[unsafe(reason)]` | 属性系统 |
| Man 依赖 `printf`/`puts` | `core` 无 I/O，`#![no_std]` 默认 | 运行时要重写 |

---

## 七、没变的（连 L 也保留）

- **换行断句，无分号**
- **无隐式转换、无隐式真值、无隐式解引用**
- **一种概念一种写法**
- **溢出绝不 UB**（回绕是有定义的，不是 UB）
- **每个构造都要能回答：报错 / 错值 / UB**
- **`unsafe` 内的错误要有契约 + 测试**

---

## 八、语义冻结（原待定，2026-12-09 已定）

以 `docs/l0/01-failure-model.md` §2/§5 为准：

| # | 决定 | 失败类别 | 说明 |
|---|---|---|---|
| 1 | **整数溢出** | B / 有定义 | 所有 -O 级别检查（D70）；`unchecked` 假设不溢出；`Wrapping<T>`/`wrapping_*` 显式回绕；除零、`MIN / -1`、移位越界永远 trap |
| 2 | **能力撤销后使用** | **B** | trap/fault；syscall 返回 `E-CAP-REVOKED`；MMIO 映射解除；不是 UB |
| 3 | **`as` 转换** | 有定义 / B | 整数转整数截断；浮点转整数 NaN/越界 panic；`checked_as` 显式报错；不饱和 |
| 4 | **布局 repr** | **A** | v1 只允许 `repr(C)`/`packed`/`align`；`repr(Rust)` 报 `E-REPR-UNKNOWN`；字段重排不提供 |

理由：

- 回绕是**规范行为**，不是 UB；需要算术真值用 `checked_*`。
- 除零/`MIN / -1`/移位越界不能回绕，也不能 UB，必须 trap。
- 能力撤销是安全模型核心；trap 比 UB 可预测。
- `as` 浮点越界 panic，不静默饱和——饱和会掩盖数据问题，和 P0"静默错值"冲突。
- v1 只 `repr(C)`，布局可预测；以后 `repr(optimized)` 明确不是 ABI。

**仍未定**：数组越界 panic 是否带长度+下标（默认都带）。
