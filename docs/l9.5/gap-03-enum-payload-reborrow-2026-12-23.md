# GAP-03（P0）缺陷修复：枚举 payload / match 绑定来源的重借用链（B6-R4，2026-12-23）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（`enum_base` + 聚合 Enum 记录 + `EnumPayload` 绑定继承基）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：4 冲突 + 4 正例）；无 `lib.rs` 改动；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（引用装进枚举、经 match 绑定后重借用）
R6 把“引用装进枚举（`enum E { A(&String) }`）”的事实沿 `EnumPayload` 传到绑定局部 r；但**经 match 绑定的引用再重借用**（`E::A(r) => &mut *r`）未继承枚举变体字段的基：
- `enum E { A(&mut i64), B }`：`let e = E::A(&mut x); let q: &mut i64 = match e { E::A(r) => &mut *r, E::B => &mut y }; x = 5i64; *q = 6i64` 旧允许（应拒；q 经 r 借用 x，x 写与 q 独占冲突）。
- `...; let q = match ...; *q = 6i64; x = 5i64; let n = *q` 旧允许（q 仍活跃）。
- 共享：`enum E { A(&String), B }`：`let e = E::A(&s); let q: &String = match e { E::A(r) => &*r, E::B => &s }; drop(s); string_len(*q)` 旧允许（应拒；R6 只在 e 存活时约束 s，e 死（match 结束）后脱钩）。
- 根因：`Rvalue::EnumPayload { place: src, variant, index, .. }` 赋给 r 时，`ref_bases` 未继承 `e` 的变体字段基 → `&mut *r` 事实挂 root=r（字段 Deref），与 `e` 的 root=x 贷款脱钩；e 死后无约束。

## 2. 修复（`crates/l-borrow/src/check.rs`；+~40 行）
1. **`enum_base: HashMap<(u32, u32, u32), RefBase>`**（枚举局部、变体号、payload 下标）→ 字段基（root/path/base_mut/祖先）。
2. 聚合预扫 Enum 分支：`w = aggregate E { const 变体号, payload... }` → 变体号取 `fields[0]` 的 `ConstValue::Int`（`as u32`）；`fields[1..]` 各 payload 操作数（先前 ref 临时，`ref_bases` 给基）→ 记 `enum_base[(w, variant, i-1)]`。
3. `ref_bases` 继承：目标为 ref 局部且 `value = Rvalue::EnumPayload { place: src, variant, index, .. }`（src 裸局部）→ 取 `enum_base[(src.local, variant, index)]`，**祖先补 src 局部**（`[e] + base.ancestors`）→ `r` 的基 = 该变体字段基。
4. 之后复用 R26/R27：`&mut *r`/`&*r` 重借事实改挂 x、祖先 `[r, e]`；创建冲突跳过 `e` 旧事实；e 死（match 结束）后 r/q 的链仍约束根 x。
   - 注：`&mut *r` 路径为 `r.*`；`r` 是 ref 局部 → R26 分支（`matches!(b.path.first(), Deref)` + `ref_bases[r]`）改挂。
5. 多 payload：按 payload 下标分别记基（`A(&mut i64, &mut i64)` 的第 2 个 payload → `&mut *s` 挂 y）。

## 3. 行为（rustc 对照）
- 拒绝（`E-BORROW-CONFLICT`）：
  1. `E::A(&mut x)` + `q = match e { E::A(r) => &mut *r, E::B => &mut y }` + `x = 5; *q`
  2. 同上 + `*q = 6; x = 5; *q`（q 仍活跃）
  3. 共享 `E::A(&s)` + `q = match ... { E::A(r) => &*r, ...}` + `drop(s); *q`
  4. 两 payload `E2::A(&mut x, &mut y)` + `q = match e { E2::A(r, s) => &mut *s, ...}` + `y = 5; *q`
- 允许：q 仅操作（不碰根）；q 死（最后使用）后再写根；共享 enum 读 `*q` 后 drop s（q 已死）；arm 内直接读 `*r`；R1–R3/R6/R26–R28 既有正例保持。
- 预存行为不变：`Q = &mut y` 分支的 `y` 写（q 可能借 y）仍按事实冲突正确拒绝（保守与 Rust 一致：build 分支可能借 y）。

## 4. 测试与全量门（B6-R4）
- 新增 `borrow_soundness::enum_payload_reborrow_keeps_base_loan`：**4 冲突 + 4 正例**；`borrow_soundness` 50→**51**；测试总数 **1778**（1782 tests / 6 ignored / cargo-passed 1776 / +2 rerun=1778）；诊断码 102；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 51、`ref_container_borrow`（R6 全套）、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 全过；**`checks` 401/0/1 ignored（162.05s）**；`evidence -Update` → 129/1782/6/1776/1778；`-CheckOnly` OK（B2 `borrow_soundness` 50→51 同步）。
- 全量门：**通过：`23:11:56–23:25:06`（789.8s ≈13.2min；exit 0；1778 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `eed91b29..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R4 只跑 CI。
- CI：**R4（`0505cd66`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- **数组混合基**（`let arr: [&mut i64; 2] = [&mut a, &mut b]; let q=&mut *arr[0]; a=5; *q` 旧允许）与 **`Vec<&mut T>` 多元素**（两次 `vec_push` 后 `&mut *v[0]` + 写根）本轮**未修**（`Index` 不记具体下标；需按元素区分或保守全基——列下一轮候选）；嵌套枚举 payload（`E::A(Inner(&mut x))`）；enum 多分支同字段不同基；match 绑定按 ref 模式；字段重赋值；参数/跨函数返回/逃逸；`mem_replace` 保守；GAP-02 provenance。
- 候选树不含 B6；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
