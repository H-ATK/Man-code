# `Vec<&str>` 元素实参隐式 `&String`/`&mut String` → `&str`（2026-12-17，第 215 轮）

> 第 207/210/212/213/214 轮已覆盖显式 `as`、函数/方法实参、构造器字段、内建 `&str` 形参、数组字面量。
> 实测 `Vec<&str>` 元素实参仍缺：`vec_push(v, &s)` 报 `E-TYPE-MISMATCH`（显式 `vec_push(v, &s as &str)` 可用，
> `vec_len` 返回 1）。本轮给 `vec_push`/`vec_set` 的元素值接上同一强转。

## 1. 语义

- `let mut v: Vec<&str> = vec_new()`；`vec_push(v, &s)`（`s: String`）与 `vec_push(v, &mut s)` 可直接用；
- `vec_set(v, i, &s)` / `vec_set(v, i, &mut s)` 同样隐式强转；
- 同一路径也支持 `Vec<&[T]>` 元素的 `&[T; N]`→`&[T]` 强转（复用既有 helper；`Vec<&[T]>` 是否广泛可用另说，未专门测）；
- 类型不匹配（`vec_push(v, &x)`，`x: i64`）仍 `E-TYPE-MISMATCH`；
- 复用 `StrFromString`（读 ptr/len、不分配）；无新 MIR/后端代码。

## 2. 实现（`crates/l-hir/src/check.rs`，`VecBuiltin`）

- `VecBuiltin::Push`：`infer(&mut args[1], Some(elem))` 后 `coerce_ref_array_to_slice` + `coerce_ref_string_to_str`，再对强转后的 `args[1].ty` 做 `expect(..., "vec_push 的元素")`；
- `VecBuiltin::Set`：对 `args[2]` 同理（“vec_set 的值”）；
- `vec_get`/`vec_len`/`vec_pop`/`vec_free` 语义不变。

## 3. 回归（checks 325→326 + 1 ignored；全仓 1279→1280）

- `crates/lanc/tests/checks.rs::vec_element_args_coerce_string_refs`：
  - `let s = string_from("hello")`；`let t = string_from("hi")`；`let mut v: Vec<&str> = vec_new()`；
  - `vec_push(v, &s)`、`vec_push(v, &t)`（隐式 `&String`→`&str`）；`let n = vec_len(v)`=2；
  - `let mut u = string_from("hey")`；`vec_set(v, 0usize, &mut u)`（隐式 `&mut String`→`&str`）；
  - `for x in v { total = total + (x.len as i64) }` → 3+2=5；返回 `2*10 + 5` = **25**（`--run` exit 25）；
  - 负例 `vec_push(v, &x)`（`x: i64`）→ `--check` exit 1 + `E-TYPE-MISMATCH`。
- 既有 `Vec` 构建/`vec_push`/`vec_set`/`for` 遍历测试全过；全仓 1279→**1280**；诊断码 99 不变。

## 4. 规范/文档

- 06 章 C6-4/`str` 行：隐式退化补“`vec_push`/`vec_set` 元素”；08 章 `as` 行补 `Vec` 元素位置；
- 21 §201、待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 215 轮 = 73/80；目标 3/10）。

## 5. 仍没做（不假装）

- 元组字面量按期望类型强转；其它内建实参（如 `vec_get` 无值参数；后续若有 `vec_insert` 等）未接；
- `Vec<&str>` 元素在 DAP 中的显示尚未专门验证/覆盖（DAP 仍按既有 `Vec` 元素类型表）；
- 聚合/枚举/字符串 `==` 语义（现明确报错）；`&mut str` 目标；断言失败消息、参数化、shuffle、跨文件 fixture；DAP 剩余；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
