# GAP-07 主线新一批 R14/40（2026-12-20）：字节级严格批量 checked 读写——`user_read_bytes_checked`/`user_write_bytes_checked`（`UserSlice<u8>` + 字节 offset/len + 内核缓冲；重叠拒绝；目标位宽上限）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R14；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 P0/借用/codegen → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R13（`user_slice_addr` + copy 重叠检测 + 目标位宽感知上限 `user_addr_limit`）、R2（单元素 `user_read_checked`/`write_checked`）、R37（`user_copy_in/out_checked` 批量 `min` 夹取）、R28/R29、R27。
> 诊断码仍 **102**（`E-*` 99 + `W-*` 3；R14 无新码）；内建名仍 **32** 行（BI-09 新增 2 个函数名，无新 BI 编号）。

## 1. 背景与旧行为（R13 后）

- GAP-07 仍缺（22 章/三环）：`read_checked`/`write_checked` 的**字节级/批量**变体、字符串/owned 变体；页表/CR3/映射权限、`validate`/硬件 EFAULT、TOCTOU、DMA/IOMMU、MMIO 解映射、跨包域/syscall 边界、`cap_revoke_all(domain)`。
- 旧行为（R13 后）：
  - R2 单元素 `user_read_checked(s: UserSlice<T>, index, out)` / `user_write_checked(s, index, value)`：**元素索引**（非字节偏移），一次一个元素；要读用户区第 `offset` 字节起的 `len` 字节只能 `T=u8` 逐元素循环（无批量/重叠语义）。
  - R37 批量 `user_copy_in_checked(buf, s)` / `user_copy_out_checked(s, buf)`：按 `min(用户 len, 内核 len)` **夹取**，无字节偏移参数、无严格长度（`offset+len > s.len` 会读短而不报错）、无“用户区与内核缓冲重叠”拒绝（复制到/从重叠区按普通逐字节拷贝）、返回元素数（`-1` 仅算术非法）。
  - 没有“按字节偏移 + 严格长度 + 内核 `&mut [u8]`/`&[u8]` 缓冲 + 重叠拒绝 + 0/-1”的字节级批量 API。

## 2. R14 交付

1. **`user_read_bytes_checked(s: UserSlice<u8>, offset: usize, len: usize, out: &mut [u8]) -> i64`**
   **`user_write_bytes_checked(s: UserSlice<u8>, offset: usize, len: usize, src: &[u8]) -> i64`**
   - 返回 **`0`=成功、`-1`=算术非法/空指针/越界/重叠**（失败**不触碰内存**）。
   - **严格**：`offset+len <= s.len` 且 `len <= 缓冲.len`（不夹取）；`offset`/`len` 为**字节**单位；`s` 必须 `UserSlice<u8>`；`out`/`src` 必须 `&mut [u8]`/`&[u8]`（`&mut [u8; N]`/`&[u8; N]` 自动切片化）。
   - 校验（全部在触碰内存前；helper `@__man_user_read_bytes_chk`/`@__man_user_write_bytes_chk`，逐字节 `align 1`）：
     - `offset <= s.len`；`offset+len` 不溢出且 `<= s.len`；`len <= 缓冲.len`；
     - `len == 0` → 直接成功 `0`（不 deref；空指针也允许；`offset <= s.len` 仍需满足）；
     - `len > 0`：`base != null`；`base <= USER_ADDR_LIMIT`；`addr = base + offset` 不回绕（`addr >= base`）；`addr+len` 不回绕且 `<= USER_ADDR_LIMIT`；
     - **重叠**：用户区 `[addr, addr+len)` 与内核缓冲 `[buf, buf+len)` 相交 → `-1` 不触碰（紧邻不重叠照常；`len=0` 直通）；
     - 读：用户→`out`；写：`src`→用户；返回 `0`。
   - 必须 `unsafe`；`#[no_alloc]` 允许（纯访问、不分配；`dce` 视为有副作用不可删）；计入 `lanc audit unsafe` 的「用户拷贝」账本并强制理由；`#[unsafe(reason=...)]` 可满足。
   - 类型/arity 诊断：`s` 非 `UserSlice<u8>`（含 `UserPtr`/`UserSlice<i64>`）→ `E-TYPE-MISMATCH`「第一参数必须是 `UserSlice<u8>`（字节级）」；`offset`/`len` 非 `usize` → `E-TYPE-MISMATCH`「的 offset（字节偏移）/len（字节数）需要 `u64`」；`out` 非 `&mut [u8]`/`src` 非 `&[u8]` → `E-TYPE-MISMATCH`「的输出缓冲需要 `&mut [u8]`」/「的源缓冲需要 `&[u8]`」；3 参 → `E-CALL-ARITY`「需要 4 个参数」；非 unsafe → `E-UNSAFE-REQUIRED`。
2. **实现**：`Callee::UserReadBytesChecked`/`UserWriteBytesChecked`（hir）；`Rvalue::UserReadBytesChecked`/`UserWriteBytesChecked { slice, offset, len, buf, ret }`（mir/lower/print/verify/dce/move_check/borrow/audit）；emit 两个新 helper（`emit_user_bytes_helpers`，按需发射；用 `user_addr_limit(types)`：32 位 2^31 / 64 位 2^47；重叠 `ov1b/ov2b/ovl/nover/allok`）；`audit.rs` 计入 `user_copy_sites`。
3. 文档：03 BI-09（2 个函数名 + 语义）、10、17、22 GAP-07、三环 GL-04d、21 §304、P-71、台账。

## 3. 测试（`crates/lanc/tests/user_bytes_checked.rs`，2 项；定向 2/2，6.06s）

`bytes_checked_strict_read_write_and_overlap`：
- 正例（`--run` 0 + MIR/IR）：读 `offset=2 len=3`（`[3,4,5]`）；写 `offset=1 len=2`（`arr[1]=9,arr[2]=10`）；越界 `offset+len > s.len` → −1 且不触碰（`keep` 未变）；`len > 输出缓冲` → −1 未变；零长 `offset=s.len` → 0、`offset=s.len+1` → −1；`offset+len` 溢出（`usize::MAX`）→ −1；空指针 `len>0` → −1、`len=0` → 0；重叠读（`out=&mut arr[2..5]`，用户 `offset=1 len=2`）→ −1 未变；非重叠写 → 0；相邻不重叠读（`out=&mut arr[4..8]`，用户 `[0,4)`）→ 0 且复制内容正确；重叠写（`src=&arr[1..4]`，用户 `[0,3)`）→ −1 未变；`#[no_alloc]` 内读 → 0；精确边界 `offset+len == s.len` → 0 内容正确。MIR 含两个函数名；IR 含 `@__man_user_read_bytes_chk`/`@__man_user_write_bytes_chk`/`%allok`/`%nover`/`%ovchk`。
- 边界正例：`base=LIMIT-4, len=8` → `end>LIMIT` → −1；`base=LIMIT+4096` → −1；写 `len > src 缓冲` → −1 未变；写零长 `offset=s.len` → 0；写溢出 → −1；写越界 → −1；写空指针 `len>0` → −1、`len=0` → 0（全不触碰内存）。
- 负例：非 unsafe（`E-UNSAFE-REQUIRED`）；`UserSlice<i64>`/`UserPtr<u8>`（`E-TYPE-MISMATCH` 第一参数）；`offset=0i64`（`E-TYPE-MISMATCH` offset）；`&mut [i64;2]`（输出缓冲）；`&[i64;2]`（源缓冲）；3 参（`E-CALL-ARITY`）。
- 审计：缺理由的字节读 → `lanc audit unsafe` 失败（`E-UNSAFE-REASON`，`bad` 缺理由）；带 `#[unsafe(reason=...)]` 的字节省 → `[OK]`。

`bytes_helpers_are_target_aware_and_check_overlap`：
- 32 位安全源（读 + 写各一次，无 u64 大常量）→ `--check` 0；riscv32 IR 含两个 helper、含 `2147483648`、不含 `140737488351232`、`2147483648` 计数 ≥4（每 helper `blim`/`le` 各一）、含 `%ovchk`/`%zerochk`/`%ovl`/`%nover`/`%allok`；host/riscv64/aarch64 IR 含两 helper、含 `140737488351232`、不含 `2147483648`、计数 ≥4。

定向回归：`user_copy` 2/2、`user_range` 3/3、`user_rw_checked` 3/3、`user_overlap_addr` 2/2、`user_ptr` 3/3、`cap_lifecycle` 2/2、`audit_cap` 2/2；`lanc --bin lanc` 68/68（含 audit 单测）。

## 4. 回归、precheck、门、P-51、提交（回填）

- **precheck 1（2026-12-20 16:00:34–16:06:51，≈377s；开跑 HEAD `ec3fd96`（修复 AI 440–443 观察 + R13 收口核对；无新代码）；D91 门中修复 AI 只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **68 行 / 934 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）。
- **官方门尝试 1 通过（2026-12-20 16:06:51–16:20:20，≈809.3s；开跑 HEAD `ec3fd96`（修复 AI 440–443 观察 + R13 收口核对；树含 R14 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1637 passed / 0 failed / 6 ignored / 135 result 行 / 809.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5。**P-51**：窗内无提交（修复 AI D91 门中暂停）→ 无需 P-51 复跑（门即稳定树；R14 改动全在门快照工作树内）→ **最终 1637 = 门 1637 + 0**。**D91 实测**：precheck 1 次 + 门 1 次；本轮无门重试/无并发 flake（R11 4 次重试 ~70min）。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R14 改动在门快照工作树内）；见上。
- 测试总数：**门 1637** → **最终 1637**（= 门 1637 + 0）；诊断码 **102**。
- **CI**：R13 `0ef5329` ci success + release success；`ec3fd96`（440–443 观察）ci success；修复 AI 440–443 观察/待命（无新代码）；**R14 推送后 pending（R15 回填）**。
- **提交**：**`4c80ce4`**（21 文件 +1057/−6：`hir/resolve/check`、`mir/lower/verify/dce/print`、`move_check/check`、`emit.rs`、`audit.rs`、`user_bytes_checked.rs`、证据、03 BI-09/10/17/22/三环/21 §304/P-71）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 5. 边界（如实）

- 仍**无页表/映射/权限/硬件 EFAULT/故障处理**：算术合法范围内的坏地址仍 UB（`unsafe` 调用方/后续 `validate` 负责）；`-1` 不是硬件 EFAULT。
- 字节级 API 仅 `u8`；字符串/owned 变体未做；`offset`/`len` 为字节（非元素）；重叠只检测 user↔kernel 缓冲（单元素 `user_read_checked` 的 out 与用户元素同址良性不判）；R37 `user_copy_*_checked` 仍是 `min` 夹取语义（与 R14 严格语义互补，不替换）。
- 32 位目标只做 **IR 常量核验**（未在 32 位 QEMU 跑用户内存读写）；32 位 `usize` 实参按既有 `i64` 约定传递（未单独验证 32 位运行期宽度）；`#[no_alloc]` 允许但不保证无栈溢出等（helper 为循环）。
- 未做：`validate`/页表/CR3/独立地址空间、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界自动转换、`cap_revoke_all(domain)`（无任务/域模型）、`*_checked` 多架构未对齐验证（仅 x86_64 宿主）。
- 不实现：FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；元组源语法不支持。
- **GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。
