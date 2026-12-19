# 待修专项第 278 轮：`&dyn Trait` 显示具体 trait 名（`&dyn Op`/`&dyn Named`）（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 278 轮 = 项目 **136/160**（续期窗口 6/30）。
> 待修来源：§3.2 DAP 条“`&dyn Trait` 只有通用 trait 名（TypeTable 的 `TraitObject` 仅不透明 `trait_id`，无 trait 名）”。
> **范围**：仅 `-g` 调试类型命名（`crates/l-codegen-llvm/src/emit.rs` 的 `debug_dyn_type_name`；不改语义/IR 生成/布局/ABI）+ 测试；DAP 侧无需改动（`&dyn Op` 聚合结构体名天然被 `parse_struct_types` 解析）。不碰主线 R11 WIP/收口文件。

## 1. 问题（第 277 轮仍剩）

- `debug_dyn_type_name` 对 `TraitObject` 一律发通用 `dyn Trait`/`&dyn Trait` → DAP 里 `d: &dyn Op` 与 `nm: &dyn Named` 不可区分，看不出具体 trait 名；
- 而 **`TypeTable` 其实已登记 trait 名**：`trait_object(trait_id, name)` 调 `set_trait_name(trait_id, name)`，getter `trait_name(trait_id)`（`l-types/src/lib.rs` 584–590）——只是 `emit.rs` 没用。

## 2. 修复（`crates/l-codegen-llvm/src/emit.rs`，仅 `debug_dyn_type_name`）

- `TyData::TraitObject { trait_id }` → `types.trait_name(trait_id)` → `dyn {name}`（如 `dyn Op`）；未登记时回退 `dyn Trait`（不伪造）；
- `TyData::Ref { inner: TraitObject { trait_id } }` → `&dyn {name}`（如 `&dyn Op`）；
- `DynFnObject` 不变：`&dyn Fn(i64) -> i64`；`TraitObject` 的合成结构体/`debug_synthetic_id`/`debug_pointer_type`（`*const &dyn Op` → `&dyn Op *`）复用同一命名函数，自动跟随；
- 无新诊断码/关键字/EBNF；DAP `dap.rs` 本轮未改（仅测试补充单测）。

## 3. 实测（`-g` + DAP）

程序：`trait Op { fn run(&self, x: i64) i64 }`、`trait Named { fn name(&self) i64 }`，`impl` 两者给 `Add`；`fn work(d: &dyn Op, o: Option<&dyn Op>, hh: Holder, nm: &dyn Named)`；`Holder { cb: &dyn Fn(i64) -> i64 }`；bp 在 `let b = match o` 行。

- DWARF：`d`=`&dyn Op`、`nm`=`&dyn Named`、`o`=`Option<&dyn Op>`、`hh`=`Holder`；
- DAP：
  - `d` → `&dyn Op { data: 0x…, vtable: 0x… }`（type `&dyn Op`）；`d.data`/`d.vtable`；
  - `nm` → `&dyn Named { data: 0x…, vtable: 0x… }`（type `&dyn Named`，vtable 与 `Op` 不同，`0x…3008` vs `0x…3000`）；`nm.data`/`nm.vtable`；子 ref → data/vtable；
  - `o` → `Option<&dyn Op>::Some(&dyn Op { data: 0x…, vtable: 0x… })`；`o.0` → `&dyn Op { data: 0x…, vtable: 0x… }`；`o.0.data`；子 ref `0` → `&dyn Op` → data/vtable；
  - `hh` → `Holder { cb: &dyn Fn(i64) -> i64 { data: 0x…, vtable: 0x… } }`；`hh.cb`/`hh.cb.data`/`hh.cb.vtable`（不变）；
  - 运行期 exit 49（`a=4`、`b=5`、`c=10`、`z=nm.name()=30`）。

## 4. 回归（dap 49 不变；bin 单测 61→**62**；全仓 1404→**1405** 预期）

- `dap.rs` 新单测 `dyn_trait_aggregate_names`：`&dyn Op`/`&dyn Named` 合成结构体被 `parse_struct_types` 解析为 16 字节聚合（data `0`/vtable `8` 偏移）；`&dyn Op` 不是指针（`is_pointer_type=false`、`var_size=None`、`format_scalar=None`）；`pointee_type_of("&dyn Op *")`=`&dyn Op`；
- 更新 `dap_closure_dyn_and_fat_refs`（第 275 轮）：`d` 由 `&dyn Trait` → `&dyn Op`（程序里 trait 名为 `Op`）；
- 重写 `dap_dyn_trait_param_and_closure_field`（第 277 轮）：加 `trait Named` + `nm: &dyn Named`（30）；断言 `d`/`nm` 类型区分、`o`=`Option<&dyn Op>::Some(&dyn Op { … })`、`o.0`、`nm` 子 ref、`hh.cb`；运行期 exit 49；
- `cargo test -p lanc --test dap` **49/49**；`--bin lanc` **62/62**；`cargo test -p l-codegen-llvm` 既有测试全过；`fmt --check` 0；`cargo clippy -p lanc -p l-codegen-llvm --all-targets -- -D warnings` 0（主线 R11 提交后 l-mir WIP lint 已消）。
- 未并发跑全量 `scripts\check.cmd`（协作规则；CI 全量覆盖）。

## 5. 仍未表示 / 边界

- `&dyn Trait` **结构体字段/枚举 payload**（含 `Option<&dyn Op>` payload）仍被编译器 trait 查找挡住（`E-TYPE-UNKNOWN`，第 277 轮发现，已写待修“交主线”）；**DAP 侧命名已就绪**：编译器修好后字段/payload 会自动显示 `&dyn Op`（与形参/局部一致）；
- `&dyn Trait` 未登记 trait 名时回退通用 `dyn Trait`/`&dyn Trait`（不伪造）；
- 其余 DAP 边界见 §6。

## 6. 验证 / 提交 / 协作纪律

- 改动文件：`crates/l-codegen-llvm/src/emit.rs`（仅 `debug_dyn_type_name`）、`crates/lanc/src/dap.rs`（新单测）、`crates/lanc/tests/dap.rs`（更新 2 个既有测试）、本证据、待修清单+镜像；**未碰**主线 R11 文件（`l-frontend`/`l-hir`/`l-mir`/`const_fn`/docs 等）；
- 主线 R11 已提交 `368bd21`（const fn 最小可用 + fuel；官方门 1404/675.4s，含修复 AI 277 dap+2；门树=最终树）——在我的 `23d1f0f` 之上；本轮 278 提交在其之上；主线 R11 收口 WIP 进行中（HANDOFF/docs/l9.5/21/交接清单），不碰；
- 提交/CI：见收口报告（`368bd21` 之后新提交）；**Gate-L 未过、无发布**。

## 7. 仍待修（下一轮起，待修清单 §3.2）

- 主线（交主线）：`&dyn Trait` 字段/payload 解析；`Vec<&dyn Trait>` 元素 `.方法()` 误报 `E-DOUBLE-DROP`；
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；payload 不可表示（仅不可命名的闭包值 + 上述编译器缺口）；已知调试信息限制（第 273 轮行表回跳，LLVM 常量物化）；`jmp` 链/优化尾调不识别；
- 明确不做（观察用求值边界）：`*p.f()`/函数调用求值；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25。
