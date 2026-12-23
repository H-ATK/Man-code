# GL-11c：浮点查找——`vec_contains`/`vec_position`/`vec_binary_search` 支持 `f64`/`f32`（B6-R13，2026-12-24 清晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**GL-11c 仍 OPEN**；GAP-03 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-hir/src/check.rs`（Contains/Position/BinarySearch 加 `Float` 元素 + 文案/help）+ `crates/l-codegen-llvm/src/emit.rs`（三 helper 的浮点比较：`contains`/`position` 用 `fcmp oeq`；`binary_search` 用与 R12 排序一致的总序 `lt/gt`）+ `crates/lanc/tests/checks.rs`（原 f64 负例改 `Vec<Box<i64>>`；新增 `vec_search_float_run_and_gate`）；无新内建/语法/诊断码（102）；`checks` 405→**406**（1 ignored）；测试 1786→**1787**；bins 129。

## 1. 缺口（GL-11c 余项，与 R12 排序配套）
R12 让 `vec_sort(Vec<f64>/Vec<f32>)` 可用（NaN 最大、-0/+0 相等），但 `vec_contains`/`vec_position`/`vec_binary_search` 的浮点元素仍 `E-UNSUPPORTED`（只支持整数/`bool`/`char`/`&str`/`String`）→ 排序后无法内建查找。

## 2. 语义（Man 定义，文档写明）
- **`vec_contains`/`vec_position`**：IEEE 相等 `fcmp oeq` —— **NaN 不等于任何值（含 NaN）** → `vec_contains(v, NaN)=false`、`vec_position(v, NaN)=-1`；**-0.0 与 +0.0 相等**（与 R12 排序一致）。
- **`vec_binary_search`**：用与 R12 排序相同的总序（-0/+0 相等；非 NaN 按数值升序；**NaN 最大**）：
  - 元素 val < 查找值 key：`(val 非 NaN ∧ key 是 NaN) ∨ (都非 NaN ∧ fcmp olt)`；
  - val > key：`(val 是 NaN ∧ key 非 NaN) ∨ (都非 NaN ∧ fcmp ogt)`；
  - 其余视为相等 → 返回 mid；因此 **NaN 键**：非 NaN 元素 < NaN → 向右，遇到 NaN 元素视为相等返回其下标（不保证哪个 NaN 下标，升序前提下结果确定）；**NaN 元素**：对非 NaN 键视为大于 → 向左收缩（NaN 在右端）。
  - 前提同既有：`v` 已按 R12 总序升序（不校验有序）。
- 与 R12 排序一致性：`vec_sort` 后 `vec_binary_search` 可找到所有非 NaN 值；`-0.0`/`+0.0` 互等。

## 3. 实现
1. `crates/l-hir/src/check.rs`（Contains/Position/BinarySearch 共用分支）：加 `is_float_elem = matches!(TyData::Float { .. })`；`kind_ok` 加 `is_float_elem`；`E-UNSUPPORTED` 文案改「整数/浮点/`bool`/`char`/`&str`/`String` 元素」；help 改「结构体/枚举查找未实现；浮点按 NaN 最大总序（contains/position 用 `fcmp oeq`，NaN 不相等；binary_search 用同 `vec_sort` 总序：NaN 最大、-0/+0 相等）；`String`/`&str` 按内容比较」；查找值走既有 `Some(elem)` 路径（`2.25f64`/`0.5f32`）。
2. `crates/l-codegen-llvm/src/emit.rs`（三 helper：`bsearches`/`contains`/`positions`）：
   - 各加 `let is_float = matches!(types.data(elem), TyData::Float { .. });`；
   - `contains`/`positions`：`cmp` 链加 `is_float => format!("  %eq = fcmp oeq {ty} %val, %x\n")`（在 String 分支后、标量 `icmp eq` 前）；
   - `bsearches`：`cmp` 链加 `is_float => format!(...)`（在 String 后、Int signed 前）：`%vn/%xn = fcmp uno`；`%vlt/%vgt = fcmp olt/ogt`；`%b = %nv ∧ %xn`（val<key：val 非 NaN、key NaN）；`%a = %vn ∧ %nx`（val>key：val NaN、key 非 NaN）；`%both = %nv ∧ %nx`；`%lt = (%both ∧ %vlt) ∨ %b`；`%gt = (%both ∧ %vgt) ∨ %a`；
   - 无签名/`need_*` 标志变化（浮点比较内联，不调 helper）。
3. `crates/lanc/tests/checks.rs`：
   - 负例 f64 → `Vec<Box<i64>>`：`vec_bsearch_noncopy.man`、`vec_search_f64_neg.man`→`vec_search_box_neg.man`、`vec_find_f64.man`、`vec_find_f64_position.man`（lookup 值 `box_new(1i64)`；文案更新为含「浮点」）；`vec_bsearch_noncopy`/`vec_find_*` 的 needle 同步；
   - 新增 `vec_search_float_run_and_gate`：升序 f64 查找 + NaN 总序（contains NaN=false、position NaN=-1、bsearch NaN=4）+ f32 + `Vec<Vec<i64>>` 负例。

## 4. 行为（实测）
- f64 `[-1,0,2.25,3.5]`：`contains(2.25)=true`、`contains(9)=false`、`position(2.25)=2`、`position(0.0)=1`、`bsearch(2.25)=2`、`bsearch(-1)=0`、`bsearch(9)=-1`；
- `[-1,2,3.5,NaN,NaN]`：`contains(2.0)=true`、`contains(NaN)=false`、`position(3.5)=2`、`position(NaN)=-1`、`bsearch(3.5)=2`、`bsearch(9)=-1`、`bsearch(NaN)=4`；
- f32 `[-3,0.5,2.25]`：`contains(0.5)=true`、`bsearch(2.25)=2`；
- 合并输出 `true false 2 1 2 0 -1| true false 2 -1 2 -1 4| true 2`；`vec_` 38 测试全过。

## 5. 测试与证据
- `cargo test -p lanc --test checks vec_`：**38 passed**；`checks` 405→**406**（1 ignored）；总测试 1786→**1787**（1791 tests / 6 ignored / cargo-passed 1785 / +2 rerun=1787）；bins 129；诊断码 102。
- `evidence -Update` → 129/1791/6/1785/1787；`-CheckOnly` OK（B2 `checks` 406/1 ignored 同步）；`clippy -p l-hir -p l-codegen-llvm --all-targets -- -D warnings` 通过。
- 全量门：**通过：`05:08:54–05:20:49`（714.9s ≈11.9min；exit 0；1787 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `635be166..HEAD`（无他人提交）；**H3 8h 窗口约 06:02 到点（结果待 Lead/verify 复核；未复核不更新 E02/IR-24/29FI）**；committed crates 仅 `crates/l-hir`+`l-codegen-llvm`+`tests/checks.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R13 只跑 CI。
- CI：**R13（`31494a33`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 8h 窗口约 06:02 到点，结果待 Lead/verify 复核，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 6. 边界（诚实）
- contains/position 的 NaN 语义是 **IEEE 不相等**（≠ 排序总序里 NaN 间相等）；binary_search 用排序总序（NaN 最大；NaN 键可能返回任一 NaN 下标，取决于二分中点；NaN 元素对非 NaN 键向左收缩）；`-0.0`/`+0.0` 在查找/排序均相等；不校验有序。
- 结构体/枚举查找未支持；`Vec<f64>` 的 `v[i]` 读取可用（Copy）；`&Vec` 首参经自动解引用既有；`alloc_usage` 未纳入；**GL-11c 仍 OPEN**（HashMap 非 i64 键/Entry、`vec_try_with_capacity`、`vec_iter`/`drain`、非 Copy extend、自定义迭代器、线程/锁/SMP、Drop trait、std/async/TLS 等）；GAP-03/07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
