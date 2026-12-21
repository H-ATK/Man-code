# GAP-03：`mem_replace`/`mem_swap` 的 `T` 可为 `&T`/`&mut T`（引用是 Copy：旧引用返回、新引用写入；无析构）——`mem_swap(&mut r, &mut q)`、`mem_replace(&mut r, &b)` 端到端可用；含引用聚合（元组/数组/切片）仍 `E-UNSUPPORTED`；`replace_swap.rs` 2→4；测试 1712→1714；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R2；起点 HEAD `d8ba8faf`（B3-R1 收口）。
> 性质：**GAP-03（P0 借用/可变性）**——B2-R10 `replace_swap` 落地边界「T 暂不含引用（`mem_replace`/`mem_swap` 的 `&mut` 是指向 T 的引用；`T=&T`/含引用聚合 → `E-UNSUPPORTED`；借用逃逸分析未做）」；GAP-03 余项「`*r` 引用 T」。实测：`mem_swap(&mut r, &mut q)`（r/q: `&String`）、`mem_replace(&mut r, &b)`（r: `&String`）→ `E-UNSUPPORTED`；`&mut String` 引用同理。本轮放开 **T = `&T`/`&mut T` 本身**（引用是 Copy 指针：旧引用作为结果返回、新引用写入地点；无析构），保留「含引用类型的聚合（元组/数组/切片）」拒绝。**P0/借用轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；`E-UNSUPPORTED` 文案更新）；内建名仍 **32 行**；**测试 1712 → 1714（+2：`replace_swap.rs` 2→4）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-03 余项：`*r` 引用 T / `mem_replace`·`mem_swap` 的 T 含引用）

- 现状实测（B3-R1 收口后）：
  - `let mut r: &String = &a; let mut q: &String = &b; mem_swap(&mut r, &mut q)` → `E-UNSUPPORTED`「`mem_replace`/`mem_swap` 的 `T` 暂不支持含引用类型（借用逃逸分析未做）」；
  - `let old: &String = mem_replace(&mut r, &b)` → 同；`&mut String` 的交换/替换同理；
  - 非引用 T（String/Vec/Box/结构体/数组/Copy）与 `&mut *r`/字段/下标目标已支持（B2-R10）；`T` 含引用聚合（`(&String, i64)`/`[&String; 2]`）同报 `E-UNSUPPORTED`。
- 本轮：放行 **T = `Ref`（`&T`/`&mut T`）**；保留「含引用聚合」拒绝（`ty_contains_ref` 且 T 不是直接 `Ref`）。
  - 语义：引用是 Copy 指针——`mem_replace(&mut r, new)` 把 `new` 引用写入 `r`、返回旧引用（不析构）；`mem_swap(&mut r, &mut q)` 交换两个引用值；不涉及堆缓冲/析构，无自别名风险（原自别名检查只对 `needs_drop` 的 T 生效，引用 T 不触发）。
  - lower/MIR/verify/emit/borrow 均**无需改动**：`MemReplace`/`MemSwap` 已按 T 的值大小通用处理（Copy 型的旧值返回/新值写入；`&T` 与 `i64` 同路），`check.rs` 的 L1111/L1960 等对 `MemReplace` 只收操作数引用、`MemSwap` 不产生额外借用；`emit.rs` 的 MemReplace/MemSwap 按 `types.layout_of(ty).size` 字节复制（引用 8 字节）。本轮只改 `crates/l-hir/src/check.rs` 的引用-T 拦截条件与文案。

## 2. 实现（B3-R2）

- **`crates/l-hir/src/check.rs`**（`Callee::MemReplace` / `Callee::MemSwap`）：
  - 原：`if self.ty_contains_ref(inner) { E-UNSUPPORTED "T 暂不支持含引用类型（借用逃逸分析未做）" }`；
  - 新：`if self.ty_contains_ref(inner) && !matches!(self.types.data(inner), TyData::Ref { .. }) { E-UNSUPPORTED "T 暂不支持含引用类型的聚合（元组/数组/切片）；`&T`/`&mut T` 本身已支持" }`；
  - 其余不变：`&mut T` 首参校验、第二参 `T` 精确同型（`&T` vs `&mut T` 不混）、自别名检查（仅 `needs_drop`）、结果类型、错误文案、内建名。
  - 未改：`ty_contains_ref`（仍只展开 Ref/Slice/Array/Shared/Tuple，结构体不展开——既有边界）、lowering/MIR/emit/borrow/codegen、诊断码/内建名。
- **测试**（`crates/lanc/tests/replace_swap.rs` 2→**4**；测试 1712→**1714**）：
  - 新 **`mem_replace_and_swap_reference_values`**：`mem_swap(&mut r, &mut q)`（r/q: `&String`，`*r`=3、`*q`=2）；`mem_replace(&mut r, &a)` 返回旧 `&String`（旧=3、`*r`=2）；`mem_swap(&mut mr, &mut mq)`（`&mut String`，`*mr`=2、`*mq`=1）；`mem_replace(&mut mr2, &mut y2)` 返回旧 `&mut String`（旧=1、`*mr2`=2）；`&i64` 交换（`*cr`=2、`*dr`=1）；`--run` exit 0。
  - 新 **`mem_replace_and_swap_reference_aggregate_boundaries`**：`mem_swap(&mut p, &mut q)`（`(&String, i64)`）、`mem_replace(&mut arr, [&b, &a])`（`[&String; 2]`）→ `E-UNSUPPORTED`「含引用类型的聚合」。
  - `mem_replace_and_swap_reject_invalid_uses` 中原 `n8_swap_ref_t`/`n9_replace_ref_t`（T 含引用 → E-UNSUPPORTED）改为引用 T 的**类型不符**负例：`mem_replace(&mut r: &mut String, &t: &String)` → `E-TYPE-MISMATCH`「第二个参数需要 `&mut String`」；`mem_swap(&mut r: &String, &mut q: &mut String)` → `E-TYPE-MISMATCH`「两个参数必须是同一个 `T`」。
  - 头注释边界更新（T 可为 `&T`/`&mut T`；含引用聚合仍拒；`&mut` 自别名/`&mut *r`/下标保守不判）；其余既有测试（正例 String/Vec/Box/结构体/字段/数组/`*r`/循环；负例类型不符、arity、自别名、move 后使用、移动来源两次、`*r` 移出 owned）不变且全过。

## 3. 行为（探针 + 测试；`--run` exit 0）
| 形态 | 结果 |
|---|---|
| `let mut r: &String = &a; let mut q: &String = &b; mem_swap(&mut r, &mut q)` | 交换引用：`*r`→b（3）、`*q`→a（2） |
| `let old: &String = mem_replace(&mut r, &a)`（r 现指向 b） | `old`→b（3）、`r`→a（2） |
| `let mut mr: &mut String = &mut x; let mut mq: &mut String = &mut y; mem_swap(&mut mr, &mut mq)` | `*mr`→y（2）、`*mq`→x（1） |
| `mem_replace(&mut mr2, &mut y2)`（mr2→x2） | 返回旧 `&mut String`→x2（1）；`mr2`→y2（2） |
| `&i64` 引用交换 | `*cr`=2、`*dr`=1 |
| 负例：`(&String, i64)` / `[&String; 2]` 作为 T | `E-UNSUPPORTED`「含引用类型的聚合（元组/数组/切片）；`&T`/`&mut T` 本身已支持」 |
| 负例：`mem_replace(&mut r: &mut String, &t: &String)` | `E-TYPE-MISMATCH`「第二个参数需要 `&mut String`」 |
| 负例：`mem_swap(&mut r: &String, &mut q: &mut String)` | `E-TYPE-MISMATCH`「两个参数必须是同一个 `T`」 |

## 4. 测试 / 回归 / 门（回填）
- 测试数：1712 → **1714**；`replace_swap.rs` 2→4；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- precheck 尝试 1 通过（2026-12-21 23:09:30–23:15:44，≈374.3s；开跑 HEAD `d8ba8faf`（B3-R1 收口；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+B3-R2；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1073** passed/0 failed/1 ignored：replace_swap **4**、borrow_soundness 44、const_strings 15、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 383/1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0；无重试/无失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 23:15:44–23:27:16，≈692.1s；开跑 HEAD `d8ba8faf`（B3-R1 收口；树含 B3-R2 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `d8ba8faf..HEAD` 空）**：**exit 0 / 1714 passed / 0 failed / 6 ignored / 145 行 / 692.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`replace_swap` 4、`borrow_soundness` 44、`const_strings` 15、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`d8ba8faf..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1714 = 门 1714 + 0**（R1 1712 + `replace_swap` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无测试失败/flake；门 692.1s（~11.5min）。
- **P-51**：窗内无提交（`d8ba8faf..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1714 = 门 1714 + 0**；**提交**：**`7e2a47bc`**（`crates/l-hir/src/check.rs` 引用-T 拦截放宽/文案 + `crates/lanc/tests/replace_swap.rs` 2→4 + `evidence-counts.json`、B3-R2 证据、P-111、21 §344、22 GAP-03、三环 GL-04c、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R3 自动开始**。

## 5. 边界（如实）与后续
- **边界**：**含引用类型的聚合**（元组/数组/切片，如 `(&String, i64)`/`[&String; 2]`）仍 `E-UNSUPPORTED`；结构体含引用字段沿用 `ty_contains_ref` 不展开的既有边界（未单测）；多层引用 `&&T` 按 `Ref` 放行但未单测；`&mut` 自别名/`&mut *r`/下标等仍保守不判（B2-R10 边界）；**借用/逃逸分析未做**——返回的旧引用与原 `&mut` 形参的关系不做额外分析（沿用既有 NLL 词法借用边界；`mem_replace(&mut r, &a)` 的 `&a` 借用在 `r`/旧引用存活期间由 NLL 保守持有）；`mem_replace` 返回的旧引用若在源被 drop 后使用不在本轮分析范围（与普通 `&T` 借用同一边界）；`T` 为含引用 `Box`/`Vec` 等不展开；`*r` 目标仍是 owned T 的 `&mut *r` 经既有路径（B2-R10 支持）；H3 无覆盖；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-03 余项**：FnMut/FnOnce、更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-25 余项**：readall 40k 10.4–10.9s 继续优化（根因：280k 溢出检查临时槽到函数末才 StorageDead → 位集 5001 字/块；本轮尝试「临时槽 stmt_dead」实测反而变慢/未收益并已回退，留待临时槽生命周期方案）、夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类；**GAP-07 余项**：`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**（本轮补 `mem_replace`/`mem_swap` 的引用 T；FnMut/FnOnce、自别名、自定义迭代器等仍在）；GAP-25、GL-11c/GAP-30、GAP-07、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1714**；文法 69/95/17；bins 128。
- **落点/经验**：① `mem_replace`/`mem_swap` 对 Copy 引用 T 是「按值搬指针」——lower/emit/borrow 本来就通用；只卡在 checker 的 `ty_contains_ref` 拦截 → 放开「直接 `Ref`」、保留「含引用聚合」即可，改动集中在 15 行 checker；② 原负例 `n8/n9` 改成引用 T 的**类型不符**负例（`&String` vs `&mut String`），保留覆盖且不丢边界；③ 同步更新测试头注释的边界清单（旧边界「T 暂不含引用」已被本轮改写）；④ 注意 `&mut String` 的 `mem_replace(&mut mr2, &mut y2)` 返回旧 `&mut` 并与新 `mr2` 并存（指向不同对象）在借用检查下通过——测试用不同对象（x2/y2），避免同对象双 `&mut` 的 UB 示例。

## 6. 备注（同轮尝试、已回退）
- R2 曾试探 GAP-25「`lower_checked_arith` 临时槽登记 `stmt_dead`（语句末 StorageDead）+ DCE 无操作时跳过第二遍 verify」：前者 readall 40k 实测未收益（11.7s，verify1 5.4s；因 panic/trap 汇合块仍把 280k 临时槽并成 5001 字位集）且增加 lowering 风险 → **已回退**；后者 readall 的 DCE 会清 `on_panic` 的 2 个不可达块（`removed_blocks=2`）→ 不触发跳过 → 亦**已回退**（保持 R2 聚焦）。readall 40k 仍 **10.7s**（R1 后水平）；临时槽生命周期留待后续（需连同 trap/panic 汇合块与位集表示一起设计）。
