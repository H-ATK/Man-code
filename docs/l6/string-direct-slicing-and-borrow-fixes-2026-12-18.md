# `String` 直接切片 + 两处借用洞修复（2026-12-18，第 250 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 250 轮 = 108/130；目标 8/30。
> 按待修清单 / 100 轮审计 §6“`String` 直接切片（先 `&str`）”补；实现时发现并修复两处与 `String` 语义相关的借用漏洞

## 1. `String` 直接切片 `s[a..b]` → `&str`

- 基：`String` 值、`&String`、`&mut String` 及引用链（`&&String` 等）；结果 `&str`；例：`let s = string_from("hello"); let t = s[1..4]` → `"ell"`（`t.len`=3、`t == "ell"`）；`let r: &String = &s; let t2 = r[1..4]`；`let rm: &mut String = &mut m; let t3 = rm[1..4]`；
- 字节偏移 + 与 `&str` 切片完全相同的运行期检查：`a<=b<=len` 且 a/b 为 **UTF-8 字符边界**（`string_from("héllo")[1..5]` → `"éll"` len 4；`[2..3]` 切在 `é` 续字节 → panic exit 9）；
- 基须可寻址地点：临时 `string_from("hi")[0..1]` → `E-UNSUPPORTED`“基必须是可寻址地点”；下标须 `usize`；非切片基（`bool`/整数等）→ `E-TYPE-MISMATCH`（文案加 `String`）；
- 借用：切片**读取借用 String 地点**——切片活着时 `s = ...` / `string_push_str(s, "!")` 报 `E-BORROW-CONFLICT`；`&String`/`&mut String` 基时借用落在引用局部上（与 241/244 同规则）；
- 实现（小）：`check.rs` Slice 臂新增 `TyData::String` 分支（地点检查 → `&str`；不要求元素 Copy）；`lower.rs` 基分类 `String => (SliceBase::Str, refs.len())`、元素 `u8`。**布局复用**：`String` 为 `{ptr@0, len@8, cap@16}`，前两字段与 `&str` 胖指针一致，`@__man_str_slice_<u8>` 只读 `ptr`/`len`（不碰 cap），且对 `&String`/`&mut String` 逐层 `Deref` 到 String 值首地址即可——**无需新 helper/新 MIR 指令**；DCE/借用沿用 `VecSlice` 读基规则；
- 文档：06 章 `str` 行、10 章借用补充、13 章现状、手册 `&str`/`String` 段。

## 2. 借用洞修复（实现时发现；safe 代码可悬垂 `&str` 的真问题）

**(a) `string_push_str(s, ..)` 的 `string: Place` 完全没进借用检查**：
- MIR `Rvalue::StringPushStr { string: Place, s: Operand }`；`l-borrow/check.rs` 的“place 语义”列表只有 Vec 内建/切片，`StringPushStr` 只把 `s` 当读操作数——`let t = s[1..4]; string_push_str(s, "!")`、`let r: &s; string_push_str(s, "x")` 均**漏报**；切片视图指向的缓冲区可能被 realloc/释放 → 悬垂 `&str`；
- 修：按 Vec 内建同规则 `check_write_place(string)` + `check_read_operand(s)`；现报 `E-BORROW-CONFLICT`（`s` 正被 `&s` 借用）；无借用时行为不变（`push_ok` 仍通过）。

**(b) `(&s) as &str` / `(&mut s) as &mut str` 的借用事实随 `tmp` 语句结束被释放**：
- 该强转在 MIR 是 `tmp = ref s; tmp2 = string_as_str(copy tmp); t = cast(copy tmp2)`；`&s` 的借用事实持有者是编译器临时引用（名字 `tmp`），按语句结束即释放（为 `f(&mut a); a[0]` 不误报）——于是 `let t: &str = (&s) as &str; string_push_str(s, "!")` / `s = string_from("x")` / `(&mut s) as &mut str` 后改 `s` 均**漏报**；`t` 读到 realloc/释放后缓冲区（UB）；
- 修（`check_fn` 事实收集阶段）：从每个 `&` 创建点的 holder 出发，沿 **`StrFromString`** 与 **「转成引用」的 `Cast`**（目标类型是 `Ref`；`&node as *const Node` 这类转裸指针不传播）建立传递边，把该借用事实复制给下游持有者（含具名目标）；`tmp` 链因此由真正持有视图的具名局部保护；`Use(copy r)`（普通引用复制 `let q = r`）**不走**此路，保持既有语义；可变借用只挂一个持有者（优先最靠后的具名目标；`&mut s as &mut str` 的源是 tmp 时选 `t`，源具名 `let r = &mut s; r as &mut str` 保留 `r`）避免同一处两个 Mut 事实自冲突；
- 语义收紧（安全修复）：`&mut s as &mut str` 与原 `&mut s` 一样按 v1 词法借用保护 `s`——`let r: &mut str = (&mut s) as &mut str; ... slen(&mut s)` 现在报冲突（旧行为是漏报）；232 轮测试 `mut_str_target_unsizing` 改为 `{ }` 结束 `&mut str` 视图后再 `&mut s`；这属于**关闭悬垂 UB 的借用收紧**，不是新特性降级；
- 回归：`(&s) as &str` 后 `string_push_str`/赋值、`(&mut s) as &mut str` 后 `string_push_str` 均报 `E-BORROW-CONFLICT`；`let r=&s; string_push_str(s, ..)`（`&s` 具名）也报；`slen(&s); s = ...`（强转 tmp 只在实参内、语句结束释放）不误报；`let q = r; *q = 9`（`Use` 复制）行为不变；`node.next = &node as *const Node` 不误报。

## 3. 回归（checks 350→351；全仓 1320→1321）

- 新增 `checks.rs::string_slicing_runs_and_borrows`：
  - 运行：`s=string_from("hello")`、`t=s[1..4]`；`t=="ell"`；`r:&String=&s` 的 `r[1..4]`；`rm:&mut String=&mut m` 的 `rm[1..4]`；`u=string_from("héllo")`、`v=u[1..5]`（len 4、`== "éll"`）→ 输出 **`t=ell tlen=3 n=11 acc=11 vlen=4`**（exit 0）；
  - UTF-8 续字节 `u[2..3]` → exit 9；
  - 借用冲突 5 例（切片后 `string_push_str`/赋值；`(&s) as &str` 后 `string_push_str`/赋值；`(&mut s) as &mut str` 后 `string_push_str`）→ `E-BORROW-CONFLICT` + `` `s` ``；
  - 负例：临时 String 基 → `E-UNSUPPORTED`“必须是可寻址地点”；`let i=1i64; s[i..2]` → “下标必须是 `usize`”；`let x=5i64; x[0..1]` → `E-TYPE-MISMATCH`“`Vec<T>`/`[T; N]`/`&[T]`/`String` 基或 `&str`”；
- 更新旧测试（因能力变化/借用收紧）：`str_slicing_runs_utf8_and_rules`（244）的 `String` 基负例改为 `bool` 基；`vec_slice_runs_borrows_and_traps`（241/243）的 `String` 基负例改 `bool` 基；`array_and_slice_slicing`（243）的 `String` 基负例改 `bool` 基；`mut_str_target_unsizing`（232）用 `{ }` 结束 `&mut str` 视图；
- checks 350→**351**、全仓 1320→**1321**；test_cmd 18、dap 32、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1321** / 93 行 / 诊断码 99 / 全门 **430.3s**（含 Linux musl 交叉 check）；conformance 13 / 57.46s；探针 8 / 2.60s；DAP 32 / 9.34s；test_cmd 18 / 4.78s；checks 351+1 ignored / 160.59s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`d53f8b8`）13 / 57.75s / 探针 2.59s / wall 62.77s；**收口重跑（`0ca6546`）13 / 57.99s / 探针 2.61s / wall 62.84s**（以 `conformance-report.json` 为准：commit=`0ca6546`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`0ca6546` → release run `50342648907` **success**（`dev-latest` Linux full **173,569,066 B**，digest `sha256:3855081d...` 与 `SHA256SUMS-linux` 一致）；CI run `50342648891` **success**（Windows 1321 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `&mut [T]` 可变切片/写穿（`&mut a[1..3]`、`s[i] = x`）；`&mut str` 写穿；`String` 切片写穿；`String` 的 `reserve`/`try_reserve`/`clear`/`push_char`；`String` 排序（先转 `&str`）、`&[T]`/结构体排序；
- `str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`char` `Hash`/`match`/移位右侧；
- 借用：`Use(copy r)` 普通引用复制仍不传播借用事实；`Vec` 元素引用/切片写穿未做；v1 词法借用（无 NLL）；GAP-02 的“经字段/解引用/下标的读”边界仍按既有文档；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑）；DAP 剩余（`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`drain`/`retain`/`vec_iter`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
