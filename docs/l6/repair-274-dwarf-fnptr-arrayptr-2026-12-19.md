# 待修专项第 274 轮：`-g` 调试类型补齐——fn 指针 + 指向数组的引用/指针（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 274 轮 = 项目 **132/160**（续期窗口 2/30）。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 “`lanc dap` 当前剩余边界 → fn 指针/闭包元素（`-g` DWARF 对 fn 指针类型发 `T`）”；以及第 274 轮新发现“指向数组的引用/指针在 `-g` 里发 `void *`”。
> **范围声明**：本轮只改 **`-g` 调试信息类型发射**（`crates/l-codegen-llvm/src/emit.rs` 的 `debug_*` 函数）+ DAP 读取侧（`crates/lanc/src/dap.rs`）+ 测试；**不改 Man 语义/IR 代码生成/布局/ABI**（`cargo test -p l-codegen-llvm` 全部既有测试通过；IR 不含调试类型时不变）。不碰主线 R8 WIP 文件（`l-frontend`/`l-hir`/`l-mir`/`audit`/`layout_builtins` 等）。

## 1. 问题（第 272/274 轮实测）

1. **fn 指针**：`-g` 对 `fn(i64) -> i64` 类型无 DIE（`debug_type_id` 返回 `None`，`Vec` 元素名回退 `T`）→
   - `f: fn(i64) -> i64` 局部不出现在 Locals；`Vec<fn(i64) -> i64>` 显示 `Vec<T>`、无 `elems`、`vf[0]` 报「元素类型 `T` 暂不支持下标求值」；
   - 枚举 payload 为 fn 指针（`Weird::Fn(f)`）只显示变体名 `Weird::Fn`、`w2.0` 报「不是聚合/序列」。
2. **指向数组的引用/指针**（第 274 轮发现）：`-g` 对 `&[i64; 3]` / `*const [i64; 3]` 发 `void *`（`debug_pointer_type` 未处理 `TyData::Array`）→
   - `r`/`pr` 显示 `0x…`/`void *`；`*r`/`*pr` 报「`void *` 没有具体被指类型，不能解引用」；`(*r)[2]` 不可用（值解引用 `let q = *pr` 后 `q` 正常）。

## 2. 修复

### 2.1 `crates/l-codegen-llvm/src/emit.rs`（仅 `-g` 调试类型；不动普通代码生成）
- `debug_pointer_type`：新增 pointee 分支
  - `TyData::Array { .. }` → `Type(inner)`：指针 DIE baseType 指向数组合成 DIE，类型名 `[T; N] *`；
  - `TyData::Fn { .. }` → `Type(inner)`：指向函数指针的引用/指针（`&fn(...)`）→ `fn(...) *`；
- `debug_type_name`：新增 `TyData::Fn` 分支 + `debug_fn_type_name`：
  - 命名 `fn(p1, p2) -> ret`（返回 `()` 时省略 `-> ()`；任一参数/返回不可命名 → `None`）；`Vec<fn(i64) -> i64>` 等合成名随之正确；
- `debug_type_id`：新增 `TyData::Fn` 分支——发同名**合成结构体**（`fn(i64) -> i64`，8 字节，单成员 `code: void *`）并登记；`Vec`/数组/枚举 payload 递归到它时即可表示；
- 未改：`TraitObject`/`DynFnObject`/`Closure`/`Slice` 指向等仍回退 `void *`/`T`（见 §5）。

### 2.2 `crates/lanc/src/dap.rs`
- 新 `is_fn_ptr_type(ty)`（`fn(...)`/`fn (...)`）——fn 指针按 **8 字节地址**：`var_size`、`format_scalar`（`0x…`）；
- `parse_struct_types`：`flush_struct` 跳过 `fn(...)` 合成结构体（不登记为聚合 → 不做子 ref/聚合展开；Locals/字段/`Vec` 元素/`evaluate` 一致按地址）；
- `eval_path` 下标分支：指向数组/`Vec`/切片的指针/引用（`&[T; N]`/`*const [T; N]`/`*const Vec<T>`）在 `[i]` 前**自动解一层**（与字段路径 `p.x` 自动解引用一致）→ `r[2]`/`pr[1]`/`(*r)[2]` 均可用；`*r`/`*pr` 仍走既有解引用路径；
- `*f`（fn 指针）保持明确报错「`f` 不是指针（类型 `fn(i64) -> i64`），不能解引用」——不伪造内存。
- 无新增诊断码/关键字/EBNF。

## 3. 结果（EC 实测）

- `f: fn(i64)->i64` → Locals 可见：`0x00007ff6…` / 类型 `fn(i64) -> i64`（无子 ref）；`*f` 明确报错；
- `pf: &fn(i64)->i64` → `fn(i64) -> i64 *` 地址；`*pf` → `fn(i64) -> i64` 地址；
- `vf: Vec<fn(i64)->i64>` → `Vec<fn(i64) -> i64> { ptr, len: 1, cap, elems: [0x…] }`；`vf[0]` 地址；子项 `[0]` 地址（无子 ref）；
- `w = Weird::Fn(f)` → `Weird::Fn(0x…)`；`w.0` 地址；子 ref `0` = 地址；原「只显示变体名」行为按新能力更新（fn payload 已可表示）；
- `r: &[i64; 3]` / `pr: *const [i64; 3]` → 类型 `[i64; 3] *`、地址；`*r`/`*pr` → `[i64; 3] { 0: 1, 1: 2, 2: 3 }`；`r[2]`/`(*r)[2]`=3、`pr[1]`=2、`q[1]`=2；`r.len`/`pr.len`/`arr.len`=3；
- 数组元素回归：`[Color; 3]`（unit 枚举）、`[Msg; 2]`（payload 枚举）、`[Option<i64>; 2]`、`[&str; 2]`、`[String; 2]` 摘要/下标/payload 路径/子 ref 全部通过（`ms[0].0`=9、`ops[0].0`=5、`cs[1]`=`Color::Green`、`cs[1].0` 明确报错、`ss[0].len`=2）。
- 运行期不变：`r[2]`/`q[1]`/`f2(1)` 等照常执行（exit 8 / 42）。

## 4. 回归（dap 42→**44**；bin 单测 60→**61**；全仓 1384→**1387** 预期）

- 单测 `dap::tests::fn_pointer_type_helpers`：`is_fn_ptr_type` 正反例；`var_size`/`format_scalar`（fn 指针 8 字节/地址）；`pointee_type_of("fn(...)")=None`、`pointee_type_of("fn(...) *")`、`pointee_type_of("[i64; 3] *")`；`parse_struct_types` 跳过 fn 合成体但保留 `Point`；
- 更新 `dap_edge_element_types_verified`（第 272 轮）：`Vec<fn(i64)->i64>` 地址元素/`vf[0]` 地址/`w2`=`Weird::Fn(0x…)`/`w2.0` 地址/子 ref（`w2` 有 payload 子 ref；`vf` 有 `[0]`）；
- 新端到端 `dap_fn_pointers_and_array_refs`：fn 指针（`f`/`pf`/`*pf`/`vf`/`w`/`*f` 报错）+ `r`/`pr`/`*r`/`*pr`/`r[2]`/`(*r)[2]`/`pr[1]`/`r.len`/`pr.len`/`arr.len` + Locals 类型名 + 子 ref + 运行期 exit 8；
- 新端到端 `dap_arrays_of_enums_and_containers`：`[Color; 3]`/`[Msg; 2]`/`[Option<i64>; 2]`/`[&str; 2]`/`[String; 2]` 摘要/下标/payload 路径/子 ref + `cs[1].0` 报错 + 运行期 exit 42；
- `cargo test -p lanc --test dap` 44/44；`--bin lanc` 61/61；`cargo test -p l-codegen-llvm` 全部既有测试通过（3+4+16+16 等）；`fmt --check` 0；`cargo clippy -p lanc -p l-codegen-llvm --all-targets -- -D warnings` 0。

## 5. 仍未表示（如实，留后续）

- **闭包值**（`TyData::Closure`，`{code, env}` 16 字节）：仍无 DWARF 类型（`g` 局部不出现在 Locals；`Vec<closure>` 仍 `T`）；
- **`&dyn Trait` / `&dyn Fn`**（`TraitObject`/`DynFnObject` 胖指针 16 字节）：`&dyn` 局部仍 `void *` 地址（`h`/`d`）；
- 指向胖引用（`*const &[T]`/`*const &str`）等少见组合仍 `void *`；
- 已知调试信息限制（第 273 轮）：同值字面量行表回跳（LLVM 常量物化调试位置，GAP-24）仍待主线/后续；
- 上述均在待修清单 DAP 条注明；不伪造显示（不可表示时保持地址/变体名/明确报错）。

## 6. 验证 / 提交 / 协作纪律

- 改动文件：`crates/l-codegen-llvm/src/emit.rs`（仅 debug 类型函数）、`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本证据、待修清单+镜像；**未碰**主线 R8 WIP（`l-frontend`/`l-hir`/`l-mir`/`audit`/`layout_builtins`/`docs` 等）；
- 未并发跑全量 `scripts\check.cmd`（协作规则；主线/Lead 收口；CI 全量覆盖）；
- 提交/CI：见收口报告（`6b914b1` 之后新提交）。

## 7. 仍待修（下一轮起，待修清单 §3.2）

- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`*p.f()`/函数调用（观察用不执行）；闭包/`&dyn` 调试类型；payload 不可表示（闭包等）；已知调试信息限制（行表回跳）；不越过尾调用/`jmp` 链；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
