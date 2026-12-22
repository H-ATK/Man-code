# GL-11c/GAP-03：`&Vec<T>` → `&[T]` / `&mut Vec<T>` → `&mut [T]` unsizing 强转（B5-R13，2026-12-23 凌晨）

> 性质：**GL-11c/GAP-03 主线增量**；B5 批第 13 轮（夜间 20 轮内）。承接 B5-R12（`&[T;N]`→`&[T]`/`&String`→`&str`/`&mut→&` 补齐 let/赋值/match）。本轮补齐最后一块 unsizing：**`&Vec<T>`→`&[T]`、`&mut Vec<T>`→`&mut [T]`**（`&mut Vec`→`&[T]` 共享借用也允许，与数组规则一致）。此前 `fn sum(s: &[i64])` 传 `&v` 报 `E-TYPE-MISMATCH`「实参需要 `&[i64]`，却得到 `&Vec<i64>`」；`let s: &[i64] = &v` 同。
> 改动：`crates/l-hir/src/hir.rs`（新 `HirExprKind::SliceFromVec { vec, ty, len_ty }`）；`crates/l-hir/src/check.rs`（`coerce_ref_array_to_slice` 更名 **`coerce_ref_to_slice`** 并同时识别 `Ref{Array}`/`Ref{Vec}`；新节点 infer 臂；全部原调用点随更名生效）；`crates/l-mir/src/lower.rs`（`SliceFromVec` 降级：`lower_place(vec)` + `Deref{Vec}` → `VecLen` 临时取 len → `Rvalue::VecSlice { base: Vec, start: 0, end: len }`；`walk_expr`/`scan_value` 加臂）；`crates/lanc/src/audit.rs`（walk 加臂）；`crates/lanc/tests/checks.rs`（新 `vec_slice_coercion_positions`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 391→392）；测试 1759→**1760**（bins 129、ignored 6、cargo-passed 1758、门预期 1760）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：实参 `sum(&v)`/`sum(&mut v)`（`&mut Vec`→`&[T]` 共享）/`bump(&mut v)`（`&mut [T]`）；方法实参 `w.add(&v)`；`let s: &[i64] = &v`；`let ms: &mut [i64] = &mut v`（写穿 Vec）；赋值 `ss = &a`（`ss: &[i64]`）；`match` 分支（期望 `&[i64]`）；与 `&[T;N]`→`&[T]` 相同位置/可变性规则（`&mut Vec`→`&[T]` 允许；`&Vec`→`&mut [T]` 拒）。
- **仍拒绝**（E-TYPE-MISMATCH）：元素类型不符（`&[i32]` 传 `&Vec<i64>`）；共享→可变（`let s: &mut [i64] = &v`）；`&Vec` 不转 `&str`；赋值/`match` 分支类型不符；`&mut [T]`→`&[T]` unsized 重借用仍拒（R4 边界）；`&Vec<T>`→`&[T]` 不用于 `for` 源（`for x in &v` 直接支持 Vec）；`v[..]` 全区间语法仍未支持（用 `&v` 强转或 `v[0..len]`）。
- 实现：`coerce_ref_to_slice`：want `&[T]`/`&mut [T]`；actual `Ref{Array{elem,len}}` → 原 `SliceFromArray`；actual `Ref{Vec(elem)}` → 新 `SliceFromVec`（`vec` 保留原 `&Vec`/`&mut Vec` 表达式；`ty`=目标；`len_ty`=usize）。lower：`SliceFromVec` 读 `vec.ty` 得 `Ref{Vec}` → `lower_place(vec)` 后 push `Deref{Vec}` 得 Vec 地点 → `VecLen` 取 len 到临时 → `VecSlice{base:Vec, start:0, end:len, mutable:want_mut}`（emit 复用既有 `@__man_vec_slice_{elem}` helper，边界检查 0≤0≤len≤len 恒真）；`mutable` 取目标引用可变性（`&mut Vec`→`&[T]` 为 false）。

## 2. 验证
- 新 `vec_slice_coercion_positions`（`checks.rs`）：`--run` **40** = 1+3+2+11+1+1+4+17（`let s=&v` s[0]；`sum2(&v2)`；`&mut v3` 写穿 2；`bump(&mut v4)` → 11；`ss=&a`；`match` 分支；`sum1(&mut v5)+s[0]`；`w.add(&v6)`）；负例 5：元素不符/共享→可变/`&Vec`→`&str`/赋值不符/分支不符 → `E-TYPE-MISMATCH` + 对应位置文案。
- 回归：`checks vec_slice_*` 2/2；`checks slice_*` 17/17（原 16 + 新 1）；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1764** / ignored 6 / cargo-passed **1758** / 门预期 **1760**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 02:30:31–02:42:06`（695.7s ≈11.6min；exit 0；**1760 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `7e0e9685`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1760 = 门 1760 + 0**。
- CI/release：R11（`86afea6e`）ci/release success；**R12（`7e0e9685`）ci success + release success**（dev-latest=R12 提交；C 仍 b1d569b8 归档）；**R13（`c5af9bd4`）ci success + release success**（dev-latest=R13 提交；C 仍 b1d569b8 归档）；R14 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- **（B5-R16 更新：R13 的 `SliceFromVec` 借用根漏洞已修——`&v`/`&mut v` 现直接以 `v` 为基，`let s: &[i64] = &v; vec_push(v,..)` 报 E-BORROW-CONFLICT；见 `gl-11c-vec-extend-and-slice-loan-2026-12-23.md`）**
- 未做：`&Vec<T>`→`&[T]` 在 `for`/内建实参（`vec_sort(&v)` 等）——内建参数若走 `coerce_ref_to_slice` 自动生效，未逐一测；`&mut Vec<T>`→`&mut [T]` 写穿冲突（借用检查按 `VecSlice mutable=true` 既有语义，未专门负例）；`v[..]` 全区间语法；`&mut [T]`→`&[T]` unsized reborrow；`if` 分支；元组/结构体字段；GAP-03 其余项（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`）仍开放；GL-11c 未关闭。
- 不声称 GL-11c/GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1760。
