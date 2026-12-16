# `lanc dap`：展开 `Vec`/`&[T]` 引用时列出元素子项（`[0]`…）与元素子 ref（2026-12-17，第 204 轮）

> 第 201 轮做了 `Vec<结构体>`/`Vec<String>` 的 `elems:` 摘要值；第 202 轮做了结构体字段切片；
> 本轮补：**在 Locals 展开 `Vec<T>`/`&[T]` 的引用（`variables`）时，除 `ptr`/`len`/`cap` 外追加前 8 个元素子项
> `[0]`…`[7]`**；结构体/String 元素带 `variablesReference`，可以继续展开字段；标量/枚举元素只显示值。

## 1. 实现（`crates/lanc/src/dap.rs`，`aggregate_variables`）

- 识别 `ty` 为 `Vec<T>` 或 `&[T]`（与摘要 `seq_elem` 同一套名字规则）。
- 读 `ptr`/`len`；元素步长 = 标量/指针 `var_size` → 枚举 DIE `size` → 结构体/String DIE `size`；无步长/`ptr==0`/`len==0` 时不追加子项（仍显示 ptr/len/cap）。
- 每个元素（最多 8 个）：
  - 标量/指针：`format_scalar`；`[i]` 只显示值（`variablesReference=0`）；
  - 枚举：`format_enum_at`（`Msg::Move(9)`/`Msg::Quit`）；`[i]` 只显示值（payload 子 ref 仍未做）；
  - 结构体/String：`format_aggregate`（`Point { x: 1, y: 2 }`、`"hi"`）；`[i]` 带子 ref，指向元素地址与类型；
    展开该子 ref 后走既有 `aggregate_variables`（结构体字段 / String 的 ptr/len/cap）。
- 元素子项追加在 `ptr`/`len`/`cap` 之后；子 ref 仍由 `next_agg_ref` 递增分配（按请求顺序，不保证固定编号，测试按实际顺序检查）。
- 既有 `elems:` 摘要（第 182/199/201 轮）不变；`Vec` 仍只列前 8 个元素。

## 2. 回归（`crates/lanc/tests/dap.rs`，dap 18 → 19；全仓 1268 → 1269）

- 新增 `dap_expands_vec_elements_with_sub_refs`：
  - 源码：`struct Point { x, y }`；`Vec<Point>`（`Point(1,2)`/`Point(3,4)`）；`Vec<i64>`（7/8）；`Vec<String>`（`"hi"`/`"yo"`）；
    `let p = Point(5, 6)` 保证 `Point` DIE、`let s = string_from("keep")` 保证 `String` DIE；停 `return n` 行（n=15）。
  - Locals 里 `names`/`nums`/`p`/`pts`/`s` 的 ref 依次 1000..1004（BTreeMap 序）；
  - 展开 `pts`（1003）：`ptr`/`len`/`cap` + `[0]` `Point { x: 1, y: 2 }`（ref 1005）、`[1]` `Point { x: 3, y: 4 }`（ref 1006）；
    展开 `1005` → `x=1`/`y=2`；
  - 展开 `nums`（1001）：`[0]=7`、`[1]=8`；展开 `names`（1000）：`[0]="hi"`、`[1]="yo"`；
  - 继续运行 → exit 15。
- 既有 18 条 DAP 测试全部保持通过（`Vec` 摘要/字段展开、payload、字段切片等）。
- 本轮实现无编译错误；首次 clippy `-D warnings` 拒绝 `js(&format!(...))`（`needless_borrow`），改 `js(format!(...))` 后通过。
- 验证命令：`cargo test -p lanc --test dap`（19 passed）；全量门/报告/CI/release 数据见 21 §190 与 `status/manifest.json`。

## 3. 仍没做（不假装）

- 嵌套 `Vec<Vec<T>>` 元素（仍只按标量/指针/枚举/结构体/String 处理；`Vec<Vec<T>>` 无对应子 DIE 时只显示 ptr/len/cap）；
- 枚举元素 payload 的子 ref 展开（`Vec<Msg>` 的 `[i]` 只显示 `Msg::Move(9)`，不列出 payload 字段）；
- `Vec` 只列前 8 个元素子项（与摘要一致）；>32 固定数组第 32+ 字段；结构体内枚举 payload 子 ref；指针解引用；CFI/多帧；pause；跨平台。
