# GAP-07 主线新一批 R15/40（2026-12-20）：32 位目标（riscv32）QEMU 运行期验证（2^31 上限：UserPtr 范围 + Cap 范围边界）+ 修 cap helper 32 位链接（`udiv`→编译期 `maxi`）+ 发现/钉住 32 位切片胖指针 codegen 缺陷（R16 修）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R15；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 codegen 轮 → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R13（目标位宽感知上限 `user_addr_limit` 32 位 2^31 / 64 位 2^47；`user_slice_addr` + copy 重叠）、R14（字节级 checked 读写）、R34（Cap 生命周期/范围）、R11（三目标 QEMU 五档 `target_runs=15` 计算路径）。
> 诊断码仍 **102**；内建名仍 **32** 行（R15 无新内建/无新诊断；只改内部 Cap helper 与测试/证据）。

## 1. 背景与旧行为（R14 后）

- R13/R14 把用户地址上限做成目标位宽感知（32 位 2^31 / 64 位 2^47），但**只在 IR 常量层核验**（riscv32 IR 含 `2147483648`、不含 `140737488351232`）与 64 位宿主运行；**从未在 32 位 QEMU 上运行**任何范围/边界判断。R11 的三目标 QEMU 只跑 `sum_to(10)` 整数计算（不含用户地址/Cap）。
- 旧行为（R14 后，R15 首次 32 位 QEMU 实测）：
  1. **Cap 在 32 位目标直接链接失败**：`@__man_cap_access` 内 `%maxi = udiv i64 {limit}, %st`（运行期 64 位除法）；riscv32 freestanding 无 libgcc → `ld.lld: error: undefined symbol: __udivdi3 >>> referenced by out.o:(__man_cap_access)`。即 `cap_mmio_read/write` 在 32 位目标上无法构建（R34 只在宿主验证）。
  2. **32 位切片/`&[T]`/`&mut [T]` 胖指针 codegen 缺陷（预存，R15 首次暴露）**：切片临时在 32 位布局为 **8 字节**（ptr 4 + len 4，`usize`=u32），emit 却按 `{ i8*, i64 }`（12 字节）load/extract → **越界读 alloca** → LLVM `-O1`+ 判 UB：实测含 `user_read_bytes_checked(..., &mut kb)` 的 riscv32 程序 `-O0` 正常（串口 `AP`），`-O1/-O2/-O3/-Os` 串口**无输出**（优化后 `l._start` 只剩尾部空循环）；`clang -O1` 优化 IR 中 `l._start` 退化为 `bb0: br bb71; bb71: br bb71`。影响：`&mut [u8]`/`&[u8]` 缓冲（R14 字节级 API、R2/R37 `*_checked` 的 `out`/`buf`、`user_copy_*` 缓冲、切片参数等）在 32 位目标上不可靠；`UserSlice` 值本身（`user_slice_from`/`user_slice_in_range`/`user_slice_addr`/`user_ptr_*`/`Cap`）在 riscv32 `-O1` 实测可用。
  3. 32 位 QEMU 上低地址（< 2^31）未映射：只能验证**算术/范围拒绝**路径（`in_range`/`cap_derive` 越界），不能触碰用户内存；`cap_derive` 越界 → 运行期 `@__man_cap_panic`。

## 2. R15 交付

1. **修 `cap_access` 32 位链接**（`l-codegen-llvm/src/emit.rs`）：
   - `@__man_cap_access` 增第 6 参 `i64 %maxi`；删除 helper 内 `%maxi = udiv i64 LIMIT, %st`（运行期 64 位除法）。
   - 两个调用点（`CapMmioRead`/`CapMmioWrite`）在编译期算 `maxi = user_addr_limit(types) / stride`（`stride = layout.size.max(1)`）并传入；`stride` 同前。
   - 语义不变：`%iok = index <= maxi`（等价旧 `udiv LIMIT, stride`）；`%off = index * %st`（32 位 i64 乘法 LLVM 内联，无需 libgcc）；`cap_derive` 仅有 add（无除法）；`cap_new` 存 `{limit}`。宿主 `cap_lifecycle`/`audit_cap` 回归不变。
   - 结果：riscv32 freestanding 含 Cap 的程序可链接（`ld.lld` 无 `__udivdi3`），五档 `-O0/-O1/-O2/-O3/-Os` 全部运行正常。
2. **32 位 QEMU 运行期验证（riscv32，五档）**：`user_ptr_in_range`：`0x7FFFFFFF` 在范围、`0x80000000`（==2^31）在范围、`0x80000001` **不在**（64 位上限 2^47 下会是 true → 区分 2^31/2^47）；`cap_from_mmio(0x7FFFFFF8)`：`cap_derive(0..8)`（end==2^31==hi）有效（`cap_valid` true）、`cap_derive(0..16)`（end=2^31+8 > hi）**越界被拒**（`cap_panic` → 串口 `'P'`；若被接受则 `cap_valid` true → `'B'`）。串口断言：含 `'A'`（指针边界全过）与 `'P'`（cap 越界被拒），不含 `'F'`/`'B'`。
3. **64 位宿主对照（2^47）**：`user_ptr_in_range(0x80000001)` true；`user_slice_in_range(base=0x7FFFFFF8,len=16)` true（`user_slice_addr` 正确）；`ptr==LIMIT` 在范围 / `LIMIT+1` 不在；`LIMIT-8+8` 在范围 / `+9` 不在；`cap_from_mmio(0x7FFFFFF8)` 的 `derive(0..16)` **有效**（32 位下越界）；`cap_from_mmio(LIMIT-8)` 的 `derive(0..8)` 有效；`LIMIT-8 + derive(0..9)` → `cap_panic` → `exit(9)`（64 位上界 panic 语义）。
4. **钉住 32 位切片胖指针缺陷**（`pin_32bit_slice_fat_pointer_mismatch_until_r16`）：断言当前 riscv32 `-O0` IR 形状 `alloca i8, i64 8` + `load { i8*, i64 }` + `store i32 8` 且无 `{ i8*, i32 }`；**R16 修复后改断言 `{ i8*, i32 }`/无 `{ i8*, i64 }` 切片临时**。该缺陷是 R14 字节级 API 的 32 位运行期阻塞项（本次 32 位 QEMU 因此改用不含切片的 UserPtr+Cap 路径）。
5. 文档：22 GAP-07、17（GAP-07/GL-04d + 32 位）、三环（GL-04d/GL-11g）、10（P1-10-7）、21 §305、P-72、台账。

## 3. 测试（`crates/lanc/tests/user_addr_limit_32.rs`，3 项；定向 3/3，2.26s）

- `riscv32_qemu_user_ptr_and_cap_limits_are_2_31`：riscv32 `-O0/-O1/-O2/-O3/-Os` 五档构建（含 Cap；`__udivdi3` 修复后全部成功）+ QEMU 运行；断言串口含 `A`、`P`，不含 `F`、`B`；缺 QEMU 时如实跳过（不失败）。5 次运行。
- `host_64bit_user_ptr_and_cap_limits_are_2_47`：`--run` 64 位对照 exit 0（上述 2^47 边界 + cap 有效/上界）；`LIMIT-8 + derive(0,9)` → `exit(9)`。
- `pin_32bit_slice_fat_pointer_mismatch_until_r16`：riscv32 `-O0 --emit-ir` 断言缺陷形状（`alloca i8, i64 8` + `load { i8*, i64 }` + `store i32 8`；无 `{ i8*, i32 }`）。
- 定向回归：`cap_lifecycle` 3/2、`audit_cap` 2/2、`user_overlap_addr` 2/2、`user_bytes_checked` 2/2、`user_copy` 3/2、`user_range` 2/3、`user_rw_checked` 2/3、`user_ptr` 3/2（R15 改动后）。

## 4. 回归、precheck、门、P-51、提交（回填）

- **precheck 1（2026-12-20 16:35:27–16:40:09，≈282s；开跑 HEAD `092d323`（修复 AI 444–448 观察 + R14 收口核对；无新代码）；D91 门中修复 AI 只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **69 行 / 937 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）。
- **官方门尝试 1 通过（2026-12-20 16:40:10–16:51:42，≈692.5s；开跑 HEAD `092d323`（修复 AI 444–448 观察 + R14 收口核对；树含 R15 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1640 passed / 0 failed / 6 ignored / 136 result 行 / 692.5s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5。**P-51**：窗内无提交（修复 AI D91 门中暂停）→ 无需 P-51 复跑（门即稳定树；R15 改动全在门快照工作树内）→ **最终 1640 = 门 1640 + 0**。**D91 实测**：precheck 1 次 + 门 1 次；本轮无门重试/无并发 flake（R11 4 次重试 ~70min）。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R15 改动在门快照工作树内）；见上。
- 测试总数：**门 1640** → **最终 1640**（= 门 1640 + 0）；诊断码 **102**。
- **CI**：R14 `784c3c9` ci success + release success；`092d323`（444–448 观察）ci success；修复 AI 444–448 观察/待命（无新代码）；**R15 推送后 pending（R16 回填）**。
- **提交**：**`6edaebf`**（9 文件 +462/−9：`emit.rs`、`user_addr_limit_32.rs`、证据、10/17/22/三环/21 §305/P-72）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填；HANDOFF docs 索引清理 30→15 行）；**门后孤儿 0**。

## 5. 边界（如实）与后续

- **32 位目标**：本轮只验证 UserPtr/Cap 的 2^31 算术/范围拒绝；**32 位切片/缓冲 API（`user_read/write_bytes_checked`、`user_copy_*`、切片参数等）仍被胖指针缺陷阻塞** → **R16 必修**（目标位宽感知胖指针：`{ i8*, i32 }` on 32-bit；emit 115 处 `{ i8*, i64 }` 需系统性目标位宽化；`&str`/`String` 等同类）。32 位 QEMU 不触碰低地址用户内存（<2^31 未映射）→ 真实用户内存读写仍需页表/用户态。
- 仍无页表/CR3/映射权限/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`cap_revoke_all(domain)`（无任务/域模型）；`validate` 未做。
- 不实现：FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；元组源语法不支持。
- **GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。
