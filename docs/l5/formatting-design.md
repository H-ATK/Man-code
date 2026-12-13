# L5 格式化与输出 sink 设计

> 规划 §7.8 + §0.5「L5-format」。**先写这份文档，再写 `@` 的代码。**
>
> 规划的硬规则：
> **禁止**把 `print` 写死到 `stdout`/`printf`；内核不能依赖 libc。
> **不要**先写 `@` 的 `print` codegen，再回头补 sink。

---

## 1. 问题：格式化 ≠ 输出

`Format` 是**编译期**的格式描述（`"x=@x"`），它本身不知道自己会被写到哪：

- 用户态有 stdout，没有 UART
- 内核有 UART，没有 stdout
- `core`（无 I/O）两者都没有

如果把 `print` 实现成"调用 printf"或"写 fd 1"，内核就用不了；
如果实现成"内部先拼成 String"，就违反「无隐藏成本」（凭空分配）。

**所以必须把「格式化」和「输出去向」分开。**

---

## 2. 架构（规划 §7.8）

```text
Format（编译期格式字面量）
  ↓
fmt::write(sink, fmt) → Result<(), Error>    // 编译器在调用点展开的原语
  ├─ String sink  → format(fmt) String       （std，显式分配）
  ├─ buffer sink  → format_into(&mut [u8])   （core/内核，无堆）
  ├─ stdout sink  → print/log                （用户态平台门面）
  └─ UART sink    → kprint/console::print    （内核平台门面）
```

### 2.1 核心 API（规划原文）

```text
trait Write {
    fn write_str(&mut self, s: &str) Result<(), Error>;
}

fn fmt::write<W: Write>(w: &mut W, fmt: Format) Result<(), Error>;
fn format(fmt: Format) String;                                     // std，分配
fn format_into(buf: &mut [u8], fmt: Format) Result<usize, Error>;  // 无堆
fn print(fmt: Format);                                             // 用户态门面
fn log(fmt: Format);                                               // 日志门面
fn try_print(fmt: Format) Result<(), Error>;                       // 可恢复版本
fn kprint(fmt: Format);                                            // 内核门面（UART）
```

### 2.2 关键规则

| # | 规则 | 理由 |
|---|---|---|
| 1 | `Format` 只能由含 `@` 的字面量产生 | 它是编译期描述，不是运行期值 |
| 2 | 只能传给 `fmt::write`/`print`/`log`/`format`/`format_into`/`kprint` | 没有布局，不能存/返回 |
| 3 | `fmt::write` 在**调用点展开** | 不做运行期格式串解析 |
| 4 | `Write` 是 `core` 的**静态 trait**，v1 单态化，不用 `dyn`/闭包 | 内核不能用堆，也不能有间接调用开销 |
| 5 | `print`/`kprint` **不建中间 String**；只有 `format` 分配 | 无隐藏成本 |
| 6 | 写失败：默认 abort/panic，`try_print` 返回 `Result` | 失败必须可行动（L0 §5.9） |

---

## 3. 与当前代码库的差距（**诚实版**）

规划的设计是对的，但它的依赖比"实现个 `@`"深得多。逐条核对：

| 需要的能力 | 现在有吗 | 说明 |
|---|---|---|
| `Format` 作为类型 | ❌ | 本阶段要加 |
| `@` 的词法/语法 | ⚠️ | lexer 保留 `@`，parser 未解释 |
| `trait Write` + 泛型 + 单态化 | ❌ | 只有 `Cap<T>`，**无用户泛型/单态化** |
| `String`（堆） | ❌ | 无 allocator，`std` 还没有 |
| `&mut [u8]` 切片 | ❌ | 只有 `[T; N]` 数组；切片类型未实现 |
| `Result<(), Error>` | ❌ | 无 Result 类型 |
| `&mut self` 方法 / `impl` | ❌ | 无方法语法 |
| `&mut W` 跨函数可变引用 | ⚠️ | 语法有 `&mut T`，未验证跨函数 |

**结论**：`fmt::write<W: Write>(w: &mut W, ...)` 这一行，需要
**泛型 + 单态化 + trait + 方法 + Result**——这是 L2/L3 级别的一大块，
不是 L5 阶段顺手能补的。

---

## 4. 分阶段落地（本阶段只做第 1 段）

### 阶段 A：`Format` 与 `@` 语法（**本次做**）

**范围**：只做**解析与类型检查**，完全不涉及输出。

- `Format` 进 `TypeTable`（新 `TyData::Format`）
- lexer：字符串字面量里识别 `@name`、`@{expr}`、`@@`
- AST：`Expr::FormatStr { parts: Vec<FormatPart> }`
- 类型规则：
  - `"x=@x"` → `Format`
  - `"plain"` → `str`（不变）
  - `@{expr}` 的类型必须是整数 / `str` / `bool`，否则 `E-FORMAT-TYPE`
  - `@name` 必须是已绑定的局部/参数，否则 `E-UNDEFINED`
  - `let s = "x=@x"` → `E-FORMAT-NEEDS-FORMAT`
  - `Format` 出现在其他位置（参数/返回/字段/赋值右值）→ `E-FORMAT-MISUSE`
- 不生成任何代码：**本阶段 `Format` 值不能离开这三种上下文**，
  所以 codegen 只需要在遇到 `Format` 时报错（不该发生）。

**为什么先做这段**：它把语义定死，且零依赖。
后面无论 sink 怎么实现，`@` 的语法和类型规则都不用改。

### 阶段 B：无堆 sink（`format_into`）

**前置**：切片 `&mut [u8]`。
**做法**：编译器把 `Format` 展开成一串 `write_str`/`write_int` 调用，
写进定长缓冲区，返回写入长度。

**已实现（2026-12-13，第 99 轮）**：签名 `format_into(buf: &mut [u8], fmt) -> Result<usize, usize>`
（D59）：`Ok(写入字节数)` / `Err(所需字节数)`；容量不足时**不越界写**（`Err` 时缓冲区内容未定义）。
`&mut 数组` 实参按 L8 的 unsizing 强转成 `&mut [u8]`（与普通函数参数同一条规则）。
codegen 每个片段走 `@__man_fmt_copy` / `@__man_fmt_{i64,u64,bool,f64}`：**放得下才写**，
累计 pos 后由 `pos <= cap` 造 `Ok`/`Err`（tag 0/1）；全部是内部 helper，不引 CRT/堆。
字符串/整数/布尔/浮点（与阶段 D 同一套 6 位小数规则）都支持。

### 阶段 C：UART sink（`kprint`）

**前置**：无（L5a 的 UART 驱动已可用）。
**做法**：`kprint(fmt)` → 展开成对 UART 的写调用。
这是内核第一个「真正的输出」，也是 L5b 打印诊断要用到的东西。

**已实现（2026-12-13，第 100 轮，D60）**：`kprint(fmt)` 写 **COM1（0x3F8）**，`outb` 逐字节。
**只在 `x86` + `--freestanding` 目标可用**：`Target` 新增 `arch` / `freestanding` 两个字段
（布局仍只看 `pointer_bits`），由 **checker** 拒绝其它目标（`E-UNSUPPORTED`），不留给 codegen。
整数/浮点/布尔复用阶段 B/D 的 `fmt_*` 缓冲 helper（无堆、无 CRT）。
**链接契约**：helper 函数体现在排在所有用户函数**之后**——`.text` 顺序 = IR 定义顺序，
helper 排在 `_start` 前面会让 freestanding 镜像的入口偏移（`ld.lld` 断言当场失败）。

### 阶段 D：`String` / `stdout` sink（`format` / `print`）

**前置**：`String` + allocator（L8 的 `std`）。
**做法**：`format` 分配并返回 `String`；`print` 写 stdout。

**已实现（2026-12-13，第 98 轮）**：片段类型 = 整数 / `bool` / `&str` / **浮点**。
浮点规则（`FormatPart::Float`，`f32` 先 `fpext` 成 `f64`）：
十进制、最多 **6 位小数**、四舍五入、去尾零（`1.5` / `0.333333` / `3`）；
`|x| ≥ 2^64` 用指数形式（`1e20`）；特殊值固定拼写 `NaN` / `inf` / `-inf`；`-0.0` 输出 `-0`。
**不依赖 CRT**：`__man_string_push_f64` / `__man_push_fixed6` 用纯整数+浮点指令展开
（不走 `snprintf`），freestanding 与 host 同一条路径（真正的 freestanding 限制仍来自
`String` 的分配器，见 §3）。

### 阶段 E：把 `print`/`kprint` 接到 `fmt::write`

**前置**：泛型 + 单态化 + trait。
**做法**：把当前硬编码的展开路径改成通过 `Write` trait 单态化。

> **重要**：阶段 A–D 都不需要 trait/泛型——因为编译器可以直接展开到
> 具体的 sink 函数。只有阶段 E 才需要真正的 `dyn`-free 泛型。
>
> 这样规划的设计目标（`fmt::write<W>`）在最终形态上成立，
> 而中间阶段不会为了"形状好看"提前引入泛型。

---

## 5. 失败语义（L0 §5.9 对照）

| 情况 | 行为 | 类别 |
|---|---|---|
| `@` 出现在字符串外 | 词法/语法错误 | 报错 |
| `@{expr}` 类型不支持 | `E-FORMAT-TYPE` | 报错 |
| `@name` 未定义 | `E-UNDEFINED` | 报错 |
| `let s = "x=@x"` | `E-FORMAT-NEEDS-FORMAT` | 报错 |
| `Format` 当普通值用 | `E-FORMAT-MISUSE` | 报错 |
| 格式串里 `$N` 与参数不匹配 | `E-FORMAT-ARG-COUNT` | 报错 |
| 输出写入失败 | abort/panic（`try_print` 可恢复） | 运行期 |

**没有一条是"静默错值"**——这是本设计必须守住的底线。

---

## 6. 验收（阶段 A）

| 测试 | 判据 |
|---|---|
| `"x=@x"` 的类型 | `Format`（`--emit=mir` 能看到） |
| `"plain"` 的类型 | 仍是 `str` |
| `let s = "x=@x"` | `E-FORMAT-NEEDS-FORMAT` |
| `"x=@y"`（y 未定义） | `E-UNDEFINED` |
| `@{struct 值}` | `E-FORMAT-TYPE` |
| `@@name` | 解析成字面量 `@name`，不是插值 |
| `@` 在字符串外 | 语法错误 |
| 回归 | 721 条测试全绿 |

---

## 7. 非目标（本次不做）

- 不做 `print`/`log`/`kprint` 的任何 codegen（阶段 C/D 才做）
- 不做运行期格式串解析（规划明令禁止）
- 不做 `String`
- 不做 `{}` 位置参数（v1 只有 `@`）
- 不引入新关键字（`@` 不是关键字）

---

## 8. 与规划的关系

规划 §7.8 描述的是**最终形态**（`trait Write` + 单态化）。
本文档把它拆成 A–E 五个阶段，理由是：

1. 最终形态依赖泛型/单态化/trait，这些是 L2/L3 的能力，不能倒过来先做；
2. 阶段 A 零依赖，可以立刻把语义定死；
3. 阶段 B/C 用"编译器直接展开到具体 sink"，**同样满足"不写死 stdout"**；
4. 阶段 E 只是把展开目标从"具体函数"换成"单态化的 `W`"，语义不变。

**没有偏离规划，只是把"最终形态"和"可达路径"分开写清楚。**
