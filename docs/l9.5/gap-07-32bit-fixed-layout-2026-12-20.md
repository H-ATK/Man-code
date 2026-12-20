# GAP-07 第十一刀 / GL-04d：32 位固定表示布局一致性——`String`/`Vec`/`HashMap`=24B/8、`str`/`&str`/`&[T]`/`UserSlice`=16B/8、`Cap`=8B(i64)，与 codegen LLVM 类型一致；修含这些字段的结构体/数组 32 位偏移错位

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R22；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」（**R22 结束先暂停**：用户 2026-12-20 约 21:3x「本轮结束后先暂停」→ R22 收口后暂停自动下一轮，R23 待用户恢复）；D90 已批（全部功能不后置）；D91（layout/codegen 轮 → 全量门 + 完整 conformance；门中修复 AI 只读/待命）。
> 前置：R15/R16（32 位 cap helper 链接、切片胖指针 Aggregate 16B 槽修复）、R27（UserPtr/UserSlice）、R34（Cap 句柄 i64）、R36/R38（HashMap）；`l-types` 布局 + `l-codegen-llvm`（`llvm_ty`/debug 类型）。
> 诊断码仍 **102**；内建名仍 **32** 行；无新诊断码/新内建。

## 1. 背景（R22 前）

GAP-07 仍列「32 位 `String`/`Vec`/`HashMap`/含胖字段聚合」。根因是 **32 位布局与 codegen LLVM 表示不一致**：

| 类型 | 旧 32 位布局（`layout_of`） | codegen LLVM 类型 | 后果 |
|---|---|---|---|
| `String` / `Vec<T>` / `HashMap` | `3*ptr` = **12B**，align 4 | `{ i8*/ptr, i64, i64 }` = **24B**，align 8 | 局部 alloca 用 24B typed；含这些字段的 struct/array 字段偏移按 12B 算 → 字段重叠/越界；`size_of` 报 12；drop/len/cap 读写越界 |
| `str` / `&str` / `&[T]` / `UserSlice` | `2*ptr` = **8B**，align 4 | `{ i8*, i64 }` = **16B**，align 8 | R16 把切片临时槽改成 16B typed（修了越界读），但布局仍 8B → 结构体里的 `&str`/`&[T]` 字段偏移错位；`size_of` 报 8 |
| `Cap<T>`（句柄） | `ptr` = **4B**，align 4 | `i64`（`load i64`/`@__man_cap_revoke(i64)`） | 32 位 drop glue `load i64` 读 4B alloca → OOB；含 Cap 字段的 struct/array 偏移错位；`size_of` 报 4 |
| `&dyn Trait` / `&dyn Fn` / `TraitObject` / `DynFnObject` | `2*ptr` = 8B，align 4 | `{ ptr, ptr }` = 8B | **已一致**（不改） |
| `Box<T>` / `UserPtr<T>` / `Fn` / `Ptr` | `ptr` 4B | `ptr` | 已一致（不改） |
| `Closure` | `ptr + env`（32 位 env 偏移 4+对齐） | `{ ptr, env }` | 已一致（不改） |

- `size_of::<String>()`/`offset_of(P, v)` 在 32 位上直接暴露错误（12 / 错位）；`debug` 类型大小也按 `3*ptr`/`2*ptr` 报（DWARF 与真实不符）。
- 与 R16 的关系：R16 修的是**临时槽**（Aggregate 胖指针用 16B typed 槽）；本 R22 修的是**布局本身**（结构体/数组/`size_of`），两者叠加才完整。

## 2. R22 修复（`crates/l-types/src/lib.rs` + `l-codegen-llvm/src/emit.rs`）

- `layout_of` 固定表示（**不随目标位宽缩**；与 LLVM 类型逐字段一致）：
  - `String`/`Vec<T>`/`HashMap` → **24B / align 8**（`ptr@0`（32 位 4B+4B 填充）、`i64 len@8`、`i64 cap@16`；LLVM `{ i8*/ptr, i64, i64 }`）。
  - `Str` → **16B / align 8**；`Slice(_)` → **16B / align 8**；`Ref{Slice|Str}` → **16B / align 8**；`UserSlice(_)` → **16B / align 8**（LLVM `{ i8*, i64 }`：`ptr@0`、`i64 len@8`）。
  - `Cap(_)` → **8B / align 8**（i64 句柄：slot/epoch；LLVM `i64`）。
  - 保持：`Ref{TraitObject|DynFnObject}`/`TraitObject`/`DynFnObject` = `2*ptr`（`{ ptr, ptr }`）；`Box`/`UserPtr`/`Fn`/`Ptr` = `ptr`；`Closure` = `ptr + env`；`Atomic`/`Int`/`Float`/`Bool`/`Char` 按位宽。
- debug 类型大小（`emit.rs` `debug_type_name`）：`String`/`Vec` 24、`Str`/`&str`/`&[T]` 16（不再 `3*ptr`/`2*ptr`）→ DWARF 与布局一致（`-g`）。
- `l-types/tests/layout.rs`：`cap_width_follows_target`（断言 32 位 Cap=4）→ **`cap_handle_is_fixed_i64_on_all_targets`**（32/64 均 8B/8，理由写入注释）。
- **语义/稳定性说明（D81）**：这是**修正 32 位错误表示**，不是静默改 ABI：64 位布局不变；32 位上这些类型此前与 codegen 不一致（用即错位/UB），`size_of` 也错；修复后 32 位与 64 位内部表示一致（`String` 24、`&str` 16、`Cap` 8；32 位 ptr 字段 4B + 填充）。Man 内部表示，不承诺与 C ABI 兼容；若未来 32 位 hosted/C ABI 需要紧凑表示另立 ABI 版本（记录在 22/GAP-07）。
- **未改**：`l-mir`/checker/move/borrow/Cap 表/GC 等语义；helper 签名本就是 i64（`__man_string_*`/`__man_vec_*`/`__man_hashmap_*`/`__man_cap_*`）→ 与固定布局一致。

## 3. 测试（`crates/lanc/tests/target32_layout.rs` 3 项 + `l-types` 更新）

1. `riscv32_qemu_fat_fields_and_fixed_sizes_are_consistent`（QEMU riscv32，五档 `-O0/-O1/-O2/-O3/-Os`）：
   - `size_of`: `String`=24、`Vec<i64>`=24、`HashMap<i64,i64>`=24、`&str`=16、`&[i64]`=16、`UserSlice<u8>`=16、`Cap<Mmio<u8>>`=8；`offset_of(F,n)`=16、`offset_of(F,sl)`=24（`struct F { r: &str, n: i64, sl: &[i64] }` = 16+8+16 对齐=40）；
   - `F("xy", 5, &arr)` 构造 + `str_eq`/`f.n`/`f.sl[2]`/`f.sl[0]`/`let r2: &[i64] = f.sl; r2[1]` 全过 → 串口 `'A'`；失败 `'F'+码`；panic `'P'`；五档各跑一次。
   - **证据**：32 位胖字段结构体（16B 胖指针字段）在 32 位运行时读写/切片索引正确（修复前布局 8B → 字段错位）。
2. `riscv32_ir_container_and_fat_slots_have_fixed_repr`（riscv32 `--emit-ir -O0`）：
   - `alloca { i8*, i64, i64 }, align 8`（String 局部 24B）、`alloca { ptr, i64, i64 }, align 8`（Vec/HashMap 局部 24B）、`alloca i8, i64 56, align 8`（`P { s: String, v: Vec<i64>, k: i64 }` = 24+24+8 聚合槽）、字段 GEP 偏移 `i64 24` / `i64 48`、`store { i8*, i64, i64 }` / `store { ptr, i64, i64 }`；且**不再**出现 `alloca i8, i64 12, align 4`/`i64 36, align 4`（旧 12B 布局）。
3. `host_fixed_layout_sizes_offsets_and_container_fields_run`（64 位宿主 `--run`）：同一组 `size_of`/`offset_of`（P: 24/48；F: 16/24）+ `P`（String/Vec/i64 字段）push/len/index + `HashMap` insert/get/len + `F` reads → exit 0。
- `l-types`：`cap_handle_is_fixed_i64_on_all_targets` 更新后 37 layout 测试全过（另 `pointer_width_follows_target`/`usize_is_pointer_width` 仍覆盖 32 位指针宽 4/`usize` 4）。
- 定向回归：`cargo test -p l-codegen-llvm -p l-mir -p l-hir`、`l-frontend`/`l-types` 全过；`lanc`：`target32_layout` 3、`user_addr_limit_32`（QEMU 5 档切片/字节/Cap）、`hashmap` 4、`box_heap` 5、`box_field_move` 2、`enum_drop` 3、`closure_owned_capture` 3、`ref_container_borrow` 2、`array_init` 2、`init_flow` 5、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`field_moves` 3、`for_borrow` 2、`foreach_ownership` 3、`user_ptr` 3、`user_range` 2、`user_copy` 3、`user_rw_checked` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`move_borrow` 2、`move_out_of_ref` 2、`audit_cap` 2、`cap_lifecycle` 3、`real_bench` 4 全过。

## 4. 回归、precheck、门、P-51、提交（回填）

- 测试数：R21 1652 + `target32_layout` 3 = **1655**；诊断码 **102**。
- **precheck 1（2026-12-20 21:22:49–21:28:39，≈350s；开跑 HEAD `5db885a`（R21 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R22）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **73 行 / 950 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`target32_layout` 3、`user_addr_limit_32` 3、`init_flow` 5、`real_bench` 4、`hashmap` 4、`box_heap` 5、`box_field_move` 2、`enum_drop` 3、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`field_moves` 3、`for_borrow` 2、`foreach_ownership` 3、`user_ptr` 3、`user_range` 2、`user_copy` 3、`user_rw_checked` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`audit_cap` 2、`cap_lifecycle` 3、`cli` 64、`test_cmd` 26 等；未含 `conformance` 15 → 比 R21 precheck 72 行/947 多 1 行/3 项）。
- **官方门尝试 1 通过（2026-12-20 21:28:39–21:43:03，≈864.3s；开跑 HEAD `5db885a`（R21 收口；树含 R22 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1655 passed / 0 failed / 6 ignored / 140 行 / 864.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整）、**`target32_layout` 3**、`init_flow` 5、`real_bench` 4、`grammar_contract` 5（l-frontend）、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`field_moves` 3、`array_init` 2、`for_borrow` 2、`foreach_ownership` 3、`box_field_move` 2、`box_heap` 5、`user_ptr` 3、`user_addr_limit_32` 3、`hashmap` 4、`audit_cap` 2、`cap_lifecycle` 3 等。**P-51**：窗内无提交（修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树；R22 改动全在门快照工作树内）→ **最终 1655 = 门 1655 + 0**（R21 1652 + `target32_layout` 3）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 864.3s（较 R21 884s 短）；一次通过。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R22 改动在门快照工作树内）；见上。
- 最终：**1655 = 门 1655 + 0**；**CI**：R21 `5db885a` ci success + release success；修复 AI 423–462 已收尾；**R22 推送后 pending（R23 回填）**；**提交**：**`1fb0a8e`**（10 文件 +443/−55：`l-types/src/lib.rs`、`l-types/tests/layout.rs`、`l-codegen-llvm/src/emit.rs`（debug 大小）、`target32_layout.rs`、R22 证据、P-79、17/22/三环、21 §312）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 5. 边界（如实）与后续

- **32 位 `String`/`Vec`/`HashMap` 的 QEMU 运行期未做**：freestanding kernel-only 镜像无 `malloc/free/realloc`（链接 `undefined symbol: malloc`）→ 它们的 32 位正确性目前由 **riscv32 IR（24B 槽/56B 聚合/偏移 24/48）+ 64 位宿主运行期（同一固定布局）** 覆盖；**32 位堆分配器/32 位 hosted 运行**仍缺（GL-08/32 位宿主）。
- **32 位胖字段结构体 + 切片** 已 QEMU 五档运行；`UserSlice`/`Cap` size 已验；Cap 操作 32 位运行由 `user_addr_limit_32` 覆盖（本轮布局 8B 后仍过）。
- `size_of`/`offset_of` 在 32 位上数值变为固定表示（String 24、&str 16、Cap 8）——这是内部表示；文档/用户若依赖旧 12/8/4 属错误值，需更新（GAP-07 记录）。
- 仍缺（D90 全部 1.0 必做）：GAP-07：页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、`cap_revoke_all(domain)`、32 位低地址用户内存（未映射）、32 位堆/宿主运行、跨包域/链接分节、syscall 边界；GAP-03（字段级运行时 drop 标志、FnMut/FnOnce、动态下标元素移出/部分 move、`*r` 引用 T、自定义迭代器/`while let`、`&mut` 引用写非 Copy 字段、元组源语法、混合路径（R21 评审 R22 首候选未做——本轮改做 32 位布局）、OQ-U-07/08/09、线程/锁/SMP/litmus）；GAP-25（Linux 宿主原生全量、conformance-report 重生成、自动计数脚本、parser 形式等价、更大真实负载/多机/RSS、release 编译器基准、H3/连续夜间）；GL-11c 剩余；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-07 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。
