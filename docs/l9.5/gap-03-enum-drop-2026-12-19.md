# GAP-03 主线 R31（2026-12-19）：含堆载荷 enum 的 `needs_drop` / move / drop 追踪（`Msg::Text(String)` 等）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R31/40**（P0 GAP-03 所有权/析构健全性）。R30 移动即写补漏后，R31 收 R30/既有边界中最大的缺口：**含堆载荷 enum**（`Msg::Text(String)`/`Vec<Msg>`/`Box<Msg>`/struct 含之）此前 `needs_drop(Enum)` 恒 false——`drop(m)` 报 `E-DROP-COPY`、`let m2 = m1` 按复制、payload 不析构（泄漏）；R31 让 enum 的 `needs_drop`/move/drop 与 struct 对齐，并处理 `match` 绑定 owned 载荷的所有权。

## 1. 问题（R31 前）

- `l-types::needs_drop`：`TyData::Enum(_)` 在 false 列表；实测：`enum Msg { Text(String), Num(i64) }`，`let m = Msg::Text(string_from("hi")); drop(m)` → `E-DROP-COPY`「这个类型不需要析构（`Copy`/无堆资源），不能 `drop`」；`let m2 = m1` 不标 move；直接/作用域末对 `Msg` 无 drop glue（payload String 泄漏）；`#[no_alloc]` 对 owned enum 参数不报分配效果；`struct Holder{m:Msg}`/`Vec<Msg>`/`Box<Msg>` 同样漏掉 payload 析构。
- `match` 绑定 owned 载荷：`let r = match m { Msg::Text(x) => x, ... }` 把 payload 位拷到 binding——若无条件给 `m` 加 drop，会与 binding/结果**双 free**；需要所有权归属规则。

## 2. R31 语义（边界如实）

- **`needs_drop(Enum)`**：任一变体任一字段 `needs_drop`（递归；`String`/`Vec`/`Box`/含堆聚合/`Shared`/`Cap`/`CriticalSection`/嵌套 owned enum/struct）→ **true**；纯数据 enum 仍 **false**（R17/R18/R22/R25 的纯数据枚举 / `Box<Msg>`（纯数据 Msg）复制语义不变）。`Box` 恒 `needs_drop=true` 使递归类型（`enum E { Rec(Box<E>) }`）在 `needs_drop`/`collect_drop_types` 处短路，不会无限递归。
- **Drop glue**（`l-codegen-llvm`）：`collect_drop_types` 的 `TyData::Enum` 把各变体字段压栈（struct/Vec/Box/Array/Tuple/嵌套 enum 随之递归，按 `TyId` 去重）；`emit_drop_helpers` 的 `TyData::Enum`：`load i32` 读 tag（偏移 0）→ `switch i32 %tag, label %done [ i32 {vi}, label %v{vi} … ]`（只列有 owned 字段的变体）；各变体块按**逆声明序**对 owned payload 字段 `getelementptr` 到 `enum_payload_field_offset(ty, vi, fi)` 后调对应 `@__man_drop_<字段类型>`；`br label %done`；无 owned 变体 → 直接 `ret void`；`done: ret void`。**只析构当前变体**的 payload。
- **move / borrow**：全部自动继承 `needs_drop` 语义——`let m2=m1`/赋值/传参/`return m`/`take(m)`/`vec_push(v, m)`/`box_new(m)`/`H(m, …)` 都按 owned 移动（move_check 标 moved、R30 移动即写检查借用冲突）；`drop(m)` 允许；重复 drop → `E-DOUBLE-DROP`；移动/析构/传参期间 `&m` 活跃 → `E-BORROW-CONFLICT`（「无法移动 `m`」/「无法析构 `m`」）；`#[no_alloc]`/ISR：`drop_glue_allocs` 对 enum 保守按 `needs_drop` → owned enum 参数/局部 drop 计分配 → `E-UNSUPPORTED`「不能用分配器」；纯数据 enum 参数在 `#[no_alloc]` 仍允许（无 drop）。
- **`match` 绑定 owned 载荷**（`l-mir/src/lower.rs::lower_match`）：绑定字段类型 `needs_drop` 时把 **scrutinee place 标为已移走**（`mark_place_moved`）——binding/结果接管 payload，scrutinee 不再整体 drop（否则双 free）；`_` 不绑定 → 不移动，scrutinee 照常 drop（payload 释放）；arm body 直接是 binding → binding move 进结果（既有逻辑）；binding 在 arm body 里使用（如 `Msg::Text(x) => string_len(x)`）→ binding 在函数末 drop（一次）；`match h.m { … }` 标 `h.m` 字段已移走（struct 其余字段照常 drop）；纯数据 enum 的 `match`/复制不变。
- **实现落点**：`l-types/src/lib.rs`（`needs_drop` 增 `TyData::Enum` 递归臂，从 false 列表移除）；`l-mir/src/lower.rs`（`lower_match` 绑定 owned 载荷时 `mark_place_moved(&scrutinee_place)`）；`l-codegen-llvm/src/emit.rs`（`collect_drop_types` Enum 臂、`emit_drop_helpers` Enum 臂）。**checker/HIR/MIR 其它/borrow 未改**；无新诊断码（仍 100）/关键字/EBNF（65）/样本；无 std crate。
- **仍不做 / 已知边界**：**多 owned 字段变体只绑定部分**（`E::Pair(a, _)`）或「绑定 owned 的 arm 未命中、另一变体也含 owned 字段」时，保守移动整个 scrutinee → 未绑定的 owned 字段可能**泄漏**（不双 free；后续轮可做按 arm/按字段 move 或未绑定 payload 析构）；`match` 不支持按引用绑定（既有）；`EnumPayload` 之外直接读 payload 的路径没有；`Box<Msg>`/`Vec<Msg>` 中 owned enum 的 move/drop 走既有容器 helper（`Vec` 元素 helper / `Box` helper 调用 enum helper）；enum 的 `PartialEq`/`==` 仍不支持；`for x in [Msg; N]`（owned 元素）仍按需 Copy 拒绝；递归 enum 需经 `Box`（直接自递归尺寸无限仍拒绝）。

## 3. 测试

- 新 `crates/lanc/tests/enum_drop.rs` **2 项**（5.58s）：
  - `owned_enum_payloads_are_dropped_and_moved`（`ENUM_DROP_POSITIVE_SRC`、`--check`+`--run` 0；12 组）：`match` 绑定 owned 载荷（arm body 直接 binding → move 进结果，`string_eq_str(r,"hi")`）；`Msg::Text(_)` → scrutinee 照常 drop；`Msg::Num` 变体（`needs_drop=true` 但无 owned 动作）；`Holder{m:Msg}` 字段绑定 `h.m`；`Vec<Msg>` 推入 Text/Num 隐式析构；`Box<Msg>` 隐式析构（先 payload 后 free 外壳）；显式 `drop(m)`（R31 前 `E-DROP-COPY`）；嵌套 `Outer::Inner(Msg::Text(..))`；绑定后在 arm body 使用 `string_len(x)`；`take(m10)` 移动；字段拆分（移动 `h9.m` 而 `&h9.k` 活跃）；纯数据 `Flag` 在 `#[no_alloc]` 允许。
  - `owned_enum_move_borrow_and_no_alloc_rules`（9 负例）：`let m2=m1` 后用 `m1` → `E-USE-AFTER-MOVE`；双 drop → `E-DOUBLE-DROP`（「`m` 被重复 drop/free」）；`&m` 期间移动 / 析构 / `take(m)` → `E-BORROW-CONFLICT`「无法移动/析构 `m`：它正被 `&m` 借用」；`#[no_alloc] fn g(m: Msg)` 与 `fn g(h: H)`（H 含 owned enum）→ `E-UNSUPPORTED`「不能用分配器」；整结构体移动而 `&h.m` 活跃 →「无法移动 `h`：它正被 `&h.m` 借用」；移动 `h.m` 而 `&h.m` 活跃 →「无法移动 `h.m`…」。
- 定向：`enum_drop` **2/2**（5.58s）；回归 `checks` 364、`nll` 2、`nll_driver` 3、`borrow_soundness` 42、`move_borrow` 2、`box_heap` 5、`enum_elements`、`shared_enum`、`shared`、`foreach_ownership`、`field_moves`、`dyn_storage`、`user_ptr` 3、`user_copy` 2、`user_range` 2、`const_fn`、`l-types` 10、`l-codegen-llvm` 全过（无回归）。
- 测试总数：1458 → **1460**（`enum_drop` +2；`l-types` 数量不变）。
- **precheck（第 3 次，2026-12-19 20:45–20:51，319s）**：`l-frontend` **66**、`l-types` **50**、`l-hir`+`l-borrow` **143**、`clippy` **0**；`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `move_borrow` 2 + `enum_drop` **2** + `box_heap` 5 + `user_ptr` 3 + `user_copy` 2 + `user_range` 2 + `test_cmd` 21 + 18 系 57 = **505 passed / 0 failed / 1 ignored**；合计 **764 passed / 1 ignored**（59 result 行）。
  - **并发/过期二进制如实记录（P-48）**：第 1 次 precheck（20:34，树 `94c35a6`）期间修复 AI 296 `b99b585`（A1 String 断言：`crates/l-hir/src/check.rs` + `crates/lanc/tests/test_cmd.rs`）落盘 → `checks` 旧断言 `assert_eq_assert_ne_support_str_refs` 失败（1 failed）；296b `44925c3` 适配 `checks.rs` 后第 2 次 precheck 仍失败——排查发现 **cargo 按 mtime 判 fresh：precheck 编译 checks 时源被并发改写，exe 比源新但内容是旧的（stale exe）**；`touch checks.rs/test_cmd.rs/l-hir/check.rs/dap.rs/tests/dap.rs` 后单测通过（4.09s），第 3 次 precheck 全绿（同上）。详见 P-48。
- **官方本地全量门**（2026-12-19 20:52–21:03；main `4de596c`（修复 AI 296 收尾：仅证据/待修；无 Cargo）+ R31 改动；默认 target、串行、无并发全量门；树含 296 `b99b585` + 296b `44925c3`（`l-hir/check.rs` + `checks.rs` + `test_cmd.rs`））：**exit 0 / 1461 passed / 0 failed / 6 ignored / 119 result 行 / 650.5s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.03s）；**门期间无其他提交**（`git log 4de596c..HEAD` 在门末为空），代码/测试树与门树完全一致；**1461 = 1458（R30）+ `enum_drop` 2 + 修复 AI 296 `test_cmd` 1**；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针目录 `man_r31_probe` 已清理）。
- **CI**：R11–R30、280–296 success（**R30 `a0f7518` ci `50487024669` / release `50487024693` 均 success**；295 回填 `94c35a6` ci `50487467243` success；**296 `b99b585` ci `50487974761` failure（旧 checks 负例，296b 修复）/ release `50487974750` success**；**296b `44925c3` ci `50488366244` / release `50488366239` 均 success**；`4de596c` ci `50489504888` success）；**R31 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R32 核对回填）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`ae224d3`**（feature/tests/evidence：7 文件 +392/−1；在 `4de596c` 之上）；状态提交（10/17/21/22/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GAP-03 / GL-09 现状与下一步

- R31 后：owned enum 的 `needs_drop`/drop glue/move/borrow/`match` 绑定/`#[no_alloc]` 记账与 struct/Vec/Box 对齐；纯数据 enum 复制语义不变；R30 移动即写自动覆盖 enum 移动点。
- **仍缺（GAP-03 🟡）**：多 owned 字段/多 owned 变体的部分绑定泄漏细化；`*r` 通过引用移动；闭包捕获 owned；`Box` 字段部分移动精细；R14–R18 的字段级/部分 move、for-each 所有权、`Shared<T>` 纯数据枚举、`vec_retain`；OQ-U-07/08/09 未决；线程/锁/SMP/litmus（GAP-03 内存模型侧，GL-04c）。
- **R32 候选**：**GAP-07 第四刀**（`validate`/EFAULT 协议或 Cap 撤销/派生 OQ+最小可验证 `E-CAP-REVOKED`/epoch）；或 **GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 **GAP-03 细化**（多 owned 字段部分绑定）；或 GL-11a 剩余。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 🟡；GAP-07 🟡。
- 文档：本文件、10 章状态、17 GAP-03/进度、22 GAP-03、三环 GL-09/GL-04c、手册、21 §281、`KNOWN_PITFALLS` P-47、台账、HANDOFF、manifest、交接。
