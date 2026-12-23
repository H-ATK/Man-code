# GAP-03（P0）缺陷修复：多基引用字段的逐字段基贷款（B6-R2，2026-12-23）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（仅借用检查：`field_base` 逐字段基贷款 + 创建期按字段前缀解析）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：4 冲突 + 4 正例）；无 `lib.rs` 改动；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（R1 边界：同一聚合持有者含多个不同基的引用字段）
R1（B6-R1）把“持有引用的局部 h 有唯一基”的单基（`Rm{ r: &mut s }`、`[&mut a]`、tuple 单元素）覆盖；但**同一持有者含多个不同基的引用字段**时 `holder_base` 因歧义置 `None` → 回退旧行为：
- `struct P { a: &mut i64, b: &mut i64 }`：`let w = P(&mut x, &mut y); let q: &mut i64 = &mut *w.a; x = 5; *q = 6` 旧 exit 0（`w.b` 对 y 同；`*q=...; x=...; *q` 同）。
- 根因：`w` 同时持有 root=x、root=y 两条基贷款事实（holder=w）；R1 的 `holder_base[w]=None` → `&mut *w.a` 事实仍挂 root=w 字段路径，写 x 不冲突。

## 2. 修复（`crates/l-borrow/src/check.rs`；+~75 行，无 lib.rs）
1. **`field_base`**：扫赋值时对**聚合赋值**（`w = aggregate Ty { op... }`）按字段记录基贷款：操作数（先前的 ref 临时）的 `ref_bases` 给出 base；字段前缀：
   - `TyData::Struct(sid)` → `types.struct_def(sid).fields[i].name` → `Field(name)`；
   - `TyData::Tuple(ts)` → `Field(i.to_string())`（MIR 元组访问 `_2.0.*`）；
   - `TyData::Array` → 仅当全部元素**同基**时记 `Index`（`Index` 不记下标 → 混合基回退旧行为）；
   - key = `(目标局部, format!("{prefix:?}"))`（字段前缀 `Vec<Segment>` 的 Debug 串，避免改 `Segment` 实现 Hash）。
2. **创建期解析**：经字段/下标重借（路径 Deref 前有前缀，`dpos>0`）时：先按 `(root, 前缀)` 查 `field_base`，查不到再回退 R1 的 `holder_base` 唯一基；命中则改挂基 root + `ancestors=[h]+base.ancestors`、共享且 base_mut → R27 soft（与 R1 完全同一套）。
3. 字段拆分保持：`&mut *w.a` 的事实 root=x、`&mut *w.b` 的事实 root=y；写 y 不与 q(a) 冲突；写 x 与 q(a) 冲突。
4. 读取映射（R1 的 `map_read_place` 聚合字段读）仍走 `holder_fact`（唯一基）；**多基字段读/经字段写**本轮未扩展（见 §5 边界）。

## 3. 行为（rustc 对照）
- 拒绝（`E-BORROW-CONFLICT`）：
  1. `P(&mut x,&mut y)`：`q=&mut *w.a; x=5; *q=6`（旧允许）→ 拒
  2. `q=&mut *w.b; y=5; *q=6` → 拒
  3. `q=&mut *w.a; *q=5; x=6; *q`（q 仍活跃）→ 拒
  4. `q=&mut *w.b; y=5; *q` → 拒
- 允许：字段拆分（`q=&mut *w.a; y=5; *q=6; *q`）；`w.b` 单独（`q=&mut *w.b; *q=7; *q; y=9`）；写 q 后根写（q 已死）；无 q 读 `*w.a`/`*w.b`；R1/R6/R26–R28 既有正例。
- 预存行为不变：`[&mut a, &mut a]` 创建即拒（两个 &mut 同源，Rust 同）；`Vec<&mut i64>` 单元重借保持拒绝；tuple 单元素保持拒绝。

## 4. 测试与全量门（B6-R2）
- 新增 `borrow_soundness::aggregate_multi_base_fields_keep_own_loans`：**4 冲突 + 4 正例**；`borrow_soundness` 48→**49**；测试总数 **1776**（1780 tests / 6 ignored / cargo-passed 1774 / +2 rerun=1776）；诊断码 102；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 49、`ref_container_borrow`、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 全过；**`checks` 401/0/1 ignored（162.74s）**；`evidence -Update` → 129/1780/6/1774/1776；`-CheckOnly` OK（B2 `borrow_soundness` 48→49 同步）。
- 全量门：**通过：`21:55:35–22:09:50`（854.8s ≈14.2min；exit 0；1776 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `f1081fa7..b77577d1`：Lead D134–D138（图标概念稿/H3 启动与夜间授权）；**H3 22:02:06 已启动 8h（C+2 worktree；与主线门/CI 并发→elapsed 带噪声，D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R2 只跑 CI。
- CI：**R2（`32040a04`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- **多基字段读/写经字段**：`q=&mut *w.a; let n=*w.a`（读 `*w.a`）与 `*w.a=5`（写经字段 `w.a`）仍走旧 probe（root=w），未按 `field_base` 映射 → 与派生 q 并存时**仍可能漏**（R1 的单基 `*w.r` 读已映射）；需把 `field_base` 传进读/写映射（线程化 map_read_place/check_* 参数）或另设台账，列下一轮候选。
- 数组混合基（`[&mut a, &mut b]`）、`Vec<&mut T>` 多基、嵌套聚合多基、字段重赋值/部分 move、EnumPayload/match 绑定来源、参数/跨函数返回/逃逸、`mem_replace` 保守、GAP-02 provenance 未覆盖。
- 候选树不含 B6；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
