# GAP-03 P0 修复：**方法调用接收者重借用**（`&mut T` 上调 `&self` 方法传 `&*r`，不再把 `&r` 当 `&C`；按值 `self` 经引用接收者取 `*r`——Copy 拷贝 / owned `E-MOVE-OUT-OF-REF`）+ **FnMut 第三刀**（闭包内 `&mut self` 方法调用自动判写）——`method_receiver.rs` 新增 2 测试、`closure_owned_capture.rs` 6→7；测试 1730→1733；bins 128→129；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R13；起点 HEAD `7eda37e1`（B3-R12 收口）。
> 性质：**GAP-03（P0 内存模型/借用/闭包）**，两块同一主题「**方法调用的接收者**」：
> 1. **P0 静默错值修复**（本轮探针过程中发现，**HEAD 即存在**）：`&mut T` 地点上调 `&self` 方法（`r.get()`、`(&mut c).get()`、`self.get()` inside `&mut self` 方法、`r.inc(); r.get()`）→ lower 生成 `Rvalue::Ref { place: r }` = `&r`（`&(&mut T)`）当 `&T` 传给方法 → 把**引用变量自身的字节**当 `T` 读 → **垃圾值**（实测 `r.get()` 返回 216/56 等随机值；`--run` exit 非预期）；按值 `self` 方法经 `&mut T` 接收者（`r.byval()`）→ 直接把 `&mut T` 指针当 `T` 值传 → 垃圾值（若 owned 还会重复析构）。**旧行为 check 通过、运行期错值**，踩 P0 红线；本轮修 lower 的接收者调整（重借用 `&*r` / 取 `*r`）。
> 2. **GAP-03 FnMut 第三刀**：R7/R8 边界「方法调用（`&mut self`）不自动判写（resolver 无方法表）→ `E-TYPE-MISMATCH`」→ 本轮给 resolver 方法名表 + 局部提示：闭包体内 `&mut self` 方法调用自动按 `&mut` 捕获（`c.inc()`/`c.add(5)`/`o.sub.inc()`/trait `t.bump()` 改外层生效）；混名/不可变外层/引用局部/参数保持旧行为。
> 诊断码仍 **102**（零新码；owned-byval 用既有 `E-MOVE-OUT-OF-REF`）；内建名仍 **32 行**；**测试 1730 → 1733（+3：`method_receiver` 新 2 + `closure_owned_capture` 6→7）**；bins **128 → 129**；文法仍 69/95/17。**编译器轮（P0）→ D91 全量门 + 完整 conformance**。

## 1. 背景与发现（探针；HEAD 即错，先证后修）

R13 起初做 FnMut「闭包内 `&mut self` 方法调用自动判写」；探针 `let mut c = C(5i64); let r: &mut C = &mut c; r.inc(); let a: i64 = r.get(); return a` 时发现**结果不是 6**：
- `--check`/`--run` 均「通过」但 `--run` exit 为 **216**（重跑/换机器为 56 等**随机值**）；
- `--emit-mir`（d4）：
  ```
  _2 = ref mut _1          // r = &mut c
  _3 = call fn#2(copy _2)  // r.inc()  ✓（&mut C → &mut self 同型，走 already 分支）
  _5 = ref _2              // ✗ 生成 &r = &(&mut C)，类型标 &C
  _4 = call fn#3(copy _5)  // 把 &mut C 变量自身的字节当 C 结构体读 → 垃圾值
  ```
- 正确 MIR 应为 `_5 = ref _2.*`（`&*r`，重借用被指对象）。
- **HEAD 复验**（临时 `git checkout -- crates/l-hir/src/resolve.rs` 建 HEAD 版 lanc 后恢复：R13 resolve 已先改；lower 尚未改）：`d4` 在 HEAD 下 `--run` exit **56**（同样错值）；本修复后为 **6** ✓。
- 同根问题（HEAD 全中）：`e1` `let mut c; let r: &mut C; return r.get()` → 40（应 5）；`e2` `fn f(r: &mut C) i64 { return r.get() }` → 120（应 5）；`e3` `r.inc(); return r.get()` → 72（应 6）；`e4` `let r: &mut C = &mut w.c; r.inc(); return r.get()` → 216（应 6）；`f4` `(&mut c).get()` → 216（应 5）；`f5` `r.byval()`（`C` 纯数据）→ 120（应 5）；`i1` `impl C { fn inc_get(&mut self) i64 { self.inc(); return self.get() } }`（`&mut self` 方法里调 `&self` 方法）同根；`b4` `let f = || -> i64 { r.inc(); return r.get() }; a=f(); b=f()` → 错值（a7/b4 均中招）。
- 原因（`crates/l-mir/src/lower.rs` 方法调用 `MethodTarget::Static` 分支）：
  - `already = recv.ty == Some(recv_ty)`（`recv_ty` = 方法目标接收者类型，如 `&C`）；
  - `r: &mut C` 调 `get(&self)`：`recv.ty`(`&mut C`) ≠ `&C` → 进 Ref 分支 → `Ref { place: r }` = `&r`（应为 `&*r`）；
  - `r.byval()`（`receiver=Value`）：`already=false` → `lower_operand(r)` = `copy r`（把 `&mut C` 当 `C` 值）→ 应为 `*r`（Copy 拷贝 / owned 走 `E-MOVE-OUT-OF-REF`）。

## 2. 实现

### 2.1 P0 修复：lower 接收者调整（`crates/l-mir/src/lower.rs` 方法调用 Static 分支；单文件）
- 新增判定（在 `already` 之后）：`recv_ref_inner = Some(inner)` 当 `recv.ty` 是 `TyData::Ref { inner, .. }`（`&T`/`&mut T`）。
- `already`（接收者类型 == 目标接收者类型，如 `&mut C`→`&mut C`、`&C`→`&C`、`C`→`C`）**不变**：直接传值/取地址旧路径。
- 否则：`needs_place = recv_ref_inner.is_some() || receiver 是 Ref/RefMut`；不需要地点（Value 且非引用）→ `lower_operand`（旧路径）。
- 需要地点时：先 `try_place(recv)`（非地点如 `(&mut c)` 先落临时；未初始化仍报 `E-UNINIT-USE`），然后：
  - **Value + 引用**（`r.byval()`）：`place.projections.push(Projection::Deref { ty: inner })` → `Operand::Copy(*r)`（Copy 纯数据按值拷贝；owned `needs_drop` 由 `move_check` 报 `E-MOVE-OUT-OF-REF`）；
  - **Ref/RefMut**：若 `recv_ref_inner` 有值 → 先加 `Projection::Deref { ty: inner }`（`*r`），再 `Rvalue::Ref { place, mutable: receiver==RefMut, ty: recv_ty }` → `&*r` / `&mut *r`（`&mut T`→`&T` 的主路径；`&T`→`&T`、`&mut T`→`&mut T` 已由 `already` 走掉）；非引用接收者（`c.get()`）不加 Deref（旧路径）。
- 未改：方法查找/自动解引用（仍单层：`&T`/`&mut T` 剥一层找 impl；嵌套 `&mut &mut C` 仍 `E-METHOD-NOT-FOUND`）、checker 接收者规则、`&T` 调 `&mut self` 拒绝、`&mut T` 实参→`&T` 形参不隐式强转、按值 `self` 在 owned 值上的 move 语义（含 drop 字段仍 `E-DOUBLE-DROP`，GAP-03 余项）、`dyn` 分派、codegen。

### 2.2 FnMut 第三刀：闭包内 `&mut self` 方法调用自动判写（`crates/l-hir/src/resolve.rs`；checker/lowering/borrow/codegen 零改动）
- `MethodSig`（`impl` 方法 `FnDecl.receiver` + `trait` 方法 `MethodSig.receiver`）→ **`collect_mut_only_methods(program)`**：`mut_only = { 只以 &mut self 声明过的方法名 }`（同名的 `&self`/`self`/无接收者关联函数一律算非可变 → **混名不在内**）。
- 局部提示 **`LocalHint { mutable, is_ref }`**（Resolver 字段 `local_hints`；函数入口清空）：`build_fn` 登记参数（owned 参数 `mutable=false`；`&`/`*` 参数 `is_ref=true`）与 `self`（`is_ref=true`）；`resolve_stmt` 的 `Stmt::Let` 登记（`Pat::Ident{mutable}`；`is_ref` = 类型 `&`/`*` 或初值 `&x`/`&mut x`/`as` 转换）；闭包体解析前保存、结束后恢复（体内 `let` 只在本体期间可见，嵌套闭包可见）。
- `collect_mutated_names(body, hints, mut_only)`：`walk_expr_muts` 的 `MethodCall` 分支——若 `mut_only.contains(method)` 且 `mutated_place_root(recv)` 得到根名、`hints[root]` 为 `mutable && !is_ref` → 标记为写（`out.insert(root)`）→ 既有 FnMut 路径：env 存 `&mut source`，body 引用改写 `*nl`。
- 判据理由：`&mut T` 引用局部/参数（`let r: &mut C = &mut c`、`fn f(r: &mut C)`）经快照 `&mut` 指针写穿本就能用（g1/b2/a6 实测 HEAD 即 OK）→ **不标记**（否则 `&mut r` 会因 `r` 非 `let mut` 报错，破坏已有正例）；不可写（`let c`）与 owned 参数**不标记**（留给 checker 报「要求接收者可写」，消息不变）；混名不标记（防止把只读闭包误判 FnMut 或误报）。
- 边界：嵌套闭包改外层仍未按 `&mut` 捕获（R7/R8 旧边界）；闭包内**按值** `self` 方法未纳入自动判写（非 `&mut self`）。

## 3. 正确性（为什么修对/不回归）

- **重借用语义**：`r: &mut C` 上调 `get(&self)` → `&*r`（对 `*r` 的不可变重借用）——与显式 `(*r).get()` 等价（d6 旧行为就正确）；`r.inc()` 仍走 `already` 传 `r`（旧路径）；`&mut self` 方法内 `self.get()` → `&*self`（i1 修后 1→2→3 ✓）；`(&mut c).get()` 落临时后 `&*tmp`（f4 5 ✓）。
- **按值 `self`**：`r.byval()` 取 `*r`——`C` 纯数据（`needs_drop=false`）按值拷贝（f5 9 ✓、i1 等）；`S { s: String }`（owned）→ `*r` 移出 → `move_check` 的 `derefs_borrowed_place` → **`E-MOVE-OUT-OF-REF`**（h1/h2/h5 ✓；消息「不能通过引用/解引用移出 owned 值（`r`）…」）；`&mut c` 临时 receiver 同（m2/m3 测试）。
- **不回归**：`read(r)`（`&mut C` 实参→`&C` 形参）仍 `E-TYPE-MISMATCH`（m5）；`&T` 调 `&mut self` 仍 `E-TYPE-MISMATCH`（m1）；嵌套 `&mut &mut C` 仍 `E-METHOD-NOT-FOUND`（m4）；`r.inc()`（`&mut T`→`&mut self`）走 `already` 不变；`c.inc()`/`c.get()`（owned 地点）走原路径；`dyn` 分派未动。
- **FnMut 判写**：`mut_only` 只收「程序内唯一可变」名字 → 不会把只读方法当写；`hints` 要求 `mutable && !is_ref` → 引用局部/参数/不可写/owned 参数不标记；`ensure_capture` 的 `owner == k`/影子逻辑/R8 路径不变 → 行为只增不改；`fnmut_closure_boundaries` 旧 ⑤（`let mut c` 方法调用报错）已转正，新增不可变外层/混名负例保持旧诊断；`a1/a2/a4/g5` 正例通过。
- **既有行为保真**：探针 g1/g2/g3（引用捕获快照写穿/只读）、a6/a7（`&mut C` 参数、引用局部加读）、a3/a8（不可变外层/owned 参数报错）与 HEAD 一致；全量回归 71 行/1092 passed/0 failed/1 ignored 全过。

## 4. 测试（`method_receiver.rs` 新 2；`closure_owned_capture.rs` 6→7；测试 1730→1733；bins 128→129）

- 新 **`crates/lanc/tests/method_receiver.rs`**（新测试二进制，bins 128→129）：
  - `method_calls_reborrow_mut_ref_receivers`：正例 `--check`/`--run` 0 + MIR 断言 `= ref _2.*` 且 `!contains("= ref _2\n")`；覆盖 `r.get()`（`&mut C`）、`(&mut b).get()`、`&mut w.c` 字段、`self.inc(); self.get()`（`&mut self` 方法内）、`r.inc(); r.get()`、`re.byval()`（纯数据按值拷贝）、`fn bump(r: &mut C)`、`rf.inc(); rf.inc(); rf.get()`；数值断言 1..13。
  - `method_receiver_boundaries`：`&T` 调 `&mut self` → `E-TYPE-MISMATCH`「不能通过 `&T` 调用 `&mut self` 方法 `inc`」；owned `S { s: String }` 经 `&mut`/`&` 调 `byval(self)` → `E-MOVE-OUT-OF-REF`「不能通过引用/解引用移出 owned 值」；嵌套 `&mut &mut C` → `E-METHOD-NOT-FOUND`；`read(r)` → `E-TYPE-MISMATCH`「实参需要 `&C`，却得到 `&mut C`」。
- **`closure_owned_capture.rs` 6→7**：新 `fnmut_closure_method_calls_auto_mutate_captures`（`c.inc()` 累积 1→2、`c.add(5)` 5→10、字段链 `o.sub.inc()` 1→2、trait `t.bump()` 1→2、`&mut C` 引用捕获 `r.inc(); return r.get()` 1→2、`&mut C` 参数 `bump_ref` 3）；`fnmut_closure_boundaries`：⑤ 改不可变外层 `let c` 方法调用 → 仍 `E-TYPE-MISMATCH`「要求接收者可写」；新增 ⑥ 混名方法（`A::get(&self)` + `B::get(&mut self)`，`let mut b` 闭包 `b.get()`）→ `E-TYPE-MISMATCH`「`&mut self` 方法 `get` 要求接收者可写」；⑦ FnOnce 未做保持；头注释补 B3-R7/R8/R13。
- 回归：crates 6 个全过；borrow_soundness 44、replace_swap 4、const_strings 18、for_borrow 4、move_borrow 2、array_elem_flags 14、array_init 2、checks 384/1 ignored、box_heap 7、box_field_move 6、init_flow 10、field_moves 3、nll 2、enum_drop 3、partial_init 2、tuple_syntax 6、tuple_struct 2、real_bench 5、closure_owned_capture **7**、method_receiver **2**、ref_container_borrow 2、hashmap 5、target32_*、cli 64、fmt 7、test_cmd 26、dap 107 等（71 行/**1092** passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins **129**、tests **1737**、ignored 6、cargo-passed **1731**、门预期 **1733** = manifest ✓。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1730 → **1733**；`method_receiver.rs` 新 2（bins 128→129）；`closure_owned_capture.rs` 6→7；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- H3（B3-R13 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 1.65s/178.8MB；10k-fields 0.23s/4.7MB；100k-lines 2.30s/253.5MB（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.46s/51.0MB；H3 STRESS PASSED（硬预算）。
- precheck（D91 P0 轮：**尝试 2 通过**；尝试 1 失败于 clippy）——尝试 1：04:54:52–05:00:43（≈350.2s）：musl 0、crates 0、lanc 定向 0（71 行/**1092** passed/0 failed/1 ignored：`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`l-mir/verify` 24、`dap` 107 等；未含 conformance 15）、fmt 0、evcounts 0，**clippy 101**（新 `method_receiver.rs` 5 处：4×`doc list item without indentation` + `vec_init_then_push`）→ 修（补 `//!` 空行 + `#[allow(clippy::vec_init_then_push)]`；复跑 `cargo clippy -p lanc --all-targets -- -D warnings` 0）；尝试 2：05:01:07–05:06:04（≈296.6s；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/1092 passed/0 failed/1 ignored）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 2 通过（稳定树；2026-12-22 05:13:51–05:24:23，≈632.2s；开跑 HEAD `7eda37e1`（B3-R12 收口；树含 B3-R13 未提交改动；D91 门中 → 窗内无提交 `7eda37e1..HEAD` 空）；尝试 1 失败于已知 DAP 超时 flake `dap_exception_stop_and_exception_info`（`等 DAP 消息超时: Timeout`，dap.rs:175；106 passed/1 failed；单独复跑通过 4.34s；待修 §3.2 已登记、修复 AI 范围）**：**exit 0 / 1733 passed / 0 failed / 6 ignored / 146 行 / 632.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`method_receiver` 2（新）、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`l-mir/verify` 24、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`7eda37e1..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1733 = 门 1733 + 0**（R12 1730 + `method_receiver` 2 + `closure_owned_capture` 1）。**D91 实测**：precheck 2 次（1 失败 clippy → 修；2 通过）+ 门 2 次（1 失败已知 DAP flake；2 通过）；最终门无失败/flake；门 632.2s（~10.5min）。
- **P-51**：窗内无提交（`7eda37e1..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1733 = 门 1733 + 0**；**提交**：**`446fcbf9`**（`crates/l-mir/src/lower.rs` + `crates/l-hir/src/resolve.rs` + 新 `crates/lanc/tests/method_receiver.rs` + `crates/lanc/tests/closure_owned_capture.rs` 6→7 + `evidence-counts.json`（bins 129）+ B3-R13 证据 + P-122 + 21 §355 + 22 GAP-03 + B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R14 自动开始**。

## 6. 边界（如实）与后续
- **修复范围**：方法调用接收者类型 ≠ 目标接收者类型且接收者为 `&T`/`&mut T`：`&mut T`→`&self` 重借用 `&*r`；`&mut T`→按值 `self` 取 `*r`（Copy 拷贝 / owned `E-MOVE-OUT-OF-REF`）；含 `&mut self` 方法内 `self.get()`、临时 `(&mut c)`、字段 `&mut w.c`。
- **未做/边界**：嵌套引用方法查找仍单层（`&mut &mut C` → `E-METHOD-NOT-FOUND`）；`&mut T` 实参→`&T` 形参不隐式强转（`read(r)` `E-TYPE-MISMATCH`；要重借用写 `read(&*r)`？——`&*r` 作实参是否支持未测，留 GAP-03/GL-04f）；按值 `self` 方法在 **owned 值**上的 move 语义仍不完整（含 drop 字段 `a.byval()` → `E-DOUBLE-DROP`，纯数据 `C` 正常）——GAP-03 泛型 move 余项；`Box<T>`/`&mut &mut` 自动解引用方法仍未做；`&T` 调 `&mut self` 仍拒；`dyn` trait `self`/接收者调整未细化；闭包内**按值** `self` 方法不自动判写；混名方法不自动判写；嵌套闭包改外层未做（R7/R8 旧边界）；FnOnce 未做。
- 仍缺（D90 全部 1.0 必做）：**GAP-03 余项**：FnOnce、方法调用 auto-mutation 混名/按值 self/引用语义细化、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定（`if let` 属 GL-04f）、线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用、可睡 Mutex/优先级/锁序/非 x86 ISR、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T；**GAP-25 余项**：readall 继续（liveness `transfer` 79 Rc/chunk、临时槽生命周期、moves/dce；当前 2.52–2.60s）、夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类；**GAP-07 余项**：映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换等（注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**（本轮 P0 静默错值修复 + FnMut 第三刀；FnOnce/线程锁/泛型 move/Drop trait 等仍在）；GAP-25、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1733**；bins **129**；文法 69/95/17。
- **落点/经验**：① **方法调用接收者不是「取地址」一种情况**：`r: &mut T` 调 `&self` 方法应 `&*r`（重借用被指对象），调按值 `self` 应 `*r`；lower 里 `already` 只比较 `recv.ty == recv_ty`，其余全走 `Ref { place: recv }` → 对引用接收者生成 `&r`（`&&mut T`）——**check 通过、运行期把引用字节当 T 读**。探针先跑 `--run` 数值（不只 `--check`）才抓得到；② 发现旧 bug 先用「临时 checkout 自己文件 + 重建 + 恢复」证 HEAD 即存在（避免把既有 bug 当本轮引入/或误以为修了回归）；**注意 Copy-Item 恢复会保留旧 mtime → cargo 不重建**（本轮踩：恢复后 l-hir 仍是 HEAD 版，导致 a1 假回归；`touch`/改 LastWriteTime 后重编即好——改回文件后务必确认 cargo 真重编，或 `cargo build` 前 touch）；③ FnMut 方法自动判写=「方法名表（只 `&mut self` 才收；混名保守排除）+ 局部提示（`let mut` 可写 owned 才标记；引用/参数/不可变不标记）」；引用接收者经快照 `&mut` 指针已写穿，**不能**标成 `&mut` 捕获（会把 `&mut r` 报错）；④ 测试：`method_receiver.rs` 新二进制（bins 128→129、evidence 快照同步）；`--emit-mir` 断言 `= ref _2.*` 且无 `= ref _2\n` 钉住重借用形状；`closure_owned_capture.rs` 旧边界 ⑤ 转正 → 改为不可变外层 + 混名两负例；⑤ 探针 `fn ... -> usize` 与 `main() i64` 返回要 `as i64`；`r.get()` 后读 `a.n` 受 NLL 借用约束（先完成 r 的最后使用再读 a.n）；⑥ 同轮发现但**不**在范围（如实）：owned 结构体按值 `self` 方法 `a.byval()` 报 `E-DOUBLE-DROP`（含 drop 字段；GAP-03 泛型 move 余项）、`&mut &mut T` 方法查找 `E-METHOD-NOT-FOUND`、`&mut T` 实参→`&T` 形参不隐式强转。

## 7. 备注
- 同轮动 `crates/l-mir/src/lower.rs`（方法调用 Static 接收者调整）、`crates/l-hir/src/resolve.rs`（`mut_only_methods`/`local_hints`/`collect_mutated_names` + `MethodCall` 预扫描）、新 `crates/lanc/tests/method_receiver.rs`、`crates/lanc/tests/closure_owned_capture.rs`（6→7、边界/头注释）；checker/borrow/codegen/诊断码/内建名零改动；readall 无热路径变化（未重测性能）。
