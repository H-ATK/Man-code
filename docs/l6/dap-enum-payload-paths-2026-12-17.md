# `lanc dap`：`evaluate` 的枚举 payload 子路径（`h.msg.0` / `v[0].0`）（2026-12-17，第 206 轮）

> 前情：第 197 轮顶层枚举 `m.0`/`m[0]`；第 205 轮结构体字段/`Vec<Enum>` 元素的 payload 子 ref 可展开；
> 但 `evaluate` 只到 `h.msg` / `v[0]` 为止，再往下取 payload 字段会报“类型 `Msg` 没有字段 `0`”。
> 本轮补：**`evaluate` 支持枚举 payload 子路径**，字段/下标两种写法均可；unit 变体与越界 payload 字段返回明确错误。

## 1. 实现（`crates/lanc/src/dap.rs`，`eval_path`）

- `PathSeg::Field(name)`：当前类型是枚举（`enums.get(&ty)`）时，先经 `enum_payload_type` 取合成结构体 `Enum::Variant`；
  若字段名匹配（`0`/`1`…）→ 地址 = 当前地址 + 字段偏移，值 = `typed_value_at`，类型 = 字段类型，继续后续段；
  unit 变体/字段不存在 → 走原错误路径（“类型 `Msg` 没有字段 `N`”）。
- `PathSeg::Index(idx)`：当前类型是枚举时同理按 payload 字段名 `idx` 解析（`m[0]` 风格）；否则走原数组/序列/合成结构体字段路径。
- 复用第 205 轮 `enum_payload_type` 与既有 `aggregate_variables` payload 布局（位置字段名 `0`/`1`…，偏移 = 合成结构体字段偏移）。
- 顶层枚举 `m.0`/`m[0]`（第 197 轮）逻辑不变；`evaluate` 仍只读、不调用。

## 2. 回归（`crates/lanc/tests/dap.rs`，dap 20 → 21；全仓 1270 → 1271）

- 新增 `dap_evaluates_enum_payload_paths`：
  - 源码：`enum Msg { Move(i64), Quit }`；`struct Holder { msg: Msg }`；`Vec<Msg>` push `Move(9)`/`Quit`；`let h = Holder(Msg::Move(7))`；
    `let n = vec_len(msgs) + match h.msg { Msg::Move(v) => v, Msg::Quit => 0i64 }`（n=9）；停 `return n`（第 24 行）。
  - `evaluate h.msg.0` = `7`；`h.msg[0]` = `7`；`msgs[0].0` = `9`；`msgs[0][0]` = `9`（`success:true`）；
  - `evaluate msgs[1].0`（unit 变体）与 `h.msg.1`（越界 payload 字段）→ `success:false`（明确错误，不 panic）；
  - 继续运行 → exit 9。
- 既有 20 条 DAP 测试全过；dap 20→**21**、全仓 1270→**1271**；诊断码 99 不变。
- 首轮测试编译错误：`dap.response` 接受 `i64`，测试循环里 `seq` 写成 `usize`；改 `i64` 后通过（实现无改动）。

## 3. 仍没做（不假装）

- 嵌套 `Vec<Vec<T>>` 元素；`Vec` 展开只列前 8 项；>32 固定数组第 32+ 字段；
- payload 内嵌结构体/`Vec`/枚举的更深层子 ref 与 `evaluate` 深路径（本轮只到 payload 字段一层；payload 字段若是结构体，其字段展开/求值未新增）；
- 指针解引用/pointee、函数调用/浮点/char/寄存器求值、CFI/多帧、pause、跨平台/裸机；
- `evaluate` 对数组元素结构体字段（`pts[0].x`）仍不支持（既有边界，未在本轮扩展）。
