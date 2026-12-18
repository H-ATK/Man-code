# `vec_retain` / `vec_swap_remove` 与 `&mut v[i]` 核实更正（2026-12-18，第 260 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 260 轮 = 118/130；目标 18/30。
> 按待修清单 / 100 轮审计 §6“Vec/切片：`retain`、`vec_iter`、`swap_remove`……”：补 **`vec_retain`（fn 指针回调）** 与 **`vec_swap_remove`**；同时**更正**此前“`&mut vec[i]`/`&mut a[i]` 单元素可变引用未做”的错误标注（实测已可用，新增回归锁定）。

## 1. 语义

| 内建 | 签名 | 行为 |
|---|---|---|
| `vec_retain(v, pred)` | `(&mut Vec<T>, fn(T) -> bool) -> ()` | 原地**稳定**筛选：双指针（`i` 读、`w` 写，`w<=i`）对每个元素调 `pred`（fn 指针返回 `bool`），为真保留到 `w` 并 `w++`，扫描完 `len = w`；保持相对顺序；**仅 Copy 元素**；不分配、不析构 |
| `vec_swap_remove(v, index)` | `(&mut Vec<T>, usize) -> T` | `index < len` 否则 panic；取出 `index` 处元素返回；若 `index != len-1` 把**最后一个元素搬到 `index`**；`len -= 1`；`index == len-1` 直接取末尾；不分配、不析构（owned 元素 move 语义） |

- **`pred` 是 fn 指针**：`fn(T) -> bool`——命名函数（`vec_retain(v, is_even)`）或 fn 指针变量（`let f: fn(i64) -> bool = is_even; vec_retain(v, f)`）；**闭包不隐式转 fn 指针**（`|x| ...` 是 `Closure` 类型；本仓闭包语法还要求显式参数/返回类型）；谓词签名不匹配报 `E-TYPE-MISMATCH`：`vec_retain 的谓词需要 `fn(i64) -> bool`，却得到 `i64` / `fn(i64) -> i64``；
- **元素限制**：`vec_retain` 只支持 **Copy** 元素（`TyData::is_copy`：整数/浮点/`bool`/`char`/裸指针/薄/胖引用/全 Copy 数组/元组/结构体；`&str` 是 Copy 胖引用，可作元素：`Vec<&str>` + `fn is_hi(s: &str) bool`）；`Vec<String>` 等 owned 元素报 `E-UNSUPPORTED`“`vec_retain` 只支持 Copy 元素，`Vec<String>` 的元素不是 Copy”（help：用 `vec_drain`/`vec_truncate` 或新建 Vec 循环筛选）；`vec_swap_remove` 对任意 `T` 可用（owned 元素：返回被移除元素、末尾 move 进槽位；如 `let y = vec_swap_remove(t, 0usize)` 后 `string_eq_str(y, "a")`、剩余元素继续 `vec_pop`）；
- **CS**：`vec_retain` 在临界区内报 `E-CS-EFFECT`“`vec_retain` 会调用回调（可能分配/未知效果）”；`vec_swap_remove` 只搬移元素，CS 内允许；
- **借用**：两项都写 Vec 地点——对活跃 `v[..]` 切片或 `&Vec` 报 `E-BORROW-CONFLICT`“无法写入 `v`：它正被 `&v` 借用”；`pred`/`index` 只读；
- **运行期验证**（exit 0）：**`r=1111 l1=3 l2=3 l3=4 l4=0 l5=2 l6=2 l7=3 l8=1 eqs=true`**：
  - `Vec<i64>` `[1..6]` → `vec_retain(is_even)` → `[2,4,6]`（`l1=3`，顺序保持）；
  - `vec_retain(is_positive)` 全保留（`l2=3`）→ `vec_push(8)`（`l3=4`，容量/追加仍正常）；
  - `vec_retain(never)` 全删（`l4=0`）；
  - `Vec<bool>` `[true,false,true,false]` → `vec_retain(keep_bool)` → `[true,true]`（`l5=2`）；
  - `Vec<&str>` `["a","hi","hi","b"]` → `vec_retain(is_hi)` → `["hi","hi"]`（`l6=2`）；
  - `Vec<i64>` `[1,2,3,4]`：`swap_remove(1)=2` 剩 `[1,4,3]`（`l7=3`）→ `swap_remove(0)=1` 剩 `[3,4]` → `swap_remove(1)=4` 剩 `[3]`（`l8=1`）；
  - `Vec<String>` `["a","b","c"]`：`swap_remove(0)="a"` 剩 `[c,b]` → `swap_remove(1)="b"` 剩 `[c]` → `vec_pop()="c"` → `eqs=true`；
- **panic 2 例**（exit 9）：`vec_swap_remove` 空 Vec 取 0；`index == len`；
- **错误**：`vec_retain` 不可变地点、元数 1、谓词 `1i64`、谓词返回 `i64`、CS 内；`vec_swap_remove` 不可变地点、元数 1、下标 `i64`（“需要 `u64`”）、首参 `i64`；
- **`&mut v[i]` 更正**：`&mut v[i]`、`&mut a[i]`、`&mut p.x`、`&mut s[i]`（`&mut [T]` 下标）**已可用**：`if true { let r: &mut i64 = &mut v[0]; *r = 9i64 }` → 之后 `v[0]`/`a[0]`/`p.x`/`a[1]` 依次为 9/9/9/7；Man **没有裸 `{ }` 块语句**，收窄借用用 `if true { }` 或函数作用域；v1 词法借用：`r` 活着时读 `v` 仍报 `E-BORROW-CONFLICT`（“无法读取 `v[…]`：它正被 `&mut v[…]` 借用”）——这不是“不支持单元素引用”，而是借用未结束。

## 2. 实现

- **HIR（`hir.rs`/`resolve.rs`）**：`VecBuiltin` 加 `Retain`/`SwapRemove`；名字 `vec_retain`/`vec_swap_remove`；
- **check（`check.rs`）**：`SwapRemove` 臂：首参 `Vec<T>`（否则 `E-TYPE-MISMATCH`“`vec_swap_remove` 的第一个参数必须是 `Vec<T>`”）、可变地点（“要修改 Vec，第一参必须是可变地点（`let mut`）”）、下标 `usize`（label“vec_swap_remove 的下标”）、返回 `elem`；`Retain` 臂：首参同、可变地点、`is_copy` 检查（`E-UNSUPPORTED` + help）、`fn_ty = self.types.intern(TyData::Fn { params: vec![elem], ret: bool })`、`infer(args[1], Some(fn_ty))` + `expect(..., "vec_retain 的谓词")`、返回 unit；
- **MIR（`mir.rs`/`lower.rs`）**：`VecRetain { vec: Place, pred: Operand, elem: TyId, ret: TyId }`、`VecSwapRemove { vec, index, elem, ret }`；lower 从首参 `Vec<T>` 取 `elem`；
- **codegen（`emit.rs`）**：sets `retains`/`swap_removes` + 扫描；helper：
  - `@__man_vec_retain_<id>(ptr %v, ptr %pred)`：`entry` 读 `len`/`datap` → `loop`（`%i`、`%w`）→ `body`：`%val = load {ty}, ptr %pi`、`%keep8 = call i8 %pred({ty} %val)`（bool 返回 i8 0/1；`&str` 等胖引用 `T` 按 `{ i8*, i64 }` 值传）、`%keep = icmp ne i8 %keep8, 0` → `store`（写到 `w`、`w1 = w+1`）/`next`（`%wnext` 选 `w1`/`w`；`inext = i+1`）→ `fin`：`store i64 %w, ptr %lenp`；
  - `@__man_vec_swap_remove_<id>(ptr %v, i64 %idx) -> {ty}`：`oob = idx >= len` → `trap`（`@l.panic`）；`ok`：取 `val`（`load {ty}`）、`last = len-1`、`islast` → `fin` 或 `move`（`lastv = load`；`store lastv → idx`）；`fin`：`store last, lenp`；`ret {ty} %val`；
  - codegen 臂：`VecRetain` → `call void @__man_vec_retain_<id>(ptr v, ptr pv)`；`VecSwapRemove` → `call {ty} @__man_vec_swap_remove_<id>(ptr v, i64 iv)`，返回 `(t, ty)`；
- **借用/检查**：`l-borrow/check.rs` 写地点 + 读 `pred`/`index`（返回冲突列表）；只读操作数列表；`collect_refs`；`move_check`（`check_place` + `check_operand`）；`dce`（`mark_place_write` + `mark_operand`；非纯）；`print`（`vec_retain(v, pred)`/`vec_swap_remove(v, index)`）；`verify`：`rvalue_ty`（ret）、used locals、CS 效果（`VecRetain` → “`vec_retain` 会调用回调（可能分配/未知效果）”；`VecSwapRemove` 不报）；
- 文档：13 章 260 段（含 `&mut v[i]` 更正）、10 章借用补充、手册 §2.3（Vec 内建速查 + 新条目 + `&mut` 单元素引用核实）；**无新诊断码（99 不变）、无新关键字、无 EBNF 变更**。

## 3. 回归（checks 359→361；全仓 1331→1333）

- 新 `checks.rs::vec_retain_and_swap_remove_run_and_borrow`：
  - 运行 → `r=1111 l1=3 l2=3 l3=4 l4=0 l5=2 l6=2 l7=3 l8=1 eqs=true`；
  - panic 2 例（空 Vec、`index == len` → exit 9）；
  - 借用冲突 4 例：`vec_retain`/`vec_swap_remove` 与活跃 `v[0..2]` 切片、`&Vec` → `E-BORROW-CONFLICT`“无法写入 `v`”；
  - 负例 10 例：`vec_retain` owned 元素（`E-UNSUPPORTED`）、不可变地点、元数、谓词 `1i64`、谓词返回 `i64`、CS 内（`E-CS-EFFECT`）；`vec_swap_remove` 不可变地点、元数、下标 `i64`、首参 `i64`；
- 新 `checks.rs::vec_mut_elem_refs_still_work`：`&mut v[i]`/`&mut a[i]`/`&mut p.x`/`&mut s[i]` 运行 → `v0=9 a0=9 x=9 a1=7`；`r` 活着时读 `v` → `E-BORROW-CONFLICT`（词法借用，不是“不支持”）；
- 既有 359 checks 全过；checks 359→**361**、全仓 1331→**1333**；dap 33、bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：**一次通过** exit 0 / **1333** / 93 行 / 诊断码 99 / 全门 **384.0s**（含 Linux musl 交叉 check）；conformance 13 / 54.89s；探针 8 / 2.64s；DAP 33 / 3.43s；test_cmd 18 / 4.68s；checks 361+1 ignored / 159.07s；**门后孤儿 0**；clippy 0。
- **报告**：首跑（`5a51859`）13 / 55.96s / 探针 2.59s / wall 60.85s；**收口重跑（`b104b9c`）13 / 57.30s / 探针 2.60s / wall 62.91s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`b104b9c` → CI run `50402568816` **success**（Windows 1333 项全过 + Ubuntu 绿；Windows 22:33:41→22:42:56Z，约 9 分钟偏慢；Tests/Clippy/Portable/Smoke 全过）；release run `50402568809` **success**（`dev-latest` Linux full **173,592,141 B**，digest `sha256:b12e3d9c...` 与 `SHA256SUMS-linux` 一致）；`5a51859` CI `50398764184` **success**；见 21 §246 / ci-runs §3.70/§4（无 EBNF 变更）。

## 5. 仍没做（不假装）

- `vec_retain`：只接受 **fn 指针**（无闭包捕获/`&dyn Fn` 谓词）；只支持 Copy 元素（owned 元素需 `vec_drain`/`vec_truncate`/新建 Vec）；不分配；回调里不能访问 Vec（fn 指针无捕获；全局 `static mut` 另受限制）；
- `vec_swap_remove`：不保持剩余元素顺序（定义如此；要保序用 `vec_remove`）；越界 panic（无 Option）；与 `vec_drain` 一样无容量回收；
- 仍缺：`vec_iter`/`drain` 迭代器、`vec_sort`（整数/`&str`/结构体排序）、`vec_contains`/`vec_position`、`vec_concat`/`extend`、`vec_try_with_capacity`；`&mut Vec<T>` 作内建第一参；`&mut [T] as &[T]` 显式降级；非 Copy 元素切片；`Vec`/`String` 真实 OOM 注入/allocator 注入/`Region`/`PlatformSpec`；`String`：`string_replace`/`find`/`split`/`trim`/`reverse`、`&mut String` 写穿；`str`：`str_split`/`replace`/`repeat`/按字符迭代/`Hash`/`match`/`sort`/`min`/`max`、`&mut str` 写入；`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`String` 排序、`&[T]`/结构体排序；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时）；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器/函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
