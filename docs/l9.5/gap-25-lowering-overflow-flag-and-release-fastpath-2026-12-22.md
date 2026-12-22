# GAP-25 P0：**`+`/`-` 溢出检查改用 LLVM `*.with.overflow` 溢出位**（`Rvalue::OverflowFlag`；旧 6 临时/7 语句位技巧 → 2 临时/2 语句；readall 4k MIR 148,077→**84,061 行**）**+ 无 owned 局部释放快速路径**（`owned_locals`；`emit_return` 65→小）——readall 40k `--check` 1.83–1.87s → **1.48–1.53s**（≈1.23×；B3 起点 18.95s → **≈12.6×**）、readall 4k 0.26–0.27→**0.22–0.24s**、H3 100k-lines 2.06→1.98s；`l-mir/tests/lower.rs` 17→19；测试 1737→1739；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R18；起点 HEAD `8ba07920`（B3-R17 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R17 后 readall 40k 1.83–1.87s；段：parse 0.197、check 0.288–0.291、**lower 0.361–0.380**（最大段）、verify1 0.200–0.255、borrow 0.086–0.100、moves 0.232–0.244、dce 0.056–0.061、verify2 0.003。本轮临时插桩（`MAN_LOWER_PROFILE2`，已移除）：`lower_body` 主循环按语句类：Let 35ms（×40001）、**Assign 220ms（×40000）= RHS 186ms + post 24ms**、Return（other）65ms；`--overflow-checks=off` 对照：RHS **15ms** → **溢出检查发射 ≈170ms**（40k × `sum += v_i`）。两个改动：① `lower_checked_arith` 的 `+`/`-` 改用 **`Rvalue::OverflowFlag`**（`emit.rs` 的 OverflowFlag 本来就按 `op` 发 `llvm.{s,u}{add,sub,mul}.with.overflow`，Add/Sub/CheckedAdd/CheckedSub/Mul 都有；有符号/无符号按 `ty` 的 signedness）——旧位技巧 `(a^t)&(b^t)<0` / `t<a` 是 6 个临时 + 7 条 MIR 语句，新 = 结果 `Binary` + `OverflowFlag` + `Not` + `switch`（2 个新临时、2 条新语句）；② `new_local` 记录 `owned_locals`（`needs_drop` 的局部）；`release_all_locals`/`release_scope` 在 **`owned_locals.is_empty()`** 时走快速路径（只 `live` 检查 + `emit(StorageDead)`，跳过 `needs_drop`/`is_drop_flag_local`/`should_auto_drop`/第二循环）。**语义不变**（sadd/ssub 溢出位 = 旧有符号式；uadd/usub = 旧无符号式；溢出仍走共享 trap 块；`unchecked`/`--overflow-checks=off` 早返回不变；无 owned 局部时旧释放循环本来也只发 StorageDead）。**编译器轮（P0）→ D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1737 → 1739（+2：`l-mir/tests/lower.rs` 17→19；`checks.rs` 溢出 IR 判据 ` xor i64`→`with.overflow` 同测试数）**；bins 仍 129；文法仍 69/95/17。

## 1. 背景（R17 后：lower 最大段；RHS 186ms 里 ≈170ms 是溢出检查发射）

- R17 后 readall 40k 1.83–1.87s；段：parse 0.197、check 0.288–0.291、**lower 0.652–0.668 累计（段 0.361–0.380）**、verify1 0.852–0.923（段 0.200–0.255）、borrow 0.086–0.100、moves 0.232–0.244、dce 0.056–0.061、verify2 0.003。
- 临时插桩（`MAN_LOWER_PROFILE2=1`；**已移除**；readall 40k 一次）：
  - `[lowstmt] fn=main let=35ms(x40001) assign=220ms(x40000) other=65ms(x1)`；
  - `[lowassign] fn=main n=40000 rhs=186ms post=24ms ret=65ms`（`rhs` = `try_place + lower_expr(value)`；`post` = 目标/析构/标记/emit；`ret` = `emit_return`→`release_all_locals`）；
  - 对照 `--check --overflow-checks=off`：`[lowstmt] let=28ms assign=37ms other=8ms`；`[lowassign] rhs=15ms post=15ms ret=8ms` → **溢出检查发射 ≈186−15 = ≈170ms**（40k 个 `sum = sum + v_i`）。
- 旧 `lower_checked_arith`（`crates/l-mir/src/lower.rs`）对 Add/Sub：先 `t = Binary(l,r)`，再发 6 个临时 7 条语句的位技巧（有符号：`x1=a^t`、`x2=b^t`（add）/`a^b`（sub）、`x3=x1&x2`、`zero=0`、`c=x3<0`、`not`、`switch`；无符号：`c = t<a`（add）/`a<b`（sub）、`not`、`switch`）。`*` 早就走 `Rvalue::OverflowFlag`（`llvm.*.mul.with.overflow`）。
- 另：`release_all_locals` 对每个 live 局部查 `needs_drop`（类型表）/`is_drop_flag_local`/`should_auto_drop` 并跑第二轮 flag 循环；readall main 320k 局部全 i64 → `emit_return` 65ms。

## 2. 实现（B3-R18；`crates/l-mir/src/lower.rs` 单文件）

1. **`lower_checked_arith`**：`--overflow-checks=off`/`unchecked`/`*` 三条已有早返回/分支保持不变；其后（原 `let signed = ...` 起整段位技巧）替换为：
   ```rust
   let flag = self.new_live_temp(self.bool_ty);
   self.emit(Statement::Assign { place: Place::local(flag),
       value: Rvalue::OverflowFlag { op: lower_binop(op), lhs: l, rhs: r, ty } });
   let ok = self.new_live_temp(self.bool_ty);
   self.emit(Statement::Assign { place: Place::local(ok),
       value: Rvalue::Unary { op: crate::mir::UnOp::Not, operand: Operand::Copy(Place::local(flag)), ty: self.bool_ty } });
   let trap = self.trap_block();
   self.branch_on(Operand::Copy(Place::local(ok)), trap);
   Some(Rvalue::Use(Place::local(t)))
   ```
   - `emit.rs` 的 `Rvalue::OverflowFlag` 已支持：`op` Add/Sub/CheckedAdd/CheckedSub→`add`/`sub`，其余（Mul）→`mul`；`s`/`u` 由 `types.signedness(ty)`；发 `llvm.{s,u}{add,sub,mul}.with.overflow.{it}` + `extractvalue` + `zext`。
   - **未改**：`t = Rvalue::Binary{l,r}` 的值计算（仍带 `add`/`sub`；`unchecked` 用 `BinaryUnchecked`）；乘法路径（旧的 OverflowFlag 块）；`check_min_div`/`check_nonzero`/`check_shift_range`/除法/比较/位运算；`AssignOp`（`sum += v_i` 也走同一 `lower_checked_arith`，自动受益）。
2. **`owned_locals` + 释放快速路径**：
   - `FnBuilder` 新字段 `owned_locals: Vec<u32>`；`new_local` 里 `if self.types.data(ty).needs_drop(self.types) { self.owned_locals.push(id.0); }`（**未改** `locals`/`live` 等布局与编号；flag 局部是 bool，不入表）；
   - `release_all_locals`：`start`/`skip` 算好后，若 `owned_locals.is_empty()` → 仅逆序：跳过 `ret_slot` 与 `i < params.len()`（无 owned 参数，旧规则也不发 StorageDead）、`live[i]!=true` 跳过；`live[i]=false` + `emit(StorageDead)`；`return`；
   - `release_scope`：`current.is_none()` 检查后，若 `owned_locals.is_empty()` → 仅逆序（跳过 `i < params.len()` / 非 live）发 StorageDead；`return`；
   - 非空（含任何 owned 局部/flag）→ 旧逻辑逐字不变（含 flags 延后、`should_auto_drop`、`emit_remaining_drops`）。
3. **测试更新**：`crates/lanc/tests/checks.rs::overflow_checks_follow_opt_level_and_can_be_overridden` 的 IR 判据从 ` xor i64`（旧位技巧特征）改为 `with.overflow`（add/sub/mul 统一；`-O0/-O2/-O3` 默认都有、`off` 时 0、`on` 时 >0 的断言不变）。
4. **未改**：MIR 形状（`Rvalue::OverflowFlag` 早就存在；verify 第 1910 行返回 `bool`、第 2130 行收集操作数；move_check 读操作数；DCE `is_pure` 对 OverflowFlag 判纯；print 打 `overflow_flag(...)`）、诊断码/文案、其它 lowering。

## 3. 正确性（OverflowFlag 溢出位 ≡ 旧位技巧；快速路径 ≡ 旧释放）

- **有符号 add**：旧 `((a^t)&(b^t)) < 0` ⇔ `llvm.sadd.with.overflow` 的溢出位（补码性质）；**有符号 sub**：旧 `((a^t)&(a^b)) < 0`（P0-23 修过的正确式）⇔ `llvm.ssub.with.overflow`；**无符号 add**：旧 `t < a` ⇔ `llvm.uadd.with.overflow`（进位）；**无符号 sub**：旧 `a < b` ⇔ `llvm.usub.with.overflow`（借位）；**乘法**未动（仍 `*.mul.with.overflow`）。
- 溢出检查仍是 CFG 分支（`branch_on` → 共享 `trap_block`；trap 块 `Panic`+`Unreachable`），非块内断言；`unchecked`/`--overflow-checks=off` 不生成检查的路径未动；`-O0..-O3/-Os` 都检查（D70/F-4）由同一 `overflow_checks` 开关控制，未变。
- 值计算仍 `t = Binary(l,r)`：对溢出输入先算 wrap 值再 trap（trap 前不观察该值；`trap_block` 不复用/不返回）——与旧实现完全相同的语句顺序（旧也先 `t=Binary` 再检查）。
- 操作数只读不改：`l`/`r` 是 `Operand`（Copy/Move/Constant）；`OverflowFlag` 与 `Binary` 各读一次（与旧位技巧多次读同一 Copy 操作数等价；赋值目标在 RHS 之后写，自赋值 `sum = sum + v_i` 读旧值一致）。
- 释放快速路径：`owned_locals.is_empty()` ⇒ 所有局部/参数类型 `needs_drop=false` ⇒ 无 Drop、无 drop 标志局部（flag 是 bool）、`should_auto_drop` 无意义；旧循环在该情形下对每个 live 局部做的唯一动作也是 `live[i]=false` + `emit(StorageDead)`；参数：旧规则 `i < params.len() && !needs_drop → continue`，新快速路径 `i < params.len() → continue` 等价；`start`（extern_c/naked 从 params.len() 起）仍生效；`ret_slot` 跳过保留；`release_scope` 同理。`owned_locals` 在 `new_local` 时记录，`locals` 编号不变 → 非空情形旧逻辑行为完全不变。
- 测试：`l-mir/tests/lower.rs` 17→**19**：新 `checked_add_sub_use_overflow_flag`（i64 add → `overflow_flag(copy _0 Add copy _1)` 且无 `bitxor`/`bitand`；i64 sub → `overflow_flag(... Sub ...)` 且无位技巧；u64 add → `overflow_flag(... Add ...)`；i64 mul 仍 `overflow_flag(... Mul ...)`；`unchecked` 内无 `overflow_flag`）与 `scalar_only_function_releases_without_drop_scan`（标量函数仍有 `storage_dead(` 且无 `drop(`；含 String 局部仍 `drop(`——快速路径未误用）；`checks.rs` 溢出 IR 判据更新；溢出行为测试全过：`overflow_traps_in_debug_builds`/`overflow_traps_in_release_builds`/`overflow_wraps_with_explicit_off_in_release`/`non_overflowing_add_is_fine_in_debug`/`multiplication_*`×3/`unsigned_multiplication_overflow_traps`/`subtraction_does_not_false_positive_overflow`/`subtraction_still_detects_real_overflow`/`overflow_checks_follow_opt_level_and_can_be_overridden`（11/11）；`conformance` 15/15；`real_bench` 5/5；回归 71 行/1098 passed/0 failed/1 ignored。

## 4. 性能证据（readall；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R10 | B3-R14 | B3-R15 | B3-R16 | B3-R17 | **B3-R18** | 相对 B3 起点 |
|---|---|---|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.34s | 0.32s | 0.28–0.30s | 0.27–0.28s | 0.26–0.27s | **0.22–0.24s** | ≈2.7× |
| readall 40k | 18.95s | 2.93–2.94s | 2.34–2.39s | 2.08–2.23s | 1.90–1.99s | 1.83–1.87s | **1.48–1.53s**（中位 ≈1.51） | **≈12.6×** |
| lower 段（40k） | — | — | 0.436s | 0.436s | 0.432–0.438s | 0.361–0.380s | **0.242s** | — |
| moves 段（40k） | — | — | 0.403s | 0.416s | 0.233s | 0.232–0.244s | **0.153s** | — |
| verify1 段（40k） | — | — | 0.200s | 0.200s | 0.197–0.202s | 0.200–0.255s | **0.177s** | — |
| dce 段（40k） | — | — | 0.059s | 0.059s | 0.056–0.058s | 0.056–0.061s | **0.037s** | — |

- readall 40k 实测 6 次（均 `cargo build -p lanc` 后无并发）：1.48/1.49/1.49 + 1.52/1.53/1.52 → **1.48–1.53s**，中位 ≈1.51s；`--check` exit 0；readall 4k：0.22/0.23/0.23 + 0.24/0.22/0.23 → **0.22–0.24s**。
- readall 40k 阶段（`MAN_PHASE_TIME=1`；累计 mark → 段 = 本次 − 上次；一次干净跑）：parse 0.195、check 0.287、**lower 0.529（段 0.242；R17 0.361–0.380）**、verify1 0.706（**段 0.177**）、borrow 0.762（0.056）、moves 0.915（**段 0.153**）、dce 0.952（**段 0.037**）、verify2 0.954（0.002）。（注：桌面负载下 parse/check 等绝对数有 ±0.05 波动；总耗时以干净 6 次为准。）
- **MIR 规模**（`--emit-mir` readall 4k；R17 → R18）：总行数 **148,077 → 84,061（−43%）**；`storage_live` 32,010 → **16,006**、`storage_dead` 32,009 → **16,005**；`overflow_flag` = **4,001**；`bitxor` = **0**（旧位技巧消失）。
- 归因：① OverflowFlag 把每个 `+`/`-` 溢出检查从 6 临时/7 语句降到 2 临时/2 语句 → RHS 186ms 里 ≈170ms 的检查发射大幅下降；lower 段 0.361–0.380→0.242（−0.12～0.14s）；② 无 owned 局部释放快速路径（`emit_return` 旧 65ms → 仅 StorageDead 循环）；③ MIR 缩减 43% 顺带让 verify1（liveness/验证循环）0.200–0.255→0.177、moves 0.232–0.244→0.153、dce 0.056–0.061→0.037、borrow 0.086–0.100→0.056。
- H3（B3-R18 后）：10k-fn **1.38s**/145.4MB（R17 1.44s/183.6MB）；10k-fields 0.22s/4.7MB；100k-lines **1.98s**/258.5MB（R17 2.06s）；200-deep 0.23s exit1；many-blocks-4k **0.44s**/42.6MB（R17 0.45s/55.4MB）；H3 STRESS PASSED。
- 下一步候选（如实）：**lower 段 0.242**（body 仍占主体：40k let + 40k assign 的逐语句降级/临时局部/`new_local` 9 表 push/`name.to_string()`；`dynamic_shapes` 8ms；`try_place`/`post` 24ms）、**check 0.287–0.315**、**parse 0.197–0.211**、**verify1 0.177**（liveness ~131ms + 循环 ~45ms）、**moves 0.153**（有环仍两遍）、**dce 0.037**；readall 仍合成最坏例（320k 局部/40k 块）；单机 Windows debug；未 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1737 → **1739**；`l-mir/tests/lower.rs` 17→19；`checks.rs` 溢出 IR 判据改 `with.overflow`；`miscompile_probes.rs` 减法 IR 断言/注释改 `ssub.with.overflow`（同测试数 8）；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R18 后）：10k-fn 1.38s/145.4MB；10k-fields 0.22s/4.7MB；100k-lines 1.98s/258.5MB；200-deep 0.23s exit1；many-blocks-4k 0.44s/42.6MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：**尝试 2 通过**；尝试 1 也通过）——尝试 1：2026-12-22 07:45:49–07:52:14（≈384.6s；开跑 HEAD `8ba07920`（B3-R17 收口）+B3-R18；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1098** passed/0 failed/1 ignored：`l-mir/verify` **26**、`l-mir/lower` **19**、`move_borrow` **3**、`init_flow` **11**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。尝试 2（修 `miscompile_probes.rs` 后、门尝试 2 前）：08:03:25–08:08:31（≈306.6s）：musl 0、crates 0、lanc 定向 0（71 行/1098/0/1）、clippy 0、fmt 0、evcounts 0。
- **官方门尝试 2 通过（稳定树；2026-12-22 08:08:31–08:20:29，≈717.3s；开跑 HEAD `8ba07920`（B3-R17 收口；树含 B3-R18 未提交改动；D91 门中 → 窗内无提交 `8ba07920..HEAD` 空）**：**exit 0 / 1739 passed / 0 failed / 6 ignored / 146 行 / 717.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **26**、`l-mir/lower` **19**、`move_borrow` **3**、`init_flow` **11**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`miscompile_probes` 8、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**尝试 1 失败**（07:52:14–08:02:40，≈626.6s）于 `lanc/tests/miscompile_probes.rs::integer_overflow_probes_keep_checks_at_all_optimization_levels`（L122）：旧断言要求减法 IR 含 `icmp slt`（旧位技巧特征），改为 `sub i64` + panic + switch；新实现为 `llvm.ssub.with.overflow.i64` → 修测试：`ssub.with.overflow` + `l.panic` + `switch`（并更新文件头注释；值探针 `5-6=-1`/`6-5=1`/`7*6=42` 不变）；`cargo test -p lanc --test miscompile_probes` 8/8 过。**P-51**：窗内无提交（`8ba07920..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1739 = 门 1739 + 0**（R17 1737 + `l-mir/lower` +2）。**D91 实测**：precheck 2 次（均通过）+ 门 2 次（1 失败于测试断言过时 → 修；2 通过）；最终门无失败/flake；门 717.3s（~12.0min）。
- **P-51**：窗内无提交（`8ba07920..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1739 = 门 1739 + 0**；**提交**：**`c4340785`**（`crates/l-mir/src/lower.rs` OverflowFlag add/sub + `owned_locals` 释放快速路径、`crates/l-mir/tests/lower.rs` 17→19、`crates/lanc/tests/checks.rs` 溢出 IR 判据、`crates/lanc/tests/miscompile_probes.rs` 减法 IR 断言/注释、`evidence-counts.json`（tests 1743）、B3-R18 证据、P-127、21 §360、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R19 自动开始**。

## 6. 边界（如实）与后续
- **本轮范围**：`crates/l-mir/src/lower.rs`（`lower_checked_arith` 的 Add/Sub → `Rvalue::OverflowFlag`；`owned_locals` + `release_all_locals`/`release_scope` 无 owned 快速路径）；`crates/l-mir/tests/lower.rs` +2 测试；`crates/lanc/tests/checks.rs` 溢出 IR 判据更新；其余零改动。
- **未做/边界**：乘法/除法/取余/移位检查路径未动（乘早已 OverflowFlag；除零/MIN÷-1/移位范围仍是旧 MIR 序列）；`unchecked`/`--overflow-checks=off` 未动；const 求值未动（OverflowFlag 不参与）；lower body 的逐语句降级/`new_local`/`name.to_string()` 未动；`dynamic_shapes` 8ms 未合并；check/parse/verify1/moves（有环）未动；readall 仍合成最坏例；版本/平台边界同上（单机 Windows debug；未 release/Linux/夜间 soak/多机/parser 等价/`entry_alloca` 全槽类；未做形式化）。
- 仍缺（D90 全部 1.0 必做）：GAP-25 余项（readall 继续：lower body/check/parse/verify1/moves（有环）、临时槽生命周期、liveness transfer 稀疏/持久；夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（FnOnce、方法 auto-mutation 余项、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10/R11/R14/R15/R16/R17/R18 十一刀：readall 40k 18.95→1.48–1.53s ≈12.6×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/lower body/check 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1739**；bins **129**；文法 69/95/17。
- **落点/经验**：① **溢出检查不必用位技巧**：`Rvalue::OverflowFlag` + `emit.rs` 的 `llvm.{s,u}{add,sub,mul}.with.overflow` 本来就支持 Add/Sub（代码注释却只提乘法）——readall 40k 的 `sum += v_i` RHS 186ms 里 ≈170ms 是 6 临时/7 语句的位技巧发射；改成 OverflowFlag 后 MIR 行数 −43%，readall 总耗时 −0.35s（1.83–1.87→1.48–1.53）、lower 段 0.36→0.24、verify1/moves/dce 也因 MIR 变短而下降；**改之前先看 emit/codegen 是否已支持**（省大量实现）；② **用 `--overflow-checks=off` 对照**定位「溢出检查发射」占比（RHS 186→15ms），比继续猜快；`MAN_LOWER_PROFILE2` 按语句类 + RHS/post/ret 拆分定位到 `emit_return` 65ms；③ **释放循环的无 owned 快速路径**：`new_local` 记录 `owned_locals`，空则跳过 `needs_drop`/flag/`should_auto_drop`/第二循环，仅配平 StorageDead（参数跳过规则保持）；④ `checks.rs::overflow_checks_follow_opt_level_and_can_be_overridden` 用 ` xor i64` 当「溢出检查存在」的 IR 代理 → 必须改为 `with.overflow`（test 更新；行为断言不变）；⑤ 新测试同时钉 MIR 形状（add/sub/mul/u64/unchecked；无位技巧）与标量/owned 两路释放；⑥ **测性能前先 `cargo build -p lanc`**：`cargo test` 后 target/debug/lanc.exe 的计时曾出现 1.95–2.00s（同代码），重新 `cargo build` 后 1.48–1.53s——证据取明确 rebuild 后的干净 6 次；⑦ 下轮候选：lower body（逐语句/`new_local`/`name.to_string()`/`dynamic_shapes`）、check 0.29、parse 0.20、verify1 0.18、moves 0.15、或转 GAP-03/GAP-07 功能缺口。

## 7. 备注
- 同轮只动 `crates/l-mir/src/lower.rs`（OverflowFlag + 释放快速路径）、`crates/l-mir/tests/lower.rs`（+2 测试）、`crates/lanc/tests/checks.rs`（溢出 IR 判据 `with.overflow`）；其余 lowering 行为/诊断/verify/borrow/codegen 零改动；未改 R14–R17 与 R10/R11/R9 的优化。
