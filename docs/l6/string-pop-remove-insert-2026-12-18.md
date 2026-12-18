# `String` 编辑内建：`string_pop` / `string_remove` / `string_insert`（2026-12-18，第 257 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 257 轮 = 115/130；目标 15/30。
> 按待修清单 / 100 轮审计 §6“str 写入/String 内建剩余”补：`String` 按 UTF-8 字符编辑的删除/插入三项（`string_push_char`/`string_truncate` 的对应操作）。

## 1. 语义

| 内建 | 签名 | 行为 |
|---|---|---|
| `string_pop(s)` | `(&mut String) -> char` | 移除并返回**最后一个 UTF-8 字符**；空串 → panic（exit 9）；只改 `len`、不分配 |
| `string_remove(s, byte_idx)` | `(&mut String, usize) -> char` | 移除并返回**从 `byte_idx` 开始的一个 UTF-8 字符**；`byte_idx >= len` 或 `byte_idx` 落在续字节（`10xxxxxx`）→ panic；`memmove` 左移尾部、只改 `len`、不分配 |
| `string_insert(s, byte_idx, ch)` | `(&mut String, usize, char) -> ()` | 在 `byte_idx` 处插入 `ch`（按 UTF-8 编码 1–4 字节）；`byte_idx > len` 或 `byte_idx < len` 且落在续字节 → panic；`@__man_string_reserve` 增长（容量不足时 malloc/拷/释；OOM panic）→ `memmove` 右移 `[idx..len)` → 写编码字节；可能分配 |

- **下标是字节下标**（`usize`，与 `string_truncate`/切片一致），不是字符序号：多字节字符只能从它的**首字节**处删/插；`remove` 的 `idx` 必须 `< len`，`insert` 的 `idx` 可以 `== len`（追加）；
- **`s` 须可变 String 地点**（`let mut s`）；`idx` 是 `usize`；`ch` 是 `char`；`string_pop`/`string_remove` 返回 `char`（可直接 `== '中'` 或 `as i64`）；
- **UTF-8 编解码**：pop/remove 从首字节判宽度（`<0x80` 1 字节、`<0xE0` 2 字节、`<0xF0` 3 字节、否则 4 字节）并还原码位；insert 按码位编码 1–4 字节；pop 回扫续字节找首字节（损坏输入在 i==0 仍是续字节时 trap，正常不变量下不会发生）；
- **只读/写借用**：三项都**写 String 地点**（与 `string_push_str`/`string_push_char`/`string_truncate` 同规则）：`&s`、`&str` 视图（`(&s) as &str`）、`&mut s`、`String` 切片活着时 → `E-BORROW-CONFLICT`“无法写入 `s`：它正被 `&s` 借用”；`string_pop`/`string_remove` 不分配（CS 内允许），`string_insert` 可能分配（CS 内 `E-CS-EFFECT`）；
- **运行期验证**（exit 0）：`s = "Aé中😀"`（10 字节）→ `string_pop(s)`='😀'（128512）、`string_pop(s)`='中'（20013）、`len=3`；`string_remove(s, 1usize)`='é'（233）、`s="A"`；`string_insert(s, 1usize, '中')` → `"A中"`；`string_insert(s, 0usize, 'é')` → `"éA中"`（`len=6`）；`string_pop(s)`='中'、`s="éA"`；空串 `string_insert(t, 0usize, '😀')` → `len=4`、`string_pop(t)`='😀'、`len=0`；`"abcdef"` → `remove(0)`='a'（97）、`remove(4)`='f'（102）→ `"bcde"`；`"中"` 前插 `'a'`、`idx=1` 插 `'b'`、`idx=5`（末尾）插 `'c'` → `"ab中c"`；空串循环 `string_insert(g, 0usize, '中')` ×10 → `len=30`、`"中中中中中中中中中中"`（触发多轮 reserve 增长）；合并输出 **`c1=128512 c2=20013 l1=3 c3=233 eq1=true eq2=true eq3=true l2=6 c4=20013 eq4=true l3=4 c5=128512 l4=0 c6=97 c7=102 eq5=true eq6=true gl=30 geq=true`**；
- **panic 陷阱**（exit 9）：空串 `string_pop`；`remove` `idx==len`；`remove` 切在 `é` 的续字节（`"aé"` idx 2）；`insert` `idx>len`（`"abc"` idx 4）；`insert` 切在续字节（`"aé"` idx 2）；空串 `insert` idx 1；
- **错误**：元数错 → `E-CALL-ARITY`（`string_pop` 1 参、`string_remove` 2 参、`string_insert` 3 参）；首参非 `String` → `E-TYPE-MISMATCH`“`string_pop` 的第一参必须是 `String`”；不可变地点 → “`string_pop` 要修改字符串，第一参必须是可变地点（`let mut s`）”；`idx` 非 `usize` → “string_remove 的删除位置（字节下标）需要 `u64`，却得到 `i64`”（usize 显示为 u64，与 `string_truncate` 一致）；`ch` 非 `char` → “string_insert 的字符需要 `char`，却得到 `i64`”；返回类型 → “`n` 的初始值需要 `i64`，却得到 `char`”（`string_pop` 返回 char）。

## 2. 实现

- **HIR（`hir.rs`/`resolve.rs`）**：`StringBuiltin` 加 `Pop`/`Remove`/`Insert`；名字 `string_pop`/`string_remove`/`string_insert`；
- **check（`check.rs` 新共享臂）**：元数/首参 `String`/可变地点/`idx: usize`/`ch: char`；`Pop`/`Remove` 返回 `char`，`Insert` 返回 `unit`；标签“string_remove 的删除位置（字节下标）”“string_insert 的插入位置（字节下标）”“string_insert 的字符”；
- **MIR（`mir.rs`）**：`StringPop { string, ret }`、`StringRemove { string, index, ret }`、`StringInsert { string, index, ch, ret }`；`lower.rs` 映射（`lower_place(&args[0])`，其余 `lowered.get(1/2)`）；
- **codegen（`emit.rs`）**：flags `need_pop`/`need_remove`/`need_insert`（insert 同时置 `need_str_reserve`）；helper：
  - `@__man_string_pop(ptr %s) -> i32`（空串 trap；回扫续字节找首字节；解码 1–4 字节；`len = i`）；
  - `@__man_string_remove(ptr %s, i64 %idx) -> i32`（`idx >= len` trap；续字节 trap；解码 + `memmove` 左移 `len - (idx+n)` 字节；`len -= n`）；
  - `@__man_string_insert(ptr %s, i64 %idx, i32 %cp)`（`idx > len` trap；`idx < len` 且续字节 trap；编码到 `[4 x i8]` 栈缓冲并 phi 出 `n`；`call @__man_string_reserve(%s, %n)`；重载数据指针；`memmove` 右移 `len - idx` 字节；逐字节写缓冲；`len += n`）；
  - `declare void @llvm.memmove.p0.p0.i64(ptr, ptr, i64, i1)` 在需要 remove/insert 时发射一次（修正了 `\n` 转义：声明必须独占一行，否则 `expected top-level entity`）；
  - codegen 臂：pop/remove 返回 `(t,"i32")`（`char` 在 IR 是 i32），insert 返回 `(String::new(),"void")`；
- **借用/检查**：`l-borrow/check.rs` 三项 `check_write_place`（insert/remove 另 `check_read_operand` 下标/字符）+ 读操作数列表 + `collect_refs`；`move_check` 同步；`dce` 写标记 + 读标记 + 纯列表（false）；`print` 打印 `string_pop(...)`/`string_remove(...)`/`string_insert(...)`；`verify`：`rvalue_ty` 返回 ret、used locals（string/index/ch）、CS 效果列表加 `StringInsert` 可能分配（pop/remove 不分配）；
- 文档：13 章 257 段、10 章借用补充、手册 §2.3（String 编辑）；**无新诊断码**（99 不变）、无新关键字、无 EBNF 变更。

## 3. 回归（checks 356→357；全仓 1328→1329）

- 新 `checks.rs::string_pop_remove_insert_run_and_borrow`：
  - 运行程序 → **`c1=128512 c2=20013 l1=3 c3=233 eq1=true eq2=true eq3=true l2=6 c4=20013 eq4=true l3=4 c5=128512 l4=0 c6=97 c7=102 eq5=true eq6=true gl=30 geq=true`**（exit 0；UTF-8 1/2/3/4 字节、空串、首/尾/中删除、字符边界插入、末尾追加、插入增长 10×`'中'`）；
  - panic 6 例（空串 pop、remove 越界、remove 切续字节、insert 越界、insert 切续字节、空串 insert idx 1）→ exit 9；
  - 借用冲突 3 例（pop/insert 与 `s[0..1]` 切片、remove 与 `(&s) as &str` 视图）→ `E-BORROW-CONFLICT` + “`s`”；
  - 负例 10 例（不可变 3、元数 3、`idx` i64、`ch` i64、首参 i64、返回 `char`→i64）；
- 既有 356 checks 全过；checks 356→**357**、全仓 1328→**1329**；dap 33、bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1329** / 93 行 / 诊断码 99 / 全门 **376.3s**（含 Linux musl 交叉 check）；conformance 13 / 57.98s；探针 8 / 2.60s；DAP 33 / 2.74s；test_cmd 18 / 6.35s；checks 357+1 ignored / 159.05s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`08dc0da`）13 / 55.09s / 探针 2.63s / wall 59.87s；**收口重跑（`aeb987b`）13 / 55.02s / 探针 2.64s / wall 59.85s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`aeb987b` → CI run `50383816339` **success**（Windows 1329 项全过 + Ubuntu 绿）/ release run `50383816575` **success**（`dev-latest` Linux full **173,584,551 B**，digest `sha256:711266ed...` 与 `SHA256SUMS-linux` 一致）；见 21 §243 / ci-runs §3.67/§4（无 EBNF 变更，故无 P-17 镜像问题；`workspace/` 镜像仍随文档提交同步）。

## 5. 仍没做（不假装）

- `string_pop` 无 Option 返回（空串直接 panic；要判空先 `string_len(s) == 0`）；`string_remove`/`insert` 的 `idx` 是字节下标（非字符序号，无 `char_index` 换算）；无 `string_replace`/`string_find`/`string_split`/`string_trim`（`str_find` 可按字节定位）；无 `string_reverse`；
- `&mut String` 写穿/`string_as_mut_str`（`&mut str` 写入）未做；`string_push_char`/`string_pop` 等对 `String` 内部裸指针别名不做额外检查（沿用 v1 词法借用）；
- `str` 的 `Hash`/`match`、`str_split`/`str_trim`/`str_rfind`/按字符迭代、`str` `sort`/`min`/`max`、`&mut str` 读重借（`&mut str` 仍不能传给 `str_eq`/`str_contains` 等）；`char` `Hash`/移位右侧/`i as char`；
- `match` 分支块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`String` 排序、`&[T]`/结构体排序；`&mut vec[i]`/`&mut a[i]` 单元素引用；`&mut [T] as &[T]`；`drain`/`retain`/`vec_iter`/`try_with_capacity`；非 Copy 元素切片；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`Vec`/`String` 真实 OOM 注入；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时）；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
