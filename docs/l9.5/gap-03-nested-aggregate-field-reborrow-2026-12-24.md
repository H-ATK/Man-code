# GAP-03（P0）缺陷修复：嵌套聚合字段前缀传播（B6-R6，2026-12-24 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（聚合嵌套前缀传播 + `key_from_projections` 保留 Index 前字段段）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：4 冲突 + 4 正例）；无 `lib.rs` 改动；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（R1–R5 边界：嵌套聚合的字段/元素前缀）
R1–R5 的 `field_base`/`field_list` 只记录**直接**引用字段/元素；嵌套聚合 `Outer { h: Inner { r: &mut x }, k: &mut y }` 里内层引用 `o.h.r` 无前缀基：
- `let o = Outer(Inner(&mut x), &mut y); let q: &mut i64 = &mut *o.h.r; x = 5i64; *q = 6i64` 旧允许（应拒）；`let n = *o.h.r; *q`（读嵌套字段与 q 并存）旧允许。
- 结构体字段里的数组：`struct OA { a: [&mut i64; 2] }`：`let o = OA([&mut x, &mut y]); let q = &mut *o.a[0]; x = 5`（`o.a[1]`/y 同）旧允许。
- 嵌套元组：`struct Pair { a: (Inner, &mut i64) }`：`let p = Pair((Inner(&mut x), &mut y)); let q = &mut *p.a.0.r; x = 5` 旧允许。
- 根因：① 聚合只对直接 ref 操作数记基；内层聚合操作数（`Inner(...)`/数组/元组局部）的基未传播 → `field_base` 无 `[Field h, Field r]` / `[Field a, Field "#0"]`；`holder_base[o]` 因多基（x、y）歧义 → None → 回退旧行为；② `key_from_projections` 含 Index 时只返回 `[Field("#i")]`，丢掉其前字段（`o.a[0]` 应为 `[Field a, Field "#0"]`）。

## 2. 修复（`crates/l-borrow/src/check.rs`；+~80 行）
1. **嵌套前缀传播**（Aggregate 分支末尾）：为 struct/tuple/数组构造 `outer_segs`（每字段 `[Field(name)]` / `[Field(i)]` / `[Field("#i")]`）；对无直接基的字段操作数（裸局部 `l`），取 `field_list` 中内层 `(l, iprefix, base)` → 新前缀 `[字段段] + iprefix`（`o.h.r` → `[Field h, Field r]`；`o.a[0]` → `[Field a, Field "#0"]`；`p.a.0.r` → `[Field a, Field "0", Field r]`），Vacant 时写 `field_base` + `field_list`（递归：更深层迭代传播已足够，内层条目先入表）。
2. **`key_from_projections`**：含 Index 时，前缀 key = `Index 之前、最后一个 Deref 之后的 Field 段` + `[Field("#i")]`（`o.a[0]` → `[Field a, #0]`；`*v[0]` 的 `ptr` 字段在 Deref 之前被清掉仍 `[#0]`）；无 Index → 前缀本身。
3. `holder_path` 标注沿用：`field_list` 含嵌套前缀 → 事实 holder=o 标 `[Field h, Field r]` 等；读写 `*o.h.r`/`*o.a[0]` 按 `holder_path == key` 选事实 → 映射到 root=x/y，与派生 q 冲突、与另一字段/元素不冲突。
4. 创建期 `&mut *o.h.r`/`&mut *o.a[0]`/`&mut *p.a.0.r`：最后 Deref 前缀 key → `field_base` 命中 → 改挂基 root + 祖先 `[o]`。

## 3. 行为（rustc 对照）
- 拒绝（`E-BORROW-CONFLICT`）：嵌套多基 `&mut *o.h.r` 后写 x；读 `*o.h.r` 与 q 并存；写 q 后写 x（q 仍活跃）；`o.a[0]` 后写 x（`o.a[1]` 后写 y 同）；`p.a.0.r` 后写 x。
- 允许：`q=o.h.r` 时写 `o.k` 的 y（字段拆分）；`q=o.a[0]` 时写/读 `o.a[1]` 的 y；q 死后再写 x；R1–R5/R6 既有正例全部回归。
- 预存：`o.h` 直接单基嵌套（R1 前）仍允许/拒绝如常；`o.k` 直接字段（R2）不变。

## 4. 测试与全量门（B6-R6）
- 新增 `borrow_soundness::nested_aggregate_field_reborrow_keeps_base_loan`：**4 冲突 + 4 正例**；`borrow_soundness` 52→**53**；测试总数 **1780**（1784 tests / 6 ignored / cargo-passed 1778 / +2 rerun=1780）；诊断码 102；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 53、`ref_container_borrow`、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 全过；**`checks` 401/0/1 ignored（163.19s）**；`evidence -Update` → 129/1784/6/1778/1780；`-CheckOnly` OK（B2 `borrow_soundness` 52→53 同步）。
- 全量门：**通过：`00:54:03–01:06:06`（722.8s ≈12.0min；exit 0；1780 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `f3dd30e8..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R6 只跑 CI。
- CI：**R6（`0382e118`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- **动态下标**（`arr[i]`/`v[i]` 变量、混合基）不映射；**非入口块/循环 push** 歧义；`vec_set`/pop/insert；嵌套枚举 payload（`E::A(Inner(&mut x))`）；**结构体字段里的 Vec**（`o.v[0]`/`vec_push(o.v, ...)` 未按字段记基）；嵌套数组混合基动态下标；字段重赋值/部分 move；参数/返回/逃逸；`mem_replace` 保守；GAP-02 provenance。
- 候选树不含 B6；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
