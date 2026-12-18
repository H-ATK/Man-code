# `str_trim` / `str_rfind` 与 `&mut str` 读重借（2026-12-18，第 259 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 259 轮 = 117/130；目标 17/30。
> 按待修清单 / 100 轮审计 §6“str 剩余（`str_trim`/`str_rfind`、`&mut str` 读重借）”：补 `str_trim`、`str_rfind`；并把 `&mut str` 从“一律拒绝”改为**只读重借**（`str_*` 内建 + `==`/排序混合比较）。

## 1. 语义

| 内建 | 签名 | 行为 |
|---|---|---|
| `str_trim(s)` | `(&str) -> &str` | 去掉两端 **ASCII 空白**：空格 `0x20`、TAB `0x09`、LF `0x0A`、CR `0x0D`；返回原串**子视图**（`ptr+start`, `end-start`）；不分配、不改原串；空串/全空白 → `""`；无空白 → 原样 |
| `str_rfind(a, b)` | `(&str, &str) -> i64` | **最后一个**匹配的字节下标；找不到 `-1`；`b` 为空 → 返回 `a` 的长度（与 `str_find(a, "") == 0` 对称）；`b` 比 `a` 长 → `-1`；从 `alen-blen` 往回逐位置扫（每位置内层逐字节比） |

- **ASCII 空白按字节裁剪是 UTF-8 安全的**：ASCII 空白字节不会出现在多字节序列的内部（续字节 `10xxxxxx`、首字节 ≥0xC0），因此裁剪后仍落在字符边界（`"  é中  "` → `"é中"`）；**不裁** Unicode 空白（如 U+00A0、全角空格 U+3000）；
- **返回 `&str` 视图**：`str_trim(s)` 的结果指向 `s` 的底层字节，不复制、不分配；修改原串需在视图不存活时（显式绑定视图的 v1 词法规则：`let v: &str = (&s) as &str; let t = str_trim(v); string_push_str(s, "!")` → `E-BORROW-CONFLICT`）；`str_trim((&s) as &str)` 这类**临时视图**接住后再写源是 v1 派生视图/切片的已知限制（与 `((&s) as &str)[..]` 同）；
- **`&mut str` 读重借（第 259 轮）**：`&mut str` 可作为只读 `&str` 用于 `str_eq`、`str_contains`、`str_starts_with`、`str_ends_with`、`str_find`、`str_rfind`、`str_trim`，以及 `==`/`!=`/`<`/`<=`/`>`/`>=` 的 `&str` ↔ `&mut str` 混合比较（`m == "abc"`、`"abc" <= m`、`m < "abd"`）；仅按“读取操作数”登记，**不产生新借用事实**；`&mut s` 活着时写 `s` 仍 `E-BORROW-CONFLICT`（`let m: &mut str = &mut s as &mut str; str_trim(m); string_push_str(s, "!")` → “无法写入 `s`：它正被 `&mut s` 借用”）；`&str` 与 `&mut str` 同为 `&mut str` 的两侧比较仍照旧可用；非 str 类型混用（如 `m == 1i64`）仍报 `E-TYPE-MISMATCH`“比较两侧需要 `i64`，却得到 `&mut str`”；
- **实参**：`&str`（字面量、`&str`/`&mut str` 变量、切片结果、`&String`/`&mut String` 隐式转 `&str`）；`String` 值仍报 `E-TYPE-MISMATCH`“str_trim 的参数需要 `&str`，却得到 `String`”；
- **运行期验证**（exit 0）：`r=255` = 1(`"  hi  "`→`"hi"`)+2(`"\t hi \n"`)+4(`"   "`→`""`)+8(`""`)+16(`"abc"`)+32(`"  é中  "`→`"é中"`)+64(`t=str_trim("  hello  "); str_eq(t,"hello")`)+128(`str_rfind("abcabc","bc")==4`、`"abcabc"` 查 `"abc"`=3、`"abc"` 查 `"z"`=-1、`"abc"` 查 `""`=3、`""` 查 `""`=0、`"abc"` 查 `"abcd"`=-1、`aé中aé` 查 `"é"`=7、`str_find(aé中aé,"é")`=1)；`q=2047` = 对 `let mut s = string_from("  abc  "); let m: &mut str = &mut s as &mut str` 做 `str_eq`/`str_contains`/`str_starts_with`/`str_ends_with`/`str_find`/`str_rfind`/`str_trim(m)=="abc"`/`m=="  abc  "`/`"  abc  "==m`/`m<"  abd"`/`"  abc  "<=m` 各加 1/2/4/8/16/32/64/128/256/512/1024；合并输出 **`r=255 q=2047`**；
- **错误**：`str_trim` 元数（0/2 参）→ `E-CALL-ARITY`；`str_trim(1i64)` → “str_trim 的参数需要 `&str`，却得到 `i64`”；`str_trim(s)`（String 值）→ “却得到 `String`”；返回类型：`let n: i64 = str_trim(" x ")` → “需要 `i64`，却得到 `&str`”；`let t: &mut str = str_trim(" x ")` → “需要 `&mut str`，却得到 `&str`”；`str_rfind` 元数/`i64` 实参同上。

## 2. 实现

- **HIR（`hir.rs`/`resolve.rs`）**：`StringBuiltin` 加 `StrRfind`/`StrTrim`；名字 `str_rfind`/`str_trim`；
- **check（`check.rs`）**：新 `is_str_ref_like(t)`（`Ref{inner: Str}`，忽略 mutability）；`str_eq`/谓词/`str_find` 的实参检查由 `expect(&str)` 改为 `is_str_ref_like`（否则 `mismatch(t, &str, ...)` 同文案）；`StrRfind` 臂（2 参，同 `str_find`，返回 i64）；`StrTrim` 臂（1 参；`&String`/`&mut String` 隐式转；返回 `&str`）；`==`/`!=` 与排序臂：`l != r` 时若两侧都是 str-like 则放行（混合 `&str`/`&mut str` 按内容比较/字典序；lower 的 `is_str_ref` 本就忽略 mutability，走 `StrEq`/`StrCmp`，codegen 都解 `{i8*, i64}`）；
- **MIR（`mir.rs`/`lower.rs`）**：`StrRfind { a, b, ret }`、`StrTrim { s, ret }`；
- **codegen（`emit.rs`）**：flags `need_str_rfind`/`need_str_trim` + 扫描；helper：
  - `@__man_str_rfind(ptr %a, i64 %alen, ptr %b, i64 %blen) -> i64`：空 b → `alen`；`blen>alen` → -1；`i` 从 `alen-blen` 递减到 0，内层 `j` 逐字节比；命中返回 `i`；`i==0` 仍未命中 → -1；
  - `@__man_str_trim(ptr %d, i64 %len) -> { i8*, i64 }`：`left` 循环 `i` 前进跳过前导 ASCII 空白（4 个 `icmp eq` + `or`）；`right` 循环 `j` 后退跳过尾部（`j > i` 保护，避免越界）；`fin` 返回 `{ d+i, j-i }`（`insertvalue` 构造）；（`i`/`j` 的支配关系：`left` 定义 `%i` 支配 `right`/`fin`；`right` 定义 `%j` 支配 `fin`）；
  - codegen：`StrRfind` 解包 a/b 后 `call i64`；`StrTrim` 解包 s 后 `call { i8*, i64 }`，返回 `(t, "{ i8*, i64 }")`；
- **借用/检查**：`l-borrow/check.rs` 读操作数列表 + `collect_refs` 加 `StrRfind`（a,b）与 `StrTrim`（s）；`move_check` 同步；`dce` 读标记 + 纯列表；`print` 打印 `str_rfind(a,b)`/`str_trim(s)`；`verify`：`rvalue_ty` 返回 ret、used locals；
- **测试更新**：第 255 轮 `checks.rs::str_predicates_and_find_run_and_borrow` 的 `str_pred_mutstr` 负例（当时期望 `&mut str` 被拒）改为 `str_starts_arity`（缺参 → `E-CALL-ARITY`）；
- 文档：13 章 259 段（并更新 255 段“`&mut str` 仍不接受”为“第 259 轮起读重借”）、10 章借用补充、06 章混合比较口径、手册 §2.3（新条目 + 旧注更正）；**无新诊断码（99 不变）、无新关键字、无 EBNF 变更**。

## 3. 回归（checks 358→359；全仓 1330→1331）

- 新 `checks.rs::str_trim_rfind_and_mutstr_reborrow`：
  - 运行程序 → **`r=255 q=2047`**（exit 0；`str_trim` 空格/TAB/换行/全空白/空串/无空白/UTF-8；`str_rfind` 多次出现取最后、空 needle=len、未找到 -1、needle 过长 -1、UTF-8 `é` 位置；`&mut str` 读重借全部 7 个内建 + 4 种混合比较）；
  - 借用冲突 3 例：`str_trim(m)` 后写 `s`（“`&mut s`”）、`str_rfind(m,..)` 后写 `s`（“`&mut s`”）、显式 `v: &str = (&s) as &str` 后 `str_trim(v)` 再写 `s`（“`&s`”）→ `E-BORROW-CONFLICT`；
  - 负例 9 例：`str_trim` 实参 i64/String、元数 0/2、返回 i64/`&mut str`、`str_rfind` 元数/i64 实参、`m == 1i64` 比较两侧类型；
- 既有 358 checks 全过（含更新后的 255 测试）；checks 358→**359**、全仓 1330→**1331**；dap 33、bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门（首次失败 → 修复后通过）**：首次全量 checks 失败于旧 246 测试 `str_ordering_compares_lexicographically`（`ord_mut_mixed` 期望 `&mut str < &str` 被拒，与新语义冲突）→ 更新该负例为 `r < 1i64`；重跑 **exit 0 / 1331 / 93 行 / 诊断码 99 / 全门 377.4s**（含 Linux musl 交叉 check）；conformance 13 / 55.12s；探针 8 / 2.60s；DAP 33 / 9.99s（偏慢）；test_cmd 18 / 4.61s；checks 359+1 ignored / 159.07s；**门后孤儿 0**；clippy 0。
- **报告**：首跑（`21e128f`）13 / 54.44s / 探针 2.58s / wall 59.89s；**收口重跑（`d03f2ff`）13 / 54.63s / 探针 2.60s / wall 59.85s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`d03f2ff` → CI run `50396384876` **success**（Windows 1331 项全过 + Ubuntu 绿；Tests 约 8m；Windows 21:54:55→22:04:02Z）；release run `50396384805` **success**（`dev-latest` Linux full **173,587,305 B**，digest `sha256:912acb79...` 与 `SHA256SUMS-linux` 一致）；`21e128f` CI `50392491248` **success**；见 21 §245 / ci-runs §3.69/§4（无 EBNF 变更）。

## 5. 仍没做（不假装）

- `str_trim` 只去 ASCII 空白（无 `trim_start`/`trim_end`/`trim_matches`/Unicode 空白/自定义字符集）；`str_rfind` 只看单个 needle（无 `rfind` 起始位置/`rfind` of 多个）；无 `str_split`/`str_replace`/`str_repeat`/`str_char_at`/按字符迭代、`str` `Hash`/`match`、`str` `sort`/`min`/`max`；
- `&mut str` 只做**只读**重借：`&mut str` 写入（`*m = ...`/切片写穿）未做；两参数 `&mut str` 与 `&str` 混合比较已支持，但 `assert_eq(m, "abc")` 这类断言混用仍按两侧同型拒绝（`assert_eq` 两侧同为 `&mut str` 或同为 `&str`）；`str_trim` 结果不额外登记借用事实（v1 派生视图/切片限制，见 §1）；
- `&mut String` 写穿/`&mut str` 切片写穿；`String` `replace`/`find`/`split`/`trim`/`reverse`；`Vec` `retain`/`iter`/`swap_remove`/`sort`；`&mut vec[i]` 单元素引用；`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时）；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器/函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`Vec`/`String` 真实 OOM 注入；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
