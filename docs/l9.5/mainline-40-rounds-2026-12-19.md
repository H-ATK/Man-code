# 主线 40 轮台账（2026-12-19 用户指示：“继续。每轮结束后自动下一轮。直接开40轮”）

> **用户指示（2026-12-19）**：主线 AI 继续；**每轮结束后自动下一轮；直接开 40 轮**。
> **执行方式**：本台账 R1..R40；每轮 = 一个可验证主线增量（实现 + 测试 + 证据/文档 + 状态/交接 + 提交推送 + 孤儿清理）；轮末自动进入下一轮（不逐轮等用户）。
> **协作规则**（双 AI 简化规则）：同仓库/同路径、不拆 worktree；不碰修复 AI 的待修支线/WIP；共享文件写前抢 `Man本地文件\ai-write.lock`；只 `git add` 自己的文件；不用 `github-sync.ps1`；同一时间只一个全量门；主线未完成项留 evidence，需修复项才写待修清单（本轮无新增待修项）。
> **Gate-L 未过、无发布**；每轮如实记录，不把“预期”写成“通过”。

## 1. 当前

- **当前轮**：R14 完成（`8555a55`）；自动下一轮 = **R15/40**（P0 GAP-03 第二刀）
- **当前 HEAD**：`8555a55`（R14 feature/docs；状态提交紧随；上一基线 `4003381` Lead 文档 / `08c5659` 修复 AI 281；R13 `741970f`/`7cfb78e`）
- **主线代码基线**：`0695dfe`（GL-11a 首刀 const/static）+ `c0b6087`（R1 常量运算）+ `3f99c52`（R2 浮点常量运算/`as` 转换 + `float_const` NaN/±inf 修复）+ `60c7b78`（R3 `const` 数组长度/重复次数 + 共享 `l_types::const_eval`）+ `777f7e1`（R4 长度位置常量表达式）+ `ee0d528`（R5 嵌套聚合 `const` 读取）+ `f5412d3`（R6 枚举值 `const`/`static` 初值与读取 + 枚举 LLVM 类型对齐修复）
- **主证据**：
  - `docs/l9.5/gl-11a-const-static-2026-12-19.md`（首刀；§6.2 主线继续项）
  - `docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`（R1）
- **40 轮计划（可调整；以每轮实际为准）**：
  - **阶段 A：GL-11a 收尾（R1–R12）**：R1 整数/bool/char 常量运算；R2 浮点常量运算 + `as` 转换；R3 `const` 作数组长度（`[T; N]`）；R4 数组长度进阶（表达式/嵌套/static/诊断）；R5 嵌套聚合 `const` 读取；R6 枚举值作常量初值/读取；R7 编译期断言（先核对 05/08 设计，不造语法）；R8–R10 位域/寄存器布局（先核对设计）；R11 `const fn`/fuel/常量折叠；R12 GL-11a 收口审计与证据（GAP-28 进度，不宣称关闭）。
  - **阶段 B：P0（R13–R20）**：GAP-03（线程/跨上下文 API、SpinLock/Mutex/Once、happens-before、SMP/litmus）；GAP-07（Cap 撤销/派生、UserPtr/UserSlice、MMIO 解映射）；GAP-25（Linux 全量/真机/独立评审/证据脚本）。
  - **阶段 C：GL-11b/c/d/f–k（R21–R32）**：GL-11b NLL；GL-11c Box/HashMap/std/async；GL-11d 真机/性能/验证；GL-11f–k 收口 + GL-08/09/10 推进。
  - **阶段 D：收口（R33–R40）**：手册/dogfood/契约、证据/审计、缓冲与 Lead 合并验收。
  - 每轮实际内容/commit/证据写入下表；计划随发现调整并如实记录。

## 2. 轮次表

| 轮 | 日期 | 目标（主线） | 状态 | 提交 | 测试/门 | 证据/记录 |
|---|---|---|---|---|---|---|
| R1 | 2026-12-19 | GL-11a：常量表达式运算（整数算术/位运算/移位/比较、bool 短路逻辑与 `!`/`==`、char 比较、整数一元 `-`） | ✅ | `c0b6087`（+状态提交） | 定向 14/14；**官方门 exit 0 / 1353 / 0 failed / 6 ignored / 96 行 / 503.8s / 门后孤儿 0**；首跑 clippy 失败（我们 8 参数）→ 已修重跑；**CI run 50427510466 success + release 50427510496 success** | `docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`、21 §251 |
| R2 | 2026-12-19 | 浮点常量运算/比较/负号 + 常量 `as` 转换；修 `float_const` NaN/±inf 非法 IR（P-19） | ✅ | `3f99c52`（+状态提交） | 定向 17/17（`const_eval_float_cast` 3 + `const_eval_ops` 3 + `const_static` 6 + `const_static_repair` 5）；**官方门 exit 0 / 1358 / 0 failed / 6 ignored / 97 行 / 521.6s / 门后孤儿 0**；**CI run 50429056611 success + release 50429056642 success** | `docs/l9.5/gl-11a-const-eval-float-cast-2026-12-19.md`、21 §252、P-19 |
| R3 | 2026-12-19 | `const` 作数组长度 `[T; N]` 与重复次数 `[v; N]`（顶层 const 名；const 初值整数常量表达式；共享 l_types 整数语义；结构体前向引用；EBNF/样本/05 回填） | ✅ | `60c7b78`（+状态提交） | 定向回归 383 passed/1 ignored（checks 363+1 ignored、const 系 17、const_array_len 3、grammar_contract 4、l-types 2）全过；**官方门 exit 0 / 1365 / 0 failed / 6 ignored / 98 行 / 522.3s / 门后孤儿 0**（首跑因修复 AI 269 WIP 编译错失败，269 提交后重跑绿）；**CI run 50431475477 success**（R4 回填） | `docs/l9.5/gl-11a-const-array-len-2026-12-19.md`、21 §253、P-20 |
| R4 | 2026-12-19 | 长度位置常量表达式（`[T; N+1]`/`[v; LEN*2]`/`(B as usize)+2`/`K+2`；无后缀默认 i64、二元从已知侧传播；结构体/静态/参数/返回；EBNF/样本 05 回填） | ✅ | `777f7e1`（+状态提交） | 定向回归 386 passed/1 ignored（checks 363+1 ignored、const 系 20、const_len_expr 3、grammar_contract 4）全过；**官方门 exit 0 / 1369 / 0 failed / 6 ignored / 99 行 / 486.1s / 门后孤儿 0**；**CI 推送后触发（pending；R5 回填）** | `docs/l9.5/gl-11a-const-len-expr-2026-12-19.md`、21 §254、P-20 |
| R5 | 2026-12-19 | 嵌套聚合 `const` 读取（数组/结构体任意嵌套；`const_value_rvalue` 递归 + 内层临时局部；直接索引/字段/传参/返回/static 初值；指针/含指针聚合仍拒绝） | ✅ | `ee0d528`（+状态提交） | 定向 9/9；`clippy -p l-mir` 0；**官方门首跑 1374（271 提交窗口）/复跑 exit 0 / 1375 / 0 failed / 6 ignored / 100 行 / 516.4s / 门后孤儿 0**；**CI 推送后触发（pending；R6 回填）**；R4 CI `50433842462` success | `docs/l9.5/gl-11a-const-nested-read-2026-12-19.md`、21 §255、P-21 |
| R6 | 2026-12-19 | 枚举值作 `const`/`static` 初值与读取（unit/带载荷/嵌套枚举/Option·Result；含枚举数组/结构体/重复；`match` 常量·静态；枚举 LLVM 类型与布局对齐修复 P-22） | ✅ | `f5412d3`（+状态提交） | 定向 `const_enum` 3/3；`l-types`+`l-codegen-llvm` 89；precheck 476 passed/1 ignored；clippy 0；**官方门 exit 0 / 1379 / 0 failed / 6 ignored / 101 行 / 482.4s / 门后孤儿 0**；**CI 推送后触发（pending；R7 回填）**；R5 CI `50436053284` success | `docs/l9.5/gl-11a-const-enum-2026-12-19.md`、21 §256、P-22 |
| R7 | 2026-12-19 | 编译期断言 `const _: () = assert(cond)`（匿名 `const _`；`assert` 常量求值；假→`E-ASSERT-FAILED` 诊断码 100；对比/逻辑/浮点/枚举常量均可作条件；`size_of`/`align_of` 未做） | ✅ | `89e044a`（+状态提交） | 定向 `const_assert` 3/3；`l-frontend` 66；`checks`+const 系 390/1 ignored；clippy 0；**官方门 exit 0 / 1384 / 0 failed / 6 ignored / 102 行 / 611.3s / 门后孤儿 0**（含修复 AI 273 `6b914b1`；提交前后哈希未变）；**CI 推送后触发（pending；R8 回填）**；R6 CI `50438014326` success | `docs/l9.5/gl-11a-const-assert-2026-12-19.md`、21 §257、P-23、18 章 |
| R8 | 2026-12-19 | 布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`（BI-12/13/14；`layout_of`/`field_by_name`；const/static/assert/表达式；`assert(size_of::<S>() == N)` 可写；数组长度上下文 R9；EBNF `LayoutExpr` 65 条 + 样本 G-S-31..34） | ✅ | `32a4d77`（+状态提交） | 定向 `layout_builtins` 3/3；`l-frontend` 66；`checks`+const/layout 393/1 ignored；clippy 0；**官方门 exit 0 / 1389 / 0 failed / 6 ignored / 103 行 / 438.5s / 门后孤儿 0**（274 于 12:05 提交：门内 dap +2、未含 bin +1；最终树 1390）；**CI 推送后触发（pending；R9 回填）**；R7 CI `50440025701` success | `docs/l9.5/gl-11a-layout-builtins-2026-12-19.md`、21 §258、P-24 |
| R9 | 2026-12-19 | 布局内建进数组长度/长度上下文（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]`；resolve 按需填目标/刷新布局，**前向引用可用**；自引用/互依赖 → `E-UNSUPPORTED`「无法确定」）+ 寄存器布局证据（`#[repr(C)]`/packed/align + `offset_of` 26 断言；G-S-35） | ✅ | `74c5935`（+状态提交） | 定向 `layout_in_len` 3/3 + `layout_builtins` 3/3；`l-frontend` 66（grammar_contract 4/4 含 G-S-35、contract 6/6）；`checks`+const/layout 396/1 ignored；clippy 0；**官方门 exit 0 / 1394 / 0 failed / 6 ignored / 104 行 / 425.8s / 门后孤儿 0**（275 于门中提交：dap 45 含其 +1、bin 61 不变 → 门树=最终树；1394 = 1390 + R9 3 + 275 1）；**CI 推送后触发（pending；R10 回填）**；R8 CI `50441624129`（核对） | `docs/l9.5/gl-11a-layout-in-length-2026-12-19.md`、21 §259、P-25 |
| R10 | 2026-12-19 | 布局内建泛型收口：`Option`/`Result`/`Vec` 实例进长度上下文（`Option<After>` 前向、`Option<[After;2]>`、`Option<Vec<u8>>`、`Option<Option<i64>>`）+ 枚举载荷长度 + 重复次数 + `const` 前向（内建泛型实例纳入 refresh）；**GAP-28 逐项审计** + 位域/const 泛型设计缺口登记 **OQ-U-05/06** | ✅ | `30fc699`（+状态提交） | 定向 `layout_generic_len` 3/3 + `layout_in_len` 3/3 + `layout_builtins` 3/3；`l-frontend` 66；`checks`+const/layout 399/1 ignored；clippy 0；**官方门 exit 0 / 1399 / 0 failed / 6 ignored / 105 行 / 649.1s / 门后孤儿 0**（276 于门中提交：仅测试 dap 47 含其 +2、bin 61 不变 → 门树=最终树；1399 = 1394 + R10 3 + 276 2）；**CI 推送后触发（pending；R11 回填）**；R8 CI success、R9 CI 核对中 | `docs/l9.5/gl-11a-layout-generic-2026-12-19.md`、21 §260、P-26、19 §4.10 |
| R11 | 2026-12-19 | `const fn` 最小可用形态 + fuel（语法 `[ "const" ] fn`；常量求值器展开：`let`/`return`/`if`/`assert` + 嵌套/多级调用 + 读 const；`const`/`static`/断言可用；运行期仍普通函数；非 const 调用/递归/循环/赋值显式报错；fuel=1024、嵌套≤32；`const fn` 进数组长度留待后续；EBNF 改 `FnItem` 仍 65 条 + 样本 G-S-36..38） | ✅ | `368bd21`（+状态提交） | 定向 `const_fn` 3/3；`l-frontend` 66（grammar_contract 4/4 含 G-S-36..38、contract 6/6）；`checks`+const/layout 402/1 ignored；clippy 0（首跑 3 个 too_many_arguments → allow，R6 先例）；**官方门 exit 0 / 1404 / 0 failed / 6 ignored / 106 行 / 675.4s / 门后孤儿 0**（277 于门中提交：仅测试 dap 49 含其 +2、bin 61 不变 → 门树=最终树；1404 = 1399 + R11 3 + 277 2）；**CI 推送后触发（pending；R12 回填）**；R8/R9/R10、276、277 CI success | `docs/l9.5/gl-11a-const-fn-2026-12-19.md`、21 §261、P-27 |
| R12 | 2026-12-19 | `const fn` 循环/赋值扩展 + 循环 fuel（`let mut`/局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝；无新诊断码/关键字/EBNF/样本） | ✅ | `4404dd4`（+状态提交） | 定向 `const_fn` 4/4；`l-frontend` 66（grammar_contract 4/4、contract 6/6）；`checks`+const/layout 403/1 ignored；clippy 0；**官方门 exit 0 / 1406 / 0 failed / 6 ignored / 106 行 / 614.7s / 门后孤儿 0**（278 已入 bin 62；279 门中提交仅 CI/文档，代码/测试树一致；1406 = 1404 + 278 bin +1 + R12 +1）；**CI 推送后触发（pending；R13 回填）**；R10/R11、276/277/278 CI success | `docs/l9.5/gl-11a-const-fn-loops-2026-12-19.md`、21 §262、P-28 |
| R13 | 2026-12-19 | 修复 277 交主线缺口①② + GL-11a 收口审计：`&dyn Trait` 字段/枚举 payload（`resolve_traits` 前移到填字段前；trait 声明可后置）；`Vec<&dyn Trait>` 元素方法调用不再误报 `E-DOUBLE-DROP`（move_check `Callee::Dyn` arg0 不标 move）；缺口③ `&dyn Fn` 字段/索引调用保持语法边界；GAP-28 剩余（位域 OQ-U-05、const 泛型 OQ-U-06、const fn 长度位置等）登记 | ✅ | `741970f`（+状态提交） | 定向 `dyn_storage` 3/3；`l-borrow` 6/6；`l-frontend` 66；`l-hir`+`l-borrow` 全过；`checks`+const/layout/dyn 404/1 ignored；clippy 0；**官方门 exit 0 / 1409 / 0 failed / 6 ignored / 107 行 / 533.9s / 门后孤儿 0**（280 门中提交仅验收/待修文档；Lead 编辑器文档；代码/测试树一致；1409 = 1406 + dyn_storage 3）；**CI 推送后触发（pending；R14 回填）**；R12、279 CI success；280 in_progress | `docs/l9.5/gl-11a-dyn-storage-2026-12-19.md`、21 §263、P-29 |
| R14 | 2026-12-19 | **P0 GAP-03 第一刀：字段级/部分 move**（`l-mir` moved 改路径键 + 递归 Drop 剩余字段；`l-borrow` move_check 路径感知：字段独立 move、移后使用/部分后整体 move·drop → `E-USE-AFTER-MOVE`、同字段重复 move、字段重初始化、同根不同字段赋值按路径、Copy 字段按值调用不搬根；`drop(p.s)` 仍 `E-DROP-REF` 边界；无新诊断码/关键字/EBNF/样本） | ✅ | `8555a55`（+状态提交） | 定向 `field_moves` 3/3；`l-borrow` 6/6；`l-frontend` 66；`l-hir`+`l-borrow` 全过；`checks`+15 系 407/1 ignored；clippy 0；**官方门 exit 0 / 1413 / 0 failed / 6 ignored / 108 行 / 518.4s / 门后孤儿 0**（281 门中提交 dap+1 仅测试；Lead 文档；代码/测试树一致；1413 = 1409 + field_moves 3 + 281 dap 1）；**CI 推送后触发（pending；R15 回填）**；R13、280/281 CI success | `docs/l9.5/gap-03-field-moves-2026-12-19.md`、21 §264、P-30 |
| R15–R17 | | P0 GAP-03 剩余（线程/SpinLock/Mutex/Once/SMP/litmus/HB 借用/可睡 Mutex/优先级/锁序/非 x86 ISR） | ⬜ | | | |
| R18–R20 | | P0 GAP-07（Cap 撤销/UserPtr/MMIO） | ⬜ | | | |
| R21 | | P0 GAP-25（Linux 全量/真机/独立评审） | ⬜ | | | |
| R22–R25 | | GL-11b NLL | ⬜ | | | |
| R26–R29 | | GL-11c Box/HashMap/std/async | ⬜ | | | |
| R30–R31 | | GL-11d 真机/性能/验证 | ⬜ | | | |
| R32–R33 | | GL-11f–k + GL-08/09/10 | ⬜ | | | |
| R34–R40 | | 手册/dogfood/契约/审计/缓冲 | ⬜ | | | |

> 状态图例：⬜ 未开始；🟡 进行中；✅ 完成（代码+测试+证据+提交）。每轮结束更新本表与 `HANDOFF.md` / `status/manifest.json` / 21 记录。
