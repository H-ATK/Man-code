# GAP-03 主线新一批 R4（2026-12-20）：禁止从引用/解引用后移出 owned 值（`*r`、`h.s` 经 `&`/`&mut`、`match *e`、`vec_push(v, r.s)`、`string_free(r.s)` 等）——新诊断码 `E-MOVE-OUT-OF-REF`（101）

> 用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮” → 主线**新一批 40 轮 R4/40**（P0 GAP-03 第二刀）。R1 修了 owned enum `match` 静态 move；R4 修“**从引用/解引用后移出/释放 owned 值**”——`let t: String = *r`、`let t: String = h.s`（`h: &H`/`&mut H`）、`match *e { E::Text(s) => s }`、`return h.s`、`consume(h.s)`、`W(r.s)`、`vec_push(v, r.s)`、`string_free(r.s)`、`vec_free(r.v)`、`box_take(r.b)`。**旧代码实测 `--check` 0、`--run` exit 116**（双 free/UAF）。R4 在 move 检查的每个 move 点拒绝（Rust E0507 语义），新诊断码 **`E-MOVE-OUT-OF-REF`**（诊断码 100 → **101**）。**GAP-03 仍 🟡、Gate-L 未过、无发布**。

## 1. 问题（旧代码实测：check 0 / run 116）

- 引用/裸指针/`Box` 解引用**不拥有**值；但此前 move 检查把“`Deref` 投影后的 owned 地点”当普通根局部处理（`place_key` 对非 `Field` 投影退化为根），移动时只标记根/不拒绝：
  - `let t: String = *r`（`r: &String`/`&mut String`）→ `_tmp = _0.*; _t = _tmp`，`t` 与新所有者/原所有者重复持同一 `String` 缓冲；
  - `struct H { s: String }` + `let t: String = h.s`（`h: &H` 或 `&mut H`；自动解引用）→ 同上；`h` 的所有者（调用方/外层）作用域末仍 drop `h`；
  - `match *e { E::Text(s) => s, ... }`（`e: &E`）→ 绑定 owned 载荷 = 从引用后搬出；
  - `consume(h.s)`（`h: &H`）、`return h.s`、`W(r.s)`、`vec_push(v, r.s)`、`box_new(r.s)`、`vec_set/vec_insert(v, i, r.s)`、`box_take(r.b)`、`cap_revoke(r.c)`；
  - `unsafe { string_free(r.s) }`/`vec_free(r.v)`（`r: &H`）：经引用**释放** owned 值 → 原所有者再次 free（旧代码 `string_free` 实测 `--run` 116；`vec_free` 旧代码 run 0 但同属双 free）。
- **旧代码探针实测（`%TEMP%\man_r4_probe`；R4 前）**：
  - `m4_uaf.man`（`steal(&h)` 后 `drop(t)`、再分配同尺寸字符串、`string_eq_str(h.s, "BBBBBB")`）→ `--check` 0、**`--run` exit 116**（UAF/堆破坏）；
  - `m15b_string_free_ref.man`（`unsafe { string_free(r.s) }`，`r: &H`）→ `--check` 0、**`--run` exit 116**；
  - `m17_push_ref.man`（`vec_push(v, r.s)`，`r: &H`）→ `--check` 0、**`--run` exit 116**；
  - `m1/m2/m3/m10/m11/m12/m6c`（`h.s`/`*r`/`h.s` 传参/`return h.s`/`W(r.s)`/`match *e`）→ `--check` 0、`--run` 0（Windows 堆对单次双 free 不立即崩，但 MIR/IR 可见同一缓冲被两处 drop：`main` 里 `drop(h)` 调 `__man_drop_0 → __man_drop_1 → free(h.s)`，返回值 `t` 也 `__man_drop_1 → free`）。
- MIR 证据（`m1`）：`steal(h: &H)` 中 `_2 = _0.*.s; _1 = _2`；调用方 `main` 仍 `drop(_h)` → `free(h.s)` 两次。

## 2. R4 交付（如实边界）

### 2.1 新诊断码（`E-MOVE-OUT-OF-REF`，101）

- `crates/l-frontend/src/diag.rs`：`MOVE_OUT_OF_REF = "E-MOVE-OUT-OF-REF"` 进 `codes::ALL`（**100 → 101**：`E-*` 98 + `W-*` 3）；18 §3.0 由 `scripts/gen-diag-list.ps1` 重生成（101 行）。
- 文案：「不能通过引用/解引用移出 owned 值（`根名`）：引用/裸指针/`Box` 解引用不拥有该值；搬走或释放会让所有者与接收方重复析构」；help：只读用 Copy 读取或 `&T`（`let n = r.k`、`string_len(r.s)`）；要转移所有权请让所有者按值传参、`box_take`/`vec_remove`、或把值放进 `Box`/`Vec` 再取；`*r`/`h.s` 经 `&`/`&mut` 后不能直接搬出 owned。
- 语义 = Rust E0507（cannot move out of a shared/mutable reference / behind deref）；**拒绝而不是复制/泄漏**（旧代码是 double free/UAF，不是可容忍的保守行为）。

### 2.2 拒绝点（`l-borrow/src/move_check.rs`，新增 `derefs_place` = 地点含 `Projection::Deref`；`move_out_of_ref` diag）

| move 点 | Rvalue/上下文 | R4 前 | R4 后 |
|---|---|---|---|
| `let t = *r` / `let t = h.s` / `return h.s` | `Assign { value: Use(p) }`（owned 非 Copy 且源≠目标） | 标记根移走，放行 → 双 free | `E-MOVE-OUT-OF-REF`（不标移走） |
| 调用实参 `consume(h.s)`/`f(r.s)` | `Call` 用户函数（`Fn`/`Indirect`/`Closure`）owned 实参 | 标记移走 | `E-MOVE-OUT-OF-REF` |
| `W(r.s)`/`[r.s]`/枚举载荷 | `Aggregate` owned 字段 | 标记移走 | `E-MOVE-OUT-OF-REF` |
| `box_new(r.s)` | `BoxNew` owned 元素 | 标记移走 | `E-MOVE-OUT-OF-REF` |
| `box_take(r.b)` | `BoxTake` | 标记移走 | `E-MOVE-OUT-OF-REF` |
| `vec_push/set/insert(v, ..., r.s)` | `VecPush`/`VecSet`/`VecInsert` owned value | 标记移走 | `E-MOVE-OUT-OF-REF` |
| `match *e`/`match r.e` 绑定 owned 载荷 | `EnumPayload` owned（**仅** `Deref` 地点） | 标记 scrutinee 移走 | `E-MOVE-OUT-OF-REF`（不标） |
| `string_free(r.s)`/`vec_free(r.v)` | `StringFree`/`VecFree` | 标记移走 | `E-MOVE-OUT-OF-REF` |
| `cap_revoke(r.c)` | `CapRevoke` | 标记移走 | `E-MOVE-OUT-OF-REF` |

- 拒绝时**不标移走**：后续不再连锁误报 `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`（每条违规 move 各报一次 `E-MOVE-OUT-OF-REF`）。
- 只按 `Deref` 投影判定（`*r`、`h.s` 经 `&`/`&mut` 自动解引用、`*p` 裸指针、`Box` 解引用 — 后两者 `Box` 非 Copy 搬出在 HIR 已 `E-UNSUPPORTED`，不冲突）；**`Field`-only 的 owned 局部字段 move 不受影响**。

### 2.3 允许的相邻语义（不误伤；R4 实测）

- **引用只读**：Copy 字段/值（`r.k`、`*rx`、`b.k`）；`match *re { E::Text(_) => 1, E::Num(k) => k }`（Copy 载荷）；owned 字段经内置只读（`string_len(r.s)`、`string_len(*p)` — 内建不搬走/不释放；MIR `string_len(copy _4.*.s)` 无临时 drop）。
- **owned 局部的字段按值搬出**：`let t: String = h.s`（`h: H`）、`consume(h.s)`（`h: H`）仍允许（保守整根 move；剩余 Copy 字段可读；实测 `--run` 0、IR 仅一处 free）；`box_take(b)`（`b: Box<T>` 局部）允许；`match` owned 局部（`let m: E`）不变。
- **`&mut H` 下改字段**（`r.k = ...`）/`&r.s` 借用/`box_take` 取回等非“搬出 owned”操作不受影响。
- `Box` 非 Copy 字段/`*b` 搬出仍既有 `E-UNSUPPORTED`（`Box` 字段部分移动 = GAP-03 后续轮）。

### 2.4 仍不做/边界（如实）

- **`arr[i]`/下标移出 owned**（`let t: String = arr[0]`，`arr: [String; 2]`）：**不拒绝**——保守整根 move（`arr` 不再自动 Drop → 未移走元素泄漏；不 double free）；`arr` 后不可用（`E-USE-AFTER-MOVE`）或按 R14 规则；后续轮细化“下标移出/部分 move”。
- **owned 局部字段部分 move**：`let t = h.s` 后 `h` 整根不再自动 Drop → `h` 其余 owned 字段（若有）泄漏；`h` 的剩余 Copy 字段仍可读（R14 字段级 move）；不 double free。
- **闭包捕获 owned**（`E-CAP-COPY` 仍拒绝）、`Box` 字段部分移动/`*b = v`/`box_set`、按 arm 结束 Drop、多 owned 字段/变体细化、`&mut T` 替换/`swap`、`*r` 的显式“取走”原语（`replace`/`take`）仍缺。
- **线程/锁/SMP/litmus/happens-before 借用**仍缺；OQ-U-07/08/09 未决。
- 引用读 owned 后 `string_len(r.s)` 等**只读内置**安全（不搬走）；若未来新增“消费 String 的内置”（`string_free` 类），须同样进 move 点或 `E-MOVE-OUT-OF-REF` 守卫（R4 已覆盖 `string_free`/`vec_free`）。
- **GAP-03 仍 🟡**（P0 未关）；**Gate-L 未过、无发布**。

## 3. 测试与证据

- 新测试文件 `crates/lanc/tests/move_out_of_ref.rs`（**2 项**）：
  - **`moving_owned_out_of_reference_is_rejected`**：16 负例，均 `--check` exit 1 + `E-MOVE-OUT-OF-REF` + 文案 + 根名：`*r`（&String）、`*r`（&mut String）、`h.s`（&H）、`h.s`（&mut H）、`consume(h.s)`、`return h.s`、`W(r.s)`、`vec_push(v, r.s)`、`vec_set(v, 0, r.s)`、`vec_insert(v, 0, r.s)`、`match *e` 绑定 owned、`string_free(r.s)`（unsafe）、`vec_free(r.v)`（unsafe）、`box_take(r.b)`（unsafe）、`box_new(r.s)`、裸指针 `*p`（`p: *const String`）。
  - **`borrowed_reads_and_owned_local_moves_are_allowed`**：正向 `--run` 0：引用只读（`r.k`、`string_len(r.s)`、`&r.s`+`slen_ref(*p)`、`match *re` Copy 载荷、`*rx`）+ owned 局部字段 move（`let t = h.s`、`consume(h2.s)`、`box_take(b)`）；MIR 证据（`string_len(copy `、`drop(`）。
- 定向：`cargo test -p lanc --test move_out_of_ref` **2/2**（0.56s）；旧代码探针（`m4`/`m15b`/`m17`）`--run` **116** → R4 后 `--check` 报 `E-MOVE-OUT-OF-REF`；旧代码 `m1` MIR/IR 双 drop 证据见 §1。
- 回归：`checks` 365 passed / 1 ignored（160.16s）+ `enum_drop`/`box_heap`/`hashmap`/`move_borrow`/`audit_cap`/`cap_lifecycle` 全过（R4 守卫无误伤）；`cargo fmt --check` 全仓；`scripts/gen-diag-list.ps1` 重生成（101；18 全文件 LF 归一）；`cargo test -p l-frontend` 31 passed（contract 含新码文档一致）。
- 测试总数：基线 **1538**（R3 最终 1533 + 修复 AI 351/352/353 `cli` 3 + 354 `dap` 1 + 355 `lsp` 1）→ **门 1540**（+`move_out_of_ref` 2；cargo workspace 1538 + 2 显式 ignored）→ **最终 1542**（+窗内 356 lsp 1 + 357 cli 1）；诊断码 **101**。
- **precheck**（2026-12-20 09:20–09:24，**208.3s**；树 `d2f635b`（含修复 AI 351/352/353：`cli` 23→27）+ R4；窗内 354 未进 precheck）：`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 单测、`--bin lanc`（63）、`lanc`（`checks` 366/1 ignored、`enum_drop`、`move_borrow`、`move_out_of_ref`、`hashmap`、`user_copy`、`user_ptr`、`user_range`、`user_rw_checked`、`audit_cap`、`cap_lifecycle`、`box_heap`、`test_cmd` 24、`cli` 27）全过 → **49 result 行 / 778 passed / 0 failed / 1 ignored**；`fmt --check` 全仓 **0**；`clippy`（7 crate `--all-targets -D warnings`）**首轮 101**（新测试文件 `move_out_of_ref.rs` 模块 doc 列表续行未缩进 2 处 `doc list item without indentation`）→ 加 `//!` 空行后**复跑 0**；`move_out_of_ref` 2/2；回归 `checks` 365 passed / 1 ignored（160.16s）+ `enum_drop`/`box_heap`/`hashmap`/`move_borrow`/`audit_cap`/`cap_lifecycle` 全过（R4 守卫无误伤）。
- **门尝试 1（2026-12-20 09:24:29–09:24:36，HEAD `afb7488`；exit 1 / 19.6s；已修并重跑）失败**：`l-frontend` 的 contract 测试 `every_implemented_code_is_documented` 报「`E-MOVE-OUT-OF-REF` 实现了但没写进 docs/l2/diagnostics.md」——`codes::ALL` 与 `docs/l{1,2,6}/diagnostics.md` 双向一致由契约测试强制；precheck 当时只跑 `l-types/l-hir/l-mir/l-borrow/l-codegen-llvm/lanc`，**漏 `-p l-frontend`**。修：`docs/l2/diagnostics.md` 加 `E-MOVE-OUT-OF-REF` 行；`cargo test -p l-frontend` 全过（31 passed；contract 6 项）；之后重跑官方门（尝试 2，回填）；precheck 清单自 R5 起加 `-p l-frontend`。
- **官方门（尝试 2：2026-12-20 09:30:53–09:39:07，开跑 HEAD `e9cf812`（修复 AI 355 证据：inlayHint 按 range 过滤，lsp 2→3；树含 R4 未提交改动）；默认 target、串行）**：**exit 0 / 1540 passed / 0 failed / 6 ignored / 126 result 行 / 494.5s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（1.98s）；**门后孤儿 0**；**1540 = 基线 1538（R3 最终 1533 + 351/352/353 `cli` 3 + 354 `dap` 1 + 355 `lsp` 1）+ R4 `move_out_of_ref` 2**（cargo workspace 1538 + 2 显式 ignored）；conformance 14/14（147s，十路）。**P-51**：窗内修复 AI 356（`1153631`/`54edb4b`：LSP `didClose`；lsp 2→3）与 357（`cbbe128`/`9f91f29`：target/pkg 多余参数；cli 27→28）落盘（产品代码 `cli.rs`/`lsp.rs`/`main.rs`/`targets.rs` + `tests/cli.rs`）→ 门末 HEAD `9f91f29`；最终 HEAD `9f91f29` touch `tests/cli.rs`/`tests/lsp.rs`/`tests/test_cmd.rs` 定向复跑 `--bin lanc` **63/63** + `--test cli` **28/28** + `--test lsp` **3/3** + `--test test_cmd` **24/24**；**最终 1542 = 门 1540 + 356 lsp 1 + 357 cli 1**。
- **CI**：R4 推送后触发（写稿时 pending；R5 回填）。**R1/R2/R3 CI 已核验**：R1 `1b6694b` ci **success** + release **success**；R2 `9906d77` ci **success**（release cancelled=并发取消）；R3 `3138f5b` ci **success**（release cancelled）；**R3 新工件已核验**：`conformance-report-windows` 1602B（run `50565157541`=`e9cf812` ci，created 01:39:23Z；R3 报告 `h2_diff_opt_levels=5` 随 CI 工件落盘）；修复 AI 352–357 由修复 AI 跟踪（`5d5ded1`/`0ce0f58`/`afb7488`/`a1f93bf`/`e9cf812` ci success；`cbbe128`/`54edb4b`/`9f91f29` 写稿时 in_progress）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`122c1c6`**（14 文件 +762/−61；在 `9f91f29` 之上；新码/守卫/测试/证据/22/17/三环/08/09/10/18 §3.0/docs·l2/21 §294/P-61）+ 状态提交（HANDOFF/manifest/交接/台账/hash 回填）。

## 4. GAP-03 现状与下一步

- R4 后 GAP-03 部分：R30 移动即写、R31 enum needs_drop/move/drop、新批 R1 owned enum `match` 静态 move + 未绑定载荷析构、**R4 引用/解引用后移出 owned 拒绝（`E-MOVE-OUT-OF-REF`；修 double-free/UAF）**；仍缺 闭包捕获 owned、`Box` 字段部分移动、按 arm 结束 Drop、多 owned 字段/变体细化、下标移出/部分 move、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
- **R5 候选**：GAP-03 继续（**闭包捕获 owned**：move 捕获 + 闭包体 `&T` 只读 + env Drop；或 `Box` 非 Copy `*b=`/`box_set`；或按 arm Drop）；或 GAP-07 第七刀（`user_slice_addr`/`cap_revoke_all`/validate 评估）；或 GL-11c 剩余；或 GAP-25 余项；按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进。
- 文档：本文件、22 GAP-03、17、三环、08/09/10、18（§3.0 重生成 + 口径）、21 §294、`KNOWN_PITFALLS` P-61、台账、HANDOFF、manifest、交接。**Gate-L 未过、无发布**；P0=GAP-03/07/25。
