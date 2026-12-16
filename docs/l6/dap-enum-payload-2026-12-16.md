# `lanc dap` 带载荷枚举 payload 字段/值（2026-12-16，第 197 轮）

> 对应待修清单 §3.2：`lanc dap` 的已知边界中"带载荷枚举的 payload 字段/值（仅变体名）"。
> 本轮落地**显示 + 展开 + evaluate 路径**；仍不假装支持的项目见 §4。

## 1. 编译器（`-g` 才发，`l-codegen-llvm/src/emit.rs`）

- 枚举 DIE 保持 `DW_TAG_enumeration_type`（变体名/值、4 字节 tag），第 191 轮行为不变。
- 第 197 轮新增：每个**带载荷变体**发一个合成结构体 `Enum::Variant`（如 `Shape::Line`、`Msg::Move`）：
  - 字段名按位置 `"0"`, `"1"`, …（Man 的带载荷变体是位置字段，没有字段名）；
  - 字段偏移取 `TypeTable::enum_payload_field_offset(ty, variant, index)`（相对枚举起点的**绝对**偏移，
    tag 为 0、payload 从 `payload_offset` 开始；因此不能复用从 0 顺序累加的合成结构体 helper）；
  - 字段类型走既有 `debug_type_id`（标量/指针/结构体/数组/String/Vec/嵌套枚举等）；任一字段不可表示时
    跳过该变体结构体（DAP 只显示变体名，不显示假 payload）。
- **`retainedTypes`**：payload 结构体没有被任何 `DILocalVariable` 直接引用，LLVM 会把它们从 DWARF 丢掉
  （实测 IR 有 `!500007`、`dwarfdump` 没有）。因此 `DICompileUnit` 改为在变量/类型收集完后发，
  并把所有 `Enum::Variant` 结构体放进 `retainedTypes`；普通枚举/局部变量行为不变。
- 已知边界：payload 字段里的结构体/数组/嵌套聚合递归深度沿用 `debug_type_id` 的 `depth` 上限（4）。

## 2. DAP（`crates/lanc/src/dap.rs`）

- 解析：既有 `parse_struct_types` 直接解析 `Enum::Variant` 结构体（字段名 `"0"`…、绝对偏移）。
- 显示：`format_enum_at` 读 tag → 找变体 → 找 `Enum::Variant` 结构体 → 依次读 payload 字段并格式化：
  - 单字段：`Msg::Move(9)`；多字段：`Shape::Line(3, 4)`；结构体字段：`Shape::Box(Point { x: 1, y: 2 })`；
    String/Vec 字段走既有内容/元素格式化；未知/不支持变体仍只显示 `Enum::Variant`。
- 展开：带 payload 的枚举局部在 Locals 里分配 `variablesReference`（≥1000），`variables` 返回位置字段
  `{name:"0", value:"3", type:"i64"}`；结构体 payload 字段可继续分配 ref 展开。
- `evaluate` 路径：`m.0`、`m[0]`（payload 位置字段）；`m[0]` 通过"聚合字段名等于下标"的通用回退支持；
  非 payload 的结构体/数组路径行为不变。
- 普通单位变体枚举（`Color::Green`）仍 `variablesReference=0`，行为不变。

## 3. 证据（回归）

- `crates/lanc/tests/dap.rs::dap_shows_payload_enum_variant`（第 191 轮测试扩展）：
  - `evaluate m` → `Msg::Move(9)`；Locals `m` → `Msg::Move(9)`、`variablesReference=1000`；
  - `variables(1000)` → 字段 `0` = `9`；`evaluate m.0`、`m[0]` → `9`；exit 9。
- 新增 `crates/lanc/tests/dap.rs::dap_shows_payload_enum_fields_and_struct_payload`：
  - `enum Shape { Dot, Line(i64, i64), Box(Point) }`；`s=Line(3,4)`、`t=Box(Point(1,2))`；
  - `evaluate s` → `Shape::Line(3, 4)`；`evaluate t` → `Shape::Box(Point { x: 1, y: 2 })`；
  - Locals s/t 带 payload；展开 `s` → 0=3、1=4；展开 `t` → 0=Point { x: 1, y: 2 }（ref 1002）→ x=1、y=2；
  - `evaluate s.0`=3、`s[1]`=4、`t.0`=`Point { x: 1, y: 2 }`；exit 37。
- 全量 `cargo test -p lanc --test dap`：**14 passed**（本轮 13 → 14）；全仓测试 1255 → **1256**（见 `status/manifest.json`）。

## 4. 仍没做（不假装）

- >32 元素固定数组的第 32 个以后字段/下标（仍只发前 32 字段）；
- `Vec<T>`/`&[T]` 聚合元素值（仍只显示前 8 个标量/指针元素；`evaluate` 下标仅标量/指针）；
- 结构体/数组字段里的带载荷枚举或切片（字段类型不可表示时显示 `?`）；指针解引用/pointee 内容；
- 函数调用/浮点/char/寄存器求值；词法块结束隐藏；运行中 `pause`；多帧/CFI 回溯；跨平台 DAP；
- payload 字段类型不可用 DWARF 表示的变体：只显示变体名（`Msg::Move`），不显示/展开 payload。
