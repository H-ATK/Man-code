# DAP `Vec<&str>`/`Vec<&[T]>` 元素与类型名（2026-12-17，第 217 轮）

> 第 215 轮打通 `Vec<&str>` 元素实参（`vec_push(v, &s)`），第 216 轮 DAP 支持 `*p`；
> 但 DAP 读 `Vec<&str>` 时类型名是 `Vec<str *>`、元素按 8 字节指针读成 `0x…`——**把 16 字节矮引用误当指针**。
> 根因：`debug_type_name` 对所有引用统一写 `T *`（`&str` → `str *`、`&[T]` → `T *`），
> 与合成 DIE（`&str`/`&[T]` 16 字节 `{ptr,len}`）不一致。本轮修正命名并验证元素显示/下标求值。

## 1. 语义

- `Vec<&str>` 的 DAP 类型名 = `Vec<&str>`；元素按 16 字节 `{ptr,len}` 读取内容：`elems: ["hi", "yo"]`；`evaluate v[0]` → `"hi"`；
- `Vec<&[i64]>` 的 DAP 类型名 = `Vec<&[i64]>`；元素按 16 字节 `{ptr,len}` 显示（含切片内容）：`elems: [&[i64] { ptr: 0x…, len: 3, elems: [1, 2, 3] }]`；`evaluate vs[0]` 可用；
- `&str` / `&[T]` 的合成 DIE 本来就叫 `&str` / `&[T]`（第 180/184 轮）；本轮只改类型名，让 `Vec<...>`/`&[...]` 合成名与之一致；
- `Vec<String>`、`Vec<Point>`、`Vec<Enum>`、`Vec<i64>`、`Vec<i64 *>` 行为不变；`*const T` 指针仍显示 `T *`；
- 仅影响 `-g` 调试信息类型名与 DAP 显示；不改语言语义/ABI/布局。

## 2. 实现

- `crates/l-codegen-llvm/src/emit.rs` `debug_type_name`：`TyData::Ref` 分支改：
  - `Ref{Str, mutable=false}` → `&str`；
  - `Ref{Slice(elem)}` → `&[<elem>]`（递归命名）；
  - 其它引用与 `Ptr` 仍 `T *`；
- `crates/lanc/src/dap.rs`：无需改元素读取逻辑——`format_vec_elements`/`eval_path` 已按元素类型名查 `aggregates`（`&str`/`&[T]` 合成结构体 16 字节）并走 `format_aggregate`（`&str` 走字符串内容、`&[T]` 走切片 ptr/len+元素）；修正类型名后自动正确；
- 文件头注释补第 217 轮说明。

## 3. 回归（dap 23→24；全仓 1281→1282）

- `crates/lanc/tests/dap.rs::dap_shows_vec_of_str_refs`（新，端到端 `-g` + DAP）：
  - 源码：`a=string_from("hi")`、`b=string_from("yo")`、`let mut v: Vec<&str> = vec_new()`、`vec_push(v, &a)`、`vec_push(v, &b)`；`arr=[1,2,3]`、`let mut vs: Vec<&[i64]> = vec_new()`、`vec_push(vs, &arr as &[i64])`；`for x in v` 求总长；`return n*10+total+m*100`；
  - 断点第 21 行：`evaluate v` → `type="Vec<&str>"` 且含 `elems: ["hi", "yo"]`；`evaluate v[0]` → `"hi"`；
  - `evaluate vs` → `type="Vec<&[i64]>"` 且含 `elems: [1, 2, 3]`；`evaluate vs[0]` → 含 `&[i64] {` 与 `elems: [1, 2, 3]`；
  - Locals：`v` 显示 `Vec<&str>` + `elems: ["hi", "yo"]`，`vs` 显示 `Vec<&[i64]>` + `elems: [1, 2, 3]`；continue → exitCode 124；
- 既有 DAP 23 测试全过；dap 23→**24**、全仓 1281→**1282**；诊断码 99 不变。

## 4. 规范/文档

- 证据 `docs/l6/dap-vec-str-refs-2026-12-17.md`、21 §203；待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 217 轮 = 75/80；目标 5/10）。

## 5. 仍没做（不假装）

- `Vec<&String>`/`&[&String]` 元素：类型名仍 `String *`（8 字节指针）；DAP 不自动把 `-g` 指针当 `{ptr,len}` 读；未支持；
- `Vec<*const T>` 元素只显示地址；`Vec<闭包>`/`Vec<dyn Trait>` 未验证；
- 聚合 pointee 指针真实 DIE/`*pp`（当前 `void *` 明确报错）；`*p` 复合表达式；
- DAP 其它剩余（`Vec` 各层展开仅前 8 项、>32 数组后段、`evaluate` 函数/浮点/char、CFI/多帧、pause、跨平台/裸机）；
- `lanc test` 断言失败消息/参数化/shuffle/跨文件 fixture；`Vec` 下标、`vec_get` 等；聚合 `==` 语义；`&mut str` 目标；P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
