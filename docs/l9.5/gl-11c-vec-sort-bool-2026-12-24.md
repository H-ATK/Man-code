# GL-11c：`vec_sort(Vec<bool>)` 支持（false < true）——B6-R9（2026-12-24 清晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**GL-11c 仍 OPEN**（余项未清）；GAP-03 仍 OPEN；P0 不 waiver；L2。**性质**：B6 第 9 轮起的 **GL-11c 主线增量**（计划：GAP-03 连续 8 轮后转入 GL-11c/其他 P0 区）；**范围**：`crates/l-hir/src/check.rs`（`vec_sort` 可排序元素加 `Bool`；错误文案/help 更新）+ `crates/l-codegen-llvm/src/emit.rs`（`vec_sort` helper 的 `Bool` 比较：`icmp ugt i8`）+ `crates/lanc/tests/checks.rs`（`vec_sort_run_and_borrow` 的 `Vec<bool>` 负例改为 `Vec<Vec<i64>>`；新增 `vec_sort_bool_run_and_gate` 运行+CS+负例）；无新内建/语法/诊断码（102 不变）；测试 1782→**1783**；`checks` 401→**402**（1 ignored）；bins 129。

## 1. 缺口（GL-11c 余项）
`vec_sort(v)`（第 261 轮）只支持整数/`char`/`&str`；`bool` 无 `vec_sort` 支持（`vec_binary_search`/`vec_contains`/`vec_position` 已支持 bool）——`Vec<bool>` 升序需先手写或保证已排序；实现后 `Vec<bool>` 可与 `vec_binary_search`/`vec_position` 配套。
- bool 布局：`TyData::Bool` 在 LLVM 映射为 **i8**（1 字节，值 0/1；`ty.rs` 注释：不用 i1）；
- 排序语义：false < true（升序：false 全在前、true 全在后）。

## 2. 实现
1. `crates/l-hir/src/check.rs`：`vec_sort` 的 `sortable` 匹配加 `TyData::Bool`；`E-UNSUPPORTED` 文案改「`vec_sort` 只支持整数/`bool`/`char`/`&str` 元素」；help 去掉 `bool` 并注明「`bool` 按 false < true 排序」。
2. `crates/l-codegen-llvm/src/emit.rs`：`vec_sort` helper 的 `cmp` 匹配加 `l_types::TyData::Bool => "  %gt = icmp ugt {ty} %prev, %key\n"`（`ty=i8`，0/1 值无符号比较 → 1>0 时右移，实现 false 在前；稳定：相等不换位）。
3. `crates/lanc/tests/checks.rs`：
   - `vec_sort_run_and_borrow` 原 `vec_sort_bool.man` 负例（期待 `E-UNSUPPORTED` `Vec<bool>`）→ 改为 `vec_sort_nested_vec.man`（`Vec<Vec<i64>>`，仍 `E-UNSUPPORTED`，文案 "`Vec<Vec<i64>>` 不支持"）；
   - 新增 `vec_sort_bool_run_and_gate`：运行 `Vec<bool>[true,false,true,false]` → `vec_sort` → `vec_binary_search(false)=1`、`vec_binary_search(true)=2`、`vec_position(false)=0`、元素 `false false true true`（输出 `1 2 0 false false true true`）；CS 内允许；`Vec<Vec<i64>>` 仍拒。
4. 未改 borrow/move/DCE/verify：`vec_sort` 已是「写 Vec 地点、只读比较」的既有形状（新增 bool 比较为纯整数运算，无分配/无析构/无外部调用）。

## 3. 行为（实测）
- `Vec<bool>` `[true,false,true,false]` → 排序后 `false false true true`；`vec_binary_search`/`vec_position` 配套返回一致；CS 内 `--check` 通过。
- 不可排序元素：`Vec<f64>`/`Vec<String>`/`Vec<Vec<i64>>` 仍 `E-UNSUPPORTED`（文案更新为「整数/`bool`/`char`/`&str`」）。
- 既有整数/`char`/`&str` 排序、稳定性、借用冲突（切片/`&Vec` 活跃时写 `v` 拒）、CS 允许：原测试全过（`vec_sort` 2 测试通过）。

## 4. 测试与证据
- `cargo test -p lanc --test checks vec_sort`：2 passed（`vec_sort_run_and_borrow`、`vec_sort_bool_run_and_gate`）；`checks` 401→**402**（1 ignored）；总测试 1782→**1783**（1787 tests / 6 ignored / cargo-passed 1781 / +2 rerun=1783）；bins 129；诊断码 102。
- 全量门：**通过：`02:48:04–02:59:58`（714.1s ≈11.9min；exit 0；1783 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `8f8ebe57..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates 仅 `crates/l-hir`+`l-codegen-llvm`+`tests/checks.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R9 只跑 CI。
- CI：**R9（`5946b93d`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实）
- 仍不支持：`Vec<f64>`/`Vec<String>`/结构体/枚举/`Vec<Vec<T>>` 排序；自定义比较器（`vec_sort_by`）/降序；`bool` 的 `vec_sort` 稳定性保持（相等不换位，bool 仅两值）；`vec_sort` 对 `&Vec`/`&mut Vec` 首参（既有：写地点）未扩；`alloc_usage` 未纳入（既有现状）；`&str` 按内容字节序既有；`Vec<bool>` 的 `vec_binary_search` 本已支持（R18），本轮只补排序使其可组合。
- **GL-11c 仍 OPEN**（HashMap 非 i64 键/Entry、`vec_try_with_capacity`、`vec_iter`/`drain`、非 Copy extend、自定义迭代器、线程/锁/SMP、Drop trait、std/async/TLS 等）；GAP-03/07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
