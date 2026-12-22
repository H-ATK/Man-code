# GAP-03（P0）任意层 `Ref`/`Box` 接收者链方法自动解引用（B5-R2，2026-12-22 晚）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 2 轮（用户 22:05 “继续…重开40轮”）。承接 B3-R13（`&mut T` 上调 `&self` 重借用、`r.byval()` 取 `*r`）、B3-R21（`Box` 自动解引用方法调用：一层 `Ref` + 任意层 `Box`）——其明确边界「嵌套 `&mut &mut T` 仍 `E-METHOD-NOT-FOUND`」（`method_receiver.rs` 注释/测试 m4、b4）本轮补齐。
> 改动：`crates/l-hir/src/check.rs`（check 逐层剥 `Ref`/`Box` 找 impl；`&mut self` 共享层检查沿链）、`crates/l-mir/src/lower.rs`（deref_chain 任意层 `Ref`/`Box` 直到 `self_ty`）、`crates/lanc/tests/method_receiver.rs`（m4/b4 边界改判 + 新正例 `nested_ref_methods_auto_deref`）；测试 1749→**1750**（bins 129、ignored 6、cargo-passed 1748、门预期 1750）；诊断码 102 不变。

## 1. 语义（新支持）
- 接收者表达式类型可经**任意层** `Ref`/`Box` 链到达方法 impl 的 self 类型：
  - `rr: &mut &mut C` → `rr.bump()`（`&mut self`，MIR 连续 Deref：`ref mut _n.*.*`）、`rr.get()`（`&self`）；
  - `qq: & &C` → `qq.get()`（`&self`）；
  - `rbb: &mut &mut Box<C>` → `rbb.bump()`；`rb: &mut Box<C>` → `rb.get()`；
  - `rq: &mut &C` → `rq.get()`（`&self` 允许）；`rq.inc()`（`&mut self`）→ **`E-TYPE-MISMATCH`「不能通过 `&T` 调用 `&mut self` 方法」**（共享层在引用链内也拒绝）。
- 与显式 `(**r).m()` 同形（MIR 连续 `Projection::Deref` + `Rvalue::Ref`/`Copy`）；按值 `self` 经引用链仍由 move_check 拒绝 owned（`E-MOVE-OUT-OF-REF`）；`&mut &mut C` 非 `let mut` 局部可经 `&mut` 写（与 `*r = …` 规则一致；`place_mutability` 局部 `&mut …` → Yes）。
- 未改：`&T` 调 `&mut self` 仍拒绝；`&mut T` 实参→`&T` 形参不隐式强转（仍 `E-TYPE-MISMATCH`；边界测试 m5 保留）；`&mut &mut T` 整值边界；`FnOnce`/`&mut` match/if-let/`*r` 引用 T/自定义迭代器/线程锁 SMP 等 GAP-03 余项仍开放。

## 2. 实现
- `l-hir/src/check.rs`（方法调用）：`find_method(recv_ty)` 未命中时 **loop** 逐层剥 `TyData::Ref{inner}`/`TyData::Box(inner)` 并 `find_method(probe)`；命中则 `dispatch_ty=probe`，未命中保持原接收者类型（诊断显示用户写的类型）。`&mut self` 接收者检查：`recv_ty != m.recv_ty` 时沿 `Ref`/`Box` 链扫描**任意层** `Ref{mutable:false}` → 报「不能通过 `&T` 调用」；否则按 `place_mutability(recv)`（`&mut …` 局部 = Yes；`Box` 非 `let mut` → 「要求接收者可写」保留）。
- `l-mir/src/lower.rs`（静态方法调用）：`already = recv.ty == Some(recv_ty)` 时直接传值；否则从 `recv.ty` 沿 `Ref`/`Box` **逐层** push 到 `self_ty`（`m.recv_ty` 去一层 `&`/`&mut` 或按值），得 `deref_chain`+`chain_has_ref`/`chain_has_box`；再按 receiver（Ref/RefMut/Value）取 `Rvalue::Ref { place: deref 链 }` 或 `Operand::Copy/Move(place)`；`already` 且 Value+needs_drop 时标 moved（原逻辑保留）。
- 测试（`crates/lanc/tests/method_receiver.rs`）：模块文档更新（单层→任意层）；边界 m4 改为 `&mut &C` 调 `&mut self` → `E-TYPE-MISMATCH`；b4 改为嵌套 `&mut &mut C` 调不存在方法 → `E-METHOD-NOT-FOUND`；新增正例 `nested_ref_methods_auto_deref`（`--run` 21 = 7+7+3+4；`--emit-mir` 断言 `.*.*` 与 `ref mut`）。

## 3. 验证
- 定向：`cargo test -p lanc --test method_receiver` → **7 passed / 0 failed**（原 6 + 新 1；含更新后的边界）；`borrow_soundness`+`box_heap`+`move_borrow`+`ref_container_borrow`+`closure_owned_capture`+`method_receiver` → **70 passed / 0 failed**；`l-hir`/`l-mir`/`l-borrow` 单测全过；手动探针：嵌套正例 `--run` 17（7+7+3）、`&mut &C` 调 `&self` `--run` 3、`&mut &C` 调 `&mut self` → `E-TYPE-MISMATCH`。
- `evidence-counts -Update` → bins 129 / tests **1754** / ignored 6 / cargo-passed **1748** / 门预期 **1750**；`-CheckOnly` EVIDENCE COUNTS OK（31 处声明）。
- **全量门（含 QEMU 8/8 Step）`2026-12-22 22:35:55–22:49:37`（821.8s ≈13.7min；exit 0；**1750 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 从 `8e24c6b7` 前进到 `7068e732`（Lead/verify/repair 的 docs/候选 C 冻结 `f2cc0638`/夜间授权/verify 脚本；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动；仅 `scripts/verify-release-readiness.ps1` 被 verify 改动，非门内脚本）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1750 = 门 1750 + 0**。
- CI：R2 推送后 `ci`（Windows oracle + linux-full）；crates 改动会触发 `release`（下一 dev-latest 资产 = R2 提交，**候选 C 仍固定 `b1d569b8`，B5 不入 C**）；回填：（待回填）。

## 4. 边界/后续
- GAP-03 仍开放：FnOnce、`&mut` match/if-let 绑定、`*r` 引用 T、自定义迭代器、方法 auto-mutation 余项（混名/按值 self/`&mut T` 引用语义）、线程/锁/SMP/litmus、泛型 move/Vec 元素级 move、Drop trait、流敏感、`Shared` 引用 T；GAP-07/25 等。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1750。
