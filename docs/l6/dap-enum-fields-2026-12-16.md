# `lanc dap` 结构体字段枚举 / `Vec<Enum>` 元素（2026-12-16，第 199 轮）

> 第 197 轮做了带载荷枚举 payload 的显示/展开/求值；本轮补：
> **结构体字段里的枚举**、**数组/Vec/切片里的枚举元素**、**枚举 DIE 真实大小**（`Vec<Enum>` 步长）。

## 1. 编译器（`-g`，`crates/l-codegen-llvm/src/emit.rs`）

- `debug_type_name` 新增枚举：`Vec<Enum>`/`&[Enum]`/`[Enum; N]` 合成类型名能带真实枚举名
  （此前 `Vec<Msg>` 会退化成 `Vec<T>`，DAP 无法识别元素类型）。
- 枚举 DIE 的 `size` 从固定 `32` bits 改为**整个枚举布局大小**（`types.layout_of(ty).size * 8`）：
  - 单位枚举仍是 4 字节；带载荷枚举 = tag + payload（如 `Msg` 为 16 字节）；
  - tag 仍在偏移 0（前 4 字节），`format_enum_at` 行为不变；
  - DAP 读 `Vec<Enum>`/`&[Enum]` 元素步长需要真实大小（`DW_AT_byte_size`）。
- 既有 payload 结构体 + `retainedTypes`（第 197 轮）不变。

## 2. DAP（`crates/lanc/src/dap.rs`）

- `EnumType` 加 `size`，`parse_enum_types` 读 `DW_AT_byte_size`。
- `format_aggregate` 增加 `enums` 参数：字段是标量 → 原逻辑；聚合 → 递归；**枚举 → `format_enum_at`**
  （`Holder { color: Color::Green, msg: Msg::Move(7) }`）；其他 → `?`。
  数组字段的枚举元素同样走该分支（`[Msg; 2] { 0: Msg::Move(1), 1: Msg::Quit }`）。
- `aggregate_variables` 增加 `enums`：结构体/数组展开时枚举字段显示值（`color`/`msg`/数组元素）；
  结构体内的枚举 payload 暂不分配子 ref（值仍显示 `Msg::Move(7)`）。
- `format_vec_elements` 增加 `aggregates`/`enums`：`Vec<Msg>`/`&[Msg]` 的前 8 个元素显示
  `elems: [Msg::Move(9), Msg::Quit]`；步长取枚举 DIE `size`；标量/指针逻辑不变。
- `evaluate` 的 `Vec<T>`/`&[T]` 下标：元素类型为枚举时用 `EnumType.size` 作步长，
  `v[0]` → `Msg::Move(9)`、`v[1]` → `Msg::Quit`；`h.color`/`h.msg` 路径沿用 `typed_value_at`。
- 仍不支持：`Vec<结构体/String/Vec>` 元素值（只显示元数据）、>32 数组第 32+ 字段、
  结构体字段里的切片（未完整验证）、结构体内枚举 payload 的子 ref 展开、指针解引用、CFI/多帧、pause、跨平台。

## 3. 同轮抽查 P1 修复：非 ASCII `evaluate` 崩溃

- 平行抽查发现：`tokenize_eval` 用 `&expr[i..i+2]` 切双字符操作符；输入 `你` 等非 ASCII 时
  `i+2` 落在 UTF-8 字符中间 → panic（`end byte index 2 is not a char boundary`），整个 DAP 会话断开。
- 修：双字符操作符改为按**字节**比较（`&bytes[i..i+2]` 匹配 `b"=="` 等）；非 ASCII 字符按真实字符报
  `表达式含不支持的字符：\`你\``；不 panic、会话继续。
- 回归：
  - 单测 `evaluates_scalar_expressions_with_short_circuit_and_errors` 增加 `"你"`、`"x + 你"`、`"😀 == 1"` 均 `Err`；
  - 端到端新增 `dap_evaluate_non_ascii_returns_error_and_stays_alive`：中文/emoji 返回
    `success:false` + `不支持的字符`，随后 `evaluate x` 仍成功=5，`continue` 后 exit 6。

## 4. 回归

- 新增 `crates/lanc/tests/dap.rs::dap_shows_enum_fields_and_vec_elements`：
  - 源码：`Color`（单位）、`Msg { Quit, Move(i64) }`、`Holder { color: Color, msg: Msg }`、
    `let h = Holder(Color::Green, Msg::Move(7i64))`、`Vec<Msg>` 含 `Move(9)`/`Quit`；
  - 停第 33 行：`evaluate h` → `Holder { color: Color::Green, msg: Msg::Move(7) }`；
    `evaluate v` → `Vec<Msg> { ptr: 0x..., len: 2, cap: ..., elems: [Msg::Move(9), Msg::Quit] }`；
    `v[0]` → `Msg::Move(9)`、`v[1]` → `Msg::Quit`；`h.color` → `Color::Green`、`h.msg` → `Msg::Move(7)`；
  - Locals 里 `h`/`v` 带 ref（1000/1001）；展开 `h` → color/msg 值；展开 `v` → ptr/len/cap（len=2）；exit 3。
- 全量 `cargo test -p lanc --test dap`：**15 passed**（14→15）；全仓测试 1258 → **1259**（见 `status/manifest.json`）。
- 既有 14 条 DAP 测试全部保持通过（含 payload、String/Vec、数组、切片、evaluate 路径）。
