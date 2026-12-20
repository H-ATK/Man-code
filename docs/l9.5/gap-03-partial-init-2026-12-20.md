# GAP-03 主线新一批 R9（2026-12-20）：字段级部分初始化跟踪 + 条件 `return` / match arm 作用域析构修正

> 新一批 40 轮（用户 2026-12-20 08:14“继续。每轮结束后自动下一轮。直接开40轮”）**R9/40**；GAP-03 第七刀 / GL-04a+GL-10（承接 R8）。前置：R1–R8（`f65c10a`/`58b0e8b`/`b0cad23`/`122c1c6`/`043d5fd`/`27ffe06`/`f7d416c`/`bd72ae6`）。
>
> R8 的初始化是「整根」的：`let mut h: H2; h.s = ...` 之后读/借用 `h.s` 仍被保守 `E-UNINIT-USE`、作用域末不 Drop（保守泄漏）、`h = H2(..)` 旧 `h.s` 不析构、全字段都赋值后 `&h` 仍被拒绝、循环内对已初始化字段重赋值被 `E-UNSUPPORTED`（因根未整体初始化）。R9 做**字段级部分初始化**（读/借用/析构/重赋值/整体替换/升级整根）。
>
> R9 同时发现并修两处 GL-04a 遗留（提前 return 状态污染 / R1 match arm 隐藏局部）——详见 §2.2/§2.3。**GAP-03 仍 🟡、Gate-L 未过、无发布**。

## 1. 旧代码实测（R8 后；非旧 FAILED 测试）

程序：`struct H2 { s: String, x: String, k: i64 }`；`struct In { a: String, b: String }`；`struct Out { i: In, k: i64 }`。

| # | 程序 | R8 `--check` | R8 `--run` | R8 MIR / 性质 |
|---|---|---|---|---|
| a1 | `let mut h: H2; h.s = string_from("aa"); string_len(h.s)` | **E-UNINIT-USE**（读取未初始化的局部 `h`） | — | 根未初始化 → 已初始化字段读被保守拒绝 |
| a2 | `let mut h: H2; h.s = string_from("aa"); return 0` | 0 | 0 | 旧 MIR `_1.s = _3` 后**无 drop** → 旧 `h.s` 泄漏 |
| a3 | `h.s = "aa"; h.s = "bbb"; return 0` | 0 | 0 | 旧 MIR 无任何 drop（旧 s 与新 s 都泄漏） |
| a4 | `h.s = "aa"; h = H2("bb","cc",1); return 0` | 0 | 0 | 旧 MIR 只末 `drop(_1)`；旧 `h.s` 泄漏 |
| a5 | `h.s = "aa"; h.x = "bb"; h.k = 1; let r = &h` | **E-UNINIT-USE**（不能借用未初始化的局部 `h`） | — | 全字段都赋值仍拒绝 |
| a6 | `h.s = "aa"; let g: String = h.s` | **E-UNINIT-USE** | — | 已初始化字段移出仍拒绝 |
| a7 | `h.s = "aa"; let r = &h.s` | **E-UNINIT-USE** | — | 已初始化字段借用仍拒绝 |
| a8 | `h.s = "aa"; for i in 0..2 { h.s = "bb" }; string_len(h.s)` | **E-UNSUPPORTED**（循环内首次初始化 owned 局部 `h`） | — | 根未整体初始化 → 被循环首次初始化规则误拦 |
| a9 | `let mut h: H2; for i in 0..2 { h.s = "aa" };` | **E-UNSUPPORTED** | — | 循环携带初始化（仍保留拒绝，R9 不变） |
| b7 | `o.i.a = "aa"; string_len(o.i.a)` | **E-UNINIT-USE** | — | 嵌套字段同保守 |

**早期 return 状态污染（R7 起；R9 发现）**：`let mut s: String; let c = true; if c { return 1i64 }; s = string_from("bb"); return 0i64` 旧 lowering 在 `return` 处 `release_all_locals` 把 `live[s]` 全局置 false → 落空路径末**不 drop s**（泄漏）；R7 测试 a1（`let s=aaaa; if len!=4 return; s=bb; if len!=2 return; s=cccccc; if len!=6 return; return 0`）的「旧值两次 + 作用域末各一次 = 3」实际是「return 块 1 + 重赋值 2」，落空路径末 drop 缺失。R9 修后 = 3 个 return 块 + 2 次重赋值 + 末 drop = **6**（IR `main` drop 调用同步 3→6）。

**R1 match arm 隐藏局部（R9 暴露）**：`enum_drop::owned_match_moves_scrutinee_and_drops_unbound_payloads` 的正例：R1 把 bindings / 隐藏 `unbound` / `unbound_enum` 留在函数末 Drop；未执行 arm 的隐藏局部（如 arm1 路径下的 wildcard `unbound_enum`）在函数末仍 `live=true` → 会 Drop 未初始化值（garbage/双 free）。R7 的 `return` 状态 bug 恰好把函数末 drop 全部跳过，掩盖了它（代价是泄漏）。R9 修 `return` 后该正例**立即 `--run` 116（崩溃）**；R9 同步把 arm 局部收进 arm 作用域后 `--run` 0。

## 2. 修（`l-mir/src/lower.rs`）

### 2.1 字段级部分初始化

- **数据**：`initialized: Vec<bool>`（整根，R7）+ 新 `init_fields: Vec<HashSet<Vec<String>>>`（根未整体初始化时，已初始化字段路径的**规范化极大集合**：`["i","a"]`+`["i","b"]` → `["i"]`；根全字段齐 → `initialized[root]=true` 并清空）。`new_local` 推空集；`Let` 无初值/参数/捕获等与 `initialized` 同步维护。
- **判断**：`is_initialized(p)` = 整根已初始化，或（仅 Field 投影）`init_fields[root]` 有某个键是 `p` 字段路径的前缀；`*r`/下标等非 Field 投影保守按根。`uninit_field_note(p)` 给诊断加「（字段 `x` 未初始化）」后缀（`h.k` 未初始化 → 「读取未初始化的局部 `h`（字段 `k` 未初始化）」；`&h.x` → 「不能借用未初始化的局部 `h`（字段 `x` 未初始化）」；根级诊断文案不变，R7/R8 旧断言仍匹配）。
- **记录**：字段赋值后 `mark_place_initialized(target)`：已在祖先键覆盖内 → 保持；否则去掉被覆盖的子孙键、插入路径；再 `upgrade_init(root)` 自底向上把「所有字段齐」的子树合并为父路径（`ty_at_field_path` 查类型、`struct_def` 列字段、`field_offset` 不用于升级）；根全齐 → 整根。整根赋值（无投影）→ 整根 + 清空；带非字段投影且根未整体初始化（`h.arr[i] = v`、Box 字段）→ 保守不动（不让未初始化的 h 整根变已初始化）。
- **析构**：`emit_remaining_drops(root)` 对根未整体初始化 → `emit_init_field_drops(root)`：按 `init_fields` 递归 `emit_init_drops_at`（结构体**逆声明序**，与整根 drop glue / `emit_field_drops` 一致；跳过 `place_path_moved` 的字段/祖先 moved；`["i"]` → drop 整 `o.i`；`["i","a"]` → drop `o.i.a`）。`drop_old_for_assign`：根未整体初始化 → 只 drop 已初始化旧字段（`h = H2(..)` 不 drop 未初始化的 x）；字段目标 → `is_initialized` 为真才 drop（首次赋值不 drop，已初始化/moved 语义同 R7）；`*r = new`（`&mut h.s`）走字段目标 drop 旧 `h.s`。
- **分支/循环**：`reset_init(snap, snap_fields)` 同步恢复两个向量（补 false/空集对齐）；`if` 合并 = 整根交集 + 字段交集（整根已初始化的落空分支覆盖一切；其余分支按「每个分支都有某祖先键覆盖」的候选路径求交，再取极大）；循环后恢复进入前（含字段）。
- **读/借用守卫**：`lower_operand`/`lower_expr` Local/Field（**检查移到加完字段投影之后**——`let g = h.s` 走 Field 读、`h.s` 已初始化合法；`p.x`/`b.x` 经 Deref 退回根检查）/Index/切片/match/for-each/`drop`/方法接收者/`&x`/`&mut x`/`*p` 全部改走字段感知的 `is_initialized`。
- **循环内首次初始化 owned 局部**：`h.s = a`（根在循环外、未整体初始化、owned 字段）仍 `E-UNSUPPORTED`（循环携带 drop 标志未做）；循环前已初始化 `h.s` 后再循环内重赋值合法（每轮 drop 旧字段）；循环内 `h.k = i`（Copy 字段）允许但不计循环后状态。

### 2.2 条件 `return` 状态污染（GL-04a 漏析构）

- `HirStmt::Return`：进入时快照 `live`/`moved`；`emit_return` 的 Drop/StorageDead（`release_all_locals`）与返回值的 `mark_place_moved` 只属于**返回块**；返回后恢复 `live`（补长到 `locals.len()`，返回表达式新建的临时补 false）与 `moved`。
- 效果：`if c { return 1 }` 之后的落空路径照常 Drop 活跃局部（`h.s=a; if c{return}; h.x=b; h.k=1` 落空末 drop 整根 `h`）；返回值在返回路径 move、落空路径不 move；`&h`/再用不被误报。
- 兼容：`HirStmt::Return` 后 `current=None`（`terminate` 置 None），`lower_if` 的 `then_falls`/落空合并逻辑不变；`lower_body` 末尾 `if self.current.is_some()` 不为显式 return 造隐式返回块。
- R7 测试 `replace_drop.rs` 的 drop 计数按修后更新（a1 3→6、a2 2→3、a3 2→3、a4 main 1→2、a5 main 3→5、a6 main 3→4、a7 main 2→3、a8 2→4、a9 2→4、a10 1→2、a11 2→4→5（return2 块同时 drop h+s）、a12 1→2；`borrow_partial_struct` 负例 `&h.s` 在 R9 合法 → 改为 `&h.k` 未初始化字段负例）。R1 `enum_drop` 的 MIR 断言（payload 拆取等）不变。

### 2.3 match arm 作用域（R1 遗留 UB/泄漏）

- `lower_match`：`let arm_mark = self.begin_scope();` 提到 arm 的 bindings / 隐藏 `unbound` / `unbound_enum` 创建**之前**；arm 结束 `end_scope(arm_mark)` 即 Drop + StorageDead（逆声明序；`place_path_moved` 跳过）。直接 `=> binding` 仍 `mark_local_moved` 进 result；用户函数按值传参/聚合搬入由 R5/R7 的 moved 标记跳过。
- 效果：未执行 arm 的隐藏局部不再在函数末被当活跃 Drop（R9 `return` 修复后暴露的 `--run` 116 消除）；bindings 在 arm 结束即 drop（R1「pattern binding 仍留到函数末」边界收口）；`match h.p` 部分绑定/`&mut`/`drop` 语义保持。
- R1 边界更新：`enum_drop` 正例/负例全过；`match` 的 Copy-only 非消费（`m6` 可显式 `drop`）不变。

## 3. 测试与证据

- 新测试文件 `crates/lanc/tests/partial_init.rs`（**2 项**）：
  - **`partial_field_init_drops_initialized_fields_and_upgrades`**：15 组正例（`--run` 0 + MIR/IR）：只 s 初始化只 drop `h.s`（不整根/不 drop x/k；IR 1）；读已初始化字段；两字段逆声明序 drop（IR 2）；全字段齐 → `&h` + 整根 drop（return 块 + 末各 1，IR 2）；字段重赋值旧 drop 在 store 前（IR 3）；部分初始化后整体赋值先 drop 旧 `h.s` 再存新 H（IR 2，不 drop 未初始化旧 x）；全字段后移走 s → 末只 drop 剩余 x（不整根/不 drop s；IR 4 = return 块 g+x + 末 g+x）；移走字段后重新赋值不 drop 旧值（IR 6）；嵌套 `o.i.a` 只 drop 字段 / `o.i` 全齐 drop `o.i` / `o` 全齐 drop 整根；循环前初始化 `h.s` 后循环内重赋值（每轮 drop 旧字段；R8 旧 E-UNSUPPORTED）；两分支都赋 s（末 drop 字段）；两分支全字段齐（`&h` + 整根）；先赋 Copy 字段 k 再 s/x（整根）；`&mut h.s` + `*r = new`（旧 `*r` + 末 h.s，不整根）。
  - **`partial_init_reads_and_control_flow_are_checked`**：10 组负例（`E-UNINIT-USE`/`E-UNSUPPORTED`）：读未初始化字段（带「（字段 `x` 未初始化）」）；`&h` 部分（根）；`let g: H2 = h` 部分（根）；`drop(h)` 部分（根）；`&h.x` 未初始化字段（借用带字段后缀）；单分支赋值后读；异字段分支后读；循环内首次初始化 owned 字段（`E-UNSUPPORTED`）；嵌套 `o.i.b` 未初始化读（`i.b`）；`&o` 在仅 `o.i` 全初始化时拒绝。正例 3 组：`&h.s` 借用+重赋值（R7 旧负例转正）；`&o.i`（i 全齐）→ 再赋 k → `&o`；两分支都赋 s 后读。
  - 定向 `partial_init` **2/2**（13.12s）；R7 `replace_drop` 2/2（计数更新后 4.64s）；R8 `init_flow` 2/2；`enum_drop` 3/3；`field_moves` 3/3；`checks` 回归。
- **precheck（2026-12-20 12:15–12:20，263.9s；开跑 `09adf88`（402 证据；含修复 AI 396–402：`checks` 375、`cli` 53；`lsp`/`dap` 不在 precheck）+R9）**：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **63 行 / 895 passed / 0 failed / 1 ignored**（`checks` 375/1 ignored、`cli` 53、`test_cmd` 25、`init_flow` 2、`partial_init` 2、`field_moves` 3）。
- **门尝试 1 失败（2026-12-20 12:20–12:29，开跑 `09adf88`（402 证据；含修复 AI 396–402）+R9）：`const_static_repair::binary_literal_expected_type_propagates_at_runtime` 的 `if ... { print(...); return 0 }` 程序报 `E-MIR-DEAD-NOT-LIVE`（局部 `_67` 未 StorageLive 就 StorageDead）——R9 的 `return` 恢复 `live` 把分支内新建的 format 临时也恢复成活跃，落空路径 return 块随即 StorageDead 未 live 临时。修：`branch_bases` 栈（if/循环入口 `locals.len()`；`Return` 恢复只恢复 `< 栈顶` 的分支外局部，分支内临时置 false）；`const_static_repair` 5/5、定向 checks 376/1 ignored + replace_drop/partial_init/init_flow/enum_drop/field_moves 全过。门尝试 2（回填）。
- **precheck 3 环境性失败（2026-12-20 12:33–12:37，开跑 `8d8daf9`（405 证据；含 396–405）+R9）**：`mut_str_target_unsizing` 报 `lld-link: cannot open output file ...\lanc-29476\a.out`（临时目录被并发清掉）——期间修复 AI **406**（`f15c2d4`：新增 `sweep_stale_lanc_dirs`/清 `%TEMP%\lanc-*` 陈旧目录；其验证清理测试目录）落盘并在同一 `%TEMP%` 清理；`mut_str_target_unsizing` 单跑 `exit 0` 通过、`const_static_repair` 5/5 通过（`branch_bases` 修复后）。非 R9 产品问题；precheck 4 重跑（回填）。
- **门尝试 2 失败（2026-12-20 12:43–12:52，开跑 `7ba0cad`（407 证据；含修复 AI 396–407）+R9）：`dap` 套件 `dap_enum_payload_types` 失败——断点放在全部消费式 `match` 之后，`wv.0[0]`（`Vec<i64>` 载荷）得到垃圾 `2181347213648`：R9 把 arm 绑定（含 `Vec` 载荷）在 arm 结束即 Drop（R1 旧行为留到函数末），moved-from 的 `wv` 载荷已被释放；旧测试依赖 R1 的泄漏寿命才通过。修：该测试断点移到**第一个 match 之前**（`let c = match ws` 行；ws..wp 全部有效，仍完整验各载荷类型/子 ref）；`dap_enum_payload_types` 单跑通过（3.32s）。这是 R1 边界修正的预期影响（消费式 match 后 moved-from 枚举不再可读）；门尝试 3（回填）。
- **官方门（尝试 3：2026-12-20 12:56:43–13:09:22，开跑 HEAD `e40ee0c`（409 验收行补回；含修复 AI 396–409；树含 R9 未提交改动 + 修复 AI WIP）；默认 target、串行）**：**exit 0 / 1603 passed / 0 failed / 6 ignored / 131 result 行 / 758.6s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；`checks` 378/1 ignored、`cli` 56、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`init_flow` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5；conformance 14/14；**1603 = 门快照基线 1601 + R9 2**（按门实测校准）。**P-51**：窗内 410（`d81735e`：D16 反斜杠 manifest 路径；`checks` 378→379）、411（`70895eb`：`--hover --at` 无符号 exit 1+说明；`cli` 56→57）、412（`7e0a9c9`：`target add` 拒绝含空白/结尾点 triple + 写失败回滚；`checks` 379→380）、413（`b613728`：`.tar` 同名条目拒绝；`checks` 380→381）、414（`5437f95`：`edit --keys` CRLF 归一；`cli` 57→58）落盘 → P-51c 时点 HEAD `0e94809`（414 证据；415 仅待修清单/索引 docs）；先 `cargo build -p lanc` 再 touch `tests/cli.rs`/`tests/checks.rs`/`tests/test_cmd.rs` 跑 `--bin lanc` **63/63** + `--test checks` **381/1 ignored** + `--test cli` **58/58** + `--test test_cmd` **25/25**（exit 0）；**最终 1608 = 门 1603 + 410 checks 1 + 411 cli 1 + 412 checks 1 + 413 checks 1 + 414 cli 1**。**P-51 追加尝试（P-51b）**：`cargo build` 后 `checks` 中 413 新测试 `target_add_file_tar_rejects_duplicate_entries` 曾失败（`target add --file dup.tar` exit 0；疑似并发修复编辑期间 bin/测试构建混合或旧 bin）→ 随后单跑该测试 exit 0、P-51c 全过；记 P-48 类教训：修复 AI 并发落盘期间 P-51 前多确认 bin 新鲜。
- 测试总数：**门 1603**（= 门快照基线 1601 + R9 2）→ **最终 1608**（门 1603 + 410 `checks` 1 + 411 `cli` 1 + 412 `checks` 1 + 413 `checks` 1 + 414 `cli` 1）；诊断码 **102**。
- **precheck 5（终）**：（2026-12-20 12:52–12:56，≈232s；开跑 `e40ee0c`（409 验收行补回；含 407/409）+R9）**：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **64 行 / 905 passed / 0 failed / 1 ignored**（`checks` 378/1 ignored、`cli` 56、`test_cmd` 25、`init_flow` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5）。
- **CI**：**R8 `7b6a86e` ci success**、`c491cc5` ci success；`e484e23`/`06d0536`/`d98ecce` ci success；修复 AI 396–415 runs 写稿时 in_progress（由其跟踪）；**R9 推送后触发（pending；R10 回填）**。
- **提交/孤儿**：**门后孤儿 0**；提交 **`eaf0087`**（12 文件 +1187/−87；`lower.rs` + 新 `partial_init.rs` + `replace_drop.rs`/`dap.rs` 更新 + 证据 + R7 附注 + 22/17/三环/10/21 §299/P-66）+ 状态提交（HANDOFF/manifest/交接/台账/hash/CI 回填）。

## 4. 边界

- **循环携带初始化/析构状态**（根在循环外未初始化、循环内首次赋值 owned 字段）仍需运行时 drop 标志 → `E-UNSUPPORTED`；循环后读要求循环前已初始化（保守）。
- 字段级跟踪仅**结构体字段**：数组/元组下标（`o.arr[i] = v`）、Box 字段、枚举载荷字段不跟踪（`o.arr[i]` 非字段投影 → 保守按根）；部分初始化聚合的 `&h.arr[i]` 等保守拒绝。
- `match` arm 内无赋值语句（arm body 单表达式）→ 不参与 may-init 合并；`return`/`break`/`continue` 分支不参与交集；`break` 路径赋值不计入。
- raw 指针 `*p`（unsafe）仍 GAP-04 边界；`*r`/`*b` 经 `&mut`/Box 初始化守卫。
- 未初始化读取经 `string_len` 等内建/用户调用/方法/字段/下标/match/for-each 已拦；部分初始化聚合的**部分 move**（`let g = h.s` 后 `&h`）由 move/borrow 检查报 `E-USE-AFTER-MOVE`（R9 探测确认）。
- 仍缺：FnMut/FnOnce、`*r` 显式 replace/swap 原语、按 arm 结束 Drop（R9 已把 bindings/隐藏 unbound 收进 arm 作用域；enum **scrutinee 整根**的按 arm 消费仍按 R1 语义）、下标移出/部分 move、`Box` 字段部分移动、`for` 借用、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-03 🟡**。
- 旧代码 `--run` 0 的读未初始化/泄漏场景是 garbage 凑巧或泄漏；不声称旧 FAILED 测试；R7 证据（`gap-03-replace-drop-2026-12-20.md`）中的 drop 计数为 R7 时点（含早期 return 状态 bug 的计数），R9 后变化见 §1 与 P-66。
- **D90（`e878a7d`；用户 10:34「D90 已批：全部功能不后置」）**：1.0/Gate-L 全部功能必须实现、不后置/不省略；上述「仍缺」均为 1.0 必做项。
