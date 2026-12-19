# GL-11a / GAP-28 主线 R21（2026-12-19）：`const fn`/`const` 结构体字段读

> **R22 后续更新（2026-12-19）**：`match` 表达式进常量求值（枚举/`Option`/`Result` 变体 + 载荷绑定、整数/bool/char 字面量、`_` 兜底）已自 R22 起支持（见 `gl-11a-const-fn-match-2026-12-19.md`、21 §272、P-38）；本文「`match`/枚举解构仍拒」以 R22 为准；枚举 `==` 仍不支持（checker `E-TYPE-MISMATCH`）。

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R21/40**（GL-11a 剩余）。R20 补了 `const fn` 数组下标读 + 数组 for-each；R20 实测 `P.a`/`l.p.b`/`PS[1].a`/`p.a`（参数结构体）全部落 `_ => "必须是常量"`。R21 补上**常量求值器的结构体字段读**（`Aggregate`/`Zero` 按声明序取字段），使 `const`/`static` 初值与 `const fn` 能读写结构体字段（含嵌套、数组元素结构体、返回结构体、局部结构体、字段后继续索引）。

## 1. 问题（R21 前实测）

- `struct Pair { a: i64, b: i64 }; const P: Pair = Pair(1,2); const X: i64 = P.a` → `E-UNSUPPORTED`「`const X` 的初值必须是常量（必须是常量）」；`L.p.b`、`W.k[1]`、`PS[1].a`、`const fn sum(p: Pair) { return p.a + p.b }` 同样失败（`HirExprKind::Field` 落到 `_`）。
- 求值器已有结构体构造 → `GlobalInit::Aggregate`（声明序）、`Zero`、`const_zero_value`（R20）与数组下标读（R20）；只缺 `Field` 读。

## 2. R21 语义

- **结构体字段读**（`HirExprKind::Field` → 新 `eval_const_field`）：
  - 基类型必须是**结构体**（`TyData::Struct`）；字段先按 checker 的 `field_by_name` 校验存在（未知字段 checker `E-FIELD-UNKNOWN`）；常量求值从 `GlobalInit::Aggregate` 按**声明序**取第 `idx` 项。
  - 支持：`const` 结构体字段（`P.a`）、嵌套字段（`L.p.b`）、数组元素结构体字段（`PS[1].a`）、`const fn` 参数结构体字段（`sum(p: Pair)`）、`const fn` 局部结构体字段（`let p = Pair(..); p.a`）、`const fn` 返回结构体字段（`mk(8,9).a`）、字段后再索引（`W.k[1]` → 字段返回 `Aggregate`/`Zero`，R20 索引直接接上）、枚举字段的整值传递（`W.m` 返回 `Aggregate`；`match` 常量求值仍不支持，R21 不扩）。
  - **全零结构体**（`GlobalInit::Zero`，如 `Pair(0,0)` 压成 `Zero`）取字段时按字段类型还原零值（复用 R20 `const_zero_value`：Int→`Int(0)`/Bool→`Bool(false)`/Char→`Char('\0')`/Float→`Float(0.0)`；聚合/指针/枚举/结构体仍 `Zero`），保证 `ZP.a + 1` 可算。
  - 引用/指针基字段读（`p.a`，`p: &Pair` 的自动解引用）在常量求值里没有引用值表示 → `E-UNSUPPORTED`「const fn 的字段读取不支持引用/指针基（常量求值无引用值；用值传参）」。
- **仍拒绝**：非 `const fn` 调用；`const fn` 切片/Vec for-each；字段/下标/解引用**赋值**（R12 边界不变）；`match`/枚举载荷解构；`unsafe`/`unchecked`；`const fn` 结果进数组长度（resolve 未接）；字符串/非零指针静态初值；位域（OQ-U-05）/const 泛型（OQ-U-06）。
- **无新诊断码（仍 100）/关键字/EBNF（65）/样本**；只改 `crates/l-mir/src/lower.rs` 常量求值器（`eval_const_expr` 加 `Field` 臂 + 新 `eval_const_field`）；checker/HIR/MIR 生成/codegen 未改（结构体构造、字段读的运行期 codegen 早已存在；R21 只补编译期求值）。
- **实现**：`eval_const_field(base, name, …)`：`types.data(base_ty)` 取 `Struct` → `struct_def(id)` 找字段 `idx`/`field_ty` → `eval_const_expr(base, base_ty)` → `Zero` 用 `const_zero_value(field_ty)`；`Aggregate` 取 `items[idx]`；否则显式错误。

## 3. 测试

- `crates/lanc/tests/const_fn.rs` 新增 `const_fn_struct_field_reads_run`（`FIELD_SRC`）：
  - `const P: Pair`/`X = P.a`、嵌套 `L.p.b`、字段后索引 `W.k[1]`、数组元素结构体 `PS[1].a`/`PS[0].b`、全零结构体 `ZP.a + 1`；
  - `const fn sum(p: Pair)`、`sum_line(l: Line)`（嵌套字段）、`mk(a,b) Pair` → `mk(8,9).a`、局部结构体 `local_pair()`（`let p = Pair(..); let l = Line(p,13); l.p.b + l.k`）；
  - `const` 初值与 `assert`（`P.a == 1`、`sum_line(L) == 18`、`mk(8,9).b == 9`、`local_pair() == 25`、`PS[1].a == 3`）；`--check`+`--run` 返回 0。
- 旧负例/正例保持（`const_fn` **7/7**，0.34s）；测试总数 1426→**1427**。
- precheck（2026-12-19 16:21–16:25，198.6s）：`l-frontend` **66**；`l-hir` + `l-borrow` **143** 全过；`checks` 364 passed + 1 ignored + 18 个 const/shared/enum/foreach/field/layout 系 = **420 passed / 0 failed / 1 ignored**；合计 **629 passed / 1 ignored**（44 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **官方本地全量门**（2026-12-19 16:25–16:32；main `875c445`（R20 状态提交）+ R21 改动；默认 target、串行、无并发全量门）：**exit 0 / 1427 passed / 0 failed / 6 ignored / 111 result 行 / 400.8s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.01s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；本轮探针临时目录 `man_r21_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `875c445` + R21；门中修复 AI 提交 `1ca78ba`（286f：`dist/windows/inno-smoke.ps1` + 文档，**无 Cargo 代码/测试**）；R21 提交在其上，**代码/测试树与门树一致**；**1427 = 1426（R20 门）+ `const_fn` 新测试 1**。
- **CI**：R11–R20 success（R19 `758aaee` ci `50462478485` success；**R20 `875c445` ci `50464547647` success**）；280–285 success；**286 域 release 已转绿**：286f `1ca78ba` release `50465216369` **success**（此前 `f480ce7`/`54e6d48`/`943356c`/`44d832a`/`875c445` release 曾 failure — 修复 AI 域，`1ca78ba` 修复后绿；`1ca78ba` ci in_progress）；**R21 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R22 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时 `a.out` 文件为历史测试目录产物、无存活进程）；提交 **`22a0ae0`**（feature/docs：`l-mir/src/lower.rs` + `const_fn.rs` + 本证据 + R20 证据注 + 手册 + P-37；6 文件 +217/−4；在 `1ca78ba` 之上）；状态提交（05/17/22/21/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GL-11a / GAP-28 现状（R21 后）与下一步

- 已落：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+R19 有界递归+R20 数组下标读/数组 for-each+**R21 结构体字段读**。
- **仍缺（GAP-28 🟡）**：位域（**OQ-U-05** 待设计）、const 泛型（**OQ-U-06** 待设计/依赖 GL-04b）、`const fn` **长度位置**（resolve 未接函数调用；`[i64; n3()]` 与 `const N = n3(); [i64; N]` 仍不支持）、字符串/非零指针静态初值（`static S: &str`/`const C: &str` 仍「字符串初值暂不支持」）、长度位置比较/逻辑/浮点求值、`const fn` 里 `match`/枚举解构/引用参数、`const fn` `unsafe`。
- **R22 候选**：`static`/`const` 字符串初值（`&str` 落 rodata + fat 指针；`const C: &str` 可读/可打印；需 codegen 全局静态→rodata 指针重定位，可能跨 1–2 轮）；或 `const fn` 长度位置架构评估（需共享求值器/后移长度求值）；或位域/const 泛型 OQ 设计稿；或按计划转 **GAP-07**/**GAP-25**。
- **Gate-L 未过、无发布**；GAP-28 🟡；P0 = GAP-03/07/25。
- 文档：本文件、`设计文档/05`（const fn 行）、17/22/三环 R21 注、21 §271、手册（const fn 限制）、R20 证据 R21 注、`KNOWN_PITFALLS` P-37、台账、HANDOFF、manifest、交接。
