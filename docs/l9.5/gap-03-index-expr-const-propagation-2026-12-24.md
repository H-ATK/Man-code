# GAP-03（P0）缺陷修复：下标表达式的常量传播（B6-R7，2026-12-24 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（`const_local_value` → `resolve_const_local` 沿 `const`/`cast`/`use` 链解析下标局部）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：4 冲突 + 4 正例）；无 `lib.rs` 改动；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（R5 边界：下标写成变量时元素 key 丢失）
R5 用常量下标精确选元素（`arr[0]`、`v[0]`）；但写成变量时 MIR 下标是经局部中继的表达式（`const_index` 缺失）：
- `let arr: [&mut i64; 2] = [&mut a, &mut b]; let i: i64 = 0i64; let q: &mut i64 = &mut *arr[i as usize]; a = 5i64; *q = 6i64` 旧允许（应拒）；`i=1` 时写 b 同。
- `let mut v: Vec<&mut i64> = vec_new(); vec_push(v, &mut a); vec_push(v, &mut b); let i: i64 = 0i64; let q: &mut i64 = &mut *v[i as usize]; a = 5i64; *q = 6i64` 旧允许（`i=1`/b 同）。
- 根因：MIR `_6 = const 0i64; _8 = cast(copy _6 as u64); _7 = ref mut _3[_8 x 8].*`；下标局部 `_8` 是 `Cast` 中继，`const_local_value` 只认直接 `Rvalue::Const(Int)` → key 退化 `[Index]` → 混合基不映射。

## 2. 修复（`crates/l-borrow/src/check.rs`；+~35 行）
- `const_local_value(f, local)` → `resolve_const_local(f, local, depth)`：
  - `Rvalue::Const(ConstValue::Int { value, .. })` → 值；
  - `Rvalue::Cast { operand: Copy/Move(p), .. }`（p 裸局部）→ 递归解析 p；
  - `Rvalue::Use(p)`（裸局部）→ 递归解析 p；
  - 其它写入/多值/深度 > 8 → `None`（保守）。
  - 保持“该局部唯一赋值、无其它写入”才返回值。
- `key_from_projections` 已用 `const_index.or_else(|| const_local_value(f, index.local))`：现在能解析 `arr[i as usize]`/`v[i as usize]` → `[#i]` → 元素基命中、重借改挂与读写映射按元素。

## 3. 行为（rustc 对照）
- 拒绝（`E-BORROW-CONFLICT`）：数组 `i=0; &mut *arr[i as usize]; a=5`；`i=1; ...; b=5`；Vec `i=0; &mut *v[i as usize]; a=5`；`i=1; ...; b=5`。
- 允许：`i=0` 时 `arr[i]` 借用 a、写 b；`i=1` 时写 a；Vec 同；R5 常量下标（`arr[0]`/`v[0]`）与 R1–R6 正例全部回归。
- 预存：真正运行时下标（函数参数/循环变量）仍 `[Index]`（混合基不映射，见 §5）；常量 out-of-bounds 下标（如 `i=2`、数组长 2）→ key `#2` 无匹配 → 回退 `[Index]`。

## 4. 测试与全量门（B6-R7）
- 新增 `borrow_soundness::index_expr_const_propagation_keeps_element_loan`：**4 冲突 + 4 正例**；`borrow_soundness` 53→**54**；测试总数 **1781**（1785 tests / 6 ignored / cargo-passed 1779 / +2 rerun=1781）；诊断码 102；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 54、`ref_container_borrow`、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 全过；**`checks` 401/0/1 ignored（162.17s）**；`clippy -p l-borrow --all-targets -- -D warnings` 通过；`evidence -Update` → 129/1785/6/1779/1781；`-CheckOnly` OK（B2 `borrow_soundness` 53→54 同步）。
- 全量门：**通过：`01:28:05–01:40:03`（717.1s ≈12.0min；exit 0；1781 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `0fd7f798..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R7 只跑 CI。
- CI：**R7（`12937520`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- **真正运行时下标**（函数参数/循环变量）仍 `[Index]`：混合基不映射（同基可经 `holder_base` 回退）；常量传播仅 `const`/`cast`/`use` 链、唯一赋值、深度 8 内。
- **嵌套枚举 payload**（`enum E { A(Inner) }`：`let e = E::A(Inner(&mut x)); let q = match e { E::A(h) => &mut *h.r, ... }; x=5` 旧允许）与 **结构体字段里的 Vec**（`o.v[0]`/`vec_push(o.v,..)` 旧允许）本轮未修（R8 候选）；非入口块/循环 push 歧义；`vec_set`/pop/insert；字段重赋值；参数/返回/逃逸；`mem_replace` 保守；GAP-02 provenance。
- 候选树不含 B6；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
