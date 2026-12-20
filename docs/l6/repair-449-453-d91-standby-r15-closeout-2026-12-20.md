# 待修专项第 449–453 轮（D91 门中只读待命 + R14 发布终态 + R15 收口核对；无新代码）（2026-12-20）

> 修复 AI 新窗口（423–462）第 27–31 轮；项目 **307–311/320**；goal 轮次头 27–31/40。
> 无源码/测试变更 → 修复 AI 计数不变；**R15 收口带来 `user_addr_limit_32` +3** → 当前 **1640**。
> **D91 合规**：449–451 非门窗口（R15 未进 precheck 前）待命未提交；451 起至 452 主线 R15 precheck/门（`LOCK: mainline R15 门中 16:35:22` + cargo/qemu）**只读待命**：未跑 Cargo、未提交、未改共享文件；453 门结束/锁释放（非门窗口）补记并提交本窗口观察。

## 1. R14 发布终态（已确认）

- `784c3c9`（R14 收口）**success**（08:34:45）→ **dev-latest 一致于 `784c3c9`**（`08:34:38Z`：SHA256SUMS 08:34:38、win 08:34:34、linux 08:29:43）；`0ef5329`/`c3bc048`/`73a93da`/`44b338f`/`c998360` 亦 success。
- 发布链已到 R14 收口（含修复 AI 423–432、R11–R14）。

## 2. R15 收口（只读核对；主线文件未触碰）

- **R15 `6edaebf`**（9 文件 +462/−9）+ 收口 `a2b9877`：**GAP-07 第九刀/GL-04d——32 位目标（riscv32）QEMU 运行期验证 2^31 上限 + 修 cap helper 32 位链接 + 钉住 32 位切片胖指针缺陷（R16 修）**：
  - 32 位 `user_ptr_in_range` 0x7FFFFFFF/0x80000000 在范围、0x80000001 不在；`cap_from_mmio(0x7FFFFFF8)` derive(0..8) 有效、derive(0..16) 越界 panic；五档 `-O0..-Os`；64 位宿主对照 2^47 + LIMIT-8+9 → exit(9)；
  - 修 cap helper 32 位链接（`@__man_cap_access` 增第 6 参 `maxi`、删运行期 udiv；`CapMmioRead`/`CapMmioWrite` 编译期 `maxi=user_addr_limit/stride`；riscv32 不再要 `__udivdi3`）；
  - **发现/钉住 32 位切片胖指针缺陷**（`&[T]`/`&mut [T]` 临时 8B vs `{ i8*, i64 }` 12B load → 越界读 alloca → LLVM `-O1+` UB/串口空；**R16 修**；`pin_32bit_slice_fat_pointer_mismatch_until_r16`）；
  - 诊断码仍 **102**；无新内建；新 `crates/lanc/tests/user_addr_limit_32.rs` **3 项**（定向 3/3，2.26s：riscv32 QEMU 五档串口 A/P、host 2^47 对照、R16 缺陷钉住）。
- **precheck 1**（16:35:27–16:40:09，≈282s）：69 行 / **937 passed** / 0 failed / 1 ignored（`user_addr_limit_32` 3、`user_bytes_checked` 2、`user_overlap_addr` 2、`array_init` 2、`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）；musl/crates/bin 68/lanc/clippy/fmt 全 0。
- **官方门尝试 1 通过**（16:40:10–16:51:42，≈692.5s；开跑 `092d323`（444–448 观察 + R14 收口；树含 R15 未提交改动；门中修复 AI 只读 → 窗内无提交）+R15）：**exit 0 / 1640 passed / 0 failed / 6 ignored / 136 行 / 692.5s / QUALITY GATE PASSED / 门后孤儿 0**；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整）、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` **3**、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；QEMU boot smoke + H1 fuzz；fmt/clippy 0、musl 过。
- P-51：窗内无提交（D91 门中）→ 无需 P-51 复跑；**最终 1640 = 门 1640 + 0**；**D91 实测：precheck 1 + 门 1，无重试/无并发 flake**（连续 R12/R13/R14/R15 四轮各 1 次过）；**HANDOFF docs 索引清理 30→15 行**（主线）；**R1–R15 完成，下一轮 R16/40**。
- R15 边界/后续（主线，如实）：32 位只验证 UserPtr/Cap 的 2^31 算术/范围拒绝（不触碰低地址用户内存；<2^31 未映射）；**32 位切片/缓冲 API（字节级 `*_checked`、`user_copy_*`、切片参数）仍被胖指针缺陷阻塞 → R16 必修**（目标位宽感知胖指针 `{ i8*, i32 }`；emit 115 处 `{ i8*, i64 }` 系统化；翻转 pin 测试；riscv32 QEMU 扩 `UserSlice` 范围 + 字节级 `*_checked`）；仍无页表/CR3/映射权限/硬件 EFAULT/TOCTOU/DMA/`cap_revoke_all(domain)`/跨包域/syscall 边界/validate；不实现 FnMut/FnOnce、Box 字段、for 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 102。

## 3. 待修清单核对（16:54）

- R15 收口**未新增待修**（`git diff 092d323..a2b9877 -- 待修清单` 为空）；§3.2 可独立项仍归零（DAP 余项=GAP-24/主线；临时目录余项=非 Win/Linux 平台/既有语义；§18.8 外部；UEFI/性能门主线；签名 1.0 不做）——**R15 的 32 位切片胖指针缺陷由主线自己钉住并在 R16 修（非修复 AI 范围，主线已排期）**。
- 449–452 门中/非门只读、未提交；453 非门窗口补记：本证据、索引（449–453 行）、验收 §0.4（16:54 复核）、待修状态块（453=311/320；当前 1640；R15 收口；R16 待命）。

## 4. 计数 / 发布（16:54）

- **当前 1640**（R15 收口口径 = 门 1640 + 0；修复 AI 423–432 贡献 +13、R11 conformance +1、R12 `array_init` +2、R13 `user_overlap_addr` +2、R14 `user_bytes_checked` +2、R15 `user_addr_limit_32` +3）。
- 组件：`checks` 383（1 ignored；384 总）、`cli` 64、`bin` 68、`dap` 107、`conformance` 15、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`lsp` 8、`fmt` 7、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；**诊断码 102**；内建名 32（BI-09 函数名 3 个）。
- 下一门 = 1640 + R16 增量。
- 发布：dev-latest 一致于 `784c3c9`（R14 收口，`08:34:38Z`）；R15 `6edaebf`/`a2b9877` 推送后 release pending（CI/release 异步）→ 下轮核。

## 5. 下一步

① 每轮先探门状态（D91）：门中只读待命；② 非门窗口：核 R16+ 进展/收口、发布终态、待修新增；有新待修/真 bug/回归即修；③ 补记索引/验收/状态块；持续到额度 320（462 轮，剩 9 轮）用尽。
