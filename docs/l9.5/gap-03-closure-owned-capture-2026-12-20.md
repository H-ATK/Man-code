# GAP-03 主线新一批 R5（2026-12-20）：闭包捕获 owned 值（move 进 env + 闭包体只读 `&T` + env 析构，Fn 语义）+ 胖指针 `&dyn Fn`/`&dyn Trait` data 借用跟踪（修悬垂）

> 用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮” → 主线**新一批 40 轮 R5/40**（P0 GAP-03 第三刀）。R1 修 owned enum `match` 静态 move；R4 禁止从引用/解引用后移出 owned；R5 补 GAP-03 长期缺口「**闭包捕获 owned**」：`let s = string_from("..."); let f = || -> usize { return string_len(*s) }` 此前被 `E-CAP-COPY` 拒绝（“捕获项必须可复制”）。R5 让 owned 捕获 **move 进闭包 env**、闭包体只见 **`&T`**（Fn 只读借用）、闭包类型 `needs_drop` = env、作用域末 Drop env（闭包 glue 只析构 env）。**同时修 `&dyn Fn`/`&dyn Trait` 胖指针 data 借用未跟踪**：`let d = &x as &dyn Trait; drop(x); d.m()` / `let g = f; d()` 此前放行（悬垂 data 指针；R5 owned env 闭包会放大为堆 UAF），R5 把 data 借用事实沿“胖指针创建 → 容器/字段/绑定”传播给真正持有胖指针的局部（NLL：活到其最后一次使用）→ 来源被 drop/move 且胖指针之后仍用 = `E-BORROW-CONFLICT`；最后一次使用之后 drop 来源仍允许。**仍缺 FnMut/FnOnce、Box 字段部分移动、线程/锁/SMP、瘦引用（`&T`/`&str`）存结构体后的 drop 跟踪等**；**GAP-03 仍 🟡、Gate-L 未过、无发布**。

## 1. 问题（R5 前）

- `check.rs` 闭包捕获要求 `is_copy(t)`，否则 `E-CAP-COPY`（「闭包捕获项必须可复制（`Cap<T>` 之类的独占值不能捕获）」）；`l-types::needs_drop(Closure)` = false（注释“闭包捕获 String 的情况等 L9.5 后续层处理”）。
- 因此 `String`/`Vec`/`Box`/`HashMap`/含 owned 的纯数据 struct·enum·数组·元组**不能按值捕获**；用户只能退化成借用参数或复制数据。GAP-03 列表中的「闭包捕获 owned」长期未落。
- 旧代码行为（R5 前探针）：`let s = string_from("hello"); let f = || -> i64 { return string_len(*s) }` → `--check` **E-CAP-COPY**（不是内存错误；是“能力缺失”）。R5 为新功能（不声称旧代码 FAILED）。

## 2. R5 交付（如实语义）

### 2.1 捕获规则

| 捕获项类型 | R5 语义 | env 字段 | 闭包体里捕获局部类型 |
|---|---|---|---|
| Copy（标量/`&T`/纯数据 struct·enum/数组·元组…） | **创建时快照拷贝**（旧语义不变：改原变量后闭包仍看旧值） | `T` | `T` |
| owned 可移动：`String`/`Vec`/`Box`/`HashMap`/由 Copy 或可移动值组成的数组·元组·纯数据 struct·enum | **move 进 env**（源变量被移走）；闭包体**只读借用** | `T`（owned 值） | **`&T`** |
| 独占/不拥有：`Cap`/`Shared`/`CriticalSection`/`Mmio`/引用/裸指针/闭包（非 Copy）等 | 仍拒 `E-CAP-COPY`（文案更新：“必须可复制，或可移动的 owned 值（…独占句柄不能捕获）”） | — | — |

- 可移动判据 `capture_move_ok`（`l-hir/src/check.rs`）：String/Vec/Box/HashMap → true；Array/Tuple/Struct/Enum → 每字段 Copy 或递归可移动（`CriticalSection` 名字除外）；其余 false。
- **闭包体只读 `&T`**（Fn）：`string_len(*s)`、`vec_len(*v)`、`h.k`（经 `&H` 自动解引用读 Copy 字段）、`&f as &dyn Fn` 可用；**不能**在体内 `let t: String = *s`（→ R4 `E-MOVE-OUT-OF-REF`）、`return s`（→ `E-TYPE-MISMATCH` `&String` vs `String`）、`string_push_str(*s, ...)`（→ 需要可变地点 `E-TYPE-MISMATCH`）。
- **源变量被移走**：捕获后 `drop(s)` → `E-DOUBLE-DROP`（`s` 已被移进 env）；再用 s → `E-USE-AFTER-MOVE`。
- **闭包值语义**：env 含 owned → 闭包 `is_copy=false`、`needs_drop = env.needs_drop`；`let g = f` 移动（f 不可再用）；`drop(f)` 后 `f()` → `E-USE-AFTER-MOVE`；作用域末 Drop → `@__man_drop_<closure>` **只析构 env 字段**（code 是函数指针）→ env tuple 逆序 → String/Vec/Box/聚合递归析构（一处 free，不双 free）。
- **调用（Fn 语义，可重复）**：非 Copy 闭包且 callee 是地点（`f`、`h.f`）→ **借用** `f.code`/`f.env`（MIR `_x = ref _f.env`），**不移动闭包**；可多次调用，闭包仍归所有者并在作用域末 Drop；非地点临时（如 `make()()`）→ 落 `closure_tmp`（作用域末 Drop env）。Copy 闭包调用路径不变。
- **`&closure as &dyn Fn`**：owned env 的闭包可用（env 对齐 ≤ 指针宽时；thunk 只传 env 指针，不拥有）；`lib` 侧无额外改动。
- **嵌套**：内层闭包捕获外层闭包的 `&T` 捕获（引用是 Copy）→ 拷贝 `&T`；在外层调用期间有效；外层 env 仍唯一所有者（`outer()` 多次调用已验证）。
- **实现落点**：`l-types/src/lib.rs`（`needs_drop(Closure)` = env.needs_drop；从“不析构”列表移除）；`l-hir/src/check.rs`（`capture_move_ok`、捕获分支 env_tys/cap_tys、body 捕获局部 `&T`、`E-CAP-COPY` 文案/help）；`l-mir/src/lower.rs`（prologue owned 捕获 `cap = Ref(env.cap_i)`；非 Copy 闭包地点调用借用 code/env；非地点临时 `closure_tmp`）；`l-codegen-llvm/src/emit.rs`（`collect_drop_types` 递归 Closure→env；`emit_drop_helpers` 新增 Closure 臂：析构 env@offset）。**无新诊断码（仍 101）/关键字/EBNF/样本**。
- **仍不做/边界（如实）**：
  - **FnMut/FnOnce 未做**：闭包体只见 `&T`，不能修改/移走捕获（要修改请外部持有或经 `&mut` 传参）；无 `move` 关键字（owned 捕获自动 move、Copy 捕获自动快照）。
  - `Box` 字段部分移动/`*b = v`/`box_set`、按 arm 结束 Drop、下标移出/部分 move、`*r` 显式 replace/swap 原语仍缺；`arr[i]` 下标移出仍保守整根 move（泄漏不双 free）。
  - **闭包仍非 Send/Sync**（保守；env 里 owned 值其实可 Send，未放开）；`&closure as &dyn Fn` 仍要求 env 对齐 ≤ 指针宽（超宽对齐如 16 的捕获仍 `E-UNSUPPORTED`）。
  - 闭包值不能作函数返回类型/结构体字段（闭包类型不可命名——既有边界）；`&dyn Fn` 借用逃逸仍由借用检查保守拒绝。
  - 线程/锁/SMP/litmus/happens-before 借用、OQ-U-07/08/09 仍缺；**GAP-03 仍 🟡**。
  - 旧行为变化：`E-CAP-COPY` 文案/help 更新（旧“必须可复制”）；对 Cap/Shared/CS 等仍同码拒绝；conformance/探针里 `E-CAP-COPY` 用例均为 Cap/字段场景，不受影响（门验证）。

### 2.5 第二半：胖指针 `&dyn Fn`/`&dyn Trait` data 借用跟踪（修悬垂）

- **问题（R5 前探针）**：`let f = || -> usize { return string_len(*s) }; let d: &dyn Fn() -> usize = &f as &dyn Fn() -> usize; drop(f); d()` 与 `let g = f; d()` 均 `--check` 0（`&dyn Trait` 同：`let d = &c as &dyn Op; drop(c); d.run(1)`）；MIR 里胖指针 = `aggregate &dyn { copy _tmp, vtable }`（data 是临时引用 `_tmp = ref f` 的裸指针副本），借用事实持有者只是 `_tmp`（语句末释放）→ `drop(f)`/`move f` 后 `d` 仍读旧 data（闭包 env 在栈/堆；`&dyn Trait` 带 String 时是悬垂堆读/UAF）。
- **修**（`l-borrow/src/check.rs` pass_edges）：
  - 辅助：`operand_place`、`place_ty_of`（本地/字段/索引/解引用后的类型）、`is_fat_dyn`（`&dyn Trait`/`&dyn Fn`）、`ty_contains_fat_dyn`（递归 struct/enum/数组/元组/Vec/Box）。
  - **传播规则**（把借用事实从 data 临时引用 → 真正持有胖指针的局部/根）：
    1. `Aggregate` 目标含胖指针（创建 `&x as &dyn Trait`/`&closure as &dyn Fn`，或 `Holder{..}`/`Option::Some(d)`/`E::A(d)`/元组/数组——字段操作数类型含胖指针）→ 边 `操作数局部 → 目标局部`；
    2. `VecPush`/`VecSet`/`VecInsert`：value 含胖指针 且 容器 `vec` 类型含胖指针 → 边 `value → vec 根局部`（容器是 `vec` 操作数，赋值目标是返回的 usize/()）；
    3. `BoxNew`：value 含胖指针且目标 Box 类型含 → 边 `value → 目标局部`；
    4. `Use(p)`：胖指针复制/写字段（`let d2 = d`、`h.op = d`）且 源/目标类型含胖指针 → 边 `p → 目标根`；
    5. `EnumPayload`：`match e { E::A(op) => ... }` 从载荷取出胖指针 → 边 `e 根 → 绑定局部`（`op` 持有它，事实活到 op 最后一次使用）。
  - 事实持有者 = 传播链上全部下游局部（NLL：活到各自最后一次使用）；`drop(x)`（`check_drop` Mut 探针）/ `let g = x`（`Rvalue::Use` owned → Mut）/ 调用实参/聚合/`box_new` 等移动点与活跃 `&x` 事实冲突 → `E-BORROW-CONFLICT`「无法析构/移动 `x`：它正被 `&x` 借用」。
- **允许（NLL/临时，R5 实测）**：`let d = &f as &dyn Fn; let a = d(); drop(f)`（d 最后一次使用后 drop f）；`&dyn Trait` 临时参数 `measure(&c as &dyn Op)`；`let h = Holder(&c as &dyn Op); h.op.run(5); drop(c)`；`Vec<&dyn Op>` push 后先 `v[0].run(1)` 再 `drop(c)`；`let d = &x as &dyn Op; let a = d.run(1); drop(x)`。
- **仍不做/边界**：**瘦引用**（`&T`/`&str`）存进结构体/元组/枚举/Vec 后的 drop/move 跟踪未做（`let w = W(&s); drop(s); w.r` 仍放行；`let q = r` 普通引用复制也保持旧语义）；`&mut dyn` 的 Mut 事实只挂最靠后非 tmp 持有者（未单测）；胖指针借用在**返回 struct** 中逃逸（`fn make(s:&S) Holder { return Holder(&s as &dyn Op) }`）仍靠保守借用逃逸/未覆盖（后续轮）；`Vec<&dyn Fn>` 元素直接调用 `v[0]()` 仍不可调用（R13 只支持 `&dyn Trait` 方法）；`&closure as &dyn Fn` 仍要求 env 对齐 ≤ 指针宽。

## 3. 测试与证据

- 新测试文件 `crates/lanc/tests/closure_owned_capture.rs`（**3 项**）：
  - **`owned_closure_capture_moves_into_env_and_drops`**：正向 `--run` 0（6 组）：String 捕获 + 两次调用（Fn）；struct `H{s:String,k:i64}` 捕获读 `h.k`；Vec 捕获 `vec_len(*v)`；`&dyn Fn() -> usize` 经 owned 捕获闭包；嵌套（内层捕获外层 `&String`）`outer()` 两次；循环 `for _i in 0..3` 重复调用 `f()`。IR 证据：`define void @__man_drop_`/`call void @__man_drop_`/`call void @free`；MIR 证据：`.env` + `= ref `（借用 env，不移动闭包）+ `call closure(` + `drop(`。
  - **`dyn_fat_pointer_keeps_source_borrowed`**：7 负例（`&dyn Fn` 后 `drop(f)`/`let g=f` → `E-BORROW-CONFLICT`「无法析构/移动 `f`」；`&dyn Trait` 后 `drop(c)`/`let g=c`；`Holder{op:&dyn}`、`E::A(&dyn)`、`Vec<&dyn Op>` 后 `drop(c)` → 「无法析构 `c`」）；正向 `--run` 0（`d()` 后 `drop(f)`；`dc.run`/`h.op.run`/`v[0].run`/临时 `measure` 后 `drop(c)`）。
  - **`owned_closure_capture_rules`**：9 负例：`let g = f;` 后 `f()` → `E-USE-AFTER-MOVE`（`f`）；`drop(f); f()` → `E-USE-AFTER-MOVE`；捕获后 `drop(s)` → `E-DOUBLE-DROP`（`s`）；体内 `let t: String = *s` → `E-MOVE-OUT-OF-REF`；`return s` → `E-TYPE-MISMATCH`（`&String` vs `String`）；`string_push_str(*s, "x")` → `E-TYPE-MISMATCH`（可变地点）；捕获 `Shared`/`CriticalSection`/非 Copy 闭包 → `E-CAP-COPY`（新文案）。正向：Copy 捕获快照（`n=100` 后 `f(1)==2`）+ Copy 引用捕获 `*r` 读。
- 定向：`cargo test -p lanc --test closure_owned_capture` **3/3**（1.72s）；旧代码对 owned 捕获报 `E-CAP-COPY`（新功能；不声称旧 FAILED）；dyn 悬垂旧代码 `--check` 0（R5 前探针 e1/e2/d1/d4）。
- 回归：`checks` 365 passed / 1 ignored（159.17s；含既有闭包/dyn Fn/Copy 捕获/嵌套/Cap 捕获负例）+ `dyn_storage`/`closure_owned_capture`/`move_out_of_ref`/`foreach_ownership` 全过；`cargo test -p l-frontend`（contract）；`cargo fmt --check` 全仓。
- 测试总数：基线 **1549**（R4 最终 1542 + 修复 AI 358 `cli` 1 + 359 `dap` 1 + 360 `cli` 1 + 361 `cli` 1 + 362 `lsp` 1 + 363 `cli` 1 + 364 `fmt` 1；364 P0 `6ad8b2c` 无新测试）→ **门 1552**（+`closure_owned_capture` 3；cargo workspace 1549 + 2 显式 ignored）→ **最终 1554**（+窗内 365 lsp 1 + 366 cli 1）；诊断码 **101**。
- **precheck**（2026-12-20 09:53–09:57，**195.3s**；树 `d12782d`（含修复 AI 358/359/360：`cli` 30、`dap` 101）+ R5；窗内 361–364 未进 precheck，gate 含）：`l-frontend`（含 contract）、`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 单测、`--bin lanc`（63）、`lanc`（`checks` 366/1 ignored、`enum_drop`、`move_borrow`、`move_out_of_ref`、`closure_owned_capture`、`hashmap`、`user_copy`、`user_ptr`、`user_range`、`user_rw_checked`、`audit_cap`、`cap_lifecycle`、`box_heap`、`test_cmd` 24、`cli` 30）全过 → **58 result 行 / 850 passed / 0 failed / 1 ignored**；`fmt --check` 全仓 **0**；`clippy` 首轮 **101**（`borrow/check.rs` `collapsible_match`：`EnumPayload` 臂 if 可并入 match guard）→ 改 guard 后**复跑 0**；`closure_owned_capture` 3/3（1.72s）；定向回归 `checks` 365 passed / 1 ignored（159.17s）+ `dyn_storage`/`foreach_ownership`/`move_out_of_ref` 全过。
- **门尝试 1 无效/失败（2026-12-20 09:56–10:03，开跑 HEAD `d211c84`（362）；`cargo check (linux musl target)` FAILED）**：`crates/lanc/src/dap.rs` 4 处 `PathBuf` 未找到——修复 AI 359（`ba8314e`）新增的 DWARF 主源辅助函数漏 `#[cfg(windows)]`，导致 Linux 构建失败（`release` 作业亦 failure：`50567788129`/`50568026741`）；**与 R5 改动无关**。修复 AI 于 364 P0（`6ad8b2c`）补 `#[cfg(windows)]` 后 `cargo check -p lanc --target x86_64-unknown-linux-musl` 通过（exit 0）；主线中止该门（kill 后台作业并确认无残留 cargo/qemu 进程），在 HEAD `6ad8b2c`（含 361–364：`cli` 30→32、`lsp` 3→4、`fmt` 6→7）上重跑尝试 2（回填）。**教训**：修复 AI 改 Linux 相关产品代码可能破坏 musl check；R6 起 precheck 加 `cargo check -p lanc --target x86_64-unknown-linux-musl`（<5s）。
- **官方门（尝试 2：2026-12-20 10:03:25–10:11:37，开跑 HEAD `6ad8b2c`（364 P0：修复 AI 359 漏 `#[cfg(windows)]` 致 Linux 构建失败已修；树含 R5 未提交改动）；默认 target、串行）**：**exit 0 / 1552 passed / 0 failed / 6 ignored / 127 result 行 / 492.3s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（1.98s）；**门后孤儿 0**；**1552 = 基线 1549（R4 最终 1542 + 修复 AI 358/360/361/363 `cli` 4 + 359 `dap` 1 + 362 `lsp` 1 + 364 `fmt` 1）+ R5 `closure_owned_capture` 3**（cargo workspace 1549 + 2 显式 ignored）；conformance 14/14（147s，十路）。**P-51**：窗内修复 AI 365（`bb0e099`/`91c4ae2`：LSP 语法错误诊断 + 死 PID 清扫测试 flake；lsp 4→5）与 366（`4b4515d`：doctor D12 包内自检；cli 32→33）落盘（仅 `tests/lsp.rs`/`tests/cli.rs` + 文档，无产品代码）→ 门末 HEAD `6dcdf6f`；最终 HEAD `6dcdf6f` touch `tests/cli.rs`/`tests/lsp.rs` 定向复跑 `--test cli` **33/33** + `--test lsp` **5/5**；**最终 1554 = 门 1552 + 365 lsp 1 + 366 cli 1**。
- **CI**：R5 推送后触发（写稿时 pending；R6 回填）。**R4 CI 已核验**：`c747555` ci **success**（release cancelled=并发取消）；R4 期新工件 `conformance-report-windows` **1601B**（run `50568203488`）已核验。修复 AI 358–366 由修复 AI 跟踪：`5d5ded1`/`0ce0f58`/`afb7488`/`a1f93bf`/`e9cf812`/`d3d4985` 等 ci success；**359 曾致 Linux release failure（`50567788129`/`50568026741`；漏 `#[cfg(windows)]`），364 P0 `6ad8b2c` 修复后 musl 过**；361–366 runs 写稿时 in_progress。
- **提交/孤儿**：**门后孤儿 0**；提交 **`043d5fd`**（14 文件 +919/−27；在 `6dcdf6f` 之上；闭包 owned 全链路 + dyn 借用跟踪 + 测试 + 证据 + 22/17/三环/06/10/21 §295/P-62）+ 状态提交（HANDOFF/manifest/交接/台账/hash 回填）。

## 4. GAP-03 现状与下一步

- R5 后 GAP-03 部分：R30 移动即写、R31 enum needs_drop/move/drop、新批 R1 owned enum `match` 静态 move + 未绑定载荷析构、R4 引用/解引用后移出 owned 拒绝（`E-MOVE-OUT-OF-REF`）、**R5 闭包捕获 owned（move 进 env + 体 `&T` + env 析构 + Fn 可重复调用）+ 胖指针 `&dyn Fn`/`&dyn Trait` data 借用跟踪（修悬垂/`E-BORROW-CONFLICT`）**；仍缺 FnMut/FnOnce、`Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、多 owned 字段/变体细化、`*r` 显式 replace/swap 原语、瘦引用存聚合后的 drop 跟踪、OQ-U-07/08/09、线程/锁/SMP/litmus。
- **R6 候选**：GAP-03 继续（`Box` 非 Copy `*b=`/`box_set`；或按 arm 结束 Drop；或 `&mut T` 替换/`swap` 原语）；或 GAP-07 第七刀（`user_slice_addr`/`cap_revoke_all(domain)`/validate 评估）；或 GL-11c 剩余；或 GAP-25 余项；按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进。
- 文档：本文件、22 GAP-03、17、三环、06/10、21 §295、`KNOWN_PITFALLS` P-62、台账、HANDOFF、manifest、交接。**Gate-L 未过、无发布**；P0=GAP-03/07/25。
