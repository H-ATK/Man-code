# GAP-03（P0）`&mut T` → `&T` 共享重借用到 `let`/赋值/数组元素（B5-R4，2026-12-22 夜）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 4 轮（夜间 20 轮内）。承接 B5-R3（实参位置共享重借用）——把同一 `coerce_mut_ref_to_shared` 扩到 `let` 初值、赋值（含字段赋值）、数组字面量元素；`&T`→`&mut T` 仍拒绝；返回位置不适用（GAP-01：v1 函数不能返回引用，`ty_contains_ref` 拒绝）。
> 改动：`crates/l-hir/src/check.rs`（Let/Assign/ArrayLit 三处调用 + helper 文档）、`crates/lanc/tests/method_receiver.rs`（m6 改反向负例 + 新正例 `mut_ref_reborrows_at_let_and_assign`）；测试 1751→**1752**（bins 129、ignored 6、cargo-passed 1750、门预期 1752）；诊断码 102 不变。

## 1. 语义（新支持）
- `let q: &T = r`（`r: &mut T`）→ 共享重借用（HIR `&*r` → MIR `ref _n.*`）；之后 `r` 仍可使用（如 `r.bump()`——q 的共享借用随最后使用结束，NLL 边界现状）；
- `q = r`（`q: &T`、`r: &mut T`；含字段赋值 `h.p = r`）→ 共享重借用；
- 数组字面量 `[r, r]` → `[&T; 2]`（元素类型由期望数组类型给定）→ 共享重借用；
- **仍拒绝**：`&T`→`&mut T`（`let m: &mut C = q` → `E-TYPE-MISMATCH`「`m` 的初始值需要 `&mut C`，却得到 `&C`」，m6 改反向负例）；返回引用本身被 GAP-01 拒绝（与 `let`/赋值无关）；`&mut T` 与活跃 `&mut` 借用并存仍按借用规则报错。
- **（B5-R14 更新：unsized `&mut [T]`→`&[T]`/`&mut str`→`&str` 共享重借用已支持——改走 Cast bitcast，与显式 `as` 同形，不走 `&*`；`mut_slice_shared_let` 负例已改判/替换，见 `gap-03-mut-ref-unsized-shared-reborrow-2026-12-23.md`）**
- **unsized 排除（门失败后修）**：`coerce_mut_ref_to_shared` 只对**定大小** inner 生效；`&mut [T]`→`&[T]`、`&mut str`→`&str`、`&mut dyn Trait`→`&dyn Trait` **不做**——`&*` 对胖指针地点（`ref _3.*`，`_3: &mut [i64]`）的 len 语义有误（实测 `let s: &[i64] = &mut a[1..4]` 得到 `s.len=1` 而非 3 → 退出码错），仍保持旧 `E-TYPE-MISMATCH`。`checks.rs::mut_slice_views_run_and_borrow` 的 `mut_slice_shared_let` 负例保留（仅文档/注释更新）；`&mut String`→`&str` 由既有 `coerce_ref_string_to_str` 处理，不受影响。

## 2. 实现
- `l-hir/src/check.rs`：
  - `HirStmt::Let`：infer 后若 `declared=Some(d)` 且 `coerce_mut_ref_to_shared(init, d)` → `actual=Some(d)`（`actual` 改 `mut`）；
  - `HirStmt::Assign`：`place_ty=Some(pt)` 时对 `value` 强转 → `value_ty=Some(pt)`（在 `forbid_cap_copy`/`expect` 前）；
  - `HirExprKind::ArrayLit`：期望数组元素类型 `want_elem` 循环内加 `coerce_mut_ref_to_shared(e, want_elem)`；
  - helper 注释范围更新（实参/R3 + let/赋值/数组元素/R4；返回不适用）。
- 测试（`method_receiver.rs`）：模块文档 R4 段；m6 改 `let m: &mut C = q`；新正例 `mut_ref_reborrows_at_let_and_assign`（`--run` 39 = let_case 13 + assign_case 8 + array_case 18；`--emit-mir` 断言 `ref _`+`.*`）。

## 3. 验证
- 定向：`method_receiver` **9/9**（原 8 + 新 1）；6 个 borrow/method/box 二进制 **72/0**（44+7+7+9+3+2）；`l-hir`/`l-mir`/`l-borrow` 单测全过；手动探针：`--run` 39（let/assign/array）、反向 let 负例 E-TYPE-MISMATCH。
- `evidence-counts -Update` → bins 129 / tests **1756** / ignored 6 / cargo-passed **1750** / 门预期 **1752**；`-CheckOnly` OK（31 处声明）。
- **全量门（含 QEMU 8/8）尝试 1（失败，抓到真 bug）**：`2026-12-22 23:14:54–23:19:50`（295.4s；exit 1；`checks::mut_slice_views_run_and_borrow` 失败：`mut_slice_shared_let.man 应报错`）——根因：共享重借用扩到 `&mut [T]`→`&[T]` 时，MIR `ref _3.*`（`_3: &mut [i64]` 胖指针地点）len 语义错（`let s: &[i64] = &mut a[1..4]` 得 `s.len=1` 而非 3）；修：`coerce_mut_ref_to_shared` **排除 unsized inner**（`TyData::Slice/Str/TraitObject`），恢复 `mut_slice_shared_let` 负例并保留（`checks.rs` 仅注释更新）；复测该 test 1/1 + `method_receiver` 9/9。
- **全量门（含 QEMU 8/8）尝试 2（通过）`2026-12-22 23:21:21–23:35:11`（830.2s ≈13.8min；exit 0；**1752 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=1 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD `bed8fdb6`→`fbc73002`（Lead docs：repair task-20 Linux SBOM 修复待门后提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1752 = 门 1752 + 0**。
- CI/release：R3（`bed8fdb6`）ci/release success；**R4（`5c7d92`）ci/release success**（dev-latest=R4 提交；候选 C 仍 `b1d569b8` 且归档）；R5 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 4. 边界/后续
- GAP-03 仍开放：FnOnce、`&mut` match/if-let 绑定、`*r` 引用 T、自定义迭代器、方法 auto-mutation 余项、线程/锁/SMP/litmus、泛型 move/Vec 元素级 move、Drop trait、流敏感、`Shared` 引用 T；元组字面量/`return`（GAP-01 不可返回引用）等位置未做；GAP-03 未关闭。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1752。
