# OQ-U-05 位域（GL-11a）设计 / 切片计划（2027-01-01）

> 状态：**S1–S6 已落（2027-01-01）**：S1 语法/校验 → S2 存储单元布局+常量宽度+`offset_of` 拒绝 → S3/S4 读写掩码/RMW/构造/禁取址借用/借用冲突可见 → S5 泛型/packed/align/Volatile·Mmio 边界/负例 → S6 规范回填（05/06/22/19；06 新增 §3.3.2.1）。**GAP-28/GL-11a 仍开（v1 不写收口）**：`const`/`static`/`const fn` 位域构造与读取、volatile/MMIO 位域显式 `E-UNSUPPORTED`；C 位域布局交叉验证/真实 MMIO 驱动回归未做。
> GAP-28 / GL-11a **不写收口**；本计划只记录设计目标与切片，不把未做项写成已实现。

## 1. 背景与定位

- 19 §4.10 OQ-U-05：字段级位宽（位域）设计缺口；GL-11a（编译期/静态/位域/const 泛型/const eval）必过项（22 章 GAP-28）。
- 目标场景：寄存器/MMIO/协议头/设备表/嵌入式紧凑布局（`u8`/`u16`/`u32`/`u64` 的位段）。
- 约束：不新增关键字；语法只扩展字段声明 `name: Base : Width`；布局/读写走既有 l-types → HIR → MIR → codegen 唯一来源；不新增 MIR/codegen 结构（能复用位运算/赋值即可）。

## 2. 语法（v1 已实现，S1）

```man
struct Flags {
    a: u8 : 1,
    b: u8 : 3,
    c: u8 : 4,
}
```

- 仅**命名结构体**字段；元组结构体（`struct S(u8)`）不支持位域。
- 基类型仅 `u8`/`u16`/`u32`/`u64`（无符号整数）；其他基类型（`i64`/`f64`/`bool`/`usize` 等）→ `E-UNSUPPORTED`（带消息“位域 `x` 的基类型必须是无符号整数 u8/u16/u32/u64”）。
- 位宽必须是常量表达式；S1 解析为常量表达式并校验字面量范围 `1..=bits(Base)`（`0`/超宽/负数 → `E-UNSUPPORTED`，消息“位域 `x` 的宽度 `N` 必须在 1..=`bits`”）；非常量宽度（引用 const / N+1 等）留给 S2 常量求值（S1 明确报错，不静默）。
- 解析通过后 S1 曾统一报 `E-UNSUPPORTED`（语义未实现）；**S2 起声明/布局可用**，但字段读写/构造仍显式 `E-UNSUPPORTED`（S3/S4 落地前不静默当普通字段）。
- dump（`--emit-ast` 等）按 `name: Base : Width` 写回；mono 泛型实例化保留 `bit_width`。

## 3. 语义目标（S2–S5 待实现；以下为设计约定，非现状）

### 3.1 显式存储单元与打包
- 按字段声明顺序扫描；**同基类型**的连续位域按 LSB-first 打包进同一存储单元（单元类型 = 基类型，`u8`=8 位 / `u16`=16 / `u32`=32 / `u64`=64）。
- 当前单元剩余位不足时开新单元；遇到**不同基类型**或**普通字段**先关闭当前单元再继续（不做跨基类型/跨普通字段合并）。
- **不做隐式跨字段重排**：布局确定、可预测；`offset_of` 对位域未定义（禁独立地址）。
- 存储单元在结构体字段序列中的位置 = 该组位域首次出现的位置；单元对齐 = 基类型自然对齐（`#[repr(packed)]`/`#[repr(align(N))]` 沿用现有布局规则）。
- 布局结果必须走 l-types `layout_of` 唯一来源；`size_of`/`align_of` 自动反映。

### 3.2 读（get）
- `s.f` → 读存储单元 `U`，`(U >> off) & mask`（`mask = (1 << w) - 1`；LSB 位序；基类型宽度内运算，无符号扩展）。
- 结果类型 = 基类型（`u8`/`u16`/`u32`/`u64`），值域 `0..=mask`。

### 3.3 写（set / read-modify-write）
- `s.f = v` → `U = (U & !(mask << off)) | ((v & mask) << off)`；保留同单元其他位域。
- 复合赋值 `s.f += v` 等：先读位域值，按基类型运算，再写回（溢出/截断规则与基类型一致）。
- 求值顺序：`s`（基表达式）只求值一次；RMW 读-改-写之间不插入用户代码。
- 构造 `S(a, b, ...)`：按逻辑字段顺序收参，打包写入各存储单元；缺参/多参诊断同普通结构体。
- 方法内 `self.f` 读/写同上（含 `&mut self`）。

### 3.4 禁止取址 / 借用
- `&s.f`、`&mut s.f` 拒绝（位域没有独立地址）：明确诊断（建议 `E-UNSUPPORTED` 或 `E-NOT-A-PLACE` 具体消息“不能对位域 `f` 取地址/借用；可读出到局部变量或用 setter 写回”）。
- 借用检查必须看不到“位域字段可独立借用”的假象；`&mut s` 整体借用/字段级借用规则照常。
- `offset_of(S, f)` 对位域拒绝（无独立偏移）；`size_of`/`align_of` 正常。

### 3.5 MMIO / Volatile 边界
- v1 只支持**普通结构体字段**的位域；`Volatile<T>`/`Mmio<T>` 包装类型的位域、`#[repr(C)]` 以外的特殊布局、设备寄存器 volatile 语义**不在 v1**：出现时明确 `E-UNSUPPORTED`。
- 位域读写的 RMW 在 volatile 上会引入额外读/写，v1 不做；MMIO 寄存器仍用显式 `Volatile<T>`/`Mmio<T>` 整字读写（现有能力）。
- 后续（若做）：volatile 位域需显式语义（每次读=一次 volatile 读；写=一次 volatile RMW），单独设计。

### 3.6 诊断
- 宽度越界/基类型非法：`E-UNSUPPORTED`（S1 已落）。
- 非常量/非 usize 宽度：`E-UNSUPPORTED` 或 `E-TYPE-MISMATCH`（S2 定）。
- 取址/借用位域、`offset_of` 位域：明确拒绝。
- 未实现的组合（泛型 struct 位域、`#[repr(packed)]` 位域等）必须显式报错，不静默。

## 4. 切片与现状

| 切片 | 内容 | 状态 |
|---|---|---|
| S1 | AST `FieldDecl.bit_width`；parser `name: Base : W` 解析；基类型/宽度字面量校验；dump；mono 透传；resolve 显式 `E-UNSUPPORTED`；`bitfields` 4 tests | ✅ 已落（2027-01-01） |
| S2 | l-types `FieldDef`/`StructDef` 位域元数据 + 存储单元布局；resolve 填充；常量表达式宽度求值（顶层 const / 算术）；`offset_of` 拒绝；codegen `%struct` 按物理单元生成 | ✅ 已落（2027-01-01） |
| S3 | checker：字段读写类型规则、构造打包、取址/借用拒绝（`&s.f`/`&mut s.f`）、`offset_of` 拒绝、借用冲突可见 | ✅ 已落（2027-01-01，与 S4 同提交） |
| S4 | lower.rs：读 `(U >> off) & mask`、写 RMW 展开、构造打包、复合赋值（复用既有 MIR 位运算/字节投影；不改 emit.rs）；`const`/`static` 构造显式拒绝 | ✅ 已落（2027-01-01） |
| S5 | 泛型 struct 位域（含泛型 impl、const 泛型参数作位宽）、`#[repr(packed)]`/`align`、`Volatile`/`Mmio`/`Cap<Mmio>` 显式边界、方法/模式/常量求值交互、负例/边界测试；顺带修复既有 `Volatile/Mmio` LLVM 类型缺陷（ISS-20270101-07） | ✅ 已落（2027-01-01） |
| S6 | 05/06/22/19 规范回填 + GAP-28 现状（仍 OPEN，不写收口）；代码审阅与最终验证后交 Lead | ✅ 已落（2027-01-01；GAP-28/GL-11a 仍开，不写收口） |

## 5. 已知限制 / 未做（截至 S5）

- **`const`/`static`/`const fn` 中的位域结构体构造 v1 显式 `E-UNSUPPORTED`**（运行期构造/读写已支持；不静默按逻辑字段产出错布局常量）。
- **`Volatile<T>`/`Mmio<T>`/`Cap<Mmio<T>>` 的 T 含位域 → 显式 `E-UNSUPPORTED`**（v1 不做 volatile 位域 RMW；MMIO 仍用整字读写）。
- 未初始化局部（`let mut u: Reg`）直接写位域 → 显式 `E-UNINIT-USE`（RMW 需先读存储单元；请先整体构造/赋值）。
- 复合赋值语法仅 `+= -= *= /= %=`（parser 既有）；lower 另支持位运算/移位但无对应语法入口。
- 未做：与 C 位域布局的交叉验证；真实 MMIO 驱动场景回归；`const fn` 中位域读写。
- 已做/已验证：同基类型连续 LSB 打包、换基类型/普通字段开新单元、剩余位不足开新单元、packed/align 布局、`size_of`/`align_of`、`offset_of` 拒绝（含 const/数组长度语境）、顶层 `const`/算术位宽、const 泛型参数作位宽（`N`/`8 - N`/`N + 5`，mono 实例化替换）；构造打包、读、写 RMW 保兄弟、截断、复合赋值、方法（`&self`/`&mut self`/泛型 impl）、泛型 struct 位域、嵌套/数组/`&mut` 引用/`&Reg` 读/`Box`/模式、`&s.f`/`&mut s.f` 拒绝、借用冲突可见、未初始化 RMW 拒绝、`const`/`static` 构造拒绝、`Volatile`/`Mmio`/`Cap<Mmio>` 含位域 T 拒绝、位域结构体 + 普通 volatile/mmio 字段整字读写。
- 顺带修复（既有缺陷，ISS-20270101-07）：`Volatile<T>`/`Mmio<T>` 的 LLVM 类型从 `{ i64, T }` 改回 `T`（结构体字段布局/读写错值）；回归 `crates/lanc/tests/volatile_field.rs`（2 tests）。
- 证据：`crates/lanc/tests/bitfields.rs`（14 tests）+ `crates/lanc/tests/volatile_field.rs`（2 tests）；规范回填：05（`FieldDecl`/OQ-U-05 状态）、06 §3.3.2.1（布局/读/写/构造/禁取址/v1 边界）、22 GAP-28 现状、19 §4.10 OQ-U-05 状态。
- 未做（明确）：C 位域布局交叉验证；真实 MMIO 驱动场景回归；`const fn` 中位域读写；`const`/`static` 位域结构体初始化（v1 显式拒绝）；独立复核。

## 6. 落点与依赖（供 S2+ 接手）

- 语法/AST：`crates/l-frontend/src/{ast.rs,parser.rs,dump.rs}`。
- 布局/类型：`crates/l-types/src/lib.rs`（`StructDef`/`FieldDef`/`layout_struct`）。
- HIR：`crates/l-hir/src/{resolve.rs,check.rs}`、`crates/l-mir/src/lower.rs`（字段读写/构造/借用拒绝）。
- 诊断：`crates/l-frontend/src/diag.rs`（若需新码，同步 18/l1）。
- 测试：`crates/lanc/tests/bitfields.rs`（扩为语义正负例）、`layout_builtins.rs`、`borrow_soundness.rs` 等回归。
- 不碰：`crates/lanc/src/dap.rs`（dap-debug 写域）、`std/`、`docs/manual/**`；`emit.rs` 如需改动先查 git 状态/协调。
