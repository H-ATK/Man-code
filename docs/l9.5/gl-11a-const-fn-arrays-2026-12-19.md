# GL-11a / GAP-28 主线 R20（2026-12-19）：`const fn` 局部数组/`const` 数组下标读 + `for-each`（数组迭代）

> **R21 后续更新（2026-12-19）**：`const fn`/`const` 结构体字段读（`p.a`/`l.p.b`/`PS[1].a`/`mk().a`）已自 R21 起支持（见 `gl-11a-const-fn-fields-2026-12-19.md`、21 §271、P-37）；本文「字段读仍拒」以 R21 为准；`match`/枚举解构、引用基字段读仍拒。

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R20/40**（GL-11a 剩余）。R11/R12 落了 `const fn` 的最小/循环/赋值，R19 落有界递归；R19 实测 `const fn` 里 `let a = [1,2,3]; a[i]` 仍「必须是常量」，`for x in a` 显式「暂不支持 for-each」。R20 补上**常量求值器的数组下标读与数组 for-each**（局部数组、`const` 数组、数组字面量），并处理全零数组（`[0; N]`）元素还原为零值。

## 1. 问题（R20 前实测）

- `const fn sum() { let a = [1,2,3]; let mut s = 0; for i in 0..3 { s = s + a[i] } return s }` → `E-UNSUPPORTED`（下标 `a[i]` 落到 `_ => "必须是常量"`）；`const X: i64 = A[1]`（`const A: [i64;3]`）同样不行。
- `for x in a`（数组）→ `E-UNSUPPORTED`「const fn 暂不支持 for-each（切片/Vec 迭代；R12 只做整数 for 范围）」。
- 求值器已有 `HirExprKind::ArrayLit`/`Repeat`（→ `GlobalInit::Aggregate`/`Zero`）、局部帧（`frames`）与循环预算（`loop_fuel=4096`），只缺 `Index` 读与 `ForEach` 迭代。

## 2. R20 语义

- **下标读 `base[index]`**（`HirExprKind::Index`，新增 `eval_const_index`）：
  - 基类型必须是**数组**（`[T; N]`；`const` 数组/局部数组/数组字面量/嵌套数组均可）；切片/Vec 在常量求值里没有值表示 → `E-UNSUPPORTED`「const fn 的下标只支持数组（切片/Vec 不支持）」。
  - 下标必须是整数常量（有符号按符号解释；负下标/`>= len` → `E-UNSUPPORTED`「const fn 的下标越界（下标 X，长度 N）」）；**常量字面量越界**（如 `A[3]`、`a[2]`）在 checker 就报 `E-INDEX-OOB`（既有行为）；`a[n]`（`n` 为常量局部 2、长度 2）在常量求值报「const fn 的下标越界」（不给错值、不拖到运行期）。
  - `const X: i64 = A[1]`、`const _: () = assert(A[2] == 30)` 可用（顶层 `const` 初值也走同一求值器）；`pick(i: usize)` 以常量实参索引局部数组可用。
- **全零数组**（`[0; N]`/`[false; N]`/`[0.0; N]` 被压成 `GlobalInit::Zero`）：索引/for-each 取元素时按元素类型还原零值（`Int(0)`/`Bool(false)`/`Char('\0')`/`Float(0.0)`；聚合/指针/结构体仍 `Zero`），保证 `z[3] + z[4]`、`for x in [0; N]` 的算术/比较正确（否则会报「操作数不是整数常量」）。
- **`for x in xs`（数组迭代）**（`HirStmt::ForEach`）：
  - 迭代源为数组常量：局部数组、`const` 数组、数组字面量、全零数组、嵌套数组（`for row in m { for x in row { … } }`）；切片/Vec → `E-UNSUPPORTED`「const fn 的 for-each 只支持数组（切片/Vec 迭代暂不支持）」。
  - 每轮绑定循环变量（`const_bind_loop_local`）、扣 `loop_fuel`（**4096**；用尽 →「循环迭代预算 4096 次；for-each 过长」）；`break`/`continue`/`return` 语义与整数范围 for 一致。
  - 循环变量是常量值（元素拷贝）；`for x in a` 的 `x` 可参与算术/比较/索引（若为数组）等。
- **仍拒绝**：非 `const fn` 调用；`const fn` 里 `for x in &arr`/切片/Vec 迭代；给字段/下标/解引用赋值（R12 边界不变：`a[0] = x` 仍「暂不支持给字段/下标/解引用赋值」）；元组/结构体字段读（`s.f` 在常量求值仍「必须是常量」，R20 不做）；`unsafe`/`unchecked`；`const fn` 结果进数组长度（resolve 未接）；字符串/非零指针静态初值；位域（OQ-U-05）/const 泛型（OQ-U-06）。
- **无新诊断码（仍 100）/关键字/EBNF（65）/样本**；只改 `crates/l-mir/src/lower.rs` 常量求值器（`eval_const_expr` 加 `Index` 臂、`eval_const_block` 的 `ForEach` 臂、新 `eval_const_index`/`const_zero_value`）；checker/HIR/MIR 生成/代码生成未改。
- **风险/注意**：`GlobalInit::Zero` 只在整值初始化（`zeroinitializer`）有上下文；取元素参与算术前必须按元素类型还原成标量零值（`const_zero_value`），否则 `const_int_value` 认不出（P-36）。

## 3. 测试

- `crates/lanc/tests/const_fn.rs` 新增 `const_fn_local_arrays_index_and_foreach_run`（`ARRAY_SRC`）：
  - `const A: [i64;3]`、`const X: i64 = A[1]`、`assert(A[2] == 30)`；
  - `sum_arr`（for-each over `const` 数组）、`sum_local`（局部数组 + `for i in 0..4 { s += a[i] }`）、`nested`（`[[1,2],[3,4]]` 双层 for-each）、`pick(i)`（参数索引局部数组）、`early_break`（for-each 内 `break`/`continue`）、`zero_arr`（`[0i64; 5]` 下标求和）；
  - 全部作 `const`/`assert`，`main` 做运行期对照（含 `sum_local()` 运行期调用）；`--check` + `--run` 返回 0。
- 负例：新增 `index_oob.man`（`a[n]`，`n=2`、长度 2 → `E-UNSUPPORTED`「const fn 的下标越界」）；**移除**旧 `foreach.man` 负例（R20 起数组 for-each 已支持）；`assign_index.man`（下标赋值仍拒）、`depth`/`fuel`/`loop_fuel`/`recursion` 等保持。
- 定向（2026-12-19 16:1x）：`const_fn` **6/6**（5.25s）；测试总数 1425→**1426**。
- precheck（2026-12-19 16:00–16:04，260.8s）：`l-frontend` **66**；`l-hir` + `l-borrow` **143** 全过；`checks` 364 passed + 1 ignored + 18 个 const/shared/enum/foreach/field/layout 系 = **419 passed / 0 failed / 1 ignored**；合计 **628 passed / 1 ignored**（44 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **官方本地全量门**（2026-12-19 16:04–16:18；main `758aaee`（R19 状态提交）+ R20 改动；默认 target、串行、无并发全量门）：**exit 0 / 1426 passed / 0 failed / 6 ignored / 111 result 行 / 732.8s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.04s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；本轮探针临时目录 `man_r20_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `758aaee` + R20；门中修复 AI 提交 `44d832a`（286d：`dist/windows/manifest-helper.ps1` + 文档）、`d61e831`（286e：`dist/windows/inno-smoke.ps1` + 文档）——**均无 Cargo 代码/测试**；R20 提交在其上，**代码/测试树与门树一致**；**1426 = 1425（R19 门）+ `const_fn` 新测试 1**。
- **CI**：R11–R19 success（**R19 `758aaee` ci `50462478485` success**；R18 `45c5e43` ci `50460550989` success）；280–285 success；**286 域 release 仍 failure**（`f480ce7` release `50459401938`、`54e6d48` release `50460752386`、286c `943356c` release `50462437995`、286d `44d832a` release `50463589204` — 修复 AI 域，R21 观察）；`44d832a` ci success；**R20 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R21 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时 `a.out` 文件为历史测试目录产物、无存活进程）；提交 **`09bc7b6`**（feature/docs：`l-mir/src/lower.rs` + `const_fn.rs` + 本证据 + R19/R12 证据注 + 手册 + P-36；7 文件 +306/−13；在 `d61e831` 之上）；状态提交（05/17/22/21/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GL-11a / GAP-28 现状（R20 后）与下一步

- 已落：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小 + 循环/赋值 + R19 有界递归 + **R20 局部/const 数组下标读 + 数组 for-each**。
- **仍缺（GAP-28 🟡）**：位域（**OQ-U-05** 待设计）、const 泛型（**OQ-U-06** 待设计/依赖 GL-04b）、`const fn` **长度位置**（resolve 层未接函数调用；直接 `[i64; n3()]` 与 `const N = n3(); [i64; N]` 均仍不支持）、字符串/非零指针静态初值（`static S: &str`/`const C: &str` 仍「字符串初值暂不支持」）、长度位置比较/逻辑/浮点求值、`const fn` 里结构体/元组字段读、`const fn` `unsafe`。
- **R21 候选**：`static`/`const` 字符串初值（`&str` 落 rodata + fat 指针；`const C: &str` 可读/可打印）；或 `const fn` 结构体字段读（`s.f` 从 `Aggregate` 按字段序取）；或 `const fn` 长度位置（需架构决策：把长度求值移到 const 求值之后/共享求值器，可能跨 1–2 轮）；或位域/const 泛型 OQ 设计稿；或按计划转 **GAP-07**/**GAP-25**。
- **Gate-L 未过、无发布**；GAP-28 🟡；P0 = GAP-03/07/25。
- 文档：本文件、`设计文档/05`（const fn 行）、17/22/三环 R20 注、21 §270、手册（const fn 限制）、R19/R12 证据 R20 注、`KNOWN_PITFALLS` P-36、台账、HANDOFF、manifest、交接。
