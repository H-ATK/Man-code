# 聚合 pointee 指针真实 DWARF baseType（2026-12-17，第 221 轮）

> 第 177 轮起指针显示 `T *`/`void *`；第 216 轮支持 `*p` 解引用，但只对标量 pointee 有效：
> 聚合 pointee（`*const Point`/`*const Msg`/`&String`）的 DWARF 指针 DIE baseType 是 `void`，
> 类型名写 `void *`，`*pp` 报“没有具体被指类型”。本轮让这些指针发**真实 baseType**，`*p` 可解引用聚合/枚举/String/Vec。

## 1. 语义

- `let pp: *const Point = (&pt) as *const Point`：`pp` 类型名 **`Point *`**（不再是 `void *`）；`evaluate *pp` → `Point { x: 3, y: 4 }`（类型 `Point`）；
- `let mp: *const Msg = (&m) as *const Msg`：`mp` 类型 **`Msg *`**；`*mp` → `Msg::Move(9)`（类型 `Msg`；变体+payload）；
- `let sp: &String = &s`：`sp` 类型 **`String *`**；`*sp` → `"hi"`（类型 `String`，字符串内容）；
- 指针指向 `Vec<T>` 同样发 `Vec<T> *`（`*vp` 按聚合显示 `elems`）；指针指向指针仍 `void *`（`**pp` 不保证）；
- **自引用/互递归**：`struct Node { val: i64, next: *const Node }` 的 `next` 回退 **`void *`**（不递归发 DIE，仍显示地址；`*node.next` 报错）；
- 指针变量/参数/局部本身仍显示 16 位十六进制地址（不解引用时行为不变）；`p` 仍 `0x…`；
- `-g` 可复现性不变（同一源码两次构建逐字节相同；metadata 顺序确定）。

## 2. 实现（`crates/l-codegen-llvm/src/emit.rs`）

- `DebugPointerInfo` 从 `(String, Option<(String,u64,&str)>)` 改为 `(String, DebugPtrBase)`；新增 `enum DebugPtrBase { Scalar(String,u64,&'static str), Type(TyId), Void }`；
- `debug_pointer_type`：标量 → `Scalar`（原行为）；`Struct`/`Enum`/`String`/`Vec` pointee → 类型名 `debug_type_name(inner) + " *"`、`Type(inner)`；其余（函数指针/切片/闭包/`&str` 等）→ `void *`/`Void`；
- `debug_type_id` 指针分支：
  - `Scalar` → basic type（原行为）；
  - `Type(inner)` → 递归 `debug_type_id(inner)` 发真实结构体/枚举/合成聚合 DIE，指针 `baseType` 指向它；递归中失败（返回 None）→ 回退 `debug_void_ptr_id`；
  - `Void` → `debug_void_ptr_id`；
- 自引用哨兵：结构体分支在发字段前 `struct_ids.insert(name, 0)`；查表见 `0` 返回 `None`（正在构建 → 指针分支回退 `void *`）；字段失败时移除哨兵再返回 `None`；构建完成写入真实 id（替换 0）；枚举分支查表同样把 `0` 视为不可用；
- 按需发 DIE：只有指针参数/局部、没有该类型变量的函数，指针分支会递归发被指结构体/枚举 DIE（`llvm-dwarfdump` 证据：`l.show` 的 `pp: Point *` → baseType `Point`，`Point` DIE 先出现）；
- 不改 DAP 代码（`pointee_type_of`/`typed_value_at` 已支持 `Point`/`Msg`/`String`）；仅更新 DAP 文件头支持/边界说明与 `formats_pointer_addresses` 单测（`Point *`/`Msg *`/`String *` 的 `pointee_type_of`）。

## 3. 回归（dap 25→26；checks 326→327；全仓 1285→1287）

- `crates/lanc/tests/dap.rs::dap_derefs_aggregate_pointers`（新，端到端 `-g` + DAP）：
  - 源码：`Point`、`Msg`、`Node { val, next: *const Node }`；`pp: *const Point`、`mp: *const Msg`、`sp: &String`、自引用 `node.next = &node`；断点第 35 行 return（exit 4）；
  - `pp` → `Point *` + `0x…`；`*pp` → `Point { x: 3, y: 4 }`；
  - `mp` → `Msg *`；`*mp` → `Msg::Move(9)`；
  - `sp` → `String *`；`*sp` → `"hi"`；
  - `node` → `Node { val: 1, next: 0x… }`；`node.next` → `void *` + 地址（自引用回退）；
- `crates/lanc/tests/dap.rs::dap_evaluates_pointer_deref`（第 216 轮测试更新）：`*pp` 从“应报错”改为**应解引用为 `Point { x: 3, y: 4 }`**（新能力，非放宽）；`*p`/`*x`/`p` 断言保持；
- `crates/lanc/tests/checks.rs::debug_info_emits_aggregate_pointer_types`（新，`llvm-dwarfdump`）：
  - 源码含 `Point`/`Msg`/`Node`/`fn show(pp: *const Point, mp: *const Msg)`（`show` 在 `main` 前，只有指针参数）与 `main` 的 `Point`/`Msg`/自引用 `Node`；
  - 断言 DWARF 有 `DW_TAG_pointer_type`、`"Point *"`、`"Msg *"`、`Point`/`Msg`/`Node` DIE、`"void *"`（Node.next 回退）、`l.show` 与 `Point *` 同时存在；
- 既有测试：`dap` 26 全过、`checks` 327 全过、`conformance::host_debug_executable_build_is_reproducible` 通过；dap 25→**26**、checks 326→**327**、全仓 1285→**1287**；诊断码 99 不变。

## 4. 本地门 / 报告

- **本地门**：exit 0 / **1287** / 93 result 行 / 诊断码 99 / 全门 **577.9s**（含 Linux musl 交叉 check 通过）；conformance 13 / 56.68s；探针 8 / 2.81s；DAP 26 / 9.02s；test_cmd 14 / 5.84s；checks 327 + 1 ignored / 161.59s；**门后孤儿 0**。
- **报告**：首跑（`b217fba`）13 / 56.68s / 探针 3.05s / wall 63.07s；**收口重跑（`9490467`）13 / 54.01s / 探针 2.94s / wall 60.02s**；groups 211/211 / ELF true / grammar 4。
- **CI/release**：`9490467` → release run `50069926979` **success**（`dev-latest` Linux full **173,548,580 B**，digest `sha256:927af10c...` 与 `SHA256SUMS-linux` 一致）；CI run `50069927020` **success**（Windows 1287 项全过 + Ubuntu 绿）；用户“本轮结束后先暂停”，本轮收口后暂停。

## 5. 文档

- 证据 `docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、21 §207；DAP 文件头（支持/没做）更新；待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 221 轮 = 79/80；目标 9/10）。

## 6. 仍没做（不假装）

- 自引用/互递归结构体里的指针字段仍回退 `void *`（不递归发 DIE；`*node.next` 报错）；指针指向指针仍 `void *`；`**pp`/`*p + 1`/`(*pp).x` 等复合表达式不支持（仅单层 `*p` 与 `p.x` 路径）；
- `evaluate` 仍不支持函数调用/浮点/char/寄存器/词法块隐藏/pause/多帧；`Vec` 各层前 8 项、payload 仅一层、>32 数组后段；
- `lanc test` 参数化/跨文件 fixture/自定义消息；`Vec` 下标、`vec_get` 等；聚合 `==` 语义；`&mut str` 目标；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
