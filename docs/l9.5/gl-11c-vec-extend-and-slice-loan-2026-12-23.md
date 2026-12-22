# GL-11c/GAP-03：`vec_extend(v, &[T])` 批量追加 + 修 R13 切片视图借用根（B5-R16，2026-12-23 凌晨）

> 性质：**GL-11c（std）/GAP-03（P0）主线增量**；B5 批第 16 轮（夜间 20 轮内）。两件事：
> ① **`vec_extend(v, xs)`**（`xs: &[T]`；`&[..]` 数组字面量/`&arr`/`&Vec`/`&mut Vec`/切片视图/空 Vec 经 `coerce_ref_to_slice` 强转）；元素须 Copy/纯数据（逐个 push 复制；增长/析构/panic 与 `vec_push` 完全一致）；自扩展 `vec_extend(v, &v)`（含跨容量增长）由 helper **源指针重定位**保证安全（= 先快照再追加）；别名自扩展 `let s: &[i64] = &v; vec_extend(v, s)` 仍 `E-BORROW-CONFLICT`。
> ② **修 R13 漏洞**：`&Vec<T>`→`&[T]` 强转原先把 `&v` 降成临时 `&Vec` 再 `Deref` → `VecSlice` 借用事实根 = 临时引用（语句末释放）→ `let s: &[i64] = &v; vec_push(v, ..)` **漏报**（扩容后 `s` 悬垂）；现 `&v`/`&mut v`（Unary Ref/RefMut）**直接以 `v` 为基** → 事实根 = `v`、持有者 = 切片目标 → 写/读冲突按 NLL 正确报；`r: &Vec`/`&mut Vec` 局部走旧路径（根 = `r`，与显式 `&r[a..b]` 一致）。
> 改动：`crates/l-hir/src/hir.rs`（`VecBuiltin::Extend`）；`crates/l-hir/src/resolve.rs`（`vec_extend`）；`crates/l-hir/src/check.rs`（Extend 臂：目标 Vec 可变地点、元素 Copy/纯数据、源 `&[T]` 强转/校验）；`crates/l-mir/src/mir.rs`（`Rvalue::VecExtend { vec, src, elem, ret }`）；`crates/l-mir/src/lower.rs`（Extend 降级；**SliceFromVec 直接以 `v` 为基**）；`crates/l-codegen-llvm/src/emit.rs`（`extends` 收集 + `@__man_vec_extend_{elem}`（增长 + 旧元素复制 + 源指针重定位 + 循环 push helper）；push helper union；Rvalue arm）；`crates/l-borrow/src/{check,move_check}.rs`（写 `vec` + 读 `src`；引用元素事实）；`crates/l-mir/src/{verify,dce,print}.rs`；`crates/lanc/tests/checks.rs`（新 `vec_extend_copy_runs_and_borrows`、`vec_slice_view_borrow_loans`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 394→396）；测试 1762→**1764**（bins 129、ignored 6、cargo-passed 1762、门预期 1764）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许（vec_extend）**：`vec_extend(v, &[1i64, 2i64])`、`vec_extend(v, &a)`（数组）、`vec_extend(v, &v2)`（Vec）、`vec_extend(v, &mut v3)`（&mut Vec→&[T] 共享）、`vec_extend(v, s)`（`s: &[i64]` 切片视图）、`vec_extend(v, &e)`（空 Vec）；自扩展 `vec_extend(v, &v)` 允许且安全（含增长：helper 先复制旧元素到新缓冲、源指针按偏移重定位 → 快照语义）；纯数据 `Vec<P>` 自扩展同。
- **允许（切片视图借用，修 R13）**：`let s: &[i64] = &v;` 后，`vec_push(v, ..)`/`vec_set(v, ..)` 等写 `v` → `E-BORROW-CONFLICT`（`v` 正被 `&v` 借用）；`let ms: &mut [i64] = &mut v` 期间写/读 `v` 冲突；NLL 释放后（`s` 最后一次使用后）可写/读；`r: &Vec` 局部 → `&[T]` 可用。
- **仍拒绝**：`vec_extend` 非 Copy 元素（`Vec<String>` 等 `E-UNSUPPORTED`「只支持 Copy/纯数据元素」）；不可变目标（`E-TYPE-MISMATCH`「第一参必须是可变地点」）；元数（`E-CALL-ARITY`）；源类型不符（`E-TYPE-MISMATCH`「vec_extend 的源切片」）；别名自扩展（`E-BORROW-CONFLICT`）；`&mut Vec` 作源且目标同 Vec 的别名（同上：s/ms 持有借用即冲突）。
- 实现：extend helper IR（每元素）：
  - 读 len/cap；`newlen=len+n`；若 `newlen>cap` → `gcap = max(4, cap*2)` 循环翻倍直到 `≥ newlen` → `malloc(gcap*size)`（失败 `l.panic`）→ 若 `len>0` `llvm.memcpy` 旧元素到新缓冲 → **源指针重定位**：`data ∈ [oldp, oldp+len*size)` 则 `data2 = buf + (data-oldp)` 否则 `data` → `free(oldp)` → 写回 `v.ptr/v.cap`；不增长则 `data2=data`。
  - 循环 `i in 0..n`：`load data2+i*size` → `call @__man_vec_push_{elem}`（已预扩容 ≥ len+n → 不再增长）；读/写不重叠（源区间 ≤ len，写入位置 len..len+n）。
  - push helper 复用：`extends` 里的 elem 并入 `pushes`（增长/析构/panic 语义与 `vec_push` 一致）。
- 借用：`VecExtend` 写 `v`（`check_write_place`）+ 读 `src`（`check_read_operand`）；`VecSlice`（SliceFromVec 降级）登记 root=`v` 的共享/可变事实（持有者=赋值目标）→ 见上。

## 2. 验证
- 新 `vec_extend_copy_runs_and_borrows`（`checks.rs`）：`--run` **28**（sum 20 + n 4 + ps[3].y 4）——`&[..]`/`&a`/自扩展（cap4→8 增长重定位）→ sum 20；`Vec<P>` 自扩展 n=4、`ps[3].y=4`；负例 5：非 Copy/不可变/元数/源类型/别名自扩展 `E-BORROW-CONFLICT`。
- 新 `vec_slice_view_borrow_loans`（`checks.rs`）：`--run` **9**（1+7+1）——NLL 释放后写/读允许；负例 4：`&v` 视图后 `vec_push`/`vec_set`、`&mut v` 视图期间 `vec_push`/`vec_get` → 全 `E-BORROW-CONFLICT` + `v`。
- 回归：`checks vec_*` 32/32（含 R13/R14 切片测试在借用修复后仍过）；`checks slice_*` 18/18；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1768** / ignored 6 / cargo-passed **1762** / 门预期 **1764**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 03:21:56–03:33:11`（674.9s ≈11.2min；exit 0；**1764 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `dfb05d06`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1764 = 门 1764 + 0**。
- CI/release：R14（`fdbc690a`）ci/release success；**R15（`dfb05d06`）ci success + release success**（dev-latest=R15 提交；C 仍 b1d569b8 归档）；R16 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：非 Copy/owned 元素 `vec_extend`（需 clone/Drop 逐元素语义；现 `E-UNSUPPORTED`）；`vec_extend` 的 `&Box<Vec<T>>`/`&Vec` 局部源（`r: &Vec`）经 `coerce_ref_to_slice`→SliceFromVec 直接不认 Box；`vec_concat`（返回新 Vec）；`Vec::extend` 迭代器；自扩展“先快照再追加”与 Rust 借用规则不同（Rust 拒；Man 在此允许且内存安全，语义已在文档/测试钉住）；`r: &Vec` 局部的切片视图借用根 = `r`（与显式 `&r[a..b]` 一致；`v` 写与 `s` 别名经 `r` 的传递借用仍属 R13 既有边界）；GAP-03 其余项（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`）仍开放；GL-11c 未关闭。
- 不声称 GL-11c/GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1764。
