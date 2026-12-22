# GAP-25（P0）move/borrow 检查「平凡函数」快路径（B5-R8，2026-12-23 凌晨）

> 性质：**GAP-25（P0 编译器正确性/性能）主线增量**；B5 批第 8 轮（夜间 20 轮内）。readall 40k（全 i64 标量）仍耗：parse ~0.18、resolve 0.35–0.36、check +0.05、lower +0.16、verify1 +0.13、**borrow +0.043、moves +0.128**、dce +0.03。本轮定位 **borrow + moves（≈0.17s）**：全 i64 函数没有任何 owned/引用/指针/容器/闭包/能力 → `MOVE_OUT_OF_REF`/`USE_AFTER_MOVE`/`DOUBLE_DROP`/`E-BORROW-CONFLICT` 均不可能发生，仍做完整数据流（borrow：facts/pass_edges/NLL 活跃性 BTreeSet；move：DAG 拓扑 + 每块 `HashSet<MoveKey>` transfer）。
> 改动：`crates/l-borrow/src/move_check.rs`（`is_trivial_ty` + `check_fn` 快路径）、`crates/l-borrow/src/check.rs`（`check_fn` 快路径）；无测试增删（测试仍 1755）；诊断码 102 不变；MIR 不变（检查器只产诊断、不改 MIR）。

## 1. 实现
- `is_trivial_ty(types, ty, depth)`（`move_check.rs`，`pub(crate)`）：`needs_drop` 为真 → false；仅 `Int/Float/Bool/Char/Unit/Never/Fn` 与递归全平凡的 `Array/Tuple/Struct/Enum` 为 true；`Ref/Ptr/Box/Slice/Str/Format/Cap/Shared/Atomic/Volatile/Mmio/UserPtr/UserSlice/TraitObject/DynFnObject/Closure` 等一律 false（深度上限 32，环保守 false）。结构体按 `struct_def.fields`、枚举按全部变体字段递归。
- `move_check::check_fn` 入口：`f.locals` 全平凡 && `f.params` 全平凡 && `f.ret` 平凡 → 直接 `return`（不建 flag 表、不跑 DAG/两遍 transfer、不产诊断）；否则走原完整检查。
- `check::check_fn` 入口：同一判定 → 直接 `return`（不建 facts/pass_edges/NLL 活跃性）；否则走原完整检查。
- 为什么安全：① 平凡函数内所有局部/参数/返回类型都不含 owned 值（`needs_drop=false`）——move 检查 3 类诊断均需 owned 值或引用/解引用/析构；② 不含 `Ref`/`Ptr`/`Box`/`Slice`/`Str`/`Cap`/`Shared`/闭包/用户地址等——`Rvalue::Ref` 结果必落 `Ref` 型局部（已被排除），无借用事实可建 → 借用冲突不可能；③ `Fn` 指针本身不产生解引用/借用（被调函数体各自检查；返回 owned 时调用方局部必为 owned → 整函数不平凡）；④ `Cap/Shared/Closure` 等 `needs_drop` 或类型分支为 false → 不跳过。
- 边界（如实）：这是**保守充分条件**的快速路径，不是完整"无 move/borrow 风险"分析；含任何 owned/引用/指针/容器/闭包/能力/原子/设备/共享/特型的函数照旧完整检查；未做 borrow/move 数据流本身的数据结构优化。

## 2. 验证（readall 40k，`MAN_PHASE_TIME=1`，同机同探针 3 次）
| 阶段（累计） | R7 树（00:41 测，3 次） | 本轮（3 次） | 段变化 |
|---|---|---|---|
| resolve | 0.353–0.366 | 0.354–0.375 | 噪声 |
| check | 0.405–0.418 | 0.408–0.430 | 噪声 |
| lower | 0.560–0.581 | 0.566–0.596 | 噪声 |
| verify1 | 0.691–0.712 | 0.697–0.728 | 噪声 |
| **borrow** | 0.738–0.755 | **0.698–0.730** | 段 ≈0.042 → ≈0.001（跳过） |
| **moves** | 0.865–0.883 | **0.700–0.731** | 段 ≈0.128 → ≈0.002（跳过） |
| dce | 0.895–0.912 | 0.728–0.765 | dce 段 ≈0.03 不变 |
| verify2（总） | 0.896–0.913 | **0.729–0.766** | **−0.18s ≈ −20%** |
- 回归：`cargo test -p l-borrow` 全过；`lanc` 的 `borrow_soundness`(44)/`method_receiver`(9)/`box_heap`(7)/`move_borrow`(3)/`ref_container_borrow`(4)/`for_borrow`(2)/`closure_owned_capture`(2) 等全过；全量门覆盖全部 1755 测试 + conformance + H1 + QEMU 8/8。
- 诚实边界：readall 为合成最坏例（40k `let`+`+=`），非真实应用负载；未做端到端 `-O2` 编译时间对比（本轮只看 `--emit-mir` 阶段）；MIR 由 lower 产生、move/borrow 只产诊断 → MIR 输出不变（未做 base binary 逐字节 A/B；由构造与全量回归保证）；readall 仍非"快"（剩余 parse/resolve/lower/verify1 为主）。

## 3. 门/证据
- **门尝试 1（失败；`00:46:06–00:59:21`，exit 1，795s）**：仅 `cargo fmt --check` 失败（`is_trivial_ty`/快路径代码未 rustfmt 格式化；其余全过：clippy 0、1755/0/6/146、manual 26/26、QEMU 8/8、docs/evidence OK）；修：`cargo fmt`（仅格式；diff 仍 +67/−1 行）→ `cargo fmt --check` 0、`cargo clippy -D warnings` 0。
- **全量门（含 QEMU 8/8）尝试 2（通过）`2026-12-23 00:59:39–01:13:16`（816.9s ≈13.6min；exit 0；**1755 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=1 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `b86368b9`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1755 = 门 1755 + 0**。
- 测试数不变 1755（bins 129/ignored 6/cargo-passed 1753/门预期 1755）；`evidence-counts -CheckOnly` OK。
- CI/release：R6（`e35b22e2`）ci/release success；**R7（`b86368b9`）ci success + release success**（dev-latest=R7 提交；C 仍 b1d569b8 归档）；**R8（`0efafc14`）ci success + release success**（dev-latest=R8 提交；C 仍 b1d569b8 归档）；R9 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。
