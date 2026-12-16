# `lanc dap`：`Vec<结构体>` / `Vec<String>` 元素与下标（2026-12-17，第 201 轮）

> 第 182 轮做 `Vec<T>` 前 8 个标量/指针元素；第 199 轮做 `Vec<Enum>` 元素与下标；
> 本轮补：**`Vec<结构体>` / `Vec<String>` 元素值**（`elems: [Point { x: 1, y: 2 }, ...]`、`elems: ["hi", "yo"]`）
> 与 **`evaluate` 的 `pts[0]` / `names[1]` 下标**（步长用结构体 DIE 的 `DW_AT_byte_size`）。

## 1. 实现（`crates/lanc/src/dap.rs`）

- `format_vec_elements`（`Vec<T>`/`&[T]`）：
  - 元素步长：`var_size`（标量/指针）→ 枚举 DIE `size` → **结构体/String DIE `size`**；
  - 元素值：标量 `format_scalar`；枚举 `format_enum_at`；**结构体/String 走 `format_aggregate`**
    （String 命中其字符串分支读 `ptr+len` 并转义；`Point` 等显示 `Point { x: 1, y: 2 }`）；
  - 仍只显示前 8 个；超过追加 `... (N total)`；空指针/读取失败/不可表示元素（如嵌套 `Vec`）返回 `None`（只显示元数据）。
- `evaluate` 的 `Vec<T>`/`&[T]` 下标（`eval_path`）：
  - 元素步长在标量/枚举基础上补**结构体 DIE `size`**；随后 `typed_value_at` 复用聚合/枚举/标量格式化；
    因此 `pts[0]` → `Point { x: 1, y: 2 }`、`names[1]` → `"yo"`（引号转义按 JSON）。
- 既有能力不变：`Vec<Enum>`（199 轮）、结构体/数组字段里的枚举（199 轮）、payload（197 轮）、`String`/`&[T]` 文本与标量元素（181/184 轮）。

## 2. 回归（`crates/lanc/tests/dap.rs`，dap 16 → 17；全仓 1262 → 1263）

- 新增 `dap_shows_vec_of_structs_and_strings`：
  - 源码：`Point { x, y }`；`Vec<Point>` 含 `Point(1, 2)`/`Point(3, 4)`；`Vec<String>` 含 `"hi"`/`"yo"`；
    `let p = Point(5, 6)`、`let s = string_from("hold")` 保证 `Point`/`String` DIE 被发出；停第 24 行（`return n + m`）。
  - `evaluate pts` → `Vec<Point> { ..., elems: [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }] }`；
  - `evaluate names` → `Vec<String> { ..., elems: ["hi", "yo"] }`；
  - `evaluate pts[0]` → `Point { x: 1, y: 2 }`；`evaluate names[1]` → `"yo"`；
  - Locals 里 `pts`/`names` 显示聚合元素；`continue` 后 exit 13（n=4, m=9）。
- 既有 16 条 DAP 测试全部保持通过。
- 回归验证：`cargo test -p lanc --test dap dap_shows_vec_of_structs_and_strings` 通过（首次编译修复 1 处断言格式串花括号转义；实现无改动）。
- 本轮全量门/报告/CI/release 数据见 21 §187 与 `status/manifest.json`。

## 3. 仍没做（不假装）

- 嵌套 `Vec<Vec<T>>` 元素、`Vec<Struct>` 元素子 ref 展开（值显示，不逐元素展开）、结构体字段里的切片（未完整验证）、
  >32 固定数组第 32+ 字段、结构体内枚举 payload 子 ref、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台。
