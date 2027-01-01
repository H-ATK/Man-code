# L1 诊断码

> **单一源**：这张表是权威。
> `crates/l-frontend/src/diag.rs` 的 `codes` 必须与它**双向一致**，
> 由 `tests/contract.rs` 强制。

| 码 | 级别 | 含义 |
|---|---|---|
| E-LEX-CHAR | error | 非法字符 |
| E-LEX-STR | error | 字符串没有闭合 |
| E-LEX-CHAR-LIT | error | 字符字面量没有闭合 |
| E-LEX-ESCAPE | error | 未知或残缺的转义 |
| E-LEX-NUMBER | error | 数字字面量非法（缺数字、超范围、未知后缀、浮点未支持） |
| E-LEX-CHAR-EMPTY | error | 空字符字面量 `''` |
| E-LEX-COMMENT | error | 块注释没有闭合 |
| E-PARSE-TOKEN | error | 期望某个 token |
| E-PARSE-ITEM | error | 期望一个顶层项（`fn`/`use`/`const`） |
| E-PARSE-TYPE | error | 期望一个类型 |
| E-PARSE-EXPR | error | 期望一个表达式 |
| E-PARSE-ASM-CONSTRAINT | error | 未知的 asm 约束 |
| E-MONO-BUDGET | error | 单态化预算超限（GL-04b；每 crate 实例总数/单泛型实例数/IR 体量；06 §3.4.3、D26） |
| E-TRAIT-BOUND | error | 类型实参不满足泛型约束（GL-04b S5；内建 Copy/Send/Sync；06 §3.4.3、23 章） |
| E-PARSE-ASM-PLACEHOLDER | error | asm 模板里的 `$N` 越界或残缺 |
| E-PARSE-SEMI | error | 出现分号 `;`（Man 用换行分隔语句，D38） |

## 命名规则

- `E-LEX-*`：词法层（字符级）
- `E-PARSE-*`：语法层（token 级）
- 后续：`E-TYPE-*`、`E-BORROW-*`、`W-*`

## 为什么用带连字符的码

Man 用 `E0010` 这类数字码；L 改成**可读的助记码**：

- 搜索友好（`E-PARSE-ASM-PLACEHOLDER` 一眼知道是什么）
- 不会因为插入新码而重编号
- 文档、代码、CI 报告里是同一个字符串

代价是码更长——但诊断码不是给用户手打的，是可复制的。
