# GAP-03 主线新一批 R1（2026-12-20）：owned enum `match` 的静态 move 追踪 + 未绑定 owned 载荷析构（修 double-free）

> 用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮” → 主线**新一批 40 轮 R1/40**（P0 GAP-03 细化第一刀）。上一批 R1–R40 已收口（`docs/l9.5/mainline-40-rounds-2026-12-19.md`、`mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终稳定树门 1521，HEAD `51d4e13`）；本批基线 **1521**。**Gate-L 未过、无发布**（P0 GAP-03/07/25 仍 🟡）。

## 1. 问题（R1 前，实测）

R31 落了含堆载荷 enum 的 `needs_drop`/move/drop 与 drop glue，但留下两类问题；R1 前实测：

1. **静态 move 追踪缺失 → 双重释放（真实 P0 级错误）**：`match m { Msg::Text(s) => ... }` 绑定 owned 载荷后，lowering 只在内部 `moved` 集合里把 scrutinee 标为移走（避免作用域末二次 Drop）；**`move_check` 不知道**——`EnumPayload` 仅做 `check_place`（读检查），不标移走。于是：
   - `let n = match m { Msg::Text(s) => string_len(s), Msg::Num(_) => 0usize }; drop(m)` → 旧代码 `--check` **exit 0**，`--run` **exit 116**（allocator 双 free / abort）；
   - 同理 `match` 之后再 `match m`、或 `take(m)` 按值传参 → `--check` 通过、运行期 exit 116。
   - 探针：`%TEMP%\man_r1_probe\{p1,p2}.man`（旧 lanc `00:44` 构建）：check=0、run=116。
2. **部分绑定 / 未命中 arm 的 owned 载荷泄漏（R31 已登记边界）**：消费型 match（任一 arm 绑定 owned 载荷 → 整根 scrutinee 被标移走）中：
   - variant arm 只绑定部分 owned 字段（`Pair::Both(a, _)`）→ 未绑定的 owned 字段（第二个 String）无 Drop；
   - wildcard 兜底 arm 运行时落在含 owned 载荷的变体（另一 arm 绑定 owned 使整根移走）→ 该 arm 无任何 Drop；
   - **临时 scrutinee**（`match make_pair() { ... }`，root 是 `tmp`，`should_auto_drop` 对 `tmp` 为 false）即使没有 owned 绑定（`Text(_)`/Copy 绑定/wildcard）也从不自动 Drop → 泄漏；有 owned 绑定时未绑定字段/兜底 arm 同样泄漏。

## 2. R1 交付（如实边界）

### 2.1 静态 move 追踪（`l-borrow/src/move_check.rs`）

- `Rvalue::EnumPayload { place, ty, .. }`：
  - `ty` **需要析构**（owned 字段）→ 把 scrutinee 地点（根/字段路径）标为已移走（`mark_place_moved`；与 lowering “绑定 owned 载荷 → 整根移走”一致）；
  - `ty` 是 Copy（如 `Msg::Num(k)` 的 i64）→ 仍只是读，不标移走；
  - **同一 scrutinee 的多次载荷拆取**（一个 arm 里“绑定字段 + 未绑定隐藏字段”，或先拆 owned 再拆 Copy 字段）合法：若该地点已在已移走集合中（精确同路径），后续拆取直接放行，不再报 `E-USE-AFTER-MOVE`；
  - 其它读（`EnumTag`、普通使用、`drop`、再次 `match`、按值传参）仍按已移走检查/报错。
- 效果（实测）：
  - `match` 绑定 owned 后 `drop(m)` → **`E-DOUBLE-DROP`**「`m` 被重复 drop/free」；
  - `match` 后再 `match m` / `take(m)` / 普通再用 → **`E-USE-AFTER-MOVE`**「`m` 已 move/drop，不能再用」；
  - 字段 scrutinee（`match h.p { Both(a, _) => ... }`）后 `drop(h)` → **`E-USE-AFTER-MOVE`**「`h` 已 move/drop，不能再用」；
  - 数据流跨 arm 用**并集**（任一 arm 标移走 → 汇合后视为移走）：`match m { Text(s) => ..., _ => ... }; drop(m)` 也被拒（保守；与 lowering “整根移走”一致）。

### 2.2 未绑定 owned 载荷析构 + temp 消费（`l-mir/src/lower.rs` `lower_match`）

- **消费判定**：`consuming = enum.needs_drop && (arms_bind_owned || scrutinee_is_temp)`：
  - `arms_bind_owned` = 任一 `Variant` arm 的某个绑定字段类型 `needs_drop`；
  - `scrutinee_is_temp` = scrutinee place 根局部名为 `tmp`（lowering 中间值，无作用域末自动 Drop）；
  - **非消费**（用户局部 + 无 owned 绑定，如 `Msg::Text(_)` / Copy 绑定）→ 保持原语义：scrutinee 作用域末按 tag 照常 Drop，可复用/显式 `drop(m)`（现有测试与语义不变）。
- **消费时**：循环前把 scrutinee 地点标移走（`mark_place_moved`，全局保守）；每个 arm：
  - `Variant` arm：对**未绑定**且 `needs_drop` 的 payload 字段 → 新建隐藏局部 `unbound`，`EnumPayload` 拆出（与绑定同偏移），随外层作用域末 / 函数返回自动 Drop（`emit_remaining_drops` → `Statement::Drop` → drop glue）；
  - `Wild`/兜底 arm：新建隐藏局部 `unbound_enum`，`Rvalue::Use(scrutinee_place)` 把整个 scrutinee 移入；作用域末按 tag 自动 Drop（drop glue 只析构当前变体）；
  - 绑定字段仍由 binding 接管（既有：binding 在函数末 Drop；arm body 直接是 binding 时 move 进结果）；隐藏局部在绑定之后创建 → 函数末逆序先 Drop 隐藏再 Drop 绑定（互不重叠，无双重释放）。
- 结果：部分绑定未绑定字段、wildcard 兜底含 owned 变体、temp scrutinee（全绑定/未绑定/wildcard）都不再泄漏；MIR 可见隐藏 `payload(...)` 拆取、`_N = _M` 整 enum 移动与多路 `drop(_N)`；IR 可见 `@__man_drop_*`（Pair/String drop glue）与 `free`。
- **MIR 例**（`Pair{Two(String,i64), Both(String,String), None}`）：
  - `Pair::Both(a, _)`：`_9 = payload(_1, v1, f0) -> String`（绑定 a）、`_10 = payload(_1, v1, f1) -> String`（隐藏 unbound）；函数末 `drop(_10)`；
  - `_` 兜底：`_11 = _1`（整 enum 移入隐藏）；函数末 `drop(_11)`；`drop(_1)` 不再出现（根已移走）。

### 2.3 仍不做 / 边界（如实）

- 无**按 arm 路径敏感**的 move（`move_check` 跨 CFG 并集、lowering 全局标根）：含 owned 绑定的 match 之后即使运行时走 wildcard/Copy arm，也保守拒绝复用/`drop(m)`（与“整根移走”一致；比逐路径严格）。
- pattern binding 仍在**函数末** Drop（不按 arm 结束；R31 既有）；arm body 语法不支持 `return`/`break`/`if` 块作为 arm 表达式（既有语法限制；因此 arm 内提前退出不可达；隐藏局部随函数返回/外层作用域 Drop；正常路径已验证）。`match` 不支持按引用绑定；结构体字段级部分 move 在 match 内仍粗粒度（字段 scrutinee `h.p` 标 `h.p` 移走，`h` 其余字段可读、`drop(h)` 被拒）。
- `*r` 通过引用移动、闭包捕获 owned、`Box` 字段部分移动、多 owned 字段**按 arm 结束析构**、OQ-U-07/08/09、线程/锁/SMP/litmus 仍缺；纯数据 enum 语义不变；`enum` 的 `match` 之外（`let`/传参/返回/`drop`/`Vec`/`Box`）沿用既有 R30/R31 规则。
- **GAP-03 仍 🟡**；**Gate-L 未过、无发布**。

## 3. 测试与证据

- `crates/lanc/tests/enum_drop.rs` 新增第 3 项 **`owned_match_moves_scrutinee_and_drops_unbound_payloads`**（2→**3 项**，2.22s 单独跑）：
  - 正例（`--check` 0 + `--run` 0，9 个场景）：用户局部部分绑定（Both(a,_)）；owned 绑定 + wildcard 兜底落 Two；temp 全绑定（`make_pair()`）；temp wildcard（`make_two()`，隐藏 `unbound_enum`）；结构体字段 scrutinee `h.p` + `h.k` 仍可读；非消费 `Msg::Text(_)` 复用+显式 drop；Copy 绑定 `Msg::Num(k)`；全绑定 `Two(a,k)`；全绑定 `Both(a,b)`。
  - MIR 证据：`payload(..., v1, f1) -> String`（Both 未绑定隐藏拆取）；`payload(` ≥5；`_N = _M` 整 enum 隐藏移动 ≥2；`drop(_` ≥4；IR：`define void @__man_drop_`、`call void @__man_drop_`、`call void @free`。
  - 5 负例：`match_owned_then_drop`（`E-DOUBLE-DROP`「`m` 被重复 drop/free」）、`match_owned_then_rematch`（`E-USE-AFTER-MOVE`「`m` 已 move/drop，不能再用」）、`match_owned_wildcard_then_drop`（`E-DOUBLE-DROP`）、`match_owned_then_take`（`E-USE-AFTER-MOVE`）、`match_owned_field_then_drop_struct`（`E-USE-AFTER-MOVE`「`h` 已 move/drop，不能再用」）。
- 旧代码回归对照（探针）：`match` 绑定 owned 后 `drop(m)`/再 `match m` → 旧 `--check` 0、`--run` **116**（双 free）；修复后 `--check` 1（`E-DOUBLE-DROP` / `E-USE-AFTER-MOVE`）。
- 回归：`enum_drop` 3/3；`checks`/`move_borrow`/`hashmap`/`user_*`/`cap_lifecycle`/`box_heap`/`test_cmd`/`cli`/`bin` 等由 precheck/官方门复核；`cargo fmt --check`。
- 测试总数：基线 1521（修复 AI 341 最终门：cargo 1519 + 2 显式 ignored）→ **1522**（+`enum_drop` 1；官方门口径；cargo workspace 1520）；诊断码仍 **100**。
- **precheck**（2026-12-20 08:19–08:23，**223.8s**；树 `51d4e13`（修复 AI 341 待修回填，docs-only）+ R1）：`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 单测、`--bin lanc`（63）、`lanc`（`checks` 366 测试/1 ignored、`enum_drop`、`move_borrow`、`hashmap`、`user_copy`、`user_ptr`、`user_range`、`audit_cap`、`cap_lifecycle`、`box_heap`、`test_cmd` 24、`cli` 23）全过 → **47 result 行 / 770 passed / 0 failed / 1 ignored**；`clippy`（7 crate `--all-targets -D warnings`）**0**；`fmt --check` 全仓 **0**；`enum_drop` 3/3（2.22s）。
- **官方门（2026-12-20 08:23:21–08:31:53，开跑 HEAD `ba507ca`（修复 AI 342 证据：DAP `supportsExceptionInfoRequest=true`，dap 92→93；树含 R1 未提交改动）；默认 target、串行；门末 HEAD 仍 `ba507ca` → 门期间无其他提交、代码/测试树一致）**：**exit 0 / 1523 passed / 0 failed / 6 ignored / 123 result 行 / 511.7s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（1.98s）；**门后孤儿 0**；**1523 = 基线 1521（修复 AI 341 最终门）+ R1 `enum_drop` 1 + 修复 AI 342 `dap` 1**（cargo workspace 1521 + 2 显式 ignored）；conformance 14/14；**开跑即含 342，无 P-51 窗内落盘**。
- **CI**：R1 推送后触发（写稿时 pending；R2 回填）。修复 AI 342 `4cc8e73`/`ba507ca` 由修复 AI 跟踪；上批 R38–R40 CI/工件已核验（`conformance-report-windows` 6 个工件）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`f65c10a`**（9 文件 +407/−6；在 `ba507ca` 之上；含 `move_check`/`lower_match`/`enum_drop` 测试/证据/22/17/三环/21 §291/P-58/新台账）+ 状态提交（HANDOFF/manifest/交接/台账/hash 回填）。

## 4. GAP-03 现状与下一步

- R1 后：GAP-03 部分 = R30 移动即写 + R31 enum drop/move + **R1 新一批：owned match 静态 move 追踪（修 double-free）+ 未绑定/兜底/temp 载荷析构**；**仍 🟡**。
- **R2 候选**：`*r` 通过引用移动（如 `&mut T` 读取/移出）；闭包捕获 owned；`Box` 字段部分移动；`match` pattern binding 按 arm 结束 Drop / 多 owned 字段更细粒度；或 GAP-07 第六刀（`read_checked`/`write_checked`/`user_slice_addr`）；或 GAP-25 `-O1/-O3` 差分；按路线图（台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md`）推进。
- 文档：本文件、22 GAP-03、17、三环、21 §291、`KNOWN_PITFALLS` P-58、台账、HANDOFF、manifest、交接。
