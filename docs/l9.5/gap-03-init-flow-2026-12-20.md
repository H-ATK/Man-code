# GAP-03 主线新一批 R8（2026-12-20）：初始化分析第二刀——跨分支/循环 may-init 保守化 + 未初始化读取/方法接收者拒绝

> 新一批 40 轮（用户 2026-12-20 08:14“继续。每轮结束后自动下一轮。直接开40轮”）**R8/40**；GAP-03 第六刀 / GL-04a/GL-10 收口（承接 R7）。前置：R1–R7（`f65c10a`/`58b0e8b`/`b0cad23`/`122c1c6`/`043d5fd`/`27ffe06`/`f7d416c`）。
>
> R7 只拦「显式 `&x`/`&mut x`/`*p` 对未初始化局部」；但初始化标记是**线性**更新的：`if c { s = .. }` 之后把 s 当成已初始化 → `let r = &mut s; *r = new` 会析构未初始化旧值（旧 `--run` **116**）；读未初始化（`string_len(s)`/`h.k`/`x+1`/`let g = s`/`useit(x)`/`for x in v`/`match e`）旧 `--check` 0（garbage/崩溃）；方法接收者 `p.get()` 旧 run 1。**R8** 把初始化分析补成「分支/循环 may-init 保守 + 未初始化读取/方法接收者/字段/下标/match/for-each 一律 `E-UNINIT-USE`」，循环携带首次初始化显式 `E-UNSUPPORTED`。**仍不做**字段级部分初始化跟踪、循环携带 drop 标志；**GAP-03 仍 🟡、Gate-L 未过、无发布**。

## 1. 旧代码实测（R7 后；初始化分析漏洞）

| # | 程序 | R7 `--check` | R7 `--run` | 性质 |
|---|---|---|---|---|
| h1 | `let mut s: String; if c { s = string_from("abc") }; let r: &mut String = &mut s; *r = string_from("zz")` | 0 | **116** | 分支赋值线性置 true → `&mut s` 放行 → 析构未初始化旧值（崩溃） |
| h2 | 同上但 `return string_len(s)`（c=false） | 0 | **116** | 读未初始化（崩溃） |
| h5 | `struct P{x:i64}; impl P{fn get(&self) i64{..}}; let p: P; p.get()` | 0 | **1** | 方法接收者未初始化（garbage） |
| r5 | `let h: H; return h.k` | 0 | **248** | 字段读未初始化 |
| r7 | `let x: i64; let y = x + 1i64` | 0 | **249** | 运算读未初始化 |
| r10 | `let x: i64; return useit(x)` | 0 | **248** | 实参读未初始化 |
| r2 | `let mut s: String; drop(s)` | 0 | 0 | 对未初始化调 drop glue（未初始化旧值） |
| r3 | `let mut s: String; s = s` | 0 | 0 | 自赋值读未初始化 |
| r4 | `fn pick() String { let s: String; return s }` | 0 | 0 | 返回未初始化值 |
| r6 | `let c: bool; if c { return 1 }` | 0 | 0 | 条件读未初始化 |
| r8 | `let s: String; let g: String = s` | 0 | 0 | `let` 移值读未初始化 |
| r9 | `let v: Vec<i64>; for x in v {}` | 0 | 0 | for-each 遍历未初始化 |
| h6 | `let mut s: String; while i < 1 { s = ..; i = i + 1 }; &s` | 0 | 0 | 循环内首次初始化 owned 局部（循环 0 次路径/后续轮旧值） |
| h7 | `let mut s: String; if c { if c { s = .. } }; string_len(s)` | 0 | 0 | 嵌套分支单路径赋值 |
| r11 | `if c { s = .. }; let g: String = s` | 0 | 0 | 分支后读（c=true 凑巧 0；c=false 会 UAF） |

## 2. 修（`l-mir/src/lower.rs`）

### 2.1 may-init（`initialized: Vec<bool>` 从线性 → 路径交集）

- **`if`**：`init_before` 快照；then 从 before 开始，记录 `then_end` 与 `then_falls`（分支末块 `term.is_none()`，即未 return/break/continue）；else 用 `reset_init(before)` 重置后降级，记录 `else_end`/`else_falls`；合并 = 所有**落空**分支 end 状态的**交集**（无 else 时 else 状态 = before；两侧都不落空 → 保持 before）；结果长度补到 `max(各分支 end 长度, locals.len())`，分支内新建局部此后为 false（已出作用域）。
- **`else { ... }` 块**：语法层 parser 把 else 块包成 `If { cond: true, then: block, otherwise: None }`（AST 无 Block 语句）；lowering 识别该形状**按块线性降级**（永远执行、无 else 分支；初始化状态直接流下去）——否则 `if c { s=a } else { s=b }` 会被保守判成 s 未初始化。
- **循环**（`while`/`for`/`for-each`（切片/索引式）/`loop`）：进入前快照；循环体从 before 开始；循环后 `reset_init(before)`（循环可能 0 次；`break` 路径赋值也不计入）。循环体内部赋值/使用照常线性（`while c { s = ..; use s }` 允许）。
- **对齐**：`reset_init(snap)` = snap 拷贝后 `resize(self.locals.len(), false)`；`new_local` 仍 push true（引用/临时/绑定默认已初始化）——否则分支/循环后新建局部 id 与 `initialized` 下标错位（开发中实测 `index out of bounds: len 4 index 7`）。
- **循环内首次初始化 owned 局部**（根局部在循环外声明、循环内首次赋值，且 `place_needs_drop`）：第 1 轮未初始化、后续轮有旧值可析构，需要运行时 drop 标志 → 明确 `E-UNSUPPORTED`「不能在循环内首次初始化 owned 局部 `x`：循环携带初始化/析构状态未实现」；help「先在循环外用 `let mut x = ...` 初始化；或在循环体内用 `let` 声明新局部」。已初始化后循环内重赋值（R7）仍每轮 drop 旧值；循环体内 `let` 新局部不受限；Copy 局部不受限（只读才受 may-init 约束）。
- 循环外声明 → 循环内赋值后**循环后读**：`reset_init(before)` 使仍视为未初始化 → 拒绝（保守；须先循环外初始化）。

### 2.2 未初始化读取/方法接收者拒绝（`E-UNINIT-USE`，R7 已有码 102，无新码）

- **`lower_operand`**：`try_place` 成功读地点时 `uninit_read_ok` → 未初始化 →「读取未初始化的局部 `name`：先初始化或整体赋值后再用」（覆盖实参、二元运算、条件、返回、内建参数、索引下标等）。
- **`lower_expr` Local**：`let g = s` / 闭包捕获 / 直接值读。
- **Field 读**（`h.k`、切片 `.len`）、**Index 读**（`v[i]`/`a[i]` 的 base）、**切片基址**（`v[a..b]`/`&v[a..b]`）、**match 被匹配值**（含字面量 match 与 enum match）。
- **`drop(s)`**：参数先经 `lower_operand` → 读取错误；`drop` 专用洞另有 `is_initialized` 守卫（「不能析构未初始化的局部」；当前参数读取先命中）。
- **方法接收者**：`p.get()` 的 `try_place(recv)`（Dyn 与 Static `&self`/`&mut self`）→ 未初始化 →「不能调用未初始化的局部 `p` 的方法：先初始化或整体赋值后再调用」；`self` 值接收者经 `lower_operand` → 读取错误。
- **for-each**：`for x in v`（Vec）`try_place(iter)` → 读取错误；切片/数组路径经 `lower_expr(iter)`（Local/Ref/Index/Slice 守卫）覆盖。
- 与 R7 守卫关系：`&x`/`&mut x`（「不能借用未初始化的局部」）与 `*p`（「不能解引用未初始化的局部」）不变；`*((p as usize) as *mut T)` 等临时/已初始化指针仍不受限；`*r = new` 在 `&mut` 守卫下 pointee 必已初始化。
- **计数/诊断**：诊断码仍 **102**（`E-UNINIT-USE` 为 R7 新增；R8 无新码）；18/l2/10 无新增行。

## 3. 测试与证据

- 新测试文件 `crates/lanc/tests/init_flow.rs`（**2 项**）：
  - **`branch_and_loop_init_flow_is_conservative`**：负例 10 组——if 单分支后 `&mut s`+`*r = new`（「不能借用未初始化的局部 `s`」）；if 后读；嵌套 if 后读；if 后 `let g = s`（均「读取未初始化的局部 `s`」）；`while`/`for`/`loop` 内首次初始化 owned（`E-UNSUPPORTED`「不能在循环内首次初始化 owned 局部 `s`」）；Copy `if` 单分支后读、循环内赋值后读（「读取未初始化的局部 `x`」）。正例 8 组（`--run` 0）：if/else 两分支都赋值后借用读；else-if 链；if 后整体赋值；分支内赋值后立刻使用；循环前已初始化再循环内重赋值；循环体内 `let` 新局部；循环前已初始化在 if 分支内重赋值；Copy 两分支都赋值。
  - **`uninit_reads_and_method_receivers_are_rejected`**：负例 15 组（`E-UNINIT-USE`）：`string_len(s)`、`drop(s)`、`s = s`、`return s`、`h.k`、`if c`、`x + 1`、`let g = s`、`for x in v`、`useit(x)`、`p.get()`（「不能调用未初始化的局部 `p` 的方法」）、`v[0]`、`a[0]`、`match x`（字面量）、`match e`（enum）；正例 2 组（`--run` 0）：先整体赋值后读/方法/调用/遍历；部分初始化聚合仅写字段不读（`let mut h: H; h.s = a`）。
  - 定向 `init_flow` **2/2**（10.74s）。
- 回归：R8 代码在**未加 init_flow 时** precheck 全过（61 行 / **879 passed / 0 failed / 1 ignored**；`checks` 372/1 ignored、`cli` 44、`test_cmd` 25、`field_moves` 3；musl 0、clippy 0、fmt 0）——既有测试无回归；加 `init_flow` 后 precheck/gate 见下。
- **precheck**（2026-12-20 11:36–11:40，**197.4s**；开跑 `85bda92`（修复 AI 390；含 387–390：`cli` 44、`lsp` 8、`dap` 103；`lsp`/`dap` 不在 precheck）+R8）：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **62 行 / 881 passed / 0 failed / 1 ignored**（`checks` 372/1 ignored、`cli` 44、`test_cmd` 25、`init_flow` 2、`field_moves` 3）。
- **官方门（2026-12-20 11:39:56–11:49:18，开跑 HEAD `d98ecce`（391 证据；含修复 AI 387–391；树含 R8 未提交改动 + 修复 AI WIP 文档）；默认 target、串行）**：**exit 0 / 1585 passed / 0 failed / 6 ignored / 130 result 行 / 561.6s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（2.02s）；`checks` 372/1 ignored、`cli` 45、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`init_flow` 2、`field_moves` 3；conformance 14/14；**1585 = 门快照基线 1583 + R8 2**（基线 = R7 最终 1577 + 修复 AI 387 `cli` 2 + 388 `cli` 1 + 389 `lsp` 1 + 390 `dap` 1 + 391 `cli` 1）。**P-51**：窗内 392（`268f833`：`target list` 损坏项告警；`cli` 45→46）、393（`c1758f6`：`lanc edit` 非 UTF-8/读错误不再当空文件；`cli` 46→47）、394（`0362c45`：`doc --out` 缺值/`md+out` 冲突；`cli` 47→48）落盘（`targets.rs`/`main.rs`/`cli.rs` + `tests/cli.rs`）→ 门末/最终 HEAD `89d5505`（394 证据）；最终 HEAD 先 `cargo build -p lanc` 再 touch `tests/cli.rs`/`tests/test_cmd.rs` 跑 `--bin lanc` **63/63** + `--test cli` **48/48** + `--test test_cmd` **25/25**（exit 0）；**最终 1589 = 门 1585 + 392 cli 1 + 393 cli 1 + 394 cli 1 + 395 cli 1**（P-51 追加：395 `125ec66` `lanc run --freestanding` 构建前拒绝；`cli` 48→49；`build.rs`+`tests/cli.rs` 在 P-51 后、收口提交前落盘；最终 HEAD `c491cc5` 先 build 再 touch 跑 `--bin lanc` 63/63 + `--test cli` **49/49** + `--test test_cmd` 25/25；P-51 一并覆盖 395）。
- 测试总数：**门 1585**（= 门快照基线 1583 + R8 2）→ **最终 1589**（门 1585 + 窗内 392 `cli` 1 + 393 `cli` 1 + 394 `cli` 1 + 395 `cli` 1；P-51 追加 395）；诊断码 **102**（R8 无新码）。
- **CI**：**R7 `0cbbe15` ci success**（release cancelled；`f7d416c` 随推无独立 run）；`e484e23`/`06d0536`/`d98ecce` ci success；修复 AI 387–394 runs 写稿时 in_progress（release 部分 cancelled/pending，由其跟踪）；**R8 推送后触发（pending；R9 回填）**。
- **提交/孤儿**：**门后孤儿 0**；提交 **`bd72ae6`**（9 文件 +941/−11；`lower.rs` + 新 `init_flow.rs` + 证据 + 22/17/三环/10/21 §298/P-65）+ 状态提交（HANDOFF/manifest/交接/台账/hash/CI 回填）。

## 4. 边界（如实）

- **字段级部分初始化跟踪未做**：`let mut h: H; h.s = string_from("a");` 只写字段允许；读 `h.s`/`&h.s` 仍保守 `E-UNINIT-USE`（根 h 未整体初始化）；作用域末对未初始化根不自动 drop（保守泄漏，不 garbage drop）；`h = H(..)` 整体赋值后正常。数组/元组/嵌套字段同理。
- **循环携带初始化**（循环外 `let mut s: T` 未初始化、循环内首次赋值）→ `E-UNSUPPORTED`（需运行时 drop 标志）；循环外先初始化即可循环内重赋值（每轮 drop 旧值）；循环后读也要求循环前已初始化（保守）。
- `match` 各 arm 内无赋值语句（arm body 单表达式）→ 不参与 may-init 交集；`return`/`break`/`continue` 分支不参与交集（已按落空分支处理）；`break` 路径上的赋值不计入循环后状态。
- 未初始化读取经 raw 指针 `*p`（unsafe）仍是 GAP-04 边界；`*r`/`*b`（R7）仍靠 `&mut`/Box 初始化守卫；部分初始化 `h` 的 `*r = new` 经 `&mut h.s` 已被借用守卫拒绝。
- 仍缺：FnMut/FnOnce、`*r` replace/swap、按 arm 结束 Drop、下标移出/部分 move、`Box` 字段部分移动、`for` 借用、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-03 🟡**。
- 旧代码 `--run` 0 的读未初始化场景是 garbage 凑巧；h1/h2/h5/r5/r7/r10 等旧 run 非 0（116/1/248/249）；不声称旧 FAILED 测试。
- **D90（`e878a7d`；用户 10:34「D90 已批：全部功能不后置」）**：1.0/Gate-L 全部功能必须实现、不后置/不省略；上述「仍缺」均为 1.0 必做项。
