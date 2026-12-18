# `vec_try_reserve(v, additional) -> bool`（2026-12-18，第 245 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 245 轮 = 103/130；目标 3/30。
> 按待修清单 / 100 轮审计 §6“Vec：`try_reserve`/`drain`/`retain`/`vec_iter`”补 **`vec_try_reserve`**；
> 234 轮 `vec_reserve`（溢出/OOM **panic**）的“可恢复”对偶：尝试分配，失败返回 `false`（**不 panic**、Vec 不变）。

## 1. 语义

- `vec_try_reserve(v, additional) -> bool`（`v: Vec<T>` 可变地点；`additional: usize`）；
- 成功：保证 `cap >= len + additional`（必要时按 `max(cap*2, len+additional, 4)` 增长并 `malloc`+`memcpy`+`free`），返回 **`true`**；容量已足够时不分配、返回 `true`；
- **失败（不 panic，Vec 内容与容量不变）返回 `false`**：`len + additional` 溢出 `usize`；容量倍增溢出；`newcap * size` 字节数溢出；`malloc` 返回 null（真实 OOM）；
- 与 `vec_reserve` 对比：`vec_reserve` 在溢出/分配失败时 `panic`（有定义失败）；`vec_try_reserve` 把失败交还调用方（`false`），用于可恢复/探测型场景；
- 规则：`v` 须**可变地点**（`let mut v`；不可变 → `E-TYPE-MISMATCH`“要修改 Vec，第一参必须是可变地点”）；第一参必须是 `Vec<T>`（否则 `E-TYPE-MISMATCH`“第一个参数必须是 `Vec<T>`”）；`additional` 须 `usize`（`E-TYPE-MISMATCH`“vec_try_reserve 的附加容量”）；arity 不在 1/2 → `E-CALL-ARITY`；借用：等价于写 Vec（`let s = &v; …; vec_try_reserve(v, 10)` → `E-BORROW-CONFLICT`“无法写入 `v`：它正被 `&v` 借用”）；
- **效果**：可能 `malloc` → `CriticalSection` 内报 `E-CS-EFFECT`（“`vec_try_reserve` 可能分配”）；`#[no_alloc]`/ISR 的分配使用判定视为分配（与 `vec_reserve` 同级；本地 Vec 的 Drop 本就会触发 `E-UNSUPPORTED`）；
- 返回 `bool`：可直接 `if vec_try_reserve(v, n) { … }` 或 `let ok = vec_try_reserve(v, n)`；
- **`vec_reserve` 行为不变**（仍 panic）。

## 2. 实现

- **`crates/l-hir/src/hir.rs`**：`VecBuiltin` 增 `TryReserve`；
- **`crates/l-hir/src/resolve.rs`**：`"vec_try_reserve" => VecBuiltin::TryReserve`；
- **`crates/l-hir/src/check.rs`**：Vec 臂预取 `bool_ty`；`VecBuiltin::TryReserve` 臂——arity=2、第一参 `Vec<T>` 地点且 `PlaceMut::Yes`、第二参 `usize`，返回 `bool`；
- **`crates/l-mir/src/mir.rs`**：`Rvalue::VecTryReserve { vec, additional, elem, ret }`；**`lower.rs`**：同 `VecReserve` 降级（elem 取自 `Vec<T>`）；
- **`crates/l-codegen-llvm/src/emit.rs`**：收集 `try_reserves`；新增 `@__man_vec_try_reserve_<elem>(ptr %v, i64 %add) -> i1`：
  1. `%len + %add` 溢出（`add > ~len`）→ `fail`（`ret i1 false`）；
  2. 容量已够（`cap >= need`）→ `succ`（`true`）；
  3. 否则计算 `newcap = max(need, cap*2 若未溢出, 4)`；`newcap > usize::MAX / size`（`udiv -1, size`）→ `fail`；
  4. `malloc(newcap*size)` 为 null → `fail`；成功则 `memcpy(old, len*size)` + `free(old)` + 写回 `ptr/cap` → `succ`；
  - 失败路径不改 `v` 的 ptr/len/cap；成功/失败都只 `ret i1`；`Rvalue::VecTryReserve` emit 调用该 helper，返回类型 `i1`（同 239 `StrEq` 的 bool 约定）；
- **`print.rs`**：打印 `vec_try_reserve(v, n)`；**`verify.rs`**：返回值类型、操作数收集、CS 效果（“`vec_try_reserve` 可能分配”）、`alloc_usage`（`#[no_alloc]`/ISR 视为分配）；**`dce.rs`**：写 `v` + 读 `additional`，非纯；**`l-borrow`**：`move_check` 与 `check.rs`（读写检查、操作数、借用 refs 收集）与 `VecReserve` 同臂；
- 文档：13 章 §13.4 现状（`vec_try_reserve`；`with_capacity/try_reserve` 从“仍未实现”移除，剩 `drain/retain/vec_iter/HashMap`）、手册内建列表 + `vec_capacity/vec_reserve/shrink` 后的新说明；21 §231、本证据。

## 3. 回归（checks 346→347；全仓 1314→1315）

- `crates/lanc/tests/checks.rs::vec_try_reserve_runs_and_checks`（新）：
  - 运行：`v=[1,2]`（cap 4）→ `c0=4`；`add: usize = 100`；`ok1 = vec_try_reserve(v, add)` → `true`、`c1=102`；`ok2 = vec_try_reserve(v, 0usize)` → `true`；`huge: usize = 18446744073709551615`；`ok3 = vec_try_reserve(v, huge)` → **`false`**、`c2=102`（不变）；再 `vec_push(v, 3)` → `len=3`、`v[0]+v[1]+v[2]=6`；输出 **`4 102 102 3 6 1 1 0`**（exit 0）；
  - 负例：不可变 Vec → `E-TYPE-MISMATCH`+“可变地点”；`let s=&v; vec_try_reserve(v,10)` → `E-BORROW-CONFLICT`+“`v`”；CS 内 → `E-CS-EFFECT`+“vec_try_reserve”；arity=1 → `E-CALL-ARITY`+“vec_try_reserve”；非 Vec → `E-TYPE-MISMATCH`+“第一个参数必须是 `Vec<T>`”；`additional` 给 `i64` → `E-TYPE-MISMATCH`+“vec_try_reserve 的附加容量”；`#[no_alloc]` 本地 Vec → `E-UNSUPPORTED`+“no_alloc”；
- 既有 346 checks 全过（`vec_reserve` 行为不变）；checks 346→**347**、全仓 1314→**1315**；test_cmd 17、dap 31、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1315** / 93 行 / 诊断码 99 / 全门 **430.0s**（含 Linux musl 交叉 check）；conformance 13 / 57.07s；探针 8 / 2.51s；DAP 31 / 4.57s；test_cmd 17 / 6.02s；checks 347+1 ignored / 162.10s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`a6d8eec`）13 / 55.58s / 探针 2.51s / wall 60.81s；**收口重跑（`897a2d4`）13 / 57.45s / 探针 2.51s / wall 62.88s**（以 `conformance-report.json` 为准：commit=`897a2d4`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`897a2d4` → release run `50320493698` **success**（`dev-latest` Linux full **173,559,965 B**，digest `sha256:778d1983...` 与 `SHA256SUMS-linux` 一致）；CI run `50320494035` **success**（Windows 1315 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- **`vec_reserve` 仍 panic**（本轮的 try 版本是新增，不替换）；**真实 OOM 的 `malloc→null` 失败路径未被测试强制触发**（测试只覆盖 `len+add` 溢出；`newcap*size` 溢出/倍增溢出逻辑在 helper 里，但未逐条注入）；无 allocator 注入/自定义分配器；
- `&mut Vec<T>` 作为第一参仍不收（与 `vec_reserve`/`vec_push` 等既有内建一致：第一参须 `Vec<T>` 地点；`&mut Vec` 可直接下标/切片）；`drain`/`retain`/`vec_iter`/`try_with_capacity` 未做；
- `String` 的 `try_reserve`/`reserve` 系列未做；`Vec` 其它容量语义（`shrink_to`/`reserve_exact`）；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`）；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause）；`&mut [T]` 可变切片/写穿；`str` 排序/`Hash`/`match`/`&str` 变量 `@{}`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
