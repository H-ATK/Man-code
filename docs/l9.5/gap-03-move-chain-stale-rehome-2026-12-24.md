# GAP-03：多级移动链——只重挂当前值事实（陈旧旧事实不重挂）（B6-R17，2026-12-24 上午）

> **状态**：实现/测试完成；全量门/CI 见 §5；**GAP-03 仍 OPEN**；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（R16 静态重挂加“当前映射根”门控；字段移动同理）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `move_chain_does_not_rehome_stale_loans`）；无诊断码/语法/其它 crates；测试 **1790→1791**；`borrow_soundness` 58→**59**；`checks` 406 不变。

## 1. 缺口（GAP-03 续；R16 静态重挂的“陈旧事实”问题）
R16 的静态 post-pass 把 `holder==源` 的事实**全部**重挂到目标。多级移动链 `a=b; c=a` 时：
- `a = P(&mut z,&mut w)` 的事实 holder=a；`a = b`（b 持 x/y）后 x/y 重挂 holder=a（ancestors+=b），但 **z/w 旧事实 holder 仍是 a**（运行期才在 `a=b` 被结束）；
- `c = P(&mut p,&mut q)`；`c = a` 的重挂把 holder==a 的全部事实（含 z/w 旧事实）改挂 c → 运行期 `c=a` 按“新根”保留它们 → 写旧 `z` **误报**「无法写入 z：被 &mut z 借用」（Rust 允许：z 的贷款随 `a=b` 旧值丢弃已结束）。
- 正确行为：`x = 5` 拒（c 持有 &mut x）；`z = 5`、`p = 7` 允（旧值贷款结束）。

## 2. 修（`crates/l-borrow/src/check.rs`，R16 重挂块）
静态重挂加“当前值”门控：对每个 `Use(p)` 移动赋值，先求**源当前映射根** `map_roots = { b.root | field_base[(src,_)] = b } ∪ { ref_bases[src].root }`；只重挂 `holder==src && (map_roots 为空 || root ∈ map_roots)` 的事实：
- 空目标（Vec←Vec / 聚合←聚合）：holder→目标、`ancestors.push(src)`、重算 `holder_base[def]`；
- 字段 Vec 移动（`s.v = w`）：holder→root、`holder_path=字段前缀+旧 hp`；
- `map_roots` 为空（无元素/字段映射，如 `Holder<&dyn Trait>` 的胖指针聚合）时退回全量重挂（保持 R16 对 `h=h2` 的支持）。
旧事实保持 holder=源，在其**前一次赋值**（`a=b`）处由运行期“旧根不在新根集”结束；重挂后的新事实（x/y）才随 `c=a` 重挂并在 `c` 使用时保持。

## 3. 行为（实测；9 例新测试 + 探针）
- **链 `a=b; c=a`**：`x=5` 拒；`z=5`、`p=7` 允（旧值贷款结束，旧事实不重挂）。
- **R16 边界收口（纳入回归）**：
  - `s = S(v2)`（Vec 局部作聚合实参再移动）：写新 b（q 活跃）拒；写旧 a 允；
  - `v = w; vec_push(v,&mut c)`：v[1]→c、v[0]→b（计数传递正确）：写新 c / 写新 b 拒；写旧 a 允；
  - `Holder<&dyn Trait>` 聚合移动 `h=h2`：`drop(c)` 允（旧贷款结束）；`drop(c2)` 拒（h 仍持有 c2）；探针 `c2 = Counter(7)` 拒。
- **回归**：`borrow_soundness` **59/59**；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`checks vec_` 38 全过。

## 4. 测试与证据
- `borrow_soundness` 58→**59**（+1 测试 `move_chain_does_not_rehome_stale_loans`：5 拒 + 4 允）；总测试 1790→**1791**（1795 tests / 6 ignored / cargo-passed 1789 / +2 rerun=1791）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1795/6/1789/1791；`-CheckOnly` OK（B2 `borrow_soundness` 59、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- 全量门：**通过：`07:55:28–08:08:12`（764.5s ≈12.7min；exit 0；1791 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 29 passed / 0 failed（docs task-26 示例 29/29）；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `8e0cb7e4..f0a2fbb4` 含 verify task-24 Windows round2 落库（docs/verify，无主线代码冲突，未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R17 只跑 CI。
- CI：**R17（`08ff3d6b`）ci success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 Release/dev-latest）**；IR-39/IR-40 CLOSED（v20；dev-latest 已删；releases=[]/tags=[]；C+3 未上传；无 Release）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；H3 已由 Lead D139–D141 双复核验收（SOAK PASSED；E02 EXECUTED_VERIFY、IR-24 CLOSED_BY_REVIEW、29FI 23/6/0/0；以 19/AGENTS 为准）；F-02/F-03 OPEN、F-04 带限制关闭；无发布；P0 不 waiver；L2。

## 5. 边界（诚实）
- 覆盖：两级移动链 `a=b; c=a`（引用聚合）；`s = S(v2)` 单层；`v=w` 后 push；`Holder<&dyn>` 单次移动。
- 未逐一覆盖/保守：三级及以上链（`a=b; c=a; d=c`，按同一门控应可，未单测）；字段链（`s.v=w; t.v=s.v`）；`Holder`/dyn 链（无映射时全量重挂，旧事实是否会再次被重挂未单测）；引用+Vec 混合链；`s=S(v2)` 在链中；**GAP-03 仍 OPEN**（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、更多移动/嵌套组合）；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
