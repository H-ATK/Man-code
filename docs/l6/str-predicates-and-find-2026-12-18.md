# `str` 谓词与查找内建（`str_contains` / `str_starts_with` / `str_ends_with` / `str_find`）（2026-12-18，第 255 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 255 轮 = 113/130；目标 13/30。
> 按待修清单 / 100 轮审计 §6“`str` 剩余（`find`/`split`/`trim` 等）”先补谓词与查找四项：`str_contains`、`str_starts_with`、`str_ends_with`、`str_find`（只读、无新借用语义，纯内建 + helper）。

## 1. 语义

| 内建 | 签名 | 行为 |
|---|---|---|
| `str_contains(a, b)` | `(&str, &str) -> bool` | 按字节子串判定；`b` 为空恒 `true`；`b` 比 `a` 长 → `false` |
| `str_starts_with(a, b)` | `(&str, &str) -> bool` | 按字节前缀；空 `b` 恒 `true`；`b` 比 `a` 长 → `false` |
| `str_ends_with(a, b)` | `(&str, &str) -> bool` | 按字节后缀；空 `b` 恒 `true`；`b` 比 `a` 长 → `false` |
| `str_find(a, b)` | `(&str, &str) -> i64` | 首个匹配的**字节下标**；找不到 `-1`；`b` 为空 → `0`；`b` 比 `a` 长 → `-1`；返回的是 `i64`（可直接与 `-1`/整数比较/参与算术，如 `str_find(s, "llo") == 2`） |

- **按字节**（与 `str_eq`/`&str` 排序/切片同一口径）：逐字节无符号比较；`&str` 是 UTF-8 文本，有效 UTF-8 输入下首字节命中必落在字符边界（合法 needle 不会从续字节 `10xxxxxx` 开始），所以 `str_find` 结果可直接用于 `s[i..]` 类切片的起点（`s[i..]` 的 `a` 是字符边界）；**不校验 needle 是否合法 UTF-8**（`&str` 类型层保证来自 Man 字符串/字面量/切片，切片本身查边界）；
- **实参**：`&str`（字面量、`&str` 变量、切片结果、`&String`/`&mut String` 隐式转 `&str` 均可，与 `str_eq` 一致）；**`&mut str` 仍不接受**（报 `E-TYPE-MISMATCH`“需要 `&str`，却得到 `&mut str`”，与 246/239 的 `str_eq` 现状一致——`&mut str` → `&str` 隐式读重借未做）；
- **只读**：不登记新借用、不解除已有借用：`let r: &mut String = &mut s; str_contains(&s, "a")` 仍 `E-BORROW-CONFLICT`（`&mut s` 与 `&s` 冲突）；`let t: &str = (&s) as &str; let b = str_contains(t, "ell"); string_push_str(s, "!")` 仍冲突（`t` 活到作用域末）；
- **运行期输出**（exit 0）：`s="hello world"` → `str_contains(s,"lo w")` 真、`"xyz"` 假、`""` 真；`starts_with` `"hello"` 真、`""` 真、`"world"` 假；`ends_with` `"world"` 真、`"hello"` 假；`u="aé中"` → `str_find(u,"中")==3`、`str_find(u,"é")==1`、`str_find(s,"l")==2`、`str_find(s,"zz")==-1`、`str_find(s,"")==0`、`str_find("abc","abcd")==-1`；`name=string_from("hello world")` → `&name`/`&mut name` 实参全部命中（`g=1+2+4+8+16=31`）；`"é中"` 前缀 `"é"`、`"aé中"` 后缀 `"中"`、含 `"é中"`（`e=1+2+4=7`）；合并输出 **`r=1011101 f=1 g=31 e=7`**；
- **错误**：元数错 → `E-CALL-ARITY`（`str_contains`/`str_find` 等缺参/多参，消息“`str_contains` 需要 2 个参数：`str_contains(a, b)`”）；实参非 `&str` → `E-TYPE-MISMATCH`（`str_contains("abc", 1i64)` → “str_contains 的参数需要 `&str`，却得到 `i64`”；`true` → “却得到 `bool`”；`String` 值 → “却得到 `String`”）；返回值类型：`let x: i64 = str_contains("a","a")` → “需要 `i64`，却得到 `bool`”；`&mut str` → “却得到 `&mut str`”；
- **不分配**（`alloc_usage` 不列入；CS 内允许）；不涉及 `E-CS-EFFECT`；
- 边界：`str_find` 只找首个子串（无 `rfind`）；不支持 `split`/`trim`/按字符迭代/`Hash`/`match`（仍待）；`str_find` 返回字节下标而非字符下标（UTF-8 按字节）；`&mut str` 读重借未做。

## 2. 实现

- **HIR（`crates/l-hir/src/hir.rs`）**：`StringBuiltin` 加 `StrContains`/`StrStartsWith`/`StrEndsWith`/`StrFind`；`resolve.rs` 名字 `str_contains`/`str_starts_with`/`str_ends_with`/`str_find`；`check.rs`：谓词组共享臂（元数 2；两个实参 `infer(Some(&str))` + `coerce_ref_string_to_str`（`&String`/`&mut String`→`&str`）+ `expect(&str)`；返回 bool）与 `StrFind` 臂（同实参检查；返回 `self.types.i64()`）；
- **MIR（`crates/l-mir/src/mir.rs` + `lib.rs`）**：新增 `StrPredOp { Contains, StartsWith, EndsWith }`（导出）；`Rvalue::StrPred { a, b, op, ret }`、`Rvalue::StrFind { a, b, ret }`；`lower.rs` 映射四个内置名（`lowered[0]`/`lowered[1]`）；
- **codegen（`crates/l-codegen-llvm/src/emit.rs`）**：
  - `@__man_str_pred(ptr %a, i64 %alen, ptr %b, i64 %blen, i32 %kind) -> i1`（`kind` 0=contains、1=starts_with、2=ends_with；按字节循环；空 needle 恒真；前缀/后缀先比长度）；
  - `@__man_str_find(ptr %a, i64 %alen, ptr %b, i64 %blen) -> i64`（空 needle → 0；长度不足 → -1；`i∈[0, alen-blen]` 外层 + `j∈[0, blen)` 内层逐字节比较；命中返回 `i`；耗尽 -1）；
  - 两个 helper 按需发射（`need_str_pred`/`need_str_find` 扫描 `StrPred`/`StrFind`）；`StrPred` codegen 解 `{i8*, i64}` 后按 op 传 `kind`（0/1/2）返回 `(t,"i1")`；`StrFind` 返回 `(t,"i64")`；
- **借用（`l-borrow/check.rs`）**：`StrPred`/`StrFind` 加入只读双操作数列表（`check_reads_in_rvalue` 与 `collect_refs`）——a/b 中的 `&` 借用照常登记，不产生新事实；`move_check` 归入 `StrEq/StrCmp` 组（读两操作数）；`dce` 读标记 + 纯列表（`operand_is_pure(a) && operand_is_pure(b)`）；`print` 打印 `str_contains(a, b)` 等；`verify`：`rvalue_ty`（ret）、used locals（a/b）；`alloc_usage` 不列入；
- 文档：13 章 §13.3.5 现状提示（255 段）、10 章借用补充、手册 §2.3.3。

## 3. 回归（checks 354→355；全仓 1326→1327）

- 新 `checks.rs::str_predicates_and_find_run_and_borrow`：
  - 运行程序 → **`r=1011101 f=1 g=31 e=7`**（exit 0；含 `&String`/`&mut String` 实参、`&mut name`、UTF-8 前缀/后缀/子串/查找）；
  - 借用 2 例：`&mut s` 期间取 `&s` → `E-BORROW-CONFLICT`“`&mut s` 与 `&s` 冲突”；`&str` 视图活着时 `string_push_str(s, "!")` → “无法写入 `s`”；
  - 负例 8 例：`str_contains`/`str_find` 元数错（`E-CALL-ARITY`）；`str_contains("abc", 1i64)`、`str_ends_with("abc", true)`、`str_contains(s, "a")`（String 值）、`str_find("abc", 1i64)` → `E-TYPE-MISMATCH`；`let x: i64 = str_contains(...)` → `E-TYPE-MISMATCH`（bool→i64）；`&mut str` 实参 → `E-TYPE-MISMATCH`；
- 既有 354 checks 全过；checks 354→**355**、全仓 1326→**1327**；dap 33、bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变（无新诊断码）。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1327** / 93 行 / 诊断码 99 / 全门 **378.1s**（含 Linux musl 交叉 check）；conformance 13 / 55.36s；探针 8 / 2.69s；DAP 33 / 3.05s；test_cmd 18 / 4.79s；checks 355+1 ignored / 159.05s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`6da6301`）13 / 55.29s / 探针 2.65s / wall 61.08s；**收口重跑（`e7760e3`）13 / 74.95s / 探针 4.48s / wall 82.07s**（本轮收口重跑偏慢；以 `conformance-report.json` 为准：commit=`e7760e3`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`e7760e3` → release run `50369344001` **success**（`dev-latest` Linux full **173,582,279 B**，digest `sha256:f7421aa3...` 与 `SHA256SUMS-linux` 一致）；CI run `50369344057` **success**（Windows 1327 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `str_rfind`/`str_split`/`str_trim`/`str_to_upper`/`str_to_lower`、按字符迭代（`chars`/`char_at`）、`str` `Hash`/`match`、`str` `sort`/`min`/`max`（`&[&str]` 等）；
- `&mut str` 作为 `&str` 实参（读重借 `&mut str → &str`）未做（`str_eq`/`str_cmp`/新四内建同现状）；`str_find` 只看首个子串、无 `rfind`；返回字节下标非字符下标；
- `char` 的 `Hash`/`match`（`match c { 'a' => … }` 字面量模式全未做：`match` 目前不支持整型/bool/char 字面量模式）、`char` 移位右侧/`as` 互转（`c as i64` 已可用；`i as char` 未测/未做）；
- `string_pop`/`string_remove`/`string_insert`、`&mut String` 写穿；`String` 排序、`&[T]`/结构体排序；`&mut vec[i]` 单元素引用；`drain`/`retain`/`vec_iter`；`Vec`/`String` 真实 OOM 注入；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑）；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
