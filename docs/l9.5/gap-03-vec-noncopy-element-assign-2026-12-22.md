# GAP-03（P0）`Vec<S>` 非 Copy 元素整体写/字段写 + 旧值析构（B5-R7，2026-12-23 凌晨）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 7 轮（夜间 20 轮内）。承接 B5-R5/R6——`Vec<S>` 非 Copy 元素的**写**：`v[0] = S(...)`、`v[i] = S(...)`（动态下标）、`v[0].n = 10`、`v[0].t = string_from(...)`、循环内 `v[1] = S(...)` 每轮覆盖；旧值由 lowering `drop_old_for_assign` 通用 Drop-place 析构（MIR `drop(_1.ptr.*[…])` / `drop(_1.ptr.*[…].t)`）。
> 改动：`crates/l-hir/src/check.rs`（`HirStmt::Assign`：`place_ty = infer_place(place)`，1 行）；`crates/lanc/tests/checks.rs`（新 `vec_noncopy_element_assign_drops_old`；R5 测试整体写负例改判正例）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 386→387）；测试 1754→**1755**（bins 129、ignored 6、cargo-passed 1753、门预期 1755）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：`v[0] = S(...)`、`v[i] = S(...)`（动态 index；运行时边界检查 + 旧元素 Drop-place）、`v[0].n = 10`、`v[0].t = string_from("hello")`（旧 String Drop）、循环内覆盖（每轮旧值 Drop）；`vec_set` 等既有路径不变。
- **旧值语义**： lowering Assign 对 owned 目标走 `target_needs_drop` 分支：RHS 先落临时 → `drop_old_for_assign(target)`（Vec 元素 place 退化为通用 `Statement::Drop { place }`，按运行时地址析构旧元素/旧字段；无静态 flag 需要——Vec 元素恒已初始化且边界已查）→ 写回；MIR 实测 `drop(_1.ptr.*[_10 x 32])`、`drop(_1.ptr.*[…].t)`、循环内 `drop(_1.ptr.*[_32 x 32])`。
- **仍拒绝**：非 Copy 值搬出（`v[0] = v[1]`、`v[0] = v[0]` → RHS 仍值上下文 → `E-UNSUPPORTED`「不是 Copy」；用 `vec_remove`/`vec_set`/`mem_replace`）；共享借用活时整体赋/字段写 → `E-BORROW-CONFLICT`（`无法写入 v.ptr.*[…]`；整体赋另有 `无法析构`）；类型不符（`v[0] = 5i64` → `E-TYPE-MISMATCH`「赋值的右值」）；不可变 Vec（`E-ASSIGN-IMMUTABLE`）；`let x = v[0]` 值搬出/`let t: String = v[0].t` 仍拒绝（R5 边界）。

## 2. 实现
- `l-hir/src/check.rs`：Assign 左边 `self.infer(place, None)` → `self.infer_place(place)`（赋值左边属地点上下文；RHS 仍 `self.infer(value, place_ty)` 普通值上下文 → 搬出被 R5 的 `place_ctx` 规则拒；`place_ctx` 在 `infer_place` 返回后恢复 → RHS 不受影响）。
- lowering **未改**（`try_place` 已有 Vec 元素地点 + 边界检查；`drop_old_for_assign` 通用 Drop-place 路径已支持任意 place；`emit` Drop 用 `place_addr`）。
- 测试：`checks.rs` 新 `vec_noncopy_element_assign_drops_old`（`--run` 21 + MIR `drop(_1.ptr.*[` ≥4 + `.t)` + 6 负例）；R5 测试 ③ 整体写负例 → 正例（`#[panic_handler]` 头 + `--check` 通过）；R5 测试 doc 更新（整体写 R7 起允许）。

## 3. 验证
- 定向：新 test 1/1；`checks vec_noncopy` 2/2；`checks vec_*` 预期 29/29（gate）；borrow/method/box 63/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1759** / ignored 6 / cargo-passed **1753** / 门预期 **1755**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 00:28:33–00:40:19`（706.7s ≈11.8min；exit 0；**1755 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD `e35b22e2`→`e9dacce0`（Lead docs：晨间摘要/C+1 runbook/B5-R6 收口；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1755 = 门 1755 + 0**。
- CI/release：R5（`5528a7b7`）ci/release success；**R6（`e35b22e2`）ci success + release success**（dev-latest=R6 提交；C 仍 b1d569b8 归档）；**R7（`b86368b9`）ci success + release success**（dev-latest=R7 提交；C 仍 b1d569b8 归档）；R8 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 4. 边界/后续
- 未做：`v[i] = v[j]`/`v[i] = v[i]`（同 Vec 非 Copy 搬出/自赋值；RHS 值上下文拒绝——如需要可做 `mem_replace`/`vec_set` 语义或专门的元素交换）；`v[i]` 值搬出/解构（R5 边界）；`vec_get` 返回非 Copy；GAP-03 其余项（FnOnce、`&mut` match/if-let、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`、unsized 重借用）仍开放；GAP-03 未关闭。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1755。
