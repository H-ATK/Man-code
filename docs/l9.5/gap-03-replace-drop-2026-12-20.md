# GAP-03 主线新一批 R7（2026-12-20）：赋值/替换旧值析构（GL-04a/GL-11c）+ `*b = …` 非 Copy 写回 + 未初始化使用拒绝（新码 `E-UNINIT-USE`=102）

> 新一批 40 轮（用户 2026-12-20 08:14“继续。每轮结束后自动下一轮。直接开40轮”）**R7/40**；GAP-03 第五刀 / GL-04a 收口。前置：R1 enum match（`f65c10a`）、R2 user_read/write_checked（`58b0e8b`）、R3 GAP-25 十路（`b0cad23`）、R4 引用后移出（`122c1c6`）、R5 闭包 owned + dyn 借用（`043d5fd`）、R6 引用装聚合借用跟踪（`27ffe06`）。
>
> 本轮补「赋值/替换旧值不析构」：`s = new`、`h = H(..)`、`h.s = new`、`*r = new`（`&mut T`）、`r.s = new`（经 `&mut`）、`*b = new`（`Box` 非 Copy 写回）此前**旧值堆泄漏**（`*b = …` 直接 `E-ASSIGN-IMMUTABLE`）；并补未初始化使用拒绝（`&x`/`&mut x`/`*p` 对 `let mut x: T` 未赋值局部 → 新码 `E-UNINIT-USE`=102）。**仍不做** `*r` replace/swap 原语、`Vec<String>` 下标写（用 `vec_set`）、部分初始化聚合借用/剩余字段、方法接收者/普通读取未初始化、raw 指针未初始化；**GAP-03 仍 🟡、Gate-L 未过、无发布**。

## 1. 旧代码实测（R7 前探针）

| # | 程序 | 旧 `--check` | 旧 `--run` | 旧 MIR/IR | 性质 |
|---|---|---|---|---|---|
| a1 | `let mut s = string_from("aaaa"); s = string_from("bb")` | 0 | 0 | `_1 = string_from(..); _1 = string_from(..)`（无 drop） | 旧 String 堆**泄漏** |
| c6 | `let mut h = H(string_from("aaaa"), 1); h = H(string_from("bb"), 2)` | 0 | 0 | `_1 = aggregate H{..}; _1 = aggregate H{..}`（无 drop） | 旧 H.s 泄漏 |
| b2 | `let mut h = H(..); h.s = string_from("bb")` | 0 | 0 | `_1.s = string_from(..)`（无 drop） | 旧字段泄漏 |
| b1 | `let mut s = ..; let r: &mut String = &mut s; *r = string_from("bb")` | 0 | 0 | `_3.* = string_from(..)`（无 drop） | 旧 `*r` 泄漏 |
| b3 | `let mut b: Box<String> = box_new(..); *b = string_from("bb")` | **1** | — | `E-ASSIGN-IMMUTABLE`「Box 元素是非 Copy 有析构值：`*b = …` 写回暂不支持（用 `box_take` 取回后重新 `box_new`）」 | 功能缺失 |
| u1 | `let mut s: String; let r: &mut String = &mut s; *r = string_from("abc")` | 0 | 0 | — | 借用未初始化局部（旧值将被析构） |
| u2 | `let mut s: String; let r: &mut String = &mut s; string_len(*r)` | 0 | **1** | — | 读未初始化（静默垃圾） |
| g1 | `let mut b: Box<String>; *b = string_from("x")` | 0 | **5（非 0 异常退出）** | — | 写穿未初始化 Box 指针 |
| g2 | `let b: Box<i64>; return *b` | 0 | 0 | — | 读未初始化 Box（garbage） |
| g3 | `let r: &i64; return *r` | 0 | 0 | — | 解引用未初始化引用 |

（a1/c6/b2/b1 的旧 `--run` 0 是**泄漏**不是正确性证据；看 MIR 无旧值 drop。）

## 2. 修

### 2.1 赋值/替换先析构旧值（`l-mir/src/lower.rs` `HirStmt::Assign`）

- **先求值 RHS 到临时**（`new_live_temp` + `Assign`）——RHS 可借用旧目标（`*r = string_from(&*r)`、`s = string_from(&s)`）或移走旧目标（`s = idstr(s)`、`h = H(h.s, 2)`）。
- **`drop_old_for_assign(target)`**（目标 `needs_drop` 且已初始化且非自赋值）：
  - 整根局部（`s`/`h`）→ 复用 `emit_remaining_drops`：整根未 move → `Drop { place }`；部分字段 move → 只 drop 剩余 owned 字段（`h = H(h.s, 2)` 不双析构 h.s）；整根已 move → 跳过（`s = idstr(s)`）；
  - 字段/下标/解引用（`h.s`、`r.s`、`*r`、`*b`）→ 路径（或祖先）未 move 则 `Drop { place: target }`（`*r`/`*b` 经 `place_addr` 取地址后调 glue）。
- **再 move 临时 → 目标**（`mark_place_moved(tmp)`；目标 `unmark_place` + 重新初始化）→ 作用域末只 drop 新值。
- **自赋值**（`s = s`、`h.s = h.s`，同地点同路径）走旧 no-op 路径（不 drop、不双析构）。
- **初始化跟踪**（`FnBuilder.initialized: Vec<bool>`）：`new_local` 默认 true（参数/捕获/for·match 绑定/临时/构造器自己赋值的局部）；`HirStmt::Let` 无初值（`let mut x: T`）置 false；整体赋值后置 true。`emit_remaining_drops` 对未初始化局部直接跳过（避免对未初始化字段调 drop glue；已初始化字段保守泄漏、不静默错值）。`let mut s: String; s = a; s = b` → 首次不 drop、第二次 drop 旧值。
- **`*b = new`（Box 非 Copy 写回）**：`l-hir/src/check.rs` 去掉 `needs_drop` 拒绝分支（`place_mutability` 对 `*b` 恒 `PlaceMut::Yes`，仍要求 `let mut b`）；lowering 先 `Drop { place: *b }` 析构旧元素、再存入新值（**复用 box 分配**；`box_take` 仍是取回所有权+释放 Box 的出口）。`*b` 读非 Copy 值仍 `E-UNSUPPORTED`（`&*b` 借用读 / `box_take` 移出）。
- **`move_check.rs`**：整根目标曾 move/drop 后可**重新初始化**（`reinit = !ancestor_moved && overlap`，去掉 `!tpath.is_empty()` 限制；Rust 语义 `drop(s); s = new` / `let g = s; s = new` / `s = idstr(s)` 合法）；祖先被 move 时写字段（`let g = h; h.s = new`）仍 `E-USE-AFTER-MOVE`。

### 2.2 未初始化使用拒绝（新码 `E-UNINIT-USE`=102）

- `l-frontend/src/diag.rs` 新增 `UNINIT_USE = "E-UNINIT-USE"`（`codes::ALL` 101→**102**：`E-*` 99 + `W-*` 3）；`docs/l2/diagnostics.md` 加行；18 §3.0 由 `scripts/gen-diag-list.ps1` 重生成（E-UNINIT-USE 第 94 行；18 计数更新 102）。
- 触发（`lower.rs`，`E-UNINIT-USE`）：
  - 借用 `&x`/`&mut x` 的根局部未初始化（`let mut s: T` 未赋值；含 Copy `let x: i64`；含部分初始化聚合 `let mut h: H; h.s = ..; &h.s` 保守拒绝）→「不能借用未初始化的局部 `name`：先初始化或整体赋值后再借用」；
  - 解引用 `*p`（值读 / 写目标 / `&*b` / `&mut *b`）的根局部未初始化 →「不能解引用未初始化的局部 `name`：先初始化或整体赋值后再解引用」；`*((p as usize) as *mut T)` 等 base 为临时/已初始化指针不受限。
- 目的：保证「`*r = new` 先析构旧值」的旧值确实已初始化（`&mut` 未初始化本地被拦）；同时把 `*b` 写穿未初始化 Box 指针（旧 run 5）、读未初始化 Box/引用从「静默垃圾」变成编译错误。
- 仍不做：未初始化读取（`string_len(s)` 直接读）与方法接收者自动借用仍属 GAP-04 边界；部分初始化聚合的借用保守拒绝（先整体初始化）；`for` 循环变量借用仍走旧保守冲突（`&i` → E-BORROW-CONFLICT，既有行为未改）。

## 3. 测试与证据

- 新测试文件 `crates/lanc/tests/replace_drop.rs`（**2 项**）：
  - **`reassign_and_replace_drops_old_value`**：13 组正向（全部 `--run` 0）——① 局部 String 连续两次重赋值（MIR `drop(_1)` ×3 且在重赋值 store 前；IR main drop 调用 = 3）；② 整体 struct 重赋值（2）；③ 字段重赋值 `drop(_1.s)` 先于 `_1.s =`（2）；④ 经 `&mut H` 字段 `r.s = new`（`drop(_0.*.s)`；main=1）；⑤ `*r = new` + `*r = string_from(&*r)`（RHS 先于 `drop(_3.*)` 求值；main=3）；⑥ `*b = new`（`drop(_1.*)` 先于 `_1.* =`；`box_take` 仍可用；main=3）；⑦ `*b = new`（`Box<H>`；main=2）；⑧ `let mut s: String` 无初值首次不 drop、第二次 drop（main=2）；⑨ 循环内重赋值（循环体+末 2 处 drop）；⑩ 部分 move 后整体重赋值 `h = H(h.s, 2)`（只末 drop 1；不双析构）；⑪ 自赋值 `s = s`/`h.s = h.s`（no-op，只末 drop）；⑫ RHS 移走再赋回 `s = idstr(s)`（只末 drop 1）；⑬ `Vec<String>` `vec_set`/`vec_clear`（IR 含 `@__man_vec_set_2`/`@__man_vec_drop_elems_2`）。
  - **`uninit_use_rejected_and_borrow_after_init_allowed`**：9 负例（`E-UNINIT-USE`：`&s`、`&mut s`、Copy `&x`、部分初始化 `&h.s`、未初始化 `*b = new`、读 `*b`、读 `*r`、`&*b`；`E-ASSIGN-IMMUTABLE`：不可变 `*b = new`「Box 绑定没有用 `let mut` 声明」）；3 正例 `--run` 0（先赋值后 `&s`/`&mut s`/`*q = new`；match 绑定局部 `lenref(&v)`；已初始化 Box 的 `&*b` 读 + `*b = new`）。
- 定向：`cargo test -p lanc --test replace_drop` **2/2**（5.69s）；`-p l-frontend`（contract 31）/`l-borrow`/`l-mir` 单测全过；旧代码为泄漏/放行/`E-ASSIGN-IMMUTABLE`（非旧 FAILED 测试）。
- 回归：`checks` **372 passed/1 ignored**（160.49s）+ `enum_drop`/`move_borrow`/`move_out_of_ref`/`closure_owned_capture`/`ref_container_borrow`/`box_heap` 等 precheck 全过（868 passed / 0 failed / 1 ignored）；`box_heap` 的 `box_write_owned` 负例按 R7 更新为「不可变 Box 写回」（非 Copy `*b = new` 已支持）；`field_moves` 3 项全过（按 R7 后 MIR 编号更新 `drop(_15.x)`→`drop(_16.x)`、`drop(_19)`→`drop(_20)`，补 `!drop(_16)`；R7 重赋值临时局部使 r/m 编号后移——MIR 断言别写死易变编号）。
- **precheck**（2026-12-20 10:58–11:02，**207.2s**；树 `72bc00f`（含修复 AI 379–381：`checks` **372**/1 ignored、`test_cmd` **25**、`cli` 36；380 `lsp` 7 不在 precheck；**382 收口文档在 precheck 后、门前落盘**）+ R7）：`cargo check -p lanc --target x86_64-unknown-linux-musl` 0；`l-frontend`（含 contract 31）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 单测、`--bin lanc`（63）、`lanc`（`checks` 372/1 ignored、`enum_drop`、`move_borrow`、`move_out_of_ref`、`closure_owned_capture`、`ref_container_borrow`、`replace_drop`、`hashmap`、`user_copy`、`user_ptr`、`user_range`、`user_rw_checked`、`audit_cap`、`cap_lifecycle`、`box_heap`、`test_cmd` 25、`cli` 36）全过 → **60 result 行 / 868 passed / 0 failed / 1 ignored**；`clippy` 0；`fmt --check` 0；`replace_drop` 2/2（5.69s）；`box_heap` 按 R7 更新后过（`box_write_owned` 负例改「不可变 Box 写回」）。
- **门尝试 1 失败（2026-12-20 11:02–11:10，开跑 HEAD `e484e23`（382 收口；含修复 AI 379–381）+R7）**：`cargo test` 失败于 `field_moves::independent_field_moves_reinit_and_copy_field_calls_run`（MIR 断言写死局部编号 `drop(_15.x)`/`drop(_19)`；R7 `q.s = new` 经临时局部使 r/m 编号后移为 `_16`/`_20`）→ 更新断言（`_16.x`/`_20` + 补 `!drop(_16)`）后 `field_moves` 3/3 过；其余套件门内已过（checks 372/1 ignored、conformance 14/14、dap 102、cli 36、lsp 7、fmt 7、test_cmd 25、bin 63）；`06d0536`（修复 AI 383 待修清单瘦身，docs only）在门期间落盘。门尝试 2（回填）。
- **官方门（尝试 2：2026-12-20 11:11:16–11:20:25，开跑 HEAD `582dd30`（383 证据；含修复 AI 379–381；树含 R7 改动）；默认 target、串行）**：**exit 0 / 1572 passed / 0 failed / 6 ignored / 129 result 行 / 549.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（2.04s）；checks 372/1 ignored、cli 36、dap 102、lsp 7、fmt 7、test_cmd 25；conformance 14/14（147s，十路）；**1572 = 门快照基线 1570 + R7 2**（按门实测校准；cargo workspace 1570 + 2 显式 ignored）。**P-51**：窗内 384（`d9bcd27`：单文件模式互斥校验 + `--run -o <相对名>` 运行路径；cli 36→38）、385（`ecadc15`：单文件选项解析缺口 + `--run` 只跑宿主非裸机；cli 38→40）、386（`97f0853`：`lanc dap` 拒绝多余参数；cli 40→41）落盘（均含产品代码 `cli.rs`/`main.rs` + `tests/cli.rs`）→ 门末 HEAD `97f0853`；最终 HEAD `97f0853` 先 `cargo build -p lanc` 再 touch `tests/cli.rs`/`tests/test_cmd.rs` 跑 `--bin lanc` **63/63** + `--test cli` **41/41** + `--test test_cmd` **25/25**（全过 exit 0）；**最终 1577 = 门 1572 + 384 cli 2 + 385 cli 2 + 386 cli 1**。
- 测试总数：**门 1572**（= 门快照基线 1570 + `replace_drop` 2；按门实测校准；cargo workspace 1570 + 2 显式 ignored）→ **最终 1577**（门 1572 + 窗内 384 `cli` 2 + 385 `cli` 2 + 386 `cli` 1）；诊断码 **102**（`E-*` 99 + `W-*` 3）。
- **CI**：**R6 `618f8ce` ci success**、`68b5866` ci success（R6 收口已核验）；`e484e23`（382 收口）ci success、`06d0536`（383 清单瘦身）ci success；修复 AI 379–386 runs 写稿时 in_progress（release 部分 cancelled/pending，由修复 AI 跟踪）；**R7 推送后触发（pending；R8 回填）**。
- **提交/孤儿**：**门后孤儿 0**；提交 **`f7d416c`**（16 文件 +860/−41；`lower.rs`/`move_check.rs`/`check.rs`/`diag.rs` + 测试（新 `replace_drop.rs`、更新 `box_heap.rs`/`field_moves.rs`）+ 证据 + 22/17/三环/10/18/21 §297/l2/P-64）+ 状态提交（HANDOFF/manifest/交接/台账/hash/CI 回填）。

## 4. 边界（如实）

- `Vec<String>` 下标写 `v[i] = owned` 仍 `E-UNSUPPORTED`（`vec_set` 已按元素析构旧值；`vec_clear`/`vec_free`/`vec_pop`/`vec_remove`/`vec_swap_remove`/`vec_retain` 的 owned 元素语义 R225–R227/R260 已有）。
- 部分初始化聚合：`let mut h: H; h.s = a;` 之后不自动 drop 剩余（避免 garbage drop；已初始化字段保守泄漏），`&h`/`&h.s` 保守 `E-UNINIT-USE`（先整体初始化）。
- 未初始化读取（`string_len(s)` 直接读）、方法接收者自动借用、`for` 变量借用（旧保守冲突）、raw 指针/`unsafe` `*p` 未初始化仍是 GAP-04 边界。
- `*r` replace/swap 原语（`swap(*r, v)`）、`Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、FnMut/FnOnce、线程/锁/SMP/litmus、OQ-U-07/08/09 仍缺（D90：全部 1.0 必做）。
- 旧代码 `--run` 0 的泄漏场景不声称旧「FAILED」；`*b = new` 旧为明确 `E-ASSIGN-IMMUTABLE`；未初始化 `*b` 写旧 `--run` 5。
- **D90（`e878a7d`；用户 10:34「D90 已批：全部功能不后置」）**：1.0/Gate-L 全部功能必须实现、不后置/不省略；上述「仍缺」均为 1.0 必做项。

## 5. R9 修正（2026-12-20 晚些；见 `gap-03-partial-init-2026-12-20.md` / P-66）

- R9 发现 R7 时点 lowering 的条件 `return` 状态污染：`if c { return }` 的 `release_all_locals` 全局置 `live=false` → 落空路径漏 Drop。R7 本文件里的 drop 计数（a1=3 等）是「return 块 + 重赋值」而非「重赋值 + 末 drop」；R9 修后计数变化（a1 3→6、a2 2→3、a3 2→3、a4 main 1→2、a5 3→5、a6 3→4、a7 2→3、a8 2→4、a9 2→4、a10 1→2、a11 2→5、a12 1→2），`replace_drop.rs` 断言已按修后更新。
- R9 起 `&h.s`（`h.s` 已初始化、根未整体初始化）合法（字段级部分初始化）；R7 负例 `borrow_partial_struct` 改为 `&h.k` 未初始化字段负例。
- R9 起 match arm 的 bindings/`unbound`/`unbound_enum` 在 arm 结束即 Drop（R1「pattern binding 留到函数末」边界收口）；`enum_drop` 的 MIR payload 断言不变。

## R10 修正附注（2026-12-20）

R7 边界「`*r` 显式 replace/swap 原语」由新批 R10 落地：`mem_replace(&mut place, value) -> T`（旧值移出到结果、新值 move 进 `*place`；不析构旧值、不复制新值）与 `mem_swap(&mut a, &mut b)`（交换两处值；不析构/不复制）；BI-31/BI-32；MIR `Rvalue::MemReplace`/`MemSwap`；`T` 暂不含引用；owned 自别名 `E-BORROW-CONFLICT`；见 `docs/l9.5/gap-03-mem-replace-swap-2026-12-20.md`。R7 的 `*r = new`（先 drop 旧值再写）仍保持原语义，两者互补。
