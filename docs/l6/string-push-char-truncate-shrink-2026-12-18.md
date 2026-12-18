# `String` 字符/截断/缩容内建（`string_push_char` / `string_truncate` / `string_shrink_to_fit`）（2026-12-18，第 253 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 253 轮 = 111/130；目标 11/30。
> 接第 252 轮（`string_capacity`/`reserve`/`try_reserve`/`clear`）补齐 `String` 剩余常用操作：追加字符、截断、缩容（待修清单 §6 / 100 轮审计 §6）。

## 1. 语义

| 内建 | 签名 | 行为 |
|---|---|---|
| `string_push_char(s, ch)` | `(String 可变地点, char) -> ()` | 把 `ch` 按 UTF-8 编码（1–4 字节）追加到 `s`；增长/OOM 语义同 `string_push_str`（倍增、失败 panic）；**可能分配** |
| `string_truncate(s, new_len)` | `(String 可变地点, usize) -> ()` | 截断到 `new_len`：`new_len > len` → panic；`new_len < len` 且 `s[new_len]` 是 UTF-8 续字节（`0b10xxxxxx`）→ panic（非字符边界）；否则 `len = new_len`；**只改 len、不分配**（CS 内允许） |
| `string_shrink_to_fit(s)` | `(String 可变地点) -> ()` | `cap > len` 时缩到 `len`：`len == 0` → `free(buf)` + `ptr=null` + `cap=0`；否则 `malloc(len)+memcpy+free` + `cap=len`（失败 panic）；`cap <= len` 不动；**可能分配/释放** |

- 运行输出（exit 0）：`l0=10 e0=1`（`'A'`+`'é'`+`'中'`+`'😀'` = 1+2+3+4 = 10 字节，`string_eq_str(s, "Aé中😀")` 为真）；`string_truncate(s, 3)` → `l1=3 e1=1`（"Aé"）；`string_truncate(s, 0)` → `l2=0`；再 `push_str("xyz")` → `l3=3`；
  `t="hello"`：`c0=5` → `string_reserve(t, 100)` → `c1=105` → `string_shrink_to_fit(t)` → `c2=5 l4=5 e2=1`（内容不变）；`string_clear(t)`+`shrink_to_fit(t)` → `c3=0`；再 `push_str("z")` → `l5=1 c4=4`；
- 连续 `push_char` 增长：10 × `'中'` → `l=30 c=32 eq=1`（cap 4→8→16→32；增长路径与 `push_str` 一致）；
- **截断陷阱**：`string_truncate(string_from("é"), 1)`、`string_truncate(string_from("aé"), 2)`（切在续字节）、`string_truncate(string_from("abc"), 9)`（超过 len）→ panic exit 9；
- **借用**：三个内建写 String 地点（`push_char` 读字符、`truncate` 读新长度）→ 活跃 `s[..]` 切片、`(&s) as &str` 视图、`&mut s` 期间调用均 `E-BORROW-CONFLICT`；
- **类型/可变性**：`s` 须 `let mut s`（不可变 → `E-TYPE-MISMATCH`“可变地点”）；`ch` 须 `char`（`65i64` → “需要 `char`，却得到 `i64`”；`"a"` → “却得到 `&str`”）；`new_len` 须 `usize`（`1i64` → “需要 `u64`，却得到 `i64`”）；第一参非 `String` → “第一参必须是 `String`”/“参数必须是 `String`”；元数错 → `E-CALL-ARITY`；
- **效果**：`string_push_char` 可能分配、`string_shrink_to_fit` 可能分配/释放（CS 内 `E-CS-EFFECT`、`#[no_alloc]` 拒绝）；`string_truncate` 不分配（CS 内允许）；
- 失败语义：`truncate` 越界/非边界 → `l.panic()`；`shrink_to_fit` OOM → `l.panic()`；`push_char` 增长 OOM → `l.panic()`。

## 2. 实现

- **HIR**：`StringBuiltin` 加 `PushChar`/`Truncate`/`ShrinkToFit`（`hir.rs`）；`resolve.rs` 名字；`check.rs` 两臂（`PushChar|Truncate` 共享类型/可变地点/参数类型检查 + `ShrinkToFit` 臂；`char` 用 `self.types.char()`；返回 unit）；
- **MIR**：`Rvalue::StringPushChar { string: Place, ch: Operand, ret }`、`StringTruncate { string, new_len, ret }`、`StringShrinkToFit { string, ret }`；`lower.rs` 映射（`lower_place(&args[0])` + `lowered[1]`）；
- **codegen（`emit.rs`）**：
  - `@__man_string_push_char(ptr %s, i32 %cp)`：把码点编码进 `alloca [4 x i8]`（1/2/3/4 字节分支：`<=127`、`<=2047`、`<=65535`、否则 4 字节，按 UTF-8 位模式 `0xxxxxxx`/`110xxxxx 10xxxxxx`/`1110xxxx 10xxxxxx 10xxxxxx`/`11110xxx 10xxxxxx 10xxxxxx 10xxxxxx`），再 `call @__man_string_push_str(ptr %s, ptr %buf, i64 n)`；`need_push_char` 同时置 `need_push`；
  - `@__man_string_truncate(ptr %s, i64 %n)`：`n > len` → trap；`n == len` → ret；否则 load `s[n]`，`(b & 0xC0) == 0x80` → trap；否则写 `len = n`；
  - `@__man_string_shrink(ptr %s)`：`cap > len` 时分支：`len==0` → free+null+cap=0；否则 `malloc(len)`（null → panic）+ `memcpy` + `free` + `cap=len`；
  - 三个 helper 都按需发射（`need_push_char`/`need_truncate`/`need_shrink` 扫描）；codegen 三个 rvalue：`*_push_char` 调 `i32`，`*_truncate`/`*_shrink` 调 `i64`/`ptr`；
- **借用（`l-borrow/check.rs`）**：`StringPushChar` → `check_write_place(string)` + 读 `ch`；`StringTruncate` → `check_write_place(string)` + 读 `new_len`；`StringShrinkToFit` → `check_write_place(string)`；操作数读列表与 `collect_refs` 同步；`move_check`/`dce`（写 len/写地点标记、非纯）/`print`/`verify`（`rvalue_ty`/used locals/`alloc_usage`：push_char 可能分配、shrink 可能分配/释放）同步；
- 文档：13 章 §13.3.5 现状提示（253 段）、10 章借用补充、手册内建段。

## 3. 回归（checks 353→354；全仓 1323→1324）

- 新 `checks.rs::string_push_char_truncate_shrink_run_and_borrow`：
  - 运行程序 → **`l0=10 e0=1 l1=3 e1=1 l2=0 l3=3 c0=5 c1=105 c2=5 l4=5 e2=1 c3=0 l5=1 c4=4`**（exit 0）；
  - 连续 `push_char` 增长 → **`l=30 c=32 eq=1`**；
  - 截断陷阱 3 例（`"é"`@1、`"aé"`@2、`"abc"`@9）→ exit 9；
  - 借用冲突 3 例（`push_char` 时切片活着、`truncate` 时切片活着、`shrink_to_fit` 时 `&str` 视图活着）→ `E-BORROW-CONFLICT`；
  - 负例 10 例（不可变 3、`char` 类型 2、`usize` 类型、第一参/参数非 String 2、元数错 2）；
- 既有 353 checks 全过；checks 353→**354**、全仓 1323→**1324**；test_cmd 18、dap 32、conformance 13 不变；诊断码 99 不变（无新诊断码）。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1324** / 93 行 / 诊断码 99 / 全门 **383.1s**（含 Linux musl 交叉 check）；conformance 13 / 59.31s；探针 8 / 2.57s；DAP 32 / 3.41s；test_cmd 18 / 6.91s；checks 354+1 ignored / 159.07s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`b6dffcf`）13 / 54.98s / 探针 2.78s / wall 59.79s；**收口重跑（`76caacf`）13 / 55.92s / 探针 2.60s / wall 60.88s**（以 `conformance-report.json` 为准：commit=`76caacf`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`76caacf` → release run `50356797546` **success**（`dev-latest` Linux full **173,575,615 B**，digest `sha256:5c7fa8b2...` 与 `SHA256SUMS-linux` 一致）；CI run `50356797761` **success**（Windows 1324 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `string_pop`/`string_remove`/`string_insert`（返回 `char`/`Option<char>` 或按字节索引，涉及 `Option` 构造/字符解码，未做）、`&mut String` 写穿（内建第一参须 `String` 地点）；
- `str` 的按字符迭代/`find`/`split`/`trim`/`sort`/`min`/`max`、`Hash`/`match`；`char` 的 `Hash`/`match`/移位右侧/`as` 互转、`char` 迭代；`String` 排序、`&[T]`/结构体排序；
- `String`/`Vec` 真实 OOM 未强制触发（`try_reserve` 只覆盖溢出与 malloc 失败返回约定；`shrink_to_fit`/`push_char` 失败路径按 panic 约定，未注入 OOM）；OOM 注入/allocator 注入/`Region`/`PlatformSpec`；
- `&mut vec[i]`/`&mut a[i]` 单元素可变引用；`&mut [T] as &[T]`；`&mut Vec<T>` 作 Vec 内建首参；`drain`/`retain`/`vec_iter`/`try_with_capacity`；非 Copy 元素切片；
- 借用：`Use(copy r)` 普通引用复制不传播事实；v1 词法借用（无 NLL）；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑）；DAP 剩余（`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
