# `==`/`!=` 类型收紧（拒绝聚合/字符串/枚举/切片，避免非法 IR）（2026-12-17，第 208 轮）

> 第 207 轮收口后实测发现：`let r = p == q`（`Point` 结构体）能通过 `--check`，但 codegen 生成
> `icmp eq %struct.0 %t8, %t9`，clang 报 `icmp requires integer operands`——**语义层接受、codegen 拒绝**
> （不变量 3 / GAP-25 同族）。字符串/枚举/数组同理会落到非法 `icmp`。本轮在语义层收紧 `==`/`!=`。

## 1. 问题与根因

- `check.rs` 的 `binary()` 对 `Eq | Ne` 只检查 `l == r`，未限制类型；codegen 的整数/浮点/指针路径分别用
  `icmp`/`fcmp`，对结构体/数组/枚举/String（LLVM 聚合类型）生成 `icmp` 非法 IR。
- 同类：`String == String`（应使用 `string_eq`/`string_eq_str`/`str_eq` 内建）、`Vec`/切片/元组/`Cap`/闭包等。
- `Point == Point` 修复前：`--check` exit 0；`--run` 时 clang 失败（不是干净诊断）。

## 2. 修复（`crates/l-hir/src/check.rs`，`binary()` 的 `Eq | Ne` 分支）

- 先做两侧同型检查（`mismatch`，`E-TYPE-MISMATCH`）；
- 再要求类型是 **codegen 可比较的标量/指针类**：整数、浮点、`bool`、`char`、裸指针（`*const`/`*mut`）、
  引用（`&T`/`&mut T`）、函数指针（`fn(...) -> ...`）、`!`（never，未求值路径）；
- 其余（`struct`/`enum`/数组/元组/切片/`str`/`&str`/`String`/`Vec`/`Cap`/`Atomic`/trait object/闭包/`()`/`Format`）
  → `E-TYPE-MISMATCH`，消息“`==`/`!=` 不支持类型 `X`（只支持标量、裸指针、引用、函数指针）”，
  help 提示字符串用 `string_eq`/`string_eq_str`/`str_eq`、聚合逐字段比较、聚合相等尚未实现；
- **不放宽**：指针/引用相等仍走 `icmp eq/ne ptr`（实测可用）；不实现聚合/枚举/字符串 `==` 语义（不假装）。

## 3. 回归（checks 320→321 + 1 ignored；全仓 1272→1273）

- `crates/lanc/tests/checks.rs::equality_rejects_aggregates_and_strings_before_codegen`：
  - 负例（均 `--check` exit 1、含 `E-TYPE-MISMATCH` 与“==/不支持”）：`Point == Point`、`String == String`、
    `Msg == Msg`（enum）、`[i64; 2] == [i64; 2]`（array）；
  - 正例：裸指针相等（`(&x) as *const i64`）与引用相等（`&x`）→ `--run` exit 0（`icmp ptr` 可用）。
- 既有测试全量门验证（若有用聚合 `==` 的旧测试会暴露；本次全门绿）。
- 修复前实测复现：`Point == Point` `--check` exit 0；`--run` 输出 `clang: error: icmp requires integer operands`（见证据文档 §1）；修复后 `--check` exit 1 且诊断清晰。

## 4. 仍没做（不假装）

- 聚合/枚举/字符串的 `==` 语义（逐字段/按 tag/payload/字节比较）未实现；目前明确报错；
- `String`/`&str` 相等继续用 `string_eq`/`string_eq_str`/`str_eq` 内建；切片相等无内建；
- `assert_eq` 仍只支持同类型标量（第 203 轮）；`assert_eq(Point, Point)` 会走 `E-UNSUPPORTED`；
- `<`/`<=`/`>`/`>=` 仍只支持整数/浮点（既有规则，未变）；
- 无 `Eq` trait / 用户自定义相等（非 1.0 当前范围）。
