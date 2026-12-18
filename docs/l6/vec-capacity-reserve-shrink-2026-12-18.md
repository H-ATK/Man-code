# `vec_capacity` / `vec_reserve` / `vec_shrink_to_fit`（2026-12-18，第 234 轮）

> 用户 2026-12-18“继续。并每轮结束后自动下一轮。优先修理待修清单任务”；续期 90→100。
> 第 234 轮（项目 92/100；目标 2/10）按待修清单 / 90 轮审计“Vec 后续（`vec_reserve`/`with_capacity`/`shrink_to_fit`）”补
> **`vec_capacity(v)`、`vec_reserve(v, additional)`、`vec_shrink_to_fit(v)`**；`with_capacity`/`try_reserve` 仍未做。

## 1. 语义

- **`vec_capacity(v) -> usize`**：返回当前容量（`Vec` 布局第 3 字段）；**不修改 Vec**；可读不可变 Vec（不需要可变地点）；不分配（CS 内允许）。
- **`vec_reserve(v, additional)`**：确保 `cap >= len + additional`；
  - 容量已够（`cap >= len + additional`）→ **不分配、cap 不变**；
  - 不够 → 循环倍增（`cap*2`，最小 4）直到 `>= need`，再 `malloc(newcap*size)+memcpy(len*size)+free(old)`；`malloc` 失败 → panic（与 `vec_push` 同 OOM 策略）；容量可能比 `need` 大（不保证精确）；
  - `len + additional` 溢出 → panic（`add > usize::MAX - len` 时 trap）；
  - 元素字节按原样搬移（owned 元素只移动字节、不复制所有权；不析构）；`additional == 0` 足够时不分配；
  - `v` 须**可变地点**（`let mut v`）；可能分配 → CS 内报 `E-CS-EFFECT`（点名 `vec_reserve`）；
- **`vec_shrink_to_fit(v)`**：
  - `cap <= len`（已紧）→ 不动；
  - `cap > len` 且 `len == 0` → `free(ptr)`，`ptr = null`，`cap = 0`（len 已是 0）；元素无需析构（len 0）；
  - `cap > len` 且 `len > 0` → `malloc(len*size)+memcpy(len*size)+free(old)`，`cap = len`；`malloc` 失败 → panic；元素字节按原样搬移（owned 元素不复制所有权、不析构）；
  - `v` 须**可变地点**；可能分配/释放 → CS 内报 `E-CS-EFFECT`（点名 `vec_shrink_to_fit`）；
- 三者都接受直接 `Vec<T>` 地点（与 `vec_len`/`vec_push`/`vec_clear` 一致；`&mut Vec<T>` 自动解引用未做）；Copy 与 owned 元素均可用；不引入新诊断码。

## 2. 实现

- **HIR/check**：`hir.rs` `VecBuiltin::{Capacity, Reserve, ShrinkToFit}`；`resolve.rs` 名字 `vec_capacity`/`vec_reserve`/`vec_shrink_to_fit`；`check.rs` 三臂：
  - Capacity：1 参、`Vec<T>`、返回 `usize`；不要求可变地点；
  - Reserve：2 参、第一参 `Vec<T>`+可变地点、第二参 `usize`（“vec_reserve 的附加容量”）、返回 unit；
  - ShrinkToFit：1 参、`Vec<T>`+可变地点、返回 unit；
  - 错误文案：`E-CALL-ARITY`、`E-TYPE-MISMATCH`（“`vec_reserve` 要修改 Vec，第一参必须是可变地点（`let mut`）”等）。
- **MIR/lower**：`mir.rs` `Rvalue::{VecCapacity { value, ret }, VecReserve { vec, additional, elem, ret }, VecShrinkToFit { vec, elem, ret }}`；`lower.rs` 三臂（elem 取自 `args[0].ty` 的 `Vec(e)`）。
- **verify/dce/print/borrow**：
  - verify：返回类型、used locals、CS 效果（`vec_reserve` → “`vec_reserve` 可能分配”；`vec_shrink_to_fit` → “`vec_shrink_to_fit` 可能分配/释放”；`vec_capacity` 无）；
  - dce：Capacity 读操作数且纯；Reserve/Shrink 写 place（Reserve 读 additional）、不纯；
  - print：`vec_capacity(...)`/`vec_reserve(..., ...)`/`vec_shrink_to_fit(...)`；
  - l-borrow check：操作数收集（Capacity: value；Reserve: additional；Shrink: 无）；move_check：Capacity 读、Reserve 读 place+additional、Shrink 读 place；
- **codegen（`emit.rs`）**：
  - `emit_vec_helpers` 收集 `reserves`/`shrinks`（按 elem id），生成 `@__man_vec_reserve_<id>(ptr %v, i64 %add)` 与 `@__man_vec_shrink_<id>(ptr %v)`；
  - reserve helper：`xor i64 %len, -1` 得 `usize::MAX - len`，`add > max` → trap；循环倍增（`phi` + `select` 最小 4）→ 够则比 `cur == cap` 决定是否 realloc（malloc 失败 panic、memcpy(len*size)、free、store ptr/cap）；
  - shrink helper：`cap > len` 才动；`len == 0` → free+ptr null+cap 0；否则 malloc+memcpy+free+store ptr/cap=len（失败 panic）；
  - `Rvalue::VecCapacity`：`emit_operand` + `extractvalue { ptr, i64, i64 }, 2`；`VecReserve`/`VecShrinkToFit` 调 helper（`place_addr`）。

## 3. 回归（checks 338→339；全仓 1303→1304）

- `crates/lanc/tests/checks.rs::vec_capacity_reserve_shrink_runs_and_rules`（新）：
  - Copy：`Vec<i64>`；`vec_capacity`=0 → push 1 → cap=4 → `vec_reserve(v,2)`（need 3 ≤ 4，不涨）→ cap 仍 4 → `vec_reserve(v,10)`（need 11 → 倍增 4→8→16）→ cap=16 → push 到 len 5 → `vec_shrink_to_fit` → cap=5 → len=5；输出 `0 4 4 16 5 5`（exit 0）；
  - Owned：`Vec<String>` push "aa","bbb" → cap 4 → `vec_reserve(s,5)`（need 7 → cap 8）→ `vec_shrink_to_fit`（cap 2）→ pop 两次（"bbb" 3、"aa" 2）→ `vec_shrink_to_fit`（len 0 → cap 0）→ len 0；输出 `4 8 2 0 0 3 2`（exit 0，无崩溃/无 double free/内容正确）；
  - `--check`：不可变 `Vec` 的 `vec_reserve`/`vec_shrink_to_fit` → `E-TYPE-MISMATCH`+“可变地点”；同程序 `vec_capacity` 不报错（允许不可变）；`vec_reserve(v, 1i64)` → `E-TYPE-MISMATCH`+`vec_reserve`；`vec_reserve(v)` → `E-CALL-ARITY`+`vec_reserve`；
  - CS：`vec_reserve`/`vec_shrink_to_fit` 在 CS 内 → `E-CS-EFFECT`（分别点名）；`vec_capacity` 在 CS 内不报；
  - 溢出 trap：`vec_reserve(v, 18446744073709551615usize)`（len 1）→ 走 panic（exit(9) handler → exit **9**，不挂死/不静默错值）；
- 手工探针：`vec_capacity` 0/4/4/16/5、`vec_reserve` 不涨/涨到 16、shrink 5/2/0；owned 元素内容/长度正确；不可变/CS/溢出诊断符合；
- 既有 338 checks / 全仓 1303 全过；checks 338→**339**、全仓 1303→**1304**；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1304** / 93 result 行 / 诊断码 99 / 全门 **647.9s**（含 Linux musl 交叉 check 通过）；conformance 13 / 99.20s；探针 8 / 2.79s；DAP 29 / 10.14s；test_cmd 16 / 15.77s；checks 339 + 1 ignored / 162.64s；**门后孤儿 0**。
- **报告**：首跑（`7baf9b6`）13 / 94.81s / 探针 2.83s / wall 100.33s；**收口重跑（`e4d43b5`）13 / 92.71s / 探针 3.23s / wall 98.46s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`e4d43b5` → release run `50267480421` **success**（`dev-latest` Linux full **173,542,802 B**，digest `sha256:8ef3dbec...` 与 `SHA256SUMS-linux` 一致）；CI run `50267480212` **success**（Windows 1304 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `with_capacity`（构造带容量）、`try_reserve`（返回 `Result` 的 OOM）、`drain`/`retain`/`iter`、`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标、`&mut Vec<T>` 内建自动解引用；
- `vec_reserve` 容量不保证精确值；倍增 `cap*2` 在极端 `cap` 下未做溢出专项检查（正常内存下不可达）；`vec_shrink_to_fit` 在 OOM 时 panic（不是 Rust 的 best-effort 保留原缓冲）；`len + additional` 溢出已 trap；
- `vec_clear`/`vec_free` 特殊元素（`Shared`/`CriticalSection`/Cap）析构语义未专门验证；`vec_pop`/`vec_insert` 返回值丢弃是否析构未审（E-UNUSED-RESULT 拒直接丢弃；`let _ =` 会析构）；
- DAP 剩余（`(*pp).x + 1`/`*p + *q`/`*p.f()`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`lanc test` 字符串/聚合比较断言、断言宏/格式化消息、参数化、跨文件 fixture；`str` 写入/比较；聚合 `==`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
