# GAP-03：**FnMut 第二刀**——闭包内修改捕获的**非 Copy owned 值**（String/Vec/结构体/`&mut` 方法；`&mut` 引用捕获，写回外层）：`s = string_from("bb")`、`string_push_str(t, "b")`、`vec_push(v, x)`、`p.k = p.k + 1`、`p = P(…)`、`let r: &mut C = &mut c; r.inc()` 全部写回外层；无注解非字面量初值（`let mut n = id(0i64)`）也进 FnMut；`closure_owned_capture.rs` 5→6（+1 正例、边界 6 负例）；测试 1723→1724；H3 仍过；**FnOnce 仍未做**

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R8；起点 HEAD `85ee9301`（B3-R7 收口）。
> 性质：**GAP-03（P0 借用/可变性）**——B3-R7 只对「可判定 Copy 标量」按 `&mut` 引用捕获；非 Copy 修改仍走旧语义报错：`let mut s: String; s = string_from("bb")` → `E-TYPE-MISMATCH`「赋值的右值需要 `&String`，却得到 `String`」；`string_push_str(s, "b")` → 「第一参必须是 `String`」；`vec_push(v, x)` → 「第一个参数必须是 `Vec<T>`」；`let r: &mut C = &mut c` → `E-ASSIGN-IMMUTABLE`；`let mut n = id(0i64)`（无标量注解非字面量初值）不判 Copy 标量 → `E-ASSIGN-IMMUTABLE`。本轮：**去掉 Copy 标量限制**（任意「直接外层函数局部」被写即 `&mut` 引用捕获）+ 预扫描新增**可变内建第一参**算写。**P0/借用轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1723 → 1724（+1：`closure_owned_capture.rs` 5→6）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（B3-R7 的 Copy 标量限制）

- B3-R7：`by_mut_ref = by_mut_requested && owner == k && copy_locals.contains(&source)`——只有可判定 Copy 标量（显式标量注解/标量字面量/别名）才 `&mut` 捕获；非 Copy 与不可判定情形保持旧语义（按值快照或 move 进 env、体内 `&T`、影子不可变）→ 修改报错。
- 实测（B3-R8 起点）：`let mut s: String = string_from("a"); let f = || -> () { s = string_from("bb") }` → `E-TYPE-MISMATCH`「赋值的右值需要 `&String`，却得到 `String`」；`string_push_str(s, "b")`、`vec_push(v, x)`、`&mut c` 绑定、`let mut n = id(0i64)` 均失败（前 4 类）。
- 本轮：**FnMut 第二刀 = 非 Copy owned 捕获**（String/Vec/结构体/数组/元组…任何类型），写回形式：赋值/复合赋值、`&mut n` 绑定、**可变内建第一参**（`vec_push`/`string_push_str`/…）；`&mut` 引用捕获，写回外层。

## 2. 实现（B3-R8；`crates/l-hir/src/{resolve,check}.rs`；lowering/MIR/borrow/codegen 零改动）

- **去掉 Copy 标量限制**：删 `copy_locals` 字段与 `let` 的标量判定（R7 第一刀）→ `ensure_capture`：`by_mut_ref = by_mut_requested && owner == k`（**任意**直接外层函数局部；Copy 标量与非 Copy owned 值均可；更外层影子局部仍按值快照，嵌套修改安全落旧错误）。
- **预扫描新增「可变内建第一参 = 写」**：`walk_expr_muts` 的 `Call` 分支：callee 是 `Expr::Path(name)` 且 name ∈ `MUTATING_BUILTINS` 且 args 非空 → mark `mutated_place_root(args[0])`（根局部；`p.s`/`p[i]` 取根）；`MUTATING_BUILTINS`（31 个，与 checker 里「要修改 … 可变地点」的内建一致）：Vec `push/pop/set/clear/insert/remove/reserve/try_reserve/shrink_to_fit/reverse/drain/truncate/retain/swap_remove/sort`；String `push_str/push_char/clear/reserve/try_reserve/truncate/shrink_to_fit/pop/remove/insert`；`volatile_write`/`mmio_write`/`shared_write`。
- **沿用 R7 机制**：capture 预扫描（Assign/AssignOp place 根 + `&mut n` + 新可变内建第一参；不进嵌套闭包）→ `capture_mut_stack`；`CaptureDraft.by_mut_ref`；env 项 `&mut source`；body 引用改写 `*nl`（首次捕获路径 + 影子局部 `by_mut_shadow`）；`&mut n` → `&mut *nl`；`s = …` → `*nl = …`；`p.k = …` → `(*nl).k = …`；`vec_push(v, x)` → `vec_push(*nl, x)`；`string_push_str(t, "b")` → `string_push_str(*nl, "b")`；`let r: &mut C = &mut c` → `let r: &mut C = &mut *nl`。
- **check**：闭包 env 项 `&mut T` 借入捕获分支（R7 已通用，不限于标量）；`&closure as &dyn Fn` env 含 `&mut` 拒绝（沿用，覆盖 owned 捕获）。
- **未改**：lowering（`*nl = owned`（旧值析构 + 新值存入）、`vec_push(*nl, x)`、`string_push_str(*nl, "b")`、`(*nl).field = …`、`&mut *nl` 重借均复用既有 `&mut` 路径——R30/GAP-03 的 `*r = …` 对 owned 已可用）、MIR/borrow/codegen、诊断码/内建名。

## 3. 行为（探针 + 测试；`--run` exit 0）

| 形态（B3-R8 后） | 结果 |
|---|---|
| `let mut s: String = string_from("a"); let f = || -> () { s = string_from("bb") }; f()` | s="bb"（`*nl = owned`：旧值析构 + 新值存入；`string_len(s)=2`） |
| `let mut t: String = string_from("a"); let push = || -> () { string_push_str(t, "b") }; push()×2` | t="abb"（len 3；可变内建第一参 → `string_push_str(*nl, …)`） |
| `let mut v: Vec<i64> = vec_new(); let vp = || -> () { vec_push(v, 1i64) }; vp()×2; vec_len(v); vec_push(v, 2i64)` | 闭包后 `vec_len(v)=2`；外部再 push → 3（**NLL**：闭包最后一次使用后释放 `&mut v`） |
| `let mut vs: Vec<String> = vec_new(); let vsp = || -> () { vec_push(vs, string_from("x")) }; vsp()×2` | len 2（owned 元素移入 Vec） |
| `let mut p1: P = P(string_from("a"), 0i64); let pf = || -> () { p1.k = p1.k + 1i64; p1.s = string_from("xyz") }; pf()×2` | k=2、s 长 3（字段赋值 → `(*nl).k = …`） |
| `let mut p2: P = P(…); let pw = || -> () { p2 = P(string_from("bb"), 7i64) }; pw()` | k=7、s 长 2（**整值赋值** → `*nl = P(…)`：旧字段析构/新值存入） |
| `let mut c: C = C(0i64); let cf = || -> () { let r: &mut C = &mut c; r.inc() }; cf()×2`（`impl C { fn inc(&mut self) }`） | c.n=2（`&mut` 绑定 + `&mut self` 方法 → `&mut *nl`） |
| `let mut n = id(0i64); let f = || -> i64 { n = n + 1i64; return n }` | 1；外层 n=1（R7 的「无注解非字面量初值」边界消除） |
| 负例：`let s: String = …; let f = || -> () { string_push_str(s, "b") }` | `E-ASSIGN-IMMUTABLE`「不能对不可写地点取 `&mut`：这个变量没有用 `let mut` 声明」 |
| 负例：`let s: String = …; let f = || -> () { s = string_from("bb") }` | 同上 |
| 负例：方法调用 `let f = || -> () { c.inc() }`（无 `&mut c` 绑定） | `E-TYPE-MISMATCH`「`&mut self` 方法 `inc` 要求接收者可写（`let mut`）」——方法调用不自动判修改（用 `let r: &mut C = &mut c` 绑定即可） |
| 负例：**FnOnce** `let mut s: String = …; let f = || -> String { return s }` | `E-TYPE-MISMATCH`「返回值需要 `String`，却得到 `&String`」（体内移走捕获仍未做） |
| 负例：`let n = 0i64; let f = || -> i64 { n = n + 1i64; return n }` | `E-ASSIGN-IMMUTABLE`「不能对不可写地点取 `&mut`」（不可变外层） |
| 负例：嵌套写 `let f = || -> i64 { let g = || -> i64 { n = n + 1i64; return n }; return g() }` | `E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」（不按 `&mut` 捕获） |
| 负例：`let d: &dyn Fn() = &f as &dyn Fn()`（f 含 `&mut` 捕获） | `E-UNSUPPORTED`「含可变捕获（`&mut`）的闭包不能转成 `&dyn Fn`…」 |

## 4. 测试（`crates/lanc/tests/closure_owned_capture.rs` 5→6；测试 1723→1724；bins 128）

- 新 **`fnmut_closure_mutates_captured_owned_values`**：正例 `--check`/`--run` 0，覆盖上表 7 组 owned/`&mut` 形态 + NLL 读回。
- **`fnmut_closure_boundaries`** 更新为 6 负例：不可变外层 i64（`E-ASSIGN-IMMUTABLE`「不能对不可写地点取 `&mut`」）；嵌套写（`E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」）；`&dyn Fn`（`E-UNSUPPORTED`「含可变捕获」）；不可变 String 经可变内建（`E-ASSIGN-IMMUTABLE`「不能对不可写地点取 `&mut`」）；方法调用无 `&mut` 绑定（`E-TYPE-MISMATCH`「`&mut self` 方法 `inc` 要求接收者可写」）；FnOnce move-out（`E-TYPE-MISMATCH`「返回值需要 `String`，却得到 `&String`」）。原 R7 的 String 赋值/无注解非字面量两个负例已转正（进入上表/正例）。
- 既有 `fnmut_closure_mutates_captured_copy_scalars`（R7）、3 个 owned 捕获测试全过；回归：crates 6 个全过；`closure_owned_capture` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1083 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1728**、ignored 6、cargo-passed **1722**、门预期 **1724** = manifest ✓。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1723 → **1724**；`closure_owned_capture.rs` 5→6；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R8 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 2.14s/180.0MB；10k-fields 0.22s/4.7MB；100k-lines 2.35s/258.7MB（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.70s/52.6MB；H3 STRESS PASSED（硬预算）；readall 未测（R8 只动 resolver/checker 的闭包路径，readall 无闭包）。
- precheck（D91 P0/借用轮：1 次通过）——2026-12-22 02:20:52–02:26:43（≈351.2s；开跑 HEAD `85ee9301`（B3-R7 收口）+B3-R8；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1083** passed/0 failed/1 ignored：closure_owned_capture **6**、l-mir/verify 20、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、array_init 2、checks 383/1 ignored、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 02:26:43–02:37:42，≈659.2s；开跑 HEAD `85ee9301`（B3-R7 收口；树含 B3-R8 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `85ee9301..HEAD` 空）**：**exit 0 / 1724 passed / 0 failed / 6 ignored / 145 行 / 659.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`closure_owned_capture` **6**、`l-mir/verify` 20、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`85ee9301..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1724 = 门 1724 + 0**（R7 1723 + `closure_owned_capture` +1）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 659.2s（~11.0min）。
- **P-51**：窗内无提交（`85ee9301..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1724 = 门 1724 + 0**；**提交**：**`74f63c46`**（`crates/l-hir/src/{resolve,check}.rs` + `crates/lanc/tests/closure_owned_capture.rs` 5→6 + `evidence-counts.json`、B3-R8 证据、P-117、21 §350、22 GAP-03、三环 GL-04c、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R9 自动开始**。

## 6. 边界（如实）与后续
- **本刀范围**：FnMut 支持**任意直接外层函数局部**（Copy 标量 + 非 Copy owned：String/Vec/结构体/数组/元组/枚举/Box/HashMap…）的写回——写的形式：赋值 `x = …`、复合赋值 `x op= …`、`if/循环` 分支内写、`&mut x`（作实参或绑 `&mut` 引用后调用 `&mut self` 方法）、**可变内建第一参**（`MUTATING_BUILTINS` 31 个：Vec/String 改·写、`volatile_write`/`mmio_write`/`shared_write`）；写回外层（`&mut` 引用捕获，闭包值非 Copy；闭包存活期间外层访问受既有 NLL 借用约束）。
- **未做/边界**：**FnOnce 仍未做**（体内**移走**捕获值：`let f = || -> String { return s }`、`let t = s`、`take(s)` 等仍按 owned 捕获/`&T` 旧语义报错）；**方法调用（`&mut self`）不自动判修改**——resolver 无方法表，`c.inc()` 不会让 `c` 进 FnMut；请用 `let r: &mut C = &mut c; r.inc()`（或字段赋值/可变内建）；**非 Copy 只读捕获仍按旧语义**（不修改 → 按值快照/move 进 env、体内 `&T`；例如 `let mut v: Vec<…>; let f = || -> usize { return vec_len(*v) }` 仍把 v move 进 env —— 与「修改才 `&mut`」不对称，是「不修改捕获保留旧语义」的直接结果；不可变/可变的只读闭包行为与 B2-R5 相同）；**嵌套闭包**修改外层安全拒绝、读取 FnMut 捕获 → `E-CAP-COPY`；`&mut` 捕获闭包不能 `&dyn Fn`；`&mut dyn Fn` 本就未做；用户自定义函数若用「地点语义」（非 `&mut` 引用）修改参数——只有内建如此，`&mut s` 实参会自动判写；`MUTATING_BUILTINS` 是静态名单（新增可变内建需同步）；`vec_free`/`string_free`/`drop` 等消费型内建不算写（仍 owned 捕获）；`copy_locals` 已删（不再限制类型）；元组解构绑定/参数捕获仍不覆盖；闭包返回类型仍需显式；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-03 余项**：**FnOnce**、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-25 余项**（readall 40k 继续——verify1 验证循环/临时槽生命周期；夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类）；**GAP-07 余项**（`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**（R7 Copy 标量 + R8 owned/`&mut`/可变内建；**FnOnce**、方法自动判写、自别名、迭代器等仍在）；GAP-25、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1724**；文法 69/95/17；bins 128。
- **落点/经验**：① R7 的 Copy 标量限制只为一个原因（resolver 没有类型表）——R8 证明**不需要类型表**：`&mut` 引用捕获对所有类型都成立（lowering 的 `*nl = owned`、`vec_push(*nl,…)`、`(*nl).field = …`、`&mut *nl` 早已可用），限制应去掉；② 非 Copy 的 mutation 来源不只赋值/`&mut`：Man 的 Vec/String 修改是**可变内建第一参地点语义**（`vec_push(v, x)`/`string_push_str(s, …)`/`vec_pop(v)`…）——预扫描必须认识「可变内建第一参 = 写」，否则 FnMut 永远判不出来；名单与 checker 的「可变地点」内建保持一致（31 个）；③ 方法调用（`&mut self`）是唯一没覆盖的写形态：resolver 无方法表，保守地把所有方法接收者判写会把只读 `&self` 方法闭包误变成 `&mut` 捕获（改变借用/快照语义）——宁可留边界（`&mut` 绑定可绕过）也不误判；④ 测试改造：R7 的两个边界负例（String 赋值、无注解 Call 初值）在 R8 变成正例——**上轮的边界测试要随能力升级迁移**（删负例→进正例），并补新边界（不可变 String、方法无 `&mut`、FnOnce）；⑤ `let mut n = id(0i64)` 现在也 FnMut（无需标量注解）——R7 的「无标量注解/非字面量」边界消失；⑥ 正例里放「闭包最后使用后外层继续用/继续改」（NLL 释放 `&mut`）防回归；⑦ `*nl = owned` 依赖既有 `*r = …`（GAP-03 R2/R30）——R8 未动 lowering 就用到它（R2 的 `mem_replace`/`*p = …` 成果）。

## 7. 备注
- 同轮只动 `crates/l-hir/src/{resolve,check}.rs` 注释 + `closure_owned_capture.rs`；lowering/borrow/MIR/codegen 零改动；readall 无闭包 → 性能不受影响；未做 FnOnce（移动捕获值需闭包「调用后失效」/env 字段移出语义，单独设计）。
