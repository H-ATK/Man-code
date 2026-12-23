# GL-11c：`vec_sort(Vec<f64>/Vec<f32>)` 支持（NaN 最大、-0/+0 相等）——B6-R12（2026-12-24 清晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**GL-11c 仍 OPEN**；GAP-03 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-hir/src/check.rs`（`vec_sort` 可排序元素加 `Float`；文案/help 更新）+ `crates/l-codegen-llvm/src/emit.rs`（`vec_sort` helper 的浮点比较：`fcmp uno`/`fcmp ogt` + 布尔组合实现 **NaN 排最后**）+ `crates/lanc/tests/checks.rs`（原 `Vec<f64>` 负例改 `Vec<Box<i64>>`；新增 `vec_sort_float_run_and_gate`）；无新内建/语法/诊断码（102）；`checks` 404→**405**（1 ignored）；测试 1785→**1786**；bins 129。

## 1. 缺口（GL-11c 余项）
`vec_sort(v)` 在 R9/R10 后支持整数/`bool`/`char`/`&str`/`String`；浮点仍 `E-UNSUPPORTED`（`Vec<f64>`/`Vec<f32>` 无升序内建；`v[i]` 可读 Copy 浮点，但排序需手写）。
- 浮点排序需定义 NaN 语义：Rust `sort` 对 NaN 不保证（`partial_cmp` unwrap/panic 或任意序）——本轮为 Man 定**总序**，文档化：
  - **NaN 最大**（所有 NaN 排在所有非 NaN 之后；NaN 与 NaN 视为相等、稳定不换位）；
  - **-0.0 与 +0.0 比较相等**（不换位、稳定；不做 `total_cmp` 的符号区分）；
  - 其余按数值升序。

## 2. 实现
1. `crates/l-hir/src/check.rs`：`sortable` 加 `TyData::Float { .. }`；`E-UNSUPPORTED` 文案改「整数/浮点/`bool`/`char`/`&str`/`String` 元素」；help 改「结构体/枚举排序未实现；浮点 NaN 排最后（-0.0 与 +0.0 视为相等、稳定）；`bool` 按 false < true、`String` 按内容字节序」。
2. `crates/l-codegen-llvm/src/emit.rs`：`vec_sort` helper 的 `cmp` 加 `TyData::Float { .. }`（`ty`=`float`/`double`，由 `format!` 插值）：
   ```
   %pn = fcmp uno {ty} %prev, %prev     ; prev 是 NaN
   %kn = fcmp uno {ty} %key, %key       ; key 是 NaN
   %pgt = fcmp ogt {ty} %prev, %key     ; prev > key（任一 NaN → false）
   %nk = xor i1 %kn, true; %np = xor i1 %pn, true
   %both = and i1 %np, %nk
   %a = and i1 %pn, %nk                 ; prev NaN、key 非 NaN → 右移 NaN
   %b = and i1 %both, %pgt              ; 都非 NaN 且 prev > key
   %gt = or i1 %a, %b                   ; key NaN → 两分支皆 false → 不换位（NaN 留在右）
   ```
3. `crates/lanc/tests/checks.rs`：`vec_sort_f64.man` 负例（原 `E-UNSUPPORTED`）→ `vec_sort_box2.man`（`Vec<Box<i64>>`）；新增 `vec_sort_float_run_and_gate`（f64 升序、NaN 排最后、f32 升序、CS 允许）。
4. 既有：helper 只按 `size = layout_of(elem).size` 搬移（f64=8/f32=4）；不分配/不析构；CS 内允许（纯 fcmp）；排序稳定（相等不换位）。

## 3. 行为（实测）
- `Vec<f64>` `[3.5,-1.0,2.25,0.0]` → `-1 0 2.25 3.5`；`[3.5,NaN,-1.0,NaN,2.0]`（`nan = 0.0/0.0`）→ `-1 2 3.5 NaN NaN`；`Vec<f32>` `[2.25,0.5,-3.0]` → `-3 0.5 2.25`（一并输出 `-1 0 2.25 3.5| -1 2 3.5 NaN NaN| -3 0.5 2.25`）。
- CS `--check` 通过；`Vec<Box<i64>>` 仍 `E-UNSUPPORTED`；既有排序/查找/借用/CS 行为保持（`vec_` 37 测试全过）。

## 4. 测试与证据
- `cargo test -p lanc --test checks vec_`：**37 passed**；`checks` 404→**405**（1 ignored）；总测试 1785→**1786**（1790 tests / 6 ignored / cargo-passed 1784 / +2 rerun=1786）；bins 129；诊断码 102。
- `evidence -Update` → 129/1790/6/1784/1786；`-CheckOnly` OK（B2 `checks` 405/1 ignored 同步）；`clippy -p l-hir -p l-codegen-llvm --all-targets -- -D warnings` 通过。
- 全量门：**通过：`04:23:49–04:35:54`（724.2s ≈12.1min；exit 0；1786 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `f6c6dfec..HEAD`（无他人提交）；**H3 8h 窗口约 06:02 到点（结果待 Lead/verify 复核；未复核不更新 E02/IR-24/29FI）**；committed crates 仅 `crates/l-hir`+`l-codegen-llvm`+`tests/checks.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R12 只跑 CI。
- CI：**R12（`5783cd28`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；linux-full 的 QEMU+OVMF apt 步较慢致 CI 约 24min；H3 8h 窗口约 06:02 到点，结果待 Lead/verify 复核，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实）
- **NaN 语义是 Man 自定义总序**：NaN 全排最后且彼此相等（稳定）；与 Rust `sort` 的不确定/panic、`f64::total_cmp` 的符号位/payload 区分**不同**——文档已写明；-0.0 与 +0.0 相等（不做 total_cmp 符号区分）；不提供降序/`vec_sort_by`。
- `vec_binary_search`/`vec_contains`/`vec_position` 仍不支持浮点元素（R11 只加 String；`Vec<f64>` 查找仍 `E-UNSUPPORTED`）——若要配套 `Vec<f64>` 查找需按同一 NaN 总序扩（下一轮候选）；`Vec<f64>` 的 `v[i]` 读取可用（Copy）。
- 结构体/枚举排序未支持；`&Vec` 首参（既有写地点）；`alloc_usage` 未纳入；GL-11c 余项（HashMap 非 i64 键/Entry、`vec_try_with_capacity`、`vec_iter`/`drain`、非 Copy extend、自定义迭代器、线程/锁/SMP、Drop trait、std/async/TLS 等）仍 OPEN；GAP-03/07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
