# GAP-03（P0）`&mut T` 实参 → `&T` 形参共享重借用（B5-R3，2026-12-22 晚）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 3 轮（夜间授权 20 轮内）。承接 B5-R2（任意层 `Ref`/`Box` 接收者链方法自动解引用）——其边界 m5「`&mut T` 实参→`&T` 形参不隐式强转（`E-TYPE-MISMATCH`）」本轮补齐为 **Rust 式共享重借用**。
> 改动：`crates/l-hir/src/check.rs`（新 `coerce_mut_ref_to_shared` + 6 处实参强转点）、`crates/lanc/tests/method_receiver.rs`（m5 改反向负例、新 m6 let 边界、新正例 `mut_ref_arg_reborrows_as_shared`）；测试 1750→**1751**（bins 129、ignored 6、cargo-passed 1749、门预期 1751）；诊断码 102 不变。

## 1. 语义（新支持）
- **实参位置**：`&mut T` 可传给 `&T` 形参（共享重借用，不移动、不新增运行时操作）：普通函数 `read(r)`、多实参 `read2(r, 1, r)`、方法实参 `obj.take_shared(r)`、关联函数 `C::sum(r, r)`、闭包/间接调用 `g(r)`、构造器实参、临时 `&mut` 实参 `read(&mut c)`；调用后 `r` 仍可用（`r.bump(); r.get()`）。
- **实现**：check 把实参改写成 HIR `Unary{op: Ref, expr: Unary{op: Deref, expr: arg}}`（即 `&*arg`，类型 `&T`）；lowering 走既有 Unary Ref/Deref → MIR `ref _n.*`（与 `r.get()` 接收者重借用同形，零运行时变化；MIR 实测 `_3 = ref _2.*; call fn#1(copy _3)`）。
- **仍拒绝**：`&T`→`&mut T`（反向，`E-TYPE-MISMATCH`「实参需要 `&mut C`，却得到 `&C`」）；`let q: &T = r`、赋值、返回位置仍不隐式（`E-TYPE-MISMATCH`，m6 边界；仅实参位置共享重借用）；`&mut T` 与已活跃 `&mut` 借用并存仍按现有借用规则拒绝（如 `let r: &mut C = &mut c; read(&mut c)` → `E-BORROW-CONFLICT`，非本项范围）；`&mut String`→`&str` 仍由既有 coerce 处理（本项只在 `inner` 相同且 want 为 `&T` 时触发）。

## 2. 实现
- `l-hir/src/check.rs`：新 `fn coerce_mut_ref_to_shared(&mut self, arg: &mut HirExpr, want: TyId) -> bool`——want=`Ref{mutable:false, inner}`、actual=`Ref{mutable:true, inner}` 且 inner 相同 → 替换 arg 为 `&*arg`（`ty=Some(want)`）；否则 false。调用点：普通函数实参（`Callee::Fn`）、关联函数实参、结构体构造器实参、枚举变体 payload 实参、trait `dyn` 方法实参、固有方法实参、闭包/间接调用实参（后者先做 array/string/mut-ref 强转再 `expect`）。
- 测试（`method_receiver.rs`）：模块文档 + R3 段；m5 改为 `&T`→`&mut T` 负例（`mutate(q)`）；新增 m6 let 边界（`let q: &C = r` 仍 `E-TYPE-MISMATCH`）；新正例 `mut_ref_arg_reborrows_as_shared`（`--run` 51 = 5+11+7+10+6+4+8；`--emit-mir` 断言 `ref _` 与 `.*`）。

## 3. 验证
- 定向：`cargo test -p lanc --test method_receiver` → **8 passed / 0 failed**（原 7 + 新 1；m5/m6 负例）；6 个 borrow/method/box 二进制 → **71 passed / 0 failed**（44+7+7+8+3+2）；`l-hir`/`l-mir`/`l-borrow` 单测全过（无 FAILED）；手动探针：`--run` 29（read/read2/take_shared/bump/get）、`--run` 20（assoc+closure+temp）、`--run` 51（全量）；MIR `ref _2.*`；反向 `&T`→`&mut T` → `E-TYPE-MISMATCH`；let 边界不变。
- `evidence-counts -Update` → bins 129 / tests **1755** / ignored 6 / cargo-passed **1749** / 门预期 **1751**；`-CheckOnly` OK（31 处声明）。
- **全量门（含 QEMU 8/8）`2026-12-22 22:56:19–23:08:53`（753.2s ≈12.6min；exit 0；**1751 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD `8367cf96`→`898df757`（Lead/verify/repair/independent 的 docs/夜间授权/C+1 讨论/P6/verify 证据；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动；仅 `scripts/verify-*` 被 verify 改动，非门内脚本）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1751 = 门 1751 + 0**。
- CI/release：R2/R3 推送后（回填）；候选 C 固定 `b1d569b8`（B5 不入 C）。

## 4. 边界/后续
- GAP-03 仍开放：FnOnce、`&mut` match/if-let 绑定、`*r` 引用 T、自定义迭代器、方法 auto-mutation 余项（混名/按值 self/`&mut T` 引用语义）、线程/锁/SMP/litmus、泛型 move/Vec 元素级 move、Drop trait、流敏感、`Shared` 引用 T；`let`/赋值/返回的 `&mut`→`&` 隐式重借用未做（可后续 GL-04f/重借统一）；GAP-03 未关闭。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1751。
