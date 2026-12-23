# GAP-03：引用复制传播借用事实 + 拒绝 `&mut` 直接复制（B5-R23，2026-12-23 恢复后首轮）

> 性质：**GAP-03（P0 / 安全红线）缺陷修复**；B5 批第 23 轮（用户 11:23 恢复后主线恢复首轮）。
> **缺陷**：`l-borrow/src/check.rs` 的引用传递（pass-through）刻意排除了「两侧都是直接瘦 Ref、无投影、非胖指针」的普通引用拷贝（注释：「`let q = r` 保持旧语义不走」）→ **复制引用后借用事实没传给新持有者**：
> - `let a: &String = &s; let b: &String = a; s = string_from("bb"); string_len(b)` → **旧行为 exit 0（b 指向已释放旧缓冲；UAF）**；
> - `let sl: &[i64] = &v; let sl2: &[i64] = sl; vec_push(v, 2i64); sl2[0]` → **旧行为 exit 0（扩容/重分配后悬垂切片）**；
> - `let a: &E = &e; let b: &E = a; e = E::A; match b {..}` → 旧行为 exit 0（悬垂引用；栈上侥幸）；
> - `let a: &mut Vec<i64> = &mut v; let b: &mut Vec<i64> = a;`（`&mut` 直接复制）→ 旧行为 exit 0：**两个独占别名**（a、b 都能写同一处；`&mut` 在 Rust 里非 Copy、复制即 move）。
> 既有已覆盖：`&e` 直接创建、`&*a`/`&mut *a` 重借用、`&mut→&` 的 Cast 共享（`let b: &T = a` / unsized 重借用）、引用进聚合/数组/Vec/字段/枚举载荷/Box（pass_edges 各臂）。
> **修复**：① `Rvalue::Use(p)`（引用值复制）**统一传播**：两侧类型含引用即 `add(p.local → place.local)`——共享引用复制是合法别名，借用事实沿传递边挂到下游持有者，活到 b 的最后一次使用（NLL）；`&mut` 直接复制改由 ② 拒绝。② 新增 `&mut` 直接复制拒绝：`Statement::Assign { place, value: Use(src) }` 源/目标均为**裸 `&mut T`**，或**聚合字段存裸 `&mut` 局部且目标为具名局部**（`HM(a)`/`(a,)`）→ `E-BORROW-CONFLICT`「`&mut` 引用不能直接复制（`let b = a` / `b = a`）——会得到两个独占别名」+ help「重借用写 `let b: &mut T = &mut *a`；共享写 `let b: &T = &*a`；或让 `b` 接管后不再用 `a`」；放在 `facts.is_empty()` 早退之前（函数参数 `a: &mut T` 复制时可能无任何 Ref 事实）。③ 例外（不误报）：闭包 env 构造 `env_tmp = (&mut C,){copy a}`（目标名 `tmp`，FnMut 捕获语义，编译器内部）与**胖引用构造** `aggregate &mut [T] { ptr, len }`（`ty` 为 `Ref{..}`，字段是指针+长度表示，不是用户别名）；`&mut` 胖引用直接复制仍由 ② 的 `Use` 拒绝。④ 删除不再使用的 `is_fat_dyn`。
> 改动：`crates/l-borrow/src/check.rs`（Use pass-through 统一 + `&mut` 复制拒绝 + 3 个辅助函数 `is_mut_ref_ty`/`is_bare_mut_ref`/`ty_contains_mut_ref` + 删 `is_fat_dyn`）；`crates/lanc/tests/checks.rs`（新 `ref_copy_borrow_propagation_run`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 399→400）；测试 1769→**1770**（bins 129、ignored 6、cargo-passed 1768、门预期 1770）；`checks` 400/1 ignored；诊断码 102 不变。

## 1. 行为（修复前后）
| 场景 | 修复前 | 修复后 |
|---|---|---|
| `let a: &String = &s; let b = a; s = string_from(..); string_len(b)` | exit 0（UAF） | **`E-BORROW-CONFLICT` 无法写入 `s`：它正被 `&s` 借用** |
| `let sl: &[i64] = &v; let sl2 = sl; vec_push(v,..); sl2[0]` | exit 0（悬垂） | `E-BORROW-CONFLICT` 无法写入 `v` |
| `let a: &E = &e; let b = a; e = E::A; match b` | exit 0 | `E-BORROW-CONFLICT` 无法写入 `e` |
| `let a: &mut Vec = &mut v; let b: &mut Vec = a` | exit 0（双独占别名） | **`E-BORROW-CONFLICT` `&mut` 引用不能直接复制** |
| `let m: &mut [i64] = &mut a; let b: &mut [i64] = m` | exit 0 | 同上（`Use` 拒绝） |
| `struct HM { r: &mut Vec<i64> }; let h = HM(a)` | exit 0（别名） | 同上（Aggregate 字段拒绝；目标具名局部） |
| 合法：`let b = a; 用b; s = ...`（b 最后一次使用之后） | OK | **OK**（NLL：事实随 b 最后使用释放） |
| 合法：`&mut *m` 重借用、`&*a` 共享、`&mut→&`（`let su: &Vec = mu`）、`&E` 复制后使用再重赋值、复制后未使用、结构体字段 `H(&vv)` 读后 push | OK | **OK**（正例 `--run` 28） |

## 2. 验证
- 新 `ref_copy_borrow_propagation_run`（`checks.rs`）：`--run` **28**（9 个合法场景：2+3+3+3+2+5+2+1+7）；负例 6：thin `&String` 复制后写、`&[i64]` 复制后 push、`&E` 复制后重赋值、`&mut Vec` 复制、`&mut [i64]` 复制、`HM(a)` → `E-BORROW-CONFLICT` 对应文案。
- 回归：`checks` **400 passed / 1 ignored**（全量 ~165s）；`borrow_soundness` 44 + `method_receiver` 7 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 7 + `for_borrow` 2 + `ref_container_borrow` 4 + `replace_swap` 4 + `l-borrow` 15+6 + `cli` 65 全过；`checks` 曾有 2 处既有测试误报（R12 `unsized_coercions_let_assign_match`、R14 `mut_ref_unsized_shared_reborrow`：`aggregate &mut [T] {ptr,const}` 被当作用户聚合）→ 加「跳过 `Ref` 类型聚合」后恢复；另修 `noalloc_indirect.man` 同名测试隔离缺陷（见上）。
- `evidence-counts -Update` → bins 129 / tests **1774** / ignored 6 / cargo-passed **1768** / 门预期 **1770**；`-CheckOnly` OK（31 处声明；B2-R30 399→400）。
- **全量门（含 QEMU 8/8）**：**尝试1** `11:42:31–11:44:56`（144.9s；exit 1；`l-borrow` mir_check `borrowing_a_field_and_writing_another_field_is_fine`：`let _ = r` 目标通配局部 `_` 被 `&mut` 复制拒绝误报）→ 跳过 `_`；**尝试2** `11:49:57–12:02:54`（777.3s；exit 1；`for_borrow` `for_borrow_reads_and_mutates_by_element_reference`：`for x in xs`（xs: `&mut` 参数）生成 `<for-iter>` 临时被误报）→ 跳过编译器内部名（`<for-*>` 等）；**尝试3** `12:04:23–12:19:39`（915.6s；exit 1；`ref_container_borrow` `refs_used_before_source_drop_are_allowed`：`Rm(&mut m)` 的聚合字段来自编译器 temp `_tmp` 被误报）→ 聚合字段仅拒「具名 `&mut` 局部」；**尝试4** `12:51:37–13:08:47`（1029.6s；exit 1；`replace_swap` `mem_replace_and_swap_reference_values`：`let oldm = mem_replace(..)` 返回值 temp→`oldm` 被误报）→ 源也为编译器内部名时跳过；期间**全量 `cargo test --no-fail-fast`** 另抓到**既有测试隔离缺陷**：`checks.rs` 两处 `source("noalloc_indirect.man")` 同名（共享 `%TEMP%\lanc-checks`）→ 并发偶发读错程序（`no_alloc_rejects_indirect_calls` 失败）；第二个改名 `noalloc_indirect_f.man`（731 个 source 名中唯一重复）；**尝试5（通过）** `2026-12-23 13:36:45–13:57:25`（1240.1s ≈20.7min；exit 0；**1770 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）；窗口（`12:51:37–13:57:25` 起至收集）：Lead/verify/repair/independent 多个 docs/verify 提交（C+2 冻结 E2=`be292d70`/源 F2b=`dee27428`；F-04 clean Win11 C+2 复测 PASS；repair 482/483/484；P8 收口；verify Fedora/C+1 clean VM 等；**`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动**）；R23 自身仅 `crates/l-borrow/src/check.rs` + `crates/lanc/tests/checks.rs`；门耗时偏长（20.7min）因并行 Fedora/Windows VM 等占 CPU；`gl-05-qemu-verify-2026-12-22.json` 由本轮门刷新；**最终 1770 = 门 1770 + 0**。
- CI/release：**R21（`dc73f6c2`）ci+release success；R22（`cb484e32`）ci success + release success**（dev-latest=R22）；**R23（`16ee179d`）ci success + release success**（dev-latest=R23）；候选 C=`b1d569b8` / C+1 E=`6881e9a3` / C+2 E2=`be292d70`（源 F2b=`dee27428`）由 Lead 冻结/归档（B5 不入；C+2 由 Lead/用户定）。

## 3. 边界/后续
- 仍开放（如实）：① **含 `&mut` 捕获的闭包值复制**（`let g = cf`，env 含 `&mut`；FnMut 多次调用本身依赖复制 env）未收紧——`closure` 的 Copy 语义与 &mut 独占未建模；② 聚合字段 `&mut` 复制仅在**目标具名局部**拒绝；临时（`consume(HM(a))`）仍允许（无跨调用别名；callee 不能返回引用）；③ 引用经函数实参传递（`read(a)`）不新建持有者（a 在调用期间活跃；`E-BORROW-ESCAPE` 禁止返回引用）；④ `&T` 复制进聚合/数组/Vec/字段/枚举载荷/Box 走既有 pass 臂；⑤ 引用复制经 `let b = a`（thin/fat/slice/str/&mut）已覆盖；经 `match`/闭包参数等其它复制路径未逐一列测；⑥ `is_fat_dyn` 删除（原只服务旧 carve-out）；⑦ 未做：Rust 式 `&mut` move 语义、两阶段借用、生命周期参数化。
- **踩坑**：① 共享引用复制传播会改变既有 NLL 结果——先跑全量 `checks`（本轮抓到 R12/R14 的胖引用聚合误报）；② **胖引用在 MIR 里是 `Aggregate { ty: &mut [T], fields:[ptr, const len] }`**（不是 `Rvalue::Ref`），字段 `ptr` 是 `&mut ...` 局部——按「聚合含 &mut」一刀切会误杀所有 `&mut` 切片重借用；③ 闭包 env 也是 `Aggregate (&mut C,){copy a}`，目标是 `tmp` 临时——必须跳过 `tmp`（区分用户具名聚合）；④ 早退 `facts.is_empty()` 之前做 `&mut` 复制扫描（函数参数无 Ref 事实）；⑤ `Rvalue::Use` 携带 `Place` 不是 `Operand`。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1770。
