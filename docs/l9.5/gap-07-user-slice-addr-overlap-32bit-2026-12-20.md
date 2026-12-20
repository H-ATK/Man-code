# GAP-07 主线新一批 R13/40（2026-12-20）：`user_slice_addr` + `user_copy_in/out` 重叠检测 + 目标位宽感知 USER 地址上限（32 位 2^31 / 64 位 2^47）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R13；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 P0/借用/codegen → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R2（`user_read_checked`/`user_write_checked`）、R37（`user_copy_in_checked`/`out_checked`）、R28/R29（`user_copy_in/out`、`user_ptr_in_range`/`user_slice_in_range`）、R27（`UserPtr`/`UserSlice`、`user_ptr_addr`）、R34（Cap 范围校验）。
> 诊断码仍 **102**（`E-*` 99 + `W-*` 3；R13 无新码）；内建名仍 **32** 行（BI-09 用户指针族新增 1 个函数名 `user_slice_addr`，不新增 BI 编号）。

## 1. 背景与旧行为（R12 后）

- GAP-07 仍缺（22 章/三环）：页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、DMA/IOMMU、MMIO 解映射、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位目标、重叠检测、字节级/批量变体、`cap_revoke_all(domain)`。
- 旧行为（R12 后）：
  - **无 `user_slice_addr`**：`user_slice_addr(s)` → `--check` 报 `error[E-RESOLVE-UNDEFINED]: 找不到函数 \`user_slice_addr\``；`UserSlice` 基址只能由 `user_ptr_addr(user_ptr_from(...))` 或构造时的地址反推，无法从切片值直接取基址。
  - **`user_copy_in/out`（含 checked）无重叠检测**：`@__man_user_copy` 只做范围/溢出校验；用户区与内核缓冲区域相交时按普通逐字节拷贝执行并返回元素数（`checked` 返回 4 而非 `-1`；非 checked 同样 4）——不是 fail-safe（调用方若把内核缓冲/用户指针指到同一区域，静默复制而非拒绝）。
  - **USER 地址上限写死 64 位**：`USER_ADDR_LIMIT = 0x7FFF_FFFF_F000`（2^47）直接嵌在 `@__man_user_copy`、`@__man_user_read_chk_*`/`write_chk_*`、`user_ptr_in_range`/`user_slice_in_range` 内联校验、`@__man_cap_new`/cap 访问范围校验里 → **32 位目标（riscv32 等）仍按 2^47 判定用户地址**（32 位用户半区是 2^31），32 位目标上用户指针范围/拷贝/读写/cap 范围的算术校验失真。

## 2. R13 交付

1. **`user_slice_addr(s: UserSlice<T>) -> usize`**：
   - 安全（纯地址读、不 deref、不需要 `unsafe`）；`#[no_alloc]`/ISR 可用（`dce` 纯计算）；`T` 任意；与 `user_ptr_addr(p)`/`user_slice_from(addr, len)` 一致（`user_slice_from(a, n)` 后 `user_slice_addr == a`）；**不验证映射/权限/范围**（先用 `user_slice_in_range`）。
   - 实现：`Callee::UserSliceAddr` + `Rvalue::UserSliceAddr { slice, ret }`（codegen：`extractvalue {i8*, i64} slice, 0` → `ptrtoint ptr → usize`）；`uninit`/move/borrow 无特殊；`print` = `user_slice_addr(...)`。
   - 类型/arity 诊断：非 `UserSlice<T>`（含 `UserPtr`/标量）→ `E-TYPE-MISMATCH`「`user_slice_addr` 的参数必须是 `UserSlice<T>`」；0 参 → `E-CALL-ARITY`；结果期望不符 → `E-TYPE-MISMATCH`「`user_slice_addr` 的结果」。
2. **重叠检测（`@__man_user_copy`，覆盖 `user_copy_in/out` 与 `*_checked`）**：
   - 范围校验通过后比较 `dst`/`src` 区域 `[p, p+bytes)`：`ov1 = di < send`、`ov2 = si < dend`、`ovl = ov1 && ov2`；重叠 → `invalid` 返回 `-1` 且**不触碰内存**。
   - `user_copy_in_checked`/`user_copy_out_checked` 直接得 `-1`；非 checked（R28）在 codegen 把 `-1` 映射回 `0`（fail-closed，0 个元素、不触碰）；紧邻（如 `arr[4..8]` vs `arr[0..4]`）不算重叠照常拷贝。
   - 长度 0/元素大小 0（`empty`）在重叠检查前直接成功（不触碰内存）；重叠检查只在 `n>0 && esz>0` 的 check 块内。
3. **目标位宽感知 USER 地址上限**：
   - `pub fn user_addr_limit(types) -> u64`：`pointer_bytes <= 4` → `0x8000_0000`（2^31）；否则 `USER_ADDR_LIMIT = 0x7FFF_FFFF_F000`（2^47）。
   - 统一使用：`user_ptr_in_range`/`user_slice_in_range` 内联校验；`@__man_user_copy`；`@__man_user_read_chk_*`/`@__man_user_write_chk_*`（`maxoff = limit/esz`、`blim`/`le`）；`@__man_cap_new`（默认范围上界 `store i64 limit`）与 cap 访问（`%maxi = udiv limit, %st`）。
   - 64 位语义不变：host 运行期 `user_ptr_in_range(user_ptr_from(2^31))` 仍 true、`user_ptr_in_range(user_ptr_from(2^47 + 4096))` false。
   - 32 位：riscv32 IR 中所有上限为 `2147483648`、不再出现 `140737488351232`（`store i64 2147483648, ptr %ph` 等）；64 位目标（host/riscv64/aarch64）保持 `140737488351232`、不出现 `2147483648`。
4. 文档：03 BI-09 行（`user_slice_addr`）、18 BI 索引说明、10（GAP-07 行/新增）、17、22 GAP-07、三环 GL-04d、21 §303、P-70、台账。

## 3. 测试（`crates/lanc/tests/user_overlap_addr.rs`，2 项；定向 2/2，5.01s）

`user_slice_addr_and_copy_overlap_detection`：
- 正例（`--run` 0 + MIR/IR）：`user_ptr_addr(p) == a`、`user_slice_addr(s) == a`、`s.len == 4`；`#[no_alloc]` 函数内 `user_slice_addr` 可用；`UserSlice<i64>` 基址；64 位上限不变（2^31 在范围、2^47+4096 不在范围）；`user_copy_in_checked` 重叠（`&mut arr[0..4]` vs 用户 `arr[0..4]`）→ `-1` 且 `arr` 未变；非重叠独立缓冲 → 4 且内容正确；`user_copy_out_checked` 重叠 → `-1` 未变、非重叠 → 4；紧邻 `arr[4..8]` 非重叠 → 4；非 checked `user_copy_in` 重叠 → `0`（fail-closed）未变；MIR 含 `user_slice_addr(`；IR 含 `@__man_user_copy` 与重叠 SSA（`%nover`、`ok3`）。
- 负例：`user_slice_addr(5i64)` → `E-TYPE-MISMATCH` 参数必须是 `UserSlice<T>`；`user_slice_addr(p)`（UserPtr）→ 同；`user_slice_addr()` → `E-CALL-ARITY`；`let x: i64 = user_slice_addr(s)` → `E-TYPE-MISMATCH` 结果；正例回归（安全调用 + `UserSlice<i64>` + `user_slice_in_range`）。

`user_addr_limit_is_target_aware_and_overlap_helper`：
- 源含 `user_ptr_in_range`/`user_slice_in_range`、`user_copy_in_checked`、`user_read_checked`、`user_write_checked`、`cap_from_mmio`+`cap_mmio_read`；`--check` 0。
- riscv32（32 位）：IR 含 `2147483648`、不含 `140737488351232`；含 `@__man_user_copy`/`@__man_user_read_chk_`/`@__man_user_write_chk_`/`@__man_cap_new`；含 `%nover`/`ok3`；`2147483648` 出现 ≥7 次（ptr/slice 内联、R2 读/写、copy、cap new/access）；`store i64 2147483648, ptr %ph`（cap_from_mmio 默认上界 2^31）。
- host / riscv64 / aarch64（64 位）：IR 含 `140737488351232`、不含 `2147483648`；`store i64 140737488351232, ptr %ph`。

定向回归：`user_copy` 3/2、`user_range` 2/3、`user_rw_checked` 2/3、`user_ptr` 3/2（或 3）、`cap_lifecycle` 3/2、`audit_cap` 2/2 均过。

## 4. 回归、precheck、门、P-51、提交（回填）

- **precheck 1（2026-12-20 15:35:51–15:41:33，≈342s；开跑 HEAD `bf181cf`（修复 AI 434–439 观察 + R12 收口核对；无新代码）；D91 门中修复 AI 只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **67 行 / 932 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`array_init` 2、`user_overlap_addr` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）。
- **官方门尝试 1 通过（2026-12-20 15:41:33–15:53:27，≈714.4s；开跑 HEAD `bf181cf`（修复 AI 434–439 观察 + R12 收口核对；树含 R13 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1635 passed / 0 failed / 6 ignored / 134 result 行 / 714.4s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、`array_init` 2、`user_overlap_addr` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5。**P-51**：窗内无提交（修复 AI D91 门中暂停）→ 无需 P-51 复跑（门即稳定树；R13 改动全在门快照工作树内）→ **最终 1635 = 门 1635 + 0**。**D91 实测**：precheck 1 次 + 门 1 次；本轮无门重试/无并发 flake（R11 4 次重试 ~70min）。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R13 改动在门快照工作树内）；见上。
- 测试总数：**门 1635** → **最终 1635**（= 门 1635 + 0）；诊断码 **102**。
- **CI**：R12 `c3bc048` ci success + release success；`bf181cf` ci success；修复 AI 434–439 观察/待命（无新代码）；**R13 推送后 pending（R14 回填）**。
- **提交**：**`ebe71b7`**（20 文件 +583/−30：`hir/resolve/check`、`mir/lower/verify/dce/print`、`move_check/check`、`emit.rs`、`user_overlap_addr.rs`、证据、03 BI-09/10/17/22/三环/21 §303/P-70）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 5. 边界（如实）

- 仍**无页表/映射/权限/硬件 EFAULT/故障处理**：算术合法范围内的坏地址仍 UB（`unsafe` 调用方/后续 `validate` 负责）；重叠检测只覆盖 `user_copy_in/out` 的 user↔kernel 区域；单元素 `user_read_checked` 的 `out` 与用户元素同址属良性同址读后写，不判；`user_slice_addr` 不验证指针/范围。
- 32 位目标只做 **IR 常量核验**（riscv32 2^31、64 位 2^47）；**未在 32 位 QEMU 上跑用户内存读写**；32 位 `usize` 返回宽度沿用既有 `user_ptr_addr`（`ptrtoint i64`）约定；`cap_from_mmio` 32 位默认范围上界变 2^31 属预期（32 位地址空间语义），32 位真机/Pure 使用未验证。
- 未做：字节级/批量新 API（`user_read_bytes_checked`/`user_write_bytes_checked` 等；R2 单元素可用 `u8`、R37 批量可用 `UserSlice<u8>` 但无字节偏移/严格长度/重叠语义）、`validate`/页表/CR3/独立地址空间、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界自动转换、`cap_revoke_all(domain)`（无任务/域模型）、`*_checked` 多架构未对齐验证（仅 x86_64 宿主）。
- 不实现：FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；元组源语法不支持。
- **GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。
