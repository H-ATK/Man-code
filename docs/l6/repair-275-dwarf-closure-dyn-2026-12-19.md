# 待修专项第 275 轮：`-g` 调试类型补齐——闭包 / `&dyn Trait` / `&dyn Fn` / 指向胖引用（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 275 轮 = 项目 **133/160**（续期窗口 3/30）。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 DAP 条“**仍未表示**：闭包值（`Closure` 16B `{code, env}`）/`&dyn Trait`·`&dyn Fn`（胖指针 16B）/`*const &[T]` 仍无 DWARF 类型（`void *`/`T`：`g`/`h`/`d` 仍地址）”。
> **范围**：仅 `-g` 调试类型发射（`crates/l-codegen-llvm/src/emit.rs` 的 `debug_*` 函数）+ DAP 读取侧无需改动（复用聚合/子 ref 机制）+ 测试；**不改语义/IR 代码生成/布局/ABI**；不碰主线 R9 WIP（`l-hir/resolve.rs`、`layout_builtins.rs`、docs 等）。

## 1. 问题（第 274 轮后仍剩）

- 闭包值（`TyData::Closure` = `{code: ptr, env: Env}` 16B）无 DWARF 类型 → 闭包局部 `g` 不出现在 Locals；`&dyn` 转换前只能看到地址；
- `&dyn Trait`（`TraitObject` 16B `{data, vtable}`）/`&dyn Fn`（`DynFnObject` 16B）无 DWARF 类型 → `d`/`h` 显示 `0x…`/`void *`（只读 8 字节，丢 vtable）；`Vec<&dyn Fn>` 元素为 `T`/不可表示；
- 指向胖引用（`*const &[T]`/`*const &str`）→ `void *`，`*p` 不能得回 `&[T]`/`&str`。

## 2. 修复（`crates/l-codegen-llvm/src/emit.rs`，仅 `debug_*`）

1. **`debug_fn_sig`**（由 `debug_fn_type_name` 拆出）：`(p1, p2) -> ret`（`()` 返回省略箭头）；
2. **`debug_dyn_type_name`**：
   - `TraitObject` → `dyn Trait`；`&TraitObject` → `&dyn Trait`（**TypeTable 里只有不透明 `trait_id`，无 trait 名 → 用通用名，不伪造具体 trait 名**）；
   - `DynFnObject` → `dyn Fn(i64) -> i64`；`&DynFnObject` → `&dyn Fn(i64) -> i64`（有参数/返回签名）；
3. **`debug_closure_type_name`**：`closure fn(i64) -> i64`（返回 `()` 省略箭头）；
4. **`debug_type_name`**：先查 `debug_dyn_type_name`（`&dyn` 不再走 `dyn Trait *` 指针分支）；新增 `Closure`、`Tuple`（`(i64)`/`(i64, bool)`，闭包 env）命名；
5. **`debug_synthetic_id`**：`dyn`/`&dyn` → 16 字节合成结构体 `{ data: void *, vtable: void * }`（`debug_synthetic_aggregate`，names `&dyn Trait`/`&dyn Fn(...)`/`dyn Trait`/`dyn Fn(...)`）；
6. **`debug_type_id`**：
   - `Closure` → 合成结构体 `closure fn(...) -> ...`：size 取 `layout_of`；`code`（`void *`，偏移 0）；`env` 有捕获时按 layout 的 env 偏移追加 `env: (T1, ...)`（`debug_aggregate_with_offsets`）；
   - `Tuple` → 合成结构体 `(T1, T2)`：字段 `0`,`1`… 按元组布局对齐偏移；
7. **`debug_pointer_type`**：`TyData::Closure` 归入聚合 pointee（`&closure` → `closure fn(...) *`）；指向胖引用（`Ref{Slice|Str|TraitObject|DynFnObject}`）→ `&[T] *`/`&str *`/`&dyn Fn(...) *`（baseType 指向 16 字节合成 DIE）。
8. DAP 侧无需新增分支：`parse_struct_types` 天然解析 `closure fn(...)`/`&dyn Trait`/`&dyn Fn(...)`/`(i64)`/`&[i64]` 等合成结构体；`format_aggregate`/子 ref/`evaluate` 路径复用既有能力（`&dyn` 非指针 → `*d` 明确报「不是指针」）。

## 3. 实测（EC）

- `g` → Locals 可见：`closure fn(i64) -> i64 { code: 0x00007ff6…, env: (i64) { 0: 7 } }`；`g.code` 地址；`g.env`=`(i64) { 0: 7 }`；`g.env.0`=7；子项 `code` + `env`（env 带子 ref → 展开 `0`=7）；
- `d: &dyn Op` → `&dyn Trait { data: 0x…, vtable: 0x… }`；`d.data`/`d.vtable` 地址；子项 data/vtable；
- `h: &dyn Fn(i64) -> i64` → `&dyn Fn(i64) -> i64 { data: 0x…, vtable: 0x… }`；子项 data/vtable；
- `vh: Vec<&dyn Fn(i64) -> i64>` → 摘要含 `elems: [&dyn Fn(i64) -> i64 { data: 0x…, vtable: 0x… }]`；`vh[0]` 聚合；子项 `[0]` 带子 ref → data/vtable；
- `ps: *const &[i64]` → `&[i64] *` 地址；`*ps` → `&[i64] { ptr: 0x…, len: 3, elems: [1, 2, 3] }`；`(*ps)[1]`=2；`ps.len`=3（字段路径自动解一层 + `.len`）；
- `pstr: *const &str` → `&str *` 地址；`*pstr`=`"hi"`；`(*pstr).len`=2；`pstr.len`=2；
- `*d`（`&dyn Trait`）与 `*g`（`closure fn(...)`）：明确报「不是指针」——不伪造解引用；
- 运行期不变：`g(2)`/`h(4)`/`d.run(1)`/`(*ps)[1]`/`t.len`/`(*pstr).len` 照常执行（exit 37）。

## 4. 回归（dap 44→**45**；bin 单测 61 不变；全仓 1390→**1391** 预期）

- 新端到端 `crates/lanc/tests/dap.rs::dap_closure_dyn_and_fat_refs`：
  - 程序：`arr`/`s: &[i64]`/`ps`/`t: &str`/`pstr`、闭包 `g`（捕获 `n=7`）、`h: &dyn Fn`、`o`/`d: &dyn Op`、`vh: Vec<&dyn Fn>`；运行期 `9+11+4+2+2+2+7=37`；
  - 21 组求值（`g`/`g.code`/`g.env`/`g.env.0`/`d`/`d.data`/`d.vtable`/`h`/`h.data`/`h.vtable`/`vh`/`vh[0]`/`vh[0].data`/`ps`/`*ps`/`(*ps)[1]`/`ps.len`/`pstr`/`*pstr`/`(*pstr).len`/`pstr.len`）+ `*d`/`*g` 报错；
  - Locals 6 项类型名 + 子 ref 展开：`g`→`code`/`env`→`0`=7；`d`/`h`→data/vtable；`vh`→`[0]`→data/vtable；
- 既有 DAP 44 测试全过 → **45**；bin 单测 61；`cargo test -p l-codegen-llvm` 既有测试全过；`fmt --check` 0；`cargo clippy -p lanc -p l-codegen-llvm --all-targets -- -D warnings` 0。

## 5. 仍未表示 / 边界（如实）

- **`&dyn Trait` 无具体 trait 名**：TypeTable 的 `TraitObject` 只有不透明 `trait_id`，无 trait 名 → 显示通用 `&dyn Trait`（不伪造 `Op` 等具体名）；`&dyn Fn(...)` 有完整签名；
- **`&closure` / `&&dyn Fn` 等“引用闭包/引用胖指针”局部**：类型发射路径已支持（`closure fn(...) *`/`&dyn Fn(...) *`），但实测 `let rg = &g; let _ = &rg` 后 `rg` 仍不出现在 DWARF 变量/ Locals（编译器未把该局部写入调试变量；与类型名无关，待查再用）；本轮未纳入测试；`*ps`/`*pstr` 已验证；
- `*const &dyn` 等同族指针未单独测试（同一代码路径）；
- 已知调试信息限制（第 273 轮）：同值字面量行表回跳（LLVM 常量物化，GAP-24）仍待主线/后续；
- DAP 其余剩余见 §6（CFI/多帧、pause、跨平台、词法块、函数调用观察、`*p.f()` 等）。

## 6. 验证 / 提交 / 协作纪律

- 改动文件：`crates/l-codegen-llvm/src/emit.rs`（仅 debug 类型函数）、`crates/lanc/tests/dap.rs`（新 E2E）、本证据、待修清单+镜像；`dap.rs` 本轮未改；**未碰**主线 R9 WIP（`l-hir/resolve.rs`、`layout_builtins.rs`、docs 等）；
- 未并发跑全量 `scripts\check.cmd`（协作规则；主线/Lead 收口；CI 全量覆盖）；
- 提交/CI：见收口报告（`0cdb580` 之后新提交）；

## 7. 仍待修（下一轮起，待修清单 §3.2）

- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`*p.f()`/函数调用（观察用不执行）；`&dyn Trait` 具体 trait 名（需 HIR 提供）；`&closure`/`&&dyn` 局部未入 DWARF；`next` 尾调用/`jmp` 链；已知调试信息限制（行表回跳）；payload 不可表示（罕见）；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
