# GAP-07 主线新一批 R16/40（2026-12-20）：32 位目标切片胖指针修复——`Rvalue::Aggregate` 对胖指针聚合按 LLVM 类型 `{ i8*, i64 }` 分配 16B 槽；riscv32 QEMU 扩到 UserSlice/字节级 `*_checked` 五档（关闭 R15 阻塞项）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R16；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 codegen 轮 → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R15（发现/钉住 32 位切片胖指针缺陷；`pin_32bit_slice_fat_pointer_mismatch_until_r16`；修 cap 32 位链接；riscv32 QEMU UserPtr/Cap 2^31）、R14（字节级 checked 读写）、R13（`user_slice_addr`/重叠/上限）、R2/R37/R27。
> 诊断码仍 **102**；内建名仍 **32** 行（R16 无新内建/无新诊断；只改 codegen Aggregate 与测试/证据）。

## 1. 背景与缺陷（R15 发现，R15 pin 记录）

- 32 位目标（riscv32）`usize`=u32 → 切片/`&[T]`/`&mut [T]`/`&str`/`UserSlice` 在布局层是 **8 字节**（ptr4+usize4）；而 LLVM 类型固定为 `{ i8*, i64 }`（12 字节，len 在偏移 8）。
- 旧行为（R15 实测，R16 前）：`Rvalue::Aggregate`（数组→切片强制/切片聚合构造，如 `&mut kb` 作为 `&mut [u8]` 缓冲、`&sb` 作为 `&[u8]`）按**布局**分配 `alloca i8, i64 8`，按**布局字段偏移**写 `ptr@0`、`i32 len@4`；随后赋值/操作数按 `{ i8*, i64 }` **load 12 字节** → **越界读 alloca** → LLVM `-O1`+ 判 UB：整个 `l._start` 被优化成尾部空循环，QEMU 串口**无输出**（`-O0` 侥幸正常；含 `user_read_bytes_checked(..., &mut kb)` 的 riscv32 程序 `-O0` 串口 `AP`，`-O1/-O2/-O3/-Os` 空）。
- 影响：R14 字节级 API、R2/R37 `*_checked` 的 `out`/`buf`、`user_copy_*` 缓冲、`&[T]`/`&mut [T]` 切片参数/切片辅助在 32 位目标上不可靠（R15 因此把 32 位 QEMU 限制在 UserPtr/Cap 路径）。

## 2. R16 修复

- **`crates/l-codegen-llvm/src/emit.rs`：`Rvalue::Aggregate` 增加胖指针聚合专用分支**：
  - 判定：`agg_ty` 为 `Slice(_)`/`Str`/`UserSlice(_)`，或 `Ref { inner: Slice(_)|Str }`，且 `fields.len() == 2`。
  - 分配：`{slot} = alloca { i8*, i64 }, align 8`（**按 LLVM 类型**，16B；不再按 8B 布局）。
  - 写入：`ptr` 字段存偏移 0（align 8）；`len` 字段存偏移 8，**i64**——32 位下操作数类型为 `i32` 时先 `zext i32 → i64`；64 位下本来即 i64（输出与旧路径等价）。
  - 返回 `(slot, "ptr")`；后续 `load { i8*, i64 }` / `extractvalue { i8*, i64 }` / 赋值整体搬运（`load/store { i8*, i64 }`，16B）全部一致；`user_*`/切片 helper 的 `i64` 长度实参也从 `extractvalue ..., 1`（i64）取得一致。
- **不改**：`ty.rs` 的 `{ i8*, i64 }` 胖指针类型与各 helper 的 i64 长度 ABI（64 位不变；32 位所有切片值统一 16B 槽/本地 alloca）。`Rvalue::Use`/`Repeat`/`UserSliceFrom`/`StrLit`/`VecSlice`/`arr_slice` 等既有一致路径不改。
- **riscv32 QEMU 扩展**（`user_addr_limit_32.rs`）：源改为含**切片/`&mut [u8]` 缓冲/字节级 API** 的完整程序：栈切片（base>2^31）不在用户范围、`user_slice_addr` 返回基址；`user_read_bytes_checked`/`user_write_bytes_checked` 对栈切片与越界（end>2^31、len>缓冲）→ `-1` 不 deref、零长 `0`、空指针 `-1`；切片 `base=0x7FFFFFF8,len=8` 在范围、`len=16` 不在；`cap_from_mmio(0x7FFFFFF8)` 的 derive `0..8` 有效、`0..16` 越界 panic（`A`+`P`）。五档 `-O0/-O1/-O2/-O3/-Os` 全部串口 `AP`（R16 前 `-O1`+ 空）。
- **翻转 R15 pin**：`pin_32bit_slice_fat_pointer_mismatch_until_r16` → `riscv32_slice_fat_pointer_uses_llvm_typed_slot`：断言 riscv32 `-O0` IR 含 `alloca { i8*, i64 }, align 8`、`zext i32 8 to i64`、`store i64 %t…, ptr …, align 8`、`load { i8*, i64 }`，且 `alloca i8, i64 8` 只剩数组字面量暂存 1 处（旧缺陷时切片临时也 8B → 2 处）。

## 3. 测试（`crates/lanc/tests/user_addr_limit_32.rs`，3 项；定向 3/3，2.49s）

- `riscv32_qemu_user_slice_bytes_and_cap_limits_are_2_31`（改名/扩展）：riscv32 五档构建 + `qemu-system-riscv32` 运行；串口含 `A`、`P`，不含 `F`、`B`；缺 QEMU 如实跳过。5 次运行。
- `host_64bit_user_ptr_and_cap_limits_are_2_47`：`--run` 64 位对照 exit 0（2^47 边界/切片/cap）；`LIMIT-8+derive(0,9)` → `exit(9)`。
- `riscv32_slice_fat_pointer_uses_llvm_typed_slot`：R15 pin 翻转（见 §2）。
- 定向回归：`user_copy` 2/2、`user_range` 3/3、`user_rw_checked` 3/3、`user_overlap_addr` 2/2、`user_bytes_checked` 2/2、`user_ptr` 3/3、`cap_lifecycle` 2/2、`audit_cap` 2/2、`array_init` 2/2、`replace_swap` 2/2（宿主 64 位保持）。

## 4. 回归、precheck、门、P-51、提交（回填）

- **precheck 1（2026-12-20 16:57:14–17:02:12，≈298s；开跑 HEAD `c97ef98`（修复 AI 449–453 观察 + R15 收口核对；无新代码）；D91 门中修复 AI 只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **69 行 / 937 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）。
- **官方门尝试 1 通过（2026-12-20 17:02:12–17:15:16，≈784.1s；开跑 HEAD `c97ef98`（修复 AI 449–453 观察 + R15 收口核对；树含 R16 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1640 passed / 0 failed / 6 ignored / 136 result 行 / 784.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5。**P-51**：窗内无提交（修复 AI D91 门中暂停）→ 无需 P-51 复跑（门即稳定树；R16 改动全在门快照工作树内）→ **最终 1640 = 门 1640 + 0**（测试数不变：R16 扩展/翻转 `user_addr_limit_32.rs` 既有 3 项）。**D91 实测**：precheck 1 次 + 门 1 次；本轮无门重试/无并发 flake（R11 4 次重试 ~70min）。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R16 改动在门快照工作树内）；见上。
- 测试总数：**门 1640** → **最终 1640**（= 门 1640 + 0；测试数不变：扩展/翻转既有 3 项）；诊断码 **102**。
- **CI**：R15 `a2b9877` ci success + release success；`c97ef98`（449–453 观察）ci success；修复 AI 449–453 观察/待命（无新代码）；**R16 推送后 pending（R17 回填）**。
- **提交**：**`cfd97c6`**（9 文件 +182/−43：`emit.rs`、`user_addr_limit_32.rs`（扩展/翻转）、证据、10/17/22/三环/21 §306/P-73）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 5. 边界（如实）与后续

- 本轮只修 **胖指针聚合（ptr+usize 的切片/`&str`/UserSlice）** 的 32 位槽分配；**仍不完整（32 位，R17+）**：
  - `String`/`Vec`/`HashMap` 的 LLVM 类型是 `{ i8*, i64, i64 }`/`{ ptr, i64, i64 }`（20–24B），而 32 位布局是 12B（ptr4+len4+cap4）；helper 返回值/本地 alloca 用 LLVM 类型（过分配、彼此一致）但 **MIR 布局偏移/按布局 memcpy** 处会错位；`String`/`Vec`/`HashMap` 的 32 位运行期**未验证**。
  - **结构体/数组含切片/`UserSlice`/String/Vec 字段**：布局按 32 位尺寸（8/12B）而 LLVM 字段类型 16/24B → 字段偏移失配；32 位下含胖字段的聚合**未验证/应视为不支持**。
  - 32 位 QEMU 仍不触碰低地址用户内存（<2^31 未映射）；`user_copy_*`（`min` 夹取）在 32 位对 in-range 低地址会 deref（未跑，避免假阳性）；`validate`/页表/CR3/硬件 EFAULT/TOCTOU/DMA/`cap_revoke_all(domain)`/跨包域/syscall 边界仍缺。
  - 仍无页表/CR3/映射权限；不实现 FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；元组源语法不支持。
- **GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。
