# 数组字面量按期望类型定元素 + 隐式 `&String`/`&mut String` → `&str`（2026-12-17，第 214 轮）

> 第 207/210/212/213 轮把 `StrFromString` 接到显式 `as`、函数/方法实参、构造器字段、内建 `&str` 形参。
> 实测数组仍缺：`let a: [&str; 2] = [&s, &t]` 报 `E-TYPE-MISMATCH`（数组字面量此前**只按第一个元素**推断元素类型，
> 不看期望类型，也不做元素强转；显式 `&s as &str` 可用但啰嗦）。本轮让数组字面量在有期望 `[T; N]`
> 且长度吻合时按 `T` 推断每个元素并做同一强转。

## 1. 语义

- `let a: [&str; 2] = [&s, &t]`（`s`/`t: String`）与 `[&mut u, &s]` 现在直接可用（`&String`/`&mut String`→`&str`）；
- 同一路径也支持数组元素 `&[T; N]` → `&[T]` 隐式强转（复用既有 `SliceFromArray` 强转 helper）；
- 长度不符仍 `E-TYPE-MISMATCH`（`[&s, &s, &s]` 赋给 `[&str; 2]`）；元素类型不符也逐个报错（`expect` 用“数组元素”）；
- 没有期望类型时保持原行为（按第一个元素推断，如 `let a = [1i64, 2i64]`）；
- 复用 `StrFromString`（读 ptr/len、不分配）；无新 MIR/后端代码。

## 2. 实现（`crates/l-hir/src/check.rs`，`HirExprKind::ArrayLit`）

- 空数组 `[]` 的期望长度处理保持不变；
- 新增分支：若 `expected` 为 `Array { elem: want_elem, len }` 且 `len == elems.len()`：
  - 对每个元素 `infer(e, Some(want_elem))`；
  - 成功推断后 `coerce_ref_array_to_slice(e, want_elem)` + `coerce_ref_string_to_str(e, want_elem)`；
  - 对强转后的 `e.ty` 做 `expect(..., want_elem, "数组元素")`；
  - `*ty = exp`，返回 `Some(exp)`；
- 其余情形走原路径（首元素推断；随后由外层 `expect` 报数组类型不匹配）。

## 3. 回归（checks 324→325 + 1 ignored；全仓 1278→1279）

- `crates/lanc/tests/checks.rs::array_literal_expected_type_coerces_string_refs`：
  - `fn total(xs: [&str; 2]) i64`（`xs[0].len + xs[1].len`）；
  - `let s = string_from("hello")`；`let t = string_from("hi")`；`let a: [&str; 2] = [&s, &t]` → `total(a)`=7；
  - `let mut u = string_from("hey")`；`let b: [&str; 2] = [&mut u, &s]` → `b[0].len`=3；返回 **10**（`--run` exit 10）；
  - 负例 `let a: [&str; 2] = [&s, &s, &s]` → `--check` exit 1 + `E-TYPE-MISMATCH`。
- 既有数组字面量/切片/字符串/构造器/内建测试全过；全仓 1278→**1279**；诊断码 99 不变。

## 4. 规范/文档

- 06 章 C6-4/`str` 行：隐式退化补“数组字面量按期望元素类型”；08 章 `as` 行补数组元素位置；
- 21 §200、17/待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 214 轮 = 72/80；目标 2/10）。

## 5. 仍没做（不假装）

- 元组字面量按期望类型强转（未做；本轮仅数组字面量）；
- `vec_push` 等其它内建实参的 `&String`→`&str`（如 `Vec<&str>` 是否支持另说）；
- 其它隐式转换（`&mut str` 目标；`&String as &dyn Trait`/`&[u8]` 仍 `E-CAST-INVALID`）；
- 聚合/枚举/字符串 `==` 语义（现明确报错）；DAP 剩余；`lanc test` 剩余（断言失败消息/参数化/shuffle/跨文件 fixture）；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
