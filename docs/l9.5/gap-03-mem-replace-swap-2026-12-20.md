# GAP-03 主线新一批 R10/40（2026-12-20）：`mem_replace` / `mem_swap` 不析构的替换/交换原语（GL-04a / GL-11c）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R10；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）。
> 前置：R7（赋值/替换旧值析构 + `*r = new` 非 Copy 写回；`docs/l9.5/gap-03-replace-drop-2026-12-20.md`）；R9（字段级部分初始化 + 条件 return + match arm 作用域；`docs/l9.5/gap-03-partial-init-2026-12-20.md`）。
> 诊断码仍 **102**（`E-*` 99 + `W-*` 3；R10 无新码）；内建名 **30 → 32**（BI-31 `mem_replace`、BI-32 `mem_swap`；03/18 同步）。

## 1. 背景与旧行为（R9 后；非旧 FAILED 测试）

- R7 让 `*r = new` 可用（非 Copy 写回：先 drop 旧值再写），R9 让字段级部分初始化可用；但 GL-04a 仍缺「**不析构**的替换/交换原语」：
  - `*r = new` 会**析构旧值**——想取回旧值（如 `let old = ...`、swap 两值）没有语言原语；
  - 用户侧 `let old = s; s = new` 要求 `s` 可直接 move 出；经 `&mut`（`&mut h.s`/`&mut *r`）时 R4 禁止 `*r` move-out（`E-MOVE-OUT-OF-REF`）；
  - 迭代/`for` 里「替换并取旧值」、结构体两字段交换、`Option`/容器换值等只能先 `*r` 读（Copy 才行）再写，owned 类型做不了。
- **旧代码实测（R9 后）**：`mem_replace`/`mem_swap` 未定义为内建（`resolve` 落到未定义函数 → `--check` 报 `E-NAME-UNRESOLVED`/未定义函数），用户代码无法表达「不析构替换/交换」。
- R7 证据边界原文列着「`*r` 显式 replace/swap 原语」；R9 边界列着「`*r` replace/swap」——本轮收口。

## 2. 设计

- **内建名（BI-31/BI-32；不是关键字）**：
  - `mem_replace(&mut place, value) -> T`：把 `value` **move 进** `*place`、把旧值**移出到结果**；旧值不析构（所有权交给调用方），新值不复制；`*place` 始终已初始化。
  - `mem_swap(&mut a, &mut b) -> ()`：交换 `*a`/`*b` 的值；不析构、不复制。
- **支持的目标 place**：`&mut local` / `&mut h.s` / `&mut o.i.a` / `&mut arr[i]` / `&mut *r`（经 `&mut` 引用，含临时引用）；`T` 为任意**不含引用**类型（String/Vec/Box/结构体/数组/元组/Copy 标量）。
- **类型与借用规则**：
  - 第一参数（及 `mem_swap` 第二参数）必须是 `&mut T`；`mem_swap` 两参数同一 `T`；否则 `E-TYPE-MISMATCH`；arity → `E-CALL-ARITY`；
  - `T` 含引用（`&T`/`&mut T`/含引用聚合）→ `E-UNSUPPORTED`（借用逃逸/别名分析未做；`&mut &T` 这类替换不进入 v1）；
  - **自别名显式拒绝**（`E-BORROW-CONFLICT`）：owned `mem_replace(&mut x, x)` / `mem_replace(&mut h.s, h.s)`（旧值与新值共享同一堆缓冲，`drop(old)` 后 `x`/`h.s` 悬垂）；`mem_swap(&mut x, &mut x)` / `mem_swap(&mut h.s, &mut h.s)`（交换自身 no-op + 同址两个 `&mut`）；Copy 值的 `mem_replace(&mut x, x)` 无别名风险，允许。仅静态判 `&mut local/field` 与同路径 Local/Field 链；`&mut *r`/下标等保守不判（边界）。
- **析构/所有权语义**：
  - `mem_replace`：旧值物理移到结果临时（不触发 Drop），新值从源操作数移入 `*place`（源局部不再自动 Drop）；`*place` 不 Drop 旧值；作用域末按正常规则 Drop「结果旧值 + 持有新值的局部」。
  - `mem_swap`：两处都保持已初始化；不触发任何 Drop；作用域末各 Drop 一次。
  - 移动来源被标 moved：`let g = ...; mem_replace(&mut s, g)` 后再用 `g` → `E-USE-AFTER-MOVE`；`mem_replace(&mut s, *r)`（owned 解引用来源）→ R4 `E-MOVE-OUT-OF-REF`；`let old = mem_replace(...); let m = old; use old` → `E-USE-AFTER-MOVE`。
  - 与 R7 `*r = new` 互补：`*r = new` 先 drop 旧值；`mem_replace` 取回旧值不 drop；`mem_swap` 交换两处。
- **旧值/新值不复制**：MIR 层 `Rvalue::MemReplace { place, value, ty }`（`place` 为 `&mut` 操作数解引用地点 `r.*`/`tmp.*`）与 `Rvalue::MemSwap { a, b, ty, ret }`；codegen：`load old` → `store new`（replace）/两处各 `load` 一次再交叉 `store`（swap）。

## 3. 实现（文件级）

- `crates/l-hir/src/hir.rs`：`Callee::MemReplace` / `Callee::MemSwap`。
- `crates/l-hir/src/resolve.rs`：`"mem_replace"`/`"mem_swap"` → 新 callee。
- `crates/l-hir/src/check.rs`：`mem_replace`/`mem_swap` 类型/arity/`T` 不含引用/自别名检查（`simple_place_key`/`ref_mut_place_key` 辅助）；返回类型 `T` / `()`，结果期望传播。
- `crates/l-mir/src/mir.rs`：`Rvalue::MemReplace { place, value, ty }`、`Rvalue::MemSwap { a, b, ty, ret }`。
- `crates/l-mir/src/lower.rs`：Call 臂——`lowered[0]`（`&mut` 操作数）→ 解引用地点 `place = op.*`；`lowered[1]` 新值 move（`mark_operand_moved`）；`ret = new_live_temp(T)`；`Assign { ret, MemReplace{...} }`；返回 `Use(ret)`。`mem_swap`：两参数解引用地点；`Assign { unit_tmp, MemSwap{...} }`；返回 `Const(Unit)`。
- `crates/l-mir/src/verify.rs`：`used_locals`（place 根 + value / a、b）、`rvalue_ret_ty`（`MemReplace → ty`；`MemSwap → ret`）。
- `crates/l-mir/src/dce.rs`：读/写标记（`place` 写 + `value` 读；`a`/`b` 写）与 `operand_is_pure` = false。
- `crates/l-mir/src/print.rs`：`mem_replace(place, value)` / `mem_swap(a, b)`。
- `crates/l-codegen-llvm/src/emit.rs`：`MemReplace`（load old → store new；返回 old）/`MemSwap`（load a/b 各一次 → 交叉 store；返回 void）。
- `crates/l-borrow/src/move_check.rs`：`MemReplace`/`MemSwap`——`&mut` 操作数根按 move 消费（`&mut T` 非 Copy；重引用局部按 move 追踪）；新值 move 进目标（owned 来源被标 moved；`*r` owned 来源 → `E-MOVE-OUT-OF-REF`）。
- `crates/l-borrow/src/check.rs`：`check_reads_in_rvalue`——`MemReplace`：经引用写 `*place`（`check_write_place`）+ 新值移动冲突（`check_move_or_read_operand`）；`MemSwap`：两处写；数据引用事实/操作数收集（`MemReplace` 收 `value`；`MemSwap` 无）。
- 文档：03（BI-31/32、计数 32）、18（BI 索引 32 条 + 内建函数行）、10（2 行）、17（L372/L664）、22（GAP-03 行）、三环（GL-04c 行）、R7 证据 R10 附注、21 §300、P-67。
- 诊断码仍 **102**；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 均未加新诊断码。

## 4. 测试（`crates/lanc/tests/replace_swap.rs`，2 项）

`mem_replace_moves_old_out_and_swaps_without_dropping`（16 正例，`--run` 0 + MIR/IR 计数）：
1. 替换 String：`old` 返回 4、`s` 变 2；MIR `mem_replace` 1、`drop(` 2；IR main drop 2；**`mem_replace` 在首个 `drop` 之前**（替换前不析构旧 s）。
2. 交换两 String：长度对调；MIR `mem_swap` 1、drop 2；IR 2。
3. 替换整个 H2：旧值返回；drop 2（h、old）；IR 2。
4. 字段 ops：`mem_replace(&mut h.s, ...)` + `mem_swap(&mut h.s, &mut h.x)`（两不同字段同时 `&mut`）；drop 2（old、h）。
5. Vec 交换：长度对调；drop 2（v、w）。
6. Box 交换：`*a`/`*b` 长度对调；drop 2（a、b）。
7. 数组元素交换（Copy）：`arr[0]`/`arr[1]` 对调；无 drop。
8. 解引用：`mem_replace(&mut *r, ...)`（r: `&mut String`）；`s` 变 3、`old` 2；drop 2（old、s）。
9. Copy：`mem_replace(&mut x, 2)` → old 1、x 2；`mem_swap(&mut x, &mut y)`；无 drop。
10. 循环内 3 次 swap：结束后长度对调；drop 2（a、b）；MIR `mem_swap` 1。
11. 移动来源：`mem_replace(&mut s, h.s)`（h.s 移进 s）；drop 3（old、h.x、s；h.s 已 move）。
12. 链式：swap 后 replace；drop 3（old、a、b）。
13. 两字段各 replace：`old1`/`old2`/`h` → drop 3；MIR `mem_replace` 2。
14. 嵌套字段 `o.i.a`；drop 2（old、o）。
15. 跨字段移动：`mem_replace(&mut h.s, h.x)`；drop 2（old、h.s；h.x 已 move）。
16. Copy 自别名：`mem_replace(&mut x, x)` → old 1、x 1；无 drop。

`mem_replace_and_swap_reject_invalid_uses`（17 负例 + 1 正例回归）：
- 值类型不匹配（`mem_replace(&mut s, 5i64)` → `E-TYPE-MISMATCH`「第二个参数需要 `String`」）；
- 首参非 `&mut T`（`mem_replace(s, ...)` → 「第一个参数必须是 `&mut T`」）；
- swap 类型不同（String vs i64 → 「两个参数必须是同一个 `T`」）；swap 首/次参为 `&T`（「第一个/第二个参数必须是 `&mut T`」）；
- arity：`mem_replace` 1 参、`mem_swap` 1 参 → `E-CALL-ARITY`；
- `T` 含引用：`mem_swap(&mut r, &mut q)`（r/q: `&mut String`）、`mem_replace(&mut r, &t)`（r: `&String`）→ `E-UNSUPPORTED`「含引用类型」；
- owned 自别名：`mem_replace(&mut s, s)`（「不能把同一局部自己换进同一地点」）、`mem_replace(&mut h.s, h.s)`（「字段 `s`」）、`mem_swap(&mut s, &mut s)`、`mem_swap(&mut h.s, &mut h.s)` → `E-BORROW-CONFLICT`；Copy 同址 swap `mem_swap(&mut x, &mut x)` 也拒绝；
- 旧值返回后 move 走再使用 → `E-USE-AFTER-MOVE`；移动来源移两次 `mem_replace(&mut s, g)` ×2 → `E-USE-AFTER-MOVE`；`mem_replace(&mut h, *r)`（owned 解引用来源）→ `E-MOVE-OUT-OF-REF`；
- 回归：`replace+swap` 字段正例仍 `--run` 0。

定向：`--test replace_swap` **2/2**（12.28s）。

## 5. 回归、precheck、门（回填占位；按实测填）

- **precheck 1（2026-12-20 13:30:18–13:34:57，≈279s；开跑 `fb0e2e3`（417 证据；含修复 AI 416/417），结束 `0158b1f`（418 索引；含 418）**：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **65 行 / 916 passed / 0 failed / 1 ignored**（`checks` 381/1 ignored、`cli` 60、`test_cmd` 25、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；418 于 checks 跑完后落盘，门里为 382）。
- **官方门（尝试 1：2026-12-20 13:34:57–13:44:48，开跑 HEAD `0158b1f`（418 索引；含修复 AI 416–418；树含 R10 未提交改动 + 修复 AI WIP）；默认 target、串行；窗内 419–420 及 421 docs 落盘 → 门末/最终 `f81e46c`（420 证据；421 仅 docs））**：**exit 0 / 1615 passed / 0 failed / 6 ignored / 132 result 行 / 591.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；`checks` 382/1 ignored、`cli` 60、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；conformance 14/14（实测 1615；含 416–418 与 R10 2）。**P-51**：窗内 419（`eec0085`：`build --freestanding` 产物 `.elf`；`cli` 60→61、`bin` 63→64）、420（`ea52847`：`test --filter/--exact` 匹配多文件标签；`test_cmd` 25→26）落盘 → P-51c 时点 HEAD `f81e46c`（420 证据；421 为 docs）：先 `cargo build -p lanc` 再 touch `tests/cli.rs`/`tests/checks.rs`/`tests/test_cmd.rs` 跑 `--bin lanc` **64/64** + `--test checks` **382/1 ignored** + `--test cli` **61/61** + `--test test_cmd` **26/26**（exit 0）；**最终 1618 = 门 1615 + 419 `bin` 1 + 419 `cli` 1 + 420 `test_cmd` 1**；421 仅清单/发布核对 docs（无测试变化）。
- **P-51**：见上（窗内 419/420；P-51c `f81e46c`：bin 64 + checks 382/1 ignored + cli 61 + test_cmd 26；421 docs 无测试）
- 测试总数：**最终 1618 = 门 1615 + 419 `bin` 1 + 419 `cli` 1 + 420 `test_cmd` 1**；诊断码 **102**；内建名 **32**（BI-31/32）。
- **CI**：**R9 `a46faaa` ci success、`eaf0087` ci success**（release cancelled）；416/417/418 ci success；419/420/421 runs 写稿时 in_progress（由其跟踪）；**R10 推送后触发（pending；R11 回填）**。
- **提交/孤儿**：**`f43fc14`**（22 文件 +1270/−9；`l-hir` 3 + `l-mir` 5 + `l-codegen-llvm` 1 + `l-borrow` 2 + 新 `replace_swap.rs` + 证据/22/17/三环/10/03/18/21 §300/P-67/R7 附注）+ 状态提交（HANDOFF/manifest/交接/台账/hash/CI 回填）；**门后孤儿 0**。

## 6. 边界（如实）

- `T` 暂不含引用（`mem_replace`/`mem_swap` 的 `T` 为 `&T`/`&mut T`/含引用聚合 → `E-UNSUPPORTED`）；引用交换（如 `&mut &String`）待借用逃逸/别名分析。
- 自别名只静态判 `&mut local/field` 与同路径 Local/Field 链；`mem_replace(&mut *r, *r)`、`mem_replace(&mut arr[i], arr[i])`（动态下标）等保守不判（`&mut *r` 与 `*r` 同时出现还会命中 R4 的 `E-MOVE-OUT-OF-REF`）。
- 借用冲突沿用现有 `&mut` 临时实参边界：`mem_swap(&mut s, &mut s)`/`mem_replace(&mut s, s)` 由新原语显式拦；既有 `take2(&mut s, &mut s)`、`take2(&mut s, s)` 仍不报（既有语义，不属本轮范围）；`&mut s` 不要求 `let mut` 绑定（既有语义）——`mem_replace(&mut s, new)` 对 `let s` 也可用（只改值，不重绑）。
- `mem_replace`/`mem_swap` 不分配、不释放；`#[no_alloc]`/临界区 OK（不引入分配调用）。
- 旧值不 Drop 是语义（交给调用方）；若调用方丢弃结果（`mem_replace(&mut s, new)` 作为语句），旧值临时在语句末 Drop（正常）。
- 不实现：FnMut/FnOnce、下标移出/部分 move、`Box` 字段部分移动、`for` 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；raw 指针 `*p` 仍 GAP-04。
- **GAP-03 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；`tests` 以官方门为准。
