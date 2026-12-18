# DAP 复合指针表达式（2026-12-18，第 231 轮）

> 第 228 轮支持连续 `*` 前缀逐层解引用 `**pp`；待修清单 DAP 剩余里的“复合表达式”仍列
> `(*pp).x`、`*p + 1`、`*h.p.x`。本轮做其中三种（不引入通用表达式解析器/函数调用）：
> 1. **括号解引用后接成员/下标**：`(*pp).x`、`(**pp).x`、`(*h.p).x`；
> 2. **解引用结果参与整数/bool 标量表达式**：`*p + 1`、`*p * 2`、`*p == 7`（右侧可含局部变量）；
> 3. **路径中指针自动解一层**：`p.x`（p: `*const Point`）、`pp.x`、`h.p.x`、`*h.p.x`。

## 1. 语义

- 前缀 `*` 仍按连续个数逐层解引用（至多 8 层）；`void *`/非指针/空指针/层数超过实际 → 明确报错。
- **括号形式**：`(` + `*`×N + 目标（局部名或成员/下标路径）+ `)` + 可选后缀 `.field`/`[i]`；先对目标解 N 层，再从解引用得到的地址/类型继续走后缀（复用 `walk_segs`）；`(*pp)` 不带后缀仍返回解引用值/类型。
- **标量组合**：`*<目标> <op> <tail>`（要求 `*` 与目标之间无空白、目标后空白、`op` 为 `+ - * / % < > = ! & |` 之一）；先解引用得到值（必须是整数/bool/char 标量），拼成 `<值> <tail>` 交给既有 `eval_expression`（右侧可引用局部变量、可继续算术/比较/逻辑）；例如 `*p + 1`→`7 + 1`=8、`*p == 7`→true。
- **路径自动解一层**：`eval_path`/`walk_segs` 在每段（`.field`/`[i]`）之前，若当前类型是指针且有具体 pointee（`T *`，非 `void *`），读当前指针值当地址并解一层（至多 8 层；空指针报错），再继续按字段/下标解析；基目标也可以是指针局部（`p.x`、`pp.x`）。因此：
  - `p.x`（`p: *const Point`）→ `3`；
  - `h.p.x`（`h.p: *const Inner`，`Inner.x: *const i64`）→ `i64 *` 地址；
  - `*h.p.x` → 路径 `h.p.x` 自动解 `Inner` 后取指针字段，再解引用 → `7`；
  - `pp.x`（`pp: *const Point`）→ `3`。
- 仍不做：`(*pp).x + 1`（括号形式后接算术）、`*p + *q`（右侧含解引用）、`*p.f()`/函数调用、浮点/char 表达式、寄存器求值；负值参与组合时按既有 `eval_expression` 能力（见仍没做）。

## 2. 实现（`crates/lanc/src/dap.rs`）

- 新增 `parse_hex_value`（`0x…`→`u64`；指针值解析/空指针检查共用）；
- 从 `eval_path` 抽出 `walk_segs(addr, ty, value, segs, aggregates, enums)`：
  - 每段前 `while is_pointer_type(&ty)` 自动解一层（`pointee_type_of` + `typed_value_at` + 空指针/8 层上限检查）；
  - 段逻辑保持原样：结构体字段、枚举 payload 合成结构体字段、`len`、固定数组/`Vec`/切片下标（含 `Vec<&T>` 元素解引用）；
- `eval_path`：基目标若 `entry.aggregate` 为空但类型是指针，则取指针值为起始地址（否则仍报“不是聚合/序列”）；再调 `walk_segs`；
- `evaluate`：
  - `paren_deref`：识别 `(...)` 内 `*`×N + 目标 + 后缀；逐层手动解引用（记下最后一次地址），无后缀直接返回，有后缀调 `walk_segs`；
  - 非括号 `*` 分支：`rest` 按首个空白切成 `target` + `tail`；`tail` 为空走原逐层解引用；`tail` 以二元运算符开头时要求解引用结果是整数/bool/char 标量，拼 `"{val} {tail}"` 调 `eval_expression`（支持右侧局部变量）；其它（如 `*pt`）保持原错误；
  - 头注释更新为 231 语义与剩余边界；22 章 GAP-24 进度更新。

## 3. 回归（dap 28→29；全仓 1299→1300）

- `crates/lanc/tests/dap.rs::dap_evaluates_compound_pointer_expressions`（新，第 29 个 DAP 端到端）：
  - 程序：`struct Point { x, y }`、`struct Inner { x: *const i64 }`、`struct Holder { p: *const Inner }`；`x=7, pt=Point(3,4), pp=&pt as *const Point, p=&x as *const i64, inner=Inner(&x as *const i64), h=Holder(&inner as *const Inner)`；断点第 27 行；exitCode **4**；
  - `(*pp).x`→3、`(*pp).y`→4、`(*pp)`→`Point { x: 3, y: 4 }`；`pp.x`→3（指针局部自动解）；`*p + 1`→8、`*p * 2`→14、`*p == 7`→true；`*h.p.x`→7、`h.p.x`→`i64 *` 地址、`(*h.p).x`→`i64 *` 地址；`*pt`→“不是指针”；`p.x`→“没有字段”；`**pp`→“不是指针”；
- **全部 29 个 DAP 测试跑过**（既有 28 个无回归：`*h.p`、`*node.next`、`*pp`、`*mp`、`*sp`、`vp[0].x`、`outer[0][1]` 等）；
- 手工探针由测试覆盖（同一断言）；全仓 1299→**1300**（dap 28→**29**）；checks 336、test_cmd 15 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1300** / 93 result 行 / 诊断码 99 / 全门 **595.7s**（含 Linux musl 交叉 check 通过）；conformance 13 / 152.10s；探针 8 / 14.67s；DAP 29 / 9.82s；test_cmd 15 / 19.37s；checks 336 + 1 ignored / 161.09s；**门后孤儿 0**。
- **报告**：首跑（`6b8ebd4`）13 / 68.36s / 探针 3.03s / wall 74.32s；**收口重跑（`ddbf561`）13 / 67.76s / 探针 3.19s / wall 74.19s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`ddbf561` → release run `50232383830` **success**（`dev-latest` Linux full **173,538,769 B**，digest `sha256:b6148971...` 与 `SHA256SUMS-linux` 一致）；CI run `50232383819` **success**（Windows 1300 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `(*pp).x + 1`、`*p + *q`、`*p.x` 之外的复杂组合；`*p.f()`/函数调用；浮点/char 表达式（`eval_expression` 仅整数/bool）；寄存器求值；`*p` 负值参与组合未专门验证；
- `Vec<*const T>` 元素自动解引用；`Vec` 各层前 8 项；payload 仅一层；>32 数组第 32+ 字段；`Vec` 闭包未验证；词法块隐藏；pause；多帧/CFI；跨平台/裸机；
- 断言剩余（`assert_ne`/字符串/聚合比较/宏/格式化消息）；`lanc test` 参数化/跨文件 fixture/`--fail-fast`；`&&Vec<T>`/`Vec` 切片/`vec_iter`/`vec_reserve`/`vec_get` owned；聚合 `==`；`&mut str`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
