# 数组 `[T; N]`、`&[T; N]`、`&[T]`/`&mut [T]` 切片与再切片（2026-12-18，第 243 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 **100→130**；第 243 轮 = 101/130；新目标 30 轮第 1 轮。
> 按待修清单 / 100 轮审计 §6“Vec/切片：数组 `[T;N]` 切片、`&[T]`/`&mut [T]` 再切片”补：
> 237 轮已有 `v[a..b]`（Vec）、241 轮已有 `&Vec`/`&&Vec` 引用链；本轮把切片基补齐到 **数组与切片**。
> 顺带修掉一个 **DCE 真 bug**：`VecSlice` 曾把基误标成“写”，裸局部数组字面量会被 DCE 当死赋值删掉 → 切片读到未初始化栈（见 §2.4）。

## 1. 语义

- **切片基**现支持四类（加引用链）：
  - `Vec<T>` / `&Vec<T>` / `&mut Vec<T>` / `&&Vec`…（237/241 已有，行为不变）；
  - **`[T; N]`**：`a[1..3]`（数组局部/字段/数组元素地点；`lower_place` 取数组首地址，长度 N 为静态常量）；
  - **`&[T; N]` / `&mut [T; N]`**：`let r: &[i64; 4] = &a; r[2..4]`（逐层 Deref 到数组首地址，长度 N 静态）；
  - **`&[T]` / `&mut [T]`（及 `&&[T]` 等引用链）**：`let xs: &[i64] = (&a) as &[i64]; xs[1..4]`；`let mut xs2: &mut [i64] = (&mut a) as &mut [i64]; xs2[0..2]`；**Vec 切片再切** `let vs = v[1..4]; let ss = vs[1..3]`（`vs` 是 `&[T]`）；
- 结果一律 **`&[T]` 只读视图**（`&mut [T]` 切片也只读；写穿元素仍 `E-ASSIGN-IMMUTABLE`）；仅 **Copy 元素**；`a/b` 须 `usize`；运行期 `a <= b <= len` 否则 panic（trap；数组用 N、切片用胖指针 len、Vec 用 len）；空切片合法；
- 基须是可寻址地点（`(&a)[0..1]` 非地点 → `E-UNSUPPORTED`“基必须是可寻址地点”）；`&str`/结构体等非切片基仍 `E-TYPE-MISMATCH`“只支持 `Vec<T>`/`[T; N]`/`&[T]` 基（含引用链）”；非 Copy 元素（`[String; N]`、`&[String]`、`Vec<String>`）→ `E-UNSUPPORTED`“切片基的元素不是 Copy…”；
- **借用（v1 词法）**：
  - `let s = a[0..1]; a[0] = 9`、`let s = a[0..1]; a = [...]` → `E-BORROW-CONFLICT`（切片借用落在数组局部 `a` 上，root=a）；`a[0]=9` 报“无法写入 `a[…]`：它正被 `&a` 借用”；
  - `let mut xs: &mut [i64] = (&mut a) as &mut [i64]; let s = xs[0..1]; xs[0] = 9` → `E-BORROW-CONFLICT`（`xs.ptr.*[…]`：正被 `&xs` 借用）；需内层块/先结束切片作用域；
  - `&[T]` 再切片绑定 `xs`（root=xs）；`&[T;N]` 基绑定 `r`（root=r）。

## 2. 实现

### 2.1 MIR（`crates/l-mir/src/mir.rs`、`lib.rs`）
- 新增 `pub enum SliceBase { Vec, Array(u64), Slice }`（`Array(N)` 携带静态长度；`Slice` 表示基地点是 `{ptr, len}` 胖指针本身）；
- `Rvalue::VecSlice` 增 `base: SliceBase` 字段（`vec: Place` 仍是基地点）；`lib.rs` 导出 `SliceBase`；`print`/`verify`/`dce`/`borrow`/`move_check` 均以 `..` 模式兼容（无需改语义，除 DCE 修正）。

### 2.2 HIR/check（`crates/l-hir/src/check.rs`）
- `HirExprKind::Slice`：剥引用链到 `core`；`core` 为 `Vec(elem) | Array { elem, .. } | Slice(elem)` 均放行（仅 Copy 元素；基须地点；结果 `&[T]`）；错误文案改“只支持 `Vec<T>`/`[T; N]`/`&[T]` 基（含引用链）”；非 Copy 文案统一“切片基的元素不是 Copy（`T`），`v[a..b]` 切片暂只支持 Copy 元素”；
- 237 轮原 `&Vec` 负例、241 轮原标注“数组/`&[T]` 再切片暂未做”的文案同步更新（见 §3）。

### 2.3 MIR/lower（`crates/l-mir/src/lower.rs`）
- `HirExprKind::Slice`：先记录引用层 `refs`（每层 Deref 后的类型）与 `core`：
  - `Vec`/`Array`：推入**全部** `refs.len()` 层 `Projection::Deref`（拿到 Vec 结构体/数组首地址）；`Array(len)` → `SliceBase::Array(len)`；
  - `Slice`：胖指针 `{ptr,len}` 本身是基值 → 推入 `refs.len()-1` 层 Deref（`&[T]` 加 0 层，地址=胖指针地址；`&&[T]` 加 1 层，地址=内层胖指针地址）→ `SliceBase::Slice`；
  - 结果 `Rvalue::VecSlice { vec: base_place, base: base_kind, start, end, elem, ret }`。

### 2.4 DCE 真 bug（`crates/l-mir/src/dce.rs`）
- 复现：`let a: [i64; 4] = [10,20,30,40]; let s = a[1..3]; print("@{s[0]} @{s[1]}")` 修前输出 **`7 0`**（读到未初始化栈）；
- 根因：`VecSlice` 的 DCE 标记写成 `mark_place_write(vec, read)`；`mark_place_write` 对**裸局部**（无投影）只当“写”不标读 → 数组字面量赋值 `a = [...]`（纯 Aggregate）被当死赋值删除；切片 helper 却拿 `a` 的地址去读。237/241 的 Vec 基没暴露是因为 `vec_new()` 不纯（不会被 DCE 删）；
- 修复：`VecSlice` 改 `mark_place_read(vec, read)`（切片是**读**基）；数组字面量保留，输出 `20 30`；回归覆盖在 `array_and_slice_slicing` 的运行用例（`a[1..3]`、`r[2..4]` 等）；同时更新注释。

### 2.5 codegen（`crates/l-codegen-llvm/src/emit.rs`）
- 收集集合按 `SliceBase` 分三类：`slices`（Vec，既有）、`arr_slices`、`slice_slices`；
- 新增 helper：
  - `@__man_arr_slice_<elem>(ptr %a, i64 %n, i64 %s, i64 %e) -> {i8*, i64}`：`s<=e && e<=n` 否则 `@l.panic`；`ptr = a + s*size`、`len = e-s`；N 由调用处作为常量传入；
  - `@__man_slice_slice_<elem>(ptr %sl, i64 %s, i64 %e) -> {i8*, i64}`：`%len = load i64, ptr (sl+8)`；`s<=e<=len` 否则 panic；`%data = load ptr, ptr sl`；`ptr = data + s*size`、`len = e-s`；
- `Rvalue::VecSlice` emit 按 `base` 选 helper（Vec 不变 / Array 传 `n` / Slice）；返回 `{ i8*, i64 }`；
- 文档：10 章 §3.1（数组/切片借用）、13 章 §13.4（241 句扩到 243）、手册 `Vec` 切片规则；21 §229、本证据。

## 3. 回归（checks 344→345；全仓 1312→1313）

- `crates/lanc/tests/checks.rs::array_and_slice_slicing`（新）：
  - 运行：`a=[10,20,30,40]`；
    - `if` 块：`s1=a[1..3]` → `x1=20+30=50`；`r:&[i64;4]=&a; s2=r[2..4]` → `x2=30+40=70`；`xs:&[i64]=(&a) as &[i64]; s3=xs[1..4]=sum=90`；
    - `if` 块：`xs2:&mut [i64]=(&mut a) as &mut [i64]; s4=xs2[0..2]` → `acc=10+20=30`；
    - `if` 块：Vec `v=[1,2,3,4]`；`vs=v[1..4]; ss=vs[1..3]` → `x4=3+4=7`；
    - 输出 **`50 70 90 30 7`**（exit 0）；
  - trap：`a[2..1]`（逆序）、`a[0..5]`（数组越界）、`xs[0..5]`（切片越界）→ 均 exit 9；
  - 借用：`let mut a; s=a[0..1]; a[0]=9`、`s=a[0..1]; a=[...]`、`xs:&mut [i64]; s=xs[0..1]; xs[0]=9` → 均 `E-BORROW-CONFLICT`；
  - 负例：`[String; 2]` 切片、`&[String]` 再切片 → `E-UNSUPPORTED`+“不是 Copy”；`(&a)[0..1]` 非地点 → `E-UNSUPPORTED`+“必须是可寻址地点”；`&str` 基 → `E-TYPE-MISMATCH`+“`Vec<T>`/`[T; N]`/`&[T]` 基”；
- 237 `vec_slice_runs_borrows_and_traps`：原“数组/`&[T]` 基 → E-TYPE-MISMATCH”负例改为 `&str`/标量基（新文案）后仍过；241 `vec_ref_chain_slice_and_index` 仍过；
- 既有 344 checks 全过（含 DCE 相关）；checks 344→**345**、全仓 1312→**1313**（test_cmd 17、dap 31、conformance 13 不变）；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1313** / 93 result 行 / 诊断码 99 / 全门 **728.4s**（含 Linux musl 交叉 check）；conformance 13 / 93.18s；探针 8 / 2.91s；DAP 31 / 15.04s；test_cmd 17 / 8.92s；checks 345 + 1 ignored / 159.29s；**门后孤儿 0**；clippy 0。
- **门小插曲（如实，不计最终门）**：首次门在 `cargo test` 链接 `dap-009f077578adf378.exe` 时 `LNK1104` 失败（17.6s）——**并行会话/其它 DSH 窗口**正在同一 `target/` 跑 `dap` 测试（`dap-*.exe --test-threads=1` 进程占用该 exe）；等待其结束后重跑全门通过；非代码问题。并行提交 `11e6358`（独立复核待修清单）已保留、未覆盖。
- **报告**：首跑（`11e6358`）13 / 97.29s / 探针 2.52s / wall 102.22s；**收口重跑（`b857acf`）13 / 90.36s / 探针 2.47s / wall 95.07s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`b857acf` → release run `50310753432` **success**（`dev-latest` Linux full **173,556,086 B**，digest `sha256:c8b15cf4...` 与 `SHA256SUMS-linux` 一致）；CI run `50310753285` **success**（Windows 1313 项全过 + Ubuntu 绿）。上一轮 `11e6358` 文档 CI `50308592696` success；`b2f8bba` 文档 CI `50304542174` success。

## 5. 仍没做（不假装）

- `&mut [T]` **可变切片/写穿**（`&mut a[..]` 或 `s[0] = x` 经 `&mut [T]` 仍 `E-ASSIGN-IMMUTABLE`；切片结果一律 `&[T]` 只读）；
- `&str` 切片（`s[a..b]`）；结构体/元组基切片；
- 非 Copy 元素切片（`Vec<&T>`/`&[&T]` 可用）；
- 数组/切片基的借用消息渲染：`a[…]`/`xs.ptr.*[…]` 仍不够友好（信息正确）；
- 切片与 `&mut [T]` 写入的 v1 词法边界（切片作用域内不能 `xs[i]=x`；需内层块）；
- 其它待修：`try_reserve`/`drain`/`retain`/`vec_iter`；`String` 值/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`str` 排序比较/切片/`Hash`/`match` on `&str`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
