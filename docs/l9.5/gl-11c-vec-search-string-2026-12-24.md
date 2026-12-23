# GL-11c：`Vec<String>` 的查找——`vec_contains`/`vec_position`/`vec_binary_search` 支持 `String` 元素（B6-R11，2026-12-24 清晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**GL-11c 仍 OPEN**；GAP-03 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-hir/src/check.rs`（`VecBuiltin::Contains/Position/BinarySearch` 的 `String` 元素 + 查找值 `&str` 隐式转 + 文案/help）+ `crates/l-codegen-llvm/src/emit.rs`（三 helper 的 `String` 元素比较 + 查找值类型 `{ i8*, i64 }` + `need_eq`/`need_str_cmp` 置位 + 调用点 x_ty）+ `crates/lanc/tests/checks.rs`（原 String/f64 负例调整；新增 `vec_search_string_run_and_gate`）；无新内建/语法/诊断码（102）；`checks` 403→**404**（1 ignored）；测试 1784→**1785**；bins 129。

## 1. 缺口（GL-11c 余项，与 R10 排序配套）
R10 让 `vec_sort(Vec<String>)` 可用，但 `Vec<String>` 的 `vec_contains`/`vec_position`/`vec_binary_search` 仍 `E-UNSUPPORTED`（只支持整数/`bool`/`char`/`&str`）→ 排序后无法用内建查找。
- `String` 元素 24B `{ ptr, len, cap }`；查找值按 `&str`（`&str` 字面量或 `&String` 隐式转）；元素按内容比较。

## 2. 实现
1. `crates/l-hir/src/check.rs`（Contains/Position/BinarySearch 共用分支）：
   - 加 `is_string_elem = matches!(TyData::String)`；`kind_ok = is_str_elem || is_string_elem || Int|Bool|Char`；`E-UNSUPPORTED` 文案改「整数/`bool`/`char`/`&str`/`String` 元素」；help 改「浮点/结构体/枚举查找未实现；`String`/`&str` 按内容比较」；
   - 查找值分支 `if is_str_elem || is_string_elem`：期望 `&str`，`coerce_ref_string_to_str`（`&String`→`&str`），校验 `is_str_ref_like`。
2. `crates/l-codegen-llvm/src/emit.rs`：
   - 三个 helper 生成（`bsearches`/`contains`/`positions`）：`is_string`；`x_ty = if is_string { "{ i8*, i64 }" } else { ty }`；`xprep` 对 `&str`/`String` 都提取 `%x` 的 ptr/len（`{ i8*, i64 }`）；`cmp`：
     - `String` 元素：从 `%val`（`{ i8*, i64, i64 }`）取 ptr/len（字段 0/1），分别调 `@__man_str_eq`（contains/position）或 `@__man_str_cmp` + `slt/sgt`（bsearch）；
   - helper 签名 `(ptr %v, {ty} %x)` → `(ptr %v, {x_ty} %x)`（String 元素查找值是 `&str` 胖指针）；
   - 使用点扫描：`VecContains|VecPosition` 条件加 `|| String` → `need_eq`（`@__man_str_eq`）；`VecBinarySearch` 条件加 `|| String` → `need_str_cmp`（`@__man_str_cmp`）；
   - 三调用点：`x_ty` 为 `{ i8*, i64 }`（String 元素）或 `llvm_ty(elem)`，`call ... (ptr v, {x_ty} xv)`。
3. `crates/lanc/tests/checks.rs`：
   - `vec_bsearch_noncopy.man`（原 `Vec<String>`）→ `Vec<f64>`；`vec_find_string.man`（原 `Vec<String>` position）→ `Vec<f64>`；`vec_find_f64.man` 文案随「/`String`」更新；
   - 新增 `vec_search_string_run_and_gate`：`[bbbb,a,ccc,dd]` → `vec_sort` → `vec_contains(v,"ccc")=true`、`"zzz"=false`、`vec_position(v,"dd")=3`、`"a"=0`、`vec_binary_search(v,"bbbb")=1`、`"dd"=3`、`"zzz"=-1` → 输出 `true false 3 0 1 3 -1`；`Vec<f64>` 查找仍 `E-UNSUPPORTED`（文案含 `String`）。

## 3. 行为（实测）
- 输出 `true false 3 0 1 3 -1`（排序后 `a,bbbb,ccc,dd`；contains 内容相等、position 首匹配、binary_search 升序下标或 -1）。
- `Vec<f64>` 的 contains/position/binary_search → `E-UNSUPPORTED`（"`vec_contains`/`vec_position`/`vec_binary_search` 只支持整数/`bool`/`char`/`&str`/`String` 元素"）。
- 既有整数/`bool`/`char`/`&str` 查找、`vec_sort` 3 测试、`vec_` 系列 36 测试全过。

## 4. 测试与证据
- `cargo test -p lanc --test checks vec_`：**36 passed**；`checks` 403→**404**（1 ignored）；总测试 1784→**1785**（1789 tests / 6 ignored / cargo-passed 1783 / +2 rerun=1785）；bins 129；诊断码 102。
- `evidence -Update` → 129/1789/6/1783/1785；`-CheckOnly` OK（B2 `checks` 404/1 ignored 同步）；`clippy -p l-hir -p l-codegen-llvm --all-targets -- -D warnings` 通过。
- 全量门：**通过：`03:52:33–04:04:26`（713.3s ≈11.9min；exit 0；1785 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `acd0ab06..HEAD`（无他人提交）；**H3 8h 窗口约 06:02 到点（结果待 Lead/verify 复核；未复核不更新 E02/IR-24/29FI）**；committed crates 仅 `crates/l-hir`+`l-codegen-llvm`+`tests/checks.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R11 只跑 CI。
- CI：**R11（`dfa4fd7d`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 8h 窗口约 06:02 到点，结果待 Lead/verify 复核，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实）
- 查找值必须 `&str` 类（`&String` 隐式转；不能传 owned `String` 值）；`Vec<f64>`/结构体/枚举查找未支持；`vec_binary_search` 不校验有序前提；`Vec<String>` 的 `v[i]`/`for x in v`/`vec_get`/`vec_set` 仍未支持（owned 元素限制，需 `for x in &v`）；`vec_contains`/`vec_position` 线性首匹配；`alloc_usage` 未纳入；`String` 元素内容比较不处理非法 UTF-8（字符串本应合法）；GL-11c 余项（HashMap 非 i64 键/Entry、`vec_try_with_capacity`、`vec_iter`/`drain`、非 Copy extend、自定义迭代器、线程/锁/SMP、Drop trait、std/async/TLS 等）仍 OPEN；GAP-03/07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
