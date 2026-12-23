# GAP-03：移动/字段移动——贷款持有者重挂到目标（B6-R16，2026-12-24 上午）

> **状态**：实现/测试完成；全量门/CI 见 §5；**GAP-03 仍 OPEN**；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（移动重挂 + liveness 目标计 use + 重赋值保留新根；`field_fresh`）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `move_rehomes_ref_loans_to_holder`）；无诊断码/语法/其它 crates；测试 **1789→1790**；`borrow_soundness` 57→**58**；`checks` 406 不变。

## 1. 缺口（GAP-03 续；R15 的“移动/字段移动”边界）
R15 处理了 `s = P(&mut x,&mut y)`（同一语句直接构造）等重赋值；**移动**（从一个局部搬到另一个）仍漏：
1. `v = w`（Vec 局部移动）/`s.v = w`（Vec 移到字段）/`s = s2`（聚合移动，含引用字段或 Vec 字段）：源 `w`/`s2` 的 ref 事实 holder 是**源**；源被移动后 NLL 结束其贷款 → 目标仍持有引用却无事实：
   - `v = w; vec_push?` 后 `b = 5` 写新 b 旧允许（应拒，v 仍持有 &mut b）；
   - `s = s2; x = 5; *s.a = 6` 写新 x 旧允许（应拒，s 仍持有 &mut x）；
   - `s.v = w` 写新 b 旧允许。
2. 旧值元素写：`v = w` 后写旧 a、`s.v = w` 后写旧 a 旧**误报**（旧值已丢弃）。
3. `s.v = vec_new()`/`v = vec_new()` 与 fresh 临时、新字段 Vec 传入等组合在 R15 基础上需保持。

## 2. 语义（与 Rust 对齐；rustc 1.100.1 对照）
- 移动后：源不再拥有引用；**目标成为持有者**——目标仍被使用时，写其持有的元素（新 b/x/y）拒；旧值元素（旧 a/z/w）随旧值丢弃可写。
- 目标在移动赋值后**不再使用** → NLL 让新贷款随最后一次使用结束（`s = s2; x = 5;` 允许）。
- 字段移动 `s.v = w`：借用的“字段前缀”是 `s.v`；`s.x` 兄弟字段不冲突。
- 移动 + 后续 `vec_len(s.v)`/`*s.a` 等使用使目标活跃 → 新贷款保持到该最后使用之后（Rust NLL）。

## 3. 实现（`crates/l-borrow/src/check.rs`）
1. **静态重挂（post-pass，位于 `field_list` 标记之后、B5-R23 之前）**：按语句顺序——
   - 空目标 `Use(p)`：`Vec←Vec` 或 `聚合←聚合（非 Vec）` → 把 holder==p.local 的事实改为 holder=目标的 local，`ancestors.push(src)`；重算 `holder_base[def]`（唯一基 or 歧义 None）；
   - 纯字段目标 + `Use(p)` 且 `p` 为 Vec 局部（`s.v = w`）：holder==w → holder=root(s)，`holder_path = 字段前缀 + 旧 holder_path`（`[#0]` → `[Field v, #0]`），`ancestors.push(w)`。
2. **NLL**（`stmt_use_def`）：`Use(p)` 移动赋值到 Vec/聚合目标时把目标计 `use`——重挂后目标在重赋值前可能“不活跃”（死值等待被覆盖），不计 use 会在赋值前把重挂的新事实释放（`s = s2; x=5; *s.a=6` 仍漏）。`compute_nll`/`stmt_use_def` 增 `types` 参数。
3. **运行期结束旧贷款保留新根**：
   - Vec 重赋值：新根 = RHS 源（`field_base`/`field_list` 根）+ 重挂事实（holder==def 且 ancestors 含源）的根；结束 holder==def 且 root 不在新根集的旧事实；
   - 字段重赋值：新根 = RHS 源 `ref_bases`/`field_list`/`field_base` 根 + 重挂事实根；结束 holder==root 且 `holder_path` 前缀匹配且 root 不在新根的旧事实；
   - 聚合重赋值：新根 = RHS 源 `ref_bases`/`field_list` 根 + 重挂事实根；结束 holder==def 且 root 不在新根的旧事实（首定义不杀守卫保留）。
4. **scan 期移动映射**（R16 前半）：
   - `v = w`（w 来自 fresh 临时但有 push 状态）：fresh-Use 分支检测 `has_state`（映射/计数/歧义）→ 复制 w 的映射/计数/歧义，而非归零重置；空临时才归 0；
   - 字段 Vec 移动 `s.v = w`：字段目标分支复制 w 的元素映射/推入计数/歧义到 `(root, prefix+...)`；`s.v = vec_new()`（fresh）→ 计数 0；`field_fresh` 标记避免随后 match 再标歧义（R15 `s.v = vec_new()` 回归修复）。
5. 诊断/语法/其它 crates：无；`cargo fmt`；`clippy -p l-borrow --all-targets -- -D warnings` 通过。

## 4. 行为（实测；13 例新测试 + 探针）
- **拒**：`v=w; q; b=5; *q`；`s.v=w; q; b=5; *q`；`s=s2; x=5; *s.a`；`s=s2; y=5; *s.a`；`o.v=w; q; b=5; *q`；`s=s2`（Vec 字段）`b=5; *q`。
- **允**：`v=w; q; a=5; *q`（旧 a）；`s.v=w; q; a=5; *q`（旧 a）；`s=s2; z=5; w=7; *s.a`（旧 z/w）；`s=s2; x=5`（s 未用 → 新贷款 NLL 结束）；`s=s2`（Vec 字段）`a=5; *q`；`o.v=w; q; a=5; *q`。
- 探针补充：`v=w; q; *q=6; let n=vec_len(v); b=5` 允（b 写发生在 v 最后一次使用之后，Rust 同）；`s.v=w` 同；`v=w; q; *q=6; b=5` 允（q/v 已死）；`s=s2; y=5; *s.a` 拒（新 y）。
- 回归：`borrow_soundness` **58/58**；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11 全过；`checks vec_` 38。

## 5. 测试与证据
- `borrow_soundness` 57→**58**（+1 测试 `move_rehomes_ref_loans_to_holder`：6 拒+8 允）；总测试 1789→**1790**（1794 tests / 6 ignored / cargo-passed 1788 / +2 rerun=1790）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1794/6/1788/1790；`-CheckOnly` OK（B2 `borrow_soundness` 58、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- 全量门：**通过：`07:22:24–07:34:55`（750.2s ≈12.5min；exit 0；1790 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `8e06949b..HEAD` 含 Lead D142/D143、independent P17/P18、verify 任务（只读/文档，无主线代码冲突）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R16 只跑 CI。
- CI：**R16（`688ca501`）ci success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 Release/dev-latest）**；**IR-39 CLOSED（v20；用户已删 dev-latest；独立 API releases=[]/tags=[]；C+3 未上传；无 Release）**；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；H3 已由 Lead D139–D141 双复核验收（SOAK PASSED；E02 EXECUTED_VERIFY、IR-24 CLOSED_BY_REVIEW、29FI 23/6/0/0；以 19/AGENTS 为准）；F-02/F-03 OPEN、F-04 带限制关闭；无发布；P0 不 waiver；L2。

## 6. 边界（诚实）
- 覆盖：`v = w`（Vec 局部移动，含 w 有 push 状态/空临时）、`s.v = w`（字段/嵌套字段 Vec 移动）、`s = s2`（聚合移动：引用字段或 Vec 字段）、fresh 重置（R15 保持）。
- 未逐一覆盖/保守：`s = S(v2)`（把带 push 状态的 Vec 局部作为聚合构造实参再移动——facts holder 与 `field_list` 跨两层）；`v = w` 后继续 `vec_push(v,..)` 的计数传递（scan 已复制计数，未单测）；多级移动链（`a=b; c=a`，按语句顺序重挂应可，未单测）；`h = h2`（Holder<&dyn> 聚合移动）未专门测；`s.a = [..]` 后写旧元素等 R15 边界同前；**GAP-03 仍 OPEN**（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、更多移动/嵌套组合）；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
