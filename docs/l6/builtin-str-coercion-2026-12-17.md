# 内建 `&str` 参数隐式 `&String`/`&mut String` → `&str`（2026-12-17，第 213 轮）

> 第 207 轮显式 `as`；第 210 轮函数/关联/方法实参；第 212 轮构造器字段。实测**内建**仍缺：
> `string_eq_str(t, &s)` 报 `E-TYPE-MISMATCH: string_eq_str 的第二参需要 &str，却得到 &String`。
> 本轮把同一强转接到内建函数的 `&str` 形参（`string_from`/`string_push_str`/`string_eq_str`/`str_eq`）。

## 1. 语义

- `string_from(&s)` / `string_from(&mut s)`：`string_from(s: &str)` 的实参 `&String`/`&mut String` 隐式强转（复制字节，语义等同 `string_from(s)`）；
- `string_push_str(m, &s)` / `string_push_str(m, &mut s)`：第二参 `&str` 隐式强转；
- `string_eq_str(t, &s)`：第二参 `&str` 隐式强转；
- `str_eq(&s, &t)` / `str_eq(&mut s, &mut t)`：两参 `&str` 隐式强转；
- 不匹配类型（如 `string_from(1i64)`）仍 `E-TYPE-MISMATCH`；显式 `as` 仍可用；`&mut str` 目标不支持；
- 复用第 207 轮 `StrFromString`（读 ptr/len、不分配）与第 210/212 轮同一 helper；无新 MIR/后端代码。

## 2. 实现（`crates/l-hir/src/check.rs` 内建分支）

- `StringBuiltin::From`：`infer(Some(str_ref))` 后 `coerce_ref_string_to_str(&mut args[0], str_ref)`，再对强转后的 `arg.ty` 做 `expect`；
- `StringBuiltin::PushStr`：第二参同理；
- `StringBuiltin::EqStr`：第二参同理；
- `StringBuiltin::StrEq`：两参循环内同理；
- 其它内建（`string_len`/`string_eq`/`string_new`/`string_free`/`format_into` 等）语义不变（`format_into` 的 `&mut [u8]` 已有切片强转）。

## 3. 回归（checks 323→324 + 1 ignored；全仓 1277→1278）

- `crates/lanc/tests/checks.rs::builtin_str_args_coerce_string_refs`：
  - `let mut s = string_from("hello")`；`let t = string_from(&s)`（`&String`→`&str` 复制）；
  - `let mut m = string_from("")`；`string_push_str(m, &mut s)`（`&mut String`→`&str`）→ `m` = `"hello"`；
  - `if string_eq_str(t, &s) && str_eq(&s, &s) && string_eq_str(m, &t) { return 7 }`；`--run` exit **7**；
  - 既有字符串内建/构造器/实参测试全过；全仓 1277→**1278**；诊断码 99 不变。

## 4. 规范/文档

- 06 章 C6-4 / `str` 行：隐式退化补“内建 `&str` 形参”；08 章 `as` 行补内建位置；
- 17/21/待修/HANDOFF/manifest/滚动交接/AGENTS 更新（本轮起 70→80 续期，第 213 轮 = 71/80）。

## 5. 仍没做（不假装）

- 数组/元组字面量元素、`vec_push` 等其它内建实参的 `&String`→`&str`（本轮只做已列 4 个 `&str` 形参内建）；
- `&mut str` 目标；`&String as &dyn Trait`/`&[u8]` 等仍 `E-CAST-INVALID`；
- 聚合/枚举/字符串 `==` 语义（现明确报错）；DAP 剩余；`lanc test` 剩余（断言失败消息/参数化/shuffle/跨文件 fixture）；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
