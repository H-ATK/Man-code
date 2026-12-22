# GAP-03（P0）：unsized 胖指针共享重借用 `&mut [T]`→`&[T]` / `&mut str`→`&str`（B5-R14，2026-12-23 凌晨）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 14 轮（夜间 20 轮内）。承接 B5-R3/R4（`&mut T`→`&T` 共享重借用只做定大小 T；R4 门失败后把 `&mut [T]`→`&[T]`/`&mut str`→`&str` 排除，因为 `&*arg` 对胖指针地点 `ref _n.*` 的 len 语义会错；`mut_slice_shared_let` 保留为负例）。本轮补齐 unsized：**走与显式 `as` 相同的 Ref→Ref bitcast**（`ms as &[T]`/`mstr as &str` 既已可用；`{ptr,len}` 表示不变），不再走 `&*arg`。
> 改动：`crates/l-hir/src/check.rs`（`coerce_mut_ref_to_shared`：`want_inner` 为 `Slice`/`Str` 时改产出 `HirExprKind::Cast { expr, ty: target }`；`TraitObject` 仍不作隐式；`&mut String`→`&str` 仍由 `coerce_ref_string_to_str`）；`crates/lanc/tests/checks.rs`（新 `mut_ref_unsized_shared_reborrow`；R4 测试负例 `mut_slice_shared_let` → `mut_slice_shared_from_shared`（`&a[1..3]` 赋 `&mut [i64]` 仍拒）并更新 doc）；R4 证据 doc 边界同步；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 392→393）；测试 1760→**1761**（bins 129、ignored 6、cargo-passed 1759、门预期 1761）；诊断码 102 不变；lowering 未改（复用既有 `Cast` Ref→Ref bitcast 路径）。

## 1. 语义（新支持/仍拒绝）
- **允许**：`let s: &[i64] = ms`（`ms: &mut [i64]`）、`let s3: &[i64] = &mut q[1..3]`（`&mut` 切片 rvalue）、实参 `sum(ms)`/`sum(&mut q[0..2])`、`let s2: &[i64] = match true { true => ms, _ => s }`、赋值 `t = ms`；`&mut str`→`&str`：`let ts: &str = mstr`、实参 `eq(mstr)`、赋值 `t2 = mstr`；`ms` 经共享视图读后仍可读（`s[0]`/`ms[0]`）；`&mut [T]`→`&[T]` 与 `&mut str`→`&str` 是**共享重借用**（目标可变性 false；`&mut T`→`&mut T` 同型不属本项）。
- **仍拒绝**（E-TYPE-MISMATCH）：目标元素/类型不符（`let s: &[i32] = ms`；`let t: &str = ms`；赋值 `t = ms` 到 `&[i32]`）；反向共享→可变（`let s: &mut [i64] = &a[1..3]`）；`&mut dyn Trait`→`&dyn Trait` 仍不作隐式（保持旧边界）；`&mut String`→`&str` 不由本项（既有 `coerce_ref_string_to_str`）。
- 实现：`coerce_mut_ref_to_shared`：`want = &T`（mutable:false），`actual = &mut T`（mutable:true），`actual_inner == want_inner`；若 `want_inner` 是 `Slice(_)`/`Str` → 把 `arg` 替换为 `Cast { expr: 原 arg, ty: want }`（`ty = want`），与显式 `as` 完全同形；`TraitObject` 返回 false；其余定大小 T 仍 `&*arg`（`Unary{Ref, Unary{Deref, arg}}`）。lowering 未改：`Cast` Ref→Ref 为 bitcast（`&mut [T]`/`&[T]` 同为 `{ptr,len}`；`&mut str`/`&str` 同为 `{ptr,len}`）。
- 边界（如实）：Cast bitcast 不新建借用事实（与显式 `as` 现状一致）——共享视图与 `&mut` 原引用的别名/写穿冲突语义仍由既有借用事实/`mut_slice_views` 测试覆盖；未新增"重借用借据"模型（Rust 式 reborrow loan 仍属后续）。

## 2. 验证
- 新 `mut_ref_unsized_shared_reborrow`（`checks.rs`）：`--run` **20** = 3+3+1+2+5+3+1+1+1（let/实参/match/赋值/`&mut q[1..3]`/`sum(&mut q[0..2])`、`&mut str` let/实参/赋值）；负例 3：元素不符/`&mut [i64]`→`&str`/赋值不符 → `E-TYPE-MISMATCH` + 对应位置文案。
- 回归：R4 `mut_slice_views_run_and_borrow` 1/1（新负例 `mut_slice_shared_from_shared` 通过；`&mut [T]` 切片/写穿/借用冲突全过）；`checks slice_*` 17/17；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1765** / ignored 6 / cargo-passed **1759** / 门预期 **1761**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 02:46:18–02:57:37`（678.9s ≈11.3min；exit 0；**1761 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `c5af9bd4`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1761 = 门 1761 + 0**。
- CI/release：R12（`7e0e9685`）ci/release success；**R13（`c5af9bd4`）ci success + release success**（dev-latest=R13 提交；C 仍 b1d569b8 归档）；**R14（`fdbc690a`）ci success + release success**（dev-latest=R14 提交；C 仍 b1d569b8 归档）；R15 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：`&mut dyn Trait`→`&dyn Trait` 隐式；重借用"借据"模型（Cast 不建新 loan，与显式 `as` 同）；`&mut [T]`→`&[T]` 后经共享视图与 `&mut` 写入的细粒度冲突测试（`mut_slice_views` 覆盖现有借用事实）；`if` 分支；元组/字段；GAP-03 其余项（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`）仍开放；GAP-03 未关闭。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1761。
