# `lanc dap` 标量局部变量/参数（2026-12-15，第 162 轮）

> 对应待修清单 §3.2：**"`lanc dap` 的已知边界（别当完整调试器）"** 里的
> **局部变量/参数（没有 DWARF 变量位置）**。本轮落地**标量**局部变量/参数；
> 聚合/指针/字符串、`evaluate`、词法块隐藏、`pause`、多帧/CFI、跨平台仍**没做**（不假装）。

## 1. 实现

### 编译器（`-g` 才发）

- `crates/l-codegen-llvm/src/emit.rs`：
  - 每个**参数**与**用户 `let` 局部**（MIR `Local.name`；过滤 `tmp`/`binding`/`cap`/`_ret`/`<for*>`/下划线开头）
    且类型是**标量**（`iN`/`uN`/`bool`/`f32`/`f64`/`char`）的，发 `DILocalVariable` + `DIBasicType`；
  - 在入口 alloca `%aN` 之后发 `llvm.dbg.declare(metadata ptr %aN, metadata !var, metadata !DIExpression())`；
  - 局部变量声明行 = 第一条写它的 `Assign` 的语句行（没有写入就不发，避免显示未初始化栈垃圾）；参数 = 函数入口行；
  - **聚合/指针/字符串不发**（`String`/`Vec`/struct 等不会出现在 Locals 里）。
- 变量位置由 LLVM 生成：`-O0` 下是 `DW_AT_location (DW_OP_fbreg ±N)`，frame base 是 `RSP`
  （实测 `l.add`：`sub rsp,0x88`，`a` 在 `0x80(%rsp)` ↔ `DW_OP_fbreg +128`）。

### DAP（`crates/lanc/src/dap.rs`）

- 解析 `llvm-dwarfdump --debug-info`：`VarScope { name, decl_line, frame_base (RSP/RBP), vars }`、
  `VarInfo { name, loc: Fbreg(±N) | Reg(..) | Unsupported, ty, decl_line }`；
- `launch` 时加载变量表；`scopes` 返回 **Locals（variablesReference=2）** + Registers（1）；
- `variables` 按 `variablesReference` 分派：2 → `locals_variables`，其它 → 寄存器；
- 可见性（近似）：参数（`decl_line <= 函数 decl_line`）从函数入口可见；局部变量**声明行之后**可见
  （停在声明行本身时不显示）；同名取声明行最大者（内层遮蔽外层）；
- 读值：`RSP/RBP + fbreg` 经 `ReadProcessMemory` 读 1/2/4/8 字节，按 `iN/uN/bool/f32/f64/char` 格式化；
- 只在 `DW_OP_fbreg` + frame base ∈ {RSP,RBP} 时显示；其它位置形式跳过（不显示假值）。

### 顺手修的旧 bug

`parse_functions` 用 `t.starts_with("DW_TAG_")` 判断"非子程序 DIE"，但 dwarfdump 行带地址前缀
（`0x...:   DW_TAG_variable`），永远不会匹配 → 变量/`base_type` 出现后，函数范围的名字被后出现的
`DW_AT_name` 覆盖（实测 `stackTrace` 显示 `d` / `i64` 而不是 `l.add` / `main`）。改 `contains("DW_TAG_")`；
回归 `function_ranges_survive_interleaved_variables_and_base_types`。此前没有变量 DIE 时不会触发。

## 2. 证据（常驻 `check.cmd`）

- `dap.rs` 单元（5 条，其中新增 3）：
  - `function_ranges_survive_interleaved_variables_and_base_types`
  - `parses_variables_and_frame_base`（名字/类型/声明行/`fbreg`/`DW_OP_reg` 跳过/无类型聚合跳过/RBP frame base）
  - `formats_scalar_local_values`（i8/i64/u32/bool/f32/f64/char；String/ptr 返回 None）
- `checks.rs`：
  - `debug_info_emits_scalar_locals_and_skips_aggregates`：`-g` 产物 `.debug_info` 有 `a/b/c/d/x` 变量 + `DW_OP_fbreg` + `i64` 类型；
    `String` 局部 `ss` **不**出现；非 `-g` IR 无 `DILocalVariable`/`dbg.declare`，`-g` IR 两者都有；
  - `dap_shows_scalar_locals_and_params_at_breakpoint`（Windows 端到端，约 5s）：
    源码 `fn add(a: i64, b: i64) i64 { let c = a + b; let d = c * 2i64; return d }`，
    第 7 行断点（`let d = c * 2`）→ `stackTrace = l.add:7`、`scopes` 有 `Locals(ref=2)`、
    `variables(ref=2)` = **a=3, b=4, c=7** 且**没有 d**；`next` 到第 8 行 → 出现 **d=14**。
- 手动 Python DAP 客户端（同场景）结果一致；转录不入库。

## 3. 明确没做（仍是待修清单项）

- 聚合/指针/字符串/枚举/切片变量（`String`/`Vec`/struct 等）——v1 只显示标量；
- `evaluate`（表达式求值）——仍返回"未实现"；
- 词法块结束隐藏（无词法块 DWARF；出块后变量仍显示，直到同名/函数结束）；
- `pause`（同步调试循环不读新请求）、多帧/CFI 回溯、`next` 间接调用识别；
- 跨平台 DAP（Linux ptrace / 裸机 QEMU）——仍仅 Windows x64；
- 优化构建（`-O1+`）下变量可能在寄存器（`DW_OP_reg`/`breg`）——本轮不显示；DAP 自身仍按 `-g`（默认 `-O0`）编译；
- `stopOnEntry` 停在函数第一条指令（prologue 前）时 `RSP` 可能尚未调整 → 该停机点的局部值可能不可靠（普通行断点在函数体内正常）。
