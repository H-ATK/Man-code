# `lanc dap`：结构体字段/`Vec<枚举>` 元素的 payload 子 ref（2026-12-17，第 205 轮）

> 前情：第 197 轮 Locals 里带载荷枚举（`m = Msg::Move(9)`）已可展开 payload（字段名 `0`/`1`…）；
> 第 199 轮结构体字段里的枚举只显示值（`Holder { msg: Msg::Move(7) }`），`Vec<Msg>` 元素只显示值；
> 第 204 轮展开 `Vec` 引用时追加元素子项 `[0]`…。
> 本轮补：**结构体/数组字段里的带载荷枚举、`Vec<Enum>` 元素也带子 ref，可展开 payload 字段**；unit 变体无子 ref。

## 1. 实现（`crates/lanc/src/dap.rs`）

- 新增 `enum_payload_type(addr, et, aggregates)`：
  - 读枚举 tag（前 4 字节）→ 找变体名 → 合成结构体名 `Enum::Variant`；
  - 只有 `aggregates` 存在该合成结构体且**字段非空**时返回 `Some("Enum::Variant")`；unit 变体/无 DIE 返回 `None`。
- `aggregate_variables`：
  - 结构体/数组字段是枚举（`enums.get(&f.ty)`）：`format_enum_at` 显示值；若 `enum_payload_type` 有值 → 子 ref 指向 `(field_addr, "Enum::Variant")`；展开走既有 `aggregate_variables` → payload 字段 `0`/`1`…（位置字段名），值用 `typed_value_at`。
  - `Vec<T>`/`&[T]` 元素是枚举：`format_enum_at` 显示值；带载荷 → 子 ref `(elem_addr, "Enum::Variant")`；unit 变体 `variablesReference=0`。
- Locals 顶层枚举的 payload 子 ref 逻辑（第 197 轮）保持不变；`evaluate` 路径不变（`h.msg`/`v[0]` 只显示值；`evaluate` 不经子 ref 展开 payload，payload 路径只对顶层枚举 `m.0` 已支持——结构体字段/`Vec` 元素的 `evaluate` 路径未新增，见下）。

## 2. 回归（`crates/lanc/tests/dap.rs`，dap 19 → 20；全仓 1269 → 1270）

- 新增 `dap_expands_enum_payload_refs_in_structs_and_vecs`：
  - 源码：`enum Msg { Move(i64), Quit }`；`struct Holder { msg: Msg }`；`Vec<Msg>` push `Msg::Move(9)`、`Msg::Quit`；`let h = Holder(Msg::Move(7i64))`；
    `let n = (vec_len(msgs) as i64) + match h.msg { Msg::Move(v) => v, Msg::Quit => 0i64 }`（n=9）；停 `return n`（第 24 行）。
  - Locals：`h` ref 1000（`Holder { msg: Msg::Move(7) }`）、`msgs` ref 1001（`elems: [Msg::Move(9), Msg::Quit]`）；
  - 展开 `h`（1000）：`msg` 值 `Msg::Move(7)` 且带子 ref 1002 → 展开 1002：`0` = `7`（`i64`）；
  - 展开 `msgs`（1001）：`ptr`/`len`/`cap` + `[0]` `Msg::Move(9)`（ref 1003）、`[1]` `Msg::Quit`（ref 0）→ 展开 1003：`0` = `9`；
  - 继续运行 → exit 9。
- 既有 19 条 DAP 测试全过（含 199 轮 `Holder`/`Vec<Msg>` 测试；新增字段子 ref 不影响其 `contains` 断言）；
- dap 19→**20**、全仓 1269→**1270**；诊断码 99 不变；首次测试因 `h` 未被使用（返回值未引用 `h`）而 Locals 无 `h`，改用 `match h.msg` 参与返回后通过（实现无改动）。
- 首次 clippy 无新增问题（`enum_payload_type` 使用 `?`/`filter` 干净）。

## 3. 仍没做（不假装）

- 嵌套 `Vec<Vec<T>>` 元素；`Vec` 展开只列前 8 个元素子项；>32 固定数组第 32+ 字段；
- payload 字段类型不可用 DWARF 表示时该变体只显示变体名；payload 内更复杂的嵌套子 ref（如 payload 里嵌结构体/`Vec` 的逐层展开——202/204 的规则只覆盖顶层字段/元素；本轮仅 payload 字段一层）；
- `evaluate` 对结构体字段枚举 payload / `Vec<Enum>` 元素 payload 的路径（`h.msg.0`、`v[0].0`）未支持；
- 指针解引用/pointee、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台/裸机。
