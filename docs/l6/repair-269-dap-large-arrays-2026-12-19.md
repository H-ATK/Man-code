# 待修专项第 269 轮：DAP 固定数组 >32 字段/下标（2026-12-19）

> 修复 AI 待修专项（用户 2026-12-19：只修待修清单/支线；主线交另一 AI；桌面 `Man双AI协作规则.md` + 待修清单顶部“双 AI 简化规则”）。
> 轮次：第 269 轮 = 项目 **127/130**；目标 **27/30**；剩 3 轮（270–272）。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 “`lanc dap` 当前剩余边界 → `Vec` 各层展开仅前 8 个元素子项、**>32 数组第 32+ 字段/下标**、payload 多层/嵌套结构体/`Vec` 深路径”。
> **隔离说明**：本轮主线 AI 正做 R3/40（改 `l-frontend/{ast,dump,parser}`、`l-hir/resolve`、`l-types`、`l-mir/lower`、`lanc/doc` 等，WIP 期间工作树编译不过）；按协作规则本轮**只改** `crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`（+ 证据/待修镜像），不碰主线文件；等主线提交到可编译状态后再构建/测试/提交。

## 1. 语义

原限制（第 188 轮）：DWARF 合成数组结构体只发前 32 个字段（`0..31`）；`evaluate a[32+]` 报「数组元素 N 不在 DWARF（仅前 32 个）」；展开 `a` 只有 0..31。第 269 轮：

- **`evaluate a[idx]` 支持任意合法下标 `0 <= idx < N`**（不再受 32 限制）：
  - 元素地址 = 基址 + `idx * 元素大小`；元素类型由类型名 `[T; N]` 解析（新增 `array_elem_of`，支持嵌套数组：`[[i64; 2]; 20]` → 元素 `[i64; 2]`）；
  - 元素大小：`var_size(T)`（标量/任意指针）、否则 `aggregates[T].size`（结构体/String/嵌套数组）、否则 `enums[T].size`；
  - 支持元素类型：标量、指针（显示地址）、结构体/`String`（摘要）、枚举（变体/payload）、嵌套数组（摘要/继续下标）；`b[35].x`、`c[19][1]` 等链式路径继续可用；
  - 越界照旧明确报错：`越界（数组长度 N）`（`a[40]`、`b[40]`、`c[20]`、`d[140]`）；
- **展开（`variables`）补出 32+ 字段**：DWARF 字段 `0..31` 照旧；其余 `32..N` 按元素类型/步长直接读内存补出，**最多共 128 个字段**（`0..min(N,128)-1`）；`N > 128` 时追加占位子项 `... (N total)`（`value`/`type` 为空、ref 0）；`N <= 128` 不追加占位（如 `[i64; 40]` 列出全部 40 个）；
  - 32+ 结构体/枚举元素同样带 `variablesReference`（可继续展开：`b[39]` → `x=39, y=40`；枚举带 payload ref）；
  - 元素值格式与 0..31 一致：标量/指针按 `format_scalar`、结构体按 `format_aggregate`（`Point { x: 39, y: 40 }`）、枚举按 `format_enum_at`；
- **摘要不变**：`a` 的 Locals 摘要仍「前 32 字段 + `... (N total)`」（`[i64; 40]` 显示 `... (40 total)`；`[i64; 140]` 显示 `... (140 total)`）——完整值靠展开或 `a[idx]`；
- `.len` 仍为真实长度（40/20/140）；
- **不做**：超过 128 个元素的完整展开（用 `evaluate a[idx]` 任意下标；`... (N total)` 占位提示）；结构体字段里的其它复杂类型（既有边界）；`Vec` 各层仍只展开前 8（后续轮）；嵌套 `Vec`/payload 深路径等其余项。

## 2. 实现（`crates/lanc/src/dap.rs`，隔离于主线 WIP）
- 新 `array_elem_of(ty)`（`[T; N]` → `T`；嵌套数组、含空/非法长度返回 `None`）；
- `eval_path` 的 `PathSeg::Index`：固定数组分支改为直接算地址（`array_len_of` + `array_elem_of` + 元素大小）；`st` 的 `aggregates.get` 要求移到 Vec/切片与 payload 分支内（数组不再依赖合成结构体字段）；其余分支逻辑不变；
- `aggregate_variables`：在既有 `st.fields` 循环与 `Vec/&[T]` 元素块之后，追加固定数组 `st.fields.len()..min(N,128)` 的合成字段与 `... (N total)` 占位；结构体/枚举元素分配嵌套 ref（同既有字段/元素规则）；
- 模块文档：`>32` 数组限制改为“展开到 128；`evaluate` 任意下标”；“明确没做”列表同步（并去掉已做的“寄存器求值”字样）；
- 无新诊断码/关键字/EBNF 变更；`l-hir`/`l-mir`/`l-codegen`/`l-borrow` 未改（`lanc/doc.rs` 等主线 WIP 未碰）。

## 3. 回归（dap 36→**37**；bin 单测 57→**58**；全仓 1358→**1360** 预期，以主线 R3 合并后为准）
- 既有 `dap_shows_large_array_locals` 更新（第 188 轮限制 → 第 269 轮行为）：
  - `a[32]`=7、`a[39]`=7（i64）、`a[40]` → `越界（数组长度 40）`；
  - 展开 `a` 列出 `0`/`31`/`32`/`39`（全部 40 个，无 `... (40 total)` 占位）；Locals 摘要仍 `... (40 total)`；`exitCode` 仍 14；
- 新端到端 `crates/lanc/tests/dap.rs::dap_expands_large_arrays_beyond_32`：
  - 程序：`a: [i64; 40]`、`b: [Point; 40]`（40 个不同 `Point(i,i+1)`）、`c: [[i64; 2]; 20]`、`d: [i64; 140]`（`d[0]=5`、`d[139]=9`）；`n = a[0] + b[35].x + c[19][1] + d[139]`（=55，运行期退出码 55）；
  - 求值 17 条：`a[32]`/`a[39]`、`b[0].x`/`b[32].y`/`b[35].x`/`b[39].y`、`c[0][0]`/`c[19][1]`、`d[0]`/`d[32]`/`d[127]`/`d[128]`/`d[139]`、`.len` 4 条；
  - 摘要 2 条：`b[35]` → `Point { x: 35, y: 36 }`/`Point`；`c[19]` → `[i64; 2] { 0: 3, 1: 4 }`/`[i64; 2]`；
  - 越界 4 条：`a[40]`/`b[40]`/`c[20]`/`d[140]`；
  - 展开：`a` 0..39；`b` 0..39 且 `b[39]` 带子 ref → 展开 `x=39, y=40`；`c` 0..19；`d` 0..127 + `... (140 total)` 且无 `128`；
  - 运行期 `exitCode` 55；
- 单元测试 `dap.rs::tests::array_type_name_helpers`（`array_len_of`/`array_elem_of`：普通/嵌套/`Vec`/非法/空元素）；
- 既有 DAP 36 测试全过 → **37**；bin 单测 57 → **58**；`fmt`/`clippy` 见 §4。

## 4. 验证 / 提交 / 协作纪律
- 构建/测试状态受主线 R3 WIP 影响：等到主线可编译后执行 `cargo test -p lanc --test dap`、`--bin lanc`、`cargo fmt --all --check`、`cargo clippy -p lanc --all-targets -- -D warnings`；结果如实写入收口报告；
- **未并发跑全量 `scripts\check.cmd`**（协作规则；主线/Lead 收口）；
- 协作：写待修清单前抢 `ai-write.lock` → 重读最新 → 改 → 原子写 → 释放；只 `git add` 自己文件（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本证据、待修镜像）；不运行 `github-sync.ps1`/`sync-workspace.ps1`；不碰主线 WIP（`l-frontend`/`l-hir`/`l-types`/`l-mir/lower`/`lanc/doc`/`const_eval*`）；
- 提交/CI：见收口报告（如实记录；`da28892` 之后新提交）。

## 5. 仍待修（下一轮起，待修清单 §3.2）
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`Vec` 各层仅前 8、payload 多层/嵌套结构体/`Vec` 深路径；`*p.f()` 方法调用、`Vec<*const *const T>` 元素、char 算术/位运算、函数调用；`next` 间接调用识别；切片/闭包元素；payload 字段类型不可表示只显示变体名；
- `lanc test`：`String` 值/聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止，需先定设计）、断言宏/格式化消息模板、参数化、跨文件 fixture/import；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能、签名（D48 1.0 不做）；Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等，待主线 core WIP 提交后再动）；
- 主线 GL-11a §6.2 继续项（const 表达式/枚举/字符串/static 地址、const 数组长度、嵌套聚合 const 读、`const fn`/GAP-28 等）；P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
