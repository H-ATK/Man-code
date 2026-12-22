# GAP-03（P0）非 Copy 元素切片视图：`&v[a..b]`/`&mut v[a..b]`/`&a[..]`/`&[S]` 再切（B5-R6，2026-12-22 夜）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 6 轮（夜间 20 轮内）。承接 B5-R5（`Vec<S>` 非 Copy 元素地点访问）——切片视图 `&[S]`/`&mut [S]` **不搬元素**，放开非 Copy 元素（旧「仅 Copy 元素」限制：`vec_slice_noncopy`/`arr_slice_noncopy`/`slice_slice_noncopy` 三负例改判正例）。
> 改动：`crates/l-hir/src/check.rs`（Slice 臂去 `!element_copyable` 拒绝 + 注释；其余逻辑不动）；`crates/lanc/tests/checks.rs`（新 `noncopy_slice_views_run_and_borrow`；3 处旧负例改判正例）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 末行 `checks` 385→386，旧约定）；测试 1753→**1754**（bins 129、ignored 6、cargo-passed 1752、门预期 1754）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：`let s: &[S] = &v[0..2]`、`let ms: &mut [S] = &mut v[0..2]`（写穿：`ms[0].n = 11`、`ms[1].bump()` 改回 `v`）、`&arr[0..2]`（`[S; N]`）、`&[S]` 再切（`xs[0..1]`）、`s.len`、`s[0].n`（Copy 字段）、`s[0].get()`（`&self` 方法）、`&s[0]`、`(&s[0].t) as &str`、`for x in s`（`s: &[S]` 借用遍历 → `x: &S`）；视图借用落在基 `v`/`arr`/`&[T]` 上（活着时 `vec_push(v)`/写基 → `E-BORROW-CONFLICT`）。
- **仍拒绝**：元素按值搬出 `let x: S = s[0]` → `E-MOVE-OUT-OF-REF`；搬 owned 字段 `let t: String = s[0].t` → `E-MOVE-OUT-OF-REF`；值遍历 `for x in v`（非 Copy 元素复制）→ `E-UNSUPPORTED`（用 `for x in s`/`for x in &v` 借用遍历）；共享视图写字段 `s[0].n = 1` → `E-ASSIGN-IMMUTABLE`（`不能通过 &T 写`）；视图活时 `vec_push(v)` → `E-BORROW-CONFLICT`（`&v` 借用）。
- 实现：`h-ir/check.rs` Slice 臂：去掉 `if !element_copyable { E-UNSUPPORTED }`（视图不搬元素；move/borrow 检查在 MIR 上通用：元素地点含 `Deref` → owned 搬出被 `derefs_borrowed_place` 拒；`&v` 借用事实覆盖切片/视图）。ForEach 规则不变：值遍历仍仅 Copy；`&[T]`/`&mut [T]` 遍历非 Copy → `&T`/`&mut T`。

## 2. 测试
- 新 `noncopy_slice_views_run_and_borrow`（`checks.rs`）：`--run` **50** = len 2 + `s[0].get()` 5 + `s[1].n` 7 + `sum_slice` 12 + `ab` 2 + 写穿后 11+8=19 + 数组切片 1+2=3；负例 5：元素搬出/owned 字段搬出（`E-MOVE-OUT-OF-REF`）、值 for-in（`E-UNSUPPORTED`+不是 Copy）、视图+`vec_push` 冲突（`E-BORROW-CONFLICT`+`v`）、共享视图写（`E-ASSIGN-IMMUTABLE`+不能通过 `&T` 写）。
- 改判正例：`vec_slice_runs_borrows_and_traps` 的 `vec_slice_noncopy`（`Vec<String>` 切片）、`array_and_slice_slicing` 的 `arr_slice_noncopy`（`[String;2]`）/`slice_slice_noncopy`（`&[String]` 再切）→ `--check` 通过（旧断言 E-UNSUPPORTED 移除）。
- 回归：`checks slice_*` 16/16；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 = 63/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。

## 3. 验证
- `evidence-counts -Update` → bins 129 / tests **1758** / ignored 6 / cargo-passed **1752** / 门预期 **1754**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **门尝试 1（失败；`00:02:22–00:10:57`，exit 1，514.6s）**：两处——
  1. `cargo clippy`：新测试插入位置把旧测试的 `#[test]` 挤到新测试 doc 前 → `duplicated attribute` + `array_and_slice_slicing is never used`（dead_code）；修：新测试块移到 `array_and_slice_slicing` 文档块之前（新 doc+`#[test]`+fn，再旧 doc+`#[test]`+fn）；复跑 clippy 0。
  2. `enum_elements.rs::owned_elements_are_still_rejected`：旧负例 `slice_vec_string.man`（`Vec<String>` 切片应报 `切片基的元素不是 Copy`）现在通过（B5-R6 改判）；修：从该负例集移除 `slice_vec_string`（保留 `index_vec_string`/`index_vec_bad_enum`/`for_each_vec_string`/`vec_get_struct_string`/`index_vec_vec`/`retain_enum_with_string`），并在该测试/模块注释记录 B5-R6 边界；复跑该 test 1/1。
- **全量门（含 QEMU 8/8）尝试 2（通过）`2026-12-23 00:11:39–00:23:35`（716.5s ≈11.9min；exit 0；**1754 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD `5528a7b7`→`f821d5a6`（Lead docs：post-C 实验；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1754 = 门 1754 + 0**。
- CI/release：R4（`5c7dcd92`）ci/release success；**R5（`5528a7b7`）ci success + release success**（dev-latest=R5 提交；C 仍 b1d569b8 归档）；**R6（`e35b22e2`）ci success + release success**（dev-latest=R6 提交；C 仍 b1d569b8 归档）；R7 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 4. 边界/后续
- （B5-R7 更新）非 Copy 元素**整体写** `v[i] = S(...)` 已允许（旧值 Drop-place 析构）；未做：、`Vec<S>` 值搬出/解构、`vec_get`/`vec_remove` 之外的迭代消费、切片视图与 `v[i]` 交互细节（`s[i].method()` 已覆盖 `s[0].get()`；`&mut` 视图方法已覆盖 `ms[1].bump()`）；`&mut [S]` 经方法改字段后跨元素等边界未逐一验；GAP-03 其余项（FnOnce、`&mut` match/if-let、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`、unsized 重借用）仍开放；GAP-03 未关闭。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1754。
