# GAP-03（P0）`Vec<S>` 非 Copy 元素的地点的访问：`&v[i]`/`&mut v[i]`/字段/方法/嵌套下标（B5-R5，2026-12-22 夜）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 5 轮（夜间 20 轮内）。承接 `Vec<S>` 非 Copy 元素下标长期 `E-UNSUPPORTED`（`v[i]` 值读取会与 Vec 析构双 free）——本轮放开**地点上下文**（借用/字段/方法/嵌套）而**保持值位置/整体赋元素拒绝**。
> 改动：`crates/l-hir/src/check.rs`（`place_ctx` 字段 + `infer_place` + Index 非 Copy 分支放行 + Unary Ref/RefMut、Field 基、MethodCall 接收者、Index 基改 `infer_place`）；`crates/lanc/tests/checks.rs`（新 `vec_noncopy_place_access_runs_and_borrows`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 末行 `checks` 计数 384→385，旧约定：B2 台账末行逐二进制声明随 `checks` 增长更新）；测试 1752→**1753**（bins 129、ignored 6、cargo-passed 1751、门预期 1753）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许（地点上下文）**：`let r: &S = &v[0]`、`let m: &mut S = &mut v[0]`、Copy 字段读 `v[0].n` / `r.n`、`&mut v[0].n`（写回）、`&v[0].t`（owned 字段借用：`(&v[0].t) as &str` → `s.len`）、`&self`/`&mut self` 方法 `v[1].get()`/`v[0].bump()`、嵌套 `Vec<Vec<i64>>` 的 `vv[0][1]` 读与 `&vv[0][0]` 借用（内层容器不搬出，经地点链读/借）。
- **仍拒绝**：`let x = v[0]`（非 Copy 值搬出）→ `E-UNSUPPORTED`（值位置）；`let t: String = v[0].t`（搬 owned 字段）→ `E-MOVE-OUT-OF-REF`；~~整体赋元素 `v[0] = S(...)` → `E-UNSUPPORTED`~~（**B5-R7 起允许**，旧值 Drop-place 析构）；`&mut v[0]` 活时 `vec_push(v)` → `E-BORROW-CONFLICT`（元素借用按 `v.ptr.*[…]` 跟踪，防 realloc 悬垂）。
- 实现要点：checker 加 `place_ctx: bool` + `infer_place()`（保存/置位/恢复）；`Vec<S>` 非 Copy 分支：`element_copyable || self.place_ctx` 才放行；调用点：`&`/`&mut` 操作数、字段基、方法接收者、下标基（`v[i][j]`）、嵌套；**赋值左边**仍用普通 `infer`（`v[0] = S` 保持拒绝）。lowering **未改**——`try_place` 已有 Vec 元素地点（`ptr → Deref → Index` + 运行期边界检查），非 Copy 元素布局步长已由 `layout_of` 给出；move/borrow/DCE 按 MIR 地点通用（owned 字段读出含 Deref → `E-MOVE-OUT-OF-REF`；元素借用与 `vec_push` 冲突）。

## 2. 测试（`checks.rs` 新 `vec_noncopy_place_access_runs_and_borrows`）
- 正例 `--run` 47 = `a`5 + `c`7 + `d`5 + `e`10（`m.n=9` 后 `v[0].bump()`）+ `tl`2（`(&v[0].t) as &str` 的 `s.len`）+ `f`11（`&mut v[0].n` 写）+ `nested_vec()`7（3+4）；覆盖上述全部允许形态。
- 负例 4：值搬出 `E-UNSUPPORTED`、owned 字段搬出 `E-MOVE-OUT-OF-REF`、整体赋值 `E-UNSUPPORTED`、`vec_push` 冲突 `E-BORROW-CONFLICT`（含 `` `v` ``）。
- 回归：`checks vec_*` 28/28；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 = 63/0；`l-hir`/`l-mir`/`l-borrow` 单测过（gate 覆盖）。

## 3. 验证
- `evidence-counts -Update` → bins 129 / tests **1757** / ignored 6 / cargo-passed **1751** / 门预期 **1753**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新后）。
- **全量门（含 QEMU 8/8）`2026-12-22 23:43:30–23:56:16`（765.7s ≈12.8min；exit 0；**1753 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD `5c7dcd92`→`c136554f`（Lead/verify/repair docs：night 收口、repair 481、verify 期次；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动；仅 `scripts/install-verify-artifacts.ps1`/`verify-evidence-regen-plan.ps1` 被 verify 改动，均非门内脚本）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1753 = 门 1753 + 0**。
- CI/release：R3（`bed8fdb6`）ci/release success；**R4（`5c7dcd92`）ci/release success**（dev-latest=R4 提交；C 仍 b1d569b8 归档）；**R5（`5528a7b7`）ci success + release success**（dev-latest=R5 提交；C 仍 b1d569b8 归档）；R6 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 4. 边界/后续
- （B5-R7 更新）非 Copy 元素**整体写** `v[0] = S(...)`/`v[i] = S(...)` 已允许（旧值 Drop-place 析构，见 R7 证据）；其余未做：、`v[i]` 值搬出（`vec_get`/`vec_remove` 仍路径）、`Vec<S>` 下标作为 `vec_push` 参数/`let (a,b) = v[0]`（非 Copy 解构）等；借用跟踪边界沿用现有；`Vec<S>` 切片 `v[a..b]` 非 Copy 元素切片仍按旧边界（`&[S]` 切片视图）——未专门验证，不宣称；GAP-03 其余项（FnOnce、`&mut` match/if-let、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`、unsized 重借用）仍开放；GAP-03 未关闭。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1753。
