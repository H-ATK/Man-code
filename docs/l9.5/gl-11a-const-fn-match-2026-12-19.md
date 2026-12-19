# GL-11a / GAP-28 主线 R22（2026-12-19）：`match` 表达式进常量求值（枚举/`Option`/`Result`/字面量 + 载荷绑定）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R22/40**（GL-11a 剩余）。R21 落了结构体字段读；`match` 表达式在 `const`/`static` 初值与 `const fn` 里仍是 `_ => "必须是常量"`（`HirExprKind::Match` 缺臂）。R22 让 `match` 可作常量：枚举变体（含载荷绑定、`Option`/`Result` 预置变体）、整数/bool/char 字面量、`_` 兜底；`const` 初值、`const fn`（含 arm 读外层局部/参数、返回枚举值）都能用。

## 1. 问题（R22 前实测）

- `const X: i64 = match C { Color::Red => 1, ... }`、`const fn msg_n(m: Msg) i64 { return match m { ... } }`、`match C`/`match 7i64`/`match true`/`match 'm'`/`Option`/`Result` 全部 → `E-UNSUPPORTED`「`const X` 的初值必须是常量（必须是常量）」。
- HIR 已有 `HirExprKind::Match { scrutinee, arms }` + `HirArm { pat, body, span }` + `HirArmPat::{Wild, Lit{kind,ty,value}, Variant{enum_ty,index,bindings}, PreludeVariant{..}}`；checker 已保证穷尽性（字面量/bool 都要 `_` 兜底：`E-MATCH-NON-EXHAUSTIVE`）与绑定类型；只缺常量求值器的 `Match` 臂。

## 2. R22 语义

- **按 arm 顺序取第一个匹配**（与运行期一致）；`_` 通配直接匹配；`Lit`：按 scrutinee 类型比较——`Bool` 取 `value & 1`、`Char` 按 `value as u32`、`Int` 按位宽掩码比较（`value` 是 checker 写好的同宽位模式）；`Zero` scrutinee 与 `value == 0` 匹配。
- **枚举变体模式**（`Variant`/`PreludeVariant`）：`Aggregate` 首项是 tag（`Int(tag)`），其后是载荷字段；`Zero` 枚举视为 **tag 0 + 各载荷字段按类型 `const_zero_value`**（覆盖 `[Msg::Idle; N]` 这类压成零初始化的常量数组）；`tag == arm.index` 即匹配（`enum_ty` 取变体字段类型表）；`Option`/`Result` 走 `PreludeVariant` 同规则。
- **载荷绑定**：`bindings[i] = Some(local)` 把第 i 个载荷值绑定进局部帧；`None`（`_` 位置，如 `Msg::Pair(_, b)`）跳过；绑定**追加到当前帧**（不新建帧），因此 arm 体仍能读外层 `let`/参数（`with_base` 用例），求值后截断恢复；顶层 `const X: i64 = match …` 无帧时临时建帧。
- **arm 体**按 `arm.body.ty`（缺省 match 结果类型）求值；可返回枚举值（`next(Color) -> Color` 再 `match`）、可调用 `const fn`、可做算术/字段/索引等既有常量表达式。
- **无匹配 arm**：checker 已保证穷尽；常量求值里仍显式报「常量 match 没有匹配的模式（checker 应已保证穷尽）」，不给默认值。
- **边界**：枚举 `==`/`!=` 仍不支持（checker `E-TYPE-MISMATCH`；枚举比较用 `match` 或逐字段）；`match` 里的 `return`/块语句不可用（arm 体是表达式；需要多语句用 helper `const fn`）；非 `const fn` 调用、切片/Vec for-each、字段/下标/解引用赋值、引用基字段读、`unsafe`/`unchecked`、`const fn` 结果进数组长度、字符串/非零指针初值、位域（OQ-U-05）/const 泛型（OQ-U-06）仍拒。
- **无新诊断码（仍 100）/关键字/EBNF（65）/样本**；只改 `crates/l-mir/src/lower.rs` 常量求值器（`eval_const_expr` 加 `Match` 臂 + 新 `eval_const_match`；import 加 `HirArm`）；checker/HIR/MIR 生成/codegen 未改（`match` 的运行期 lowering/codegen 早已存在）。

## 3. 测试

- `crates/lanc/tests/const_fn.rs` 新增 `const_fn_match_expressions_run`（`MATCH_SRC`）：
  - `const X = match C`（Color 变体）、`Y = match M`（Msg 载荷绑定 `Move(v)`/`Pair(a,b)`）、`Z = match 7`（整数字面量+`_`）、`B = match true`（bool+`_`）、`CH = match 'm'`（char+`_`）、`ON = match Option::Some(5)`（`Some(v)`/`None`）、`RN = match Result::Err(3u8)`（`Ok(v)`/`Err(e)`）；
  - `const fn cls(x)`（字面量 match）、`msg_n(m)`（枚举 match）、`with_base(m)`（arm 读外层 `let base`）、`zero_enum()`（`const IDLES: [Msg; 3] = [Msg::Idle; 3]` → 零枚举 match → tag 0）、`second(m)`（`Msg::Pair(_, b)` 通配载荷绑定）、`next(c) -> Color`（match 返回枚举，`NCN = match NC`）；
  - `const`/`assert`（13 条）；`main` 做运行期对照（含 `cls`/`msg_n`/`second` 运行期调用）；`--check`+`--run` 0。
- 旧例保持（`const_fn` **8/8**，3.13s）；测试总数 1427→**1428**。
- precheck（2026-12-19 16:35–16:39，244.8s）：`l-frontend` **66**；`l-hir` + `l-borrow` **143** 全过；`checks` 364 passed + 1 ignored + 18 个 const/shared/enum/foreach/field/layout 系 = **421 passed / 0 failed / 1 ignored**；合计 **630 passed / 1 ignored**（44 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **官方本地全量门**（2026-12-19 16:39–16:51；main `4e4a1ba`（修复 AI 286 收尾文档）+ R22 改动；默认 target、串行、无并发全量门）：**exit 0 / 1428 passed / 0 failed / 6 ignored / 111 result 行 / 613.9s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.00s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；本轮探针临时目录 `man_r22_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `4e4a1ba` + R22；门中 Lead/修复 AI 提交 `3d64d32`（286 补充文档）、`49049ce`（修复 AI 287：`dist/linux/make-deb.py` + `.github/workflows/release.yml` 发布脚本，**无 Cargo 代码/测试**）；R22 提交在其上，**代码/测试树与门树一致**；**1428 = 1427（R21 门）+ `const_fn` 新测试 1**。
- **CI**：R11–R21 success（R20 `875c445` ci `50464547647` success；**R21 `55393dd` ci `50465837713` / release `50465837716` 均 success**；R19 `758aaee` `50462478485`）；280–285 success；**286 域 release 已转绿**（286f `1ca78ba` ci/release 均 success：release `50465216369`）；`4e4a1ba` ci success；`3d64d32` ci in_progress；**287 `49049ce`（Linux full deb）ci `50467352707` / release `50467352721` in_progress**（修复 AI 域）；**R22 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R23 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时 `a.out` 文件为历史测试目录产物、无存活进程）；提交 **`1220ff9`**（feature/docs：`l-mir/src/lower.rs` + `const_fn.rs` + 本证据 + R21 证据注 + 手册 + P-38；6 文件 +306/−6；在 `49049ce` 之上）；状态提交（05/17/22/21/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。注：`dist/linux/__pycache__/` 为修复 AI 287 脚本产物（未跟踪，不属本轮、不提交）。

## 4. GL-11a / GAP-28 现状（R22 后）与下一步

- 已落：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+R19 有界递归+R20 数组下标读/数组 for-each+R21 结构体字段读+**R22 `match` 表达式（枚举/字面量/`Option`/`Result`/载荷绑定）**。
- **仍缺（GAP-28 🟡）**：位域（**OQ-U-05** 待设计）、const 泛型（**OQ-U-06** 待设计/依赖 GL-04b）、`const fn` **长度位置**（resolve 未接函数调用）、字符串/非零指针静态初值（`static S: &str`/`const C: &str` 仍「字符串初值暂不支持」）、长度位置比较/逻辑/浮点求值、枚举 `==`、`const fn` `unsafe`。
- **R23 候选**：`static`/`const` 字符串初值（`&str` 落 rodata + fat 指针；需代码生成全局重定位，可能跨 1–2 轮）；或 `const fn` 长度位置架构评估（共享求值器/后移长度求值）；或位域/const 泛型 OQ 设计稿；或按计划转 **GAP-07**（Cap 撤销/派生/UserPtr/MMIO 解映射 → 先设计/OQ）或 **GAP-25**。
- **Gate-L 未过、无发布**；GAP-28 🟡；P0 = GAP-03/07/25。
- 文档：本文件、`设计文档/05`（const fn 行）、17/22/三环 R22 注、21 §272、手册（const fn 限制）、R21 证据 R22 注、`KNOWN_PITFALLS` P-38、台账、HANDOFF、manifest、交接。
