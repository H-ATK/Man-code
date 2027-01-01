# Archive — 12-代码生成、ABI、目标与引导.md

> 来源：`设计文档/12-代码生成、ABI、目标与引导.md`（D508 token 瘦身；原文未改，仅移出正文）
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/12-代码生成、ABI、目标与引导.md`
> 说明：以下为移出的非规范/历史/证据/实现状态内容；正文保留指针。当前口径见 19 D505/D507/D508。

---

## 归档段：原 §12.6–§12.10 及决策回写（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 归档

## 12.6 实现落点

### 12.6.1 `crates/l-codegen-llvm/`

| 文件 | 项 | 作用 | 状态 |
|---|---|---|---|
| `src/lib.rs` | `pub mod emit; pub mod ty;` + re-export | 对外只暴露 `emit_module{,_opts}`、`CodegenOptions`、`llvm_ty`、`llvm_typedefs`、`returns_void` | ✅ |
| `src/ty.rs` | `llvm_ty(types, ty) -> String` | **唯一**类型映射（§12.4.1） | ✅ |
| `src/ty.rs` | `returns_void(types, ty)` | `Unit`/`Never` 判定（返回位置写 `void`、字段不 alloca） | ✅ |
| `src/ty.rs` | `llvm_typedefs(types) -> Vec<String>` | 模块头部的 `%struct.*`/`%enum.*` 定义 | ✅ |
| `src/emit.rs` | `CodegenOptions { loop_vec_width: u32 }` | 唯一的代码生成旋钮（**默认 4**；`0` 显式关） | ✅ |
| `src/emit.rs` | `emit_module` / `emit_module_opts` | 模块骨架：datalayout/triple、`llvm.memcpy` 声明、`l.panic` 声明、typedef、全局、`@llvm.used`、`_start` 桩、`<name>_isr` 桩、逐函数 | ✅ |
| `src/emit.rs` | `struct FnCtx<'a>` | 函数级状态：`types`、`f`、`out: String`、`next_tmp`、`slots`、`loop_vec_width`、`meta_defs`、`next_meta` | ✅ |
| `src/emit.rs` | `FnCtx::tmp()` / `place_addr()` / `place_ty()` | SSA 临时名、字节 GEP 链、place 末尾类型 | ✅ |
| `src/emit.rs` | `emit_fn` | `define` 头、`alloca`（含对齐）、参数 store、入口 `br`、逐块发射 | ✅ |
| `src/emit.rs` | `emit_stmt` / `emit_rvalue` / `emit_operand` / `emit_term` | §12.4.2 的三个 `match` | ✅ |
| `src/emit.rs` | `param_attrs` / `fn_params` / `fn_ret` / `mangle` / `is_aggregate` | ABI 与命名（§12.4.3） | ✅ |
| `src/emit.rs` | `has_error_code` / `float_const` / `int_const` / `int_bits` / `find_ty` | 桩/常量/宽度的辅助 | 🟡 见 §12.2.3 |
| `tests/ty.rs` | 14 条 | 类型映射 + 与 `layout_of` 交叉验证 + `llvm-as` | ✅ |
| `tests/emit.rs` | 13 条 | 端到端 IR + `llvm-as` | ✅ |

**未来要加的模块（⬜，对应 §12.9）**：

| 模块 | 职责 | 迁 LLVM-C 时是否保留 |
|---|---|---|
| `target.rs` | `TargetSpec` 结构、triple 白名单、从 LLVM 取 data layout/CPU/features | 保留（只是数据来源变） |
| `abi.rs` | 调用约定选择、`extern "C"`/`repr(C)` 校验、`sret`/`byval` 的显式规则 | 保留 |
| `debug.rs` | `-g` 的 DI 节点生成（**行表现已在 `emit.rs` 内实现**；本模块是拆分建议） | 保留（文本 IR 已能做行表） |
| `verify.rs` | 发 IR 之前的结构自检（每个函数有终结符、每个 `%t` 只定义一次） | 保留 |

### 12.6.2 `crates/lanc/`

| 文件/项 | 作用 | 状态 |
|---|---|---|
| `main.rs::linker_script(base)` | 内核链接脚本：`ENTRY(_start)`、`/DISCARD/ .eh_frame`、`__bss_start/__stack_*/__bss_end`、两条 `ASSERT` | ✅ |
| `main.rs::DATALAYOUT` | 硬编码 x86_64 SysV data layout | 🟡 P1-2 / GAP-16 |
| `main.rs::target_of(triple)` | 按 triple 前缀给 `Target { pointer_bits }` | 🟡 启发式 |
| `main.rs::host_triple()` | 宿主 triple（Windows/macOS/Linux） | ✅ |
| `main.rs::main` | 参数解析、互斥校验、管线编排（parse→resolve→check→lower→verify→borrow→dce→verify→codegen→产物） | ✅ |
| `main.rs::needs_panic_handler(mir)` | 是否存在 `Statement::Panic` | ✅ |
| `main.rs::find_tool(name)` | PATH 查找 + Windows `.exe` | ✅ |
| `image.rs::LOADER_ASM` / `LOADER_LD` | `include_str!` 的引导器与链接脚本 | ✅ |
| `image.rs::loader_base(ld)` | 从 `loader.ld` 读内核基址（`.kernel` 前最近的 `. = 0x…;`） | ✅ + 3 条单测 |
| `image.rs::build(ir, triple, opt, out)` | 四步流水线（§12.3.7-b） | ✅ |
| `image.rs::run(cmd, what)` | 工具执行 + stderr 原样带回 | ✅ |

### 12.6.3 `boot/`

| 文件 | 关键内容 | 状态 |
|---|---|---|
| `boot/loader.s` | multiboot1 头、GDT、页表、长模式、`jmp *_kernel_blob`、`.incbin` | ✅ |
| `boot/loader.ld` | `. = 0x100000`（加载器）→ `. = 0x200000; .kernel` | ✅ 基址唯一来源 |
| `boot/kernel64.man` | `#[entry] fn _start()` + `uart_put()` + `asm!` 写 `M` | ✅ |

### 12.6.4 算法伪代码（发射一个函数）

```text
emit_fn(f):
  head ← "define <ret> @<sym>(<params>)<naked> {"
  for local in f.locals:
      slots[i] ← "%a{i}"
      if not returns_void(local.ty):
          head += "  %a{i} = alloca <llvm_ty>, align <layout_of.align>"
  for p in f.params: head += "  store <ty> %p{i}, ptr %a{i}"
  if f.is_entry or f.locals not empty: head += "  br label %bb0"
  for (bi, block) in f.blocks:
      body += "bb{bi}:"
      for stmt in block.stmts: emit_stmt(stmt)
      emit_term(bi, block.terminator)        # 每个块恰好一个终结符
  return head + body + "}"
```

---

## 12.7 测试与验收

> 后端测试分四层：**IR 形状**（字符串断言）→ **IR 合法**（`llvm-as`）→ **产物结构**（`readelf`/`nm`）→ **真跑**（宿主/QEMU 串口）。
> 只有第 1 层不算完成；**没有 `llvm-as` 通过 + 真跑对，不算做完**（`docs/l4/llvm-design.md` §1）。

### 12.7.1 类型映射测试（`crates/l-codegen-llvm/tests/ty.rs`，14 条）

| 测试 | 断言 |
|---|---|
| `integer_widths_match` | `i8/i16/i32/i64/u8/u32/u64` → 对应 `iN`，**不提升** |
| `bool_is_i8_not_i1` | `bool` → `i8`，且 `layout_of(bool).size == 1` |
| `char_is_i32` | `char` → `i32` |
| `floats_map_by_width` | `f32`→`float`、`f64`→`double` |
| `pointers_are_opaque` | `*T`/`&T`/`Cap<T>` 全是 `ptr` |
| `unit_and_never_are_void` | `()`/`!` → `void` |
| `arrays_keep_length_and_element` | `[u8;16]` → `[16 x i8]` |
| `tuples_become_literal_structs` | `(u8,i64)` → `{ i8, i64 }` |
| `structs_are_named` | `%struct.<id>` |
| `typedefs_are_emitted_for_structs` | 模块头部有定义 |
| `llvm_width_agrees_with_layout` | 标量文本宽度 == `layout_of.size`（**交叉验证**） |
| `typedefs_pass_llvm_as` | 类型定义过 `llvm-as`（没装则跳过） |
| `no_typedefs_when_no_nominal_types` | 空表不产定义 |
| `all_interned_types_map_without_panic` | 遍历 `0..len` 不 panic |

### 12.7.2 端到端 IR 测试（`crates/l-codegen-llvm/tests/emit.rs`，13 条）

| 测试 | 断言 |
|---|---|
| `simple_add_function` | 基本 `define`/`add`/`ret` + `llvm-as` |
| `every_block_gets_a_label_and_terminator` | 每块 `bbN:` 且有终结符 |
| `comparisons_pick_signed_or_unsigned` | `slt` vs `ult` |
| `division_and_shift_pick_by_signedness` | `sdiv/udiv`、`ashr/lshr` |
| `field_access_uses_byte_offsets_and_no_inbounds` | 字节 GEP、**无 `inbounds`** |
| `cast_truncates_and_extends` | `trunc`/`sext`/`zext` |
| `while_loop_generates_a_back_edge` | 回边 `br` |
| `match_generates_a_switch` | `switch` |
| `entry_function_keeps_its_raw_name` | entry 的符号规则 |
| `struct_typedefs_are_emitted` | `%struct.*` 出现 |
| `repeat_array_literal_is_copied_not_pointer_stored` | **P0 回归**：整体 load/store，不是 `store ptr` |
| `loop_hint_is_off_by_default` | 默认不发 `!llvm.loop` |
| `loop_hint_is_emitted_for_simple_loops` | 显式宽度时挂元数据 |

### 12.7.3 驱动/产物测试

**`crates/lanc/tests/cli.rs`（11 条）**：`emit_ir_produces_llvm_ir`、`emit_mir_produces_text`、`program_runs_and_returns_exit_code`、`arithmetic_is_evaluated_at_runtime`、`errors_go_to_stderr_and_exit_nonzero`、`borrow_error_blocks_compilation`、`freestanding_produces_an_executable_elf`、`entry_point_is_the_start_symbol`、`freestanding_has_no_dynamic_linking`、`freestanding_has_text_section`、`inline_asm_reaches_the_binary`。

**`crates/lanc/tests/boot.rs`（9 条）**：`boot_image_runs_the_man_kernel_in_long_mode`（QEMU `BLM`）、`boot_image_is_elf32_with_the_kernel_at_the_loader_base`、`loader_entry_stays_in_the_first_page`、`boot_image_defaults_to_the_source_stem`、`boot_image_requires_an_entry_function`、`boot_image_rejects_flags_that_would_split_the_two_halves`、`emit_modes_are_not_constrained_by_the_image_rules`、`freestanding_defaults_to_a_bootable_image`、`kernel_only_produces_the_raw_kernel_elf`。

**`crates/lanc/tests/qemu.rs`（3 条）**：`qemu_boots_the_slice_and_prints_m`、`a_kernel_that_writes_nothing_prints_only_the_boot_prefix`、`optimization_levels_behave_the_same`。

**`crates/lanc/tests/interrupts.rs`（1 条）**：`divide_error_is_caught_and_prints_the_frame` —— 内核自建 4096 字节 IDT / 256 门、`lidt`、`sidt` 回读、`div` 触发 #DE、handler 打印 `RIP/CS/RFLAGS` 后 halt；断言 QEMU 4 秒后仍活着（不三重故障）。

**`crates/lanc/tests/usermode.rs`（4 条）**：`ring3_is_isolated_by_page_and_the_kernel_restarts_the_user_task`、`error_code_vectors_have_a_shifted_frame_and_pop_the_error_code`、`user_mode_uart_driver_gets_a_port_capability_and_restarts`、`asm_with_output_in_a_block_tail_keeps_its_output_operand`。

**`crates/lanc/tests/checks.rs`（89 条，与本章相关的子集）**：

| 主题 | 测试名 |
|---|---|
| panic handler 契约 | `division_without_panic_handler_is_rejected`、`division_with_panic_handler_compiles` |
| 失败语义 | `mir_shows_the_division_check`、`shift_range_check_appears_in_ir`、`normal_division_takes_the_normal_path`、`division_by_zero_calls_the_panic_handler`、`min_divided_by_minus_one_traps`、`ordinary_negative_divisor_is_fine` |
| 溢出（D70） | `overflow_traps_in_release_builds`、`overflow_wraps_with_explicit_off_in_release`、`overflow_checks_follow_opt_level_and_can_be_overridden`、`multiplication_overflow_traps_in_release`、`unsigned_multiplication_overflow_traps` |
| asm | `asm_input_operand_reaches_the_binary`、`asm_input_shows_in_ir`、`fixed_register_class_reaches_the_binary`、`fixed_register_class_shows_in_ir`、`asm_output_operand_writes_back`、`asm_output_constraint_is_eq_r`、`asm_options_keep_sideeffect_by_default`、`pure_option_drops_sideeffect`、`unknown_asm_option_is_rejected`、`asm_operand_that_cannot_lower_is_reported` |
| 聚合/数组 | `array_literal_and_index_work`、`array_passed_to_function_keeps_its_elements`、`zero_repeat_uses_zeroinitializer_not_n_allocas`、`repeat_array_is_indexable_at_runtime` |
| 全局/对齐 | `static_mut_emits_a_global`、`static_global_lands_in_the_elf_with_its_size`、`static_mut_access_requires_unsafe`、`repr_align_actually_aligns_the_global`、`repr_align_rejects_bad_values`、`repr_c_on_a_static_is_rejected`、`aligned_static_is_aligned_at_runtime` |
| 指针 | `pointer_integer_roundtrip_keeps_the_value`、`pointer_casts_use_ptrtoint_and_inttoptr`、`pointer_write_emits_a_store`、`pointer_write_to_global_roundtrips`、`global_address_is_taken_via_ptr`、`global_address_is_valid_at_runtime`、`pointer_plus_int_uses_element_stride`、`pointer_arith_lands_on_the_right_element`、`pointer_plus_non_integer_is_rejected` |
| 浮点 | `float_literal_defaults_to_f64_and_suffix_overrides`、`float_literal_needs_a_float_context`、`float_arithmetic_comparison_and_casts_work`、`float_to_int_nan_traps_instead_of_being_ub` |
| 无 SSE | `freestanding_ir_avoids_sse`（IR 里无 `<2 x double>`/`xmm`） |
| 栈/存储的 P0 回归 | `write_through_a_deref_of_a_cast_is_a_real_store`、`write_through_a_cast_place_roundtrips_at_runtime`、`call_in_loop_tail_is_emitted`、`call_in_loop_tail_runs_at_runtime` |

### 12.7.4 验收矩阵（判据 → 测试 → 状态）

| 判据 | 测试/证据 | 状态 |
|---|---|---|
| MIR → IR 可读可测 | `lanc --emit-ir`；`emit.rs` 13 条 | ✅ |
| IR 语法合法 | `assert_llvm_as_accepts`（测试内）；`typedefs_pass_llvm_as` | ✅ 测试级；⬜ 驱动内（P1-9） |
| 类型/布局一致 | `llvm_width_agrees_with_layout` + clang 交叉验证（L2 已有 21 条） | ✅ |
| 裸机可启动 | `boot.rs`/`qemu.rs`（`BLM`） | ✅ |
| 无 libc/CRT | `freestanding_has_no_dynamic_linking`、`entry_point_is_the_start_symbol` | 🟡 无"未定义符号"专项 |
| 入口正确 | `entry_point_is_the_start_symbol`、`loader_entry_stays_in_the_first_page` | ✅ |
| `-O0/-O2` 一致 | `optimization_levels_behave_the_same` | ✅（切片级） |
| asm 到达产物 | `inline_asm_reaches_the_binary` + 反汇编 | ✅ |
| naked 无序言 | `#[naked]` 反汇编验证（L4.5） | ✅（文档记录，测试在 checks） |
| 溢出/除零/移位 | 见上表 | ✅ |
| 中断帧 | `interrupts.rs` + `usermode.rs` | ✅ |
| 结构体跨 C ABI | — | ⬜ **无测试** |
| 32 位目标类型映射 | — | ⬜ **无测试**（全部用 `Target::X86_64`） |
| 每个 `Ty` 变体矩阵测试（`Ty::ALL` 驱动） | ✅ `TyData::ALL_KINDS` + `l-types/tests/matrix.rs`（2026-12-14 第 132 轮，25/25；第 152 轮加 `Shared` 后 26/26） | — |
| `--check` 与全量编译退出码一致 | — | ⬜ P1-7 |

### 12.7.5 必跑命令（本章的 DoD）

```powershell
cargo test -p l-codegen-llvm            # 类型映射 + IR 形状 + llvm-as
cargo test -p lanc --test cli           # 产物结构
cargo test -p lanc --test boot          # 可启动镜像（含 QEMU）
cargo test -p lanc --test qemu          # 行为 + -O0/-O2
cargo test -p lanc --test interrupts    # 异常帧
cargo test -p lanc --test usermode      # ring3/错误码/用户态驱动
cargo test -p lanc --test checks        # 失败语义 + asm + 全局 + 指针 + 浮点
scripts\check.cmd                       # 质量门（fmt/clippy/test）
```

---

## 12.8 现状与差距

### 12.8.1 ✅ 已完成（带测试证据）

| 阶段 | 完成项 | 证据 |
|---|---|---|
| L4 | TyId → LLVM 类型（14 条） | `crates/l-codegen-llvm/tests/ty.rs` |
| L4 | MIR → IR，10（现 13）条全过 `llvm-as` | `tests/emit.rs` |
| L4 | 驱动 `lanc`：`--emit-ir`/`--emit-mir`/`-o`/`--run`/`--freestanding` | `cli.rs` 11 条 |
| L4 | freestanding ELF：`ld.lld` + 链接脚本，入口/section/无动态段 | `cli.rs` 四条 |
| L4 | `asm!` 真生成，反汇编验证 `hlt` 在产物里 | `inline_asm_reaches_the_binary` |
| L4 | i386 QEMU 输出 `M`（历史切片） | `qemu.rs`（现已切 x86_64） |
| L4 | `-O0` 与 `-O2` 行为一致 | `optimization_levels_behave_the_same` |
| L4 | 失败语义：除零/取余零/移位越界/`MIN÷-1`/溢出 全走 panic | `checks.rs` 失败语义组 |
| L4.5 | `if/else` 三块 CFG | `if_takes_the_then_branch`/`if_takes_the_else_branch` |
| L4.5 | `#[naked]` → LLVM `naked`，无序言 | 反汇编验证（L4.5 记录） |
| L4.5 | `asm! in(reg)` → `"r"` | `asm_input_shows_in_ir` |
| L4.5 | `[T;N]` + 字面量 + 下标（含传参） | `array_literal_and_index_work`、`array_passed_to_function_keeps_its_elements` |
| L4.5 | `_start` 是 naked 桩：建栈后 `jmp` 真入口 | `emit.rs` + `entry_point_is_the_start_symbol` |
| L4.5 | freestanding 关 SSE | `freestanding_ir_avoids_sse` + `-mno-sse*` |
| L5a | asm 寄存器类/输出/unsafe/.mans 库/UART 驱动 | `fixed_register_class_*`、`asm_output_*`、`mans_library_is_visible_without_import` |
| L5b-1 | 指针 ↔ 整数 `ptrtoint`/`inttoptr` | `pointer_casts_use_ptrtoint_and_inttoptr`、`pointer_integer_roundtrip_keeps_the_value` |
| L5b-2 | `static mut` → `.bss`/`.data`、`#[repr(align(N))]`、`#[used]` → `@llvm.used` | `static_mut_emits_a_global`、`repr_align_actually_aligns_the_global`、`static_global_lands_in_the_elf_with_its_size` |
| L5b-3 | `#[interrupt]` 桩 + IDT/`lidt`/`sidt` | `interrupts.rs` |
| L5b-4 | 异常帧指针作第一参数、打印 RIP/CS/RFLAGS、不三重故障 | `divide_error_is_caught_and_prints_the_frame` |
| L5c-2a | 错误码向量帧 +8、返回前弹错误码 | `error_code_vectors_have_a_shifted_frame_and_pop_the_error_code` |
| L5c-2b/3 | 4KiB 页隔离 + 用户态 UART 驱动 + 崩溃重启 | `usermode.rs` 两条 |
| L7 | `&mut`→`noalias`、`&T`→`nonnull+dereferenceable`、标量→`noundef` | `param_attrs`（基准无变化，合规用途） |
| L7 | `--emit-asm` | `main.rs:831-860` |
| L7 | `--loop-vec-width`（默认 4；`0` 关） | `loop_hint_is_*` 两条 |
| M1–M5 | 32 位加载器 + 内嵌 64 位内核 + 一条命令 + 默认可启动 | `boot.rs` 9 条、`docs/l5b/boot-m3-handoff.md` |

### 12.8.2 🟡 部分实现

| 项 | 缺口 | 严重度 |
|---|---|---|
| `asm!` 约束 | `inout`/`lateout`/`clobber` 已**显式拒绝**（P0-12 已修）；`nostack`/`preserves_flags`/`readonly` 无效果 | P1（实现待 L8） |
| `options` | 只有 `pure`/`nomem` 有真实效果 | P2 |
| `TargetSpec` | 只有 triple + 指针宽度 + 硬编码 data layout；无 CPU/features/reloc/panic 字段；无白名单（GAP-16） | P1 |
| `extern "C"` | 定义/只声明/声明块均可用且不 mangle；缺 ABI 版本化/版本化结构体/双向互测（GAP-10） | P1 |
| `#[naked]` | 无"函数体只许 asm"检查 | P1 |
| `#[panic_handler]` | 无参数（无 `PanicInfo`）、**必须返回 `!`**（返回型报 `E-PANIC-HANDLER-RET`，第 133 轮 GAP-01 关闭） | ✅ 已实现 |
| `asm!` 的 unsafe 门槛 | ✅ 已要求 `unsafe` 上下文（P0-15；`E-UNSAFE-REQUIRED`） | ✅ |
| 调试 | ✅ `-g` + 语句级 DWARF 行表（DI\*）；⬜ 变量/参数位置表、表达式级行表；`.eh_frame` 在 freestanding 下丢弃 | 🟡 |

### 12.8.3 ⬜ 计划（1.0 之前必须做的）

| # | 项 | 所属 | 退出判据 |
|---|---|---|---|
| 1 | ~~把 `inout`/`lateout`/`clobber` 实现或报错~~ | L7 契约 | ✅ 已报错（P0-12，`E-UNSUPPORTED`）；实现 `inout`/`~{memory}` 留 L8 |
| 2 | ~~浮点取负改 `fneg`~~ | L7 契约 | ✅ 已修（P0-13，`float_negation_uses_fneg`） |
| 3 | ~~数组下标边界检查~~ | L2/L3 缺口 | ✅ 已修（P0-14：常量 `E-INDEX-OOB` + 运行期 trap） |
| 4 | `TargetSpec` 结构 + data layout 从 LLVM 取 | L7 | `--target aarch64-*` 的 `--emit-ir` datalayout 与 clang 一致 |
| 5 | 链接诊断码 + 未定义符号测试 | L7 | 引用 `memcpy` 的场景报 `E-LINK-UNDEFINED`（链接器已默认拒绝，缺的是码与测试） |
| 6 | ~~`#[no_mangle]` / `#[link_section("…")]`~~ | L7 契约 | ✅ 均已支持（字符串参数解析已通；facts §7/§12） |
| 7 | `extern "C"` 只声明 + 不 mangle | L7 | 🟡 只声明/声明块/不 mangle 已可用；缺与 C 目标文件互调一个 `add(i32,i32)` 的双向测试（GAP-10） |
| 8 | 结构体按值 ABI 与 C 对测 | L7 | clang 编译的 C 函数接收/返回 Man 的 `repr(C)` 结构 |
| 9 | `Ty::ALL` 矩阵测试 | ✅ 已修（第 132 轮） | `TyData::ALL_KINDS` 穷尽 `kind()` + 每个变体 is_copy/needs_drop/layout 断言 |
| 10 | 32 位目标的类型/布局测试 | L7 | `Target{pointer_bits:32}` 下 `usize`==4、指针==4 |
| 11 | `--check` 与全量编译退出码对照 | L7 | 一组"只剩 codegen 会失败"的用例集 |
| 12 | DWARF 行表 + `-g` | L7/L8 | ✅ 行表已通（DI\*，`llvm-dwarfdump` 可看）；⬜ 变量/参数位置表（属调试完备性，GAP-24） |
| 13 | LLVM-C 迁移 | v0.5 | text 后端保留为 `--emit-ir`，object 由 LLVM-C 出 |
| 14 | LTO / PGO | 当前 1.0（D103；阶段后置）| 有 profile 与跨模块内联的度量 |

### 12.8.4 P0/P1 台账（可直接开工）

| ID | 问题 | 位置 | 分类 | 修法 | 验收 |
|---|---|---|---|---|---|
| **P0-1** | `inout`/`lateout`/`clobber` 静默丢弃 | `l-hir/src/resolve.rs:2145-2175` | 错值（约束不生效） | ✅ **已修（P0-12）**：显式 `E-UNSUPPORTED`；实现 `inout`/`~{memory}` 留 L8 | `unsupported_asm_operands_are_rejected` |
| **P0-2** | 浮点取负发整数 `sub` | `emit.rs` 的 `Unary(Neg)` | sema 接受/codegen 产不出 | ✅ **已修（P0-13）**：按 `is_float` 发 `fneg` | `float_negation_uses_fneg` |
| **P0-3** | 数组下标不检查 | `l-hir/src/check.rs`、`lower.rs` | UB | ✅ **已修（P0-14）**：常量越界 `E-INDEX-OOB`；运行期 `i < len` → trap | `constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics` |
| **P0-4** | `asm!` 不要求 `unsafe` | `l-hir/src/check.rs:2637-2646` | 口径冲突（安全模型） | ✅ **已修（P0-15）**：`asm!` 必须在 `unsafe` 上下文，否则 `E-UNSAFE-REQUIRED` | `asm_outside_unsafe_context_is_rejected`、`asm_inside_unsafe_contexts_is_accepted` |
| **P1-1** | `_ =>` 兜底与 `find_ty` 回退 | `emit.rs:280/1312/1342` | 潜在错值 | 穷尽 + `Option` + 显式报错 | 代码审查 + 单测 |
| **P1-2** | data layout 硬编码 | `lanc/src/main.rs:70` | 跨目标错值 | `TargetSpec.data_layout` 由 LLVM 取 | 见 §12.8.3-4；**GAP-16** |
| **P1-3** | 未定义符号无码无测 | 链接路径 | 诊断质量 | 断言"引用 `memcpy` 时链接失败"的测试 + `E-LINK-UNDEFINED`（链接器本身已拒绝） | 见 §12.8.3-5 |
| **P1-4** | `extern "C"`/`no_mangle`/`link_section` | 属性层 | ✅ `no_mangle`/`link_section` 已生效；`extern "C"` 定义/只声明/声明块可用 | 缺双向互测/ABI 版本化（GAP-10） | 🟡 |
| **P1-5** | `repeat > 1024` 宿主 panic | `emit.rs:758` | 报错形态 | 换成 `E-CODEGEN-REPEAT-TOO-LARGE` + span | 负例 |
| **P1-6** | `#[naked]` 无体检查 | codegen | UB | 检查函数体只含 `asm!`，否则 `E-ABI-NAKED-BODY` | 负例 |
| **P1-7** | 无 `--check` 一致性测试 | 驱动 | P0 风险不可见 | 用例集 + CI | 见 §12.8.3-11 |
| **P1-8** | panic handler 可返回 | `lower.rs` 失败块、`emit.rs` | 原为 UB；**已修（第 133 轮 GAP-01）**：MIR 验证器要求 CFG 不可达 `Return`（`E-PANIC-HANDLER-RET`） | 要求返回 `!`（规范目标 `E-ABI-PANIC-NO-RETURN` 命名待统一） | 负例 `panic_handler_that_returns_is_rejected` |
| **P1-9** | 驱动不跑 `llvm-as` | `main.rs` | 硬门只在测试 | 加 `--verify-ir` 或在 debug 构建里跑 | 见 §12.8.3-4 |
| **P1-10** | asm 改 RSP/RBP 无检查 | — | UB 契约 | 文档 + 可选 `options(nostack)` 强制 | OQ-12-07 |
| **P1-11** | ✅ 引导桩 `rep stosb` 前缺 `cld`（DF 未清） | `emit.rs:337-341` | 启动期 `.bss` 反向清零/越界写（UB） | 桩开头加 `cld`，写进 §12.3.5-a 规范 | 反汇编/单测断言 `cld` 在 `rep stosb` 前；QEMU 回归（第 131 轮修复，GAP-18） |
| **P1-12** | ✅ freestanding 路径缺 `-mno-red-zone` | `main.rs` 的 clang 调用、`image.rs` | 中断踩红区（错值/UB） | freestanding/内核 clang 加 `-mno-red-zone` | IR/汇编无红区依赖 + QEMU 中断回归（第 131 轮修复，GAP-18） |
| **P1-13** | ✅ ISR 只保存 GP 寄存器，x87/XMM 未保存 | `emit.rs` 的 ISR 桩 | 中断破坏浮点/向量上下文（错值） | 保存/恢复 x87+XMM（第 140 轮落地；第 141 轮修 FXSAVE 区错位 + QEMU 往返） | 反汇编断言 + QEMU 往返（`fp_context.rs`，GAP-18 关闭） |

---

## 12.9 开放问题（OQ）

| ID | 问题 | 选项 | 建议 | 影响章 |
|---|---|---|---|---|
| **OQ-12-01** | `inout`/`lateout`/`clobber` 怎么处理？ | A 立即实现（`+r`、`~{memory}`）；B 先显式拒绝 | **部分实现**：`~{memory}`/`clobber("memory")` 第 146 轮落地；`inout`/`lateout`/其它 clobber 仍显式 `E-UNSUPPORTED`（P0-12），等 L8 | 12、13、17 |
| **OQ-12-02** | `#[naked]` 函数体该不该限制为只含 `asm!`？ | A 强制；B 只警告 | A（否则裸机栈/寄存器契约无法保证） | 12、11 |
| **OQ-12-03** | `repr(C)` 在 struct 上是否允许 | **已定案（P0-16）**：struct/enum 上 `#[repr(C)]` **已允许**（等价默认 C 布局）；fn/static 上仍 `E-ATTR-UNSUPPORTED` | 无需再选；见 facts §7 | 03、06、12 |
| **OQ-12-04** | `Float{bits}` 非 32/64 的兜底 `f<bits>` 要不要保留？ | A 删掉、穷尽 32/64；B 保留 | A（`f16`/`f128` 未定语义，不该有兜底） | 06、12 |
| **OQ-12-05** | `StorageLive/Dead` 在 IR 里要不要落成 `llvm.lifetime.start/end`？ | A 落；B 不落 | B 现在（无 Drop、无优化收益），接 Drop 时再评估 | 09、12 |
| **OQ-12-06** | `Unary(Neg)` 浮点语义 | 已定：`fneg`；但 `-0.0` 与 NaN 的符号位要不要保 | 保（`fneg` 天然保） | 12 |
| **OQ-12-07** | 红区（128 字节）在裸机/ISR 下能不能用？ | A 全局 `-mno-red-zone`；B 只在 ISR 里注意 | A；**已落地**：freestanding x86_64 加 `-mno-red-zone`（GAP-18 关闭） | 12、13 |
| **OQ-12-08** | data layout 从哪取？ | A `llvm-config --host-target` / `clang -print-target-triple` + 目标 JSON；B 内置一张表 | A（B 会漂）；现状硬编码 x86_64（GAP-16） | 12、14 |
| **OQ-12-09** | 目标 triple 白名单要不要强制？ | A 只允许 Tier 表里的 triple，其他报 `E-TARGET-UNKNOWN`；B 任意透传 | A；**现状 B（`bogus-none` 也接受）→ GAP-16** | 12、17 |
| **OQ-12-10** | `extern "C"` 的 `declare` 从哪来？ | A 语言内 `extern fn f(…)` 只声明；B 读 C 头（不做） | A —— **已落地**（只声明/声明块可用）；缺双向互测（GAP-10） | 12、13 |
| **OQ-12-11** | `#[link_section]` 先支持字符串参数还是先做 `#[used]`？ | A parser 支持字符串参数（顺带解锁 `link_section`）；B 继续不支持 | **A 已落地**（字符串位置参数/`key="…"` 已支持；facts §7） | 04、12 |
| **OQ-12-12** | `-O1` 是否应算 debug（当前算）？ | A 只有 `-O0` 算 debug；B 保持 `-O0/-O1` | B 保持并在 11 章写清；若要改，属 breaking | 11、12 |
| **OQ-12-13** | `--emit=ir` 旧写法要不要兼容？ | A 加别名；B 只留 `--emit-ir` | B（1.0 前没有用户，别背兼容包袱） | 14 |
| **OQ-12-14** | 中断桩要不要传向量号（第二参数）？ | A 传；B 不传（现状） | B 现状 + 文档；A 留到"统一桩"重构 | 12、13 |

---

## 12.10 交叉引用

### 12.10.1 原文档

| 原文档 | 本章对应 |
|---|---|
| §3.3 布局 | §12.2.1（不变量 2）、§12.4.1 |
| §3.4 泛型与约束 | §12.8.3-13/14（单态化的代码膨胀、LTO） |
| §4.2 MIR | §12.4.2（逐条降级） |
| §5.8 内存管理 | §12.3.3-d（聚合搬运与分配无关）、13 章 |
| §7.6 内联汇编 | §12.3.5、§12.4.5 |
| §7.7/§7.8 格式化 | 13 章（本章只管 `Format` 没有 LLVM 类型） |
| §8.2 后端 | §12.3.1 |
| §8.3 运行时 | 13 章 |
| §8.4 目标与 ABI | §12.3.4、§12.3.6、§12.4.3/4 |
| §8.5 调试与工具 | §12.3.9 |
| §13 可移植性 | §12.3.6、§12.4.4（Tier/交叉编译） |
| §17.2 性能（参数属性） | §12.3.3-f、§12.4.3-B |
| §17.7 1.0 门 | §12.8.3 |
| §17.8 中断硬化清单 | §12.3.5、§12.3.7 |

### 12.10.2 本目录其他章

| 章 | 关系 |
|---|---|
| 01 定位/不变量 | §12.2.1 引用十条不变量、失败三分类 |
| 02 语言总览/执行模型 | 编译管线图、Tier 定义 |
| 03 关键字/属性 | `entry`/`naked`/`interrupt`/`repr`/`used`/`no_mangle` 的属性表 |
| 04 词法 | `.eh_frame`、字符串参数（`link_section("…")`）的语法缺口 |
| 05 语法 | `asm!` 完整文法、`extern "C"` |
| 06 类型/布局 | `layout_of`、enum 布局（本章 §12.4.1 的输入） |
| 08 HIR/类型检查 | `TyId`、`Place`、域检查 |
| 09 MIR/CFG/验证器 | §12.4.2 的输入；`trap_block`/`SwitchInt` |
| 10 借用/能力/域 | `noalias` 的前提、`asm!` 的域限制 |
| 11 失败语义 | 检查算术的语义、panic 契约、`-O0/-O2` |
| 13 运行时/core/std | `l.panic`、`memcpy` 来源、`PanicInfo`、格式化 sink |
| 14 工具链 | `--target`/`--freestanding`/`--boot-image` 的 CLI 归属 |
| 15 测试策略 | 三层验证、`llvm-as` 门、QEMU 矩阵 |
| 17 路线图 | §12.8.3 的 14 项计划排期 |
| 18 附录 | 诊断码总表（`E-LINK-*`/`E-CODEGEN-*`/`E-ABI-*` 待新增） |
| 19 决策 | 已关闭：OQ-12-01/03/10/11；仍开放：14.1-b 文本 builder 化、OQ-12-08/09（GAP-16）；OQ-12-07（red zone）已随 GAP-18 关闭（freestanding 加 `-mno-red-zone`，第 141 轮 GAP-18 关闭） |
| **22 章** | **GAP-01/02（已关闭）**；剩余 **GAP-03/07**（并发/能力）、**GAP-10**（mangling/ABI 版本化/FFI）、**GAP-16**（target 白名单/datalayout/help 旧语义） |

## 决策回写（2026-12-14 校准）

- **D30（已实现，P0-19）**：浮点→整数按**目标类型**选 `fptosi/fptoui`，并在 lowering/MIR 先做 NaN/区间检查再降级。codegen 只负责"已检查后的转换"（`check_float_to_int`）。
- **D31（未实现，缺口）**：符号命名契约 = mangling（包前缀 + 泛型实参后缀 + 转义）；`#[no_mangle]`/`extern "C"` 除外。**当前实现只有 `l.<name>`**，与包前缀设计冲突 → **GAP-10**，泛型落地前冻结。
- **D40（已实现，P0-15）**：`asm!` 要求 unsafe 上下文，RSP/RBP 检查在 HIR asm 语义阶段强制；codegen 只按 `#[naked]`/普通函数假设生成，不再兜底。
- **D70（已实现，P0-26）**：所有 `-O` 级别默认检查整数溢出；`--overflow-checks=off` 才回绕；`unchecked { }` 是性能承诺。旧 F-4 的 `-O2` 回绕已撤销（历史）。
- 实测注记（历史）：21 章 §3 记录浮点取负 IR `sub double` 被 `llvm-as` 拒绝（P0-13，**已修**）——说明文本 IR 也必须过工具链门（`llvm-as` 是硬门，不是建议）。

---

---

