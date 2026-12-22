# GL-11c：`vec_binary_search(v, x) -> i64` 升序二分查找（B5-R18，2026-12-23 凌晨）

> 性质：**GL-11c（std）主线增量**；B5 批第 18 轮（夜间 20 轮内）。补齐 `vec_sort`/`vec_contains`/`vec_position` 链的最后一块二分查找：`vec_binary_search(v, x) -> i64`——在**升序** Vec 上二分（与 `vec_sort` 同序：整数按符号性、`char` 按码位、`&str` 按字节序；`bool` 按 false<true）；返回某匹配下标或 **-1**；只读、O(log n)、**不分配**；元素仅整数/`bool`/`char`/`&str`；未排序/重复元素：命中位置未定义（重复返回某匹配下标；未排序可能漏找）——文档写明、测试用 `vec_sort` 后查。
> 改动：`crates/l-hir/src/hir.rs`（`VecBuiltin::BinarySearch`）；`crates/l-hir/src/resolve.rs`（`vec_binary_search`）；`crates/l-hir/src/check.rs`（并入 Contains/Position 臂：返回 i64、元素种类/查找值校验同套；`&str` 元素按 `&str` 查找值）；`crates/l-mir/src/mir.rs`（`Rvalue::VecBinarySearch { vec, value, elem, ret }`）；`crates/l-mir/src/lower.rs`（降级）；`crates/l-codegen-llvm/src/emit.rs`（`bsearches` 收集；`need_str_cmp` 对 `&str` 元素；helper `@__man_vec_bsearch_{elem}`：lo/hi/mid 循环、`lt`→lo=mid+1、`gt`→hi=mid、相等→mid、lo>=hi→-1；Rvalue arm）；`crates/l-borrow/src/{check,move_check}.rs`（只读 Vec + 读查找值）；`crates/l-mir/src/{verify,dce,print}.rs`；`crates/lanc/tests/checks.rs`（新 `vec_binary_search_sorted_run`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 396→397）；测试 1764→**1765**（bins 129、ignored 6、cargo-passed 1763、门预期 1765）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：`vec_binary_search(v, x)`：`Vec<i64>`（含负数，`vec_sort` 后有符号序）、`Vec<u64>`（无符号序）、`Vec<char>`（码位序）、`Vec<&str>`（字节序）、`Vec<bool>`（手动升序 false,true）；命中返回下标；未找到 **-1**；空 Vec → -1；重复元素 → 某匹配下标；只读（不写 `v`、不分配）。
- **仍拒绝**：查找值类型不符（`vec_binary_search(v_i64, "x")` → `E-TYPE-MISMATCH`）；非 `Vec<T>` 首参；非支持元素（`Vec<String>`/浮点/结构体/枚举 → `E-UNSUPPORTED`「只支持整数/`bool`/`char`/`&str` 元素」）；元数（`E-CALL-ARITY`）；未排序输入不做检查（结果未定义；文档/测试用 `vec_sort` 先行）。
- 实现：helper（每元素）：`lo=0, hi=len`；`mid=(lo+hi)>>1`；载入 `v[mid]`；整数有符号 `slt/sgt`、无符号/`char`/`bool` `ult/ugt`、`&str` `@__man_str_cmp`（`<0`/`>0`）；`lt → lo=mid+1`；`gt → hi=mid`；相等 → 返回 `mid`；`lo>=hi` → -1。`need_str_cmp` 对 `&str` 元素置真（复用 `@__man_str_cmp` 定义条件）。只读：borrow `check_place_read(shared)` + `check_read_operand`；dce `mark_place_read`；verify 记操作数/返回类型；无分配效果（不进 `alloc_usage`）。
- 边界：`bool` 无 `vec_sort` 支持（`vec_sort` 仅整数/`char`/`&str`）→ `Vec<bool>` 二分需已升序（false,true）；`Vec<i8/i16/i32/i128`/无符号等按 `TyData::Int{signed}` 比较；浮点/`String`/结构体/枚举未支持；`vec_binary_search` 不检查有序性（O(log n) 前提）。

## 2. 验证
- 新 `vec_binary_search_sorted_run`（`checks.rs`）：`--run` **199**（711 % 256 = 202+199+209+99+1-1+2）——i64（202）、&str（199）、u64（209）、char（99）、bool（1）、空（-1）、重复（2）；负例 4：查找值类型/非 Vec/非支持元素/元数 → 对应诊断。
- 回归：`checks vec_*` 33/33（+新 test）；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1769** / ignored 6 / cargo-passed **1763** / 门预期 **1765**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 03:54:37–04:06:12`（694.8s ≈11.6min；exit 0；**1765 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `f4b1949e`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1765 = 门 1765 + 0**。
- CI/release：R16（`e7a03dd6`）release success（CI windows `manc` audit 测试失败一次）；**R17（`f4b1949e`）ci success（含 windows-latest）+ release success**（dev-latest=R17 提交；windows 测试全绿 → R16 的 `struct_pointer_reads_and_writes_the_same_memory` 失败记为**一次性 flake/未再现**，继续观察）；**R18（`44b5b402`）ci success（含 windows-latest 全绿）+ release success**（dev-latest=R18 提交；C 仍 b1d569b8 归档）；R19 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：`vec_binary_search_by` 自定义比较器/闭包；浮点/`String`/结构体/枚举二分；有序性运行时断言（不检查）；`Vec<bool>` 的 `vec_sort`；`vec_binary_search` 对 `&Vec` 首参（先绑 `r: &Vec` 可用 R13/R9 自动解引用？`Vec<T>` 地点接收者；`&Vec` 需 `*r`/局部；未专门测）；GAP-03/GL-11c 其余项（非 Copy extend、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait）仍开放；GL-11c 未关闭。
- 不声称 GL-11c/GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1765。
