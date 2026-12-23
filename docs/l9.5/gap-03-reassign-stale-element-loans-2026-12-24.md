# GAP-03：聚合/字段/Vec 重赋值——清旧映射、结束旧贷款、保留新贷款（B6-R15，2026-12-24 上午）

> **状态**：实现/测试完成；全量门/CI 见 §5；**GAP-03 仍 OPEN**；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（NLL `stmt_use_def` 聚合赋值计 use；scan 期重赋值清/传播映射；run 期重赋值结束旧事实；`local_is_vec`/`local_is_aggregate`）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `reassign_resets_stale_element_loans_and_keeps_new`）；无诊断码/语法/其它 crates；测试 **1788→1789**；`borrow_soundness` 56→**57**；`checks` 406 不变。

## 1. 缺口（GAP-03 续；R5/R2/R6/R14 的“重赋值”残项）
`field_base`/`field_list`/`vec_next`/`vec_ambig` 为**整函数静态映射**，只在首次构造时登记；`state` 事实只在个别整局部重赋值时释放。旧行为漏/误报：
1. **Vec 重置/替换**——`s.v = vec_new()`、`v = vec_new()`（lowering 为 `_t = vec_new(); v = _t`）、`s = S(vec_new())`：旧元素映射未清、`vec_next` 沿用旧计数 → 之后 `vec_push` 记到 `#1` 而 `vec[0]` 仍映射旧基：**写旧元素误报**、**写新元素漏报**（`s.v[0]` 的 q 挂旧基 a；写新 b 允许）。
2. **聚合引用重赋值**——`s = P(&mut x, &mut y)`：新 ref 在 ref 临时语句登记（holder=聚合目标 s）；NLL 在聚合赋值前判 s 不活跃（该语句对 s 是 def）→ 新贷款被提前释放 → `s` 之后仍用（`*s.a=6`）时写 `x`/`y` **旧允许**；旧 `z`/`w` 贷款也未结束（写 z/w 视实现误报）。
3. **字段聚合重赋值**——`s.a = [&mut z, &mut w]`：目标带投影被 scan 跳过 → 旧 `x`/`y` 映射残留、新 z/w 未映射 → 写 `x` 误报、写 `z`（q 活跃时）漏报；`s = S([&mut z, &mut w])` 整结构重赋值同理旧映射残留。

## 2. 语义（与 Rust 对齐；rustc 1.100.1 对照）
- 重赋值 = 旧值被覆盖/丢弃 → **旧元素的 `&mut` 贷款结束**（旧 z/w/a 可写）；新值持有的引用贷款**从赋值起生效**（写新 x/y/b/z 在 q 或聚合仍被使用时拒绝）。
- 新聚合局部**未被使用** → NLL 让新贷款随最后一次使用结束（s 未用 → 写新 x 允许）。
- `s = P(&mut x,&mut y)` 后 `s` 仍被使用（`*s.a=6`）→ 写 x/y 拒；旧 z/w 已随旧值丢弃 → 写 z/w 允许（**不因新 s 仍活而误报**）。
- `s.v = vec_new()` 后 `s.v[0]` 指向新 push 的第 0 个元素；旧 `a` 已随旧 Vec 丢弃可写；写新 `b`（q 活跃）拒。

## 3. 实现（`crates/l-borrow/src/check.rs`）
1. **NLL 活跃性**（`stmt_use_def`）：空目标 + `Rvalue::Aggregate` 赋值把目标局部计为 `use`——新贷款先在 ref 临时语句登记（holder=目标），聚合赋值点目标必须“活”，否则在赋值前被 NLL 释放（s3 漏报根因）。
2. **scan 期映射**：
   - 纯字段目标（`place` 全 `Field` 前缀）：先清前缀下旧映射；目标是 Vec（RHS `VecNew` / fresh 临时 / Vec 局部）→ 重置 `vec_next[(root,prefix)]=0` 或标 `vec_ambig`；RHS 为 `Aggregate` 或聚合临时 `Use(p)` → 从 RHS 的 ref 基/`field_list` 把新元素基传播到 `(root, 前缀+外层段[+内层前缀])`；
   - 空目标 + `Aggregate`：先清该根全部旧映射；再按字段操作数传播 Vec 字段映射/计数（`S(v)` 复制元素映射与计数；`S(vec_new())` 计数 0）；R2/R6 照旧记录 ref 字段/嵌套聚合基；
   - 空目标 + `Use(p)`（聚合临时/局部，`s = _u`）：清旧映射并复制 `p` 的字段映射、Vec 映射/计数/歧义；
   - `VecNew`：清**全部** root 目标映射（含 `#i` 元素键）、`vec_next[(t,[])]=0`、`fresh_vec.insert(t)`；
   - `Use(p)` 且 `p` 为 fresh Vec 临时（`v = _t`）：视同 Vec 重置（清全部、计数 0、fresh 迁移）；
   - 其它 Vec 目标赋值：清全部 root 映射；`Use(p)` 为 Vec 局部时复制 p 的映射/计数（`v = w`），否则标歧义。
   - 新增 `fresh_vec: BTreeSet<u32>` 与 `local_is_vec`/`local_is_aggregate` 助手；原 `Entry::Vacant` 改写（clippy `map_entry`）。
3. **run 期旧贷款结束**（`Statement::Assign` 检查后、NLL 前）：
   - 聚合重赋值（空目标 + `Aggregate` 或聚合 `Use(p)`）且**该局部此前已定义**（`defined.contains(def)`）：结束 holder==目标 且 root 不在新根集（RHS 字段 ref 基/`field_list`）的旧事实；
   - Vec 重赋值：结束 holder==目标的全部旧元素事实；
   - 纯字段重赋值：结束 holder==根 且 `holder_path` 以该字段前缀开头的旧事实。
   - **首次定义不杀**（守卫）：`let h = Holder(&c as &dyn Op)` 的胖指针聚合 `_6 = aggregate &dyn Op {_5, vtable}` 新事实 holder=h、新根集为空；不守卫会误杀 → `closure_owned_capture::dyn_fat_pointer_keeps_source_borrowed` 回归（已修）。

## 4. 行为（实测；rustc 1.100.1 对照）
- 拒绝（7）：`s.v=vec_new()` 后写新 b；裸 `v=vec_new()` 后写新 b；`s=S(vec_new())` 后写新 b；`s=P(&mut x,&mut y)` 后写新 x / 写新 y（s 仍用）；`s.a=[&mut z,&mut w]` 后 q 活跃写 z；`s=S([&mut z,&mut w])` 后写 z（s 仍用）。
- 允许（8）：三处重置后写旧 a；`s=P(...)` 重赋值后写旧 z/w（即使 s 仍用）；`s=P(...)` 重赋值后 s 未用写新 x；字段数组重赋值后写旧 x；整结构数组重赋值后写旧 x。
- 回归：`closure_owned_capture` 7/7（dyn fat pointer 首定义不误杀）、`dyn_storage` 3/3（`Vec<&dyn Trait>` 元素方法调用/移动不误报）、`borrow_soundness` 57/57、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`ref_container_borrow` 2、`move_borrow` 3 全过；`checks vec_` 38 全过。

## 5. 测试与证据
- `borrow_soundness` 56→**57**（新增 `reassign_resets_stale_element_loans_and_keeps_new`：7 拒 + 8 允）；总测试 1788→**1789**（1793 tests / 6 ignored / cargo-passed 1787 / +2 rerun=1789）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1793/6/1787/1789；`-CheckOnly` OK（B2 `borrow_soundness` 57、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过（修 5 处 `map_entry`）。
- 全量门：尝试1（`06:32:24–06:41:21`，536.7s，exit 1）失败：`dyn_storage::vec_dyn_trait_element_method_calls_run` 1 failed / 1202 passed——原因：Vec 重赋值杀旧事实未区分首定义，`let d = &c as &dyn Op` 的 holder=v 新事实在 `let mut v = vec_new()` 首定义被误杀 → `v[0]` 经 holder_fact 单事实映射到根 c → 误报「无法移动 `v.ptr.*[…]`：被 &c 借用」；修：Vec 杀加 `defined.contains(def)` 守卫、字段杀保留 RHS 新根；重跑 `dyn_storage` 3/3、`closure_owned_capture` 7/7、`borrow_soundness` 57/57；**尝试2 通过：`06:44:42–06:57:03`（741.2s ≈12.4min；exit 0；1789 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `a092f183..HEAD`（无他人提交；Lead D139–D141/H3 验收在前）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R15 只跑 CI。
- CI：**R15（`83e45f74`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；H3 已由 Lead D139–D141 双复核验收（SOAK PASSED；E02 EXECUTED_VERIFY、IR-24 CLOSED_BY_REVIEW、29FI 23/6/0/0；以 19/AGENTS 为准；本线不改 H3/29FI/IR 状态字段）；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 6. 边界（诚实）
- 覆盖：Vec 字段/裸 Vec/父结构体重置与重赋值（`vec_new()` 及 fresh 临时、Vec 局部移动）；聚合引用重赋值（直接 `Aggregate` 与临时 `Use`）；字段数组/结构体重赋值（直接 `Aggregate` 与临时 `Use`）。
- 未逐一覆盖/保守：`s.v = other_vec`（非 fresh 的来源经字段赋值→只标歧义，不复制元素映射；后续 push 保守）；嵌套字段目标（`s.a.b = ...`、带 Index/Deref 的投影目标）不走新逻辑（旧行为）；`s = other_struct`（非 Aggregate/非聚合临时，如移动另一个结构体局部）只做保守清理、可能漏新映射；`v = w`（Vec 局部移动）在 `w` 未登记映射时保守歧义；多级字段数组赋值；`dyn` 胖指针聚合重赋值（`h = Holder(&c as &dyn Op)` 二次赋值）未专门测；旧事实 holder 为临时（字段数组右值）时新贷款保持依赖新映射，兄弟元素写可能有保守误报。
- **GAP-03 仍 OPEN**（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、更多重赋值/嵌套组合、GAP-02 等）；GL-11c 仍 OPEN；GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
