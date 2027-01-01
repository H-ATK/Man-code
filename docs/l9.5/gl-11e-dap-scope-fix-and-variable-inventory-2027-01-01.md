# GL-11e DAP 并行切片 3：完整变量盘点 + 词法块位置隐藏修复（2027-01-01）

> 角色：dap-debug（D515 并行车道；Lead 指派 GL-11e DAP-only 切片 3：完整变量剩余）。
> 口径：D514 清单优先——轻量自检（编译+fmt+定向 dap 测试+diff 自审）→ 路径限定提交；不跑全量门/性能/探针/CI 等待；不关 GL-11e/Gate/IR；不称 clean；不新增 P0；无付费；不删测试/证据。
> 写域：仅 `crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本文件、`docs/l9.5/open-issues-2027-01-01.md`（追加 ISS-20270101-06）；**未改** `emit.rs`/前端/类型/MIR/`lanc/src/main.rs`/核心（core-2 WIP 未触碰）；未覆盖他人 open-issues 修改。
> 状态：切片 3 完成并定向验证；**GL-11e 未关闭**；代码生成侧缺口见 ISS-20270101-05/06；不称 clean。

## 1. 完整变量盘点（DAP-only 视角；探针 `%TEMP%\dap-probe`，不改仓库）

**已正常（无需改；探针实测 DAP `variables`/`evaluate`）**：
- 结构体字段：嵌套数组 `[[i64; 2]; 2]`、结构体数组 `[Inner; 2]`、`Vec<Inner>`（摘要+展开+子 ref+`h.pts[0].y`）、`&[i64]` 切片字段、`[i64; 5]`、`String`、带载荷枚举 `Msg::Move(9)`、嵌套结构体 `Inner` —— Locals 摘要、`variables` 展开（含子 `variablesReference`）、`evaluate h.arr/h.arr[1]/h.v/h.v[0]/h.s/h.e/h.inner` 全部正确。
- 聚合切片：`&[Point]`、`&[String]`、`&[&str]` 的摘要（`elems: [...]`）与 `pts[0]`/`ss[0]`/`sr[0]` 求值正确。
- `Option<i64>`/`Result<i64,i64>` 局部：在被读取/进入 DWARF 时显示/展开/求值；`Option` 数组 `[Option<i64>; 2]` 已测。
- 既有测试覆盖：`dap_shows_struct_field_slice`、`dap_expands_enum_payload_refs_in_structs_and_vecs`、`dap_arrays_of_enums_and_containers`、`dap_expands_large_arrays_beyond_32`、`dap_nested_payload_and_pointer_vecs` 等。

**真实缺口（本轮发现）**：
1. **词法块隐藏：声明行同时开块泄漏（DAP-only，**本轮已修**）**：`if outer == 1i64 { let inner = 99i64` 换行后，旧按行启发式把 `inner` 归到外层块结束行 → 出块后 Locals 仍显示 `inner=99` 且 `evaluate inner` 成功（实测泄漏）。原因：`block_ends` 对声明行 L 先取 `continuing`（外层块），同行开启的 if 块仅作 fallback。
2. **`Box<T>`/`HashMap<K,V>` 局部无 DWARF DIE（codegen 写域；→ ISS-20270101-06）**：`let b: Box<i64> = box_new(42i64); let bv = *b; let mut m: HashMap<i64,i64> = hashmap_new(); ...` → `--debug-info` 只有 `bv/mv/o/ov/r/rv/z`，无 `b`/`m`；DAP 看不到/evaluate 失败（`未知变量`）。
3. **`static`/全局变量无 DWARF DIE（codegen 写域；→ ISS-20270101-06）**：`const C: i64 = 7i64; static mut G: i64 = 5i64` → `--debug-info` 无 `G`（只有 main 局部）；`llvm-nm` 有 `G` @0x140075000 `.data`。DAP 无 Globals 作用域/不能 evaluate 全局。
4. **`print(...)` 调用行在 `-g` 行表无独立行（codegen/MIR 写域；→ ISS-20270101-06）**：`print("in=@{used}")`（第 9 行）行表无行，调用归到第 8 行 → 断点设该行不解析。

> 结论：结构体字段里的数组/Vec/枚举/切片等**均已可用**（Lead 点名的方向无缺口）；剩余完整变量缺口为 DWARF 覆盖问题（Box/HashMap/全局/print 行），非 DAP 单线可可靠修；DAP-only 可独立验收项为缺口 1（词法块位置隐藏）。

## 2. 实现（仅 `crates/lanc/src/dap.rs`）

1. **`BlockSpan` + `block_spans(src)`**：扫描源码花括号（跳过字符串/字符字面量、`//` 与可嵌套 `/* */` 注释），记录 `(open_line, open_pos, close_line, close_pos)` 字节位置；字符串/注释里的 `{`/`}` 不产生块。
2. **`decl_pos_on_line(src, decl_line, name)`**：在声明行定位变量声明名的字节位置（整词边界）。优先级：`let`/`mut` 后出现（3）＞ 参数表/模式里 `(`/`,`/`[` 后出现（2）＞ 其它（1）；同级取最早。例：`if x == 1i64 { let x = 2i64 }` 取 `let x` 的后者；`fn f(x: i64)`/`let (a, b) = ...` 取参数/模式位置；`let g = |v| { let w = v }` 中 `g` 在闭包块之前、`w` 在块内。
3. **`innermost_block_end(spans, pos)`**：包含 `pos` 的最小花括号块的结束行（无则 None）。
4. **`visible_locals`**：局部变量（`decl_line > fn_line`）优先用 `decl_pos_on_line`+`innermost_block_end` 取最内层块结束行；找不到声明位置/参数（`decl_line <= fn_line`）回退既有 `block_ends` 按行启发式（保持旧行为/回归安全）。`evaluate` 共用 `visible_locals`，因此同步修复。
5. 头注释更新：词法块隐藏改为「源码花括号位置启发式」；补充 DWARF 未发变量边界（ISS-20270101-06）；`block_ends` 文档注明作为回退。
6. 未新增 DAP 请求/能力位；`setBreakpoints`/`stackTrace`/`variables` 协议形状不变。

## 3. 测试与验证

新增：
1. **`dap_hides_same_line_open_block_local_after_block`**（`crates/lanc/tests/dap.rs`）：
   - 源：`let outer = 1i64` / `if outer == 1i64 { let inner = 99i64` / `let used = inner + 1i64` / `print("in=@{used}")` / `}` / `let after = 2i64` / `let sum = outer + after` / `return sum`。
   - 停在块内 `let used` 行：Locals 含 `outer`、`inner=99`（`after` 未声明）；`evaluate inner`=99。
   - 出块后 `let sum` 行：Locals 含 `outer`/`after=2`，**不含 `inner`/`used`**（旧代码泄漏 `inner=99`）；`evaluate inner` 失败；`evaluate outer + after`=3；continue → exitCode=3。
2. **单测 `block_spans_find_innermost_block_for_same_line_opens`**：同行开块 `inner` → 最内层块结束行 5（旧取外层 9）；`after`/`tail` → 9；同行开闭块 `only` → 7；单行 if 后的 `tail` 不落入 `(7,7)`。
3. **单测 `decl_pos_on_line_prefers_bindings_and_block_spans_skip_literals`**：遮蔽 `if x == 1 { let x = 2 }` 取 `let x`；`let (a, b)` 模式位置；`g` 不被闭包块吞、`w` 在闭包块内；字符串/字符字面量/注释里的花括号不产生块（块数=3）；无该名字行返回 None（回退）。

验证命令与结果（本机 Windows x64；D514 轻量自检，不跑全量门/CI 等待）：
- `cargo fmt --check -p lanc` → 无 diff。
- `cargo test -p lanc --bin lanc block_spans` → 2 passed；`... decl_pos_on_line` → 1 passed。
- `cargo test -p lanc --test dap dap_hides_` → **2 passed**（新测试 + 既有 `dap_hides_block_locals_after_block` 回归）。
- `cargo test -p lanc --test dap` → **111 passed; 0 failed; 0 ignored**（21.90s；全 DAP 端到端）。
- `cargo test -p lanc --bin lanc` → **74 passed; 0 failed**（0.07s；含新 2 + 切片 2 的 4 个 `unwind_codes_*`）。
- `python scripts/doc_budget.py` → failures=0。
- diff 自审：仅 `crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本文件、`docs/l9.5/open-issues-2027-01-01.md`（追加 ISS-20270101-06）；无 emit/前端/核心；无 `git add -A`/reset/clean；只推 main；提交用路径限定。

## 4. 诚实边界 / 不称 clean

1. **词法块仍是源码位置启发式**（无 DWARF 作用域表/列号）：`match` 模式绑定、闭包参数、跨行模式、声明行内字符串/注释里的同名文本等仍可能回退/误判（`decl_pos_on_line` 不跳过行内字符串/注释）；参数沿用按行启发式；`let (a, b)` 等模式只做纯函数单测（Man 元组源语法当前不支持）。不改 DWARF/作用域产出。
2. **`print(...)` 行断点**：当前 `-g` 行表无独立行（归前一行），不是 DAP 能修的；已记 ISS-20270101-06。
3. **Box/HashMap/静态全局**：当前无 DWARF DIE，DAP 如实不显示/不 evaluate；**未用 source/symbol 启发式硬造**（静态全局符号虽在 COFF 符号表，`static mut` 源码语义经 `*G` 访问，DAP 启发式会与类型/语义不一致；正解是 codegen 发 DWARF）→ ISS-20270101-06；`Option/Result` 仅在读取/被 DWARF 发出时可见；未使用局部可能被优化掉（既有）。
4. **切片 2 边界仍适用**：volatile 调用者帧寄存器不可恢复；RBP 帧路径单测覆盖、无 Man RBP 帧端到端样本；多帧仍 PE `.pdata`/`.xdata` 启发式非 DWARF CFI；单线程目标。
5. **跨域剩余**：CFI 口径/Linux DAP/裸机串口/panic 载荷 → ISS-20270101-05；Box/HashMap/全局/print 行 DWARF → ISS-20270101-06；均待 Lead 裁定/排期，非 DAP 单线。
6. **GL-11e 未关闭、GAP-24 未关、Gate-L NOT_PASSED、IR-83 OPEN**；不称 clean/安全/1.0；无付费；不删证据；triage task-148 flake 本轮未复现（不称 clean）。

## 5. 证据 / 关联

- 代码：`crates/lanc/src/dap.rs`（`BlockSpan`/`block_spans`/`decl_pos_on_line`/`innermost_block_end`、`visible_locals` 局部位置块、头注释、`block_ends` 文档）；测试：`crates/lanc/tests/dap.rs` 新集成测试 + `dap.rs` `mod tests` 新 2 单测。
- 探针：`%TEMP%\dap-probe\{h,h2,s,b,b2,g,hm,sc}.man` 及 `probe*.py`（临时，不入库）；结论见 §1。
- 切片 1：`docs/l9.5/gl-11e-dap-panic-fault-frames-2027-01-01.md`（commit `4110fd85e`，§7 ISS-03 更新）；切片 2：`docs/l9.5/gl-11e-dap-caller-frame-registers-2027-01-01.md`（commit `97c272771`）。
- open-issues：**ISS-20270101-05**（CFI/跨平台/裸机/panic 载荷）、**ISS-20270101-06**（Box/HashMap/静态全局/print 行 DWARF 覆盖；本条为追加）。
- 本切片**不是** GL-11e 完成/验收/clean 声明；不关 Gate-L/GAP-24/IR-83；不新开 P0。
