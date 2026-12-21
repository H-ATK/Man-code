# GAP-03 `&mut` 借用的基必须是可写地点——`let x = 5; let p: &mut i64 = &mut x; *p = 9` 不再静默改写不可变绑定；`&mut` 字段/下标/`&mut *r` 仍可，不可变局部/参数/`for` 变量/`&T`·`*const` 解引用 → `E-ASSIGN-IMMUTABLE`；`borrow_soundness.rs` 42→44；测试 1707→1709；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R30；起点 HEAD `2365608c`（B2-R29 收口）。
> 性质：**GAP-03（P0 借用/可变性健全性）**——R29 发现并登记：`let x: i64 = 5; let p: &mut i64 = &mut x; *p = 9` 编译通过且 `x` 变为 9（`E-ASSIGN-IMMUTABLE` 只查赋值左值/切片/内建接收者；Unary `&mut` 未查地点基可变性）。本轮在 checker 的 Unary `&mut` 分支对**地点基**做 `place_mutability`（`let mut` 局部/字段/下标、`&mut T`/`*mut T` 解引用可写；不可变局部/参数/`for` 变量/`&T`、`*const T` 解引用 → `E-ASSIGN-IMMUTABLE`）。**P0/借用轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（复用 `E-ASSIGN-IMMUTABLE`，零新码）；内建名仍 **32 行**；**测试 1707 → 1709（+2：`borrow_soundness.rs` 42→44）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-03 余项：`&mut` 基可变性）

- 现状实测（R29 收口后）：`let x: i64 = 5; let p: &mut i64 = &mut x; *p = 9; x` → 编译通过、`x` 变 9（`let` 不可变绑定被静默改写）；`let s: S = S(1,2); &mut s.a` 同样放行；`&mut (*r)`（`r: &i64`）放行；`for i in 0..2 { &mut i }` 放行；`fn f(x: i64) { &mut x }` 放行（Man 参数不可变，无 `mut` 参数语法）。
- 已正确地被拦的：`x = 9`（赋值左值，`assign_target_mutability`）；`&mut a[..]` 切片（第 251 轮 `place_mutability(base)`）；`&mut (*X)` 不可变 `static`（R29）；`*r = …` / `r.a = …`（经 `&T` 写，`assign_target_mutability`→`place_mutability`）；内建接收者（`vec_push` 等，`place_mutability(&args[0])`）。
- 遗漏点：Unary `&mut` 表达式本身——只查了 static 根（R29），没有对局部/字段/下标/解引用基做可变性检查。`&mut T` 是"可变借用的入口"，不可写地点取 `&mut` 等于绕过 `let` 不可变性与 `&T` 只读保护（GAP-03 安全语义）。
- 本轮：在 `Unary &mut` 分支（`infer(inner)` 之后）调用 `assign_target_mutability(inner)`：`No(reason)` → `E-ASSIGN-IMMUTABLE`「不能对不可写地点取 `&mut`：{reason}」；`Yes` 允许；`NotAPlace`（临时值等）保持旧行为（不新增限制）。**为何用 `assign_target_mutability` 而非 `place_mutability`**：裸局部取 `&mut r` 借的是**绑定本身**，可变性看 `let mut`（`let mut r: &String = &s; &mut r` 合法，随后由 `mem_replace` 报「T 含引用」`E-UNSUPPORTED`；`let r: &String; &mut r` 拒绝）；经 `&T` 写仍是 `&mut (*r)` 的事（`assign_target_mutability` 对 Local 特判、其余走 `place_mutability`）。门尝试 1 曾因用 `place_mutability` 直接判 Local（`&T` 绑定）使 `replace_swap.rs::n9_replace_ref_t` 报 `E-ASSIGN-IMMUTABLE` 而非 `E-UNSUPPORTED` → 改为 `assign_target_mutability` 后通过（见 §6）。

## 2. 设计（B2-R30）

- **Checker**（`crates/l-hir/src/check.rs`，Unary `Ref | RefMut` 分支）：R29 的 static 根检查之后、`let t = self.infer(inner, None)?;` 之后（此时局部/字段节点类型已写入，`place_mutability` 能识别 `&mut T`/`&T`/`*mut T`/`*const T`/`Box<T>`）：
  ```rust
  if mutable {
      if let PlaceMut::No(reason) = self.assign_target_mutability(inner) {
          diag(E-ASSIGN-IMMUTABLE, "不能对不可写地点取 `&mut`：{reason}",
               help: "要修改就用 `let mut` 声明；或经 `&mut T`/`*mut T` 写（`static mut` 还须 `unsafe`）");
          return None;
      }
  }
  ```
  复用既有 `assign_target_mutability`（L7612）：`Local` 看 `let mut`（`let mut r: &String = &s; &mut r` 合法；`let r: &String; &mut r` 拒绝）；其余 `place_mutability`（`Deref`：`*mut`/`&mut`→Yes；`*const`/`&T`→No「不能通过 `*const T` / `&T` 写」；`Box` 需 `let mut`；`Field`/`Index` → 递归基；`_` → NotAPlace）。`&mut` 切片分支在其之前单独处理（不变）。
- **未改**：resolve/borrow 检查/MIR/emit；`assign_target_mutability` 与内建接收者检查；`&mut` 临时值（`NotAPlace`）行为；`static` 根检查（R29 文案保留，先于通用检查）；诊断码/内建名。
- **行为收紧（D81 记录，故意）**：`&mut` 不可变绑定/参数/`for` 变量/字段/数组元素/`&T` 解引用从"静默允许（并可写穿）"改为 `E-ASSIGN-IMMUTABLE`。现有测试 `for_borrow.rs::box_chain_for_each_value_and_borrow` 的 `string_boxes` 中 `let b: Box<Vec<String>>` + `for x in &mut b` 改为 `let mut b`（Box 借用遍历写元素需可变绑定；R24 当时漏写 `mut`）。其余测试未受影响。此收紧为用户可见语义变化，已在 P-109/21 §342/待修清单注明。

## 3. 行为（探针 + 测试；`--check`/`--run`）
| 形态 | 结果 |
|---|---|
| `let mut x: i64 = 5; let p: &mut i64 = &mut x; *p = 9` | 通过；`x`=9 |
| `let mut s: P = P(1,2); let p: &mut i64 = &mut s.a; *p = 3` | 通过；`s.a`=3 |
| `let mut x = 1; let p: &mut i64 = &mut x; let r: &mut i64 = &mut *p; *r = 2` | 通过；`x`=2 |
| `static mut X: i64 = 5;` `unsafe { let p: &mut i64 = &mut (*X); *p = 9 }` | 通过；`*X`=9（`unsafe` 内） |
| `let mut x: i64 = 1; let p: *mut i64 = &mut x as *mut i64; let r: &mut i64 = &mut (*p); *r = 2` | 通过（`*mut T` 解引用可取 `&mut`） |
| `let x: i64 = 5; let p: &mut i64 = &mut x` | **`E-ASSIGN-IMMUTABLE`**「不能对不可写地点取 `&mut`：这个变量没有用 `let mut` 声明」 |
| `let s: P = P(1,2); let p: &mut i64 = &mut s.a` | `E-ASSIGN-IMMUTABLE`（同上 reason） |
| `let a: [i64; 2] = [1,2]; let p: &mut i64 = &mut a[0]` | `E-ASSIGN-IMMUTABLE` |
| `for i in 0..2 { let p: &mut i64 = &mut i }` | `E-ASSIGN-IMMUTABLE` |
| `let r: &i64 = &x; let p: &mut i64 = &mut (*r)` | `E-ASSIGN-IMMUTABLE`「不能通过 `*const T` / `&T` 写」 |
| `let q: *const i64 = &x as *const i64; let p: &mut i64 = &mut (*q)` | `E-ASSIGN-IMMUTABLE`「不能通过 `*const T` / `&T` 写」 |
| `fn f(x: i64) { let p: &mut i64 = &mut x }` | `E-ASSIGN-IMMUTABLE`（参数不可变；Man 无 `mut` 参数语法——`mut x` 报 `E-PARSE-TOKEN`） |
| `static X: i64 = 5; fn main { let p: &mut i64 = &mut (*X) }` | `E-ASSIGN-IMMUTABLE`（R29 不可变 static 根；函数内同样拦） |
| `let p: *mut i64 = &mut x`（x 可变局部） | `E-TYPE-MISMATCH`（`&mut T → *mut T` 强转只在 static 初值；运行期须 `as *mut`） |

## 4. 测试（`borrow_soundness.rs` 42→44；测试 1707→1709；bins 128）
- **`mut_borrow_requires_mutable_place`**：3 正例（`let mut` 局部 `&mut x`、`let mut` 字段 `&mut s.a`、`&mut *p`（`&mut` 解引用））；5 负例（不可变局部、不可变字段、不可变数组元素、经 `&T` `&mut (*r)`、`for` 变量）→ `E-ASSIGN-IMMUTABLE`。
- **`mut_borrow_of_immutable_param_and_static_guard`**：负例（不可变参数 `fn f(x: i64) { &mut x }`、函数内 `&mut (*X)` 不可变 static）→ `E-ASSIGN-IMMUTABLE`；正例（`static mut` 在 `unsafe` 内 `&mut (*X)` 写 9；`*mut T` 解引用 `&mut (*p)` 写 2）；负例（`*const T` 解引用 `&mut (*q)` → `E-ASSIGN-IMMUTABLE`）。
- `for_borrow.rs`：`string_boxes` 的 `let b: Box<Vec<String>>` → `let mut b`（`for x in &mut b` 写元素需可变绑定；R24 测试同步收紧）；其余不变。
- 回归（crates 6 个 + lanc 27 定向 + `borrow_soundness`）：见台账；`borrow_soundness` 44/44、`for_borrow` 4/4、const_strings 15/15 等全过。

## 5. 性能/H3（B2-R30 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 22:xx）：10k-fn xxs/xxxMB；10k-fields 0.2xs/x.xMB；100k-lines xxs/xxxMB（预算 10s/2048MB）；200-deep 0.2xs exit1；many-blocks-4k 0.6xs/6x.xMB；test xs；**H3 STRESS PASSED**（硬预算下）；H3 用例无 `&mut` 不可变基（只新增 checker 的 Unary `&mut` 基可变性检查，不影响热路径/生成代码）；100k 行 R29 3.13→~2.5s；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1707 → **1709**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 2 通过（2026-12-21 21:41:15–21:49:23，≈487.8s；开跑 HEAD `2365608c`（B2-R29 收口；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+R30；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1068** passed/0 failed/1 ignored：borrow_soundness **44**、replace_swap 2、const_strings 15、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 382+1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。历史：尝试 1（21:19:09–21:27:21，≈491.8s；69 行/1066/0/1；未含 replace_swap）各 0 通过；**门尝试 1 失败后按修复重跑**。
- **官方门尝试 2 通过（稳定树；2026-12-21 21:49:23–22:04:27，≈903.1s；开跑 HEAD `2365608c`（B2-R29 收口；树含 R30 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `2365608c..HEAD` 空）**：**exit 0 / 1709 passed / 0 failed / 6 ignored / 145 行 / 903.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`borrow_soundness` 44、`replace_swap` 2、`const_strings` 15、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 382+1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**门尝试 1 失败（21:27:21–21:39:44，≈742.8s；1234 passed/1 failed/5 ignored，止于 `replace_swap`）**：`replace_swap.rs::mem_replace_and_swap_reject_invalid_uses` 的 `n9_replace_ref_t` 期望 `E-UNSUPPORTED`（`mem_replace(&mut r, &t)`，`r: &String` 含引用）却先报 `E-ASSIGN-IMMUTABLE`「不能通过 `&T` 写」——R30 新检查用 `place_mutability` 直接判 Local，把 `let mut r: &String; &mut r`（借绑定本身）误判为经 `&T` 写；**改为 `assign_target_mutability`（Local 看 `let mut`；其余 `place_mutability`）**后 `replace_swap` 2/2、`borrow_soundness` 44/44、`for_borrow` 4/4、`move_borrow` 2/2 通过；重跑 precheck + 门尝试 2（尝试 2 为官方门）。**P-51**：窗内无提交（`2365608c..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1709 = 门 1709 + 0**（R29 1707 + `borrow_soundness` +2）。**D91 实测**：precheck 2 次 + 门 2 次（尝试 1 真失败（测试语义误报）→ 修 → 尝试 2 通过）；无 flake；门 2 903.1s（~15.1min）。
- **P-51**：窗内无提交（`2365608c..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1709 = 门 1709 + 0**；**提交**：**`4e1e8124`**（`check.rs` Unary `&mut` 基可变性检查（`assign_target_mutability`）+ `borrow_soundness.rs` 42→44 + `for_borrow.rs`/`move_borrow.rs` 各一处 `let mut` + `evidence-counts.json`、R30 证据、P-109、21 §342、22 GAP-03、三环 GL-04c、B2 台账 + 状态提交）；**门后孤儿 0**；**用户 2026-12-21 约 21:1x 指示「本轮（B2-R30）结束后先暂停」→ R30 收口后暂停，不自动进入 B2-R31，待用户恢复**。

## 7. 边界（如实）与后续
- **边界**：`&mut` 临时值（`place_mutability` = `NotAPlace`，如 `&mut S(1,2)`/`&mut 5`）保持旧行为（未收紧；若需要可另立）；`*mut T` 解引用后取 `&mut` 仍允许（裸指针 `unsafe` 责任；`&mut (*p)` 在默认域不要求 `unsafe`——既有 raw-ptr 域策略）；`*const T → *mut T` 的 `as` 转换后仍可写（裸指针责任，未变）；`mut` 参数语法不支持（`mut x` 解析错）；`&mut` 对 `Box` 绑定同样要求 `let mut`（R24 测试已改）；`&mut` 对 match/`if let` 绑定的可变性（muts 表未记录 → `NotAPlace`，仍放行）；`&mut` 对闭包捕获/临时聚合字段等未单测；借用冲突/别名（GAP-02 余项）不属本轮；H3 无覆盖；未做形式化。
- **后续**：GAP-03 余项（FnMut/FnOnce、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match 绑定、OQ-U-07/08/09/线程锁 SMP）；GAP-28 余项（位域/寄存器布局、const 泛型、`const fn` 长度位置、`static` 前向引用、枚举内指针、闭包/条件函数指针初值、const 指针/函数指针聚合、`const fn` 内 const 指针、两层以上别名）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-07、GAP-25 余项、GAP-19/GL-04f 余项、GL-11a 余项、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡（本轮补 `&mut` 基可变性；`FnMut`/`FnOnce`、自别名、自定义迭代器等仍在）；GAP-28/GL-11a、GL-11c/GAP-30、GAP-07/25、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1709**；文法 69/95/17；bins 128。
- **变更说明（D81）**：`&mut` 不可变绑定的行为收紧（此前放行并可写穿）为用户可见语义变化，属 GAP-03 安全修复；已如实记录于 P-109/21 §342/`待修清单`（关闭 R29 登记的「`&mut` 基可变性检查」项）。
