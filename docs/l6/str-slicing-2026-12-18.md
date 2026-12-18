# `&str`/`&mut str`/`&&str` 切片 `s[a..b]`（2026-12-18，第 244 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 244 轮 = 102/130；目标 2/30。
> 按待修清单 / 100 轮审计 §6“str 排序比较/切片”补：**`&str` 切片**（`&mut str`/`&&str` 亦可）。
> 243 轮已补齐 `Vec`/数组/`&[T]` 切片；本轮把字符串切片补上，并**运行期检查 UTF-8 字符边界**，保证切出的 `&str` 始终合法。

## 1. 语义

- `s[a..b]`（`s: &str`/`&mut str`/`&&str`，或 `&str` 字段等地点）→ **`&str`**（只读子串）；`a/b` 须 `usize`；
- **按字节偏移**：`"hello"[1..4]` 的等价写法 `let s = "hello"; let t = s[1..4]` → `"ell"`（len 3）；
- **运行期检查**：
  1. `a <= b && b <= len`（`len` 为字节长度），否则 panic；
  2. **a、b 必须是 UTF-8 字符边界**（不能落在续字节 `0b10xxxxxx` 上；`a==len`/`b==len` 视为边界），否则 panic。例：`let s = "héllo"`（`é` 占 2 字节）→ `s[1..3]` = `"é"` 合法；`s[0..2]` 切在 `é` 中间 → panic；
- 空切片合法（`s[5..5]` → `""`）；结果可用 `.len`、与 `&str` 字面量 `==`/`!=` 比较内容（239）、传 `&str` 形参、再切片（`t[0..1]`）；
- 基须**可寻址地点**：`let s = "hello"; s[1..4]`、`fn f(s: &str)`、`let rr = &s; rr[2..5]`、`&mut str` 局部/参数均可；**字面量直接切** `"hello"[1..3]` → `E-UNSUPPORTED`“基必须是可寻址地点”（先绑定局部）；
- `String` 值直接切（`let x = string_from("hi"); x[0..1]`）→ `E-TYPE-MISMATCH`“只支持 `Vec<T>`/`[T; N]`/`&[T]` 基或 `&str`（含引用链）”；先 `(&x) as &str` 再切；
- **借用（v1 词法）**：切片是**读**基，借用落在基的 `&str` 局部上；`let mut r: &mut str = ...; let t = r[1..3]; r = ...` → `E-BORROW-CONFLICT`（`r` 正被 `&r` 借用）；`let s = "hi"; let t = s[0..1]` 借用 `s`（`s` 不可变，正常）；
- 不变量：切出的 `&str` 保证是合法 UTF-8（不会切出半字符）。

## 2. 实现

- **`crates/l-mir/src/mir.rs`**：`SliceBase` 增 `Str`（`&str`/`&mut str` 胖指针；额外查 UTF-8 边界）；
- **`crates/l-hir/src/check.rs`**：`Slice` 剥引用链到 `core`；新增 `TyData::Str` 分支：基须地点（否则 `E-UNSUPPORTED`“`s[a..b]` 的基必须是可寻址地点”），结果 `&str`（`self.types.reference(false, str_inner)`，先取 `str_inner = self.types.str_ty()` 避免嵌套借用）；错误文案更新为“只支持 `Vec<T>`/`[T; N]`/`&[T]` 基或 `&str`（含引用链）”；help 更新；
- **`crates/l-mir/src/lower.rs`**：`FnBuilder` 增 `u8_ty`（`lower_with_opts` 里 `types.u8()` 一次算好并注入）；`Slice` 的 `core == Str` → `(SliceBase::Str, refs.len().saturating_sub(1))`，`elem = self.u8_ty`（helper 步长 1）；`&str` 0 层 Deref（地点即胖指针地址）、`&&str` 1 层；
- **`crates/l-codegen-llvm/src/emit.rs`**：收集 `str_slices: BTreeSet<u32>`（按 u8 元素 id）；`Rvalue::VecSlice` 的 `SliceBase::Str` 调 `@__man_str_slice_<u8id>`；新增 helper：
  - `@__man_str_slice_<id>(ptr %sl, i64 %s, i64 %e) -> {i8*, i64}`：先 `s<=e && e<=len`（否则 panic）；再按分支检查 `s`（若 `s != len`，读 `data[s]`，`(b & 0xC0) == 0x80` → panic）与 `e`（同理）；随后返回 `ptr = data+s`、`len = e-s`；**避免 `s==len`/`e==len` 时读到数据末尾之外**（用条件分支，不用 select 的无条件 load）；
- `verify`/`dce`/`print`/`borrow`/`move_check` 走既有 `..` 模式（切片读基；借用 root=基地点局部）；
- 文档：10 章 §3.1（`&str` 切片借用/边界）、13 章 §13.4（str 切片行为与错误）、手册 `&str` 节 + Vec 切片规则；21 §230、本证据。

## 3. 回归（checks 345→346；全仓 1313→1314）

- `crates/lanc/tests/checks.rs::str_slicing_runs_utf8_and_rules`（新）：
  - 运行：`let s = "hello"`；`a=s[1..4]`（len 3、`a=="ell"` → n=1）；`h=s[0..1]`（len 1）；`e=s[5..5]`（len 0）；`&mut m` → `r: &mut str = (&mut m) as &mut str; t=r[1..3]`（len 2）；`rr=&s; t=rr[2..5]`（`t=="llo"` → +10）；`f(s)`：`t=s[1..4]`（`=="ell"`→1，len 3）→ 4；输出 **`3 1 0 1 12 4`**（exit 0）；
  - UTF-8：`"héllo"`：`ok=s[1..3]`（`=="é"`→1，len 2）、`two=s[0..3]`（len 3）→ **`2 3 1`**；`s[0..2]`（切在 `é` 中间）→ **exit 9**；
  - trap：`s[0..6]`（越界）、`s[3..2]`（逆序）→ exit 9；
  - 借用：`&mut str` 切片活着时重赋值 `r` → `E-BORROW-CONFLICT`+“`r`”；
  - 负例：`String` 基 → `E-TYPE-MISMATCH`+“`Vec<T>`/`[T; N]`/`&[T]` 基或 `&str`”；字面量基 `"hello"[1..3]` → `E-UNSUPPORTED`+“必须是可寻址地点”；
- 237：`vec_slice_str` 负例改 `vec_slice_string`（`String` 基）后仍过；243：`str_base` 负例改 `string_base` 后仍过；`array_and_slice_slicing` 仍过；既有 345 checks 全过；checks→**346**、全仓→**1314**；test_cmd 17、dap 31、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1314** / 93 行 / 诊断码 99 / 全门 **667.9s**（含 Linux musl 交叉 check）；conformance 13 / 90.65s；探针 8 / 2.51s；DAP 31 / 11.08s；test_cmd 17 / 4.47s；checks 346+1 ignored / 168.36s；**门后孤儿 0**；clippy 0；一次通过（**无首次门失败**）。
- **报告**：首跑（`8d06f07`）13 / 90.5s / 探针 2.51s / wall 95.06s；**收口重跑（`fad0cdc`）13 / 91.72s / 探针 2.76s / wall 97.12s**（以 `conformance-report.json` 为准：commit=`fad0cdc`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`fad0cdc` → release run `50315614560` **success**（`dev-latest` Linux full **173,557,647 B**，digest `sha256:588d7f1f...` 与 `SHA256SUMS-linux` 一致）；CI run `50315614630` **success**（Windows 1314 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `String` 直接切片（先 `&str`）；`&[T]`/`&mut [T]` 可变切片/写穿（切片结果一律 `&str`/`&[T]` 只读）；
- `str` 排序比较（`<`/`>`）、`Hash`/`match` on `&str`；`&str` 的 `@{}` 插值（当前 `@{}` 不接受 `&str` 变量，仍只接受字面量/`str`；属既有边界）；
- 字符串按字符/`chars` 迭代、`find`/`split`/`trim` 等；非 UTF-8 字节切片（`&[u8]` 可切，用 `&[T]` 切片）；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`）；DAP 剩余；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
