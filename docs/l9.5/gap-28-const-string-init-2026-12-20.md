# GAP-28（GL-11a）字符串常量/静态初值——`const S: &str = "…"`、`static S: &str = "…"`、含 `&str` 的常量/静态聚合（`[&str; N]`、结构体字段、`[S; N]` 重复、const 链/转义/空串）：运行期读 `const` → `Rvalue::StrLit`（字节进 `Mir.strings`）；`static` → 全局 `{ ptr @.str.N, i64 len }`；枚举载荷 `&str` 初值显式拒绝；插值串/未定长 `str` 仍边界；`const_strings.rs` 新 2；测试 1688→1690；bins 127→128；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R22；起点 HEAD `1769d6c`（B2-R21 收口）。
> 性质：**GAP-28/GL-11a（编译期/静态）**——续 R1/R2（标量/聚合/`static` 聚合初始化）、R6/R7（枚举/`const` 断言）、R8（布局）、R19–R22（`const fn`）之后：补齐「**字符串/非零指针静态初值**」中的字符串一侧。**非 P0 轮 → 预检 + 定向回归 + 目标门 + H3**（D91：非 P0 轮快速门，每 2 轮/里程碑必全量；R21 刚做全量门，R22 走快速门，R23 视情况全量）。
> 诊断码仍 **102**（零新码；违规字符串初值复用既有 `E-TYPE-MISMATCH` / `E-UNSUPPORTED`）；内建名仍 **32 行**；**测试 1688 → 1690（+2：`const_strings.rs` 新 2）**；**bins 127 → 128**；文法仍 69/95/17。

## 1. 背景（GAP-28 余项）

- 22 章 GAP-28 仍缺：位域、const 泛型、`const fn` 长度位置、**字符串/非零指针静态初值**、比较·逻辑常量求值（后者实测已可用：`const B: bool = 1i64 < 2i64` / `&&` 常量读 0）。
- 现状实测：
  - `const S: &str = "hi"` → `E-UNSUPPORTED`「`const S` 的初值必须是常量（字符串初值暂不支持）」；
  - `static S: &str = "hi"` → 同上（`static S`）；
  - `const T: [&str; 2] = ["aa","bbb"]`、`const M0: M = M("hi", 7)`（`M{s: &str, k: i64}`）同；
  - 运行时 `&str` 已完备：字面量 `Rvalue::StrLit`（`Mir.strings` 字节表）、`str_eq`、`&str` 字段/数组/局部/结构体均可（`let t: [&str; 2] = ["aa","bbb"]`、`struct M { s: &str, k: i64 }` 正常）。
  - `static` 语义：名字=地址（`*const T`）：标量/数组/结构体读用 `unsafe { x = *N }` / `unsafe { t = *T }`；已支持聚合初始化（非字符串）。
- R22：只补「**字符串作 `const`/`static` 初值**」及含 `&str` 的聚合/静态表（面向版本串、消息表、设备/驱动字符串表）；不碰位域/const 泛型/`const fn` 长度位置。

## 2. 设计（B2-R22）

- **`GlobalInit::Str(String)`**（`l-mir/src/mir.rs`）：字符串常量值 = UTF-8 字节；`const_init_is_zero` 落 `_ => false`（非零）；`Aggregate` 可嵌套字符串（`[&str; N]`/结构体/重复）。
- **常量求值**（`lower.rs::eval_const_expr`）：`HirExprKind::StrLit{value}` → 仅当期望类型是 `&str`（`Ref{inner: Str}`）或 `str`（未定长，随后 checker 已报 mismatch）→ `GlobalInit::Str(value)`；其他期望类型显式 `Err("字符串初值只能用于 `&str`/`str` 常量或静态")`；`HirExprKind::Str(_)`（插值/格式化串）仍 `Err("字符串初值暂不支持（插值/格式化串不是常量）")`。
- **枚举载荷**：`eval_const_enum_variant` 若载荷含字符串（`const_init_has_str` 递归）→ `Err("枚举载荷里的字符串初值暂不支持（可放进结构体/数组/`static`）")`——枚举全局初值按 `[payload x i8]` 字节数组落盘（`init_const_bytes`），无法编码 `{ptr,len}` 指针；显式拒绝、不给静默错值。
- **全局登记**：`static` 初值求值后 `intern_global_strings(&mut init, &mut out.mir.strings)`——字符串字节按首次出现登记进 `Mir.strings`（与运行期字面量/`const` 读取共用同一 `@.str.N` 字节表；去重）。
- **`const` 读取**：`const_value_rvalue` 新增 `TyData::Ref{inner: Str}` → 取出 `GlobalInit::Str` → 字节登记进 `self.strings` → `Rvalue::StrLit{index, ty}`（运行期即 `&str` 胖指针）；`const_field_operand` 新增同类：聚合里的 `&str` 字段/元素 → 先降成临时局部（`StrLit` Assign）再 `Operand::Copy` → `const T[0]`、`M0.s` 可读。
- **`static` 读取**：保持「名字=地址」：`*S` → 加载 `&str` 值；`*T`/`*M0` → 数组/结构体值；`static` 名直接用仍是 `*const &str`（须 `*S`）。
- **codegen**（`l-codegen-llvm/src/emit.rs`）：`global_init_text` 新增 `strings: &[String]` 参数；`GlobalInit::Str(s)` → `{ ptr @.str.<idx>, i64 <len> }`（`idx = strings.position(s)`；lower 保证已登记）；数组/结构体递归传递 `strings`；`init_const_bytes` 增 `Str(_) => {}`（lower 已拒绝枚举载荷字符串，不可达）。`@.str.N` 字节表仍在全局之后发射（LLVM 允许前向引用）——实测 `@MSG = internal constant { i8*, i64 } { ptr @.str.1, i64 5 }`、`@STABLE = internal constant [2 x { i8*, i64 }] [{ i8*, i64 } { ptr @.str.3, i64 2 }, …]`、`@SM0 = internal constant %struct.0 { { i8*, i64 } { ptr @.str.1, i64 5 }, i64 5 }`。
- **未改**：`Mir.strings` 结构/`Rvalue::StrLit` codegen/`static` 地址语义/`str_eq` 等运行时；无新诊断码；无新内建名。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 结果 |
|---|---|
| `const S: &str = "hi"`；`str_eq(S,"hi")` / `let x: &str = S` | run 0 |
| `const T: &str = S`（const 链） | run 0 |
| `const ESC: &str = "a\nb"`；`const EMPTY: &str = ""` | run 0（转义/空串字节正确：`str_eq`） |
| `const TABLE: [&str; 2] = ["aa","bbb"]`；`TABLE[0]`/`TABLE[1]` | run 0 |
| `const REP: [&str; 2] = [S; 2]`（重复） | run 0 |
| `struct M { s: &str, k: i64 }`；`const M0: M = M("hi",7)`；`M0.s`/`M0.k` | run 0 |
| `static MSG: &str = "hello"`；`unsafe { x = *MSG }`；`str_eq(x,"hello")` | run 0 |
| `static STABLE: [&str; 2]`；`unsafe { t = *STABLE }`；`t[0]`/`t[1]` | run 0 |
| `static SM0: M = M("world",5)`；`unsafe { m = *SM0 }`；`m.s`/`m.k` | run 0 |
| 负例：`const X: i64 = "hi"` / `const S: &str = 5i64` / `static S: &str = 5i64` | `E-TYPE-MISMATCH` |
| 负例：`const S: str = "hi"`（未定长） | `E-TYPE-MISMATCH` |
| 负例：`enum E { A(&str), B(i64) } const E0: E = E::A("hi")` | `E-UNSUPPORTED`（含「枚举载荷里的字符串初值暂不支持」） |
| 负例：`static S: &str` 后 `let x: &str = S`（未解引用） | `E-TYPE-MISMATCH` |
| 负例：`const S: &str` 后 `let x: i64 = S` | `E-TYPE-MISMATCH` |

## 4. 测试（`crates/lanc/tests/const_strings.rs` 新 2；测试 1688→1690；bins 128）
- **`const_and_static_string_initializers`**：`S`/`T`（const 链）/`ESC`（转义）/`TABLE`（`[&str;2]`）/`REP`（`[S;2]`）/`M0`（结构体 `&str` 字段）/`EMPTY`；静态 `MSG`/`STABLE`/`SM0`（`*` 读）；`str_eq` + 字段/长度断言；`--run` exit 0；`--emit-ir` 断言：`@MSG = internal constant { i8*, i64 } { ptr @.str.`、`@STABLE = internal constant [2 x { i8*, i64 }]`、`@SM0 = internal constant %struct.`、`@.str.` ≥8。
- **`const_string_boundaries`**：8 负例——`const X: i64 = "hi"`、`const S: &str = 5i64`、`static S: &str = 5i64`、`const S: str = "hi"`、`enum E { A(&str), B(i64) } const E0 = E::A("hi")`、`static` 名未解引用、`const S: &str` 当 `i64`、`unsafe { *S }` 作表达式（Man `unsafe` 是语句 → `E-PARSE-EXPR`；文档化用法是 `let mut x` + 语句内赋值）。
- 头注释（交付/边界）；回归见台账。

## 5. 性能/H3（B2-R22 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 08:57）：10k-fn 2.62s/179.9MB；10k-fields 0.30s/4.7MB；**100k-lines 2.58s/273.8MB**（预算 10s/2048MB）；200-deep 0.28s exit1；many-blocks-4k 0.87s/57.0MB；test 6.71s；**H3 STRESS PASSED**（硬预算下）；H3 用例无字符串常量/静态（本特性只影响编译期常量表与全局字节表/全局计数，不改热路径）；100k 行 R21 2.25s→2.58s（负载/噪声，预算内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、快速门、提交（回填）
- 测试数：1688 → **1690**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 2 通过（2026-12-21 09:10:02–09:17:55，≈473.0s；开跑 HEAD `b59fb3d`（许可证 MITNC-1.0；并行非本轮）+R22；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）：musl 0、crates 0、lanc 定向 0（68 行/**1005** passed/0 failed/1 ignored：`const_strings` **2**、`array_elem_flags` 12、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、**clippy 0**、fmt 0、evidence-counts 0；尝试 1（09:02:13–09:09:41，≈448.8s）clippy 101（`lower.rs` `items.iter().any(|it| const_init_has_str(it))` redundant closure）→ 改 `items.iter().any(const_init_has_str)`；修后复验 clippy 0（`cargo clippy -p l-mir -p lanc --all-targets -- -D warnings`）、fmt 0；重跑 precheck 2 一次通过，无测试失败。
- **官方门尝试 2 通过（稳定树；2026-12-21 09:30:24–09:48:12，≈1067.8s；开跑 HEAD `b59fb3d`（许可证 MITNC-1.0；并行非本轮；树含 R22 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1690 passed / 0 failed / 6 ignored / 145 行 / 1067.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` 2、`array_elem_flags` 12、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`conformance` 15（完整）、`grammar_contract` 5、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：**门尝试 1（09:17:55–09:30:01，≈725.7s；同样 `1690/0/6/145 行`/PASSED）窗内并行 AI 提交 `b59fb3d`（MITNC-1.0 许可证/文档：`AGENTS.md`/`README.md`/`LICENSE`/各 `Cargo.toml` license 字段等；无 `.rs`/测试/脚本改动）→ 按 P-51 判窗内有提交，对当前稳定树（`b59fb3d`+R22）重跑门尝试 2（09:30:24–09:48:12，≈1067.8s，`1690/0/6/145 行`/PASSED；窗内无提交 `b59fb3d..HEAD` 空）→ 以门 2 为官方稳定树门**；**最终 1690 = 门 1690 + 0**（R21 1688 + `const_strings` +2）。**D91 实测**：precheck 2 次（第 1 次 clippy 101 → 修 redundant closure；第 2 次通过）+ 门 2 次（门 1 被并行许可证提交打断 → 门 2 稳定树通过）；无 flake、无测试失败；门 2 1067.8s（负载偏高）。
- 见上（门 1 窗内并行许可证提交 → 门 2 稳定树为官方门）。
- 最终：**1690 = 门 1690 + 0**；**提交**：**`2cbec69`**（`mir.rs` `GlobalInit::Str` + `lower.rs` + `emit.rs` + `const_strings.rs` 新 2 + `evidence-counts.json`、R22 证据、P-101、21 §334、22 GAP-28、17 GL-11a、三环 GL-11a + 状态提交）；CI：R21 `1769d6c` ci+release success（`87e4347` 无 runs）；**R22 `2cbec69` 推送后 pending（恢复后回填）**；**门后孤儿 0**；**暂停：B2-R22 收口后按用户 2026-12-21 约 09:0x 指示暂停，B2-R23 待恢复**。

## 7. 边界（如实）与后续
- **边界**：插值/格式化串（`"a@{}"`）不是常量；枚举载荷（含嵌套结构体载荷）里的 `&str` 初值拒绝；`const`/`static` 字符串不能作 `match` 字面量/模式；`const fn` 返回 `&str`/局部 `&str` 未验证（`const fn` 求值可读字符串常量但不保证返回值路径）；`static mut` 字符串写入/`*mut str` 未做；字符串常量无生命周期参数化（`'static` 语义）；无 `c"…"`/字节串语法；非零指针静态初值（`static P: *const u8 = &B[0]`）仍缺（`22` 章 GAP-28 另一项）；位域/const 泛型/`const fn` 长度位置仍缺；`const` 字符串不作编译期比较（`str_eq` 是运行时内建）；未做形式化证明。
- 仍缺（D90 全部 1.0 必做）：GAP-28 余项（位域、const 泛型、`const fn` 长度位置、非零指针静态初值）；GAP-03 余项（≥3 动态维、动态+静态+动态+静态尾、FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8` 实跑、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist/readall 40k 14.9s、`entry_alloca`）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`；`Box<Vec<T>>` 多级方法；std/async/TLS/threads）；GL-11a 余项；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-28 仍 🟡（本轮补字符串初值；位域/const 泛型/`const fn` 长度位置/非零指针初值仍在）；GAP-03/07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1690**；文法 69/95/17。
