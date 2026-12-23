# GAP-03（P0）缺陷修复：数组 / Vec 元素按元素下标的基贷款（B6-R5，2026-12-23）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/lib.rs`（`Segment` 加 `Hash`）+ `crates/l-borrow/src/check.rs`（数组按元素下标记基、Vec 按 push 序号记基、`key_from_projections`/`const_local_value`、最后 Deref 定位、读写按元素 key 选事实）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：4 冲突 + 4 正例）；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（R1–R4 边界：数组混合基 / Vec 多元素）
R1–R4 的 `field_base`/`holder_path` 把 `Index` 视作同一路径段（`[Index]` 不记下标）；混合基元素时无法区分：
- `let arr: [&mut i64; 2] = [&mut a, &mut b]; let q: &mut i64 = &mut *arr[0]; a = 5; *q = 6` 旧允许（`arr[1]` 对 b 同）。
- `let mut v: Vec<&mut i64> = vec_new(); vec_push(v, &mut a); vec_push(v, &mut b); let q: &mut i64 = &mut *v[0]; a = 5; *q = 6` 旧允许（`v[1]` 对 b 同）。
- 根因：数组聚合与 `vec_push` 未按元素/推入序号记录基；访问 `*arr[i]`/`*v[i]` 路径是 `[Index, Deref]`/`[Field ptr, Deref, Index, Deref]`，前缀 `[Index]`/`[Field ptr]` 无对应基。

## 2. 修复
1. **`crates/l-borrow/src/lib.rs`**：`Segment` 加 `Hash`（`field_base` key 改为 `(u32, Vec<Segment>)`，不再用 `{:?}` 串）。
2. **`crates/l-borrow/src/check.rs`**：
   - **数组**：聚合 `[&mut a, &mut b]` 按元素下标记 `field_base[(arr, [Field("#i")])] = 元素基` 并进 `field_list`（`holder_path = [Field("#i")]`）；全部元素同基时另记 `[Index]` 作动态下标回退（混合基动态下标不映射）。
   - **Vec**：入口块 `vec_push(v, &mut a)` 按推入序号记 `field_base[(v, [Field("#i")])]` 与 `field_list`（`holder_path = [Field("#i")]`）；`VecNew` 重置计数/清映射；非入口块 push 或其它对 Vec 局部裸赋值 → `vec_ambig`（不映射，回退旧行为）。
   - **定位**：创建期与 `map_read_place` 一律用**最后一个 Deref** 作重借用点（`*v[0]` 路径为 `[Field ptr, Deref, Index, Deref]`，首个 Deref 是 ptr）；前缀 key 由 `key_from_projections`：取最后一个 `Index` 的 `const_index`（`arr[0]` 直接有值；Vec/数组下标经局部中继如 `_9 = const 0u64` 时用 `const_local_value` 扫描该局部唯一常量赋值；仍未知 → `[Index]`）；无 Index → 前缀本身。
   - 创建期 key 从 **`Rvalue::Ref { place: rp, .. }` 的投影**取（`place` 是赋值目标 `_q`，无投影）；`map_read_place` 用被访问 place 的投影。
   - `map_read_place` 先按 `holder_path == key` 选存活事实（唯一），否则回退 `holder_fact` 唯一基；排除选中事实。
3. 效果：`q = &mut *arr[0]` 事实 root=a 祖先 `[arr]`；写 a 与 q 冲突；写/读 b（arr[1]）不冲突（arr 的 b 贷款在其最后使用后释放）；`v[0]`/`v[1]` 同。

## 3. 行为（rustc 对照）
- 拒绝（`E-BORROW-CONFLICT`）：数组 `arr[0]` 重借后写 a；`arr[1]` 后写 b；Vec `v[0]` 后写 a；`v[1]` 后写 b。
- 允许：`q=arr[0]` 时写/读 b（字段/元素拆分）；`q=v[0]` 时写/读 b；R1–R4/R6/R26–R28 既有正例全部保持（已逐项回归）。
- 预存 `[&mut a, &mut a]` 创建即拒（两 &mut 同源）不变。

## 4. 测试与全量门（B6-R5）
- 新增 `borrow_soundness::array_vec_element_reborrow_keeps_element_loan`：**4 冲突 + 4 正例**；`borrow_soundness` 51→**52**；测试总数 **1779**（1783 tests / 6 ignored / cargo-passed 1777 / +2 rerun=1779）；诊断码 102；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 52、`ref_container_borrow`（R6 全套）、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 全过；**`checks` 401/0/1 ignored（161.71s）**；`evidence -Update` → 129/1783/6/1777/1779；`-CheckOnly` OK（B2 `borrow_soundness` 51→52 同步）。
- 全量门：**尝试1（`23:50:12–00:03:03`，770.5s）：cargo test 1779/0/6/146、QEMU 8/8、docs/H1 均过，但 `cargo clippy` 失败（`check.rs:1296` 多余转换 `*value as u64`（`ConstValue::Int.value` 已是 `u64`）`-D warnings`）→ 去掉转换（`let v = *value;`）后 `cargo clippy -p l-borrow --all-targets -- -D warnings` 通过；尝试2 通过：`00:03:38–00:17:51`（852.5s ≈14.2min；exit 0；1779 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `c866fc26..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R5 只跑 CI。
- CI：**R5（`c318feaa`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- **动态下标**（`arr[i]`/`v[i]` 变量、非常量）：混合基时 key 退化为 `[Index]` → 不映射（旧行为/保守；同基数组可经 `holder_base` 回退）；`Vec` 的 push 在非入口块（循环/分支）→ 该 vec 标歧义不映射；`vec_set`/`vec_pop`/`vec_insert` 等其它元素写入未跟踪；嵌套数组/Vec（`[[&mut i64;2];2]`）未覆盖；`Vec<&mut T>` 推入非 ref 或经变量中继的索引未解析；字段重赋值/部分 move；参数/跨函数返回/逃逸；`mem_replace` 保守；GAP-02 provenance。
- 候选树不含 B6；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
