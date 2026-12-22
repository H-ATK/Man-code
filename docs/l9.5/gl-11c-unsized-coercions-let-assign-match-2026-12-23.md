# GAP-03/GL-11c：unsized/重借用隐式强转补齐到 `let`/赋值/`match` 分支（B5-R12，2026-12-23 凌晨）

> 性质：**GAP-03（P0）/GL-11c 主线增量**；B5 批第 12 轮（夜间 20 轮内）。此前 `&[T;N]`→`&[T]`、`&String`→`&str`、`&mut T`→`&T` 三套强转只在**实参/方法实参/数组字面量**（及部分内建实参）生效；`let s: &[i64] = &a` 报 E-TYPE-MISMATCH「`s` 的初始值需要 `&[i64]`，却得到 `&[i64; 2]`」，赋值 `s = &a` 同；`match c { true => &a, _ => &b }` 在期望 `&[i64]` 下报「match 分支的返回值需要 `&[i64]`」。本轮把三套强转补到 **`let`、赋值、`match` 分支**（与实参位置一致）。
> 改动：`crates/l-hir/src/check.rs`（`HirStmt::Let`：`coerce_ref_array_to_slice`/`coerce_ref_string_to_str`/`coerce_mut_ref_to_shared` 三连；`HirStmt::Assign` 同；Match 臂体 infer 后按 `result_ty.or(expected)` 三连；仅 checker 改写 HIR 为既有 `SliceFromArray`/`StrFromString`/`&*` 节点，lowering **未改**）；`crates/lanc/tests/checks.rs`（新 `unsized_coercions_let_assign_match`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 390→391）；测试 1758→**1759**（bins 129、ignored 6、cargo-passed 1757、门预期 1759）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许（let）**：`let s: &[i64] = &a`（`a: [i64;2]`）、`let t: &str = &x`（`x: String`）、`let s: &mut [i64] = &mut a`、`let t: &mut str = &mut x`；`let s: &[i64] = m`（`m` 为 `match` 返回的 `&[i64;2]` → 整体强转）。
- **允许（赋值）**：`s = &a`、`t = &x`（`s: &[i64]`、`t: &str`）、字段/下标等同一 Assign 路径。
- **允许（match 分支）**：`let s: &[i64] = match c { true => &a, _ => &b }`、`let t: &str = match c { true => &x, _ => &y }`（期望类型已知时逐分支强转）；无期望的 `let m = match c { true => &a, _ => &b }` 仍得 `&[i64;2]`（之后 `let s: &[i64] = m` 可整体强转）。
- **仍拒绝**（E-TYPE-MISMATCH）：元素类型不符（`let s: &[i32] = &a`）；共享→可变（`let s: &mut [i64] = &a`）；`&String` 不转 `&[T]`（`let t: &str = &v`，`v: Vec<i64>`）；`s = &x`（`&[i64]` 赋 `&String`）；`match` 分支类型不符（`&[i64]` 期望下 `_ => &x`）；`if` 作为子表达式仍不支持（`let x = if ...` 解析错，既有语法）；返回引用仍 `E-BORROW-ESCAPE`（v1 无生命周期）。
- 实现：三套 helper 均只改写 HIR（`SliceFromArray{array,len,ty,len_ty}` / `StrFromString` / `Unary{Ref,Unary{Deref}}`），lowering/borrow/move/emit 复用既有路径；`actual`/`value_ty`/`body_ty` 强转成功后置为目标类型。

## 2. 验证
- 新 `unsized_coercions_let_assign_match`（`checks.rs`）：`--run` **20** = 3+1+2+1+1+1+1+9+1（`let &[i64]=&a`；`let &str=&x`；`ms=&a`；`ts=&x`；`match` 期望 `&[i64]`；`let m = match` 后 `let s: &[i64] = m`；`match` 期望 `&str`；`&mut [i64]=&mut a` 写穿 9；`&mut str=&mut x`）；负例 5：元素不符/共享→可变/String→slice/赋值不符/match 分支不符 → `E-TYPE-MISMATCH` + 对应位置文案。
- 回归：`checks unsized_*` 1/1；`checks slice_*` 16/16；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1763** / ignored 6 / cargo-passed **1757** / 门预期 **1759**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 02:08:44–02:20:01`（676.8s ≈11.3min；exit 0；**1759 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `86afea6e`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1759 = 门 1759 + 0**。
- CI/release：R10（`dfca3d84`）ci/release success；**R11（`86afea6e`）ci success + release success**（dev-latest=R11 提交；C 仍 b1d569b8 归档）；**R12（`7e0e9685`）ci success + release success**（dev-latest=R12 提交；C 仍 b1d569b8 归档）；R13 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：`if` 分支强转（`if` 非子表达式）；`while` 条件；`return` 位置强转（返回引用被 `E-BORROW-ESCAPE` 拒，非引用强转无意义）；元组/结构体字段字面量逐字段强转（数组字面量已有）；`&Vec<T>`→`&[T]` 不隐式（用 `&v[..]`/`&v` 需显式？）——未做；`&[T;N]`→`&[T]` 作为 `for` 源/内建实参已有路径未动；`&mut [T]`→`&[T]` 的 unsized 重借用仍拒（R4 边界：胖指针长度；显式 `as`/`&a` 可用）；GAP-03 其余项（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`）仍开放；GL-11c 未关闭。
- 不声称 GAP-03/GL-11c 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1759。
