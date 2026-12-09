# L2 诊断码（名字解析）

> **单一源**：与 `crates/l-frontend/src/diag.rs` 的 `codes` 双向一致，
> 由 `crates/l-frontend/tests/contract.rs` 强制。

| 码 | 级别 | 含义 |
|---|---|---|
| E-RESOLVE-DUPLICATE | error | 同名项重复定义（函数/常量/局部变量） |
| E-RESOLVE-UNDEFINED | error | 找不到名字（变量/常量/函数） |
| E-RESOLVE-USE | error | `use` 路径不合法（少于两段） |
| E-RESOLVE-NOT-CALLABLE | error | 调用目标不是函数名 |
| E-LIB-NOT-FOUND | error | 库里没有这个名字（或库不存在） |
| E-TYPE-UNKNOWN | error | 未知类型（struct/enum 尚未支持） |
| E-TYPE-MISMATCH | error | 类型不匹配（无隐式转换） |
| E-LIT-RANGE | error | 字面量超出目标类型范围（不是截断） |
| E-CALL-ARITY | error | 调用实参个数不对 |
| E-MISSING-RETURN | error | 声明了返回类型却没有 `return` |
| E-MISSING-TYPE | error | 既无类型标注也无初始值 |
| E-UNUSED-RESULT | error | 调用有返回值却被丢弃 |
| E-UNSUPPORTED | error | 语法接受但类型系统暂不支持 |
| E-FIELD-UNKNOWN | error | 结构体没有这个字段（报错时列出全部字段） |
| E-ASSIGN-IMMUTABLE | error | 给不可变的地方赋值（缺 `let mut` 或 `*mut`） |
| E-NOT-A-PLACE | error | 赋值左边不是一个可以写的位置 |
| E-VARIANT-UNKNOWN | error | 枚举没有这个变体（报错时列出全部变体） |
| E-MATCH-NON-EXHAUSTIVE | error | `match` 没有覆盖所有变体（必须穷尽） |

## 分层

- `E-LEX-*` / `E-PARSE-*`：L1（词法/语法）
- `E-RESOLVE-*` / `E-LIB-*` / `E-TYPE-*`：L2（名字与类型）
- 后续：`E-BORROW-*`、`E-DOMAIN-*`、`W-*`

## 报错原则

**每条都要说清"怎么改"**，不只是"哪里错了"：

| 码 | help 里要给什么 |
|---|---|
| E-RESOLVE-UNDEFINED | 已知的库清单，或"用 `use 库::名字` 引入" |
| E-LIB-NOT-FOUND | 已知的库清单 |
| E-TYPE-UNKNOWN | 当前支持哪些类型 |
| E-RESOLVE-DUPLICATE | 换个名字 / 开新作用域 |
