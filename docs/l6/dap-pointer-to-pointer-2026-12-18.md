# DAP 指针的指针 `**pp`（2026-12-18，第 228 轮）

> 第 216/221/222 轮把 DAP `evaluate *p` 从标量 pointee 扩到聚合/枚举/String/Vec，并支持 `*<路径>`（`*h.p`/`*node.next`）；
> 但 `**pp` 仍不支持：指针指向指针时 DWARF 回退 `void *`，`evaluate` 也只剥一层 `*`。
> 本轮补上：指针的指针发真实 baseType（内层指针 DIE）+ `evaluate` 连续 `*` 前缀逐层解引用。

## 1. 语义

- DWARF：`*const *const i64` / `&*const i64` / `**` 链的指针类型：`debug_pointer_type` 对 `TyData::Ptr` 的 pointee 走 `DebugPtrBase::Type(inner)`，内层指针递归发真实指针 DIE；dwarfdump 合成名 `i64 *`（内层）与 `i64 **`（外层，指向 `i64 *` 的指针）；`void *` 仅用于不可表示 pointee（切片/闭包/函数指针等）；
- `evaluate`：**连续 `*` 前缀**（1..=8 个）后接局部名或成员/下标路径；逐层 `pointee_type_of` + `typed_value_at`：
  - `*p`（`p: *const i64`）→ `7`（`i64`）；
  - `*pp`（`pp: &*const i64` / `*const *const i64`）→ `p` 的值（`0x…`，类型 `i64 *`）；
  - `**pp` → 逐层解引用 → `7`（`i64`）；
  - 层数超过实际（`**p`、`***pp`）或基目标非指针（`**x`/`*x`）→ 明确报错（“`…` 不是指针（类型 `i64`），不能解引用”）；
  - `void *` → “没有具体被指类型”；解析失败/读失败明确报错；``*p + 1`/`(*pp).x`/`*h.p.x` 复合表达式仍不支持（含空白/成员后缀不进入多层解引用路径）；
- 类型名以 dwarfdump 合成名为准：`i64 *`（单层）、`i64 **`（指向 `i64 *`）；`pointee_type_of` 对两种写法（`i64 * *` 与 `i64 **`）都能剥一层；
- DAP Locals 仍按 `DW_AT_type` 显示类型与地址（`pp` 显示 `i64 **` + `0x…`）；`*pp` 结果类型 `i64 *`。

## 2. 实现

- `crates/l-codegen-llvm/src/emit.rs`：
  - `debug_pointer_type`：`TyData::Ptr { .. }` 的 pointee 增加分支——`name = debug_type_name(inner)`、返回 `(format!("{name} *"), DebugPtrBase::Type(*inner))`；`debug_type_id` 递归发内层指针 DIE（`i64 *`），外层指针 DIE 的 `baseType` 指向它（`i64 **`）；
  - 递归顺序：内层指针先于外层生成（`DebugPtrBase::Type` → `debug_type_id(inner, depth+1)`），无前向引用问题；既有 `Pointer` 缓存 key 用类型名（`i64 *`/`i64 **` 不冲突）；
- `crates/lanc/src/dap.rs`：
  - `evaluate`：统计表达式前缀连续 `*` 个数 `stars`（`1..=8`；其余情况/空白/空目标按原逻辑失败）；基目标 = 局部名（`locals.get`）或 `eval_path(rest)`；循环 `stars` 次调用既有 `deref_value`（检查指针/pointee/解析地址/`typed_value_at`）；返回最终 `(value, ty)`；
  - 头部文档更新为第 228 轮语义与剩余边界；
- 文档：证据本文件；21 §214。

## 3. 回归（checks 334→335；dap 27→28；全仓 1295→1297）

- `crates/lanc/tests/dap.rs::dap_derefs_pointer_to_pointer`（新，DAP 第 28 个端到端测试）：
  - 程序：`let x = 7i64; let p: *const i64 = (&x) as *const i64; let pp: &*const i64 = &p; let y = **pp; let z = *p; return y + z`（断点第 11 行；exitCode **14**）；
  - `x`=`i64`、`p`=`i64 *` 地址；`pp` 类型含 `i64` 与 `**`、地址；`*pp`=`i64 *` 地址；`**pp`=`7`（`i64`）；`*p`=`7`；`**p`/`***pp`/`**x` 均 `"success":false`+“不是指针”；
- `crates/lanc/tests/checks.rs::debug_info_emits_pointer_to_pointer_type`（新）：
  - `-g` 编译 `show(pp: &*const i64, p: *const i64)` + `main` 的 `p`/`pp`；`llvm-dwarfdump --debug-info` 含 `"i64 *"` 与 `"i64 **"`，`DW_TAG_pointer_type` ≥ 2；
- 手工探针：`C:\tmp\ptrptr.man`（`**pp` 运行时返回 7）；dwarfdump 输出 `DW_AT_type (… "i64 *")`/`"i64 **"` 两条指针 DIE；
- 既有 334 checks / 27 dap / 全仓 1295 全过；checks 334→**335**、dap 27→**28**、全仓 1295→**1297**；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1297** / 93 result 行 / 诊断码 99 / 全门 **518.4s**（含 Linux musl 交叉 check 通过）；conformance 13 / 77.51s；探针 8 / 2.46s；DAP 28 / 8.74s；test_cmd 14 / 3.88s；checks 335 + 1 ignored / 159.63s；**门后孤儿 0**。
- **报告**：首跑（`a29478d`）13 / 78.21s / 探针 2.49s / wall 83.08s；**收口重跑（`e0dbc85`）13 / 80.54s / 探针 2.7s / wall 86.08s**；groups 211/211 / ELF true / grammar 4。
- **CI/release**：`e0dbc85` → release run `50222768411` **success**（`dev-latest` Linux full **173,536,724 B**，digest `sha256:dd5bb4fa...` 与 `SHA256SUMS-linux` 一致）；CI run `50222768307` **success**（Windows 1297 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- 复合表达式：`(*pp).x`、`*p + 1`、`*h.p.x`、`**pp.x` 等仍不支持（仅连续 `*` 前缀 + 局部/路径目标）；
- 指针指向指针的更多层（>8）不支持；`void *` 不可解引用；
- `Vec<*const T>` 元素自动解引用（DAP 显示仍为地址元素）；`Vec` 各层前 8 项、payload 仅一层、>32 数组后段、`Vec` 闭包；DAP 函数调用/浮点/char/寄存器求值；词法块隐藏；pause；多帧/CFI；跨平台/裸机；
- 聚合 `==` 语义、`&mut str`、`lanc test` 参数化/跨文件 fixture、`Vec` 切片/`vec_iter`、`&&Vec<T>` 下标；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
