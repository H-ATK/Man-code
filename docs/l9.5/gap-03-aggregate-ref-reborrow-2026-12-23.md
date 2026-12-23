# GAP-03（P0）缺陷修复：聚合/字段/数组元素中的引用重借用链（B6-R1，2026-12-23）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**（B6-R1 为其中一处缺陷修复，不是关闭）；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（仅借用检查：`holder_base` 基贷款记录 + 聚合/字段/下标重借事实改挂基 root + `map_read_place` 聚合字段读映射）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：6 冲突 + 4 正例）；无 `lib.rs` 改动；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（R6/R26–R28 余项：引用装进聚合/字段/数组后再重借用）
R6 把“引用装进聚合/容器/字段”的借用事实沿 pass_edges 传给持有者（`let w = Rm(&mut s)` → 事实 root=s holder=w；`R(&s)` 同），R26–R28 修了本地/参数 ref 的重借用链；但**经聚合/字段/数组里保存的引用再重借用**仍漏（旧 exit 0）：
- `struct Rm { r: &mut String }`：`let w = Rm(&mut s); let q: &mut String = &mut *w.r; s = string_from("zzzz"); string_len(*q)` —— q 事实旧 root=w（字段路径）；w 的贷款（root=s holder=w）在 w 最后使用（q 创建）后 NLL 释放 → 写 s 不冲突（悬垂 q）。
- 标量版：`struct H { r: &mut i64 }`：`let w=H(&mut s); let q=&mut *w.r; s=5; *q=6`。
- 数组元素：`let arr: [&mut i64; 1] = [&mut a]; let q: &mut i64 = &mut *arr[0]; a=5; *q=6`。
- 写 q 后写根：`...; *q=...; s=...; *q`（q 仍活跃）。
- 共享字段：`struct R { r: &String }`：`let w=R(&s); let q=&*w.r; drop(s); string_len(*q)`（w 死、q 活）。
- 读 `*w.r` 与派生 q 同时活跃：`let w=Rm(&mut s); let q=&mut *w.r; let n=string_len(*w.r); let m=string_len(*q)`（Rust：读 `*w.r` 与 q 独占冲突）。

**根因**：重借用事实的 root 是 place 根局部 `w`（聚合局部，非 ref 局部）；`ref_bases.get(w)=None` → 不改挂；`w` 的基贷款只在 `w` 存活时通过 holder=w 约束根 s；`w` 死后只剩 q 的字段路径事实（root=w）→ 写/析构 s、读 `*w.r` 都匹配不到。`map_read_place` 只处理“首投影为 Deref”（ref 局部），聚合字段读（`*w.r` 首投影 Field）退化为 root=w 的 probe，匹配不到 root=s 的事实。

## 2. 修复（`crates/l-borrow/src/check.rs`；+~70 行，无 lib.rs）
1. **`holder_base`**：创建事实时，若 `bb.root != h`（持有引用的局部 h 得到一条指向别处的贷款）→ 记录 `h → RefBase{root, path, ancestors, base_mut: bb.kind==Mut || bb.soft_shared}`；同一 h 出现**不同基** → `None`（歧义，保守回退旧行为）。R6 的传播事实（`Rm(&mut s)` 的 root=s holder=w；`R(&s)` 的 root=s holders [tmp,w]）正好提供该基。
2. **创建期重借改写**（在 R26/R27 ref 局部改写之后、未改写时）：若新事实路径在 **Deref 之前有字段/下标前缀**（`[Field r, Deref, rest]`、`[Index, Deref, rest]`）且 `holder_base[root]` 唯一 → 改挂基：`root=base.root`、`path=base.path + Deref 之后余下投影`、`ancestors=[h] + base.ancestors`；若原为共享且 `base_mut` → R27 `soft_shared`（有效 kind=Mut、渲染 `&`、按共享传播持有者）。
3. **`map_read_place`**：首投影非 Deref 但路径在 Deref 前有字段/下标前缀（`*w.r`/`*arr[i]`）→ 用 `holder_fact(w)`（h 的基贷款事实）映射到基 root+余下投影，并排除 h 自身事实；`*w.r` 读/写与 h 贷款不自冲突、与派生 q 事实冲突。
4. 复用 R26/R27 规则：创建冲突跳过 ancestors 持有者事实；同源 soft-soft 共存；经源/派生读豁免；字段 `covers`。

## 3. 行为（rustc 对照；修复后）
- 拒绝（`E-BORROW-CONFLICT`）：
  1. `Rm` 字段 `&mut *w.r` 后写根 `s`（旧允许）
  2. `H{r:&mut i64}` 字段重借 + 写根
  3. 数组 `[&mut i64;1]` 的 `&mut *arr[0]` + 写根
  4. 写 `*q` 后写根（q 仍活跃）
  5. `R{r:&String}` 的 `&*w.r` 后 `drop(s)`（R6 边界：w 死后 q 仍约束根 → 现拒）
  6. 读 `*w.r` 与 q（`&mut *w.r`）同时活跃
- 允许（R6/R26–R28 正例保持）：写/读 `*q` 后根写（q 已死）、`*q` 操作且不碰根、共享字段读 `*q` 后 `drop(s)`（q 已死）、字段 `&mut s.a` + 读 `s.b`、`Rm(&mut s)` 下写根（w 仍活跃 → R6 原拒）、`R(&s)` 后 `drop(s)` 且无用（R6 原拒）、`borrow_soundness` 既有 47 测试全过。
- `let w=Rm(&mut s); s=...; string_len(*w.r)`（w 仍活跃）保持拒绝；`let w=R(&s); let q=&*w.r; let n=string_len(*q); drop(s)` 允许。

## 4. 测试与全量门（B6-R1）
- 新增 `borrow_soundness::aggregate_ref_reborrow_keeps_base_loan`：**6 冲突 + 4 正例**；`borrow_soundness` 47→**48**；测试总数 **1775**（1779 tests / 6 ignored / cargo-passed 1773 / +2 显式 ignored 重跑=1775）；诊断码 **102** 不变；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 48、`ref_container_borrow`（R6 全套）、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 等全过；**`checks` 401/0/1 ignored（163.34s）**；`evidence -Update` → 129/1779/6/1773/1775；`-CheckOnly` **EVIDENCE COUNTS OK**（B2 当前逐二进制 `borrow_soundness` 47→48 已同步）。
- 全量门：**通过：`21:18:49–21:32:50`（841.4s ≈14min；exit 0；1775 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `39b7af47..f7acd46c`：Lead D130/D131/D132（品牌图标/彼岸花概念稿）；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D132：`release.yml` 已停（`56b9f52b`）；R1 只跑 CI。
- CI：**R1（`4eec1911`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D132 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- 本项只覆盖**唯一基**的聚合/字段/下标引用重借用（`holder_base` 唯一）；**同一持有者含多个不同基的引用字段**（如 `struct P { a: &mut i64, b: &mut i64 }` → holder_base 歧义 None）仍回退旧行为（可能漏）；字段重赋值/部分 move；嵌套聚合中多基；`Vec<&mut T>` 经 `v[i]` 的重借用（若 VecPush 传播给唯一基则覆盖，多元素多基歧义）；`Rvalue::EnumPayload`/match 绑定来源进 `ref_bases` 仍未做；参数/跨函数返回/逃逸；`mem_replace` 保守；GAP-02 provenance。
- 候选树（C+3/E4 `9b504a93`；D119/D120 冻结）不含 B6（B5/B6 产品不入候选）；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
