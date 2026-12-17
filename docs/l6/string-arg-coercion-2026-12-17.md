# 实参隐式 `&String`/`&mut String` → `&str` 强转（函数/关联函数/方法）（2026-12-17，第 210 轮）

> 第 207 轮做了显式 `&String`/`&String as &str`（`StrFromString`）；当时函数实参仍需手写 `as`。
> 本轮把同一强转接到**实参位置**：`strlen(&s)`、`S::one(&s)`、`o.measure(&s)`、`strlen(&mut m)` 可直接传 `&String`/`&mut String`
> 给 `&str` 形参（与既有 `&[T; N]` 实参 → `&[T]` 强转同类；`&mut [T;N]`→`&mut [T]` 仍按既有规则）。

## 1. 语义

- 函数/关联函数/静态方法/`dyn` 方法调用实参：
  - `&String` / `&mut String` → `&str` 隐式强转（读 ptr/len 构造 `{ptr,len}`，不分配；同 `StrFromString`）；
  - 既有 `&[T; N]` → `&[T]` 实参强转不变；
  - 不匹配的类型（`&i64` 传 `&str`）仍 `E-TYPE-MISMATCH`；
  - 显式 `as` 仍可用（第 207）；`&mut str` 目标不支持。
- 关联函数实参处理顺带修正顺序：先强转再 `expect`（此前切片强转在 `expect` 之后，理论上会被误报；本轮统一为先强转后检查）。

## 2. 实现（`crates/l-hir/src/check.rs`）

- `Callee::Fn` 实参：`infer(expected)` 后 `coerce_ref_array_to_slice` + `coerce_ref_string_to_str`，再 `expect`；
- `Callee::AssocName`（`Ty::new`/关联函数）实参：改为先 `coerce_ref_array_to_slice` + `coerce_ref_string_to_str`，再对 `arg.ty` 做 `expect`；
- 静态方法实参（`MethodCall` 解析到的 `impl` 方法）：同上；
- `dyn` 方法实参：同上。
- 复用第 207 轮 HIR `StrFromString` / MIR `Rvalue::StrFromString` / codegen（load+extractvalue+insertvalue；不分配），无新 MIR/后端代码。

## 3. 回归（checks 321→322 + 1 ignored；全仓 1274→1275）

- `crates/lanc/tests/checks.rs::string_ref_argument_coercion_runs`：
  - 源码：`strlen(s: &str)`、`impl S { fn one(x: &str) i64 ...; fn measure(&self, x: &str) i64 ... }`；
    `let s = string_from("hello")`；`strlen(&s)`=5；`let mut m = string_from("hi")`；`strlen(&mut m)`=2；
    `S::one(&s)`=5；`let o = S(1)`；`o.measure(&s)`=6；返回 `5+2+5+(6-1)`=**17**（`--run` exit 17）；
  - 负例：`strlen(&x)`（`x: i64`）→ `--check` exit 1 且 `E-TYPE-MISMATCH`。
- 既有切片实参、字符串强转、`==` 类型收紧、DAP 测试全过；全仓 1274→**1275**；诊断码 99 不变。

## 4. 规范/文档

- 06 章 C6-4 注记：隐式退化补 `&String`/`&mut String`→`&str` 实参；`str` 布局行去掉“函数实参隐式仍未做”并说明实参强转已做；
- 08 章 `as` 行/二元行旁补实参强转说明（函数/关联/方法实参）；
- 17/21/待修/HANDOFF/manifest/AGENTS/滚动交接（本轮收口）。

## 5. 仍没做（不假装）

- 结构体构造器字段、数组/元组字面量、`vec_push` 等内建实参的 `&String`→`&str` 未做（内建按各自规则；本轮只做函数/关联/方法实参）；
- `&String as &mut str`、`&String as &dyn Trait`/`&[u8]` 等仍 `E-CAST-INVALID`；
- 聚合/枚举/字符串 `==` 语义（现明确报错）；函数实参的其它 unsizing（`&[T;N]`→`&[T]` 已做；`&mut` 细节按既有规则）；
- DAP 剩余（payload 深层、指针解引用、CFI/多帧、pause、跨平台等）；`lanc test` 剩余；P0/GAP-25/GL-11；Windows 资产/Linux 全量。
