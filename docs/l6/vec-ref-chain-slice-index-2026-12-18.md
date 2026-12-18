# `&Vec`/`&mut Vec`/`&&Vec` 引用链的切片与下标（2026-12-18，第 241 轮）

> 用户 2026-12-18“继续。并每轮结束后自动下一轮。优先修理待修清单任务”；续期 90→100。
> 第 241 轮（项目 99/100；目标 9/10）补 237 轮明确缺口“`&Vec`/`&mut Vec` 切片”与待修清单
> “`&&Vec<T>` 下标”：**引用链指向 `Vec<T>` 时，切片与下标都按逐层解引用到 `Vec` 处理**；
> 数组/`&[T]` 再切片仍未做（不假装）。

## 1. 语义

- **切片基**：`Vec<T>` / `&Vec<T>` / `&mut Vec<T>` / `&&Vec<T>` …（任意层引用链，终点 `Vec<T>`）均为合法切片基；
  - `let r = &v; let s = r[a..b]`、`let rm = &mut v; let s = rm[a..b]`、`let rr = &r; let s = rr[a..b]`；
  - 结果仍 `&[T]` **只读视图**（`&mut Vec` 切片也是只读；写元素 `s[0] = x` 仍 `E-ASSIGN-IMMUTABLE`）；仅 Copy 元素；`a/b` 须 `usize`；`a <= b <= len` 否则 trap；空切片合法；
  - 基仍须是可寻址地点（`&Vec`/`&&Vec` 的局部/字段；裸 `*p` 等按原地点规则）；非 Copy 元素、非 Vec 终点（数组/`&[T]`）报错不变（`E-TYPE-MISMATCH`“只支持 `Vec<T>` 基（含 `&Vec`/`&mut Vec`/多层引用）”/`E-UNSUPPORTED`）；
- **下标**：`&&Vec<T>`（任意层引用链，终点 `Vec`）下标读/写可用（与 223/224 同规则：仅 Copy 元素、`usize` 下标、越界 trap；写经 `&mut Vec`/`&&mut Vec` 等链可写，`&Vec`/`&&Vec` 链写仍 `E-ASSIGN-IMMUTABLE`）；`&[T]`/`[T;N]`/`Vec<T>`/`&Vec<T>` 既有路径不变；
- **借用（v1 词法）**：
  - `let r = &v; let s = r[a..b]`：切片借用事实落在 `r`（root=r；holder=s）；`r` 的借用（root=v）仍活着 → **切片活着时 `vec_push(v, x)` 报 `E-BORROW-CONFLICT`**；
  - `let rm = &mut v; let s = rm[a..b]; rm[0] = x` → **`E-BORROW-CONFLICT`**（经 `rm` 写与切片借用冲突；`rm[0] = x` 需在切片作用域结束之后）；
  - `let r = &v; let rr = &r; let x = rr[1]; vec_push(v, 2)` → `E-BORROW-CONFLICT`；
  - 块结束（`StorageDead`）释放；`&Vec`/`&&Vec` 引用本身活到作用域结束；
- 不新增 MIR Rvalue / 诊断码：`Rvalue::VecSlice.vec` 现可以是带 `Deref` 投影的 Place（`r.*`/`rr.*.*`），codegen helper 不变；下标复用既有 `Vec` 下标路径（多推几层 `Projection::Deref`）；诊断码 99 不变。

## 2. 实现

- **`crates/l-hir/src/check.rs`**：
  - `HirExprKind::Slice`：`base_ty` 先剥引用链得 `core`；`core` 为 `Vec(elem)` 即放行（Copy 元素/地点检查同 237）；错误文案“只支持 `Vec<T>` 基（含 `&Vec`/`&mut Vec`/多层引用）”，help 改“数组/`&[T]` 再切片暂未做”；
  - `HirExprKind::Index`：`Ref` 臂泛化为“剥到终点”；终点 `Vec(elem)` → Copy 元素放行（非 Copy 仍 `E-UNSUPPORTED`）；终点非 Vec → 原 `E-TYPE-MISMATCH`“只有数组、切片和 `Vec` 能下标访问”（help 补引用链）；`&[T]`/`&[T;N]`/数组/Vec 既有臂不变；
- **`crates/l-mir/src/lower.rs`**：
  - `HirExprKind::Slice`：`lower_place(base)` 后按 `base_ty` 的引用层逐层 `Projection::Deref { ty: inner }`，再取 `Vec(elem)`；
  - `HirExprKind::Index`（读路径 `lower_expr` 与可赋值地点 `try_place` 两处同构）：`(seq, vec_deref)` → `(seq, vec_derefs: Vec<TyId>)`；`Ref` 链剥到 `Vec` 时记录每层 Deref 类型；`len` 地点与元素地点按顺序推入全部 `Deref`；`&[T]` 保持切片路径（0 层 Deref）；
- **`crates/lanc/tests/checks.rs`**：新增 `vec_ref_chain_slice_and_index`；237 的 `vec_slice_runs_borrows_and_traps` 把原 `&Vec` 负例换成 `&[T]` 再切片负例（`&Vec` 切片现为合法）；
- **文档**：10 章 §3.1（引用链切片借用）、13 章 §13.4（224/237 两句更新）、手册 `Vec` 切片规则；21 §227、本证据。

## 3. 回归（checks 343→344；全仓 1311→1312）

- `crates/lanc/tests/checks.rs::vec_ref_chain_slice_and_index`（新）：
  - 运行：`v=[10,20,30,40,50]`；
    - `if true { let r=&v; let s=r[1..4]; acc = s[0]+s[2]+sum(r[2..5])+r[1]+((r[0..0]).len as i64) }` → 20+40+120+20+0 = **200**；
    - `if true { let rm=&mut v; let s2=rm[1..3]; acc2 = s2[0]+s2[1]+rm[2] }` → 20+30+30 = **80**；
    - `if true { let rm=&mut v; rm[4]=55i64 }`（单独作用域，切片结束后写）→ `v[4]=55`；
    - `if true { let r=&v; let rr=&r; let s3=rr[1..3]; acc2 = acc2+s3[0]+s3[1]+rr[1] }` → +20+30+20 = **150**；
    - 块结束 `vec_push(v, 60)` 合法 → `len=6`；输出 `200 150 6`（exit 0）；
  - 借用：`r=&v; s=r[0..1]; vec_push(v,2)`、`rm=&mut v; s=rm[0..1]; rm[0]=9`、`r=&v; rr=&r; x=rr[1]; vec_push(v,2)` → 均 `E-BORROW-CONFLICT`；
  - 负例：`Vec<String>` 的 `&Vec` 切片与 `&&Vec` 下标 → `E-UNSUPPORTED`+“不是 Copy”；
- 237 回归更新后仍过（`&[T]` 再切片 → `E-TYPE-MISMATCH`“只支持 `Vec<T>` 基”）；既有 343 checks 全过；checks 343→**344**、全仓 1311→**1312**（test_cmd 17、dap 31、conformance 13 不变）；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1312** / 93 result 行 / 诊断码 99 / 全门 **707.6s**（含 Linux musl 交叉 check）；conformance 13 / 97.54s；探针 8 / 2.89s；DAP 31 / 10.34s；test_cmd 17 / 5.71s；checks 344 + 1 ignored / 188.46s；**门后孤儿 0**；clippy 0；无门失败。
- **报告**：首跑（`9bb0ec2`）13 / 73.66s / 探针 3.18s / wall 80.41s；**收口重跑（`6006a7c`）13 / 149.82s / 探针 6.35s / wall 158.89s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`6006a7c` → release run `50302320690` **success**（`dev-latest` Linux full **173,552,901 B**，digest `sha256:0a602823...` 与 `SHA256SUMS-linux` 一致）；CI run `50302320600` **success**（Windows 1312 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- 数组 `[T; N]` 切片（`a[a..b]` 需数组版 helper：ptr=数组地址、len=N）；`&[T]`/`&mut [T]` 再切片（胖指针版 helper）；`&mut [T]` 可变切片/写穿；非 Copy 元素切片（`Vec<&T>` 可用）；
- `&&Vec` 切片/下标借用消息中，经 `&mut Vec` 写冲突的 `render_place` 显示 `rm.*.ptr.*[…]`（信息正确但不够友好；未改渲染）；
- 切片借用与 `&mut Vec` 写入的 v1 词法边界（切片作用域内不能 `rm[i]=x`；需内层块）；
- 其它待修：`try_reserve`/`drain`/`retain`/`iter`；`String` 值/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；`str` 排序比较/切片、`Hash`/`match` on `&str`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
