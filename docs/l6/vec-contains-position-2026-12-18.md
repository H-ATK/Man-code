# `vec_contains` / `vec_position` 只读线性查找（2026-12-18，第 263 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 263 轮 = 121/130；目标 21/30。
> 按待修清单 / 100 轮审计 §6“Vec/切片：`vec_contains`/`vec_position`”：补 **`vec_contains(v, x) -> bool`** 与 **`vec_position(v, x) -> i64`**——线性查找；**只读** Vec；元素仅整数/`bool`/`char`/`&str`（`&str` 按内容）；不分配、CS 内允许；其它类型 `E-UNSUPPORTED`。

## 1. 语义

| 内建 | 签名 | 行为 |
|---|---|---|
| `vec_contains(v, x)` | `(&Vec<T>, T) -> bool` | 线性查找是否存在等于 `x` 的元素；只读 `v`；不分配 |
| `vec_position(v, x)` | `(&Vec<T>, T) -> i64` | 返回**首个**等于 `x` 的元素下标（重复元素返回第一个）；未找到 `-1`；只读 `v`；不分配 |

- **元素与比较**：
  - **整数**（`i64`/`i32`/`u64`…）：`icmp eq {ty} %val, %x`（同类型精确相等）；
  - **`bool`**：`icmp eq i8`；**`char`**：`icmp eq i32`（码位相等）；
  - **`&str`**（含 `&mut str` 元素）：按**内容**（`@__man_str_eq(ptr,len,ptr,len)`）；查找值 `&str`/`&mut str`/`&String`/`&mut String` 均可（后两者隐式转 `&str`：`vec_contains(names, &target)`）；
  - **其它**（`f64`/`f32`/`String`/结构体/枚举/`Vec`/数组/元组）：`E-UNSUPPORTED`“`vec_contains` 只支持整数/`bool`/`char`/`&str` 元素，`Vec<T>` 不支持”（help：浮点/`String`/结构体/枚举查找未实现；可手写循环或用 `str_contains`/`str_find`）；
- **只读**：`v` 可为不可变局部（`let v: Vec<i64>`）；`&v` 活跃时查找不冲突；CS 内允许（无分配/无析构/无回调）；`v` 须是地点（`Vec<T>`）；首参非 `Vec<T>` → `E-TYPE-MISMATCH`“`vec_contains` 的第一个参数必须是 `Vec<T>`”；元数 2（`E-CALL-ARITY`“`vec_contains` 需要 2 个参数：`vec_contains(v, x)`”）；查找值类型不符 → `E-TYPE-MISMATCH`（“vec_contains 的查找值需要 `i64`，却得到 `i32`”；`&str` 元素：“需要 `&str`，却得到 `i64`”）；
- **运行期验证**（exit 0）：**`r=11111 c1=true p1=1 p3=-1`**：
  - `Vec<i64>` `[10,20,30,20]`：`vec_contains(a, 20)`=true、`vec_contains(a, 99)`=false、`vec_position(a, 20)`=1（首个）、`vec_position(a, 30)`=2、`vec_position(a, 99)`=-1（+1）；
  - 空不可变 Vec：`vec_contains(im, 1)`=false、`vec_position(im, 1)`=-1（+1 已并入）；
  - `Vec<bool>` `[true,false]`：contains false=true、position true=0、position false=1（+10）；
  - `Vec<char>` `['a','é','z']`：contains `'é'`=true、position `'z'`=2、contains `'q'`=false（+100）；
  - `Vec<&str>` `["pear","apple","fig","apple"]`：contains `"fig"`=true、position `"apple"`=1（首个）、contains `"kiwi"`=false、position `"kiwi"`=-1（+1000）；
  - `&String` 查找值：`let t = string_from("fig"); vec_contains(s, &t)`=true（+10000）；
  - 合计 `r = 1 + 10 + 100 + 1000 + 10000 = 11111`；
- **只读性/CS 验证**：`&Vec` 活跃时 `vec_contains(v, 1)` 编译通过（`print("@{r[0]} @{b}")`）；`critical_section_enter()` 内 `vec_contains`/`vec_position` 编译通过；
- **负例 7 个**：`Vec<f64>` contains、`Vec<String>` position → `E-UNSUPPORTED`；元数 1/3 → `E-CALL-ARITY`；首参 `i64`；`Vec<i64>` 查 `1i32`；`Vec<&str>` 查 `1i64` → `E-TYPE-MISMATCH`。

## 2. 实现

- **HIR（`hir.rs`/`resolve.rs`）**：`VecBuiltin` 加 `Contains`/`Position`；名字 `vec_contains`/`vec_position`；
- **check（`check.rs`）**：共享臂 `Contains | Position`：元数 2；首参 `Vec<T>`；元素白名单 `Int|Bool|Char|Ref<Str>`（否则 `E-UNSUPPORTED` + help）；`&str` 元素查找值期望 `&str`（`infer` + `coerce_ref_string_to_str` + `is_str_ref_like`，否则 `mismatch` label“vec_contains 的查找值”）；其它元素查找值期望 `elem`（`expect` 同 label）；返回 bool / i64；
- **MIR（`mir.rs`/`lower.rs`）**：`VecContains { vec: Place, value: Operand, elem: TyId, ret: TyId }`、`VecPosition { ... }`；lower 从首参 `Vec<T>` 取 `elem`；
- **codegen（`emit.rs`）**：
  - `emit_string_helpers` 的 `need_eq` 扫描新增：`VecContains{&str}`/`VecPosition{&str}` → `need_eq = true`（复用 `@__man_str_eq`）；
  - sets `contains`/`positions` + 扫描；
  - helper `@__man_vec_contains_<id>(ptr %v, {ty} %x) -> i1` 与 `@__man_vec_position_<id>(ptr %v, {ty} %x) -> i64`：`entry` 读 `len`/`datap`（`&str` 先 `extractvalue` 出 `%xd`/`%xl`）；`loop`（`%i` phi，`i >= len` → `miss`）→ `body`（`%val = load {ty}`；标量 `%eq = icmp eq {ty} %val, %x`；`&str` 解包 `%ed`/`%el` 调 `@__man_str_eq`）→ `found`（true / `ret i64 %i`）或 `next`（`inext = i+1`）；
  - codegen 臂：`VecContains` → `call i1 @__man_vec_contains_<id>(ptr v, {ty} xv)`，返回 `(t, "i1")`；`VecPosition` → `call i64 ...`，返回 `(t, "i64")`；
- **借用/检查**：`l-borrow/check.rs`：`check_place_read(f, vec, BorrowKind::Shared, facts, state)` + `check_read_operand(value)`；只读操作数列表加 `VecContains`/`VecPosition`（value）；`collect_refs` 同；`move_check`：`check_place` + `check_operand`；`dce`：`mark_place_read(vec, read)` + `mark_operand(value, read)`；纯 = `operand_is_pure(value)`；`print`：`vec_contains(v, x)`/`vec_position(v, x)`；`verify`：`rvalue_ty` ret、used locals（vec.local + value）；CS 不报（无分配/无回调）；
- 文档：13 章 263 段、10 章借用补充、手册 §2.3（速查 + 新条目）；**无新诊断码（99 不变）、无新关键字、无 EBNF 变更**。

## 3. 回归（checks 362→363；全仓 1335→1336）

- 新 `checks.rs::vec_contains_position_run_and_borrow`：
  - 运行 → `r=11111 c1=true p1=1 p3=-1`（i64 含重复/首个匹配/未找到、空不可变 Vec、bool、char、`&str` 内容 + `&String` 隐式转）；
  - 只读性：`&Vec` 活跃时查找编译通过；CS 内查找编译通过；
  - 负例 7 例：`Vec<f64>`/`Vec<String>` → `E-UNSUPPORTED`；元数 1/3；首参 `i64`；`i32`/`i64` 查找值类型不符；
- 既有 362 checks 全过；checks 362→**363**、全仓 1335→**1336**；dap 34、bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：**一次通过** exit 0 / **1336** / 93 行 / 诊断码 99 / 全门 **395.0s**（含 Linux musl 交叉 check）；conformance 13 / 56.99s；探针 8 / 2.57s；DAP 34 / 3.09s；test_cmd 18 / 4.80s；checks 363+1 ignored / 159.05s；**门后孤儿 0**；clippy 0。
- **报告**：首跑（`c57dc36`）13 / 57.31s / 探针 2.58s / wall 62.84s；**收口重跑（`844f3a3`）13 / 54.22s / 探针 2.59s / wall 58.94s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`844f3a3` → CI run `50416138515` **success**（Windows 1336 项全过 + Ubuntu 绿；Windows 00:11:28→00:19:14Z，约 7m46s）；release run `50416138633` **success**（`dev-latest` Linux full **173,597,904 B**，digest `sha256:08254144...` 与 `SHA256SUMS-linux` 一致）；`c57dc36` CI `50413282349` **success**；见 21 §249 / ci-runs §3.73/§4（无 EBNF 变更）。

## 5. 仍没做（不假装）

- `vec_contains`/`vec_position`：仅整数/`bool`/`char`/`&str`；**浮点**（NaN/精度）查找未做；`String`/结构体/枚举/数组/元组查找未做；无自定义谓词（`vec_any`/`vec_find`）；无 `vec_position` 起始偏移/末次（`rposition`）；线性 O(n)；不支持 `&Vec<T>` 作第一参（用 `Vec<T>` 地点；`&v` 活跃时可查但传参仍写 `v`）；
- 仍缺：`vec_iter`/`drain` 迭代器、`vec_concat`/`extend`、`vec_try_with_capacity`；`vec_sort` 浮点/结构体/自定义比较器/更优复杂度；`vec_retain` 闭包/`&dyn Fn` 谓词与 owned 元素；`vec_swap_remove` 不保序；`&mut Vec<T>` 第一参；`&mut [T] as &[T]`；非 Copy 元素切片；`Vec`/`String` 真实 OOM 注入/allocator 注入/`Region`/`PlatformSpec`；`String`：`string_replace`/`find`/`split`/`trim`/`reverse`、`&mut String` 写穿；`str`：`str_split`/`replace`/`repeat`/按字符迭代/`Hash`/`match`/`min`/`max`、`&mut str` 写入、`str_trim` 仅 ASCII 空白；`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`String` 排序、`&[T]`/结构体排序；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时）；DAP 剩余（函数调用/方法调用、寄存器、`as`、char 算术、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
