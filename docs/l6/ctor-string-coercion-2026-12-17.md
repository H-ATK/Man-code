# 构造器字段隐式 `&String`/`&mut String` → `&str`（结构体/枚举/prelude 变体）（2026-12-17，第 212 轮）

> 第 207 轮显式 `&String as &str`、第 210 轮函数/关联函数/方法实参隐式强转。实测构造器仍缺：
> `struct Holder { name: &str }` 后 `Holder(&s)` 报 `E-TYPE-MISMATCH: 字段 name 需要 &str，却得到 &String`；
> `E::Name(&s)` 报 `变体字段需要 &str，却得到 &String`。本轮把同一强转接到**构造器字段**。

## 1. 语义

- 结构体构造 `Holder(&s)` / `Holder(&mut m)`：字段类型 `&str` 时 `&String`/`&mut String` 隐式强转（读 ptr/len 构造 `{ptr,len}`，不分配；同 `StrFromString`）；
- 枚举变体构造 `E::Name(&s)`、prelude 变体 `Result::Ok(&s)`（`Result<&str, i64>`）：payload 字段 `&str` 同样强转；
- 与第 210 轮函数/关联函数/方法实参、既有 `&[T;N]`→`&[T]` 构造器强转一致；不匹配类型（`Holder(1i64)`）仍 `E-TYPE-MISMATCH`；
- 不支持：数组/元组字面量元素按期望类型强转（仍按首元素推断；`[&s, ...]` 若期望 `[&str; N]` 未做，留待后续）；`&mut str` 目标；其它胖引用转换。

## 2. 实现（`crates/l-hir/src/check.rs`）

- `Callee::Struct`：字段 infer 循环里对每个实参加 `coerce_ref_array_to_slice` + `coerce_ref_string_to_str`；后续 `expect` 使用强转后的 `arg.ty`；
- `Callee::Variant`（普通枚举）：payload infer 循环同样加强转，再统一 `expect`；
- `Callee::PreludeVariant`（`Result::Ok`/`Option::Some`）：确定 `want_ty` 后对 `args[0]` 先强转再 `expect`；
- 复用第 207 轮 `StrFromString` HIR/MIR/codegen；无新 MIR/后端代码。

## 3. 回归（checks 322→323 + 1 ignored；全仓 1276→1277）

- `crates/lanc/tests/checks.rs::constructor_fields_coerce_string_refs`：
  - 源码：`struct Holder { name: &str }`；`enum E { Name(&str), None }`；`fn len_of(e: E) i64`（`match` 表达式臂）；`fn ok_len(r: Result<&str, i64>) i64`；
  - `let s = string_from("hello")`；`Holder(&s)` → 5；`E::Name(&s)` → 5；`let mut m = string_from("hi")`；`Holder(&mut m)` → 2；`let ok: Result<&str, i64> = Result::Ok(&s)` → 5；返回 `5+5+5+2`=**17**（`--run` exit 17）；
  - 首轮测试源用 `match` 块臂（`=> { ... }`）报解析错误（Man 的 `match` 臂是表达式）；改写为 `len_of`/`ok_len` 函数 + 表达式臂后通过（语言语法未改）。
- 既有切片构造器/枚举/prelude 测试全过；全仓 1276→**1277**；诊断码 99 不变。

## 4. 规范/文档

- 待修/21/17/22/HANDOFF/manifest/滚动交接/AGENTS 更新；`70 轮审计` 另见 `docs/l9.5/final-audit-2026-12-17-70.md`。

## 5. 仍没做（不假装）

- 数组/元组字面量元素、`vec_push` 等内建实参的 `&String`→`&str`；
- `&mut str` 目标；`&String as &dyn Trait`/`&[u8]` 等仍 `E-CAST-INVALID`；
- 聚合/枚举/字符串 `==` 语义（现明确报错）；DAP 剩余；`lanc test` 剩余（断言失败消息/参数化/shuffle/跨文件 fixture）；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
