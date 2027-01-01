# GL-11e / ISS-20270101-06 DAP 侧：Globals 作用域 + evaluate 全局名（2027-01-01）

> 角色：dap-debug（Lead 指派：ISS-06 子项 2 DAP 端到端；有界切片）。
> 口径：D514 清单优先——轻量自检（编译+fmt+定向 DAP 测试+diff 自审）→ 路径限定提交；不跑全量门/性能/探针/CI 等待；不关 GL-11e/Gate/IR；不称 clean；无付费；不删测试/证据。
> 写域：仅 `crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本文件、`docs/l9.5/open-issues-2027-01-01.md`（更新 ISS-06）。**未改** `emit.rs`/前端/MIR/l-types/`lanc/main.rs`/core-2 WIP；emit-only 部分 `6d2ac69a4` 已完成，本切片未重复。
> 状态：DAP 侧 Globals 完成并端到端验证；ISS-06 **仍 OPEN**（子项 1 `Box`/`HashMap`、子项 3 `print` 行、全局 `decl_line` 仍待）；**GL-11e 未关闭**。

## 1. 依赖与目标

- 前置（已完成，不在本切片重复）：`6d2ac69a4` 使 `-g` 产物为 `mir.globals` 发 `DIGlobalVariableExpression`+`DIGlobalVariable`+类型 DIE（`DW_OP_addr`），CU `globals:` 列出；实测 `G`/`COUNT`/`P` 三个 `DW_TAG_variable`。
- 本切片：DAP 解析 CU 级 `DW_TAG_variable`（`DW_OP_addr`+类型名）→ **Globals scope/ref + `variables` + `evaluate` 全局名（本地遮蔽全局）**，用 `lanc -g` 端到端测试。

## 2. 实现（仅 `crates/lanc/src/dap.rs`）

1. **解析**：新增 `pub struct GlobalVar { name, addr, ty }` 与 `pub fn parse_globals(text)`：
   - 只收带 `DW_AT_location (DW_OP_addr 0x...)` 的 `DW_TAG_variable`（函数内 `DW_OP_fbreg`/`breg` 局部自动排除）；`DW_AT_name`/`DW_AT_type` 复用 `quoted`；`DW_OP_addr` 地址解析 `parse_dw_op_addr`（仅 `0x` 十六进制；其它位置形式返回 None）。
   - 保持 DWARF 出现顺序（= emit 的 `mir.globals` 顺序）；无地址/无名字/无类型变量跳过（不显示假值）。
   - `load_globals(exe)`：`llvm-dwarfdump --debug-info` → `parse_globals`；`Adapter::launch` 载入 `self.globals`（`-g` 无全局/无 DIE → 空）。
2. **读取/格式化**：`Debugger::format_global_entry(addr, ty, ...)`（运行时地址 = `g.addr + self.image_delta`，处理 ASLR）：
   - 标量/指针：`var_size`+`format_scalar`（含 `iN/uN/bool/f32/f64/char/指针`）；
   - 聚合（结构体/数组/String/Vec/切片等合成结构体）：`format_aggregate`，`aggregate: Some((addr,ty))` → 展开子 ref；
   - 枚举：`format_enum_at`，带载荷变体分配 `Enum::Variant` 子 ref；
   - 读取失败/未知类型返回 None（调用方跳过）。
   - `global_entries()` → `BTreeMap<name, LocalEntry>`（evaluate 用）；`global_variables()` → Globals 列表（聚合/载荷枚举分配 ≥1000 子 ref，与 Locals 同一 ref 空间）。
3. **`scopes`**：所有帧（当前帧与调用者帧）追加 `{"name":"Globals","variablesReference":3,"expensive":false}`（帧 1 现有 Locals ref=2/Registers ref=1 不变；调用者帧 Locals/Registers 不变）。
4. **`variables`**：新增 **ref=3 → Globals**；有效引用为 `1=当前帧 Registers、2=当前帧 Locals、3=Globals、100+N=调用者帧 Locals、200+N=调用者帧 Registers、≥1000=聚合子变量`；无效引用 0、4..99、300..999 仍明确 failure（错误提示补 3=Globals）；`200+N`/`100+N` 越界语义不变；未停止仍空、无全局时返回空列表。
5. **`evaluate`**：把 `global_entries()` 并入当前帧可见 locals **之后**（`BTreeMap::entry(name).or_insert(entry)`），**本地/参数优先遮蔽全局**；局部未声明/出块隐藏时全局可见；因此 `G`、`G + 1`、`COUNT`、聚合路径 `P.x` 等沿用既有求值/路径机制；调用者帧同样生效。
6. 头注释更新：Globals 行为/ref=3/遮蔽/无 decl_line/未支持类型边界；"DWARF 未发变量" 边界改为仅 `Box`/`HashMap` 等（ISS-06 子项 1）；变量引用有效集合说明。

**未新增 DAP 请求/能力位**（`scopes`/`variables`/`evaluate` 均为既有协议）。

## 3. 端到端测试与验证

新增集成测试 **`dap_globals_scope_variables_and_evaluate`**（`crates/lanc/tests/dap.rs`）：
- 源：`struct Pair { x: i64, y: i64 }`；`static mut G: i64 = 5i64`；`static COUNT: u32 = 7u32`；`static mut P: Pair = Pair(3i64, 4i64)`；`fn bump() { unsafe { *G = *G + 1i64 } }`；`main`: `bump()` → `let before = 1i64` → `let G = 100i64`（同名局部阴影）→ `let after = before + G` → `return after & 255i64`。
- 停在 `let before`（局部 G 尚不可见）：
  - `scopes` 含 `"Globals"` + `"variablesReference":3`；
  - `variables ref=3`：`G=6`（bump 后）、`COUNT=7`（type `u32`）、`P="Pair { x: 3, y: 4 }"` 且带子 ref（≥1000），展开 `x=3`/`y=4`；
  - `evaluate`：`G`=6、`G + 1`=7、`COUNT`=7、`P.x`=3。
- 停在 `let after`（同名局部 `G=100` 已可见）：
  - `variables ref=3` 仍 `G=6`（全局未被局部影响）；
  - `evaluate G`=100（**局部遮蔽全局**）、`before + G`=101、`COUNT`=7、`P.x`=3；
  - continue → `exitCode=101`（after=1+100）。
- 旧代码（无 Globals 解析/scope）会在 scopes/ref=3/evaluate 全局名处失败；emit-only `6d2ac69a4` 无 DAP 消费端时 DAP 仍看不到全局。

新增单测 **`parses_global_variables_from_debug_info`**（`dap.rs` `mod tests`）：样例 `--debug-info` 文本（3 个 `DW_OP_addr` 全局 + 函数内 `DW_OP_fbreg` 局部 y + 类型 DIE）→ 只解析 3 个全局，顺序/名字/地址/类型精确匹配；`y`/`i64` 不进入 Globals。

更新既有测试 **`dap_variables_invalid_reference_errors`**：`ref=3` 由「无效」改为有效（本测试源无 static → 空 Globals 列表，`success:true`）；无效引用循环 `[0,3,50,99]` → `[0,4,50,99]`（3 已有效）；其余 1/2/100/200+N/300/999 断言保留。

验证命令与结果（本机 Windows x64；D514 轻量自检）：
- `cargo fmt --check -p lanc` → 无 diff。
- `cargo test -p lanc --test dap dap_globals_scope` → **1 passed; 0 failed**（3.03s）。
- `cargo test -p lanc --bin lanc parses_global_variables` → **1 passed**。
- `cargo test -p lanc --test dap` → **112 passed; 0 failed; 0 ignored**（23.16s；原 111 + 新 1）。
- `cargo test -p lanc --bin lanc` → **75 passed; 0 failed**（原 74 + 新 1）。
- `python scripts/doc_budget.py` → failures=0。
- 探针（临时）：`%TEMP%\dap-probe\gl.man/gl.exe`（同一源，`llvm-dwarfdump` 见 G/COUNT/P `DW_OP_addr` 与行表 16/17/18/19）。
- diff 自审：仅 `dap.rs`、`tests/dap.rs`、本报告、open-issues（ISS-06 更新）；无 emit/前端/MIR/core-2 WIP 改动。

## 4. 诚实边界 / 不称 clean

1. **无 `decl_line`**：全局 DIE 未发声明行（`MirGlobal` 无 span、`DebugSource` 无全局行表）→ Globals 列表可显示名/值/类型/展开，但无源码位置（不能从 Globals 跳到声明行）；同名局部遮蔽时无法从 `evaluate` 访问全局（Globals 面板仍可见/可展开）；无 `::G` 之类限定语法。
2. **类型覆盖**：Globals 只能显示 DWARF 有 DIE 的全局；`Box<T>`/`HashMap<K,V>` 等当前 `debug_type_id` 不支持的静态全局仍不挂 DIE → 不在 Globals（ISS-06 子项 1 未做，非本切片写域）。读取失败/不支持类型跳过（不显示 `?`/假值）。
3. **运行时地址**：`DW_OP_addr` 链接期 VA + `image_delta`（ASLR）——仅本地 Windows x64 进程、停在目标时读取；运行中请求仍按既有规则「目标正在运行」拒绝（Globals 不例外）；无 `-g`/无全局 DIE 的可执行文件 → Globals 为空列表。
4. **多文件/作用域**：全局 DIE `scope:!0`/`file:!1`（主文件）；多文件库内全局不单独归属（emit 边界）；全局变量在停止时读取当前内存值（`-O2` 下被优化/折叠的全局由 LLVM 决定，与 emit 报告一致）。
5. **契约变化**：`variablesReference=3` 从「无效」变为 Globals（旧版无客户端依赖；无效引用 4..99/300..999 仍 failure）；测试已同步（未弱化其他断言）。
6. **ISS-06 仍 OPEN**：子项 2 现完成 **emit + DAP 端到端**；子项 1 `Box`/`HashMap` 局部 DIE、子项 3 `print` 行归因、全局 `decl_line` 仍待（跨 MIR/emit/DAP）；ISS-05（CFI/Linux/裸机/panic 载荷）不变。**GL-11e/GAP-24/Gate-L 未关，不称 clean**；无 P0；未跑全量门/性能/探针/CI。

## 5. 证据 / 关联

- 代码：`crates/lanc/src/dap.rs`（`GlobalVar`/`parse_globals`/`parse_dw_op_addr`/`load_globals`、`Adapter.globals`、`format_global_entry`/`global_entries`/`global_variables`、`scopes`/`variables`/`evaluate` 分支、头注释）；测试：`crates/lanc/tests/dap.rs`（新集成 + 更新 invalid-ref）+ `dap.rs` `mod tests`（新 `parse_globals` 单测）。
- 前置 emit：`docs/l9.5/gl-11e-global-dwarf-dies-2027-01-01.md`、commit `6d2ac69a4`。
- 关联：`docs/l9.5/gl-11e-dap-scope-fix-and-variable-inventory-2027-01-01.md`（ISS-06 来源）；`docs/l9.5/gl-11e-dap-caller-frame-registers-2027-01-01.md`；`docs/l9.5/gl-11e-dap-panic-fault-frames-2027-01-01.md`。
- open-issues：**ISS-20270101-06**（本次更新：子项 2 emit+DAP 完成；子项 1/3/decl_line 仍待）；ISS-20270101-05 不变。
- 本切片**不是** GL-11e 完成/验收/clean 声明；不关 Gate-L/GAP-24/IR-83；不新开 P0。
