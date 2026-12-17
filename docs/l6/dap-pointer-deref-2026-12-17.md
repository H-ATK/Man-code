# DAP `evaluate *p` 标量指针解引用（2026-12-17，第 216 轮）

> 第 177 轮起 DAP 只能把指针局部变量显示为 `T *` + 16 位十六进制地址（不解引用）；
> `evaluate` 支持标量/路径/枚举 payload/嵌套 `Vec` 下标，但 `*p` 一直报“表达式语法错误”。
> 本轮在 `evaluate` 入口支持**单层标量指针解引用**，并明确报告不可解引用的情形。

## 1. 语义

- `evaluate *p`：`p` 是当前帧可见指针局部变量、类型为 `T *`（或 `*T`），`T` 是标量（`i8..i64`/`u8..u64`/`bool`/`char`/`f32`/`f64`）时，读取 `p` 的地址处 `T` 的值并返回 `(值, "T")`；
- 例：`let x = 7i64; let p: *const i64 = (&x) as *const i64;` → `evaluate *p` 返回 `result="7"`、`type="i64"`；
- 非指针局部变量（`*x`）→ 明确错误“`x` 不是指针（类型 `i64`），不能解引用”；
- 聚合 pointee 指针（`*const Point` / `&Point`）当前 DWARF 类型名仍是 `void *`（第 177 轮设计：聚合 pointee 不指具体类型）→ `evaluate *pp` 明确报“`void *` 没有具体被指类型，不能解引用”，不假装能解引用；
- `void *` 同理报错；不可读地址（读内存失败）→ 明确错误；`p` 本身仍显示地址（`0x...`，类型 `i64 *`）；
- 仅单层 `*p`：`**pp`、`*p + 1`、`*p.x`、指针强制转换等仍不支持（交给表达式求值报错）；`evaluate` 只读。

## 2. 实现（`crates/lanc/src/dap.rs`）

- 新增 `pointee_type_of(&str) -> Option<String>`：从 `T *`/`*T`/`*T`（去空白）推出 `T`；`void *`/`*void`/`void*` 返回 `None`；
- `evaluate` 处理器：在取 `locals` 后、原有字面量/局部/路径/标量表达式之前，识别 `expr` 以 `*` 开头且余下是单个局部变量名：
  - 局部不存在 → 交回原流程（仍报表达式语法错误）；
  - 非指针 → 返回明确错误；
  - `pointee_type_of` 为 `None` → 返回“没有具体被指类型”错误；
  - 从 `LocalEntry.value`（`0x` + 16 位十六进制）解析地址，调 `Debugger::typed_value_at(addr, &pointee, &aggregates, &enums)` 读值（标量用 `format_scalar`；枚举/结构体/聚合也可走同一函数，但当前聚合 pointee 拿不到类型名，故实际是标量）；
- 文件头注释同步更新（支持与明确没做）。

## 3. 回归（dap 22→23；全仓 1280→1281）

- `crates/lanc/src/dap.rs` 单元测试 `formats_pointer_addresses`：新增 `pointee_type_of("i64 *") == Some("i64")`、`("*Point") == Some("Point")`、`("void *") == None`、`("i64") == None`；
- `crates/lanc/tests/dap.rs::dap_evaluates_pointer_deref`（新，端到端 `-g` + DAP）：
  - 源码：`x=7i64`；`p: *const i64 = (&x) as *const i64`；`pt = Point(3,4)`；`pp: *const Point = (&pt) as *const Point`；`a = p as usize`、`b = pp as usize`（保持变量不被优化掉）；断点第 19 行 return；
  - `evaluate *p` → `success=true`、`type="i64"`、`result="7"`；
  - `evaluate *pp` → `success=false` 且含“没有具体被指类型”（聚合 pointee 的 `void *` 诚实报错）；
  - `evaluate *x` → `success=false` 且含“不是指针”；
  - `evaluate p` → 仍 `type="i64 *"`、`result="0x…"`；continue → exitCode 8；
- 既有 DAP 22 测试全过；dap 22→**23**、全仓 1280→**1281**；诊断码 99 不变。

## 4. 规范/文档

- DAP 设计/证据：`docs/l6/dap-pointer-deref-2026-12-17.md`、21 §202；待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 216 轮 = 74/80；目标 4/10）；
- 17 章 GAP-24 进展：`evaluate` 增 `*p` 标量解引用（仍非全部调试能力）。

## 5. 仍没做（不假装）

- 聚合 pointee 指针（`*const Point`/`&Point`）仍是 `void *`，不能 `*pp`；DWARF 指针 baseType 仍对聚合 pointee 用 `void`（改为真实 DIE 需处理自引用/递归类型，留后续）；
- `evaluate` 复合指针表达式（`*p + 1`、`*p.x`、`**pp`、`*p as`）、函数调用/浮点/char 表达式、寄存器求值；
- 指针在 Locals 里只显示地址（不解引用）；多帧/CFI、pause、词法块隐藏、跨平台/裸机；
- 其它 DAP 剩余（`Vec` 各层前 8 项、>32 数组后段等）；编译器/`lanc test` 剩余；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；Gate-L 未过、无发布。
