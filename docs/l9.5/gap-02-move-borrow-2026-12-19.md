# GAP-02 补漏 / GL-09 借用健全性 主线 R30（2026-12-19）：移动即写——调用实参/聚合/`box_new`/`vec_push`/`return` 的移动点与活跃借用冲突

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R30/40**（P0 借用健全性：GAP-02 已关闭项补漏 / GL-09 地基）。R27–R29 完成 GAP-07 类型层/拷贝边界/范围算术后回到 P0 GAP-03：R30 前 borrow 侧只在 `let t = s`（`Rvalue::Use`）/`drop`/`box_take`/`vec_free` 按移动/写检查；**调用实参 `take(s)`、结构体/数组聚合 `H(s, …)`/`[s, …]`、`box_new(s)`、`vec_push(v, s)`（owned 元素）、`return s`** 只按共享读——`let r = &s; take(s); r` 能绕过「无法移动」，得到悬垂借用。R30 把这些移动点统一按 **owned 值移动 = 写** 检查（NLL 不误报：最后一次使用之后移动仍合法）。

## 1. 问题（R30 前）

- 实测（R30 前，`lanc --check`）：下列都 **OK（NO ERROR）**——`let r=&s; take(s); use r`（调用实参移动）、`let r=&s; let h=H(s, 1i64); use r`（结构体聚合）、`let r=&s; let a:[String;2]=[s, string_from("b")]; use r`（数组聚合）、`let r=&s; let b:Box<String>=box_new(s); use r`（box_new 移动 String）、`let r=&s; vec_push(v, s); use r`（`Vec<String>` 推入 owned 元素）。
- 根因：MIR 里 move 与 copy 多数都写 `Operand::Copy(place)`；borrow 侧 `check_read_operand` 按 `Operand` 变体判读（Copy→Shared/Move→Mut），而 `Rvalue::Call`/`Aggregate`/`BoxNew`/`VecPush` 的 value 走默认 `collect_operands` + 共享读——移动没有被当作写。
- `Rvalue::Use(place)`（`let t=s` / `x=s`）已按 `needs_drop → Mut` 检查（R23/R24 时代已有），`drop`/`box_take`/`vec_free` 也按写检查；只有上述移动点漏了。

## 2. R30 语义（边界如实）

- **移动判定 `operand_moves(op, f, types)`**：`Operand::Copy/Move(place)` 且根局部类型 `needs_drop`（`String`/`Vec`/`Box`/`Shared`/`Cap`/含堆聚合/`CriticalSection`）→ **移动**；纯数据（`needs_drop=false`：标量/`Pair`/纯数据 enum/`[i64; N]`/`UserPtr`/`UserSlice`/引用/裸指针）→ 仍按**复制读**（不受影响；R25/R26 的纯数据复制语义不变）。
- **`check_move_place`**：对移动地点做 `make_probe(place, Mut)` 与当前活跃借用事实判冲突（与写/析构同规则）→ `E-BORROW-CONFLICT`「**无法移动 `{place}`：它正被 `{borrow}` 借用**」；help「借用活到持有者的最后一次使用（NLL）：最后一次使用之后即可移动；仍活跃时可把引用限制在更小的 `{ }` 作用域里提前结束」。整值移动与任何活跃借用（共享/可变）冲突；字段移动与**其他字段**的借用不冲突（路径不相交），但与整结构体借用冲突。
- **移动点**（`check_move_or_read_operand`：owned → 移动检查，否则普通读）：
  - `Rvalue::Call` 的实参（indirect callee 指针仍按读）；用户函数按值传参 move 语义与 move_check 对齐；
  - `Rvalue::Aggregate` 的字段（结构体/数组/枚举载荷构造；切片 `{ptr,len}` 的字段是引用/常量 → 不移动）；
  - `Rvalue::BoxNew` 的 `value`（R26 已对 needs_drop 元素标 move；现在 borrow 侧也冲突）；
  - `Rvalue::VecPush` 的 `value`（owned 元素如 `Vec<String>` 推入；`Vec<i64>` 仍复制读）；
  - `Rvalue::VecSet` / `Rvalue::VecInsert` 的 `value`；
  - `Terminator::Return` 的返回值（`return s` 移出函数）。
  - 既有：`Rvalue::Use`（`let t=s`/`x=s` 已按移动检查）、`Statement::Drop`（`drop(s)`）、`Rvalue::BoxTake`、`Rvalue::StringFree`/`VecFree` 不变。
- **NLL（R23/R24）**：借用事实在持有者最后一次使用后释放 → **最后一次使用之后移动仍合法**（`let r=&s; let x=r as &str; use x; take(s)`）；借用从未使用（`let r=&s; take(s)`）、`if` 作用域内借用结束（离开后移动）都合法；`&mut` 借用活跃期移动 → 冲突；赋值移动 `t = s` 在借用活跃时 → 冲突。
- **实现落点**：仅 `l-borrow/src/check.rs`（`operand_moves`、`check_move_place`、`check_move_or_read_operand`；`check_reads_in_rvalue` 增 `Call`/`Aggregate`/`BoxNew` 臂、`VecPush` 与 `VecSet`/`VecInsert` 的 value 改走 `check_move_or_read_operand`；`Terminator::Return` 改走移动检查）。**HIR/MIR/codegen 未改**；无新诊断码（仍 100）/关键字/EBNF（65）/样本；无 std crate。
- **仍不做 / 已知边界（借用/所有权健全性剩余；GAP-02 补漏范围外）**：**含堆载荷的 enum 的 move/drop 追踪**（`l-types` 的 `needs_drop(Enum)` 为 false——`Msg::Text(s)` 等不参与 `needs_drop` 判定，本轮不把它当移动；属既有 GAP-03 边界）；跨函数/跨 `&mut` 的 move 精确性；移动出 `*r`（通过引用/`&mut` 解引用移动）的细粒度；闭包捕获/临时值里的 owned move；`Box` 字段部分移动（移动 `b.s` 的既有保守策略）；`Vec<Box<T>>` 等容器 owned 元素细节；`Rvalue::VecSet/VecInsert` 的 value 只做了类型级移动检查（helper 内旧值析构语义不变）；真实线程/并发（GAP-18/GL-04c 另项）。

## 3. 测试

- 新 `crates/lanc/tests/move_borrow.rs` **2 项**（2.16s）：
  - `move_after_last_borrow_use_is_allowed`（`MOVE_BORROW_POSITIVE_SRC`、`--check`+`--run` 0；9 组）：NLL 最后一次使用后 `take(s)`；借用未使用直接 `take(s)`；`if` 作用域内借用结束后的 `take(s)`；`H(s4, …)` 聚合移动；字段移动 `h2.b` 而 `&h2.a` 仍活跃；`Vec<String>` `vec_push(v, s6)`；`Box<String>` `box_new(s7)`；`take2(string_from("h"), string_from("i"))` 多 owned 实参；`Vec<i64>` 推入/`vec_len` 仍正常。
  - `moving_owned_value_while_borrowed_is_rejected`（8 负例，全 `E-BORROW-CONFLICT` + needle）：「无法移动 `s`：它正被 `&s` 借用」——`take(s)`、`vec_push(v, s)`（`Vec<String>`）、`box_new(s)`、`H(s, …)`、`[s, …]`、赋值 `t = s`；「无法移动 `s`：它正被 `&mut s` 借用」——`&mut s` 后 `take(s)`；「无法移动 `h.b`：它正被 `&h` 借用」——整结构体借用时移动字段。
- 定向：`move_borrow` **2/2**（2.16s）；回归 `checks` 364、`nll` 2、`nll_driver` 3、`borrow_soundness` 42、`box_heap` 5、`user_ptr` 3、`user_copy` 3、`user_range` 2、`shared`/`shared_enum`/`field_moves`/`foreach_ownership`/`enum_elements`/`dyn_storage` 全过（无既有测试回归/误报）。
- 测试总数：1455 → **1457**（`move_borrow` +2；+修复 AI 295 `dap` +1 = 1458 门总数）。
- **precheck**（2026-12-19 20:06–20:10，236.8s）：`l-frontend` **66**、`l-types` **50**、`l-hir`+`l-borrow` **143**、`clippy` **0**；`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `move_borrow` **2** + `box_heap` 5 + `user_ptr` 3 + `user_copy` 3 + `user_range` 2 + 18 系 57 = **482 passed / 0 failed / 1 ignored**；合计 **741 passed / 1 ignored**（57 result 行）。
- **官方本地全量门**（2026-12-19 20:11–20:23；main `2586e1c`（修复 AI 295：DAP evaluate frameId 语义收紧，`crates/lanc/src/dap.rs` + `tests/dap.rs`，dap 61→62）+ R30 改动；默认 target、串行、无并发全量门）：**exit 0 / 1458 passed / 0 failed / 6 ignored / 118 result 行 / 598.7s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.14s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针目录 `man_r30_probe` 已清理；`dist/linux/__pycache__/` 已不在工作树）。
  - **并发/窗口如实记录**：门启动于 `2586e1c` + R30；门期间 `4a9018e`（294 批准记录：`docs/l7/lanc-test-assertions-oq22-design.md` + 待修清单，**无 Cargo 代码/测试**）；R30 提交在其上，**代码/测试树与门树一致**；**1458 = 1457（R29 1455 + `move_borrow` 2）+ 修复 AI 295 `dap` 1**（无其他测试变动）。
- **CI**：R11–R29、280–295 success（**R29 `928cf33` ci `50484660381` success / release `50484660166` in_progress**；294 `07b65c2` ci `50483963935` success；**295 `2586e1c` ci `50484885634` in_progress / release `50484885649` pending**）；**R30 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R31 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**；提交 **`41f1cbc`**（feature/tests/evidence：5 文件 +392/−6；在 `4a9018e` 之上）；状态提交（10/17/21/22/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GAP-02 补漏 / GL-09 现状与下一步

- R30 后：move-as-write 覆盖 `Use`/`drop`/`box_take`/`vec_free`/**Call 实参/Aggregate 字段/BoxNew/VecPush·VecSet·VecInsert 的 value/return**；NLL 下「最后一次使用之后移动」正确放行；字段路径不误报。R30 前可复现的 5 个移动绕过全部关闭。
- **GAP-02 关闭状态说明（如实）**：GAP-02 已于第 138 轮关闭（42 例反例）；R30 发现**移动点**（调用实参/聚合/box_new/vec_push/return）的 5 个漏检反例并修复——属**关闭项补漏/加固**（不改“已关闭”结论，但记录为 GAP-02 加固 + GL-09 借用健全性证据；`borrow_soundness` 旧 42 例保持全过）。
- **仍缺（借用/所有权健全性；GAP-02 补漏未覆盖）**：含堆 enum 的 needs_drop/move/drop；跨 `&mut` 移动精确性；`*r` 移动；闭包捕获 owned；`Vec<Box>` 等容器细节；R14–R18 已落字段级/部分 move、for-each 所有权、`Shared<T>` 纯数据枚举、纯数据元素复制、`vec_retain`；OQ-U-07/08/09 未决。
- **R31 候选**：**GAP-07 第四刀**（`validate`/EFAULT 协议或 Cap 撤销/派生 OQ+最小可验证 `E-CAP-REVOKED`/epoch）；或 **GAP-03 下一刀**（含堆 enum 的 `needs_drop` + move/drop 追踪——可关闭 `Msg::Text(String)` 类）；或 **GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 GL-11a 剩余。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 🟡；GAP-07 🟡。
- 文档：本文件、10 章状态、17 GAP-03/GL-09、22 GAP-03、三环 GL-09/GAP-03、手册（借用/移动说明）、21 §280、`KNOWN_PITFALLS` P-46、台账、HANDOFF、manifest、交接。
