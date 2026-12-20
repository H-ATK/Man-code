# GAP-07 主线 R28（2026-12-19）：`user_copy_in` / `user_copy_out`——显式安全拷贝边界（内核缓冲 ↔ 用户内存）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R28/40**（P0 GAP-07 / GL-04d 第二刀）。R27 落了 `UserPtr<T>`/`UserSlice<T>` 类型层第一刀（可构造/取地址/`.len`/Copy，**不能解引用/索引/取字段/遍历/隐式转换**）；R28 补**显式安全拷贝边界**：`user_copy_in(buf: &mut [T], s: UserSlice<T>) -> usize` / `user_copy_out(s: UserSlice<T>, src: &[T]) -> usize`——唯一允许触碰用户内存的通道；元素限**可复制纯数据**、运行期 **`min` 长度夹取**、**必须 `unsafe`**（当前无页表/故障/地址范围校验，坏地址仍 UB——如实标注）。

## 1. 问题（R28 前）

- R27 的 `UserPtr`/`UserSlice` 不能解引用/索引/取字段/遍历——类型上安全，但内核**没有任何合法方式**把用户数据搬进内核缓冲或把结果写回用户内存；GAP-07 的“syscall copy/validate”与 10 章 §3.6.3“校验范围后解引用 `UserPtr::read_checked()`”完全空缺。
- 若直接让内核 `*p` 读用户地址会绕过全部边界；需要的是一个**显式、可审计、类型受限**的拷贝原语。

## 2. R28 语义（第一刀，边界如实）

- **两个内建**（BI-09 扩展；条数仍 29）：
  - `user_copy_in(buf: &mut [T], s: UserSlice<T>) -> usize`：把 `min(s.len, buf.len)` 个 `T` 元素从用户内存（`s` 指向的地址）拷进内核缓冲 `buf`；返回**拷贝的元素数**。
  - `user_copy_out(s: UserSlice<T>, src: &[T]) -> usize`：把 `min(s.len, src.len)` 个 `T` 元素从内核切片 `src` 拷到用户内存 `s`；返回拷贝的元素数。
  - 缓冲可用数组自动切片：`user_copy_in(&mut buf, s)`（`&mut [T; N]` → `&mut [T]`，同 `format_into`）；`user_copy_out(s, &src)`（`&[T; N]` → `&[T]`；`&mut [T; N]` 也可当 `&[T]` 源）。
- **元素判据 `user_copy_elem_ok`**：**可复制纯数据**——标量（整数/浮点/bool/char）/`Unit`/数组/元组/纯数据 struct·enum（递归）；**拒绝** `String`/`Vec`/`Box`/`UserPtr`/`UserSlice`/引用/裸指针/函数指针/切片/`str`/`Format`/闭包/`dyn`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio`/`CriticalSection` → `E-UNSUPPORTED`「`user_copy_in`/`user_copy_out` 的元素只支持可复制纯数据（不含 String/Vec/Box/UserPtr/引用/指针/函数指针/令牌）：这里是 `…`」——**不能把堆资源/能力/借用从用户内存“搬”进内核**。
- **运行期长度夹取**：`n = min(用户长度, 内核长度)`（`@__man_user_copy` 内 `icmp ult` + `select`）；返回 `n`；只拷 `n * size_of::<T>()` 字节（按元素布局 stride）。用户短 → 只写/读用户长度；缓冲短 → 只拷缓冲长度（**内核缓冲不会越界**；用户给的 len 超出真实用户内存仍属调用方 `unsafe` 责任）。
- **必须 `unsafe`**：`user_copy_in`/`user_copy_out` 不在 `unsafe` 块内 → `E-UNSAFE-REQUIRED`「`user_copy_in` 必须在 `unsafe` 块内调用（当前没有页表/故障处理校验，用户地址合法性未验证；GAP-07 后续轮补 validate）」/`user_copy_out` 同；help「写 `unsafe { let n = user_copy_in(&mut buf, s) }`」。这是**显式边界**：目前**没有** `validate`/页表/故障处理/用户地址范围（`addr+len` 溢出/上限）校验——坏地址仍会 UB；`validate`、页表隔离/CR3、`read_checked`/`write_checked`、syscall 边界自动转换 = GAP-07 后续轮。`#[no_alloc]`/ISR 下允许（纯拷贝，不分配；`dce` 视为有副作用不可删）。
- **类型/arity 诊断**：`user_copy_in` 第二参非 `UserSlice<T>` → `E-TYPE-MISMATCH`「`user_copy_in` 的第二个参数必须是 `UserSlice<T>`，这里是 `…`」；第一参非 `&mut [T]`（值/`&[T; N]`/元素不一致）→ `E-TYPE-MISMATCH`「`user_copy_in` 的缓冲区需要 `&mut [T]`，却得到 `…`」；`user_copy_out` 第一参非 `UserSlice<T>` →「`user_copy_out` 的第一个参数必须是 `UserSlice<T>`，这里是 …」；第二参非 `&[T]` →「`user_copy_out` 的源需要 `&[T]`，却得到 `…`」；结果必须 `usize`（`i64` →「`user_copy_in` 的结果需要 `i64`，却得到 `u64`」）；arity 1/3 → `E-CALL-ARITY`。
- **借用/move**：两端操作数按**读**检查（`collect_operands`/`move_check` 不标 move；元素是纯数据）；写内核缓冲通过普通 `&mut buf` 借用表达（`let r=&buf; user_copy_in(&mut buf, s)` 与既有 `&mut` 借用冲突规则一致）；不产生借用事实。
- **实现落点**：`l-hir`（`Callee::{UserCopyIn,UserCopyOut}`；resolve；check 两臂（unsafe 检查 + `user_copy_elem_ok` + 期望类型/`coerce_ref_array_to_slice` + 结果 `usize`）；`user_copy_elem_ok`）；`l-mir`（`Rvalue::{UserCopyIn{dst,src,elem,ret},UserCopyOut{dst,src,elem,ret}}`；lower：`dst/src` 为切片操作数、`elem` 从 `UserSlice<T>` 取；print；verify `rvalue_ty`/`used_locals`；dce mark 两操作数 + `is_pure=false`）；`l-borrow`（collect_operands 两操作数、collect_refs 无、move_check 读）；`l-codegen-llvm`（`uses_user_copy` 扫描按需发 `@__man_user_copy(ptr dst, ptr src, i64 ulen, i64 klen, i64 esz) -> i64`：`n=min(ulen,klen)`、`bytes=n*esz`、逐字节 `load/store i8 align 1`、返回 `n`；`emit_rvalue`：两端 `extractvalue { i8*, i64 }` 取 ptr/len，`call @__man_user_copy`；`#[no_alloc]`/ISR 不计分配）。**无新诊断码（仍 100）**/关键字/EBNF（65）/样本；无 std crate。
- **第一刀仍不做（GAP-07 剩余）**：`validate` / 用户地址范围校验（`addr+len` 溢出、上限、映射检查）、页表隔离/CR3/独立地址空间（GAP-23）、故障处理/缺页安全（坏地址仍 UB）、Copy-on-write/在途 DMA、**Cap 撤销/派生**/epoch/`E-CAP-REVOKED`、MMIO 解映射、跨包域检查/链接分节、syscall 边界自动转换、`UserPtr::read_checked/write_checked`、`UserSlice` 的 `user_slice_addr`、32 位目标、用户内存与内核缓冲重叠的语义（假定不重叠；未检测）。

## 3. 测试

- 新 `crates/lanc/tests/user_copy.rs` **2 项**（5.58s）：
  - `user_copy_in_out_roundtrip_and_clamp`（`USER_COPY_POSITIVE_SRC`、`--check`+`--run` 0；8 组）：模拟用户数组 `user[4]` → `user_copy_in(&mut kb, s)` 拷 4 个 i64 核对；用户 2 个元素/缓冲 4 个 → 只拷 2（`kb2[2]` 保持 9）；`user_copy_out(s3, &ko)` 用户 2 个/内核 3 个 → 写回 2（`user[2]` 保持 33）；纯数据 `Pair` 元素（stride 16）in/out 往返；用户 5 个 u8/缓冲 4 个 → 夹到 4；`#[no_alloc] fn no_alloc_copy` 允许纯拷贝（仅检查）。
  - `user_copy_requires_unsafe_and_type_rules`（13 负例）：无 `unsafe` in/out → `E-UNSAFE-REQUIRED`；`user_copy_in` 缓冲传值/不可变 `&kb` → `E-TYPE-MISMATCH`（`&mut [i64]` 需要）；第二参 `UserPtr` → 类型错；元素不一致（`UserSlice<u8>` vs `[i64;4]`）→「缓冲区需要 `&mut [u8]`」；`user_copy_out` 首参 `UserPtr` → 类型错；第二参传值 →「源需要 `&[i64]`」；元素 `UserPtr<i64>`/`String` → `E-UNSUPPORTED`「元素只支持可复制纯数据」；in/out arity 1 → `E-CALL-ARITY`；结果 `i64` → `E-TYPE-MISMATCH`（`u64`）。
- 定向：`user_copy` **2/2**（5.58s）；`user_ptr` 3/3、`box_heap` 5/5 回归通过。
- 测试总数：1449 → **1451**（`user_copy` +2；`l-types` 不变）。
- **precheck**（2026-12-19 19:27–19:33，315.7s）：`l-frontend` **66**、`l-types` **50**、`l-hir`+`l-borrow` **143**、`clippy` **0**；`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `box_heap` 5 + `user_ptr` 3 + `user_copy` **2** + 18 系 57 = **478 passed / 0 failed / 1 ignored**；合计 **737 passed / 1 ignored**（55 result 行）。
- **官方本地全量门**（2026-12-19 19:33–19:41；main `742752d`（Lead 独立复核：仅待修清单；无 Cargo）+ R28 改动；树含 293 `67d21a2`（`crates/lanc/src/dap.rs` + `tests/dap.rs`，dap 59→61）；默认 target、串行、无并发全量门）：**exit 0 / 1453 passed / 0 failed / 6 ignored / 116 result 行 / 442.7s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.03s）；**门期间无其他提交**（`git log 742752d..HEAD` 在门末为空），代码/测试树与门树完全一致；**1453 = 1451（R27 1449 + `user_copy` 3）+ 修复 AI 293 `dap` 2**；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针目录 `man_r28_probe` 已清理；`dist/linux/__pycache__/` 为修复 AI/发布脚本产生的未跟踪缓存，未提交/未删，留给修复 AI 清理）。
- **CI**：R11–R27、280–293 success（**R27 `16c4a41` ci `50481410295` / release `50481410276` 均 success**；291 `5515ee9`/292 `7acaf0e` ci/release success；`04df285` ci success；**293 `67d21a2` ci `50481732605` success / release `50481732524` in_progress**；`742752d` ci `50481948123` success）；**R28 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R29 核对回填）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`3cd7a51`**（feature/tests/evidence：15 文件 +666；在 `742752d` 之上）；状态提交（03/10/17/21/22/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GAP-07 / GL-04d 现状与下一步

- R27 类型层 + R28 拷贝边界后：内核可**显式**（`unsafe`）在 `UserSlice<T>` ↔ 内核 `[T]` 之间搬可复制纯数据，`min` 夹取保护内核缓冲，元素判据阻止把堆资源/能力搬进内核；`user_ptr_from`/`user_ptr_addr`/`user_slice_from` + `.len`；`*p`/索引/字段/遍历/隐式转换仍全拒。
- **仍缺（GAP-07 🟡）**：`validate`/地址范围校验、页表隔离/CR3/独立地址空间（GAP-23）、故障处理（坏地址仍 UB）、Copy-on-write/在途 DMA、**Cap 撤销/派生**/epoch/`E-CAP-REVOKED`、MMIO 解映射、跨包域检查/链接分节、syscall 边界自动转换、`read_checked/write_checked`、`user_slice_addr`、32 位目标、重叠检测。
- **R29 候选**：**GAP-07 第三刀**——`user_validate`/范围校验（`UserPtr`/`UserSlice` 地址算术溢出检查 + 上限/对齐，先做纯算术校验：`addr + len * size` 不溢出、非零、上限 `USER_ADDR_MAX`；仍无页表 → `unsafe`/返回 bool 或 `Result`）；或 **Cap 撤销/派生 OQ + 最小可验证**（`E-CAP-REVOKED`/epoch/`cap_derive`）；或 **GAP-25**（conformance/H2 stdout 差分/CI 证据）；或 GL-11c 剩余（HashMap/async/TLS）；或 GL-11a 剩余；或 GAP-03 剩余。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 🟡；GAP-07 🟡。
- 文档：本文件、03 BI-09、10 章 §3.6.3/状态、17 GL-04d/进度、22 GAP-07、三环 GL-04d/GL-11g、手册类型表、21 §278、`KNOWN_PITFALLS` P-44、台账、HANDOFF、manifest、交接。
