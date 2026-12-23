# GL-11c：`vec_sort(Vec<String>)` 支持（按内容字节序）——B6-R10（2026-12-24 清晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**GL-11c 仍 OPEN**；GAP-03 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-hir/src/check.rs`（`vec_sort` 可排序元素加 `String`；文案/help 更新）+ `crates/l-codegen-llvm/src/emit.rs`（`vec_sort` helper 的 `String` 比较：提取 `{ i8*, i64, i64 }` 的 ptr/len 调 `@__man_str_cmp` + `need_str_cmp` 置位）+ `crates/lanc/tests/checks.rs`（原 `Vec<String>` 负例改 `Vec<Box<i64>>`；新增 `vec_sort_string_run_and_gate`）；无新内建/语法/诊断码（102）；`checks` 402→**403**（1 ignored）；测试 1783→**1784**；bins 129。

## 1. 缺口（GL-11c 余项）
`vec_sort(v)`（R9 后支持整数/`bool`/`char`/`&str`）仍不支持 `Vec<String>`（`E-UNSUPPORTED`）；`Vec<String>` 无法按内容排序（`v[i]`/`for x in v` 亦不支持 owned String 元素，只能 `for x in &v` 读）。
- `String` LLVM 布局：`{ i8*, i64, i64 }`（ptr/len/cap，24B）；比较按内容字节序（与 `&str` 元素同序）。

## 2. 实现
1. `crates/l-hir/src/check.rs`：`sortable` 加 `TyData::String`；`E-UNSUPPORTED` 文案改「整数/`bool`/`char`/`&str`/`String`」；help 去 `String` 并注明「`String` 按内容字节序」。
2. `crates/l-codegen-llvm/src/emit.rs`：
   - `vec_sort` helper 的 `cmp` 加 `l_types::TyData::String =>` 提取 `%prev`/`%key` 的 ptr/len（`extractvalue { i8*, i64, i64 }` 第 0/1 字段）→ `call i32 @__man_str_cmp(ptr %pd, i64 %pl, ptr %kd, i64 %kl)` → `%gt = icmp sgt i32 %c, 0`（与 `&str` 元素同一比较；相等不换位 → 稳定）；
   - **`need_str_cmp`**：`VecSort { elem }` 的置位条件加 `|| matches!(types.data(*elem), TyData::String)`（否则 `@__man_str_cmp` 未定义，clang 链接/编译报错）。
3. 既有：helper 只按 `size = layout_of(elem).size`（24）搬移元素（`align 1` load/store），不分配/不析构；`vec_sort` 在 move/borrow 侧仍是「写 Vec 地点、只搬移元素」，对 owned `String` 是**置换**（每个 String 最终恰占一个槽，无重复释放）→ CS 内允许。
4. 测试：`vec_sort_run_and_borrow` 原 `Vec<String>` 负例改 `Vec<Box<i64>>`（仍 `E-UNSUPPORTED`）；新增 `vec_sort_string_run_and_gate`：`[bbbb,a,ccc,dd]` → 内容序 `a,bbbb,ccc,dd` → `for x in &v { print("@{string_len(x)};") }` 输出 `1;4;3;2;`（区别于长度序 1;2;3;4 与未排序 4;1;3;2）；CS 允许；`Vec<Box<i64>>` 仍拒。

## 3. 行为（实测）
- `[bbbb,a,ccc,dd]` → `1;4;3;2;`（内容序：a<bbbb<ccc<dd）；`[dddd,ccc,bb,a]` → `1;2;3;4;`；`[a,bb,ccc,dddd]` 保持 `1;2;3;4;`；2/3 元素 `bb,a`→`1;2;`、`ccc,a,bb`→`1;2;3;`。
- CS 内 `--check` 通过；`Vec<Box<i64>>` → `E-UNSUPPORTED`（"`Vec<Box<i64>>` 不支持"）；既有整数/`bool`/`char`/`&str` 排序与借用冲突/CS 行为不变（`vec_sort` 3 测试通过）。

## 4. 测试与证据
- `cargo test -p lanc --test checks vec_sort`：**3 passed**（`vec_sort_run_and_borrow`、`vec_sort_bool_run_and_gate`、`vec_sort_string_run_and_gate`）；`checks` 402→**403**（1 ignored）；总测试 1783→**1784**（1788 tests / 6 ignored / cargo-passed 1782 / +2 rerun=1784）；bins 129；诊断码 102。
- `evidence -Update` → 129/1788/6/1782/1784；`-CheckOnly` OK（B2 `checks` 403/1 ignored 同步）；`clippy -p l-hir -p l-codegen-llvm --all-targets -- -D warnings` 通过。
- 全量门：**通过：`03:20:25–03:32:23`（717.7s ≈12.0min；exit 0；1784 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `30260e01..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates 仅 `crates/l-hir`+`l-codegen-llvm`+`tests/checks.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R10 只跑 CI。
- CI：**R10（`fd94443c`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实）
- 仍不支持：`Vec<f64>`/结构体/枚举排序；`vec_sort_by`/降序；`Vec<String>` 的 `v[i]` 下标/`for x in v` 值遍历（既有 E-UNSUPPORTED，需 `for x in &v`）；`Vec<String>` 的 `vec_binary_search`/`vec_contains`/`vec_position`（仍只支持整数/`bool`/`char`/`&str`）；`vec_sort` 首参 `&Vec`（既有写地点）；`alloc_usage` 未纳入；`String` 排序的 `Vec` 元素 **drop 顺序**随新序变化（置换后析构次序改变，无泄漏/重复释放；语义边界记此）；`Vec<String>` 排序稳定性（相等不换位）由 helper 保证但未以相同内容不同长度区分（内容相等即同串，观察不到差异）。
- **GL-11c 仍 OPEN**（HashMap 非 i64 键/Entry、`vec_try_with_capacity`、`vec_iter`/`drain`、非 Copy extend、自定义迭代器、线程/锁/SMP、Drop trait、std/async/TLS 等）；GAP-03/07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
