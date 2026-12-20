# GAP-03 混合路径（R21 独立评审首候选）：整根条件消费的运行时 drop 标志——`if c { drop(s) } else { s = new }` 不再误报 `E-DOUBLE-DROP`、仅条件 drop 的未走路径由 flag 守卫补析构（修泄漏）、条件整根 move/循环/嵌套/参数根同规则；flag-aware move_check

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R4（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重新开 40 轮 B2 R1–R40、每轮结束自动下一轮）；前置 R19/R21（`<init-flag>` 未初始化标志、循环覆盖修复）、R21 独立评审（P2/P7 混合路径）、R31（enum match move）、R4（移出引用拒绝）；起点 HEAD `e8890a5`。
> 性质：**borrow/lower 轮**（`l-mir/lower.rs` + `l-borrow/move_check.rs`）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**；内建名仍 **32 行**；**测试 1658 → 1659（+1：`init_flow.rs` 5→6）**；无新诊断码/新关键字。

## 1. 背景（R21 独立评审 P2/P7；B2-R4 前）

R21 评审记录两种混合路径形态（`init_flow.rs` 原 `mixed_conditional_drop_and_reinit_are_conservatively_handled` 明确锁定）：
- **A：`if c { drop(s) } else { s = new }`**（已初始化或 R19 未初始化声明）→ 静态 `moved` 并集（then 路径 drop 过）与作用域末 flag 守卫冲突 → **保守 `E-DOUBLE-DROP` 误报**（运行时其实可由 drop 标志精确区分）。
- **B：`if c { drop(s) }`**（无重新赋值）→ 接受，但未 drop 路径按静态 moved 整根跳过 → **泄漏**（P-76 边界）。
- 另有：**条件整根 move**（`if c { let t = s }`）同样在未移走路径漏 Drop；循环内 drop+重新赋值、嵌套 if、**参数根**条件 drop 同理。
- 根因：lowering 的 `moved` 是**路径不敏感的并集**；R19 的 `<init-flag>` 只覆盖「未初始化声明」的 owned 可变局部，已初始化局部无条件标志；`move_check` 跨 CFG 也是并集，flag 守卫的 then 块（`flag=true`）里静态 may-moved 仍会触发 `E-DOUBLE-DROP`。

## 2. 设计（B2-R4）

### 2.1 「值存在」drop 标志（`<drop-flag:#根:名>`）
- **候选预扫描**（`lower.rs::drop_flag_candidates`，按函数 HIR 预扫描）：已初始化（`let x = ...` 或参数）的 owned 根局部，满足：
  1) 整根消费发生在**条件/循环**内：整根显式 `drop(x)`（`if`/`while`/`for`/`loop`/`match` 分支内）或整根值使用 `x`（move / 传参 / 借用 / helper 等）；且
  2) 全函数**没有**对根的字段/下标/切片/解引用使用（`x.f`/`x[i]`/`x[a..b]`/`*x`）→ 保证整根语义（字段级 moved 与根 flag 混用会出错；字段级混合路径留后续）。
  - 误判为候选只会多一个运行时守卫（语义等价）；漏判保持旧行为（保守/泄漏），不引入新 UB。
- **标志**：在根之后分配（`<drop-flag:#{root}:{name}>`；参数根在函数入口装，初值 true；`let` 根在声明时装，初值 true）；释放由 R19 的 release_* 「flag 延后」机制保证（先析构根、再 StorageDead 标志）。
- **维护**：整根 move（`mark_place_moved` 空路径 / `mark_local_moved`）与显式 `drop` 清 `flag=false`（显式 drop 原先在 Drop 后再清，现统一由 `mark_place_moved` 清，删除重复赋值）；整根初始化/重新赋值（`mark_root_init_flag`）置 `flag=true`。字段级 move 不动根 flag（候选根无字段 move）。
- **析构**：
  - 作用域末 / 返回值释放（`emit_remaining_drops`）：候选根 → **整根守卫** `emit_flag_guarded_drop_whole`：`flag=true → Drop 整根`；`flag=false → 无`（无视静态 `moved` 并集；运行期 flag 才是真值）。
  - 赋值前旧值（`drop_old_for_assign`）：候选根 → 整根守卫（`flag=true → Drop 旧值`；随后存新值并置 true）；不再因静态 root-moved 跳过。
  - R19 未初始化根（`<init-flag:#根:名>`）混合路径：`root_moved` 并集 + 无字段 move + `may_init` → 整根守卫（`true → Drop`；`false → 静态已初始化字段析构`）；有字段级 move 时保持旧保守路径。
  - **`flag_def_false`** 优化：在顶层线性代码（不在 if/循环/match 分支内）清 flag 后，若之后未再置 true → 作用域末/覆盖旧值不再发守卫（避免死守卫膨胀 MIR/IR 计数；混合路径清 flag 发生在分支/循环内时不置位，仍发守卫）。
- **R19 标志改名**：`<init-flag:{name}>` → **`<init-flag:#{root}:{name}>`**（同名局部在不同作用域会重名；move_check 需把 flag 局部对上根）。MIR 文本中标志名不打印（只有 `_N`），不影响现有断言；`init_flow.rs` 注释/P-76/P-83 已更新说明。

### 2.2 flag-aware `move_check`（`l-borrow/src/move_check.rs`）
- 从局部名解析 `<init-flag:#根:名>` / `<drop-flag:#根:名>` → `(flag 局部, 根局部)`。
- 对每个 `SwitchInt` 以 flag 局部为判别：非 0 / `otherwise` 目标 = **flag=true 分支**（运行期此时根值必存在——整根 move/drop 都清 flag）→ 该块入口把根从 moved 集里清掉（只清根项，字段级 static moved 保留）；固定点传播/合并与诊断遍历都按此规则。
- 效果：守卫 then 块的 `Drop(root)` 不再被静态 may-moved 误报 `E-DOUBLE-DROP`；while 其他 use-after-move 仍照旧拒绝（`if c { drop(s) }; string_len(s)` → `E-USE-AFTER-MOVE`，静态可能 move）。

### 2.3 行为矩阵（before → after）
| 形态 | B2-R4 前 | B2-R4 后 |
|---|---|---|
| `if c { drop(s) } else { s = new }`（init 或 R19 未初始化） | 保守 `E-DOUBLE-DROP` | **接受**；then 清 flag→无析构；else 旧值按 flag 守卫析构→存新→flag=true；作用域末守卫析构新值 |
| `if c { drop(s) }`（仅条件 drop） | 接受但 else 路径泄漏 | **接受**；then 清 flag；else flag=true → 作用域末守卫补析构 |
| `if c { let t = s }`（条件整根 move） | 接受但 else 路径泄漏 | **接受**；then move 清 flag（t 接管/析构）；else flag=true → 作用域末守卫析构 s |
| 循环内 `drop(s); s = new` | 覆盖旧值/析构错 | **接受**；每轮旧值按 flag 守卫析构；作用域末析构最后值（R21 循环覆盖修复推广到已初始化根） |
| 嵌套 `if a { if b { drop(s) } }` | 泄漏 | **接受**；守卫按 runtime flag 正确析构 |
| 参数 `fn f(c: bool, s: String) { if c { drop(s) } }` | 泄漏 | **接受**；入口 flag=true；drop 清 false；作用域末守卫 |
| `if c { drop(s) }` 后**仍用** `s` | `E-USE-AFTER-MOVE` | `E-USE-AFTER-MOVE`（保持；静态可能 move） |
| 字段/下标/解引用参与（`if c { drop(p.s) }` 等） | 旧行为（`drop(p.s)` 仍 `E-DROP-REF`；字段级混合保守） | **不变**（未做字段级混合路径） |

## 3. 测试（`crates/lanc/tests/init_flow.rs` 5 → 6；测试 1658 → 1659）

- 改写原 `mixed_conditional_drop_and_reinit_are_conservatively_handled` → **`mixed_conditional_drop_and_reinit_use_drop_flags`**（运行 + MIR 守卫证据）：
  1) 已初始化 `if c { drop(s) } else { s = new }`：`f(true)+f(false)` `--run` exit 0（不双 free/不崩）；MIR：`switch copy _`≥3（if + else 旧值守卫 + 作用域末守卫）、`drop(_`≥3、`= const false`≥1、`= const true`≥2。
  2) R19 未初始化 `if c { s = ...; drop(s) } else { s = ... }`：run 0；MIR：`switch`≥3、`= const false`≥2。
  3) 仅条件 drop：run 0；MIR：`switch`≥2、`drop(_`≥2、`= const false`≥1（else 路径补析构）。
  4) 条件 drop 后仍用 → `E-USE-AFTER-MOVE`（「已 move/drop」）。
- 新增 **`mixed_conditional_move_loop_and_param_use_drop_flags`**：
  1) 条件整根 move `if c { let t = s; if string_len(t) != 2 { return 1 } }`：run 0（f(true)+f(false)）；MIR：`switch`≥2、`drop(_`≥1、`= const false`≥1。
  2) 循环内 drop+重赋值（3 轮）：run 0；MIR：`switch`≥2、`drop(_`≥2、`= const false`≥1。
  3) 嵌套 if 内 drop：run 0（四种 a/b 组合）。
  4) 参数根 `fn take(c, s: String) { if c { drop(s) } }`：run 0；MIR：`switch`≥2、`drop(_`≥1、`= const false`≥1。
- 回归（本地定向）：`enum_drop` 3、`array_init` 2（R21 的 MIR 计数 `whole_drops` 经 `flag_def_false` 优化后保持 1/1）、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`for_borrow` 2、`move_out_of_ref` 2、`move_borrow` 2、`closure_owned_capture` 3、`ref_container_borrow` 2、`foreach_ownership` 3、`checks` 383/1 ignored、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins 124、tests **1663**、ignored 6、cargo-passed 1657、门预期 **1659** = manifest ✓。

## 4. precheck、门、提交（回填）

- 测试数：1658 → **1659**（+1）；诊断码 **102**；内建名 **32 行**。
- precheck 1（2026-12-20 23:08:30–23:12:45，≈255.6s；开跑 HEAD `e8890a5`（B2-R3 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R4）：musl 0、crates 0、lanc 定向 0、fmt 0、evidence-counts 0 → **60 行 / 769 passed / 0 failed / 1 ignored**（测试全过）；但 **clippy 101**：`crates/l-borrow/src/move_check.rs` `collapsible_if`（flag_true 扫描外内两层 `if let`）→ 改 let-else 结构；**未跑门**（precheck 失败不进门）。 precheck 2（2026-12-20 23:13:27–23:17:57，≈270.1s；同一树 + clippy 修复）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **60 行 / 769 passed / 0 failed / 1 ignored**（`init_flow` 6、`enum_drop` 3、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`for_borrow` 2、`move_out_of_ref` 2、`move_borrow` 2、`real_bench` 4、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`checks` 383/1 ignored 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-20 23:17:57–23:29:31，≈694.1s；开跑 HEAD `e8890a5`（B2-R3 收口；树含 R4 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1659 passed / 0 failed / 6 ignored / 141 行 / 694.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`checks` 383/1 ignored、`conformance` 15（完整）**、`init_flow` 6、`enum_drop` 3、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`for_borrow` 2、`move_out_of_ref` 2、`move_borrow` 2、`real_bench` 4、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`grammar_contract` 5、`dap` 107、`cli` 64、`bin` 68、`lsp` 8、`fmt` 7、`test_cmd` 26 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`e8890a5..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1659 = 门 1659 + 0**（R3 1658 + `init_flow` +1）。**D91 实测**：precheck 2 次（第 1 次测试全过但 clippy collapsible_if 101 → 修）+ 门 1 次；无门重试/无并发 flake；门 694.1s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R4 改动在门快照工作树内）；见上。
- 最终：**1659 = 门 1659 + 0**；**提交**：**`f77615b`**（`l-mir/src/lower.rs`、`l-borrow/src/move_check.rs`、`init_flow.rs` 5→6、`evidence-counts.json`、R4 证据、P-83、P-76 标题、21 §316、22/17/三环 + 状态提交）；CI：R22 `44a02eb` ci+release success；B2 admin `f0cec6c` ci success；R1 `ab6fbe3` ci success；R2 `3ae47f2` ci+release success；R3 `e8890a5` ci+release success；**R4 `f77615b` 推送后 pending（B2-R5 回填）**；**门后孤儿 0**。

## 5. 边界（如实）与后续

- **只做整根语义**：候选要求「全函数无字段/下标/切片/解引用使用」；**字段级混合路径**（`if c { drop(p.s) }` 等；另 `drop(p.s)` 本身仍 `E-DROP-REF`）与 R19 字段级 + root-moved 混合仍走旧保守路径/未做；字段级运行时 drop 标志仍在 GAP-03 余项。
- **静态 `moved` 仍非路径敏感**：`if c { drop(s) }` 之后使用 `s` 仍 `E-USE-AFTER-MOVE`（即使某运行时路径有值）；`if c { drop(s) } else { s = new }` 后使用 `s` 仍拒绝（then 路径 s 已 drop）；要支持需路径敏感 moved/真值流（OQ-U-09 余项）。
- **泄漏修复的验证**：结构证据（MIR 守卫在 flag=true 分支 Drop、else 路径 flag 保持 true）+ 运行 `c=true/false` 不崩；**未用堆跟踪器直接计量 free 次数**（宿主 CRT malloc/free 不可拦截；32 位测试内 bump 分配器 free 为 no-op）→ 未做「free 精确计数」证据；`if c { drop(s) }` 的 else 路径析构由 MIR 守卫与逻辑保证。
- 候选预扫描是**语法保守近似**（`if`/`while`/`for`/`loop`/`match` 体内的整根 drop/值使用；无投影）；借用 `&s`、helper 传参等也算「值使用」→ 可能多装 flag（语义等价，多守卫/多分支）；`match`  scrutinee 在条件内也计入；`&mut` 字段写等已工作（本轮探针确认）不涉及。
- `flag_def_false` 仅用于顶层线性清 flag（避免死守卫）；分支内清 flag 后若所有路径都清（如 then+else 都 drop）仍会发守卫（flag 恒 false；安全但多死分支）——后续可做流敏感死守卫消除。
- 仍缺（D90 全部 1.0 必做）：GAP-03 字段级运行时 drop 标志、FnMut/FnOnce、动态下标元素移出/部分 move、`*r` 引用 T/自别名、自定义迭代器/`while let`、`&mut` 引用写非 Copy 字段（探针已可工作，待补正式测试）、元组源语法、OQ-U-07/08/09、线程/锁/SMP/litmus；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted/内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3/连续夜间/Linux 宿主全量/多机 RSS/parser 形式等价；GL-11c 余项；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡；GAP-07/25 仍 🟡；GAP-30/GL-11c 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1659**。
