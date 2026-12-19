# GL-11b / GAP-29 主线 R24（2026-12-19）：NLL 收尾——驱动风格借用回归 + 引用绑定重赋值修复

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R24/40**（GL-11b 收尾）。R23 落了 NLL 第一刀（借用按持有者最后一次使用结束）；R24 把**驱动/内核风格**的借用模式钉成回归集，并修掉 checker 对 `&T` 绑定重赋值的误报（`let mut r: &i64 = &x; r = &y` 曾报 `E-ASSIGN-IMMUTABLE`「不能通过 `&T` 写」）；同时确认两阶段借用对方法接收者已可用（`p.bump(p.b)`）。

## 1. 问题/现状（R24 前实测）

- `let mut r: &i64 = &x; r = &y` → `E-ASSIGN-IMMUTABLE`「不能通过 `&T` 写」（`let mut m: &mut i64 = &mut x; m = &mut y` 却可以）——`place_mutability` 对**裸局部**先按局部类型 `Ref{mutable:false}` 判，把「写绑定 r 本身」误当成「通过 `&T` 写」；经引用/投影写（`*r = …`、`r.a = …`、`s[0] = …`）才应看引用可变性。
- 两阶段借用（Rust `v.push(v.len())` 类）：Man 的 `vec_push(v, vec_len(v))` 本来就先算实参；方法接收者 `p.bump(p.b)`（`&mut self` + 自身字段实参）实测已可编译运行（`twophase_method` 探针 OK）——**不需要**新增两阶段机制；R24 把它写成回归。
- 驱动风格借用模式（字段拆分、`&mut` 字段 + 另一字段写、`&self`/`&mut self` 方法、`&mut [i64]` 缓冲区、切片传参/循环/早返回、`Vec` 循环临时切片、引用绑定重赋值）此前只有零散覆盖；NLL 后需要一套集中回归，防主线下轮把 NLL 或路径拆分改退。

## 2. R24 改动

- **checker 修复**（`crates/l-hir/src/check.rs`）：新增 `assign_target_mutability`，只用于 `Assign`/`AssignOp` 的左边：
  - **裸局部**（`HirExprKind::Local(id)`）：按 `self.muts.get(id)` 判——`let mut r` → 可写 `r = …`/`r += …`；否则 `E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」（含 `r: &T`/`r: &mut T` 绑定；`let mut r: &mut T; r = &mut y` 也可）；
  - **带投影/解引用**（`r.a = …`、`r[0] = …`、`*r = …`、`p.x = …`、`s[0] = …`）：仍走 `place_mutability`——`&mut T` 可写、`&T` 不可写（`不能通过 `&T` 写` / `不能通过 `*const T` / `&T` 写` 原样保留，既有负例不变）；
  - 其他调用点（`vec_push(v, …)` 等内建要求可变地点、方法接收者、`&mut` 参数）**不动**，`let v: &mut Vec<T>; vec_push(v, …)` 等仍按引用可变性可用。
- **无新诊断码（100）/关键字/EBNF（65）/样本**；checker 单点改动 + 新回归测试；HIR/MIR 生成/codegen 未改。
- **两阶段借用评估结论**：方法接收者场景实测已可用（`p.bump(p.b)`、`c.add(c.n)`）；`vec_push(v, vec_len(v))` 类内建实参先求值也天然可用；**不做**通用两阶段借用（Rust 的 reservation/activation 两阶段）——当前 MIR 求值顺序已覆盖真实用法；剩余边界写进证据/交接。
- **驱动风格回归**（`crates/lanc/tests/nll_driver.rs`，**3 项**）：
  - `driver_style_borrow_patterns_run`（`DRIVER_POSITIVE_SRC`，`--check`+`--run` 0；8 组）：
    ① 字段拆分：`&mut p.a` 活跃时写 `p.b`、`*ra = …`；
    ② 两字段共享借用并存；
    ③ 方法调用 + 自身字段实参 `p.bump(p.b)`（两阶段接收者）；
    ④ 方法循环 + NLL：`rq.get()` 最后使用后调 `q.bump(...)`；
    ⑤ `&mut [i64]` 缓冲区 `fill(sl, 4)` → `data[0..4]` 共享切片 `sum`/`first_pos` → 切片最后使用后写 `data[0]`；
    ⑥ 引用绑定重赋值（R24 修复）：`let mut r: &i64 = &x; r = &y;`、`let mut mr: &mut i64 = &mut x; *mr=5; mr = &mut y; *mr=6;`（运行期核对 a=1,b=2,x=5,y=6）；
    ⑦ `Vec` 循环：临时切片最后读后继续 `vec_push`；
    ⑧ 早返回 + 借用：`first_pos(&data[0..4])`（循环里借用元素、满足条件立即 return）。
  - `driver_style_borrow_violations_are_rejected`（8 负例，`E-BORROW-CONFLICT`+needle）：字段写后仍用（`无法写入 p.a`）、`&mut` 字段活跃时读同字段（`无法读取 p.a`）、字段借用活跃时调 `&mut self` 方法（`&p.a` 与 `&mut p` 冲突）、切片活跃时写底层（`无法写入 d[…]`）、两个 `&mut p.a`、`&mut p.a` 后取 `&p.a`、`&mut p.a` 活跃时调 `&self` 方法（`&mut p.a` 与 `&p` 冲突）、`&mut p` 活跃时写 `p.b`（`无法写入 p.b`）。
  - `reference_binding_reassignment_requires_let_mut`（5 负例）：`let r: &i64; r = &y` 与 `let m: &mut i64; m = &mut y` → `E-ASSIGN-IMMUTABLE`+「这个变量没有用 `let mut` 声明」；`*r = …` → `不能通过 `*const T` / `&T` 写`；`r.a = …`（`&P`）与 `s[0] = …`（`&[T]`）→ `不能通过 `&T` 写`（既有投影写规则不回归）。
- **仍缺（GL-11b/GAP-29 🟡，如实）**：函数返回借用不传播（`str_trim(m)` 的 `&str`、`&mut` 视图经函数返回）；Index/Deref 精确路径（`a[0]`/`a[1]` 同路径）；通用两阶段借用（reservation/activation）不做（当前求值顺序已覆盖方法接收者/内建实参用法）；显式生命周期参数/结构体带借用字段不做；真实内核/硬件跑测（GL-11d）；`&T` 绑定重赋值已修（`let mut` 语义）；`*const T` 写仍拒。
- **测试**：新 `crates/lanc/tests/nll_driver.rs` **3 项**（3.41s）；`nll` 2/2、`borrow_soundness` 42/42、`checks` 364 保持；测试总数 1431 → **1434**。
- **precheck**（2026-12-19 17:40–17:46，300.6s）：`l-frontend` **66**、`l-hir`+`l-borrow` **143**、`clippy` **0**；`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `dap` 52 + 18 系 57 全部通过（**唯一失败**：`dap_pause_while_running_stops_with_pause_reason`，修复 AI 289 的新 DAP 测试；该次 precheck 与修复 AI 289 提交/运行并发，随后单独 `cargo test -p lanc --test dap` **53/53 通过**（19.20s），判定为并发/时序抖动，非本主线改动；`dap.rs` 非本轮文件）。除 dap 外：66+143+468 = **677 passed / 1 ignored**（`checks`+`nll`+`nll_driver`+`borrow_soundness`+18 系 = 468/1 ignored）。
- **官方本地全量门**（2026-12-19 17:46–18:01；main `8162577`（修复 AI 289：DAP 运行中 pause；dap 52→53）+ R24 改动；默认 target、串行、无并发全量门）：**exit 0 / 1435 passed / 0 failed / 6 ignored / 113 result 行 / 779.8s / `QUALITY GATE PASSED`**；`cargo fmt --check` 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（1.94s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针临时目录 `man_r24_probe` 已清理）。`dap` 53/53 在门内通过（precheck 并发抖动未复现）。
  - **并发/窗口如实记录**：门启动于 `8162577` + R24；门中修复 AI `8b39c5d`（289 回填：待修清单）、`a3ed0f0`（290：`dist/linux/make-rpm.py` + `.github/workflows/release.yml`，**无 Cargo 代码/测试**）；R24 提交在其上，**代码/测试树与门树一致**；**1435 = 1434（R23 1431 + `nll_driver` 3）+ 修复 AI 289 `dap` 1**。
- **CI**：R11–R23、280–289 success（**R23 `f15f7eb` ci `50471690003` / release `50471690075` 均 success**；**289 `8162577` ci `50472454555` / release `50472454576` success**；`8b39c5d` ci in_progress；`a3ed0f0` ci/release in_progress — 修复 AI 290）；**R24 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R25 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针目录 `man_r24_probe` 已清；`dist/linux/__pycache__/` 已不在工作树）；提交 **`8274bd9`**（feature/tests/evidence：`l-hir/src/check.rs` + `tests/nll_driver.rs` + 本证据 + 手册 + P-40；5 文件 +381/−3；在 `a3ed0f0` 之上）；状态提交（10/17/22/21/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 3. 现状与下一步

- R24 后：NLL 第一刀（R23）+ 驱动风格借用回归/引用绑定重赋值（R24）→ GL-11b 主体可用；**GAP-29 仍 🟡**（返回借用传播/Index·Deref 精确路径/真实驱动内核跑测/GL-11d 独立验证）。
- **R25 候选**：转 **GL-11c**（`Box`/`HashMap`/系统服务 std/async——D88 当前 1.0；评估最小可验证切片，如 `Box<T>`/`HashMap<K,V>` 或 async 语法/运行时第一步）；或 **GAP-07**（Cap 撤销/派生/UserPtr → OQ 设计 + 最小可验证）；或 **GAP-25**（conformance/错编译/CI 证据）；或 GL-11a 剩余（字符串静态初值/长度位置/OQ-U-05/06）。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28 🟡、GAP-29 🟡。
- 文档：本文件、10 章（BR-3/§3.4/状态）、17/22 GAP-29、三环 GL-11b、手册借用段、21 §274、`KNOWN_PITFALLS` P-40、台账、HANDOFF、manifest、交接。
