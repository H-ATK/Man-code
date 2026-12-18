# `Vec` 原地编辑内建：`vec_reverse` / `vec_drain` / `vec_truncate`（2026-12-18，第 258 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 258 轮 = 116/130；目标 16/30。
> 按待修清单 / 100 轮审计 §6“Vec/切片：`try_reserve`/`drain`/`retain`、`vec_iter`……”补：`vec_drain`（审计点名）+ 互补的 `vec_truncate` 与 `vec_reverse`（原地、不分配；owned 元素析构）。

## 1. 语义

| 内建 | 签名 | 行为 |
|---|---|---|
| `vec_reverse(v)` | `(&mut Vec<T>) -> ()` | 原地反转元素顺序（任意 `T`：整数/`String`/结构体）；`i` 从头、`j` 从尾（`i<j`）用栈缓冲按元素字节交换；**不分配、不析构**；空/单元素 no-op |
| `vec_drain(v, start, end)` | `(&mut Vec<T>, usize, usize) -> ()` | 移除 `[start, end)`：**owned 元素在区间内逐个析构**（`__man_drop_<id>`；Copy 元素无析构），`memmove` 把 `[end..len)` 左移到 `start`，`len -= end-start`；`0 <= start <= end <= len` 否则 **panic**；不分配；`start == end` 为空操作 |
| `vec_truncate(v, new_len)` | `(&mut Vec<T>, usize) -> ()` | `new_len < len`：析构 `[new_len, len)` 并 `len = new_len`；`new_len >= len`：**no-op**（不 panic）；不分配 |

- **`v` 须可变 `Vec<T>` 地点**（`let mut v`）；`start`/`end`/`new_len` 是 `usize`；三项都**不分配**（CS 内：`vec_reverse` 允许；`vec_drain`/`vec_truncate` 仅当元素 drop glue 可能释放堆内存时报 `E-CS-EFFECT`，与 `Statement::Drop` 同口径）；
- **借用**：三项都**写 Vec 地点**（与 `vec_clear`/`vec_insert` 同规则）：`v[a..b]` 切片、`&v`、`&mut v` 活着时 → `E-BORROW-CONFLICT`“无法写入 `v`：它正被 `&v` 借用”；`vec_drain` 读起止下标、`vec_truncate` 读新长度；
- **运行期验证**（exit 0）：`Vec<i64>` `[1,2,3,4,5]` → `vec_reverse` 后 `v[0..5]=5,4,3,2,1`（`r=1`）；`vec_drain(v,1,3)` → `[5,2,1]`（`l1=3`，`r=11`）；`vec_truncate(v,2)` → len 2；`vec_truncate(v,9)` no-op → len 2；`vec_drain(v,0,0)` no-op → len 2；空 `Vec<i64>`：`vec_reverse`/`vec_drain(0,0)`/`vec_truncate(3)` 全 no-op（len 0）；`Vec<String>`：`[a,b,c]` → `vec_reverse`（`[c,b,a]`）→ `vec_pop`='a'、`vec_drain(0,1)` 析构 'c' 剩 `[b]`（`l6=1`）→ `vec_pop`='b'；`[x,y,z]` → `vec_truncate(1)` 析构 y,z（`l7=1`）→ `vec_pop`='x'；合并输出 **`r=11 l1=3 l2=2 l3=2 l4=2 l5=0 l6=1 l7=1 eqs=true`**；
- **panic**（exit 9）：`vec_drain(v,1,0)`（start>end）、`vec_drain(v,0,2)`（end>len，len=1）、空 Vec `vec_drain(v,0,1)`；
- **错误**：不可变 Vec → `E-TYPE-MISMATCH`“`vec_reverse` 要修改 Vec，第一参必须是可变地点（`let mut`）”（drain/truncate 同）；元数 → `E-CALL-ARITY`（`vec_reverse(v,1usize)`、`vec_drain(v,0usize)`、`vec_truncate(v)`）；`start`/`new_len` 传 i64 → “vec_drain 的起始下标需要 `u64`，却得到 `i64`”/“vec_truncate 的新长度需要 `u64`，却得到 `i64`”（usize 显示为 u64）；首参非 Vec → “`vec_reverse` 的第一个参数必须是 `Vec<T>`”。

## 2. 实现

- **HIR（`hir.rs`/`resolve.rs`）**：`VecBuiltin` 加 `Reverse`/`Drain`/`Truncate`；名字 `vec_reverse`/`vec_drain`/`vec_truncate`；
- **check（`check.rs` 新共享臂）**：元数 1/2/3；首参 `Vec<T>`；可变地点；`vec_truncate` 读 `new_len: usize`、`vec_drain` 读 `start`/`end: usize`；返回 unit；
- **MIR（`mir.rs`/`lower.rs`）**：`VecReverse { vec, elem, ret }`、`VecDrain { vec, start, end, elem, ret }`、`VecTruncate { vec, new_len, elem, ret }`；`lower.rs` 从 `Vec<T>` 取 `elem`；
- **codegen（`emit.rs`）**：
  - `collect_drop_types` 把 `VecDrain`/`VecTruncate` 的 `elem` 入栈（owned 元素 `__man_drop_<id>` 按需生成；drain/truncate helper 直接调 drop glue，不依赖 drop_elems）；
  - `emit_vec_helpers`：sets `reverses`/`drains`/`truncates` + 扫描；helper：
    - `@__man_vec_reverse_<id>(ptr %v)`：`tmp = alloca [size x i8]`；循环 `i` 从头、`j = len-1-i`；条件 `(len-i) > 1 && i < j`（**修过两次**：最初 `rem>1` 在 len=5 时会把已交换的对再换回去；仅 `i<j` 时 len=0 会下溢成 u64::MAX 导致访问 null 崩溃 → 两条件同时用）；`i<j` 时 3 次 `memcpy` 交换；
    - `@__man_vec_drain_<id>(ptr %v, i64 %start, i64 %end)`：`start>end || end>len` → panic；owned 时 `[start,end)` 循环 `call @__man_drop_<id>`；`memmove` 左移 `(len-end)*size` 字节；**`cnt==0` 跳过 memmove**（空 Vec 的 null 指针不传 memmove）；`len -= end-start`；
    - `@__man_vec_truncate_<id>(ptr %v, i64 %new_len)`：`new_len >= len` → ret；owned 时 `[new_len,len)` 循环析构；`len = new_len`；
  - codegen 臂：`VecReverse`/`VecDrain`/`VecTruncate` 调对应 helper，返回 `(String::new(),"void")`；
- **借用/检查**：`l-borrow/check.rs` `check_write_place`（三项）+ 读操作数（drain start/end、truncate new_len）+ 读操作数列表 + `collect_refs`；`move_check` 同步；`dce` 写标记 + 读标记 + 纯列表 false；`print` 打印 `vec_reverse(...)`/`vec_drain(...)`/`vec_truncate(...)`；`verify`：`rvalue_ty` 返回 ret、used locals、CS 效果（`drop_glue_allocs(types, elem)` 判定）；
- 文档：13 章 258 段、10 章借用补充、手册 Vec 内建段；**无新诊断码（99 不变）、无新关键字、无 EBNF 变更**。

## 3. 回归（checks 357→358；全仓 1329→1330）

- 新 `checks.rs::vec_reverse_drain_truncate_run_and_borrow`：
  - 运行程序 → **`r=11 l1=3 l2=2 l3=2 l4=2 l5=0 l6=1 l7=1 eqs=true`**（exit 0；i64 反转/区间移除/截断/no-op/空 Vec/String 反转+pop+drain+truncate 析构）；
  - panic 3 例（drain start>end、end>len、空 Vec end 越界）→ exit 9；
  - 借用冲突 3 例（reverse/truncate 与 `v[0..2]` 切片、drain 与 `&Vec`）→ `E-BORROW-CONFLICT` + “`v`”；
  - 负例 9 例（不可变 3、元数 3、drain start i64、truncate len i64、首参 i64）；
- 既有 357 checks 全过；checks 357→**358**、全仓 1329→**1330**；dap 33、bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：**一次通过** exit 0 / **1330** / 93 行 / 诊断码 99 / 全门 **376.0s**（含 Linux musl 交叉 check）；conformance 13 / 55.66s；探针 8 / 4.16s；DAP 33 / 3.55s；test_cmd 18 / 5.01s；checks 358+1 ignored / 159.11s；**门后孤儿 0**；clippy 0。
- **报告**：首跑（`d8e5d23`）13 / 71.73s / 探针 2.69s / wall 76.95s（偏慢）；**收口重跑（`9cbc90a`）13 / 54.73s / 探针 2.69s / wall 59.89s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`9cbc90a` → CI run `50390691538` **success**（Windows 1330 项全过 + Ubuntu 绿；Tests 5m17s） / release run `50390691514` **success**（`dev-latest` Linux full **173,586,422 B**，digest `sha256:ec6afc3a...` 与 `SHA256SUMS-linux` 一致）；`d8e5d23`（第 257 轮收口指针）CI `50386113567` **success**；见 21 §244 / ci-runs §3.68/§4（无 EBNF 变更）。

## 5. 仍没做（不假装）

- `vec_retain`（谓词回调；需 fn 指针/闭包调用 ABI）、`vec_iter`/`drain` 迭代器、`vec_swap_remove`、`vec_sort`（整数/`&str`/结构体排序）、`vec_contains`/`vec_position`、`vec_concat`/`extend`；
- `vec_drain` 的 `start`/`end` 越界直接 panic（无 Option/Result）；`vec_truncate` 对 `new_len > len` 静默 no-op；`vec_reverse` 用栈 `alloca [elem_size]`（超大元素类型的栈占用）；
- `&mut vec[i]`/`&mut a[i]` 单元素可变引用；`&mut Vec` 作内建第一参；`&mut [T] as &[T]`；非 Copy 元素切片；`Vec`/`String` 真实 OOM 注入/allocator 注入；`try_with_capacity`；
- `String`：`string_replace`/`find`/`split`/`trim`/`reverse`、`&mut String`/`&mut str` 写穿；`str` 的 `Hash`/`match`/`split`/`trim`/`rfind`/按字符迭代/排序/`&mut str` 读重借；`char` `Hash`/移位右侧/`i as char`；`match` 分支块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；
- `Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时）；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；
- P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
