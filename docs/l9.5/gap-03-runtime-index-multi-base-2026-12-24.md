# GAP-03：运行时下标 + 多基聚合保守化（整聚合代理 + 逐元素基）——B6-R14（2026-12-24 清晨）

> **状态**：实现/测试完成；全量门/CI 见 §5；**GAP-03 仍 OPEN**；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（创建期动态下标保守化 + `prefix_from_projections`/`prefix_from_path`）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `runtime_index_multi_base_reborrow_keeps_element_loans`）；无诊断码/语法/其它 crates/测试数：**1787→1788**；`borrow_soundness` 55→**56**；`checks` 406 不变。

## 1. 缺口（GAP-03 续；R5/R7 的“运行时下标”残项）
R7 让“唯一常量局部”的下标（`let i = 0i64; arr[i]`）可解析为常量（`[Field("#i")]`）；**真正运行时下标**（函数参数/计算值，`key_from_projections` → `[Index]`）在**混合基聚合**上仍漏：
- `arr: [&mut i64; 2]`：`let q = &mut *arr[i]`（i 参数）→ 写/读 `a`、`b` 旧**允许**（Rust 因 i 未知按整聚合借用 → 均 E0506/E0502）；
- `v: Vec<&mut i64>`：`let q = &mut *v[i]`（i 参数）→ 写/读 `a`、`b`、`vec_push(v,..)`、`vec_len(v)` 旧**允许**（Rust 均拒：E0506/E0502/E0499）；
- 同基 plain 数组（`[i64; 2]`）R5 已有 `[Index]` 回退，旧已保守（`arr[0]` 写拒）；混合基因无 `[Index]` 键 → 漏。

## 2. 语义（与 Rust 对齐；rustc 1.100.1 对照）
运行时下标 i 未知 → 对聚合的借用视为**整聚合**；同时因聚合持有 `&mut a`/`&mut b`，**两个元素基都处于被借状态**：
- q 活跃期间：写/读 `a`、`b` 拒；`arr[0]=..`、`*arr[i]`、`v[0]=..`、`vec_push(v,..)`、`vec_len(v)` 拒；共享动态 `let q=&*arr[i]` 时写 `a` 也拒（与 Rust 一致）；
- `*q` 读写允许（经 q 本身）；q 最后一次使用之后（NLL）写 `a`/`b`/`arr[0]` 允许；q 未使用 → NLL 立即结束，允许；
- 结构体字段里的 Vec：`s.v[i]` 的运行时代理只覆盖 `s.v`（前缀 `[Field v]`）→ **兄弟字段 `s.x` 写仍允许**（Rust 按字段路径 disjoint）；
- 常量下标 / 常量局部（R7）仍**精确到元素**（`arr[0]` 时写 `arr[1]` 允许等 R2/R5/R6/R8 行为不变）；plain 数组运行时下标走 R5 `[Index]` 同基回退（不变）。

## 3. 实现（`crates/l-borrow/src/check.rs`）
1. `prefix_from_projections` / `prefix_from_path`：取「最后一个 Index 之前」的聚合字段前缀（Vec 的 `ptr`+Deref 紧邻 → 取 ptr 前 Field 段：裸 `v`→`[]`、`s.v`→`[Field v]`；否则取最后 Deref 后 Field 段：`arr[i]`→`[]`、`s.arr[i]`→`[Field arr]`）。
2. 创建期（R1/R2 重借用改写处）：`hb`（字段基 / 整持有者唯一基）为 None 且 `key == [Segment::Index]`（无法常量解析）→
   - 收集 `field_base` 中同根 `h`、键以 `Field("#...")` 结尾、且前缀与聚合前缀一致的**全部元素基**（`dyn_elem_bases`，去重）；非空 → `dyn_whole = Some(prefix)`；
   - 补建事实（同一持有者 `holders`）：① **整聚合代理** `root=h, path=prefix`（覆盖 `arr[i]`/`arr[0]`/`v[0]`/`vec_len`/`vec_push`/`s.v` 整字段）；② **逐元素基** `root=eb.root, path=eb.path`（祖先 `[h] + eb.ancestors`；覆盖写/读 `a`/`b` 与共享动态写根）；
   - 整聚合代理的祖先含本语句 `holders`（跳过与同语句主事实 `root=h/[Index,Deref]` 的自冲突——两者同一笔贷款，代理覆盖之）；逐元素基祖先 `[h]+...` 跳过 `h` 旧元素事实；
   - `*q` 仍允许：q 现持多事实 → `holder_fact(q)` 歧义 → `map_read_place` 返回 None → 写/读回退 probe 自身（root=q）不冲突；`conflict_with_excluding` 的 ancestor-holder 豁免保证经 q 访问时跳过 `h` 旧事实（R26 机制）。
3. 其它 crates/诊断码/日志/调试代码：无（临时 `MAN_DBG_FACTS` 已移除）；`cargo fmt`；`clippy -p l-borrow --all-targets -- -D warnings` 通过（修 doc list 缩进 1 处）。

## 4. 行为（实测）
- 拒绝（10）：`arr` 运行时下标 q 活跃 → 写 `a`/写 `b`/读 `a`/`arr[0]=&mut c`/读 `*arr[i]`；`vec` → 写 `a`/写 `b`/`vec_push(v,..)`/`vec_len(v)`；共享动态 `&*arr[i]` 时写 `a`（均 `E-BORROW-CONFLICT`）。
- 允许（7）：仅 `*q=6`（arr/vec）；`*q=6; a=5; b=7;`（q 末次使用后）；`vec` `*q=6; a=5;`；结构体 `s.v[i]` 借用期间写 `s.x`；q 未使用（NLL）；plain 数组 q 死后再写 `arr[0]`。
- Rust 对照（rustc 1.100.1）：`ra`(写 a)、`rb`(写 b)、`rc`(读 `*arr[i]`)、`rd`/`re`(Vec 写 a/b)、`s2`(读 `arr[0]`)、`s3`(vec_len)、`s4`(v[0]=)、`s5`(读 `*v[0]`) 均编译错；与 Man 新行为一致（Man 对不同诊断文案按自身风格：`无法写入/读取`）。
- 回归：`borrow_soundness` **56/56**；`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`closure_owned_capture` 7、`move_borrow` 3 全过；`checks vec_*` 38（R13 状态）在门中覆盖。

## 5. 测试与证据
- `borrow_soundness` 55→**56**（新增 `runtime_index_multi_base_reborrow_keeps_element_loans`），总测试 1787→**1788**（1792 tests / 6 ignored / cargo-passed 1786 / +2 rerun=1788）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1792/6/1786/1788；`-CheckOnly` OK（B2 `borrow_soundness` 56、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过（l-hir/l-codegen 本轮未改）。
- 全量门：**通过：`05:48:34–06:01:34`（780.2s ≈13.0min；exit 0；1788 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `703551bd..HEAD`（无他人提交）；**H3 8h 窗口约 06:02 到点（本次门跨 06:02 → elapsed 含 H3 收尾并发噪声；H3 后由 D139–D141 双复核验收（SOAK PASSED；E02 EXECUTED_VERIFY、IR-24 CLOSED_BY_REVIEW、29FI 23/6/0/0））**；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R14 只跑 CI。
- CI：**R14（`53cbc4e8`）ci success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release）**；dev-latest 仍存在（R27；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结；无发布。

## 6. 边界（诚实）
- 仅覆盖**运行时无法解析的 Index** 在混合基数组 / `Vec<&mut T>` / 结构体字段 Vec（纯字段前缀）上的保守化；常量/常量局部下标仍精确（R2/R5/R6/R7/R8 行为不变）。
- 代理路径 = 聚合字段前缀（`s.v`）→ `s.x` 兄弟字段不冲突；**嵌套聚合**（如 `[[&mut i64;2];2]`、`struct O { a: Arr }` 的 `o.a[i]` 运行时下标、`Box<Vec<&mut T>>`）的 `field_base` 键前缀规则未逐一扩测（可能未命中 → 回退旧行为/不保守）；运行时下标经 match/枚举 payload 的混合基未测；`vec_set`/`vec_pop` 等写 v 的其它内建经整聚合代理应拒但未逐条测；多元素同基 + 混合基并存的极端聚合未测。
- 本保守化会增加少量**误报**（如运行时下标 q 活跃时 `s.v[i]` 同字段的 `v.len()`/`v[0]` 读——与 Rust 一致；`vec_len` 等整聚合读在 Rust 也拒）；只触及带引用元素的聚合。
- **GAP-03 仍 OPEN**（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、字段重赋值、更深嵌套、GAP-02 等）；GL-11c 仍 OPEN；GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
