# GAP-07 主线 R29（2026-12-19）：用户地址范围算术校验（`user_ptr_in_range`/`user_slice_in_range`）+ `user_copy_*` fail-closed

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R29/40**（P0 GAP-07 / GL-04d 第三刀）。R27 落类型层（`UserPtr`/`UserSlice` 不可直接解引用），R28 落拷贝边界（`user_copy_in`/`user_copy_out`，`min(用户,内核)` 夹取 + 纯数据元素 + `unsafe`）；R29 补**地址范围算术校验**：`user_ptr_in_range(p)` / `user_slice_in_range(s)`（纯计算、不需要 `unsafe`），并让 `user_copy_in`/`user_copy_out` **fail-closed**（空指针/溢出/回绕/超用户半区上限 → 返回 0 且不触碰内存）。

## 1. 问题（R29 前）

- R28 的 `user_copy_*` 只有 `min(用户长度, 内核长度)` 夹取，**不检查用户地址**：`user_slice_from(0, 4)`（空指针）或 `user_slice_from(usize::MAX - 8, 2)`（`addr + bytes` 回绕）或地址靠近/越过用户半区上限时，helper 会直接按该地址读写（空指针/回绕/越界——坏地址 UB 前连算术层面都没拦）。
- 内核侧也没有可先调用的范围检查原语（校验“地址看起来在用户半区且不溢出”）；`validate`/页表/映射校验仍缺（后续轮），但**算术层面**的 fail-closed 可以先做且可验证。

## 2. R29 语义（第一刀，边界如实）

- **`USER_ADDR_LIMIT = 0x0000_7FFF_FFFF_F000` = 140737488351232**（x86_64 4K 页用户半区最高页基址；`end ≤ LIMIT` 为保守上界；其他架构/5 级页表/更大用户半区后续轮）。
- **`user_ptr_in_range(p: UserPtr<T>) -> bool`**：`p != 0 && p <= USER_ADDR_LIMIT`；指针正好等于 `LIMIT` 视为“边界内起点”（任何 ≥1 字节访问会因 `end > LIMIT` 被 `user_slice_in_range`/copy 拒）。
- **`user_slice_in_range(s: UserSlice<T>) -> bool`**：`len == 0` 或 `size_of::<T>() == 0` → **恒真**（没有内存访问）；否则要求 `len * size` 不溢出（`len <= u64::MAX / size`）、`ptr != 0`、`end = ptr + len*size` 不回绕（`end > ptr`）且 `end <= USER_ADDR_LIMIT`。
- **纯算术**：不访问内存、不产生借用、不 move、**不需要 `unsafe`**；`#[no_alloc]`/ISR 允许；`dce` 视为纯计算可删。参数必须 `UserPtr<T>` / `UserSlice<T>`（否则 `E-TYPE-MISMATCH`「`user_ptr_in_range` 的参数必须是 `UserPtr<T>`，这里是 `…`」/「`user_slice_in_range` 的参数必须是 `UserSlice<T>`，这里是 `…`」）；arity 1（`E-CALL-ARITY`）；结果 `bool`（当 `i64`/`usize` 用 → `E-TYPE-MISMATCH`「`user_ptr_in_range` 的结果需要 `i64`，却得到 `bool`」）。
- **`user_copy_in`/`user_copy_out` fail-closed**：helper 先算 `n = min(ulen, klen)`；`n == 0` 或 `esz == 0` → 直接返回 `n`（空拷贝）；否则对**用户侧指针**（`user_copy_in` 的 `src`/`user_copy_out` 的 `dst`）做与 `user_slice_in_range` 相同的检查（`n*esz` 不溢出、`ptr != 0`、`end = ptr+n*esz` 不回绕、`end ≤ LIMIT`）：不满足 → **返回 0 且不触碰内存**；满足 → 逐字节拷贝并返回 n。**空拷贝与非法均返回 0**（无法区分；`validate`/EFAULT 协议后续轮）。
- **实现落点**：`l-hir`（`Callee::{UserPtrInRange,UserSliceInRange}`；resolve；check 两臂（类型/arity/结果 bool；无 unsafe 检查））；`l-mir`（`Rvalue::{UserPtrInRange{ptr,ret},UserSliceInRange{slice,elem,ret}}`；lower；print；verify `rvalue_ty`/`used_locals`；dce mark 读 + `is_pure` true）；`l-borrow`（collect_operands/无借用；move_check 只读）；`l-codegen-llvm`（`pub const USER_ADDR_LIMIT: u64`；`emit_user_copy_helper` 增 `i1 %user_dst` 与范围检查/`invalid: ret i64 0`；`emit_rvalue` 两处 call 增 `i1 false`/`i1 true`；`UserPtrInRange` → `ptrtoint` + `icmp` + `and` + `zext i1→i8`；`UserSliceInRange` → `extractvalue` + `udiv -1/size` 溢出检查 + `add` 回绕检查 + `ule LIMIT` + 空短路；`size==0` 常量真）。**无新诊断码（仍 100）**/关键字/EBNF（65）/样本；无 std crate；BI-09 扩展（条数仍 29）。
- **仍不做（GAP-07 剩余）**：映射/权限/页表校验（范围内未映射地址仍 UB）；故障处理/缺页安全；`validate`/EFAULT 返回协议；TOCTOU；页表隔离/CR3/独立地址空间（GAP-23）；**Cap 撤销/派生**/epoch/`E-CAP-REVOKED`；MMIO 解映射；在途 DMA；跨包域检查/链接分节；syscall 边界自动转换；`read_checked/write_checked`；`user_slice_addr`；32 位目标；重叠检测；其他架构用户半区上限。

## 3. 测试

- 新 `crates/lanc/tests/user_range.rs` **2 项**（2.43s）：
  - `user_range_checks_are_arithmetic_and_copy_fails_closed`（正向 18 组、`--check`+`--run` 0）：合法 `UserSlice<i64>`/`UserPtr<i64>` true；空指针 `UserPtr` false、空指针 `UserSlice`（len 4）false、空指针 len 0 true；`len=usize::MAX`（`len*8` 溢出）false；`UserPtr(usize::MAX)` false；边界 `LIMIT-8`：ptr true、len 1（end=LIMIT）true、len 2（end>LIMIT）false；`UserPtr(LIMIT)` true、`UserPtr(LIMIT+1)` false；**copy fail-closed**：空指针/`LIMIT`+len1/`usize::MAX-8`+len2 的 `user_copy_in` → 0 且缓冲保持 7；空指针 `user_copy_out` → 0；**合法 copy 照常**：用户 2 个 i64 → 缓冲 4 个成功且 `kb[2]` 保持 7、`copy_out` 写回 2 个；`#[no_alloc]` 下范围校验允许。
  - `user_range_type_and_arity_rules`（8 负例）：`user_ptr_in_range(UserSlice)`、`user_slice_in_range(UserPtr)`、`user_ptr_in_range(usize)` → `E-TYPE-MISMATCH` 参数类型；`user_ptr_in_range()`/`user_slice_in_range(s,s)` → `E-CALL-ARITY`；结果当 `i64`/`usize` 用 → `E-TYPE-MISMATCH`（`bool`）。
- 定向：`user_range` **2/2**（2.43s）；`user_copy` 2/2、`user_ptr` 3/3、`box_heap` 5/5 回归通过。
- 测试总数：1453 → **1455**（`user_range` +2；`l-types` 不变）。
- **precheck**（2026-12-19 19:45–19:49，测试 739 passed / 1 ignored / 56 result 行：`l-frontend` 66、`l-types` 50、`l-hir`+`l-borrow` 143、`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `box_heap` 5 + `user_ptr` 3 + `user_copy` 2 + `user_range` **2** + 18 系 57 = 480/1 ignored）：**首轮 clippy 失败**——`l-codegen-llvm` `manual-checked-ops`（`u64::MAX / esz` 在 `esz != 0` 分支被 clippy 建议 `checked_div`）→ 改为 `u64::MAX.checked_div(esz).unwrap_or(u64::MAX)` 后 `clippy -D warnings` **0**（`user_range` 2/2 复跑通过）。
- **官方本地全量门**（2026-12-19 19:51–19:59；main `0ea1275`（修复 AI 293 回填：仅待修清单；无 Cargo）+ R29 改动；默认 target、串行、无并发全量门）：**exit 0 / 1455 passed / 0 failed / 6 ignored / 117 result 行 / 463.5s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（1.93s）；`cargo fmt --check`/clippy/musl 在测试前通过；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针目录 `man_r29_probe` 已清理；`dist/linux/__pycache__/` 非本主线文件未提交）。
  - **并发/窗口如实记录**：门启动于 `0ea1275` + R29；门期间修复 AI `07b65c2`（294 `lanc test` 断言设计稿：`docs/l7/lanc-test-assertions-oq22-design.md` + 待修清单，**无 Cargo 代码/测试**）；R29 提交在其上，**代码/测试树与门树一致**；**1455 = 1453（R28）+ `user_range` 2**（无其他测试变动）。
- **CI**：R11–R28、280–294 success（**R28 `929fe9c` ci `50483124314` success / release `50483124268` in_progress**；293 `67d21a2` ci `50481732605`/release `50481732524` success；`0ea1275` ci `50483742404` success；`07b65c2` ci `50483963935` in_progress）；**R29 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R30 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**；提交 **`3dba834`**（feature/tests/evidence：15 文件 +517/−8；在 `07b65c2` 之上）；状态提交（03/10/17/21/22/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GAP-07 / GL-04d 现状与下一步

- R27 类型层 + R28 拷贝边界 + R29 范围校验/fail-closed：`UserPtr`/`UserSlice` 可构造/取地址/`.len`/Copy；`user_copy_in/out` 显式安全拷贝（`min` 夹取 + 纯数据元素 + 必须 `unsafe` + 范围算术 fail-closed）；`user_ptr_in_range`/`user_slice_in_range` 纯算术预检；`*p`/索引/字段/遍历/隐式转换仍全拒。
- **仍缺（GAP-07 🟡）**：映射/权限/页表校验（范围内未映射仍 UB）、故障处理、`validate`/EFAULT 协议、TOCTOU、页表隔离/CR3、**Cap 撤销/派生**/epoch/`E-CAP-REVOKED`、MMIO 解映射、在途 DMA、跨包域检查/链接分节、syscall 边界自动转换、`read_checked/write_checked`、`user_slice_addr`、32 位目标、重叠检测、其他架构上限。
- **R30 候选**：**GAP-07 第三/四刀**——`user_validate` 语义/EFAULT 协议或 `cap_derive`/撤销 OQ+最小可验证；或 **Cap 撤销/派生 OQ 设计**（OQ-U-10：epoch/派生失效/`E-CAP-REVOKED`，配最小可验证）；或 **GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 GL-11a 剩余；或 GAP-03 剩余。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 🟡；GAP-07 🟡。
- 文档：本文件、03 BI-09、10 章 §3.6.3/状态、17 GL-04d/进度、22 GAP-07、三环 GL-04d/GL-11g、手册类型表、21 §279、`KNOWN_PITFALLS` P-45、台账、HANDOFF、manifest、交接。
