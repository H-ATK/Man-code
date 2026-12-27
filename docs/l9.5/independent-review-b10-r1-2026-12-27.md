# 独立评审 B10-R1 复核：A40 族路径敏感计数**修复确认（C1/C2/C3/C7 等拒→允；仅 A40 族变化）**；A47 只读内层两次仍 FP；FN-2/嵌套/别名链**零回归**；无新 FN；运行时 A40 路径单次消费安全（`n=1`）；**B10-R1 CI 进行中、无 verify → 尚不能称 clean**；B10 1/40 非 B9；IR-83 OPEN（2026-12-27；D350/D354/D355/D357）

> 角色：独立评审 AI `independent-review`（task-114；L2 只读；只写 `docs/l9.5/independent-review-*`）。对象：**B10-R1** `d1ba3023`/回填 `72248415`（R41+ FP 收窄；A40 族 FIXED；A47 FP；B10 1/40；**B10 非 B9、不混入 B9 clean**）。基线：B9 40/40 收口、clean 36/40（R1–R32、R37–R40）；P36a clean/P36b 不 clean/P36c clean/P36 不 clean；B10-R1 后 B9 不变、IR-83 OPEN、P0 不 waiver。
> **独立复核结论**：
> - **A40 族修复确认**：`if c { r=f() } else { r=f() }`、提前返回守卫、`if/else` 各 return、分支 alias 各一次、分支内 `let g=f; g()` 等 **R39 拒→B10-R1 允**（与我自建 14 例一致；Rust 全允）；R37 `L7`、R39 `M7`、R37 4 例、R37b 2 例、我 `inner_if_else_in_outer` 均 1→0。
> - **仍拒（与 Rust E0382 对齐）**：顺序两次、join 后再用、分支后用、同分支两次、循环块、`while f()>0 { c=1 }`、`loop { if f()>0 { break } }`、短路两次、alias 后再用等。
> - **A47 仍 FP**：只读内层闭包顺序用两次仍拒（Rust 允）；但 `if/else` 只读内层各一次已随 A40 修复变允（FP 收窄，非 FN）。
> - **FN-2/嵌套/别名链零回归**：r38（13）、r34（16）、r35（13）、r39 FnA/FnB/alias-chain/循环/内层两次探针全部保持拒；r37/r38/r39 仅 A40 预期变化；`r38fn/fn2` 0 diff。
> - **运行时安全**：`if/else` 单次消费 `n=1, a0=33`；提前返回 `n=1, a0=33, y=7`；`loop { f(); break }` `n=1, a0=33`；branch-alias 仅执行分支 `n=0, r=9`；无重复 push/无别名。
> - **未发现 B10-R1 新 FN/P0**；**B10-R1 尚不 clean**：B10-R1 自身 CI `52088269927`（`d1ba3023`）/回填 `72248415` run `52088293069` 快照时 **in_progress**；B10 verify 未做；按 D293/D320 先 CI+独立/verify+回填再判 clean；**B10 1/40**；**B10 非 B9，不改变 B9 clean 36/40**；**IR-83 OPEN**；无新 IR/P0 族；不预判 v57；不发布；P0 不 waiver；L2。

## 1. 变更审计（`d1ba3023`；`crates/l-borrow/src/check.rs` +82/-…；`borrow_soundness.rs` +44；矩阵 110 行）

- **改动**：`check_closure_consumption` 的使用计数由扁平“出现次数 >1 即拒”改为 **CFG 前向 may-count**：
  - 每块记录 `block_use[b][local]`（语句 RHS + `SwitchInt` 判别式/`Return` 值中可消费闭包局部的使用次数）；循环块（可从自身到达自身）中的使用记入 `looped_locals`。
  - `in_max[b][local]` = 任一到达 b 的路径上已用次数最大值（cap 2）；块内累加、后继取 max；`guard<64` 迭代上限。
  - 仅当某路径总使用 ≥2，或使用位于循环块（`looped`）才拒；分支互斥各一次 → join=max(1,1)=1 → 允；提前返回 return 块无后继 → 其余路径计 1 → 允。
- **不变量保持**：可消费集合/别名/嵌套不动点/闭包体内 cap 种子（R37–R39）未改；只改计数/判定；`let g=f` 等别名仍计 f 使用、g 自身使用另计。
- **代码复核意见（非 FN；观察）**：①may-count 不跟踪“该路径是否已移动”，方向保守（只放开互斥分支/提前返回）；②`guard<64` 有界迭代：对反序超长（>64 块）控制流理论上可能欠传播（源/MIR 顺序通常前向，1–2 轮收敛；未构造出欠传播 FN，记为低风险实现注记，建议后续可改 worklist/无界到不动点）；③循环块判定“可到达自身”与 Rust 回边语义一致（`loop { f(); break }` 无回边 → 允，Rust 允；`while f()>0 { c=1 }` 有回边 → 拒，Rust E0382）；④`SwitchInt` 条件与 `Return` 值已覆盖；本 MIR 调用在语句 RHS，已由 `used_locals` 覆盖。
- **矩阵/计数**：110 行（`CLOSED 81 / FP 10 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 9`）；A40=FIXED B10-R1；A49=CLOSED；A47=FP；`borrow_soundness` 169；总测试 1901；evidence 129/1905/6/1899/1901；R-12 11/11（`FE522860B20647BC`）；示例 19；`real_bench`；17 套件；clippy（取自 R1 报告；我未重跑门/CI）。

## 2. 独立验证（B10-R1 构建；`%TEMP%\ir-p34-b10r1` / `ir-b10r1-target`；R39 对照；Rust 1.100.1）

### 2.1 R39 → B10-R1 探针对照（仅 A40 预期变化；零回归）
- `probes/b10r1`（26）：`C1_if_else_each_once`、`C2_early_return_guard`、`C3_alias_each_branch`、`C7_both_return` **1→0**；C4/C5/C6/C8/C9/C10/C11/C12 与 A/B 探针不变（拒/允按预期）。
- `probes/r37`（24）：仅 `L7_else_branch_both` **1→0**；`probes/r39`（24）：仅 `M7_if_else_return` **1→0**；`P7`（A47 只读内层两次）不变（拒）；`probes/r38`（13）、`r34`（16）、`r35`（13）**0 diff**。
- 自建旧集：`ir-p36c-r37` 仅 4 例 A40 1→0；`r37b` 仅 2 例 A40 1→0；`r39` 仅 `inner_if_else_in_outer` 1→0；`r39b`、`r38`、`r38fn`、`r38fn2` **0 diff**（FN-2/FnA/FnB/嵌套/别名链/内层两次保持拒）。

### 2.2 A40 族（允；Rust 允）
`if c { r=f() } else { r=f() }`；`if c { return f() } f()`；`if c { return f() } else { return f() }`；`if c { let q=f(); return q } f()`；分支内 `let g=f; g()` 各一次；`if c { let g=f; return g() } f()`；`if c { z=f(); return z }`；`if c { z=1 } else { z=f() }`；嵌套闭包体 `if/else` 各一次；`loop { f(); break }`；`while f()>0 { break }`；`if c { return f() } let y=f(); y`；`loop { let g=f; ... }` 边界——**Man 允、Rust 允、运行时单次**。
- 对照 `let g=f; if c { g() } else { f() }`：Man **拒**（f 别名 + else 调用=2）/Rust E0382 → 对齐拒（非 FN）。

### 2.3 A40 修复后的拒绝边界（Man 拒；Rust E0382）
顺序两次；`if c { z=f() } z=f()`；`if/else` 各一次后再 `f()`；同分支 `f()+f()`；循环内（含条件/循环体）；`while f()>0 { c=1 }`；`loop { if f()>0 { break } }`；`if f()>0 || f()>0`；`let g=f; if c { g() } else { g() }; g()`；`if c { return f() } f(); f()` 等——**全部 Man 拒/Rust E0382 对齐**。

### 2.4 A47 / 只读内层
- `let r=...read; let g=|| { let a=r(); let b=r(); a+b }; g()`：Man **拒**（A47）/Rust 允 → **仍 FP**（非 FN；安全）。
- `let r=...; let g=|| { if c { let a=r(); return a } let b=r(); b }; g()`：Man **允**（B10-R1 收窄）/Rust 允 → A47 FP 部分收窄。

### 2.5 FN-2/嵌套/别名链（保持拒；零回归）
`FnA`（内层两次）、`FnB`（别名链后嵌套）、三层别名链、`h(); x()`、`chain2/3/4_once` 允、`chain4_twice` 拒、`alias_then_inner_twice` 拒、`h_uses_inner_twice`/`outer_alias_twice`/`inner_x_twice_outer_once` 拒、`two_roots_once` 允/`two_roots_outer_twice` 拒、`loop { f(); break }` 允、`nested_break_loop_inner` 允——与 R39 一致（0 diff）。
- 自建 `REJ_fnA_inner_twice` 拒；`REJ_A47_readonly_twice` 拒；A40 嵌套闭包 `A40_nested_closure_ifelse` 允；`A40_outer_loop` 允。

### 2.6 运行时（安全；`--run`）
- `f=|| { vec_push(vv, sa.w); 1 }`：`if/else` 各一次（c=0）→ `n=1 a0=33 r=1`；提前返回（c=0）→ `n=1 a0=33 y=7`；`loop { f(); break }` → `n=1 a0=33 r=3`；branch-alias（c=0 走 else）→ `n=0 r=9`。**每条执行路径至多一次消费，无重复 push/无别名**。

### 2.7 Rust 对照（20 例）
- 允：A40 全部 + `let g=f; if c { g() } else { g() }` + `if c { let g=f; z=g() } else { z=f() }` + A47 只读两次/ifelse + `loop { f(); break }` + `while f()>0 { break }` + `if c { return f() } f()`。
- 拒：E0382 = 顺序/join/分支后/同分支/loop 条件/短路两次/alias 后再用/`let g=f; if c { g() } else { f() }` 等。
- 唯一 Man 拒/Rust 允=A47（只读内层顺序两次；FP）；**无 Man 允/Rust 拒的新 FN**。

## 3. 状态/边界（诚实）

- **B10-R1**：A40 族 FIXED（独立确认）；A47 FP（顺序只读内层两次；if/else 已允）；无新 FN/P0；回归保持（r37/r38/r39/r34/r35、FN-2 全部）；B10 1/40；**B10 非 B9、不改变 B9 40/40 收口/clean 36/40/P36 结论**；矩阵 110 行；borrow 169；测试 1901。
- **clean 状态**：**B10-R1 无 clean 声明**——自身 CI 快照 `in_progress`（`52088269927`/`52088293069`）；B10 verify 未做；B10 1/40；B10 仍 40 轮进行中；不预判 B10 后续、不预判 v57；不发布；P0 不 waiver；L2。
- **IR-83**：**保持 OPEN**（Lead 决定留到 Gate-L/GAP-03 收口阶段；FN-OPEN 0；B10-R1 为 FP 收窄、非新 FN/P0 族、不关 IR）；P0 不 waiver；不新开 IR/P0 族。
- **后续建议**：①B10-R1 CI 绿后由 verify 独立核 + Lead/independent 批次复核再判 clean；②B10 R2+ 优先 P0/GAP-03 残余（A47 只读内层需区分只读/可消费；A16/D10 重借用；E5/E6；形参闭包/跨函数）+ GAP-07/GL-04d + GAP-25/GL-11j + GL-04c（见 Gate-L readiness 报告）；③B10 非 B9，不混入 B9 clean。
- 限制：未重跑全量门/CI；仅独立构建/探针/Rust 对照 + 代码审计；CI 状态为 17:35 快照；不代签/不关 IR/不发布。

## 4. 证据

- 构建/探针：`%TEMP%\ir-p34-b10r1`（`d1ba3023`）、`ir-b10r1-target`；`ir-b10r1`（自建 A40/A47/FN-2/边界/运行时）；`ir-b10r1-rust`（Rust 对照）；R39 对照 `ir-p34-r39b-target`。
- 探针：`docs/l9.5/p36-rust-diff-probes/b10r1/`（C1–C12、A/B）、`r37/`、`r38/`、`r39/`、`r34/`、`r35/`；报告 `docs/l9.5/b10-r1-path-sensitive-closure-consumption-2026-12-27.md`；矩阵 `docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`（110 行）；台账 `docs/l9.5/mainline-40-rounds-2026-12-27-b10.md`；verify task-115 `verify-gate-l-other-key-blocks-t115-2026-12-27.{md,json}`（B10 CI 快照 in_progress）。
- 限制：B10-R1 CI/verify 未完成；未运行全量门；不宣称 B10-R1 clean/P36/B9 clean 40/40/Gate-L/1.0；不预判 v57；不发布；P0 不 waiver；L2。
