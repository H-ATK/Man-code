# `&mut [T]` 可变切片视图（2026-12-18，第 251 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 251 轮 = 109/130；目标 9/30。
> 按待修清单 / 100 轮审计 §6“`&mut [T]` 可变切片/写穿”补：`&mut base[a..b]` → `&mut [T]`，可写穿；`&base[a..b]` 与 `base[a..b]` 同义。

## 1. 语义

- **创建**：`let s: &mut [i64] = &mut a[1..3]`（`a: [T; N]`）、`&mut v[1..4]`（`v: Vec<T>`）、`&mut r[1..3]`（`r: &mut [T]`）——结果 `&mut [T]`；`&mut vec[i]` 之类仍不支持（取元素引用未做）；`&str`/`String`/`&[T]` 基只读或不可变 → 报错（见下）；
- **使用**：`s[i]` 读/写（`s[0] = 99`）、`s.len`、`for x in s`、`t[0] = s[0]` 等；数组/`Vec`/`&mut [T]` 写穿均生效（`a=10 99 77 40`、`v=1 20 3 40`、切片套切片 `b=7 9 8 4`）；
- **运行期检查**：与只读切片相同的 `a <= b <= len` 边界（`&mut a[2..9]`、`&mut a[3..2]` → panic exit 9）；`&str`/`String` 的 UTF-8 字符边界检查不涉及（不可变切片）；
- **独占借用**：`&mut a[1..3]` 是 **Mut 事实**（`BorrowKind::Mut`）：
  - 活着时改基 `a[0] = 9` → `E-BORROW-CONFLICT`（无法写入 `a[…]`：被 `&mut a` 借用）；
  - 活着时读基 `let x = a[0]` → `E-BORROW-CONFLICT`（无法读取 `a[…]`）；
  - `&mut v[0..0]` 活着时 `vec_push(v, 1)` → `E-BORROW-CONFLICT`（无法写入 `v`）；
  - 两个 `&mut a[..]` 同时存在 → 冲突（`&mut a` 与 `&mut a`）；
  - 已有共享切片 `t = &a[1..3]` 时再取 `&mut a[0..1]` → 冲突（`&a` 与 `&mut a`）；
  - 切片套切片：`let s = &mut r[1..3]; r[0] = 5` → 冲突（`r` 被 `&mut r` 借用）；
- **`&base[a..b]` 同义**：`let t = &a[1..3]` 与 `let t = a[1..3]` 都是 `&[T]`（不再套成 `&&[T]`）；`&s[1..3]`（`s: &str`）是 `&str`；`&a[1..3]` 的借用仍是共享（`a` 改/`&mut` 冲突）；
- **错误**：
  - 非可变基（`let a` 而非 `let mut a`、`r: &[i64]`）：`E-ASSIGN-IMMUTABLE`“`&mut a[a..b]` 的基必须是可变地点（`let mut` 或 `&mut`）”；
  - `&mut s[1..3]` 其中 `s: String`/`&str`：`E-TYPE-MISMATCH`“只有数组、`Vec` 或切片能取 `&mut` 切片（`&str`/`String` 切片是只读的）”；
  - `let s: &[i64] = &mut a[1..3]`：`E-TYPE-MISMATCH`“需要 `&[i64]`，却得到 `&mut [i64]`”（无隐式 `&mut → &` 降级）；
  - 非 Copy 元素切片（`[String; 2]`/`Vec<String>`）仍 `E-UNSUPPORTED`（同 243/237 规则）；
  - 临时基（`string_from(..)[0..1]` 类）仍 `E-UNSUPPORTED`“基必须是可寻址地点”。

## 2. 实现

- **HIR/check（`crates/l-hir/src/check.rs`）**：`Unary Ref|RefMut` 分支识别 `inner = Slice`：
  - 先 `infer(inner)` 得 `&[T]`/`&str`；`Ref`（非 mut）对 Slice 直接返回内层 `t`（`&a[..]` ≡ `a[..]`，不套 `&&`）；
  - `RefMut` 且内层是 `Ref{Slice}`：infer 后再取 `place_mutability(base)`（`r: &mut [T]` 的节点类型此时才写入；此前在 infer 前取会把 `r` 误判为不可变）→ 非 `Yes` 报 `E-ASSIGN-IMMUTABLE`；`Yes` → `&mut [T]`；
  - `RefMut` 且内层是 `Ref{Str}`（`&str`/`String` 基）→ `E-TYPE-MISMATCH`（只读）；
- **MIR（`crates/l-mir/src/mir.rs`）**：`Rvalue::VecSlice` 新增 `mutable: bool`（`&mut base[a..b]` 为 `true`；其余 `false`）；
- **lower（`crates/l-mir/src/lower.rs`）**：抽出 `lower_slice_rvalue(base, start, end, ty, mutable)`（原 Slice 臂逻辑 + `mutable`），Slice 臂与 `Unary Ref|RefMut(Slice)` 共用——`&mut a[1..3]` 直接产出 `VecSlice{mutable:true}`，不再走 `ref tmp`（否则是 `&mut &[T]`，不能写穿）；`&a[1..3]` 同样产出 `VecSlice{mutable:false}`；
- **借用（`crates/l-borrow/src/check.rs`）**：`VecSlice{mutable:true}` → `check_write_place(vec)`（独占）且 `collect_refs` 登记 `BorrowKind::Mut` 事实（holder = 目标局部，holder/root `StorageDead` 释放）；`mutable:false` 保持 `check_place_read(Shared)` + Shared 事实；`move_check`/`dce`/`verify`/`print` 的 `..` 模式无需改（`dce` 仍把切片当读基；`mutable` 切片的独占由借用检查保证）；
- **codegen**：无需改——`VecSlice` 四类 base（Vec/Array/Slice/Str）用既有 helper 返回 `{ptr,len}`；写穿经 `s[i] = x` 的既有 `&mut [T]` 下标写路径（202 轮起支持）。

## 3. 回归（checks 351→352；全仓 1321→1322）

- `checks.rs::mut_slice_views_run_and_borrow`（新）：
  - 运行：`a=[10,20,30,40]`；`{ let s: &mut [i64] = &mut a[1..3]; s[0]=99; s[1]=77 }`；`t: &[i64] = &a[0..2]`（`t.len==2 && t[0]==10 && t[1]==99` → `tn=1`）；`v` 1..4，`{ let s: &mut [i64] = &mut v[1..4]; s[0]=20; s[2]=40 }`；`b` 1..4，`r: &mut [i64] = &mut b as &mut [i64]`，`{ let s = &mut r[1..3]; s[0]=9; s[1]=8 }`，`r[0]=7` → 输出 **`a=10 99 77 40 t=10 99 tn=1 v=1 20 3 40 b=7 9 8 4`**（exit 0）；
  - trap：`&mut a[2..9]`、`&mut a[3..2]` → exit 9；
  - 借用冲突 6 例：写基/读基/`vec_push(v)`/两个 `&mut a`/共享后取 `&mut`/切片套切片写 `r` → 均 `E-BORROW-CONFLICT`；
  - 负例 4 例：非可变数组基、`&[i64]` 基 → `E-ASSIGN-IMMUTABLE`；`&mut s[1..3]`（String）→ `E-TYPE-MISMATCH`“只读的”；`let s: &[i64] = &mut a[1..3]` → `E-TYPE-MISMATCH`“却得到 `&mut [i64]`”；
- 既有 351 checks 全过（`&a[1..3]` 语义在测试里出现的地方见门）；checks 351→**352**、全仓 1321→**1322**；test_cmd 18、dap 32、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1322** / 93 行 / 诊断码 99 / 全门 **402.5s**（含 Linux musl 交叉 check）；conformance 13 / 56.90s；探针 8 / 2.59s；DAP 32 / 5.49s；test_cmd 18 / 4.64s；checks 352+1 ignored / 159.46s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`72f8133`）13 / 77.96s / 探针 4.55s / wall 84.95s（首跑偏慢）；**收口重跑（`dac493a`）13 / 59.32s / 探针 2.57s / wall 64.86s**（以 `conformance-report.json` 为准：commit=`dac493a`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`dac493a` → release run `50347523989` **success**（`dev-latest` Linux full **173,566,699 B**，digest `sha256:83f2e917...` 与 `SHA256SUMS-linux` 一致）；CI run `50347524025` **success**（Windows 1322 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `&mut vec[i]`/`&mut a[i]` 单元素可变引用、`&mut String` 写穿、`&mut str` 写穿、`String` 切片写穿；
- 可变切片再切片的更深组合（`&&mut [T]`/`&mut &mut [T]` 等）未专门测试；`&mut [T]` 不能隐式当 `&[T]`（需显式 `as`？当前 `as` 未支持 `&mut [T] as &[T]`，报 `E-CAST-INVALID` 仍待）；
- `&mut Vec<T>` 首参的 Vec 内建仍不收（`vec_push(&mut v,..)` 报类型错，用 `vec_push(v,..)`）；
- 切片元素非 Copy 仍拒绝；`drain`/`retain`/`vec_iter`/`try_with_capacity`；`String` reserve/try_reserve/clear/push_char；
- `str` `Hash`/`match`/字符迭代/`find`/`split`/`trim`/`sort`/`min`/`max`；`String` 排序、`&[T]`/结构体排序；`char` `Hash`/`match`/移位右侧；
- `Use(copy r)` 引用复制不传播借用事实；v1 词法借用（无 NLL）；`(*(&mut a[1..3]))[0]` 之类组合未测；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑）；DAP 剩余（`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
