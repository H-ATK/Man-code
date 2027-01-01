# GL-11e / ISS-20270101-06 emit-only 切片：全局/静态变量 DWARF DIE（2027-01-01）

> 角色：dap-debug（Lead 新指派：ISS-06 中可独立于前端/MIR 的 DWARF/emit 切口；有界小项）。
> 口径：D514 清单优先——轻量自检（编译+fmt+定向测试+diff 自审）→ 路径限定提交；不跑全量门/性能/探针/CI 等待；不关 GL-11e/Gate/IR；不称 clean；无付费；不删测试/证据。
> 写域：**仅** `crates/l-codegen-llvm/src/emit.rs`、新测试 `crates/l-codegen-llvm/tests/global_debug_info.rs`、本文件、`docs/l9.5/open-issues-2027-01-01.md`（更新 ISS-06）。**未改** core-2 WIP（`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types`、`l-frontend`、`lanc/main.rs`、`dap.rs` 等）；未覆盖他人 open-issues 修改。
> 状态：切片完成并定向验证；ISS-06 **仍 OPEN**（仅子项 2 emit 侧修复；DAP Globals 显示、子项 1/3 待）；**GL-11e 未关闭**。

## 1. 选型（ISS-06 子项 2：static/全局 DWARF DIE；emit-only）

ISS-06 三个子项盘点：
1. `Box<T>`/`HashMap<K,V>` 局部无 DWARF 变量/类型 DIE → 需要 MIR/类型侧提供内建泛型布局/类型信息 + emit 扩 `debug_type_id`，非纯 emit-only；且 DAP 端读值也需实现 → **未选，留 ISS-06**。
2. **`static`/全局变量无 DWARF DIE**：`mir.globals`（`MirGlobal { name, ty, init, mutable, .. }`）与 `TyId`/类型 DIE 机制（`debug_type_id`）在 codegen 已具备；只需 emit 给 `@G` 挂 `!dbg` + 发 `DIGlobalVariableExpression`/`DIGlobalVariable`/类型 DIE + CU `globals:` → **纯 emit-only，选为本切片**。
3. `print(...)` 行表归因 → 需 lowering/MIR debug 位置（`l-mir/src/lower.rs` 等）→ **未选，留 ISS-06**。

## 2. 实现（仅 `crates/l-codegen-llvm/src/emit.rs`；+69/-12 行）

1. **调试元数据状态提前**：把 `dbg_meta`、`var_next`（500_000 起）、`ty_ids`/`ptr_ids`/`struct_ids` 的声明从 `-g` 调试块（~L1395/L1449）提前到全局发射之前（~L1087），并新增 `global_dbg_exprs: Vec<u32>`。`dbg_locs`/`fn_vars`/`meta_defs` 仍在原位；`!0`（CU）/`!1`（DIFile）稍后定义（LLVM metadata 可前向引用）。
2. **全局发射（`for g in &mir.globals`）**：`-g`（`debug.is_some()`）时调用 `debug_type_id(...)`：
   - 成功：分配 `expr_id`=`var_next`、`var_id`=`var_next+1`；`global_dbg_exprs.push(expr_id)`；发
     `!{expr} = !DIGlobalVariableExpression(var: !{var}, expr: !DIExpression())` 与
     `!{var} = distinct !DIGlobalVariable(name: "G", linkageName: "G", scope: !0, file: !1, type: !{ty}, isLocal: false, isDefinition: true)`；
     全局行追加 `, !dbg !{expr_id}`（`@{name} = internal {kw} {lt} {init}{section}{align}, !dbg !…`）。
   - 失败（类型不可用 DWARF 表示，如当前不支持的容器）：不挂 `!dbg`、不发 DIE（旧行为）。
   - 全局语义不变：`kw`（`global`/`constant`）、`init`、`align`、`section`、`@llvm.used` 均未动；非 `-g`（`debug=None`）`dbg_attach` 为空 → **IR 字节级不变**。
3. **CU `globals:`**：调试块在构造 `!0` 时，`retainedTypes` 列表编号改为 `var_next` 并递增；若 `global_dbg_exprs` 非空，取其下一个 id 发 `!{gl} = !{!expr…}` 并在 `DICompileUnit(...)` 追加 `, globals: !{gl}`（否则字段省略，保持无全局时 CU 形状）。
4. 未改 `debug_type_id`/类型 DIE 生成逻辑、局部变量发射、行表、`-g` 以外路径；未改 MIR/前端/驱动。

**说明**：`DIGlobalVariable` 未带 `line:`——`MirGlobal` 无 span、`DebugSource` 无全局行表（驱动 `lanc/src/main.rs` 不在写域）；`scope: !0`、`file: !1`（主文件）；多文件全局归属主文件（边界）。`static mut G` 在源码经 `*G` 访问，但 DWARF 记录的是存储对象本身（类型 `i64`、`DW_OP_addr`），DAP 后续可按存储值显示。

## 3. 验收 / 验证

**端到端 DWARF（手工 + 测试）**：
- 探针源 `%TEMP%\dap-probe\gd.man`：`struct Point { x: i64, y: i64 }`；`static mut G: i64 = 5i64`；`static COUNT: u32 = 7u32`；`static mut P: Point = Point(3i64, 4i64)`；main 里 `*G = *G + 1i64`。
- `lanc -g -o gd.exe gd.man` → `llvm-dwarfdump --debug-info gd.exe`：出现 3 个 `DW_TAG_variable`：
  - `G`：`DW_AT_type (i64)`、`DW_AT_location (DW_OP_addr 0x140075000)`；
  - `COUNT`：`DW_AT_type (u32)`、`DW_AT_location (DW_OP_addr 0x140062000)`；
  - `P`：`DW_AT_type (Point)`、`DW_AT_location (DW_OP_addr 0x140075008)`；`Point` 为 `DW_TAG_structure_type`（x@0、y@64 bits、size 128）。
- `lanc -g --emit-ir gd.man`：`@G/@COUNT/@P` 带 `!dbg !500001/…`；`!500000 = !DIBasicType(i64…)`、`!500003 = !DIBasicType(u32…)`、`!500006 = !DICompositeType(Point…)`；CU：`retainedTypes: !500013, globals: !500014`（`!500014 = !{!500001, !500004, !500010}`）。
- `lanc -g -O2` 探针：`G`/`COUNT`/`P` 仍出现 `DW_TAG_variable`（`G` 带 `DW_OP_addr`；COUNT/P 位置由优化决定）。
- IR 合法性：`llvm-as` 通过；`llc -filetype=obj` → `llvm-dwarfdump --debug-info` 目标文件同样含 `G/COUNT/P/Point` 与 3 处 `DW_OP_addr`（值为 0 + 重定位；链接后由地址重定位/加载偏置还原）。

**新回归测试** `crates/l-codegen-llvm/tests/global_debug_info.rs`（3 tests）：
1. `global_static_variables_emit_dwarf_dies`：IR 全局语义/comptime 行断言 + expr→var→type DIE 字段 + CU `globals:`（3 个 expr）+ `Point` 结构体 DIE + 局部 `DILocalVariable y` 仍在 + `llvm-as` 校验 + `llc`/`llvm-dwarfdump` 端到端（工具缺失则 eprintln 跳过，不假装验证）。
2. `non_debug_ir_has_no_global_debug_metadata`：非 `-g` 的 `@G`/`@COUNT` 行无 `!dbg`、无 `DIGlobalVariable`/`globals:`、`llvm-as` 通过。
3. `debug_ir_without_globals_keeps_cu_shape`：无全局时 CU 无 `globals:`、无 `DIGlobalVariable`，局部 DIE 正常、`llvm-as` 通过。

验证命令与结果（本机 Windows x64；D514 轻量自检）：
- `cargo fmt --check -p l-codegen-llvm` → 无 diff。
- `cargo test -p l-codegen-llvm --test global_debug_info` → **3 passed; 0 failed**。
- `cargo test -p l-codegen-llvm` → **43 passed; 0 failed**（原 40 + 新 3；各 suite：3/16/3/4/1/16）。
- `cargo test -p lanc --test dap`（相关回归；DAP 依赖 `-g` 产物）→ **111 passed; 0 failed**（20.78s）。
- `cargo build -p lanc` → ok；`cargo check -p l-codegen-llvm` → ok（无 warning）。
- diff 自审：仅 `emit.rs`（+69/-12）+ 新测试 + 本报告 + open-issues（ISS-06 更新）；无 core-2 WIP/前端/MIR/驱动/DAP 改动。
- doc_budget：见提交前本地结果（failures=0）。

## 4. 诚实边界 / 不称 clean

1. **DAP 端到端 Globals 仍未做**：本次只让 `-g` 产物有 DWARF `DW_TAG_variable`；`crates/lanc/src/dap.rs` 目前 `parse_variables` 只解析函数内变量、无 Globals scope/`variables` ref/`evaluate` 全局名 → DAP 界面暂时仍看不到全局变量。**建议后续 DAP-only 切片**：解析 CU 级 `DW_TAG_variable`（`DW_OP_addr` + 类型 DIE）→ 加 Globals scope（新 ref）+ `evaluate` 全局名（本地/参数优先遮蔽），并用 `lanc -g` 端到端测试（`static mut G` 值读取/可变后更新）。本次未改 DAP。
2. **全局变量无 `DW_AT_decl_line`**：`MirGlobal` 无 span、`DebugSource` 无全局行表；不发 `line`。DAP Globals 可显示名称/值/类型，暂不能从 Globals 跳转到声明行（若需要，需 MIR/main.rs 补全局 span，跨写域）。
3. **类型覆盖= `debug_type_id` 现有能力**：标量/指针/结构体/枚举/数组/String/Vec/切片/闭包/函数指针等可发；`Box<T>`/`HashMap<K,V>` 仍不在 `debug_type_id`（ISS-06 子项 1 未做）→ 这些类型的静态全局不挂 DIE（旧行为）。`static` 的可变/只读语义、`#[link_section]` 等 IR 语义不变。
4. **文件/作用域**：全局 DIE `file: !1`（主文件）、`scope: !0`；多文件/库内全局未单独归属（当前全局都在主文件；边界）。`linkageName` 用符号名（内部全局 `@{name}`）。
5. **`-g -O2`**：未用/可常量折叠的全局可能被优化（DIE 可能仍在但位置/值语义由 LLVM 决定）；本项承诺 `-g`（默认）下 DWARF DIE，非优化器保证。
6. **ISS-06 仍 OPEN**：子项 2 只完成 emit 侧；`Box/HashMap`（子项 1）、`print` 行（子项 3）、DAP Globals 显示未做；`ISS-05`（CFI/Linux/裸机/panic 载荷）不变。**GL-11e/GAP-24/Gate-L 未关，不称 clean**；无 P0 变更；未跑全量门/性能/探针/CI。

## 5. 证据 / 关联

- 代码：`crates/l-codegen-llvm/src/emit.rs`（全局 `!dbg`/DIGlobalVariableExpression/DIGlobalVariable/类型 DIE、CU `globals:`；`dbg_meta` 提前；`retainedTypes` 列表 id 递增）；测试：`crates/l-codegen-llvm/tests/global_debug_info.rs`。
- open-issues：**ISS-20270101-06**（本次更新状态/子项 2 修复 + 未做项）；ISS-20270101-05 不变。
- 关联报告：`docs/l9.5/gl-11e-dap-scope-fix-and-variable-inventory-2027-01-01.md`（切片 3 盘点/ISS-06 来源）；`docs/l9.5/gl-11e-dap-caller-frame-registers-2027-01-01.md`（切片 2）；`docs/l9.5/gl-11e-dap-panic-fault-frames-2027-01-01.md`（切片 1）。
- 探针（临时，不入库）：`%TEMP%\dap-probe\gd.{man,ll,exe,obj}`、`gd2.exe`。
- 本切片**不是** GL-11e 完成/验收/clean 声明；不关 Gate-L/GAP-24/IR-83；不新开 P0。
